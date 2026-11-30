//! The Settings window's sidebar: the pages in groups, each with a symbol drawn in the accent
//! colour (in the text's colour on the chosen page), and the line under a page's title.

use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::icons::IconTheme;
use rivet_look::ink::{self, Halftone, Sticker};
use rivet_look::{fonts, palette, theme::r_md};

use super::search;

use super::Page;
use crate::glyph;

/// The pages under a small heading each; About sits apart at the end.
pub(super) const GROUPS: &[(&str, &[Page])] = &[("Account", &[Page::User]), ("Connections", &[Page::Network, Page::Bluetooth, Page::Vpn]), ("Look", &[Page::Wallpaper, Page::Appearance, Page::Applications]), ("Desktop", &[Page::Panel, Page::Dock, Page::Widgets, Page::Launcher]), ("System", &[Page::Displays, Page::Sound, Page::Notifications, Page::Clipboard, Page::DefaultApps, Page::Idle, Page::Plugins, Page::Softcore]), ("", &[Page::About])];

/// What a page is for, under its title.
pub(super) fn about(page: Page) -> &'static str {
    match page {
        Page::User => "Your picture, and the place the weather is for",
        Page::Wallpaper => "The desktop picture and how a new one appears",
        Page::Appearance => "Colors, text, and the look of panels and windows",
        Page::Applications => "Other apps that take the theme's colors",
        Page::Network => "Wired connections, and Wi-Fi networks to join or forget",
        Page::Bluetooth => "Devices to pair, connect and forget",
        Page::Vpn => "VPN connections, Tailscale and ZeroTier",
        Page::Sound => "Where sound plays and records, and how loud each app is",
        Page::Panel => "The bars along the screen's edges and the items on each",
        Page::Dock => "Pinned and open apps along the bottom",
        Page::Widgets => "Widgets on the desktop, and the HUD that opens over your windows",
        Page::Launcher => "How the launcher looks and what it answers as you type",
        Page::Notifications => "Notifications, on-screen volume and brightness, and Night Light",
        Page::Displays => "Resolution, scale, rotation and arrangement of each screen",
        Page::Idle => "What happens when the computer is idle, and the lock screen",
        Page::Clipboard => "What you copied lately, to copy again",
        Page::DefaultApps => "The apps that open links, folders and each kind of file",
        Page::Plugins => "Plugins that add to the shell, and commands that run on events",
        Page::Softcore => "The compositor's windows, columns, keyboard, pointer and key bindings",
        Page::About => "",
    }
}

