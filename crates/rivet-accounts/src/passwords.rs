//! Accounts that sign in with a password, usually an app password made on the provider's
//! website (iCloud, Fastmail, Yahoo, Gmail's mail), added once and used by every Rivet app that
//! reaches them: Mail over IMAP and SMTP, Calendar over CalDAV, Contacts over CardDAV.
//!
//! The list is in `~/.config/rivet-accounts/passwords` (`[id]` then `key=value` lines), the
//! password in the keyring (`service=rivet-accounts account=ID kind=password`). `apps=` lists the
//! apps using it; an app that lets go leaves it for the others.

use crate::hosts::{Host, MailServer};
use crate::oauth::Service;

/// An account that signs in with a password.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PasswordAccount {
    /// `icloud:rivet@icloud.com`: the provider and the user name, lower case.
    pub id: String,
    /// The provider's key in [`crate::hosts`], `other` for any other server.
    pub host: String,
    /// The name it signs in with, usually the address.
    pub user: String,
    /// The mail address, when it isn't the user name (a mail server that signs in by name).
    pub address: String,
    /// Its mail servers, as `host:port:tls`, `host:port:starttls` or `host:port:plain`; empty when
    /// it has none.
    pub imap: String,
    pub smtp: String,
    /// Its CalDAV and CardDAV addresses; empty when it has none.
    pub caldav: String,
    pub carddav: String,
    /// The apps using it.
    pub apps: Vec<Service>,
}

impl PasswordAccount {
    /// A new account at a provider known by name, with its servers.
    pub fn at(host: &Host, user: &str) -> PasswordAccount {
        let server = |s: Option<MailServer>| s.map(|s| format!("{}:{}:{}", s.host, s.port, if s.tls { "tls" } else { "starttls" })).unwrap_or_default();
        PasswordAccount {
            id: id_for(host.key, user),
            host: host.key.to_string(),
            user: user.trim().to_string(),
            address: String::new(),
            imap: server(host.imap),
            smtp: server(host.smtp),
            caldav: host.caldav.unwrap_or("").to_string(),
            carddav: host.carddav.unwrap_or("").to_string(),
            apps: Vec::new(),
        }
    }

    /// The mail address: the user name unless it has one of its own.
    pub fn email(&self) -> &str {
        if self.address.is_empty() { &self.user } else { &self.address }
    }

    pub fn host(&self) -> Host {
        Host::by_key(&self.host).unwrap_or(crate::hosts::OTHER)
    }

    /// Whether it reaches what `service`'s app needs.
    pub fn reaches(&self, service: Service) -> bool {
        match service {
            Service::Mail => !self.imap.is_empty() && !self.smtp.is_empty(),
            Service::Calendar => !self.caldav.is_empty(),
            Service::Contacts => !self.carddav.is_empty(),
            Service::Rivets => false,
        }
    }
}

/// A mail server written `host:port:security`: its name, port, and `tls` (TLS from the start),
/// `starttls` or `plain` (no encryption, for a server on this computer).
pub fn mail_server(s: &str) -> Option<(String, u16, &str)> {
    let mut parts = s.rsplitn(3, ':');
    let security = parts.next().filter(|x| ["tls", "starttls", "plain"].contains(x))?;
    let port = parts.next()?.parse().ok()?;
    let host = parts.next()?.to_string();
    Some((host, port, security))
}

pub fn id_for(host: &str, user: &str) -> String {
    format!("{}:{}", host, user.trim().to_lowercase())
}

fn path() -> std::path::PathBuf {
    crate::dir().join("passwords")
}

fn password_attrs(id: &str) -> [(&str, &str); 3] {
    [("service", "rivet-accounts"), ("account", id), ("kind", "password")]
}

pub fn parse(text: &str) -> Vec<PasswordAccount> {
    let mut out: Vec<PasswordAccount> = Vec::new();
    for line in text.lines().map(str::trim) {
        if let Some(id) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            out.push(PasswordAccount { id: id.to_string(), ..Default::default() });
        } else if let (Some(a), Some((k, v))) = (out.last_mut(), line.split_once('=')) {
            let v = v.trim().to_string();
            match k.trim() {
                "host" => a.host = v,
                "user" => a.user = v,
                "address" => a.address = v,
                "imap" => a.imap = v,
                "smtp" => a.smtp = v,
                "caldav" => a.caldav = v,
                "carddav" => a.carddav = v,
                "apps" => a.apps = v.split(',').filter_map(|s| Service::from_key(s.trim())).collect(),
                _ => {}
            }
        }
    }
    out.retain(|a| !a.user.is_empty() && !a.host.is_empty());
    out
}

