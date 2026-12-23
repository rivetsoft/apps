//! The words, colors and view names Rivet Calendar and Burrow Bubble's web Calendar share.
//! The web page asks the server for this, so it doesn't keep a second copy.

use rivet_i18n::t;

/// Calendar colors, in the order a new calendar takes the next one.
pub const COLORS: [[u8; 3]; 8] = [[0xe0, 0x57, 0x3f], [0x72, 0x87, 0xfd], [0x40, 0xa0, 0x2b], [0xdf, 0x8e, 0x1d], [0x88, 0x39, 0xef], [0x17, 0x92, 0x99], [0xea, 0x76, 0xcb], [0x7c, 0x7f, 0x93]];

/// How tall an hour is in the day and week views, in pixels.
pub const HOUR: u32 = 48;

/// A view: its id, the menu label, and the shortcut key.
pub struct ViewFace {
    pub id: &'static str,
    pub label: &'static str,
    pub key: &'static str,
}

pub const VIEWS: [ViewFace; 4] = [ViewFace { id: "day", label: "Day", key: "D" }, ViewFace { id: "week", label: "Week", key: "W" }, ViewFace { id: "month", label: "Month", key: "M" }, ViewFace { id: "agenda", label: "Agenda", key: "A" }];

/// A repeat the editor offers: its id, the menu label, and the rule, when it makes one.
pub struct RepeatFace {
    pub id: &'static str,
    pub label: &'static str,
    pub rule: Option<&'static str>,
}

pub const REPEATS: [RepeatFace; 7] = [
    RepeatFace { id: "never", label: "Doesn't repeat", rule: None },
    RepeatFace { id: "daily", label: "Every day", rule: Some("FREQ=DAILY") },
    RepeatFace { id: "weekly", label: "Every week", rule: Some("FREQ=WEEKLY") },
    RepeatFace { id: "weekdays", label: "Every weekday", rule: Some("FREQ=WEEKLY;BYDAY=MO,TU,WE,TH,FR") },
    RepeatFace { id: "monthly", label: "Every month", rule: Some("FREQ=MONTHLY") },
    RepeatFace { id: "yearly", label: "Every year", rule: Some("FREQ=YEARLY") },
    RepeatFace { id: "custom", label: "Custom", rule: None },
];

/// The repeat id for a rule, or `custom` when it isn't one of the offered ones.
pub fn repeat_id(rule: Option<&str>) -> &'static str {
    let Some(rule) = rule.map(|r| r.trim().trim_start_matches("RRULE:").to_ascii_uppercase()) else { return "never" };
    REPEATS.iter().find(|r| r.rule == Some(rule.as_str())).map(|r| r.id).unwrap_or("custom")
}

/// The rule for a repeat id. `custom` keeps `kept`.
pub fn repeat_rule(id: &str, kept: Option<&str>) -> Option<String> {
    if id == "custom" {
        return kept.map(str::to_string).filter(|r| !r.is_empty());
    }
    REPEATS.iter().find(|r| r.id == id).and_then(|r| r.rule.map(str::to_string))
}

const DAY_CODES: [&str; 7] = ["MO", "TU", "WE", "TH", "FR", "SA", "SU"];

/// A weekday's name in the person's language, 0 being Monday.
pub fn weekday_name(i: usize, long: bool) -> String {
    let mut args = rivet_i18n::FluentArgs::new();
    args.set("day", rivet_i18n::arg(i as u32 + 1));
    rivet_i18n::I18N.format(if long { "weekday-long" } else { "weekday-short" }, &args)
}

/// A month's name in the person's language, 1 being January.
pub fn month_name(month: u32, long: bool) -> String {
    let mut args = rivet_i18n::FluentArgs::new();
    args.set("month", rivet_i18n::arg(month));
    rivet_i18n::I18N.format(if long { "month-long" } else { "month-short" }, &args)
}

