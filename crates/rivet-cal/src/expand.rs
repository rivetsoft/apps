//! The occurrences of an event in a span of time: once for most, each time it comes round for
//! a repeating one (`RRULE`, less `EXDATE`, plus `RDATE`), worked out in the event's own zone so
//! a weekly meeting keeps its hour through daylight saving, then put on this computer's clock.

use std::collections::HashSet;

use chrono::{Duration, Local, NaiveDateTime, NaiveTime, TimeZone};
use rrule::{RRule, Tz, Unvalidated};

use crate::event::{Event, When};

/// The most occurrences one event gives in a span (a rule that repeats every minute stops here).
const MOST: usize = 1500;
/// The most steps taken through a rule for one span, counting those before it: a rule that
/// comes round every second from long ago stops here instead of walking every one.
const STEPS: usize = 100_000;

/// One occurrence: where it is on this computer's clock, and the start it had in the event's own
/// terms (what `RECURRENCE-ID` and `EXDATE` name it by).
#[derive(Clone, Debug, PartialEq)]
pub struct Hit {
    pub start: NaiveDateTime,
    pub end: NaiveDateTime,
    pub original: When,
}

/// A repeating rule is worked out on the start's own wall clock (carried as UTC, which has no
/// gaps), and each time is then put in the start's zone: a time the clocks skip, or give twice,
/// moves only that occurrence.
pub(crate) fn wall(w: &When, zone: Option<chrono_tz::Tz>) -> NaiveDateTime {
    match (w, zone) {
        (When::Date(d), _) => d.and_time(NaiveTime::MIN),
        (When::Floating(t), _) => *t,
        (When::Zoned(t, z), Some(home)) => match crate::event::zone(z) {
            Some(from) if from != home => crate::event::instant(&from, *t).with_timezone(&home).naive_local(),
            _ => *t,
        },
        (When::Utc(u), Some(home)) => u.with_timezone(&home).naive_local(),
        (w, None) => w.local(),
    }
}

/// A time on the rule's wall clock back in the start's own form.
pub(crate) fn same_kind(start: &When, at: NaiveDateTime) -> When {
    match start {
        When::Date(_) => When::Date(at.date()),
        When::Floating(_) => When::Floating(at),
        When::Utc(_) => When::Utc(at.and_utc()),
        When::Zoned(_, z) => When::Zoned(at, z.clone()),
    }
}

/// The occurrences that overlap `from`..`to` (this computer's clock). An occurrence with no
/// length counts when it starts in the span.
pub fn hits(ev: &Event, from: NaiveDateTime, to: NaiveDateTime) -> Vec<Hit> {
    let length = ev.length();
    let overlaps = |s: NaiveDateTime, e: NaiveDateTime| if e > s { e > from && s < to } else { s >= from && s < to };
    if ev.rrule.is_none() && ev.rdates.is_empty() {
        let (s, e) = (ev.start.local(), ev.end.local());
        return if overlaps(s, e) { vec![Hit { start: s, end: e, original: ev.start.clone() }] } else { Vec::new() };
    }
    let zone = ev.start.zone();
    // This computer's clock on the start's, with room either side for what a clock change moves.
    let on_wall = |t: NaiveDateTime| match zone {
        Some(z) => crate::event::instant(&Local, t).with_timezone(&z).naive_local(),
        None => t,
    };
    let (lo, hi) = (on_wall(from - length) - Duration::hours(3), on_wall(to) + Duration::hours(3));
    let start = wall(&ev.start, zone);
    let exdates: HashSet<NaiveDateTime> = ev.exdates.iter().map(|x| wall(x, zone)).collect();
    let hit = |at: NaiveDateTime| {
        let original = same_kind(&ev.start, at);
        let s = original.local();
        let e = s + length;
        (!exdates.contains(&at) && overlaps(s, e)).then_some((at, Hit { start: s, end: e, original }))
    };
    // The start is the first occurrence, whether or not the rule lands on it.
    let mut found: Vec<(NaiveDateTime, Hit)> = std::iter::once(start).chain(ev.rdates.iter().map(|x| wall(x, zone))).filter_map(hit).collect();
    if let Some(rule) = ev.rrule.as_deref()
        && let Some(set) = rule_set(rule, start, zone)
    {
        // COUNT counts the start as the first even when the rule doesn't land on it, so the
        // rule gives one fewer of its own. A rule with COUNT is walked from its start.
        let count = set.get_rrule().first().and_then(|r| r.get_count()).map(|n| n as usize);
        let off_rule = count.is_some() && (&set).into_iter().next().map(|d| d.naive_utc()) != Some(start);
        let most_steps = match count {
            Some(n) if off_rule => n.saturating_sub(1).min(STEPS),
            _ => STEPS,
        };
        let set = match closer(&set, start, lo).and_then(|nearer| rule_set(rule, nearer, zone)) {
            Some(nearer) => nearer,
            None => set,
        };
        let mut ruled = 0;
        for at in (&set.limit()).into_iter().take(most_steps) {
            let at = at.naive_utc();
            if at > hi || ruled >= MOST {
                break;
            }
            if at >= lo
                && let Some(h) = hit(at)
            {
                found.push(h);
                ruled += 1;
            }
        }
    }
    found.sort_by_key(|(at, _)| *at);
    found.dedup_by_key(|(at, _)| *at);
    found.into_iter().map(|(_, h)| h).collect()
}

