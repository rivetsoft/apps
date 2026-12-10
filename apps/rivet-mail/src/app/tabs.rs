//! Tabs and splits. Each tab holds one or more splits, and each split is a mailbox, a folder, a
//! search, a conversation or a draft, with its list and reading pane. The tab strip is
//! rivet-look's `tabs`; how splits are arranged and moved between is its `panes`.
//!
//! The focused split of the open tab is the window's own state (`MailApp`'s fields), so the
//! toolbar, the folders, the keys and the menus all work on it as before. Every other split is
//! kept in a [`Pane`] and swapped in only while it's drawn or something arrives for it.

use eframe::egui::{self, Color32, Key, Modifiers};
use rivet_look::panes::{self, Layout};
use rivet_look::tabdrag;
use rivet_look::tabs::{Tab, TabEvent, TabStrip};

use super::composer::Composer;
use super::{Conv, Hits, MailApp, OpenConv, bulk, folders, sorting};

/// The most splits in one tab: past that, a list and a conversation no longer fit.
pub(super) const MOST: usize = 4;

/// A split that isn't the one with the keyboard: what `MailApp` holds for the focused one.
#[derive(Default)]
pub(super) struct Pane {
    acct: usize,
    folder: String,
    convs: Vec<Conv>,
    convs_for: Option<(usize, String, u64, String, sorting::View)>,
    selected: Option<u64>,
    open: Option<OpenConv>,
    query: String,
    searched: Option<(String, Vec<Hits>)>,
    combined: Option<folders::Combined>,
    asked: String,
    composer: Option<Composer>,
    quick: String,
    conv_offset: f32,
    scroll_back: Option<(u64, f32)>,
    view: sorting::View,
    read_due: Option<(u64, std::time::Instant)>,
    picks: bulk::Picks,
    pending: Option<u64>,
    lone: bool,
}

/// A tab: its splits, which has the keyboard, and how they're arranged.
pub(super) struct MailTab {
    pub panes: Vec<Pane>,
    pub focus: usize,
    pub layout: Layout,
}

impl MailTab {
    pub fn new(p: Pane) -> MailTab {
        MailTab { panes: vec![p], focus: 0, layout: Layout::SideBySide }
    }
}

impl MailApp {
    /// Trade the focused split's state for `p`'s.
    fn swap_pane(&mut self, p: &mut Pane) {
        use std::mem::swap;
        swap(&mut self.acct, &mut p.acct);
        swap(&mut self.folder, &mut p.folder);
        swap(&mut self.convs, &mut p.convs);
        swap(&mut self.convs_for, &mut p.convs_for);
        swap(&mut self.selected, &mut p.selected);
        swap(&mut self.open, &mut p.open);
        swap(&mut self.query, &mut p.query);
        swap(&mut self.searched, &mut p.searched);
        swap(&mut self.combined, &mut p.combined);
        swap(&mut self.asked, &mut p.asked);
        swap(&mut self.composer, &mut p.composer);
        swap(&mut self.quick, &mut p.quick);
        swap(&mut self.conv_offset, &mut p.conv_offset);
        swap(&mut self.scroll_back, &mut p.scroll_back);
        swap(&mut self.view, &mut p.view);
        swap(&mut self.read_due, &mut p.read_due);
        swap(&mut self.bulk.picks, &mut p.picks);
        swap(&mut self.pending, &mut p.pending);
        swap(&mut self.lone, &mut p.lone);
    }

    fn swap_slot(&mut self, t: usize, i: usize) {
        let mut p = std::mem::take(&mut self.tabs[t].panes[i]);
        self.swap_pane(&mut p);
        self.tabs[t].panes[i] = p;
    }

    fn here_slot(&self) -> (usize, usize) {
        (self.active, self.tabs[self.active].focus)
    }

    /// Run `f` with split `i` of tab `t` as the window's state, then put it back.
    pub(super) fn with_pane<R>(&mut self, t: usize, i: usize, f: impl FnOnce(&mut MailApp) -> R) -> R {
        if (t, i) == self.here_slot() {
            return f(self);
        }
        self.swap_slot(t, i);
        let r = f(self);
        self.swap_slot(t, i);
        r
    }

