//! Newsletters and promotions shown apart from the inbox (`rivet_mailbox::sort`): their views in
//! the folder list, moving them to a folder on the server when an account asks for that, the
//! Senders list that cleans them up a sender at a time, the line in a message's details saying
//! how it was sorted with its sender's menu, and unsubscribing (`rivet_mailbox::unsubscribe`).

use rivet_look::a11y::Access;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use eframe::egui::{self, Align2, Rect, Sense, Vec2};
use rivet_look::fonts::{Weight, ui_font, ui_font_weight};
use rivet_look::theme::{paint_tex, r_md};
use rivet_mailbox::account::Account;
use rivet_mailbox::bulk::{Job, Op};
use rivet_mailbox::cache::{Cache, LOCAL_UID, Summary};
use rivet_mailbox::filter::Filter;
use rivet_mailbox::imap::Role;
use rivet_mailbox::mime::Message;
use rivet_mailbox::sort::{self, Kind, Place, Rules, Sorter};
use rivet_mailbox::unsubscribe::{self, Method};

use super::bulk::{Change, Plan, count, number};
use super::status::{Fix, Level};
use super::{MailApp, corner, open_link, size_text, when};
use crate::worker::Unsub;

/// What the list shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(super) enum View {
    /// The folder in `folder`.
    #[default]
    Folder,
    /// The inbox's newsletters or promotions, with those in the folder they're moved to.
    Kind(Kind),
    /// Who sends the newsletters and promotions, to clean them up.
    Senders,
}

/// What the Senders list is in order of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum By {
    #[default]
    Count,
    Name,
    Last,
    Size,
}

