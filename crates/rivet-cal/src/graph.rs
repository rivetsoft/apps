//! Microsoft calendars (Outlook.com, Microsoft 365), through Microsoft Graph, which has no
//! CalDAV. Each event is turned into an `.ics` file and back, so a Microsoft calendar is a folder
//! like any other, kept in `.rivet-caldav` and synced by the same rules: what changed there comes
//! down, what changed here goes up, and when both changed, Microsoft's version is kept.
//!
//! Graph's events aren't iCalendar: Rivet keeps what it shows (title, times, place, notes,
//! whether it repeats and how, the organizer and attendees with their answers, and the online
//! meeting as `CONFERENCE`) and leaves the rest (reminders, categories) as it is in Microsoft.
//! Only what it edits goes back up. A repeating event's changed and deleted occurrences are read from the event's
//! occurrences over the months around today. An answer to an invitation goes back as Graph's
//! accept, tentatively accept or decline, which tells the organizer.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use chrono::{DateTime, Datelike, Local, Months, NaiveDate, NaiveDateTime, TimeZone, Utc};
use serde_json::{Value, json};

use crate::caldav::{Link, Login, Remote, Synced, base, copy_named, drop_base, hash, keep_base, request};
use crate::event::{Event, When};
use crate::ics::Prop;
use crate::oauth::encode;

const GRAPH: &str = "https://graph.microsoft.com/v1.0";
/// An event's occurrences as read to find its changed and deleted ones.
const INSTANCE: &str = "id,changeKey,seriesMasterId,type,subject,start,end,isAllDay,originalStart,location,bodyPreview,isCancelled,showAs,organizer,attendees,onlineMeeting,onlineMeetingProvider,isReminderOn,reminderMinutesBeforeStart,responseStatus";
const EVENT: &str = "id,changeKey,iCalUId,subject,body,location,start,end,isAllDay,recurrence,type,isCancelled,showAs,organizer,attendees,onlineMeeting,onlineMeetingProvider,isReminderOn,reminderMinutesBeforeStart,responseStatus";

/// The zone times are asked for and sent in: this computer's.
fn zone() -> String {
    crate::event::local_zone_name().unwrap_or_else(|| "UTC".into())
}

/// A request to Graph, with a JSON answer. A missing thing is `404` and `Null`, for the caller.
fn call(method: &str, url: &str, login: &Login, body: Option<&Value>) -> Result<(u16, Value), String> {
    let prefer = format!("outlook.timezone=\"{}\", outlook.body-content-type=\"text\"", zone());
    let text = body.map(Value::to_string);
    let mut headers = vec![("Accept", "application/json"), ("Prefer", prefer.as_str())];
    if body.is_some() {
        headers.push(("Content-Type", "application/json"));
    }
    let r = request(method, url, login, &headers, text.as_deref())?;
    let v: Value = serde_json::from_str(&r.body).unwrap_or(Value::Null);
    match r.status {
        200..=299 => Ok((r.status, v)),
        404 | 410 => Ok((404, Value::Null)),
        401 => Err(rivet_i18n::t!("microsoft-sign-in-refused").into()),
        403 => Err(rivet_i18n::t!("microsoft-forbidden").into()),
        0 => Err(rivet_i18n::t!("microsoft-silent").into()),
        s => Err(match v["error"]["message"].as_str() {
            Some(m) => rivet_i18n::t!("microsoft-answered", status = s.to_string(), message = m),
            None => rivet_i18n::t!("microsoft-answered-plain", status = s.to_string()),
        }),
    }
}

/// Every page of a list.
fn all(url: &str, login: &Login) -> Result<Vec<Value>, String> {
    let mut out = Vec::new();
    let mut next = url.to_string();
    loop {
        let (status, v) = call("GET", &next, login, None)?;
        if status == 404 {
            return Err(rivet_i18n::t!("microsoft-no-calendar").into());
        }
        // An answer cut short or not JSON would read as every event deleted there.
        let Some(page) = v["value"].as_array() else {
            return Err(rivet_i18n::t!("microsoft-silent").into());
        };
        out.extend(page.iter().cloned());
        match v["@odata.nextLink"].as_str() {
            Some(n) => next = n.to_string(),
            None => return Ok(out),
        }
    }
}

/// The account's address and its calendars.
pub fn calendars(login: &Login) -> Result<(String, Vec<Remote>), String> {
    let (_, me) = call("GET", &format!("{GRAPH}/me?$select=mail,userPrincipalName"), login, None)?;
    let user = me["mail"].as_str().or(me["userPrincipalName"].as_str()).unwrap_or("").to_string();
    let mut out = Vec::new();
    for c in all(&format!("{GRAPH}/me/calendars?$select=id,name,hexColor,canEdit&$top=100"), login)? {
        let Some(id) = c["id"].as_str() else { continue };
        out.push(Remote {
            url: format!("{GRAPH}/me/calendars/{}", encode(id)),
            name: c["name"].as_str().unwrap_or("Calendar").to_string(),
            color: c["hexColor"].as_str().and_then(crate::store::parse_color),
            read_only: c["canEdit"].as_bool() == Some(false),
            ai: None,
        });
    }
    if out.is_empty() {
        return Err(rivet_i18n::t!("microsoft-no-calendars").into());
    }
    Ok((user, out))
}

/// The months a repeating event's occurrences are read over: from two months back to over a
/// year ahead, moving a month at a time (so the record of them changes once a month, not daily).
fn window() -> (NaiveDate, NaiveDate) {
    let today = Local::now().date_naive();
    let first = today.with_day(1).unwrap_or(today);
    (first.checked_sub_months(Months::new(2)).unwrap_or(first), first.checked_add_months(Months::new(14)).unwrap_or(first))
}

fn span_query() -> String {
    let (a, b) = window();
    format!("startDateTime={a}T00:00:00&endDateTime={b}T00:00:00")
}

/// A repeating event's occurrences in the window.
fn instances_of(id: &str, login: &Login) -> Result<Vec<Value>, String> {
    all(&format!("{GRAPH}/me/events/{}/instances?{}&$select={INSTANCE}&$top=500", encode(id), span_query()), login)
}

