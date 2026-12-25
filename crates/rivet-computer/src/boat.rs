//! Rivets' computers at Boat (boat.dev): a full Ubuntu machine each, made, started, stopped and
//! removed through Boat's API with a key the person brings, and billed to them by Boat.
//! Rivetsoft never hosts a computer and never sees the key.
//!
//! Every request goes to Boat with curl, the key in curl's config on its standard input: never
//! on a command line, in a file or in a log line. Programs run through Boat's command call
//! (`POST /sandboxes/{id}/commands`), which reading and writing files use too, so there's no SSH
//! and no open port. Each computer is made closed to incoming connections (`inbound:
//! boat-only`), with none of the Boat account's secrets (`noEnv`), and with two labels, the
//! server and the Rivet, by which a server finds its computers again
//! (`GET /sandboxes?label=`). A create carries an `Idempotency-Key`, so an answer lost on the
//! way back never makes a second computer the person pays for.
//!
//! Boat stops a computer on its own after [Boat::ttl] (set here, and set again on each wake and
//! while it's used), as a backstop for a server that stopped: Burrow Bubble stops idle ones itself.
//! A stopped computer's disk is kept by Boat for at least 14 days; one that Boat removed
//! answers a resume with `409 snapshot_data_expired`, and is then made again from scratch.
//!
//! Programs run as the user `rivet` in [HOME], which [Boat::create] makes, so a tool call sees
//! the same home folder as in a container.
//!
//! A program someone follows live, such as the view of a screen, crosses the same command call
//! in both directions ([Line]), so watching a screen opens no port either.

use std::collections::{HashMap, HashSet};
use std::fmt::Debug;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, ChildStdout, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, mpsc};
use std::time::{Duration, Instant};

use serde_json::{Map, Value, json};

use crate::image::{self, Image};
use crate::provider::{Made, PIPE_ENV, Piped, Provider, Spec, Stop, Tagged};
use crate::{HOME, OUTPUT_LIMIT, Ran, State, last_line, tail};

/// Boat's API.
pub const API: &str = "https://boat.dev/api/v1";
/// The label naming the server that made a computer.
pub const SERVER_LABEL: &str = "rivet.server";
/// The label naming a computer's Rivet.
pub const RIVET_LABEL: &str = "rivet.rivet";
/// The label a copy carries, holding its Rivet, while a computer is made again without Boat's
/// history ([Boat::remake_without_history]). It gets [RIVET_LABEL] only once it's checked, so
/// until then nothing takes it for the Rivet's computer.
pub const REMAKING_LABEL: &str = "rivet.remaking";
/// What [Boat::remake_without_history] answers for a computer that isn't stopped yet.
pub const NOT_STOPPED: &str = "The computer has to be stopped before it's made again, so the copy has all its files.";
/// The sizes Rivet makes computers in, smallest first: small is 2 processors and 4 GB.
pub const SIZES: [&str; 3] = ["small", "default", "large"];
/// What a Rivet is told when Boat removed its computer's files.
pub const EXPIRED: &str = "Boat removed this computer's files because it went unused for more than 14 days, so the next tool call makes it again from scratch. Tell the person.";
/// Every state a computer can be in at Boat but `cancelled`.
const STATES: &str = "init,provisioning,provisioned,cloning,ready,idle,running,archiving,archived,error";
/// The user programs run as.
const USER: &str = "rivet";
/// The most standard input one command takes at Boat, in bytes.
const INPUT_MAX: usize = 5_000_000;
/// The longest one command may run at Boat.
const COMMAND_MAX: u64 = 600;
/// How often a computer that's used has its auto-stop moved back.
const EXTEND_EVERY: Duration = Duration::from_secs(30 * 60);
const UNREACHABLE: &str = "Burrow Bubble couldn't reach Boat";
/// Boat refused the key itself, as a sentence for whoever reads a Rivet's tool result.
pub const KEY_REFUSED: &str = "Boat didn't accept this server's key. The owner can replace it in Preferences, under Computers.";
/// The key's lifetime ran out.
pub const KEY_EXPIRED: &str = "This server's Boat key has expired. The owner can make a new one and replace it in Preferences, under Computers.";
const OPEN: &str = "Boat made a computer that's open to incoming connections, so Burrow Bubble removed it again. The owner can make a Boat key with the network.write action, as Preferences says under Computers.";
const STOPPED: &str = "The computer stopped before the command ran. Try again.";
const NO_CURL: &str = "Reaching Boat needs curl, which isn't installed on this server.";
/// How long one of a followed program's short commands may take in the computer, in seconds.
const SHORT: u64 = 15;
const MAYBE_RAN: &str = "Boat lost touch with the computer while the command ran, so it may or may not have run. Check before running it again.";

/// A Boat key as it was pasted, trimmed, when it looks like one: it starts with boat_ (or box_,
/// Boat's old name) and has no spaces. Err is a sentence for the person.
pub fn check_key(key: &str) -> Result<String, String> {
    let key = key.trim();
    if key.is_empty() {
        return Err("Paste the key first.".into());
    }
    if !(key.starts_with("boat_") || key.starts_with("box_")) || key.len() > 512 || key.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("That doesn't look like a Boat key: a key starts with boat_.".into());
    }
    Ok(key.to_string())
}

/// One answer from Boat.
#[derive(Debug, Default)]
struct Answer {
    status: u16,
    headers: Vec<(String, String)>,
    body: Value,
}

impl Answer {
    fn ok(&self) -> bool {
        (200..300).contains(&self.status)
    }

    /// Boat's error code, from the envelope.
    fn code(&self) -> &str {
        self.body.get("code").and_then(Value::as_str).or_else(|| self.body.pointer("/error/code").and_then(Value::as_str)).unwrap_or("")
    }

    fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
    }

    /// How long Boat asks to wait before trying again, in seconds.
    fn retry_after(&self) -> Option<u64> {
        let body = ["retryAfterSeconds", "retryAfter"].iter().find_map(|k| self.body.get(*k).or_else(|| self.body.pointer(&format!("/error/details/{k}"))).and_then(Value::as_u64));
        body.or_else(|| self.header("Retry-After").and_then(|v| v.trim().parse().ok()))
    }
}

/// What Boat's answer means for the person, as a sentence: what happened and what to do.
fn trouble(a: &Answer) -> String {
    let wait = a.retry_after().map(|s| if s < 120 { format!("{s} seconds") } else { format!("{} minutes", s.div_ceil(60)) });
    let said = match (a.status, a.code()) {
        (401, _) => KEY_REFUSED.to_string(),
        (402, "team_member_cap_reached") => "This Boat account has reached its usage cap in its organization. The organization's owner can raise it.".to_string(),
        (402, _) => "Boat wants a payment before it starts more computers. The owner can add one in Boat's dashboard.".to_string(),
        (403, "api_key_expired") => KEY_EXPIRED.to_string(),
        (403, "api_key_action_forbidden") => "This server's Boat key isn't allowed to do that. The owner can make a key with the actions Preferences lists, under Computers.".to_string(),
        (403, "api_key_sandbox_forbidden") => "This server's Boat key can't reach that computer. A computer made with an earlier key is removed in Boat's dashboard.".to_string(),
        (403, "trial_machine_class_not_allowed" | "machine_class_plan_required") => "This computer size needs a higher Boat plan. The owner can choose a smaller size or change the plan.".to_string(),
        (403, "environment_forbidden") => "The Boat organization doesn't allow computers like these. Its owner can allow them in Boat's dashboard.".to_string(),
        (403, "org_suspended") => "Boat has suspended this account's organization wallet. The owner can sort it out in Boat's dashboard.".to_string(),
        (409, "snapshot_data_expired") => EXPIRED.to_string(),
        (409, "network_policy_unsupported") => "Boat can't close a new computer to incoming connections right now, so none was made. Try again later.".to_string(),
        (409, "idempotency_in_progress") => "Boat is still making this computer. Try again in a minute.".to_string(),
        (413, _) | (_, "file_too_large") => "That file is too big to send to the computer in one go. Split it, or fetch it from inside the computer.".to_string(),
        (409, "account_not_ready") => "The Boat account isn't ready to make computers yet. The owner can finish setting it up in Boat's dashboard.".to_string(),
        (429, "rate_limited") => {
            let window = a.body.get("window").or_else(|| a.body.pointer("/error/details/window")).and_then(Value::as_str).unwrap_or("hour");
            format!("Boat's limit on starting computers this {window} is reached. Try again in {}.", wait.unwrap_or_else(|| "a while".into()))
        }
        (429, "limit_reached") => "The Boat plan runs as many computers at once as it allows. Stop one, or the owner can change the plan.".to_string(),
        (429, "trial_compute_limit_reached") => "The Boat free trial's 25 hours are used up. The owner can start a paid plan in Boat's dashboard.".to_string(),
        (429, "member_limit_reached") => "This Boat account has reached its limit in its organization. The organization's owner can raise it.".to_string(),
        (429, _) => format!("Boat is getting too many requests from this server. Try again in {}.", wait.unwrap_or_else(|| "a minute".into())),
        (503, _) => format!("Boat has no machine ready right now. Try again in {}.", wait.unwrap_or_else(|| "a few minutes".into())),
        (s, _) if s >= 500 => "Boat had a problem on its side. Try again in a few minutes.".to_string(),
        (s, code) => format!("Boat refused that ({s}{}). Tell the person.", if code.is_empty() { String::new() } else { format!(", {code}") }),
    };
    match a.body.get("requestId").and_then(Value::as_str).filter(|r| !r.is_empty() && a.status >= 500) {
        Some(id) => format!("{said} Boat's request id is {id}."),
        None => said,
    }
}

/// Rivets' computers at Boat, with one person's key.
pub struct Boat {
    base: String,
    key: String,
    size: String,
    ttl: u64,
    /// How long to wait for a computer to be ready, and how long between looks.
    patience: Duration,
    pause: Duration,
    /// How long one streamed command runs before Boat ends it, in seconds.
    stream: u64,
    /// Each computer's id by its server and Rivet, once known.
    ids: Mutex<HashMap<String, String>>,
    /// The Idempotency-Key of a create that hasn't been answered yet, by server and Rivet, so
    /// trying again asks for the same computer.
    pending: Mutex<HashMap<String, String>>,
    /// When each awake computer last had its auto-stop moved back.
    extended: Mutex<HashMap<String, Instant>>,
    /// Whether each computer should reach the internet, by id.
    internet: Mutex<HashMap<String, bool>>,
    /// Computers whose files Boat removed.
    expired: Mutex<HashSet<String>>,
}

impl Debug for Boat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Boat").field("base", &self.base).field("size", &self.size).finish_non_exhaustive()
    }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn both(server: &str, rivet: &str) -> String {
    format!("{server}\u{1f}{rivet}")
}

