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

/// How far down the keys panel is scrolled, when the screen is too short for all of it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Scroll {
    at: f32,
    /// As far as it goes: nothing when every line fits.
    max: f32,
    /// How much of it shows at once.
    page: f32,
}

/// A press or a movement that scrolls the keys panel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ScrollTo {
    Start,
    End,
    /// By so many points, down when positive.
    By(f32),
    /// By a share of what shows.
    Page(f32),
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

/// The list of a chord's next keys as painted: what of, for a screen of which size, in which look.
struct ChordShown {
    view: crate::chord::View,
    screen: (i32, i32),
    look: u64,
    buffer: MemoryRenderBuffer,
    size: (i32, i32),
}

pub struct Ui {
    ctx: egui::Context,
    tex: soft::Textures,
    live: LiveLook,
    pub panel: Panel,
    buffer: Option<(MemoryRenderBuffer, (i32, i32))>,
    dirty: bool,
    /// The open panel's size on a screen this big, as last measured.
    size: Option<((i32, i32), (i32, i32))>,
    scroll: Scroll,
    /// The desktop's font and its size when last looked, and how much larger it wants text.
    font: (Option<(String, f32)>, f32),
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
    /// The title bar parts the desktop chose, so a new height makes room again.
    bars: rivet_look::decor::Choice,
    /// The list of a chord's next keys, as last painted, and the screen it was made to fit.
    chord: Option<ChordShown>,
    /// The note shown while a screenshot is chosen, as last painted.
    shot: Option<(crate::shot::View, MemoryRenderBuffer, (i32, i32), u64)>,
    /// The window switcher, as last painted, and the generation it was painted for.
    switcher: Option<(u64, MemoryRenderBuffer, (i32, i32), u64)>,
    /// Counts the times the look changed: a title bar painted in an older one is painted again.
    pub look_count: u64,
}

fn desktop_font() -> (Option<(String, f32)>, f32) {
    (rivet_look::fonts::desktop_font_cached(), rivet_look::a11y::text_scale())
}

fn choice(c: &Config) -> Choice {
    Choice {
        mode: match c.theme {
            // Nothing tells Softcore's own panels what the desktop chose, as a window system
            // tells an app: ask the desktop's settings directly.
            crate::config::Theme::System if rivet_look::palette::prefers_dark() => theme::Mode::Dark,
            crate::config::Theme::System => theme::Mode::Light,
            crate::config::Theme::Light => theme::Mode::Light,
            crate::config::Theme::Dark => theme::Mode::Dark,
        },
        accent: c.accent,
        follow_desktop_colors: c.follow_desktop_colors,
        text_size: 0.0,
    }
}

fn rgb(c: Color32) -> [u8; 3] {
    [c.r(), c.g(), c.b()]
}

impl Ui {
    pub fn new() -> Ui {
        Ui {
            ctx: egui::Context::default(),
            tex: soft::Textures::default(),
            live: LiveLook::new(),
            panel: Panel::None,
            buffer: None,
            dirty: true,
            size: None,
            scroll: Scroll::default(),
            font: desktop_font(),
            look: None,
            drawn: None,
            fade_look: None,
            dress: Dress::default(),
            fade: None,
            dark: rivet_look::palette::prefers_dark(),
            style: rivet_look::style::desktop(),
            strength: rivet_look::style::strength(),
            glass: crate::glass::desktop(),
            bars: rivet_look::decor::desktop(),
            chord: None,
            shot: None,
            switcher: None,
            look_count: 0,
        }
    }

    pub fn show(&mut self, panel: Panel) {
        if self.panel != panel {
            self.panel = panel;
            self.scroll = Scroll::default();
            self.dirty = true;
        }
    }

    /// Whether the keys panel is open with more in it than the screen shows.
    pub fn scrolls(&self) -> bool {
        self.panel == Panel::Keys && self.scroll.max > 0.0
    }

