//! Syncing an address book folder with a server, both ways: a CardDAV server (Nextcloud,
//! Fastmail, iCloud, Radicale…), Google's People API, or Microsoft Graph's contacts. Each is a
//! folder here like any other; `.rivet-carddav` in it says which account, where on the server, and
//! for each file the server's id for it, its version there and what the file was when they last
//! matched. `.rivet-synced` holds each file as it was then, which is what says who changed what.
//!
//! A sync brings down what changed on the server, sends up what changed here (new, changed and
//! deleted contacts), and when both changed the same contact, merges the two ([`merge`]): a change
//! to one field here and to another there both stay, and when both changed the same field the
//! server's is kept and this computer's version becomes a second contact, named as a conflict
//! copy. The same rules Rivet Calendar keeps for events.
//!
//! Google and Microsoft hold fewer fields than a vCard. What they have no field for (a photo, a
//! property another program wrote) stays on this computer's card and is never sent.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use rivet_accounts::http::Login;
use rivet_accounts::{Provider, Service, signins};

use crate::accounts::{self, Account};
use crate::contact::Contact;
use crate::vcard::{self, Card, Prop};

const LINK: &str = ".rivet-carddav";
const SYNCED: &str = ".rivet-synced";

/// An address book folder's link to the server: its account, where, and each file's state when
/// last synced.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Link {
    pub account: String,
    /// The address book's address on a CardDAV server; Google's or Microsoft's API otherwise.
    pub url: String,
    /// File name → (the server's id for it, its version there, the file's hash then).
    pub items: HashMap<String, (String, String, String)>,
}

/// The link of an address book folder, or None for one only on this computer.
pub fn link(dir: &Path) -> Option<Link> {
    let text = std::fs::read_to_string(dir.join(LINK)).ok()?;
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

pub fn save_link(dir: &Path, l: &Link) -> std::io::Result<()> {
    let mut text = format!("account={}\nurl={}\n", l.account, l.url);
    let mut items: Vec<_> = l.items.iter().collect();
    items.sort();
    for (f, (h, e, x)) in items {
        text.push_str(&format!("item={f}\t{h}\t{e}\t{x}\n"));
    }
    let tmp = dir.join(".rivet-carddav.new");
    std::fs::write(&tmp, text)?;
    std::fs::rename(tmp, dir.join(LINK))
}

pub(crate) fn hash(text: &str) -> String {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    text.hash(&mut h);
    format!("{:016x}", h.finish())
}

fn base(dir: &Path, file: &str) -> Option<String> {
    std::fs::read_to_string(dir.join(SYNCED).join(file)).ok()
}

fn keep_base(dir: &Path, file: &str, text: &str) {
    let _ = std::fs::create_dir_all(dir.join(SYNCED));
    let _ = std::fs::write(dir.join(SYNCED).join(file), text);
}

fn drop_base(dir: &Path, file: &str) {
    let _ = std::fs::remove_file(dir.join(SYNCED).join(file));
}

fn write_file(path: &Path, text: &str) -> Result<(), String> {
    let tmp = path.with_extension("vcf.tmp");
    std::fs::write(&tmp, text).and_then(|_| std::fs::rename(&tmp, path)).map_err(|e| format!("Couldn't write a contact: {e}"))
}

/// What a sync did.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Synced {
    pub down: usize,
    pub up: usize,
    pub removed: usize,
    /// Contacts changed on both sides whose changes were put together.
    pub merged: usize,
    /// Contacts both sides changed the same field of: this computer's version, kept as a
    /// second contact.
    pub copies: usize,
}

impl Synced {
    fn add(&mut self, o: &Synced) {
        self.down += o.down;
        self.up += o.up;
        self.removed += o.removed;
        self.merged += o.merged;
        self.copies += o.copies;
    }
}

/// What came of sending a contact.
pub(crate) enum Sent {
    /// Taken: its id there and its new version.
    Done(String, String),
    /// Changed there since (its id): brought down and merged at the next sync.
    Changed(String),
    /// Gone there: sent again as new at the next sync.
    Gone,
}

