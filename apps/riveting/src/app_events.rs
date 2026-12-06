//! Routines that start when something happens in an app connected through Composio (an app
//! event), while the Rivets run on a Rivet Cloud server whose owner turned app events on. The
//! server makes each one's trigger at Composio with the owner's project key, which the window
//! never holds or asks for: the window reads what the routines list says (`events`, and
//! `app_events`: whether they're on and whether this device may make one), the person's connected
//! apps from the server's Composio overview and an app's kinds of event, and sends what the
//! editor made. A server from before app events sends neither, and the window stays as it was.

use rivet_cloud_client::Server;
use rivet_integrations::Integration;
use rivet_integrations::composio::{self, triggers::Field, triggers::FieldKind};
use rivet_team::routines::Run;
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

/// What the server says of app events for this person and device.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct May {
    pub on: bool,
    /// Why they're off, in the server's words.
    pub said: String,
    /// This device may make, change and delete routines that start with one.
    pub make: bool,
    pub per_minute: u64,
    pub per_hour: u64,
}

impl May {
    /// From the routines list's `app_events`, or None from a server without them.
    pub fn of(v: &Value) -> Option<May> {
        v.get("on")?;
        let said = v["said"].as_str().filter(|s| !s.is_empty()).unwrap_or("This server's owner hasn't turned on app events.");
        Some(May { on: v["on"] == true, said: said.into(), make: v["make"] == true, per_minute: v["limits"]["per_minute"].as_u64().unwrap_or(6), per_hour: v["limits"]["per_hour"].as_u64().unwrap_or(30) })
    }

    /// The editor offers "When something happens in an app" for a new routine.
    pub fn offer(&self) -> bool {
        self.on && self.make
    }
}

/// Whether the editor shows its When choice for a new routine: only while the Rivets run on a
/// server that has app events on, to a device that may make one. Otherwise nothing of app events
/// shows, and a server from before them leaves the editor as it was.
pub(crate) fn when_choice(on_cloud: bool, may: Option<&May>, new_routine: bool) -> bool {
    on_cloud && new_routine && may.is_some_and(May::offer)
}

/// What a routine's row offers on this device, in order: Pause or Resume anywhere, and Edit… and
/// Delete… where the server allows them. No Run Now, as there's no event to give it.
pub(crate) fn actions(may: Option<&May>, r: &EventRoutine) -> Vec<&'static str> {
    let mut out = vec![if r.running() { "Pause" } else { "Resume" }];
    if may.is_some_and(|m| m.make) {
        out.extend(["Edit…", "Delete…"]);
    }
    out
}

/// Whether a routine that starts with an app event runs, and when it doesn't, why.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum State {
    On,
    Paused,
    /// Paused itself after too many runs in an hour.
    Capped,
    /// Composio stopped it, such as when its sign-in expired.
    Stopped,
    Disconnected,
    /// App events were turned off on the server.
    Off,
}

impl State {
    fn parse(s: &str) -> Option<State> {
        Some(match s {
            "on" => State::On,
            "paused" => State::Paused,
            "capped" => State::Capped,
            "stopped" => State::Stopped,
            "disconnected" => State::Disconnected,
            "off" => State::Off,
            _ => return None,
        })
    }

    /// Its chip in the list, when it isn't running.
    pub fn chip(self) -> Option<&'static str> {
        match self {
            State::On => None,
            State::Paused | State::Capped => Some("Paused"),
            State::Stopped => Some("Stopped"),
            State::Disconnected => Some("Disconnected"),
            State::Off => Some("Off"),
        }
    }
}

/// A routine that starts with an app event, as the server lists it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct EventRoutine {
    pub id: String,
    pub rivet: String,
    pub name: String,
    pub instruction: String,
    /// The app by Composio's slug, and its name.
    pub app: String,
    pub app_name: String,
    /// The kind of event by Composio's slug, and its name as shown.
    pub event: String,
    pub event_name: String,
    pub config: Value,
    /// What starts it: "When Gmail: New Gmail Message Received".
    pub words: String,
    pub state: State,
    /// Why it isn't running, in the server's words, or empty.
    pub said: String,
    pub runs: Vec<Run>,
}

