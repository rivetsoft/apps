//! The keys: the password through Argon2id to a wrapping key, which seals the random data key
//! with XChaCha20-Poly1305; the data key seals the collection; and the attribute fingerprints,
//! HMAC-SHA-256 under the file's lookup key. Nothing here is home-made: RustCrypto's crates do
//! the work, and this module only decides which keys go where.

use crate::memory::Locked;
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use hmac::{Hmac, Mac};
use sha2::Sha256;
use zeroize::Zeroizing;

pub(crate) const KEY: usize = 32;
pub(crate) const NONCE: usize = 24;
pub(crate) const TAG: usize = 16;
pub(crate) const SALT: usize = 16;
pub(crate) const FINGERPRINT: usize = 16;

/// A password as bytes (not necessarily UTF-8), zeroed when dropped.
pub type Password = Zeroizing<Vec<u8>>;

/// Argon2id's settings for one file, kept in its header. Memory in KiB.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kdf {
    pub memory_kib: u32,
    pub passes: u32,
    pub lanes: u32,
    pub salt: [u8; SALT],
}

impl Kdf {
    /// What new files and re-wrapped ones get: 64 MiB, 3 passes, 1 lane.
    pub const DEFAULT: (u32, u32, u32) = (64 * 1024, 3, 1);
    /// Anything weaker is refused when a file is read, so a file whose settings were lowered
    /// can't be opened with less work than the minimum: 19 MiB and 2 passes.
    pub const MIN: (u32, u32, u32) = (19 * 1024, 2, 1);
    /// Anything costlier is refused too, so a changed file can't make an unlock take hours.
    pub const MAX: (u32, u32, u32) = (4 * 1024 * 1024, 64, 16);

    /// The default settings with a fresh salt.
    pub fn new() -> Self {
        let (memory_kib, passes, lanes) = Self::DEFAULT;
        Self { memory_kib, passes, lanes, salt: random() }
    }

    /// Whether these settings are within the minimum and maximum.
    pub fn allowed(&self) -> bool {
        let (m0, t0, p0) = Self::MIN;
        let (m1, t1, p1) = Self::MAX;
        (m0..=m1).contains(&self.memory_kib) && (t0..=t1).contains(&self.passes) && (p0..=p1).contains(&self.lanes) && self.memory_kib >= 8 * self.lanes
    }

    /// Whether these settings are weaker than today's defaults, so the file should be
    /// re-wrapped with them on its next unlock.
    pub fn weaker_than_default(&self) -> bool {
        let (m, t, _) = Self::DEFAULT;
        self.memory_kib < m || self.passes < t
    }

    pub(crate) fn derive(&self, password: &[u8]) -> Result<Locked<KEY>, crate::Error> {
        if !self.allowed() {
            return Err(crate::Error::WeakSettings);
        }
        let params = argon2::Params::new(self.memory_kib, self.passes, self.lanes, Some(KEY)).map_err(|_| crate::Error::WeakSettings)?;
        let argon = argon2::Argon2::new(argon2::Algorithm::Argon2id, argon2::Version::V0x13, params);
        let mut key = Locked::<KEY>::zeroed();
        argon.hash_password_into(password, &self.salt, key.bytes_mut()).map_err(|_| crate::Error::WeakSettings)?;
        Ok(key)
    }
}

impl Default for Kdf {
    fn default() -> Self {
        Self::new()
    }
}

/// A collection's data key: random, kept wrapped by the password in the file, and here locked
/// into memory and zeroed when dropped (which is what locking a collection does).
pub struct DataKey(pub(crate) Locked<KEY>);

impl DataKey {
    pub(crate) fn random() -> Self {
        let mut key = Locked::<KEY>::zeroed();
        fill(key.bytes_mut());
        Self(key)
    }
}

impl std::fmt::Debug for DataKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("DataKey(..)")
    }
}

pub(crate) fn fill(buf: &mut [u8]) {
    // The OS's generator failing leaves nothing safe to do; no key is made from anything else.
    getrandom::fill(buf).expect("the system's random number generator failed");
}

pub(crate) fn random<const N: usize>() -> [u8; N] {
    let mut b = [0u8; N];
    fill(&mut b);
    b
}

