//! What Softcore draws itself: the keys panel, the question before leaving, the note about
//! settings that couldn't be read, and title bars. All of it is egui in the Rivet look (`rivet-look`),
//! painted in memory by `rivet-kit`, the way Rivet Shell paints its panels. The border colours
//! and corner radius come from the same place, so windows match the apps inside them.

use eframe::egui::{self, Color32, Pos2, Rect, RichText, Vec2, ViewportId};
use rivet_kit::soft;
use rivet_look::live::{Choice, LiveLook};
use rivet_look::style::Style;
use rivet_look::theme;
use smithay::backend::allocator::Fourcc;
use smithay::backend::renderer::element::memory::MemoryRenderBuffer;
use smithay::utils::Transform;

use crate::config::{Action, Config};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    None,
    Keys,
    Quit,
    Errors,
    /// Choosing what to share (see picker.rs).
    Share,
}

/// The size of a picture in the sharing picker.
pub const THUMB: (f32, f32) = (168.0, 100.0);

/// The colours and radius the compositor draws windows with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub active: [u8; 3],
    pub inactive: [u8; 3],
    pub background: [u8; 3],
    pub radius: i32,
    /// In the desktop's Retro style, how windows are cut and stuck down; None in Modern.
    pub ink: Option<Ink>,
}

/// Retro's ink round a window, as the Retro apps and the website draw it: an outline, a hard
/// shadow down and right, and the one Retro corner. Both colours take a little of the accent,
/// so a new wallpaper recolours them with everything else.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ink {
    pub line: [u8; 3],
    pub shade: [u8; 3],
    pub radius: i32,
}

impl Ink {
    /// The outline's width and how far the shadow falls, as the Retro apps' windows have them.
    pub const LINE: i32 = 2;
    pub const LIFT: i32 = 6;
}

impl Look {
    /// The corner of a window's border: Retro's when the desktop is Retro.
    pub fn window_radius(&self) -> i32 {
        self.ink.map_or(self.radius, |i| i.radius)
    }
}

/// How long the colors take to fade to new ones, in seconds.
const FADE: f64 = 0.4;

fn mix(a: [u8; 3], b: [u8; 3], t: f64) -> [u8; 3] {
    std::array::from_fn(|i| (a[i] as f64 + (b[i] as f64 - a[i] as f64) * t).round().clamp(0.0, 255.0) as u8)
}

impl Look {
    /// `t` of the way from these colors to `to`'s. What can't be part of the way (a radius, Retro's
    /// ink coming or going) is `to`'s at once.
    fn towards(&self, to: &Look, t: f64) -> Look {
        let ink = match (self.ink, to.ink) {
            (Some(a), Some(b)) => Some(Ink { line: mix(a.line, b.line, t), shade: mix(a.shade, b.shade, t), radius: b.radius }),
            _ => to.ink,
        };
        Look { active: mix(self.active, to.active, t), inactive: mix(self.inactive, to.inactive, t), background: mix(self.background, to.background, t), radius: to.radius, ink }
    }
}

/// The colors Softcore's panels and title bars are painted in, faded from the old ones while
/// the look changes.
#[derive(Default)]
struct Dress {
    /// The look's own colors, as the theme last set them.
    target: Option<egui::Visuals>,
    /// The colors set part of the way there, last frame.
    mixed: Option<egui::Visuals>,
    /// The colors being faded from.
    from: Option<egui::Visuals>,
}

impl Dress {
    /// The colors last painted with.
    fn drawn(&self) -> Option<egui::Visuals> {
        self.mixed.clone().or_else(|| self.target.clone())
    }

    /// The look for a frame: the theme, then `t` of the way to it from the old colors.
    fn frame(&mut self, live: &mut LiveLook, ctx: &egui::Context, ch: &Choice, t: Option<f64>) {
        live.frame(ctx, ch, false);
        let now = ctx.global_style().visuals.clone();
        // The theme sets its colors again only when they change: what is there is either the
        // part-way colors from last frame, or the theme's own.
        if self.mixed.as_ref() != Some(&now) {
            self.target = Some(now);
        }
        let Some(target) = self.target.clone() else { return };
        match (self.from.as_ref(), t) {
            (Some(from), Some(t)) => {
                let v = theme::mix_visuals(from, &target, t as f32);
                ctx.set_visuals(v.clone());
                self.mixed = Some(v);
            }
            _ => {
                self.from = None;
                if self.mixed.take().is_some() {
                    ctx.set_visuals(target);
                }
            }
        }
    }
}

pub struct Ui {
    ctx: egui::Context,
    tex: soft::Textures,
    live: LiveLook,
    pub panel: Panel,
    buffer: Option<(MemoryRenderBuffer, (i32, i32))>,
    dirty: bool,
    look: Option<Look>,
    /// The colors last drawn with, and the ones being faded from to the new look.
    drawn: Option<Look>,
    fade_look: Option<Look>,
    /// The panels' and title bars' colors, fading the same way.
    dress: Dress,
    /// How far the fade to the new colors is (0 to 1), while there is one.
    fade: Option<f64>,
    /// Whether the desktop asked for dark when last looked.
    dark: bool,
    /// The desktop's style (Modern or Retro) when last looked, and how strong its Retro is.
    style: Style,
    strength: rivet_look::style::Strength,
    /// Glass's adjustments when the desktop's style is Glass.
    pub glass: Option<rivet_look::glass::Glass>,
    /// The list of a chord's next keys, as last painted.
    chord: Option<(crate::chord::View, MemoryRenderBuffer, (i32, i32), u64)>,
    /// The note shown while a screenshot is chosen, as last painted.
    shot: Option<(crate::shot::View, MemoryRenderBuffer, (i32, i32), u64)>,
    /// The window switcher, as last painted, and the generation it was painted for.
    switcher: Option<(u64, MemoryRenderBuffer, (i32, i32), u64)>,
    /// Counts the times the look changed: a title bar painted in an older one is painted again.
    pub look_count: u64,
}

fn choice(c: &Config) -> Choice {
    Choice { mode: match c.theme {
        // Nothing tells Softcore's own panels what the desktop chose, as a window system
        // tells an app: ask the desktop's settings directly.
        crate::config::Theme::System if rivet_look::palette::prefers_dark() => theme::Mode::Dark,
        crate::config::Theme::System => theme::Mode::Light,
        crate::config::Theme::Light => theme::Mode::Light,
        crate::config::Theme::Dark => theme::Mode::Dark,
    }, accent: c.accent, follow_desktop_colors: c.follow_desktop_colors, text_size: 0.0 }
}

