//! Mail accounts: who to send as, where the IMAP and SMTP servers are, and how to sign in to
//! them, with a password kept in the keyring or a Google or Microsoft sign-in shared with Rivet
//! Calendar (`rivet_accounts::signins`). The list is in `~/.config/rivet-mail/accounts`, as
//! `[id]` then `key=value` lines; keys it doesn't know are skipped, so a newer file still loads.

use std::path::PathBuf;

use rivet_accounts::{Error, ErrorKind, Provider, Service, signins};

/// How a connection is made secure.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Security {
    /// TLS from the start (IMAP on 993, SMTP on 465).
    #[default]
    Tls,
    /// A plain connection made secure with STARTTLS (SMTP on 587, IMAP on 143).
    StartTls,
    /// No TLS at all: only for a server on this computer (a bridge, a test server).
    Plain,
}

impl Security {
    pub fn key(self) -> &'static str {
        match self {
            Security::Tls => "tls",
            Security::StartTls => "starttls",
            Security::Plain => "plain",
        }
    }

    pub fn from_key(k: &str) -> Security {
        match k.trim().to_ascii_lowercase().as_str() {
            "starttls" => Security::StartTls,
            "plain" | "none" => Security::Plain,
            _ => Security::Tls,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Security::Tls => "TLS",
            Security::StartTls => "STARTTLS",
            Security::Plain => "None",
        }
    }
}

/// A server: its name, port and security.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Server {
    pub host: String,
    pub port: u16,
    pub security: Security,
}

impl Server {
    pub fn new(host: &str, port: u16, security: Security) -> Server {
        Server { host: host.trim().to_string(), port, security }
    }

    /// `host:port:security`, as the accounts file writes it.
    pub fn key(&self) -> String {
        format!("{}:{}:{}", self.host, self.port, self.security.key())
    }

    pub fn from_key(s: &str) -> Server {
        let mut it = s.rsplitn(3, ':');
        let (sec, port, host) = (it.next().unwrap_or(""), it.next().unwrap_or(""), it.next().unwrap_or(""));
        Server { host: host.to_string(), port: port.parse().unwrap_or(0), security: Security::from_key(sec) }
    }
}

/// How the servers are signed in to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Auth {
    /// A user name and password (the password in the keyring).
    Password(String),
    /// A sign-in in the browser, at Google or Microsoft.
    SignIn(Provider),
}

