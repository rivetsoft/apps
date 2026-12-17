//! Glass: Modern in every shape, size and word, with see-through surfaces. What is behind a
//! window or a shell surface shows through it, blurred by the compositor, under a tinted layer
//! that keeps text readable, with a light edge round each surface.
//!
//! The adjustments are one line of the desktop's look file, beside `style=glass` (docs/glass.md):
//! `glass=clarity=40;blur=8;tint=neutral;edge=35;content=off;sheen=off;reduce=off`. A key left out
//! takes its default and unknown keys are skipped. They apply to every window drawn in Glass,
//! whether the desktop chose Glass or only that app did. `RIVET_GLASS` sets them for checks and
//! screenshots, in the same form.
//!
//! How solid each surface is never goes below what keeps its text at 4.5 to 1 over the worst
//! backdrop it can have (`floor`); Clarity runs from solid (0) to that floor (100). A compositor
//! that squeezes the blurred backdrop into a band of lightness (`BAND_DARK`, `BAND_LIGHT`) says so
//! with `RIVET_GLASS_BAND=1` in its clients' environment, and there the worst backdrop is the
//! band's edge; elsewhere it is white (under dark glass) or black (under light glass). Where
//! nothing behind a window is blurred, or with Reduce transparency, surfaces stay nearly solid.

use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::SystemTime;

use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Stroke};

use crate::palette::mix;
use crate::theme::contrast;

/// What tints the glass.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Tint {
    /// The theme's own surface colors.
    #[default]
    Neutral,
    /// The surfaces lean toward the accent.
    Accent,
    /// The surfaces stay neutral and the colors of what is behind come through stronger (the
    /// compositor raises the backdrop's saturation; elsewhere this is Neutral).
    Wallpaper,
}

impl Tint {
    pub const ALL: [Tint; 3] = [Tint::Neutral, Tint::Accent, Tint::Wallpaper];
    pub fn name(self) -> &'static str {
        match self {
            Tint::Neutral => "neutral",
            Tint::Accent => "accent",
            Tint::Wallpaper => "wallpaper",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Tint::Neutral => "Neutral",
            Tint::Accent => "Accent",
            Tint::Wallpaper => "Wallpaper",
        }
    }
    pub fn parse(v: &str) -> Option<Tint> {
        Tint::ALL.into_iter().find(|t| t.name().eq_ignore_ascii_case(v.trim()))
    }
}

/// Glass's adjustments.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Glass {
    /// How much shows through: 0 (solid) to 100 (as clear as the text on it allows).
    pub clarity: u8,
    /// How soft what shows through is: 1 to 10, Softcore's blur strength.
    pub blur: u8,
    pub tint: Tint,
    /// The light edge round each surface: 0 (a faint hairline) to 100.
    pub edge: u8,
    /// Lists, text and fields are glass too, not only the frame round them.
    pub content: bool,
    /// A soft light down from the top of each floating surface.
    pub sheen: bool,
    /// Surfaces stay nearly solid, keeping Glass's edge and tint.
    pub reduce: bool,
}

/// The default: frosted surfaces, a thin even edge, content on solid sheets.
pub const DEFAULT: Glass = Glass { clarity: 40, blur: 8, tint: Tint::Neutral, edge: 35, content: false, sheen: false, reduce: false };

impl Default for Glass {
    fn default() -> Glass {
        DEFAULT
    }
}

/// The band of lightness (0 to 1, as shown) a banding compositor squeezes the blurred backdrop
/// into under a dark glass surface, and under a light one.
pub const BAND_DARK: (f32, f32) = (0.0, 0.5);
pub const BAND_LIGHT: (f32, f32) = (0.75, 1.0);

/// How clear each kind of surface gets at full Clarity, as a share of what its text allows: the
/// frame round an app, then a shell's pop-ups and menus (which carry the most text), then content
/// when Glass behind content is on. Windows, menus and pop-ups inside an app stay solid: what is
/// behind them is the app itself, sharp, with nothing to blur it.
pub const FRAME: f32 = 1.0;
pub const POPUP: f32 = 0.6;
pub const CONTENT: f32 = 0.5;

/// The least a surface may be solid where nothing behind it is blurred, or with Reduce
/// transparency.
const NEAR_SOLID: f32 = 0.92;

