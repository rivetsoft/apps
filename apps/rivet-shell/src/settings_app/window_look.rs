//! Appearance, Window Look: the compositor's gaps, borders, corners, unfocused opacity and
//! shadows, written to an overrides file the compositor's config includes (see comp.rs).

use rivet_i18n::t;
use eframe::egui;

use super::{SettingsApp, hint, section};
use crate::comp;
use crate::sys::Compositor;

fn name(p: &std::path::Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

/// A row's name, with Softcore's mark when the row sets Softcore's `key`.
fn labelled(ui: &mut egui::Ui, text: &str, key: &str) {
    ui.horizontal(|ui| {
        ui.label(text);
        super::softcore_page::trace_mark(ui, key, text);
    });
}

impl SettingsApp {
    pub(super) fn window_look_section(&mut self, ui: &mut egui::Ui) {
        // Checks: RIVET_SHELL_COMP=1 shows it turned on.
        if crate::config::NO_SAVE.load(std::sync::atomic::Ordering::Relaxed) && std::env::var("RIVET_SHELL_COMP").as_deref() == Ok("1") {
            self.s.comp_on = true;
        }
        let comp = Compositor::detect();
        let target = comp::target(comp);
        let ctx = ui.ctx().clone();
        // Whether the config includes ours: read again every couple of seconds (it's a file).
        let key = egui::Id::unique("window-look-included");
        let now = ctx.input(|i| i.time);
        let included = target.as_ref().is_some_and(|t| {
            let cached = ctx.data(|d| d.get_temp::<(f64, bool)>(key));
            match cached {
                Some((at, v)) if now - at < 2.0 => v,
                _ => {
                    let v = comp::included(t);
                    ctx.data_mut(|d| d.insert_temp(key, (now, v)));
                    v
                }
            }
        });
        let simple = self.s.settings_simple;
        let msg_key = egui::Id::unique("window-look-msg");
        let mut msg: Option<Result<String, String>> = ctx.data(|d| d.get_temp(msg_key));

        section(ui, "Window Look", &mut |ui| {
            let Some(t) = &target else {
                hint(ui, &t!("set-window-look-set-in-own-settings", comp = comp.name()));
                return;
            };
            let s = &mut self.s;
            super::controls::master(ui, &mut s.comp_on, t!("set-window-look-set-here", comp = comp.name()));
            hint(ui, t!("set-window-look-borders-can-follow-the-accent-and-change-with-th"));
            if s.comp_on {
                super::controls::rule(ui);
                if !included {
                    let warn = rivet_look::theme::status(ui.ctx()).warning;
                    ui.label(egui::RichText::new(t!("set-window-look-doesnt-include", file = name(&t.main))).color(warn));
                    ui.add_space(4.0);
                    if super::controls::button(ui, super::controls::Icon::Plus, &t!("set-displays-add-the-include", file = name(&t.main))).clicked() {
                        let (accent, dark) = comp::shell_look(s);
                        let look = comp::Look::from(s, accent, dark);
                        msg = Some(comp::add_include(t, Some(&look), &s.displays).map(|_| t!("set-displays-added-original-saved", file = name(&t.main))));
                        ctx.data_mut(|d| d.remove::<(f64, bool)>(key));
                    }
                    hint(ui, &t!("set-window-look-adds-one-line", file = name(&t.main), niri = if t.comp == Compositor::Niri { "yes" } else { "no" }));
                }
                match &msg {
                    Some(Ok(m)) => hint(ui, m),
                    Some(Err(e)) => {
                        ui.label(egui::RichText::new(e).color(rivet_look::theme::status(ui.ctx()).danger));
                    }
                    None => {}
                }
                ui.add_space(10.0);
                if simple {
                    rivet_look::prefs::grid(ui, "window-look-simple", |ui| {
                        ui.label(t!("set-window-look-windows"));
                        if let Some(i) = super::presets::row(ui, &super::presets::WINDOWS, super::presets::windows(s)) {
                            super::presets::set_windows(s, i);
                        }
                        ui.end_row();
                    });
                    if comp != Compositor::Softcore {
                        super::controls::switch(ui, &mut s.comp_accent_borders, t!("set-window-look-focused-windows-border-in-the-accent-color"));
                    }
                    return;
                }
                rivet_look::prefs::grid(ui, "window-look", |ui| {
                    labelled(ui, t!("set-window-look-gaps-between-windows"), "gaps");
                    ui.add(egui::Slider::new(&mut s.comp_gaps_in, 0..=32).suffix(format!(" {}", t!("set-window-look-px")))).accessible_name(t!("set-window-look-gaps-between-windows"));
                    ui.end_row();
                    labelled(ui, t!("set-window-look-gaps-at-the-screens-edges"), "gaps_out");
                    ui.add(egui::Slider::new(&mut s.comp_gaps_out, 0..=64).suffix(format!(" {}", t!("set-window-look-px")))).accessible_name(t!("set-window-look-gaps-at-the-screens-edges"));
                    ui.end_row();
                    labelled(ui, t!("set-window-look-border"), "border");
                    ui.add(egui::Slider::new(&mut s.comp_border, 0..=8).suffix(format!(" {}", t!("set-window-look-px")))).accessible_name(t!("set-window-look-border"));
                    ui.end_row();
                    labelled(ui, t!("set-window-look-rounded-corners"), "radius");
                    ui.add(egui::Slider::new(&mut s.comp_radius, 0..=24).suffix(format!(" {}", t!("set-window-look-px")))).accessible_name(t!("set-window-look-rounded-corners"));
                    ui.end_row();
                    labelled(ui, t!("set-window-look-unfocused-windows"), "inactive_opacity");
                    let mut pct = (s.comp_inactive_opacity * 100.0).round() as u32;
                    if ui.add(egui::Slider::new(&mut pct, 50..=100).suffix(t!("set-window-look-opaque"))).accessible_name(t!("set-window-look-unfocused-windows")).changed() {
                        s.comp_inactive_opacity = pct as f32 / 100.0;
                    }
                    ui.end_row();
                    // Softcore's borders follow the accent by themselves, and its own page sets them.
                    ui.label("");
                    if comp == Compositor::Softcore {
                        hint(ui, t!("set-window-look-border-colors-are-on-the-softcore-page"));
                    } else {
                        super::controls::switch(ui, &mut s.comp_accent_borders, t!("set-window-look-focused-windows-border-in-the-accent-color"));
                    }
                    ui.end_row();
                    ui.label("");
                    ui.horizontal(|ui| {
                        super::controls::switch(ui, &mut s.comp_shadows, t!("set-window-look-shadows-under-windows"));
                        super::softcore_page::trace_mark(ui, "shadows", t!("set-window-look-shadows-under-windows"));
                    });
                    ui.end_row();
                });
            }
        });
        ctx.data_mut(|d| match &msg {
            Some(m) => {
                d.insert_temp(msg_key, m.clone());
            }
            None => d.remove::<Result<String, String>>(msg_key),
        });
        // Written straight away (the shell does too, when it's running), when something changed.
        let Some(t) = target else { return };
        let snap = (self.s.comp_on, self.s.comp_gaps_in, self.s.comp_gaps_out, self.s.comp_border, self.s.comp_radius, self.s.comp_accent_borders, (self.s.comp_inactive_opacity * 100.0) as u32, self.s.comp_shadows, self.s.accent, self.s.follow_desktop_colors, self.s.theme);
        let snap_key = egui::Id::unique("window-look-applied");
        let first = ctx.data(|d| d.get_temp::<String>(snap_key)).is_none();
        let now_s = format!("{snap:?}");
        if ctx.data(|d| d.get_temp::<String>(snap_key)).as_deref() != Some(now_s.as_str()) {
            ctx.data_mut(|d| d.insert_temp(snap_key, now_s));
            if !first && !crate::config::NO_SAVE.load(std::sync::atomic::Ordering::Relaxed) {
                let _ = comp::apply_now(t.comp, &self.s);
            }
        }
    }
}
