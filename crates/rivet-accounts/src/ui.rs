//! The accounts interface every Rivet app shares, drawn with `rivet-look`: the account setup an
//! app shows when it adds an account (`setup`), and the Online Accounts page Rivet Manager's settings
//! and Rivet Shell's Settings show (`page`). Both read and write the one store (`crate::store`),
//! so an account added in one is there in the others.

pub mod page;
pub mod setup;

pub use page::Page;
pub use setup::{Picked, Setup};

pub use crate::DOCS;

use rivet_i18n::t;

/// A hint line: small, in the weak text color, wrapping.
pub(crate) fn hint(ui: &mut egui::Ui, text: &str) {
    let weak = ui.visuals().weak_text_color();
    ui.add(egui::Label::new(egui::RichText::new(text).color(weak).size(12.5 * rivet_look::fonts::scale())).wrap());
}

/// A link that opens in the browser, as a small text button.
pub(crate) fn link(ui: &mut egui::Ui, text: &str, url: &str) {
    let color = ui.visuals().hyperlink_color;
    let r = ui.add(egui::Label::new(egui::RichText::new(text).color(color).size(12.5 * rivet_look::fonts::scale())).sense(egui::Sense::click())).on_hover_cursor(egui::CursorIcon::PointingHand);
    if r.clicked() {
        let _ = rivet_xdg::launch::open_url(url);
    }
}

/// A problem line, in the danger color.
pub(crate) fn problem(ui: &mut egui::Ui, text: &str) {
    let c = rivet_look::theme::status(ui.ctx()).danger;
    ui.add(egui::Label::new(egui::RichText::new(text).color(c).size(12.5 * rivet_look::fonts::scale())).wrap());
}

/// The apps that use an account, as a sentence part: "Mail and Calendar".
pub fn app_names(apps: &[crate::Service]) -> String {
    let names: Vec<&str> = apps.iter().map(|s| short_name(*s)).collect();
    match names.as_slice() {
        [] => String::new(),
        [one] => one.to_string(),
        [rest @ .., last] => t!("apps-list", rest = rest.join(", "), last = *last),
    }
}

/// An app's name without "Rivet".
pub fn short_name(s: crate::Service) -> &'static str {
    match s {
        crate::Service::Mail => t!("app-mail"),
        crate::Service::Calendar => t!("app-calendar"),
        crate::Service::Contacts => t!("app-contacts"),
        crate::Service::Rivets => "Riveting",
    }
}

#[cfg(test)]
mod tests {
    use crate::Service;

    #[test]
    fn apps_are_named_as_a_sentence() {
        assert_eq!(super::app_names(&[]), "");
        assert_eq!(super::app_names(&[Service::Mail]), "Mail");
        assert_eq!(super::app_names(&[Service::Mail, Service::Calendar, Service::Contacts]), "Mail, Calendar and Contacts");
    }

    #[test]
    fn every_language_has_the_words() {
        assert_eq!(crate::I18N.problems(), Vec::<String>::new());
    }
}
