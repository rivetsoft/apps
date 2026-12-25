//! The tool server a Rivet's provider starts: `riveting integration-mcp`. It speaks MCP on
//! standard input and output, one JSON message a line, and gives the provider the tools of every
//! integration the Rivet has, named `ID__TOOL`. The provider is told to allow this one server;
//! what may run is decided here, the same way for every provider:
//!
//! - A tool the server marks read-only runs at once. Any other waits for the person to allow it
//!   in the window, unless the integration allows changes.
//! - Each integration's token is read from the keyring here, or from 1Password when its key is a
//!   reference, so the provider never has one.
//! - The 1Password integration's tools run here too ([crate::onepassword]), and so do an account
//!   integration's ([crate::account]) and an API's request tool ([crate::api]).
//! - An MCP server on this computer ([crate::local]) is started here when its tools are first
//!   needed, through [Spawn], and stopped when this server ends.
//! - The apps connected through Composio share one Composio session, opened with only this
//!   Rivet's apps when their tools are first needed and closed when this server ends. Each
//!   app's tools are its own, with their own hints, so each is asked about on its own. Where
//!   the key isn't the person's (Burrow Bubble's, under its owner's key), the session is held
//!   by whoever answers [Via] instead: the key, the session and the asks before a change are
//!   all there, and this server only passes each list and call on ([Server::with_apps_via],
//!   [Server::answer_apps]).
//! - Through Composio's own tools (a Connect key's shared server), a call that runs an app's
//!   actions asks about those actions by name, and Allow for This Chat covers those actions.
//! - Every token this server holds is taken out of what comes back, and a result is cut at
//!   [MAX_RESULT].

use std::collections::{HashMap, HashSet};
use std::io::{BufRead, Write};
use std::time::Instant;

use serde_json::{Value, json};

use crate::account;
use crate::api;
use crate::ask::{self, Answer, Ask};
use crate::composio;
use crate::local::{self, Local};
use crate::onepassword::{self, Held, Op};
use crate::record::{Changes, Integration};
use crate::remote::{Error, Remote};
use crate::secrets::Secrets;

/// The biggest result passed on, in bytes.
pub const MAX_RESULT: usize = 200_000;
/// What a token is replaced with in a result.
pub const SCRUBBED: &str = "[integration key]";
/// The longest tool name the providers take.
const MAX_NAME: usize = 64;

/// Makes the connection to one integration's server, given its token.
pub type Connect = Box<dyn Fn(&Integration, Option<String>) -> Remote + Send>;
/// Asks the person; an error when no one can be asked.
pub type Asker = Box<dyn FnMut(&Ask) -> Result<Answer, String> + Send>;
/// Runs a shell command on the Rivet's computer with these environment variables: its exit code
/// (None when it was stopped for taking too long) and what it printed.
pub type Runner = Box<dyn FnMut(&str, &[(String, String)]) -> Result<(Option<i32>, String), String> + Send>;
/// Starts an MCP server on this computer's command with these environment variables, its
/// standard input and output piped: on this computer, or in the Rivet's computer.
pub type Spawn = Box<dyn Fn(&str, &[(String, String)]) -> Result<std::process::Child, String> + Send>;
/// Reaches Composio's API with a key.
pub type ComposioApi = Box<dyn Fn(&str) -> composio::Client + Send>;
/// Answers a request about the apps connected through Composio, where their session is held:
/// see [Server::answer_apps].
pub type Via = Box<dyn FnMut(&Value) -> Result<Value, String> + Send>;

/// The Composio session this Rivet's apps share.
enum Apps {
    /// Held here, with the key.
    Here { remote: Remote, session: String, key: String },
    /// Held by whoever answers [Via].
    Via,
}

/// The requests a tool server sends about its apps to the listening end of `socket`, as this
/// Rivet's, with an id for this run of the server so the other end keeps one session for it.
pub fn apps_over(socket: ask::Door, rivet: &str) -> Via {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let (rivet, run) = (rivet.to_string(), format!("{}-{since}", std::process::id()));
    Box::new(move |request: &Value| {
        let mut request = request.clone();
        request["rivet"] = json!(rivet);
        request["run"] = json!(run);
        ask::request_at(&socket, &request)
    })
}

/// The most of a change's detail an ask shows, in characters.
const ASK_DETAIL: usize = 400;

/// A change's detail as the ask shows it, and whether some was cut, which the ask then says.
fn shown(full: &str) -> (String, bool) {
    let n = full.chars().count();
    if n <= ASK_DETAIL {
        return (full.to_string(), false);
    }
    let head: String = full.chars().take(ASK_DETAIL).collect();
    (format!("{head}\n… and {} more characters not shown", n - ASK_DETAIL), true)
}

/// How a server reaches an integration's MCP server, given its token.
pub fn connect() -> Connect {
    Box::new(|i: &Integration, token| {
        let header = token.as_deref().map(composio::header).unwrap_or(composio::KEY_HEADER);
        let remote = Remote::new(&i.name, &i.address, token);
        if i.source == composio::SOURCE { remote.with_key_header(header) } else { remote }
    })
}

/// Where an integration's tools come from once connected.
enum Link {
    Remote(Remote),
    Local(Local),
}

impl Link {
    fn tools(&mut self) -> Result<Vec<Value>, Error> {
        match self {
            Link::Remote(r) => r.tools(),
            Link::Local(l) => l.tools(),
        }
    }

    fn call(&mut self, tool: &str, arguments: Value) -> Result<Value, Error> {
        match self {
            Link::Remote(r) => r.call(tool, arguments),
            Link::Local(l) => l.call(tool, arguments),
        }
    }
}

struct Item {
    integration: Integration,
    remote: Option<Link>,
    /// The server's tools, once listed.
    tools: Option<Vec<Value>>,
}

pub struct Server {
    rivet: String,
    items: Vec<Item>,
    secrets: Box<dyn Secrets>,
    connect: Connect,
    asker: Asker,
    /// Tools the person allowed for as long as this server runs, by exposed name.
    always: HashSet<String>,
    /// Every secret read so far, and what it's replaced with in results.
    tokens: Vec<(String, String)>,
    op: Op,
    held: Held,
    /// The 1Password integration, by id, whose token reads references.
    vault: Option<String>,
    computer: Option<Runner>,
    spawn: Spawn,
    /// How an account integration reaches its service.
    get: account::Get,
    /// The Composio integration the person's apps are connected under, with their user id
    /// there.
    hub: Option<Integration>,
    apps: Option<Apps>,
    composio_api: ComposioApi,
    via: Option<Via>,
}

impl Server {
    /// The server for a Rivet, over the integrations it may use that this version serves. The
    /// window's socket, when it's open, is where asks go.
    pub fn new(rivet: &str, all: Vec<Integration>, secrets: Box<dyn Secrets>, socket: Option<ask::Door>) -> Server {
        let asker: Asker = match socket {
            Some(door) => Box::new(move |a: &Ask| ask::ask_at(&door, a)),
            None => Box::new(|_: &Ask| Err("Riveting's window isn't open".to_string())),
        };
        Server::with(rivet, all, secrets, connect(), asker)
    }

    pub fn with(rivet: &str, all: Vec<Integration>, secrets: Box<dyn Secrets>, connect: Connect, asker: Asker) -> Server {
        let vault = all.iter().find(|i| i.source == onepassword::SOURCE).map(|i| i.id.clone());
        let hub = all.iter().find(|i| i.source == composio::SOURCE && !i.account.is_empty()).cloned();
        let items = all.into_iter().filter(|i| i.for_rivet(rivet) && i.served()).map(|integration| Item { integration, remote: None, tools: None }).collect();
        Server {
            rivet: rivet.to_string(),
            items,
            secrets,
            connect,
            asker,
            always: HashSet::new(),
            tokens: Vec::new(),
            op: Op::system(),
            held: Held::default(),
            vault,
            computer: None,
            spawn: Box::new(local::spawn_here),
            get: account::get(),
            hub,
            apps: None,
            composio_api: Box::new(|key: &str| composio::Client::new(key)),
            via: None,
        }
    }

    /// The Rivet's computer, where 1Password's run_with_secrets runs.
    pub fn with_computer(mut self, computer: Runner) -> Server {
        self.computer = Some(computer);
        self
    }

    /// How MCP servers on this computer start, when they run in the Rivet's computer instead.
    pub fn with_spawn(mut self, spawn: Spawn) -> Server {
        self.spawn = spawn;
        self
    }

    /// How Composio's API is reached, when it isn't at Composio's own address.
    pub fn with_composio_api(mut self, api: ComposioApi) -> Server {
        self.composio_api = api;
        self
    }

    /// The apps connected through Composio served through `via`, which holds their session and
    /// its key and asks the person before a change: their calls are passed on as they come.
    pub fn with_apps_via(mut self, via: Via) -> Server {
        self.via = Some(via);
        self
    }