/// The question about unsubscribing, then how it went, over the bottom of the window.
#[derive(Clone, Debug)]
pub(super) struct Toast {
    pub acct: usize,
    pub email: String,
    pub name: String,
    pub method: Method,
    pub step: Step,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Step {
    Ask,
    Working,
    Done,
    Failed(String),
}

/// An account's mail as sorted, for the version of the mail it was made from.
pub(super) struct Sorted {
    version: u64,
    pub sorter: Arc<Sorter>,
    /// Unread newsletters and promotions in the inbox and the folder they're moved to.
    pub unread: HashMap<Kind, usize>,
    /// Of those, the ones in the inbox (its row leaves them out).
    pub inbox_unread: usize,
}

/// A clean-up of a sender's mail waiting for the server to find all of it.
pub(super) struct Waiting {
    pub acct: String,
    pub query: String,
    pub change: Change,
    pub here: BTreeMap<String, BTreeSet<u32>>,
}

#[derive(Default)]
pub(super) struct State {
    /// The person's choices for senders (`~/.config/rivet-mail/senders`).
    pub rules: Rules,
    pub sorted: HashMap<usize, Sorted>,
    pub toast: Option<Toast>,
    pub by: By,
    pub up: bool,
    pub waiting: Option<Waiting>,
    /// Checks: the open message's sender menu is shown open.
    pub menu_open: bool,
}

/// What a message's details say of how it was sorted.
#[derive(Clone, Debug)]
pub(super) struct Line {
    pub kind: Kind,
    pub reasons: String,
    pub email: String,
    pub name: String,
    pub chosen: Option<Place>,
    pub method: Option<Method>,
}

/// What was picked on a message's sort line.
pub(super) enum LineAct {
    Place(String, Option<Place>),
    Unsubscribe(usize),
    ShowAll(String),
}

/// The inbox and the folder an account moves newsletters and promotions to, by their place.
pub(super) fn homes_of(a: &Account, cache: &Cache) -> Vec<usize> {
    let mut out: Vec<usize> = cache.by_role(Role::Inbox).into_iter().collect();
    if !a.no_sort
        && let Some(f) = cache.find(a.bulk_folder.trim()).filter(|f| !out.contains(f))
    {
        out.push(f);
    }
    out
}

/// What kind a conversation is: a person's unless every message in it, mine aside, is bulk;
/// then its newest message's kind. Sent mail in it makes it a conversation.
pub(super) fn conv_kind(sorter: &Sorter, cache: &Cache, items: &[(usize, usize)]) -> Kind {
    let mut kind = Kind::Person;
    for &(i, j) in items {
        if matches!(cache.folders[i].folder.role, Role::Sent | Role::Drafts) {
            return Kind::Person;
        }
        kind = sorter.kind(&cache.folders[i].messages[j]);
        if !kind.bulk() {
            return Kind::Person;
        }
    }
    kind
}

/// A message's sort line, from its headers: shown when it's bulk, has a choice made for its
/// sender, or can be unsubscribed from.
pub(super) fn line_of(sorter: &Sorter, msg: &Message) -> Option<Line> {
    let from = msg.from.first()?;
    let s = Summary { from: msg.from.clone(), subject: msg.subject.clone(), preview: msg.preview(120), parents: msg.in_reply_to.iter().chain(&msg.references).cloned().collect(), signs: sort::signs(&msg.headers, &from.email), ..Default::default() };
    let why = sorter.why(&s);
    let chosen = sorter.rules.place(&from.email);
    let method = unsubscribe::method(&msg.headers);
    if !why.kind.bulk() && chosen.is_none() && method.is_none() {
        return None;
    }
    let service = sort::service(&msg.headers);
    let reasons: Vec<String> = why.reasons.into_iter().map(|r| if r == "a mailing service" { service.map(|s| format!("sent with {s}")).unwrap_or(r) } else { r }).collect();
    Some(Line { kind: why.kind, reasons: reasons.join(", "), email: from.email.trim().to_ascii_lowercase(), name: from.shown().to_string(), chosen, method })
}

/// The sender's menu: where their mail goes, unsubscribing, and the rest of their mail.
pub(super) fn sender_menu(ui: &mut egui::Ui, line: &Line, mi: usize, act: &mut Option<LineAct>) {
    let e = line.email.clone();
    for (label, place) in [("Always in Inbox", Place::Inbox), ("Always in Newsletters", Place::Newsletters), ("Always in Promotions", Place::Promotions)] {
        let on = line.chosen == Some(place);
        if ui.add(egui::Button::selectable(on, label)).clicked() {
            *act = Some(LineAct::Place(e.clone(), if on { None } else { Some(place) }));
            ui.close();
        }
    }
    if line.chosen.is_some() && ui.button("Let Mail Sort Them").clicked() {
        *act = Some(LineAct::Place(e.clone(), None));
        ui.close();
    }
    ui.separator();
    if ui.add_enabled(line.method.is_some(), egui::Button::new("Unsubscribe…")).on_disabled_hover_text("This sender's mail has no way to unsubscribe.").clicked() {
        *act = Some(LineAct::Unsubscribe(mi));
        ui.close();
    }
    if ui.button("Show All from Sender").clicked() {
        *act = Some(LineAct::ShowAll(e));
        ui.close();
    }
}

/// The sort line under a message's people: its kind, with the sender's menu, why, and
/// Unsubscribe.
pub(super) fn line_ui(ui: &mut egui::Ui, line: &Line, mi: usize, open: bool, act: &mut Option<LineAct>) {
    let v = ui.visuals().clone();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let label = format!("{} ⏷", line.kind.label());
        let b = ui.add(egui::Button::new(egui::RichText::new(label).size(12.0)).small().corner_radius(r_md())).on_hover_text("Where mail from this sender goes");
        let pop = egui::Popup::menu(&b).id(egui::Id::unique(("mail-sender-menu", mi)));
        let pop = if open { pop.open(true) } else { pop };
        pop.show(|ui| sender_menu(ui, line, mi, act));
        if !line.reasons.is_empty() {
            ui.add(egui::Label::new(egui::RichText::new(&line.reasons).size(12.0).color(v.weak_text_color())).truncate());
        }
        if line.method.is_some() && ui.add(egui::Button::new(egui::RichText::new("Unsubscribe").size(12.0)).small().frame_when_inactive(false)).clicked() {
            *act = Some(LineAct::Unsubscribe(mi));
        }
    });
}

impl MailApp {
    /// Whether an account shows newsletters and promotions apart from the inbox.
    pub(super) fn sorting(&self, i: usize) -> bool {
        self.accounts.get(i).is_some_and(|a| !a.no_sort)
    }

