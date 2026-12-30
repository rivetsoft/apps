//! The language and formats: the ones the computer has, the person's choice (kept in
//! `locale.conf`, which Softcore and login shells read at the next sign-in, and told to
//! AccountsService for login screens that read it there) and the whole computer's, through
//! systemd's localed.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use zbus::zvariant::OwnedObjectPath;

use crate::sysbus::{call, connect, property, there};

const LOCALED: &str = "org.freedesktop.locale1";
const LOCALED_PATH: &str = "/org/freedesktop/locale1";
const ACCOUNTS: &str = "org.freedesktop.Accounts";

/// The `LC_` names that say how numbers, dates, money and paper are written.
pub const FORMATS: [&str; 9] = ["LC_NUMERIC", "LC_TIME", "LC_MONETARY", "LC_PAPER", "LC_MEASUREMENT", "LC_NAME", "LC_ADDRESS", "LC_TELEPHONE", "LC_IDENTIFICATION"];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Choice {
    /// A locale such as `de_DE.UTF-8`; empty: the computer's.
    pub language: String,
    /// Empty: as the language.
    pub formats: String,
}

#[derive(Clone, Debug, Default)]
pub struct Region {
    /// Each installed locale and its name.
    pub locales: Vec<(String, String)>,
    pub own: Choice,
    pub system: Choice,
    /// Whether localed is there to set the whole computer's.
    pub localed: bool,
}

fn config_home() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).filter(|p| p.is_absolute()).unwrap_or_else(|| std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default().join(".config"))
}

/// `de_DE.utf8` as `locale -a` writes it, as `de_DE.UTF-8`.
fn tidy(locale: &str) -> String {
    locale.replace(".utf8", ".UTF-8")
}

/// The UTF-8 locales `locale -a` lists, less C and POSIX.
fn installed(listing: &str) -> Vec<String> {
    let mut out: Vec<String> = listing.lines().map(|l| tidy(l.trim())).filter(|l| l.contains(".UTF-8") && !l.starts_with("C.") && !l.starts_with("POSIX")).collect();
    out.sort();
    out.dedup();
    out
}

/// A locale's language and country, from the C library's own file for it.
fn name_in(source: &str) -> Option<String> {
    let field = |key: &str| source.lines().find_map(|l| l.strip_prefix(key)?.trim().strip_prefix('"')?.strip_suffix('"')).filter(|v| !v.is_empty());
    Some(match field("territory") {
        Some(country) => format!("{} ({country})", field("language")?),
        None => field("language")?.to_string(),
    })
}

pub fn name(locale: &str) -> String {
    let base = locale.replace(".UTF-8", "");
    std::fs::read_to_string(Path::new("/usr/share/i18n/locales").join(&base)).ok().and_then(|s| name_in(&s)).unwrap_or(base)
}

fn value<'a>(lines: impl Iterator<Item = &'a str>, key: &str) -> String {
    lines.filter_map(|l| l.trim().strip_prefix(key)?.strip_prefix('=')).last().map(|v| v.trim_matches('"').to_string()).unwrap_or_default()
}

/// The choice a set of `KEY=value` lines makes.
fn choice(lines: &[String]) -> Choice {
    let get = |key| value(lines.iter().map(String::as_str), key);
    let (language, formats) = (get("LANG"), get("LC_TIME"));
    let formats = if formats == language { String::new() } else { formats };
    Choice { language: tidy(&language), formats: tidy(&formats) }
}

/// The variables a choice sets; none for what is left to the computer.
pub fn variables(c: &Choice) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    if !c.language.is_empty() {
        let code = c.language.split(['.', '@']).next().unwrap_or_default();
        let short = code.split('_').next().unwrap_or_default();
        out.push(("LANG", c.language.clone()));
        out.push(("LC_MESSAGES", c.language.clone()));
        out.push(("LANGUAGE", format!("{code}:{short}")));
    }
    let formats = if c.formats.is_empty() { &c.language } else { &c.formats };
    if !formats.is_empty() {
        out.extend(FORMATS.iter().map(|k| (*k, formats.clone())));
    }
    out
}

/// `locale.conf` with the choice in place of what it said before; other lines stay.
fn rewrite(old: &str, c: &Choice) -> String {
    let ours = |line: &str| {
        let key = line.split('=').next().unwrap_or_default().trim();
        key == "LANG" || key == "LANGUAGE" || key == "LC_MESSAGES" || FORMATS.contains(&key)
    };
    let mut out: String = old.lines().filter(|l| !ours(l)).map(|l| format!("{l}\n")).collect();
    for (k, v) in variables(c) {
        out.push_str(&format!("{k}={v}\n"));
    }
    out
}

