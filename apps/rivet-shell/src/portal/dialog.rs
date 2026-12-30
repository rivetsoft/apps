//! `rivet-shell portal-dialog`: one portal question in a window of its own. The question comes
//! on standard input as a line of JSON (`ask.rs`), with later lines changing it (new apps to
//! choose from); the answer goes to standard output as a line of JSON, and the window closes.
//! Closing the window any other way is No.
//!
//! `--screenshot FILE` draws a sample question in memory instead (`RIVET_PORTAL_SAMPLE`:
//! access, apps, account, launcher or print), for checks and the docs.

use std::collections::HashMap;
use std::io::{BufRead, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::mpsc::{Receiver, channel};

use eframe::egui::{self, Align, Color32, Key, Layout, RichText, Vec2};
use rivet_i18n::t;
use rivet_look::icons::IconTheme;
use rivet_look::live::LiveLook;
use rivet_look::theme::{r_button, r_md};
use serde_json::{Value as Json, json};

use crate::config::Settings;

/// One app to choose from.
struct Choice {
    id: String,
    name: String,
    icon: String,
}

fn choice(id: &str) -> Choice {
    match rivet_xdg::launch::window_app(id) {
        Some(a) => Choice { id: id.to_string(), name: a.name, icon: a.icon },
        None => Choice { id: id.to_string(), name: pretty(id), icon: id.to_string() },
    }
}

/// "org.mozilla.firefox" as a name to show when it has no desktop entry: "Firefox".
fn pretty(app_id: &str) -> String {
    let last = app_id.rsplit('.').next().unwrap_or(app_id);
    let mut c = last.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

/// The asking app's name and icon: its desktop entry's, else made from its id, else none (an
/// app outside a sandbox may not say who it is), and the question words it without a name.
pub fn asker_of(app_id: &str) -> (String, String) {
    asker(app_id)
}

fn asker(app_id: &str) -> (String, String) {
    if app_id.is_empty() {
        return (String::new(), String::new());
    }
    let c = choice(app_id);
    (c.name, c.icon)
}

struct Dialog {
    q: Json,
    kind: String,
    look: LiveLook,
    s: Settings,
    icons: IconTheme,
    shot: Option<rivet_kit::Shot>,
    updates: Option<Receiver<Json>>,
    answered: bool,
    app_name: String,
    app_icon: String,
    /// Access: each choice's value by its id.
    picks: HashMap<String, String>,
    /// AppChooser: the apps, and the one chosen.
    apps: Vec<Choice>,
    chosen: Option<usize>,
    /// AppChooser: the chosen app becomes the default for this kind of file or link (Settings'
    /// Default apps shows it then).
    always: bool,
    /// DynamicLauncher: the name, and the icon's picture.
    name: String,
    picture: Option<egui::ColorImage>,
    picture_tex: Option<egui::TextureHandle>,
    /// Print: the job, the queues (name, title), and the pages as typed.
    job: super::print::Job,
    printers: Vec<(String, String)>,
    some_pages: bool,
    pages: String,
}

impl Dialog {
    fn new(q: Json, shot: Option<PathBuf>, updates: Option<Receiver<Json>>) -> Dialog {
        let kind = q["kind"].as_str().unwrap_or_default().to_string();
        let (app_name, app_icon) = asker(q["app"].as_str().unwrap_or_default());
        let s = Settings::load();
        let icons = crate::ui::icon_theme(&s);
        let picks = q["choices"].as_array().filter(|_| kind == "access").map(|cs| cs.iter().filter_map(|c| Some((c["id"].as_str()?.to_string(), c["initial"].as_str().unwrap_or_default().to_string()))).collect()).unwrap_or_default();
        let mut d = Dialog {
            kind,
            look: LiveLook::new(),
            s,
            icons,
            shot: shot.map(rivet_kit::Shot::new),
            updates,
            answered: false,
            app_name,
            app_icon,
            picks,
            apps: Vec::new(),
            chosen: None,
            always: false,
            name: q["name"].as_str().unwrap_or_default().to_string(),
            picture: picture(&q),
            picture_tex: None,
            job: super::print::Job::from_json(&q["job"], &super::print::Job::from_settings(|_| None, "")),
            printers: q["printers"].as_array().map(|a| a.iter().filter_map(|p| Some((p["name"].as_str()?.to_string(), p["title"].as_str().unwrap_or_default().to_string()))).collect()).unwrap_or_default(),
            some_pages: false,
            pages: String::new(),
            q,
        };
        if let Some(p) = d.job.pages.clone() {
            d.some_pages = true;
            d.pages = p.replace(',', ", ");
        }
        if d.kind == "apps" {
            d.set_choices(d.q["choices"].clone());
        }
        d
    }

    fn set_choices(&mut self, ids: Json) {
        let was = self.chosen.and_then(|i| self.apps.get(i)).map(|c| c.id.clone()).or_else(|| self.q["last"].as_str().map(str::to_string));
        self.apps = ids.as_array().map(|a| a.iter().filter_map(Json::as_str).map(choice).collect()).unwrap_or_default();
        self.chosen = was.and_then(|w| self.apps.iter().position(|c| c.id == w)).or(if self.apps.is_empty() { None } else { Some(0) });
    }

    fn title(&self) -> String {
        let q = &self.q;
        match self.kind.as_str() {
            "access" => q["title"].as_str().unwrap_or_default().to_string(),
            "apps" => match q["file"].as_str().filter(|f| !f.is_empty()) {
                Some(f) => t!("portal-open-file", file = f).to_string(),
                None if q["uri"].as_str().is_some_and(|u| !u.starts_with("file:")) => t!("portal-open-link").to_string(),
                None => t!("portal-open-with").to_string(),
            },
            "account" if self.app_name.is_empty() => t!("portal-share-details-unnamed").to_string(),
            "account" => t!("portal-share-details", app = self.app_name.as_str()).to_string(),
            "launcher" => t!("portal-add-launcher", name = self.name.trim()).to_string(),
            "print" => match q["title"].as_str().filter(|t| !t.trim().is_empty()) {
                Some(t) => t!("portal-print-named", title = t).to_string(),
                None => t!("portal-print-title").to_string(),
            },
            _ => String::new(),
        }
    }

    fn line(&self) -> String {
        let q = &self.q;
        match self.kind.as_str() {
            "access" => q["line"].as_str().unwrap_or_default().to_string(),
            "apps" => t!("portal-choose-app").to_string(),
            "account" => q["reason"].as_str().map(str::to_string).unwrap_or_else(|| t!("portal-share-details-line").to_string()),
            "launcher" => match q["target"].as_str().filter(|_| q["web"].as_bool() == Some(true)) {
                Some(target) => t!("portal-launcher-web", target = target).to_string(),
                None if self.app_name.is_empty() => t!("portal-launcher-unnamed").to_string(),
                None => t!("portal-launcher-app", app = self.app_name.as_str()).to_string(),
            },
            _ => String::new(),
        }
    }

    /// The action's words, and whether it can be taken yet.
    fn yes(&self) -> (String, bool) {
        match self.kind.as_str() {
            "access" => (self.q["grant"].as_str().map(str::to_string).unwrap_or_else(|| t!("portal-allow").to_string()), true),
            "apps" => (t!("portal-open").to_string(), self.chosen.is_some()),
            "account" => (t!("portal-share").to_string(), true),
            "launcher" => (t!("portal-add").to_string(), !self.name.trim().is_empty()),
            "print" => (t!("portal-print").to_string(), !self.printers.is_empty() && (!self.some_pages || super::print::tidy_pages(&self.pages).is_some())),
            _ => (String::new(), false),
        }
    }

    fn no(&self) -> String {
        match self.kind.as_str() {
            "access" => self.q["deny"].as_str().map(str::to_string).unwrap_or_else(|| t!("portal-deny").to_string()),
            _ => rivet_look::dialog::cancel().to_string(),
        }
    }

    fn answer(&mut self, ctx: &egui::Context, yes: bool) {
        if self.answered {
            return;
        }
        self.answered = true;
        let a = self.reply(yes);
        if self.shot.is_none() {
            let mut out = std::io::stdout().lock();
            let _ = writeln!(out, "{a}");
            let _ = out.flush();
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    /// The answer, as the portal reads it.
    fn reply(&self, yes: bool) -> Json {
        let mut a = json!({ "answer": if yes { "yes" } else { "no" } });
        if yes {
            match self.kind.as_str() {
                "access" => a["choices"] = json!(self.picks),
                "apps" => {
                    a["choice"] = json!(self.chosen.and_then(|i| self.apps.get(i)).map(|c| c.id.clone()));
                    a["always"] = json!(self.always);
                }
                "launcher" => a["name"] = json!(self.name.trim()),
                "print" => {
                    let mut job = self.job.clone();
                    job.pages = if self.some_pages { super::print::tidy_pages(&self.pages) } else { None };
                    a["job"] = job.to_json();
                }
                _ => {}
            }
        }
        a
    }

    fn header(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let px = (40.0 * ctx.pixels_per_point()).round() as u32;
        let named = self.q["icon"].as_str().filter(|i| !i.is_empty()).map(str::to_string);
        let icon = match &named {
            Some(n) => self.icons.texture(&ctx, &[n.as_str()], px),
            None if !self.app_icon.is_empty() => self.icons.app_texture(&ctx, &[self.app_icon.as_str(), "application-x-executable"], px),
            None => self.icons.app_texture(&ctx, &["application-x-executable"], px),
        };
        let (title, line) = (self.title(), self.line());
        let v = ui.visuals().clone();
        ui.horizontal_top(|ui| {
            if let Some(t) = icon {
                ui.add(egui::Image::new(&t).fit_to_exact_size(Vec2::splat(40.0)));
                ui.add_space(12.0);
            }
            ui.vertical(|ui| {
                ui.add(egui::Label::new(RichText::new(title).heading().color(v.strong_text_color())).wrap());
                if !line.is_empty() {
                    ui.add_space(4.0);
                    ui.add(egui::Label::new(RichText::new(line).font(rivet_look::fonts::ui_font(13.5)).color(v.weak_text_color())).wrap());
                }
            });
        });
    }

    fn body(&mut self, ui: &mut egui::Ui) {
        match self.kind.as_str() {
            "access" => self.access_body(ui),
            "apps" => self.apps_body(ui),
            "account" => self.account_body(ui),
            "launcher" => self.launcher_body(ui),
            "print" => self.print_body(ui),
            _ => {}
        }
    }

    fn access_body(&mut self, ui: &mut egui::Ui) {
        if let Some(body) = self.q["body"].as_str().filter(|b| !b.is_empty()) {
            ui.add(egui::Label::new(body).wrap());
            ui.add_space(10.0);
        }
        let choices = self.q["choices"].as_array().cloned().unwrap_or_default();
        for c in &choices {
            let (Some(id), label) = (c["id"].as_str(), c["label"].as_str().unwrap_or_default()) else { continue };
            let options: Vec<(String, String)> = c["options"].as_array().map(|o| o.iter().filter_map(|p| Some((p[0].as_str()?.to_string(), p[1].as_str()?.to_string()))).collect()).unwrap_or_default();
            let value = self.picks.entry(id.to_string()).or_default();
            if options.is_empty() {
                let mut on = value == "true";
                if ui.checkbox(&mut on, label).changed() {
                    *value = on.to_string();
                }
            } else {
                ui.horizontal(|ui| {
                    ui.label(label);
                    let shown = options.iter().find(|(o, _)| o == value).map(|(_, l)| l.clone()).unwrap_or_default();
                    egui::ComboBox::from_id_salt(("portal-choice", id)).selected_text(shown).show_ui(ui, |ui| {
                        for (o, l) in &options {
                            ui.selectable_value(value, o.clone(), l);
                        }
                    });
                });
            }
            ui.add_space(4.0);
        }
    }

    fn apps_body(&mut self, ui: &mut egui::Ui) {
        if self.apps.is_empty() {
            ui.add_space(8.0);
            ui.label(RichText::new(t!("portal-no-apps")).color(ui.visuals().weak_text_color()));
            return;
        }
        let ctx = ui.ctx().clone();
        let px = (32.0 * ctx.pixels_per_point()).round() as u32;
        let mut open = false;
        let kind = self.q["type"].as_str().filter(|t| !t.is_empty()).map(|t| t.starts_with("x-scheme-handler/"));
        let height = ui.available_height() - if kind.is_some() { 34.0 } else { 0.0 };
        egui::ScrollArea::vertical().max_height(height).auto_shrink([false, true]).show(ui, |ui| {
            for i in 0..self.apps.len() {
                let icon = self.icons.app_texture(&ctx, &[self.apps[i].icon.as_str(), "application-x-executable"], px);
                let selected = self.chosen == Some(i);
                let (rect, r) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 44.0), egui::Sense::click());
                let v = ui.visuals().clone();
                let mut fg = v.text_color();
                if selected {
                    fg = rivet_look::theme::paint_selected(ui.painter(), rect, r_md(), &v, v.panel_fill, false);
                } else if r.hovered() {
                    ui.painter().rect_filled(rect, r_md(), v.widgets.hovered.weak_bg_fill);
                }
                if let Some(t) = icon {
                    let at = egui::Rect::from_center_size(egui::pos2(rect.left() + 26.0, rect.center().y), Vec2::splat(32.0));
                    ui.painter().image(t.id(), at, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
                }
                ui.painter().text(egui::pos2(rect.left() + 52.0, rect.center().y), egui::Align2::LEFT_CENTER, &self.apps[i].name, rivet_look::fonts::ui_font(14.0), fg);
                let r = r.on_hover_cursor(egui::CursorIcon::PointingHand);
                if r.clicked() {
                    self.chosen = Some(i);
                }
                if r.double_clicked() {
                    open = true;
                }
            }
        });
        if let Some(link) = kind {
            ui.add_space(8.0);
            ui.checkbox(&mut self.always, if link { t!("portal-always-links") } else { t!("portal-always-files") });
        }
        if ui.input(|i| i.key_pressed(Key::ArrowDown)) {
            self.chosen = Some(self.chosen.map_or(0, |c| (c + 1).min(self.apps.len() - 1)));
        }
        if ui.input(|i| i.key_pressed(Key::ArrowUp)) {
            self.chosen = Some(self.chosen.map_or(0, |c| c.saturating_sub(1)));
        }
        if open {
            self.answer(&ctx, true);
        }
    }

    fn account_body(&mut self, ui: &mut egui::Ui) {
        let accent = self.look.accent(&self.s.choice());
        let name = self.q["name"].as_str().unwrap_or_default().to_string();
        let id = self.q["id"].as_str().unwrap_or_default().to_string();
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(56.0), egui::Sense::hover());
            crate::user::draw(ui, rect.center(), 56.0, &name, accent);
            ui.add_space(10.0);
            ui.vertical(|ui| {
                ui.add_space(8.0);
                ui.label(RichText::new(&name).strong());
                ui.label(RichText::new(&id).color(ui.visuals().weak_text_color()));
            });
        });
    }

    fn launcher_body(&mut self, ui: &mut egui::Ui) {
        if self.picture_tex.is_none()
            && let Some(img) = self.picture.take()
        {
            self.picture_tex = Some(ui.ctx().load_texture("portal-launcher-icon", img, egui::TextureOptions::LINEAR));
        }
        let editable = self.q["editable"].as_bool().unwrap_or(true);
        ui.horizontal(|ui| {
            if let Some(t) = &self.picture_tex {
                ui.add(egui::Image::new(t).fit_to_exact_size(Vec2::splat(48.0)));
                ui.add_space(10.0);
            }
            ui.vertical(|ui| {
                ui.label(t!("portal-launcher-name"));
                ui.add_enabled(editable, egui::TextEdit::singleline(&mut self.name).desired_width(f32::INFINITY)).accessible_name(t!("portal-launcher-name"));
            });
        });
    }
}

