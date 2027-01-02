//! The Settings window's sidebar: the pages in groups, each with a symbol drawn in the accent
//! colour (in the text's colour on the chosen page), and the line under a page's title.

use eframe::egui::{self, Color32, Pos2, Rect, Sense, Vec2};
use rivet_i18n::t;
use rivet_look::a11y::{Access, Role};
use rivet_look::icons::IconTheme;
use rivet_look::ink::{self, Halftone, Sticker};
use rivet_look::{fonts, palette, theme::r_md};

use super::search;

use super::Page;

/// The pages under a small heading each; About sits apart at the end.
pub(super) const GROUPS: &[(&str, &[Page])] = &[
    ("Account", &[Page::User, Page::Accounts, Page::Passwords]),
    ("Look", &[Page::Wallpaper, Page::Appearance, Page::Applications]),
    ("Desktop", &[Page::Panel, Page::Dock, Page::Desktop, Page::Widgets, Page::Launcher, Page::Notifications, Page::Clipboard]),
    ("Input", &[Page::Keyboard, Page::Mouse, Page::Touchpad, Page::PenTouch]),
    ("Connections", &[Page::Network, Page::Bluetooth, Page::Vpn]),
    ("System", &[Page::Displays, Page::Sound, Page::Printers, Page::Accessibility, Page::DateTime, Page::Region, Page::DefaultApps, Page::Privacy, Page::Startup, Page::Idle, Page::LoginScreen, Page::Updates]),
    ("Rivetsoft", &[Page::BurrowBubble, Page::Profiles, Page::Plugins, Page::Tools, Page::Softcore]),
    ("", &[Page::About]),
];

/// What a page is for, under its title.
pub(super) fn about(page: Page) -> &'static str {
    match page {
        Page::User => t!("set-nav-your-picture-and-the-place-the-weather-is-for"),
        Page::Accounts => t!("set-nav-accounts-every-rivet-app-can-use"),
        Page::Passwords => t!("set-nav-saved-passwords-and-when-they-lock"),
        Page::BurrowBubble => t!("set-nav-your-own-server-and-what-the-apps-sync-with-it"),
        Page::Profiles => t!("set-nav-your-setup-as-a-profile-export-it-import-one-or"),
        Page::Wallpaper => t!("set-nav-the-desktop-picture-and-how-a-new-one-appears"),
        Page::Appearance => t!("set-nav-colors-text-and-the-look-of-panels-and-windows"),
        Page::Applications => t!("set-nav-other-apps-that-take-the-themes-colors"),
        Page::Network => t!("set-nav-wired-connections-and-wi-fi-networks-to-join-or"),
        Page::Bluetooth => t!("set-nav-devices-to-pair-connect-and-forget"),
        Page::Vpn => t!("set-nav-vpn-connections-tailscale-and-zerotier"),
        Page::Sound => t!("set-nav-where-sound-plays-and-records-and-how-loud-each"),
        Page::Printers => t!("set-nav-printers-their-queues-and-adding-one"),
        Page::Panel => t!("set-nav-the-bars-along-the-screens-edges-and-the-items-o"),
        Page::Dock => t!("set-nav-pinned-and-open-apps-along-the-bottom"),
        Page::Widgets => t!("set-nav-widgets-on-the-desktop"),
        Page::Desktop => t!("set-nav-the-overview-and-the-hud"),
        Page::Launcher => t!("set-nav-how-the-launcher-looks-and-what-it-answers-as-yo"),
        Page::Notifications => t!("set-nav-notifications-on-screen-volume-and-brightness-an"),
        Page::Displays => t!("set-nav-resolution-scale-rotation-and-arrangement-of-eac"),
        Page::Accessibility => t!("set-nav-contrast-text-size-and-motion"),
        Page::Keyboard => t!("set-nav-layouts-typing-and-input-methods"),
        Page::Mouse => t!("set-nav-pointer-buttons-and-scrolling"),
        Page::Touchpad => t!("set-nav-taps-scrolling-and-gestures"),
        Page::PenTouch => t!("set-nav-which-screen-pens-and-touch-work-on"),
        Page::DateTime => t!("set-nav-the-clock-and-time-zone"),
        Page::Region => t!("set-nav-language-and-formats"),
        Page::Idle => t!("set-nav-what-happens-when-the-computer-is-idle-and-the-l"),
        Page::Clipboard => t!("set-nav-what-you-copied-lately-to-copy-again"),
        Page::DefaultApps => t!("set-nav-the-apps-that-open-links-folders-and-each-kind-o"),
        Page::Updates => t!("set-nav-how-updates-arrive-and-which-versions-you-get"),
        Page::LoginScreen => t!("set-nav-what-you-see-before-you-sign-in"),
        Page::Privacy => t!("set-nav-what-apps-may-do-and-the-apps-they-added"),
        Page::Startup => t!("set-nav-apps-that-open-when-you-sign-in"),
        Page::Plugins => t!("set-nav-plugins-that-add-to-the-shell-and-commands-that"),
        Page::Tools => t!("prefs-tools-about"),
        Page::Softcore => t!("set-nav-the-compositors-windows-columns-keyboard-pointer"),
        Page::About => "",
    }
}

