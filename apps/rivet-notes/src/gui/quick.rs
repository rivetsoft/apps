//! Quick Open (Ctrl+P): jump to any note in the vault by typing part of its title or path.
//! Quick Actions (Ctrl+Shift+P): every command and option, by name. Both use Rivet's shared
//! quick panel, the same one Rivet Files has. New Note from Template (Ctrl+Alt+N) and Insert
//! Template (Ctrl+Shift+I) list the vault's templates in it.

use eframe::egui;
use rivet_i18n::t;
use rivet_look::quick::{QuickEvent, QuickPanel, QuickRow, QuickText, fuzzy_score, legend};
use rivet_look::theme::Mode;

use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum QuickKind {
    Open,
    Actions,
    Template(super::templates::Use),
}

/// A command in Quick Actions.
#[derive(Clone, Debug, PartialEq)]
enum Cmd {
    NewNote,
    NewFolder,
    FromTemplate,
    InsertTemplate,
    DailyNote,
    Todos,
    SuperTodo,
    Reading,
    Graph(bool),
    SwitchPanels,
    Sidebar,
    Peek,
    Properties,
    Breadcrumbs,
    Menubar,
    Statusbar,
    Centered,
    LiveMode,
    ColoredHeadings,
    Zen,
    ZenDim,
    Theme(Mode),
    Preferences,
    Keys,
    Reload,
    SwitchVault(PathBuf),
    OpenVault,
    /// A plugin's command: the plugin, the command.
    Plugin(String, String),
}

struct Action {
    group: &'static str,
    label: String,
    keys: String,
    state: Option<bool>,
    cmd: Cmd,
}

impl NotesApp {
    /// Open or close a quick panel (opening one closes the other).
    pub(super) fn toggle_quick(&mut self, kind: QuickKind) {
        match &self.quick {
            Some((k, _)) if *k == kind => self.quick = None,
            _ => self.quick = Some((kind, QuickPanel::new())),
        }
    }

