use super::*;
use crate::Kdf;

fn item(label: &str, attrs: &[(&str, &str)], secret: &[u8]) -> Item {
    let mut i = Item::default();
    i.label = label.into();
    i.content_type = "text/plain".into();
    i.created = 1_700_000_000;
    i.modified = 1_700_000_001;
    i.attributes = attrs.iter().map(|(n, v)| (n.to_string(), v.to_string())).collect();
    i.secret = Zeroizing::new(secret.to_vec());
    i
}

fn sample() -> Collection {
    let mut c = Collection::new("Login", 1_700_000_000);
    c.add(item("FTP: home", &[("service", "rivet-ftp"), ("connection", "home")], b"sample-password"));
    c.add(item("Binary", &[("xdg:schema", "org.example.Binary")], &[0, 255, 10, 13]));
    c.add(item("No attributes", &[], b""));
    c
}

fn same(a: &Collection, b: &Collection) {
    assert_eq!(a.label, b.label);
    assert_eq!(a.items.len(), b.items.len());
    for (x, y) in a.items.iter().zip(&b.items) {
        assert_eq!((x.id, &x.label, &x.content_type, x.created, x.modified, &x.attributes, &x.secret[..]), (y.id, &y.label, &y.content_type, y.created, y.modified, &y.attributes, &y.secret[..]));
    }
}

#[test]
fn a_collection_comes_back_as_it_was_sealed() {
    let c = sample();
    let (bytes, _) = seal(&c, b"correct horse").unwrap();
    let sealed = Sealed::parse(&bytes).unwrap();
    assert_eq!(sealed.label(), "Login");
    assert_eq!(sealed.created(), 1_700_000_000);
    assert_eq!(sealed.item_ids().collect::<Vec<_>>(), vec![1, 2, 3]);
    assert!(!sealed.needs_stronger_settings());
    let (opened, _) = sealed.unlock(b"correct horse").unwrap();
    same(&c, &opened);
    assert!(matches!(sealed.unlock(b"correct horsf"), Err(Error::WrongPassword)));
    assert!(matches!(sealed.unlock(b""), Err(Error::WrongPassword)));
}

#[test]
fn nothing_readable_is_left_in_the_file() {
    let (bytes, _) = seal(&sample(), b"correct horse").unwrap();
    for needle in [&b"sample-password"[..], b"FTP: home", b"rivet-ftp", b"connection", b"org.example.Binary", b"correct horse"] {
        assert!(!bytes.windows(needle.len()).any(|w| w == needle), "{:?} is readable in the file", String::from_utf8_lossy(needle));
    }
}

#[test]
fn a_locked_collection_finds_items_by_fingerprint() {
    let (bytes, _) = seal(&sample(), b"pw-for-tests").unwrap();
    let sealed = Sealed::parse(&bytes).unwrap();
    assert_eq!(sealed.search(&[("service", "rivet-ftp")]), vec![1]);
    assert_eq!(sealed.search(&[("service", "rivet-ftp"), ("connection", "home")]), vec![1]);
    assert_eq!(sealed.search(&[("service", "rivet-ftp"), ("connection", "work")]), Vec::<u32>::new());
    assert_eq!(sealed.search(&[("connection", "rivet-ftp")]), Vec::<u32>::new());
    assert_eq!(sealed.search(&[]), vec![1, 2, 3]);
    let (opened, _) = sealed.unlock(b"pw-for-tests").unwrap();
    assert_eq!(opened.search(&[("service", "rivet-ftp")]), vec![1]);
    assert_eq!(opened.search(&[]), vec![1, 2, 3]);
}

