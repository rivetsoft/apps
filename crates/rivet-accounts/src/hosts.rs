//! The account providers Rivet knows by name: who they are, the addresses that are theirs, how
//! another app signs in to them (in the browser, with an app password, or either), where an app
//! password is made, and their mail, calendar and contacts servers. What each says is from the
//! provider's own help pages, listed in `docs/accounts.md`.

use crate::oauth::{Provider, Service};

/// A mail server: its name, port, and whether the connection is TLS from the start (else STARTTLS).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MailServer {
    pub host: &'static str,
    pub port: u16,
    pub tls: bool,
}

/// A provider an account can be with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Host {
    /// As the accounts files write it: `icloud`.
    pub key: &'static str,
    /// As people know it: iCloud.
    pub name: &'static str,
    /// The address domains that are its own.
    pub domains: &'static [&'static str],
    /// Signing in in the browser, for Google and Microsoft.
    pub oauth: Option<Provider>,
    /// Where an app password is made, when the provider has them.
    pub app_password: Option<&'static str>,
    /// What an app password reaches: some providers take them for mail only.
    pub password_reaches: &'static [Service],
    pub imap: Option<MailServer>,
    pub smtp: Option<MailServer>,
    /// The CalDAV and CardDAV addresses an app password signs in to.
    pub caldav: Option<&'static str>,
    pub carddav: Option<&'static str>,
}

const fn mail(host: &'static str, port: u16, tls: bool) -> Option<MailServer> {
    Some(MailServer { host, port, tls })
}

pub const GOOGLE: Host = Host {
    key: "google",
    name: "Google",
    domains: &["gmail.com", "googlemail.com"],
    oauth: Some(Provider::Google),
    // Gmail takes app passwords over IMAP and SMTP; Google's CalDAV and CardDAV take only a
    // browser sign-in.
    app_password: Some("https://myaccount.google.com/apppasswords"),
    password_reaches: &[Service::Mail],
    imap: mail("imap.gmail.com", 993, true),
    smtp: mail("smtp.gmail.com", 465, true),
    caldav: None,
    carddav: None,
};

pub const MICROSOFT: Host = Host {
    key: "microsoft",
    name: "Microsoft",
    domains: &["outlook.com", "hotmail.com", "live.com", "msn.com", "passport.com"],
    oauth: Some(Provider::Microsoft),
    // Outlook.com turned passwords off for other apps in September 2024: browser sign-in only.
    app_password: None,
    password_reaches: &[],
    imap: mail("outlook.office365.com", 993, true),
    smtp: mail("smtp-mail.outlook.com", 587, false),
    caldav: None,
    carddav: None,
};

pub const ICLOUD: Host = Host {
    key: "icloud",
    name: "iCloud",
    domains: &["icloud.com", "me.com", "mac.com"],
    oauth: None,
    app_password: Some("https://account.apple.com/account/manage/section/security"),
    password_reaches: &[Service::Mail, Service::Calendar, Service::Contacts],
    imap: mail("imap.mail.me.com", 993, true),
    smtp: mail("smtp.mail.me.com", 587, false),
    caldav: Some("https://caldav.icloud.com"),
    carddav: Some("https://contacts.icloud.com"),
};

pub const YAHOO: Host = Host {
    key: "yahoo",
    name: "Yahoo",
    domains: &["yahoo.com", "ymail.com", "rocketmail.com"],
    oauth: None,
    app_password: Some("https://login.yahoo.com/account/security"),
    password_reaches: &[Service::Mail, Service::Calendar],
    imap: mail("imap.mail.yahoo.com", 993, true),
    smtp: mail("smtp.mail.yahoo.com", 465, true),
    caldav: Some("https://caldav.calendar.yahoo.com"),
    carddav: None,
};

pub const AOL: Host = Host { key: "aol", name: "AOL", domains: &["aol.com"], oauth: None, app_password: Some("https://login.aol.com/account/security"), password_reaches: &[Service::Mail], imap: mail("imap.aol.com", 993, true), smtp: mail("smtp.aol.com", 465, true), caldav: None, carddav: None };

