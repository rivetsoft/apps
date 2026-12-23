//! An event, as read from a `VEVENT` and written back into it: the parts Rivet shows and edits,
//! over the component itself, so everything else it held (alarms, attendees, a server's own
//! properties) is kept.

use chrono::{DateTime, Duration, Local, NaiveDate, NaiveDateTime, NaiveTime, Offset, TimeZone, Utc};

use crate::ics::{Component, Prop};

/// A moment as iCalendar writes it.
#[derive(Clone, Debug, PartialEq)]
pub enum When {
    /// A whole day (`VALUE=DATE`).
    Date(NaiveDate),
    /// A time wherever the reader is (no zone).
    Floating(NaiveDateTime),
    Utc(DateTime<Utc>),
    /// A time in a named zone (`TZID=`).
    Zoned(NaiveDateTime, String),
}

impl When {
    /// Read a `DTSTART`, `DTEND`, `RECURRENCE-ID` or one value of an `EXDATE`.
    pub fn parse(value: &str, tzid: Option<&str>) -> Option<When> {
        let v = value.trim();
        if v.len() == 8 {
            return NaiveDate::parse_from_str(v, "%Y%m%d").ok().map(When::Date);
        }
        if let Some(u) = v.strip_suffix('Z') {
            return NaiveDateTime::parse_from_str(u, "%Y%m%dT%H%M%S").ok().map(|t| When::Utc(t.and_utc()));
        }
        let t = NaiveDateTime::parse_from_str(v, "%Y%m%dT%H%M%S").ok()?;
        Some(match tzid {
            Some(z) if !z.is_empty() => When::Zoned(t, z.to_string()),
            _ => When::Floating(t),
        })
    }

    /// Read a property holding one moment.
    pub fn from_prop(p: &Prop) -> Option<When> {
        When::parse(p.value.split(',').next()?, p.param("TZID"))
    }

    pub fn is_date(&self) -> bool {
        matches!(self, When::Date(_))
    }

    /// The zone it names, when one Rivet knows (IANA names, as almost every program writes).
    pub fn zone(&self) -> Option<chrono_tz::Tz> {
        match self {
            When::Zoned(_, z) => zone(z),
            When::Utc(_) => Some(chrono_tz::UTC),
            _ => None,
        }
    }

    /// The same moment on this computer's clock. A zone Rivet doesn't know reads as floating.
    pub fn local(&self) -> NaiveDateTime {
        match self {
            When::Date(d) => d.and_time(NaiveTime::MIN),
            When::Floating(t) => *t,
            When::Utc(t) => t.with_timezone(&Local).naive_local(),
            When::Zoned(t, z) => match zone(z) {
                Some(tz) => instant(&tz, *t).with_timezone(&Local).naive_local(),
                None => *t,
            },
        }
    }

    /// As a property: `DTSTART;VALUE=DATE:20261124`, `DTSTART;TZID=…:…`, `…Z`.
    pub fn prop(&self, name: &str) -> Prop {
        match self {
            When::Date(d) => Prop::new(name, d.format("%Y%m%d").to_string()).with_param("VALUE", "DATE"),
            When::Floating(t) => Prop::new(name, t.format("%Y%m%dT%H%M%S").to_string()),
            When::Utc(t) => Prop::new(name, t.format("%Y%m%dT%H%M%SZ").to_string()),
            When::Zoned(t, z) => Prop::new(name, t.format("%Y%m%dT%H%M%S").to_string()).with_param("TZID", z),
        }
    }

    /// A time on this computer's clock as Rivet writes it: in this computer's zone by name when
    /// it has one (so a repeating event keeps its hour through daylight saving), else floating.
    pub fn from_local(t: NaiveDateTime) -> When {
        match local_zone_name() {
            Some(z) => When::Zoned(t, z),
            None => When::Floating(t),
        }
    }
}

