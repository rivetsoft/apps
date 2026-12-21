//! The icons a group can wear: emoji, each with the words it is found by. The group's heading,
//! the start page and the shell show the emoji itself, so any character works in the file; this
//! is the set Add Group and Edit Group offer, drawn from older emoji that the usual
//! black-and-white fonts (DejaVu, Noto Sans Symbols 2) carry, as egui draws no color ones.

use eframe::egui::{self, Align2, Sense, Stroke, StrokeKind, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::fonts::ui_font;
use rivet_look::palette::mix;
use rivet_look::theme::{r_button, r_sm};

pub const SET: &[(&str, &str)] = &[
    ("☀", "sun daily morning"),
    ("🌙", "moon night evening"),
    ("⭐", "star favorite"),
    ("❤", "heart love"),
    ("🔥", "fire hot trending"),
    ("💡", "idea light bulb"),
    ("📌", "pin pinned"),
    ("🔖", "bookmark"),
    ("🏷", "tag label"),
    ("🔗", "link chain"),
    ("🌐", "web globe internet"),
    ("🏠", "home house"),
    ("💼", "work briefcase job"),
    ("🔧", "wrench tools fix work"),
    ("🛠", "tools build"),
    ("⚙", "gear settings admin"),
    ("💻", "laptop computer code projects"),
    ("🖥", "desktop computer screen"),
    ("📱", "phone mobile"),
    ("🐞", "bug issues tickets"),
    ("🚀", "rocket launch deploy"),
    ("📡", "antenna signal feeds"),
    ("🎯", "target goals focus"),
    ("⚗", "lab flask science chemistry"),
    ("🔬", "microscope research science"),
    ("📦", "package box shipping crates"),
    ("🔒", "lock security private"),
    ("🔍", "search find"),
    ("📁", "folder files"),
    ("📋", "clipboard lists tasks"),
    ("📝", "notes memo write"),
    ("✏", "pencil write edit"),
    ("📚", "books reading library"),
    ("🎓", "school study education"),
    ("📰", "news newspaper"),
    ("📧", "mail email"),
    ("💬", "chat messages talk"),
    ("👥", "people team social"),
    ("📅", "calendar dates events"),
    ("📈", "chart growth stats"),
    ("💰", "money finance"),
    ("🏦", "bank finance"),
    ("🛍", "shopping bags store"),
    ("🎁", "gift presents"),
    ("🎉", "party celebrate"),
    ("🎨", "art design paint"),
    ("📷", "camera photos"),
    ("🎬", "film movies watch video"),
    ("📺", "tv television watch"),
    ("🎵", "music note listen"),
    ("🎧", "headphones music podcasts listen"),
    ("🎮", "games gaming"),
    ("🎲", "dice games fun"),
    ("🃏", "cards playing games"),
    ("⚽", "sports football soccer"),
    ("🏃", "running fitness sports"),
    ("🍳", "cooking recipes food"),
    ("☕", "coffee break"),
    ("🌱", "plant garden growth"),
    ("🐾", "pets animals paws"),
    ("✈", "plane travel flights"),
    ("🏖", "beach vacation trip"),
    ("🗺", "map travel places"),
    ("🚗", "car driving"),
    ("🏥", "hospital health"),
    ("💊", "pill health medicine"),
    ("☁", "cloud weather"),
    ("⚡", "lightning power fast"),
];

/// The set's icons whose words or emoji match `query` (all of them when it's empty).
pub fn matching(query: &str) -> Vec<&'static (&'static str, &'static str)> {
    let q = query.trim().to_lowercase();
    SET.iter().filter(|(icon, words)| q.is_empty() || words.split(' ').any(|w| w.starts_with(&q)) || *icon == q).collect()
}

/// The button that shows the group's icon (a faint bookmark when it has none) and opens the set.
pub fn button(ui: &mut egui::Ui, icon: &str, open: bool) -> egui::Response {
    let v = ui.visuals().clone();
    let h = ui.spacing().interact_size.y.max(30.0);
    let (r, resp) = ui.allocate_exact_size(Vec2::new(h + 6.0, h), Sense::click());
    let edge = if open {
        v.selection.bg_fill
    } else if resp.hovered() {
        v.widgets.hovered.bg_stroke.color
    } else {
        v.widgets.inactive.bg_stroke.color
    };
    ui.painter().rect(r, r_button(), v.extreme_bg_color, Stroke::new(1.0, edge), StrokeKind::Inside);
    let (text, color) = if icon.is_empty() { ("🔖", v.weak_text_color()) } else { (icon, v.strong_text_color()) };
    ui.painter().text(r.center(), Align2::CENTER_CENTER, text, ui_font(17.0), color);
    resp.role(Role::Button, "Group Icon").on_hover_text("Choose an icon")
}

/// What happened in the icons this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Out {
    Nothing,
    /// One was picked: a click, or Return in the search field for the first match.
    Picked,
    /// Esc in the search field with nothing typed.
    Close,
}

/// The id of the icons' search field.
pub fn search_id() -> egui::Id {
    egui::Id::unique("bookmarks-group-icons")
}

