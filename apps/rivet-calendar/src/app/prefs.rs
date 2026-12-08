//! The toolbar's menu and Preferences: what the + beside Calendars adds, the views, and the
//! pages for the settings, the accounts and Rivet Cloud. Preferences is drawn by
//! `rivet_look::prefs`, as in the other apps, and its Rivet Cloud page by the pieces every app
//! shares (`rivet_cloud_client::ui`).

use super::*;
use rivet_cloud_client::ui::page;
use rivet_look::prefs;
use rivet_look::theme::Mode;

/// Preferences' pages, down the sidebar.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Page {
    #[default]
    General,
    Accounts,
    Cloud,
    Keyboard,
}

impl Page {
    const ALL: [Page; 4] = [Page::General, Page::Accounts, Page::Cloud, Page::Keyboard];

    fn label(self) -> &'static str {
        match self {
            Page::General => "General",
            Page::Accounts => "Accounts",
            Page::Cloud => "Rivet Cloud",
            Page::Keyboard => "Keyboard",
        }
    }

    /// What the page is for, under its title.
    fn about(self) -> &'static str {
        match self {
            Page::General => "How the calendar looks, and how it shows days and times",
            Page::Accounts => "Online calendars kept in step with this computer",
            Page::Cloud => "Your Rivet Cloud server, and what syncs with it",
            Page::Keyboard => "Keys and what they do",
        }
    }

    fn icons(self) -> &'static [&'static str] {
        match self {
            Page::General => &["preferences-system-symbolic", "emblem-system-symbolic"],
            Page::Accounts => &["system-users-symbolic", "avatar-default-symbolic"],
            Page::Cloud => page::ICONS,
            Page::Keyboard => &["preferences-desktop-keyboard-shortcuts-symbolic", "input-keyboard-symbolic"],
        }
    }

    /// The page RIVET_CALENDAR_PREFS names: general, accounts, cloud or keyboard.
    pub fn from_name(n: &str) -> Page {
        match n {
            "accounts" => Page::Accounts,
            n if n.starts_with("cloud") => Page::Cloud,
            "keyboard" => Page::Keyboard,
            _ => Page::General,
        }
    }
}

/// The keys, for the Keyboard page.
const KEYS: [(&str, &str); 10] = [("New event", "N"), ("Go to today", "T"), ("Earlier", "Left or J"), ("Later", "Right or K"), ("Day", "D"), ("Week", "W"), ("Month", "M"), ("Agenda", "A"), ("Preferences", "Ctrl+,"), ("Close a window", "Esc")];

/// Preferences: whether it's open, on which page, and its Rivet Cloud page.
pub struct Prefs {
    pub open: bool,
    pub page: Page,
    win: WinState,
    cloud: page::Page,
    /// Checks: the toolbar's menu is opened (RIVET_CALENDAR_MENU).
    pub show_menu: bool,
}

