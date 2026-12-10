//! The menus and Preferences: what the + beside Calendars adds, the views, and the pages for
//! the settings, the look, the accounts and Rivet Cloud. The menus are written once
//! (`rivet_menu`), for the menu bar, the toolbar's menu button and a panel's App Menu.
//! Preferences is drawn by `rivet_look::prefs`, as in the other apps, and its Rivet Cloud page by
//! the pieces every app shares (`rivet_cloud_client::ui`).

use super::*;
use rivet_cloud_client::ui::page;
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
            Page::General => "General",
            Page::Appearance => "Appearance",
            Page::Accounts => "Accounts",
            Page::Cloud => "Rivet Cloud",
            Page::Tools => "AI Tools",
            Page::Keyboard => "Keyboard",
            Page::About => "About",
        }
    }

    /// What the page is for, under its title.
    fn about(self) -> &'static str {
        match self {
            Page::General => "How the calendar shows days and times",
            Page::Appearance => "The style, colors and text size",
            Page::Accounts => "Online calendars kept in step with this computer",
            Page::Cloud => "Your Rivet Cloud server, and what syncs with it",
            Page::Tools => "What AI assistants can use, and when they ask",
            Page::Keyboard => "Keys and what they do",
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

/// The keys, for the Keyboard page.
const KEYS: [(&str, &str); 11] = [("New event", "N"), ("Go to today", "T"), ("Earlier", "Left or J"), ("Later", "Right or K"), ("Day", "D"), ("Week", "W"), ("Month", "M"), ("Agenda", "A"), ("Menu bar", rivet_menu::bar::SHORTCUT), ("Preferences", "Ctrl+,"), ("Close a window", "Esc")];

/// Preferences: whether it's open, on which page, and its Rivet Cloud page.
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

    /// For checks: the Rivet Cloud page as `page::Page::sample` takes it.
    pub fn sample(&mut self, mode: &str) {
        self.cloud = page::Page::sample(mode);
    }
}

/// A line of small, quiet words under a control.
fn hint(ui: &mut egui::Ui, text: &str) {
    ui.add(egui::Label::new(egui::RichText::new(text).small().color(ui.visuals().weak_text_color())).wrap());
}

impl CalendarApp {
    /// Adding the Rivet Cloud account: its window on a paired computer, and Preferences' Rivet
    /// Cloud page, which pairs it first, on one that isn't.
    fn add_cloud_account(&mut self) {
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
        let color = COLORS[self.store.calendars.len() % COLORS.len()];
        if m.item("New Calendar…", "", true) {
            self.cal_edit = Some(CalEdit { dir: None, name: String::new(), color, feed: None });
        }
        if m.item("Subscribe to a Feed…", "", true) {
            self.cal_edit = Some(CalEdit { dir: None, name: String::new(), color, feed: Some(String::new()) });
        }
        if m.item("Import Events…", "", true) && self.shot.is_none() {
            self.chooser.ask((), Ask::open("Import Events").filter(Filter::calendars()).filter(Filter::all()).in_folder(Some(&rivet_xdg::places::home())));
        }
    }

