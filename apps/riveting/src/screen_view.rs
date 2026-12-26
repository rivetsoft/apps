//! The viewer: a Rivet's computer screen, live, over the whole window, opened by Watch Screen
//! in the Rivet's Computer section. It draws each part of the screen its [Source] sends where
//! it goes. After Take Over, the pointer and the keys go to the screen while the Rivet's tools
//! wait, until Hand Back, or until the viewer closes or stops being drawn. The same
//! viewer shows a computer on this desktop and a server Rivet's, as Burrow Bubble's web app does.

use std::time::{Duration, Instant};

use eframe::egui::{self, Align, Color32, Layout, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, TextureHandle, TextureOptions, Vec2};
use rivet_look::theme;
use serde_json::{Value, json};

use crate::desk::Rivet;
use crate::gui::App;
use crate::screen::{Ask, Holder, PING, Phase, Said, Screen, Shown, Source};

/// How long a note stays under the bar.
const NOTE: Duration = Duration::from_secs(6);
/// The most characters typed in one go, as the view's program takes them.
const TYPED_MAX: usize = 4000;
/// How much the wheel turns for one step on the screen, in points.
const WHEEL_STEP: f32 = 50.0;

pub(crate) struct ScreenView {
    screen: Screen,
    /// The Rivet whose screen it is.
    rivet: String,
    name: String,
    shown: Shown,
    /// The screen so far, at its own size.
    picture: Option<TextureHandle>,
    note: Option<(String, Instant)>,
    /// When the pointer's place was last sent, and when the viewer last said it's still here.
    moved: Instant,
    still: Instant,
    /// The wheel's turning not yet sent, in steps.
    wheel: Vec2,
    /// The buttons held down on the screen, which are let go wherever the pointer is.
    down: Vec<egui::PointerButton>,
    /// Take Over was pressed: the screen takes the keyboard once it's this window's.
    wants_keys: bool,
}

impl ScreenView {
    fn new(screen: Screen, r: &Rivet) -> ScreenView {
        ScreenView { screen, rivet: r.id.clone(), name: r.name.clone(), shown: Shown::starting(), picture: None, note: None, moved: Instant::now(), still: Instant::now(), wheel: Vec2::ZERO, down: Vec::new(), wants_keys: false }
    }

    fn mine(&self) -> bool {
        self.shown.phase == Phase::Watching && self.shown.holder == Holder::Here
    }

    /// Takes what the source said since the last frame.
    fn hear(&mut self, ctx: &egui::Context) {
        let said: Vec<Said> = self.screen.said.try_iter().collect();
        for s in said {
            match s {
                Said::Shown(shown) => {
                    if shown.phase == Phase::Starting {
                        self.picture = None;
                    }
                    self.shown = shown;
                    if !self.mine() {
                        self.down.clear();
                    }
                }
                Said::Note(text) => self.note = Some((text, Instant::now())),
                Said::Frame { x, y, image } => {
                    let (w, h) = (self.shown.size.0 as usize, self.shown.size.1 as usize);
                    let whole = image.size == [w, h] && x == 0 && y == 0;
                    match self.picture.as_mut().filter(|p| p.size() == [w, h]) {
                        Some(p) if whole => p.set(image, TextureOptions::LINEAR),
                        Some(p) if x as usize + image.size[0] <= w && y as usize + image.size[1] <= h => p.set_partial([x as usize, y as usize], image, TextureOptions::LINEAR),
                        Some(_) => {}
                        None if whole => self.picture = Some(ctx.load_texture("riveting-screen", image, TextureOptions::LINEAR)),
                        None => {}
                    }
                }
            }
        }
        if self.note.as_ref().is_some_and(|(_, at)| at.elapsed() > NOTE) {
            self.note = None;
        }
    }
}

/// Where on a screen of `size` pixels a pointer at `pos` is, when the screen is drawn in `rect`.
fn place(rect: Rect, size: (u32, u32), pos: Pos2) -> (u32, u32) {
    let at = |p: f32, from: f32, len: f32, px: u32| (((p - from) / len.max(1.0)) * px as f32).floor().clamp(0.0, px.saturating_sub(1) as f32) as u32;
    (at(pos.x, rect.left(), rect.width(), size.0), at(pos.y, rect.top(), rect.height(), size.1))
}

fn button(b: egui::PointerButton) -> Option<&'static str> {
    match b {
        egui::PointerButton::Primary => Some("left"),
        egui::PointerButton::Secondary => Some("right"),
        egui::PointerButton::Middle => Some("middle"),
        _ => None,
    }
}

