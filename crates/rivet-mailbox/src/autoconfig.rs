//! Finding a mail provider's servers from an address: a list of the common ones, then the
//! Thunderbird project's database of providers (ISPDB) and the domain's own autoconfig file, then
//! a guess (`imap.` and `smtp.` the domain).

use rivet_accounts::Provider;

use crate::account::{Security, Server};

/// Servers found for an address.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub imap: Server,
    pub smtp: Server,
    /// A provider whose accounts sign in in the browser.
    pub provider: Option<Provider>,
    /// Signed in to with the part of the address before the @ (else the whole address).
    pub local_user: bool,
    /// Only guessed from the domain: worth checking.
    pub guessed: bool,
}

fn found(imap: (&str, u16, Security), smtp: (&str, u16, Security), provider: Option<Provider>) -> Found {
    Found { imap: Server::new(imap.0, imap.1, imap.2), smtp: Server::new(smtp.0, smtp.1, smtp.2), provider, local_user: false, guessed: false }
}

/// The domain of an address, lower case.
pub fn domain(email: &str) -> Option<String> {
    let (local, d) = email.trim().rsplit_once('@')?;
    (!local.is_empty() && d.contains('.')).then(|| d.to_ascii_lowercase())
}

/// The common providers, by domain.
pub fn known(email: &str) -> Option<Found> {
    use Security::{StartTls, Tls};
    let d = domain(email)?;
    let f = match d.as_str() {
        "gmail.com" | "googlemail.com" => found(("imap.gmail.com", 993, Tls), ("smtp.gmail.com", 465, Tls), Some(Provider::Google)),
        "outlook.com" | "hotmail.com" | "live.com" | "msn.com" | "passport.com" => found(("outlook.office365.com", 993, Tls), ("smtp-mail.outlook.com", 587, StartTls), Some(Provider::Microsoft)),
        d if d.starts_with("outlook.") || d.starts_with("hotmail.") || d.starts_with("live.") => found(("outlook.office365.com", 993, Tls), ("smtp-mail.outlook.com", 587, StartTls), Some(Provider::Microsoft)),
        "yahoo.com" | "ymail.com" | "rocketmail.com" => found(("imap.mail.yahoo.com", 993, Tls), ("smtp.mail.yahoo.com", 465, Tls), None),
        d if d.starts_with("yahoo.") => found(("imap.mail.yahoo.com", 993, Tls), ("smtp.mail.yahoo.com", 465, Tls), None),
        "icloud.com" | "me.com" | "mac.com" => found(("imap.mail.me.com", 993, Tls), ("smtp.mail.me.com", 587, StartTls), None),
        "fastmail.com" | "fastmail.fm" => found(("imap.fastmail.com", 993, Tls), ("smtp.fastmail.com", 465, Tls), None),
        "aol.com" => found(("imap.aol.com", 993, Tls), ("smtp.aol.com", 465, Tls), None),
        "gmx.com" => found(("imap.gmx.com", 993, Tls), ("mail.gmx.com", 587, StartTls), None),
        "gmx.net" | "gmx.de" | "gmx.at" | "gmx.ch" => found(("imap.gmx.net", 993, Tls), ("mail.gmx.net", 587, StartTls), None),
        "zoho.com" | "zohomail.com" => found(("imap.zoho.com", 993, Tls), ("smtp.zoho.com", 465, Tls), None),
        "mailbox.org" => found(("imap.mailbox.org", 993, Tls), ("smtp.mailbox.org", 465, Tls), None),
        "posteo.de" | "posteo.net" => found(("posteo.de", 993, Tls), ("posteo.de", 465, Tls), None),
        "yandex.com" | "yandex.ru" => found(("imap.yandex.com", 993, Tls), ("smtp.yandex.com", 465, Tls), None),
        _ => return None,
    };
    Some(f)
}

/// The text inside the first `<tag>…</tag>` in `s`.
fn tag<'a>(s: &'a str, name: &str) -> Option<&'a str> {
    let open = format!("<{name}>");
    let a = s.find(&open)? + open.len();
    let b = s[a..].find(&format!("</{name}>"))? + a;
    Some(s[a..b].trim())
}

