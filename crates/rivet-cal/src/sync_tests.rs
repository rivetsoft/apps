//! Two computers syncing one calendar, where both change the same event between syncs: no
//! change made on either is lost. Run against a small CalDAV server in this file, and (the
//! ignored test) against a real one.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use crate::caldav::{Link, Login, Synced, request, sync_inner};

/// One computer: its calendar folder and what it knows of the server.
struct Computer {
    dir: PathBuf,
    link: Link,
    login: Login,
}

impl Computer {
    fn new(tmp: &std::path::Path, name: &str, url: &str, login: &Login) -> Computer {
        let dir = tmp.join(name);
        std::fs::create_dir_all(&dir).unwrap();
        Computer { dir, link: Link { account: "test".into(), url: url.to_string(), items: HashMap::new() }, login: login.clone() }
    }

    fn sync(&mut self) -> Synced {
        sync_inner(&self.dir, &mut self.link, &self.login).unwrap()
    }

    fn read(&self, file: &str) -> String {
        std::fs::read_to_string(self.dir.join(file)).unwrap()
    }

    fn write(&self, file: &str, text: &str) {
        std::fs::write(self.dir.join(file), text).unwrap();
    }

    /// Change one line of an event, as saving it in the window would.
    fn change(&self, file: &str, from: &str, to: &str) {
        let text = self.read(file);
        assert!(text.contains(from), "{from} isn't in {text}");
        self.write(file, &text.replace(from, to));
    }

    fn files(&self) -> Vec<String> {
        let mut list: Vec<String> = std::fs::read_dir(&self.dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| n.ends_with(".ics")).collect();
        list.sort();
        list
    }
}

fn event(uid: &str, summary: &str) -> String {
    format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Rivet//Test//EN\r\nBEGIN:VEVENT\r\nUID:{uid}\r\nDTSTAMP:20261202T090000Z\r\nDTSTART:20261203T140000Z\r\nDTEND:20261203T143000Z\r\nSUMMARY:{summary}\r\nLOCATION:High Street\r\nX-RIVET-TEST:kept\r\nBEGIN:VALARM\r\nACTION:DISPLAY\r\nDESCRIPTION:Reminder\r\nTRIGGER:-PT15M\r\nEND:VALARM\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
    )
}

