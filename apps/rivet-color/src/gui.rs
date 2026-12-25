//! Rivet Color's window. On the left, the color being looked at: a big swatch, the color in
//! each format (click one to copy it), its contrast on white and black, and sliders to change
//! it. On the right, what goes with it: its shades, its harmonies, the saved palettes and the
//! colors picked lately. Clicking any swatch makes it the color being looked at; right-click
//! one to copy it, keep it in a palette or take it out.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::SystemTime;

use eframe::egui::accesskit::{Action, Role};
use eframe::egui::{self, Align2, Color32, FontId, Key, Pos2, Rect, Sense, Stroke, Vec2};
use rivet_i18n::{fmt, t};
use rivet_look::a11y::Access;
use rivet_look::dialog::{self, Answer, Question};
use rivet_look::fonts::ui_font;
use rivet_look::icons::IconTheme;
use rivet_look::keys::Scope;
use rivet_look::live::LiveLook;
use rivet_look::status::{self, Line};
use rivet_look::theme::{r_button, r_md, r_sm, r_xs, retro_ink, retro_line};
use rivet_look::{palette, toolbar, widgets};
use rivet_menu::{AppMenu, Menus, Placement};

use crate::color::{Format, Harmony, Rgb, parse};
use crate::keys;
use crate::prefs::{Page, Prefs};
use crate::settings::Settings;
use crate::store::{self, Palette};

pub const ICON: rivet_look::app_icon::AppIcon = rivet_look::app_icon::AppIcon { program: "rivet-color", retro: include_str!("../data/rivet-color.svg"), modern: include_str!("../data/rivet-color-modern.svg") };

/// Tints and shades each side of the color.
const SHADES: usize = 5;
/// How tall the toolbar's controls are, and the ones in a section's header.
const CONTROL: f32 = toolbar::BUTTON.y;
const SMALL: f32 = toolbar::SMALL_BUTTON.y;
/// Between two swatches, across and down.
const GAP: f32 = 6.0;
/// How tall a row's swatches are, and how wide a list's square ones.
const ROW_H: f32 = 40.0;
const SQUARE: f32 = 34.0;
/// How far a swatch's hard shadow falls in Retro.
const SHADOW: f32 = 3.0;
/// Between two sections, and between two columns of harmonies.
const SECTION: f32 = 18.0;
const COLUMN_GAP: f32 = 18.0;

fn c32(c: Rgb) -> Color32 {
    Color32::from_rgb(c.0, c.1, c.2)
}

fn rgb(c: Color32) -> Rgb {
    Rgb(c.r(), c.g(), c.b())
}

/// Which list a swatch is in, for what its right-click menu offers.
#[derive(Clone, Copy, PartialEq, Eq)]
enum From {
    Elsewhere,
    History,
    /// The palette chosen (its place in `palettes`), with the color's place in it.
    Palette(usize),
}

/// What a key, a menu row or Quick Actions can ask for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Cmd {
    Pick,
    Copy,
    Quit,
    NewPalette,
    RenamePalette,
    DeletePalette,
    ClearHistory,
    Preferences,
    MenuBar,
    QuickActions,
    KeyboardShortcuts,
    About,
}

/// Each action and the command it runs.
const BINDINGS: &[(rivet_look::keys::Action, Cmd)] = &[
    (keys::PICK, Cmd::Pick),
    (keys::COPY, Cmd::Copy),
    (keys::QUIT, Cmd::Quit),
    (keys::NEW_PALETTE, Cmd::NewPalette),
    (keys::RENAME_PALETTE, Cmd::RenamePalette),
    (keys::DELETE_PALETTE, Cmd::DeletePalette),
    (keys::CLEAR_HISTORY, Cmd::ClearHistory),
    (keys::PREFERENCES, Cmd::Preferences),
    (keys::MENU_BAR, Cmd::MenuBar),
    (keys::QUICK_ACTIONS, Cmd::QuickActions),
    (keys::KEYBOARD_SHORTCUTS, Cmd::KeyboardShortcuts),
    (keys::ABOUT, Cmd::About),
];

fn cmd_of(id: &str) -> Option<Cmd> {
    BINDINGS.iter().find(|(a, _)| a.id == id).map(|(_, c)| *c)
}

/// Something a swatch asked for, done once the frame's drawing is over.
enum Do {
    Show(Rgb),
    Copy(Rgb),
    AddTo(usize, Rgb),
    NewPaletteWith(Rgb),
    Forget(Rgb),
    RemoveFrom(usize, usize),
}

pub struct ColorApp {
    pub(crate) look: LiveLook,
    pub(crate) s: Settings,
    shot: Option<rivet_kit::Shot>,
    color: Rgb,
    /// The sliders' hue, saturation and lightness, kept apart from `color` so a grey keeps the
    /// hue it had and a slider doesn't jump while it's dragged.
    hsl: [f32; 3],
    typed: String,
    format: Format,
    history: Vec<Rgb>,
    history_seen: Option<SystemTime>,
    palettes: Vec<Palette>,
    palettes_seen: Option<SystemTime>,
    /// The palette shown: an index into `palettes`, or `palettes.len()` for the desktop's.
    chosen: usize,
    /// A new name being typed for the chosen palette.
    renaming: Option<String>,
    /// Asked first: clear the history, or delete the chosen palette?
    confirm_clear: bool,
    confirm_delete: bool,
    picking: bool,
    /// Quick Actions (Ctrl+Shift+P), while it's open.
    quick: Option<rivet_look::quick::QuickPanel>,
    pub(crate) icons: IconTheme,
    pub(crate) prefs: Prefs,
    appmenu: AppMenu,
    /// Set by a thread that looks at the files once a second, when the history or the palettes
    /// changed on disk (a pick from the panel, a palette changed elsewhere).
    files_changed: Arc<AtomicBool>,
    /// What just happened, along the bottom.
    lines: status::Lines,
    tx: Sender<Result<Option<Rgb>, String>>,
    rx: Receiver<Result<Option<Rgb>, String>>,
}