/// The first server of a type in an autoconfig file (`<incomingServer type="imap">`).
fn server_in(xml: &str, element: &str, kind: &str) -> Option<(Server, bool)> {
    let mut rest = xml;
    while let Some(i) = rest.find(&format!("<{element}")) {
        let block_end = rest[i..].find(&format!("</{element}>")).map(|e| i + e)?;
        let head_end = rest[i..].find('>').map(|e| i + e)?;
        let head = &rest[i..head_end];
        let block = &rest[head_end..block_end];
        if head.contains(&format!("type=\"{kind}\"")) {
            let host = tag(block, "hostname")?;
            let port = tag(block, "port")?.parse().ok()?;
            let security = match tag(block, "socketType").unwrap_or("SSL") {
                "STARTTLS" => Security::StartTls,
                "plain" => Security::Plain,
                _ => Security::Tls,
            };
            let local = tag(block, "username").is_some_and(|u| u.contains("%EMAILLOCALPART%"));
            return Some((Server::new(host, port, security), local));
        }
        rest = &rest[block_end..];
    }
    None
}

/// The servers in an autoconfig file (Thunderbird's format, clientConfig 1.1).
pub fn parse_autoconfig(xml: &str) -> Option<Found> {
    let (imap, local) = server_in(xml, "incomingServer", "imap")?;
    let (smtp, _) = server_in(xml, "outgoingServer", "smtp")?;
    // Never offer a plain connection found on the internet.
    if imap.security == Security::Plain || smtp.security == Security::Plain {
        return None;
    }
    Some(Found { imap, smtp, provider: None, local_user: local, guessed: false })
}

/// The servers for an address: the common providers, then the providers' database and the
/// domain's own file (over the network), then a guess.
pub fn lookup(email: &str) -> Result<Found, String> {
    if let Some(f) = known(email) {
        return Ok(f);
    }
    let d = domain(email).ok_or("That doesn't look like an email address.")?;
    let login = rivet_accounts::http::Login::default();
    for url in [format!("https://autoconfig.thunderbird.net/v1.1/{d}"), format!("https://autoconfig.{d}/mail/config-v1.1.xml?emailaddress={}", rivet_accounts::oauth::encode(email.trim()))] {
        if let Ok(r) = rivet_accounts::http::request("GET", &url, &login, &[], None)
            && r.ok()
            && let Some(f) = parse_autoconfig(&r.body)
        {
            return Ok(f);
        }
    }
    Ok(Found { imap: Server::new(&format!("imap.{d}"), 993, Security::Tls), smtp: Server::new(&format!("smtp.{d}"), 587, Security::StartTls), provider: None, local_user: false, guessed: true })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn common_providers_are_known() {
        let g = known("someone@gmail.com").unwrap();
        assert_eq!((g.imap.host.as_str(), g.smtp.port, g.provider), ("imap.gmail.com", 465, Some(Provider::Google)));
        assert_eq!(known("a@outlook.de").unwrap().provider, Some(Provider::Microsoft));
        assert_eq!(known("a@icloud.com").unwrap().smtp.security, Security::StartTls);
        assert!(known("a@example.org").is_none());
        assert!(domain("not-an-address").is_none());
    }

    #[test]
    fn autoconfig_files_are_read() {
        let xml = r#"<?xml version="1.0"?><clientConfig version="1.1"><emailProvider id="example.org">
          <incomingServer type="pop3"><hostname>pop.example.org</hostname><port>995</port><socketType>SSL</socketType></incomingServer>
          <incomingServer type="imap"><hostname>mail.example.org</hostname><port>143</port><socketType>STARTTLS</socketType><username>%EMAILLOCALPART%</username></incomingServer>
          <outgoingServer type="smtp"><hostname>smtp.example.org</hostname><port>465</port><socketType>SSL</socketType><username>%EMAILADDRESS%</username></outgoingServer>
        </emailProvider></clientConfig>"#;
        let f = parse_autoconfig(xml).unwrap();
        assert_eq!(f.imap, Server::new("mail.example.org", 143, Security::StartTls));
        assert_eq!(f.smtp, Server::new("smtp.example.org", 465, Security::Tls));
        assert!(f.local_user);
        assert!(parse_autoconfig(&xml.replace("STARTTLS", "plain")).is_none());
    }
}
