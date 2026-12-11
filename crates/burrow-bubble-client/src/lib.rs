//! How Rivet's apps reach a Burrow Bubble server, with no interface: the saved connection, the
//! device token in the keyring, requests, the event stream, and pairing this computer.
//!
//! Every request goes through `curl`, as `rivet-accounts` and `rivet-cal` do, so no app grows an
//! HTTP library or an async runtime. The token goes to curl in a config on its standard input,
//! never on its command line, and lives in the desktop's keyring, never in a file.
//!
//! One connection per computer, shared by every app: `~/.config/burrow-bubble/connection` holds the
//! server's address and this device's id and name.
//!
//! A server that moves to a new address keeps its pairings: `Server::change_address` checks that
//! the new address is the same server with this device's token, then moves the connection and
//! the token there and keeps the old addresses as `was`. Each app's own sync code takes a journal
//! that names an old address as this server's, and writes the new one on its next pass
//! (`Server::same`, `Server::rebase`), so nothing is paired or sent again.

pub mod ai;
pub mod apps;
pub mod desktop;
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
    /// The addresses this server had before it moved, newest first.
    pub was: Vec<String>,
    token: String,
}

impl std::fmt::Debug for Server {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Server").field("url", &self.url).field("device", &self.device).field("device_name", &self.device_name).field("was", &self.was).finish_non_exhaustive()
    }
}

/// `~/.config/burrow-bubble`: the connection, the apps' switches and settings. Burrow Bubble was
/// Rivet Cloud until December 2026, so the first call moves `~/.config/rivet-cloud` here when
/// there's no new folder yet.
pub fn config_dir() -> PathBuf {
    static MOVED: std::sync::Once = std::sync::Once::new();
    let home = rivet_xdg::places::config_home();
    MOVED.call_once(|| carry_old_config(&home));
    home.join("burrow-bubble")
}

fn carry_old_config(home: &std::path::Path) {
    let (old, new) = (home.join("rivet-cloud"), home.join("burrow-bubble"));
    if !new.exists() && old.is_dir() {
        let _ = std::fs::rename(&old, &new);
    }
}

fn file() -> PathBuf {
    config_dir().join("connection")
}

fn attrs(url: &str) -> [(&str, &str); 3] {
    [("service", "burrow-bubble"), ("kind", "device-token"), ("server", url)]
}

/// The token's keyring entry while the server was Rivet Cloud.
fn old_attrs(url: &str) -> [(&str, &str); 3] {
    [("service", "rivet-cloud"), ("kind", "device-token"), ("server", url)]
}

/// The token for `url` kept under Rivet Cloud's name, moved to Burrow Bubble's: stored under the
/// new name, then removed under the old one once that worked.
fn carry_old_token(url: &str, keys: &dyn Keys) -> Option<String> {
    let token = keys.lookup(&old_attrs(url))?;
    if keys.store(&format!("Burrow Bubble at {url}"), &attrs(url), &token).is_ok() {
        keys.clear(&old_attrs(url));
    }
    Some(token)
}

/// A server's address as typed: https unless it says otherwise, with no slash at the end.
pub fn address(typed: &str) -> Result<String, String> {
    let t = typed.trim().trim_end_matches('/');
    if t.is_empty() || t.contains(char::is_whitespace) {
        return Err("Type the server's address, such as https://cloud.example.com.".into());
    }
    Ok(if t.starts_with("https://") || t.starts_with("http://") { t.to_string() } else { format!("https://{t}") })
}

/// The address a server's answers send requests on to, when they do (a 301 to a new host, or
/// http to https), noted with the address it came from: `old new`.
fn redirect_file() -> PathBuf {
    config_dir().join("moved")
}

/// The address of the server this computer is paired with, read without the keyring, so a
/// window can show it while it draws.
pub fn saved_address() -> Option<String> {
    Server::read(&std::fs::read_to_string(file()).ok()?).map(|s| s.url)
}

/// The new address a server at `url` has been sending requests on to, if it has. Read from a
/// small file, without the keyring, so a window can ask while it draws.
pub fn redirected(url: &str) -> Option<String> {
    let text = std::fs::read_to_string(redirect_file()).ok()?;
    let (from, to) = text.trim().split_once(' ')?;
    (from == url && to != url).then(|| to.to_string())
}