impl Default for Auth {
    fn default() -> Self {
        Auth::Password(String::new())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Account {
    pub id: String,
    /// The address mail is sent from.
    pub email: String,
    /// The name mail is sent with.
    pub name: String,
    pub auth: Auth,
    pub imap: Server,
    pub smtp: Server,
    /// The client ID a sign-in uses when it's the person's own; empty for Rivet's.
    pub client: String,
    /// A signature kept in the accounts file before signatures had files of their own
    /// (`signature::migrate` moves it); read, and written back only until it's moved.
    pub signature: String,
    /// Replies and forwards get the signature too (`sign-replies=`); None until it's set.
    pub sign_replies: Option<bool>,
    /// Other addresses mail can be sent from with this account's server (`alias=` lines).
    pub aliases: Vec<crate::mime::Addr>,
    /// Newsletters and promotions stay in the inbox (`sort=off`); by default they're shown
    /// apart from it (`sort`).
    pub no_sort: bool,
    /// The folder on the server newsletters and promotions are moved to (`bulk-folder=`);
    /// empty: nothing is moved, they're only shown apart.
    pub bulk_folder: String,
    /// The shared password account it signs in with (`rivet_accounts::passwords`, `shared=`),
    /// whose password is kept there for every app; empty for one with its own.
    pub shared: String,
}

/// What the servers are signed in to with.
#[derive(Clone, Debug)]
pub enum Credential {
    Password { user: String, pass: String },
    Token { user: String, token: String },
}

impl Account {
    /// Every address it sends from: its own, then its aliases.
    pub fn addresses(&self) -> Vec<crate::mime::Addr> {
        let mut out = vec![crate::mime::Addr::new(&self.name, &self.email)];
        out.extend(self.aliases.iter().filter(|a| !a.email.eq_ignore_ascii_case(&self.email)).map(|a| crate::mime::Addr::new(if a.name.is_empty() { &self.name } else { &a.name }, &a.email)));
        out
    }

    /// The user name the servers are signed in to as.
    pub fn user(&self) -> &str {
        match &self.auth {
            Auth::Password(u) if !u.is_empty() => u,
            _ => &self.email,
        }
    }

    pub fn provider(&self) -> Option<Provider> {
        match self.auth {
            Auth::SignIn(p) => Some(p),
            Auth::Password(_) => None,
        }
    }

    /// Gmail's folders aren't like other servers': archiving is leaving the inbox for All Mail,
    /// and sent mail is filed by the server itself.
    pub fn is_gmail(&self) -> bool {
        self.imap.host.eq_ignore_ascii_case("imap.gmail.com")
    }

    /// Whether the server files sent mail in Sent itself (so Rivet mustn't add a second copy).
    pub fn server_files_sent(&self) -> bool {
        self.is_gmail() || self.imap.host.eq_ignore_ascii_case("outlook.office365.com")
    }

    /// Its password or a current token, for signing in.
    pub fn credential(&self) -> Result<Credential, Error> {
        let not_kept = |why: &str| Error::new(ErrorKind::NotSignedIn, why);
        match &self.auth {
            Auth::Password(_) if !self.shared.is_empty() => {
                let pass = rivet_accounts::passwords::password(&self.shared).ok_or_else(|| not_kept("Its password isn't in the keyring: add the account again."))?;
                Ok(Credential::Password { user: self.user().to_string(), pass })
            }
            Auth::Password(_) => {
                let pass = rivet_xdg::keyring::lookup(&password_attrs(&self.id)).ok_or_else(|| not_kept("Its password isn't in the keyring: enter it again in the account's settings."))?;
                Ok(Credential::Password { user: self.user().to_string(), pass })
            }
            Auth::SignIn(p) => {
                let s = signins::find(*p, &self.email).filter(|s| s.covers(Service::Mail)).ok_or_else(|| not_kept("It isn't signed in: sign in again in the account's settings."))?;
                Ok(Credential::Token { user: self.email.clone(), token: signins::access(&s, Service::Mail)? })
            }
        }
    }

    /// Forget a token the server turned down, so the next connection asks for a new one.
    pub fn forget_token(&self) {
        if let Auth::SignIn(p) = self.auth
            && let Some(s) = signins::find(p, &self.email)
        {
            signins::forget(&s, Service::Mail);
        }
    }
}

fn password_attrs(id: &str) -> [(&str, &str); 2] {
    [("service", "rivet-mail"), ("account", id)]
}

/// Keep an account's password in the keyring.
pub fn set_password(id: &str, email: &str, pass: &str) -> Result<(), String> {
    rivet_xdg::keyring::store(&format!("Rivet Mail password for {email}"), &password_attrs(id), pass)
}

fn path() -> PathBuf {
    rivet_xdg::places::config_home().join("rivet-mail/accounts")
}

pub fn parse(text: &str) -> Vec<Account> {
    let mut out: Vec<Account> = Vec::new();
    for line in text.lines().map(str::trim) {
        if let Some(id) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            out.push(Account { id: id.to_string(), ..Default::default() });
        } else if let (Some(a), Some((k, v))) = (out.last_mut(), line.split_once('=')) {
            let v = v.trim();
            match k.trim() {
                "email" => a.email = v.to_string(),
                "name" => a.name = v.to_string(),
                "user" => a.auth = Auth::Password(v.to_string()),
                "sign-in" => {
                    if let Some(p) = Provider::from_key(v) {
                        a.auth = Auth::SignIn(p);
                    }
                }
                "imap" => a.imap = Server::from_key(v),
                "smtp" => a.smtp = Server::from_key(v),
                "client" => a.client = v.to_string(),
                "signature" => a.signature = v.replace("\\n", "\n"),
                "sign-replies" => a.sign_replies = Some(v == "yes"),
                "sort" => a.no_sort = v == "off",
                "bulk-folder" => a.bulk_folder = v.to_string(),
                "shared" => a.shared = v.to_string(),
                "alias" => a.aliases.extend(crate::mime::parse_addrs(v).into_iter().filter(|x| !x.email.is_empty())),
                _ => {}
            }
        }
    }
    out.retain(|a| !a.email.is_empty());
    out
}

pub fn text(list: &[Account]) -> String {
    list.iter()
        .map(|a| {
            let auth = match &a.auth {
                Auth::Password(u) => format!("user={u}\n"),
                Auth::SignIn(p) => format!("sign-in={}\n", p.key()),
            };
            let client = if a.client.is_empty() { String::new() } else { format!("client={}\n", a.client) };
            let sig = if a.signature.is_empty() { String::new() } else { format!("signature={}\n", a.signature.replace('\n', "\\n")) };
            let replies = a.sign_replies.map(|on| format!("sign-replies={}\n", if on { "yes" } else { "no" })).unwrap_or_default();
            let aliases: String = a.aliases.iter().map(|x| format!("alias={}\n", x.display())).collect();
            let sort = if a.no_sort { "sort=off\n".to_string() } else { String::new() };
            let folder = if a.bulk_folder.is_empty() { String::new() } else { format!("bulk-folder={}\n", a.bulk_folder) };
            let shared = if a.shared.is_empty() { String::new() } else { format!("shared={}\n", a.shared) };
            format!("[{}]\nemail={}\nname={}\n{auth}imap={}\nsmtp={}\n{client}{sig}{replies}{aliases}{sort}{folder}{shared}\n", a.id, a.email, a.name, a.imap.key(), a.smtp.key())
        })
        .collect()
}

pub fn list() -> Vec<Account> {
    parse(&std::fs::read_to_string(path()).unwrap_or_default())
}

pub fn save(list: &[Account]) -> Result<(), String> {
    let p = path();
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    let tmp = p.with_extension("new");
    std::fs::write(&tmp, text(list)).and_then(|()| std::fs::rename(&tmp, &p)).map_err(|e| format!("Couldn't save the account: {e}"))
}

/// An id for a new account from its address, unlike any in `list`.
pub fn new_id(email: &str, list: &[Account]) -> String {
    let base: String = email.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect();
    let base = base.trim_matches('-').to_string();
    let base = if base.is_empty() { "account".to_string() } else { base };
    let mut id = base.clone();
    let mut k = 2;
    while list.iter().any(|a| a.id == id) {
        id = format!("{base}-{k}");
        k += 1;
    }
    id
}

/// Add an account, or replace one with the same id. A password goes to the keyring.
pub fn add(mut acct: Account, password: Option<&str>) -> Result<Account, String> {
    let mut all = list();
    if all.iter().any(|a| a.email.eq_ignore_ascii_case(&acct.email) && a.id != acct.id) {
        return Err(format!("{} is added already.", acct.email));
    }
    if acct.id.is_empty() {
        acct.id = new_id(&acct.email, &all);
    }
    if let Some(p) = password {
        set_password(&acct.id, &acct.email, p)?;
    }
    match all.iter().position(|a| a.id == acct.id) {
        Some(i) => all[i] = acct.clone(),
        None => all.push(acct.clone()),
    }
    save(&all)?;
    Ok(acct)
}

/// Remove an account: its password, its share of a sign-in, and its mail kept here. The mail on
/// the server stays as it is.
pub fn remove(id: &str) -> Result<(), String> {
    let mut all = list();
    let Some(i) = all.iter().position(|a| a.id == id) else { return Ok(()) };
    let a = all.remove(i);
    rivet_xdg::keyring::clear(&password_attrs(id));
    if let Auth::SignIn(p) = a.auth {
        signins::release(p, &a.email, Service::Mail);
    }
    if !a.shared.is_empty() {
        rivet_accounts::passwords::release(&a.shared, Service::Mail);
    }
    let _ = std::fs::remove_dir_all(crate::cache::account_dir(id));
    save(&all)
}

/// An account from a password account kept for every app, sending as `name`.
pub fn from_shared(p: &rivet_accounts::passwords::PasswordAccount, name: &str) -> Account {
    let user = if p.address.is_empty() { String::new() } else { p.user.clone() };
    Account { email: p.email().to_string(), name: name.trim().to_string(), auth: Auth::Password(user), imap: Server::from_key(&p.imap), smtp: Server::from_key(&p.smtp), shared: p.id.clone(), ..Default::default() }
}

/// An account from a sign-in kept for every app, which reaches mail already.
pub fn from_sign_in(s: &signins::SignIn, name: &str) -> Option<Account> {
    let p = s.provider?;
    let h = rivet_accounts::hosts::Host::for_provider(p);
    let key = |m: Option<rivet_accounts::hosts::MailServer>| m.map(|m| format!("{}:{}:{}", m.host, m.port, if m.tls { "tls" } else { "starttls" })).unwrap_or_default();
    Some(Account { email: s.user.clone(), name: name.trim().to_string(), auth: Auth::SignIn(p), imap: Server::from_key(&key(h.imap)), smtp: Server::from_key(&key(h.smtp)), client: s.client.clone(), ..Default::default() })
}

/// The shared account an account here signs in with: its password account, or its sign-in.
pub fn shared_id(a: &Account) -> Option<String> {
    if !a.shared.is_empty() {
        return Some(a.shared.clone());
    }
    a.provider().map(|p| signins::id_for(p, &a.email))
}

/// Remove the accounts here that were removed for every app (on the Online Accounts page, or in
/// another app), with their mail kept here. Gives their addresses.
pub fn let_go_of_removed() -> Vec<String> {
    let gone = rivet_accounts::store::removed();
    if gone.is_empty() {
        return Vec::new();
    }
    let kept = signins::list();
    let mut out = Vec::new();
    for a in list() {
        if let Some(id) = shared_id(&a)
            && gone.contains(&id)
            && kept.iter().all(|s| s.id != id)
            && rivet_accounts::passwords::find(&id).is_none()
            && remove(&a.id).is_ok()
        {
            out.push(a.email);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accounts_round_trip() {
        let a = Account {
            id: "rivet-example-org".into(),
            email: "rivet@example.org".into(),
            name: "Rivet".into(),
            auth: Auth::Password("rivet".into()),
            imap: Server::new("imap.example.org", 993, Security::Tls),
            smtp: Server::new("smtp.example.org", 587, Security::StartTls),
            client: String::new(),
            signature: "Rivet\nexample.org".into(),
            sign_replies: Some(false),
            aliases: vec![crate::mime::Addr::new("Rivet Help", "help@example.org"), crate::mime::Addr::new("", "me@example.org")],
            no_sort: false,
            bulk_folder: "Newsletters".into(),
            shared: "icloud:rivet@icloud.com".into(),
        };
        let g = Account {
            id: "g".into(),
            email: "rivet@gmail.example".into(),
            name: "Rivet".into(),
            auth: Auth::SignIn(Provider::Google),
            imap: Server::new("imap.gmail.com", 993, Security::Tls),
            smtp: Server::new("smtp.gmail.com", 465, Security::Tls),
            client: "own".into(),
            signature: String::new(),
            sign_replies: None,
            aliases: Vec::new(),
            no_sort: true,
            bulk_folder: String::new(),
            shared: String::new(),
        };
        let list = vec![a, g];
        assert_eq!(parse(&text(&list)), list);
        assert_eq!(list[0].addresses().iter().map(|a| a.display()).collect::<Vec<_>>(), ["Rivet <rivet@example.org>", "Rivet Help <help@example.org>", "Rivet <me@example.org>"]);
        assert!(list[1].is_gmail() && list[1].server_files_sent());
        assert_eq!(list[1].user(), "rivet@gmail.example");
        assert_eq!(Server::from_key("::1:1143:plain"), Server::new("::1", 1143, Security::Plain));
        assert_eq!(new_id("Rivet@Example.org", &list), "rivet-example-org-2");
    }
}
