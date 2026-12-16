//! A person's own Google or Microsoft app (their own Google Cloud OAuth client, or their own
//! Microsoft Entra registration), set once and used by every Rivet app that signs in to that
//! provider, and by every sign-in made with it as it grows (Contacts adding its scopes to
//! Calendar's sign-in asks the same app).
//!
//! One per provider, in `~/.config/rivet-accounts/clients` (`[google]` then `id=` and, for
//! Microsoft, `accounts=`). A client ID isn't a secret (anyone can read it out of a program); the
//! client secret Google gives a desktop app goes in the keyring
//! (`service=rivet-accounts kind=own-client-secret provider=google`).

use crate::oauth::{Audience, Client, Provider};

fn path() -> std::path::PathBuf {
    crate::dir().join("clients")
}

fn secret_attrs(p: Provider) -> [(&'static str, &'static str); 3] {
    [("service", "rivet-accounts"), ("kind", "own-client-secret"), ("provider", p.key())]
}

/// The clients in a file's text, by provider: the ID and the accounts it takes, no secrets.
pub fn parse(text: &str) -> Vec<(Provider, Client)> {
    let mut out: Vec<(Provider, Client)> = Vec::new();
    let mut current: Option<Provider> = None;
    for line in text.lines().map(str::trim) {
        if let Some(k) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            current = Provider::from_key(k);
            if let Some(p) = current {
                out.retain(|(q, _)| *q != p);
                out.push((p, Client::default()));
            }
        } else if let (Some(p), Some((k, v))) = (current, line.split_once('=')) {
            let Some((_, c)) = out.iter_mut().find(|(q, _)| *q == p) else { continue };
            match k.trim() {
                "id" => c.id = v.trim().to_string(),
                "accounts" => c.audience = Audience::from_key(v),
                _ => {}
            }
        }
    }
    out.retain(|(_, c)| !c.id.is_empty());
    out
}

pub fn text(list: &[(Provider, Client)]) -> String {
    list.iter()
        .map(|(p, c)| {
            let accounts = if *p == Provider::Microsoft { format!("accounts={}\n", c.audience.key()) } else { String::new() };
            format!("[{}]\nid={}\n{accounts}\n", p.key(), c.id)
        })
        .collect()
}

fn read() -> Vec<(Provider, Client)> {
    parse(&std::fs::read_to_string(path()).unwrap_or_default())
}

fn write(list: &[(Provider, Client)]) -> Result<(), String> {
    crate::write_atomic(&path(), &text(list)).map_err(|e| format!("Couldn't save your app: {e}"))
}

/// The person's own app for a provider, with its secret from the keyring.
pub fn get(p: Provider) -> Option<Client> {
    let mut c = read().into_iter().find(|(q, _)| *q == p)?.1;
    c.secret = rivet_xdg::keyring::lookup(&secret_attrs(p)).unwrap_or_default();
    Some(c)
}

/// Whether the person has their own app for a provider (reads no secret).
pub fn has(p: Provider) -> bool {
    get_id(p).is_some()
}

/// The client ID of the person's own app for a provider (reads no secret).
pub fn get_id(p: Provider) -> Option<String> {
    read().into_iter().find(|(q, _)| *q == p).map(|(_, c)| c.id)
}

/// Keep the person's own app for a provider, replacing the one before.
pub fn set(p: Provider, client: &Client) -> Result<(), String> {
    let id = client.id.trim();
    if id.is_empty() {
        return Err("Enter the client ID.".into());
    }
    let secret = client.secret.trim();
    if secret.is_empty() {
        rivet_xdg::keyring::clear(&secret_attrs(p));
    } else {
        rivet_xdg::keyring::store(&format!("Your {} app for Rivet", p.name()), &secret_attrs(p), secret)?;
    }
    let mut list = read();
    list.retain(|(q, _)| *q != p);
    list.push((p, Client { id: id.to_string(), secret: String::new(), audience: client.audience }));
    write(&list)?;
    crate::store::touch();
    Ok(())
}

/// Stop using one's own app for a provider. Sign-ins made with it keep working: each keeps its
/// client ID, and its secret beside it.
pub fn clear(p: Provider) -> Result<(), String> {
    rivet_xdg::keyring::clear(&secret_attrs(p));
    let mut list = read();
    list.retain(|(q, _)| *q != p);
    write(&list)?;
    crate::store::touch();
    Ok(())
}

/// The app a sign-in made with client `id` signs in as: the person's own app as kept here when
/// it's that one (with its secret and accounts), else that ID with `secret`, the secret kept
/// with the sign-in itself.
pub fn resolve(p: Provider, id: &str, secret: Option<String>) -> Client {
    let mut c = match get(p).filter(|c| c.id == id.trim()) {
        Some(c) => c,
        None => Client { id: id.trim().to_string(), ..Default::default() },
    };
    if let Some(s) = secret.filter(|s| !s.is_empty()) {
        c.secret = s;
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_round_trips_and_keeps_one_per_provider() {
        let list = vec![(Provider::Google, Client { id: "g.apps.googleusercontent.com".into(), ..Default::default() }), (Provider::Microsoft, Client { id: "0000-ms".into(), audience: Audience::Personal, ..Default::default() })];
        assert_eq!(parse(&text(&list)), list);
        assert!(!text(&list).contains("secret"), "secrets go in the keyring, never the file");
        let twice = parse("[google]\nid=old\n\n[google]\nid=new\n\n[nowhere]\nid=x\n");
        assert_eq!(twice.len(), 1);
        assert_eq!(twice[0].1.id, "new");
    }
}
