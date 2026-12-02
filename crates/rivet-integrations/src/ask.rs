//! How the tool server asks the person before a change. The window listens on a socket in the
//! person's runtime folder; the tool server writes one line, the ask, and waits for one line
//! back, the answer. The socket is the person's alone (mode 600, in a folder only they can open).

use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use serde_json::{Value, json};

/// How long an ask waits for the person before it counts as a no.
pub const WAIT: Duration = Duration::from_secs(10 * 60);

/// A change a Rivet wants to make through an integration.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ask {
    /// The Rivet, by id.
    pub rivet: String,
    /// The integration, by name ("GitHub").
    pub integration: String,
    /// The tool, by the server's own name ("create_issue").
    pub tool: String,
    /// What it was given, shortened.
    pub detail: String,
    /// Asked every time: the window offers no Allow for This Chat.
    pub once: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Allow,
    /// Allow this tool again without asking, for as long as this conversation's provider runs.
    Always,
    Deny,
}

impl Answer {
    fn word(self) -> &'static str {
        match self {
            Answer::Allow => "allow",
            Answer::Always => "always",
            Answer::Deny => "deny",
        }
    }
}

/// Where the window's socket is for this process: the runtime folder, or the temporary one.
pub fn socket_path() -> PathBuf {
    let dir = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).filter(|d| d.is_dir()).unwrap_or_else(std::env::temp_dir);
    dir.join(format!("riveting-asks-{}.sock", std::process::id()))
}

/// Asks the window at `socket`, and waits for the person. No window, or no answer in [WAIT],
/// is an error.
pub fn ask(socket: &Path, ask: &Ask) -> Result<Answer, String> {
    let mut stream = UnixStream::connect(socket).map_err(|_| "Riveting's window isn't open".to_string())?;
    stream.set_read_timeout(Some(WAIT + Duration::from_secs(5))).map_err(|e| e.to_string())?;
    let line = json!({"rivet": ask.rivet, "integration": ask.integration, "tool": ask.tool, "detail": ask.detail, "once": ask.once});
    writeln!(stream, "{line}").map_err(|e| e.to_string())?;
    let mut answer = String::new();
    BufReader::new(stream).read_line(&mut answer).map_err(|_| "no one answered".to_string())?;
    match answer.trim() {
        "allow" => Ok(Answer::Allow),
        "always" => Ok(Answer::Always),
        "deny" => Ok(Answer::Deny),
        _ => Err("no one answered".into()),
    }
}

/// An ask waiting in the window.
pub struct Pending {
    pub ask: Ask,
    reply: Sender<Answer>,
}

impl Pending {
    pub fn new(ask: Ask) -> (Pending, Receiver<Answer>) {
        let (reply, rx) = channel();
        (Pending { ask, reply }, rx)
    }

    /// Answers it. An ask whose provider has stopped is answered into nothing.
    pub fn answer(self, answer: Answer) {
        let _ = self.reply.send(answer);
    }
}

/// The window's end: asks arrive on [Listener::asks].
pub struct Listener {
    path: PathBuf,
    pub asks: Receiver<Pending>,
}

impl Listener {
    /// Listens at `path`. `wake` is called when an ask arrives, so the window draws it.
    pub fn bind(path: &Path, wake: impl Fn() + Send + Sync + 'static) -> Result<Listener, String> {
        let _ = std::fs::remove_file(path);
        let listener = UnixListener::bind(path).map_err(|e| e.to_string())?;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600)).map_err(|e| e.to_string())?;
        let (tx, asks) = channel();
        let wake = std::sync::Arc::new(wake);
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let (tx, wake) = (tx.clone(), wake.clone());
                std::thread::spawn(move || serve_one(stream, &tx, &*wake));
            }
        });
        Ok(Listener { path: path.to_path_buf(), asks })
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

fn serve_one(stream: UnixStream, tx: &Sender<Pending>, wake: &dyn Fn()) {
    let Ok(mut writer) = stream.try_clone() else { return };
    let mut line = String::new();
    if BufReader::new(stream).take(64 * 1024).read_line(&mut line).is_err() {
        return;
    }
    let Ok(v) = serde_json::from_str::<Value>(&line) else { return };
    let field = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").chars().take(400).collect::<String>();
    let (pending, rx) = Pending::new(Ask { rivet: field("rivet"), integration: field("integration"), tool: field("tool"), detail: field("detail"), once: v.get("once").and_then(Value::as_bool).unwrap_or(false) });
    if tx.send(pending).is_err() {
        return;
    }
    wake();
    let answer = rx.recv_timeout(WAIT).unwrap_or(Answer::Deny);
    let _ = writeln!(writer, "{}", answer.word());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_ask_reaches_the_window_and_its_answer_comes_back() {
        let path = std::env::temp_dir().join(format!("riveting-asks-test-{}.sock", std::process::id()));
        let listener = Listener::bind(&path, || {}).unwrap();
        assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
        let asked = Ask { rivet: "nova".into(), integration: "GitHub".into(), tool: "create_issue".into(), detail: "{\"title\":\"Bug\"}".into(), once: true };
        let window = std::thread::spawn(move || {
            let p = listener.asks.recv_timeout(Duration::from_secs(5)).unwrap();
            let got = p.ask.clone();
            p.answer(Answer::Always);
            (got, listener)
        });
        assert_eq!(ask(&path, &asked), Ok(Answer::Always));
        let (got, listener) = window.join().unwrap();
        assert_eq!(got, asked);
        drop(listener);
        assert!(!path.exists(), "the socket goes with the window");
        assert!(ask(&path, &asked).is_err(), "no window, no yes");
    }
}
