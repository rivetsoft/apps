//! `rivet-calendar mcp`: the Model Context Protocol over standard input and output, so an AI
//! assistant (a Rivet in its computer, or any other) can read the calendars and add and change
//! events without a window. JSON-RPC 2.0 messages, one per line, with `initialize`, `ping`,
//! `tools/list` and `tools/call`, as `rivetctl mcp` speaks it. Nothing but those messages goes to
//! standard output.
//!
//! It reads and writes the `.ics` folders through `rivet-cal`, as the window does, so what it
//! keeps of an event it doesn't change is kept, and a calendar on a server syncs the change on
//! its next sync. A calendar whose server keeps it from AI is left out; a subscription can be
//! read but not changed.

use std::io::{BufRead, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use chrono::{Duration, NaiveDate, NaiveDateTime};
use rivet_cal::{Calendar, Event, Store, When};
use serde_json::{Value, json};

/// The protocol versions this speaks, newest first.
const VERSIONS: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

const INSTRUCTIONS: &str = "Tools for Rivet Calendar: calendars of events, each kept as a folder of .ics files. Times are on this computer's clock, written as 2026-12-04T15:30; a whole-day event's days are written as 2026-12-04. Use list_events to see what's on and which calendars there are, then add_event and change_event. An event's uid names it for change_event.";

/// Days list_events covers unless asked, and at most.
const DAYS: i64 = 7;
const MAX_DAYS: i64 = 366;

/// Where the tools look: the folder the calendars are in, and today (None: the clock's).
pub struct Ctx {
    pub root: PathBuf,
    pub today: Option<NaiveDate>,
}

impl Ctx {
    fn today(&self) -> NaiveDate {
        self.today.unwrap_or_else(|| chrono::Local::now().date_naive())
    }
}

fn text<'a>(args: &'a Value, k: &str) -> Option<&'a str> {
    args.get(k).and_then(Value::as_str).filter(|s| !s.trim().is_empty())
}

/// A day or a time as an assistant writes it: 2026-12-04, or 2026-12-04T15:30 (a space for the
/// T and seconds are fine too).
enum At {
    Day(NaiveDate),
    Time(NaiveDateTime),
}

fn at(s: &str) -> Option<At> {
    let s = s.trim();
    if let Ok(d) = NaiveDate::parse_from_str(s, "%Y-%m-%d") {
        return Some(At::Day(d));
    }
    let s = s.replacen(' ', "T", 1);
    ["%Y-%m-%dT%H:%M:%S", "%Y-%m-%dT%H:%M"].iter().find_map(|f| NaiveDateTime::parse_from_str(&s, f).ok()).map(At::Time)
}

fn bad_time(k: &str, s: &str) -> Value {
    refused(format!("{k} {s:?} isn't a day or a time. Write it as 2026-12-04T15:30, or 2026-12-04 for a whole day."))
}

/// Calendars an assistant may see: all but the ones their server keeps from AI.
fn seen(store: &Store) -> impl Iterator<Item = (usize, &Calendar)> {
    store.calendars.iter().enumerate().filter(|(_, c)| !c.ai_off)
}

/// Whether a calendar can't be changed here: a subscription, or a folder that can't be written.
fn locked(c: &Calendar) -> bool {
    c.read_only || c.feed.is_some()
}

fn calendar_json(c: &Calendar) -> Value {
    json!({ "name": c.name, "read_only": locked(c) })
}

/// How an event's start and end are written back: days for a whole-day event, its last day
/// included, else times.
fn span(start: NaiveDateTime, end: NaiveDateTime, all_day: bool) -> (String, String) {
    if all_day {
        let last = if end.date() > start.date() { end.date() - Duration::days(1) } else { start.date() };
        (start.date().format("%Y-%m-%d").to_string(), last.format("%Y-%m-%d").to_string())
    } else {
        (start.format("%Y-%m-%dT%H:%M").to_string(), end.format("%Y-%m-%dT%H:%M").to_string())
    }
}

fn event_json(ev: &Event, calendar: &str) -> Value {
    let (start, end) = span(ev.start.local(), ev.end.local(), ev.all_day());
    json!({ "uid": ev.uid, "summary": ev.summary, "calendar": calendar, "start": start, "end": end, "all_day": ev.all_day(), "location": ev.location, "description": ev.description, "repeat": ev.rrule })
}

