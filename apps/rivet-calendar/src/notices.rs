//! Sync problems, one line per account and reason. Several calendars that failed for the same
//! reason share a line.

use rivet_cal::caldav::{Account, Error, SyncFailure};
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

use crate::t;

fn provider_name(provider: Option<Provider>, error: &str) -> &'static str {
    match provider {
        Some(p) => p.name(),
        None if error.contains("Microsoft") => "Microsoft",
        _ => "Google",
    }
}

/// The lines for a sync: calendars of one account that failed for the same reason are one line.
pub fn from_sync(failures: &[SyncFailure], accounts: &[Account]) -> Vec<Notice> {
    let mut groups: Vec<(String, Error, Vec<String>)> = Vec::new();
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
                .unwrap_or_else(|| calendars_named.iter().find(|n| !n.is_empty()).cloned().unwrap_or_else(|| t!("field-calendar").into()));
            let count = calendars_named.len();
            // A sign-in turned down, rather than the server being out of reach.
            let sign_in = rivet_cal::caldav::sign_in_failed(&error);
            let (text, fix) = if rivet_cal::caldav::no_client(&error.message) {
                (t!("notice-no-client", provider = provider_name(provider, &error.message)), None)
            } else if provider.is_some() && sign_in {
                (t!("notice-sign-in", provider = provider_name(provider, &error.message), count = count), Some(Fix::SignIn))
            } else if provider.is_none() && sign_in {
                (t!("notice-password").into(), None)
            } else {
                (t!("notice-retry", count = count), Some(Fix::Retry))
            };
            Notice { account: id, who, working: false, text, detail: error.message, fix }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_cal::caldav::ErrorKind;

    fn google(id: &str, user: &str) -> Account {
        Account { id: id.into(), user: user.into(), name: user.into(), provider: Some(Provider::Google), ..Default::default() }
    }

    fn fail(account: &str, calendar: &str, error: &str) -> SyncFailure {
        SyncFailure { account: account.into(), calendar: calendar.into(), error: error.into() }
    }

    /// A failure rivet-accounts gave a kind.
    fn signing_in(kind: ErrorKind, account: &str, calendar: &str, error: &str) -> SyncFailure {
        SyncFailure { error: Error::new(kind, error), ..fail(account, calendar, error) }
    }

    #[test]
    fn same_reason_is_one_line_per_account() {
        let accounts = vec![google("home", "rivet@example.com"), google("work", "rivet@work.example")];
        let failures = vec![
            fail("home", "Personal", "The server didn't answer."),
            fail("home", "Family", "The server didn't answer."),
            fail("home", "Holidays", "The server didn't answer."),
            fail("home", "Birthdays", "The server didn't answer."),
            signing_in(ErrorKind::Refused, "work", "Work", "Google didn't sign in: invalid_grant"),
        ];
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
        let turned_down = [(ErrorKind::SignedOut, "Google signed this account out: remove it and add it again."), (ErrorKind::NotSignedIn, "It isn't signed in: remove the account and add it again."), (ErrorKind::Other, "The server didn't take the user name and password.")];
        for (kind, error) in turned_down {
            let lines = from_sync(&[signing_in(kind, "home", "Personal", error)], &accounts);
            assert_eq!(lines[0].fix, Some(Fix::SignIn), "{error}");
        }
        let password = Account { id: "dav".into(), user: "sam".into(), name: "Nextcloud".into(), url: "https://cloud.example".into(), ..Default::default() };
        let lines = from_sync(&[fail("dav", "Work", "The server didn't take the user name and password.")], &[password]);
        assert!(lines[0].fix.is_none());
        assert!(lines[0].text.contains("password"));
    }
}