/// A start for the same rule that is nearer the span, for a rule that comes round at least once
/// a week with no COUNT: moved on by whole repeats, so every occurrence from there on is the
/// same. None when the start is near enough already. A rule with COUNT counts from its own
/// start, so it stays and is walked.
fn closer(set: &rrule::RRuleSet, start: NaiveDateTime, lo: NaiveDateTime) -> Option<NaiveDateTime> {
    use rrule::Frequency::*;
    let [r] = set.get_rrule().as_slice() else { return None };
    if r.get_count().is_some() {
        return None;
    }
    let unit: i64 = match r.get_freq() {
        Secondly => 1,
        Minutely => 60,
        Hourly => 60 * 60,
        Daily => 24 * 60 * 60,
        Weekly => 7 * 24 * 60 * 60,
        Monthly | Yearly => return None,
    };
    let period = unit * i64::from(r.get_interval().max(1));
    let repeats = (lo - start).num_seconds() / period - 1;
    (repeats >= 2).then(|| start + Duration::seconds(repeats * period))
}

/// The rule built from its text. Programs write `UNTIL` in UTC, as a date, or in the event's
/// zone; it's put on the start's wall clock like the start itself.
fn rule_set(rule: &str, start: NaiveDateTime, zone: Option<chrono_tz::Tz>) -> Option<rrule::RRuleSet> {
    let mut parts: Vec<String> = Vec::new();
    let mut until: Option<NaiveDateTime> = None;
    for part in rule.trim().trim_start_matches("RRULE:").split(';').filter(|p| !p.is_empty()) {
        match part.split_once('=') {
            Some((k, v)) if k.eq_ignore_ascii_case("UNTIL") => {
                // A date means through the end of that day.
                until = match When::parse(v, None)? {
                    When::Date(d) => d.and_hms_opt(23, 59, 59),
                    w => Some(wall(&w, zone)),
                };
            }
            _ => parts.push(part.to_string()),
        }
    }
    let mut r: RRule<Unvalidated> = parts.join(";").parse().ok()?;
    if let Some(u) = until {
        r = r.until(Tz::UTC.from_utc_datetime(&u));
    }
    r.build(Tz::UTC.from_utc_datetime(&start)).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn day(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn at(y: i32, m: u32, d: u32, h: u32) -> NaiveDateTime {
        day(y, m, d).and_hms_opt(h, 0, 0).unwrap()
    }

    fn event(start: When, end: When, rule: Option<&str>) -> Event {
        let mut e = Event::new("x", start, end);
        e.rrule = rule.map(String::from);
        e
    }

    #[test]
    fn a_single_event_is_found_once_where_it_overlaps() {
        let e = event(When::Floating(at(2026, 11, 24, 9)), When::Floating(at(2026, 11, 24, 10)), None);
        assert_eq!(hits(&e, at(2026, 11, 24, 0), at(2026, 11, 25, 0)).len(), 1);
        assert!(hits(&e, at(2026, 11, 25, 0), at(2026, 11, 26, 0)).is_empty());
    }

    #[test]
    fn a_weekly_event_comes_round_less_its_exceptions() {
        let mut e = event(When::Floating(at(2026, 11, 2, 9)), When::Floating(at(2026, 11, 2, 10)), Some("FREQ=WEEKLY;BYDAY=MO"));
        e.exdates.push(When::Floating(at(2026, 11, 16, 9)));
        let found = hits(&e, at(2026, 11, 1, 0), at(2026, 12, 1, 0));
        let days: Vec<u32> = found.iter().map(|h| chrono::Datelike::day(&h.start)).collect();
        assert_eq!(days, vec![2, 9, 23, 30]);
    }

    #[test]
    fn until_written_in_utc_or_as_a_date_ends_the_rule() {
        let e = event(When::Zoned(at(2026, 11, 2, 9), "Europe/Paris".into()), When::Zoned(at(2026, 11, 2, 10), "Europe/Paris".into()), Some("FREQ=DAILY;UNTIL=20261104T235959Z"));
        assert_eq!(hits(&e, at(2026, 10, 1, 0), at(2027, 1, 1, 0)).len(), 3);
        let d = event(When::Date(day(2026, 11, 2)), When::Date(day(2026, 11, 3)), Some("FREQ=DAILY;UNTIL=20261105"));
        assert_eq!(hits(&d, at(2026, 10, 1, 0), at(2027, 1, 1, 0)).len(), 4);
    }

    #[test]
    fn a_whole_day_event_that_repeats_yearly_stays_on_its_date() {
        let e = event(When::Date(day(2020, 12, 25)), When::Date(day(2020, 12, 26)), Some("FREQ=YEARLY"));
        let found = hits(&e, at(2026, 12, 1, 0), at(2027, 1, 1, 0));
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].original, When::Date(day(2026, 12, 25)));
        assert_eq!(found[0].end, at(2026, 12, 26, 0));
    }

    #[test]
    fn a_rule_every_second_from_the_year_one_finds_its_span_at_once() {
        let started = std::time::Instant::now();
        let e = event(When::Utc(chrono::Utc.with_ymd_and_hms(1, 1, 1, 0, 0, 0).unwrap()), When::Utc(chrono::Utc.with_ymd_and_hms(1, 1, 1, 0, 0, 1).unwrap()), Some("FREQ=SECONDLY"));
        let every = hits(&e, at(2026, 11, 24, 9), at(2026, 11, 24, 10));
        assert_eq!(every[0].start, at(2026, 11, 24, 9));
        assert!(every.len() > 1000);
        let q = event(When::Floating(at(1900, 1, 1, 9)), When::Floating(at(1900, 1, 1, 9)), Some("FREQ=MINUTELY;INTERVAL=15"));
        let found = hits(&q, at(2026, 11, 24, 9), at(2026, 11, 24, 10));
        let minutes: Vec<u32> = found.iter().map(|h| chrono::Timelike::minute(&h.start)).collect();
        assert_eq!(minutes, vec![0, 15, 30, 45]);
        assert!(started.elapsed() < std::time::Duration::from_secs(5), "took {:?}", started.elapsed());
    }

    #[test]
    fn a_rule_that_counts_from_long_ago_gives_up_rather_than_walk_forever() {
        let started = std::time::Instant::now();
        let e = event(When::Floating(at(1, 1, 1, 0)), When::Floating(at(1, 1, 1, 0)), Some("FREQ=SECONDLY;COUNT=4000000000"));
        assert!(hits(&e, at(2026, 11, 24, 9), at(2026, 11, 24, 10)).is_empty());
        assert!(started.elapsed() < std::time::Duration::from_secs(5), "took {:?}", started.elapsed());
    }

    #[test]
    fn a_daily_event_from_long_ago_keeps_its_hour_and_its_days() {
        let e = event(When::Zoned(at(1950, 3, 6, 9), "America/Detroit".into()), When::Zoned(at(1950, 3, 6, 10), "America/Detroit".into()), Some("FREQ=DAILY;INTERVAL=2;BYDAY=MO,TU,WE,TH,FR"));
        let near = event(When::Zoned(at(2026, 11, 2, 9), "America/Detroit".into()), When::Zoned(at(2026, 11, 2, 10), "America/Detroit".into()), Some("FREQ=DAILY;INTERVAL=2;BYDAY=MO,TU,WE,TH,FR"));
        let (far, close) = (hits(&e, at(2026, 11, 1, 0), at(2026, 12, 1, 0)), hits(&near, at(2026, 11, 1, 0), at(2026, 12, 1, 0)));
        assert!(!far.is_empty());
        let days = |h: &[Hit]| h.iter().map(|h| (h.start, h.original.clone())).collect::<Vec<_>>();
        // Both start on a Monday an even number of days apart, so they land on the same days.
        assert_eq!((at(2026, 11, 2, 0) - at(1950, 3, 6, 0)).num_days() % 2, 0);
        assert_eq!(days(&far), days(&close));
    }

    fn zoned(y: i32, m: u32, d: u32, h: u32, min: u32, z: &str) -> When {
        When::Zoned(day(y, m, d).and_hms_opt(h, min, 0).unwrap(), z.into())
    }

    fn utc_of(h: &Hit) -> String {
        crate::event::instant(&Local, h.start).with_timezone(&chrono::Utc).format("%m-%d %H:%M").to_string()
    }

    #[test]
    fn dates_added_to_an_event_show_with_or_without_a_rule() {
        let mut e = event(When::Floating(at(2026, 11, 3, 9)), When::Floating(at(2026, 11, 3, 10)), None);
        e.rdates.push(When::Floating(at(2026, 11, 10, 9)));
        let span = (at(2026, 11, 1, 0), at(2026, 12, 1, 0));
        assert_eq!(hits(&e, span.0, span.1).len(), 2);
        e.exdates.push(When::Floating(at(2026, 11, 3, 9)));
        assert_eq!(hits(&e, span.0, span.1).iter().map(|h| h.start).collect::<Vec<_>>(), vec![at(2026, 11, 10, 9)]);
    }

    #[test]
    fn a_start_the_rule_does_not_land_on_is_still_an_occurrence() {
        // Every weekday, made on a Saturday.
        let e = event(When::Floating(at(2026, 11, 7, 9)), When::Floating(at(2026, 11, 7, 10)), Some("FREQ=WEEKLY;BYDAY=MO,TU,WE,TH,FR"));
        let found = hits(&e, at(2026, 11, 7, 0), at(2026, 11, 10, 0));
        assert_eq!(found.iter().map(|h| h.start).collect::<Vec<_>>(), vec![at(2026, 11, 7, 9), at(2026, 11, 9, 9)]);
    }

    #[test]
    fn count_takes_in_a_start_the_rule_does_not_land_on() {
        // Three times, every weekday, made on a Saturday: the Saturday and the next two weekdays.
        let e = event(When::Floating(at(2026, 11, 7, 9)), When::Floating(at(2026, 11, 7, 10)), Some("FREQ=WEEKLY;BYDAY=MO,TU,WE,TH,FR;COUNT=3"));
        let found = hits(&e, at(2026, 11, 1, 0), at(2026, 12, 1, 0));
        assert_eq!(found.iter().map(|h| h.start).collect::<Vec<_>>(), vec![at(2026, 11, 7, 9), at(2026, 11, 9, 9), at(2026, 11, 10, 9)]);
        // Months on, the start's day doesn't come back.
        let e = event(When::Floating(at(2026, 11, 7, 9)), When::Floating(at(2026, 11, 7, 10)), Some("FREQ=WEEKLY;BYDAY=MO,TU,WE,TH,FR"));
        assert_eq!(hits(&e, at(2027, 2, 6, 0), at(2027, 2, 9, 0)).iter().map(|h| h.start).collect::<Vec<_>>(), vec![at(2027, 2, 8, 9)]);
    }

    #[test]
    fn a_series_starting_at_a_time_the_clocks_skip_is_not_lost() {
        // Paris goes from 02:00 to 03:00 on 29 March 2026.
        let e = event(zoned(2026, 3, 29, 2, 30, "Europe/Paris"), zoned(2026, 3, 29, 3, 30, "Europe/Paris"), Some("FREQ=DAILY;COUNT=3"));
        let found = hits(&e, at(2026, 3, 27, 0), at(2026, 4, 3, 0));
        assert_eq!(found.iter().map(utc_of).collect::<Vec<_>>(), vec!["03-29 01:30", "03-30 00:30", "03-31 00:30"]);
        let one = event(zoned(2026, 3, 29, 2, 30, "Europe/Paris"), zoned(2026, 3, 29, 3, 30, "Europe/Paris"), None);
        assert_eq!(utc_of(&hits(&one, at(2026, 3, 27, 0), at(2026, 4, 3, 0))[0]), "03-29 01:30");
    }

    #[test]
    fn a_whole_day_series_keeps_every_week_through_clock_changes() {
        let e = event(When::Date(day(2026, 3, 1)), When::Date(day(2026, 3, 2)), Some("FREQ=WEEKLY;COUNT=40"));
        let found = hits(&e, at(2026, 3, 1, 0), at(2027, 1, 1, 0));
        assert_eq!(found.len(), 40);
        assert!(found.windows(2).all(|w| (w[1].start - w[0].start).num_days() == 7));
    }

    #[test]
    fn a_long_event_from_before_the_span_still_shows() {
        let e = event(When::Date(day(2026, 11, 20)), When::Date(day(2026, 11, 30)), None);
        assert_eq!(hits(&e, at(2026, 11, 24, 0), at(2026, 11, 25, 0)).len(), 1);
    }
}