pub const FASTMAIL: Host = Host {
    key: "fastmail",
    name: "Fastmail",
    domains: &["fastmail.com", "fastmail.fm"],
    oauth: None,
    app_password: Some("https://app.fastmail.com/settings/security"),
    password_reaches: &[Service::Mail, Service::Calendar, Service::Contacts],
    imap: mail("imap.fastmail.com", 993, true),
    smtp: mail("smtp.fastmail.com", 465, true),
    caldav: Some("https://caldav.fastmail.com/"),
    carddav: Some("https://carddav.fastmail.com/"),
};

/// Any other server, by its address and a password.
pub const OTHER: Host = Host { key: "other", name: "Other", domains: &[], oauth: None, app_password: None, password_reaches: &[Service::Mail, Service::Calendar, Service::Contacts], imap: None, smtp: None, caldav: None, carddav: None };

/// Every provider known by name, in the order the setup lists them; Other is last.
pub const ALL: [Host; 7] = [GOOGLE, MICROSOFT, ICLOUD, YAHOO, FASTMAIL, AOL, OTHER];

impl Host {
    pub fn by_key(key: &str) -> Option<Host> {
        ALL.iter().copied().find(|h| h.key == key)
    }

    /// The provider an address is with, when it's one known by name. Yahoo has an address
    /// domain per country (yahoo.co.uk), and so do Outlook.com and Hotmail.
    pub fn for_address(address: &str) -> Option<Host> {
        let domain = address.rsplit_once('@')?.1.trim().to_ascii_lowercase();
        if let Some(h) = ALL.iter().find(|h| h.domains.contains(&domain.as_str())) {
            return Some(*h);
        }
        if domain.starts_with("yahoo.") {
            return Some(YAHOO);
        }
        if ["outlook.", "hotmail.", "live."].iter().any(|p| domain.starts_with(p)) {
            return Some(MICROSOFT);
        }
        None
    }

    /// The host for a browser sign-in provider.
    pub fn for_provider(p: Provider) -> Host {
        match p {
            Provider::Google => GOOGLE,
            Provider::Microsoft => MICROSOFT,
        }
    }

    /// Whether an app password (or, for Other, a password) reaches what `service`'s app needs.
    pub fn password_for(&self, service: Service) -> bool {
        (self.app_password.is_some() || self.key == OTHER.key) && self.password_reaches.contains(&service)
    }

    /// Whether `service`'s app can use this provider at all: in the browser or with a password.
    pub fn serves(&self, service: Service) -> bool {
        self.oauth.is_some() || self.password_for(service)
    }

    /// The server a password account of this provider uses for `service`, as an address.
    pub fn dav(&self, service: Service) -> Option<&'static str> {
        match service {
            Service::Calendar => self.caldav,
            Service::Contacts => self.carddav,
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_find_their_provider() {
        assert_eq!(Host::for_address("Someone@GMail.com"), Some(GOOGLE));
        assert_eq!(Host::for_address("a@yahoo.co.uk"), Some(YAHOO));
        assert_eq!(Host::for_address("a@outlook.de"), Some(MICROSOFT));
        assert_eq!(Host::for_address("a@me.com"), Some(ICLOUD));
        assert_eq!(Host::for_address("a@example.org"), None);
        assert_eq!(Host::for_address("no address"), None);
    }

    #[test]
    fn what_an_app_password_reaches() {
        assert!(GOOGLE.password_for(Service::Mail));
        assert!(!GOOGLE.password_for(Service::Calendar), "Google's CalDAV takes only a browser sign-in");
        assert!(!GOOGLE.password_for(Service::Contacts), "and so does its CardDAV");
        assert!(!MICROSOFT.password_for(Service::Mail), "Outlook.com turned passwords off");
        assert!(MICROSOFT.serves(Service::Mail));
        assert!(ICLOUD.password_for(Service::Contacts) && ICLOUD.dav(Service::Contacts).is_some());
        assert!(YAHOO.password_for(Service::Calendar) && !YAHOO.serves(Service::Contacts));
        assert!(OTHER.password_for(Service::Calendar));
        assert_eq!(Host::by_key("fastmail"), Some(FASTMAIL));
        assert_eq!(ALL.last().map(|h| h.key), Some("other"));
    }
}