/// The moment a wall clock time is in a zone. A time the clocks give twice is the first of the
/// two; one they skip is read by the clock as it was before, as the format asks (02:30 on the
/// night 02:00 becomes 03:00 is 03:30).
pub fn instant<Z: TimeZone>(tz: &Z, t: NaiveDateTime) -> DateTime<Z> {
    if let Some(at) = tz.from_local_datetime(&t).earliest() {
        return at;
    }
    let before = tz.offset_from_utc_datetime(&(t - Duration::days(1))).fix();
    tz.from_utc_datetime(&(t - Duration::seconds(i64::from(before.local_minus_utc()))))
}

/// A zone by its IANA name, also as some programs write it (`/Europe/Paris`, with a prefix), or
/// by the name Windows gives it, as Outlook and Exchange write (`Eastern Standard Time`).
pub fn zone(name: &str) -> Option<chrono_tz::Tz> {
    let n = name.trim().trim_start_matches('/');
    let n = crate::winzones::iana(n).unwrap_or(n);
    n.parse().ok().or_else(|| {
        // `/mozilla.org/20050126_1/Europe/Paris`: the last two parts.
        let parts: Vec<&str> = n.split('/').collect();
        (parts.len() > 2).then(|| parts[parts.len() - 2..].join("/")).and_then(|t| t.parse().ok())
    })
}

/// This computer's zone by its IANA name: `TZ`, else where `/etc/localtime` points.
pub fn local_zone_name() -> Option<String> {
    if let Ok(tz) = std::env::var("TZ") {
        let tz = tz.trim_start_matches(':');
        if zone(tz).is_some() {
            return Some(tz.to_string());
        }
    }
    let target = std::fs::read_link("/etc/localtime").ok()?;
    let s = target.to_string_lossy();
    let name = s.split("zoneinfo/").nth(1)?;
    zone(name).map(|_| name.to_string())
}

/// `DURATION`: `P1D`, `PT1H30M`, `-PT15M`, `P2W`.
pub fn parse_duration(s: &str) -> Option<Duration> {
    let s = s.trim();
    let (neg, s) = match s.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, s.strip_prefix('+').unwrap_or(s)),
    };
    let s = s.strip_prefix('P')?;
    let (mut total, mut num, mut in_time) = (0i64, String::new(), false);
    for ch in s.chars() {
        match ch {
            'T' => in_time = true,
            '0'..='9' => num.push(ch),
            _ => {
                let n: i64 = num.parse().ok()?;
                num.clear();
                total += n * match (ch, in_time) {
                    ('W', _) => 7 * 86_400,
                    ('D', _) => 86_400,
                    ('H', true) => 3600,
                    ('M', true) => 60,
                    ('S', true) => 1,
                    _ => return None,
                };
            }
        }
    }
    Some(Duration::seconds(if neg { -total } else { total }))
}

/// An event: one `VEVENT`. A repeating event's single changed occurrences are events of their
/// own, with the same `uid` and a `recurrence_id`.
#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub uid: String,
    pub summary: String,
    pub location: String,
    pub description: String,
    pub start: When,
    /// Where it ends (exclusive), from `DTEND` or `DURATION`.
    pub end: When,
    /// `RRULE`, as written (`FREQ=WEEKLY;BYDAY=MO`).
    pub rrule: Option<String>,
    pub exdates: Vec<When>,
    pub rdates: Vec<When>,
    pub recurrence_id: Option<When>,
    /// `CANCELLED`, `TENTATIVE` or `CONFIRMED`.
    pub status: String,
    /// The component itself, for everything else.
    pub comp: Component,
}

impl Event {
    /// A new event with a fresh UID.
    pub fn new(summary: &str, start: When, end: When) -> Event {
        let mut comp = Component::new("VEVENT");
        let uid = new_uid();
        comp.set(Prop::new("UID", uid.clone()));
        Event { uid, summary: summary.to_string(), location: String::new(), description: String::new(), start, end, rrule: None, exdates: Vec::new(), rdates: Vec::new(), recurrence_id: None, status: String::new(), comp }
    }