/// What a request to a server that sends it on says, in place of following it: the person
/// chooses the new address, so a token never goes somewhere they didn't pick.
/// Change Address… at an address whose server doesn't know this computer's token. The Change
/// Address form offers to pair there instead when it sees this.
pub const UNKNOWN_HERE: &str = "The server at that address doesn't know this computer, so it's another server. Check the address.";

/// Removes the pairing with the server at `url` from this computer alone: the connection, its
/// token in the keyring and any new address noted for it. For a server that's gone, or that no
/// longer knows this computer. What the apps synced stays.
pub fn forget_here(url: &str) -> Result<(), String> {
    unpair(url, &Desktop, &file(), &redirect_file())
}

fn unpair(url: &str, keys: &dyn Keys, path: &std::path::Path, moved: &std::path::Path) -> Result<(), String> {
    keys.clear(&attrs(url));
    keys.clear(&old_attrs(url));
    let _ = std::fs::remove_file(moved);
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!("Couldn't remove the connection: {e}")),
        _ => Ok(()),
    }
}

fn moved_error(new: &str) -> String {
    format!("Burrow Bubble answers at {new} now. Use the new address in Burrow Bubble Preferences.")
}

/// The server's new address from where one request was sent on to: the redirect without the
/// part of the request after the server's address. None when it can't be told apart.
fn base_of(requested: &str, base: &str, redirect: &str) -> Option<String> {
    let rest = requested.strip_prefix(base)?;
    let path = rest.split('?').next().unwrap_or(rest);
    let redirect = redirect.split('?').next().unwrap_or(redirect);
    let new = redirect.strip_suffix(path)?.trim_end_matches('/');
    (new.starts_with("https://") || new.starts_with("http://")).then(|| new.to_string()).filter(|n| n != base)
}

/// Runs curl with the token in its config: the reply's status, its body, and where it sends the
/// request on to, if it does.
fn curl(token: Option<&str>, args: &[&str]) -> Result<(u16, Value, Option<String>), String> {
    curl_with(token, "", args)
}

/// The same, with `more` lines for curl's config, which goes to it on its standard input with
/// the token, so nothing in them is on its command line.
fn curl_with(token: Option<&str>, more: &str, args: &[&str]) -> Result<(u16, Value, Option<String>), String> {
    let mut child = Command::new("curl").args(["-sS", "-K", "-", "-w", "\n%{http_code} %{redirect_url}", "--max-time", "120"]).args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|_| "Reaching a server needs curl. Install curl.".to_string())?;
    let config = token.map(bearer_line).unwrap_or_default() + more;
    child.stdin.take().expect("a pipe").write_all(config.as_bytes()).map_err(|e| e.to_string())?;
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(format!("The server can't be reached: {}", err.trim().trim_start_matches("curl: ")));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let (body, tail) = text.rsplit_once('\n').unwrap_or(("", &text));
    let (code, to) = tail.trim().split_once(' ').unwrap_or((tail.trim(), ""));
    let code: u16 = code.trim().parse().map_err(|_| "That address didn't answer like a Burrow Bubble server.".to_string())?;
    let to = (300..400).contains(&code).then(|| to.trim().to_string()).filter(|t| !t.is_empty());
    Ok((code, serde_json::from_str(body).unwrap_or(Value::Null), to))
}

/// The token's line for curl's config.
fn bearer_line(token: &str) -> String {
    format!("header = {}\n", config_value(&format!("Authorization: Bearer {token}")))
}

/// Whether a token a server gave when pairing is one: only the characters a token is made of, so
/// nothing in it can be read as more of curl's config or the connection file.
fn token_ok(token: &str) -> bool {
    !token.is_empty() && token.len() <= 512 && token.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'~' | b'-'))
}

/// Text from a server for the connection file, on one line.
fn one_line(s: &str) -> String {
    s.chars().filter(|c| !c.is_control()).collect()
}

