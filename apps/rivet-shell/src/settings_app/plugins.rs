//! The Plugins page: the plugins installed (turn one on, put its item on a panel), and hooks:
//! the person's own commands for the shell's events.

use eframe::egui::{self, Align2, Sense, Stroke, Vec2};
use rivet_i18n::t;
use rivet_look::palette::mix;
use rivet_look::theme::{r_md, r_sm};

use std::sync::mpsc::{Receiver, TryRecvError, channel};

use super::{SettingsApp, hint, section};
use crate::config::Settings;
use crate::plugin_store::{self, Listing, Revocation};
use crate::plugins::{EVENTS, MOVED, Manifest, SettingKind, forget_found, found_cached, user_dir};

/// The list (or why it didn't come), and the releases taken back as last read.
type Fetched = (Result<Vec<Listing>, String>, Vec<Revocation>);

/// The list of plugins other people have shared, and the one install or removal under way.
#[derive(Default)]
pub(super) struct Store {
    /// The list, once it has come (or why it didn't).
    list: Option<Result<Vec<Listing>, String>>,
    /// The releases taken back, as last read (with the list).
    revoked: Vec<Revocation>,
    coming: Option<Receiver<Fetched>>,
    /// The plugin being installed, updated or removed, and how it went (what to say).
    job: Option<(String, Receiver<Result<String, String>>)>,
    /// How the last one went, and whether that's an error.
    said: Option<(String, bool)>,
    /// The plugin Remove was clicked on, until it's confirmed or kept.
    removing: Option<String>,
    /// The installed plugins whose own settings are folded open on the Plugins page.
    unfolded: Vec<String>,
    /// The Get Plugins window: whether it's open, where it is, and which plugins it lists.
    pub(super) open: bool,
    win: Option<rivet_look::windows::WinState>,
    show: Show,
    /// The listings' covers, read as the window shows them.
    covers: rivet_ext::ui::cover::Covers,
}

/// Which plugins the Get Plugins window lists.
#[derive(Clone, Copy, PartialEq, Default)]
enum Show {
    #[default]
    All,
    /// Rivetsoft's: the one that comes with the shell, and the official ones in the list.
    Official,
    /// The ones other people have shared.
    ThirdParty,
}

impl Store {
    pub(super) fn asking(removing: Option<String>) -> Store {
        // Checks: RIVET_SHELL_PLUGIN_STORE=all|official|third-party opens the Get Plugins window on that choice.
        let show = std::env::var("RIVET_SHELL_PLUGIN_STORE").ok().filter(|_| std::env::args().any(|a| a == "--screenshot"));
        // Checks: RIVET_SHELL_PLUGIN_OPEN=notes,color folds those plugins' settings open.
        let unfolded = std::env::var("RIVET_SHELL_PLUGIN_OPEN").ok().filter(|_| std::env::args().any(|a| a == "--screenshot"));
        Store {
            removing,
            unfolded: unfolded.map(|l| l.split(',').map(String::from).collect()).unwrap_or_default(),
            open: show.is_some(),
            show: match show.as_deref() {
                Some("official") => Show::Official,
                Some("third-party") => Show::ThirdParty,
                _ => Show::All,
            },
            ..Default::default()
        }
    }
}

/// Is this installed plugin one of Rivetsoft's: one that comes with the shell, or installed from
/// an official listing (before the list has come, one of the official plugins that moved to it).
fn is_official(m: &Manifest, list: Option<&[Listing]>) -> bool {
    m.official
        || match list {
            Some(list) => list.iter().any(|l| l.id == m.id && l.official),
            None => plugin_store::removable(m) && MOVED.contains(&m.id.as_str()),
        }
}

/// Turn a plugin off: out of the list of those on, and its item off every panel.
fn turn_off(s: &mut Settings, id: &str) {
    s.turn_off_plugin(id);
}

/// A plugin just turned on whose `plugin.conf` says where its item goes (`place=start` or
/// `end`): on the first panel there, unless a panel has it already.
pub(crate) fn place(s: &mut Settings, m: &crate::plugins::Manifest) {
    let item = format!("plugin:{}", m.id);
    if s.panels.iter().any(|p| p.has(&item)) || s.panels.is_empty() {
        return;
    }
    match m.place.as_str() {
        "start" => s.panels[0].zones[0].insert(0, item),
        "end" => s.panels[0].zones[2].push(item),
        _ => {}
    }
}

