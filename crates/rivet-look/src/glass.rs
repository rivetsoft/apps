//! Glass: Modern in every shape, size and word, with see-through surfaces. What is behind a
//! window or a shell surface shows through it, blurred by the compositor, under a tinted
//! layer that keeps text readable, with a light edge round each surface.
//!
//! The desktop's adjustments are the line `glass=clarity=40;blur=6;tint=neutral;edge=40;content=off;sheen=off` in
//! the look file, beside `style=glass` (a value left out takes the default; a `preset=` word starts
//! from one of the presets). `RIVET_GLASS` sets them for checks and screenshots, in the same form.
//!
//! How solid each surface is comes from Clarity, never less than what keeps the text on it at
//! 4.5 to 1 over the worst backdrop it can have (`floor`). Softcore squeezes the blurred backdrop
//! into a band of lightness under a glass surface (`BAND_DARK`, `BAND_LIGHT`), so there the worst
//! backdrop is the band's edge; under another compositor it is white (dark glass) or black
//! (light glass), and the surfaces come out more solid.

use std::path::PathBuf;
use std::sync::Mutex;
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
    /// The surfaces stay neutral and the colors of what is behind come through stronger
    /// (the compositor raises the backdrop's saturation).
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
    /// How much shows through the frame's surfaces: 0 (solid, as Modern) to 100.
    pub clarity: u8,
    /// How soft what shows through is: 1 to 10, Softcore's blur strength.
    pub blur: u8,
    pub tint: Tint,
    /// The light edge round each surface: 0 (Modern's hairline) to 100.
    pub edge: u8,
    /// Lists, text and fields are glass too, not only the frame round them.
    pub content: bool,
    /// A highlight along each floating surface's top edge, as if lit from above.
    pub sheen: bool,
}

/// A: frosted. Clouded surfaces, a thin even edge, content kept solid.
pub const FROSTED: Glass = Glass { clarity: 40, blur: 8, tint: Tint::Neutral, edge: 35, content: false, sheen: false };
/// B: clear. Much more shows through, a bright edge and a highlight along the top, and the
/// content is glass too.
pub const CLEAR: Glass = Glass { clarity: 80, blur: 3, tint: Tint::Neutral, edge: 90, content: true, sheen: true };
/// C: tinted. The frame in the accent's glass, heavily blurred, content solid.
pub const TINTED: Glass = Glass { clarity: 55, blur: 10, tint: Tint::Accent, edge: 50, content: false, sheen: false };

pub const PRESETS: [(&str, Glass); 3] = [("frosted", FROSTED), ("clear", CLEAR), ("tinted", TINTED)];

impl Default for Glass {
    fn default() -> Glass {
        FROSTED
    }
}

/// The band of lightness (0 to 1, as shown) Softcore squeezes the blurred backdrop into under a
/// dark glass surface, and under a light one. Shared with Softcore's blur, which squeezes it.
pub const BAND_DARK: (f32, f32) = (0.0, 0.5);
pub const BAND_LIGHT: (f32, f32) = (0.75, 1.0);

impl Glass {
    /// Parse `clarity=40;blur=6;tint=neutral;edge=40;content=off;sheen=off`, from a preset when it
    /// names one, else from the default. Unknown keys and bad values are skipped.
    pub fn parse(text: &str) -> Glass {
        let pairs: Vec<(&str, &str)> = text.split(';').filter_map(|kv| kv.split_once('=')).map(|(k, v)| (k.trim(), v.trim())).collect();
        let mut g = pairs.iter().find(|(k, _)| *k == "preset").and_then(|(_, v)| PRESETS.iter().find(|(n, _)| n.eq_ignore_ascii_case(v))).map(|(_, g)| *g).unwrap_or_default();
        let on = |v: &str| matches!(v, "on" | "true" | "1" | "yes");
        for (k, v) in pairs {
            match k {
                "clarity" => g.clarity = v.parse::<u8>().map(|n| n.min(100)).unwrap_or(g.clarity),
                "blur" => g.blur = v.parse::<u8>().map(|n| n.clamp(1, 10)).unwrap_or(g.blur),
                "tint" => g.tint = Tint::parse(v).unwrap_or(g.tint),
                "edge" => g.edge = v.parse::<u8>().map(|n| n.min(100)).unwrap_or(g.edge),
                "content" => g.content = on(v),
                "sheen" => g.sheen = on(v),
                _ => {}
            }
        }
        g
    }

