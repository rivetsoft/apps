//! An event changed on two computers since they last agreed: both changes are kept. What each
//! side changed is found against the version they both started from, field by field (a field
//! is an iCalendar property; the start and end together are one), and a change to one field on
//! one side and to another on the other both stay. Properties Rivet doesn't use are fields like
//! any other, so they are merged and kept the same way.
//!
//! When both changed the same field, or no common version is known and the two differ, the
//! event keeps the server's value there and this computer's whole version is kept as a second
//! event, named for the computer and the day: "Dentist (conflict, Laptop, 2026-12-04)". The
//! copy is an event of its own, so it reaches every device and is deleted like any other.

use crate::ics::{self, Component, Prop};

/// What the event is now, and this computer's version when it had to be kept apart.
#[derive(Clone, Debug, PartialEq)]
pub struct Merged {
    /// The event's file. The server's text itself when nothing from here was added to it.
    pub text: String,
    /// This computer's version as an event of its own: its file name and text.
    pub copy: Option<(String, String)>,
}

/// Times a program writes on every save, which say nothing about what a person changed.
const BOOKKEEPING: [&str; 4] = ["DTSTAMP", "LAST-MODIFIED", "SEQUENCE", "CREATED"];

/// Properties an event has several of. Each one is merged on its own: one added or taken out
/// on either side stays so.
const LISTS: [&str; 9] = ["EXDATE", "RDATE", "ATTENDEE", "ATTACH", "CATEGORIES", "COMMENT", "CONTACT", "RELATED-TO", "RESOURCES"];

/// The field a property belongs to: its name, with the start, the end and the length as one,
/// so an event moved on one side and lengthened on the other can't end before it starts.
fn field(name: &str) -> &str {
    match name {
        "DTSTART" | "DTEND" | "DURATION" => "DTSTART",
        n => n,
    }
}

/// A property with its parameters in one order, so the same thing written two ways is equal.
fn plain(p: &Prop) -> Prop {
    let mut p = p.clone();
    p.params.sort();
    p
}

/// A field's properties in a component, each value of a date list on its own.
fn values(c: &Component, f: &str) -> Vec<Prop> {
    let mut out = Vec::new();
    for p in c.props.iter().filter(|p| field(&p.name) == f) {
        if matches!(p.name.as_str(), "EXDATE" | "RDATE") && p.value.contains(',') {
            out.extend(p.value.split(',').map(|v| plain(&Prop { value: v.to_string(), ..p.clone() })));
        } else {
            out.push(plain(p));
        }
    }
    out
}

/// What tells one of a list's properties from another: who an attendee is, else all of it.
fn key(p: &Prop) -> String {
    match p.name.as_str() {
        "ATTENDEE" => p.value.to_ascii_lowercase(),
        _ => Component { name: String::new(), props: vec![p.clone()], subs: Vec::new() }.write(),
    }
}

/// One list merged: each entry by its key, as a field is. Whether an entry changed two ways.
fn merge_list<T: Clone + PartialEq>(base: &[T], here: &[T], there: &[T], key: impl Fn(&T) -> String) -> (Vec<T>, bool) {
    let find = |list: &[T], k: &str| list.iter().find(|x| key(x) == k).cloned();
    let mut out = Vec::new();
    let mut clash = false;
    let mut seen = std::collections::HashSet::new();
    for x in there.iter().chain(here) {
        let k = key(x);
        if !seen.insert(k.clone()) {
            continue;
        }
        let (b, h, t) = (find(base, &k), find(here, &k), find(there, &k));
        let keep = if h == t || h == b {
            t
        } else if t == b {
            h
        } else {
            clash = true;
            t.or(h)
        };
        out.extend(keep);
    }
    (out, clash)
}

