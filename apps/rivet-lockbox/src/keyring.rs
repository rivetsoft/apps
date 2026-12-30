//! The collections as the daemon holds them, with no D-Bus: which are locked, their items while
//! unlocked, the aliases, and every change written straight to disk through rivet-lockbox-store.
//! The bus side (service.rs) turns calls into these and these into object paths.

use rivet_lockbox_store::{Collection, DataKey, Error, Item, Sealed, Store, seal};
use std::collections::BTreeMap;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use zeroize::Zeroizing;

/// The collection kept only in memory, gone when the daemon stops: the spec's `session` alias.
pub const SESSION: &str = "session";
/// The collection the login password unlocks.
pub const LOGIN: &str = "login";

/// Why something couldn't be done, in the terms the bus answers with.
#[derive(Debug)]
pub enum Fail {
    NoSuchObject,
    IsLocked,
    /// The password didn't open it.
    WrongPassword,
    Invalid(&'static str),
    Store(Error),
}

impl From<Error> for Fail {
    fn from(e: Error) -> Self {
        match e {
            Error::WrongPassword => Fail::WrongPassword,
            e => Fail::Store(e),
        }
    }
}

impl std::fmt::Display for Fail {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Fail::NoSuchObject => f.write_str("no such item or collection"),
            Fail::IsLocked => f.write_str("locked"),
            Fail::WrongPassword => f.write_str("wrong password"),
            Fail::Invalid(what) => f.write_str(what),
            Fail::Store(e) => e.fmt(f),
        }
    }
}

pub fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

struct Open {
    collection: Collection,
    /// `None` for the session collection, which is never written.
    key: Option<DataKey>,
}

/// One collection: its file as last read while locked, and its items while unlocked.
pub struct Coll {
    label: String,
    created: u64,
    sealed: Option<Sealed>,
    open: Option<Open>,
}

impl Coll {
    pub fn label(&self) -> &str {
        self.open.as_ref().map(|o| o.collection.label.as_str()).unwrap_or(&self.label)
    }

    pub fn created(&self) -> u64 {
        self.created
    }

    pub fn modified(&self) -> u64 {
        self.open.as_ref().map(|o| o.collection.modified).unwrap_or(self.created)
    }

    pub fn locked(&self) -> bool {
        self.open.is_none()
    }

    /// The item ids: from the items while unlocked, from the file's index while locked.
    pub fn item_ids(&self) -> Vec<u32> {
        match (&self.open, &self.sealed) {
            (Some(o), _) => o.collection.items.iter().map(|i| i.id).collect(),
            (None, Some(s)) => s.item_ids().collect(),
            (None, None) => Vec::new(),
        }
    }

    /// An item, while unlocked.
    pub fn item(&self, id: u32) -> Option<&Item> {
        self.open.as_ref()?.collection.get(id)
    }

    pub fn has_item(&self, id: u32) -> bool {
        self.item_ids().contains(&id)
    }

    fn search(&self, wanted: &[(&str, &str)]) -> Vec<u32> {
        match (&self.open, &self.sealed) {
            (Some(o), _) => o.collection.search(wanted),
            (None, Some(s)) => s.search(wanted),
            (None, None) => Vec::new(),
        }
    }
}

/// An item found: its collection and id.
pub type Found = (String, u32);

/// Every collection, the aliases, and the folder they're kept in.
pub struct Keyring {
    store: Store,
    cols: BTreeMap<String, Coll>,
    aliases: BTreeMap<String, String>,
}

