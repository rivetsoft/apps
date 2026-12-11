//! Routines: an instruction a Rivet runs on a schedule the person picked, such as "every weekday
//! at 9:00". A schedule is the person's wall-clock time in their time zone, never a UTC time, so
//! 9:00 stays 9:00 across a change of daylight saving time.
//!
//! Each routine keeps the next time it is due. Whoever runs the Rivets (the window, or Rivet
//! Cloud's server when the Rivets are there) asks for the routines that are due with
//! [`Book::take_due`]: a routine found in the past (the computer slept, the app was closed) runs
//! once, late, and its next time is counted from now, so missed runs are never repeated.
//!
//! A Rivet may suggest a routine with a hidden `routine` block in its reply ([`Ask`]); it is only
//! saved when the person saves it in the editor. The exception is a reminder: a block for a single
//! time, written in the person's own chat with that Rivet in answer to them, is saved at once
//! ([`take`]), within [`REMINDERS_MAX`] waiting per Rivet and a year ahead. The file is
//! `routines` in the data folder:
//!
//! ```text
//! routine=ID␟RIVET␟NAME␟INSTRUCTION␟SCHEDULE␟ZONE␟PAUSED␟CREATED␟NEXT␟SET_BY_RIVET
//! run=ROUTINE␟AT␟DUE␟OUTCOME␟DETAIL␟LINE
//! ```

use std::path::Path;

use chrono::{Datelike, Duration, LocalResult, NaiveDate, NaiveDateTime, NaiveTime, Offset, TimeZone, Timelike, Weekday};
use chrono_tz::Tz;
use serde_json::{Value, json};

use crate::card::Clock;
use crate::desk::{Conv, Desk, Line};
use crate::store::{SEP, join, keep_breaks, put};

/// The routines' file in the data folder.
pub const FILE: &str = "routines";
/// Runs kept for each routine, newest last.
pub const RUNS_KEPT: usize = 20;
/// A run this many seconds after it was due is said to have run late.
pub const LATE_SECS: i64 = 5 * 60;
pub const NAME_MAX: usize = 60;
pub const INSTRUCTION_MAX: usize = 2000;
/// Routines one person may have. More is a sign something went wrong.
pub const ROUTINES_MAX: usize = 100;
/// Reminders a Rivet set that haven't come due yet, per Rivet. Past this, a new one is a card.
pub const REMINDERS_MAX: usize = 5;
/// How far ahead a Rivet may set a reminder: a year. Further is a card.
pub const REMINDER_AHEAD: i64 = 365 * 24 * 3600;

/// Stands for a line break inside an instruction in the file, as in the conversations' files.
const NL: char = '\u{1e}';

/// When a routine runs, in the person's wall-clock time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Schedule {
    /// One time, at this date and time.
    Once(NaiveDateTime),
    /// Every hour, at this minute past it.
    Hourly(u32),
    /// On the days ticked (Monday first), at this time.
    Days([bool; 7], NaiveTime),
}

pub const WEEKDAYS: [bool; 7] = [true, true, true, true, true, false, false];
pub const EVERY_DAY: [bool; 7] = [true; 7];
pub const DAY_NAMES: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];

/// A time as the apps show it: 9:00, 14:30.
pub fn clock(t: NaiveTime) -> String {
    t.format("%-H:%M").to_string()
}

/// A time as the person tells it: `twelve` is Some(true) for 8:02 PM, Some(false) for 20:02,
/// and None when it isn't known, which writes both: 8:02 PM (20:02).
pub fn time_of_day(t: NaiveTime, twelve: Option<bool>) -> String {
    let am_pm = t.format("%-I:%M %p").to_string();
    match twelve {
        Some(true) => am_pm,
        Some(false) => clock(t),
        None => format!("{am_pm} ({})", clock(t)),
    }
}

/// Whether this computer tells the time in 12 hours, from its locale's time format (`locale
/// t_fmt`): %r or %I is 12-hour, %H, %R or %T 24-hour. None when it can't be read.
pub fn local_twelve() -> Option<bool> {
    let out = std::process::Command::new("locale").arg("t_fmt").stderr(std::process::Stdio::null()).output().ok()?;
    let f = String::from_utf8_lossy(&out.stdout);
    if ["%r", "%I", "%l", "%p"].iter().any(|x| f.contains(x)) {
        Some(true)
    } else if ["%H", "%R", "%T", "%k"].iter().any(|x| f.contains(x)) {
        Some(false)
    } else {
        None
    }
}

