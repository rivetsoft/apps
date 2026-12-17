//! Modern, Retro or Glass: the desktop-wide style every Rivet app and Rivet Shell follow. Modern
//! is the apps' usual look; Retro is the website's: ink outlines, hard offset shadows, headings
//! on small tilted tags and the theme's colors used boldly; Glass is Modern with see-through
//! surfaces (`glass`, docs/glass.md).
//!
//! The desktop's choice is the line `style=modern|retro|glass` in `~/.config/rivet/look`, a
//! key=value file that skips keys it doesn't know (Rivet Shell's Settings writes it; it can be
//! edited by hand, and no file means Modern). An app's own settings may hold
//! `style=follow|modern|retro|glass`, which [`current`] resolves against the desktop's. The file is
//! watched with the desktop's colors (`palette::load` lists it), so a change restyles running
//! apps.

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::SystemTime;

use eframe::egui::{
    self, Color32,
    ecolor::{self, Hsva},
};
use rivet_xdg::places;

/// A new style goes in ALL and in the `styles` file beside Cargo.toml, which tools read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Style {
    #[default]
    Modern,
    Retro,
    /// Modern in every shape, size and word, with see-through surfaces over a blur of what is
    /// behind (`glass`).
    Glass,
    /// Exploration: 8-bit corners, dithered shadows, pixel-font headings (`pixel`).
    Pixel,
    /// Exploration: flat grays, no shadows or motion, the accent optional (`mono`).
    Mono,
    /// Exploration: navy and cyan, a fine grid, drawing marks and monospace labels (`blueprint`).
    Blueprint,
}

impl Style {
    pub const ALL: [Style; 6] = [Style::Modern, Style::Retro, Style::Glass, Style::Pixel, Style::Mono, Style::Blueprint];

    /// Its word in a settings file.
    pub fn name(self) -> &'static str {
        match self {
            Style::Modern => "modern",
            Style::Retro => "retro",
            Style::Glass => "glass",
            Style::Pixel => "pixel",
            Style::Mono => "mono",
            Style::Blueprint => "blueprint",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Style::Modern => "Modern",
            Style::Retro => "Retro",
            Style::Glass => "Glass",
            Style::Pixel => "Pixel",
            Style::Mono => "Mono",
            Style::Blueprint => "Blueprint",
        }
    }

    pub fn parse(v: &str) -> Option<Style> {
        Style::ALL.into_iter().find(|s| s.name().eq_ignore_ascii_case(v.trim()))
    }
}

/// An app's own `style=` value: `follow` (or anything else) is None, following the desktop.
pub fn parse_override(v: &str) -> Option<Style> {
    Style::parse(v)
}

/// The word for an app's own `style=` line.
pub fn override_name(o: Option<Style>) -> &'static str {
    o.map_or("follow", Style::name)
}

/// The desktop's look file.
pub fn path() -> PathBuf {
    places::config_home().join("rivet/look")
}

/// The style in a look file's text (Modern when it names none).
pub fn parse_file(text: &str) -> Style {
    text.lines().filter_map(|l| l.split_once('=')).filter(|(k, _)| k.trim() == "style").find_map(|(_, v)| Style::parse(v)).unwrap_or_default()
}

/// How strong Retro's lines are. Calm keeps the full ink for what is chosen, pressed or
/// pointed at and draws frames and controls in quieter lines; Loud outlines everything in the
/// full ink, as Retro first did. The desktop's choice is the line `retro=calm|loud` in the look
/// file (no line means Calm).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Strength {
    #[default]
    Calm,
    Loud,
}

impl Strength {
    pub const ALL: [Strength; 2] = [Strength::Calm, Strength::Loud];

    /// Its word in the look file.
    pub fn name(self) -> &'static str {
        match self {
            Strength::Calm => "calm",
            Strength::Loud => "loud",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Strength::Calm => "Calm",
            Strength::Loud => "Loud",
        }
    }

    pub fn parse(v: &str) -> Option<Strength> {
        Strength::ALL.into_iter().find(|s| s.name().eq_ignore_ascii_case(v.trim()))
    }
}

/// Retro's strength in a look file's text (Calm when it names none).
pub fn parse_strength(text: &str) -> Strength {
    text.lines().filter_map(|l| l.split_once('=')).filter(|(k, _)| k.trim() == "retro").find_map(|(_, v)| Strength::parse(v)).unwrap_or_default()
}

