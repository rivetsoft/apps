//! The person's own language and formats, from `~/.config/locale.conf`, for a session Softcore
//! runs. The login screen has set the computer's by the time it starts Softcore, and login
//! shells leave `locale.conf` unread once `LANG` is set, so Softcore reads it itself. Settings
//! writes the file; a hand edit counts the same.

use std::path::PathBuf;

/// The `LANG`, `LANGUAGE` and `LC_` lines of a `locale.conf`.
fn parse(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|l| l.trim().split_once('='))
        .map(|(k, v)| (k.trim().to_string(), v.trim().trim_matches(['"', '\'']).to_string()))
        .filter(|(k, v)| (k == "LANG" || k == "LANGUAGE" || k.starts_with("LC_")) && k.chars().all(|c| c.is_ascii_uppercase() || c == '_') && !v.is_empty() && !v.contains('\0'))
        .collect()
}

/// Take the person's choice into this process, and so into everything it starts.
///
/// # Safety
/// Changes the environment: only before any other thread is started.
pub unsafe fn load() {
    let config = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).filter(|p| p.is_absolute()).or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")));
    let Some(text) = config.and_then(|c| std::fs::read_to_string(c.join("locale.conf")).ok()) else { return };
    for (k, v) in parse(&text) {
        // SAFETY: the caller runs this before any thread is started.
        unsafe { std::env::set_var(k, v) };
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_locale_variables_are_taken() {
        let text = "# mine\nLANG=de_DE.UTF-8\nLC_TIME=\"en_GB.UTF-8\"\nPATH=/tmp\nLC_ALL=\n";
        assert_eq!(super::parse(text), [("LANG".to_string(), "de_DE.UTF-8".to_string()), ("LC_TIME".to_string(), "en_GB.UTF-8".to_string())]);
    }
}