/// What a sync compares to see whether an event changed there: its change key, and for a
/// repeating one each occurrence's too (changing one occurrence doesn't change the series').
fn version(change_key: &str, instances: &[Value]) -> String {
    if instances.is_empty() {
        return change_key.to_string();
    }
    let mut keys: Vec<String> = instances.iter().map(|i| format!("{}:{}", i["id"].as_str().unwrap_or(""), i["changeKey"].as_str().unwrap_or(""))).collect();
    keys.sort();
    format!("{change_key}+{}", hash(&keys.join(",")))
}

/// A Graph time (`{"dateTime": "2026-11-24T09:00:00.0000000", "timeZone": "…"}`) on this
/// computer's clock. Times are asked for in this computer's zone; one in another is moved to it.
fn time_of(v: &Value) -> Option<NaiveDateTime> {
    let text = v["dateTime"].as_str()?;
    let t = NaiveDateTime::parse_from_str(text.get(..19)?, "%Y-%m-%dT%H:%M:%S").ok()?;
    let tz = v["timeZone"].as_str().unwrap_or("");
    if tz.eq_ignore_ascii_case("UTC") || tz.eq_ignore_ascii_case("tzone://Microsoft/Utc") {
        return Some(t.and_utc().with_timezone(&Local).naive_local());
    }
    match crate::event::zone(tz) {
        Some(z) if Some(tz.to_string()) != crate::event::local_zone_name() => Some(z.from_local_datetime(&t).earliest()?.with_timezone(&Local).naive_local()),
        _ => Some(t),
    }
}

/// An occurrence's start before it was changed (`originalStart`, in UTC).
fn original_of(i: &Value, all_day: bool) -> Option<When> {
    let text = i["originalStart"].as_str()?;
    let utc = DateTime::parse_from_rfc3339(text).ok()?.with_timezone(&Utc);
    Some(if all_day { When::Date(utc.with_timezone(&Local).date_naive()) } else { When::Utc(utc) })
}

/// An event from Graph's JSON: a series, a single one, or one changed occurrence (`original`).
fn event_of(v: &Value, original: Option<When>, me: &str) -> Option<Event> {
    let all_day = v["isAllDay"].as_bool() == Some(true);
    let (s, e) = (time_of(&v["start"])?, time_of(&v["end"])?);
    let (start, end) = if all_day { (When::Date(s.date()), When::Date(e.date().max(s.date() + chrono::Duration::days(1)))) } else { (When::from_local(s), When::from_local(e)) };
    let mut ev = Event::new(v["subject"].as_str().unwrap_or(""), start, end);
    ev.uid = v["iCalUId"].as_str().or(v["id"].as_str()).unwrap_or("").to_string();
    ev.location = v["location"]["displayName"].as_str().unwrap_or("").to_string();
    ev.description = v["body"]["content"].as_str().or(v["bodyPreview"].as_str()).unwrap_or("").trim().to_string();
    ev.status = if v["isCancelled"].as_bool() == Some(true) {
        "CANCELLED".into()
    } else if v["showAs"].as_str() == Some("tentative") {
        "TENTATIVE".into()
    } else {
        String::new()
    };
    ev.recurrence_id = original;
    people_of(v, &mut ev, me);
    meeting_of(v, &mut ev);
    if v["isReminderOn"].as_bool() == Some(true) {
        let minutes = v["reminderMinutesBeforeStart"].as_i64().unwrap_or(15);
        crate::alarm::set_reminder(&mut ev, Some(chrono::Duration::minutes(minutes)));
    }
    Some(ev)
}

/// Graph's organizer and attendees as `ORGANIZER` and `ATTENDEE`, with their answers.
fn people_of(v: &Value, ev: &mut Event, me: &str) {
    let person = |name: &str, p: &Value| -> Option<Prop> {
        let email = p["emailAddress"]["address"].as_str().unwrap_or("").trim();
        if email.is_empty() {
            return None;
        }
        let mut prop = Prop::new(name, format!("mailto:{email}"));
        if let Some(n) = p["emailAddress"]["name"].as_str().map(str::trim).filter(|n| !n.is_empty() && !n.eq_ignore_ascii_case(email)) {
            prop = prop.with_param("CN", n);
        }
        Some(prop)
    };
    if let Some(o) = person("ORGANIZER", &v["organizer"]) {
        ev.comp.set(o);
    }
    let Some(list) = v["attendees"].as_array() else { return };
    ev.comp.props.retain(|p| p.name != "ATTENDEE");
    for a in list {
        let Some(mut prop) = person("ATTENDEE", a) else { continue };
        // Your own answer is the event's; the list may not have caught up with it.
        let mine = !me.is_empty() && a["emailAddress"]["address"].as_str().is_some_and(|e| e.trim().eq_ignore_ascii_case(me.trim()));
        let status = if mine && v["responseStatus"]["response"].is_string() { &v["responseStatus"]["response"] } else { &a["status"]["response"] };
        let answer = match status.as_str().unwrap_or("") {
            "accepted" | "organizer" => "ACCEPTED",
            "declined" => "DECLINED",
            "tentativelyAccepted" => "TENTATIVE",
            _ => "NEEDS-ACTION",
        };
        prop = prop.with_param("PARTSTAT", answer);
        match a["type"].as_str() {
            Some("optional") => prop = prop.with_param("ROLE", "OPT-PARTICIPANT"),
            Some("resource") => prop = prop.with_param("CUTYPE", "RESOURCE"),
            _ => prop = prop.with_param("ROLE", "REQ-PARTICIPANT"),
        }
        ev.comp.props.push(prop);
    }
}