fn rgb(c: Color32) -> [u8; 3] {
    [c.r(), c.g(), c.b()]
}

impl Ui {
    pub fn new() -> Ui {
        Ui { ctx: egui::Context::default(), tex: soft::Textures::default(), live: LiveLook::new(), panel: Panel::None, buffer: None, dirty: true, look: None, drawn: None, fade_look: None, dress: Dress::default(), fade: None, dark: rivet_look::palette::prefers_dark(), style: rivet_look::style::desktop(), strength: rivet_look::style::strength(), glass: crate::glass::desktop(), chord: None, shot: None, switcher: None, look_count: 0 }
    }

    pub fn show(&mut self, panel: Panel) {
        if self.panel != panel {
            self.panel = panel;
            self.dirty = true;
        }
    }

    /// Paint the panel again next frame (what it shows changed).
    pub fn touch(&mut self) {
        self.dirty = true;
    }

    /// The open panel's size, once it has been painted.
    pub fn panel_size(&self) -> Option<(i32, i32)> {
        self.buffer.as_ref().map(|(_, s)| *s)
    }

    /// A picture for a panel to show.
    pub fn texture(&mut self, name: &str, image: egui::ColorImage) -> egui::TextureHandle {
        self.ctx.load_texture(name, image, egui::TextureOptions::LINEAR)
    }

    /// The style and accent the pointer is drawn in, with `cursor_theme` following the style.
    pub fn cursor_look(&self, c: &Config) -> (Style, [u8; 3]) {
        let a = self.live.accent(&choice(c));
        (self.style, [a.r(), a.g(), a.b()])
    }

    pub fn settings_changed(&mut self, c: &Config) {
        self.fade_from(c.animations);
        self.look_count += 1;
        self.chord = None;
        self.shot = None;
        self.switcher = None;
        self.look = None;
        self.dirty = true;
    }

    /// Whether the desktop's colours changed on disk (a new wallpaper, a palette chosen in
    /// Rivet Shell, light for dark, Modern for Retro). Called when one of the files changes.
    pub fn check_look(&mut self, fade: bool) -> bool {
        let new = LiveLook::new();
        let dark = rivet_look::palette::prefers_dark();
        let (style, strength) = (rivet_look::style::desktop(), rivet_look::style::strength());
        let glass = crate::glass::desktop();
        if new.palette() == self.live.palette() && dark == self.dark && style == self.style && strength == self.strength && glass == self.glass {
            return false;
        }
        self.fade_from(fade);
        self.glass = glass;
        self.strength = strength;
        self.live = new;
        self.dark = dark;
        self.style = style;
        self.look_count += 1;
        self.chord = None;
        self.shot = None;
        self.switcher = None;
        self.look = None;
        self.dirty = true;
        true
    }

    /// The colors are about to change: fade over from the ones drawn now, or else change at once.
    fn fade_from(&mut self, fade: bool) {
        (self.fade_look, self.dress.from) = if fade { (self.drawn, self.dress.drawn()) } else { (None, None) };
        self.fade = (self.fade_look.is_some() || self.dress.from.is_some()).then_some(0.0);
    }

    /// Move the fade from the old colors on by `dt` seconds; true while there was one. Every
    /// panel and title bar is painted again in the colors of the moment.
    pub fn fade_on(&mut self, dt: f64) -> bool {
        let Some(t) = &mut self.fade else { return false };
        *t += dt / FADE;
        if *t >= 1.0 {
            self.fade = None;
        }
        self.look_count += 1;
        self.dirty = true;
        true
    }

    /// How far along the fade is, eased: quick at first, gentle at the end.
    fn fade_at(&self) -> Option<f64> {
        self.fade.map(|t| 1.0 - (1.0 - t.min(1.0)).powi(2))
    }

    /// Whether the desktop asked for dark when last looked.
    pub fn dark(&self) -> bool {
        self.dark
    }

