use std::collections::VecDeque;
use std::sync::Arc;
use std::time::Duration;

use egui::{Context, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Ui, Vec2, ViewportCommand, ViewportId};

use crate::soft::{Textures, render_scaled};
use crate::{Fonts, Picture};

/// What a [`Scene`] draws each frame: any `FnMut(&mut egui::Ui)`, or a whole app.
pub trait Draw {
    fn draw(&mut self, ui: &mut Ui);

    /// Change a frame's input before egui sees it.
    fn raw_input(&mut self, _ctx: &Context, _raw: &mut RawInput) {}

    /// The color behind everything, 0–1 in gamma space.
    fn clear_color(&self, visuals: &egui::Visuals) -> [f32; 4] {
        let c = visuals.panel_fill;
        [c.r() as f32 / 255.0, c.g() as f32 / 255.0, c.b() as f32 / 255.0, c.a() as f32 / 255.0]
    }
}

impl<F: FnMut(&mut Ui)> Draw for F {
    fn draw(&mut self, ui: &mut Ui) {
        self(ui)
    }
}

/// Frames run this many at most while settling: an endless animation stops there.
const SETTLE_LIMIT: usize = 600;

/// egui running in memory, on a clock that moves exactly `1 / rate` seconds a frame, so each run
/// gives the same frames. Nothing waits for a screen and nothing can take focus.
pub struct Scene<'a> {
    ctx: Context,
    draw: Box<dyn Draw + 'a>,
    size: Vec2,
    scale: f32,
    fonts: Fonts,
    textures: Textures,
    frame: u64,
    rate: f64,
    input: VecDeque<Vec<Event>>,
    last: Option<(Vec<egui::epaint::ClippedShape>, f32)>,
    repaint: bool,
    closed: bool,
    pointer: Pos2,
}

