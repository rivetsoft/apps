//! The Burrow Bubble page of an app's Preferences, the same in every app and always in this
//! order: the server (pairing this computer, or what it's paired with), what the app syncs with
//! its status and Sync Now, which of its things AI can read, and Forget This Server… last. The
//! app says what it syncs; a part it has nothing for is left out.

use super::Pairing;
use super::address::Change;
use crate::settings;
use crate::status::{State, Status};
use egui::{Rect, RichText, Sense, Vec2};
use rivet_i18n::t;
use std::time::SystemTime;

/// How the app draws a titled card, so the page's cards match its other pages'.
pub type Section<'a> = &'a dyn Fn(&mut egui::Ui, &str, &mut dyn FnMut(&mut egui::Ui));

/// The app's own switches for what it syncs, given the server's address as shown.
pub type Data<'a> = &'a mut dyn FnMut(&mut egui::Ui, &str);

/// The page's icon in Preferences' list of pages, as icon names to try in order.
pub const ICONS: &[&str] = &["weather-overcast-symbolic", "network-server-symbolic"];

/// What an app shows on the page.
pub struct App<'a> {
    /// Its settings folder's name, which names its switches: rivet-edit.
    pub id: &'a str,
    /// What pairing gives this app, as the one sentence a computer that isn't paired shows.
    pub why: &'a str,
    /// What settings sync keeps the same, as a sentence, for an app that syncs its settings.
    pub settings: Option<&'a str>,
    /// How its sync is going, for the status line; None before the app knows.
    pub status: Option<Status>,
    /// Its AI access switches, for an app whose synced things AI can read, while any sync.
    pub ai: Option<Ai<'a>>,
}

/// An app's AI access: the server's switches, and the app's synced things.
pub struct Ai<'a> {
    pub shared: &'a crate::ai::Shared,
    /// The app's name in the server's switches: notes.
    pub app: &'a str,
    /// Each synced thing's name as the person knows it, and its name on the server.
    pub items: &'a [(String, String)],
}

/// What the person did that the app follows.
#[derive(Debug, PartialEq)]
pub enum Did {
    /// Sync now: Sync Now was pressed, or a switch was turned on.
    Sync,
    /// This computer was paired, its server moved, or the server was forgotten.
    Connection,
}

#[derive(Default)]
pub struct Page {
    pairing: Pairing,
    error: Option<String>,
    /// For screenshots: whether the switches are on.
    sample: Option<bool>,
}

/// The address as shown: without https://.
fn shown(url: &str) -> &str {
    url.strip_prefix("https://").unwrap_or(url)
}

/// The status line's words.
fn words(s: &Status, state: State, now: SystemTime) -> String {
    match state {
        State::Off => t!("line-off").into(),
        State::Synced => s.last(now),
        State::Syncing => t!("headline-syncing").into(),
        State::Offline => crate::status::unreachable_text().into(),
        State::Problem => s.error.clone().unwrap_or_else(|| t!("line-conflicts", count = s.conflicts.len())),
        State::Waiting => t!("waiting-line", count = s.waiting),
    }
}