/// The heading of the group a page is in; About's is none, as it sits apart.
pub(super) fn group(page: Page) -> &'static str {
    GROUPS.iter().find(|(_, pages)| pages.contains(&page)).map(|(name, _)| words(name)).unwrap_or("")
}

/// A group's heading in the person's language (`nav-SLUG`); Rivetsoft's stays as it is.
fn words(name: &'static str) -> &'static str {
    if name.is_empty() || name == "Rivetsoft" { name } else { crate::word(&format!("nav-{}", rivet_i18n::slug(name)), name) }
}

/// The cards a page drew in a frame, and where, for the sidebar to name them under the page in
/// the next.
#[derive(Clone)]
struct Seen {
    page: Page,
    view: Rect,
    /// Each card's English title (which a jump goes by), its words, and where it was.
    cards: Vec<(String, String, Rect)>,
}

fn seen_id() -> egui::Id {
    egui::Id::unique("shell-settings-seen")
}

/// Before `page` draws its cards in `ui`, the page's scrolling area.
pub(super) fn begin(ui: &egui::Ui, page: Page) {
    let view = ui.clip_rect();
    ui.ctx().data_mut(|d| d.insert_temp(seen_id(), Seen { page, view, cards: Vec::new() }));
}

/// After a card titled `title` (shown as `words`) is drawn at `r`.
pub(super) fn seen(ui: &egui::Ui, title: &str, words: &str, r: Rect) {
    ui.ctx().data_mut(|d| {
        if let Some(mut s) = d.get_temp::<Seen>(seen_id()) {
            s.cards.push((title.to_string(), words.to_string(), r));
            d.insert_temp(seen_id(), s);
        }
    });
}

/// The open page's sections for the sidebar: their names, the card each goes to, and the one
/// in view (`pinned`, the card last picked there, until the page is scrolled).
pub(super) struct Sections {
    pub names: Vec<String>,
    pub targets: Vec<String>,
    pub on: Option<usize>,
}

pub(super) fn sections(ctx: &egui::Context, page: Page, pinned: Option<&str>) -> Option<Sections> {
    let s: Seen = ctx.data(|d| d.get_temp(seen_id()))?;
    if s.page != page || s.cards.len() < 2 {
        return None;
    }
    // The card in view: the last whose top is in the top quarter of the page or above it; at
    // the very end of a scrolled page, the last.
    let line = s.view.top() + s.view.height() * 0.25;
    let mut at = s.cards.iter().rposition(|c| c.2.top() <= line).unwrap_or(0);
    let scrolled = s.cards[0].2.top() < s.view.top() - 1.0;
    if scrolled && s.cards.last().is_some_and(|c| c.2.bottom() <= s.view.bottom() + 1.0) {
        at = s.cards.len() - 1;
    }
    if let Some(p) = pinned.and_then(|p| s.cards.iter().position(|c| c.0 == p)) {
        at = p;
    }
    // Appearance names its parts, each going to its first card.
    if page == Page::Appearance {
        let mut out = Sections { names: Vec::new(), targets: Vec::new(), on: None };
        let mut parts: Vec<super::appearance::Part> = Vec::new();
        for (i, (title, ..)) in s.cards.iter().enumerate() {
            let Some(part) = super::appearance::Part::of(title) else { continue };
            if !parts.contains(&part) {
                parts.push(part);
                out.names.push(part.label());
                out.targets.push(title.clone());
            }
            if i == at {
                out.on = parts.iter().position(|p| *p == part);
            }
        }
        return Some(out);
    }
    Some(Sections { names: s.cards.iter().map(|c| c.1.clone()).collect(), targets: s.cards.iter().map(|c| c.0.clone()).collect(), on: Some(at) })
}

/// The sidebar's layout, for the keyboard to be put on a page in it.
pub(super) fn layout_id() -> egui::Id {
    egui::Id::unique("shell-settings-pages")
}

/// A page's name in Rivet's own icon set, which gives its symbol in the Retro style.
pub(super) fn icon_name(page: Page) -> &'static str {
    match page {
        Page::User => "avatar-default-symbolic",
        Page::Accounts => "rivet-accounts-symbolic",
        Page::Passwords => "dialog-password-symbolic",
        Page::BurrowBubble => "rivet-burrow-bubble-symbolic",
        Page::Profiles => "rivet-archive-symbolic",
        Page::Wallpaper => "preferences-desktop-wallpaper-symbolic",
        Page::Appearance => "preferences-desktop-appearance-symbolic",
        Page::Applications => "preferences-desktop-theme-symbolic",
        Page::Network => "network-wireless-symbolic",
        Page::Bluetooth => "bluetooth-symbolic",
        Page::Vpn => "network-vpn-symbolic",
        Page::Sound => "audio-volume-high-symbolic",
        Page::Printers => "printer-symbolic",
        Page::Panel => "rivet-panel-symbolic",
        Page::Dock => "rivet-dock-symbolic",
        Page::Widgets => "rivet-widgets-symbolic",
        Page::Desktop => "rivet-overview-symbolic",
        Page::Launcher => "rivet-launcher-symbolic",
        Page::Notifications => "preferences-system-notifications-symbolic",
        Page::Displays => "video-display-symbolic",
        Page::Accessibility => "preferences-desktop-accessibility-symbolic",
        Page::Keyboard => "rivet-keyboard-symbolic",
        Page::Mouse => "rivet-mouse-symbolic",
        Page::Touchpad => "rivet-touchpad-symbolic",
        Page::PenTouch => "rivet-stylus-symbolic",
        Page::DateTime => "alarm-symbolic",
        Page::Region => "network-workgroup-symbolic",
        Page::Idle => "system-lock-screen-symbolic",
        Page::Clipboard => "edit-paste-symbolic",
        Page::DefaultApps => "preferences-desktop-default-applications-symbolic",
        Page::Privacy => "rivet-privacy-symbolic",
        Page::Plugins => "application-x-addon-symbolic",
        Page::Tools => "rivet-chat-symbolic",
        Page::Startup => "rivet-live-symbolic",
        Page::LoginScreen => "rivet-sign-in-symbolic",
        Page::Updates => "rivet-update-symbolic",
        Page::Softcore => "rivet-softcore-symbolic",
        Page::About => "help-about-symbolic",
    }
}