impl Prefs {
    pub fn new() -> Prefs {
        Prefs { open: false, page: Page::default(), win: WinState::new(48, Vec2::new(720.0, 540.0)), cloud: page::Page::new(), show_menu: false }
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

    /// What the + beside Calendars offers, which the toolbar's menu offers too: a calendar, a
    /// subscription, events from a file, and an account of each kind.
    pub(super) fn add_items(&mut self, ui: &mut egui::Ui) {
        let color = COLORS[self.store.calendars.len() % COLORS.len()];
        if ui.button("New Calendar…").clicked() {
            self.cal_edit = Some(CalEdit { dir: None, name: String::new(), color, feed: None });
            ui.close();
        }
        if ui.button("Subscribe to a Feed…").clicked() {
            self.cal_edit = Some(CalEdit { dir: None, name: String::new(), color, feed: Some(String::new()) });
            ui.close();
        }
        if ui.button("Import Events…").clicked() {
            if self.shot.is_none() {
                self.chooser.ask((), Ask::open("Import Events").filter(Filter::calendars()).filter(Filter::all()).in_folder(Some(&rivet_xdg::places::home())));
            }
            ui.close();
        }
        ui.separator();
        if ui.button("Add a Google Account…").clicked() {
            self.account_edit = Some(AccountEdit::new(Some(Provider::Google)));
            ui.close();
        }
        if ui.button("Add a Microsoft Account…").clicked() {
            self.account_edit = Some(AccountEdit::new(Some(Provider::Microsoft)));
            ui.close();
        }
        if ui.button("Add a CalDAV Account…").clicked() {
            self.account_edit = Some(AccountEdit::new(None));
            ui.close();
        }
        if ui.button("Add a Rivet Cloud Account…").clicked() {
            self.add_cloud_account();
            ui.close();
        }
    }

    /// The toolbar's menu: everything the window does that isn't a button on it.
    pub(super) fn menu(&mut self, ui: &mut egui::Ui) {
        ui.set_min_width(230.0);
        ui.spacing_mut().button_padding = Vec2::new(10.0, 5.0);
        ui.spacing_mut().item_spacing.y = 3.0;
        if ui.add(egui::Button::new("New Event").shortcut_text("N")).clicked() {
            self.new_event(self.day, None);
            ui.close();
        }
        self.add_items(ui);
        ui.separator();
        for (view, label, key) in [(View::Day, "Day", "D"), (View::Week, "Week", "W"), (View::Month, "Month", "M"), (View::Agenda, "Agenda", "A")] {
            if ui.add(egui::Button::new(label).selected(self.s.view == view).shortcut_text(key)).clicked() {
                self.set_view(view);
                ui.close();
            }
        }
        if ui.checkbox(&mut self.s.show_sidebar, "Show Sidebar").changed() {
            self.s.save();
        }
        ui.separator();
        let synced = self.store.calendars.iter().any(|c| c.account.is_some());
        if ui.add_enabled(synced && self.job.is_none(), egui::Button::new("Sync Now")).clicked() {
            self.sync_soon = Some(0.0);
            ui.close();
        }
        if ui.add(egui::Button::new("Preferences…").shortcut_text("Ctrl+,")).clicked() {
            self.open_prefs(Page::General);
            ui.close();
        }
    }

    pub(super) fn prefs_window(&mut self, ctx: &egui::Context) {
        if !self.prefs.open {
            return;
        }
        let px = (16.0 * ctx.pixels_per_point()).round() as u32;
        let icons: Vec<Option<egui::TextureHandle>> = Page::ALL.iter().map(|p| self.icons.texture(ctx, p.icons(), px)).collect();
        let tabs: Vec<prefs::Tab> = Page::ALL.iter().zip(&icons).map(|(p, icon)| prefs::Tab::new(p.label(), icon.as_ref()).about(p.about())).collect();
        let page = self.prefs.page;
        let mut win = std::mem::replace(&mut self.prefs.win, WinState::new(48, Vec2::ZERO));
        let shown = prefs::show(ctx, &mut win, &tabs, Page::ALL.iter().position(|p| *p == page).unwrap_or(0), true, |ui| match page {
            Page::General => self.general_page(ui),
            Page::Accounts => self.accounts_page(ui),
            Page::Cloud => self.cloud_page(ui),
            Page::Keyboard => prefs::card(ui, "Keys", |ui| prefs::keys(ui, "calendar-keys", &KEYS)),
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
        prefs::card(ui, "Look", |ui| {
            ui.checkbox(&mut self.s.follow_desktop_colors, "Follow desktop colors");
            hint(ui, if self.s.follow_desktop_colors { "Your desktop colors are in charge. Turn this off to choose light or dark here." } else { "Light or dark below is used." });
            ui.add_space(6.0);
            ui.add_enabled_ui(!self.s.follow_desktop_colors, |ui| {
                prefs::grid(ui, "calendar-look", |ui| {
                    ui.label("Light or dark");
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut self.s.theme, Mode::Light, "Light");
                        ui.selectable_value(&mut self.s.theme, Mode::Dark, "Dark");
                    });
                    ui.end_row();
                });
            });
        });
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
