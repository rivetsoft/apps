//! Get Plugins, the Plugins page's second tab: the plugins in the list for this app (the
//! marketplace index, [crate::store]), each with what it may see and change, and Install or
//! Update. The list is read and a plugin installed on a thread of their own, so a frame never
//! waits; what's installed stays off until it's turned on under Installed.

use std::sync::{Arc, Mutex, MutexGuard};

use rivet_i18n::t;

use crate::host::Host;
use crate::manifest::Permission;
use crate::store::{self, Listing, Store};

/// Which half of the Plugins page shows.
#[derive(Clone, Copy, PartialEq, Default)]
pub(super) enum Tab {
    #[default]
    Installed,
    Get,
}

/// How a listing stands on this computer.
#[derive(Clone, PartialEq)]
enum Have {
    No,
    /// Installed, at the version the list has, or somewhere the list doesn't update.
    Installed,
    /// Installed from the list at another version.
    Older,
}

/// What Get Plugins knows, kept between frames and shared with its threads.
#[derive(Default)]
pub(super) struct Get {
    pub tab: Tab,
    /// The list for this app, once read; None while it is being.
    list: Option<Result<Vec<Listing>, String>>,
    asked: bool,
    /// The plugin being installed.
    busy: Option<String>,
    /// The last install that failed: the plugin's id and why.
    failed: Option<(String, String)>,
    /// What was installed since the list was read, as (id, version), until the app's own look
    /// at its folders finds it.
    done: Vec<(String, String)>,
    /// For a screenshot: how each sample listing stands.
    sample: Vec<(String, Have)>,
    /// The listings' covers.
    covers: super::cover::Covers,
}

pub(super) type Shared = Arc<Mutex<Get>>;

pub(super) fn lock(shared: &Shared) -> MutexGuard<'_, Get> {
    shared.lock().unwrap_or_else(|e| e.into_inner())
}

/// The page's state, made the first time it's drawn. A screenshot's host gets the sample list
/// and never reads the network; `RIVET_PLUGINS_TAB=get` opens it on Get Plugins.
pub(super) fn state(ctx: &egui::Context, host: &Host) -> Shared {
    let id = egui::Id::unique("rivet-ext-get-plugins");
    if let Some(s) = ctx.data(|d| d.get_temp::<Shared>(id)) {
        return s;
    }
    let mut get = Get::default();
    // A screenshot shows the sample list, unless it's given a list to read (RIVET_PLUGINS_REGISTRY).
    if host.is_sample() && std::env::var_os(Store::apps().env).is_none() {
        get.asked = true;
        get.list = Some(Ok(for_app(store::sample(), host.app())));
        get.sample = vec![("link-check".into(), Have::Older), ("word-goal".into(), Have::Installed)];
    }
    if host.is_sample() && std::env::var("RIVET_PLUGINS_TAB").as_deref() == Ok("get") {
        get.tab = Tab::Get;
    }
    let s = Arc::new(Mutex::new(get));
    ctx.data_mut(|d| d.insert_temp(id, s.clone()));
    s
}

/// The listings with something for this app.
fn for_app(list: Vec<Listing>, app: &str) -> Vec<Listing> {
    list.into_iter().filter(|l| l.apps.iter().any(|a| a == app)).collect()
}

fn fetch(shared: &Shared, ctx: &egui::Context, host: &Host) {
    let (shared, ctx, app, version) = (shared.clone(), ctx.clone(), host.app().to_string(), host.version().to_string());
    std::thread::spawn(move || {
        let list = Store::apps().fetch(&[(app.as_str(), version.as_str())]).map(|l| for_app(l, &app));
        lock(&shared).list = Some(list);
        ctx.request_repaint();
    });
}

fn install(shared: &Shared, ctx: &egui::Context, l: Listing) {
    let (shared, ctx) = (shared.clone(), ctx.clone());
    std::thread::spawn(move || {
        let did = Store::apps().install(&l, &store::check_app_plugin);
        let mut g = lock(&shared);
        g.busy = None;
        match did {
            Ok(_) => g.done.push((l.id.clone(), l.version.clone())),
            Err(why) => g.failed = Some((l.id.clone(), why)),
        }
        drop(g);
        ctx.request_repaint();
    });
}

/// The tags for what a plugin may see and change, the same on both tabs.
pub(super) fn permission_tags(ui: &mut egui::Ui, can: impl Fn(Permission) -> bool) {
    let status = rivet_look::theme::status(ui.ctx());
    if can(Permission::Write) {
        rivet_look::widgets::tag(ui, t!("tag-changes"), status.warning);
    } else if can(Permission::Read) {
        rivet_look::widgets::tag(ui, t!("tag-reads"), status.info);
    }
    if can(Permission::Network) {
        rivet_look::widgets::tag(ui, t!("tag-network"), status.warning);
    }
}