    /// An account's mail as sorted now.
    pub(super) fn sorted(&mut self, i: usize) -> Option<&Sorted> {
        let cache = self.caches.get(i)?;
        let a = self.accounts.get(i)?;
        if self.sort.sorted.get(&i).is_none_or(|s| s.version != self.version) {
            let own: Vec<String> = a.addresses().into_iter().map(|x| x.email).collect();
            let sorter = Arc::new(Sorter::new(cache, &own, self.sort.rules.clone()));
            let inbox = cache.by_role(Role::Inbox);
            let (mut unread, mut inbox_unread) = (HashMap::new(), 0);
            for h in homes_of(a, cache) {
                let hidden = self.bulk.hidden.get(&(a.id.clone(), cache.folders[h].folder.name.clone()));
                for m in cache.folders[h].messages.iter().filter(|m| !m.seen() && hidden.is_none_or(|x| !x.contains(&m.uid))) {
                    let k = sorter.kind(m);
                    if k.bulk() {
                        *unread.entry(k).or_insert(0) += 1;
                        inbox_unread += usize::from(Some(h) == inbox);
                    }
                }
            }
            self.sort.sorted.insert(i, Sorted { version: self.version, sorter, unread, inbox_unread });
        }
        self.sort.sorted.get(&i)
    }

    pub(super) fn sorter(&mut self, i: usize) -> Arc<Sorter> {
        self.sorted(i).map(|s| s.sorter.clone()).unwrap_or_default()
    }

    /// The folders the list's conversations are from: the open folder, or for newsletters and
    /// promotions the inbox and the folder they're moved to.
    pub(super) fn homes(&self) -> Vec<usize> {
        let (Some(a), Some(cache)) = (self.accounts.get(self.acct), self.caches.get(self.acct)) else { return Vec::new() };
        match self.view {
            View::Folder => cache.find(&self.folder).into_iter().collect(),
            _ => homes_of(a, cache),
        }
    }

    /// Show newsletters, promotions or the Senders list of an account.
    pub(super) fn show_view(&mut self, ai: usize, view: View) {
        self.acct = ai;
        self.view = view;
        if let Some(i) = self.caches.get(ai).and_then(|c| c.by_role(Role::Inbox)) {
            self.folder = self.caches[ai].folders[i].folder.name.clone();
        }
        self.query.clear();
        self.searched = None;
        self.clear_picks();
        self.select(None);
        self.changed();
    }

    /// Remember where a sender's mail goes (None: Mail sorts it again).
    pub(super) fn place_sender(&mut self, email: &str, place: Option<Place>) {
        self.sort.rules.set(email, place);
        self.save_rules();
        let name = match place {
            Some(Place::Inbox) => "Inbox",
            Some(Place::Newsletters) => "Newsletters",
            Some(Place::Promotions) => "Promotions",
            None => "",
        };
        let text = if name.is_empty() { format!("Mail sorts mail from {email} again.") } else { format!("Mail from {email} goes to {name} from now on.") };
        self.say("", Level::Done, text, "", Fix::None);
        self.changed();
        if !self.checking {
            let i = self.acct;
            self.file_bulk(i);
        }
    }

    pub(super) fn save_rules(&mut self) {
        if self.checking {
            return;
        }
        if let Err(e) = self.sort.rules.save() {
            self.say("", Level::Problem, "Couldn't save the choice for this sender. Try again.", e, Fix::None);
        }
    }

    pub(super) fn line_act(&mut self, act: LineAct, lines: &[Option<Line>]) {
        match act {
            LineAct::Place(email, place) => self.place_sender(&email, place),
            LineAct::Unsubscribe(mi) => {
                if let Some(Some(l)) = lines.get(mi)
                    && let Some(m) = l.method.clone()
                {
                    self.sort.toast = Some(Toast { acct: self.acct, email: l.email.clone(), name: l.name.clone(), method: m, step: Step::Ask });
                }
            }
            LineAct::ShowAll(email) => {
                self.view = View::Folder;
                self.query = format!("from:{email}");
            }
        }
    }

    /// Ask about unsubscribing from a sender, by their newest message's headers.
    pub(super) fn ask_unsubscribe(&mut self, s: &sort::Sender) {
        let Some(raw) = self.caches.get(self.acct).and_then(|c| c.raw(&s.newest.0, s.newest.1)) else { return };
        let Some(method) = unsubscribe::method_of(&raw) else { return };
        let name = if s.name.is_empty() { s.email.clone() } else { s.name.clone() };
        self.sort.toast = Some(Toast { acct: self.acct, email: s.email.clone(), name, method, step: Step::Ask });
    }

