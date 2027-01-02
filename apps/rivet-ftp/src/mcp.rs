//! `rivet-ftp mcp`: Rivet FTP's tools for AI assistants, served by `rivet-tools` on standard
//! input and output, with no window. Each tool is declared once in `tools()`: what it does, its
//! arguments' schema and whether it reads, changes or destroys something. The AI Tools page in
//! Preferences lists the same tools. The rules are in docs/app-tools.md.
//!
//! Only the connections the person saved can be reached, each logged in to as the window does
//! (their keys, agent and keyring), for one call at a time. A password is never in a tool's
//! arguments or answer. Nothing is written over on either side, and sending files to a server
//! always asks, since others may see them the moment they arrive.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use rivet_connections::{Connection, Protocol, Store, secrets};
use rivet_tools::{App, Tool, answer, refused};
use serde_json::{Value, json};

use crate::listing::Entry;
use crate::session::{OpenError, Secret, Server, join, parent};

const INSTRUCTIONS: &str = "Tools for Rivet FTP, which copies files to and from servers over SFTP, FTP and FTPS. list_connections has the servers the person saved, and the other tools take one by its name. list_folder shows a folder on a server. download copies a file or folder to this computer and upload copies files to the server; neither writes over anything that is there. Paths on a server start with /; one that doesn't is taken from the connection's own folder. Long copies belong in the window, which open_connection opens.";

/// How long one call may use a server. Shorter than a controller waits for the answer.
const LIMIT: Duration = Duration::from_secs(100);
/// The most entries of a folder one call gives.
const MOST: usize = 1000;

fn connection_arg() -> Value {
    json!({ "type": "string", "description": "The connection's name, from list_connections." })
}

/// The tools, as Preferences lists them and the tool server serves them.
pub fn tools() -> Vec<Tool> {
    vec![
        Tool::reads("list_connections", "List saved connections", "The servers saved in Rivet FTP: each one's name, address, type and folders. Passwords are never included.", json!({ "type": "object", "properties": {}, "additionalProperties": false })),
        Tool::reads(
            "list_folder",
            "List a folder on a server",
            "The files and folders in a folder on a saved server, with sizes and dates.",
            json!({ "type": "object", "properties": { "connection": connection_arg(), "folder": { "type": "string", "description": "The folder on the server. The connection's own folder unless said." } }, "required": ["connection"], "additionalProperties": false }),
        )
        .open_world(),
        Tool::changes(
            "download",
            "Download from a server",
            "Copy a file or a folder from a saved server to this computer. Nothing here is written over.",
            json!({ "type": "object", "properties": { "connection": connection_arg(), "path": { "type": "string", "description": "The file or folder on the server." }, "into": { "type": "string", "description": "The folder on this computer to put it in, as an absolute path. The connection's own local folder, or Downloads, unless said." } }, "required": ["connection", "path"], "additionalProperties": false }),
        )
        .open_world(),
        Tool::destroys(
            "upload",
            "Upload to a server",
            "Copy files or folders from this computer to a saved server, where others may see them. Nothing there is written over.",
            json!({ "type": "object", "properties": { "connection": connection_arg(), "files": { "type": "array", "items": { "type": "string" }, "minItems": 1, "description": "The files and folders to send, as absolute paths." }, "folder": { "type": "string", "description": "The folder on the server to put them in. The connection's own folder unless said." } }, "required": ["connection", "files"], "additionalProperties": false }),
        )
        .open_world(),
        Tool::changes("open_connection", "Open a connection in Rivet FTP", "Open Rivet FTP's window on a saved connection, for the person to use.", json!({ "type": "object", "properties": { "connection": connection_arg() }, "required": ["connection"], "additionalProperties": false })).open_world(),
    ]
}

fn saved(args: &Value) -> Result<Connection, Value> {
    let name = args["connection"].as_str().unwrap_or("").trim();
    let store = Store::load();
    store.find(name).cloned().ok_or_else(|| {
        if store.items.is_empty() {
            return refused("No connections are saved in Rivet FTP yet. The person can add one in its window.");
        }
        let names: Vec<&str> = store.items.iter().map(|c| c.name.as_str()).collect();
        refused(format!("There's no saved connection called {name}. The saved ones: {}.", names.join(", ")))
    })
}

/// A server logged in to for one call, and what ends it when the call takes too long.
struct Visit {
    server: Option<Box<dyn Server>>,
    /// The connection's own folder there.
    start: String,
    /// The call took too long, so the copy was stopped.
    stopped: Arc<AtomicBool>,
}

impl Drop for Visit {
    fn drop(&mut self) {
        if let Some(s) = self.server.take() {
            s.quit();
        }
    }
}

