//! Preferences, on the shared layout like Rivet Shell's Settings: a sidebar of pages on the
//! left, the page's settings on cards on the right.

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
    /// What the page is for, under its title.
    fn about(self) -> &'static str {
        match self {
            Page::Appearance => "Light or dark, the accent, icons and the note's width",
            Page::Editor => "Live or source editing, fonts, spelling and attachments",
            Page::Sidebar => "How folders and tags share the sidebar",
            Page::Vaults => "Your vaults, and vaults shared with you",
            Page::Modules => "Super todos, journal blocks, daily notes and templates",
            Page::Cloud => "Your Burrow, and what syncs with it",
            Page::Tools => "What AI assistants can use, and when they ask",
            Page::Plugins => "What plugins add to Notes, and which are on",
            Page::Keyboard => "Keys and what they do",
            Page::About => "",
        }
    }
    /// More words the sidebar's search finds the page by.
    fn keywords(self) -> &'static str {
        match self {
            Page::Appearance => "theme dark light colors menu bar headings",
            Page::Editor => "markdown font spacing properties frontmatter save zen focus dim spelling spell check dictionary language",
            Page::Sidebar => "folders tags panels",
            Page::Vaults => "folders open add shared",
            Page::Modules => "todo daily journal templates",
            Page::Cloud => "sync server pair",
            Page::Tools => "ai assistant agent tools claude codex",
            Page::Plugins => "plugins extensions add-ons panels templates commands",
            Page::Keyboard => "shortcuts keys",
            Page::About => "version",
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
        let tabs: Vec<prefs::Tab> = Page::ALL.iter().zip(&tab_icons).map(|(p, icon)| prefs::Tab::new(p.label(), icon.as_ref()).about(p.about()).keywords(p.keywords()).apart(*p == Page::About)).collect();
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
                    section(ui, "Icons", &mut |ui| {
                        grid(ui, "notes-icons", &mut |ui| {
                            ui.label("Icon set");
                            ui.horizontal(|ui| {
                                ui.selectable_value(&mut self.s.builtin_icons, true, "Rivet's own").on_hover_text("Rivet's icon kit, colored from your theme");
                                ui.selectable_value(&mut self.s.builtin_icons, false, "Desktop icon theme");
                            });
                            ui.end_row();
                        });
                    });
                    section(ui, "Default note width", &mut |ui| {
                        ui.horizontal(|ui| {
                            ui.selectable_value(&mut self.s.centered, false, "Full width").on_hover_text("The text uses the whole window");
                            ui.selectable_value(&mut self.s.centered, true, "Centered").on_hover_text("The text keeps to a readable column in the middle");
                        });
                        ui.add_space(4.0);
                        hint(ui, "A width chosen in Peek is kept for that note.");
                    });
                    section(ui, "Headings", &mut |ui| {
                        ui.checkbox(&mut self.s.colored_headings, "Colored headings");
                        hint(ui, "Each level gets a color from your theme, in live mode and the reading view.");
                    });
                    section(ui, "Window", &mut |ui| {
                        ui.checkbox(&mut self.s.show_menubar, "Menu bar");
                        ui.checkbox(&mut self.s.show_statusbar, "Status bar");
                        ui.checkbox(&mut self.s.show_sidebar, "Sidebar");
                        ui.checkbox(&mut self.s.show_peek, "Peek");
                        ui.checkbox(&mut self.s.show_breadcrumbs, "Breadcrumbs above the note's title");
                    });
                }
                Page::Editor => {
                    let (fams, monos) = fonts_lists.clone().unwrap_or_default();
                    let desktop = fonts::desktop_font_cached().map(|(f, _)| f).unwrap_or_else(|| "Sans".into());
                    let system_mono = fonts::system_mono_name();
                    section(ui, "Editing mode", &mut |ui| {
                        ui.horizontal(|ui| {
                            ui.selectable_value(&mut self.s.live_mode, false, "Source").on_hover_text("Markdown as written, with colors");
                            ui.selectable_value(&mut self.s.live_mode, true, "Live").on_hover_text("Rendered, except the line you're editing");
                        });
                        ui.add_space(4.0);
                        hint(ui, "Live: you still write Markdown, but each line shows rendered once you leave it.");
                    });
                    section(ui, "Attachments", &mut |ui| {
                        grid(ui, "attach-grid", &mut |ui| {
                            ui.label("Folder");
                            ui.add(egui::TextEdit::singleline(&mut self.s.attachments_folder).hint_text("Top of the vault").desired_width(220.0)).accessible_name("Attachments folder");
                            ui.end_row();
                        });
                        ui.add_space(4.0);
                        hint(ui, "Files dropped on a note are copied here and linked where the cursor is; pictures show in the note.");
                    });
                    section(ui, "Fonts", &mut |ui| {
                        grid(ui, "notes-fonts", &mut |ui| {
                            ui.label("Interface");
                            font_pick(ui, "f-ui", &mut self.s.ui_font, &format!("Like the desktop ({desktop})"), &fams);
                            ui.end_row();
                            ui.label("Editor");
                            font_pick(ui, "f-ed", &mut self.s.editor_font, "Same as the interface", &fams);
                            ui.end_row();
                            ui.label("Monospace");
                            font_pick(ui, "f-mono", &mut self.s.mono_font, &format!("System ({system_mono})"), &monos);
                            ui.end_row();
                            ui.label("Line spacing");
                            ui.horizontal(|ui| {
                                for (ls, label) in [(1.35, "Compact"), (1.6, "Comfortable"), (1.85, "Roomy")] {
                                    if ui.selectable_label((self.s.line_spacing - ls).abs() < 0.01, label).clicked() {
                                        self.s.line_spacing = ls;
                                    }
                                }
                            });
                            ui.end_row();
                            ui.label("Editor size");
                            ui.horizontal(|ui| {
                                for (pt, label) in [(13.0, "Small"), (15.0, "Medium"), (17.0, "Large"), (20.0, "Larger")] {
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
                            ui.label(egui::RichText::new("Notes are written in this font.").font(egui::FontId::new(size, rivet_look::live::editor_family()))); // check-app: allow (the note font the person picked; ui_font is the interface font)
                            ui.label(egui::RichText::new("let code = \"in this one\";").font(egui::FontId::monospace(size * 0.92)).color(weak));
                        });
                        ui.add_space(6.0);
                        hint(ui, "Monospace is for code blocks, `inline code` and other embedded text.");
                    });
                    section(ui, "Notes", &mut |ui| {
                        ui.checkbox(&mut self.s.show_properties, "Show properties (the frontmatter) above the text");
                        hint(ui, "Notes save a second after you stop typing.");
                    });
                    section(ui, "Spelling", &mut |ui| {
                        if spell_dicts.is_empty() {
                            ui.add_enabled(false, egui::Checkbox::new(&mut false, "Underline misspelled words"));
                            hint(ui, "Install a Hunspell dictionary for your language to check spelling.");
                            return;
                        }
                        ui.checkbox(&mut self.s.spell_check, "Underline misspelled words");
                        ui.add_space(6.0);
                        let system = rivet_spell::dicts::pick(&spell_dicts, None);
                        let system_label = match &system {
                            Some(d) => format!("Like the system: {}", d.name()),
                            None => "Like the system".to_string(),
                        };
                        grid(ui, "notes-spelling", &mut |ui| {
                            ui.label("Language");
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
                            hint(ui, "There's no dictionary for the system's language. Pick one to check spelling.");
                        } else {
                            ui.add_space(4.0);
                            hint(ui, "Right-click an underlined word for suggestions.");
                        }
                    });
                    section(ui, "Zen mode", &mut |ui| {
                        ui.checkbox(&mut self.s.zen_dim, "Dim all but the paragraph you're writing");
                        let zen = self.s.keys.shown(&crate::keys::ZEN);
                        hint(ui, &if zen.is_empty() { "Zen mode shows only the note. Esc leaves it.".to_string() } else { format!("Zen mode ({zen}) shows only the note. Esc or {zen} leaves it.") });
                    });
                }
                Page::Sidebar => {
                    section(ui, "Panels", &mut |ui| {
                        use crate::layout::Layout;
                        let stacked = self.s.layout.is_stacked();
                        let shown = self.s.layout.slots[0].shown();
                        let tabs_tip = match self.s.keys.shown(&crate::keys::SWITCH_PANELS) {
                            k if k.is_empty() => "Folders and tags share the sidebar".to_string(),
                            k => format!("Folders and tags share the sidebar ({k} switches)"),
                        };
                        ui.horizontal(|ui| {
                            if ui.selectable_label(!stacked, "Tabs").on_hover_text(tabs_tip).clicked() && stacked {
                                self.s.layout = Layout { split: self.s.layout.split, ..Layout::tabs(shown) };
                            }
                            if ui.selectable_label(stacked, "Stacked").on_hover_text("Tags below folders").clicked() && !stacked {
                                self.s.layout = Layout { split: self.s.layout.split, ..Layout::stacked() };
                            }
                        });
                    });
                }
                Page::Modules => {
                    section(ui, "Super todos", &mut |ui| {
                        ui.checkbox(&mut self.s.super_todos, egui::RichText::new("Super todos").strong());
                        ui.add_space(2.0);
                        hint(ui, "A todo with a todo tag gets a due date, priority and tags, and shows on the Todos page.");
                        ui.add_space(10.0);
                        ui.add_enabled_ui(self.s.super_todos, |ui| {
                            grid(ui, "todo-grid", &mut |ui| {
                                ui.label("Todo tags");
                                let mut text = self.s.todo_tags.iter().map(|t| format!("#{t}")).collect::<Vec<_>>().join(", ");
                                if ui.add(egui::TextEdit::singleline(&mut text).hint_text("#task").desired_width(240.0)).accessible_name("Todo tags").changed() {
                                    self.s.todo_tags = text.split([',', ' ']).map(|t| t.trim().trim_start_matches('#').to_string()).filter(|t| !t.is_empty()).collect();
                                }
                                ui.end_row();
                            });
                        });
                    });
                    section(ui, "Journal blocks", &mut |ui| {
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut self.s.journal_blocks, egui::RichText::new("Journal blocks").strong());
                            rivet_look::widgets::tag(ui, "Alpha", ui.visuals().selection.bg_fill);
                        });
                        ui.add_space(2.0);
                        hint(ui, "Bullets you can fold, move, select and zoom into. Your lists stay plain Markdown either way.");
                    });
                    section(ui, "Daily notes", &mut |ui| {
                        ui.checkbox(&mut self.s.daily_notes, egui::RichText::new("Daily notes").strong());
                        ui.add_space(2.0);
                        hint(ui, "A note for each day, named by its date. Ctrl+D (or the + button) opens today's, making it if needed.");
                        ui.add_space(10.0);
                        ui.add_enabled_ui(self.s.daily_notes, |ui| {
                            grid(ui, "daily-grid", &mut |ui| {
                                ui.label("Folder");
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 4.0;
                                    ui.add(egui::TextEdit::singleline(&mut self.s.daily_folder).hint_text("Top of the vault").desired_width(200.0)).accessible_name("Daily notes folder");
                                    let btn = egui::Button::new("Choose…").corner_radius(rivet_look::theme::r_sm());
                                    egui::containers::menu::MenuButton::from_button(btn).ui(ui, |ui| {
                                        ui.set_min_width(200.0);
                                        if ui.button("Top of the vault").clicked() {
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
                                let name = format!("{}.md", chrono::Local::now().format("%Y-%m-%d"));
                                let shown = if f.is_empty() { name } else { format!("{f}/{name}") };
                                let fresh = !f.is_empty() && !vault_folders.iter().any(|x| x == f);
                                ui.label(egui::RichText::new(format!("Today's note: {shown}{}", if fresh { " (the folder is made when needed)" } else { "" })).small().color(weak));
                                ui.end_row();
                                ui.label("Template");
                                let chosen = if self.s.daily_template.is_empty() { "None".to_string() } else { self.s.daily_template.clone() };
                                egui::ComboBox::from_id_salt("daily-template").selected_text(chosen).width(200.0).show_ui(ui, |ui| {
                                    ui.selectable_value(&mut self.s.daily_template, String::new(), "None");
                                    for n in &template_names {
                                        ui.selectable_value(&mut self.s.daily_template, n.clone(), n.as_str());
                                    }
                                });
                                ui.end_row();
                            });
                        });
                    });
                    section(ui, "Templates", &mut |ui| {
                        hint(ui, "Notes in this folder are templates. They stay out of search, tags and the Todos page.");
                        ui.add_space(10.0);
                        grid(ui, "templates-grid", &mut |ui| {
                            ui.label("Folder");
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 4.0;
                                ui.add(egui::TextEdit::singleline(&mut self.s.templates_folder).hint_text(crate::templates::FOLDER).desired_width(200.0)).accessible_name("Templates folder");
                                let btn = egui::Button::new("Choose…").corner_radius(rivet_look::theme::r_sm());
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
                                0 => "No templates yet. Add a note to this folder to make one.".to_string(),
                                1 => "1 template. Ctrl+Alt+N makes a note from one.".to_string(),
                                n => format!("{n} templates. Ctrl+Alt+N makes a note from one."),
                            };
                            ui.label(egui::RichText::new(said).small().color(weak));
                            ui.end_row();
                        });
                    });
                }
                Page::Vaults => {
                    let vaults = self.s.vaults.clone();
                    let current = self.vault.clone();
                    section(ui, "Your vaults", &mut |ui| {
                        if vaults.is_empty() {
                            ui.label(egui::RichText::new("None yet.").color(weak));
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
                                    if ui.button("Forget").on_hover_text("Take it off this list (the folder stays as it is)").clicked() {
                                        forget = Some(p.clone());
                                    }
                                    let here = current.as_ref() == Some(p);
                                    if ui.add_enabled(!here && p.is_dir(), egui::Button::new(if here { "Open" } else { "Switch" })).clicked() {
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
                            if ui.button("Open Folder as Vault…").clicked() {
                                ask_vault = true;
                            }
                            if can_add_memories && ui.button("Add Rivet Memories").on_hover_text("Where Riveting keeps what each Rivet and room remembers").clicked() {
                                add_memories = true;
                            }
                        });
                    });
                    let list = if cloud.server.as_ref().is_some_and(Option::is_some) { cloud.shared.clone().unwrap_or_default() } else { Vec::new() };
                    if !list.is_empty() {
                        section(ui, "Shared with me", &mut |ui| {
                            for sv in &list {
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 1.0;
                                        ui.label(&sv.name);
                                        ui.label(egui::RichText::new(format!("Shared by {}, {}", sv.by, if sv.read_only { "to read" } else { "to read and change" })).small().color(weak));
                                    });
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| match cloud.added(&sv.share) {
                                        Some(p) => {
                                            let here = self.vault.as_ref() == Some(p);
                                            if ui.add_enabled(!here, egui::Button::new(if here { "Open" } else { "Switch" })).clicked() {
                                                open_vault = Some(p.clone());
                                            }
                                        }
                                        None => {
                                            if ui.add_enabled(cloud.turning.is_none(), egui::Button::new("Add to Notes")).on_hover_text("Keeps a copy on this computer, synced with the server").clicked() {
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
                    let app = burrow_bubble_client::ui::page::App {
                        id: "rivet-notes",
                        why: "Pair this computer with your Burrow to keep your vaults the same on every device.",
                        settings: Some("Keeps Notes' look, fonts and editor choices the same on every paired computer."),
                        status: cloud_status.clone(),
                        ai,
                    };
                    let mut page = std::mem::take(&mut cloud.page);
                    let did = page.show(
                        ui,
                        &section,
                        &app,
                        Some(&mut |ui, _| {
                            let mut all = cloud.vaults_on();
                            if ui.checkbox(&mut all, "Sync vaults").changed()
                                && let Err(e) = cloud.turn_vaults(all)
                            {
                                settings_error = Some(e);
                            }
                            hint(ui, if all { "Keeps each vault turned on here the same on every paired device." } else { "No vault syncs while this is off. Each vault keeps its own switch for when it's on again." });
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
                    prefs::about(ui, about_icon.as_ref(), "Rivet Notes", env!("CARGO_PKG_VERSION"), "Markdown notes in plain folders, with links, tags and todos.");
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
                    let r = burrow_bubble_client::Server::saved().ok_or_else(|| "This computer isn't paired with a Burrow Bubble server any more. Pair it again.".to_string()).and_then(|s| crate::cloud::turn_on(&p, &s));
                    let _ = tx.send(r);
                    ctx.request_repaint();
                });
                self.cloud.turning = Some(rx);
            } else {
                self.note_msg = Some(match crate::cloud::turn_off(&p) {
                    Ok(()) => (format!("{name} stopped syncing. Its notes stay here and on the server."), false),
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
                let r = burrow_bubble_client::Server::saved().ok_or_else(|| "This computer isn't paired with a Burrow Bubble server any more. Pair it again.".to_string()).and_then(|s| crate::cloud::add_shared(&p, &sv, &s));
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
