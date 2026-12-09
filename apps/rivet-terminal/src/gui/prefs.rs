//! Preferences, on the shared layout like Rivet Shell's Settings: a sidebar of pages (Appearance,
//! Terminal, Behavior, Rivet Cloud, Keyboard, About) beside the chosen page's settings in titled cards.

use eframe::egui::{self, Pos2, Rect, Sense, Vec2};
use rivet_look::theme::r_xs;
use rivet_look::{fonts, prefs, windows};
use rivet_term::{CursorStyle, MAX_SCROLLBACK};

use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum Page {
    #[default]
    Appearance,
    Terminal,
    Behavior,
    Cloud,
    Keyboard,
    About,
}

impl Page {
    const ALL: [Page; 6] = [Page::Appearance, Page::Terminal, Page::Behavior, Page::Cloud, Page::Keyboard, Page::About];
    fn label(self) -> &'static str {
        match self {
            Page::Appearance => "Appearance",
            Page::Terminal => "Terminal",
            Page::Behavior => "Behavior",
            Page::Cloud => "Rivet Cloud",
            Page::Keyboard => "Keyboard",
            Page::About => "About",
        }
    }
    /// What the page is for, under its title.
    fn about(self) -> &'static str {
        match self {
            Page::Appearance => "Light or dark, the accent, text size and the menu bar",
            Page::Terminal => "The terminal's colors, font and cursor",
            Page::Behavior => "What runs in a new tab, the scrollback, and closing",
            Page::Cloud => "Your Rivet Cloud server, and what syncs with it",
            Page::Keyboard => "Keys and what they do",
            Page::About => "",
        }
    }
    fn icons(self) -> &'static [&'static str] {
        match self {
            Page::Appearance => &["preferences-desktop-appearance-symbolic", "applications-graphics-symbolic"],
            Page::Terminal => &["utilities-terminal-symbolic", "terminal-symbolic"],
            Page::Behavior => &["preferences-system-symbolic", "emblem-system-symbolic"],
            Page::Cloud => rivet_cloud_client::ui::page::ICONS,
            Page::Keyboard => &["preferences-desktop-keyboard-shortcuts-symbolic", "input-keyboard-symbolic"],
            Page::About => &["help-about-symbolic", "dialog-information-symbolic"],
        }
    }
    pub(crate) fn from_name(s: &str) -> Page {
        if s.eq_ignore_ascii_case("cloud") {
            return Page::Cloud;
        }
        Page::ALL.into_iter().find(|p| p.label().eq_ignore_ascii_case(s)).unwrap_or_default()
    }
}

/// The keys shown on the Keyboard page.
pub(crate) const KEYS: &[(&str, &[(&str, &str)])] = &[
    (
        "Tabs and panes",
        &[
            ("New tab", "Ctrl+Shift+T"),
            ("New pane beside this one", "Ctrl+Shift+Enter"),
            ("New window", "Ctrl+Shift+N"),
            ("Close the pane / the tab", "Ctrl+Shift+W / Ctrl+Shift+Q"),
            ("Next / previous tab", "Ctrl+Shift+Right / Left"),
            ("Move the tab", "Ctrl+Shift+. / Ctrl+Shift+,"),
            ("Move the pane", "Ctrl+Alt+Shift+. / Ctrl+Alt+Shift+,"),
            ("Next / previous pane", "Ctrl+Shift+] / Ctrl+Shift+["),
            ("Next layout", "Ctrl+Shift+L"),
            ("Zoom the pane", "Ctrl+Shift+Z"),
        ],
    ),
    (
        "Text",
        &[
            ("Copy / paste", "Ctrl+Shift+C / Ctrl+Shift+V"),
            ("Select everything", "Ctrl+Shift+A"),
            ("Find in the scrollback", "Ctrl+Shift+F"),
            ("Clear the scrollback", "Ctrl+Shift+K"),
            ("Scroll a line / a page", "Ctrl+Shift+Up / Shift+Page Up"),
            ("To the top / the bottom", "Ctrl+Shift+Home / End"),
            ("Open a link", "Ctrl+click"),
            ("Select a word / a line", "Double / triple click"),
            ("Bigger / smaller / usual size", "Ctrl+Shift+= / - / Backspace"),
        ],
    ),
    ("Window", &[("All commands", "Ctrl+Shift+P"), ("Preferences", "Ctrl+,"), ("Menu bar", "Ctrl+Shift+M"), ("Full screen", "Ctrl+Shift+F11")]),
];