/// A server's side of a sync. Ids and versions are the server's own: an address and ETag on
/// CardDAV, a resource name and ETag at Google, an id and change key at Microsoft.
pub(crate) trait Remote {
    /// Every contact there, with its version.
    fn list(&mut self) -> Result<Vec<(String, String)>, String>;
    /// One contact as vCard text, with its version; None when it's gone.
    fn get(&mut self, id: &str) -> Result<Option<(String, String)>, String>;
    /// Send a contact: new (no id; `file` is its name here) or over the version it was based on.
    fn put(&mut self, id: Option<&str>, file: &str, text: &str, version: &str) -> Result<Sent, String>;
    /// Delete one, unless it changed there since `version`: false then.
    fn delete(&mut self, id: &str, version: &str) -> Result<bool, String>;
    /// The file a contact new from the server is kept in here.
    fn file_for(&self, id: &str) -> String;
    /// The server's card, with what the server has no field for taken from this computer's.
    fn fold(&self, _here: Option<&str>, there: String) -> String {
        there
    }
}

/// Sync one address book folder with its server.
pub(crate) fn run(dir: &Path, l: &mut Link, server: &mut dyn Remote) -> Result<Synced, String> {
    let mut done = Synced::default();
    let remote = server.list()?;
    let local: HashMap<String, String> =
        std::fs::read_dir(dir).map_err(|e| e.to_string())?.flatten().filter(|e| e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("vcf"))).filter_map(|e| Some((e.file_name().to_string_lossy().into_owned(), std::fs::read_to_string(e.path()).ok()?))).collect();
    let by_id: HashMap<String, String> = l.items.iter().map(|(f, (id, _, _))| (id.clone(), f.clone())).collect();
    let on_server: HashSet<&String> = remote.iter().map(|(id, _)| id).collect();
    let mut fetch: Vec<(String, String)> = Vec::new(); // (id, file)
    let mut clash: Vec<(String, String)> = Vec::new(); // (id, file): changed on both sides
    let mut handled: HashSet<String> = HashSet::new();
    for (id, ver) in &remote {
        let Some(file) = by_id.get(id).cloned() else {
            // New on the server. A file of that name here that was never synced is this
            // computer's contact of the same name: the two are merged, not written over.
            let file = server.file_for(id);
            if local.contains_key(&file) && !l.items.contains_key(&file) {
                clash.push((id.clone(), file))
            } else {
                fetch.push((id.clone(), file))
            }
            continue;
        };
        let (_, old_ver, old_hash) = l.items.get(&file).cloned().unwrap_or_default();
        let here = local.get(&file);
        let changed_here = here.is_some_and(|t| hash(t) != old_hash);
        if *ver != old_ver {
            if changed_here { clash.push((id.clone(), file)) } else { fetch.push((id.clone(), file)) }
        } else if let Some(text) = here {
            if changed_here {
                send(dir, l, server, &file, Some(id), text, ver, &mut done)?;
            }
        } else if server.delete(id, ver)? {
            // Deleted here: deleted there.
            l.items.remove(&file);
            drop_base(dir, &file);
            done.removed += 1;
        } else {
            fetch.push((id.clone(), file));
        }
    }
    // Gone from the server: gone here, unless changed here since (then it goes back up).
    let gone: Vec<String> = l.items.iter().filter(|(_, (id, _, _))| !on_server.contains(id)).map(|(f, _)| f.clone()).collect();
    for file in gone {
        let (_, _, old_hash) = l.items.remove(&file).unwrap_or_default();
        drop_base(dir, &file);
        handled.insert(file.clone());
        match local.get(&file) {
            Some(text) if hash(text) != old_hash => send(dir, l, server, &file, None, text, "", &mut done)?,
            Some(_) => {
                let _ = std::fs::remove_file(dir.join(&file));
                done.removed += 1;
            }
            None => {}
        }
    }
    // New here: sent up.
    handled.extend(fetch.iter().chain(&clash).map(|(_, f)| f.clone()));
    let mut new: Vec<(&String, &String)> = local.iter().filter(|(f, _)| !l.items.contains_key(*f) && !handled.contains(*f)).collect();
    new.sort();
    for (file, text) in new {
        send(dir, l, server, file, None, text, "", &mut done)?;
    }
    // Changed there: brought down.
    for (id, file) in &fetch {
        let Some((there, ver)) = server.get(id)? else { continue };
        let text = server.fold(local.get(file).map(String::as_str), there);
        write_file(&dir.join(file), &text)?;
        keep_base(dir, file, &text);
        l.items.insert(file.clone(), (id.clone(), ver, hash(&text)));
        done.down += 1;
    }
    // Changed on both sides: merged. What the result has that the server's doesn't is sent
    // back over the version it was merged with; when both changed the same field, this
    // computer's version goes up as a second contact, written before anything of this
    // computer's is written over.
    let (device, day) = copy_named();
    for (id, file) in &clash {
        let Some(here) = local.get(file) else { continue };
        let Some((there, ver)) = server.get(id)? else { continue };
        let there = server.fold(Some(here), there);
        let m = merge(base(dir, file).as_deref(), here, &there, &device, &day);
        if let Some((name, copy)) = &m.copy {
            write_file(&dir.join(name), copy)?;
            done.copies += 1;
        }
        write_file(&dir.join(file), &m.text)?;
        keep_base(dir, file, &there);
        l.items.insert(file.clone(), (id.clone(), ver.clone(), hash(&there)));
        if m.text == there {
            done.down += 1;
        } else {
            send(dir, l, server, file, Some(id), &m.text, &ver, &mut done)?;
            done.merged += 1;
        }
        if let Some((name, copy)) = &m.copy {
            send(dir, l, server, name, None, copy, "", &mut done)?;
        }
    }
    Ok(done)
}