    fn raw(size: (i32, i32)) -> egui::RawInput {
        let mut raw = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(size.0 as f32, size.1 as f32))), ..Default::default() };
        if let Some(v) = raw.viewports.get_mut(&ViewportId::ROOT) {
            v.native_pixels_per_point = Some(1.0);
        }
        raw
    }

    /// The window colours now: the Rivet accent for the focused window, the theme's outline
    /// for the rest, unless the settings name colours of their own.
    pub fn look(&mut self, c: &Config) -> Look {
        let to = self.target_look(c);
        let look = match (self.fade_look, self.fade_at()) {
            (Some(from), Some(t)) => from.towards(&to, t),
            _ => to,
        };
        self.drawn = Some(look);
        look
    }

    fn target_look(&mut self, c: &Config) -> Look {
        if let Some(l) = self.look {
            return l;
        }
        let ch = choice(c);
        let ctx = self.ctx.clone();
        let t = self.fade_at();
        let (live, dress) = (&mut self.live, &mut self.dress);
        dress.frame(live, &ctx, &ch, t);
        let mut out = ctx.run_ui(Self::raw((16, 16)), |_| {});
        self.tex.update(&out.textures_delta);
        out.textures_delta.clear();
        // The new look's own colors, not the part-way ones a fade has set.
        let v = self.dress.target.clone().unwrap_or_else(|| ctx.global_style().visuals.clone());
        let accent = self.live.accent(&ch);
        // Retro's ink as the Retro apps have it: their outline (the text color made stronger in
        // the palette's hue), over a hard shadow with a little of the accent in it.
        let ink = (self.style == Style::Retro).then(|| {
            let mix = rivet_look::palette::mix;
            let line = theme::retro_frame(&v);
            let shade = if v.dark_mode { mix(Color32::BLACK, accent, 0.12) } else { mix(rivet_look::ink::INK, accent, 0.18) };
            Ink { line: rgb(line), shade: rgb(shade), radius: c.radius.unwrap_or(theme::r_button() as i32) }
        });
        // Aged Beige: square corners, the windows without the focus edged in the face's color and
        // the focused one in its title bar's.
        if self.style == Style::Beige {
            let b = rivet_look::beige::of(&v);
            let look = Look { active: c.border_active.unwrap_or(rgb(if v.dark_mode { b.accent } else { b.title[0] })), inactive: c.border_inactive.unwrap_or(rgb(b.face)), background: c.background.unwrap_or(rgb(v.extreme_bg_color)), radius: c.radius.unwrap_or(0), ink: None };
            self.look = Some(look);
            return look;
        }
        let look = Look {
            active: c.border_active.unwrap_or(rgb(accent)),
            // In Retro, the windows without the focus are outlined in ink.
            inactive: c.border_inactive.unwrap_or(ink.map_or(rgb(v.widgets.noninteractive.bg_stroke.color), |i| i.line)),
            background: c.background.unwrap_or(rgb(v.extreme_bg_color)),
            radius: c.radius.unwrap_or(theme::r_md() as i32),
            ink,
        };
        self.look = Some(look);
        look
    }

    /// The open panel as a picture and its size, painted again only when it changed.
    pub fn panel_buffer(&mut self, c: &Config, mod_is_alt: bool, screen: (i32, i32), picker: Option<&mut crate::picker::Picker>) -> Option<(MemoryRenderBuffer, (i32, i32))> {
        if self.panel == Panel::None {
            self.buffer = None;
            return None;
        }
        let size = panel_size(self.panel, c, screen, picker.as_ref().map_or(1, |p| p.items.len()));
        if !self.dirty
            && let Some((b, s)) = &self.buffer
            && *s == size
        {
            return Some((b.clone(), *s));
        }
        let pixels = self.paint(c, mod_is_alt, size, picker);
        let buffer = MemoryRenderBuffer::from_slice(&pixels, Fourcc::Abgr8888, size, 1, Transform::Normal, None);
        self.buffer = Some((buffer.clone(), size));
        self.dirty = false;
        Some((buffer, size))
    }

    /// The list of what can follow a chord's keys, painted again only when it changed.
    pub fn chord_buffer(&mut self, c: &Config, mod_is_alt: bool, screen: (i32, i32), view: &crate::chord::View) -> (MemoryRenderBuffer, (i32, i32)) {
        let size = chord_size(screen, view);
        if let Some((v, b, s, n)) = &self.chord
            && v == view
            && *s == size
            && *n == self.look_count
        {
            return (b.clone(), *s);
        }
        let pixels = self.paint_with(c, size, |ui| chord(ui, view, mod_is_alt));
        let buffer = MemoryRenderBuffer::from_slice(&pixels, Fourcc::Abgr8888, size, 1, Transform::Normal, None);
        self.chord = Some((view.clone(), buffer.clone(), size, self.look_count));
        (buffer, size)
    }

    /// The keys that finish a screenshot and the size of the area chosen, in one row at the
    /// foot of the screen.
    pub fn shot_buffer(&mut self, c: &Config, screen: (i32, i32), view: &crate::shot::View) -> (MemoryRenderBuffer, (i32, i32)) {
        let size = shot_size(screen, view);
        if let Some((v, b, s, n)) = &self.shot
            && v == view
            && *s == size
            && *n == self.look_count
        {
            return (b.clone(), *s);
        }
        let pixels = self.paint_with(c, size, |ui| shot(ui, view));
        let buffer = MemoryRenderBuffer::from_slice(&pixels, Fourcc::Abgr8888, size, 1, Transform::Normal, None);
        self.shot = Some((view.clone(), buffer.clone(), size, self.look_count));
        (buffer, size)
    }

    pub fn clear_switcher(&mut self) {
        self.switcher = None;
    }

    /// The note shown while a screenshot is chosen: its size, once it has been painted.
    pub fn shot_size(&self) -> Option<(i32, i32)> {
        self.shot.as_ref().map(|(_, _, s, _)| *s)
    }

    /// The window switcher's size, once it has been painted.
    pub fn switcher_size(&self) -> Option<(i32, i32)> {
        self.switcher.as_ref().map(|(_, _, s, _)| *s)
    }

    /// The window switcher as a picture, painted again only when what it shows changed.
    pub fn switcher_buffer(&mut self, c: &Config, screen: (i32, i32), sw: &mut crate::switcher::Switcher) -> Option<(MemoryRenderBuffer, (i32, i32))> {
        let n = sw.cards.len().max(1) as i32;
        let per = ((screen.0 - 48) / 228).clamp(1, 5);
        let cols = n.min(per);
        let rows = (n + cols - 1) / cols;
        // Heading, the cards, and the line that says to release the key. Too short and that line is cut off.
        let size = ((48 + cols * 228).min(screen.0 - 16).max(200), (148 + rows * 188).min(screen.1 - 16).max(140));
        if let Some((g, b, s, n)) = &self.switcher
            && *g == sw.stamp
            && *s == size
            && *n == self.look_count
        {
            return Some((b.clone(), *s));
        }
        let pixels = self.paint_with(c, size, |ui| switcher_panel(ui, sw));
        let buffer = MemoryRenderBuffer::from_slice(&pixels, Fourcc::Abgr8888, size, 1, Transform::Normal, None);
        self.switcher = Some((sw.stamp, buffer.clone(), size, self.look_count));
        Some((buffer, size))
    }

    fn paint(&mut self, c: &Config, mod_is_alt: bool, size: (i32, i32), picker: Option<&mut crate::picker::Picker>) -> Vec<u8> {
        let panel = self.panel;
        self.paint_with(c, size, |ui| {
            {
                match panel {
                    Panel::Keys => keys(ui, c, mod_is_alt),
                    Panel::Quit => {
                        heading(ui, "Leave Softcore?");
                        ui.add_space(6.0);
                        ui.label("Every open window closes with it.");
                        ui.add_space(14.0);
                        ui.horizontal(|ui| {
                            main_key_cap(ui, "Enter");
                            ui.label("Leave");
                            ui.add_space(16.0);
                            key_cap(ui, "Esc");
                            ui.label("Stay");
                        });
                    }
                    Panel::Errors => {
                        heading(ui, "Some settings couldn't be read");
                        ui.add_space(6.0);
                        for e in c.errors.iter().take(12) {
                            ui.add(egui::Label::new(e).truncate());
                        }
                        ui.add_space(8.0);
                        ui.add(egui::Label::new(RichText::new(crate::config::config_file().display().to_string()).weak()).truncate());
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            key_cap(ui, "Esc");
                            ui.weak("Close");
                        });
                    }
                    Panel::Share => {
                        if let Some(p) = picker {
                            share(ui, p);
                        }
                    }
                    Panel::None => {}
                }
            }
        })
    }

    /// A window's title bar, painted at `view.scale` pixels to the point so it is sharp on the
    /// display it is on.
    pub fn title_buffer(&mut self, c: &Config, view: &crate::titlebar::View) -> MemoryRenderBuffer {
        let ch = choice(c);
        let ctx = self.ctx.clone();
        let t = self.fade_at();
        let (live, dress) = (&mut self.live, &mut self.dress);
        let s = view.scale.max(1);
        let mut raw = Self::raw(view.size);
        if let Some(v) = raw.viewports.get_mut(&ViewportId::ROOT) {
            v.native_pixels_per_point = Some(s as f32);
        }
        // Before the pass: a style set during one shows only in the next.
        dress.frame(live, &ctx, &ch, t);
        let mut out = ctx.run_ui(raw, |ui| {
            title_bar(ui, c, view);
        });
        self.tex.update(&out.textures_delta);
        out.textures_delta.clear();
        let prims = ctx.tessellate(out.shapes, s as f32);
        let (w, h) = ((view.size.0 * s).max(1) as usize, (view.size.1 * s).max(1) as usize);
        let mut buf = vec![0u8; w * h * 4];
        soft::draw(&mut buf, w, h, soft::Order::Rgba, &prims, &self.tex, s as f32);
        MemoryRenderBuffer::from_slice(&buf, Fourcc::Abgr8888, (w as i32, h as i32), s, Transform::Normal, None)
    }

    /// A panel in the Rivet look, as pixels.
    fn paint_with(&mut self, c: &Config, size: (i32, i32), body: impl FnOnce(&mut egui::Ui)) -> Vec<u8> {
        let ch = choice(c);
        let ctx = self.ctx.clone();
        let t = self.fade_at();
        let (live, dress) = (&mut self.live, &mut self.dress);
        let mut body = Some(body);
        // Before the pass: a style set during one shows only in the next, which left a panel
        // painted once in the colors before a change.
        dress.frame(live, &ctx, &ch, t);
        let mut out = ctx.run_ui(Self::raw(size), |ui| {
            let v = ui.visuals().clone();
            // The outline takes a little of the accent, so the panel reads as the desktop's own.
            // Under Glass, the glass of the desktop's own surfaces, with Glass's edge and lit along its top.
            let glass = rivet_look::glass::of(ui.ctx());
            let edge = if theme::retro() {
                egui::Stroke::new(2.0, theme::retro_frame(&v))
            } else if glass.is_some() {
                v.window_stroke
            } else {
                egui::Stroke::new(v.window_stroke.width.max(1.0), rivet_look::palette::mix(v.window_stroke.color, v.selection.bg_fill, 0.35))
            };
            let fill = if glass.is_some() { v.panel_fill } else { v.window_fill };
            let shown = egui::Frame::new().fill(fill).stroke(edge).corner_radius(theme::r_lg()).inner_margin(20.0).show(ui, |ui| {
                ui.set_min_size(ui.available_size());
                if let Some(body) = body.take() {
                    body(ui);
                }
            });
            if let Some(g) = glass {
                rivet_look::glass::paint_light(ui.painter(), shown.response.rect, egui::CornerRadius::same(theme::r_lg()), &g, v.dark_mode);
            }
        });
        self.tex.update(&out.textures_delta);
        out.textures_delta.clear();
        let prims = ctx.tessellate(out.shapes, 1.0);
        let (w, h) = (size.0 as usize, size.1 as usize);
        let mut buf = vec![0u8; w * h * 4];
        soft::draw(&mut buf, w, h, soft::Order::Rgba, &prims, &self.tex, 1.0);
        buf
    }
}

