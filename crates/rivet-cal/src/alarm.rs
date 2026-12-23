//! Reminders: an event's alarms (`VALARM`) and when each comes due, for the occurrences in a
//! span of time. Showing them is the app's. An alarm that sends mail (`ACTION:EMAIL`) is its
//! server's to send, so only the ones to show or sound are here.

use chrono::{Duration, Local, NaiveDateTime, NaiveTime};

use crate::event::{Event, When, instant, parse_duration};
use crate::ics::{Component, Prop};
use crate::store::Store;

/// When an alarm goes off.
#[derive(Clone, Debug, PartialEq)]
pub enum Trigger {
    /// As long before (negative) or after the event's start, or with `from_end` its end.
    From { by: Duration, from_end: bool },
    /// At a moment of its own.
    At(When),
}

/// The alarms an event shows or sounds, in the order it has them.
pub fn triggers(ev: &Event) -> Vec<Trigger> {
    ev.comp.subs("VALARM").filter(|a| shown(a)).filter_map(trigger_of).collect()
}

/// An alarm that shows or sounds here (`DISPLAY`, `AUDIO`, or none said).
fn shown(a: &Component) -> bool {
    matches!(a.text("ACTION").trim().to_ascii_uppercase().as_str(), "" | "DISPLAY" | "AUDIO")
}

fn trigger_of(a: &Component) -> Option<Trigger> {
    let p = a.prop("TRIGGER")?;
    if p.param("VALUE").is_some_and(|v| v.eq_ignore_ascii_case("DATE-TIME")) || !p.value.trim_start_matches(['-', '+']).starts_with('P') {
        return When::parse(&p.value, p.param("TZID")).map(Trigger::At);
    }
    let from_end = p.param("RELATED").is_some_and(|r| r.eq_ignore_ascii_case("END"));
    Some(Trigger::From { by: parse_duration(&p.value)?, from_end })
}

/// A simple reminder: as long before the start as `before`, shown.
pub fn alarm_before(before: Duration) -> Component {
    let mut a = Component::new("VALARM");
    a.set(Prop::new("ACTION", "DISPLAY"));
    a.set(Prop::new("DESCRIPTION", "Reminder"));
    a.set(Prop::new("TRIGGER", duration_text(-before)));
    a
}

/// A length as iCalendar writes it: `-PT10M`, `P1D`, `PT0S`.
pub fn duration_text(d: Duration) -> String {
    let sign = if d < Duration::zero() { "-" } else { "" };
    let s = d.num_seconds().unsigned_abs();
    if s == 0 {
        return "PT0S".into();
    }
    let (days, rest) = (s / 86_400, s % 86_400);
    let mut out = format!("{sign}P");
    if days > 0 {
        out.push_str(&format!("{days}D"));
    }
    if rest > 0 {
        out.push('T');
        let (h, m, sec) = (rest / 3600, rest % 3600 / 60, rest % 60);
        for (n, unit) in [(h, 'H'), (m, 'M'), (sec, 'S')] {
            if n > 0 {
                out.push_str(&format!("{n}{unit}"));
            }
        }
    }
    out
}

/// An event's reminder as the editor offers it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Reminder {
    #[default]
    None,
    /// As long as this before the start (zero: at the start; negative: after it).
    Before(Duration),
    /// Alarms the editor doesn't offer (several, at a set time, or from the end).
    Other,
}

pub fn reminder(ev: &Event) -> Reminder {
    match triggers(ev).as_slice() {
        [] => Reminder::None,
        [Trigger::From { by, from_end: false }] => Reminder::Before(-*by),
        _ => Reminder::Other,
    }
}

/// Give an event one reminder `before` its start, or none. Alarms that send mail are kept.
pub fn set_reminder(ev: &mut Event, before: Option<Duration>) {
    ev.comp.subs.retain(|c| c.name != "VALARM" || !shown(c));
    if let Some(b) = before {
        ev.comp.subs.push(alarm_before(b));
    }
}

/// One alarm coming due for one occurrence.
#[derive(Clone, Debug, PartialEq)]
pub struct Due {
    /// What names it however many calendars hold the event and whichever program wrote the
    /// file: the event's UID, the occurrence's original start and when it goes off, both on this
    /// computer's clock (so a copy written in UTC and one in the organizer's zone are one).
    pub key: String,
    /// When it goes off, on this computer's clock.
    pub at: NaiveDateTime,
    pub uid: String,
    pub summary: String,
    pub location: String,
    pub start: NaiveDateTime,
    pub end: NaiveDateTime,
    pub all_day: bool,
}

/// How far either side of a span occurrences are looked for: an alarm can go off up to a week
/// before its event, or a little after it starts.
const REACH: i64 = 8;