/// The screen's name for a key that types nothing by itself.
fn named(key: egui::Key) -> Option<&'static str> {
    use egui::Key::*;
    Some(match key {
        Enter => "Return",
        Backspace => "BackSpace",
        Tab => "Tab",
        Escape => "Escape",
        Delete => "Delete",
        Insert => "Insert",
        Home => "Home",
        End => "End",
        PageUp => "Prior",
        PageDown => "Next",
        ArrowLeft => "Left",
        ArrowRight => "Right",
        ArrowUp => "Up",
        ArrowDown => "Down",
        F1 => "F1",
        F2 => "F2",
        F3 => "F3",
        F4 => "F4",
        F5 => "F5",
        F6 => "F6",
        F7 => "F7",
        F8 => "F8",
        F9 => "F9",
        F10 => "F10",
        F11 => "F11",
        F12 => "F12",
        _ => return None,
    })
}

/// What a key or typing in the window is on the screen: text as it was typed, and a key by its
/// name with what's held. A plain letter comes as text, so its key press sends nothing more.
fn typed(event: &egui::Event) -> Vec<Value> {
    let text = |t: &str| {
        let chars: Vec<char> = t.chars().filter(|c| !c.is_control() || matches!(c, '\n' | '\t')).collect();
        chars.chunks(TYPED_MAX).map(|c| json!({ "do": "type", "text": c.iter().collect::<String>() })).collect()
    };
    let key = |keys: String| vec![json!({ "do": "key", "keys": keys })];
    match event {
        egui::Event::Text(t) | egui::Event::Paste(t) => text(t),
        // The window takes these two keys for its own clipboard; on the screen they're the keys.
        egui::Event::Copy => key("ctrl+c".into()),
        egui::Event::Cut => key("ctrl+x".into()),
        egui::Event::Key { key: k, pressed: true, modifiers: m, .. } => {
            let held = format!("{}{}", if m.ctrl { "ctrl+" } else { "" }, if m.alt { "alt+" } else { "" });
            let shift = if m.shift { "shift+" } else { "" };
            match named(*k) {
                Some(name) => key(format!("{held}{shift}{name}")),
                None if held.is_empty() => Vec::new(),
                None if *k == egui::Key::Space => key(format!("{held}{shift}space")),
                None => Some(k.symbol_or_name().to_lowercase()).filter(|s| s.chars().count() == 1).map(|s| key(format!("{held}{shift}{s}"))).unwrap_or_default(),
            }
        }
        _ => Vec::new(),
    }
}

impl App {
    /// Opens the viewer on a Rivet's screen.
    pub(crate) fn watch_screen(&mut self, r: &Rivet, source: Box<dyn Source>) {
        self.screen = Some(ScreenView::new(Screen::open(source, &self.ctx), r));
    }

    /// For screenshots: the viewer on Nova's screen as `scene` says (watching, mine, elsewhere,
    /// starting, asleep or ended), showing `frame`.
    pub(crate) fn sample_screen(&mut self, scene: &str, frame: egui::ColorImage) {
        let Some(r) = self.settings.desk.rivet("nova").cloned() else { return };
        let size = (frame.size[0] as u32, frame.size[1] as u32);
        let watching = |holder: Holder| Shown { phase: Phase::Watching, sentence: String::new(), size, holder };
        let instead = |phase: Phase, sentence: String| Shown { phase, sentence, ..Shown::starting() };
        let shown = match scene {
            "mine" => watching(Holder::Here),
            "elsewhere" => watching(Holder::Elsewhere("Desktop".into())),
            "starting" => Shown::starting(),
            "asleep" => instead(Phase::Asleep, format!("{}'s computer is asleep. Wake it to watch its screen.", r.name)),
            "ended" => instead(Phase::Ended, "The screen stopped. Watch again to start it.".into()),
            _ => watching(Holder::Rivet),
        };
        let mut said = vec![Said::Shown(shown.clone())];
        if shown.phase == Phase::Watching {
            said.push(Said::Frame { x: 0, y: 0, image: frame });
        }
        self.screen = Some(ScreenView::new(Screen::fixed(said), &r));
    }

