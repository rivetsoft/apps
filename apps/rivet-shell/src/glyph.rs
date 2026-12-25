//! The shell's small drawn symbols (so they look alike on every icon theme).

use eframe::egui::{self, Color32, Pos2, Rect, Shape, Stroke, Vec2};

use rivet_look::glyphs::{self, Glyph};
use rivet_look::icon::{self, Icon};

/// How big the status symbols (the panel's, quick settings', the popups') are drawn.
pub const SIZE: f32 = 18.0;
/// The battery's square: it's wide and low, so a little bigger to read as tall as the others.
pub const BATTERY: f32 = 22.0;

/// One of Rivet's icons as a status symbol: the status size, all in `col`.
fn family(p: &egui::Painter, c: Pos2, i: Icon, col: Color32, _active: bool) {
    icon::paint_status(p, Rect::from_center_size(c, Vec2::splat(SIZE)), i, col);
}

/// One of the symbols every Rivet app shares, `size` points square around `c`: as a status
/// symbol, in one color, when Rivet's icons have it.
fn shared(p: &egui::Painter, c: Pos2, size: f32, g: Glyph, col: Color32) {
    let r = Rect::from_center_size(c, Vec2::splat(size));
    match g.family() {
        Some(i) => icon::paint_status(p, r, i, col),
        None => glyphs::paint(p, r, g, col),
    }
}

pub fn power(p: &egui::Painter, c: Pos2, col: Color32) {
    shared(p, c, SIZE, Glyph::Power, col);
}

pub fn moon(p: &egui::Painter, c: Pos2, col: Color32, _on: bool) {
    shared(p, c, SIZE, Glyph::Moon, col);
}

pub fn refresh(p: &egui::Painter, c: Pos2, col: Color32) {
    shared(p, c, 15.0, Glyph::Refresh, col);
}

/// A play triangle, or pause bars.
pub fn play(p: &egui::Painter, c: Pos2, play: bool, col: Color32) {
    shared(p, c, 13.0, if play { Glyph::Play } else { Glyph::Pause }, col);
}

pub fn skip(p: &egui::Painter, c: Pos2, forward: bool, col: Color32) {
    shared(p, c, 13.0, if forward { Glyph::Next } else { Glyph::Previous }, col);
}

/// A cross `r` from its middle to each corner.
pub fn x(p: &egui::Painter, c: Pos2, r: f32, col: Color32) {
    shared(p, c, r * 3.0, Glyph::Close, col);
}

pub fn check(p: &egui::Painter, c: Pos2, col: Color32) {
    shared(p, c, 13.0, Glyph::Check, col);
}

/// A printer: the paper going in, the body, and the page coming out.
pub fn printer(p: &egui::Painter, c: Pos2, col: Color32) {
    use rivet_look::theme::r_xs;
    let line = egui::Stroke::new(1.4, col);
    let area = |x0: f32, y0: f32, x1: f32, y1: f32| egui::Rect::from_min_max(c + Vec2::new(x0, y0), c + Vec2::new(x1, y1));
    let (feed, body, out) = (area(-4.5, -8.0, 4.5, -3.0), area(-8.0, -3.0, 8.0, 4.0), area(-4.5, 1.5, 4.5, 8.0));
    p.rect_stroke(feed, r_xs() / 4, line, egui::StrokeKind::Middle);
    p.rect_stroke(body, r_xs() / 2, line, egui::StrokeKind::Middle);
    p.rect_filled(out, r_xs() / 4, col);
}

/// A sheet of paper with a folded corner: one job in a printer's queue.
pub fn page(p: &egui::Painter, c: Pos2, col: Color32) {
    let line = egui::Stroke::new(1.3, col);
    let at = |x: f32, y: f32| c + Vec2::new(x, y);
    p.add(egui::Shape::closed_line(vec![at(-5.0, -7.0), at(2.0, -7.0), at(5.0, -4.0), at(5.0, 7.0), at(-5.0, 7.0)], line));
    p.add(egui::Shape::line(vec![at(2.0, -7.0), at(2.0, -4.0), at(5.0, -4.0)], line));
}

/// A small padlock (a secured network).
pub fn lock(p: &egui::Painter, c: Pos2, col: Color32) {
    shared(p, c, 11.0, Glyph::Lock, col);
}

