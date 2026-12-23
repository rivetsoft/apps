//! Finding the dictionaries installed on the system, and which one fits a language.
//!
//! A dictionary is a pair of files, `LANG.aff` and `LANG.dic`, in one of the folders Hunspell
//! and the programs built on it look in. The first pair found for a name wins, so one in the
//! person's own folder (`~/.local/share/hunspell`) takes the place of the system's.

use std::path::{Path, PathBuf};

/// One installed dictionary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dict {
    /// Its name, which is its language: `en_US`, `de_DE`, `pt_BR`, or with a variant
    /// (`en_US-large`).
    pub lang: String,
    pub aff: PathBuf,
    pub dic: PathBuf,
}

impl Dict {
    /// The language's name for a person: "English (United States)".
    pub fn name(&self) -> String {
        name(&self.lang)
    }
}

/// The folders dictionaries are looked for in, first to last: `$DICPATH`, the person's own
/// (`~/.local/share/hunspell` and `myspell`), then each of the system's data folders
/// (`/usr/local/share`, `/usr/share`) with `hunspell`, `myspell` and `myspell/dicts`.
pub fn dirs() -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    if let Some(p) = std::env::var_os("DICPATH") {
        out.extend(std::env::split_paths(&p).filter(|p| !p.as_os_str().is_empty()));
    }
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let data_home = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).filter(|p| p.is_absolute()).or_else(|| home.as_ref().map(|h| h.join(".local/share")));
    if let Some(d) = data_home {
        out.push(d.join("hunspell"));
        out.push(d.join("myspell"));
    }
    let data_dirs = std::env::var("XDG_DATA_DIRS").ok().filter(|v| !v.is_empty()).unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    let mut system: Vec<PathBuf> = data_dirs.split(':').filter(|d| d.starts_with('/')).map(PathBuf::from).collect();
    for d in ["/usr/local/share", "/usr/share"] {
        if !system.iter().any(|s| s == Path::new(d)) {
            system.push(d.into());
        }
    }
    for d in system {
        out.push(d.join("hunspell"));
        out.push(d.join("myspell"));
        out.push(d.join("myspell/dicts"));
    }
    let mut seen = Vec::new();
    out.retain(|p| {
        let new = !seen.contains(p);
        seen.push(p.clone());
        new
    });
    out
}

/// Every dictionary installed, by name, one per name.
pub fn installed() -> Vec<Dict> {
    find_in(&dirs())
}

/// The dictionaries in these folders, the first of each name, sorted by name.
pub fn find_in(dirs: &[PathBuf]) -> Vec<Dict> {
    let mut out: Vec<Dict> = Vec::new();
    for dir in dirs {
        let Ok(rd) = std::fs::read_dir(dir) else { continue };
        let mut here: Vec<Dict> = rd
            .flatten()
            .filter_map(|e| {
                let p = e.path();
                let lang = p.file_name()?.to_str()?.strip_suffix(".dic")?.to_string();
                let aff = p.with_extension("aff");
                (looks_like_language(&lang) && aff.is_file() && p.is_file()).then_some(Dict { lang, aff, dic: p })
            })
            .collect();
        here.sort_by(|a, b| a.lang.cmp(&b.lang));
        for d in here {
            if !out.iter().any(|o| o.lang == d.lang) {
                out.push(d);
            }
        }
    }
    out.sort_by(|a, b| a.lang.cmp(&b.lang));
    out
}

/// Whether a file's name is a language (`en`, `en_US`, `ca_ES-valencia`), not one of the other
/// files that sit beside dictionaries (hyphenation's `hyph_en_US`, thesauri's `th_en_US_v2`).
fn looks_like_language(name: &str) -> bool {
    let code = name.split(['_', '-']).next().unwrap_or("");
    (2..=3).contains(&code.len()) && code.chars().all(|c| c.is_ascii_lowercase())
}

/// The language the system is set to, as a dictionary names it (`en_US`): from `LC_ALL`,
/// `LC_MESSAGES`, `LANG`, then the first of `LANGUAGE`. None for C and POSIX.
pub fn system_lang() -> Option<String> {
    let first = ["LC_ALL", "LC_MESSAGES", "LANG"].iter().filter_map(|k| std::env::var(k).ok()).find(|v| !v.is_empty());
    let raw = first.or_else(|| std::env::var("LANGUAGE").ok().and_then(|v| v.split(':').next().map(str::to_string)))?;
    lang_of_locale(&raw)
}

/// A locale (`de_DE.UTF-8@euro`) as a language name (`de_DE`).
pub fn lang_of_locale(locale: &str) -> Option<String> {
    let l = locale.split(['.', '@']).next().unwrap_or("").trim();
    if l.is_empty() || l == "C" || l == "POSIX" {
        return None;
    }
    Some(l.replace('-', "_"))
}