pub fn text(list: &[PasswordAccount]) -> String {
    list.iter()
        .map(|a| {
            let apps: Vec<&str> = a.apps.iter().map(|s| s.key()).collect();
            let mut t = format!("[{}]\nhost={}\nuser={}\n", a.id, a.host, a.user);
            for (k, v) in [("address", &a.address), ("imap", &a.imap), ("smtp", &a.smtp), ("caldav", &a.caldav), ("carddav", &a.carddav)] {
                if !v.is_empty() {
                    t.push_str(&format!("{k}={v}\n"));
                }
            }
            t.push_str(&format!("apps={}\n\n", apps.join(",")));
            t
        })
        .collect()
}

pub fn list() -> Vec<PasswordAccount> {
    parse(&std::fs::read_to_string(path()).unwrap_or_default())
}

fn save(list: &[PasswordAccount]) -> Result<(), String> {
    crate::write_atomic(&path(), &text(list)).map_err(|e| format!("Couldn't save the account: {e}"))?;
    crate::store::touch();
    Ok(())
}

pub fn find(id: &str) -> Option<PasswordAccount> {
    list().into_iter().find(|a| a.id == id)
}

/// The account's password, from the keyring.
pub fn password(id: &str) -> Option<String> {
    rivet_xdg::keyring::lookup(&password_attrs(id))
}

/// Keep an account and its password, for `service`'s app when given. An account already kept
/// under the same id keeps its other apps and takes the new servers and password.
pub fn keep(account: &PasswordAccount, password: &str, service: Option<Service>) -> Result<PasswordAccount, String> {
    let mut a = account.clone();
    a.id = id_for(&a.host, &a.user);
    let mut all = list();
    if let Some(old) = all.iter().find(|o| o.id == a.id) {
        for s in &old.apps {
            if !a.apps.contains(s) {
                a.apps.push(*s);
            }
        }
    }
    if let Some(s) = service
        && !a.apps.contains(&s)
    {
        a.apps.push(s);
    }
    rivet_xdg::keyring::store(&format!("Rivet password for {}", a.user), &password_attrs(&a.id), password)?;
    all.retain(|o| o.id != a.id);
    all.push(a.clone());
    crate::store::unremove(&a.id);
    save(&all)?;
    Ok(a)
}

/// A new password for an account kept already (it was changed on the provider's website).
pub fn set_password(id: &str, password: &str) -> Result<(), String> {
    let a = find(id).ok_or("That account is gone.")?;
    rivet_xdg::keyring::store(&format!("Rivet password for {}", a.user), &password_attrs(id), password)?;
    crate::store::touch();
    Ok(())
}

/// `service`'s app starts using an account another app or the Online Accounts page added.
pub fn adopt(id: &str, service: Service) -> Result<PasswordAccount, String> {
    let mut all = list();
    let a = all.iter_mut().find(|a| a.id == id).ok_or("That account is gone.")?;
    if !a.apps.contains(&service) {
        a.apps.push(service);
    }
    let a = a.clone();
    save(&all)?;
    Ok(a)
}

/// `service`'s app stops using an account. It stays for the other apps and on the Online Accounts page;
/// removing it there removes it from all of them.
pub fn release(id: &str, service: Service) {
    let mut all = list();
    if let Some(a) = all.iter_mut().find(|a| a.id == id) {
        a.apps.retain(|s| *s != service);
        let _ = save(&all);
    }
}

/// Remove an account and its password, for every app.
pub(crate) fn remove(id: &str) -> Result<(), String> {
    rivet_xdg::keyring::clear(&password_attrs(id));
    let mut all = list();
    all.retain(|a| a.id != id);
    save(&all)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hosts::{FASTMAIL, ICLOUD};

    #[test]
    fn the_list_round_trips_with_each_providers_servers() {
        let mut a = PasswordAccount::at(&ICLOUD, "Rivet@iCloud.com");
        a.apps = vec![Service::Mail, Service::Contacts];
        assert_eq!(a.id, "icloud:rivet@icloud.com");
        assert_eq!(a.imap, "imap.mail.me.com:993:tls");
        assert_eq!(a.smtp, "smtp.mail.me.com:587:starttls");
        assert_eq!(parse(&text(std::slice::from_ref(&a))), vec![a.clone()]);
        assert!(!text(&[a.clone()]).contains("password"), "the password is in the keyring only");
        assert!(a.reaches(Service::Calendar) && a.reaches(Service::Mail));
        assert_eq!(mail_server(&a.smtp), Some(("smtp.mail.me.com".into(), 587, "starttls")));
        let f = PasswordAccount::at(&FASTMAIL, "sam@fastmail.com");
        assert_eq!(f.carddav, "https://carddav.fastmail.com/");
        assert_eq!(parse("[x]\nhost=other\n\n[y]\nuser=a\n"), Vec::new());
    }
}