/// A panel's size on a screen this big. `items`: how many cards the sharing picker has.
fn panel_size(panel: Panel, c: &Config, screen: (i32, i32), items: usize) -> (i32, i32) {
    let fit = |w: i32, h: i32| (w.min(screen.0 - 40).max(120), h.min(screen.1 - 40).max(80));
    match panel {
        Panel::Keys => fit(1240, 84 + key_columns(c).iter().map(|p| key_height(p)).fold(0.0, f32::max) as i32),
        Panel::Quit => fit(440, 150),
        Panel::Share => {
            let n = items as i32;
            let per_row = n.clamp(2, 4);
            fit(40 + per_row * (THUMB.0 as i32 + 28), 150 + ((n + per_row - 1) / per_row) * (THUMB.1 as i32 + 78))
        }
        _ => fit(640, 160 + 24 * c.errors.len().min(12) as i32),
    }
}

fn chord_size(screen: (i32, i32), view: &crate::chord::View) -> (i32, i32) {
    ((420).min(screen.0 - 40).max(160), (116 + 32 * view.rows.len().max(1) as i32).min(screen.1 - 40).max(80))
}

fn shot_size(screen: (i32, i32), view: &crate::shot::View) -> (i32, i32) {
    let wide = 340 + if view.edit { 86 } else { 0 } + if view.size.is_some() { 110 } else { 0 };
    (wide.min(screen.0 - 40).max(160), 66)
}