    /// Read one, or None when it has no start.
    pub fn from_component(c: &Component) -> Option<Event> {
        let start = When::from_prop(c.prop("DTSTART")?)?;
        let end = match (c.prop("DTEND").and_then(When::from_prop), c.prop("DURATION").and_then(|p| parse_duration(&p.value))) {
            (Some(e), _) => e,
            (None, Some(d)) => add(&start, d),
            // No end: a day for a whole-day event, else a moment.
            (None, None) if start.is_date() => add(&start, Duration::days(1)),
            (None, None) => start.clone(),
        };
        let list = |name: &str| -> Vec<When> { c.all(name).flat_map(|p| p.value.split(',').filter_map(|v| When::parse(v, p.param("TZID"))).collect::<Vec<_>>()).collect() };
        Some(Event {
            uid: c.text("UID"),
            summary: c.text("SUMMARY"),
            location: c.text("LOCATION"),
            description: c.text("DESCRIPTION"),
            start,
            end,
            rrule: c.prop("RRULE").map(|p| p.value.clone()).filter(|r| !r.is_empty()),
            exdates: list("EXDATE"),
            rdates: list("RDATE"),
            recurrence_id: c.prop("RECURRENCE-ID").and_then(When::from_prop),
            status: c.text("STATUS").to_ascii_uppercase(),
            comp: c.clone(),
        })
    }

    /// People on the event: `CN` when it has one, otherwise the address. The organizer is first.
    pub fn attendees(&self) -> Vec<String> {
        let mut names = Vec::new();
        for p in self.comp.all("ORGANIZER").chain(self.comp.all("ATTENDEE")) {
            let mail = p.value.strip_prefix("mailto:").unwrap_or(p.value.as_str()).trim();
            let name = p.param("CN").map(|s| s.trim_matches('"').trim()).filter(|s| !s.is_empty()).unwrap_or(mail);
            if !name.is_empty() && !names.iter().any(|n: &String| n.eq_ignore_ascii_case(name)) {
                names.push(name.to_string());
            }
        }
        names
    }

    /// People invited, as `(name, email)`. The organizer is not one of them, nor are rooms and
    /// other resources. The name is empty when the card has none.
    pub fn invitees(&self) -> Vec<(String, String)> {
        let mut out = Vec::new();
        for p in self.comp.all("ATTENDEE").filter(|p| !is_resource(p)) {
            let email = p.value.strip_prefix("mailto:").unwrap_or(p.value.as_str()).trim();
            if email.is_empty() {
                continue;
            }
            let name = p.param("CN").map(|s| s.trim_matches('"').trim()).unwrap_or("").to_string();
            if !out.iter().any(|(_, e): &(String, String)| e.eq_ignore_ascii_case(email)) {
                out.push((name, email.to_string()));
            }
        }
        out
    }

    /// The people on the event, each with their answer: the organizer first, then those invited.
    /// Rooms and other resources invited are left out (they're places, not people).
    pub fn people(&self) -> Vec<Person> {
        let mut out: Vec<Person> = Vec::new();
        let read = |p: &Prop, organizer: bool| -> Option<Person> {
            let email = p.value.strip_prefix("mailto:").or_else(|| p.value.strip_prefix("MAILTO:")).unwrap_or(p.value.as_str()).trim().to_string();
            let name = p.param("CN").map(|s| s.trim_matches('"').trim().to_string()).unwrap_or_default();
            if email.is_empty() && name.is_empty() {
                return None;
            }
            let kind = p.param("CUTYPE").unwrap_or("").to_ascii_uppercase();
            if kind == "ROOM" || kind == "RESOURCE" {
                return None;
            }
            let answer = match p.param("PARTSTAT").unwrap_or("").to_ascii_uppercase().as_str() {
                "ACCEPTED" => Answer::Yes,
                "DECLINED" => Answer::No,
                "TENTATIVE" => Answer::Maybe,
                _ if organizer => Answer::Yes,
                _ => Answer::Waiting,
            };
            let optional = p.param("ROLE").is_some_and(|r| r.eq_ignore_ascii_case("OPT-PARTICIPANT"));
            Some(Person { name: if name.eq_ignore_ascii_case(&email) { String::new() } else { name }, email, answer, organizer, optional })
        };
        if let Some(o) = self.comp.prop("ORGANIZER").and_then(|p| read(p, true)) {
            out.push(o);
        }
        for p in self.comp.all("ATTENDEE") {
            let Some(person) = read(p, false) else { continue };
            match out.iter_mut().find(|o| !o.email.is_empty() && o.email.eq_ignore_ascii_case(&person.email)) {
                // The organizer is often invited too: their answer is the one there.
                Some(o) => {
                    if p.param("PARTSTAT").is_some() {
                        o.answer = person.answer;
                    }
                    if o.name.is_empty() {
                        o.name = person.name;
                    }
                }
                None => out.push(person),
            }
        }
        out
    }