/// The Get Plugins tab. `app` is the app's name, `Rivet Notes`.
pub(super) fn show(ui: &mut egui::Ui, host: &Host, app: &str, shared: &Shared) {
    let weak = ui.visuals().weak_text_color();
    let status = rivet_look::theme::status(ui.ctx());
    let mut g = lock(shared);
    if !g.asked {
        g.asked = true;
        fetch(shared, ui.ctx(), host);
    }
    let store = Store::apps();
    let have = |g: &Get, l: &Listing| -> Have {
        if let Some((_, h)) = g.sample.iter().find(|(id, _)| *id == l.id) {
            return h.clone();
        }
        if g.done.iter().any(|(id, v)| *id == l.id && *v == l.version) {
            return Have::Installed;
        }
        match host.plugins().iter().find(|p| p.manifest.id == l.id) {
            Some(p) if store.removable(&p.manifest.dir) && p.manifest.version != l.version => Have::Older,
            Some(_) => Have::Installed,
            None => Have::No,
        }
    };
    let mut want: Option<Listing> = None;
    let mut again = false;
    if let Some(Ok(list)) = &g.list {
        let store = Store::apps();
        g.covers.load(ui.ctx(), list, move |l| store.cover(l));
    }
    let covers = g.covers.clone();
    // The cover beside each listing, smaller on a narrow page.
    let cover_w = (ui.available_width() * 0.22).clamp(96.0, 168.0);
    rivet_look::prefs::card(ui, &t!("get-for", app = app), |ui| match &g.list {
        None => {
            ui.horizontal(|ui| {
                rivet_look::widgets::spinner(ui);
                ui.label(egui::RichText::new(t!("getting-list")).color(weak));
            });
        }
        Some(Err(why)) => {
            ui.label(why);
            ui.add_space(6.0);
            again = ui.button(t!("try-again")).clicked();
        }
        Some(Ok(list)) if list.is_empty() => {
            ui.label(egui::RichText::new(t!("none-listed", app = app)).color(weak));
        }
        Some(Ok(list)) => {
            for (i, l) in list.iter().enumerate() {
                if i > 0 {
                    ui.add_space(14.0);
                }
                ui.horizontal(|ui| {
                    covers.show(ui, l, cover_w);
                    ui.add_space(12.0);
                    // Started at no height, so the tags and buttons keep their own and don't stretch to the cover's.
                    ui.allocate_ui_with_layout(egui::Vec2::new(ui.available_width(), 0.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let free = g.busy.is_none();
                        if g.busy.as_deref() == Some(l.id.as_str()) {
                            ui.add_enabled(false, egui::Button::new(t!("installing")));
                        } else {
                            match have(&g, l) {
                                Have::Installed => {
                                    ui.label(egui::RichText::new(t!("is-installed")).color(weak));
                                }
                                Have::Older => {
                                    if ui.add_enabled(free, egui::Button::new(t!("update-to", version = l.version.as_str()))).clicked() {
                                        want = Some(l.clone());
                                    }
                                }
                                Have::No => {
                                    if ui.add_enabled(free, rivet_look::widgets::primary(ui, egui::Button::new(t!("install")))).clicked() {
                                        want = Some(l.clone());
                                    }
                                }
                            }
                        }
                        ui.add_space(8.0);
                        permission_tags(ui, |p| l.permissions.contains(&p));
                        if l.official {
                            rivet_look::widgets::tag(ui, t!("tag-official"), status.success);
                        }
                        ui.add_space(12.0);
                        ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                            ui.add(egui::Label::new(egui::RichText::new(&l.name).color(ui.visuals().strong_text_color())).selectable(false).wrap());
                            if !l.description.is_empty() {
                                ui.add(egui::Label::new(egui::RichText::new(&l.description).small().color(weak)).selectable(false).wrap());
                            }
                            let others: Vec<String> = l.apps.iter().filter(|a| a.as_str() != host.app()).map(|a| store::app_name(a)).collect();
                            let mut by = t!("get-by", version = l.version.as_str(), author = l.author.as_str()).to_string();
                            if !others.is_empty() {
                                by = format!("{by} · {}", t!("get-also-for", apps = others.join(", ")));
                            }
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing.x = 8.0;
                                ui.add(egui::Label::new(egui::RichText::new(by).small().color(weak)).selectable(false));
                                if !l.homepage.is_empty() {
                                    ui.hyperlink_to(egui::RichText::new(t!("get-source")).small(), &l.homepage);
                                }
                            });
                            if let Some((_, why)) = g.failed.as_ref().filter(|(id, _)| *id == l.id) {
                                ui.add(egui::Label::new(egui::RichText::new(t!("couldnt-install", name = l.name.as_str(), why = why.as_str())).small().color(status.danger)).wrap());
                            }
                        });
                    });
                });
            }
        }
    });
    ui.label(egui::RichText::new(t!("get-foot")).small().color(weak));
    if again {
        g.list = None;
        g.failed = None;
        g.covers.clear();
        fetch(shared, ui.ctx(), host);
    }
    if let Some(l) = want {
        g.busy = Some(l.id.clone());
        g.failed = None;
        install(shared, ui.ctx(), l);
    }
}
