//! The other side: listing apps' tools and calling them, for a program that offers them on to
//! an assistant ([crate::hub] is one). Each app's tool server, `PROGRAM mcp`, is run once to
//! list its tools and once for each call, with the handshake and one message on its standard
//! input, and its answer read from what it printed. Where it runs is the caller's [Runner]:
//! [Local] runs it here, and a caller with apps somewhere else (a container, another machine)
//! brings its own.
//!
//! The tools come back named for their app (`notes_search`) with the app's name in front of
//! their description, whether the app named them so (as every app on this crate does) or is an
//! older one that gave its own names (`search`).

use std::io::{Read, Write};
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::said;

/// What a tool server printed, and how it ended.
#[derive(Clone, Debug, Default)]
pub struct Ran {
    /// Its exit status. None when it was stopped for taking too long.
    pub code: Option<i32>,
    /// Its standard output, then its standard error.
    pub output: String,
}

/// Runs a program with these arguments, this standard input and these extra environment
/// variables, stopping it after `limit`.
pub trait Runner {
    fn run(&self, argv: &[&str], input: &[u8], env: &[(String, String)], limit: Duration) -> Result<Ran, String>;
}

impl<F: Fn(&[&str], &[u8], &[(String, String)], Duration) -> Result<Ran, String>> Runner for F {
    fn run(&self, argv: &[&str], input: &[u8], env: &[(String, String)], limit: Duration) -> Result<Ran, String> {
        self(argv, input, env, limit)
    }
}

/// An app whose tools are offered on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Target<'a> {
    /// The front of its tools' names: `notes`.
    pub id: &'a str,
    /// Its program, a name on the PATH or a path: `rivet-notes`.
    pub program: &'a str,
    /// Its name: `Rivet Notes`.
    pub name: &'a str,
}

/// The app a full tool name is for, and the tool's own name in it (`search`).
pub fn find<'t, 'a>(targets: &'t [Target<'a>], name: &str) -> Option<(&'t Target<'a>, String)> {
    targets.iter().find_map(|t| {
        let own = name.strip_prefix(t.id)?.strip_prefix('_')?;
        (!own.is_empty()).then(|| (t, own.to_string()))
    })
}

/// The calling program, as it names itself to the apps' tool servers.
#[derive(Clone, Copy, Debug)]
pub struct Client<'a> {
    pub name: &'a str,
    pub version: &'a str,
}

/// What a tool server reads: the handshake from `client`, then `message` as id 2.
pub fn session(client: Client, message: &Value) -> String {
    let hello = json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": client.name, "version": client.version}}});
    format!("{hello}\n{}\n{message}\n", json!({"jsonrpc": "2.0", "method": "notifications/initialized"}))
}

/// The answer to the message with this id among what a tool server printed.
pub fn answer(output: &str, id: u64) -> Option<Value> {
    output.lines().filter_map(|l| serde_json::from_str::<Value>(l.trim()).ok()).find(|v| v.get("id").and_then(Value::as_u64) == Some(id))
}

/// An app's listed tools, named for it, with its name in front of each description. A tool
/// whose name an assistant couldn't be given is left out.
pub fn named(target: &Target, tools: Vec<Value>) -> Vec<Value> {
    let front = format!("{}_", target.id);
    tools
        .into_iter()
        .filter_map(|mut t| {
            let own = t.get("name")?.as_str()?;
            let name = if own.starts_with(&front) { own.to_string() } else { format!("{front}{own}") };
            if !crate::valid_name(&name) {
                return None;
            }
            t["name"] = name.into();
            if let Some(d) = t.get("description").and_then(Value::as_str) {
                t["description"] = format!("{}: {d}", target.name).into();
            }
            Some(t)
        })
        .collect()
}

/// No display, for listing tools. A version of an app from before it had a tool server can take
/// `mcp` for a file to open and come up in a window; with no display it ends at once instead.
/// Empty rather than unset, as a [Runner] only adds variables, and the windowing libraries read
/// the two alike.
const NO_DISPLAY: [&str; 3] = ["WAYLAND_DISPLAY", "WAYLAND_SOCKET", "DISPLAY"];

