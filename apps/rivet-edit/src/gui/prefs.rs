//! Preferences, on the shared layout like Rivet Shell's Settings: a sidebar of pages (Appearance,
//! Editor, Window, Rivet Cloud, Keyboard, About) beside the chosen page's settings in titled cards.

use eframe::egui::{self, Pos2, Rect, Sense, Vec2};
use rivet_look::theme::r_xs;
use rivet_look::{fonts, prefs, windows};

use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum Page {
    #[default]
    Appearance,
    Editor,
    Window,
    Cloud,
    Tools,
    Keyboard,
    About,
}

impl Page {
    const ALL: [Page; 7] = [Page::Appearance, Page::Editor, Page::Window, Page::Cloud, Page::Tools, Page::Keyboard, Page::About];
    fn label(self) -> &'static str {
        match self {
            Page::Appearance => "Appearance",
            Page::Editor => "Editor",
            Page::Window => "Window",
            Page::Cloud => "Rivet Cloud",
            Page::Tools => "AI Tools",
            Page::Keyboard => "Keyboard",
            Page::About => "About",
        }
    }
    /// What the page is for, under its title.
    fn about(self) -> &'static str {
        match self {
            Page::Appearance => "Light or dark, the accent, text size and icons",
            Page::Editor => "How code looks, and how typing and indenting work",
            Page::Window => "What the window shows, and your recent folders",
            Page::Cloud => "Your Rivet Cloud server, and what syncs with it",
            Page::Tools => "What AI assistants can use, and when they ask",
            Page::Keyboard => "Keys and what they do",
            Page::About => "",
        }
    }
    fn icons(self) -> &'static [&'static str] {
        match self {
            Page::Appearance => &["preferences-desktop-appearance-symbolic", "applications-graphics-symbolic", "preferences-desktop-theme"],
            Page::Editor => &["accessories-text-editor-symbolic", "text-editor-symbolic", "document-edit-symbolic", "text-x-generic-symbolic"],
            Page::Window => &["preferences-system-windows-symbolic", "view-dual-symbolic", "window-new-symbolic", "view-grid-symbolic"],
            Page::Cloud => rivet_cloud_client::ui::page::ICONS,
            Page::Tools => &["system-run-symbolic", "applications-system-symbolic"],
            Page::Keyboard => &["preferences-desktop-keyboard-shortcuts-symbolic", "input-keyboard-symbolic"],
            Page::About => &["help-about-symbolic", "dialog-information-symbolic"],
        }
    }
    /// From a test hook's word (`editor`, `keyboard`, `cloud`…).
    pub(crate) fn from_name(s: &str) -> Page {
        if s.eq_ignore_ascii_case("cloud") {
            return Page::Cloud;
        }
        Page::ALL.into_iter().find(|p| p.label().eq_ignore_ascii_case(s)).unwrap_or_default()
    }
}