impl Dialog {
    fn print_body(&mut self, ui: &mut egui::Ui) {
        use super::print::{PAPERS, Sides};
        if self.printers.is_empty() {
            ui.label(RichText::new(t!("portal-print-no-printers")).color(ui.visuals().weak_text_color()));
            return;
        }
        let paper_name = |n: &str| PAPERS.iter().find(|(p, ..)| *p == n).map(|(_, c, ..)| c.to_string()).unwrap_or_default();
        egui::Grid::new("portal-print").num_columns(2).spacing(Vec2::new(16.0, 10.0)).min_col_width(96.0).show(ui, |ui| {
            ui.label(t!("portal-print-printer"));
            let shown = self.printers.iter().find(|(n, _)| *n == self.job.printer).map(|(n, t)| if t.is_empty() { n.clone() } else { t.clone() }).unwrap_or_default();
            egui::ComboBox::from_id_salt("portal-printer").width(260.0).selected_text(shown).show_ui(ui, |ui| {
                for (n, t) in &self.printers {
                    ui.selectable_value(&mut self.job.printer, n.clone(), if t.is_empty() { n } else { t });
                }
            });
            ui.end_row();

            ui.label(t!("portal-print-copies"));
            ui.add(egui::DragValue::new(&mut self.job.copies).range(1..=999));
            ui.end_row();

            ui.label(t!("portal-print-pages"));
            ui.horizontal(|ui| {
                rivet_look::widgets::segmented(ui, &mut self.some_pages, &[(false, t!("portal-print-all")), (true, t!("portal-print-some"))]);
                if self.some_pages {
                    let bad = !self.pages.trim().is_empty() && super::print::tidy_pages(&self.pages).is_none();
                    let r = ui.add(egui::TextEdit::singleline(&mut self.pages).hint_text("1-3, 5").desired_width(96.0)).accessible_name(t!("portal-print-pages"));
                    if bad {
                        ui.painter().rect_stroke(r.rect, r_md(), egui::Stroke::new(1.5, rivet_look::theme::status(ui.ctx()).danger), egui::StrokeKind::Outside);
                    }
                }
            });
            ui.end_row();

            ui.label(t!("portal-print-paper"));
            egui::ComboBox::from_id_salt("portal-paper").width(160.0).selected_text(paper_name(&self.job.paper)).show_ui(ui, |ui| {
                for (n, c, ..) in PAPERS {
                    ui.selectable_value(&mut self.job.paper, n.to_string(), *c);
                }
            });
            ui.end_row();

            ui.label(t!("portal-print-orientation"));
            rivet_look::widgets::segmented(ui, &mut self.job.landscape, &[(false, t!("portal-print-portrait")), (true, t!("portal-print-landscape"))]);
            ui.end_row();

            ui.label(t!("portal-print-color"));
            rivet_look::widgets::segmented(ui, &mut self.job.color, &[(true, t!("portal-print-in-color")), (false, t!("portal-print-black-and-white"))]);
            ui.end_row();

            ui.label(t!("portal-print-two-sided"));
            let sides = [(Sides::One, t!("portal-print-one-sided")), (Sides::LongEdge, t!("portal-print-long-edge")), (Sides::ShortEdge, t!("portal-print-short-edge"))];
            let shown = sides.iter().find(|(s, _)| *s == self.job.sides).map(|(_, l)| *l).unwrap_or_default();
            egui::ComboBox::from_id_salt("portal-sides").width(160.0).selected_text(shown).show_ui(ui, |ui| {
                for (s, l) in sides {
                    ui.selectable_value(&mut self.job.sides, s, l);
                }
            });
            ui.end_row();
        });
    }
}