impl Keyring {
    /// Reads every collection file in the folder (all locked) and the aliases, and makes the
    /// session collection. A file that can't be read is left alone and reported, never
    /// replaced.
    pub fn load(store: Store) -> Result<(Self, Vec<String>), Error> {
        let mut cols = BTreeMap::new();
        let mut problems = Vec::new();
        for id in store.ids()? {
            match store.read(&id).and_then(|b| b.map(|b| Sealed::parse(&b)).transpose()) {
                Ok(Some(sealed)) => {
                    cols.insert(id, Coll { label: sealed.label().to_string(), created: sealed.created(), sealed: Some(sealed), open: None });
                }
                Ok(None) => {}
                Err(e) => problems.push(format!("{id}: {e}")),
            }
        }
        let t = now();
        cols.insert(SESSION.into(), Coll { label: "Session".into(), created: t, sealed: None, open: Some(Open { collection: Collection::new("Session", t), key: None }) });
        let mut aliases = BTreeMap::new();
        if let Ok(text) = std::fs::read_to_string(store.dir().join("aliases")) {
            for line in text.lines() {
                if let Some((name, id)) = line.split_once('=')
                    && valid_alias(name)
                    && cols.contains_key(id)
                {
                    aliases.insert(name.to_string(), id.to_string());
                }
            }
        }
        let mut k = Self { store, cols, aliases };
        k.default_aliases();
        Ok((k, problems))
    }

    /// Takes in a collection whose file appeared after the daemon started (the login hand-off
    /// makes the login collection at the first login): true when it's new here.
    pub fn adopt(&mut self, id: &str) -> bool {
        if self.cols.contains_key(id) {
            return false;
        }
        let Ok(Some(bytes)) = self.store.read(id) else { return false };
        let Ok(sealed) = Sealed::parse(&bytes) else { return false };
        self.cols.insert(id.to_string(), Coll { label: sealed.label().to_string(), created: sealed.created(), sealed: Some(sealed), open: None });
        self.default_aliases();
        let _ = self.save_aliases();
        true
    }

    /// `login` names the login collection, `default` it too until someone chooses another,
    /// and `session` the session collection.
    fn default_aliases(&mut self) {
        self.aliases.insert(SESSION.into(), SESSION.into());
        if self.cols.contains_key(LOGIN) {
            self.aliases.insert(LOGIN.into(), LOGIN.into());
            self.aliases.entry("default".into()).or_insert_with(|| LOGIN.into());
        }
        self.aliases.retain(|_, id| self.cols.contains_key(id.as_str()));
    }

    pub fn store(&self) -> &Store {
        &self.store
    }

    pub fn ids(&self) -> Vec<String> {
        self.cols.keys().cloned().collect()
    }

    pub fn get(&self, id: &str) -> Option<&Coll> {
        self.cols.get(id)
    }

    pub fn aliases(&self) -> &BTreeMap<String, String> {
        &self.aliases
    }

    pub fn alias(&self, name: &str) -> Option<&str> {
        self.aliases.get(name).map(String::as_str)
    }

    /// Points an alias at a collection, or removes it.
    pub fn set_alias(&mut self, name: &str, id: Option<&str>) -> Result<(), Fail> {
        if !valid_alias(name) || name == SESSION {
            return Err(Fail::Invalid("alias name"));
        }
        match id {
            Some(id) if !self.cols.contains_key(id) => return Err(Fail::NoSuchObject),
            Some(id) => {
                self.aliases.insert(name.into(), id.into());
            }
            None => {
                self.aliases.remove(name);
            }
        }
        self.save_aliases()
    }