    /// Every split, the focused one too, as (tab, split).
    pub(super) fn all_panes(&self) -> Vec<(usize, usize)> {
        self.tabs.iter().enumerate().flat_map(|(t, tab)| (0..tab.panes.len()).map(move |i| (t, i))).collect()
    }

    /// Give split `i` of tab `t` the keyboard.
    pub(super) fn focus_pane(&mut self, t: usize, i: usize) {
        if (t, i) == self.here_slot() || t >= self.tabs.len() || i >= self.tabs[t].panes.len() {
            return;
        }
        let (a, f) = self.here_slot();
        self.swap_slot(a, f);
        if t != a {
            self.pane_rects.clear();
        }
        self.active = t;
        self.tabs[t].focus = i;
        self.swap_slot(t, i);
        self.find = false;
    }

    /// A split showing what the focused one shows, with nothing open.
    fn pane_here(&self, list: bool) -> Pane {
        let mut p = Pane { acct: self.acct, folder: self.folder.clone(), combined: self.combined, view: self.view, ..Default::default() };
        if list {
            p.convs = self.convs.clone();
            p.convs_for = self.convs_for.clone();
            p.query = self.query.clone();
            p.searched = self.searched.clone();
            p.asked = self.asked.clone();
        }
        p
    }

    /// A new tab after the open one; `go` opens it.
    fn add_tab(&mut self, p: Pane, go: bool) -> usize {
        let at = self.active + 1;
        self.tabs.insert(at, MailTab::new(p));
        if go {
            self.focus_pane(at, 0);
        }
        at
    }

    pub(super) fn new_tab(&mut self) {
        let p = self.pane_here(false);
        self.add_tab(p, true);
    }

    /// A conversation in a tab of its own, behind the open one (a middle-click in the list).
    pub(super) fn conv_in_tab(&mut self, key: u64) {
        let mut p = self.pane_here(true);
        p.lone = true;
        let t = self.add_tab(p, false);
        self.with_pane(t, 0, |a| a.select(Some(key)));
    }

    /// A folder in a tab of its own, behind the open one (a middle-click in the folders).
    pub(super) fn folder_in_tab(&mut self, ai: usize, name: String) {
        let p = self.pane_here(false);
        let t = self.add_tab(p, false);
        self.with_pane(t, 0, |a| a.open_folder(ai, name));
    }

    pub(super) fn combined_in_tab(&mut self, c: folders::Combined) {
        let p = self.pane_here(false);
        let t = self.add_tab(p, false);
        self.with_pane(t, 0, |a| a.show_combined_view(c));
    }

    /// Close a tab; what's being written in it is kept as a draft. The last tab stays.
    pub(super) fn close_tab(&mut self, t: usize) {
        if self.tabs.len() < 2 || t >= self.tabs.len() {
            return;
        }
        for i in 0..self.tabs[t].panes.len() {
            self.with_pane(t, i, |a| a.leave_composer(true));
        }
        if t == self.active {
            let next = if t + 1 < self.tabs.len() { t + 1 } else { t - 1 };
            self.focus_pane(next, self.tabs[next].focus);
        }
        self.tabs.remove(t);
        if self.active > t {
            self.active -= 1;
        }
    }

    pub(super) fn go_tab(&mut self, by: i32) {
        let to = panes::step(self.active, self.tabs.len(), by);
        self.focus_pane(to, self.tabs[to].focus);
    }

    /// Ctrl+1 to Ctrl+8 open that tab, Ctrl+9 the last.
    pub(super) fn tab_number(&mut self, n: usize) {
        let to = if n >= 9 { self.tabs.len() - 1 } else { n - 1 };
        if to < self.tabs.len() {
            self.focus_pane(to, self.tabs[to].focus);
        }
    }

    pub(super) fn can_split(&self) -> bool {
        !self.accounts.is_empty() && self.tabs[self.active].panes.len() < MOST
    }

    pub(super) fn splits(&self) -> usize {
        self.tabs[self.active].panes.len()
    }