impl SettingsApp {
    /// The list and the job, as far as they've come.
    fn store_tick(&mut self, ui: &egui::Ui) {
        let st = &mut self.store;
        if st.list.is_none() && st.coming.is_none() {
            if self.shot.is_some() {
                // Checks: sample listings, or the file in RIVET_SHELL_REGISTRY.
                st.list = Some(if std::env::var_os("RIVET_SHELL_REGISTRY").is_some() { plugin_store::fetch() } else { Ok(plugin_store::sample()) });
                st.revoked = plugin_store::revoked();
            } else {
                let (tx, rx) = channel();
                std::thread::spawn(move || {
                    let list = plugin_store::fetch();
                    tx.send((list, plugin_store::revoked()))
                });
                st.coming = Some(rx);
            }
        }
        let wait = || ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
        match st.coming.as_ref().map(|rx| rx.try_recv()) {
            Some(Ok((list, revoked))) => (st.list, st.revoked, st.coming) = (Some(list), revoked, None),
            Some(Err(TryRecvError::Empty)) => wait(),
            Some(Err(_)) => (st.list, st.coming) = (Some(Err(t!("set-plugins-couldnt-get-the-plugin-list").into())), None),
            None => {}
        }
        match st.job.as_ref().map(|(_, rx)| rx.try_recv()) {
            Some(Ok(end)) => {
                st.said = Some(match end {
                    Ok(m) => (m, false),
                    Err(e) => (e, true),
                });
                st.job = None;
                forget_found();
                // The shell, if it's running, starts or stops the plugin.
                let _ = crate::ipc::send("changed");
            }
            Some(Err(TryRecvError::Empty)) => wait(),
            Some(Err(_)) => st.job = None,
            None => {}
        }
    }