/// The alarms that go off from `from` until `to` (this computer's clock), earliest first, each
/// once however many calendars have its event. Subscriptions, calendars in `hidden` and
/// cancelled events give none.
pub fn due(store: &Store, from: NaiveDateTime, to: NaiveDateTime, hidden: &[String]) -> Vec<Due> {
    let mut out: Vec<Due> = Vec::new();
    for o in store.occurrences(from.date() - Duration::days(REACH), to.date() + Duration::days(REACH), hidden) {
        let cal = &store.calendars[o.cal];
        if cal.feed.is_some() {
            continue;
        }
        let ev = &cal.items[o.item].events[o.ev];
        if ev.cancelled() {
            continue;
        }
        let original = o.original.local().format("%Y%m%dT%H%M%S");
        for t in triggers(ev) {
            let at = match &t {
                Trigger::From { by, from_end } => later(if *from_end { o.end } else { o.start }, *by),
                Trigger::At(w) => w.local(),
            };
            if at < from || at >= to {
                continue;
            }
            let key = format!("{}|{original}|{}", ev.uid, at.format("%Y%m%dT%H%M%S")).replace(['\t', '\n', '\r'], " ");
            if out.iter().any(|d| d.key == key) {
                continue;
            }
            out.push(Due { key, at, uid: ev.uid.clone(), summary: ev.summary.clone(), location: ev.location.clone(), start: o.start, end: o.end, all_day: o.all_day });
        }
    }
    out.sort_by(|a, b| (a.at, &a.key).cmp(&(b.at, &b.key)));
    out
}

/// A time on this computer's clock moved on by `by` of real time, so a reminder an hour before
/// a meeting the morning the clocks change is still an hour before.
fn later(t: NaiveDateTime, by: Duration) -> NaiveDateTime {
    (instant(&Local, t) + by).naive_local()
}

