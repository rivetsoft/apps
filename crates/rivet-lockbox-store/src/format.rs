//! The collection file, version 1. docs/keyring.md has the layout as a table; in short:
//!
//! ```text
//! "RLBX" version:u16 header_len:u32
//! header: flags:u16 created:u64 kdf:(id:u8 memory:u32 passes:u32 lanes:u32 salt:16) lookup_key:32
//!         wrapped_key:(nonce:24 key:32 tag:16)  AAD: magic, version and the fields before it
//!         label:str items:u32 × (id:u32 count:u16 fingerprints:16 × count)
//! body:   nonce:24 sealed collection, tag:16   AAD: magic, version, header_len and the header
//! ```
//!
//! Integers are little-endian; a `str` is a u32 length and UTF-8. The KDF settings and the
//! lookup key are part of the key's associated data, so lowering the settings or swapping the
//! lookup key makes the password fail rather than weakening anything. The label and the
//! fingerprints, which are read while locked, are the body's associated data, so a change to
//! them is caught at the next unlock. Every length is checked against what's left and against
//! the limits in lib.rs before anything is allocated.

use crate::crypto::{self, DataKey, FINGERPRINT, KEY, Kdf, NONCE, SALT, TAG};
use crate::{MAX_ATTRIBUTES, MAX_FILE, MAX_ITEMS, MAX_SECRET, MAX_TEXT};
use zeroize::{Zeroize, Zeroizing};

const MAGIC: &[u8; 4] = b"RLBX";
const VERSION: u16 = 1;
const KDF_ARGON2ID: u8 = 1;
const PREAMBLE: usize = 4 + 2 + 4;
const FIXED: usize = 2 + 8 + 1 + 4 + 4 + 4 + SALT + KEY;
const WRAPPED: usize = NONCE + KEY + TAG;

/// Why a collection file couldn't be read or opened.
#[derive(Debug)]
pub enum Error {
    /// Not a collection file, or cut short or malformed; says where.
    Format(&'static str),
    /// Written by a newer version.
    Version(u16),
    /// Its Argon2id settings are outside the minimum and maximum.
    WeakSettings,
    /// The password doesn't open it (or the header around the key was changed).
    WrongPassword,
    /// The password opens it but the rest was changed or damaged.
    Damaged,
    /// The data key held doesn't open this file: it was replaced since it was unlocked.
    KeyMismatch,
    Io(std::io::Error),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Format(what) => write!(f, "not a readable collection file ({what})"),
            Error::Version(v) => write!(f, "collection file version {v} is newer than this program"),
            Error::WeakSettings => f.write_str("collection file's key settings are outside the allowed range"),
            Error::WrongPassword => f.write_str("wrong password"),
            Error::Damaged => f.write_str("collection file was changed or damaged"),
            Error::KeyMismatch => f.write_str("collection file was replaced since it was unlocked"),
            Error::Io(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}

/// One saved secret with what describes it. Its label and attributes are wiped when it's
/// dropped, as is the secret.
#[derive(Clone, Default)]
pub struct Item {
    pub id: u32,
    pub label: String,
    pub content_type: String,
    pub created: u64,
    pub modified: u64,
    pub attributes: Vec<(String, String)>,
    pub secret: Zeroizing<Vec<u8>>,
}

impl Item {
    /// Whether every asked-for attribute is among this item's.
    pub fn matches(&self, wanted: &[(&str, &str)]) -> bool {
        wanted.iter().all(|(n, v)| self.attributes.iter().any(|(an, av)| an == n && av == v))
    }
}

impl std::fmt::Debug for Item {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Item").field("id", &self.id).finish_non_exhaustive()
    }
}

impl Drop for Item {
    fn drop(&mut self) {
        self.label.zeroize();
        for (n, v) in &mut self.attributes {
            n.zeroize();
            v.zeroize();
        }
    }
}

/// An unlocked collection.
#[derive(Debug, Default)]
pub struct Collection {
    pub label: String,
    pub created: u64,
    pub modified: u64,
    pub items: Vec<Item>,
    next_id: u32,
}

impl Collection {
    pub fn new(label: &str, now: u64) -> Self {
        Self { label: label.to_string(), created: now, modified: now, items: Vec::new(), next_id: 1 }
    }

