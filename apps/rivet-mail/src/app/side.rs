//! The folder list: the combined views above the accounts, then each account under a header that
//! folds it shut, its standard folders first and its own folders in a Folders group, as a tree.

use eframe::egui::{self, Color32, Sense, Vec2};
use rivet_look::list::{Lead, Row};
use rivet_look::widgets;
use rivet_mailbox::imap::Role;
use rivet_mailbox::sort::Kind;

use super::folders::{self, Combined, Node};
use super::sorting::View;
use super::{MailApp, role_icon};

/// An account's color: the dot beside its name, and on its conversations in a combined view.
pub(super) fn account_color(email: &str) -> Color32 {
    widgets::avatar_color(email)
}

/// A dot in an account's color.
pub(super) fn paint_dot(p: &egui::Painter, center: egui::Pos2, color: Color32) {
    p.circle_filled(center, 3.5, color);
}

impl MailApp {
    /// The combined views are shown: turned on, with two or more accounts.
    pub(super) fn show_combined(&self) -> bool {
        self.s.combined && self.accounts.len() >= 2
    }

    /// In a combined view: the account a conversation is in becomes the open one, at the view's
    /// folder there, so what's done to the conversation is done in its own account and a reply
    /// goes from it.
    pub(super) fn follow(&mut self, ai: usize) {
        let Some(c) = self.combined else { return };
        let Some(fi) = self.caches.get(ai).and_then(|k| k.by_role(c.role())) else { return };
        self.acct = ai;
        self.folder = self.caches[ai].folders[fi].folder.name.clone();
        self.view = c.view();
    }

    pub(super) fn show_combined_view(&mut self, c: Combined) {
        self.combined = Some(c);
        self.view = c.view();
        self.query.clear();
        self.searched = None;
        self.clear_picks();
        self.select(None);
        self.changed();
    }

    /// Unread mail in each folder of an account, as its row counts it: none for Drafts, Sent and
    /// Trash, and the inbox's without its newsletters and promotions.
    fn unread_counts(&mut self, ai: usize) -> Vec<usize> {
        let inbox_bulk = if self.sorting(ai) { self.sorted(ai).map(|s| s.inbox_unread).unwrap_or(0) } else { 0 };
        self.caches[ai]
            .folders
            .iter()
            .map(|k| match k.folder.role {
                Role::Sent | Role::Trash | Role::Drafts => 0,
                Role::Inbox => k.unread().saturating_sub(inbox_bulk),
                _ => k.unread(),
            })
            .collect()
    }

    /// Unread newsletters or promotions in an account's inbox.
    fn kind_unread(&mut self, ai: usize, kind: Kind) -> usize {
        if !self.sorting(ai) {
            return 0;
        }
        self.sorted(ai).and_then(|s| s.unread.get(&kind).copied()).unwrap_or(0)
    }

