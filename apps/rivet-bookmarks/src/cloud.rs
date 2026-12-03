//! Syncing the bookmarks with Rivet Cloud, when Preferences turns it on. Every minute, and soon
//! after a change here, this computer sends what changed in the bookmarks file since the last
//! sync and takes what changed on the others (rivet-marks' sync, field by field). The window and
//! the start page's server both sync while either runs; a busy file keeps them from doing it at
//! once. With sync off, or no server paired, nothing here runs and the file has no ids.
//!
//! What was last synced is kept beside the bookmarks, in sync-state: the server, the version it
//! gave, this computer's clock and every record as it was then.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use rivet_cloud_client::Server;
use rivet_marks::sync::{self, Change, Clock, Records};
use serde_json::{Value, json};

use crate::store::{self, Book, Settings};

fn state_path() -> PathBuf {
    store::data_dir().join("sync-state")
}

struct State {
    server: String,
    version: i64,
    clock: Clock,
    records: Records,
}

fn load_state(server: &Server) -> State {
    let fresh = State { server: server.url.clone(), version: 0, clock: Clock { device: device_id(server), ..Default::default() }, records: Records::new() };
    let Some(v) = std::fs::read_to_string(state_path()).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) else { return fresh };
    // A server that moved keeps what was synced, under its new address.
    if !v["server"].as_str().is_some_and(|s| server.same(s)) {
        return fresh;
    }
    let mut records = Records::new();
    if let Some(recs) = v["records"].as_object() {
        for (r, fields) in recs {
            for (f, pair) in fields.as_object().into_iter().flatten() {
                if let (Some(val), Some(clock)) = (pair[0].as_str(), pair[1].as_str()) {
                    records.entry(r.clone()).or_default().insert(f.clone(), (val.to_string(), clock.to_string()));
                }
            }
        }
    }
    let mut clock = Clock::parse(v["clock"].as_str().unwrap_or("")).unwrap_or(fresh.clock);
    clock.device = device_id(server);
    State { server: server.url.clone(), version: v["version"].as_i64().unwrap_or(0), clock, records }
}

fn save_state(s: &State) -> Result<(), String> {
    let records: serde_json::Map<String, Value> = s.records.iter().map(|(r, f)| (r.clone(), Value::Object(f.iter().map(|(k, (v, c))| (k.clone(), json!([v, c]))).collect()))).collect();
    let text = json!({ "server": s.server, "version": s.version, "clock": s.clock.text(), "records": records }).to_string();
    store::write_atomic(&state_path(), &text).map_err(|e| format!("Couldn't save what was synced: {e}"))
}

/// The clock's device: the id the server gave this computer, else one of its own.
fn device_id(server: &Server) -> String {
    let d: String = server.device.chars().filter(|c| c.is_ascii_alphanumeric()).take(32).collect();
    if d.is_empty() { random_id() } else { d }
}

fn random_id() -> String {
    use std::io::Read;
    let mut b = [0u8; 8];
    let ok = std::fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut b)).is_ok();
    if !ok {
        let t = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0) ^ std::process::id() as u128;
        b = (t as u64).to_le_bytes();
    }
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// Removes a busy file left by a sync that didn't finish.
struct Busy(PathBuf);

impl Busy {
    fn take() -> Option<Busy> {
        let p = store::data_dir().join(".sync-busy");
        if std::fs::metadata(&p).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|a| a.as_secs() > 300) {
            let _ = std::fs::remove_file(&p);
        }
        let _ = std::fs::create_dir_all(store::data_dir());
        std::fs::OpenOptions::new().write(true).create_new(true).open(&p).ok().map(|_| Busy(p))
    }
}

