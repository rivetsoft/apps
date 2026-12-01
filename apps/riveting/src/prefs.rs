//! Preferences, laid out like Rivet Mail's and Rivet Notes': a list of pages on the left, the
//! page on cards on the right, in the shared in-app window. The Rivet and Memory pages edit the
//! Rivet selected in the sidebar. Every change is saved at once.

use eframe::egui::{self, Pos2, Rect, RichText, Sense, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::theme::{Mode, paint_tex, r_lg, r_md, r_sm, selected_tile};
use rivet_look::{fonts, palette, windows};

use crate::desk::{Edit, Replies};
use crate::gui::App;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Rivet,
    Memory,
    Engines,
    Look,
    About,
}

impl Page {
    const ALL: [Page; 5] = [Page::Rivet, Page::Memory, Page::Engines, Page::Look, Page::About];

    fn label(self) -> &'static str {
        match self {
            Page::Rivet => "Rivet",
            Page::Memory => "Memory",
            Page::Engines => "Engines",
            Page::Look => "Look",
            Page::About => "About",
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Page::Rivet => "avatar-default-symbolic",
            Page::Memory => "document-edit-symbolic",
            Page::Engines => "utilities-terminal-symbolic",
            Page::Look => "preferences-desktop-appearance-symbolic",
            Page::About => "help-about-symbolic",
        }
    }

    /// A page by its name, for the screenshot hook; Rivet for any other name.
    pub fn from_name(n: &str) -> Page {
        Page::ALL.into_iter().find(|p| p.label().eq_ignore_ascii_case(n.trim())).unwrap_or(Page::Rivet)
    }
}

/// The window while it's open, and what is typed on the Rivet page for the Rivet `id`.
pub struct Prefs {
    page: Page,
    win: windows::WinState,
    id: Option<String>,
    edit: Edit,
    error: String,
    computer: crate::computer_view::ComputerUi,
    /// Scroll the Rivet page to its Computer section once (a screenshot hook).
    to_computer: bool,
}

impl App {
    pub(crate) fn open_prefs(&mut self, page: Page) {
        match self.prefs.as_mut() {
            Some(p) => p.page = page,
            None => {
                self.prefs = Some(Prefs {
                    page,
                    win: windows::WinState::new(83, Vec2::new(760.0, 560.0)),
                    id: None,
                    edit: Edit { name: String::new(), title: String::new(), soul: String::new(), model: String::new(), replies: Replies::Default },
                    error: String::new(),
                    computer: Default::default(),
                    to_computer: false,
                })
            }
        }
    }

    /// Scrolls the Rivet page to its Computer section, for screenshots.
    pub(crate) fn prefs_to_computer(&mut self) {
        if let Some(p) = self.prefs.as_mut() {
            p.to_computer = true;
        }
    }