/// A page's symbol, 16 points across, around `c`.
pub(super) fn icon(p: &egui::Painter, page: Page, c: Pos2, col: Color32) {
    let s = Stroke::new(1.5, col);
    let screen = Rect::from_center_size(c, Vec2::new(15.0, 12.0));
    match page {
        Page::User => {
            // A head over shoulders.
            p.circle_filled(c + Vec2::new(0.0, -3.0), 3.2, col);
            p.rect_filled(Rect::from_min_max(c + Vec2::new(-6.0, 2.0), c + Vec2::new(6.0, 7.0)), egui::CornerRadius { nw: 6, ne: 6, sw: 2, se: 2 }, col);
        }
        Page::Wallpaper => {
            // A picture: a sun over hills.
            p.rect_stroke(screen, 2.5, s, egui::StrokeKind::Inside);
            p.circle_filled(c + Vec2::new(-3.0, -2.0), 1.6, col);
            p.add(egui::Shape::line(vec![c + Vec2::new(-5.5, 4.0), c + Vec2::new(-1.0, 0.5), c + Vec2::new(1.5, 2.5), c + Vec2::new(3.5, 0.5), c + Vec2::new(6.0, 3.5)], s));
        }
        Page::Appearance => glyph::contrast(p, c, col),
        Page::Applications => {
            // A window with a swatch of colour in it.
            p.rect_stroke(screen, 2.5, s, egui::StrokeKind::Inside);
            p.line_segment([Pos2::new(screen.left() + 1.0, screen.top() + 3.5), Pos2::new(screen.right() - 1.0, screen.top() + 3.5)], s);
            p.circle_filled(c + Vec2::new(0.0, 2.0), 2.4, col);
        }
        Page::Network => glyph::wifi(p, c - Vec2::new(0.0, 1.0), col),
        Page::Bluetooth => glyph::bluetooth(p, c, col, true),
        Page::Sound => glyph::speaker(p, c, false, col),
        Page::Vpn => glyph::vpn(p, c, col, false),
        Page::Panel => {
            // A screen with a bar along its top.
            p.rect_stroke(screen, 2.5, s, egui::StrokeKind::Inside);
            p.rect_filled(Rect::from_min_size(screen.min + Vec2::new(2.5, 2.5), Vec2::new(10.0, 2.5)), 1.0, col);
        }
        Page::Dock => {
            // A screen with a dock at the bottom.
            p.rect_stroke(screen, 2.5, s, egui::StrokeKind::Inside);
            p.rect_filled(Rect::from_center_size(Pos2::new(c.x, screen.bottom() - 3.75), Vec2::new(7.0, 2.5)), 1.25, col);
        }
        Page::Widgets => {
            // Tiles: a tall one and two small.
            p.rect_stroke(Rect::from_min_max(c + Vec2::new(-7.0, -6.5), c + Vec2::new(-0.5, 6.5)), 2.0, s, egui::StrokeKind::Inside);
            p.rect_stroke(Rect::from_min_max(c + Vec2::new(1.5, -6.5), c + Vec2::new(7.0, -0.5)), 2.0, s, egui::StrokeKind::Inside);
            p.rect_filled(Rect::from_min_max(c + Vec2::new(1.5, 1.5), c + Vec2::new(7.0, 6.5)), 2.0, col);
        }
        Page::Launcher => glyph::grid(p, c, col),
        Page::Notifications => glyph::bell(p, c, col, false),
        Page::Clipboard => glyph::clipboard(p, c, col),
        Page::DefaultApps => {
            // Four app tiles, the chosen one filled.
            for (i, o) in [Vec2::new(-3.75, -3.75), Vec2::new(3.75, -3.75), Vec2::new(-3.75, 3.75), Vec2::new(3.75, 3.75)].into_iter().enumerate() {
                let r = Rect::from_center_size(c + o, Vec2::splat(6.0));
                if i == 0 { p.rect_filled(r, 1.75, col) } else { p.rect_stroke(r, 1.75, s, egui::StrokeKind::Inside) };
            }
        }
        Page::Displays => {
            // A screen on its stand.
            p.rect_stroke(Rect::from_center_size(c - Vec2::new(0.0, 1.5), Vec2::new(15.0, 10.5)), 2.5, s, egui::StrokeKind::Inside);
            p.line_segment([c + Vec2::new(-3.5, 6.5), c + Vec2::new(3.5, 6.5)], s);
        }
        Page::Idle => {
            // A lock: its shackle behind its body.
            p.rect_stroke(Rect::from_center_size(c + Vec2::new(0.0, -2.5), Vec2::new(8.0, 9.0)), 4.0, s, egui::StrokeKind::Inside);
            p.rect_filled(Rect::from_center_size(c + Vec2::new(0.0, 2.5), Vec2::new(12.0, 8.0)), 2.0, col);
        }
        Page::Plugins => {
            // A puzzle piece, near enough: a block with a knob on top and one at its side.
            p.rect_filled(Rect::from_min_max(c + Vec2::new(-6.5, -2.5), c + Vec2::new(4.0, 7.0)), 2.0, col);
            p.circle_filled(c + Vec2::new(-1.25, -3.5), 2.75, col);
            p.circle_filled(c + Vec2::new(5.0, 2.25), 2.75, col);
        }
        Page::Softcore => {
            // Columns side by side, the one in the middle focused.
            p.rect_stroke(Rect::from_min_max(c + Vec2::new(-7.5, -5.5), c + Vec2::new(-4.0, 5.5)), 1.5, s, egui::StrokeKind::Inside);
            p.rect_filled(Rect::from_min_max(c + Vec2::new(-2.5, -6.5), c + Vec2::new(2.5, 6.5)), 1.5, col);
            p.rect_stroke(Rect::from_min_max(c + Vec2::new(4.0, -5.5), c + Vec2::new(7.5, 5.5)), 1.5, s, egui::StrokeKind::Inside);
        }
        Page::About => {
            p.circle_stroke(c, 6.75, s);
            p.circle_filled(c + Vec2::new(0.0, -3.0), 1.0, col);
            p.line_segment([c + Vec2::new(0.0, -0.5), c + Vec2::new(0.0, 3.5)], s);
        }
    }
}

/// A page's name in Rivet's own icon set, which gives its symbol in the Retro style.
pub(super) fn icon_name(page: Page) -> &'static str {
    match page {
        Page::User => "avatar-default-symbolic",
        Page::Wallpaper => "preferences-desktop-wallpaper-symbolic",
        Page::Appearance => "preferences-desktop-appearance-symbolic",
        Page::Applications => "preferences-desktop-theme-symbolic",
        Page::Network => "network-wireless-symbolic",
        Page::Bluetooth => "bluetooth-symbolic",
        Page::Vpn => "network-vpn-symbolic",
        Page::Sound => "audio-volume-high-symbolic",
        Page::Panel => "rivet-panel-symbolic",
        Page::Dock => "rivet-dock-symbolic",
        Page::Widgets => "rivet-widgets-symbolic",
        Page::Launcher => "view-app-grid-symbolic",
        Page::Notifications => "preferences-system-notifications-symbolic",
        Page::Displays => "video-display-symbolic",
        Page::Idle => "system-lock-screen-symbolic",
        Page::Clipboard => "edit-paste-symbolic",
        Page::DefaultApps => "preferences-desktop-default-applications-symbolic",
        Page::Plugins => "application-x-addon-symbolic",
        Page::Softcore => "rivet-softcore-symbolic",
        Page::About => "help-about-symbolic",
    }
}