#[allow(clippy::too_many_arguments)]
fn send(dir: &Path, l: &mut Link, server: &mut dyn Remote, file: &str, id: Option<&str>, text: &str, ver: &str, done: &mut Synced) -> Result<(), String> {
    match server.put(id, file, text, ver)? {
        Sent::Done(id, ver) => {
            l.items.insert(file.to_string(), (id, ver, hash(text)));
            keep_base(dir, file, text);
            done.up += 1;
        }
        // Its version is unknown here now, so the next sync merges the server's with this one.
        Sent::Changed(id) => {
            l.items.insert(file.to_string(), (id, String::new(), String::new()));
        }
        Sent::Gone => {
            l.items.remove(file);
            drop_base(dir, file);
        }
    }
    Ok(())
}

/// This computer's name and today, which name a conflict copy.
fn copy_named() -> (String, String) {
    let device = ["/etc/hostname", "/proc/sys/kernel/hostname"].iter().find_map(|p| std::fs::read_to_string(p).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())).unwrap_or_default();
    (device, chrono::Local::now().format("%Y-%m-%d").to_string())
}

/// Two versions of a contact merged.
#[derive(Clone, Debug, PartialEq)]
pub struct Merged {
    pub text: String,
    /// When both changed the same field: this computer's version as a contact of its own (its
    /// file name and text).
    pub copy: Option<(String, String)>,
}

/// Properties that say which card and which version it is, not what it holds: the server's are kept.
const BOOKKEEPING: [&str; 4] = ["VERSION", "UID", "PRODID", "REV"];

/// Properties a card can hold several of, merged one by one: an email added here and another
/// added there are both kept.
const LISTS: [&str; 6] = ["EMAIL", "TEL", "ADR", "URL", "IMPP", "X-ABLABEL"];

fn card(text: &str) -> Option<Card> {
    vcard::parse(text).into_iter().find(|c| c.name == "VCARD")
}

fn values(c: &Card, name: &str) -> Vec<Prop> {
    c.props.iter().filter(|p| p.name == name).cloned().collect()
}

fn line(p: &Prop) -> String {
    Card { name: String::new(), props: vec![p.clone()], subs: Vec::new() }.write()
}

/// What tells one entry of a list from another: the address or number, as compared.
fn entry_key(p: &Prop) -> String {
    match p.name.as_str() {
        "TEL" => p.value.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '+').collect(),
        "X-ABLABEL" => format!("{}.{}", p.group, p.value),
        "ADR" => p.value.to_lowercase(),
        _ => p.value.trim().to_lowercase(),
    }
}