/// The launcher's icon as a picture, from the bytes the app sent: PNG or JPEG, else SVG.
fn picture(q: &Json) -> Option<egui::ColorImage> {
    use base64::Engine as _;
    let bytes = base64::engine::general_purpose::STANDARD.decode(q["picture"].as_str()?).ok()?;
    if let Ok(img) = image::load_from_memory(&bytes) {
        let img = img.thumbnail(128, 128).to_rgba8();
        return Some(egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw()));
    }
    rivet_look::icons::render_svg(&bytes, 128)
}

/// The action button: filled with the accent.
fn primary(ui: &mut egui::Ui, text: &str) -> egui::Response {
    use egui::class::HasClasses as _;
    let accent = ui.visuals().selection.bg_fill;
    ui.add(egui::Button::new(RichText::new(text).color(rivet_look::theme::on(accent))).fill(accent).corner_radius(r_button()).with_class(rivet_look::theme::PRIMARY))
}

impl eframe::App for Dialog {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let live = self.shot.is_none();
        self.look.set_fonts(&ctx, &self.s.font, "", "");
        self.s.set_surfaces(&mut self.look);
        self.look.frame(&ctx, &self.s.choice(), live);
        if let Some(rx) = &self.updates {
            let mut latest = None;
            while let Ok(u) = rx.try_recv() {
                latest = Some(u);
            }
            if let Some(u) = latest {
                self.set_choices(u["choices"].clone());
            }
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }
        let (yes, ready) = self.yes();
        let no = self.no();
        let v = ui.visuals().clone();
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin::same(24))).show(ui, |ui| {
            ui.with_layout(Layout::bottom_up(Align::Max), |ui| {
                let mut said = None;
                ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 34.0), Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().button_padding = Vec2::new(16.0, 7.0);
                    if ui.add_enabled_ui(ready, |ui| primary(ui, &yes)).inner.clicked() {
                        said = Some(true);
                    }
                    if ui.add(egui::Button::new(&no).corner_radius(r_button())).clicked() {
                        said = Some(false);
                    }
                });
                ui.add_space(18.0);
                ui.with_layout(Layout::top_down(Align::Min), |ui| {
                    self.header(ui);
                    ui.add_space(16.0);
                    self.body(ui);
                });
                if let Some(y) = said {
                    self.answer(&ctx, y);
                }
            });
        });
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.answer(&ctx, false);
        } else if ready && rivet_look::widgets::return_default(&ctx) {
            self.answer(&ctx, true);
        }
        if let Some(shot) = &mut self.shot {
            shot.step(&ctx);
        }
    }
}