impl Glass {
    /// Parse `clarity=40;blur=8;tint=neutral;edge=35;content=off;sheen=off;reduce=off`. Unknown keys
    /// and bad values are skipped; numbers are held to their range.
    pub fn parse(text: &str) -> Glass {
        let mut g = DEFAULT;
        let on = |v: &str, was: bool| match v {
            "on" | "true" | "1" | "yes" => true,
            "off" | "false" | "0" | "no" => false,
            _ => was,
        };
        for (k, v) in text.split(';').filter_map(|kv| kv.split_once('=')).map(|(k, v)| (k.trim(), v.trim())) {
            match k {
                "clarity" => g.clarity = v.parse::<u8>().map(|n| n.min(100)).unwrap_or(g.clarity),
                "blur" => g.blur = v.parse::<u8>().map(|n| n.clamp(1, 10)).unwrap_or(g.blur),
                "tint" => g.tint = Tint::parse(v).unwrap_or(g.tint),
                "edge" => g.edge = v.parse::<u8>().map(|n| n.min(100)).unwrap_or(g.edge),
                "content" => g.content = on(v, g.content),
                "sheen" => g.sheen = on(v, g.sheen),
                "reduce" => g.reduce = on(v, g.reduce),
                _ => {}
            }
        }
        g
    }

    /// The line's value, every key written.
    pub fn line(&self) -> String {
        let b = |x: bool| if x { "on" } else { "off" };
        format!("clarity={};blur={};tint={};edge={};content={};sheen={};reduce={}", self.clarity, self.blur, self.tint.name(), self.edge, b(self.content), b(self.sheen), b(self.reduce))
    }
}

/// The look file's Glass line (the default when it has none).
pub fn parse_file(text: &str) -> Glass {
    text.lines().filter_map(|l| l.split_once('=')).find(|(k, _)| k.trim() == "glass").map(|(_, v)| Glass::parse(v)).unwrap_or_default()
}

/// A look file's text with the Glass line set: other lines are kept as they are.
pub fn with_glass(text: &str, g: Glass) -> String {
    crate::style::with_line(text, "glass", &g.line())
}

static FILE: Mutex<Option<(Option<SystemTime>, Glass)>> = Mutex::new(None);

fn path() -> PathBuf {
    crate::style::path()
}

/// The desktop's adjustments: `RIVET_GLASS` when set, else the look file's.
pub fn desktop() -> Glass {
    if let Ok(v) = std::env::var("RIVET_GLASS") {
        return Glass::parse(&v);
    }
    let p = path();
    let t = std::fs::metadata(&p).and_then(|m| m.modified()).ok();
    let mut cached = FILE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((ct, g)) = *cached
        && ct == t
    {
        return g;
    }
    let g = parse_file(&std::fs::read_to_string(&p).unwrap_or_default());
    *cached = Some((t, g));
    g
}

/// Make `g` the desktop's adjustments, keeping the rest of the look file.
pub fn set_desktop(g: Glass) -> std::io::Result<()> {
    crate::style::save(|old| with_glass(old, g))
}

/// Whether the compositor squeezes the blurred backdrop into a band under glass: it says so
/// with `RIVET_GLASS_BAND=1` in its clients' environment.
pub fn banded() -> bool {
    std::env::var("RIVET_GLASS_BAND").as_deref() == Ok("1")
}

/// What shows behind this program's windows: 0 nothing (a solid window, Glass's surfaces drawn
/// solid), 1 what is behind, blurred, 2 what is behind, not blurred.
static BEHIND: AtomicU8 = AtomicU8::new(0);

/// Say that this program's windows are see-through, and whether the compositor blurs what is
/// behind them (`rivet_kit` asks it when the window opens).
pub fn set_blurs(on: bool) {
    BEHIND.store(if on { 1 } else { 2 }, Ordering::Relaxed);
}

/// `RIVET_GLASS_BLUR=0|1` says what is behind for checks: shown unblurred, or blurred.
fn behind() -> u8 {
    match std::env::var("RIVET_GLASS_BLUR").as_deref() {
        Ok("0") => 2,
        Ok("1") => 1,
        _ => BEHIND.load(Ordering::Relaxed),
    }
}

/// Whether this program's windows are see-through. Glass's surfaces are solid in a window that
/// isn't.
pub fn see_through() -> bool {
    behind() != 0
}

/// Whether what is behind this program's windows shows through blurred.
pub fn blurs() -> bool {
    behind() == 1
}

/// What a window themed in Glass depends on beyond its style: the adjustments and what is
/// behind it. Part of a theme's cache key, so a change re-themes it.
pub fn key() -> String {
    format!("{:?}{}", desktop(), behind())
}

/// The worst backdrop for a glass surface: the band's far edge, or white or black.
pub fn worst_backdrop(dark: bool, banded: bool) -> Color32 {
    let (lo, hi) = if dark { BAND_DARK } else { BAND_LIGHT };
    let v = match (dark, banded) {
        (true, true) => hi,
        (false, true) => lo,
        (true, false) => 1.0,
        (false, false) => 0.0,
    };
    Color32::from_gray((v * 255.0).round() as u8)
}

