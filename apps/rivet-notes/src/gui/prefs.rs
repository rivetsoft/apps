//! Preferences, laid out like Rivet Files' and Rivet FTP's: a sidebar of pages on the left,
//! the page's settings on cards on the right.

use std::path::PathBuf;

use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::theme::{ACCENTS, Mode, paint_tex, r_lg, r_md, r_sm, selected_tile};
use rivet_look::{fonts, windows};

use super::draw::font_pick;
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Page {
    Appearance,
    Editor,
    Sidebar,
    Vaults,
    Modules,
    Keyboard,
    About,
}

impl Page {
    const ALL: [Page; 7] = [Page::Appearance, Page::Editor, Page::Sidebar, Page::Vaults, Page::Modules, Page::Keyboard, Page::About];
    fn label(self) -> &'static str {
        match self {
            Page::Appearance => "Appearance",
            Page::Editor => "Editor",
            Page::Sidebar => "Sidebar",
            Page::Vaults => "Vaults",
            Page::Modules => "Modules",
            Page::Keyboard => "Keyboard",
            Page::About => "About",
        }
    }
    fn icons(self) -> &'static [&'static str] {
        match self {
            Page::Appearance => &["preferences-desktop-appearance-symbolic", "applications-graphics-symbolic", "view-reveal-symbolic"],
            Page::Editor => &["document-edit-symbolic", "text-editor-symbolic"],
            Page::Sidebar => &["sidebar-show-symbolic", "view-sidebar-symbolic"],
            Page::Vaults => &["folder-symbolic", "folder-documents-symbolic"],
            Page::Modules => &["view-grid-symbolic", "application-x-addon-symbolic"],
            Page::Keyboard => &["preferences-desktop-keyboard-shortcuts-symbolic", "input-keyboard-symbolic", "edit-find-symbolic"],
            Page::About => &["help-about-symbolic", "dialog-information-symbolic"],
        }
    }
    pub(crate) fn from_name(n: &str) -> Page {
        Page::ALL.into_iter().find(|p| p.label().eq_ignore_ascii_case(n)).unwrap_or(Page::Appearance)
    }
}

/// The keys, for the Keyboard page.
const KEYS: [(&str, &[(&str, &str)]); 3] = [
    ("Notes", &[("New note", "Ctrl+N"), ("New folder", "Shift+Ctrl+N"), ("Daily note (Daily notes module)", "Ctrl+D"), ("Make a super todo (Super todos module)", "Shift+Ctrl+T"), ("Save now", "Ctrl+S"), ("Rename the note", "F2"), ("Move the note to the Trash", "Delete"), ("Search", "Ctrl+F"), ("Quick Open: go to a note", "Ctrl+P"), ("Quick Actions: every command", "Shift+Ctrl+P")]),
    ("View", &[("Reading view (Esc closes it)", "Ctrl+Space"), ("Switch folders / tags", "Ctrl+T"), ("Show or hide the sidebar", "F9"), ("Show or hide Peek", "F11"), ("Show or hide the menu bar", "Ctrl+M"), ("Preferences", "Ctrl+,")]),
    ("Formatting", &[]),
];

