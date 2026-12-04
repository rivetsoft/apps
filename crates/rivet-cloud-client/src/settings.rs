//! Settings sync, for an app whose switch is on in its Preferences: the keys of its settings
//! file that make sense on another computer (look, fonts, keys) follow the person between paired
//! computers. Window sizes, folders and paths are never listed, so they stay on each computer.
//!
//! Each key is kept with the clock it was written at, and the later change wins everywhere, as
//! bookmarks do. What was last synced is the app's journal, in
//! `~/.config/rivet-cloud/settings/APP.json`; an app whose switch has never been on has none, and
//! nothing here reads or writes its settings. Turning the switch on takes the settings already on
//! the server for the keys it has, and sends the rest.

use crate::Server;
use rivet_marks::sync::Clock;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

/// An app's settings that sync: its name on the server, its settings file and the keys in it
/// that make sense on another computer.
#[derive(Clone, Debug)]
pub struct Portable {
    pub app: &'static str,
    pub file: PathBuf,
    pub keys: &'static [&'static str],
}

fn folder() -> PathBuf {
    rivet_xdg::places::config_home().join("rivet-cloud/settings")
}

fn journal_path(app: &str) -> PathBuf {
    folder().join(format!("{app}.json"))
}

/// What was last synced: the server, its version, this computer's clock and each key's value
/// and clock.
#[derive(Debug, Default)]
struct Journal {
    server: String,
    version: i64,
    clock: String,
    keys: BTreeMap<String, (String, String)>,
}

fn journal(app: &str) -> Option<Journal> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(journal_path(app)).ok()?).ok()?;
    let keys = v["keys"].as_object().map(|m| m.iter().filter_map(|(k, e)| Some((k.clone(), (e[0].as_str()?.to_string(), e[1].as_str()?.to_string())))).collect()).unwrap_or_default();
    Some(Journal { server: v["server"].as_str()?.to_string(), version: v["version"].as_i64().unwrap_or(0), clock: v["clock"].as_str().unwrap_or_default().to_string(), keys })
}

fn save_journal(app: &str, j: &Journal) -> Result<(), String> {
    let keys: serde_json::Map<String, Value> = j.keys.iter().map(|(k, (v, c))| (k.clone(), json!([v, c]))).collect();
    let text = json!({ "server": j.server, "version": j.version, "clock": j.clock, "keys": keys }).to_string();
    write_atomic(&journal_path(app), &text)
}

fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    std::fs::create_dir_all(path.parent().expect("a folder")).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("rivet-tmp");
    std::fs::write(&tmp, text).and_then(|_| std::fs::rename(&tmp, path)).map_err(|e| format!("Couldn't save {}: {e}", path.display()))
}

pub fn is_on(app: &str) -> bool {
    journal_path(app).exists()
}

/// Turns sync on for an app, with the server this computer is paired with. The next pass takes
/// the server's settings.
pub fn turn_on(app: &str, server_url: &str) -> Result<(), String> {
    save_journal(app, &Journal { server: server_url.to_string(), ..Journal::default() })
}

/// Turns it off. The settings stay as they are, here and on the server.
pub fn turn_off(app: &str) -> Result<(), String> {
    match std::fs::remove_file(journal_path(app)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
        _ => Ok(()),
    }
}

/// The listed keys' values in a settings file.
fn read_keys(p: &Portable) -> BTreeMap<String, String> {
    let text = std::fs::read_to_string(&p.file).unwrap_or_default();
    text.lines().filter_map(|l| l.split_once('=')).map(|(k, v)| (k.trim().to_string(), v.trim().to_string())).filter(|(k, _)| p.keys.contains(&k.as_str())).collect()
}

/// Puts new values into the settings file, keeping every other line as it is.
fn write_keys(file: &Path, new: &BTreeMap<String, String>) -> Result<(), String> {
    let text = std::fs::read_to_string(file).unwrap_or_default();
    let mut left = new.clone();
    let mut out = String::with_capacity(text.len() + 64);
    for line in text.lines() {
        match line.split_once('=').and_then(|(k, _)| left.remove_entry(k.trim())) {
            Some((k, v)) => out.push_str(&format!("{k}={v}")),
            None => out.push_str(line),
        }
        out.push('\n');
    }
    for (k, v) in left {
        out.push_str(&format!("{k}={v}\n"));
    }
    write_atomic(file, &out)
}

