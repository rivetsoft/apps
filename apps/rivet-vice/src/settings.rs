//! Rivet Vice's settings: `key=value` lines in `~/.config/rivet-vice/settings`, read and written
//! by `rivet_xdg::settings`, which keeps the keys this version doesn't know. The look
//! (`rivet_look::live::Appearance`) is kept under the keys every app uses.

use rivet_look::live::Appearance;

#[derive(Clone, Debug, PartialEq, rivet_app::Settings)]
#[settings(program = "rivet-vice", words)]
pub struct Settings {
    #[look]
    pub look: Appearance,
    /// The in-window menu bar; off by default, so the toolbar's menu button holds the menus.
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
