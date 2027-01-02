//! The Plugins view: every plugin for Rivet Notes, Edit and Files, the ones here and the ones
//! in the plugin list, with Install, Update, Remove and each one's switch. It works through
//! rivet-install's plugins, the same as `rivet-tui plugin`, and the switch is the same one each
//! app's Preferences, Plugins turns.

use std::sync::mpsc::{Receiver, channel};

use eframe::egui::{self, RichText};
use rivet_i18n::t;
use rivet_install::plugins::{self, Plugin};
use rivet_install::rivet_ext::store::Listing;
use rivet_look::theme::r_button;
use rivet_look::widgets;

/// What was looked at: the plugins, and why the list couldn't be read, when it couldn't.
type Looked = (Vec<Plugin>, Option<String>);

/// What a click asks for.
enum Do {
    Install(Box<Listing>),
    Remove(String, String),
    Turn(String, bool),
}

pub struct PluginsPage {
    rows: Option<Looked>,
    rx: Option<Receiver<Looked>>,
    /// The plugin being installed, updated or removed, and the answer to come.
    busy: Option<(String, Receiver<Result<String, String>>)>,
    /// The last thing done, or why it failed (true).
    note: Option<(String, bool)>,
    /// For screenshots: made-up plugins, and nothing changes.
    sample: bool,
}

/// An app's name from its id, for the tags under a plugin.
fn app_name(id: &str) -> &'static str {
    match id {
        "notes" => "Notes", // check-app: allow
        "edit" => "Edit",   // check-app: allow
        "files" => "Files", // check-app: allow
        _ => "",
    }
}

impl PluginsPage {
    pub fn new() -> PluginsPage {
        PluginsPage { rows: None, rx: None, busy: None, note: None, sample: false }
    }

    pub fn sample() -> PluginsPage {
        PluginsPage { rows: Some((plugins::sample(), None)), sample: true, ..PluginsPage::new() }
    }

    /// Looks again: what's installed at once, the list on a thread.
    fn look(&mut self, ctx: &egui::Context) {
        if self.sample || self.rx.is_some() {
            return;
        }
        if self.rows.is_none() {
            self.rows = Some((plugins::look(None), None));
        }
        let (tx, rx) = channel();
        let c = ctx.clone();
        std::thread::spawn(move || {
            let looked = match plugins::fetch() {
                Ok(list) => (plugins::look(Some(&list)), None),
                Err(e) => (plugins::look(None), Some(e)),
            };
            let _ = tx.send(looked);
            c.request_repaint();
        });
        self.rx = Some(rx);
    }

    fn start(&mut self, ctx: &egui::Context, d: Do) {
        if self.sample {
            return;
        }
        let (tx, rx) = channel();
        let c = ctx.clone();
        let id = match &d {
            Do::Install(l) => l.id.clone(),
            Do::Remove(id, _) | Do::Turn(id, _) => id.clone(),
        };
        let was = self.rows.as_ref().and_then(|(rows, _)| rows.iter().find(|p| p.id == id)).and_then(|p| p.installed.as_ref()).map(|m| m.version.clone());
        std::thread::spawn(move || {
            let r = match d {
                Do::Install(l) => plugins::install(&l).map(|m| match was {
                    Some(_) => t!("plugin-updated", name = m.name.as_str(), version = m.version.as_str()),
                    None if plugins::is_on(&m.id) => t!("plugin-installed-on", name = m.name.as_str()),
                    None => t!("plugin-installed", name = m.name.as_str()),
                }),
                Do::Remove(id, name) => plugins::remove(&id).map(|()| t!("plugin-removed", name = name.as_str())),
                Do::Turn(id, on) => plugins::set_on(&id, on).map(|()| String::new()),
            };
            let _ = tx.send(r);
            c.request_repaint();
        });
        self.busy = Some((id, rx));
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        if let Some(rx) = &self.rx
            && let Ok(looked) = rx.try_recv()
        {
            self.rows = Some(looked);
            self.rx = None;
        }
        if let Some((_, rx)) = &self.busy
            && let Ok(r) = rx.try_recv()
        {
            self.busy = None;
            self.note = match r {
                Ok(s) if s.is_empty() => None,
                Ok(s) => Some((s, false)),
                Err(e) => Some((e, true)),
            };
            self.rows = Some((plugins::look(self.rows.as_ref().map(|(rows, _)| rows.iter().filter_map(|p| p.listing.clone()).collect::<Vec<_>>()).as_deref()), self.rows.as_ref().and_then(|(_, e)| e.clone())));
        }
        if self.rows.is_none() {
            self.look(&ctx);
        }
        let v = ui.visuals().clone();
        let status = rivet_look::theme::status(&ctx);
        let Some((rows, error)) = self.rows.clone() else { return };
        let busy = self.busy.as_ref().map(|(id, _)| id.clone());
        let mut todo: Option<Do> = None;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let w = ui.available_width().min(680.0);
            let pad = ((ui.available_width() - w) / 2.0).max(0.0);
            ui.horizontal_top(|ui| {
                ui.add_space(pad);
                ui.vertical(|ui| {
                    ui.set_width(w);
                    ui.add_space(12.0);
                    ui.label(RichText::new(t!("plugins-lead")).color(v.weak_text_color()));
                    if let Some(e) = &error {
                        ui.add_space(6.0);
                        ui.label(RichText::new(e).color(status.warning));
                    } else if self.rx.is_some() {
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            widgets::spinner(ui);
                            ui.label(RichText::new(t!("plugins-looking")).color(v.weak_text_color()));
                        });
                    }
                    if let Some((note, bad)) = &self.note {
                        ui.add_space(6.0);
                        ui.label(RichText::new(note).color(if *bad { status.danger } else { status.success }));
                    }
                    let here: Vec<&Plugin> = rows.iter().filter(|p| p.installed.is_some()).collect();
                    let listed: Vec<&Plugin> = rows.iter().filter(|p| p.installable()).collect();
                    ui.add_space(12.0);
                    rivet_look::prefs::card(ui, t!("plugins-here"), |ui| {
                        if here.is_empty() {
                            ui.label(RichText::new(t!("plugins-none-here")).color(v.weak_text_color()));
                        }
                        for (i, p) in here.iter().enumerate() {
                            if i > 0 {
                                ui.add_space(12.0);
                            }
                            if let Some(d) = row(ui, p, busy.as_deref() == Some(p.id.as_str())) {
                                todo = Some(d);
                            }
                        }
                    });
                    ui.add_space(12.0);
                    rivet_look::prefs::card(ui, t!("plugins-in-list"), |ui| {
                        if listed.is_empty() {
                            let none = if error.is_some() || self.rx.is_some() { t!("plugins-list-unread") } else { t!("plugins-all-here") };
                            ui.label(RichText::new(none).color(v.weak_text_color()));
                        }
                        for (i, p) in listed.iter().enumerate() {
                            if i > 0 {
                                ui.add_space(12.0);
                            }
                            if let Some(d) = row(ui, p, busy.as_deref() == Some(p.id.as_str())) {
                                todo = Some(d);
                            }
                        }
                    });
                    ui.add_space(8.0);
                    ui.label(RichText::new(t!("plugins-foot")).small().color(v.weak_text_color()));
                    ui.add_space(16.0);
                });
            });
        });
        if let Some(d) = todo {
            self.note = None;
            if let Do::Turn(id, on) = &d
                && let Some((rows, _)) = self.rows.as_mut()
                && let Some(p) = rows.iter_mut().find(|p| &p.id == id)
            {
                p.on = *on;
            }
            self.start(&ctx, d);
        }
    }
}