    pub(crate) fn prefs_window(&mut self, ctx: &egui::Context) {
        let Some(mut pr) = self.prefs.take() else { return };
        // The Rivet page follows the selection: a new Rivet starts from what is saved.
        let picked = self.selected_rivet().cloned();
        if pr.id.as_deref() != picked.as_ref().map(|r| r.id.as_str()) {
            pr.id = picked.as_ref().map(|r| r.id.clone());
            pr.edit = picked.as_ref().map(|r| Edit { name: r.name.clone(), title: r.title.clone(), soul: r.soul.clone(), model: r.model.clone(), replies: r.replies }).unwrap_or(pr.edit.clone());
            pr.error.clear();
        }
        let chrome = windows::Chrome { title: "Preferences".into(), icon: self.icon(ctx, "preferences-system-symbolic"), close: self.icon(ctx, "window-close-symbolic"), flush: true };
        let tab_icons: Vec<Option<egui::TextureHandle>> = Page::ALL.iter().map(|p| self.icon(ctx, p.icon())).collect();
        let about_icon = if pr.page == Page::About { self.app_icon(ctx) } else { None };
        let page_now = pr.page;
        let before = self.settings.clone();
        let pal = self.look.palette().cloned();
        let mut pick: Option<Page> = None;
        let mut typed = false;
        let mut archive = false;
        let mut delete_memory = false;
        let mut computer: Option<rivet_computer::Settings> = None;
        let computer_ui = pr.computer.clone();
        let to_computer = std::mem::take(&mut pr.to_computer);
        let mut win = std::mem::replace(&mut pr.win, windows::WinState::new(0, Vec2::ZERO));
        let shown = windows::show(ctx, &mut win, &chrome, ctx.content_rect().shrink(6.0), Vec2::new(600.0, 380.0), |ui| {
            let v = ui.visuals().clone();
            let weak = v.weak_text_color();
            let full_h = ui.available_height();
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                // ---- the pages
                let side_fill = palette::mix(v.window_fill, v.panel_fill, 0.6);
                egui::Frame::NONE.fill(side_fill).corner_radius(egui::CornerRadius { sw: r_lg(), ..Default::default() }).inner_margin(egui::Margin { left: 10, right: 10, top: 6, bottom: 4 }).show(ui, |ui| {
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
                    egui::ScrollArea::vertical().id_salt(("riveting-prefs", page_now as u8)).auto_shrink([false, false]).show(ui, |ui| {
                        egui::Frame::NONE.inner_margin(egui::Margin { left: 26, right: 22, top: 18, bottom: 22 }).show(ui, |ui| {
                            ui.set_width(ui.available_width().max(360.0));
                            ui.spacing_mut().item_spacing = Vec2::new(10.0, 8.0);
                            ui.spacing_mut().button_padding = Vec2::new(10.0, 4.0);
                            let card = v.faint_bg_color;
                            let section = |ui: &mut egui::Ui, title: &str, body: &mut dyn FnMut(&mut egui::Ui)| {
                                ui.label(RichText::new(title).strong().size(14.5));
                                ui.add_space(4.0);
                                egui::Frame::NONE.fill(card).corner_radius(r_md()).inner_margin(egui::Margin::symmetric(18, 16)).show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    body(ui);
                                });
                                ui.add_space(22.0);
                            };
                            let hint = |ui: &mut egui::Ui, text: &str| {
                                ui.add(egui::Label::new(RichText::new(text).small().color(weak)).wrap());
                            };
                            match page_now {
                                Page::Rivet => {
                                    let Some(r) = &picked else {
                                        ui.label(RichText::new("Rivet").size(20.0).strong());
                                        ui.add_space(14.0);
                                        hint(ui, "No Rivet selected. Pick one in the sidebar, or add one.");
                                        return;
                                    };
                                    // ---- the face and the name, as the sidebar shows them
                                    ui.horizontal(|ui| {
                                        let (fr, _) = ui.allocate_exact_size(Vec2::splat(112.0), Sense::hover());
                                        self.faces.card(ui, fr.shrink(2.0), &r.face.pose, r.face.color);
                                        ui.add_space(16.0);
                                        ui.vertical(|ui| {
                                            ui.add_space(26.0);
                                            ui.label(RichText::new(&r.name).size(20.0).strong());
                                            ui.label(RichText::new(&r.title).color(weak));
                                        });
                                    });
                                    ui.add_space(18.0);
                                    section(ui, "Rivet", &mut |ui| {
                                        egui::Grid::new("riveting-rivet").num_columns(2).spacing([24.0, 12.0]).min_col_width(90.0).show(ui, |ui| {
                                            for (label, text, h) in [("Name", &mut pr.edit.name, "What you call this Rivet"), ("Title", &mut pr.edit.title, "What this Rivet does"), ("Model", &mut pr.edit.model, "As set in Engines")] {
                                                ui.label(label);
                                                typed |= ui.add(egui::TextEdit::singleline(text).hint_text(h).desired_width(300.0)).accessible_name(label).changed();
                                                ui.end_row();
                                            }
                                            ui.label("Replies");
                                            egui::ComboBox::from_id_salt("riveting-replies").selected_text(pr.edit.replies.label()).width(300.0).show_ui(ui, |ui| {
                                                for choice in Replies::ALL {
                                                    typed |= ui.selectable_value(&mut pr.edit.replies, choice, choice.label()).changed();
                                                }
                                            });
                                            ui.end_row();
                                        });
                                        if !pr.error.is_empty() {
                                            ui.add_space(6.0);
                                            ui.label(RichText::new(&pr.error).color(rivet_look::theme::status(ui.ctx()).danger));
                                        }
                                    });
                                    section(ui, "Soul", &mut |ui| {
                                        typed |= ui.add(egui::TextEdit::multiline(&mut pr.edit.soul).hint_text("How this Rivet thinks and talks").desired_rows(4).desired_width(f32::INFINITY)).accessible_name("Soul").changed();
                                        ui.add_space(2.0);
                                        hint(ui, "This Rivet reads it, with its title, before every answer.");
                                    });
                                    if to_computer {
                                        ui.scroll_to_cursor(Some(egui::Align::Min));
                                    }
                                    section(ui, "Computer", &mut |ui| computer = self.computer_section(ui, r, &computer_ui));
                                    section(ui, "Archive", &mut |ui| {
                                        hint(ui, &format!("{} leaves the sidebar. Its chat and memory are kept, and you can restore it.", r.name));
                                        ui.add_space(8.0);
                                        if rivet_look::widgets::danger_button(ui, "Archive Rivet…").clicked() {
                                            archive = true;
                                        }
                                    });
                                }
                                Page::Memory => {
                                    ui.label(RichText::new("Memory").size(20.0).strong());
                                    let Some(r) = &picked else {
                                        ui.add_space(14.0);
                                        hint(ui, "No Rivet selected. Pick one in the sidebar, or add one.");
                                        return;
                                    };
                                    hint(ui, &format!("{} reads this before every answer, pinned and newest lines first.", r.name));
                                    ui.add_space(14.0);
                                    let whose = crate::memory::Whose::Rivet(r.id.clone());
                                    section(ui, &format!("What {} remembers", r.name), &mut |ui| self.memory_editor(ui, &whose, &r.name));
                                    if rivet_look::widgets::danger_button(ui, "Delete Memory…").clicked() {
                                        delete_memory = true;
                                    }
                                    ui.add_space(2.0);
                                    hint(ui, &format!("Archiving {} keeps its memory.", r.name));
                                }
                                Page::Engines => {
                                    ui.label(RichText::new("Engines").size(20.0).strong());
                                    ui.add_space(14.0);
                                    section(ui, "Default model", &mut |ui| {
                                        ui.add(egui::TextEdit::singleline(&mut self.settings.default_model).hint_text("The first of claude, codex and grok installed").desired_width(f32::INFINITY)).accessible_name("Default model");
                                        ui.add_space(2.0);
                                        hint(ui, "Rivets with no model of their own use this. Write claude, codex or grok, or a model one of them offers.");
                                    });
                                    section(ui, "Replies", &mut |ui| {
                                        ui.checkbox(&mut self.settings.stream_replies, "Show replies as they're written");
                                        ui.add_space(2.0);
                                        hint(ui, "Off, each reply appears once it's finished. A Rivet can choose for itself on its own page.");
                                    });
                                }
                                Page::Look => {
                                    ui.label(RichText::new("Look").size(20.0).strong());
                                    ui.add_space(14.0);
                                    section(ui, "Style", &mut |ui| {
                                        rivet_look::style::choice(ui, &mut self.settings.style);
                                    });
                                    section(ui, "Colors", &mut |ui| {
                                        ui.checkbox(&mut self.settings.follow_desktop_colors, "Follow desktop colors");
                                        let manual = palette::shown(pal.as_ref(), self.settings.follow_desktop_colors).is_none();
                                        ui.add_space(6.0);
                                        ui.add_enabled_ui(manual, |ui| {
                                            ui.horizontal(|ui| {
                                                ui.selectable_value(&mut self.settings.theme, Mode::System, "Follow system");
                                                ui.selectable_value(&mut self.settings.theme, Mode::Light, "Light");
                                                ui.selectable_value(&mut self.settings.theme, Mode::Dark, "Dark");
                                            });
                                        });
                                        if !manual {
                                            ui.add_space(4.0);
                                            hint(ui, "Your desktop colors are in charge. Turn off Follow desktop colors to choose light or dark here.");
                                        }
                                    });
                                }
                                Page::About => {
                                    ui.vertical_centered(|ui| {
                                        ui.add_space(24.0);
                                        if let Some(t) = &about_icon {
                                            ui.add(egui::Image::from_texture(t).fit_to_exact_size(Vec2::splat(96.0)));
                                        }
                                        ui.add_space(10.0);
                                        ui.label(RichText::new("Riveting").size(22.0).strong());
                                        ui.label(RichText::new(format!("Version {}, early alpha", env!("CARGO_PKG_VERSION"))).color(weak));
                                        ui.add_space(14.0);
                                        ui.label("The room your Rivets share, and the tasks they are doing.");
                                        ui.label(RichText::new("Not there yet: the phone.").color(weak));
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
        pr.win = win;
        if let Some(p) = pick {
            pr.page = p;
        }
        if let Some(id) = pr.id.clone() {
            if typed {
                match self.settings.desk.edit(&id, pr.edit.clone()) {
                    Ok(()) => pr.error.clear(),
                    Err(e) => pr.error = e,
                }
            }
            if let Some(c) = computer
                && let Some(r) = self.settings.desk.rivets.iter_mut().find(|r| r.id == id)
            {
                r.computer = c;
            }
            if archive {
                self.ask_archive(id.clone());
            }
            if delete_memory {
                self.delete_memory = Some((id, windows::WinState::new(85, Vec2::new(380.0, 150.0))));
            }
        }
        if self.settings != before {
            self.save();
        }
        if shown.open {
            self.prefs = Some(pr);
        }
    }
}
