//! Rivet Calc's window, small enough to float: the modes and the history button in the toolbar,
//! then the calculation and its answer above the keypad. The history is hidden until asked for;
//! the window widens to hold it, or where it can't (a tiled window) it slides over the keys.
//!
//! Screenshot runs (`--screenshot FILE.png`) draw sample history and never save. Their scene is set
//! with RIVET_CALC_THEME (light or dark), RIVET_CALC_MODE (standard, scientific, programmer),
//! RIVET_CALC_LINE (what's typed), RIVET_CALC_HISTORY=1 (history shown), RIVET_CALC_PREFS (a Preferences page: general, appearance,
//! keyboard, about), RIVET_CALC_CONFIRM=1 (the Clear History question), and RIVET_CALC_CLICK=X,Y.

use eframe::egui::{self, Color32, Pos2, Rect, Sense, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::fonts::ui_font;
use rivet_look::icons::IconTheme;
use rivet_look::keys::{Action, Scope};
use rivet_look::live::LiveLook;
use rivet_look::sidebar;
use rivet_look::toolbar::{self, SMALL_BUTTON, SPACING};
use rivet_menu::{AppMenu, Menus};

use crate::calc::Error;
use crate::calc::decimal::{Angle, Value};
use crate::calc::programmer::{self, Base, Word};
use crate::history::{Entry, History};
use crate::keypad::{self, Press};
use crate::keys;
use crate::prefs::{Page, Prefs};
use crate::settings::{self, HISTORY_WIDTH, Mode, Settings};
use crate::sum::{self, Answer, Memory};

/// What an action does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cmd {
    Quit,
    CopyAnswer,
    Clear,
    ClearMemory,
    ClearHistory,
    Preferences,
    Mode(Mode),
    Radians,
    History,
    QuickActions,
    KeyboardShortcuts,
    About,
}

/// Each action and the command it runs.
const BINDINGS: &[(Action, Cmd)] = &[
    (keys::QUIT, Cmd::Quit),
    (keys::COPY_RESULT, Cmd::CopyAnswer),
    (keys::CLEAR, Cmd::Clear),
    (keys::CLEAR_MEMORY, Cmd::ClearMemory),
    (keys::CLEAR_HISTORY, Cmd::ClearHistory),
    (keys::PREFERENCES, Cmd::Preferences),
    (keys::STANDARD_MODE, Cmd::Mode(Mode::Standard)),
    (keys::SCIENTIFIC_MODE, Cmd::Mode(Mode::Scientific)),
    (keys::PROGRAMMER_MODE, Cmd::Mode(Mode::Programmer)),
    (keys::RADIANS, Cmd::Radians),
    (keys::SIDEBAR, Cmd::History),
    (keys::QUICK_ACTIONS, Cmd::QuickActions),
    (keys::KEYBOARD_SHORTCUTS, Cmd::KeyboardShortcuts),
    (keys::ABOUT, Cmd::About),
];

fn cmd_of(id: &str) -> Option<Cmd> {
    BINDINGS.iter().find(|(a, _)| a.id == id).map(|(_, c)| *c)
}

/// What to do with a calculation in the history.
#[derive(Clone, Copy)]
enum Reuse {
    Calculation,
    Answer,
    CopyAnswer,
    CopyCalculation,
    Remove,
}

/// Made-up history for screenshots: everyday sums, worked out as they'd really be.
fn sample_history(s: &Settings) -> Vec<Entry> {
    let sums = [
        (Mode::Programmer, Base::Dec, "1 << 12"),
        (Mode::Programmer, Base::Hex, "FF3C AND 0FF0"),
        (Mode::Scientific, Base::Dec, "π×6²"),
        (Mode::Scientific, Base::Dec, "sin(30)+√16"),
        (Mode::Standard, Base::Dec, "86.40÷4"),
        (Mode::Standard, Base::Dec, "249+8%"),
        (Mode::Standard, Base::Dec, "1,250×3"),
    ];
    sums.iter()
        .filter_map(|(mode, base, line)| {
            let s = Settings { mode: *mode, base: *base, word: Word::W32, ..s.clone() };
            let m = Memory::default();
            sum::evaluate(line, &s, &m).ok().map(|a| sum::entry(line, &a, &s, &m))
        })
        .collect()
}

pub struct App {
    pub look: LiveLook,
    pub icons: IconTheme,
    pub s: Settings,
    pub prefs: Prefs,
    shot: Option<rivet_kit::Shot>,
    appmenu: AppMenu,
    quick: Option<rivet_look::quick::QuickPanel>,
    pub history: History,
    memory: Memory,
    line: String,
    /// The answer Enter just left on the line: typing starts again, or carries on from it.
    fresh: Option<Answer>,
    /// Why the last Enter gave no answer, until the line changes.
    refused: Option<Error>,
    /// The selection on the line, in characters.
    selection: (usize, usize),
    /// Where to put the cursor on the next frame.
    move_cursor: Option<usize>,
    confirm_clear: bool,
    /// The mode, history and Preferences the window was last sized for.
    sized_for: Option<(Mode, bool, bool)>,
    /// The size the window was last found too small at, and asked to grow from.
    small_at: Option<Vec2>,
}

fn line_id() -> egui::Id {
    egui::Id::unique("calc-line")
}

/// What a screenshot run is asked to show.
fn scene(live: bool, key: &str) -> Option<String> {
    if live { None } else { std::env::var(format!("RIVET_CALC_{key}")).ok() }
}

/// The window's size, smallest and biggest when it opens.
pub fn first_window(live: bool) -> [[f32; 2]; 3] {
    let s = if live { Settings::load() } else { Settings::default() };
    let mode = scene(live, "MODE").and_then(|m| Mode::parse(&m)).unwrap_or(s.mode);
    settings::window(mode, s.show_history || scene(live, "HISTORY").is_some(), scene(live, "PREFS").is_some())
}

