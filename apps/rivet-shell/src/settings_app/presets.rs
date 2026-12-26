//! Simple view's presets: a few named choices that each set several settings at once. A
//! preset writes the same keys the Advanced controls write, and nothing of its own: which one
//! is on is read off the values, and a row shows Custom while they match none.

use eframe::egui;
use rivet_i18n::t;

use super::panel_editor::segmented_rows;
use crate::config::{Along, Settings};
use crate::panels::PanelCfg;
use crate::style::{BASE, Resolved, Role, Style};

/// A row of named choices, with Custom after them while the values match none of them.
/// Gives the choice picked, which the caller then writes.
pub(super) fn row(ui: &mut egui::Ui, names: &[&str], matched: Option<usize>) -> Option<usize> {
    row_within(ui, names, matched, f32::INFINITY)
}

/// [`row`] going on to further rows rather than past `width`.
pub(super) fn row_within(ui: &mut egui::Ui, names: &[&str], matched: Option<usize>, width: f32) -> Option<usize> {
    let mut choices: Vec<(Option<usize>, &str)> = names.iter().enumerate().map(|(i, n)| (Some(i), words(n))).collect();
    if matched.is_none() {
        choices.push((None, t!("set-presets-custom")));
    }
    let mut picked = matched;
    let r = segmented_rows(ui, &mut picked, &choices, width);
    if matched.is_none() {
        r.on_hover_text(t!("set-presets-changed-in-advanced-pick-one-to-use-it-instead"));
    }
    picked.filter(|_| picked != matched)
}

/// The first of \`choices\` that \`is\` says the values match.
fn find<T>(choices: &[T], is: impl Fn(&T) -> bool) -> Option<usize> {
    choices.iter().position(is)
}

const fn shape(radius: f32, opacity: f32, border: Option<bool>, attach: bool) -> Style {
    Style { radius: Some(radius), opacity: Some(opacity), fill: None, tint: None, highlight: None, border, attach: Some(attach) }
}

/// The looks a panel, the dock or a notification can take: corners, opacity, outline, popups.
pub(super) const SOLID: Style = shape(10.0, 1.0, None, true);
pub(super) const GLASSY: Style = shape(18.0, 0.7, None, false);
pub(super) const FLAT: Style = shape(0.0, 1.0, Some(false), true);
/// A panel alone can go clear.
pub(super) const CLEAR: Style = Style { radius: None, opacity: Some(0.0), fill: None, tint: None, highlight: None, border: Some(false), attach: None };

fn same_shape(a: Resolved, b: Resolved) -> bool {
    (a.radius - b.radius).abs() < 0.5 && (a.opacity - b.opacity).abs() < 0.005 && a.border == b.border && a.attach == b.attach
}

fn with_shape(own: Style, s: Style) -> Style {
    Style { radius: s.radius, opacity: s.opacity, border: s.border, attach: s.attach, ..own }
}

fn shape_is_empty(s: &Style) -> bool {
    s.radius.is_none() && s.opacity.is_none() && s.border.is_none() && s.attach.is_none()
}

/// Appearance's look for every panel and the dock, with the blur behind them.
pub(super) const PANEL_LOOKS: [&str; 4] = ["Default", "Solid", "Glassy", "Flat"];
const PANEL_LOOK: [(Style, bool); 4] = [(Style { radius: None, opacity: None, fill: None, tint: None, highlight: None, border: None, attach: None }, true), (SOLID, false), (GLASSY, true), (FLAT, false)];

pub(super) fn panel_look(s: &Settings) -> Option<usize> {
    find(&PANEL_LOOK, |(p, blur)| same_shape(s.look.on(BASE), p.on(BASE)) && s.blur == *blur)
}

pub(super) fn set_panel_look(s: &mut Settings, i: usize) {
    let (p, blur) = PANEL_LOOK[i];
    s.look = with_shape(s.look, p);
    s.blur = blur;
}

/// A look of its own over Appearance's: the dock's, the notifications', a panel's.
pub(super) fn own_looks(clear: bool) -> Vec<&'static str> {
    if clear { vec!["Like Appearance", "Solid", "Glassy", "Flat", "Clear"] } else { vec!["Like Appearance", "Solid", "Glassy", "Flat"] }
}

