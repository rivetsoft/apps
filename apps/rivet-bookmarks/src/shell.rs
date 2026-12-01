//! Rivet Bookmarks as a Rivet Shell plugin (`rivet-bookmarks shell-plugin`, started by the
//! shell's Bookmarks plugin and kept running): a panel item whose menu lists the groups, each
//! opening to its links, and `@bookmarks` in the launcher with every link. Choosing a link
//! opens it in the default browser. A middle click on the item opens the start page.

use std::io::BufRead;
use std::process::ExitCode;
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::time::Duration;

use serde_json::{Value, json};

use crate::icons;
use crate::store::{self, Book, Settings};

/// How often the bookmarks are looked at for changes.
const EVERY: Duration = Duration::from_secs(2);

/// What the shell shows: the item, its menu and the launcher's entries.
pub fn status(book: &Book, s: &Settings, icon: &dyn Fn(&store::Link) -> String) -> Value {
    let mut menu = vec![json!({"id": "start", "label": "Open the Start Page", "icon": "go-home-symbolic"}), json!({"id": "window", "label": "Open Rivet Bookmarks", "icon": "rivet-bookmarks"})];
    let groups: Vec<&store::Group> = book.groups.iter().filter(|g| !g.links.is_empty()).collect();
    if groups.is_empty() {
        menu.push(json!({"label": "Bookmarks you add show here", "quiet": true}));
    } else {
        menu.push(json!({"heading": true, "label": "Groups"}));
    }
    let mut launcher = vec![json!({"id": "start", "label": "Start Page", "sub": s.address(), "icon": "rivet-bookmarks"})];
    for g in groups {
        let rows: Vec<Value> = g.links.iter().map(|l| json!({"id": format!("url:{}", l.url), "label": l.title(), "sub": l.host(), "icon": icon(l)})).collect();
        let label = g.name.clone();
        let count = if g.links.len() == 1 { "1 link".to_string() } else { format!("{} links", g.links.len()) };
        menu.push(json!({"label": label, "sub": count, "menu": rows}));
        for l in &g.links {
            launcher.push(json!({"id": format!("url:{}", l.url), "label": l.title(), "sub": format!("{} · {}", g.name, l.host()), "icon": icon(l), "scoped": true}));
        }
    }
    json!({
        "icon": "rivet-bookmarks",
        "tooltip": format!("Bookmarks: {} links", book.link_count()),
        "menu": menu,
        "launcher": launcher,
    })
}

/// What a line from the shell asks for.
#[derive(Debug, PartialEq)]
pub enum Act {
    Open(String),
    Start,
    Window,
}

pub fn act(line: &str) -> Option<Act> {
    let ev: Value = serde_json::from_str(line).ok()?;
    let s = |k: &str| ev.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    let id = match (s("event").as_str(), s("button").as_str()) {
        ("menu" | "launch", _) => s("id"),
        ("click", "middle") => "start".into(),
        ("click", "right") => "window".into(),
        _ => return None,
    };
    match id.as_str() {
        "start" => Some(Act::Start),
        "window" => Some(Act::Window),
        other => other.strip_prefix("url:").filter(|u| !u.is_empty()).map(|u| Act::Open(u.to_string())),
    }
}

fn icon_of(l: &store::Link) -> String {
    icons::ready(l).map(|p| p.to_string_lossy().into_owned()).unwrap_or_else(|| "web-browser-symbolic".into())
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
    let mut seen = None;
    loop {
        let now = (store::changed(&store::book_path()), store::changed(&store::settings_path()), store::changed(&store::cache_dir().join("icons")));
        if Some(now) != seen {
            seen = Some(now);
            let say = status(&Book::load(), &Settings::load(), &icon_of).to_string();
            if say != last {
                println!("{say}");
                last = say;
            }
        }
        let line = match rx.recv_timeout(EVERY) {
            Ok(Some(line)) => line,
            Ok(None) | Err(RecvTimeoutError::Disconnected) => return ExitCode::SUCCESS,
            Err(RecvTimeoutError::Timeout) => continue,
        };
        let r = match act(&line) {
            Some(Act::Open(url)) => crate::open_link(&url),
            Some(Act::Start) => crate::open_link(&Settings::load().address()),
            Some(Act::Window) => std::env::current_exe().map_err(|e| e.to_string()).and_then(|exe| rivet_xdg::launch::spawn(&exe, &[])),
            None => Ok(()),
        };
        if let Err(e) = r {
            println!("{}", json!({"notify": {"summary": "Couldn't open it", "body": e}}));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_and_launcher() {
        let book = store::sample();
        let s = status(&book, &Settings::default(), &|l| format!("/icons/{}", l.host()));
        assert_eq!(s["icon"], "rivet-bookmarks");
        let menu = s["menu"].as_array().unwrap();
        assert_eq!(menu[0]["id"], "start");
        assert_eq!(menu[2]["heading"], true);
        assert_eq!(menu.len(), 3 + book.groups.len());
        assert_eq!(menu[4]["label"], "Work");
        assert_eq!(menu[4]["sub"], "5 links");
        let work = menu[4]["menu"].as_array().unwrap();
        assert_eq!(work.len(), 5);
        assert_eq!(work[0]["id"], "url:https://tickets.example.com");
        assert_eq!(work[0]["icon"], "/icons/tickets.example.com");
        let launcher = s["launcher"].as_array().unwrap();
        assert_eq!(launcher.len(), 1 + book.link_count());
        assert_eq!(launcher[0]["sub"], "http://127.0.0.1:7718/");
        assert!(launcher[1..].iter().all(|e| e["scoped"] == true));
        assert_eq!(launcher[5]["sub"], "Work · tickets.example.com");
        let empty = status(&Book::default(), &Settings::default(), &|_| String::new());
        assert_eq!(empty["menu"][2]["quiet"], true);
    }

    #[test]
    fn what_the_shell_asks() {
        assert_eq!(act(r#"{"event":"launch","id":"url:https://a.example/x","query":""}"#), Some(Act::Open("https://a.example/x".into())));
        assert_eq!(act(r#"{"event":"menu","id":"start"}"#), Some(Act::Start));
        assert_eq!(act(r#"{"event":"click","button":"middle"}"#), Some(Act::Start));
        assert_eq!(act(r#"{"event":"click","button":"right"}"#), Some(Act::Window));
        assert_eq!(act(r#"{"event":"click","button":"left"}"#), None);
        assert_eq!(act(r#"{"event":"menu","id":"url:"}"#), None);
        assert_eq!(act("not json"), None);
    }
}
