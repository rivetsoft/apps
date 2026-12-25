//! Downloads held to a signature. Each archive in a release has its checksum beside it
//! (`NAME.tar.gz.sha256`), which says the download arrived whole. Whoever can change a release
//! can change both, so the release workflow also signs each checksum file, in a job apart from the
//! build, with a key only that job holds: `NAME.tar.gz.sha256.sig`, an Ed25519 signature of the
//! checksum file's bytes in base64, the same form as the catalog's. A release made or changed any
//! other way has no such signature.
//!
//! Releases from before signing have none either, so the signed catalog says from which version
//! each app's downloads are signed (`signed_from`): from there on, and for every edge build, an
//! archive without a good signature is refused. A signature that is there and doesn't check out is
//! refused whatever the version. docs/signed-downloads.md has the whole of it.

use rivet_i18n::t;

use crate::catalog::Entry;
use crate::releases::Version;

/// The Ed25519 public keys (32 bytes, base64) a download's checksum has to be signed with: the
/// ones whose private key is the repository's RIVET_RELEASE_SIGNING_KEY. With none, this program
/// can check no signature, and downloads are held to their checksum alone, as they were before.
/// docs/signed-downloads.md says how a key is made and changed.
pub const KEYS: &[&str] = &[];

/// The keys this program checks with: the ones it carries, and `RIVET_RELEASE_KEY` beside them
/// (for a test release).
pub fn keys() -> Vec<[u8; 32]> {
    KEYS.iter().map(|k| k.to_string()).chain(std::env::var("RIVET_RELEASE_KEY").ok()).filter_map(|k| crate::feed::key(&k)).collect()
}

/// A checksum file's signature is named after it.
pub fn name(sum: &str) -> String {
    format!("{sum}.sig")
}

/// Whether this version of the app has to be signed: from the version its catalog entry says,
/// and every edge build once it says one.
pub fn required(e: &Entry, version: &Version) -> bool {
    e.signed_from.as_ref().is_some_and(|from| version.edge().is_some() || version >= from)
}

