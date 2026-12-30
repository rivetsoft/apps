//! The Date & Time page: how the panel writes the time, and the computer's clock and time zone.

use eframe::egui;
use rivet_i18n::t;

use super::remote::Remote;
use super::search_menu::search_menu;
use super::{SettingsApp, controls, hint, section};
use crate::config::{ClockDate, clock_format_for, clock_parts};
use crate::timedate::{self, Time};

pub(super) struct State {
    time: Remote<Time>,
    /// Whether the zone can follow where the computer is; asked once.
    locate: Option<bool>,
    /// The date and time being set by hand: year, month, day, hour and minute.
    manual: Option<[i32; 5]>,
}

impl State {
    pub(super) fn new(shot: bool) -> State {
        if !shot {
            return State { time: Remote::default(), locate: None, manual: None };
        }
        let zones = ["America/Chicago", "America/Denver", "America/Los_Angeles", "America/New_York", "Europe/Berlin", "Europe/London", "Asia/Tokyo", "UTC"];
        // Checks: RIVET_SHELL_CLOCK=manual shows the clock set by hand.
        let ntp = std::env::var("RIVET_SHELL_CLOCK").is_ok_and(|v| v != "manual") || std::env::var_os("RIVET_SHELL_CLOCK").is_none();
        State { time: Remote::sample(Time { ntp, can_ntp: true, zone: "America/New_York".into(), zones: zones.map(String::from).to_vec() }), locate: Some(true), manual: None }
    }
}

/// The date and time now, as the fields for setting it show it.
fn fields_now() -> [i32; 5] {
    use chrono::{Datelike, Timelike};
    let now = chrono::Local::now();
    [now.year(), now.month() as i32, now.day() as i32, now.hour() as i32, now.minute() as i32]
}

/// A local date and time in microseconds since 1970, or None when there's no such time (the
/// 31st of a short month, or an hour skipped when the clocks go forward).
fn micros_of(f: [i32; 5]) -> Option<i64> {
    use chrono::TimeZone;
    let [y, mo, d, h, mi] = f;
    chrono::Local.with_ymd_and_hms(y, u32::try_from(mo).ok()?, u32::try_from(d).ok()?, u32::try_from(h).ok()?, u32::try_from(mi).ok()?, 0).earliest().map(|t| t.timestamp_micros())
}

/// The date part of the clock as the person would see it now.
fn date_sample(date: ClockDate) -> String {
    match date {
        ClockDate::None => t!("set-datetime-no-date").to_string(),
        ClockDate::Short => crate::ui::clock_text(&chrono::Local::now(), "%a %b %-d"),
        ClockDate::Long => crate::ui::clock_text(&chrono::Local::now(), "%A %-d %B"),
        ClockDate::Iso => chrono::Local::now().format("%Y-%m-%d").to_string(), // check-app: allow (the ISO date, the same in every language)
    }
}