/// The whole story, on the calendar at url (empty, or holding only other tests' events).
fn two_computers_lose_nothing(url: &str, login: &Login) {
    let tmp = std::env::temp_dir().join(format!("rivet-cal-two-{}-{}", std::process::id(), crate::caldav::hash(url)));
    let _ = std::fs::remove_dir_all(&tmp);
    let (mut a, mut b) = (Computer::new(&tmp, "a", url, login), Computer::new(&tmp, "b", url, login));
    let uid = format!("two-{}", std::process::id());
    let file = format!("{uid}.ics");
    b.sync();
    let others = b.files().len();

    // Made on one, it reaches the other.
    a.write(&file, &event(&uid, "Dentist"));
    assert_eq!(a.sync().up, 1);
    assert_eq!(b.sync().down, 1);
    assert!(b.dir.join(".rivet-synced").join(&file).is_file(), "the version both have is kept");

    // Each changes a different field: both changes stay, on both, with what Rivet doesn't use.
    a.change(&file, "SUMMARY:Dentist", "SUMMARY:Dentist at ten");
    b.change(&file, "LOCATION:High Street", "LOCATION:12 Mill Lane");
    assert_eq!(a.sync().up, 1);
    let s = b.sync();
    assert_eq!((s.merged, s.copies), (1, 0), "{s:?}");
    assert_eq!(a.sync().down, 1);
    for c in [&a, &b] {
        let text = c.read(&file);
        for line in ["SUMMARY:Dentist at ten", "LOCATION:12 Mill Lane", "X-RIVET-TEST:kept", "TRIGGER:-PT15M"] {
            assert!(text.contains(line), "{line} isn't in {text}");
        }
    }
    assert_eq!((a.sync(), b.sync()), (Synced::default(), Synced::default()), "settled: nothing goes round again");
    assert_eq!(b.files().len(), others + 1);

    // Both change the same field, and one another field too: the server's name is kept with the
    // other field's change, and the second computer's version is a second event on both.
    a.change(&file, "SUMMARY:Dentist at ten", "SUMMARY:Hygienist");
    b.change(&file, "SUMMARY:Dentist at ten", "SUMMARY:Dentist at noon");
    b.change(&file, "LOCATION:12 Mill Lane", "LOCATION:Room 2");
    assert_eq!(a.sync().up, 1);
    let s = b.sync();
    assert_eq!((s.merged, s.copies), (1, 1), "{s:?}");
    assert_eq!(a.sync().down, 2, "the merged event and the copy");
    assert_eq!(a.files(), b.files());
    assert_eq!(b.files().len(), others + 2);
    for c in [&a, &b] {
        let text = c.read(&file);
        assert!(text.contains("SUMMARY:Hygienist") && text.contains("LOCATION:Room 2"), "{text}");
        let copy = c.files().into_iter().map(|f| c.read(&f)).find(|t| t.contains(&format!("X-RIVET-CONFLICT-OF:{uid}"))).expect("the copy");
        assert!(copy.contains("SUMMARY:Dentist at noon (conflict\\, ") && copy.contains("LOCATION:Room 2") && copy.contains("X-RIVET-TEST:kept"), "{copy}");
    }
    assert_eq!((a.sync(), b.sync()), (Synced::default(), Synced::default()), "settled");

    // The same event made on both before either synced: the second is kept as a copy too.
    let same = format!("same-{}", std::process::id());
    a.write(&format!("{same}.ics"), &event(&same, "Made on the first"));
    b.write(&format!("{same}.ics"), &event(&same, "Made on the second"));
    assert_eq!(a.sync().up, 1);
    let s = b.sync();
    assert_eq!((s.merged, s.copies), (0, 1), "{s:?}");
    assert!(b.read(&format!("{same}.ics")).contains("SUMMARY:Made on the first"));
    assert!(b.files().into_iter().map(|f| b.read(&f)).any(|t| t.contains("SUMMARY:Made on the second (conflict\\, ")));
    assert_eq!(a.sync().down, 1);

    // A copy is an event like any other: deleted on one, it goes from the other.
    for f in b.files() {
        if b.read(&f).contains("X-RIVET-CONFLICT-OF:") || f.starts_with(&same) || f == file {
            std::fs::remove_file(b.dir.join(f)).unwrap();
        }
    }
    assert_eq!(b.sync().removed, 4);
    assert_eq!(a.sync(), Synced { removed: 4, ..Synced::default() }, "what was deleted elsewhere is not sent back");
    assert_eq!((a.sync(), b.sync()), (Synced::default(), Synced::default()), "and stays deleted");
    assert_eq!((a.files().len(), b.files().len()), (others, others));
    let _ = std::fs::remove_dir_all(&tmp);
}

