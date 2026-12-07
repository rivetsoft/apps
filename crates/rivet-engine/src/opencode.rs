//! OpenCode, through `opencode acp`: one process, JSON-RPC (ACP) on stdin and stdout, the protocol Grok
//! speaks too. OpenCode is the open-source agent that reaches many model services, so its model
//! is named `service/model` (`openrouter/anthropic/claude-sonnet-5.5`). The person's key for that
//! service goes in the child environment under the service's own variable ([Service]), and
//! nowhere else: OpenCode's own sign-in store is never written.
//!
//! Everything a Rivet's OpenCode may do is in the settings written into the Rivet's own folder
//! before each start ([config], placed by `home.rs`):
//! - One agent, `rivet`, whose system prompt is the Rivet's own. OpenCode's shipped agents, and
//!   the one that names conversations with a model call of its own, are off.
//! - Every permission denied, then the Rivet's tool servers allowed by name. OpenCode leaves a
//!   denied tool out of what it offers the model, so its shell, file, web, subagent and browser
//!   tools aren't there to call. A permission request it sends anyway is answered with its reject
//!   option, whatever the caller decides, as with Grok.
//! - Only the one model service may be used. Without that rule OpenCode answers through its own
//!   free hosted models when no key is set, which is a service the person never chose.
//!
//! `opencode acp` runs a private server of its own and talks to it over a port on 127.0.0.1. That
//! port's API asks for a random password OpenCode makes for each run and hands to its helper
//! alone; the tool servers it starts have it blanked. Any other address on the port answers with
//! the empty shell of OpenCode's web page. `tests/opencode_real.rs` checks all of this against
//! the real command.
//!
//! A message that starts with `/` would run one of OpenCode's commands (`/review`, `/init`), so it is
//! sent with a zero-width space in front.

use serde_json::{Value, json};

use crate::claude::Item;
use crate::codex;
use crate::grok::{decision, reject_line, reject_option};
use crate::io::{self, Pipes};
use crate::{Error, Result, TokenAsk, Tools};

/// The first OpenCode a Rivet can use. Its settings, permissions and `acp` command are 2.0's, and
/// the 1.x line, which npm's `opencode-ai` still installs, has others.
pub const SINCE: &str = "2.0";

/// Whether a version, as `opencode --version` gives it, is [SINCE] or later.
pub(crate) fn new_enough(version: &str) -> bool {
    version.split('.').next().and_then(|major| major.parse::<u32>().ok()).is_some_and(|major| major >= 2)
}

/// A model service OpenCode reaches with the person's own key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Service {
    /// The name in front of its models: `openrouter`.
    pub id: &'static str,
    /// Its name in a sentence: "OpenRouter".
    pub name: &'static str,
    /// The environment variable OpenCode reads its key from.
    pub env: &'static str,
}

/// The services a Rivet's OpenCode can be given a key for. A new one is a line here, its models'
/// list in `rivet-team`, and a check against the real service.
/// OpenRouter, then an OpenAI-compatible server (Ollama, llama.cpp, vLLM) reached at an address
/// set with [`crate::Engine::service_at`]. OpenRouter stays first: Riveting's picker reads
/// [`SERVICES`]`[0]` as that service.
pub const SERVICES: [Service; 2] = [Service { id: "openrouter", name: "OpenRouter", env: "OPENROUTER_API_KEY" }, Service { id: "openai", name: "OpenAI-compatible", env: "OPENAI_API_KEY" }];

impl Service {
    /// The service a model names, when it's one of [SERVICES] and a model follows it.
    pub fn of(model: &str) -> Option<&'static Service> {
        let (id, rest) = model.trim().split_once('/')?;
        SERVICES.iter().find(|s| s.id == id && !rest.is_empty())
    }

    /// Whether apps can ask this service for its models at one public address.
    /// An OpenAI-compatible server is reached at an address the person sets
    /// ([`crate::Engine::service_at`]), so it has no list of its own here.
    pub fn has_catalog(&self) -> bool {
        self.id == "openrouter"
    }

    /// Whether this program's own environment already holds the key, which the engine inherits.
    pub fn key_in_env(&self) -> bool {
        std::env::var_os(self.env).is_some_and(|v| !v.is_empty())
    }
}

/// The ask for a service's key. Its id is `login`, so the key starts the engine again.
pub(crate) fn login_ask(service: &Service) -> TokenAsk {
    TokenAsk { id: "login".into(), engine: "OpenCode".into(), sentence: format!("OpenCode needs your {} key, and it stays out of the chat.", service.name) }
}