    /// How `email` answered, when they're invited and aren't the organizer: whether this
    /// calendar's owner can answer the invitation here.
    pub fn answer_of(&self, email: &str) -> Option<Answer> {
        let email = email.trim();
        if email.is_empty() || self.comp.prop("ORGANIZER").is_some_and(|o| same_address(o, email)) {
            return None;
        }
        self.comp.all("ATTENDEE").find(|p| !is_resource(p) && same_address(p, email)).map(|p| match p.param("PARTSTAT").unwrap_or("").to_ascii_uppercase().as_str() {
            "ACCEPTED" => Answer::Yes,
            "DECLINED" => Answer::No,
            "TENTATIVE" => Answer::Maybe,
            _ => Answer::Waiting,
        })
    }

    /// Answer the invitation as `email`: their `PARTSTAT`, with the request for an answer
    /// (`RSVP`) taken off. A server that schedules (CalDAV's implicit scheduling, as Google,
    /// iCloud, Fastmail and Nextcloud do) tells the organizer once the event is sent up. False when
    /// they aren't invited.
    pub fn set_answer(&mut self, email: &str, answer: Answer) -> bool {
        if self.answer_of(email).is_none() {
            return false;
        }
        let status = match answer {
            Answer::Yes => "ACCEPTED",
            Answer::No => "DECLINED",
            Answer::Maybe => "TENTATIVE",
            Answer::Waiting => "NEEDS-ACTION",
        };
        for p in self.comp.props.iter_mut().filter(|p| p.name == "ATTENDEE" && !is_resource(p) && same_address(p, email.trim())) {
            p.params.retain(|(k, _)| !k.eq_ignore_ascii_case("RSVP"));
            *p = p.clone().with_param("PARTSTAT", status);
        }
        true
    }

    /// Replace the invited people. The organizer, rooms and every other field stay, and so does
    /// what's known of someone still invited (their answer, their role).
    pub fn set_invitees(&mut self, people: &[(String, String)]) {
        let was: Vec<Prop> = self.comp.all("ATTENDEE").cloned().collect();
        let mail = |p: &Prop| p.value.strip_prefix("mailto:").or_else(|| p.value.strip_prefix("MAILTO:")).unwrap_or(p.value.as_str()).trim().to_ascii_lowercase();
        self.comp.props.retain(|p| p.name != "ATTENDEE" || is_resource(p));
        for (name, email) in people {
            let email = email.trim();
            if email.is_empty() {
                continue;
            }
            let mut prop = was.iter().find(|p| !is_resource(p) && mail(p) == email.to_ascii_lowercase()).cloned().unwrap_or_else(|| Prop::new("ATTENDEE", format!("mailto:{email}")));
            if !name.trim().is_empty() {
                prop = prop.with_param("CN", name.trim());
            }
            self.comp.props.push(prop);
        }
    }

