//! Tabs and split panes in the reading area. The sidebar and the list are the window's, one of
//! each; tabs and panes only hold conversations. A double-click in the list opens a conversation
//! in a tab of its own, and Split shows the conversations picked in the list (or a tab) side by
//! side, each pane with its own header, messages and reply box. The tab strip is rivet-look's
//! `tabs`; the panes are its `panes`, resized by dragging the gaps between them.
//!
//! The focused pane of the open tab is the window's own state (`MailApp`'s fields), so the
//! toolbar, the keys and the menus work on it as before. Every other pane is kept in a [`Reader`]
//! and swapped in only while it's drawn or something arrives for it.

use eframe::egui::{self, Color32, Key, Modifiers, Vec2};
use rivet_look::fonts::ui_font;
use rivet_look::glyphs::Glyph;
use rivet_look::panes;
use rivet_look::tabdrag;
use rivet_look::tabs::{Tab, TabEvent, TabStrip};

use super::composer::Composer;
use super::{Conv, MailApp, OpenConv, sorting};

/// The most panes in one tab: past that, a conversation no longer fits beside the others.
pub(super) const MOST: usize = 4;

/// The narrowest a pane can be dragged to.
const LEAST: f32 = 260.0;

/// Closed tabs Ctrl+Shift+T can bring back.
const REMEMBERED: usize = 10;

/// Where a conversation was opened from: its account, folder and what the list showed.
pub(super) type Home = (usize, String, sorting::View);

/// A pane that doesn't have the keyboard: what `MailApp` holds for the focused one.
#[derive(Default)]
pub(super) struct Reader {
    selected: Option<u64>,
    open: Option<OpenConv>,
    home: Option<Home>,
    kept: Option<(u64, u64, Option<Conv>)>,
    composer: Option<Composer>,
    quick: String,
    conv_offset: f32,
    scroll_back: Option<(u64, f32)>,
    read_due: Option<(u64, std::time::Instant)>,
}

/// A tab: its panes, which has the keyboard, and each one's share of the width.
pub(super) struct MailTab {
    pub panes: Vec<Reader>,
    pub focus: usize,
    pub shares: Vec<f32>,
}

impl MailTab {
    pub fn new(r: Reader) -> MailTab {
        MailTab { panes: vec![r], focus: 0, shares: panes::even(1) }
    }
}

impl MailApp {
    /// Trade the focused pane's state for `r`'s.
    fn swap_reader(&mut self, r: &mut Reader) {
        use std::mem::swap;
        swap(&mut self.selected, &mut r.selected);
        swap(&mut self.open, &mut r.open);
        swap(&mut self.home, &mut r.home);
        swap(&mut self.kept, &mut r.kept);
        swap(&mut self.composer, &mut r.composer);
        swap(&mut self.quick, &mut r.quick);
        swap(&mut self.conv_offset, &mut r.conv_offset);
        swap(&mut self.scroll_back, &mut r.scroll_back);
        swap(&mut self.read_due, &mut r.read_due);
    }

    fn swap_slot(&mut self, t: usize, i: usize) {
        let mut r = std::mem::take(&mut self.tabs[t].panes[i]);
        self.swap_reader(&mut r);
        self.tabs[t].panes[i] = r;
    }

    fn here_slot(&self) -> (usize, usize) {
        (self.active, self.tabs[self.active].focus)
    }

    /// Run `f` with pane `i` of tab `t` as the window's state, then put it back.
    pub(super) fn with_pane<R>(&mut self, t: usize, i: usize, f: impl FnOnce(&mut MailApp) -> R) -> R {
        if (t, i) == self.here_slot() {
            return f(self);
        }
        self.swap_slot(t, i);
        let r = f(self);
        self.swap_slot(t, i);
        r
    }

    /// Every pane, the focused one too, as (tab, pane).
    pub(super) fn all_panes(&self) -> Vec<(usize, usize)> {
        self.tabs.iter().enumerate().flat_map(|(t, tab)| (0..tab.panes.len()).map(move |i| (t, i))).collect()
    }