pub fn speaker(p: &egui::Painter, c: Pos2, muted: bool, col: Color32) {
    shared(p, c, SIZE, if muted { Glyph::Muted } else { Glyph::Volume(2) }, col);
}

/// The speaker with as many waves as the volume (0–100) reaches.
pub fn volume(p: &egui::Painter, c: Pos2, vol: u32, muted: bool, col: Color32) {
    let g = match vol {
        _ if muted => Glyph::Muted,
        0..=33 => Glyph::Volume(0),
        34..=66 => Glyph::Volume(1),
        _ => Glyph::Volume(2),
    };
    shared(p, c, SIZE, g, col);
}

pub fn grid(p: &egui::Painter, c: Pos2, col: Color32) {
    for i in -1..=1 {
        for j in -1..=1 {
            p.circle_filled(c + Vec2::new(i as f32 * 5.0, j as f32 * 5.0), 1.7, col);
        }
    }
}

/// Rivetsoft's mark at 16 px, its hand-tuned pixel master: a rivet tilted in a thin ring, its head
/// slipping out at the top left through a gap in the ring. Ring and shank in the text color, the
/// head in the accent with a lighter shine. The Rivet menu's own symbol.
const RIVET_MARK: [&str; 16] = [
    "................",
    ".....PP.........",
    "...PPPPd.oo.....",
    "..PPPPd....oo...",
    ".PtPPd.......o..",
    ".tPPddd.......o.",
    ".PPd.dd.......o.",
    "..d...dd.......o",
    ".......dd......o",
    "..o.....dd.....o",
    "..o......d.....o",
    "...o..........o.",
    "...o..........o.",
    "....o........o..",
    ".....oo....oo...",
    ".......oooo.....",
];

pub fn rivet(p: &egui::Painter, c: Pos2, col: Color32, accent: Color32) {
    let ppp = p.ctx().pixels_per_point();
    let snap = |v: f32| (v * ppp).round() / ppp;
    let origin = Pos2::new(snap(c.x - 8.0), snap(c.y - 8.0));
    let shine = rivet_look::palette::mix(accent, Color32::WHITE, 0.55);
    // Plain quads, not rect_filled: its feathering would fade the one-pixel runs away.
    let mut mesh = egui::Mesh::default();
    for (y, row) in RIVET_MARK.iter().enumerate() {
        let row = row.as_bytes();
        let mut x = 0;
        while x < row.len() {
            let ch = row[x];
            let mut end = x + 1;
            while end < row.len() && row[end] == ch {
                end += 1;
            }
            let fill = match ch {
                b'P' => Some(accent),
                b't' => Some(shine),
                b'd' | b'o' => Some(col),
                _ => None,
            };
            if let Some(fill) = fill {
                let r = Rect::from_min_max(origin + Vec2::new(x as f32, y as f32), origin + Vec2::new(end as f32, y as f32 + 1.0));
                mesh.add_colored_rect(r, fill);
            }
            x = end;
        }
    }
    p.add(Shape::mesh(mesh));
}

pub fn gear(p: &egui::Painter, c: Pos2, col: Color32) {
    family(p, c, Icon::Settings, col, false);
}

/// The quick settings item's symbol, as chosen.
pub fn quick(p: &egui::Painter, c: Pos2, col: Color32, icon: crate::config::QuickIcon) {
    use crate::config::QuickIcon;
    let i = match icon {
        QuickIcon::Sliders => Icon::QuickSettings,
        QuickIcon::Gear => Icon::Settings,
        QuickIcon::Toggles => Icon::Toggles,
        QuickIcon::Tiles => Icon::Tiles,
    };
    family(p, c, i, col, false);
}

/// Sliders: adjust (a mixer, settings for a list).
pub fn sliders(p: &egui::Painter, c: Pos2, col: Color32) {
    family(p, c, Icon::Sliders, col, false);
}

/// The notifications' bell; Do Not Disturb when `off`.
pub fn bell(p: &egui::Painter, c: Pos2, col: Color32, off: bool) {
    family(p, c, if off { Icon::DoNotDisturb } else { Icon::Bell }, col, false);
}

pub fn sun(p: &egui::Painter, c: Pos2, col: Color32) {
    family(p, c, Icon::Brightness, col, false);
}