impl TermApp {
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
        let page_now = self.w.prefs_page;
        let tabs: Vec<prefs::Tab> = Page::ALL.iter().zip(&tab_icons).map(|(p, icon)| prefs::Tab::new(p.label(), icon.as_ref()).about(p.about()).apart(*p == Page::About)).collect();
        let mut win = std::mem::replace(&mut self.w.prefs_win, windows::WinState::new(1, Vec2::ZERO));
        let shown = prefs::show(ctx, &mut win, &tabs, Page::ALL.iter().position(|p| *p == page_now).unwrap_or(0), page_now != Page::About, |ui| {
            let v = ui.visuals().clone();
            let weak = v.weak_text_color();
            // Checks: RIVET_TERM_PREFS_SCROLL=points scrolls the page down, to show its end.
            if let Some(y) = std::env::var("RIVET_TERM_PREFS_SCROLL").ok().and_then(|y| y.parse::<f32>().ok()).filter(|_| self.shot.is_some()) {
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
                    section(ui, "Window", &mut |ui| {
                        ui.checkbox(&mut self.s.show_menubar, "Menu bar");
                        hint(ui, "Hidden, its menus fold into the menu button. Ctrl+Shift+M switches.");
                    });
                }
                Page::Terminal => {
                    section(ui, "Colors", &mut |ui| {
                        grid(ui, "term-scheme", &mut |ui| {
                            ui.label("Color theme");
                            let shown = if self.s.scheme.is_empty() { "Follow the app's colors".to_string() } else { self.s.scheme.clone() };
                            egui::ComboBox::from_id_salt("term-scheme-pick").selected_text(shown).width(240.0).height(420.0).show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.s.scheme, String::new(), "Follow the app's colors");
                                for dark in [true, false] {
                                    ui.separator();
                                    ui.label(egui::RichText::new(if dark { "DARK" } else { "LIGHT" }).small().color(weak));
                                    for sc in rivet_look::schemes::SCHEMES.iter().filter(|s| s.dark == dark) {
                                        ui.horizontal(|ui| {
                                            let (r, _) = ui.allocate_exact_size(Vec2::new(46.0, 16.0), Sense::hover());
                                            ui.painter().rect_filled(r, r_xs(), sc.bg());
                                            for (k, c) in sc.swatch().into_iter().enumerate() {
                                                ui.painter().circle_filled(egui::pos2(r.left() + 8.0 + k as f32 * 10.0, r.center().y), 3.2, c);
                                            }
                                            ui.selectable_value(&mut self.s.scheme, sc.name.to_string(), sc.name);
                                        });
                                    }
                                }
                            });
                            ui.end_row();
                        });
                        ui.add_space(10.0);
                        ui.checkbox(&mut self.s.bold_is_bright, "Bold text in the bright colors");
                    });
                    section(ui, "Text", &mut |ui| {
                        grid(ui, "term-text", &mut |ui| {
                            ui.label("Font");
                            let shown = if self.s.font.is_empty() { format!("System ({system_mono})") } else { self.s.font.clone() };
                            egui::ComboBox::from_id_salt("term-font").selected_text(shown).width(240.0).show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.s.font, String::new(), format!("System ({system_mono})"));
                                for f in &fams {
                                    ui.selectable_value(&mut self.s.font, f.clone(), f.as_str());
                                }
                            });
                            ui.end_row();
                            ui.label("Size");
                            ui.add(egui::Slider::new(&mut self.s.font_size, 7.0..=32.0).step_by(0.5).suffix(" pt"));
                            ui.end_row();
                            ui.label("Room around it");
                            ui.add(egui::Slider::new(&mut self.s.padding, 0.0..=32.0).step_by(1.0).suffix(" pt"));
                            ui.end_row();
                            ui.label("Cursor");
                            ui.horizontal(|ui| {
                                for (c, l) in [(CursorStyle::Block, "Block"), (CursorStyle::Beam, "Beam"), (CursorStyle::Underline, "Underline")] {
                                    ui.selectable_value(&mut self.s.cursor, c, l);
                                }
                            });
                            ui.end_row();
                        });
                    });
                }
                Page::Behavior => {
                    section(ui, "Starting", &mut |ui| {
                        grid(ui, "term-shell", &mut |ui| {
                            ui.label("Run");
                            ui.add(egui::TextEdit::singleline(&mut self.s.shell).hint_text("Your login shell").desired_width(240.0));
                            ui.end_row();
                        });
                        ui.add_space(6.0);
                        hint(ui, "Empty runs your login shell. New tabs and panes start in the folder you're in.");
                    });
                    section(ui, "Scrollback", &mut |ui| {
                        grid(ui, "term-scroll", &mut |ui| {
                            ui.label("Lines kept");
                            ui.add(egui::Slider::new(&mut self.s.scrollback, 1_000..=MAX_SCROLLBACK).logarithmic(true));
                            ui.end_row();
                        });
                        hint(ui, "For tabs and panes opened from now on.");
                    });
                    section(ui, "Selecting and the bell", &mut |ui| {
                        ui.checkbox(&mut self.s.copy_on_select, "Copy text as soon as it's selected");
                        ui.checkbox(&mut self.s.visual_bell, "Flash the pane on the bell");
                    });
                    section(ui, "Closing", &mut |ui| {
                        ui.checkbox(&mut self.s.confirm_close, "Ask before closing while a program is running");
                        hint(ui, "Only when something other than the shell is running (an editor, a build, ssh…).");
                    });
                }
                Page::Cloud => {
                    let status = self.sync.as_ref().and_then(|s| s.status());
                    let app = rivet_cloud_client::ui::page::App {
                        id: "rivet-terminal",
                        why: "Pair this computer with your Rivet Cloud server to keep Terminal's settings the same on every computer.",
                        settings: Some("Keeps Terminal's look, fonts and keys the same on every paired computer."),
                        status,
                        ai: None,
                    };
                    if self.cloud.show(ui, &section, &app, None) == Some(rivet_cloud_client::ui::page::Did::Sync)
                        && let Some(s) = &self.sync
                    {
                        s.kick();
                    }
                }
                Page::Keyboard => {
                    for (title, rows) in KEYS {
                        section(ui, title, &mut |ui| prefs::keys(ui, &format!("term-keys-{title}"), rows));
                    }
                    hint(ui, "Plain Ctrl+letters go to the programs in the terminal, so Terminal's own keys use Ctrl+Shift.");
                }
                Page::About => {
                    prefs::about(ui, app_icon.as_ref(), "Rivet Terminal", env!("CARGO_PKG_VERSION"), "A terminal with tabs and split panes, in the Rivet apps' look.");
                    ui.vertical_centered(|ui| {
                        ui.add_space(10.0);
                        ui.label(egui::RichText::new("Terminal emulation by alacritty_terminal (Apache-2.0).").small().color(weak));
                    });
                }
            }
        });
        self.w.prefs_win = win;
        if let Some(i) = shown.picked {
            self.w.prefs_page = Page::ALL[i];
        }
        if !shown.open {
            self.w.prefs_open = false;
            self.w.refocus = true;
        }
        if self.s != before {
            self.s.save();
        }
    }
}