impl ColorApp {
    pub fn new(cc: &eframe::CreationContext, start: Option<Rgb>, screenshot: Option<PathBuf>) -> ColorApp {
        let (tx, rx) = channel();
        let shot = screenshot.map(rivet_kit::Shot::new);
        // The files' times first, then what's in them: a write in between is then seen as a change.
        let (history_seen, palettes_seen) = (store::changed(&store::history_path()), store::changed(&store::palettes_dir()));
        let (history, palettes, format) = if shot.is_some() { demo() } else { (store::load_history(), store::load_palettes(), store::load_format()) };
        let color = start.or(history.first().copied()).unwrap_or(Rgb(0xd5, 0x3f, 0x8c));
        let mut s = if shot.is_some() { Settings::default() } else { Settings::load() };
        // Test hook: RIVET_COLOR_THEME=light or dark.
        if shot.is_some()
            && let Ok(theme) = std::env::var("RIVET_COLOR_THEME")
        {
            s.look.for_shot(&theme);
        }
        let checking = shot.is_some();
        let mut app = ColorApp {
            look: LiveLook::new(),
            s,
            shot,
            color,
            hsl: color.hsl(),
            typed: color.format(format),
            format,
            history,
            history_seen,
            palettes,
            palettes_seen,
            chosen: 0,
            renaming: None,
            confirm_clear: false,
            confirm_delete: false,
            picking: false,
            quick: None,
            icons: IconTheme::new(""),
            prefs: Prefs::new(),
            appmenu: if checking { AppMenu::inert() } else { AppMenu::start() },
            files_changed: Arc::new(AtomicBool::new(false)),
            lines: status::Lines::new(),
            tx,
            rx,
        };
        if app.shot.is_some() {
            // Checks show made-up history and palettes and save nothing. RIVET_COLOR_SCENE
            // picks another state: "empty" (no history or palettes), "desktop" (the desktop's
            // colors as the palette shown), "copied" (the note after copying), "delete" (the
            // question before deleting a palette). RIVET_COLOR_PREFS opens Preferences on a page.
            match std::env::var("RIVET_COLOR_SCENE").unwrap_or_default().as_str() {
                "empty" => {
                    app.history.clear();
                    app.palettes.clear();
                }
                "desktop" => app.chosen = app.palettes.len(),
                "copied" => app.say(&cc.egui_ctx, t!("notice-copied", code = app.color.format(app.format)), false),
                "delete" => app.confirm_delete = true,
                _ => {}
            }
            if let Ok(p) = std::env::var("RIVET_COLOR_PREFS") {
                app.open_prefs(Page::from_name(&p));
            }
        }
        if app.live() {
            watch_files(app.files_changed.clone(), (app.history_seen, app.palettes_seen), cc.egui_ctx.clone());
        }
        app
    }

    fn live(&self) -> bool {
        self.shot.is_none()
    }

    fn show(&mut self, c: Rgb) {
        self.color = c;
        self.hsl = c.hsl();
        self.typed = c.format(self.format);
    }

    fn say(&mut self, ctx: &egui::Context, text: String, trouble: bool) {
        self.lines.say(ctx, if trouble { Line::problem(text, "", "") } else { Line::done(text) });
    }

    fn copy(&mut self, ctx: &egui::Context, c: Rgb) {
        let text = c.format(self.format);
        ctx.copy_text(text.clone());
        self.remember(c);
        self.say(ctx, t!("notice-copied", code = text.as_str()), false);
    }

    fn remember(&mut self, c: Rgb) {
        if self.live() {
            self.history_seen = store::changed(&store::history_path());
            self.history = store::remember(c);
        } else {
            self.history.retain(|x| *x != c);
            self.history.insert(0, c);
        }
    }

