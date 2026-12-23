//! The menus and Preferences: what the + beside Calendars adds, the views, and the pages for
//! the settings, the look, the accounts and Burrow Bubble. The menus are written once
//! (`rivet_menu`), for the menu bar, the toolbar's menu button and a panel's App Menu.
//! Preferences is drawn by `rivet_look::prefs`, as in the other apps, and its Burrow Bubble page by
//! the pieces every app shares (`burrow_bubble_client::ui`).

use super::*;
use crate::keys;
use burrow_bubble_client::ui::page;
use rivet_look::keys::Action;
use rivet_look::prefs;

/// Preferences' pages, down the sidebar.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Page {
    #[default]
    General,
    Appearance,
    Accounts,
    Cloud,
    Tools,
    Keyboard,
    About,
}

impl Page {
    const ALL: [Page; 7] = [Page::General, Page::Appearance, Page::Accounts, Page::Cloud, Page::Tools, Page::Keyboard, Page::About];

    fn label(self) -> &'static str {
        match self {
            Page::General => prefs::standard_page("General"),
            Page::Appearance => prefs::standard_page("Appearance"),
            Page::Accounts => t!("page-accounts"),
            Page::Cloud => "Burrow Bubble",
            Page::Tools => prefs::standard_page("AI Tools"),
            Page::Keyboard => prefs::standard_page("Keyboard"),
            Page::About => prefs::standard_page("About"),
        }
    }

    /// What the page is for, under its title.
    fn about(self) -> &'static str {
        match self {
            Page::General => t!("prefs-general-about"),
            Page::Appearance => t!("prefs-appearance-about"),
            Page::Accounts => t!("prefs-accounts-about"),
            Page::Cloud => t!("prefs-cloud-about"),
            Page::Tools => t!("prefs-tools-about"),
            Page::Keyboard => t!("prefs-keyboard-about"),
            Page::About => "",
        }
    }

    fn icons(self) -> &'static [&'static str] {
        match self {
            Page::General => &["preferences-system-symbolic", "emblem-system-symbolic"],
            Page::Appearance => &["preferences-desktop-appearance-symbolic", "applications-graphics-symbolic"],
            Page::Accounts => &["system-users-symbolic", "avatar-default-symbolic"],
            Page::Cloud => page::ICONS,
            Page::Tools => &["system-run-symbolic", "applications-system-symbolic"],
            Page::Keyboard => &["preferences-desktop-keyboard-shortcuts-symbolic", "input-keyboard-symbolic"],
            Page::About => &["help-about-symbolic", "dialog-information-symbolic"],
        }
    }

    /// The page RIVET_CALENDAR_PREFS names: general, appearance, accounts, cloud, keyboard or about.
    pub fn from_name(n: &str) -> Page {
        match n {
            "appearance" => Page::Appearance,
            "accounts" => Page::Accounts,
            n if n.starts_with("cloud") => Page::Cloud,
            "tools" | "ai" => Page::Tools,
            "keyboard" => Page::Keyboard,
            "about" => Page::About,
            _ => Page::General,
        }
    }
}

/// Preferences: whether it's open, on which page, and its Burrow Bubble page.
pub struct Prefs {
    pub open: bool,
    pub page: Page,
    win: WinState,
    cloud: page::Page,
    /// Checks: the toolbar's menu is opened (RIVET_CALENDAR_MENU).
    pub show_menu: bool,
    /// The app's icon, for the About page.
    about_icon: Option<egui::TextureHandle>,
}

impl Prefs {
    pub fn new() -> Prefs {
        Prefs { open: false, page: Page::default(), win: WinState::new(48, Vec2::new(720.0, 540.0)), cloud: page::Page::new(), show_menu: false, about_icon: None }
    }

    /// For checks: the Burrow Bubble page as `page::Page::sample` takes it.
    pub fn sample(&mut self, mode: &str) {
        self.cloud = page::Page::sample(mode);
    }
}

/// A line of small, quiet words under a control.
fn hint(ui: &mut egui::Ui, text: &str) {
    ui.add(egui::Label::new(egui::RichText::new(text).small().color(ui.visuals().weak_text_color())).wrap());
}

