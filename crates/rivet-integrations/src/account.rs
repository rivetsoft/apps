//! Integrations through an account the person signed in to with Rivetsoft's own OAuth app
//! (`rivet-accounts`), for services with no MCP server of their own. The first is Google Calendar,
//! read only: the sign-in Rivet Calendar uses, or one Riveting makes asking only to read
//! calendars. The tools are served here, through Google's API, with the token fetched for each
//! call and never passed on.

use std::time::{SystemTime, UNIX_EPOCH};

use rivet_accounts::{Provider, Service};
use serde_json::{Value, json};

use crate::record::Integration;

/// The source of an account integration, in the integrations file.
pub const SOURCE: &str = "account";
/// Google Calendar's API.
const API: &str = "https://www.googleapis.com/calendar/v3";
/// The most events one call returns.
const EVENTS_MAX: u64 = 100;

/// A GET to Google's API with the account's token: the status and the body. `renew` asks for a
/// new token first, after one was turned down.
pub type Get = Box<dyn FnMut(&Integration, &str, bool) -> Result<(u16, String), String> + Send>;

/// The GET Riveting makes: the account's sign-in, a token from it, and curl.
pub fn get() -> Get {
    Box::new(|i: &Integration, url: &str, renew: bool| {
        let s = rivet_accounts::signins::list().into_iter().find(|s| s.id == i.account).filter(|s| s.covers(Service::Rivets)).ok_or_else(|| format!("{} isn't signed in. The person can sign in again in Riveting's Preferences, under Integrations.", i.name))?;
        if renew {
            rivet_accounts::signins::forget(&s, Service::Rivets);
        }
        let token = rivet_accounts::signins::access(&s, Service::Rivets)?;
        let login = rivet_accounts::http::Login { token, ..Default::default() };
        let r = rivet_accounts::http::request("GET", url, &login, &[("Accept", "application/json")], None)?;
        Ok((r.status, r.body))
    })
}

/// The address a sign-in id is for: `google:me@example.org` is me@example.org.
pub fn user(account: &str) -> &str {
    account.split_once(':').map_or(account, |(_, u)| u)
}

/// The provider a sign-in id is at.
pub fn provider(account: &str) -> Option<Provider> {
    Provider::from_key(account.split_once(':')?.0)
}

/// Google Calendar's tools. They only read.
pub fn tools() -> Vec<Value> {
    vec![
        json!({
            "name": "list_calendars",
            "description": "List the person's calendars: each one's id, name, time zone and whether it's their main one.",
            "inputSchema": {"type": "object", "properties": {}},
            "annotations": {"readOnlyHint": true}
        }),
        json!({
            "name": "list_events",
            "description": "List the events in a calendar between two times, repeating events as each time they happen, soonest first.",
            "inputSchema": {"type": "object", "properties": {
                "calendar": {"type": "string", "description": "A calendar's id from list_calendars. The person's main calendar when left out."},
                "from": {"type": "string", "description": "RFC 3339, like 2026-12-03T09:00:00-05:00, or a date. Now when left out."},
                "to": {"type": "string", "description": "RFC 3339 or a date. A week after from when left out."},
                "search": {"type": "string", "description": "Only events with these words in them."},
                "max": {"type": "integer", "description": "At most this many, up to 100. 50 when left out."}
            }},
            "annotations": {"readOnlyHint": true}
        }),
    ]
}

/// Runs one of [tools] for an integration: the text the Rivet reads, or what went wrong.
pub fn call(get: &mut Get, i: &Integration, tool: &str, args: &Value) -> Result<String, String> {
    let text = |k: &str| args.get(k).and_then(Value::as_str).unwrap_or("").trim().to_string();
    let url = match tool {
        "list_calendars" => format!("{API}/users/me/calendarList?maxResults=250"),
        "list_events" => {
            let now = unix_now();
            let from = time_arg(&text("from")).unwrap_or_else(|| rfc3339(now));
            let to = time_arg(&text("to")).unwrap_or_else(|| rfc3339(parse_rfc3339(&from).unwrap_or(now) + 7 * 86_400));
            let calendar = match text("calendar") {
                c if c.is_empty() => "primary".to_string(),
                c => c,
            };
            let max = args.get("max").and_then(Value::as_u64).unwrap_or(50).clamp(1, EVENTS_MAX);
            let mut url = format!("{API}/calendars/{}/events?singleEvents=true&orderBy=startTime&maxResults={max}&timeMin={}&timeMax={}", rivet_accounts::oauth::encode(&calendar), rivet_accounts::oauth::encode(&from), rivet_accounts::oauth::encode(&to));
            let search = text("search");
            if !search.is_empty() {
                url.push_str(&format!("&q={}", rivet_accounts::oauth::encode(&search)));
            }
            url
        }
        _ => return Err(format!("{} has no tool called {tool}.", i.name)),
    };
    let (mut status, mut body) = get(i, &url, false)?;
    if status == 401 {
        (status, body) = get(i, &url, true)?;
    }
    let v: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
    if !(200..300).contains(&status) {
        let why = v["error"]["message"].as_str().map(str::to_string).unwrap_or_else(|| format!("it answered {status}"));
        return Err(match status {
            401 | 403 => format!("Google turned down Riveting's sign-in for {} ({}). The person can sign in again in Riveting's Preferences, under Integrations.", user(&i.account), why.trim_end_matches('.')),
            404 => "There's no calendar with that id. list_calendars gives the ids.".into(),
            _ => format!("Google Calendar couldn't be read: {}.", why.trim_end_matches('.')),
        });
    }
    Ok(if tool == "list_calendars" { calendars(&v) } else { events(&v) })
}