    /// Unsubscribe as the toast asked: one request, a message sent from the account, or the
    /// list's page in the browser.
    fn unsubscribe_now(&mut self) {
        let Some(t) = self.sort.toast.clone() else { return };
        let Some(acct) = self.accounts.get(t.acct).cloned() else { return };
        let how = match &t.method {
            Method::Page(url) => {
                if !self.checking {
                    open_link(url);
                }
                return self.unsubscribed(&t.email, Ok(()));
            }
            Method::OneClick(url) => Unsub::Post(url.clone()),
            Method::Mail(url) => {
                let mut d = super::mailto_draft(url, self.me(t.acct));
                if d.subject.trim().is_empty() {
                    d.subject = "unsubscribe".into();
                }
                if d.body.trim().is_empty() {
                    d.body = "unsubscribe".into();
                }
                d.plain = true;
                let (bytes, _) = rivet_mailbox::compose::build(&d, chrono::Local::now().fixed_offset());
                Unsub::Send(d.recipients(), bytes)
            }
        };
        if let Some(x) = self.sort.toast.as_mut() {
            x.step = Step::Working;
        }
        if !self.checking {
            self.worker.unsubscribe(acct, self.caches[t.acct].clone(), t.email.clone(), how);
        }
    }

    /// How unsubscribing from a sender went.
    pub(super) fn unsubscribed(&mut self, email: &str, result: Result<(), String>) {
        let Some(t) = self.sort.toast.as_mut().filter(|t| t.email == email) else { return };
        match result {
            Ok(()) => {
                t.step = Step::Done;
                self.sort.rules.set_unsubscribed(email, &chrono::Local::now().format("%Y-%m-%d").to_string());
                self.save_rules();
            }
            Err(e) => t.step = Step::Failed(e),
        }
    }

    /// The messages from a sender in these folders kept here, by folder.
    fn mail_of_sender(&self, email: &str, folders: &[usize]) -> BTreeMap<String, BTreeSet<u32>> {
        let mut by: BTreeMap<String, BTreeSet<u32>> = BTreeMap::new();
        let Some(cache) = self.caches.get(self.acct) else { return by };
        for &f in folders {
            let k = &cache.folders[f];
            let hidden = self.hidden_in(self.acct, &k.folder.name);
            for m in k.messages.iter().filter(|m| m.uid < LOCAL_UID && sort::sender(m) == email && hidden.is_none_or(|h| !h.contains(&m.uid))) {
                by.entry(k.folder.name.clone()).or_default().insert(m.uid);
            }
        }
        by
    }

    /// The folders a clean-up of a sender looks in: for Archive All, the inbox and the folder
    /// newsletters go to; for Delete All, every folder a search looks in.
    fn clean_scope(&self, change: &Change) -> Vec<usize> {
        let Some(cache) = self.caches.get(self.acct) else { return Vec::new() };
        let Some(a) = self.accounts.get(self.acct) else { return Vec::new() };
        match change {
            Change::Archive => homes_of(a, cache),
            _ => Filter::default().scope(&cache.folders).into_iter().filter(|&i| !matches!(cache.folders[i].folder.role, Role::Sent | Role::Drafts)).collect(),
        }
    }

    /// How many messages from a sender Archive All takes, as far as is known here.
    pub(super) fn archivable(&self, email: &str) -> usize {
        self.mail_of_sender(email, &self.clean_scope(&Change::Archive)).values().map(|s| s.len()).sum()
    }

    /// Archive or delete all of a sender's mail: what's kept here at once, then everything the
    /// server finds from them (`from:`), as one batch with Undo.
    pub(super) fn clean_sender(&mut self, email: &str, name: &str, change: Change) {
        let scope = self.clean_scope(&change);
        let here = self.mail_of_sender(email, &scope);
        let Some(a) = self.accounts.get(self.acct).cloned() else { return };
        let query = format!("from:{email}");
        if self.checking {
            return self.run_clean(change, here, None);
        }
        let folders: Vec<String> = scope.iter().map(|&i| self.caches[self.acct].folders[i].folder.name.clone()).collect();
        self.sort.waiting = Some(Waiting { acct: a.id.clone(), query: query.clone(), change, here });
        self.say("", Level::Working, format!("Finding mail from {name}…"), "", Fix::None);
        self.worker.find_all(a, query, folders);
    }

    /// The server found a sender's mail: clean up what it found and what's kept here.
    pub(super) fn clean_found(&mut self, query: &str, found: Result<rivet_mailbox::bulk::Found, String>) -> bool {
        let Some(w) = self.sort.waiting.take_if(|w| w.query == query) else { return false };
        let Some(i) = self.accounts.iter().position(|a| a.id == w.acct) else { return true };
        self.acct = i;
        self.run_clean(w.change, w.here, found.ok());
        true
    }