impl EventRoutine {
    pub fn of(v: &Value) -> Option<EventRoutine> {
        let text = |k: &str| v[k].as_str().unwrap_or_default().to_string();
        let (app_name, event_name) = (text("app_name"), text("event_name"));
        let words = if text("words").is_empty() { format!("When {app_name}: {event_name}") } else { text("words") };
        Some(EventRoutine {
            id: v["id"].as_str().filter(|s| !s.is_empty())?.to_string(),
            rivet: text("rivet"),
            name: text("name"),
            instruction: text("instruction"),
            app: text("app"),
            app_name,
            event: text("event"),
            event_name,
            config: v["config"].clone(),
            words,
            state: State::parse(v["state"].as_str()?)?,
            said: text("said"),
            runs: v["runs"].as_array().map(|a| a.iter().filter_map(Run::from_json).collect()).unwrap_or_default(),
        })
    }

    /// Its runs' key, as its run lines in the chat carry it.
    pub fn key(&self) -> String {
        format!("event:{}", self.id)
    }

    pub fn running(&self) -> bool {
        self.state == State::On
    }
}

/// The routines that start with an app event and what the server says of them, from the
/// routines list: None for app events from a server without them.
pub(crate) fn of_list(v: &Value) -> (Vec<EventRoutine>, Option<May>) {
    (v["events"].as_array().map(|a| a.iter().filter_map(EventRoutine::of).collect()).unwrap_or_default(), May::of(&v["app_events"]))
}

/// One kind of event an app has that a routine can start with, and its settings.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Kind {
    pub slug: String,
    /// Composio's name, with " Trigger" trimmed from the end.
    pub name: String,
    pub description: String,
    pub fields: Vec<Field>,
}

fn field_of(v: &Value) -> Option<Field> {
    let kind = match v["kind"].as_str()? {
        "text" => FieldKind::Text,
        "number" => FieldKind::Number { whole: v["whole"] == true, min: v["min"].as_f64(), max: v["max"].as_f64() },
        "yesno" => FieldKind::YesNo,
        "choice" => FieldKind::Choice(v["choices"].as_array()?.iter().filter_map(Value::as_str).map(str::to_string).collect()),
        _ => return None,
    };
    let name = v["name"].as_str().filter(|s| !s.is_empty())?.to_string();
    let label = v["label"].as_str().filter(|s| !s.is_empty()).unwrap_or(&name).to_string();
    Some(Field { name, label, hint: v["hint"].as_str().unwrap_or_default().to_string(), kind, required: v["required"] == true, default: v["default"].clone() })
}

pub(crate) fn kind_of(v: &Value) -> Option<Kind> {
    let name = v["name"].as_str().unwrap_or_default();
    let name = name.strip_suffix(" Trigger").unwrap_or(name).trim().to_string();
    Some(Kind { slug: v["slug"].as_str().filter(|s| !s.is_empty())?.to_string(), name, description: v["description"].as_str().unwrap_or_default().to_string(), fields: v["fields"].as_array().map(|a| a.iter().filter_map(field_of).collect()).unwrap_or_default() })
}

/// The kinds of event an app has, as the server reads them from Composio.
pub(crate) fn read_kinds(server: &Server, app: &str) -> Result<Vec<Kind>, String> {
    let v = server.call("GET", &format!("/api/v1/composio/apps/{}/events", crate::remote::encoded(app)), None)?;
    Ok(v["events"].as_array().map(|a| a.iter().filter_map(kind_of).collect()).unwrap_or_default())
}

/// The person's apps connected through the server's Composio with an account, which are the
/// ones that can have app events.
pub(crate) fn read_apps(server: &Server) -> Result<Vec<Integration>, String> {
    let o = crate::integrations_view::composio_view::server::read_overview(server)?.ok_or("Your Rivet Cloud server has no apps through Composio.")?;
    Ok(o.apps.into_iter().filter(|a| a.source == composio::APP_SOURCE && !a.account.is_empty()).collect())
}

/// Saves a routine that starts with an app event: a new one, or the one with `id`.
pub(crate) fn save(server: &Server, id: Option<&str>, body: Value) -> Result<Value, String> {
    match id {
        Some(id) => server.call("PATCH", &path(id), Some(body)),
        None => server.call("POST", "/api/v1/riveting/app-events", Some(body)),
    }
}

/// Where one routine that starts with an app event is changed and deleted.
pub(crate) fn path(id: &str) -> String {
    format!("/api/v1/riveting/app-events/{}", crate::remote::encoded(id))
}