#[test]
fn a_held_key_writes_changes_and_new_ids_are_never_reused() {
    let (bytes, key) = seal(&sample(), b"pw-for-tests").unwrap();
    let sealed = Sealed::parse(&bytes).unwrap();
    let mut c = sealed.open(&key).unwrap();
    c.remove(3).unwrap();
    c.get_mut(1).unwrap().secret = Zeroizing::new(b"changed".to_vec());
    assert_eq!(c.add(item("New", &[("k", "v")], b"new")), 4);
    let again = Sealed::parse(&sealed.reseal(&c, &key).unwrap()).unwrap();
    assert_eq!(again.search(&[("k", "v")]), vec![4]);
    let reopened = again.open(&key).unwrap();
    same(&c, &reopened);
    let mut more = reopened;
    assert_eq!(more.add(item("Newer", &[], b"")), 5);
}

#[test]
fn a_password_change_makes_a_new_data_key_and_keeps_the_fingerprints() {
    let (bytes, key) = seal(&sample(), b"old-password").unwrap();
    let sealed = Sealed::parse(&bytes).unwrap();
    let changed = Sealed::parse(&sealed.rewrap(b"old-password", b"new-password").unwrap()).unwrap();
    assert!(matches!(changed.unlock(b"old-password"), Err(Error::WrongPassword)));
    let (opened, new_key) = changed.unlock(b"new-password").unwrap();
    same(&sample(), &opened);
    assert_ne!(changed.kdf().salt, sealed.kdf().salt);
    // The old password opens the old file, and its key opens nothing written since.
    assert!(matches!(changed.open(&key), Err(Error::KeyMismatch)));
    assert!(matches!(changed.reseal(&opened, &key), Err(Error::KeyMismatch)));
    assert!(changed.reseal(&opened, &new_key).is_ok());
    assert_eq!(changed.search(&[("service", "rivet-ftp")]), vec![1]);
    assert!(matches!(sealed.rewrap(b"wrong", b"new-password"), Err(Error::WrongPassword)));
    let (again, newer) = changed.change_password(&new_key, b"new-password").unwrap();
    let again = Sealed::parse(&again).unwrap();
    assert!(matches!(again.open(&new_key), Err(Error::KeyMismatch)));
    same(&sample(), &again.open(&newer).unwrap());
}

#[test]
fn a_key_from_another_file_never_writes_over_this_one() {
    let (bytes, _) = seal(&sample(), b"pw-for-tests").unwrap();
    let (_, other) = seal(&Collection::new("Other", 0), b"pw-for-tests").unwrap();
    let sealed = Sealed::parse(&bytes).unwrap();
    assert!(matches!(sealed.reseal(&sample(), &other), Err(Error::KeyMismatch)));
    assert!(matches!(sealed.open(&other), Err(Error::KeyMismatch)));
}

/// Where the KDF settings sit in the file: after the preamble, flags and created.
const KDF_AT: usize = PREAMBLE + 2 + 8 + 1;

#[test]
fn lowered_or_raised_key_settings_are_refused() {
    let (bytes, _) = seal(&sample(), b"pw-for-tests").unwrap();
    let set = |memory: u32, passes: u32| {
        let mut b = bytes.clone();
        b[KDF_AT..KDF_AT + 4].copy_from_slice(&memory.to_le_bytes());
        b[KDF_AT + 4..KDF_AT + 8].copy_from_slice(&passes.to_le_bytes());
        b
    };
    let (m, t, _) = Kdf::MIN;
    assert!(matches!(Sealed::parse(&set(m - 1, 3)), Err(Error::WeakSettings)));
    assert!(matches!(Sealed::parse(&set(64 * 1024, t - 1)), Err(Error::WeakSettings)));
    assert!(matches!(Sealed::parse(&set(u32::MAX, 3)), Err(Error::WeakSettings)));
    // Lowered but still allowed: the settings are part of the key's associated data, so the
    // right password no longer opens it, rather than opening it with less work.
    let lowered = Sealed::parse(&set(m, t)).unwrap();
    assert!(lowered.needs_stronger_settings());
    assert!(matches!(lowered.unlock(b"pw-for-tests"), Err(Error::WrongPassword)));
}

