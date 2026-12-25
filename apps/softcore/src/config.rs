//! Softcore's settings. The file's format, what each key is, and changing it in place are
//! the `softcore-settings` crate's, so a settings window uses the same code; this adds what
//! only the compositor can check.

pub use softcore_settings::*;

/// Set for `softcore --greeter`: the login screen, where nobody has signed in yet.
pub static GREETER: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The settings on disk, with bindings that name no key reported.
pub fn load() -> Config {
    let mut c = Config::load();
    if GREETER.load(std::sync::atomic::Ordering::Relaxed) {
        without_bindings(&mut c);
    }
    let unknown: Vec<String> = c.binds.iter().flat_map(|b| b.keys().into_iter().filter(|(_, k)| !is_tap(k) && crate::input::key_sym(k).is_none()).map(move |(_, k)| format!("bind.{}: there is no key called {k:?}", b.shown))).collect();
    c.errors.extend(unknown);
    c
}

/// The login screen has no bindings: Mod+Return would open a terminal, and Mod+E the file
/// manager, as greetd's user for whoever is at the keyboard, before any password.
fn without_bindings(c: &mut Config) {
    c.binds.clear();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_login_screen_has_no_bindings() {
        let mut c = Config::from_text("bind.Mod+T=spawn foot\n");
        assert!(c.binds.iter().any(|b| matches!(b.action, Action::Spawn(_))));
        without_bindings(&mut c);
        assert!(c.binds.is_empty());
    }
}
