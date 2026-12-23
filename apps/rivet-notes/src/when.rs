//! Dates as Notes writes them, in the person's language: its own messages, with the month and
//! weekday names from rivet-i18n (rivet_i18n::fmt). American English puts the month first.

use chrono::{Datelike, NaiveDate};
use rivet_i18n::fmt::{american, month_name, weekday_name};
use rivet_i18n::t;

fn us() -> u32 {
    u32::from(american())
}

/// "5 Mar", or "Mar 5" in American English.
pub fn day_month(d: NaiveDate) -> String {
    t!("date-day-month", day = d.day().to_string(), month = month_name(d.month(), false), us = us())
}

/// "5 Mar 2026", or "Mar 5, 2026" in American English.
pub fn day_month_year(d: NaiveDate) -> String {
    t!("date-day-month-year", day = d.day().to_string(), month = month_name(d.month(), false), year = d.year().to_string(), us = us())
}

/// "Thursday 5 March", or "Thursday, March 5" in American English.
pub fn weekday_day_month(d: NaiveDate) -> String {
    t!("date-weekday-day-month", weekday = weekday_name(d.weekday().number_from_monday(), true), day = d.day().to_string(), month = month_name(d.month(), true), us = us())
}

/// "Thursday 5 March 2026", or "Thursday, March 5, 2026" in American English.
pub fn full(d: NaiveDate) -> String {
    t!("date-full", weekday = weekday_name(d.weekday().number_from_monday(), true), day = d.day().to_string(), month = month_name(d.month(), true), year = d.year().to_string(), us = us())
}

/// "March 2026", over the date picker's days.
pub fn month_year(d: NaiveDate) -> String {
    t!("date-month-year", month = month_name(d.month(), true), year = d.year().to_string())
}

/// A date and its time: "5 Mar 2026, 14:05".
pub fn date_time(t: &chrono::DateTime<chrono::Local>) -> String {
    t!("date-time", date = day_month_year(t.date_naive()), time = rivet_i18n::fmt::time(t))
}

/// A day and its time, in this year: "5 Mar, 14:05".
pub fn day_time(t: &chrono::DateTime<chrono::Local>) -> String {
    t!("date-time", date = day_month(t.date_naive()), time = rivet_i18n::fmt::time(t))
}