/// Graph's online meeting as `CONFERENCE`: its link, and its phone numbers with the conference
/// ID to dial after them.
fn meeting_of(v: &Value, ev: &mut Event) {
    let m = &v["onlineMeeting"];
    let Some(url) = m["joinUrl"].as_str().filter(|u| u.starts_with("https://")) else { return };
    let label = match v["onlineMeetingProvider"].as_str() {
        Some("teamsForBusiness") => "Microsoft Teams",
        Some("skypeForBusiness") => "Skype for Business",
        Some("skypeForConsumer") => "Skype",
        _ => "Online meeting",
    };
    ev.comp.props.retain(|p| p.name != "CONFERENCE");
    ev.comp.props.push(Prop::new("CONFERENCE", url).with_param("VALUE", "URI").with_param("FEATURE", "AUDIO,VIDEO").with_param("LABEL", label));
    let id: String = m["conferenceId"].as_str().unwrap_or("").chars().filter(char::is_ascii_digit).collect();
    let numbers = m["phones"].as_array().into_iter().flatten().filter_map(|p| p["number"].as_str()).chain(m["tollNumber"].as_str());
    let mut seen: Vec<String> = Vec::new();
    for n in numbers {
        let digits: String = n.chars().filter(|c| c.is_ascii_digit() || *c == '+').collect();
        if digits.len() < 8 || seen.contains(&digits) || seen.len() >= 3 {
            continue;
        }
        let uri = if id.is_empty() { format!("tel:{digits}") } else { format!("tel:{digits},,{id}#") };
        ev.comp.props.push(Prop::new("CONFERENCE", uri).with_param("VALUE", "URI").with_param("FEATURE", "PHONE"));
        seen.push(digits);
    }
}

const DAYS: [(&str, &str); 7] = [("MO", "monday"), ("TU", "tuesday"), ("WE", "wednesday"), ("TH", "thursday"), ("FR", "friday"), ("SA", "saturday"), ("SU", "sunday")];
const INDEX: [(i32, &str); 5] = [(1, "first"), (2, "second"), (3, "third"), (4, "fourth"), (-1, "last")];

/// Graph's `recurrence` as an `RRULE`.
fn rrule_of(r: &Value, start: &When) -> Option<String> {
    let p = &r["pattern"];
    let code = |d: &Value| DAYS.iter().find(|(_, n)| Some(*n) == d.as_str()).map(|(c, _)| *c);
    let days: Vec<&str> = p["daysOfWeek"].as_array().into_iter().flatten().filter_map(code).collect();
    let index = INDEX.iter().find(|(_, n)| Some(*n) == p["index"].as_str()).map(|(i, _)| *i).unwrap_or(1);
    let relative = |parts: &mut Vec<String>| {
        if days.len() == 1 {
            parts.push(format!("BYDAY={index}{}", days[0]));
        } else {
            parts.push(format!("BYDAY={};BYSETPOS={index}", days.join(",")));
        }
    };
    let mut parts: Vec<String> = Vec::new();
    match p["type"].as_str()? {
        "daily" => parts.push("FREQ=DAILY".into()),
        "weekly" => {
            parts.push("FREQ=WEEKLY".into());
            if !days.is_empty() {
                parts.push(format!("BYDAY={}", days.join(",")));
            }
            if let Some(w) = code(&p["firstDayOfWeek"]) {
                parts.push(format!("WKST={w}"));
            }
        }
        "absoluteMonthly" => parts.push(format!("FREQ=MONTHLY;BYMONTHDAY={}", p["dayOfMonth"].as_u64()?)),
        "relativeMonthly" => {
            parts.push("FREQ=MONTHLY".into());
            relative(&mut parts);
        }
        "absoluteYearly" => parts.push(format!("FREQ=YEARLY;BYMONTH={};BYMONTHDAY={}", p["month"].as_u64()?, p["dayOfMonth"].as_u64()?)),
        "relativeYearly" => {
            parts.push(format!("FREQ=YEARLY;BYMONTH={}", p["month"].as_u64()?));
            relative(&mut parts);
        }
        _ => return None,
    }
    let interval = p["interval"].as_u64().unwrap_or(1);
    if interval > 1 {
        parts.push(format!("INTERVAL={interval}"));
    }
    let range = &r["range"];
    match range["type"].as_str() {
        Some("numbered") => parts.push(format!("COUNT={}", range["numberOfOccurrences"].as_u64().unwrap_or(1).max(1))),
        Some("endDate") => {
            let end = NaiveDate::parse_from_str(range["endDate"].as_str()?, "%Y-%m-%d").ok()?;
            // Through the end of that day: a date for a whole-day event, else that moment in UTC.
            if start.is_date() {
                parts.push(format!("UNTIL={}", end.format("%Y%m%d")));
            } else {
                let last = Local.from_local_datetime(&end.and_hms_opt(23, 59, 59)?).earliest()?.with_timezone(&Utc);
                parts.push(format!("UNTIL={}", last.format("%Y%m%dT%H%M%SZ")));
            }
        }
        _ => {}
    }
    Some(parts.join(";"))
}