    /// Adds an item, giving it the next id, which is never used again in this collection.
    pub fn add(&mut self, mut item: Item) -> u32 {
        item.id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        let id = item.id;
        self.items.push(item);
        id
    }

    pub fn get(&self, id: u32) -> Option<&Item> {
        self.items.iter().find(|i| i.id == id)
    }

    pub fn get_mut(&mut self, id: u32) -> Option<&mut Item> {
        self.items.iter_mut().find(|i| i.id == id)
    }

    pub fn remove(&mut self, id: u32) -> Option<Item> {
        let at = self.items.iter().position(|i| i.id == id)?;
        Some(self.items.remove(at))
    }

    /// The ids of the items with every asked-for attribute.
    pub fn search(&self, wanted: &[(&str, &str)]) -> Vec<u32> {
        self.items.iter().filter(|i| i.matches(wanted)).map(|i| i.id).collect()
    }
}

/// A collection file as read from disk: what can be known without the password.
pub struct Sealed {
    flags: u16,
    created: u64,
    kdf: Kdf,
    lookup_key: [u8; KEY],
    wrapped: [u8; WRAPPED],
    label: String,
    index: Vec<(u32, Vec<[u8; FINGERPRINT]>)>,
    /// Magic, version, header_len and the header: the body's associated data.
    head: Vec<u8>,
    body: Vec<u8>,
}

impl std::fmt::Debug for Sealed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Sealed").field("label", &self.label).field("items", &self.index.len()).finish_non_exhaustive()
    }
}

impl Sealed {
    /// Reads a collection file. Refuses anything malformed, from a newer version, or with key
    /// settings outside the allowed range, without needing the password.
    pub fn parse(bytes: &[u8]) -> Result<Self, Error> {
        if bytes.len() > MAX_FILE {
            return Err(Error::Format("too large"));
        }
        let mut r = Reader::new(bytes);
        if r.take(4, "magic")? != MAGIC {
            return Err(Error::Format("magic"));
        }
        let version = r.u16("version")?;
        if version != VERSION {
            return Err(Error::Version(version));
        }
        let header_len = r.u32("header length")? as usize;
        let header = r.take(header_len, "header")?;
        let head = bytes[..PREAMBLE + header_len].to_vec();
        let body = r.rest().to_vec();
        if body.len() < NONCE + TAG {
            return Err(Error::Format("body"));
        }

        let mut h = Reader::new(header);
        let flags = h.u16("flags")?;
        if flags != 0 {
            return Err(Error::Format("flags"));
        }
        let created = h.u64("created")?;
        if h.u8("kdf")? != KDF_ARGON2ID {
            return Err(Error::Format("kdf"));
        }
        let memory_kib = h.u32("kdf memory")?;
        let passes = h.u32("kdf passes")?;
        let lanes = h.u32("kdf lanes")?;
        let salt = h.array::<SALT>("salt")?;
        let kdf = Kdf { memory_kib, passes, lanes, salt };
        if !kdf.allowed() {
            return Err(Error::WeakSettings);
        }
        let lookup_key = h.array::<KEY>("lookup key")?;
        let wrapped = h.array::<WRAPPED>("wrapped key")?;
        let label = h.str("label")?;
        let count = h.u32("item count")? as usize;
        if count > MAX_ITEMS || count > h.left() / 6 {
            return Err(Error::Format("item count"));
        }
        let mut index = Vec::with_capacity(count);
        for _ in 0..count {
            let id = h.u32("item id")?;
            let n = h.u16("fingerprint count")? as usize;
            if n > MAX_ATTRIBUTES {
                return Err(Error::Format("fingerprint count"));
            }
            let mut prints = Vec::with_capacity(n.min(h.left() / FINGERPRINT));
            for _ in 0..n {
                prints.push(h.array::<FINGERPRINT>("fingerprint")?);
            }
            index.push((id, prints));
        }
        if h.left() != 0 {
            return Err(Error::Format("header has bytes left over"));
        }
        let mut ids: Vec<u32> = index.iter().map(|(id, _)| *id).collect();
        ids.sort_unstable();
        if ids.windows(2).any(|w| w[0] == w[1]) || ids.first() == Some(&0) {
            return Err(Error::Format("item ids"));
        }
        Ok(Self { flags, created, kdf, lookup_key, wrapped, label, index, head, body })
    }

    pub fn label(&self) -> &str {
        &self.label
    }

    pub fn created(&self) -> u64 {
        self.created
    }