#[test]
fn a_swapped_lookup_key_is_caught() {
    let (bytes, _) = seal(&sample(), b"pw-for-tests").unwrap();
    let mut b = bytes.clone();
    let at = KDF_AT + 12 + crate::crypto::SALT;
    b[at] ^= 1;
    assert!(matches!(Sealed::parse(&b).unwrap().unlock(b"pw-for-tests"), Err(Error::WrongPassword)));
}

#[test]
fn every_changed_byte_and_every_cut_is_caught() {
    let mut c = Collection::new("L", 5);
    c.add(item("a", &[("n", "v")], b"s"));
    let (bytes, key) = seal(&c, b"pw-for-tests").unwrap();
    for at in 0..bytes.len() {
        for bit in [0x01u8, 0x80] {
            let mut b = bytes.clone();
            b[at] ^= bit;
            if let Ok(s) = Sealed::parse(&b) {
                assert!(s.open(&key).is_err(), "a change at byte {at} went unnoticed");
            }
        }
    }
    for len in 0..bytes.len() {
        if let Ok(s) = Sealed::parse(&bytes[..len]) {
            assert!(s.open(&key).is_err(), "cut at {len} went unnoticed");
        }
    }
    let mut longer = bytes.clone();
    longer.push(0);
    assert!(Sealed::parse(&longer).map(|s| s.open(&key).is_err()).unwrap_or(true));
}

#[test]
fn newer_versions_and_other_files_are_told_apart() {
    let (bytes, _) = seal(&sample(), b"pw-for-tests").unwrap();
    let mut newer = bytes.clone();
    newer[4] = 2;
    assert!(matches!(Sealed::parse(&newer), Err(Error::Version(2))));
    assert!(matches!(Sealed::parse(b"GNOME_KEYRING\0"), Err(Error::Format("magic"))));
    assert!(matches!(Sealed::parse(b""), Err(Error::Format(_))));
}

/// A small, seeded generator, so a failure here is the same on every run.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

/// The parser and opener run over mutated files and plain noise, on stable Rust, as a fuzzer
/// would: nothing may panic, allocate past the limits, or open.
#[test]
fn mutated_files_never_panic_or_open() {
    let (bytes, key) = seal(&sample(), b"pw-for-tests").unwrap();
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    for round in 0..20_000 {
        let mut b = bytes.clone();
        match round % 5 {
            0 => {
                for _ in 0..1 + rng.below(8) {
                    let at = rng.below(b.len());
                    b[at] = rng.next() as u8;
                }
            }
            1 => b.truncate(rng.below(bytes.len())),
            2 => {
                // A length or count field set to something extreme.
                let at = rng.below(b.len().saturating_sub(4));
                let v = [0u32, 1, 0xffff, 0x7fff_ffff, u32::MAX][rng.below(5)];
                b[at..at + 4].copy_from_slice(&v.to_le_bytes());
            }
            3 => {
                let at = rng.below(b.len());
                let extra: Vec<u8> = (0..rng.below(64)).map(|_| rng.next() as u8).collect();
                b.splice(at..at, extra);
            }
            _ => b = (0..rng.below(512)).map(|_| rng.next() as u8).collect(),
        }
        if b == bytes {
            continue;
        }
        if let Ok(s) = Sealed::parse(&b) {
            let _ = s.search(&[("service", "rivet-ftp")]);
            assert!(s.open(&key).is_err(), "mutation in round {round} opened");
        }
    }
}

/// The body's own decoder over noise: what a bug in the writer, with the right key, would hand it.
#[test]
fn a_noisy_body_is_damaged_not_a_panic() {
    let mut rng = Rng(42);
    let good = encode_body(&sample());
    assert!(decode_body(&good, "Login", 0).is_ok());
    for _ in 0..20_000 {
        let mut b = good.to_vec();
        let at = rng.below(b.len());
        b[at] = rng.next() as u8;
        if rng.below(3) == 0 {
            b.truncate(rng.below(b.len()));
        }
        let _ = decode_body(&b, "Login", 0);
    }
}
