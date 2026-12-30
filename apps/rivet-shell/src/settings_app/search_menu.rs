//! A dropdown for long lists, with a field at its top that narrows them.

use eframe::egui;
use rivet_i18n::t;

/// The matches of every word typed, in the name or the key.
fn matches(filter: &str, key: &str, name: &str) -> bool {
    let (key, name) = (key.to_lowercase().replace('_', " "), name.to_lowercase());
    filter.to_lowercase().split_whitespace().all(|w| name.contains(w) || key.contains(w))
}

/// `items` are (key, name). Gives the key picked, when one is.
pub(super) fn search_menu(ui: &mut egui::Ui, salt: &str, label: &str, shown: &str, items: &[(String, String)], chosen: &str) -> Option<String> {
    let mut picked = None;
    let filter_id = egui::Id::unique(("search-menu", salt));
    egui::ComboBox::from_id_salt(salt)
        .selected_text(shown)
        .width(320.0)
        .height(360.0)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show_ui(ui, |ui| {
            let mut filter: String = ui.data(|d| d.get_temp(filter_id)).unwrap_or_default();
            ui.add(egui::TextEdit::singleline(&mut filter).hint_text(t!("set-search-menu-search")).desired_width(f32::INFINITY)).accessible_name(t!("set-search-menu-search"));
            let found: Vec<&(String, String)> = items.iter().filter(|(k, n)| matches(&filter, k, n)).collect();
            if found.is_empty() {
                super::hint(ui, t!("set-search-menu-nothing-matches"));
            }
            for (key, name) in found {
                if ui.selectable_label(key == chosen, name).clicked() {
                    picked = Some(key.clone());
                    filter.clear();
                    ui.close();
                }
            }
            ui.data_mut(|d| d.insert_temp(filter_id, filter));
        })
        .response
        .accessible_name(label);
    picked
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_word_is_looked_for() {
        assert!(super::matches("new york", "America/New_York", "America/New York"));
        assert!(super::matches("ger aus", "de_AT.UTF-8", "German (Austria)"));
        assert!(!super::matches("paris", "America/New_York", "America/New York"));
    }
}