impl App {
    fn with(s: Settings, history: History, shot: Option<rivet_kit::Shot>, appmenu: AppMenu) -> App {
        App {
            look: LiveLook::new(),
            icons: IconTheme::new("hicolor"),
            prefs: Prefs::new(),
            appmenu,
            quick: None,
            shot,
            history,
            memory: Memory::default(),
            line: String::new(),
            fresh: None,
            refused: None,
            selection: (0, 0),
            move_cursor: None,
            confirm_clear: false,
            sized_for: None,
            small_at: None,
            s,
        }
    }

    pub fn new(shot: Option<rivet_kit::Shot>) -> App {
        let live = shot.is_none();
        let mut s = if live { Settings::load() } else { Settings::default() };
        let env = |k: &str| scene(live, k);
        if env("HISTORY").is_some() {
            s.show_history = true;
        }
        if let Some(t) = env("THEME") {
            s.look.for_shot(&t);
        }
        if let Some(m) = env("MODE").and_then(|m| Mode::parse(&m)) {
            s.mode = m;
        }
        if !live && s.mode == Mode::Programmer {
            (s.base, s.word) = (Base::Hex, Word::W32);
        }
        let history = if live { History::load(History::path(), s.history as usize) } else { History::sample(sample_history(&s)) };
        let mut app = App::with(s, history, shot, if live { AppMenu::start() } else { AppMenu::inert() });
        if !live {
            let line = env("LINE").unwrap_or_else(|| {
                match app.s.mode {
                    Mode::Standard => "(18.50+4.25)×3",
                    Mode::Scientific => "√16+sin(30)×6",
                    Mode::Programmer => "C0FFEE OR 1F000000",
                }
                .into()
            });
            app.set_line(line);
            app.confirm_clear = env("CONFIRM").is_some();
        }
        if let Some(p) = env("PREFS") {
            app.open_prefs(Page::from_name(&p));
        }
        app
    }

    fn live(&self) -> bool {
        self.shot.is_none()
    }

    fn set_line(&mut self, line: String) {
        self.move_cursor = Some(line.chars().count());
        self.line = line;
        self.fresh = None;
        self.refused = None;
    }

    /// Puts `text` on the line at the cursor. After an answer, an operator carries on from it
    /// and anything else starts again.
    fn type_text(&mut self, text: &str) {
        if let Some(last) = self.fresh.take() {
            self.set_line(if sum::carries_on(text) { sum::carried(&last, text) } else { String::new() });
            self.selection = (self.line.chars().count(), self.line.chars().count());
        }
        let cursor = sum::replace(&mut self.line, self.selection.0, self.selection.1, text);
        self.selection = (cursor, cursor);
        self.move_cursor = Some(cursor);
        self.refused = None;
    }

    fn clear(&mut self) {
        self.set_line(String::new());
        self.selection = (0, 0);
    }

    /// Deletes before the cursor, as the keyboard's Backspace does, an answer on the line included.
    fn backspace(&mut self) {
        self.fresh = None;
        let (a, b) = self.selection;
        let from = if a == b { sum::back_from(&self.line, a) } else { a };
        let cursor = sum::replace(&mut self.line, from, b, "");
        self.selection = (cursor, cursor);
        self.move_cursor = Some(cursor);
        self.refused = None;
    }

    /// What the line comes to now.
    fn live_answer(&self) -> Result<Answer, Error> {
        match &self.fresh {
            Some(a) => Ok(sum::answer(a.value.clone(), &self.s)),
            None => sum::evaluate(&self.line, &self.s, &self.memory),
        }
    }

    /// Enter: the answer is kept in the history and as `ans`, and left on the line.
    fn equals(&mut self) {
        if self.fresh.is_some() || self.line.trim().is_empty() {
            return;
        }
        match sum::evaluate(&self.line, &self.s, &self.memory) {
            Ok(a) => {
                let entry = sum::entry(&self.line, &a, &self.s, &self.memory);
                if self.live() {
                    self.history.add(entry, self.s.history as usize);
                }
                self.memory.ans = a.value.clone();
                self.set_line(a.plain.clone());
                self.fresh = Some(a);
            }
            Err(e) => self.refused = Some(e),
        }
    }

    fn press(&mut self, press: Press) {
        match press {
            Press::Type(text) => self.type_text(text),
            Press::Clear => self.clear(),
            Press::Back => self.backspace(),
            Press::Equals => self.equals(),
            Press::Reciprocal => {
                if !self.line.trim().is_empty() {
                    let line = format!("1÷({})", self.line);
                    self.set_line(line);
                }
            }
            Press::MemoryClear => self.memory.mem = Value::zero(),
            Press::MemoryRecall => self.type_text("mem"),
            Press::MemoryAdd | Press::MemorySubtract => {
                if let Ok(a) = self.live_answer() {
                    let sign = if press == Press::MemoryAdd { "+" } else { "-" };
                    let s = Settings { places: None, ..self.s.clone() };
                    let m = Memory { ans: a.value, mem: self.memory.mem.clone() };
                    match sum::evaluate(&format!("mem{sign}ans"), &s, &m) {
                        Ok(total) => self.memory.mem = total.value,
                        Err(e) => self.refused = Some(e),
                    }
                }
            }
        }
    }

    /// Changes mode or input base, writing the numbers on the line in the new base.
    fn set_mode(&mut self, mode: Mode, base: Base) {
        let base_of = |mode: Mode, base: Base| if mode == Mode::Programmer { base } else { Base::Dec };
        let (from, to) = (base_of(self.s.mode, self.s.base), base_of(mode, base));
        if from != to
            && let Some(line) = programmer::rebase(&self.line, from, to, self.s.word)
        {
            self.set_line(line);
        }
        self.fresh = None;
        self.refused = None;
        (self.s.mode, self.s.base) = (mode, base);
        self.s.save();
    }