    pub fn kdf(&self) -> &Kdf {
        &self.kdf
    }

    /// Whether the key settings are weaker than today's defaults, so the next unlock should
    /// write the file again with them (`change_password` with the same password).
    pub fn needs_stronger_settings(&self) -> bool {
        self.kdf.weaker_than_default()
    }

    pub fn item_ids(&self) -> impl Iterator<Item = u32> + '_ {
        self.index.iter().map(|(id, _)| *id)
    }

    /// The ids of the items that have every asked-for attribute, found by fingerprint while
    /// locked. An empty question matches every item.
    pub fn search(&self, wanted: &[(&str, &str)]) -> Vec<u32> {
        let asked: Vec<[u8; FINGERPRINT]> = wanted.iter().map(|(n, v)| crypto::fingerprint(&self.lookup_key, n, v)).collect();
        self.index.iter().filter(|(_, prints)| asked.iter().all(|a| prints.contains(a))).map(|(id, _)| *id).collect()
    }

    /// Opens the file with its password: the collection, and its data key to keep while
    /// unlocked.
    pub fn unlock(&self, password: &[u8]) -> Result<(Collection, DataKey), Error> {
        let wrapping = self.kdf.derive(password)?;
        let aad = self.wrap_aad();
        let key = crypto::open(wrapping.bytes(), &self.wrapped, &aad).ok_or(Error::WrongPassword)?;
        if key.len() != KEY {
            return Err(Error::WrongPassword);
        }
        let mut data = crate::memory::Locked::<KEY>::zeroed();
        data.bytes_mut().copy_from_slice(&key);
        let data = DataKey(data);
        let collection = self.open(&data).map_err(|e| if matches!(e, Error::KeyMismatch) { Error::Damaged } else { e })?;
        Ok((collection, data))
    }

    /// Opens the file with a data key already held. `KeyMismatch` when the key isn't this
    /// file's, `Damaged` when the file doesn't agree with itself.
    pub fn open(&self, key: &DataKey) -> Result<Collection, Error> {
        let plain = crypto::open(key.0.bytes(), &self.body, &self.head).ok_or(Error::KeyMismatch)?;
        let collection = decode_body(&plain, &self.label, self.created)?;
        let agrees = collection.items.len() == self.index.len() && collection.items.iter().zip(&self.index).all(|(item, (id, prints))| item.id == *id && item.attributes.len() == prints.len() && item.attributes.iter().zip(prints).all(|((n, v), p)| crypto::fingerprint(&self.lookup_key, n, v) == *p));
        if !agrees {
            return Err(Error::Damaged);
        }
        Ok(collection)
    }

    /// The file written again with this collection, keeping its password, settings and lookup
    /// key as they are on disk now. Checks first that `key` opens this file, so a key held
    /// from before the file was replaced never writes over it.
    pub fn reseal(&self, collection: &Collection, key: &DataKey) -> Result<Vec<u8>, Error> {
        crypto::open(key.0.bytes(), &self.body, &self.head).ok_or(Error::KeyMismatch)?;
        Ok(write(self.flags, self.created, &self.kdf, &self.lookup_key, &self.wrapped, collection, key))
    }

    /// The file with a new password (fresh salt, today's default settings), given its data key:
    /// the file's bytes and its new data key. The collection is sealed again under a fresh data
    /// key, so the old password with any copy of the old file never opens the new one.
    pub fn change_password(&self, key: &DataKey, new_password: &[u8]) -> Result<(Vec<u8>, DataKey), Error> {
        let collection = self.open(key)?;
        let kdf = Kdf::new();
        let fresh = DataKey::random();
        let wrapped = wrap(&kdf, &self.lookup_key, self.flags, self.created, &fresh, new_password)?;
        Ok((write(self.flags, self.created, &kdf, &self.lookup_key, &wrapped, &collection, &fresh), fresh))
    }

    /// The file with a new password, given the old one: what a login password change does. Its
    /// data key is new too (`change_password`).
    pub fn rewrap(&self, old_password: &[u8], new_password: &[u8]) -> Result<Vec<u8>, Error> {
        let (_, key) = self.unlock(old_password)?;
        Ok(self.change_password(&key, new_password)?.0)
    }

    fn wrap_aad(&self) -> Vec<u8> {
        wrap_aad(self.flags, self.created, &self.kdf, &self.lookup_key)
    }
}

