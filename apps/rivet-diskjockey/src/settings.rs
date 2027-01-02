//! Rivet Disk Jockey's settings: `key=value` lines in `~/.config/rivet-diskjockey/settings`, read and written
//! by `rivet_xdg::settings`. The look (`rivet_look::live::Appearance`) is kept under the keys every
//! app uses, and the keys the person changed as `keys.ID=` lines. To add a setting: a field here
//! with its key (`rivet_app::Settings`).

use rivet_look::live::Appearance;

#[derive(Clone, Debug, PartialEq, rivet_app::Settings)]
#[settings(program = "rivet-diskjockey", words)]
pub struct Settings {
    #[look]
    pub look: Appearance,
    #[key("show_sidebar", default = true)]
    pub show_sidebar: bool,
    /// Read the drive back after writing an image, and compare.
    #[key("verify", default = true)]
    pub verify: bool,
    /// What AI assistants may use, on the AI Tools page.
    #[ai]
    pub ai: rivet_tools::Switches,
    /// Each action's keys, the person's changes kept as `keys.ID=` lines.
    #[keys(crate::keys::ALL)]
    pub keys: rivet_look::keys::Keymap,
    /// The file as it was read, so keys this version doesn't know are written back unchanged.
    #[file]
    file: rivet_app::settings::File,
}
