//! Grok, through `grok agent stdio`. One process, JSON-RPC on stdin and stdout.
//! `--always-approve` and `--yolo` are never passed. Permission mode stays `default`.
//! A token goes in the child environment as `XAI_API_KEY`. The authenticate call names
//! the method and does not repeat the token on the wire when the environment already has it.

use serde_json::{Value, json};

use crate::claude::{self, Item};
use crate::codex;
use crate::io::{self, Pipes};
use crate::token::Token;
use crate::{DecisionAsk, DecisionKind, Error, Result, TokenAsk};

pub(crate) struct Grok {
    next_id: i64,
    session_id: Option<String>,
    waiting: Option<i64>,
    pending: Option<String>,
    streamed: bool,
}

impl Grok {
    pub(crate) fn new() -> Self {
        Self { next_id: 1, session_id: None, waiting: None, pending: None, streamed: false }
    }

    pub(crate) fn args(model: Option<&str>, system: Option<&str>) -> Vec<String> {
        let mut args = vec!["--no-auto-update".into(), "agent".into(), "--permission-mode".into(), "default".into()];
        if let Some(model) = model {
            args.push("--model".into());
            args.push(model.to_string());
        }
        // `--rules` reads a file when the text starts with @, so a leading @ is kept as text.
        if let Some(system) = system {
            args.push("--rules".into());
            args.push(if system.starts_with('@') { format!(" {system}") } else { system.to_string() });
        }
        args.push("stdio".into());
        args
    }

    pub(crate) fn handshake(&mut self, pipes: &mut Pipes, work: Option<&str>, token_in_env: bool, engine: &str) -> Result<()> {
        self.request(pipes, "initialize", &json!({"protocolVersion": 1, "clientCapabilities": {}}).to_string())?;
        let init = self.wait_ok(pipes, engine)?;
        let methods = auth_methods(init.get("result"));
        if token_in_env {
            self.request(pipes, "authenticate", &json!({"methodId": "xai.api_key"}).to_string())?;
            self.wait_ok(pipes, engine)?;
        } else if methods.iter().any(|m| m == "cached_token") {
            self.request(pipes, "authenticate", &json!({"methodId": "cached_token"}).to_string())?;
            self.wait_ok(pipes, engine)?;
        } else if methods.iter().any(|m| m == "xai.api_key") {
            return Err(Error::NeedsToken(claude::login_ask(engine)));
        }
        let cwd = work.unwrap_or("");
        self.request(pipes, "session/new", &json!({"cwd": cwd, "mcpServers": []}).to_string())?;
        let started = self.wait_ok(pipes, engine)?;
        let id = started.get("result").and_then(|r| io::as_str(r, "sessionId")).unwrap_or("").to_string();
        if id.is_empty() {
            return Err(Error::Failed(format!("{engine} didn't start. Send the message again.")));
        }
        self.session_id = Some(id);
        Ok(())
    }

    pub(crate) fn send(&mut self, pipes: &mut Pipes, text: &str) -> Result<()> {
        self.streamed = false;
        self.pending = None;
        let params = json!({
            "sessionId": self.session_id.as_deref().unwrap_or(""),
            "prompt": [{"type": "text", "text": text}],
        });
        self.request(pipes, "session/prompt", &params.to_string())
    }

    pub(crate) fn read(&mut self, pipes: &mut Pipes, engine: &str) -> Result<Item> {
        let Some(v) = pipes.read_value()? else {
            return Ok(Item::Eof);
        };
        if let Some(id) = v.get("id").and_then(Value::as_i64) {
            if self.waiting == Some(id) {
                self.waiting = None;
                if let Some(message) = v.get("error").and_then(|e| e.as_str().or_else(|| io::as_str(e, "message"))) {
                    return Ok(if io::is_auth(message) { Item::NeedsToken(claude::login_ask(engine)) } else { Item::Failed(format!("{engine} stopped. Send the message again.")) });
                }
                if !self.streamed
                    && let Some(text) = v.get("result").and_then(|r| io::as_str(r, "text"))
                    && !text.is_empty()
                {
                    return Ok(Item::TextEnd(text.to_string()));
                }
                return Ok(Item::Done);
            }
            if v.get("method").is_some() {
                return Ok(self.server_request(&v, engine));
            }
        }
        if io::as_str(&v, "method") == Some("session/update") {
            return Ok(self.update(&v));
        }
        Ok(Item::Ignore)
    }