impl NotesApp {
    pub(super) fn prefs_window(&mut self, ctx: &egui::Context) {
        let mut chrome = windows::Chrome { title: "Preferences".into(), icon: self.icon(ctx, &["preferences-system-symbolic", "emblem-system-symbolic"], 16.0), close: self.icon(ctx, &["window-close-symbolic"], 14.0), flush: false };
        // The page sidebar runs to the window's edges.
        chrome.flush = true;
        let area = ctx.content_rect().shrink(6.0);
        let about_icon = self.app_icon(ctx);
        let tab_icons: Vec<Option<egui::TextureHandle>> = Page::ALL.iter().map(|p| self.icon(ctx, p.icons(), 16.0)).collect();
        if self.about_open {
            self.prefs_page = Page::About;
            self.about_open = false;
        }
        let page_now = self.prefs_page;
        let mut pick: Option<Page> = None;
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
        // Rivet Cloud's part of the Vaults page: what it shows, and what was chosen there.
        let mut cloud = std::mem::take(&mut self.cloud);
        cloud.refresh(&self.s.vaults, ctx);
        let mut toggle: Option<(PathBuf, bool)> = None;
        let mut pair_now = false;
        let mut add_shared: Option<crate::cloud::SharedVault> = None;
        let mut settings_error: Option<String> = None;
        let vault_folders = self.folders.clone();
        let fonts_lists = if page_now == Page::Editor { Some(self.families.get_or_insert_with(|| (fonts::families(), fonts::mono_families())).clone()) } else { None };
        let shown = windows::show(ctx, &mut win, &chrome, area, Vec2::new(600.0, 380.0), |ui| {
            let v = ui.visuals().clone();
            let weak = v.weak_text_color();
            let full_h = ui.available_height();
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                // ---- the pages
                let side_fill = windows::sidebar_fill(&v);
                egui::Frame::NONE
                    .fill(side_fill)
                    .corner_radius(egui::CornerRadius { sw: r_lg(), ..Default::default() })
                    .inner_margin(egui::Margin { left: 10, right: 10, top: 6, bottom: 4 })
                    .show(ui, |ui| {
                        ui.set_width(168.0);
                        ui.set_min_height(full_h - 10.0);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            for (i, p) in Page::ALL.iter().enumerate() {
                                if *p == Page::About {
                                    ui.add_space(10.0);
                                }
                                let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::click());
                                let sel = *p == page_now;
                                let resp = resp.role(Role::Tab, p.label()).selected(sel);
                                if sel {
                                    let (fill, stroke) = selected_tile(&v, side_fill);
                                    ui.painter().rect_filled(r, r_sm(), fill);
                                    ui.painter().rect_stroke(r, r_sm(), stroke, egui::StrokeKind::Inside);
                                } else if resp.hovered() {
                                    ui.painter().rect_filled(r, r_sm(), v.widgets.hovered.weak_bg_fill);
                                }
                                let fg = if sel { v.strong_text_color() } else { v.text_color() };
                                if let Some(t) = &tab_icons[i] {
                                    paint_tex(ui.painter(), t, Rect::from_center_size(Pos2::new(r.left() + 20.0, r.center().y), Vec2::splat(16.0)), fg);
                                }
                                ui.painter().text(Pos2::new(r.left() + 40.0, r.center().y), egui::Align2::LEFT_CENTER, p.label(), fonts::ui_font(13.5), fg);
                                if resp.clicked() {
                                    pick = Some(*p);
                                }
                            }
                        });
                    });
                // ---- the page
                ui.vertical(|ui| {
                    let mut scroll = egui::ScrollArea::vertical().id_salt(("notes-prefs", page_now as u8)).auto_shrink([false, false]);
                    // Test hook: RIVET_NOTES_SCROLL=PIXELS scrolls the page down that far.
                    if let Some(y) = std::env::var("RIVET_NOTES_SCROLL").ok().and_then(|v| v.parse().ok()).filter(|_| self.shot.is_some()) {
                        scroll = scroll.vertical_scroll_offset(y);
                    }
                    scroll.show(ui, |ui| {
                        egui::Frame::NONE.inner_margin(egui::Margin { left: 26, right: 22, top: 18, bottom: 22 }).show(ui, |ui| {
                            ui.set_width(ui.available_width().max(360.0));
                            ui.spacing_mut().item_spacing = Vec2::new(10.0, 8.0);
                            ui.spacing_mut().button_padding = Vec2::new(10.0, 4.0);
                            let card = v.faint_bg_color;
                            let section = |ui: &mut egui::Ui, title: &str, body: &mut dyn FnMut(&mut egui::Ui)| {
                                ui.label(egui::RichText::new(title).strong().size(14.5));
                                ui.add_space(4.0);
                                egui::Frame::NONE.fill(card).corner_radius(r_md()).inner_margin(egui::Margin::symmetric(18, 16)).show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    body(ui);
                                });
                                ui.add_space(22.0);
                            };
                            let hint = |ui: &mut egui::Ui, text: &str| {
                                ui.add(egui::Label::new(egui::RichText::new(text).small().color(weak)).wrap());
                            };
                            let grid = |ui: &mut egui::Ui, id: &str, body: &mut dyn FnMut(&mut egui::Ui)| {
                                egui::Grid::new(id).num_columns(2).spacing([24.0, 16.0]).min_col_width(120.0).show(ui, |ui| body(ui));
                            };
                            if page_now != Page::About {
                                ui.label(egui::RichText::new(page_now.label()).size(20.0).strong());
                                ui.add_space(14.0);
                            }
                            match page_now {
                                Page::Appearance => {
                                    section(ui, "Style", &mut |ui| {
                                        rivet_look::style::choice(ui, &mut self.s.style);
                                    });
                                    section(ui, "Desktop colors", &mut |ui| {
                                        ui.checkbox(&mut self.s.follow_desktop_colors, "Follow desktop colors");
                                        match (&pal, rivet_look::palette::follows(pal.as_ref(), self.s.follow_desktop_colors)) {
                                            (Some(p), true) => {
                                                ui.add_space(4.0);
                                                ui.horizontal(|ui| {
                                                    ui.spacing_mut().item_spacing.x = 6.0;
                                                    for c in [p.accent, p.window_bg, p.view_bg, p.window_fg].into_iter().flatten() {
                                                        let (r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                                                        ui.painter().rect_filled(r, rivet_look::theme::r_xs(), c);
                                                        ui.painter().rect_stroke(r, rivet_look::theme::r_xs(), Stroke::new(1.0, weak), egui::StrokeKind::Inside);
                                                    }
                                                    ui.label(egui::RichText::new(p.source_label()).small().color(weak));
                                                });
                                            }
                                            (None, true) => hint(ui, "No desktop color file was found, so Light or dark and Accent below are used."),
                                            _ => hint(ui, "Light or dark and Accent below are used."),
                                        }
                                    });
                                    let manual = rivet_look::palette::shown(pal.as_ref(), self.s.follow_desktop_colors).is_none();
                                    section(ui, "Colors", &mut |ui| {
                                        grid(ui, "notes-look", &mut |ui| {
                                            ui.label("Light or dark");
                                            ui.add_enabled_ui(manual, |ui| {
                                                ui.horizontal(|ui| {
                                                    ui.selectable_value(&mut self.s.theme, Mode::System, "Follow system");
                                                    ui.selectable_value(&mut self.s.theme, Mode::Light, "Light");
                                                    ui.selectable_value(&mut self.s.theme, Mode::Dark, "Dark");
                                                });
                                            });
                                            ui.end_row();
                                            ui.label("Accent");
                                            ui.add_enabled_ui(manual, |ui| {
                                                ui.horizontal(|ui| {
                                                    ui.spacing_mut().item_spacing.x = 8.0;
                                                    for (c, name) in ACCENTS {
                                                        let (r, resp) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::click());
                                                        let col = Color32::from_rgb(c[0], c[1], c[2]);
                                                        ui.painter().circle_filled(r.center(), 9.0, if manual { col } else { col.gamma_multiply(0.4) });
                                                        if self.s.accent == c {
                                                            ui.painter().circle_stroke(r.center(), 11.0, Stroke::new(2.0, ui.visuals().strong_text_color()));
                                                        }
                                                        if resp.role(Role::RadioButton, name).selected(self.s.accent == c).on_hover_text(name).clicked() && manual {
                                                            self.s.accent = c;
                                                        }
                                                    }
                                                });
                                            });
                                            ui.end_row();
                                            ui.label("Text size");
                                            ui.horizontal(|ui| {
                                                if ui.selectable_label(self.s.text_size == 0.0, "Like the desktop").clicked() {
                                                    self.s.text_size = 0.0;
                                                }
                                                for (pt, label) in [(12.5, "Small"), (13.5, "Medium"), (15.0, "Large")] {
                                                    if ui.selectable_label(self.s.text_size == pt, label).clicked() {
                                                        self.s.text_size = pt;
                                                    }
                                                }
                                            });
                                            ui.end_row();
                                        });
                                        if !manual {
                                            ui.add_space(10.0);
                                            hint(ui, "Your desktop colors are in charge. Turn off Follow desktop colors to choose light or dark and an accent here.");
                                        }
                                    });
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
                                        hint(ui, "For every note, unless a note has its own width: choosing a width in Peek (F11) sets it for that note only.");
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
                                            ui.label(egui::RichText::new("Notes are written in this font.").font(egui::FontId::new(size, rivet_look::live::editor_family())));
                                            ui.label(egui::RichText::new("let code = \"in this one\";").font(egui::FontId::monospace(size * 0.92)).color(weak));
                                        });
                                        ui.add_space(6.0);
                                        hint(ui, "Monospace is for code blocks, `inline code` and other embedded text.");
                                    });
                                    section(ui, "Notes", &mut |ui| {
                                        ui.checkbox(&mut self.s.show_properties, "Show properties (the frontmatter) above the text");
                                        hint(ui, "Notes save a second after you stop typing.");
                                    });
                                }
                                Page::Sidebar => {
                                    section(ui, "Panels", &mut |ui| {
                                        use crate::layout::Layout;
                                        let stacked = self.s.layout.is_stacked();
                                        let shown = self.s.layout.slots[0].shown();
                                        ui.horizontal(|ui| {
                                            if ui.selectable_label(!stacked, "Tabs").on_hover_text("Folders and tags share the sidebar (Ctrl+T switches)").clicked() && stacked {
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
                                        hint(ui, "A todo (- [ ]) with a todo tag becomes a super todo: it gets a due date, priority and tags, and shows on the Todos page. Shift+Ctrl+T makes the line at the cursor one.");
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
                                            });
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
                                                            rivet_cloud_client::ui::ai::hidden_tag(ui);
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
                                            if cloud.server.as_ref().is_some_and(Option::is_some) {
                                                let mut on = cloud.syncs(p);
                                                let busy = cloud.turning.is_some();
                                                if ui.add_enabled(!busy, egui::Checkbox::new(&mut on, "Sync with Rivet Cloud")).changed() {
                                                    toggle = Some((p.clone(), on));
                                                }
                                                if on && let Some((line, bad)) = cloud.status(p) {
                                                    ui.add(egui::Label::new(egui::RichText::new(line).small().color(if bad { v.error_fg_color } else { weak })).wrap());
                                                }
                                                if on && cloud.share_line(p).is_none() {
                                                    rivet_cloud_client::ui::ai::item_switch(ui, &cloud.ai, "notes", &cloud.vault_id(p));
                                                }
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
                                    section(ui, "Rivet Cloud", &mut |ui| match cloud.server.clone() {
                                        None => {
                                            ui.label(egui::RichText::new("Looking…").color(weak));
                                        }
                                        Some(Some(url)) => {
                                            ui.label(format!("Paired with {url}"));
                                            match cloud.address.show(ui, &url) {
                                                Some(rivet_cloud_client::ui::address::Change::Server(new)) => {
                                                    cloud.server = Some(Some(new));
                                                    cloud.kick();
                                                }
                                                Some(rivet_cloud_client::ui::address::Change::Forgotten) => cloud.server = Some(None),
                                                None => {}
                                            }
                                            cloud.pair_device.show(ui, &url);
                                            let mut all = cloud.vaults_on();
                                            if ui.checkbox(&mut all, "Sync vaults").changed()
                                                && let Err(e) = cloud.turn_vaults(all)
                                            {
                                                settings_error = Some(e);
                                            }
                                            let hint = if all { "Turn on Sync with Rivet Cloud for a vault to keep it the same on every paired device. A note changed on two devices before they sync keeps both changes." } else { "No vault syncs while this is off. Each vault keeps its own switch for when it's on again." };
                                            ui.add(egui::Label::new(egui::RichText::new(hint).small().color(weak)).wrap());
                                            if vaults.iter().any(|p| cloud.syncs(p)) {
                                                ui.add_space(8.0);
                                                rivet_cloud_client::ui::ai::app_switch(ui, &cloud.ai, "notes");
                                            }
                                            ui.add_space(8.0);
                                            let mut on = cloud.settings_on();
                                            if ui.checkbox(&mut on, "Sync settings with Rivet Cloud").changed()
                                                && let Err(e) = cloud.turn_settings(on, &url)
                                            {
                                                settings_error = Some(e);
                                            }
                                            ui.add(egui::Label::new(egui::RichText::new("Keeps Notes' look, fonts and editor choices the same on every paired computer, while vaults and panels stay on each one. Turning it on takes the settings already on the server.").small().color(weak)).wrap());
                                            if on && let Some((line, bad)) = cloud.settings_status() {
                                                ui.add(egui::Label::new(egui::RichText::new(line).small().color(if bad { v.error_fg_color } else { weak })).wrap());
                                            }
                                        }
                                        Some(None) => {
                                            let pairing = cloud.pairing.is_some();
                                            ui.add_enabled_ui(!pairing, |ui| {
                                                egui::Grid::new("cloud-pair").num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
                                                    ui.label("Server");
                                                    ui.add(egui::TextEdit::singleline(&mut cloud.pair_url).hint_text("cloud.example.com").desired_width(260.0)).accessible_name("Server");
                                                    ui.end_row();
                                                    ui.label("Pairing code");
                                                    ui.add(egui::TextEdit::singleline(&mut cloud.pair_code).hint_text("000 000").desired_width(260.0)).accessible_name("Pairing code");
                                                    ui.end_row();
                                                    ui.label("This computer");
                                                    ui.add(egui::TextEdit::singleline(&mut cloud.pair_name).desired_width(260.0)).accessible_name("This computer");
                                                    ui.end_row();
                                                });
                                            });
                                            ui.add(egui::Label::new(egui::RichText::new("To sync your vaults, pair this computer: on a device that's paired, open the server's page and choose Pair a Device, then Computer, for a code.").small().color(weak)).wrap());
                                            let ready = !cloud.pair_url.trim().is_empty() && !cloud.pair_code.trim().is_empty() && !cloud.pair_name.trim().is_empty();
                                            if ui.add_enabled(ready && !pairing, egui::Button::new(if pairing { "Pairing…" } else { "Pair" })).clicked() {
                                                pair_now = true;
                                            }
                                        }
                                    });
                                }
                                Page::Keyboard => {
                                    for (group, keys) in KEYS {
                                        let rows: Vec<(String, String)> = if group == "Formatting" {
                                            crate::format::Fmt::ALL.iter().map(|(_, l, k)| (l.to_string(), k.to_string())).collect()
                                        } else {
                                            keys.iter().map(|(l, k)| (l.to_string(), k.to_string())).collect()
                                        };
                                        section(ui, group, &mut |ui| {
                                            egui::Grid::new(("keys", group)).num_columns(2).spacing([28.0, 9.0]).min_col_width(220.0).show(ui, |ui| {
                                                for (what, k) in &rows {
                                                    ui.label(what);
                                                    egui::Frame::NONE.fill(v.extreme_bg_color).corner_radius(rivet_look::theme::r_xs()).inner_margin(egui::Margin::symmetric(8, 2)).show(ui, |ui| {
                                                        ui.label(egui::RichText::new(k).monospace());
                                                    });
                                                    ui.end_row();
                                                }
                                            });
                                            if group == "Formatting" {
                                                ui.add_space(8.0);
                                                hint(ui, "They work on the selection, or the word under the cursor; pressing one again takes the formatting off.");
                                            }
                                        });
                                    }
                                }
                                Page::About => {
                                    ui.vertical_centered(|ui| {
                                        ui.add_space(24.0);
                                        if let Some(t) = &about_icon {
                                            ui.add(egui::Image::from_texture(t).fit_to_exact_size(Vec2::splat(96.0)));
                                        }
                                        ui.add_space(10.0);
                                        ui.label(egui::RichText::new("Rivet Notes").size(22.0).strong());
                                        ui.label(egui::RichText::new(format!("Version {}", env!("CARGO_PKG_VERSION"))).color(weak));
                                        ui.add_space(14.0);
                                        ui.label("Markdown notes in plain folders, with frontmatter and tags.");
                                        ui.label(egui::RichText::new("Built on Rivet Files. No GTK or Qt.").color(weak));
                                        ui.add_space(14.0);
                                        ui.hyperlink_to("Source code", "https://github.com/rivetsoft/apps");
                                    });
                                }
                            }
                        });
                    });
                });
            });
        });
        self.prefs_win = win;
        if let Some(p) = pick {
            self.prefs_page = p;
        }
        if !shown.open {
            self.prefs_open = false;
        }
        self.cloud = cloud;
        if let Some(e) = settings_error {
            self.note_msg = Some((e, true));
        }
        let live = self.shot.is_none();
        if pair_now && live {
            let (u, c, n) = (self.cloud.pair_url.clone(), self.cloud.pair_code.clone(), self.cloud.pair_name.clone());
            let (tx, rx) = std::sync::mpsc::channel();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let _ = tx.send(rivet_cloud_client::Server::pair(&u, &c, &n).map(|s| s.url));
                ctx.request_repaint();
            });
            self.cloud.pairing = Some(rx);
        }
        if let Some((p, on)) = toggle
            && live
        {
            let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            if on {
                let (tx, rx) = std::sync::mpsc::channel();
                let ctx = ctx.clone();
                std::thread::spawn(move || {
                    let r = rivet_cloud_client::Server::saved().ok_or_else(|| "This computer isn't paired with a Rivet Cloud server any more. Pair it again.".to_string()).and_then(|s| crate::cloud::turn_on(&p, &s));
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
                let r = rivet_cloud_client::Server::saved().ok_or_else(|| "This computer isn't paired with a Rivet Cloud server any more. Pair it again.".to_string()).and_then(|s| crate::cloud::add_shared(&p, &sv, &s));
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