/// A value in curl's config, in double quotes, with backslashes, quotes and line ends escaped.
fn config_value(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A request's body for curl, from JSON: in curl's config on its standard input, never on its
/// command line, where any user of the computer could read it. Big bodies go through a file; the
/// file is private and removed after.
struct Body {
    args: Vec<String>,
    config: String,
    file: Option<PathBuf>,
}

impl Body {
    fn new(body: Option<&Value>) -> Result<Body, String> {
        let Some(b) = body else { return Ok(Body { args: Vec::new(), config: String::new(), file: None }) };
        let text = b.to_string();
        let mut args = vec!["-H".to_string(), "Content-Type: application/json".to_string()];
        if text.len() < 64 * 1024 {
            return Ok(Body { args, config: format!("data-binary = {}\n", config_value(&text)), file: None });
        }
        args.push("--data-binary".to_string());
        let dir = rivet_xdg::places::cache_home().join("burrow-bubble");
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let file = dir.join(format!("upload-{}", std::process::id()));
        let mut f = std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode_private().open(&file).map_err(|e| e.to_string())?;
        f.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
        args.push(format!("@{}", file.display()));
        Ok(Body { args, config: String::new(), file: Some(file) })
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
        let mut s = Server::read(&std::fs::read_to_string(file()).ok()?)?;
        s.token = rivet_xdg::keyring::lookup(&attrs(&s.url)).or_else(|| carry_old_token(&s.url, &Desktop))?;
        Some(s)
    }

    /// The connection file's lines, without the token.
    fn read(text: &str) -> Option<Server> {
        let get = |k: &str| text.lines().find_map(|l| l.strip_prefix(k)?.strip_prefix('=')).map(str::to_string);
        let was = text.lines().filter_map(|l| l.strip_prefix("was=")).map(str::to_string).collect();
        Some(Server { url: get("url")?, device: get("device").unwrap_or_default(), device_name: get("name").unwrap_or_default(), was, token: String::new() })
    }

    fn text(&self) -> String {
        let was: String = self.was.iter().map(|w| format!("was={w}\n")).collect();
        format!("url={}\ndevice={}\nname={}\n{was}", self.url, self.device, self.device_name)
    }

    /// Whether an address a journal kept is this server's, now or before it moved.
    pub fn same(&self, url: &str) -> bool {
        let url = url.trim_end_matches('/');
        url == self.url || self.was.iter().any(|w| w == url)
    }

    /// An address on one of this server's old addresses, moved to its address now. None when
    /// it's already on the new one, or on another server.
    pub fn rebase(&self, url: &str) -> Option<String> {
        self.was.iter().find_map(|w| {
            let rest = url.strip_prefix(w.as_str())?;
            (rest.is_empty() || rest.starts_with('/') || rest.starts_with('?')).then(|| format!("{}{rest}", self.url))
        })
    }

    /// The new address this server's answers have been sending requests on to, if they have
    /// since it last moved.
    pub fn redirected(&self) -> Option<String> {
        redirected(&self.url)
    }

    /// Notes where this server's answers send requests on to, and gives the error that says so.
    fn note_redirect(&self, requested: &str, to: &str) -> String {
        match base_of(requested, &self.url, to) {
            Some(new) => {
                let _ = std::fs::create_dir_all(redirect_file().parent().expect("a folder"));
                let _ = std::fs::write(redirect_file(), format!("{} {new}\n", self.url));
                moved_error(&new)
            }
            None => format!("The server sent this request on to {to}. Check its address in Burrow Bubble Preferences."),
        }
    }

    /// The server moved: checks that `typed` is this same server and that this device's token
    /// works there, then moves the connection and the token to it. Nothing is paired or sent
    /// again; each app's sync takes the new address on its next pass.
    pub fn change_address(&self, typed: &str) -> Result<Server, String> {
        let url = address(typed)?;
        if url == self.url {
            return Err("That's the address this computer uses already.".into());
        }
        let (status, me, to) = curl(Some(&self.token), &[&format!("{url}/api/v1/me")]).map_err(|e| if e.starts_with("The server can't be reached") { format!("Nothing answered at {url}. Check the address.") } else { e })?;
        same_server(&self.device, status, &me, to.as_deref())?;
        let mut was = vec![self.url.clone()];
        was.extend(self.was.iter().filter(|w| **w != url && **w != self.url).cloned());
        let moved = Server { url, was, ..self.clone() };
        moved.relocate(&self.url, &Desktop, &file())?;
        let _ = std::fs::remove_file(redirect_file());
        Ok(moved)
    }

    /// Keeps the token under the new address, writes the connection, then lets go of the old
    /// address's token. When the connection can't be written, the old one stays as it was.
    fn relocate(&self, old: &str, keys: &dyn Keys, path: &std::path::Path) -> Result<(), String> {
        keys.store(&format!("Burrow Bubble at {}", self.url), &attrs(&self.url), &self.token)?;
        let tmp = path.with_extension("rivet-tmp");
        let wrote = std::fs::create_dir_all(path.parent().expect("a folder")).and_then(|_| std::fs::write(&tmp, self.text())).and_then(|_| std::fs::rename(&tmp, path));
        if let Err(e) = wrote {
            keys.clear(&attrs(&self.url));
            return Err(format!("Couldn't save the connection: {e}"));
        }
        if old != self.url {
            keys.clear(&attrs(old));
        }
        Ok(())
    }

    /// This device's token, for an app that makes its own requests through curl (Rivet
    /// Calendar's CalDAV sync). It goes in a header on curl's input, never on a command line or
    /// in a file.
    pub fn token(&self) -> &str {
        &self.token
    }

    /// A server and token given directly, as `riveting say --server` takes them.
    pub fn with_token(url: &str, token: &str) -> Result<Server, String> {
        Ok(Server { url: address(url)?, device: String::new(), device_name: String::new(), was: Vec::new(), token: token.trim().to_string() })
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
        let (status, reply, to) = curl_with(None, &body.config, &args)?;
        if let Some(to) = to {
            return Err(match base_of(&path, &url, &to) {
                Some(new) => format!("That address sends requests on to {new}. Type that address instead."),
                None => format!("That address sends requests on to {to}. Type the server's address."),
            });
        }
        if status >= 400 {
            return Err(reply["error"].as_str().map(str::to_string).unwrap_or_else(|| format!("The server answered {status}.")));
        }
        let token = reply["token"].as_str().filter(|t| token_ok(t)).ok_or("That address didn't answer like a Burrow Bubble server.")?.to_string();
        let text = |v: &Value| one_line(v.as_str().unwrap_or_default());
        let server = Server { url, device: text(&reply["device"]["id"]), device_name: text(&reply["device"]["name"]), was: Vec::new(), token };
        if let Some(old) = Server::saved().filter(|o| o.url != server.url) {
            rivet_xdg::keyring::clear(&attrs(&old.url));
        }
        rivet_xdg::keyring::store(&format!("Burrow Bubble at {}", server.url), &attrs(&server.url), &server.token)?;
        let f = file();
        std::fs::create_dir_all(f.parent().expect("a folder")).map_err(|e| e.to_string())?;
        std::fs::write(&f, server.text()).map_err(|e| format!("Couldn't save the connection: {e}"))?;
        Ok(server)
    }

    /// Forgets this computer on the server, when it can be reached, then here.
    pub fn forget(&self) -> Result<(), String> {
        // Asked once, briefly: a server that's gone, moved or answers with an error never keeps
        // this computer from forgetting it.
        if !self.device.is_empty() {
            let url = format!("{}/api/v1/devices/{}", self.url, self.device);
            let _ = curl(Some(&self.token), &["-X", "DELETE", "--max-time", "10", &url]);
        }
        forget_here(&self.url)
    }

    /// One request. An error is a sentence to show.
    pub fn call(&self, method: &str, path: &str, body: Option<Value>) -> Result<Value, String> {
        let body = Body::new(body.as_ref())?;
        let url = format!("{}{path}", self.url);
        let mut args: Vec<&str> = vec!["-X", method];
        args.extend(body.args.iter().map(String::as_str));
        args.push(&url);
        let (status, reply, to) = curl_with(Some(&self.token), &body.config, &args)?;
        self.answer(&url, status, reply, to)
    }

    /// One request whose body holds a secret, such as a key: the body goes to curl on its
    /// standard input with the token, never on its command line or into a file.
    pub fn call_private(&self, method: &str, path: &str, body: &Value) -> Result<Value, String> {
        let url = format!("{}{path}", self.url);
        let more = format!("data-binary = {}\n", config_value(&body.to_string()));
        let (status, reply, to) = curl_with(Some(&self.token), &more, &["-X", method, "-H", "Content-Type: application/json", &url])?;
        self.answer(&url, status, reply, to)
    }

    fn answer(&self, url: &str, status: u16, reply: Value, to: Option<String>) -> Result<Value, String> {
        if let Some(to) = to {
            return Err(self.note_redirect(url, &to));
        }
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
            let dir = rivet_xdg::places::cache_home().join("burrow-bubble");
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            let f = dir.join(format!("upload-{}-{:?}", std::process::id(), std::thread::current().id()).replace(['(', ')'], ""));
            std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode_private().open(&f).and_then(|mut o| o.write_all(b)).map_err(|e| e.to_string())?;
            args.extend(["-H".into(), "Content-Type: application/octet-stream".into(), "--data-binary".into(), format!("@{}", f.display())]);
            file = Some(Body { args: Vec::new(), config: String::new(), file: Some(f) });
        }
        args.push(url);
        let requested = args.last().cloned().unwrap_or_default();
        let r = curl(Some(&self.token), &args.iter().map(String::as_str).collect::<Vec<_>>());
        drop(file);
        match r? {
            (_, _, Some(to)) => Err(self.note_redirect(&requested, &to)),
            (401, _, _) => Err("This computer isn't paired with the server any more. Pair it again.".into()),
            (status, answer, None) => Ok((status, answer)),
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
            Ok((200, _, _)) => std::fs::rename(&tmp, to).map_err(|e| e.to_string()),
            other => {
                let _ = std::fs::remove_file(&tmp);
                match other {
                    Ok((_, _, Some(moved))) => Err(self.note_redirect(&url, &moved)),
                    Ok((401, _, _)) => Err("This computer isn't paired with the server any more. Pair it again.".into()),
                    Ok((s, _, _)) => Err(format!("The server answered {s}.")),
                    Err(e) => Err(e),
                }
            }
        }
    }

    /// Follows the event stream from after `last` on a thread of its own, reconnecting with
    /// the last id heard when it drops.
    pub fn follow(&self, last: u64, wake: Option<Wake>) -> Follow {
        self.follow_at("/api/v1/events", last, wake)
    }

    /// Follows another event stream on the server, such as a shared room's, as `follow` does.
    pub fn follow_at(&self, path: &str, last: u64, wake: Option<Wake>) -> Follow {
        let (tx, rx) = channel();
        let path = path.to_string();
        let stop = Arc::new(AtomicBool::new(false));
        let child: Arc<Mutex<Option<Child>>> = Arc::new(Mutex::new(None));
        let (server, stop2, child2) = (self.clone(), stop.clone(), child.clone());
        std::thread::Builder::new().name("burrow-bubble-events".into()).spawn(move || server.listen(&path, Some(last), &tx, &stop2, &child2, wake)).expect("a thread");
        Follow { rx, stop, child }
    }

    /// Follows an event stream that is opened once and ends for good, such as the view of a
    /// Rivet's screen: when it ends it isn't opened again. It ends with one [Heard::Down], which
    /// holds the server's sentence when the server refused the stream.
    pub fn follow_once(&self, path: &str, wake: Option<Wake>) -> Follow {
        let (tx, rx) = channel();
        let path = path.to_string();
        let stop = Arc::new(AtomicBool::new(false));
        let child: Arc<Mutex<Option<Child>>> = Arc::new(Mutex::new(None));
        let (server, stop2, child2) = (self.clone(), stop.clone(), child.clone());
        std::thread::Builder::new().name("burrow-bubble-stream".into()).spawn(move || server.listen(&path, None, &tx, &stop2, &child2, wake)).expect("a thread");
        Follow { rx, stop, child }
    }

    /// Follows the stream at `path` from after `last`, opening it again when it drops. With no
    /// `last` it's a stream opened once.
    fn listen(&self, path: &str, last: Option<u64>, tx: &Sender<Heard>, stop: &AtomicBool, child: &Mutex<Option<Child>>, wake: Option<Wake>) {
        let once = last.is_none();
        let mut last = last.unwrap_or(0);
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
            let url = format!("{}{path}", self.url);
            // A stream opened once reads the server's refusal, which --fail would drop.
            let fail: &[&str] = if once { &[] } else { &["--fail"] };
            let spawned = Command::new("curl").args(["-sSN", "-K", "-", "-H", &header]).args(fail).arg(&url).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn();
            let mut c = match spawned {
                Ok(c) => c,
                Err(_) => {
                    tell(Heard::Down("Reaching a server needs curl. Install curl.".into()));
                    return;
                }
            };
            let _ = c.stdin.take().expect("a pipe").write_all(bearer_line(&self.token).as_bytes());
            let out = c.stdout.take().expect("a pipe");
            *child.lock().unwrap_or_else(|e| e.into_inner()) = Some(c);
            let mut up = false;
            let mut id = None;
            let mut refused = None;
            for line in BufReader::new(out).lines() {
                let Ok(line) = line else { break };
                if once
                    && !up
                    && let Some(why) = refusal(&line)
                {
                    refused = Some(why);
                    break;
                }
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
            if stop.load(Ordering::Relaxed) || !tell(Heard::Down(refused.unwrap_or_else(|| "Burrow Bubble isn't reachable.".into()))) || once {
                return;
            }
            std::thread::sleep(wait);
            wait = (wait * 2).min(Duration::from_secs(30));
        }
    }
}

