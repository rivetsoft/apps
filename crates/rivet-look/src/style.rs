//! Modern or Retro: the desktop-wide style every Rivet app and Rivet Shell follow. Modern is
//! the apps' usual look; Retro is the website's: ink outlines, hard offset shadows, headings
//! on small tilted tags and the theme's colors used boldly.
//!
//! The desktop's choice is the line `style=modern|retro` in `~/.config/rivet/look`, a
//! key=value file that skips keys it doesn't know (Rivet Shell's Settings writes it; it can be
//! edited by hand, and no file means Modern). An app's own settings may hold
//! `style=follow|modern|retro`, which [`current`] resolves against the desktop's. The file is
//! watched with the desktop's colors (`palette::load` lists it), so a change restyles running
//! apps.

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::SystemTime;

use eframe::egui::{self, Color32, ecolor::Hsva};
use rivet_xdg::places;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Style {
    #[default]
    Modern,
    Retro,
}

impl Style {
    pub const ALL: [Style; 2] = [Style::Modern, Style::Retro];

    /// Its word in a settings file.
    pub fn name(self) -> &'static str {
        match self {
            Style::Modern => "modern",
            Style::Retro => "retro",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Style::Modern => "Modern",
            Style::Retro => "Retro",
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

/// A look file's text with its style set: other lines are kept as they are.
pub fn with_style(text: &str, style: Style) -> String {
    let line = format!("style={}", style.name());
    let mut out: Vec<String> = Vec::new();
    let mut set = false;
    for l in text.lines() {
        if l.split_once('=').is_some_and(|(k, _)| k.trim() == "style") {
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

/// The style forced for checks and screenshots (`RIVET_STYLE=modern|retro`), if any.
fn forced() -> Option<Style> {
    std::env::var("RIVET_STYLE").ok().and_then(|v| Style::parse(&v))
}

static DESKTOP: Mutex<Option<(Option<SystemTime>, Style)>> = Mutex::new(None);

/// The desktop's style, read again whenever the file has changed.
pub fn desktop() -> Style {
    if let Some(s) = forced() {
        return s;
    }
    let p = path();
    let t = std::fs::metadata(&p).and_then(|m| m.modified()).ok();
    let mut cached = DESKTOP.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((ct, s)) = *cached
        && ct == t
    {
        return s;
    }
    let s = std::fs::read_to_string(&p).map(|t| parse_file(&t)).unwrap_or_default();
    *cached = Some((t, s));
    s
}

/// The style an app draws in: its own choice, else the desktop's.
pub fn current(app_override: Option<Style>) -> Style {
    app_override.unwrap_or_else(desktop)
}

/// Make `style` the desktop's, keeping the rest of the look file.
pub fn set_desktop(style: Style) -> std::io::Result<()> {
    let p = path();
    let old = std::fs::read_to_string(&p).unwrap_or_default();
    let new = with_style(&old, style);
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

/// The style choice in an app's Preferences, the same in every app: Follow the Desktop, Modern
/// or Retro, with a line saying where the desktop's choice is made. True when it changed.
pub fn choice(ui: &mut egui::Ui, value: &mut Option<Style>) -> bool {
    let before = *value;
    ui.horizontal(|ui| {
        ui.selectable_value(value, None, "Follow the Desktop");
        for s in Style::ALL {
            ui.selectable_value(value, Some(s), s.label());
        }
    });
    ui.add_space(4.0);
    let weak = ui.visuals().weak_text_color();
    ui.add(egui::Label::new(egui::RichText::new("The desktop's style is chosen on the Appearance page of Rivet Shell's settings.").small().color(weak)).wrap());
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

#[cfg(test)]
mod tests {
    use super::*;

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
