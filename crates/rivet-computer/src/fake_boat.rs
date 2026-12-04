//! A fake Boat, for tests: an HTTP server on this machine that answers Boat's API the way its
//! documentation (docs.boat.dev, December 2026) says Boat does, so [crate::boat::Boat] is tested
//! over real HTTP and curl without an account, a key or a bill.
//!
//! It keeps its computers in memory with their labels, states, network and files, replays a
//! create sent again with the same `Idempotency-Key` and body, filters lists by label and state,
//! answers a resume of a computer whose disk was removed with `409 snapshot_data_expired`, a
//! start past its limit with `429 rate_limited` and the rate-limit headers, and any request it
//! was told to fail with that status (`402`, `503` with `retryAfterSeconds`, ...). Programs don't
//! really run: it reads and writes files for `cat` and the writes [crate::Provider::write_file]
//! sends, runs bootstrap.sh by writing the version file, and answers anything else with its
//! arguments, as [crate::fake::Fake] does.
//!
//! The one exception is [FakeBoat::running]: a test can have chosen commands really run on this
//! machine, which is how a program someone follows live is checked. Such a command sent with
//! `stream: true` is answered as Boat's reference says (`POST /sandboxes/{id}/commands`): an
//! `application/x-ndjson` body, one line of JSON for each message, `started` first, a `stdout`
//! line with its `data` as text for each piece of output as it's written, and last `exit` with
//! `exitCode` and `timedOut`; the command is ended at its `timeoutSeconds`, and its `stdin` is
//! the text it reads. The reference doesn't say what a stream does when its computer stops or
//! the reader goes away, so the fake takes the harder case each time: a stopped computer's
//! stream closes with no last line, and a reader that goes leaves the command running.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex, MutexGuard, mpsc};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::HOME;
use crate::boat::{base64, iso_of, unbase64};
use crate::image::{VERSION, VERSION_FILE};

/// One computer the fake holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sandbox {
    pub id: String,
    pub state: String,
    pub labels: BTreeMap<String, String>,
    pub size: String,
    pub ttl: Option<u64>,
    /// Outgoing: open or deny. Incoming: open or boat-only.
    pub mode: String,
    pub inbound: String,
    pub no_env: bool,
    /// False when it was made with monitoring off: Boat keeps no command history for it.
    pub monitoring: bool,
    pub stopped_at: Option<i64>,
    /// Boat removed its disk.
    pub expired: bool,
    /// Starts so far, its create included.
    pub starts: u32,
    pub users: BTreeSet<String>,
    pub files: BTreeMap<String, Vec<u8>>,
    /// Looks left before a starting computer is ready, or a stopping one stopped.
    polls: u32,
}

/// Chooses the commands that really run: given a command and its variables, the process to
/// start for it, or None for the fake's own answer.
type Runs = Arc<dyn Fn(&str, &[(String, String)]) -> Option<Command> + Send + Sync>;

#[derive(Default)]
struct World {
    key: String,
    sandboxes: BTreeMap<String, Sandbox>,
    made: u32,
    /// Each Idempotency-Key's body and the computer it made.
    idem: HashMap<String, (String, String)>,
    requests: Vec<String>,
    /// Requests to fail once: method, a piece of the path, status and code.
    fail: Vec<(String, String, u16, String)>,
    version: Option<String>,
    polls: u32,
    no_network_write: bool,
    /// A fork comes out with monitoring on whatever was asked.
    forks_keep_history: bool,
    start_limit: Option<u32>,
    starts: u32,
    lose_create: bool,
    deleted: HashSet<String>,
    runs: Option<Runs>,
    /// Processes chosen to really run, until the connection that asked starts them.
    chosen: HashMap<u64, Command>,
    tickets: u64,
    /// How many times every open stream was dropped.
    drops: u64,
}

/// A fake Boat at [FakeBoat::url], taking only [FakeBoat::key]. It runs until the process ends.
pub struct FakeBoat {
    pub url: String,
    pub key: String,
    world: Arc<Mutex<World>>,
}

fn lock(w: &Mutex<World>) -> MutexGuard<'_, World> {
    w.lock().unwrap_or_else(|e| e.into_inner())
}

fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

impl FakeBoat {
    /// A fake Boat on a free port of 127.0.0.1, taking only `key`.
    pub fn start(key: &str) -> FakeBoat {
        FakeBoat::on("127.0.0.1:0", key)
    }