/// What Boat's state means here. A computer starting counts as awake: a command sent to it waits
/// until it's ready.
fn state_of(sandbox: &Value) -> State {
    match sandbox.get("state").and_then(Value::as_str).unwrap_or("") {
        "init" | "provisioning" | "provisioned" | "cloning" | "ready" | "idle" | "running" => State::Awake,
        "cancelled" | "" => State::None,
        _ => State::Asleep,
    }
}

fn ready(sandbox: &Value) -> bool {
    matches!(sandbox.get("state").and_then(Value::as_str), Some("ready" | "idle" | "running"))
}

fn text(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or("").to_string()
}

impl Boat {
    /// Computers at Boat with this key, `small`, stopped by Boat after 2 hours unless used.
    pub fn new(key: &str) -> Boat {
        Boat {
            base: API.into(),
            key: key.trim().to_string(),
            size: SIZES[0].into(),
            ttl: 2 * 60 * 60,
            patience: Duration::from_secs(5 * 60),
            pause: Duration::from_secs(2),
            stream: COMMAND_MAX,
            ids: Mutex::default(),
            pending: Mutex::default(),
            extended: Mutex::default(),
            internet: Mutex::default(),
            expired: Mutex::default(),
        }
    }

    /// Another address for Boat's API, such as a fake one in tests.
    pub fn at(mut self, base: &str) -> Boat {
        self.base = base.trim_end_matches('/').to_string();
        self
    }

    /// The size computers are made in, one of [SIZES]; another keeps the one set.
    pub fn size(mut self, size: &str) -> Boat {
        if SIZES.contains(&size) {
            self.size = size.to_string();
        }
        self
    }

    /// How long a computer runs with no use before Boat stops it on its own, in seconds.
    pub fn ttl(mut self, seconds: u64) -> Boat {
        self.ttl = seconds.clamp(60, 2_592_000);
        self
    }

    /// How long to wait for a computer to be ready, and how long between looks.
    pub fn patience(mut self, patience: Duration, pause: Duration) -> Boat {
        self.patience = patience;
        self.pause = pause;
        self
    }

    /// How long a program someone follows live runs before it's started again, in seconds: at
    /// most the [COMMAND_MAX] Boat allows one command, and shorter in tests.
    pub fn stream_limit(mut self, seconds: u64) -> Boat {
        self.stream = seconds.clamp(1, COMMAND_MAX);
        self
    }

    pub fn size_name(&self) -> &str {
        &self.size
    }

    fn call(&self, method: &str, path: &str, body: Option<&Value>, headers: &[(&str, String)], max: Duration) -> Result<Answer, String> {
        request(&self.base, &self.key, method, path, body, headers, max)
    }

    /// [Boat::call], trying once more after a 503 that asks for a short wait.
    fn ask(&self, method: &str, path: &str, body: Option<&Value>, headers: &[(&str, String)], max: Duration) -> Result<Answer, String> {
        let a = self.call(method, path, body, headers, max)?;
        match a.retry_after() {
            Some(wait) if a.status == 503 && wait <= 10 => {
                std::thread::sleep(Duration::from_secs(wait).min(self.pause * 5));
                self.call(method, path, body, headers, max)
            }
            _ => Ok(a),
        }
    }

    fn get(&self, path: &str) -> Result<Answer, String> {
        self.ask("GET", path, None, &[], Duration::from_secs(30))
    }

    /// The computer `id` as Boat describes it, or None when Boat has no such computer.
    fn sandbox(&self, id: &str) -> Result<Option<Value>, String> {
        let a = self.get(&format!("/sandboxes/{}", enc(id)))?;
        match a.status {
            404 => Ok(None),
            _ if a.ok() => Ok(Some(a.body.get("sandbox").cloned().unwrap_or(Value::Null))),
            _ => Err(trouble(&a)),
        }
    }

    /// Whether Boat takes the key, by listing this server's computers, which costs nothing.
    /// Err is a sentence for the owner.
    pub fn test(&self, server: &str) -> Result<(), String> {
        let a = self.get(&format!("/sandboxes?label={}&limit=1", enc(&format!("{SERVER_LABEL}={server}"))))?;
        if a.ok() { Ok(()) } else { Err(trouble(&a)) }
    }

    /// A computer's network as Boat reports it: outgoing (open or deny) and incoming (open or
    /// boat-only), for checks.
    pub fn network(&self, id: &str) -> Result<(String, String), String> {
        let s = self.sandbox(id)?.ok_or("Boat has no such computer.")?;
        let side = |k: &str| s.pointer(&format!("/network/{k}")).and_then(Value::as_str).unwrap_or("").to_string();
        Ok((side("mode"), side("inbound")))
    }

    fn remember(&self, server: &str, rivet: &str, id: &str) {
        lock(&self.ids).insert(both(server, rivet), id.to_string());
    }

    fn forget(&self, id: &str) {
        lock(&self.ids).retain(|_, v| v != id);
        lock(&self.extended).remove(id);
        lock(&self.internet).remove(id);
    }

    /// This server's computer for a Rivet, found by its labels.
    fn find(&self, server: &str, rivet: &str) -> Result<Option<Value>, String> {
        let path = format!("/sandboxes?label={}&label={}&state={STATES}&limit=10", enc(&format!("{SERVER_LABEL}={server}")), enc(&format!("{RIVET_LABEL}={rivet}")));
        let a = self.get(&path)?;
        if !a.ok() {
            return Err(trouble(&a));
        }
        // Two carry a Rivet's labels only when making one again stopped between naming the
        // copy and removing the old one: the copy, which Boat keeps no history for, is it.
        let there: Vec<&Value> = a.body.get("sandboxes").and_then(Value::as_array).into_iter().flatten().filter(|s| state_of(s) != State::None).collect();
        Ok(there.iter().find(|s| !keeps_history(s)).or(there.first()).map(|s| (*s).clone()))
    }

    /// Every computer at Boat with these labels, in any state but cancelled.
    fn labeled(&self, labels: &[(&str, &str)]) -> Result<Vec<Value>, String> {
        let wanted: String = labels.iter().map(|(k, v)| format!("label={}&", enc(&format!("{k}={v}")))).collect();
        let mut out = Vec::new();
        let mut cursor = String::new();
        for _ in 0..50 {
            let a = self.get(&format!("/sandboxes?{wanted}state={STATES}&limit=200{cursor}"))?;
            if !a.ok() {
                return Err(trouble(&a));
            }
            out.extend(a.body.get("sandboxes").and_then(Value::as_array).into_iter().flatten().filter(|s| state_of(s) != State::None).cloned());
            match a.body.pointer("/pageInfo/nextCursor").and_then(Value::as_str) {
                Some(next) if a.body.pointer("/pageInfo/hasMore").and_then(Value::as_bool).unwrap_or(false) => cursor = format!("&cursor={}", enc(next)),
                _ => break,
            }
        }
        Ok(out)
    }

    /// This server's computers that Boat still keeps a command history for: the ones made
    /// before computers were made with monitoring off.
    pub fn keeping_history(&self, server: &str) -> Result<Vec<Tagged>, String> {
        Ok(self.labeled(&[(SERVER_LABEL, server)])?.iter().filter(|s| keeps_history(s)).filter_map(tagged).collect())
    }

    /// Makes a stopped computer again as one Boat keeps no history for, with everything on its
    /// disk, the home folder included, and returns the new one's id. Boat can't turn monitoring
    /// off for a computer that's there, but a fork takes `monitoring: false`, and its guide says
    /// "A fork of a stopped sandbox has everything, because the stop took the last snapshot",
    /// where one of a running sandbox can miss the last minute's writes. So only a stopped
    /// computer is copied. The copy is closed to incoming connections and has none of the
    /// account's secrets, like any computer made here, and `keepFiles` keeps the sign-ins the
    /// Rivet made in its home folder, which a no-env fork would otherwise drop. It's checked,
    /// then given the Rivet's labels, and only then is the old one removed. A fork is a start
    /// at Boat.
    ///
    /// Written from Boat's documentation and checked against [crate::fake_boat] only.
    pub fn remake_without_history(&self, id: &str) -> Result<String, String> {
        let Some(old) = self.sandbox(id)? else { return Err("Boat has no such computer any more.".into()) };
        if !keeps_history(&old) {
            return Ok(id.to_string());
        }
        let label = |k: &str| old.pointer(&format!("/labels/{k}")).and_then(Value::as_str).unwrap_or("").to_string();
        let (server, rivet) = (label(SERVER_LABEL), label(RIVET_LABEL));
        if rivet.is_empty() {
            return Err("That computer at Boat isn't a Rivet's.".into());
        }
        // Stopped last time after the copy was named: the copy is the computer already.
        if let Some(copy) = self.find(&server, &rivet)?.filter(|c| !keeps_history(c)) {
            self.delete(id)?;
            return Ok(text(&copy, "id"));
        }
        if old.get("state").and_then(Value::as_str) != Some("archived") {
            return Err(NOT_STOPPED.into());
        }
        // Copies left by a try that stopped before its copy was checked.
        for left in self.labeled(&[(SERVER_LABEL, &server), (REMAKING_LABEL, &rivet)])? {
            let _ = self.delete(&text(&left, "id"));
        }
        let body = json!({ "monitoring": false, "labels": { SERVER_LABEL: server, REMAKING_LABEL: rivet }, "noEnv": true, "keepFiles": true, "network": { "inbound": "boat-only" }, "ttlSeconds": self.ttl });
        let idem = format!("rivet-remake-{}", random_hex(16));
        let deadline = Instant::now() + self.patience;
        let answer = loop {
            let a = self.ask("POST", &format!("/sandboxes/{}/fork", enc(id)), Some(&body), &[("Idempotency-Key", idem.clone())], Duration::from_secs(60))?;
            match (a.status, a.code()) {
                (409, "idempotency_in_progress") if Instant::now() < deadline => std::thread::sleep(self.pause),
                _ if a.ok() => break a,
                (409, "snapshot_data_expired") => {
                    lock(&self.expired).insert(id.to_string());
                    return Err(EXPIRED.into());
                }
                _ => return Err(trouble(&a)),
            }
        };
        let copy = answer.body.get("id").and_then(Value::as_str).map(str::to_string).unwrap_or_else(|| text(answer.body.get("sandbox").unwrap_or(&Value::Null), "id"));
        if copy.is_empty() {
            return Err("Boat answered without the copy's id. Try again.".into());
        }
        let checked = (|| {
            self.wait_ready(&copy)?;
            let made = self.sandbox(&copy)?.ok_or("Boat lost the copy.")?;
            if made.pointer("/network/inbound").and_then(Value::as_str).is_some_and(|i| i != "boat-only") {
                return Err(OPEN.to_string());
            }
            let home = self.command(&copy, "root", &format!("id -u {USER} >/dev/null && test -d {HOME}"), None, &[], Duration::from_secs(60))?;
            if keeps_history(&made) || home.code != Some(0) {
                return Err("Boat's copy of the computer didn't come out right, so the computer was left as it was. Try again later.".to_string());
            }
            // Removed meanwhile, as when its Rivet was deleted: the copy goes too.
            if self.sandbox(id)?.is_none() {
                return Err("The computer was removed while it was being made again.".to_string());
            }
            let named = self.ask("PATCH", &format!("/sandboxes/{}", enc(&copy)), Some(&json!({ "labels": { SERVER_LABEL: server, RIVET_LABEL: rivet } })), &[], Duration::from_secs(30))?;
            if named.ok() { Ok(()) } else { Err(trouble(&named)) }
        })();
        if let Err(why) = checked {
            let _ = self.delete(&copy);
            return Err(why);
        }
        // From here the copy is the Rivet's computer. If the old one outlives this call, the
        // next one removes it.
        let _ = self.delete(id);
        let _ = self.stop(&copy);
        let internet = lock(&self.internet).remove(id);
        self.forget(id);
        self.remember(&server, &rivet, &copy);
        if let Some(on) = internet {
            lock(&self.internet).insert(copy.clone(), on);
        }
        Ok(copy)
    }

