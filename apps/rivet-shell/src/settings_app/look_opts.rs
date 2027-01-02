//! The look editor (corners, opacity, background, highlight, outline) on the Appearance page,
//! the Dock page and each panel. Each row starts with a chip for the level above (Appearance's
//! value, or the default on Appearance itself); changing the row's control gives it its own.

use eframe::egui::{self, Color32, Pos2, Sense, Stroke, Vec2};
use rivet_i18n::t;
use rivet_look::palette::mix;
use rivet_look::theme::r_sm;

use rivet_look::a11y::{Access, Role as A11y};

use super::{SettingsApp, hint, section};
use crate::style::{BASE, Resolved, Role, Roles, Style};

fn pct(x: f32) -> String {
    format!("{}%", (x * 100.0).round())
}

/// After a row's control: a Reset button, only once the row differs from the level above.
/// True when clicked, and the row goes back to following it.
fn reset(ui: &mut egui::Ui, changed: bool, parent: &str, shows: String) -> bool {
    changed && super::controls::reset(ui).on_hover_text(t!("set-look-opts-back-to", parent = parent, shows = shows)).clicked()
}

/// A colour button: the swatch chosen (an empty ring for none) and its name, with an arrow for
/// the choices it opens.
pub(super) fn swatch_button(ui: &mut egui::Ui, color: Option<Color32>, name: &str, enabled: bool) -> egui::Response {
    let v = ui.visuals().clone();
    let g = ui.painter().layout_no_wrap(name.to_string(), rivet_look::fonts::ui_font(12.5), v.text_color());
    let (r, resp) = ui.allocate_exact_size(Vec2::new(g.size().x + 54.0, 26.0), if enabled { Sense::click() } else { Sense::hover() });
    let resp = resp.role(A11y::Button, name);
    let fade = |c: Color32| if enabled { c } else { c.gamma_multiply(0.45) };
    let w = if enabled && resp.hovered() { &v.widgets.hovered } else { &v.widgets.inactive };
    let p = ui.painter();
    p.rect_filled(r, r_sm(), w.weak_bg_fill);
    p.rect_stroke(r, r_sm(), w.bg_stroke, egui::StrokeKind::Inside);
    let dot = Pos2::new(r.left() + 15.0, r.center().y);
    match color {
        Some(c) => {
            p.circle_filled(dot, 7.5, fade(c));
            p.circle_stroke(dot, 7.5, Stroke::new(1.0, fade(mix(c, v.text_color(), 0.3))));
        }
        None => {
            p.circle_stroke(dot, 6.5, Stroke::new(1.0, fade(v.weak_text_color())));
        }
    }
    p.galley(Pos2::new(r.left() + 28.0, r.center().y - g.size().y / 2.0), g, fade(v.text_color()));
    let tip = r.right() - 12.0;
    let chev = vec![Pos2::new(tip - 3.5, r.center().y - 1.5), Pos2::new(tip, r.center().y + 2.0), Pos2::new(tip + 3.5, r.center().y - 1.5)];
    p.add(egui::Shape::line(chev, Stroke::new(1.3, fade(v.weak_text_color()))));
    if enabled { resp.on_hover_cursor(egui::CursorIcon::PointingHand) } else { resp }
}

