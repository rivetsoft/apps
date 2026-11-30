//! Sync problems, one line per account and reason. Several calendars that failed for the same
//! reason share a line.

use rivet_cal::caldav::{Account, SyncFailure};
use rivet_cal::oauth::Provider;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fix {
    SignIn,
    Retry,
    Stop,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    pub account: String,
    pub who: String,
    pub working: bool,
    pub text: String,
    pub detail: String,
    pub fix: Option<Fix>,
}

/// A sign-in the server turned down, rather than the server being out of reach.
fn sign_in_words(error: &str) -> bool {
    ["didn't sign in", "signed this account out", "isn't signed in", "when signing in", "didn't take the sign-in", "isn't in the keyring"].iter().any(|w| error.contains(w))
}

fn calendars(n: usize) -> String {
    if n == 1 { "1 calendar".into() } else { format!("{n} calendars") }
}

fn provider_name(provider: Option<Provider>, error: &str) -> &'static str {
    match provider {
        Some(p) => p.name(),
        None if error.contains("Microsoft") => "Microsoft",
        _ => "Google",
    }
}

/// The lines for a sync: calendars of one account that failed for the same reason are one line.
pub fn from_sync(failures: &[SyncFailure], accounts: &[Account]) -> Vec<Notice> {
    let mut groups: Vec<(String, String, Vec<String>)> = Vec::new();
    for f in failures {
        if let Some(g) = groups.iter_mut().find(|g| g.0 == f.account && g.1 == f.error) {
            if !g.2.contains(&f.calendar) {
                g.2.push(f.calendar.clone());
            }
        } else {
            groups.push((f.account.clone(), f.error.clone(), vec![f.calendar.clone()]));
        }
    }
    groups
        .into_iter()
        .map(|(id, error, calendars_named)| {
            let account = accounts.iter().find(|a| a.id == id);
            let provider = account.and_then(|a| a.provider);
            let who = account
                .map(|a| {
                    if a.user.contains('@') {
                        a.user.clone()
                    } else if !a.name.is_empty() {
                        a.name.clone()
                    } else {
                        a.id.clone()
                    }
                })
                .unwrap_or_else(|| calendars_named.iter().find(|n| !n.is_empty()).cloned().unwrap_or_else(|| "Calendar".into()));
            let count = calendars_named.len();
            let (text, fix) = if error.contains("client ID") {
                (format!("This copy of Calendar can't sign in to {}. Remove the account and add it again with your own client ID.", provider_name(provider, &error)), None)
            } else if provider.is_some() && (sign_in_words(&error) || error.contains("didn't take")) {
                let name = provider_name(provider, &error);
                let text = if count == 1 { format!("{name} didn't accept Calendar's sign-in. Sign in again to keep this calendar up to date.") } else { format!("{name} didn't accept Calendar's sign-in, so {count} calendars couldn't sync. Sign in again to keep them up to date.") };
                (text, Some(Fix::SignIn))
            } else if provider.is_none() && (sign_in_words(&error) || error.contains("didn't take")) {
                ("Calendar couldn't sign in with this account's password. Remove the account and add it again.".into(), None)
            } else {
                (format!("{} couldn't sync. Calendar tries again in 5 minutes.", calendars(count)), Some(Fix::Retry))
            };
            Notice { account: id, who, working: false, text, detail: error, fix }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn google(id: &str, user: &str) -> Account {
        Account { id: id.into(), user: user.into(), name: user.into(), provider: Some(Provider::Google), ..Default::default() }
    }

    fn fail(account: &str, calendar: &str, error: &str) -> SyncFailure {
        SyncFailure { account: account.into(), calendar: calendar.into(), error: error.into() }
    }

    #[test]
    fn same_reason_is_one_line_per_account() {
        let accounts = vec![google("home", "rivet@example.com"), google("work", "rivet@work.example")];
        let failures =
            vec![fail("home", "Personal", "The server didn't answer."), fail("home", "Family", "The server didn't answer."), fail("home", "Holidays", "The server didn't answer."), fail("home", "Birthdays", "The server didn't answer."), fail("work", "Work", "Google didn't sign in: invalid_grant")];
        let lines = from_sync(&failures, &accounts);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].who, "rivet@example.com");
        assert_eq!(lines[0].text, "4 calendars couldn't sync. Calendar tries again in 5 minutes.");
        assert_eq!(lines[0].detail, "The server didn't answer.");
        assert_eq!(lines[0].fix, Some(Fix::Retry));
        assert_eq!(lines[1].who, "rivet@work.example");
        assert!(lines[1].text.contains("Sign in again"));
        assert_eq!(lines[1].fix, Some(Fix::SignIn));
    }

    #[test]
    fn a_missing_client_is_not_a_sign_in() {
        let accounts = vec![google("home", "rivet@example.com")];
        let error = "This build has no Google client ID: remove the account and add it again with your own.";
        let lines = from_sync(&[fail("home", "Personal", error)], &accounts);
        assert_eq!(lines.len(), 1);
        assert!(lines[0].fix.is_none(), "signing in again can't help a build with no client");
        assert!(lines[0].text.contains("your own client ID"));
        assert!(!lines[0].text.contains("This build has no"));
        assert_eq!(lines[0].detail, error);
    }

    #[test]
    fn a_turned_down_token_offers_sign_in_again() {
        let accounts = vec![google("home", "rivet@example.com")];
        for error in ["Google signed this account out: remove it and add it again.", "It isn't signed in: remove the account and add it again.", "The server didn't take the user name and password."] {
            let lines = from_sync(&[fail("home", "Personal", error)], &accounts);
            assert_eq!(lines[0].fix, Some(Fix::SignIn), "{error}");
        }
        let password = Account { id: "dav".into(), user: "sam".into(), name: "Nextcloud".into(), url: "https://cloud.example".into(), ..Default::default() };
        let lines = from_sync(&[fail("dav", "Work", "The server didn't take the user name and password.")], &[password]);
        assert!(lines[0].fix.is_none());
        assert!(lines[0].text.contains("password"));
    }
}