/// An `RRULE` as Graph's `recurrence`, or why Outlook can't repeat an event that way.
fn recurrence_of(rule: &str, start: &When) -> Result<Value, String> {
    let no = || rivet_i18n::t!("outlook-cant-repeat").to_string();
    let mut m: HashMap<String, String> = HashMap::new();
    for part in rule.trim().trim_start_matches("RRULE:").split(';') {
        if let Some((k, v)) = part.split_once('=') {
            m.insert(k.trim().to_ascii_uppercase(), v.trim().to_ascii_uppercase());
        }
    }
    let first = start.local().date();
    let name = |code: &str| DAYS.iter().find(|(c, _)| *c == code).map(|(_, n)| *n);
    // BYDAY's days, and the ordinal in front of them if there is one (`2TU`, `-1FR`).
    let mut ordinal: Option<i32> = m.get("BYSETPOS").and_then(|p| p.parse().ok());
    let mut days: Vec<&str> = Vec::new();
    for d in m.get("BYDAY").map(|s| s.split(',').collect::<Vec<_>>()).unwrap_or_default() {
        let at = d.len().saturating_sub(2);
        if at > 0 {
            ordinal = Some(d[..at].parse().map_err(|_| no())?);
        }
        days.push(name(&d[at..]).ok_or_else(no)?);
    }
    let index = |o: i32| INDEX.iter().find(|(i, _)| *i == o).map(|(_, n)| *n).ok_or_else(no);
    let one = |k: &str, default: u32| -> Result<u32, String> {
        match m.get(k) {
            Some(v) if v.contains(',') => Err(no()),
            Some(v) => v.parse().map_err(|_| no()),
            None => Ok(default),
        }
    };
    let weekday = name(&first.weekday().to_string().to_ascii_uppercase()[..2]).unwrap_or("monday");
    let interval: u32 = m.get("INTERVAL").and_then(|v| v.parse().ok()).unwrap_or(1).max(1);
    let pattern = match m.get("FREQ").map(String::as_str) {
        Some("DAILY") if days.is_empty() => json!({ "type": "daily", "interval": interval }),
        Some("DAILY") | Some("WEEKLY") => {
            let wkst = m.get("WKST").and_then(|w| name(w)).unwrap_or("monday");
            let days = if days.is_empty() { vec![weekday] } else { days };
            json!({ "type": "weekly", "interval": interval, "daysOfWeek": days, "firstDayOfWeek": wkst })
        }
        Some("MONTHLY") => match ordinal {
            Some(o) if !days.is_empty() => json!({ "type": "relativeMonthly", "interval": interval, "daysOfWeek": days, "index": index(o)? }),
            _ => json!({ "type": "absoluteMonthly", "interval": interval, "dayOfMonth": one("BYMONTHDAY", first.day())? }),
        },
        Some("YEARLY") => {
            let month = one("BYMONTH", first.month())?;
            match ordinal {
                Some(o) if !days.is_empty() => json!({ "type": "relativeYearly", "interval": interval, "month": month, "daysOfWeek": days, "index": index(o)? }),
                _ => json!({ "type": "absoluteYearly", "interval": interval, "month": month, "dayOfMonth": one("BYMONTHDAY", first.day())? }),
            }
        }
        _ => return Err(no()),
    };
    let mut range = json!({ "type": "noEnd", "startDate": first.to_string(), "recurrenceTimeZone": zone() });
    if let Some(c) = m.get("COUNT") {
        range["type"] = "numbered".into();
        range["numberOfOccurrences"] = c.parse::<u32>().map_err(|_| no())?.into();
    } else if let Some(u) = m.get("UNTIL") {
        let last = match When::parse(u, None).ok_or_else(no)? {
            When::Date(d) => d,
            w => w.local().date(),
        };
        range["type"] = "endDate".into();
        range["endDate"] = last.to_string().into();
    }
    Ok(json!({ "pattern": pattern, "range": range }))
}

/// A time as Graph takes it: in its own zone when that's one Graph knows by name, else on this
/// computer's clock.
fn when_json(w: &When) -> Value {
    let t = |t: NaiveDateTime| t.format("%Y-%m-%dT%H:%M:%S").to_string();
    match w {
        When::Date(d) => json!({ "dateTime": t(d.and_time(chrono::NaiveTime::MIN)), "timeZone": zone() }),
        When::Utc(u) => json!({ "dateTime": t(u.naive_utc()), "timeZone": "UTC" }),
        When::Zoned(at, z) if crate::event::zone(z).is_some() => json!({ "dateTime": t(*at), "timeZone": z }),
        w => json!({ "dateTime": t(w.local()), "timeZone": zone() }),
    }
}

/// What Rivet sends for an event: what it shows and edits, and nothing else.
fn body_of(ev: &Event) -> Value {
    let mut body = json!({
        "subject": ev.summary,
        "body": { "contentType": "text", "content": ev.description },
        "location": { "displayName": ev.location },
        "start": when_json(&ev.start),
        "end": when_json(&ev.end),
        "isAllDay": ev.all_day(),
    });
    // Microsoft keeps one reminder, before the start; other alarms are left as it has them.
    match crate::alarm::reminder(ev) {
        crate::alarm::Reminder::None => body["isReminderOn"] = json!(false),
        crate::alarm::Reminder::Before(d) => {
            body["isReminderOn"] = json!(true);
            body["reminderMinutesBeforeStart"] = json!(d.num_minutes().max(0));
        }
        crate::alarm::Reminder::Other => {}
    }
    body
}

/// The parts of `now` that differ from `was`, as Graph takes them. Only these are sent: the rest
/// stays as Microsoft has it (the notes' formatting, which it gives here as plain text, and the
/// joining details of an online meeting that are part of them).
fn changes(was: Option<&Event>, now: &Event) -> Value {
    let mut body = body_of(now);
    let Some(was) = was else { return body };
    let old = body_of(was);
    if let Some(map) = body.as_object_mut() {
        let times = ["start", "end", "isAllDay"];
        let moved = times.iter().any(|k| old[*k] != map[*k]);
        map.retain(|k, v| if times.contains(&k.as_str()) { moved } else { old[k.as_str()] != *v });
    }
    body
}

/// The events in a file's text.
fn events_of(text: &str) -> Vec<Event> {
    crate::ics::parse(text).iter().flat_map(|c| c.subs("VEVENT").filter_map(Event::from_component).collect::<Vec<_>>()).collect()
}

/// An event's `.ics` file from Graph: the event, and for a series its changed occurrences, and
/// its deleted ones as `EXDATE`s.
fn to_ics(m: &Value, instances: &[Value], me: &str) -> Option<String> {
    let mut master = event_of(m, None, me)?;
    let mut changed = Vec::new();
    if m["type"].as_str() == Some("seriesMaster") {
        master.rrule = rrule_of(&m["recurrence"], &master.start);
        let all_day = master.all_day();
        let mut present: HashSet<NaiveDateTime> = HashSet::new();
        for i in instances {
            match i["type"].as_str() {
                Some("occurrence") => {
                    if let Some(t) = time_of(&i["start"]) {
                        present.insert(if all_day { t.date().and_time(chrono::NaiveTime::MIN) } else { t });
                    }
                }
                Some("exception") => {
                    let Some(orig) = original_of(i, all_day) else { continue };
                    present.insert(orig.local());
                    if let Some(mut ev) = event_of(i, Some(orig), me) {
                        ev.uid = master.uid.clone();
                        changed.push(ev);
                    }
                }
                _ => {}
            }
        }
        // An occurrence the rule has and Microsoft hasn't was deleted. The window's first and last
        // days are left alone, where an occurrence may only partly be in it.
        if master.rrule.is_some() {
            let (a, b) = window();
            let (from, to) = ((a + chrono::Duration::days(1)).and_time(chrono::NaiveTime::MIN), (b - chrono::Duration::days(1)).and_time(chrono::NaiveTime::MIN));
            for h in crate::expand::hits(&master, from, to) {
                if h.start >= from && !present.contains(&h.original.local()) {
                    master.exdates.push(h.original);
                }
            }
        }
    }
    let mut cal = crate::store::new_wrapper();
    cal.subs.push(master.to_component());
    cal.subs.extend(changed.iter().map(Event::to_component));
    Some(cal.write())
}