/// A CalDAV server with one calendar, enough of one for a sync: listing, multiget, and events
/// read, written and deleted under If-Match and If-None-Match. Gives the calendar's address.
fn serve() -> String {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/cal/", listener.local_addr().unwrap());
    // Each event's path, with its version and text.
    let events: Arc<Mutex<HashMap<String, (u32, String)>>> = Arc::default();
    std::thread::spawn(move || {
        let mut version = 0;
        for stream in listener.incoming().flatten() {
            let mut reader = BufReader::new(stream);
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            let mut first = line.split_whitespace();
            let (method, path) = (first.next().unwrap_or("").to_string(), first.next().unwrap_or("").to_string());
            let mut headers: HashMap<String, String> = HashMap::new();
            loop {
                line.clear();
                reader.read_line(&mut line).unwrap();
                match line.trim().split_once(':') {
                    Some((k, v)) => headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string()),
                    None => break,
                };
            }
            if headers.contains_key("expect") {
                reader.get_mut().write_all(b"HTTP/1.1 100 Continue\r\n\r\n").unwrap();
            }
            let mut body = vec![0; headers.get("content-length").and_then(|n| n.parse().ok()).unwrap_or(0)];
            reader.read_exact(&mut body).unwrap();
            let body = String::from_utf8_lossy(&body).into_owned();
            let mut events = events.lock().unwrap();
            let tag = |v: u32| format!("\"v{v}\"");
            // Whether the request's conditions hold for what's there.
            let allowed = match events.get(&path) {
                Some((v, _)) => !headers.contains_key("if-none-match") && headers.get("if-match").is_none_or(|m| *m == tag(*v)),
                None => !headers.contains_key("if-match"),
            };
            let item = |path: &str, v: u32, data: Option<&str>| {
                let data = data.map(|d| format!("<c:calendar-data>{}</c:calendar-data>", crate::xml::escape(d))).unwrap_or_default();
                format!("<d:response><d:href>{path}</d:href><d:propstat><d:prop><d:getetag>{}</d:getetag>{data}</d:prop></d:propstat></d:response>", crate::xml::escape(&tag(v)))
            };
            let many = |inside: String| (207, String::new(), format!("<?xml version=\"1.0\"?><d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\">{inside}</d:multistatus>"));
            let (status, etag, mut answer) = match method.as_str() {
                "PROPFIND" => many(format!("<d:response><d:href>/cal/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/></d:resourcetype></d:prop></d:propstat></d:response>{}", events.iter().map(|(p, (v, _))| item(p, *v, None)).collect::<String>())),
                "REPORT" => many(body.split("<d:href>").skip(1).filter_map(|h| h.split('<').next()).filter_map(|p| events.get(p).map(|(v, t)| item(p, *v, Some(t)))).collect()),
                "GET" => match events.get(&path) {
                    Some((v, t)) => (200, tag(*v), t.clone()),
                    None => (404, String::new(), String::new()),
                },
                "PUT" | "DELETE" if !allowed => (412, String::new(), String::new()),
                "PUT" if body.contains("X-REFUSE") => (403, String::new(), String::new()),
                "PUT" => {
                    version += 1;
                    events.insert(path, (version, body));
                    (201, tag(version), String::new())
                }
                "DELETE" => (if events.remove(&path).is_some() { 204 } else { 404 }, String::new(), String::new()),
                _ => (405, String::new(), String::new()),
            };
            // An event holding X-CUT-LISTING cuts the listing short after the calendar itself.
            if method == "PROPFIND" && events.values().any(|(_, t)| t.contains("X-CUT-LISTING")) {
                answer.truncate(answer.find("</d:response>").map_or(0, |i| i + 13));
            }
            let etag = if etag.is_empty() { String::new() } else { format!("ETag: {etag}\r\n") };
            let _ = reader.get_mut().write_all(format!("HTTP/1.1 {status} Answer\r\n{etag}Content-Length: {}\r\nConnection: close\r\n\r\n{answer}", answer.len()).as_bytes());
        }
    });
    url
}

#[test]
fn two_computers_changing_one_event_lose_nothing() {
    two_computers_lose_nothing(&serve(), &Login::default());
}