/// What must hold before OpenCode is started: a model of a known service, and a key for it,
/// handed in or in the environment. Nothing is started to find this out.
pub(crate) fn ready(model: Option<&str>, has_token: bool) -> Result<&'static Service> {
    let Some(model) = model.map(str::trim).filter(|m| !m.is_empty()) else {
        return Err(Error::Failed("OpenCode has no model picked. Turn one on in Preferences, under Providers.".into()));
    };
    let Some(service) = Service::of(model) else {
        return Err(Error::Failed(format!("OpenCode can't reach the model {model} yet. Pick another in Preferences.")));
    };
    if has_token || service.key_in_env() { Ok(service) } else { Err(Error::NeedsToken(login_ask(service))) }
}

/// OpenCode's settings for one Rivet. See the module notes.
pub(crate) fn config(model: &str, system: Option<&str>, tools: &[Tools], service_url: Option<&str>) -> Value {
    let (service, name) = model.trim().split_once('/').unwrap_or((model, ""));
    let mut rules = vec![json!({"action": "*", "resource": "*", "effect": "deny"})];
    rules.extend(tools.iter().map(|t| json!({"action": t.opencode_rule(), "resource": "*", "effect": "allow"})));
    let mut rivet = json!({"mode": "primary", "permissions": rules});
    if let Some(system) = system {
        rivet["system"] = json!(system);
    }
    let off = json!({"disabled": true});
    let mut provider = json!({"models": {name: {}}});
    if let Some(url) = service_url {
        provider["settings"] = json!({"baseURL": url});
    }
    json!({
        "$schema": "https://opencode.ai/config.json",
        "update": "disable",
        "snapshots": false,
        "model": model.trim(),
        "default_agent": "rivet",
        "providers": {service: provider},
        "policies": [{"action": "provider.use", "resource": "*", "effect": "deny"}, {"action": "provider.use", "resource": service, "effect": "allow"}],
        "permissions": rules,
        "agents": {"rivet": rivet, "build": off, "plan": off, "general": off, "explore": off, "title": off},
    })
}

/// Where OpenCode hands its helper the password it makes for each run.
const HELPER_PASSWORDS: [&str; 2] = ["OPENCODE_SERVER_PASSWORD", "OPENCODE_PASSWORD"];

/// What a tool server OpenCode starts is given in place of OpenCode's own environment: the
/// person's folders again, since OpenCode's point at the Rivet's, and no key: neither the model
/// service's nor the password OpenCode makes for its own helper.
fn server_env() -> Vec<Value> {
    let home = std::env::home_dir();
    let mut env: Vec<Value> = [("XDG_CONFIG_HOME", ".config"), ("XDG_DATA_HOME", ".local/share"), ("XDG_CACHE_HOME", ".cache"), ("XDG_STATE_HOME", ".local/state")]
        .into_iter()
        .filter_map(|(var, default)| std::env::var_os(var).filter(|v| !v.is_empty()).map(std::path::PathBuf::from).or_else(|| home.as_ref().map(|h| h.join(default))).map(|dir| json!({"name": var, "value": dir})))
        .collect();
    env.extend(SERVICES.iter().map(|s| s.env).chain(HELPER_PASSWORDS).map(|name| json!({"name": name, "value": ""})));
    env
}

pub(crate) struct OpenCode {
    next_id: i64,
    session_id: Option<String>,
    waiting: Option<i64>,
    /// The open request from OpenCode: its id as raw JSON, and the reject option it offered.
    pending: Option<(String, Option<String>)>,
    streamed: bool,
    /// The model service's name, for what's said when it turns a request away.
    service: &'static str,
}

impl OpenCode {
    pub(crate) fn new() -> Self {
        Self { next_id: 1, session_id: None, waiting: None, pending: None, streamed: false, service: "The model service" }
    }

    pub(crate) fn args() -> Vec<String> {
        vec!["acp".into()]
    }