impl Drop for Busy {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// One sync with the server this computer is paired with. Gives what it did, in a sentence.
pub fn sync_once() -> Result<String, String> {
    let server = Server::saved().ok_or("This computer isn't paired with a Rivet Cloud server. Pair it in Preferences.")?;
    sync_with(&server)
}

fn sync_with(server: &Server) -> Result<String, String> {
    let Some(_busy) = Busy::take() else { return Ok("Already syncing.".into()) };
    let mut st = load_state(server);
    let read = std::fs::read_to_string(store::book_path()).unwrap_or_default();
    let mut book = Book::parse(&read);
    let mut written = read.clone();
    if sync::ensure_ids(&mut book, random_id) {
        written = book.text();
        store::write_atomic(&store::book_path(), &written).map_err(|e| format!("Couldn't save the bookmarks: {e}"))?;
    }
    let sent = sync::diff(&st.records, &book, &mut st.clock, now_ms());
    let body = json!({ "since": st.version, "changes": sent.iter().map(|c| json!({ "record": c.record, "field": c.field, "value": c.value, "clock": c.clock })).collect::<Vec<_>>() });
    let back = server.call("POST", "/api/v1/bookmarks/changes", Some(body))?;
    let got: Vec<Change> =
        back["changes"].as_array().ok_or("The server's answer wasn't one this version understands.")?.iter().filter_map(|c| Some(Change { record: c["record"].as_str()?.into(), field: c["field"].as_str()?.into(), value: c["value"].as_str()?.into(), clock: c["clock"].as_str()?.into() })).collect();
    sync::apply(&mut st.records, &got);
    for c in &got {
        st.clock.saw(&c.clock);
    }
    st.version = back["version"].as_i64().unwrap_or(st.version);
    let synced = sync::build(&st.records, &book);
    // Changed here while the server answered: the next sync takes that change too.
    let now = std::fs::read_to_string(store::book_path()).unwrap_or_default();
    if now == written && synced != book {
        store::write_atomic(&store::book_path(), &synced.text()).map_err(|e| format!("Couldn't save the bookmarks: {e}"))?;
    }
    save_state(&st)?;
    let came = got.iter().filter(|c| !sent.iter().any(|s| s.clock == c.clock && s.record == c.record && s.field == c.field)).count();
    Ok(match (sent.len(), came) {
        (0, 0) => "Up to date.".into(),
        (s, 0) => format!("Sent {s} change{}.", if s == 1 { "" } else { "s" }),
        (0, c) => format!("Got {c} change{}.", if c == 1 { "" } else { "s" }),
        (s, c) => format!("Sent {s} and got {c} changes."),
    })
}

/// How many changes made here the next sync sends.
fn waiting(server: &Server) -> usize {
    let st = load_state(server);
    let mut book = Book::parse(&std::fs::read_to_string(store::book_path()).unwrap_or_default());
    sync::ensure_ids(&mut book, random_id);
    let mut clock = st.clock.clone();
    sync::diff(&st.records, &book, &mut clock, now_ms()).len()
}

/// For the status icon: when the sync under way started, when one last worked, and how many
/// changes wait.
#[derive(Clone, Default)]
pub struct Progress {
    pub since: Option<SystemTime>,
    pub synced: Option<SystemTime>,
    pub waiting: usize,
}

/// What the last sync did, and when.
pub type Last = Arc<Mutex<Option<(SystemTime, Result<String, String>)>>>;

/// Syncs every minute, and soon after `kick`, while Preferences has sync on.
pub struct Syncer {
    pub last: Last,
    progress: Arc<Mutex<Progress>>,
    kick: Sender<()>,
}

impl Syncer {
    pub fn start(on_done: impl Fn() + Send + 'static) -> Syncer {
        let (kick, rx): (Sender<()>, Receiver<()>) = channel();
        let last: Last = Arc::default();
        let shared = last.clone();
        let progress: Arc<Mutex<Progress>> = Arc::default();
        let pr = progress.clone();
        std::thread::Builder::new()
            .name("bookmarks-sync".into())
            .spawn(move || {
                loop {
                    if Settings::load().sync {
                        pr.lock().unwrap_or_else(|e| e.into_inner()).since = Some(SystemTime::now());
                        let r = sync_once();
                        let left = Server::saved().map_or(0, |s| waiting(&s));
                        {
                            let mut p = pr.lock().unwrap_or_else(|e| e.into_inner());
                            p.since = None;
                            p.waiting = left;
                            if r.is_ok() {
                                p.synced = Some(SystemTime::now());
                            }
                        }
                        *shared.lock().unwrap_or_else(|e| e.into_inner()) = Some((SystemTime::now(), r));
                        on_done();
                    }
                    match rx.recv_timeout(Duration::from_secs(60)) {
                        Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return,
                        _ => {
                            // A burst of saves is one sync.
                            std::thread::sleep(Duration::from_secs(2));
                            while rx.try_recv().is_ok() {}
                        }
                    }
                }
            })
            .ok();
        Syncer { last, progress, kick }
    }