/// `softcore --screenshot OUT.png`: one of Softcore's panels with sample content, drawn in
/// memory in the desktop's colors and saved as a picture, for checks and the docs.
/// SOFTCORE_PANEL picks it: keys (the default), quit, errors, chord or shot. SOFTCORE_THEME:
/// light or dark (else as the default settings say). Nothing is read from the settings file.
pub fn screenshot(out: &std::path::Path) -> Result<(), String> {
    let mut c = Config::from_text("");
    match std::env::var("SOFTCORE_THEME").as_deref() {
        Ok("light") => c.theme = crate::config::Theme::Light,
        Ok("dark") => c.theme = crate::config::Theme::Dark,
        _ => {}
    }
    let screen = (1920, 1080);
    let mut ui = Ui::new();
    // The look is taken up in a frame of its own, as it is in a session before any panel shows.
    ui.look(&c);
    let panel = std::env::var("SOFTCORE_PANEL").unwrap_or_default();
    let (pixels, size) = match panel.as_str() {
        "chord" => {
            let rows = [("T", "Terminal", false), ("F", "Files", false), ("E", "Edit", false), ("S", "Screenshots", true)];
            let view = crate::chord::View { title: "Mod+R".into(), rows: rows.iter().map(|(k, l, m)| (k.to_string(), l.to_string(), *m)).collect(), selected: 1, vim: false };
            let size = chord_size(screen, &view);
            (ui.paint_with(&c, size, |u| chord(u, &view, false)), size)
        }
        "shot" => {
            let view = crate::shot::View { size: Some((1280, 720)), pointer: false, edit: true, for_app: false, color: false };
            let size = shot_size(screen, &view);
            (ui.paint_with(&c, size, |u| shot(u, &view)), size)
        }
        name => {
            ui.panel = match name {
                "quit" => Panel::Quit,
                "errors" => Panel::Errors,
                "" | "keys" => Panel::Keys,
                other => return Err(format!("SOFTCORE_PANEL: no panel called {other}; keys, quit, errors, chord or shot")),
            };
            if ui.panel == Panel::Errors {
                c.errors = vec!["bind.Mod+Shift+Q: there is no key called \"Qq\"".into(), "gaps: \"wide\" isn't a number".into()];
            }
            let size = panel_size(ui.panel, &c, screen, 1);
            (ui.paint(&c, false, size, None), size)
        }
    };
    let img = egui::ColorImage::from_rgba_premultiplied([size.0 as usize, size.1 as usize], &pixels);
    rivet_kit::save_png(out, &img)
}

/// A title bar: the window's name in the middle of the room the buttons leave, and the
/// buttons, each lit as the pointer comes over it (close in the theme's colour for danger).
fn title_bar(ui: &mut egui::Ui, c: &Config, view: &crate::titlebar::View) {
    use crate::titlebar::{Part, buttons};
    let v = ui.visuals().clone();
    let own = |o: Option<[u8; 3]>, d: Color32| o.map_or(d, |c| Color32::from_rgb(c[0], c[1], c[2]));
    // Under Glass both are the glass of an app's frame, which the window's own bar continues.
    let glass = rivet_look::glass::of(ui.ctx()).is_some();
    let fill = if view.active || glass { own(if view.active { c.title_bar_active } else { c.title_bar_inactive }, v.panel_fill) } else { own(c.title_bar_inactive, v.extreme_bg_color) };
    let ink = own(c.title_bar_text, if view.active { v.strong_text_color() } else { v.weak_text_color() });
    let (w, h) = (view.size.0 as f32, view.size.1 as f32);
    let p = ui.painter().clone();
    if rivet_look::style::beige(ui.ctx()) {
        beige_title_bar(&p, &v, c, view);
        return;
    }
    p.rect_filled(Rect::from_min_size(Pos2::ZERO, Vec2::new(w, h)), 0.0, fill);
    let stroke = |c: Color32| egui::Stroke::new(1.4, c);
    for (part, r) in buttons(view.size.0, view.size.1, view.left) {
        let r = Rect::from_min_size(Pos2::new(r.x as f32, r.y as f32), Vec2::new(r.w as f32, r.h as f32));
        let lit = view.hover == Some(part);
        let danger = part == Part::Close;
        if lit {
            p.circle_filled(r.center(), (r.height() * 0.34).max(6.0), if danger { v.error_fg_color } else { v.widgets.hovered.bg_fill });
        }
        let ink = if lit && danger { Color32::WHITE } else { ink };
        let g = (r.height() * 0.13).max(3.5);
        let m = r.center();
        match part {
            Part::Close => {
                p.line_segment([m + Vec2::new(-g, -g), m + Vec2::new(g, g)], stroke(ink));
                p.line_segment([m + Vec2::new(-g, g), m + Vec2::new(g, -g)], stroke(ink));
            }
            // A square, or two on top of each other for one that fills the room already.
            Part::Maximize if view.maximized => {
                let k = g * 0.45;
                p.rect_stroke(Rect::from_center_size(m + Vec2::new(-k, k), Vec2::splat(g * 1.6)), 1.0, stroke(ink), egui::StrokeKind::Middle);
                p.line_segment([m + Vec2::new(-g * 0.35, -g), m + Vec2::new(g, -g)], stroke(ink));
                p.line_segment([m + Vec2::new(g, -g), m + Vec2::new(g, g * 0.35)], stroke(ink));
            }
            Part::Maximize => {
                p.rect_stroke(Rect::from_center_size(m, Vec2::splat(g * 2.0)), 1.0, stroke(ink), egui::StrokeKind::Middle);
            }
            // A window over another, to float; two side by side, to go back into a column.
            Part::Float if view.floating => {
                let r = Rect::from_center_size(m, Vec2::splat(g * 2.0));
                p.rect_stroke(r, 1.0, stroke(ink), egui::StrokeKind::Middle); // check-app: allow (a title-bar button's square, drawn to the bar's own scale)
                p.line_segment([Pos2::new(m.x, r.top()), Pos2::new(m.x, r.bottom())], stroke(ink));
            }
            Part::Float => {
                p.rect_stroke(Rect::from_center_size(m, Vec2::splat(g * 2.0)), 1.0, stroke(ink), egui::StrokeKind::Middle);
                p.rect_filled(Rect::from_min_size(m + Vec2::new(0.0, -g), Vec2::splat(g)), 1.0, ink);
            }
            Part::Bar => {}
        }
    }
    let room = view.size.0 - 2 * 3 * view.size.1;
    if room > 24 {
        let font = egui::TextStyle::Body.resolve(ui.style());
        let mut job = egui::text::LayoutJob::simple_singleline(view.title.clone(), font, ink);
        job.wrap = egui::text::TextWrapping::truncate_at_width(room as f32 - 16.0);
        let galley = ui.fonts_mut(|f| f.layout_job(job));
        let at = Pos2::new((w - galley.size().x) / 2.0, (h - galley.size().y) / 2.0);
        p.galley(at, galley, ink);
    }
}

