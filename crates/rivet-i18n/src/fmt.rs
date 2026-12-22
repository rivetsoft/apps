//! Numbers, sizes and dates written the way the person's language writes them: "1.234,5" in
//! German, "1 234,5" in French, "5. März 2026". The separators are here; the words (month and
//! day names, size units) and the order of a date's parts are messages in this crate's own
//! catalog, so a translator changes them as they change any other words.

use chrono::{DateTime, Datelike, Local, Timelike};
use fluent_bundle::FluentValue;

use crate::lang;

/// The language's decimal mark and thousands separator, and the fewest digits before the mark
/// that get separators (Spanish writes 1234 but 12.345).
fn marks(l: &str) -> (char, char, usize) {
    match l {
        "de" | "pt-BR" => (',', '.', 4),
        "es" => (',', '.', 5),
        // French separates thousands with a space that never breaks a line.
        "fr" => (',', '\u{a0}', 4),
        _ => ('.', ',', 4),
    }
}

/// A whole number: "12,345" in English, "12.345" in German.
pub fn integer(n: i64) -> String {
    integer_in(lang(), n)
}

fn integer_in(l: &str, n: i64) -> String {
    let (_, sep, min) = marks(l);
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    if n < 0 {
        out.push('-');
    }
    if digits.len() < min {
        out.push_str(&digits);
        return out;
    }
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(sep);
        }
        out.push(c);
    }
    out
}

/// A number with this many decimal places: "1.5" in English, "1,5" in German.
pub fn decimal(v: f64, places: usize) -> String {
    decimal_in(lang(), v, places)
}

fn decimal_in(l: &str, v: f64, places: usize) -> String {
    let s = format!("{:.*}", places, v.abs());
    let (whole, frac) = s.split_once('.').unwrap_or((&s, ""));
    let mut out = integer_in(l, whole.parse::<i64>().unwrap_or(0));
    if v.is_sign_negative() && v != 0.0 {
        out.insert(0, '-');
    }
    if !frac.is_empty() {
        out.push(marks(l).0);
        out.push_str(frac);
    }
    out
}

/// A size in bytes as people read it, in powers of 1000 as file managers show them: "1 byte",
/// "512 bytes", "1.2 kB", "340.0 MB"; "1,2 ko" in French.
pub fn size(n: u64) -> String {
    if n < 1000 {
        return crate::t!("size-bytes", count = n);
    }
    let (mut v, mut i) = (n as f64 / 1000.0, 0);
    while v >= 999.95 && i < 4 {
        v /= 1000.0;
        i += 1;
    }
    let n = decimal(v, 1);
    match i {
        0 => crate::t!("size-kb", n = n),
        1 => crate::t!("size-mb", n = n),
        2 => crate::t!("size-gb", n = n),
        3 => crate::t!("size-tb", n = n),
        _ => crate::t!("size-pb", n = n),
    }
}

/// The time of day: "2:05 PM" in English, "14:05" in the others.
pub fn time(t: &DateTime<Local>) -> String {
    let (pm, hour12) = t.hour12();
    crate::t!("time", hour = format!("{:02}", t.hour()), hour12 = hour12.to_string(), minute = format!("{:02}", t.minute()), pm = u32::from(pm))
}

/// A day this week and its time: "Mon 2:05 PM".
pub fn weekday_time(t: &DateTime<Local>) -> String {
    crate::t!("weekday-time", weekday = weekday_short(t), time = time(t))
}

/// A date: "Mar 5, 2026"; "5. März 2026" in German.
pub fn date(t: &DateTime<Local>) -> String {
    crate::t!("date", day = t.day().to_string(), month = month_short(t), year = t.year().to_string())
}

/// A date in full: "Thursday, March 5, 2026".
pub fn date_long(t: &DateTime<Local>) -> String {
    crate::t!("date-long", weekday = weekday_long(t), day = t.day().to_string(), month = month_long(t), year = t.year().to_string())
}

/// A date in full and its time: "Thursday, March 5, 2026, 2:05 PM".
pub fn date_time_long(t: &DateTime<Local>) -> String {
    crate::t!("date-time", date = date_long(t), time = time(t))
}

fn weekday_short(t: &DateTime<Local>) -> String {
    crate::t!("weekday-short", day = t.weekday().number_from_monday())
}

fn weekday_long(t: &DateTime<Local>) -> String {
    crate::t!("weekday-long", day = t.weekday().number_from_monday())
}

fn month_short(t: &DateTime<Local>) -> String {
    crate::t!("month-short", month = t.month())
}

fn month_long(t: &DateTime<Local>) -> String {
    crate::t!("month-long", month = t.month())
}

/// How every catalog writes a number passed to a message: a whole number with the language's
/// thousands separator, a fraction with its decimal mark.
pub(crate) fn fluent_number<M>(v: &FluentValue, _: &M) -> Option<String> {
    let FluentValue::Number(n) = v else {
        return None;
    };
    let places = n.options.minimum_fraction_digits.unwrap_or(0);
    if n.value.fract() == 0.0 && places == 0 && n.value.abs() < 9.0e15 {
        return Some(integer(n.value as i64));
    }
    let shown = n.as_string();
    let places = shown.split_once('.').map(|(_, f)| f.len()).unwrap_or(places);
    Some(decimal(n.value, places))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_written_the_languages_way() {
        assert_eq!(integer_in("en", 1234567), "1,234,567");
        assert_eq!(integer_in("de", 1234567), "1.234.567");
        assert_eq!(integer_in("fr", 1234), "1\u{a0}234");
        assert_eq!(integer_in("es", 1234), "1234");
        assert_eq!(integer_in("es", 12345), "12.345");
        assert_eq!(integer_in("en", 999), "999");
        assert_eq!(integer_in("en", -1234), "-1,234");
        assert_eq!(decimal_in("de", 1234.56, 1), "1.234,6");
        assert_eq!(decimal_in("pt-BR", 0.5, 2), "0,50");
        assert_eq!(decimal_in("en", -2.26, 1), "-2.3");
    }
}
