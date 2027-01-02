//! The Idle & Lock page: what happens as the computer sits untouched, and the lock screen.

use eframe::egui;
use rivet_i18n::t;

use super::{SettingsApp, hint, section};

/// The times offered, in seconds (0: never).
const TIMES: [u32; 12] = [0, 30, 60, 120, 180, 300, 600, 900, 1200, 1800, 2700, 3600];

fn time_label(secs: u32) -> String {
    match secs {
        0 => t!("set-idle-lock-never").into(),
        s if s < 60 => t!("set-idle-lock-seconds", n = s),
        60 => t!("set-idle-lock-1-minute").into(),
        s if s < 3600 && s % 60 != 0 => t!("set-idle-lock-min-s", min = s / 60, s = s % 60),
        s if s < 3600 => t!("set-idle-lock-minutes", n = s / 60),
        3600 => t!("set-idle-lock-1-hour").into(),
        s => t!("set-idle-lock-hours", n = rivet_i18n::fmt::decimal(s as f64 / 3600.0, 1)),
    }
}

/// A time picked from the list (a time set by hand that isn't in it shows too).
fn time_combo(ui: &mut egui::Ui, id: &str, v: &mut u32) {
    egui::ComboBox::from_id_salt(id)
        .selected_text(time_label(*v))
        .width(150.0)
        .show_ui(ui, |ui| {
            let mut all = TIMES.to_vec();
            if !all.contains(v) {
                all.push(*v);
                all.sort();
            }
            for t in all {
                ui.selectable_value(v, t, time_label(t));
            }
        })
        .response
        .accessible_name(match id {
            "idle-dim" => t!("set-idle-lock-dim-the-screen"),
            "idle-lock" => t!("set-idle-lock-lock"),
            "idle-off" => t!("set-idle-lock-turn-the-screens-off"),
            _ => t!("set-idle-lock-suspend"),
        });
}

/// What the idle times come to, in one line: "Dims at 4 min, locks at 5 min and turns the
/// screen off at 10 min."
fn timing_words(s: &crate::config::Settings) -> String {
    let at = |secs: u32| if secs.is_multiple_of(60) { t!("set-idle-lock-at-min", n = secs / 60) } else { t!("set-idle-lock-at-s", n = secs) };
    let parts: Vec<String> = [(s.idle_dim, "dim"), (s.idle_lock, "lock"), (s.idle_screen_off, "off"), (s.idle_suspend, "suspend")].into_iter().filter(|(secs, _)| *secs > 0).map(|(secs, what)| t!("set-idle-lock-step-at", step = what, time = at(secs))).collect();
    let mut t = match parts.as_slice() {
        [] => return t!("set-idle-lock-nothing-happens-when-idle").into(),
        [one] => one.clone(),
        [rest @ .., last] => t!("set-panel-editor-and", first = rest.join(t!("set-panel-editor-list-sep")), last = last.as_str()),
    };
    if let Some(c) = t.chars().next() {
        t.replace_range(..c.len_utf8(), &c.to_uppercase().to_string());
    }
    t!("set-idle-lock-timing-sentence", steps = t)
}

