//! How Rivet's apps reach a Rivet Cloud server, with no interface: the saved connection, the
//! device token in the keyring, requests, the event stream, and pairing this computer.
//!
//! Every request goes through `curl`, as `rivet-accounts` and `rivet-cal` do, so no app grows an
//! HTTP library or an async runtime. The token goes to curl in a config on its standard input,
//! never on its command line, and lives in the desktop's keyring, never in a file.
//!
//! One connection per computer, shared by every app: `~/.config/rivet-cloud/connection` holds the
//! server's address and this device's id and name.

pub mod settings;
pub mod status;
#[cfg(feature = "ui")]
pub mod ui;

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Called from the event stream's thread after each thing it hears, so a window can redraw.
pub type Wake = Arc<dyn Fn() + Send + Sync>;

/// The paired server: where it is, and this device's token for it.
#[derive(Clone)]
pub struct Server {
    pub url: String,
    pub device: String,
    pub device_name: String,
    token: String,
}

impl std::fmt::Debug for Server {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Server").field("url", &self.url).field("device", &self.device).field("device_name", &self.device_name).finish_non_exhaustive()
    }
}

fn file() -> PathBuf {
    rivet_xdg::places::config_home().join("rivet-cloud/connection")
}

fn attrs(url: &str) -> [(&str, &str); 3] {
    [("service", "rivet-cloud"), ("kind", "device-token"), ("server", url)]
}

/// A server's address as typed: https unless it says otherwise, with no slash at the end.
pub fn address(typed: &str) -> Result<String, String> {
    let t = typed.trim().trim_end_matches('/');
    if t.is_empty() || t.contains(char::is_whitespace) {
        return Err("Type the server's address, such as https://cloud.example.com.".into());
    }
    Ok(if t.starts_with("https://") || t.starts_with("http://") { t.to_string() } else { format!("https://{t}") })
}

/// Runs curl with the token in its config, and the reply's status after the body.
fn curl(token: Option<&str>, args: &[&str]) -> Result<(u16, Value), String> {
    let mut child = Command::new("curl").args(["-sS", "-K", "-", "-w", "\n%{http_code}", "--max-time", "120"]).args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|_| "Reaching a server needs curl. Install curl.".to_string())?;
    let config = token.map(|t| format!("header = \"Authorization: Bearer {t}\"\n")).unwrap_or_default();
    child.stdin.take().expect("a pipe").write_all(config.as_bytes()).map_err(|e| e.to_string())?;
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(format!("The server can't be reached: {}", err.trim().trim_start_matches("curl: ")));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let (body, code) = text.rsplit_once('\n').unwrap_or(("", &text));
    let code = code.trim().parse().map_err(|_| "That address didn't answer like a Rivet Cloud server.".to_string())?;
    Ok((code, serde_json::from_str(body).unwrap_or(Value::Null)))
}

/// A request's body for curl, from JSON. Big bodies go through a file, since a command line
/// has a limit; the file is private and removed after.
struct Body {
    args: Vec<String>,
    file: Option<PathBuf>,
}

impl Body {
    fn new(body: Option<&Value>) -> Result<Body, String> {
        let Some(b) = body else { return Ok(Body { args: Vec::new(), file: None }) };
        let text = b.to_string();
        let mut args = vec!["-H".to_string(), "Content-Type: application/json".to_string(), "--data-binary".to_string()];
        if text.len() < 64 * 1024 {
            args.push(text);
            return Ok(Body { args, file: None });
        }
        let dir = rivet_xdg::places::cache_home().join("rivet-cloud");
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let file = dir.join(format!("upload-{}", std::process::id()));
        let mut f = std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode_private().open(&file).map_err(|e| e.to_string())?;
        f.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
        args.push(format!("@{}", file.display()));
        Ok(Body { args, file: Some(file) })
    }
}

impl Drop for Body {
    fn drop(&mut self) {
        if let Some(f) = &self.file {
            let _ = std::fs::remove_file(f);
        }
    }
}

trait Private {
    fn mode_private(&mut self) -> &mut Self;
}

