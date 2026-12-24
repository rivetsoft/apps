//! What the apps draw for plugins, the same in each: the Plugins page of Preferences, and the
//! rows of a plugin's panel.

use egui::{Sense, Vec2};
use rivet_look::fonts;

use crate::host::{Host, Row};
use crate::manifest::{Permission, SettingKind};
use rivet_i18n::t;

/// The icons of the Plugins page in Preferences' sidebar, first found wins.
pub const ICONS: &[&str] = &["application-x-addon-symbolic", "preferences-plugin-symbolic", "system-run-symbolic"];

/// The Plugins page: each plugin with something for this app, its switch (one for every app it
/// adds to), what it may see and change, and its settings while it's on. `app` is the app's
/// name, `Rivet Notes`.
pub fn page(ui: &mut egui::Ui, host: &mut Host, app: &str) {
    let weak = ui.visuals().weak_text_color();
    let status = rivet_look::theme::status(ui.ctx());
    let mut turn: Option<(String, bool)> = None;
    let mut set: Option<(String, String, String)> = None;
    let mut allow: Option<String> = None;
    rivet_look::prefs::card(ui, t!("installed"), |ui| {
        if host.plugins().is_empty() {
            ui.label(egui::RichText::new(t!("no-plugins", app = app)).color(weak));
        }
        for (i, p) in host.plugins().iter().enumerate() {
            if i > 0 {
                ui.add_space(14.0);
            }
            let m = &p.manifest;
            let mut on = p.on;
            let waits = p.no_sandbox && !host.allows_unsandboxed(&m.id);
            let hint = match (&p.revoked, &p.needs) {
                (Some(why), _) => t!("revoked-hint", reason = why.as_str()),
                (None, Some(n)) => t!("needs", what = n.as_str()),
                (None, None) if p.on && waits => t!("no-sandbox-hint").into(),
                (None, None) => m.description.clone(),
            };
            let row = rivet_look::widgets::switch_row_with(ui, &mut on, p.revoked.is_none() && (p.needs.is_none() || p.on), &m.name, &hint, |ui| {
                if m.can(Permission::Write) {
                    rivet_look::widgets::tag(ui, t!("tag-changes"), status.warning);
                } else if m.can(Permission::Read) {
                    rivet_look::widgets::tag(ui, t!("tag-reads"), status.info);
                }
                if m.can(Permission::Network) {
                    rivet_look::widgets::tag(ui, t!("tag-network"), status.warning);
                }
                if p.no_sandbox && !waits {
                    rivet_look::widgets::tag(ui, t!("tag-no-sandbox"), status.warning);
                }
            });
            if row.changed() {
                turn = Some((m.id.clone(), on));
            }
            if p.on && waits && p.needs.is_none() && p.revoked.is_none() {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.add_space(12.0);
                    if ui.button(t!("run-unsandboxed")).clicked() {
                        allow = Some(m.id.clone());
                    }
                });
            }
            if p.on && !waits && p.needs.is_none() && p.revoked.is_none() {
                for s in &m.settings {
                    ui.add_space(6.0);
                    let now = host.value(&m.id, &s.key).to_string();
                    ui.horizontal(|ui| {
                        ui.add_space(12.0);
                        match s.kind {
                            SettingKind::Toggle => {
                                let mut b = now == "true";
                                if ui.checkbox(&mut b, &s.label).on_hover_text(&s.hint).changed() {
                                    set = Some((m.id.clone(), s.key.clone(), if b { "true".into() } else { String::new() }));
                                }
                            }
                            SettingKind::Text | SettingKind::Folder => {
                                ui.label(&s.label);
                                // What's typed is kept aside until the field is left, so the
                                // plugin isn't started again for each letter.
                                let draft = egui::Id::unique(("rivet-ext-setting", &m.id, &s.key));
                                let mut t = ui.memory(|mem| mem.data.get_temp::<String>(draft)).unwrap_or_else(|| now.clone());
                                let r = ui.add(egui::TextEdit::singleline(&mut t).hint_text(&s.hint).desired_width(260.0));
                                if r.changed() {
                                    ui.memory_mut(|mem| mem.data.insert_temp(draft, t.clone()));
                                }
                                if r.lost_focus() {
                                    ui.memory_mut(|mem| mem.data.remove::<String>(draft));
                                    if t != now {
                                        set = Some((m.id.clone(), s.key.clone(), t));
                                    }
                                }
                            }
                        }
                    });
                }
            }
        }
    });
    ui.label(egui::RichText::new(t!("plugins-go-in", path = short(&crate::places::user_dir()))).small().color(weak));
    if let Some((id, on)) = turn {
        host.set_on(&id, on);
    }
    if let Some(id) = allow {
        host.allow_unsandboxed(&id, true);
    }
    if let Some((id, k, v)) = set {
        host.set_value(&id, &k, &v);
    }
}

/// A path with the home folder as `~`.
fn short(p: &std::path::Path) -> String {
    let home = rivet_xdg::places::home();
    match p.strip_prefix(&home) {
        Ok(r) => format!("~/{}", r.display()),
        Err(_) => p.display().to_string(),
    }
}

