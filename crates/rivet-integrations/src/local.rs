//! An MCP server on this computer: a command Riveting starts, speaking MCP on its standard input
//! and output, one JSON message a line. The values it needs (a database's address, a token) are
//! in its environment, kept in the keyring as `NAME=value` lines under the integration's id,
//! never in the integrations file or on a command line. When the Rivet has a computer, the
//! command runs there instead ([crate::serve::Spawn]).

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::remote::{Error, SECONDS};

pub const SOURCE: &str = "local-mcp";

/// The environment's values, from the secret: `NAME=value` lines, for the names the record
/// lists. A name with no value is left out.
pub fn env(secret: Option<&str>, names: &[String]) -> Vec<(String, String)> {
    let lines: Vec<(&str, &str)> = secret.unwrap_or("").lines().filter_map(|l| l.split_once('=')).collect();
    names.iter().filter_map(|n| lines.iter().find(|(k, _)| k == n).map(|(_, v)| (n.clone(), v.to_string()))).filter(|(_, v)| !v.is_empty()).collect()
}

/// The secret for these values, the way [env] reads it.
pub fn secret(values: &[(String, String)]) -> String {
    values.iter().map(|(k, v)| format!("{k}={}", v.replace(['\n', '\r'], ""))).collect::<Vec<_>>().join("\n")
}

/// Whether `s` can be an environment variable's name.
pub fn env_name(s: &str) -> bool {
    (1..=64).contains(&s.len()) && !s.starts_with(|c: char| c.is_ascii_digit()) && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Starts `command` on this computer with `sh -c`, these values in its environment.
pub fn spawn_here(command: &str, env: &[(String, String)]) -> Result<Child, String> {
    Command::new("sh").args(["-c", command]).envs(env.iter().map(|(k, v)| (k, v))).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|e| e.to_string())
}

/// A running server.
pub struct Local {
    name: String,
    child: Option<Child>,
    input: Box<dyn Write + Send>,
    lines: Receiver<String>,
    next: u64,
}

impl Local {
    /// Talks to a started command over its pipes, and opens the session.
    pub fn start(name: &str, mut child: Child) -> Result<Local, Error> {
        let (Some(input), Some(output)) = (child.stdin.take(), child.stdout.take()) else { return Err(Error::Failed(format!("{name} couldn't be started."))) };
        let mut me = Local::with_pipes(name, Box::new(input) as Box<dyn Write + Send>, BufReader::new(output));
        me.child = Some(child);
        me.open()?;
        Ok(me)
    }

    /// The same over any pipes, unopened; tests talk to a server on a thread this way.
    pub fn with_pipes(name: &str, input: Box<dyn Write + Send>, output: impl BufRead + Send + 'static) -> Local {
        let (tx, lines) = mpsc::channel();
        std::thread::spawn(move || {
            for line in output.lines() {
                let Ok(line) = line else { break };
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
        Local { name: name.to_string(), child: None, input, lines, next: 1 }
    }

    /// `initialize`, then `notifications/initialized`.
    pub fn open(&mut self) -> Result<Value, Error> {
        let result = self.request("initialize", json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "riveting", "title": "Riveting", "version": env!("CARGO_PKG_VERSION")}}))?;
        self.send(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}))?;
        Ok(result)
    }

    /// Every tool the server lists, page after page.
    pub fn tools(&mut self) -> Result<Vec<Value>, Error> {
        let mut out = Vec::new();
        let mut cursor: Option<String> = None;
        for _ in 0..50 {
            let params = cursor.as_ref().map_or(json!({}), |c| json!({"cursor": c}));
            let page = self.request("tools/list", params)?;
            out.extend(page.get("tools").and_then(Value::as_array).cloned().unwrap_or_default());
            cursor = page.get("nextCursor").and_then(Value::as_str).filter(|c| !c.is_empty()).map(str::to_string);
            if cursor.is_none() {
                break;
            }
        }
        Ok(out)
    }

    pub fn call(&mut self, tool: &str, arguments: Value) -> Result<Value, Error> {
        self.request("tools/call", json!({"name": tool, "arguments": arguments}))
    }

    fn send(&mut self, message: &Value) -> Result<(), Error> {
        writeln!(self.input, "{message}").and_then(|_| self.input.flush()).map_err(|_| self.gone())
    }

    fn gone(&self) -> Error {
        Error::Failed(format!("{} stopped. Check its command in Preferences, under Integrations.", self.name))
    }

    /// Sends a request and waits up to a minute for its answer. Requests the server sends in
    /// the meantime are answered: a ping, and nothing else.
    fn request(&mut self, method: &str, params: Value) -> Result<Value, Error> {
        let id = self.next;
        self.next += 1;
        self.send(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))?;
        let end = Instant::now() + Duration::from_secs(SECONDS);
        loop {
            let line = match self.lines.recv_timeout(end.saturating_duration_since(Instant::now())) {
                Ok(l) => l,
                Err(RecvTimeoutError::Timeout) => return Err(Error::Failed(format!("{} didn't answer in a minute.", self.name))),
                Err(RecvTimeoutError::Disconnected) => return Err(self.gone()),
            };
            let Ok(message) = serde_json::from_str::<Value>(&line) else { continue };
            if let Some(asked) = message.get("method").and_then(Value::as_str) {
                if let Some(their) = message.get("id") {
                    let reply = if asked == "ping" { json!({"jsonrpc": "2.0", "id": their, "result": {}}) } else { json!({"jsonrpc": "2.0", "id": their, "error": {"code": -32601, "message": "Riveting doesn't offer that."}}) };
                    self.send(&reply)?;
                }
                continue;
            }
            if message.get("id").and_then(Value::as_u64) != Some(id) {
                continue;
            }
            if let Some(e) = message.get("error") {
                let said = e.get("message").and_then(Value::as_str).unwrap_or("an error");
                return Err(Error::Failed(format!("{} said: {}", self.name, said.chars().take(300).collect::<String>())));
            }
            return Ok(message.get("result").cloned().unwrap_or(Value::Null));
        }
    }
}