/// `fill` at `alpha` over `under`, as the screen shows it (blended as shown, as egui and the
/// compositors blend).
pub fn over(fill: Color32, alpha: f32, under: Color32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 * alpha + y as f32 * (1.0 - alpha)).round() as u8;
    let f = fill.to_srgba_unmultiplied();
    Color32::from_rgb(l(f[0], under.r()), l(f[1], under.g()), l(f[2], under.b()))
}

/// The least alpha at which `text` on `fill` reads at `want` to 1 over `under`.
pub fn floor(fill: Color32, text: Color32, under: Color32, want: f32) -> f32 {
    (0..=100).map(|i| i as f32 / 100.0).find(|a| contrast(text, over(fill, *a, under)) >= want).unwrap_or(1.0)
}

/// `c` at `alpha`.
pub fn with_alpha(c: Color32, alpha: f32) -> Color32 {
    let [r, g, b, _] = c.to_srgba_unmultiplied();
    Color32::from_rgba_unmultiplied(r, g, b, (alpha.clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// How solid a surface of `fill` carrying `text` is: solid at Clarity 0, at its floor times
/// `share` of the way at 100, nearly solid where nothing is blurred or with Reduce
/// transparency, and solid in a window that isn't see-through.
pub fn alpha(g: &Glass, fill: Color32, text: Color32, dark: bool, share: f32) -> f32 {
    if !see_through() {
        return 1.0;
    }
    alpha_over(g, fill, text, dark, share, blurs(), banded())
}

/// [`alpha`] for a surface over a backdrop its program knows: `blurred` when what is behind it
/// is blurred, `banded` when squeezed into the band. The lock screen's cards sit over its own
/// wallpaper, blurred or not.
pub fn alpha_over(g: &Glass, fill: Color32, text: Color32, dark: bool, share: f32, blurred: bool, banded: bool) -> f32 {
    if g.reduce || !blurred {
        return floor(fill, text, worst_backdrop(dark, false), 4.5).max(NEAR_SOLID);
    }
    let least = floor(fill, text, worst_backdrop(dark, banded), 4.5);
    1.0 - g.clarity as f32 / 100.0 * share * (1.0 - least)
}

/// The adjustments the window was last themed with, when it is drawn in Glass.
pub fn of(ctx: &egui::Context) -> Option<Glass> {
    crate::style::glass(ctx).then(|| ctx.data(|d| d.get_temp::<Glass>(egui::Id::unique("rivet-glass-look"))).unwrap_or_default())
}

pub(crate) fn remember(ctx: &egui::Context, g: Glass) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("rivet-glass-look"), g));
}

/// Glass over Modern's visuals: each surface see-through as far as Clarity and its text allow,
/// tinted, with a light edge, softer and wider shadows, controls drawn as lighter glass on it,
/// and text a step stronger.
pub(crate) fn apply(v: &mut egui::Visuals, g: &Glass, accent: Color32, dark: bool) {
    // Text a step stronger than Modern's: it sits on a moving backdrop, and the stronger it is
    // the clearer its surface can be.
    let strong = if dark { Color32::from_gray(232) } else { Color32::from_gray(18) };
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.fg_stroke.color = mix(w.fg_stroke.color, strong, 0.6);
    }
    let fg = v.text_color();
    let tint = |c: Color32| match g.tint {
        Tint::Accent => mix(c, accent, if dark { 0.24 } else { 0.16 }),
        Tint::Neutral | Tint::Wallpaper => c,
    };
    // Light glass is milky: its surfaces lean to white, so what shows through brightens.
    let milk = |c: Color32| if dark { c } else { mix(c, Color32::WHITE, 0.55) };
    let glassy = |c: Color32, share: f32| {
        let c = tint(c);
        with_alpha(c, alpha(g, c, fg, dark, share))
    };
    let base = v.panel_fill;
    // Secondary text a step closer to the main text: it sits on a moving backdrop.
    v.weak_text_color = Some(mix(fg, base, if dark { 0.3 } else { 0.26 }));
    v.panel_fill = glassy(milk(v.panel_fill), FRAME);
    v.window_fill = tint(milk(v.window_fill));
    if g.content {
        v.extreme_bg_color = glassy(v.extreme_bg_color, CONTENT);
        v.faint_bg_color = glassy(v.faint_bg_color, CONTENT);
        v.text_edit_bg_color = v.text_edit_bg_color.map(|c| glassy(c, CONTENT));
    }
    let e = g.edge as f32 / 100.0;
    v.window_stroke = Stroke::new(1.0, edge(dark, e));
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, with_alpha(fg, if dark { 0.1 } else { 0.12 }));
    // Controls: a lighter pane on the surface, solid, so what is drawn from it (a chosen segment,
    // a hover) keeps the color it is drawn on.
    let pane = |a: f32| mix(tint(base), Color32::WHITE, if dark { a } else { (a * 5.0).min(0.95) });
    v.widgets.inactive.weak_bg_fill = pane(0.08);
    v.widgets.hovered.weak_bg_fill = pane(0.14);
    v.widgets.active.weak_bg_fill = pane(0.2);
    v.widgets.open.weak_bg_fill = pane(0.12);
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, edge(dark, e * 0.6));
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, edge(dark, (e + 0.3).min(1.0)));
    let shade = |y: i8, blur: u8, alpha: u8| egui::Shadow { offset: [0, y], blur, spread: 0, color: Color32::from_black_alpha(alpha) };
    (v.window_shadow, v.popup_shadow) = if dark { (shade(14, 44, 150), shade(6, 22, 110)) } else { (shade(12, 40, 56), shade(5, 18, 36)) };
}