fn write_or_remove(path: &Path, text: &str) -> Result<(), String> {
    if text.is_empty() {
        return match std::fs::remove_file(path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
            _ => Ok(()),
        };
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let part = path.with_extension("rivet-part");
    std::fs::write(&part, text).and_then(|_| std::fs::rename(&part, path)).map_err(|e| e.to_string())
}

/// Keep the person's choice. `locale.conf` is read by Softcore and login shells; the file in
/// `environment.d` gives it to the services systemd starts for them.
fn save_in(config: &Path, c: &Choice) -> Result<(), String> {
    let conf = config.join("locale.conf");
    let old = std::fs::read_to_string(&conf).unwrap_or_default();
    write_or_remove(&conf, &rewrite(&old, c))?;
    write_or_remove(&config.join("environment.d/10-rivet-locale.conf"), &rewrite("", c))
}

pub fn save(c: &Choice) -> Result<(), String> {
    save_in(&config_home(), c)?;
    // Login screens such as GDM take a person's language from AccountsService.
    if there(ACCOUNTS) {
        let conn = connect()?;
        let user: OwnedObjectPath = call(&conn, ACCOUNTS, "/org/freedesktop/Accounts", ACCOUNTS, "FindUserById", &(i64::from(unsafe { libc::getuid() }),))?.body().deserialize().map_err(|e| e.to_string())?;
        call(&conn, ACCOUNTS, user.as_str(), "org.freedesktop.Accounts.User", "SetLanguage", &(c.language.as_str(),))?;
    }
    Ok(())
}

/// Make the choice the whole computer's (localed asks for a password).
pub fn save_system(c: &Choice) -> Result<(), String> {
    let lines: Vec<String> = variables(c).into_iter().filter(|(k, _)| *k != "LANGUAGE" && *k != "LC_MESSAGES").map(|(k, v)| format!("{k}={v}")).collect();
    call(&connect()?, LOCALED, LOCALED_PATH, LOCALED, "SetLocale", &(lines, true)).map(|_| ())
}

pub fn available() -> bool {
    Command::new("locale").arg("-a").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success())
}

pub fn read() -> Result<Region, String> {
    let out = Command::new("locale").arg("-a").stdin(Stdio::null()).output().map_err(|e| e.to_string())?;
    let locales = installed(&String::from_utf8_lossy(&out.stdout)).into_iter().map(|l| (l.clone(), name(&l))).collect();
    let conf = std::fs::read_to_string(config_home().join("locale.conf")).unwrap_or_default();
    let own = choice(&conf.lines().map(str::to_string).collect::<Vec<_>>());
    let localed = there(LOCALED);
    let lines: Vec<String> = if localed { property(&connect()?, LOCALED, LOCALED_PATH, LOCALED, "Locale")? } else { std::fs::read_to_string("/etc/locale.conf").unwrap_or_default().lines().map(str::to_string).collect() };
    Ok(Region { locales, own, system: choice(&lines), localed })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_choice_keeps_other_lines_and_replaces_its_own() {
        let old = "# mine\nLANG=en_US.UTF-8\nLC_COLLATE=C\nLC_TIME=en_GB.UTF-8\n";
        let c = Choice { language: "de_DE.UTF-8".into(), formats: "de_AT.UTF-8".into() };
        let new = rewrite(old, &c);
        assert!(new.starts_with("# mine\nLC_COLLATE=C\nLANG=de_DE.UTF-8\nLC_MESSAGES=de_DE.UTF-8\nLANGUAGE=de_DE:de\n"));
        assert!(new.contains("LC_TIME=de_AT.UTF-8\n"));
        assert_eq!(choice(&new.lines().map(str::to_string).collect::<Vec<_>>()), c);
        assert_eq!(rewrite(&new, &Choice::default()), "# mine\nLC_COLLATE=C\n");
    }

    #[test]
    fn formats_follow_the_language_until_chosen() {
        let c = Choice { language: "fr_FR.UTF-8".into(), ..Choice::default() };
        assert!(variables(&c).contains(&("LC_TIME", "fr_FR.UTF-8".into())));
        assert_eq!(choice(&rewrite("", &c).lines().map(str::to_string).collect::<Vec<_>>()), c);
        let only = Choice { formats: "en_GB.UTF-8".into(), ..Choice::default() };
        assert!(variables(&only).iter().all(|(k, _)| FORMATS.contains(k)));
    }

    #[test]
    fn saved_files_go_when_the_choice_does() {
        let dir = std::env::temp_dir().join(format!("rivet-region-{}", std::process::id()));
        let c = Choice { language: "es_ES.UTF-8".into(), ..Choice::default() };
        save_in(&dir, &c).unwrap();
        assert!(dir.join("environment.d/10-rivet-locale.conf").is_file());
        save_in(&dir, &Choice::default()).unwrap();
        assert!(!dir.join("locale.conf").exists() && !dir.join("environment.d/10-rivet-locale.conf").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn installed_locales_and_their_names() {
        assert_eq!(installed("C\nC.utf8\nPOSIX\nde_DE.utf8\nde_DE\nen_US.utf8\n"), ["de_DE.UTF-8", "en_US.UTF-8"]);
        assert_eq!(name_in("LC_IDENTIFICATION\nlanguage   \"German\"\nterritory  \"Austria\"\n").as_deref(), Some("German (Austria)"));
    }
}