/// One list merged, entry by entry as a field is. Whether an entry changed two ways.
fn merge_list(base: &[Prop], here: &[Prop], there: &[Prop]) -> (Vec<Prop>, bool) {
    let find = |list: &[Prop], k: &str| list.iter().find(|x| entry_key(x) == k).cloned();
    let mut out = Vec::new();
    let mut clash = false;
    let mut seen = HashSet::new();
    for x in there.iter().chain(here) {
        let k = entry_key(x);
        if !seen.insert(k.clone()) {
            continue;
        }
        let (b, h, t) = (find(base, &k), find(here, &k), find(there, &k));
        let keep = if h == t || h == b {
            t
        } else if t == b {
            h
        } else {
            clash = true;
            t.or(h)
        };
        out.extend(keep);
    }
    (out, clash)
}

/// The card's lines in an order that doesn't matter, for saying whether two hold the same.
fn canon(c: &Card) -> Vec<String> {
    let mut v: Vec<String> = c.props.iter().map(line).collect();
    v.sort();
    v
}

/// Merge this computer's version of a contact with the server's, which both came from the
/// base (None when no version both had is known), field by field: a field changed on one side
/// takes that side's value, and a field both changed keeps the server's, with this computer's
/// version returned as a copy. The device and the day name the copy.
pub fn merge(base: Option<&str>, here: &str, there: &str, device: &str, day: &str) -> Merged {
    let theirs = Merged { text: there.to_string(), copy: None };
    if here == there {
        return theirs;
    }
    // A file here that can't be read holds nothing to keep; a server's that can't is left to
    // the server, with this computer's kept apart.
    let Some(h) = card(here) else { return theirs };
    let Some(t) = card(there) else { return Merged { copy: copy_of(here, device, day), ..theirs } };
    let b = base.and_then(card);
    let mut out = Card::new("VCARD");
    out.props = t.props.iter().filter(|p| BOOKKEEPING.contains(&p.name.as_str())).cloned().collect();
    out.subs = t.subs.clone();
    let mut clash = false;
    let mut done = HashSet::new();
    for p in t.props.iter().chain(&h.props) {
        let f = p.name.as_str();
        if BOOKKEEPING.contains(&f) || !done.insert(f.to_string()) {
            continue;
        }
        let (hv, tv) = (values(&h, f), values(&t, f));
        let bv = b.as_ref().map(|b| values(b, f));
        let keep = if LISTS.contains(&f) {
            let (v, c) = merge_list(bv.as_deref().unwrap_or(&[]), &hv, &tv);
            clash |= c;
            v
        } else if hv == tv || bv.as_ref() == Some(&hv) {
            tv
        } else if bv.as_ref() == Some(&tv) {
            hv
        } else {
            clash = true;
            tv
        };
        out.props.extend(keep);
    }
    let text = if canon(&out) == canon(&t) { there.to_string() } else { out.write() };
    Merged { text, copy: if clash { copy_of(here, device, day) } else { None } }
}

/// This computer's version as a contact of its own: a new UID, the computer and the day in its
/// name, and the contact it's a copy of noted.
fn copy_of(here: &str, device: &str, day: &str) -> Option<(String, String)> {
    let mut c = Contact::from_card(card(here)?);
    let of = c.uid.clone();
    c.uid = Contact::new().uid;
    let device = if device.trim().is_empty() { "this computer" } else { device.trim() };
    let name = c.display_name();
    c.formatted = format!("{} (conflict, {device}, {day})", if name.is_empty() { "Contact" } else { &name });
    c.card.set(Prop::new("X-RIVET-CONFLICT-OF", vcard::escape(&of)));
    Some((crate::store::file_name(&c.uid), c.write()))
}

/// The properties Google's and Microsoft's contacts hold, as Rivet reads and writes them.
pub(crate) const HELD: [&str; 10] = ["FN", "N", "NICKNAME", "EMAIL", "TEL", "ADR", "ORG", "TITLE", "BDAY", "NOTE"];