/// How big each question's window is.
fn size(q: &Json) -> [f32; 2] {
    match q["kind"].as_str().unwrap_or_default() {
        "apps" => [440.0, 480.0],
        "access" => [480.0, 240.0 + 36.0 * q["choices"].as_array().map_or(0, Vec::len) as f32 + if q["body"].as_str().is_some_and(|b| !b.is_empty()) { 48.0 } else { 0.0 }],
        "account" => [440.0, 260.0],
        "launcher" => [460.0, 280.0],
        "print" => [520.0, 430.0],
        _ => [440.0, 260.0],
    }
}

/// A question to draw for checks and the docs.
fn sample(kind: &str) -> Json {
    use base64::Engine as _;
    match kind {
        "apps" => json!({ "kind": "apps", "app": "org.mozilla.firefox", "choices": ["rivet-longshot", "rivet-reader", "rivet-edit", "rivet-files"], "last": "rivet-longshot", "type": "image/jpeg", "file": "harbor.jpg" }),
        "print" => {
            let job = super::print::Job { printer: "Office".into(), copies: 2, pages: None, paper: "na_letter".into(), landscape: false, color: true, sides: super::print::Sides::LongEdge };
            json!({ "kind": "print", "app": "org.mozilla.firefox", "title": "Trip report.pdf", "printers": [{ "name": "Office", "title": "Office Laser" }, { "name": "Photo", "title": "Photo Printer" }], "job": job.to_json() })
        }
        "account" => json!({ "kind": "account", "app": "org.mozilla.firefox", "reason": "To show who's signed in on this computer.", "id": "sam", "name": "Sam Rivera" }),
        "launcher" => json!({ "kind": "launcher", "app": "org.mozilla.firefox", "name": "Rivetsoft", "web": true, "target": "https://rivetsoft.github.io", "editable": true, "picture": base64::engine::general_purpose::STANDARD.encode(crate::settings_app::ICON.modern) }),
        _ => {
            // What xdg-desktop-portal itself asks before an app's first screenshot without a
            // chooser. It keeps the answer in its permission store, so it asks once.
            json!({ "kind": "access", "app": "org.mozilla.firefox", "title": "Allow Firefox to take screenshots?", "line": "Firefox wants to be able to take screenshots at any time.", "body": "", "grant": null, "deny": null, "icon": null, "choices": [] })
        }
    }
}

