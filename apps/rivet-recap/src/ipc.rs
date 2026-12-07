//! What the window and the tray say to each other: JSON lines over a socket of the person's own
//! (`$XDG_RUNTIME_DIR/rivet-recap.sock`). The tray process records; the window asks it to start
//! and stop and follows how it's doing, so closing the window never stops a recording.
//!
//! A request is one line, `{"do":"record","title":"Weekly sync"}`, `{"do":"stop"}`,
//! `{"do":"title","title":…}`, `{"do":"status"}` or `{"do":"quit"}`, answered with one status
//! line; `{"do":"watch"}` is answered with a status line ten times a second until it's closed.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::Duration;

use serde_json::{Value, json};

pub fn socket_path() -> PathBuf {
    let dir = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).unwrap_or_else(|| std::env::temp_dir().join(format!("rivet-recap-{}", user_name())));
    dir.join("rivet-recap.sock")
}

fn user_name() -> String {
    std::env::var("USER").unwrap_or_else(|_| "user".into())
}

/// A track as it records.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TrackNow {
    /// "You" or "Others".
    pub label: String,
    /// What's wrong, in words, when it can't record.
    pub problem: String,
    /// Sound has come in.
    pub live: bool,
    pub peak: f32,
    pub rms: f32,
}

/// The recording going on.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Now {
    pub dir: PathBuf,
    pub title: String,
    /// Seconds since 1970.
    pub started: i64,
    pub seconds: f64,
    pub tracks: Vec<TrackNow>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Status {
    pub recording: Option<Now>,
    /// The last thing that went wrong, in words.
    pub problem: Option<String>,
    /// The meeting that stopped last, by its folder, so the window can show it.
    pub last: Option<PathBuf>,
}

impl Status {
    pub fn to_json(&self) -> Value {
        json!({
            "recording": self.recording.as_ref().map(|n| json!({
                "dir": n.dir, "title": n.title, "started": n.started, "seconds": n.seconds,
                "tracks": n.tracks.iter().map(|t| json!({"label": t.label, "problem": t.problem, "live": t.live, "peak": t.peak, "rms": t.rms})).collect::<Vec<_>>(),
            })),
            "problem": self.problem,
            "last": self.last,
        })
    }

    pub fn from_json(v: &Value) -> Status {
        let s = |v: &Value| v.as_str().unwrap_or_default().to_string();
        let recording = v["recording"].as_object().map(|_| {
            let n = &v["recording"];
            Now {
                dir: PathBuf::from(s(&n["dir"])),
                title: s(&n["title"]),
                started: n["started"].as_i64().unwrap_or(0),
                seconds: n["seconds"].as_f64().unwrap_or(0.0),
                tracks: n["tracks"].as_array().into_iter().flatten().map(|t| TrackNow { label: s(&t["label"]), problem: s(&t["problem"]), live: t["live"].as_bool().unwrap_or(false), peak: t["peak"].as_f64().unwrap_or(0.0) as f32, rms: t["rms"].as_f64().unwrap_or(0.0) as f32 }).collect(),
            }
        });
        Status { recording, problem: v["problem"].as_str().map(String::from), last: v["last"].as_str().map(PathBuf::from) }
    }
}

fn connect() -> std::io::Result<UnixStream> {
    let s = UnixStream::connect(socket_path())?;
    s.set_write_timeout(Some(Duration::from_secs(2)))?;
    Ok(s)
}

/// Whether the tray process is running.
pub fn running() -> bool {
    connect().is_ok()
}

/// Ask once and wait for the answer. Starting or stopping takes up to a few seconds.
pub fn ask(req: Value) -> Result<Status, String> {
    let mut s = connect().map_err(|_| "Recap's recorder isn't running".to_string())?;
    s.set_read_timeout(Some(Duration::from_secs(10))).map_err(|e| e.to_string())?;
    writeln!(s, "{req}").map_err(|e| e.to_string())?;
    let mut line = String::new();
    BufReader::new(s).read_line(&mut line).map_err(|e| e.to_string())?;
    let v: Value = serde_json::from_str(&line).map_err(|_| "Recap's recorder didn't answer".to_string())?;
    Ok(Status::from_json(&v))
}

/// Follow the status, calling `on` for each, until `on` returns false or the tray goes away.
pub fn watch(mut on: impl FnMut(Status) -> bool) -> Result<(), String> {
    let mut s = connect().map_err(|e| e.to_string())?;
    writeln!(s, "{}", json!({"do": "watch"})).map_err(|e| e.to_string())?;
    for line in BufReader::new(s).lines() {
        let Ok(line) = line else { break };
        let Ok(v) = serde_json::from_str::<Value>(&line) else { continue };
        if !on(Status::from_json(&v)) {
            break;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_round_trip() {
        let st = Status {
            recording: Some(Now {
                dir: "/m/x".into(),
                title: "Weekly sync".into(),
                started: 5,
                seconds: 2.5,
                tracks: vec![TrackNow { label: "You".into(), problem: "No microphone found.".into(), live: false, peak: 0.0, rms: 0.0 }, TrackNow { label: "Others".into(), problem: String::new(), live: true, peak: 0.5, rms: 0.25 }],
            }),
            problem: Some("x".into()),
            last: Some("/m/w".into()),
        };
        let back = Status::from_json(&serde_json::from_str(&st.to_json().to_string()).unwrap());
        assert_eq!(back, st);
        assert_eq!(Status::from_json(&Status::default().to_json()), Status::default());
    }
}
