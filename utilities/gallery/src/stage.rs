//! Drawing one scene in memory: the look set up as an app sets it, a little scripted input (a
//! click that opens a menu, the pointer resting on a row), and the parts' places kept so the
//! anatomy pictures can outline them.

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

use eframe::egui::{self, Pos2, Rect};
use rivet_look::icons::IconTheme;
use rivet_look::live::{Appearance, LiveLook};
use rivet_look::style::Style;

/// Which pictures this run draws: light or dark, Modern or Retro; or with `style`, the
/// components alone in one of the four styles.
#[derive(Clone, Copy)]
pub struct Run {
    pub light: bool,
    pub retro: bool,
    pub style: Option<Style>,
}

impl Run {
    /// After an anatomy picture's name: none for dark Modern, the main picture.
    pub fn suffix(&self) -> String {
        format!("{}{}", if self.retro { "-retro" } else { "" }, if self.light { "-light" } else { "" })
    }

    /// After a component's name: its style and theme, always.
    pub fn component_suffix(&self) -> String {
        let style = match self.drawn_in() {
            Style::Modern => String::new(),
            s => format!("-{}", s.name()),
        };
        format!("{style}-{}", if self.light { "light" } else { "dark" })
    }

    /// The style the scenes are drawn in.
    pub fn drawn_in(&self) -> Style {
        self.style.unwrap_or(if self.retro { Style::Retro } else { Style::Modern })
    }
}

/// What a scene draws with, beside its `egui::Ui`.
pub struct Stage {
    pub ctx: egui::Context,
    pub icons: IconTheme,
    pub look: Appearance,
    pub palette: Option<rivet_look::palette::Palette>,
    /// Numbered parts and their places, for the anatomy pictures.
    pub marks: Vec<(u8, Rect)>,
    /// Named places the scripted input points at.
    pub spots: HashMap<&'static str, Rect>,
    pub frame: u32,
}

impl Stage {
    pub fn mark(&mut self, n: u8, r: Rect) {
        self.marks.push((n, r));
    }

    pub fn spot(&mut self, name: &'static str, r: Rect) {
        self.spots.insert(name, r);
    }

    /// One of Rivet's own symbolic icons, 16 points across.
    pub fn symbol(&mut self, names: &[&str]) -> Option<egui::TextureHandle> {
        self.icons.symbol(&self.ctx, names, 16.0)
    }
}

/// A scene's drawing, called every frame.
pub type Draw = Box<dyn FnMut(&mut Stage, &mut egui::Ui)>;

/// Scripted input: at a frame, a click (left or right) on a spot, or the pointer moved onto it.
#[derive(Clone, Copy)]
pub enum Input {
    Click(u32, &'static str),
    RightClick(u32, &'static str),
    Hover(u32, &'static str),
}

struct SceneApp {
    look: LiveLook,
    stage: Stage,
    draw: Draw,
    input: Vec<Input>,
    style: Style,
    shot: rivet_kit::Shot,
    kept: Arc<Mutex<Vec<(u8, Rect)>>>,
    release: Option<(Pos2, egui::PointerButton)>,
}

impl eframe::App for SceneApp {
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        let f = self.stage.frame;
        if let Some((pos, button)) = self.release.take() {
            raw.events.push(egui::Event::PointerButton { pos, button, pressed: false, modifiers: Default::default() });
        }
        for i in &self.input {
            let (at, spot, button) = match *i {
                Input::Click(at, s) => (at, s, Some(egui::PointerButton::Primary)),
                Input::RightClick(at, s) => (at, s, Some(egui::PointerButton::Secondary)),
                Input::Hover(at, s) => (at, s, None),
            };
            if at != f {
                continue;
            }
            let Some(pos) = self.stage.spots.get(spot).map(|r| r.center()) else { continue };
            raw.events.push(egui::Event::PointerMoved(pos));
            if let Some(button) = button {
                raw.events.push(egui::Event::PointerButton { pos, button, pressed: true, modifiers: Default::default() });
                self.release = Some((pos, button));
            }
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.look.set_fonts(&ctx, "", "", "");
        self.look.set_style(Some(self.style));
        self.look.frame(&ctx, &self.stage.look.choice(), false);
        self.stage.palette = self.look.palette().cloned();
        self.stage.marks.clear();
        (self.draw)(&mut self.stage, ui);
        *self.kept.lock().unwrap_or_else(|e| e.into_inner()) = self.stage.marks.clone();
        self.stage.frame += 1;
        self.shot.step(&ctx);
    }
}

/// Draw a scene `size` points big into `out`, and give its numbered parts' places.
pub fn shoot(run: &Run, size: [f32; 2], out: &Path, draw: Draw, input: Vec<Input>) -> Vec<(u8, Rect)> {
    let kept = Arc::new(Mutex::new(Vec::new()));
    let mut look = Appearance::default();
    look.for_shot(if run.light { "light" } else { "dark" });
    let mut shot = rivet_kit::Shot::new(out.to_path_buf());
    // Menus open at frame 10 and tips show half a second after the pointer rests.
    shot.after = 80;
    let style = run.drawn_in();
    let k = kept.clone();
    rivet_kit::headless::run(size, move |cc| {
        let stage = Stage { ctx: cc.egui_ctx.clone(), icons: IconTheme::new("hicolor"), look, palette: None, marks: Vec::new(), spots: HashMap::new(), frame: 0 };
        Box::new(SceneApp { look: LiveLook::new(), stage, draw, input, style, shot, kept: k, release: None })
    });
    kept.lock().unwrap_or_else(|e| e.into_inner()).clone()
}