pub fn run(screenshot: Option<PathBuf>) -> ExitCode {
    if let Some(path) = screenshot {
        rivet_xdg::crash::NO_WRITE.store(true, std::sync::atomic::Ordering::Relaxed);
        let q = sample(&std::env::var("RIVET_PORTAL_SAMPLE").unwrap_or_default());
        rivet_kit::headless::run(size(&q), move |_| Box::new(Dialog::new(q, Some(path), None)));
        return ExitCode::SUCCESS;
    }
    let stdin = std::io::stdin();
    let mut first = String::new();
    if stdin.lock().read_line(&mut first).is_err() {
        return ExitCode::FAILURE;
    }
    let Ok(q) = serde_json::from_str::<Json>(&first) else {
        eprintln!("rivet-shell portal-dialog: no question on standard input");
        return ExitCode::FAILURE;
    };
    // Checks with no screen (utilities/lib/portal-check.sh): answer at once, as a press of the
    // action (yes) or of the other button (no) would, with nothing changed.
    if let Ok(said) = std::env::var("RIVET_PORTAL_ANSWER") {
        println!("{}", Dialog::new(q, None, None).reply(said == "yes"));
        return ExitCode::SUCCESS;
    }
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            if let Ok(v) = serde_json::from_str::<Json>(&line)
                && tx.send(v).is_err()
            {
                return;
            }
        }
    });
    rivet_xdg::crash::install(crate::CRASH);
    let title = Dialog::new(q.clone(), None, None).title();
    let viewport = egui::ViewportBuilder::default().with_title(title).with_app_id("rivet-shell-portal").with_inner_size(size(&q)).with_resizable(false);
    let options = eframe::NativeOptions { viewport, persist_window: false, ..Default::default() };
    rivet_kit::gui_libs::require();
    match eframe::run_native("Rivet Shell Portal", options, Box::new(move |_| Ok(Box::new(Dialog::new(q, None, Some(rx)))))) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("rivet-shell portal-dialog: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_app_without_an_entry_is_named_from_its_id() {
        assert_eq!(pretty("org.mozilla.firefox"), "Firefox");
        assert_eq!(pretty("gimp"), "Gimp");
    }

    #[test]
    fn the_answer_says_what_was_chosen() {
        let apps = Dialog::new(sample("apps"), None, None);
        assert_eq!(apps.reply(true)["choice"], "rivet-longshot");
        assert_eq!(apps.reply(true)["always"], false);
        assert_eq!(apps.reply(false), json!({ "answer": "no" }));
        let mut asked = sample("access");
        asked["choices"] = json!([{ "id": "size", "label": "Size", "options": [["s", "Small"], ["l", "Large"]], "initial": "l" }]);
        assert_eq!(Dialog::new(asked, None, None).reply(true)["choices"]["size"], "l");
        assert_eq!(Dialog::new(sample("launcher"), None, None).reply(true)["name"], "Rivetsoft");
        let mut print = Dialog::new(sample("print"), None, None);
        assert_eq!(print.reply(true)["job"]["copies"], 2);
        (print.some_pages, print.pages) = (true, "4-2".into());
        assert!(!print.yes().1);
        print.pages = "2-4".into();
        assert_eq!(print.reply(true)["job"]["pages"], "2-4");
    }

    #[test]
    fn every_sample_has_a_title_and_an_action() {
        for kind in ["access", "apps", "account", "launcher", "print"] {
            let d = Dialog::new(sample(kind), None, None);
            assert!(!d.title().is_empty(), "{kind}");
            assert!(!d.yes().0.is_empty(), "{kind}");
            assert_eq!(d.reply(true)["answer"], "yes");
        }
    }
}