/// A pencil, slanting up to the right: edit.
pub fn pencil(p: &egui::Painter, c: Pos2, col: Color32) {
    let s = Stroke::new(1.4, col);
    let (a, b) = (Vec2::new(0.71, -0.71), Vec2::new(0.71, 0.71));
    let tip = c - a * 6.5;
    let (l, r) = (tip + a * 3.0 - b * 1.9, tip + a * 3.0 + b * 1.9);
    p.add(Shape::closed_line(vec![tip, l, l + a * 8.5, r + a * 8.5, r], s));
    p.line_segment([l + a * 6.5, r + a * 6.5], s);
}

/// A push pin, upright; filled when pinned.
pub fn pin(p: &egui::Painter, c: Pos2, col: Color32, filled: bool) {
    let s = Stroke::new(1.4, col);
    let body = vec![c + Vec2::new(-2.5, -7.0), c + Vec2::new(2.5, -7.0), c + Vec2::new(2.5, -2.5), c + Vec2::new(5.0, 1.0), c + Vec2::new(-5.0, 1.0), c + Vec2::new(-2.5, -2.5)];
    if filled {
        p.add(Shape::convex_polygon(body, col, Stroke::NONE));
    } else {
        p.add(Shape::closed_line(body, s));
    }
    p.line_segment([c + Vec2::new(0.0, 1.0), c + Vec2::new(0.0, 7.5)], s);
}

/// A four-pointed sparkle and a small one: AI. Curved sides, drawn as an outline.
pub fn spark(p: &egui::Painter, c: Pos2, col: Color32) {
    let star = |c: Pos2, r: f32| -> Vec<Pos2> {
        // Each side bows in towards the middle (a quadratic curve through a point near it).
        let tips = [Vec2::new(0.0, -r), Vec2::new(r, 0.0), Vec2::new(0.0, r), Vec2::new(-r, 0.0)];
        let mut pts = Vec::new();
        for i in 0..4 {
            let (a, b) = (tips[i], tips[(i + 1) % 4]);
            let k = (a + b) * 0.16;
            for s in 0..6 {
                let t = s as f32 / 6.0;
                pts.push(c + a * (1.0 - t) * (1.0 - t) + k * 2.0 * t * (1.0 - t) + b * t * t);
            }
        }
        pts
    };
    p.add(Shape::closed_line(star(c + Vec2::new(-1.5, 1.5), 7.0), Stroke::new(1.5, col)));
    p.add(Shape::convex_polygon(star(c + Vec2::new(5.5, -5.5), 2.8).into_iter().step_by(6).collect(), col, Stroke::NONE));
}

/// Bluetooth, crossed out when the radio is off.
pub fn bluetooth(p: &egui::Painter, c: Pos2, col: Color32, on: bool) {
    family(p, c, if on { Icon::Bluetooth } else { Icon::BluetoothOff }, col, false);
}

/// Keep Awake.
pub fn cup(p: &egui::Painter, c: Pos2, col: Color32, on: bool) {
    family(p, c, Icon::KeepAwake, col, on);
}

/// A window over another (floating windows).
pub fn floating(p: &egui::Painter, c: Pos2, col: Color32, on: bool) {
    family(p, c, Icon::Floating, col, on);
}

/// Windows in columns side by side, the middle one in front.
pub fn columns(p: &egui::Painter, c: Pos2, col: Color32) {
    family(p, c, Icon::WindowColumns, col, false);
}

/// Windows in rows one under the other.
pub fn rows(p: &egui::Painter, c: Pos2, col: Color32) {
    family(p, c, Icon::WindowRows, col, false);
}

/// A small arrow head, pointing right or left.
pub fn chevron(p: &egui::Painter, c: Pos2, col: Color32, right: bool) {
    let d = if right { 1.0 } else { -1.0 };
    p.add(Shape::line(vec![c + Vec2::new(-2.0 * d, -4.5), c + Vec2::new(2.5 * d, 0.0), c + Vec2::new(-2.0 * d, 4.5)], Stroke::new(1.6, col)));
}

/// A power profile by its name (power-saver, balanced, performance).
pub fn profile(p: &egui::Painter, c: Pos2, col: Color32, name: &str) {
    let i = match name {
        "power-saver" => Icon::PowerSaver,
        "performance" => Icon::Performance,
        _ => Icon::Balanced,
    };
    family(p, c, i, col, false);
}

/// A shield (a VPN), crossed out when it's off.
pub fn vpn(p: &egui::Painter, c: Pos2, col: Color32, on: bool) {
    family(p, c, if on { Icon::Vpn } else { Icon::VpnOff }, col, on);
}