/// A day in the person's language, from `long` "Thursday 18 December 2025" down to `short` "Thu 18 Dec".
pub fn day_words(d: chrono::NaiveDate, how: DayWords) -> String {
    use chrono::Datelike;
    let wd = d.weekday().num_days_from_monday() as usize;
    let (day, year) = (d.day(), d.year().to_string());
    match how {
        DayWords::Full => t!("day-full", weekday = weekday_name(wd, true), day = day, month = month_name(d.month(), true), year = year),
        DayWords::Long => t!("day-long", weekday = weekday_name(wd, true), day = day, month = month_name(d.month(), true)),
        DayWords::Short => t!("day-short", weekday = weekday_name(wd, false), day = day, month = month_name(d.month(), false)),
        DayWords::Month => t!("day-month", day = day, month = month_name(d.month(), true)),
        DayWords::MonthShort => t!("day-month", day = day, month = month_name(d.month(), false)),
        DayWords::MonthShortYear => t!("day-month-year", day = day, month = month_name(d.month(), false), year = year),
        DayWords::MonthYear => t!("month-year", month = month_name(d.month(), true), year = year),
        DayWords::MonthShortOfYear => t!("month-year", month = month_name(d.month(), false), year = year),
    }
}

/// How much of a day [day_words] says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DayWords {
    /// "Thursday 18 December 2025"
    Full,
    /// "Thursday 18 December"
    Long,
    /// "Thu 18 Dec"
    Short,
    /// "18 December"
    Month,
    /// "18 Dec"
    MonthShort,
    /// "18 Dec 2025"
    MonthShortYear,
    /// "December 2025"
    MonthYear,
    /// "Dec 2025"
    MonthShortOfYear,
}

/// Names joined as a person would: "Monday", "Monday and Friday", "Monday, Wednesday and Friday".
pub fn and_list(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => t!("list-and", rest = rest.join(&*t!("list-separator")), last = last.as_str()),
    }
}

/// `1st`, `2nd`, `23rd`, `last`.
fn nth(n: i32) -> String {
    match n {
        -1 => t!("nth-last").into(),
        -2 => t!("nth-second-last").into(),
        n if n < 0 => t!("nth-from-last", n = -n, nth = nth(-n)),
        n => {
            let suffix = match (n % 10, n % 100) {
                (_, 11..=13) => "th",
                (1, _) => "st",
                (2, _) => "nd",
                (3, _) => "rd",
                _ => "th",
            };
            t!("nth", n = n, suffix = suffix)
        }
    }
}

/// "the third Thursday", "the last Friday": `n` is the week of the month, `day` the weekday (0
/// being Monday).
fn which_weekday(n: i32, day: usize) -> String {
    t!("on-weekday", n = n, nth = nth(n), weekday = weekday_name(day, true), day = day as u32 + 1)
}

