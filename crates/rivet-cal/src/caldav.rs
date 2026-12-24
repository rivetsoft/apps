//! CalDAV accounts (Nextcloud, Fastmail, iCloud, Radicale…), synced both ways. Each calendar on
//! the server is a calendar folder here like any other; `.rivet-caldav` in it says where on the
//! server it is and, for each of its files, the server's version of it (its ETag) and what the
//! file was when they last matched. A sync brings down what changed on the server, sends up what
//! changed here (new, changed and deleted events), and when both changed the same event, merges
//! the two (`merge`): a change to one field here and to another there both stay, and when both
//! changed the same field the server's is kept and this computer's version becomes a second
//! event, named as a conflict copy. `.rivet-synced` in the folder holds each file as it was
//! when the two last matched, which is what says who changed what.
//!
//! Google accounts are CalDAV too, signed in to in the browser (`oauth`); Microsoft's calendars
//! aren't on CalDAV, and are synced through Microsoft Graph instead (`graph`), with the same
//! `.rivet-caldav` record and the same rules.
//!
//! Requests are made with curl (`rivet_accounts::http`). The password (or the token a sign-in
//! gives) is in the desktop's keyring and goes to curl on its input, never on a command line or
//! in a file.
//!
//! A Google or Microsoft account signed in to since Rivet Mail came is kept as a shared sign-in
//! (`rivet_accounts::signins`), which Mail can use too; one signed in to before keeps its token
//! where it was (`service=rivet-calendar account=ID kind=token`) and goes on working.
//!
//! An account with an app password (iCloud, Fastmail, Yahoo) added in any Rivet app or on the
//! Online Accounts page is kept once, in `rivet_accounts::passwords`; the account here names it
//! (`shared=`) and has no password of its own. When it's removed for every app
//! (`rivet_accounts::store`), [`let_go_of_removed`] removes it here too.
//!
//! A Burrow Bubble account is CalDAV at the server's `/dav`, signed in to with this computer's
//! pairing with that server (`burrow-bubble-client`), so it has no password of its own.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub use rivet_accounts::{Error, ErrorKind};
use rivet_accounts::{Service, signins};

pub use rivet_accounts::http::{Login, Resp, request};

use crate::oauth::{Client, Provider};
use crate::xml::{self, Node};

/// An account: a server and who to sign in as. The password, or for an account signed in to in
/// the browser its token, is kept in the keyring.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Account {
    pub id: String,
    pub url: String,
    pub user: String,
    pub name: String,
    /// Google or Microsoft, signed in to in the browser; None for a CalDAV server and a password.
    pub provider: Option<Provider>,
    /// The client ID it signs in with when it's someone's own (its secret is in the keyring);
    /// empty for Rivet's.
    pub client: String,
    /// Burrow Bubble: signs in as this computer's pairing with the server instead of a password.
    pub cloud: bool,
    /// The shared password account it signs in with (`rivet_accounts::passwords`), whose
    /// password is kept there; empty for one with its own.
    pub shared: String,
}

fn accounts_path() -> PathBuf {
    rivet_xdg::places::config_home().join("rivet-calendar/accounts")
}

/// The accounts, from `~/.config/rivet-calendar/accounts` (`[id]` then `url=`, `user=`, `name=`).
pub fn accounts() -> Vec<Account> {
    parse_accounts(&std::fs::read_to_string(accounts_path()).unwrap_or_default())
}

fn parse_accounts(text: &str) -> Vec<Account> {
    let mut out: Vec<Account> = Vec::new();
    for line in text.lines().map(str::trim) {
        if let Some(id) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            out.push(Account { id: id.to_string(), name: id.to_string(), ..Default::default() });
        } else if let (Some(a), Some((k, v))) = (out.last_mut(), line.split_once('=')) {
            match k.trim() {
                "url" => a.url = v.trim().to_string(),
                "user" => a.user = v.trim().to_string(),
                "name" => a.name = v.trim().to_string(),
                "kind" if v.trim() == "burrow-bubble" => a.cloud = true,
                "kind" => a.provider = Provider::from_key(v.trim()),
                "client" => a.client = v.trim().to_string(),
                "shared" => a.shared = v.trim().to_string(),
                _ => {}
            }
        }
    }
    out
}

fn accounts_text(list: &[Account]) -> String {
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

pub fn save_accounts(list: &[Account]) -> std::io::Result<()> {
    let text = accounts_text(list);
    let p = accounts_path();
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d)?;
    }
    std::fs::write(p, text)
}

fn keyring_attrs(id: &str) -> [(&str, &str); 2] {
    [("service", "rivet-calendar"), ("account", id)]
}

pub fn password(id: &str) -> Option<String> {
    rivet_xdg::keyring::lookup(&keyring_attrs(id))
}

/// A signed-in account's secrets: its refresh token, and its own client's secret.
fn token_attrs(id: &str) -> [(&str, &str); 3] {
    [("service", "rivet-calendar"), ("account", id), ("kind", "token")]
}

fn client_secret_attrs(id: &str) -> [(&str, &str); 3] {
    [("service", "rivet-calendar"), ("account", id), ("kind", "client-secret")]
}

/// The app an account signs in as: its own, or Rivet's.
fn client_of(a: &Account, p: Provider) -> Result<Client, String> {
    if a.client.is_empty() {
        return p.builtin().ok_or_else(|| rivet_i18n::t!("no-client-id", provider = p.name()));
    }
    Ok(rivet_accounts::clients::resolve(p, &a.client, rivet_xdg::keyring::lookup(&client_secret_attrs(&a.id))))
}

/// The shared sign-in a signed-in account uses: one for its address and client that covers
/// calendars. None for an account that keeps its own token (signed in to before sign-ins were
/// shared), or whose shared sign-in is another app's grant only.
pub fn shared_sign_in(a: &Account, list: &[signins::SignIn]) -> Option<signins::SignIn> {
    let p = a.provider?;
    let id = signins::id_for(p, &a.user);
    list.iter().find(|s| s.id == id && s.client == a.client && s.covers(Service::Calendar)).cloned()
}

/// How an account's requests sign in: its password, or a current token.
pub fn login_for(a: &Account) -> Result<Login, Error> {
    if a.cloud {
        let server = burrow_bubble_client::Server::saved().filter(|s| a.url.starts_with(&s.url) || s.rebase(&a.url).is_some()).ok_or_else(|| rivet_i18n::t!("unpaired-any-more").to_string())?;
        return Ok(Login { token: server.token().to_string(), ..Default::default() });
    }
    let not_kept = |why: &str| Error::new(ErrorKind::NotSignedIn, why);
    if !a.shared.is_empty() {
        let pass = rivet_accounts::passwords::password(&a.shared).ok_or_else(|| not_kept(rivet_i18n::t!("password-missing")))?;
        return Ok(Login { user: a.user.clone(), pass, ..Default::default() });
    }
    let Some(p) = a.provider else {
        return Ok(Login { user: a.user.clone(), pass: password(&a.id).ok_or_else(|| not_kept(rivet_i18n::t!("password-missing-remove")))?, token: String::new(), reach: None });
    };
    if let Some(s) = shared_sign_in(a, &signins::list()) {
        return Ok(Login { token: signins::access(&s, Service::Calendar)?, ..Default::default() });
    }
    let client = client_of(a, p)?;
    let refresh = rivet_xdg::keyring::lookup(&token_attrs(&a.id)).ok_or_else(|| not_kept(rivet_i18n::t!("not-signed-in")))?;
    let id = a.id.clone();
    let name = a.name.clone();
    let token = crate::oauth::access_token(&a.id, p, &client, Service::Calendar, &refresh, |new| {
        let _ = rivet_xdg::keyring::store(&format!("Rivet Calendar sign-in for {name}"), &token_attrs(&id), new);
    })?;
    Ok(Login { token, ..Default::default() })
}

/// `href` (a path on the server, or a whole address) made whole against `base`.
pub fn absolute(base: &str, href: &str) -> String {
    if href.starts_with("http://") || href.starts_with("https://") {
        return href.to_string();
    }
    let scheme_end = base.find("://").map(|i| i + 3).unwrap_or(0);
    let host_end = base[scheme_end..].find('/').map(|i| i + scheme_end).unwrap_or(base.len());
    format!("{}{}", &base[..host_end], href)
}

/// An href from a calendar's own listing, made whole; None when it names another site. Events are
/// only ever fetched, changed and deleted where their calendar is.
fn own_href(calendar: &str, href: &str) -> Option<String> {
    let url = absolute(calendar, href);
    (rivet_accounts::net::origin(&url)? == rivet_accounts::net::origin(calendar)?).then_some(url)
}

/// Whether a server's answer is an iCalendar object: anything else is never kept as an event.
fn is_calendar(text: &str) -> bool {
    let t = text.trim_start_matches('\u{feff}').trim();
    t.get(..15).is_some_and(|h| h.eq_ignore_ascii_case("BEGIN:VCALENDAR")) && t.get(t.len().saturating_sub(13)..).is_some_and(|e| e.eq_ignore_ascii_case("END:VCALENDAR"))
}