/// A page's symbol from Rivet's own icon set, `size` points across around `c`; the drawn one
/// when the set has none.
pub(super) fn set_icon(p: &egui::Painter, icons: &mut IconTheme, page: Page, c: Pos2, size: f32, col: Color32) {
    let px = (size * p.ctx().pixels_per_point()).round() as u32;
    match icons.symbolic(p.ctx(), icon_name(page), px) {
        Some(t) => rivet_look::theme::paint_tex(p, &t, Rect::from_center_size(c, Vec2::splat(size)), col),
        None => big_icon(p, page, c, col, size / 16.0),
    }
}

/// A page's symbol drawn `scale` times its size, around `c`.
fn big_icon(p: &egui::Painter, page: Page, c: Pos2, col: Color32, scale: f32) {
    let grow = egui::emath::TSTransform::new(c.to_vec2() * (1.0 - scale), scale);
    // The shapes' clip is scaled along with them, so it starts out shrunk by as much.
    let p = p.with_clip_rect(grow.inverse() * p.clip_rect());
    let first = p.add(egui::Shape::Noop);
    icon(&p, page, c, col);
    let last = p.add(egui::Shape::Noop);
    p.ctx().graphics_mut(|g| g.entry(p.layer_id()).transform_range(first, last, grow));
}