impl<'a> Scene<'a> {
    /// A scene `size` points big, drawn by `draw`, with egui's own fonts.
    pub fn new(size: [f32; 2], draw: impl Draw + 'a) -> Scene<'a> {
        Scene::with_context(Context::default(), size, Box::new(draw))
    }

    fn with_context(ctx: Context, size: [f32; 2], draw: Box<dyn Draw + 'a>) -> Scene<'a> {
        let fonts = Fonts::default();
        ctx.set_fonts(fonts.definitions().clone());
        Scene { ctx, draw, size: Vec2::from(size), scale: 1.0, fonts, textures: Textures::default(), frame: 0, rate: 60.0, input: VecDeque::new(), last: None, repaint: true, closed: false, pointer: Pos2::new(-1.0, -1.0) }
    }

    /// A whole `eframe::App`, made as eframe would make it (with no storage and no GPU).
    /// `ViewportCommand::Close` ends it ([`Scene::closed`]), and a `ViewportCommand::Screenshot`
    /// it asks for is answered with this scene's picture.
    #[cfg(feature = "eframe")]
    pub fn app(size: [f32; 2], make: impl FnOnce(&eframe::CreationContext<'_>) -> Box<dyn eframe::App + 'a>) -> Scene<'a> {
        let ctx = Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        let app = make(&cc);
        Scene::with_context(ctx, size, Box::new(AppDraw { app, frame: eframe::Frame::_new_kittest() }))
    }

    /// Pixels per point (1 by default): 2 draws a picture twice as big each way, for dense screens.
    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }

    /// The fonts to draw with; the picture remembers their fingerprint.
    pub fn fonts(mut self, fonts: Fonts) -> Self {
        self.ctx.set_fonts(fonts.definitions().clone());
        self.fonts = fonts;
        self
    }

    /// Frames a second of the scene's clock (60 by default).
    pub fn rate(mut self, rate: f64) -> Self {
        self.rate = rate.max(1.0);
        self
    }

    /// Set something up on the context before the first frame (a theme, a style, zoom).
    pub fn setup(self, f: impl FnOnce(&Context)) -> Self {
        f(&self.ctx);
        self
    }

    pub fn ctx(&self) -> &Context {
        &self.ctx
    }

    /// Frames run so far.
    pub fn frames(&self) -> u64 {
        self.frame
    }

    /// The clock, in seconds: frames run over the rate.
    pub fn time(&self) -> f64 {
        self.frame as f64 / self.rate
    }

    /// Whether an app closed its window.
    pub fn closed(&self) -> bool {
        self.closed
    }

    /// Run one frame, with the next input waiting (if any).
    pub fn step(&mut self) -> &mut Self {
        let screen = Rect::from_min_size(Pos2::ZERO, self.size);
        let mut raw = RawInput { screen_rect: Some(screen), time: Some(self.time()), predicted_dt: (1.0 / self.rate) as f32, focused: true, events: self.input.pop_front().unwrap_or_default(), max_texture_side: Some(8192), ..Default::default() };
        if let Some(info) = raw.viewports.get_mut(&ViewportId::ROOT) {
            info.native_pixels_per_point = Some(self.scale);
            info.inner_rect = Some(screen);
            info.outer_rect = Some(screen);
            info.focused = Some(true);
        }
        self.draw.raw_input(&self.ctx, &mut raw);
        let draw = &mut self.draw;
        let mut out = self.ctx.run_ui(raw, |ui| draw.draw(ui));
        // Handled here in full: epaint panics if a texture update is dropped unread.
        let mut delta = std::mem::take(&mut out.textures_delta);
        self.textures.update(&delta);
        delta.clear();
        self.frame += 1;
        let root = out.viewport_output.get(&ViewportId::ROOT);
        self.repaint = root.is_none_or(|v| v.repaint_delay == Duration::ZERO);
        let commands = root.map(|v| v.commands.clone()).unwrap_or_default();
        self.last = Some((out.shapes, out.pixels_per_point));
        for cmd in commands {
            match cmd {
                ViewportCommand::Close => self.closed = true,
                ViewportCommand::Screenshot(callback) => callback.complete(Arc::new(self.picture().image)),
                _ => {}
            }
        }
        self
    }

    /// Run frames until the input is used up and egui stops asking for more (animations finished,
    /// layout settled), at least two, and at most 600. Returns the frames run.
    pub fn settle(&mut self) -> usize {
        let mut n = 0;
        let mut quiet = 0;
        while n < SETTLE_LIMIT && !self.closed {
            self.step();
            n += 1;
            quiet = if self.repaint || !self.input.is_empty() { 0 } else { quiet + 1 };
            if quiet >= 2 {
                break;
            }
        }
        n
    }

    /// Run frames until the clock reaches `seconds` (an animation's moment).
    pub fn run_until(&mut self, seconds: f64) -> &mut Self {
        while self.time() < seconds - 1e-9 && !self.closed {
            self.step();
        }
        self
    }

    /// Run `n` frames.
    pub fn run(&mut self, n: usize) -> &mut Self {
        for _ in 0..n {
            self.step();
        }
        self
    }

    /// Queue input for the next frame, after any already queued.
    pub fn input(&mut self, events: Vec<Event>) -> &mut Self {
        self.input.push_back(events);
        self
    }

    /// Move the pointer there (next frame).
    pub fn hover(&mut self, pos: impl Into<Pos2>) -> &mut Self {
        self.pointer = pos.into();
        self.input(vec![Event::PointerMoved(self.pointer)])
    }

    /// Move there, press and release, a frame each.
    pub fn click(&mut self, pos: impl Into<Pos2>) -> &mut Self {
        self.click_with(pos, PointerButton::Primary)
    }

    pub fn right_click(&mut self, pos: impl Into<Pos2>) -> &mut Self {
        self.click_with(pos, PointerButton::Secondary)
    }

    fn click_with(&mut self, pos: impl Into<Pos2>, button: PointerButton) -> &mut Self {
        let pos = pos.into();
        self.hover(pos);
        self.input(vec![Event::PointerButton { pos, button, pressed: true, modifiers: Modifiers::NONE }]);
        self.input(vec![Event::PointerButton { pos, button, pressed: false, modifiers: Modifiers::NONE }])
    }

    /// Press from `from`, move to `to` over `frames` frames, and release.
    pub fn drag(&mut self, from: impl Into<Pos2>, to: impl Into<Pos2>, frames: usize) -> &mut Self {
        let (a, b) = (from.into(), to.into());
        self.hover(a);
        self.input(vec![Event::PointerButton { pos: a, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE }]);
        let frames = frames.max(1);
        for i in 1..=frames {
            self.input(vec![Event::PointerMoved(a + (b - a) * (i as f32 / frames as f32))]);
        }
        self.pointer = b;
        self.input(vec![Event::PointerButton { pos: b, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE }])
    }

    /// Press and release a key (next frame).
    pub fn key(&mut self, key: Key, modifiers: Modifiers) -> &mut Self {
        self.input(vec![Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }, Event::Key { key, physical_key: None, pressed: false, repeat: false, modifiers }])
    }

    /// Type text into whatever has focus (next frame).
    pub fn type_text(&mut self, text: &str) -> &mut Self {
        self.input(vec![Event::Text(text.to_owned())])
    }

    /// The last frame, drawn. Runs one frame first if none has run.
    pub fn picture(&mut self) -> Picture {
        if self.last.is_none() {
            self.step();
        }
        let (shapes, ppp) = self.last.clone().unwrap_or_default();
        let prims = self.ctx.tessellate(shapes, ppp);
        let px = [(self.size.x * ppp).round() as usize, (self.size.y * ppp).round() as usize];
        let clear = self.draw.clear_color(&self.ctx.global_style().visuals);
        Picture { image: render_scaled(&prims, &self.textures, px, clear, ppp), fonts: Some(self.fonts.fingerprint()), scale: ppp }
    }

    /// The scene drawn at each of `times` (seconds, rising), running the clock forward to each.
    pub fn frames_at(&mut self, times: &[f64]) -> Vec<Picture> {
        times.iter().map(|t| self.run_until(*t).picture()).collect()
    }
}

#[cfg(feature = "eframe")]
struct AppDraw<'a> {
    app: Box<dyn eframe::App + 'a>,
    frame: eframe::Frame,
}

#[cfg(feature = "eframe")]
impl Draw for AppDraw<'_> {
    fn draw(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        self.app.logic(&ctx, &mut self.frame);
        self.app.ui(ui, &mut self.frame);
    }

    fn raw_input(&mut self, ctx: &Context, raw: &mut RawInput) {
        self.app.raw_input_hook(ctx, raw);
    }

    fn clear_color(&self, visuals: &egui::Visuals) -> [f32; 4] {
        self.app.clear_color(visuals)
    }
}