fn calendars(v: &Value) -> String {
    let lines: Vec<String> = v["items"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|c| {
            let main = if c["primary"] == true { ", main" } else { "" };
            format!("{} (id {}, {}{main})", c["summaryOverride"].as_str().or(c["summary"].as_str()).unwrap_or("Untitled"), c["id"].as_str().unwrap_or(""), c["timeZone"].as_str().unwrap_or("no time zone"))
        })
        .collect();
    if lines.is_empty() { "No calendars.".into() } else { lines.join("\n") }
}

fn events(v: &Value) -> String {
    let when = |t: &Value| t["dateTime"].as_str().or(t["date"].as_str()).unwrap_or("").to_string();
    let lines: Vec<String> = v["items"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|e| e["status"] != "cancelled")
        .map(|e| {
            let mut line = format!("{} to {}: {}", when(&e["start"]), when(&e["end"]), e["summary"].as_str().unwrap_or("Busy"));
            if let Some(place) = e["location"].as_str().filter(|s| !s.is_empty()) {
                line.push_str(&format!(" at {place}"));
            }
            let people: Vec<&str> = e["attendees"].as_array().into_iter().flatten().filter_map(|a| a["displayName"].as_str().or(a["email"].as_str())).take(10).collect();
            if !people.is_empty() {
                line.push_str(&format!(" with {}", people.join(", ")));
            }
            if let Some(about) = e["description"].as_str().map(str::trim).filter(|s| !s.is_empty()) {
                let short: String = about.chars().take(300).collect();
                line.push_str(&format!("\n  {}", short.replace('\n', " ")));
            }
            line
        })
        .collect();
    let zone = v["timeZone"].as_str().map(|z| format!(" Times are in {z} unless they say otherwise.")).unwrap_or_default();
    if lines.is_empty() { format!("No events then.{zone}") } else { format!("{}\n{}", lines.join("\n"), zone.trim()) }
}

/// A time a Rivet gave: RFC 3339 as it is, or a date as its start in UTC.
fn time_arg(s: &str) -> Option<String> {
    if parse_rfc3339(s).is_some() {
        return Some(s.to_string());
    }
    let ok = s.len() == 10 && s.as_bytes()[4] == b'-' && s.as_bytes()[7] == b'-' && s.chars().filter(|c| c.is_ascii_digit()).count() == 8;
    ok.then(|| format!("{s}T00:00:00Z"))
}

fn unix_now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

/// Seconds since 1970 as RFC 3339 in UTC.
pub fn rfc3339(secs: i64) -> String {
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    let (y, m, d) = civil(days);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60)
}

/// RFC 3339 as seconds since 1970, or None when it isn't.
pub fn parse_rfc3339(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    if b.len() < 20 || b[4] != b'-' || b[7] != b'-' || !matches!(b[10], b'T' | b't') || b[13] != b':' || b[16] != b':' {
        return None;
    }
    let n = |r: std::ops::Range<usize>| s.get(r)?.parse::<i64>().ok();
    let (y, mo, d, h, mi, se) = (n(0..4)?, n(5..7)?, n(8..10)?, n(11..13)?, n(14..16)?, n(17..19)?);
    let mut rest = &s[19..];
    if let Some(frac) = rest.strip_prefix('.') {
        rest = frac.trim_start_matches(|c: char| c.is_ascii_digit());
    }
    let offset = match rest {
        "Z" | "z" => 0,
        o if o.len() == 6 && (o.starts_with('+') || o.starts_with('-')) && &o[3..4] == ":" => {
            let v = o[1..3].parse::<i64>().ok()? * 3600 + o[4..6].parse::<i64>().ok()? * 60;
            if o.starts_with('-') { -v } else { v }
        }
        _ => return None,
    };
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) || h > 23 || mi > 59 || se > 60 {
        return None;
    }
    Some(days_from_civil(y, mo, d) * 86_400 + h * 3600 + mi * 60 + se - offset)
}

