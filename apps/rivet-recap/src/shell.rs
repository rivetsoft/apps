//! Rivet Recap as a Rivet Shell plugin (`rivet-recap shell-plugin`): a recording light on the
//! panel, and `@recap` in the launcher. Choosing Record starts a meeting. A click opens the window.

use std::io::BufRead;
use std::process::ExitCode;
use std::sync::mpsc::{channel, RecvTimeoutError};
use std::time::Duration;

use serde_json::{json, Value};

use crate::ipc::Status;
use crate::meeting;

const EVERY: Duration = Duration::from_secs(2);

/// What the shell shows.
pub fn status(st: &Status) -> Value {
    let mut menu = Vec::new();
    let mut launcher = vec![json!({"id": "window", "label": "Open Rivet Recap", "icon": "rivet-recap"})];
    if let Some(n) = &st.recording {
        let mins = meeting::length_words(n.seconds as i64);
        menu.push(json!({"label": format!("Recording {}", n.title), "sub": mins, "state": "danger"}));
        menu.push(json!({"id": "stop", "label": "Stop Recording", "icon": "media-playback-stop-symbolic"}));
        menu.push(json!({"id": "window", "label": "Open Recap", "icon": "rivet-recap"}));
        launcher.insert(0, json!({"id": "stop", "label": "Stop Recording", "sub": n.title, "icon": "media-playback-stop-symbolic"}));
        json!({
            "icon": "media-record-symbolic",
            "state": "danger",
            "badge": true,
            "tooltip": format!("Recording {}, {}", n.title, mins),
            "menu": menu,
            "launcher": launcher,
        })
    } else {
        menu.push(json!({"id": "record", "label": "Record", "icon": "media-record-symbolic"}));
        menu.push(json!({"id": "window", "label": "Open Recap", "icon": "rivet-recap"}));
        launcher.insert(0, json!({"id": "record", "label": "Record a Meeting", "icon": "media-record-symbolic"}));
        json!({
            "icon": "rivet-recap",
            "tooltip": "Rivet Recap",
            "menu": menu,
            "launcher": launcher,
        })
    }
}

#[derive(Debug, PartialEq)]
pub enum Act {
    Record,
    Stop,
    Window,
}

pub fn act(line: &str) -> Option<Act> {
    let ev: Value = serde_json::from_str(line).ok()?;
    let s = |k: &str| ev.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    let id = match (s("event").as_str(), s("button").as_str()) {
        ("menu" | "launch", _) => s("id"),
        ("click", "left" | "middle") => "window".into(),
        _ => return None,
    };
    match id.as_str() {
        "record" => Some(Act::Record),
        "stop" => Some(Act::Stop),
        "window" => Some(Act::Window),
        _ => None,
    }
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
        let st = ipc_status();
        let say = status(&st).to_string();
        if say != last {
            println!("{say}");
            last = say;
        }
        let line = match rx.recv_timeout(EVERY) {
            Ok(Some(line)) => line,
            Ok(None) | Err(RecvTimeoutError::Disconnected) => return ExitCode::SUCCESS,
            Err(RecvTimeoutError::Timeout) => continue,
        };
        let r = match act(&line) {
            Some(Act::Record) => crate::ask(json!({"do": "record"})).map(|_| ()),
            Some(Act::Stop) => crate::ipc::ask(json!({"do": "stop"})).map(|_| ()),
            Some(Act::Window) => open_window(),
            None => Ok(()),
        };
        if let Err(e) = r {
            println!("{}", json!({"notify": {"summary": "Recap", "body": e}}));
        }
    }
}

fn ipc_status() -> Status {
    crate::ipc::ask(json!({"do": "status"})).unwrap_or_default()
}

fn open_window() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    rivet_xdg::launch::spawn(&exe, &[])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ipc::{Now, TrackNow};

    fn recording() -> Status {
        Status { recording: Some(Now { title: "Weekly sync".into(), seconds: 724.0, tracks: vec![TrackNow { label: "You".into(), live: true, ..Default::default() }], ..Default::default() }), ..Default::default() }
    }

    #[test]
    fn a_recording_is_a_light_and_idle_offers_record() {
        let on = status(&recording());
        assert_eq!(on["state"], "danger");
        assert_eq!(on["badge"], true);
        assert_eq!(on["tooltip"], "Recording Weekly sync, 12 min");
        assert_eq!(on["menu"][1]["id"], "stop");
        assert_eq!(on["launcher"][0]["id"], "stop");
        let off = status(&Status::default());
        assert!(off.get("state").is_none());
        assert_eq!(off["tooltip"], "Rivet Recap");
        assert_eq!(off["menu"][0]["label"], "Record");
        assert_eq!(off["launcher"][0]["id"], "record");
    }

    #[test]
    fn what_the_shell_asks() {
        assert_eq!(act(r#"{"event":"menu","id":"record"}"#), Some(Act::Record));
        assert_eq!(act(r#"{"event":"launch","id":"stop"}"#), Some(Act::Stop));
        assert_eq!(act(r#"{"event":"click","button":"left"}"#), Some(Act::Window));
        assert_eq!(act(r#"{"event":"click","button":"right"}"#), None);
        assert_eq!(act("not json"), None);
    }
}