/// Whether an alarm that went off at `at` is still worth showing at `now`: until its event ends,
/// and for half an hour after it went off. One missed while the computer was off for longer is
/// left out.
pub fn still_worth_it(d: &Due, now: NaiveDateTime) -> bool {
    let until = if d.all_day { d.end.date().and_time(NaiveTime::MIN) } else { d.end };
    d.at <= now && now < until.max(d.at + Duration::minutes(30))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn tmp(name: &str) -> std::path::PathBuf {
        let p = std::env::temp_dir().join(format!("rivet-cal-alarm-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        p
    }

    fn at(d: u32, h: u32, m: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 12, d).unwrap().and_hms_opt(h, m, 0).unwrap()
    }

    fn with(ev: &mut Event, alarm: &str) {
        let text = format!("BEGIN:VALARM\r\n{alarm}\r\nEND:VALARM\r\n");
        ev.comp.subs.extend(crate::ics::parse(&text));
    }

    #[test]
    fn triggers_are_read_as_programs_write_them() {
        let mut ev = Event::new("Dentist", When::Floating(at(10, 9, 0)), When::Floating(at(10, 10, 0)));
        with(&mut ev, "ACTION:DISPLAY\r\nTRIGGER:-PT15M");
        with(&mut ev, "ACTION:EMAIL\r\nTRIGGER:-P1D");
        with(&mut ev, "TRIGGER;RELATED=END:PT5M");
        with(&mut ev, "ACTION:AUDIO\r\nTRIGGER;VALUE=DATE-TIME:20261209T200000Z");
        assert_eq!(triggers(&ev), [Trigger::From { by: Duration::minutes(-15), from_end: false }, Trigger::From { by: Duration::minutes(5), from_end: true }, Trigger::At(When::Utc(NaiveDate::from_ymd_opt(2026, 12, 9).unwrap().and_hms_opt(20, 0, 0).unwrap().and_utc())),]);
    }

    #[test]
    fn a_reminder_set_here_replaces_the_shown_ones_and_keeps_mail() {
        let mut ev = Event::new("Dentist", When::Floating(at(10, 9, 0)), When::Floating(at(10, 10, 0)));
        assert_eq!(reminder(&ev), Reminder::None);
        with(&mut ev, "ACTION:EMAIL\r\nTRIGGER:-P1D");
        with(&mut ev, "ACTION:DISPLAY\r\nTRIGGER:-PT15M");
        assert_eq!(reminder(&ev), Reminder::Before(Duration::minutes(15)));
        with(&mut ev, "ACTION:DISPLAY\r\nTRIGGER:-PT5M");
        assert_eq!(reminder(&ev), Reminder::Other);
        set_reminder(&mut ev, Some(Duration::hours(1)));
        let back = Event::from_component(&crate::ics::parse(&ev.to_component().write()).remove(0)).unwrap();
        assert_eq!(reminder(&back), Reminder::Before(Duration::hours(1)));
        assert_eq!(back.comp.subs("VALARM").count(), 2, "the mail one stays");
        set_reminder(&mut ev, None);
        assert_eq!(reminder(&ev), Reminder::None);
    }

    #[test]
    fn lengths_are_written_as_icalendar_does() {
        assert_eq!(duration_text(Duration::minutes(-10)), "-PT10M");
        assert_eq!(duration_text(Duration::zero()), "PT0S");
        assert_eq!(duration_text(Duration::days(-1)), "-P1D");
        assert_eq!(duration_text(Duration::hours(9)), "PT9H");
        assert_eq!(duration_text(-(Duration::days(1) + Duration::minutes(90))), "-P1DT1H30M");
        for d in [Duration::minutes(-10), Duration::days(-1), Duration::hours(-15), Duration::seconds(5)] {
            assert_eq!(parse_duration(&duration_text(d)), Some(d));
        }
    }

    #[test]
    fn each_occurrence_comes_due_once_however_many_calendars_have_it() {
        let root = tmp("due");
        let mut s = Store::open(&root);
        let (work, mine) = (s.create_calendar("Work", [1, 1, 1]).unwrap(), s.create_calendar("Mine", [2, 2, 2]).unwrap());
        let mut standup = Event::new("Standup", When::Floating(at(7, 9, 30)), When::Floating(at(7, 9, 45)));
        standup.rrule = Some("FREQ=DAILY;COUNT=5".into());
        standup.comp.subs.push(alarm_before(Duration::minutes(10)));
        s.save(&work, &standup).unwrap();
        // An invitation in two calendars.
        s.save(&mine, &standup).unwrap();
        // The 9th moved to 11:00, with a reminder of its own.
        let mut moved = standup.clone();
        (moved.rrule, moved.recurrence_id, moved.start, moved.end) = (None, Some(When::Floating(at(9, 9, 30))), When::Floating(at(9, 11, 0)), When::Floating(at(9, 11, 15)));
        moved.comp.subs.retain(|c| c.name != "VALARM");
        moved.comp.subs.push(alarm_before(Duration::minutes(5)));
        s.save(&work, &moved).unwrap();
        let mut gone = Event::new("Cancelled", When::Floating(at(8, 15, 0)), When::Floating(at(8, 16, 0)));
        gone.comp.set(Prop::new("STATUS", "CANCELLED"));
        gone.comp.subs.push(alarm_before(Duration::zero()));
        s.save(&work, &gone).unwrap();
        let found = due(&s, at(8, 0, 0), at(10, 0, 0), &[]);
        let times: Vec<NaiveDateTime> = found.iter().map(|d| d.at).collect();
        // The 9th in Work is the moved one; Mine's copy still has the 9th as it was.
        assert_eq!(times, [at(8, 9, 20), at(9, 9, 20), at(9, 10, 55)]);
        assert_ne!(found[1].key, found[2].key);
        // The same invitation, one copy in UTC and one in the organizer's zone, comes due once.
        let mut zoned = Event::new("Review", When::Zoned(at(14, 9, 0), "America/New_York".into()), When::Zoned(at(14, 10, 0), "America/New_York".into()));
        zoned.comp.subs.push(alarm_before(Duration::minutes(15)));
        let mut utc = zoned.clone();
        let ny = |t: NaiveDateTime| instant(&chrono_tz::America::New_York, t).with_timezone(&chrono::Utc);
        (utc.start, utc.end) = (When::Utc(ny(at(14, 9, 0))), When::Utc(ny(at(14, 10, 0))));
        s.save(&work, &zoned).unwrap();
        s.save(&mine, &utc).unwrap();
        let review: Vec<Due> = due(&s, zoned.start.local() - Duration::hours(1), zoned.start.local(), &[]).into_iter().filter(|d| d.uid == zoned.uid).collect();
        assert_eq!(review.len(), 1, "{review:?}");
        let every: Vec<String> = s.calendars.iter().map(|c| c.id.clone()).collect();
        assert!(due(&s, at(8, 0, 0), at(10, 0, 0), &every).is_empty(), "hidden calendars remind of nothing");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn an_alarm_missed_while_off_is_shown_only_while_it_still_matters() {
        let d = Due { key: "k".into(), at: at(10, 8, 50), uid: "u".into(), summary: String::new(), location: String::new(), start: at(10, 9, 0), end: at(10, 9, 15), all_day: false };
        assert!(!still_worth_it(&d, at(10, 8, 49)));
        assert!(still_worth_it(&d, at(10, 9, 10)));
        assert!(still_worth_it(&d, at(10, 9, 19)), "half an hour after it went off");
        assert!(!still_worth_it(&d, at(10, 9, 21)));
        let day = Due { all_day: true, at: at(9, 9, 0), start: at(10, 0, 0), end: at(11, 0, 0), ..d };
        assert!(still_worth_it(&day, at(10, 18, 0)), "an all-day event's reminder lasts through its day");
        assert!(!still_worth_it(&day, at(11, 0, 1)));
    }
}