    fn save_aliases(&self) -> Result<(), Fail> {
        let text: String = self.aliases.iter().filter(|(n, _)| n.as_str() != SESSION).map(|(n, id)| format!("{n}={id}\n")).collect();
        let dir = self.store.dir();
        let tmp = dir.join(format!(".aliases.{}.tmp", std::process::id()));
        let _ = std::fs::remove_file(&tmp);
        let mut f = std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).custom_flags(libc::O_NOFOLLOW).open(&tmp).map_err(Error::Io)?;
        f.write_all(text.as_bytes()).and_then(|_| f.sync_all()).map_err(Error::Io)?;
        std::fs::rename(&tmp, dir.join("aliases")).map_err(Error::Io)?;
        Ok(())
    }

    /// Items with every asked-for attribute: (collection, item) pairs, unlocked and locked.
    pub fn search(&self, wanted: &[(&str, &str)]) -> (Vec<Found>, Vec<Found>) {
        let (mut unlocked, mut locked) = (Vec::new(), Vec::new());
        for (id, c) in &self.cols {
            let found = c.search(wanted).into_iter().map(|i| (id.clone(), i));
            if c.locked() { locked.extend(found) } else { unlocked.extend(found) }
        }
        (unlocked, locked)
    }

    pub fn search_in(&self, id: &str, wanted: &[(&str, &str)]) -> Result<Vec<u32>, Fail> {
        Ok(self.cols.get(id).ok_or(Fail::NoSuchObject)?.search(wanted))
    }

    /// The collection's file as it is on disk now, read under the folder's lock.
    fn fresh(&self, id: &str) -> Result<Sealed, Fail> {
        let bytes = self.store.read(id)?.ok_or(Fail::NoSuchObject)?;
        Ok(Sealed::parse(&bytes)?)
    }

    /// Unlocks a collection with its password. A file with weaker key settings than today's
    /// defaults is written again with them.
    #[cfg(test)]
    pub fn unlock(&mut self, id: &str, password: &[u8]) -> Result<(), Fail> {
        let c = self.cols.get(id).ok_or(Fail::NoSuchObject)?;
        if !c.locked() {
            return Ok(());
        }
        let (collection, key) = open_with_password(&self.store, id, password)?;
        self.install(id, collection, key)
    }

    /// Keeps a collection opened by `open_with_password` (which the daemon runs without
    /// holding the keyring, as Argon2id takes a moment) as unlocked.
    pub fn install(&mut self, id: &str, collection: Collection, key: DataKey) -> Result<(), Fail> {
        let c = self.cols.get_mut(id).ok_or(Fail::NoSuchObject)?;
        if c.locked() {
            c.label = collection.label.clone();
            c.open = Some(Open { collection, key: Some(key) });
        }
        Ok(())
    }

    /// Locks a collection: its key and items are dropped (and wiped). The session collection
    /// can't be locked.
    pub fn lock(&mut self, id: &str) -> Result<bool, Fail> {
        if id == SESSION {
            return Ok(false);
        }
        let fresh = self.fresh(id).ok();
        let c = self.cols.get_mut(id).ok_or(Fail::NoSuchObject)?;
        let was_open = c.open.take().is_some();
        if let Some(s) = fresh {
            c.label = s.label().to_string();
            c.sealed = Some(s);
        }
        Ok(was_open)
    }

    /// The ids of the collections that are unlocked now (the session collection aside).
    pub fn unlocked(&self) -> Vec<String> {
        self.cols.iter().filter(|(id, c)| id.as_str() != SESSION && !c.locked()).map(|(id, _)| id.clone()).collect()
    }

    /// A new collection with this password, unlocked: its id. `login` for the first one made
    /// for the `default` or `login` alias when there's no login collection yet.
    pub fn create_collection(&mut self, label: &str, alias: &str, password: &[u8]) -> Result<String, Fail> {
        if password.is_empty() {
            return Err(Fail::Invalid("a collection needs a password"));
        }
        let id = if (alias == "default" || alias == LOGIN) && !self.cols.contains_key(LOGIN) { LOGIN.to_string() } else { self.new_id(label) };
        // The login collection is always called Login, whatever the app that made it asked for
        // (libsecret asks for "Default keyring").
        let label = if id == LOGIN {
            "Login"
        } else if label.is_empty() {
            "Passwords"
        } else {
            label
        };
        let collection = Collection::new(label, now());
        let guard = self.store.lock()?;
        if self.store.read(&id)?.is_some() {
            return Err(Fail::Invalid("a collection file with that name appeared"));
        }
        let (bytes, key) = seal(&collection, password)?;
        self.store.write(&guard, &id, &bytes)?;
        drop(guard);
        let sealed = Sealed::parse(&bytes)?;
        self.cols.insert(id.clone(), Coll { label: label.into(), created: collection.created, sealed: Some(sealed), open: Some(Open { collection, key: Some(key) }) });
        if !alias.is_empty() && valid_alias(alias) && alias != SESSION {
            self.aliases.insert(alias.into(), id.clone());
        }
        self.default_aliases();
        self.save_aliases()?;
        Ok(id)
    }

    fn new_id(&self, label: &str) -> String {
        let mut base: String = label.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).take(40).collect();
        base = base.trim_matches('_').to_string();
        if base.is_empty() || base == SESSION {
            base = "passwords".into();
        }
        let mut id = base.clone();
        let mut n = 2;
        while self.cols.contains_key(&id) {
            id = format!("{base}_{n}");
            n += 1;
        }
        id
    }

    /// Deletes a collection and its file. It must be unlocked: a locked one is the person's
    /// until they open it.
    pub fn delete_collection(&mut self, id: &str) -> Result<(), Fail> {
        let c = self.cols.get(id).ok_or(Fail::NoSuchObject)?;
        if c.locked() {
            return Err(Fail::IsLocked);
        }
        if id == SESSION {
            return Err(Fail::Invalid("the session collection can't be deleted"));
        }
        let guard = self.store.lock()?;
        self.store.remove(&guard, id)?;
        drop(guard);
        self.cols.remove(id);
        self.aliases.retain(|_, v| v != id);
        self.default_aliases();
        self.save_aliases()
    }

    fn open_mut(&mut self, id: &str) -> Result<&mut Open, Fail> {
        let c = self.cols.get_mut(id).ok_or(Fail::NoSuchObject)?;
        c.open.as_mut().ok_or(Fail::IsLocked)
    }

    /// Writes an unlocked collection to disk, keeping the password and settings the file on
    /// disk has now.
    fn persist(&mut self, id: &str) -> Result<(), Fail> {
        let guard = self.store.lock()?;
        let fresh = match self.store.read(id)? {
            Some(b) => Some(Sealed::parse(&b)?),
            None => None,
        };
        let open = self.open_mut(id)?;
        let Some(key) = &open.key else { return Ok(()) };
        let sealed = fresh.ok_or(Fail::Invalid("the collection's file is gone"))?;
        let bytes = match sealed.reseal(&open.collection, key) {
            Ok(b) => b,
            // Its password was changed elsewhere, which made a new data key: what this daemon
            // holds is stale, so it locks and asks for the new password next time.
            Err(rivet_lockbox_store::Error::KeyMismatch) => {
                drop(guard);
                self.lock(id)?;
                return Err(Fail::IsLocked);
            }
            Err(e) => return Err(e.into()),
        };
        self.store.write(&guard, id, &bytes)?;
        Ok(())
    }

    /// Adds an item, or with `replace` changes the one with exactly these attributes: its id,
    /// and whether it was a new one.
    pub fn create_item(&mut self, id: &str, label: &str, attributes: Vec<(String, String)>, secret: Zeroizing<Vec<u8>>, content_type: &str, replace: bool) -> Result<(u32, bool), Fail> {
        check_item(label, &attributes, &secret, content_type)?;
        let t = now();
        let open = self.open_mut(id)?;
        let mut sorted = attributes.clone();
        sorted.sort();
        let existing = replace
            .then(|| {
                open.collection.items.iter().find(|i| {
                    let mut a = i.attributes.clone();
                    a.sort();
                    a == sorted
                })
            })
            .flatten()
            .map(|i| i.id);
        let (item_id, new) = match existing {
            Some(item_id) => {
                let i = open.collection.get_mut(item_id).ok_or(Fail::NoSuchObject)?;
                i.label = label.into();
                i.attributes = attributes;
                i.secret = secret;
                i.content_type = content_type.into();
                i.modified = t;
                (item_id, false)
            }
            None => {
                let mut i = Item::default();
                i.label = label.into();
                i.attributes = attributes;
                i.secret = secret;
                i.content_type = content_type.into();
                i.created = t;
                i.modified = t;
                (open.collection.add(i), true)
            }
        };
        open.collection.modified = t;
        self.persist(id)?;
        Ok((item_id, new))
    }

    pub fn delete_item(&mut self, id: &str, item: u32) -> Result<(), Fail> {
        let open = self.open_mut(id)?;
        open.collection.remove(item).ok_or(Fail::NoSuchObject)?;
        open.collection.modified = now();
        self.persist(id)
    }

    /// Changes an item with `change` and writes it.
    pub fn change_item(&mut self, id: &str, item: u32, change: impl FnOnce(&mut Item)) -> Result<(), Fail> {
        let t = now();
        let open = self.open_mut(id)?;
        let i = open.collection.get_mut(item).ok_or(Fail::NoSuchObject)?;
        change(i);
        i.modified = t;
        check_item(&i.label, &i.attributes, &i.secret, &i.content_type)?;
        open.collection.modified = t;
        self.persist(id)
    }

    pub fn set_label(&mut self, id: &str, label: &str) -> Result<(), Fail> {
        if label.len() > rivet_lockbox_store::MAX_TEXT {
            return Err(Fail::Invalid("label too long"));
        }
        let open = self.open_mut(id)?;
        open.collection.label = label.into();
        open.collection.modified = now();
        self.persist(id)?;
        if let Some(c) = self.cols.get_mut(id) {
            c.label = label.into();
        }
        Ok(())
    }

    /// After this collection's password changed (`change_password`): its file as it is now, and
    /// the new data key kept if it's unlocked.
    pub fn rekey(&mut self, id: &str, key: DataKey) {
        let fresh = self.fresh(id).ok();
        if let Some(c) = self.cols.get_mut(id) {
            if let Some(s) = fresh {
                c.sealed = Some(s);
            }
            if let Some(open) = c.open.as_mut() {
                open.key = Some(key);
            }
        }
    }

    /// A new password for a collection, given the one it has now.
    #[cfg(test)]
    pub fn change_password(&mut self, id: &str, old: &[u8], new: &[u8]) -> Result<(), Fail> {
        let key = change_password(&self.store, id, old, new)?;
        self.rekey(id, key);
        Ok(())
    }
}