    /// Scroll the keys panel, as far as it goes; true when it moved.
    pub fn scroll(&mut self, to: ScrollTo) -> bool {
        let s = &mut self.scroll;
        let at = match to {
            ScrollTo::Start => 0.0,
            ScrollTo::End => s.max,
            ScrollTo::By(d) => s.at + d,
            ScrollTo::Page(share) => s.at + s.page * share,
        };
        let moved = at.clamp(0.0, s.max) != s.at;
        s.at = at.clamp(0.0, s.max);
        self.dirty |= moved;
        moved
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
        let bars = rivet_look::decor::desktop();
        let font = desktop_font();
        if new.palette() == self.live.palette() && dark == self.dark && style == self.style && strength == self.strength && glass == self.glass && bars == self.bars && font == self.font {
            return false;
        }
        self.fade_from(fade);
        self.glass = glass;
        self.bars = bars;
        self.font = font;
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
        let size = self.panel_size_on(c, mod_is_alt, screen, picker.as_ref().map_or(1, |p| p.items.len()));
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
        if let Some(shown) = &self.chord
            && shown.view == *view
            && shown.screen == screen
            && shown.look == self.look_count
        {
            return (shown.buffer.clone(), shown.size);
        }
        let (size, pixels) = self.paint_chord(c, mod_is_alt, screen, view);
        let buffer = MemoryRenderBuffer::from_slice(&pixels, Fourcc::Abgr8888, size, 1, Transform::Normal, None);
        self.chord = Some(ChordShown { view: view.clone(), screen, look: self.look_count, buffer: buffer.clone(), size });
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

    /// The open panel's size on a screen this big. `items`: how many cards the sharing picker has.
    fn panel_size_on(&mut self, c: &Config, mod_is_alt: bool, screen: (i32, i32), items: usize) -> (i32, i32) {
        if self.panel == Panel::Share {
            return share_size(screen, items);
        }
        if !self.dirty
            && let Some((s, size)) = self.size
            && s == screen
        {
            return size;
        }
        let size = match self.panel {
            Panel::Quit => self.measured(c, screen, 440, quit),
            Panel::Errors => self.measured(c, screen, 640, |ui| errors(ui, c)),
            _ => self.measured(c, screen, KEYS_WIDE, |ui| keys(ui, c, mod_is_alt, None)),
        };
        self.size = Some((screen, size));
        size
    }

    /// The size of a panel with this in it on a screen this big, in the font and text size in use:
    /// `wide`, or wider where a row needs it, and as tall as it comes out.
    fn measured(&mut self, c: &Config, screen: (i32, i32), wide: i32, mut body: impl FnMut(&mut egui::Ui)) -> (i32, i32) {
        let (mut w, most) = fit(screen, wide, i32::MAX);
        let mut all = self.lay_out(c, (w, most), false, &mut body).1;
        if all.width().ceil() as i32 > w {
            w = fit(screen, all.width().ceil() as i32, 0).0;
            all = self.lay_out(c, (w, most), false, &mut body).1;
        }
        fit(screen, w, all.height().ceil() as i32)
    }

    fn lay_out_chord(&mut self, c: &Config, mod_is_alt: bool, screen: (i32, i32), view: &crate::chord::View) -> ((i32, i32), egui::FullOutput) {
        let size = self.measured(c, screen, 420, |ui| chord(ui, view, mod_is_alt, 0.0));
        let all = self.lay_out(c, size, false, |ui| chord(ui, view, mod_is_alt, 0.0)).1;
        let over = (all.height().ceil() - size.1 as f32).max(0.0);
        (size, self.lay_out(c, size, true, |ui| chord(ui, view, mod_is_alt, over)).0)
    }

    fn paint_chord(&mut self, c: &Config, mod_is_alt: bool, screen: (i32, i32), view: &crate::chord::View) -> ((i32, i32), Vec<u8>) {
        let (size, out) = self.lay_out_chord(c, mod_is_alt, screen, view);
        (size, self.pixels(out, size))
    }

    fn paint_keys(&mut self, c: &Config, mod_is_alt: bool, size: (i32, i32)) -> egui::FullOutput {
        let (_, all) = self.lay_out(c, size, false, |ui| keys(ui, c, mod_is_alt, None));
        if all.height().ceil() as i32 <= size.1 {
            self.scroll = Scroll::default();
            return self.lay_out(c, size, true, |ui| keys(ui, c, mod_is_alt, None)).0;
        }
        let mut scroll = self.scroll;
        let mut out = self.lay_out(c, size, true, |ui| keys(ui, c, mod_is_alt, Some(&mut scroll))).0;
        // Scrolled past the end (the text got smaller): once more, at the end.
        if scroll.at > scroll.max {
            scroll.at = scroll.max;
            out = self.lay_out(c, size, true, |ui| keys(ui, c, mod_is_alt, Some(&mut scroll))).0;
        }
        self.scroll = scroll;
        out
    }

    fn paint(&mut self, c: &Config, mod_is_alt: bool, size: (i32, i32), picker: Option<&mut crate::picker::Picker>) -> Vec<u8> {
        let panel = self.panel;
        if panel == Panel::Keys {
            let out = self.paint_keys(c, mod_is_alt, size);
            return self.pixels(out, size);
        }
        self.paint_with(c, size, |ui| match panel {
            Panel::Quit => quit(ui),
            Panel::Errors => errors(ui, c),
            Panel::Share => {
                if let Some(p) = picker {
                    share(ui, p);
                }
            }
            Panel::Keys | Panel::None => {}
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
        let out = self.lay_out(c, size, true, body).0;
        self.pixels(out, size)
    }

    /// A panel in the Rivet look, as shapes, and the room it takes: all of `size` when it is to
    /// `fill` it, else what is in it, however tall.
    fn lay_out(&mut self, c: &Config, size: (i32, i32), fill: bool, body: impl FnOnce(&mut egui::Ui)) -> (egui::FullOutput, Rect) {
        let mut took = Rect::NOTHING;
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
            let back = if glass.is_some() { v.panel_fill } else { v.window_fill };
            let shown = egui::Frame::new().fill(back).stroke(edge).corner_radius(theme::r_lg()).inner_margin(20.0).show(ui, |ui| {
                if fill {
                    ui.set_min_size(ui.available_size());
                }
                if let Some(body) = body.take() {
                    body(ui);
                }
            });
            took = shown.response.rect;
            if let Some(g) = glass {
                rivet_look::glass::paint_light(ui.painter(), shown.response.rect, egui::CornerRadius::same(theme::r_lg()), &g, v.dark_mode);
            }
        });
        self.tex.update(&out.textures_delta);
        out.textures_delta.clear();
        (out, took)
    }

    fn pixels(&mut self, out: egui::FullOutput, size: (i32, i32)) -> Vec<u8> {
        let prims = self.ctx.tessellate(out.shapes, 1.0);
        let (w, h) = (size.0 as usize, size.1 as usize);
        let mut buf = vec![0u8; w * h * 4];
        soft::draw(&mut buf, w, h, soft::Order::Rgba, &prims, &self.tex, 1.0);
        buf
    }
}

/// A panel's size, kept inside a screen this big.
fn fit(screen: (i32, i32), w: i32, h: i32) -> (i32, i32) {
    (w.min(screen.0 - 40).max(120), h.min(screen.1 - 40).max(80))
}

/// The sharing picker's size on a screen this big, with this many cards.
fn share_size(screen: (i32, i32), items: usize) -> (i32, i32) {
    let n = items as i32;
    let per_row = n.clamp(2, 4);
    fit(screen, 40 + per_row * (THUMB.0 as i32 + 28), 150 + ((n + per_row - 1) / per_row) * (THUMB.1 as i32 + 78))
}

fn shot_size(screen: (i32, i32), view: &crate::shot::View) -> (i32, i32) {
    let wide = 340 + if view.edit { 86 } else { 0 } + if view.for_app { 90 } else { 0 } + if view.size.is_some() { 110 } else { 0 };
    (wide.min(screen.0 - 40).max(160), 66)
}

/// `softcore --screenshot OUT.png`: one of Softcore's panels with sample content, drawn in
/// memory in the desktop's colors and saved as a picture, for checks and the docs.
/// SOFTCORE_PANEL picks it: keys (the default), quit, errors, chord or shot. SOFTCORE_THEME:
/// light or dark (else as the default settings say). SOFTCORE_SCREEN: the screen it is made to
/// fit, as WIDTHxHEIGHT (1920x1080). Nothing is read from the settings file.
pub fn screenshot(out: &std::path::Path) -> Result<(), String> {
    let mut c = Config::from_text("");
    match std::env::var("SOFTCORE_THEME").as_deref() {
        Ok("light") => c.theme = crate::config::Theme::Light,
        Ok("dark") => c.theme = crate::config::Theme::Dark,
        _ => {}
    }
    let screen = match std::env::var("SOFTCORE_SCREEN") {
        Ok(s) => s.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))).ok_or(format!("SOFTCORE_SCREEN: {s:?} isn't WIDTHxHEIGHT"))?,
        Err(_) => (1920, 1080),
    };
    let mut ui = Ui::new();
    // The look is taken up in a frame of its own, as it is in a session before any panel shows.
    ui.look(&c);
    let panel = std::env::var("SOFTCORE_PANEL").unwrap_or_default();
    let (pixels, size) = match panel.as_str() {
        "chord" => {
            let rows = [("T", "Terminal", false), ("F", "Files", false), ("E", "Edit", false), ("S", "Screenshots", true)];
            let view = crate::chord::View { title: "Mod+R".into(), rows: rows.iter().map(|(k, l, m)| (k.to_string(), l.to_string(), *m)).collect(), selected: 1, vim: false };
            let (size, pixels) = ui.paint_chord(&c, false, screen, &view);
            (pixels, size)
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
            let size = ui.panel_size_on(&c, false, screen, 1);
            (ui.paint(&c, false, size, None), size)
        }
    };
    let img = egui::ColorImage::from_rgba_premultiplied([size.0 as usize, size.1 as usize], &pixels);
    rivet_kit::save_png(out, &img)
}