    pub(crate) fn handshake(&mut self, pipes: &mut Pipes, model: Option<&str>, effort: Option<&str>, work: Option<&std::path::Path>, tools: &[Tools], engine: &str) -> Result<()> {
        let model = model.map(str::trim).unwrap_or("");
        let service = Service::of(model);
        self.service = service.map_or(self.service, |s| s.name);
        let failed = || Error::Failed(format!("{engine} didn't start. Send the message again."));
        self.request(pipes, "initialize", &json!({"protocolVersion": 1, "clientCapabilities": {}}))?;
        self.wait(pipes, engine)?.map_err(|_| failed())?;
        // OpenCode takes only a whole path for where the session works.
        let cwd = work.map(std::path::Path::to_path_buf).or_else(|| std::env::current_dir().ok()).and_then(|d| std::path::absolute(d).ok()).ok_or_else(failed)?;
        let env = server_env();
        let servers: Vec<Value> = tools.iter().map(|t| json!({"name": t.name, "command": t.program, "args": t.args, "env": env})).collect();
        self.request(pipes, "session/new", &json!({"cwd": cwd, "mcpServers": servers}))?;
        let started = self.wait(pipes, engine)?.map_err(|_| failed())?;
        let result = started.get("result");
        let id = result.and_then(|r| io::as_str(r, "sessionId")).unwrap_or("").to_string();
        if id.is_empty() {
            return Err(failed());
        }
        self.session_id = Some(id);
        let option = |id: &str| result.and_then(|r| r.get("configOptions")).and_then(Value::as_array).and_then(|all| all.iter().find(|o| io::as_str(o, "id") == Some(id)));
        if option("model").and_then(|o| io::as_str(o, "currentValue")) != Some(model) {
            self.set(pipes, "model", model)?;
            self.wait(pipes, engine)?.map_err(|_| Error::Failed(format!("{engine} doesn't offer the model {model}. Pick another in Preferences.")))?;
        }
        if let Some(effort) = effort
            && option("effort").and_then(|o| o.get("options")).and_then(Value::as_array).is_some_and(|all| all.iter().any(|o| io::as_str(o, "value") == Some(effort)))
        {
            self.set(pipes, "effort", effort)?;
            self.wait(pipes, engine)?.map_err(|_| failed())?;
        }
        Ok(())
    }

    pub(crate) fn send(&mut self, pipes: &mut Pipes, text: &str) -> Result<()> {
        self.streamed = false;
        self.pending = None;
        let text = if text.trim_start().starts_with('/') { format!("\u{200b}{text}") } else { text.to_string() };
        let params = json!({"sessionId": self.session_id.as_deref().unwrap_or(""), "prompt": [{"type": "text", "text": text}]});
        self.request(pipes, "session/prompt", &params)
    }

    pub(crate) fn read(&mut self, pipes: &mut Pipes, engine: &str) -> Result<Item> {
        let Some(v) = pipes.read_value()? else {
            return Ok(Item::Eof);
        };
        // A request from OpenCode has a method. Its ids are its own and can equal ours.
        if v.get("method").is_some() && v.get("id").is_some() {
            let id = v.get("id").map(Value::to_string).unwrap_or_default();
            self.pending = Some((id.clone(), reject_option(&v)));
            return Ok(Item::NeedsDecision(decision(&v, id)));
        }
        if let Some(id) = v.get("id").and_then(Value::as_i64)
            && self.waiting == Some(id)
        {
            self.waiting = None;
            if let Some(error) = v.get("error") {
                return Ok(Item::Failed(self.refusal(error, engine)));
            }
            return Ok(Item::Done);
        }
        if io::as_str(&v, "method") != Some("session/update") {
            return Ok(Item::Ignore);
        }
        let update = v.get("params").and_then(|p| p.get("update"));
        let text = update.and_then(|u| u.get("content")).and_then(|c| io::as_str(c, "text")).unwrap_or("");
        Ok(match update.and_then(|u| io::as_str(u, "sessionUpdate")) {
            Some("agent_thought_chunk") if !text.is_empty() => Item::Reasoning(text.to_string()),
            Some("agent_message_chunk") if !text.is_empty() => {
                self.streamed = true;
                Item::Text(text.to_string())
            }
            _ => Item::Ignore,
        })
    }

    /// Always the reject option, or a cancel when OpenCode offered none. `_allow` is not read: a
    /// Rivet's tools are its own servers', which are allowed in its settings and never asked about.
    pub(crate) fn decide(&mut self, pipes: &mut Pipes, id: &str, _allow: bool) -> Result<()> {
        let Some((pending, reject)) = self.pending.take().filter(|p| p.0 == id) else {
            return Err(Error::Failed("That ask has already been answered.".into()));
        };
        pipes.write_line(&reject_line(&pending, reject.as_deref()))
    }

    /// Why a turn failed, as a sentence. The key was there when the engine started, so a refusal
    /// of it is said, rather than asked for again: the same key would be handed over each time.
    fn refusal(&self, error: &Value, engine: &str) -> String {
        let status = error.get("data").and_then(|d| d.get("status")).and_then(Value::as_i64).unwrap_or(0);
        let service = self.service;
        if error.get("code").and_then(Value::as_i64) == Some(-32000) || matches!(status, 401 | 403) {
            format!("{service} didn't accept the key. Check it in Preferences, under Providers, then send the message again.")
        } else if status == 402 {
            format!("{service} says the account is out of credit. Add credit there, then send the message again.")
        } else if status == 429 {
            format!("{service} is turning requests away for now. Send the message again in a few minutes.")
        } else {
            format!("{engine} stopped. Send the message again.")
        }
    }

