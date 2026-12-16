//! Accounts an address book can sync with, in the same shape Rivet Calendar uses. A CardDAV
//! password is kept in the keyring; a Google or Microsoft account has no secret of its own and
//! uses the sign-in Calendar or Mail already kept (`rivet_accounts::signins`), with the contacts
//! scopes added to that grant rather than a second sign-in ([`crate::sync::add_signed_in`]).

use std::path::PathBuf;

pub use rivet_accounts::oauth::Provider;

/// An account: a server and who to sign in as.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Account {
    pub id: String,
    pub url: String,
    pub user: String,
    pub name: String,
    /// Google or Microsoft, signed in to in the browser; None for a CardDAV server and a password.
    pub provider: Option<Provider>,
    /// The client ID it signs in with when it's someone's own; empty for Rivet's.
    pub client: String,
    /// Burrow Bubble: signs in as this computer's pairing with the server instead of a password.
    pub cloud: bool,
    /// The shared password account it signs in with (`rivet_accounts::passwords`), whose
    /// password is kept there for every app; empty for one with its own.
    pub shared: String,
}

fn accounts_path() -> PathBuf {
    rivet_xdg::places::config_home().join("rivet-contacts/accounts")
}

/// The accounts, from `~/.config/rivet-contacts/accounts`.
pub fn accounts() -> Vec<Account> {
    parse(&std::fs::read_to_string(accounts_path()).unwrap_or_default())
}

pub fn parse(text: &str) -> Vec<Account> {
    let mut out: Vec<Account> = Vec::new();
    for line in text.lines().map(str::trim) {
        if let Some(id) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            out.push(Account { id: id.to_string(), name: id.to_string(), ..Default::default() });
        } else if let (Some(a), Some((k, v))) = (out.last_mut(), line.split_once('=')) {
            match k.trim() {
                "url" => a.url = v.trim().to_string(),
                "user" => a.user = v.trim().to_string(),
                "name" => a.name = v.trim().to_string(),
                "kind" if matches!(v.trim(), "burrow-bubble" | "rivet-cloud") => a.cloud = true,
                "kind" => a.provider = Provider::from_key(v.trim()),
                "client" => a.client = v.trim().to_string(),
                "shared" => a.shared = v.trim().to_string(),
                _ => {}
            }
        }
    }
    out
}

pub fn text(list: &[Account]) -> String {
    list.iter()
        .map(|a| {
            let kind = match a.provider {
                Some(p) => format!("kind={}\n", p.key()),
                None if a.cloud => "kind=burrow-bubble\n".into(),
                None => String::new(),
            };
            let client = if a.client.is_empty() { String::new() } else { format!("client={}\n", a.client) };
            let shared = if a.shared.is_empty() { String::new() } else { format!("shared={}\n", a.shared) };
            format!("[{}]\n{kind}url={}\nuser={}\nname={}\n{client}{shared}\n", a.id, a.url, a.user, a.name)
        })
        .collect()
}

pub fn save(list: &[Account]) -> std::io::Result<()> {
    let p = accounts_path();
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = p.with_extension("new");
    std::fs::write(&tmp, text(list))?;
    std::fs::rename(&tmp, &p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_account_file_round_trips() {
        let list = vec![
            Account { id: "work".into(), url: "https://carddav.example".into(), user: "ada@example.com".into(), name: "Work".into(), provider: None, client: String::new(), cloud: false, shared: "fastmail:ada@example.com".into() },
            Account { id: "google:ada@example.com".into(), url: String::new(), user: "ada@example.com".into(), name: "Ada".into(), provider: Some(Provider::Google), client: String::new(), cloud: false, shared: String::new() },
        ];
        let back = parse(&text(&list));
        assert_eq!(back, list);
    }
}