/// Days since 1970 as a year, month and day (Howard Hinnant's algorithm).
fn civil(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    fn calendar() -> Integration {
        Integration { id: "google-calendar".into(), name: "Google Calendar".into(), source: SOURCE.into(), account: "google:me@example.org".into(), ..Default::default() }
    }

    #[test]
    fn times_go_both_ways() {
        assert_eq!(rfc3339(0), "1970-01-01T00:00:00Z");
        assert_eq!(parse_rfc3339("2026-12-03T09:30:00-05:00"), Some(parse_rfc3339("2026-12-03T14:30:00Z").unwrap()));
        assert_eq!(rfc3339(parse_rfc3339("2024-02-29T23:59:59.5Z").unwrap()), "2024-02-29T23:59:59Z");
        assert_eq!(parse_rfc3339("next tuesday"), None);
        assert_eq!(time_arg("2026-12-03").as_deref(), Some("2026-12-03T00:00:00Z"));
        assert_eq!(time_arg("12/03/2026"), None);
    }

    #[test]
    fn events_are_read_and_a_turned_down_token_is_renewed_once() {
        let seen: Arc<Mutex<Vec<(String, bool)>>> = Arc::default();
        let log = seen.clone();
        let mut get: Get = Box::new(move |_: &Integration, url: &str, renew: bool| {
            log.lock().unwrap().push((url.to_string(), renew));
            if !renew {
                return Ok((401, String::new()));
            }
            Ok((
                200,
                json!({"timeZone": "America/New_York", "items": [
                    {"summary": "Standup", "start": {"dateTime": "2026-12-03T09:00:00-05:00"}, "end": {"dateTime": "2026-12-03T09:15:00-05:00"}, "attendees": [{"email": "ada@example.org"}, {"displayName": "Sam"}]},
                    {"summary": "Gone", "status": "cancelled", "start": {"date": "2026-12-04"}, "end": {"date": "2026-12-05"}},
                    {"summary": "Dinner", "location": "Lilia", "start": {"dateTime": "2026-12-05T19:00:00-05:00"}, "end": {"dateTime": "2026-12-05T21:00:00-05:00"}, "description": "Table for eight.\nSet menu."}
                ]})
                .to_string(),
            ))
        });
        let out = call(&mut get, &calendar(), "list_events", &json!({"from": "2026-12-03", "search": "a b"})).unwrap();
        assert_eq!(out, "2026-12-03T09:00:00-05:00 to 2026-12-03T09:15:00-05:00: Standup with ada@example.org, Sam\n2026-12-05T19:00:00-05:00 to 2026-12-05T21:00:00-05:00: Dinner at Lilia\n  Table for eight. Set menu.\nTimes are in America/New_York unless they say otherwise.");
        let seen = seen.lock().unwrap();
        assert_eq!(seen.iter().map(|s| s.1).collect::<Vec<_>>(), [false, true]);
        assert!(seen[0].0.starts_with("https://www.googleapis.com/calendar/v3/calendars/primary/events?singleEvents=true&orderBy=startTime&maxResults=50&timeMin=2026-12-03T00%3A00%3A00Z&timeMax=2026-12-10T00%3A00%3A00Z&q=a%20b"), "{}", seen[0].0);
    }

    #[test]
    fn calendars_and_what_went_wrong() {
        let mut get: Get = Box::new(|_: &Integration, url: &str, _| {
            if url.contains("calendarList") {
                return Ok((200, json!({"items": [{"id": "me@example.org", "summary": "Me", "primary": true, "timeZone": "Europe/Paris"}, {"id": "x@group.calendar.google.com", "summary": "Team", "summaryOverride": "Work", "timeZone": "UTC"}]}).to_string()));
            }
            Ok((403, json!({"error": {"message": "Insufficient Permission."}}).to_string()))
        });
        assert_eq!(call(&mut get, &calendar(), "list_calendars", &json!({})).unwrap(), "Me (id me@example.org, Europe/Paris, main)\nWork (id x@group.calendar.google.com, UTC)");
        let e = call(&mut get, &calendar(), "list_events", &json!({})).unwrap_err();
        assert!(e.starts_with("Google turned down Riveting's sign-in for me@example.org (Insufficient Permission)"), "{e}");
        assert!(call(&mut get, &calendar(), "create_event", &json!({})).unwrap_err().contains("no tool called create_event"));
        assert!(tools().iter().all(|t| t["annotations"]["readOnlyHint"] == true), "every tool only reads");
        assert_eq!((user("google:me@example.org"), provider("google:me@example.org")), ("me@example.org", Some(Provider::Google)));
    }
}