/// A repeat rule in words, for an event that starts on `start`, in `zone` (none for floating or
/// this computer's), on whose clock its last day is read: "Weekly on Thursday", "Every 2
/// weeks on Monday and Wednesday", "Monthly on the third Thursday", "Yearly on December 18,
/// 10 times". A rule too unusual to say reads "Repeats on a custom schedule". In the person's
/// language once a program has registered its words (rivet_i18n), else in English.
pub fn repeat_words(rule: &str, start: chrono::NaiveDate, zone: Option<chrono_tz::Tz>) -> String {
    use chrono::Datelike;
    let mut m: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    for part in rule.trim().trim_start_matches("RRULE:").split(';') {
        if let Some((k, v)) = part.split_once('=') {
            m.insert(k.trim().to_ascii_uppercase(), v.trim().to_ascii_uppercase());
        }
    }
    let custom = || t!("repeat-custom").to_string();
    let every: u32 = m.get("INTERVAL").and_then(|v| v.parse().ok()).unwrap_or(1).max(1);
    // BYDAY: each day with its ordinal (`2TU`, `-1FR`, `MO`), the day as 0 for Monday.
    let mut days: Vec<(Option<i32>, usize)> = Vec::new();
    for d in m.get("BYDAY").map(|s| s.split(',').collect::<Vec<_>>()).unwrap_or_default() {
        let at = d.len().saturating_sub(2);
        let Some(day) = DAY_CODES.iter().position(|c| *c == &d[at..]) else { return custom() };
        let ord = if at > 0 {
            Some(match d[..at].trim_start_matches('+').parse::<i32>() {
                Ok(o) => o,
                Err(_) => return custom(),
            })
        } else {
            None
        };
        days.push((ord, day));
    }
    if let Some(pos) = m.get("BYSETPOS").and_then(|p| p.parse::<i32>().ok())
        && days.len() == 1
    {
        days[0].0 = Some(pos);
    }
    let names: Vec<String> = days.iter().map(|(_, d)| weekday_name(*d, true)).collect();
    let weekdays = days.len() == 5 && (0..5).all(|w| days.iter().any(|(_, d)| *d == w));
    let start_day = weekday_name(start.weekday().num_days_from_monday() as usize, true);
    let month_day: Option<i32> = match m.get("BYMONTHDAY") {
        Some(v) if v.contains(',') => return custom(),
        Some(v) => Some(match v.parse() {
            Ok(d) => d,
            Err(_) => return custom(),
        }),
        None => None,
    };
    let day_of_month = |d: Option<i32>| match d.unwrap_or(start.day() as i32) {
        -1 => t!("on-last-day").to_string(),
        d => t!("on-day", n = d, nth = nth(d)),
    };
    let ordinal_day = || -> Option<String> {
        match days.as_slice() {
            [(Some(o), d)] => Some(which_weekday(*o, *d)),
            _ => None,
        }
    };
    let head = match m.get("FREQ").map(String::as_str) {
        Some("DAILY") if days.is_empty() => {
            if every == 1 {
                t!("repeat-daily").to_string()
            } else {
                t!("repeat-every-days", n = every)
            }
        }
        Some("DAILY") | Some("WEEKLY") => {
            if days.iter().any(|(o, _)| o.is_some()) {
                return custom();
            }
            let on = if names.is_empty() { start_day } else { and_list(&names) };
            match (every, names.len()) {
                (1, 7) => t!("repeat-daily").to_string(),
                (1, _) if weekdays => t!("repeat-weekdays").to_string(),
                (1, _) => t!("repeat-weekly", on = on),
                (n, _) if weekdays => t!("repeat-every-weeks-weekdays", n = n),
                (n, _) => t!("repeat-every-weeks", n = n, on = on),
            }
        }
        Some("MONTHLY") => {
            let on = match ordinal_day() {
                Some(o) => o,
                None if days.is_empty() => day_of_month(month_day),
                None => return custom(),
            };
            if every == 1 { t!("repeat-monthly", on = on) } else { t!("repeat-every-months", n = every, on = on) }
        }
        Some("YEARLY") => {
            let month = match m.get("BYMONTH") {
                Some(v) if v.contains(',') => return custom(),
                Some(v) => match v.parse::<u32>() {
                    Ok(n) if (1..=12).contains(&n) => n,
                    _ => return custom(),
                },
                None => start.month(),
            };
            let name = month_name(month, true);
            let on = match ordinal_day() {
                Some(o) => t!("on-weekday-of", on = o, month = name),
                None if days.is_empty() => match month_day.unwrap_or(start.day() as i32) {
                    -1 => t!("on-last-day-of", month = name),
                    d => t!("on-month-day", month = name, day = d),
                },
                None => return custom(),
            };
            if every == 1 { t!("repeat-yearly", on = on) } else { t!("repeat-every-years", n = every, on = on) }
        }
        _ => return custom(),
    };
    if let Some(n) = m.get("COUNT").and_then(|c| c.parse::<u32>().ok()) {
        return t!("repeat-times", head = head, count = n);
    }
    if let Some(until) = m.get("UNTIL").and_then(|u| crate::event::When::parse(u, None)) {
        let d = match until {
            crate::event::When::Date(d) => d,
            w => crate::expand::wall(&w, zone).date(),
        };
        return t!("repeat-until", head = head, date = date_words(d, true));
    }
    head
}