impl Private for std::fs::OpenOptions {
    fn mode_private(&mut self) -> &mut Self {
        std::os::unix::fs::OpenOptionsExt::mode(self, 0o600)
    }
}

impl Server {
    /// The server this computer is paired with, if it is.
    pub fn saved() -> Option<Server> {
        let text = std::fs::read_to_string(file()).ok()?;
        let get = |k: &str| text.lines().find_map(|l| l.strip_prefix(k)?.strip_prefix('=')).map(str::to_string);
        let url = get("url")?;
        let token = rivet_xdg::keyring::lookup(&attrs(&url))?;
        Some(Server { device: get("device").unwrap_or_default(), device_name: get("name").unwrap_or_default(), url, token })
    }

    /// This device's token, for an app that makes its own requests through curl (Rivet
    /// Calendar's CalDAV sync). It goes in a header on curl's input, never on a command line or
    /// in a file.
    pub fn token(&self) -> &str {
        &self.token
    }

    /// A server and token given directly, as `riveting say --server` takes them.
    pub fn with_token(url: &str, token: &str) -> Result<Server, String> {
        Ok(Server { url: address(url)?, device: String::new(), device_name: String::new(), token: token.trim().to_string() })
    }

    /// Pairs this computer with a code a paired device showed, keeps the token in the keyring
    /// and saves the connection. Replaces a connection already saved.
    pub fn pair(typed_url: &str, code: &str, device_name: &str) -> Result<Server, String> {
        let url = address(typed_url)?;
        let code = code.trim();
        if code.is_empty() {
            return Err("Type the pairing code a paired device shows.".into());
        }
        let body = Body::new(Some(&json!({ "code": code, "device": device_name.trim() })))?;
        let mut args: Vec<&str> = vec!["-X", "POST"];
        args.extend(body.args.iter().map(String::as_str));
        let path = format!("{url}/api/v1/pair");
        args.push(&path);
        let (status, reply) = curl(None, &args)?;
        if status >= 400 {
            return Err(reply["error"].as_str().map(str::to_string).unwrap_or_else(|| format!("The server answered {status}.")));
        }
        let token = reply["token"].as_str().ok_or("That address didn't answer like a Rivet Cloud server.")?.to_string();
        let server = Server { url, device: reply["device"]["id"].as_str().unwrap_or_default().to_string(), device_name: reply["device"]["name"].as_str().unwrap_or_default().to_string(), token };
        if let Some(old) = Server::saved().filter(|o| o.url != server.url) {
            rivet_xdg::keyring::clear(&attrs(&old.url));
        }
        rivet_xdg::keyring::store(&format!("Rivet Cloud at {}", server.url), &attrs(&server.url), &server.token)?;
        let f = file();
        std::fs::create_dir_all(f.parent().expect("a folder")).map_err(|e| e.to_string())?;
        std::fs::write(&f, format!("url={}\ndevice={}\nname={}\n", server.url, server.device, server.device_name)).map_err(|e| format!("Couldn't save the connection: {e}"))?;
        Ok(server)
    }

    /// Forgets this computer on the server, when it can be reached, then here.
    pub fn forget(&self) -> Result<(), String> {
        if !self.device.is_empty() {
            match self.call("DELETE", &format!("/api/v1/devices/{}", self.device), None) {
                Ok(_) => {}
                Err(e) if e.contains("can't be reached") || e.contains("isn't paired") => {}
                Err(e) => return Err(e),
            }
        }
        rivet_xdg::keyring::clear(&attrs(&self.url));
        let _ = std::fs::remove_file(file());
        Ok(())
    }

    /// One request. An error is a sentence to show.
    pub fn call(&self, method: &str, path: &str, body: Option<Value>) -> Result<Value, String> {
        let body = Body::new(body.as_ref())?;
        let url = format!("{}{path}", self.url);
        let mut args: Vec<&str> = vec!["-X", method];
        args.extend(body.args.iter().map(String::as_str));
        args.push(&url);
        let (status, reply) = curl(Some(&self.token), &args)?;
        match status {
            s if s < 400 => Ok(reply),
            401 => Err("This computer isn't paired with the server any more. Pair it again.".into()),
            s => Err(reply["error"].as_str().map(str::to_string).unwrap_or_else(|| format!("The server answered {s}."))),
        }
    }

