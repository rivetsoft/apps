//! Two computers syncing one address book, where both change the same contact between syncs: no
//! change made on either is lost. Run against small stand-ins for a CardDAV server, Google's
//! People API and Microsoft Graph, in this file.

use std::collections::{BTreeMap, HashMap};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};

use rivet_accounts::Provider;
use rivet_accounts::http::Login;
use serde_json::{Value, json};

use crate::accounts::Account;
use crate::sync::{Link, Synced, sync_with};

/// One computer: its address book folder and what it knows of the server.
struct Computer {
    dir: PathBuf,
    link: Link,
    acct: Account,
    login: Login,
}

impl Computer {
    fn new(tmp: &Path, name: &str, url: &str, provider: Option<Provider>, login: &Login) -> Computer {
        let dir = tmp.join(name);
        std::fs::create_dir_all(&dir).unwrap();
        let acct = Account { id: "test".into(), provider, ..Default::default() };
        Computer { dir, link: Link { account: "test".into(), url: url.to_string(), items: HashMap::new() }, acct, login: login.clone() }
    }

    fn sync(&mut self) -> Synced {
        let s = sync_with(&self.dir, &self.acct, &self.login, &mut self.link).unwrap();
        // What's kept between syncs is the file, so read it back as the next sync would.
        crate::sync::save_link(&self.dir, &self.link).unwrap();
        self.link = crate::sync::link(&self.dir).unwrap();
        s
    }

    fn read(&self, file: &str) -> String {
        std::fs::read_to_string(self.dir.join(file)).unwrap()
    }

    fn files(&self) -> Vec<String> {
        let mut list: Vec<String> = std::fs::read_dir(&self.dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| n.ends_with(".vcf")).collect();
        list.sort();
        list
    }

    /// The file holding a line.
    fn with(&self, line: &str) -> String {
        self.files().into_iter().find(|f| self.read(f).contains(line)).unwrap_or_else(|| panic!("no contact has {line}: {:?}", self.files().iter().map(|f| self.read(f)).collect::<Vec<_>>()))
    }

    /// Change one line of a contact, as saving it in the window would.
    fn change(&self, file: &str, from: &str, to: &str) {
        let text = self.read(file);
        assert!(text.contains(from), "{from} isn't in {text}");
        std::fs::write(self.dir.join(file), text.replace(from, to)).unwrap();
    }
}

fn contact(uid: &str) -> String {
    format!("BEGIN:VCARD\r\nVERSION:3.0\r\nUID:{uid}\r\nFN:Ada Lovelace\r\nN:Lovelace;Ada;;;\r\nEMAIL;TYPE=WORK:ada@example.com\r\nORG:Analytical Engines\r\nTITLE:Analyst\r\nNOTE:Met at the conference\r\nX-RIVET-TEST:kept\r\nEND:VCARD\r\n")
}

