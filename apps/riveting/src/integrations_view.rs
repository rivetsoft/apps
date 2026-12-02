//! Integrations in the window: the library (every integration Riveting offers, from
//! `rivet_integrations::catalog`), an entry's page with the secure key field, an added
//! integration's page (who has it, whether a change asks first), the Integrations section of a
//! Rivet's details, and the cards that ask before a change. An entry whose server has its own
//! sign-in gets Sign In instead of a key field, and the sign-in happens in the browser.
//!
//! A key goes from its masked field straight to the keyring and is never shown again. Each Rivet's
//! provider gets the tools through `riveting integration-mcp`, which asks this window before a
//! change over the socket [Integrations::listener] listens on.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use eframe::egui::{self, Color32, RichText, Sense, Stroke, Vec2};
use rivet_integrations::ask::{Answer, Ask, Listener, Pending};
use rivet_integrations::catalog::{self, Auth, Entry, Ready};
use rivet_integrations::secrets::{Keyring, Memory};
use rivet_integrations::signin::Grant;
use rivet_integrations::{Changes, Integration, Secrets, Who, record};
use rivet_look::theme::{self, r_md, r_sm};
use rivet_team::board::Proposal;
use rivet_team::desk::{Conv, Line};

use crate::gui::App;

const KEY_FIELD: &str = "riveting-integration-key";

/// What [rivet_integrations::serve::check] found, by integration id.
type Checks = Arc<Mutex<HashMap<String, Result<(usize, usize), String>>>>;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
enum Page {
    #[default]
    Library,
    /// A library entry, by id, before it's added.
    Entry(String),
    /// An added integration, by id.
    Added(String),
}

/// A sign-in waiting on the browser, on a thread.
struct Signing {
    /// The library entry it's for, and the integration it signs in to again, once added.
    entry: String,
    again: Option<String>,
    name: String,
    address: String,
    cancel: Arc<AtomicBool>,
    done: Arc<Mutex<Option<Result<Grant, String>>>>,
}

/// A Rivet asking to add an integration, waiting as a card in the conversation it asked in.
pub(crate) struct Proposed {
    rivet: String,
    conv: Conv,
    p: Proposal,
    /// What's typed in the card's key field.
    key: String,
}

pub struct Integrations {
    pub(crate) list: Vec<Integration>,
    secrets: Box<dyn Secrets>,
    /// The file, or None in screenshot runs, which never save.
    path: Option<PathBuf>,
    /// Where the tool servers ask before a change, while the window is open.
    listener: Option<Listener>,
    pub(crate) socket: Option<PathBuf>,
    pub(crate) asks: Vec<Pending>,
    page: Page,
    query: String,
    /// The library shows this category only, or all of them.
    category: Option<String>,
    name: String,
    address: String,
    key: String,
    error: String,
    checks: Checks,
    removing: bool,
    /// Set when the page's Open Rivet Cloud is clicked: Preferences turns to Rivet Cloud.
    pub(crate) to_cloud: bool,
    signing: Option<Signing>,
    pub(crate) proposals: Vec<Proposed>,
    /// The conversation whose message looked like a key, by key, and whether the person chose
    /// Send Anyway for the next send.
    pub(crate) key_warn: Option<String>,
    pub(crate) key_ok: bool,
}

impl Integrations {
    /// The person's integrations, with the window listening for asks. `wake` draws the window.
    pub fn load(wake: impl Fn() + Send + Sync + 'static) -> Integrations {
        let socket = rivet_integrations::ask::socket_path();
        let listener = Listener::bind(&socket, wake).map_err(|e| eprintln!("riveting: integrations can't ask before a change: {e}")).ok();
        let path = record::path();
        let mut me = Integrations::with(record::load(&path), Box::new(Keyring), Some(path));
        me.socket = listener.as_ref().map(|_| socket);
        me.listener = listener;
        me.check_all();
        me
    }

    fn with(list: Vec<Integration>, secrets: Box<dyn Secrets>, path: Option<PathBuf>) -> Integrations {
        Integrations {
            list,
            secrets,
            path,
            listener: None,
            socket: None,
            asks: Vec::new(),
            page: Page::Library,
            query: String::new(),
            category: None,
            name: String::new(),
            address: String::new(),
            key: String::new(),
            error: String::new(),
            checks: Arc::default(),
            removing: false,
            to_cloud: false,
            signing: None,
            proposals: Vec::new(),
            key_warn: None,
            key_ok: false,
        }
    }