/// An address's path, the way a server writes hrefs: `/remote.php/dav/calendars/me/`.
fn path_of(url: &str) -> String {
    let scheme_end = url.find("://").map(|i| i + 3).unwrap_or(0);
    url[scheme_end..].find('/').map(|i| url[scheme_end + i..].to_string()).unwrap_or_else(|| "/".into())
}

/// Two hrefs for the same thing (one may be percent-encoded, or lack a trailing slash).
fn same_href(a: &str, b: &str) -> bool {
    href_key(a) == href_key(b)
}

/// An href as `same_href` compares it, for looking hrefs up by.
fn href_key(s: &str) -> String {
    rivet_xdg::places::percent_decode(&path_of(s).trim_end_matches('/').to_lowercase())
}

const PRINCIPAL: &str = r#"<?xml version="1.0" encoding="utf-8"?><d:propfind xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav"><d:prop><d:current-user-principal/><c:calendar-home-set/></d:prop></d:propfind>"#;
const HOME: &str = r#"<?xml version="1.0" encoding="utf-8"?><d:propfind xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav"><d:prop><c:calendar-home-set/></d:prop></d:propfind>"#;
const LIST: &str = r#"<?xml version="1.0" encoding="utf-8"?><d:propfind xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav" xmlns:a="http://apple.com/ns/ical/" xmlns:r="https://rivetsoft.github.io/ns/sync/"><d:prop><d:resourcetype/><d:displayname/><a:calendar-color/><c:supported-calendar-component-set/><d:current-user-privilege-set/><r:ai-access/></d:prop></d:propfind>"#;
const ETAGS: &str = r#"<?xml version="1.0" encoding="utf-8"?><d:propfind xmlns:d="DAV:"><d:prop><d:getetag/><d:resourcetype/></d:prop></d:propfind>"#;

/// A calendar on the server.
#[derive(Clone, Debug, PartialEq)]
pub struct Remote {
    pub url: String,
    pub name: String,
    pub color: Option<[u8; 3]>,
    /// Shared with the account to see but not change.
    pub read_only: bool,
    /// Whether AI can read it, as a Burrow Bubble server says; None from other servers.
    pub ai: Option<bool>,
}

pub(crate) fn multistatus(r: &Resp, what: &str) -> Result<Node, String> {
    match r.status {
        207 => Ok(xml::parse(&r.body)),
        401 => Err(rivet_i18n::t!("login-refused").into()),
        403 => Err(rivet_i18n::t!("server-forbidden", what = what)),
        404 => Err(rivet_i18n::t!("server-missing", what = what)),
        0 => Err(rivet_i18n::t!("server-silent").into()),
        s => Err(rivet_i18n::t!("server-answered", status = s.to_string(), what = what)),
    }
}

/// The calendars an account can see: from the address given, the account's own place
/// (current-user-principal), then where its calendars are (calendar-home-set), as the standard
/// has it. An address with no path tries `/.well-known/caldav` first.
pub fn discover(url: &str, login: &Login) -> Result<Vec<Remote>, String> {
    let mut base = url.trim().trim_end_matches('/').to_string();
    if !base.contains("://") {
        base = format!("https://{base}");
    }
    let depth0 = [("Depth", "0"), ("Content-Type", "application/xml; charset=utf-8")];
    let depth1 = [("Depth", "1"), ("Content-Type", "application/xml; charset=utf-8")];
    let mut start = format!("{base}/");
    if path_of(&start) == "/" {
        let wk = format!("{base}/.well-known/caldav");
        if request("PROPFIND", &wk, login, &depth0, Some(PRINCIPAL)).is_ok_and(|r| r.status == 207) {
            start = wk;
        }
    }
    let first = multistatus(&request("PROPFIND", &start, login, &depth0, Some(PRINCIPAL))?, rivet_i18n::t!("what-calendars"))?;
    let home = match first.all("calendar-home-set").first().and_then(|h| h.text_of("href")) {
        Some(h) => absolute(&start, &h),
        None => match first.all("current-user-principal").first().and_then(|p| p.text_of("href")) {
            Some(p) => {
                let principal = absolute(&start, &p);
                let found = multistatus(&request("PROPFIND", &principal, login, &depth0, Some(HOME))?, rivet_i18n::t!("what-calendars"))?;
                found.all("calendar-home-set").first().and_then(|h| h.text_of("href")).map(|h| absolute(&principal, &h)).unwrap_or(start.clone())
            }
            // No principal: the address may be the calendars' own place.
            None => start.clone(),
        },
    };
    let list = multistatus(&request("PROPFIND", &home, login, &depth1, Some(LIST))?, rivet_i18n::t!("what-calendars"))?;
    let mut out = Vec::new();
    for r in list.all("response") {
        let Some(href) = r.text_of("href") else { continue };
        let is_calendar = r.all("resourcetype").iter().any(|t| t.child("calendar").is_some());
        let comps: Vec<&str> = r.all("comp").iter().filter_map(|c| c.attr("name")).collect();
        // Task lists and the like have no events to show.
        if !is_calendar || !(comps.is_empty() || comps.iter().any(|c| c.eq_ignore_ascii_case("VEVENT"))) {
            continue;
        }
        let url = absolute(&home, &href);
        let name = r.text_of("displayname").filter(|n| !n.is_empty()).unwrap_or_else(|| path_of(&url).trim_end_matches('/').rsplit('/').next().unwrap_or("Calendar").to_string());
        // A calendar shared to read: the server lists what may be done with it, and no write is there.
        let privileges: Vec<&str> = r.all("privilege").iter().flat_map(|p| p.children.iter().map(|c| c.name.as_str())).collect();
        let read_only = !privileges.is_empty() && !privileges.iter().any(|p| matches!(*p, "all" | "write" | "write-content" | "bind"));
        let ai = ai_access(r);
        out.push(Remote { url: if url.ends_with('/') { url } else { format!("{url}/") }, name, color: r.text_of("calendar-color").and_then(|c| crate::store::parse_color(&c)), read_only, ai });
    }
    if out.is_empty() {
        return Err(rivet_i18n::t!("server-no-calendars").into());
    }
    Ok(out)
}

/// Whether AI can read a collection, as a Burrow Bubble server answers a PROPFIND; None from a
/// server that doesn't say.
fn ai_access(r: &Node) -> Option<bool> {
    match r.text_of("ai-access")?.trim() {
        "on" => Some(true),
        "off" => Some(false),
        _ => None,
    }
}

/// A calendar folder's link to the server: where, and each file's state when last synced.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Link {
    pub account: String,
    pub url: String,
    /// File name → (href, ETag, the file's hash then).
    pub items: HashMap<String, (String, String, String)>,
}

pub fn link(dir: &Path) -> Option<Link> {
    let text = std::fs::read_to_string(dir.join(".rivet-caldav")).ok()?;
    let mut l = Link::default();
    for line in text.lines() {
        match line.split_once('=') {
            Some(("account", v)) => l.account = v.to_string(),
            Some(("url", v)) => l.url = v.to_string(),
            Some(("item", v)) => {
                let p: Vec<&str> = v.split('\t').collect();
                if p.len() == 4 {
                    l.items.insert(p[0].to_string(), (p[1].to_string(), p[2].to_string(), p[3].to_string()));
                }
            }
            _ => {}
        }
    }
    (!l.url.is_empty()).then_some(l)
}

/// The address a linked calendar's account goes by, which invitations name: the account's when it's
/// an email address (Google's and Microsoft's always are). None for a calendar on no account.
pub fn address_of(dir: &Path) -> Option<String> {
    let l = link(dir)?;
    accounts().into_iter().find(|a| a.id == l.account).map(|a| a.user.trim().to_string()).filter(|u| u.contains('@'))
}

pub(crate) fn save_link(dir: &Path, l: &Link) -> std::io::Result<()> {
    let mut text = format!("account={}\nurl={}\n", l.account, l.url);
    let mut items: Vec<_> = l.items.iter().collect();
    items.sort();
    for (f, (h, e, x)) in items {
        text.push_str(&format!("item={f}\t{h}\t{e}\t{x}\n"));
    }
    std::fs::write(dir.join(".rivet-caldav"), text)
}

pub(crate) fn hash(text: &str) -> String {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    text.hash(&mut h);
    format!("{:016x}", h.finish())
}

/// What a sync did.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Synced {
    pub down: usize,
    pub up: usize,
    pub removed: usize,
    /// Events changed on both sides whose changes were put together.
    pub merged: usize,
    /// Events both sides changed the same field of: this computer's version, kept as a second
    /// event.
    pub copies: usize,
}

/// A file as it was when this computer and the server last matched: what a change on both
/// sides is merged against. Kept beside the events, in a folder calendar programs don't read.
fn base_path(dir: &Path, file: &str) -> PathBuf {
    dir.join(".rivet-synced").join(file)
}

pub(crate) fn base(dir: &Path, file: &str) -> Option<String> {
    std::fs::read_to_string(base_path(dir, file)).ok()
}

pub(crate) fn keep_base(dir: &Path, file: &str, text: &str) {
    let path = base_path(dir, file);
    let _ = std::fs::create_dir_all(dir.join(".rivet-synced"));
    let _ = std::fs::write(path, text);
}