/// The overview: a search field over every page as a symbol and its name, group by group.
/// In Retro, the website's look: the field on a halftone sticker, the groups' names on tags and
/// each page a sticker in one of the wallpaper's colors. Gives the page pressed.
pub(super) fn overview(ui: &mut egui::Ui, query: &mut String, accent: Color32, icons: &mut IconTheme) -> Option<Page> {
    const TILE: Vec2 = Vec2::new(112.0, 98.0);
    let v = ui.visuals().clone();
    let retro = rivet_look::style::retro(ui.ctx());
    let drawn = rivet_look::style::drawn(ui.ctx());
    let (edge, shade) = (rivet_look::theme::retro_line(&v), rivet_look::theme::retro_ink(&v));
    let mut picked = None;
    egui::ScrollArea::vertical().id_salt("shell-overview").auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        // As many tiles across as fit, up to six, in a column down the middle of the window.
        let across = (((ui.available_width() - 48.0) / TILE.x).floor() as usize).clamp(2, 6);
        let wide = across as f32 * TILE.x;
        let left = ui.max_rect().left() + ((ui.available_width() - wide) / 2.0).max(0.0);
        if retro {
            ui.add_space(24.0);
            let (band, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 132.0), Sense::hover());
            let hero = Rect::from_min_size(Pos2::new(left + 4.0, band.top()), Vec2::new(wide - 14.0, 120.0));
            let p = ui.painter();
            // Dots only on the right side, clear of the words and the field.
            let dots = Halftone { dot: palette::mix(accent, ink::INK, 0.45), spacing: 11.0, from: -0.7, to: 1.0, toward: Vec2::new(1.0, 0.3) };
            ink::halftone_sticker(p, hero, &Sticker { fill: accent, ink: edge, shadow: shade, radius: r_md() as f32, tilt: 0.0, lift: 6.0, line: 2.0 }, &dots);
            let on = ink::on(accent);
            let font = ink::heavy(30.0);
            let size = ink::measure(p, "Settings", font.clone());
            ink::text_lifted(p, Pos2::new(hero.left() + 22.0 + size.x / 2.0, hero.top() + 32.0), "Settings", font, on, shade, 2.5, 0.0);
            let tag = ink::mono(12.0);
            let ts = ink::tag_size(p, "Rivet Shell", tag.clone());
            ink::tag(p, Pos2::new(hero.right() - ts.x / 2.0 - 4.0, hero.top() + 2.0), "Rivet Shell", tag, drawn.secondary, 3.0);
            let field = Rect::from_min_size(Pos2::new(hero.left() + 22.0, hero.bottom() - 50.0), Vec2::new((hero.width() - 44.0).min(340.0), 32.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(field), |ui| search::field(ui, query));
            ui.add_space(4.0);
        } else {
            ui.add_space(28.0);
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
                _ => groups.push((name, shown.collect())),
            }
        }
        let mut tiles: Vec<(Page, Rect, egui::Id)> = Vec::new();
        for (gi, (name, pages)) in groups.into_iter().enumerate() {
            // Each group's pages in one of the theme's colors, its name on a tag of the next.
            let color = drawn.nth(gi);
            if retro {
                let (head, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 44.0), Sense::hover());
                let font = ink::mono(12.0);
                let ts = ink::tag_size(ui.painter(), name, font.clone());
                ink::tag(ui.painter(), Pos2::new(left + 8.0 + ts.x / 2.0, head.bottom() - 16.0), name, font, drawn.nth(gi + 1), [-1.5, 1.0, -1.0, 1.5][gi % 4]);
            } else {
                let (head, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::hover());
                ui.painter().text(Pos2::new(left + 14.0, head.bottom() - 10.0), egui::Align2::LEFT_CENTER, name.to_uppercase(), fonts::ui_font(10.5), v.weak_text_color().gamma_multiply(0.8));
            }
            for row in pages.chunks(across) {
                let (line, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), TILE.y), Sense::hover());
                for (i, page) in row.iter().enumerate() {
                    let r = Rect::from_min_size(Pos2::new(left + i as f32 * TILE.x, line.top()), TILE).shrink(3.0);
                    let id = ui.scope_id().with(("overview", *page as u8));
                    let resp = ui.interact(r, id, Sense::click()).role(Role::Button, page.label()).described(about(*page));
                    tiles.push((*page, r, id));
                    if retro {
                        // Lifted a little more under the pointer, as the website's cards are.
                        let hot = resp.hovered() || resp.has_focus();
                        let t = r.shrink(3.0).translate(if hot { Vec2::splat(-1.5) } else { Vec2::ZERO });
                        let dots = Halftone { dot: palette::mix(color, ink::INK, 0.32), spacing: 8.0, from: -0.3, to: 0.9, toward: Vec2::new(1.0, -1.0) };
                        ink::halftone_sticker(ui.painter(), t, &Sticker { fill: color, ink: edge, shadow: shade, radius: r_md() as f32, tilt: 0.0, lift: if hot { 6.0 } else { 4.0 }, line: 2.0 }, &dots);
                        let on = ink::on(color);
                        set_icon(ui.painter(), icons, *page, Pos2::new(t.center().x, t.top() + 32.0), 30.0, on);
                        ui.painter().text(Pos2::new(t.center().x, t.bottom() - 17.0), egui::Align2::CENTER_CENTER, page.label(), ink::heavy(12.5), on);
                        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            picked = Some(*page);
                        }
                        continue;
                    }
                    if resp.hovered() || resp.has_focus() {
                        ui.painter().rect_filled(r, r_md(), palette::mix(v.panel_fill, v.text_color(), 0.07));
                    }
                    let c = Pos2::new(r.center().x, r.top() + 36.0);
                    // A tile of the accent, its symbol in the colour that reads on it.
                    ui.painter().rect_filled(Rect::from_center_size(c, Vec2::splat(46.0)), 12.0, accent);
                    big_icon(ui.painter(), *page, c, v.selection.stroke.color, 1.6);
                    ui.painter().text(Pos2::new(r.center().x, r.bottom() - 16.0), egui::Align2::CENTER_CENTER, page.label(), fonts::ui_font(12.5), v.text_color());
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
            if k(i, egui::Key::ArrowLeft) { Some(Vec2::new(-1.0, 0.0)) } else if k(i, egui::Key::ArrowRight) { Some(Vec2::new(1.0, 0.0)) } else if k(i, egui::Key::ArrowUp) { Some(Vec2::new(0.0, -1.0)) } else if k(i, egui::Key::ArrowDown) { Some(Vec2::new(0.0, 1.0)) } else { None }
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

/// A page's place in the sidebar, for the keyboard to be put on it.
pub(super) fn page_id(page: Page) -> egui::Id {
    egui::Id::unique(("settings-side-page", page as u8))
}

/// The sidebar's All Settings, for the keyboard to be put on it.
pub(super) fn all_id() -> egui::Id {
    egui::Id::unique("settings-side-all")
}

/// The sidebar's way back to the overview.
pub(super) fn all_settings(ui: &mut egui::Ui, side: Color32) -> egui::Response {
    let v = ui.visuals().clone();
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::hover());
    let resp = ui.interact(r, all_id(), Sense::click()).role(Role::Button, "All Settings");
    if resp.hovered() {
        ui.painter().rect_filled(r, r_md(), palette::mix(side, v.text_color(), 0.07));
    }
    let c = Pos2::new(r.left() + 21.0, r.center().y);
    let s = Stroke::new(1.5, v.weak_text_color());
    ui.painter().add(egui::Shape::line(vec![c + Vec2::new(2.0, -4.5), c + Vec2::new(-2.5, 0.0), c + Vec2::new(2.0, 4.5)], s));
    ui.painter().text(Pos2::new(r.left() + 42.0, r.center().y), egui::Align2::LEFT_CENTER, "All Settings", fonts::ui_font(13.5), v.text_color());
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}