/// Aged Beige's title bar: the gradient (the settings' own colors when they name them), the title
/// at the left in the bar's text color, and square raised buttons that press in.
fn beige_title_bar(p: &egui::Painter, v: &egui::Visuals, c: &Config, view: &crate::titlebar::View) {
    use crate::titlebar::{Part, buttons};
    let b = rivet_look::beige::of(v);
    let (w, h) = (view.size.0 as f32, view.size.1 as f32);
    let whole = Rect::from_min_size(Pos2::ZERO, Vec2::new(w, h));
    p.rect_filled(whole, 0.0, b.face); // check-app: allow (Aged Beige's title bars are square)
    let bar = whole.shrink(2.0);
    let own = if view.active { c.title_bar_active } else { c.title_bar_inactive };
    let mut ink = match own {
        Some([r, g, bl]) => {
            let fill = Color32::from_rgb(r, g, bl);
            p.rect_filled(bar, 0.0, fill); // check-app: allow (Aged Beige's title bars are square)
            theme::on(fill)
        }
        None => rivet_look::beige::paint_title(p, bar, &b, view.active),
    };
    if let Some([r, g, bl]) = c.title_bar_text {
        ink = Color32::from_rgb(r, g, bl);
    }
    let mut left = bar.left() + 6.0;
    let mut right = bar.right() - 4.0;
    for (part, r) in buttons(view.size.0, view.size.1, view.left) {
        let r = Rect::from_min_size(Pos2::new(r.x as f32, r.y as f32), Vec2::new(r.w as f32, r.h as f32));
        let side = (bar.height() - 4.0).max(10.0);
        let k = Rect::from_center_size(r.center(), Vec2::new(side + 2.0, side));
        if k.center().x < w / 2.0 {
            left = left.max(k.right() + 6.0);
        } else {
            right = right.min(k.left() - 6.0);
        }
        rivet_look::beige::paint_title_button(p, k, &b, false);
        let m = k.center();
        let g = (side * 0.22).max(2.5);
        let s = egui::Stroke::new(1.6, b.text);
        match part {
            Part::Close => {
                p.line_segment([m + Vec2::new(-g, -g), m + Vec2::new(g, g)], s);
                p.line_segment([m + Vec2::new(-g, g), m + Vec2::new(g, -g)], s);
            }
            Part::Maximize => {
                let r = Rect::from_center_size(m, Vec2::splat(g * 2.2));
                p.rect_stroke(r, 0.0, egui::Stroke::new(1.0, b.text), egui::StrokeKind::Middle); // check-app: allow (a title-bar button's square, drawn to the bar's own scale)
                p.line_segment([r.left_top() + Vec2::new(0.0, 1.0), r.right_top() + Vec2::new(0.0, 1.0)], egui::Stroke::new(2.0, b.text));
            }
            Part::Float => {
                p.rect_filled(Rect::from_min_size(m + Vec2::new(-g, g * 0.6), Vec2::new(g * 1.6, 2.0)), 0.0, b.text);
            }
            Part::Bar => {}
        }
    }
    if right - left > 24.0 {
        let font = rivet_look::fonts::ui_font((h * 0.45).clamp(11.0, 14.0));
        let mut job = egui::text::LayoutJob::simple_singleline(view.title.clone(), font, ink);
        job.wrap = egui::text::TextWrapping::truncate_at_width(right - left);
        let galley = p.ctx().fonts_mut(|f| f.layout_job(job));
        let at = Pos2::new(left, bar.center().y - galley.size().y / 2.0);
        p.galley(at, galley.clone(), ink);
        p.galley(at + Vec2::new(0.6, 0.0), galley, ink);
    }
}

fn shot(ui: &mut egui::Ui, view: &crate::shot::View) {
    let keys: &[(&str, &str)] = if view.color {
        &[("Click", "Pick this color"), ("Esc", "Cancel")]
    } else if view.for_app {
        &[("Enter", "Share"), ("S", "Display"), ("W", "Window"), ("Esc", "Cancel")]
    } else {
        &[("Enter", "Save"), ("Ctrl+C", "Copy"), ("E", "Edit"), ("Esc", "Cancel")]
    };
    ui.horizontal_centered(|ui| {
        for (i, &(key, what)) in keys.iter().enumerate() {
            if key == "E" && !view.edit {
                continue;
            }
            if i == 0 { main_key_cap(ui, key) } else { key_cap(ui, key) }
            ui.label(what);
            ui.add_space(10.0);
        }
        if let Some((w, h)) = view.size {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.weak(format!("{w} × {h}")));
        }
    });
}

/// The accent as a color for headings on the panel: as it is where it stands out from the
/// panel enough to read at that size, else darker (lighter on a dark panel) until it does, so
/// it keeps its hue.
fn accent_text(v: &egui::Visuals) -> Color32 { // check-app: allow (the accent as text on the panel, not text on a fill; rivet-look has no helper for that yet)
    let away = if rivet_look::palette::luminance(v.window_fill) > 0.18 { Color32::BLACK } else { Color32::WHITE };
    [0.0, 0.15, 0.3, 0.45, 0.6].into_iter().map(|t| rivet_look::palette::mix(v.selection.bg_fill, away, t)).find(|c| theme::contrast(*c, v.window_fill) >= 3.0).unwrap_or(v.strong_text_color())
}

/// A panel's title, in the accent.
fn heading(ui: &mut egui::Ui, text: impl Into<String>) {
    let color = accent_text(ui.visuals());
    ui.label(RichText::new(text.into()).heading().color(color));
}

/// A key as a small cap: the panel's surface with a little of the accent in it, outlined in
/// more of it (in Retro, in ink).
fn key_cap(ui: &mut egui::Ui, text: &str) {
    let v = ui.visuals().clone();
    let mix = rivet_look::palette::mix;
    let accent = v.selection.bg_fill;
    let fill = mix(v.window_fill, accent, if v.dark_mode { 0.20 } else { 0.10 });
    let line = if theme::retro() { theme::retro_line(&v) } else { mix(v.window_fill, accent, if v.dark_mode { 0.55 } else { 0.45 }) };
    egui::Frame::new().fill(fill).stroke(egui::Stroke::new(1.0, line)).corner_radius(theme::r_xs()).inner_margin(egui::Margin::symmetric(6, 2)).show(ui, |ui| {
        ui.label(RichText::new(text).strong().color(v.strong_text_color()));
    });
}