    fn pick(&mut self, ctx: &egui::Context) {
        if self.picking || !self.live() {
            return;
        }
        self.picking = true;
        self.lines.say(ctx, Line::working(t!("said-picking")));
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(crate::pick::pick());
            ctx.request_repaint();
        });
    }

    /// Picks that finished, and the files changed by the panel's plugin.
    fn poll(&mut self, ctx: &egui::Context) {
        while let Ok(answer) = self.rx.try_recv() {
            self.picking = false;
            self.lines.done_working("");
            match answer {
                Ok(Some(c)) => {
                    self.show(c);
                    self.copy(ctx, c);
                }
                Ok(None) => {}
                Err(e) => self.say(ctx, e, true),
            }
        }
        if self.files_changed.swap(false, Ordering::Relaxed) {
            let h = store::changed(&store::history_path());
            if h != self.history_seen {
                self.history_seen = h;
                self.history = store::load_history();
            }
            let p = store::changed(&store::palettes_dir());
            if p != self.palettes_seen {
                self.palettes_seen = p;
                self.palettes = store::load_palettes();
                self.chosen = self.chosen.min(self.palettes.len());
            }
        }
    }

    /// The keys, while no question is up; Pick from Screen, Copy and a pasted code only while no
    /// text field has the keyboard.
    fn shortcuts(&mut self, ctx: &egui::Context) {
        if self.confirm_clear || self.confirm_delete || self.renaming.is_some() || self.quick.is_some() || rivet_look::crash::showing(ctx, &crate::CRASH) {
            return;
        }
        if self.appmenu.keys(ctx) {
            return;
        }
        let typing = ctx.egui_wants_keyboard_input();
        let mut cmds: Vec<Cmd> = self
            .s
            .keys
            .take(ctx, |s| match s {
                Scope::Window => true,
                Scope::Browse => !typing,
                Scope::Text => false,
            })
            .into_iter()
            .filter_map(cmd_of)
            .collect();
        if typing {
            for c in cmds {
                self.run(ctx, c);
            }
            return;
        }
        let ctrl_c = rivet_look::keys::Chord::parse("Ctrl+C").ok();
        let copy_on_ctrl_c = ctrl_c.is_some_and(|c| self.s.keys.keys(&keys::COPY).contains(&c));
        let mut pasted = None;
        let copy = ctx.input(|i| {
            for e in &i.events {
                if let egui::Event::Paste(t) = e {
                    pasted = parse(t);
                }
            }
            i.events.iter().any(|e| matches!(e, egui::Event::Copy))
        });
        if copy && copy_on_ctrl_c && !cmds.contains(&Cmd::Copy) {
            cmds.push(Cmd::Copy);
        }
        if let Some(c) = pasted {
            self.show(c);
        }
        for c in cmds {
            self.run(ctx, c);
        }
    }

    /// Does what a key, a menu row or Quick Actions asked.
    fn run(&mut self, ctx: &egui::Context, cmd: Cmd) {
        let chosen = self.chosen < self.palettes.len();
        match cmd {
            Cmd::Pick => self.pick(ctx),
            Cmd::Copy => self.copy(ctx, self.color),
            Cmd::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Cmd::NewPalette => self.act(ctx, vec![Do::NewPaletteWith(self.color)]),
            Cmd::RenamePalette if chosen => self.renaming = Some(self.palettes[self.chosen].name.clone()),
            Cmd::DeletePalette if chosen => self.confirm_delete = true,
            Cmd::ClearHistory if !self.history.is_empty() => self.confirm_clear = true,
            Cmd::Preferences => self.open_prefs(Page::Appearance),
            Cmd::MenuBar => self.toggle_menubar(),
            Cmd::QuickActions => self.quick = Some(rivet_look::quick::QuickPanel::new()),
            Cmd::KeyboardShortcuts => self.open_prefs(Page::Keyboard),
            Cmd::About => self.open_prefs(Page::About),
            Cmd::RenamePalette | Cmd::DeletePalette | Cmd::ClearHistory => {}
        }
    }

    /// Quick Actions, while it's open: every action, run by its name.
    fn quick_actions(&mut self, ctx: &egui::Context) {
        let Some(mut panel) = self.quick.take() else { return };
        let on = self.s.show_menubar;
        match rivet_look::keys::quick_actions(ctx, &mut panel, &self.s.keys, &[keys::QUICK_ACTIONS.id], |a| (a.id == keys::MENU_BAR.id).then_some(on)) {
            Some(rivet_look::keys::Quick::Run(id)) => {
                if let Some(cmd) = cmd_of(id) {
                    self.run(ctx, cmd);
                }
            }
            Some(rivet_look::keys::Quick::Close) => {}
            None => self.quick = Some(panel),
        }
    }

    /// A tooltip's words, with the action's key after them when it has one.
    fn tip(&self, text: &str, a: &rivet_look::keys::Action) -> String {
        match self.s.keys.shown(a) {
            k if k.is_empty() => text.to_string(),
            k => format!("{text} ({k})"),
        }
    }

    /// A menu row for an action, with the key it has now.
    fn item(&mut self, m: &mut Menus, ctx: &egui::Context, a: &rivet_look::keys::Action, enabled: bool) {
        let Some(cmd) = cmd_of(a.id) else { return };
        if m.action(&self.s.keys, a, enabled) {
            self.run(ctx, cmd);
        }
    }

    fn toggle_menubar(&mut self) {
        self.s.show_menubar = !self.s.show_menubar;
        self.s.save();
    }

    /// The menus, written once: drawn as the menu bar, under the toolbar's menu button, or shown
    /// on Rivet Shell's panel.
    fn menus(&mut self, m: &mut Menus, ctx: &egui::Context) {
        m.menu(t!("menu-color"), |m| {
            self.item(m, ctx, &keys::PICK, !self.picking && self.live());
            self.item(m, ctx, &keys::COPY, true);
            m.separator();
            self.item(m, ctx, &keys::QUIT, true);
        });
        m.menu(t!("menu-edit"), |m| {
            let chosen = self.chosen < self.palettes.len();
            self.item(m, ctx, &keys::NEW_PALETTE, true);
            self.item(m, ctx, &keys::RENAME_PALETTE, chosen);
            self.item(m, ctx, &keys::DELETE_PALETTE, chosen);
            m.separator();
            self.item(m, ctx, &keys::CLEAR_HISTORY, !self.history.is_empty());
            m.separator();
            self.item(m, ctx, &keys::PREFERENCES, true);
        });
        if !m.recording() {
            m.menu(t!("menu-view"), |m| {
                if m.action_check(&self.s.keys, &keys::MENU_BAR, self.s.show_menubar) {
                    self.toggle_menubar();
                }
            });
        }
        m.menu(t!("menu-help"), |m| {
            self.item(m, ctx, &keys::QUICK_ACTIONS, true);
            self.item(m, ctx, &keys::KEYBOARD_SHORTCUTS, true);
            self.item(m, ctx, &keys::ABOUT, true);
        });
    }

    fn top_bar(&mut self, ui: &mut egui::Ui, hamburger: bool) {
        let ctx = ui.ctx().clone();
        ui.horizontal_centered(|ui| {
            let label = if self.picking { t!("toolbar-picking") } else { t!("action-pick") };
            let picking = self.picking;
            if ui.add_enabled_ui(!picking, |ui| widgets::text_button(ui, label, true, CONTROL)).inner.on_hover_text(self.tip(t!("tip-pick"), &keys::PICK)).clicked() {
                self.pick(&ctx);
            }
            ui.add_space(toolbar::GROUP_GAP);
            let edit = ui.add(widgets::field(&mut self.typed, 200.0, CONTROL).font(FontId::monospace(14.0)).hint_text("#d53f8c")).accessible_name(t!("field-code")); // check-app: allow (a sample color code as the field's hint)
            if edit.changed()
                && let Some(c) = parse(&self.typed)
            {
                self.color = c;
                self.hsl = c.hsl();
            }
            if edit.lost_focus() {
                self.typed = self.color.format(self.format);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if hamburger {
                    rivet_menu::hamburger(ui, t!("menu-button"), |m| self.menus(m, &ctx));
                    ui.add_space(toolbar::GROUP_GAP);
                }
                let tip = self.s.keys.shown(&keys::COPY);
                let copy = widgets::text_button(ui, t!("copy"), false, CONTROL);
                if (if tip.is_empty() { copy } else { copy.on_hover_text(tip) }).clicked() {
                    self.copy(&ctx, self.color);
                }
                let before = self.format;
                let combo = widgets::choice(ui, "format", self.format.name(), 100.0, CONTROL, |ui| {
                    for f in Format::ALL {
                        ui.selectable_value(&mut self.format, f, f.name());
                    }
                });
                combo.response.accessible_name(t!("copy-as"));
                if self.format != before {
                    if self.live() {
                        store::save_format(self.format);
                    }
                    self.typed = self.color.format(self.format);
                }
                let label = egui::RichText::new(t!("copy-as")).color(ui.visuals().weak_text_color());
                let font = egui::TextStyle::Body.resolve(ui.style());
                if ui.available_width() >= ui.painter().layout_no_wrap(t!("copy-as").into(), font, ui.visuals().weak_text_color()).size().x + ui.spacing().item_spacing.x {
                    ui.label(label);
                }
            });
        });
    }

    /// The color being looked at, its codes, contrast and sliders.
    fn detail(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let v = ui.visuals().clone();
        let w = ui.available_width();
        let retro = rivet_look::style::retro(&ctx);
        let (r, big) = ui.allocate_exact_size(Vec2::new(w, 84.0), Sense::hover());
        big.role(Role::Image, t!("current-color", code = self.color.hex()));
        if retro {
            // Retro: a sticker, outlined in ink with a hard shadow, with room left for the shadow.
            let r = Rect::from_min_size(r.min, r.size() - Vec2::new(4.0, 0.0));
            ui.painter().rect_filled(r.translate(Vec2::splat(4.0)), r_button(), retro_ink(&v));
            ui.painter().rect(r, r_button(), c32(self.color), Stroke::new(1.5, retro_line(&v)), egui::StrokeKind::Inside);
        } else {
            ui.painter().rect(r, r_md(), c32(self.color), Stroke::new(1.0, palette::mix(v.panel_fill, v.text_color(), 0.15)), egui::StrokeKind::Inside);
        }
        let ink = c32(self.color.ink());
        ui.painter().text(r.left_bottom() + Vec2::new(14.0, -12.0), Align2::LEFT_BOTTOM, self.color.hex(), FontId::monospace(20.0), ink);
        ui.add_space(8.0);
        for f in Format::ALL {
            let text = self.color.format(f);
            let (row, resp) = ui.allocate_exact_size(Vec2::new(w, 22.0), Sense::click());
            let resp = resp.role(Role::Button, t!("copy-format", format = f.name(), code = text.as_str()));
            if resp.hovered() {
                ui.painter().rect_filled(row, r_button(), v.widgets.hovered.weak_bg_fill);
                ui.painter().text(row.right_center() - Vec2::new(10.0, 0.0), Align2::RIGHT_CENTER, t!("copy"), ui_font(12.0), v.weak_text_color());
            }
            ui.painter().text(row.left_center() + Vec2::new(8.0, 0.0), Align2::LEFT_CENTER, f.name(), ui_font(12.0), v.weak_text_color());
            ui.painter().text(row.left_center() + Vec2::new(56.0, 0.0), Align2::LEFT_CENTER, &text, FontId::monospace(12.0), v.text_color());
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                ctx.copy_text(text.clone());
                self.remember(self.color);
                self.say(&ctx, t!("notice-copied", code = text.as_str()), false);
            }
        }
        ui.add_space(8.0);
        heading(ui, t!("heading-contrast"), 0);
        for (name, bg) in [(t!("contrast-on-white"), Rgb(255, 255, 255)), (t!("contrast-on-black"), Rgb(0, 0, 0))] {
            let ratio = self.color.contrast(bg);
            let (row, rr) = ui.allocate_exact_size(Vec2::new(w, 34.0), Sense::hover());
            let chip = Rect::from_min_size(row.left_center() - Vec2::new(0.0, 14.0), Vec2::new(40.0, 28.0));
            ui.painter().rect(chip, r_button(), c32(bg), edge(&v, retro), egui::StrokeKind::Inside);
            ui.painter().text(chip.center(), Align2::CENTER_CENTER, "Aa", ui_font(15.0), c32(self.color));
            ui.painter().text(chip.right_center() + Vec2::new(10.0, -8.0), Align2::LEFT_CENTER, name, ui_font(13.0), v.text_color());
            let (grade, good) = match ratio {
                r if r >= 7.0 => ("AAA", true),
                r if r >= 4.5 => ("AA", true),
                r if r >= 3.0 => (t!("grade-aa-large"), true),
                _ => (t!("grade-too-faint"), false),
            };
            let ratio = format!("{}:1", fmt::decimal(ratio as f64, 1));
            rr.role(Role::Label, t!("contrast-row", name = name, ratio = ratio.as_str(), grade = grade));
            ui.painter().text(chip.right_center() + Vec2::new(10.0, 9.0), Align2::LEFT_CENTER, grade, ui_font(12.0), v.weak_text_color());
            ui.painter().text(row.right_center() - Vec2::new(4.0, 0.0), Align2::RIGHT_CENTER, ratio, FontId::monospace(13.0), if good { v.text_color() } else { v.weak_text_color() });
        }
        ui.add_space(8.0);
        heading(ui, t!("heading-adjust"), 1);
        let [h, s, l] = self.hsl;
        let mut changed = false;
        changed |= gradient(ui, t!("slider-hue"), &mut self.hsl[0], 360.0, |t| Rgb::from_hsl([t * 360.0, s.max(0.5), l.clamp(0.3, 0.7)]));
        changed |= gradient(ui, t!("slider-saturation"), &mut self.hsl[1], 1.0, |t| Rgb::from_hsl([h, t, l]));
        changed |= gradient(ui, t!("slider-lightness"), &mut self.hsl[2], 1.0, |t| Rgb::from_hsl([h, s, t]));
        if changed {
            self.color = Rgb::from_hsl(self.hsl);
            self.typed = self.color.format(self.format);
        }
    }

    /// Shades, harmonies, palettes and history, down the right.
    fn related(&mut self, ui: &mut egui::Ui, todo: &mut Vec<Do>) {
        let palettes = self.palettes.iter().map(|p| p.name.clone()).collect::<Vec<_>>();
        heading(ui, t!("heading-shades"), 0);
        let shades = self.color.shades(SHADES);
        let w = (room(ui) - GAP * (shades.len() as f32 - 1.0)) / shades.len() as f32;
        row(ui, &shades, Some(SHADES), w, From::Elsewhere, &palettes, todo);
        ui.add_space(SECTION);
        heading(ui, t!("heading-harmonies"), 1);
        self.harmonies(ui, &palettes, todo);
        ui.add_space(SECTION);
        self.palettes_section(ui, todo, &palettes);
        ui.add_space(SECTION);
        ui.horizontal(|ui| {
            heading(ui, t!("heading-history"), 3);
            if !self.history.is_empty() {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::text_button(ui, t!("history-clear"), false, SMALL).clicked() {
                        self.confirm_clear = true;
                    }
                });
            }
        });
        if self.history.is_empty() {
            quiet(ui, t!("history-empty"));
        } else {
            grid(ui, &self.history, From::History, &palettes, todo);
        }
    }

    /// The harmonies in two columns when there's room, each swatch as wide as the others.
    fn harmonies(&mut self, ui: &mut egui::Ui, palettes: &[String], todo: &mut Vec<Do>) {
        let all = Harmony::ALL.map(|h| (h, self.color.harmony(h)));
        let most = all.iter().map(|(_, c)| c.len()).max().unwrap_or(1) as f32;
        let room = room(ui);
        let cols = if room >= 520.0 { 2 } else { 1 };
        let col = (room - COLUMN_GAP * (cols as f32 - 1.0)) / cols as f32;
        let w = (col - GAP * (most - 1.0)) / most;
        for (i, line) in all.chunks(cols).enumerate() {
            if i > 0 {
                ui.add_space(GAP * 2.0);
            }
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = COLUMN_GAP;
                for (h, colors) in line {
                    ui.allocate_ui_with_layout(Vec2::new(col, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                        ui.set_width(col);
                        ui.label(egui::RichText::new(h.name()).size(12.0 * rivet_look::fonts::scale()).color(ui.visuals().weak_text_color()));
                        row(ui, colors, Some(0), w, From::Elsewhere, palettes, todo);
                    });
                }
            });
        }
    }

    fn palettes_section(&mut self, ui: &mut egui::Ui, todo: &mut Vec<Do>, names: &[String]) {
        let desktop = self.desktop_colors();
        let n = self.palettes.len();
        self.chosen = self.chosen.min(if desktop.is_empty() { n.saturating_sub(1) } else { n });
        let buttons_id = egui::Id::unique("rivet-color-palette-buttons");
        let mut fit = false;
        ui.horizontal(|ui| {
            heading(ui, t!("heading-palettes"), 2);
            ui.add_space(6.0);
            let title = if self.chosen < n { self.palettes[self.chosen].name.clone() } else if !desktop.is_empty() { t!("palette-desktop").into() } else { t!("palette-none").into() };
            let before = self.chosen;
            let combo = widgets::choice(ui, "palette", title, 180.0, SMALL, |ui| {
                for (i, p) in self.palettes.iter().enumerate() {
                    ui.selectable_value(&mut self.chosen, i, &p.name);
                }
                if !desktop.is_empty() {
                    ui.selectable_value(&mut self.chosen, n, t!("palette-desktop"));
                }
            });
            combo.response.accessible_name(t!("palette-choice"));
            if self.chosen != before {
                self.renaming = None;
                self.confirm_delete = false;
            }
            if ui.available_width() >= ui.data(|d| d.get_temp::<f32>(buttons_id)).unwrap_or(0.0) {
                self.palette_buttons(ui, todo, n, buttons_id);
                fit = true;
            }
        });
        if !fit {
            ui.horizontal(|ui| self.palette_buttons(ui, todo, n, buttons_id));
        }
        ui.add_space(GAP);
        if self.chosen < n {
            let colors: Vec<Rgb> = self.palettes[self.chosen].colors.iter().map(|(c, _)| *c).collect();
            if colors.is_empty() {
                quiet(ui, t!("palette-empty"));
            } else {
                grid(ui, &colors, From::Palette(self.chosen), names, todo);
            }
        } else if !desktop.is_empty() {
            grid(ui, &desktop, From::Elsewhere, names, todo);
        } else {
            quiet(ui, t!("palettes-none-yet"));
        }
    }

    /// The palette's buttons, on the right: beside the palette's name when they fit there (their
    /// width last frame, kept under `id`), else on a row of their own.
    fn palette_buttons(&mut self, ui: &mut egui::Ui, todo: &mut Vec<Do>, n: usize, id: egui::Id) {
        let shown = ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if widgets::text_button(ui, t!("palette-new"), false, SMALL).on_hover_text(t!("tip-palette-new")).clicked() {
                todo.push(Do::NewPaletteWith(self.color));
            }
            if self.chosen < n {
                if widgets::text_button(ui, t!("palette-delete"), false, SMALL).clicked() {
                    self.confirm_delete = true;
                }
                if widgets::text_button(ui, t!("palette-rename"), false, SMALL).clicked() {
                    self.renaming = Some(self.palettes[self.chosen].name.clone());
                }
                if widgets::text_button(ui, t!("palette-add"), false, SMALL).on_hover_text(t!("tip-palette-add")).clicked() {
                    todo.push(Do::AddTo(self.chosen, self.color));
                }
            }
            ui.min_rect().width()
        });
        if ui.data(|d| d.get_temp::<f32>(id)) != Some(shown.inner) {
            ui.data_mut(|d| d.insert_temp(id, shown.inner));
            ui.ctx().request_repaint();
        }
    }

    /// The desktop's own colors (the ones the wallpaper made, under Rivet Shell).
    fn desktop_colors(&self) -> Vec<Rgb> {
        let Some(p) = self.look.palette() else { return Vec::new() };
        let mut out: Vec<Rgb> = Vec::new();
        for c in [p.accent, p.secondary, p.tertiary, p.destructive, p.accent_fg, p.window_bg, p.view_bg, p.headerbar_bg, p.sidebar_bg, p.popover_bg, p.window_fg, p.view_fg].into_iter().flatten() {
            let c = rgb(c);
            if !out.contains(&c) {
                out.push(c);
            }
        }
        out
    }

    /// The questions over the window: clear the history, delete the palette, or its new name.
    fn questions(&mut self, ctx: &egui::Context) {
        if self.confirm_clear {
            let title = t!("clear-title", count = self.history.len());
            match dialog::confirm(ctx, "rivet-color-clear", &Question::danger(&title, t!("history-clear"))) {
                Some(Answer::Yes) => {
                    self.history.clear();
                    if self.live() {
                        store::save_history(&[]);
                    }
                    self.confirm_clear = false;
                }
                Some(Answer::No) => self.confirm_clear = false,
                None => {}
            }
        }
        if self.confirm_delete {
            let Some(name) = self.palettes.get(self.chosen).map(|p| p.name.clone()) else {
                self.confirm_delete = false;
                return;
            };
            let title = t!("delete-title", name = name.as_str());
            match dialog::confirm(ctx, "rivet-color-delete", &Question::danger(&title, t!("delete-button")).line(t!("delete-line"))) {
                Some(Answer::Yes) => {
                    if self.live() {
                        self.palettes[self.chosen].delete();
                    }
                    self.palettes.remove(self.chosen);
                    self.chosen = 0;
                    self.confirm_delete = false;
                }
                Some(Answer::No) => self.confirm_delete = false,
                None => {}
            }
        }
        if let Some(mut name) = self.renaming.take() {
            match dialog::ask(ctx, "rivet-color-rename", &Question::new(t!("rename-title"), t!("palette-rename")), &mut name, t!("rename-hint")) {
                Some(Answer::Yes) => {
                    let live = self.live();
                    let failed = match self.palettes.get_mut(self.chosen) {
                        Some(p) if live => p.rename(name.trim()).err(),
                        Some(p) => {
                            p.name = name.trim().to_string();
                            None
                        }
                        None => None,
                    };
                    if let Some(e) = failed {
                        self.say(ctx, t!("said-cant-rename", error = e.to_string()), true);
                    }
                }
                Some(Answer::No) => {}
                None => self.renaming = Some(name),
            }
        }
    }

    fn act(&mut self, ctx: &egui::Context, todo: Vec<Do>) {
        for d in todo {
            match d {
                Do::Show(c) => self.show(c),
                Do::Copy(c) => self.copy(ctx, c),
                Do::AddTo(i, c) => {
                    if let Some(p) = self.palettes.get_mut(i) {
                        if p.colors.iter().any(|(x, _)| *x == c) {
                            let name = p.name.clone();
                            self.say(ctx, t!("said-already", code = c.hex(), palette = name.as_str()), false);
                            continue;
                        }
                        p.colors.push((c, String::new()));
                        let saved = if self.shot.is_some() { Ok(()) } else { p.save() };
                        let name = p.name.clone();
                        match saved {
                            Ok(()) => self.say(ctx, t!("said-added", code = c.hex(), palette = name.as_str()), false),
                            Err(e) => self.say(ctx, t!("said-cant-save", palette = name.as_str(), error = e.to_string()), true),
                        }
                    }
                }
                Do::NewPaletteWith(c) => {
                    let mut p = Palette { name: store::new_name(&self.palettes), colors: vec![(c, String::new())], path: PathBuf::new() };
                    if self.live()
                        && let Err(e) = p.save()
                    {
                        self.say(ctx, t!("said-cant-save-new", error = e.to_string()), true);
                        continue;
                    }
                    let name = p.name.clone();
                    self.palettes.push(p);
                    self.palettes.sort_by_key(|p| p.name.to_lowercase());
                    self.chosen = self.palettes.iter().position(|p| p.name == name).unwrap_or(0);
                    self.renaming = Some(name);
                }
                Do::Forget(c) => {
                    self.history.retain(|x| *x != c);
                    if self.live() {
                        store::save_history(&self.history);
                    }
                }
                Do::RemoveFrom(i, at) => {
                    let live = self.live();
                    if let Some(p) = self.palettes.get_mut(i)
                        && at < p.colors.len()
                    {
                        p.colors.remove(at);
                        if live {
                            let _ = p.save();
                        }
                    }
                }
            }
        }
    }

    /// The status bar: what just happened, or else how many colors and palettes are kept.
    fn bottom_bar(&mut self, ui: &mut egui::Ui) {
        if !self.lines.is_empty() {
            let _ = self.lines.panel(ui, "color-status");
            return;
        }
        let v = ui.visuals().clone();
        let text = t!("status-kept", colors = self.history.len(), palettes = self.palettes.len());
        egui::Panel::bottom("color-status").show_separator_line(true).frame(egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin { left: 12, right: 12, top: 3, bottom: 4 })).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.set_min_height(24.0);
                ui.label(egui::RichText::new(text).size(12.5 * rivet_look::fonts::scale()).color(v.weak_text_color()));
            });
        });
    }
}