/// The palette's roles as a grid of swatches, a labelled row each: the accents, their
/// containers, the surface's levels, then error and outline. Each one's name shows on pointing at it, and under
/// the grid (the chosen one's while nothing is pointed at). Gives the one clicked.
pub(super) fn role_grid(ui: &mut egui::Ui, value: Option<Role>, choices: &[Role], colors: &Roles, surface: Color32) -> Option<Role> {
    const S: f32 = 26.0;
    let v = ui.visuals().clone();
    let mut picked = None;
    let mut pointed = None;
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
        for (row, name) in Role::ROWS.into_iter().zip([t!("set-look-opts-accents"), t!("set-look-opts-containers"), t!("set-look-opts-surfaces"), t!("set-look-opts-other")]) {
            let row: Vec<Role> = row.iter().copied().filter(|r| choices.contains(r)).collect();
            if row.is_empty() {
                continue;
            }
            ui.horizontal(|ui| {
                let (lr, _) = ui.allocate_exact_size(Vec2::new(74.0, S), Sense::hover());
                ui.painter().text(Pos2::new(lr.left(), lr.center().y), egui::Align2::LEFT_CENTER, name, rivet_look::fonts::ui_font(11.5), v.weak_text_color());
                for role in row {
                    let col = colors.get(role, surface);
                    let (r, resp) = ui.allocate_exact_size(Vec2::splat(S), Sense::click());
                    let on = value == Some(role);
                    let resp = resp.role(A11y::RadioButton, role.label()).selected(on);
                    let p = ui.painter();
                    let c = r.center();
                    p.circle_filled(c, 9.5, col);
                    p.circle_stroke(c, 9.5, Stroke::new(1.0, mix(col, v.text_color(), 0.35)));
                    if on {
                        p.circle_stroke(c, 12.0, Stroke::new(2.0, v.strong_text_color()));
                    } else if resp.hovered() {
                        p.circle_stroke(c, 12.0, Stroke::new(1.0, v.weak_text_color()));
                    }
                    if resp.hovered() {
                        pointed = Some(role);
                    }
                    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(role.label()).clicked() {
                        picked = Some(role);
                    }
                }
            });
        }
        let name = pointed.or(value).map_or("", Role::label);
        ui.label(egui::RichText::new(name).size(12.5 * rivet_look::fonts::scale()).color(v.text_color()));
    });
    picked
}

/// A colour from the palette's roles: its button, which opens the grid of them.
pub(super) fn roles(ui: &mut egui::Ui, value: Role, choices: &[Role], colors: &Roles, surface: Color32, enabled: bool) -> Option<Role> {
    let resp = swatch_button(ui, Some(colors.get(value, surface)), value.label(), enabled);
    let mut picked = None;
    if enabled {
        let popup = egui::Popup::from_toggle_button_response(&resp).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).gap(6.0);
        popup.show(|ui| {
            if let Some(r) = role_grid(ui, Some(value), choices, colors, surface) {
                picked = Some(r);
                ui.close();
            }
        });
    }
    picked
}

