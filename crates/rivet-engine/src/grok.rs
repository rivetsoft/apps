//! Grok, through `grok agent stdio`. One process, JSON-RPC (ACP) on stdin and stdout.
//!
//! `grok agent` takes no permission mode, and a session starts with always-approve on, so
//! the handshake turns it off (`/always-approve off`) before the first real prompt. Grok's own
//! session list still says always-approve after that, so this crate does not trust it: every
//! permission request grok sends is answered with its reject option, whatever the caller
//! decides. A person's answer can't approve a grok command here.
//!
//! `grok agent` has no flag for extra instructions either, so a Rivet's system text goes in
//! front of the first prompt. A token goes in the child environment as `XAI_API_KEY`; the
//! authenticate call names the method and does not repeat the token on the wire.
//!
//! The process runs in the Rivet's own `GROK_HOME` (see `home.rs`), with cross-session memory
//! off (`--no-memory`) and its own process rather than a leader shared with the person's
//! grok (`--no-leader`).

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
    /// The open request from grok: its id as raw JSON, and the reject option it offered.
    pending: Option<(String, Option<String>)>,
    streamed: bool,
    /// Sent in front of the first prompt, then dropped.
    system: Option<String>,
}

impl Grok {
    pub(crate) fn new() -> Self {
        Self { next_id: 1, session_id: None, waiting: None, pending: None, streamed: false, system: None }
    }

    pub(crate) fn args(model: Option<&str>, tools: &[crate::Tools]) -> Vec<String> {
        let mut args: Vec<String> = vec!["--no-auto-update".into(), "--no-memory".into()];
        for t in tools {
            args.push("--allow".into());
            args.push(t.grok_rule());
        }
        args.extend(["agent".into(), "--no-leader".into()]);
        if let Some(model) = model {
            args.push("-m".into());
            args.push(model.to_string());
        }
        args.push("stdio".into());
        args
    }

    pub(crate) fn handshake(&mut self, pipes: &mut Pipes, work: Option<&str>, system: Option<&str>, tools: &[crate::Tools], token_in_env: bool, engine: &str) -> Result<()> {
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
        let servers: Vec<Value> = tools.iter().map(|t| json!({"name": t.name, "command": t.program, "args": t.args, "env": []})).collect();
        self.request(pipes, "session/new", &json!({"cwd": cwd, "mcpServers": servers}).to_string())?;
        let started = self.wait_ok(pipes, engine)?;
        let id = started.get("result").and_then(|r| io::as_str(r, "sessionId")).unwrap_or("").to_string();
        if id.is_empty() {
            return Err(Error::Failed(format!("{engine} didn't start. Send the message again.")));
        }
        self.session_id = Some(id);
        self.prompt(pipes, "/always-approve off")?;
        self.wait_ok(pipes, engine)?;
        self.system = system.map(str::to_string);
        Ok(())
    }

    pub(crate) fn send(&mut self, pipes: &mut Pipes, text: &str, pictures: &[crate::Picture]) -> Result<()> {
        self.streamed = false;
        self.pending = None;
        let text = match self.system.take() {
            Some(system) => format!("{system}\n\n{text}"),
            None => text.to_string(),
        };
        self.prompt_with(pipes, &text, pictures)
    }