/// Look at the history file and the palettes folder once a second on a thread, and wake the
/// window only when one of them changed since `seen` (their times as the window read them);
/// stops when the window is gone.
fn watch_files(changed: Arc<AtomicBool>, mut seen: (Option<SystemTime>, Option<SystemTime>), ctx: egui::Context) {
    std::thread::spawn(move || {
        let look = || (store::changed(&store::history_path()), store::changed(&store::palettes_dir()));
        while Arc::strong_count(&changed) > 1 {
            std::thread::sleep(std::time::Duration::from_secs(1));
            let now = look();
            if now != seen {
                seen = now;
                changed.store(true, Ordering::Relaxed);
                ctx.request_repaint();
            }
        }
    });
}

/// A section's heading; in Retro a tag, `i` choosing its color and tilt.
fn heading(ui: &mut egui::Ui, text: &str, i: usize) {
    if rivet_look::style::retro(ui.ctx()) {
        rivet_look::ink::tag_heading(ui, text, 13.0, rivet_look::style::drawn(ui.ctx()).bold(i), i);
    } else {
        ui.label(egui::RichText::new(text).strong().size(14.0 * rivet_look::fonts::scale()));
    }
    ui.add_space(2.0);
}

/// The edge of a swatch or chip: faint, or in Retro an ink outline.
fn edge(v: &egui::Visuals, retro: bool) -> Stroke {
    if retro { Stroke::new(1.5, retro_line(v)) } else { Stroke::new(1.0, palette::mix(v.panel_fill, v.text_color(), 0.15)) }
}

