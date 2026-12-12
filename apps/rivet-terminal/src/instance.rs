//! One Rivet Terminal per desktop session, so its windows can trade tabs and panes: a shell
//! keeps running when its pane moves, which only works inside one process.
//!
//! The socket and its hand-over are `rivet_xdg::instance`'s. A later launch sends the running
//! copy what to open (folder, program, environment) and exits; the running copy opens the
//! window. With no answer, the later launch opens its own window as before.

use std::collections::HashMap;
use std::path::PathBuf;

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
}