/// One event as Microsoft has it now.
enum There {
    Gone,
    /// Not one Rivet can read (it has no start).
    Unread,
    /// Its text as a file here, and its version.
    Event(String, String),
}

fn fetch(login: &Login, id: &str, me: &str) -> Result<There, String> {
    let (status, m) = call("GET", &format!("{GRAPH}/me/events/{}?$select={EVENT}", encode(id)), login, None)?;
    if status == 404 {
        return Ok(There::Gone);
    }
    let instances = if m["type"].as_str() == Some("seriesMaster") { instances_of(id, login)? } else { Vec::new() };
    Ok(match to_ics(&m, &instances, me) {
        Some(text) => There::Event(text, version(m["changeKey"].as_str().unwrap_or(""), &instances)),
        None => There::Unread,
    })
}

/// Bring one event down into `file`. Gone from Microsoft: gone here.
fn download(dir: &Path, l: &mut Link, login: &Login, me: &str, id: &str, file: &str) -> Result<(), String> {
    match fetch(login, id, me)? {
        There::Gone => {
            let _ = std::fs::remove_file(dir.join(file));
            drop_base(dir, file);
            l.items.remove(file);
        }
        There::Unread => {}
        There::Event(text, version) => {
            crate::store::write_atomic(&dir.join(file), &text).map_err(|e| e.to_string())?;
            keep_base(dir, file, &text);
            l.items.insert(file.to_string(), (id.to_string(), version, hash(&text)));
        }
    }
    Ok(())
}

/// Send a file up: as a new event (`id` None) or over the one it is. Its changed and deleted
/// occurrences go up too. Gives the event's id.
fn push(l: &Link, login: &Login, me: &str, text: &str, id: Option<&str>, was: Option<&str>) -> Result<String, String> {
    let events = events_of(text);
    let master = events.iter().find(|e| e.recurrence_id.is_none()).ok_or(rivet_i18n::t!("event-no-start"))?;
    // What both had when they last matched (none for a new event).
    let was: Vec<Event> = was.filter(|_| id.is_some()).map(events_of).unwrap_or_default();
    let was_master = was.iter().find(|e| e.recurrence_id.is_none());
    let mut body = changes(was_master, master);
    if was_master.is_none_or(|w| w.rrule != master.rrule) {
        match &master.rrule {
            Some(r) => body["recurrence"] = recurrence_of(r, &master.start)?,
            None if id.is_some() => body["recurrence"] = Value::Null,
            None => {}
        }
    }
    let series_reply = reply_of(was_master, master, me);
    let id = match id {
        Some(id) => {
            if body.as_object().is_some_and(|m| !m.is_empty()) {
                let (status, _) = call("PATCH", &format!("{GRAPH}/me/events/{}", encode(id)), login, Some(&body))?;
                if status == 404 {
                    return Err("gone".into());
                }
            }
            if let Some(how) = series_reply {
                let (status, _) = call("POST", &format!("{GRAPH}/me/events/{}/{how}", encode(id)), login, Some(&json!({ "sendResponse": true })))?;
                if status == 404 {
                    return Err("gone".into());
                }
            }
            id.to_string()
        }
        None => {
            let (_, v) = call("POST", &format!("{}/events", l.url), login, Some(&body))?;
            v["id"].as_str().ok_or(rivet_i18n::t!("microsoft-event-refused"))?.to_string()
        }
    };
    let changed: Vec<&Event> = events.iter().filter(|e| e.recurrence_id.is_some()).collect();
    if master.rrule.is_some() && (!master.exdates.is_empty() || !changed.is_empty()) {
        let all_day = master.all_day();
        let instances = instances_of(&id, login)?;
        // Each occurrence by the start it had before any change.
        let at = |i: &Value| match i["type"].as_str() {
            Some("exception") => original_of(i, all_day).map(|w| w.local()),
            _ => time_of(&i["start"]).map(|t| if all_day { t.date().and_time(chrono::NaiveTime::MIN) } else { t }),
        };
        for x in &master.exdates {
            if let Some(i) = instances.iter().find(|i| at(i) == Some(x.local())) {
                call("DELETE", &format!("{GRAPH}/me/events/{}", encode(i["id"].as_str().unwrap_or(""))), login, None)?;
            }
        }
        for ev in changed {
            let rid = ev.recurrence_id.as_ref().map(When::local);
            let Some(i) = instances.iter().find(|i| at(i) == rid) else { continue };
            let Some(there) = event_of(i, None, me) else { continue };
            // The list of occurrences gives only the start of the notes, so whether they were
            // changed here is told by what this file had before.
            let before = was.iter().find(|w| w.recurrence_id == ev.recurrence_id).or(was_master);
            let mut body = changes(Some(&there), ev);
            if let Some(m) = body.as_object_mut() {
                m.remove("body");
                if before.is_none_or(|w| w.description != ev.description) {
                    m.insert("body".into(), body_of(ev)["body"].clone());
                }
                if !m.is_empty() {
                    call("PATCH", &format!("{GRAPH}/me/events/{}", encode(i["id"].as_str().unwrap_or(""))), login, Some(&body))?;
                }
            }
            if let Some(how) = occurrence_reply(before, ev, master, series_reply.is_some(), me) {
                call("POST", &format!("{GRAPH}/me/events/{}/{how}", encode(i["id"].as_str().unwrap_or(""))), login, Some(&json!({ "sendResponse": true })))?;
            }
        }
    }
    Ok(id)
}

/// How Graph takes an answer to an invitation changed here (an attendee's answer isn't changed by
/// editing the event, as the organizer's copy is theirs): the action that tells the organizer.
/// Only a change from what both last had is sent, so an organizer never hears the same answer twice.
fn reply_of(was: Option<&Event>, now: &Event, me: &str) -> Option<&'static str> {
    use crate::event::Answer;
    let answer = now.answer_of(me)?;
    if was?.answer_of(me) == Some(answer) {
        return None;
    }
    match answer {
        Answer::Yes => Some("accept"),
        Answer::Maybe => Some("tentativelyAccept"),
        Answer::No => Some("decline"),
        Answer::Waiting => None,
    }
}