fn quiet(ui: &mut egui::Ui, text: &str) {
    ui.label(egui::RichText::new(text).size(12.5 * rivet_look::fonts::scale()).color(ui.visuals().weak_text_color()));
}

/// A slider drawn as the colors it runs through, with a ring where it is.
fn gradient(ui: &mut egui::Ui, name: &str, value: &mut f32, whole: f32, at: impl Fn(f32) -> Rgb) -> bool {
    let v = ui.visuals().clone();
    ui.label(egui::RichText::new(name).size(12.0 * rivet_look::fonts::scale()).color(v.weak_text_color()));
    let w = ui.available_width();
    let (r, resp) = ui.allocate_exact_size(Vec2::new(w, 18.0), Sense::click_and_drag());
    let bar = r.shrink2(Vec2::new(8.0, 2.0));
    let mut mesh = egui::Mesh::default();
    const STEPS: usize = 36;
    for i in 0..=STEPS {
        let t = i as f32 / STEPS as f32;
        let x = bar.left() + bar.width() * t;
        let c = c32(at(t));
        mesh.colored_vertex(Pos2::new(x, bar.top()), c);
        mesh.colored_vertex(Pos2::new(x, bar.bottom()), c);
        if i > 0 {
            let k = (i * 2) as u32;
            mesh.add_triangle(k - 2, k - 1, k);
            mesh.add_triangle(k - 1, k, k + 1);
        }
    }
    ui.painter().add(mesh);
    let retro = rivet_look::style::retro(ui.ctx());
    let outline = if retro { Stroke::new(1.5, retro_line(&v)) } else { Stroke::new(1.0, palette::mix(v.panel_fill, v.text_color(), 0.2)) };
    ui.painter().rect_stroke(bar, r_xs(), outline, egui::StrokeKind::Outside);
    let mut changed = false;
    if (resp.dragged() || resp.clicked())
        && let Some(p) = resp.interact_pointer_pos()
    {
        *value = ((p.x - bar.left()) / bar.width()).clamp(0.0, 1.0) * whole;
        changed = true;
    }
    let step = whole / 100.0;
    let (focused, id) = (resp.has_focus(), resp.id);
    let nudge = ui.input(|i| {
        let keys = focused as i32 * (i.key_pressed(Key::ArrowRight) as i32 + i.key_pressed(Key::ArrowUp) as i32 - i.key_pressed(Key::ArrowLeft) as i32 - i.key_pressed(Key::ArrowDown) as i32);
        keys + i.num_accesskit_action_requests(id, Action::Increment) as i32 - i.num_accesskit_action_requests(id, Action::Decrement) as i32
    });
    if nudge != 0 {
        *value = (*value + step * nudge as f32).clamp(0.0, whole);
        changed = true;
    }
    let shown = if whole > 1.0 { t!("slider-degrees", n = value.round() as i64) } else { t!("slider-percent", n = (*value * 100.0).round() as i64) };
    ui.ctx().accesskit_node_builder(resp.id, |n| {
        n.set_role(Role::Slider);
        n.set_label(name);
        n.set_numeric_value((*value / step).round() as f64);
        n.set_min_numeric_value(0.0);
        n.set_max_numeric_value(100.0);
        n.set_numeric_value_step(1.0);
        n.set_value(shown);
        n.add_action(Action::Increment);
        n.add_action(Action::Decrement);
    });
    let t = *value / whole;
    let c = Pos2::new(bar.left() + bar.width() * t, bar.center().y);
    ui.painter().circle(c, 8.0, c32(at(t)), Stroke::new(2.0, Color32::WHITE));
    ui.painter().circle_stroke(c, 9.5, if retro { Stroke::new(1.5, retro_line(&v)) } else { Stroke::new(1.0, Color32::from_black_alpha(140)) });
    ui.add_space(2.0);
    changed
}