/// "Monday", "Monday and Friday", "Monday, Wednesday and Friday".
fn and_list(items: &[&str]) -> String {
    match items {
        [] => String::new(),
        [one] => one.to_string(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

impl Schedule {
    /// How the file keeps it: `once 2026-12-10T14:00`, `hourly 15`, `days 1111100 09:00`.
    pub fn record(&self) -> String {
        match self {
            Schedule::Once(at) => format!("once {}", at.format("%Y-%m-%dT%H:%M")),
            Schedule::Hourly(m) => format!("hourly {m}"),
            Schedule::Days(days, t) => format!("days {} {}", days.iter().map(|d| if *d { '1' } else { '0' }).collect::<String>(), t.format("%H:%M")),
        }
    }

    pub fn parse(s: &str) -> Option<Schedule> {
        let mut p = s.split_whitespace();
        let s = match p.next()? {
            "once" => Schedule::Once(NaiveDateTime::parse_from_str(p.next()?, "%Y-%m-%dT%H:%M").ok()?),
            "hourly" => Schedule::Hourly(p.next()?.parse().ok()?),
            "days" => {
                let bits: Vec<bool> = p.next()?.chars().map(|c| c == '1').collect();
                Schedule::Days(bits.try_into().ok()?, NaiveTime::parse_from_str(p.next()?, "%H:%M").ok()?)
            }
            _ => return None,
        };
        s.valid().is_ok().then_some(s)
    }

    /// Why the schedule can't be used, said to the person.
    pub fn valid(&self) -> Result<(), String> {
        match self {
            Schedule::Hourly(m) if *m >= 60 => Err("Pick a minute from 0 to 59.".into()),
            Schedule::Days(days, _) if !days.contains(&true) => Err("Pick at least one day.".into()),
            _ => Ok(()),
        }
    }

    /// The schedule in words, as the lists and the editor say it.
    pub fn words(&self) -> String {
        match self {
            Schedule::Once(at) => format!("Once, on {} at {}", at.format("%a, %b %-d, %Y"), clock(at.time())),
            Schedule::Hourly(0) => "Every hour, on the hour".into(),
            Schedule::Hourly(m) => format!("Every hour at :{m:02}"),
            Schedule::Days(days, t) => {
                let at = clock(*t);
                if *days == EVERY_DAY {
                    format!("Every day at {at}")
                } else if *days == WEEKDAYS {
                    format!("Every weekday at {at}")
                } else {
                    let names: Vec<&str> = DAY_NAMES.iter().zip(days).filter(|(_, on)| **on).map(|(n, _)| *n).collect();
                    format!("Every {} at {at}", and_list(&names))
                }
            }
        }
    }

    /// The first time this schedule runs after `after` (seconds since 1970), in `zone`. None
    /// when it never runs again (a single run that has passed).
    pub fn next_after(&self, zone: Tz, after: i64) -> Option<i64> {
        match self {
            Schedule::Once(at) => resolve(zone, *at).filter(|t| *t > after),
            Schedule::Hourly(m) => {
                // Each real minute, so an hour that happens twice runs twice and a skipped one
                // doesn't run, whatever the zone's offset.
                let start = (after.div_euclid(60) + 1) * 60;
                (0..=125).map(|k| start + k * 60).find(|t| zone.timestamp_opt(*t, 0).single().is_some_and(|d| d.minute() == *m))
            }
            Schedule::Days(days, time) => {
                let today = zone.timestamp_opt(after, 0).single()?.date_naive();
                (0..=8).filter_map(|k| today.checked_add_signed(Duration::days(k))).filter(|d| days[d.weekday().num_days_from_monday() as usize]).filter_map(|d| resolve(zone, d.and_time(*time))).find(|t| *t > after)
            }
        }
    }

    /// Reads what a Rivet wrote after `when:`: "every weekday at 9:00", "every hour at :15",
    /// "every Monday and Thursday at 8am", "daily at 18:30", "once on 2026-12-10 at 14:00", "on
    /// Dec 10 at 2pm". `today` fills in a date's missing year, the next time it comes.
    pub fn from_words(s: &str, today: NaiveDate) -> Option<Schedule> {
        let s = s.trim().trim_end_matches('.').to_lowercase().replace(',', " ");
        let words: Vec<&str> = s.split_whitespace().collect();
        let (head, time) = match words.iter().position(|w| *w == "at") {
            Some(i) => (&words[..i], Some(words[i + 1..].join(" "))),
            None => (&words[..], None),
        };
        let head: Vec<&str> = head.iter().copied().filter(|w| !matches!(*w, "every" | "each" | "on" | "and" | "the")).collect();
        let time_of = || time.as_deref().and_then(time_words);
        let schedule = match head.as_slice() {
            ["hour"] | ["hourly"] => Schedule::Hourly(match time.as_deref() {
                None => 0,
                Some(t) => t.trim().trim_start_matches(':').trim_end_matches("past").trim_end_matches("minutes").trim().parse().ok()?,
            }),
            ["day"] | ["daily"] | ["days"] => Schedule::Days(EVERY_DAY, time_of()?),
            ["weekday"] | ["weekdays"] => Schedule::Days(WEEKDAYS, time_of()?),
            ["weekend"] | ["weekends"] => Schedule::Days([false, false, false, false, false, true, true], time_of()?),
            ["once", rest @ ..] => Schedule::Once(date_words(rest, today)?.and_time(time_of()?)),
            days if date_words(days, today).is_some() => Schedule::Once(date_words(days, today)?.and_time(time_of()?)),
            days => {
                let mut ticked = [false; 7];
                for w in days {
                    ticked[weekday_word(w)?.num_days_from_monday() as usize] = true;
                }
                Schedule::Days(ticked, time_of()?)
            }
        };
        schedule.valid().ok()?;
        Some(schedule)
    }

    /// Reads `when:` as [`Schedule::from_words`] does, and also a time said from now, which the
    /// program turns into a single time on the person's clock: "in 10 minutes", "in an hour",
    /// "in half an hour", "in 3 days", "today at 20:12", "tonight at 8", "tomorrow at 9am",
    /// "at 8:12 PM" (the next 8:12 PM). `now` is the person's clock in `zone_name`. `twelve`
    /// is true when they tell the time in 12 hours, so a bare "at 8" is the next 8 o'clock,
    /// morning or evening. A day said with a time that has passed ("today at 7" in the evening)
    /// is still read, so it can be refused as past.
    pub fn from_words_at(s: &str, now: &Clock, zone_name: &str, twelve: bool) -> Option<Schedule> {
        let lower = s.trim().trim_end_matches('.').to_lowercase().replace(',', " ");
        let words: Vec<&str> = lower.split_whitespace().collect();
        let words = words.strip_prefix(&["once"]).unwrap_or(&words);
        if let Some(at) = relative(words, now, zone(zone_name), twelve) {
            return Some(Schedule::Once(at));
        }
        Schedule::from_words(s, now.today())
    }
}

/// Units of time a Rivet may count in, in seconds; a day and a week are calendar days.
fn unit_secs(w: &str) -> Option<(i64, bool)> {
    Some(match w {
        "minute" | "minutes" | "min" | "mins" | "m" => (60, false),
        "hour" | "hours" | "hr" | "hrs" | "h" => (3600, false),
        "day" | "days" | "d" => (1, true),
        "week" | "weeks" | "w" => (7, true),
        _ => return None,
    })
}

fn count_word(w: &str) -> Option<f64> {
    const SMALL: [&str; 13] = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
    match w {
        "a" | "an" => Some(1.0),
        _ => SMALL.iter().position(|n| *n == w).map(|n| n as f64).or_else(|| w.parse::<f64>().ok().filter(|n| n.is_finite() && *n >= 0.0)),
    }
}

/// A span said in words: "10 minutes", "an hour and a half", "half an hour", "2 hours 15
/// minutes", "3 days", "10min". Calendar days, and seconds on top of them.
fn span(words: &[&str]) -> Option<(i64, i64)> {
    let (mut days, mut secs, mut last, mut any) = (0i64, 0i64, None, false);
    let mut i = 0;
    while i < words.len() {
        let w = words[i];
        if w == "and" {
            i += 1;
            continue;
        }
        // "half an hour", and "and a half" after a unit.
        if w == "half" && matches!(words.get(i + 1), Some(&"an" | &"a")) && words.get(i + 2).and_then(|u| unit_secs(u)) == Some((3600, false)) {
            secs += 1800;
            (i, any) = (i + 3, true);
            continue;
        }
        if matches!(w, "a" | "an") && words.get(i + 1) == Some(&"half") {
            match last? {
                (n, false) => secs += n / 2,
                (n, true) => secs += n * 12 * 3600,
            }
            i += 2;
            continue;
        }
        // A number glued to its unit: "10min", "2h".
        let split = w.find(|c: char| c.is_ascii_alphabetic()).filter(|at| *at > 0 && w[..*at].parse::<f64>().is_ok());
        let (n, u, used) = match split {
            Some(at) => (w[..at].parse::<f64>().ok()?, unit_secs(&w[at..])?, 1),
            None => (count_word(w)?, unit_secs(words.get(i + 1)?)?, 2),
        };
        if n > 3660.0 {
            return None;
        }
        match u {
            (k, false) => secs += (n * k as f64).round() as i64,
            (k, true) if n.fract() == 0.0 => days += n as i64 * k,
            (k, true) => secs += (n * k as f64 * 86400.0).round() as i64,
        }
        (last, any) = (Some(u), true);
        i += used;
    }
    any.then_some((days, secs))
}

/// A single time said from now, on the person's clock, to the minute. See
/// [`Schedule::from_words_at`].
fn relative(words: &[&str], now: &Clock, tz: Tz, twelve: bool) -> Option<NaiveDateTime> {
    let to_minute = |t: NaiveDateTime| t.with_second(0).and_then(|t| t.with_nanosecond(0));
    let after = |rest: &[&str]| -> Option<NaiveDateTime> {
        let (days, secs) = span(rest)?;
        let base = if days == 0 { now.at as i64 } else { resolve(tz, now.local.checked_add_signed(Duration::days(days))?)? };
        to_minute(tz.timestamp_opt(base.checked_add(secs)?, 0).single()?.naive_local())
    };
    match words {
        ["in", rest @ ..] => return after(rest),
        [rest @ .., "from", "now"] | [rest @ .., "later"] => return after(rest),
        _ => {}
    }
    let at = words.iter().position(|w| *w == "at")?;
    let (head, said) = (&words[..at], words[at + 1..].join(" "));
    let t = time_words(&said)?;
    // A time that says which half of the day it is in, or can only be one.
    let explicit = said.contains("am") || said.contains("pm") || said.contains("noon") || said.contains("night") || t.hour() == 0 || t.hour() >= 13 || said.starts_with('0');
    let today = now.today();
    let later = |d: NaiveDate, evening: bool| {
        let t = if evening && !explicit && t.hour() < 12 { t + Duration::hours(12) } else { t };
        d.and_time(t)
    };
    let tomorrow = today.succ_opt()?;
    Some(match head {
        ["today"] | ["this", "morning"] => later(today, false),
        ["tonight"] | ["this", "evening"] | ["this", "afternoon"] | ["today", "in", "the", "evening" | "afternoon"] => later(today, true),
        ["tomorrow"] | ["tomorrow", "morning"] => later(tomorrow, false),
        ["tomorrow", "evening" | "afternoon" | "night"] => later(tomorrow, true),
        [] => {
            let mut times = vec![t];
            if twelve && !explicit && (1..12).contains(&t.hour()) {
                times.push(t + Duration::hours(12));
            }
            [today, tomorrow].iter().flat_map(|d| times.iter().map(|t| d.and_time(*t))).find(|at| *at > now.local)?
        }
        _ => return None,
    })
}

pub(crate) fn weekday_word(w: &str) -> Option<Weekday> {
    let w = w.strip_suffix('s').filter(|t| t.len() >= 3).unwrap_or(w);
    let i = DAY_NAMES.iter().position(|n| {
        let n = n.to_lowercase();
        w == n || (w.len() >= 3 && n.starts_with(w))
    })?;
    Weekday::try_from(i as u8).ok()
}

/// A time of day: "9", "9:30", "09:30", "9am", "9:30 pm", "noon", "midnight".
pub(crate) fn time_words(s: &str) -> Option<NaiveTime> {
    let s = s.replace([' ', '.'], "");
    match s.as_str() {
        "noon" | "midday" => return NaiveTime::from_hms_opt(12, 0, 0),
        "midnight" => return NaiveTime::from_hms_opt(0, 0, 0),
        _ => {}
    }
    let (s, pm) = match (s.strip_suffix("am"), s.strip_suffix("pm")) {
        (Some(t), _) => (t, Some(false)),
        (_, Some(t)) => (t, Some(true)),
        _ => (s.as_str(), None),
    };
    let (h, m) = match s.split_once(':') {
        Some((h, m)) => (h.parse::<u32>().ok()?, m.parse::<u32>().ok()?),
        None => (s.parse::<u32>().ok()?, 0),
    };
    let h = match pm {
        Some(pm) if (1..=12).contains(&h) => h % 12 + if pm { 12 } else { 0 },
        Some(_) => return None,
        None => h,
    };
    NaiveTime::from_hms_opt(h, m, 0)
}

/// A date: "2026-12-10", "dec 10", "december 10 2026", "10 december". Without a year, the next
/// time it comes from `today`.
pub(crate) fn date_words(words: &[&str], today: NaiveDate) -> Option<NaiveDate> {
    if let [one] = words {
        return NaiveDate::parse_from_str(one, "%Y-%m-%d").ok();
    }
    const MONTHS: [&str; 12] = ["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"];
    let month_of = |w: &str| MONTHS.iter().position(|m| w.len() >= 3 && m.starts_with(w)).map(|i| i as u32 + 1);
    let day_of = |w: &str| w.trim_end_matches(char::is_alphabetic).parse::<u32>().ok();
    let (a, b, year) = match words {
        [a, b] => (*a, *b, None),
        [a, b, y] => (*a, *b, Some(y.parse::<i32>().ok()?)),
        _ => return None,
    };
    let (month, day) = match (month_of(a), month_of(b)) {
        (Some(m), _) => (m, day_of(b)?),
        (_, Some(m)) => (m, day_of(a)?),
        _ => return None,
    };
    match year {
        Some(y) => NaiveDate::from_ymd_opt(y, month, day),
        None => NaiveDate::from_ymd_opt(today.year(), month, day).filter(|d| *d >= today).or_else(|| NaiveDate::from_ymd_opt(today.year() + 1, month, day)),
    }
}

/// The instant a wall-clock time means in `zone`. A time that happens twice (the clocks go
/// back) is the first; a time that doesn't happen (the clocks go forward) is read with the
/// offset from before the jump, so 2:30 on that night is 3:30 the new time, as iCalendar reads it.
pub fn resolve(zone: Tz, at: NaiveDateTime) -> Option<i64> {
    match zone.from_local_datetime(&at) {
        LocalResult::Single(t) => Some(t.timestamp()),
        LocalResult::Ambiguous(first, _) => Some(first.timestamp()),
        LocalResult::None => {
            let before = zone.from_local_datetime(&(at - Duration::hours(3))).earliest()?;
            Some(at.and_utc().timestamp() - before.offset().fix().local_minus_utc() as i64)
        }
    }
}

/// A zone by its IANA name; UTC for one this build doesn't know.
pub fn zone(name: &str) -> Tz {
    name.trim().parse().unwrap_or(chrono_tz::UTC)
}

/// Whether `name` is a zone this build knows.
pub fn known_zone(name: &str) -> bool {
    name.trim().parse::<Tz>().is_ok()
}

/// This computer's zone by its IANA name: `TZ`, else where `/etc/localtime` points, else
/// `/etc/timezone`, else UTC.
pub fn local_zone() -> String {
    if let Ok(tz) = std::env::var("TZ") {
        let tz = tz.trim_start_matches(':');
        if known_zone(tz) {
            return tz.to_string();
        }
    }
    if let Ok(target) = std::fs::read_link("/etc/localtime")
        && let Some(name) = target.to_string_lossy().split("zoneinfo/").nth(1)
        && known_zone(name)
    {
        return name.to_string();
    }
    std::fs::read_to_string("/etc/timezone").ok().map(|s| s.trim().to_string()).filter(|s| known_zone(s)).unwrap_or_else(|| "UTC".into())
}

/// How a run ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Started, and the Rivet hasn't finished.
    Running,
    Done,
    Failed,
    /// Not run: too many requests, or the Rivet couldn't take it.
    TurnedAway,
}

impl Outcome {
    pub fn name(self) -> &'static str {
        match self {
            Outcome::Running => "running",
            Outcome::Done => "done",
            Outcome::Failed => "failed",
            Outcome::TurnedAway => "turned-away",
        }
    }

    pub fn parse(s: &str) -> Option<Outcome> {
        [Outcome::Running, Outcome::Done, Outcome::Failed, Outcome::TurnedAway].into_iter().find(|o| o.name() == s)
    }

    pub fn label(self) -> &'static str {
        match self {
            Outcome::Running => "Running",
            Outcome::Done => "Done",
            Outcome::Failed => "Failed",
            Outcome::TurnedAway => "Turned away",
        }
    }
}