/// The keys shown on the Keyboard page.
const KEYS: &[(&str, &[(&str, &str)])] = &[
    (
        "Files and commands",
        &[
            ("Go to a file", "Ctrl+P"),
            ("Run a command", "Shift+Ctrl+P"),
            ("Open a folder", "Ctrl+O"),
            ("New file", "Ctrl+N"),
            ("Save", "Ctrl+S"),
            ("Undo / redo", "Ctrl+Z / Shift+Ctrl+Z"),
            ("Close the tab", "Ctrl+W"),
            ("Go to a line", "Ctrl+G"),
            ("Go to Definition", "F12  or  Ctrl+click"),
            ("Find References", "Shift+F12"),
            ("Back / Forward", "Alt+Left / Alt+Right"),
            ("Sidebar", "F9"),
            ("Menu bar", "Ctrl+M"),
            ("Preferences", "Ctrl+,"),
        ],
    ),
    ("Find", &[("Find in the file", "Ctrl+F"), ("Replace in the file", "Ctrl+H"), ("Next / previous match", "F3 / Shift+F3"), ("Search the folder", "Shift+Ctrl+F")]),
    (
        "Cursors and lines",
        &[
            ("Add the next match", "Ctrl+D"),
            ("Every match", "Shift+Ctrl+L"),
            ("Another cursor", "Alt+click"),
            ("A cursor above / below", "Ctrl+Alt+Up / Down"),
            ("Back to one cursor", "Esc"),
            ("Move the lines", "Alt+Up / Down"),
            ("Copy the lines", "Shift+Alt+Up / Down"),
            ("Delete the lines", "Shift+Ctrl+K"),
            ("Select the line", "Ctrl+L"),
            ("Expand / shrink the selection", "Shift+Alt+Right / Left"),
            ("Fold / unfold", "Shift+Ctrl+[ / ]"),
            ("Comment out", "Ctrl+/"),
            ("Indent / outdent", "Ctrl+] / Ctrl+["),
            ("New line below / above", "Ctrl+Enter / Shift+Ctrl+Enter"),
            ("Wrap long lines", "Alt+Z"),
            ("Suggestions", "Ctrl+Space"),
        ],
    ),
    ("Git", &[("Git panel", "Shift+Ctrl+G"), ("Commit (in the message)", "Ctrl+Enter"), ("Next / previous change", "Alt+F5 / Shift+Alt+F5")]),
    (
        "Vim keys (when on)",
        &[
            ("Insert / append / new line", "i a I A o O"),
            ("Back to Normal", "Esc  or  Ctrl+["),
            ("Move", "h j k l  w b e  0 ^ $  gg G  { }  %"),
            ("To a character", "f t F T  ; ,"),
            ("Delete / change / copy", "d c y + a motion, or dd cc yy"),
            ("Inside / around", "iw aw  i\" a\"  i( a(  i{ a{"),
            ("Put / undo / redo", "p P  u  Ctrl+R"),
            ("Repeat the last change", "."),
            ("Select", "v  V"),
            ("Fold, unfold, toggle", "zc  zo  za"),
            ("Fold all, unfold all", "zM  zR"),
            ("Search", "/ ?  n N  * #"),
            ("Definition, references, what it is", "gd  gr  K"),
            ("Save, close, a line", ":w  :q  :wq  :42"),
            ("Replace", ":s/old/new/g  :%s/old/new/g"),
        ],
    ),
];