/// A card from Google or Microsoft, with each property they have no field for taken from this
/// computer's card (the UID it was made with, a photo, another program's own property).
pub(crate) fn keep_unheld(here: Option<&str>, there: String) -> String {
    let (Some(h), Some(t)) = (here.and_then(card), card(&there)) else { return there };
    let mut out = Card::new("VCARD");
    out.props = t.props.iter().filter(|p| p.name == "VERSION" || HELD.contains(&p.name.as_str())).cloned().collect();
    let mut names: Vec<&str> = Vec::new();
    for p in t.props.iter().chain(&h.props) {
        let n = p.name.as_str();
        if n != "VERSION" && !HELD.contains(&n) && !names.contains(&n) {
            names.push(n);
        }
    }
    for n in names {
        let from = if h.props.iter().any(|p| p.name == n) { &h } else { &t };
        out.props.extend(values(from, n));
    }
    out.write()
}

// ---- accounts

pub use rivet_accounts::SignIn;

/// The Google and Microsoft sign-ins Rivet Calendar and Rivet Mail keep: the accounts whose
/// contacts can be added without signing in again.
pub fn sign_ins() -> Vec<SignIn> {
    signins::list().into_iter().filter(|s| s.provider.is_some() && !s.user.is_empty()).collect()
}

fn keyring_attrs(id: &str) -> [(&str, &str); 2] {
    [("service", "rivet-contacts"), ("account", id)]
}

fn password(id: &str) -> Option<String> {
    rivet_xdg::keyring::lookup(&keyring_attrs(id))
}

/// The shared sign-in a Google or Microsoft account uses.
fn sign_in_of(a: &Account) -> Option<signins::SignIn> {
    let p = a.provider?;
    signins::find(p, &a.user).filter(|s| s.client == a.client)
}

/// How an account's requests sign in: its password, or a current token from the shared sign-in.
pub fn login_for(a: &Account) -> Result<Login, String> {
    if a.cloud {
        return Err(rivet_i18n::t!("bubble-not-yet").into());
    }
    if !a.shared.is_empty() {
        let pass = rivet_accounts::passwords::password(&a.shared).ok_or(rivet_i18n::t!("password-missing"))?;
        return Ok(Login { user: a.user.clone(), pass, ..Default::default() });
    }
    let Some(p) = a.provider else {
        return Ok(Login { user: a.user.clone(), pass: password(&a.id).ok_or(rivet_i18n::t!("password-missing-remove"))?, token: String::new(), reach: None });
    };
    let s = sign_in_of(a).ok_or(rivet_i18n::t!("not-signed-in"))?;
    if !s.covers(Service::Contacts) {
        return Err(rivet_i18n::t!("no-contacts-grant", provider = p.name()));
    }
    Ok(Login { token: signins::access(&s, Service::Contacts)?, ..Default::default() })
}

/// Whether a sync error means the account has to be signed in to again: one of the sign-ins
/// turned down here, in the person's language, or one rivet-accounts turned down (in English).
pub fn needs_sign_in(err: &str) -> bool {
    [rivet_i18n::t!("login-refused"), rivet_i18n::t!("google-sign-in-refused"), rivet_i18n::t!("microsoft-sign-in-refused"), rivet_i18n::t!("not-signed-in")].iter().any(|w| err.contains(w)) || ["signed this account out", "isn't signed in"].iter().any(|w| err.contains(w))
}

/// Sync one address book folder with its account, signed in as `login`.
pub(crate) fn sync_with(dir: &Path, a: &Account, login: &Login, l: &mut Link) -> Result<Synced, String> {
    let url = l.url.clone();
    match a.provider {
        None => run(dir, l, &mut crate::carddav::Dav { url, login }),
        Some(Provider::Google) => run(dir, l, &mut crate::google::People { base: url, login }),
        Some(Provider::Microsoft) => run(dir, l, &mut crate::graph::Contacts { base: url, login }),
    }
}