    /// The line's value, every key written.
    pub fn line(&self) -> String {
        let b = |x: bool| if x { "on" } else { "off" };
        format!("clarity={};blur={};tint={};edge={};content={};sheen={}", self.clarity, self.blur, self.tint.name(), self.edge, b(self.content), b(self.sheen))
    }

    /// How solid the frame is (sidebars, toolbars, the shell's panels and dock), before the floor.
    pub fn frame_alpha(&self) -> f32 {
        1.0 - self.clarity as f32 / 100.0 * 0.75
    }

    /// Pop-ups, menus and windows inside an app, which carry the most text: more solid.
    pub fn popup_alpha(&self) -> f32 {
        1.0 - (1.0 - self.frame_alpha()) * 0.6
    }

    /// Lists, text and fields: solid unless `content`.
    pub fn content_alpha(&self) -> f32 {
        if self.content { 1.0 - (1.0 - self.frame_alpha()) * 0.5 } else { 1.0 }
    }
}

/// The look file's Glass line (the default when it has none).
pub fn parse_file(text: &str) -> Glass {
    text.lines().filter_map(|l| l.split_once('=')).find(|(k, _)| k.trim() == "glass").map(|(_, v)| Glass::parse(v)).unwrap_or_default()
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

/// Make `g` the desktop's Glass, keeping the rest of the look file.
pub fn set_desktop(g: Glass) -> std::io::Result<()> {
    let line = g.line();
    crate::style::save(|old| crate::style::with_line(old, "glass", &line))
}

/// Whether the compositor squeezes the backdrop into a band under glass (Softcore does). Under
/// any other, the surfaces stay readable over a white or black backdrop instead.
/// `RIVET_GLASS_BAND=0|1` says so for checks.
pub fn banded() -> bool {
    match std::env::var("RIVET_GLASS_BAND").as_deref() {
        Ok("1") => true,
        Ok("0") => false,
        _ => std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|d| d.split(':').any(|x| x.eq_ignore_ascii_case("softcore"))),
    }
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

/// The adjustments the window was last themed with, when it is drawn in Glass.
pub fn of(ctx: &egui::Context) -> Option<Glass> {
    crate::style::glass(ctx).then(|| ctx.data(|d| d.get_temp::<Glass>(egui::Id::unique("rivet-glass-look"))).unwrap_or_default())
}

pub(crate) fn remember(ctx: &egui::Context, g: Glass) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("rivet-glass-look"), g));
}