impl EditApp {
    pub(crate) fn prefs_window(&mut self, ctx: &egui::Context) {
        let app_icon = self.app_icon(ctx);
        // Retro: Rivet's own symbols beside the pages, as Rivet Shell's Settings has them.
        let retro = rivet_look::style::retro(ctx);
        let px = (16.0 * ctx.pixels_per_point()).round() as u32;
        let tab_icons: Vec<Option<egui::TextureHandle>> = Page::ALL.iter().map(|p| if retro { p.icons().iter().find_map(|n| self.icons.symbolic(ctx, n, px)) } else { None }.or_else(|| self.icon(ctx, p.icons(), 16.0))).collect();
        let pal = self.palette();
        let fams = self.families.get_or_insert_with(fonts::mono_families).clone();
        let system_mono = fonts::system_mono_name();
        let before = self.s.clone();
        let page_now = self.prefs_page;
        let tabs: Vec<prefs::Tab> = Page::ALL.iter().zip(&tab_icons).map(|(p, icon)| prefs::Tab::new(p.label(), icon.as_ref()).about(p.about()).apart(*p == Page::About)).collect();
        let mut win = std::mem::replace(&mut self.prefs_win, windows::WinState::new(1, Vec2::ZERO));
        let shown = prefs::show(ctx, &mut win, &tabs, Page::ALL.iter().position(|p| *p == page_now).unwrap_or(0), page_now != Page::About, |ui| {
            let v = ui.visuals().clone();
            let weak = v.weak_text_color();
            // Checks: RIVET_EDIT_PREFS_SCROLL=points scrolls the page down, to show its end.
            if let Some(y) = std::env::var("RIVET_EDIT_PREFS_SCROLL").ok().and_then(|y| y.parse::<f32>().ok()).filter(|_| self.shot.is_some()) {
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
                        grid(ui, "edit-icons", &mut |ui| {
                            ui.label("Icon theme");
                            ui.horizontal(|ui| {
                                ui.selectable_value(&mut self.s.builtin_icons, true, "Rivet's own");
                                ui.selectable_value(&mut self.s.builtin_icons, false, "Desktop icon theme");
                            });
                            ui.end_row();
                            ui.label("Files and folders");
                            ui.horizontal(|ui| {
                                ui.selectable_value(&mut self.s.typed_icons, true, "By type, in color");
                                ui.selectable_value(&mut self.s.typed_icons, false, "From the icon theme");
                            });
                            ui.end_row();
                        });
                        ui.add_space(6.0);
                        hint(ui, "By type gives each kind of file its own colored icon, tinted toward your accent.");
                    });
                }
                Page::Editor => {
                    section(ui, "Color theme", &mut |ui| {
                        grid(ui, "edit-scheme", &mut |ui| {
                            ui.label("Code colors");
                            let shown = if self.s.code_scheme.is_empty() { "Follow the app's colors".to_string() } else { self.s.code_scheme.clone() };
                            egui::ComboBox::from_id_salt("code-scheme").selected_text(shown).width(240.0).height(420.0).show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.s.code_scheme, String::new(), "Follow the app's colors");
                                for dark in [true, false] {
                                    ui.separator();
                                    ui.label(egui::RichText::new(if dark { "DARK" } else { "LIGHT" }).small().color(weak));
                                    for sc in crate::schemes::SCHEMES.iter().filter(|s| s.dark == dark) {
                                        ui.horizontal(|ui| {
                                            // A little card of its colors.
                                            let (r, _) = ui.allocate_exact_size(Vec2::new(46.0, 16.0), Sense::hover());
                                            ui.painter().rect_filled(r, r_xs(), sc.bg());
                                            for (k, c) in sc.swatch().into_iter().enumerate() {
                                                ui.painter().circle_filled(egui::pos2(r.left() + 8.0 + k as f32 * 10.0, r.center().y), 3.2, c);
                                            }
                                            ui.selectable_value(&mut self.s.code_scheme, sc.name.to_string(), sc.name);
                                        });
                                    }
                                }
                            });
                            ui.end_row();
                        });
                        ui.add_space(6.0);
                        hint(ui, "Changes only the code, not the tabs or sidebar.");
                    });
                    section(ui, "Text", &mut |ui| {
                        grid(ui, "edit-text", &mut |ui| {
                            ui.label("Font");
                            let shown = if self.s.code_font.is_empty() { format!("System ({system_mono})") } else { self.s.code_font.clone() };
                            egui::ComboBox::from_id_salt("code-font").selected_text(shown).width(240.0).show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.s.code_font, String::new(), format!("System ({system_mono})"));
                                for f in &fams {
                                    ui.selectable_value(&mut self.s.code_font, f.clone(), f.as_str());
                                }
                            });
                            ui.end_row();
                            ui.label("Size");
                            ui.add(egui::Slider::new(&mut self.s.code_size, 8.0..=32.0).step_by(1.0).suffix(" pt")).accessible_name("Size");
                            ui.end_row();
                            ui.label("Line height");
                            ui.add(egui::Slider::new(&mut self.s.line_height, 1.0..=2.0).step_by(0.05).fixed_decimals(2).suffix("×")).accessible_name("Line height").on_hover_text("1.00× is the font's own spacing; 1.50× adds half a line");
                            ui.end_row();
                        });
                    });
                    section(ui, "Indentation", &mut |ui| {
                        ui.checkbox(&mut self.s.detect_indent, "Follow each file's own indentation");
                        hint(ui, "Matches tabs or spaces, and their width, to each file you open.");
                        ui.add_space(10.0);
                        grid(ui, "edit-indent", &mut |ui| {
                            ui.label("Otherwise indent with");
                            ui.horizontal(|ui| {
                                ui.selectable_value(&mut self.s.use_tabs, false, "Spaces");
                                ui.selectable_value(&mut self.s.use_tabs, true, "Tabs");
                            });
                            ui.end_row();
                            ui.label(if self.s.use_tabs { "Tab size" } else { "Spaces" });
                            ui.horizontal(|ui| {
                                for n in [2usize, 4, 8] {
                                    ui.selectable_value(&mut self.s.tab_width, n, n.to_string());
                                }
                            });
                            ui.end_row();
                        });
                    });
                    section(ui, "Suggestions and errors", &mut |ui| {
                        ui.checkbox(&mut self.s.autocomplete, "Suggest as you type");
                        hint(ui, "Press Ctrl+Space for suggestions any time. Enter or Tab inserts one; Esc closes the list.");
                        ui.add_space(8.0);
                        ui.checkbox(&mut self.s.lsp, "Use language servers");
                        hint(ui, "Underlines errors and gives smarter suggestions with each language's installed server.");
                    });
                    section(ui, "Keys", &mut |ui| {
                        ui.checkbox(&mut self.s.vim_keys, "Vim keys");
                        hint(ui, "Normal, Insert and Visual modes; the Keyboard page lists every key.");
                    });
                    section(ui, "Layout", &mut |ui| {
                        ui.checkbox(&mut self.s.word_wrap, "Wrap long lines");
                        ui.checkbox(&mut self.s.line_numbers, "Line numbers");
                    });
                }
                Page::Window => {
                    section(ui, "Show", &mut |ui| {
                        ui.checkbox(&mut self.s.show_menubar, "Menu bar");
                        hint(ui, "When off, the menus move into the menu button at the top left. Ctrl+M turns it on or off.");
                        ui.add_space(6.0);
                        ui.checkbox(&mut self.s.show_sidebar, "Sidebar (files, search and Git)");
                        hint(ui, "F9 shows or hides it.");
                        ui.add_space(6.0);
                        ui.checkbox(&mut self.s.show_statusbar, "Status bar");
                    });
                    section(ui, "Recent folders and files", &mut |ui| {
                        let n = self.s.recent.len();
                        ui.horizontal(|ui| {
                            ui.label(if n == 0 { "None yet.".to_string() } else { format!("{n} shown on the start page.") });
                            if n > 0 && ui.button("Clear List").clicked() {
                                self.s.recent.clear();
                            }
                        });
                    });
                }
                Page::Cloud => {
                    let status = self.sync.as_ref().and_then(|s| s.status());
                    let app = rivet_cloud_client::ui::page::App { id: "rivet-edit", why: "Pair this computer with your Rivet Cloud server to keep Edit's settings the same on every computer.", settings: Some("Keeps Edit's look, fonts and keys the same on every paired computer."), status, ai: None };
                    if self.cloud.show(ui, &section, &app, None) == Some(rivet_cloud_client::ui::page::Did::Sync)
                        && let Some(s) = &self.sync
                    {
                        s.kick();
                    }
                }
                Page::Tools => {
                    prefs::tools(ui, "Rivet Edit", "edit", &crate::mcp::tools(), &mut self.s.ai);
                }
                Page::Keyboard => {
                    for (title, rows) in KEYS {
                        section(ui, title, &mut |ui| prefs::keys(ui, &format!("edit-keys-{title}"), rows));
                    }
                }
                Page::About => prefs::about(ui, app_icon.as_ref(), "Rivet Edit", env!("CARGO_PKG_VERSION"), "A lightweight code editor for folders and files."),
            }
        });
        self.prefs_win = win;
        if let Some(i) = shown.picked {
            self.prefs_page = Page::ALL[i];
        }
        if !shown.open {
            self.prefs_open = false;
        }
        if self.s != before {
            self.s.save();
        }
    }
}