/// A look file's text with its style set: other lines are kept as they are.
pub fn with_style(text: &str, style: Style) -> String {
    with_line(text, "style", style.name())
}

/// A look file's text with Retro's strength set: other lines are kept as they are.
pub fn with_strength(text: &str, strength: Strength) -> String {
    with_line(text, "retro", strength.name())
}

/// A style's adjustments line split into its `key=value` pairs.
pub(crate) fn pairs(text: &str) -> impl Iterator<Item = (&str, &str)> {
    text.split(';').filter_map(|kv| kv.split_once('=')).map(|(k, v)| (k.trim(), v.trim()))
}

/// An adjustment's on or off (`was` when it is neither).
pub(crate) fn on_off(v: &str, was: bool) -> bool {
    match v {
        "on" | "true" | "1" | "yes" => true,
        "off" | "false" | "0" | "no" => false,
        _ => was,
    }
}

/// A style's adjustments from the look file's `key` line, read again whenever the file changed.
pub(crate) fn cached_line<T: Copy + Default>(cache: &Mutex<Option<(Option<SystemTime>, T)>>, key: &str, parse: fn(&str) -> T) -> T {
    let p = path();
    let t = std::fs::metadata(&p).and_then(|m| m.modified()).ok();
    let mut cached = cache.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((ct, v)) = *cached
        && ct == t
    {
        return v;
    }
    let text = std::fs::read_to_string(&p).unwrap_or_default();
    let v = text.lines().filter_map(|l| l.split_once('=')).find(|(k, _)| k.trim() == key).map(|(_, v)| parse(v)).unwrap_or_default();
    *cached = Some((t, v));
    v
}

/// The adjustments of the style `style`, under its choice on an Appearance page (Glass's are
/// drawn by `glass::adjustments`). True when one changed.
pub fn adjustments(ui: &mut egui::Ui, style: Style, save: bool) -> bool {
    match style {
        Style::Pixel => crate::pixel::adjustments(ui, save),
        Style::Mono => crate::mono::adjustments(ui, save),
        Style::Blueprint => crate::blueprint::adjustments(ui, save),
        Style::Modern | Style::Retro | Style::Glass => false,
    }
}

/// What a style does, in one line under its choice.
pub fn summary(style: Style) -> Option<&'static str> {
    match style {
        Style::Pixel => Some("Pixel draws the shell and every Rivet app with stepped corners, dithered shadows and pixel-font headings."),
        Style::Mono => Some("Mono draws the shell and every Rivet app in flat grays, with no shadows, blur or motion."),
        Style::Blueprint => Some("Blueprint draws the shell and every Rivet app as a technical drawing, on a fine grid."),
        _ => None,
    }
}

/// A heading's font at `size` in the window's style: the pixel font in Pixel, the monospace font
/// in Blueprint, else the interface's.
pub fn heading_font(ctx: &egui::Context, size: f32) -> egui::FontId {
    match of(ctx) {
        Style::Pixel if crate::pixel::of(ctx).is_some_and(|p| p.font) => egui::FontId::new(crate::pixel::heading_size(size), crate::pixel::family()),
        Style::Blueprint => egui::FontId::monospace(size * 0.92),
        _ => crate::fonts::ui_font(size),
    }
}

/// Whether the window's style always outlines its surfaces.
pub fn outlined(ctx: &egui::Context) -> bool {
    matches!(of(ctx), Style::Retro | Style::Pixel | Style::Mono | Style::Blueprint)
}

pub(crate) fn with_line(text: &str, key: &str, value: &str) -> String {
    let line = format!("{key}={value}");
    let mut out: Vec<String> = Vec::new();
    let mut set = false;
    for l in text.lines() {
        if l.split_once('=').is_some_and(|(k, _)| k.trim() == key) {
            if !set {
                out.push(line.clone());
                set = true;
            }
        } else {
            out.push(l.to_string());
        }
    }
    if !set {
        out.push(line);
    }
    out.join("\n") + "\n"
}

/// The style forced for checks and screenshots (`RIVET_STYLE=modern|retro|glass`), if any.
fn forced() -> Option<Style> {
    std::env::var("RIVET_STYLE").ok().and_then(|v| Style::parse(&v))
}