    /// A fake Boat on `address`, such as 127.0.0.1:7790.
    pub fn on(address: &str, key: &str) -> FakeBoat {
        let listener = TcpListener::bind(address).expect("a port for the fake Boat");
        let url = format!("http://{}/api/v1", listener.local_addr().expect("its address"));
        let world = Arc::new(Mutex::new(World { key: key.to_string(), polls: 1, ..World::default() }));
        let w = world.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let w = w.clone();
                std::thread::spawn(move || serve(stream, &w));
            }
        });
        FakeBoat { url, key: key.to_string(), world }
    }

    /// Every request so far, oldest first: "POST /sandboxes", "GET /sandboxes/bx_00000001".
    pub fn requests(&self) -> Vec<String> {
        lock(&self.world).requests.clone()
    }

    pub fn sandboxes(&self) -> Vec<Sandbox> {
        lock(&self.world).sandboxes.values().cloned().collect()
    }

    pub fn sandbox(&self, id: &str) -> Option<Sandbox> {
        lock(&self.world).sandboxes.get(id).cloned()
    }

    /// The next request whose method is `method` and whose path holds `path` is answered with
    /// `status` and Boat's error `code`, having done nothing.
    pub fn fail_next(&self, method: &str, path: &str, status: u16, code: &str) {
        lock(&self.world).fail.push((method.into(), path.into(), status, code.into()));
    }

    /// Boat's retention removed this computer's disk.
    pub fn expire(&self, id: &str) {
        if let Some(s) = lock(&self.world).sandboxes.get_mut(id) {
            s.expired = true;
        }
    }

    /// Forks come out with monitoring on, as if Boat didn't take the request's word.
    pub fn forks_keep_history(&self) {
        lock(&self.world).forks_keep_history = true;
    }

    /// The computer was made before monitoring was turned off: Boat keeps its command history.
    pub fn made_with_monitoring(&self, id: &str) {
        if let Some(s) = lock(&self.world).sandboxes.get_mut(id) {
            s.monitoring = true;
        }
    }

    /// The computer stopped this many days ago.
    pub fn stopped_days_ago(&self, id: &str, days: i64) {
        if let Some(s) = lock(&self.world).sandboxes.get_mut(id) {
            s.state = "archived".into();
            s.stopped_at = Some(now() - days * 86_400);
        }
    }

    /// The key lacks the network.write action, so naming a network policy is refused.
    pub fn without_network_write(&self) {
        lock(&self.world).no_network_write = true;
    }

    /// Only `n` more starts are allowed before 429 rate_limited.
    pub fn limit_starts(&self, n: u32) {
        let mut w = lock(&self.world);
        w.start_limit = Some(n);
        w.starts = 0;
    }

    /// The next create makes its computer, and its answer never arrives.
    pub fn lose_next_create(&self) {
        lock(&self.world).lose_create = true;
    }

    /// The version bootstrap.sh installs from now on.
    pub fn image_version(&self, v: &str) {
        lock(&self.world).version = Some(v.to_string());
    }

    /// From now on a command for which `runs` gives a process really runs on this machine, as
    /// that process, and is answered as Boat answers a command: at once, or as a stream.
    pub fn running(&self, runs: impl Fn(&str, &[(String, String)]) -> Option<Command> + Send + Sync + 'static) {
        lock(&self.world).runs = Some(Arc::new(runs));
    }

    /// Every open stream breaks off with no last line, and its command keeps running.
    pub fn drop_streams(&self) {
        lock(&self.world).drops += 1;
    }

    /// How many looks a starting or stopping computer takes to settle.
    pub fn polls(&self, n: u32) {
        lock(&self.world).polls = n;
    }
}

