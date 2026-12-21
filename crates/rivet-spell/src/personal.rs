//! The person's own words, added with Add to Dictionary.
//!
//! They're kept where Enchant keeps them, `~/.config/enchant/LANG.dic`, one word to a line.
//! Enchant is what GTK apps' spell checking (gspell, GNOME Text Editor, Evolution) and many
//! others go through, so a word added in a Rivet app is known there too, and the other way
//! round. Hunspell's own personal file (`~/.hunspell_LANG`) is read only by the `hunspell`
//! command, and Firefox and LibreOffice keep lists of their own.

use std::io::Write;
use std::path::PathBuf;

/// Where the words for a language are kept: `$XDG_CONFIG_HOME/enchant/LANG.dic`. A variant's
/// words are the language's (`en_US-large` keeps them with `en_US`).
pub fn path(lang: &str) -> Option<PathBuf> {
    let config = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).filter(|p| p.is_absolute()).or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(config.join("enchant").join(format!("{}.dic", base(lang))))
}

/// A language without its variant: `en_US` for `en_US-large`.
fn base(lang: &str) -> &str {
    lang.split('-').next().unwrap_or(lang)
}

/// The words kept for a language (none when there's no list yet).
pub fn load(lang: &str) -> Vec<String> {
    path(lang).and_then(|p| std::fs::read_to_string(p).ok()).map(|t| parse(&t)).unwrap_or_default()
}

fn parse(text: &str) -> Vec<String> {
    text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).map(str::to_string).collect()
}

/// Adds a word to the language's list, making the list if there's none.
pub fn add(lang: &str, word: &str) -> std::io::Result<()> {
    let word = word.trim();
    if word.is_empty() || word.contains('\n') {
        return Ok(());
    }
    let p = path(lang).ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "no home folder"))?;
    if let Some(dir) = p.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let old = std::fs::read_to_string(&p).unwrap_or_default();
    if parse(&old).iter().any(|w| w == word) {
        return Ok(());
    }
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(&p)?;
    if !old.is_empty() && !old.ends_with('\n') {
        f.write_all(b"\n")?;
    }
    f.write_all(format!("{word}\n").as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variants_share_the_language_list() {
        assert_eq!(base("en_US-large"), "en_US");
        assert_eq!(base("de_DE"), "de_DE");
    }

    #[test]
    fn reads_one_word_a_line() {
        assert_eq!(parse("Rivet\n\n  egui \n# note\nSoftcore"), ["Rivet", "egui", "Softcore"]);
    }
}