impl SettingsApp {
    pub(super) fn datetime_page(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        section(ui, "Clock", &mut |ui| {
            let (mut hours24, date) = clock_parts(&self.s.clock_format);
            let mut chosen = date;
            rivet_look::prefs::grid(ui, "shell-clock", |ui| {
                ui.label(t!("set-datetime-time"));
                let was = hours24;
                super::panel_editor::segmented(ui, &mut hours24, &[(true, t!("set-datetime-24-hour")), (false, t!("set-datetime-12-hour"))]);
                if hours24 != was {
                    self.s.clock_format = clock_format_for(hours24, date.unwrap_or(ClockDate::Short));
                }
                ui.end_row();
                ui.label(t!("set-datetime-date"));
                egui::ComboBox::from_id_salt("shell-clock-date").width(220.0).selected_text(date.map_or_else(|| t!("set-datetime-custom").to_string(), date_sample)).show_ui(ui, |ui| {
                    for d in [ClockDate::None, ClockDate::Short, ClockDate::Long, ClockDate::Iso] {
                        if ui.selectable_label(chosen == Some(d), date_sample(d)).clicked() {
                            chosen = Some(d);
                        }
                    }
                });
                ui.end_row();
                ui.label(t!("set-datetime-shows-as"));
                ui.label(crate::ui::clock_text(&chrono::Local::now(), &self.s.clock_format));
                ui.end_row();
            });
            if chosen != date
                && let Some(d) = chosen
            {
                self.s.clock_format = clock_format_for(hours24, d);
            }
        });
        if !timedate::available() && self.shot.is_none() {
            return;
        }
        self.datetime.time.tend(&ctx, timedate::read);
        let Some(time) = self.datetime.time.value.clone() else {
            section(ui, "Time zone", &mut |ui| match &self.datetime.time.error {
                Some(e) => failed(ui, e),
                None => hint(ui, t!("set-datetime-reading")),
            });
            return;
        };
        let locate = *self.datetime.locate.get_or_insert_with(timedate::can_locate);
        let remote = &mut self.datetime.time;
        let manual = &mut self.datetime.manual;
        section(ui, "Time", &mut |ui| {
            let mut ntp = time.ntp;
            let usable = time.can_ntp && !remote.busy();
            if ui.add_enabled_ui(usable, |ui| controls::switch(ui, &mut ntp, t!("set-datetime-automatic-time"))).inner.changed() {
                remote.change(&ctx, timedate::read, move || timedate::set_ntp(ntp));
            }
            if !time.can_ntp {
                hint(ui, t!("set-datetime-no-time-service"));
            }
            if ntp && time.can_ntp {
                manual.take();
                return;
            }
            let fields = manual.get_or_insert_with(fields_now);
            ui.add_space(8.0);
            rivet_look::prefs::grid(ui, "shell-set-time", |ui| {
                ui.label(t!("set-datetime-manual"));
                ui.horizontal(|ui| {
                    let names = [t!("set-datetime-year"), t!("set-datetime-month"), t!("set-datetime-day"), t!("set-datetime-hour"), t!("set-datetime-minute")];
                    let ranges = [1970..=2099, 1..=12, 1..=31, 0..=23, 0..=59];
                    for (i, (name, range)) in names.into_iter().zip(ranges).enumerate() {
                        if i == 3 {
                            ui.add_space(12.0);
                        }
                        let width = if i == 0 { 4 } else { 2 };
                        ui.add(egui::DragValue::new(&mut fields[i]).range(range).custom_formatter(move |v, _| format!("{:0width$}", v as i64))).accessible_name(name);
                    }
                });
                ui.end_row();
            });
            ui.add_space(6.0);
            let when = micros_of(*fields);
            if controls::button_if(ui, when.is_some() && !remote.busy(), controls::Icon::Check, t!("set-datetime-set-time")).clicked()
                && let Some(when) = when
            {
                remote.change(&ctx, timedate::read, move || timedate::set_time(when));
            }
        });
        let auto = &mut self.s.timezone_auto;
        let zones: Vec<(String, String)> = time.zones.iter().map(|z| (z.clone(), z.replace('_', " "))).collect();
        section(ui, "Time zone", &mut |ui| {
            if locate {
                if controls::switch(ui, auto, t!("set-datetime-automatic-zone")).changed() && *auto {
                    remote.change(&ctx, timedate::read, || timedate::zone_here().and_then(|z| timedate::set_zone(&z)));
                }
                hint(ui, t!("set-datetime-automatic-zone-about"));
                ui.add_space(8.0);
            }
            let on_its_own = locate && *auto;
            ui.add_enabled_ui(!on_its_own && !remote.busy(), |ui| {
                if let Some(zone) = search_menu(ui, "shell-zone", t!("set-datetime-zone"), &time.zone.replace('_', " "), &zones, &time.zone)
                    && zone != time.zone
                {
                    remote.change(&ctx, timedate::read, move || timedate::set_zone(&zone));
                }
            });
            if let Some(e) = &remote.error {
                failed(ui, e);
            }
        });
    }
}

/// A change that didn't happen, and why.
pub(super) fn failed(ui: &mut egui::Ui, why: &str) {
    ui.add_space(6.0);
    let danger = rivet_look::theme::status(ui.ctx()).danger;
    ui.add(egui::Label::new(egui::RichText::new(why).size(12.0 * rivet_look::fonts::scale()).color(danger)).wrap());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_time_set_by_hand_is_one_that_exists() {
        assert!(micros_of([2026, 2, 31, 9, 0]).is_none());
        assert!(micros_of([2026, 13, 1, 9, 0]).is_none());
        let when = micros_of([2026, 7, 4, 9, 30]).unwrap();
        let back = chrono::DateTime::from_timestamp_micros(when).unwrap().with_timezone(&chrono::Local);
        assert_eq!(back.format("%Y-%m-%d %H:%M").to_string(), "2026-07-04 09:30");
    }
}