    /// A mode chosen somewhere other than `set_mode`, such as Preferences, gets the same handling.
    pub fn mode_changed(&mut self, from: Mode) {
        let to = std::mem::replace(&mut self.s.mode, from);
        self.set_mode(to, self.s.base);
    }

    fn copy(&self, ctx: &egui::Context, text: &str) {
        ctx.copy_text(text.to_string());
    }

    fn copy_answer(&self, ctx: &egui::Context) {
        if let Ok(a) = self.live_answer() {
            self.copy(ctx, &a.plain);
        }
    }

    fn reuse(&mut self, ctx: &egui::Context, entry: Entry, how: Reuse) {
        let plain = |answer: &str| answer.replace([',', ' '], "");
        match how {
            Reuse::Calculation => {
                (self.s.mode, self.s.base, self.s.word, self.s.angle) = (entry.mode, entry.base, entry.word, entry.angle);
                self.s.save();
                self.set_line(entry.sum);
            }
            Reuse::Answer => {
                // An answer from another base is rewritten in this one.
                let from = if entry.mode == Mode::Programmer { entry.base } else { Base::Dec };
                let to = if self.s.mode == Mode::Programmer { self.s.base } else { Base::Dec };
                let text = plain(&entry.answer);
                let text = if from == to { text } else { programmer::rebase(&text, from, to, entry.word).unwrap_or(text) };
                self.type_text(&text);
            }
            Reuse::CopyAnswer => self.copy(ctx, &plain(&entry.answer)),
            Reuse::CopyCalculation => self.copy(ctx, &entry.sum),
            Reuse::Remove => self.history.remove(&entry),
        }
    }

    pub fn keep_history(&mut self) {
        if self.live() {
            self.history.keep(self.s.history as usize);
        }
    }

