//! The window, drawn the way Rivet Mail and Rivet Notes are: a toolbar, the roster in the
//! sidebar, the room or the task board in the middle, a status bar, and in-app windows for
//! Add a Rivet, Archive and Preferences.

use std::path::PathBuf;

use eframe::egui::{self, Align2, Color32, Pos2, Rect, RichText, Sense, Stroke, TextureHandle, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::fonts::ui_font;
use rivet_look::icons::IconTheme;
use rivet_look::live::{Choice, LiveLook};
use rivet_look::palette::mix;
use rivet_look::theme::{self, Mode, paint_tex, r_button, r_md};
use rivet_look::{ink, toolbar, windows};

use crate::engine::{Desk, NewRivet, PERSON, Rivet, Task, TaskState};
use crate::face::Faces;
use crate::prefs::{Page, Prefs};
use crate::settings::{self, Settings};

pub const ICON_SVG: &str = include_str!("../data/riveting.svg");

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum View {
    Room,
    Tasks,
}

/// Add a Rivet while it's open.
pub struct Draft {
    name: String,
    title: String,
    soul: String,
    model: String,
    error: String,
    win: windows::WinState,
}

impl Draft {
    fn new() -> Draft {
        Draft { name: String::new(), title: String::new(), soul: String::new(), model: String::new(), error: String::new(), win: windows::WinState::new(81, Vec2::new(460.0, 250.0)) }
    }
}

pub struct App {
    pub(crate) settings: Settings,
    pub(crate) look: LiveLook,
    pub(crate) icons: IconTheme,
    pub(crate) faces: Faces,
    pub(crate) app_icon: Option<TextureHandle>,
    pub(crate) selected: Option<String>,
    view: View,
    add: Option<Draft>,
    pub(crate) archive: Option<(String, windows::WinState)>,
    pub(crate) prefs: Option<Prefs>,
    pub(crate) note: Option<String>,
    shot: Option<rivet_kit::Shot>,
    pub(crate) checking: bool,
}

impl App {
    pub fn new(_cc: &eframe::CreationContext, screenshot: Option<PathBuf>) -> App {
        let checking = screenshot.is_some();
        if checking {
            settings::NO_SAVE.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        let hook = |name: &str| std::env::var(name).ok().filter(|_| checking);
        let mut settings = if checking { Settings::default() } else { Settings::load() };
        // Test hook: RIVET_RIVETING_VIEW=room|tasks|empty|add|archive|prefs picks the scene.
        let scene = hook("RIVET_RIVETING_VIEW").unwrap_or_else(|| "room".into());
        if checking {
            // Test hook: RIVET_RIVETING_THEME=light|dark (dark by default), with the app's own
            // colors, so a render doesn't follow this computer's desktop.
            settings.follow_desktop_colors = false;
            settings.theme = if hook("RIVET_RIVETING_THEME").as_deref() == Some("light") { Mode::Light } else { Mode::Dark };
            settings.desk = if scene == "empty" { Desk::empty() } else { Desk::sample() };
        }
        // Test hook: RIVET_RIVETING_SELECT=ID selects that Rivet (the first one otherwise).
        let selected = hook("RIVET_RIVETING_SELECT").filter(|id| settings.desk.visible().any(|r| &r.id == id)).or_else(|| settings.desk.visible().next().map(|r| r.id.clone()));
        let mut app = App {
            settings,
            look: LiveLook::new(),
            icons: IconTheme::new("hicolor"),
            faces: Faces::default(),
            app_icon: None,
            selected,
            view: if scene == "tasks" { View::Tasks } else { View::Room },
            add: (scene == "add").then(Draft::new),
            archive: None,
            prefs: None,
            note: None,
            shot: screenshot.map(rivet_kit::Shot::new),
            checking,
        };
        if scene == "archive" {
            app.archive = app.selected.clone().map(|id| (id, windows::WinState::new(82, Vec2::new(400.0, 160.0))));
        }
        if scene == "prefs" {
            // Test hook: RIVET_RIVETING_PREFS=rivet|look|about opens that page.
            app.open_prefs(Page::from_name(&hook("RIVET_RIVETING_PREFS").unwrap_or_default()));
        }
        app
    }

    fn choice(&self) -> Choice {
        Choice { mode: self.settings.theme, accent: self.settings.accent, follow_desktop_colors: self.settings.follow_desktop_colors, text_size: self.settings.text_size }
    }

    pub(crate) fn save(&mut self) {
        if let Err(e) = self.settings.save() {
            self.note = Some(e);
        }
    }

    pub(crate) fn selected_rivet(&self) -> Option<&Rivet> {
        self.selected.as_ref().and_then(|id| self.settings.desk.visible().find(|r| &r.id == id))
    }

    pub(crate) fn icon(&mut self, ctx: &egui::Context, name: &str) -> Option<TextureHandle> {
        self.icons.symbolic(ctx, name, 32)
    }

    pub(crate) fn app_icon(&mut self, ctx: &egui::Context) -> Option<TextureHandle> {
        if self.app_icon.is_none() {
            let px = (96.0 * ctx.pixels_per_point()) as u32;
            self.app_icon = rivet_look::icons::render_svg(ICON_SVG.as_bytes(), px).map(|img| ctx.load_texture("riveting-icon", img, egui::TextureOptions::LINEAR));
        }
        self.app_icon.clone()
    }

    fn ask_archive(&mut self, id: String) {
        self.archive = Some((id, windows::WinState::new(82, Vec2::new(400.0, 160.0))));
    }

    fn keys(&mut self, ctx: &egui::Context) {
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::Comma)) {
            self.open_prefs(Page::Rivet);
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::N)) {
            self.add = Some(Draft::new());
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let c = self.choice();
        self.look.set_fonts(&ctx, "", "", "");
        self.look.set_style(self.settings.style);
        self.look.frame(&ctx, &c, !self.checking);
        self.keys(&ctx);
        let v = ctx.global_style().visuals.clone();
        let side_fill = mix(v.window_fill, v.panel_fill, 0.6);
        egui::Panel::top("riveting-toolbar").show_separator_line(false).frame(egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin { left: 12, right: 12, top: 10, bottom: 8 })).show(ui, |ui| self.toolbar(ui));
        egui::Panel::bottom("riveting-status").show_separator_line(false).frame(egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin { left: toolbar::SIDE_PAD, right: toolbar::SIDE_PAD, top: 5, bottom: 6 })).show(ui, |ui| self.status_bar(ui));
        egui::Panel::left("riveting-roster").show_separator_line(false).resizable(false).exact_size(250.0).frame(egui::Frame::NONE.fill(side_fill).inner_margin(egui::Margin { left: 10, right: 10, top: 12, bottom: 10 })).show(ui, |ui| self.roster(ui, side_fill));
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(v.extreme_bg_color).inner_margin(egui::Margin { left: 22, right: 22, top: 16, bottom: 12 })).show(ui, |ui| match self.view {
            View::Room => self.room(ui),
            View::Tasks => self.board(ui),
        });
        self.add_window(&ctx);
        self.archive_window(&ctx);
        self.prefs_window(&ctx);
        if let Some(shot) = self.shot.as_mut() {
            shot.step(&ctx);
        }
    }
}