/// The key that does what the panel is there for, filled with the accent.
fn main_key_cap(ui: &mut egui::Ui, text: &str) {
    let v = ui.visuals().clone();
    let line = if theme::retro() { theme::retro_line(&v) } else { v.selection.bg_fill };
    egui::Frame::new().fill(v.selection.bg_fill).stroke(egui::Stroke::new(1.0, line)).corner_radius(theme::r_xs()).inner_margin(egui::Margin::symmetric(6, 2)).show(ui, |ui| {
        ui.label(RichText::new(text).strong().color(theme::on(v.selection.bg_fill)));
    });
}

/// What can follow a chord's keys: each key and what it does, the picked one marked.
fn chord(ui: &mut egui::Ui, view: &crate::chord::View, mod_is_alt: bool) {
    let modname = if mod_is_alt { "Alt" } else { "Super" };
    heading(ui, view.title.replace("Mod", modname));
    ui.add_space(8.0);
    let v = ui.visuals().clone();
    if view.rows.is_empty() {
        ui.weak("Nothing follows these keys.");
    }
    for (i, (key, label, more)) in view.rows.iter().enumerate() {
        let chosen = i == view.selected;
        // The picked one in the one selected look every Rivet app has.
        let (fill, line) = if chosen { theme::selected_tile(&v, v.window_fill) } else { (Color32::TRANSPARENT, egui::Stroke::NONE) };
        let frame = egui::Frame::new().fill(fill).stroke(line).corner_radius(theme::r_sm()).inner_margin(egui::Margin::symmetric(6, 2));
        frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                key_cap(ui, &key.replace("Mod", modname));
                ui.label(label);
                if *more {
                    ui.weak("›");
                }
            });
        });
    }
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        key_cap(ui, if view.vim { "Arrows or J K" } else { "Arrows" });
        ui.weak("Choose");
        ui.add_space(10.0);
        main_key_cap(ui, "Enter");
        ui.weak("Take");
        ui.add_space(10.0);
        key_cap(ui, "Esc");
        ui.weak("Leave");
    });
}

/// The bindings, in sections over three columns. The nine workspace keys are shown as one line
/// each way.
fn keys(ui: &mut egui::Ui, c: &Config, mod_is_alt: bool) {
    heading(ui, "Keys");
    ui.add_space(8.0);
    let modname = if mod_is_alt { "Alt" } else { "Super" };
    let section = accent_text(ui.visuals());
    let columns = key_columns(c);
    ui.columns(KEY_COLUMNS, |cols| {
        for (col, part) in cols.iter_mut().zip(&columns) {
            for (i, (name, rows)) in part.iter().enumerate() {
                if i > 0 {
                    col.add_space(8.0);
                }
                col.label(RichText::new(*name).strong().color(section));
                col.add_space(4.0);
                for (ks, label) in rows {
                    col.horizontal(|ui| {
                        for k in ks {
                            key_cap(ui, &k.replace("Mod", modname));
                        }
                        ui.add(egui::Label::new(label).truncate());
                    });
                }
            }
        }
    });
}

/// The keys panel's sections, in order.
const SECTIONS: [&str; 5] = ["Focus", "Windows and columns", "Workspaces and displays", "Screenshots", "Apps and session"];

/// How many columns the keys panel has, how tall a line of it is, and how much a section's
/// heading adds.
const KEY_COLUMNS: usize = 3;
const KEY_ROW: f32 = 28.0;
const KEY_SECTION: f32 = 32.0;

/// Which of the sections a binding goes in.
fn section(a: &Action) -> usize {
    match a {
        Action::Focus(_) | Action::FocusColumnFirst | Action::FocusColumnLast | Action::SwitchFloatingFocus | Action::SwitchWindows { .. } | Action::Overview(_) => 0,
        Action::FocusWorkspace(_) | Action::FocusWorkspaceBy(_) | Action::MoveToWorkspace { .. } | Action::MoveToWorkspaceBy { .. } | Action::FocusMonitor(_) | Action::MoveColumnToMonitor(_) | Action::WorkspaceScroll(_) | Action::WorkspaceLayout(_) => 2,
        Action::Screenshot | Action::ScreenshotScreen(_) | Action::ScreenshotWindow(_) => 3,
        Action::Spawn(_) | Action::Quit { .. } | Action::ShowHotkeyOverlay | Action::ReloadConfig | Action::ToggleShortcutsInhibit | Action::AppShortcut(..) | Action::PowerOffMonitors | Action::PowerOnMonitors | Action::ChangeVt(_) => 4,
        _ => 1,
    }
}