impl Visit {
    fn open(c: &Connection) -> Result<Visit, Value> {
        let secret = Secret { password: secrets::lookup(&c.name, secrets::Kind::Password), passphrase: secrets::lookup(&c.name, secrets::Kind::Passphrase) };
        let secret = (secret.password.is_some() || secret.passphrase.is_some()).then_some(secret);
        let stopped = Arc::new(AtomicBool::new(false));
        let stop = stopped.clone();
        std::thread::spawn(move || {
            std::thread::sleep(LIMIT);
            stop.store(true, Ordering::Relaxed);
        });
        let limit = crate::settings::Settings::load().speed_limit_kbit;
        let opened = match c.protocol {
            Protocol::Sftp => crate::sftp::open(c, secret.as_ref(), limit, stopped.clone()),
            Protocol::Ftp | Protocol::Ftps => crate::ftp::open(c, secret.as_ref(), limit, stopped.clone()),
        };
        match opened {
            Ok((server, home)) => Ok(Visit { server: Some(server), start: c.remote.clone().unwrap_or(home), stopped }),
            Err(OpenError::Auth(_)) => Err(refused(format!("{} wants a password Rivet FTP doesn't have. The person can connect in its window, which asks them and can remember it.", c.name))),
            Err(OpenError::Certificate(..)) => Err(refused(format!("{}'s certificate isn't trusted yet. The person can connect in Rivet FTP's window, which shows it to them.", c.name))),
            Err(OpenError::Failed(e)) => Err(refused(format!("Couldn't connect to {}: {e}", c.name))),
        }
    }

    fn server(&mut self) -> &mut dyn Server {
        self.server.as_mut().expect("open until dropped").as_mut()
    }

    /// A path on the server, from the connection's own folder unless it starts with /.
    fn path(&self, p: Option<&str>) -> String {
        match p.map(str::trim).filter(|p| !p.is_empty()) {
            None => self.start.clone(),
            Some(p) if p.starts_with('/') => p.to_string(),
            Some(p) => join(&self.start, p),
        }
    }

    fn list(&mut self, folder: &str) -> Result<Vec<Entry>, Value> {
        self.server().list(folder).map_err(|e| refused(format!("{folder} couldn't be listed: {e}")))
    }

    /// Why a copy ended: the server's words, or that it took too long.
    fn why(&self, e: String) -> String {
        if self.stopped.load(Ordering::Relaxed) { format!("it took longer than {} seconds, so it was stopped. The person can copy it in Rivet FTP's window", LIMIT.as_secs()) } else { e }
    }
}

fn list_connections() -> Result<Value, Value> {
    let store = Store::load();
    if store.items.is_empty() {
        return Ok(answer("No connections are saved in Rivet FTP yet.", json!({ "connections": [] })));
    }
    let lines: Vec<String> = store.items.iter().map(|c| format!("{}: {}", c.name, c.url())).collect();
    let data: Vec<Value> = store.items.iter().map(|c| json!({ "name": c.name, "address": c.url(), "type": c.protocol.scheme(), "folder": c.remote, "local_folder": c.local, "group": c.category, "note": c.note })).collect();
    Ok(answer(lines.join("\n"), json!({ "connections": data })))
}

fn list_folder(args: &Value) -> Result<Value, Value> {
    let c = saved(args)?;
    let mut v = Visit::open(&c)?;
    let folder = v.path(args["folder"].as_str());
    let mut all = v.list(&folder)?;
    crate::listing::sort_by(&mut all, Default::default());
    let total = all.len();
    all.truncate(MOST);
    let mut lines: Vec<String> = all.iter().map(|e| if e.is_dir { format!("{}/", e.name) } else { format!("{} ({} bytes, {})", e.name, e.size, e.modified) }).collect();
    if total == 0 {
        lines.push(format!("{folder} is empty."));
    } else if total > MOST {
        lines.push(format!("… and {} more.", total - MOST));
    }
    let data: Vec<Value> = all.iter().map(|e| json!({ "name": e.name, "folder": e.is_dir, "link": e.is_link, "bytes": (!e.is_dir).then_some(e.size), "modified": e.modified })).collect();
    Ok(answer(lines.join("\n"), json!({ "connection": c.name, "folder": folder, "entries": data, "total": total })))
}

/// `~/…`, as connections keep folders, in full.
fn full(p: &str) -> PathBuf {
    match p.strip_prefix("~/") {
        Some(rest) => rivet_xdg::places::home().join(rest),
        None => PathBuf::from(p),
    }
}

