//! Preferences: a sidebar of pages (Appearance, Start page, Browsers, Rivet Cloud, Keyboard and
//! About), as in the other apps, with the start page's pieces: running it with the session, the
//! address and how the page behaves, and making it a browser's home page.

use std::sync::mpsc::{Receiver, channel};
use std::time::Instant;

use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::fonts::ui_font;
use rivet_look::theme::{ACCENTS, Mode, paint_tex, r_lg, r_md, r_sm, selected_tile};
use rivet_look::windows::WinState;
use rivet_look::{palette, windows};

use crate::browsers::{self, Browser, Kind};
use crate::gui::BookmarksApp;
use crate::service::{self, State as Run, Status};

/// What Preferences shows about the start page and the browsers, looked at now and then.
#[derive(Default)]
pub struct State {
    pub status: Option<Status>,
    asking: Option<Receiver<Status>>,
    asked: Option<Instant>,
    pub browsers: Vec<Browser>,
    looked: Option<Instant>,
    /// The port as typed.
    port: String,
    /// Turning the start page on or off, or restarting it, on its own thread: what to say after.
    doing: Option<Receiver<Result<String, String>>>,
    /// The Rivet Cloud server this computer is paired with: None until looked at.
    pub server: Option<Option<String>>,
    server_rx: Option<Receiver<Option<String>>>,
    /// Pairing as typed, and the pairing on its thread.
    pair_url: String,
    pair_code: String,
    pair_name: String,
    pairing: Option<Receiver<Result<String, String>>>,
    /// For screenshots: what the last sync said.
    sample_last: Option<Result<String, String>>,
    /// Change Address…, for a server that moved.
    address: rivet_cloud_client::ui::address::Address,
    pair_device: rivet_cloud_client::ui::address::PairCode,
}

impl State {
    /// For screenshots: the start page running, Firefox using it and Chromium open.
    /// RIVET_BOOKMARKS_SERVICE=failed shows a start page left pointing at a build that's gone.
    pub fn sample() -> State {
        let home = std::path::PathBuf::from("/home/you");
        let state = match std::env::var("RIVET_BOOKMARKS_SERVICE").as_deref() {
            Ok("failed") => Run::Failed("It runs /home/you/src/apps/target/debug/rivet-bookmarks, which isn't there any more. Restart it to run the installed program.".into()),
            _ => Run::Running,
        };
        State {
            status: Some(Status { on: true, state, port: crate::store::DEFAULT_PORT }),
            browsers: vec![Browser { name: "Firefox".into(), kind: Kind::Firefox, root: home.join(".mozilla/firefox"), profile: None }, Browser { name: "Chromium".into(), kind: Kind::Chromium, root: home.join(".config/chromium"), profile: None }],
            looked: Some(Instant::now()),
            asked: Some(Instant::now()),
            address: rivet_cloud_client::ui::address::Address::sample().unwrap_or_default(),
            pair_device: rivet_cloud_client::ui::address::PairCode::sample().unwrap_or_default(),
            // RIVET_BOOKMARKS_CLOUD=none shows a computer that isn't paired yet.
            server: Some(match std::env::var("RIVET_BOOKMARKS_CLOUD").as_deref() {
                Ok("none") => None,
                _ => Some("https://cloud.example.org".into()),
            }),
            pair_name: "Latitude".into(),
            sample_last: Some(Ok("Up to date.".into())),
            ..Default::default()
        }
    }

    /// Look for the paired server on a thread, as it's in the keyring.
    fn look_for_server(&mut self, ctx: &egui::Context) {
        if let Some(rx) = &self.server_rx
            && let Ok(s) = rx.try_recv()
        {
            self.server = Some(s);
            self.server_rx = None;
        }
        if self.server.is_none() && self.server_rx.is_none() {
            let (tx, rx) = channel();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let _ = tx.send(rivet_cloud_client::Server::saved().map(|s| s.url));
                ctx.request_repaint();
            });
            self.server_rx = Some(rx);
        }
    }

    /// Look again, at most every two seconds, on a thread for the service.
    fn refresh(&mut self, ctx: &egui::Context, live: bool) {
        if !live {
            return;
        }
        if let Some(rx) = &self.asking
            && let Ok(s) = rx.try_recv()
        {
            self.status = Some(s);
            self.asking = None;
        }
        if self.asking.is_none() && self.asked.is_none_or(|t| t.elapsed().as_secs_f32() > 2.0) {
            self.asked = Some(Instant::now());
            let (tx, rx) = channel();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let _ = tx.send(service::status());
                ctx.request_repaint();
            });
            self.asking = Some(rx);
        }
        if self.looked.is_none_or(|t| t.elapsed().as_secs_f32() > 2.0) {
            self.looked = Some(Instant::now());
            self.browsers = browsers::found(&rivet_xdg::places::home());
        }
        ctx.request_repaint_after(std::time::Duration::from_secs(2));
    }

    fn ask_now(&mut self) {
        self.asked = None;
        self.looked = None;
    }

    /// Run a change to the service off the window's thread; its outcome is said when it's done.
    fn run(&mut self, ctx: &egui::Context, job: impl FnOnce() -> Result<String, String> + Send + 'static) {
        let (tx, rx) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(job());
            ctx.request_repaint();
        });
        self.doing = Some(rx);
    }
}

