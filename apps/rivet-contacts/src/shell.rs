//! Rivet Contacts as a Rivet Shell plugin (`rivet-contacts shell-plugin`): a panel item, and
//! `@contacts` in the launcher with every person. Choosing one opens them in Rivet Contacts.

use std::io::BufRead;
use std::process::ExitCode;
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::time::Duration;

use rivet_card::{Store, default_root};
use serde_json::{Value, json};

/// How often the address books are looked at for changes.
const EVERY: Duration = Duration::from_secs(2);
/// People under `@contacts`.
const LISTED: usize = 300;

/// One person the launcher can open.
pub struct Person {
    pub name: String,
    pub email: String,
    pub book: String,
    pub uid: String,
}

/// What the shell shows.
pub fn status(people: &[Person]) -> Value {
    let n = people.len();
    let mut menu = vec![json!({"id": "window", "label": "Open Rivet Contacts", "icon": "rivet-contacts"})];
    if people.is_empty() {
        menu.push(json!({"label": "No contacts yet. Add one in Rivet Contacts.", "quiet": true}));
    }
    let mut launcher = vec![json!({"id": "window", "label": "Open Rivet Contacts", "icon": "rivet-contacts"})];
    for p in people.iter().take(LISTED) {
        let sub = if p.email.is_empty() { p.book.clone() } else { p.email.clone() };
        launcher.push(json!({"id": format!("open:{}", p.uid), "label": p.name, "sub": sub, "icon": "rivet-contacts", "scoped": true}));
    }
    let tooltip = match n {
        0 => "No contacts yet".to_string(),
        1 => "1 person".to_string(),
        n => format!("{n} people"),
    };
    json!({
        "icon": "rivet-contacts",
        "tooltip": tooltip,
        "menu": menu,
        "launcher": launcher,
    })
}

/// What a line from the shell asks for.
#[derive(Debug, PartialEq)]
pub enum Act {
    Open(String),
    Window,
}

pub fn act(line: &str) -> Option<Act> {
    let ev: Value = serde_json::from_str(line).ok()?;
    let s = |k: &str| ev.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    let id = match s("event").as_str() {
        "menu" | "launch" => s("id"),
        "click" if s("button") == "left" || s("button") == "middle" => "window".into(),
        _ => return None,
    };
    match id.as_str() {
        "window" => Some(Act::Window),
        other => other.strip_prefix("open:").filter(|u| !u.is_empty()).map(|u| Act::Open(u.to_string())),
    }
}

fn people(store: &Store) -> Vec<Person> {
    let mut out = Vec::new();
    for (bi, ii) in store.people(None, None) {
        let book = &store.books[bi];
        let c = &book.items[ii].contact;
        let name = c.display_name();
        if name.is_empty() {
            continue;
        }
        out.push(Person { name, email: c.emails.first().map(|e| e.value.clone()).unwrap_or_default(), book: book.name.clone(), uid: c.uid.clone() });
    }
    out
}

fn open(uid: Option<&str>) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let args = match uid {
        Some(uid) => vec!["--open".into(), uid.to_string()],
        None => Vec::new(),
    };
    rivet_xdg::launch::spawn(&exe, &args)
}

pub fn run() -> ExitCode {
    let (tx, rx) = channel::<Option<String>>();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            if tx.send(Some(line)).is_err() {
                return;
            }
        }
        let _ = tx.send(None);
    });
    let mut last = String::new();
    loop {
        let text = status(&people(&Store::open(&default_root()))).to_string();
        if text != last {
            println!("{text}");
            last = text;
        }
        let line = match rx.recv_timeout(EVERY) {
            Ok(Some(line)) => line,
            Ok(None) | Err(RecvTimeoutError::Disconnected) => return ExitCode::SUCCESS,
            Err(RecvTimeoutError::Timeout) => continue,
        };
        let result = match act(&line) {
            Some(Act::Open(uid)) => open(Some(&uid)),
            Some(Act::Window) => open(None),
            None => Ok(()),
        };
        if let Err(e) = result {
            println!("{}", json!({"notify": {"summary": "Couldn't open Rivet Contacts", "body": e}}));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<Person> {
        vec![Person { name: "Ada Okonkwo".into(), email: "ada@example.com".into(), book: "Personal".into(), uid: "ada".into() }, Person { name: "Maya Chen".into(), email: "maya@acme.example".into(), book: "Work".into(), uid: "maya".into() }]
    }

    #[test]
    fn launcher_lists_people_under_contacts() {
        let s = status(&sample());
        assert_eq!(s["tooltip"], "2 people");
        assert_eq!(s["menu"][0]["label"], "Open Rivet Contacts");
        let launcher = s["launcher"].as_array().unwrap();
        assert_eq!(launcher[0]["id"], "window");
        assert_eq!(launcher[1]["label"], "Ada Okonkwo");
        assert_eq!(launcher[1]["sub"], "ada@example.com");
        assert_eq!(launcher[1]["scoped"], true);
        assert_eq!(status(&[])["menu"][1]["label"], "No contacts yet. Add one in Rivet Contacts.");
    }

    #[test]
    fn what_the_shell_asks() {
        assert_eq!(act(r#"{"event":"launch","id":"open:ada"}"#), Some(Act::Open("ada".into())));
        assert_eq!(act(r#"{"event":"menu","id":"window"}"#), Some(Act::Window));
        assert_eq!(act(r#"{"event":"click","button":"left"}"#), Some(Act::Window));
        assert_eq!(act(r#"{"event":"launch","id":"open:"}"#), None);
        assert_eq!(act("not json"), None);
    }
}