/// Reads one request and answers it. Each connection carries one, as curl sends them here.
fn serve(stream: TcpStream, world: &Mutex<World>) {
    let Ok(mut out) = stream.try_clone() else { return };
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    if reader.read_line(&mut line).is_err() {
        return;
    }
    let mut parts = line.split_whitespace();
    let (method, target) = (parts.next().unwrap_or("").to_string(), parts.next().unwrap_or("").to_string());
    let mut headers = HashMap::new();
    loop {
        let mut h = String::new();
        if reader.read_line(&mut h).is_err() || h.trim().is_empty() {
            break;
        }
        if let Some((k, v)) = h.split_once(':') {
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }
    if headers.get("expect").is_some_and(|v| v.eq_ignore_ascii_case("100-continue")) {
        let _ = out.write_all(b"HTTP/1.1 100 Continue\r\n\r\n");
    }
    let length: usize = headers.get("content-length").and_then(|v| v.parse().ok()).unwrap_or(0);
    let mut body = vec![0; length];
    if reader.read_exact(&mut body).is_err() {
        return;
    }
    let body = String::from_utf8_lossy(&body).to_string();
    let Some((status, extra, answer)) = handle(world, &method, &target, &headers, &body) else { return };
    // No status: the command was chosen to really run, which this connection now does.
    if status == 0 {
        let chosen = lock(world).chosen.remove(&answer["ticket"].as_u64().unwrap_or(0));
        if let Some(command) = chosen {
            really(out, world, command, &answer);
        }
        return;
    }
    send(&mut out, status, &extra, &answer);
}

fn send(out: &mut TcpStream, status: u16, extra: &[(String, String)], answer: &Value) {
    let text = answer.to_string();
    let mut head = format!("HTTP/1.1 {status} {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\nRateLimit-Policy: \"ip\";q=10000;w=60\r\nRateLimit: \"ip\";r=9999;t=60\r\n", if status < 400 { "OK" } else { "Error" }, text.len());
    for (k, v) in extra {
        head.push_str(&format!("{k}: {v}\r\n"));
    }
    let _ = out.write_all(format!("{head}\r\n{text}").as_bytes());
}

/// Runs a chosen command on this machine and answers as Boat does: with one answer when it has
/// ended, or with `stream: true` a line for each piece of its output as it comes.
fn really(mut out: TcpStream, world: &Mutex<World>, mut command: Command, how: &Value) {
    let stream = how["stream"].as_bool().unwrap_or(false);
    let limit = Duration::from_secs(how["timeoutSeconds"].as_u64().unwrap_or(30));
    let id = how["sandbox"].as_str().unwrap_or("").to_string();
    let input = how["stdin"].as_str().map(str::to_string);
    command.stdin(if input.is_some() { Stdio::piped() } else { Stdio::null() }).stdout(Stdio::piped()).stderr(Stdio::null());
    let Ok(mut child) = command.spawn() else {
        return send(&mut out, 502, &[], &error(502, "sandbox_direct_failed", "The command couldn't start."));
    };
    if let (Some(mut stdin), Some(text)) = (child.stdin.take(), input) {
        std::thread::spawn(move || {
            let _ = stdin.write_all(text.as_bytes());
        });
    }
    let (tx, rx) = mpsc::channel::<Vec<u8>>();
    let mut stdout = child.stdout.take().expect("piped");
    std::thread::spawn(move || {
        let mut buf = vec![0; 65536];
        while let Ok(n) = stdout.read(&mut buf) {
            if n == 0 {
                break;
            }
            let _ = tx.send(buf[..n].to_vec());
        }
    });
    // A command left running is still waited for, so it's gone once something stops it.
    let leave = |mut child: Child| {
        std::thread::spawn(move || {
            let _ = child.wait();
        });
    };
    if stream {
        let _ = out.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: application/x-ndjson\r\nConnection: close\r\nRateLimit-Policy: \"ip\";q=10000;w=60\r\nRateLimit: \"ip\";r=9999;t=60\r\n\r\n");
        let _ = writeln!(out, "{}", json!({ "type": "started", "commandId": "cmd_1" }));
    }
    let (began, drops) = (Instant::now(), lock(world).drops);
    let mut all = Vec::new();
    let timed_out = loop {
        match rx.recv_timeout(Duration::from_millis(20)) {
            // In pieces smaller than a line of the program's, as a stream is free to cut them.
            Ok(chunk) if stream => {
                for piece in chunk.chunks(700) {
                    if writeln!(out, "{}", json!({ "type": "stdout", "data": String::from_utf8_lossy(piece) })).is_err() {
                        return leave(child);
                    }
                }
            }
            Ok(chunk) => all.extend(chunk),
            Err(mpsc::RecvTimeoutError::Disconnected) => break false,
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
        if began.elapsed() >= limit {
            break true;
        }
        let w = lock(world);
        if stream && w.drops != drops {
            return leave(child);
        }
        if !w.sandboxes.get(&id).is_some_and(|s| matches!(s.state.as_str(), "ready" | "idle" | "running")) {
            // The machine is gone, and what ran on it with it.
            let _ = child.kill();
            let _ = child.wait();
            return;
        }
    };
    if timed_out {
        let _ = child.kill();
    }
    let code = child.wait().ok().and_then(|s| s.code()).filter(|_| !timed_out);
    if stream {
        let _ = writeln!(out, "{}", json!({ "type": "exit", "commandId": "cmd_1", "exitCode": code, "success": code == Some(0), "timedOut": timed_out }));
    } else {
        let answer =
            json!({ "ok": true, "type": "command.finished", "success": code == Some(0), "commandId": "cmd_1", "exitCode": code, "signal": null, "oomKilled": false, "stdout": String::from_utf8_lossy(&all), "stderr": "", "stdoutTruncated": false, "stderrTruncated": false, "timedOut": timed_out });
        send(&mut out, 200, &[], &answer);
    }
}

fn error(status: u16, code: &str, message: &str) -> Value {
    json!({ "ok": false, "type": "sandbox.error", "status": status, "code": code, "message": message, "error": { "code": code, "message": message, "status": status, "details": {} }, "requestId": "req_fake" })
}

type Reply = Option<(u16, Vec<(String, String)>, Value)>;

fn reply(status: u16, v: Value) -> Reply {
    Some((status, Vec::new(), v))
}

fn decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'%' if i + 2 < b.len() => {
                out.push(u8::from_str_radix(&s[i + 1..i + 3], 16).unwrap_or(b'?'));
                i += 3;
            }
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).to_string()
}