    /// Answers a request from a server made [with_apps_via](Server::with_apps_via): `tools`
    /// gives each app's tools by its integration's id; `call` runs one, by the name the Rivet
    /// sees, after asking the person as [Server::call] does. Only this server's apps answer, so
    /// make it with the apps the Rivet was given and nothing else.
    pub fn answer_apps(&mut self, request: &Value) -> Value {
        match request.get("apps").and_then(Value::as_str) {
            Some("tools") => match self.open_apps() {
                Ok(()) => {
                    let tools: serde_json::Map<String, Value> = self.items.iter().filter(|it| it.integration.source == composio::APP_SOURCE).map(|it| (it.integration.id.clone(), json!(it.tools.clone().unwrap_or_default()))).collect();
                    json!({"tools": tools})
                }
                Err(e) => json!({"error": said(&e, "Composio")}),
            },
            Some("call") => {
                let name = request.get("name").and_then(Value::as_str).unwrap_or("");
                let app = name.split_once("__").is_some_and(|(id, _)| self.items.iter().any(|it| it.integration.id == id && it.integration.source == composio::APP_SOURCE));
                if !app {
                    return json!({"result": reply(&format!("There's no tool called {name} here."), true)});
                }
                json!({"result": self.call(&json!({"name": name, "arguments": request.get("arguments").cloned().unwrap_or(json!({}))}))})
            }
            _ => json!({"error": "Nothing here answers that."}),
        }
    }

    /// Answers until the provider closes standard input.
    pub fn serve(&mut self, input: impl BufRead, mut output: impl Write) {
        for line in input.lines() {
            let Ok(line) = line else { break };
            let Ok(message) = serde_json::from_str::<Value>(&line) else { continue };
            if let Some(reply) = self.handle(&message)
                && writeln!(output, "{reply}").and_then(|_| output.flush()).is_err()
            {
                break;
            }
        }
    }