/// A section's heading and its lines: the keys that do the same thing, and what that is.
type Section = (&'static str, Vec<(Vec<String>, String)>);

/// The sections with something in them, split into the columns in order, as near the same
/// height as whole sections allow.
fn key_columns(c: &Config) -> Vec<Vec<Section>> {
    let mut sections: Vec<Section> = SECTIONS.iter().map(|s| (*s, Vec::new())).collect();
    for (s, k, l) in key_rows(c) {
        // Keys that do the same (the arrows and H J K L) share a line.
        match sections[s].1.iter_mut().find(|(_, label)| *label == l) {
            Some((keys, _)) => keys.push(k),
            None => sections[s].1.push((vec![k], l)),
        }
    }
    sections.retain(|(_, rows)| !rows.is_empty());
    let n = sections.len();
    let tallest = |a: usize, b: usize| key_height(&sections[..a]).max(key_height(&sections[a..b])).max(key_height(&sections[b..]));
    let (a, b) = (0..=n).flat_map(|a| (a..=n).map(move |b| (a, b))).min_by(|x, y| tallest(x.0, x.1).total_cmp(&tallest(y.0, y.1))).unwrap_or((n, n));
    let third = sections.split_off(b);
    let second = sections.split_off(a);
    vec![sections, second, third]
}

/// How tall a column of sections is on the keys panel.
fn key_height(part: &[Section]) -> f32 {
    part.iter().map(|(_, rows)| KEY_SECTION + KEY_ROW * rows.len() as f32).sum()
}

/// The lines of the keys panel: the section each goes in, the keys as written, and what they do.
fn key_rows(c: &Config) -> Vec<(usize, String, String)> {
    let mut rows: Vec<(usize, String, String)> = Vec::new();
    for b in &c.binds {
        // Its own title from the settings, or none at all.
        if let Some(t) = &b.title {
            if !t.is_empty() {
                rows.push((section(&b.action), b.shown.clone(), t.clone()));
            }
            continue;
        }
        let digit = b.key.len() == 1 && b.key.chars().all(|ch| ch.is_ascii_digit());
        let mut shown = b.shown.clone();
        let label = match (&b.action, digit) {
            (Action::FocusWorkspace(crate::config::WorkspaceRef::Index(0)), true) => {
                shown = shown.replace('1', "1…9");
                "Workspace by number".to_string()
            }
            (Action::MoveToWorkspace { to: crate::config::WorkspaceRef::Index(0), .. }, true) => {
                shown = shown.replace('1', "1…9");
                "Move to a workspace by number".to_string()
            }
            (Action::FocusWorkspace(_) | Action::MoveToWorkspace { .. }, true) => continue,
            (a, _) => a.label(),
        };
        // Media keys explain themselves.
        if b.key.starts_with("xf86") {
            continue;
        }
        rows.push((section(&b.action), shown, label));
    }
    rows
}

/// The window switcher: a card for each window, the chosen one outlined. A letter stands in
/// until the window's picture is ready.
fn switcher_panel(ui: &mut egui::Ui, sw: &mut crate::switcher::Switcher) {
    let heading = if sw.app {
        sw.cards.first().map(|c| if c.app.is_empty() { "This app".to_string() } else { c.app.clone() }).unwrap_or_else(|| "This app".to_string())
    } else {
        "Windows".to_string()
    };
    self::heading(ui, heading);
    ui.add_space(8.0);
    let v = ui.visuals().clone();
    let mut rects = Vec::new();
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
        for (i, card) in sw.cards.iter().enumerate() {
            let chosen = i == sw.selected;
            let frame = egui::Frame::new()
                .fill(if chosen { v.selection.bg_fill.gamma_multiply(0.35) } else { v.faint_bg_color })
                .stroke(if chosen { egui::Stroke::new(2.0, v.selection.bg_fill) } else { v.widgets.noninteractive.bg_stroke })
                .corner_radius(theme::r_md())
                .inner_margin(8.0);
            let shown = frame.show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_width(crate::switcher::THUMB.0);
                    let (area, _) = ui.allocate_exact_size(egui::vec2(crate::switcher::THUMB.0, crate::switcher::THUMB.1), egui::Sense::hover());
                    ui.painter().rect_filled(area, theme::r_sm(), v.extreme_bg_color);
                    if let Some(t) = &card.thumb {
                        let size = t.size_vec2();
                        let k = (area.width() / size.x).min(area.height() / size.y);
                        let fitted = Rect::from_center_size(area.center(), size * k);
                        egui::Image::new(egui::load::SizedTexture::new(t.id(), fitted.size())).paint_at(ui, fitted);
                    } else if let Some(ch) = card.title.chars().next() {
                        ui.painter().text(area.center(), egui::Align2::CENTER_CENTER, ch.to_uppercase().to_string(), egui::TextStyle::Heading.resolve(ui.style()), v.weak_text_color());
                    }
                    ui.add_space(4.0);
                    ui.add(egui::Label::new(RichText::new(&card.title).strong()).truncate());
                    if !card.app.is_empty() && card.app != card.title {
                        ui.add(egui::Label::new(RichText::new(&card.app).weak()).truncate());
                    }
                });
            });
            rects.push(shown.response.rect);
        }
    });
    sw.rects = rects;
    ui.add_space(10.0);
    ui.horizontal(|ui| {
        main_key_cap(ui, &sw.release_key);
        ui.label(if sw.release_key == "Enter" { "Switch" } else { "Release to switch" });
        ui.add_space(16.0);
        key_cap(ui, "Esc");
        ui.label("Stay");
    });
}

/// The sharing picker: a card for each display and window, the chosen one outlined.
fn share(ui: &mut egui::Ui, p: &mut crate::picker::Picker) {
    heading(ui, if p.app.is_empty() { "Share your screen".to_string() } else { format!("{} wants to share your screen", p.app) });
    ui.add_space(4.0);
    ui.weak("Choose a display or a window. It is shared until the app stops, or you close it.");
    ui.add_space(12.0);
    let v = ui.visuals().clone();
    let mut rects = Vec::new();
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
        for (i, item) in p.items.iter().enumerate() {
            let chosen = i == p.selected;
            let frame = egui::Frame::new()
                .fill(if chosen { v.selection.bg_fill.gamma_multiply(0.35) } else { v.faint_bg_color })
                .stroke(if chosen { egui::Stroke::new(2.0, v.selection.bg_fill) } else { v.widgets.noninteractive.bg_stroke })
                .corner_radius(theme::r_md())
                .inner_margin(8.0);
            let shown = frame.show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_width(THUMB.0);
                    let (area, _) = ui.allocate_exact_size(egui::vec2(THUMB.0, THUMB.1), egui::Sense::hover());
                    ui.painter().rect_filled(area, theme::r_sm(), v.extreme_bg_color);
                    if let Some(t) = &item.thumb {
                        // The picture keeps its shape, in the middle of its place.
                        let size = t.size_vec2();
                        let k = (area.width() / size.x).min(area.height() / size.y);
                        let fitted = Rect::from_center_size(area.center(), size * k);
                        egui::Image::new(egui::load::SizedTexture::new(t.id(), fitted.size())).paint_at(ui, fitted);
                    }
                    ui.add_space(4.0);
                    ui.add(egui::Label::new(RichText::new(&item.title).strong()).truncate());
                    ui.add(egui::Label::new(RichText::new(&item.detail).weak()).truncate());
                });
            });
            rects.push(shown.response.rect);
        }
    });
    p.rects = rects;
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        main_key_cap(ui, "Enter");
        ui.label("Share");
        ui.add_space(16.0);
        key_cap(ui, "Esc");
        ui.label("Cancel");
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn border_colors_fade_and_the_radius_does_not() {
        let a = Look { active: [0, 0, 0], inactive: [0, 0, 0], background: [0, 0, 0], radius: 4, ink: None };
        let b = Look { active: [200, 100, 0], inactive: [10, 10, 10], background: [255, 255, 255], radius: 12, ink: None };
        let m = a.towards(&b, 0.5);
        assert_eq!((m.active, m.radius), ([100, 50, 0], 12));
        assert_eq!(a.towards(&b, 1.0), b);
    }
}