pub(crate) fn drop_base(dir: &Path, file: &str) {
    let _ = std::fs::remove_file(base_path(dir, file));
}

/// This computer's name and today, which name a conflict copy.
pub(crate) fn copy_named() -> (String, String) {
    let device = ["/etc/hostname", "/proc/sys/kernel/hostname"].iter().find_map(|p| std::fs::read_to_string(p).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())).unwrap_or_default();
    (device, chrono::Local::now().format("%Y-%m-%d").to_string())
}

/// The file name a server's event is kept under here.
fn local_name(href: &str) -> String {
    let last = rivet_xdg::places::percent_decode(href.trim_end_matches('/').rsplit('/').next().unwrap_or("event"));
    let safe: String = last.chars().map(|c| if c.is_ascii_alphanumeric() || "-_.@".contains(c) { c } else { '_' }).collect();
    if safe.to_ascii_lowercase().ends_with(".ics") { safe } else { format!("{safe}.ics") }
}

/// A Burrow Bubble calendar's link on one of its server's old addresses, moved to the new one:
/// the calendar and each event's address. Whether anything moved.
fn rebase_link(l: &mut Link, server: &burrow_bubble_client::Server) -> bool {
    let Some(url) = server.rebase(&l.url) else { return false };
    l.url = url;
    for (href, _, _) in l.items.values_mut() {
        if let Some(h) = server.rebase(href) {
            *href = h;
        }
    }
    true
}