/// The edge round a glass surface at strength `e` (0 to 1): light on dark glass; on light glass
/// a faint dark line, the light being the surface itself.
pub fn edge(dark: bool, e: f32) -> Color32 {
    if dark { with_alpha(Color32::WHITE, 0.06 + 0.22 * e) } else { with_alpha(Color32::BLACK, 0.05 + 0.07 * e) }
}

/// The light inside a floating glass surface: a bright line along its top inner edge fading
/// down its sides, and with Sheen a soft glow down from the top. Draw it after the fill.
pub fn paint_light(p: &egui::Painter, r: Rect, radius: CornerRadius, g: &Glass, dark: bool) {
    let e = g.edge as f32 / 100.0;
    if e <= 0.0 && !g.sheen {
        return;
    }
    let top = if dark { 0.10 + 0.30 * e } else { 0.45 + 0.5 * e };
    let inner = r.shrink(1.0);
    let rr = CornerRadius::from(radius.nw.saturating_sub(1));
    let mut ring = Vec::new();
    egui::epaint::tessellator::path::rounded_rectangle(&mut ring, egui::epaint::RoundedRect::new(inner, egui::epaint::CornerRadiusF32::from(rr)));
    ring.dedup();
    let fade_to = inner.top() + (inner.height() * 0.5).min(48.0);
    let at = |q: Pos2| with_alpha(Color32::WHITE, top * (1.0 - ((q.y - inner.top()) / (fade_to - inner.top()).max(1.0)).clamp(0.0, 1.0)));
    let n = ring.len();
    for i in 0..n {
        let (a, b) = (ring[i], ring[(i + 1) % n]);
        if a.y.min(b.y) > fade_to {
            continue;
        }
        let mut mesh = egui::Mesh::default();
        let d = (b - a).normalized();
        let nrm = egui::Vec2::new(-d.y, d.x) * 0.6;
        for (q, c) in [(a - nrm, at(a)), (b - nrm, at(b)), (b + nrm, at(b)), (a + nrm, at(a))] {
            mesh.colored_vertex(q, c);
        }
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        p.add(egui::Shape::mesh(mesh));
    }
    if g.sheen {
        // A glow down from the top, the shape's own corners kept: a fan from its middle, lit by height.
        let glow_to = r.top() + (r.height() * 0.6).min(90.0);
        let s = if dark { 0.07 + 0.06 * e } else { 0.25 + 0.2 * e };
        let col = |q: Pos2| with_alpha(Color32::WHITE, s * (1.0 - ((q.y - r.top()) / (glow_to - r.top()).max(1.0)).clamp(0.0, 1.0)).powf(1.6));
        let mut ring = Vec::new();
        egui::epaint::tessellator::path::rounded_rectangle(&mut ring, egui::epaint::RoundedRect::new(r, egui::epaint::CornerRadiusF32::from(radius)));
        ring.dedup();
        let mut mesh = egui::Mesh::default();
        let c = Pos2::new(r.center().x, r.top() + (glow_to - r.top()).min(r.height() / 2.0));
        mesh.colored_vertex(c, col(c));
        for q in &ring {
            mesh.colored_vertex(*q, col(*q));
        }
        let m = ring.len() as u32;
        for i in 0..m {
            mesh.add_triangle(0, 1 + i, 1 + (i + 1) % m);
        }
        p.add(egui::Shape::mesh(mesh));
    }
}

