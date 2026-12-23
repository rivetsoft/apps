//! Tabs: one connection each, with its own two panes and transfer list. The open tab lives
//! in `FtpApp`'s own fields (so the rest of the window code needn't know about tabs); the
//! others wait in `tabs` and are swapped in when chosen. Background tabs keep working: their
//! transfers finish and their replies are handled every frame.

use std::collections::HashMap;

use eframe::egui;
use rivet_connections::Connection;

use super::*;

/// Everything that belongs to one tab.
#[derive(Default)]
pub(super) struct ConnTab {
    conn: Option<Connection>,
    browse: Option<Session>,
    transfer: Option<Session>,
    connecting: bool,
    pending: HashMap<u64, (String, Op)>,
    list_req: Option<u64>,
    local: Pane,
    remote: Pane,
    remote_home: Option<String>,
    secret: Option<crate::session::Secret>,
    remember: Vec<(String, rivet_connections::secrets::Kind, String)>,
    queue: Vec<Job>,
    focus: Option<Side>,
    lines: rivet_look::status::Lines,
    /// A question that came up while the tab was in the background (shown when it's opened).
    asked: Option<Prompt>,
}

impl ConnTab {
    pub(super) fn conn_name(&self) -> Option<String> {
        self.conn.as_ref().map(|c| c.name.clone())
    }
}

impl FtpApp {
    /// Swap tab `i`'s state with the window's (twice gives back what was there).
    fn exchange(&mut self, i: usize) {
        let t = &mut self.tabs[i];
        std::mem::swap(&mut self.conn, &mut t.conn);
        std::mem::swap(&mut self.browse, &mut t.browse);
        std::mem::swap(&mut self.transfer, &mut t.transfer);
        std::mem::swap(&mut self.connecting, &mut t.connecting);
        std::mem::swap(&mut self.pending, &mut t.pending);
        std::mem::swap(&mut self.list_req, &mut t.list_req);
        std::mem::swap(&mut self.local, &mut t.local);
        std::mem::swap(&mut self.remote, &mut t.remote);
        std::mem::swap(&mut self.remote_home, &mut t.remote_home);
        std::mem::swap(&mut self.secret, &mut t.secret);
        std::mem::swap(&mut self.remember, &mut t.remember);
        std::mem::swap(&mut self.queue, &mut t.queue);
        std::mem::swap(&mut self.lines, &mut t.lines);
        let f = t.focus.take().unwrap_or(Side::Local);
        t.focus = Some(std::mem::replace(&mut self.focus, f));
    }

    pub(super) fn tab_count(&self) -> usize {
        self.tabs.len()
    }

    /// Show tab `j`.
    pub(super) fn switch_tab(&mut self, j: usize) {
        if j == self.active || j >= self.tabs.len() {
            return;
        }
        // The light box and dialogs belong to the tab they were opened in.
        self.preview = None;
        self.prompt = None;
        self.exchange(self.active);
        self.exchange(j);
        self.active = j;
        // A question it asked while in the background.
        if let Some(p) = self.tabs[j].asked.take() {
            self.prompt = Some(p);
        }
    }

    /// A new tab (not connected), starting in the same local folder as this one.
    pub(super) fn new_tab(&mut self) {
        let path = self.local.path.clone();
        self.tabs.push(ConnTab::default());
        let j = self.tabs.len() - 1;
        self.switch_tab(j);
        self.local.path = path;
        self.reload_local();
    }

    pub(super) fn close_tab(&mut self, i: usize) {
        if self.tabs.len() <= 1 {
            // The last tab stays; closing it just disconnects.
            self.disconnect();
            return;
        }
        if i == self.active {
            self.disconnect();
            self.preview = None;
            self.prompt = None;
            // Bring a neighbour in, then drop the old slot.
            let j = if i + 1 < self.tabs.len() { i + 1 } else { i - 1 };
            self.exchange(j);
            self.tabs.remove(i);
            self.active = if j > i { j - 1 } else { j };
        } else {
            // Its sessions close when it's dropped.
            self.tabs.remove(i);
            if i < self.active {
                self.active -= 1;
            }
        }
    }

