//! The keyring's settings, `~/.config/rivet-lockbox/settings`: `key=value` lines, unknown keys
//! skipped. Settings writes them; the daemon reads them at start and on `Reload`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    /// Lock every collection when the screen locks.
    pub lock_with_screen: bool,
    /// Lock every collection before the computer suspends.
    pub lock_on_suspend: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { lock_with_screen: true, lock_on_suspend: true }
    }
}

pub fn path() -> Option<std::path::PathBuf> {
    let config = std::env::var_os("XDG_CONFIG_HOME").map(std::path::PathBuf::from).filter(|p| p.is_absolute()).or_else(|| std::env::var_os("HOME").map(|h| std::path::Path::new(&h).join(".config")))?;
    Some(config.join("rivet-lockbox").join("settings"))
}

impl Settings {
    pub fn load() -> Self {
        path().and_then(|p| std::fs::read_to_string(p).ok()).map(|t| Self::parse(&t)).unwrap_or_default()
    }

    pub fn parse(text: &str) -> Self {
        let mut s = Self::default();
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            let on = match v.trim() {
                "true" => true,
                "false" => false,
                _ => continue,
            };
            match k.trim() {
                "lock_with_screen" => s.lock_with_screen = on,
                "lock_on_suspend" => s.lock_on_suspend = on,
                _ => {}
            }
        }
        s
    }

    #[cfg(test)]
    pub fn text(&self) -> String {
        format!("lock_with_screen={}\nlock_on_suspend={}\n", self.lock_with_screen, self.lock_on_suspend)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_round_trip_and_skip_what_they_dont_know() {
        let s = Settings { lock_with_screen: false, lock_on_suspend: true };
        assert_eq!(Settings::parse(&s.text()), s);
        assert_eq!(Settings::parse("future_key=1\nlock_on_suspend=maybe\n"), Settings::default());
    }
}
