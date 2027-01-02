use std::path::Path;
use std::sync::Arc;

use egui::{FontData, FontDefinitions, FontFamily};

/// The font files a picture is drawn with, in order, and a fingerprint of them. A reference keeps
/// the fingerprint, so a picture drawn with other fonts (another version of a system font, a
/// missing emoji font) is reported as that, not as thousands of differing pixels.
#[derive(Clone)]
pub struct Fonts {
    defs: FontDefinitions,
    hash: u64,
}

const FNV: u64 = 0xcbf2_9ce4_8422_2325;

fn mix(h: u64, bytes: &[u8]) -> u64 {
    bytes.iter().fold(h, |h, b| (h ^ *b as u64).wrapping_mul(0x0100_0000_01b3))
}

impl Fonts {
    /// No fonts at all: add some with [`Fonts::add`].
    pub fn empty() -> Fonts {
        let mut defs = FontDefinitions::empty();
        defs.families.insert(FontFamily::Proportional, Vec::new());
        defs.families.insert(FontFamily::Monospace, Vec::new());
        Fonts { defs, hash: FNV }
    }

    /// egui's own fonts (with the `default-fonts` feature): the same files on every machine.
    pub fn egui() -> Fonts {
        let defs = FontDefinitions::default();
        let mut names: Vec<&String> = defs.font_data.keys().collect();
        names.sort();
        let mut hash = FNV;
        for n in names {
            hash = mix(mix(hash, n.as_bytes()), (*defs.font_data[n].font).as_ref());
        }
        for fam in [FontFamily::Proportional, FontFamily::Monospace] {
            for n in defs.families.get(&fam).into_iter().flatten() {
                hash = mix(hash, n.as_bytes());
            }
        }
        Fonts { defs, hash }
    }

    /// Add `bytes` as the font `name`, last in each of `families` (so earlier fonts win and
    /// this one fills in what they lack, as an emoji font does).
    pub fn add_bytes(mut self, name: &str, bytes: Vec<u8>, families: &[FontFamily]) -> Fonts {
        self.hash = mix(mix(self.hash, name.as_bytes()), &bytes);
        self.defs.font_data.insert(name.to_owned(), Arc::new(FontData::from_owned(bytes)));
        for fam in families {
            self.hash = mix(self.hash, format!("{fam:?}").as_bytes());
            self.defs.families.entry(fam.clone()).or_default().push(name.to_owned());
        }
        self
    }

    /// [`Fonts::add_bytes`] from a file, named after the file.
    pub fn add(self, path: impl AsRef<Path>, families: &[FontFamily]) -> std::io::Result<Fonts> {
        let path = path.as_ref();
        let bytes = std::fs::read(path)?;
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| path.display().to_string());
        Ok(self.add_bytes(&name, bytes, families))
    }

    /// The first of `paths` that exists, added as [`Fonts::add`] does; `None` when none does
    /// (a test can skip itself then).
    pub fn add_first(self, paths: &[&str], families: &[FontFamily]) -> Option<Fonts> {
        let p = paths.iter().find(|p| Path::new(p).is_file())?;
        self.add(p, families).ok()
    }

    /// Sixteen hex digits naming these exact files, in this order.
    pub fn fingerprint(&self) -> String {
        format!("{:016x}", self.hash)
    }

    pub fn definitions(&self) -> &FontDefinitions {
        &self.defs
    }
}

impl Default for Fonts {
    fn default() -> Fonts {
        Fonts::egui()
    }
}