/// Retro's strength forced for checks and screenshots (`RIVET_RETRO=calm|loud`), if any.
fn forced_strength() -> Option<Strength> {
    std::env::var("RIVET_RETRO").ok().and_then(|v| Strength::parse(&v))
}

static DESKTOP: Mutex<Option<(Option<SystemTime>, Style, Strength)>> = Mutex::new(None);

/// The look file's choices, read again whenever the file has changed.
fn file() -> (Style, Strength) {
    let p = path();
    let t = std::fs::metadata(&p).and_then(|m| m.modified()).ok();
    let mut cached = DESKTOP.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((ct, s, r)) = *cached
        && ct == t
    {
        return (s, r);
    }
    let text = std::fs::read_to_string(&p).unwrap_or_default();
    let (s, r) = (parse_file(&text), parse_strength(&text));
    *cached = Some((t, s, r));
    (s, r)
}

/// The desktop's style.
pub fn desktop() -> Style {
    forced().unwrap_or_else(|| file().0)
}

/// How strong the desktop's Retro is.
pub fn strength() -> Strength {
    forced_strength().unwrap_or_else(|| file().1)
}

/// The style an app draws in: its own choice, else the desktop's.
pub fn current(app_override: Option<Style>) -> Style {
    app_override.unwrap_or_else(desktop)
}

/// The style `program` draws in, read from its settings file before it has loaded them: its own
/// `style=` line, else the desktop's.
pub fn of_program(program: &str) -> Style {
    let own = std::fs::read_to_string(rivet_xdg::settings::path(program)).ok().and_then(|text| text.lines().filter_map(|l| l.split_once('=')).find(|(k, _)| k.trim() == "style").and_then(|(_, v)| parse_override(v)));
    current(own)
}

/// Make `style` the desktop's, keeping the rest of the look file.
pub fn set_desktop(style: Style) -> std::io::Result<()> {
    save(|old| with_style(old, style))
}

/// Make `strength` the desktop's Retro strength, keeping the rest of the look file.
pub fn set_strength(strength: Strength) -> std::io::Result<()> {
    save(|old| with_strength(old, strength))
}

pub(crate) fn save(change: impl Fn(&str) -> String) -> std::io::Result<()> {
    let p = path();
    let old = std::fs::read_to_string(&p).unwrap_or_default();
    let new = change(&old);
    if new == old {
        return Ok(());
    }
    if let Some(dir) = p.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = p.with_extension("tmp");
    std::fs::write(&tmp, new)?;
    std::fs::rename(&tmp, &p)
}

/// The style choice in an app's Preferences, the same in every app: Follow the Desktop, Modern,
/// Retro or Glass, with a line saying where the desktop's choice is made. When the window is
/// drawn in Glass, Glass's adjustments follow (the desktop's, shared by every window in Glass),
/// with a line where nothing behind windows is blurred. True when the style changed (a change to
/// Glass's adjustments is saved right away).
pub fn choice(ui: &mut egui::Ui, value: &mut Option<Style>) -> bool {
    let before = *value;
    let mut choices: Vec<(Option<Style>, &str)> = vec![(None, "Follow the Desktop")];
    choices.extend(Style::ALL.into_iter().map(|s| (Some(s), s.label())));
    crate::widgets::segmented(ui, value, &choices);
    ui.add_space(4.0);
    let weak = ui.visuals().weak_text_color();
    let line = |ui: &mut egui::Ui, text: &str| {
        ui.add(egui::Label::new(egui::RichText::new(text).small().color(weak)).wrap());
    };
    line(ui, "The desktop's style is chosen on the Appearance page of Rivet Shell's settings.");
    if current(*value) == Style::Glass {
        if let Some(l) = crate::glass::fallback_line() {
            ui.add_space(2.0);
            line(ui, l);
        }
        ui.add_space(10.0);
        crate::glass::adjustments(ui, true, false);
        ui.add_space(4.0);
        line(ui, "These apply to every Rivet app drawn in Glass.");
    }
    if matches!(current(*value), Style::Pixel | Style::Mono | Style::Blueprint) {
        ui.add_space(10.0);
        adjustments(ui, current(*value), true);
    }
    *value != before
}

/// What a window was last themed with (see `theme::apply`): its style and the three colors
/// Retro uses boldly.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drawn {
    pub style: Style,
    pub accent: Color32,
    pub secondary: Color32,
    pub tertiary: Color32,
}