/// One swatch: a rounded square of the color, which shows its code on hover.
fn swatch(ui: &mut egui::Ui, c: Rgb, size: Vec2, marked: bool) -> egui::Response {
    let v = ui.visuals().clone();
    let (r, resp) = ui.allocate_exact_size(size, Sense::click());
    let resp = resp.role(Role::Button, c.hex());
    let lift = if resp.hovered() { -2.0 } else { 0.0 };
    let retro = rivet_look::style::retro(ui.ctx());
    if retro {
        // Retro: a hard shadow that stays put, so a hovered swatch lifts off it.
        ui.painter().rect_filled(r.translate(Vec2::splat(SHADOW)), r_button(), retro_ink(&v));
    }
    let r = r.translate(Vec2::new(0.0, lift));
    ui.painter().rect(r, if retro { r_button() } else { r_sm() }, c32(c), edge(&v, retro), egui::StrokeKind::Inside);
    if marked {
        ui.painter().circle_filled(r.center(), 3.5, c32(c.ink()));
    }
    resp.on_hover_text(c.hex()).on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// What a swatch's click and right-click menu ask for.
fn menu(resp: egui::Response, c: Rgb, from: From, at: usize, palettes: &[String], todo: &mut Vec<Do>) {
    if resp.clicked() {
        todo.push(Do::Show(c));
    }
    rivet_menu::context(&resp, |m| {
        if m.item(t!("copy"), "", true) {
            todo.push(Do::Copy(c));
        }
        m.menu(t!("menu-add-to-palette"), |m| {
            for (i, name) in palettes.iter().enumerate() {
                if from != From::Palette(i) && m.item(name, "", true) {
                    todo.push(Do::AddTo(i, c));
                }
            }
            if m.item(t!("palette-new"), "", true) {
                todo.push(Do::NewPaletteWith(c));
            }
        });
        match from {
            From::History => {
                if m.item(t!("menu-remove-from-history"), "", true) {
                    todo.push(Do::Forget(c));
                }
            }
            From::Palette(i) => {
                if m.item(t!("menu-remove-from-palette"), "", true) {
                    todo.push(Do::RemoveFrom(i, at));
                }
            }
            From::Elsewhere => {}
        }
    });
}

/// The width swatches can share: in Retro the last one leaves room for its hard shadow.
fn room(ui: &egui::Ui) -> f32 {
    ui.available_width() - if rivet_look::style::retro(ui.ctx()) { SHADOW } else { 0.0 }
}

/// Swatches `w` wide in one row; `mark` is the one with a dot (the color itself).
fn row(ui: &mut egui::Ui, colors: &[Rgb], mark: Option<usize>, w: f32, from: From, palettes: &[String], todo: &mut Vec<Do>) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = GAP;
        for (i, c) in colors.iter().enumerate() {
            let resp = swatch(ui, *c, Vec2::new(w, ROW_H), mark == Some(i));
            menu(resp, *c, from, i, palettes, todo);
        }
    });
}