/// The whole story, on an empty address book at url. `everything` is whether the server keeps
/// every property of a card (CardDAV does; Google and Microsoft keep the fields they have).
fn two_computers_lose_nothing(name: &str, url: &str, provider: Option<Provider>, login: &Login, everything: bool) {
    let tmp = std::env::temp_dir().join(format!("rivet-card-two-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let (mut a, mut b) = (Computer::new(&tmp, "a", url, provider, login), Computer::new(&tmp, "b", url, provider, login));
    assert_eq!(b.sync(), Synced::default());

    // Made on one, it reaches the other.
    std::fs::write(a.dir.join("ada.vcf"), contact("ada")).unwrap();
    assert_eq!(a.sync().up, 1);
    assert_eq!(b.sync().down, 1);
    let fb = b.with("FN:Ada Lovelace");
    assert!(b.dir.join(".rivet-synced").join(&fb).is_file(), "the version both have is kept");
    assert!(b.read(&fb).contains("TITLE:Analyst") && b.read(&fb).contains("NOTE:Met at the conference"));
    assert_eq!(b.read(&fb).contains("X-RIVET-TEST:kept"), everything);

    // Each changes a different field: both changes stay, on both, with what Rivet doesn't use.
    a.change("ada.vcf", "TITLE:Analyst", "TITLE:Engineer");
    b.change(&fb, "NOTE:Met at the conference", "NOTE:Lunch on Fridays");
    assert_eq!(a.sync().up, 1);
    let s = b.sync();
    assert_eq!((s.merged, s.copies), (1, 0), "{s:?}");
    assert_eq!(a.sync().down, 1);
    for (c, f) in [(&a, "ada.vcf"), (&b, fb.as_str())] {
        let text = c.read(f);
        for line in ["TITLE:Engineer", "NOTE:Lunch on Fridays", "ada@example.com"] {
            assert!(text.contains(line), "{line} isn't in {text}");
        }
    }
    assert!(a.read("ada.vcf").contains("X-RIVET-TEST:kept") && a.read("ada.vcf").contains("UID:ada"), "what the server has no field for stays here");
    assert_eq!((a.sync(), b.sync()), (Synced::default(), Synced::default()), "settled: nothing goes round again");

    // Both change the same field, and one another field too: the server's title is kept with
    // the other field's change, and the second computer's version is a second contact on both.
    a.change("ada.vcf", "TITLE:Engineer", "TITLE:Director");
    b.change(&fb, "TITLE:Engineer", "TITLE:Manager");
    b.change(&fb, "NOTE:Lunch on Fridays", "NOTE:Lunch on Mondays");
    assert_eq!(a.sync().up, 1);
    let s = b.sync();
    assert_eq!((s.merged, s.copies), (1, 1), "{s:?}");
    assert_eq!(a.sync().down, 2, "the merged contact and the copy");
    assert_eq!((a.files().len(), b.files().len()), (2, 2));
    for (c, f) in [(&a, "ada.vcf"), (&b, fb.as_str())] {
        let text = c.read(f);
        assert!(text.contains("TITLE:Director") && text.contains("NOTE:Lunch on Mondays"), "{text}");
        let copy = c.read(&c.with("(conflict\\, "));
        assert!(copy.contains("TITLE:Manager") && copy.contains("NOTE:Lunch on Mondays"), "{copy}");
    }
    assert_eq!((a.sync(), b.sync()), (Synced::default(), Synced::default()), "settled");

    // The same contact made on both before either synced: the second is kept as a copy too.
    if everything {
        std::fs::write(a.dir.join("same.vcf"), contact("same").replace("Ada Lovelace", "Made on the first")).unwrap();
        std::fs::write(b.dir.join("same.vcf"), contact("same").replace("Ada Lovelace", "Made on the second")).unwrap();
        assert_eq!(a.sync().up, 1);
        let s = b.sync();
        assert_eq!((s.merged, s.copies), (0, 1), "{s:?}");
        assert!(b.read("same.vcf").contains("FN:Made on the first"));
        b.with("FN:Made on the second (conflict\\, ");
        assert_eq!(a.sync().down, 1);
        assert_eq!(a.files().len(), b.files().len());
    }

    // A copy is a contact like any other: deleted on one, it goes from the other.
    let n = b.files().len();
    for f in b.files() {
        std::fs::remove_file(b.dir.join(f)).unwrap();
    }
    assert_eq!(b.sync().removed, n);
    assert_eq!(a.sync().removed, n);
    assert!(a.files().is_empty());
    assert_eq!((a.sync(), b.sync()), (Synced::default(), Synced::default()), "settled");
    let _ = std::fs::remove_dir_all(&tmp);
}

type Answer = (u16, Vec<(String, String)>, String);

/// A small HTTP server on a port of its own: each request is handed to `answer` as its method,
/// path (with the query), headers and body. Gives its address.
fn listen(mut answer: impl FnMut(&str, &str, &HashMap<String, String>, &str) -> Answer + Send + 'static) -> String {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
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
            let (status, extra, text) = answer(&method, &path, &headers, &String::from_utf8_lossy(&body));
            let extra: String = extra.iter().map(|(k, v)| format!("{k}: {v}\r\n")).collect();
            let _ = reader.get_mut().write_all(format!("HTTP/1.1 {status} Answer\r\n{extra}Content-Length: {}\r\nConnection: close\r\n\r\n{text}", text.len()).as_bytes());
        }
    });
    url
}

fn bearer(headers: &HashMap<String, String>) -> bool {
    headers.get("authorization").is_some_and(|a| a == "Bearer stand-in-token")
}