    /// A new split beside the focused one (right or down), showing the same list.
    pub(super) fn split(&mut self, layout: Layout) {
        if !self.can_split() {
            return;
        }
        let a = self.active;
        let p = self.pane_here(true);
        let at = self.tabs[a].focus + 1;
        self.tabs[a].panes.insert(at, p);
        self.tabs[a].layout = layout;
        self.focus_pane(a, at);
    }

    /// Close the focused split; what's being written in it is kept as a draft.
    pub(super) fn close_split(&mut self) {
        let a = self.active;
        let n = self.tabs[a].panes.len();
        if n < 2 {
            return;
        }
        let f = self.tabs[a].focus;
        self.leave_composer(true);
        self.focus_pane(a, if f + 1 < n { f + 1 } else { f - 1 });
        self.tabs[a].panes.remove(f);
        if self.tabs[a].focus > f {
            self.tabs[a].focus -= 1;
        }
        self.pane_rects.clear();
    }

    /// F3 and Shift+F3, as Files' F3: split when there's one, close the split when there are more.
    fn toggle_split(&mut self, layout: Layout) {
        if self.splits() > 1 { self.close_split() } else { self.split(layout) }
    }

    pub(super) fn step_split(&mut self, by: i32) {
        let a = self.active;
        let to = panes::step(self.tabs[a].focus, self.tabs[a].panes.len(), by);
        self.focus_pane(a, to);
    }

    /// Trade places with the next split (`by` 1) or the one before (-1).
    pub(super) fn move_split(&mut self, by: i32) {
        let a = self.active;
        let f = self.tabs[a].focus;
        if let Some(to) = panes::swap_with(f, self.tabs[a].panes.len(), by) {
            self.tabs[a].panes.swap(f, to);
            self.tabs[a].focus = to;
            self.pane_rects.clear();
        }
    }

    pub(super) fn set_layout(&mut self, l: Layout) {
        let a = self.active;
        self.tabs[a].layout = l;
        self.pane_rects.clear();
    }

    pub(super) fn layout(&self) -> Layout {
        self.tabs[self.active].layout
    }

    /// A conversation a brought-back tab had open, once its list is read.
    pub(super) fn take_pending(&mut self) {
        if let Some(k) = self.pending
            && self.conv(k).is_some()
        {
            self.pending = None;
            self.select(Some(k));
        }
    }

    /// What the focused split shows, in a word or two: its draft, conversation, search or folder.
    fn pane_label(&self) -> String {
        if let Some(c) = self.composer.as_ref().filter(|c| c.conv.is_none() && !c.popped) {
            let s = c.draft.subject.trim();
            return if s.is_empty() { "New Message".into() } else { s.to_string() };
        }
        // A tab opened for one conversation is named for it; any other for its folder or search.
        if self.lone
            && let Some(c) = self.open.as_ref().and_then(|o| self.conv(o.key))
        {
            return if c.subject.is_empty() { "(No subject)".into() } else { c.subject.clone() };
        }
        if !self.query.trim().is_empty() {
            return self.query.trim().to_string();
        }
        if let Some(c) = self.combined {
            return c.label().to_string();
        }
        match self.view {
            sorting::View::Kind(rivet_mailbox::sort::Kind::Newsletter) => return "Newsletters".into(),
            sorting::View::Kind(rivet_mailbox::sort::Kind::Promotion) => return "Promotions".into(),
            _ => {}
        }
        self.caches.get(self.acct).and_then(|c| c.find(&self.folder).map(|i| c.folders[i].folder.shown())).unwrap_or_else(|| self.folder.clone())
    }