/// A title bar, drawn as every Rivet title bar is (rivet-look's decor): the window's name, and
/// the buttons lit as the pointer comes over them, in the colors the settings name, if any.
fn title_bar(ui: &mut egui::Ui, c: &Config, view: &crate::titlebar::View) {
    use crate::titlebar::Part;
    use rivet_look::decor::{Button, State, paint};
    let icon = view.icon.as_ref().map(|i| ui.ctx().load_texture("window-icon", i.0.clone(), egui::TextureOptions::LINEAR));
    let own = |o: Option<[u8; 3]>| o.map(|c| Color32::from_rgb(c[0], c[1], c[2]));
    let hover = view.hover.and_then(|p| match p {
        Part::Close => Some(Button::Close),
        Part::Maximize => Some(Button::Maximize),
        Part::Float => Some(Button::Float),
        Part::Bar => None,
    });
    let r = Rect::from_min_size(Pos2::ZERO, Vec2::new(view.size.0 as f32, view.size.1 as f32));
    let state = State {
        title: &view.title,
        active: view.active,
        hover,
        over_buttons: view.over_buttons,
        pressed: false,
        maximized: view.maximized,
        floating: view.floating,
        icon: icon.as_ref().map(|t| t.id()),
        minimize_is: Button::Float,
        fill: own(if view.active { c.title_bar_active } else { c.title_bar_inactive }),
        ink: own(c.title_bar_text),
    };
    paint(ui.painter(), r, &view.bar, &state);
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
            if i == 0 {
                main_key_cap(ui, key)
            } else {
                key_cap(ui, key)
            }
            ui.label(what);
            ui.add_space(10.0);
        }
        // The size goes at the far end only where it fits beside the keys, never over them.
        if let Some((w, h)) = view.size {
            let text = format!("{w} × {h}");
            let wide = ui.painter().layout_no_wrap(text.clone(), egui::TextStyle::Body.resolve(ui.style()), Color32::WHITE).size().x;
            if ui.available_width() >= wide + 8.0 {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.weak(text));
            }
        }
    });
}