/// What one pass did.
#[derive(Debug, Default, PartialEq)]
pub struct Pass {
    pub sent: usize,
    pub got: usize,
}

impl Pass {
    pub fn sentence(&self) -> String {
        let n = |k: usize| if k == 1 { "1 change".to_string() } else { format!("{k} changes") };
        match (self.sent, self.got) {
            (0, 0) => "Up to date.".into(),
            (s, 0) => format!("Sent {}.", n(s)),
            (0, g) => format!("Got {}.", n(g)),
            (s, g) => format!("Sent {} and got {}.", n(s), n(g)),
        }
    }
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// One request: sends changes, takes what the server keeps. Gives the keys whose value here
/// must change.
fn exchange(p: &Portable, server: &Server, j: &mut Journal, clock: &mut Clock, changes: Vec<Value>) -> Result<BTreeMap<String, String>, String> {
    let back = server.call("POST", &format!("/api/v1/settings/{}/changes", p.app), Some(json!({ "since": j.version, "changes": changes })))?;
    let mut take = BTreeMap::new();
    for c in back["changes"].as_array().into_iter().flatten() {
        let (Some(k), Some(v), Some(at)) = (c["key"].as_str(), c["value"].as_str(), c["clock"].as_str()) else { continue };
        if !p.keys.contains(&k) {
            continue;
        }
        clock.saw(at);
        j.keys.insert(k.to_string(), (v.to_string(), at.to_string()));
        take.insert(k.to_string(), v.to_string());
    }
    j.version = back["version"].as_i64().unwrap_or(j.version);
    Ok(take)
}

/// A journal kept with this server's old address takes its new one; one kept with another
/// server is refused. The pass saves it.
fn take_move(j: &mut Journal, server: &Server) -> Result<(), String> {
    if !server.same(&j.server) {
        return Err("Settings sync was turned on with another server. Turn it off and on again to use this one.".into());
    }
    j.server = server.url.clone();
    Ok(())
}

/// One pass for an app whose switch is on.
pub fn sync(p: &Portable, server: &Server) -> Result<Pass, String> {
    let mut j = journal(p.app).ok_or("Settings sync is off for this app.")?;
    take_move(&mut j, server)?;
    let Some(_busy) = Busy::take(p.app) else { return Ok(Pass::default()) };
    let device = if server.device.is_empty() { "computer".to_string() } else { server.device.clone() };
    let mut clock = Clock::parse(&j.clock).unwrap_or(Clock { device: device.clone(), ..Clock::default() });
    clock.device = device;
    let here = read_keys(p);
    let first = j.version == 0 && j.keys.is_empty();
    let mut pass = Pass::default();
    // The first pass takes the server's values before sending this computer's.
    let mut changes = Vec::new();
    if !first {
        for (k, v) in &here {
            if j.keys.get(k).is_none_or(|(was, _)| was != v) {
                changes.push(json!({ "key": k, "value": v, "clock": clock.tick(now_ms()) }));
            }
        }
    }
    pass.sent = changes.len();
    let mut take = exchange(p, server, &mut j, &mut clock, changes)?;
    if first {
        let rest: Vec<Value> = here.iter().filter(|(k, _)| !j.keys.contains_key(*k)).map(|(k, v)| json!({ "key": k, "value": v, "clock": clock.tick(now_ms()) })).collect();
        pass.sent = rest.len();
        if !rest.is_empty() {
            take.extend(exchange(p, server, &mut j, &mut clock, rest)?);
        }
    }
    take.retain(|k, v| here.get(k) != Some(v));
    pass.got = take.len();
    if !take.is_empty() {
        write_keys(&p.file, &take)?;
    }
    j.clock = clock.text();
    save_journal(p.app, &j)?;
    Ok(pass)
}

/// Keeps two windows of one app from syncing at once; one left by a pass that didn't finish
/// is cleared after five minutes.
struct Busy(PathBuf);

impl Busy {
    fn take(app: &str) -> Option<Busy> {
        let p = folder().join(format!("{app}.busy"));
        if std::fs::metadata(&p).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|a| a.as_secs() > 300) {
            let _ = std::fs::remove_file(&p);
        }
        let _ = std::fs::create_dir_all(folder());
        std::fs::OpenOptions::new().write(true).create_new(true).open(&p).ok().map(|_| Busy(p))
    }
}

