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

/// Whether dates and times are written the American way ("Mar 5, 2026", "2:05 PM"): when the
/// time locale is en_US. Other English ones (en_GB, en_AU), C, POSIX and none get "5 Mar 2026"
/// and a 24-hour clock; other languages write their own way whatever this says.
pub fn american() -> bool {
    static US: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *US.get_or_init(|| american_in(&|k| std::env::var(k).ok()))
}

/// The time locale is the first of `LC_ALL`, `LC_TIME` and `LANG` that's set, the order the C
/// library reads them in (`LC_ALL` overrides every category).
pub(crate) fn american_in(env: &dyn Fn(&str) -> Option<String>) -> bool {
    let locale = ["LC_ALL", "LC_TIME", "LANG"].iter().filter_map(|k| env(k)).find(|v| !v.is_empty()).unwrap_or_default();
    let tag = locale.split(['.', '@']).next().unwrap_or("").replace('-', "_");
    tag.eq_ignore_ascii_case("en_US")
}

fn us() -> u32 {
    u32::from(american())
}

/// The time of day: "2:05 PM" in American English, "14:05" elsewhere.
pub fn time(t: &DateTime<Local>) -> String {
    let (pm, hour12) = t.hour12();
    crate::t!("time", hour = format!("{:02}", t.hour()), hour12 = hour12.to_string(), minute = format!("{:02}", t.minute()), pm = u32::from(pm), us = us())
}

/// A day this week and its time: "Mon 2:05 PM", "Mon 14:05".
pub fn weekday_time(t: &DateTime<Local>) -> String {
    crate::t!("weekday-time", weekday = weekday_short(t), time = time(t))
}

/// A date: "Mar 5, 2026" in American English, "5 Mar 2026" in other English, "5. März 2026"
/// in German.
pub fn date(t: &DateTime<Local>) -> String {
    crate::t!("date", day = t.day().to_string(), month = month_short(t), year = t.year().to_string(), us = us())
}

/// A date in full: "Thursday, March 5, 2026", "Thursday, 5 March 2026".
pub fn date_long(t: &DateTime<Local>) -> String {
    crate::t!("date-long", weekday = weekday_long(t), day = t.day().to_string(), month = month_long(t), year = t.year().to_string(), us = us())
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

/// A month's name, for a date an app writes with a message of its own: short ("Mar") or in full
/// ("March"). `month` is 1 for January.
pub fn month_name(month: u32, long: bool) -> String {
    if long { crate::t!("month-long", month = month) } else { crate::t!("month-short", month = month) }
}

/// A day of the week's name, short ("Thu") or in full ("Thursday"). `day` is 1 for Monday.
pub fn weekday_name(day: u32, long: bool) -> String {
    if long { crate::t!("weekday-long", day = day) } else { crate::t!("weekday-short", day = day) }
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

    #[test]
    fn american_dates_follow_the_time_locale() {
        let us = |pairs: &'static [(&'static str, &'static str)]| american_in(&move |k| pairs.iter().find(|(n, _)| *n == k).map(|(_, v)| v.to_string()));
        assert!(us(&[("LANG", "en_US.UTF-8")]));
        assert!(!us(&[("LANG", "en_GB.UTF-8")]));
        assert!(!us(&[("LANG", "en_AU.UTF-8")]));
        assert!(!us(&[("LANG", "C.UTF-8")]));
        assert!(!us(&[("LANG", "POSIX")]));
        assert!(!us(&[]));
        // LC_TIME over LANG, and LC_ALL over both.
        assert!(!us(&[("LC_TIME", "en_GB.UTF-8"), ("LANG", "en_US.UTF-8")]));
        assert!(us(&[("LC_TIME", "en_US.UTF-8"), ("LANG", "de_DE.UTF-8")]));
        assert!(us(&[("LC_ALL", "en_US.UTF-8"), ("LC_TIME", "en_GB.UTF-8")]));
        assert!(!us(&[("LC_ALL", "C"), ("LC_TIME", "en_US.UTF-8")]));
        assert!(!us(&[("LC_TIME", ""), ("LANG", "en_IE.UTF-8")]));
    }
}