    /// Sends a file's bytes (or none, for a DELETE) and gives the status with the answer, for
    /// requests whose refusals the app handles itself (a 409 from Notes sync). The bytes go
    /// through a private file, as a note can be bigger than a command line.
    pub fn send(&self, method: &str, path: &str, bytes: Option<&[u8]>) -> Result<(u16, Value), String> {
        let url = format!("{}{path}", self.url);
        let mut args: Vec<String> = vec!["-X".into(), method.into()];
        let mut file = None;
        if let Some(b) = bytes {
            let dir = rivet_xdg::places::cache_home().join("rivet-cloud");
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            let f = dir.join(format!("upload-{}-{:?}", std::process::id(), std::thread::current().id()).replace(['(', ')'], ""));
            std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode_private().open(&f).and_then(|mut o| o.write_all(b)).map_err(|e| e.to_string())?;
            args.extend(["-H".into(), "Content-Type: application/octet-stream".into(), "--data-binary".into(), format!("@{}", f.display())]);
            file = Some(Body { args: Vec::new(), file: Some(f) });
        }
        args.push(url);
        let r = curl(Some(&self.token), &args.iter().map(String::as_str).collect::<Vec<_>>());
        drop(file);
        match r? {
            (401, _) => Err("This computer isn't paired with the server any more. Pair it again.".into()),
            other => Ok(other),
        }
    }

    /// Downloads a file to `to`, through a file beside it that's renamed into place, so a half
    /// download never stands in for the file.
    pub fn download(&self, path: &str, to: &std::path::Path) -> Result<(), String> {
        let tmp = to.with_file_name(format!(".{}.rivet-download", to.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()));
        if let Some(dir) = to.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let url = format!("{}{path}", self.url);
        let out = tmp.display().to_string();
        let r = curl(Some(&self.token), &["-o", &out, &url]);
        match r {
            Ok((200, _)) => std::fs::rename(&tmp, to).map_err(|e| e.to_string()),
            other => {
                let _ = std::fs::remove_file(&tmp);
                match other {
                    Ok((401, _)) => Err("This computer isn't paired with the server any more. Pair it again.".into()),
                    Ok((s, _)) => Err(format!("The server answered {s}.")),
                    Err(e) => Err(e),
                }
            }
        }
    }

    /// Follows the event stream from after `last` on a thread of its own, reconnecting with
    /// the last id heard when it drops.
    pub fn follow(&self, last: u64, wake: Option<Wake>) -> Follow {
        let (tx, rx) = channel();
        let stop = Arc::new(AtomicBool::new(false));
        let child: Arc<Mutex<Option<Child>>> = Arc::new(Mutex::new(None));
        let (server, stop2, child2) = (self.clone(), stop.clone(), child.clone());
        std::thread::Builder::new().name("rivet-cloud-events".into()).spawn(move || server.listen(last, &tx, &stop2, &child2, wake)).expect("a thread");
        Follow { rx, stop, child }
    }