pub fn mic(p: &egui::Painter, c: Pos2, col: Color32, muted: bool) {
    family(p, c, if muted { Icon::MicrophoneMuted } else { Icon::Microphone }, col, false);
}

pub fn contrast(p: &egui::Painter, c: Pos2, col: Color32) {
    family(p, c, Icon::Contrast, col, false);
}

/// The battery's icon for a charge (0–100): one of five levels, or the bolt while plugged in.
pub fn battery_icon(pct: u32, charging: bool) -> Icon {
    match (charging, pct) {
        (true, _) => Icon::BatteryCharging,
        (_, 0..=5) => Icon::BatteryEmpty,
        (_, 6..=30) => Icon::BatteryLow,
        (_, 31..=60) => Icon::BatteryMedium,
        (_, 61..=90) => Icon::BatteryHigh,
        _ => Icon::BatteryFull,
    }
}

/// A battery at its charge, `size` points square around `c`.
pub fn battery(p: &egui::Painter, c: Pos2, size: f32, pct: u32, charging: bool, col: Color32) {
    icon::paint_status(p, Rect::from_center_size(c, Vec2::splat(size)), battery_icon(pct, charging), col);
}

pub fn wifi(p: &egui::Painter, c: Pos2, col: Color32) {
    family(p, c, Icon::Wifi, col, false);
}

/// Wi-Fi turned off, or not connected.
pub fn wifi_off(p: &egui::Painter, c: Pos2, col: Color32) {
    family(p, c, Icon::WifiOff, col, false);
}

/// Wi-Fi with its strength (0–100), in three steps.
pub fn wifi_signal(p: &egui::Painter, c: Pos2, col: Color32, signal: u8) {
    let i = match signal {
        0..=34 => Icon::Wifi1,
        35..=64 => Icon::Wifi2,
        _ => Icon::Wifi3,
    };
    family(p, c, i, col, false);
}

pub fn wired(p: &egui::Painter, c: Pos2, col: Color32) {
    family(p, c, Icon::Wired, col, false);
}

pub fn clock(p: &egui::Painter, c: Pos2, col: Color32) {
    let s = Stroke::new(1.6, col);
    p.circle_stroke(c, 7.0, s);
    p.line_segment([c, c + Vec2::new(0.0, -4.5)], s);
    p.line_segment([c, c + Vec2::new(3.5, 1.5)], s);
}

/// A chip: processor and memory.
pub fn chip(p: &egui::Painter, c: Pos2, col: Color32) {
    let s = Stroke::new(1.5, col);
    p.rect_stroke(Rect::from_center_size(c, Vec2::splat(10.0)), 2.0, s, egui::StrokeKind::Middle);
    p.rect_filled(Rect::from_center_size(c, Vec2::splat(4.0)), 1.0, col);
    for d in [-3.0, 0.0, 3.0] {
        for (a, b) in [(Vec2::new(d, -5.0), Vec2::new(d, -7.5)), (Vec2::new(d, 5.0), Vec2::new(d, 7.5)), (Vec2::new(-5.0, d), Vec2::new(-7.5, d)), (Vec2::new(5.0, d), Vec2::new(7.5, d))] {
            p.line_segment([c + a, c + b], Stroke::new(1.2, col));
        }
    }
}

/// Lines of text: a window's title.
pub fn title(p: &egui::Painter, c: Pos2, col: Color32) {
    let s = Stroke::new(1.6, col);
    p.rect_stroke(Rect::from_center_size(c, Vec2::new(16.0, 12.0)), 2.0, s, egui::StrokeKind::Middle);
    p.line_segment([c + Vec2::new(-8.0, -2.5), c + Vec2::new(8.0, -2.5)], s);
    p.line_segment([c + Vec2::new(-4.5, 2.0), c + Vec2::new(4.5, 2.0)], Stroke::new(1.3, col));
}

/// Three pills: workspaces.
pub fn pills(p: &egui::Painter, c: Pos2, col: Color32, accent: Color32) {
    p.rect_filled(Rect::from_center_size(c + Vec2::new(-5.0, 0.0), Vec2::new(8.0, 6.0)), 3.0, accent);
    p.circle_filled(c + Vec2::new(3.0, 0.0), 2.6, col);
    p.circle_filled(c + Vec2::new(8.5, 0.0), 2.6, col);
}

