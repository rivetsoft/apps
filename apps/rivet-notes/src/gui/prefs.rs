//! Preferences, on the shared layout like Rivet Shell's Settings: a sidebar of pages on the
//! left, the page's settings on cards on the right.

use rivet_i18n::t;
use std::path::PathBuf;

use eframe::egui::{self, Pos2, Rect, Vec2};
use rivet_look::theme::r_sm;
use rivet_look::{fonts, prefs, windows};

use super::draw::font_pick;
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Page {
    Appearance,
    Editor,
    Sidebar,
    Vaults,
    Modules,
    Cloud,
    Tools,
    Plugins,
    Keyboard,
    About,
}

impl Page {
    const ALL: [Page; 10] = [Page::Appearance, Page::Editor, Page::Sidebar, Page::Vaults, Page::Modules, Page::Cloud, Page::Tools, Page::Plugins, Page::Keyboard, Page::About];
    fn label(self) -> &'static str {
        match self {
            Page::Appearance => "Appearance",
            Page::Editor => "Editor",
            Page::Sidebar => "Sidebar",
            Page::Vaults => "Vaults",
            Page::Modules => "Modules",
            Page::Cloud => "Burrow Bubble",
            Page::Tools => "AI Tools",
            Page::Plugins => "Plugins",
            Page::Keyboard => "Keyboard",
            Page::About => "About",
        }
    }
    /// Its name in the person's language.
    fn words(self) -> &'static str {
        match self {
            Page::Editor => t!("page-editor"),
            Page::Sidebar => t!("page-sidebar"),
            Page::Vaults => t!("page-vaults"),
            Page::Modules => t!("page-modules"),
            Page::Plugins => t!("page-plugins"),
            p => prefs::standard_page(p.label()),
        }
    }
    /// What the page is for, under its title.
    fn about(self) -> &'static str {
        match self {
            Page::Appearance => t!("page-appearance-about"),
            Page::Editor => t!("page-editor-about"),
            Page::Sidebar => t!("page-sidebar-about"),
            Page::Vaults => t!("page-vaults-about"),
            Page::Modules => t!("page-modules-about"),
            Page::Cloud => t!("page-cloud-about"),
            Page::Tools => t!("page-tools-about"),
            Page::Plugins => t!("page-plugins-about"),
            Page::Keyboard => t!("page-keyboard-about"),
            Page::About => "",
        }
    }
    /// More words the sidebar's search finds the page by.
    fn keywords(self) -> &'static str {
        match self {
            Page::Appearance => t!("page-appearance-keywords"),
            Page::Editor => t!("page-editor-keywords"),
            Page::Sidebar => t!("page-sidebar-keywords"),
            Page::Vaults => t!("page-vaults-keywords"),
            Page::Modules => t!("page-modules-keywords"),
            Page::Cloud => t!("page-cloud-keywords"),
            Page::Tools => t!("page-tools-keywords"),
            Page::Plugins => t!("page-plugins-keywords"),
            Page::Keyboard => t!("page-keyboard-keywords"),
            Page::About => t!("page-about-keywords"),
        }
    }
    fn icons(self) -> &'static [&'static str] {
        match self {
            Page::Appearance => &["preferences-desktop-appearance-symbolic", "applications-graphics-symbolic", "view-reveal-symbolic"],
            Page::Editor => &["document-edit-symbolic", "text-editor-symbolic"],
            Page::Sidebar => &["sidebar-show-symbolic", "view-sidebar-symbolic"],
            Page::Vaults => &["folder-symbolic", "folder-documents-symbolic"],
            Page::Modules => &["view-grid-symbolic", "application-x-addon-symbolic"],
            Page::Cloud => burrow_bubble_client::ui::page::ICONS,
            Page::Tools => &["system-run-symbolic", "applications-system-symbolic"],
            Page::Plugins => rivet_ext::ui::ICONS,
            Page::Keyboard => &["preferences-desktop-keyboard-shortcuts-symbolic", "input-keyboard-symbolic", "edit-find-symbolic"],
            Page::About => &["help-about-symbolic", "dialog-information-symbolic"],
        }
    }
    pub(crate) fn from_name(n: &str) -> Page {
        if n.eq_ignore_ascii_case("cloud") {
            return Page::Cloud;
        }
        Page::ALL.into_iter().find(|p| p.label().eq_ignore_ascii_case(n)).unwrap_or(Page::Appearance)
    }
}