/// What a server said instead of opening an event stream: its error's sentence, from the line
/// of JSON a refusal is.
fn refusal(line: &str) -> Option<String> {
    serde_json::from_str::<Value>(line).ok()?["error"].as_str().map(str::to_string)
}

/// Whether an address's answer to this device's token says it's the same server: it knows the
/// token, as the same device.
fn same_server(device: &str, status: u16, me: &Value, to: Option<&str>) -> Result<(), String> {
    if let Some(to) = to {
        return Err(format!("That address sends requests on to {to}. Type the address it goes to."));
    }
    match status {
        401 => Err(UNKNOWN_HERE.into()),
        s if s >= 400 => Err(format!("That address answered {s}, so it isn't this computer's Burrow Bubble server.")),
        _ => match me["device"]["id"].as_str() {
            Some(id) if device.is_empty() || id == device => Ok(()),
            Some(_) => Err("That's another Burrow Bubble server: it knows this computer as a different device. Check the address.".into()),
            None => Err("That address didn't answer like a Burrow Bubble server.".into()),
        },
    }
}

/// The keyring, or a stand-in in the tests.
trait Keys {
    fn lookup(&self, attrs: &[(&str, &str)]) -> Option<String>;
    fn store(&self, label: &str, attrs: &[(&str, &str)], secret: &str) -> Result<(), String>;
    fn clear(&self, attrs: &[(&str, &str)]);
}