pub(super) fn own_look(own: &Style, parent: Resolved, clear: bool) -> Option<usize> {
    if shape_is_empty(own) {
        return Some(0);
    }
    let now = own.on(parent);
    let mut looks = vec![SOLID, GLASSY, FLAT];
    if clear {
        looks.push(CLEAR);
    }
    find(&looks, |p| same_shape(now, p.on(parent))).map(|i| i + 1)
}

pub(super) fn set_own_look(own: &mut Style, i: usize) {
    *own = with_shape(*own, [Style::default(), SOLID, GLASSY, FLAT, CLEAR][i]);
}

/// The panels' and dock's colors: background, how much of it, and the highlight.
pub(super) const PANEL_COLORS: [&str; 3] = ["Plain", "Tinted", "Bold"];
const PANEL_COLOR: [(Option<Role>, Option<f32>, Option<Role>); 3] = [(None, None, None), (Some(Role::PrimaryContainer), Some(0.4), Some(Role::Primary)), (Some(Role::Primary), Some(0.85), Some(Role::SurfaceHighest))];

pub(super) fn panel_colors(s: &Settings) -> Option<usize> {
    let now = s.look.on(BASE);
    find(&PANEL_COLOR, |(f, t, h)| {
        let want = Style { fill: *f, tint: *t, highlight: *h, ..Style::default() }.on(BASE);
        now.fill == want.fill && now.highlight == want.highlight && (now.fill == Role::Surface || (now.tint - want.tint).abs() < 0.03)
    })
}

pub(super) fn set_panel_colors(s: &mut Settings, i: usize) {
    (s.look.fill, s.look.tint, s.look.highlight) = PANEL_COLOR[i];
}

/// Which surfaces get an outline: panels and the dock, pop-ups and menus, windows.
pub(super) const OUTLINES: [&str; 3] = ["On", "Pop-ups Only", "Off"];
const OUTLINE: [(bool, bool, bool); 3] = [(true, true, true), (false, true, true), (false, false, false)];

pub(super) fn outlines(s: &Settings, softcore: bool) -> Option<usize> {
    find(&OUTLINE, |(p, u, w)| s.border_panels == *p && s.border_popups == *u && (!softcore || s.border_windows == *w))
}

pub(super) fn set_outlines(s: &mut Settings, i: usize) {
    (s.border_panels, s.border_popups, s.border_windows) = OUTLINE[i];
}

/// Window Look: gaps in and out, border, corners, unfocused opacity, shadows.
pub(super) const WINDOWS: [&str; 4] = ["Snug", "Comfy", "Roomy", "No Gaps"];
const WINDOW: [(u32, u32, u32, u32, f32, bool); 4] = [(2, 4, 1, 4, 1.0, false), (6, 12, 2, 10, 1.0, true), (14, 28, 3, 16, 0.92, true), (0, 0, 1, 0, 1.0, false)];

pub(super) fn windows(s: &Settings) -> Option<usize> {
    find(&WINDOW, |w| (s.comp_gaps_in, s.comp_gaps_out, s.comp_border, s.comp_radius) == (w.0, w.1, w.2, w.3) && (s.comp_inactive_opacity - w.4).abs() < 0.005 && s.comp_shadows == w.5)
}

pub(super) fn set_windows(s: &mut Settings, i: usize) {
    let w = WINDOW[i];
    (s.comp_gaps_in, s.comp_gaps_out, s.comp_border, s.comp_radius, s.comp_inactive_opacity, s.comp_shadows) = w;
}

/// matugen's scheme and contrast.
pub(super) const COLOR_STYLES: [&str; 5] = ["Gentle", "Vivid", "Expressive", "Muted", "Mono"];
const COLOR_STYLE: [(&str, f32); 5] = [("scheme-tonal-spot", 0.0), ("scheme-vibrant", 0.2), ("scheme-expressive", 0.0), ("scheme-neutral", -0.2), ("scheme-monochrome", 0.0)];

pub(super) fn color_style(s: &Settings) -> Option<usize> {
    find(&COLOR_STYLE, |(t, c)| s.scheme_type == *t && (s.matugen_contrast - c).abs() < 0.025)
}

pub(super) fn set_color_style(s: &mut Settings, i: usize) {
    let (t, c) = COLOR_STYLE[i];
    (s.scheme_type, s.matugen_contrast) = (t.to_string(), c);
}

