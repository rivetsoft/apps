//! Rivet Color's window settings, kept in `~/.config/rivet-color/settings` beside `format` by
//! `rivet_xdg::settings`, so keys this version doesn't know are written back as they were.
//! Checks (screenshot runs) never save.

use rivet_look::live::Appearance;

use crate::store::NO_SAVE;

/// Pink, the accent before one could be picked.
const ACCENT: [u8; 3] = [0xd5, 0x3f, 0x8c];

/// Saving reads the file again first, so the format written meanwhile (Copy as, or the panel) is
/// kept.
#[derive(Clone, Debug, rivet_app::Settings)]
#[settings(program = "rivet-color", words, reload, hold = NO_SAVE)]
pub struct Settings {
    #[look(accent = ACCENT)]
    pub look: Appearance,
    #[menubar]
    pub show_menubar: bool,
    /// Each action's keys, the person's changes kept as `keys.ID=` lines.
    #[keys(crate::keys::ALL)]
    pub keys: rivet_look::keys::Keymap,
    /// What AI assistants may do with the app's tools: the AI Tools page.
    #[ai]
    pub ai: rivet_tools::Switches,
    /// The file as it was read, so keys this version doesn't know are written back unchanged.
    #[file]
    file: rivet_app::settings::File,
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_look::theme::Mode;

    fn parse(text: &str) -> Settings {
        Settings::from_file(rivet_xdg::settings::Settings::parse(text))
    }

    #[test]
    fn an_earlier_file_follows_the_desktop_in_pink() {
        let s = parse("format=rgb\n");
        assert_eq!(s.look.mode, Mode::System);
        assert!(s.look.follow_desktop_colors);
        assert_eq!(s.look.accent, ACCENT);
        assert!(!s.show_menubar);
    }

    #[test]
    fn the_format_and_unknown_keys_are_kept() {
        let mut s = parse("format=oklch\nlater=1\ntheme=dark\n");
        assert_eq!(s.look.mode, Mode::Dark);
        s.look.mode = Mode::Light;
        s.store();
        let text = s.file.text();
        assert!(text.contains("format=oklch") && text.contains("later=1"));
        assert_eq!(parse(&text).look.mode, Mode::Light);
    }

    /// Saved and read back on disk, in a run of this test of its own with a throwaway home.
    #[test]
    fn the_ai_tools_switches_save_and_load() {
        if std::env::var_os("RIVET_COLOR_TEST_SAVES").is_none() {
            let dir = rivet_app::test::TempDir::new("color-switches");
            let config = dir.path().join("rivet-color");
            std::fs::create_dir_all(&config).unwrap();
            std::fs::write(config.join("settings"), "format=oklch\nai_tools_ask=false\nai_tools_off=color_pick_color\n").unwrap();
            let run = std::process::Command::new(std::env::current_exe().unwrap()).args(["settings::tests::the_ai_tools_switches_save_and_load", "--exact"]).env("RIVET_COLOR_TEST_SAVES", "1").env("XDG_CONFIG_HOME", dir.path()).output().unwrap();
            assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stdout));
            let text = std::fs::read_to_string(config.join("settings")).unwrap();
            assert!(text.contains("format=oklch\n") && text.contains("ai_tools=false\n") && text.contains("ai_tools_off=color_convert\n"), "{text}");
            return;
        }
        let mut s = Settings::load();
        assert!(s.ai.on && !s.ai.ask && !s.ai.allows("color_pick_color"));
        s.ai.on = false;
        s.ai.ask = true;
        s.ai.set("color_pick_color", true);
        s.ai.set("color_convert", false);
        s.save();
        assert_eq!(Settings::load().ai, s.ai);
        assert_eq!(rivet_tools::Switches::load(Settings::PROGRAM), s.ai, "what the tool server reads");
    }
}
