//! Accounts an address book can sync with, in the same shape Rivet Calendar uses. The password,
//! or the token a sign-in gives, is kept in the keyring by the sync that comes later; this only
//! reads and writes the list.
//!
//! That sync is a later pull request. It does not sign in a second time. It finds the sign-in
//! Calendar or Mail already kept (`rivet_accounts::signins`, `~/.config/rivet-accounts/sign-ins`)
//! and asks the provider to add the contacts scopes to that grant:
//!
//! - Google People: `https://www.googleapis.com/auth/contacts`, with `include_granted_scopes` so
//!   the token still serves Calendar and Mail.
//! - Microsoft Graph: `Contacts.ReadWrite`, asked together with the scopes already granted.
//!   Microsoft's token is only what the latest request named, so asking for contacts alone would
//!   drop Calendar and Mail. [`rivet_accounts::Service::incremental`] is that union.
//!
//! A CardDAV server (and Rivet Cloud, which speaks CardDAV) uses a password or the computer's
//! pairing, the same way a CalDAV account does. Each address book on the server becomes a folder
//! here; `.rivet-carddav` will say where it is and what the server's copy was, and `.rivet-synced`
//! will hold the file the two last agreed on, as `.rivet-caldav` does for calendars.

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
    /// Rivet Cloud: signs in as this computer's pairing with the server instead of a password.
    pub cloud: bool,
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
                "kind" if v.trim() == "rivet-cloud" => a.cloud = true,
                "kind" => a.provider = Provider::from_key(v.trim()),
                "client" => a.client = v.trim().to_string(),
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
                None if a.cloud => "kind=rivet-cloud\n".into(),
                None => String::new(),
            };
            let client = if a.client.is_empty() { String::new() } else { format!("client={}\n", a.client) };
            format!("[{}]\n{kind}url={}\nuser={}\nname={}\n{client}\n", a.id, a.url, a.user, a.name)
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
            Account { id: "work".into(), url: "https://carddav.example".into(), user: "ada@example.com".into(), name: "Work".into(), provider: None, client: String::new(), cloud: false },
            Account { id: "google:ada@example.com".into(), url: String::new(), user: "ada@example.com".into(), name: "Ada".into(), provider: Some(Provider::Google), client: String::new(), cloud: false },
        ];
        let back = parse(&text(&list));
        assert_eq!(back, list);
    }
}