/// The todo tags field's example: a tag, as it's typed.
const TAG_HINT: &str = "#task"; // check-app: allow (a tag, as it's typed)

impl NotesApp {
    pub(super) fn prefs_window(&mut self, ctx: &egui::Context) {
        let about_icon = self.app_icon(ctx);
        let tab_icons: Vec<Option<egui::TextureHandle>> = Page::ALL.iter().map(|p| self.icon(ctx, p.icons(), 16.0)).collect();
        if self.about_open {
            self.prefs_page = Page::About;
            self.about_open = false;
        }
        let page_now = self.prefs_page;
        let mut win = std::mem::replace(&mut self.prefs_win, windows::WinState::new(0, Vec2::ZERO));
        let before = self.s.clone();
        let pal = self.look.palette().cloned();
        let mut open_vault: Option<PathBuf> = None;
        let mut forget: Option<PathBuf> = None;
        let mut ask_vault = false;
        // Riveting's memory folder, when it's there and not a vault yet (RIVET_NOTES_MEMORIES in checks).
        // Rivet memories is the server's while the Rivets run there, else Riveting's folder here.
        let memories_on_server = self.shot.is_none() && self.cloud.rivets_on_server(ctx).is_some_and(|(on, _)| on);
        let can_add_memories = !self.s.vaults.iter().any(|v| crate::vault::is_rivet_memories(v)) && (memories_on_server || crate::vault::rivet_memories().is_dir() || (self.shot.is_some() && std::env::var_os("RIVET_NOTES_MEMORIES").is_some()));
        let mut add_memories = false;
        // The open vault's sync, for the Burrow Bubble page's status line.
        let cloud_status = self.vault.clone().filter(|_| page_now == Page::Cloud).and_then(|v| {
            let (conflicts, obvious) = self.conflict_rows();
            self.cloud.sync_status(&v, &self.s.vaults, conflicts, obvious)
        });
        // Burrow Bubble's part of Preferences: what it shows, and what was chosen there.
        let mut cloud = std::mem::take(&mut self.cloud);
        cloud.refresh(&self.s.vaults, ctx);
        let mut toggle: Option<(PathBuf, bool)> = None;
        let mut add_shared: Option<crate::cloud::SharedVault> = None;
        let mut settings_error: Option<String> = None;
        let mut cloud_did = None;
        let vault_folders = self.folders.clone();
        let template_names: Vec<String> = if page_now == Page::Modules { self.vault_templates().into_iter().map(|(n, _)| n).collect() } else { Vec::new() };
        // The installed dictionaries, for the Spelling card.
        let spell_dicts: Vec<rivet_spell::Dict> = if page_now == Page::Editor { self.spelling.installed(ctx.input(|i| i.time)).to_vec() } else { Vec::new() };
        let fonts_lists = if page_now == Page::Editor { Some(self.families.get_or_insert_with(|| (fonts::families(), fonts::mono_families())).clone()) } else { None };
        // Test hook: RIVET_NOTES_PREFS_SEARCH=WORDS types them in the sidebar's search field.
        if let Some(q) = std::env::var("RIVET_NOTES_PREFS_SEARCH").ok().filter(|_| self.shot.is_some()) {
            prefs::set_search(ctx, &win, &q);
        }
        let tabs: Vec<prefs::Tab> = Page::ALL.iter().zip(&tab_icons).map(|(p, icon)| prefs::Tab::new(p.words(), icon.as_ref()).about(p.about()).keywords(p.keywords()).apart(*p == Page::About)).collect();
        let shown = prefs::show(ctx, &mut win, &tabs, Page::ALL.iter().position(|p| *p == page_now).unwrap_or(0), page_now != Page::About, |ui| {
            let v = ui.visuals().clone();
            let weak = v.weak_text_color();
            // Test hook: RIVET_NOTES_SCROLL=PIXELS scrolls the page down that far.
            if let Some(y) = std::env::var("RIVET_NOTES_SCROLL").ok().and_then(|v| v.parse::<f32>().ok()).filter(|_| self.shot.is_some()) {
                let at = ui.cursor().top() + y;
                ui.scroll_to_rect(Rect::from_min_size(Pos2::new(ui.cursor().left(), at), Vec2::splat(1.0)), Some(egui::Align::TOP));
            }
            let section = |ui: &mut egui::Ui, title: &str, body: &mut dyn FnMut(&mut egui::Ui)| prefs::card(ui, title, |ui| body(ui));
            let hint = |ui: &mut egui::Ui, text: &str| {
                ui.add(egui::Label::new(egui::RichText::new(text).small().color(weak)).wrap());
            };
            let grid = |ui: &mut egui::Ui, id: &str, body: &mut dyn FnMut(&mut egui::Ui)| prefs::grid(ui, id, |ui| body(ui));
            match page_now {
                Page::Appearance => {
                    prefs::appearance(ui, pal.as_ref(), &mut self.s.look);
                    section(ui, t!("prefs-icons"), &mut |ui| {
                        grid(ui, "notes-icons", &mut |ui| {
                            ui.label(t!("prefs-icon-set"));
                            ui.horizontal(|ui| {
                                ui.selectable_value(&mut self.s.builtin_icons, true, t!("prefs-icons-rivet")).on_hover_text(t!("prefs-icons-rivet-tip"));
                                ui.selectable_value(&mut self.s.builtin_icons, false, t!("prefs-icons-desktop"));
                            });
                            ui.end_row();
                        });
                    });
                    section(ui, t!("prefs-note-width"), &mut |ui| {
                        ui.horizontal(|ui| {
                            ui.selectable_value(&mut self.s.centered, false, t!("peek-full-width")).on_hover_text(t!("prefs-full-width-tip"));
                            ui.selectable_value(&mut self.s.centered, true, t!("peek-centered")).on_hover_text(t!("prefs-centered-tip"));
                        });
                        ui.add_space(4.0);
                        hint(ui, t!("prefs-width-hint"));
                    });
                    section(ui, t!("prefs-headings"), &mut |ui| {
                        ui.checkbox(&mut self.s.colored_headings, t!("prefs-colored-headings"));
                        hint(ui, t!("prefs-colored-headings-hint"));
                    });
                    section(ui, t!("prefs-window"), &mut |ui| {
                        ui.checkbox(&mut self.s.show_menubar, t!("prefs-menu-bar"));
                        ui.checkbox(&mut self.s.show_statusbar, t!("prefs-status-bar"));
                        ui.checkbox(&mut self.s.show_sidebar, t!("toolbar-sidebar"));
                        ui.checkbox(&mut self.s.show_peek, t!("qa-peek"));
                        ui.checkbox(&mut self.s.show_breadcrumbs, t!("prefs-breadcrumbs"));
                    });
                }
                Page::Editor => {
                    let (fams, monos) = fonts_lists.clone().unwrap_or_default();
                    let desktop = fonts::desktop_font_cached().map(|(f, _)| f).unwrap_or_else(|| "Sans".into());
                    let system_mono = fonts::system_mono_name();
                    section(ui, t!("prefs-editing-mode"), &mut |ui| {
                        ui.horizontal(|ui| {
                            ui.selectable_value(&mut self.s.live_mode, false, t!("prefs-source")).on_hover_text(t!("prefs-source-tip"));
                            ui.selectable_value(&mut self.s.live_mode, true, t!("note-mode-live")).on_hover_text(t!("prefs-live-tip"));
                        });
                        ui.add_space(4.0);
                        hint(ui, t!("prefs-live-hint"));
                    });
                    section(ui, t!("prefs-attachments"), &mut |ui| {
                        grid(ui, "attach-grid", &mut |ui| {
                            ui.label(t!("peek-folder"));
                            ui.add(egui::TextEdit::singleline(&mut self.s.attachments_folder).hint_text(t!("top-of-vault")).desired_width(220.0)).accessible_name(t!("prefs-attachments-folder"));
                            ui.end_row();
                        });
                        ui.add_space(4.0);
                        hint(ui, t!("prefs-attachments-hint"));
                    });
                    section(ui, t!("prefs-fonts"), &mut |ui| {
                        grid(ui, "notes-fonts", &mut |ui| {
                            ui.label(t!("prefs-font-interface"));
                            font_pick(ui, "f-ui", &mut self.s.ui_font, &t!("prefs-font-desktop", name = desktop.as_str()), &fams);
                            ui.end_row();
                            ui.label(t!("prefs-font-editor"));
                            font_pick(ui, "f-ed", &mut self.s.editor_font, t!("prefs-font-same"), &fams);
                            ui.end_row();
                            ui.label(t!("prefs-font-mono"));
                            font_pick(ui, "f-mono", &mut self.s.mono_font, &t!("prefs-font-system", name = system_mono.as_str()), &monos);
                            ui.end_row();
                            ui.label(t!("prefs-line-spacing"));
                            ui.horizontal(|ui| {
                                for (ls, label) in [(1.35, t!("prefs-compact")), (1.6, t!("prefs-comfortable")), (1.85, t!("prefs-roomy"))] {
                                    if ui.selectable_label((self.s.line_spacing - ls).abs() < 0.01, label).clicked() {
                                        self.s.line_spacing = ls;
                                    }
                                }
                            });
                            ui.end_row();
                            ui.label(t!("prefs-editor-size"));
                            ui.horizontal(|ui| {
                                for (pt, label) in [(13.0, t!("prefs-small")), (15.0, t!("prefs-medium")), (17.0, t!("prefs-large")), (20.0, t!("prefs-larger"))] {
                                    if ui.selectable_label(self.s.editor_size == pt, label).clicked() {
                                        self.s.editor_size = pt;
                                    }
                                }
                            });
                            ui.end_row();
                        });
                        ui.add_space(12.0);
                        // A sample in the editor's fonts.
                        egui::Frame::NONE.fill(v.extreme_bg_color).corner_radius(r_sm()).inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            let size = self.s.editor_size * fonts::scale();
                            ui.label(egui::RichText::new(t!("prefs-font-sample")).font(egui::FontId::new(size, rivet_look::live::editor_family()))); // check-app: allow (the note font the person picked; ui_font is the interface font)
                            ui.label(egui::RichText::new(t!("prefs-font-sample-code")).font(egui::FontId::monospace(size * 0.92)).color(weak));
                        });
                        ui.add_space(6.0);
                        hint(ui, t!("prefs-mono-hint"));
                    });
                    section(ui, t!("peek-notes"), &mut |ui| {
                        ui.checkbox(&mut self.s.show_properties, t!("prefs-show-properties"));
                        hint(ui, t!("prefs-autosave"));
                    });
                    section(ui, t!("prefs-spelling"), &mut |ui| {
                        if spell_dicts.is_empty() {
                            ui.add_enabled(false, egui::Checkbox::new(&mut false, t!("prefs-spell-check")));
                            hint(ui, t!("prefs-spell-none"));
                            return;
                        }
                        ui.checkbox(&mut self.s.spell_check, t!("prefs-spell-check"));
                        ui.add_space(6.0);
                        let system = rivet_spell::dicts::pick(&spell_dicts, None);
                        let system_label = match &system {
                            Some(d) => t!("prefs-spell-system-named", name = d.name()),
                            None => t!("prefs-spell-system").to_string(),
                        };
                        grid(ui, "notes-spelling", &mut |ui| {
                            ui.label(t!("prefs-spell-language"));
                            let shown = if self.s.spell_lang.is_empty() { system_label.clone() } else { rivet_spell::dicts::name(&self.s.spell_lang) };
                            ui.add_enabled_ui(self.s.spell_check, |ui| {
                                egui::ComboBox::from_id_salt("notes-spell-lang").selected_text(shown).width(260.0).show_ui(ui, |ui| {
                                    ui.selectable_value(&mut self.s.spell_lang, String::new(), &system_label);
                                    ui.separator();
                                    for d in &spell_dicts {
                                        ui.selectable_value(&mut self.s.spell_lang, d.lang.clone(), d.name());
                                    }
                                });
                            });
                            ui.end_row();
                        });
                        if system.is_none() && self.s.spell_lang.is_empty() {
                            ui.add_space(4.0);
                            hint(ui, t!("prefs-spell-no-system"));
                        } else {
                            ui.add_space(4.0);
                            hint(ui, t!("prefs-spell-hint"));
                        }
                    });
                    section(ui, t!("prefs-zen"), &mut |ui| {
                        ui.checkbox(&mut self.s.zen_dim, t!("prefs-zen-dim"));
                        let zen = self.s.keys.shown(&crate::keys::ZEN);
                        hint(ui, &if zen.is_empty() { t!("prefs-zen-hint").to_string() } else { t!("prefs-zen-hint-keys", keys = zen.as_str()) });
                    });
                }
                Page::Sidebar => {
                    section(ui, t!("prefs-panels"), &mut |ui| {
                        use crate::layout::Layout;
                        let stacked = self.s.layout.is_stacked();
                        let shown = self.s.layout.slots[0].shown();
                        let tabs_tip = match self.s.keys.shown(&crate::keys::SWITCH_PANELS) {
                            k if k.is_empty() => t!("prefs-tabs-tip").to_string(),
                            k => t!("prefs-tabs-tip-keys", keys = k),
                        };
                        ui.horizontal(|ui| {
                            if ui.selectable_label(!stacked, t!("side-tabs")).on_hover_text(tabs_tip).clicked() && stacked {
                                self.s.layout = Layout { split: self.s.layout.split, ..Layout::tabs(shown) };
                            }
                            if ui.selectable_label(stacked, t!("side-stacked")).on_hover_text(t!("prefs-stacked-tip")).clicked() && !stacked {
                                self.s.layout = Layout { split: self.s.layout.split, ..Layout::stacked() };
                            }
                        });
                    });
                }
                Page::Modules => {
                    section(ui, t!("prefs-super-todos"), &mut |ui| {
                        ui.checkbox(&mut self.s.super_todos, egui::RichText::new(t!("prefs-super-todos")).strong());
                        ui.add_space(2.0);
                        hint(ui, t!("prefs-super-todos-hint"));
                        ui.add_space(10.0);
                        ui.add_enabled_ui(self.s.super_todos, |ui| {
                            grid(ui, "todo-grid", &mut |ui| {
                                ui.label(t!("peek-todo-tags"));
                                let mut text = self.s.todo_tags.iter().map(|t| format!("#{t}")).collect::<Vec<_>>().join(", ");
                                if ui.add(egui::TextEdit::singleline(&mut text).hint_text(TAG_HINT).desired_width(240.0)).accessible_name(t!("peek-todo-tags")).changed() {
                                    self.s.todo_tags = text.split([',', ' ']).map(|t| t.trim().trim_start_matches('#').to_string()).filter(|t| !t.is_empty()).collect();
                                }
                                ui.end_row();
                            });
                        });
                    });
                    section(ui, t!("prefs-journal"), &mut |ui| {
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut self.s.journal_blocks, egui::RichText::new(t!("prefs-journal")).strong());
                            rivet_look::widgets::tag(ui, "Alpha", ui.visuals().selection.bg_fill);
                        });
                        ui.add_space(2.0);
                        hint(ui, t!("prefs-journal-hint"));
                    });
                    section(ui, t!("prefs-daily"), &mut |ui| {
                        ui.checkbox(&mut self.s.daily_notes, egui::RichText::new(t!("prefs-daily")).strong());
                        ui.add_space(2.0);
                        hint(ui, t!("prefs-daily-hint"));
                        ui.add_space(10.0);
                        ui.add_enabled_ui(self.s.daily_notes, |ui| {
                            grid(ui, "daily-grid", &mut |ui| {
                                ui.label(t!("peek-folder"));
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 4.0;
                                    ui.add(egui::TextEdit::singleline(&mut self.s.daily_folder).hint_text(t!("top-of-vault")).desired_width(200.0)).accessible_name(t!("prefs-daily-folder"));
                                    let btn = egui::Button::new(t!("prefs-choose")).corner_radius(rivet_look::theme::r_sm());
                                    egui::containers::menu::MenuButton::from_button(btn).ui(ui, |ui| {
                                        ui.set_min_width(200.0);
                                        if ui.button(t!("top-of-vault")).clicked() {
                                            self.s.daily_folder.clear();
                                            ui.close();
                                        }
                                        if !vault_folders.is_empty() {
                                            ui.separator();
                                        }
                                        egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                                            for f in &vault_folders {
                                                if ui.button(f.as_str()).clicked() {
                                                    self.s.daily_folder = f.clone();
                                                    ui.close();
                                                }
                                            }
                                        });
                                    });
                                });
                                ui.end_row();
                                ui.label("");
                                let f = self.s.daily_folder.trim_matches('/');
                                let name = format!("{}.md", chrono::Local::now().format("%Y-%m-%d")); // check-app: allow (ISO 8601, as the files and their names have it)
                                let shown = if f.is_empty() { name } else { format!("{f}/{name}") };
                                let fresh = !f.is_empty() && !vault_folders.iter().any(|x| x == f);
                                ui.label(egui::RichText::new(if fresh { t!("prefs-daily-today-fresh", path = shown) } else { t!("prefs-daily-today", path = shown) }).small().color(weak));
                                ui.end_row();
                                ui.label(t!("prefs-daily-template"));
                                let chosen = if self.s.daily_template.is_empty() { t!("prefs-none").to_string() } else { self.s.daily_template.clone() };
                                egui::ComboBox::from_id_salt("daily-template").selected_text(chosen).width(200.0).show_ui(ui, |ui| {
                                    ui.selectable_value(&mut self.s.daily_template, String::new(), t!("prefs-none"));
                                    for n in &template_names {
                                        ui.selectable_value(&mut self.s.daily_template, n.clone(), n.as_str());
                                    }
                                });
                                ui.end_row();
                            });
                        });
                    });
                    section(ui, t!("prefs-templates"), &mut |ui| {
                        hint(ui, t!("prefs-templates-hint"));
                        ui.add_space(10.0);
                        grid(ui, "templates-grid", &mut |ui| {
                            ui.label(t!("peek-folder"));
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 4.0;
                                ui.add(egui::TextEdit::singleline(&mut self.s.templates_folder).hint_text(crate::templates::FOLDER).desired_width(200.0)).accessible_name(t!("prefs-templates-folder"));
                                let btn = egui::Button::new(t!("prefs-choose")).corner_radius(rivet_look::theme::r_sm());
                                egui::containers::menu::MenuButton::from_button(btn).ui(ui, |ui| {
                                    ui.set_min_width(200.0);
                                    egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                                        for f in &vault_folders {
                                            if ui.button(f.as_str()).clicked() {
                                                self.s.templates_folder = f.clone();
                                                ui.close();
                                            }
                                        }
                                    });
                                });
                            });
                            ui.end_row();
                            ui.label("");
                            let count = template_names.len();
                            let said = match count {
                                0 => t!("prefs-templates-none").to_string(),
                                n => t!("prefs-templates-count", count = n),
                            };
                            ui.label(egui::RichText::new(said).small().color(weak));
                            ui.end_row();
                        });
                    });
                }
                Page::Vaults => {
                    let vaults = self.s.vaults.clone();
                    let current = self.vault.clone();
                    section(ui, t!("prefs-your-vaults"), &mut |ui| {
                        if vaults.is_empty() {
                            ui.label(egui::RichText::new(t!("prefs-none-yet")).color(weak));
                        }
                        for (i, p) in vaults.iter().enumerate() {
                            if i > 0 {
                                ui.separator();
                            }
                            ui.horizontal(|ui| {
                                let name = crate::vault::vault_name(p);
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.0;
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new(name).strong());
                                        if cloud.hidden(p) {
                                            burrow_bubble_client::ui::ai::hidden_tag(ui);
                                        }
                                    });
                                    ui.label(egui::RichText::new(p.display().to_string()).small().color(weak));
                                    if let Some(line) = cloud.share_line(p) {
                                        ui.label(egui::RichText::new(line).small().color(weak));
                                    }
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    if ui.add(rivet_look::widgets::with_role(ui, egui::Button::new(t!("prefs-forget")), rivet_look::glow::Role::Danger)).on_hover_text(t!("prefs-forget-tip")).clicked() {
                                        forget = Some(p.clone());
                                    }
                                    let here = current.as_ref() == Some(p);
                                    if ui.add_enabled(!here && p.is_dir(), egui::Button::new(if here { t!("prefs-vault-open") } else { t!("prefs-vault-switch") })).clicked() {
                                        open_vault = Some(p.clone());
                                    }
                                });
                            });
                            if cloud.server.as_ref().is_some_and(Option::is_some)
                                && cloud.syncs(p)
                                && let Some((line, bad)) = cloud.status(p)
                            {
                                ui.add(egui::Label::new(egui::RichText::new(line).small().color(if bad { v.error_fg_color } else { weak })).wrap());
                            }
                        }
                        ui.add_space(12.0);
                        ui.horizontal(|ui| {
                            if ui.button(t!("menu-open-vault")).clicked() {
                                ask_vault = true;
                            }
                            if can_add_memories && ui.button(t!("prefs-add-memories")).on_hover_text(t!("prefs-add-memories-tip")).clicked() {
                                add_memories = true;
                            }
                        });
                    });
                    let list = if cloud.server.as_ref().is_some_and(Option::is_some) { cloud.shared.clone().unwrap_or_default() } else { Vec::new() };
                    if !list.is_empty() {
                        section(ui, t!("prefs-shared"), &mut |ui| {
                            for sv in &list {
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 1.0;
                                        ui.label(&sv.name);
                                        ui.label(egui::RichText::new(if sv.read_only { t!("prefs-shared-read", name = sv.by.as_str()) } else { t!("prefs-shared-change", name = sv.by.as_str()) }).small().color(weak));
                                    });
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| match cloud.added(&sv.share) {
                                        Some(p) => {
                                            let here = self.vault.as_ref() == Some(p);
                                            if ui.add_enabled(!here, egui::Button::new(if here { t!("prefs-vault-open") } else { t!("prefs-vault-switch") })).clicked() {
                                                open_vault = Some(p.clone());
                                            }
                                        }
                                        None => {
                                            if ui.add_enabled(cloud.turning.is_none(), egui::Button::new(t!("prefs-add-shared"))).on_hover_text(t!("prefs-add-shared-tip")).clicked() {
                                                add_shared = Some(sv.clone());
                                            }
                                        }
                                    });
                                });
                            }
                        });
                    }
                }
                Page::Cloud => {
                    let vaults = self.s.vaults.clone();
                    // The vaults AI access lists: those that sync and are this person's own.
                    let items: Vec<(String, String)> = vaults.iter().filter(|p| cloud.syncs(p) && cloud.share_line(p).is_none()).map(|p| (crate::vault::vault_name(p), cloud.vault_id(p))).collect();
                    let ai = vaults.iter().any(|p| cloud.syncs(p)).then_some(burrow_bubble_client::ui::page::Ai { shared: &cloud.ai, app: "notes", items: &items });
                    let app = burrow_bubble_client::ui::page::App { id: "rivet-notes", why: t!("cloud-why"), settings: Some(t!("cloud-settings")), status: cloud_status.clone(), ai };
                    let mut page = std::mem::take(&mut cloud.page);
                    let did = page.show(
                        ui,
                        &section,
                        &app,
                        Some(&mut |ui, _| {
                            let mut all = cloud.vaults_on();
                            if ui.checkbox(&mut all, t!("cloud-sync-vaults")).changed()
                                && let Err(e) = cloud.turn_vaults(all)
                            {
                                settings_error = Some(e);
                            }
                            hint(ui, if all { t!("cloud-sync-vaults-on") } else { t!("cloud-sync-vaults-off") });
                            if all {
                                let busy = cloud.turning.is_some();
                                ui.indent("cloud-vaults", |ui| {
                                    ui.visuals_mut().indent_has_left_vline = false;
                                    for p in &vaults {
                                        let mut on = cloud.syncs(p);
                                        if ui.add_enabled(!busy, egui::Checkbox::new(&mut on, crate::vault::vault_name(p))).changed() {
                                            toggle = Some((p.clone(), on));
                                        }
                                    }
                                });
                            }
                            ui.add_space(4.0);
                        }),
                    );
                    drop(app);
                    cloud.page = page;
                    cloud_did = did;
                }
                Page::Tools => {
                    prefs::tools(ui, "Rivet Notes", "notes", &crate::mcp::tools(), &mut self.s.ai);
                }
                Page::Plugins => {
                    rivet_ext::ui::page(ui, &mut self.plugins.host, "Rivet Notes");
                }
                Page::Keyboard => {
                    let fixed: Vec<rivet_look::keys::Fixed> = crate::keys::FIXED.iter().chain(if self.s.journal_blocks { crate::keys::JOURNAL_KEYS } else { &[] }).copied().collect();
                    rivet_look::keys::page(ui, "notes", &mut self.s.keys, &fixed);
                }
                Page::About => {
                    prefs::about(ui, about_icon.as_ref(), "Rivet Notes", env!("CARGO_PKG_VERSION"), t!("about-line"));
                }
            }
        });
        self.prefs_win = win;
        if let Some(i) = shown.picked {
            self.prefs_page = Page::ALL[i];
        }
        if !shown.open {
            self.prefs_open = false;
        }
        self.cloud = cloud;
        if let Some(e) = settings_error {
            self.note_msg = Some((e, true));
        }
        let live = self.shot.is_none();
        match cloud_did {
            Some(burrow_bubble_client::ui::page::Did::Sync) => {
                self.cloud.kick();
                if let Some(s) = &self.cloud.settings {
                    s.kick();
                }
            }
            Some(burrow_bubble_client::ui::page::Did::Connection) => self.cloud.connection_changed(),
            None => {}
        }
        if let Some((p, on)) = toggle
            && live
        {
            let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            if on {
                let (tx, rx) = std::sync::mpsc::channel();
                let ctx = ctx.clone();
                std::thread::spawn(move || {
                    let r = burrow_bubble_client::Server::saved().ok_or_else(|| t!("cloud-not-paired-again").to_string()).and_then(|s| crate::cloud::turn_on(&p, &s));
                    let _ = tx.send(r);
                    ctx.request_repaint();
                });
                self.cloud.turning = Some(rx);
            } else {
                self.note_msg = Some(match crate::cloud::turn_off(&p) {
                    Ok(()) => (t!("cloud-stopped", name = name), false),
                    Err(e) => (e, true),
                });
                self.cloud.look_again();
            }
        }
        if let Some(sv) = add_shared
            && live
        {
            let p = crate::cloud::shared_home(&sv);
            if !self.s.vaults.contains(&p) {
                self.s.vaults.push(p.clone());
            }
            let (tx, rx) = std::sync::mpsc::channel();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let r = burrow_bubble_client::Server::saved().ok_or_else(|| t!("cloud-not-paired-again").to_string()).and_then(|s| crate::cloud::add_shared(&p, &sv, &s));
                let _ = tx.send(r);
                ctx.request_repaint();
            });
            self.cloud.turning = Some(rx);
        }
        if let Some(p) = forget {
            self.s.vaults.retain(|x| *x != p);
        }
        if let Some(p) = open_vault {
            self.open_vault(p);
        }
        if ask_vault {
            self.ask_vault();
        }
        if add_memories && live {
            self.add_memories(if memories_on_server { crate::vault::rivet_memories_synced() } else { crate::vault::rivet_memories() }, ctx);
        }
        if self.s != before {
            self.s.save();
        }
    }
}