    /// Asks for a window that fits what's shown. A tiled window stays as the compositor put it.
    fn fit_window(&mut self, ctx: &egui::Context) {
        let now = (self.s.mode, self.s.show_history, self.prefs.open);
        let [size, min, max] = settings::window(now.0, now.1, now.2);
        if self.sized_for != Some(now) {
            ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(min.into()));
            ctx.send_viewport_cmd(egui::ViewportCommand::MaxInnerSize(max.into()));
            // The window opened at its size already.
            if self.sized_for.replace(now).is_some() {
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size.into()));
            }
            return;
        }
        // A window let go from a column floats at the size it had before, which can be too
        // small for this mode, so it asks again: once for each size it finds itself at.
        let have = ctx.content_rect().size();
        if (have.x + 1.0 < min[0] || have.y + 1.0 < min[1]) && self.small_at != Some(have) {
            self.small_at = Some(have);
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size.into()));
        }
    }

    /// Whether the window is too narrow to hold the history beside the keys.
    fn history_over_keys(&self, ctx: &egui::Context) -> bool {
        self.s.show_history && ctx.content_rect().width() < self.s.mode.sizes()[1][0] + HISTORY_WIDTH
    }

    fn toggle_history(&mut self) {
        self.s.show_history = !self.s.show_history;
        self.s.save();
    }

    fn set_angle(&mut self, angle: Angle) {
        self.s.angle = angle;
        self.fresh = None;
        self.s.save();
    }

    fn run(&mut self, ctx: &egui::Context, cmd: Cmd) {
        match cmd {
            Cmd::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Cmd::CopyAnswer => self.copy_answer(ctx),
            Cmd::Clear => self.clear(),
            Cmd::ClearMemory => self.press(Press::MemoryClear),
            Cmd::ClearHistory => self.confirm_clear = !self.history.entries.is_empty(),
            Cmd::Preferences => self.open_prefs(Page::General),
            Cmd::Mode(m) => self.set_mode(m, self.s.base),
            Cmd::Radians => self.set_angle(if self.s.angle == Angle::Radians { Angle::Degrees } else { Angle::Radians }),
            Cmd::History => self.toggle_history(),
            Cmd::QuickActions => self.quick = Some(rivet_look::quick::QuickPanel::new()),
            Cmd::KeyboardShortcuts => self.open_prefs(Page::Keyboard),
            Cmd::About => self.open_prefs(Page::About),
        }
    }

    /// The app's menus, written once: drawn under the toolbar's menu button, or shown on Rivet
    /// Shell's panel. Each row's words and keys come from its action in keys.rs.
    fn menus(&mut self, m: &mut Menus, ctx: &egui::Context) {
        let mut ran = None;
        let k = self.s.keys.clone();
        m.menu("File", |m| {
            if m.action(&k, &keys::QUIT, true) {
                ran = Some(Cmd::Quit);
            }
        });
        m.menu("Edit", |m| {
            if m.action(&k, &keys::COPY_RESULT, self.live_answer().is_ok()) {
                ran = Some(Cmd::CopyAnswer);
            }
            if m.item("Paste", "Ctrl+V", true) {
                ctx.memory_mut(|mem| mem.request_focus(line_id()));
                ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaste);
            }
            if m.action(&k, &keys::CLEAR, !self.line.is_empty()) {
                ran = Some(Cmd::Clear);
            }
            m.separator();
            if m.action(&k, &keys::CLEAR_MEMORY, self.memory.mem != Value::zero()) {
                ran = Some(Cmd::ClearMemory);
            }
            if m.action(&k, &keys::CLEAR_HISTORY, !self.history.entries.is_empty()) {
                ran = Some(Cmd::ClearHistory);
            }
            m.separator();
            if m.action(&k, &keys::PREFERENCES, true) {
                ran = Some(Cmd::Preferences);
            }
        });
        m.menu("View", |m| {
            for (a, mode) in [(&keys::STANDARD_MODE, Mode::Standard), (&keys::SCIENTIFIC_MODE, Mode::Scientific), (&keys::PROGRAMMER_MODE, Mode::Programmer)] {
                if m.radio(a.label, &k.shown(a), self.s.mode == mode) {
                    ran = Some(Cmd::Mode(mode));
                }
            }
            m.separator();
            if m.action_check(&k, &keys::RADIANS, self.s.angle == Angle::Radians) {
                ran = Some(Cmd::Radians);
            }
            m.separator();
            if m.action_check(&k, &keys::SIDEBAR, self.s.show_history) {
                ran = Some(Cmd::History);
            }
        });
        m.menu("Help", |m| {
            for (a, c) in [(&keys::QUICK_ACTIONS, Cmd::QuickActions), (&keys::KEYBOARD_SHORTCUTS, Cmd::KeyboardShortcuts)] {
                if m.action(&k, a, true) {
                    ran = Some(c);
                }
            }
            m.separator();
            if m.action(&k, &keys::ABOUT, true) {
                ran = Some(Cmd::About);
            }
        });
        if let Some(c) = ran {
            self.run(ctx, c);
        }
    }

    /// The keys, through the one keymap: Window keys work anywhere, Browse keys only while no
    /// text field has the keyboard.
    fn keys(&mut self, ctx: &egui::Context) {
        if self.quick.is_some() || self.confirm_clear {
            return;
        }
        let typing = ctx.memory(|m| m.focused().is_some());
        let hits = self.s.keys.take(ctx, |s| match s {
            Scope::Window => true,
            Scope::Browse => !typing,
            Scope::Text => false,
        });
        for cmd in hits.into_iter().filter_map(cmd_of) {
            self.run(ctx, cmd);
        }
    }

    /// Quick Actions, while it's open: every action, run by its name.
    fn quick_actions(&mut self, ctx: &egui::Context) {
        let Some(mut panel) = self.quick.take() else { return };
        let (history, radians, mode) = (self.s.show_history, self.s.angle == Angle::Radians, self.s.mode);
        let state = |a: &Action| match cmd_of(a.id) {
            Some(Cmd::History) => Some(history),
            Some(Cmd::Radians) => Some(radians),
            Some(Cmd::Mode(m)) => Some(m == mode),
            _ => None,
        };
        match rivet_look::keys::quick_actions(ctx, &mut panel, &self.s.keys, &[keys::QUICK_ACTIONS.id], state) {
            Some(rivet_look::keys::Quick::Run(id)) => {
                if let Some(cmd) = cmd_of(id) {
                    self.run(ctx, cmd);
                }
            }
            Some(rivet_look::keys::Quick::Close) => {}
            None => self.quick = Some(panel),
        }
    }

    /// Enter, Esc, typing over an answer and Ctrl+C, taken before the line sees them.
    fn line_keys(&mut self, ctx: &egui::Context) {
        if self.prefs.open || self.quick.is_some() || self.confirm_clear || egui::Popup::is_any_open(ctx) {
            return;
        }
        let focused = ctx.memory(|m| m.focused());
        let on_line = focused.is_none() || focused == Some(line_id());
        if on_line && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)) {
            self.equals();
        }
        // Typing = asks for the answer, as it does on a desk calculator.
        let asked = on_line
            && !self.line.trim().is_empty()
            && ctx.input_mut(|i| {
                let before = i.events.len();
                i.events.retain(|e| !matches!(e, egui::Event::Text(t) if t == "="));
                i.events.len() != before
            });
        if asked {
            self.equals();
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            // Esc puts away a history lying over the keys before it clears the line.
            if self.history_over_keys(ctx) {
                self.toggle_history();
            } else {
                self.clear();
            }
        }
        if self.selection.0 == self.selection.1 || self.fresh.is_some() {
            let copied = ctx.input_mut(|i| {
                let before = i.events.len();
                i.events.retain(|e| !matches!(e, egui::Event::Copy));
                i.events.len() != before
            });
            if copied {
                self.copy_answer(ctx);
            }
        }
        if self.fresh.is_some() {
            let typed = ctx.input(|i| {
                i.events.iter().find_map(|e| match e {
                    egui::Event::Text(t) | egui::Event::Paste(t) => Some(t.clone()),
                    _ => None,
                })
            });
            if let Some(text) = typed
                && let Some(last) = self.fresh.take()
            {
                let start = if sum::carries_on(&text) { sum::carried(&last, &text) } else { String::new() };
                self.set_line(start);
            }
        }
    }

    fn toolbar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let history = self.icons.symbol(ctx, &["document-open-recent-symbolic", "view-history-symbolic", "appointment-soon-symbolic"], 16.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = SPACING;
            let mut mode = self.s.mode;
            rivet_look::widgets::segmented_tight(ui, &mut mode, &Mode::ALL.map(|m| (m, m.label())));
            if mode != self.s.mode {
                self.set_mode(mode, self.s.base);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // With the menus on Rivet Shell's panel, the window leaves its menu button out.
                if !self.appmenu.shown() {
                    toolbar::menu_button(ui, "Menu", |ui| {
                        ui.set_min_width(220.0);
                        self.menus(&mut Menus::draw(ui), ctx);
                    });
                }
                let on = self.s.show_history;
                let words = if on { "Hide history" } else { "Show history" };
                let k = self.s.keys.shown(&keys::SIDEBAR);
                let tip = if k.is_empty() { words.to_string() } else { format!("{words} ({k})") };
                if toolbar::icon_button(ui, history.as_ref(), "↺", &tip, true, on, true, SMALL_BUTTON).clicked() {
                    self.toggle_history();
                }
            });
        });
    }

    fn history_list(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        sidebar::heading(ui, "History");
        if self.history.entries.is_empty() {
            let words = if self.s.history == 0 { "History is off." } else { "Press Enter to keep a calculation here." };
            ui.label(egui::RichText::new(words).small().color(ui.visuals().weak_text_color()));
            return;
        }
        let mut chosen = None;
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            for entry in self.history.entries.iter().rev() {
                if let Some(how) = tape_row(ui, entry) {
                    chosen = Some((entry.clone(), how));
                }
            }
        });
        if let Some((entry, how)) = chosen {
            self.reuse(ctx, entry, how);
        }
    }

    /// The history slid over the right of `area`, for a window that couldn't widen. A click
    /// beside it puts it away.
    fn history_drawer(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, area: Rect) {
        let time = ui.style().animation_time * 2.0;
        let open = ctx.animate_bool_with_time(egui::Id::unique("calc-drawer"), self.history_over_keys(ctx), time);
        if !self.history_over_keys(ctx) {
            return;
        }
        let v = ui.visuals().clone();
        let width = HISTORY_WIDTH.min(area.width() - 48.0);
        let drawer = Rect::from_min_size(Pos2::new(area.right() - width * open, area.top()), Vec2::new(width, area.height()));
        let beside = area.with_max_x(drawer.left());
        ui.painter().rect_filled(beside, egui::CornerRadius::ZERO, Color32::from_black_alpha((90.0 * open) as u8));
        let away = ui.interact(beside, egui::Id::unique("calc-drawer-away"), Sense::click()).role(Role::Button, "Hide history");
        // Clicks on the history stay on it, not the keys beneath.
        ui.interact(drawer, egui::Id::unique("calc-drawer-back"), Sense::CLICK);
        ui.painter().rect_filled(drawer, egui::CornerRadius::ZERO, v.panel_fill);
        ui.painter().vline(drawer.left(), drawer.y_range(), v.widgets.noninteractive.bg_stroke);
        let inner = drawer.shrink2(Vec2::new(8.0, 6.0));
        ui.scope_builder(egui::UiBuilder::new().id_salt("calc-drawer-list").max_rect(inner), |ui| {
            ui.set_clip_rect(drawer);
            self.history_list(ui, ctx);
        });
        if away.clicked() {
            self.toggle_history();
        }
    }

    /// The line being typed, its answer, and in programmer mode the answer in every base.
    fn display(&mut self, ui: &mut egui::Ui) {
        let v = ui.visuals().clone();
        if let Some(cursor) = self.move_cursor.take() {
            let mut state = egui::TextEdit::load_state(ui.ctx(), line_id()).unwrap_or_default();
            state.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(cursor))));
            state.store(ui.ctx(), line_id());
            self.selection = (cursor, cursor);
        }
        let hint = if self.s.mode == Mode::Programmer { "Type a calculation" } else { "Type a calculation, like 2+3×4" };
        let edit = egui::TextEdit::singleline(&mut self.line).id(line_id()).font(ui_font(17.0)).frame(egui::Frame::NONE).align(egui::Align2::RIGHT_CENTER).desired_width(f32::INFINITY).hint_text(hint).char_limit(crate::calc::MAX_LEN);
        let out = edit.show(ui);
        if out.response.changed() {
            self.fresh = None;
            self.refused = None;
        }
        if let Some(range) = out.cursor_range {
            let [a, b] = range.sorted_cursors();
            self.selection = (a.index.0, b.index.0);
        }

        let answer = self.live_answer();
        let (text, size, color) = match (&self.refused, &answer) {
            (Some(e), _) => (e.words(), 15.0, rivet_look::theme::status(ui.ctx()).danger),
            (None, Ok(a)) => (a.shown.clone(), 34.0, v.strong_text_color()),
            // Half-typed isn't wrong yet.
            (None, Err(Error::Incomplete | Error::Misplaced | Error::Unknown(_))) => (String::new(), 34.0, v.weak_text_color()),
            (None, Err(e)) => (e.words(), 15.0, v.weak_text_color()),
        };
        let (row, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 42.0), Sense::CLICK);
        let response = response.role(Role::Label, if text.is_empty() { "No answer yet" } else { text.as_str() });
        fitted(ui, row, &text, size, color);
        if answer.is_ok() {
            rivet_menu::context(&response, |m| {
                if m.item("Copy Answer", "", true) {
                    self.copy_answer(&response.ctx);
                }
            });
        }
        if self.s.mode == Mode::Programmer {
            self.bases(ui, answer.ok().map(|a| sum::word_of(&a.value, self.s.word)));
        }
    }

    /// The answer in the four bases. The chosen one is the base numbers are typed in.
    fn bases(&mut self, ui: &mut egui::Ui, word: Option<u64>) {
        let v = ui.visuals().clone();
        let mut chosen = None;
        for base in Base::ALL {
            let (row, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), Sense::click());
            let radius = rivet_look::theme::r_sm();
            let on = base == self.s.base;
            let color = if on {
                rivet_look::theme::paint_selected(ui.painter(), row, radius, &v, v.extreme_bg_color, true)
            } else {
                if response.hovered() {
                    ui.painter().rect_filled(row, radius, rivet_look::list::hover_fill(&v, v.extreme_bg_color));
                }
                v.text_color()
            };
            ui.painter().text(Pos2::new(row.left() + 10.0, row.center().y), egui::Align2::LEFT_CENTER, base.label(), ui_font(12.0), color);
            let text = word.map(|w| programmer::format(w, base, self.s.word, true)).unwrap_or_default();
            fitted_mono(ui, row.with_min_x(row.left() + 56.0).shrink2(Vec2::new(10.0, 0.0)), &text, color);
            let response = response.role(Role::RadioButton, format!("{} {text}", base.label())).selected(on);
            if response.on_hover_text(format!("Type in {}", base.label())).clicked() {
                chosen = Some(base);
            }
        }
        if let Some(base) = chosen {
            self.set_mode(Mode::Programmer, base);
        }
    }

    /// Word size or angle unit, and what memory holds.
    fn options(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            match self.s.mode {
                Mode::Programmer => {
                    let mut word = self.s.word;
                    let choices: Vec<(Word, &str)> = vec![(Word::W8, "8-bit"), (Word::W16, "16-bit"), (Word::W32, "32-bit"), (Word::W64, "64-bit")];
                    rivet_look::widgets::segmented(ui, &mut word, &choices);
                    if word != self.s.word {
                        self.s.word = word;
                        self.fresh = None;
                        self.s.save();
                    }
                }
                Mode::Scientific => {
                    let mut angle = self.s.angle;
                    rivet_look::widgets::segmented(ui, &mut angle, &[(Angle::Degrees, "Degrees"), (Angle::Radians, "Radians")]);
                    if angle != self.s.angle {
                        self.set_angle(angle);
                    }
                }
                Mode::Standard => {}
            }
            if self.memory.mem != Value::zero() {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let text = format!("Memory {}", sum::answer(self.memory.mem.clone(), &self.s).shown);
                    ui.add(egui::Label::new(egui::RichText::new(text).color(ui.visuals().weak_text_color())).truncate());
                });
            }
        });
    }

    fn page(&mut self, ui: &mut egui::Ui) {
        let v = ui.visuals().clone();
        let card = egui::Frame::NONE.fill(v.extreme_bg_color).corner_radius(rivet_look::theme::r_lg()).inner_margin(egui::Margin::symmetric(10, 6));
        rivet_look::ink::framed(card, &v).show(ui, |ui| {
            ui.set_width(ui.available_width());
            self.display(ui);
        });
        ui.add_space(6.0);
        if self.s.mode != Mode::Standard || self.memory.mem != Value::zero() {
            self.options(ui);
            ui.add_space(6.0);
        }
        let area = ui.available_rect_before_wrap();
        if area.height() < 60.0 {
            return;
        }
        let base = (self.s.mode == Mode::Programmer).then_some(self.s.base);
        let split = |share: f32| {
            let x = area.left() + area.width() * share;
            (area.with_max_x(x - 5.0), area.with_min_x(x + 5.0))
        };
        let pressed = match self.s.mode {
            Mode::Standard => keypad::show(ui, "standard", area, keypad::STANDARD, base),
            Mode::Scientific => {
                let (left, right) = split(0.44);
                let a = keypad::show(ui, "scientific", left, keypad::SCIENTIFIC, base);
                keypad::show(ui, "standard", right, keypad::STANDARD, base).or(a)
            }
            Mode::Programmer => {
                let (left, right) = split(0.44);
                let a = keypad::show(ui, "bits", left, keypad::PROGRAMMER_BITS, base);
                keypad::show(ui, "digits", right, keypad::PROGRAMMER_DIGITS, base).or(a)
            }
        };
        if let Some(press) = pressed {
            self.press(press);
        }
    }

    fn questions(&mut self, ctx: &egui::Context) {
        if !self.confirm_clear {
            return;
        }
        let q = rivet_look::dialog::Question::danger("Clear the history?", "Clear History").line("It can't be undone.").no("Keep It");
        match rivet_look::dialog::confirm(ctx, "calc-clear", &q) {
            Some(rivet_look::dialog::Answer::Yes) => {
                if self.live() {
                    self.history.clear();
                }
                self.confirm_clear = false;
            }
            Some(_) => self.confirm_clear = false,
            None => {}
        }
    }
}