/// One run: when it started, when it was due, how it ended and why, and its run line in the
/// Rivet's chat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    pub at: i64,
    pub due: i64,
    pub outcome: Outcome,
    pub detail: String,
    pub line: Option<usize>,
}

impl Run {
    /// It started more than [`LATE_SECS`] after it was due.
    pub fn late(&self) -> bool {
        self.at - self.due > LATE_SECS
    }

    pub fn json(&self) -> Value {
        json!({ "at": self.at, "due": self.due, "outcome": self.outcome.name(), "detail": self.detail, "line": self.line, "late": self.late() })
    }

    pub fn from_json(v: &Value) -> Option<Run> {
        Some(Run { at: v["at"].as_i64()?, due: v["due"].as_i64().unwrap_or(0), outcome: Outcome::parse(v["outcome"].as_str()?)?, detail: v["detail"].as_str().unwrap_or_default().into(), line: v["line"].as_u64().map(|l| l as usize) })
    }
}

/// Keeps the newest [`RUNS_KEPT`] of a history.
pub fn trim_runs(runs: &mut Vec<Run>) {
    let extra = runs.len().saturating_sub(RUNS_KEPT);
    runs.drain(..extra);
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Routine {
    pub id: String,
    /// The Rivet who runs it, by id. Its runs post in that Rivet's chat.
    pub rivet: String,
    pub name: String,
    /// What to do, in the person's words.
    pub instruction: String,
    pub schedule: Schedule,
    /// The IANA zone the schedule's times are in.
    pub zone: String,
    pub paused: bool,
    pub created: i64,
    /// When it is next due; None when paused or when a single run is done.
    pub next: Option<i64>,
    pub runs: Vec<Run>,
    /// A reminder its Rivet set from the person's chat ([`take`]), not saved by the person.
    /// Saving it in the editor makes it the person's.
    pub set_by_rivet: bool,
}

/// What the editor saves: a new routine, or the changes to one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    pub rivet: String,
    pub name: String,
    pub instruction: String,
    pub schedule: Schedule,
    pub zone: String,
}

impl Draft {
    /// Why it can't be saved at `now`, in a sentence.
    pub fn check(&self, now: i64) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("Give the routine a name.".into());
        }
        if self.name.chars().count() > NAME_MAX {
            return Err(format!("Keep the name under {NAME_MAX} characters."));
        }
        if self.instruction.trim().is_empty() {
            return Err("Write what the Rivet should do.".into());
        }
        if self.instruction.chars().count() > INSTRUCTION_MAX {
            return Err(format!("Keep what to do under {INSTRUCTION_MAX} characters."));
        }
        if !known_zone(&self.zone) {
            return Err(format!("{} isn't a time zone Riveting knows. Pick one from the list.", self.zone));
        }
        self.schedule.valid()?;
        if matches!(self.schedule, Schedule::Once(_)) && self.schedule.next_after(zone(&self.zone), now).is_none() {
            return Err("That time has passed. Pick a later one.".into());
        }
        Ok(())
    }

    /// Reads one from the JSON the apps send: rivet, name, instruction, zone and schedule.
    pub fn from_json(v: &Value) -> Result<Draft, String> {
        let text = |k: &str| v[k].as_str().unwrap_or_default().trim().to_string();
        let schedule = schedule_from_json(&v["schedule"]).ok_or("Pick when the routine runs.")?;
        Ok(Draft { rivet: text("rivet"), name: text("name"), instruction: text("instruction"), schedule, zone: text("zone") })
    }

    pub fn json(&self) -> Value {
        json!({ "rivet": self.rivet, "name": self.name, "instruction": self.instruction, "zone": self.zone, "schedule": schedule_json(&self.schedule) })
    }
}

/// A schedule as the apps send it: `{ "kind": "once", "at": "2026-12-10T14:00" }`,
/// `{ "kind": "hourly", "minute": 15 }` or `{ "kind": "days", "days": [true, …], "time": "09:00" }`.
pub fn schedule_json(s: &Schedule) -> Value {
    match s {
        Schedule::Once(at) => json!({ "kind": "once", "at": at.format("%Y-%m-%dT%H:%M").to_string() }),
        Schedule::Hourly(m) => json!({ "kind": "hourly", "minute": m }),
        Schedule::Days(days, t) => json!({ "kind": "days", "days": days, "time": t.format("%H:%M").to_string() }),
    }
}

pub fn schedule_from_json(v: &Value) -> Option<Schedule> {
    let s = match v["kind"].as_str()? {
        "once" => Schedule::Once(NaiveDateTime::parse_from_str(v["at"].as_str()?, "%Y-%m-%dT%H:%M").ok()?),
        "hourly" => Schedule::Hourly(u32::try_from(v["minute"].as_u64()?).ok()?),
        "days" => {
            let days: Vec<bool> = v["days"].as_array()?.iter().map(|d| d.as_bool().unwrap_or(false)).collect();
            Schedule::Days(days.try_into().ok()?, NaiveTime::parse_from_str(v["time"].as_str()?, "%H:%M").ok()?)
        }
        _ => return None,
    };
    s.valid().is_ok().then_some(s)
}

/// A date and time in a zone, as a run's prompt says it: "Wednesday, December 3, 2026, 9:00".
pub fn spoken(zone_name: &str, at: i64) -> String {
    zone(zone_name).timestamp_opt(at, 0).single().map(|d| format!("{}, {}", d.format("%A, %B %-d, %Y"), clock(d.time()))).unwrap_or_default()
}

/// A date and time in a zone, short, as a run line says it: "Mon 9:00".
pub fn short_when(zone_name: &str, at: i64) -> String {
    zone(zone_name).timestamp_opt(at, 0).single().map(|d| format!("{} {}", d.format("%a"), clock(d.time()))).unwrap_or_default()
}