/// A Burrow Bubble calendar whose server moved takes the new address, its account too, so it
/// syncs on with nothing sent again.
fn follow_move(dir: &Path, l: &mut Link) -> Result<(), String> {
    let Some(server) = burrow_bubble_client::Server::saved() else { return Ok(()) };
    if !rebase_link(l, &server) {
        return Ok(());
    }
    save_link(dir, l).map_err(|e| e.to_string())?;
    let mut list = accounts();
    let mut moved = false;
    for a in list.iter_mut().filter(|a| a.cloud) {
        if let Some(u) = server.rebase(&a.url) {
            a.url = u;
            moved = true;
        }
    }
    if moved {
        save_accounts(&list).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Sync one calendar folder with its calendar on the server.
pub fn sync(dir: &Path) -> Result<Synced, Error> {
    let mut l = link(dir).ok_or(rivet_i18n::t!("not-on-server"))?;
    let mut acct = accounts().into_iter().find(|a| a.id == l.account).ok_or(rivet_i18n::t!("account-gone"))?;
    if acct.cloud {
        follow_move(dir, &mut l)?;
        acct = accounts().into_iter().find(|a| a.id == l.account).ok_or(rivet_i18n::t!("account-gone"))?;
    }
    let login = login_for(&acct)?;
    let mut result = sync_held(dir, &acct, &login, &mut l).map_err(Error::from);
    if acct.cloud && result.as_ref().is_err_and(needs_sign_in) {
        result = Err(Error::new(ErrorKind::SignedOut, rivet_i18n::t!("pairing-refused")));
    }
    if result.as_ref().is_err_and(needs_sign_in) {
        // A token turned down is asked for again next time.
        crate::oauth::forget(&acct.id);
        if let Some(s) = shared_sign_in(&acct, &signins::list()) {
            signins::forget(&s, Service::Calendar);
        }
    }
    let _ = save_link(dir, &l);
    result
}

/// Whether a sync error means the account has to be signed in to again: its kind says so, or the
/// server turned the login down (a 401, which comes back as this crate's own words, in the same
/// language as the check).
pub fn needs_sign_in(err: &Error) -> bool {
    err.kind.needs_sign_in() || [rivet_i18n::t!("login-refused"), rivet_i18n::t!("microsoft-sign-in-refused")].iter().any(|w| err.message.contains(w))
}

/// Whether an error is about signing in at all, rather than the server being out of reach:
/// `needs_sign_in`, or a provider that wouldn't hand out a token.
pub fn sign_in_failed(err: &Error) -> bool {
    err.kind.about_sign_in() || needs_sign_in(err)
}

/// Whether an error says this build has no client ID for the account's provider, which
/// signing in again can't fix.
pub fn no_client(err: &str) -> bool {
    [Provider::Google, Provider::Microsoft].iter().any(|p| err == rivet_i18n::t!("no-client-id", provider = p.name())) || err.contains("client ID")
}

/// Sync one calendar folder with an account and a login the caller holds, without reading this
/// computer's accounts file or keyring. Burrow Bubble uses it for an account the server keeps.
pub fn sync_login(dir: &Path, acct: &Account, login: &Login) -> Result<Synced, Error> {
    let mut l = link(dir).ok_or(rivet_i18n::t!("not-on-server"))?;
    let result = sync_held(dir, acct, login, &mut l).map_err(Error::from);
    let _ = save_link(dir, &l);
    result
}

fn sync_held(dir: &Path, acct: &Account, login: &Login, l: &mut Link) -> Result<Synced, String> {
    let busy = dir.join(".rivet-sync-busy");
    if std::fs::metadata(&busy).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|a| a.as_secs() > 300) {
        let _ = std::fs::remove_file(&busy);
    }
    if std::fs::OpenOptions::new().write(true).create_new(true).open(&busy).is_err() {
        return Err(rivet_i18n::t!("syncing-already").into());
    }
    let result = match acct.provider {
        Some(Provider::Microsoft) => crate::graph::sync_inner(dir, l, login, &acct.user),
        _ => sync_inner(dir, l, login),
    };
    let _ = std::fs::remove_file(&busy);
    result
}

/// The calendars an account can see, and the address signed in as when the provider says it.
pub fn remotes(acct: &Account, login: &Login) -> Result<(String, Vec<Remote>), String> {
    match acct.provider {
        Some(Provider::Google) => google_calendars(login),
        Some(Provider::Microsoft) => crate::graph::calendars(login),
        None => Ok((acct.user.clone(), discover(&acct.url, login)?)),
    }
}

/// The secret a person opted to hand to Burrow Bubble: the refresh token or the password, and a
/// client secret of their own when there is one.
pub fn movable_secret(a: &Account) -> Result<(String, String), String> {
    if a.cloud {
        return Err(rivet_i18n::t!("bubble-already-there").into());
    }
    let Some(p) = a.provider else {
        let pass = password(&a.id).ok_or(rivet_i18n::t!("password-missing-remove"))?;
        return Ok((pass, String::new()));
    };
    if let Some(s) = shared_sign_in(a, &signins::list()) {
        let token = signins::refresh_token(&s).ok_or(rivet_i18n::t!("not-signed-in"))?;
        return Ok((token, signins::client_secret(&s).unwrap_or_default()));
    }
    let token = rivet_xdg::keyring::lookup(&token_attrs(&a.id)).ok_or(rivet_i18n::t!("not-signed-in"))?;
    let secret = rivet_xdg::keyring::lookup(&client_secret_attrs(&a.id)).unwrap_or_default();
    let _ = p;
    Ok((token, secret))
}

/// Hand this account to the Burrow Bubble server this computer is paired with. The server keeps
/// the sign-in and syncs the calendars; this computer's copy is left for the caller to remove.
pub fn move_to_cloud(a: &Account) -> Result<serde_json::Value, String> {
    let server = burrow_bubble_client::Server::saved().ok_or(rivet_i18n::t!("unpaired"))?;
    let (secret, client_secret) = movable_secret(a)?;
    let kind = a.provider.map(Provider::key).unwrap_or("caldav");
    server.call(
        "POST",
        "/api/v1/calendar/accounts",
        Some(serde_json::json!({
            "kind": kind,
            "name": a.name,
            "user": a.user,
            "url": a.url,
            "client": a.client,
            "secret": secret,
            "client_secret": client_secret,
        })),
    )
}

pub(crate) fn sync_inner(dir: &Path, l: &mut Link, login: &Login) -> Result<Synced, String> {
    let mut done = Synced::default();
    let depth1 = [("Depth", "1"), ("Content-Type", "application/xml; charset=utf-8")];
    // ---- what the server has: href → ETag
    let answer = request("PROPFIND", &l.url, login, &depth1, Some(ETAGS))?;
    let listing = multistatus(&answer, rivet_i18n::t!("what-this-calendar"))?;
    // A listing cut short (a timeout, a capped answer) would read as events deleted there.
    if !answer.body.trim_end().to_ascii_lowercase().ends_with("multistatus>") {
        return Err(rivet_i18n::t!("server-silent").into());
    }
    let mut remote: Vec<(String, String)> = Vec::new();
    for r in listing.all("response") {
        let Some(href) = r.text_of("href") else { continue };
        if same_href(&href, &l.url) || r.all("resourcetype").iter().any(|t| t.child("collection").is_some()) {
            continue;
        }
        let Some(url) = own_href(&l.url, &href) else { continue };
        remote.push((url, r.text_of("getetag").unwrap_or_default()));
    }
    // An event the server turns down doesn't hold up the others: it's said once the rest is done.
    let mut refused: Option<String> = None;
    // ---- what's here: file → its text
    let local: HashMap<String, String> = std::fs::read_dir(dir).map_err(|e| e.to_string())?.flatten().filter(|e| e.path().extension().is_some_and(|x| x == "ics")).filter_map(|e| Some((e.file_name().to_string_lossy().into_owned(), std::fs::read_to_string(e.path()).ok()?))).collect();
    // Looked up by href, as a calendar can have thousands.
    let by_href: HashMap<String, String> = l.items.iter().map(|(f, (h, _, _))| (href_key(h), f.clone())).collect();
    let on_server: std::collections::HashSet<String> = remote.iter().map(|(h, _)| href_key(h)).collect();
    let mut fetch: Vec<(String, String)> = Vec::new(); // (href, file)
    let mut clash: Vec<(String, String)> = Vec::new(); // (href, file): changed on both sides
    for (href, etag) in &remote {
        match by_href.get(&href_key(href)).cloned() {
            Some(file) => {
                let (_, old_etag, old_hash) = l.items.get(&file).cloned().unwrap_or_default();
                let here = local.get(&file);
                if *etag != old_etag || here.is_none() && etag.is_empty() {
                    // Changed on the server: brought down, or merged with a change made here.
                    if here.is_some_and(|text| hash(text) != old_hash) {
                        clash.push((href.clone(), file));
                    } else if here.is_some() || etag != &old_etag {
                        fetch.push((href.clone(), file));
                    }
                } else if let Some(text) = here {
                    if hash(text) != old_hash {
                        match put(dir, l, login, &file, href, text, Some(etag))? {
                            Ok(()) => done.up += 1,
                            Err(e) => refused = Some(e),
                        }
                    }
                } else if !dir.join(&file).exists() {
                    // Deleted here: deleted there. A file here that couldn't be read is left be.
                    let r = request("DELETE", href, login, &[("If-Match", etag)], None)?;
                    if r.ok() || r.status == 404 || r.status == 410 {
                        l.items.remove(&file);
                        drop_base(dir, &file);
                        done.removed += 1;
                    } else if r.status == 412 {
                        fetch.push((href.clone(), file));
                    }
                }
            }
            // New on the server. A file of that name already here that was never synced is
            // this computer's event of the same name: the two are merged, not written over.
            None => {
                let file = local_name(href);
                if local.contains_key(&file) && !l.items.contains_key(&file) { clash.push((href.clone(), file)) } else { fetch.push((href.clone(), file)) }
            }
        }
    }
    // Gone from the server: gone here, unless changed here since (then it goes back up).
    let gone: Vec<String> = l.items.iter().filter(|(_, (h, _, _))| !on_server.contains(&href_key(h))).map(|(f, _)| f.clone()).collect();
    for file in &gone {
        let (_, _, old_hash) = l.items.remove(file).unwrap_or_default();
        drop_base(dir, file);
        match local.get(file) {
            Some(text) if hash(text) != old_hash => match put(dir, l, login, file, &href_for(l, file), text, None)? {
                Ok(()) => done.up += 1,
                Err(e) => refused = Some(e),
            },
            Some(_) => {
                let _ = std::fs::remove_file(dir.join(file));
                done.removed += 1;
            }
            None => {}
        }
    }
    // New here: sent up.
    let fetching: std::collections::HashSet<String> = fetch.iter().chain(&clash).map(|(_, f)| f.clone()).collect();
    for (file, text) in &local {
        if !l.items.contains_key(file) && !fetching.contains(file) && !gone.contains(file) {
            match put(dir, l, login, file, &href_for(l, file), text, None)? {
                Ok(()) => done.up += 1,
                Err(e) => refused = Some(e),
            }
        }
    }
    done.down += download(dir, l, login, &fetch)?;
    settle(dir, l, login, &clash, &local, &mut done)?;
    match refused {
        Some(e) => Err(e),
        None => Ok(done),
    }
}

/// Where a file made here goes on the server.
fn href_for(l: &Link, file: &str) -> String {
    absolute(&l.url, &format!("{}{}", path_of(&l.url), rivet_xdg::places::percent_encode_path(Path::new(file))))
}

/// Events changed here and on the server since they last matched: each pair merged
/// (`merge`). A result holding something the server's doesn't is sent back over the version
/// it was merged with, and when both changed the same field, this computer's version goes up
/// as a second event. The copy is written before anything of this computer's is written over.
fn settle(dir: &Path, l: &mut Link, login: &Login, clash: &[(String, String)], local: &HashMap<String, String>, done: &mut Synced) -> Result<(), String> {
    let (device, day) = copy_named();
    for chunk in clash.chunks(40) {
        for (href, file, etag, there) in texts(l, login, chunk)? {
            let Some(here) = local.get(&file) else { continue };
            let m = crate::merge::merge(base(dir, &file).as_deref(), here, &there, &device, &day);
            if let Some((name, text)) = &m.copy {
                crate::store::write_atomic(&dir.join(name), text).map_err(|e| e.to_string())?;
                done.copies += 1;
            }
            crate::store::write_atomic(&dir.join(&file), &m.text).map_err(|e| e.to_string())?;
            // The server's is what both have, until it takes the merged one.
            keep_base(dir, &file, &there);
            l.items.insert(file.clone(), (href.clone(), etag.clone(), hash(&there)));
            if m.text == there {
                done.down += 1;
            } else {
                put(dir, l, login, &file, &href, &m.text, Some(&etag))??;
                done.up += 1;
                done.merged += 1;
            }
            if let Some((name, text)) = &m.copy {
                put(dir, l, login, name, &href_for(l, name), text, None)??;
                done.up += 1;
            }
        }
    }
    Ok(())
}

/// Send a file up: as new (`If-None-Match: *`) or over the server's version it was based on.
/// The outer error is the server out of reach; the inner one, the server turning this one down.
fn put(dir: &Path, l: &mut Link, login: &Login, file: &str, href: &str, text: &str, etag: Option<&str>) -> Result<Result<(), String>, String> {
    let cond = match etag {
        Some(e) if !e.is_empty() => ("If-Match", e),
        _ => ("If-None-Match", "*"),
    };
    let r = request("PUT", href, login, &[("Content-Type", "text/calendar; charset=utf-8"), cond], Some(text))?;
    if r.status == 412 {
        // Changed on the server meanwhile: its version is brought down at the next sync.
        l.items.insert(file.to_string(), (href.to_string(), String::new(), String::new()));
        return Ok(Ok(()));
    }
    if !r.ok() {
        return Ok(Err(rivet_i18n::t!("server-refused-change", status = r.status.to_string())));
    }
    let etag = match r.header("ETag") {
        Some(e) => e.to_string(),
        None => etag_of(href, login).unwrap_or_default(),
    };
    l.items.insert(file.to_string(), (href.to_string(), etag, hash(text)));
    keep_base(dir, file, text);
    Ok(Ok(()))
}

fn etag_of(href: &str, login: &Login) -> Option<String> {
    let r = request("PROPFIND", href, login, &[("Depth", "0"), ("Content-Type", "application/xml; charset=utf-8")], Some(ETAGS)).ok()?;
    xml::parse(&r.body).text_of("getetag")
}

/// Bring events down.
fn download(dir: &Path, l: &mut Link, login: &Login, want: &[(String, String)]) -> Result<usize, String> {
    let mut n = 0;
    for chunk in want.chunks(40) {
        for (href, file, etag, text) in texts(l, login, chunk)? {
            crate::store::write_atomic(&dir.join(&file), &text).map_err(|e| e.to_string())?;
            keep_base(dir, &file, &text);
            l.items.insert(file, (href, etag, hash(&text)));
            n += 1;
        }
    }
    Ok(n)
}

/// Up to 40 events as the server has them, in one request (calendar-multiget), else one at a
/// time: each one's href, file, ETag and text. One the server no longer has is left out.
fn texts(l: &Link, login: &Login, chunk: &[(String, String)]) -> Result<Vec<(String, String, String, String)>, String> {
    let mut out = Vec::new();
    let hrefs: String = chunk.iter().map(|(h, _)| format!("<d:href>{}</d:href>", xml::escape(&path_of(h)))).collect();
    let body = format!(r#"<?xml version="1.0" encoding="utf-8"?><c:calendar-multiget xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav"><d:prop><d:getetag/><c:calendar-data/></d:prop>{hrefs}</c:calendar-multiget>"#);
    let r = request("REPORT", &l.url, login, &[("Depth", "1"), ("Content-Type", "application/xml; charset=utf-8")], Some(&body))?;
    let mut got: Vec<(String, String, String)> = Vec::new(); // (href, etag, text)
    if r.status == 207 {
        for resp in xml::parse(&r.body).all("response") {
            if let (Some(h), Some(t)) = (resp.text_of("href"), resp.text_of("calendar-data"))
                && let Some(url) = own_href(&l.url, &h)
            {
                got.push((url, resp.text_of("getetag").unwrap_or_default(), t));
            }
        }
    }
    for (href, file) in chunk {
        let found = got.iter().find(|(h, _, _)| same_href(h, href)).cloned();
        let (etag, text) = match found {
            Some((_, e, t)) => (e, t),
            None => {
                let g = request("GET", href, login, &[], None)?;
                if !g.ok() {
                    continue;
                }
                (g.header("ETag").unwrap_or_default().to_string(), g.body)
            }
        };
        if !is_calendar(&text) {
            continue;
        }
        // Line ends as the format has them.
        let text = if text.contains("\r\n") { text } else { text.replace('\n', "\r\n") };
        out.push((href.clone(), file.clone(), etag, text));
    }
    Ok(out)
}

/// Add a CalDAV account: find its calendars, keep its password in the keyring, and make a folder
/// for each calendar (empty until it's synced). Gives the folders.
pub fn add_account(root: &Path, url: &str, user: &str, pass: &str, name: &str) -> Result<Vec<PathBuf>, String> {
    let login = Login { user: user.trim().to_string(), pass: pass.to_string(), token: String::new(), reach: None };
    let found = discover(url, &login)?;
    let host = url.trim().split("://").last().unwrap_or(url).split('/').next().unwrap_or("server").to_string();
    let name = if name.trim().is_empty() { host } else { name.trim().to_string() };
    let acct = Account { url: url.trim().to_string(), user: login.user.clone(), name, ..Default::default() };
    make_account(root, acct, &found, |id, name| rivet_xdg::keyring::store(&format!("Rivet Calendar password for {name}"), &keyring_attrs(id), pass))
}

/// The Burrow Bubble server this computer is paired with, if it is. Reads the keyring, so it's
/// asked once when a window opens, not every frame.
pub fn paired_cloud() -> Option<String> {
    burrow_bubble_client::Server::saved().map(|s| s.url)
}

/// Add the Burrow Bubble server this computer is paired with as an account: its calendars at
/// `/dav`, signed in to as this computer, and a folder for each (empty until it's synced).
pub fn add_cloud(root: &Path) -> Result<Vec<PathBuf>, String> {
    let server = burrow_bubble_client::Server::saved().ok_or(rivet_i18n::t!("unpaired"))?;
    if accounts().iter().any(|a| a.cloud && (a.url.starts_with(&server.url) || server.rebase(&a.url).is_some())) {
        return Err(rivet_i18n::t!("already-an-account").into());
    }
    let url = format!("{}/dav/", server.url);
    let found = discover(&url, &Login { token: server.token().to_string(), ..Default::default() }).map_err(|e| if e == rivet_i18n::t!("login-refused") { rivet_i18n::t!("pairing-refused").to_string() } else { e })?;
    let acct = Account { url, user: server.device_name.clone(), name: "Burrow Bubble".into(), cloud: true, ..Default::default() };
    make_account(root, acct, &found, |_, _| Ok(()))
}

/// Add a Google or Microsoft account: sign in in the browser (as `own` client when given, else as
/// Rivet), find its calendars, and make a folder for each (empty until it's synced). `cancel` stops the wait for the browser.
pub fn add_signed_in(root: &Path, p: Provider, own: Option<Client>, name: &str, cancel: &std::sync::atomic::AtomicBool) -> Result<Vec<PathBuf>, String> {
    let client = match &own {
        Some(c) if !c.id.trim().is_empty() => Client { id: c.id.trim().to_string(), secret: c.secret.trim().to_string(), audience: c.audience },
        _ => p.builtin().ok_or_else(|| rivet_i18n::t!("no-client-id-add", provider = p.name()))?,
    };
    let tokens = crate::oauth::sign_in(p, &client, Service::Calendar, cancel)?;
    let login = Login { token: tokens.access.clone(), ..Default::default() };
    let (user, found) = match p {
        Provider::Google => google_calendars(&login)?,
        Provider::Microsoft => crate::graph::calendars(&login)?,
    };
    // The same account twice would sync every calendar twice.
    if !user.is_empty() && accounts().iter().any(|a| a.provider == Some(p) && a.user.eq_ignore_ascii_case(&user)) {
        return Err(rivet_i18n::t!("added-already", account = user.as_str()));
    }
    let name = if name.trim().is_empty() { if user.is_empty() { p.name().to_string() } else { user.clone() } } else { name.trim().to_string() };
    let own = own.is_some_and(|c| !c.id.trim().is_empty());
    let acct = Account { url: String::new(), user, name, provider: Some(p), client: if own { client.id.clone() } else { String::new() }, ..Default::default() };
    let user = acct.user.clone();
    make_account(root, acct, &found, |id, name| {
        // Kept as a sign-in Rivet Mail can use too; an account with no address to share it under
        // keeps its token itself.
        if user.is_empty() {
            rivet_xdg::keyring::store(&format!("Rivet Calendar sign-in for {name}"), &token_attrs(id), &tokens.refresh)?;
            crate::oauth::remember(id, &tokens);
            if own && !client.secret.is_empty() {
                rivet_xdg::keyring::store(&format!("Rivet Calendar client secret for {name}"), &client_secret_attrs(id), &client.secret)?;
            }
            return Ok(());
        }
        signins::keep(p, &user, &client, own, Service::Calendar, &tokens).map(|_| ())
    })
}

/// Add an account with a password kept once for every app (`rivet_accounts::passwords`): find
/// its calendars at its CalDAV address and make a folder for each.
pub fn add_shared(root: &Path, shared: &rivet_accounts::passwords::PasswordAccount, name: &str) -> Result<Vec<PathBuf>, String> {
    if accounts().iter().any(|a| a.shared == shared.id) {
        return Err(rivet_i18n::t!("added-already", account = shared.user.as_str()));
    }
    let pass = rivet_accounts::passwords::password(&shared.id).ok_or(rivet_i18n::t!("password-missing"))?;
    let login = Login { user: shared.user.clone(), pass, ..Default::default() };
    let found = discover(&shared.caldav, &login)?;
    let name = if name.trim().is_empty() { shared.user.clone() } else { name.trim().to_string() };
    let acct = Account { url: shared.caldav.clone(), user: shared.user.clone(), name, shared: shared.id.clone(), ..Default::default() };
    make_account(root, acct, &found, |_, _| Ok(()))
}

/// Add an account another Rivet app or the Online Accounts page already added: a sign-in, grown to
/// reach calendars when it doesn't yet (one consent in the browser, `cancel` stops the wait),
/// or a password account.
pub fn add_existing(root: &Path, entry: &rivet_accounts::store::Entry, name: &str, cancel: &std::sync::atomic::AtomicBool) -> Result<Vec<PathBuf>, String> {
    match &entry.kind {
        rivet_accounts::store::Kind::Password(a) => {
            let a = rivet_accounts::passwords::adopt(&a.id, Service::Calendar)?;
            add_shared(root, &a, name).inspect_err(|_| rivet_accounts::passwords::release(&a.id, Service::Calendar))
        }
        rivet_accounts::store::Kind::SignIn(s) => {
            let p = s.provider.ok_or(rivet_i18n::t!("sign-in-no-provider"))?;
            if accounts().iter().any(|a| a.provider == Some(p) && a.user.eq_ignore_ascii_case(&s.user)) {
                return Err(rivet_i18n::t!("added-already", account = s.user.as_str()));
            }
            let s = signins::grow(s, Service::Calendar, cancel)?;
            let login = Login { token: signins::access(&s, Service::Calendar)?, ..Default::default() };
            let (_, found) = match p {
                Provider::Google => google_calendars(&login)?,
                Provider::Microsoft => crate::graph::calendars(&login)?,
            };
            let name = if name.trim().is_empty() { s.user.clone() } else { name.trim().to_string() };
            let acct = Account { user: s.user.clone(), name, provider: Some(p), client: s.client.clone(), ..Default::default() };
            make_account(root, acct, &found, |_, _| Ok(()))
        }
    }
}

/// Remove the accounts here that were removed for every app (on the Online Accounts page, or in another
/// app): their calendars go to the Trash, as when they're removed here. Gives their names.
pub fn let_go_of_removed(root: &Path) -> Vec<String> {
    let gone = rivet_accounts::store::removed();
    if gone.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for a in accounts() {
        let shared = if !a.shared.is_empty() {
            a.shared.clone()
        } else if let Some(p) = a.provider.filter(|_| !a.user.is_empty()) {
            signins::id_for(p, &a.user)
        } else {
            continue;
        };
        if gone.contains(&shared) && signins::list().iter().all(|s| s.id != shared) && remove_account(root, &a.id).is_ok() {
            out.push(a.name);
        }
    }
    out
}

/// A Google account's calendars, from the Calendar API's list of them, each at its CalDAV address;
/// and the account's address (the main calendar's id).
fn google_calendars(login: &Login) -> Result<(String, Vec<Remote>), String> {
    let mut out = Vec::new();
    let mut user = String::new();
    let mut page = String::new();
    loop {
        let url = format!("https://www.googleapis.com/calendar/v3/users/me/calendarList?maxResults=250{}", if page.is_empty() { String::new() } else { format!("&pageToken={}", crate::oauth::encode(&page)) });
        let r = request("GET", &url, login, &[("Accept", "application/json")], None)?;
        if r.status == 403 {
            return Err(rivet_i18n::t!("google-apis-off").into());
        }
        if r.status != 200 {
            return Err(rivet_i18n::t!("google-answered", status = r.status.to_string()));
        }
        let v: serde_json::Value = serde_json::from_str(&r.body).map_err(|e| e.to_string())?;
        for c in v["items"].as_array().into_iter().flatten() {
            let id = c["id"].as_str().unwrap_or_default();
            if id.is_empty() || c["deleted"].as_bool() == Some(true) {
                continue;
            }
            if c["primary"].as_bool() == Some(true) {
                user = id.to_string();
            }
            let name = c["summaryOverride"].as_str().or(c["summary"].as_str()).unwrap_or(id).to_string();
            let role = c["accessRole"].as_str().unwrap_or("");
            out.push(Remote { url: format!("https://apidata.googleusercontent.com/caldav/v2/{}/events/", crate::oauth::encode(id)), name, color: c["backgroundColor"].as_str().and_then(crate::store::parse_color), read_only: role != "owner" && role != "writer", ai: None });
        }
        match v["nextPageToken"].as_str() {
            Some(t) if !t.is_empty() => page = t.to_string(),
            _ => break,
        }
    }
    if out.is_empty() {
        return Err(rivet_i18n::t!("google-no-calendars").into());
    }
    Ok((user, out))
}

/// Save an account and make a folder for each of its calendars. `keep` puts its secrets in the
/// keyring, given its id and name. The first sync is left to the caller: a busy calendar's first
/// download can take minutes, and the account is usable before it's done.
fn make_account(root: &Path, mut acct: Account, found: &[Remote], keep: impl FnOnce(&str, &str) -> Result<(), String>) -> Result<Vec<PathBuf>, String> {
    let mut list = accounts();
    let base: String = acct.name.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect();
    let mut id = base.trim_matches('-').to_string();
    let mut k = 2;
    while list.iter().any(|a| a.id == id) || id.is_empty() {
        id = format!("{}-{k}", base.trim_matches('-'));
        k += 1;
    }
    keep(&id, &acct.name)?;
    acct.id = id.clone();
    list.push(acct);
    save_accounts(&list).map_err(|e| rivet_i18n::t!("cant-save-account", error = e.to_string()))?;
    link_calendars(root, &id, found)
}

/// A folder for each of an account's calendars, linked to it on the server.
pub fn link_calendars(root: &Path, id: &str, found: &[Remote]) -> Result<Vec<PathBuf>, String> {
    let mut store = crate::Store::open(root);
    let mut dirs = Vec::new();
    for (i, r) in found.iter().enumerate() {
        let color = r.color.unwrap_or([[0x72, 0x87, 0xfd], [0x40, 0xa0, 0x2b], [0xdf, 0x8e, 0x1d], [0x88, 0x39, 0xef]][i % 4]);
        let dir = store.create_calendar(&r.name, color).map_err(|e| rivet_i18n::t!("cant-make-calendar", error = e.to_string()))?;
        save_link(&dir, &Link { account: id.to_string(), url: r.url.clone(), items: HashMap::new() }).map_err(|e| e.to_string())?;
        if r.read_only {
            let _ = std::fs::write(dir.join(".read-only"), "");
        }
        if let Some(ai) = r.ai {
            let _ = rivet_xdg::ai::mark(&dir, !ai);
        }
        dirs.push(dir);
    }
    Ok(dirs)
}

/// Remove an account: its calendars here go to the Trash, its password from the keyring. The
/// calendars on the server stay as they are.
pub fn remove_account(root: &Path, id: &str) -> Result<(), String> {
    for d in std::fs::read_dir(root).into_iter().flatten().flatten().map(|e| e.path()) {
        if link(&d).is_some_and(|l| l.account == id) {
            rivet_xdg::trash::trash(&d).map_err(|e| e.to_string())?;
        }
    }
    rivet_xdg::keyring::clear(&keyring_attrs(id));
    rivet_xdg::keyring::clear(&token_attrs(id));
    rivet_xdg::keyring::clear(&client_secret_attrs(id));
    if let Some(a) = accounts().into_iter().find(|a| a.id == id && !a.shared.is_empty()) {
        rivet_accounts::passwords::release(&a.shared, Service::Calendar);
    }
    if let Some(a) = accounts().into_iter().find(|a| a.id == id)
        && let Some(p) = a.provider
        && shared_sign_in(&a, &signins::list()).is_some()
    {
        signins::release(p, &a.user, Service::Calendar);
    }
    let list: Vec<Account> = accounts().into_iter().filter(|a| a.id != id).collect();
    save_accounts(&list).map_err(|e| e.to_string())
}

/// How many changes made here in a calendar folder the next sync sends: events added, changed
/// or deleted since the last one.
pub fn unsent(dir: &Path) -> usize {
    let Some(l) = link(dir) else { return 0 };
    let mut here = std::collections::HashSet::new();
    let mut n = 0;
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "ics")) {
        let name = e.file_name().to_string_lossy().into_owned();
        let Ok(text) = std::fs::read_to_string(e.path()) else { continue };
        if l.items.get(&name).is_none_or(|(_, _, h)| *h != hash(&text)) {
            n += 1;
        }
        here.insert(name);
    }
    n + l.items.keys().filter(|f| !here.contains(*f)).count()
}