/// One event (or one changed occurrence) merged. Whether a field changed two ways, where the
/// server's is kept.
fn merge_event(base: Option<&Component>, here: &Component, there: &Component) -> (Component, bool) {
    let mut out = Component::new(&there.name);
    let mut clash = false;
    let mut done = std::collections::HashSet::new();
    for p in there.props.iter().chain(&here.props) {
        let f = field(&p.name);
        if BOOKKEEPING.contains(&f) || !done.insert(f.to_string()) {
            continue;
        }
        let (h, t) = (values(here, f), values(there, f));
        let b = base.map(|b| values(b, f));
        let keep = if h == t || b.as_ref() == Some(&h) {
            t
        } else if b.as_ref() == Some(&t) {
            h
        } else if let Some(b) = b.filter(|_| LISTS.contains(&f)) {
            let (list, c) = merge_list(&b, &h, &t, key);
            clash |= c;
            list
        } else {
            clash = true;
            t
        };
        out.props.extend(keep);
    }
    // The later of each side's times, and the higher count of changes.
    for name in BOOKKEEPING {
        let of = |c: &Component| c.prop(name).cloned();
        let later = match (of(here), of(there)) {
            (Some(h), Some(t)) if name == "SEQUENCE" => Some(if h.value.parse::<u64>().unwrap_or(0) > t.value.parse::<u64>().unwrap_or(0) { h } else { t }),
            (Some(h), Some(t)) if name != "CREATED" && h.value.len() == t.value.len() && h.value > t.value => Some(h),
            (h, t) => t.or(h),
        };
        out.props.extend(later);
    }
    // What's inside it (its reminders), as a list.
    let (h, t) = (&here.subs, &there.subs);
    out.subs = match base {
        _ if h == t => t.clone(),
        Some(b) => {
            let (list, c) = merge_list(&b.subs, h, t, Component::write);
            clash |= c;
            list
        }
        None => {
            clash = true;
            t.clone()
        }
    };
    (out, clash)
}

/// The same but for the times a save writes, and the order things are written in.
fn same(a: &Component, b: &Component) -> bool {
    let strip = |c: &Component| {
        let mut props: Vec<Prop> = c.props.iter().filter(|p| !BOOKKEEPING.contains(&p.name.as_str())).flat_map(|p| values(&Component { name: String::new(), props: vec![p.clone()], subs: Vec::new() }, field(&p.name))).collect();
        props.sort_by(|a, b| (&a.name, &a.value, &a.params).cmp(&(&b.name, &b.value, &b.params)));
        (props, c.subs.clone())
    };
    strip(a) == strip(b)
}

/// A file's calendar, and its events by the occurrence each one is (the event itself: "").
/// None when it isn't a calendar file or two of its events are the same occurrence.
fn read(text: &str) -> Option<(Component, Vec<(String, Component)>)> {
    let mut wrapper = ics::parse(text).into_iter().find(|c| c.name == "VCALENDAR")?;
    let events: Vec<(String, Component)> = wrapper.subs.iter().filter(|c| c.name == "VEVENT").map(|c| (c.prop("RECURRENCE-ID").map(|p| p.value.clone()).unwrap_or_default(), c.clone())).collect();
    wrapper.subs.retain(|c| c.name != "VEVENT");
    let mut keys: Vec<&String> = events.iter().map(|(k, _)| k).collect();
    keys.sort();
    keys.dedup();
    (keys.len() == events.len() && !events.is_empty()).then_some((wrapper, events))
}

/// Merge this computer's version of an event's file with the server's, which both came from
/// the base (None when no version both had is known). The device and the day name the copy,
/// if one is needed.
pub fn merge(base: Option<&str>, here: &str, there: &str, device: &str, day: &str) -> Merged {
    let theirs = Merged { text: there.to_string(), copy: None };
    if here == there {
        return theirs;
    }
    // A file here that can't be read holds nothing to keep; a server's that can't is left to
    // the server, with this computer's kept apart.
    let Some((mine, h)) = read(here) else { return theirs };
    let Some((wrapper, t)) = read(there) else { return Merged { copy: copy_of(here, device, day), ..theirs } };
    let b = base.and_then(read).map(|(_, b)| b);
    let find = |list: &[(String, Component)], k: &str| list.iter().find(|(x, _)| x == k).map(|(_, c)| c.clone());
    let mut events: Vec<Component> = Vec::new();
    let mut clash = false;
    let mut seen = std::collections::HashSet::new();
    for (k, _) in t.iter().chain(&h) {
        if !seen.insert(k.clone()) {
            continue;
        }
        let was = b.as_ref().and_then(|b| find(b, k));
        match (find(&h, k), find(&t, k)) {
            (Some(h), Some(t)) => {
                let (ev, c) = merge_event(was.as_ref(), &h, &t);
                clash |= c;
                events.push(ev);
            }
            // Taken out here: gone, unless the server changed it since.
            (None, Some(t)) => {
                if !was.is_some_and(|w| same(&w, &t)) {
                    events.push(t);
                }
            }
            // Taken out on the server: gone, unless it changed here since.
            (Some(h), None) => {
                if !was.is_some_and(|w| same(&w, &h)) {
                    events.push(h);
                }
            }
            (None, None) => {}
        }
    }
    let theirs_too = events.len() == t.len() && events.iter().zip(&t).all(|(a, (_, b))| same(a, b));
    let ours_too = events.len() == h.len() && events.iter().all(|e| h.iter().any(|(_, x)| same(e, x)));
    let copy = if clash && !ours_too { copy_of(here, device, day) } else { None };
    if theirs_too {
        return Merged { copy, ..theirs };
    }
    // The server's calendar around the events, with any time zone only this side names.
    let mut out = wrapper;
    for c in mine.subs {
        let zone = |c: &Component| (c.name.clone(), c.prop("TZID").map(|p| p.value.clone()));
        if !out.subs.iter().any(|x| zone(x) == zone(&c)) {
            out.subs.push(c);
        }
    }
    out.subs.extend(events);
    Merged { text: out.write(), copy }
}

