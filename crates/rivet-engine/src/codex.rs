//! Codex, through `codex app-server` on stdio. No listen port, no auto-approve flag.
//! A token goes in the child environment as `OPENAI_API_KEY`, not on the command line.
//! The process runs in the Rivet's own `CODEX_HOME` (see `home.rs`), so the person's MCP
//! servers, plugins, hooks and memories aren't loaded.
//! The wire is the published JSON-RPC shape: `initialize`, `thread/start`, `turn/start`,
//! `item/agentMessage/delta`, `turn/completed`. A server request is a decision, never an
//! automatic yes.

use serde_json::Value;

use crate::claude::{self, Item};
use crate::io::{self, Pipes};
use crate::token::Token;
use crate::{DecisionAsk, DecisionKind, Error, Result, TokenAsk};

pub(crate) struct Codex {
    next_id: i64,
    thread_id: Option<String>,
    waiting: Option<i64>,
    pending: Option<String>,
    streamed: bool,
    /// The reasoning level each turn asks for, when one was set.
    effort: Option<String>,
}

impl Codex {
    pub(crate) fn new() -> Self {
        Self { next_id: 1, thread_id: None, waiting: None, pending: None, streamed: false, effort: None }
    }

    pub(crate) fn args() -> Vec<String> {
        vec!["app-server".into(), "--listen".into(), "stdio://".into()]
    }