    /// Connect from the sidebar or a menu: switch to it if it's already open in a tab; use
    /// this tab if it's free; otherwise open a new tab for it.
    pub(super) fn open_connection(&mut self, c: Connection, ctx: &egui::Context, new_tab: bool) {
        if let Some(i) = self.tab_with(&c.name) {
            self.switch_tab(i);
            return;
        }
        if new_tab || self.conn.is_some() {
            self.new_tab();
        }
        self.connect(c, ctx);
    }

    /// The tab with this saved connection open.
    pub(super) fn tab_with(&self, name: &str) -> Option<usize> {
        if self.conn.as_ref().is_some_and(|c| c.name == name) {
            return Some(self.active);
        }
        self.tabs.iter().position(|t| t.conn.as_ref().is_some_and(|c| c.name == name))
    }

    /// Let the background tabs handle their replies (transfers finishing, logins, drops).
    pub(super) fn poll_background(&mut self, ctx: &egui::Context) {
        for i in 0..self.tabs.len() {
            if i == self.active || self.tabs[i].browse.is_none() && self.tabs[i].transfer.is_none() {
                continue;
            }
            let prompt = self.prompt.take();
            self.exchange(i);
            self.in_background = true;
            self.poll(ctx);
            self.watch_edits(ctx);
            self.in_background = false;
            // A question raised in the background (a password, replace?) waits for its tab.
            let asked = self.prompt.take();
            self.exchange(i);
            self.prompt = prompt;
            if asked.is_some() {
                self.tabs[i].asked = asked;
            }
        }
    }

    /// The tab strip, shown when there's more than one tab: the shared one, so a tab is moved
    /// by dragging it, as in Rivet Files, Edit and Terminal.
    pub(super) fn tab_bar(&mut self, ui: &mut egui::Ui) {
        use rivet_look::tabs::{Tab, TabEvent, TabStrip};
        let accent = ui.visuals().selection.bg_fill;
        let n = self.tabs.len();
        let tabs: Vec<Tab> = (0..n)
            .map(|i| {
                let sel = i == self.active;
                let (conn, connecting, waiting, asking) = if sel {
                    (self.conn.clone(), self.connecting, self.queue.iter().filter(|j| j.state == JobState::Waiting).count(), false)
                } else {
                    let t = &self.tabs[i];
                    (t.conn.clone(), t.connecting, t.queue.iter().filter(|j| j.state == JobState::Waiting).count(), t.asked.is_some())
                };
                let label = conn.as_ref().map(|c| c.title()).unwrap_or_else(|| t!("state-not-connected").into());
                let mut tip = match &conn {
                    Some(c) if connecting => t!("tab-connecting", address = c.url()),
                    Some(c) => c.url(),
                    None => t!("state-not-connected").into(),
                };
                if asking {
                    tip.push_str(&format!("\n{}", t!("tab-asking")));
                }
                if waiting > 0 && !sel {
                    tip.push_str(&format!("\n{}", t!("tab-waiting", count = waiting)));
                }
                // Background transfers still running: their count on the tab.
                let badge = if asking { Some("?".to_string()) } else { (waiting > 0 && !sel).then(|| waiting.to_string()) };
                Tab { label, tip: Some(tip), badge, ..Default::default() }
            })
            .collect();
        let mut add = false;
        let mut close = None;
        ui.horizontal(|ui| {
            let out = TabStrip::new("ftp-tabs", accent).widths(90.0, 240.0).reserve(40.0).show(ui, &tabs, self.active);
            let mut pick = None;
            for e in &out.events {
                match *e {
                    TabEvent::Swap(a, b) => {
                        self.tabs.swap(a, b);
                        self.active = rivet_look::tabdrag::follow(self.active, a, b);
                    }
                    TabEvent::Close(i) => close = Some(i),
                    TabEvent::Select(i) => pick = Some(i),
                    TabEvent::Keep(_) => {}
                }
            }
            if let Some(i) = pick {
                self.switch_tab(i);
            }
            if ui.button("+").on_hover_text(self.tip(t!("tip-new-tab"), super::menus::Cmd::NewTab)).clicked() {
                add = true;
            }
        });
        if let Some(i) = close {
            self.close_tab(i);
        } else if add {
            self.new_tab();
        }
    }
}