/// A date as the details say it: "Thu, Dec 18", or with `year_only` "Mar 31, 2027".
fn date_words(d: chrono::NaiveDate, year_only: bool) -> String {
    use chrono::Datelike;
    let wd = weekday_name(d.weekday().num_days_from_monday() as usize, false);
    let (day, month, year) = (d.day(), month_name(d.month(), false), d.year().to_string());
    if year_only { t!("date-year", day = day, month = month, year = year) } else { t!("date-weekday", weekday = wd, day = day, month = month) }
}

/// When an occurrence is, in words: "Thu, Dec 18 · 8:45–9:00 AM", "Thu, Dec 18 · All day",
/// "Thu, Dec 18 – Sat, Dec 20", "Thu, Dec 18, 10:00 PM – Fri, Dec 19, 1:00 AM". The year is said
/// when it isn't `this_year`. `end` is exclusive (an all-day event ends the morning after).
pub fn span_words(start: chrono::NaiveDateTime, end: chrono::NaiveDateTime, all_day: bool, clock_24: bool, this_year: i32) -> String {
    use chrono::Datelike;
    let date = |d: chrono::NaiveDate| {
        if d.year() == this_year {
            date_words(d, false)
        } else {
            let wd = weekday_name(d.weekday().num_days_from_monday() as usize, false);
            t!("date-weekday-year", weekday = wd, day = d.day(), month = month_name(d.month(), false), year = d.year().to_string())
        }
    };
    let time = |t: chrono::NaiveTime| if clock_24 { t.format("%H:%M").to_string() } else { t.format("%-I:%M %p").to_string() };
    if all_day {
        let last = (end - chrono::Duration::days(1)).date().max(start.date());
        return if last == start.date() { t!("span-all-day", date = date(start.date())) } else { t!("span-days", from = date(start.date()), to = date(last)) };
    }
    if end.date() != start.date() && !(end.time() == chrono::NaiveTime::MIN && end.date() == start.date() + chrono::Duration::days(1)) {
        return t!("span-days", from = t!("span-date-time", date = date(start.date()), time = time(start.time())), to = t!("span-date-time", date = date(end.date()), time = time(end.time())));
    }
    if end <= start {
        return t!("span-at", date = date(start.date()), time = time(start.time()));
    }
    let (a, b) = (time(start.time()), time(end.time()));
    // "8:45–9:00 AM" when both are in the morning (or both after noon), else each says its own.
    let same_half = !clock_24 && (start.time() < chrono::NaiveTime::from_hms_opt(12, 0, 0).unwrap_or_default()) == (end.time() < chrono::NaiveTime::from_hms_opt(12, 0, 0).unwrap_or_default()) && end.date() == start.date();
    let range = if same_half {
        format!("{}–{b}", a.trim_end_matches(" AM").trim_end_matches(" PM"))
    } else if clock_24 {
        format!("{a}–{b}")
    } else {
        format!("{a} – {b}")
    };
    t!("span-at", date = date(start.date()), time = range)
}