/// One line of text at the right of `row`, made smaller until it fits.
fn fitted(ui: &egui::Ui, row: Rect, text: &str, size: f32, color: Color32) {
    let wide = ui.painter().layout_no_wrap(text.to_string(), ui_font(size), color).size().x;
    let size = if wide > row.width() { (size * row.width() / wide).max(12.0) } else { size };
    ui.painter().with_clip_rect(row).text(row.right_center(), egui::Align2::RIGHT_CENTER, text, ui_font(size), color);
}

fn fitted_mono(ui: &egui::Ui, row: Rect, text: &str, color: Color32) {
    let font = rivet_look::ink::mono;
    let wide = ui.painter().layout_no_wrap(text.to_string(), font(15.0), color).size().x;
    let size = if wide > row.width() { (15.0 * row.width() / wide).max(8.0) } else { 15.0 };
    ui.painter().with_clip_rect(row).text(row.right_center(), egui::Align2::RIGHT_CENTER, text, font(size), color);
}

/// One calculation on the tape: the sum above its answer. A click puts the sum back on the line;
/// the right-click menu has the rest.
fn tape_row(ui: &mut egui::Ui, entry: &Entry) -> Option<Reuse> {
    let v = ui.visuals().clone();
    let (r, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 42.0), Sense::click());
    let response = response.role(Role::Button, format!("{} = {}", entry.sum, entry.answer));
    if response.hovered() {
        let radius = if rivet_look::theme::retro() { rivet_look::theme::r_button() } else { rivet_look::theme::r_md() };
        ui.painter().rect_filled(r, radius, rivet_look::list::hover_fill(&v, v.panel_fill));
    }
    let width = r.width() - 20.0;
    let line = |text: &str, font: egui::FontId, color: Color32| rivet_look::widgets::one_line(ui.painter(), text, font, color, width);
    let sum = line(&entry.sum, ui_font(12.0), v.weak_text_color());
    let answer = line(&entry.answer, ui_font(15.0), v.text_color());
    ui.painter().galley(Pos2::new(r.right() - 10.0 - sum.size().x, r.top() + 4.0), sum, v.weak_text_color());
    ui.painter().galley(Pos2::new(r.right() - 10.0 - answer.size().x, r.top() + 21.0), answer, v.text_color());
    let mut how = None;
    rivet_menu::context(&response, |m| {
        for (label, what) in [("Use Calculation", Reuse::Calculation), ("Use Answer", Reuse::Answer), ("Copy Answer", Reuse::CopyAnswer), ("Copy Calculation", Reuse::CopyCalculation)] {
            if m.item(label, "", true) {
                how = Some(what);
            }
        }
        m.separator();
        if m.item("Remove from History", "", true) {
            how = Some(Reuse::Remove);
        }
    });
    let response = response.on_hover_text(format!("{} = {}", entry.sum, entry.answer));
    if response.clicked() {
        how = Some(Reuse::Calculation);
    }
    how
}