    /// Waits until Boat says the computer is ready for commands.
    fn wait_ready(&self, id: &str) -> Result<(), String> {
        let deadline = Instant::now() + self.patience;
        loop {
            let Some(sandbox) = self.sandbox(id)? else {
                self.forget(id);
                return Err("Boat has no such computer any more. The next tool call makes it again.".into());
            };
            if ready(&sandbox) {
                return Ok(());
            }
            match sandbox.get("state").and_then(Value::as_str) {
                Some("error") => {
                    let why = text(&sandbox, "error");
                    return Err(format!("Boat couldn't start the computer{}. Try again, and if it keeps failing, tell the person.", if why.is_empty() { String::new() } else { format!(" ({why})") }));
                }
                Some("archived" | "cancelled") => return Err("Boat stopped the computer while it was starting. Try again.".into()),
                _ => {}
            }
            if Instant::now() > deadline {
                return Err("Boat is taking a long time to start the computer. Try again in a few minutes.".into());
            }
            std::thread::sleep(self.pause);
        }
    }

    /// Moves Boat's auto-stop back, at most every half hour, while the computer is used.
    fn extend(&self, id: &str) {
        if lock(&self.extended).get(id).is_some_and(|at| at.elapsed() < EXTEND_EVERY) {
            return;
        }
        if self.ask("PATCH", &format!("/sandboxes/{}", enc(id)), Some(&json!({ "ttlSeconds": self.ttl })), &[], Duration::from_secs(30)).is_ok_and(|a| a.ok()) {
            lock(&self.extended).insert(id.to_string(), Instant::now());
        }
    }

    /// Lets the computer reach the internet, or not. Incoming connections stay closed: only the
    /// outgoing side is named.
    fn set_internet(&self, id: &str, on: bool) -> Result<(), String> {
        let a = self.ask("PUT", &format!("/sandboxes/{}/network", enc(id)), Some(&json!({ "mode": if on { "open" } else { "deny" } })), &[], Duration::from_secs(30))?;
        if a.ok() { Ok(()) } else { Err(trouble(&a)) }
    }

    /// Puts the computer's outgoing network as its settings say, when it differs.
    fn match_internet(&self, id: &str, sandbox: Option<&Value>) -> Result<(), String> {
        let Some(want) = lock(&self.internet).get(id).copied() else { return Ok(()) };
        let looked;
        let sandbox = match sandbox {
            Some(s) => s,
            None => match self.sandbox(id)? {
                Some(s) => {
                    looked = s;
                    &looked
                }
                None => return Ok(()),
            },
        };
        let mode = sandbox.pointer("/network/mode").and_then(Value::as_str).unwrap_or("open");
        if (mode != "deny") != want { self.set_internet(id, want) } else { Ok(()) }
    }

    /// A computer found at Boat, as [Provider::create] answers it.
    fn found(&self, spec: &Spec, sandbox: &Value) -> Result<Made, String> {
        let id = text(sandbox, "id");
        self.remember(&spec.server, &spec.rivet, &id);
        lock(&self.internet).insert(id.clone(), spec.settings.network);
        let state = state_of(sandbox);
        if state == State::Awake {
            self.extend(&id);
            self.match_internet(&id, Some(sandbox))?;
        }
        Ok(Made { id, state })
    }

    /// Makes a new computer for this server and Rivet and waits until it's ready.
    fn make(&self, spec: &Spec) -> Result<Made, String> {
        let k = both(&spec.server, &spec.rivet);
        let idem = lock(&self.pending).entry(k.clone()).or_insert_with(|| format!("rivet-{}", random_hex(16))).clone();
        let name: String = format!("rivet-{}", spec.rivet).chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '.' { c } else { '-' }).take(120).collect();
        let body = json!({
            "type": self.size,
            "ttlSeconds": self.ttl,
            "name": name,
            "labels": { SERVER_LABEL: spec.server, RIVET_LABEL: spec.rivet },
            "noEnv": true,
            // Boat's reference, for create's "monitoring": "Pass `false` for monitoring off. Boat
            // keeps no command or process output, process list or CPU/RAM samples for this
            // sandbox, and its history, processes and metrics calls answer 409 `monitoring_off`.
            // Live output of a running command still works." So what a Rivet's commands print
            // and what its screen shows while watched aren't kept at Boat. Nothing here calls
            // history, processes or metrics.
            "monitoring": false,
            "network": { "inbound": "boat-only" },
        });
        let deadline = Instant::now() + self.patience;
        let answer = loop {
            // An answer that never came keeps the key, so the next try asks for the same computer.
            let a = self.ask("POST", "/sandboxes", Some(&body), &[("Idempotency-Key", idem.clone())], Duration::from_secs(60))?;
            match (a.status, a.code()) {
                (409, "idempotency_in_progress") if Instant::now() < deadline => std::thread::sleep(self.pause),
                _ if a.ok() => break a,
                (s, _) if s >= 500 => return Err(trouble(&a)),
                _ => {
                    lock(&self.pending).remove(&k);
                    return Err(trouble(&a));
                }
            }
        };
        lock(&self.pending).remove(&k);
        let sandbox = answer.body.get("sandbox").cloned().unwrap_or(Value::Null);
        let id = text(&sandbox, "id");
        if id.is_empty() {
            return Err("Boat answered without the new computer's id. Try again.".into());
        }
        self.remember(&spec.server, &spec.rivet, &id);
        lock(&self.internet).insert(id.clone(), spec.settings.network);
        if sandbox.pointer("/network/inbound").and_then(Value::as_str).is_some_and(|i| i != "boat-only") {
            let _ = self.delete(&id);
            return Err(OPEN.into());
        }
        self.wait_ready(&id)?;
        lock(&self.extended).insert(id.clone(), Instant::now());
        self.settle(&id)?;
        self.match_internet(&id, None)?;
        Ok(Made { id, state: State::Awake })
    }

    /// Makes the user programs run as, and its home folder, as root. Changes nothing when
    /// they're there.
    fn settle(&self, id: &str) -> Result<(), String> {
        let script = format!("id -u {USER} >/dev/null 2>&1 || useradd --home-dir {HOME} --shell /bin/bash {USER}; mkdir -p {HOME} && chown {USER}: {HOME}");
        let ran = self.command(id, "root", &script, None, &[], Duration::from_secs(60))?;
        if ran.code == Some(0) { Ok(()) } else { Err(format!("Boat's computer couldn't be set up for the Rivet: {}. Tell the person.", last_line(&ran.output))) }
    }

    /// Runs `command` with sh in the computer as `user`, with `stdin` as its standard input.
    fn command(&self, id: &str, user: &str, command: &str, stdin: Option<String>, env: &[(String, String)], limit: Duration) -> Result<Ran, String> {
        let seconds = limit.as_secs().clamp(1, COMMAND_MAX);
        let mut vars = Map::new();
        if user == USER {
            vars.insert("HOME".into(), json!(HOME));
        }
        for (k, v) in env {
            vars.insert(k.clone(), json!(v));
        }
        let mut body = json!({ "command": command, "user": user, "timeoutSeconds": seconds, "env": vars });
        if let Some(input) = stdin {
            body["stdin"] = json!(input);
        }
        let path = format!("/sandboxes/{}/commands", enc(id));
        let deadline = Instant::now() + self.patience;
        let a = loop {
            let a = self.ask("POST", &path, Some(&body), &[], Duration::from_secs(seconds + 90))?;
            if a.ok() {
                break a;
            }
            if let Some(why) = not_run(&a) {
                return Err(why);
            }
            if Instant::now() > deadline {
                return Err("The computer is still starting at Boat. Try again in a minute.".into());
            }
            std::thread::sleep(self.pause);
        };
        let b = &a.body;
        let (out, err) = (text(b, "stdout"), text(b, "stderr"));
        let mut output = out;
        if !err.is_empty() {
            if !output.is_empty() && !output.ends_with('\n') {
                output.push('\n');
            }
            output.push_str(&err);
        }
        if b.get("stdoutTruncated").and_then(Value::as_bool).unwrap_or(false) || b.get("stderrTruncated").and_then(Value::as_bool).unwrap_or(false) {
            output = format!("[Boat left out part of the output]\n{output}");
        }
        let timed_out = b.get("timedOut").and_then(Value::as_bool).unwrap_or(false);
        let code = if timed_out { None } else { b.get("exitCode").and_then(Value::as_i64).map(|c| c as i32) };
        Ok(Ran { code, output: tail(&output, OUTPUT_LIMIT) })
    }
}