/// This computer's version as an event of its own: a new UID, the computer and the day in its
/// name, and the event it's a copy of noted. Its guests are kept but not as guests, so no
/// server sends them an invitation to the copy.
fn copy_of(here: &str, device: &str, day: &str) -> Option<(String, String)> {
    let mut cal = ics::parse(here).into_iter().find(|c| c.name == "VCALENDAR")?;
    let uid = crate::event::new_uid();
    let device = if device.trim().is_empty() { rivet_i18n::t!("conflict-device") } else { device.trim() };
    for ev in cal.subs.iter_mut().filter(|c| c.name == "VEVENT") {
        let of = ev.text("UID");
        let summary = ev.text("SUMMARY");
        ev.set(Prop::new("UID", uid.clone()));
        let title = if summary.is_empty() { rivet_i18n::t!("conflict-untitled") } else { summary.as_str() };
        ev.set_text("SUMMARY", &rivet_i18n::t!("conflict-title", title = title, device = device, day = day));
        ev.set(Prop::new("X-RIVET-CONFLICT-OF", of));
        for p in ev.props.iter_mut().filter(|p| matches!(p.name.as_str(), "ATTENDEE" | "ORGANIZER")) {
            p.name = format!("X-RIVET-{}", p.name);
        }
    }
    Some((crate::store::file_name(&uid), cal.write()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(lines: &[&str]) -> String {
        let mut out = String::from("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Rivet//Test//EN\r\nBEGIN:VEVENT\r\nUID:one\r\n");
        for l in lines {
            out.push_str(l);
            out.push_str("\r\n");
        }
        out.push_str("END:VEVENT\r\nEND:VCALENDAR\r\n");
        out
    }

    const BASE: [&str; 6] = ["DTSTAMP:20261201T090000Z", "DTSTART:20261203T140000Z", "DTEND:20261203T143000Z", "SUMMARY:Dentist", "LOCATION:High Street", "X-COLOR:teal"];

    /// The event with some of its lines changed, taken out (an empty value) or added.
    fn with(change: &[(&str, &str)]) -> String {
        let mut lines: Vec<String> = BASE.iter().map(|l| change.iter().find(|(name, _)| l.starts_with(&format!("{name}:"))).map_or(l.to_string(), |(name, v)| format!("{name}:{v}"))).filter(|l| !l.ends_with(':')).collect();
        lines.extend(change.iter().filter(|(name, _)| !BASE.iter().any(|l| l.starts_with(&format!("{name}:")))).map(|(name, v)| format!("{name}:{v}")));
        file(&lines.iter().map(String::as_str).collect::<Vec<_>>())
    }

    fn merged(base: Option<&str>, here: &str, there: &str) -> Merged {
        merge(base, here, there, "Laptop", "2026-12-04")
    }

    fn event(text: &str) -> Component {
        read(text).unwrap().1.remove(0).1
    }

    #[test]
    fn different_fields_changed_on_each_side_both_stay() {
        let base = with(&[]);
        let here = with(&[("SUMMARY", "Dentist: bring the forms"), ("DTSTAMP", "20261204T100000Z")]);
        let there = with(&[("LOCATION", "12 Mill Lane"), ("DTSTAMP", "20261204T090000Z")]);
        let m = merged(Some(&base), &here, &there);
        assert_eq!(m.copy, None);
        let ev = event(&m.text);
        assert_eq!((ev.text("SUMMARY").as_str(), ev.text("LOCATION").as_str()), ("Dentist: bring the forms", "12 Mill Lane"));
        assert_eq!(ev.text("DTSTAMP"), "20261204T100000Z", "the later of the two times");
        assert_eq!(ev.text("X-COLOR"), "teal");
    }

    #[test]
    fn the_same_field_changed_two_ways_keeps_this_computers_as_a_copy() {
        let base = with(&[]);
        let here = with(&[("SUMMARY", "Dentist (moved)"), ("LOCATION", "12 Mill Lane")]);
        let there = with(&[("SUMMARY", "Hygienist")]);
        let m = merged(Some(&base), &here, &there);
        let ev = event(&m.text);
        // The server's where both changed, with what only this side changed.
        assert_eq!((ev.text("SUMMARY").as_str(), ev.text("LOCATION").as_str()), ("Hygienist", "12 Mill Lane"));
        let (name, copy) = m.copy.expect("a copy");
        let c = event(&copy);
        assert_eq!(c.text("SUMMARY"), "Dentist (moved) (conflict, Laptop, 2026-12-04)");
        assert_eq!(c.text("LOCATION"), "12 Mill Lane");
        assert_eq!(c.text("X-RIVET-CONFLICT-OF"), "one");
        assert_ne!(c.text("UID"), "one");
        assert_eq!(name, crate::store::file_name(&c.text("UID")));
    }

    #[test]
    fn the_same_change_on_both_sides_is_no_conflict() {
        let base = with(&[]);
        let there = with(&[("SUMMARY", "Hygienist")]);
        let here = with(&[("SUMMARY", "Hygienist"), ("DTSTAMP", "20261204T100000Z")]);
        assert_eq!(merged(Some(&base), &here, &there), Merged { text: there.clone(), copy: None });
    }

    #[test]
    fn only_a_saves_times_differing_takes_the_servers() {
        let base = with(&[]);
        let here = with(&[("DTSTAMP", "20261204T100000Z")]);
        let there = with(&[("SUMMARY", "Hygienist")]);
        assert_eq!(merged(Some(&base), &here, &there), Merged { text: there.clone(), copy: None });
    }

    #[test]
    fn with_no_common_version_fields_that_differ_keep_a_copy() {
        let here = with(&[("SUMMARY", "Dentist (moved)")]);
        let there = with(&[("LOCATION", "12 Mill Lane")]);
        let m = merged(None, &here, &there);
        assert_eq!(m.text, there, "the server's, as nothing says which side changed");
        assert_eq!(event(&m.copy.unwrap().1).text("SUMMARY"), "Dentist (moved) (conflict, Laptop, 2026-12-04)");
        // The same but for a save's times: nothing to keep apart.
        assert_eq!(merged(None, &with(&[("DTSTAMP", "20261204T100000Z")]), &with(&[])).copy, None);
    }

    #[test]
    fn moved_here_and_lengthened_there_is_one_field() {
        let base = with(&[]);
        let here = with(&[("DTSTART", "20261203T160000Z"), ("DTEND", "20261203T163000Z")]);
        let there = with(&[("DTEND", "20261203T150000Z")]);
        let m = merged(Some(&base), &here, &there);
        let ev = event(&m.text);
        assert_eq!((ev.text("DTSTART").as_str(), ev.text("DTEND").as_str()), ("20261203T140000Z", "20261203T150000Z"));
        assert_eq!(event(&m.copy.unwrap().1).text("DTSTART"), "20261203T160000Z");
    }

    #[test]
    fn a_field_taken_out_on_one_side_and_one_added_on_the_other() {
        let base = with(&[]);
        let here = with(&[("LOCATION", "")]);
        let there = with(&[("DESCRIPTION", "Bring the forms")]);
        let m = merged(Some(&base), &here, &there);
        assert_eq!(m.copy, None);
        let ev = event(&m.text);
        assert_eq!((ev.prop("LOCATION"), ev.text("DESCRIPTION").as_str()), (None, "Bring the forms"));
    }

    #[test]
    fn properties_rivet_doesnt_use_are_merged_and_kept() {
        let alarm = |at: &str| format!("BEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER:{at}\r\nEND:VALARM");
        let ev = |summary: &str, color: &str, alarms: &[&str]| {
            let mut l = vec![BASE[0].to_string(), BASE[1].into(), BASE[2].into(), format!("SUMMARY:{summary}"), format!("X-COLOR:{color}"), "X-APPLE-TRAVEL-ADVISORY-BEHAVIOR:AUTOMATIC".into()];
            l.extend(alarms.iter().map(|a| alarm(a)));
            file(&l.iter().map(String::as_str).collect::<Vec<_>>())
        };
        let m = merged(Some(&ev("Dentist", "teal", &["-PT15M"])), &ev("Dentist", "plum", &["-PT15M"]), &ev("Hygienist", "teal", &["-PT15M", "-PT1H"]));
        assert_eq!(m.copy, None);
        let got = event(&m.text);
        assert_eq!((got.text("X-COLOR").as_str(), got.text("SUMMARY").as_str(), got.text("X-APPLE-TRAVEL-ADVISORY-BEHAVIOR").as_str()), ("plum", "Hygienist", "AUTOMATIC"));
        assert_eq!(got.subs.len(), 2, "both reminders");
    }

    #[test]
    fn an_occurrence_deleted_on_each_side_stays_deleted_on_both() {
        let repeat = |ex: &[&str]| {
            let mut l: Vec<String> = BASE.iter().map(|s| s.to_string()).collect();
            l.push("RRULE:FREQ=WEEKLY".into());
            l.extend(ex.iter().map(|x| format!("EXDATE:{x}")));
            file(&l.iter().map(String::as_str).collect::<Vec<_>>())
        };
        let m = merged(Some(&repeat(&["20261210T140000Z"])), &repeat(&["20261210T140000Z", "20261217T140000Z"]), &repeat(&["20261210T140000Z,20261224T140000Z"]));
        assert_eq!(m.copy, None);
        let ev = event(&m.text);
        let mut ex: Vec<&str> = ev.all("EXDATE").map(|p| p.value.as_str()).collect();
        ex.sort();
        assert_eq!(ex, ["20261210T140000Z", "20261217T140000Z", "20261224T140000Z"]);
    }

    #[test]
    fn one_occurrence_changed_here_and_the_series_there() {
        let series = |summary: &str, moved: Option<&str>| {
            let mut t = file(&[BASE[0], BASE[1], BASE[2], &format!("SUMMARY:{summary}"), "RRULE:FREQ=WEEKLY"]);
            if let Some(to) = moved {
                t = t.replace("END:VCALENDAR\r\n", &format!("BEGIN:VEVENT\r\nUID:one\r\nRECURRENCE-ID:20261210T140000Z\r\nDTSTART:{to}\r\nDTEND:20261210T173000Z\r\nSUMMARY:{summary}\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"));
            }
            t
        };
        let m = merged(Some(&series("Dentist", None)), &series("Dentist", Some("20261210T170000Z")), &series("Hygienist", None));
        assert_eq!(m.copy, None);
        let events = read(&m.text).unwrap().1;
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].1.text("SUMMARY"), "Hygienist");
        assert_eq!((events[1].0.as_str(), events[1].1.text("DTSTART").as_str()), ("20261210T140000Z", "20261210T170000Z"));
    }

    #[test]
    fn a_copys_guests_are_kept_but_not_invited() {
        let guests = |summary: &str| file(&[BASE[0], BASE[1], BASE[2], &format!("SUMMARY:{summary}"), "ORGANIZER:mailto:sam@example.org", "ATTENDEE;PARTSTAT=ACCEPTED:mailto:kit@example.org"]);
        let m = merged(Some(&guests("Dentist")), &guests("Mine"), &guests("Theirs"));
        let copy = m.copy.unwrap().1;
        assert!(copy.contains("X-RIVET-ATTENDEE;PARTSTAT=ACCEPTED:mailto:kit@example.org") && copy.contains("X-RIVET-ORGANIZER:mailto:sam@example.org"), "{copy}");
        assert!(!copy.contains("\r\nATTENDEE") && !copy.contains("\r\nORGANIZER"));
        assert_eq!(m.text, guests("Theirs"));
    }

    #[test]
    fn a_guests_answer_there_and_a_guest_added_here_both_stay() {
        let guests = |list: &[&str]| {
            let mut l: Vec<String> = BASE.iter().map(|s| s.to_string()).collect();
            l.extend(list.iter().map(|g| format!("ATTENDEE;{g}")));
            file(&l.iter().map(String::as_str).collect::<Vec<_>>())
        };
        let m = merged(Some(&guests(&["PARTSTAT=NEEDS-ACTION:mailto:kit@example.org"])), &guests(&["PARTSTAT=NEEDS-ACTION:mailto:kit@example.org", "PARTSTAT=NEEDS-ACTION:mailto:ash@example.org"]), &guests(&["PARTSTAT=ACCEPTED:mailto:kit@example.org"]));
        assert_eq!(m.copy, None);
        assert!(m.text.contains("ATTENDEE;PARTSTAT=ACCEPTED:mailto:kit@example.org") && m.text.contains("mailto:ash@example.org"), "{}", m.text);
    }

    #[test]
    fn a_servers_file_that_cant_be_read_keeps_this_computers_apart() {
        let m = merged(None, &with(&[("SUMMARY", "Mine")]), "not a calendar");
        assert_eq!(m.text, "not a calendar");
        assert!(m.copy.is_some());
    }
}