/// The editor's When when it's an app event: the app, its kind of event and that kind's
/// settings as typed or picked.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Form {
    pub app: String,
    pub event: String,
    /// Text, numbers and choices as written, by the setting's key.
    pub text: BTreeMap<String, String>,
    /// Yes or no settings, by key.
    pub yes: BTreeMap<String, bool>,
}

impl Form {
    /// The form for a routine already made, its settings as the server keeps them.
    pub fn of(r: &EventRoutine) -> Form {
        let mut f = Form { app: r.app.clone(), event: r.event.clone(), ..Default::default() };
        for (k, v) in r.config.as_object().into_iter().flatten() {
            match v {
                Value::Bool(b) => {
                    f.yes.insert(k.clone(), *b);
                }
                Value::String(s) => {
                    f.text.insert(k.clone(), s.clone());
                }
                Value::Number(n) => {
                    f.text.insert(k.clone(), n.to_string());
                }
                _ => {}
            }
        }
        f
    }

    /// Picks another kind of event: its settings start over, from what Composio fills in.
    pub fn pick(&mut self, kind: &Kind) {
        self.event = kind.slug.clone();
        self.text.clear();
        self.yes.clear();
        self.fill(kind);
    }

    /// Gives each of `kind`'s settings not set yet what Composio fills in when it's left out: a
    /// yes or no, a number or a choice. A text stays empty, so it reads as left out.
    pub fn fill(&mut self, kind: &Kind) {
        for f in &kind.fields {
            match &f.kind {
                FieldKind::YesNo => {
                    self.yes.entry(f.name.clone()).or_insert(f.default.as_bool().unwrap_or(false));
                }
                FieldKind::Number { .. } => {
                    self.text.entry(f.name.clone()).or_insert_with(|| f.default.as_f64().map(|n| json!(n).to_string().trim_end_matches(".0").to_string()).unwrap_or_default());
                }
                FieldKind::Choice(c) => {
                    let first = if f.required { c.first().cloned().unwrap_or_default() } else { String::new() };
                    self.text.entry(f.name.clone()).or_insert_with(|| f.default.as_str().filter(|d| c.iter().any(|x| x == d)).map(str::to_string).unwrap_or(first));
                }
                FieldKind::Text | FieldKind::Other => {}
            }
        }
    }

    /// The settings as the server takes them: what's left empty is left out, and a number that
    /// isn't one goes as written, for the server to say which to check.
    pub fn config(&self, kind: &Kind) -> Value {
        let mut out = Map::new();
        for f in &kind.fields {
            let typed = self.text.get(&f.name).map(|s| s.trim()).unwrap_or_default();
            let v = match &f.kind {
                FieldKind::YesNo => json!(self.yes.get(&f.name).copied().unwrap_or(false)),
                FieldKind::Other => continue,
                _ if typed.is_empty() => continue,
                FieldKind::Number { whole, .. } => match typed.parse::<f64>() {
                    Ok(n) if *whole && n.fract() == 0.0 => json!(n as i64),
                    Ok(n) => json!(n),
                    Err(_) => json!(typed),
                },
                FieldKind::Text | FieldKind::Choice(_) => json!(typed),
            };
            out.insert(f.name.clone(), v);
        }
        Value::Object(out)
    }

    /// What the editor sends to make or change the routine.
    pub fn body(&self, kind: &Kind, rivet: &str, name: &str, instruction: &str) -> Value {
        json!({ "rivet": rivet, "name": name.trim(), "instruction": instruction.trim(), "app": self.app, "event": kind.slug, "config": self.config(kind) })
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Read, Write};
    use std::sync::{Arc, Mutex};

    pub(crate) fn gmail_kind() -> Value {
        json!({ "slug": "GMAIL_NEW_GMAIL_MESSAGE", "name": "New Gmail Message Received", "description": "Triggers when a new message arrives.", "fields": [
            { "name": "query", "label": "Query", "hint": "Gmail search, such as from:someone.", "kind": "text", "required": false, "default": null },
            { "name": "max", "label": "Most at once", "hint": "", "kind": "number", "whole": true, "min": 1.0, "max": 50.0, "required": false, "default": 10 },
            { "name": "spam", "label": "Include spam", "hint": "", "kind": "yesno", "required": false, "default": false },
            { "name": "box", "label": "Mailbox", "hint": "", "kind": "choice", "choices": ["INBOX", "SENT"], "required": true, "default": null },
            { "name": "ids", "label": "Label ids", "kind": "list" },
        ] })
    }

