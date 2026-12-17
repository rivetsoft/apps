//! Mono: an exploration of a fourth style (docs/styles-explore.md). Modern's shapes on flat
//! grays: no shadows, no blur, no motion, every edge a plain line, text at the strongest contrast
//! the surface allows. With the accent on, the accent marks what is chosen and nothing else; with
//! it off, the whole desktop is gray, and what is chosen is drawn inverted.
//!
//! The look file's line: `mono=accent=on`. `RIVET_MONO` overrides it for checks.

use std::sync::Mutex;
use std::time::SystemTime;

use eframe::egui::{self, Color32, Stroke};

use crate::palette::mix;

/// Mono's adjustments.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Mono {
    /// The accent marks what is chosen; off, everything is gray.
    pub accent: bool,
}

pub const DEFAULT: Mono = Mono { accent: true };

impl Default for Mono {
    fn default() -> Mono {
        DEFAULT
    }
}

impl Mono {
    pub fn parse(text: &str) -> Mono {
        let mut m = DEFAULT;
        for (k, v) in crate::style::pairs(text) {
            if k == "accent" {
                m.accent = crate::style::on_off(v, m.accent);
            }
        }
        m
    }

    pub fn line(&self) -> String {
        format!("accent={}", if self.accent { "on" } else { "off" })
    }
}

static FILE: Mutex<Option<(Option<SystemTime>, Mono)>> = Mutex::new(None);

/// The desktop's adjustments: `RIVET_MONO` when set, else the look file's.
pub fn desktop() -> Mono {
    if let Ok(v) = std::env::var("RIVET_MONO") {
        return Mono::parse(&v);
    }
    crate::style::cached_line(&FILE, "mono", Mono::parse)
}

pub fn set_desktop(m: Mono) -> std::io::Result<()> {
    *FILE.lock().unwrap_or_else(|e| e.into_inner()) = Some((None, m));
    crate::style::save(|old| crate::style::with_line(old, "mono", &m.line()))
}

pub fn of(ctx: &egui::Context) -> Option<Mono> {
    (crate::style::of(ctx) == crate::style::Style::Mono).then(|| ctx.data(|d| d.get_temp::<Mono>(egui::Id::unique("rivet-mono-look"))).unwrap_or_default())
}

pub(crate) fn remember(ctx: &egui::Context, m: Mono) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("rivet-mono-look"), m));
}

/// The grays: content, chrome, pop-ups, rows, text, secondary text.
pub struct Grays {
    pub content: Color32,
    pub chrome: Color32,
    pub window: Color32,
    pub faint: Color32,
    pub text: Color32,
    pub weak: Color32,
    pub line: Color32,
}

pub fn grays(dark: bool) -> Grays {
    let g = Color32::from_gray;
    if dark { Grays { content: g(0x10), chrome: g(0x1c), window: g(0x24), faint: g(0x17), text: g(0xf2), weak: g(0xb8), line: g(0x78) } } else { Grays { content: g(0xff), chrome: g(0xf0), window: g(0xff), faint: g(0xf6), text: g(0x0a), weak: g(0x4a), line: g(0x80) } }
}

/// What the accent is in Mono: the accent itself, or (off) the text color, so what is chosen is
/// drawn inverted.
pub fn accent(m: &Mono, accent: Color32, dark: bool) -> Color32 {
    if m.accent { accent } else { grays(dark).text }
}

/// Mono over Modern's visuals: grays only (the desktop's palette is left out), edges instead of
/// shadows, and the accent kept or turned to the text color.
pub(crate) fn apply(v: &mut egui::Visuals, m: &Mono, accent_in: Color32, dark: bool) {
    let g = grays(dark);
    let accent = accent(m, accent_in, dark);
    v.extreme_bg_color = g.content;
    v.panel_fill = g.chrome;
    v.window_fill = g.window;
    v.faint_bg_color = g.faint;
    v.text_edit_bg_color = Some(g.content);
    v.weak_text_color = Some(g.weak);
    v.override_text_color = None;
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.fg_stroke.color = g.text;
        w.expansion = 0.0;
    }
    v.widgets.noninteractive.bg_fill = g.chrome;
    v.widgets.noninteractive.weak_bg_fill = g.chrome;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, mix(g.chrome, g.line, 0.6));
    for (w, t) in [(&mut v.widgets.inactive, 0.0), (&mut v.widgets.hovered, 0.12), (&mut v.widgets.active, 0.24), (&mut v.widgets.open, 0.08)] {
        let fill = mix(g.chrome, g.text, t + if dark { 0.06 } else { 0.04 });
        w.weak_bg_fill = fill;
        w.bg_fill = mix(g.window, g.text, 0.18 + t);
        w.bg_stroke = Stroke::new(1.0, g.line);
    }
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, g.text);
    v.widgets.active.bg_stroke = Stroke::new(1.0, g.text);
    v.window_stroke = Stroke::new(1.0, g.line);
    v.window_shadow = egui::Shadow::NONE;
    v.popup_shadow = egui::Shadow::NONE;
    v.selection.bg_fill = accent;
    v.selection.stroke = Stroke::new(1.0, crate::theme::on(accent));
    v.hyperlink_color = if m.accent { accent } else { g.text };
    if !m.accent {
        v.error_fg_color = g.text;
        v.warn_fg_color = g.text;
    }
}

/// Mono's adjustments, under Style on every Appearance page. True when one changed.
pub fn adjustments(ui: &mut egui::Ui, save: bool) -> bool {
    let mut m = desktop();
    let was = m;
    crate::widgets::switch_row(ui, &mut m.accent, true, "Accent color", "Off: everything is gray, and what's chosen is drawn inverted.");
    if m == was {
        return false;
    }
    if save {
        let _ = set_desktop(m);
    }
    *FILE.lock().unwrap_or_else(|e| e.into_inner()) = Some((None, m));
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::contrast;

    #[test]
    fn reads_its_line() {
        assert_eq!(Mono::parse(""), DEFAULT);
        assert_eq!(Mono::parse("accent=off"), Mono { accent: false });
        assert_eq!(Mono::parse(&Mono { accent: false }.line()), Mono { accent: false });
    }

    #[test]
    fn text_reads_at_aaa_on_every_surface() {
        for dark in [true, false] {
            let g = grays(dark);
            for s in [g.content, g.chrome, g.window, g.faint] {
                assert!(contrast(g.text, s) >= 7.0, "text on {s:?}");
                assert!(contrast(g.weak, s) >= 4.5, "secondary text on {s:?}: {}", contrast(g.weak, s));
                assert!(contrast(g.line, s) >= 3.0, "an edge on {s:?}: {}", contrast(g.line, s));
            }
        }
    }
}