/// Preferences' pages, down the sidebar.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Page {
    #[default]
    Appearance,
    Start,
    Browsers,
    Cloud,
    Keyboard,
    About,
}

impl Page {
    const ALL: [Page; 6] = [Page::Appearance, Page::Start, Page::Browsers, Page::Cloud, Page::Keyboard, Page::About];

    fn label(self) -> &'static str {
        match self {
            Page::Appearance => "Appearance",
            Page::Start => "Start page",
            Page::Browsers => "Browsers",
            Page::Cloud => "Rivet Cloud",
            Page::Keyboard => "Keyboard",
            Page::About => "About",
        }
    }

    fn icons(self) -> &'static [&'static str] {
        match self {
            Page::Appearance => &["preferences-desktop-appearance-symbolic", "applications-graphics-symbolic"],
            Page::Start => &["go-home-symbolic", "user-home-symbolic"],
            Page::Browsers => &["web-browser-symbolic", "applications-internet-symbolic"],
            Page::Cloud => &["weather-overcast-symbolic", "network-server-symbolic"],
            Page::Keyboard => &["preferences-desktop-keyboard-shortcuts-symbolic", "input-keyboard-symbolic"],
            Page::About => &["help-about-symbolic", "dialog-information-symbolic"],
        }
    }

    /// The page a name picks, for RIVET_BOOKMARKS_PREFS: its label, or start, browsers or cloud.
    pub fn from_name(n: &str) -> Page {
        match n.to_ascii_lowercase().as_str() {
            "start" => Page::Start,
            "cloud" => Page::Cloud,
            n => Page::ALL.into_iter().find(|p| p.label().eq_ignore_ascii_case(n)).unwrap_or_default(),
        }
    }
}

/// The keys, for the Keyboard page.
const KEYS: [(&str, &str); 9] = [
    ("Open the selected bookmark", "Enter"),
    ("Move between bookmarks", "Arrow keys"),
    ("New link", "Ctrl+N"),
    ("Edit the selected link", "F2"),
    ("Remove the selected link", "Delete"),
    ("Search", "Ctrl+F"),
    ("Clear the search", "Esc"),
    ("Quick Open: go to a bookmark", "Ctrl+P"),
    ("Preferences", "Ctrl+,"),
];

/// A group of settings on a card, under its title.
fn card(ui: &mut egui::Ui, title: &str, body: impl FnOnce(&mut egui::Ui)) {
    ui.label(egui::RichText::new(title).strong().size(14.5));
    ui.add_space(4.0);
    egui::Frame::NONE.fill(ui.visuals().faint_bg_color).corner_radius(r_md()).inner_margin(egui::Margin::symmetric(18, 16)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        body(ui);
    });
    ui.add_space(22.0);
}

fn grid(ui: &mut egui::Ui, id: &str, body: impl FnOnce(&mut egui::Ui)) {
    egui::Grid::new(id).num_columns(2).spacing([24.0, 14.0]).min_col_width(120.0).show(ui, body);
}

