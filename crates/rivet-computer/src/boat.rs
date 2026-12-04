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
//! while it's used), as a backstop for a server that stopped: Rivet Cloud stops idle ones itself.
//! A stopped computer's disk is kept by Boat for at least 14 days; one that Boat removed
//! answers a resume with `409 snapshot_data_expired`, and is then made again from scratch.
//!
//! Programs run as the user `rivet` in [HOME], which [Boat::create] makes, so a tool call sees
//! the same home folder as in a container.

use std::collections::{HashMap, HashSet};
use std::fmt::Debug;
use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use serde_json::{Map, Value, json};

use crate::image::{self, Image};
use crate::provider::{Made, Provider, Spec, Tagged};
use crate::{HOME, OUTPUT_LIMIT, Ran, State, last_line, tail};

/// Boat's API.
pub const API: &str = "https://boat.dev/api/v1";
/// The label naming the server that made a computer.
pub const SERVER_LABEL: &str = "rivet.server";
/// The label naming a computer's Rivet.
pub const RIVET_LABEL: &str = "rivet.rivet";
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
const UNREACHABLE: &str = "Rivet Cloud couldn't reach Boat";
/// Boat refused the key itself, as a sentence for whoever reads a Rivet's tool result.
pub const KEY_REFUSED: &str = "Boat didn't accept this server's key. The owner can replace it in Preferences, under Computers.";
/// The key's lifetime ran out.
pub const KEY_EXPIRED: &str = "This server's Boat key has expired. The owner can make a new one and replace it in Preferences, under Computers.";
const OPEN: &str = "Boat made a computer that's open to incoming connections, so Rivet Cloud removed it again. The owner can make a Boat key with the network.write action, as Preferences says under Computers.";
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

    pub fn size_name(&self) -> &str {
        &self.size
    }

    /// One request to Boat. Err is a sentence, when Boat couldn't be reached at all.
    fn call(&self, method: &str, path: &str, body: Option<&Value>, headers: &[(&str, String)], max: Duration) -> Result<Answer, String> {
        let mut cfg = format!("url = {}\nrequest = {}\nsilent\nshow-error\nmax-time = {}\ndump-header = \"-\"\n", quoted(&format!("{}{path}", self.base)), quoted(method), max.as_secs().max(5));
        cfg.push_str(&format!("header = {}\nheader = \"Accept: application/json\"\n", quoted(&format!("Authorization: Bearer {}", self.key))));
        for (k, v) in headers {
            cfg.push_str(&format!("header = {}\n", quoted(&format!("{k}: {v}"))));
        }
        if let Some(b) = body {
            cfg.push_str(&format!("header = \"Content-Type: application/json\"\ndata-binary = {}\n", quoted(&b.to_string())));
        }
        let mut child = Command::new("curl").args(["-K", "-"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|_| "Reaching Boat needs curl, which isn't installed on this server.".to_string())?;
        // The key is in this config, so a failed write is never put into the error.
        child.stdin.take().ok_or(UNREACHABLE)?.write_all(cfg.as_bytes()).map_err(|_| format!("{UNREACHABLE}. Try again in a few minutes."))?;
        let out = child.wait_with_output().map_err(|_| format!("{UNREACHABLE}. Try again in a few minutes."))?;
        if out.stdout.is_empty() {
            let why = String::from_utf8_lossy(&out.stderr);
            return Err(format!("{UNREACHABLE} ({}). Try again in a few minutes.", why.trim().trim_start_matches("curl: ")));
        }
        Ok(parse(&String::from_utf8_lossy(&out.stdout)))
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
        Ok(a.body.get("sandboxes").and_then(Value::as_array).and_then(|l| l.iter().find(|s| state_of(s) != State::None)).cloned())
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
            let message = a.body.get("message").or_else(|| a.body.pointer("/error/details/message")).and_then(Value::as_str).unwrap_or("");
            match (a.status, a.code()) {
                _ if a.ok() => break a,
                (409, "sandbox_starting") => {}
                (502, "sandbox_direct_failed") if message == "sandbox_restoring" => {}
                (502, "sandbox_direct_failed") => return Err(MAYBE_RAN.into()),
                (409, "machine_not_running" | "sandbox_not_ready") => return Err("The computer stopped before the command ran. Try again.".into()),
                _ => return Err(trouble(&a)),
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
        let mut out = Vec::new();
        let mut cursor = String::new();
        for _ in 0..50 {
            let a = self.get(&format!("/sandboxes?label={}&state={STATES}&limit=200{cursor}", enc(&format!("{SERVER_LABEL}={server}"))))?;
            if !a.ok() {
                return Err(trouble(&a));
            }
            for s in a.body.get("sandboxes").and_then(Value::as_array).into_iter().flatten() {
                let Some(rivet) = s.pointer(&format!("/labels/{RIVET_LABEL}")).and_then(Value::as_str) else { continue };
                let state = state_of(s);
                if state == State::None {
                    continue;
                }
                out.push(Tagged { id: text(s, "id"), rivet: rivet.to_string(), state, stopped_at: s.get("stoppedAt").and_then(Value::as_str).and_then(unix_of) });
            }
            match a.body.pointer("/pageInfo/nextCursor").and_then(Value::as_str) {
                Some(next) if a.body.pointer("/pageInfo/hasMore").and_then(Value::as_bool).unwrap_or(false) => cursor = format!("&cursor={}", enc(next)),
                _ => break,
            }
        }
        Ok(out)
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

pub(crate) fn base64(bytes: &[u8]) -> String {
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

pub(crate) fn unbase64(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let (mut n, mut bits) = (0u32, 0);
    for c in text.bytes().filter(|c| !c.is_ascii_whitespace() && *c != b'=') {
        n = n << 6 | B64.iter().position(|b| *b == c)? as u32;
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

    #[test]
    fn an_answer_from_curl_is_read_after_a_continue() {
        let a = parse("HTTP/1.1 100 Continue\r\n\r\nHTTP/1.1 429 Too Many\r\nRetry-After: 30\r\n\r\n{\"ok\":false,\"code\":\"rate_limited\"}");
        assert_eq!((a.status, a.code(), a.retry_after()), (429, "rate_limited", Some(30)));
    }
}