    fn actions(&self) -> Vec<Action> {
        let has_vault = self.vault.is_some();
        let has_doc = self.doc.is_some();
        let mut out = Vec::new();
        let key = |a: &rivet_look::keys::Action| self.s.keys.shown(a);
        let mut add = |group, label: &str, keys, state, cmd, on: bool| {
            if on {
                out.push(Action { group, label: label.to_string(), keys, state, cmd });
            }
        };
        add(t!("qa-group-note"), t!("qa-new-note"), key(&crate::keys::NEW_NOTE), None, Cmd::NewNote, has_vault);
        add(t!("qa-group-note"), t!("qa-new-folder"), key(&crate::keys::NEW_FOLDER), None, Cmd::NewFolder, has_vault);
        add(t!("qa-group-note"), t!("qa-new-from-template"), key(&crate::keys::FROM_TEMPLATE), None, Cmd::FromTemplate, has_vault);
        add(t!("qa-group-note"), t!("qa-insert-template"), key(&crate::keys::INSERT_TEMPLATE), None, Cmd::InsertTemplate, has_doc);
        add(t!("qa-group-note"), t!("qa-daily-note"), key(&crate::keys::DAILY_NOTE), None, Cmd::DailyNote, has_vault && self.s.daily_notes);
        add(t!("qa-group-todos"), t!("qa-todos-page"), String::new(), None, Cmd::Todos, has_vault && self.s.super_todos);
        add(t!("qa-group-todos"), t!("qa-super-todo"), key(&crate::keys::SUPER_TODO), None, Cmd::SuperTodo, has_doc && self.s.super_todos);
        add(t!("qa-group-view"), t!("qa-reading-view"), key(&crate::keys::READING_VIEW), None, Cmd::Reading, has_doc);
        add(t!("qa-group-view"), t!("qa-graph"), key(&crate::keys::GRAPH), None, Cmd::Graph(false), has_vault);
        add(t!("qa-group-view"), t!("qa-graph-note"), String::new(), None, Cmd::Graph(true), has_doc);
        add(t!("qa-group-view"), t!("qa-switch-panels"), key(&crate::keys::SWITCH_PANELS), None, Cmd::SwitchPanels, true);
        add(t!("qa-group-view"), t!("qa-sidebar"), key(&crate::keys::SIDEBAR), Some(self.s.show_sidebar), Cmd::Sidebar, true);
        add(t!("qa-group-view"), t!("qa-peek"), key(&crate::keys::PEEK), Some(self.s.show_peek), Cmd::Peek, true);
        add(t!("qa-group-view"), t!("menu-properties"), String::new(), Some(self.s.show_properties), Cmd::Properties, true);
        add(t!("qa-group-view"), t!("menu-breadcrumbs"), String::new(), Some(self.s.show_breadcrumbs), Cmd::Breadcrumbs, true);
        add(t!("qa-group-view"), t!("qa-menu-bar"), key(&crate::keys::MENU_BAR), Some(self.s.show_menubar), Cmd::Menubar, true);
        add(t!("qa-group-view"), t!("menu-status-bar"), String::new(), Some(self.s.show_statusbar), Cmd::Statusbar, true);
        add(t!("qa-group-editor"), t!("menu-live-mode"), String::new(), Some(self.s.live_mode), Cmd::LiveMode, true);
        add(t!("qa-group-editor"), t!("qa-colored-headings"), String::new(), Some(self.s.colored_headings), Cmd::ColoredHeadings, true);
        add(t!("qa-group-view"), t!("menu-center-notes"), String::new(), Some(self.s.centered), Cmd::Centered, true);
        add(t!("qa-group-view"), t!("qa-zen"), key(&crate::keys::ZEN), Some(self.zen.is_some()), Cmd::Zen, true);
        add(t!("qa-group-editor"), t!("qa-zen-dim"), String::new(), Some(self.s.zen_dim), Cmd::ZenDim, true);
        add(t!("qa-group-theme"), t!("qa-follow-system"), String::new(), Some(self.s.look.mode == Mode::System && !self.s.look.follow_desktop_colors), Cmd::Theme(Mode::System), true);
        add(t!("qa-group-theme"), t!("qa-light"), String::new(), Some(self.s.look.mode == Mode::Light && !self.s.look.follow_desktop_colors), Cmd::Theme(Mode::Light), true);
        add(t!("qa-group-theme"), t!("qa-dark"), String::new(), Some(self.s.look.mode == Mode::Dark && !self.s.look.follow_desktop_colors), Cmd::Theme(Mode::Dark), true);
        add(t!("qa-group-app"), t!("qa-preferences"), key(&crate::keys::PREFERENCES), None, Cmd::Preferences, true);
        add(t!("qa-group-app"), t!("qa-keyboard"), key(&crate::keys::KEYBOARD_SHORTCUTS), None, Cmd::Keys, true);
        add(t!("qa-group-vault"), t!("qa-reload"), key(&crate::keys::RELOAD), None, Cmd::Reload, has_vault);
        add(t!("qa-group-vault"), t!("menu-open-vault"), String::new(), None, Cmd::OpenVault, true);
        for p in &self.s.vaults {
            if Some(p) != self.vault.as_ref() {
                let name = crate::vault::vault_name(p);
                out.push(Action { group: t!("qa-group-vault"), label: t!("qa-switch-to", name = name), keys: String::new(), state: None, cmd: Cmd::SwitchVault(p.clone()) });
            }
        }
        for (id, command, title) in self.plugin_commands() {
            out.push(Action { group: t!("qa-group-plugin"), label: title, keys: String::new(), state: None, cmd: Cmd::Plugin(id, command) });
        }
        out
    }