/// The system tray: an up chevron over a row of three small app squares.
pub fn tray(p: &egui::Painter, c: Pos2, col: Color32, accent: Color32) {
    let s = Stroke::new(1.6, col);
    p.line_segment([c + Vec2::new(-4.0, -3.0), c + Vec2::new(0.0, -7.0)], s);
    p.line_segment([c + Vec2::new(0.0, -7.0), c + Vec2::new(4.0, -3.0)], s);
    for (i, dx) in [-6.0f32, 0.0, 6.0].into_iter().enumerate() {
        p.rect_filled(Rect::from_center_size(c + Vec2::new(dx, 4.0), Vec2::splat(4.5)), 1.2, if i == 1 { accent } else { col });
    }
}

/// A dock: three app squares on a shelf.
pub fn dock(p: &egui::Painter, c: Pos2, col: Color32, accent: Color32) {
    for (i, dx) in [-6.0f32, 0.0, 6.0].into_iter().enumerate() {
        p.rect_filled(Rect::from_center_size(c + Vec2::new(dx, -1.5), Vec2::splat(4.5)), 1.2, if i == 0 { accent } else { col });
    }
    p.line_segment([c + Vec2::new(-9.0, 3.5), c + Vec2::new(9.0, 3.5)], Stroke::new(1.6, col));
}

/// A clipboard: a board with its clip at the top and lines of writing.
pub fn clipboard(p: &egui::Painter, c: Pos2, col: Color32) {
    let s = Stroke::new(1.5, col);
    p.rect_stroke(Rect::from_center_size(c + Vec2::new(0.0, 1.0), Vec2::new(12.0, 14.0)), 2.0, s, egui::StrokeKind::Middle);
    p.rect_filled(Rect::from_center_size(c + Vec2::new(0.0, -6.0), Vec2::new(6.0, 3.5)), 1.0, col);
    for dy in [0.0, 3.5] {
        p.line_segment([c + Vec2::new(-3.0, dy), c + Vec2::new(3.0, dy)], Stroke::new(1.3, col));
    }
}

/// A keyboard: its outline, two rows of keys and a space bar.
pub fn keyboard(p: &egui::Painter, c: Pos2, col: Color32) {
    p.rect_stroke(Rect::from_center_size(c, Vec2::new(17.0, 12.0)), 2.5, Stroke::new(1.5, col), egui::StrokeKind::Middle);
    for dy in [-2.5, 0.5] {
        for dx in [-5.0, -1.7, 1.7, 5.0] {
            p.circle_filled(c + Vec2::new(dx, dy), 0.9, col);
        }
    }
    p.line_segment([c + Vec2::new(-3.5, 3.4), c + Vec2::new(3.5, 3.4)], Stroke::new(1.3, col));
}

/// The on-screen keyboard's controls: smaller, larger, dock or float, hide.
pub fn keyboard_tool(p: &egui::Painter, c: Pos2, tool: crate::osk::Tool, floating: bool, ink: Color32) {
    let s = Stroke::new(1.6, ink);
    match tool {
        crate::osk::Tool::Smaller => {
            p.line_segment([c + Vec2::new(-5.0, 0.0), c + Vec2::new(5.0, 0.0)], s);
        }
        crate::osk::Tool::Larger => {
            p.line_segment([c + Vec2::new(-5.0, 0.0), c + Vec2::new(5.0, 0.0)], s);
            p.line_segment([c + Vec2::new(0.0, -5.0), c + Vec2::new(0.0, 5.0)], s);
        }
        // Floating: a keyboard along the bottom to dock it. Docked: one lifted off the edge.
        crate::osk::Tool::Float => {
            p.rect_stroke(Rect::from_center_size(c, Vec2::new(15.0, 12.0)), 2.0, s, egui::StrokeKind::Middle); // check-app: allow (the screen's outline in the dock glyph)
            let bar = if floating { Rect::from_min_max(c + Vec2::new(-5.0, 1.0), c + Vec2::new(5.0, 4.0)) } else { Rect::from_min_max(c + Vec2::new(-3.0, -3.0), c + Vec2::new(4.0, 1.0)) };
            p.rect_filled(bar, egui::CornerRadius::ZERO, ink);
        }
        crate::osk::Tool::Hide => {
            p.line_segment([c + Vec2::new(-4.5, -4.5), c + Vec2::new(4.5, 4.5)], s);
            p.line_segment([c + Vec2::new(-4.5, 4.5), c + Vec2::new(4.5, -4.5)], s);
        }
    }
}

