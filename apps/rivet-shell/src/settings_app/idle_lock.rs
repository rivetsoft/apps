//! The Idle & Lock page: what happens as the computer sits untouched, and the lock screen.

use eframe::egui;

use super::{SettingsApp, hint, section};

/// The times offered, in seconds (0: never).
const TIMES: [u32; 12] = [0, 30, 60, 120, 180, 300, 600, 900, 1200, 1800, 2700, 3600];

fn time_label(secs: u32) -> String {
    match secs {
        0 => "Never".into(),
        s if s < 60 => format!("{s} seconds"),
        60 => "1 minute".into(),
        s if s < 3600 && s % 60 != 0 => format!("{} min {} s", s / 60, s % 60),
        s if s < 3600 => format!("{} minutes", s / 60),
        3600 => "1 hour".into(),
        s => format!("{:.1} hours", s as f32 / 3600.0),
    }
}

/// A time picked from the list (a time set by hand that isn't in it shows too).
fn time_combo(ui: &mut egui::Ui, id: &str, v: &mut u32) {
    egui::ComboBox::from_id_salt(id).selected_text(time_label(*v)).width(150.0).show_ui(ui, |ui| {
        let mut all = TIMES.to_vec();
        if !all.contains(v) {
            all.push(*v);
            all.sort();
        }
        for t in all {
            ui.selectable_value(v, t, time_label(t));
        }
    }).response.accessible_name(match id { "idle-dim" => "Dim the screen", "idle-lock" => "Lock", "idle-off" => "Turn the screens off", _ => "Suspend" });
}

