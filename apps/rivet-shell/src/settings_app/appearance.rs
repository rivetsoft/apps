//! The Appearance page's parts: its cards in groups, named under the page in the sidebar, and
//! what a deep link (`RIVET_SHELL_PAGE=Appearance/Icons`) goes to.

use rivet_i18n::t;

use super::search;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub(super) enum Part {
    #[default]
    Style,
    Text,
    Icons,
    Cursor,
    Panels,
    Motion,
    Windows,
}

impl Part {
    pub(super) const ALL: [Part; 7] = [Part::Style, Part::Text, Part::Icons, Part::Cursor, Part::Panels, Part::Motion, Part::Windows];

    /// Its name in English, which a deep link names it by: a card's title when it holds one.
    fn english(self) -> &'static str {
        match self {
            Part::Style => "Style and colors",
            Part::Text => "Text",
            Part::Icons => "Icons",
            Part::Cursor => "Cursor",
            Part::Panels => "Panels and dock",
            Part::Motion => "Light and motion",
            Part::Windows => "Windows",
        }
    }

    pub(super) fn label(self) -> String {
        match self {
            Part::Style => t!("settings-appearance-style-and-colors").to_string(),
            Part::Windows => t!("settings-appearance-windows").to_string(),
            p => search::section_words(p.english()),
        }
    }

    /// The cards it shows, by their English titles.
    pub(super) fn cards(self) -> &'static [&'static str] {
        match self {
            Part::Style => &["Style", "Colors", "Color use"],
            Part::Text => &["Text"],
            Part::Icons => &["Icons", "Dynamic icons"],
            Part::Cursor => &["Cursor"],
            Part::Panels => &["Panels and dock", "Borders"],
            Part::Motion => &["Light and motion"],
            Part::Windows => &["Title bars", "Window Look"],
        }
    }

    /// The part a card is in.
    pub(super) fn of(card: &str) -> Option<Part> {
        Part::ALL.into_iter().find(|p| p.cards().contains(&card))
    }

    /// The part a deep link names, by its English name or a card's title.
    pub(super) fn named(name: &str) -> Option<Part> {
        let name = name.trim();
        Part::ALL.into_iter().find(|p| p.english().eq_ignore_ascii_case(name)).or_else(|| Part::ALL.into_iter().find(|p| p.cards().iter().any(|c| c.eq_ignore_ascii_case(name))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings_app::Page;

    #[test]
    fn every_card_has_a_part() {
        // Each card a search finds on the page is in one part, so picking it shows that part.
        for en in search::INDEX.iter().filter(|e| e.page == Page::Appearance) {
            assert!(Part::of(en.section).is_some(), "{} is in no part", en.section);
        }
        let mut cards: Vec<&str> = Part::ALL.iter().flat_map(|p| p.cards().iter().copied()).collect();
        let n = cards.len();
        cards.sort();
        cards.dedup();
        assert_eq!(cards.len(), n, "a card is in two parts");
    }

    #[test]
    fn named() {
        assert_eq!(Part::named("icons"), Some(Part::Icons));
        assert_eq!(Part::named("Style and colors"), Some(Part::Style));
        assert_eq!(Part::named("Window Look"), Some(Part::Windows));
        assert_eq!(Part::named("Title bars"), Some(Part::Windows));
        assert_eq!(Part::named("Borders"), Some(Part::Panels));
        assert_eq!(Part::named("nope"), None);
    }
}
