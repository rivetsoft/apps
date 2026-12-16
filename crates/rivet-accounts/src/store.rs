//! Every account added on this computer, as one list: sign-ins in the browser (`signins`) and
//! accounts with a password (`passwords`). Each Rivet app, Rivet Manager's Online Accounts page and Rivet
//! Shell's read and write the same files and keyring, so an account added in one is there in the
//! others, and running apps watch [`stamp`] to see a change.
//!
//! An account removed here is gone for every app: `removed` lists its id, so an app that still
//! has it lets go of it (its own copy of the calendars or mail) the next time it looks.

use crate::hosts::Host;
use crate::oauth::{Provider, Service};
use crate::passwords::{self, PasswordAccount};
use crate::signins::{self, SignIn};

/// How an account signs in.
#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    /// In the browser, as Rivet's app or the person's own.
    SignIn(SignIn),
    /// With a password, usually an app password.
    Password(PasswordAccount),
}

/// An account, as the Online Accounts page and each app's setup list it.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub id: String,
    pub user: String,
    pub host: Host,
    pub kind: Kind,
}

/// The apps that can use an account, in the order Accounts names them.
pub const SERVICES: [Service; 4] = [Service::Mail, Service::Calendar, Service::Contacts, Service::Rivets];

impl Entry {
    /// The apps using it.
    pub fn apps(&self) -> &[Service] {
        match &self.kind {
            Kind::SignIn(s) => &s.apps,
            Kind::Password(p) => &p.apps,
        }
    }

    /// Whether it signs in with the person's own app.
    pub fn own_app(&self) -> bool {
        matches!(&self.kind, Kind::SignIn(s) if !s.client.is_empty())
    }

    /// What it reaches now: what a sign-in's grant covers, or a password account's servers.
    pub fn reaches(&self, service: Service) -> bool {
        match &self.kind {
            Kind::SignIn(s) => s.covers(service),
            Kind::Password(p) => p.reaches(service),
        }
    }

    /// Whether `service`'s app can use it: a password account that reaches it, or any sign-in at
    /// a provider `service` signs in to (it grows to cover what's missing, with one consent).
    pub fn usable_for(&self, service: Service) -> bool {
        match &self.kind {
            Kind::SignIn(s) => service != Service::Rivets || s.provider == Some(Provider::Google),
            Kind::Password(p) => p.reaches(service),
        }
    }
}

/// Every account, sign-ins first.
pub fn all() -> Vec<Entry> {
    let mut out: Vec<Entry> = signins::list().into_iter().filter_map(|s| Some(Entry { id: s.id.clone(), user: s.user.clone(), host: Host::for_provider(s.provider?), kind: Kind::SignIn(s) })).collect();
    out.extend(passwords::list().into_iter().map(|p| Entry { id: p.id.clone(), user: p.user.clone(), host: p.host(), kind: Kind::Password(p) }));
    out
}

/// The accounts `service`'s app can use.
pub fn usable(service: Service) -> Vec<Entry> {
    all().into_iter().filter(|e| e.usable_for(service)).collect()
}

pub fn find(id: &str) -> Option<Entry> {
    all().into_iter().find(|e| e.id == id)
}

/// Remove an account for every app: its sign-in or password and its secrets. The apps using it
/// let go of it when they next look ([`is_removed`]).
pub fn remove(id: &str) -> Result<(), String> {
    if signins::list().iter().any(|s| s.id == id) {
        signins::remove(id)?;
    } else {
        passwords::remove(id)?;
    }
    let mut gone = removed();
    if !gone.iter().any(|g| g == id) {
        gone.push(id.to_string());
    }
    crate::write_atomic(&removed_path(), &(gone.join("\n") + "\n")).map_err(|e| e.to_string())?;
    touch();
    Ok(())
}

fn removed_path() -> std::path::PathBuf {
    crate::dir().join("removed")
}

/// The ids of accounts removed on the Online Accounts page (or by another app) for every app.
pub fn removed() -> Vec<String> {
    std::fs::read_to_string(removed_path()).unwrap_or_default().lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect()
}

/// Whether an account was removed for every app, so an app still holding it should let go.
pub fn is_removed(id: &str) -> bool {
    removed().iter().any(|g| g == id)
}

/// An account added again is no longer removed.
pub(crate) fn unremove(id: &str) {
    let gone = removed();
    if gone.iter().any(|g| g == id) {
        let rest: Vec<String> = gone.into_iter().filter(|g| g != id).collect();
        let _ = crate::write_atomic(&removed_path(), &rest.iter().map(|g| format!("{g}\n")).collect::<String>());
    }
}

fn changed_path() -> std::path::PathBuf {
    crate::dir().join("changed")
}

/// Mark the accounts as changed, for a change the files don't show (a new password).
pub(crate) fn touch() {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let _ = crate::write_atomic(&changed_path(), &format!("{now}\n"));
}

/// Changes whenever an account is added, changed or removed, by any app: running apps compare it
/// every few seconds and look again when it moves.
pub fn stamp() -> u64 {
    let d = crate::dir();
    ["sign-ins", "passwords", "clients", "removed", "changed"].iter().filter_map(|f| std::fs::metadata(d.join(f)).ok()?.modified().ok()).filter_map(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|t| t.as_nanos() as u64).fold(0u64, |a, t| a.wrapping_mul(31).wrapping_add(t))
}
