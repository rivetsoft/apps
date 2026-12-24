//! A plugin's program: started when the app first needs it, kept running, and spoken to in
//! JSON-RPC 2.0, one message per line, over its standard input and output, as language servers
//! and MCP servers are. The app sends `initialize` first, then a request for each thing it
//! needs; each answer arrives on a thread of its own and waits in a [Ticket] until the app's next
//! frame takes it. Nothing a plugin does can hold up a frame, and one that crashes takes nothing
//! with it: its open calls fail, and the next call starts it again (at most [RESTARTS] times a
//! minute).

use rivet_i18n::t;
use std::collections::{HashMap, VecDeque};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

/// The most a plugin is started again in a minute before the app stops trying.
pub const RESTARTS: usize = 5;

/// The longest line a plugin may print; a longer one is skipped.
const LINE_LIMIT: u64 = 16 << 20;

/// What a call comes back with: its result, or why there's none, in words for a person.
pub type Answer = Result<Value, String>;

/// A call's answer, still to come. [Ticket::take] it once a frame.
pub struct Ticket {
    rx: Receiver<Answer>,
    deadline: Instant,
    limit: Duration,
    /// For a question whose answer can stop being wanted (API 3): how to tell the plugin.
    cancel: Option<Cancel>,
    /// Its answer (or why there's none) was taken.
    done: bool,
}

/// What it takes to call a request off: its id, the program's input and the calls waiting.
struct Cancel {
    id: u64,
    input: Sender<String>,
    waiting: Waiting,
}

impl Ticket {
    /// One whose answer is already here.
    pub fn ready(a: Answer) -> Ticket {
        let (tx, rx) = channel();
        let _ = tx.send(a);
        Ticket { rx, deadline: Instant::now() + Duration::from_secs(1), limit: Duration::from_secs(1), cancel: None, done: false }
    }

    pub(crate) fn new(rx: Receiver<Answer>, limit: Duration) -> Ticket {
        Ticket { rx, deadline: Instant::now() + limit, limit, cancel: None, done: false }
    }

    /// The answer, once there is one; an error once it took longer than its limit.
    pub fn take(&mut self) -> Option<Answer> {
        let a = match self.rx.try_recv() {
            Ok(a) => Some(a),
            Err(TryRecvError::Empty) if Instant::now() < self.deadline => None,
            Err(TryRecvError::Empty) => {
                // A question that took too long is called off, so a late answer goes nowhere.
                self.call_off();
                Some(Err(t!("plugin-too-long", seconds = self.limit.as_secs().max(1))))
            }
            Err(TryRecvError::Disconnected) => Some(Err(t!("plugin-stopped").into())),
        };
        self.done |= a.is_some();
        a
    }

    /// True once its limit has passed without an answer.
    pub fn late(&self) -> bool {
        Instant::now() >= self.deadline
    }

    /// Tells the plugin the answer is no longer wanted (`$/cancel`), for a question asked with a
    /// budget (API 3). Dropping such a ticket unanswered does the same.
    pub fn cancel(mut self) {
        self.call_off();
    }