fn sandbox_json(s: &Sandbox) -> Value {
    json!({
        "id": s.id,
        "name": format!("sandbox-{}", s.id),
        "state": s.state,
        "error": null,
        "dataExpiredAt": if s.expired { json!(iso_of(now())) } else { Value::Null },
        "stoppedAt": s.stopped_at.map(iso_of),
        "labels": s.labels,
        "health": "ok",
        "type": s.size,
        "ttlSeconds": s.ttl,
        "network": { "mode": s.mode, "allow": [], "status": "enforced", "inbound": s.inbound, "source": "sandbox" },
        "desktopUrl": null,
        "monitoring": s.monitoring,
    })
}

/// A start, counted against the limit when there is one.
fn start_allowed(w: &mut World) -> Reply {
    if let Some(limit) = w.start_limit {
        if w.starts >= limit {
            let mut body = error(429, "rate_limited", "Start limit reached.");
            body["window"] = json!("minute");
            body["limit"] = json!(limit);
            body["retryAfterSeconds"] = json!(30);
            let headers = vec![("Retry-After".into(), "30".into()), ("RateLimit-Policy".into(), format!("\"starts-minute\";q={limit};w=60")), ("RateLimit".into(), "\"starts-minute\";r=0;t=30".into())];
            return Some((429, headers, body));
        }
        w.starts += 1;
    }
    None
}