/// Encrypts with a fresh random nonce; returns the nonce followed by the ciphertext and tag.
pub(crate) fn seal(key: &[u8; KEY], plain: &[u8], aad: &[u8]) -> Vec<u8> {
    let cipher = XChaCha20Poly1305::new(key.into());
    let nonce: [u8; NONCE] = random();
    let sealed = cipher.encrypt(&XNonce::from(nonce), Payload { msg: plain, aad }).expect("encrypting in memory can't fail");
    let mut out = Vec::with_capacity(NONCE + sealed.len());
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&sealed);
    out
}

/// Decrypts what `seal` made; `None` when it was changed or the key is wrong.
pub(crate) fn open(key: &[u8; KEY], sealed: &[u8], aad: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
    if sealed.len() < NONCE + TAG {
        return None;
    }
    let (nonce, rest) = sealed.split_at(NONCE);
    let nonce: [u8; NONCE] = nonce.try_into().ok()?;
    let cipher = XChaCha20Poly1305::new(key.into());
    cipher.decrypt(&XNonce::from(nonce), Payload { msg: rest, aad }).ok().map(Zeroizing::new)
}

/// One attribute pair's fingerprint: HMAC-SHA-256 under the file's lookup key, of the name and
/// value each with its length first (so `a=bc` and `ab=c` differ), cut to 16 bytes.
pub fn fingerprint(lookup_key: &[u8; KEY], name: &str, value: &str) -> [u8; FINGERPRINT] {
    let mut mac = <Hmac<Sha256> as hmac::KeyInit>::new_from_slice(lookup_key).expect("HMAC takes a key of any length");
    for part in [name, value] {
        mac.update(&(part.len() as u64).to_le_bytes());
        mac.update(part.as_bytes());
    }
    let full = mac.finalize().into_bytes();
    let mut out = [0u8; FINGERPRINT];
    out.copy_from_slice(&full[..FINGERPRINT]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quick() -> Kdf {
        let (memory_kib, passes, lanes) = Kdf::MIN;
        Kdf { memory_kib, passes, lanes, salt: [7; SALT] }
    }

    #[test]
    fn the_same_password_and_salt_give_the_same_key() {
        let a = quick().derive(b"correct horse").unwrap();
        let b = quick().derive(b"correct horse").unwrap();
        let c = quick().derive(b"correct horsf").unwrap();
        assert_eq!(a.bytes(), b.bytes());
        assert_ne!(a.bytes(), c.bytes());
        let mut salted = quick();
        salted.salt[0] ^= 1;
        assert_ne!(salted.derive(b"correct horse").unwrap().bytes(), a.bytes());
    }

    #[test]
    fn settings_below_the_minimum_or_above_the_maximum_are_refused() {
        let mut k = quick();
        k.memory_kib -= 1;
        assert!(matches!(k.derive(b"x"), Err(crate::Error::WeakSettings)));
        let mut k = quick();
        k.passes = 1;
        assert!(!k.allowed());
        let mut k = quick();
        k.memory_kib = u32::MAX;
        assert!(!k.allowed());
        assert!(Kdf::new().allowed());
        assert!(quick().weaker_than_default());
        assert!(!Kdf::new().weaker_than_default());
    }

    #[test]
    fn sealed_data_opens_only_with_its_key_and_associated_data() {
        let key = [1u8; KEY];
        let sealed = seal(&key, b"sample", b"aad");
        assert_eq!(&open(&key, &sealed, b"aad").unwrap()[..], b"sample");
        assert!(open(&key, &sealed, b"aaD").is_none());
        assert!(open(&[2u8; KEY], &sealed, b"aad").is_none());
        let mut flipped = sealed.clone();
        *flipped.last_mut().unwrap() ^= 1;
        assert!(open(&key, &flipped, b"aad").is_none());
        assert!(open(&key, &sealed[..NONCE + TAG - 1], b"aad").is_none());
        assert_ne!(seal(&key, b"sample", b"aad")[..NONCE], sealed[..NONCE]);
    }

    #[test]
    fn fingerprints_tell_names_from_values() {
        let key = [3u8; KEY];
        assert_eq!(fingerprint(&key, "service", "ftp"), fingerprint(&key, "service", "ftp"));
        assert_ne!(fingerprint(&key, "a", "bc"), fingerprint(&key, "ab", "c"));
        assert_ne!(fingerprint(&key, "service", "ftp"), fingerprint(&[4u8; KEY], "service", "ftp"));
    }
}