impl Drop for Local {
    fn drop(&mut self) {
        if let Some(c) = self.child.as_mut() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A server on a thread: answers initialize and tools/list, pings first on tools/call, and
    /// echoes the arguments back.
    fn fake() -> Local {
        let (from_client, to_server) = std::io::pipe().unwrap();
        let (from_server, to_client) = std::io::pipe().unwrap();
        std::thread::spawn(move || {
            let mut out = to_client;
            for line in BufReader::new(from_client).lines() {
                let Ok(m) = serde_json::from_str::<Value>(&line.unwrap()) else { continue };
                let Some(id) = m.get("id").cloned() else { continue };
                let reply = match m["method"].as_str() {
                    Some("initialize") => json!({"jsonrpc": "2.0", "id": id, "result": {"protocolVersion": "2025-06-18"}}),
                    Some("tools/list") => json!({"jsonrpc": "2.0", "id": id, "result": {"tools": [{"name": "query"}]}}),
                    Some("tools/call") => {
                        writeln!(out, "{}", json!({"jsonrpc": "2.0", "id": "p1", "method": "ping"})).unwrap();
                        json!({"jsonrpc": "2.0", "id": id, "result": {"content": [{"type": "text", "text": m["params"]["arguments"].to_string()}]}})
                    }
                    None => continue,
                    _ => json!({"jsonrpc": "2.0", "id": id, "error": {"message": "no"}}),
                };
                writeln!(out, "{reply}").unwrap();
            }
        });
        Local::with_pipes("Postgres", Box::new(to_server), BufReader::new(from_server))
    }

    #[test]
    fn it_lists_and_calls_over_stdio() {
        let mut l = fake();
        l.open().unwrap();
        assert_eq!(l.tools().unwrap(), vec![json!({"name": "query"})]);
        let r = l.call("query", json!({"sql": "select 1"})).unwrap();
        assert_eq!(r["content"][0]["text"], r#"{"sql":"select 1"}"#, "the server's ping in between is answered and skipped");
    }

    #[test]
    fn a_command_that_ends_says_so() {
        let child = spawn_here("exit 0", &[]).unwrap();
        let Err(Error::Failed(e)) = Local::start("Postgres", child) else { panic!() };
        assert!(e.contains("Postgres stopped"), "{e}");
    }

    #[test]
    fn values_come_from_the_secret_by_name() {
        let names = vec!["DATABASE_URL".to_string(), "PGPASSWORD".to_string(), "MISSING".to_string()];
        let s = secret(&[("DATABASE_URL".into(), "postgres://db.example.org/app".into()), ("PGPASSWORD".into(), "sample=not\na key".into())]);
        assert_eq!(env(Some(&s), &names), vec![("DATABASE_URL".into(), "postgres://db.example.org/app".into()), ("PGPASSWORD".into(), "sample=nota key".into())]);
        assert_eq!(env(None, &names), vec![]);
        assert!(env_name("DATABASE_URL") && !env_name("1X") && !env_name("A-B") && !env_name(""));
    }
}