fn handle(world: &Mutex<World>, method: &str, target: &str, headers: &HashMap<String, String>, body: &str) -> Reply {
    let mut w = lock(world);
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    let path = path.strip_prefix("/api/v1").unwrap_or(path).to_string();
    w.requests.push(format!("{method} {path}"));
    if headers.get("authorization").map(String::as_str) != Some(&format!("Bearer {}", w.key)) {
        return reply(401, error(401, "unauthorized", "Send a valid bearer token."));
    }
    if let Some(i) = w.fail.iter().position(|(m, p, _, _)| m == method && path.contains(p.as_str())) {
        let (_, _, status, code) = w.fail.remove(i);
        let mut body = error(status, &code, "Told to fail.");
        let mut extra = Vec::new();
        if status == 503 {
            body["retryAfterSeconds"] = json!(1);
        }
        if status == 429 {
            body["retryAfterSeconds"] = json!(20);
            extra.push(("Retry-After".to_string(), "20".to_string()));
        }
        if status == 402 {
            body["error"]["details"] = json!({ "billingUrl": "https://boat.dev/dashboard?tab=billing" });
        }
        return Some((status, extra, body));
    }
    let query: Vec<(String, String)> = query.split('&').filter(|p| !p.is_empty()).map(|p| p.split_once('=').map_or((decode(p), String::new()), |(k, v)| (decode(k), decode(v)))).collect();
    let body: Value = serde_json::from_str(body).unwrap_or(Value::Null);
    let parts: Vec<&str> = path.trim_start_matches('/').split('/').collect();
    match (method, parts.as_slice()) {
        ("GET", ["sandboxes"]) => {
            for (k, _) in &query {
                if !["label", "state", "limit", "cursor", "sort", "name", "namePrefix"].contains(&k.as_str()) {
                    return reply(400, error(400, "invalid_query", "Unknown query parameter."));
                }
            }
            let labels: Vec<(String, String)> = query.iter().filter(|(k, _)| k == "label").filter_map(|(_, v)| v.split_once('=')).map(|(a, b)| (a.to_string(), b.to_string())).collect();
            let states: Option<Vec<String>> = query.iter().find(|(k, _)| k == "state").map(|(_, v)| v.split(',').map(str::to_string).collect());
            let limit: usize = query.iter().find(|(k, _)| k == "limit").and_then(|(_, v)| v.parse().ok()).unwrap_or(100);
            let from: usize = query.iter().find(|(k, _)| k == "cursor").and_then(|(_, v)| v.parse().ok()).unwrap_or(0);
            let all: Vec<Value> = w.sandboxes.values().rev().filter(|s| labels.iter().all(|(k, v)| s.labels.get(k) == Some(v))).filter(|s| states.as_ref().is_none_or(|st| st.contains(&s.state))).map(sandbox_json).collect();
            let page: Vec<Value> = all.iter().skip(from).take(limit).cloned().collect();
            let more = from + page.len() < all.len();
            reply(200, json!({ "ok": true, "type": "sandbox.list", "sandboxes": page, "pageInfo": { "nextCursor": if more { json!((from + page.len()).to_string()) } else { Value::Null }, "hasMore": more, "limit": limit } }))
        }
        ("POST", ["sandboxes"]) => {
            let idem = headers.get("idempotency-key").cloned();
            let text = body.to_string();
            if let Some(key) = &idem
                && let Some((was, id)) = w.idem.get(key).cloned()
            {
                if was != text {
                    return reply(409, error(409, "idempotency_key_reused", "Same key, different body."));
                }
                let s = w.sandboxes.get(&id).map(sandbox_json).unwrap_or(Value::Null);
                return reply(202, json!({ "ok": true, "type": "sandbox.created", "status": "provisioning", "sandbox": s }));
            }
            if body.get("network").is_some() && w.no_network_write {
                return reply(403, error(403, "api_key_action_forbidden", "The key lacks network.write."));
            }
            let labels: BTreeMap<String, String> = body.get("labels").and_then(Value::as_object).map(|m| m.iter().map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").to_string())).collect()).unwrap_or_default();
            if labels.len() > 20 {
                return reply(400, error(400, "invalid_labels", "At most 20 labels."));
            }
            if let Some(r) = start_allowed(&mut w) {
                return Some(r);
            }
            w.made += 1;
            let id = format!("bx_{:08}", w.made);
            let polls = w.polls;
            let s = Sandbox {
                id: id.clone(),
                state: "provisioning".into(),
                labels,
                size: body.get("type").and_then(Value::as_str).unwrap_or("default").into(),
                ttl: match body.get("ttlSeconds") {
                    Some(Value::Null) => None,
                    Some(v) => v.as_u64(),
                    None => Some(3600),
                },
                mode: body.pointer("/network/mode").and_then(Value::as_str).unwrap_or("open").into(),
                inbound: body.pointer("/network/inbound").and_then(Value::as_str).unwrap_or("open").into(),
                no_env: body.get("noEnv").and_then(Value::as_bool).unwrap_or(false),
                monitoring: body.get("monitoring").and_then(Value::as_bool).unwrap_or(true),
                stopped_at: None,
                expired: false,
                starts: 1,
                users: BTreeSet::new(),
                files: BTreeMap::new(),
                polls,
            };
            let answer = sandbox_json(&s);
            w.sandboxes.insert(id.clone(), s);
            if let Some(key) = idem {
                w.idem.insert(key, (text, id));
            }
            if std::mem::take(&mut w.lose_create) {
                return None;
            }
            reply(202, json!({ "ok": true, "type": "sandbox.created", "status": "provisioning", "ttlSeconds": answer["ttlSeconds"], "sandbox": answer }))
        }
        (_, ["sandboxes", id, rest @ ..]) => {
            let id = id.to_string();
            if !w.sandboxes.contains_key(&id) {
                return reply(404, error(404, "not_found", "No such sandbox."));
            }
            sandbox_call(&mut w, method, &id, rest, headers, &body)
        }
        _ => reply(404, error(404, "not_found", "No such route.")),
    }
}

fn sandbox_call(w: &mut World, method: &str, id: &str, rest: &[&str], headers: &HashMap<String, String>, body: &Value) -> Reply {
    let version = w.version.clone().unwrap_or_else(|| VERSION.to_string());
    let polls = w.polls;
    // Time passes with each request: a starting computer gets ready, a stopping one stops.
    let s = w.sandboxes.get_mut(id).expect("checked");
    if s.polls > 0 {
        s.polls -= 1;
    } else if s.state == "provisioning" {
        s.state = "ready".into();
    } else if s.state == "archiving" {
        s.state = "archived".into();
    }
    match (method, rest) {
        ("GET", []) => {
            let s = w.sandboxes.get_mut(id).expect("checked");
            reply(200, json!({ "ok": true, "type": "sandbox", "sandbox": sandbox_json(s) }))
        }
        ("PATCH", []) => {
            let s = w.sandboxes.get_mut(id).expect("checked");
            if let Some(t) = body.get("ttlSeconds") {
                s.ttl = t.as_u64();
            }
            // "Replaces all labels of the sandbox."
            if let Some(l) = body.get("labels") {
                s.labels = l.as_object().map(|m| m.iter().map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").to_string())).collect()).unwrap_or_default();
            }
            reply(200, json!({ "ok": true, "type": "sandbox", "sandbox": sandbox_json(s) }))
        }
        // A new computer from this one's disk, as the reference's fork says: the labels are the
        // request's ("The fork never takes the source's labels"), monitoring and the network
        // are the source's unless the request names them, a fork of a no-env computer is
        // no-env, it stops itself after an hour unless told otherwise, and it's a start.
        ("POST", ["fork"]) => {
            let from = w.sandboxes.get(id).expect("checked").clone();
            if from.expired {
                return reply(409, error(409, "snapshot_data_expired", "The snapshot data of this sandbox was deleted."));
            }
            let idem = headers.get("idempotency-key").cloned();
            let text = format!("fork {id} {body}");
            if let Some(key) = &idem
                && let Some((was, made)) = w.idem.get(key).cloned()
            {
                if was != text {
                    return reply(409, error(409, "idempotency_key_reused", "Same key, different body."));
                }
                let s = w.sandboxes.get(&made).map(sandbox_json).unwrap_or(Value::Null);
                return reply(202, json!({ "ok": true, "type": "sandbox.forking", "id": made, "status": "forking", "sandbox": s }));
            }
            if body.get("network").is_some() && w.no_network_write {
                return reply(403, error(403, "api_key_action_forbidden", "The key lacks network.write."));
            }
            if let Some(r) = start_allowed(w) {
                return Some(r);
            }
            w.made += 1;
            let made = format!("bx_{:08}", w.made);
            let s = Sandbox {
                id: made.clone(),
                state: "provisioning".into(),
                labels: body.get("labels").and_then(Value::as_object).map(|m| m.iter().map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").to_string())).collect()).unwrap_or_default(),
                size: body.get("type").and_then(Value::as_str).map_or(from.size.clone(), str::to_string),
                ttl: match body.get("ttlSeconds") {
                    Some(Value::Null) => None,
                    Some(v) => v.as_u64(),
                    None => Some(3600),
                },
                mode: body.pointer("/network/mode").and_then(Value::as_str).map_or(from.mode.clone(), str::to_string),
                inbound: body.pointer("/network/inbound").and_then(Value::as_str).map_or(from.inbound.clone(), str::to_string),
                no_env: from.no_env || body.get("noEnv").and_then(Value::as_bool).unwrap_or(false),
                monitoring: w.forks_keep_history || body.get("monitoring").and_then(Value::as_bool).unwrap_or(from.monitoring),
                stopped_at: None,
                expired: false,
                starts: 1,
                users: from.users.clone(),
                files: from.files.clone(),
                polls,
            };
            let mut s = s;
            // "Third-party credential files are removed from its disk" unless keepFiles says not.
            if body.get("noEnv").and_then(Value::as_bool).unwrap_or(false) && !body.get("keepFiles").and_then(Value::as_bool).unwrap_or(false) {
                s.files.retain(|path, _| ![".netrc", ".npmrc", ".aws/credentials"].iter().any(|f| path.ends_with(f)));
            }
            let answer = sandbox_json(&s);
            w.sandboxes.insert(made.clone(), s);
            if let Some(key) = idem {
                w.idem.insert(key, (text, made.clone()));
            }
            reply(202, json!({ "ok": true, "type": "sandbox.forking", "id": made, "status": "forking", "sandbox": answer }))
        }
        ("DELETE", []) => {
            if headers.get("x-ascii-confirm-delete").map(String::as_str) != Some(id) {
                return reply(409, error(409, "delete_confirmation_required", "The confirmation header must hold the sandbox id."));
            }
            w.sandboxes.remove(id);
            w.deleted.insert(id.to_string());
            reply(202, json!({ "ok": true, "type": "deletion.operation", "operation": { "id": "del_1", "kind": "sandbox", "targetId": id, "reason": "explicit", "status": "pending" } }))
        }
        ("POST", ["stop"]) => {
            let s = w.sandboxes.get_mut(id).expect("checked");
            match s.state.as_str() {
                "archived" => {}
                "archiving" => return reply(409, error(409, "sandbox_stopping", "Already stopping.")),
                _ => {
                    s.state = "archiving".into();
                    s.polls = polls;
                    s.stopped_at = Some(now());
                }
            }
            reply(202, json!({ "ok": true, "type": "sandbox.stopping", "id": id, "status": s.state }))
        }
        ("POST", ["resume"]) => {
            let s = w.sandboxes.get(id).expect("checked").clone();
            if s.expired {
                return reply(409, error(409, "snapshot_data_expired", "The snapshot data of this sandbox was deleted."));
            }
            if s.state == "archiving" {
                return reply(409, error(409, "sandbox_stopping", "The sandbox is stopping."));
            }
            if s.state != "archived" && s.state != "error" {
                return reply(202, json!({ "ok": true, "type": "sandbox.resuming", "id": id, "status": s.state }));
            }
            if let Some(r) = start_allowed(w) {
                return Some(r);
            }
            let s = w.sandboxes.get_mut(id).expect("checked");
            s.state = "provisioning".into();
            s.polls = polls;
            s.starts += 1;
            s.stopped_at = None;
            if let Some(t) = body.get("ttlSeconds") {
                s.ttl = t.as_u64();
            }
            reply(202, json!({ "ok": true, "type": "sandbox.resuming", "id": id, "status": "provisioning" }))
        }
        ("PUT", ["network"]) => {
            if w.no_network_write {
                return reply(403, error(403, "api_key_action_forbidden", "The key lacks network.write."));
            }
            let s = w.sandboxes.get_mut(id).expect("checked");
            if let Some(m) = body.get("mode").and_then(Value::as_str) {
                s.mode = m.into();
            }
            if let Some(i) = body.get("inbound").and_then(Value::as_str) {
                s.inbound = i.into();
            }
            reply(200, json!({ "ok": true, "type": "sandbox.network", "network": { "mode": s.mode, "inbound": s.inbound, "status": "enforced" } }))
        }
        ("POST", ["commands"]) => {
            {
                let s = w.sandboxes.get_mut(id).expect("checked");
                if s.state == "provisioning" {
                    s.state = "ready".into();
                    s.polls = 0;
                }
                if !matches!(s.state.as_str(), "ready" | "idle" | "running") {
                    return reply(409, error(409, "machine_not_running", "The sandbox has no machine."));
                }
            }
            if let Some(runs) = w.runs.clone() {
                let env: Vec<(String, String)> = body.get("env").and_then(Value::as_object).map(|m| m.iter().map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").to_string())).collect()).unwrap_or_default();
                if let Some(command) = runs(body.get("command").and_then(Value::as_str).unwrap_or(""), &env) {
                    w.tickets += 1;
                    let ticket = w.tickets;
                    w.chosen.insert(ticket, command);
                    let stream = body.get("stream").and_then(Value::as_bool).unwrap_or(false) && !body.get("detached").and_then(Value::as_bool).unwrap_or(false);
                    return reply(0, json!({ "ticket": ticket, "sandbox": id, "stream": stream, "timeoutSeconds": body.get("timeoutSeconds").and_then(Value::as_u64).unwrap_or(30), "stdin": body.get("stdin") }));
                }
            }
            let s = w.sandboxes.get_mut(id).expect("checked");
            let (code, stdout, stderr, timed_out) = run(s, body, &version);
            reply(200, json!({ "ok": true, "type": "command.finished", "success": code == Some(0), "commandId": "cmd_1", "exitCode": code, "signal": null, "oomKilled": false, "stdout": stdout, "stderr": stderr, "stdoutTruncated": false, "stderrTruncated": false, "timedOut": timed_out }))
        }
        _ => reply(404, error(404, "not_found", "No such route.")),
    }
}

/// The words of a command quoted the way [crate::boat] quotes them.
fn words(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let (mut quoted, mut any) = (false, false);
    for c in s.chars() {
        match c {
            '\'' => {
                quoted = !quoted;
                any = true;
            }
            ' ' if !quoted => {
                if any || !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
                any = false;
            }
            '\\' if !quoted => {}
            c => cur.push(c),
        }
    }
    if any || !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn full(path: &str) -> String {
    if path.starts_with('/') { path.to_string() } else { format!("{HOME}/{path}") }
}

/// What a command answers in the fake: its exit code, output, error and whether it timed out.
fn run(s: &mut Sandbox, body: &Value, version: &str) -> (Option<i32>, String, String, bool) {
    let command = body.get("command").and_then(Value::as_str).unwrap_or("");
    let user = body.get("user").and_then(Value::as_str).unwrap_or("boat");
    let stdin = body.get("stdin").and_then(Value::as_str).unwrap_or("");
    let env = body.get("env").cloned().unwrap_or(Value::Null);
    if user == "root" && command == "sh -s" && stdin.contains(VERSION_FILE) {
        if s.mode == "deny" {
            return (Some(1), String::new(), "Couldn't reach the registry.\n".into(), false);
        }
        s.files.insert(VERSION_FILE.into(), format!("{version}\n").into_bytes());
        return (Some(0), format!("This machine is a Rivet computer at version {version}.\n"), String::new(), false);
    }
    if user == "root" && command.contains("useradd") {
        s.users.insert("rivet".into());
        return (Some(0), String::new(), String::new(), false);
    }
    if let Some(who) = command.strip_prefix("id -u ") {
        let who = who.split(' ').next().unwrap_or("");
        return (if s.users.contains(who) { Some(0) } else { Some(1) }, String::new(), String::new(), false);
    }
    if user != "root" && !s.users.contains(user) {
        return (Some(1), String::new(), format!("unknown user {user}\n"), false);
    }
    let rest = command.strip_prefix(&format!("cd {HOME} && ")).unwrap_or(command);
    let (input, rest) = match rest.strip_prefix("base64 -d | ") {
        Some(r) => (unbase64(stdin), r),
        None => (None, rest),
    };
    let argv = words(rest);
    let a: Vec<&str> = argv.iter().map(String::as_str).collect();
    match a.as_slice() {
        ["cat", "--", path] => match s.files.get(&full(path)) {
            Some(b) => (Some(0), String::from_utf8_lossy(b).to_string(), String::new(), false),
            None => (Some(1), String::new(), format!("cat: {path}: No such file or directory\n"), false),
        },
        ["sh", "-c", script, "sh", path] if script.contains("cat > \"$1\"") => {
            s.files.insert(full(path), input.unwrap_or_default());
            (Some(0), String::new(), String::new(), false)
        }
        ["printenv", name] => match env.get(*name).and_then(Value::as_str) {
            Some(v) => (Some(0), format!("{v}\n"), String::new(), false),
            None => (Some(1), String::new(), String::new(), false),
        },
        ["sleep", n] if n.parse::<u64>().unwrap_or(0) > body.get("timeoutSeconds").and_then(Value::as_u64).unwrap_or(30) => (None, String::new(), String::new(), true),
        ["base64", path] => match s.files.get(&full(path)) {
            Some(b) => (Some(0), base64(b), String::new(), false),
            None => (Some(1), String::new(), String::new(), false),
        },
        _ => (Some(0), argv.join(" "), String::new(), false),
    }
}