/// The accent as a color for headings on the panel: as it is where it stands out from the
/// panel enough to read at that size, else darker (lighter on a dark panel) until it does, so
/// it keeps its hue.
fn accent_text(v: &egui::Visuals) -> Color32 {
    // check-app: allow (the accent as text on the panel, not text on a fill; rivet-look has no helper for that yet)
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

/// The question before leaving.
fn quit(ui: &mut egui::Ui) {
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

/// The settings that couldn't be read.
fn errors(ui: &mut egui::Ui, c: &Config) {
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

/// What can follow a chord's keys: each key and what it does, the picked one marked. `over`: how
/// much taller that is than the room there is, when the keys scroll to keep the picked one in
/// view.
fn chord(ui: &mut egui::Ui, view: &crate::chord::View, mod_is_alt: bool, over: f32) {
    let modname = if mod_is_alt { "Alt" } else { "Super" };
    heading(ui, view.title.replace("Mod", modname));
    ui.add_space(8.0);
    if over > 0.0 {
        let room = ui.available_height() - foot_height(ui);
        // As far down the list as the picked key is: that always has it whole in view.
        let at = over * view.selected as f32 / (view.rows.len().max(2) - 1) as f32;
        seen_bar(ui);
        egui::ScrollArea::vertical().max_height(room).auto_shrink([false, false]).scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible).vertical_scroll_offset(at).show(ui, |ui| chord_rows(ui, view, modname));
    } else {
        chord_rows(ui, view, modname);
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

/// A scroll bar that is always there to be seen, in the style's own look.
fn seen_bar(ui: &mut egui::Ui) {
    if rivet_look::style::of(ui.ctx()) != Style::Beige {
        // Always there to be seen, beside the keys: nothing here is hovered to bring it out.
        ui.spacing_mut().scroll = egui::style::ScrollStyle { bar_width: 8.0, ..egui::style::ScrollStyle::solid() };
    }
    if rivet_look::glass::of(ui.ctx()).is_some() {
        // Lines fade out into a solid color at the ends, which shows as a band on glass.
        ui.spacing_mut().scroll.fade.strength = 0.0;
    }
}

/// A line of keys at the foot of a panel, and the room over it.
fn foot_height(ui: &egui::Ui) -> f32 {
    let gap = ui.spacing().item_spacing.y;
    8.0 + gap + (ui.text_style_height(&egui::TextStyle::Body) + 2.0 * CAP_TOP).max(ui.spacing().interact_size.y)
}

/// The keys that can follow, one to a row.
fn chord_rows(ui: &mut egui::Ui, view: &crate::chord::View, modname: &str) {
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
                if chosen {
                    ui.label(RichText::new(label.as_str()).color(theme::selected_text(&v, v.text_color())));
                    if *more {
                        ui.label(RichText::new("›").color(theme::selected_weak(&v, v.weak_text_color())));
                    }
                } else {
                    ui.label(label);
                    if *more {
                        ui.weak("›");
                    }
                }
            });
        });
    }
}