/// Sync one address book folder with its server. What was done before an error is kept.
pub fn sync(dir: &Path) -> Result<Synced, String> {
    let mut l = link(dir).ok_or(rivet_i18n::t!("not-on-server"))?;
    let acct = accounts::accounts().into_iter().find(|a| a.id == l.account).ok_or(rivet_i18n::t!("account-gone"))?;
    let login = login_for(&acct)?;
    let result = sync_with(dir, &acct, &login, &mut l);
    if result.as_ref().is_err_and(|e| needs_sign_in(e))
        && let Some(s) = sign_in_of(&acct)
    {
        signins::forget(&s, Service::Contacts);
    }
    save_link(dir, &l).map_err(|e| rivet_i18n::t!("cant-keep-synced", error = e.to_string()))?;
    result
}

/// Sync every address book under `root` that's on a server. Each that failed, with why.
pub fn sync_all(root: &Path) -> (Synced, Vec<(PathBuf, String)>) {
    let mut all = Synced::default();
    let mut failed = Vec::new();
    for dir in std::fs::read_dir(root).into_iter().flatten().flatten().map(|e| e.path()).filter(|d| d.join(LINK).is_file()) {
        match sync(&dir) {
            Ok(s) => all.add(&s),
            Err(e) => failed.push((dir, e)),
        }
    }
    (all, failed)
}

/// Whether any address book under `root` is on a server.
pub fn any_linked(root: &Path) -> bool {
    std::fs::read_dir(root).into_iter().flatten().flatten().any(|e| e.path().join(LINK).is_file())
}

/// How many changes made here the next sync of a folder sends.
pub fn unsent(dir: &Path) -> usize {
    let Some(l) = link(dir) else { return 0 };
    let mut here = HashSet::new();
    let mut n = 0;
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten().filter(|e| e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("vcf"))) {
        let name = e.file_name().to_string_lossy().into_owned();
        let Ok(text) = std::fs::read_to_string(e.path()) else { continue };
        if l.items.get(&name).is_none_or(|(_, _, h)| *h != hash(&text)) {
            n += 1;
        }
        here.insert(name);
    }
    n + l.items.keys().filter(|f| !here.contains(*f)).count()
}

/// Save an account and make an address book folder for each of its address books on the
/// server (`(address, name)`), empty until the first sync. `keep` puts its secrets in the
/// keyring, given its id.
fn make_account(root: &Path, mut acct: Account, found: &[(String, String)], keep: impl FnOnce(&str) -> Result<(), String>) -> Result<Vec<PathBuf>, String> {
    let mut list = accounts::accounts();
    let slug: String = acct.name.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect();
    let slug = slug.trim_matches('-').to_string();
    let mut id = if slug.is_empty() { "account".to_string() } else { slug.clone() };
    let mut k = 2;
    while list.iter().any(|a| a.id == id) {
        id = format!("{}-{k}", if slug.is_empty() { "account" } else { &slug });
        k += 1;
    }
    keep(&id)?;
    acct.id = id.clone();
    list.push(acct);
    accounts::save(&list).map_err(|e| rivet_i18n::t!("cant-save-account", error = e.to_string()))?;
    let mut store = crate::Store::open(root);
    let mut dirs = Vec::new();
    for (url, name) in found {
        let book = store.create_book(name, None).map_err(|e| rivet_i18n::t!("cant-make-book", error = e.to_string()))?;
        let dir = root.join(book);
        save_link(&dir, &Link { account: id.clone(), url: url.clone(), items: HashMap::new() }).map_err(|e| e.to_string())?;
        dirs.push(dir);
    }
    Ok(dirs)
}

/// Add a CardDAV account: find its address books with the user name and password, keep the
/// password in the keyring, and make a folder for each.
pub fn add_carddav(root: &Path, url: &str, user: &str, pass: &str, name: &str) -> Result<Vec<PathBuf>, String> {
    let url = url.trim();
    let url = if url.contains("://") { url.to_string() } else { format!("https://{url}") };
    let login = Login { user: user.to_string(), pass: pass.to_string(), token: String::new(), reach: None };
    let found = crate::carddav::discover(&url, &login)?;
    let name = if name.trim().is_empty() { user.to_string() } else { name.trim().to_string() };
    let acct = Account { url, user: user.to_string(), name: name.clone(), ..Default::default() };
    make_account(root, acct, &found, |id| rivet_xdg::keyring::store(&format!("Rivet Contacts password for {name}"), &keyring_attrs(id), pass))
}