    /// Draws the viewer over the whole window. False when none is open.
    pub(crate) fn screen_view(&mut self, ui: &mut egui::Ui) -> bool {
        let Some(mut view) = self.screen.take() else { return false };
        let ctx = ui.ctx().clone();
        view.hear(&ctx);
        let v = ctx.global_style().visuals.clone();
        let accent = v.selection.bg_fill;
        let weak = v.weak_text_color();
        let mine = view.mine();
        let back = self.icon(&ctx, "go-previous-symbolic");
        let mut close = self.settings.desk.rivet(&view.rivet).is_none();
        let mut asks: Vec<Ask> = Vec::new();
        egui::Panel::top("riveting-screen-bar").show_separator_line(false).frame(egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin { left: 12, right: 12, top: 10, bottom: 8 })).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                close |= rivet_look::toolbar::icon_button(ui, back.as_ref(), "<", "Close", true, false, true, Vec2::splat(28.0)).clicked();
                ui.label(RichText::new(format!("{}'s screen", view.name)).strong().size(15.0 * rivet_look::fonts::scale()));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if view.shown.phase != Phase::Watching {
                        return;
                    }
                    let (take, back) = match &view.shown.holder {
                        Holder::Here => (false, ui.add(rivet_look::widgets::primary(ui, egui::Button::new(RichText::new("Hand Back").color(ui.visuals().selection.stroke.color)))).clicked()),
                        Holder::Elsewhere(_) => (ui.button("Take Over Here").clicked(), ui.button("Hand Back").clicked()),
                        Holder::Rivet => (ui.add(rivet_look::widgets::primary(ui, egui::Button::new(RichText::new("Take Over").color(ui.visuals().selection.stroke.color)))).clicked(), false),
                    };
                    if take {
                        asks.push(Ask::TakeOver);
                        view.wants_keys = true;
                    }
                    if back {
                        asks.push(Ask::HandBack);
                    }
                });
            });
            let who = match (view.shown.phase, &view.shown.holder) {
                (Phase::Watching, Holder::Here) => format!("You have the screen. {0}'s tools wait until you hand it back, but what you type here goes into {0}'s computer.", view.name),
                (Phase::Watching, Holder::Elsewhere(other)) => format!("You have the screen on {other}."),
                (Phase::Watching, Holder::Rivet) => format!("{} has the screen. You're watching.", view.name),
                _ => String::new(),
            };
            if !who.is_empty() || view.note.is_some() {
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    ui.add_space(36.0);
                    if !who.is_empty() {
                        ui.label(RichText::new(who).small().color(if mine { v.strong_text_color() } else { weak }));
                    }
                    if let Some((note, _)) = &view.note {
                        ui.label(RichText::new(note).small().color(theme::status(ui.ctx()).warning));
                    }
                });
            }
        });
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(v.extreme_bg_color).inner_margin(egui::Margin::same(14))).show(ui, |ui| {
            let space = ui.available_rect_before_wrap();
            if !matches!(view.shown.phase, Phase::Watching | Phase::Starting) {
                // In place of the screen: why it isn't shown, and what to do about it.
                ui.scope_builder(egui::UiBuilder::new().max_rect(Rect::from_center_size(space.center(), Vec2::new(space.width().min(460.0), 150.0))).layout(Layout::top_down(Align::Center)), |ui| {
                    if let Some(icon) = self.icon(&ctx, "computer-symbolic") {
                        ui.add(egui::Image::new(&icon).fit_to_exact_size(Vec2::splat(40.0)).tint(weak));
                        ui.add_space(10.0);
                    }
                    ui.add(egui::Label::new(view.shown.sentence.as_str()).wrap());
                    ui.add_space(12.0);
                    if view.shown.phase == Phase::Asleep && ui.add(rivet_look::widgets::primary(ui, egui::Button::new(RichText::new("Wake Computer").color(ui.visuals().selection.stroke.color)))).clicked() {
                        asks.push(Ask::Wake);
                    }
                    if view.shown.phase == Phase::Ended && ui.button("Watch Again").clicked() {
                        asks.push(Ask::Open);
                    }
                });
                return;
            }
            let (w, h) = (view.shown.size.0.max(1) as f32, view.shown.size.1.max(1) as f32);
            let scale = (space.width() / w).min(space.height() / h);
            let rect = Rect::from_center_size(space.center(), Vec2::new(w, h) * scale);
            let resp = ui.interact(rect, ui.scope_id().with("riveting-screen"), Sense::click_and_drag());
            ui.painter().rect_filled(rect, egui::CornerRadius::ZERO, Color32::BLACK); // check-app: allow the remote screen's black letterbox is content
            if let Some(p) = &view.picture {
                ui.painter().image(p.id(), rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
            }
            let outline = if mine { Stroke::new(2.0, accent) } else { Stroke::new(1.0, v.widgets.noninteractive.bg_stroke.color) };
            ui.painter().rect_stroke(rect.expand(outline.width), egui::CornerRadius::ZERO, outline, StrokeKind::Inside);
            if view.shown.phase == Phase::Starting || view.picture.is_none() {
                ui.scope_builder(egui::UiBuilder::new().max_rect(Rect::from_center_size(rect.center(), Vec2::new(260.0, 70.0))).layout(Layout::top_down(Align::Center)), |ui| {
                    if !self.checking {
                        rivet_look::widgets::spinner(ui);
                        ui.add_space(8.0);
                    }
                    ui.label(RichText::new("Starting the screen…").color(Color32::from_gray(200))); // check-app: allow text over the black letterbox
                });
            }
            if !mine {
                return;
            }
            // The keyboard is the screen's while this window has it: Tab, the arrows and Escape
            // go to it instead of moving around the window.
            if std::mem::take(&mut view.wants_keys) || resp.clicked() || resp.drag_started() {
                resp.request_focus();
            }
            let keys = resp.has_focus();
            if keys {
                ui.memory_mut(|m| m.set_focus_lock_filter(resp.id, egui::EventFilter { tab: true, horizontal_arrows: true, vertical_arrows: true, escape: true }));
                rivet_look::a11y::takes_tab(ui.ctx(), resp.id);
            }
            let size = view.shown.size;
            let at = |pos: Pos2| {
                let (x, y) = place(rect, size, pos);
                json!({ "x": x, "y": y })
            };
            let with = |mut e: Value, pos: Pos2| {
                e["x"] = at(pos)["x"].clone();
                e["y"] = at(pos)["y"].clone();
                e
            };
            let (events, alt, pointer) = ui.input(|i| (i.events.clone(), i.modifiers.alt, i.pointer.latest_pos()));
            let over = pointer.is_some_and(|p| rect.contains(p)) && resp.contains_pointer();
            for event in &events {
                match event {
                    egui::Event::PointerButton { pos, button: b, pressed, .. } => {
                        let Some(name) = button(*b) else { continue };
                        if *pressed && rect.contains(*pos) && resp.contains_pointer() {
                            view.down.push(*b);
                            asks.push(Ask::Input(with(json!({ "do": "down", "button": name }), *pos)));
                        } else if !*pressed && view.down.contains(b) {
                            view.down.retain(|d| d != b);
                            asks.push(Ask::Input(with(json!({ "do": "up", "button": name }), *pos)));
                        }
                    }
                    egui::Event::PointerMoved(pos) if over || !view.down.is_empty() => {
                        // A few moves a second: enough to hover and drag without costing the
                        // computer much.
                        let gap = Duration::from_millis(if view.down.is_empty() { 100 } else { 50 });
                        if view.moved.elapsed() >= gap {
                            view.moved = Instant::now();
                            asks.push(Ask::Input(with(json!({ "do": "move" }), *pos)));
                        }
                    }
                    egui::Event::MouseWheel { unit, delta, .. } if over => {
                        view.wheel += match unit {
                            egui::MouseWheelUnit::Point => *delta / WHEEL_STEP,
                            egui::MouseWheelUnit::Line => *delta / 3.0,
                            egui::MouseWheelUnit::Page => *delta * 5.0,
                        };
                        let (right, down) = (-view.wheel.x.trunc(), -view.wheel.y.trunc());
                        if let Some(pos) = pointer.filter(|_| right != 0.0 || down != 0.0) {
                            view.wheel += Vec2::new(right, down);
                            asks.push(Ask::Input(with(json!({ "do": "scroll", "down": (down as i64).clamp(-20, 20), "right": (right as i64).clamp(-20, 20) }), pos)));
                        }
                    }
                    // Alt with a letter comes as a key and as text; the key is the one meant.
                    egui::Event::Text(_) if alt => {}
                    e if keys => asks.extend(typed(e).into_iter().map(Ask::Input)),
                    _ => {}
                }
            }
        });
        // Escape closes the viewer, unless the screen has the keyboard.
        if !mine && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            close = true;
        }
        let sent = !asks.is_empty();
        for ask in asks {
            view.screen.ask(ask);
        }
        if mine {
            // Each frame drawn while this window has the screen is a sign that it's still here,
            // told every few seconds. A window that stops being drawn loses the screen.
            if sent || view.still.elapsed() >= PING {
                view.still = Instant::now();
                view.screen.ask(Ask::Still);
            }
            ctx.request_repaint_after(PING);
        }
        if view.note.is_some() {
            ctx.request_repaint_after(Duration::from_secs(1));
        }
        if !close {
            self.screen = Some(view);
        }
        true
    }
}