/// The bindings, in sections over as many columns as their keys and words have room in. The nine
/// workspace keys are shown as one line each way. `scroll`: the sections scroll under the title,
/// in the room there is.
fn keys(ui: &mut egui::Ui, c: &Config, mod_is_alt: bool, scroll: Option<&mut Scroll>) {
    ui.horizontal(|ui| {
        heading(ui, "Keys");
        if scroll.is_some() {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.weak("Scroll");
                key_cap(ui, "Arrows");
            });
        }
    });
    ui.add_space(8.0);
    let modname = if mod_is_alt { "Alt" } else { "Super" };
    let mut sections = key_sections(c);
    for (_, rows) in &mut sections {
        for k in rows.iter_mut().flat_map(|(ks, _)| ks) {
            *k = k.replace("Mod", modname);
        }
    }
    let Some(scroll) = scroll else { return key_columns(ui, sections) };
    seen_bar(ui);
    let shown = egui::ScrollArea::vertical().auto_shrink([false, false]).scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible).vertical_scroll_offset(scroll.at).show(ui, |ui| key_columns(ui, sections));
    scroll.page = shown.inner_rect.height();
    scroll.max = (shown.content_size.y - scroll.page).max(0.0);
}

/// The sections, side by side.
fn key_columns(ui: &mut egui::Ui, sections: Vec<Section>) {
    let gap = ui.spacing().item_spacing.x;
    let need = sections.iter().flat_map(|(_, rows)| rows).map(|(ks, label)| keys_wide(ui, ks) + gap + words_wide(ui, label)).fold(0.0, f32::max);
    let n = (((ui.available_width() + gap) / (need + gap)) as usize).clamp(1, KEY_COLUMNS);
    let section = accent_text(ui.visuals());
    ui.columns(n, |cols| {
        for (col, part) in cols.iter_mut().zip(split_sections(sections, n)) {
            for (i, (name, rows)) in part.iter().enumerate() {
                if i > 0 {
                    col.add_space(8.0);
                }
                col.label(RichText::new(*name).strong().color(section));
                col.add_space(4.0);
                for (ks, label) in rows {
                    key_row(col, ks, label);
                }
            }
        }
    });
}