/// An app's tools, named for it, or None when it has no tool server or it didn't answer. It is
/// run with no display, so asking an app that has no tool server opens nothing.
pub fn list(runner: &dyn Runner, target: &Target, client: Client, limit: Duration) -> Option<Vec<Value>> {
    let message = session(client, &json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}));
    let env = NO_DISPLAY.map(|k| (k.to_string(), String::new()));
    let ran = runner.run(&[target.program, "mcp"], message.as_bytes(), &env, limit).ok()?;
    answer(&ran.output, 1)?.get("result")?;
    let tools = answer(&ran.output, 2)?.get("result")?.get("tools")?.as_array()?.clone();
    Some(named(target, tools))
}

/// Calls the tool `tool` (its own name) at the app's tool server. Its result comes back as Ok
/// and its error as Err, for the assistant to get as they are; a call that never reached it is
/// a result that says why. `asked`: the person's OK is in hand, or the caller answers for
/// them, so the server asks nothing ([crate::ASKED]).
pub fn call(runner: &dyn Runner, target: &Target, tool: &str, arguments: Value, asked: bool, client: Client, limit: Duration) -> Result<Value, Value> {
    let env = if asked { vec![(crate::ASKED.to_string(), "1".to_string())] } else { Vec::new() };
    call_with(runner, target, tool, arguments, &env, client, limit)
}

/// [call], with these environment variables set for the tool server.
pub fn call_with(runner: &dyn Runner, target: &Target, tool: &str, arguments: Value, env: &[(String, String)], client: Client, limit: Duration) -> Result<Value, Value> {
    let message = session(client, &json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {"name": tool, "arguments": arguments}}));
    let ran = match runner.run(&[target.program, "mcp"], message.as_bytes(), env, limit) {
        Ok(ran) => ran,
        Err(e) => return Ok(said(e, true)),
    };
    if ran.code.is_none() {
        return Ok(said(format!("{} took longer than {} seconds, so it was stopped.", target.name, limit.as_secs()), true));
    }
    let Some(answer) = answer(&ran.output, 2) else {
        if ran.output.starts_with("[earlier output left out]") {
            return Ok(said(format!("The answer from {} was too long to pass on. Ask for less at a time.", target.name), true));
        }
        return Ok(said(format!("{} didn't answer. It printed: {}", target.name, last_line(&ran.output)), true));
    };
    if let Some(error) = answer.get("error") {
        return Err(error.clone());
    }
    Ok(answer.get("result").cloned().unwrap_or_else(|| said(format!("{} answered with nothing.", target.name), true)))
}

/// The last line with something on it.
pub fn last_line(text: &str) -> String {
    text.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("").trim().to_string()
}

/// How long the output may stay open once the program has ended. What it printed is in the pipe
/// by then; only a program it started and left running can still hold it open.
const LEFT_OPEN: Duration = Duration::from_millis(500);

/// Runs tool servers on this computer, as programs on the path. Each runs in a process group of
/// its own, which is stopped whole when it takes too long, so what it started stops with it.
pub struct Local;

/// Passes on what comes out of `r` as it comes, until it closes.
fn read(mut r: impl Read + Send + 'static) -> Receiver<Vec<u8>> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let mut buf = [0; 16 * 1024];
        while let Ok(n @ 1..) = r.read(&mut buf) {
            if tx.send(buf[..n].to_vec()).is_err() {
                break;
            }
        }
    });
    rx
}

/// Everything that came out, waiting for it to close no later than `until`.
fn collect(rx: &Receiver<Vec<u8>>, until: Instant) -> Vec<u8> {
    let mut all = Vec::new();
    loop {
        match rx.recv_timeout(until.saturating_duration_since(Instant::now())) {
            Ok(some) => all.extend(some),
            Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => return all,
        }
    }
}