/// A new collection file for `collection`, with a new data key wrapped by `password`: the
/// file's bytes and the key to keep while it's unlocked.
pub fn seal(collection: &Collection, password: &[u8]) -> Result<(Vec<u8>, DataKey), Error> {
    let kdf = Kdf::new();
    let lookup_key: [u8; KEY] = crypto::random();
    let key = DataKey::random();
    let wrapped = wrap(&kdf, &lookup_key, 0, collection.created, &key, password)?;
    Ok((write(0, collection.created, &kdf, &lookup_key, &wrapped, collection, &key), key))
}

fn fixed(flags: u16, created: u64, kdf: &Kdf, lookup_key: &[u8; KEY]) -> Vec<u8> {
    let mut w = Vec::with_capacity(FIXED);
    w.extend_from_slice(&flags.to_le_bytes());
    w.extend_from_slice(&created.to_le_bytes());
    w.push(KDF_ARGON2ID);
    w.extend_from_slice(&kdf.memory_kib.to_le_bytes());
    w.extend_from_slice(&kdf.passes.to_le_bytes());
    w.extend_from_slice(&kdf.lanes.to_le_bytes());
    w.extend_from_slice(&kdf.salt);
    w.extend_from_slice(lookup_key);
    w
}

fn wrap_aad(flags: u16, created: u64, kdf: &Kdf, lookup_key: &[u8; KEY]) -> Vec<u8> {
    let mut aad = Vec::with_capacity(6 + FIXED);
    aad.extend_from_slice(MAGIC);
    aad.extend_from_slice(&VERSION.to_le_bytes());
    aad.extend_from_slice(&fixed(flags, created, kdf, lookup_key));
    aad
}

fn wrap(kdf: &Kdf, lookup_key: &[u8; KEY], flags: u16, created: u64, key: &DataKey, password: &[u8]) -> Result<[u8; WRAPPED], Error> {
    let wrapping = kdf.derive(password)?;
    let sealed = crypto::seal(wrapping.bytes(), key.0.bytes(), &wrap_aad(flags, created, kdf, lookup_key));
    let mut out = [0u8; WRAPPED];
    out.copy_from_slice(&sealed);
    Ok(out)
}

fn write(flags: u16, created: u64, kdf: &Kdf, lookup_key: &[u8; KEY], wrapped: &[u8; WRAPPED], collection: &Collection, key: &DataKey) -> Vec<u8> {
    let mut header = fixed(flags, created, kdf, lookup_key);
    header.extend_from_slice(wrapped);
    put_str(&mut header, &collection.label);
    header.extend_from_slice(&(collection.items.len() as u32).to_le_bytes());
    for item in &collection.items {
        header.extend_from_slice(&item.id.to_le_bytes());
        header.extend_from_slice(&(item.attributes.len() as u16).to_le_bytes());
        for (n, v) in &item.attributes {
            header.extend_from_slice(&crypto::fingerprint(lookup_key, n, v));
        }
    }
    let mut out = Vec::with_capacity(PREAMBLE + header.len() + NONCE + TAG + 64);
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&VERSION.to_le_bytes());
    out.extend_from_slice(&(header.len() as u32).to_le_bytes());
    out.extend_from_slice(&header);
    let plain = encode_body(collection);
    let body = crypto::seal(key.0.bytes(), &plain, &out);
    out.extend_from_slice(&body);
    out
}

fn put_str(w: &mut Vec<u8>, s: &str) {
    w.extend_from_slice(&(s.len() as u32).to_le_bytes());
    w.extend_from_slice(s.as_bytes());
}