    /// The Rivet Cloud API for routines and app events as far as the window uses it, in memory:
    /// what apps#328's server answers, with one connected app, Gmail. \`events\` false answers as a
    /// server from before app events; \`make\` false as a phone's pairing would be told.
    struct StandIn {
        url: String,
        sent: Arc<Mutex<Vec<(String, String, Value)>>>,
    }

    impl StandIn {
        fn start(events: bool, on: bool, make: bool) -> StandIn {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let url = format!("http://{}", listener.local_addr().unwrap());
            let sent: Arc<Mutex<Vec<(String, String, Value)>>> = Arc::default();
            let log = sent.clone();
            std::thread::spawn(move || {
                let mut list: Vec<Value> = Vec::new();
                for stream in listener.incoming() {
                    let Ok(stream) = stream else { return };
                    let mut reader = BufReader::new(stream.try_clone().unwrap());
                    let mut first = String::new();
                    reader.read_line(&mut first).unwrap();
                    let mut length = 0;
                    loop {
                        let mut line = String::new();
                        reader.read_line(&mut line).unwrap();
                        if line.trim_end().is_empty() {
                            break;
                        }
                        if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                            length = v.trim().parse().unwrap();
                        }
                    }
                    let mut body = vec![0; length];
                    reader.read_exact(&mut body).unwrap();
                    let body: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
                    let mut words = first.split_whitespace();
                    let (method, path) = (words.next().unwrap_or_default().to_string(), words.next().unwrap_or_default().to_string());
                    log.lock().unwrap().push((method.clone(), path.clone(), body.clone()));
                    let (status, answer) = match (method.as_str(), path.as_str()) {
                        ("GET", "/api/v1/riveting/routines") if events => (
                            200,
                            json!({ "routines": [], "hooks": [], "proposals": [], "events": list, "app_events": { "key": true, "on": on, "said": if on { Value::Null } else { json!("This server's owner hasn't turned on app events.") }, "make": make, "limits": { "per_minute": 6, "per_hour": 30 } } }),
                        ),
                        ("GET", "/api/v1/riveting/routines") => (200, json!({ "routines": [], "hooks": [], "proposals": [] })),
                        ("GET", "/api/v1/composio") => (
                            200,
                            json!({ "key": true, "can": { "key": false, "change": make }, "connected": [
                            { "id": "gmail", "slug": "gmail", "name": "Gmail", "who": "all", "rivets": [], "changes": "ask", "account": true, "state": { "status": "active", "name": "sam@example.org", "connected": true } },
                            { "id": "hacker-news", "slug": "hackernews", "name": "Hacker News", "who": "all", "rivets": [], "changes": "ask", "account": false },
                        ] }),
                        ),
                        ("GET", "/api/v1/composio/apps/gmail/events") => (200, json!({ "events": [gmail_kind()] })),
                        ("POST", "/api/v1/riveting/app-events") if !make => (403, json!({ "error": "Make one from a paired computer." })),
                        ("POST", "/api/v1/riveting/app-events") if !on => (409, json!({ "error": "This server's owner hasn't turned on app events." })),
                        ("POST", "/api/v1/riveting/app-events") => {
                            let id = format!("r{}", list.len() + 1);
                            list.push(json!({ "id": id, "rivet": body["rivet"], "name": body["name"], "instruction": body["instruction"], "app": body["app"], "app_name": "Gmail", "event": body["event"], "event_name": "New Gmail Message Received", "config": body["config"], "words": "When Gmail: New Gmail Message Received", "state": "on", "paused": false, "said": "", "created": 1, "runs": [] }));
                            (201, json!({ "id": id }))
                        }
                        ("PATCH", p) if p.starts_with("/api/v1/riveting/app-events/") => {
                            let id = p.rsplit('/').next().unwrap_or_default();
                            match list.iter_mut().find(|r| r["id"] == id) {
                                Some(r) if body.get("paused").is_some() => {
                                    r["state"] = json!(if body["paused"] == true { "paused" } else { "on" });
                                    (204, Value::Null)
                                }
                                Some(r) => {
                                    for k in ["rivet", "name", "instruction", "config"] {
                                        r[k] = body[k].clone();
                                    }
                                    (204, Value::Null)
                                }
                                None => (404, json!({ "error": "Not found." })),
                            }
                        }
                        ("DELETE", p) if p.starts_with("/api/v1/riveting/app-events/") => {
                            let id = p.rsplit('/').next().unwrap_or_default().to_string();
                            list.retain(|r| r["id"] != id.as_str());
                            (204, Value::Null)
                        }
                        _ => (404, json!({ "error": "Not found." })),
                    };
                    let text = if answer.is_null() { String::new() } else { answer.to_string() };
                    let reply = format!("HTTP/1.1 {status} X\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{text}", text.len());
                    let _ = (&stream).write_all(reply.as_bytes());
                }
            });
            StandIn { url, sent }
        }