/// The surface behind everything, with an accent of its own or not.
pub(super) const SURFACES: [&str; 2] = ["Plain", "Tinted"];

pub(super) fn surface(s: &Settings) -> Option<usize> {
    if s.surface_dark.is_some() || s.surface_light.is_some() {
        return None;
    }
    Some(s.surface_tint as usize)
}

pub(super) fn set_surface(s: &mut Settings, i: usize) {
    (s.surface_dark, s.surface_light, s.surface_tint) = (None, None, i == 1);
}

/// Glass's clarity, blur, edge, see-through lists and sheen. Its tint and Reduce
/// transparency stay their own controls.
pub(super) const GLASSES: [&str; 3] = ["Frosted", "Clear", "Misty"];
const GLASS: [(u8, u8, u8, bool, bool); 3] = [(40, 8, 35, false, false), (70, 5, 50, true, true), (20, 10, 25, false, false)];

pub(super) fn glass(g: &rivet_look::glass::Glass) -> Option<usize> {
    find(&GLASS, |p| (g.clarity, g.blur, g.edge, g.content, g.sheen) == *p)
}

pub(super) fn set_glass(g: &mut rivet_look::glass::Glass, i: usize) {
    (g.clarity, g.blur, g.edge, g.content, g.sheen) = GLASS[i];
}

/// A panel's thickness, room between items, distance from the edge and room before windows.
pub(super) const PANEL_SIZES: [&str; 3] = ["Compact", "Regular", "Roomy"];
/// Size, spacing, offset and gap (None: the panel's own default).
type PanelSpace = (Option<u32>, Option<u32>, Option<u32>, Option<u32>);
const PANEL_SIZE: [PanelSpace; 3] = [(Some(30), Some(0), Some(4), Some(4)), (None, None, None, None), (Some(44), Some(6), Some(10), Some(8))];
/// What the panel takes when they're not set (see \`PanelCfg\`).
const PANEL_DEFAULT: (u32, u32, u32, u32) = (36, 2, 6, 6);

pub(super) fn panel_size(p: &PanelCfg) -> Option<usize> {
    let d = PANEL_DEFAULT;
    let now = (p.size.unwrap_or(d.0), p.spacing.unwrap_or(d.1), p.offset.unwrap_or(d.2), p.gap.unwrap_or(d.3));
    find(&PANEL_SIZE, |w| {
        let w = (w.0.unwrap_or(d.0), w.1.unwrap_or(d.1), w.2.unwrap_or(d.2), w.3.unwrap_or(d.3));
        // An edge-to-edge panel sits on the edge, so only its size and spacing count.
        (now.0, now.1) == (w.0, w.1) && (!p.floating || (now.2, now.3) == (w.2, w.3))
    })
}

pub(super) fn set_panel_size(p: &mut PanelCfg, i: usize) {
    let w = PANEL_SIZE[i];
    (p.size, p.spacing) = (w.0, w.1);
    if p.floating {
        (p.offset, p.gap) = (w.2, w.3);
    }
}

/// How much of its edge a panel takes.
pub(super) const LENGTHS: [&str; 3] = ["Full", "Fit", "Half"];

pub(super) fn length(p: &PanelCfg) -> Option<usize> {
    if p.length >= 100 {
        Some(0)
    } else if p.fits() {
        Some(1)
    } else if p.length == 50 && p.along == Along::Center {
        Some(2)
    } else {
        None
    }
}

pub(super) fn set_length(p: &mut PanelCfg, i: usize) {
    match i {
        0 => p.length = 100,
        1 => (p.length, p.along) = (crate::panels::FIT, Along::Center),
        _ => (p.length, p.along) = (50, Along::Center),
    }
}

/// When the screen dims, locks, turns off and the computer suspends, in seconds (0: never).
pub(super) const TIMINGS: [&str; 4] = ["Battery Saver", "Balanced", "Relaxed", "Lock Only"];
const TIMING: [(u32, u32, u32, u32); 4] = [(60, 120, 180, 900), (240, 300, 600, 0), (600, 900, 1200, 0), (0, 600, 0, 0)];

pub(super) fn timing(s: &Settings) -> Option<usize> {
    find(&TIMING, |t| (s.idle_dim, s.idle_lock, s.idle_screen_off, s.idle_suspend) == *t)
}