/// One calendar that couldn't be synced, with the account it belongs to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyncFailure {
    pub account: String,
    pub calendar: String,
    pub error: Error,
}

impl std::fmt::Display for SyncFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.calendar, self.error)
    }
}

/// Sync every calendar on a server. Gives what changed in all, and why any couldn't be synced.
/// Burrow Bubble accounts sync only while Rivet Calendar's switch for it is on (`burrow_bubble_client::apps`,
/// so Rivet Manager turns the same one); the other accounts always do.
pub fn sync_all(root: &Path) -> (Synced, Vec<SyncFailure>) {
    let mut total = Synced::default();
    let mut problems = Vec::new();
    let cloud_on = burrow_bubble_client::apps::claim(burrow_bubble_client::apps::CALENDAR.id, true);
    let cloud: Vec<Account> = accounts().into_iter().filter(|a| a.cloud).collect();
    if cloud_on {
        for acct in &cloud {
            follow_shares(root, acct);
        }
    }
    let (mut cloud_synced, mut cloud_error) = (0, None);
    for (d, is_cloud) in to_sync(root, &cloud, cloud_on) {
        let r = sync(&d);
        if is_cloud {
            match &r {
                Ok(_) => cloud_synced += 1,
                Err(e) => cloud_error = cloud_error.or(Some(e.message.clone())),
            }
        }
        match r {
            Ok(s) => {
                total.down += s.down;
                total.up += s.up;
                total.removed += s.removed;
                total.merged += s.merged;
                total.copies += s.copies;
            }
            Err(e) => {
                let name = std::fs::read_to_string(d.join("displayname")).unwrap_or_default();
                let account = link(&d).map(|l| l.account).unwrap_or_default();
                problems.push(SyncFailure { account, calendar: name.trim().to_string(), error: e });
            }
        }
    }
    if cloud_on && !cloud.is_empty() {
        let said = match cloud_error {
            Some(e) => Err(e),
            None => Ok(rivet_i18n::t!("synced-calendars", count = cloud_synced)),
        };
        burrow_bubble_client::apps::note(burrow_bubble_client::apps::CALENDAR.id, burrow_bubble_client::apps::Part::Data, &said);
    }
    (total, problems)
}