/// Glass over Modern's visuals: each surface see-through as far as its text allows, tinted,
/// with a light edge, softer and wider shadows, and controls drawn as lighter glass on it.
pub(crate) fn apply(v: &mut egui::Visuals, g: &Glass, accent: Color32, dark: bool) {
    // Text a step stronger than Modern's: it sits on a moving backdrop, and the stronger it is
    // the clearer its surface can be.
    let strong = if dark { Color32::from_gray(232) } else { Color32::from_gray(18) };
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.fg_stroke.color = mix(w.fg_stroke.color, strong, 0.6);
    }
    let fg = v.text_color();
    let under = worst_backdrop(dark, banded());
    let tint = |c: Color32| match g.tint {
        Tint::Accent => mix(c, accent, if dark { 0.24 } else { 0.16 }),
        Tint::Neutral | Tint::Wallpaper => c,
    };
    // Light glass is milky: its surfaces lean to white, so what shows through brightens.
    let milk = |c: Color32| if dark { c } else { mix(c, Color32::WHITE, 0.55) };
    let glassy = |c: Color32, a: f32| {
        let c = tint(c);
        with_alpha(c, a.max(floor(c, fg, under, 4.5)))
    };
    let base = v.panel_fill;
    // Secondary text a step closer to the main text: it sits on a moving backdrop.
    v.weak_text_color = Some(mix(fg, base, if dark { 0.3 } else { 0.26 }));
    v.panel_fill = glassy(milk(v.panel_fill), g.frame_alpha());
    v.window_fill = glassy(milk(v.window_fill), g.popup_alpha());
    if g.content {
        let a = g.content_alpha();
        v.extreme_bg_color = glassy(v.extreme_bg_color, a);
        v.faint_bg_color = glassy(v.faint_bg_color, a);
        v.text_edit_bg_color = v.text_edit_bg_color.map(|c| glassy(c, a));
    }
    let e = g.edge as f32 / 100.0;
    v.window_stroke = Stroke::new(1.0, edge(dark, e));
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, with_alpha(fg, if dark { 0.1 } else { 0.12 }));
    // Controls: a lighter pane of glass on the surface.
    let pane = |a: f32| if dark { with_alpha(Color32::WHITE, a) } else { with_alpha(Color32::WHITE, (a * 5.0).min(0.95)) };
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
/// down its sides, and with `sheen` a soft glow down from the top. Draw it after the fill.
pub fn paint_light(p: &egui::Painter, r: Rect, radius: CornerRadius, g: &Glass, dark: bool) {
    let e = g.edge as f32 / 100.0;
    if e <= 0.0 && !g.sheen {
        return;
    }
    let top = if dark { 0.10 + 0.30 * e } else { 0.45 + 0.5 * e };
    // The inner line: bright along the top, gone by the middle of the sides.
    let inner = r.shrink(1.0);
    let rr = CornerRadius::from(radius.nw.saturating_sub(1));
    let mut ring = Vec::new();
    egui::epaint::tessellator::path::rounded_rectangle(&mut ring, egui::epaint::RoundedRect::new(inner, egui::epaint::CornerRadiusF32::from(rr)));
    ring.dedup();
    let fade_to = inner.top() + (inner.height() * 0.5).min(48.0);
    let at = |q: Pos2| with_alpha(Color32::WHITE, top * (1.0 - ((q.y - inner.top()) / (fade_to - inner.top())).clamp(0.0, 1.0)));
    let n = ring.len();
    for i in 0..n {
        let (a, b) = (ring[i], ring[(i + 1) % n]);
        if a.y.min(b.y) > fade_to {
            continue;
        }
        let mut mesh = egui::Mesh::default();
        let w = 0.6;
        let d = (b - a).normalized();
        let nrm = egui::Vec2::new(-d.y, d.x) * w;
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
        let col = |q: Pos2| with_alpha(Color32::WHITE, s * (1.0 - ((q.y - r.top()) / (glow_to - r.top())).clamp(0.0, 1.0)).powf(1.6));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_line_and_its_presets() {
        assert_eq!(Glass::parse(""), FROSTED);
        assert_eq!(Glass::parse("preset=clear"), CLEAR);
        let g = Glass::parse("preset=tinted;clarity=120;blur=0;tint=wallpaper;sheen=on;nonsense=1");
        assert_eq!((g.clarity, g.blur, g.tint, g.sheen, g.edge), (100, 1, Tint::Wallpaper, true, TINTED.edge));
        for (_, p) in PRESETS {
            assert_eq!(Glass::parse(&p.line()), p);
        }
        assert_eq!(parse_file("style=glass\nglass=preset=clear;edge=10\n").edge, 10);
    }

    /// Body text on every glass surface reads at 4.5 to 1 over the worst backdrop, at any clarity.
    #[test]
    fn text_on_glass_always_reads() {
        for dark in [true, false] {
            for banded in [true, false] {
                let under = worst_backdrop(dark, banded);
                let (fill, fg) = if dark { (Color32::from_gray(0x30), Color32::from_gray(225)) } else { (Color32::from_rgb(0xea, 0xea, 0xec), Color32::from_gray(30)) };
                for clarity in [0, 50, 100] {
                    let g = Glass { clarity, ..CLEAR };
                    let a = g.frame_alpha().max(floor(fill, fg, under, 4.5));
                    assert!(contrast(fg, over(fill, a, under)) >= 4.5, "dark {dark} banded {banded} clarity {clarity}");
                }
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