    /// Draw the open quick panel, if any, and act on what's chosen.
    pub(super) fn quick_panel(&mut self, ctx: &egui::Context) {
        let Some((kind, mut panel)) = self.quick.take() else { return };
        let q = panel.query.trim().to_string();
        let search = self.icon(ctx, &["edit-find-symbolic", "system-search-symbolic"], 18.0);
        let event = match kind {
            QuickKind::Open => {
                let icon = self.icon(ctx, &["text-markdown", "text-x-markdown", "text-x-generic"], 24.0);
                // Notes ranked by title, then by path ("proj rivet"); with nothing typed, the
                // most recently edited first.
                let mut scored: Vec<(i32, &Note)> = self
                    .notes
                    .iter()
                    .filter_map(|n| {
                        let by_title = fuzzy_score(&n.title, &q);
                        let by_path = fuzzy_score(&n.rel, &q).map(|s| s - 200);
                        by_title.max(by_path).map(|s| (s, n))
                    })
                    .collect();
                if q.is_empty() {
                    scored.sort_by_key(|s| std::cmp::Reverse(s.1.modified));
                } else {
                    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.title.to_lowercase().cmp(&b.1.title.to_lowercase())));
                }
                scored.truncate(200);
                let paths: Vec<PathBuf> = scored.iter().map(|(_, n)| n.path.clone()).collect();
                let rows: Vec<QuickRow> = scored
                    .iter()
                    .map(|(_, n)| {
                        let folder = if n.folder().is_empty() { t!("top-of-vault").to_string() } else { n.folder().replace('/', " › ") };
                        let tags = n.tags.iter().take(4).map(|t| format!("#{t}")).collect::<Vec<_>>().join(" ");
                        QuickRow::Item { icon: icon.clone(), name: n.title.clone(), sub: if tags.is_empty() { folder } else { format!("{folder}   ·   {tags}") } }
                    })
                    .collect();
                let text = QuickText { hint: t!("quick-open-hint"), empty: t!("quick-open-none"), legend: &legend(&[("Up/Down", t!("legend-choose")), ("Enter", t!("legend-open")), ("Esc", t!("legend-close"))]), none: "" };
                match panel.show(ctx, "notes-quick-open", &rows, &text, search.as_ref()) {
                    Some(QuickEvent::Pick(i)) => {
                        if let Some(p) = paths.get(i) {
                            let folder = self.notes.iter().find(|n| n.path == *p).map(|n| n.folder().to_string()).unwrap_or_default();
                            self.open_note(p);
                            self.s.collapsed.retain(|k| !(folder == *k || folder.starts_with(&format!("{k}/"))));
                            self.current_folder = folder;
                        }
                        Some(QuickEvent::Close)
                    }
                    e => e,
                }
            }
            QuickKind::Template(using) => {
                let icon = self.icon(ctx, &["text-x-generic-template", "text-markdown", "text-x-markdown", "text-x-generic"], 24.0);
                let mut ranked: Vec<(i32, (String, PathBuf))> = self.template_list().into_iter().filter_map(|t| fuzzy_score(&t.0, &q).map(|s| (s, t))).collect();
                if !q.is_empty() {
                    ranked.sort_by_key(|r| std::cmp::Reverse(r.0));
                }
                let folder = self.s.templates_folder.trim_matches('/').replace('/', " › ");
                let rows: Vec<QuickRow> = ranked.iter().map(|(_, (name, _))| QuickRow::Item { icon: icon.clone(), name: name.clone(), sub: folder.clone() }).collect();
                let none = if self.template_list().is_empty() { t!("quick-no-templates", folder = self.s.templates_folder.trim_matches('/')) } else { String::new() };
                let text = match using {
                    super::templates::Use::New => QuickText { hint: t!("quick-template-new-hint"), empty: t!("quick-template-none"), legend: &legend(&[("Up/Down", t!("legend-choose")), ("Enter", t!("legend-create")), ("Esc", t!("legend-close"))]), none: &none },
                    super::templates::Use::Insert => QuickText { hint: t!("quick-template-insert-hint"), empty: t!("quick-template-none"), legend: &legend(&[("Up/Down", t!("legend-choose")), ("Enter", t!("legend-insert")), ("Esc", t!("legend-close"))]), none: &none },
                };
                match panel.show(ctx, "notes-quick-templates", &rows, &text, search.as_ref()) {
                    Some(QuickEvent::Pick(i)) => {
                        if let Some((_, (_, p))) = ranked.get(i) {
                            match using {
                                super::templates::Use::New => self.new_from_template(p),
                                super::templates::Use::Insert => self.insert_template(ctx, p),
                            }
                        }
                        Some(QuickEvent::Close)
                    }
                    e => e,
                }
            }
            QuickKind::Actions => {
                let all = self.actions();
                let mut ranked: Vec<(i32, Action)> = all
                    .into_iter()
                    .filter_map(|a| {
                        let by_label = fuzzy_score(&a.label, &q);
                        // "view peek", "theme dark": the group's name counts too.
                        let by_both = fuzzy_score(&format!("{} {}", a.group, a.label), &q).map(|v| v - 200);
                        by_label.max(by_both).map(|v| (v, a))
                    })
                    .collect();
                if !q.is_empty() {
                    ranked.sort_by_key(|r| std::cmp::Reverse(r.0));
                }
                let rows: Vec<QuickRow> = ranked.iter().map(|(_, a)| QuickRow::Command { group: a.group.to_string(), label: a.label.clone(), keys: a.keys.to_string(), state: a.state }).collect();
                let text = QuickText { hint: t!("quick-actions-hint"), empty: t!("quick-actions-none"), legend: &legend(&[("Up/Down", t!("legend-choose")), ("Enter", t!("legend-run")), ("Esc", t!("legend-close"))]), none: "" };
                match panel.show(ctx, "notes-quick-actions", &rows, &text, search.as_ref()) {
                    Some(QuickEvent::Pick(i)) => match ranked.get(i) {
                        // On / off options keep the list open, to flip several in a row.
                        Some((_, a)) if a.state.is_some() && !matches!(a.cmd, Cmd::Theme(_) | Cmd::Zen) => {
                            self.run(ctx, a.cmd.clone());
                            None
                        }
                        Some((_, a)) => {
                            let c = a.cmd.clone();
                            self.quick = None;
                            self.run(ctx, c);
                            return;
                        }
                        None => None,
                    },
                    e => e,
                }
            }
        };
        if event != Some(QuickEvent::Close) && self.quick.is_none() {
            self.quick = Some((kind, panel));
        }
    }

    fn run(&mut self, ctx: &egui::Context, cmd: Cmd) {
        match cmd {
            Cmd::NewNote => self.prompt = Some(Prompt::NewNote { folder: self.current_folder.clone(), title: String::new() }),
            Cmd::NewFolder => self.prompt = Some(Prompt::NewFolder { parent: self.current_folder.clone(), name: String::new() }),
            Cmd::FromTemplate => self.toggle_quick(QuickKind::Template(super::templates::Use::New)),
            Cmd::InsertTemplate => self.toggle_quick(QuickKind::Template(super::templates::Use::Insert)),
            Cmd::DailyNote => self.daily_note(),
            Cmd::Todos => {
                self.save_now();
                self.todo_page = true;
            }
            Cmd::SuperTodo => self.make_super_todo(),
            Cmd::Reading => self.toggle_reading(ctx),
            Cmd::Graph(local) => {
                self.graph_open = false;
                self.toggle_graph(local);
            }
            Cmd::SwitchPanels => self.switch_panels(),
            Cmd::Sidebar => self.s.show_sidebar = !self.s.show_sidebar,
            Cmd::Peek => self.s.show_peek = !self.s.show_peek,
            Cmd::Properties => self.s.show_properties = !self.s.show_properties,
            Cmd::Breadcrumbs => self.s.show_breadcrumbs = !self.s.show_breadcrumbs,
            Cmd::Menubar => self.s.show_menubar = !self.s.show_menubar,
            Cmd::Statusbar => self.s.show_statusbar = !self.s.show_statusbar,
            Cmd::Centered => self.s.centered = !self.s.centered,
            Cmd::LiveMode => self.s.live_mode = !self.s.live_mode,
            Cmd::ColoredHeadings => self.s.colored_headings = !self.s.colored_headings,
            Cmd::Zen => self.toggle_zen(ctx),
            Cmd::ZenDim => self.s.zen_dim = !self.s.zen_dim,
            Cmd::Theme(m) => {
                self.s.look.mode = m;
                self.s.look.follow_desktop_colors = false;
            }
            Cmd::Preferences => self.prefs_open = true,
            Cmd::Keys => {
                self.prefs_page = super::prefs::Page::Keyboard;
                self.prefs_open = true;
            }
            Cmd::Reload => self.rescan(),
            Cmd::SwitchVault(p) => self.open_vault(p),
            Cmd::OpenVault => self.ask_vault(),
            Cmd::Plugin(id, command) => self.plugin_command(ctx, &id, &command),
        }
        self.s.save();
    }
}