    fn call_off(&mut self) {
        if let Some(c) = self.cancel.take() {
            if let Some(w) = c.waiting.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
                w.remove(&c.id);
            }
            let _ = c.input.send(json!({"jsonrpc": "2.0", "method": rivet_ext_protocol::methods::CANCEL, "params": {"id": c.id}}).to_string());
        }
    }

    /// Waits for the answer, for a command line or a test.
    pub fn wait(mut self) -> Answer {
        loop {
            if let Some(a) = self.take() {
                return a;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

/// A message the plugin sent on its own: a notification, or a request (with its id) the app
/// answers with [Process::respond].
#[derive(Clone, Debug, PartialEq)]
pub struct Message {
    pub method: String,
    pub params: Value,
    pub id: Option<Value>,
}

impl Drop for Ticket {
    fn drop(&mut self) {
        if !self.done {
            self.call_off();
        }
    }
}

/// Called from the reading thread whenever the plugin sends something, so a window can draw
/// again (egui's `request_repaint`) rather than look every frame.
pub type Waker = std::sync::Arc<dyn Fn() + Send + Sync>;

/// The calls waiting for an answer; None once the program stopped, so no call waits on it.
type Waiting = Arc<Mutex<Option<HashMap<u64, Sender<Answer>>>>>;

/// A running plugin program.
pub struct Process {
    child: Child,
    /// Lines for its standard input, written by a thread of its own so the window never waits
    /// on a program that isn't reading.
    input: Sender<String>,
    waiting: Waiting,
    next: u64,
    notes: Receiver<Message>,
    /// The answer to `initialize`, until it's taken.
    init: Option<Ticket>,
}

impl Process {
    /// Starts `argv` in `dir` with `env` added, and sends it `initialize` with `init`.
    pub fn start(argv: &[String], dir: &Path, env: &[(String, String)], init: Value) -> Result<Process, String> {
        let path = resolve(argv, dir)?;
        let mut c = Command::new(&path);
        c.args(&argv[1..]).current_dir(dir).envs(env.iter().cloned());
        Process::spawn(c, &argv[0], init, None)
    }

    /// Starts `c`, the command for the program `prog`, and sends it `initialize` with `init`.
    /// `wake` is called whenever the program sends something.
    pub fn spawn(mut c: Command, prog: &str, init: Value, wake: Option<Waker>) -> Result<Process, String> {
        let mut child = c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::inherit()).spawn().map_err(|e| t!("cant-start", program = prog, error = e.to_string()))?;
        let stdin = child.stdin.take().ok_or(t!("no-pipe"))?;
        let stdout = child.stdout.take().ok_or(t!("no-pipe"))?;
        let waiting: Waiting = Arc::new(Mutex::new(Some(HashMap::new())));
        let (note_tx, notes) = channel();
        let w = waiting.clone();
        std::thread::Builder::new().name("rivet-ext plugin".into()).spawn(move || read(stdout, &w, &note_tx, wake)).map_err(|e| e.to_string())?;
        let (input, lines) = channel::<String>();
        std::thread::Builder::new().name("rivet-ext plugin input".into()).spawn(move || write(stdin, &lines)).map_err(|e| e.to_string())?;
        let mut p = Process { child, input, waiting, next: 0, notes, init: None };
        p.init = Some(p.call("initialize", init, Duration::from_secs(10)));
        Ok(p)
    }

    /// The answer to `initialize`, once: what the plugin will speak (API 2).
    pub fn initialized(&mut self) -> Ticket {
        self.init.take().unwrap_or_else(|| Ticket::ready(Ok(Value::Null)))
    }

    /// True while its program runs.
    pub fn alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    /// Sends a request; its answer comes in the ticket, or an error after `limit`.
    pub fn call(&mut self, method: &str, params: Value, limit: Duration) -> Ticket {
        let (tx, rx) = channel();
        let id = self.next;
        self.next += 1;
        match self.waiting.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            Some(w) => w.insert(id, tx),
            None => return Ticket::ready(Err(t!("plugin-stopped").into())),
        };
        let msg = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        if self.input.send(msg.to_string()).is_err()
            && let Some(w) = self.waiting.lock().unwrap_or_else(|e| e.into_inner()).as_mut()
        {
            w.remove(&id);
        }
        Ticket::new(rx, limit)
    }

    /// Sends a question whose answer can stop being wanted (API 3): dropping or cancelling its
    /// ticket before the answer tells the plugin with `$/cancel`.
    pub fn ask(&mut self, method: &str, params: Value, limit: Duration) -> Ticket {
        let id = self.next;
        let mut t = self.call(method, params, limit);
        t.cancel = Some(Cancel { id, input: self.input.clone(), waiting: self.waiting.clone() });
        t
    }

    /// Sends a notification, which has no answer.
    pub fn notify(&mut self, method: &str, params: Value) {
        let _ = self.input.send(json!({"jsonrpc": "2.0", "method": method, "params": params}).to_string());
    }

    /// What the plugin sent on its own since the last look: notifications and requests.
    pub fn notes(&self) -> Vec<Message> {
        self.notes.try_iter().collect()
    }

    /// Answers one of the plugin's requests.
    pub fn respond(&mut self, id: Value, answer: Answer) {
        let msg = match answer {
            Ok(result) => json!({"jsonrpc": "2.0", "id": id, "result": result}),
            Err(message) => json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32000, "message": message}}),
        };
        let _ = self.input.send(msg.to_string());
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        self.notify("exit", Value::Null);
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Where a plugin's program is: in its folder when it names a path or a file there, else on the
/// PATH.
pub fn resolve(argv: &[String], dir: &Path) -> Result<std::path::PathBuf, String> {
    let prog = argv.first().ok_or(t!("plugin-no-program"))?;
    let local = dir.join(prog);
    if prog.contains('/') || local.is_file() { Ok(local) } else { crate::manifest::which(prog).ok_or_else(|| t!("not-installed", program = prog.as_str())) }
}