impl BookmarksApp {
    /// Preferences, laid out like the other apps': a sidebar of pages on the left, the page's
    /// settings on cards on the right.
    pub(crate) fn prefs_window(&mut self, ctx: &egui::Context) {
        if !self.prefs_open {
            return;
        }
        let chrome = windows::Chrome { title: "Preferences".into(), icon: None, close: None, flush: true };
        let px = (16.0 * ctx.pixels_per_point()).round() as u32;
        let tab_icons: Vec<Option<egui::TextureHandle>> = Page::ALL.iter().map(|p| self.icons.texture(ctx, p.icons(), px)).collect();
        if self.app_icon.is_none() {
            let px = (96.0 * ctx.pixels_per_point()) as u32;
            self.app_icon = rivet_look::icons::render_svg(crate::gui::ICON_SVG.as_bytes(), px).map(|img| ctx.load_texture("rivet-bookmarks-icon", img, egui::TextureOptions::LINEAR));
        }
        let page_now = self.prefs_page;
        let mut pick: Option<Page> = None;
        let mut win = std::mem::replace(&mut self.prefs_win, WinState::new(73, Vec2::ZERO));
        let shown = windows::show(ctx, &mut win, &chrome, ctx.content_rect().shrink(6.0), Vec2::new(560.0, 380.0), |ui| {
            let v = ui.visuals().clone();
            let full_h = ui.available_height();
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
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
                            ui.painter().text(Pos2::new(r.left() + 40.0, r.center().y), egui::Align2::LEFT_CENTER, p.label(), ui_font(13.5), fg);
                            if resp.clicked() {
                                pick = Some(*p);
                            }
                        }
                    });
                });
                ui.vertical(|ui| {
                    egui::ScrollArea::vertical().id_salt(("bookmarks-prefs", page_now as u8)).auto_shrink([false, false]).show(ui, |ui| {
                        egui::Frame::NONE.inner_margin(egui::Margin { left: 26, right: 22, top: 18, bottom: 22 }).show(ui, |ui| {
                            ui.set_width(ui.available_width().max(360.0));
                            ui.spacing_mut().item_spacing = Vec2::new(10.0, 8.0);
                            ui.spacing_mut().button_padding = Vec2::new(10.0, 4.0);
                            if page_now != Page::About {
                                ui.label(egui::RichText::new(page_now.label()).size(20.0).strong());
                                ui.add_space(14.0);
                            }
                            self.prefs_page(ui, ctx, page_now);
                        });
                    });
                });
            });
        });
        self.prefs_win = win;
        if let Some(p) = pick {
            self.prefs_page = p;
        }
        if !shown.open || (ctx.input(|i| i.key_pressed(egui::Key::Escape)) && ctx.memory(|m| m.focused().is_none())) {
            self.prefs_open = false;
        }
    }

    fn prefs_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, page: Page) {
        let live = self.live();
        self.ps.refresh(ctx, live);
        if live {
            self.ps.look_for_server(ctx);
        }
        if let Some(rx) = &self.ps.doing
            && let Ok(r) = rx.try_recv()
        {
            self.ps.doing = None;
            match r {
                Ok(t) => self.say(t, false),
                Err(e) => self.say(e, true),
            }
            self.ps.ask_now();
        }
        match page {
            Page::Appearance => self.appearance_page(ui),
            Page::Start => self.start_page(ui),
            Page::Browsers => self.browsers_page(ui),
            Page::Cloud => card(ui, "Pairing and sync", |ui| self.cloud_prefs(ui, ctx)),
            Page::Keyboard => card(ui, "Keys", |ui| {
                grid(ui, "bookmarks-keys", |ui| {
                    for (what, k) in KEYS {
                        ui.label(what);
                        egui::Frame::NONE.fill(ui.visuals().extreme_bg_color).corner_radius(rivet_look::theme::r_xs()).inner_margin(egui::Margin::symmetric(8, 2)).show(ui, |ui| {
                            ui.label(egui::RichText::new(k).monospace());
                        });
                        ui.end_row();
                    }
                });
            }),
            Page::About => {
                let weak = ui.visuals().weak_text_color();
                ui.vertical_centered(|ui| {
                    ui.add_space(24.0);
                    if let Some(t) = &self.app_icon {
                        ui.add(egui::Image::from_texture(t).fit_to_exact_size(Vec2::splat(96.0)));
                    }
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("Rivet Bookmarks").size(22.0).strong());
                    ui.label(egui::RichText::new(format!("Version {}", env!("CARGO_PKG_VERSION"))).color(weak));
                    ui.add_space(14.0);
                    ui.label("Bookmarks in groups in a plain file, and a start page drawn from them.");
                    ui.label(egui::RichText::new("No GTK or Qt.").color(weak));
                    ui.add_space(14.0);
                    ui.hyperlink_to("Source code", "https://github.com/rivetsoft/apps");
                });
            }
        }
    }

    fn appearance_page(&mut self, ui: &mut egui::Ui) {
        let before = self.s.clone();
        let weak = ui.visuals().weak_text_color();
        card(ui, "Style", |ui| {
            rivet_look::style::choice(ui, &mut self.s.style);
        });
        let pal = self.look.palette().cloned();
        card(ui, "Desktop colors", |ui| {
            ui.checkbox(&mut self.s.follow_desktop_colors, "Follow desktop colors");
            match (&pal, palette::follows(pal.as_ref(), self.s.follow_desktop_colors)) {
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
                (None, true) => Self::hint(ui, "No desktop color file was found, so Light or dark and Accent below are used."),
                _ => Self::hint(ui, "Light or dark and Accent below are used."),
            }
        });
        let manual = palette::shown(pal.as_ref(), self.s.follow_desktop_colors).is_none();
        card(ui, "Colors", |ui| {
            grid(ui, "bookmarks-look", |ui| {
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
                Self::hint(ui, "Your desktop colors are in charge. Turn off Follow desktop colors to choose light or dark and an accent here.");
            }
        });
        if self.s != before {
            self.save_settings();
        }
    }

    fn start_page(&mut self, ui: &mut egui::Ui) {
        let live = self.live();
        let weak = ui.visuals().weak_text_color();
        let addr = self.s.address();
        let busy = self.ps.doing.is_some();
        let status = self.ps.status.clone();
        card(ui, "Running", |ui| {
            let (line, color) = match &status {
                _ if busy => ("Working…".to_string(), weak),
                None => ("Looking…".into(), weak),
                Some(s) => (
                    s.describe(),
                    match s.state {
                        Run::Failed(_) => ui.visuals().error_fg_color,
                        Run::Running | Run::ByHand => ui.visuals().text_color(),
                        _ => weak,
                    },
                ),
            };
            ui.add(egui::Label::new(egui::RichText::new(line).color(color)).wrap());
            let mut on = status.as_ref().is_some_and(|s| s.on);
            ui.horizontal(|ui| {
                ui.add_enabled_ui(!busy, |ui| {
                    if ui.checkbox(&mut on, "Run the start page whenever you're logged in").changed() && live {
                        let addr = addr.clone();
                        self.ps.run(ui.ctx(), move || if on { service::install().map(|_| format!("The start page is running at {addr}")) } else { service::remove().map(|_| "The start page stopped.".into()) });
                    }
                    if on && ui.button("Restart").on_hover_text("Stop the start page and start it again").clicked() && live {
                        let addr = addr.clone();
                        self.ps.run(ui.ctx(), move || service::start().map(|_| format!("The start page is running at {addr}")));
                    }
                });
            });
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(&addr).monospace());
                if ui.small_button("Copy").clicked() {
                    ui.ctx().copy_text(addr.clone());
                    self.say("Copied the start page's address.", false);
                }
                if ui.small_button("Open").clicked()
                    && let Err(e) = crate::open_link(&addr)
                {
                    self.say(e, true);
                }
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label("Port");
                if self.ps.port.is_empty() {
                    self.ps.port = self.s.port.to_string();
                }
                let field = ui.add(egui::TextEdit::singleline(&mut self.ps.port).desired_width(70.0)).accessible_name("Port");
                if field.lost_focus() {
                    match self.ps.port.trim().parse::<u16>() {
                        Ok(p) if p >= 1024 => {
                            if p != self.s.port {
                                self.s.port = p;
                                self.save_settings();
                                if live && status.as_ref().is_some_and(|s| s.on) {
                                    self.ps.run(ui.ctx(), || service::install().map(|_| "The start page moved to its new port.".into()));
                                }
                                // Browsers using the start page get the new address; an open
                                // Chromium can't be changed, and says so.
                                if live {
                                    let addr = self.s.address();
                                    for b in self.ps.browsers.clone().iter().filter(|b| b.is_on()) {
                                        if let Err(e) = b.turn_on(&addr) {
                                            self.say(e, true);
                                        }
                                    }
                                }
                                self.ps.ask_now();
                            }
                        }
                        _ => {
                            self.ps.port = self.s.port.to_string();
                            self.say("Choose a port from 1024 to 65535.", true);
                        }
                    }
                }
            });
            Self::hint(ui, "Change it only if another program uses 7718.");
        });
        card(ui, "The page", |ui| {
            grid(ui, "bookmarks-page", |ui| {
                ui.label("Title");
                if ui.add(egui::TextEdit::singleline(&mut self.s.title).desired_width(f32::INFINITY)).accessible_name("Title").lost_focus() {
                    self.save_settings();
                }
                ui.end_row();
                ui.label("Web search");
                let mut search = self.s.search.clone();
                if ui.add(egui::TextEdit::singleline(&mut search).desired_width(f32::INFINITY)).accessible_name("Web search").changed() && search.contains("%s") {
                    self.s.search = search;
                    self.save_settings();
                }
                ui.end_row();
                ui.label("");
                Self::hint(ui, "The address a search goes to, with %s where the words go.");
                ui.end_row();
                ui.label("Background");
                ui.vertical(|ui| {
                    let shown = if self.s.wallpaper.trim().is_empty() { "Rivet Shell's wallpaper, when there is one".to_string() } else { std::path::Path::new(self.s.wallpaper.trim()).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| self.s.wallpaper.clone()) };
                    ui.label(egui::RichText::new(shown).color(weak));
                    ui.horizontal(|ui| {
                        if ui.button("Choose Picture…").clicked() {
                            self.chooser.ask(crate::gui::Pick::Wallpaper, rivet_xdg::portal::Ask::open("Choose a Background").filter(rivet_xdg::portal::Filter::pictures()));
                        }
                        if !self.s.wallpaper.trim().is_empty() && ui.button("Use Rivet Shell's").clicked() {
                            self.s.wallpaper.clear();
                            self.save_settings();
                        }
                    });
                });
                ui.end_row();
            });
            ui.add_space(6.0);
            if ui.checkbox(&mut self.s.new_tab, "Open links in a new tab").changed() {
                self.save_settings();
            }
            if ui.checkbox(&mut self.s.favorites_first, "Show only favorites at first").changed() {
                self.save_settings();
            }
        });
    }

    fn browsers_page(&mut self, ui: &mut egui::Ui) {
        let live = self.live();
        let weak = ui.visuals().weak_text_color();
        let addr = self.s.address();
        let found = self.ps.browsers.clone();
        let mut changed = false;
        card(ui, "Home page", |ui| {
            Self::hint(ui, "Close a browser before turning this off. An open browser puts the start page back when it quits.");
            ui.add_space(2.0);
            if found.is_empty() {
                ui.label(egui::RichText::new("No browser found here.").color(weak));
            }
            for b in &found {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(&b.name).font(ui_font(13.5)));
                    let running = live && b.running();
                    let on = if live { b.is_on() } else { b.kind == Kind::Firefox };
                    let (state, can) = match (&b.profile, on) {
                        (None, _) if live => ("Open it once, then come back".to_string(), false),
                        (_, true) => ("Uses the start page".into(), true),
                        _ => (String::new(), true),
                    };
                    ui.label(egui::RichText::new(state).color(weak));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if !can {
                            return;
                        }
                        let blocked = running && (on || b.kind == Kind::Chromium);
                        let label = if on { "Stop Using" } else { "Use as Home Page" };
                        let tip = if blocked {
                            format!("Close {} first", b.name)
                        } else if !on && b.kind == Kind::Firefox && running {
                            format!("{} takes it up when it starts again", b.name)
                        } else {
                            String::new()
                        };
                        let resp = ui.add_enabled(!blocked, egui::Button::new(label));
                        let resp = if tip.is_empty() { resp } else { resp.on_hover_text(&tip).on_disabled_hover_text(&tip) };
                        if resp.clicked() && live {
                            let r = if on { b.turn_off() } else { b.turn_on(&addr) };
                            match r {
                                Ok(()) if on => self.say(format!("{} no longer opens the start page.", b.name), false),
                                Ok(()) if running => self.say(format!("{} opens the start page from its next start.", b.name), false),
                                Ok(()) => self.say(format!("{} opens the start page now.", b.name), false),
                                Err(e) => self.say(e, true),
                            }
                            changed = true;
                        }
                        if running {
                            ui.label(egui::RichText::new("Running").color(weak).small());
                        }
                    });
                });
            }
            ui.add_space(4.0);
            Self::hint(ui, &format!("Another browser: in its settings, set the home page to {addr}"));
        });
        if changed {
            self.ps.ask_now();
        }
    }

    /// Rivet Cloud: pairing this computer, and the switch that syncs the bookmarks.
    fn cloud_prefs(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let live = self.live();
        let weak = ui.visuals().weak_text_color();
        if let Some(rx) = &self.ps.pairing
            && let Ok(r) = rx.try_recv()
        {
            self.ps.pairing = None;
            match r {
                Ok(url) => {
                    self.ps.server = Some(Some(url.clone()));
                    self.ps.pair_code.clear();
                    self.say(format!("Paired with {url}."), false);
                }
                Err(e) => self.say(e, true),
            }
        }
        let Some(server) = self.ps.server.clone() else {
            ui.label(egui::RichText::new("Looking…").color(weak));
            return;
        };
        let Some(url) = server else {
            let pairing = self.ps.pairing.is_some();
            if self.ps.pair_name.is_empty() {
                self.ps.pair_name = std::fs::read_to_string("/etc/hostname").map(|h| h.trim().to_string()).unwrap_or_default();
            }
            ui.add_enabled_ui(!pairing, |ui| {
                egui::Grid::new("cloud-pair").num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
                    ui.label("Server");
                    ui.add(egui::TextEdit::singleline(&mut self.ps.pair_url).hint_text("cloud.example.com").desired_width(260.0)).accessible_name("Server");
                    ui.end_row();
                    ui.label("Pairing code");
                    ui.add(egui::TextEdit::singleline(&mut self.ps.pair_code).hint_text("000 000").desired_width(260.0)).accessible_name("Pairing code");
                    ui.end_row();
                    ui.label("This computer");
                    ui.add(egui::TextEdit::singleline(&mut self.ps.pair_name).desired_width(260.0)).accessible_name("This computer");
                    ui.end_row();
                });
            });
            Self::hint(ui, "To sync your bookmarks, pair this computer: on a device that's paired, open the server's page and choose Pair a Device, then Computer, for a code.");
            let ready = !self.ps.pair_url.trim().is_empty() && !self.ps.pair_code.trim().is_empty() && !self.ps.pair_name.trim().is_empty();
            if ui.add_enabled(ready && !pairing, egui::Button::new(if pairing { "Pairing…" } else { "Pair" })).clicked() && live {
                let (u, c, n) = (self.ps.pair_url.clone(), self.ps.pair_code.clone(), self.ps.pair_name.clone());
                let (tx, rx) = channel();
                let ctx = ctx.clone();
                std::thread::spawn(move || {
                    let _ = tx.send(rivet_cloud_client::Server::pair(&u, &c, &n).map(|s| s.url));
                    ctx.request_repaint();
                });
                self.ps.pairing = Some(rx);
            }
            return;
        };
        ui.label(egui::RichText::new(format!("Paired with {url}")).color(weak));
        match self.ps.address.show(ui, &url) {
            Some(rivet_cloud_client::ui::address::Change::Server(new)) => self.ps.server = Some(Some(new)),
            Some(rivet_cloud_client::ui::address::Change::Forgotten) => self.ps.server = Some(None),
            None => {}
        }
        self.ps.pair_device.show(ui, &url);
        if ui.checkbox(&mut self.s.sync, "Sync bookmarks").changed() {
            if live && let Err(e) = rivet_cloud_client::apps::set(rivet_cloud_client::apps::BOOKMARKS.id, self.s.sync) {
                self.say(e, true);
            }
            self.save_settings();
            if self.s.sync {
                if let Some(s) = &self.syncer {
                    s.kick();
                }
            } else {
                self.say("Sync is off. Your bookmarks stay here, and the server keeps its copy.", false);
            }
        }
        Self::hint(ui, &format!("Keeps your bookmarks the same on every paired device, and shows them as a start page at {url}/start."));
        if !self.s.sync {
            return;
        }
        ui.add_space(6.0);
        rivet_cloud_client::ui::ai::app_switch(ui, &self.ai, "bookmarks");
        ui.add_space(6.0);
        let last = match &self.syncer {
            Some(s) => s.last.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|(at, r)| (Some(*at), r.clone())),
            None => self.ps.sample_last.clone().map(|r| (None, r)),
        };
        ui.horizontal(|ui| {
            let (line, color) = match &last {
                None => ("Syncing…".to_string(), weak),
                Some((at, Ok(t))) => (format!("Synced {}. {t}", at.map_or_else(|| "just now".into(), |at| rivet_cloud_client::status::ago(at, std::time::SystemTime::now()))), weak),
                Some((_, Err(e))) => (e.clone(), ui.visuals().error_fg_color),
            };
            ui.add(egui::Label::new(egui::RichText::new(line).color(color)).wrap());
            if ui.small_button("Sync Now").clicked()
                && let Some(s) = &self.syncer
            {
                s.kick();
            }
        });
    }

    /// The ☰ menu's start page item.
    pub(crate) fn menu_extra(&mut self, ui: &mut egui::Ui) {
        if ui.button("Open the Start Page").clicked() {
            if let Err(e) = crate::open_link(&self.s.address()) {
                self.say(e, true);
            }
            ui.close();
        }
    }
}