    /// The strip of tabs over the lists, once there are two.
    pub(super) fn tab_bar(&mut self, ui: &mut egui::Ui, v: &egui::Visuals, accent: Color32) {
        let mut tabs = Vec::new();
        for t in 0..self.tabs.len() {
            let f = self.tabs[t].focus;
            let n = self.tabs[t].panes.len();
            let label = self.with_pane(t, f, |a| a.pane_label());
            let dirty = (0..n).any(|i| self.with_pane(t, i, |a| a.composer.is_some()));
            tabs.push(Tab { label, dirty, badge: (n > 1).then(|| n.to_string()), ..Default::default() });
        }
        let mut new = false;
        let out = egui::Panel::top("mail-tabs")
            .show_separator_line(false)
            .frame(egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin::symmetric(6, 2)))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let out = TabStrip::new("mail-tabs", accent).widths(120.0, 240.0).reserve(40.0).show(ui, &tabs, self.active);
                    new = ui.button("+").on_hover_text("New tab (Ctrl+T)").clicked();
                    out
                })
                .inner
            })
            .inner;
        for e in &out.events {
            match *e {
                TabEvent::Swap(a, b) => {
                    self.tabs.swap(a, b);
                    self.active = tabdrag::follow(self.active, a, b);
                }
                TabEvent::Select(i) => self.focus_pane(i, self.tabs[i].focus),
                TabEvent::Close(_) | TabEvent::Keep(_) => {}
            }
        }
        if let Some(i) = out.events.iter().find_map(|e| if let TabEvent::Close(i) = *e { Some(i) } else { None }) {
            self.close_tab(i);
        }
        if new {
            self.new_tab();
        }
    }

    /// A press in a split gives it the keyboard before anything in it reacts.
    pub(super) fn split_follow_pointer(&mut self, ctx: &egui::Context) {
        if self.splits() < 2 || self.prefs.is_some() || self.setup.is_some() {
            return;
        }
        let (pressed, pos) = ctx.input(|i| (i.pointer.any_pressed(), i.pointer.interact_pos()));
        let Some(p) = pos.filter(|_| pressed) else { return };
        if let Some(i) = self.pane_rects.iter().position(|r| r.is_some_and(|r| r.contains(p))) {
            self.focus_pane(self.active, i);
        }
    }

    /// The splits of the open tab, each a card with its list and reading pane.
    pub(super) fn split_panes(&mut self, ui: &mut egui::Ui, v: &egui::Visuals, accent: Color32) {
        let ctx = ui.ctx().clone();
        let retro = rivet_look::style::retro(&ctx);
        let radius = panes::radius(&ctx);
        let frame = egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin { left: 0, right: 6, top: 4, bottom: 6 });
        egui::CentralPanel::default().frame(frame).show(ui, |ui| {
            let area = ui.available_rect_before_wrap();
            let a = self.active;
            let (n, focus, layout) = (self.tabs[a].panes.len(), self.tabs[a].focus, self.tabs[a].layout);
            let rects = layout.rects(area, n, focus, panes::GAP);
            for (i, r) in rects.iter().enumerate() {
                let Some(r) = *r else { continue };
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r).id_salt(("mail-split", i)));
                child.set_clip_rect(r.intersect(ui.clip_rect()));
                self.with_pane(a, i, |app| {
                    app.refresh_convs();
                    app.take_pending();
                    app.pane_body(&mut child, v, accent, Some((i, radius)));
                });
                panes::edge(ui.painter(), r, v, accent, retro, i == focus, true);
            }
            self.pane_rects = rects;
        });
    }

    /// Splits' and tabs' keys, as in Files and Terminal.
    pub(super) fn tab_keys(&mut self, ctx: &egui::Context) {
        if self.prefs.is_some() || self.setup.is_some() || self.remove_ask.is_some() {
            return;
        }
        let c = Modifiers::CTRL;
        let cs = Modifiers::CTRL | Modifiers::SHIFT;
        let csa = cs | Modifiers::ALT;
        let sh = Modifiers::SHIFT;
        let none = Modifiers::NONE;
        type Act = fn(&mut MailApp);
        let table: &[(Modifiers, &[Key], Act)] = &[
            (c, &[Key::T], |a| a.new_tab()),
            (c, &[Key::W], |a| a.close_tab(a.active)),
            (cs, &[Key::Tab], |a| a.go_tab(-1)),
            (c, &[Key::Tab], |a| a.go_tab(1)),
            (none, &[Key::F3], |a| a.toggle_split(Layout::SideBySide)),
            (sh, &[Key::F3], |a| a.toggle_split(Layout::Stacked)),
            (cs, &[Key::Enter], |a| a.split(Layout::SideBySide)),
            (cs, &[Key::W], |a| a.close_split()),
            (none, &[Key::F6], |a| a.step_split(1)),
            (sh, &[Key::F6], |a| a.step_split(-1)),
            (cs, &[Key::CloseBracket, Key::CloseCurlyBracket], |a| a.step_split(1)),
            (cs, &[Key::OpenBracket, Key::OpenCurlyBracket], |a| a.step_split(-1)),
            (csa, &[Key::Period], |a| a.move_split(1)),
            (csa, &[Key::Comma], |a| a.move_split(-1)),
        ];
        for (mods, keys, act) in table {
            if take(ctx, *mods, keys) {
                act(self);
            }
        }
        let digits = [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6, Key::Num7, Key::Num8, Key::Num9];
        for (n, k) in digits.iter().enumerate() {
            if take(ctx, c, &[*k]) {
                self.tab_number(n + 1);
            }
        }
    }

    /// The open tabs, for the settings file: `tabs` and `tab`.
    pub(super) fn keep_tabs(&mut self) {
        let (a, f) = self.here_slot();
        let mut text = Vec::new();
        for t in 0..self.tabs.len() {
            let mut panes = Vec::new();
            for i in 0..self.tabs[t].panes.len() {
                let here = (t, i) == (a, f);
                let p = &self.tabs[t].panes[i];
                let (acct, folder, combined, query, open, lone) = if here {
                    (self.acct, &self.folder, self.combined, &self.query, self.open.as_ref().map(|o| o.key).or(self.pending), self.lone)
                } else {
                    (p.acct, &p.folder, p.combined, &p.query, p.open.as_ref().map(|o| o.key).or(p.pending), p.lone)
                };
                let id = self.accounts.get(acct).map(|x| x.id.as_str()).unwrap_or("");
                let c = combined.and_then(|c| folders::Combined::ALL.iter().position(|x| *x == c)).map(|n| n.to_string()).unwrap_or_default();
                let k = open.map(|k| k.to_string()).unwrap_or_default();
                panes.push([id, folder.as_str(), c.as_str(), query.trim(), k.as_str(), if lone { "1" } else { "" }].map(esc).join(","));
            }
            text.push(format!("{}|{}", self.tabs[t].layout.key(), panes.join("|")));
        }
        let many = self.tabs.len() > 1 || self.splits() > 1;
        self.s.tabs = if many { text.join(";") } else { String::new() };
        self.s.tab = if many { self.active } else { 0 };
    }

    /// Bring back the tabs kept by `keep_tabs`.
    pub(super) fn bring_back_tabs(&mut self) {
        let mut tabs = Vec::new();
        for t in self.s.tabs.split(';').filter(|t| !t.is_empty()) {
            let mut parts = t.split('|');
            let layout = parts.next().and_then(Layout::parse).unwrap_or(Layout::SideBySide);
            let mut panes = Vec::new();
            for p in parts {
                let f: Vec<String> = p.split(',').map(unesc).collect();
                let get = |i: usize| f.get(i).cloned().unwrap_or_default();
                let acct = self.accounts.iter().position(|a| a.id == get(0));
                let mut pane = Pane { acct: acct.unwrap_or(0), folder: if acct.is_some() { get(1) } else { "INBOX".into() }, ..Default::default() };
                pane.combined = get(2).parse::<usize>().ok().and_then(|n| folders::Combined::ALL.get(n).copied()).filter(|_| self.show_combined());
                if let Some(c) = pane.combined {
                    pane.view = c.view();
                }
                pane.query = get(3);
                pane.pending = get(4).parse().ok();
                pane.lone = get(5) == "1";
                panes.push(pane);
            }
            if !panes.is_empty() {
                tabs.push(MailTab { panes, focus: 0, layout });
            }
        }
        if tabs.is_empty() {
            return;
        }
        self.active = self.s.tab.min(tabs.len() - 1);
        self.tabs = tabs;
        let mut first = std::mem::take(&mut self.tabs[self.active].panes[0]);
        self.swap_pane(&mut first);
    }

    /// Leave every split's draft as a draft (closing the window).
    pub(super) fn leave_all_composers(&mut self) {
        for (t, i) in self.all_panes() {
            self.with_pane(t, i, |a| a.leave_composer(false));
        }
    }
}