    /// The Get Plugins window: every plugin there is, the shell's own and the ones other people
    /// have shared, with a switch between the two.
    pub(super) fn plugin_overlay(&mut self, ctx: &egui::Context) {
        if !self.store.open {
            return;
        }
        let area = ctx.content_rect().shrink(18.0);
        // The page behind steps back while the window is up.
        ctx.layer_painter(egui::LayerId::background()).rect_filled(ctx.content_rect(), egui::CornerRadius::ZERO, egui::Color32::from_black_alpha(110));
        let chrome = rivet_look::windows::Chrome { title: t!("set-plugins-get-plugins").into(), icon: None, close: None, flush: false };
        let found = found_cached();
        let busy = self.store.job.as_ref().map(|(id, _)| id.clone());
        let danger = rivet_look::theme::status(ctx).danger;
        let (mut install, mut turn_on, mut retry) = (None::<Listing>, None::<String>, false);
        let mut win = self.store.win.take().unwrap_or_else(|| rivet_look::windows::WinState::new(71, Vec2::new(620.0, 520.0)));
        let (st, s) = (&mut self.store, &self.s);
        if let Some(Ok(list)) = &st.list {
            st.covers.load(ctx, list, plugin_store::cover);
        }
        let covers = st.covers.clone();
        let shown = rivet_look::windows::show(ctx, &mut win, &chrome, area, Vec2::new(460.0, 320.0), |ui| {
            let v = ui.visuals().clone();
            let accent = v.selection.bg_fill;
            super::on_card(ui.visuals_mut(), v.window_fill);
            super::panel_editor::segmented(ui, &mut st.show, &[(Show::All, t!("set-plugins-all")), (Show::Official, t!("set-plugins-official")), (Show::ThirdParty, t!("set-plugins-third-party"))]);
            ui.add_space(8.0);
            if let Some((text, bad)) = &st.said {
                ui.label(egui::RichText::new(text).color(if *bad { danger } else { v.text_color() }));
                ui.add_space(4.0);
            }
            // The shell's own first, then the shared ones by name.
            let own: Vec<_> = found.iter().filter(|m| m.official && st.show != Show::ThirdParty).collect();
            let shared: Vec<&Listing> = match &st.list {
                // An app's plugin is offered only where its app is installed (or it already is).
                Some(Ok(list)) => list.iter().filter(|l| !own.iter().any(|m| m.id == l.id) && st.show != if l.official { Show::ThirdParty } else { Show::Official }).filter(|l| l.requires.as_ref().is_none_or(|r| r.here()) || found.iter().any(|m| m.id == l.id)).collect(),
                _ => Vec::new(),
            };
            egui::ScrollArea::vertical().auto_shrink([false, false]).max_height(ui.available_height() - 26.0).show(ui, |ui| {
                // The cover at the card's start: a listing's own, or (for one that comes with the shell) its first letter on a tile.
                let cover_w = (ui.available_width() * 0.2).clamp(88.0, 128.0);
                let card = |ui: &mut egui::Ui, listing: &Listing, official: bool, author: &str, version: &str, buttons: &mut dyn FnMut(&mut egui::Ui)| {
                    let (name, description) = (listing.name.as_str(), listing.description.as_str());
                    egui::Frame::NONE.fill(v.faint_bg_color).corner_radius(r_md()).inner_margin(egui::Margin::symmetric(12, 10)).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            // The buttons keep the width they took last frame, so the text wraps before them.
                            let buttons_id = egui::Id::unique(("shell-store-buttons", name));
                            let buttons_w: f32 = ui.data(|d| d.get_temp(buttons_id)).unwrap_or(190.0);
                            covers.show(ui, listing, cover_w);
                            ui.add_space(10.0);
                            let text_w = (ui.available_width() - buttons_w - 12.0).max(160.0);
                            ui.vertical(|ui| {
                                ui.set_width(text_w);
                                ui.spacing_mut().item_spacing.y = 2.0;
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new(name).strong());
                                    let (text, col) = if official { (t!("set-plugins-official"), accent) } else { (t!("set-plugins-third-party-2"), v.weak_text_color()) };
                                    let g = ui.painter().layout_no_wrap(text.to_string(), rivet_look::fonts::ui_font(11.0), col);
                                    let (r, _) = ui.allocate_exact_size(g.size() + Vec2::new(14.0, 6.0), Sense::hover());
                                    ui.painter().rect_stroke(r, r_sm(), Stroke::new(1.0, mix(v.faint_bg_color, col, 0.6)), egui::StrokeKind::Inside);
                                    ui.painter().text(r.center(), Align2::CENTER_CENTER, text, rivet_look::fonts::ui_font(11.0), col);
                                });
                                if !description.is_empty() {
                                    ui.add(egui::Label::new(egui::RichText::new(description).size(12.5 * rivet_look::fonts::scale())).wrap());
                                }
                                let mut by = Vec::new();
                                if !author.is_empty() {
                                    by.push(t!("set-plugins-by", author = author.to_string()));
                                }
                                if !version.is_empty() {
                                    by.push(t!("set-plugins-version", version = version.to_string()));
                                }
                                hint(ui, &by.join(" · "));
                            });
                            let used = ui
                                .with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    buttons(ui);
                                    ui.min_rect().width()
                                })
                                .inner;
                            if used.is_finite() && (used - buttons_w).abs() > 0.5 {
                                ui.data_mut(|d| d.insert_temp(buttons_id, used.max(0.0)));
                                ui.ctx().request_repaint();
                            }
                        });
                    });
                    ui.add_space(4.0);
                };
                let state = |ui: &mut egui::Ui, text: &str| {
                    ui.label(egui::RichText::new(text).color(v.weak_text_color()).size(12.0 * rivet_look::fonts::scale()));
                };
                for m in &own {
                    let listing = Listing { id: m.id.clone(), name: m.name.clone(), description: m.description.clone(), ..Default::default() };
                    card(ui, &listing, true, &m.author, &m.version, &mut |ui| {
                        // They come with the shell: nothing to install, only to turn on.
                        if s.plugins.contains(&m.id) {
                            state(ui, t!("set-plugins-on"));
                        } else if super::controls::button(ui, super::controls::Icon::Check, t!("set-plugins-turn-on")).clicked() {
                            turn_on = Some(m.id.clone());
                        }
                    });
                }
                for l in &shared {
                    let have = found.iter().find(|m| m.id == l.id);
                    card(ui, l, l.official, &l.author, &l.version, &mut |ui| {
                        if busy.as_deref() == Some(l.id.as_str()) {
                            super::controls::button_if(ui, false, super::controls::Icon::Download, t!("set-plugins-installing"));
                        } else if let Some(m) = have {
                            if plugin_store::update(m, std::slice::from_ref(*l)).is_some() {
                                if super::controls::button_if(ui, busy.is_none(), super::controls::Icon::Download, &t!("set-plugins-update-to", version = l.version.as_str())).clicked() {
                                    install = Some((*l).clone());
                                }
                            } else if plugin_store::revoked_why(m, &st.revoked).is_some() {
                                state(ui, t!("set-plugins-revoked"));
                            } else if let Some(app) = m.needs() {
                                state(ui, &t!("set-plugins-needs", app = app));
                            } else if s.plugins.contains(&m.id) {
                                state(ui, t!("set-plugins-on"));
                            } else if super::controls::button(ui, super::controls::Icon::Check, t!("set-plugins-turn-on")).clicked() {
                                turn_on = Some(m.id.clone());
                            }
                        } else if super::controls::primary_if(ui, busy.is_none(), super::controls::Icon::Download, t!("set-plugins-install")).clicked() {
                            install = Some((*l).clone());
                        }
                        if !l.homepage.is_empty() && super::controls::quiet(ui, super::controls::Icon::Out, t!("set-plugins-view-source")).on_hover_text(&l.homepage).clicked() {
                            crate::sys::spawn("xdg-open", &[&l.homepage]);
                        }
                    });
                }
                // The shared list, when there's nothing of it to show.
                if st.show != Show::Official {
                    match &st.list {
                        None => hint(ui, t!("set-plugins-getting-the-plugins-other-people-have-shared")),
                        Some(Err(e)) => {
                            ui.label(e);
                            retry = super::controls::button(ui, super::controls::Icon::Reset, t!("set-plugins-try-again")).clicked();
                        }
                        Some(Ok(_)) if shared.is_empty() => hint(ui, t!("set-plugins-plugins-other-people-share-will-be-listed-here")),
                        Some(Ok(_)) => {}
                    }
                }
            });
            ui.add_space(6.0);
            hint(ui, t!("set-plugins-a-plugin-can-do-anything-you-can-so-turn-on-only"));
        });
        st.open = shown.open;
        st.win = Some(win);
        if retry {
            st.list = None;
            st.covers.clear();
        }
        if let Some(id) = turn_on {
            self.s.plugins.retain(|p| p != &id);
            self.s.plugins.push(id);
            self.s.plugins.sort();
        }
        if let Some(l) = install.filter(|_| self.shot.is_none()) {
            self.store_install(&l);
        }
    }

    fn store_install(&mut self, l: &Listing) {
        let (tx, rx) = channel();
        let (l2, was) = (l.clone(), found_cached().iter().any(|m| m.id == l.id));
        std::thread::spawn(move || tx.send(plugin_store::install(&l2).map(|m| if was { t!("set-plugins-is-updated", name = m.name, version = m.version) } else { t!("set-plugins-is-installed", name = m.name) })));
        self.store.said = None;
        self.store.job = Some((l.id.clone(), rx));
    }
}

