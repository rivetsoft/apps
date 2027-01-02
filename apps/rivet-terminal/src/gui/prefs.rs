//! Preferences, on the shared layout like Rivet Shell's Settings: a sidebar of pages (Appearance,
//! Terminal, Behavior, Burrow Bubble, Keyboard, About) beside the chosen page's settings in titled cards.

use eframe::egui::{self, Pos2, Rect, Sense, Vec2};
use rivet_i18n::t;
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
    Tools,
    Cloud,
    Keyboard,
    About,
}

impl Page {
    const ALL: [Page; 7] = [Page::Appearance, Page::Terminal, Page::Behavior, Page::Tools, Page::Cloud, Page::Keyboard, Page::About];
    fn label(self) -> &'static str {
        match self {
            Page::Appearance => rivet_look::I18N.text("prefs-page-appearance"),
            Page::Terminal => t!("prefs-terminal"),
            Page::Behavior => t!("prefs-behavior"),
            Page::Tools => "AI Tools",
            Page::Cloud => "Burrow Bubble",
            Page::Keyboard => rivet_look::I18N.text("prefs-page-keyboard"),
            Page::About => rivet_look::I18N.text("prefs-page-about"),
        }
    }
    /// What the page is for, under its title.
    fn about(self) -> &'static str {
        match self {
            Page::Appearance => t!("prefs-appearance-about"),
            Page::Terminal => t!("prefs-terminal-about"),
            Page::Behavior => t!("prefs-behavior-about"),
            Page::Tools => t!("prefs-tools-about"),
            Page::Cloud => t!("prefs-cloud-about"),
            Page::Keyboard => t!("prefs-keyboard-about"),
            Page::About => "",
        }
    }
    fn icons(self) -> &'static [&'static str] {
        match self {
            Page::Appearance => &["preferences-desktop-appearance-symbolic", "applications-graphics-symbolic"],
            Page::Terminal => &["utilities-terminal-symbolic", "terminal-symbolic"],
            Page::Behavior => &["preferences-system-symbolic", "emblem-system-symbolic"],
            Page::Tools => &["system-run-symbolic", "applications-system-symbolic"],
            Page::Cloud => burrow_bubble_client::ui::page::ICONS,
            Page::Keyboard => &["preferences-desktop-keyboard-shortcuts-symbolic", "input-keyboard-symbolic"],
            Page::About => &["help-about-symbolic", "dialog-information-symbolic"],
        }
    }
    pub(crate) fn from_name(s: &str) -> Page {
        if s.eq_ignore_ascii_case("cloud") {
            return Page::Cloud;
        }
        Page::ALL.into_iter().find(|p| format!("{p:?}").eq_ignore_ascii_case(s)).unwrap_or_default()
    }
}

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
                    section(ui, t!("section-window"), &mut |ui| {
                        ui.checkbox(&mut self.s.show_menubar, t!("menu-bar"));
                        hint(ui, t!("menu-bar-hint"));
                    });
                }
                Page::Terminal => {
                    section(ui, t!("section-colors"), &mut |ui| {
                        grid(ui, "term-scheme", &mut |ui| {
                            ui.label(t!("color-theme"));
                            let shown = if self.s.scheme.is_empty() { t!("follow-app-colors").to_string() } else { self.s.scheme.clone() };
                            egui::ComboBox::from_id_salt("term-scheme-pick").selected_text(shown).width(240.0).height(420.0).show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.s.scheme, String::new(), t!("follow-app-colors"));
                                for dark in [true, false] {
                                    ui.separator();
                                    ui.label(egui::RichText::new(if dark { t!("themes-dark") } else { t!("themes-light") }).small().color(weak));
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
                        ui.checkbox(&mut self.s.bold_is_bright, t!("bold-bright"));
                    });
                    section(ui, t!("section-text"), &mut |ui| {
                        grid(ui, "term-text", &mut |ui| {
                            ui.label(t!("font"));
                            let shown = if self.s.font.is_empty() { t!("font-system", name = system_mono.as_str()) } else { self.s.font.clone() };
                            egui::ComboBox::from_id_salt("term-font").selected_text(shown).width(240.0).show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.s.font, String::new(), t!("font-system", name = system_mono.as_str()));
                                for f in &fams {
                                    ui.selectable_value(&mut self.s.font, f.clone(), f.as_str());
                                }
                            });
                            ui.end_row();
                            ui.label(t!("size"));
                            ui.add(egui::Slider::new(&mut self.s.font_size, 7.0..=32.0).step_by(0.5).suffix(" pt"));
                            ui.end_row();
                            ui.label(t!("padding"));
                            ui.add(egui::Slider::new(&mut self.s.padding, 0.0..=32.0).step_by(1.0).suffix(" pt"));
                            ui.end_row();
                            ui.label(t!("cursor"));
                            rivet_look::widgets::segmented(ui, &mut self.s.cursor, &[(CursorStyle::Block, t!("cursor-block")), (CursorStyle::Beam, t!("cursor-beam")), (CursorStyle::Underline, t!("cursor-underline"))]);
                            ui.end_row();
                        });
                    });
                }
                Page::Behavior => {
                    section(ui, t!("section-starting"), &mut |ui| {
                        grid(ui, "term-shell", &mut |ui| {
                            ui.label(t!("run"));
                            ui.add(egui::TextEdit::singleline(&mut self.s.shell).hint_text(t!("login-shell-hint")).desired_width(240.0));
                            ui.end_row();
                        });
                        ui.add_space(6.0);
                        hint(ui, t!("run-hint"));
                    });
                    section(ui, t!("section-scrollback"), &mut |ui| {
                        grid(ui, "term-scroll", &mut |ui| {
                            ui.label(t!("lines-kept"));
                            ui.add(egui::Slider::new(&mut self.s.scrollback, 1_000..=MAX_SCROLLBACK).logarithmic(true));
                            ui.end_row();
                        });
                        hint(ui, t!("lines-hint"));
                    });
                    section(ui, t!("section-selecting"), &mut |ui| {
                        ui.checkbox(&mut self.s.copy_on_select, t!("copy-on-select"));
                        ui.checkbox(&mut self.s.visual_bell, t!("flash-bell"));
                    });
                    section(ui, t!("section-closing"), &mut |ui| {
                        ui.checkbox(&mut self.s.confirm_close, t!("confirm-close"));
                        hint(ui, t!("confirm-close-hint"));
                    });
                }
                Page::Tools => {
                    prefs::tools(ui, "Rivet Terminal", "terminal", &crate::mcp::tools(), &mut self.s.ai);
                }
                Page::Cloud => {
                    let status = self.sync.as_ref().and_then(|s| s.status());
                    let app = burrow_bubble_client::ui::page::App { id: "rivet-terminal", why: t!("cloud-why"), settings: Some(t!("cloud-settings")), status, ai: None };
                    if self.cloud.show(ui, &section, &app, None) == Some(burrow_bubble_client::ui::page::Did::Sync)
                        && let Some(s) = &self.sync
                    {
                        s.kick();
                    }
                }
                Page::Keyboard => {
                    rivet_look::keys::page(ui, "term-keys", &mut self.s.keys, crate::keys::FIXED);
                    hint(ui, t!("keys-plain-ctrl"));
                }
                Page::About => {
                    prefs::about(ui, app_icon.as_ref(), "Rivet Terminal", env!("CARGO_PKG_VERSION"), t!("about-line"));
                    ui.vertical_centered(|ui| {
                        ui.add_space(10.0);
                        ui.label(egui::RichText::new(t!("about-emulation")).small().color(weak));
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