pub(super) fn set_timing(s: &mut Settings, i: usize) {
    (s.idle_dim, s.idle_lock, s.idle_screen_off, s.idle_suspend) = TIMING[i];
}

/// What the lock screen shows: the date, your picture and name, the battery, what's playing,
/// and the power buttons.
pub(super) const LOCK_SHOWS: [&str; 3] = ["Everything", "Essentials", "Clock Only"];
const LOCK_SHOW: [(bool, bool, bool, bool, bool); 3] = [(true, true, true, true, true), (true, true, true, false, false), (false, false, false, false, false)];

pub(super) fn lock_shows(s: &Settings) -> Option<usize> {
    find(&LOCK_SHOW, |t| (s.lock_date, s.lock_user, s.lock_battery, s.lock_media, s.lock_power) == *t)
}

pub(super) fn set_lock_shows(s: &mut Settings, i: usize) {
    (s.lock_date, s.lock_user, s.lock_battery, s.lock_media, s.lock_power) = LOCK_SHOW[i];
}

/// The lock screen's wallpaper: blurred, and how much darker.
pub(super) const LOCK_WALLS: [&str; 3] = ["Sharp", "Blurred", "Dark"];
const LOCK_WALL: [(bool, u8); 3] = [(false, 0), (true, 25), (true, 60)];

pub(super) fn lock_wall(s: &Settings) -> Option<usize> {
    find(&LOCK_WALL, |t| (s.lock_blur, s.lock_dim) == *t)
}

pub(super) fn set_lock_wall(s: &mut Settings, i: usize) {
    (s.lock_blur, s.lock_dim) = LOCK_WALL[i];
}

/// How long the wallpaper's transition takes, in milliseconds.
pub(super) const WALL_SPEEDS: [&str; 3] = ["Slow", "Smooth", "Snappy"];
const WALL_SPEED: [u32; 3] = [1500, 600, 300];

pub(super) fn wall_speed(s: &Settings) -> Option<usize> {
    find(&WALL_SPEED, |ms| s.wall_transition_ms == *ms)
}

pub(super) fn set_wall_speed(s: &mut Settings, i: usize) {
    s.wall_transition_ms = WALL_SPEED[i];
}

/// The dock's icons, in points.
pub(super) const DOCK_SIZES: [&str; 3] = ["Small", "Medium", "Large"];
const DOCK_SIZE: [f32; 3] = [36.0, 44.0, 56.0];

pub(super) fn dock_size(s: &Settings) -> Option<usize> {
    find(&DOCK_SIZE, |pt| (s.dock_icon - pt).abs() < 0.5)
}

pub(super) fn set_dock_size(s: &mut Settings, i: usize) {
    s.dock_icon = DOCK_SIZE[i];
}

/// The launcher's size with its icons, the rows and columns left to the size.
pub(super) const LAUNCH_SIZES: [&str; 3] = ["Small", "Medium", "Large"];
const LAUNCH_SIZE: [(crate::config::LaunchSize, u32); 3] = [(crate::config::LaunchSize::Small, 34), (crate::config::LaunchSize::Medium, 42), (crate::config::LaunchSize::Large, 52)];

pub(super) fn launch_size(s: &Settings) -> Option<usize> {
    find(&LAUNCH_SIZE, |(size, icon)| s.launch_size == *size && s.launch_icon == *icon && s.launch_rows == 0 && s.launch_cols == 0)
}

pub(super) fn set_launch_size(s: &mut Settings, i: usize) {
    (s.launch_size, s.launch_icon) = LAUNCH_SIZE[i];
    (s.launch_rows, s.launch_cols) = (0, 0);
}

/// How long notifications stay, and how many show at once.
pub(super) const NOTE_STAYS: [&str; 3] = ["Brief", "Usual", "Long"];
const NOTE_STAY: [(u32, usize); 3] = [(4, 3), (6, 4), (15, 6)];

pub(super) fn note_stay(s: &Settings) -> Option<usize> {
    find(&NOTE_STAY, |(secs, max)| s.note_secs == *secs && s.note_max == *max)
}

pub(super) fn set_note_stay(s: &mut Settings, i: usize) {
    let (secs, max) = NOTE_STAY[i];
    (s.note_secs, s.note_max) = (secs, max);
}

