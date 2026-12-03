//! Claude, through the `claude` command the person already has.
//!
//! Print mode, stream-json in and out, so one process can take more than one message.
//! Permission mode stays `default`. This crate never passes a flag that accepts edits or
//! skips the ask. The session is also kept apart from the person's own Claude Code setup: no
//! settings files (so none of their allow rules or hooks), no MCP servers or connectors but the
//! Rivet's own, and none of claude's built-in tools. A token, when the caller supplied one, goes in the child environment as
//! `ANTHROPIC_API_KEY` and is not put on the command line.

use serde_json::{Value, json};

use crate::io::{self, Pipes};
use crate::token::Token;
use crate::{DecisionAsk, DecisionKind, Error, Result, TokenAsk};

pub(crate) struct Claude {
    pending: Option<String>,
    streamed: bool,
}

impl Claude {
    pub(crate) fn new() -> Self {
        Self { pending: None, streamed: false }
    }

    pub(crate) fn args(model: Option<&str>, effort: Option<&str>, system: Option<&str>, tools: &[crate::Tools]) -> Vec<String> {
        // Only the Rivet's own tool servers, and none of the person's.
        let servers: serde_json::Map<String, Value> = tools.iter().map(|t| (t.name.clone(), json!({"type": "stdio", "command": t.program, "args": t.args}))).collect();
        let servers = json!({"mcpServers": servers}).to_string();
        let mut args = vec![
            "--print".into(),
            "--input-format".into(),
            "stream-json".into(),
            "--output-format".into(),
            "stream-json".into(),
            "--verbose".into(),
            "--include-partial-messages".into(),
            "--permission-mode".into(),
            "default".into(),
            "--setting-sources".into(),
            String::new(),
            "--strict-mcp-config".into(),
            "--mcp-config".into(),
            servers,
            "--tools".into(),
            String::new(),
            // No transcript among the person's sessions, and no memory of claude's own: the
            // Rivet's memory is Riveting's.
            "--no-session-persistence".into(),
            "--settings".into(),
            match effort {
                Some(e) => serde_json::json!({"autoMemoryEnabled": false, "effortLevel": e}).to_string(),
                None => r#"{"autoMemoryEnabled":false}"#.into(),
            },
        ];
        // One flag for each rule: the flag takes several values, so a lone flag with a list could
        // swallow whatever follows it.
        for t in tools {
            args.push("--allowedTools".into());
            args.push(t.rule());
        }
        if let Some(model) = model {
            args.push("--model".into());
            args.push(model.to_string());
        }
        if let Some(system) = system {
            args.push("--append-system-prompt".into());
            args.push(system.to_string());
        }
        args
    }