    /// The component, with what was edited put in.
    pub fn to_component(&self) -> Component {
        let mut c = self.comp.clone();
        c.set(Prop::new("UID", self.uid.clone()));
        c.set(Prop::new("DTSTAMP", Utc::now().format("%Y%m%dT%H%M%SZ").to_string()));
        c.set_text("SUMMARY", &self.summary);
        c.set_text("LOCATION", &self.location);
        c.set_text("DESCRIPTION", &self.description);
        c.set(self.start.prop("DTSTART"));
        c.remove("DURATION");
        c.set(self.end.prop("DTEND"));
        match &self.rrule {
            Some(r) => c.set(Prop::new("RRULE", r.clone())),
            None => c.remove("RRULE"),
        }
        c.remove("EXDATE");
        for x in &self.exdates {
            c.props.push(x.prop("EXDATE"));
        }
        if let Some(r) = &self.recurrence_id {
            // One occurrence repeats by nothing: the series has the rule and its dates.
            c.remove("RDATE");
            c.set(r.prop("RECURRENCE-ID"));
        }
        if !c.props.iter().any(|p| p.name == "CREATED") {
            c.set(Prop::new("CREATED", Utc::now().format("%Y%m%dT%H%M%SZ").to_string()));
        }
        c.set(Prop::new("LAST-MODIFIED", Utc::now().format("%Y%m%dT%H%M%SZ").to_string()));
        c
    }

    pub fn all_day(&self) -> bool {
        self.start.is_date()
    }

    pub fn cancelled(&self) -> bool {
        self.status == "CANCELLED"
    }

    /// How long one occurrence lasts.
    pub fn length(&self) -> Duration {
        (self.end.local() - self.start.local()).max(Duration::zero())
    }
}

/// How someone answered an invitation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Yes,
    No,
    Maybe,
    /// No answer yet (`NEEDS-ACTION`, or none given).
    Waiting,
}

/// Someone on an event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Person {
    /// Empty when the event names only their address.
    pub name: String,
    pub email: String,
    pub answer: Answer,
    pub organizer: bool,
    pub optional: bool,
}

impl Person {
    /// Their name, else their address.
    pub fn shown(&self) -> &str {
        if self.name.is_empty() { &self.email } else { &self.name }
    }
}

/// An attendee that's a room or another resource, not a person.
/// Whether a person's property (`ATTENDEE`, `ORGANIZER`) is for this address.
/// Servers that name people by an id (`urn:uuid:…`) give the address as its `EMAIL` parameter.
fn same_address(p: &Prop, email: &str) -> bool {
    let v = p.value.trim();
    let v = if v.get(..7).is_some_and(|m| m.eq_ignore_ascii_case("mailto:")) { v[7..].trim() } else { v };
    v.eq_ignore_ascii_case(email) || p.param("EMAIL").is_some_and(|e| e.trim().eq_ignore_ascii_case(email))
}

fn is_resource(p: &Prop) -> bool {
    p.param("CUTYPE").is_some_and(|k| k.eq_ignore_ascii_case("ROOM") || k.eq_ignore_ascii_case("RESOURCE"))
}

/// A moment moved on by a length, kept in the same form.
pub fn add(w: &When, d: Duration) -> When {
    match w {
        When::Date(x) => When::Date(*x + Duration::days(d.num_days().max(0))),
        When::Floating(t) => When::Floating(*t + d),
        When::Utc(t) => When::Utc(*t + d),
        When::Zoned(t, z) => When::Zoned(*t + d, z.clone()),
    }
}