fn tools() -> Value {
    let time = |what: &str| json!({ "type": "string", "description": what });
    json!([
        {
            "name": "list_events",
            "title": "List events",
            "description": "The events from a day on, earliest first, a repeating event once for each time it happens, and the calendars there are.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "from": time("The first day, such as 2026-12-04; left out, today"),
                    "days": { "type": "integer", "minimum": 1, "maximum": MAX_DAYS, "default": DAYS },
                    "calendar": { "type": "string", "description": "Only this calendar, by its name" },
                },
                "additionalProperties": false,
            },
            "annotations": { "readOnlyHint": true, "openWorldHint": false },
        },
        {
            "name": "add_event",
            "title": "Add an event",
            "description": "Make an event. A start with a time lasts an hour unless it has an end; a start that's a day is a whole-day event, its end the last day it covers.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "summary": { "type": "string", "description": "What it is, as the calendar shows it" },
                    "start": time("2026-12-04T15:30, or 2026-12-04 for a whole day"),
                    "end": time("When it ends, in the same form as start"),
                    "calendar": { "type": "string", "description": "The calendar's name; left out, the first one that can be changed" },
                    "location": { "type": "string" },
                    "description": { "type": "string", "description": "Notes about it" },
                    "repeat": { "type": "string", "description": "An iCalendar rule for repeating it, such as FREQ=WEEKLY;BYDAY=MO" },
                },
                "required": ["summary", "start"],
                "additionalProperties": false,
            },
            "annotations": { "readOnlyHint": false, "destructiveHint": false, "idempotentHint": false, "openWorldHint": false },
        },
        {
            "name": "change_event",
            "title": "Change an event",
            "description": "Change what's given of an event, by its uid from list_events; the rest stays. A new start keeps its length unless an end is given. Changing a repeating event changes every time it happens.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "uid": { "type": "string" },
                    "summary": { "type": "string" },
                    "start": time("2026-12-04T15:30, or 2026-12-04 for a whole day"),
                    "end": time("In the same form as start"),
                    "calendar": { "type": "string", "description": "Another calendar to move it to, by its name" },
                    "location": { "type": "string" },
                    "description": { "type": "string" },
                    "repeat": { "type": "string", "description": "An iCalendar rule such as FREQ=WEEKLY, or empty to stop it repeating" },
                },
                "required": ["uid"],
                "additionalProperties": false,
            },
            "annotations": { "readOnlyHint": false, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false },
        },
    ])
}

/// A tool's answer: text for the assistant, the same as data, and whether it failed.
fn answer(text: String, data: Value, error: bool) -> Value {
    json!({ "content": [{ "type": "text", "text": text }], "structuredContent": data, "isError": error })
}

fn refused(text: String) -> Value {
    answer(text.clone(), json!({ "error": text }), true)
}

/// The calendar a call names, by its name, among those an assistant may see.
fn named(store: &Store, name: &str) -> Result<usize, Value> {
    seen(store).find(|(_, c)| c.name.eq_ignore_ascii_case(name.trim())).map(|(i, _)| i).ok_or_else(|| {
        let names: Vec<&str> = seen(store).map(|(_, c)| c.name.as_str()).collect();
        refused(format!("There's no calendar called {name}. The calendars are: {}.", if names.is_empty() { "none yet".to_string() } else { names.join(", ") }))
    })
}

fn list_events(ctx: &Ctx, args: &Value) -> Value {
    let from = match text(args, "from").map(at) {
        None => ctx.today(),
        Some(Some(At::Day(d))) => d,
        Some(Some(At::Time(t))) => t.date(),
        Some(None) => return bad_time("from", text(args, "from").unwrap_or("")),
    };
    let days = args.get("days").and_then(Value::as_i64).unwrap_or(DAYS).clamp(1, MAX_DAYS);
    let store = Store::open(&ctx.root);
    let only = match text(args, "calendar") {
        Some(name) => match named(&store, name) {
            Ok(i) => Some(i),
            Err(e) => return e,
        },
        None => None,
    };
    let hidden: Vec<String> = store.calendars.iter().enumerate().filter(|(i, c)| c.ai_off || only.is_some_and(|o| o != *i)).map(|(_, c)| c.id.clone()).collect();
    let mut lines = Vec::new();
    let mut events = Vec::new();
    for o in store.occurrences(from, from + Duration::days(days), &hidden) {
        let Some(ev) = store.event(&o) else { continue };
        let cal = &store.calendars[o.cal].name;
        let (start, end) = span(o.start, o.end, o.all_day);
        lines.push(if o.all_day { format!("{start} to {end}, all day  {}  ({cal})", ev.summary) } else { format!("{start} to {end}  {}  ({cal})", ev.summary) });
        events.push(json!({ "uid": ev.uid, "summary": ev.summary, "calendar": cal, "start": start, "end": end, "all_day": o.all_day, "location": ev.location, "repeats": o.repeats }));
    }
    let calendars: Vec<Value> = seen(&store).map(|(_, c)| calendar_json(c)).collect();
    let to = (from + Duration::days(days - 1)).format("%Y-%m-%d");
    let text = if calendars.is_empty() {
        "There are no calendars yet. add_event makes one.".to_string()
    } else if lines.is_empty() {
        format!("Nothing from {} to {to}.", from.format("%Y-%m-%d"))
    } else {
        lines.join("\n")
    };
    answer(text, json!({ "from": from.format("%Y-%m-%d").to_string(), "to": to.to_string(), "events": events, "calendars": calendars }), false)
}