impl Provider for Boat {
    fn name(&self) -> &'static str {
        "Boat"
    }

    fn create(&self, spec: &Spec) -> Result<Made, String> {
        let known = lock(&self.ids).get(&both(&spec.server, &spec.rivet)).cloned();
        if let Some(id) = known {
            if lock(&self.expired).contains(&id) {
                let _ = self.delete(&id);
            } else {
                match self.sandbox(&id)? {
                    Some(s) if state_of(&s) != State::None => return self.found(spec, &s),
                    _ => self.forget(&id),
                }
            }
        }
        if let Some(s) = self.find(&spec.server, &spec.rivet)? {
            let id = text(&s, "id");
            if s.get("dataExpiredAt").is_some_and(|v| !v.is_null()) || lock(&self.expired).contains(&id) {
                let _ = self.delete(&id);
            } else {
                return self.found(spec, &s);
            }
        }
        self.make(spec)
    }

    /// Installs the Rivet apps with the image's bootstrap.sh, as root, keeping the home folder.
    /// The computer reaches the internet for it even when its settings say not.
    fn reprovision(&self, id: &str, spec: &Spec) -> Result<Made, String> {
        if let Image::Rivet { name, .. } = &spec.image {
            let internet = spec.settings.network;
            if !internet {
                self.set_internet(id, true)?;
            }
            let ran = self.command(id, "root", "sh -s", Some(image::BOOTSTRAP.to_string()), &registry_env(name), Duration::from_secs(COMMAND_MAX));
            if !internet {
                self.set_internet(id, false)?;
            }
            let ran = ran?;
            if ran.code != Some(0) {
                return Err(format!("Boat's computer couldn't get the Rivet apps: {}. Tell the person.", last_line(&ran.output)));
            }
        }
        self.settle(id)?;
        Ok(Made { id: id.to_string(), state: State::Awake })
    }

    fn has_rivet_apps(&self, spec: &Spec) -> bool {
        matches!(spec.image, Image::Rivet { .. })
    }

    fn start(&self, id: &str) -> Result<(), String> {
        if lock(&self.expired).contains(id) {
            return Err(EXPIRED.into());
        }
        let path = format!("/sandboxes/{}/resume", enc(id));
        let deadline = Instant::now() + self.patience;
        loop {
            let a = self.ask("POST", &path, Some(&json!({ "ttlSeconds": self.ttl })), &[], Duration::from_secs(60))?;
            match (a.status, a.code()) {
                _ if a.ok() => break,
                (409, "snapshot_data_expired") => {
                    lock(&self.expired).insert(id.to_string());
                    return Err(EXPIRED.into());
                }
                (409, "sandbox_stopping" | "sandbox_resuming" | "sandbox_securing") if Instant::now() < deadline => std::thread::sleep(self.pause),
                (404, _) => {
                    self.forget(id);
                    return Err("Boat has no such computer any more. The next tool call makes it again.".into());
                }
                // Already running, perhaps: it's awake either way when Boat says so.
                (409, _) if self.status(id) == State::Awake => break,
                _ => return Err(trouble(&a)),
            }
        }
        self.wait_ready(id)?;
        lock(&self.extended).insert(id.to_string(), Instant::now());
        self.match_internet(id, None)
    }

    fn stop(&self, id: &str) -> Result<(), String> {
        let a = self.ask("POST", &format!("/sandboxes/{}/stop", enc(id)), None, &[], Duration::from_secs(60))?;
        lock(&self.extended).remove(id);
        match (a.status, a.code()) {
            (404, _) | (409, "sandbox_stopping") => Ok(()),
            _ if a.ok() => Ok(()),
            _ => Err(trouble(&a)),
        }
    }

    fn status(&self, id: &str) -> State {
        match self.sandbox(id) {
            Ok(Some(s)) => state_of(&s),
            Ok(None) => State::None,
            Err(_) => State::Asleep,
        }
    }

    /// Runs the program as `rivet` in its home folder. Its input goes to Boat base64-encoded,
    /// since Boat takes standard input as text, and is decoded in the computer.
    fn exec(&self, id: &str, argv: &[&str], input: Option<&[u8]>, env: &[(String, String)], limit: Duration) -> Result<Ran, String> {
        let program = argv.iter().map(|a| sh_quote(a)).collect::<Vec<_>>().join(" ");
        let stdin = input.map(base64);
        if stdin.as_ref().is_some_and(|s| s.len() > INPUT_MAX) {
            return Err("That's more than Boat takes at once, about 3.5 MB. Write it in parts.".into());
        }
        let command = match stdin {
            Some(_) => format!("cd {HOME} && base64 -d | {program}"),
            None => format!("cd {HOME} && {program}"),
        };
        self.command(id, USER, &command, stdin, env, limit)
    }

    /// The program as `rivet` in its home folder, carried over Boat's command call ([Line]).
    fn pipe(&self, id: &str, argv: &[&str], env: &[(String, String)]) -> Result<Piped, String> {
        let program = argv.iter().map(|a| sh_quote(a)).collect::<Vec<_>>().join(" ");
        let mut vars = Map::new();
        vars.insert("HOME".into(), json!(HOME));
        vars.insert(PIPE_ENV.into(), json!("base64"));
        for (k, v) in env {
            vars.insert(k.clone(), json!(v));
        }
        let dir = format!("$HOME/.cache/rivet-computer/pipes/{}", random_hex(8));
        // The pipe is opened for reading and writing, so the program never sees its input end
        // between two writes, and the process id left beside it is the program's own. A folder
        // left by a program that a stop of the computer ended is cleared away first, but never
        // this program's own: started again, it keeps its pipe, so a line written as Boat ended
        // its command waits there for it and the write doesn't fail and close the line.
        let script = format!(
            r#"d="{dir}"; cd "$HOME" && for o in "${{d%/*}}"/*; do [ "$o" = "$d" ] || kill -0 "$(cat "$o/pid" 2>/dev/null)" 2>/dev/null || rm -rf "$o"; done; mkdir -p "$d" && chmod 700 "$d" && {{ [ -p "$d/in" ] || mkfifo -m 600 "$d/in"; }} && echo $$ > "$d/pid" && exec 3<>"$d/in" && exec {program} <&3 3<&- 2>/dev/null"#
        );
        let start = json!({ "command": script, "user": USER, "timeoutSeconds": self.stream, "stream": true, "env": vars });
        let line = Arc::new(Line { base: self.base.clone(), key: self.key.clone(), id: id.to_string(), dir, start, ttl: self.ttl, seconds: self.stream, closed: AtomicBool::new(false), curl: Mutex::new(None) });
        let deadline = Instant::now() + self.patience;
        let lines = loop {
            match line.open()? {
                Ok(lines) => break lines,
                Err(a) => {
                    if let Some(why) = not_run(&a) {
                        return Err(why);
                    }
                }
            }
            if Instant::now() > deadline {
                return Err("The computer is still starting at Boat. Try again in a minute.".into());
            }
            std::thread::sleep(self.pause);
        };
        self.extend(id);
        let (tx, rx) = mpsc::channel::<Vec<u8>>();
        {
            let line = line.clone();
            std::thread::spawn(move || {
                while let Ok(mut batch) = rx.recv() {
                    // What was written while the last batch was on its way goes as one command.
                    while let Ok(more) = rx.try_recv() {
                        batch.extend(more);
                    }
                    if line.closed.load(Ordering::SeqCst) {
                        break;
                    }
                    if !line.short(WRITE, Some(String::from_utf8_lossy(&batch).into_owned())) {
                        line.end();
                        break;
                    }
                }
            });
        }
        let stop = {
            let line = line.clone();
            Stop::new(move || line.end())
        };
        Ok(Piped { input: Box::new(ToBoat { tx, held: Vec::new(), line: line.clone() }), output: Box::new(FromBoat { line, lines: Some(lines), text: String::new(), ready: Vec::new() }), stop })
    }

    fn delete(&self, id: &str) -> Result<(), String> {
        let a = self.ask("DELETE", &format!("/sandboxes/{}", enc(id)), None, &[("X-Ascii-Confirm-Delete", id.to_string())], Duration::from_secs(60))?;
        if a.ok() || a.status == 404 {
            self.forget(id);
            lock(&self.expired).remove(id);
            return Ok(());
        }
        Err(trouble(&a))
    }

    fn list_tagged(&self, server: &str) -> Result<Vec<Tagged>, String> {
        Ok(self.labeled(&[(SERVER_LABEL, server)])?.iter().filter_map(tagged).collect())
    }
}

/// Whether Boat keeps a command history for this computer. Its reference, for a sandbox's
/// "monitoring": "False when the sandbox was created with monitoring off." One that doesn't
/// say is taken to keep it, as Boat's default does.
fn keeps_history(sandbox: &Value) -> bool {
    sandbox.get("monitoring").and_then(Value::as_bool) != Some(false)
}

/// A computer at Boat that carries a Rivet's label.
fn tagged(s: &Value) -> Option<Tagged> {
    let rivet = s.pointer(&format!("/labels/{RIVET_LABEL}")).and_then(Value::as_str)?;
    Some(Tagged { id: text(s, "id"), rivet: rivet.to_string(), state: state_of(s), stopped_at: s.get("stoppedAt").and_then(Value::as_str).and_then(unix_of) })
}

/// What Boat's answer to a command that didn't run means: None to ask again in a moment, else a
/// sentence. Boat's reference names two of the codes with either prefix, so both are read.
fn not_run(a: &Answer) -> Option<String> {
    let message = a.body.get("message").or_else(|| a.body.pointer("/error/details/message")).and_then(Value::as_str).unwrap_or("");
    match (a.status, a.code()) {
        (409, "sandbox_starting" | "boat_starting") => None,
        (502, "sandbox_direct_failed" | "boat_direct_failed") if message == "sandbox_restoring" => None,
        (502, "sandbox_direct_failed" | "boat_direct_failed") => Some(MAYBE_RAN.into()),
        (409, "machine_not_running" | "sandbox_not_ready") => Some(STOPPED.into()),
        _ => Some(trouble(a)),
    }
}

/// curl's config for one request to Boat. It holds the key, so it only ever goes to curl on its
/// standard input.
fn config(base: &str, key: &str, method: &str, path: &str, body: Option<&Value>, headers: &[(&str, String)], max: Duration) -> String {
    let mut cfg = format!("url = {}\nrequest = {}\nsilent\nshow-error\nmax-time = {}\ndump-header = \"-\"\n", quoted(&format!("{base}{path}")), quoted(method), max.as_secs().max(5));
    cfg.push_str(&format!("header = {}\n", quoted(&format!("Authorization: Bearer {key}"))));
    for (k, v) in headers {
        cfg.push_str(&format!("header = {}\n", quoted(&format!("{k}: {v}"))));
    }
    if let Some(b) = body {
        cfg.push_str(&format!("header = \"Content-Type: application/json\"\ndata-binary = {}\n", quoted(&b.to_string())));
    }
    cfg
}

