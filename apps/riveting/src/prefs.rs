//! Preferences, laid out like Rivet Mail's and Rivet Notes': a list of pages on the left, the
//! page on cards on the right, in the shared in-app window. The Memory page edits the Rivet
//! selected in the sidebar; the rest of a Rivet's settings are in the details beside its chat.
//! Every change is saved at once.

use eframe::egui::{self, Pos2, Rect, RichText, Sense, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::theme::{Mode, paint_tex, r_lg, r_md, r_sm, selected_tile};
use rivet_look::{fonts, palette, windows};

use rivet_engine::Protocol;

use crate::gui::App;
use crate::provider_view::{self, SignIn};
use crate::providers::{self, Pick, Providers};

/// Whether a Rivet's model setting comes to the provider p, its own or the default's.
fn uses(all: &Providers, setting: &str, p: Protocol) -> bool {
    let own = Pick::parse(setting).ok().and_then(|x| x.provider);
    own.or_else(|| Pick::parse(&all.default).ok().and_then(|x| x.provider)) == Some(p)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Memory,
    Providers,
    Profile,
    Look,
    Cloud,
    Integrations,
    About,
}

impl Page {
    const ALL: [Page; 7] = [Page::Memory, Page::Providers, Page::Profile, Page::Look, Page::Cloud, Page::Integrations, Page::About];

    fn label(self) -> &'static str {
        match self {
            Page::Memory => "Memory",
            Page::Providers => "Providers",
            Page::Profile => "Profile",
            Page::Look => "Look",
            Page::Cloud => "Rivet Cloud",
            Page::Integrations => "Integrations",
            Page::About => "About",
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Page::Memory => "document-edit-symbolic",
            Page::Providers => "network-server-symbolic",
            Page::Profile => "avatar-default-symbolic",
            Page::Look => "preferences-desktop-appearance-symbolic",
            Page::Cloud => "network-workgroup-symbolic",
            Page::Integrations => "application-x-addon-symbolic",
            Page::About => "help-about-symbolic",
        }
    }

    /// A page by its name, for the screenshot hook; Providers for any other name.
    pub fn from_name(n: &str) -> Page {
        Page::ALL.into_iter().find(|p| p.label().eq_ignore_ascii_case(n.trim())).unwrap_or(Page::Providers)
    }
}

/// The window while it's open, and the Rivet `id` the Memory page is for.
pub struct Prefs {
    page: Page,
    win: windows::WinState,
    id: Option<String>,
    error: String,
    /// API keys typed on the Providers page, by provider, until they're saved.
    keys: [String; providers::ALL.len()],
    /// Opens every provider's Models list on the next frame (a screenshot hook).
    open_models: bool,
}

impl Prefs {
    pub fn page(&self) -> Page {
        self.page
    }

    pub fn open_models(&mut self) {
        self.open_models = true;
    }
}

impl App {
    /// Preferences, open at Integrations: the sidebar's icon, the menu, and links that lead there.
    pub(crate) fn open_integrations(&mut self) {
        self.open_prefs(Page::Integrations);
    }

    pub(crate) fn open_prefs(&mut self, page: Page) {
        match self.prefs.as_mut() {
            Some(p) => p.page = page,
            None => self.prefs = Some(Prefs { page, win: windows::WinState::new(83, Vec2::new(760.0, 560.0)), id: None, error: String::new(), keys: Default::default(), open_models: false }),
        }
    }