impl SettingsApp {
    pub(super) fn plugins_page(&mut self, ui: &mut egui::Ui) {
        let v = ui.visuals().clone();
        let accent = v.selection.bg_fill;
        self.store_tick(ui);
        let found = found_cached();
        let listed: Vec<Listing> = self.store.list.as_ref().and_then(|l| l.as_ref().ok()).cloned().unwrap_or_default();
        let busy = self.store.job.as_ref().map(|(id, _)| id.clone());
        let danger = rivet_look::theme::status(ui.ctx()).danger;
        // What a card's buttons asked for, carried out after the cards are drawn.
        let (mut install, mut ask_remove, mut remove, mut keep) = (None::<Listing>, None::<String>, None::<(String, String)>, false);
        let can_pick = !self.file_picker.busy() && self.shot.is_none();
        let mut ask: Option<(String, String, String)> = None;
        section(ui, "Installed", &mut |ui| {
            // How the last install, update or removal went (the Get Plugins window says it too).
            if let Some((text, bad)) = self.store.said.as_ref().filter(|_| !self.store.open) {
                ui.label(egui::RichText::new(text).color(if *bad { danger } else { v.text_color() }));
                ui.add_space(6.0);
            }
            let s = &mut self.s;
            if found.is_empty() {
                hint(ui, t!("set-plugins-no-plugins-yet-put-one-in-your-plugins-folder-an"));
            }
            let list = self.store.list.as_ref().and_then(|l| l.as_ref().ok()).map(Vec::as_slice);
            for m in &found {
                // A release taken back stays off; only Remove (or an update) is left.
                let why = plugin_store::revoked_why(m, &self.store.revoked);
                let mut on = s.plugins.contains(&m.id) && why.is_none();
                // An app's plugin without its app can't be turned on (one that's on starts with the app).
                let needs = m.needs();
                let official = is_official(m, list);
                let item = format!("plugin:{}", m.id);
                let unfolded = self.store.unfolded.contains(&m.id);
                let mut fold = false;
                egui::Frame::NONE.fill(v.panel_fill).corner_radius(r_md()).inner_margin(egui::Margin::symmetric(12, 10)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let can = why.is_none() && (on || (needs.is_none() && !m.too_new()));
                        if rivet_look::widgets::switch(ui, &mut on, can, &m.id).changed() {
                            // Off: its item comes off the panels too.
                            turn_off(s, &m.id);
                            if on {
                                s.plugins.push(m.id.clone());
                                s.plugins.sort();
                                // A plugin that says where its item goes is put there.
                                place(s, m);
                            }
                        }
                        // The buttons on the right keep the width they took last frame, so the text wraps before them.
                        let buttons_id = egui::Id::unique(("shell-plugin-buttons", &m.id));
                        let buttons_w: f32 = ui.data(|d| d.get_temp(buttons_id)).unwrap_or(0.0);
                        ui.vertical(|ui| {
                            ui.set_max_width((ui.available_width() - if buttons_w > 0.0 { buttons_w + 12.0 } else { 0.0 }).max(160.0));
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(&m.name).strong());
                                // Where it's from: Rivetsoft's, or someone else's.
                                let (text, col) = if official { (t!("set-plugins-official"), accent) } else { (t!("set-plugins-third-party-2"), v.weak_text_color()) };
                                let g = ui.painter().layout_no_wrap(text.to_string(), rivet_look::fonts::ui_font(11.0), col);
                                let (r, _) = ui.allocate_exact_size(g.size() + Vec2::new(14.0, 6.0), Sense::hover());
                                ui.painter().rect_stroke(r, r_sm(), Stroke::new(1.0, mix(v.panel_fill, col, 0.6)), egui::StrokeKind::Inside);
                                ui.painter().text(r.center(), Align2::CENTER_CENTER, text, rivet_look::fonts::ui_font(11.0), col);
                            });
                            if !m.description.is_empty() {
                                ui.label(egui::RichText::new(&m.description).size(12.5 * rivet_look::fonts::scale()));
                            }
                            // Who made it, its version and what it asks for, on one quiet line.
                            let mut by = Vec::new();
                            if !m.author.is_empty() {
                                by.push(t!("set-plugins-by", author = m.author.as_str()).to_string());
                            }
                            if !m.version.is_empty() {
                                by.push(t!("set-plugins-version", version = m.version.as_str()).to_string());
                            }
                            if !m.permissions.is_empty() {
                                let names: Vec<&str> = m
                                    .permissions
                                    .iter()
                                    .filter_map(|p| match p.as_str() {
                                        "apps" => Some(t!("set-plugins-permission-apps")),
                                        "launch" => Some(t!("set-plugins-permission-launch")),
                                        "pins" => Some(t!("set-plugins-permission-pins")),
                                        "recent" => Some(t!("set-plugins-permission-recent")),
                                        "user" => Some(t!("set-plugins-permission-user")),
                                        "power" => Some(t!("set-plugins-permission-power")),
                                        "keys" => Some(t!("set-plugins-permission-keys")),
                                        _ => None,
                                    })
                                    .collect();
                                by.push(t!("set-plugins-asks-for", list = names.join(", ")).to_string());
                            }
                            hint(ui, &by.join(" · "));
                            if let Some(app) = needs {
                                hint(ui, &t!("set-plugins-needs", app = app));
                            }
                            if m.too_new() {
                                hint(ui, t!("set-plugins-needs-a-newer-rivet-shell"));
                            }
                            if let Some(why) = why {
                                ui.label(egui::RichText::new(t!("set-plugins-revoked-why", why = why.to_string())).color(danger).size(12.0 * rivet_look::fonts::scale()));
                            }
                        });
                        let buttons = ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let mut draw = |ui: &mut egui::Ui| {
                                // One the person installed: it can be removed, and updated when the list has a newer one.
                                if plugin_store::removable(m) {
                                    if busy.as_deref() == Some(m.id.as_str()) {
                                        super::controls::button_if(ui, false, super::controls::Icon::Reset, t!("set-plugins-working"));
                                        return;
                                    }
                                    if super::controls::trash(ui, busy.is_none(), &t!("set-plugins-remove-name", name = m.name.as_str())).clicked() {
                                        ask_remove = Some(m.id.clone());
                                    }
                                    if let Some(l) = plugin_store::update(m, &listed)
                                        && super::controls::button_if(ui, busy.is_none(), super::controls::Icon::Download, &t!("set-plugins-update-to", version = l.version.as_str())).clicked()
                                    {
                                        install = Some(l.clone());
                                    }
                                }
                                if !on {
                                    return;
                                }
                                // Its own settings fold open under the row.
                                if !m.settings.is_empty() {
                                    let mut open = unfolded;
                                    if super::controls::fold(ui, &mut open, t!("set-plugins-settings")).changed() {
                                        fold = true;
                                    }
                                }
                                if s.panels.iter().any(|p| p.has(&item)) {
                                    ui.add_space(4.0);
                                    ui.label(egui::RichText::new(t!("set-plugins-on-a-panel")).color(v.weak_text_color()).size(12.5 * rivet_look::fonts::scale()));
                                    ui.add_space(4.0);
                                } else if !s.panels.is_empty() && super::controls::quiet(ui, super::controls::Icon::Plus, t!("set-plugins-add-to-panel")).on_hover_text(t!("set-plugins-puts-its-item-on-the-first-panel-move-it-on-the")).clicked() {
                                    s.panels[0].zones[2].insert(0, item.clone());
                                }
                            };
                            draw(ui);
                            ui.min_rect().width()
                        });
                        let used = if buttons.inner.is_finite() { buttons.inner.max(0.0) } else { 0.0 };
                        if (used - buttons_w).abs() > 0.5 {
                            ui.data_mut(|d| d.insert_temp(buttons_id, used));
                            ui.ctx().request_repaint();
                        }
                    });
                    if self.store.removing.as_deref() == Some(m.id.as_str()) {
                        let title = t!("set-plugins-remove-q", name = m.name.as_str());
                        let q = rivet_look::dialog::Question::danger(&title, t!("set-plugins-remove-plugin")).line(t!("set-plugins-your-settings-for-it-are-kept")).no(rivet_look::dialog::cancel());
                        match rivet_look::dialog::confirm(ui.ctx(), ("shell-plugin-remove", &m.id), &q) {
                            Some(rivet_look::dialog::Answer::Yes) => remove = Some((m.id.clone(), m.name.clone())),
                            Some(rivet_look::dialog::Answer::No) => keep = true,
                            None => {}
                        }
                    }
                    // Its own settings, while it's on and folded open: under the name, with no line beside them.
                    if on && unfolded && !m.settings.is_empty() {
                        ui.add_space(8.0);
                        egui::Frame::NONE.inner_margin(egui::Margin { left: 46, ..Default::default() }).show(ui, |ui| {
                            rivet_look::prefs::grid(ui, &format!("shell-plugin-set-{}", m.id), |ui| {
                                for set in &m.settings {
                                    let mut value = s.plugin_value(&m.id, &set.key).to_string();
                                    let before = value.clone();
                                    match set.kind {
                                        SettingKind::Toggle => {
                                            ui.label("");
                                            let mut yes = value == "true";
                                            super::controls::switch(ui, &mut yes, &set.label).on_hover_text(&set.hint);
                                            value = if yes { "true".into() } else { String::new() };
                                        }
                                        SettingKind::Text => {
                                            ui.label(&set.label);
                                            ui.add(egui::TextEdit::singleline(&mut value).desired_width(300.0).hint_text(&set.hint)).accessible_name(set.label.as_str());
                                        }
                                        SettingKind::Folder => {
                                            ui.label(&set.label);
                                            ui.horizontal(|ui| {
                                                ui.add(egui::TextEdit::singleline(&mut value).desired_width(300.0).hint_text(&set.hint)).accessible_name(set.label.as_str());
                                                if super::controls::button_if(ui, can_pick, super::controls::Icon::Folder, t!("set-plugins-choose")).clicked() {
                                                    ask = Some((m.id.clone(), set.key.clone(), set.label.clone()));
                                                }
                                            });
                                        }
                                    }
                                    if value != before {
                                        s.set_plugin(&m.id, &set.key, value.trim());
                                    }
                                    ui.end_row();
                                }
                            });
                        });
                    }
                });
                if fold {
                    if unfolded {
                        self.store.unfolded.retain(|id| id != &m.id);
                    } else {
                        self.store.unfolded.push(m.id.clone());
                    }
                }
                ui.add_space(6.0);
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if super::controls::button(ui, super::controls::Icon::Download, t!("set-plugins-get-plugins-2")).clicked() {
                    self.store.open = true;
                }
                if super::controls::button(ui, super::controls::Icon::Folder, t!("set-plugins-open-plugins-folder")).clicked() {
                    let dir = user_dir();
                    let _ = std::fs::create_dir_all(&dir);
                    crate::sys::spawn("xdg-open", &[&dir.display().to_string()]);
                }
            });
            hint(ui, t!("set-plugins-a-plugin-can-do-anything-you-can-so-turn-on-only"));
        });
        if let Some(id) = ask_remove {
            self.store.removing = Some(id);
        }
        if keep {
            self.store.removing = None;
        }
        if let Some(l) = install.filter(|_| self.shot.is_none()) {
            self.store_install(&l);
        }
        if let Some((id, name)) = remove.filter(|_| self.shot.is_none()) {
            turn_off(&mut self.s, &id);
            let (tx, rx) = channel();
            let id2 = id.clone();
            std::thread::spawn(move || tx.send(plugin_store::remove(&id2).map(|_| t!("set-plugins-is-removed", name = name))));
            self.store.removing = None;
            self.store.said = None;
            self.store.job = Some((id, rx));
        }
        if let Some((id, key, title)) = ask {
            let start = Some(self.s.plugin_value(&id, &key)).filter(|v| !v.is_empty()).map(crate::wall::expand).or_else(|| Some(rivet_xdg::places::home()));
            self.file_picker.ask(super::Want::PluginFolder(id, key), rivet_look::chooser::Ask::folder(&title).in_folder(start.as_deref()));
        }
        if self.s.settings_simple {
            return;
        }
        section(ui, "Hooks", &mut |ui| {
            hint(ui, t!("set-plugins-run-a-command-of-your-own-when-one-of-these-happ"));
            ui.add_space(8.0);
            let hooks = &mut self.s.hooks;
            rivet_look::prefs::grid(ui, "shell-hooks", |ui| {
                // The calendar's month is for plugins that give it events, not a thing to run a command on.
                for (name, what, with) in EVENTS.iter().filter(|(n, ..)| *n != "month") {
                    let label = ui.label(crate::word(&format!("event-{name}"), what));
                    // What the command can read: each detail is a RIVET_ variable, then its values if they're fixed.
                    if !with.is_empty() {
                        let (keys, values) = with.split_once(": ").unwrap_or((with, ""));
                        let vars: Vec<String> = keys.split(", ").map(|k| format!("RIVET_{}", k.to_uppercase())).collect();
                        let values = if values.is_empty() { String::new() } else { format!(" ({values})") };
                        label.on_hover_text(t!("set-plugins-your-command-can-read", vars = vars.join(", "), values = values));
                    }
                    let mut cmd = hooks.iter().find(|(e, _)| e == name).map(|(_, c)| c.clone()).unwrap_or_default();
                    if ui.add(egui::TextEdit::singleline(&mut cmd).desired_width(300.0).font(egui::TextStyle::Monospace).hint_text(t!("set-plugins-a-command"))).accessible_name(t!("set-plugins-command")).changed() {
                        hooks.retain(|(e, _)| e != name);
                        if !cmd.trim().is_empty() {
                            hooks.push((name.to_string(), cmd));
                            hooks.sort();
                        }
                    }
                    ui.end_row();
                }
            });
        });
    }
}