/// An event's start and end from what a call gave: a day makes a whole-day event, whose end
/// is its last day; a time lasts an hour unless it has an end.
fn when(start: At, end: Option<At>) -> Result<(When, When), String> {
    match (start, end) {
        (At::Day(s), None) => Ok((When::Date(s), When::Date(s + Duration::days(1)))),
        (At::Day(s), Some(At::Day(e))) if e >= s => Ok((When::Date(s), When::Date(e + Duration::days(1)))),
        (At::Time(s), None) => Ok((When::from_local(s), When::from_local(s + Duration::hours(1)))),
        (At::Time(s), Some(At::Time(e))) if e >= s => Ok((When::from_local(s), When::from_local(e))),
        (At::Day(_), Some(At::Day(_))) | (At::Time(_), Some(At::Time(_))) => Err("It ends before it starts. Give a later end.".into()),
        _ => Err("start and end must both be days, or both be times.".into()),
    }
}

fn add_event(ctx: &Ctx, args: &Value) -> Value {
    let Some(summary) = text(args, "summary") else {
        return refused("add_event needs a summary and a start.".into());
    };
    let Some(start_text) = text(args, "start") else {
        return refused("add_event needs a summary and a start.".into());
    };
    let Some(start) = at(start_text) else { return bad_time("start", start_text) };
    let end = match text(args, "end") {
        Some(e) => match at(e) {
            Some(a) => Some(a),
            None => return bad_time("end", e),
        },
        None => None,
    };
    let (start, end) = match when(start, end) {
        Ok(w) => w,
        Err(e) => return refused(e),
    };
    let mut store = Store::open(&ctx.root);
    let ci = match text(args, "calendar") {
        Some(name) => match named(&store, name) {
            Ok(i) => i,
            Err(e) => return e,
        },
        None => match { seen(&store).find(|(_, c)| !locked(c)).map(|(i, _)| i) } {
            Some(i) => i,
            None => match store.create_calendar("Personal", crate::app::COLORS[0]) {
                Ok(dir) => match store.calendars.iter().position(|c| c.dir == dir) {
                    Some(i) => i,
                    None => return refused("The calendar couldn't be made.".into()),
                },
                Err(e) => return refused(format!("The calendar couldn't be made: {e}")),
            },
        },
    };
    let cal = &store.calendars[ci];
    if locked(cal) {
        return refused(format!("{} can't be changed here. Pick another calendar.", cal.name));
    }
    let (dir, name) = (cal.dir.clone(), cal.name.clone());
    let mut ev = Event::new(summary.trim(), start, end);
    ev.location = text(args, "location").unwrap_or("").trim().to_string();
    ev.description = text(args, "description").unwrap_or("").trim_end().to_string();
    ev.rrule = text(args, "repeat").map(|r| r.trim().to_string());
    match store.save(&dir, &ev) {
        Ok(()) => answer(format!("Added {} to {name}.", ev.summary), json!({ "event": event_json(&ev, &name) }), false),
        Err(e) => refused(format!("The event couldn't be saved: {e}")),
    }
}