/// A new password for a collection, given the one it has now, as the file is on disk now,
/// under the folder's lock: sealed again under a new data key, which it returns for
/// `Keyring::rekey`, with no backup kept that the old password opens.
pub fn change_password(store: &Store, id: &str, old: &[u8], new: &[u8]) -> Result<DataKey, Fail> {
    if new.is_empty() {
        return Err(Fail::Invalid("a collection needs a password"));
    }
    if id == SESSION {
        return Err(Fail::Invalid("the session collection has no password"));
    }
    let guard = store.lock()?;
    let sealed = Sealed::parse(&store.read(id)?.ok_or(Fail::NoSuchObject)?)?;
    let (_, old_key) = sealed.unlock(old)?;
    let (bytes, key) = sealed.change_password(&old_key, new)?;
    store.replace(&guard, id, &bytes)?;
    Ok(key)
}

/// Opens a collection's file with its password, as it is on disk now. A file with weaker key
/// settings than today's defaults is written again with them, under the folder's lock.
pub fn open_with_password(store: &Store, id: &str, password: &[u8]) -> Result<(Collection, DataKey), Fail> {
    let sealed = Sealed::parse(&store.read(id)?.ok_or(Fail::NoSuchObject)?)?;
    let (collection, key) = sealed.unlock(password)?;
    if sealed.needs_stronger_settings()
        && let Ok(guard) = store.lock()
        && let Ok(Some(bytes)) = store.read(id)
        && let Ok(fresh) = Sealed::parse(&bytes)
        && let Ok((bytes, new_key)) = fresh.change_password(&key, password)
        && store.write(&guard, id, &bytes).is_ok()
    {
        return Ok((collection, new_key));
    }
    Ok((collection, key))
}