/// How wide a text is in the panel's own size.
fn text_wide(ui: &egui::Ui, text: &str) -> f32 {
    ui.painter().layout_no_wrap(text.to_string(), egui::TextStyle::Body.resolve(ui.style()), Color32::WHITE).size().x
}

/// How wide some key caps are side by side.
fn keys_wide(ui: &egui::Ui, ks: &[String]) -> f32 {
    ks.iter().map(|k| text_wide(ui, k) + CAP_WIDE).sum::<f32>() + ui.spacing().item_spacing.x * ks.len().saturating_sub(1) as f32
}

/// The least room for a line's words beside its keys: all of them, or enough that they wrap
/// well.
fn words_wide(ui: &egui::Ui, label: &str) -> f32 {
    text_wide(ui, label).min(egui::TextStyle::Body.resolve(ui.style()).size * 11.0)
}

/// Keys that do the same thing, and what that is beside them, on more lines where it doesn't
/// fit on one.
fn key_row(ui: &mut egui::Ui, ks: &[String], label: &str) {
    let wide = ui.available_width();
    let gap = ui.spacing().item_spacing.x;
    let mut from = 0;
    while from < ks.len() {
        let mut to = from + 1;
        while to < ks.len() && keys_wide(ui, &ks[from..=to]) <= wide {
            to += 1;
        }
        let beside = to == ks.len() && keys_wide(ui, &ks[from..to]) + gap + words_wide(ui, label) <= wide;
        ui.horizontal_top(|ui| {
            for k in &ks[from..to] {
                key_cap(ui, k);
            }
            if beside {
                ui.vertical(|ui| {
                    // Level with the words in the caps.
                    ui.add_space(CAP_TOP);
                    ui.add(egui::Label::new(label).wrap());
                });
            }
        });
        if to == ks.len() && !beside {
            ui.add(egui::Label::new(label).wrap());
        }
        from = to;
    }
}

/// The keys panel's sections, in order.
const SECTIONS: [&str; 5] = ["Focus", "Windows and columns", "Workspaces and displays", "Screenshots", "Apps and session"];

/// How wide the keys panel is, and the most columns it has.
const KEYS_WIDE: i32 = 1240;
const KEY_COLUMNS: usize = 3;

/// What a key cap adds to the width of its text, and over it: its margin and its outline.
const CAP_WIDE: f32 = 14.0;
const CAP_TOP: f32 = 3.0;

/// Which of the sections a binding goes in.
fn section(a: &Action) -> usize {
    match a {
        Action::Focus(_) | Action::FocusColumnFirst | Action::FocusColumnLast | Action::SwitchFloatingFocus | Action::SwitchWindows { .. } | Action::Overview(_) => 0,
        Action::FocusWorkspace(_) | Action::FocusWorkspaceBy(_) | Action::MoveToWorkspace { .. } | Action::MoveToWorkspaceBy { .. } | Action::FocusMonitor(_) | Action::MoveColumnToMonitor(_) | Action::WorkspaceScroll(_) | Action::WorkspaceLayout(_) => 2,
        Action::Screenshot | Action::ScreenshotScreen(_) | Action::ScreenshotWindow(_) => 3,
        Action::Spawn(_) | Action::Quit { .. } | Action::ShowHotkeyOverlay | Action::ReloadConfig | Action::ToggleShortcutsInhibit | Action::ShortcutsInhibit(_) | Action::AppShortcut(..) | Action::PowerOffMonitors | Action::PowerOnMonitors | Action::ChangeVt(_) | Action::Zoom(_) => 4,
        _ => 1,
    }
}