/// What the idle times come to, in one line: "Dims at 4 min, locks at 5 min and turns the
/// screen off at 10 min."
fn timing_words(s: &crate::config::Settings) -> String {
    let at = |secs: u32| if secs.is_multiple_of(60) { format!("{} min", secs / 60) } else { format!("{secs} s") };
    let parts: Vec<String> = [(s.idle_dim, "dims"), (s.idle_lock, "locks"), (s.idle_screen_off, "turns the screen off"), (s.idle_suspend, "suspends")].into_iter().filter(|(secs, _)| *secs > 0).map(|(secs, what)| format!("{what} at {}", at(secs))).collect();
    let mut t = match parts.as_slice() {
        [] => return "Nothing happens when idle.".into(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    };
    t.replace_range(..1, &t[..1].to_uppercase());
    t + "."
}

impl SettingsApp {
    pub(super) fn idle_page(&mut self, ui: &mut egui::Ui) {
        let other = crate::idle::other_daemon();
        let simple = self.s.settings_simple;
        section(ui, "When idle", &mut |ui| {
            let s = &mut self.s;
            super::controls::master(ui, &mut s.idle_on, "Let Rivet Shell handle idle");
            if let Some(d) = &other {
                let warn = rivet_look::theme::status(ui.ctx()).warning;
                ui.label(egui::RichText::new(format!("{d} is also running, so each step would happen twice. Stop {d}, or turn this off and let {d} handle idle.")).color(warn));
            } else {
                hint(ui, "Each step counts from your last key press or mouse move. Playing video and Keep Awake hold them off.");
            }
            if !s.idle_on {
                return;
            }
            super::controls::rule(ui);
            if simple {
                rivet_look::prefs::grid(ui, "idle-simple", |ui| {
                    ui.label("Timing");
                    if let Some(i) = super::presets::row(ui, &super::presets::TIMINGS, super::presets::timing(s)) {
                        super::presets::set_timing(s, i);
                    }
                    ui.end_row();
                });
                hint(ui, &timing_words(s));
            } else {
                rivet_look::prefs::grid(ui, "idle-times", |ui| {
                    ui.label("Dim the screen");
                    time_combo(ui, "idle-dim", &mut s.idle_dim);
                    ui.end_row();
                    ui.label("Lock");
                    time_combo(ui, "idle-lock", &mut s.idle_lock);
                    ui.end_row();
                    ui.label("Turn the screens off");
                    time_combo(ui, "idle-off", &mut s.idle_screen_off);
                    ui.end_row();
                    ui.label("Suspend");
                    time_combo(ui, "idle-suspend", &mut s.idle_suspend);
                    ui.end_row();
                });
            }
            super::controls::rule(ui);
            super::controls::switch(ui, &mut s.idle_media, "Not while music or a video plays");
            hint(ui, "Any player that shows in Now Playing counts.");
        });
        section(ui, "Lock screen", &mut |ui| {
            let s = &mut self.s;
            super::controls::switch(ui, &mut s.lock_on_sleep, "Lock before the computer sleeps");
            super::controls::rule(ui);
            let mut own = s.lock_cmd.trim().is_empty();
            rivet_look::prefs::grid(ui, "lock-with", |ui| {
                ui.label("Lock with");
                super::panel_editor::segmented(ui, &mut own, &[(true, "Rivet Shell"), (false, "Another Program")]);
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
                    ui.label("Layout");
                    let layout = match style {
                        rivet_lockscreen::Style::Modern | rivet_lockscreen::Style::Glass => &mut s.lock_modern,
                        rivet_lockscreen::Style::Retro => &mut s.lock_retro,
                    };
                    let choices: Vec<_> = rivet_lockscreen::Layout::for_style(style).iter().map(|l| (*l, l.label())).collect();
                    super::panel_editor::segmented(ui, layout, &choices);
                    ui.end_row();
                    ui.label("Shows");
                    if let Some(i) = super::presets::row(ui, &super::presets::LOCK_SHOWS, super::presets::lock_shows(s)) {
                        super::presets::set_lock_shows(s, i);
                    }
                    ui.end_row();
                    ui.label("Wallpaper");
                    if let Some(i) = super::presets::row(ui, &super::presets::LOCK_WALLS, super::presets::lock_wall(s)) {
                        super::presets::set_lock_wall(s, i);
                    }
                    ui.end_row();
                    ui.label("Message");
                    if ui.add(egui::TextEdit::singleline(&mut s.lock_note).desired_width(260.0).char_limit(120).hint_text("Back at 2")).accessible_name("Message").changed() {
                        s.lock_note = s.lock_note.replace(['\n', '\t'], " ");
                    }
                    ui.end_row();
                });
            } else if own {
                let style = rivet_look::style::desktop();
                rivet_look::prefs::grid(ui, "lock-layout", |ui| {
                    ui.label("Layout");
                    let layout = match style {
                        rivet_lockscreen::Style::Modern | rivet_lockscreen::Style::Glass => &mut s.lock_modern,
                        rivet_lockscreen::Style::Retro => &mut s.lock_retro,
                    };
                    let choices: Vec<_> = rivet_lockscreen::Layout::for_style(style).iter().map(|l| (*l, l.label())).collect();
                    super::panel_editor::segmented(ui, layout, &choices);
                    ui.end_row();
                });
                hint(ui, "These follow the style chosen on the Appearance page.");
                super::controls::rule(ui);
                super::controls::switch(ui, &mut s.lock_date, "Show the date");
                super::controls::switch(ui, &mut s.lock_user, "Show your picture and name");
                super::controls::switch(ui, &mut s.lock_battery, "Show the battery");
                super::controls::switch(ui, &mut s.lock_media, "Show what's playing");
                hint(ui, "Anyone at the computer can pause or skip it without unlocking.");
                super::controls::switch(ui, &mut s.lock_power, "Show suspend, restart and shut down buttons");
                super::controls::rule(ui);
                super::controls::switch(ui, &mut s.lock_blur, "Blur the wallpaper");
                rivet_look::prefs::grid(ui, "lock-wall", |ui| {
                    ui.label("Darken the wallpaper");
                    let mut d = s.lock_dim as f32;
                    if ui.add(egui::Slider::new(&mut d, 0.0..=80.0).step_by(5.0).fixed_decimals(0).suffix("%")).accessible_name("Darken the wallpaper").changed() {
                        s.lock_dim = d as u8;
                    }
                    ui.end_row();
                    ui.label("Message");
                    if ui.add(egui::TextEdit::singleline(&mut s.lock_note).desired_width(260.0).char_limit(120).hint_text("Back at 2")).accessible_name("Message").changed() {
                        s.lock_note = s.lock_note.replace(['\n', '\t'], " ");
                    }
                    ui.end_row();
                });
                hint(ui, "Shown on the lock screen and the login screen, such as who to call if this computer is found.");
                ui.add_space(10.0);
                if super::controls::primary(ui, super::controls::Icon::Play, "Try It").on_hover_text("Shows the lock screen without locking anything. Press Escape to leave.").clicked()
                    && let Ok(exe) = std::env::current_exe()
                {
                    {
                        let _ = std::process::Command::new(exe).args(["lock", "--preview"]).stdin(std::process::Stdio::null()).spawn();
                    }
                }
            } else {
                rivet_look::prefs::grid(ui, "lock-cmd", |ui| {
                    ui.label("Command");
                    ui.add(egui::TextEdit::singleline(&mut s.lock_cmd).desired_width(260.0).font(egui::TextStyle::Monospace)).accessible_name("Command");
                    ui.end_row();
                });
                hint(ui, "Use a locker that stays open until you unlock (swaylock without -f).");
            }
        });
        section(ui, "Passwords", &mut |ui| {
            super::controls::switch(ui, &mut self.s.ask_passwords, "Ask for the password when an app needs administrator rights");
            hint(ui, "If another password prompt is already running, it asks instead.");
        });
        section(ui, "Keys", &mut |ui| {
            hint(ui, "Bind this in your compositor's settings.");
            ui.add_space(6.0);
            super::controls::command(ui, "Lock the screen", "rivet-shell msg lock");
            hint(ui, "loginctl lock-session does the same, while the shell runs.");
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