    pub(crate) fn read(&mut self, pipes: &mut Pipes, engine: &str) -> Result<Item> {
        let Some(v) = pipes.read_value()? else {
            return Ok(Item::Eof);
        };
        // A request from grok has a method. Its ids are grok's own and can equal ours.
        if v.get("method").is_some() && v.get("id").is_some() {
            return Ok(self.server_request(&v, engine));
        }
        if let Some(id) = v.get("id").and_then(Value::as_i64)
            && self.waiting == Some(id)
        {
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
        if io::as_str(&v, "method") == Some("session/update") {
            return Ok(self.update(&v));
        }
        Ok(Item::Ignore)
    }

    pub(crate) fn give(&mut self, pipes: &mut Pipes, id: &str, token: &Token) -> Result<()> {
        if self.pending.as_ref().map(|p| p.0.as_str()) != Some(id) {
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

    /// Always the reject option, or a cancel when grok offered none. `_allow` is not read: see
    /// the module notes.
    pub(crate) fn decide(&mut self, pipes: &mut Pipes, id: &str, _allow: bool) -> Result<()> {
        let Some((pending, reject)) = self.pending.take().filter(|p| p.0 == id) else {
            return Err(Error::Failed("That ask has already been answered.".into()));
        };
        pipes.write_line(&reject_line(&pending, reject.as_deref()))
    }

    fn prompt(&mut self, pipes: &mut Pipes, text: &str) -> Result<()> {
        self.prompt_with(pipes, text, &[])
    }

    /// A prompt in ACP's content blocks: the text, then each picture as an image block.
    fn prompt_with(&mut self, pipes: &mut Pipes, text: &str, pictures: &[crate::Picture]) -> Result<()> {
        let mut prompt = vec![json!({"type": "text", "text": text})];
        prompt.extend(pictures.iter().map(|p| json!({"type": "image", "mimeType": p.media_type, "data": p.data})));
        let params = json!({
            "sessionId": self.session_id.as_deref().unwrap_or(""),
            "prompt": prompt,
        });
        self.request(pipes, "session/prompt", &params.to_string())
    }

    fn request(&mut self, pipes: &mut Pipes, method: &str, params: &str) -> Result<()> {
        let id = self.next_id;
        self.next_id += 1;
        self.waiting = Some(id);
        pipes.write_line(&format!(r#"{{"jsonrpc":"2.0","id":{id},"method":"{method}","params":{params}}}"#))
    }

    /// Reads until the answer to the request in flight. A permission request grok sends in the
    /// meantime is refused; other notifications are skipped.
    fn wait_ok(&mut self, pipes: &mut Pipes, engine: &str) -> Result<Value> {
        let want = self.waiting;
        loop {
            let Some(v) = pipes.read_value()? else {
                return Err(codex::ended(engine, pipes));
            };
            if v.get("method").is_some() && v.get("id").is_some() {
                let id = v.get("id").map(Value::to_string).unwrap_or_default();
                pipes.write_line(&reject_line(&id, reject_option(&v).as_deref()))?;
                continue;
            }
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
        let id = v.get("id").map(Value::to_string).unwrap_or_default();
        self.pending = Some((id.clone(), reject_option(v)));
        let method = io::as_str(v, "method").unwrap_or("");
        if method.contains("token") {
            return Item::NeedsToken(TokenAsk { id, engine: engine.to_string(), sentence: claude::sentence(engine) });
        }
        Item::NeedsDecision(decision(v, id))
    }
}

/// What an ACP permission request asks to do: the command or path, and its kind.
pub(crate) fn decision(v: &Value, id: String) -> DecisionAsk {
    let call = v.get("params").and_then(|p| p.get("toolCall"));
    let detail = call.and_then(|t| t.get("rawInput")).and_then(|r| io::as_str(r, "command").or_else(|| io::as_str(r, "path")).or_else(|| io::as_str(r, "file_path"))).or_else(|| call.and_then(|t| io::as_str(t, "title"))).unwrap_or("").to_string();
    let kind = match call.and_then(|t| io::as_str(t, "kind")) {
        Some("execute") => DecisionKind::Command,
        Some("edit" | "delete" | "move") => DecisionKind::Write,
        _ => DecisionKind::Other,
    };
    DecisionAsk { id, kind, detail }
}

/// The option the agent offered for saying no, by its kind.
pub(crate) fn reject_option(v: &Value) -> Option<String> {
    let options = v.get("params").and_then(|p| p.get("options")).and_then(Value::as_array)?;
    options.iter().find(|o| io::as_str(o, "kind").is_some_and(|k| k.starts_with("reject"))).and_then(|o| io::as_str(o, "optionId")).map(str::to_string)
}

pub(crate) fn reject_line(id: &str, reject: Option<&str>) -> String {
    let outcome = match reject {
        Some(option) => json!({"outcome": "selected", "optionId": option}),
        None => json!({"outcome": "cancelled"}),
    };
    json!({"jsonrpc": "2.0", "id": serde_json::from_str::<Value>(id).unwrap_or(Value::Null), "result": {"outcome": outcome}}).to_string()
}

fn auth_methods(result: Option<&Value>) -> Vec<String> {
    result.and_then(|r| r.get("authMethods")).and_then(Value::as_array).map(|list| list.iter().filter_map(|m| io::as_str(m, "id").map(str::to_string)).collect()).unwrap_or_default()
}