    pub(crate) fn handshake(&mut self, pipes: &mut Pipes, model: Option<&str>, effort: Option<&str>, system: Option<&str>, engine: &str) -> Result<()> {
        self.effort = effort.map(str::to_string);
        self.request(pipes, "initialize", r#"{"clientInfo":{"name":"riveting","title":"Riveting","version":"0.1.0"}}"#)?;
        self.wait_ok(pipes, engine)?;
        pipes.write_line(r#"{"method":"initialized","params":{}}"#)?;
        // Ask before anything that isn't a trusted read, and keep the sandbox read-only, so no
        // command runs or file changes without a request this crate's caller can refuse.
        let mut params = serde_json::Map::new();
        params.insert("approvalPolicy".into(), "untrusted".into());
        params.insert("sandbox".into(), "read-only".into());
        if let Some(model) = model {
            params.insert("model".into(), model.into());
        }
        if let Some(system) = system {
            params.insert("developerInstructions".into(), system.into());
        }
        let params = Value::Object(params).to_string();
        self.request(pipes, "thread/start", &params)?;
        let v = self.wait_ok(pipes, engine)?;
        let id = v.get("result").and_then(|r| r.get("thread")).and_then(|t| io::as_str(t, "id")).unwrap_or("").to_string();
        if id.is_empty() {
            return Err(Error::Failed(format!("{engine} didn't start. Send the message again.")));
        }
        self.thread_id = Some(id);
        Ok(())
    }

    pub(crate) fn send(&mut self, pipes: &mut Pipes, text: &str) -> Result<()> {
        self.streamed = false;
        self.pending = None;
        let thread = io::json_string(self.thread_id.as_deref().unwrap_or(""));
        let body = io::json_string(text);
        let effort = self.effort.as_deref().map(|e| format!(r#","effort":{}"#, io::json_string(e))).unwrap_or_default();
        let params = format!(r#"{{"threadId":{thread},"input":[{{"type":"text","text":{body}}}]{effort}}}"#);
        self.request(pipes, "turn/start", &params)
    }

    pub(crate) fn read(&mut self, pipes: &mut Pipes, engine: &str) -> Result<Item> {
        let Some(v) = pipes.read_value()? else {
            return Ok(Item::Eof);
        };
        if let Some(id) = v.get("id").and_then(Value::as_i64) {
            if self.waiting == Some(id) {
                self.waiting = None;
                if let Some(message) = error_message(&v) {
                    return Ok(fail_or_token(&message, engine));
                }
                return Ok(Item::Ignore);
            }
            if v.get("method").is_some() {
                return Ok(self.server_request(&v));
            }
        }
        let method = io::as_str(&v, "method").unwrap_or("");
        if method == "turn/completed" {
            let status = v.get("params").and_then(|p| p.get("turn")).and_then(|t| io::as_str(t, "status")).unwrap_or("completed");
            if status != "completed" {
                let detail = v.get("params").and_then(|p| p.get("turn")).and_then(|t| t.get("error")).and_then(|e| e.as_str().or_else(|| io::as_str(e, "message"))).unwrap_or("");
                return Ok(fail_or_token(detail, engine));
            }
            return Ok(Item::Done);
        }
        if method.contains("reasoning") || method.contains("thought") {
            return Ok(delta_item(&v, true));
        }
        if method.contains("agentMessage") || method == "item/agentMessage/delta" {
            self.streamed = true;
            return Ok(delta_item(&v, false));
        }
        if (method == "item/completed" || method == "item.completed") && !self.streamed {
            let item = v.get("params").and_then(|p| p.get("item"));
            if item.and_then(|i| io::as_str(i, "type")) == Some("agent_message") {
                let text = item.and_then(|i| io::as_str(i, "text")).unwrap_or("");
                if !text.is_empty() {
                    self.streamed = true;
                    return Ok(Item::Text(text.to_string()));
                }
            }
        }
        Ok(Item::Ignore)
    }

    pub(crate) fn give(&mut self, pipes: &mut Pipes, id: &str, token: &Token) -> Result<()> {
        self.reply_secret(pipes, id, token)
    }

    pub(crate) fn decide(&mut self, pipes: &mut Pipes, id: &str, allow: bool) -> Result<()> {
        self.reply_decision(pipes, id, allow)
    }

    fn request(&mut self, pipes: &mut Pipes, method: &str, params: &str) -> Result<()> {
        let id = self.next_id;
        self.next_id += 1;
        self.waiting = Some(id);
        pipes.write_line(&format!(r#"{{"method":"{method}","id":{id},"params":{params}}}"#))
    }

    fn wait_ok(&mut self, pipes: &mut Pipes, engine: &str) -> Result<Value> {
        let want = self.waiting;
        loop {
            let Some(v) = pipes.read_value()? else {
                return Err(ended(engine, pipes));
            };
            if v.get("id").and_then(Value::as_i64) == want {
                self.waiting = None;
                if let Some(message) = error_message(&v) {
                    return Err(match fail_or_token(&message, engine) {
                        Item::NeedsToken(ask) => Error::NeedsToken(ask),
                        Item::Failed(s) => Error::Failed(s),
                        _ => Error::Failed(format!("{engine} didn't start. Send the message again.")),
                    });
                }
                return Ok(v);
            }
            if v.get("method").is_some() && v.get("id").is_some() {
                let item = self.server_request(&v);
                if let Item::NeedsDecision(ask) = item {
                    return Err(Error::NeedsDecision(ask));
                }
            }
        }
    }

    fn server_request(&mut self, v: &Value) -> Item {
        let id = v.get("id").and_then(Value::as_i64).unwrap_or(0).to_string();
        self.pending = Some(id.clone());
        let params = v.get("params");
        let detail = params.and_then(|p| io::as_str(p, "command").or_else(|| io::as_str(p, "file_path")).or_else(|| io::as_str(p, "path")).or_else(|| p.get("item").and_then(|i| io::as_str(i, "command")))).unwrap_or("").to_string();
        let method = io::as_str(v, "method").unwrap_or("");
        if method.contains("token") || method.contains("elicitation") {
            return Item::NeedsToken(TokenAsk { id, engine: "Codex".into(), sentence: claude::sentence("Codex") });
        }
        let kind = if method.to_ascii_lowercase().contains("command") || !detail.is_empty() && !detail.contains('/') { DecisionKind::Command } else { DecisionKind::Other };
        Item::NeedsDecision(DecisionAsk { id, kind, detail })
    }

    fn reply_decision(&mut self, pipes: &mut Pipes, id: &str, allow: bool) -> Result<()> {
        if self.pending.as_deref() != Some(id) {
            return Err(Error::Failed("That ask has already been answered.".into()));
        }
        self.pending = None;
        let decision = if allow { "allow" } else { "deny" };
        pipes.write_line(&format!(r#"{{"id":{id},"result":{{"decision":"{decision}"}}}}"#))
    }

    fn reply_secret(&mut self, pipes: &mut Pipes, id: &str, token: &Token) -> Result<()> {
        if self.pending.as_deref() != Some(id) {
            return Err(Error::Failed("That ask has already been answered.".into()));
        }
        self.pending = None;
        let mut secret = io::json_string(token.as_str()).into_bytes();
        let mut line = format!(r#"{{"id":{id},"result":{{"token":"#).into_bytes();
        line.extend_from_slice(&secret);
        line.extend_from_slice(b"}}");
        secret.fill(0);
        pipes.write_secret(line)
    }
}

fn delta_item(v: &Value, reasoning: bool) -> Item {
    let params = v.get("params");
    let text = params.and_then(|p| io::as_str(p, "delta").or_else(|| io::as_str(p, "text")).or_else(|| p.get("item").and_then(|i| io::as_str(i, "text").or_else(|| io::as_str(i, "delta"))))).unwrap_or("");
    if text.is_empty() {
        return Item::Ignore;
    }
    if reasoning { Item::Reasoning(text.to_string()) } else { Item::Text(text.to_string()) }
}

fn error_message(v: &Value) -> Option<String> {
    let err = v.get("error")?;
    Some(err.as_str().or_else(|| io::as_str(err, "message")).unwrap_or("").to_string())
}

fn fail_or_token(message: &str, engine: &str) -> Item {
    if message.is_empty() {
        return Item::Failed(format!("{engine} stopped. Send the message again."));
    }
    if io::is_auth(message) { Item::NeedsToken(claude::login_ask(engine)) } else { Item::Failed(format!("{engine} stopped. Send the message again.")) }
}

pub(crate) fn ended(engine: &str, pipes: &Pipes) -> Error {
    let tail = pipes.stderr_tail();
    if io::is_auth(&tail) { Error::NeedsToken(claude::login_ask(engine)) } else { Error::Failed(format!("{engine} stopped. Send the message again.")) }
}