/// One request to Boat. Err is a sentence, when Boat couldn't be reached at all.
fn request(base: &str, key: &str, method: &str, path: &str, body: Option<&Value>, headers: &[(&str, String)], max: Duration) -> Result<Answer, String> {
    let mut cfg = config(base, key, method, path, body, headers, max);
    cfg.push_str("header = \"Accept: application/json\"\n");
    // Boat cuts a command's output itself; this keeps an answer that didn't from being held whole.
    cfg.push_str(&format!("max-filesize = {}\n", crate::PRINT_MAX));
    let mut child = Command::new("curl").args(["-K", "-"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|_| NO_CURL.to_string())?;
    // The key is in this config, so a failed write is never put into the error.
    child.stdin.take().ok_or(UNREACHABLE)?.write_all(cfg.as_bytes()).map_err(|_| format!("{UNREACHABLE}. Try again in a few minutes."))?;
    let out = child.wait_with_output().map_err(|_| format!("{UNREACHABLE}. Try again in a few minutes."))?;
    if out.stdout.is_empty() {
        let why = String::from_utf8_lossy(&out.stderr);
        return Err(format!("{UNREACHABLE} ({}). Try again in a few minutes.", why.trim().trim_start_matches("curl: ")));
    }
    Ok(parse(&String::from_utf8_lossy(&out.stdout)))
}

/// Writes a batch of lines to a followed program's pipe, once the program is there to read it:
/// it may be starting, or starting again.
const WRITE: &str = r#"i=0; until kill -0 "$(cat "$d/pid" 2>/dev/null)" 2>/dev/null; do i=$((i+1)); [ "$i" -gt 25 ] && exit 1; sleep 0.2; done; cat > "$d/in""#;
/// Stops a followed program and removes its pipe.
const END: &str = r#"kill "$(cat "$d/pid" 2>/dev/null)" 2>/dev/null; rm -rf "$d""#;

/// A program in a computer at Boat that someone follows live ([Provider::pipe]), such as the
/// view of a screen. Boat has no pipe into a computer and no call that writes to a running
/// program, so both directions cross its command call, and the computer still opens no port:
///
/// - Out: the program is one command sent with `stream: true`, which Boat answers with a line of
///   JSON for each piece the program writes, as text. So the program is asked for text
///   ([PIPE_ENV]), and each line of base64 becomes bytes again here. Boat ends a command after
///   [COMMAND_MAX] seconds, and the program is then started again; its reader sees it start
///   over and nothing else.
/// - In: the program reads a named pipe in a folder of its own under the home folder, and each
///   batch of lines is one short command whose standard input is written to that pipe. Boat
///   keeps a command's text in its history but not its standard input, so what a person types
///   isn't kept there. What the program writes is kept there, as every command's output is.
/// - Ending: one short command stops the program by the process id it left beside the pipe,
///   and the stream is closed. If that command doesn't reach Boat, a program that ends when
///   nothing is written to it, as the view does, still ends, and Boat ends the command at its
///   time limit at the latest.
///
/// None of these calls starts a stopped computer: Boat refuses them, and the reader sees the
/// program's output end.
///
/// Written from Boat's documentation (docs.boat.dev, December 2026) and checked against
/// [crate::fake_boat] only: none of this has run at Boat.
struct Line {
    base: String,
    key: String,
    id: String,
    /// The program's folder in the computer, as the computer's shell reads it.
    dir: String,
    /// The command that starts the program.
    start: Value,
    ttl: u64,
    seconds: u64,
    closed: AtomicBool,
    /// The curl that holds the stream open.
    curl: Mutex<Option<Child>>,
}

impl Line {
    fn commands(&self) -> String {
        format!("/sandboxes/{}/commands", enc(&self.id))
    }

    /// Starts the program and opens the stream of what it writes. The inner Err is Boat's
    /// refusal, the outer a sentence when Boat couldn't be reached.
    fn open(&self) -> Result<Result<BufReader<ChildStdout>, Answer>, String> {
        let unreachable = || format!("{UNREACHABLE}. Try again in a few minutes.");
        let mut cfg = config(&self.base, &self.key, "POST", &self.commands(), Some(&self.start), &[], Duration::from_secs(self.seconds + 90));
        cfg.push_str("header = \"Accept: application/x-ndjson, application/json\"\nno-buffer\n");
        let mut child = Command::new("curl").args(["-K", "-"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|_| NO_CURL.to_string())?;
        // The key is in this config, so a failed write is never put into the error.
        let wrote = child.stdin.take().is_some_and(|mut i| i.write_all(cfg.as_bytes()).is_ok());
        let Some(out) = child.stdout.take().filter(|_| wrote) else {
            let _ = child.kill();
            let _ = child.wait();
            return Err(unreachable());
        };
        let mut lines = BufReader::new(out);
        let mut a = head(&mut lines);
        if a.ok() {
            *lock(&self.curl) = Some(child);
            return Ok(Ok(lines));
        }
        let mut rest = String::new();
        let _ = lines.read_to_string(&mut rest);
        let _ = child.wait();
        if a.status == 0 {
            return Err(unreachable());
        }
        a.body = serde_json::from_str(&rest).unwrap_or(Value::Null);
        Ok(Err(a))
    }

    /// The program started again after Boat ended its command at the time limit. None when it
    /// can't be, or the line was closed meanwhile.
    fn again(&self) -> Option<BufReader<ChildStdout>> {
        self.hang_up();
        let lines = self.open().ok()?.ok()?;
        if self.closed.load(Ordering::SeqCst) {
            self.short(END, None);
            self.hang_up();
            return None;
        }
        // Being watched is being used, so Boat's own auto-stop moves back.
        let _ = request(&self.base, &self.key, "PATCH", &format!("/sandboxes/{}", enc(&self.id)), Some(&json!({ "ttlSeconds": self.ttl })), &[], Duration::from_secs(30));
        Some(lines)
    }

    fn hang_up(&self) {
        if let Some(mut curl) = lock(&self.curl).take() {
            let _ = curl.kill();
            let _ = curl.wait();
        }
    }

    /// One short command with `d` as the program's folder. True when it ran and succeeded.
    fn short(&self, script: &str, stdin: Option<String>) -> bool {
        let mut body = json!({ "command": format!("d=\"{}\"; {script}", self.dir), "user": USER, "timeoutSeconds": SHORT, "env": { "HOME": HOME } });
        if let Some(input) = stdin {
            body["stdin"] = json!(input);
        }
        request(&self.base, &self.key, "POST", &self.commands(), Some(&body), &[], Duration::from_secs(SHORT + 15)).is_ok_and(|a| a.ok() && a.body.get("exitCode").and_then(Value::as_i64) == Some(0))
    }

    /// Stops the program and closes the stream, once.
    fn end(&self) {
        if self.closed.swap(true, Ordering::SeqCst) {
            return;
        }
        self.short(END, None);
        self.hang_up();
    }
}

/// The longest line taken from Boat's stream of a followed program, and the most of the
/// program's own line held before its end: a whole screen's frame as one line of base64 is under
/// 17 MB. Past it the stream is dropped and the program stopped.
const FOLLOWED_LINE_MAX: usize = 24 * 1024 * 1024;

/// What a followed program writes, read from Boat's stream.
struct FromBoat {
    line: Arc<Line>,
    lines: Option<BufReader<ChildStdout>>,
    /// Output that hasn't reached the end of its line yet.
    text: String,
    ready: Vec<u8>,
}

impl Read for FromBoat {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        loop {
            if !self.ready.is_empty() {
                let n = buf.len().min(self.ready.len());
                buf[..n].copy_from_slice(&self.ready[..n]);
                self.ready.drain(..n);
                return Ok(n);
            }
            let Some(lines) = self.lines.as_mut() else { return Ok(0) };
            let Some(frame) = crate::line(lines, FOLLOWED_LINE_MAX) else {
                // The stream broke off without saying how the program ended, so it may still
                // be running, or said more in a line than any program here says: it's stopped.
                self.lines = None;
                self.text.clear();
                self.line.end();
                continue;
            };
            let Ok(frame) = serde_json::from_str::<Value>(frame.trim()) else { continue };
            match frame.get("type").and_then(Value::as_str) {
                Some("stdout") => {
                    // Only what just came is looked through for a line's end, so a long line held
                    // across many pieces isn't searched again for each.
                    let mut from = self.text.len();
                    self.text.push_str(frame.get("data").and_then(Value::as_str).unwrap_or(""));
                    while let Some(end) = self.text[from..].find('\n').map(|i| from + i) {
                        from = 0;
                        let line: String = self.text.drain(..=end).collect();
                        if let Some(bytes) = unbase64(&line) {
                            self.ready.extend(bytes);
                        }
                    }
                    if self.text.len() > FOLLOWED_LINE_MAX {
                        self.lines = None;
                        self.text.clear();
                        self.line.end();
                    }
                }
                Some("exit") if frame.get("timedOut").and_then(Value::as_bool).unwrap_or(false) && !self.line.closed.load(Ordering::SeqCst) => {
                    self.text.clear();
                    self.lines = self.line.again();
                    if self.lines.is_none() {
                        self.line.end();
                    }
                }
                Some("exit" | "error") => {
                    self.lines = None;
                    self.line.end();
                }
                _ => {}
            }
        }
    }
}

/// Lines for a followed program, sent on at each flush.
struct ToBoat {
    tx: mpsc::Sender<Vec<u8>>,
    held: Vec<u8>,
    line: Arc<Line>,
}

impl Write for ToBoat {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        if self.line.closed.load(Ordering::SeqCst) {
            return Err(std::io::ErrorKind::BrokenPipe.into());
        }
        self.held.extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        if self.held.is_empty() {
            return Ok(());
        }
        self.tx.send(std::mem::take(&mut self.held)).map_err(|_| std::io::ErrorKind::BrokenPipe.into())
    }
}

/// The status and headers of an answer as curl writes them ahead of a body that's still
/// coming, which is left unread. After a `100 Continue` the next block is the answer's.
fn head(r: &mut impl BufRead) -> Answer {
    let mut a = Answer::default();
    loop {
        let mut first = true;
        a.headers.clear();
        loop {
            let mut line = String::new();
            if r.read_line(&mut line).unwrap_or(0) == 0 {
                return a;
            }
            let line = line.trim_end();
            if line.is_empty() {
                break;
            }
            if std::mem::take(&mut first) {
                a.status = line.split_whitespace().nth(1).and_then(|s| s.parse().ok()).unwrap_or(0);
            } else if let Some((k, v)) = line.split_once(':') {
                a.headers.push((k.trim().to_string(), v.trim().to_string()));
            }
        }
        if a.status != 100 {
            return a;
        }
    }
}

/// Where bootstrap.sh fetches the apps from, for an image other than the published one.
pub(crate) fn registry_env(name: &str) -> Vec<(String, String)> {
    if name == image::published() {
        return Vec::new();
    }
    let Some((host, rest)) = name.split_once('/').filter(|(h, _)| h.contains('.') || h.contains(':')) else { return Vec::new() };
    let repository = rest.rsplit_once(':').map_or(rest, |(r, _)| r);
    let scheme = if host.starts_with("localhost") || host.starts_with("127.") { "http" } else { "https" };
    vec![("RIVET_COMPUTER_REGISTRY".into(), format!("{scheme}://{host}")), ("RIVET_COMPUTER_REPOSITORY".into(), repository.to_string())]
}