    /// Give pane `i` of tab `t` the keyboard.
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
    }

    /// The open conversation is in the list, or kept from where it was opened.
    pub(super) fn in_list(&self, key: u64) -> bool {
        self.convs.iter().any(|c| c.key == key)
    }

    /// Keep the open conversation's place in its own folder up to date once the list no
    /// longer shows it, so it can still be read, answered and changed from its tab or pane.
    pub(super) fn keep_conv(&mut self) {
        let Some(key) = self.selected else {
            self.kept = None;
            return;
        };
        if self.in_list(key) || self.kept.as_ref().is_some_and(|(v, k, _)| *v == self.version && *k == key) {
            return;
        }
        let Some((ai, folder, view)) = self.home.clone() else { return };
        let searched = self.searched.take();
        let conv = self.convs_in(ai, &folder, view, false).into_iter().find(|c| c.key == key);
        self.searched = searched;
        self.kept = Some((self.version, key, conv));
    }

    /// Open a conversation from `home` in the focused pane, whether the list shows it or not.
    fn open_from(&mut self, key: u64, home: Option<Home>) {
        if !self.in_list(key) {
            self.selected = Some(key);
            self.home = home;
            self.kept = None;
            self.keep_conv();
        }
        self.select(Some(key));
    }

    /// The list moved to another folder or view: a lone pane follows it and shows nothing, while
    /// tabs and panes keep their conversations.
    pub(super) fn list_moved(&mut self) {
        if self.tabs.len() == 1 && self.splits() == 1 {
            self.select(None);
        }
    }

    /// The account the open conversation is in.
    pub(super) fn open_acct(&self) -> usize {
        self.selected.and_then(|k| self.conv(k)).map(|c| c.acct).unwrap_or(self.acct)
    }

    fn add_tab(&mut self, go: bool) -> usize {
        let at = self.active + 1;
        self.tabs.insert(at, MailTab::new(Reader::default()));
        if go {
            self.focus_pane(at, 0);
        }
        at
    }

    /// A conversation in a tab of its own: opened (a double-click), or behind the open one (a
    /// middle-click). With nothing open, the open tab takes it.
    pub(super) fn conv_in_tab(&mut self, key: u64, go: bool) {
        if self.selected.is_none() && self.open.is_none() && self.composer.is_none() && self.splits() == 1 {
            self.select(Some(key));
            return;
        }
        let home = self.conv(key).map(|_| (self.acct, self.folder.clone(), self.view));
        let t = self.add_tab(go);
        self.with_pane(t, 0, |a| a.open_from(key, home));
    }

    /// A double-click in the list (or the row menu's Open in New Tab): the click before it
    /// showed the conversation in the open tab, which goes back to what it showed (`before`),
    /// and the conversation opens in a tab of its own. A tab that showed nothing keeps it.
    pub(super) fn double_clicked(&mut self, key: u64, before: Option<u64>) {
        let Some(b) = before else { return };
        if b != key {
            self.select(Some(b));
        }
        self.conv_in_tab(key, true);
    }

    /// Close a tab; a reply being written in it is kept as a draft. The last tab stays.
    pub(super) fn close_tab(&mut self, t: usize) {
        if self.tabs.len() < 2 || t >= self.tabs.len() {
            return;
        }
        let mut gone = Vec::new();
        for i in 0..self.tabs[t].panes.len() {
            if let Some(k) = self.with_pane(t, i, |a| {
                a.leave_composer(true);
                a.selected.map(|k| (k, a.home.clone()))
            }) {
                gone.push(k);
            }
        }
        if !gone.is_empty() {
            self.closed.push(gone);
            if self.closed.len() > REMEMBERED {
                self.closed.remove(0);
            }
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

    /// Ctrl+Shift+T: the last tab closed comes back, after the open one.
    pub(super) fn reopen_tab(&mut self) {
        let Some(gone) = self.closed.pop() else { return };
        let t = self.add_tab(true);
        for (i, (key, home)) in gone.into_iter().enumerate().take(MOST) {
            if i > 0 {
                self.tabs[t].panes.push(Reader::default());
            }
            self.with_pane(t, i, |a| a.open_from(key, home));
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

    pub(super) fn splits(&self) -> usize {
        self.tabs[self.active].panes.len()
    }

    /// The conversations picked in the list, when Split can show them side by side.
    pub(super) fn split_picks(&self) -> Option<Vec<u64>> {
        let picks = &self.bulk.picks.keys;
        let matching = self.bulk.matching.as_ref().is_some_and(|m| m.on);
        (!matching && (2..=MOST).contains(&picks.len())).then(|| picks.clone())
    }

    /// Show these conversations side by side in the open tab, in place of what it showed.
    /// Replies being written there are kept as drafts.
    pub(super) fn split_convs(&mut self, keys: &[u64]) {
        if !(2..=MOST).contains(&keys.len()) {
            return;
        }
        let homes: Vec<Option<Home>> = keys.iter().map(|k| if self.in_list(*k) { None } else { self.kept_home(*k) }).collect();
        self.clear_picks();
        let a = self.active;
        for i in 0..self.tabs[a].panes.len() {
            self.with_pane(a, i, |x| x.leave_composer(true));
        }
        self.tabs[a].panes = (0..keys.len()).map(|_| Reader::default()).collect();
        self.tabs[a].focus = 0;
        self.tabs[a].shares = panes::even(keys.len());
        self.selected = None;
        self.open = None;
        self.open_from(keys[0], homes[0].clone());
        for i in 1..keys.len() {
            let home = homes[i].clone();
            self.with_pane(a, i, |x| x.open_from(keys[i], home));
        }
        self.pane_rects.clear();
    }

    /// Where a conversation the focused pane shows away from the list was opened from.
    fn kept_home(&self, key: u64) -> Option<Home> {
        (self.selected == Some(key)).then(|| self.home.clone()).flatten()
    }

    /// The right-clicked conversation beside the one that was open before the click.
    pub(super) fn split_beside(&mut self, before: Option<u64>, key: u64) {
        let Some(b) = before.filter(|b| *b != key) else { return };
        if self.splits() >= MOST {
            return;
        }
        self.select(Some(b));
        let a = self.active;
        let at = self.tabs[a].focus + 1;
        let home = (self.acct, self.folder.clone(), self.view);
        self.tabs[a].panes.insert(at, Reader::default());
        self.tabs[a].shares = panes::even(self.tabs[a].panes.len());
        self.focus_pane(a, at);
        self.open_from(key, Some(home));
        self.pane_rects.clear();
    }

    /// A tab's Split: its panes join the open tab's, beside the focused one.
    pub(super) fn split_tab(&mut self, t: usize) {
        let a = self.active;
        if t == a || t >= self.tabs.len() || self.tabs[a].panes.len() + self.tabs[t].panes.len() > MOST {
            return;
        }
        let moved = std::mem::take(&mut self.tabs[t].panes);
        let at = self.tabs[a].focus + 1;
        self.tabs[a].panes.splice(at..at, moved);
        self.tabs[a].shares = panes::even(self.tabs[a].panes.len());
        self.tabs.remove(t);
        if self.active > t {
            self.active -= 1;
        }
        self.pane_rects.clear();
    }

    pub(super) fn can_split_tab(&self, t: usize) -> bool {
        t != self.active && t < self.tabs.len() && self.splits() + self.tabs[t].panes.len() <= MOST
    }

    /// Close pane `i` of the open tab; a reply being written in it is kept as a draft.
    pub(super) fn close_pane(&mut self, i: usize) {
        let a = self.active;
        let n = self.tabs[a].panes.len();
        if n < 2 || i >= n {
            return;
        }
        self.with_pane(a, i, |x| x.leave_composer(true));
        if self.tabs[a].focus == i {
            self.focus_pane(a, if i + 1 < n { i + 1 } else { i - 1 });
        }
        self.tabs[a].panes.remove(i);
        if self.tabs[a].focus > i {
            self.tabs[a].focus -= 1;
        }
        self.tabs[a].shares = panes::even(n - 1);
        self.pane_rects.clear();
    }

    pub(super) fn step_split(&mut self, by: i32) {
        let a = self.active;
        let to = panes::step(self.tabs[a].focus, self.tabs[a].panes.len(), by);
        self.focus_pane(a, to);
    }

    /// What the focused pane shows, in a few words: its new message, or its conversation.
    fn pane_label(&self) -> String {
        if let Some(c) = self.composer.as_ref().filter(|c| c.conv.is_none() && !c.popped) {
            let s = c.draft.subject.trim();
            return if s.is_empty() { "New Message".into() } else { s.to_string() };
        }
        match self.selected.and_then(|k| self.conv(k)) {
            Some(c) if c.subject.is_empty() => "(No subject)".into(),
            Some(c) => c.subject.clone(),
            None => "New Tab".into(),
        }
    }

    /// The strip of tabs over the reading area, once there are two.
    pub(super) fn tab_bar(&mut self, ui: &mut egui::Ui, v: &egui::Visuals, accent: Color32) {
        let mut tabs = Vec::new();
        for t in 0..self.tabs.len() {
            let f = self.tabs[t].focus;
            let n = self.tabs[t].panes.len();
            let label = self.with_pane(t, f, |a| {
                a.keep_conv();
                a.pane_label()
            });
            let dirty = (0..n).any(|i| self.with_pane(t, i, |a| a.composer.is_some()));
            tabs.push(Tab { label, dirty, badge: (n > 1).then(|| n.to_string()), ..Default::default() });
        }
        let out = egui::Panel::top("mail-tabs").show_separator_line(false).frame(egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin::symmetric(6, 2))).show(ui, |ui| TabStrip::new("mail-tabs", accent).widths(120.0, 240.0).show(ui, &tabs, self.active)).inner;
        let mut split = None;
        let mut close = None;
        for (i, r) in out.responses.iter().enumerate() {
            rivet_menu::context(r, |m| {
                if m.item("Split", "", self.can_split_tab(i)) {
                    split = Some(i);
                }
                if m.item("Close Tab", "Ctrl+W", true) {
                    close = Some(i);
                }
            });
        }
        for e in &out.events {
            match *e {
                TabEvent::Swap(a, b) => {
                    self.tabs.swap(a, b);
                    self.active = tabdrag::follow(self.active, a, b);
                }
                TabEvent::Select(i) => self.focus_pane(i, self.tabs[i].focus),
                TabEvent::Close(i) => close = Some(i),
                TabEvent::Keep(_) => {}
            }
        }
        if let Some(i) = split {
            self.split_tab(i);
        } else if let Some(i) = close {
            self.close_tab(i);
        }
    }

    /// A press in a pane gives it the keyboard before anything in it reacts.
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

    /// The reading area, right of the list: the open tab's one pane, or its panes side by side.
    pub(super) fn reading_area(&mut self, ui: &mut egui::Ui, v: &egui::Visuals, accent: Color32) {
        let a = self.active;
        let n = self.tabs[a].panes.len();
        let senders = self.view == sorting::View::Senders && self.searched.is_none();
        if n < 2 || self.many() || senders || self.accounts.is_empty() {
            self.pane_rects.clear();
            let frame = egui::Frame::NONE.fill(v.extreme_bg_color).inner_margin(egui::Margin { left: 18, right: 18, top: 12, bottom: 12 });
            let writing = self.composer.as_ref().is_some_and(|c| c.conv.is_none() && !c.popped);
            egui::CentralPanel::default().frame(frame).show(ui, |ui| {
                if self.accounts.is_empty() {
                    self.no_accounts(ui);
                } else if writing {
                    self.reader(ui, accent, false);
                } else if senders {
                    self.senders_view(ui);
                } else if self.many() {
                    self.selection_pane(ui);
                } else {
                    self.keep_conv();
                    self.reader(ui, accent, false);
                }
            });
            return;
        }
        let ctx = ui.ctx().clone();
        let retro = rivet_look::style::retro(&ctx);
        let radius = panes::radius(&ctx);
        let frame = egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin { left: 2, right: 6, top: 4, bottom: 6 });
        egui::CentralPanel::default().frame(frame).show(ui, |ui| {
            let area = ui.available_rect_before_wrap();
            let focus = self.tabs[a].focus;
            let mut shares = std::mem::take(&mut self.tabs[a].shares);
            let rects = panes::dividers(ui, egui::Id::unique(("mail-panes", a)), area, n, &mut shares, panes::GAP, LEAST);
            self.tabs[a].shares = shares;
            let mut close = None;
            for (i, r) in rects.iter().enumerate() {
                ui.painter().rect_filled(*r, radius, v.extreme_bg_color);
                let inner = r.shrink2(Vec2::new(14.0, 10.0));
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).id_salt(("mail-pane", i)).layout(egui::Layout::top_down(egui::Align::Min)));
                child.set_clip_rect(r.intersect(ui.clip_rect()));
                if self.with_pane(a, i, |app| {
                    app.keep_conv();
                    app.reader(&mut child, accent, true)
                }) {
                    close = Some(i);
                }
                panes::edge(ui.painter(), *r, v, accent, retro, i == focus, true);
            }
            self.pane_rects = rects.into_iter().map(Some).collect();
            if let Some(i) = close {
                self.close_pane(i);
            }
        });
    }

    /// One pane: a header with its conversation's subject and ×, when it's one of several
    /// (`head`), then the new message or the conversation. True when its × was pressed.
    fn reader(&mut self, ui: &mut egui::Ui, accent: Color32, head: bool) -> bool {
        let mut close = false;
        if head {
            let v = ui.visuals().clone();
            let label = self.pane_label();
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    close = rivet_look::toolbar::icon_button(ui, Glyph::Close, "×", "Close Pane (Ctrl+Shift+W)", true, false, true, Vec2::new(26.0, 24.0)).clicked();
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.add(egui::Label::new(egui::RichText::new(label).font(ui_font(16.0)).color(v.strong_text_color())).truncate());
                    });
                });
            });
            ui.add_space(6.0);
        }
        if self.composer.as_ref().is_some_and(|c| c.conv.is_none() && !c.popped) {
            self.composer_ui(ui, accent, super::Place::Panel);
        } else {
            self.conversation(ui, accent, head);
        }
        close
    }

    /// Tabs' and panes' keys, as in Files and Terminal.
    pub(super) fn tab_keys(&mut self, ctx: &egui::Context) {
        if self.prefs.is_some() || self.setup.is_some() || self.remove_ask.is_some() {
            return;
        }
        let c = Modifiers::CTRL;
        let cs = Modifiers::CTRL | Modifiers::SHIFT;
        let sh = Modifiers::SHIFT;
        let none = Modifiers::NONE;
        type Act = fn(&mut MailApp);
        let table: &[(Modifiers, &[Key], Act)] = &[
            (c, &[Key::W], |a| if a.tabs.len() > 1 { a.close_tab(a.active) } else { a.close_pane(a.tabs[a.active].focus) }),
            (cs, &[Key::T], |a| a.reopen_tab()),
            (cs, &[Key::Tab], |a| a.go_tab(-1)),
            (c, &[Key::Tab], |a| a.go_tab(1)),
            (cs, &[Key::W], |a| a.close_pane(a.tabs[a.active].focus)),
            (none, &[Key::F6], |a| a.step_split(1)),
            (sh, &[Key::F6], |a| a.step_split(-1)),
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

    /// Leave every pane's draft as a draft (closing the window).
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

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> MailApp {
        let mut app = crate::app::tests::sample_app();
        app.refresh_convs();
        app
    }

    fn shown(app: &mut MailApp) -> Vec<Option<u64>> {
        let a = app.active;
        (0..app.splits()).map(|i| app.with_pane(a, i, |x| x.open.as_ref().map(|o| o.key))).collect()
    }

    #[test]
    fn a_double_click_opens_a_tab_and_the_open_tab_keeps_its_conversation() {
        let mut app = app();
        let (first, second) = (app.convs[0].key, app.convs[1].key);
        app.row_click(first, Modifiers::NONE);
        app.row_click(second, Modifiers::NONE);
        app.double_clicked(second, Some(first));
        assert_eq!((app.tabs.len(), app.active), (2, 1));
        assert_eq!(app.open.as_ref().map(|o| o.key), Some(second));
        app.go_tab(1);
        assert_eq!(app.open.as_ref().map(|o| o.key), Some(first));
        assert_eq!(app.splits(), 1, "the list and the sidebar are never split");
    }

    #[test]
    fn tabs_open_close_reopen_and_follow_a_drag() {
        let mut app = app();
        let (a, b) = (app.convs[0].key, app.convs[1].key);
        app.conv_in_tab(a, false);
        assert_eq!(app.tabs.len(), 1, "with nothing open, the open tab takes it");
        app.conv_in_tab(b, false);
        assert_eq!((app.tabs.len(), app.active), (2, 0), "a middle-click opens it behind");
        app.go_tab(1);
        assert_eq!(app.open.as_ref().map(|o| o.key), Some(b));
        app.tab_number(1);
        assert_eq!(app.active, 0);
        app.close_tab(1);
        assert_eq!(app.tabs.len(), 1);
        app.close_tab(0);
        assert_eq!(app.tabs.len(), 1, "the last tab stays");
        app.reopen_tab();
        assert_eq!((app.tabs.len(), app.active), (2, 1));
        assert_eq!(app.open.as_ref().map(|o| o.key), Some(b));
    }

    #[test]
    fn split_shows_the_picked_conversations_side_by_side() {
        let mut app = app();
        let (a, b, c) = (app.convs[0].key, app.convs[1].key, app.convs[2].key);
        app.row_click(a, Modifiers::NONE);
        app.row_click(b, Modifiers::COMMAND);
        assert_eq!(app.split_picks(), Some(vec![a, b]));
        app.split_convs(&app.split_picks().unwrap());
        assert!(!app.many(), "the picks are let go");
        assert_eq!(shown(&mut app), vec![Some(a), Some(b)]);
        assert_eq!(app.tabs.len(), 1);
        app.step_split(1);
        assert_eq!(app.selected, Some(b), "the list follows the focused pane");
        app.row_click(c, Modifiers::NONE);
        assert_eq!(shown(&mut app), vec![Some(a), Some(c)], "a click shows it in the focused pane");
        app.close_pane(0);
        assert_eq!(shown(&mut app), vec![Some(c)]);
    }

    #[test]
    fn more_than_four_picked_cant_be_split() {
        let mut app = app();
        assert!(app.convs.len() > MOST, "the sample has enough conversations");
        let keys: Vec<u64> = app.convs.iter().take(MOST + 1).map(|c| c.key).collect();
        app.row_click(keys[0], Modifiers::NONE);
        for k in &keys[1..MOST] {
            app.row_click(*k, Modifiers::COMMAND);
        }
        assert_eq!(app.split_picks().map(|k| k.len()), Some(MOST));
        app.row_click(keys[MOST], Modifiers::COMMAND);
        assert_eq!(app.split_picks(), None);
    }

    #[test]
    fn a_tab_splits_beside_the_open_one_and_a_row_beside_the_open_conversation() {
        let mut app = app();
        let (a, b, c) = (app.convs[0].key, app.convs[1].key, app.convs[2].key);
        app.select(Some(a));
        app.conv_in_tab(b, false);
        app.split_tab(1);
        assert_eq!(app.tabs.len(), 1);
        assert_eq!(shown(&mut app), vec![Some(a), Some(b)]);
        app.close_pane(1);
        app.row_click(c, Modifiers::NONE);
        app.split_beside(Some(a), c);
        assert_eq!(shown(&mut app), vec![Some(a), Some(c)]);
        assert_eq!(app.tabs[0].focus, 1);
    }

    #[test]
    fn a_pane_keeps_its_conversation_when_the_list_moves_on() {
        let mut app = app();
        let sent = app.caches[0].by_role(rivet_mailbox::imap::Role::Sent).map(|i| app.caches[0].folders[i].folder.name.clone()).unwrap();
        app.open_folder(0, sent);
        app.refresh_convs();
        let mine: Vec<u64> = app.convs.iter().map(|c| c.key).collect();
        app.open_folder(0, "INBOX".into());
        app.refresh_convs();
        let key = app.convs.iter().map(|c| c.key).find(|k| !mine.contains(k)).expect("a conversation only in the inbox");
        app.select(Some(key));
        app.conv_in_tab(app.convs.iter().map(|c| c.key).find(|k| *k != key).unwrap(), true);
        app.go_tab(1);
        app.open_folder(0, app.caches[0].by_role(rivet_mailbox::imap::Role::Sent).map(|i| app.caches[0].folders[i].folder.name.clone()).unwrap());
        app.refresh_convs();
        assert!(!app.in_list(key));
        app.keep_conv();
        assert_eq!(app.selected, Some(key));
        assert_eq!(app.conv(key).map(|c| c.key), Some(key), "still read, answered and changed from its tab");
    }
}