/// The browser's accent, lighter or darker.
pub(super) const ACCENT_SHADES: [&str; 3] = ["As It Is", "Lighter", "Darker"];
const ACCENT_SHADE: [i32; 3] = [0, 30, -30];

pub(super) fn accent_shade(s: &Settings) -> Option<usize> {
    find(&ACCENT_SHADE, |v| s.browser_accent_shade == *v)
}

pub(super) fn set_accent_shade(s: &mut Settings, i: usize) {
    s.browser_accent_shade = ACCENT_SHADE[i];
}

/// The browser in the windows' color, as it is or darker.
pub(super) const WINDOW_SHADES: [&str; 2] = ["As It Is", "Darker"];
const WINDOW_SHADE: [u32; 2] = [0, 40];

pub(super) fn window_shade(s: &Settings) -> Option<usize> {
    find(&WINDOW_SHADE, |v| s.browser_darker == *v)
}

pub(super) fn set_window_shade(s: &mut Settings, i: usize) {
    s.browser_darker = WINDOW_SHADE[i];
}

/// A preset of Softcore's: named choices, each a value for each of the same keys.
pub(super) struct Softcore {
    pub group: &'static str,
    pub label: &'static str,
    pub keys: &'static [&'static str],
    /// Each choice's name and values, in \`keys\`' order. A value of None leaves its key as it is.
    pub choices: &'static [(&'static str, &'static [Option<&'static str>])],
}

/// Softcore's settings Simple shows as they are.
pub(super) const SOFTCORE_KEPT: &[&str] = &["title_bars", "snap", "lid_off_when_docked", "layout", "scroll", "mod", "xkb_layout", "xkb_variant", "tap_to_click", "natural_scroll", "session_restore", "touch_edge_top", "touch_edge_bottom", "pen_output", "pen_button_1", "pen_button_2"];

/// A preset's words in the person's language (`preset-SLUG`), from the English the table keeps.
pub(super) fn words(en: &str) -> &str {
    crate::I18N.get(&format!("preset-{}", rivet_i18n::slug(en))).unwrap_or(en)
}

pub(super) const SOFTCORE: &[Softcore] = &[
    Softcore { group: "Windows", label: "Shadows", keys: &["shadow_size", "shadow_offset", "shadow_opacity"], choices: &[("Subtle", &[Some("14"), Some("4"), Some("0.25")]), ("Soft", &[Some("28"), Some("7"), Some("0.4")]), ("Deep", &[Some("48"), Some("12"), Some("0.55")])] },
    Softcore { group: "Windows", label: "Blur", keys: &["blur", "blur_strength"], choices: &[("Off", &[Some("false"), None]), ("Light", &[Some("true"), Some("3")]), ("Medium", &[Some("true"), Some("5")]), ("Heavy", &[Some("true"), Some("8")])] },
    Softcore { group: "Columns", label: "A new column", keys: &["default_width"], choices: &[("A Third", &[Some("0.3333")]), ("Half", &[Some("0.5")]), ("Two Thirds", &[Some("0.6667")])] },
    Softcore { group: "Motion", label: "Animations", keys: &["animations", "animation_speed"], choices: &[("Off", &[Some("false"), None]), ("Smooth", &[Some("true"), Some("1")]), ("Snappy", &[Some("true"), Some("1.75")])] },
    Softcore { group: "Keyboard", label: "Key repeat", keys: &["repeat_delay", "repeat_rate"], choices: &[("Slow", &[Some("800"), Some("20")]), ("Usual", &[Some("600"), Some("25")]), ("Fast", &[Some("300"), Some("40")])] },
    Softcore { group: "Pointer", label: "Cursor size", keys: &["cursor_size"], choices: &[("Small", &[Some("24")]), ("Medium", &[Some("32")]), ("Large", &[Some("48")])] },
];