impl Drop for Busy {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// What the last pass said and when, or its error.
pub type Last = Option<(SystemTime, Result<String, String>)>;

/// How often the server is asked for changes while the app is open.
const EVERY: Duration = Duration::from_secs(30);

/// Syncs an app's settings while it's open: soon after its settings file changes, and every 30
/// seconds. When a pass changes the file, `on_change` runs, and the app reads its settings again.
pub struct Syncer {
    kick: Sender<()>,
    last: Arc<Mutex<Last>>,
    changed: Arc<std::sync::atomic::AtomicBool>,
    progress: Arc<Mutex<Progress>>,
}

/// What the status icon needs between passes, kept by the syncing thread so a frame only reads
/// memory.
#[derive(Default)]
struct Progress {
    on: bool,
    paired: Option<(String, String)>,
    since: Option<SystemTime>,
    synced: Option<SystemTime>,
    waiting: usize,
}

fn held(p: &Mutex<Progress>) -> std::sync::MutexGuard<'_, Progress> {
    p.lock().unwrap_or_else(|e| e.into_inner())
}

/// How many of the listed keys changed here since the last pass. None wait before the first
/// pass, which takes the server's values first.
pub fn waiting(p: &Portable) -> usize {
    let Some(j) = journal(p.app) else { return 0 };
    if j.version == 0 && j.keys.is_empty() {
        return 0;
    }
    read_keys(p).iter().filter(|(k, v)| j.keys.get(*k).is_none_or(|(was, _)| was != *v)).count()
}

impl Syncer {
    pub fn start(p: Portable, on_change: impl Fn() + Send + 'static) -> Syncer {
        let (kick, rx) = channel::<()>();
        let last = Arc::new(Mutex::new(None));
        let changed = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let progress = Arc::new(Mutex::new(Progress::default()));
        let (l, c, pr) = (last.clone(), changed.clone(), progress.clone());
        std::thread::spawn(move || {
            let stamp = |f: &Path| std::fs::metadata(f).and_then(|m| m.modified()).ok();
            let mut seen = None;
            let mut asked: Option<Instant> = None;
            let mut kicked = true;
            loop {
                let on = is_on(p.app);
                {
                    let mut g = held(&pr);
                    g.on = on;
                    g.paired = crate::status::Status::paired();
                    g.waiting = if on { waiting(&p) } else { 0 };
                }
                if !on {
                    asked = None;
                } else if kicked || stamp(&p.file) != seen || asked.is_none_or(|t| t.elapsed() >= EVERY) {
                    held(&pr).since = Some(SystemTime::now());
                    let r = Server::saved().ok_or_else(|| "This computer isn't paired with a Rivet Cloud server any more. Pair it again.".to_string()).and_then(|s| sync(&p, &s));
                    if r.as_ref().is_ok_and(|pass| pass.got > 0) {
                        c.store(true, std::sync::atomic::Ordering::Relaxed);
                        on_change();
                    }
                    seen = stamp(&p.file);
                    asked = Some(Instant::now());
                    {
                        let mut g = held(&pr);
                        g.since = None;
                        if r.is_ok() {
                            g.synced = Some(SystemTime::now());
                            g.waiting = waiting(&p);
                        }
                    }
                    let said = r.map(|pass| pass.sentence());
                    crate::apps::note(p.app, crate::apps::Part::Settings, &said);
                    *l.lock().unwrap_or_else(|e| e.into_inner()) = Some((SystemTime::now(), said));
                }
                kicked = match rx.recv_timeout(Duration::from_secs(2)) {
                    Ok(()) => true,
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => false,
                    Err(_) => return,
                };
            }
        });
        Syncer { kick, last, changed, progress }
    }