/// The dictionary to check `wanted` with (a language name; None for the system's): the one
/// named so, else one for the same language in another country (the language's own country
/// first: `de_DE` for `de_AT`), else one without a variant. With nothing wanted and no system
/// language, English. None when nothing installed fits, rather than another language's.
pub fn pick<'a>(installed: &'a [Dict], wanted: Option<&str>) -> Option<&'a Dict> {
    let system = system_lang();
    let wanted = wanted.filter(|w| !w.is_empty()).map(str::to_string).or(system).unwrap_or_else(|| "en_US".into());
    pick_for(installed, &wanted)
}

fn pick_for<'a>(installed: &'a [Dict], wanted: &str) -> Option<&'a Dict> {
    if let Some(d) = installed.iter().find(|d| d.lang == wanted) {
        return Some(d);
    }
    let lang = wanted.split(['_', '-']).next().unwrap_or(wanted);
    let same: Vec<&Dict> = installed.iter().filter(|d| d.lang.split(['_', '-']).next() == Some(lang)).collect();
    let own = format!("{lang}_{}", lang.to_ascii_uppercase());
    same.iter().find(|d| d.lang == own).or_else(|| same.iter().find(|d| !d.lang.contains('-'))).or(same.first()).copied()
}

/// A language name for a person: `en_US` is "English (United States)", `en_US-large`
/// "English (United States, large)". Codes it doesn't know are shown as they are.
pub fn name(lang: &str) -> String {
    let (code, variant) = match lang.split_once('-') {
        Some((c, v)) => (c, Some(v)),
        None => (lang, None),
    };
    let (l, country) = match code.split_once('_') {
        Some((l, c)) => (l, Some(c)),
        None => (code, None),
    };
    let Some(language) = LANGUAGES.iter().find(|(c, _)| *c == l).map(|(c, n)| crate::I18N.get(&format!("lang-{c}")).unwrap_or(n)) else { return lang.to_string() };
    let mut inside: Vec<String> = Vec::new();
    if let Some(c) = country {
        inside.push(COUNTRIES.iter().find(|(k, _)| *k == c).map(|(k, n)| crate::I18N.get(&format!("country-{k}")).unwrap_or(n).to_string()).unwrap_or_else(|| c.to_string()));
    }
    if let Some(v) = variant {
        inside.push(v.replace(['_', '-'], " "));
    }
    if inside.is_empty() { language.to_string() } else { rivet_i18n::t!("spell-dict-name", language = language, detail = inside.join(", ")) }
}

const LANGUAGES: &[(&str, &str)] = &[
    ("af", "Afrikaans"),
    ("an", "Aragonese"),
    ("ar", "Arabic"),
    ("be", "Belarusian"),
    ("bg", "Bulgarian"),
    ("bn", "Bengali"),
    ("br", "Breton"),
    ("bs", "Bosnian"),
    ("ca", "Catalan"),
    ("cs", "Czech"),
    ("cy", "Welsh"),
    ("da", "Danish"),
    ("de", "German"),
    ("el", "Greek"),
    ("en", "English"),
    ("eo", "Esperanto"),
    ("es", "Spanish"),
    ("et", "Estonian"),
    ("eu", "Basque"),
    ("fa", "Persian"),
    ("fi", "Finnish"),
    ("fo", "Faroese"),
    ("fr", "French"),
    ("fy", "Frisian"),
    ("ga", "Irish"),
    ("gd", "Scottish Gaelic"),
    ("gl", "Galician"),
    ("gu", "Gujarati"),
    ("he", "Hebrew"),
    ("hi", "Hindi"),
    ("hr", "Croatian"),
    ("hu", "Hungarian"),
    ("hy", "Armenian"),
    ("id", "Indonesian"),
    ("is", "Icelandic"),
    ("it", "Italian"),
    ("ka", "Georgian"),
    ("kk", "Kazakh"),
    ("ko", "Korean"),
    ("ku", "Kurdish"),
    ("la", "Latin"),
    ("lb", "Luxembourgish"),
    ("lo", "Lao"),
    ("lt", "Lithuanian"),
    ("lv", "Latvian"),
    ("mk", "Macedonian"),
    ("mn", "Mongolian"),
    ("ms", "Malay"),
    ("nb", "Norwegian Bokmål"),
    ("ne", "Nepali"),
    ("nl", "Dutch"),
    ("nn", "Norwegian Nynorsk"),
    ("oc", "Occitan"),
    ("pl", "Polish"),
    ("pt", "Portuguese"),
    ("ro", "Romanian"),
    ("ru", "Russian"),
    ("si", "Sinhala"),
    ("sk", "Slovak"),
    ("sl", "Slovenian"),
    ("sq", "Albanian"),
    ("sr", "Serbian"),
    ("sv", "Swedish"),
    ("sw", "Swahili"),
    ("ta", "Tamil"),
    ("te", "Telugu"),
    ("th", "Thai"),
    ("tr", "Turkish"),
    ("uk", "Ukrainian"),
    ("uz", "Uzbek"),
    ("vi", "Vietnamese"),
];