/// Starts a run of routine `id`, due at `due`, at `now`: its run line in its Rivet's chat
/// ("Routine: Morning brief"), then that Rivet's turn with the routine's prompt. Both the window
/// and Burrow Bubble's server run routines through this. A run the Rivet can't take (archived,
/// gone) is kept in the history as turned away. Returns what ended at once.
pub fn start(book: &mut Book, team: &mut crate::team::Team, desk: &mut crate::desk::Desk, id: &str, due: i64, now: i64, pick: crate::team::Pick) -> Result<Vec<crate::team::Notice>, String> {
    let r = book.get(id).cloned().ok_or("That routine is gone.")?;
    let key = book.begin(id, due, now).ok_or("It started a moment ago.")?;
    let mut head = format!("{}: {}", if r.one_off() { "Reminder" } else { "Routine" }, r.name);
    if now - due > LATE_SECS {
        head.push_str(&format!(" (due {}, ran late)", short_when(&r.zone, due)));
    }
    let text = r.prompt(desk.you(), now, due);
    match team.run(desk, &r.rivet, crate::desk::Line { run: Some(r.key()), ..crate::desk::Line::note(head) }, &key, text, pick) {
        Ok((line, notices)) => {
            book.set_line(&key, line);
            Ok(notices)
        }
        Err(why) => {
            book.finish(&key, Outcome::TurnedAway, &why);
            Ok(Vec::new())
        }
    }
}

impl Routine {
    /// The key its runs' lines carry in the chat (`routine:ID`).
    pub fn key(&self) -> String {
        format!("routine:{}", self.id)
    }

    /// Counts its next time from `now`: none while paused.
    pub fn reschedule(&mut self, now: i64) {
        self.next = if self.paused { None } else { self.schedule.next_after(zone(&self.zone), now) };
    }

    pub fn last(&self) -> Option<&Run> {
        self.runs.last()
    }

    /// It runs once: a reminder, whether a Rivet set it or the person saved it.
    pub fn one_off(&self) -> bool {
        matches!(self.schedule, Schedule::Once(_))
    }

    /// What tells the person a one-off came due, as a notification: the Rivet's name over
    /// "Reminder: NAME". None for a routine that repeats, whose answer is its news.
    pub fn due_note(&self, desk: &Desk) -> Option<(String, String)> {
        self.one_off().then(|| (desk.rivet(&self.rivet).map(|r| r.name.clone()).unwrap_or_else(|| "Riveting".into()), format!("Reminder: {}", self.name)))
    }

    /// What the Rivet is sent for a run at `now` that was due at `due`. `you` is what the
    /// Rivets call the person.
    pub fn prompt(&self, you: &str, now: i64, due: i64) -> String {
        if self.one_off() {
            let mut out = format!("The reminder \"{}\" for {you} is due. It is {} there ({}).\n", self.name, spoken(&self.zone, now), self.zone);
            if now - due > LATE_SECS {
                out.push_str(&format!("It was due {}, but nothing was running then, so it comes now.\n", spoken(&self.zone, due)));
            }
            out.push_str(&format!("{you} was told it's due and reads your answer next: remind them in a line or two, in your own words. If it asks for work, do it first and say what came of it.\nThe reminder:\n{}\n", self.instruction));
            return out;
        }
        let mut out = format!("Your routine \"{}\" is running ({}, {}). It is {} there.\n", self.name, self.schedule.words().to_lowercase(), self.zone, spoken(&self.zone, now));
        if now - due > LATE_SECS {
            out.push_str(&format!("It was due {}, but nothing was running then, so it runs now, once. Runs missed in between are skipped.\n", spoken(&self.zone, due)));
        }
        out.push_str(&format!("{you} isn't watching this run: do the work, then write the result for {you} to read later, short and plain. When only {you} can decide something, move a card to needs you.\nThe routine, in {you}'s words:\n{}\n", self.instruction));
        out
    }

    pub fn json(&self) -> Value {
        json!({
            "id": self.id,
            "rivet": self.rivet,
            "name": self.name,
            "instruction": self.instruction,
            "schedule": schedule_json(&self.schedule),
            "words": self.schedule.words(),
            "zone": self.zone,
            "paused": self.paused,
            "created": self.created,
            "next": self.next,
            "runs": self.runs.iter().map(Run::json).collect::<Vec<_>>(),
            "set_by_rivet": self.set_by_rivet,
        })
    }

    pub fn from_json(v: &Value) -> Option<Routine> {
        let text = |k: &str| v[k].as_str().map(str::to_string);
        Some(Routine {
            id: text("id")?,
            rivet: text("rivet")?,
            name: text("name")?,
            instruction: text("instruction").unwrap_or_default(),
            schedule: schedule_from_json(&v["schedule"])?,
            zone: text("zone").unwrap_or_else(|| "UTC".into()),
            paused: v["paused"] == true,
            created: v["created"].as_i64().unwrap_or(0),
            next: v["next"].as_i64(),
            runs: v["runs"].as_array().map(|a| a.iter().filter_map(Run::from_json).collect()).unwrap_or_default(),
            set_by_rivet: v["set_by_rivet"] == true,
        })
    }
}

/// Every routine of one person's Rivets.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Book {
    pub routines: Vec<Routine>,
}

/// A run's key, as a turn carries it: `routine:ID#AT`.
pub fn run_key(id: &str, at: i64) -> String {
    format!("routine:{id}#{at}")
}

/// The routine id and start time in a run's key, when it is a routine's.
pub fn parse_run_key(key: &str) -> Option<(&str, i64)> {
    let (id, at) = key.strip_prefix("routine:")?.split_once('#')?;
    Some((id, at.parse().ok()?))
}

impl Book {
    pub fn read(data: &Path) -> Book {
        std::fs::read_to_string(data.join(FILE)).map(|t| Book::parse(&t)).unwrap_or_default()
    }

    pub fn parse(text: &str) -> Book {
        let mut book = Book::default();
        for line in text.lines() {
            if let Some(v) = line.strip_prefix("routine=") {
                let p: Vec<&str> = v.split(SEP).collect();
                if p.len() < 9 || p[0].is_empty() {
                    continue;
                }
                let Some(schedule) = Schedule::parse(p[4]) else { continue };
                book.routines.push(Routine {
                    id: p[0].into(),
                    rivet: p[1].into(),
                    name: p[2].into(),
                    instruction: p[3].replace(NL, "\n"),
                    schedule,
                    zone: p[5].into(),
                    paused: p[6] == "1",
                    created: p[7].parse().unwrap_or(0),
                    next: p[8].parse().ok(),
                    runs: Vec::new(),
                    set_by_rivet: p.get(9) == Some(&"1"),
                });
            } else if let Some(v) = line.strip_prefix("run=") {
                let p: Vec<&str> = v.split(SEP).collect();
                if p.len() < 6 {
                    continue;
                }
                let (Some(r), Ok(at), Some(outcome)) = (book.routines.iter_mut().find(|r| r.id == p[0]), p[1].parse(), Outcome::parse(p[3])) else { continue };
                r.runs.push(Run { at, due: p[2].parse().unwrap_or(at), outcome, detail: p[4].into(), line: p[5].parse().ok() });
            }
        }
        book
    }

    pub fn text(&self) -> String {
        let mut out = String::new();
        for r in &self.routines {
            let next = r.next.map(|n| n.to_string()).unwrap_or_default();
            out.push_str(&format!("routine={}\n", join(&[&r.id, &r.rivet, &r.name, &keep_breaks(&r.instruction), &r.schedule.record(), &r.zone, if r.paused { "1" } else { "0" }, &r.created.to_string(), &next, if r.set_by_rivet { "1" } else { "0" }])));
            for run in &r.runs {
                let line = run.line.map(|l| l.to_string()).unwrap_or_default();
                out.push_str(&format!("run={}\n", join(&[&r.id, &run.at.to_string(), &run.due.to_string(), run.outcome.name(), &run.detail, &line])));
            }
        }
        out
    }

