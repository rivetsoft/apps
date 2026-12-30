//! Moving passwords over from another keyring (GNOME Keyring, KWallet with its Secret Service
//! on, KeePassXC, oo7) while it answers as the Secret Service: as one of its clients, through
//! the Secret Service API alone. Nothing here reads another keyring's files.
//!
//! Every collection it has is unlocked through its own prompt, and each item is added to the
//! login collection with its label, attributes, content type and secret. One already here with
//! the same attributes is skipped, so importing twice adds nothing.

use crate::keyring::LOGIN;
use crate::service::Shared;
use futures_lite::StreamExt;
use std::collections::HashMap;
use std::sync::Arc;
use zbus::Connection;
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};
use zeroize::Zeroizing;

pub const SECRETS_NAME: &str = "org.freedesktop.secrets";
const BASE: &str = "/org/freedesktop/secrets";
const SERVICE: &str = "org.freedesktop.Secret.Service";
const COLLECTION: &str = "org.freedesktop.Secret.Collection";
const ITEM: &str = "org.freedesktop.Secret.Item";
const PROMPT: &str = "org.freedesktop.Secret.Prompt";
/// How long the other keyring's prompt may wait for the person.
const PROMPT_WAIT: std::time::Duration = std::time::Duration::from_secs(300);

/// One item read from the other keyring.
pub struct Found {
    pub label: String,
    pub attributes: Vec<(String, String)>,
    pub content_type: String,
    pub secret: Zeroizing<Vec<u8>>,
}

/// Counts: added, already here.
pub type Counts = (u32, u32);

/// Reads everything `other` (its unique bus name) keeps. Errors are said in a line.
pub async fn read_all(conn: &Connection, other: &str) -> Result<Vec<Found>, String> {
    let m = conn.call_method(Some(other), BASE, Some(SERVICE), "OpenSession", &("plain", Value::from(""))).await.map_err(|e| format!("can't open a session: {e}"))?;
    let (_, session): (OwnedValue, OwnedObjectPath) = m.body().deserialize().map_err(|e| e.to_string())?;
    let result = read_with(conn, other, &session).await;
    let _ = conn.call_method(Some(other), session.as_str(), Some("org.freedesktop.Secret.Session"), "Close", &()).await;
    result
}

async fn get<T: TryFrom<OwnedValue>>(conn: &Connection, other: &str, path: &str, iface: &str, name: &str) -> Option<T> {
    let m = conn.call_method(Some(other), path, Some("org.freedesktop.DBus.Properties"), "Get", &(iface, name)).await.ok()?;
    let v: OwnedValue = m.body().deserialize().ok()?;
    T::try_from(v).ok()
}

async fn read_with(conn: &Connection, other: &str, session: &OwnedObjectPath) -> Result<Vec<Found>, String> {
    let collections: Vec<OwnedObjectPath> = get(conn, other, BASE, SERVICE, "Collections").await.ok_or("can't list its collections")?;
    // Its own prompt for the ones locked; the person may say no to some.
    let m = conn.call_method(Some(other), BASE, Some(SERVICE), "Unlock", &(&collections,)).await.map_err(|e| format!("can't unlock: {e}"))?;
    let (_, prompt): (Vec<OwnedObjectPath>, OwnedObjectPath) = m.body().deserialize().map_err(|e| e.to_string())?;
    if prompt.as_str() != "/" {
        run_prompt(conn, other, &prompt).await?;
    }
    let mut found = Vec::new();
    for c in &collections {
        if get::<bool>(conn, other, c.as_str(), COLLECTION, "Locked").await.unwrap_or(true) {
            continue;
        }
        let items: Vec<OwnedObjectPath> = get(conn, other, c.as_str(), COLLECTION, "Items").await.unwrap_or_default();
        if items.is_empty() {
            continue;
        }
        let m = conn.call_method(Some(other), BASE, Some(SERVICE), "GetSecrets", &(&items, session)).await.map_err(|e| format!("can't read its passwords: {e}"))?;
        let secrets: HashMap<OwnedObjectPath, (OwnedObjectPath, Vec<u8>, Vec<u8>, String)> = m.body().deserialize().map_err(|e| e.to_string())?;
        for (path, (_, _, value, content_type)) in secrets {
            let label: String = get(conn, other, path.as_str(), ITEM, "Label").await.unwrap_or_default();
            let attributes: HashMap<String, String> = get(conn, other, path.as_str(), ITEM, "Attributes").await.unwrap_or_default();
            let mut attributes: Vec<(String, String)> = attributes.into_iter().collect();
            attributes.sort();
            found.push(Found { label, attributes, content_type, secret: Zeroizing::new(value) });
        }
    }
    Ok(found)
}

/// Shows the other keyring's prompt and waits for it to finish.
async fn run_prompt(conn: &Connection, other: &str, prompt: &OwnedObjectPath) -> Result<(), String> {
    let rule = zbus::MatchRule::builder().msg_type(zbus::message::Type::Signal).sender(other).and_then(|b| b.path(prompt.as_str())).and_then(|b| b.interface(PROMPT)).and_then(|b| b.member("Completed")).map_err(|e| e.to_string())?.build();
    let mut stream = zbus::MessageStream::for_match_rule(rule, conn, None).await.map_err(|e| e.to_string())?;
    conn.call_method(Some(other), prompt.as_str(), Some(PROMPT), "Prompt", &("",)).await.map_err(|e| format!("can't ask for its password: {e}"))?;
    let done = futures_lite::future::or(async { stream.next().await.map(|_| ()) }, async {
        async_io::Timer::after(PROMPT_WAIT).await;
        None
    })
    .await;
    done.ok_or_else(|| "its password wasn't given in time".to_string())
}

/// Adds what was read to the login collection, skipping what's already there.
pub fn add(shared: &Arc<Shared>, found: Vec<Found>) -> Result<Counts, String> {
    let mut k = shared.keyring();
    let (mut added, mut skipped) = (0, 0);
    for f in found {
        let wanted: Vec<(&str, &str)> = f.attributes.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        let ids = k.search_in(LOGIN, &wanted).map_err(|e| e.to_string())?;
        let col = k.get(LOGIN).ok_or("the login collection is gone")?;
        let here = ids.iter().filter_map(|id| col.item(*id)).any(|i| {
            let mut a = i.attributes.clone();
            a.sort();
            a == f.attributes
        });
        if here {
            skipped += 1;
            continue;
        }
        let ct = if f.content_type.is_empty() { "text/plain" } else { f.content_type.as_str() };
        match k.create_item(LOGIN, &f.label, f.attributes, f.secret, ct, false) {
            Ok(_) => added += 1,
            Err(e) => {
                eprintln!("rivet-lockbox: import: skipped one: {e}");
                skipped += 1;
            }
        }
    }
    Ok((added, skipped))
}
