//! Chromium's DevTools protocol over a pipe: the browser reads requests on file descriptor 3 and
//! writes answers and events on 4, each a JSON message ending in a zero byte. The pipe belongs
//! to the process that started the browser, so nothing else in the computer can drive it, and
//! no port is opened.

use std::collections::VecDeque;
use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::FromRawFd;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

/// The most events kept for a caller to look through.
const KEPT: usize = 4000;

/// One end of the conversation with a browser this process started.
pub struct Cdp {
    to: File,
    from: Receiver<Value>,
    next: u64,
    /// Events that arrived while an answer was waited for, oldest first.
    pub events: VecDeque<Value>,
    /// What boxes pages put up (alert, confirm) said. Each was answered at once, since a page
    /// with a box up answers nothing else.
    pub boxes: Vec<String>,
}

/// A pipe whose two ends are numbered above the ones the browser's are put on.
fn pipe() -> Result<(i32, i32), String> {
    let mut fds = [0i32; 2];
    if unsafe { libc::pipe2(fds.as_mut_ptr(), libc::O_CLOEXEC) } != 0 {
        return Err(std::io::Error::last_os_error().to_string());
    }
    let high = |fd: i32| {
        let moved = unsafe { libc::fcntl(fd, libc::F_DUPFD_CLOEXEC, 10) };
        unsafe { libc::close(fd) };
        if moved < 0 { Err(std::io::Error::last_os_error().to_string()) } else { Ok(moved) }
    };
    Ok((high(fds[0])?, high(fds[1])?))
}

impl Cdp {
    /// Starts `command` with the pipe on its file descriptors 3 and 4.
    pub fn spawn(mut command: Command) -> Result<(Child, Cdp), String> {
        let (to_read, to_write) = pipe()?;
        let (from_read, from_write) = pipe()?;
        unsafe {
            command.pre_exec(move || if libc::dup2(to_read, 3) < 0 || libc::dup2(from_write, 4) < 0 { Err(std::io::Error::last_os_error()) } else { Ok(()) });
        }
        let child = command.spawn().map_err(|e| e.to_string());
        unsafe {
            libc::close(to_read);
            libc::close(from_write);
        }
        let (to, mut from) = unsafe { (File::from_raw_fd(to_write), File::from_raw_fd(from_read)) };
        let child = child?;
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let (mut held, mut chunk) = (Vec::new(), vec![0u8; 1 << 16]);
            while let Ok(n) = from.read(&mut chunk) {
                if n == 0 {
                    break;
                }
                held.extend_from_slice(&chunk[..n]);
                while let Some(end) = held.iter().position(|b| *b == 0) {
                    let message: Vec<u8> = held.drain(..=end).collect();
                    if let Ok(v) = serde_json::from_slice::<Value>(&message[..end])
                        && tx.send(v).is_err()
                    {
                        return;
                    }
                }
            }
        });
        Ok((child, Cdp { to, from: rx, next: 0, events: VecDeque::new(), boxes: Vec::new() }))
    }

    fn write(&mut self, message: &Value) -> Result<(), String> {
        let mut bytes = message.to_string().into_bytes();
        bytes.push(0);
        self.to.write_all(&bytes).and_then(|_| self.to.flush()).map_err(|_| CLOSED.to_string())
    }

    /// Keeps an event, and answers a box a page put up.
    fn event(&mut self, event: Value) {
        if event["method"] == "Page.javascriptDialogOpening" {
            self.boxes.push(event["params"]["message"].as_str().unwrap_or_default().to_string());
            self.next += 1;
            let mut answer = json!({"id": self.next, "method": "Page.handleJavaScriptDialog", "params": {"accept": true}});
            if let Some(session) = event.get("sessionId") {
                answer["sessionId"] = session.clone();
            }
            let _ = self.write(&answer);
        }
        if self.events.len() >= KEPT {
            self.events.pop_front();
        }
        self.events.push_back(event);
    }

    /// Asks the browser, or one page of it by its session, and waits for the answer. Err is the
    /// browser's own message, [CLOSED], or that it didn't answer in time.
    pub fn call(&mut self, method: &str, params: Value, session: Option<&str>, limit: Duration) -> Result<Value, String> {
        self.next += 1;
        let id = self.next;
        let mut message = json!({"id": id, "method": method, "params": params});
        if let Some(s) = session {
            message["sessionId"] = s.into();
        }
        self.write(&message)?;
        let until = Instant::now() + limit;
        loop {
            match self.from.recv_timeout(until.saturating_duration_since(Instant::now())) {
                Ok(v) if v["id"].as_u64() == Some(id) => {
                    return match v.get("error") {
                        Some(e) => Err(e["message"].as_str().unwrap_or("The browser refused.").to_string()),
                        None => Ok(v["result"].clone()),
                    };
                }
                Ok(v) if v.get("id").is_none() => {
                    // A page that crashed never answers, so the wait ends here.
                    let crashed = session.is_some() && v["method"] == "Inspector.targetCrashed" && v["sessionId"].as_str() == session;
                    self.event(v);
                    if crashed {
                        return Err(CRASHED.into());
                    }
                }
                Ok(_) => {}
                Err(RecvTimeoutError::Timeout) => return Err(format!("{SLOW} ({method}, {} seconds)", limit.as_secs())),
                Err(RecvTimeoutError::Disconnected) => return Err(CLOSED.into()),
            }
        }
    }

    /// Takes in what has arrived, for up to `wait`.
    pub fn pump(&mut self, wait: Duration) {
        let until = Instant::now() + wait;
        while let Ok(v) = self.from.recv_timeout(until.saturating_duration_since(Instant::now())) {
            if v.get("id").is_none() {
                self.event(v);
            }
        }
    }
}

/// What a call fails with once the browser has gone.
pub const CLOSED: &str = "The browser closed.";
/// What a call gives when its page crashed while it waited.
pub const CRASHED: &str = "The page crashed.";
/// What a call that got no answer in time starts with.
pub const SLOW: &str = "The browser didn't answer in time";