/// Whether a value as Softcore lists it is the preset's: numbers by value.
pub(super) fn same_value(now: &str, want: &str) -> bool {
    match (now.trim().parse::<f64>(), want.parse::<f64>()) {
        (Ok(a), Ok(b)) => (a - b).abs() < 0.001,
        _ => now.trim() == want,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each choice, once written, is the one the row shows; a new setup shows the defaults'.
    #[test]
    fn choices_round_trip() {
        let fresh = Settings::default();
        assert_eq!(panel_look(&fresh), Some(0));
        assert_eq!(panel_colors(&fresh), Some(0));
        assert_eq!(outlines(&fresh, true), Some(1));
        assert_eq!(windows(&fresh), Some(1));
        assert_eq!(color_style(&fresh), Some(0));
        assert_eq!(surface(&fresh), Some(fresh.surface_tint as usize));
        assert_eq!(timing(&fresh), Some(1));
        assert_eq!(lock_shows(&fresh), Some(0));
        assert_eq!(lock_wall(&fresh), Some(1));
        assert_eq!(wall_speed(&fresh), Some(1));
        assert_eq!(dock_size(&fresh), Some(1));
        assert_eq!(launch_size(&fresh), Some(1));
        assert_eq!(note_stay(&fresh), Some(1));
        assert_eq!(accent_shade(&fresh), Some(0));
        assert_eq!(window_shade(&fresh), Some(0));
        assert_eq!(glass(&rivet_look::glass::DEFAULT), Some(0));
        let each = |n: usize, set: &dyn Fn(&mut Settings, usize), get: &dyn Fn(&Settings) -> Option<usize>| {
            for i in 0..n {
                let mut s = Settings::default();
                set(&mut s, i);
                assert_eq!(get(&s), Some(i));
            }
        };
        each(PANEL_LOOKS.len(), &set_panel_look, &panel_look);
        each(PANEL_COLORS.len(), &set_panel_colors, &panel_colors);
        each(OUTLINES.len(), &set_outlines, &|s| outlines(s, true));
        each(WINDOWS.len(), &set_windows, &windows);
        each(COLOR_STYLES.len(), &set_color_style, &color_style);
        each(SURFACES.len(), &set_surface, &surface);
        each(TIMINGS.len(), &set_timing, &timing);
        each(LOCK_SHOWS.len(), &set_lock_shows, &lock_shows);
        each(LOCK_WALLS.len(), &set_lock_wall, &lock_wall);
        each(WALL_SPEEDS.len(), &set_wall_speed, &wall_speed);
        each(DOCK_SIZES.len(), &set_dock_size, &dock_size);
        each(LAUNCH_SIZES.len(), &set_launch_size, &launch_size);
        each(NOTE_STAYS.len(), &set_note_stay, &note_stay);
        each(ACCENT_SHADES.len(), &set_accent_shade, &accent_shade);
        each(WINDOW_SHADES.len(), &set_window_shade, &window_shade);
        for i in 0..GLASSES.len() {
            let mut g = rivet_look::glass::DEFAULT;
            set_glass(&mut g, i);
            assert_eq!(glass(&g), Some(i));
        }
    }

    #[test]
    fn own_looks_round_trip() {
        let parent = Settings::default().base_look();
        for clear in [false, true] {
            for i in 0..own_looks(clear).len() {
                let mut own = Style::default();
                set_own_look(&mut own, i);
                assert_eq!(own_look(&own, parent, clear), Some(i));
            }
        }
    }

    #[test]
    fn panel_presets_round_trip() {
        for i in 0..PANEL_SIZES.len() {
            let mut p = PanelCfg::default();
            set_panel_size(&mut p, i);
            assert_eq!(panel_size(&p), Some(i));
        }
        assert_eq!(panel_size(&PanelCfg::default()), Some(1));
        for i in 0..LENGTHS.len() {
            let mut p = PanelCfg::default();
            set_length(&mut p, i);
            assert_eq!(length(&p), Some(i));
        }
    }

    /// A value changed by hand matches no choice, so the row shows Custom.
    #[test]
    fn tweaked_is_custom() {
        let mut s = Settings { comp_gaps_in: 7, ..Settings::default() };
        assert_eq!(windows(&s), None);
        s.look.radius = Some(3.0);
        assert_eq!(panel_look(&s), None);
        s.idle_dim = 77;
        assert_eq!(timing(&s), None);
    }

    /// Softcore's presets name only its keys, with a value for each.
    #[test]
    fn softcore_presets_are_whole() {
        for p in SOFTCORE {
            for (name, values) in p.choices {
                assert_eq!(values.len(), p.keys.len(), "{} {name}", p.label);
            }
            assert!(p.keys.iter().all(|k| !SOFTCORE_KEPT.contains(k)));
        }
        assert!(same_value("1.0", "1") && same_value(" 0.4", "0.40") && !same_value("1.25", "1") && same_value("true", "true"));
    }
}