/// Small swatches that wrap onto more lines.
fn grid(ui: &mut egui::Ui, colors: &[Rgb], from: From, palettes: &[String], todo: &mut Vec<Do>) {
    ui.horizontal_wrapped(|ui| {
        ui.set_max_width(room(ui));
        ui.spacing_mut().item_spacing = Vec2::splat(GAP);
        for (i, c) in colors.iter().enumerate() {
            let resp = swatch(ui, *c, Vec2::splat(SQUARE), false);
            menu(resp, *c, from, i, palettes, todo);
        }
    });
}

/// Made-up history and palettes, for screenshots.
fn demo() -> (Vec<Rgb>, Vec<Palette>, Format) {
    let hex = |s: &[&str]| s.iter().filter_map(|h| parse(h)).collect::<Vec<_>>();
    let history = hex(&["#d53f8c", "#0084b8", "#3ecf9a", "#fff270", "#24121b", "#e07aab", "#40a3ca", "#f7eef3", "#ff7a59", "#7c5cff", "#1f8f66", "#992f64", "#9ad7ef", "#e9dee5"]); // check-app: allow (the sample colors)
    let pal = |name: &str, colors: &[&str]| Palette { name: name.into(), colors: hex(colors).into_iter().map(|c| (c, String::new())).collect(), path: PathBuf::new() };
    let palettes = vec![pal("Rivet website", &["#d53f8c", "#e07aab", "#f4b7d2", "#0084b8", "#40a3ca", "#9ad7ef", "#fff270", "#3ecf9a", "#24121b", "#f7eef3"]), pal("Sunset", &["#ff7a59", "#ffb347", "#ffd56b", "#c86b98", "#5b3a70"])]; // check-app: allow (the sample colors)
    (history, palettes, Format::Hex)
}