    pub fn write(&self, data: &Path) -> std::io::Result<()> {
        if self.routines.is_empty() {
            return match std::fs::remove_file(data.join(FILE)) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
                _ => Ok(()),
            };
        }
        put(&data.join(FILE), &self.text())
    }

    pub fn get(&self, id: &str) -> Option<&Routine> {
        self.routines.iter().find(|r| r.id == id)
    }

    fn get_mut(&mut self, id: &str) -> Option<&mut Routine> {
        self.routines.iter_mut().find(|r| r.id == id)
    }

    pub fn for_rivet<'a>(&'a self, rivet: &'a str) -> impl Iterator<Item = &'a Routine> + 'a {
        self.routines.iter().filter(move |r| r.rivet == rivet)
    }

    /// Adds a routine, with an id made from its name. Returns the id.
    pub fn add(&mut self, d: Draft, now: i64) -> Result<String, String> {
        d.check(now)?;
        if self.routines.len() >= ROUTINES_MAX {
            return Err(format!("You have {ROUTINES_MAX} routines, the most Riveting keeps. Delete one first."));
        }
        let slug: String = d.name.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
        let slug: String = slug.split('-').filter(|s| !s.is_empty()).collect::<Vec<_>>().join("-").chars().take(32).collect();
        let base = if slug.is_empty() { "routine".to_string() } else { slug };
        let mut id = base.clone();
        let mut n = 2;
        while self.get(&id).is_some() {
            id = format!("{base}-{n}");
            n += 1;
        }
        let mut r = Routine { id: id.clone(), rivet: d.rivet, name: d.name.trim().into(), instruction: d.instruction.trim().into(), schedule: d.schedule, zone: d.zone.trim().into(), paused: false, created: now, next: None, runs: Vec::new(), set_by_rivet: false };
        r.reschedule(now);
        self.routines.push(r);
        Ok(id)
    }

    /// Changes a routine. Its next time is counted again from now.
    pub fn edit(&mut self, id: &str, d: Draft, now: i64) -> Result<(), String> {
        d.check(now)?;
        let r = self.get_mut(id).ok_or("That routine is gone.")?;
        r.rivet = d.rivet;
        r.name = d.name.trim().into();
        r.instruction = d.instruction.trim().into();
        r.schedule = d.schedule;
        r.zone = d.zone.trim().into();
        r.set_by_rivet = false;
        r.reschedule(now);
        Ok(())
    }

    /// The reminders Rivet `rivet` set that haven't come due yet.
    pub fn reminders_waiting(&self, rivet: &str) -> usize {
        self.for_rivet(rivet).filter(|r| r.set_by_rivet && r.next.is_some()).count()
    }

    pub fn delete(&mut self, id: &str) -> Option<Routine> {
        let i = self.routines.iter().position(|r| r.id == id)?;
        Some(self.routines.remove(i))
    }

    /// Pauses or resumes. Resuming counts the next time from now, so nothing missed while
    /// paused runs.
    pub fn pause(&mut self, id: &str, paused: bool, now: i64) -> bool {
        let Some(r) = self.get_mut(id) else { return false };
        r.paused = paused;
        r.reschedule(now);
        true
    }

    /// The routines of a Rivet that was deleted go with it.
    pub fn drop_rivet(&mut self, rivet: &str) -> bool {
        let n = self.routines.len();
        self.routines.retain(|r| r.rivet != rivet);
        n != self.routines.len()
    }

    /// The routines due at `now`, by id with the time each was due. Each is taken once however
    /// many times it was missed, and its next time is counted from now.
    pub fn take_due(&mut self, now: i64) -> Vec<(String, i64)> {
        let mut due = Vec::new();
        for r in self.routines.iter_mut().filter(|r| !r.paused) {
            if let Some(next) = r.next.filter(|n| *n <= now) {
                due.push((r.id.clone(), next));
                r.next = r.schedule.next_after(zone(&r.zone), now);
            }
        }
        due
    }

    /// The soonest time a routine is due.
    pub fn next_due(&self) -> Option<i64> {
        self.routines.iter().filter(|r| !r.paused).filter_map(|r| r.next).min()
    }

    /// Records that a run of routine `id` starts at `now`, due at `due`. Returns its key, or
    /// None when the routine is gone or a run that started this second is already there.
    pub fn begin(&mut self, id: &str, due: i64, now: i64) -> Option<String> {
        let r = self.get_mut(id)?;
        if r.runs.iter().any(|x| x.at == now) {
            return None;
        }
        r.runs.push(Run { at: now, due, outcome: Outcome::Running, detail: String::new(), line: None });
        trim_runs(&mut r.runs);
        Some(run_key(id, now))
    }

    fn run_mut(&mut self, key: &str) -> Option<&mut Run> {
        let (id, at) = parse_run_key(key)?;
        self.get_mut(id)?.runs.iter_mut().find(|x| x.at == at)
    }

    /// The run's line in the chat.
    pub fn set_line(&mut self, key: &str, line: usize) {
        if let Some(run) = self.run_mut(key) {
            run.line = Some(line);
        }
    }

    /// The run ended: done, or failed and why, or not run at all.
    pub fn finish(&mut self, key: &str, outcome: Outcome, detail: &str) -> bool {
        let Some(run) = self.run_mut(key) else { return false };
        run.outcome = outcome;
        run.detail = detail.chars().take(300).collect();
        true
    }

    /// Runs left running when the program stopped ended with it.
    pub fn interrupted(&mut self, why: &str) {
        for run in self.routines.iter_mut().flat_map(|r| r.runs.iter_mut()).filter(|x| x.outcome == Outcome::Running) {
            run.outcome = Outcome::Failed;
            run.detail = why.into();
        }
    }

    pub fn json(&self) -> Value {
        Value::Array(self.routines.iter().map(Routine::json).collect())
    }

    pub fn from_json(v: &Value) -> Book {
        Book { routines: v.as_array().map(|a| a.iter().filter_map(Routine::from_json).collect()).unwrap_or_default() }
    }
}

/// A Rivet suggesting a routine, from a `routine` block at the end of its reply:
///
/// ````text
/// ```routine
/// name: Morning brief
/// when: every weekday at 9:00
/// do: Sum up my calendar and unread mail.
/// ```
/// ````
///
/// It shows as a card; only the person's Save in the editor adds it, except for a reminder
/// [`take`] sets.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ask {
    pub name: String,
    /// When, as the Rivet wrote it; [`Schedule::from_words_at`] reads it.
    pub when: String,
    pub instruction: String,
    /// Why the block wasn't turned into a card, said to the person and the Rivet.
    pub refused: Option<String>,
    /// It came from the Rivet's turn answering the person in their own chat with it: not a
    /// room, a side conversation, or a run of a routine, a webhook or an app event. Only such a
    /// block may set a reminder. The team sets it.
    pub own_chat: bool,
}

impl Ask {
    pub fn read(lines: &[&str]) -> Ask {
        let mut a = Ask::default();
        for line in lines.iter().take(12) {
            let Some((k, v)) = line.split_once(':') else { continue };
            let v: String = v.split_whitespace().collect::<Vec<_>>().join(" ");
            match k.trim().to_lowercase().as_str() {
                "name" => a.name = v.chars().take(NAME_MAX).collect(),
                "when" | "schedule" => a.when = v.chars().take(120).collect(),
                "do" | "instruction" | "what" => a.instruction = v.chars().take(INSTRUCTION_MAX).collect(),
                _ => {}
            }
        }
        if lines.iter().any(|l| crate::keys::looks_like_key(l)) {
            a.refused = Some("it had a key in it. Keys go only into the field Riveting shows".into());
        } else if a.name.is_empty() || a.instruction.is_empty() {
            a.refused = Some("it didn't say both its name and what to do".into());
        }
        a
    }

    /// The schedule it asked for, on the person's clock, when Riveting can read it.
    pub fn schedule(&self, desk: &Desk) -> Option<Schedule> {
        Schedule::from_words_at(&self.when, &desk.time(), &desk.zone_name(), desk.twelve == Some(true))
    }
}

/// What became of a routine a Rivet asked for ([`take`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Taken {
    /// Set as a reminder: its id, and the line in the chat saying so.
    Set(String, usize),
    /// A card for the person to review, with the schedule read from it, and the line saying
    /// why a reminder wasn't set, when it was one.
    Card(Option<Schedule>, Option<usize>),
    /// Neither: the line saying why, which the Rivet is told on its next turn.
    Refused(usize),
}