const COUNTRIES: &[(&str, &str)] = &[
    ("AR", "Argentina"),
    ("AT", "Austria"),
    ("AU", "Australia"),
    ("BE", "Belgium"),
    ("BO", "Bolivia"),
    ("BR", "Brazil"),
    ("BY", "Belarus"),
    ("CA", "Canada"),
    ("CH", "Switzerland"),
    ("CL", "Chile"),
    ("CO", "Colombia"),
    ("CR", "Costa Rica"),
    ("CU", "Cuba"),
    ("CZ", "Czechia"),
    ("DE", "Germany"),
    ("DK", "Denmark"),
    ("DO", "Dominican Republic"),
    ("EC", "Ecuador"),
    ("ES", "Spain"),
    ("FI", "Finland"),
    ("FR", "France"),
    ("GB", "United Kingdom"),
    ("GH", "Ghana"),
    ("GR", "Greece"),
    ("GT", "Guatemala"),
    ("HN", "Honduras"),
    ("IE", "Ireland"),
    ("IN", "India"),
    ("IT", "Italy"),
    ("JM", "Jamaica"),
    ("LI", "Liechtenstein"),
    ("LU", "Luxembourg"),
    ("MX", "Mexico"),
    ("NG", "Nigeria"),
    ("NI", "Nicaragua"),
    ("NL", "Netherlands"),
    ("NO", "Norway"),
    ("NZ", "New Zealand"),
    ("PA", "Panama"),
    ("PE", "Peru"),
    ("PH", "Philippines"),
    ("PL", "Poland"),
    ("PR", "Puerto Rico"),
    ("PT", "Portugal"),
    ("PY", "Paraguay"),
    ("RO", "Romania"),
    ("RU", "Russia"),
    ("SE", "Sweden"),
    ("SG", "Singapore"),
    ("SV", "El Salvador"),
    ("TR", "Turkey"),
    ("UA", "Ukraine"),
    ("US", "United States"),
    ("UY", "Uruguay"),
    ("VE", "Venezuela"),
    ("ZA", "South Africa"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_word_is_translated() {
        assert_eq!(crate::I18N.problems(), Vec::<String>::new());
    }

    #[test]
    fn every_name_has_words() {
        let missing: Vec<String> = LANGUAGES.iter().map(|(c, _)| format!("lang-{c}")).chain(COUNTRIES.iter().map(|(c, _)| format!("country-{c}"))).filter(|id| crate::I18N.english(id).is_none()).collect();
        assert_eq!(missing, Vec::<String>::new());
    }

    fn d(lang: &str) -> Dict {
        Dict { lang: lang.into(), aff: PathBuf::new(), dic: PathBuf::new() }
    }

    #[test]
    fn locales_become_languages() {
        assert_eq!(lang_of_locale("de_DE.UTF-8@euro").as_deref(), Some("de_DE"));
        assert_eq!(lang_of_locale("en-GB").as_deref(), Some("en_GB"));
        assert_eq!(lang_of_locale("C.UTF-8"), None);
        assert_eq!(lang_of_locale("POSIX"), None);
    }

    #[test]
    fn picks_the_closest_dictionary() {
        let all = [d("de_CH"), d("de_DE"), d("en_GB"), d("en_US"), d("en_US-large"), d("fr_FR")];
        assert_eq!(pick_for(&all, "en_US").unwrap().lang, "en_US");
        assert_eq!(pick_for(&all, "de_AT").unwrap().lang, "de_DE");
        assert_eq!(pick_for(&all, "en_IE").unwrap().lang, "en_GB");
        assert_eq!(pick_for(&all, "fr").unwrap().lang, "fr_FR");
        assert!(pick_for(&all, "pl_PL").is_none());
        let large = [d("en_US-large")];
        assert_eq!(pick_for(&large, "en_US").unwrap().lang, "en_US-large");
    }

    #[test]
    fn names_for_people() {
        assert_eq!(name("en_US"), "English (United States)");
        assert_eq!(name("en_US-large"), "English (United States, large)");
        assert_eq!(name("pt_BR"), "Portuguese (Brazil)");
        assert_eq!(name("de"), "German");
        assert_eq!(name("xx_YY"), "xx_YY");
    }

    #[test]
    fn finds_pairs_and_skips_other_files() {
        let tmp = std::env::temp_dir().join(format!("rivet-spell-dicts-{}", std::process::id()));
        let (a, b) = (tmp.join("a"), tmp.join("b"));
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        for (dir, f) in [(&a, "en_US.aff"), (&a, "en_US.dic"), (&a, "hyph_en_US.dic"), (&a, "fr_FR.dic"), (&b, "en_US.aff"), (&b, "en_US.dic"), (&b, "de_DE.aff"), (&b, "de_DE.dic")] {
            std::fs::write(dir.join(f), "").unwrap();
        }
        let found = find_in(&[a.clone(), b.clone()]);
        let langs: Vec<&str> = found.iter().map(|d| d.lang.as_str()).collect();
        assert_eq!(langs, ["de_DE", "en_US"]);
        assert_eq!(found[1].dic, a.join("en_US.dic"));
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