/// An invitation answered here while the organizer moved it: the answer reaches the server (where
/// a server that schedules tells the organizer), and the move comes down.
fn an_answer_goes_up_beside_the_organizers_change(url: &str, login: &Login) {
    let tmp = std::env::temp_dir().join(format!("rivet-cal-answer-{}-{}", std::process::id(), crate::caldav::hash(url)));
    let _ = std::fs::remove_dir_all(&tmp);
    let (mut organizer, mut me) = (Computer::new(&tmp, "organizer", url, login), Computer::new(&tmp, "me", url, login));
    let uid = format!("answer-{}", std::process::id());
    let file = format!("{uid}.ics");
    let invite = event(&uid, "Planning").replace("X-RIVET-TEST:kept\r\n", "ORGANIZER;CN=Jo Park:mailto:jo@example.com\r\nATTENDEE;CN=Sam Ortiz;PARTSTAT=NEEDS-ACTION;RSVP=TRUE:mailto:sam@example.com\r\nATTENDEE;PARTSTAT=NEEDS-ACTION:mailto:kit@example.com\r\n");
    organizer.write(&file, &invite);
    organizer.sync();
    me.sync();
    let mut store = crate::Store::open(&tmp);
    assert!(store.answer(&me.dir, &uid, "sam@example.com", crate::Answer::Yes).unwrap());
    organizer.change(&file, "SUMMARY:Planning", "SUMMARY:Planning, moved");
    organizer.sync();
    me.sync();
    organizer.sync();
    for c in [&organizer, &me] {
        let ev = crate::ics::parse(&c.read(&file))[0].subs("VEVENT").find_map(crate::Event::from_component).unwrap();
        assert_eq!((ev.summary.as_str(), ev.answer_of("sam@example.com"), ev.answer_of("kit@example.com")), ("Planning, moved", Some(crate::Answer::Yes), Some(crate::Answer::Waiting)));
    }
    assert!(me.files().iter().all(|f| *f == file || !me.read(f).contains(&uid)), "no conflict copy");
    // Made a repeating one, then one occurrence declined here: it goes up as that occurrence's
    // own part, and the series keeps its answer.
    organizer.change(&file, "DTEND:20261203T143000Z\r\n", "DTEND:20261203T143000Z\r\nRRULE:FREQ=DAILY;COUNT=3\r\n");
    organizer.sync();
    me.sync();
    let mut store = crate::Store::open(&tmp);
    let second = crate::When::Utc(chrono::DateTime::parse_from_rfc3339("2026-12-04T14:00:00Z").unwrap().to_utc());
    assert!(store.answer_one(&me.dir, &uid, &second, "sam@example.com", crate::Answer::No).unwrap());
    me.sync();
    organizer.sync();
    let parts: Vec<(bool, Option<crate::Answer>)> = crate::ics::parse(&organizer.read(&file))[0].subs("VEVENT").filter_map(crate::Event::from_component).map(|e| (e.recurrence_id == Some(second.clone()), e.answer_of("sam@example.com"))).collect();
    assert_eq!(parts, [(false, Some(crate::Answer::Yes)), (true, Some(crate::Answer::No))]);
    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn an_answer_and_the_organizers_change_both_stay() {
    an_answer_goes_up_beside_the_organizers_change(&serve(), &Login::default());
}

#[test]
fn an_event_the_server_turns_down_does_not_hold_up_the_others() {
    let url = serve();
    let tmp = std::env::temp_dir().join(format!("rivet-cal-refused-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let (mut a, mut b) = (Computer::new(&tmp, "a", &url, &Login::default()), Computer::new(&tmp, "b", &url, &Login::default()));
    b.write("theirs.ics", &event("theirs", "From the other computer"));
    b.sync();
    a.write("bad.ics", &event("bad", "Turned down").replace("X-RIVET-TEST", "X-REFUSE"));
    assert!(sync_inner(&a.dir, &mut a.link, &a.login).is_err());
    assert_eq!(a.files(), ["bad.ics", "theirs.ics"], "what's on the server still comes down, and ours stays");
    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn a_listing_cut_short_or_a_file_unread_deletes_nothing() {
    let url = serve();
    let tmp = std::env::temp_dir().join(format!("rivet-cal-cut-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let (mut a, mut b) = (Computer::new(&tmp, "a", &url, &Login::default()), Computer::new(&tmp, "b", &url, &Login::default()));
    a.write("keep.ics", &event("keep", "Kept"));
    a.write("other.ics", &event("other", "Other"));
    a.sync();
    b.sync();
    // A file here that can't be read isn't taken for one deleted here.
    std::fs::write(b.dir.join("other.ics"), b"BEGIN:VCALENDAR\r\n\xff\r\n").unwrap();
    assert_eq!(b.sync().removed, 0);
    assert_eq!(a.sync(), Synced::default(), "still on the server");
    // A listing cut short isn't taken for events deleted there.
    b.write("cut.ics", &event("cut", "Cuts the listing").replace("X-RIVET-TEST", "X-CUT-LISTING"));
    b.sync();
    assert!(sync_inner(&a.dir, &mut a.link, &a.login).is_err());
    assert_eq!(a.files(), ["keep.ics", "other.ics"]);
    let _ = std::fs::remove_dir_all(&tmp);
}

/// Against a real CalDAV server: RIVET_CAL_E2E_URL is a calendar's address (made if the server
/// makes calendars when asked), signed in to with RIVET_CAL_E2E_USER and RIVET_CAL_E2E_PASS, or
/// with RIVET_CAL_E2E_TOKEN (a Burrow Bubble computer's token). Never a calendar anyone uses.
#[test]
#[ignore]
fn two_computers_changing_one_event_lose_nothing_on_a_real_server() {
    let url = std::env::var("RIVET_CAL_E2E_URL").unwrap();
    let var = |name: &str| std::env::var(name).unwrap_or_default();
    let login = Login { user: var("RIVET_CAL_E2E_USER"), pass: var("RIVET_CAL_E2E_PASS"), token: var("RIVET_CAL_E2E_TOKEN"), reach: None };
    let _ = request("MKCALENDAR", &url, &login, &[], None);
    two_computers_lose_nothing(&url, &login);
    an_answer_goes_up_beside_the_organizers_change(&url, &login);
}