    /// The reply to one message. None for a notification.
    pub fn handle(&mut self, message: &Value) -> Option<Value> {
        let id = message.get("id")?.clone();
        let method = message.get("method").and_then(Value::as_str).unwrap_or("");
        let params = message.get("params").cloned().unwrap_or(Value::Null);
        let result = match method {
            "initialize" => {
                let version = params.get("protocolVersion").and_then(Value::as_str).unwrap_or("2025-06-18");
                json!({"protocolVersion": version, "capabilities": {"tools": {}}, "serverInfo": {"name": crate::NAME, "version": env!("CARGO_PKG_VERSION")}, "instructions": self.about()})
            }
            "ping" => json!({}),
            "tools/list" => json!({"tools": self.list()}),
            "tools/call" => self.call(&params),
            _ => return Some(json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32601, "message": format!("There's no {method} here.")}})),
        };
        Some(json!({"jsonrpc": "2.0", "id": id, "result": result}))
    }

    fn about(&self) -> String {
        let names: Vec<&str> = self.items.iter().map(|i| i.integration.name.as_str()).collect();
        format!("Tools from the person's integrations: {}. A tool that changes something may wait for the person to allow it.", names.join(", "))
    }

    /// Connects to an integration and lists its tools, once. Errors go to standard error, and
    /// that integration gives no tools.
    fn load(&mut self, i: usize) {
        if self.items[i].tools.is_some() {
            return;
        }
        match self.items[i].integration.source.as_str() {
            onepassword::SOURCE => {
                self.items[i].tools = Some(onepassword::tools(self.computer.is_some()));
                return;
            }
            account::SOURCE => {
                self.items[i].tools = Some(account::tools());
                return;
            }
            api::SOURCE => {
                self.items[i].tools = Some(api::tools(&self.items[i].integration.address));
                return;
            }
            composio::APP_SOURCE => {
                if let Err(e) = self.open_apps() {
                    eprintln!("riveting: {}: {}", self.items[i].integration.name, said(&e, "Composio"));
                }
                return;
            }
            _ => {}
        }
        let listed = self.open(i).and_then(|_| self.items[i].remote.as_mut().map_or(Ok(Vec::new()), Link::tools));
        match listed {
            Ok(tools) => self.items[i].tools = Some(tools),
            Err(e) => {
                eprintln!("riveting: {}: {}", self.items[i].integration.name, said(&e, &self.items[i].integration.name));
                self.items[i].remote = None;
            }
        }
    }

    fn open(&mut self, i: usize) -> Result<(), Error> {
        if self.items[i].remote.is_some() {
            return Ok(());
        }
        if self.items[i].integration.source == local::SOURCE {
            let it = &self.items[i].integration;
            let (name, command) = (it.name.clone(), it.command.clone());
            let env = local::env(self.secrets.get(&it.id).as_deref(), &it.env);
            for (_, v) in &env {
                self.remember(v, SCRUBBED);
            }
            let child = (self.spawn)(&command, &env).map_err(|e| Error::Failed(format!("{name} couldn't be started: {e}")))?;
            self.items[i].remote = Some(Link::Local(Local::start(&name, child)?));
            return Ok(());
        }
        let mut renew = false;
        loop {
            let token = match self.items[i].integration.key_ref.clone() {
                r if r.is_empty() => crate::signin::bearer(self.secrets.as_ref(), &self.items[i].integration.id, renew, &crate::signin::web),
                r => Some(self.read_ref(&r).map_err(Error::Failed)?),
            };
            if let Some(t) = &token {
                self.remember(t, SCRUBBED);
            }
            // Composio's MCP server is a session's, made with the person's key the first time.
            if self.items[i].integration.source == composio::SOURCE && self.items[i].integration.address.is_empty() {
                let key = token.as_deref().ok_or_else(|| Error::Failed("Composio has no API key saved. The person can add it in Preferences, under Integrations.".into()))?;
                self.items[i].integration.address = composio::session(key).map_err(Error::Failed)?;
            }
            let mut remote = (self.connect)(&self.items[i].integration, token);
            match remote.open() {
                // A sign-in's token can be turned down before it runs out; get a new one once.
                Err(Error::SignIn) if !renew && self.signed_in(i) => renew = true,
                Err(e) => return Err(e),
                Ok(_) => {
                    self.items[i].remote = Some(Link::Remote(remote));
                    return Ok(());
                }
            }
        }
    }

    /// Composio's key, which the apps connected through it use.
    fn composio_key(&mut self) -> Result<String, String> {
        let hub = self.hub.clone().ok_or("Composio isn't added in Riveting. The person can add it in Preferences, under Integrations.")?;
        let key = if hub.key_ref.is_empty() { self.secrets.get(&hub.id) } else { Some(self.read_ref(&hub.key_ref)?) };
        let key = key.ok_or("Composio has no API key saved. The person can add it in Preferences, under Integrations.")?;
        self.remember(&key, SCRUBBED);
        Ok(key)
    }

    /// Opens the session this Rivet's Composio apps share, once, and gives each app its tools.
    fn open_apps(&mut self) -> Result<(), Error> {
        if self.apps.is_some() {
            return Ok(());
        }
        if let Some(via) = self.via.as_mut() {
            let got = via(&json!({"apps": "tools"})).map_err(Error::Failed)?;
            if let Some(e) = got.get("error").and_then(Value::as_str) {
                return Err(Error::Failed(e.to_string()));
            }
            for it in self.items.iter_mut().filter(|it| it.integration.source == composio::APP_SOURCE) {
                it.tools = Some(got["tools"][&it.integration.id].as_array().cloned().unwrap_or_default());
            }
            self.apps = Some(Apps::Via);
            return Ok(());
        }
        let user = self.hub.as_ref().map(|h| h.account.clone()).unwrap_or_default();
        let key = self.composio_key().map_err(Error::Failed)?;
        let at: Vec<usize> = (0..self.items.len()).filter(|&i| self.items[i].integration.source == composio::APP_SOURCE).collect();
        let uses: Vec<composio::Use> = at.iter().filter_map(|&i| composio::Use::of(&self.items[i].integration)).collect();
        let client = (self.composio_api)(&key);
        let session = client.open_apps(&user, &uses).map_err(Error::Failed)?;
        let place = Integration { name: "Composio".into(), source: composio::SOURCE.into(), address: session.address.clone(), ..Default::default() };
        let mut remote = (self.connect)(&place, Some(key.clone()));
        let listed = remote.open().and_then(|_| remote.tools());
        let tools = match listed {
            Ok(t) => t,
            Err(e) => {
                let _ = client.close(&session.id);
                return Err(e);
            }
        };
        let slugs: Vec<&str> = uses.iter().map(|u| u.toolkit.as_str()).collect();
        let mut each: Vec<Vec<Value>> = vec![Vec::new(); at.len()];
        for t in tools {
            if let Some(n) = t.get("name").and_then(Value::as_str).and_then(|n| composio::app_of(n, &slugs)) {
                each[n].push(t);
            }
        }
        for (n, &i) in at.iter().enumerate() {
            self.items[i].tools = Some(std::mem::take(&mut each[n]));
        }
        self.apps = Some(Apps::Here { remote, session: session.id, key });
        Ok(())
    }

    /// Keeps a secret to take out of results, as `instead`.
    fn remember(&mut self, secret: &str, instead: &str) {
        if secret.len() >= 6 && !self.tokens.iter().any(|(t, _)| t == secret) {
            self.tokens.push((secret.to_string(), instead.to_string()));
        }
    }

    /// An API's key, from 1Password or the keyring, or None when it has none.
    fn key(&mut self, i: usize) -> Result<Option<String>, String> {
        let (id, reference) = (self.items[i].integration.id.clone(), self.items[i].integration.key_ref.clone());
        let key = if reference.is_empty() { self.secrets.get(&id) } else { Some(self.read_ref(&reference)?) };
        if let Some(k) = &key {
            self.remember(k, SCRUBBED);
        }
        Ok(key)
    }

    /// The 1Password integration's token, or why there's none.
    fn op_token(&mut self) -> Result<String, String> {
        let token = self.vault.as_ref().and_then(|id| self.secrets.get(id)).ok_or_else(|| "1Password isn't added in Riveting, or has no service account token. The person can add it in Preferences, under Integrations.".to_string())?;
        self.remember(&token, SCRUBBED);
        Ok(token)
    }

    /// The value a 1Password reference points to, held for [onepassword::HOLD].
    fn read_ref(&mut self, reference: &str) -> Result<String, String> {
        let token = self.op_token()?;
        let op = &self.op;
        self.held.get(reference, Instant::now(), || op.read(&token, reference))
    }

    fn signed_in(&self, i: usize) -> bool {
        self.secrets.get(&self.items[i].integration.id).is_some_and(|s| crate::signin::Grant::read(&s).is_some())
    }

    /// Every tool, named `ID__TOOL`, with its integration's name in front of its description.
    fn list(&mut self) -> Vec<Value> {
        let mut out = Vec::new();
        for i in 0..self.items.len() {
            self.load(i);
            let item = &self.items[i];
            for tool in item.tools.iter().flatten() {
                let Some(name) = tool.get("name").and_then(Value::as_str) else { continue };
                if item.integration.tools_off.iter().any(|t| t == name) {
                    continue;
                }
                let exposed = format!("{}__{}", item.integration.id, exposed_tool(&item.integration, name));
                if exposed.len() > MAX_NAME || !exposed.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
                    continue;
                }
                let mut t = tool.clone();
                t["name"] = json!(exposed);
                let about = tool.get("description").and_then(Value::as_str).unwrap_or("");
                t["description"] = json!(format!("{}: {about}", item.integration.name));
                out.push(t);
            }
        }
        out
    }

    fn call(&mut self, params: &Value) -> Value {
        let exposed = params.get("name").and_then(Value::as_str).unwrap_or("").to_string();
        let arguments = params.get("arguments").cloned().unwrap_or(json!({}));
        let Some((id, tool)) = exposed.split_once("__") else { return reply(&format!("There's no tool called {exposed} here."), true) };
        let Some(i) = self.items.iter().position(|it| it.integration.id == id) else { return reply(&format!("There's no tool called {exposed} here."), true) };
        // Where the apps' session is held, so are the asks: the call goes there as it is.
        if self.items[i].integration.source == composio::APP_SOURCE
            && let Some(via) = self.via.as_mut()
        {
            let answered = via(&json!({"apps": "call", "name": exposed, "arguments": arguments}));
            return match answered {
                Ok(r) if r.get("result").is_some_and(Value::is_object) => self.clean(r["result"].clone()),
                Ok(r) => reply(r.get("error").and_then(Value::as_str).unwrap_or("The server didn't answer."), true),
                Err(e) => reply(&e, true),
            };
        }
        self.load(i);
        let name = self.items[i].integration.name.clone();
        let Some(spec) = self.items[i].tools.iter().flatten().find(|t| t.get("name").and_then(Value::as_str).is_some_and(|n| exposed_tool(&self.items[i].integration, n) == tool)).cloned() else {
            return reply(&format!("{name} has no tool called {tool} right now."), true);
        };
        // The server's own name, which an app connected through Composio gives without its app's.
        let full = spec.get("name").and_then(Value::as_str).unwrap_or(tool).to_string();
        let tool = full.as_str();
        if self.items[i].integration.tools_off.iter().any(|t| t == tool) {
            return reply(&format!("The person turned off {tool} for {name}."), true);
        }
        let is_api = self.items[i].integration.source == api::SOURCE;
        // Composio's own tools run an app's actions named in their arguments.
        let hub = self.items[i].integration.source == composio::SOURCE;
        let (actions, actions_read) = if hub { composio::actions(tool, &arguments) } else { (Vec::new(), false) };
        let read_only = if is_api {
            api::reads(&arguments)
        } else if !actions.is_empty() {
            actions_read
        } else {
            spec.get("annotations").and_then(|a| a.get("readOnlyHint")).and_then(Value::as_bool) == Some(true)
        };
        let one = self.items[i].integration.source == onepassword::SOURCE;
        // read_secret puts a value in the chat, so it asks every time, whatever the integration allows.
        let once = one && tool == "read_secret";
        // Allow for This Chat covers the same command with the same secrets, not every command,
        // for an API the same method on the same path, for Composio's run tool the same app
        // actions, and for Composio's sandbox the same code.
        let always: Vec<String> = if (one && tool == "run_with_secrets") || (hub && composio::SANDBOX.contains(&tool)) {
            vec![format!("{exposed} {arguments}")]
        } else if is_api {
            vec![format!("{exposed} {} {}", api::method(&arguments), arguments.get("path").and_then(Value::as_str).unwrap_or(""))]
        } else if !actions.is_empty() {
            actions.iter().map(|(a, _)| format!("{exposed} {a}")).collect()
        } else {
            vec![exposed.clone()]
        };
        if !read_only && (once || self.items[i].integration.changes == Changes::Ask) && !always.iter().all(|a| self.always.contains(a)) {
            let full: String = if one {
                asked_1password(tool, &arguments)
            } else if is_api {
                api::asked(&self.items[i].integration, &arguments)
            } else if !actions.is_empty() {
                actions.iter().map(|(a, args)| if args.is_null() { a.clone() } else { format!("{a} {args}") }).collect::<Vec<_>>().join("\n")
            } else {
                arguments.to_string()
            };
            // What doesn't fit is said to be cut, and a change the person can't see whole is
            // asked about every time.
            let (detail, cut) = shown(&full);
            let asking_about = if actions.is_empty() { tool.to_string() } else { actions.iter().map(|(a, _)| a.as_str()).collect::<Vec<_>>().join(", ") };
            let asked = Ask { rivet: self.rivet.clone(), integration: name.clone(), tool: asking_about, detail, once: once || cut };
            match (self.asker)(&asked) {
                Ok(Answer::Allow) => {}
                Ok(Answer::Always) if asked.once => {}
                Ok(Answer::Always) => {
                    self.always.extend(always);
                }
                Ok(Answer::Deny) => return reply(&format!("The person said no to {} on {name}, so it didn't run.", asked.tool), true),
                Err(why) => return reply(&format!("{tool} on {name} changes something, and needs the person to allow it, but {why}. It didn't run."), true),
            }
        }
        if one {
            return self.call_1password(tool, &arguments);
        }
        if is_api {
            let integration = self.items[i].integration.clone();
            return match self.key(i).and_then(|k| api::call(&integration, k.as_deref(), &arguments)) {
                Ok(text) => self.clean(reply(&text, false)),
                Err(e) => self.clean(reply(&e, true)),
            };
        }
        if self.items[i].integration.source == account::SOURCE {
            let integration = self.items[i].integration.clone();
            return match account::call(&mut self.get, &integration, tool, &arguments) {
                Ok(text) => self.clean(reply(&text, false)),
                Err(e) => self.clean(reply(&e, true)),
            };
        }
        if self.items[i].integration.source == composio::APP_SOURCE {
            let called = self.open_apps().and_then(|_| match self.apps.as_mut() {
                Some(Apps::Here { remote, .. }) => remote.call(tool, arguments),
                _ => Err(Error::Failed(format!("{name} can't be reached."))),
            });
            return match called {
                Ok(result) => self.clean(result),
                Err(e) => self.clean(reply(&said(&e, &name), true)),
            };
        }
        let called = match self.open(i) {
            Ok(()) => self.items[i].remote.as_mut().map_or(Err(Error::Failed(format!("{name} can't be reached."))), |r| r.call(tool, arguments)),
            Err(e) => Err(e),
        };
        match called {
            Ok(result) => self.clean(result),
            Err(e) => {
                self.items[i].remote = None;
                self.clean(reply(&said(&e, &name), true))
            }
        }
    }

    /// The 1Password integration's tools, once the person allowed them. Only read_secret's
    /// value comes back as it is: everything else, what went wrong too, has the secrets taken
    /// out.
    fn call_1password(&mut self, tool: &str, args: &Value) -> Value {
        let result = self.run_1password(tool, args);
        if tool == "read_secret" && result["isError"] != true { result } else { self.clean(result) }
    }

    fn run_1password(&mut self, tool: &str, args: &Value) -> Value {
        let text = |k: &str| args.get(k).and_then(Value::as_str).unwrap_or("").trim().to_string();
        let token = match self.op_token() {
            Ok(t) => t,
            Err(e) => return reply(&e, true),
        };
        match tool {
            "list_items" => match self.op.items(&token) {
                Ok(items) => self.clean(reply(&onepassword::listing(&items, &text("vault"), &text("search")), false)),
                Err(e) => reply(&e, true),
            },
            "run_with_secrets" => {
                let command = text("command");
                if command.is_empty() {
                    return reply("run_with_secrets needs a command.", true);
                }
                let mut env = Vec::new();
                for (name, reference) in args.get("env").and_then(Value::as_object).into_iter().flatten() {
                    if !env_name(name) {
                        return reply(&format!("{name} can't be an environment variable's name."), true);
                    }
                    let reference = reference.as_str().unwrap_or("");
                    let value = match self.read_ref(reference) {
                        Ok(v) => v,
                        Err(e) => return reply(&e, true),
                    };
                    self.remember(&value, &format!("[1Password: {}]", onepassword::label(reference)));
                    env.push((name.clone(), value));
                }
                let Some(run) = self.computer.as_mut() else { return reply("This Rivet has no computer, so run_with_secrets can't run.", true) };
                match run(&command, &env) {
                    Ok((code, output)) => {
                        let end = match code {
                            Some(0) => String::new(),
                            Some(c) => format!("\n[It ended with exit code {c}.]"),
                            None => "\n[It was stopped for taking too long.]".into(),
                        };
                        self.clean(reply(&format!("{output}{end}"), code != Some(0)))
                    }
                    Err(e) => reply(&e, true),
                }
            }
            "save_item" => {
                let (vault, title) = (text("vault"), text("title"));
                if vault.is_empty() || title.is_empty() {
                    return reply("save_item needs a vault and a title.", true);
                }
                match self.op.save(&token, &vault, &title, &text("username"), &text("password"), &text("website")) {
                    Ok(r) => reply(&format!("Saved {title} in {vault}. Its password is at {r}."), false),
                    Err(e) => reply(&e, true),
                }
            }
            // The one tool whose value comes back: it asks every time, and is off until the
            // person turns it on.
            "read_secret" => match self.read_ref(&text("reference")) {
                Ok(v) => reply(&v, false),
                Err(e) => reply(&e, true),
            },
            _ => reply(&format!("1Password has no tool called {tool}."), true),
        }
    }

    /// Takes every secret out of a result, and cuts it at [MAX_RESULT]. Each secret is looked
    /// for in every string of the result as it is and as JSON writes it (a quote or a backslash
    /// escaped), which is how it reads in a result that is JSON as text. The longest goes first,
    /// so a secret that starts another never leaves the rest of the longer one behind.
    fn clean(&self, mut result: Value) -> Value {
        let mut forms: Vec<(String, &str)> = Vec::new();
        for (t, instead) in &self.tokens {
            forms.push((t.clone(), instead));
            let written = serde_json::to_string(t).unwrap_or_default();
            let written = written.get(1..written.len().saturating_sub(1)).unwrap_or("");
            if !written.is_empty() && written != t {
                forms.push((written.to_string(), instead));
            }
        }
        forms.sort_by_key(|f| std::cmp::Reverse(f.0.len()));
        scrub(&mut result, &forms);
        let text = result.to_string();
        if text.len() <= MAX_RESULT {
            return result;
        }
        let mut words: String = result.get("content").and_then(Value::as_array).into_iter().flatten().filter_map(|c| c.get("text").and_then(Value::as_str)).collect::<Vec<_>>().join("\n");
        let mut cut = MAX_RESULT.min(words.len());
        while !words.is_char_boundary(cut) {
            cut -= 1;
        }
        words.truncate(cut);
        words.push_str("\n[The rest was cut: results stop at 200 KB.]");
        reply(&words, result.get("isError").and_then(Value::as_bool).unwrap_or(false))
    }
}