fn valid_alias(name: &str) -> bool {
    rivet_lockbox_store::valid_id(name)
}

fn check_item(label: &str, attributes: &[(String, String)], secret: &[u8], content_type: &str) -> Result<(), Fail> {
    use rivet_lockbox_store::{MAX_ATTRIBUTES, MAX_SECRET, MAX_TEXT};
    if label.len() > MAX_TEXT || content_type.len() > MAX_TEXT || attributes.len() > MAX_ATTRIBUTES || secret.len() > MAX_SECRET || attributes.iter().any(|(n, v)| n.len() > MAX_TEXT || v.len() > MAX_TEXT) {
        return Err(Fail::Invalid("item too large"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> Store {
        let d = std::env::temp_dir().join(format!("rivet-lockbox-keyring-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        Store::open(d).unwrap()
    }

    fn attrs(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
    }

    fn secret(s: &str) -> Zeroizing<Vec<u8>> {
        Zeroizing::new(s.as_bytes().to_vec())
    }

    #[test]
    fn a_new_keyring_has_only_the_session_collection() {
        let store = temp("new");
        let (k, problems) = Keyring::load(store.clone()).unwrap();
        assert!(problems.is_empty());
        assert_eq!(k.ids(), vec!["session".to_string()]);
        assert_eq!(k.alias("session"), Some("session"));
        assert_eq!(k.alias("default"), None);
        std::fs::remove_dir_all(store.dir()).unwrap();
    }

    #[test]
    fn the_default_collection_is_the_login_one_and_survives_a_restart() {
        let store = temp("default");
        let (mut k, _) = Keyring::load(store.clone()).unwrap();
        let id = k.create_collection("", "default", b"pw-for-tests").unwrap();
        assert_eq!(id, "login");
        assert_eq!((k.alias("default"), k.alias("login")), (Some("login"), Some("login")));
        let (item, new) = k.create_item("login", "FTP: home", attrs(&[("service", "ftp"), ("host", "home")]), secret("one"), "text/plain", true).unwrap();
        assert!(new);
        let (again, new) = k.create_item("login", "FTP: home", attrs(&[("host", "home"), ("service", "ftp")]), secret("two"), "text/plain", true).unwrap();
        assert_eq!((again, new), (item, false));
        let (third, new) = k.create_item("login", "FTP: home", attrs(&[("host", "home"), ("service", "ftp")]), secret("three"), "text/plain", false).unwrap();
        assert!(new && third != item);
        let other = k.create_collection("Work Stuff!", "", b"other-pw").unwrap();
        assert_eq!(other, "work_stuff");
        drop(k);

        let (mut k, problems) = Keyring::load(store.clone()).unwrap();
        assert!(problems.is_empty());
        assert_eq!(k.ids(), vec!["login".to_string(), "session".into(), "work_stuff".into()]);
        assert!(k.get("login").unwrap().locked());
        assert_eq!(k.get("login").unwrap().label(), "Login");
        assert_eq!(k.alias("default"), Some("login"));
        let (unlocked, locked) = k.search(&[("service", "ftp")]);
        assert!(unlocked.is_empty());
        assert_eq!(locked, vec![("login".to_string(), item), ("login".to_string(), third)]);
        assert!(matches!(k.unlock("login", b"nope"), Err(Fail::WrongPassword)));
        assert!(matches!(k.create_item("login", "x", vec![], secret("x"), "", false), Err(Fail::IsLocked)));
        k.unlock("login", b"pw-for-tests").unwrap();
        assert_eq!(&k.get("login").unwrap().item(item).unwrap().secret[..], b"two");
        let (unlocked, _) = k.search(&[("service", "ftp"), ("host", "home")]);
        assert_eq!(unlocked.len(), 2);
        assert!(k.lock("login").unwrap());
        assert!(k.get("login").unwrap().item(item).is_none());
        std::fs::remove_dir_all(store.dir()).unwrap();
    }

    #[test]
    fn changes_while_unlocked_are_written_at_once() {
        let store = temp("changes");
        let (mut k, _) = Keyring::load(store.clone()).unwrap();
        k.create_collection("Login", "login", b"pw-for-tests").unwrap();
        let (a, _) = k.create_item("login", "A", attrs(&[("k", "a")]), secret("a"), "text/plain", false).unwrap();
        let (b, _) = k.create_item("login", "B", attrs(&[("k", "b")]), secret("b"), "text/plain", false).unwrap();
        k.change_item("login", a, |i| {
            i.label = "A2".into();
            i.attributes = attrs(&[("k", "a2")]);
        })
        .unwrap();
        k.delete_item("login", b).unwrap();
        k.set_label("login", "Renamed").unwrap();
        let (mut fresh, _) = Keyring::load(store.clone()).unwrap();
        assert_eq!(fresh.get("login").unwrap().label(), "Renamed");
        assert_eq!(fresh.search(&[("k", "a2")]).1.len(), 1);
        assert!(fresh.search(&[("k", "b")]).1.is_empty());
        fresh.unlock("login", b"pw-for-tests").unwrap();
        assert_eq!(fresh.get("login").unwrap().item(a).unwrap().label, "A2");
        std::fs::remove_dir_all(store.dir()).unwrap();
    }

    #[test]
    fn a_password_changed_elsewhere_locks_an_unlocked_keyring() {
        let store = temp("rewrap");
        let (mut k, _) = Keyring::load(store.clone()).unwrap();
        k.create_collection("", "default", b"old-password").unwrap();
        k.create_item("login", "before", vec![], secret("s"), "", false).unwrap();
        // What the PAM module does when the login password changes.
        let (other, _) = Keyring::load(store.clone()).unwrap();
        let mut other = other;
        other.change_password("login", b"old-password", b"new-password").unwrap();
        // The old password opens neither the file nor its backup.
        for name in ["login.lockbox", "login.lockbox.bak"] {
            let sealed = Sealed::parse(&std::fs::read(store.dir().join(name)).unwrap()).unwrap();
            assert!(matches!(sealed.unlock(b"old-password"), Err(rivet_lockbox_store::Error::WrongPassword)), "{name}");
            assert!(sealed.unlock(b"new-password").is_ok(), "{name}");
        }
        // This daemon's key is stale now: it locks rather than write.
        assert!(matches!(k.create_item("login", "after", vec![], secret("s"), "", false), Err(Fail::IsLocked)));
        assert!(matches!(k.unlock("login", b"old-password"), Err(Fail::WrongPassword)));
        k.unlock("login", b"new-password").unwrap();
        assert_eq!(k.get("login").unwrap().item_ids().len(), 1);
        k.create_item("login", "after", vec![], secret("s"), "", false).unwrap();
        // The daemon that changed it keeps its collection open, with the new key.
        other.unlock("login", b"new-password").unwrap();
        other.change_password("login", b"new-password", b"newer-password").unwrap();
        other.create_item("login", "newest", vec![], secret("s"), "", false).unwrap();
        std::fs::remove_dir_all(store.dir()).unwrap();
    }

    #[test]
    fn deleting_takes_the_file_and_its_aliases() {
        let store = temp("delete");
        let (mut k, _) = Keyring::load(store.clone()).unwrap();
        k.create_collection("Login", "default", b"pw-for-tests").unwrap();
        let id = k.create_collection("Extra", "", b"pw-for-tests").unwrap();
        k.set_alias("default", Some(&id)).unwrap();
        k.lock(&id).unwrap();
        assert!(matches!(k.delete_collection(&id), Err(Fail::IsLocked)));
        k.unlock(&id, b"pw-for-tests").unwrap();
        k.delete_collection(&id).unwrap();
        assert_eq!(k.alias("default"), Some("login"));
        assert!(!store.dir().join("extra.lockbox").exists());
        assert!(matches!(k.set_alias("session", Some("login")), Err(Fail::Invalid(_))));
        std::fs::remove_dir_all(store.dir()).unwrap();
    }
}
