//! The Secret portal's backend (`org.freedesktop.impl.portal.Secret`), for sandboxed apps:
//! xdg-desktop-portal asks for an app's own secret and hands it to the app, whose libsecret then
//! keeps its passwords in a file of its own inside the sandbox, encrypted with it. The secret is
//! 64 random bytes made on first use and kept in the login collection, found by its schema and
//! the app's id. A locked login collection is unlocked first (the usual prompt), and one that
//! doesn't exist yet is made.
//!
//! Only xdg-desktop-portal may ask: an app's id is what the portal vouches for, so anyone else
//! naming one would get that app's secret.

use crate::keyring::LOGIN;
use crate::prompt::Prompter;
use crate::service::{Done, Job, Shared};
use std::collections::HashMap;
use std::io::Write;
use std::sync::Arc;
use zbus::message::Header;
use zbus::zvariant::{OwnedFd, OwnedObjectPath, OwnedValue};
use zbus::{Connection, interface};
use zeroize::Zeroizing;

pub const PATH: &str = "/org/freedesktop/portal/desktop";
/// The portal that calls backends.
const PORTAL: &str = "org.freedesktop.portal.Desktop";
pub const SCHEMA: &str = "org.rivetsoft.Lockbox.PortalSecret";
/// How long an app's secret is.
const LENGTH: usize = 64;

/// Responses, as the portal spec has them.
const OK: u32 = 0;
const CANCELLED: u32 = 1;
const FAILED: u32 = 2;

pub struct PortalObj {
    pub shared: Arc<Shared>,
}

#[interface(name = "org.freedesktop.impl.portal.Secret")]
impl PortalObj {
    /// Writes the app's secret to `fd`.
    async fn retrieve_secret(&self, _handle: OwnedObjectPath, app_id: String, fd: OwnedFd, _options: HashMap<String, OwnedValue>, #[zbus(header)] hdr: Header<'_>, #[zbus(connection)] conn: &Connection) -> (u32, HashMap<String, OwnedValue>) {
        let none = HashMap::new();
        let sender = hdr.sender().map(|s| s.to_string()).unwrap_or_default();
        if sender.is_empty() || sender != owner(conn, PORTAL).await || app_id.is_empty() {
            return (FAILED, none);
        }
        let shared = self.shared.clone();
        let agent = shared.agent(conn);
        let c = conn.clone();
        let (secret, unlocked) = blocking::unblock(move || app_secret(&shared, &c, &app_id, agent)).await;
        crate::service::sync(conn, &self.shared).await;
        if unlocked {
            crate::service::announce(conn, &self.shared, &[LOGIN.to_string()]).await;
        }
        let Some(secret) = secret else { return (CANCELLED, none) };
        let mut f = std::fs::File::from(std::os::fd::OwnedFd::from(fd));
        if f.write_all(&secret).is_err() {
            return (FAILED, none);
        }
        (OK, none)
    }

    #[zbus(property)]
    fn version(&self) -> u32 {
        1
    }
}

async fn owner(conn: &Connection, name: &str) -> String {
    let Ok(proxy) = zbus::fdo::DBusProxy::new(conn).await else { return String::new() };
    let Ok(n) = zbus::names::BusName::try_from(name) else { return String::new() };
    proxy.get_name_owner(n).await.map(|o| o.to_string()).unwrap_or_default()
}

/// The app's secret, made the first time; None when the person dismissed the prompt or it
/// couldn't be kept. Also says whether the login collection was unlocked (or made) for it.
fn app_secret(shared: &Shared, conn: &Connection, app_id: &str, agent: Option<crate::prompt::Agent>) -> (Option<Zeroizing<Vec<u8>>>, bool) {
    let job = match shared.keyring().get(LOGIN) {
        None => Some(Job::Create { label: "Login".into(), alias: "default".into() }),
        Some(c) if c.locked() => Some(Job::Unlock { collections: vec![LOGIN.to_string()], objects: Vec::new() }),
        Some(_) => None,
    };
    let opened = job.is_some();
    if let Some(job) = job {
        let agent = agent.or_else(|| crate::service::wait_for_agent(shared, conn));
        let Some(mut pr) = Prompter::start(agent, &format!("{PATH}/{app_id}")) else { return (None, false) };
        match crate::service::work(shared, &mut pr, &job, app_id) {
            Some(Done::Unlocked(_)) | Some(Done::Created(_)) => {}
            _ => return (None, false),
        }
    }
    let wanted = [("xdg:schema", SCHEMA), ("app_id", app_id)];
    let mut k = shared.keyring();
    let found = k.search_in(LOGIN, &wanted).ok().and_then(|ids| ids.first().copied());
    if let Some(item) = found.and_then(|id| k.get(LOGIN)?.item(id)) {
        return (Some(item.secret.clone()), opened);
    }
    let mut secret = Zeroizing::new(vec![0u8; LENGTH]);
    if getrandom::fill(&mut secret[..]).is_err() {
        return (None, opened);
    }
    let attributes = wanted.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
    match k.create_item(LOGIN, app_id, attributes, secret.clone(), "application/octet-stream", true) {
        Ok(_) => (Some(secret), opened),
        Err(e) => {
            eprintln!("rivet-lockbox: can't keep {app_id}'s portal secret: {e}");
            (None, opened)
        }
    }
}