impl eframe::App for App {
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        if let Some(shot) = &self.shot {
            rivet_kit::scripted_click("RIVET_CALC", shot.frames(), raw);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.window(ui);
    }
}

impl App {
    /// The whole window, one frame of it.
    fn window(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        self.look.set_fonts(&ctx, "", "", "");
        self.look.set_style(self.s.look.style);
        self.look.frame(&ctx, &self.s.look.choice(), self.live());
        rivet_look::crash::show_unseen(&ctx, rivet_app::crash());
        let appmenu = self.appmenu.clone();
        appmenu.keys(&ctx);
        appmenu.frame(&ctx, |m| self.menus(m, &ctx));
        self.keys(&ctx);
        self.line_keys(&ctx);
        self.fit_window(&ctx);
        let v = ctx.global_style().visuals.clone();
        toolbar::panel("calc-toolbar", v.panel_fill).show(ui, |ui| self.toolbar(ui, &ctx));
        if self.s.show_history && !self.history_over_keys(&ctx) {
            egui::Panel::right("calc-history").resizable(false).exact_size(HISTORY_WIDTH).frame(sidebar::frame(&v)).show(ui, |ui| self.history_list(ui, &ctx));
        }
        let page = egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin { left: 10, right: 10, top: 4, bottom: 10 });
        egui::CentralPanel::no_frame().frame(page).show(ui, |ui| {
            let room = ui.available_rect_before_wrap();
            // A window stretched past its size keeps a calculator's shape in the middle.
            let most = self.s.mode.sizes()[2];
            let size = room.size().min(Vec2::new(most[0], most[1]));
            let body = Rect::from_min_size(Pos2::new(room.center().x - size.x / 2.0, room.top()), size);
            ui.scope_builder(egui::UiBuilder::new().max_rect(body), |ui| {
                ui.set_min_size(body.size());
                self.page(ui);
            });
            // To the window's edges, so nothing under it shows past them.
            let whole = ctx.content_rect();
            self.history_drawer(ui, &ctx, Rect::from_min_max(Pos2::new(whole.left(), room.top() - 4.0), whole.max));
        });
        // The line keeps the keyboard unless something over it wants it.
        if self.prefs.open || self.quick.is_some() || self.confirm_clear {
            ctx.memory_mut(|m| m.surrender_focus(line_id()));
        } else if ctx.memory(|m| m.focused().is_none()) && !egui::Popup::is_any_open(&ctx) {
            ctx.memory_mut(|m| m.request_focus(line_id()));
        }
        self.prefs_window(&ctx);
        self.quick_actions(&ctx);
        self.questions(&ctx);
        if let Some(shot) = self.shot.as_mut() {
            shot.step(&ctx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One frame of the window with `events`, and what it put on the clipboard.
    fn frame(app: &mut App, ctx: &egui::Context, events: Vec<egui::Event>) -> Option<String> {
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1100.0, 760.0))), events, focused: true, ..Default::default() };
        let mut out = ctx.run_ui(input, |ui| app.window(ui));
        // Nothing is drawn here, so the textures made for the frame are let go.
        out.textures_delta.clear();
        out.platform_output.commands.iter().find_map(|c| match c {
            egui::OutputCommand::CopyText(t) => Some(t.clone()),
            _ => None,
        })
    }

    fn pressed(key: egui::Key) -> Vec<egui::Event> {
        vec![egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE }]
    }

    fn typed(text: &str) -> Vec<egui::Event> {
        vec![egui::Event::Text(text.into())]
    }

    #[test]
    fn the_keyboard_alone_works_a_calculation() {
        let mut app = test_app(Settings::default());
        let ctx = egui::Context::default();
        let go = |app: &mut App, e| frame(app, &ctx, e);
        go(&mut app, vec![]);
        go(&mut app, vec![]);
        for c in ["2", "+", "3", "*", "4"] {
            go(&mut app, typed(c));
        }
        assert_eq!(app.live_answer().map(|a| a.plain), Ok("14".into()));
        go(&mut app, pressed(egui::Key::Enter));
        assert_eq!((app.line.as_str(), app.memory.ans.clone()), ("14", Value::whole(14)));
        // An operator carries on from the answer, and a digit starts again.
        go(&mut app, typed("+"));
        go(&mut app, typed("1"));
        assert_eq!(app.line, "14+1");
        go(&mut app, pressed(egui::Key::Enter));
        go(&mut app, typed("7"));
        assert_eq!(app.line, "7");
        go(&mut app, pressed(egui::Key::Backspace));
        assert_eq!(app.line, "");
        go(&mut app, typed("0.1+0.2"));
        assert_eq!(go(&mut app, vec![egui::Event::Copy]).as_deref(), Some("0.3"));
        go(&mut app, pressed(egui::Key::Escape));
        assert_eq!(app.line, "");
        go(&mut app, vec![]);
        go(&mut app, vec![egui::Event::Paste("1,200 + 15%".into())]);
        assert_eq!(app.live_answer().map(|a| a.shown), Ok("1,380".into()));
        go(&mut app, pressed(egui::Key::Escape));
        go(&mut app, vec![]);
        go(&mut app, typed("6*7"));
        go(&mut app, typed("="));
        assert_eq!(app.line, "42");
        // Choosing programmer mode in Preferences writes the line's numbers in its base.
        app.s.base = Base::Hex;
        app.s.mode = Mode::Programmer;
        app.mode_changed(Mode::Standard);
        assert_eq!(app.line, "2A");
        app.s.mode = Mode::Standard;
        app.mode_changed(Mode::Programmer);
        assert_eq!(app.line, "42");
        go(&mut app, pressed(egui::Key::Escape));
        go(&mut app, vec![]);
        go(&mut app, typed("1/0"));
        go(&mut app, pressed(egui::Key::Enter));
        assert_eq!(app.refused, Some(Error::DivideByZero));
    }

    /// A window that never writes a file and never joins the session bus.
    fn test_app(s: Settings) -> App {
        rivet_xdg::settings::hold();
        App::with(s, History::sample(sample_history(&Settings::default())), None, AppMenu::inert())
    }

    #[test]
    fn the_keypad_edits_an_answer_as_the_keyboard_does() {
        let mut app = test_app(Settings::default());
        app.set_line("12+30".into());
        app.selection = (5, 5);
        app.equals();
        app.press(Press::Back);
        assert_eq!((app.line.as_str(), app.fresh.is_none()), ("4", true));
        app.press(Press::Type("+1"));
        assert_eq!(app.line, "4+1");
        app.press(Press::Clear);
        assert_eq!(app.line, "");
    }

    #[test]
    fn every_control_has_a_name_a_screen_reader_can_say() {
        for mode in Mode::ALL {
            let mut app = test_app(Settings { mode, show_history: true, ..Settings::default() });
            app.set_line("12+30".into());
            let ctx = egui::Context::default();
            let tree = rivet_kit::access::tree(&ctx, Vec2::new(1100.0, 760.0), |ui| app.window(ui));
            let unnamed: Vec<String> = rivet_kit::access::unlabeled(&tree).into_iter().filter(|u| !u.contains("ScrollBar")).collect();
            assert!(unnamed.is_empty(), "{mode:?}: {unnamed:?}");
            let said = rivet_kit::access::describe(&tree);
            for name in ["Delete", "Clear Memory", "42", "12+30"] {
                assert!(said.contains(name), "{mode:?} doesn't say {name}:\n{said}");
            }
        }
    }

    #[test]
    fn history_is_hidden_until_asked_for_and_stays_as_left() {
        let mut app = test_app(Settings::default());
        assert!(!app.s.show_history);
        let ctx = egui::Context::default();
        let f9 = pressed(egui::Key::F9);
        frame(&mut app, &ctx, vec![]);
        frame(&mut app, &ctx, f9.clone());
        assert!(app.s.show_history);
        frame(&mut app, &ctx, f9);
        assert!(!app.s.show_history);
    }

    #[test]
    fn escape_puts_away_a_history_over_the_keys_before_clearing() {
        let mut app = test_app(Settings { show_history: true, ..Settings::default() });
        let ctx = egui::Context::default();
        let narrow = |app: &mut App, events| {
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(320.0, 480.0))), events, focused: true, ..Default::default() };
            ctx.run_ui(input, |ui| app.window(ui)).textures_delta.clear();
        };
        app.set_line("2+2".into());
        narrow(&mut app, vec![]);
        narrow(&mut app, pressed(egui::Key::Escape));
        assert_eq!((app.s.show_history, app.line.as_str()), (false, "2+2"));
        narrow(&mut app, pressed(egui::Key::Escape));
        assert_eq!(app.line, "");
    }

    #[test]
    fn every_mode_fits_between_its_smallest_and_biggest() {
        for mode in Mode::ALL {
            for (history, prefs) in [(false, false), (true, false), (false, true), (true, true)] {
                let [size, min, max] = settings::window(mode, history, prefs);
                assert!((0..2).all(|i| min[i] <= size[i] && size[i] <= max[i]), "{mode:?} {size:?} {min:?} {max:?}");
            }
        }
    }

    #[test]
    fn a_window_too_small_for_its_mode_asks_once_for_the_modes_size() {
        let mut app = test_app(Settings { mode: Mode::Programmer, ..Settings::default() });
        let ctx = egui::Context::default();
        let asked = |app: &mut App, size: Vec2| {
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)), focused: true, ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| app.window(ui));
            out.textures_delta.clear();
            let commands = out.viewport_output.values().flat_map(|v| v.commands.clone()).collect::<Vec<_>>();
            commands.into_iter().filter_map(|c| if let egui::ViewportCommand::InnerSize(s) = c { Some(s) } else { None }).collect::<Vec<_>>()
        };
        assert_eq!(asked(&mut app, Vec2::new(540.0, 600.0)), []);
        // Let go from a column at Standard's size, it asks for Programmer's, and asks no more there.
        assert_eq!(asked(&mut app, Vec2::new(340.0, 480.0)), [Vec2::new(540.0, 600.0)]);
        assert_eq!(asked(&mut app, Vec2::new(340.0, 480.0)), []);
        // A wide column is left as the compositor made it.
        assert_eq!(asked(&mut app, Vec2::new(616.0, 770.0)), []);
    }

    #[test]
    fn every_sample_calculation_has_an_answer() {
        assert_eq!(sample_history(&Settings::default()).len(), 7);
    }
}