/// A screen to show in screenshots when no picture of a real one is given: a plain desktop with
/// a panel along the top and one window.
pub(crate) fn sample_frame() -> egui::ColorImage {
    let (w, h) = (1280usize, 800usize);
    let mut img = egui::ColorImage::filled([w, h], Color32::from_rgb(0x24, 0x2b, 0x3a)); // check-app: allow a drawn sample screen for screenshots
    let mut fill = |x0: usize, y0: usize, x1: usize, y1: usize, c: Color32| {
        for y in y0..y1.min(h) {
            for x in x0..x1.min(w) {
                img.pixels[y * w + x] = c;
            }
        }
    };
    fill(0, 0, w, 34, Color32::from_rgb(0x16, 0x1a, 0x24)); // check-app: allow a drawn sample screen for screenshots
    fill(14, 12, 110, 22, Color32::from_rgb(0x5b, 0x66, 0x7e)); // check-app: allow a drawn sample screen for screenshots
    fill(1150, 12, 1266, 22, Color32::from_rgb(0x5b, 0x66, 0x7e)); // check-app: allow a drawn sample screen for screenshots
    fill(200, 110, 1080, 690, Color32::from_rgb(0x12, 0x15, 0x1d)); // check-app: allow a drawn sample screen for screenshots
    fill(200, 110, 1080, 146, Color32::from_rgb(0x1c, 0x21, 0x2d)); // check-app: allow a drawn sample screen for screenshots
    fill(216, 123, 330, 133, Color32::from_rgb(0x8a, 0x94, 0xa8)); // check-app: allow a drawn sample screen for screenshots
    for (i, len) in [420usize, 300, 520, 180, 360].into_iter().enumerate() {
        fill(224, 172 + i * 28, 224 + len, 182 + i * 28, if i == 3 { Color32::from_rgb(0x6f, 0xc2, 0x8b) } else { Color32::from_rgb(0x9a, 0xa4, 0xb8) }); // check-app: allow a drawn sample screen for screenshots
    }
    img
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(key: egui::Key, modifiers: egui::Modifiers) -> egui::Event {
        egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }
    }

    #[test]
    fn a_pointer_over_the_picture_is_a_place_on_the_screen() {
        let rect = Rect::from_min_size(Pos2::new(100.0, 50.0), Vec2::new(640.0, 400.0));
        assert_eq!(place(rect, (1280, 800), Pos2::new(100.0, 50.0)), (0, 0));
        assert_eq!(place(rect, (1280, 800), Pos2::new(420.0, 250.0)), (640, 400));
        assert_eq!(place(rect, (1280, 800), Pos2::new(900.0, 900.0)), (1279, 799), "a drag that leaves the picture stays on the screen");
        assert_eq!(place(rect, (1280, 800), Pos2::new(0.0, 0.0)), (0, 0));
    }

    #[test]
    fn typing_is_text_and_other_keys_go_by_name_with_what_is_held() {
        use egui::{Key, Modifiers};
        assert_eq!(typed(&egui::Event::Text("ls -l".into())), [json!({ "do": "type", "text": "ls -l" })]);
        assert_eq!(typed(&key(Key::L, Modifiers::NONE)), Vec::<Value>::new(), "a letter already came as text");
        assert_eq!(typed(&key(Key::L, Modifiers::SHIFT)), Vec::<Value>::new());
        assert_eq!(typed(&key(Key::Enter, Modifiers::NONE)), [json!({ "do": "key", "keys": "Return" })]);
        assert_eq!(typed(&key(Key::Tab, Modifiers::SHIFT)), [json!({ "do": "key", "keys": "shift+Tab" })]);
        assert_eq!(typed(&key(Key::S, Modifiers::CTRL)), [json!({ "do": "key", "keys": "ctrl+s" })]);
        assert_eq!(typed(&key(Key::ArrowLeft, Modifiers::CTRL | Modifiers::ALT)), [json!({ "do": "key", "keys": "ctrl+alt+Left" })]);
        assert_eq!(typed(&key(Key::Space, Modifiers::CTRL)), [json!({ "do": "key", "keys": "ctrl+space" })]);
        assert_eq!(typed(&egui::Event::Copy), [json!({ "do": "key", "keys": "ctrl+c" })]);
        assert_eq!(typed(&egui::Event::Paste("one\ntwo".into())), [json!({ "do": "type", "text": "one\ntwo" })], "what's pasted here is typed there");
        let released = egui::Event::Key { key: Key::Enter, physical_key: None, pressed: false, repeat: false, modifiers: Modifiers::NONE };
        assert_eq!(typed(&released), Vec::<Value>::new());
        let long = "a".repeat(TYPED_MAX + 5);
        assert_eq!(typed(&egui::Event::Text(long)).len(), 2, "long text goes in pieces the screen takes");
    }
}