impl SettingsApp {
    pub(super) fn idle_page(&mut self, ui: &mut egui::Ui) {
        let other = crate::idle::other_daemon();
        let simple = self.s.settings_simple;
        section(ui, "When idle", &mut |ui| {
            let s = &mut self.s;
            super::controls::master(ui, &mut s.idle_on, t!("set-idle-lock-let-rivet-shell-handle-idle"));
            if let Some(d) = &other {
                let warn = rivet_look::theme::status(ui.ctx()).warning;
                ui.label(egui::RichText::new(t!("set-idle-lock-also-running", d = d.to_string())).color(warn));
            } else {
                hint(ui, t!("set-idle-lock-each-step-counts-from-your-last-key-press-or-mou"));
            }
            if !s.idle_on {
                return;
            }
            super::controls::rule(ui);
            if simple {
                rivet_look::prefs::grid(ui, "idle-simple", |ui| {
                    ui.label(t!("set-idle-lock-timing"));
                    if let Some(i) = super::presets::row(ui, &super::presets::TIMINGS, super::presets::timing(s)) {
                        super::presets::set_timing(s, i);
                    }
                    ui.end_row();
                });
                hint(ui, &timing_words(s));
            } else {
                rivet_look::prefs::grid(ui, "idle-times", |ui| {
                    ui.label(t!("set-idle-lock-dim-the-screen"));
                    time_combo(ui, "idle-dim", &mut s.idle_dim);
                    ui.end_row();
                    ui.label(t!("set-idle-lock-lock"));
                    time_combo(ui, "idle-lock", &mut s.idle_lock);
                    ui.end_row();
                    ui.label(t!("set-idle-lock-turn-the-screens-off"));
                    time_combo(ui, "idle-off", &mut s.idle_screen_off);
                    ui.end_row();
                    ui.label(t!("set-idle-lock-suspend"));
                    time_combo(ui, "idle-suspend", &mut s.idle_suspend);
                    ui.end_row();
                });
            }
            super::controls::rule(ui);
            super::controls::switch(ui, &mut s.idle_media, t!("set-idle-lock-not-while-music-or-a-video-plays"));
            hint(ui, t!("set-idle-lock-any-player-that-shows-in-now-playing-counts"));
        });
        section(ui, "Lock screen", &mut |ui| {
            let s = &mut self.s;
            // logind tells the shell the computer is about to sleep; FreeBSD has none to.
            if cfg!(target_os = "linux") {
                super::controls::switch(ui, &mut s.lock_on_sleep, t!("set-idle-lock-lock-before-the-computer-sleeps"));
                super::controls::rule(ui);
            }
            let mut own = s.lock_cmd.trim().is_empty();
            rivet_look::prefs::grid(ui, "lock-with", |ui| {
                ui.label(t!("set-idle-lock-lock-with"));
                super::panel_editor::segmented(ui, &mut own, &[(true, "Rivet Shell"), (false, t!("set-idle-lock-another-program"))]);
                ui.end_row();
            });
            if own && !s.lock_cmd.trim().is_empty() {
                s.lock_cmd.clear();
            } else if !own && s.lock_cmd.trim().is_empty() {
                s.lock_cmd = ["hyprlock", "swaylock"].into_iter().find(|p| crate::sys::has(p)).unwrap_or("swaylock").to_string();
            }
            ui.add_space(6.0);
            if own && simple {
                let style = rivet_look::style::desktop();
                rivet_look::prefs::grid(ui, "lock-simple", |ui| {
                    ui.label(t!("set-idle-lock-layout"));
                    let layout = match style {
                        rivet_lockscreen::Style::Modern | rivet_lockscreen::Style::Glass | rivet_lockscreen::Style::Beige => &mut s.lock_modern,
                        rivet_lockscreen::Style::Retro => &mut s.lock_retro,
                    };
                    let choices: Vec<_> = rivet_lockscreen::Layout::for_style(style).iter().map(|l| (*l, l.label())).collect();
                    super::panel_editor::segmented(ui, layout, &choices);
                    ui.end_row();
                    ui.label(t!("set-idle-lock-shows"));
                    if let Some(i) = super::presets::row(ui, &super::presets::LOCK_SHOWS, super::presets::lock_shows(s)) {
                        super::presets::set_lock_shows(s, i);
                    }
                    ui.end_row();
                    ui.label(t!("set-idle-lock-wallpaper"));
                    if let Some(i) = super::presets::row(ui, &super::presets::LOCK_WALLS, super::presets::lock_wall(s)) {
                        super::presets::set_lock_wall(s, i);
                    }
                    ui.end_row();
                    ui.label(t!("set-idle-lock-message"));
                    if ui.add(egui::TextEdit::singleline(&mut s.lock_note).desired_width(260.0).char_limit(120).hint_text(t!("set-idle-lock-back-at-2"))).accessible_name(t!("set-idle-lock-message")).changed() {
                        s.lock_note = s.lock_note.replace(['\n', '\t'], " ");
                    }
                    ui.end_row();
                });
            } else if own {
                let style = rivet_look::style::desktop();
                rivet_look::prefs::grid(ui, "lock-layout", |ui| {
                    ui.label(t!("set-idle-lock-layout"));
                    let layout = match style {
                        rivet_lockscreen::Style::Modern | rivet_lockscreen::Style::Glass | rivet_lockscreen::Style::Beige => &mut s.lock_modern,
                        rivet_lockscreen::Style::Retro => &mut s.lock_retro,
                    };
                    let choices: Vec<_> = rivet_lockscreen::Layout::for_style(style).iter().map(|l| (*l, l.label())).collect();
                    super::panel_editor::segmented(ui, layout, &choices);
                    ui.end_row();
                });
                hint(ui, t!("set-idle-lock-these-follow-the-style-chosen-on-the-appearance"));
                super::controls::rule(ui);
                super::controls::switch(ui, &mut s.lock_date, t!("set-idle-lock-show-the-date"));
                super::controls::switch(ui, &mut s.lock_user, t!("set-idle-lock-show-your-picture-and-name"));
                super::controls::switch(ui, &mut s.lock_battery, t!("set-idle-lock-show-the-battery"));
                super::controls::switch(ui, &mut s.lock_media, t!("set-idle-lock-show-whats-playing"));
                hint(ui, t!("set-idle-lock-anyone-at-the-computer-can-pause-or-skip-it-with"));
                super::controls::switch(ui, &mut s.lock_power, t!("set-idle-lock-show-suspend-restart-and-shut-down-buttons"));
                super::controls::rule(ui);
                super::controls::switch(ui, &mut s.lock_blur, t!("set-idle-lock-blur-the-wallpaper"));
                rivet_look::prefs::grid(ui, "lock-wall", |ui| {
                    ui.label(t!("set-idle-lock-darken-the-wallpaper"));
                    let mut d = s.lock_dim as f32;
                    if ui.add(egui::Slider::new(&mut d, 0.0..=80.0).step_by(5.0).fixed_decimals(0).suffix("%")).accessible_name(t!("set-idle-lock-darken-the-wallpaper")).changed() {
                        s.lock_dim = d as u8;
                    }
                    ui.end_row();
                    ui.label(t!("set-idle-lock-message"));
                    if ui.add(egui::TextEdit::singleline(&mut s.lock_note).desired_width(260.0).char_limit(120).hint_text(t!("set-idle-lock-back-at-2"))).accessible_name(t!("set-idle-lock-message")).changed() {
                        s.lock_note = s.lock_note.replace(['\n', '\t'], " ");
                    }
                    ui.end_row();
                });
                hint(ui, t!("set-idle-lock-shown-on-the-lock-screen-and-the-login-screen-su"));
                ui.add_space(10.0);
                if super::controls::primary(ui, super::controls::Icon::Play, t!("set-idle-lock-try-it")).on_hover_text(t!("set-idle-lock-shows-the-lock-screen-without-locking-anything-p")).clicked()
                    && let Ok(exe) = std::env::current_exe()
                {
                    {
                        let _ = std::process::Command::new(exe).args(["lock", "--preview"]).stdin(std::process::Stdio::null()).spawn();
                    }
                }
            } else {
                rivet_look::prefs::grid(ui, "lock-cmd", |ui| {
                    ui.label(t!("set-idle-lock-command"));
                    ui.add(egui::TextEdit::singleline(&mut s.lock_cmd).desired_width(260.0).font(egui::TextStyle::Monospace)).accessible_name(t!("set-idle-lock-command"));
                    ui.end_row();
                });
                hint(ui, t!("set-idle-lock-use-a-locker-that-stays-open-until-you-unlock-sw"));
            }
        });
        section(ui, "Passwords", &mut |ui| {
            super::controls::switch(ui, &mut self.s.ask_passwords, t!("set-idle-lock-ask-for-the-password-when-an-app-needs-administr"));
            hint(ui, t!("set-idle-lock-if-another-password-prompt-is-already-running-it"));
        });
        let cmd = "rivet-shell msg lock";
        let has_keys = super::shortcuts::any(&[cmd]);
        if simple && !has_keys {
            return;
        }
        section(ui, "Keys", &mut |ui| {
            super::shortcuts::lead(ui, &[cmd], t!("set-idle-lock-bind-this-in-your-compositors-settings"));
            ui.add_space(6.0);
            super::shortcuts::row(ui, simple, t!("set-idle-lock-lock-the-screen"), cmd);
            if !has_keys {
                hint(ui, t!("set-idle-lock-loginctl-lock-session-does-the-same-while-the-sh"));
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timing_reads() {
        let s = crate::config::Settings::default();
        assert_eq!(timing_words(&s), "Dims at 4 min, locks at 5 min and turns the screen off at 10 min.");
        let s = crate::config::Settings { idle_dim: 0, ..s };
        assert_eq!(timing_words(&s), "Locks at 5 min and turns the screen off at 10 min.");
        let s = crate::config::Settings { idle_screen_off: 0, ..s };
        assert_eq!(timing_words(&s), "Locks at 5 min.");
        let s = crate::config::Settings { idle_lock: 0, ..s };
        assert_eq!(timing_words(&s), "Nothing happens when idle.");
    }
}