    pub(crate) fn send(&mut self, pipes: &mut Pipes, text: &str, pictures: &[crate::Picture]) -> Result<()> {
        self.pending = None;
        self.streamed = false;
        let body = if pictures.is_empty() {
            io::json_string(text)
        } else {
            let mut content: Vec<Value> = pictures.iter().map(|p| json!({"type": "image", "source": {"type": "base64", "media_type": p.media_type, "data": p.data}})).collect();
            content.push(json!({"type": "text", "text": text}));
            Value::Array(content).to_string()
        };
        pipes.write_line(&format!(r#"{{"type":"user","message":{{"role":"user","content":{body}}},"parent_tool_use_id":null}}"#))
    }

    pub(crate) fn read(&mut self, pipes: &mut Pipes, engine: &str) -> Result<Item> {
        let Some(v) = pipes.read_value()? else {
            return Ok(Item::Eof);
        };
        let kind = io::as_str(&v, "type").unwrap_or("");
        match kind {
            "stream_event" => Ok(self.delta(&v)),
            "assistant" => Ok(self.assistant(&v)),
            "result" => Ok(self.result(&v, engine)),
            "control_request" => Ok(self.control(&v, engine)),
            _ => Ok(Item::Ignore),
        }
    }

    pub(crate) fn give(&mut self, pipes: &mut Pipes, id: &str, token: &Token) -> Result<()> {
        if self.pending.as_deref() != Some(id) {
            return Err(Error::Failed("That ask has already been answered.".into()));
        }
        self.pending = None;
        let id_json = io::json_string(id);
        let mut secret = io::json_string(token.as_str()).into_bytes();
        let mut line = Vec::new();
        line.extend_from_slice(format!(r#"{{"type":"control_response","response":{{"subtype":"success","request_id":{id_json},"token":"#).as_bytes());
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
        let behavior = if allow { "allow" } else { "deny" };
        let id_json = io::json_string(id);
        pipes.write_line(&format!(r#"{{"type":"control_response","response":{{"subtype":"success","request_id":{id_json},"behavior":"{behavior}"}}}}"#))
    }

    fn delta(&mut self, v: &Value) -> Item {
        let delta = v.get("event").and_then(|e| e.get("delta"));
        let kind = delta.and_then(|d| io::as_str(d, "type")).unwrap_or("");
        if kind == "text_delta" {
            self.streamed = true;
            return text_of(delta);
        }
        if kind == "thinking_delta" {
            let thinking = delta.and_then(|d| io::as_str(d, "thinking").or_else(|| io::as_str(d, "text"))).unwrap_or("");
            if thinking.is_empty() {
                return Item::Ignore;
            }
            return Item::Reasoning(thinking.to_string());
        }
        Item::Ignore
    }

    fn assistant(&mut self, v: &Value) -> Item {
        let Some(blocks) = v.get("message").and_then(|m| m.get("content")).and_then(Value::as_array) else {
            return Item::Ignore;
        };
        let mut text = String::new();
        let mut reasoning = String::new();
        for block in blocks {
            match io::as_str(block, "type").unwrap_or("") {
                "text" => text.push_str(io::as_str(block, "text").unwrap_or("")),
                "thinking" => reasoning.push_str(io::as_str(block, "thinking").unwrap_or("")),
                _ => {}
            }
        }
        if self.streamed {
            return Item::Ignore;
        }
        if !reasoning.is_empty() && text.is_empty() {
            return Item::Reasoning(reasoning);
        }
        if text.is_empty() {
            return Item::Ignore;
        }
        self.streamed = true;
        Item::Text(text)
    }

    fn result(&self, v: &Value, engine: &str) -> Item {
        let err = v.get("is_error").and_then(Value::as_bool).unwrap_or(false) || io::as_str(v, "subtype").unwrap_or("") == "error";
        let result = io::as_str(v, "result").unwrap_or("");
        if err {
            return if io::is_auth(result) { Item::NeedsToken(login_ask(engine)) } else { Item::Failed(format!("{engine} stopped. Send the message again.")) };
        }
        if !self.streamed && !result.is_empty() {
            return Item::TextEnd(result.to_string());
        }
        Item::Done
    }

    fn control(&mut self, v: &Value, engine: &str) -> Item {
        let id = io::as_str(v, "request_id").unwrap_or("ask").to_string();
        let request = v.get("request");
        let subtype = request.and_then(|r| io::as_str(r, "subtype")).unwrap_or("");
        self.pending = Some(id.clone());
        if subtype == "token" {
            return Item::NeedsToken(TokenAsk { id, engine: engine.to_string(), sentence: sentence(engine) });
        }
        let detail = request.and_then(decision_detail).unwrap_or_default();
        let kind = if request.and_then(|r| io::as_str(r, "tool_name")).unwrap_or("").eq_ignore_ascii_case("bash") { DecisionKind::Command } else { DecisionKind::Other };
        Item::NeedsDecision(DecisionAsk { id, kind, detail })
    }
}

fn text_of(delta: Option<&Value>) -> Item {
    let text = delta.and_then(|d| io::as_str(d, "text")).unwrap_or("");
    if text.is_empty() { Item::Ignore } else { Item::Text(text.to_string()) }
}

fn decision_detail(request: &Value) -> Option<String> {
    let input = request.get("input")?;
    io::as_str(input, "command").or_else(|| io::as_str(input, "file_path")).or_else(|| io::as_str(input, "path")).map(str::to_string)
}

pub(crate) fn login_ask(engine: &str) -> TokenAsk {
    TokenAsk { id: "login".into(), engine: engine.to_string(), sentence: sentence(engine) }
}

pub(crate) fn sentence(engine: &str) -> String {
    format!("{engine} needs a token, and it stays out of the chat.")
}

pub(crate) enum Item {
    Text(String),
    Reasoning(String),
    NeedsToken(TokenAsk),
    NeedsDecision(DecisionAsk),
    /// Reply text that was not streamed, and the turn ends after it.
    TextEnd(String),
    Done,
    Failed(String),
    Eof,
    Ignore,
}