fn change_event(ctx: &Ctx, args: &Value) -> Value {
    let Some(uid) = text(args, "uid") else {
        return refused("change_event needs the event's uid, from list_events.".into());
    };
    let mut store = Store::open(&ctx.root);
    let found = seen(&store).find_map(|(ci, c)| c.items.iter().flat_map(|i| i.events.iter()).find(|e| e.uid == uid.trim() && e.recurrence_id.is_none()).map(|e| (ci, e.clone())));
    let Some((ci, mut ev)) = found else {
        return refused(format!("There's no event with the uid {uid}. list_events gives each event's uid."));
    };
    if locked(&store.calendars[ci]) {
        return refused(format!("{} can't be changed here, so neither can its events.", store.calendars[ci].name));
    }
    let to = match text(args, "calendar") {
        Some(name) => match named(&store, name) {
            Ok(i) if locked(&store.calendars[i]) => return refused(format!("{} can't be changed here. Pick another calendar.", store.calendars[i].name)),
            Ok(i) => i,
            Err(e) => return e,
        },
        None => ci,
    };
    let start = match text(args, "start") {
        Some(s) => match at(s) {
            Some(a) => Some(a),
            None => return bad_time("start", s),
        },
        None => None,
    };
    let end = match text(args, "end") {
        Some(e) => match at(e) {
            Some(a) => Some(a),
            None => return bad_time("end", e),
        },
        None => None,
    };
    if start.is_some() || end.is_some() {
        let length = ev.end.local() - ev.start.local();
        let start = start.unwrap_or(if ev.all_day() { At::Day(ev.start.local().date()) } else { At::Time(ev.start.local()) });
        let end = end.or_else(|| match &start {
            At::Day(d) if ev.all_day() => Some(At::Day(*d + Duration::days((length.num_days() - 1).max(0)))),
            At::Time(t) if !ev.all_day() => Some(At::Time(*t + length)),
            _ => None,
        });
        match when(start, end) {
            Ok((s, e)) => (ev.start, ev.end) = (s, e),
            Err(e) => return refused(e),
        }
    }
    if let Some(s) = text(args, "summary") {
        ev.summary = s.trim().to_string();
    }
    if let Some(l) = args.get("location").and_then(Value::as_str) {
        ev.location = l.trim().to_string();
    }
    if let Some(d) = args.get("description").and_then(Value::as_str) {
        ev.description = d.trim_end().to_string();
    }
    if let Some(r) = args.get("repeat").and_then(Value::as_str) {
        ev.rrule = Some(r.trim().to_string()).filter(|r| !r.is_empty());
    }
    let (dir, name) = (store.calendars[to].dir.clone(), store.calendars[to].name.clone());
    match store.save(&dir, &ev) {
        Ok(()) => answer(format!("Changed {} in {name}.", ev.summary), json!({ "event": event_json(&ev, &name) }), false),
        Err(e) => refused(format!("The event couldn't be saved: {e}")),
    }
}

fn call(ctx: &Ctx, name: &str, args: &Value) -> Result<Value, (i64, String)> {
    Ok(match name {
        "list_events" => list_events(ctx, args),
        "add_event" => add_event(ctx, args),
        "change_event" => change_event(ctx, args),
        other => return Err((-32602, format!("There's no tool called {other}. tools/list has the tools."))),
    })
}

/// The answer to one message, or None for a notification.
pub fn handle(ctx: &Ctx, msg: &Value) -> Option<Value> {
    let id = msg.get("id").cloned();
    let method = msg.get("method").and_then(Value::as_str);
    let reply = |result: Result<Value, (i64, String)>| {
        let id = id.clone().unwrap_or(Value::Null);
        Some(match result {
            Ok(r) => json!({ "jsonrpc": "2.0", "id": id, "result": r }),
            Err((code, message)) => json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } }),
        })
    };
    let Some(method) = method else {
        // An answer to something this never asks, or not a request at all.
        return if msg.get("result").is_some() || msg.get("error").is_some() { None } else { reply(Err((-32600, "not a JSON-RPC request".into()))) };
    };
    // Notifications (initialized, cancelled…) get no answer.
    id.as_ref()?;
    let params = msg.get("params").cloned().unwrap_or(json!({}));
    reply(match method {
        "initialize" => {
            let asked = params.get("protocolVersion").and_then(Value::as_str).unwrap_or("");
            let version = VERSIONS.iter().find(|v| **v == asked).unwrap_or(&VERSIONS[0]);
            Ok(json!({
                "protocolVersion": version,
                "capabilities": { "tools": { "listChanged": false } },
                "serverInfo": { "name": "rivet-calendar", "title": "Rivet Calendar", "version": env!("CARGO_PKG_VERSION") },
                "instructions": INSTRUCTIONS,
            }))
        }
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({ "tools": tools() })),
        "tools/call" => {
            let name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or(json!({}));
            call(ctx, name, &args)
        }
        other => Err((-32601, format!("no method {other}"))),
    })
}