/// What the web Calendar asks for, so its labels are these and not a copy.
pub fn json() -> serde_json::Value {
    serde_json::json!({
        "colors": COLORS.iter().map(|[r, g, b]| format!("#{r:02x}{g:02x}{b:02x}")).collect::<Vec<_>>(),
        "hour": HOUR,
        "views": VIEWS.iter().map(|v| serde_json::json!({"id": v.id, "label": v.label, "key": v.key})).collect::<Vec<_>>(),
        "repeats": REPEATS.iter().map(|r| serde_json::json!({"id": r.id, "label": r.label})).collect::<Vec<_>>(),
        "new_event": "New Event",
        "today": "Today",
        "save": "Save",
        "delete": "Delete",
        "change": "Change",
        "this_event": "This Event",
        "all_events": "All Events",
        "all_repeats": "All Repeats",
        "keep": "Keep It",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offered_repeats_round_trip_and_a_stranger_stays_custom() {
        assert_eq!(repeat_id(Some("FREQ=WEEKLY")), "weekly");
        assert_eq!(repeat_rule("weekly", None).as_deref(), Some("FREQ=WEEKLY"));
        assert_eq!(repeat_id(Some("FREQ=WEEKLY;INTERVAL=2")), "custom");
        assert_eq!(repeat_rule("custom", Some("FREQ=WEEKLY;INTERVAL=2")).as_deref(), Some("FREQ=WEEKLY;INTERVAL=2"));
        assert_eq!(repeat_id(None), "never");
    }

    #[test]
    fn repeat_rules_in_words() {
        let thu = chrono::NaiveDate::from_ymd_opt(2025, 12, 18).unwrap();
        let cases = [
            ("FREQ=WEEKLY;BYDAY=TH", "Weekly on Thursday"),
            ("FREQ=WEEKLY", "Weekly on Friday"),
            ("FREQ=WEEKLY;WKST=SU;INTERVAL=2;BYDAY=MO,WE", "Every 2 weeks on Monday and Wednesday"),
            ("FREQ=WEEKLY;BYDAY=MO,TU,WE,TH,FR", "Every weekday"),
            ("FREQ=DAILY", "Daily"),
            ("FREQ=DAILY;INTERVAL=3;COUNT=10", "Every 3 days, 10 times"),
            ("FREQ=MONTHLY;BYDAY=3TH", "Monthly on the third Thursday"),
            ("FREQ=MONTHLY;BYDAY=FR;BYSETPOS=-1", "Monthly on the last Friday"),
            ("FREQ=MONTHLY", "Monthly on the 18th"),
            ("FREQ=MONTHLY;BYMONTHDAY=-1", "Monthly on the last day"),
            ("FREQ=YEARLY", "Yearly on December 18"),
            ("FREQ=YEARLY;BYMONTH=11;BYDAY=4TH", "Yearly on the fourth Thursday of November"),
            ("FREQ=WEEKLY;BYDAY=TH;UNTIL=20270331T235959Z", "Weekly on Thursday, until Mar 31, 2027"),
            ("FREQ=HOURLY", "Repeats on a custom schedule"),
        ];
        // Google writes the last day as its end in the event's zone, in UTC.
        let ny = Some(chrono_tz::America::New_York);
        assert_eq!(repeat_words("FREQ=WEEKLY;BYDAY=TH;UNTIL=20270401T035959Z", thu, ny), "Weekly on Thursday, until Mar 31, 2027");
        for (rule, want) in cases {
            let start = if rule == "FREQ=WEEKLY" { thu + chrono::Duration::days(1) } else { thu };
            assert_eq!(repeat_words(rule, start, Some(chrono_tz::UTC)), want, "{rule}");
        }
    }

    #[test]
    fn spans_in_words() {
        let at = |d: u32, h: u32, m: u32| chrono::NaiveDate::from_ymd_opt(2025, 12, d).unwrap().and_hms_opt(h, m, 0).unwrap();
        assert_eq!(span_words(at(18, 8, 45), at(18, 9, 0), false, false, 2025), "Thu, Dec 18 · 8:45–9:00 AM");
        assert_eq!(span_words(at(18, 11, 30), at(18, 12, 30), false, false, 2025), "Thu, Dec 18 · 11:30 AM – 12:30 PM");
        assert_eq!(span_words(at(18, 8, 45), at(18, 9, 0), false, true, 2025), "Thu, Dec 18 · 08:45–09:00");
        assert_eq!(span_words(at(18, 0, 0), at(19, 0, 0), true, false, 2025), "Thu, Dec 18 · All day");
        assert_eq!(span_words(at(18, 0, 0), at(21, 0, 0), true, false, 2024), "Thu, Dec 18, 2025 – Sat, Dec 20, 2025");
        assert_eq!(span_words(at(18, 22, 0), at(19, 1, 0), false, false, 2025), "Thu, Dec 18, 10:00 PM – Fri, Dec 19, 1:00 AM");
        assert_eq!(span_words(at(18, 23, 0), at(19, 0, 0), false, false, 2025), "Thu, Dec 18 · 11:00 PM – 12:00 AM");
    }
}