/// Edits `own`, a look over `parent` (named `parent_name`).
/// `borders`: the Borders switch over this surface's outline; off, the Outline row can't be turned.
/// `clear`: its opacity can go to 0% (a panel's).
#[allow(clippy::too_many_arguments)]
fn editor(ui: &mut egui::Ui, id: &str, own: &mut Style, parent: Resolved, parent_name: &str, colors: &Roles, popups: bool, borders: bool, clear: bool) {
    let surface = ui.visuals().panel_fill;
    let now = own.on(parent);
    super::controls::subhead(ui, t!("set-look-opts-shape"));
    rivet_look::prefs::grid(ui, &format!("{id}-shape"), |ui| {
        ui.label(t!("set-look-opts-corners"));
        ui.horizontal(|ui| {
            let mut r = now.radius;
            if ui.add(egui::Slider::new(&mut r, 0.0..=24.0).step_by(1.0).fixed_decimals(0).suffix(format!(" {}", t!("set-look-opts-pt")))).accessible_name(t!("set-look-opts-corners")).changed() {
                own.radius = Some(r);
            }
            if reset(ui, own.radius.is_some(), parent_name, t!("set-look-opts-radius-pt", n = parent.radius.to_string())) {
                own.radius = None;
            }
        });
        ui.end_row();
        ui.label(t!("set-look-opts-opacity"));
        ui.horizontal(|ui| {
            let mut o = now.opacity * 100.0;
            if ui.add(egui::Slider::new(&mut o, if clear { 0.0 } else { crate::style::OPACITY_MIN * 100.0 }..=100.0).step_by(1.0).fixed_decimals(0).suffix("%")).accessible_name(t!("set-look-opts-opacity")).changed() {
                own.opacity = Some(o / 100.0);
            }
            if reset(ui, own.opacity.is_some(), parent_name, pct(parent.opacity)) {
                own.opacity = None;
            }
        });
        ui.end_row();
        ui.label(t!("set-look-opts-outline"));
        ui.horizontal(|ui| {
            if !borders {
                ui.add_enabled_ui(false, |ui| super::controls::switch(ui, &mut false, "").accessible_name(t!("set-look-opts-outline")));
                ui.label(egui::RichText::new(t!("set-look-opts-turned-off-under-borders")).small().color(ui.visuals().weak_text_color()));
                return;
            }
            // Retro always draws its ink outline, so the switch shows it on and can't be turned.
            if rivet_look::style::retro(ui.ctx()) {
                ui.add_enabled_ui(false, |ui| super::controls::switch(ui, &mut true, "").accessible_name(t!("set-look-opts-outline")));
                ui.label(egui::RichText::new(t!("set-look-opts-always-on-in-retro")).small().color(ui.visuals().weak_text_color()));
                return;
            }
            let mut b = now.border;
            super::controls::switch(ui, &mut b, "").accessible_name(t!("set-look-opts-outline"));
            if b != now.border {
                own.border = Some(b);
            }
            if reset(ui, own.border.is_some(), parent_name, if parent.border { t!("set-look-opts-on").into() } else { t!("set-look-opts-off").into() }) {
                own.border = None;
            }
        });
        ui.end_row();
        if popups {
            ui.label(t!("set-look-opts-popups"));
            ui.horizontal(|ui| {
                if clear && now.opacity < crate::style::OPACITY_MIN {
                    ui.add_enabled_ui(false, |ui| super::panel_editor::segmented(ui, &mut false, &[(false, t!("set-look-opts-float")), (true, t!("set-look-opts-attached"))]));
                    ui.label(egui::RichText::new(t!("set-look-opts-float-under", pct = format!("{:.0}", crate::style::OPACITY_MIN * 100.0))).small().color(ui.visuals().weak_text_color()));
                    return;
                }
                let mut a = now.attach;
                super::panel_editor::segmented(ui, &mut a, &[(false, t!("set-look-opts-float")), (true, t!("set-look-opts-attached"))]);
                if a != now.attach {
                    own.attach = Some(a);
                }
                if reset(ui, own.attach.is_some(), parent_name, if parent.attach { t!("set-look-opts-attached").into() } else { t!("set-look-opts-float").into() }) {
                    own.attach = None;
                }
            })
            .response
            .on_hover_text(t!("set-look-opts-whether-menus-and-popups-float-off-the-panel-or"));
            ui.end_row();
        }
    });
    ui.add_space(14.0);
    super::controls::subhead(ui, t!("set-look-opts-color"));
    rivet_look::prefs::grid(ui, &format!("{id}-color"), |ui| {
        ui.label(t!("set-look-opts-background"));
        ui.horizontal_wrapped(|ui| {
            if let Some(r) = roles(ui, now.fill, &Role::ALL, colors, surface, true) {
                own.fill = Some(r);
            }
            if reset(ui, own.fill.is_some(), parent_name, parent.fill.label().to_string()) {
                own.fill = None;
            }
        });
        ui.end_row();
        ui.label(t!("set-look-opts-tint"));
        ui.horizontal(|ui| {
            let tinted = now.fill != Role::Surface;
            ui.add_enabled_ui(tinted, |ui| {
                let mut t = now.tint * 100.0;
                if ui.add(egui::Slider::new(&mut t, 0.0..=100.0).step_by(5.0).fixed_decimals(0).suffix("%")).accessible_name(t!("set-look-opts-tint")).on_hover_text(t!("set-look-opts-how-much-of-the-background-color-the-surface-tak")).changed() {
                    own.tint = Some(t / 100.0);
                }
                if reset(ui, own.tint.is_some(), parent_name, pct(parent.tint)) {
                    own.tint = None;
                }
            });
        });
        ui.end_row();
        ui.label(t!("set-look-opts-highlight"));
        ui.horizontal_wrapped(|ui| {
            if let Some(r) = roles(ui, now.highlight, &Role::HIGHLIGHTS, colors, surface, true) {
                own.highlight = Some(r);
            }
            if reset(ui, own.highlight.is_some(), parent_name, parent.highlight.label().to_string()) {
                own.highlight = None;
            }
        });
        ui.end_row();
    });
    if !own.is_empty() {
        super::controls::rule(ui);
        if super::controls::button(ui, super::controls::Icon::Reset, t!("set-look-opts-reset-all")).on_hover_text(t!("set-look-opts-every-row-back-to", parent = parent_name)).clicked() {
            *own = Style::default();
        }
    }
}