    /// The menus, written once: the menu bar draws them, the toolbar's menu button opens them,
    /// and a panel's App Menu shows them.
    pub(super) fn menus(&mut self, m: &mut Menus) {
        m.menu("File", |m| {
            if m.item("New Event", "N", true) {
                self.new_event(self.day, None);
            }
            self.add_items(m);
            m.separator();
            let synced = self.store.calendars.iter().any(|c| c.account.is_some());
            if m.item("Sync Now", "", synced && self.job.is_none()) {
                self.sync_soon = Some(0.0);
            }
        });
        m.menu("Accounts", |m| {
            if m.item("Add a Google Account…", "", true) {
                self.account_edit = Some(AccountEdit::new(Some(Provider::Google)));
            }
            if m.item("Add a Microsoft Account…", "", true) {
                self.account_edit = Some(AccountEdit::new(Some(Provider::Microsoft)));
            }
            if m.item("Add a CalDAV Account…", "", true) {
                self.account_edit = Some(AccountEdit::new(None));
            }
            if m.item("Add a Rivet Cloud Account…", "", true) {
                self.add_cloud_account();
            }
        });
        m.menu("View", |m| {
            for v in [View::Day, View::Week, View::Month, View::Agenda] {
                let face = view_face(v);
                if m.radio(face.label, face.key, self.s.view == v) {
                    self.set_view(v);
                }
            }
            m.separator();
            if m.item("Today", "T", true) {
                self.day = Local::now().date_naive();
                self.mini = self.day.with_day(1).unwrap_or(self.day);
            }
            m.separator();
            if m.check("Sidebar", "", self.s.show_sidebar) {
                self.s.show_sidebar = !self.s.show_sidebar;
                self.s.save();
            }
            // On a panel's App Menu the window has no bar to show.
            if !m.recording() && m.check("Menu Bar", rivet_menu::bar::SHORTCUT, self.s.show_menubar) {
                self.toggle_menubar();
            }
            m.separator();
            if m.item("Preferences", "Ctrl+,", true) {
                self.open_prefs(Page::General);
            }
        });
        m.menu("Help", |m| {
            if m.item("Keyboard Shortcuts", "", true) {
                self.open_prefs(Page::Keyboard);
            }
            if m.item("About Rivet Calendar", "", true) {
                self.open_prefs(Page::About);
            }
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
        if page == Page::About && self.prefs.about_icon.is_none() {
            self.prefs.about_icon = rivet_look::icons::render_svg(ICON_SVG.as_bytes(), 192).map(|img| ctx.load_texture("rivet-calendar-about", img, egui::TextureOptions::LINEAR));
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
            Page::Keyboard => prefs::card(ui, "Keys", |ui| prefs::keys(ui, "calendar-keys", &KEYS)),
            Page::About => prefs::about(ui, self.prefs.about_icon.as_ref(), "Rivet Calendar", env!("CARGO_PKG_VERSION"), "A calendar kept in plain .ics folders."),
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
        prefs::card(ui, "Days and times", |ui| {
            prefs::grid(ui, "calendar-days", |ui| {
                ui.label("Weeks start on");
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.s.monday_first, true, "Monday");
                    ui.selectable_value(&mut self.s.monday_first, false, "Sunday");
                });
                ui.end_row();
                ui.label("Times");
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.s.clock_24, true, "14:00");
                    ui.selectable_value(&mut self.s.clock_24, false, "2 PM");
                });
                ui.end_row();
            });
            ui.add_space(6.0);
            ui.checkbox(&mut self.s.show_sidebar, "Show the sidebar");
            ui.checkbox(&mut self.s.show_menubar, "Show the menu bar");
        });
        if self.s != before {
            self.s.save();
        }
    }

    /// Every account with how it's doing, and the ways to add one.
    fn accounts_page(&mut self, ui: &mut egui::Ui) {
        let v = ui.visuals().clone();
        let accounts = self.accounts();
        let mut sign_in: Option<String> = None;
        let mut remove: Option<(String, String)> = None;
        prefs::card(ui, "Your accounts", |ui| {
            if accounts.is_empty() {
                ui.label(egui::RichText::new("No accounts yet. Add one below to sync its calendars.").color(v.weak_text_color()));
            }
            for (i, a) in accounts.iter().enumerate() {
                if i > 0 {
                    ui.separator();
                }
                let count = self.store.calendars.iter().filter(|c| c.account.as_deref() == Some(a.id.as_str())).count();
                let kind = match a.provider {
                    _ if a.cloud => "Rivet Cloud",
                    Some(p) => p.name(),
                    None => "CalDAV",
                };
                let name = if a.name.is_empty() { kind.to_string() } else { a.name.clone() };
                let who = if a.cloud {
                    a.url.split("/dav").next().unwrap_or(&a.url).trim_start_matches("https://").to_string()
                } else if a.provider.is_some() || a.url.is_empty() {
                    a.user.clone()
                } else {
                    format!("{} at {}", a.user, a.url.trim_start_matches("https://").split('/').next().unwrap_or_default())
                };
                let problem = self.notices.iter().find(|n| n.account == a.id && !n.working);
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.label(egui::RichText::new(&name).strong());
                        let about: Vec<String> = [kind.to_string(), who].into_iter().filter(|s| !s.is_empty() && *s != name).chain([if count == 1 { "1 calendar".to_string() } else { format!("{count} calendars") }]).collect();
                        ui.label(egui::RichText::new(about.join(" · ")).small().color(v.weak_text_color()));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Remove…").role(Role::Button, format!("Remove {name}")).clicked() {
                            remove = Some((a.id.clone(), name.clone()));
                        }
                        if problem.is_some_and(|n| n.fix == Some(Fix::SignIn)) && ui.button("Sign In Again").clicked() {
                            sign_in = Some(a.id.clone());
                        }
                    });
                });
                if let Some(n) = problem {
                    ui.add(egui::Label::new(egui::RichText::new(&n.text).small().color(v.error_fg_color)).wrap());
                }
            }
        });
        prefs::card(ui, "Add an account", |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button("Google…").role(Role::Button, "Add a Google account").clicked() {
                    self.account_edit = Some(AccountEdit::new(Some(Provider::Google)));
                }
                if ui.button("Microsoft…").role(Role::Button, "Add a Microsoft account").clicked() {
                    self.account_edit = Some(AccountEdit::new(Some(Provider::Microsoft)));
                }
                if ui.button("CalDAV…").role(Role::Button, "Add a CalDAV account").clicked() {
                    self.account_edit = Some(AccountEdit::new(None));
                }
                if ui.button("Rivet Cloud…").role(Role::Button, "Add a Rivet Cloud account").clicked() {
                    self.add_cloud_account();
                }
            });
            hint(ui, "CalDAV is for Nextcloud, Fastmail, iCloud and other calendar servers.");
        });
        if let Some(id) = sign_in {
            self.sign_in_again(ui.ctx(), &id);
        }
        if remove.is_some() {
            self.account_ask = remove;
        }
    }

    /// Rivet Cloud: the page every app shows, with the switch that syncs the calendars, or Add
    /// Its Calendars before the account is here.
    fn cloud_page(&mut self, ui: &mut egui::Ui) {
        let shot = self.shot.is_some();
        let account = self.accounts().iter().any(|a| a.cloud);
        let busy = self.job.is_some();
        let was = shot || rivet_cloud_client::apps::on(&rivet_cloud_client::apps::CALENDAR);
        let mut on = was;
        let mut add = false;
        let ai = self.ai.clone();
        let items: Vec<(String, String)> = self.store.calendars.iter().filter_map(|c| Some((c.name.clone(), self.cloud_id(&c.dir)?))).collect();
        let app = page::App {
            id: "rivet-calendar",
            why: "Pair this computer with your Rivet Cloud server to keep your calendars the same on every device.",
            settings: None,
            status: self.cloud_status().filter(|_| account),
            ai: (account && on).then_some(page::Ai { shared: &ai, app: "calendar", items: &items }),
        };
        let mut cloud = std::mem::take(&mut self.prefs.cloud);
        let did = cloud.show(
            ui,
            &|ui, title, body| prefs::card(ui, title, |ui| body(ui)),
            &app,
            Some(&mut |ui, _| {
                if !account {
                    ui.add(egui::Label::new("The server's calendars aren't in Calendar yet.").wrap());
                    add = ui.add_enabled(!busy, egui::Button::new("Add Its Calendars")).clicked();
                    hint(ui, "Calendar adds them and syncs them both ways. Your other calendars stay as they are.");
                    return;
                }
                ui.checkbox(&mut on, rivet_cloud_client::apps::CALENDAR.data.map_or("", |d| d.label));
                hint(ui, "Every calendar of the Rivet Cloud account. Your other accounts keep syncing.");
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
            self.run(&ctx, "Adding Rivet Cloud…", move || rivet_cal::caldav::add_cloud(&root).map(|d| format!("Added {} calendar{}", d.len(), if d.len() == 1 { "" } else { "s" })));
        }
        let mut sync_now = did.is_some();
        if on != was {
            match rivet_cloud_client::apps::set(rivet_cloud_client::apps::CALENDAR.id, on) {
                Ok(()) => sync_now |= on,
                Err(e) => self.fail(e),
            }
        }
        if sync_now {
            self.sync_soon = Some(0.0);
        }
    }
}