/// The set as a grid under a search field, with No Icon first; a pick sets `icon`.
pub fn grid(ui: &mut egui::Ui, query: &mut String, icon: &mut String, focus: bool) -> Out {
    let v = ui.visuals().clone();
    let search = rivet_look::search::SearchBox::new(query, "bookmarks-group-icons", "Search icons").size(30.0, 13.5).focus(focus).results(true, false).show(ui);
    let found = matching(query);
    match search.key {
        Some(rivet_look::search::SearchKey::Enter) => {
            if let Some((first, _)) = found.first() {
                *icon = first.to_string();
                return Out::Picked;
            }
        }
        Some(rivet_look::search::SearchKey::Close) => return Out::Close,
        _ => {}
    }
    let cell = 36.0;
    let cols = ((ui.available_width() + 4.0) / (cell + 4.0)).floor().max(1.0) as usize;
    let mut out = Out::Nothing;
    egui::ScrollArea::vertical().max_height(4.0 * (cell + 4.0)).auto_shrink([false, true]).show(ui, |ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(4.0);
        let mut cells: Vec<(&str, &str)> = Vec::new();
        if query.trim().is_empty() {
            cells.push(("", "No Icon"));
        }
        cells.extend(found.iter().map(|(i, w)| (*i, w.split(' ').next().unwrap_or(""))));
        if cells.is_empty() {
            ui.label(egui::RichText::new("No icons match").color(v.weak_text_color()));
            return;
        }
        for row in cells.chunks(cols) {
            ui.horizontal(|ui| {
                for (glyph, name) in row {
                    let (r, resp) = ui.allocate_exact_size(Vec2::splat(cell), Sense::click());
                    let chosen = *icon == *glyph;
                    let fill = if chosen {
                        mix(v.extreme_bg_color, v.selection.bg_fill, 0.45)
                    } else if resp.hovered() {
                        v.widgets.hovered.weak_bg_fill
                    } else {
                        v.extreme_bg_color
                    };
                    ui.painter().rect(r, r_sm(), fill, Stroke::new(1.0, if chosen { v.selection.bg_fill } else { mix(v.extreme_bg_color, v.text_color(), 0.08) }), StrokeKind::Inside);
                    if glyph.is_empty() {
                        let c = r.center();
                        let s = Stroke::new(1.5, v.weak_text_color());
                        ui.painter().circle_stroke(c, 8.0, s);
                        ui.painter().line_segment([c + Vec2::new(-5.5, 5.5), c + Vec2::new(5.5, -5.5)], s);
                    } else {
                        ui.painter().text(r.center(), Align2::CENTER_CENTER, *glyph, ui_font(18.0), v.strong_text_color());
                    }
                    let label = if glyph.is_empty() { "No Icon".to_string() } else { title(name) };
                    let resp = resp.role(Role::Button, label.as_str()).selected(chosen).on_hover_text(label);
                    if resp.clicked() {
                        *icon = glyph.to_string();
                        out = Out::Picked;
                    }
                }
            });
        }
    });
    out
}

/// An icon's name, for its tooltip and a screen reader: what it shows, from its first word.
fn title(word: &str) -> String {
    match word {
        "idea" => "Light Bulb".into(),
        "work" => "Briefcase".into(),
        "web" => "Globe".into(),
        "lab" => "Flask".into(),
        "tv" => "TV".into(),
        "news" => "Newspaper".into(),
        "cards" => "Playing Cards".into(),
        "pets" => "Paw Print".into(),
        _ => capitalized(word),
    }
}

fn capitalized(word: &str) -> String {
    let mut c = word.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn searching_finds_icons_by_their_words() {
        assert_eq!(matching("").len(), SET.len());
        assert_eq!(matching("trav").iter().map(|(i, _)| *i).collect::<Vec<_>>(), ["✈", "🗺"]);
        assert_eq!(matching("🎨").len(), 1);
        assert!(matching("zzz").is_empty());
        assert!(matching("art").iter().all(|(i, _)| *i == "🎨"));
    }

    #[test]
    fn icons_are_named_for_what_they_show() {
        assert_eq!(title("work"), "Briefcase");
        assert_eq!(title("tv"), "TV");
        assert_eq!(title("coffee"), "Coffee");
        assert_eq!(matching("work").first().map(|(i, _)| *i), Some("💼"));
        assert_eq!(matching("flask").first().map(|(i, _)| *i), Some("⚗"));
    }

    #[test]
    fn every_icon_is_listed_once() {
        let mut seen = std::collections::HashSet::new();
        assert!(SET.iter().all(|(i, _)| seen.insert(*i)));
    }

    /// Emoji from Unicode 9 on (U+1F6D1 and up, U+1F900 and up) are in no black-and-white font.
    #[test]
    fn every_icon_is_an_older_emoji() {
        for (icon, words) in SET {
            let c = icon.chars().next().unwrap() as u32;
            assert!(c < 0x1F6D1 || (0x1F6E0..0x1F6F4).contains(&c), "{words}");
        }
    }
}