    fn set(&mut self, pipes: &mut Pipes, option: &str, value: &str) -> Result<()> {
        self.request(pipes, "session/set_config_option", &json!({"sessionId": self.session_id.as_deref().unwrap_or(""), "configId": option, "value": value}))
    }

    fn request(&mut self, pipes: &mut Pipes, method: &str, params: &Value) -> Result<()> {
        let id = self.next_id;
        self.next_id += 1;
        self.waiting = Some(id);
        pipes.write_line(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}).to_string())
    }

    /// Reads until the answer to the request in flight: its whole message, or its error. A
    /// request OpenCode sends in the meantime is refused; notifications are skipped.
    fn wait(&mut self, pipes: &mut Pipes, engine: &str) -> Result<std::result::Result<Value, Value>> {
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
                return Ok(match v.get("error") {
                    Some(error) => Err(error.clone()),
                    None => Ok(v),
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn openai_compatible_is_a_service() {
        assert_eq!(SERVICES[0].id, "openrouter");
        assert!(SERVICES[0].has_catalog());
        let local = Service::of("openai/llama3.2").unwrap();
        assert_eq!(local.id, "openai");
        assert!(!local.has_catalog());
        assert!(Service::of("openai").is_none());
        let cfg = config("openai/llama3.2", None, &[], Some("http://127.0.0.1:11434/v1"));
        assert_eq!(cfg["providers"]["openai"]["settings"]["baseURL"], "http://127.0.0.1:11434/v1");
    }

    use super::*;

    #[test]
    fn only_opencode_two_and_later_counts() {
        assert!(new_enough("2.4.4") && new_enough("2.0.0") && new_enough("3.1"));
        assert!(!new_enough("1.19.6") && !new_enough("") && !new_enough("latest"));
    }

    #[test]
    fn a_model_names_its_service() {
        assert_eq!(Service::of("openrouter/anthropic/claude-sonnet-5.5").map(|s| s.name), Some("OpenRouter"));
        assert_eq!(Service::of("openrouter/"), None, "a service with no model");
        assert_eq!(Service::of("opencode/big-pickle"), None, "OpenCode's own hosted models aren't a service a Rivet uses");
        assert_eq!(Service::of("claude-sonnet-5-5"), None);
    }

    #[test]
    fn the_settings_deny_everything_but_the_rivets_own_servers_and_its_one_service() {
        let tools = [Tools { name: "computer".into(), program: "/opt/riveting".into(), args: vec![] }, Tools { name: "my notes".into(), program: "/opt/riveting".into(), args: vec![] }];
        let c = config("openrouter/z-ai/glm-5", Some("You are Nova."), &tools, None);
        let rules = json!([{"action": "*", "resource": "*", "effect": "deny"}, {"action": "computer_*", "resource": "*", "effect": "allow"}, {"action": "my_notes_*", "resource": "*", "effect": "allow"}]);
        assert_eq!(c["permissions"], rules);
        assert_eq!(c["agents"]["rivet"], json!({"mode": "primary", "permissions": rules, "system": "You are Nova."}));
        assert_eq!(c["policies"], json!([{"action": "provider.use", "resource": "*", "effect": "deny"}, {"action": "provider.use", "resource": "openrouter", "effect": "allow"}]));
        assert_eq!(c["providers"], json!({"openrouter": {"models": {"z-ai/glm-5": {}}}}));
        for shipped in ["build", "plan", "general", "explore", "title"] {
            assert_eq!(c["agents"][shipped], json!({"disabled": true}), "{shipped}");
        }
        assert_eq!((c["model"].as_str(), c["default_agent"].as_str(), c["update"].as_str()), (Some("openrouter/z-ai/glm-5"), Some("rivet"), Some("disable")));
        assert!(config("openrouter/z-ai/glm-5", None, &[], None)["agents"]["rivet"].get("system").is_none(), "no soul, no system prompt of ours");
        assert_eq!(config("openrouter/z-ai/glm-5", None, &[], Some("http://127.0.0.1:9/v1"))["providers"]["openrouter"]["settings"], json!({"baseURL": "http://127.0.0.1:9/v1"}));
    }

    #[test]
    fn nothing_starts_without_a_model_a_service_and_a_key() {
        assert!(matches!(ready(None, true), Err(Error::Failed(why)) if why.contains("no model picked")));
        assert!(matches!(ready(Some("acme/coder"), true), Err(Error::Failed(why)) if why.contains("acme/coder")));
        assert_eq!(ready(Some("openrouter/z-ai/glm-5"), true).map(|s| s.id).ok(), Some("openrouter"));
    }
}