impl Drawn {
    /// The theme's three colors: the palette's secondary and tertiary when it has them, else made
    /// from the accent (as Rivet Shell makes them).
    pub fn new(style: Style, accent: Color32, secondary: Option<Color32>, tertiary: Option<Color32>) -> Drawn {
        let hsva = Hsva::from(accent);
        let secondary = secondary.unwrap_or_else(|| Color32::from(Hsva { h: (hsva.h + 1.0 / 3.0).fract(), s: hsva.s * 0.7, ..hsva }));
        let tertiary = tertiary.unwrap_or_else(|| Color32::from(Hsva { h: (hsva.h + 1.0 / 6.0).fract(), s: hsva.s * 0.6, v: hsva.v * 0.95, ..hsva }));
        Drawn { style, accent, secondary, tertiary }
    }

    /// The colors in turn, for tags one after another.
    pub fn nth(&self, i: usize) -> Color32 {
        [self.accent, self.secondary, self.tertiary][i % 3]
    }

    /// The colors in turn, clear enough to fill a sticker. A theme's secondary is often a grayed
    /// accent (matugen's is) and its tertiary may sit near another's hue, so a muted one takes
    /// more color and one too close to another turns away from it.
    pub fn bold(&self, i: usize) -> Color32 {
        let near = |a: f32, b: f32| {
            let d = (a - b).abs();
            d.min(1.0 - d) < 1.0 / 12.0
        };
        // Hue, saturation and value of the color as it shows (not in linear light).
        let hsv = |c: Color32| ecolor::hsv_from_rgb([c.r(), c.g(), c.b()].map(|x| x as f32 / 255.0));
        // At least this much color (saturation times value), so no fill reads as gray, and not
        // so dark that the color is lost in it.
        let vivid = |c: Color32, h: f32| {
            let (_, s, v) = hsv(c);
            let v = v.max(0.55);
            let [r, g, b] = ecolor::rgb_from_hsv((h, s.max(0.38 / v), v)).map(|x| (x * 255.0).round() as u8);
            Color32::from_rgb(r, g, b)
        };
        let (a, s, t) = (hsv(self.accent), hsv(self.secondary), hsv(self.tertiary));
        // A gray has no hue of its own to keep.
        let sh = if near(s.0, a.0) || s.1 < 0.08 { (a.0 + 1.0 / 3.0).fract() } else { s.0 };
        let th = [t.0, a.0 + 2.0 / 3.0, a.0 + 0.5, a.0 + 1.0 / 6.0].into_iter().map(f32::fract).find(|h| (t.1 >= 0.08 || *h != t.0) && !near(*h, a.0) && !near(*h, sh)).unwrap_or(t.0);
        [vivid(self.accent, a.0), vivid(self.secondary, sh), vivid(self.tertiary, th)][i % 3]
    }
}

fn drawn_id() -> egui::Id {
    egui::Id::unique("rivet-style-drawn")
}

pub(crate) fn set_drawn(ctx: &egui::Context, d: Drawn) {
    ctx.data_mut(|m| m.insert_temp(drawn_id(), d));
}

/// What the window is themed with now.
pub fn drawn(ctx: &egui::Context) -> Drawn {
    ctx.data(|m| m.get_temp::<Drawn>(drawn_id())).unwrap_or_else(|| Drawn::new(Style::Modern, Color32::from_rgb(0x35, 0x84, 0xe4), None, None))
}

/// The style the window is drawn in.
pub fn of(ctx: &egui::Context) -> Style {
    drawn(ctx).style
}

pub fn retro(ctx: &egui::Context) -> bool {
    of(ctx) == Style::Retro
}