    fn run_clean(&mut self, change: Change, mut by: BTreeMap<String, BTreeSet<u32>>, found: Option<rivet_mailbox::bulk::Found>) {
        for (f, uids) in found.into_iter().flatten() {
            by.entry(f).or_default().extend(uids);
        }
        let jobs: Vec<Job> = by.into_iter().filter_map(|(folder, uids)| Some(Job { op: self.op_for(&change, &folder)?, folder, uids: uids.into_iter().collect() })).filter(|j| !j.uids.is_empty()).collect();
        if jobs.is_empty() {
            self.done_working("");
            return;
        }
        let what = count(rivet_mailbox::bulk::total(&jobs), "message");
        let plan = self.plan_jobs(jobs);
        self.run_plan(change, plan, what);
    }

    /// Move an account's newsletters and promotions from the inbox to its folder on the server,
    /// when it asks for that, and mail from senders put in the inbox back from there. After each
    /// check for mail and each choice for a sender.
    pub(super) fn file_bulk(&mut self, i: usize) {
        let Some(a) = self.accounts.get(i).cloned() else { return };
        let dest = a.bulk_folder.trim().to_string();
        if self.checking || a.no_sort || dest.is_empty() || self.bulk.batches.iter().any(|b| b.running && b.acct == a.id) {
            return;
        }
        let sorter = self.sorter(i);
        let cache = &self.caches[i];
        let Some(inbox) = cache.by_role(Role::Inbox) else { return };
        let inbox_name = cache.folders[inbox].folder.name.clone();
        if inbox_name == dest {
            return;
        }
        let hidden = |f: &str| self.bulk.hidden.get(&(a.id.clone(), f.to_string())).cloned().unwrap_or_default();
        let gone = hidden(&inbox_name);
        let out: Vec<u32> = cache.folders[inbox].messages.iter().filter(|m| m.uid < LOCAL_UID && !gone.contains(&m.uid) && sorter.kind(m).bulk()).map(|m| m.uid).collect();
        let mut jobs = Vec::new();
        if !out.is_empty() {
            jobs.push(Job { folder: inbox_name.clone(), uids: out, op: Op::Move(dest.clone()) });
        }
        if let Some(bf) = cache.find(&dest) {
            let gone = hidden(&dest);
            let back: Vec<u32> = cache.folders[bf].messages.iter().filter(|m| m.uid < LOCAL_UID && !gone.contains(&m.uid) && sorter.rules.place(&sort::sender(m)) == Some(Place::Inbox)).map(|m| m.uid).collect();
            if !back.is_empty() {
                jobs.push(Job { folder: dest.clone(), uids: back, op: Op::Move(inbox_name) });
            }
        }
        if jobs.is_empty() {
            return;
        }
        let what = count(rivet_mailbox::bulk::total(&jobs), "message");
        let hide = jobs.iter().map(|j| (j.folder.clone(), j.uids.clone())).collect();
        self.start_batch(i, Change::Move(dest), Plan { jobs, hide, local: Vec::new() }, what, true);
    }

    /// Checks: a scene for newsletters, promotions and the Senders list.
    pub(super) fn scene_sorting(&mut self, scene: &str) {
        let pick = |app: &MailApp, subject: &str| app.convs.iter().find(|c| c.subject.contains(subject)).map(|c| c.key);
        self.sort.rules.set_keep("status@cloud.example", true);
        self.sort.rules.set_unsubscribed("hello@fieldnotes.example", "2026-12-01");
        self.changed();
        match scene {
            "sorted" => {
                self.refresh_convs();
                self.select(pick(self, "Lunch"));
            }
            "newsletters" | "sender-menu" | "unsubscribe" | "unsubscribed" => {
                self.show_view(0, View::Kind(Kind::Newsletter));
                self.refresh_convs();
                self.select(pick(self, "lighthouse"));
                self.sort.menu_open = scene == "sender-menu";
                if scene.starts_with("unsubscribe") {
                    let method = Method::OneClick("https://harbor-weekly.example/unsubscribe/r1v3t".into());
                    let step = if scene == "unsubscribed" { Step::Done } else { Step::Ask };
                    self.sort.toast = Some(Toast { acct: 0, email: "newsletter@harbor-weekly.example".into(), name: "The Weekly Harbor".into(), method, step });
                }
            }
            "promotions" => {
                self.show_view(0, View::Kind(Kind::Promotion));
                self.refresh_convs();
                self.select(pick(self, "winter jackets"));
            }
            _ => self.show_view(0, View::Senders),
        }
    }