/// A panel's rows: a heading over the rows after it, each row's label with its `sub` on the
/// right. The id of a row clicked, for the app to tell the plugin.
pub fn rows(ui: &mut egui::Ui, rows: &[Row]) -> Option<String> {
    let v = ui.visuals().clone();
    let status = rivet_look::theme::status(ui.ctx());
    let mut clicked = None;
    for r in rows {
        if r.heading {
            ui.add_space(6.0);
            if r.label.is_empty() {
                ui.separator();
            } else {
                ui.label(egui::RichText::new(&r.label).font(fonts::ui_font(11.5)).strong().color(v.weak_text_color()));
            }
            continue;
        }
        let label_color = if r.quiet { v.weak_text_color() } else { v.text_color() };
        let sub_color = match r.state.as_str() {
            "accent" => v.selection.stroke.color,
            "warning" => status.warning,
            "danger" => status.danger,
            _ => v.weak_text_color(),
        };
        let resp = ui
            .horizontal(|ui| {
                let w = ui.available_width();
                let sub = egui::RichText::new(&r.sub).font(fonts::ui_font(12.0)).color(sub_color);
                let sub_w = if r.sub.is_empty() { 0.0 } else { ui.fonts_mut(|f| f.layout_no_wrap(r.sub.clone(), fonts::ui_font(12.0), sub_color).size().x) + 8.0 };
                ui.allocate_ui_with_layout(Vec2::new((w - sub_w).max(40.0), 18.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.add(egui::Label::new(egui::RichText::new(&r.label).font(fonts::ui_font(12.5)).color(label_color)).truncate());
                });
                if !r.sub.is_empty() {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.label(sub));
                }
            })
            .response;
        if let Some(id) = &r.id {
            let resp = ui.interact(resp.rect, ui.scope_id().with(("plugin-row", id)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
            if resp.hovered() {
                ui.painter().rect_filled(resp.rect.expand(2.0), rivet_look::theme::r_sm(), v.widgets.hovered.weak_bg_fill.gamma_multiply(0.5));
            }
            if resp.clicked() {
                clicked = Some(id.clone());
            }
        }
    }
    clicked
}

/// The plugin commands whose keys were pressed this frame (API 2), as (plugin, command), each
/// key taken out of the input. A key the app's own keymap has, in any scope, stays the app's:
/// a plugin never takes one from it. Call it after the app has taken its own keys.
pub fn take_keys(ctx: &egui::Context, host: &Host, app: &rivet_look::keys::Keymap) -> Vec<(String, String)> {
    use rivet_look::keys::{Chord, Scope};
    let bindings: Vec<(String, String, Chord)> = host.keybindings().into_iter().filter_map(|(p, c, k)| Chord::parse(&k).ok().filter(|ch| app.used_by(ch, Scope::Window, "").is_none() && !ch.desktops()).map(|ch| (p, c, ch))).collect();
    if bindings.is_empty() || rivet_look::keys::listening(ctx) {
        return Vec::new();
    }
    let mut hits = Vec::new();
    ctx.input_mut(|i| {
        i.events.retain(|e| {
            let egui::Event::Key { key, physical_key, pressed: true, modifiers, .. } = e else { return true };
            let Some(ch) = Chord::pressed(*key, *physical_key, *modifiers) else { return true };
            match bindings.iter().find(|(_, _, b)| *b == ch) {
                Some((p, c, _)) => {
                    hits.push((p.clone(), c.clone()));
                    false
                }
                None => true,
            }
        });
    });
    hits
}

/// A plugin command's keys as Quick Actions shows them, or nothing when the app's own keymap has
/// them (then they do nothing) or they can't be read.
pub fn usable_keys(keys: &str, app: &rivet_look::keys::Keymap) -> String {
    use rivet_look::keys::{Chord, Scope};
    match Chord::parse(keys) {
        Ok(ch) if !keys.is_empty() && app.used_by(&ch, Scope::Window, "").is_none() && !ch.desktops() => keys.to_string(),
        _ => String::new(),
    }
}

/// The plugins' status bar items (API 2), drawn in a right-to-left status bar the way the app
/// draws its own: quiet words, the plugin's tooltip, and a click that runs the item's command.
/// The (plugin, command) clicked.
pub fn status_items(ui: &mut egui::Ui, host: &Host) -> Option<(String, String)> {
    let weak = ui.visuals().weak_text_color();
    let mut clicked = None;
    for (m, item, st) in host.statuses() {
        let tip = if st.tooltip.is_empty() { format!("{} ({})", item.name, m.name) } else { st.tooltip.clone() };
        ui.add_space(6.0);
        let r = match &st.command {
            Some(_) => ui.add(egui::Label::new(egui::RichText::new(&st.text).color(weak)).sense(Sense::click())).on_hover_cursor(egui::CursorIcon::PointingHand),
            None => ui.label(egui::RichText::new(&st.text).color(weak)),
        };
        if r.on_hover_text(tip).clicked()
            && let Some(c) = &st.command
        {
            clicked = Some((m.id.clone(), c.clone()));
        }
    }
    clicked
}
