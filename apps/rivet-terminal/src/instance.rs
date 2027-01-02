//! One Rivet Terminal per desktop session, so its windows can trade tabs and panes: a shell
//! keeps running when its pane moves, which only works inside one process.
//!
//! The socket and its hand-over are `rivet_xdg::instance`'s. A later launch sends the running
//! copy what to open (folder, program, environment) and exits; the running copy opens the
//! window. With no answer, the later launch opens its own window as before.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use rivet_xdg::instance::{self, Inbox, Message};

use crate::gui::Start;

const APP: &str = "rivet-terminal";

/// Fields `dir`, `exec`, then each `arg`, and each `env` as `KEY=value`.
pub(crate) fn encode(start: &Start) -> Message {
    let mut m = Message::new();
    if let Some(d) = &start.cwd {
        m.push("dir", d.to_string_lossy());
    }
    if let Some((p, args)) = &start.program {
        m.push("exec", p.as_str());
        for a in args {
            m.push("arg", a.as_str());
        }
    }
    for (k, v) in &start.env {
        m.push("env", format!("{k}={v}"));
    }
    m
}

pub fn decode(m: &Message) -> Start {
    let mut start = Start::default();
    for (k, v) in &m.fields {
        match k.as_str() {
            "dir" => start.cwd = Some(PathBuf::from(v)),
            "exec" => start.program = Some((v.clone(), Vec::new())),
            "arg" => {
                if let Some((_, args)) = &mut start.program {
                    args.push(v.clone());
                }
            }
            "env" => {
                if let Some((k, v)) = v.split_once('=') {
                    start.env.insert(k.to_string(), v.to_string());
                }
            }
            _ => {}
        }
    }
    start
}

/// Ask a running Rivet Terminal to open this window. True when it said it would.
pub fn send(start: &Start) -> bool {
    let mut with_env = start.clone();
    with_env.env = std::env::vars().collect::<HashMap<_, _>>();
    // Meant for this launch's own window, not for the shell in it.
    for k in ["XDG_ACTIVATION_TOKEN", "DESKTOP_STARTUP_ID"] {
        with_env.env.remove(k);
    }
    instance::send(APP, &encode(&with_env))
}

/// Become the copy others send their windows to (None when the socket can't be made).
pub fn listen() -> Option<Inbox> {
    instance::listen(APP)
}

/// Ask the running Rivet Terminal something (its tools do) and wait for what it says. None
/// when none is running.
pub fn ask(msg: &Message) -> Option<Message> {
    instance::ask(APP, msg)
}

/// A message the running copy was sent, and where its answer goes.
pub struct Asked {
    pub msg: Message,
    pub reply: Sender<Message>,
}

/// How long a question (a message with an `ask` field) waits for the window, which answers
/// in its next frame. Shorter than the asker waits on the socket.
const ANSWER: Duration = Duration::from_millis(1500);

/// Take messages on a thread of their own, calling `wake` after each (to repaint the window,
/// which then reads the receiver). A window to open is taken at once; a question waits for
/// the window's answer, and the asker gets an empty reply when it has none in time.
pub fn serve(inbox: Inbox, wake: impl Fn() + Send + 'static) -> Receiver<Asked> {
    let (tx, rx) = channel();
    inbox.serve_replies(move |msg| {
        let question = msg.get("ask").is_some();
        let (reply, answer) = channel();
        tx.send(Asked { msg, reply }).ok()?;
        wake();
        Some(if question { answer.recv_timeout(ANSWER).unwrap_or_default() } else { Message::new() })
    });
    rx
}

/// One terminal, as the window tells its tools about it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SessionInfo {
    /// Its number, the same for as long as it is open.
    pub id: u64,
    /// Its window and its tab in that window, counted from 1.
    pub window: usize,
    pub tab: usize,
    pub title: String,
    pub cwd: Option<PathBuf>,
    /// The program in front, when it isn't the shell waiting.
    pub running: Option<String>,
    /// The one with the keyboard in its window.
    pub focused: bool,
}

/// Fields `session` (which starts each one), `window`, `tab`, `title`, `cwd`, `running`, `focused`.
pub fn push_session(m: &mut Message, s: &SessionInfo) {
    m.push("session", s.id.to_string()).push("window", s.window.to_string()).push("tab", s.tab.to_string()).push("title", s.title.as_str());
    if let Some(d) = &s.cwd {
        m.push("cwd", d.to_string_lossy());
    }
    if let Some(r) = &s.running {
        m.push("running", r.as_str());
    }
    if s.focused {
        m.push("focused", "1");
    }
}

pub fn sessions(m: &Message) -> Vec<SessionInfo> {
    let mut all: Vec<SessionInfo> = Vec::new();
    for (k, v) in &m.fields {
        if k == "session" {
            all.push(SessionInfo { id: v.parse().unwrap_or(0), ..Default::default() });
            continue;
        }
        let Some(s) = all.last_mut() else { continue };
        match k.as_str() {
            "window" => s.window = v.parse().unwrap_or(0),
            "tab" => s.tab = v.parse().unwrap_or(0),
            "title" => s.title = v.clone(),
            "cwd" => s.cwd = Some(PathBuf::from(v)),
            "running" => s.running = Some(v.clone()),
            "focused" => s.focused = true,
            _ => {}
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_reads_back() {
        let mut s = Start { cwd: Some("/tmp/a b".into()), program: Some(("htop".into(), vec!["-d".into(), "5".into()])), ..Default::default() };
        s.env.insert("PATH".into(), "/usr/bin:/bin".into());
        s.env.insert("EMPTY".into(), String::new());
        let back = decode(&Message::decode(&encode(&s).encode()));
        assert_eq!(back.cwd, s.cwd);
        assert_eq!(back.program, s.program);
        assert_eq!(back.env, s.env);
    }

    #[test]
    fn the_terminals_read_back() {
        let all = vec![SessionInfo { id: 3, window: 1, tab: 2, title: "~/project".into(), cwd: Some("/home/you/project".into()), running: Some("cargo".into()), focused: true }, SessionInfo { id: 7, window: 2, tab: 1, title: String::new(), ..Default::default() }];
        let mut m = Message::new();
        m.push("answered", "1");
        for s in &all {
            push_session(&mut m, s);
        }
        assert_eq!(sessions(&Message::decode(&m.encode())), all);
    }
}
