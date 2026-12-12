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

/// The listening end's socket, and the pass a tool server shows there when the listening end
/// wants one ([Listener::bind_serving]'s `passes`): the server hands each Rivet's tool server
/// its own, and answers it as that Rivet's whatever it claims.
#[derive(Clone, Debug, Default)]
pub struct Door {
    pub path: PathBuf,
    pub pass: Option<String>,
}

impl Door {
    pub fn new(path: PathBuf, pass: Option<String>) -> Door {
        Door { path, pass }
    }

    /// The line sent, with the pass when there is one.
    fn line(&self, mut v: Value) -> Value {
        if let Some(p) = &self.pass {
            v["pass"] = json!(p);
        }
        v
    }
}

/// Asks the window at `socket`, and waits for the person. No window, or no answer in [WAIT],
/// is an error.
pub fn ask(socket: &Path, ask: &Ask) -> Result<Answer, String> {
    ask_at(&Door::new(socket.to_path_buf(), None), ask)
}

/// The same, through a door that may want a pass.
pub fn ask_at(door: &Door, ask: &Ask) -> Result<Answer, String> {
    let mut stream = UnixStream::connect(&door.path).map_err(|_| "Riveting's window isn't open".to_string())?;
    stream.set_read_timeout(Some(WAIT + Duration::from_secs(5))).map_err(|e| e.to_string())?;
    let line = door.line(json!({"rivet": ask.rivet, "integration": ask.integration, "tool": ask.tool, "detail": ask.detail, "once": ask.once}));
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

/// What the listening end answers when a tool server asks for an integration's key: given the
/// Rivet its pass is for (empty where no pass is wanted) and the integration's id. Only Burrow
/// Bubble answers: there the tool server has no keyring, and the keys are the server's.
pub type Keys = std::sync::Arc<KeyFn>;
pub type KeyFn = dyn Fn(&str, &str) -> Option<String> + Send + Sync;

/// Which Rivet a pass is for, None for a pass the listening end didn't give out.
pub type Passes = std::sync::Arc<PassFn>;
pub type PassFn = dyn Fn(&str) -> Option<String> + Send + Sync;

/// Asks the listening end for an integration's key. None when it has none, or won't say.
pub fn key(socket: &Path, id: &str) -> Option<String> {
    key_at(&Door::new(socket.to_path_buf(), None), id)
}

/// The same, through a door that may want a pass.
pub fn key_at(door: &Door, id: &str) -> Option<String> {
    let mut stream = UnixStream::connect(&door.path).ok()?;
    stream.set_read_timeout(Some(Duration::from_secs(10))).ok()?;
    writeln!(stream, "{}", door.line(json!({"key": id}))).ok()?;
    let mut line = String::new();
    BufReader::new(stream).take(256 * 1024).read_line(&mut line).ok()?;
    serde_json::from_str::<Value>(&line).ok()?.get("key")?.as_str().map(str::to_string)
}

/// What the listening end answers a request that is neither a key nor an ask: one JSON line
/// in, one back. Burrow Bubble runs the apps connected under its own Composio key this way
/// ([crate::serve::Server::with_apps_via]), so its key stays in the server's own process. It
/// can ask the person through [Asking], as an ask from the tool server would.
pub type Requests = std::sync::Arc<RequestFn>;
pub type RequestFn = dyn Fn(&Value, &Asking) -> Value + Send + Sync;

/// Asks the person from the listening end, as an ask arriving on the socket does.
#[derive(Clone)]
pub struct Asking {
    tx: Sender<Pending>,
    wake: std::sync::Arc<dyn Fn() + Send + Sync>,
}

impl Asking {
    /// The person's answer, or no when no one answers in [WAIT].
    pub fn ask(&self, ask: Ask) -> Answer {
        let (pending, rx) = Pending::new(ask);
        if self.tx.send(pending).is_err() {
            return Answer::Deny;
        }
        (self.wake)();
        rx.recv_timeout(WAIT).unwrap_or(Answer::Deny)
    }
}

/// Sends a request to the listening end and waits for its answer, which may wait on the person.
pub fn request(socket: &Path, request: &Value) -> Result<Value, String> {
    request_at(&Door::new(socket.to_path_buf(), None), request)
}

/// The same, through a door that may want a pass.
pub fn request_at(door: &Door, request: &Value) -> Result<Value, String> {
    let mut stream = UnixStream::connect(&door.path).map_err(|_| "The server isn't answering".to_string())?;
    stream.set_read_timeout(Some(WAIT + Duration::from_secs(60))).map_err(|e| e.to_string())?;
    writeln!(stream, "{}", door.line(request.clone())).map_err(|e| e.to_string())?;
    let mut line = String::new();
    BufReader::new(stream).take(16 * 1024 * 1024).read_line(&mut line).map_err(|_| "The server didn't answer".to_string())?;
    serde_json::from_str(&line).map_err(|_| "The server didn't answer".to_string())
}

/// The window's end: asks arrive on [Listener::asks].
pub struct Listener {
    path: PathBuf,
    pub asks: Receiver<Pending>,
}

impl Listener {
    /// Listens at `path`. `wake` is called when an ask arrives, so the window draws it.
    pub fn bind(path: &Path, wake: impl Fn() + Send + Sync + 'static) -> Result<Listener, String> {
        Listener::bind_with(path, wake, None)
    }

    /// The same, answering requests for keys with `keys` too.
    pub fn bind_with(path: &Path, wake: impl Fn() + Send + Sync + 'static, keys: Option<Keys>) -> Result<Listener, String> {
        Listener::bind_serving(path, wake, keys, None, None)
    }

    /// The same, answering other requests with `requests` too. With `passes`, every line must
    /// carry a pass it knows, and is answered as the Rivet the pass is for: a key only that
    /// Rivet may have, an ask and a request in that Rivet's name. A line without one gets no key,
    /// no answer to its request and a no to its ask.
    pub fn bind_serving(path: &Path, wake: impl Fn() + Send + Sync + 'static, keys: Option<Keys>, requests: Option<Requests>, passes: Option<Passes>) -> Result<Listener, String> {
        let _ = std::fs::remove_file(path);
        let listener = UnixListener::bind(path).map_err(|e| e.to_string())?;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600)).map_err(|e| e.to_string())?;
        let (tx, asks) = channel();
        let wake: std::sync::Arc<dyn Fn() + Send + Sync> = std::sync::Arc::new(wake);
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let (tx, wake, keys, requests, passes) = (tx.clone(), wake.clone(), keys.clone(), requests.clone(), passes.clone());
                std::thread::spawn(move || serve_one(stream, Asking { tx, wake }, keys.as_deref(), requests.as_deref(), passes.as_deref()));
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

fn serve_one(stream: UnixStream, asking: Asking, keys: Option<&KeyFn>, requests: Option<&RequestFn>, passes: Option<&PassFn>) {
    let Ok(mut writer) = stream.try_clone() else { return };
    let mut line = String::new();
    if BufReader::new(stream).take(1024 * 1024).read_line(&mut line).is_err() {
        return;
    }
    let Ok(mut v) = serde_json::from_str::<Value>(&line) else { return };
    // Where passes are wanted, the Rivet is the pass's, never what the line says.
    let rivet = match passes {
        Some(p) => v.get("pass").and_then(Value::as_str).and_then(p),
        None => Some(v.get("rivet").and_then(Value::as_str).unwrap_or("").to_string()),
    };
    if let Some(id) = v.get("key").and_then(Value::as_str) {
        let key = rivet.as_deref().and_then(|r| keys.and_then(|k| k(r, id)));
        let _ = writeln!(writer, "{}", json!({ "key": key }));
        return;
    }
    if v.get("apps").is_some() {
        let answer = match (requests, &rivet) {
            (Some(r), Some(rivet)) => {
                v["rivet"] = json!(rivet);
                r(&v, &asking)
            }
            (Some(_), None) => json!({"error": "This tool server's pass isn't one this server gave out."}),
            (None, _) => json!({"error": "Nothing here answers that."}),
        };
        let _ = writeln!(writer, "{answer}");
        return;
    }
    let Some(rivet) = rivet else {
        let _ = writeln!(writer, "{}", Answer::Deny.word());
        return;
    };
    let field = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").chars().take(400).collect::<String>();
    let answer = asking.ask(Ask { rivet: rivet.chars().take(400).collect(), integration: field("integration"), tool: field("tool"), detail: field("detail"), once: v.get("once").and_then(Value::as_bool).unwrap_or(false) });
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

    #[test]
    fn a_key_is_answered_only_where_keys_are_kept() {
        let path = std::env::temp_dir().join(format!("riveting-keys-test-{}.sock", std::process::id()));
        let keys: Keys = std::sync::Arc::new(|_: &str, id: &str| (id == "github").then(|| "sample-key-not-a-key".to_string()));
        let listener = Listener::bind_with(&path, || {}, Some(keys)).unwrap();
        assert_eq!(key(&path, "github").as_deref(), Some("sample-key-not-a-key"));
        assert_eq!(key(&path, "linear"), None);
        drop(listener);
        let window = Listener::bind(&path, || {}).unwrap();
        assert_eq!(key(&path, "github"), None, "the window keeps no keys to hand out");
        drop(window);
    }

    #[test]
    fn where_passes_are_wanted_a_line_is_answered_only_as_its_passs_rivet() {
        let path = std::env::temp_dir().join(format!("riveting-passes-test-{}.sock", std::process::id()));
        let keys: Keys = std::sync::Arc::new(|rivet: &str, id: &str| (rivet == "nova" && id == "github").then(|| "sample-key-not-a-key".to_string()));
        let requests: Requests = std::sync::Arc::new(|v: &Value, _: &Asking| json!({ "for": v["rivet"] }));
        let passes: Passes = std::sync::Arc::new(|p: &str| match p {
            "nova-pass" => Some("nova".to_string()),
            "ada-pass" => Some("ada".to_string()),
            _ => None,
        });
        let listener = Listener::bind_serving(&path, || {}, Some(keys), Some(requests), Some(passes)).unwrap();
        let door = |pass: Option<&str>| Door::new(path.clone(), pass.map(str::to_string));
        assert_eq!(key_at(&door(Some("nova-pass")), "github").as_deref(), Some("sample-key-not-a-key"));
        assert_eq!(key_at(&door(Some("ada-pass")), "github"), None, "Ada's tool server gets no key of Nova's");
        assert_eq!(key_at(&door(None), "github"), None, "nor does a caller with no pass");
        assert_eq!(key_at(&door(Some("guessed")), "github"), None, "or a pass the server didn't give out");
        assert_eq!(request_at(&door(Some("ada-pass")), &json!({ "apps": "call", "rivet": "nova" })).unwrap(), json!({ "for": "ada" }), "a request is the pass's Rivet's, whatever it claims");
        assert!(request_at(&door(None), &json!({ "apps": "call", "rivet": "nova" })).unwrap()["error"].is_string());
        let asked = Ask { rivet: "nova".into(), integration: "GitHub".into(), tool: "create_issue".into(), ..Default::default() };
        assert_eq!(ask_at(&door(None), &asked), Ok(Answer::Deny), "an ask with no pass is a no, and the person isn't asked");
        assert!(listener.asks.try_recv().is_err());
        let window = std::thread::spawn(move || {
            let p = listener.asks.recv_timeout(Duration::from_secs(5)).unwrap();
            let got = p.ask.rivet.clone();
            p.answer(Answer::Allow);
            (got, listener)
        });
        assert_eq!(ask_at(&door(Some("ada-pass")), &asked), Ok(Answer::Allow));
        let (got, _listener) = window.join().unwrap();
        assert_eq!(got, "ada", "the person is asked in the name of the pass's Rivet");
    }
}