/// Add a Google or Microsoft account's contacts through the sign-in Rivet Calendar or Rivet
/// Mail already keeps for it. When that grant doesn't reach contacts yet, the browser opens to
/// add them to it: the same sign-in, grown, never a second one.
pub fn add_signed_in(root: &Path, s: &signins::SignIn, cancel: &std::sync::atomic::AtomicBool) -> Result<Vec<PathBuf>, String> {
    let p = s.provider.ok_or(rivet_i18n::t!("sign-in-no-provider"))?;
    if accounts::accounts().iter().any(|a| a.provider == Some(p) && a.user.eq_ignore_ascii_case(&s.user)) {
        return Err(rivet_i18n::t!("added-already", user = s.user.as_str()));
    }
    let s = signins::grow(s, Service::Contacts, cancel)?;
    let url = match p {
        Provider::Google => crate::google::PEOPLE.to_string(),
        Provider::Microsoft => crate::graph::GRAPH.to_string(),
    };
    let acct = Account { url: url.clone(), user: s.user.clone(), name: s.user.clone(), provider: Some(p), client: s.client.clone(), ..Default::default() };
    make_account(root, acct, &[(url, s.user.clone())], |_| Ok(()))
}

/// Add an account with a password kept once for every app (`rivet_accounts::passwords`): find
/// its address books at its CardDAV address and make a folder for each.
pub fn add_shared(root: &Path, shared: &rivet_accounts::passwords::PasswordAccount, name: &str) -> Result<Vec<PathBuf>, String> {
    if accounts::accounts().iter().any(|a| a.shared == shared.id) {
        return Err(rivet_i18n::t!("added-already", user = shared.user.as_str()));
    }
    let url = shared.carddav.trim();
    let url = if url.contains("://") { url.to_string() } else { format!("https://{url}") };
    let pass = rivet_accounts::passwords::password(&shared.id).ok_or(rivet_i18n::t!("password-missing"))?;
    let found = crate::carddav::discover(&url, &Login { user: shared.user.clone(), pass, ..Default::default() })?;
    let name = if name.trim().is_empty() { shared.user.clone() } else { name.trim().to_string() };
    let acct = Account { url, user: shared.user.clone(), name, shared: shared.id.clone(), ..Default::default() };
    make_account(root, acct, &found, |_| Ok(()))
}

/// Add an account another Rivet app or the Online Accounts page already added.
pub fn add_existing(root: &Path, entry: &rivet_accounts::store::Entry, cancel: &std::sync::atomic::AtomicBool) -> Result<Vec<PathBuf>, String> {
    match &entry.kind {
        rivet_accounts::store::Kind::SignIn(s) => add_signed_in(root, s, cancel),
        rivet_accounts::store::Kind::Password(a) => {
            let a = rivet_accounts::passwords::adopt(&a.id, Service::Contacts)?;
            add_shared(root, &a, "").inspect_err(|_| rivet_accounts::passwords::release(&a.id, Service::Contacts))
        }
    }
}

/// Remove the accounts here that were removed for every app (on the Online Accounts page, or in
/// another app): their address books go to the Trash. Gives their names.
pub fn let_go_of_removed(root: &Path) -> Vec<String> {
    let gone = rivet_accounts::store::removed();
    if gone.is_empty() {
        return Vec::new();
    }
    let kept = signins::list();
    let mut out = Vec::new();
    for a in accounts::accounts() {
        let id = if !a.shared.is_empty() {
            a.shared.clone()
        } else if let Some(p) = a.provider {
            signins::id_for(p, &a.user)
        } else {
            continue;
        };
        if gone.contains(&id) && kept.iter().all(|s| s.id != id) && rivet_accounts::passwords::find(&id).is_none() && remove_account(root, &a.id).is_ok() {
            out.push(a.name);
        }
    }
    out
}