impl Runner for Local {
    fn run(&self, argv: &[&str], input: &[u8], env: &[(String, String)], limit: Duration) -> Result<Ran, String> {
        let (program, args) = argv.split_first().ok_or("nothing to run")?;
        let mut child = Command::new(program).args(args).envs(env.iter().map(|(k, v)| (k, v))).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).process_group(0).spawn().map_err(|e| format!("{program} couldn't be started ({e})."))?;
        // Neither the writer nor the readers are joined: a program the child left running can
        // hold its end of a pipe for as long as it likes.
        if let Some(mut stdin) = child.stdin.take() {
            let input = input.to_vec();
            std::thread::spawn(move || {
                let _ = stdin.write_all(&input);
            });
        }
        let out = child.stdout.take().map(read);
        let err = child.stderr.take().map(read);
        let start = Instant::now();
        let code = loop {
            match child.try_wait() {
                Ok(Some(status)) => break Some(status.code().unwrap_or(-1)),
                Ok(None) if start.elapsed() < limit => std::thread::sleep(Duration::from_millis(10)),
                _ => {
                    let _ = Command::new("kill").args(["-KILL", "--", &format!("-{}", child.id())]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
                    let _ = child.kill();
                    let _ = child.wait();
                    break None;
                }
            }
        };
        let until = Instant::now() + LEFT_OPEN;
        let bytes: Vec<Vec<u8>> = [out, err].iter().flatten().map(|rx| collect(rx, until)).collect();
        Ok(Ran { code, output: bytes.iter().map(|b| String::from_utf8_lossy(b)).collect() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: Client = Client { name: "t", version: "1" };
    const NOTES: Target = Target { id: "notes", program: "rivet-notes", name: "Rivet Notes" };

    /// A stand-in tool server: lists two tools, one with the app's name and one without, and
    /// answers a call with what it was given and whether it was told the person agreed.
    fn fake(argv: &[&str], input: &[u8], env: &[(String, String)], _: Duration) -> Result<Ran, String> {
        assert_eq!(argv, ["rivet-notes", "mcp"]);
        let lines: Vec<Value> = std::str::from_utf8(input).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        assert_eq!(lines[0]["method"], "initialize");
        let asked = env.iter().any(|(k, _)| k == crate::ASKED);
        let reply = match lines[2]["method"].as_str().unwrap() {
            "tools/list" => json!({"tools": [{"name": "notes_search", "description": "Find notes."}, {"name": "open_note", "description": "Read one."}, {"name": "bad name"}]}),
            _ if lines[2]["params"]["name"] == "boom" => return Ok(Ran { code: Some(1), output: "\npanicked here\n".into() }),
            _ if lines[2]["params"]["name"] == "slow" => return Ok(Ran { code: None, output: String::new() }),
            _ if lines[2]["params"]["name"] == "nope" => return Ok(Ran { code: Some(0), output: format!("{}\n{}\n", json!({"id": 1, "result": {}}), json!({"id": 2, "error": {"code": -32602, "message": "no"}})) }),
            _ => json!({"content": [{"type": "text", "text": format!("{} asked={asked}", lines[2]["params"]["name"])}]}),
        };
        Ok(Ran { code: Some(0), output: format!("{}\n{}\n", json!({"jsonrpc": "2.0", "id": 1, "result": {}}), json!({"jsonrpc": "2.0", "id": 2, "result": reply})) })
    }

    #[test]
    fn lists_and_calls_an_apps_tools() {
        let tools = list(&fake, &NOTES, T, Duration::from_secs(5)).unwrap();
        let names: Vec<&str> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
        assert_eq!(names, ["notes_search", "notes_open_note"]);
        assert_eq!(tools[0]["description"], "Rivet Notes: Find notes.");
        let targets = [NOTES, Target { id: "files", program: "rivet-files", name: "Rivet Files" }];
        assert_eq!(find(&targets, "notes_open_note").map(|(t, own)| (t.id, own)), Some(("notes", "open_note".to_string())));
        assert!(find(&targets, "notes_").is_none() && find(&targets, "mail_read").is_none());
        let limit = Duration::from_secs(5);
        let r = call(&fake, &NOTES, "search", json!({}), true, T, limit).unwrap();
        assert_eq!(r["content"][0]["text"], "\"search\" asked=true");
        assert_eq!(call(&fake, &NOTES, "search", json!({}), false, T, limit).unwrap()["content"][0]["text"], "\"search\" asked=false");
        assert_eq!(call(&fake, &NOTES, "boom", json!({}), false, T, limit).unwrap()["content"][0]["text"], "Rivet Notes didn't answer. It printed: panicked here");
        assert_eq!(call(&fake, &NOTES, "slow", json!({}), false, T, limit).unwrap()["content"][0]["text"], "Rivet Notes took longer than 5 seconds, so it was stopped.");
        assert_eq!(call(&fake, &NOTES, "nope", json!({}), false, T, limit).unwrap_err()["code"], -32602);
    }

    #[test]
    fn runs_a_program_here() {
        let r = Local.run(&["sh", "-c", "cat; echo \"$X\" >&2"], b"hello\n", &[("X".into(), "there".into())], Duration::from_secs(10)).unwrap();
        assert_eq!((r.code, r.output.as_str()), (Some(0), "hello\nthere\n"));
        let r = Local.run(&["sh", "-c", "sleep 5"], b"", &[], Duration::from_millis(100)).unwrap();
        assert_eq!(r.code, None);
        assert!(Local.run(&["no-such-program-here"], b"", &[], Duration::from_secs(1)).is_err());
        // More than a pipe holds, both ways.
        let big = vec![b'x'; 300_000];
        assert_eq!(Local.run(&["cat"], &big, &[], Duration::from_secs(10)).unwrap().output.len(), big.len());
    }

    #[test]
    fn a_program_left_running_holds_nothing_up() {
        // The program ends and leaves one behind with its output open.
        let start = Instant::now();
        let r = Local.run(&["sh", "-c", "sleep 30 & echo $!"], b"", &[], Duration::from_secs(10)).unwrap();
        assert_eq!(r.code, Some(0));
        assert!(start.elapsed() < Duration::from_secs(5), "took {:?}", start.elapsed());
        let left = r.output.trim().to_string();
        assert!(Command::new("kill").arg(&left).status().unwrap().success(), "it was left running");
        // The program is stopped for taking too long, with input it never read, and what it
        // started is stopped with it.
        let start = Instant::now();
        let r = Local.run(&["sh", "-c", "sleep 31 & echo $!; wait"], &vec![b'x'; 300_000], &[], Duration::from_millis(300)).unwrap();
        assert_eq!(r.code, None);
        assert!(start.elapsed() < Duration::from_secs(5), "took {:?}", start.elapsed());
        let pid = r.output.trim().to_string();
        let gone = (0..50).any(|_| {
            std::thread::sleep(Duration::from_millis(20));
            !Command::new("kill").args(["-0", &pid]).stderr(Stdio::null()).status().unwrap().success()
        });
        assert!(gone, "{pid} was stopped too");
    }

    #[test]
    fn an_app_is_asked_for_its_tools_with_no_display() {
        // An app from before it had tools: a window while there's a display, else it ends.
        let old = |argv: &[&str], _: &[u8], env: &[(String, String)], _: Duration| {
            assert_eq!(argv, ["rivet-notes", "mcp"]);
            for k in ["WAYLAND_DISPLAY", "WAYLAND_SOCKET", "DISPLAY"] {
                assert!(env.iter().any(|(name, v)| name == k && v.is_empty()), "{k} is empty");
            }
            Ok(Ran { code: Some(1), output: "couldn't open the window\n".into() })
        };
        assert!(list(&old, &NOTES, T, Duration::from_secs(5)).is_none());
    }
}