/// A page's tile in Modern's sidebar: the accent's hue turned a sixth of the way round for each
/// group, so a group's pages share a color and the next group has its own, and a few degrees
/// more for each page in it, so neighbors differ. As vivid as the accent allows and dark enough
/// for a white symbol (3 to 1). About is a gray of the accent.
pub(super) fn tile_color(accent: Color32, page: Page) -> Color32 {
    use egui::ecolor::HsvaGamma;
    let a = HsvaGamma::from(accent);
    let at = GROUPS.iter().enumerate().find_map(|(g, (name, pages))| pages.iter().position(|p| *p == page).map(|i| (g, i, pages.len(), name.is_empty())));
    let (g, i, n, apart) = at.unwrap_or((0, 0, 1, true));
    let h = a.h + g as f32 / 6.0 + (i as f32 - (n as f32 - 1.0) / 2.0) * 0.022;
    let s = if apart { a.s.min(0.12) } else { a.s.clamp(0.62, 0.85) };
    let mut v = a.v.clamp(0.6, 0.82);
    loop {
        let c = Color32::from(HsvaGamma { h: h.rem_euclid(1.0), s, v, a: 1.0 });
        if rivet_look::theme::contrast(Color32::WHITE, c) >= 3.0 || v <= 0.2 {
            return c;
        }
        v -= 0.03;
    }
}