impl CalendarApp {
    /// Adding the Burrow Bubble account: its window on a paired computer, and Preferences' Rivet
    /// Cloud page, which pairs it first, on one that isn't.
    pub(super) fn add_cloud_account(&mut self) {
        match rivet_cal::caldav::paired_cloud() {
            Some(url) => self.account_edit = Some(AccountEdit::cloud(url)),
            None => self.open_prefs(Page::Cloud),
        }
    }

    pub(super) fn open_prefs(&mut self, page: Page) {
        self.prefs.open = true;
        self.prefs.page = page;
    }

    /// Where the menus are this frame: the menu bar, the toolbar's menu button, or a panel.
    pub(super) fn placement(&self) -> rivet_menu::Placement {
        self.appmenu.placement(self.s.show_menubar)
    }

    pub(super) fn toggle_menubar(&mut self) {
        self.s.show_menubar = !self.s.show_menubar;
        self.s.save();
    }

    /// What the + beside Calendars offers, which the File menu offers too: a calendar, a
    /// subscription and events from a file.
    pub(super) fn add_items(&mut self, m: &mut Menus) {
        for a in [keys::NEW_CALENDAR, keys::SUBSCRIBE, keys::IMPORT] {
            if m.action(&self.s.keys, &a, true) {
                self.act(a.id);
            }
        }
    }

    /// The menus, written once: the menu bar draws them, the toolbar's menu button opens them,
    /// and a panel's App Menu shows them.
    pub(super) fn menus(&mut self, m: &mut Menus) {
        let run = |this: &mut CalendarApp, m: &mut Menus, a: &Action, on: bool| {
            if m.action(&this.s.keys, a, on) {
                this.act(a.id);
            }
        };
        m.menu(t!("menu-file"), |m| {
            run(self, m, &keys::NEW_EVENT, true);
            self.add_items(m);
            m.separator();
            let sync = self.can_sync();
            run(self, m, &keys::SYNC, sync);
            m.separator();
            run(self, m, &keys::QUIT, true);
        });
        m.menu(t!("menu-accounts"), |m| {
            if m.item(t!("menu-add-account"), "", true) {
                self.account_setup = Some(super::accounts::setup());
            }
            if m.item(t!("menu-add-google"), "", true) {
                self.account_setup = Some(super::accounts::setup().at(rivet_accounts::hosts::GOOGLE));
            }
            if m.item(t!("menu-add-microsoft"), "", true) {
                self.account_setup = Some(super::accounts::setup().at(rivet_accounts::hosts::MICROSOFT));
            }
            if m.item(t!("menu-add-bubble"), "", true) {
                self.add_cloud_account();
            }
        });
        m.menu(t!("menu-view"), |m| {
            for (v, a) in keys::VIEWS {
                if m.radio(view_words(v), &self.s.keys.shown(&a), self.s.view == v) {
                    self.set_view(v);
                }
            }
            m.separator();
            run(self, m, &keys::FIND, true);
            run(self, m, &keys::TODAY, true);
            run(self, m, &keys::LATER, true);
            run(self, m, &keys::EARLIER, true);
            m.separator();
            if m.action_check(&self.s.keys, &keys::SIDEBAR, self.s.show_sidebar) {
                self.act(keys::SIDEBAR.id);
            }
            // On a panel's App Menu the window has no bar to show.
            if !m.recording() && m.action_check(&self.s.keys, &keys::MENU_BAR, self.s.show_menubar) {
                self.toggle_menubar();
            }
            m.separator();
            run(self, m, &keys::QUICK_ACTIONS, true);
            if m.action(&self.s.keys, &keys::PREFERENCES, true) {
                self.open_prefs(Page::General);
            }
        });
        m.menu(t!("menu-help"), |m| {
            run(self, m, &keys::KEYBOARD_SHORTCUTS, true);
            run(self, m, &keys::ABOUT, true);
        });
    }