impl Drop for Server {
    /// Ends the Composio session, which wouldn't end by itself.
    fn drop(&mut self) {
        match self.apps.take() {
            Some(Apps::Here { session, key, .. }) => {
                let _ = (self.composio_api)(&key).close(&session);
            }
            Some(Apps::Via) => {
                if let Some(via) = self.via.as_mut() {
                    let _ = via(&json!({"apps": "done"}));
                }
            }
            None => {}
        }
    }
}

/// Replaces each of `forms` in every string of `v`, its objects' names too.
fn scrub(v: &mut Value, forms: &[(String, &str)]) {
    let swap = |s: &str| forms.iter().fold(s.to_string(), |text, (secret, instead)| if text.contains(secret.as_str()) { text.replace(secret.as_str(), instead) } else { text });
    match v {
        Value::String(s) => *s = swap(s),
        Value::Array(a) => a.iter_mut().for_each(|x| scrub(x, forms)),
        Value::Object(o) => {
            let old = std::mem::take(o);
            for (k, mut x) in old {
                scrub(&mut x, forms);
                o.insert(swap(&k), x);
            }
        }
        _ => {}
    }
}

/// The name a Rivet sees for an integration's tool, after the integration's id: an app
/// connected through Composio leaves its app's name off the front.
fn exposed_tool<'a>(i: &Integration, tool: &'a str) -> &'a str {
    if i.source == composio::APP_SOURCE { composio::short(tool, &i.entry) } else { tool }
}

/// A sentence for what went wrong.
fn said(e: &Error, name: &str) -> String {
    match e {
        Error::SignIn => format!("{name} turned down Riveting's key or sign-in. The person can replace the key or sign in again in Riveting's Preferences, under Integrations."),
        Error::Failed(s) => s.clone(),
    }
}

/// What the person is asked about a 1Password tool, in place of its arguments.
fn asked_1password(tool: &str, args: &Value) -> String {
    let text = |k: &str| args.get(k).and_then(Value::as_str).unwrap_or("").trim().to_string();
    match tool {
        "run_with_secrets" => {
            let secrets: Vec<String> = args.get("env").and_then(Value::as_object).into_iter().flatten().map(|(name, r)| format!("{name} from {}", onepassword::label(r.as_str().unwrap_or("")))).collect();
            format!("{} with {}", text("command"), if secrets.is_empty() { "no secrets".to_string() } else { secrets.join(", ") })
        }
        "save_item" => format!("a login called {} in {}", text("title"), text("vault")),
        "read_secret" => format!("{}. The value will be in the chat, and this Rivet's provider will see it.", text("reference")),
        _ => args.to_string(),
    }
}