/// An answer to one occurrence, as that occurrence's own reply. One the series' reply already
/// gave (answering every occurrence changes each changed one too) isn't sent again.
fn occurrence_reply(was: Option<&Event>, now: &Event, series: &Event, series_replied: bool, me: &str) -> Option<&'static str> {
    reply_of(was, now, me).filter(|_| !(series_replied && now.answer_of(me) == series.answer_of(me)))
}

/// The file a Microsoft event is kept in here (its ids are long, and not made for file names).
fn file_for(id: &str) -> String {
    format!("ms-{}.ics", hash(id))
}

/// Sync one calendar folder with its Microsoft calendar.
pub(crate) fn sync_inner(dir: &Path, l: &mut Link, login: &Login, me: &str) -> Result<Synced, String> {
    let mut done = Synced::default();
    // ---- what Microsoft has: id → version
    let events = all(&format!("{}/events?$select=id,changeKey,type&$top=200", l.url), login)?;
    let mut by_series: HashMap<String, Vec<Value>> = HashMap::new();
    if events.iter().any(|e| e["type"].as_str() == Some("seriesMaster")) {
        for i in all(&format!("{}/calendarView?{}&$select={INSTANCE}&$top=500", l.url, span_query()), login)? {
            if let Some(m) = i["seriesMasterId"].as_str() {
                by_series.entry(m.to_string()).or_default().push(i);
            }
        }
    }
    let remote: Vec<(String, String)> = events
        .iter()
        .filter_map(|e| {
            let id = e["id"].as_str()?.to_string();
            let key = e["changeKey"].as_str().unwrap_or("");
            let v = if e["type"].as_str() == Some("seriesMaster") { version(key, by_series.get(&id).map(Vec::as_slice).unwrap_or(&[])) } else { key.to_string() };
            Some((id, v))
        })
        .collect();
    // ---- what's here: file → its text
    let local: HashMap<String, String> = std::fs::read_dir(dir)
        .map_err(|e| e.to_string())?
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "ics"))
        .filter_map(|e| Some((e.file_name().to_string_lossy().into_owned(), std::fs::read_to_string(e.path()).ok()?)))
        .collect();
    let by_id: HashMap<String, String> = l.items.iter().map(|(f, (h, _, _))| (h.clone(), f.clone())).collect();
    let mut fetch: Vec<(String, String)> = Vec::new(); // (id, file)
    let (device, day) = copy_named();
    for (id, ver) in &remote {
        let Some(file) = by_id.get(id).cloned() else {
            fetch.push((id.clone(), file_for(id)));
            done.down += 1;
            continue;
        };
        let (_, old_ver, old_hash) = l.items.get(&file).cloned().unwrap_or_default();
        match local.get(&file) {
            // Changed there and here: the two merged (`merge`). What the result has that
            // Microsoft's doesn't is sent, and when both changed the same field, this
            // computer's version goes up as a second event, written before anything of this
            // computer's is written over.
            Some(text) if *ver != old_ver && hash(text) != old_hash => {
                let There::Event(there, version) = self::fetch(login, id, me)? else {
                    // Gone or unreadable there meanwhile: left as it is for the next sync.
                    continue;
                };
                let m = crate::merge::merge(base(dir, &file).as_deref(), text, &there, &device, &day);
                if let Some((name, copy)) = &m.copy {
                    crate::store::write_atomic(&dir.join(name), copy).map_err(|e| e.to_string())?;
                    done.copies += 1;
                }
                crate::store::write_atomic(&dir.join(&file), &m.text).map_err(|e| e.to_string())?;
                keep_base(dir, &file, &there);
                l.items.insert(file.clone(), (id.clone(), version, hash(&there)));
                if m.text == there {
                    done.down += 1;
                } else {
                    match push(l, login, me, &m.text, Some(id), Some(&there)) {
                        Err(e) if e == "gone" => {}
                        r => {
                            r?;
                        }
                    }
                    fetch.push((id.clone(), file));
                    done.up += 1;
                    done.merged += 1;
                }
                if let Some((name, copy)) = m.copy {
                    let id = push(l, login, me, &copy, None, None)?;
                    fetch.push((id, name));
                    done.up += 1;
                }
            }
            // Changed there: brought down.
            _ if *ver != old_ver => {
                fetch.push((id.clone(), file));
                done.down += 1;
            }
            Some(text) if hash(text) != old_hash => {
                match push(l, login, me, text, Some(id), base(dir, &file).as_deref()) {
                    Err(e) if e == "gone" => {}
                    r => {
                        r?;
                    }
                }
                fetch.push((id.clone(), file));
                done.up += 1;
            }
            Some(_) => {}
            // A file here that couldn't be read is left be.
            None if dir.join(&file).exists() => {}
            // Deleted here: deleted there.
            None => {
                call("DELETE", &format!("{GRAPH}/me/events/{}", encode(id)), login, None)?;
                l.items.remove(&file);
                drop_base(dir, &file);
                done.removed += 1;
            }
        }
    }
    // Gone from Microsoft: gone here, unless changed here since (then it goes back up).
    let there: HashSet<&String> = remote.iter().map(|(r, _)| r).collect();
    let gone: Vec<String> = l.items.iter().filter(|(_, (h, _, _))| !there.contains(h)).map(|(f, _)| f.clone()).collect();
    for file in &gone {
        let (_, _, old_hash) = l.items.remove(file).unwrap_or_default();
        drop_base(dir, file);
        match local.get(file) {
            Some(text) if hash(text) != old_hash => {
                let id = push(l, login, me, text, None, None)?;
                fetch.push((id, file.clone()));
                done.up += 1;
            }
            Some(_) => {
                let _ = std::fs::remove_file(dir.join(file));
                done.removed += 1;
            }
            None => {}
        }
    }
    // New here: sent up, then brought back down as Microsoft keeps it.
    let fetching: HashSet<String> = fetch.iter().map(|(_, f)| f.clone()).collect();
    let mut new: Vec<(&String, &String)> = local.iter().filter(|(f, _)| !l.items.contains_key(*f) && !fetching.contains(*f) && !gone.contains(*f)).collect();
    new.sort();
    for (file, text) in new {
        let id = push(l, login, me, text, None, None)?;
        fetch.push((id, file.clone()));
        done.up += 1;
    }
    for (id, file) in &fetch {
        download(dir, l, login, me, id, file)?;
    }
    Ok(done)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn teams_meetings_and_attendees_come_down() {
        let m = json!({
            "id": "AAMk1", "iCalUId": "040000", "subject": "Quarterly review", "type": "singleInstance",
            "start": { "dateTime": "2026-12-18T15:00:00.0000000", "timeZone": "UTC" },
            "end": { "dateTime": "2026-12-18T16:00:00.0000000", "timeZone": "UTC" },
            "isOnlineMeeting": true, "onlineMeetingProvider": "teamsForBusiness",
            "onlineMeeting": { "joinUrl": "https://teams.microsoft.com/l/meetup-join/19%3ameeting_x%40thread.v2/0", "conferenceId": "123 456 789", "tollNumber": "+1 323-555-0100" },
            "organizer": { "emailAddress": { "name": "Jo Park", "address": "jo@example.com" } },
            "attendees": [
                { "type": "required", "status": { "response": "accepted" }, "emailAddress": { "name": "Sam Ortiz", "address": "sam@example.com" } },
                { "type": "optional", "status": { "response": "none" }, "emailAddress": { "name": "kit@example.com", "address": "kit@example.com" } },
                { "type": "resource", "status": { "response": "accepted" }, "emailAddress": { "name": "Room 4", "address": "room4@example.com" } }
            ]
        });
        let text = to_ics(&m, &[], "").unwrap();
        let ev = crate::ics::parse(&text)[0].subs("VEVENT").find_map(Event::from_component).unwrap();
        let meeting = crate::meeting::of(&ev).unwrap();
        assert_eq!(meeting.service, crate::meeting::Service::Teams);
        assert_eq!(meeting.dial[0].uri, "tel:+13235550100,,123456789%23");
        let people: Vec<(String, crate::Answer)> = ev.people().into_iter().map(|p| (p.shown().to_string(), p.answer)).collect();
        assert_eq!(people, vec![("Jo Park".into(), crate::Answer::Yes), ("Sam Ortiz".into(), crate::Answer::Yes), ("kit@example.com".into(), crate::Answer::Waiting)]);
        // What goes back up is only what Rivet edits.
        assert!(body_of(&ev).get("attendees").is_none());
    }

    #[test]
    fn your_answer_comes_down_from_the_event_and_goes_up_as_a_reply() {
        let m = json!({
            "id": "AAMk2", "iCalUId": "040001", "subject": "Planning", "type": "singleInstance",
            "start": { "dateTime": "2026-12-18T15:00:00.0000000", "timeZone": "UTC" },
            "end": { "dateTime": "2026-12-18T16:00:00.0000000", "timeZone": "UTC" },
            "responseStatus": { "response": "tentativelyAccepted" },
            "organizer": { "emailAddress": { "name": "Jo Park", "address": "jo@example.com" } },
            "attendees": [{ "type": "required", "status": { "response": "none" }, "emailAddress": { "name": "Sam Ortiz", "address": "Sam@example.com" } }]
        });
        let ev = events_of(&to_ics(&m, &[], "sam@example.com").unwrap()).remove(0);
        assert_eq!(ev.answer_of("sam@example.com"), Some(crate::Answer::Maybe), "the event's own answer, not the list's");
        assert_eq!(events_of(&to_ics(&m, &[], "").unwrap())[0].answer_of("sam@example.com"), Some(crate::Answer::Waiting));
        assert_eq!(reply_of(Some(&ev), &ev, "sam@example.com"), None, "unchanged: nothing to send");
        let mut now = ev.clone();
        for (a, how) in [(crate::Answer::Yes, "accept"), (crate::Answer::No, "decline")] {
            now.set_answer("sam@example.com", a);
            assert_eq!(reply_of(Some(&ev), &now, "sam@example.com"), Some(how));
        }
        let mut waiting = ev.clone();
        waiting.set_answer("sam@example.com", crate::Answer::Waiting);
        assert_eq!(reply_of(Some(&waiting), &ev, "sam@example.com"), Some("tentativelyAccept"));
        now.set_answer("sam@example.com", crate::Answer::Maybe);
        assert_eq!(reply_of(Some(&ev), &now, "sam@example.com"), None);
        assert_eq!(reply_of(None, &now, "sam@example.com"), None, "nothing known from before: nothing sent");
        assert_eq!(reply_of(Some(&ev), &now, "jo@example.com"), None, "the organizer's own event");
        assert!(changes(Some(&ev), &now).as_object().unwrap().is_empty(), "an answer edits nothing of the organizer's");
        // One occurrence answered alone has its own reply; answered with the series, only the series'.
        let mut one = waiting.clone();
        one.set_answer("sam@example.com", crate::Answer::No);
        assert_eq!(occurrence_reply(Some(&waiting), &one, &waiting, false, "sam@example.com"), Some("decline"));
        let mut series = waiting.clone();
        series.set_answer("sam@example.com", crate::Answer::No);
        assert_eq!(occurrence_reply(Some(&waiting), &one, &series, true, "sam@example.com"), None);
    }

    #[test]
    fn reminders_go_both_ways() {
        let v = json!({ "subject": "Review", "isAllDay": false, "start": { "dateTime": "2026-11-24T09:00:00.0000000", "timeZone": "UTC" }, "end": { "dateTime": "2026-11-24T10:00:00.0000000", "timeZone": "UTC" }, "isReminderOn": true, "reminderMinutesBeforeStart": 30 });
        let ev = event_of(&v, None, "").unwrap();
        assert_eq!(crate::alarm::reminder(&ev), crate::alarm::Reminder::Before(chrono::Duration::minutes(30)));
        assert_eq!((body_of(&ev)["isReminderOn"].clone(), body_of(&ev)["reminderMinutesBeforeStart"].clone()), (json!(true), json!(30)));
        let mut v = v;
        v["isReminderOn"] = json!(false);
        let off = event_of(&v, None, "").unwrap();
        assert_eq!((crate::alarm::reminder(&off), body_of(&off)["isReminderOn"].clone()), (crate::alarm::Reminder::None, json!(false)));
    }

    #[test]
    fn only_what_changed_goes_back_up() {
        let at = |h: u32| When::Floating(NaiveDate::from_ymd_opt(2026, 11, 24).unwrap().and_hms_opt(h, 0, 0).unwrap());
        let mut was = Event::new("Review", at(9), at(10));
        was.description = "Join the meeting: https://teams.microsoft.com/l/x".into();
        let mut now = was.clone();
        now.summary = "Quarterly review".into();
        assert_eq!(changes(Some(&was), &now), json!({ "subject": "Quarterly review" }), "the notes and their meeting stay as they are there");
        now.start = at(8);
        let keys: Vec<String> = changes(Some(&was), &now).as_object().unwrap().keys().cloned().collect();
        assert_eq!(keys, ["end", "isAllDay", "start", "subject"]);
        assert_eq!(changes(None, &now), body_of(&now));
    }

    #[test]
    fn repeat_rules_go_both_ways() {
        let start = When::Floating(NaiveDate::from_ymd_opt(2026, 11, 24).unwrap().and_hms_opt(9, 0, 0).unwrap());
        for rule in ["FREQ=WEEKLY;BYDAY=MO,WE;WKST=MO;INTERVAL=2", "FREQ=MONTHLY;BYDAY=-1FR", "FREQ=YEARLY;BYMONTH=11;BYMONTHDAY=24;COUNT=5", "FREQ=DAILY", "FREQ=MONTHLY;BYMONTHDAY=24"] {
            let r = recurrence_of(rule, &start).unwrap();
            let back = rrule_of(&r, &start).unwrap();
            let again = recurrence_of(&back, &start).unwrap();
            assert_eq!(r["pattern"], again["pattern"], "{rule} came back as {back}");
            assert_eq!(r["range"], again["range"], "{rule} came back as {back}");
        }
        // A weekday rule, as Rivet's editor writes it, is Outlook's weekly on five days.
        let r = recurrence_of("FREQ=DAILY;BYDAY=MO,TU,WE,TH,FR", &start).unwrap();
        assert_eq!(r["pattern"]["type"], "weekly");
        assert_eq!(r["pattern"]["daysOfWeek"].as_array().unwrap().len(), 5);
        assert!(recurrence_of("FREQ=HOURLY", &start).is_err());
        assert!(recurrence_of("FREQ=MONTHLY;BYMONTHDAY=1,15", &start).is_err());
    }

    #[test]
    fn a_series_with_a_changed_and_a_deleted_occurrence_reads_as_ics() {
        // Weekly on Tuesdays at 9 in this computer's zone, around now so it's in the window.
        let (a, _) = window();
        let first = (0..7).map(|k| a + chrono::Duration::days(k + 7)).find(|d| d.weekday() == chrono::Weekday::Tue).unwrap();
        let at = |d: NaiveDate, h: u32| d.and_hms_opt(h, 0, 0).unwrap();
        let tz = zone();
        let t = |x: NaiveDateTime| json!({ "dateTime": x.format("%Y-%m-%dT%H:%M:%S.0000000").to_string(), "timeZone": tz });
        let master = json!({
            "id": "AAA", "changeKey": "k1", "iCalUId": "uid-1", "type": "seriesMaster", "subject": "Stand-up",
            "start": t(at(first, 9)), "end": t(at(first, 10)), "isAllDay": false,
            "location": { "displayName": "Room 2" }, "body": { "content": "Notes" },
            "recurrence": { "pattern": { "type": "weekly", "interval": 1, "daysOfWeek": ["tuesday"], "firstDayOfWeek": "monday" }, "range": { "type": "numbered", "numberOfOccurrences": 4, "startDate": first.to_string() } }
        });
        let week = |n: i64| first + chrono::Duration::weeks(n);
        let utc = |x: NaiveDateTime| Local.from_local_datetime(&x).earliest().unwrap().with_timezone(&Utc).format("%Y-%m-%dT%H:%M:%SZ").to_string();
        let instances = vec![
            json!({ "id": "i0", "changeKey": "c", "type": "occurrence", "start": t(at(week(0), 9)), "end": t(at(week(0), 10)) }),
            // Week 1 moved to 11, week 2 deleted.
            json!({ "id": "i1", "changeKey": "c", "type": "exception", "subject": "Stand-up (late)", "start": t(at(week(1), 11)), "end": t(at(week(1), 12)), "originalStart": utc(at(week(1), 9)) }),
            json!({ "id": "i3", "changeKey": "c", "type": "occurrence", "start": t(at(week(3), 9)), "end": t(at(week(3), 10)) }),
        ];
        let text = to_ics(&master, &instances, "").unwrap();
        let comps = crate::ics::parse(&text);
        let evs: Vec<Event> = comps[0].subs("VEVENT").filter_map(Event::from_component).collect();
        assert_eq!(evs.len(), 2);
        assert_eq!(evs[0].uid, "uid-1");
        assert_eq!(evs[0].rrule.as_deref(), Some("FREQ=WEEKLY;BYDAY=TU;WKST=MO;COUNT=4"));
        assert_eq!(evs[0].exdates.iter().map(When::local).collect::<Vec<_>>(), vec![at(week(2), 9)]);
        assert_eq!(evs[0].location, "Room 2");
        assert_eq!(evs[1].recurrence_id.as_ref().map(When::local), Some(at(week(1), 9)));
        assert_eq!(evs[1].start.local(), at(week(1), 11));
        // Read as a folder would be: three occurrences, the moved one at 11.
        let root = std::env::temp_dir().join(format!("rivet-graph-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let mut store = crate::Store::open(&root);
        let dir = store.create_calendar("Work", [1, 2, 3]).unwrap();
        std::fs::write(dir.join("ms-x.ics"), &text).unwrap();
        store.reload();
        let found = store.occurrences(first, week(5), &[]);
        assert_eq!(found.iter().map(|o| o.start).collect::<Vec<_>>(), vec![at(week(0), 9), at(week(1), 11), at(week(3), 9)]);
        let _ = std::fs::remove_dir_all(&root);
        assert!(version("k1", &instances).starts_with("k1+"));
        assert_eq!(version("k1", &[]), "k1");
    }
}