/// Simple's look of its own for one surface: Appearance's, or one of the looks.
fn own_look_simple(ui: &mut egui::Ui, id: &str, own: &mut Style, parent: Resolved, clear: bool) {
    rivet_look::prefs::grid(ui, id, |ui| {
        ui.label(t!("set-look-opts-look"));
        if let Some(i) = super::presets::row(ui, &super::presets::own_looks(clear), super::presets::own_look(own, parent, clear)) {
            super::presets::set_own_look(own, i);
        }
        ui.end_row();
    });
}

impl SettingsApp {
    pub(super) fn look_section(&mut self, ui: &mut egui::Ui) {
        let colors = Roles::new(&self.look, &self.s);
        let simple = self.s.settings_simple;
        section(ui, "Panels and dock", &mut |ui| {
            hint(ui, t!("set-look-opts-every-panel-and-the-dock-use-this-look-unless-yo"));
            ui.add_space(10.0);
            if simple {
                rivet_look::prefs::grid(ui, "shell-look-simple", |ui| {
                    ui.label(t!("set-look-opts-look"));
                    if let Some(i) = super::presets::row(ui, &super::presets::PANEL_LOOKS, super::presets::panel_look(&self.s)) {
                        super::presets::set_panel_look(&mut self.s, i);
                    }
                    ui.end_row();
                    ui.label(t!("set-look-opts-colors"));
                    if let Some(i) = super::presets::row(ui, &super::presets::PANEL_COLORS, super::presets::panel_colors(&self.s)) {
                        super::presets::set_panel_colors(&mut self.s, i);
                    }
                    ui.end_row();
                });
                return;
            }
            editor(ui, "shell-look-base", &mut self.s.look, BASE, t!("set-look-opts-default"), &colors, true, self.s.border_panels, false);
            super::controls::rule(ui);
            super::controls::switch(ui, &mut self.s.blur, t!("set-look-opts-blur-whats-behind-them"));
            hint(ui, t!("set-look-opts-when-theyre-see-through-on-compositors-that-can"));
        });
    }