impl eframe::App for ColorApp {
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        if let Some(shot) = &self.shot {
            raw.focused = true;
            rivet_kit::scripted_click("RIVET_COLOR", shot.frames(), raw);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let choice = self.s.look.choice();
        self.look.set_fonts(&ctx, "", "", "");
        self.look.set_style(self.s.look.style);
        self.look.frame(&ctx, &choice, self.live());
        if self.live() {
            rivet_look::crash::show_unseen(&ctx, &crate::CRASH);
        }
        let appmenu = self.appmenu.clone();
        appmenu.frame(&ctx, |m| self.menus(m, &ctx));
        self.poll(&ctx);
        self.shortcuts(&ctx);
        let v = ctx.global_style().visuals.clone();
        let bar = |top: i8, bottom: i8| egui::Frame::new().fill(v.panel_fill).inner_margin(egui::Margin { left: 14, right: 14, top, bottom });
        let placement = self.appmenu.placement(self.s.show_menubar);
        if placement == Placement::Bar {
            let menubar = egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin::symmetric(6, 2));
            egui::Panel::top("color-menubar").show_separator_line(false).frame(menubar).show(ui, |ui| {
                egui::MenuBar::new().ui(ui, |ui| self.menus(&mut Menus::draw(ui), &ctx));
            });
        }
        toolbar::panel("color-top", v.panel_fill).show(ui, |ui| self.top_bar(ui, placement == Placement::Hamburger));
        self.bottom_bar(ui);
        egui::Panel::left("color-detail").show_separator_line(false).resizable(false).exact_size(rivet_look::sidebar::TREE_WIDTH).frame(bar(6, 6)).show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt("detail").show(ui, |ui| self.detail(ui));
        });
        let (outer, inner) = toolbar::inset(&v, toolbar::Around { left: true, right: false, bottom: true });
        let mut todo = Vec::new();
        egui::CentralPanel::no_frame().frame(outer).show(ui, |ui| {
            inner.inner_margin(egui::Margin::same(16)).show(ui, |ui| {
                ui.set_min_size(ui.available_size());
                ui.visuals_mut().panel_fill = v.extreme_bg_color;
                egui::ScrollArea::vertical().id_salt("related").show(ui, |ui| self.related(ui, &mut todo));
            });
        });
        self.act(&ctx, todo);
        self.questions(&ctx);
        self.prefs_window(&ctx);
        self.quick_actions(&ctx);
        if let Some(shot) = self.shot.as_mut() {
            shot.step(&ctx);
        }
    }
}