/// The status line: the cloud icon and how the sync is going, in a sentence. Gives the state it
/// showed, and draws nothing before the app knows.
pub fn status_line(ui: &mut egui::Ui, status: Option<&Status>) -> Option<State> {
    let now = SystemTime::now();
    let s = status?;
    let state = s.state_at(now)?;
    let ctx = ui.ctx().clone();
    let v = ui.visuals().clone();
    let (r, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
    let turn = (ctx.input(|i| i.time) as f32 * 0.9).fract();
    super::sync_status::paint(&ctx, ui.painter(), Rect::from_center_size(r.center(), Vec2::splat(16.0)), state, v.faint_bg_color, turn);
    if state == State::Syncing {
        ctx.request_repaint_after(std::time::Duration::from_millis(33));
    }
    let bad = state == State::Problem;
    ui.add(egui::Label::new(RichText::new(words(s, state, now)).color(if bad { rivet_look::theme::status(&ctx).warning } else { v.weak_text_color() })).wrap());
    Some(state)
}

/// The AI access switches: the app's, and one for each of its things the server lists. `id`
/// keeps two apps' switches apart on one page.
pub fn ai_switches(ui: &mut egui::Ui, id: &str, ai: &Ai) {
    super::ai::app_switch(ui, ai.shared, ai.app);
    let Some(access) = ai.shared.access() else { return };
    egui::Grid::new(("cloud-ai", id)).num_columns(2).spacing([24.0, 6.0]).show(ui, |ui| {
        for (name, id) in ai.items.iter().filter(|(_, id)| access.item(ai.app, id).is_some()) {
            ui.label(name);
            ui.vertical(|ui| super::ai::item_switch(ui, ai.shared, ai.app, id));
            ui.end_row();
        }
    });
}

impl Page {
    /// The paired server's address as last looked at: None while looking or not paired.
    pub fn server(&self) -> Option<&str> {
        self.pairing.server()
    }

    pub fn new() -> Page {
        Page { pairing: Pairing::new(), ..Page::default() }
    }

    /// For screenshots: "none" a computer not paired yet, "off" paired with the switches off,
    /// anything else paired and syncing.
    pub fn sample(mode: &str) -> Page {
        Page { pairing: Pairing::sample(mode != "none"), sample: Some(mode != "off" && mode != "none"), ..Page::default() }
    }

    /// Draws the page. `data` draws the app's own switches for what it syncs, first on the
    /// Sync card, and is given the server's address as shown.
    pub fn show(&mut self, ui: &mut egui::Ui, section: Section, app: &App, data: Option<Data>) -> Option<Did> {
        self.draw(ui, section, app, data, None)
    }

    /// The same for an app with cards of its own, which `more` draws after the page's and before
    /// Forget This Server…, paired or not.
    pub fn show_with(&mut self, ui: &mut egui::Ui, section: Section, app: &App, data: Option<Data>, more: &mut dyn FnMut(&mut egui::Ui)) -> Option<Did> {
        self.draw(ui, section, app, data, Some(more))
    }

    /// Whether Forget This Server… is waiting for the person to confirm, for an app that has
    /// more to say about what forgetting leaves behind.
    pub fn forgetting(&self) -> bool {
        self.pairing.address.forgetting()
    }

    fn draw(&mut self, ui: &mut egui::Ui, section: Section, app: &App, mut data: Option<Data>, mut more: Option<&mut dyn FnMut(&mut egui::Ui)>) -> Option<Did> {
        let v = ui.visuals().clone();
        let weak = v.weak_text_color();
        if self.sample.is_none() {
            self.pairing.look(ui.ctx());
        }
        let was = self.pairing.server.clone();
        let Some(server) = self.pairing.server.clone() else {
            ui.label(RichText::new(t!("page-looking")).color(weak));
            return None;
        };
        let Some(url) = server else {
            ui.add(egui::Label::new(app.why).wrap());
            ui.add_space(6.0);
            section(ui, t!("section-server"), &mut |ui| {
                if let Some(e) = &self.pairing.error {
                    ui.add(egui::Label::new(RichText::new(e).small().color(v.error_fg_color)).wrap());
                }
                self.pairing.form(ui, app.id, t!("page-code-hint"));
            });
            if let Some(more) = more.as_mut() {
                more(ui);
            }
            return None;
        };
        let mut did = None;
        section(ui, t!("section-server"), &mut |ui| {
            let name = match self.sample {
                Some(_) => "Latitude".to_string(),
                None => Status::paired().map(|(_, name)| name).unwrap_or_default(),
            };
            ui.label(if name.is_empty() { t!("paired-with", server = shown(&url)) } else { t!("paired-with-as", server = shown(&url), name = name.as_str()) });
            let pair = &mut self.pairing.pair_device;
            let inline = pair.idle();
            let mut draw_pair = |ui: &mut egui::Ui| pair.show(ui, &url);
            let mut beside: Option<&mut dyn FnMut(&mut egui::Ui)> = if inline { Some(&mut draw_pair) } else { None };
            let change = self.pairing.address.show_without_forget(ui, &url, &mut beside);
            if beside.is_some() || !inline {
                self.pairing.pair_device.show(ui, &url);
            }
            match change {
                Some(Change::Server(new)) => self.pairing.server = Some(Some(new)),
                Some(Change::Forgotten) => self.pairing.server = Some(None),
                None => {}
            }
        });
        // An app that syncs nothing has no Sync card.
        let syncs = data.is_some() || app.settings.is_some() || app.status.is_some();
        let mut sync = |ui: &mut egui::Ui| {
            if let Some(e) = &self.error {
                ui.add(egui::Label::new(RichText::new(e).small().color(v.error_fg_color)).wrap());
            }
            if let Some(data) = data.as_mut() {
                data(ui, shown(&url));
            }
            if let Some(what) = app.settings {
                let mut on = self.sample.unwrap_or_else(|| settings::is_on(app.id));
                if ui.checkbox(&mut on, t!("check-sync-settings")).changed() && self.sample.is_none() {
                    self.error = if on { settings::turn_on(app.id, &url) } else { settings::turn_off(app.id) }.err();
                    if on {
                        did = Some(Did::Sync);
                    }
                }
                ui.add(egui::Label::new(RichText::new(t!("settings-hint", what = what)).small().color(weak)).wrap());
            }
            if data.is_some() || app.settings.is_some() {
                ui.add_space(4.0);
                ui.separator();
            }
            let status = match self.sample {
                Some(on) => Some(Status::sample_of(if on { "synced" } else { "off" }, "")),
                None => app.status.clone(),
            };
            // The button first, so a long sentence wraps beside it instead of running under it.
            let state = status.as_ref().and_then(|s| s.state_at(SystemTime::now()));
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add_enabled(matches!(state, Some(s) if !matches!(s, State::Off | State::Syncing)), egui::Button::new(t!("button-sync-now"))).clicked() {
                        did = Some(Did::Sync);
                    }
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        status_line(ui, status.as_ref());
                    });
                });
            });
        };
        if syncs {
            section(ui, t!("section-sync"), &mut sync);
        }
        if let Some(ai) = &app.ai {
            section(ui, t!("section-ai"), &mut |ui| ai_switches(ui, app.id, ai));
        }
        if let Some(more) = more.as_mut() {
            more(ui);
        }
        self.pairing.address.forget_row(ui, &url);
        if self.pairing.server != was {
            did = Some(Did::Connection);
        }
        did
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_status_line_says_each_state_in_a_sentence() {
        let now = SystemTime::now();
        let say = |name| {
            let s = Status::sample_of(name, "this vault");
            words(&s, s.state_at(now).unwrap(), now)
        };
        assert_eq!(say("synced"), "Synced 2 minutes ago.");
        assert_eq!(say("off"), "Sync is off.");
        assert_eq!(say("syncing"), "Syncing…");
        assert_eq!(say("waiting"), "3 changes waiting to send.");
        assert_eq!(say("offline"), "Burrow Bubble can't be reached.");
        assert_eq!(say("problem"), "This computer isn't paired with the server any more. Pair it again.");
        assert_eq!(say("conflict"), "1 conflict to resolve.");
        assert_eq!(shown("https://cloud.example.org"), "cloud.example.org");
        assert_eq!(shown("http://192.168.1.20:7710"), "http://192.168.1.20:7710");
    }
}