        fn server(&self) -> Server {
            Server::with_token(&self.url, "token-for-a-check").unwrap()
        }
    }

    #[test]
    fn the_routines_list_reads_app_events_and_an_older_server_has_none() {
        let (events, may) = of_list(&json!({ "routines": [], "hooks": [], "proposals": [] }));
        assert!(events.is_empty() && may.is_none(), "a server from before app events");
        assert!(!when_choice(true, may.as_ref(), true), "so the editor stays as it was");
        let v = json!({ "events": [
            { "id": "e1", "rivet": "nova", "name": "Morning mail", "app": "gmail", "app_name": "Gmail", "event": "GMAIL_NEW_GMAIL_MESSAGE", "event_name": "New Gmail Message Received", "config": { "query": "from:jo" }, "words": "When Gmail: New Gmail Message Received", "state": "capped", "said": "Paused after 30 runs in an hour. Check what started them, then resume it.", "runs": [{ "at": 5, "due": 5, "outcome": "done" }] },
            { "id": "e2", "rivet": "ada", "app_name": "Gmail", "event_name": "New Gmail Message Received", "state": "disconnected", "said": "" },
            { "id": "e3", "state": "someday" },
        ], "app_events": { "key": true, "on": true, "said": null, "make": true, "limits": { "per_minute": 6, "per_hour": 30 } } });
        let (events, may) = of_list(&v);
        assert_eq!(events.len(), 2, "a state the window doesn't know is left out");
        assert_eq!((events[0].words.as_str(), events[0].state, events[0].runs.len(), events[0].key()), ("When Gmail: New Gmail Message Received", State::Capped, 1, "event:e1".to_string()));
        assert_eq!(events[1].words, "When Gmail: New Gmail Message Received", "the words are made when a server leaves them out");
        assert_eq!((State::Capped.chip(), State::Disconnected.chip(), State::On.chip()), (Some("Paused"), Some("Disconnected"), None));
        assert!(may.as_ref().unwrap().offer());
        let off = May::of(&json!({ "key": true, "on": false, "said": "This server's owner hasn't turned on app events.", "make": true })).unwrap();
        assert_eq!((off.offer(), off.said.as_str()), (false, "This server's owner hasn't turned on app events."));
    }

    #[test]
    fn the_choice_shows_only_on_a_server_with_app_events_on_to_a_device_that_may_make_one() {
        let may = |on: bool, make: bool| May { on, make, said: String::new(), per_minute: 6, per_hour: 30 };
        assert!(when_choice(true, Some(&may(true, true)), true));
        assert!(!when_choice(false, Some(&may(true, true)), true), "with the Rivets on this computer, nothing shows");
        assert!(!when_choice(true, Some(&may(false, true)), true), "off on the server");
        assert!(!when_choice(true, Some(&may(true, false)), true), "a device that may not make one");
        assert!(!when_choice(true, Some(&may(true, true)), false), "a routine already made keeps how it starts");
        assert!(!when_choice(true, None, true), "an older server");
    }

    #[test]
    fn a_device_is_offered_only_what_the_server_allows_it() {
        let r = EventRoutine::of(&json!({ "id": "e1", "state": "on" })).unwrap();
        let computer = May { on: true, make: true, ..Default::default() };
        let phone = May { on: true, make: false, ..Default::default() };
        assert_eq!(actions(Some(&computer), &r), vec!["Pause", "Edit…", "Delete…"]);
        assert_eq!(actions(Some(&phone), &r), vec!["Pause"], "pausing works anywhere; changing and deleting don't");
        let stopped = EventRoutine { state: State::Stopped, ..r };
        assert_eq!(actions(Some(&phone), &stopped), vec!["Resume"]);
        assert!(!actions(Some(&computer), &stopped).contains(&"Run Now"), "no Run Now, as there's no event to give it");
    }

    #[test]
    fn the_settings_form_sends_what_the_server_takes() {
        let kind = kind_of(&gmail_kind()).unwrap();
        assert_eq!(kind.fields.len(), 4, "a setting a form can't draw is left out");
        let mut f = Form { app: "gmail".into(), ..Default::default() };
        f.pick(&kind);
        assert_eq!((f.text["max"].as_str(), f.yes["spam"], f.text["box"].as_str()), ("10", false, "INBOX"), "what Composio fills in, and a required choice's first");
        assert!(!f.text.contains_key("query"), "a text stays empty");
        assert_eq!(f.config(&kind), json!({ "max": 10, "spam": false, "box": "INBOX" }));
        f.text.insert("query".into(), "  from:jo  ".into());
        f.text.insert("max".into(), "many".into());
        assert_eq!(f.config(&kind)["query"], "from:jo");
        assert_eq!(f.config(&kind)["max"], "many", "a number that isn't one goes as written, for the server to say which to check");
        let body = f.body(&kind, "nova", " Morning mail ", "Sum it up.");
        assert_eq!((body["name"].as_str(), body["event"].as_str(), body["app"].as_str()), (Some("Morning mail"), Some("GMAIL_NEW_GMAIL_MESSAGE"), Some("gmail")));
        let r = EventRoutine::of(&json!({ "id": "e1", "app": "gmail", "event": "GMAIL_NEW_GMAIL_MESSAGE", "config": { "query": "from:jo", "max": 5, "spam": true }, "state": "on" })).unwrap();
        let back = Form::of(&r);
        assert_eq!((back.text["query"].as_str(), back.text["max"].as_str(), back.yes["spam"]), ("from:jo", "5", true), "a routine's settings come back into the form");
    }

    #[test]
    fn an_event_routine_saved_from_the_window_is_the_one_the_server_lists() {
        let s = StandIn::start(true, true, true);
        let server = s.server();
        let apps = read_apps(&server).unwrap();
        assert_eq!(apps.iter().map(|a| a.entry.as_str()).collect::<Vec<_>>(), vec!["gmail"], "only apps with an account can have events");
        let kinds = read_kinds(&server, "gmail").unwrap();
        let mut f = Form { app: "gmail".into(), ..Default::default() };
        f.pick(&kinds[0]);
        f.text.insert("query".into(), "from:lilia@example.com".into());
        let id = save(&server, None, f.body(&kinds[0], "nova", "Venue replies", "Add what they said to the plan.")).unwrap()["id"].as_str().map(str::to_string);
        let id = id.unwrap();
        let (events, may) = of_list(&server.call("GET", "/api/v1/riveting/routines", None).unwrap());
        assert!(may.unwrap().offer());
        assert_eq!(events.len(), 1);
        let r = &events[0];
        assert_eq!((r.id.as_str(), r.rivet.as_str(), r.name.as_str(), r.words.as_str()), (id.as_str(), "nova", "Venue replies", "When Gmail: New Gmail Message Received"));
        assert_eq!(r.config, json!({ "query": "from:lilia@example.com", "max": 10, "spam": false, "box": "INBOX" }));
        assert_eq!(Form::of(r).config(&kinds[0]), r.config, "Edit… shows what was saved");
        server.call("PATCH", &path(&id), Some(json!({ "paused": true }))).unwrap();
        assert_eq!(of_list(&server.call("GET", "/api/v1/riveting/routines", None).unwrap()).0[0].state, State::Paused);
        server.call("DELETE", &path(&id), None).unwrap();
        assert!(of_list(&server.call("GET", "/api/v1/riveting/routines", None).unwrap()).0.is_empty());
        let sent = s.sent.lock().unwrap();
        assert!(sent.iter().all(|(_, _, b)| !b.to_string().contains("key")), "the window never sends a Composio key");
    }

    #[test]
    fn an_older_server_and_a_server_with_app_events_off_show_nothing_new() {
        let old = StandIn::start(false, false, false);
        let (events, may) = of_list(&old.server().call("GET", "/api/v1/riveting/routines", None).unwrap());
        assert!(events.is_empty() && may.is_none() && !when_choice(true, may.as_ref(), true));
        let off = StandIn::start(true, false, true);
        let (_, may) = of_list(&off.server().call("GET", "/api/v1/riveting/routines", None).unwrap());
        assert!(!when_choice(true, may.as_ref(), true));
        let phone = StandIn::start(true, true, false);
        let (_, may) = of_list(&phone.server().call("GET", "/api/v1/riveting/routines", None).unwrap());
        assert!(!when_choice(true, may.as_ref(), true), "a device that may not make one");
    }
}