/// The body in the clear, in a buffer sized up front so it's never reallocated (which would
/// leave an unwiped copy behind) and wiped when dropped.
fn encode_body(c: &Collection) -> Zeroizing<Vec<u8>> {
    let size = 8 + 4 + 4 + c.items.iter().map(|i| 4 + 4 + i.label.len() + 4 + i.content_type.len() + 16 + 2 + i.attributes.iter().map(|(n, v)| 8 + n.len() + v.len()).sum::<usize>() + 4 + i.secret.len()).sum::<usize>();
    let mut w = Zeroizing::new(Vec::with_capacity(size));
    w.extend_from_slice(&c.modified.to_le_bytes());
    w.extend_from_slice(&c.next_id.to_le_bytes());
    w.extend_from_slice(&(c.items.len() as u32).to_le_bytes());
    for i in &c.items {
        w.extend_from_slice(&i.id.to_le_bytes());
        put_str(&mut w, &i.label);
        put_str(&mut w, &i.content_type);
        w.extend_from_slice(&i.created.to_le_bytes());
        w.extend_from_slice(&i.modified.to_le_bytes());
        w.extend_from_slice(&(i.attributes.len() as u16).to_le_bytes());
        for (n, v) in &i.attributes {
            put_str(&mut w, n);
            put_str(&mut w, v);
        }
        w.extend_from_slice(&(i.secret.len() as u32).to_le_bytes());
        w.extend_from_slice(&i.secret);
    }
    debug_assert_eq!(w.len(), size);
    w
}

fn decode_body(plain: &[u8], label: &str, created: u64) -> Result<Collection, Error> {
    let damaged = |_| Error::Damaged;
    let mut r = Reader::new(plain);
    let modified = r.u64("").map_err(damaged)?;
    let next_id = r.u32("").map_err(damaged)?;
    let count = r.u32("").map_err(damaged)? as usize;
    if count > MAX_ITEMS || count > r.left() / 30 {
        return Err(Error::Damaged);
    }
    let mut items = Vec::with_capacity(count);
    for _ in 0..count {
        let mut item = Item::default();
        item.id = r.u32("").map_err(damaged)?;
        item.label = r.str("").map_err(damaged)?;
        item.content_type = r.str("").map_err(damaged)?;
        item.created = r.u64("").map_err(damaged)?;
        item.modified = r.u64("").map_err(damaged)?;
        let n = r.u16("").map_err(damaged)? as usize;
        if n > MAX_ATTRIBUTES {
            return Err(Error::Damaged);
        }
        for _ in 0..n {
            let name = r.str("").map_err(damaged)?;
            let value = r.str("").map_err(damaged)?;
            item.attributes.push((name, value));
        }
        let len = r.u32("").map_err(damaged)? as usize;
        if len > MAX_SECRET {
            return Err(Error::Damaged);
        }
        let secret = r.take(len, "").map_err(damaged)?;
        let mut kept = Zeroizing::new(Vec::with_capacity(len));
        kept.extend_from_slice(secret);
        item.secret = kept;
        if item.id == 0 || item.id >= next_id {
            return Err(Error::Damaged);
        }
        items.push(item);
    }
    if r.left() != 0 {
        return Err(Error::Damaged);
    }
    Ok(Collection { label: label.to_string(), created, modified, items, next_id })
}

/// Reads fields off a byte slice, every one checked against what's left.
struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, at: 0 }
    }

    fn left(&self) -> usize {
        self.bytes.len() - self.at
    }

    fn take(&mut self, n: usize, what: &'static str) -> Result<&'a [u8], Error> {
        if n > self.left() {
            return Err(Error::Format(what));
        }
        let s = &self.bytes[self.at..self.at + n];
        self.at += n;
        Ok(s)
    }

    fn rest(&mut self) -> &'a [u8] {
        let s = &self.bytes[self.at..];
        self.at = self.bytes.len();
        s
    }

    fn array<const N: usize>(&mut self, what: &'static str) -> Result<[u8; N], Error> {
        let mut a = [0u8; N];
        a.copy_from_slice(self.take(N, what)?);
        Ok(a)
    }

    fn u8(&mut self, what: &'static str) -> Result<u8, Error> {
        Ok(self.array::<1>(what)?[0])
    }

    fn u16(&mut self, what: &'static str) -> Result<u16, Error> {
        Ok(u16::from_le_bytes(self.array(what)?))
    }

    fn u32(&mut self, what: &'static str) -> Result<u32, Error> {
        Ok(u32::from_le_bytes(self.array(what)?))
    }

    fn u64(&mut self, what: &'static str) -> Result<u64, Error> {
        Ok(u64::from_le_bytes(self.array(what)?))
    }

    fn str(&mut self, what: &'static str) -> Result<String, Error> {
        let n = self.u32(what)? as usize;
        if n > MAX_TEXT {
            return Err(Error::Format(what));
        }
        let s = std::str::from_utf8(self.take(n, what)?).map_err(|_| Error::Format(what))?;
        Ok(s.to_string())
    }
}

#[cfg(test)]
mod tests;