/// A page's symbol from Rivet's own icon set, `size` points across around `c`.
pub(super) fn set_icon(p: &egui::Painter, icons: &mut IconTheme, page: Page, c: Pos2, size: f32, col: Color32) {
    let px = (size * p.ctx().pixels_per_point()).round() as u32;
    if let Some(t) = icons.symbolic(p.ctx(), icon_name(page), px) {
        rivet_look::theme::paint_tex(p, &t, Rect::from_center_size(c, Vec2::splat(size)), col);
    }
}

/// A tile's name, centered on `c`: on two lines when it's wider than `room`, and a little
/// smaller when one word alone is.
fn tile_name(p: &egui::Painter, c: Pos2, name: &str, mut font: egui::FontId, col: Color32, room: f32) {
    let wide = |s: &str, font: &egui::FontId| p.layout_no_wrap(s.to_string(), font.clone(), col).size().x;
    let longest = name.split_whitespace().map(|w| wide(w, &font)).fold(0.0, f32::max);
    if longest > room {
        font.size *= room / longest;
    }
    if wide(name, &font) <= room {
        p.text(c, egui::Align2::CENTER_CENTER, name, font, col);
        return;
    }
    let mut job = egui::text::LayoutJob::simple(name.to_string(), font, col, room);
    job.halign = egui::Align::Center;
    let g = p.layout_job(job);
    p.galley(Pos2::new(c.x, c.y - g.size().y / 2.0), g, col);
}