/// A routine block from Rivet `rivet`'s turn in `conv`. A single time in the future, asked for
/// in the person's own chat with the Rivet ([`Ask::own_chat`]), is set at once as a reminder:
/// a line in the chat says so and opens it. Anything else is a card the person saves: a
/// routine that repeats, a block from anywhere else, a time more than a year ahead, or one past
/// the [`REMINDERS_MAX`] waiting for that Rivet. A time that has passed is refused. A block
/// with a key in it never gets here ([`Ask::read`] refuses it).
pub fn take(book: &mut Book, desk: &mut Desk, rivet: &str, conv: &Conv, a: &Ask) -> Taken {
    let schedule = a.schedule(desk);
    let Some(Schedule::Once(at)) = schedule.filter(|_| a.own_chat && a.refused.is_none() && *conv == Conv::Chat(rivet.to_string())) else { return Taken::Card(schedule, None) };
    let (now, zone_name, you, twelve) = (desk.time(), desk.zone_name(), desk.you().to_string(), desk.twelve == Some(true));
    let speaker = desk.rivet(rivet).map(|r| r.name.clone()).unwrap_or_default();
    let when = |d: NaiveDateTime| {
        let day = match (d.date() - now.today()).num_days() {
            0 => "today".to_string(),
            1 => "tomorrow".to_string(),
            _ => d.format("%a, %b %-d").to_string(),
        };
        format!("{day} at {}", time_of_day(d.time(), Some(twelve)))
    };
    let told = |desk: &mut Desk, line: String, heard: String| desk.push(conv, Line { heard: Some(heard), ..Line::note(line) }.now()).unwrap_or_default();
    let due = resolve(zone(&zone_name), at);
    if due.is_none_or(|t| t <= now.at as i64) {
        let j = told(
            desk,
            format!("{speaker} asked for a reminder, \"{}\", but Riveting didn't set it, because {} has passed.", a.name, when(at)),
            format!("Riveting didn't set your reminder \"{}\": {} has passed, so it would never come. Tell {you}, and ask for a later time if they still want it.", a.name, when(at)),
        );
        return Taken::Refused(j);
    }
    let why = if due.is_some_and(|t| t - now.at as i64 > REMINDER_AHEAD) {
        Some("it's more than a year ahead".to_string())
    } else if book.reminders_waiting(rivet) >= REMINDERS_MAX {
        Some(format!("{speaker} already has {REMINDERS_MAX} reminders waiting"))
    } else {
        None
    };
    if let Some(why) = why {
        let j = told(desk, format!("Riveting didn't set {speaker}'s reminder \"{}\" for {}, because {why}. Save it on its card to keep it.", a.name, when(at)), format!("Riveting didn't set your reminder \"{}\", because {why}: {you} sees it as a card and it isn't set until they save it.", a.name));
        return Taken::Card(schedule, Some(j));
    }
    let draft = Draft { rivet: rivet.to_string(), name: a.name.clone(), instruction: a.instruction.clone(), schedule: Schedule::Once(at), zone: zone_name };
    match book.add(draft, now.at as i64) {
        Ok(id) => {
            if let Some(r) = book.get_mut(&id) {
                r.set_by_rivet = true;
            }
            let j = desk.push(conv, Line { run: Some(format!("routine:{id}")), ..Line::note(format!("Reminder set for {}: {}", when(at), a.name)) }.now()).unwrap_or_default();
            Taken::Set(id, j)
        }
        Err(why) => Taken::Refused(told(desk, format!("{speaker} asked for a reminder, \"{}\", but Riveting didn't set it. {why}", a.name), format!("Riveting didn't set your reminder \"{}\": {why}", a.name))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono_tz::America::New_York;

    fn at(zone: Tz, y: i32, mo: u32, d: u32, h: u32, mi: u32) -> i64 {
        resolve(zone, NaiveDate::from_ymd_opt(y, mo, d).unwrap().and_hms_opt(h, mi, 0).unwrap()).unwrap()
    }

    fn local(zone: Tz, t: i64) -> String {
        zone.timestamp_opt(t, 0).unwrap().format("%a %Y-%m-%d %H:%M %Z").to_string()
    }

    fn time(h: u32, m: u32) -> NaiveTime {
        NaiveTime::from_hms_opt(h, m, 0).unwrap()
    }

    #[test]
    fn every_weekday_at_nine_skips_the_weekend_in_the_persons_zone() {
        let s = Schedule::Days(WEEKDAYS, time(9, 0));
        let next = s.next_after(New_York, at(New_York, 2026, 12, 4, 10, 0)).unwrap();
        assert_eq!(local(New_York, next), "Mon 2026-12-07 09:00 EST");
        assert_eq!(s.next_after(New_York, next - 1), Some(next), "strictly after: a second before is that run");
        assert_eq!(local(New_York, s.next_after(New_York, next).unwrap()), "Tue 2026-12-08 09:00 EST");
        assert_eq!(s.words(), "Every weekday at 9:00");
    }

    #[test]
    fn nine_oclock_stays_nine_oclock_across_daylight_saving() {
        let s = Schedule::Days(EVERY_DAY, time(9, 0));
        let next = s.next_after(New_York, at(New_York, 2026, 3, 7, 9, 30)).unwrap();
        assert_eq!(local(New_York, next), "Sun 2026-03-08 09:00 EDT");
        assert_eq!(next - at(New_York, 2026, 3, 7, 9, 0), 23 * 3600, "the day the clocks go forward is 23 hours long");
        let fall = s.next_after(New_York, at(New_York, 2026, 10, 31, 9, 30)).unwrap();
        assert_eq!(local(New_York, fall), "Sun 2026-11-01 09:00 EST");
        assert_eq!(fall - at(New_York, 2026, 10, 31, 9, 0), 25 * 3600);
    }

    #[test]
    fn a_time_the_clocks_skip_runs_once_at_the_same_moment_in_the_new_time() {
        let s = Schedule::Days(EVERY_DAY, time(2, 30));
        let next = s.next_after(New_York, at(New_York, 2026, 3, 7, 12, 0)).unwrap();
        assert_eq!(local(New_York, next), "Sun 2026-03-08 03:30 EDT");
        assert_eq!(local(New_York, s.next_after(New_York, next).unwrap()), "Mon 2026-03-09 02:30 EDT");
    }

    #[test]
    fn a_time_that_happens_twice_runs_once_at_the_first() {
        let s = Schedule::Days(EVERY_DAY, time(1, 30));
        let next = s.next_after(New_York, at(New_York, 2026, 10, 31, 12, 0)).unwrap();
        assert_eq!(local(New_York, next), "Sun 2026-11-01 01:30 EDT");
        assert_eq!(local(New_York, s.next_after(New_York, next).unwrap()), "Mon 2026-11-02 01:30 EST", "not again an hour later");
    }

    #[test]
    fn every_hour_runs_each_real_hour_through_the_changes() {
        let s = Schedule::Hourly(15);
        let walk = |from: i64, n: usize| {
            let mut t = from;
            (0..n)
                .map(|_| {
                    t = s.next_after(New_York, t).unwrap();
                    local(New_York, t)
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(walk(at(New_York, 2026, 3, 8, 0, 0), 4), ["Sun 2026-03-08 00:15 EST", "Sun 2026-03-08 01:15 EST", "Sun 2026-03-08 03:15 EDT", "Sun 2026-03-08 04:15 EDT"], "2:15 doesn't happen that night");
        assert_eq!(walk(at(New_York, 2026, 11, 1, 0, 30), 3), ["Sun 2026-11-01 01:15 EDT", "Sun 2026-11-01 01:15 EST", "Sun 2026-11-01 02:15 EST"], "1:15 happens twice, an hour apart");
    }

    #[test]
    fn a_half_hour_zone_keeps_its_own_minutes() {
        let kolkata = chrono_tz::Asia::Kolkata;
        let next = Schedule::Hourly(0).next_after(kolkata, at(kolkata, 2026, 12, 3, 9, 10)).unwrap();
        assert_eq!(local(kolkata, next), "Thu 2026-12-03 10:00 IST");
        assert_eq!(next % 3600, 30 * 60, "which is half past in UTC");
        let mondays = Schedule::Days([true, false, false, false, false, false, false], time(8, 0));
        assert_eq!(local(kolkata, mondays.next_after(kolkata, next).unwrap()), "Mon 2026-12-07 08:00 IST");
    }

    #[test]
    fn once_runs_once_and_then_never() {
        let s = Schedule::Once(NaiveDate::from_ymd_opt(2026, 12, 10).unwrap().and_time(time(14, 0)));
        let t = s.next_after(New_York, at(New_York, 2026, 12, 3, 9, 0)).unwrap();
        assert_eq!(local(New_York, t), "Thu 2026-12-10 14:00 EST");
        assert_eq!(s.next_after(New_York, t), None);
        assert_eq!(s.words(), "Once, on Thu, Dec 10, 2026 at 14:00");
    }

    fn book_with(schedule: Schedule, now: i64) -> (Book, String) {
        let mut b = Book::default();
        let id = b.add(Draft { rivet: "nova".into(), name: "Morning brief".into(), instruction: "Sum up my day.".into(), schedule, zone: "America/New_York".into() }, now).unwrap();
        (b, id)
    }

    #[test]
    fn missed_runs_run_once_late_and_the_next_is_counted_from_now() {
        let monday_eight = at(New_York, 2026, 12, 7, 8, 0);
        let (mut b, id) = book_with(Schedule::Days(EVERY_DAY, time(9, 0)), monday_eight);
        assert_eq!(id, "morning-brief");
        assert_eq!(b.take_due(monday_eight + 60), [], "not yet");
        // The computer slept from Monday 8:00 to Thursday 11:42: four runs were missed.
        let thursday = at(New_York, 2026, 12, 10, 11, 42);
        let due = b.take_due(thursday);
        assert_eq!(due, [(id.clone(), at(New_York, 2026, 12, 7, 9, 0))], "one run, for the first time it was due");
        assert_eq!(b.take_due(thursday + 1), [], "and not again");
        assert_eq!(local(New_York, b.get(&id).unwrap().next.unwrap()), "Fri 2026-12-11 09:00 EST");
        let key = b.begin(&id, due[0].1, thursday).unwrap();
        assert!(b.get(&id).unwrap().last().unwrap().late());
        let prompt = b.get(&id).unwrap().prompt("Aaron", thursday, due[0].1);
        assert!(prompt.contains("It was due Monday, December 7, 2026, 9:00") && prompt.contains("runs now, once"), "{prompt}");
        assert!(prompt.contains("It is Thursday, December 10, 2026, 11:42 there."), "{prompt}");
        assert!(b.finish(&key, Outcome::Done, ""));
        assert_eq!(b.get(&id).unwrap().last().unwrap().outcome, Outcome::Done);
    }

    #[test]
    fn a_missed_single_run_runs_once_on_waking_then_is_done() {
        let now = at(New_York, 2026, 12, 3, 9, 0);
        let (mut b, id) = book_with(Schedule::Once(NaiveDate::from_ymd_opt(2026, 12, 4).unwrap().and_time(time(14, 0))), now);
        let later = at(New_York, 2026, 12, 8, 9, 0);
        assert_eq!(b.take_due(later).len(), 1);
        assert_eq!(b.get(&id).unwrap().next, None);
        assert_eq!(b.take_due(later + 3600), []);
    }

    #[test]
    fn pausing_skips_what_was_missed_and_resuming_counts_from_now() {
        let now = at(New_York, 2026, 12, 3, 8, 0);
        let (mut b, id) = book_with(Schedule::Hourly(0), now);
        assert!(b.pause(&id, true, now));
        assert_eq!(b.next_due(), None);
        let later = now + 5 * 3600 + 600;
        assert_eq!(b.take_due(later), []);
        b.pause(&id, false, later);
        assert_eq!(local(New_York, b.next_due().unwrap()), "Thu 2026-12-03 14:00 EST");
        assert_eq!(b.take_due(later), [], "nothing missed while paused runs");
    }

    #[test]
    fn the_file_keeps_every_field_and_runs() {
        let now = at(New_York, 2026, 12, 3, 8, 0);
        let (mut b, id) = book_with(Schedule::Days([true, false, true, false, true, false, false], time(7, 45)), now);
        b.routines[0].instruction = "Line one\nLine two".into();
        let key = b.begin(&id, now, now).unwrap();
        b.set_line(&key, 12);
        b.finish(&key, Outcome::Failed, "Claude isn't signed in.");
        b.add(Draft { rivet: "kai".into(), name: "Tick".into(), instruction: "Check.".into(), schedule: Schedule::Hourly(5), zone: "Asia/Kolkata".into() }, now).unwrap();
        b.pause("tick", true, now);
        let back = Book::parse(&b.text());
        assert_eq!(back, b);
        assert_eq!(Book::from_json(&b.json()), b, "and through the JSON the apps read");
        assert_eq!(back.routines[0].schedule.words(), "Every Monday, Wednesday and Friday at 7:45");
    }

    #[test]
    fn runs_left_running_end_as_failed_and_the_history_stays_short() {
        let now = at(New_York, 2026, 12, 3, 8, 0);
        let (mut b, id) = book_with(Schedule::Hourly(0), now);
        for k in 0..30 {
            b.begin(&id, now + k, now + k);
        }
        assert_eq!(b.get(&id).unwrap().runs.len(), RUNS_KEPT);
        assert_eq!(b.begin(&id, now + 29, now + 29), None, "one run a second");
        b.interrupted("Riveting closed before it finished.");
        assert!(b.get(&id).unwrap().runs.iter().all(|r| r.outcome == Outcome::Failed));
    }

    #[test]
    fn a_draft_says_what_is_missing() {
        let now = at(New_York, 2026, 12, 3, 8, 0);
        let mut d = Draft { rivet: "nova".into(), name: "".into(), instruction: "x".into(), schedule: Schedule::Hourly(0), zone: "America/New_York".into() };
        assert_eq!(d.check(now), Err("Give the routine a name.".into()));
        d.name = "Brief".into();
        d.zone = "Mars/Olympus".into();
        assert!(d.check(now).unwrap_err().contains("isn't a time zone"));
        d.zone = "America/New_York".into();
        d.schedule = Schedule::Once(NaiveDate::from_ymd_opt(2026, 12, 1).unwrap().and_time(time(9, 0)));
        assert_eq!(d.check(now), Err("That time has passed. Pick a later one.".into()));
        d.schedule = Schedule::Days([false; 7], time(9, 0));
        assert_eq!(d.check(now), Err("Pick at least one day.".into()));
        let ok = Draft { schedule: Schedule::Hourly(30), ..d };
        assert_eq!(Draft::from_json(&ok.json()), Ok(ok));
    }

    #[test]
    fn a_rivet_writes_the_schedule_in_words() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 3).unwrap();
        let read = |s: &str| Schedule::from_words(s, today).map(|s| s.words());
        assert_eq!(read("every weekday at 9:00").as_deref(), Some("Every weekday at 9:00"));
        assert_eq!(read("Every Monday at 8am").as_deref(), Some("Every Monday at 8:00"));
        assert_eq!(read("every mon, wed and fri at 6:30 pm").as_deref(), Some("Every Monday, Wednesday and Friday at 18:30"));
        assert_eq!(read("Mondays at 7").as_deref(), Some("Every Monday at 7:00"));
        assert_eq!(read("Every hour").as_deref(), Some("Every hour, on the hour"));
        assert_eq!(read("every hour at :15").as_deref(), Some("Every hour at :15"));
        assert_eq!(read("daily at noon").as_deref(), Some("Every day at 12:00"));
        assert_eq!(read("once on Dec 10 at 14:00").as_deref(), Some("Once, on Thu, Dec 10, 2026 at 14:00"));
        assert_eq!(read("on 2027-01-05 at 9").as_deref(), Some("Once, on Tue, Jan 5, 2027 at 9:00"));
        assert_eq!(read("once on Feb 1 at 7am").as_deref(), Some("Once, on Mon, Feb 1, 2027 at 7:00"), "a date that has passed this year is next year's");
        assert_eq!(read("every day"), None, "a day with no time isn't guessed");
        assert_eq!(read("when the moon is full"), None);
        assert_eq!(read("every hour at :75"), None);
    }

    /// The person's clock at a wall-clock time in `zone`.
    fn clock_at(zone: &str, y: i32, mo: u32, d: u32, h: u32, mi: u32) -> Clock {
        Clock::in_zone(at(super::zone(zone), y, mo, d, h, mi) as u64, zone)
    }

    fn once(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> Option<Schedule> {
        Some(Schedule::Once(NaiveDate::from_ymd_opt(y, mo, d).unwrap().and_hms_opt(h, mi, 0).unwrap()))
    }

    #[test]
    fn a_time_said_from_now_is_a_single_time_on_the_persons_clock() {
        let now = clock_at("America/Detroit", 2026, 12, 6, 20, 2);
        let read = |s: &str| Schedule::from_words_at(s, &now, "America/Detroit", false);
        assert_eq!(read("in 10 minutes"), once(2026, 12, 6, 20, 12));
        assert_eq!(read("In 10 minutes."), once(2026, 12, 6, 20, 12));
        assert_eq!(read("once in 10 minutes"), once(2026, 12, 6, 20, 12));
        assert_eq!(read("10 minutes from now"), once(2026, 12, 6, 20, 12));
        assert_eq!(read("in 10min"), once(2026, 12, 6, 20, 12));
        assert_eq!(read("in 2 hours"), once(2026, 12, 6, 22, 2));
        assert_eq!(read("in an hour"), once(2026, 12, 6, 21, 2));
        assert_eq!(read("in half an hour"), once(2026, 12, 6, 20, 32));
        assert_eq!(read("in an hour and a half"), once(2026, 12, 6, 21, 32));
        assert_eq!(read("in 1 hour and 15 minutes"), once(2026, 12, 6, 21, 17));
        assert_eq!(read("in 3 days"), once(2026, 12, 9, 20, 2));
        assert_eq!(read("in a week"), once(2026, 12, 13, 20, 2));
        assert_eq!(read("today at 20:12"), once(2026, 12, 6, 20, 12));
        assert_eq!(read("tonight at 9"), once(2026, 12, 6, 21, 0), "tonight's 9 is 9 in the evening");
        assert_eq!(read("tonight at 8"), once(2026, 12, 6, 20, 0), "read even though it has passed, so it can be refused");
        assert_eq!(read("tomorrow at 9"), once(2026, 12, 7, 9, 0));
        assert_eq!(read("tomorrow at 9am"), once(2026, 12, 7, 9, 0));
        assert_eq!(read("tomorrow evening at 7"), once(2026, 12, 7, 19, 0));
        assert_eq!(read("at 8:12 PM"), once(2026, 12, 6, 20, 12), "the next 8:12 PM is tonight");
        assert_eq!(read("at 8:00 PM"), once(2026, 12, 7, 20, 0), "8 PM has passed, so the next one is tomorrow");
        assert_eq!(read("at 8:30"), once(2026, 12, 7, 8, 30), "on a 24-hour clock 8:30 is the morning");
        assert_eq!(Schedule::from_words_at("at 8:30", &now, "America/Detroit", true), once(2026, 12, 6, 20, 30), "on a 12-hour clock it's the next 8:30, tonight");
        assert_eq!(read("every weekday at 9:00").map(|s| s.words()).as_deref(), Some("Every weekday at 9:00"), "what it read before still reads");
        assert_eq!(read("once on Dec 10 at 14:00"), once(2026, 12, 10, 14, 0));
        for no in ["in a while", "tomorrow", "in 10", "in minutes", "at", "in 99999 days"] {
            assert_eq!(read(no), None, "{no}");
        }
    }

    #[test]
    fn a_time_from_now_crosses_midnight_and_the_clock_change() {
        let late = clock_at("America/Detroit", 2026, 12, 6, 23, 55);
        assert_eq!(Schedule::from_words_at("in 10 minutes", &late, "America/Detroit", false), once(2026, 12, 7, 0, 5));
        assert_eq!(Schedule::from_words_at("at 0:30", &late, "America/Detroit", false), once(2026, 12, 7, 0, 30));
        // The clocks go forward at 2:00 on March 8, 2026: an hour from 1:30 is 3:30 by the clock.
        let spring = clock_at("America/Detroit", 2026, 3, 8, 1, 30);
        assert_eq!(Schedule::from_words_at("in an hour", &spring, "America/Detroit", false), once(2026, 3, 8, 3, 30));
        assert_eq!(Schedule::from_words_at("in 1 day", &clock_at("America/Detroit", 2026, 3, 7, 9, 0), "America/Detroit", false), once(2026, 3, 8, 9, 0), "a day is a calendar day, not 24 hours");
        let r = Schedule::from_words_at("in 90 minutes", &spring, "America/Detroit", false).unwrap();
        assert_eq!(r.next_after(super::zone("America/Detroit"), spring.at as i64), Some(spring.at as i64 + 90 * 60), "it comes 90 real minutes later");
        // The same instant in Auckland is the next day there.
        let auckland = Clock::in_zone(at(super::zone("America/Detroit"), 2026, 12, 6, 20, 2) as u64, "Pacific/Auckland");
        assert_eq!(Schedule::from_words_at("in 10 minutes", &auckland, "Pacific/Auckland", false), once(2026, 12, 7, 14, 12));
    }

    #[test]
    fn the_time_is_written_the_way_the_person_tells_it() {
        let t = NaiveTime::from_hms_opt(20, 2, 0).unwrap();
        assert_eq!(time_of_day(t, Some(true)), "8:02 PM");
        assert_eq!(time_of_day(t, Some(false)), "20:02");
        assert_eq!(time_of_day(t, None), "8:02 PM (20:02)");
    }

    /// The sample desk at 8:02 PM on Sunday, December 6, 2026, in Detroit, with a reminder from
    /// Nova's own chat.
    fn desk_at_eight() -> (Desk, Ask) {
        let desk = Desk { clock: Some(clock_at("America/Detroit", 2026, 12, 6, 20, 2)), zone: Some("America/Detroit".into()), twelve: Some(true), person: "Jordan".into(), ..Desk::sample() };
        let a = Ask { own_chat: true, ..Ask::read(&["name: Check my mail", "when: in 10 minutes", "do: Remind Jordan to check their mail."]) };
        (desk, a)
    }

    #[test]
    fn a_one_off_from_the_persons_chat_is_set_at_once() {
        let (mut desk, a) = desk_at_eight();
        let mut book = Book::default();
        let c = Conv::Chat("nova".into());
        let Taken::Set(id, j) = take(&mut book, &mut desk, "nova", &c, &a) else { panic!("set") };
        let r = book.get(&id).unwrap();
        assert_eq!((r.schedule, r.zone.as_str(), r.set_by_rivet, r.rivet.as_str()), (once(2026, 12, 6, 20, 12).unwrap(), "America/Detroit", true, "nova"));
        assert_eq!(r.next, Some(at(super::zone("America/Detroit"), 2026, 12, 6, 20, 12)));
        let line = &desk.lines(&c)[j];
        assert_eq!((line.text.as_str(), line.run.as_deref()), ("Reminder set for today at 8:12 PM: Check my mail", Some(format!("routine:{id}").as_str())));
        let back = Book::parse(&book.text());
        assert!(back.routines[0].set_by_rivet, "the file keeps who set it");
        assert_eq!(Book::from_json(&book.json()), book);
        let mut edited = book.clone();
        let d = Draft { rivet: "nova".into(), name: "Check my mail".into(), instruction: "x".into(), schedule: r.schedule, zone: r.zone.clone() };
        edited.edit(&id, d, desk.time().at as i64).unwrap();
        assert!(!edited.get(&id).unwrap().set_by_rivet, "saved in the editor, it's the person's");
    }

    #[test]
    fn a_routine_from_anywhere_else_or_that_repeats_is_a_card() {
        let (mut desk, a) = desk_at_eight();
        let mut book = Book::default();
        let chat = Conv::Chat("nova".into());
        let n = desk.lines(&chat).len();
        assert!(matches!(take(&mut book, &mut desk, "nova", &Conv::Room("sams-birthday".into()), &a), Taken::Card(Some(_), _)), "a room");
        assert!(matches!(take(&mut book, &mut desk, "nova", &chat, &Ask { own_chat: false, ..a.clone() }), Taken::Card(Some(_), _)), "a run, a webhook, a side conversation");
        assert!(matches!(take(&mut book, &mut desk, "nova", &Conv::Chat("ada".into()), &a), Taken::Card(..)), "another Rivet's chat");
        assert!(matches!(take(&mut book, &mut desk, "nova", &chat, &Ask { when: "every day at 18:30".into(), ..a.clone() }), Taken::Card(Some(Schedule::Days(..)), None)), "a routine that repeats");
        let keyed = Ask { own_chat: true, ..Ask::read(&["name: X", "when: in 10 minutes", &format!("do: send Bearer {}", "x".repeat(24))]) };
        assert!(keyed.refused.is_some() && matches!(take(&mut book, &mut desk, "nova", &chat, &keyed), Taken::Card(..)), "a block with a key is never set");
        assert!(book.routines.is_empty() && desk.lines(&chat).len() == n, "nothing set and nothing said");
    }

    #[test]
    fn a_past_time_is_refused_and_the_rivet_told_why() {
        let (mut desk, a) = desk_at_eight();
        let mut book = Book::default();
        let c = Conv::Chat("nova".into());
        let Taken::Refused(j) = take(&mut book, &mut desk, "nova", &c, &Ask { when: "today at 7:00 PM".into(), ..a }) else { panic!("refused") };
        assert!(book.routines.is_empty());
        let line = &desk.lines(&c)[j];
        assert_eq!(line.text, "Nova asked for a reminder, \"Check my mail\", but Riveting didn't set it, because today at 7:00 PM has passed.");
        assert!(line.heard.as_deref().is_some_and(|h| h.contains("has passed")), "the Rivet hears it on its next turn");
        assert!(desk.prompt_for("nova", &c).contains("Riveting: Riveting didn't set your reminder"));
    }

    #[test]
    fn a_rivet_has_five_reminders_waiting_at_most_and_none_past_a_year() {
        let (mut desk, a) = desk_at_eight();
        let mut book = Book::default();
        let c = Conv::Chat("nova".into());
        for i in 1..=REMINDERS_MAX {
            assert!(matches!(take(&mut book, &mut desk, "nova", &c, &Ask { when: format!("in {i} hours"), ..a.clone() }), Taken::Set(..)));
        }
        assert!(matches!(take(&mut book, &mut desk, "nova", &c, &a), Taken::Card(Some(_), _)), "the sixth is a card");
        assert!(desk.lines(&c).last().unwrap().text.contains("already has 5 reminders waiting"));
        assert!(matches!(take(&mut book, &mut desk, "ada", &Conv::Chat("ada".into()), &a), Taken::Set(..)), "the cap is per Rivet");
        book.routines.iter_mut().filter(|r| r.rivet == "nova").for_each(|r| r.next = None);
        assert!(matches!(take(&mut book, &mut desk, "nova", &c, &a), Taken::Set(..)), "one that came due no longer counts");
        assert!(matches!(take(&mut book, &mut desk, "nova", &c, &Ask { when: "in 400 days".into(), ..a.clone() }), Taken::Card(Some(_), _)), "more than a year ahead");
    }

    #[test]
    fn a_due_one_off_says_reminder_and_is_noted_for_the_person() {
        let (desk, _) = desk_at_eight();
        let r = Routine { id: "mail".into(), rivet: "nova".into(), name: "Check my mail".into(), instruction: "Remind me.".into(), schedule: once(2026, 12, 6, 20, 12).unwrap(), zone: "America/Detroit".into(), paused: false, created: 0, next: None, runs: Vec::new(), set_by_rivet: true };
        assert_eq!(r.due_note(&desk), Some(("Nova".into(), "Reminder: Check my mail".into())));
        let due = at(super::zone("America/Detroit"), 2026, 12, 6, 20, 12);
        assert!(r.prompt("Jordan", due, due).starts_with("The reminder \"Check my mail\" for Jordan is due. It is Sunday, December 6, 2026, 20:12 there (America/Detroit)."));
        let daily = Routine { schedule: Schedule::Days(EVERY_DAY, time(9, 0)), ..r };
        assert_eq!(daily.due_note(&desk), None, "a repeating routine's news is its answer");
    }

    #[test]
    fn a_suggestion_needs_a_name_and_what_to_do_and_never_a_key() {
        let a = Ask::read(&["name: Morning brief", "when: every weekday at 9:00", "do: Sum up my calendar."]);
        assert_eq!((a.name.as_str(), a.when.as_str(), a.instruction.as_str(), a.refused.as_deref()), ("Morning brief", "every weekday at 9:00", "Sum up my calendar.", None));
        assert!(Ask::read(&["name: X", "when: hourly"]).refused.is_some());
        assert!(Ask::read(&["name: X", "do: use sk-ant-api03-abcdefghijklmnopqrstuvwxyz0123456789"]).refused.unwrap().contains("key"));
    }
}