/// The server calendars a pass syncs, each with whether it's a Burrow Bubble account's: all of
/// them, but a Burrow Bubble account's only while its switch is on.
fn to_sync(root: &Path, cloud: &[Account], cloud_on: bool) -> Vec<(PathBuf, bool)> {
    let mut dirs: Vec<(PathBuf, bool)> = std::fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter_map(|d| {
            let l = link(&d)?;
            let is_cloud = cloud.iter().any(|a| a.id == l.account);
            (cloud_on || !is_cloud).then_some((d, is_cloud))
        })
        .collect();
    dirs.sort();
    dirs
}

/// A Burrow Bubble account's calendars shared with this person, kept up with: one shared since it was
/// added gets a folder, and one whose share ended goes to the Trash. When the server can't be
/// reached, nothing changes.
fn follow_shares(root: &Path, acct: &Account) {
    let Ok(found) = login_for(acct).map_err(String::from).and_then(|login| discover(&acct.url, &login)) else { return };
    mark_from(root, &acct.id, &found);
    let (new, ended) = shares_changed(root, &acct.id, &found);
    for d in ended {
        let _ = rivet_xdg::trash::trash(&d);
    }
    let _ = link_calendars(root, &acct.id, &new);
}

/// Marks the folders of an account's calendars that the server says AI can't read, and unmarks
/// those it says AI can, so a Rivet's computer won't be given a hidden one.
fn mark_from(root: &Path, id: &str, found: &[Remote]) {
    for d in std::fs::read_dir(root).into_iter().flatten().flatten().map(|e| e.path()) {
        let Some(l) = link(&d).filter(|l| l.account == id) else { continue };
        if let Some(ai) = found.iter().find(|r| same_href(&r.url, &l.url)).and_then(|r| r.ai) {
            let _ = rivet_xdg::ai::mark(&d, !ai);
        }
    }
}