    pub(crate) fn prefs_window(&mut self, ctx: &egui::Context) {
        let Some(mut pr) = self.prefs.take() else { return };
        // The Memory page follows the selection.
        let picked = self.selected_rivet().cloned();
        pr.id = picked.as_ref().map(|r| r.id.clone());
        let chrome = windows::Chrome { title: "Preferences".into(), icon: self.icon(ctx, "preferences-system-symbolic"), close: self.icon(ctx, "window-close-symbolic"), flush: true };
        let tab_icons: Vec<Option<egui::TextureHandle>> = Page::ALL.iter().map(|p| self.icon(ctx, p.icon())).collect();
        let about_icon = if pr.page == Page::About { self.app_icon(ctx) } else { None };
        let page_now = pr.page;
        let status = self.provider_status();
        let quotas = self.quotas();
        let mut flip: Option<Protocol> = None;
        let mut model_for: Option<(Protocol, String)> = None;
        let mut model_switch: Option<(Protocol, &'static str, bool)> = None;
        let open_models = std::mem::take(&mut pr.open_models);
        let mut forget: Option<Protocol> = None;
        let mut save_key: Option<(Protocol, String)> = None;
        let mut service_switch: Option<(rivet_team::services::Listed, bool)> = None;
        let mut test_key = false;
        let before = self.settings.clone();
        let pal = self.look.palette().cloned();
        let mut pick: Option<Page> = None;
        let mut delete_memory = false;
        let mut win = std::mem::replace(&mut pr.win, windows::WinState::new(0, Vec2::ZERO));
        let shown = windows::show(ctx, &mut win, &chrome, ctx.content_rect().shrink(6.0), Vec2::new(600.0, 380.0), |ui| {
            let v = ui.visuals().clone();
            let weak = v.weak_text_color();
            let full_h = ui.available_height();
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                // ---- the pages
                let side_fill = windows::sidebar_fill(&v);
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
                    let mut area = egui::ScrollArea::vertical().id_salt(("riveting-prefs", page_now as u8)).auto_shrink([false, false]);
                    if let Some(y) = self.prefs_scroll.take() {
                        area = area.vertical_scroll_offset(y);
                    }
                    area.show(ui, |ui| {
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
                                    self.reads_shared(ui, &r.id);
                                    if rivet_look::widgets::danger_button(ui, "Delete Memory…").clicked() {
                                        delete_memory = true;
                                    }
                                    ui.add_space(2.0);
                                    hint(ui, &format!("Archiving {} keeps its memory.", r.name));
                                }
                                Page::Providers => {
                                    ui.label(RichText::new("Providers").size(20.0).strong());
                                    hint(ui, "Rivets answer through these, each with your own sign-in. A provider that's off answers for no Rivet.");
                                    ui.add_space(14.0);
                                    section(ui, "Default", &mut |ui| {
                                        ui.horizontal(|ui| {
                                            let all = self.settings.providers.clone();
                                            provider_view::picker(ui, "prefs-default", &mut self.settings.providers.default, &all, &status, None, 220.0);
                                        });
                                        ui.add_space(2.0);
                                        hint(ui, "Rivets with no provider of their own use this.");
                                    });
                                    for (p, s) in &status {
                                        let p = *p;
                                        let on = self.settings.providers.is_on(p);
                                        ui.horizontal(|ui| {
                                            ui.label(RichText::new(providers::label(p)).strong().size(14.5));
                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                let mut want = on;
                                                if ui.checkbox(&mut want, "On").on_hover_text(format!("Turn {} on or off", providers::label(p))).changed() {
                                                    flip = Some(p);
                                                }
                                            });
                                        });
                                        ui.add_space(4.0);
                                        egui::Frame::NONE.fill(card).corner_radius(r_md()).inner_margin(egui::Margin::symmetric(18, 14)).show(ui, |ui| {
                                            ui.set_width(ui.available_width());
                                            let st = rivet_look::theme::status(ui.ctx());
                                            let dot = if !on {
                                                weak
                                            } else if s.ready() {
                                                st.success
                                            } else if *s == SignIn::NotInstalled {
                                                weak
                                            } else {
                                                st.warning
                                            };
                                            ui.horizontal(|ui| {
                                                let (r, _) = ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
                                                ui.painter().circle_filled(r.center(), 4.5, dot);
                                                let text = if on { s.label(p) } else { format!("Off. {}", s.label(p)) };
                                                ui.label(text);
                                            });
                                            if on && let Some(line) = quotas.get(providers::id(p)).and_then(crate::usage::summary) {
                                                hint(ui, &format!("Your plan: {line}"));
                                            }
                                            if on && let Some(next) = s.next(p) {
                                                hint(ui, &next);
                                                if p == Protocol::OpenCode && *s == SignIn::NotInstalled {
                                                    ui.hyperlink_to("opencode.ai", "https://opencode.ai");
                                                }
                                            }
                                            let service = providers::picked(p).then(|| &rivet_engine::SERVICES[0]);
                                            if on && let Some(service) = service {
                                                hint(ui, &format!("You pay {} for what your Rivets use, at its prices. Nothing goes through Rivetsoft.", service.name));
                                            }
                                            let using: Vec<String> = self.settings.desk.visible().filter(|r| uses(&self.settings.providers, &r.model, p)).map(|r| r.name.clone()).collect();
                                            if !using.is_empty() {
                                                hint(ui, &format!("Used by {}.", using.join(", ")));
                                            }
                                            if !on {
                                                return;
                                            }
                                            if service.is_some() && self.settings.on_cloud {
                                                hint(ui, "Your Rivets run on Rivet Cloud, so OpenCode's key and models are set in its web app, in Preferences.");
                                                return;
                                            }
                                            ui.add_space(6.0);
                                            let has_default = service.is_none() || self.settings.providers.offered(p).next().is_some();
                                            if has_default {
                                                ui.horizontal(|ui| {
                                                    ui.label("Default model");
                                                    let own = self.settings.providers.model(p).to_string();
                                                    let shown = if own.is_empty() { format!("{}'s own", providers::label(p)) } else { self.settings.providers.model_name(p, &own) };
                                                    egui::ComboBox::from_id_salt(("prefs-model", providers::id(p))).selected_text(shown).width(200.0).show_ui(ui, |ui| {
                                                        let mut pick = own.clone();
                                                        if service.is_none() {
                                                            ui.selectable_value(&mut pick, String::new(), format!("{}'s own", providers::label(p)));
                                                        }
                                                        for m in self.settings.providers.offered(p) {
                                                            ui.selectable_value(&mut pick, m.id.to_string(), m.name);
                                                        }
                                                        if pick != own {
                                                            model_for = Some((p, pick));
                                                        }
                                                    });
                                                });
                                            }
                                            // OpenCode's models are the ones turned on from its service's list.
                                            if let Some(service) = service {
                                                ui.add_space(4.0);
                                                let lit = self.settings.providers.offered(p).count();
                                                egui::CollapsingHeader::new(format!("Models · {lit} on")).id_salt(("prefs-models", providers::id(p))).open(open_models.then_some(true)).show(ui, |ui| {
                                                    if let Some(flip) = self.services.models(ui, service, &self.settings.providers) {
                                                        service_switch = Some(flip);
                                                    }
                                                });
                                            }
                                            // Each model with a switch: a model that's off is offered in no picker. On
                                            // Rivet Cloud the switches are the server's.
                                            let models: Vec<(&'static providers::Model, bool, Option<String>)> = if self.settings.on_cloud {
                                                let row = self.cloud.engines.iter().find(|e| e["id"] == providers::id(p));
                                                let listed = row.and_then(|e| e["models"].as_array()).cloned().unwrap_or_default();
                                                providers::catalog(p).iter().filter_map(|m| listed.iter().find(|x| x["id"] == m.id).map(|x| (m, x["on"] != false, x["locked"].as_str().map(str::to_string)))).collect()
                                            } else {
                                                providers::catalog(p).iter().map(|m| (m, self.settings.providers.model_on(p, m.id), self.settings.providers.locked(p, m.id))).collect()
                                            };
                                            if models.is_empty() && service.is_none() {
                                                return;
                                            }
                                            let lit = models.iter().filter(|(_, on, _)| *on).count();
                                            if !models.is_empty() {
                                                ui.add_space(4.0);
                                            }
                                            if !models.is_empty() {
                                                egui::CollapsingHeader::new(format!("Models · {lit} of {} on", models.len())).id_salt(("prefs-models", providers::id(p))).open(open_models.then_some(true)).show(ui, |ui| {
                                                    for (m, on, locked) in &models {
                                                        let mut want = *on;
                                                        let resp = ui.add_enabled(!*on || locked.is_none(), egui::Checkbox::new(&mut want, m.name));
                                                        if let Some(why) = locked.as_deref().filter(|_| *on) {
                                                            resp.on_disabled_hover_text(why);
                                                        } else if want != *on {
                                                            model_switch = Some((p, m.id, want));
                                                        }
                                                    }
                                                    if self.settings.on_cloud {
                                                        hint(ui, "Your Rivets run on Rivet Cloud, so these are the server's models.");
                                                    }
                                                });
                                            }
                                            match s {
                                                SignIn::SavedKey => {
                                                    ui.add_space(4.0);
                                                    ui.horizontal(|ui| {
                                                        hint(
                                                            ui,
                                                            &match service {
                                                                Some(service) => format!("Your {} key is in your system keyring.", service.name),
                                                                None => "Your API key is in your system keyring.".to_string(),
                                                            },
                                                        );
                                                        if service.is_some() && ui.add_enabled(!self.services.testing(), egui::Button::new("Test")).on_hover_text("Ask the service whether the key works. Nothing is charged.").clicked() {
                                                            test_key = true;
                                                        }
                                                        if ui.button("Forget Key").clicked() {
                                                            forget = Some(p);
                                                        }
                                                    });
                                                    if service.is_some()
                                                        && let Some((said, worked)) = self.services.tested()
                                                    {
                                                        ui.add(egui::Label::new(RichText::new(said).small().color(if worked { st.success } else { st.danger })).wrap());
                                                    }
                                                }
                                                SignIn::Needed => {
                                                    ui.add_space(6.0);
                                                    ui.horizontal(|ui| {
                                                        let k = &mut pr.keys[providers::ALL.iter().position(|x| *x == p).unwrap_or(0)];
                                                        ui.add(
                                                            egui::TextEdit::singleline(k)
                                                                .password(true)
                                                                .hint_text(match service {
                                                                    Some(service) => format!("Paste your {} key", service.name),
                                                                    None => "Paste an API key".to_string(),
                                                                })
                                                                .desired_width(220.0),
                                                        )
                                                        .accessible_name(format!("{} API key", service.map_or(providers::label(p), |s| s.name)));
                                                        if ui.add_enabled(!k.is_empty(), egui::Button::new("Save in Keyring")).clicked() {
                                                            save_key = Some((p, std::mem::take(k)));
                                                        }
                                                    });
                                                    hint(ui, "Kept in your system keyring, nowhere else. You can forget it here.");
                                                }
                                                _ => {}
                                            }
                                        });
                                        ui.add_space(22.0);
                                    }
                                    if !pr.error.is_empty() {
                                        ui.label(RichText::new(&pr.error).color(rivet_look::theme::status(ui.ctx()).danger));
                                    }
                                    section(ui, "Replies", &mut |ui| {
                                        ui.checkbox(&mut self.settings.stream_replies, "Show replies as they're written");
                                        ui.add_space(2.0);
                                        hint(ui, "Off, each reply appears once it's finished. A Rivet can choose for itself in its details.");
                                    });
                                    section(ui, "Notifications", &mut |ui| {
                                        ui.checkbox(&mut self.settings.late_notes, "Tell me when a card is late");
                                        if self.settings.on_cloud {
                                            ui.add_space(2.0);
                                            hint(ui, "Phones and browsers paired with Rivet Cloud have their own switch on its Devices page.");
                                        }
                                    });
                                }
                                Page::Profile => {
                                    ui.label(RichText::new("Profile").size(20.0).strong());
                                    hint(ui, "How the window shows you, and what your Rivets call you.");
                                    ui.add_space(14.0);
                                    let fallback = crate::profile::system_name();
                                    section(ui, "You", &mut |ui| {
                                        ui.horizontal(|ui| {
                                            let (r, _) = ui.allocate_exact_size(Vec2::splat(56.0), Sense::hover());
                                            let [cr, cg, cb] = self.settings.profile.color;
                                            let fill = egui::Color32::from_rgb(cr, cg, cb);
                                            ui.painter().circle_filled(r.center(), 26.0, fill);
                                            ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, self.settings.profile.initial(), fonts::ui_font(24.0), rivet_look::theme::StatusColors::on(fill));
                                            ui.add_space(12.0);
                                            ui.vertical(|ui| {
                                                ui.add_space(8.0);
                                                ui.label(RichText::new(self.settings.profile.name()).size(16.0).strong());
                                                ui.label(RichText::new(format!("Rivets call you {}", self.settings.profile.address())).color(weak));
                                            });
                                        });
                                        ui.add_space(10.0);
                                        egui::Grid::new("riveting-profile").num_columns(2).spacing([24.0, 12.0]).min_col_width(90.0).show(ui, |ui| {
                                            ui.label("Name");
                                            ui.add(egui::TextEdit::singleline(&mut self.settings.profile.name).hint_text(fallback.as_str()).desired_width(300.0)).accessible_name("Name");
                                            ui.end_row();
                                            ui.label("Call me");
                                            let first = self.settings.profile.name().split_whitespace().next().unwrap_or_default().to_string();
                                            ui.add(egui::TextEdit::singleline(&mut self.settings.profile.call_me).hint_text(first).desired_width(300.0)).accessible_name("What Rivets call you");
                                            ui.end_row();
                                            ui.label("Color");
                                            ui.horizontal(|ui| {
                                                for (i, c) in crate::desk::FACE_COLORS.into_iter().enumerate() {
                                                    let (r, resp) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::click());
                                                    let sel = self.settings.profile.color == c;
                                                    ui.painter().circle_filled(r.center(), 10.0, egui::Color32::from_rgb(c[0], c[1], c[2]));
                                                    ui.painter().circle_stroke(r.center(), if sel { 12.5 } else { 10.0 }, egui::Stroke::new(if sel { 2.0 } else { 1.0 }, if sel { v.selection.bg_fill } else { v.widgets.noninteractive.bg_stroke.color }));
                                                    if resp.role(Role::RadioButton, format!("Color {}", i + 1)).selected(sel).clicked() {
                                                        self.settings.profile.color = c;
                                                    }
                                                }
                                            });
                                            ui.end_row();
                                        });
                                        ui.add_space(4.0);
                                        hint(ui, "Your Rivets read your name before every answer. Leave Name empty to use the name on your account.");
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
                                    section(ui, "Chat", &mut |ui| {
                                        ui.checkbox(&mut self.settings.rivet_bubbles, "Your messages in the Rivet's color");
                                        ui.add_space(2.0);
                                        hint(ui, "In a room, they keep the accent.");
                                    });
                                }
                                Page::Cloud => self.cloud_page(ui),
                                Page::Integrations => self.integrations_page(ui),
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
        if let Some(p) = flip {
            let id = providers::id(p).to_string();
            if !self.settings.providers.off.remove(&id) {
                self.settings.providers.off.insert(id);
            }
        }
        if let Some((p, m)) = model_for {
            if m.is_empty() {
                self.settings.providers.models.remove(providers::id(p));
            } else {
                self.settings.providers.models.insert(providers::id(p).into(), m);
            }
        }
        if let Some((p, m, on)) = model_switch {
            if self.settings.on_cloud {
                self.cloud.call(ctx, "PUT", format!("/api/v1/riveting/engines/{}/models/{m}", providers::id(p)), Some(serde_json::json!({ "on": on })));
            } else {
                match self.settings.providers.set_model_on(p, m, on) {
                    Ok(()) => pr.error.clear(),
                    Err(e) => pr.error = e,
                }
            }
        }
        if let Some((m, on)) = service_switch {
            let p = Protocol::OpenCode;
            pr.error.clear();
            if on {
                self.settings.providers.turn_on(p, m.kept());
            } else if let Err(e) = self.settings.providers.set_model_on(p, &m.id, false) {
                pr.error = e;
            }
        }
        if test_key && let Some(key) = self.keys.get(Protocol::OpenCode) {
            self.services.test(&rivet_engine::SERVICES[0], key, ctx);
        }
        if let Some(p) = forget {
            self.keys.forget(p);
            self.services.key_changed();
            self.tried_keys.clear();
            self.refresh_status();
        }
        if let Some((p, key)) = save_key {
            match self.keys.save(p, &key) {
                Ok(()) => pr.error.clear(),
                Err(e) => pr.error = e,
            }
            let mut bytes = key.into_bytes();
            bytes.fill(0);
            // A new key is one no Rivet has tried, and one the last test wasn't about.
            self.services.key_changed();
            self.tried_keys.clear();
            self.refresh_status();
        }
        if let Some(p) = pick {
            pr.page = p;
        }
        if std::mem::take(&mut self.integrations.to_cloud) {
            pr.page = Page::Cloud;
        }
        if delete_memory && let Some(id) = pr.id.clone() {
            self.delete_memory = Some((id, windows::WinState::new(85, Vec2::new(380.0, 150.0))));
        }
        if self.settings != before {
            self.save();
        }
        if shown.open {
            self.prefs = Some(pr);
        }
    }
}