    pub(crate) fn give(&mut self, pipes: &mut Pipes, id: &str, token: &Token) -> Result<()> {
        if self.pending.as_deref() != Some(id) {
            return Err(Error::Failed("That ask has already been answered.".into()));
        }
        self.pending = None;
        let mut secret = io::json_string(token.as_str()).into_bytes();
        let mut line = format!(r#"{{"jsonrpc":"2.0","id":{id},"result":{{"token":"#).into_bytes();
        line.extend_from_slice(&secret);
        line.extend_from_slice(b"}}");
        secret.fill(0);
        pipes.write_secret(line)
    }

    pub(crate) fn decide(&mut self, pipes: &mut Pipes, id: &str, allow: bool) -> Result<()> {
        if self.pending.as_deref() != Some(id) {
            return Err(Error::Failed("That ask has already been answered.".into()));
        }
        self.pending = None;
        let outcome = if allow { "allow" } else { "deny" };
        pipes.write_line(&format!(r#"{{"jsonrpc":"2.0","id":{id},"result":{{"outcome":"{outcome}"}}}}"#))
    }

    fn request(&mut self, pipes: &mut Pipes, method: &str, params: &str) -> Result<()> {
        let id = self.next_id;
        self.next_id += 1;
        self.waiting = Some(id);
        pipes.write_line(&format!(r#"{{"jsonrpc":"2.0","id":{id},"method":"{method}","params":{params}}}"#))
    }

    fn wait_ok(&mut self, pipes: &mut Pipes, engine: &str) -> Result<Value> {
        let want = self.waiting;
        loop {
            let Some(v) = pipes.read_value()? else {
                return Err(codex::ended(engine, pipes));
            };
            if v.get("id").and_then(Value::as_i64) == want {
                self.waiting = None;
                if let Some(message) = v.get("error").and_then(|e| e.as_str().or_else(|| io::as_str(e, "message"))) {
                    return Err(if io::is_auth(message) { Error::NeedsToken(claude::login_ask(engine)) } else { Error::Failed(format!("{engine} didn't start. Send the message again.")) });
                }
                return Ok(v);
            }
        }
    }

    fn update(&mut self, v: &Value) -> Item {
        let update = v.get("params").and_then(|p| p.get("update"));
        let kind = update.and_then(|u| io::as_str(u, "sessionUpdate")).unwrap_or("");
        let text = update.and_then(|u| u.get("content")).and_then(|c| io::as_str(c, "text")).unwrap_or("");
        if text.is_empty() {
            return Item::Ignore;
        }
        if kind == "agent_thought_chunk" {
            return Item::Reasoning(text.to_string());
        }
        if kind == "agent_message_chunk" {
            self.streamed = true;
            return Item::Text(text.to_string());
        }
        Item::Ignore
    }

    fn server_request(&mut self, v: &Value, engine: &str) -> Item {
        let id = v.get("id").and_then(Value::as_i64).unwrap_or(0).to_string();
        self.pending = Some(id.clone());
        let method = io::as_str(v, "method").unwrap_or("");
        if method.contains("token") {
            return Item::NeedsToken(TokenAsk { id, engine: engine.to_string(), sentence: claude::sentence(engine) });
        }
        let params = v.get("params");
        let detail = params.and_then(|p| p.get("toolCall")).and_then(|t| io::as_str(t, "title").or_else(|| io::as_str(t, "rawInput"))).or_else(|| params.and_then(|p| io::as_str(p, "title"))).unwrap_or("").to_string();
        let kind = if detail.starts_with('/') || detail.contains("save") { DecisionKind::Write } else { DecisionKind::Command };
        Item::NeedsDecision(DecisionAsk { id, kind, detail })
    }
}

fn auth_methods(result: Option<&Value>) -> Vec<String> {
    result.and_then(|r| r.get("authMethods")).and_then(Value::as_array).map(|list| list.iter().filter_map(|m| io::as_str(m, "id").map(str::to_string)).collect()).unwrap_or_default()
}