/// A Burrow Bubble calendar's name on the server, for its AI switch: the last part of its
/// address. None for another server's calendar and one shared with this person, whose switch is
/// its owner's.
pub fn cloud_id(l: &Link, accounts: &[Account]) -> Option<String> {
    if is_share(&l.url) || !accounts.iter().any(|a| a.cloud && a.id == l.account) {
        return None;
    }
    l.url.trim_end_matches('/').rsplit('/').next().map(rivet_xdg::places::percent_decode).filter(|s| !s.is_empty())
}

/// Marks this person's Burrow Bubble calendars as a server's AI access answer says.
pub fn mark_cloud(root: &Path, access: &burrow_bubble_client::ai::Access) {
    let accounts = accounts();
    for d in std::fs::read_dir(root).into_iter().flatten().flatten().map(|e| e.path()) {
        if let Some(hidden) = link(&d).and_then(|l| cloud_id(&l, &accounts)).and_then(|id| access.hidden("calendar", &id)) {
            let _ = rivet_xdg::ai::mark(&d, hidden);
        }
    }
}

/// Whether a Burrow Bubble calendar is someone else's, shared with this person.
fn is_share(url: &str) -> bool {
    path_of(url).contains("/calendars/@")
}

/// The account's shared calendars on the server with no folder here yet, and the folders of
/// shared calendars the server no longer lists.
fn shares_changed(root: &Path, id: &str, found: &[Remote]) -> (Vec<Remote>, Vec<PathBuf>) {
    let linked: Vec<(PathBuf, Link)> = std::fs::read_dir(root).into_iter().flatten().flatten().map(|e| e.path()).filter_map(|d| link(&d).filter(|l| l.account == id).map(|l| (d, l))).collect();
    let new = found.iter().filter(|r| is_share(&r.url) && !linked.iter().any(|(_, l)| same_href(&l.url, &r.url))).cloned().collect();
    let ended = linked.into_iter().filter(|(_, l)| is_share(&l.url) && !found.iter().any(|r| same_href(&l.url, &r.url))).map(|(d, _)| d).collect();
    (new, ended)
}

