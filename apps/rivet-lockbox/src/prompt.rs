//! Asking the person for a password: a separate program, the prompter, run for each prompt and
//! spoken to in JSON lines on its standard input and output. The password comes back over that
//! pipe, never over the bus. A wrong password is told to the same prompter, which asks again; the
//! daemon waits longer after each one. Closing the window, or the prompter exiting, dismisses.
//!
//! Asked: `{"ask":"unlock","collection":"Login","app":"secret-tool","wrong":false}`, or
//! `"ask":"create"` (a new collection's password) or `"ask":"change"` (the current and a new one).
//! Answered: `{"password":"…"}`, `{"password":"…","new_password":"…"}` or `{"dismiss":true}`.

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use zeroize::{Zeroize, Zeroizing};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Unlock,
    Create,
    Change,
}

pub struct Answer {
    pub password: Zeroizing<Vec<u8>>,
    pub new_password: Option<Zeroizing<Vec<u8>>>,
}

pub struct Prompter {
    child: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
}

/// The program that draws prompts: `RIVET_LOCKBOX_PROMPTER` (a command line, split at spaces)
/// when it's set. None means every prompt is dismissed.
fn command() -> Option<Vec<String>> {
    let set = std::env::var("RIVET_LOCKBOX_PROMPTER").ok().filter(|s| !s.trim().is_empty())?;
    Some(set.split_whitespace().map(str::to_string).collect())
}

impl Prompter {
    pub fn start() -> Option<Self> {
        let argv = command()?;
        let mut child = Command::new(&argv[0]).args(&argv[1..]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::inherit()).spawn().ok()?;
        let input = child.stdin.take()?;
        let output = BufReader::new(child.stdout.take()?);
        Some(Self { child, input, output })
    }

    /// The process id, so a dismissal from the bus can end it.
    pub fn id(&self) -> u32 {
        self.child.id()
    }

    /// Asks once; `None` when dismissed.
    pub fn ask(&mut self, kind: Kind, collection: &str, app: &str, wrong: bool) -> Option<Answer> {
        let ask = match kind {
            Kind::Unlock => "unlock",
            Kind::Create => "create",
            Kind::Change => "change",
        };
        let line = json!({ "ask": ask, "collection": collection, "app": app, "wrong": wrong }).to_string();
        writeln!(self.input, "{line}").ok()?;
        self.input.flush().ok()?;
        let mut reply = Zeroizing::new(String::new());
        if self.output.read_line(&mut reply).ok()? == 0 {
            return None;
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
        let _ = self.child.kill();
        let _ = self.child.wait();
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