/// Remove an account: its address books here go to the Trash, its password from the keyring,
/// and Rivet Contacts lets go of its sign-in. The contacts on the server stay as they are.
pub fn remove_account(root: &Path, id: &str) -> Result<(), String> {
    for d in std::fs::read_dir(root).into_iter().flatten().flatten().map(|e| e.path()) {
        if link(&d).is_some_and(|l| l.account == id) {
            rivet_xdg::trash::trash(&d).map_err(|e| e.to_string())?;
        }
    }
    rivet_xdg::keyring::clear(&keyring_attrs(id));
    let list = accounts::accounts();
    if let Some(a) = list.iter().find(|a| a.id == id)
        && let Some(p) = a.provider
    {
        signins::release(p, &a.user, Service::Contacts);
    }
    if let Some(a) = list.iter().find(|a| a.id == id && !a.shared.is_empty()) {
        rivet_accounts::passwords::release(&a.shared, Service::Contacts);
    }
    let rest: Vec<Account> = list.into_iter().filter(|a| a.id != id).collect();
    accounts::save(&rest).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card_text(lines: &[&str]) -> String {
        let mut s = String::from("BEGIN:VCARD\r\nVERSION:3.0\r\nUID:one\r\n");
        for l in lines {
            s.push_str(l);
            s.push_str("\r\n");
        }
        s.push_str("END:VCARD\r\n");
        s
    }

    #[test]
    fn a_change_on_each_side_keeps_both() {
        let base = card_text(&["FN:Ada", "TITLE:Analyst", "NOTE:Met at the conference", "EMAIL:ada@example.com"]);
        let here = card_text(&["FN:Ada", "TITLE:Analyst", "NOTE:Lunch on Fridays", "EMAIL:ada@example.com", "EMAIL:ada@home.example"]);
        let there = card_text(&["FN:Ada", "TITLE:Engineer", "NOTE:Met at the conference", "EMAIL:ada@example.com", "EMAIL:ada@work.example"]);
        let m = merge(Some(&base), &here, &there, "laptop", "2026-12-08");
        assert!(m.copy.is_none());
        for l in ["TITLE:Engineer", "NOTE:Lunch on Fridays", "EMAIL:ada@home.example", "EMAIL:ada@work.example", "EMAIL:ada@example.com"] {
            assert!(m.text.contains(l), "{l} isn't in {}", m.text);
        }
    }

    #[test]
    fn the_same_field_changed_twice_keeps_the_server_s_and_copies_this_one() {
        let base = card_text(&["FN:Ada", "TITLE:Analyst"]);
        let here = card_text(&["FN:Ada", "TITLE:Manager"]);
        let there = card_text(&["FN:Ada", "TITLE:Director"]);
        let m = merge(Some(&base), &here, &there, "laptop", "2026-12-08");
        assert_eq!(m.text, there);
        let (file, copy) = m.copy.unwrap();
        assert!(file.ends_with(".vcf"));
        assert!(copy.contains("TITLE:Manager") && copy.contains("FN:Ada (conflict\\, laptop\\, 2026-12-08)") && copy.contains("X-RIVET-CONFLICT-OF:one"), "{copy}");
        assert!(!copy.contains("UID:one\r"));
    }

    #[test]
    fn a_card_from_google_keeps_what_google_has_no_field_for() {
        let here = card_text(&["FN:Ada", "X-SOCIAL:kept", "TITLE:Analyst"]);
        let there = "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:google-1\r\nFN:Ada L\r\nEND:VCARD\r\n".to_string();
        let out = keep_unheld(Some(&here), there);
        assert!(out.contains("FN:Ada L") && out.contains("X-SOCIAL:kept") && out.contains("UID:one") && !out.contains("TITLE:Analyst"), "{out}");
    }

    #[test]
    fn a_link_round_trips() {
        let dir = std::env::temp_dir().join(format!("rivet-card-link-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut l = Link { account: "work".into(), url: "https://dav.example/books/".into(), items: HashMap::new() };
        l.items.insert("ada.vcf".into(), ("https://dav.example/books/ada.vcf".into(), "\"1\"".into(), "abc".into()));
        save_link(&dir, &l).unwrap();
        assert_eq!(link(&dir), Some(l));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