    fn listen(&self, mut last: u64, tx: &Sender<Heard>, stop: &AtomicBool, child: &Mutex<Option<Child>>, wake: Option<Wake>) {
        let tell = |h: Heard| {
            let ok = tx.send(h).is_ok();
            if let Some(w) = &wake {
                w();
            }
            ok
        };
        let mut wait = Duration::from_secs(1);
        while !stop.load(Ordering::Relaxed) {
            let header = format!("Last-Event-ID: {last}");
            let url = format!("{}/api/v1/events", self.url);
            let spawned = Command::new("curl").args(["-sSN", "-K", "-", "-H", &header, "--fail", &url]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn();
            let mut c = match spawned {
                Ok(c) => c,
                Err(_) => {
                    tell(Heard::Down("Reaching a server needs curl. Install curl.".into()));
                    return;
                }
            };
            let _ = c.stdin.take().expect("a pipe").write_all(format!("header = \"Authorization: Bearer {}\"\n", self.token).as_bytes());
            let out = c.stdout.take().expect("a pipe");
            *child.lock().unwrap_or_else(|e| e.into_inner()) = Some(c);
            let mut up = false;
            let mut id = None;
            for line in BufReader::new(out).lines() {
                let Ok(line) = line else { break };
                if !up {
                    up = true;
                    wait = Duration::from_secs(1);
                    if !tell(Heard::Up) {
                        return;
                    }
                }
                if let Some(n) = line.strip_prefix("id: ") {
                    id = n.trim().parse().ok();
                } else if let Some(data) = line.strip_prefix("data: ")
                    && let Ok(event) = serde_json::from_str::<Value>(data)
                {
                    if let Some(n) = id.take() {
                        last = n;
                    }
                    if !tell(Heard::Event(event)) {
                        return;
                    }
                }
            }
            if let Some(mut c) = child.lock().unwrap_or_else(|e| e.into_inner()).take() {
                let _ = c.kill();
                let _ = c.wait();
            }
            if stop.load(Ordering::Relaxed) || !tell(Heard::Down("Rivet Cloud isn't reachable.".into())) {
                return;
            }
            std::thread::sleep(wait);
            wait = (wait * 2).min(Duration::from_secs(30));
        }
    }
}

/// What the event stream heard.
#[derive(Debug)]
pub enum Heard {
    /// The stream is open again.
    Up,
    /// It dropped; it retries on its own.
    Down(String),
    Event(Value),
}

/// The event stream, followed until this is dropped.
pub struct Follow {
    pub rx: Receiver<Heard>,
    stop: Arc<AtomicBool>,
    child: Arc<Mutex<Option<Child>>>,
}

impl Drop for Follow {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(mut c) = self.child.lock().unwrap_or_else(|e| e.into_inner()).take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_is_https_unless_it_says_otherwise() {
        assert_eq!(address("cloud.example.com/").unwrap(), "https://cloud.example.com");
        assert_eq!(address(" http://127.0.0.1:8080 ").unwrap(), "http://127.0.0.1:8080");
        assert!(address("").is_err());
        assert!(address("two words").is_err());
    }

    /// Against a running server: RIVET_CLOUD_E2E_URL and a computer's RIVET_CLOUD_E2E_TOKEN.
    /// Pairs as a second computer with the connection in a folder of its own, calls the server
    /// with the saved pairing, then forgets it, which clears the keyring too.
    #[test]
    #[ignore]
    fn a_computer_pairs_with_a_code_and_forgets() {
        let url = std::env::var("RIVET_CLOUD_E2E_URL").unwrap();
        let owner = Server::with_token(&url, &std::env::var("RIVET_CLOUD_E2E_TOKEN").unwrap()).unwrap();
        let dir = std::env::temp_dir().join(format!("rivet-cloud-client-{}", std::process::id()));
        // SAFETY: this test is run on its own, so no other thread reads the environment.
        unsafe { std::env::set_var("XDG_CONFIG_HOME", &dir) };
        let code = owner.call("POST", "/api/v1/pairings", Some(json!({ "kind": "computer" }))).unwrap()["code"].as_str().unwrap().to_string();
        assert!(Server::pair(&url, "000000", "Test computer").is_err(), "a wrong code is refused");
        let paired = Server::pair(&url, &code, "Test computer").unwrap();
        assert_eq!(paired.device_name, "Test computer");
        let saved = Server::saved().expect("the pairing is saved");
        assert_eq!(saved.url, paired.url);
        assert!(!std::fs::read_to_string(file()).unwrap().contains(&saved.token), "the token stays out of the file");
        assert_eq!(saved.call("GET", "/api/v1/me", None).unwrap()["device"]["name"], "Test computer");
        saved.forget().unwrap();
        assert!(Server::saved().is_none());
        assert!(saved.call("GET", "/api/v1/me", None).is_err(), "the server forgot it too");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_server_never_shows_its_token() {
        let s = Server::with_token("cloud.example.com", "secret-token-value").unwrap();
        assert!(!format!("{s:?}").contains("secret-token-value"));
    }
}