    /// How settings sync is going, for the status icon: off while the switch is, and None while
    /// this computer isn't paired, so nothing shows.
    pub fn status(&self) -> Option<crate::status::Status> {
        let g = held(&self.progress);
        let (server, device) = g.paired.clone()?;
        let s = crate::status::Status { server, device, on: g.on, what: "this app's settings".into(), syncing: g.since, waiting: g.waiting, ..Default::default() };
        if !g.on {
            return Some(s);
        }
        Some(s.with_pass(self.last().as_ref(), g.synced))
    }

    /// Syncs now, after the switch was turned on.
    pub fn kick(&self) {
        let _ = self.kick.send(());
    }

    /// Whether a pass changed the settings file since this was last asked.
    pub fn changed(&self) -> bool {
        self.changed.swap(false, std::sync::atomic::Ordering::Relaxed)
    }

    /// What the last pass said and when, or its error.
    pub fn last(&self) -> Last {
        self.last.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_listed_keys_change_and_every_other_line_stays() {
        let dir = std::env::temp_dir().join(format!("rivet-settings-keys-{}", std::process::id()));
        let file = dir.join("settings");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&file, "theme=dark\nshell=/usr/bin/fish\n# a note\nfont_size=13\n").unwrap();
        let p = Portable { app: "rivet-test", file: file.clone(), keys: &["theme", "font_size", "scheme"] };
        assert_eq!(read_keys(&p), BTreeMap::from([("theme".into(), "dark".into()), ("font_size".into(), "13".into())]));
        write_keys(&file, &BTreeMap::from([("font_size".into(), "16".into()), ("scheme".into(), "Rivet Night".into())])).unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "theme=dark\nshell=/usr/bin/fish\n# a note\nfont_size=16\nscheme=Rivet Night\n");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_app_never_turned_on_has_no_journal_and_its_settings_stay_as_they_are() {
        let dir = std::env::temp_dir().join(format!("rivet-settings-off-{}", std::process::id()));
        unsafe { std::env::set_var("XDG_CONFIG_HOME", &dir) };
        let file = dir.join("rivet-off/settings");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, "theme=dark\n").unwrap();
        let p = Portable { app: "rivet-off", file: file.clone(), keys: &["theme"] };
        let nowhere = Server::with_token("http://127.0.0.1:9", "unused").unwrap();
        assert!(!is_on("rivet-off"));
        assert_eq!(sync(&p, &nowhere), Err("Settings sync is off for this app.".to_string()));
        assert!(!dir.join("rivet-cloud").exists(), "nothing written for an app that never turned it on");
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "theme=dark\n");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_journal_follows_its_server_to_a_new_address() {
        let mut server = Server::with_token("https://cloud.example.org", "t").unwrap();
        server.was = vec!["http://cloud.example.org".into()];
        let mut j = Journal { server: "http://cloud.example.org".into(), version: 7, ..Journal::default() };
        take_move(&mut j, &server).unwrap();
        assert_eq!((j.server.as_str(), j.version), ("https://cloud.example.org", 7), "the new address, and nothing to send again");
        let mut other = Journal { server: "https://other.example.org".into(), ..Journal::default() };
        assert!(take_move(&mut other, &server).is_err());
        assert_eq!(other.server, "https://other.example.org");
    }

    #[test]
    fn passes_say_what_they_did() {
        assert_eq!(Pass::default().sentence(), "Up to date.");
        assert_eq!(Pass { sent: 1, got: 0 }.sentence(), "Sent 1 change.");
        assert_eq!(Pass { sent: 2, got: 3 }.sentence(), "Sent 2 changes and got 3 changes.");
    }

    /// Two computers against a running server: RIVET_CLOUD_E2E_URL and RIVET_CLOUD_E2E_TOKEN
    /// (a computer's token).
    #[test]
    #[ignore]
    fn two_computers_share_their_settings_through_a_live_server() {
        let (Ok(url), Ok(token)) = (std::env::var("RIVET_CLOUD_E2E_URL"), std::env::var("RIVET_CLOUD_E2E_TOKEN")) else { return };
        let tmp = std::env::temp_dir().join(format!("rivet-settings-e2e-{}", std::process::id()));
        let (a_cfg, b_cfg) = (tmp.join("laptop"), tmp.join("desk"));
        let mut desk = Server::with_token(&url, &token).unwrap();
        desk.device = "desk".into();
        let mut laptop = desk.clone();
        laptop.device = "laptop".into();
        const KEYS: &[&str] = &["theme", "font_size", "scheme"];
        let app = |cfg: &Path| Portable { app: "rivet-e2e", file: cfg.join("rivet-e2e/settings"), keys: KEYS };
        // Each computer's own config folder, switched in around its passes.
        let on = |cfg: &Path| unsafe { std::env::set_var("XDG_CONFIG_HOME", cfg) };
        let put = |cfg: &Path, text: &str| {
            std::fs::create_dir_all(cfg.join("rivet-e2e")).unwrap();
            std::fs::write(cfg.join("rivet-e2e/settings"), text).unwrap();
        };
        let read = |cfg: &Path| std::fs::read_to_string(cfg.join("rivet-e2e/settings")).unwrap();
        put(&a_cfg, "theme=dark\nfont_size=14\nshell=/usr/bin/fish\nwindow=900x600\n");
        put(&b_cfg, "theme=light\nfont_size=12\nshell=/bin/bash\nwindow=1600x900\n");

        // A computer never turned on sends nothing and keeps its file.
        on(&b_cfg);
        assert!(sync(&app(&b_cfg), &desk).is_err());
        assert!(!is_on("rivet-e2e"));

        // The laptop turns it on first and sends its look; the desk joins and takes it.
        on(&a_cfg);
        turn_on("rivet-e2e", &laptop.url).unwrap();
        assert_eq!(sync(&app(&a_cfg), &laptop).unwrap(), Pass { sent: 2, got: 0 });
        on(&b_cfg);
        turn_on("rivet-e2e", &desk.url).unwrap();
        assert_eq!(sync(&app(&b_cfg), &desk).unwrap(), Pass { sent: 0, got: 2 });
        assert_eq!(read(&b_cfg), "theme=dark\nfont_size=14\nshell=/bin/bash\nwindow=1600x900\n", "only the listed keys change");

        // A change on the desk reaches the laptop; a newer one on the laptop wins on both.
        put(&b_cfg, "theme=dark\nfont_size=16\nshell=/bin/bash\nwindow=1600x900\nscheme=Rivet Night\n");
        assert_eq!(sync(&app(&b_cfg), &desk).unwrap().sent, 2);
        on(&a_cfg);
        assert_eq!(sync(&app(&a_cfg), &laptop).unwrap(), Pass { sent: 0, got: 2 });
        assert_eq!(read(&a_cfg), "theme=dark\nfont_size=16\nshell=/usr/bin/fish\nwindow=900x600\nscheme=Rivet Night\n");
        std::thread::sleep(Duration::from_millis(5));
        put(&a_cfg, "theme=light\nfont_size=16\nshell=/usr/bin/fish\nwindow=900x600\nscheme=Rivet Night\n");
        sync(&app(&a_cfg), &laptop).unwrap();
        on(&b_cfg);
        assert_eq!(sync(&app(&b_cfg), &desk).unwrap().got, 1);
        assert!(read(&b_cfg).starts_with("theme=light\n"));
        assert_eq!(sync(&app(&b_cfg), &desk).unwrap().sentence(), "Up to date.");

        // Turning it off leaves the settings as they are.
        turn_off("rivet-e2e").unwrap();
        assert!(sync(&app(&b_cfg), &desk).is_err());
        assert!(read(&b_cfg).starts_with("theme=light\n"));
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