/// A CardDAV server with one address book: listing, and contacts read, written and deleted
/// under If-Match and If-None-Match. Gives the address book's address.
fn carddav() -> String {
    let mut cards: BTreeMap<String, (u32, String)> = BTreeMap::new();
    let mut version = 0;
    let base = listen(move |method, path, headers, body| {
        let tag = |v: u32| format!("\"v{v}\"");
        let allowed = match cards.get(path) {
            Some((v, _)) => !headers.contains_key("if-none-match") && headers.get("if-match").is_none_or(|m| *m == tag(*v)),
            None => !headers.contains_key("if-match"),
        };
        let item = |path: &str, v: u32| format!("<d:response><d:href>{path}</d:href><d:propstat><d:prop><d:getetag>{}</d:getetag></d:prop></d:propstat></d:response>", rivet_accounts::xml::escape(&tag(v)));
        let many = |inside: String| (207, Vec::new(), format!("<?xml version=\"1.0\"?><d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:carddav\">{inside}</d:multistatus>"));
        match method {
            "PROPFIND" if path == "/book/" => {
                many(format!("<d:response><d:href>/book/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/><c:addressbook/></d:resourcetype><d:displayname>Friends</d:displayname></d:prop></d:propstat></d:response>{}", cards.iter().map(|(p, (v, _))| item(p, *v)).collect::<String>()))
            }
            "PROPFIND" if path == "/" => many("<d:response><d:href>/</d:href><d:propstat><d:prop><d:current-user-principal><d:href>/me/</d:href></d:current-user-principal></d:prop></d:propstat></d:response>".into()),
            "PROPFIND" if path == "/me/" => many("<d:response><d:href>/me/</d:href><d:propstat><d:prop><c:addressbook-home-set><d:href>/book/</d:href></c:addressbook-home-set></d:prop></d:propstat></d:response>".into()),
            "PROPFIND" => match cards.get(path) {
                Some((v, _)) => many(item(path, *v)),
                None => (404, Vec::new(), String::new()),
            },
            "GET" => match cards.get(path) {
                Some((v, t)) => (200, vec![("ETag".into(), tag(*v))], t.clone()),
                None => (404, Vec::new(), String::new()),
            },
            "PUT" | "DELETE" if !allowed => (412, Vec::new(), String::new()),
            "PUT" => {
                version += 1;
                cards.insert(path.to_string(), (version, body.to_string()));
                (201, vec![("ETag".into(), tag(version))], String::new())
            }
            "DELETE" => (if cards.remove(path).is_some() { 204 } else { 404 }, Vec::new(), String::new()),
            _ => (405, Vec::new(), String::new()),
        }
    });
    format!("{base}/book/")
}

fn json_answer(status: u16, v: Value) -> Answer {
    (status, vec![("Content-Type".into(), "application/json".into())], v.to_string())
}

/// Google's People API, enough of it for a sync: the list of connections, and people read,
/// made, updated (refused when the ETag sent is out of date) and deleted. Gives its address.
fn google() -> String {
    let mut people: BTreeMap<String, Value> = BTreeMap::new();
    let mut n = 0;
    let base = listen(move |method, path, headers, body| {
        if !bearer(headers) {
            return json_answer(401, json!({}));
        }
        let path = path.strip_prefix("/v1/").unwrap_or(path);
        let (route, _query) = path.split_once('?').unwrap_or((path, ""));
        n += 1;
        let etag = format!("e{n}");
        let sent: Value = serde_json::from_str(body).unwrap_or(Value::Null);
        match (method, route) {
            ("GET", "people/me/connections") => json_answer(200, json!({ "connections": people.values().map(|p| json!({ "resourceName": p["resourceName"], "etag": p["etag"] })).collect::<Vec<_>>() })),
            ("POST", "people:createContact") => {
                let name = format!("people/c{n}");
                let mut p = sent;
                p["resourceName"] = json!(name);
                p["etag"] = json!(etag);
                people.insert(name, p.clone());
                json_answer(200, p)
            }
            ("PATCH", r) if r.ends_with(":updateContact") => {
                let name = r.trim_end_matches(":updateContact");
                let Some(p) = people.get_mut(name) else { return json_answer(404, json!({})) };
                if p["etag"] != sent["etag"] {
                    return json_answer(400, json!({ "error": { "code": 400, "status": "FAILED_PRECONDITION" } }));
                }
                let mut q = sent;
                q["resourceName"] = json!(name);
                q["etag"] = json!(etag);
                *p = q.clone();
                json_answer(200, q)
            }
            ("DELETE", r) if r.ends_with(":deleteContact") => match people.remove(r.trim_end_matches(":deleteContact")) {
                Some(_) => json_answer(200, json!({})),
                None => json_answer(404, json!({})),
            },
            ("GET", name) => match people.get(name) {
                Some(p) => json_answer(200, p.clone()),
                None => json_answer(404, json!({})),
            },
            _ => json_answer(405, json!({})),
        }
    });
    format!("{base}/v1")
}