/// A puzzle piece of sorts: a plugin.
pub fn plugin(p: &egui::Painter, c: Pos2, col: Color32) {
    let s = Stroke::new(1.5, col);
    p.rect_stroke(Rect::from_center_size(c + Vec2::new(-1.0, 1.0), Vec2::splat(11.0)), 2.0, s, egui::StrokeKind::Middle);
    p.circle_stroke(c + Vec2::new(4.5, -4.5), 2.5, s);
}

/// A panel item's symbol, by id.
pub fn item(p: &egui::Painter, id: &str, c: Pos2, col: Color32, accent: Color32, quick_icon: crate::config::QuickIcon) {
    match id {
        "launcher" => grid(p, c, col),
        "workspaces" => pills(p, c, col, accent),
        "window-title" => title(p, c, col),
        "app-menu" => rivet(p, c, col, accent),
        "clock" => clock(p, c, col),
        "media" => play(p, c, true, col),
        "system" => chip(p, c, col),
        "volume" => speaker(p, c + Vec2::new(1.5, 0.0), false, col),
        "brightness" => sun(p, c, col),
        "network" => wifi(p, c, col),
        "bluetooth" => bluetooth(p, c, col, true),
        "ai" => spark(p, c, col),
        "softcore" => columns(p, c, col),
        "weather" => crate::weather_ui::icon(p, c, 18.0, crate::weather::Sky::PartlyCloudy, true, col, accent),
        "battery" => battery(p, c, BATTERY, 70, false, col),
        "notifications" => bell(p, c, col, false),
        "clipboard" => clipboard(p, c, col),
        "keyboard" => keyboard(p, c, col),
        "input-source" => {
            p.text(c, egui::Align2::CENTER_CENTER, "あ", rivet_look::fonts::ui_font(13.0), col);
        }
        "wallpaper" => picture(p, c, col),
        "quick-settings" => quick(p, c, col, quick_icon),
        "power" => power(p, c, col),
        "tray" => tray(p, c, col, accent),
        "dock" => dock(p, c, col, accent),
        s if s.starts_with("spacer") => {
            // Room between two ends.
            let st = Stroke::new(1.5, col);
            for x in [-6.5, 6.5] {
                p.line_segment([c + Vec2::new(x, -5.0), c + Vec2::new(x, 5.0)], st);
            }
            p.line_segment([c + Vec2::new(-3.5, 0.0), c + Vec2::new(3.5, 0.0)], Stroke::new(1.5, col.gamma_multiply(0.55)));
        }
        _ => plugin(p, c, col),
    }
}

/// A framed picture: the sun over two hills.
pub fn picture(p: &egui::Painter, c: Pos2, col: Color32) {
    let s = Stroke::new(1.5, col);
    let r = Rect::from_center_size(c, Vec2::new(16.0, 13.0));
    p.rect_stroke(r, 2.0, s, egui::StrokeKind::Middle); // check-app: allow (the frame of a symbol)
    p.circle_filled(c + Vec2::new(-3.5, -2.5), 1.6, col);
    p.add(Shape::line(vec![c + Vec2::new(-7.0, 5.0), c + Vec2::new(-2.0, 0.5), c + Vec2::new(1.0, 3.0), c + Vec2::new(4.0, 0.0), c + Vec2::new(7.5, 3.5)], s));
}

/// A package: a box seen from above a corner, `r` from its middle to a point.
pub fn package(p: &egui::Painter, c: Pos2, r: f32, col: Color32) {
    let s = Stroke::new((r * 0.22).clamp(1.0, 1.5), col);
    let (w, h) = (r * 0.87, r * 0.5);
    let top = c + Vec2::new(0.0, -r);
    let (ur, lr, bot) = (c + Vec2::new(w, -h), c + Vec2::new(w, h), c + Vec2::new(0.0, r));
    let (ll, ul) = (c + Vec2::new(-w, h), c + Vec2::new(-w, -h));
    p.add(Shape::closed_line(vec![top, ur, lr, bot, ll, ul], s));
    // The edges that meet at the near corner.
    p.line_segment([ul, c], s);
    p.line_segment([ur, c], s);
    p.line_segment([c, bot], s);
}