    /// Sample integrations for screenshot runs. `scene` picks the page: integrations (the
    /// library), integration-key (Hugging Face's page with a key typed), integration-added
    /// (GitHub's page), integration-signin (Linear's page, waiting for the browser),
    /// integration-signed-in (Linear's page once signed in), ask (a card in Nova's chat),
    /// integration-card (Nova asking to add Linear and Stripe) or key-warning (a key typed in
    /// Nova's chat).
    pub fn sample(scene: &str) -> Integrations {
        let secrets = Memory::default();
        let _ = secrets.set("github", "sample-token-not-a-key");
        let _ = secrets.set("hugging-face", "sample-token-not-a-key");
        let github = Integration { id: "github".into(), name: "GitHub".into(), entry: "github".into(), source: "mcp".into(), address: "https://api.githubcopilot.com/mcp/".into(), ..Default::default() };
        let _ = secrets.set("linear", &Grant { access: "sample-access-not-a-token".into(), refresh: "sample-refresh".into(), ..Default::default() }.write());
        let linear = Integration { id: "linear".into(), name: "Linear".into(), entry: "linear".into(), source: "mcp".into(), address: "https://mcp.linear.app/mcp".into(), ..Default::default() };
        let hf = Integration { id: "hugging-face".into(), name: "Hugging Face".into(), entry: "hugging-face".into(), source: "mcp".into(), address: "https://huggingface.co/mcp".into(), who: Who::Rivets, rivets: vec!["milo".into()], ..Default::default() };
        let mut me = Integrations::with(vec![github, linear, hf], Box::new(secrets), None);
        if let Ok(mut c) = me.checks.lock() {
            c.insert("github".into(), Ok((26, 18)));
            c.insert("hugging-face".into(), Ok((9, 9)));
            c.insert("linear".into(), Ok((23, 12)));
        }
        match scene {
            "integration-key" => {
                me.list.retain(|i| i.id != "hugging-face");
                me.page = Page::Entry("hugging-face".into());
                me.key = "hf_sample_not_a_key".into();
            }
            "integration-signin" => {
                me.list.retain(|i| i.id != "linear");
                me.page = Page::Entry("linear".into());
                me.signing = Some(Signing { entry: "linear".into(), again: None, name: "Linear".into(), address: "https://mcp.linear.app/mcp".into(), cancel: Arc::default(), done: Arc::default() });
            }
            "integration-signed-in" => me.page = Page::Added("linear".into()),
            "integration-added" => me.page = Page::Added("github".into()),
            "integration-card" => {
                me.list.retain(|i| i.id != "linear");
                let nova = Conv::Chat("nova".into());
                me.propose("nova".into(), nova.clone(), Proposal { name: "Linear".into(), kind: "sign-in".into(), why: "To read the launch issues and keep the board in step with them.".into(), ..Default::default() });
                me.propose("nova".into(), nova, Proposal { name: "Stripe".into(), why: "To see which invoices from last month are still unpaid.".into(), ..Default::default() });
            }
            "key-warning" => me.key_warn = Some(Conv::Chat("nova".into()).key()),
            "ask" => me.asks.push(Pending::new(Ask { rivet: "nova".into(), integration: "GitHub".into(), tool: "create_issue".into(), detail: r#"{"repo":"rivetsoft/apps","title":"Board cards lose their order after a restart"}"#.into() }).0),
            _ => {}
        }
        me
    }

    fn save(&mut self) {
        if let Some(path) = &self.path
            && let Err(e) = record::save(path, &self.list)
        {
            self.error = format!("Your integrations couldn't be saved: {e}.");
        }
    }

    /// Lists each integration's tools again, on a thread.
    fn check_all(&self) {
        if self.path.is_none() {
            return;
        }
        let (list, checks) = (self.list.clone(), self.checks.clone());
        std::thread::spawn(move || {
            let found = rivet_integrations::serve::check(&list, &Keyring);
            if let Ok(mut c) = checks.lock() {
                *c = found;
            }
        });
    }

    fn check(&self, id: &str) {
        if let Ok(mut c) = self.checks.lock() {
            c.remove(id);
        }
        self.check_all();
    }

    /// Starts signing in to `address` in the browser, on a thread. `again` is the integration it
    /// signs in to again; None adds a new one from `entry` when it's done.
    fn sign_in(&mut self, ctx: &egui::Context, entry: &str, again: Option<String>, name: String, address: String) {
        if !address.starts_with("https://") && !address.starts_with("http://") {
            self.error = "The address starts with https:// (or http:// for one on this network).".into();
            return;
        }
        self.error.clear();
        let s = Signing { entry: entry.to_string(), again, name: name.clone(), address: address.clone(), cancel: Arc::default(), done: Arc::default() };
        let (cancel, done, ctx) = (s.cancel.clone(), s.done.clone(), ctx.clone());
        std::thread::spawn(move || {
            let got = rivet_integrations::signin::sign_in(&name, &address, &cancel);
            if let Ok(mut d) = done.lock() {
                *d = Some(got);
            }
            ctx.request_repaint();
        });
        self.signing = Some(s);
    }

    /// Takes a finished sign-in: keeps it in the keyring, and adds the integration if it's new.
    /// The id of the integration it was for, when it worked.
    fn finish_sign_in(&mut self) -> Option<String> {
        let got = self.signing.as_ref()?.done.lock().ok()?.take()?;
        let s = self.signing.take()?;
        let grant = match got {
            Ok(g) => g,
            Err(e) => {
                self.error = e;
                return None;
            }
        };
        let id = s.again.clone().unwrap_or_else(|| record::new_id(&s.name, &self.list));
        if let Err(e) = self.secrets.set(&id, &grant.write()) {
            self.error = e;
            return None;
        }
        if s.again.is_none() {
            let source = catalog::get(&s.entry).map_or_else(|| "mcp".to_string(), |e| e.engine);
            self.list.push(Integration { id: id.clone(), name: s.name, entry: s.entry, source, address: s.address, ..Default::default() });
            self.save();
        }
        self.check(&id);
        Some(id)
    }

    /// Keeps a Rivet's request to add an integration as a card. One it already has is dropped;
    /// a repeat replaces the earlier card.
    pub(crate) fn propose(&mut self, rivet: String, conv: Conv, p: Proposal) {
        if self.existing(&p).is_some_and(|i| i.for_rivet(&rivet)) {
            return;
        }
        self.proposals.retain(|x| !(x.rivet == rivet && x.p.name.eq_ignore_ascii_case(&p.name)));
        self.proposals.push(Proposed { rivet, conv, p, key: String::new() });
    }

    /// The integration already added that a request names.
    fn existing(&self, p: &Proposal) -> Option<&Integration> {
        let entry = entry_for(p);
        self.list.iter().find(|i| i.name.eq_ignore_ascii_case(&p.name) || (entry.id != "mcp" && i.entry == entry.id))
    }

    /// Asks that arrived since the last frame.
    pub fn take_asks(&mut self) -> usize {
        let Some(l) = &self.listener else { return 0 };
        let new: Vec<Pending> = l.asks.try_iter().collect();
        let n = new.len();
        self.asks.extend(new);
        n
    }
}

/// The tool server for a Rivet's provider, when it has an integration this version serves:
/// `riveting integration-mcp RIVET SOCKET STAMP`. The stamp changes with its integrations, so
/// the provider starts again with the new list.
pub fn tools_for(list: &[Integration], rivet: &str, socket: Option<&std::path::Path>) -> Option<rivet_engine::Tools> {
    if !list.iter().any(|i| i.for_rivet(rivet) && i.served()) {
        return None;
    }
    let program = std::env::current_exe().ok()?;
    let socket = socket.map_or("-".to_string(), |s| s.display().to_string());
    Some(rivet_engine::Tools { name: rivet_integrations::NAME.into(), program, args: vec!["integration-mcp".into(), rivet.to_string(), socket, record::stamp(list, rivet)] })
}

/// What a Rivet is told about its integrations, after who it is.
pub fn system_line(list: &[Integration], rivet: &str) -> String {
    let names: Vec<&str> = list.iter().filter(|i| i.for_rivet(rivet) && i.served()).map(|i| i.name.as_str()).collect();
    let mut out = String::new();
    if !names.is_empty() {
        out.push_str(&format!("\nYou can use these integrations through their tools: {}. Use them when a task needs them. A tool that changes something can wait for the person to allow it, so say what you are about to change before you do.", names.join(", ")));
    }
    out.push_str("\nWhen a task needs a service you can't reach, ask the person to add it as an integration: end your reply with a block like this, which they see as a card with Add Integration and Not Now.\n```integration\nname: Linear\naddress: https://mcp.linear.app/mcp\nkind: sign-in\nwhy: To read the issues on the launch board.\n```\n\"address\" is the service's MCP server and can be left out for a well-known service. \"kind\" is key, sign-in or none. Only the person adds it, by clicking Add Integration. Never ask for a key, token or password in the chat or put one in the block: the card has the only field for it.");
    out
}

/// The library entry a request is for: the one with its name, whose address wins over the
/// Rivet's so a familiar name can't point somewhere else, or the bring-your-own entry.
fn entry_for(p: &Proposal) -> Entry {
    catalog::all().into_iter().find(|e| e.id != "mcp" && e.name.eq_ignore_ascii_case(p.name.trim())).or_else(|| catalog::get("mcp")).unwrap_or_default()
}

/// An entry's tile: its color with its letters on it.
fn tile(ui: &mut egui::Ui, e: &Entry, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let [r, g, b] = e.rgb();
    let fill = Color32::from_rgb(r, g, b);
    ui.painter().rect_filled(rect, r_sm(), fill);
    let light = u32::from(r) * 299 + u32::from(g) * 587 + u32::from(b) * 114 > 150_000;
    let ink = if light { Color32::from_rgb(0x24, 0x12, 0x1b) } else { Color32::WHITE };
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, e.letters(), egui::FontId::proportional(size * 0.4), ink);
}

/// The entry an integration was added from, or one made from the integration itself.
fn entry_of(i: &Integration) -> Entry {
    catalog::get(&i.entry).map(|e| Entry { name: i.name.clone(), ..e }).unwrap_or_else(|| Entry { id: i.id.clone(), name: i.name.clone(), color: "#555555".into(), ..Default::default() })
}

impl App {
    /// Answers asks whose Rivet is gone, and says where a new one waits.
    pub(crate) fn integrations_poll(&mut self) {
        if let Some(id) = self.integrations.finish_sign_in() {
            self.signed_in_from_card(&id);
            self.open_added(&id);
        }
        if self.integrations.take_asks() == 0 {
            return;
        }
        let Some(ask) = self.integrations.asks.last().map(|p| p.ask.clone()) else { return };
        let here = match &self.open {
            Some(Conv::Chat(id)) => *id == ask.rivet,
            Some(Conv::Room(id)) => self.settings.desk.room(id).is_some_and(|r| r.members.contains(&ask.rivet)),
            _ => false,
        };
        if !here || self.view != crate::gui::View::Chat {
            let name = self.settings.desk.rivet(&ask.rivet).map(|r| r.name.clone()).unwrap_or_else(|| "A Rivet".into());
            self.note = Some(format!("{name} is waiting for you to allow a change, in its chat."));
        }
    }

    /// The cards asking before a change, at the end of a conversation with that Rivet in it.
    pub(crate) fn integration_asks(&mut self, ui: &mut egui::Ui, conv: &Conv) {
        let in_conv = |rivet: &str| match conv {
            Conv::Chat(id) => id == rivet,
            Conv::Room(id) => self.settings.desk.room(id).is_some_and(|r| r.members.iter().any(|m| m == rivet)),
            Conv::Side(_) => false,
        };
        let shown: Vec<usize> = (0..self.integrations.asks.len()).filter(|i| in_conv(&self.integrations.asks[*i].ask.rivet)).collect();
        let v = ui.visuals().clone();
        let accent = v.selection.bg_fill;
        let mut answered: Option<(usize, Answer)> = None;
        let mut settings_for: Option<String> = None;
        for i in shown {
            let ask = self.integrations.asks[i].ask.clone();
            let who = self.settings.desk.rivet(&ask.rivet).map(|r| (r.name.clone(), r.face.color));
            ui.add_space(12.0);
            let frame = egui::Frame::NONE.fill(rivet_look::palette::mix(v.extreme_bg_color, accent, if v.dark_mode { 0.1 } else { 0.07 })).corner_radius(r_md()).stroke(Stroke::new(1.0, accent.gamma_multiply(0.6))).inner_margin(egui::Margin::symmetric(14, 10));
            frame.show(ui, |ui| {
                ui.set_width(ui.available_width().min(580.0));
                ui.horizontal(|ui| {
                    if let Some((_, color)) = &who {
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
                        self.faces.small(ui, r, *color);
                    }
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 3.0;
                        ui.label(RichText::new("Allow a change?").size(12.0).strong().color(accent));
                        let name = who.as_ref().map_or("A Rivet", |w| w.0.as_str());
                        ui.add(egui::Label::new(RichText::new(format!("{name} wants to use {}: {}", ask.integration, ask.tool)).color(v.strong_text_color())).wrap());
                        if !ask.detail.is_empty() {
                            ui.add(egui::Label::new(RichText::new(&ask.detail).monospace().small().color(v.weak_text_color())).wrap());
                        }
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            let on = theme::StatusColors::on(accent);
                            if ui.add(egui::Button::new(RichText::new("Allow").color(on)).fill(accent)).clicked() {
                                answered = Some((i, Answer::Allow));
                            }
                            if ui.button("Allow for This Chat").on_hover_text(format!("Allow {} again without asking until {name} restarts", ask.tool)).clicked() {
                                answered = Some((i, Answer::Always));
                            }
                            if ui.button("Don't Allow").clicked() {
                                answered = Some((i, Answer::Deny));
                            }
                            if ui.link("Integration settings").on_hover_text(format!("{} in Preferences, Integrations", ask.integration)).clicked() {
                                settings_for = Some(ask.integration.clone());
                            }
                        });
                    });
                });
            });
        }
        if let Some((i, answer)) = answered {
            self.integrations.asks.remove(i).answer(answer);
        }
        self.proposal_cards(ui, conv);
        self.key_warning(ui, conv);
        if let Some(name) = settings_for {
            if let Some(id) = self.integrations.list.iter().find(|x| x.name == name).map(|x| x.id.clone()) {
                self.open_added(&id);
            }
            self.open_integrations();
        }
    }

    /// The cards of Rivets asking to add an integration in this conversation. Adding happens only
    /// on the person's click, and the Rivet reads in the conversation what they chose.
    fn proposal_cards(&mut self, ui: &mut egui::Ui, conv: &Conv) {
        let v = ui.visuals().clone();
        let accent = v.selection.bg_fill;
        let weak = v.weak_text_color();
        let mut done: Option<(usize, String)> = None;
        for idx in 0..self.integrations.proposals.len() {
            if self.integrations.proposals[idx].conv != *conv {
                continue;
            }
            let (rivet, p) = (self.integrations.proposals[idx].rivet.clone(), self.integrations.proposals[idx].p.clone());
            let who = self.settings.desk.rivet(&rivet).map(|r| (r.name.clone(), r.face.color));
            let name = who.as_ref().map_or("A Rivet".to_string(), |w| w.0.clone());
            let e = entry_for(&p);
            let known = e.id != "mcp";
            let shown = if known { e.name.clone() } else { p.name.clone() };
            let address = if known { e.address.clone() } else { p.address.clone() };
            let off = self.integrations.existing(&p).cloned();
            ui.add_space(12.0);
            let frame = egui::Frame::NONE.fill(rivet_look::palette::mix(v.extreme_bg_color, accent, if v.dark_mode { 0.1 } else { 0.07 })).corner_radius(r_md()).stroke(Stroke::new(1.0, accent.gamma_multiply(0.6))).inner_margin(egui::Margin::symmetric(14, 10));
            frame.show(ui, |ui| {
                ui.set_width(ui.available_width().min(580.0));
                ui.horizontal_top(|ui| {
                    if let Some((_, color)) = &who {
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
                        self.faces.small(ui, r, *color);
                    }
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        let on = theme::StatusColors::on(accent);
                        if let Some(i) = &off {
                            ui.label(RichText::new(format!("{name} asks to use {}", i.name)).strong().color(v.strong_text_color()));
                            if !p.why.is_empty() {
                                ui.add(egui::Label::new(RichText::new(format!("\u{201c}{}\u{201d}", p.why)).italics()).wrap());
                            }
                            ui.horizontal(|ui| {
                                if ui.add(egui::Button::new(RichText::new("Allow").color(on)).fill(accent)).clicked() {
                                    done = Some((idx, format!("You let {name} use {}.", i.name)));
                                    let others: Vec<String> = self.settings.desk.visible().map(|r| r.id.clone()).collect();
                                    if let Some(x) = self.integrations.list.iter_mut().find(|x| x.id == i.id) {
                                        x.set_for(&rivet, true, &others);
                                    }
                                    self.integrations.save();
                                }
                                if ui.button("Not Now").clicked() {
                                    done = Some((idx, format!("You chose Not Now for {name} using {}.", i.name)));
                                }
                            });
                            return;
                        }
                        ui.label(RichText::new("Add an integration?").size(12.0).strong().color(accent));
                        ui.horizontal(|ui| {
                            tile(ui, &Entry { name: shown.clone(), ..e.clone() }, 30.0);
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 1.0;
                                ui.label(RichText::new(format!("{name} asks to add {shown}")).strong().color(v.strong_text_color()));
                                ui.label(RichText::new(if address.is_empty() { "No address given".to_string() } else { address.clone() }).small().monospace().color(weak));
                            });
                        });
                        if !p.why.is_empty() {
                            ui.add(egui::Label::new(RichText::new(format!("\u{201c}{}\u{201d}", p.why)).italics()).wrap());
                        }
                        if address.is_empty() && e.needs != "cloud" {
                            ui.add(egui::Label::new(RichText::new(format!("{name} didn't say where {shown} is, so it can't be added from here.")).small().color(weak)).wrap());
                            if ui.button("Not Now").clicked() {
                                done = Some((idx, format!("You chose Not Now for {shown}.")));
                            }
                            return;
                        }
                        let sign_in = e.auth == Auth::McpOAuth || (!known && p.kind == "sign-in");
                        let wants_key = !sign_in && (e.auth == Auth::ApiKey && (known || p.kind == "key"));
                        if wants_key {
                            let label = if known { e.key.clone() } else { "Token".to_string() };
                            let key = &mut self.integrations.proposals[idx].key;
                            ui.add(egui::TextEdit::singleline(key).id(egui::Id::unique(("riveting-proposal-key", idx))).password(true).hint_text(format!("Paste the {}", label.to_lowercase())).desired_width(320.0)).accessible_name(label);
                            if known && !e.key_help.is_empty() {
                                ui.add(egui::Label::new(RichText::new(&e.key_help).small().color(weak)).wrap());
                            }
                        }
                        ui.add(egui::Label::new(RichText::new(format!("Every Rivet can use it. The {} goes into your keyring, and {name} never sees it.", if sign_in { "sign-in" } else { "key" })).small().color(weak)).wrap());
                        ui.horizontal(|ui| {
                            let busy = self.integrations.signing.is_some();
                            if sign_in {
                                if ui.add_enabled(!busy, egui::Button::new(RichText::new(format!("Sign In with {shown}")).color(on)).fill(accent)).clicked() {
                                    self.integrations.sign_in(ui.ctx(), &e.id, None, shown.clone(), address.clone());
                                }
                            } else {
                                let ready = !wants_key || !self.integrations.proposals[idx].key.trim().is_empty() || !known;
                                if ui.add_enabled(ready, egui::Button::new(RichText::new("Add Integration").color(on)).fill(accent)).clicked() {
                                    self.integrations.key = std::mem::take(&mut self.integrations.proposals[idx].key);
                                    self.integrations.error.clear();
                                    let page = self.integrations.page.clone();
                                    self.add_integration(&e, shown.clone(), address.clone());
                                    self.integrations.page = page;
                                    if self.integrations.error.is_empty() {
                                        done = Some((idx, format!("You added {shown}. {name} and every other Rivet can use it.")));
                                    }
                                }
                            }
                            if ui.button("Not Now").clicked() {
                                if let Some(s) = self.integrations.signing.as_ref().filter(|s| s.name == shown) {
                                    s.cancel.store(true, Ordering::Relaxed);
                                }
                                done = Some((idx, format!("You chose Not Now for {shown}.")));
                            }
                        });
                        if self.integrations.signing.as_ref().is_some_and(|s| s.name == shown) {
                            ui.horizontal(|ui| {
                                ui.spinner();
                                ui.label(RichText::new(format!("Sign in to {shown} in the browser window that opened.")).small());
                            });
                        }
                        if !self.integrations.error.is_empty() {
                            ui.label(RichText::new(&self.integrations.error).small().color(theme::status(ui.ctx()).danger));
                        }
                    });
                });
            });
        }
        if let Some((idx, said)) = done {
            let p = self.integrations.proposals.remove(idx);
            if self.settings.desk.push(&p.conv, Line::note(said).now()).is_some() {
                self.save();
            }
        }
    }

    /// Offered in place of sending a message that looks like a key.
    fn key_warning(&mut self, ui: &mut egui::Ui, conv: &Conv) {
        if self.integrations.key_warn.as_deref() != Some(conv.key().as_str()) {
            return;
        }
        let v = ui.visuals().clone();
        let warn = theme::status(ui.ctx()).warning;
        ui.add_space(12.0);
        egui::Frame::NONE.fill(rivet_look::palette::mix(v.extreme_bg_color, warn, 0.08)).corner_radius(r_md()).stroke(Stroke::new(1.0, warn.gamma_multiply(0.6))).inner_margin(egui::Margin::symmetric(14, 10)).show(ui, |ui| {
            ui.set_width(ui.available_width().min(580.0));
            ui.label(RichText::new("This looks like a key. Add it as an integration instead?").strong());
            ui.add(egui::Label::new(RichText::new("Sent in a message, it stays in the chat and the Rivet sees it.").small().color(v.weak_text_color())).wrap());
            ui.horizontal(|ui| {
                if ui.button("Add Integration").clicked() {
                    self.integrations.key_warn = None;
                    self.open_integrations();
                }
                if ui.button("Send Anyway").clicked() {
                    self.integrations.key_ok = true;
                    self.send();
                }
            });
        });
    }

    /// Removes the cards a finished sign-in answered, and says so in their conversations.
    fn signed_in_from_card(&mut self, id: &str) {
        let Some(name) = self.integrations.list.iter().find(|i| i.id == id).map(|i| i.name.clone()) else { return };
        let answered: Vec<Proposed> = self.integrations.proposals.extract_if(.., |p| entry_for(&p.p).name.eq_ignore_ascii_case(&name) || p.p.name.eq_ignore_ascii_case(&name)).collect();
        for p in answered {
            self.settings.desk.push(&p.conv, Line::note(format!("You signed in to {name}. Every Rivet can use it.")).now());
        }
        self.save();
    }

    /// Preferences, Integrations: the library, an entry's page, or an added integration's page.
    pub(crate) fn integrations_page(&mut self, ui: &mut egui::Ui) {
        match self.integrations.page.clone() {
            Page::Library => self.library(ui),
            Page::Entry(id) => match catalog::get(&id) {
                Some(e) => self.entry_page(ui, &e),
                None => self.integrations.page = Page::Library,
            },
            Page::Added(id) => match self.integrations.list.iter().find(|i| i.id == id).cloned() {
                Some(i) => self.added_page(ui, &i),
                None => self.integrations.page = Page::Library,
            },
        }
    }

    fn library(&mut self, ui: &mut egui::Ui) {
        let weak = ui.visuals().weak_text_color();
        ui.horizontal(|ui| {
            ui.label(RichText::new("Integrations").size(20.0).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add(egui::TextEdit::singleline(&mut self.integrations.query).hint_text("Search the library").desired_width(220.0)).accessible_name("Search the library");
            });
        });
        ui.label(RichText::new("What your Rivets can reach outside Riveting. Keys stay in your keyring.").color(weak));
        let query = self.integrations.query.clone();
        let added: Vec<Integration> = self.integrations.list.iter().filter(|i| entry_of(i).matches(&query) || i.name.to_lowercase().contains(&query.to_lowercase())).cloned().collect();
        if !added.is_empty() {
            ui.add_space(14.0);
            ui.label(RichText::new("Added").size(12.0).strong().color(weak));
            ui.add_space(2.0);
            for i in added {
                if self.added_row(ui, &i) {
                    self.open_added(&i.id);
                }
            }
        }
        let entries: Vec<Entry> = catalog::all().into_iter().filter(|e| e.matches(&query)).collect();
        if entries.is_empty() && self.integrations.list.is_empty() {
            ui.add_space(20.0);
            ui.label(RichText::new("Nothing in the library matches that.").color(weak));
            return;
        }
        let cloud = self.cloud.server.is_some();
        ui.add_space(14.0);
        ui.label(RichText::new("Library").size(12.0).strong().color(weak));
        ui.add_space(2.0);
        ui.horizontal_wrapped(|ui| {
            let mut pick = |ui: &mut egui::Ui, label: &str, value: Option<String>| {
                if ui.selectable_label(self.integrations.category == value, label).clicked() {
                    self.integrations.category = value;
                }
            };
            pick(ui, "All", None);
            for cat in catalog::categories(&catalog::all()) {
                pick(ui, &cat.clone(), Some(cat));
            }
        });
        ui.add_space(6.0);
        {
            let category = self.integrations.category.clone();
            let in_cat: Vec<&Entry> = entries.iter().filter(|e| category.as_ref().is_none_or(|c| *c == e.category)).collect();
            let per_row = if ui.available_width() >= 560.0 { 3 } else { 2 };
            let w = (ui.available_width() - 8.0 * (per_row - 1) as f32) / per_row as f32;
            for row in in_cat.chunks(per_row) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::splat(8.0);
                    for e in row.iter().copied() {
                        let added = e.id != "mcp" && self.integrations.list.iter().any(|i| i.entry == e.id);
                        let badge = if added {
                            Some("Added")
                        } else if e.ready(cloud) == Ready::NeedsCloud {
                            Some("Needs Rivet Cloud")
                        } else {
                            None
                        };
                        if self.entry_card(ui, e, badge, w) {
                            match self.integrations.list.iter().find(|i| i.entry == e.id && added) {
                                Some(i) => {
                                    let id = i.id.clone();
                                    self.open_added(&id);
                                }
                                None => self.open_entry(e),
                            }
                        }
                    }
                });
                ui.add_space(8.0);
            }
        }
    }

    fn entry_card(&mut self, ui: &mut egui::Ui, e: &Entry, badge: Option<&str>, w: f32) -> bool {
        let v = ui.visuals().clone();
        let resp = egui::Frame::NONE.fill(v.faint_bg_color).stroke(Stroke::new(1.0, v.widgets.noninteractive.bg_stroke.color)).corner_radius(r_md()).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
            ui.set_width(w - 22.0);
            ui.set_height(58.0);
            ui.horizontal_top(|ui| {
                tile(ui, e, 34.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(RichText::new(&e.name).strong().color(v.strong_text_color()));
                    ui.add(egui::Label::new(RichText::new(&e.about).small().color(v.weak_text_color())).wrap().truncate());
                    match badge {
                        Some(b) => ui.label(RichText::new(b).small().color(if b == "Added" { theme::status(ui.ctx()).success } else { theme::status(ui.ctx()).warning })),
                        None => ui.label(RichText::new(&e.category).small().color(v.weak_text_color())),
                    };
                });
            });
        });
        let r = ui.interact(resp.response.rect, ui.scope_id().with(("integration-entry", &e.id)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        if r.hovered() {
            ui.painter().rect_stroke(resp.response.rect, r_md(), Stroke::new(1.0, v.selection.bg_fill), egui::StrokeKind::Inside);
        }
        r.clicked()
    }

    /// One added integration: its tile, name, who has it, and how changes go. True when clicked.
    fn added_row(&mut self, ui: &mut egui::Ui, i: &Integration) -> bool {
        let v = ui.visuals().clone();
        let e = entry_of(i);
        let who = self.who_text(i);
        let resp = egui::Frame::NONE.fill(v.faint_bg_color).stroke(Stroke::new(1.0, v.widgets.noninteractive.bg_stroke.color)).corner_radius(r_md()).inner_margin(egui::Margin::symmetric(12, 9)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                tile(ui, &e, 32.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(RichText::new(&i.name).strong().color(v.strong_text_color()));
                    let changes = if i.changes == Changes::Ask { "changes ask first" } else { "changes run without asking" };
                    ui.label(RichText::new(format!("{who} · {changes}")).small().color(v.weak_text_color()));
                });
            });
        });
        ui.add_space(6.0);
        ui.interact(resp.response.rect, ui.scope_id().with(("integration-added", &i.id)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
    }

    fn who_text(&self, i: &Integration) -> String {
        if i.who == Who::All {
            return "Every Rivet".into();
        }
        let names: Vec<String> = self.settings.desk.visible().filter(|r| i.rivets.contains(&r.id)).map(|r| r.name.clone()).collect();
        if names.is_empty() { "No Rivet yet".into() } else { names.join(", ") }
    }

    fn open_entry(&mut self, e: &Entry) {
        let n = &mut self.integrations;
        n.page = Page::Entry(e.id.clone());
        n.name = if e.id == "mcp" { String::new() } else { e.name.clone() };
        n.address.clear();
        n.key.clear();
        n.error.clear();
    }

    fn open_added(&mut self, id: &str) {
        let n = &mut self.integrations;
        n.page = Page::Added(id.to_string());
        n.key.clear();
        n.error.clear();
        n.removing = false;
    }

    fn back(&mut self, ui: &mut egui::Ui) {
        if ui.button("‹ Library").clicked() {
            self.integrations.page = Page::Library;
            self.integrations.key.clear();
        }
        ui.add_space(8.0);
    }

    fn integration_heading(ui: &mut egui::Ui, e: &Entry, sub: &str) {
        ui.horizontal(|ui| {
            tile(ui, e, 52.0);
            ui.vertical(|ui| {
                ui.label(RichText::new(&e.name).size(20.0).strong());
                ui.label(RichText::new(sub).color(ui.visuals().weak_text_color()));
            });
        });
    }

    fn entry_page(&mut self, ui: &mut egui::Ui, e: &Entry) {
        self.back(ui);
        let weak = ui.visuals().weak_text_color();
        Self::integration_heading(ui, e, &e.category);
        ui.add_space(8.0);
        ui.label(&e.about);
        ui.add_space(10.0);
        let cloud = self.cloud.server.clone();
        if e.ready(cloud.is_some()) == Ready::NeedsCloud {
            ui.add(egui::Label::new(RichText::new("This one needs a Rivet Cloud server. Pair this computer with yours, then add it.").color(theme::status(ui.ctx()).warning)).wrap());
            if ui.button("Open Rivet Cloud").clicked() {
                self.integrations.to_cloud = true;
            }
            return;
        }
        if e.auth == Auth::McpOAuth {
            self.sign_in_part(ui, e, None);
            return;
        }
        let w = ui.available_width().min(460.0);
        let n = &mut self.integrations;
        if e.asks_address() {
            ui.label(RichText::new("Name").size(12.0).strong().color(weak));
            ui.add(egui::TextEdit::singleline(&mut n.name).hint_text("What your Rivets call it").desired_width(w)).accessible_name("Name");
            ui.label(RichText::new("Address").size(12.0).strong().color(weak));
            ui.add(egui::TextEdit::singleline(&mut n.address).hint_text("https://example.org/mcp").desired_width(w)).accessible_name("Address");
        }
        ui.label(RichText::new(&e.key).size(12.0).strong().color(weak));
        let field = ui.add(egui::TextEdit::singleline(&mut n.key).id(egui::Id::unique(KEY_FIELD)).password(true).hint_text(format!("Paste the {}", e.key.to_lowercase())).desired_width(w)).accessible_name(&e.key);
        ui.add(egui::Label::new(RichText::new(&e.key_help).small().color(weak)).wrap());
        ui.add_space(6.0);
        ui.add(egui::Label::new(RichText::new("The key goes into your keyring. Rivets never see it, and it isn't in any chat.").small().color(weak)).wrap());
        ui.add(egui::Label::new(RichText::new("Every Rivet can use it. You can choose which ones once it's added.").small().color(weak)).wrap());
        if !n.error.is_empty() {
            ui.label(RichText::new(&n.error).color(theme::status(ui.ctx()).danger));
        }
        ui.add_space(8.0);
        let address = if e.needs == "cloud" {
            cloud.map(|s| format!("{}/mcp", s.url.trim_end_matches('/'))).unwrap_or_default()
        } else if e.asks_address() {
            n.address.trim().to_string()
        } else {
            e.address.clone()
        };
        let name = if e.asks_address() { n.name.trim().to_string() } else { e.name.clone() };
        let ready = !address.is_empty() && !name.is_empty() && (e.id == "mcp" || !n.key.is_empty());
        let accent = ui.visuals().selection.bg_fill;
        let add = ui.add_enabled(ready, egui::Button::new(RichText::new("Add Integration").color(theme::StatusColors::on(accent))).fill(accent)).clicked() || (field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && ready);
        if add {
            self.add_integration(e, name.clone(), address.clone());
        }
        if e.asks_address() && self.integrations.signing.is_none() {
            ui.add_space(4.0);
            let can = !address.is_empty() && !name.is_empty();
            if ui.add_enabled(can, egui::Button::new("Sign In Instead")).on_hover_text("For a server with a sign-in of its own, in your browser").clicked() {
                self.integrations.sign_in(ui.ctx(), &e.id, None, name, address);
            }
        }
        self.waiting_part(ui, &e.id);
    }

    /// Sign In for an entry whose server has its own sign-in, or for an added integration
    /// (`again`) to sign in to again.
    fn sign_in_part(&mut self, ui: &mut egui::Ui, e: &Entry, again: Option<&Integration>) {
        let weak = ui.visuals().weak_text_color();
        let name = again.map_or_else(|| e.name.clone(), |i| i.name.clone());
        if again.is_none() {
            ui.add(egui::Label::new(RichText::new(format!("You sign in to {name} in your browser, and choose there what your Rivets can reach.")).color(weak)).wrap());
            ui.add(egui::Label::new(RichText::new("The sign-in goes into your keyring. Rivets never see it, and it isn't in any chat.").small().color(weak)).wrap());
            ui.add(egui::Label::new(RichText::new("Every Rivet can use it. You can choose which ones once it's added.").small().color(weak)).wrap());
            ui.add_space(8.0);
        }
        if !self.integrations.error.is_empty() {
            ui.add(egui::Label::new(RichText::new(&self.integrations.error).color(theme::status(ui.ctx()).danger)).wrap());
            ui.add_space(4.0);
        }
        match &self.integrations.signing {
            Some(s) if s.entry == e.id && s.again.as_deref() == again.map(|i| i.id.as_str()) => {}
            Some(s) => {
                ui.label(RichText::new(format!("Finish signing in to {} first.", s.name)).color(weak));
            }
            None => {
                let accent = ui.visuals().selection.bg_fill;
                let label = if again.is_some() { "Sign In Again".to_string() } else { format!("Sign In with {name}") };
                let button = egui::Button::new(RichText::new(label).color(theme::StatusColors::on(accent))).fill(accent);
                if ui.add(button).clicked() {
                    let address = again.map_or_else(|| e.address.clone(), |i| i.address.clone());
                    self.integrations.sign_in(ui.ctx(), &e.id, again.map(|i| i.id.clone()), name, address);
                }
            }
        }
        self.waiting_part(ui, &e.id);
    }

    /// While a sign-in for this entry waits on the browser: what to do, and Stop.
    fn waiting_part(&mut self, ui: &mut egui::Ui, entry: &str) {
        let Some(s) = self.integrations.signing.as_ref().filter(|s| s.entry == entry) else { return };
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(format!("Sign in to {} in the browser window that opened.", s.name));
        });
        ui.add(egui::Label::new(RichText::new("Riveting waits 5 minutes. If no window opened, check your browser.").small().color(ui.visuals().weak_text_color())).wrap());
        if ui.button("Stop").clicked() {
            s.cancel.store(true, Ordering::Relaxed);
        }
    }

    fn add_integration(&mut self, e: &Entry, name: String, address: String) {
        if !address.starts_with("https://") && !address.starts_with("http://") {
            self.integrations.error = "The address starts with https:// (or http:// for one on this network).".into();
            return;
        }
        let n = &mut self.integrations;
        let id = record::new_id(&name, &n.list);
        let key = std::mem::take(&mut n.key);
        if !key.trim().is_empty()
            && let Err(err) = n.secrets.set(&id, key.trim())
        {
            n.error = err;
            return;
        }
        n.list.push(Integration { id: id.clone(), name, entry: e.id.clone(), source: e.engine.clone(), address, ..Default::default() });
        n.save();
        n.check(&id);
        self.open_added(&id);
    }

    fn added_page(&mut self, ui: &mut egui::Ui, i: &Integration) {
        self.back(ui);
        let weak = ui.visuals().weak_text_color();
        let e = entry_of(i);
        Self::integration_heading(ui, &e, &i.address);
        let mut changed: Option<Integration> = None;
        let section = |ui: &mut egui::Ui, text: &str| {
            ui.add_space(14.0);
            ui.label(RichText::new(text).size(12.0).strong().color(weak));
        };
        section(ui, "Tools");
        let check = self.integrations.checks.lock().ok().and_then(|c| c.get(&i.id).cloned());
        ui.horizontal(|ui| {
            match &check {
                None => ui.label("Checking…"),
                Some(Ok((all, reads))) => ui.label(format!("{all} tools: {reads} read, {} change", all - reads)),
                Some(Err(e)) => ui.add(egui::Label::new(RichText::new(e).color(theme::status(ui.ctx()).danger)).wrap()),
            };
            if !self.checking && ui.button("Check Again").clicked() {
                self.integrations.check(&i.id);
            }
        });
        let saved = self.integrations.secrets.get(&i.id);
        if e.auth == Auth::McpOAuth || saved.as_deref().is_some_and(|s| Grant::read(s).is_some()) {
            section(ui, "Sign-in");
            ui.label(if saved.is_some() { "Signed in. The sign-in is in your keyring, and no Rivet sees it." } else { "Not signed in." });
            ui.add_space(4.0);
            self.sign_in_part(ui, &e, Some(i));
        } else {
            section(ui, "Key");
            let has_key = saved.is_some();
            ui.label(if has_key { "Saved in your keyring. No Rivet sees it." } else { "No key saved." });
            let w = ui.available_width().min(460.0);
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.integrations.key).id(egui::Id::unique(KEY_FIELD)).password(true).hint_text(if has_key { "Paste a new key to replace it" } else { "Paste the key" }).desired_width(w - 130.0)).accessible_name("Key");
                if ui.add_enabled(!self.integrations.key.trim().is_empty(), egui::Button::new(if has_key { "Replace Key" } else { "Save Key" })).clicked() {
                    let key = std::mem::take(&mut self.integrations.key);
                    match self.integrations.secrets.set(&i.id, key.trim()) {
                        Ok(()) => self.integrations.check(&i.id),
                        Err(e) => self.integrations.error = e,
                    }
                }
            });
        }
        section(ui, "Who can use it");
        let mut who = i.who;
        if ui.radio_value(&mut who, Who::All, "Every Rivet, and new ones").changed() | ui.radio_value(&mut who, Who::Rivets, "Chosen Rivets").changed() {
            let mut x = i.clone();
            x.who = who;
            if who == Who::Rivets && x.rivets.is_empty() {
                x.rivets = self.settings.desk.visible().map(|r| r.id.clone()).collect();
            }
            changed = Some(x);
        }
        if i.who == Who::Rivets {
            let rivets: Vec<(String, String, [u8; 3])> = self.settings.desk.visible().map(|r| (r.id.clone(), r.name.clone(), r.face.color)).collect();
            for (id, name, color) in rivets {
                ui.horizontal(|ui| {
                    ui.add_space(22.0);
                    let mut on = i.rivets.contains(&id);
                    if ui.checkbox(&mut on, "").changed() {
                        let mut x = changed.clone().unwrap_or_else(|| i.clone());
                        x.set_for(&id, on, &[]);
                        changed = Some(x);
                    }
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
                    self.faces.small(ui, r, color);
                    ui.label(name);
                });
            }
        }
        section(ui, "Changes");
        let mut ask = i.changes == Changes::Ask;
        if ui.checkbox(&mut ask, "Ask me before a change").changed() {
            let mut x = changed.clone().unwrap_or_else(|| i.clone());
            x.changes = if ask { Changes::Ask } else { Changes::Allow };
            changed = Some(x);
        }
        ui.add(egui::Label::new(RichText::new(if ask { "Reading runs at once. A change waits for you in the Rivet's chat." } else { "Rivets make changes without asking you." }).small().color(weak)).wrap());
        if !self.integrations.error.is_empty() {
            ui.add_space(6.0);
            ui.label(RichText::new(&self.integrations.error).color(theme::status(ui.ctx()).danger));
        }
        ui.add_space(18.0);
        if self.integrations.removing {
            ui.add(egui::Label::new(format!("Remove {}? Your Rivets lose its tools, and its key is cleared from your keyring.", i.name)).wrap());
            ui.horizontal(|ui| {
                if rivet_look::widgets::danger_button(ui, "Remove Integration").clicked() {
                    let n = &mut self.integrations;
                    n.secrets.clear(&i.id);
                    n.list.retain(|x| x.id != i.id);
                    n.save();
                    n.removing = false;
                    n.page = Page::Library;
                }
                if ui.button("Keep It").clicked() {
                    self.integrations.removing = false;
                }
            });
        } else if rivet_look::widgets::danger_button(ui, "Remove Integration…").clicked() {
            self.integrations.removing = true;
        }
        if let Some(x) = changed {
            if let Some(slot) = self.integrations.list.iter_mut().find(|y| y.id == x.id) {
                *slot = x;
            }
            self.integrations.save();
        }
    }

    /// A Rivet's integrations, in its details: a checkbox for each one added.
    pub(crate) fn integrations_section(&mut self, ui: &mut egui::Ui, rivet: &str) {
        let weak = ui.visuals().weak_text_color();
        if self.integrations.list.is_empty() {
            ui.add(egui::Label::new(RichText::new("None added yet. Add one from the library.").small().color(weak)).wrap());
            if ui.link("Open Integrations").clicked() {
                self.open_integrations();
            }
            return;
        }
        let others: Vec<String> = self.settings.desk.visible().map(|r| r.id.clone()).collect();
        let mut changed = false;
        for i in self.integrations.list.iter_mut() {
            let mut on = i.for_rivet(rivet);
            if ui.checkbox(&mut on, &i.name).changed() {
                i.set_for(rivet, on, &others);
                changed = true;
            }
        }
        if changed {
            self.integrations.save();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rivet_gets_the_tool_server_only_with_an_integration_it_has() {
        let mut gh = Integration { id: "github".into(), name: "GitHub".into(), source: "mcp".into(), address: "https://example.org/mcp".into(), ..Default::default() };
        let t = tools_for(std::slice::from_ref(&gh), "nova", None).unwrap();
        assert_eq!((t.name.as_str(), t.args[0].as_str(), t.args[1].as_str(), t.args[2].as_str()), ("integrations", "integration-mcp", "nova", "-"));
        assert!(system_line(std::slice::from_ref(&gh), "nova").contains("integrations through their tools: GitHub."));
        gh.who = Who::Rivets;
        assert!(tools_for(std::slice::from_ref(&gh), "nova", None).is_none());
        let line = system_line(&[gh], "nova");
        assert!(!line.contains("through their tools") && line.contains("```integration\nname: Linear"), "with none of its own, a Rivet is still told how to ask for one");
    }
}