    /// A row in the folder list: its icon, name and unread count.
    pub(super) fn side_row(&mut self, ui: &mut egui::Ui, icon: &str, shown: &str, unread: usize, selected: bool) -> egui::Response {
        let v = ui.visuals().clone();
        let retro = rivet_look::style::retro(ui.ctx());
        let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.0), Sense::click());
        let p = ui.painter_at(r.expand(4.0));
        let ink = if selected {
            rivet_look::theme::paint_selected(&p, r, corner(retro, r_md()), &v, v.panel_fill, false)
        } else {
            if resp.hovered() {
                p.rect_filled(r, corner(retro, r_md()), v.widgets.hovered.weak_bg_fill);
            }
            v.text_color()
        };
        if let Some(tex) = self.icon(ui.ctx(), icon) {
            paint_tex(&p, &tex, Rect::from_center_size(egui::pos2(r.left() + 16.0, r.center().y), Vec2::splat(16.0)), if selected { ink } else { v.text_color().gamma_multiply(0.8) });
        }
        p.text(egui::pos2(r.left() + 34.0, r.center().y), Align2::LEFT_CENTER, shown, ui_font(14.0), ink);
        if unread > 0 {
            // A plain count in the muted text color; on the selected row, the row's own text color, softened.
            let fg = if selected { ink.gamma_multiply(0.8) } else { v.weak_text_color() };
            p.text(egui::pos2(r.right() - 10.0, r.center().y), Align2::RIGHT_CENTER, unread.to_string(), ui_font(12.5), fg);
        }
        resp.role(egui::accesskit::Role::TreeItem, if unread > 0 { format!("{shown}, {unread} unread") } else { shown.to_string() }).selected(selected)
    }

    /// The rows under an account's inbox: Newsletters, Promotions and Senders.
    pub(super) fn sort_rows(&mut self, ui: &mut egui::Ui, ai: usize) {
        let unread = self.sorted(ai).map(|s| s.unread.clone()).unwrap_or_default();
        for (view, icon, shown) in [(View::Kind(Kind::Newsletter), "mail-unread-symbolic", "Newsletters"), (View::Kind(Kind::Promotion), "tag-symbolic", "Promotions"), (View::Senders, "avatar-default-symbolic", "Senders")] {
            let n = match view {
                View::Kind(k) => unread.get(&k).copied().unwrap_or(0),
                _ => 0,
            };
            let selected = ai == self.acct && self.view == view && self.searched.is_none();
            if self.side_row(ui, icon, shown, n, selected).clicked() {
                self.show_view(ai, view);
            }
        }
    }

    /// The Senders list: who sends the newsletters and promotions, with how many, the newest,
    /// how much room they take, and what to do about each.
    pub(super) fn senders_view(&mut self, ui: &mut egui::Ui) {
        let v = ui.visuals().clone();
        let sorter = self.sorter(self.acct);
        let Some(cache) = self.caches.get(self.acct) else { return };
        let scope: HashSet<usize> = self.clean_scope(&Change::Delete).into_iter().collect();
        let hidden: HashMap<String, HashSet<u32>> = cache.folders.iter().filter_map(|k| self.hidden_in(self.acct, &k.folder.name).map(|h| (k.folder.name.clone(), h.clone()))).collect();
        let folders: Vec<rivet_mailbox::cache::Kept> = cache
            .folders
            .iter()
            .enumerate()
            .filter(|(i, _)| scope.contains(i))
            .map(|(_, k)| {
                let mut k = k.clone();
                if let Some(h) = hidden.get(&k.folder.name) {
                    k.messages.retain(|m| !h.contains(&m.uid));
                }
                k
            })
            .collect();
        let mut list = sort::senders(&sorter, &folders, &|_| true);
        let rules = &self.sort.rules;
        match self.sort.by {
            By::Count => list.sort_by_key(|s| std::cmp::Reverse(s.count)),
            By::Name => list.sort_by_key(|s| if s.name.is_empty() { s.email.to_lowercase() } else { s.name.to_lowercase() }),
            By::Last => list.sort_by_key(|s| std::cmp::Reverse(s.last)),
            By::Size => list.sort_by_key(|s| std::cmp::Reverse(s.size)),
        }
        if self.sort.up {
            list.reverse();
        }
        list.sort_by_key(|s| rules.kept(&s.email));
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Senders").font(ui_font(20.0)).color(v.strong_text_color()));
            if !list.is_empty() {
                let total: usize = list.iter().map(|s| s.count).sum();
                ui.label(egui::RichText::new(format!("{} from {}", count(total, "message"), count(list.len(), "sender"))).size(12.5).color(v.weak_text_color()));
            }
        });
        ui.add_space(10.0);
        if list.is_empty() {
            ui.add_space(30.0);
            ui.vertical_centered(|ui| ui.label(egui::RichText::new("People who send you newsletters and promotions show here.").color(v.weak_text_color())));
            return;
        }
        let w = ui.available_width();
        let actions_w = 330.0;
        let cols = [("Messages", By::Count, 76.0), ("Newest", By::Last, 84.0), ("Size", By::Size, 70.0)];
        let name_w = (w - actions_w - cols.iter().map(|c| c.2).sum::<f32>() - 16.0).max(140.0);
        let mut by = None;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let head = |ui: &mut egui::Ui, label: &str, b: By, width: f32, right: bool, by: &mut Option<By>, now: (By, bool)| {
                let arrow = if now.0 == b { if now.1 { " ⏶" } else { " ⏷" } } else { "" };
                let (r, resp) = ui.allocate_exact_size(Vec2::new(width, 22.0), Sense::click());
                let color = if now.0 == b { v.strong_text_color() } else { v.weak_text_color() };
                let (at, align) = if right { (egui::pos2(r.right() - 10.0, r.center().y), Align2::RIGHT_CENTER) } else { (egui::pos2(r.left() + 12.0, r.center().y), Align2::LEFT_CENTER) };
                ui.painter().text(at, align, format!("{label}{arrow}"), ui_font_weight(12.5, Weight::Medium), color);
                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    *by = Some(b);
                }
            };
            let now = (self.sort.by, self.sort.up);
            head(ui, "Sender", By::Name, name_w, false, &mut by, now);
            for (label, b, width) in cols {
                head(ui, label, b, width, true, &mut by, now);
            }
        });
        ui.separator();
        let mut act: Option<(usize, Change)> = None;
        let mut unsubscribe = None;
        let mut keep = None;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show_rows(ui, 52.0, list.len(), |ui, range| {
            for k in range {
                let s = &list[k];
                let kept = rules.kept(&s.email);
                let gone = rules.unsubscribed(&s.email);
                let (row, resp) = ui.allocate_exact_size(Vec2::new(w, 50.0), Sense::hover());
                let p = ui.painter_at(row);
                if resp.hovered() {
                    p.rect_filled(row, r_md(), v.widgets.hovered.weak_bg_fill);
                }
                let ink = if kept { v.weak_text_color() } else { v.text_color() };
                let weak = v.weak_text_color();
                let name = if s.name.is_empty() { s.email.as_str() } else { s.name.as_str() };
                let left = row.left() + 12.0;
                let g = super::one_line(&p, name, ui_font_weight(14.0, if s.unread > 0 && !kept { Weight::ExtraBold } else { Weight::Medium }), ink, name_w - 20.0);
                p.galley(egui::pos2(left, row.top() + 7.0), g, ink);
                let mut sub = format!("{} · {}", s.email, s.kind.label());
                if kept {
                    sub.push_str(" · Kept");
                } else if gone {
                    sub.push_str(" · Unsubscribed");
                }
                let g = super::one_line(&p, &sub, ui_font(12.0), weak, name_w - 20.0);
                p.galley(egui::pos2(left, row.top() + 28.0), g, weak);
                let mut x = row.left() + name_w;
                for (text, width) in [(number(s.count), 76.0), (when(s.last), 84.0), (size_text(s.size as usize), 70.0)] {
                    x += width;
                    p.text(egui::pos2(x - 10.0, row.center().y), Align2::RIGHT_CENTER, text, ui_font(13.0), ink);
                }
                let mut bar = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(egui::pos2(x + 8.0, row.top()), row.max)).layout(egui::Layout::left_to_right(egui::Align::Center)));
                bar.spacing_mut().item_spacing.x = 4.0;
                let small = |label: &str| egui::Button::new(egui::RichText::new(label).size(12.5)).min_size(Vec2::new(0.0, 26.0));
                let tip = if gone { "You've unsubscribed already. Unsubscribe again if their mail keeps coming." } else { "Stop getting their mail" };
                if bar.add_enabled(s.unsubscribe, small("Unsubscribe")).on_hover_text(tip).on_disabled_hover_text("Their mail has no way to unsubscribe.").clicked() {
                    unsubscribe = Some(k);
                }
                if bar.add(small("Archive All")).on_hover_text("Archive every message from them in your inbox").clicked() {
                    act = Some((k, Change::Archive));
                }
                if bar.add(small("Delete All")).on_hover_text("Move every message from them to the Trash").clicked() {
                    act = Some((k, Change::Delete));
                }
                if bar.add(egui::Button::selectable(kept, egui::RichText::new("Keep").size(12.5)).min_size(Vec2::new(0.0, 26.0))).on_hover_text(if kept { "Kept: shown at the end of the list" } else { "Keep their mail and move them to the end of the list" }).clicked() {
                    keep = Some((s.email.clone(), !kept));
                }
            }
        });
        if let Some(b) = by {
            if self.sort.by == b {
                self.sort.up = !self.sort.up;
            } else {
                self.sort.by = b;
                self.sort.up = false;
            }
        }
        if let Some(k) = unsubscribe {
            self.ask_unsubscribe(&list[k]);
        }
        if let Some((k, change)) = act {
            let s = &list[k];
            let name = if s.name.is_empty() { s.email.clone() } else { s.name.clone() };
            self.clean_sender(&s.email.clone(), &name, change);
        }
        if let Some((email, on)) = keep {
            self.sort.rules.set_keep(&email, on);
            self.save_rules();
        }
    }

    /// The toast about unsubscribing: the question, then how it went with Archive All.
    pub(super) fn toast_ui(&mut self, ctx: &egui::Context) {
        let Some(t) = self.sort.toast.clone() else { return };
        let mut click: Option<&str> = None;
        let archivable = if t.step == Step::Done { self.archivable(&t.email) } else { 0 };
        egui::Area::new(egui::Id::unique("mail-toast")).anchor(Align2::CENTER_BOTTOM, Vec2::new(0.0, -46.0)).order(egui::Order::Foreground).show(ctx, |ui| {
            egui::Frame::popup(ui.style()).inner_margin(egui::Margin::symmetric(14, 10)).show(ui, |ui| {
                ui.set_max_width(560.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let v = ui.visuals().clone();
                    match &t.step {
                        Step::Ask => {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 2.0;
                                ui.label(egui::RichText::new(format!("Unsubscribe from {}?", t.name)).strong());
                                let how = match t.method {
                                    Method::OneClick(_) => "Mail asks the list to take you off it.",
                                    Method::Mail(_) => "Mail sends the list an unsubscribe message for you.",
                                    Method::Page(_) => "The list's unsubscribe page opens in your browser.",
                                };
                                ui.label(egui::RichText::new(how).size(12.5).color(v.weak_text_color()));
                            });
                            ui.add_space(8.0);
                            if ui.button("Cancel").clicked() {
                                click = Some("cancel");
                            }
                            if ui.add(egui::Button::new(egui::RichText::new("Unsubscribe").color(rivet_look::theme::StatusColors::on(v.selection.bg_fill))).fill(v.selection.bg_fill)).clicked() {
                                click = Some("go");
                            }
                        }
                        Step::Working => {
                            ui.add(egui::Spinner::new().size(14.0));
                            ui.label(format!("Unsubscribing from {}…", t.name));
                        }
                        Step::Done => {
                            let text = match t.method {
                                Method::Page(_) => "The unsubscribe page is open in your browser.".to_string(),
                                _ => format!("Unsubscribed from {}.", t.name),
                            };
                            ui.label(text);
                            ui.add_space(8.0);
                            if archivable > 0 && ui.button(format!("Archive All {}", number(archivable))).on_hover_text("Archive every message from them in your inbox").clicked() {
                                click = Some("archive");
                            }
                            if ui.add(egui::Button::new("✕").frame_when_inactive(false)).on_hover_text("Close").clicked() {
                                click = Some("cancel");
                            }
                        }
                        Step::Failed(e) => {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 2.0;
                                ui.label(format!("Couldn't unsubscribe from {}. Try again later.", t.name));
                                ui.label(egui::RichText::new(e).size(12.0).color(v.weak_text_color()));
                            });
                            if ui.button("Try Again").clicked() {
                                click = Some("go");
                            }
                            if ui.add(egui::Button::new("✕").frame_when_inactive(false)).on_hover_text("Close").clicked() {
                                click = Some("cancel");
                            }
                        }
                    }
                });
            });
        });
        match click {
            Some("go") => self.unsubscribe_now(),
            Some("archive") => {
                self.sort.toast = None;
                self.acct = t.acct;
                self.clean_sender(&t.email, &t.name, Change::Archive);
            }
            Some(_) => self.sort.toast = None,
            None => {}
        }
    }
}