    pub(super) fn prefs_window(&mut self, ctx: &egui::Context) {
        if !self.prefs.open {
            return;
        }
        let px = (16.0 * ctx.pixels_per_point()).round() as u32;
        let icons: Vec<Option<egui::TextureHandle>> = Page::ALL.iter().map(|p| self.icons.texture(ctx, p.icons(), px)).collect();
        let tabs: Vec<prefs::Tab> = Page::ALL.iter().zip(&icons).map(|(p, icon)| prefs::Tab::new(p.label(), icon.as_ref()).about(p.about()).apart(*p == Page::About)).collect();
        let page = self.prefs.page;
        if page == Page::About {
            self.prefs.about_icon = rivet_look::app_icon::texture(ctx, &ICON, 192);
        }
        let mut win = std::mem::replace(&mut self.prefs.win, WinState::new(48, Vec2::ZERO));
        let shown = prefs::show(ctx, &mut win, &tabs, Page::ALL.iter().position(|p| *p == page).unwrap_or(0), page != Page::About, |ui| match page {
            Page::General => self.general_page(ui),
            Page::Appearance => {
                let pal = self.look.palette().cloned();
                if prefs::appearance(ui, pal.as_ref(), &mut self.s.look) {
                    self.s.save();
                }
            }
            Page::Accounts => self.accounts_page(ui),
            Page::Cloud => self.cloud_page(ui),
            Page::Tools => {
                if prefs::tools(ui, "Rivet Calendar", "calendar", &crate::mcp::tools(), &mut self.s.ai) {
                    self.s.save();
                }
            }
            Page::Keyboard => {
                if rivet_look::keys::page(ui, "calendar-keys", &mut self.s.keys, crate::keys::FIXED) {
                    self.s.save();
                }
            }
            Page::About => prefs::about(ui, self.prefs.about_icon.as_ref(), "Rivet Calendar", env!("CARGO_PKG_VERSION"), t!("about-line")),
        });
        self.prefs.win = win;
        if let Some(i) = shown.picked {
            self.prefs.page = Page::ALL[i];
        }
        // A question over Preferences takes Esc first.
        if !shown.open && (self.account_edit.is_none() && self.account_ask.is_none() && self.server_address.is_none() || !ctx.input(|i| i.key_pressed(Key::Escape))) {
            self.prefs.open = false;
        }
    }