/// A section's heading and its lines: the keys that do the same thing, and what that is.
type Section = (&'static str, Vec<(Vec<String>, String)>);

/// The sections with something in them, in order.
fn key_sections(c: &Config) -> Vec<Section> {
    let mut sections: Vec<Section> = SECTIONS.iter().map(|s| (*s, Vec::new())).collect();
    for (s, k, l) in key_rows(c) {
        // Keys that do the same (the arrows and H J K L) share a line.
        match sections[s].1.iter_mut().find(|(_, label)| *label == l) {
            Some((keys, _)) => keys.push(k),
            None => sections[s].1.push((vec![k], l)),
        }
    }
    sections.retain(|(_, rows)| !rows.is_empty());
    sections
}

/// The sections split into `columns` (three at most) in order, as near the same height as whole
/// sections allow.
fn split_sections(mut sections: Vec<Section>, columns: usize) -> Vec<Vec<Section>> {
    // In lines: a section's heading and the room over it take a little more than one.
    let tall = |part: &[Section]| part.iter().map(|(_, rows)| 1.2 + rows.len() as f32).sum::<f32>();
    let n = sections.len();
    let tallest = |a: usize, b: usize| tall(&sections[..a]).max(tall(&sections[a..b])).max(tall(&sections[b..]));
    let (a, b) = (0..=n).flat_map(|a| (a..=n).map(move |b| (a, b))).filter(|(a, b)| (columns > 1 || *a == n) && (columns > 2 || *b == n)).min_by(|x, y| tallest(x.0, x.1).total_cmp(&tallest(y.0, y.1))).unwrap_or((n, n));
    let third = sections.split_off(b);
    let second = sections.split_off(a);
    vec![sections, second, third]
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
    let heading = if sw.app { sw.cards.first().map(|c| if c.app.is_empty() { "This app".to_string() } else { c.app.clone() }).unwrap_or_else(|| "This app".to_string()) } else { "Windows".to_string() };
    self::heading(ui, heading);
    ui.add_space(8.0);
    let v = ui.visuals().clone();
    let mut rects = Vec::new();
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
        for (i, card) in sw.cards.iter().enumerate() {
            let chosen = i == sw.selected;
            let frame = egui::Frame::new().fill(if chosen { v.selection.bg_fill.gamma_multiply(0.35) } else { v.faint_bg_color }).stroke(if chosen { egui::Stroke::new(2.0, v.selection.bg_fill) } else { v.widgets.noninteractive.bg_stroke }).corner_radius(theme::r_md()).inner_margin(8.0);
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
            let frame = egui::Frame::new().fill(if chosen { v.selection.bg_fill.gamma_multiply(0.35) } else { v.faint_bg_color }).stroke(if chosen { egui::Stroke::new(2.0, v.selection.bg_fill) } else { v.widgets.noninteractive.bg_stroke }).corner_radius(theme::r_md()).inner_margin(8.0);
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

    /// The words that can be read in full on the keys panel as it is painted: inside it, inside
    /// what scrolls, and not cut short.
    fn readable(out: &egui::FullOutput, size: (i32, i32)) -> Vec<String> {
        let panel = Rect::from_min_size(Pos2::ZERO, Vec2::new(size.0 as f32, size.1 as f32));
        let mut texts = Vec::new();
        for s in &out.shapes {
            if let egui::Shape::Text(t) = &s.shape
                && !t.galley.elided
                && panel.intersect(s.clip_rect).expand(0.5).contains_rect(t.galley.rect.translate(t.pos.to_vec2()))
            {
                texts.push(t.galley.text().to_string());
            }
        }
        texts
    }

    #[test]
    fn every_key_can_be_read_at_any_text_size_on_any_screen() {
        let mut c = Config::from_text("");
        c.animations = false;
        let mut all: Vec<String> = Vec::new();
        for (_, rows) in key_sections(&c) {
            for (ks, label) in rows {
                all.extend(ks.iter().map(|k| k.replace("Mod", "Super")));
                all.push(label);
            }
        }
        for style in [Style::Modern, Style::Retro, Style::Glass, Style::Beige] {
            // As in the desktop's font, larger, twice as large, and in a wider and taller font.
            for (larger, family) in [(1.0, egui::FontFamily::Proportional), (1.1, egui::FontFamily::Proportional), (1.5, egui::FontFamily::Proportional), (2.0, egui::FontFamily::Proportional), (1.2, egui::FontFamily::Monospace)] {
                let mut ui = Ui::new();
                ui.live.set_style(Some(style));
                ui.look(&c);
                ui.ctx.all_styles_mut(|s| {
                    for f in s.text_styles.values_mut() {
                        f.size *= larger;
                        f.family = family.clone();
                    }
                });
                // 1366x768 and 1920x1080, each also at a scale of 1.5, and a display on its side.
                for screen in [(1366, 768), (1920, 1080), (911, 512), (1280, 720), (720, 1280)] {
                    let about = format!("{style:?}, text {larger} {family:?}, {screen:?}");
                    ui.show(Panel::None);
                    ui.show(Panel::Keys);
                    let size = ui.panel_size_on(&c, false, screen, 1);
                    assert!(size.0 <= screen.0 && size.1 <= screen.1, "{about}: {size:?} is larger than the screen");
                    let mut seen = Vec::new();
                    loop {
                        let out = ui.paint_keys(&c, false, size);
                        seen.extend(readable(&out, size));
                        if !ui.scroll(ScrollTo::Page(0.5)) {
                            break;
                        }
                    }
                    let missing: Vec<&String> = all.iter().filter(|t| !seen.contains(t)).collect();
                    assert!(missing.is_empty(), "{about}: can't be read: {missing:?}");
                }
            }
        }
    }

    #[test]
    fn the_other_panels_can_be_read_at_any_text_size() {
        let mut c = Config::from_text("");
        c.errors = vec!["gaps: not a number".into(); 12];
        let keys = ["A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L"];
        for style in [Style::Modern, Style::Retro, Style::Glass, Style::Beige] {
            for larger in [1.0, 1.5, 2.0] {
                let mut ui = Ui::new();
                ui.live.set_style(Some(style));
                ui.look(&c);
                ui.ctx.all_styles_mut(|s| s.text_styles.values_mut().for_each(|f| f.size *= larger));
                for screen in [(1366, 768), (1920, 1080), (911, 512)] {
                    let about = format!("{style:?}, text {larger}, {screen:?}");
                    ui.show(Panel::Quit);
                    let size = ui.panel_size_on(&c, false, screen, 1);
                    let seen = readable(&ui.lay_out(&c, size, true, quit).0, size);
                    for t in ["Leave Softcore?", "Every open window closes with it.", "Enter", "Leave", "Esc", "Stay"] {
                        assert!(seen.iter().any(|s| s == t), "{about}: can't read {t:?}");
                    }
                    // A short list, and one too long for the smaller screens: the picked key
                    // and the line at the foot are there wherever it is.
                    for n in [3, 12] {
                        for selected in 0..n {
                            let rows = keys[..n].iter().map(|k| (k.to_string(), format!("Runs {k}"), false)).collect();
                            let view = crate::chord::View { title: "Mod+R".into(), rows, selected, vim: false };
                            let (size, out) = ui.lay_out_chord(&c, false, screen, &view);
                            assert!(size.0 <= screen.0 && size.1 <= screen.1, "{about}: {size:?} is larger than the screen");
                            let seen = readable(&out, size);
                            for t in ["Super+R", keys[selected], &format!("Runs {}", keys[selected]), "Choose", "Enter", "Take", "Esc", "Leave"] {
                                assert!(seen.iter().any(|s| s == t), "{about}, {n} keys: can't read {t:?}");
                            }
                        }
                    }
                }
                ui.show(Panel::Errors);
                let size = ui.panel_size_on(&c, false, (1920, 1080), 1);
                let seen = readable(&ui.lay_out(&c, size, true, |u| errors(u, &c)).0, size);
                assert!(seen.iter().any(|s| s == "Close") && seen.iter().filter(|s| s.starts_with("gaps")).count() == 12, "{style:?}, text {larger}: the settings that couldn't be read");
            }
        }
    }

    #[test]
    fn the_keys_panel_scrolls_only_when_it_is_too_long_and_no_further_than_its_end() {
        let c = Config::from_text("");
        let mut ui = Ui::new();
        ui.look(&c);
        ui.show(Panel::Keys);
        let size = ui.panel_size_on(&c, false, (4000, 4000), 1);
        ui.paint_keys(&c, false, size);
        assert!(!ui.scrolls());
        assert!(!ui.scroll(ScrollTo::End));
        ui.touch();
        let size = ui.panel_size_on(&c, false, (900, 400), 1);
        ui.paint_keys(&c, false, size);
        assert!(ui.scrolls());
        assert!(!ui.scroll(ScrollTo::By(-50.0)), "it is at the start");
        assert!(ui.scroll(ScrollTo::By(1e6)));
        assert_eq!(ui.scroll.at, ui.scroll.max);
        assert!(!ui.scroll(ScrollTo::End), "it is at the end");
        ui.show(Panel::None);
        ui.show(Panel::Keys);
        assert_eq!(ui.scroll.at, 0.0, "opened again, it starts at the top");
    }
}