/// Answers messages from `input` on `output` until the input closes.
pub fn serve_on(ctx: &Ctx, input: impl BufRead, mut out: impl Write) {
    for line in input.lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<Value>(&line) {
            Ok(Value::Object(m)) => handle(ctx, &Value::Object(m)),
            Ok(_) => Some(json!({ "jsonrpc": "2.0", "id": null, "error": { "code": -32600, "message": "send one JSON-RPC message per line" } })),
            Err(e) => Some(json!({ "jsonrpc": "2.0", "id": null, "error": { "code": -32700, "message": format!("not JSON: {e}") } })),
        };
        if let Some(r) = reply
            && writeln!(out, "{r}").and_then(|()| out.flush()).is_err()
        {
            break;
        }
    }
}

pub fn serve() -> ExitCode {
    // Nothing here opens a window or saves Calendar's settings.
    crate::settings::NO_SAVE.store(true, std::sync::atomic::Ordering::Relaxed);
    let ctx = Ctx { root: crate::settings::Settings::load().root(), today: None };
    serve_on(&ctx, std::io::stdin().lock(), std::io::stdout().lock());
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: &str = "2026-12-03";

    /// Calendars on a day in December: Work with a daily meeting and a whole-day event, a
    /// subscription, and one its server keeps from AI.
    fn scratch(name: &str) -> (Ctx, PathBuf) {
        let root = std::env::temp_dir().join(format!("rivet-calendar-mcp-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let mut store = Store::open(&root);
        let work = store.create_calendar("Work", [1, 2, 3]).unwrap();
        let t = |s: &str| When::Floating(NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M").unwrap());
        let mut standup = Event::new("Standup", t("2026-12-03T09:00"), t("2026-12-03T09:15"));
        standup.uid = "standup".into();
        standup.rrule = Some("FREQ=DAILY;COUNT=3".into());
        store.save(&work, &standup).unwrap();
        let mut offsite = Event::new("Offsite", When::Date(NaiveDate::from_ymd_opt(2026, 12, 4).unwrap()), When::Date(NaiveDate::from_ymd_opt(2026, 12, 6).unwrap()));
        offsite.uid = "offsite".into();
        offsite.location = "Lake house".into();
        store.save(&work, &offsite).unwrap();
        let holidays = store.create_calendar("Holidays", [4, 5, 6]).unwrap();
        let mut day = Event::new("Bank holiday", When::Date(NaiveDate::from_ymd_opt(2026, 12, 5).unwrap()), When::Date(NaiveDate::from_ymd_opt(2026, 12, 6).unwrap()));
        day.uid = "holiday".into();
        store.save(&holidays, &day).unwrap();
        std::fs::write(holidays.join(".rivet-feed"), "url=https://example.org/holidays.ics\n").unwrap();
        let private = store.create_calendar("Private", [7, 8, 9]).unwrap();
        let mut secret = Event::new("Doctor", t("2026-12-03T11:00"), t("2026-12-03T12:00"));
        secret.uid = "doctor".into();
        store.save(&private, &secret).unwrap();
        std::fs::write(
            private.join(".rivet-caldav"),
            "account=a1
url=https://dav.example.org/private/
",
        )
        .unwrap();
        rivet_xdg::ai::mark(&private, true).unwrap();
        (Ctx { root: root.clone(), today: NaiveDate::parse_from_str(DAY, "%Y-%m-%d").ok() }, root)
    }

    fn call_ok(ctx: &Ctx, name: &str, args: Value) -> Value {
        let r = call(ctx, name, &args).unwrap();
        assert_eq!(r["isError"], false, "{name}: {}", r["content"][0]["text"]);
        r
    }

    fn call_err(ctx: &Ctx, name: &str, args: Value) -> String {
        let r = call(ctx, name, &args).unwrap();
        assert_eq!(r["isError"], true, "{name} should fail");
        r["content"][0]["text"].as_str().unwrap().to_string()
    }

    fn summaries(r: &Value) -> Vec<String> {
        r["structuredContent"]["events"].as_array().unwrap().iter().map(|e| format!("{} {}", e["start"].as_str().unwrap(), e["summary"].as_str().unwrap())).collect()
    }

    #[test]
    fn lists_events_and_calendars() {
        let (ctx, root) = scratch("list");
        let r = call_ok(&ctx, "list_events", json!({ "days": 3 }));
        assert_eq!(summaries(&r), ["2026-12-03T09:00 Standup", "2026-12-04 Offsite", "2026-12-04T09:00 Standup", "2026-12-05 Bank holiday", "2026-12-05T09:00 Standup"], "each time a repeating event happens, a long one once, and not the calendar kept from AI");
        assert_eq!(r["structuredContent"]["events"][1]["end"], "2026-12-05", "a whole-day event's end is its last day");
        assert_eq!(r["structuredContent"]["to"], "2026-12-05");
        assert_eq!(r["structuredContent"]["calendars"], json!([{ "name": "Holidays", "read_only": true }, { "name": "Work", "read_only": false }]));
        assert!(r["content"][0]["text"].as_str().unwrap().starts_with("2026-12-03T09:00 to 2026-12-03T09:15  Standup  (Work)\n2026-12-04 to 2026-12-05, all day  Offsite  (Work)"));
        let only = call_ok(&ctx, "list_events", json!({ "from": "2026-12-05", "days": 1, "calendar": "holidays" }));
        assert_eq!(summaries(&only), ["2026-12-05 Bank holiday"]);
        assert!(call_err(&ctx, "list_events", json!({ "calendar": "Private" })).contains("no calendar called Private. The calendars are: Holidays, Work."));
        assert!(call_err(&ctx, "list_events", json!({ "from": "tomorrow" })).contains("isn't a day or a time"));
        let none = Ctx { root: root.join("none"), today: ctx.today };
        assert_eq!(call_ok(&none, "list_events", json!({}))["content"][0]["text"], "There are no calendars yet. add_event makes one.");
        std::fs::remove_dir_all(root).ok();
    }

    #[test]
    fn adds_events() {
        let (ctx, root) = scratch("add");
        let r = call_ok(&ctx, "add_event", json!({ "summary": "Call Sam", "start": "2026-12-03 15:30", "location": "Phone" }));
        assert_eq!(r["content"][0]["text"], "Added Call Sam to Work.", "the first calendar that can be changed");
        assert_eq!((r["structuredContent"]["event"]["start"].clone(), r["structuredContent"]["event"]["end"].clone()), (json!("2026-12-03T15:30"), json!("2026-12-03T16:30")), "an hour unless it has an end");
        let trip = call_ok(&ctx, "add_event", json!({ "summary": "Trip", "start": "2026-12-10", "end": "2026-12-12", "calendar": "work", "repeat": "FREQ=YEARLY" }));
        assert_eq!((trip["structuredContent"]["event"]["all_day"].clone(), trip["structuredContent"]["event"]["end"].clone()), (json!(true), json!("2026-12-12")));
        let listed = call_ok(&ctx, "list_events", json!({ "from": "2026-12-03", "days": 10, "calendar": "Work" }));
        assert!(summaries(&listed).contains(&"2026-12-03T15:30 Call Sam".to_string()) && summaries(&listed).contains(&"2026-12-10 Trip".to_string()));
        assert!(call_err(&ctx, "add_event", json!({ "summary": "x", "start": "2026-12-03", "calendar": "Holidays" })).contains("can't be changed here"));
        assert!(call_err(&ctx, "add_event", json!({ "summary": "x", "start": "2026-12-03T10:00", "end": "2026-12-03T09:00" })).contains("ends before it starts"));
        assert!(call_err(&ctx, "add_event", json!({ "summary": "x", "start": "2026-12-03", "end": "2026-12-03T09:00" })).contains("both be days"));
        assert!(call_err(&ctx, "add_event", json!({ "start": "2026-12-03" })).contains("needs a summary"));
        let fresh = Ctx { root: root.join("fresh"), today: ctx.today };
        assert_eq!(call_ok(&fresh, "add_event", json!({ "summary": "First", "start": "2026-12-03" }))["content"][0]["text"], "Added First to Personal.", "with no calendars, one is made");
        std::fs::remove_dir_all(root).ok();
    }

    #[test]
    fn changes_events() {
        let (ctx, root) = scratch("change");
        let r = call_ok(&ctx, "change_event", json!({ "uid": "standup", "start": "2026-12-03T10:00", "summary": "Team standup" }));
        assert_eq!((r["structuredContent"]["event"]["start"].clone(), r["structuredContent"]["event"]["end"].clone()), (json!("2026-12-03T10:00"), json!("2026-12-03T10:15")), "a new start keeps its length");
        assert_eq!(r["structuredContent"]["event"]["repeat"], "FREQ=DAILY;COUNT=3", "and every time it happens moves");
        let listed = call_ok(&ctx, "list_events", json!({ "days": 3, "calendar": "Work" }));
        assert_eq!(summaries(&listed).iter().filter(|s| s.ends_with("T10:00 Team standup")).count(), 3);
        let r = call_ok(&ctx, "change_event", json!({ "uid": "offsite", "start": "2026-12-11" }));
        assert_eq!((r["structuredContent"]["event"]["start"].clone(), r["structuredContent"]["event"]["end"].clone()), (json!("2026-12-11"), json!("2026-12-12")));
        assert_eq!(r["structuredContent"]["event"]["location"], "Lake house", "what isn't given stays");
        let text = std::fs::read_dir(Store::open(&root).calendars.iter().find(|c| c.name == "Work").unwrap().dir.clone()).unwrap().flatten().map(|e| std::fs::read_to_string(e.path()).unwrap_or_default()).collect::<String>();
        assert!(text.contains("DTSTART;VALUE=DATE:20261211"));
        call_ok(&ctx, "change_event", json!({ "uid": "standup", "repeat": "" }));
        assert_eq!(summaries(&call_ok(&ctx, "list_events", json!({ "days": 3, "calendar": "Work" }))).iter().filter(|s| s.contains("standup")).count(), 1, "an empty repeat stops it repeating");
        assert!(call_err(&ctx, "change_event", json!({ "uid": "holiday", "summary": "x" })).contains("can't be changed here"));
        assert!(call_err(&ctx, "change_event", json!({ "uid": "offsite", "calendar": "Holidays" })).contains("can't be changed here"));
        assert!(call_err(&ctx, "change_event", json!({ "uid": "nope" })).contains("no event with the uid nope"));
        std::fs::remove_dir_all(root).ok();
    }

    #[test]
    fn speaks_mcp_on_stdio() {
        let (ctx, root) = scratch("stdio");
        let input = [
            json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "t", "version": "1" } } }),
            json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
            json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }),
            json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": { "name": "list_events", "arguments": {} } }),
            json!({ "jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": { "name": "add_event", "arguments": { "summary": "Lunch", "start": "2026-12-03T12:00" } } }),
            json!({ "jsonrpc": "2.0", "id": 5, "method": "tools/call", "params": { "name": "change_event", "arguments": { "uid": "offsite", "summary": "Retreat" } } }),
            json!({ "jsonrpc": "2.0", "id": 6, "method": "tools/call", "params": { "name": "delete_calendar", "arguments": {} } }),
            json!({ "jsonrpc": "2.0", "id": 7, "method": "resources/list" }),
            json!({ "jsonrpc": "2.0", "id": 8, "method": "ping" }),
        ];
        let text: String = input.iter().map(|m| format!("{m}\n")).collect::<String>() + "not json\n";
        let mut out = Vec::new();
        serve_on(&ctx, text.as_bytes(), &mut out);
        let replies: Vec<Value> = String::from_utf8(out).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        assert_eq!(replies.len(), 9, "the notification gets no reply");
        assert_eq!(replies[0]["result"]["protocolVersion"], "2025-06-18");
        assert_eq!(replies[0]["result"]["serverInfo"]["name"], "rivet-calendar");
        let names: Vec<&str> = replies[1]["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
        assert_eq!(names, ["list_events", "add_event", "change_event"]);
        for r in &replies[2..5] {
            assert_eq!(r["result"]["isError"], false, "{r}");
        }
        let after = summaries(&call_ok(&ctx, "list_events", json!({ "days": 2, "calendar": "Work" })));
        assert!(after.contains(&"2026-12-03T12:00 Lunch".to_string()) && after.contains(&"2026-12-04 Retreat".to_string()), "{after:?}");
        assert_eq!((replies[5]["id"].as_i64(), replies[5]["error"]["code"].as_i64()), (Some(6), Some(-32602)));
        assert_eq!((replies[6]["id"].as_i64(), replies[6]["error"]["code"].as_i64()), (Some(7), Some(-32601)));
        assert_eq!(replies[7]["result"], json!({}));
        assert_eq!(replies[8]["error"]["code"], -32700);
        std::fs::remove_dir_all(root).ok();
    }
}