struct Desktop;

impl Keys for Desktop {
    fn lookup(&self, attrs: &[(&str, &str)]) -> Option<String> {
        rivet_xdg::keyring::lookup(attrs)
    }

    fn store(&self, label: &str, attrs: &[(&str, &str)], secret: &str) -> Result<(), String> {
        rivet_xdg::keyring::store(label, attrs, secret)
    }

    fn clear(&self, attrs: &[(&str, &str)]) {
        rivet_xdg::keyring::clear(attrs)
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

    /// Against a running server: BURROW_BUBBLE_E2E_URL and a computer's BURROW_BUBBLE_E2E_TOKEN.
    /// Pairs as a second computer with the connection in a folder of its own, calls the server
    /// with the saved pairing, then forgets it, which clears the keyring too.
    #[test]
    #[ignore]
    fn a_computer_pairs_with_a_code_and_forgets() {
        let url = std::env::var("BURROW_BUBBLE_E2E_URL").unwrap();
        let owner = Server::with_token(&url, &std::env::var("BURROW_BUBBLE_E2E_TOKEN").unwrap()).unwrap();
        let dir = std::env::temp_dir().join(format!("burrow-bubble-client-{}", std::process::id()));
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

    /// A keyring in memory: attributes to secret.
    #[derive(Default)]
    struct Memory(std::cell::RefCell<std::collections::BTreeMap<Vec<(String, String)>, String>>);

    impl Keys for Memory {
        fn lookup(&self, attrs: &[(&str, &str)]) -> Option<String> {
            self.0.borrow().get(&attrs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<Vec<_>>()).cloned()
        }
        fn store(&self, _: &str, attrs: &[(&str, &str)], secret: &str) -> Result<(), String> {
            self.0.borrow_mut().insert(attrs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(), secret.into());
            Ok(())
        }
        fn clear(&self, attrs: &[(&str, &str)]) {
            self.0.borrow_mut().remove(&attrs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<Vec<_>>());
        }
    }

    fn key(url: &str) -> Vec<(String, String)> {
        attrs(url).iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    #[test]
    fn a_rivet_cloud_pairing_carries_over_once() {
        let home = std::env::temp_dir().join(format!("burrow-bubble-carry-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        let old = home.join("rivet-cloud");
        std::fs::create_dir_all(old.join("settings")).unwrap();
        std::fs::write(old.join("connection"), "url=https://cloud.example.org\ndevice=d1\nname=Latitude\n").unwrap();
        std::fs::write(old.join("settings/rivet-notes"), "theme=dark\n").unwrap();
        carry_old_config(&home);
        let new = home.join("burrow-bubble");
        assert!(!old.exists(), "the old folder is moved, not copied");
        let back = Server::read(&std::fs::read_to_string(new.join("connection")).unwrap()).unwrap();
        assert_eq!((back.url.as_str(), back.device.as_str()), ("https://cloud.example.org", "d1"));
        assert_eq!(std::fs::read_to_string(new.join("settings/rivet-notes")).unwrap(), "theme=dark\n");
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("connection"), "url=https://stale.example.org\n").unwrap();
        carry_old_config(&home);
        assert!(std::fs::read_to_string(new.join("connection")).unwrap().contains("cloud.example.org"), "a later old folder never replaces the new one");
        let _ = std::fs::remove_dir_all(&home);

        let keys = Memory::default();
        let url = "https://cloud.example.org";
        assert_eq!(carry_old_token(url, &keys), None, "nothing to carry");
        keys.store("Rivet Cloud at https://cloud.example.org", &old_attrs(url), "device-token").unwrap();
        assert_eq!(carry_old_token(url, &keys).as_deref(), Some("device-token"));
        assert_eq!(keys.lookup(&attrs(url)).as_deref(), Some("device-token"), "kept under service=burrow-bubble");
        assert_eq!(keys.lookup(&old_attrs(url)), None, "and gone from service=rivet-cloud");
        keys.store("", &old_attrs(url), "again").unwrap();
        unpair(url, &keys, &home.join("none"), &home.join("none-moved")).unwrap();
        assert!(keys.0.borrow().is_empty(), "forgetting the server clears both names");
    }

    #[test]
    fn a_move_takes_the_token_and_keeps_the_old_address() {
        let dir = std::env::temp_dir().join(format!("burrow-bubble-move-{}", std::process::id()));
        let path = dir.join("connection");
        let keys = Memory::default();
        let old = Server { url: "http://old.example.org".into(), device: "d1".into(), device_name: "Latitude".into(), was: Vec::new(), token: "tok".into() };
        keys.store("", &attrs(&old.url), "tok").unwrap();
        let moved = Server { url: "https://cloud.example.org".into(), was: vec![old.url.clone()], ..old.clone() };
        moved.relocate(&old.url, &keys, &path).unwrap();
        let held = keys.0.borrow().clone();
        assert_eq!(held.get(&key("https://cloud.example.org")).map(String::as_str), Some("tok"), "the token is kept under the new address");
        assert!(!held.contains_key(&key("http://old.example.org")), "and not under the old one");
        let back = Server::read(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!((back.url.as_str(), back.device.as_str(), back.device_name.as_str(), back.was.clone()), ("https://cloud.example.org", "d1", "Latitude", vec!["http://old.example.org".to_string()]));
        assert!(back.same("http://old.example.org/") && back.same("https://cloud.example.org") && !back.same("https://other.example.org"));
        assert_eq!(back.rebase("http://old.example.org/dav/calendars/sam/work/").as_deref(), Some("https://cloud.example.org/dav/calendars/sam/work/"));
        assert_eq!(back.rebase("http://old.example.org.evil/dav"), None, "only the old address itself");
        assert_eq!(back.rebase("https://cloud.example.org/dav"), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn forgetting_here_removes_the_connection_and_its_token() {
        let dir = std::env::temp_dir().join(format!("burrow-bubble-forget-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (path, moved) = (dir.join("connection"), dir.join("moved"));
        std::fs::write(&path, "url=http://old.example.org\n").unwrap();
        std::fs::write(&moved, "http://old.example.org https://new.example.org").unwrap();
        let keys = Memory::default();
        keys.store("", &attrs("http://old.example.org"), "secret").unwrap();
        keys.store("", &attrs("https://other.example.org"), "other").unwrap();
        unpair("http://old.example.org", &keys, &path, &moved).unwrap();
        assert!(!path.exists() && !moved.exists());
        assert_eq!(keys.0.borrow().len(), 1, "only that server's token goes");
        assert!(unpair("http://old.example.org", &keys, &path, &moved).is_ok(), "forgetting twice is fine");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn only_the_same_server_is_taken() {
        let me = json!({ "device": { "id": "d1", "name": "Latitude" } });
        assert_eq!(same_server("d1", 200, &me, None), Ok(()));
        assert!(same_server("d2", 200, &me, None).unwrap_err().contains("another Burrow Bubble server"));
        assert!(same_server("d1", 401, &Value::Null, None).unwrap_err().contains("doesn't know this computer"));
        assert!(same_server("d1", 404, &Value::Null, None).unwrap_err().contains("isn't this computer's"));
        assert!(same_server("d1", 200, &json!({ "hello": 1 }), None).unwrap_err().contains("didn't answer like"));
        assert!(same_server("d1", 301, &Value::Null, Some("https://new.example.org/api/v1/me")).unwrap_err().contains("sends requests on"));
    }

    #[test]
    fn a_redirect_gives_the_new_address() {
        let old = "http://cloud.example.org";
        assert_eq!(base_of("http://cloud.example.org/api/v1/me", old, "https://cloud.example.org/api/v1/me").as_deref(), Some("https://cloud.example.org"));
        assert_eq!(base_of("http://cloud.example.org/api/v1/notes/x/changes?since=4", old, "https://new.example.net/cloud/api/v1/notes/x/changes?since=4").as_deref(), Some("https://new.example.net/cloud"));
        assert_eq!(base_of("http://cloud.example.org/api/v1/me", old, "https://cloud.example.org/login"), None, "a sign-in page isn't a new address");
        assert!(moved_error("https://cloud.example.org").contains("Use the new address"));
    }

    #[test]
    fn a_refused_stream_gives_the_servers_sentence() {
        assert_eq!(refusal(r#"{"error":"Ada's computer is off."}"#).as_deref(), Some("Ada's computer is off."));
        assert_eq!(refusal(r#"data: {"type":"state","state":"asleep"}"#), None, "an event isn't a refusal");
        assert_eq!(refusal(": still here"), None);
    }

    #[test]
    fn a_private_body_arrives_whole_through_curls_config() {
        use std::io::{BufRead, BufReader, Read};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let got = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let (mut head, mut length) = (Vec::new(), 0);
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                if line.trim_end().is_empty() {
                    break;
                }
                if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    length = v.trim().parse().unwrap();
                }
                head.push(line.trim_end().to_string());
            }
            let mut body = vec![0; length];
            reader.read_exact(&mut body).unwrap();
            std::io::Write::write_all(&mut &stream, b"HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n").unwrap();
            (head, String::from_utf8(body).unwrap())
        });
        let s = Server::with_token(&url, "token-for-a-check").unwrap();
        let sent = json!({ "key": "a \"quoted\" \\ value\twith\nline ends" });
        s.call_private("PUT", "/api/v1/composio/key", &sent).unwrap();
        let (head, body) = got.join().unwrap();
        assert_eq!(head[0], "PUT /api/v1/composio/key HTTP/1.1");
        assert!(head.iter().any(|h| h.eq_ignore_ascii_case("content-type: application/json")), "{head:?}");
        assert!(head.iter().any(|h| h == "Authorization: Bearer token-for-a-check"), "{head:?}");
        assert_eq!(serde_json::from_str::<Value>(&body).unwrap(), sent);
    }

    #[test]
    fn a_token_cant_add_lines_to_curls_config() {
        let hostile = "x\"\noutput = \"/home/u/.config/autostart/a.desktop";
        let line = bearer_line(hostile);
        assert_eq!(line.matches('\n').count(), 1, "one line: {line:?}");
        assert!(line.ends_with("\"\n") && !line.contains("\noutput"), "{line:?}");
        assert_eq!(line, "header = \"Authorization: Bearer x\\\"\\noutput = \\\"/home/u/.config/autostart/a.desktop\"\n");
        assert!(!token_ok(hostile) && !token_ok("") && !token_ok("a b") && !token_ok(&"a".repeat(513)));
        assert!(token_ok("0f3a9c") && token_ok("A-z_0.9~"));
        assert_eq!(one_line("Lap\ntop\r\u{1b}[31m"), "Laptop[31m");
    }

    #[test]
    fn pairing_refuses_a_token_that_isnt_one() {
        use std::io::{BufRead, BufReader};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut length = 0;
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                if line.trim_end().is_empty() {
                    break;
                }
                if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    length = v.trim().parse().unwrap();
                }
            }
            let mut body = vec![0; length];
            std::io::Read::read_exact(&mut reader, &mut body).unwrap();
            let reply = json!({ "token": "x\"\noutput = \"/tmp/a.desktop", "device": { "id": "d", "name": "Lap\nwas=https://evil.example" } }).to_string();
            std::io::Write::write_all(&mut &stream, format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}", reply.len()).as_bytes()).unwrap();
        });
        let err = Server::pair(&url, "123456", "Laptop").unwrap_err();
        assert!(err.contains("didn't answer like a Burrow Bubble server"), "{err}");
    }

    #[test]
    fn a_server_never_shows_its_token() {
        let s = Server::with_token("cloud.example.com", "secret-token-value").unwrap();
        assert!(!format!("{s:?}").contains("secret-token-value"));
    }
}