/// `mods`+one of `keys`, exactly those modifiers, by the key or its place on the keyboard.
fn take(ctx: &egui::Context, mods: Modifiers, keys: &[Key]) -> bool {
    ctx.input_mut(|i| {
        let at = i.events.iter().position(|e| match e {
            egui::Event::Key { key, physical_key, pressed: true, modifiers, .. } => {
                let m = Modifiers { command: false, mac_cmd: false, ..*modifiers };
                m == mods && (keys.contains(key) || physical_key.is_some_and(|p| keys.contains(&p)))
            }
            _ => false,
        });
        at.map(|k| i.events.remove(k)).is_some()
    })
}

fn esc(s: &str) -> String {
    s.replace('%', "%25").replace(',', "%2C").replace('|', "%7C").replace(';', "%3B").replace('\n', "%0A")
}

fn unesc(s: &str) -> String {
    s.replace("%0A", "\n").replace("%3B", ";").replace("%7C", "|").replace("%2C", ",").replace("%25", "%")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> MailApp {
        let mut app = crate::app::tests::sample_app();
        app.refresh_convs();
        app
    }

    #[test]
    fn splits_keep_their_own_folder_and_conversation() {
        let mut app = app();
        let first = app.convs[0].key;
        app.select(Some(first));
        app.split(Layout::SideBySide);
        assert_eq!(app.splits(), 2);
        assert_eq!(app.tabs[0].focus, 1);
        assert!(app.open.is_none(), "a new split opens nothing");
        let sent = app.caches[0].by_role(rivet_mailbox::imap::Role::Sent).map(|i| app.caches[0].folders[i].folder.name.clone()).unwrap();
        app.open_folder(0, sent.clone());
        app.step_split(1);
        assert_eq!(app.tabs[0].focus, 0);
        assert_eq!(app.folder, "INBOX");
        assert_eq!(app.open.as_ref().map(|o| o.key), Some(first));
        app.step_split(1);
        assert_eq!(app.folder, sent);
        app.close_split();
        assert_eq!(app.splits(), 1);
        assert_eq!(app.open.as_ref().map(|o| o.key), Some(first));
    }

    #[test]
    fn tabs_open_close_and_follow_a_drag() {
        let mut app = app();
        let key = app.convs[1].key;
        app.conv_in_tab(key);
        assert_eq!(app.tabs.len(), 2);
        assert_eq!(app.active, 0, "a middle-click opens it behind");
        assert!(app.open.is_none());
        app.go_tab(1);
        assert_eq!(app.open.as_ref().map(|o| o.key), Some(key));
        app.new_tab();
        assert_eq!((app.tabs.len(), app.active), (3, 2));
        app.tab_number(1);
        assert_eq!(app.active, 0);
        app.tab_number(9);
        assert_eq!(app.active, 2);
        app.close_tab(2);
        assert_eq!((app.tabs.len(), app.active), (2, 1));
        assert_eq!(app.open.as_ref().map(|o| o.key), Some(key));
        app.close_tab(0);
        app.close_tab(0);
        assert_eq!(app.tabs.len(), 1, "the last tab stays");
    }

    #[test]
    fn tabs_come_back_as_they_were_left() {
        let mut app = app();
        let key = app.convs[0].key;
        app.conv_in_tab(key);
        app.split(Layout::Stacked);
        app.query = "lunch, friday".into();
        app.keep_tabs();
        assert!(!app.s.tabs.is_empty());
        let mut back = crate::app::tests::sample_app();
        back.s.tabs = app.s.tabs.clone();
        back.s.tab = 1;
        back.bring_back_tabs();
        assert_eq!(back.tabs.len(), 2);
        assert_eq!(back.active, 1);
        assert_eq!(back.splits(), 1);
        assert_eq!(back.pending, Some(key));
        back.refresh_convs();
        back.take_pending();
        assert_eq!(back.open.as_ref().map(|o| o.key), Some(key));
        back.go_tab(1);
        assert_eq!((back.active, back.splits()), (0, 2));
        assert_eq!(back.tabs[0].layout, Layout::Stacked);
        back.step_split(1);
        assert_eq!(back.query, "lunch, friday");
    }
}