fn corner(modern: u8) -> u8 {
    if theme::retro() { r_button() } else { modern }
}

impl App {
    fn tool(&mut self, ui: &mut egui::Ui, icon: &str, fallback: &str, tip: &str, enabled: bool, selected: bool) -> bool {
        let tex = self.icon(ui.ctx(), icon);
        toolbar::icon_button(ui, tex.as_ref(), fallback, tip, enabled, selected, true, toolbar::BUTTON).clicked()
    }

    fn toolbar(&mut self, ui: &mut egui::Ui) {
        let v = ui.visuals().clone();
        let picked = self.selected_rivet().cloned();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            toolbar::menu_button(ui, "Menu", |ui| {
                if ui.add(egui::Button::new("Add a Rivet…").shortcut_text("Ctrl+N")).clicked() {
                    self.add = Some(Draft::new());
                    ui.close();
                }
                ui.separator();
                if ui.add(egui::Button::new("Preferences…").shortcut_text("Ctrl+,")).clicked() {
                    self.open_prefs(Page::Rivet);
                    ui.close();
                }
                if ui.button("About Riveting").clicked() {
                    self.open_prefs(Page::About);
                    ui.close();
                }
            });
            if self.tool(ui, "list-add-symbolic", "+", "Add a Rivet (Ctrl+N)", true, false) {
                self.add = Some(Draft::new());
            }
            ui.add_space(toolbar::GROUP_GAP + 6.0);
            let room = &self.settings.desk.room.name;
            let title = if room.is_empty() { "Room".to_string() } else { room.clone() };
            ui.label(RichText::new(title).font(ui_font(18.0)).color(v.strong_text_color()));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.spacing_mut().button_padding = Vec2::new(10.0, 5.0);
                // The two views, as one row of choices, the way Rivet Calendar shows its views.
                for (view, label) in [(View::Tasks, "Tasks"), (View::Room, "Room")] {
                    if ui.selectable_label(self.view == view, label).role(Role::Tab, label).selected(self.view == view).clicked() {
                        self.view = view;
                    }
                }
                ui.add_space(toolbar::GROUP_GAP + 6.0);
                ui.spacing_mut().item_spacing.x = 2.0;
                let Some(r) = picked else { return };
                if self.tool(ui, "preferences-system-symbolic", "⚙", &format!("Preferences for {} (Ctrl+,)", r.name), true, false) {
                    self.open_prefs(Page::Rivet);
                }
                if self.tool(ui, "mail-archive-symbolic", "⬇", &format!("Archive {}…", r.name), true, false) {
                    self.ask_archive(r.id.clone());
                }
                let tip = if r.lead { format!("{} leads the room", r.name) } else { format!("Make {} the Lead", r.name) };
                if self.tool(ui, "starred-symbolic", "★", &tip, true, r.lead) && !r.lead && self.settings.desk.make_lead(&r.id) {
                    self.save();
                }
            });
        });
    }

    fn status_bar(&mut self, ui: &mut egui::Ui) {
        let v = ui.visuals().clone();
        ui.horizontal(|ui| {
            let n = self.settings.desk.visible().count();
            let mut text = match n {
                0 => "No Rivets".to_string(),
                1 => "1 Rivet".to_string(),
                n => format!("{n} Rivets"),
            };
            if let Some(l) = self.settings.desk.lead() {
                text.push_str(&format!(", {} leads", l.name));
            }
            if self.view == View::Tasks {
                let open = self.settings.desk.tasks.iter().filter(|t| t.state != TaskState::Done).count();
                text.push_str(&format!(". {open} of {} tasks open", self.settings.desk.tasks.len()));
            }
            ui.label(RichText::new(text).size(12.0).color(v.weak_text_color()));
            if let Some(note) = self.note.clone() {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(egui::Label::new(RichText::new(&note).size(12.0).color(theme::status(ui.ctx()).danger)).sense(Sense::click())).on_hover_text("Click to dismiss").role(Role::Button, format!("{note}. Dismiss")).clicked() {
                        self.note = None;
                    }
                });
            }
        });
    }

    fn roster(&mut self, ui: &mut egui::Ui, side_fill: Color32) {
        let v = ui.visuals().clone();
        if theme::retro() {
            ink::tag_heading(ui, "Rivets", 12.0, rivet_look::style::drawn(ui.ctx()).bold(0), 0);
        } else {
            ui.label(RichText::new("Rivets").size(12.0).color(v.weak_text_color()).strong());
        }
        ui.add_space(6.0);
        let ids: Vec<String> = self.settings.desk.visible().map(|r| r.id.clone()).collect();
        if ids.is_empty() {
            ui.add(egui::Label::new(RichText::new("No Rivets yet. Add one to fill the room.").size(12.5).color(v.weak_text_color())).wrap());
            ui.add_space(8.0);
            if ui.button("Add a Rivet").clicked() {
                self.add = Some(Draft::new());
            }
            return;
        }
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            for id in ids {
                self.row(ui, &id, side_fill);
            }
        });
    }

    fn row(&mut self, ui: &mut egui::Ui, id: &str, side_fill: Color32) {
        let Some(rivet) = self.settings.desk.rivets.iter().find(|r| r.id == id).cloned() else { return };
        let v = ui.visuals().clone();
        let selected = self.selected.as_deref() == Some(id);
        let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 48.0), Sense::click());
        let p = ui.painter_at(r.expand(4.0));
        let fg = if selected {
            theme::paint_selected(&p, r, corner(r_md()), &v, side_fill, false)
        } else {
            if resp.hovered() {
                p.rect_filled(r, corner(r_md()), v.widgets.hovered.weak_bg_fill);
            }
            v.text_color()
        };
        self.faces.small(ui, Rect::from_min_size(r.min + Vec2::new(7.0, 7.0), Vec2::splat(34.0)), rivet.face.color);
        let x = r.left() + 52.0;
        let mut name_right = r.right() - 8.0;
        if rivet.lead {
            let star = self.icon(ui.ctx(), "starred-symbolic");
            let gold = theme::status(ui.ctx()).warning;
            let lead_r = Rect::from_center_size(Pos2::new(r.right() - 16.0, r.top() + 15.0), Vec2::splat(14.0));
            match star {
                Some(t) => paint_tex(&p, &t, lead_r, gold),
                None => {
                    p.text(lead_r.center(), Align2::CENTER_CENTER, "★", ui_font(12.0), gold);
                }
            }
            name_right = lead_r.left() - 4.0;
        }
        let name = p.layout(rivet.name.clone(), ui_font(14.0), fg, f32::INFINITY);
        let name_w = name.size().x.min(name_right - x);
        p.with_clip_rect(Rect::from_min_max(Pos2::new(x, r.top()), Pos2::new(x + name_w, r.bottom()))).galley(Pos2::new(x, r.top() + 6.0), name, fg);
        let sub = if rivet.lead { format!("{}, lead", rivet.title) } else { rivet.title.clone() };
        p.text(Pos2::new(x, r.top() + 27.0), Align2::LEFT_TOP, sub, ui_font(12.0), if selected { fg.gamma_multiply(0.75) } else { v.weak_text_color() });
        let label = if rivet.lead { format!("{}, {}, the lead", rivet.name, rivet.title) } else { format!("{}, {}", rivet.name, rivet.title) };
        let resp = resp.role(egui::accesskit::Role::ListItem, label).selected(selected);
        if resp.clicked() {
            self.selected = Some(id.to_string());
        }
        resp.context_menu(|ui| {
            if ui.button("Preferences…").clicked() {
                self.selected = Some(id.to_string());
                self.open_prefs(Page::Rivet);
                ui.close();
            }
            if ui.add_enabled(!rivet.lead, egui::Button::new("Make Lead")).clicked() {
                self.settings.desk.make_lead(id);
                self.save();
                ui.close();
            }
            ui.separator();
            if ui.button("Archive…").clicked() {
                self.ask_archive(id.to_string());
                ui.close();
            }
        });
    }

    fn empty(ui: &mut egui::Ui, text: &str) {
        ui.add_space(40.0);
        ui.vertical_centered(|ui| {
            ui.add(egui::Label::new(RichText::new(text).size(14.0).color(ui.visuals().weak_text_color())).wrap());
        });
    }

    fn room(&mut self, ui: &mut egui::Ui) {
        if self.settings.desk.visible().next().is_none() && self.settings.desk.room.lines.is_empty() {
            Self::empty(ui, "No Rivets yet. Add one, and the room fills as they talk.");
            return;
        }
        if self.settings.desk.room.lines.is_empty() {
            Self::empty(ui, "Nothing here yet. Name a Rivet with @, or write @everyone and the lead will split it.");
            return;
        }
        let lines = self.settings.desk.room.lines.clone();
        let person = self.icon(ui.ctx(), "avatar-default-symbolic");
        egui::ScrollArea::vertical().id_salt("room").auto_shrink([false, false]).show(ui, |ui| {
            ui.set_max_width(760.0);
            for (i, line) in lines.iter().enumerate() {
                let rivet = self.settings.desk.by_name(&line.speaker).cloned();
                let follows = i > 0 && lines[i - 1].speaker == line.speaker;
                ui.add_space(if follows { 2.0 } else { 14.0 });
                ui.horizontal_top(|ui| {
                    let (face, _) = ui.allocate_exact_size(Vec2::new(40.0, if follows { 4.0 } else { 40.0 }), Sense::hover());
                    if !follows {
                        let fr = Rect::from_min_size(face.min, Vec2::splat(36.0));
                        match &rivet {
                            Some(r) => self.faces.small(ui, fr, r.face.color),
                            None => person_face(ui, fr, person.as_ref()),
                        }
                    }
                    ui.add_space(8.0);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 3.0;
                        if !follows {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(&line.speaker).font(ui_font(14.0)).color(ui.visuals().strong_text_color()));
                                let what = match &rivet {
                                    Some(r) if r.lead => format!("{}, lead", r.title),
                                    Some(r) if r.archived => format!("{}, archived", r.title),
                                    Some(r) => r.title.clone(),
                                    None if line.speaker == PERSON => "You".into(),
                                    None => String::new(),
                                };
                                ui.label(RichText::new(what).size(12.0).color(ui.visuals().weak_text_color()));
                            });
                        }
                        ui.add(egui::Label::new(RichText::new(&line.text).font(ui_font(14.0))).wrap());
                    });
                });
            }
            ui.add_space(12.0);
        });
    }

    fn board(&mut self, ui: &mut egui::Ui) {
        let tasks = self.settings.desk.tasks.clone();
        if tasks.is_empty() && self.settings.desk.visible().next().is_none() {
            Self::empty(ui, "No tasks yet. Add a Rivet, and the work it takes on shows here.");
            return;
        }
        let gap = 16.0;
        let cols = TaskState::ALL.len() as f32;
        let w = ((ui.available_width() - gap * (cols - 1.0)) / cols).max(150.0);
        let retro = theme::retro();
        egui::ScrollArea::both().id_salt("board").auto_shrink([false, false]).show(ui, |ui| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (i, state) in TaskState::ALL.into_iter().enumerate() {
                    let here: Vec<&Task> = tasks.iter().filter(|t| t.state == state).collect();
                    ui.vertical(|ui| {
                        ui.set_width(w);
                        ui.spacing_mut().item_spacing.y = 10.0;
                        ui.horizontal(|ui| {
                            if retro {
                                let fill = if state == TaskState::NeedsYou { theme::status(ui.ctx()).warning } else { rivet_look::style::drawn(ui.ctx()).bold(i) };
                                ink::tag_heading(ui, state.label(), 12.0, fill, i);
                            } else {
                                ui.label(RichText::new(state.label()).font(ui_font(14.0)).color(ui.visuals().strong_text_color()));
                            }
                            ui.label(RichText::new(here.len().to_string()).size(12.0).color(ui.visuals().weak_text_color()));
                        });
                        if here.is_empty() {
                            ui.label(RichText::new("No tasks here.").size(12.5).color(ui.visuals().weak_text_color()));
                        }
                        for t in here {
                            self.card(ui, t, w);
                        }
                    });
                }
            });
        });
    }

    /// One task: its title, and the Rivet doing it with that Rivet's face. A sticker in Retro.
    fn card(&mut self, ui: &mut egui::Ui, t: &Task, w: f32) {
        let v = ui.visuals().clone();
        let retro = theme::retro();
        let pad = 12.0;
        let title = ui.painter().layout(t.title.clone(), ui_font(14.0), v.strong_text_color(), w - 2.0 * pad);
        let h = pad + title.size().y + 10.0 + 22.0 + pad;
        let (r, resp) = ui.allocate_exact_size(Vec2::new(w - if retro { 4.0 } else { 0.0 }, h), Sense::hover());
        let p = ui.painter();
        let fill = mix(v.window_fill, v.extreme_bg_color, 0.25);
        if retro {
            ink::sticker(p, r, &ink::Sticker { fill, ink: theme::retro_line(&v), shadow: theme::retro_ink(&v), radius: r_button() as f32, tilt: 0.0, lift: 3.0, line: 1.5 });
        } else {
            p.rect(r, r_md(), fill, v.widgets.noninteractive.bg_stroke, egui::StrokeKind::Inside);
        }
        if t.state == TaskState::NeedsYou {
            let warn = theme::status(ui.ctx()).warning;
            p.line_segment([Pos2::new(r.left() + 1.5, r.top() + 8.0), Pos2::new(r.left() + 1.5, r.bottom() - 8.0)], Stroke::new(3.0, warn));
        }
        p.galley(r.min + Vec2::splat(pad), title, v.strong_text_color());
        let row_y = r.bottom() - pad - 22.0;
        match self.settings.desk.by_name(&t.rivet).map(|x| x.face.color) {
            Some(c) => self.faces.small(ui, Rect::from_min_size(Pos2::new(r.left() + pad, row_y), Vec2::splat(22.0)), c),
            None => person_face(ui, Rect::from_min_size(Pos2::new(r.left() + pad, row_y), Vec2::splat(22.0)), None),
        }
        ui.painter().text(Pos2::new(r.left() + pad + 30.0, row_y + 11.0), Align2::LEFT_CENTER, &t.rivet, ui_font(12.5), v.text_color());
        resp.role(egui::accesskit::Role::ListItem, format!("{}, {}, {}", t.title, t.rivet, t.state.label()));
    }

    fn add_window(&mut self, ctx: &egui::Context) {
        let Some(mut d) = self.add.take() else { return };
        let chrome = windows::Chrome { title: "Add a Rivet".into(), icon: self.icon(ctx, "list-add-symbolic"), close: self.icon(ctx, "window-close-symbolic"), flush: false };
        let accent = ctx.global_style().visuals.selection.bg_fill;
        let mut submit = false;
        let mut cancel = false;
        let mut win = std::mem::replace(&mut d.win, windows::WinState::new(0, Vec2::ZERO));
        let shown = windows::show(ctx, &mut win, &chrome, ctx.content_rect().shrink(16.0), Vec2::new(420.0, 230.0), |ui| {
            let weak = ui.visuals().weak_text_color();
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 10.0);
            egui::Grid::new("add-rivet").num_columns(2).spacing([14.0, 10.0]).show(ui, |ui| {
                for (label, text, hint) in [("Name", &mut d.name, "What you call this Rivet"), ("Title", &mut d.title, "What this Rivet does")] {
                    ui.label(label);
                    ui.add(egui::TextEdit::singleline(text).hint_text(hint).desired_width(300.0)).accessible_name(label);
                    ui.end_row();
                }
                ui.label("Soul");
                ui.add(egui::TextEdit::multiline(&mut d.soul).hint_text("How this Rivet thinks and talks").desired_rows(3).desired_width(300.0)).accessible_name("Soul");
                ui.end_row();
                ui.label("Model");
                ui.add(egui::TextEdit::singleline(&mut d.model).hint_text("The engine's default").desired_width(300.0)).accessible_name("Model");
                ui.end_row();
            });
            ui.add(egui::Label::new(RichText::new("The face is a pose from the mascot set, picked for this Rivet.").small().color(weak)).wrap());
            if !d.error.is_empty() {
                ui.label(RichText::new(&d.error).color(theme::status(ui.ctx()).danger));
            }
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 30.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let add = egui::Button::new(RichText::new("Add Rivet").color(theme::StatusColors::on(accent))).fill(accent);
                if ui.add(add).clicked() {
                    submit = true;
                }
                if ui.button("Cancel").clicked() {
                    cancel = true;
                }
            });
        });
        d.win = win;
        if submit {
            match self.settings.desk.add(NewRivet { name: d.name.clone(), title: d.title.clone(), soul: d.soul.clone(), model: d.model.clone() }) {
                Ok(id) => {
                    self.selected = Some(id);
                    self.save();
                    return;
                }
                Err(e) => d.error = e,
            }
        }
        if shown.open && !cancel {
            self.add = Some(d);
        }
    }

    fn archive_window(&mut self, ctx: &egui::Context) {
        let Some((id, mut win)) = self.archive.take() else { return };
        let Some(name) = self.settings.desk.rivets.iter().find(|r| r.id == id && !r.archived).map(|r| r.name.clone()) else { return };
        let chrome = windows::Chrome { title: format!("Archive {name}?"), icon: None, close: self.icon(ctx, "window-close-symbolic"), flush: false };
        let mut go = false;
        let mut keep = false;
        let shown = windows::show(ctx, &mut win, &chrome, ctx.content_rect().shrink(16.0), Vec2::new(360.0, 140.0), |ui| {
            ui.add(egui::Label::new(format!("{name} leaves the sidebar. The room keeps the lines.")).wrap());
            ui.add_space(12.0);
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 30.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if rivet_look::widgets::danger_button(ui, "Archive").clicked() {
                    go = true;
                }
                if ui.button("Keep").clicked() {
                    keep = true;
                }
            });
        });
        if go {
            if self.settings.desk.archive(&id) {
                if self.selected.as_deref() == Some(id.as_str()) {
                    self.selected = self.settings.desk.visible().next().map(|r| r.id.clone());
                }
                self.save();
            }
            return;
        }
        if shown.open && !keep {
            self.archive = Some((id, win));
        }
    }
}

/// The person's own place in the room: no mascot face, the plain person symbol.
fn person_face(ui: &egui::Ui, r: Rect, icon: Option<&TextureHandle>) {
    let v = ui.visuals();
    let p = ui.painter();
    let fill = v.selection.bg_fill;
    if theme::retro() {
        ink::sticker(p, r, &ink::Sticker { fill, ink: theme::retro_line(v), shadow: theme::retro_ink(v), radius: r_button() as f32, tilt: 0.0, lift: 2.0, line: 1.5 });
    } else {
        p.rect_filled(r, theme::r_sm(), fill);
    }
    let on = theme::StatusColors::on(fill);
    match icon {
        Some(t) => paint_tex(p, t, r.shrink(r.width() * 0.25), on),
        None => {
            p.text(r.center(), Align2::CENTER_CENTER, PERSON.chars().next().unwrap_or('R').to_string(), ui_font(r.height() * 0.45), on);
        }
    }
}