/// A UID no other event will have: the time, this program and a counter.
pub fn new_uid() -> String {
    use std::sync::atomic::{AtomicU32, Ordering};
    static N: AtomicU32 = AtomicU32::new(0);
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    format!("{:x}-{:x}-{:x}@rivet", now.as_nanos(), std::process::id(), N.fetch_add(1, Ordering::Relaxed))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_each_kind_of_time() {
        assert_eq!(When::parse("20261124", None), Some(When::Date(NaiveDate::from_ymd_opt(2026, 11, 24).unwrap())));
        assert!(matches!(When::parse("20261124T090000Z", None), Some(When::Utc(_))));
        assert!(matches!(When::parse("20261124T090000", Some("Europe/Paris")), Some(When::Zoned(_, _))));
        assert!(matches!(When::parse("20261124T090000", None), Some(When::Floating(_))));
        assert_eq!(zone("/mozilla.org/20050126_1/Europe/Paris"), Some(chrono_tz::Europe::Paris));
    }

    #[test]
    fn durations_read_as_written() {
        assert_eq!(parse_duration("PT1H30M"), Some(Duration::minutes(90)));
        assert_eq!(parse_duration("-PT15M"), Some(Duration::minutes(-15)));
        assert_eq!(parse_duration("P2W"), Some(Duration::days(14)));
        assert_eq!(parse_duration("P1DT2H"), Some(Duration::hours(26)));
    }

    #[test]
    fn an_invitation_is_answered_as_the_one_invited() {
        let text = "BEGIN:VEVENT\r\nUID:x\r\nSUMMARY:Sync\r\nDTSTART:20261207T140000\r\nORGANIZER;CN=Jo Park:mailto:jo@example.com\r\nATTENDEE;PARTSTAT=ACCEPTED:mailto:jo@example.com\r\nATTENDEE;CN=Sam Ortiz;RSVP=TRUE;PARTSTAT=NEEDS-ACTION;ROLE=REQ-PARTICIPANT:MAILTO:Sam@Example.com\r\nATTENDEE;CUTYPE=ROOM;PARTSTAT=NEEDS-ACTION:mailto:room4@example.com\r\nEND:VEVENT\r\n";
        let mut ev = Event::from_component(&crate::ics::parse(text).remove(0)).unwrap();
        assert_eq!(ev.answer_of("sam@example.com"), Some(Answer::Waiting));
        assert_eq!(ev.answer_of("jo@example.com"), None, "the organizer has nothing to answer");
        assert_eq!(ev.answer_of("room4@example.com"), None, "nor has a room");
        assert_eq!(ev.answer_of("kit@example.com"), None, "nor someone not invited");
        assert!(!ev.set_answer("kit@example.com", Answer::Yes));
        assert!(ev.set_answer(" sam@example.com ", Answer::Maybe));
        assert_eq!(ev.answer_of("sam@example.com"), Some(Answer::Maybe));
        let sam = ev.comp.all("ATTENDEE").find(|p| p.value.ends_with("Sam@Example.com")).unwrap();
        assert_eq!(sam.param("PARTSTAT"), Some("TENTATIVE"));
        assert_eq!(sam.param("RSVP"), None, "answered, so no longer asked");
        assert_eq!((sam.param("CN"), sam.param("ROLE")), (Some("Sam Ortiz"), Some("REQ-PARTICIPANT")), "the rest of what's known of them stays");
        assert_eq!(ev.people().iter().find(|p| p.email.eq_ignore_ascii_case("sam@example.com")).map(|p| p.answer), Some(Answer::Maybe));
        let room = ev.comp.all("ATTENDEE").find(|p| p.value.contains("room4")).unwrap();
        assert_eq!(room.param("PARTSTAT"), Some("NEEDS-ACTION"));
        // Only the one invited as that address changes; what the server set for scheduling stays.
        let text = "BEGIN:VEVENT\r\nUID:y\r\nDTSTART:20261207T140000\r\nORGANIZER;SCHEDULE-AGENT=SERVER:mailto:jo@example.com\r\nATTENDEE;EMAIL=sam@example.com;SCHEDULE-STATUS=2.0;PARTSTAT=NEEDS-ACTION:urn:uuid:7f3a\r\nATTENDEE;PARTSTAT=NEEDS-ACTION:mailto:sammy@example.com\r\nEND:VEVENT\r\n";
        let mut ev = Event::from_component(&crate::ics::parse(text).remove(0)).unwrap();
        assert!(ev.set_answer("sam@example.com", Answer::No));
        let people: Vec<String> = ev.to_component().write().replace("\r\n ", "").lines().filter(|l| l.starts_with("ATTENDEE") || l.starts_with("ORGANIZER")).map(str::to_string).collect();
        assert_eq!(people, ["ORGANIZER;SCHEDULE-AGENT=SERVER:mailto:jo@example.com", "ATTENDEE;EMAIL=sam@example.com;SCHEDULE-STATUS=2.0;PARTSTAT=DECLINED:urn:uuid:7f3a", "ATTENDEE;PARTSTAT=NEEDS-ACTION:mailto:sammy@example.com"]);
    }

    #[test]
    fn attendees_are_the_name_or_the_address() {
        let text = "BEGIN:VEVENT\r\nUID:x\r\nSUMMARY:Sync\r\nDTSTART:20261207T140000\r\nORGANIZER;CN=Jo Park:mailto:jo@example.com\r\nATTENDEE;CN=Sam Ortiz:mailto:sam@example.com\r\nATTENDEE:mailto:kit@example.com\r\nEND:VEVENT\r\n";
        let mut ev = Event::from_component(&crate::ics::parse(text).remove(0)).unwrap();
        assert_eq!(ev.attendees(), vec!["Jo Park".to_string(), "Sam Ortiz".to_string(), "kit@example.com".to_string()]);
        assert_eq!(ev.invitees(), vec![("Sam Ortiz".into(), "sam@example.com".into()), (String::new(), "kit@example.com".into())]);
        ev.set_invitees(&[("Ada".into(), "ada@example.com".into())]);
        assert_eq!(ev.invitees(), vec![("Ada".into(), "ada@example.com".into())]);
        assert!(ev.comp.prop("ORGANIZER").is_some(), "the organizer stays");
    }

    #[test]
    fn people_with_their_answers_and_no_rooms() {
        let text = "BEGIN:VEVENT\r\nUID:x\r\nDTSTART:20261207T140000Z\r\nORGANIZER;CN=Jo Park:mailto:jo@example.com\r\nATTENDEE;CN=Jo Park;PARTSTAT=ACCEPTED:mailto:jo@example.com\r\nATTENDEE;CN=Sam Ortiz;PARTSTAT=DECLINED:mailto:sam@example.com\r\nATTENDEE;PARTSTAT=TENTATIVE;ROLE=OPT-PARTICIPANT:mailto:kit@example.com\r\nATTENDEE;CN=ada@example.com;PARTSTAT=NEEDS-ACTION:mailto:ada@example.com\r\nATTENDEE;CUTYPE=RESOURCE;CN=Room 4:mailto:room4@resource.example.com\r\nEND:VEVENT\r\n";
        let ev = Event::from_component(&crate::ics::parse(text).remove(0)).unwrap();
        let p = ev.people();
        let got: Vec<(&str, Answer, bool)> = p.iter().map(|p| (p.shown(), p.answer, p.organizer)).collect();
        assert_eq!(got, vec![("Jo Park", Answer::Yes, true), ("Sam Ortiz", Answer::No, false), ("kit@example.com", Answer::Maybe, false), ("ada@example.com", Answer::Waiting, false)]);
        assert!(p[2].optional);
        // Changing who's invited keeps the answers of those still invited, and the room.
        let mut ev = ev;
        assert_eq!(ev.invitees().len(), 4);
        ev.set_invitees(&[("Sam Ortiz".into(), "sam@example.com".into()), ("".into(), "new@example.com".into())]);
        let back = ev.to_component();
        let attendees: Vec<String> = back.all("ATTENDEE").map(|p| format!("{}|{}", p.value, p.param("PARTSTAT").unwrap_or(""))).collect();
        assert_eq!(attendees, vec!["mailto:room4@resource.example.com|", "mailto:sam@example.com|DECLINED", "mailto:new@example.com|"]);
    }

    #[test]
    fn an_event_keeps_what_it_doesnt_edit() {
        let text = "BEGIN:VEVENT\r\nUID:x\r\nSUMMARY:Old\r\nDTSTART;VALUE=DATE:20261124\r\nX-SERVER-THING:keep me\r\nBEGIN:VALARM\r\nTRIGGER:-PT10M\r\nEND:VALARM\r\nEND:VEVENT\r\n";
        let c = crate::ics::parse(text).remove(0);
        let mut ev = Event::from_component(&c).unwrap();
        assert!(ev.all_day());
        assert_eq!(ev.end, When::Date(NaiveDate::from_ymd_opt(2026, 11, 25).unwrap()));
        ev.summary = "New".into();
        let back = ev.to_component();
        assert_eq!(back.text("SUMMARY"), "New");
        assert_eq!(back.text("X-SERVER-THING"), "keep me");
        assert_eq!(back.subs("VALARM").count(), 1);
    }
}