    /// Borders: which surfaces get an outline. Windows is Softcore's Retro outline, kept in
    /// Softcore's own settings, so it shows only under Softcore and is written there on change.
    pub(super) fn borders_section(&mut self, ui: &mut egui::Ui) {
        // Checks: RIVET_SHELL_SOFTCORE=1 shows the Windows switch as under Softcore.
        let softcore = crate::sys::Compositor::detect() == crate::sys::Compositor::Softcore || std::env::var("RIVET_SHELL_SOFTCORE").is_ok();
        let was = self.s.border_windows;
        let simple = self.s.settings_simple;
        section(ui, "Borders", &mut |ui| {
            if simple {
                rivet_look::prefs::grid(ui, "shell-borders-simple", |ui| {
                    ui.label(t!("set-look-opts-outlines"));
                    if let Some(i) = super::presets::row(ui, &super::presets::OUTLINES, super::presets::outlines(&self.s, softcore)) {
                        super::presets::set_outlines(&mut self.s, i);
                    }
                    ui.end_row();
                });
                hint(ui, t!("set-look-opts-panels-and-the-dock-pop-ups-and-menus-and-window"));
                return;
            }
            super::controls::switch(ui, &mut self.s.border_panels, t!("set-look-opts-panels"));
            hint(ui, t!("set-look-opts-panels-and-the-dock"));
            ui.add_space(6.0);
            super::controls::switch(ui, &mut self.s.border_popups, t!("set-look-opts-popups-and-menus"));
            hint(ui, t!("set-look-opts-quick-settings-the-launcher-notifications-and-th"));
            if softcore {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    super::controls::switch(ui, &mut self.s.border_windows, t!("set-look-opts-windows"));
                    super::softcore_page::trace_mark(ui, "retro_outline", t!("set-look-opts-windows"));
                });
                hint(ui, t!("set-look-opts-in-retro-the-ink-line-round-each-window-modern-w"));
            }
        });
        if softcore && self.s.border_windows != was && !crate::config::NO_SAVE.load(std::sync::atomic::Ordering::Relaxed) {
            let on = self.s.border_windows.to_string();
            std::thread::spawn(move || {
                if let Err(e) = crate::softcore::set("retro_outline", &on) {
                    eprintln!("rivet-shell: Softcore's Retro outline: {e}");
                }
            });
        }
    }

    /// The light on the panels, and how popups come and go.
    pub(super) fn motion_section(&mut self, ui: &mut egui::Ui) {
        section(ui, "Light and motion", &mut |ui| {
            super::controls::switch(ui, &mut self.s.bar_light, t!("set-look-opts-light-that-follows-the-pointer"));
            hint(ui, t!("set-look-opts-on-the-panels"));
            if self.s.bar_light {
                ui.add_space(6.0);
                super::controls::switch(ui, &mut self.s.bar_sweep, t!("set-look-opts-a-sweep-now-and-then"));
                hint(ui, t!("set-look-opts-rests-on-battery-and-in-full-screen"));
            }
            ui.add_space(10.0);
            rivet_look::prefs::grid(ui, "shell-popup-motion", |ui| {
                ui.label(t!("set-look-opts-popups-open"));
                let options = crate::config::PopupMotion::ALL.map(|m| (m, m.label()));
                super::panel_editor::segmented(ui, &mut self.s.popup_motion, &options);
                ui.end_row();
                if self.s.popup_motion == crate::config::PopupMotion::Spring {
                    ui.label(t!("set-look-opts-spring-strength"));
                    let options = crate::config::SpringStrength::ALL.map(|m| (m, m.label()));
                    super::panel_editor::segmented(ui, &mut self.s.popup_spring, &options);
                    ui.end_row();
                }
            });
            hint(ui, t!("set-look-opts-still-with-animations-off"));
            // Under Softcore, its windows' motion beside the shell's own.
            if super::softcore_page::available() {
                super::controls::rule(ui);
                let accent = ui.visuals().selection.bg_fill;
                super::softcore_page::rows(ui, "softcore-motion", &super::softcore_page::MOTION, accent);
            }
        });
    }

    pub(super) fn dock_look_section(&mut self, ui: &mut egui::Ui) {
        let colors = Roles::new(&self.look, &self.s);
        let parent = self.s.base_look();
        if self.s.settings_simple {
            section(ui, "Look", &mut |ui| own_look_simple(ui, "shell-dock-look-simple", &mut self.s.dock_look, parent, false));
            return;
        }
        section(ui, "Look", &mut |ui| {
            hint(ui, t!("set-look-opts-starts-from-appearance-what-you-change-here-appl"));
            ui.add_space(10.0);
            editor(ui, "shell-look-dock", &mut self.s.dock_look, parent, t!("set-look-opts-appearance"), &colors, false, self.s.border_panels, false);
        });
    }

    pub(super) fn note_look_section(&mut self, ui: &mut egui::Ui) {
        let colors = Roles::new(&self.look, &self.s);
        let parent = self.s.base_look();
        if self.s.settings_simple {
            section(ui, "Notification look", &mut |ui| own_look_simple(ui, "shell-note-look-simple", &mut self.s.note_look, parent, false));
            return;
        }
        section(ui, "Notification look", &mut |ui| {
            hint(ui, t!("set-look-opts-starts-from-appearance-what-you-change-here-appl-2"));
            ui.add_space(10.0);
            editor(ui, "shell-look-notes", &mut self.s.note_look, parent, t!("set-look-opts-appearance"), &colors, false, self.s.border_popups, false);
        });
    }

    pub(super) fn panel_look_section(&mut self, ui: &mut egui::Ui, sel: usize) {
        let colors = Roles::new(&self.look, &self.s);
        let parent = self.s.base_look();
        let floating = self.s.panels[sel].floating;
        let base_font = super::font_pick::like_appearance(&self.s.font);
        if self.s.settings_simple {
            section(ui, "Look", &mut |ui| {
                let p = &mut self.s.panels[sel];
                rivet_look::prefs::grid(ui, &format!("shell-panel-simple-{sel}"), |ui| {
                    ui.label(t!("set-look-opts-size"));
                    if let Some(i) = super::presets::row(ui, &super::presets::PANEL_SIZES, super::presets::panel_size(p)) {
                        super::presets::set_panel_size(p, i);
                    }
                    ui.end_row();
                    ui.label(t!("set-look-opts-look"));
                    if let Some(i) = super::presets::row(ui, &super::presets::own_looks(true), super::presets::own_look(&p.look, parent, true)) {
                        super::presets::set_own_look(&mut p.look, i);
                    }
                    ui.end_row();
                });
            });
            return;
        }
        section(ui, "Look", &mut |ui| {
            if !floating {
                hint(ui, t!("set-look-opts-edge-to-edge-panels-have-square-corners"));
            }
            // Where the bar sits: these are the panel's own (not Appearance's).
            let p = &mut self.s.panels[sel];
            super::controls::subhead(ui, t!("set-look-opts-size-and-spacing"));
            rivet_look::prefs::grid(ui, &format!("shell-panel-space-{sel}"), |ui| {
                let max = crate::panels::SPACE_MAX;
                ui.label(t!("set-look-opts-font"));
                ui.horizontal(|ui| {
                    super::font_pick::font_pick(ui, &format!("shell-panel-font-{sel}"), &mut p.font, &base_font);
                    if !p.font.is_empty() && super::controls::reset(ui).clicked() {
                        p.font.clear();
                    }
                });
                ui.end_row();
                let side = p.vertical();
                ui.label(if side { t!("set-look-opts-width") } else { t!("set-look-opts-height") });
                ui.horizontal(|ui| {
                    let mut v = p.bar() as u32;
                    if ui.add(egui::Slider::new(&mut v, crate::panels::SIZE).suffix(format!(" {}", t!("set-look-opts-pt")))).accessible_name(t!("set-look-opts-width-or-height")).on_hover_text(t!("set-look-opts-symbols-and-text-keep-their-size")).changed() {
                        p.size = Some(v);
                    }
                    if p.size.is_some() && super::controls::reset(ui).clicked() {
                        p.size = None;
                    }
                });
                ui.end_row();
                ui.label(t!("set-look-opts-between-items"));
                ui.horizontal(|ui| {
                    let mut v = p.spacing() as u32;
                    if ui.add(egui::Slider::new(&mut v, 0..=crate::panels::SPACING_MAX).suffix(format!(" {}", t!("set-look-opts-pt")))).accessible_name(t!("set-look-opts-between-items")).changed() {
                        p.spacing = Some(v);
                    }
                    if p.spacing.is_some() && super::controls::reset(ui).clicked() {
                        p.spacing = None;
                    }
                });
                ui.end_row();
                ui.label(t!("set-look-opts-from-the-screens-edge"));
                ui.horizontal(|ui| {
                    let mut o = p.off() as u32;
                    if ui
                        .add_enabled(floating, egui::Slider::new(&mut o, 0..=max).suffix(format!(" {}", t!("set-look-opts-pt"))))
                        .accessible_name(t!("set-look-opts-from-the-screens-edge"))
                        .on_hover_text(t!("set-look-opts-how-far-the-panel-floats-from-the-screens-edges"))
                        .on_disabled_hover_text(t!("set-look-opts-edge-to-edge-panels-sit-on-the-edge"))
                        .changed()
                    {
                        p.offset = Some(o);
                    }
                    if p.offset.is_some() && floating && super::controls::reset(ui).clicked() {
                        p.offset = None;
                    }
                });
                ui.end_row();
                ui.label(t!("set-look-opts-space-before-windows"));
                ui.horizontal(|ui| {
                    let mut g = p.gap() as u32;
                    if ui.add(egui::Slider::new(&mut g, 0..=max).suffix(format!(" {}", t!("set-look-opts-pt")))).accessible_name(t!("set-look-opts-space-before-windows")).changed() {
                        p.gap = Some(g);
                    }
                    if p.gap.is_some() && super::controls::reset(ui).clicked() {
                        p.gap = None;
                    }
                });
                ui.end_row();
            });
            super::controls::rule(ui);
            hint(ui, t!("set-look-opts-starts-from-appearance-what-you-change-here-appl-3"));
            ui.add_space(10.0);
            editor(ui, &format!("shell-look-panel-{sel}"), &mut self.s.panels[sel].look, parent, t!("set-look-opts-appearance"), &colors, true, self.s.border_panels, true);
        });
    }
}