pub fn glass(ctx: &egui::Context) -> bool {
    of(ctx) == Style::Glass
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The styles file lists every style, for tools that don't link this crate (rivet shot).
    #[test]
    fn the_styles_file_lists_every_style() {
        let file: Vec<&str> = include_str!("../styles").lines().filter(|l| !l.is_empty() && !l.starts_with('#')).collect();
        assert_eq!(file, Style::ALL.map(Style::name));
    }

    #[test]
    fn reads_the_style_and_skips_what_it_does_not_know() {
        assert_eq!(parse_file(""), Style::Modern);
        assert_eq!(parse_file("style=retro\n"), Style::Retro);
        assert_eq!(parse_file("future=1\n style = Retro \n"), Style::Retro);
        assert_eq!(parse_file("style=fancy\n"), Style::Modern);
        assert_eq!(parse_file("# a note\nstyle=modern\n"), Style::Modern);
    }

    #[test]
    fn setting_the_style_keeps_the_other_lines() {
        let t = with_style("future=1\nstyle=modern\nother=2\n", Style::Retro);
        assert_eq!(t, "future=1\nstyle=retro\nother=2\n");
        assert_eq!(with_style("", Style::Retro), "style=retro\n");
        for s in Style::ALL {
            assert_eq!(parse_file(&with_style("x=y\n", s)), s);
        }
    }

    #[test]
    fn retro_is_calm_unless_the_file_says_loud() {
        assert_eq!(parse_strength(""), Strength::Calm);
        assert_eq!(parse_strength("style=retro\n"), Strength::Calm);
        assert_eq!(parse_strength("style=retro\n retro = Loud \n"), Strength::Loud);
        assert_eq!(parse_strength("retro=louder\n"), Strength::Calm);
        let t = with_strength("style=retro\nfuture=1\n", Strength::Loud);
        assert_eq!(t, "style=retro\nfuture=1\nretro=loud\n");
        assert_eq!(parse_file(&t), Style::Retro);
        assert_eq!(with_style(&t, Style::Modern), "style=modern\nfuture=1\nretro=loud\n");
        assert_eq!(with_strength(&t, Strength::Calm), "style=retro\nfuture=1\nretro=calm\n");
    }

    #[test]
    fn bold_colors_are_never_gray_and_never_alike() {
        let hsv = |c: Color32| ecolor::hsv_from_rgb([c.r(), c.g(), c.b()].map(|x| x as f32 / 255.0));
        let apart = |a: f32, b: f32| {
            let d = (a - b).abs();
            d.min(1.0 - d) >= 1.0 / 12.0
        };
        let hex = |n: u32| Color32::from_rgb((n >> 16) as u8, (n >> 8) as u8, n as u8);
        // Matugen's dark and light schemes from a blue picture, a theme with a gray secondary,
        // and colors made from the accent.
        let themes = [
            Drawn::new(Style::Retro, hex(0xaac7ff), Some(hex(0xbec6dc)), Some(hex(0xddbce0))),
            Drawn::new(Style::Retro, hex(0x415f91), Some(hex(0x565f71)), Some(hex(0x705575))),
            Drawn::new(Style::Retro, hex(0xb1d18a), Some(hex(0xbfcbad)), Some(hex(0xa0d0cb))),
            Drawn::new(Style::Retro, hex(0xe66100), Some(hex(0x808080)), Some(hex(0xe86a10))),
            Drawn::new(Style::Retro, hex(0x3584e4), None, None),
        ];
        for d in themes {
            let c = [d.bold(0), d.bold(1), d.bold(2)];
            for x in c {
                let (_, s, v) = hsv(x);
                assert!(s * v >= 0.37, "{x:?} of {d:?} is too gray");
            }
            let [a, b, t] = c.map(|x| hsv(x).0);
            assert!(apart(a, b) && apart(a, t) && apart(b, t), "{c:?} of {d:?} are alike");
            assert_eq!(d.bold(3), d.bold(0));
        }
        // A clear color keeps its hue and saturation.
        let d = Drawn::new(Style::Retro, hex(0x3584e4), Some(hex(0x26a269)), Some(hex(0xc061cb)));
        let (got, want) = (d.bold(1), hex(0x26a269));
        assert!((0..3).all(|i| got[i].abs_diff(want[i]) <= 1), "{got:?}");
    }

    #[test]
    fn an_app_choice_wins_and_follow_follows() {
        assert_eq!(parse_override("follow"), None);
        assert_eq!(parse_override("retro"), Some(Style::Retro));
        assert_eq!(parse_override("nonsense"), None);
        for o in [None, Some(Style::Modern), Some(Style::Retro)] {
            assert_eq!(parse_override(override_name(o)), o);
        }
        assert_eq!(current(Some(Style::Retro)), Style::Retro);
        assert_eq!(current(Some(Style::Modern)), Style::Modern);
    }
}