/// The overview: a search field over every page as a symbol and its name, group by group.
/// In Retro, the website's look: the field on a halftone sticker, the groups' names on tags and
/// each page a sticker in one of the wallpaper's colors. Gives the page pressed.
pub(super) fn overview(ui: &mut egui::Ui, query: &mut String, accent: Color32, icons: &mut IconTheme) -> Option<Page> {
    // A tile grows with the text size, so a name keeps its one or two lines under the symbol.
    let scale = fonts::scale();
    let tile = Vec2::new(112.0 * scale, 98.0 + 50.0 * (scale - 1.0));
    let v = ui.visuals().clone();
    let retro = rivet_look::style::retro(ui.ctx());
    let drawn = rivet_look::style::drawn(ui.ctx());
    let (edge, shade) = (rivet_look::theme::retro_strong(&v), rivet_look::theme::retro_ink(&v));
    let mut picked = None;
    egui::ScrollArea::vertical().id_salt("shell-overview").auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        // As many tiles across as fit, up to six, in a column down the middle of the window.
        let across = (((ui.available_width() - 48.0) / tile.x).floor() as usize).clamp(2, 6);
        let wide = across as f32 * tile.x;
        let left = ui.max_rect().left() + ((ui.available_width() - wide) / 2.0).max(0.0);
        // In a narrow window the heading would run under the Simple and Advanced switch at the
        // top right, so it starts below it.
        let below_switch = if left + wide > ui.max_rect().right() - super::VIEW_W * rivet_look::fonts::scale() - 32.0 { 44.0 } else { 0.0 };
        if retro {
            ui.add_space(24.0 + below_switch);
            let (band, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 132.0), Sense::hover());
            let hero = Rect::from_min_size(Pos2::new(left + 4.0, band.top()), Vec2::new(wide - 14.0, 120.0));
            let p = ui.painter();
            // Dots only on the right side, clear of the words and the field.
            let fill = drawn.bold(0);
            let dots = Halftone { dot: palette::mix(fill, ink::INK, 0.45), spacing: 11.0, from: -0.7, to: 1.0, toward: Vec2::new(1.0, 0.3) };
            ink::halftone_sticker(p, hero, &Sticker { fill, ink: edge, shadow: shade, radius: r_md() as f32, tilt: 0.0, lift: 6.0, line: 2.0 }, &dots);
            let on = rivet_look::theme::on(fill);
            p.text(Pos2::new(hero.left() + 22.0, hero.top() + 32.0), egui::Align2::LEFT_CENTER, t!("set-nav-settings"), ink::heavy(30.0), on);
            let tag = ink::mono(12.0);
            let ts = ink::tag_size(p, "Rivet Shell", tag.clone());
            ink::tag(p, Pos2::new(hero.right() - ts.x / 2.0 - 4.0, hero.top() + 2.0), "Rivet Shell", tag, drawn.bold(1), 3.0);
            let field = Rect::from_min_size(Pos2::new(hero.left() + 22.0, hero.bottom() - 50.0), Vec2::new((hero.width() - 44.0).min(340.0), 32.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(field), |ui| search::field(ui, query));
            ui.add_space(4.0);
        } else {
            ui.add_space(28.0 + below_switch);
            let (bar, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 32.0), Sense::hover());
            let field = Rect::from_center_size(bar.center(), Vec2::new(wide.min(340.0), 32.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(field), |ui| search::field(ui, query));
            ui.add_space(14.0);
        }
        // About has no group of its own in the sidebar; here it ends the last one.
        let mut groups: Vec<(&str, Vec<Page>)> = Vec::new();
        for (name, pages) in GROUPS {
            let shown = pages.iter().copied().filter(|p| p.shown());
            match groups.last_mut() {
                Some(last) if name.is_empty() => last.1.extend(shown),
                _ => groups.push((words(name), shown.collect())),
            }
        }
        let mut tiles: Vec<(Page, Rect, egui::Id)> = Vec::new();
        for (gi, (name, pages)) in groups.into_iter().enumerate() {
            // Each group's pages in one of the theme's colors, its name on a tag of the next.
            let color = drawn.bold(gi);
            if retro {
                let (head, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 44.0), Sense::hover());
                let font = ink::mono(12.0);
                let ts = ink::tag_size(ui.painter(), name, font.clone());
                ink::tag(ui.painter(), Pos2::new(left + 8.0 + ts.x / 2.0, head.bottom() - 16.0), name, font, drawn.bold(gi + 1), [-1.5, 1.0, -1.0, 1.5][gi % 4]);
            } else {
                let (head, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::hover());
                ui.painter().text(Pos2::new(left + 14.0, head.bottom() - 10.0), egui::Align2::LEFT_CENTER, name.to_uppercase(), fonts::ui_font(10.5), v.weak_text_color().gamma_multiply(0.8));
            }
            for row in pages.chunks(across) {
                let (line, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), tile.y), Sense::hover());
                for (i, page) in row.iter().enumerate() {
                    let r = Rect::from_min_size(Pos2::new(left + i as f32 * tile.x, line.top()), tile).shrink(3.0);
                    let id = ui.scope_id().with(("overview", *page as u8));
                    let resp = ui.interact(r, id, Sense::click()).role(Role::Button, page.label()).described(about(*page));
                    tiles.push((*page, r, id));
                    if retro {
                        // Lifted a little more under the pointer, as the website's cards are.
                        let hot = resp.hovered() || resp.has_focus();
                        let t = r.shrink(3.0).translate(if hot { Vec2::splat(-1.5) } else { Vec2::ZERO });
                        let dots = Halftone { dot: palette::mix(color, ink::INK, 0.32), spacing: 8.0, from: -0.3, to: 0.9, toward: Vec2::new(1.0, -1.0) };
                        ink::halftone_sticker(ui.painter(), t, &Sticker { fill: color, ink: edge, shadow: shade, radius: r_md() as f32, tilt: 0.0, lift: if hot { 6.0 } else { 4.0 }, line: 2.0 }, &dots);
                        let on = rivet_look::theme::on(color);
                        set_icon(ui.painter(), icons, *page, Pos2::new(t.center().x, t.top() + 32.0), 30.0, on);
                        tile_name(ui.painter(), Pos2::new(t.center().x, t.bottom() - 17.0 * scale), page.label(), ink::heavy(12.5), on, t.width());
                        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            picked = Some(*page);
                        }
                        continue;
                    }
                    if resp.hovered() || resp.has_focus() {
                        ui.painter().rect_filled(r, r_md(), rivet_look::list::hover_fill(&v, v.panel_fill));
                    }
                    // The page's line symbol in the accent, as in the sidebar; in Glass, in a bubble.
                    if rivet_look::style::glass(ui.ctx()) {
                        rivet_look::prefs::glass_bubble(ui.painter(), Pos2::new(r.center().x, r.top() + 36.0), 26.0, &v);
                    }
                    set_icon(ui.painter(), icons, *page, Pos2::new(r.center().x, r.top() + 36.0), 32.0, accent);
                    tile_name(ui.painter(), Pos2::new(r.center().x, r.bottom() - 16.0 * scale), page.label(), fonts::ui_font(12.5), v.text_color(), r.width());
                    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        picked = Some(*page);
                    }
                }
            }
        }
        ui.add_space(24.0);
        // The arrow keys go from tile to tile, to the nearest one that way; up from the top
        // row, the search field; down from the field (with nothing typed), the first tile.
        let focused = ui.memory(|m| m.focused());
        let dir = ui.input_mut(|i| {
            let k = |i: &mut egui::InputState, key| i.consume_key(egui::Modifiers::NONE, key);
            if k(i, egui::Key::ArrowLeft) {
                Some(Vec2::new(-1.0, 0.0))
            } else if k(i, egui::Key::ArrowRight) {
                Some(Vec2::new(1.0, 0.0))
            } else if k(i, egui::Key::ArrowUp) {
                Some(Vec2::new(0.0, -1.0))
            } else if k(i, egui::Key::ArrowDown) {
                Some(Vec2::new(0.0, 1.0))
            } else {
                None
            }
        });
        match (focused.and_then(|f| tiles.iter().find(|t| t.2 == f)), dir) {
            (Some(&(_, from, _)), Some(d)) => {
                let best = tiles
                    .iter()
                    .filter(|t| (t.1.center() - from.center()).dot(d) > 1.0)
                    // Straight that way first: what's off to the side counts for more.
                    .min_by_key(|t| {
                        let off = t.1.center() - from.center();
                        let along = off.dot(d).abs();
                        let across = (off - d * off.dot(d)).length();
                        (along + across * 3.0) as i32
                    });
                match best {
                    Some(t) => {
                        ui.memory_mut(|m| m.request_focus(t.2));
                        ui.scroll_to_rect(t.1, None);
                    }
                    None if d.y < 0.0 => ui.memory_mut(|m| m.request_focus(search::field_id())),
                    None => {}
                }
            }
            (None, Some(d)) if d.y > 0.0 && focused == Some(search::field_id()) && query.trim().is_empty() => {
                if let Some(t) = tiles.first() {
                    ui.memory_mut(|m| m.request_focus(t.2));
                }
            }
            _ => {}
        }
    });
    picked
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_look::icon::Icon;

    /// Every page's symbol (the overview's tiles, the sidebar) is one of Rivet's icon family,
    /// drawn with the line the family's renderer gives each size and style. A name that reaches
    /// no family icon falls back to the old built-in set, a heavier line than the other tiles.
    #[test]
    fn every_page_draws_a_family_icon() {
        let mut seen: Vec<(Icon, Page)> = Vec::new();
        for page in Page::ALL {
            let name = icon_name(page);
            let (key, _) = rivet_look::builtin_icons::lookup(name).unwrap_or_else(|| panic!("{page:?}: {name} is in no icon set"));
            let icon = Icon::for_key(key).unwrap_or_else(|| panic!("{page:?}: {name} ({key}) reaches no icon in crates/rivet-look/icons, so it draws the heavier built-in line"));
            assert_eq!(icon.source().matches(r##"<g fill="none" stroke="#000" stroke-width="2">"##).count(), 1, "{page:?}: {} has no single shared line layer", icon.name());
            if let Some((_, other)) = seen.iter().find(|(i, _)| *i == icon) {
                panic!("{page:?} and {other:?} both draw {}", icon.name());
            }
            seen.push((icon, page));
        }
    }

    /// Modern's sidebar tiles keep a white symbol readable whatever the accent, and a group's
    /// pages differ from each other and from the next group's.
    #[test]
    fn tiles_read_and_differ() {
        for accent in [Color32::from_rgb(0x35, 0x84, 0xe4), Color32::from_rgb(0xe0, 0x4f, 0x9a), Color32::from_rgb(0xf6, 0xd3, 0x2d), Color32::from_rgb(0x80, 0x80, 0x80), Color32::WHITE, Color32::BLACK] {
            let tiles: Vec<Color32> = Page::ALL.iter().map(|p| tile_color(accent, *p)).collect();
            for (p, c) in Page::ALL.iter().zip(&tiles) {
                assert!(rivet_look::theme::contrast(Color32::WHITE, *c) >= 3.0, "{p:?} on {accent:?}: {c:?}");
            }
            for (_, pages) in GROUPS {
                for w in pages.windows(2) {
                    assert_ne!(tile_color(accent, w[0]), tile_color(accent, w[1]), "{:?} and {:?} on {accent:?}", w[0], w[1]);
                }
            }
        }
    }
}