/// Holds a download to its signature. `sum` is the checksum file's text, which the archive has
/// already been checked against, and `sig` its signature's, when the release has one. Ok(true)
/// when it's signed by one of `keys`, Ok(false) when it needn't be, and why it's refused
/// otherwise. The checksum file names its archive (`HASH  NAME.tar.gz`), and that name has to be
/// `archive`: a signature is no good moved to another download.
pub fn check(e: &Entry, version: &Version, archive: &str, sum: &str, sig: Option<&str>, keys: &[[u8; 32]]) -> Result<bool, String> {
    if keys.is_empty() {
        return Ok(false);
    }
    let Some(sig) = sig else {
        return if required(e, version) { Err(t!("error-signature-missing", app = e.title.as_str(), version = version.to_string())) } else { Ok(false) };
    };
    let named = sum.split_whitespace().nth(1).map(|n| n.trim_start_matches('*'));
    if named != Some(archive) || !crate::feed::signed_by(sum.as_bytes(), sig, keys) {
        return Err(t!("error-signature-bad").into());
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::Engine;
    use ring::signature::{Ed25519KeyPair, KeyPair};

    fn pair(seed: u8) -> (Ed25519KeyPair, [u8; 32]) {
        let k = Ed25519KeyPair::from_seed_unchecked(&[seed; 32]).unwrap();
        let public: [u8; 32] = k.public_key().as_ref().try_into().unwrap();
        (k, public)
    }

    fn sign(k: &Ed25519KeyPair, text: &str) -> String {
        base64::engine::general_purpose::STANDARD.encode(k.sign(text.as_bytes()).as_ref())
    }

    fn notes(signed_from: Option<&str>) -> Entry {
        let mut e = crate::catalog::known().into_iter().find(|e| e.id == "notes").unwrap();
        e.signed_from = signed_from.and_then(Version::parse);
        e
    }

    fn v(s: &str) -> Version {
        Version::parse(s).unwrap()
    }

    const ARCHIVE: &str = "rivet-notes-0.5.0-x86_64-linux.tar.gz";

    fn sum() -> String {
        format!("{}  {ARCHIVE}\n", "ab".repeat(32))
    }

    #[test]
    fn signed_from_a_version_on_and_every_edge_build() {
        let e = notes(Some("0.5.0"));
        assert!(required(&e, &v("0.5.0")) && required(&e, &v("0.5.1")) && required(&e, &v("1.0")));
        assert!(!required(&e, &v("0.4.9")) && !required(&e, &v("0.5.0-beta.1")), "a release from before signing");
        assert!(required(&e, &v("0.4.1-edge.20261127.gabc1234")), "an edge build is always signed");
        let before = notes(None);
        assert!(!required(&before, &v("9.0")) && !required(&before, &v("0.4.1-edge.20261127.gabc1234")));
    }

    #[test]
    fn a_download_is_held_to_its_signature() {
        let (k, public) = pair(7);
        let (other, _) = pair(9);
        let keys = [public];
        let e = notes(Some("0.5.0"));
        let good = sign(&k, &sum());
        // Signed by the key this program carries.
        assert_eq!(check(&e, &v("0.5.0"), ARCHIVE, &sum(), Some(&good), &keys), Ok(true));
        assert_eq!(check(&e, &v("0.5.0"), ARCHIVE, &sum(), Some(&format!("{good}\n")), &keys), Ok(true));
        // No signature where there has to be one.
        let missing = check(&e, &v("0.5.0"), ARCHIVE, &sum(), None, &keys).unwrap_err();
        assert!(missing.contains("isn't signed") && missing.contains("Rivet Notes 0.5.0"), "{missing}");
        assert!(check(&e, &v("0.4.1-edge.20261127.gabc1234"), ARCHIVE, &sum(), None, &keys).is_err());
        // A release from before signing installs on its checksum, as it always has.
        assert_eq!(check(&e, &v("0.4.2"), ARCHIVE, &sum(), None, &keys), Ok(false));
        assert_eq!(check(&notes(None), &v("0.5.0"), ARCHIVE, &sum(), None, &keys), Ok(false));
        // A signature that's there and wrong is refused whatever the version: another key's,
        // another checksum's, nonsense.
        for (version, entry) in [("0.5.0", &e), ("0.4.2", &e), ("0.5.0", &notes(None))] {
            let bad = check(entry, &v(version), ARCHIVE, &sum(), Some(&sign(&other, &sum())), &keys).unwrap_err();
            assert!(bad.contains("signature didn't check out"), "{bad}");
            assert!(check(entry, &v(version), ARCHIVE, &sum(), Some(&sign(&k, "something else")), &keys).is_err());
            assert!(check(entry, &v(version), ARCHIVE, &sum(), Some("not base64"), &keys).is_err());
        }
        // A good signature moved to another download: the checksum file names the archive it's for.
        let old = format!("{}  rivet-notes-0.4.0-x86_64-linux.tar.gz\n", "cd".repeat(32));
        assert!(check(&e, &v("0.5.0"), ARCHIVE, &old, Some(&sign(&k, &old)), &keys).is_err());
        let bare = format!("{}\n", "ab".repeat(32));
        assert!(check(&e, &v("0.5.0"), ARCHIVE, &bare, Some(&sign(&k, &bare)), &keys).is_err(), "a checksum that names no archive");
        let binary = format!("{} *{ARCHIVE}\n", "ab".repeat(32));
        assert_eq!(check(&e, &v("0.5.0"), ARCHIVE, &binary, Some(&sign(&k, &binary)), &keys), Ok(true), "sha256sum -b's form");
    }

    #[test]
    fn a_program_with_no_key_checks_as_before() {
        let (k, _) = pair(7);
        let e = notes(Some("0.5.0"));
        assert_eq!(check(&e, &v("0.5.0"), ARCHIVE, &sum(), None, &[]), Ok(false));
        assert_eq!(check(&e, &v("0.5.0"), ARCHIVE, &sum(), Some(&sign(&k, &sum())), &[]), Ok(false));
        assert_eq!(name("x.tar.gz.sha256"), "x.tar.gz.sha256.sig");
        assert!(KEYS.iter().all(|k| crate::feed::key(k).is_some()), "every key this program carries reads");
    }
}