/// Glass's adjustments, as every app's Appearance page and Rivet Shell's show them under Style.
/// They are the desktop's, shared by every window drawn in Glass. Sheen shows only with `sheen`,
/// where something draws it (Rivet Shell's surfaces). True when one changed (it is already
/// saved, unless `save` is false, as in screenshots).
pub fn adjustments(ui: &mut egui::Ui, save: bool, sheen: bool) -> bool {
    let mut g = desktop();
    let was = g;
    crate::prefs::grid(ui, "rivet-glass", |ui| {
        ui.add_enabled_ui(!g.reduce, |ui| {
            ui.label("Clarity");
        });
        ui.add_enabled(!g.reduce, egui::Slider::new(&mut g.clarity, 0..=100).suffix("%")).accessible_name("Clarity");
        ui.end_row();
        ui.label("Blur");
        ui.add(egui::Slider::new(&mut g.blur, 1..=10)).accessible_name("Blur");
        ui.end_row();
        ui.label("Tint");
        crate::widgets::segmented(ui, &mut g.tint, &Tint::ALL.map(|t| (t, t.label())));
        ui.end_row();
        ui.label("Edge");
        ui.add(egui::Slider::new(&mut g.edge, 0..=100).suffix("%")).accessible_name("Edge");
        ui.end_row();
    });
    ui.add_space(8.0);
    crate::widgets::switch_row(ui, &mut g.content, true, "See-through lists and fields", "");
    if sheen {
        ui.add_space(6.0);
        crate::widgets::switch_row(ui, &mut g.sheen, true, "Sheen", "A soft light down from the top of panels and pop-ups.");
    }
    ui.add_space(6.0);
    crate::widgets::switch_row(ui, &mut g.reduce, true, "Reduce transparency", "Surfaces stay nearly solid, keeping their edge and tint.");
    if g == was {
        return false;
    }
    if save {
        let _ = set_desktop(g);
    }
    *FILE.lock().unwrap_or_else(|e| e.into_inner()) = Some((None, g));
    true
}

/// The one line under Style where windows are see-through but nothing behind them is blurred,
/// or None.
pub fn fallback_line() -> Option<&'static str> {
    (see_through() && !blurs()).then_some("Glass stays mostly solid here: blur behind windows needs Softcore, Hyprland, niri 26.04 or KWin 6.7, or later.")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_line() {
        assert_eq!(Glass::parse(""), DEFAULT);
        let g = Glass::parse("clarity=120;blur=0;tint=wallpaper;sheen=on;reduce=yes;content=maybe;nonsense=1");
        assert_eq!((g.clarity, g.blur, g.tint, g.sheen, g.reduce, g.content, g.edge), (100, 1, Tint::Wallpaper, true, true, false, DEFAULT.edge));
        let g = Glass { clarity: 70, blur: 3, tint: Tint::Accent, edge: 90, content: true, sheen: true, reduce: false };
        assert_eq!(Glass::parse(&g.line()), g);
        assert_eq!(parse_file("style=glass\nglass=edge=10\n").edge, 10);
        let t = with_glass("style=glass\nfuture=1\n", g);
        assert_eq!(parse_file(&t), g);
        assert!(t.starts_with("style=glass\nfuture=1\nglass="));
    }

    /// Body text on every glass surface reads at 4.5 to 1 over the worst backdrop, at any
    /// clarity, and full clarity reaches the floor exactly.
    #[test]
    fn text_on_glass_always_reads() {
        for dark in [true, false] {
            for banded in [true, false] {
                let under = worst_backdrop(dark, banded);
                let (fill, fg) = if dark { (Color32::from_gray(0x30), Color32::from_gray(210)) } else { (Color32::from_rgb(0xf4, 0xf4, 0xf5), Color32::from_gray(24)) };
                let least = floor(fill, fg, under, 4.5);
                for clarity in [0, 50, 100] {
                    let a = 1.0 - clarity as f32 / 100.0 * (1.0 - least);
                    assert!(contrast(fg, over(fill, a, under)) >= 4.5, "dark {dark} banded {banded} clarity {clarity}");
                }
                assert!(least < 1.0, "dark {dark} banded {banded}: glass would be solid");
            }
        }
    }

    #[test]
    fn mixing_glass_keeps_it_glass() {
        let g = with_alpha(Color32::from_gray(0x30), 0.5);
        let m = mix(g, Color32::WHITE, 0.1);
        assert!(m.a() > g.a() && m.a() < 255);
        assert_eq!(mix(g, Color32::WHITE, 0.5).a(), 255);
        assert_eq!(mix(Color32::BLACK, Color32::WHITE, 0.5), Color32::from_gray(128));
    }
}