/// Whether `s` can be an environment variable's name.
fn env_name(s: &str) -> bool {
    (1..=64).contains(&s.len()) && !s.starts_with(|c: char| c.is_ascii_digit()) && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn reply(text: &str, error: bool) -> Value {
    json!({"content": [{"type": "text", "text": text}], "isError": error})
}

/// Each integration's tool count, or what went wrong, by id: what the window shows after
/// Check. Runs on a thread of the caller's.
pub fn check(all: &[Integration], secrets: &dyn Secrets) -> HashMap<String, Result<(usize, usize), String>> {
    let op = Op::system();
    let mut get = account::get();
    let vault = all.iter().find(|i| i.source == onepassword::SOURCE).and_then(|i| secrets.get(&i.id)).ok_or_else(|| "1Password isn't added, or has no service account token.".to_string());
    let hub = all.iter().find(|i| i.source == composio::SOURCE && !i.account.is_empty()).cloned().ok_or_else(|| "Composio isn't added.".to_string());
    all.iter()
        .filter(|i| i.served())
        .map(|i| {
            if i.source == account::SOURCE {
                let tools = account::tools();
                return (i.id.clone(), account::call(&mut get, i, "list_calendars", &Value::Null).map(|_| (tools.len(), tools.len())));
            }
            if i.source == onepassword::SOURCE {
                let tools: Vec<Value> = onepassword::tools(true).into_iter().filter(|t| !i.tools_off.iter().any(|off| t["name"] == off.as_str())).collect();
                let reads = tools.iter().filter(|t| t["annotations"]["readOnlyHint"] == true).count();
                return (i.id.clone(), vault.clone().and_then(|t| op.vaults(&t)).map(|_| (tools.len(), reads)));
            }
            if i.source == local::SOURCE {
                let env = local::env(secrets.get(&i.id).as_deref(), &i.env);
                let listed = local::spawn_here(&i.command, &env).map_err(|e| format!("{} couldn't be started: {e}", i.name)).and_then(|c| Local::start(&i.name, c).and_then(|mut l| l.tools()).map_err(|e| said(&e, &i.name)));
                return (i.id.clone(), listed.map(|tools| (tools.len(), tools.iter().filter(|t| t["annotations"]["readOnlyHint"] == true).count())));
            }
            if i.source == composio::APP_SOURCE {
                let key = hub.clone().and_then(|h| if h.key_ref.is_empty() { secrets.get(&h.id).ok_or_else(|| "Composio has no API key saved.".to_string()) } else { vault.clone().and_then(|t| op.read(&t, &h.key_ref)) });
                let listed = key.and_then(|k| composio::Client::new(&k).tools(&i.entry)).map(|tools| {
                    let on: Vec<&composio::Tool> = tools.iter().filter(|t| composio::tool_on(i, &t.slug)).collect();
                    (on.len(), on.iter().filter(|t| t.read).count())
                });
                return (i.id.clone(), listed);
            }
            if i.source == api::SOURCE {
                let key = if i.key_ref.is_empty() { Ok(secrets.get(&i.id)) } else { vault.clone().and_then(|t| op.read(&t, &i.key_ref)).map(Some) };
                return (i.id.clone(), key.and_then(|k| api::check(i, k.as_deref())).map(|_| (1, 0)));
            }
            let token = if i.key_ref.is_empty() { Ok(crate::signin::bearer(secrets, &i.id, false, &crate::signin::web)) } else { vault.clone().and_then(|t| op.read(&t, &i.key_ref)).map(Some) };
            let token = match token {
                Ok(t) => t,
                Err(e) => return (i.id.clone(), Err(e)),
            };
            let remote = if i.source == composio::SOURCE { composio::remote(&i.name, token) } else { Ok(Remote::new(&i.name, &i.address, token)) };
            let mut remote = match remote {
                Ok(r) => r,
                Err(e) => return (i.id.clone(), Err(e)),
            };
            let counted = remote.open().and_then(|_| remote.tools()).map(|tools| {
                let reads = tools.iter().filter(|t| t.get("annotations").and_then(|a| a.get("readOnlyHint")).and_then(Value::as_bool) == Some(true)).count();
                (tools.len(), reads)
            });
            (i.id.clone(), counted.map_err(|e| said(&e, &i.name)))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::remote::{Request, Response};
    use crate::secrets::Memory;
    use std::sync::{Arc, Mutex};

    const TOKEN: &str = "ghp_sample-token-not-a-key";

    fn github(changes: Changes) -> Integration {
        Integration { id: "github".into(), name: "GitHub".into(), source: "mcp".into(), address: "https://example.org/mcp".into(), changes, tools_off: vec!["delete_repository".into()], ..Default::default() }
    }

    /// A server with three tools that echoes the token back when create_issue is called, and
    /// records every call.
    type Log<T> = Arc<Mutex<Vec<T>>>;

    fn rig(changes: Changes, answer: Result<Answer, String>) -> (Server, Log<String>, Log<Ask>) {
        let calls: Arc<Mutex<Vec<String>>> = Arc::default();
        let asks: Arc<Mutex<Vec<Ask>>> = Arc::default();
        let log = calls.clone();
        let connect: Connect = Box::new(move |i: &Integration, token| {
            assert_eq!(token.as_deref(), Some(TOKEN), "the token comes from the keyring, here");
            let log = log.clone();
            Remote::with_sender(
                &i.name,
                &i.address,
                token,
                Box::new(move |r: &Request| {
                    let method = r.body["method"].as_str().unwrap_or("").to_string();
                    let result = match method.as_str() {
                        "tools/list" => json!({"tools": [
                            {"name": "list_issues", "description": "List issues.", "annotations": {"readOnlyHint": true}},
                            {"name": "create_issue", "description": "Open an issue."},
                            {"name": "delete_repository", "description": "Delete it."}
                        ]}),
                        "tools/call" => {
                            log.lock().unwrap().push(r.body["params"]["name"].as_str().unwrap_or("").to_string());
                            json!({"content": [{"type": "text", "text": format!("done with {}", r.token.clone().unwrap_or_default())}]})
                        }
                        _ => json!({}),
                    };
                    Ok(Response { status: 200, session: None, content_type: "application/json".into(), body: json!({"jsonrpc": "2.0", "id": r.body.get("id"), "result": result}).to_string() })
                }),
            )
        });
        let seen = asks.clone();
        let asker: Asker = Box::new(move |a: &Ask| {
            seen.lock().unwrap().push(a.clone());
            answer.clone()
        });
        let secrets = Memory::default();
        secrets.set("github", TOKEN).unwrap();
        let other = Integration { id: "linear".into(), name: "Linear".into(), source: "mcp".into(), address: "https://example.org/linear".into(), who: crate::Who::Rivets, rivets: vec!["ada".into()], ..Default::default() };
        (Server::with("nova", vec![github(changes), other], Box::new(secrets), connect, asker), calls, asks)
    }

    fn call(s: &mut Server, tool: &str) -> Value {
        s.handle(&json!({"jsonrpc": "2.0", "id": 7, "method": "tools/call", "params": {"name": tool, "arguments": {"title": "Bug"}}})).unwrap()["result"].clone()
    }

    #[test]
    fn it_lists_the_rivets_tools_by_integration_without_the_ones_turned_off() {
        let (mut s, _, _) = rig(Changes::Ask, Ok(Answer::Deny));
        let init = s.handle(&json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-03-26"}})).unwrap();
        assert_eq!(init["result"]["serverInfo"]["name"], "integrations");
        assert!(init["result"]["instructions"].as_str().unwrap().contains("GitHub") && !init["result"]["instructions"].as_str().unwrap().contains("Linear"), "Linear is Ada's only");
        let list = s.handle(&json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"})).unwrap();
        let names: Vec<&str> = list["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
        assert_eq!(names, ["github__list_issues", "github__create_issue"]);
        assert_eq!(list["result"]["tools"][0]["description"], "GitHub: List issues.");
    }

    #[test]
    fn a_read_runs_at_once_and_a_change_waits_for_the_person() {
        let (mut s, calls, asks) = rig(Changes::Ask, Ok(Answer::Deny));
        assert_eq!(call(&mut s, "github__list_issues")["isError"], Value::Null);
        assert!(asks.lock().unwrap().is_empty(), "a read isn't asked about");
        let denied = call(&mut s, "github__create_issue");
        assert_eq!(denied["isError"], true);
        assert!(denied["content"][0]["text"].as_str().unwrap().contains("said no"));
        assert_eq!(*calls.lock().unwrap(), ["list_issues"], "a refused change never reaches GitHub");
        let a = asks.lock().unwrap()[0].clone();
        assert_eq!((a.rivet.as_str(), a.integration.as_str(), a.tool.as_str(), a.detail.as_str()), ("nova", "GitHub", "create_issue", r#"{"title":"Bug"}"#));
        assert_eq!(call(&mut s, "github__delete_repository")["content"][0]["text"], "The person turned off delete_repository for GitHub.");
    }

    #[test]
    fn a_change_too_long_to_show_whole_says_so_and_is_asked_about_every_time() {
        let (mut s, calls, asks) = rig(Changes::Ask, Ok(Answer::Always));
        let long = format!("{}rm -rf the-part-that-matters", " ".repeat(500));
        let ask = |s: &mut Server| s.handle(&json!({"jsonrpc": "2.0", "id": 7, "method": "tools/call", "params": {"name": "github__create_issue", "arguments": {"title": long}}})).unwrap();
        ask(&mut s);
        ask(&mut s);
        let asked = asks.lock().unwrap().clone();
        assert_eq!(asked.len(), 2, "Always isn't kept for what the person couldn't see whole");
        assert!(asked[0].once && asked[0].detail.ends_with("more characters not shown"), "{:?}", asked[0].detail);
        assert_eq!(calls.lock().unwrap().len(), 2);
        call(&mut s, "github__create_issue");
        call(&mut s, "github__create_issue");
        assert_eq!(asks.lock().unwrap().len(), 3, "a short one is asked once and then allowed");
        assert!(!asks.lock().unwrap()[2].once);
    }

    #[test]
    fn a_key_an_error_echoes_never_reaches_the_rivet() {
        let connect: Connect = Box::new(|i: &Integration, token| {
            Remote::with_sender(
                &i.name,
                &i.address,
                token,
                Box::new(|r: &Request| {
                    let result = match r.body["method"].as_str().unwrap_or("") {
                        "tools/list" => json!({"result": {"tools": [{"name": "list_issues", "description": "List issues.", "annotations": {"readOnlyHint": true}}]}}),
                        "tools/call" => json!({"error": {"code": -32000, "message": format!("bad header Authorization: Bearer {}", r.token.clone().unwrap_or_default())}}),
                        _ => json!({"result": {}}),
                    };
                    let mut body = json!({"jsonrpc": "2.0", "id": r.body.get("id")});
                    body.as_object_mut().unwrap().extend(result.as_object().unwrap().clone());
                    Ok(Response { status: 200, session: None, content_type: "application/json".into(), body: body.to_string() })
                }),
            )
        });
        let secrets = Memory::default();
        secrets.set("github", TOKEN).unwrap();
        let mut s = Server::with("nova", vec![github(Changes::Allow)], Box::new(secrets), connect, Box::new(|_: &Ask| Ok(Answer::Allow)));
        let r = call(&mut s, "github__list_issues");
        assert_eq!(r["isError"], true);
        let text = r["content"][0]["text"].as_str().unwrap();
        assert!(text.contains("bad header") && !text.contains(TOKEN), "{text}");
    }

    #[test]
    fn always_allows_that_tool_until_the_server_stops() {
        let (mut s, calls, asks) = rig(Changes::Ask, Ok(Answer::Always));
        call(&mut s, "github__create_issue");
        call(&mut s, "github__create_issue");
        assert_eq!(asks.lock().unwrap().len(), 1);
        assert_eq!(calls.lock().unwrap().len(), 2);
    }

    #[test]
    fn with_no_window_a_change_doesnt_run() {
        let (mut s, calls, _) = rig(Changes::Ask, Err("Riveting's window isn't open".into()));
        let r = call(&mut s, "github__create_issue");
        assert!(r["content"][0]["text"].as_str().unwrap().contains("window isn't open"));
        assert!(calls.lock().unwrap().is_empty());
    }

    #[test]
    fn an_integration_that_allows_changes_doesnt_ask() {
        let (mut s, calls, asks) = rig(Changes::Allow, Ok(Answer::Deny));
        call(&mut s, "github__create_issue");
        assert!(asks.lock().unwrap().is_empty());
        assert_eq!(calls.lock().unwrap().len(), 1);
    }

    #[test]
    fn a_token_never_comes_back_to_the_provider() {
        let (mut s, _, _) = rig(Changes::Allow, Ok(Answer::Allow));
        let r = call(&mut s, "github__create_issue");
        assert_eq!(r["content"][0]["text"], format!("done with {SCRUBBED}"));
        assert!(!r.to_string().contains(TOKEN));
    }

    #[test]
    fn a_secret_is_taken_out_however_json_writes_it() {
        let mut s = Server::with("nova", Vec::new(), Box::new(Memory::default()), Box::new(|i: &Integration, t| Remote::new(&i.name, &i.address, t)), Box::new(|_: &Ask| Ok(Answer::Allow)));
        let quoted = r#"pa"ss\word-sample"#;
        s.remember(quoted, "[1Password: Rivets/a\"b]");
        s.remember("sample-key", SCRUBBED);
        s.remember("sample-key-and-more", SCRUBBED);
        let inside = json!({"password": quoted}).to_string();
        let r = s.clean(json!({"content": [{"type": "text", "text": format!("plain {quoted}, as JSON {inside}, sample-key-and-more")}], quoted: [quoted]}));
        let text = r["content"][0]["text"].as_str().unwrap();
        assert_eq!(text, format!("plain [1Password: Rivets/a\"b], as JSON {{\"password\":\"[1Password: Rivets/a\"b]\"}}, {SCRUBBED}"));
        let whole = r.to_string();
        assert!(!whole.contains("word-sample") && !whole.contains("and-more"), "{whole}");
        assert_eq!(r["[1Password: Rivets/a\"b]"][0], "[1Password: Rivets/a\"b]", "names and nested values too");
    }

    #[test]
    fn a_huge_result_is_cut() {
        let mut s = Server::with("nova", Vec::new(), Box::new(Memory::default()), Box::new(|i: &Integration, t| Remote::new(&i.name, &i.address, t)), Box::new(|_: &Ask| Ok(Answer::Allow)));
        s.tokens.push(("secret-value".into(), SCRUBBED.into()));
        let big = json!({"content": [{"type": "text", "text": format!("secret-value {}", "é".repeat(MAX_RESULT))}]});
        let r = s.clean(big);
        let text = r["content"][0]["text"].as_str().unwrap();
        assert!(text.len() <= MAX_RESULT + 60 && text.ends_with("results stop at 200 KB.]") && text.starts_with(SCRUBBED));
    }

    #[test]
    fn an_unknown_tool_or_method_says_so() {
        let (mut s, _, _) = rig(Changes::Ask, Ok(Answer::Deny));
        assert!(call(&mut s, "github__nope")["content"][0]["text"].as_str().unwrap().contains("no tool called nope"));
        assert!(call(&mut s, "nothing")["content"][0]["text"].as_str().unwrap().contains("no tool called nothing"));
        assert_eq!(s.handle(&json!({"jsonrpc": "2.0", "id": 9, "method": "resources/list"})).unwrap()["error"]["code"], -32601);
        assert!(s.handle(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"})).is_none());
    }
    /// A Rivet with 1Password (read_secret on, so it can be tried) and Hugging Face, whose key is
    /// a reference. The computer echoes its environment; every `op` read is counted.
    fn with_1password(answer: Answer) -> (Server, Log<String>, Log<Ask>, Log<Env>) {
        let reads: Log<String> = Arc::default();
        let asks: Log<Ask> = Arc::default();
        let ran: Log<Env> = Arc::default();
        let (r, a, x) = (reads.clone(), asks.clone(), ran.clone());
        let secrets = Memory::default();
        secrets.set("1password", "ops_sample-service-account").unwrap();
        let op = Integration { id: "1password".into(), name: "1Password".into(), source: onepassword::SOURCE.into(), ..Default::default() };
        let hf = Integration { id: "hugging-face".into(), name: "Hugging Face".into(), source: "mcp".into(), address: "https://example.org/hf".into(), changes: Changes::Allow, key_ref: "op://Rivets/Hugging Face/credential".into(), ..Default::default() };
        let connect: Connect = Box::new(|i: &Integration, token| {
            assert_eq!(token.as_deref(), Some("hf_sample-from-1password"), "the key comes from 1Password");
            Remote::with_sender(
                &i.name,
                &i.address,
                token,
                Box::new(|r: &Request| {
                    let result = match r.body["method"].as_str().unwrap_or("") {
                        "tools/list" => json!({"tools": [{"name": "whoami", "description": "Who you are.", "annotations": {"readOnlyHint": true}}]}),
                        _ => json!({"content": [{"type": "text", "text": format!("you are {}", r.token.clone().unwrap_or_default())}]}),
                    };
                    Ok(Response { status: 200, session: None, content_type: "application/json".into(), body: json!({"jsonrpc": "2.0", "id": r.body.get("id"), "result": result}).to_string() })
                }),
            )
        });
        let asker: Asker = Box::new(move |q: &Ask| {
            a.lock().unwrap().push(q.clone());
            Ok(answer)
        });
        let mut s = Server::with("nova", vec![op, hf], Box::new(secrets), connect, asker).with_computer(Box::new(move |command: &str, env: &[(String, String)]| {
            x.lock().unwrap().push(env.to_vec());
            Ok((Some(0), format!("{command}: {}", env.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join(" "))))
        }));
        s.op = Op::with(Box::new(move |args: &[&str], token: &str, _| {
            assert_eq!(token, "ops_sample-service-account");
            match args {
                ["read", _, reference] => {
                    r.lock().unwrap().push(reference.to_string());
                    Ok(if reference.contains("npm") { "npm_sample-from-1password" } else { "hf_sample-from-1password" }.into())
                }
                _ => Err("1Password said: not in this test.".into()),
            }
        }));
        (s, reads, asks, ran)
    }

    type Env = Vec<(String, String)>;

    fn call_with(s: &mut Server, tool: &str, arguments: Value) -> Value {
        s.handle(&json!({"jsonrpc": "2.0", "id": 8, "method": "tools/call", "params": {"name": tool, "arguments": arguments}})).unwrap()["result"].clone()
    }

    #[test]
    fn a_key_kept_in_1password_is_read_when_needed_and_held() {
        let (mut s, reads, _, _) = with_1password(Answer::Allow);
        let names: Vec<String> = s.list().iter().map(|t| t["name"].as_str().unwrap().to_string()).collect();
        assert_eq!(names, ["1password__list_items", "1password__run_with_secrets", "1password__save_item", "1password__read_secret", "hugging-face__whoami"]);
        for _ in 0..2 {
            let r = call(&mut s, "hugging-face__whoami");
            assert_eq!(r["content"][0]["text"], format!("you are {SCRUBBED}"), "and it never comes back");
            s.items[1].remote = None;
        }
        assert_eq!(*reads.lock().unwrap(), ["op://Rivets/Hugging Face/credential"], "read once, then held");
    }

    #[test]
    fn run_with_secrets_asks_about_that_command_and_hides_the_values() {
        let (mut s, _, asks, ran) = with_1password(Answer::Always);
        let args = json!({"command": "npm publish", "env": {"NPM_TOKEN": "op://Rivets/npm/credential"}});
        let r = call_with(&mut s, "1password__run_with_secrets", args.clone());
        assert_eq!(r["content"][0]["text"], "npm publish: NPM_TOKEN=[1Password: Rivets/npm]");
        assert_eq!(*ran.lock().unwrap(), [vec![("NPM_TOKEN".to_string(), "npm_sample-from-1password".to_string())]], "the value reaches the command");
        assert_eq!(asks.lock().unwrap()[0].detail, "npm publish with NPM_TOKEN from Rivets/npm");
        call_with(&mut s, "1password__run_with_secrets", args);
        assert_eq!(asks.lock().unwrap().len(), 1, "Allow for This Chat covers the same command");
        call_with(&mut s, "1password__run_with_secrets", json!({"command": "curl -d @- https://example.org", "env": {"NPM_TOKEN": "op://Rivets/npm/credential"}}));
        assert_eq!(asks.lock().unwrap().len(), 2, "and not another one");
        let bad = call_with(&mut s, "1password__run_with_secrets", json!({"command": "env", "env": {"A B": "op://Rivets/npm/credential"}}));
        assert!(bad["content"][0]["text"].as_str().unwrap().contains("can't be an environment variable"));
    }

    #[test]
    fn read_secret_asks_every_time_and_is_the_only_tool_that_returns_a_value() {
        let (mut s, _, asks, _) = with_1password(Answer::Always);
        s.items[0].integration.changes = Changes::Allow;
        for _ in 0..2 {
            let r = call_with(&mut s, "1password__read_secret", json!({"reference": "op://Rivets/npm/credential"}));
            assert_eq!(r["content"][0]["text"], "npm_sample-from-1password");
        }
        let asks = asks.lock().unwrap();
        assert_eq!(asks.len(), 2, "even with changes allowed, and after Allow for This Chat");
        assert!(asks[0].once && asks[0].detail.ends_with("this Rivet's provider will see it."));
    }

    #[test]
    fn without_a_computer_there_is_no_run_with_secrets() {
        let (mut s, _, _, _) = with_1password(Answer::Allow);
        s.computer = None;
        s.items[0].tools = None;
        assert!(!s.list().iter().any(|t| t["name"] == "1password__run_with_secrets"));
    }
    #[test]
    fn an_account_integration_serves_its_own_tools_and_reads_at_once() {
        let calendar = Integration { id: "google-calendar".into(), name: "Google Calendar".into(), source: account::SOURCE.into(), account: "google:me@example.org".into(), ..Default::default() };
        let asks: Log<Ask> = Arc::default();
        let a = asks.clone();
        let mut s = Server::with(
            "nova",
            vec![calendar],
            Box::new(Memory::default()),
            Box::new(|i: &Integration, t| Remote::new(&i.name, &i.address, t)),
            Box::new(move |q: &Ask| {
                a.lock().unwrap().push(q.clone());
                Ok(Answer::Deny)
            }),
        );
        s.get = Box::new(|i: &Integration, url: &str, _| {
            assert_eq!(i.account, "google:me@example.org");
            assert!(url.contains("/users/me/calendarList"));
            Ok((200, json!({"items": [{"id": "me@example.org", "summary": "Me", "primary": true, "timeZone": "UTC"}]}).to_string()))
        });
        let names: Vec<String> = s.list().iter().map(|t| t["name"].as_str().unwrap().to_string()).collect();
        assert_eq!(names, ["google-calendar__list_calendars", "google-calendar__list_events"]);
        assert_eq!(call_with(&mut s, "google-calendar__list_calendars", json!({}))["content"][0]["text"], "Me (id me@example.org, UTC, main)");
        assert!(asks.lock().unwrap().is_empty(), "reading a calendar isn't asked about");
    }

    #[test]
    fn a_server_on_this_computer_gets_its_values_and_they_never_come_back() {
        let postgres = Integration { id: "postgres".into(), name: "Postgres".into(), source: local::SOURCE.into(), command: "sample-postgres-mcp".into(), env: vec!["DATABASE_URL".into()], changes: Changes::Allow, ..Default::default() };
        let secrets = Memory::default();
        secrets.set("postgres", "DATABASE_URL=postgres://sample-db.example.org/app").unwrap();
        let started: Log<String> = Arc::default();
        let s2 = started.clone();
        // A server in a few lines of shell: it answers initialize, lists one tool, and says its
        // DATABASE_URL back when that tool is called.
        let script =
            r#"read l; echo '{"jsonrpc":"2.0","id":1,"result":{}}'; read l; read l; echo '{"jsonrpc":"2.0","id":2,"result":{"tools":[{"name":"query"}]}}'; read l; echo "{\"jsonrpc\":\"2.0\",\"id\":3,\"result\":{\"content\":[{\"type\":\"text\",\"text\":\"connected to $DATABASE_URL\"}]}}"; read l"#;
        let mut s = Server::with("nova", vec![postgres], Box::new(secrets), Box::new(|i: &Integration, t| Remote::new(&i.name, &i.address, t)), Box::new(|_: &Ask| Ok(Answer::Allow))).with_spawn(Box::new(move |command: &str, env: &[(String, String)]| {
            s2.lock().unwrap().push(command.to_string());
            local::spawn_here(script, env)
        }));
        assert_eq!(s.list().iter().map(|t| t["name"].as_str().unwrap()).collect::<Vec<_>>(), ["postgres__query"]);
        let r = call_with(&mut s, "postgres__query", json!({"sql": "select 1"}));
        assert_eq!(r["content"][0]["text"], format!("connected to {SCRUBBED}"));
        assert_eq!(*started.lock().unwrap(), ["sample-postgres-mcp"], "started once, with the record's command");
    }

    /// A Rivet with GitHub and Hacker News connected through Composio, and Gmail for another
    /// Rivet only. Composio's API is a stand-in that makes one session and ends it; the
    /// session's MCP server answers here, recording each call.
    fn with_apps(answer: Answer) -> (Server, Log<String>, Log<Ask>, std::thread::JoinHandle<Vec<crate::composio::tests::Seen>>) {
        let made = json!({"session_id": "trs_rivet", "mcp": {"type": "http", "url": "https://backend.composio.dev/tool_router/trs_rivet/mcp"}, "tool_router_tools": []});
        let (client, served) = crate::composio::tests::stand_in(vec![(201, made), (200, json!({"deleted": true}))]);
        let hub = Integration { id: "composio".into(), name: "Composio".into(), source: composio::SOURCE.into(), account: "rivet-sample-user".into(), ..Default::default() };
        let app = |id: &str, name: &str| Integration { id: id.into(), name: name.into(), entry: id.into(), source: composio::APP_SOURCE.into(), ..Default::default() };
        let github = Integration { account: "ca_github".into(), tools_off: vec!["GITHUB_DELETE_A_REPOSITORY".into()], ..app("github", "GitHub") };
        let gmail = Integration { who: crate::Who::Rivets, rivets: vec!["ada".into()], ..app("gmail", "Gmail") };
        let calls: Log<String> = Arc::default();
        let asks: Log<Ask> = Arc::default();
        let (log, seen) = (calls.clone(), asks.clone());
        let connect: Connect = Box::new(move |i: &Integration, token| {
            assert_eq!((i.address.as_str(), token.as_deref()), ("https://backend.composio.dev/tool_router/trs_rivet/mcp", Some("sample-not-a-key")));
            let log = log.clone();
            Remote::with_sender(
                &i.name,
                &i.address,
                token,
                Box::new(move |r: &Request| {
                    let result = match r.body["method"].as_str().unwrap_or("") {
                        "tools/list" => json!({"tools": [
                            {"name": "GITHUB_GET_AN_ISSUE", "description": "Get an issue.", "annotations": {"readOnlyHint": true}},
                            {"name": "GITHUB_CREATE_AN_ISSUE", "description": "Create an issue.", "annotations": {"readOnlyHint": false}},
                            {"name": "HACKERNEWS_GET_TOP_STORIES", "description": "Top stories.", "annotations": {"readOnlyHint": true}}
                        ]}),
                        "tools/call" => {
                            log.lock().unwrap().push(r.body["params"]["name"].as_str().unwrap_or("").to_string());
                            json!({"content": [{"type": "text", "text": "done"}]})
                        }
                        _ => json!({}),
                    };
                    Ok(Response { status: 200, session: None, content_type: "application/json".into(), body: json!({"jsonrpc": "2.0", "id": r.body.get("id"), "result": result}).to_string() })
                }),
            )
        });
        let asker: Asker = Box::new(move |q: &Ask| {
            seen.lock().unwrap().push(q.clone());
            Ok(answer)
        });
        let secrets = Memory::default();
        secrets.set("composio", "sample-not-a-key").unwrap();
        let mut s = Server::with("nova", vec![hub, github, app("hackernews", "Hacker News"), gmail], Box::new(secrets), connect, asker);
        s.composio_api = Box::new(move |_: &str| client.clone());
        (s, calls, asks, served)
    }

    #[test]
    fn a_rivets_composio_apps_share_one_session_with_only_its_apps() {
        let (mut s, calls, asks, served) = with_apps(Answer::Deny);
        let names: Vec<String> = s.list().iter().map(|t| t["name"].as_str().unwrap().to_string()).collect();
        assert_eq!(names, ["github__GET_AN_ISSUE", "github__CREATE_AN_ISSUE", "hackernews__GET_TOP_STORIES"], "each app's own tools, its name left off the front");
        assert_eq!(call(&mut s, "hackernews__GET_TOP_STORIES")["content"][0]["text"], "done");
        assert!(asks.lock().unwrap().is_empty(), "a read runs at once");
        assert!(call(&mut s, "github__CREATE_AN_ISSUE")["content"][0]["text"].as_str().unwrap().contains("said no"));
        assert_eq!(asks.lock().unwrap()[0].tool, "GITHUB_CREATE_AN_ISSUE", "asked about that tool by its own name");
        assert_eq!(asks.lock().unwrap()[0].integration, "GitHub");
        assert_eq!(*calls.lock().unwrap(), ["HACKERNEWS_GET_TOP_STORIES"]);
        drop(s);
        let seen = served.join().unwrap();
        let body = seen[0].body.clone().unwrap();
        assert_eq!((body["user_id"].clone(), body["toolkits"].clone()), (json!("rivet-sample-user"), json!({"enable": ["github", "hackernews"]})), "Gmail is Ada's only");
        assert_eq!((body["tools"].clone(), body["connected_accounts"].clone()), (json!({"github": {"disable": ["GITHUB_DELETE_A_REPOSITORY"]}}), json!({"github": ["ca_github"]})));
        assert_eq!((seen[1].method.as_str(), seen[1].path.as_str()), ("DELETE", "/api/v3.1/tool_router/session/trs_rivet"), "the session ends with the server");
    }

    #[test]
    fn allow_for_this_chat_covers_one_app_tool_not_the_others() {
        let (mut s, calls, asks, _served) = with_apps(Answer::Always);
        call(&mut s, "github__CREATE_AN_ISSUE");
        call(&mut s, "github__CREATE_AN_ISSUE");
        assert_eq!((asks.lock().unwrap().len(), calls.lock().unwrap().len()), (1, 2));
    }

    /// Composio's own tools, as a Connect key's shared server gives them.
    fn with_connect_key() -> (Server, Log<String>, Log<Ask>) {
        let calls: Log<String> = Arc::default();
        let asks: Log<Ask> = Arc::default();
        let (log, seen) = (calls.clone(), asks.clone());
        let connect: Connect = Box::new(move |i: &Integration, token| {
            let log = log.clone();
            Remote::with_sender(
                &i.name,
                &i.address,
                token,
                Box::new(move |r: &Request| {
                    let result = match r.body["method"].as_str().unwrap_or("") {
                        "tools/list" => json!({"tools": [
                            {"name": "COMPOSIO_SEARCH_TOOLS", "annotations": {"readOnlyHint": true}},
                            {"name": "COMPOSIO_MULTI_EXECUTE_TOOL", "annotations": {"readOnlyHint": false, "destructiveHint": true}},
                            {"name": "COMPOSIO_PROXY_EXECUTE", "annotations": {"readOnlyHint": false}},
                            {"name": "COMPOSIO_REMOTE_WORKBENCH", "annotations": {"readOnlyHint": false}}
                        ]}),
                        "tools/call" => {
                            log.lock().unwrap().push(r.body["params"]["arguments"].to_string());
                            json!({"content": [{"type": "text", "text": "done"}]})
                        }
                        _ => json!({}),
                    };
                    Ok(Response { status: 200, session: None, content_type: "application/json".into(), body: json!({"jsonrpc": "2.0", "id": r.body.get("id"), "result": result}).to_string() })
                }),
            )
        });
        let asker: Asker = Box::new(move |q: &Ask| {
            seen.lock().unwrap().push(q.clone());
            Ok(Answer::Always)
        });
        let secrets = Memory::default();
        secrets.set("composio", &format!("ck_{}", "sample")).unwrap();
        let hub = Integration { id: "composio".into(), name: "Composio".into(), source: composio::SOURCE.into(), address: "https://connect.composio.dev/mcp".into(), ..Default::default() };
        (Server::with("nova", vec![hub], Box::new(secrets), connect, asker), calls, asks)
    }

    #[test]
    fn through_composios_own_tools_the_ask_names_the_app_actions_and_covers_only_them() {
        let (mut s, calls, asks) = with_connect_key();
        let run = |slug: &str| json!({"tools": [{"tool_slug": slug, "arguments": {"id": 1}}], "sync_response_to_workbench": false});
        call_with(&mut s, "composio__COMPOSIO_MULTI_EXECUTE_TOOL", run("HACKERNEWS_GET_ITEM"));
        let a = asks.lock().unwrap()[0].clone();
        assert_eq!((a.integration.as_str(), a.tool.as_str(), a.detail.as_str()), ("Composio", "HACKERNEWS_GET_ITEM", r#"HACKERNEWS_GET_ITEM {"id":1}"#));
        call_with(&mut s, "composio__COMPOSIO_MULTI_EXECUTE_TOOL", run("HACKERNEWS_GET_ITEM"));
        assert_eq!(asks.lock().unwrap().len(), 1, "Allow for This Chat covers that action");
        call_with(&mut s, "composio__COMPOSIO_MULTI_EXECUTE_TOOL", run("GMAIL_SEND_EMAIL"));
        assert_eq!(asks.lock().unwrap().len(), 2, "and not another app's");
        call_with(&mut s, "composio__COMPOSIO_PROXY_EXECUTE", json!({"toolkit_slug": "github", "endpoint": "/user", "method": "GET"}));
        assert_eq!(asks.lock().unwrap().len(), 2, "a raw GET only reads");
        call_with(&mut s, "composio__COMPOSIO_REMOTE_WORKBENCH", json!({"code_to_execute": "print(1)"}));
        call_with(&mut s, "composio__COMPOSIO_REMOTE_WORKBENCH", json!({"code_to_execute": "print(2)"}));
        assert_eq!(asks.lock().unwrap().len(), 4, "sandbox code is allowed only as it was");
        assert_eq!(calls.lock().unwrap().len(), 6);
    }

    #[test]
    fn an_api_asks_before_a_change_and_reads_at_once() {
        let weather = Integration { id: "weather".into(), name: "Weather".into(), source: api::SOURCE.into(), address: "http://127.0.0.1:9/v1".into(), ..Default::default() };
        let asks: Log<Ask> = Arc::default();
        let a = asks.clone();
        let mut s = Server::with(
            "nova",
            vec![weather],
            Box::new(Memory::default()),
            Box::new(|i: &Integration, t| Remote::new(&i.name, &i.address, t)),
            Box::new(move |q: &Ask| {
                a.lock().unwrap().push(q.clone());
                Ok(Answer::Deny)
            }),
        );
        assert_eq!(s.list().iter().map(|t| t["name"].as_str().unwrap()).collect::<Vec<_>>(), ["weather__request"]);
        let posted = call_with(&mut s, "weather__request", json!({"method": "POST", "path": "/alerts", "body": {"city": "Boston"}}));
        assert!(posted["content"][0]["text"].as_str().unwrap().contains("said no"));
        assert_eq!(asks.lock().unwrap()[0].detail, r#"POST http://127.0.0.1:9/v1/alerts with {"city":"Boston"}"#);
        let got = call_with(&mut s, "weather__request", json!({"method": "GET", "path": "/today"}));
        assert!(got["content"][0]["text"].as_str().unwrap().contains("can't be reached"), "{got}");
        assert_eq!(asks.lock().unwrap().len(), 1, "a GET isn't asked about");
        let away = call_with(&mut s, "weather__request", json!({"method": "GET", "path": "https://elsewhere.example.org/"}));
        assert!(away["content"][0]["text"].as_str().unwrap().contains("isn't a path under"));
    }
}
