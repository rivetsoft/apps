//! Choosing a font: a button showing the family in use, opening a list of the installed
//! ones to search, each name written in the interface's font.

use eframe::egui;

use std::sync::OnceLock;

/// The installed families, found once (fontconfig's `fc-list`).
fn families() -> &'static [String] {
    static ALL: OnceLock<Vec<String>> = OnceLock::new();
    ALL.get_or_init(rivet_look::fonts::families)
}

/// The family the desktop's own font is in, for the "like the desktop" entry.
pub fn desktop_name() -> String {
    static NAME: OnceLock<String> = OnceLock::new();
    NAME.get_or_init(|| rivet_look::fonts::resolve("").map(|(f, _)| f).unwrap_or_else(|| "Sans".into())).clone()
}

/// `value` is a family's name, or empty for `follow` (what an empty choice is called here,
/// e.g. "Like Appearance (Inter)"). True when it changed.
pub fn font_pick(ui: &mut egui::Ui, id: &str, value: &mut String, follow: &str) -> bool {
    let query_id = ui.make_persistent_id((id, "query"));
    let mut query: String = ui.data_mut(|d| d.get_temp(query_id)).unwrap_or_default();
    let changed = rivet_look::widgets::font_picker(ui, id, value, families(), &mut query, follow);
    ui.data_mut(|d| d.insert_temp(query_id, query));
    changed
}

/// What an empty choice is called where it follows Appearance's font.
pub fn like_appearance(base: &str) -> String {
    rivet_i18n::t!("set-font-pick-like-appearance", name = if base.is_empty() { desktop_name() } else { base.to_string() })
}