/// Writes each line to the program, until it stops reading or the app is done with it.
fn write(mut stdin: ChildStdin, lines: &Receiver<String>) {
    while let Ok(line) = lines.recv() {
        if writeln!(stdin, "{line}").and_then(|_| stdin.flush()).is_err() {
            break;
        }
    }
}

/// Reads what the plugin prints: answers go to the calls waiting for them, notifications to
/// `notes`. When it stops, every call still waiting fails.
fn read(stdout: std::process::ChildStdout, waiting: &Waiting, notes: &Sender<Message>, wake: Option<Waker>) {
    let wake = || {
        if let Some(w) = &wake {
            w();
        }
    };
    let mut r = BufReader::new(stdout);
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match r.by_ref().take(LINE_LIMIT).read_until(b'\n', &mut buf) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        if !buf.ends_with(b"\n") && buf.len() as u64 >= LINE_LIMIT {
            // Too long: skip the rest of the line.
            let mut skip = Vec::new();
            if r.read_until(b'\n', &mut skip).is_err() {
                break;
            }
            continue;
        }
        let Ok(v) = serde_json::from_slice::<Value>(&buf) else { continue };
        wake();
        let method = v.get("method").and_then(Value::as_str);
        if let (Some(m), Some(id)) = (method, v.get("id").filter(|i| i.is_u64() || i.is_string())) {
            let _ = notes.send(Message { method: m.to_string(), params: v.get("params").cloned().unwrap_or(Value::Null), id: Some(id.clone()) });
            continue;
        }
        match (v.get("id").and_then(Value::as_u64), method) {
            (Some(id), None) => {
                let Some(tx) = waiting.lock().unwrap_or_else(|e| e.into_inner()).as_mut().and_then(|w| w.remove(&id)) else { continue };
                let a = match (v.get("result"), v.get("error")) {
                    (_, Some(e)) => Err(e.get("message").and_then(Value::as_str).unwrap_or(t!("plugin-failed")).to_string()),
                    (Some(r), None) => Ok(r.clone()),
                    (None, None) => Ok(Value::Null),
                };
                let _ = tx.send(a);
            }
            (None, Some(m)) => {
                let _ = notes.send(Message { method: m.to_string(), params: v.get("params").cloned().unwrap_or(Value::Null), id: None });
            }
            _ => {}
        }
    }
    *waiting.lock().unwrap_or_else(|e| e.into_inner()) = None;
    wake();
}

/// When a plugin was last started, to stop one that keeps crashing.
#[derive(Default)]
pub struct Starts(VecDeque<Instant>);

impl Starts {
    /// True when it may be started again now, counting this start.
    pub fn allow(&mut self) -> bool {
        let now = Instant::now();
        while self.0.front().is_some_and(|t| now.duration_since(*t) > Duration::from_secs(60)) {
            self.0.pop_front();
        }
        if self.0.len() >= RESTARTS {
            return false;
        }
        self.0.push_back(now);
        true
    }
}