    /// How sync is going, for the status bar's cloud icon; None while it's off or this computer
    /// isn't paired, so nothing shows.
    pub fn status(&self, on: bool) -> Option<rivet_cloud_client::status::Status> {
        let s = rivet_cloud_client::status::Status::for_pairing(true).filter(|_| on)?;
        let p = self.progress.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let last = self.last.lock().unwrap_or_else(|e| e.into_inner()).clone();
        Some(rivet_cloud_client::status::Status { what: "Bookmarks".into(), syncing: p.since, waiting: p.waiting, ..s }.with_pass(last.as_ref(), p.synced))
    }

    pub fn kick(&self) {
        let _ = self.kick.send(());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_marks::Group;

    fn file() -> String {
        std::fs::read_to_string(store::book_path()).unwrap()
    }

    /// Against a running server: RIVET_CLOUD_E2E_URL, and RIVET_CLOUD_E2E_TOKEN for a computer
    /// already paired (the owner's). It pairs a second computer, as Preferences does, and syncs
    /// the two bookmarks files through the server.
    #[test]
    #[ignore]
    fn two_computers_through_a_live_server() {
        let (Ok(url), Ok(token)) = (std::env::var("RIVET_CLOUD_E2E_URL"), std::env::var("RIVET_CLOUD_E2E_TOKEN")) else { return };
        let tmp = std::env::temp_dir().join(format!("rivet-bookmarks-e2e-{}", std::process::id()));
        let at = |who: &str| unsafe { std::env::set_var("XDG_DATA_HOME", tmp.join(who)) };
        unsafe { std::env::set_var("XDG_CONFIG_HOME", tmp.join("config")) };
        let owner = Server::with_token(&url, &token).unwrap();
        let code = owner.call("POST", "/api/v1/pairings", Some(serde_json::json!({ "kind": "computer" }))).unwrap()["code"].as_str().unwrap().to_string();
        let laptop = Server::pair(&url, &code, "Laptop").unwrap();

        // The laptop has bookmarks from before sync; the first sync gives them ids.
        at("laptop");
        let mut book = store::sample();
        book.groups.truncate(2);
        store::write_atomic(&store::book_path(), &book.text()).unwrap();
        assert!(!file().contains("id="));
        assert_eq!(sync_with(&laptop).unwrap(), "Sent 78 changes.");
        assert!(file().contains("id="));

        // The desk computer starts with none and gets them.
        at("desk");
        sync_with(&owner).unwrap();
        assert_eq!(Book::load().link_count(), 9);

        // Different fields of one link both win; the same field keeps the later.
        at("laptop");
        let mut b = Book::load();
        b.groups[0].links[0].name = "Webmail".into();
        b.groups[1].name = "Job".into();
        b.save().unwrap();
        sync_with(&laptop).unwrap();
        std::thread::sleep(Duration::from_millis(5));
        at("desk");
        let mut b = Book::load();
        b.groups[0].links[0].url = "https://mail.example.net".into();
        b.groups[1].name = "Office".into();
        b.save().unwrap();
        sync_with(&owner).unwrap();
        at("laptop");
        sync_with(&laptop).unwrap();
        for who in ["laptop", "desk"] {
            at(who);
            let b = Book::load();
            let l = &b.groups[0].links[0];
            assert_eq!((l.name.as_str(), l.url.as_str(), b.groups[1].name.as_str()), ("Webmail", "https://mail.example.net", "Office"), "{who}");
        }

        // A link removed on the desk is removed on the laptop, and stays removed.
        at("desk");
        let mut b = Book::load();
        b.groups[1].links.remove(0);
        b.groups.push(Group { name: "New".into(), ..Default::default() });
        b.save().unwrap();
        sync_with(&owner).unwrap();
        at("laptop");
        sync_with(&laptop).unwrap();
        let b = Book::load();
        assert_eq!((b.link_count(), b.groups.len()), (8, 3));
        assert!(!file().contains("Tickets"));
        assert_eq!(sync_with(&laptop).unwrap(), "Up to date.");

        // The server's list, as the phone app sees it.
        let list = owner.call("GET", "/api/v1/bookmarks", None).unwrap();
        assert_eq!(list["groups"][0]["links"][0]["title"], "Webmail");

        laptop.forget().unwrap();
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