/// Microsoft Graph's contacts, enough of them for a sync: listed, read, made, changed (a PATCH
/// changes the fields it names) and deleted. Ids hold characters an address has to encode.
fn graph() -> String {
    let mut contacts: BTreeMap<String, Value> = BTreeMap::new();
    let mut n = 0;
    let base = listen(move |method, path, headers, body| {
        if !bearer(headers) {
            return json_answer(401, json!({}));
        }
        let (route, _query) = path.split_once('?').unwrap_or((path, ""));
        let Some(rest) = route.strip_prefix("/v1.0/me/contacts") else { return json_answer(404, json!({})) };
        let id = rivet_xdg::places::percent_decode(rest.trim_start_matches('/'));
        n += 1;
        let key = format!("k{n}");
        let sent: Value = serde_json::from_str(body).unwrap_or(Value::Null);
        match (method, id.is_empty()) {
            ("GET", true) => json_answer(200, json!({ "value": contacts.values().map(|c| json!({ "id": c["id"], "changeKey": c["changeKey"] })).collect::<Vec<_>>() })),
            ("POST", true) => {
                let id = format!("AAMk/{n}+=");
                let mut c = sent;
                c["id"] = json!(id);
                c["changeKey"] = json!(key);
                contacts.insert(id, c.clone());
                json_answer(201, c)
            }
            ("GET", false) => match contacts.get(&id) {
                Some(c) => json_answer(200, c.clone()),
                None => json_answer(404, json!({})),
            },
            ("PATCH", false) => {
                let Some(c) = contacts.get_mut(&id) else { return json_answer(404, json!({})) };
                for (k, v) in sent.as_object().into_iter().flatten() {
                    c[k] = v.clone();
                }
                c["changeKey"] = json!(key);
                json_answer(200, c.clone())
            }
            ("DELETE", false) => match contacts.remove(&id) {
                Some(_) => (204, Vec::new(), String::new()),
                None => json_answer(404, json!({})),
            },
            _ => json_answer(405, json!({})),
        }
    });
    format!("{base}/v1.0/me")
}

fn token() -> Login {
    Login { token: "stand-in-token".into(), ..Default::default() }
}

#[test]
fn two_computers_changing_one_contact_lose_nothing_on_carddav() {
    two_computers_lose_nothing("carddav", &carddav(), None, &Login::default(), true);
}

#[test]
fn two_computers_changing_one_contact_lose_nothing_at_google() {
    two_computers_lose_nothing("google", &google(), Some(Provider::Google), &token(), false);
}

#[test]
fn two_computers_changing_one_contact_lose_nothing_at_microsoft() {
    two_computers_lose_nothing("graph", &graph(), Some(Provider::Microsoft), &token(), false);
}

#[test]
fn a_sign_in_the_server_turns_down_is_said_so() {
    let tmp = std::env::temp_dir().join(format!("rivet-card-refused-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let mut c = Computer::new(&tmp, "a", &google(), Some(Provider::Google), &Login { token: "old".into(), ..Default::default() });
    let e = sync_with(&c.dir, &c.acct, &c.login, &mut c.link).unwrap_err();
    assert!(crate::sync::needs_sign_in(&e), "{e}");
    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn an_account_s_address_books_are_found_from_the_server_s_address() {
    let book = carddav();
    let root = book.trim_end_matches("book/");
    assert_eq!(crate::carddav::discover(root, &Login::default()).unwrap(), vec![(book.clone(), "Friends".to_string())]);
    assert_eq!(crate::carddav::discover(&book, &Login::default()).unwrap(), vec![(book, "Friends".to_string())]);
}