/// A string for curl's config: quoted, with what needs it escaped.
fn quoted(s: &str) -> String {
    let mut out = String::from("\"");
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

/// Headers then a JSON body, as curl gives them; after a `100 Continue` the last block of
/// headers is the answer's.
fn parse(text: &str) -> Answer {
    let mut a = Answer::default();
    let mut rest = text;
    while rest.starts_with("HTTP/") {
        let (block, after) = match rest.find("\r\n\r\n") {
            Some(i) => (&rest[..i], &rest[i + 4..]),
            None => (rest, ""),
        };
        let mut lines = block.lines();
        a.status = lines.next().and_then(|l| l.split_whitespace().nth(1)).and_then(|s| s.parse().ok()).unwrap_or(0);
        a.headers = lines.filter_map(|l| l.split_once(':')).map(|(k, v)| (k.trim().to_string(), v.trim().to_string())).collect();
        rest = after;
    }
    a.body = serde_json::from_str(rest).unwrap_or(Value::Null);
    a
}

/// One word for sh, quoted.
pub(crate) fn sh_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', r"'\''"))
}

/// Percent-encodes what isn't safe in a URL's path or query.
fn enc(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-._~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Bytes as standard base64, with padding.
pub fn base64(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = (chunk[0] as u32) << 16 | (*chunk.get(1).unwrap_or(&0) as u32) << 8 | *chunk.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(B64[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// Each byte's place in [B64], or 255.
const UNB64: [u8; 256] = {
    let mut t = [255u8; 256];
    let mut i = 0;
    while i < 64 {
        t[B64[i] as usize] = i as u8;
        i += 1;
    }
    t
};

pub(crate) fn unbase64(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(text.len() / 4 * 3);
    let (mut n, mut bits) = (0u32, 0);
    for c in text.bytes().filter(|c| !c.is_ascii_whitespace() && *c != b'=') {
        let six = UNB64[c as usize];
        if six == 255 {
            return None;
        }
        n = n << 6 | six as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((n >> bits) as u8);
            n &= (1 << bits) - 1;
        }
    }
    Some(out)
}

fn random_hex(n: usize) -> String {
    let mut b = vec![0u8; n];
    let filled = std::fs::File::open("/dev/urandom").and_then(|mut f| std::io::Read::read_exact(&mut f, &mut b)).is_ok();
    if !filled {
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0) ^ std::process::id() as u128;
        b.iter_mut().enumerate().for_each(|(i, x)| *x = (t >> (8 * (i % 16))) as u8);
    }
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// Seconds since 1970 for a time Boat writes, as 2026-12-03T10:00:00.000Z.
pub fn unix_of(iso: &str) -> Option<i64> {
    let (date, time) = iso.split_once('T')?;
    let mut d = date.split('-').map(|p| p.parse::<i64>().ok());
    let (y, m, day) = (d.next()??, d.next()??, d.next()??);
    let mut t = time.trim_end_matches('Z').split('+').next()?.split(':');
    let (h, min) = (t.next()?.parse::<i64>().ok()?, t.next()?.parse::<i64>().ok()?);
    let s = t.next().and_then(|s| s.split('.').next()).and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
    let (y, m) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + (153 * m + 2) / 5 + day - 1;
    Some((era * 146_097 + doe - 719_468) * 86_400 + h * 3600 + min * 60 + s)
}

/// A time as Boat writes it, from seconds since 1970.
pub fn iso_of(unix: i64) -> String {
    let (days, secs) = (unix.div_euclid(86_400), unix.rem_euclid(86_400));
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.000Z", secs / 3600, secs % 3600 / 60, secs % 60)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake_boat::FakeBoat;
    use crate::{Computer, Settings};
    use std::sync::Arc;

    const KEY: &str = "boat_test_0123456789";

    fn boat(fake: &FakeBoat) -> Boat {
        Boat::new(&fake.key).at(&fake.url).patience(Duration::from_secs(10), Duration::from_millis(10))
    }

    fn spec(rivet: &str, image: Image) -> Spec {
        Spec { server: "s1".into(), rivet: rivet.into(), settings: Settings { on: true, ..Settings::default() }, image }
    }

    fn secs(n: u64) -> Duration {
        Duration::from_secs(n)
    }

    #[test]
    fn a_key_is_checked_before_it_is_kept() {
        assert_eq!(check_key("  boat_abc123\n").unwrap(), "boat_abc123");
        assert!(check_key("box_old").is_ok(), "Boat's old prefix still works");
        assert_eq!(check_key("").unwrap_err(), "Paste the key first.");
        for bad in ["sk-ant-123", "boat_has space", "boat_\u{7}"] {
            assert!(check_key(bad).is_err(), "{bad}");
        }
        let fake = FakeBoat::start(KEY);
        assert!(!format!("{:?}", boat(&fake)).contains(KEY), "the key never shows in a debug line");
    }

    #[test]
    fn the_little_formats_round_trip() {
        for b in [&b""[..], b"a", b"ab", b"abc", b"\x00\xff\x10binary\n"] {
            assert_eq!(unbase64(&base64(b)).unwrap(), b);
        }
        assert_eq!(base64(b"Rivet"), "Uml2ZXQ=");
        assert_eq!(unix_of("2026-12-03T10:00:00.000Z"), Some(1_796_292_000));
        assert_eq!(iso_of(1_796_292_000), "2026-12-03T10:00:00.000Z");
        assert_eq!(unix_of(&iso_of(951_782_400)), Some(951_782_400), "a leap day");
        assert_eq!(enc("rivet.server=s1"), "rivet.server%3Ds1");
        assert_eq!(sh_quote("it's"), r"'it'\''s'");
        assert_eq!(registry_env(&image::published()), Vec::<(String, String)>::new());
        assert_eq!(registry_env("localhost:5055/rivetsoft/rivet-computer:1"), [("RIVET_COMPUTER_REGISTRY".to_string(), "http://localhost:5055".to_string()), ("RIVET_COMPUTER_REPOSITORY".to_string(), "rivetsoft/rivet-computer".to_string())]);
    }

    #[test]
    fn a_computer_is_made_once_closed_labeled_and_without_the_accounts_secrets() {
        let fake = FakeBoat::start(KEY);
        let b = boat(&fake);
        fake.lose_next_create();
        assert!(b.create(&spec("i1.ada", Image::Plain)).is_err(), "the answer was lost");
        let made = b.make(&spec("i1.ada", Image::Plain)).unwrap();
        assert_eq!(made.state, State::Awake);
        assert_eq!(fake.sandboxes().len(), 1, "asking again with the same Idempotency-Key made no second computer");
        assert_eq!(fake.requests().iter().filter(|r| *r == "POST /sandboxes").count(), 2);
        assert_eq!(b.create(&spec("i1.ada", Image::Plain)).unwrap().id, made.id);
        assert_eq!(fake.requests().iter().filter(|r| *r == "POST /sandboxes").count(), 2, "one that's there is found, not made");
        let s = fake.sandbox(&made.id).unwrap();
        assert_eq!((s.inbound.as_str(), s.no_env, s.size.as_str(), s.ttl), ("boat-only", true, "small", Some(7200)));
        assert_eq!(s.labels.get(SERVER_LABEL).map(String::as_str), Some("s1"));
        assert_eq!(s.labels.get(RIVET_LABEL).map(String::as_str), Some("i1.ada"));
        assert!(s.users.contains("rivet"), "the user programs run as is made");
        let fresh = boat(&fake);
        assert_eq!(fresh.create(&spec("i1.ada", Image::Plain)).unwrap().id, made.id, "another start of the server finds it by its labels");
        assert_ne!(fresh.create(&spec("i1.kai", Image::Plain)).unwrap().id, made.id);
        assert_eq!(fake.sandboxes().len(), 2);
    }

    #[test]
    fn a_computer_is_made_with_monitoring_off_and_ones_made_before_are_told_apart() {
        let fake = FakeBoat::start(KEY);
        let b = boat(&fake);
        let new = b.make(&spec("i1.ada", Image::Plain)).unwrap();
        let old = b.make(&spec("i1.kai", Image::Plain)).unwrap();
        assert!(!fake.sandbox(&new.id).unwrap().monitoring, "create asked Boat to keep no history");
        fake.made_with_monitoring(&old.id);
        assert_eq!(b.keeping_history("s1").unwrap().iter().map(|t| t.rivet.clone()).collect::<Vec<_>>(), ["i1.kai"]);
        assert!(b.keeping_history("s2").unwrap().is_empty(), "another server's computers aren't counted");
    }

    /// A computer made before monitoring was turned off, stopped, with files in its home.
    fn old_computer(fake: &FakeBoat, b: &Arc<Boat>) -> String {
        fake.polls(0);
        let c = Computer::at(b.clone(), "s1", "i1.ada", Settings { on: true, ..Settings::default() }, None);
        c.write_file("notes/plan.md", b"ship it", secs(5)).unwrap();
        c.write_file(".netrc", b"machine example.com", secs(5)).unwrap();
        let id = c.id().unwrap();
        fake.made_with_monitoring(&id);
        assert_eq!(b.remake_without_history(&id).unwrap_err(), NOT_STOPPED, "a running one is left alone, since its copy could miss files");
        assert_eq!(fake.sandboxes().len(), 1);
        b.stop(&id).unwrap();
        id
    }

    #[test]
    fn a_stopped_computer_is_made_again_without_history_and_keeps_its_home() {
        let fake = FakeBoat::start(KEY);
        let b = Arc::new(boat(&fake));
        let old = old_computer(&fake, &b);
        let copy = b.remake_without_history(&old).unwrap();
        assert_ne!(copy, old);
        assert!(fake.sandbox(&old).is_none(), "the old one is removed");
        assert_eq!(fake.requests().iter().filter(|r| r.ends_with("/fork")).count(), 1, "one copy, which is one start");
        let s = fake.sandbox(&copy).unwrap();
        assert_eq!((s.monitoring, s.inbound.as_str(), s.no_env, s.ttl, s.starts), (false, "boat-only", true, Some(7200), 1));
        assert_eq!((s.labels.get(SERVER_LABEL).map(String::as_str), s.labels.get(RIVET_LABEL).map(String::as_str), s.labels.len()), (Some("s1"), Some("i1.ada"), 2), "it carries the Rivet's labels and nothing else");
        assert!(s.state.starts_with("archiv"), "and it's stopped again, so nothing bills");
        assert_eq!(s.files.get("/home/rivet/notes/plan.md").map(Vec::as_slice), Some(&b"ship it"[..]));
        assert!(s.files.contains_key("/home/rivet/.netrc"), "a sign-in the Rivet made in its home is kept too");
        assert!(b.keeping_history("s1").unwrap().is_empty());
        let c = Computer::at(b.clone(), "s1", "i1.ada", Settings { on: true, ..Settings::default() }, None);
        assert_eq!(c.read_file("notes/plan.md", secs(5)).unwrap().output, "ship it", "the Rivet's computer is the copy now");
        assert_eq!(c.id().unwrap(), copy);
        assert_eq!(b.remake_without_history(&copy).unwrap(), copy, "one Boat keeps no history for is left as it is");
        assert_eq!(fake.sandboxes().len(), 1);
    }

    #[test]
    fn a_copy_that_comes_out_wrong_is_removed_and_the_computer_left_as_it_was() {
        let fake = FakeBoat::start(KEY);
        let b = Arc::new(boat(&fake));
        let old = old_computer(&fake, &b);
        fake.forks_keep_history();
        assert!(b.remake_without_history(&old).unwrap_err().contains("left as it was"));
        let there = fake.sandboxes();
        assert_eq!(there.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(), [old.as_str()], "the copy is gone and the old one stays");
        assert_eq!(there[0].labels.get(RIVET_LABEL).map(String::as_str), Some("i1.ada"));
        assert!(there[0].files.contains_key("/home/rivet/notes/plan.md"));
        fake.expire(&old);
        assert_eq!(b.remake_without_history(&old).unwrap_err(), EXPIRED, "one whose files Boat removed can't be copied");
        assert_eq!(fake.sandboxes().len(), 1);
    }

    #[test]
    fn a_remake_that_stopped_before_removing_the_old_computer_is_finished_next_time() {
        let fake = FakeBoat::start(KEY);
        let b = Arc::new(boat(&fake));
        let old = old_computer(&fake, &b);
        fake.fail_next("DELETE", &format!("/sandboxes/{old}"), 500, "internal_error");
        let copy = b.remake_without_history(&old).unwrap();
        assert_eq!(fake.sandboxes().len(), 2, "the old one outlived the call");
        let c = Computer::at(b.clone(), "s1", "i1.ada", Settings { on: true, ..Settings::default() }, None);
        assert_eq!(boat(&fake).create(&spec("i1.ada", Image::Plain)).unwrap().id, copy, "of the two, the Rivet's computer is the one without history");
        assert_eq!(c.read_file("notes/plan.md", secs(5)).unwrap().output, "ship it");
        assert_eq!(b.remake_without_history(&old).unwrap(), copy);
        assert_eq!(fake.sandboxes().iter().map(|s| s.id.clone()).collect::<Vec<_>>(), [copy], "and the next try removes the old one without another copy");
        assert_eq!(fake.requests().iter().filter(|r| r.ends_with("/fork")).count(), 1);
    }

    #[test]
    fn a_computer_runs_programs_keeps_files_sleeps_and_wakes_over_the_api() {
        let fake = FakeBoat::start(KEY);
        let b = Arc::new(boat(&fake));
        let c = Computer::at(b.clone(), "s1", "i1.ada", Settings { on: true, ..Settings::default() }, None).with_image(Image::pulled(None));
        assert_eq!(c.run("ls -la", secs(5)).unwrap().output, "bash -lc ls -la");
        let id = c.id().unwrap();
        let s = fake.sandbox(&id).unwrap();
        assert_eq!(s.files.get(image::VERSION_FILE).map(|v| String::from_utf8_lossy(v).trim().to_string()), Some(image::VERSION.to_string()), "bootstrap.sh gave it the Rivet apps");
        let binary = b"\x00\x01notes\xff\n".to_vec();
        c.write_file("notes/plan.bin", &binary, secs(5)).unwrap();
        assert_eq!(fake.sandbox(&id).unwrap().files.get("/home/rivet/notes/plan.bin"), Some(&binary), "standard input crosses as base64 and arrives whole");
        c.write_file("notes/plan.md", b"ship it", secs(5)).unwrap();
        assert_eq!(c.read_file("notes/plan.md", secs(5)).unwrap().output, "ship it");
        assert_eq!(c.read_file("nope", secs(5)).unwrap().code, Some(1));
        let token = [("TOKEN".to_string(), "kept-out-of-argv".to_string())];
        assert_eq!(c.exec_with(&["printenv", "TOKEN"], None, &token, secs(5)).unwrap().output.trim(), "kept-out-of-argv");
        assert_eq!(c.exec(&["sleep", "900"], None, secs(5)).unwrap().code, None, "a command past its time has no exit code");
        c.sleep().unwrap();
        assert_eq!(c.state(), State::Asleep);
        assert_eq!(c.read_file("notes/plan.md", secs(5)).unwrap().output, "ship it", "a wake resumes it with its files");
        assert_eq!(fake.sandbox(&id).unwrap().starts, 2);
        assert!(fake.requests().iter().filter(|r| r.ends_with("/commands") && r.starts_with("POST")).count() >= 6);
        assert_eq!(b.list_tagged("s1").unwrap().iter().map(|t| (t.id.clone(), t.rivet.clone())).collect::<Vec<_>>(), [(id.clone(), "i1.ada".to_string())]);
        assert!(b.list_tagged("s2").unwrap().is_empty(), "another server's tag lists nothing");
        c.remove().unwrap();
        assert!(fake.sandboxes().is_empty());
        assert_eq!(c.state(), State::None);
    }

    #[test]
    fn a_computer_whose_disk_boat_removed_is_made_again_and_the_person_is_told() {
        let fake = FakeBoat::start(KEY);
        let c = Computer::at(Arc::new(boat(&fake)), "s1", "i1.ada", Settings { on: true, ..Settings::default() }, None).with_image(Image::Plain);
        c.write_file("old.txt", b"gone soon", secs(5)).unwrap();
        let old = c.id().unwrap();
        c.sleep().unwrap();
        fake.expire(&old);
        let fresh = Computer::at(Arc::new(boat(&fake)), "s1", "i1.ada", c.settings.clone(), Some(old.clone())).with_image(Image::Plain);
        fresh.provider().stop(&old).unwrap();
        assert_eq!(fresh.provider().start(&old).unwrap_err(), EXPIRED);
        assert_eq!(fresh.run("ls", secs(5)).unwrap().output, "bash -lc ls", "the next call makes it again from scratch");
        assert_ne!(fresh.id().unwrap(), old);
        assert!(fake.sandbox(&old).is_none(), "the empty one at Boat is removed");
        assert_eq!(fresh.read_file("old.txt", secs(5)).unwrap().code, Some(1));
    }

    #[test]
    fn a_wake_that_boat_refuses_says_what_to_do() {
        let fake = FakeBoat::start(KEY);
        let b = boat(&fake);
        let id = b.create(&spec("i1.ada", Image::Plain)).unwrap().id;
        b.stop(&id).unwrap();
        fake.fail_next("POST", "/resume", 402, "billing_required");
        assert_eq!(b.start(&id).unwrap_err(), "Boat wants a payment before it starts more computers. The owner can add one in Boat's dashboard.");
        fake.limit_starts(0);
        assert_eq!(b.start(&id).unwrap_err(), "Boat's limit on starting computers this minute is reached. Try again in 30 seconds.");
        fake.limit_starts(5);
        fake.fail_next("GET", "/sandboxes/", 503, "no_ready_machine");
        b.start(&id).unwrap();
        assert_eq!(b.status(&id), State::Awake, "a 503 that asks for a short wait is tried once more");
        fake.fail_next("POST", "/commands", 502, "sandbox_direct_failed");
        assert_eq!(b.exec(&id, &["ls"], None, &[], secs(5)).unwrap_err(), MAYBE_RAN);
        fake.fail_next("POST", "/commands", 409, "sandbox_starting");
        assert_eq!(b.exec(&id, &["ls"], None, &[], secs(5)).unwrap().output, "ls", "a computer still starting is asked again");
        fake.fail_next("GET", "/sandboxes", 403, "api_key_expired");
        assert!(b.test("s1").unwrap_err().contains("has expired"));
        let wrong = Boat::new("boat_not_this_one").at(&fake.url);
        let said = wrong.test("s1").unwrap_err();
        assert_eq!(said, "Boat didn't accept this server's key. The owner can replace it in Preferences, under Computers.");
        assert!(!said.contains("boat_not_this_one"));
        assert!(boat(&fake).test("s1").is_ok());
    }

    #[test]
    fn a_key_that_cant_close_inbound_makes_no_computer() {
        let fake = FakeBoat::start(KEY);
        fake.without_network_write();
        let said = boat(&fake).create(&spec("i1.ada", Image::Plain)).unwrap_err();
        assert!(said.contains("isn't allowed"), "{said}");
        assert!(fake.sandboxes().is_empty());
    }

    #[test]
    fn a_computer_without_the_internet_is_cut_off_but_still_gets_its_apps() {
        let fake = FakeBoat::start(KEY);
        let off = Settings { on: true, network: false, ..Settings::default() };
        let c = Computer::at(Arc::new(boat(&fake)), "s1", "i1.ada", off, None).with_image(Image::pulled(None));
        c.run("ls", secs(5)).unwrap();
        let s = fake.sandbox(&c.id().unwrap()).unwrap();
        assert_eq!((s.mode.as_str(), s.inbound.as_str()), ("deny", "boat-only"));
        assert!(s.files.contains_key(image::VERSION_FILE), "it reached the internet for bootstrap.sh only");
        let on = c.with_settings(Settings { on: true, ..Settings::default() });
        on.run("ls", secs(5)).unwrap();
        assert_eq!(fake.sandbox(&c.id().unwrap()).unwrap().mode, "open", "new settings change it on the next call");
    }

    /// A stand-in for a program someone follows, `view` on the path of the commands the fake
    /// really runs from now on, in a home folder of its own under the folder returned. It
    /// greets, sends bytes that aren't text and a message longer than one piece of the
    /// stream, then answers each line it reads and writes it down in `said`.
    fn followed(fake: &FakeBoat, name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("rivet-computer-boat-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("bin")).unwrap();
        std::fs::create_dir_all(dir.join("home")).unwrap();
        let script = r#"#!/bin/sh
say() { if [ "$RIVET_COMPUTER_PIPE" = base64 ]; then base64 -w0; echo; else cat; fi; }
echo "began $$" >> "$HOME/said"
printf 'hello\n' | say
printf '\377\000\001bytes' | say
head -c 5000 /dev/zero | tr '\000' x | say
while IFS= read -r line; do
  echo "$line" >> "$HOME/said"
  printf 'heard %s\n' "$line" | say
done
"#;
        crate::fake::program(&dir.join("bin/view"), script);
        let d = dir.clone();
        fake.running(move |command, env| {
            if !command.contains("/pipes/") {
                return None;
            }
            let mut c = Command::new("sh");
            c.arg("-c").arg(command).envs(env.iter().map(|(k, v)| (k, v))).env("HOME", d.join("home")).env("PATH", format!("{}:{}", d.join("bin").display(), std::env::var("PATH").unwrap_or_default()));
            Some(c)
        });
        dir
    }

    fn take(out: &mut dyn Read, n: usize) -> Vec<u8> {
        let mut b = vec![0; n];
        out.read_exact(&mut b).unwrap();
        b
    }

    /// The stand-in's greeting, read to its end.
    fn greeted(out: &mut dyn Read) {
        assert_eq!(take(out, 6), b"hello\n");
        assert_eq!(take(out, 8), b"\xff\x00\x01bytes", "bytes that aren't text cross a stream that carries only text");
        assert_eq!(take(out, 5000), vec![b'x'; 5000], "a message cut into pieces on the way is put together again");
    }

    /// The process id the program left beside its pipe.
    fn pid(dir: &std::path::Path) -> String {
        let pipes = dir.join("home/.cache/rivet-computer/pipes");
        let one = std::fs::read_dir(&pipes).unwrap().flatten().next().expect("the program's folder").path();
        std::fs::read_to_string(one.join("pid")).unwrap().trim().to_string()
    }

    fn alive(pid: &str) -> bool {
        Command::new("kill").args(["-0", pid]).stderr(Stdio::null()).status().is_ok_and(|s| s.success())
    }

    fn until(mut what: impl FnMut() -> bool) -> bool {
        for _ in 0..200 {
            if what() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        false
    }

    fn streams(fake: &FakeBoat) -> usize {
        fake.requests().iter().filter(|r| r.starts_with("POST") && r.ends_with("/commands")).count()
    }

    #[test]
    fn a_followed_program_crosses_boats_command_call_both_ways_and_ends_when_its_closed() {
        let fake = FakeBoat::start(KEY);
        let b = boat(&fake);
        let id = b.create(&spec("i1.ada", Image::Plain)).unwrap().id;
        let dir = followed(&fake, "pipe");
        let before = streams(&fake);
        let Piped { mut input, mut output, stop } = b.pipe(&id, &["view"], &[("WHO".to_string(), "ada".to_string())]).unwrap();
        greeted(&mut output);
        assert_eq!(streams(&fake), before + 1, "one command carries everything the program writes");
        writeln!(input, "one").unwrap();
        writeln!(input, "two \"quoted\" $HOME").unwrap();
        input.flush().unwrap();
        assert_eq!(take(&mut output, 35), b"heard one\nheard two \"quoted\" $HOME\n", "lines reach the program as they were written");
        let said = std::fs::read_to_string(dir.join("home/said")).unwrap();
        assert!(said.ends_with("one\ntwo \"quoted\" $HOME\n"), "{said}");
        let program = pid(&dir);
        assert!(alive(&program));
        let mode = std::fs::metadata(dir.join("home/.cache/rivet-computer/pipes")).unwrap();
        assert!(mode.is_dir());
        drop(input);
        drop(stop);
        assert!(until(|| !alive(&program)), "closing it ends the program in the computer");
        assert_eq!(std::fs::read_dir(dir.join("home/.cache/rivet-computer/pipes")).unwrap().count(), 0, "and removes its pipe");
        assert_eq!(output.read(&mut [0; 16]).unwrap(), 0, "its reader sees the end");
        assert_eq!(fake.sandbox(&id).unwrap().inbound, "boat-only", "the computer stays closed to incoming connections");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_followed_program_that_writes_a_line_without_end_is_stopped_and_never_held_whole() {
        let fake = FakeBoat::start(KEY);
        let b = boat(&fake);
        let id = b.create(&spec("i1.ada", Image::Plain)).unwrap().id;
        let dir = std::env::temp_dir().join(format!("rivet-computer-boat-endless-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("bin")).unwrap();
        std::fs::create_dir_all(dir.join("home")).unwrap();
        crate::fake::program(&dir.join("bin/view"), "#!/bin/sh\nprintf 'hello\\n' | base64 -w0; echo\nexec tr '\\000' x < /dev/zero\n");
        let d = dir.clone();
        fake.running(move |command, env| {
            let mut c = Command::new("sh");
            c.arg("-c").arg(command).envs(env.iter().map(|(k, v)| (k, v))).env("HOME", d.join("home")).env("PATH", format!("{}:{}", d.join("bin").display(), std::env::var("PATH").unwrap_or_default()));
            command.contains("/pipes/").then_some(c)
        });
        let Piped { input, mut output, stop } = b.pipe(&id, &["view"], &[]).unwrap();
        assert_eq!(take(&mut output, 6), b"hello\n");
        let program = pid(&dir);
        let mut rest = Vec::new();
        output.read_to_end(&mut rest).unwrap();
        assert!(rest.is_empty(), "nothing of the endless line is passed on");
        assert!(until(|| !alive(&program)), "and the program is stopped");
        drop((input, stop));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_followed_program_is_started_again_when_boat_ends_its_command() {
        let fake = FakeBoat::start(KEY);
        let b = boat(&fake).stream_limit(1);
        let id = b.create(&spec("i1.ada", Image::Plain)).unwrap().id;
        let dir = followed(&fake, "again");
        let Piped { mut input, mut output, stop } = b.pipe(&id, &["view"], &[]).unwrap();
        // A second is short on a busy machine, so a greeting may be cut off by the limit: only
        // its first line is waited for.
        let hello = |output: &mut dyn Read| {
            let mut read = Vec::new();
            while !read.ends_with(b"hello\n") {
                read.extend(take(output, 1));
            }
        };
        hello(&mut output);
        let first = pid(&dir);
        hello(&mut output);
        assert!(until(|| !alive(&first)), "Boat ended the first at its time limit");
        assert_ne!(pid(&dir), first, "and the program was started again");
        assert!(fake.requests().contains(&format!("PATCH /sandboxes/{id}")), "being followed moves Boat's own auto-stop back");
        writeln!(input, "still here").unwrap();
        input.flush().unwrap();
        let mut heard = Vec::new();
        while !heard.ends_with(b"heard still here\n") {
            heard.extend(take(&mut output, 1));
            // A line the program had read when Boat ended it went with it, so the next is told.
            if heard.ends_with(b"hello\n") {
                writeln!(input, "still here").unwrap();
                input.flush().unwrap();
            }
        }
        drop(input);
        drop(stop);
        assert!(until(|| !alive(&pid_or(&dir, &first))), "closed, nothing is left running");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The program's process id while its folder is there, else `gone`, a process known to
    /// have ended.
    fn pid_or(dir: &std::path::Path, gone: &str) -> String {
        std::fs::read_dir(dir.join("home/.cache/rivet-computer/pipes")).ok().and_then(|mut d| d.next()).and_then(|e| e.ok()).and_then(|e| std::fs::read_to_string(e.path().join("pid")).ok()).map_or(gone.to_string(), |p| p.trim().to_string())
    }

    #[test]
    fn a_stream_that_breaks_off_ends_the_program_it_left_running() {
        let fake = FakeBoat::start(KEY);
        let b = boat(&fake);
        let id = b.create(&spec("i1.ada", Image::Plain)).unwrap().id;
        let dir = followed(&fake, "dropped");
        let Piped { mut input, mut output, stop: _stop } = b.pipe(&id, &["view"], &[]).unwrap();
        greeted(&mut output);
        let program = pid(&dir);
        fake.drop_streams();
        assert_eq!(output.read(&mut [0; 16]).unwrap(), 0, "the reader sees the end");
        assert!(until(|| !alive(&program)), "the program Boat may have left running is stopped");
        assert!(until(|| writeln!(input, "anyone").is_err()), "and writing to it fails");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_computer_stopped_under_a_followed_program_ends_it_and_nothing_wakes_it() {
        let fake = FakeBoat::start(KEY);
        let b = boat(&fake);
        let id = b.create(&spec("i1.ada", Image::Plain)).unwrap().id;
        let dir = followed(&fake, "stopped");
        let Piped { mut input, mut output, stop } = b.pipe(&id, &["view"], &[]).unwrap();
        greeted(&mut output);
        let program = pid(&dir);
        b.stop(&id).unwrap();
        assert_eq!(output.read(&mut [0; 16]).unwrap(), 0, "the reader sees the end");
        assert!(until(|| !alive(&program)));
        assert!(until(|| writeln!(input, "anyone").is_err()), "writing to it fails");
        drop(stop);
        assert_eq!(b.pipe(&id, &["view"], &[]).err(), Some(STOPPED.to_string()), "a stopped computer isn't started to be followed");
        let s = fake.sandbox(&id).unwrap();
        assert_eq!(s.starts, 1, "nothing woke it: {:?}", fake.requests());
        assert!(!fake.requests().iter().any(|r| r.ends_with("/resume")));
        assert_ne!(b.status(&id), State::Awake);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_followed_program_boat_refuses_says_why() {
        let fake = FakeBoat::start(KEY);
        let b = boat(&fake);
        let id = b.create(&spec("i1.ada", Image::Plain)).unwrap().id;
        let dir = followed(&fake, "refused");
        fake.fail_next("POST", "/commands", 403, "api_key_action_forbidden");
        assert_eq!(b.pipe(&id, &["view"], &[]).err().unwrap(), "This server's Boat key isn't allowed to do that. The owner can make a key with the actions Preferences lists, under Computers.");
        fake.fail_next("POST", "/commands", 409, "sandbox_starting");
        let Piped { mut output, input: _input, stop } = b.pipe(&id, &["view"], &[]).unwrap();
        greeted(&mut output);
        let a = head(&mut std::io::Cursor::new(&b"HTTP/1.1 100 Continue\r\n\r\nHTTP/1.1 200 OK\r\nContent-Type: application/x-ndjson\r\n\r\n{\"type\":\"started\"}\n"[..]));
        assert_eq!((a.status, a.header("content-type")), (200, Some("application/x-ndjson")));
        drop(stop);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_answer_from_curl_is_read_after_a_continue() {
        let a = parse("HTTP/1.1 100 Continue\r\n\r\nHTTP/1.1 429 Too Many\r\nRetry-After: 30\r\n\r\n{\"ok\":false,\"code\":\"rate_limited\"}");
        assert_eq!((a.status, a.code(), a.retry_after()), (429, "rate_limited", Some(30)));
    }
}