/// One plugin: its switch (when it's here), name, who made it and the apps it adds to, what it
/// does or why it can't run, and its buttons. What was clicked.
fn row(ui: &mut egui::Ui, p: &Plugin, busy: bool) -> Option<Do> {
    let mut todo = None;
    let v = ui.visuals().clone();
    let hint = match (&p.revoked, &p.needs) {
        (Some(why), _) => t!("plugin-revoked", reason = why.as_str()),
        (None, Some(n)) if p.installed.is_some() => t!("plugin-needs", what = n.as_str()),
        _ => p.description.clone(),
    };
    let tags = |ui: &mut egui::Ui| {
        for a in &p.apps {
            widgets::tag(ui, app_name(a), v.weak_text_color());
        }
    };
    if p.installed.is_some() {
        let mut on = p.on;
        let can = p.revoked.is_none() && !busy;
        if widgets::switch_row_with(ui, &mut on, can && (p.needs.is_none() || p.on), &p.name, &hint, tags).changed() {
            todo = Some(Do::Turn(p.id.clone(), on));
        }
    } else {
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                tags(ui);
                ui.add_space(12.0);
                ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.add(egui::Label::new(RichText::new(&p.name).color(v.strong_text_color())).selectable(false).wrap());
                    ui.add(egui::Label::new(RichText::new(&hint).small().color(v.weak_text_color())).selectable(false).wrap());
                });
            });
        });
    }
    let by = match (p.came_with, p.installed.as_ref(), p.listing.as_ref()) {
        (true, _, _) => t!("plugin-came-with", app = p.apps.first().map(|a| app_name(a)).unwrap_or("")),
        (false, Some(m), _) if !m.version.is_empty() => t!("plugin-by-version", author = p.author.as_str(), version = m.version.as_str()),
        (false, None, Some(l)) => t!("plugin-by-version", author = p.author.as_str(), version = l.version.as_str()),
        _ => t!("plugin-by", author = p.author.as_str()),
    };
    ui.horizontal(|ui| {
        ui.label(RichText::new(by).small().color(v.weak_text_color()));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if busy {
                widgets::spinner(ui);
                return;
            }
            if p.installable()
                && let Some(l) = &p.listing
                && ui.add(widgets::primary(ui, egui::Button::new(t!("plugin-install")).corner_radius(r_button()))).clicked()
            {
                todo = Some(Do::Install(Box::new(l.clone())));
            }
            if p.removable && ui.add(egui::Button::new(t!("plugin-remove")).corner_radius(r_button())).clicked() {
                todo = Some(Do::Remove(p.id.clone(), p.name.clone()));
            }
            if let (Some(v), Some(l)) = (p.update(), &p.listing)
                && ui.add(widgets::primary(ui, egui::Button::new(t!("plugin-update", version = v)).corner_radius(r_button()))).clicked()
            {
                todo = Some(Do::Install(Box::new(l.clone())));
            }
        });
    });
    todo
}