    fn general_page(&mut self, ui: &mut egui::Ui) {
        let before = self.s.clone();
        prefs::card(ui, t!("days-and-times"), |ui| {
            prefs::grid(ui, "calendar-days", |ui| {
                ui.label(t!("weeks-start-on"));
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.s.monday_first, true, rivet_cal::face::weekday_name(0, true));
                    ui.selectable_value(&mut self.s.monday_first, false, rivet_cal::face::weekday_name(6, true));
                });
                ui.end_row();
                ui.label(t!("times"));
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.s.clock_24, true, "14:00");
                    ui.selectable_value(&mut self.s.clock_24, false, "2 PM"); // check-app: allow (a time, as the 12-hour clock writes it)
                });
                ui.end_row();
            });
            ui.add_space(6.0);
            ui.checkbox(&mut self.s.show_sidebar, t!("show-sidebar"));
            ui.checkbox(&mut self.s.show_menubar, t!("show-menu-bar"));
        });
        prefs::card(ui, t!("reminders"), |ui| {
            ui.checkbox(&mut self.s.reminders, t!("show-reminders"));
            hint(ui, t!("show-reminders-hint"));
        });
        if self.s != before {
            self.s.save();
        }
        if self.s.reminders != before.reminders && self.shot.is_none() {
            let on = self.s.reminders;
            std::thread::spawn(move || crate::reminders::keep(on));
        }
    }

    /// Every account with how it's doing, and the ways to add one.
    fn accounts_page(&mut self, ui: &mut egui::Ui) {
        let v = ui.visuals().clone();
        let accounts = self.accounts();
        let mut sign_in: Option<String> = None;
        let mut remove: Option<(String, String)> = None;
        prefs::card(ui, t!("your-accounts"), |ui| {
            if accounts.is_empty() {
                ui.label(egui::RichText::new(t!("no-accounts")).color(v.weak_text_color()));
            }
            for (i, a) in accounts.iter().enumerate() {
                if i > 0 {
                    ui.separator();
                }
                let count = self.store.calendars.iter().filter(|c| c.account.as_deref() == Some(a.id.as_str())).count();
                let kind = match a.provider {
                    _ if a.cloud => "Burrow Bubble",
                    Some(p) => p.name(),
                    None => "CalDAV",
                };
                let name = if a.name.is_empty() { kind.to_string() } else { a.name.clone() };
                let who = if a.cloud {
                    a.url.split("/dav").next().unwrap_or(&a.url).trim_start_matches("https://").to_string()
                } else if a.provider.is_some() || a.url.is_empty() {
                    a.user.clone()
                } else {
                    t!("user-at", user = a.user.as_str(), server = a.url.trim_start_matches("https://").split('/').next().unwrap_or_default())
                };
                let problem = self.notices.iter().find(|n| n.account == a.id && !n.working);
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(rivet_look::widgets::with_role(ui, egui::Button::new(t!("remove")), rivet_look::glow::Role::Danger)).role(Role::Button, t!("remove-named", name = name.as_str())).clicked() {
                            remove = Some((a.id.clone(), name.clone()));
                        }
                        if problem.is_some_and(|n| n.fix == Some(Fix::SignIn)) && ui.button(t!("fix-sign-in")).clicked() {
                            sign_in = Some(a.id.clone());
                        }
                        ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.add(egui::Label::new(egui::RichText::new(&name).strong()).truncate());
                            let about: Vec<String> = [kind.to_string(), who].into_iter().filter(|s| !s.is_empty() && *s != name).chain([t!("calendars-count", count = count)]).collect();
                            ui.add(egui::Label::new(egui::RichText::new(about.join(" · ")).small().color(v.weak_text_color())).truncate());
                        });
                    });
                });
                if let Some(n) = problem {
                    ui.add(egui::Label::new(egui::RichText::new(&n.text).small().color(v.error_fg_color)).wrap());
                }
            }
        });
        prefs::card(ui, t!("add-an-account"), |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button(t!("add-account-button")).clicked() {
                    self.account_setup = Some(super::accounts::setup());
                }
                if ui.button(t!("add-bubble-button")).role(Role::Button, t!("add-bubble-named")).clicked() {
                    self.add_cloud_account();
                }
            });
            hint(ui, t!("accounts-hint"));
        });
        if let Some(id) = sign_in {
            self.sign_in_again(ui.ctx(), &id);
        }
        if remove.is_some() {
            self.account_ask = remove;
        }
    }

    /// Burrow Bubble: the page every app shows, with the switch that syncs the calendars, or Add
    /// Its Calendars before the account is here.
    fn cloud_page(&mut self, ui: &mut egui::Ui) {
        let shot = self.shot.is_some();
        let account = self.accounts().iter().any(|a| a.cloud);
        let busy = self.job.is_some();
        let was = shot || burrow_bubble_client::apps::on(&burrow_bubble_client::apps::CALENDAR);
        let mut on = was;
        let mut add = false;
        let ai = self.ai.clone();
        let items: Vec<(String, String)> = self.store.calendars.iter().filter_map(|c| Some((c.name.clone(), self.cloud_id(&c.dir)?))).collect();
        let app = page::App { id: "rivet-calendar", why: t!("cloud-why"), settings: None, status: self.cloud_status().filter(|_| account), ai: (account && on).then_some(page::Ai { shared: &ai, app: "calendar", items: &items }) };
        let mut cloud = std::mem::take(&mut self.prefs.cloud);
        let did = cloud.show(
            ui,
            &|ui, title, body| prefs::card(ui, title, |ui| body(ui)),
            &app,
            Some(&mut |ui, _| {
                if !account {
                    ui.add(egui::Label::new(t!("cloud-not-added")).wrap());
                    add = ui.add_enabled(!busy, egui::Button::new(t!("cloud-add"))).clicked();
                    hint(ui, t!("cloud-add-hint"));
                    return;
                }
                ui.checkbox(&mut on, burrow_bubble_client::apps::CALENDAR.data.map_or("", |d| d.label_text()));
                hint(ui, t!("cloud-switch-hint"));
                ui.add_space(4.0);
            }),
        );
        self.prefs.cloud = cloud;
        if shot {
            return;
        }
        if add {
            let root = self.root.clone();
            let ctx = ui.ctx().clone();
            self.run_then(&ctx, t!("adding-bubble"), Then::Added, move || rivet_cal::caldav::add_cloud(&root).map(added_calendars));
        }
        let mut sync_now = did.is_some();
        if on != was {
            match burrow_bubble_client::apps::set(burrow_bubble_client::apps::CALENDAR.id, on) {
                Ok(()) => sync_now |= on,
                Err(e) => self.fail(e),
            }
        }
        if sync_now {
            self.sync_soon = Some(0.0);
        }
    }
}
