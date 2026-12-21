use std::collections::{HashMap, HashSet};
use std::ops::Range;

use crate::{Dict, personal, words};

/// How many words' answers are kept before the memory of them starts over.
const CACHE_WORDS: usize = 50_000;

/// A dictionary loaded and ready, with the person's own words and the ones ignored for now.
pub struct Speller {
    lang: String,
    dict: spellbook::Dictionary,
    personal: HashSet<String>,
    ignored: HashSet<String>,
    /// Words already checked: notes repeat most of theirs, so a long one is checked once.
    cache: HashMap<String, bool>,
}

impl Speller {
    /// Loads a dictionary and the person's words for its language. Takes a moment for a big
    /// dictionary (a tenth of a second or so), so an app's window does this on a thread.
    pub fn load(d: &Dict) -> Result<Speller, String> {
        let aff = std::fs::read(&d.aff).map_err(|e| format!("{}: {e}", d.aff.display()))?;
        let dic = std::fs::read(&d.dic).map_err(|e| format!("{}: {e}", d.dic.display()))?;
        let enc = encoding(&aff);
        let (aff, dic) = (decode(&aff, &enc)?, decode(&dic, &enc)?);
        let mut s = Speller::from_text(&d.lang, &aff, &dic)?;
        s.personal = personal::load(&d.lang).into_iter().collect();
        Ok(s)
    }

    /// A speller from a dictionary's two files' text, with no personal words.
    pub fn from_text(lang: &str, aff: &str, dic: &str) -> Result<Speller, String> {
        let dict = spellbook::Dictionary::new(aff, dic).map_err(|e| e.to_string())?;
        Ok(Speller { lang: lang.to_string(), dict, personal: HashSet::new(), ignored: HashSet::new(), cache: HashMap::new() })
    }

    /// The dictionary's language (`en_US`).
    pub fn lang(&self) -> &str {
        &self.lang
    }

    /// Whether a word is spelled right: in the dictionary, the person's words or the ignored.
    pub fn check(&mut self, word: &str) -> bool {
        if let Some(&ok) = self.cache.get(word) {
            return ok;
        }
        let w = words::normal(word);
        let ok = self.known(&w) || self.dict.check(&w);
        if self.cache.len() >= CACHE_WORDS {
            self.cache.clear();
        }
        self.cache.insert(word.to_string(), ok);
        ok
    }

    /// The person's words and the ignored: as written, or written in lower case and here
    /// starting with a capital (at the start of a sentence).
    fn known(&self, w: &str) -> bool {
        let lower_first = {
            let mut cs = w.chars();
            cs.next().map(|f| f.to_lowercase().chain(cs).collect::<String>()).unwrap_or_default()
        };
        [&self.personal, &self.ignored].iter().any(|set| set.contains(w) || set.contains(&lower_first))
    }

    /// The words in `text` spelled wrong, as byte ranges, leaving out the ranges in `skip`.
    pub fn misspelled(&mut self, text: &str, skip: &[Range<usize>]) -> Vec<Range<usize>> {
        words::words(text, skip).into_iter().filter(|r| !self.check(&text[r.clone()])).collect()
    }

    /// Up to `max` words that may be meant, best first. Slower than checking (a few
    /// milliseconds to a tenth of a second), so ask for them when a menu opens, not for every
    /// word.
    pub fn suggest(&self, word: &str, max: usize) -> Vec<String> {
        let mut out = Vec::new();
        self.dict.suggest(&words::normal(word), &mut out);
        let curly = word.contains('’');
        let mut seen = HashSet::new();
        out.into_iter().map(|s| if curly { s.replace('\'', "’") } else { s }).filter(|s| s != word && seen.insert(s.clone())).take(max).collect()
    }

    /// Adds a word to the person's own list for this language, kept for every app that reads it.
    pub fn add(&mut self, word: &str) -> std::io::Result<()> {
        personal::add(&self.lang, word)?;
        self.personal.insert(word.to_string());
        self.cache.clear();
        Ok(())
    }

    /// Takes a word as spelled right until this speller is dropped (the app is closed).
    pub fn ignore(&mut self, word: &str) {
        self.ignored.insert(word.to_string());
        self.cache.clear();
    }
}

/// The text encoding a dictionary names on its `SET` line (UTF-8 when there's none).
fn encoding(aff: &[u8]) -> String {
    aff.split(|b| *b == b'\n')
        .take(200)
        .find_map(|l| {
            let l = String::from_utf8_lossy(l);
            let mut it = l.split_whitespace();
            (it.next() == Some("SET")).then(|| it.next().unwrap_or("").to_ascii_uppercase())
        })
        .unwrap_or_else(|| "UTF-8".into())
}

/// A dictionary's file as text. Older dictionaries are in ISO 8859-1 or -15, Western Europe's
/// encodings before UTF-8; others than these are refused rather than read wrong.
fn decode(bytes: &[u8], enc: &str) -> Result<String, String> {
    if let Ok(t) = std::str::from_utf8(bytes) {
        return Ok(t.to_string());
    }
    let latin = |b: u8| b as char;
    let latin9 = |b: u8| match b {
        0xA4 => '€',
        0xA6 => 'Š',
        0xA8 => 'š',
        0xB4 => 'Ž',
        0xB8 => 'ž',
        0xBC => 'Œ',
        0xBD => 'œ',
        0xBE => 'Ÿ',
        b => b as char,
    };
    match enc.replace('_', "-").as_str() {
        "ISO8859-1" | "ISO-8859-1" | "LATIN1" => Ok(bytes.iter().map(|&b| latin(b)).collect()),
        "ISO8859-15" | "ISO-8859-15" | "LATIN9" => Ok(bytes.iter().map(|&b| latin9(b)).collect()),
        other => Err(format!("dictionaries in {other} aren't read yet")),
    }
}

#[cfg(test)]
#[allow(clippy::single_range_in_vec_init)]
mod tests {
    use super::*;

    const AFF: &str = "SET UTF-8\nTRY esianrtolcdugmphbyfvkwzESIANRTOLCDUGMPHBYFVKWZ'\nSFX S Y 1\nSFX S 0 s .\n";
    const DIC: &str = "6\nnote/S\nvault\nwrite\nlink/S\nit's\nthe\n";

    #[test]
    fn checks_and_suggests() {
        let mut s = Speller::from_text("xx_XX", AFF, DIC).unwrap();
        assert!(s.check("notes") && s.check("vault") && s.check("it’s"));
        assert!(!s.check("vualt"));
        assert!(s.suggest("vualt", 5).contains(&"vault".to_string()));
        assert_eq!(s.misspelled("the notse link", &[]), [4..9]);
    }

    #[test]
    fn ignored_words_pass_and_lower_case_covers_capitals() {
        let mut s = Speller::from_text("xx_XX", AFF, DIC).unwrap();
        assert!(!s.check("Rivet"));
        s.ignore("rivet");
        assert!(s.check("Rivet") && s.check("rivet"));
        s.ignore("Softcore");
        assert!(s.check("Softcore") && !s.check("softcore"));
    }

    #[test]
    fn old_encodings_are_read() {
        assert_eq!(encoding(b"# x\nSET ISO8859-15\n"), "ISO8859-15");
        assert_eq!(decode(&[b'c', 0xE9, 0xA4], "ISO8859-15").unwrap(), "cé€");
        assert_eq!(decode(&[b'c', 0xE9], "ISO8859-1").unwrap(), "cé");
        assert!(decode(&[0xE9], "KOI8-R").is_err());
    }
}