/// Sign in to an account again in the browser, and keep the new token in place of the old one.
/// The calendars stay. `cancel` stops the wait for the browser.
pub fn sign_in_again(id: &str, cancel: &std::sync::atomic::AtomicBool) -> Result<(), String> {
    let acct = accounts().into_iter().find(|a| a.id == id).ok_or(rivet_i18n::t!("that-account-gone"))?;
    let p = acct.provider.ok_or(rivet_i18n::t!("password-account"))?;
    let client = client_of(&acct, p)?;
    // Drop a token the server already turned down before the new one is kept.
    crate::oauth::forget(&acct.id);
    if let Some(s) = shared_sign_in(&acct, &signins::list()) {
        signins::forget(&s, Service::Calendar);
    }
    let tokens = crate::oauth::sign_in(p, &client, Service::Calendar, cancel)?;
    let own = !acct.client.is_empty();
    if acct.user.is_empty() {
        rivet_xdg::keyring::store(&format!("Rivet Calendar sign-in for {}", acct.name), &token_attrs(&acct.id), &tokens.refresh)?;
        crate::oauth::remember(&acct.id, &tokens);
    } else {
        signins::keep(p, &acct.user, &client, own, Service::Calendar, &tokens)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_burrow_bubble_switch_decides_whether_its_calendars_sync() {
        use burrow_bubble_client::apps::{CALENDAR, claim_in, set_in};
        let tmp = std::env::temp_dir().join(format!("rivet-cal-switch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let (root, base) = (tmp.join("calendars"), tmp.join("burrow-bubble"));
        for (name, account) in [("cloud", "rc"), ("work", "dav")] {
            std::fs::create_dir_all(root.join(name)).unwrap();
            save_link(&root.join(name), &Link { account: account.into(), url: format!("https://example.org/{name}/"), ..Link::default() }).unwrap();
        }
        std::fs::create_dir_all(root.join("local")).unwrap();
        let cloud = [Account { id: "rc".into(), cloud: true, ..Account::default() }];
        let synced = |on: bool| to_sync(&root, &cloud, on).into_iter().map(|(d, c)| (d.file_name().unwrap().to_string_lossy().into_owned(), c)).collect::<Vec<_>>();
        let both = [("cloud".to_string(), true), ("work".to_string(), false)];

        assert_eq!(synced(claim_in(&base, CALENDAR.id, true, false)), both, "not paired: syncs as before, and nothing written");
        assert!(!base.exists());
        assert_eq!(synced(claim_in(&base, CALENDAR.id, true, true)), both, "paired: the switch starts on");
        set_in(&base, CALENDAR.id, false).unwrap();
        assert_eq!(synced(claim_in(&base, CALENDAR.id, true, true)), [("work".to_string(), false)], "turned off in Rivet Manager: the other accounts still sync");
        set_in(&base, CALENDAR.id, true).unwrap();
        assert_eq!(synced(claim_in(&base, CALENDAR.id, true, true)), both, "and back on");
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn a_burrow_bubble_calendar_hidden_from_ai_is_marked() {
        let body = r#"<?xml version="1.0"?><d:multistatus xmlns:d="DAV:" xmlns:r="https://rivetsoft.github.io/ns/sync/"><d:response><d:href>/dav/calendars/sam/work/</d:href><d:propstat><d:prop><r:ai-access>off</r:ai-access></d:prop></d:propstat></d:response><d:response><d:href>/dav/calendars/sam/home/</d:href><d:propstat><d:prop><r:ai-access>on</r:ai-access></d:prop></d:propstat></d:response><d:response><d:href>/other/</d:href><d:propstat><d:prop><r:ai-access/></d:prop></d:propstat></d:response></d:multistatus>"#;
        let said: Vec<Option<bool>> = xml::parse(body).all("response").iter().map(|r| ai_access(r)).collect();
        assert_eq!(said, [Some(false), Some(true), None]);
        let root = std::env::temp_dir().join(format!("rivet-cal-ai-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let at = |path: &str| format!("https://cloud.example.org/dav/calendars/{path}/");
        for (name, path) in [("work", "sam/work"), ("home", "sam/home"), ("shared", "@s1")] {
            std::fs::create_dir_all(root.join(name)).unwrap();
            save_link(&root.join(name), &Link { account: "rc".into(), url: at(path), ..Link::default() }).unwrap();
        }
        rivet_xdg::ai::mark(&root.join("home"), true).unwrap();
        let remote = |path: &str, ai| Remote { url: at(path), name: path.into(), color: None, read_only: false, ai };
        mark_from(&root, "rc", &[remote("sam/work", Some(false)), remote("sam/home", Some(true)), remote("@s1", Some(false))]);
        assert!(rivet_xdg::ai::is_marked(&root.join("work")));
        assert!(!rivet_xdg::ai::is_marked(&root.join("home")));
        assert!(rivet_xdg::ai::is_marked(&root.join("shared")), "a shared calendar follows its owner's switch");
        let store = crate::Store::open(&root);
        assert_eq!(store.calendars.iter().filter(|c| c.ai_off).map(|c| c.id.as_str()).collect::<Vec<_>>(), ["shared", "work"]);
        assert!(store.calendars.iter().all(|c| c.items.is_empty()), "the marker isn't an event");
        let accounts = [Account { id: "rc".into(), cloud: true, ..Account::default() }];
        assert_eq!(cloud_id(&link(&root.join("work")).unwrap(), &accounts).as_deref(), Some("work"));
        assert_eq!(cloud_id(&link(&root.join("shared")).unwrap(), &accounts), None, "its switch is its owner's");
        assert_eq!(cloud_id(&link(&root.join("work")).unwrap(), &[Account { id: "rc".into(), ..Account::default() }]), None, "another server has no switch");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_burrow_bubble_calendar_follows_its_server_to_a_new_address() {
        let mut server = burrow_bubble_client::Server::with_token("https://cloud.example.org", "t").unwrap();
        server.was = vec!["http://cloud.example.org:8080".into()];
        let mut l = Link { account: "rc".into(), url: "http://cloud.example.org:8080/dav/calendars/sam/work/".into(), items: HashMap::new() };
        l.items.insert("a.ics".into(), ("http://cloud.example.org:8080/dav/calendars/sam/work/a.ics".into(), "e1".into(), "h1".into()));
        l.items.insert("b.ics".into(), ("/dav/calendars/sam/work/b.ics".into(), "e2".into(), "h2".into()));
        assert!(rebase_link(&mut l, &server));
        assert_eq!(l.url, "https://cloud.example.org/dav/calendars/sam/work/");
        assert_eq!(l.items["a.ics"], ("https://cloud.example.org/dav/calendars/sam/work/a.ics".to_string(), "e1".to_string(), "h1".to_string()), "each event keeps its tag, so nothing is sent again");
        assert_eq!(l.items["b.ics"].0, "/dav/calendars/sam/work/b.ics");
        assert!(!rebase_link(&mut l, &server), "already on the new address");
        let mut other = Link { url: "https://caldav.example.net/sam/".into(), ..Link::default() };
        assert!(!rebase_link(&mut other, &server), "another server's calendar stays as it is");
    }

    #[test]
    fn a_burrow_bubble_account_is_kept_with_its_kind_and_no_password() {
        let text = "[burrow-bubble]\nkind=burrow-bubble\nurl=https://cloud.example.com/dav/\nuser=Latitude\nname=Burrow Bubble\n\n[fastmail]\nurl=https://caldav.fastmail.com\nuser=sam\nname=Fastmail\n\n";
        let list = parse_accounts(text);
        assert_eq!((list[0].cloud, list[0].provider), (true, None));
        assert_eq!((list[1].cloud, list[1].provider), (false, None));
        assert_eq!(accounts_text(&list), text);
    }

    /// Against a running Burrow Bubble: BURROW_BUBBLE_E2E_URL and a computer's BURROW_BUBBLE_E2E_TOKEN.
    /// Pairs as a second computer with the connection and calendars in a folder of their own,
    /// adds the Burrow Bubble account, and syncs both ways: an event made here goes up, one changed
    /// on the server comes down. Then forgets the pairing, after which the account can't sync.
    #[test]
    #[ignore]
    fn a_burrow_bubble_account_syncs_both_ways() {
        let url = std::env::var("BURROW_BUBBLE_E2E_URL").unwrap();
        let owner = burrow_bubble_client::Server::with_token(&url, &std::env::var("BURROW_BUBBLE_E2E_TOKEN").unwrap()).unwrap();
        let dir = std::env::temp_dir().join(format!("rivet-cal-cloud-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        // SAFETY: this test is run on its own, so no other thread reads the environment.
        unsafe { std::env::set_var("XDG_CONFIG_HOME", dir.join("config")) };
        let root = dir.join("calendars");
        assert!(add_cloud(&root).is_err(), "not paired yet");
        let code = owner.call("POST", "/api/v1/pairings", Some(serde_json::json!({ "kind": "computer" }))).unwrap()["code"].as_str().unwrap().to_string();
        let server = burrow_bubble_client::Server::pair(&url, &code, "Calendar test").unwrap();
        let dirs = add_cloud(&root).unwrap();
        assert!(add_cloud(&root).is_err(), "added once");
        let cal = dirs.iter().find(|d| std::fs::read_to_string(d.join("displayname")).unwrap_or_default() == "Personal").expect("the server's first calendar").clone();
        let owner_login = Login { token: std::env::var("BURROW_BUBBLE_E2E_TOKEN").unwrap(), ..Default::default() };
        let on_server = |name: &str| request("GET", &format!("{}/dav/calendars/personal/{name}", server.url), &owner_login, &[], None).unwrap();

        // Made here: goes up.
        let ev = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Rivet//Test//EN\r\nBEGIN:VEVENT\r\nUID:e2e-1\r\nDTSTAMP:20261202T090000Z\r\nDTSTART:20261203T140000Z\r\nDTEND:20261203T143000Z\r\nSUMMARY:Made on the laptop\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
        std::fs::write(cal.join("e2e-1.ics"), ev).unwrap();
        let done = sync(&cal).unwrap();
        assert!(done.up >= 1, "{done:?}");
        let got = on_server("e2e-1.ics");
        assert_eq!((got.status, got.body.as_str()), (200, ev));

        // Changed on the server: comes down.
        let changed = ev.replace("Made on the laptop", "Moved on the phone");
        let etag = got.header("ETag").unwrap().to_string();
        let put = request("PUT", &format!("{}/dav/calendars/personal/e2e-1.ics", server.url), &owner_login, &[("If-Match", &etag), ("Content-Type", "text/calendar")], Some(&changed)).unwrap();
        assert_eq!(put.status, 204);
        let done = sync(&cal).unwrap();
        assert_eq!(done.down, 1, "{done:?}");
        assert!(std::fs::read_to_string(cal.join("e2e-1.ics")).unwrap().contains("Moved on the phone"));

        // Deleted here: deleted there.
        std::fs::remove_file(cal.join("e2e-1.ics")).unwrap();
        assert_eq!(sync(&cal).unwrap().removed, 1);
        assert_eq!(on_server("e2e-1.ics").status, 404);

        // Forgotten: the local copy stays, the account says to pair again.
        server.forget().unwrap();
        assert_eq!(sync(&cal).unwrap_err().message, "This computer isn't paired with that Burrow Bubble server anymore. Pair it again to sync.");
        assert!(cal.is_dir());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_share_started_gets_a_folder_and_one_ended_goes() {
        let root = std::env::temp_dir().join(format!("rivet-cal-shares-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let remote = |path: &str, read_only| Remote { url: format!("https://cloud.example.org/dav/calendars/{path}/"), name: path.into(), color: None, read_only, ai: None };
        let dirs = link_calendars(&root, "rc", &[remote("personal", false), remote("@s1", true)]).unwrap();
        assert!(dirs[1].join(".read-only").exists(), "shared to read");
        // Another account's calendars are left to it.
        link_calendars(&root, "other", &[remote("@s9", false)]).unwrap();

        // The server lists a new share and no longer lists the first; Personal is gone too, but it's the account's own.
        let found = [remote("@s1", true), remote("@s2", false)];
        let (new, ended) = shares_changed(&root, "rc", &found[1..]);
        assert_eq!(new, vec![found[1].clone()]);
        assert_eq!(ended, vec![dirs[1].clone()]);
        let (new, ended) = shares_changed(&root, "rc", &found);
        assert_eq!(new, vec![found[1].clone()]);
        assert!(ended.is_empty(), "still shared: {ended:?}");
        // The same share, its path written another way.
        let (new, _) = shares_changed(&root, "rc", &[Remote { url: "https://cloud.example.org/dav/calendars/%40s1".into(), ..found[0].clone() }]);
        assert!(new.is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn accounts_signed_in_before_sharing_keep_their_own_token() {
        // An accounts file as Rivet Calendar 0.1 wrote it.
        let text = "[rivet-example-org]\nkind=google\nurl=\nuser=rivet@example.org\nname=rivet@example.org\n\n[work]\nkind=microsoft\nurl=\nuser=rivet@work.example\nname=Work\nclient=own-id\n\n";
        let list = parse_accounts(text);
        assert_eq!(list.len(), 2);
        assert_eq!((list[0].provider, list[0].user.as_str(), list[0].client.as_str()), (Some(Provider::Google), "rivet@example.org", ""));
        assert_eq!(accounts_text(&list), text);
        // No shared sign-in: the account's own token.
        assert_eq!(shared_sign_in(&list[0], &[]), None);
        // Mail's grant alone doesn't cover calendars, so it isn't used.
        let mail = signins::merged(None, Provider::Google, "rivet@example.org", "", Service::Mail);
        assert_eq!(shared_sign_in(&list[0], std::slice::from_ref(&mail)), None);
        // Once Calendar's scopes are in the grant, it is; but only for the same client.
        let both = signins::merged(Some(&mail), Provider::Google, "rivet@example.org", "", Service::Calendar);
        assert_eq!(shared_sign_in(&list[0], std::slice::from_ref(&both)), Some(both.clone()));
        let ms = signins::merged(None, Provider::Microsoft, "rivet@work.example", "", Service::Calendar);
        assert_eq!(shared_sign_in(&list[1], &[ms]), None);
    }

    #[test]
    fn hrefs_are_made_whole_and_compared() {
        assert_eq!(absolute("https://h.org/dav/cal/", "/dav/cal/a.ics"), "https://h.org/dav/cal/a.ics");
        assert_eq!(own_href("https://h.org/dav/cal/", "/dav/cal/a.ics").as_deref(), Some("https://h.org/dav/cal/a.ics"));
        assert_eq!(own_href("https://h.org/dav/cal/", "https://H.org:443/dav/cal/b.ics").as_deref(), Some("https://H.org:443/dav/cal/b.ics"));
        for other in ["http://169.254.169.254/latest/meta-data/", "http://127.0.0.1:8080/x.ics", "http://h.org/dav/cal/a.ics", "https://h.org:8443/a.ics", "gopher://h.org/a"] {
            assert_eq!(own_href("https://h.org/dav/cal/", other), None, "{other}");
        }
        assert!(is_calendar("BEGIN:VCALENDAR\r\nEND:VCALENDAR\r\n") && !is_calendar("{\"AccessKeyId\":\"x\"}") && !is_calendar("<html>BEGIN:VCALENDAR"));
        assert!(same_href("https://h.org/dav/my%20cal/", "/dav/my cal"));
        assert_eq!(local_name("/dav/cal/Event%201.ics"), "Event_1.ics");
        assert_eq!(local_name("/dav/cal/abc"), "abc.ics");
    }

    #[test]
    fn links_round_trip() {
        let dir = std::env::temp_dir().join(format!("rivet-caldav-link-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut l = Link { account: "me".into(), url: "https://h.org/cal/".into(), items: HashMap::new() };
        l.items.insert("a.ics".into(), ("https://h.org/cal/a.ics".into(), "\"1\"".into(), "ff".into()));
        save_link(&dir, &l).unwrap();
        assert_eq!(link(&dir), Some(l));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