    /// A group's header: the triangle and its name, the account's dot, and the unread mail in
    /// it at the right. A click folds it.
    fn header(&mut self, ui: &mut egui::Ui, key: &str, name: &str, dot: Option<Color32>, unread: usize) -> (bool, egui::Response) {
        let v = ui.visuals().clone();
        let mut open = self.s.is_open(key, true);
        let resp = ui
            .horizontal(|ui| {
                ui.set_min_height(24.0);
                ui.add_space(2.0);
                let resp = rivet_look::list::disclosure(ui, &mut open, egui::RichText::new(name).small().strong().color(v.weak_text_color()));
                if let Some(color) = dot {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                    paint_dot(ui.painter(), r.center(), color);
                }
                if unread > 0 {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_space(10.0);
                        ui.label(egui::RichText::new(unread.to_string()).size(12.0).color(v.weak_text_color()));
                    });
                }
                resp
            })
            .inner;
        if resp.clicked() {
            self.s.set_open(key, open);
            self.s.save();
        }
        (open, resp)
    }

    pub(super) fn sidebar(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            if self.show_combined() {
                self.combined_rows(ui);
                ui.add_space(10.0);
            }
            for ai in 0..self.accounts.len() {
                self.account_rows(ui, ai);
                ui.add_space(10.0);
            }
        });
    }

    /// All Inboxes and the other views that merge a role across accounts, under a header with
    /// the unread mail in them all.
    fn combined_rows(&mut self, ui: &mut egui::Ui) {
        let n = self.accounts.len();
        let mut rows: Vec<(Combined, usize)> = Vec::new();
        let counts: Vec<Vec<usize>> = (0..n).map(|ai| self.unread_counts(ai)).collect();
        for c in Combined::ALL {
            let mut there = false;
            let mut unread = 0;
            for ai in 0..n {
                let Some(fi) = self.caches[ai].by_role(c.role()) else { continue };
                match c.view() {
                    View::Kind(kind) => {
                        if self.sorting(ai) {
                            there = true;
                            unread += self.kind_unread(ai, kind);
                        }
                    }
                    _ => {
                        there = true;
                        let side = folders::side(&self.caches[ai].folders);
                        unread += side.merged(fi).map_or(counts[ai][fi], |s| s.all.iter().map(|&i| counts[ai][i]).sum());
                    }
                }
            }
            if there {
                rows.push((c, unread));
            }
        }
        let total: usize = rows.iter().filter(|(c, _)| *c != Combined::Spam).map(|(_, u)| u).sum();
        let (open, _) = self.header(ui, "combined", "All Accounts", None, if self.s.is_open("combined", true) { 0 } else { total });
        if !open {
            return;
        }
        for (c, unread) in rows {
            let selected = self.combined == Some(c) && self.searched.is_none();
            let row = self.side_row(ui, c.icon(), c.label(), unread, selected);
            if row.middle_clicked() {
                self.combined_in_tab(c);
            } else if row.clicked() {
                self.show_combined_view(c);
            }
        }
    }

    /// An account: its header, its standard folders, and its own folders in a Folders group.
    fn account_rows(&mut self, ui: &mut egui::Ui, ai: usize) {
        let v = ui.visuals().clone();
        let a = self.accounts[ai].clone();
        let counts = self.unread_counts(ai);
        let side = folders::side(&self.caches[ai].folders);
        let sorting = self.sorting(ai);
        let kinds = self.kind_unread(ai, Kind::Newsletter) + self.kind_unread(ai, Kind::Promotion);
        let own_unread: usize = side.own.iter().map(|n| n.unread(&|i| counts[i])).sum();
        let all_unread = side.standard.iter().filter(|s| s.role != Role::Junk).flat_map(|s| s.all.iter()).map(|&i| counts[i]).sum::<usize>() + kinds + own_unread;
        let key = format!("account:{}", a.id);
        let dot = self.show_combined().then(|| account_color(&a.email));
        let (open, head) = self.header(ui, &key, &a.email, dot, if self.s.is_open(&key, true) { 0 } else { all_unread });
        rivet_menu::context(&head, |m| {
            if m.item("Check for Mail", "", true) {
                self.sync(ai);
            }
            if m.item("Remove Account…", "", true) {
                self.remove_ask = Some(ai);
            }
        });
        if !open {
            return;
        }
        if side.standard.is_empty() && side.own.is_empty() {
            let word = if self.syncing.get(ai).copied().unwrap_or(false) { "Bringing your folders down…" } else { "No folders yet." };
            ui.label(egui::RichText::new(word).small().color(v.weak_text_color()));
            return;
        }
        let here = (self.combined.is_none() && ai == self.acct && (self.view == View::Folder || self.searched.is_some())).then(|| self.caches[ai].find(&self.folder)).flatten();
        for st in &side.standard {
            let k = &self.caches[ai].folders[st.main];
            let (name, shown) = (k.folder.name.clone(), k.folder.shown());
            let unread: usize = st.all.iter().map(|&i| counts[i]).sum();
            let selected = here.is_some_and(|h| st.all.contains(&h));
            let row = self.side_row(ui, role_icon(st.role), &shown, unread, selected);
            if row.middle_clicked() {
                self.folder_in_tab(ai, name);
            } else if row.clicked() {
                self.open_folder(ai, name);
            }
            if st.role == Role::Inbox && sorting {
                self.sort_rows(ui, ai);
            }
        }
        if side.own.is_empty() {
            return;
        }
        let fkey = format!("folders:{}", a.id);
        let many: usize = side.own.iter().map(Node::count).sum();
        let mut fopen = self.s.is_open(&fkey, many <= folders::MANY);
        let was = fopen;
        let tex = self.icon(ui.ctx(), "folder-symbolic");
        let rolled = if fopen { String::new() } else { count_text(own_unread) };
        let lead = tex.as_ref().map_or(Lead::None, Lead::Symbol);
        let resp = Row::new("Folders").lead(lead).detail(&rolled).tree(0, Some(&mut fopen)).show(ui);
        if resp.clicked() {
            fopen = !fopen;
        }
        if fopen != was {
            self.s.set_open(&fkey, fopen);
            self.s.save();
        }
        if fopen {
            self.own_rows(ui, ai, &a.id, &side.own, 1, &counts, here, tex.as_ref());
        }
    }

    /// The person's own folders, a level of the tree at a time. A folder with folders in it
    /// folds; shut, its row counts the unread mail in all of them.
    #[allow(clippy::too_many_arguments)]
    fn own_rows(&mut self, ui: &mut egui::Ui, ai: usize, id: &str, nodes: &[Node], depth: usize, counts: &[usize], here: Option<usize>, tex: Option<&egui::TextureHandle>) {
        for node in nodes {
            let key = format!("folder:{id}:{}", node.path);
            let parent = !node.children.is_empty();
            let mut open = self.s.is_open(&key, true);
            let was = open;
            let unread = if parent && !open { node.unread(&|i| counts[i]) } else { node.index.map_or(0, |i| counts[i]) };
            let detail = count_text(unread);
            let lead = tex.map_or(Lead::None, Lead::Symbol);
            let selected = node.index.is_some() && node.index == here;
            let row = Row::new(&node.label).lead(lead).detail(&detail).selected(selected);
            let resp = if parent { row.tree(depth, Some(&mut open)) } else { row.tree(depth, None) }.show(ui);
            if resp.middle_clicked()
                && let Some(i) = node.index
            {
                let name = self.caches[ai].folders[i].folder.name.clone();
                self.folder_in_tab(ai, name);
            }
            if resp.clicked() {
                match node.index {
                    Some(i) => {
                        let name = self.caches[ai].folders[i].folder.name.clone();
                        self.open_folder(ai, name);
                    }
                    None => open = !open,
                }
            }
            if open != was {
                self.s.set_open(&key, open);
                self.s.save();
            }
            if parent && open {
                self.own_rows(ui, ai, id, &node.children, depth + 1, counts, here, tex);
            }
        }
    }

    /// Show one account's folder.
    pub(super) fn open_folder(&mut self, ai: usize, name: String) {
        self.combined = None;
        self.acct = ai;
        self.folder = name;
        self.view = View::Folder;
        self.query.clear();
        self.searched = None;
        self.select(None);
    }
}

fn count_text(n: usize) -> String {
    if n > 0 { n.to_string() } else { String::new() }
}
