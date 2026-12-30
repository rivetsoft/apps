//! Asking the person for a password. Two kinds of prompter draw the question:
//!
//! - An agent: a program on the session bus that registered with `RegisterPrompter` (Rivet
//!   Shell does), whose `org.rivetsoft.Lockbox1.Prompter.Ask(id, kind, collection, app, wrong,
//!   reply)` gets the question and a pipe to write the one-line answer into, and `Cancel(id)`
//!   takes it away. The id is the prompt's object path.
//! - A program, `RIVET_LOCKBOX_PROMPTER` (a command line, split at spaces), run for the prompt
//!   and spoken to in lines on its standard input and output.
//!
//! The password comes back over a pipe either way, never in a bus message. A wrong password is
//! asked about again; the daemon waits longer after each one. Dismissing, closing the pipe or
//! the program exiting all dismiss.
//!
//! Asked: `{"ask":"unlock","collection":"Login","app":"secret-tool","wrong":false}`, or
//! `"ask":"create"` (a new collection's password) or `"ask":"change"` (the current and a new one).
//! Answered: `{"password":"…"}`, `{"password":"…","new_password":"…"}` or `{"dismiss":true}`.

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use zeroize::{Zeroize, Zeroizing};

pub const PROMPTER_IFACE: &str = "org.rivetsoft.Lockbox1.Prompter";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Unlock,
    Create,
    Change,
}

impl Kind {
    fn word(self) -> &'static str {
        match self {
            Kind::Unlock => "unlock",
            Kind::Create => "create",
            Kind::Change => "change",
        }
    }
}

pub struct Answer {
    pub password: Zeroizing<Vec<u8>>,
    pub new_password: Option<Zeroizing<Vec<u8>>>,
}

/// A registered agent: its bus name and object.
#[derive(Clone, Debug)]
pub struct Agent {
    pub conn: zbus::Connection,
    pub name: String,
    pub path: String,
}

impl Agent {
    /// Takes the question away (the client dismissed it).
    pub async fn cancel(&self, id: &str) {
        let _ = self.conn.call_method(Some(self.name.as_str()), self.path.as_str(), Some(PROMPTER_IFACE), "Cancel", &(id,)).await;
    }
}

/// How a running prompt can be stopped from another thread.
#[derive(Clone, Debug)]
pub enum Stop {
    Pid(u32),
    Agent(Agent, String),
}

pub enum Prompter {
    Program { child: Child, input: ChildStdin, output: BufReader<ChildStdout> },
    Agent(Agent, String),
}

/// The program that draws prompts when no agent is registered.
fn command() -> Option<Vec<String>> {
    let set = std::env::var("RIVET_LOCKBOX_PROMPTER").ok().filter(|s| !s.trim().is_empty())?;
    Some(set.split_whitespace().map(str::to_string).collect())
}

/// Whether a prompter program is set.
pub fn program_set() -> bool {
    command().is_some()
}

impl Prompter {
    /// The registered agent if there is one, else the program; None when neither is there,
    /// which dismisses the prompt.
    pub fn start(agent: Option<Agent>, id: &str) -> Option<Self> {
        if let Some(a) = agent {
            return Some(Prompter::Agent(a, id.to_string()));
        }
        let argv = command()?;
        let mut child = Command::new(&argv[0]).args(&argv[1..]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::inherit()).spawn().ok()?;
        let input = child.stdin.take()?;
        let output = BufReader::new(child.stdout.take()?);
        Some(Prompter::Program { child, input, output })
    }

    pub fn stop(&self) -> Stop {
        match self {
            Prompter::Program { child, .. } => Stop::Pid(child.id()),
            Prompter::Agent(a, id) => Stop::Agent(a.clone(), id.clone()),
        }
    }

    /// Asks once; `None` when dismissed.
    pub fn ask(&mut self, kind: Kind, collection: &str, app: &str, wrong: bool) -> Option<Answer> {
        let mut reply = Zeroizing::new(String::new());
        match self {
            Prompter::Program { input, output, .. } => {
                let line = json!({ "ask": kind.word(), "collection": collection, "app": app, "wrong": wrong }).to_string();
                writeln!(input, "{line}").ok()?;
                input.flush().ok()?;
                if output.read_line(&mut reply).ok()? == 0 {
                    return None;
                }
            }
            Prompter::Agent(a, id) => {
                let (read, write) = std::io::pipe().ok()?;
                let fd = zbus::zvariant::OwnedFd::from(std::os::fd::OwnedFd::from(write));
                zbus::block_on(a.conn.call_method(Some(a.name.as_str()), a.path.as_str(), Some(PROMPTER_IFACE), "Ask", &(id.as_str(), kind.word(), collection, app, wrong, fd))).ok()?;
                let mut r = BufReader::new(read);
                if r.read_line(&mut reply).ok()? == 0 {
                    return None;
                }
            }
        }
        let mut value: Value = serde_json::from_str(&reply).ok()?;
        let answer = take(&mut value, "password").map(|password| Answer { password, new_password: take(&mut value, "new_password") });
        wipe(&mut value);
        let answer = answer?;
        if answer.password.is_empty() || (kind == Kind::Change && answer.new_password.as_ref().is_none_or(|n| n.is_empty())) {
            return None;
        }
        Some(answer)
    }
}

impl Drop for Prompter {
    fn drop(&mut self) {
        if let Prompter::Program { child, .. } = self {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

fn take(value: &mut Value, key: &str) -> Option<Zeroizing<Vec<u8>>> {
    match value.get_mut(key)? {
        Value::String(s) => {
            let out = Zeroizing::new(s.as_bytes().to_vec());
            s.zeroize();
            Some(out)
        }
        _ => None,
    }
}

fn wipe(value: &mut Value) {
    match value {
        Value::String(s) => s.zeroize(),
        Value::Array(a) => a.iter_mut().for_each(wipe),
        Value::Object(o) => o.values_mut().for_each(wipe),
        _ => {}
    }
}

/// How long to wait after the nth wrong password in a row before asking again.
pub fn backoff(failures: u32) -> std::time::Duration {
    std::time::Duration::from_secs(if failures == 0 { 0 } else { (1u64 << (failures - 1).min(5)).min(30) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waiting_grows_to_half_a_minute() {
        let secs: Vec<u64> = (0..8).map(|n| backoff(n).as_secs()).collect();
        assert_eq!(secs, vec![0, 1, 2, 4, 8, 16, 30, 30]);
    }

    #[test]
    fn a_reply_is_read_and_wiped() {
        let mut v: Value = serde_json::from_str(r#"{"password":"pw","new_password":"pw2","x":["y"]}"#).unwrap();
        assert_eq!(&take(&mut v, "password").unwrap()[..], b"pw");
        assert_eq!(&take(&mut v, "new_password").unwrap()[..], b"pw2");
        wipe(&mut v);
        assert!(take(&mut v, "missing").is_none());
    }
}