fn download(args: &Value) -> Result<Value, Value> {
    let c = saved(args)?;
    let asked = args["path"].as_str().map(|p| p.trim().trim_end_matches('/')).filter(|p| !p.is_empty()).ok_or_else(|| refused("Give path as the file or folder on the server to download."))?;
    let into = match args["into"].as_str().filter(|p| !p.is_empty()) {
        Some(p) => {
            let p = PathBuf::from(p);
            if !p.is_absolute() {
                return Err(refused("Give into as an absolute path, such as /home/me/Downloads."));
            }
            p
        }
        None => c.local.as_deref().map(full).filter(|p| p.is_dir()).unwrap_or_else(|| rivet_xdg::places::home().join("Downloads")),
    };
    let mut v = Visit::open(&c)?;
    let from = v.path(Some(asked));
    let name = from.rsplit('/').next().unwrap_or_default().to_string();
    if name.is_empty() || name == "." || name == ".." {
        return Err(refused("Give path as one file or folder on the server."));
    }
    let Some(entry) = v.list(&parent(&from))?.into_iter().find(|e| e.name == name) else { return Err(refused(format!("There's nothing at {from} on {}. list_folder shows what is there.", c.name))) };
    let to = into.join(&name);
    if to.symlink_metadata().is_ok() {
        return Err(refused(format!("{} is already there, so nothing was downloaded. Give another folder as into.", to.display())));
    }
    std::fs::create_dir_all(&into).map_err(|e| refused(format!("The folder {} couldn't be made: {e}", into.display())))?;
    if let Err(e) = v.server().get(&from, &to, entry.is_dir, false, &mut |_| {}) {
        let why = v.why(e);
        // Only what this call made: nothing was at `to` before.
        let _ = if entry.is_dir { std::fs::remove_dir_all(&to) } else { std::fs::remove_file(&to) };
        return Err(refused(format!("{from} wasn't downloaded: {why}.")));
    }
    Ok(answer(format!("Downloaded {from} from {} to {}.", c.name, to.display()), json!({ "connection": c.name, "from": from, "to": to })))
}

fn upload(args: &Value) -> Result<Value, Value> {
    let c = saved(args)?;
    let files: Vec<PathBuf> = args["files"].as_array().map(|f| f.iter().filter_map(Value::as_str).map(PathBuf::from).collect()).unwrap_or_default();
    if files.is_empty() {
        return Err(refused("Give the files and folders to upload as files, each an absolute path."));
    }
    let name_of = |p: &Path| p.file_name().map(|n| n.to_string_lossy().into_owned());
    if let Some(bad) = files.iter().find(|f| !f.is_absolute() || !f.exists() || name_of(f).is_none()) {
        return Err(refused(format!("There's nothing at {}. Give each file as an absolute path.", bad.display())));
    }
    let mut v = Visit::open(&c)?;
    let folder = v.path(args["folder"].as_str());
    let there = v.list(&folder)?;
    let names: Vec<String> = files.iter().filter_map(|f| name_of(f)).collect();
    if let Some(n) = names.iter().enumerate().find(|(i, n)| there.iter().any(|e| &e.name == *n) || names[..*i].contains(n)).map(|(_, n)| n) {
        return Err(refused(format!("{} is already there, so nothing was uploaded.", join(&folder, n))));
    }
    let mut sent: Vec<String> = Vec::new();
    for (f, n) in files.iter().zip(&names) {
        let to = join(&folder, n);
        if let Err(e) = v.server().put(f, &to, f.is_dir(), false, &mut |_| {}) {
            let before = if sent.is_empty() { String::new() } else { format!(" Uploaded before it: {}.", sent.join(", ")) };
            return Err(refused(format!("{} wasn't uploaded: {}. Part of it may be on the server.{before}", f.display(), v.why(e))));
        }
        sent.push(to);
    }
    Ok(answer(format!("Uploaded to {}:\n{}", c.name, sent.join("\n")), json!({ "connection": c.name, "uploaded": sent })))
}

fn open_connection(args: &Value) -> Result<Value, Value> {
    let c = saved(args)?;
    let me = std::env::current_exe().map_err(|e| refused(format!("Rivet FTP couldn't find its own program: {e}")))?;
    rivet_xdg::launch::spawn(&me, &["open".into(), c.name.clone()]).map_err(|e| refused(format!("Rivet FTP's window couldn't be opened: {e}")))?;
    Ok(answer(format!("Opened {} in Rivet FTP.", c.name), json!({ "opened": c.name })))
}

fn call(name: &str, args: &Value) -> Value {
    let done = match name {
        "list_connections" => list_connections(),
        "list_folder" => list_folder(args),
        "download" => download(args),
        "upload" => upload(args),
        "open_connection" => open_connection(args),
        other => Err(refused(format!("There's no tool called {other}."))),
    };
    match done {
        Ok(v) | Err(v) => v,
    }
}

/// The app's tools with the code that runs them.
pub fn app() -> App<'static> {
    App::new("ftp", "rivet-ftp", "Rivet FTP", env!("CARGO_PKG_VERSION"), INSTRUCTIONS, tools(), call)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_tools::{Effect, Provider};

    #[test]
    fn lists_its_tools_with_their_effects() {
        let listed = app().with_switches(rivet_tools::Switches::default()).list();
        let effects: Vec<(&str, Effect)> = listed.iter().map(|t| (t["name"].as_str().unwrap(), Effect::of(t))).collect();
        assert_eq!(effects, [("ftp_list_connections", Effect::Reads), ("ftp_list_folder", Effect::Reads), ("ftp_download", Effect::Changes), ("ftp_upload", Effect::Destroys), ("ftp_open_connection", Effect::Changes)]);
    }
}
