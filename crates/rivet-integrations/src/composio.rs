//! Composio, on the person's own account: their Composio key opens Composio's tool router, whose
//! MCP server then gives a Rivet Composio's toolkits (Gmail, Slack, Notion and the rest),
//! connecting each app the first time a Rivet needs it. A project API key opens a session on
//! Composio's API; a Connect key opens Composio's shared server ([`Kind`]). No Rivetsoft account is
//! involved, and the calls count against the person's own Composio plan.
//!
//! [`Client`] is the rest of Composio's API that Riveting uses, written from Composio's own
//! reference (docs.composio.dev) and reached through `curl` with the key on standard input: the
//! list of apps, a session held to the apps chosen, a link that connects an app in the browser,
//! and a person's connected accounts. The person is a parameter of every call, so a server with
//! one key keeps each of its people apart. [triggers] is the part of it that sends a person's
//! app events on to a server.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::{Value, json};

use crate::remote::{Remote, SECONDS};

pub mod triggers;

/// The source name in an integration's record.
pub const SOURCE: &str = "composio";
/// The source name of one app connected through Composio, an integration of its own. Its key is
/// Composio's integration's, and its `entry` is the app's slug.
pub const APP_SOURCE: &str = "composio-app";
/// The most tools an app gives a Rivet before only chosen ones do: GitHub alone has over 1300,
/// and a session's tool list takes at most 1000 across its apps.
pub const MANY: usize = 100;
/// Composio's tools that run its actions: a list of an app's actions, and a raw request.
pub const RUN: &str = "COMPOSIO_MULTI_EXECUTE_TOOL";
pub const PROXY: &str = "COMPOSIO_PROXY_EXECUTE";
/// Composio's own tools that connect an app from a chat.
pub const CONNECTING: &[&str] = &["COMPOSIO_MANAGE_CONNECTIONS", "COMPOSIO_WAIT_FOR_CONNECTIONS"];
/// Composio's sandbox: code there can run any app's actions in one call, so Riveting can't ask
/// about each one.
pub const SANDBOX: &[&str] = &["COMPOSIO_REMOTE_BASH_TOOL", "COMPOSIO_REMOTE_WORKBENCH"];
/// Composio's skills: steps saved in the person's Composio organization.
pub const SKILLS: &[&str] = &["COMPOSIO_SEARCH_SKILLS", "COMPOSIO_USE_SKILL", "COMPOSIO_MANAGE_SKILL"];
/// Off when Composio is added, until the person turns them on.
pub const OFF_AT_FIRST: &[&str] = SANDBOX;
/// Composio's API, version 3.1.
const API: &str = "https://backend.composio.dev/api/v3.1";
/// The header Composio's API takes a project key in.
pub const KEY_HEADER: &str = "x-api-key";
/// The header Composio's shared server takes a Connect key in.
pub const CONNECT_HEADER: &str = "x-consumer-api-key";
/// Composio Connect: the one MCP server every Connect key reaches, with the apps its owner
/// connected at Composio. <https://docs.composio.dev/docs/composio-connect>
const CONNECT: &str = "https://connect.composio.dev/mcp";
/// What a call that only a project key can make says when the key is a Connect key.
const NEEDS_PROJECT_KEY: &str = "This needs a project API key, and the Composio key saved is a Connect key. Make a project API key in Composio's developer dashboard, under Settings, and add it.";

/// The two kinds of key Composio gives out. They open different doors and share no connected
/// apps: <https://docs.composio.dev/reference/authenticating-to-composio>
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A Connect key, which a person copies from AI Clients in Composio's dashboard. It reaches
    /// Composio's shared MCP server and nothing else.
    Connect,
    /// A project API key, from a project's settings in the developer dashboard. It reaches
    /// Composio's API: sessions, the app list, connect links and connected accounts.
    Project,
}

/// Which kind `key` is, told from how it starts: a Connect key starts `ck_`, and anything else
/// is taken for a project key, so Composio itself answers for a key that is neither.
pub fn kind(key: &str) -> Kind {
    if key.trim_start().starts_with("ck_") { Kind::Connect } else { Kind::Project }
}

/// The header `key` goes in at its MCP server.
pub fn header(key: &str) -> &'static str {
    match kind(key) {
        Kind::Connect => CONNECT_HEADER,
        Kind::Project => KEY_HEADER,
    }
}
/// Who the person was to Composio before each person had an id of their own ([new_user]). An
/// integration added then keeps it, so its connected apps stay connected.
pub const USER: &str = "rivet";

/// A new Composio user id for a person: random, so it says nothing about them, and never
/// [USER], which every earlier install shared.
pub fn new_user() -> String {
    let mut b = [0u8; 10];
    let read = std::fs::File::open("/dev/urandom").and_then(|mut f| std::io::Read::read_exact(&mut f, &mut b)).is_ok();
    if !read {
        use std::hash::{BuildHasher, Hasher};
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        h.write_u32(std::process::id());
        b[..8].copy_from_slice(&h.finish().to_le_bytes());
    }
    format!("rivet-{}", b.iter().map(|x| format!("{x:02x}")).collect::<String>())
}

/// The MCP server `key` opens. For a project key that is a new session for [`USER`], open to
/// every app; for a Connect key it is Composio's shared server, which takes the key in
/// [`CONNECT_HEADER`]. This is the one Composio integration of today; [`Client::open`] is a session for a
/// person held to the apps chosen.
pub fn session(key: &str) -> Result<String, String> {
    // A Connect key has one server and no sessions to make.
    if kind(key) == Kind::Connect {
        return Ok(CONNECT.to_string());
    }
    let (status, body) = Client::new(key).send("POST", "/tool_router/session", Some(&json!({ "user_id": USER })))?;
    address(status, &body)
}

/// The MCP server's address in a session Composio made, or what went wrong, in words.
fn address(status: u16, body: &str) -> Result<String, String> {
    made(&answer(status, body)?).map(|s| s.address)
}

/// What Composio answered, read, or what went wrong, in words. Composio's own sentence about a
/// request it turned down comes after ours, since it names the app or the field.
fn answer(status: u16, body: &str) -> Result<Value, String> {
    match status {
        200 | 201 => serde_json::from_str(body).map_err(|_| "Composio sent an answer Riveting can't read.".to_string()),
        401 | 403 => Err("Composio turned the API key down. Make a new one in Composio's dashboard and add it again.".into()),
        429 => Err("Composio says too many requests for now. Try again in a minute.".into()),
        400 | 404 | 409 | 422 => {
            let said = serde_json::from_str::<Value>(body).ok().and_then(|v| v["error"]["message"].as_str().map(tidy)).filter(|m| !m.is_empty());
            Err(match said {
                Some(m) => format!("Composio turned that down ({status}): {}", m.chars().take(200).collect::<String>()),
                None => format!("Composio answered with an error ({status})."),
            })
        }
        s => Err(format!("Composio answered with an error ({s}).")),
    }
}

/// Text on one line, with single spaces.
fn tidy(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A session as Composio's answer gives it.
fn made(v: &Value) -> Result<Session, String> {
    let address = v["mcp"]["url"].as_str().filter(|u| u.starts_with("https://")).ok_or_else(|| "Composio's answer had no MCP server in it.".to_string())?;
    let tools = v["tool_router_tools"].as_array().map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default();
    Ok(Session { id: v["session_id"].as_str().unwrap_or_default().to_string(), address: address.to_string(), tools })
}

/// An app at Composio, which Composio calls a toolkit.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Toolkit {
    /// Composio's name for it in addresses and requests (`gmail`).
    pub slug: String,
    /// Its name as a person reads it (`Gmail`).
    pub name: String,
    /// The product it belongs to, which groups a product's toolkits (`notion` and `notion_mcp`
    /// are both Notion). The name again when Composio gives none.
    pub app: String,
    /// What it is, on one line.
    pub description: String,
    /// Where its mark is, when that is an https address.
    pub logo: String,
    /// The categories Composio files it under, by name.
    pub categories: Vec<String>,
    pub sign_in: SignIn,
    /// How many tools it has.
    pub tools: u64,
}

/// How a person connects an app.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum SignIn {
    /// It needs no account.
    None,
    /// Composio runs the sign-in itself, in these ways (`OAUTH2`), so a connect link is enough.
    Composio(Vec<String>),
    /// The app signs in in these ways, and none of them is one Composio runs: the person sets up
    /// the app's sign-in in Composio's dashboard first.
    Own(Vec<String>),
    /// Composio didn't say.
    #[default]
    Unknown,
}

/// A category of apps: its name, and the id that [`Client::toolkits_in`] takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Category {
    pub id: String,
    pub name: String,
}

/// A session: one person's tools at one MCP server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    /// Composio's id for it, which a connect link is made under.
    pub id: String,
    /// Its MCP server, which takes the key in [`KEY_HEADER`].
    pub address: String,
    /// The tools Composio says it has: Composio's own search and run tools, or the apps' tools.
    pub tools: Vec<String>,
}

/// What a session's MCP server lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tools {
    /// Composio's own few tools, which search the chosen apps' tools and run them. Every run is
    /// the same tool to whoever is listening, whatever it does in the app.
    Search,
    /// The chosen apps' own tools, each under its own name with its own hints, and none of
    /// Composio's. This is what Composio's SDKs call the direct tools preset. Composio lists at
    /// most 1000 tools this way.
    Direct,
}

/// A link that connects an app in the browser.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    /// The page to open. It is the person's alone: whoever opens it connects their own account.
    pub address: String,
    /// The connected account this link fills in, which [`Client::account`] follows until it's
    /// connected.
    pub account: String,
}

/// An account a person connected, or began to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub id: String,
    /// The app's slug.
    pub toolkit: String,
    pub status: Status,
    /// Who it is at the app when Composio knows ("ada@example.org"), else the label it was given,
    /// else empty.
    pub name: String,
    /// Turned off at Composio, so no session uses it.
    pub disabled: bool,
}

impl Account {
    /// Whether a Rivet can use it now.
    pub fn connected(&self) -> bool {
        self.status == Status::Active && !self.disabled
    }
}

/// Where a connected account stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    /// The person hasn't finished the page the link opens.
    Waiting,
    Active,
    /// The app wants the person to sign in again.
    Expired,
    Failed,
    Inactive,
    /// Access was taken back at the app.
    Revoked,
    /// A status this version doesn't know, as Composio wrote it.
    Other(String),
}

impl Status {
    fn read(s: &str) -> Status {
        match s {
            "INITIALIZING" | "INITIATED" => Status::Waiting,
            "ACTIVE" => Status::Active,
            "EXPIRED" => Status::Expired,
            "FAILED" => Status::Failed,
            "INACTIVE" => Status::Inactive,
            "REVOKED" => Status::Revoked,
            other => Status::Other(other.to_string()),
        }
    }
}

/// A person's Composio project, reached with their API key.
#[derive(Clone)]
pub struct Client {
    key: String,
    base: String,
    /// What curl may speak: https only, outside the tests.
    proto: &'static str,
}

impl Client {
    pub fn new(key: &str) -> Client {
        Client { key: key.to_string(), base: API.to_string(), proto: "=https" }
    }

    /// A client for another address of Composio's API, such as a stand-in on this computer in
    /// checks. Plain http is spoken only to this computer's own address.
    pub fn at(base: &str, key: &str) -> Client {
        let here = ["http://127.0.0.1:", "http://localhost:", "http://[::1]:"].iter().any(|p| base.starts_with(p));
        Client { key: key.to_string(), base: base.trim_end_matches('/').to_string(), proto: if here { "=http" } else { "=https" } }
    }

    /// One request, and the status and body that came back. The key and the body go to curl on
    /// its standard input, so neither is in a command line.
    fn send(&self, method: &str, path: &str, body: Option<&Value>) -> Result<(u16, String), String> {
        // Composio's API answers a Connect key with a bare refusal, so say what is wrong here.
        if kind(&self.key) == Kind::Connect {
            return Err(NEEDS_PROJECT_KEY.into());
        }
        let quoted = |s: &str| serde_json::to_string(s).unwrap_or_default();
        let mut config = format!("url = {}\nrequest = \"{method}\"\nheader = \"{KEY_HEADER}: {}\"\n", quoted(&format!("{}{path}", self.base)), self.key.replace(['"', '\\', '\n', '\r'], ""));
        if let Some(body) = body {
            config.push_str(&format!("header = \"Content-Type: application/json\"\ndata-binary = {}\n", quoted(&body.to_string())));
        }
        let mut child =
            Command::new("curl").args(["-sS", "-K", "-", "-w", "\n%{http_code}", "--max-time", &SECONDS.to_string(), "--proto", self.proto]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|_| "Reaching Composio needs curl. Install curl.".to_string())?;
        child.stdin.take().ok_or("no pipe")?.write_all(config.as_bytes()).map_err(|e| e.to_string())?;
        drop(config);
        let out = child.wait_with_output().map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err(format!("Composio can't be reached: {}", String::from_utf8_lossy(&out.stderr).trim().trim_start_matches("curl: ")));
        }
        let text = String::from_utf8_lossy(&out.stdout);
        let (body, status) = text.rsplit_once('\n').unwrap_or((&text, ""));
        Ok((status.trim().parse().unwrap_or(0), body.to_string()))
    }

    /// Every item of a list Composio gives in pages, following `next_cursor` to the end.
    /// `path` has its query already (`/toolkits?limit=1000`).
    fn pages(&self, path: &str) -> Result<Vec<Value>, String> {
        let mut all = Vec::new();
        let mut cursor = String::new();
        // No list here is near this many pages, so more means a cursor that goes nowhere.
        for _ in 0..200 {
            let at = if cursor.is_empty() { path.to_string() } else { format!("{path}&cursor={}", encoded(&cursor)) };
            let (status, body) = self.send("GET", &at, None)?;
            let v = answer(status, &body)?;
            all.extend(v["items"].as_array().ok_or("Composio sent an answer Riveting can't read.")?.iter().cloned());
            match v["next_cursor"].as_str() {
                Some(next) if !next.is_empty() && next != cursor => cursor = next.to_string(),
                _ => return Ok(all),
            }
        }
        Err("Composio's list didn't end. Try again in a minute.".into())
    }

    /// Every app Composio has, most used first.
    ///
    /// `GET /toolkits`, 1000 to a page, which is the most Composio gives:
    /// <https://docs.composio.dev/reference/api-reference/toolkits/getToolkits>
    pub fn toolkits(&self) -> Result<Vec<Toolkit>, String> {
        Ok(self.pages("/toolkits?sort_by=usage&limit=1000")?.iter().filter_map(toolkit).collect())
    }

    /// The apps in one category, by the category's id.
    ///
    /// `GET /toolkits?category=`:
    /// <https://docs.composio.dev/reference/api-reference/toolkits/getToolkits>
    pub fn toolkits_in(&self, category: &str) -> Result<Vec<Toolkit>, String> {
        Ok(self.pages(&format!("/toolkits?sort_by=usage&limit=1000&category={}", encoded(category)))?.iter().filter_map(toolkit).collect())
    }

    /// The categories apps are filed under, each once. Composio's list repeats them many times
    /// over (66,193 items for 837 categories in December 2026), and its names are as their
    /// authors wrote them, some without capitals ("developer tools").
    ///
    /// `GET /toolkits/categories`:
    /// <https://docs.composio.dev/reference/api-reference/toolkits/getToolkitsCategories>
    pub fn categories(&self) -> Result<Vec<Category>, String> {
        let (status, body) = self.send("GET", "/toolkits/categories", None)?;
        let v = answer(status, &body)?;
        let items = v["items"].as_array().ok_or("Composio sent an answer Riveting can't read.")?;
        let mut seen = std::collections::HashSet::new();
        Ok(items.iter().filter_map(|c| Some(Category { id: c["id"].as_str()?.to_string(), name: c["name"].as_str()?.to_string() })).filter(|c| seen.insert(c.id.clone())).collect())
    }

    /// A new session for `user` that reaches the apps in `toolkits` and no others. An app that
    /// isn't connected stays unconnected: the session has no tool that connects one, so that
    /// happens only through [`Client::link`], from a button a person clicks.
    ///
    /// `POST /tool_router/session` with `toolkits.enable` and `manage_connections.enable` false:
    /// <https://docs.composio.dev/reference/api-reference/tool-router/postToolRouterSession>,
    /// <https://docs.composio.dev/docs/sessions/tool-access>. [`Tools::Direct`] adds the five
    /// fields of the direct tools preset as
    /// <https://docs.composio.dev/docs/sessions-via-mcp> gives them for a plain request.
    pub fn open(&self, user: &str, toolkits: &[String], tools: Tools) -> Result<Session, String> {
        let body = session_body(user, toolkits, tools)?;
        let (status, text) = self.send("POST", "/tool_router/session", Some(&body))?;
        made(&answer(status, &text)?)
    }

    /// A session of direct tools for `user` with these apps, each held to its tools and its
    /// connected account. This is a Rivet's session: its apps' own tools and nothing of
    /// Composio's, so each tool carries its own hints and Riveting asks about each one.
    ///
    /// `POST /tool_router/session` with `tools` per app (`enable` or `disable`) and
    /// `connected_accounts`: <https://docs.composio.dev/docs/sessions/tool-access>,
    /// <https://docs.composio.dev/docs/sessions/connections>,
    /// <https://docs.composio.dev/docs/sessions/loading-tools>
    pub fn open_apps(&self, user: &str, apps: &[Use]) -> Result<Session, String> {
        let slugs: Vec<String> = apps.iter().map(|a| a.toolkit.clone()).collect();
        let mut body = session_body(user, &slugs, Tools::Direct)?;
        let mut tools = serde_json::Map::new();
        let mut accounts = serde_json::Map::new();
        for a in apps {
            let on: Vec<&String> = a.only.iter().filter(|t| !a.off.contains(t)).collect();
            if !a.only.is_empty() {
                tools.insert(a.toolkit.clone(), json!({ "enable": on }));
            } else if !a.off.is_empty() {
                tools.insert(a.toolkit.clone(), json!({ "disable": a.off }));
            }
            if !a.account.is_empty() {
                accounts.insert(a.toolkit.clone(), json!([a.account]));
            }
        }
        if !tools.is_empty() {
            body["tools"] = Value::Object(tools);
        }
        if !accounts.is_empty() {
            body["connected_accounts"] = Value::Object(accounts);
        }
        let (status, text) = self.send("POST", "/tool_router/session", Some(&body))?;
        made(&answer(status, &text)?)
    }

    /// An app's tools, with what each is for and its hints.
    ///
    /// `GET /tools?toolkit_slug=`, 1000 to a page:
    /// <https://docs.composio.dev/reference/api-reference/tools/getTools>
    pub fn tools(&self, toolkit: &str) -> Result<Vec<Tool>, String> {
        Ok(self.pages(&format!("/tools?toolkit_slug={}&limit=1000", encoded(toolkit)))?.iter().filter_map(tool).collect())
    }

    /// The apps whose sign-in the person set up in their Composio project, by slug: an app
    /// Composio can't sign in to by itself connects once it has one.
    ///
    /// `GET /auth_configs`, enabled ones only:
    /// <https://docs.composio.dev/reference/api-reference/auth-configs/getAuthConfigs>
    pub fn set_up(&self) -> Result<Vec<String>, String> {
        let mut out: Vec<String> = self.pages("/auth_configs?limit=200")?.iter().filter(|c| c["status"].as_str() != Some("DISABLED")).filter_map(|c| c["toolkit"]["slug"].as_str().map(str::to_string)).collect();
        out.sort();
        out.dedup();
        Ok(out)
    }

    /// Ends a session, so its MCP server stops answering. Sessions don't end by themselves.
    ///
    /// `DELETE /tool_router/session/{session_id}`:
    /// <https://docs.composio.dev/docs/sessions/create-and-reuse>
    pub fn close(&self, session: &str) -> Result<(), String> {
        let (status, body) = self.send("DELETE", &format!("/tool_router/session/{}", id(session)?), None)?;
        answer(status, &body).map(|_| ())
    }

    /// A link that connects `toolkit` for the person `session` was made for. Composio sends the
    /// browser to `callback` afterwards, with `status` (`success` or `failed`) and
    /// `connected_account_id` added to it. Those two are a hint, not proof: read the account
    /// with [`Client::account`] before saying it's connected.
    ///
    /// `POST /tool_router/session/{session_id}/link`:
    /// <https://docs.composio.dev/reference/api-reference/tool-router/postToolRouterSessionBySessionIdLink>,
    /// <https://docs.composio.dev/docs/sessions/connections>,
    /// <https://docs.composio.dev/docs/authentication/manually-authenticating>
    pub fn link(&self, session: &str, toolkit: &str, callback: Option<&str>) -> Result<Link, String> {
        let mut body = json!({ "toolkit": toolkit });
        if let Some(callback) = callback {
            body["callback_url"] = json!(callback);
        }
        let (status, text) = self.send("POST", &format!("/tool_router/session/{}/link", id(session)?), Some(&body))?;
        linked(&answer(status, &text)?)
    }

    /// The accounts `user` has connected or begun to connect, across every app.
    ///
    /// `GET /connected_accounts?user_ids=`:
    /// <https://docs.composio.dev/reference/api-reference/connected-accounts/getConnectedAccounts>
    pub fn accounts(&self, user: &str) -> Result<Vec<Account>, String> {
        if user.trim().is_empty() {
            return Err("Composio needs to know whose apps these are, and no one is signed in.".into());
        }
        Ok(self.pages(&format!("/connected_accounts?user_ids={}&limit=100", encoded(user)))?.iter().filter_map(account).collect())
    }

    /// One of `user`'s accounts, or none when the id isn't theirs. This is what to ask while a
    /// person is on the page a link opened, until its status leaves [`Status::Waiting`].
    ///
    /// The same list, held to one id with `connected_account_ids`, so that an id belonging to
    /// someone else under the same key is never answered.
    pub fn account(&self, user: &str, account_id: &str) -> Result<Option<Account>, String> {
        if user.trim().is_empty() {
            return Err("Composio needs to know whose apps these are, and no one is signed in.".into());
        }
        let wanted = id(account_id)?;
        let found = self.pages(&format!("/connected_accounts?user_ids={}&connected_account_ids={wanted}&limit=100", encoded(user)))?;
        Ok(found.iter().filter_map(account).find(|a| a.id == wanted))
    }

    /// Disconnects one of `user`'s accounts: Composio forgets it, and no session can use it
    /// again. It can't be brought back, only connected again. An id that isn't `user`'s is left
    /// alone.
    ///
    /// `DELETE /connected_accounts/{nanoid}`:
    /// <https://docs.composio.dev/reference/api-reference/connected-accounts/deleteConnectedAccountsByNanoid>
    pub fn disconnect(&self, user: &str, account_id: &str) -> Result<(), String> {
        if self.account(user, account_id)?.is_none() {
            return Err("Composio has no such account for this person. It may be disconnected already.".into());
        }
        let (status, body) = self.send("DELETE", &format!("/connected_accounts/{}", id(account_id)?), None)?;
        answer(status, &body).map(|_| ())
    }
}

/// The body of a session request: the apps it reaches, none of Composio's tools that connect
/// one, and for [Tools::Direct] the five fields of the direct tools preset as
/// <https://docs.composio.dev/docs/sessions-via-mcp> gives them for a plain request.
fn session_body(user: &str, toolkits: &[String], tools: Tools) -> Result<Value, String> {
    if user.trim().is_empty() {
        return Err("Composio needs to know whose apps these are, and no one is signed in.".into());
    }
    let mut body = json!({ "user_id": user, "toolkits": { "enable": toolkits }, "manage_connections": { "enable": false } });
    if tools == Tools::Direct {
        // Composio lists every allowed tool only when at least one app is allowed.
        if toolkits.is_empty() {
            return Err("Choose at least one app for this Rivet first.".into());
        }
        body["workbench"] = json!({ "enable": false });
        body["preload"] = json!({ "tools": "all" });
        body["search"] = json!({ "enable": false });
        body["execute"] = json!({ "enable_multi_execute": false });
    }
    Ok(body)
}

/// An id that can go in an address as it is.
fn id(s: &str) -> Result<&str, String> {
    if !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') { Ok(s) } else { Err("Composio gave an id Riveting can't use.".into()) }
}

/// A value for a query, percent-encoded.
fn encoded(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-._~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// An app, from one item of Composio's list.
fn toolkit(v: &Value) -> Option<Toolkit> {
    let slug = v["slug"].as_str().filter(|s| !s.is_empty())?.to_string();
    let name = v["name"].as_str().filter(|s| !s.is_empty()).unwrap_or(&slug).to_string();
    let list = |key: &str| v[key].as_array().map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect::<Vec<_>>());
    let sign_in = match (v["no_auth"].as_bool(), list("composio_managed_auth_schemes"), list("auth_schemes")) {
        (Some(true), _, _) => SignIn::None,
        (_, Some(managed), _) if !managed.is_empty() => SignIn::Composio(managed),
        (_, _, Some(own)) if !own.is_empty() => SignIn::Own(own),
        _ => SignIn::Unknown,
    };
    let meta = &v["meta"];
    let categories = meta["categories"].as_array().map(|a| a.iter().filter_map(|c| c.as_str().or_else(|| c["name"].as_str())).map(str::to_string).collect()).unwrap_or_default();
    Some(Toolkit {
        app: v["app"].as_str().filter(|s| !s.is_empty()).unwrap_or(&name).to_string(),
        description: tidy(meta["description"].as_str().unwrap_or_default()),
        logo: meta["logo"].as_str().filter(|u| u.starts_with("https://")).unwrap_or_default().to_string(),
        categories,
        sign_in,
        tools: meta["tools_count"].as_u64().unwrap_or(0),
        slug,
        name,
    })
}

/// A connect link, from Composio's answer.
fn linked(v: &Value) -> Result<Link, String> {
    let address = v["redirect_url"].as_str().filter(|u| u.starts_with("https://")).ok_or_else(|| "Composio's answer had no link in it.".to_string())?;
    Ok(Link { address: address.to_string(), account: v["connected_account_id"].as_str().unwrap_or_default().to_string() })
}

/// A connected account, from one item of Composio's list. Only what a window shows is kept:
/// the item's `state` is where the app's own details are, and nothing else is read from it.
fn account(v: &Value) -> Option<Account> {
    let name = [&v["state"]["val"]["displayName"], &v["alias"]].iter().filter_map(|n| n.as_str()).map(tidy).find(|n| !n.is_empty()).unwrap_or_default();
    Some(Account { id: v["id"].as_str().filter(|s| !s.is_empty())?.to_string(), toolkit: v["toolkit"]["slug"].as_str()?.to_string(), status: Status::read(v["status"].as_str().unwrap_or_default()), name, disabled: v["is_disabled"].as_bool().unwrap_or(false) })
}

/// One app in a Rivet's session ([Client::open_apps]).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Use {
    pub toolkit: String,
    /// The only tools it gives, or empty for all of them.
    pub only: Vec<String>,
    /// Tools turned off.
    pub off: Vec<String>,
    /// The connected account to use, or empty for the person's latest.
    pub account: String,
}

impl Use {
    /// The app an integration is, when it's one connected through Composio.
    pub fn of(i: &crate::Integration) -> Option<Use> {
        (i.source == APP_SOURCE && !i.entry.is_empty()).then(|| Use { toolkit: i.entry.clone(), only: i.tools_on.clone(), off: i.tools_off.clone(), account: i.account.clone() })
    }
}

/// One of an app's tools.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Tool {
    /// Its name in calls (`GITHUB_CREATE_AN_ISSUE`).
    pub slug: String,
    /// Its name as a person reads it (`Create an issue`).
    pub name: String,
    pub description: String,
    /// It only reads, as Composio marks it.
    pub read: bool,
    /// It deletes or overwrites something.
    pub destructive: bool,
    /// One of the app's main tools, as Composio marks it.
    pub important: bool,
}

/// A tool, from one item of Composio's list. Its hints are among its tags.
fn tool(v: &Value) -> Option<Tool> {
    let slug = v["slug"].as_str().filter(|s| !s.is_empty())?.to_string();
    let tags: Vec<&str> = v["tags"].as_array().map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
    Some(Tool {
        name: v["name"].as_str().filter(|s| !s.is_empty()).unwrap_or(&slug).to_string(),
        description: tidy(v["human_description"].as_str().filter(|s| !s.is_empty()).or_else(|| v["description"].as_str()).unwrap_or_default()),
        read: tags.contains(&"readOnlyHint"),
        destructive: tags.contains(&"destructiveHint"),
        important: tags.contains(&"important"),
        slug,
    })
}

/// The tools a Rivet gets of a newly connected app, for [crate::Integration::tools_on]: none
/// listed (so every one) for an app with up to [MANY], and otherwise the ones Composio marks
/// important, or the first [MANY] when it marks none.
pub fn first_tools(tools: &[Tool]) -> Vec<String> {
    if tools.len() <= MANY {
        return Vec::new();
    }
    let important: Vec<String> = tools.iter().filter(|t| t.important).take(MANY).map(|t| t.slug.clone()).collect();
    if important.is_empty() { tools.iter().take(MANY).map(|t| t.slug.clone()).collect() } else { important }
}

/// Whether a Rivet gets `tool` of the app connected as `i`.
pub fn tool_on(i: &crate::Integration, tool: &str) -> bool {
    !i.tools_off.iter().any(|t| t == tool) && (i.tools_on.is_empty() || i.tools_on.iter().any(|t| t == tool))
}

/// Which of `toolkits` a tool of a session is from: Composio names each `TOOLKIT_ACTION`. The
/// longest slug that fits wins, so `google` doesn't take `googlecalendar`'s.
pub fn app_of(tool: &str, toolkits: &[&str]) -> Option<usize> {
    toolkits.iter().enumerate().filter(|(_, s)| tool.len() > s.len() && tool.as_bytes()[s.len()] == b'_' && tool[..s.len()].eq_ignore_ascii_case(s)).max_by_key(|(_, s)| s.len()).map(|(i, _)| i)
}

/// A tool's name without its app's in front (`CREATE_AN_ISSUE`), so the name a Rivet sees,
/// with the integration's id in front, stays short.
pub fn short<'a>(tool: &'a str, toolkit: &str) -> &'a str {
    match app_of(tool, &[toolkit]) {
        Some(_) => &tool[toolkit.len() + 1..],
        None => tool,
    }
}

/// A category's name in sentence case: Composio's come as their authors wrote them, some all
/// in lower case ("developer tools"), some in capitals ("CRM").
pub fn category_name(s: &str) -> String {
    let s = tidy(s);
    if s.chars().any(char::is_uppercase) {
        return s;
    }
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

impl Toolkit {
    /// Whether a connect link works for it now: Composio signs in to it, it needs no account,
    /// or the person set up its sign-in in their project (`set_up`, from [Client::set_up]).
    pub fn ready(&self, set_up: &[String]) -> bool {
        matches!(self.sign_in, SignIn::Composio(_) | SignIn::None) || set_up.contains(&self.slug)
    }

    /// Its first category, in sentence case, or empty.
    pub fn category(&self) -> String {
        self.categories.first().map(|c| category_name(c)).unwrap_or_default()
    }

    /// Whether it matches what's typed in the library's search.
    pub fn matches(&self, query: &str) -> bool {
        let q = query.trim().to_lowercase();
        q.is_empty() || [&self.name, &self.slug, &self.description].iter().any(|s| s.to_lowercase().contains(&q)) || self.categories.iter().any(|c| c.to_lowercase().contains(&q))
    }

    fn to_json(&self) -> Value {
        let (how, schemes) = match &self.sign_in {
            SignIn::None => ("none", &[][..]),
            SignIn::Composio(s) => ("composio", &s[..]),
            SignIn::Own(s) => ("own", &s[..]),
            SignIn::Unknown => ("unknown", &[][..]),
        };
        json!({"slug": self.slug, "name": self.name, "app": self.app, "description": self.description, "logo": self.logo, "categories": self.categories, "sign_in": how, "schemes": schemes, "tools": self.tools})
    }

    fn from_json(v: &Value) -> Option<Toolkit> {
        let s = |k: &str| v[k].as_str().unwrap_or_default().to_string();
        let list = |k: &str| v[k].as_array().map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect::<Vec<_>>()).unwrap_or_default();
        let sign_in = match v["sign_in"].as_str() {
            Some("none") => SignIn::None,
            Some("composio") => SignIn::Composio(list("schemes")),
            Some("own") => SignIn::Own(list("schemes")),
            _ => SignIn::Unknown,
        };
        let slug = s("slug");
        id(&slug).ok()?;
        Some(Toolkit { name: s("name"), app: s("app"), description: s("description"), logo: if s("logo").starts_with("https://") { s("logo") } else { String::new() }, categories: list("categories"), sign_in, tools: v["tools"].as_u64().unwrap_or(0), slug })
    }
}

/// How long the app list is kept before it's read again: a day.
pub const REFRESH: u64 = 24 * 60 * 60;

/// Composio's apps as last read, kept on disk so the library opens at once and offline.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Library {
    /// When it was read, in seconds since 1970.
    pub fetched: u64,
    pub apps: Vec<Toolkit>,
    /// The apps whose sign-in the person set up in their project ([Client::set_up]).
    pub set_up: Vec<String>,
}

impl Library {
    /// Where it's kept: `~/.cache/riveting/composio-apps.json`.
    pub fn path() -> PathBuf {
        rivet_xdg::places::cache_home().join("riveting/composio-apps.json")
    }

    /// Reads Composio's list now.
    pub fn fetch(client: &Client, now: u64) -> Result<Library, String> {
        Ok(Library { fetched: now, apps: client.toolkits()?, set_up: client.set_up()? })
    }

    pub fn read(path: &Path) -> Option<Library> {
        let v: Value = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
        let apps = v["apps"].as_array()?.iter().filter_map(Toolkit::from_json).collect();
        let set_up = v["set_up"].as_array().map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default();
        Some(Library { fetched: v["fetched"].as_u64().unwrap_or(0), apps, set_up })
    }

    pub fn write(&self, path: &Path) -> Result<(), String> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let text = json!({"fetched": self.fetched, "apps": self.apps.iter().map(Toolkit::to_json).collect::<Vec<_>>(), "set_up": self.set_up}).to_string();
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, path).map_err(|e| e.to_string())
    }

    /// Whether it's old enough to read again at `now`.
    pub fn stale(&self, now: u64) -> bool {
        now.saturating_sub(self.fetched) >= REFRESH || self.fetched > now
    }

    pub fn get(&self, slug: &str) -> Option<&Toolkit> {
        self.apps.iter().find(|t| t.slug == slug)
    }

    /// The app a name means, such as a Rivet asking for "Google Calendar": the same name or
    /// slug, with case, spaces and punctuation left aside.
    pub fn find(&self, name: &str) -> Option<&Toolkit> {
        let n = squash(name);
        (!n.is_empty()).then(|| self.apps.iter().find(|t| squash(&t.name) == n || squash(&t.slug) == n)).flatten()
    }

    /// Whether a library shows Composio's app in place of this entry of Rivet's own: an app
    /// Composio has too, never the plain MCP server or what needs Burrow Bubble.
    pub fn covers(&self, e: &crate::catalog::Entry) -> bool {
        matches!(e.engine.as_str(), "mcp" | "account") && e.id != "mcp" && e.needs != "cloud" && (self.find(&e.name).is_some() || self.find(&e.id).is_some())
    }

    /// The categories, each once in sentence case, the ones with the most apps first, with how
    /// many apps each has among `apps`.
    pub fn categories<'a>(apps: impl IntoIterator<Item = &'a Toolkit>) -> Vec<(String, usize)> {
        let mut count: Vec<(String, usize)> = Vec::new();
        for t in apps {
            let mut seen: Vec<String> = Vec::new();
            for c in t.categories.iter().map(|c| category_name(c)).filter(|c| !c.is_empty()) {
                if seen.iter().any(|s| s.eq_ignore_ascii_case(&c)) {
                    continue;
                }
                match count.iter_mut().find(|(n, _)| n.eq_ignore_ascii_case(&c)) {
                    Some((_, n)) => *n += 1,
                    None => count.push((c.clone(), 1)),
                }
                seen.push(c);
            }
        }
        count.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        count
    }
}

/// Letters and digits only, in lower case: how names are compared across lists.
pub fn squash(s: &str) -> String {
    s.chars().filter(char::is_ascii_alphanumeric).map(|c| c.to_ascii_lowercase()).collect()
}

/// The biggest mark fetched, in bytes.
const MARK_MAX: usize = 256 * 1024;

/// An app's mark, an SVG or picture as Composio gives it: from `dir` when it was fetched
/// before, or else from `logo` (https only) and then kept in `dir` by the app's slug.
pub fn mark(slug: &str, logo: &str, dir: &Path) -> Result<Vec<u8>, String> {
    let file = dir.join(id(slug)?);
    if let Ok(bytes) = std::fs::read(&file) {
        return Ok(bytes);
    }
    if !logo.starts_with("https://") {
        return Err("This app has no mark.".into());
    }
    // Each address on the way, the first and every redirect's, is checked to be on the public
    // internet and curl is pinned to the address checked, so a mark never reaches this network.
    let mut url = logo.to_string();
    for _ in 0..4 {
        let pin = rivet_accounts::net::pin(&url, rivet_accounts::net::public).map_err(|_| "The mark couldn't be fetched.".to_string())?;
        let mut child =
            Command::new("curl").args(["-sS", "-K", "-", "--max-time", "20", "--max-filesize", &MARK_MAX.to_string(), "--proto", "=https"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|_| "Reaching Composio needs curl. Install curl.".to_string())?;
        let config = format!("url = {}\n{pin}write-out = \"\\n%{{http_code}} %{{redirect_url}}\"\n", serde_json::to_string(&url).unwrap_or_default());
        child.stdin.take().ok_or("no pipe")?.write_all(config.as_bytes()).map_err(|e| e.to_string())?;
        let out = child.wait_with_output().map_err(|e| e.to_string())?;
        let at = out.stdout.iter().rposition(|b| *b == b'\n').ok_or("The mark couldn't be fetched.")?;
        let (body, tail) = (&out.stdout[..at], String::from_utf8_lossy(&out.stdout[at + 1..]).to_string());
        let (code, next) = tail.split_once(' ').unwrap_or((tail.as_str(), ""));
        match code {
            "200" if !body.is_empty() && body.len() <= MARK_MAX => {
                let _ = std::fs::create_dir_all(dir);
                let _ = std::fs::write(&file, body);
                return Ok(body.to_vec());
            }
            "301" | "302" | "303" | "307" | "308" if next.starts_with("https://") => url = next.trim().to_string(),
            _ => break,
        }
    }
    Err("The mark couldn't be fetched.".into())
}

/// What a call to Composio's own tools does in an app, for asking the person: each action's
/// tool slug and its arguments, and whether all of it only reads. A list of actions
/// ([RUN]) never counts as a read, since Composio's shared server says nothing of what each
/// one does; a raw request ([PROXY]) reads when it's a GET or HEAD.
pub fn actions(tool: &str, arguments: &Value) -> (Vec<(String, Value)>, bool) {
    match tool {
        RUN => (arguments["tools"].as_array().into_iter().flatten().filter_map(|t| Some((t["tool_slug"].as_str()?.trim().to_string(), t["arguments"].clone()))).filter(|(s, _)| !s.is_empty()).collect(), false),
        PROXY => {
            let method = arguments["method"].as_str().unwrap_or("GET").trim().to_uppercase();
            let app = arguments["toolkit_slug"].as_str().unwrap_or("").trim().to_uppercase();
            let reads = method == "GET" || method == "HEAD";
            let what = format!("{app} {method} {}", arguments["endpoint"].as_str().unwrap_or("").trim());
            (vec![(what.trim().to_string(), arguments.get("body").cloned().unwrap_or(Value::Null))], reads)
        }
        _ => (Vec::new(), false),
    }
}

/// A connection to the person's Composio tool router, by whichever door their key opens.
pub fn remote(name: &str, key: Option<String>) -> Result<Remote, String> {
    let key = key.ok_or("Composio has no API key saved. Add it in Preferences, under Integrations.")?;
    let address = session(&key)?;
    let header = header(&key);
    Ok(Remote::new(name, &address, Some(key)).with_key_header(header))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    #[test]
    fn an_apps_mark_is_never_fetched_from_this_network() {
        let dir = std::env::temp_dir().join(format!("rivet-marks-private-{}", std::process::id()));
        for logo in ["https://127.0.0.1/logo.svg", "https://localhost/logo.svg", "https://[::1]/logo.svg", "https://169.254.169.254/latest/meta-data", "https://10.0.0.1/a.png", "http://example.com/a.png"] {
            assert!(mark("github", logo, &dir).is_err(), "{logo}");
        }
        assert!(!dir.exists(), "nothing is kept");
    }

    #[test]
    fn a_session_gives_its_mcp_address() {
        let made = r#"{"session_id":"trs_1a2b3c","mcp":{"type":"http","url":"https://app.composio.dev/tool_router/v3/trs_1a2b3c/mcp"}}"#;
        assert_eq!(address(201, made).as_deref(), Ok("https://app.composio.dev/tool_router/v3/trs_1a2b3c/mcp"));
        assert!(address(401, "{}").unwrap_err().contains("turned the API key down"));
        assert!(address(201, r#"{"mcp":{"url":"http://plain.example/mcp"}}"#).is_err(), "only an https address is used");
        assert!(address(500, "").unwrap_err().contains("(500)"));
    }

    #[test]
    fn the_key_goes_in_composios_header_not_as_a_bearer() {
        let seen = std::sync::Arc::new(std::sync::Mutex::new(None));
        let s = seen.clone();
        let mut r = Remote::with_sender(
            "Composio",
            "https://app.composio.dev/tool_router/v3/trs_1/mcp",
            Some("sample-not-a-key".into()),
            Box::new(move |q: &crate::remote::Request| {
                *s.lock().unwrap() = Some((q.token.clone(), q.key_header));
                Err("offline".into())
            }),
        )
        .with_key_header(KEY_HEADER);
        let _ = r.open();
        assert_eq!(seen.lock().unwrap().clone(), Some((Some("sample-not-a-key".to_string()), Some("x-api-key"))));
    }

    /// A key of the Connect kind that is no one's.
    fn connect_key() -> String {
        format!("ck_{}", "sample")
    }

    #[test]
    fn a_keys_kind_is_told_from_how_it_starts() {
        assert_eq!((kind(&connect_key()), header(&connect_key())), (Kind::Connect, "x-consumer-api-key"));
        assert_eq!((kind(&format!("ak_{}", "sample")), header("sample-not-a-key")), (Kind::Project, "x-api-key"), "anything else is a project key");
        assert_eq!(kind(&format!(" {}", connect_key())), Kind::Connect, "a space pasted in front doesn't change it");
    }

    #[test]
    fn a_connect_key_opens_composios_shared_server_and_asks_for_no_session() {
        assert_eq!(session(&connect_key()).as_deref(), Ok("https://connect.composio.dev/mcp"), "with nothing sent to Composio's API");
    }

    #[test]
    fn plain_http_goes_only_to_this_computer() {
        assert_eq!(Client::at("http://127.0.0.1:9/api/v3.1/", "sample-not-a-key").proto, "=http");
        assert_eq!(Client::at("http://example.org/api/v3.1", "sample-not-a-key").proto, "=https", "anywhere else, curl refuses plain http");
        assert_eq!(Client::at("http://127.0.0.1:9/api/v3.1/", "sample-not-a-key").base, "http://127.0.0.1:9/api/v3.1");
    }

    #[test]
    fn a_call_for_a_project_key_says_so_to_a_connect_key() {
        let client = Client::at("http://127.0.0.1:9/api/v3.1", &connect_key());
        let said = "This needs a project API key, and the Composio key saved is a Connect key. Make a project API key in Composio's developer dashboard, under Settings, and add it.";
        assert_eq!(client.toolkits().unwrap_err(), said);
        assert_eq!(client.open("ada", &["gmail".to_string()], Tools::Search).unwrap_err(), said);
        assert_eq!(client.accounts("ada").unwrap_err(), said);
    }

    /// Composio's shared server, with a real Connect key: `COMPOSIO_API_KEY=... cargo test -p
    /// rivet-integrations -- --ignored composio_connect`. It lists the tools and runs none.
    #[test]
    #[ignore = "needs a Connect key in COMPOSIO_API_KEY and the network"]
    fn composio_connect_lists_its_tools_for_a_connect_key() {
        let key = std::env::var("COMPOSIO_API_KEY").expect("set COMPOSIO_API_KEY to run this");
        assert_eq!(kind(&key), Kind::Connect, "this check is for a Connect key");
        let mut remote = remote("Composio", Some(key.clone())).unwrap();
        let hello = remote.open().unwrap();
        println!("server: {} / protocol {}", hello["serverInfo"], hello["protocolVersion"]);
        let tools = remote.tools().unwrap();
        for t in &tools {
            println!("{} {}", t["name"].as_str().unwrap_or(""), t.get("annotations").map(Value::to_string).unwrap_or_else(|| "(no annotations)".into()));
        }
        assert!(tools.iter().any(|t| t["name"] == "COMPOSIO_MULTI_EXECUTE_TOOL"));

        // Through Riveting's tool server, a call that runs an app's action asks about that
        // action by name. The answer is no, so nothing runs.
        use crate::ask::{Answer, Ask};
        let asked: std::sync::Arc<std::sync::Mutex<Vec<Ask>>> = std::sync::Arc::default();
        let seen = asked.clone();
        let secrets = crate::secrets::Memory::default();
        crate::Secrets::set(&secrets, "composio", &key).unwrap();
        let hub = crate::Integration { id: "composio".into(), name: "Composio".into(), source: SOURCE.into(), ..Default::default() };
        let connect: crate::serve::Connect = Box::new(|i: &crate::Integration, token: Option<String>| {
            let h = token.as_deref().map(header).unwrap_or(KEY_HEADER);
            Remote::new(&i.name, &i.address, token).with_key_header(h)
        });
        let mut server = crate::serve::Server::with(
            "rivet-live-check",
            vec![hub],
            Box::new(secrets),
            connect,
            Box::new(move |a: &Ask| {
                seen.lock().unwrap().push(a.clone());
                Ok(Answer::Deny)
            }),
        );
        let listed = server.handle(&json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"})).unwrap();
        println!("through Riveting: {} tools", listed["result"]["tools"].as_array().map_or(0, Vec::len));
        let run = json!({"tools": [{"tool_slug": "HACKERNEWS_GET_ITEM", "arguments": {"id": 1}}], "sync_response_to_workbench": false});
        let answer = server.handle(&json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {"name": "composio__COMPOSIO_MULTI_EXECUTE_TOOL", "arguments": run}})).unwrap();
        let a = asked.lock().unwrap().first().cloned().expect("it asked");
        println!("asked: {} / {} / {}; answered: {}", a.integration, a.tool, a.detail, answer["result"]["content"][0]["text"]);
        assert_eq!(a.tool, "HACKERNEWS_GET_ITEM");
        assert_eq!(answer["result"]["isError"], true, "denied, so it didn't run");
    }

    #[test]
    fn an_app_is_read_from_composios_list() {
        let item = json!({
            "slug": "gmail", "name": "Gmail", "type": "native", "app": "Gmail", "toolkit_type": "api",
            "auth_schemes": ["OAUTH2", "BEARER_TOKEN"], "composio_managed_auth_schemes": ["OAUTH2"], "is_local_toolkit": false, "no_auth": false, "auth_guide_url": null,
            "deprecated": {"toolkitId": "x"},
            "meta": {"created_at": "2024-05-03T11:44:32.061Z", "updated_at": "2026-11-30T09:00:00.000Z", "description": "Gmail is Google's email service,\n with  search and labels.", "logo": "https://logos.composio.dev/api/gmail", "app_url": "https://mail.google.com", "categories": [{"id": "collaboration-&-communication", "name": "Collaboration & Communication"}, {"id": "email", "name": "email"}], "triggers_count": 2, "tools_count": 40, "version": "20261130_00"}
        });
        let t = toolkit(&item).unwrap();
        assert_eq!((t.slug.as_str(), t.name.as_str(), t.app.as_str(), t.tools), ("gmail", "Gmail", "Gmail", 40));
        assert_eq!(t.description, "Gmail is Google's email service, with search and labels.", "on one line");
        assert_eq!((t.logo.as_str(), t.categories), ("https://logos.composio.dev/api/gmail", vec!["Collaboration & Communication".to_string(), "email".to_string()]));
        assert_eq!(t.sign_in, SignIn::Composio(vec!["OAUTH2".into()]));
    }

    #[test]
    fn how_an_app_signs_in_is_read_from_its_schemes() {
        let sign_in = |v: Value| toolkit(&v).unwrap().sign_in;
        assert_eq!(sign_in(json!({"slug": "hackernews", "no_auth": true, "auth_schemes": [], "composio_managed_auth_schemes": []})), SignIn::None);
        assert_eq!(sign_in(json!({"slug": "acme", "no_auth": false, "auth_schemes": ["API_KEY"], "composio_managed_auth_schemes": []})), SignIn::Own(vec!["API_KEY".into()]));
        assert_eq!(sign_in(json!({"slug": "bare"})), SignIn::Unknown);
        let bare = toolkit(&json!({"slug": "bare", "meta": {"logo": "http://plain.example/logo.png"}})).unwrap();
        assert_eq!((bare.name.as_str(), bare.app.as_str(), bare.logo.as_str()), ("bare", "bare", ""), "the slug names an app with no name, and only an https mark is kept");
        assert!(toolkit(&json!({"name": "No slug"})).is_none());
    }

    #[test]
    fn a_session_is_read_with_its_id_and_tools() {
        let v = json!({"session_id": "trs_1a2b3c", "mcp": {"type": "http", "url": "https://backend.composio.dev/tool_router/trs_1a2b3c/mcp"}, "tool_router_tools": ["GMAIL_FETCH_EMAILS", "GMAIL_SEND_EMAIL"], "config": {"user_id": "ada"}});
        let s = made(&v).unwrap();
        assert_eq!((s.id.as_str(), s.address.as_str(), s.tools.len()), ("trs_1a2b3c", "https://backend.composio.dev/tool_router/trs_1a2b3c/mcp", 2));
    }

    #[test]
    fn a_connect_link_is_read_and_must_be_https() {
        let l = linked(&json!({"link_token": "lt_sample", "redirect_url": "https://connect.composio.dev/link/lt_sample", "connected_account_id": "ca_abc123"})).unwrap();
        assert_eq!((l.address.as_str(), l.account.as_str()), ("https://connect.composio.dev/link/lt_sample", "ca_abc123"));
        assert_eq!(linked(&json!({"redirect_url": "javascript:alert(1)"})).unwrap_err(), "Composio's answer had no link in it.");
    }

    #[test]
    fn a_connected_account_is_read_without_its_state() {
        let item = json!({
            "toolkit": {"slug": "gmail"}, "auth_config": {"id": "ac_1", "auth_scheme": "OAUTH2", "is_composio_managed": true, "is_disabled": false},
            "id": "ca_abc123", "word_id": "gmail_red-castle", "alias": "work-gmail", "status": "ACTIVE", "created_at": "2026-12-01T10:00:00Z", "updated_at": "2026-12-01T10:00:05Z",
            "state": {"authScheme": "OAUTH2", "val": {"status": "ACTIVE", "displayName": "ada@example.org", "access_token": "REDACTED"}}, "data": {}, "status_reason": null, "is_disabled": false
        });
        let a = account(&item).unwrap();
        assert_eq!(a, Account { id: "ca_abc123".into(), toolkit: "gmail".into(), status: Status::Active, name: "ada@example.org".into(), disabled: false });
        assert!(a.connected());
        let labeled = account(&json!({"id": "ca_2", "toolkit": {"slug": "slack"}, "alias": "team", "status": "INITIATED", "state": {"val": {}}, "is_disabled": false})).unwrap();
        assert_eq!((labeled.name.as_str(), labeled.status.clone(), labeled.connected()), ("team", Status::Waiting, false), "its label when the app gave no name");
        let off = account(&json!({"id": "ca_3", "toolkit": {"slug": "slack"}, "alias": null, "status": "ACTIVE", "is_disabled": true})).unwrap();
        assert_eq!((off.name.as_str(), off.connected()), ("", false), "an account turned off isn't connected");
        assert!(account(&json!({"toolkit": {"slug": "slack"}, "status": "ACTIVE"})).is_none());
    }

    #[test]
    fn every_status_composio_names_is_known() {
        let read: Vec<Status> = ["INITIALIZING", "INITIATED", "ACTIVE", "FAILED", "EXPIRED", "INACTIVE", "REVOKED", "PAUSED"].iter().map(|s| Status::read(s)).collect();
        assert_eq!(read, [Status::Waiting, Status::Waiting, Status::Active, Status::Failed, Status::Expired, Status::Inactive, Status::Revoked, Status::Other("PAUSED".into())]);
    }

    #[test]
    fn an_error_is_a_sentence_with_composios_own_after_it() {
        let refused = r#"{"error":{"message":"Toolkit  \"gmial\" not found.\nCheck the slug.","code":4301,"slug":"Toolkit_NotFound","status":400,"request_id":"req_1"}}"#;
        assert_eq!(answer(400, refused).unwrap_err(), "Composio turned that down (400): Toolkit \"gmial\" not found. Check the slug.");
        assert_eq!(answer(404, "<html>Not Found</html>").unwrap_err(), "Composio answered with an error (404).", "never a raw body");
        assert_eq!(answer(401, refused).unwrap_err(), "Composio turned the API key down. Make a new one in Composio's dashboard and add it again.");
        assert_eq!(answer(429, "").unwrap_err(), "Composio says too many requests for now. Try again in a minute.");
        assert_eq!(answer(200, "not json").unwrap_err(), "Composio sent an answer Riveting can't read.");
        assert_eq!(answer(502, "Bad Gateway").unwrap_err(), "Composio answered with an error (502).");
    }

    #[test]
    fn ids_and_queries_are_safe_in_an_address() {
        assert_eq!(encoded("ada lovelace+1@example.org/x?y&z"), "ada%20lovelace%2B1%40example.org%2Fx%3Fy%26z");
        assert_eq!(id("trs_1a-2B"), Ok("trs_1a-2B"));
        assert!(id("../connected_accounts").is_err() && id("").is_err() && id("a?b").is_err());
    }

    /// What a stand-in server saw of one request.
    #[derive(Debug, Clone, PartialEq)]
    pub(crate) struct Seen {
        pub(crate) method: String,
        pub(crate) path: String,
        key: Option<String>,
        pub(crate) body: Option<Value>,
    }

    /// A stand-in for Composio on this computer: it answers one request per item of `answers`,
    /// in order, and gives back what it saw.
    pub(crate) fn stand_in(answers: Vec<(u16, Value)>) -> (Client, std::thread::JoinHandle<Vec<Seen>>) {
        use std::io::{BufRead, BufReader, Read};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}/api/v3.1", listener.local_addr().unwrap());
        let served = std::thread::spawn(move || {
            let mut seen = Vec::new();
            for (status, answer) in answers {
                let (stream, _) = listener.accept().unwrap();
                let mut reader = BufReader::new(stream);
                let mut first = String::new();
                reader.read_line(&mut first).unwrap();
                let mut parts = first.split_whitespace();
                let (method, path) = (parts.next().unwrap_or("").to_string(), parts.next().unwrap_or("").to_string());
                let (mut key, mut length) = (None, 0);
                loop {
                    let mut line = String::new();
                    reader.read_line(&mut line).unwrap();
                    let Some((name, value)) = line.trim_end().split_once(':') else { break };
                    match name.to_ascii_lowercase().as_str() {
                        "x-api-key" => key = Some(value.trim().to_string()),
                        "content-length" => length = value.trim().parse().unwrap(),
                        _ => {}
                    }
                }
                let mut body = vec![0; length];
                reader.read_exact(&mut body).unwrap();
                seen.push(Seen { method, path, key, body: serde_json::from_slice(&body).ok() });
                let text = answer.to_string();
                reader.get_mut().write_all(format!("HTTP/1.1 {status} Answer\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}", text.len()).as_bytes()).unwrap();
            }
            seen
        });
        (Client::at(&base, "sample-not-a-key"), served)
    }

    pub(crate) fn seen(method: &str, path: &str, body: Option<Value>) -> Seen {
        Seen { method: method.into(), path: path.into(), key: Some("sample-not-a-key".into()), body }
    }

    #[test]
    fn the_app_list_is_asked_for_page_by_page_to_the_end() {
        let page = |slugs: &[&str], next: Value| (200, json!({"items": slugs.iter().map(|s| json!({"slug": s, "name": s.to_uppercase()})).collect::<Vec<_>>(), "next_cursor": next, "total_pages": 2, "current_page": 1, "total_items": 3}));
        let (client, served) = stand_in(vec![page(&["gmail", "slack"], json!("Mj0x")), page(&["notion"], Value::Null)]);
        let apps = client.toolkits().unwrap();
        assert_eq!(apps.iter().map(|t| t.slug.as_str()).collect::<Vec<_>>(), ["gmail", "slack", "notion"]);
        assert_eq!(served.join().unwrap(), [seen("GET", "/api/v3.1/toolkits?sort_by=usage&limit=1000", None), seen("GET", "/api/v3.1/toolkits?sort_by=usage&limit=1000&cursor=Mj0x", None)]);
    }

    #[test]
    fn categories_are_asked_for_and_read() {
        let (client, served) = stand_in(vec![(200, json!({"items": [{"id": "developer-tools", "name": "developer tools"}, {"id": "crm", "name": "CRM"}, {"id": "developer-tools", "name": "developer tools"}], "next_cursor": null, "total_pages": 1, "current_page": 1, "total_items": 3}))]);
        assert_eq!(client.categories().unwrap(), [Category { id: "developer-tools".into(), name: "developer tools".into() }, Category { id: "crm".into(), name: "CRM".into() }], "each once, though Composio repeats them");
        assert_eq!(served.join().unwrap(), [seen("GET", "/api/v3.1/toolkits/categories", None)]);
    }

    #[test]
    fn a_session_is_made_for_a_person_and_their_apps_with_no_way_to_connect_more() {
        let made = json!({"session_id": "trs_9", "mcp": {"type": "http", "url": "https://backend.composio.dev/tool_router/trs_9/mcp"}, "tool_router_tools": ["COMPOSIO_SEARCH_TOOLS"]});
        let (client, served) = stand_in(vec![(201, made.clone()), (201, made)]);
        let apps = ["gmail".to_string(), "github".to_string()];
        assert_eq!(client.open("ada", &apps, Tools::Search).unwrap().id, "trs_9");
        client.open("ada", &apps, Tools::Direct).unwrap();
        let search = json!({"user_id": "ada", "toolkits": {"enable": ["gmail", "github"]}, "manage_connections": {"enable": false}});
        let direct = json!({"user_id": "ada", "toolkits": {"enable": ["gmail", "github"]}, "manage_connections": {"enable": false}, "workbench": {"enable": false}, "preload": {"tools": "all"}, "search": {"enable": false}, "execute": {"enable_multi_execute": false}});
        assert_eq!(served.join().unwrap(), [seen("POST", "/api/v3.1/tool_router/session", Some(search)), seen("POST", "/api/v3.1/tool_router/session", Some(direct))]);
    }

    #[test]
    fn a_session_needs_a_person_and_direct_tools_need_an_app() {
        let client = Client::at("http://127.0.0.1:9/api/v3.1", "sample-not-a-key");
        assert!(client.open(" ", &["gmail".to_string()], Tools::Search).unwrap_err().contains("whose apps"));
        assert_eq!(client.open("ada", &[], Tools::Direct).unwrap_err(), "Choose at least one app for this Rivet first.");
        assert!(client.link("trs/../x", "gmail", None).is_err(), "nothing is sent for an id that would change the address");
    }

    #[test]
    fn a_connect_link_is_asked_for_under_the_session_and_a_session_is_ended() {
        let (client, served) = stand_in(vec![(201, json!({"link_token": "lt_sample", "redirect_url": "https://connect.composio.dev/link/lt_sample", "connected_account_id": "ca_new"})), (200, json!({"session_id": "trs_9", "deleted": true}))]);
        let link = client.link("trs_9", "gmail", Some("http://127.0.0.1:7719/connected?app=gmail")).unwrap();
        assert_eq!(link, Link { address: "https://connect.composio.dev/link/lt_sample".into(), account: "ca_new".into() });
        client.close("trs_9").unwrap();
        assert_eq!(served.join().unwrap(), [seen("POST", "/api/v3.1/tool_router/session/trs_9/link", Some(json!({"toolkit": "gmail", "callback_url": "http://127.0.0.1:7719/connected?app=gmail"}))), seen("DELETE", "/api/v3.1/tool_router/session/trs_9", None)]);
    }

    #[test]
    fn accounts_are_one_persons_and_disconnecting_checks_whose_it_is() {
        let item = |id: &str| json!({"id": id, "toolkit": {"slug": "gmail"}, "alias": null, "status": "ACTIVE", "state": {"val": {"displayName": "ada@example.org"}}, "is_disabled": false});
        let list = |items: Vec<Value>| (200, json!({"items": items, "next_cursor": null, "total_pages": 1, "current_page": 1, "total_items": 1}));
        let (client, served) = stand_in(vec![list(vec![item("ca_1")]), list(vec![item("ca_1")]), (200, json!({"success": true})), list(vec![])]);
        assert_eq!(client.accounts("ada@example.org").unwrap().len(), 1);
        client.disconnect("ada@example.org", "ca_1").unwrap();
        assert_eq!(client.disconnect("ada@example.org", "ca_other").unwrap_err(), "Composio has no such account for this person. It may be disconnected already.", "and nothing is deleted");
        assert_eq!(
            served.join().unwrap(),
            [
                seen("GET", "/api/v3.1/connected_accounts?user_ids=ada%40example.org&limit=100", None),
                seen("GET", "/api/v3.1/connected_accounts?user_ids=ada%40example.org&connected_account_ids=ca_1&limit=100", None),
                seen("DELETE", "/api/v3.1/connected_accounts/ca_1", None),
                seen("GET", "/api/v3.1/connected_accounts?user_ids=ada%40example.org&connected_account_ids=ca_other&limit=100", None),
            ]
        );
    }

    #[test]
    fn a_refusal_from_the_server_is_a_sentence() {
        let (client, served) = stand_in(vec![(401, json!({"error": {"message": "Invalid API key", "code": 10401, "slug": "Unauthorized", "status": 401}}))]);
        assert_eq!(client.toolkits().unwrap_err(), "Composio turned the API key down. Make a new one in Composio's dashboard and add it again.");
        served.join().unwrap();
    }

    #[test]
    fn a_tool_is_read_with_its_hints_from_its_tags() {
        let item = json!({"slug": "GITHUB_CREATE_AN_ISSUE", "name": "Create an issue", "description": "Creates a new issue\n in a repository.", "toolkit": {"slug": "github"}, "tags": ["important", "createHint", "openWorldHint", "Issues"]});
        let t = tool(&item).unwrap();
        assert_eq!((t.slug.as_str(), t.name.as_str(), t.description.as_str()), ("GITHUB_CREATE_AN_ISSUE", "Create an issue", "Creates a new issue in a repository."));
        assert_eq!((t.read, t.destructive, t.important), (false, false, true));
        let read = tool(&json!({"slug": "HACKERNEWS_GET_ITEM", "tags": ["readOnlyHint"]})).unwrap();
        assert_eq!((read.name.as_str(), read.read), ("HACKERNEWS_GET_ITEM", true), "the slug names a tool with no name");
    }

    #[test]
    fn a_big_app_starts_with_its_important_tools() {
        let made = |n: usize, important: usize| (0..n).map(|i| Tool { slug: format!("BIG_T{i}"), important: i < important, ..Default::default() }).collect::<Vec<_>>();
        assert!(first_tools(&made(MANY, 3)).is_empty(), "an app with up to {MANY} tools gives them all");
        assert_eq!(first_tools(&made(MANY + 30, 3)), ["BIG_T0", "BIG_T1", "BIG_T2"]);
        assert_eq!(first_tools(&made(MANY + 30, 0)).len(), MANY, "or its first ones when Composio marks none");
        let mut gmail = crate::Integration { entry: "gmail".into(), source: APP_SOURCE.into(), tools_off: vec!["GMAIL_SEND_EMAIL".into()], ..Default::default() };
        assert!(tool_on(&gmail, "GMAIL_FETCH_EMAILS") && !tool_on(&gmail, "GMAIL_SEND_EMAIL"));
        gmail.tools_on = vec!["GMAIL_LIST_LABELS".into()];
        assert!(tool_on(&gmail, "GMAIL_LIST_LABELS") && !tool_on(&gmail, "GMAIL_FETCH_EMAILS"));
        assert_eq!(Use::of(&gmail), Some(Use { toolkit: "gmail".into(), only: vec!["GMAIL_LIST_LABELS".into()], off: vec!["GMAIL_SEND_EMAIL".into()], account: String::new() }));
        assert!(Use::of(&crate::Integration { entry: "gmail".into(), source: SOURCE.into(), ..Default::default() }).is_none());
    }

    #[test]
    fn a_tool_is_told_to_its_app_by_its_name() {
        let apps = ["google", "googlecalendar", "github"];
        assert_eq!(app_of("GOOGLECALENDAR_CREATE_EVENT", &apps), Some(1), "the longest that fits");
        assert_eq!(app_of("GITHUB_GET_A_REPOSITORY", &apps), Some(2));
        assert_eq!((app_of("GITHUBX_GET", &apps), app_of("GITHUB", &apps)), (None, None));
        assert_eq!((short("GITHUB_CREATE_AN_ISSUE", "github"), short("OTHER_TOOL", "github")), ("CREATE_AN_ISSUE", "OTHER_TOOL"));
    }

    #[test]
    fn categories_are_in_sentence_case_and_counted_once_each() {
        assert_eq!((category_name("developer tools"), category_name("CRM"), category_name(" Collaboration &  Communication ")), ("Developer tools".to_string(), "CRM".to_string(), "Collaboration & Communication".to_string()));
        let app = |slug: &str, cats: &[&str]| Toolkit { slug: slug.into(), name: slug.into(), categories: cats.iter().map(|c| c.to_string()).collect(), ..Default::default() };
        let apps = [app("gmail", &["email", "Email"]), app("slack", &["team chat"]), app("outlook", &["email"])];
        assert_eq!(Library::categories(&apps), [("Email".to_string(), 2), ("Team chat".to_string(), 1)]);
        assert_eq!(apps[0].category(), "Email");
        assert!(apps[1].matches("TEAM") && apps[1].matches("sla") && !apps[1].matches("mail"));
    }

    #[test]
    fn only_an_app_composio_can_connect_gets_a_connect_link() {
        let app = |sign_in: SignIn| Toolkit { slug: "acme".into(), sign_in, ..Default::default() };
        assert!(app(SignIn::Composio(vec!["OAUTH2".into()])).ready(&[]) && app(SignIn::None).ready(&[]));
        assert!(!app(SignIn::Own(vec!["API_KEY".into()])).ready(&[]) && !app(SignIn::Unknown).ready(&[]));
        assert!(app(SignIn::Own(vec!["API_KEY".into()])).ready(&["acme".to_string()]), "once its sign-in is set up in the project");
    }

    #[test]
    fn the_library_is_kept_on_disk_and_read_again_after_a_day() {
        let gmail = Toolkit { slug: "gmail".into(), name: "Gmail".into(), app: "Gmail".into(), description: "Email.".into(), logo: "https://logos.composio.dev/api/gmail".into(), categories: vec!["email".into()], sign_in: SignIn::Composio(vec!["OAUTH2".into()]), tools: 40 };
        let acme = Toolkit { slug: "acme".into(), name: "Acme CRM".into(), sign_in: SignIn::Own(vec!["API_KEY".into()]), ..Default::default() };
        let lib = Library { fetched: 1_000_000, apps: vec![gmail, acme, Toolkit { slug: "hackernews".into(), sign_in: SignIn::None, ..Default::default() }], set_up: vec!["acme".into()] };
        let dir = std::env::temp_dir().join(format!("rivet-composio-library-{}", std::process::id()));
        let path = dir.join("composio-apps.json");
        lib.write(&path).unwrap();
        assert_eq!(Library::read(&path), Some(lib.clone()));
        std::fs::remove_dir_all(dir).unwrap();
        assert!(!lib.stale(1_000_000 + REFRESH - 1) && lib.stale(1_000_000 + REFRESH) && lib.stale(999_999), "a day later, or a clock set back");
        assert_eq!(lib.find("ACME crm").map(|t| t.slug.as_str()), Some("acme"));
        assert_eq!((lib.find("Hacker News").map(|t| t.slug.as_str()), lib.find("").is_none()), (Some("hackernews"), true));
        assert_eq!(squash("Google Calendar"), squash("googlecalendar"));
    }

    #[test]
    fn a_new_user_id_is_random_and_never_the_shared_one() {
        let (a, b) = (new_user(), new_user());
        assert!(a.starts_with("rivet-") && a.len() == 26 && a != b && a != USER, "{a}");
        assert!(id(&a).is_ok(), "it can go in an address");
    }

    #[test]
    fn the_actions_in_a_call_to_composios_own_tools_are_named() {
        let run = json!({"tools": [{"tool_slug": "HACKERNEWS_GET_TOP_STORIES", "arguments": {}}, {"tool_slug": "GITHUB_CREATE_AN_ISSUE", "arguments": {"title": "Bug"}}], "sync_response_to_workbench": false});
        let (acts, reads) = actions(RUN, &run);
        assert_eq!(acts, [("HACKERNEWS_GET_TOP_STORIES".to_string(), json!({})), ("GITHUB_CREATE_AN_ISSUE".to_string(), json!({"title": "Bug"}))]);
        assert!(!reads, "a list of actions is never known to only read");
        assert_eq!(actions(PROXY, &json!({"toolkit_slug": "github", "endpoint": "/user/repos", "method": "GET"})), (vec![("GITHUB GET /user/repos".to_string(), Value::Null)], true));
        assert!(!actions(PROXY, &json!({"toolkit_slug": "github", "endpoint": "/repos/a/b", "method": "DELETE"})).1);
        assert!(actions("COMPOSIO_SEARCH_TOOLS", &json!({})).0.is_empty());
    }

    #[test]
    fn a_rivets_session_holds_each_app_to_its_tools_and_account() {
        let made = json!({"session_id": "trs_7", "mcp": {"type": "http", "url": "https://backend.composio.dev/tool_router/trs_7/mcp"}, "tool_router_tools": []});
        let (client, served) = stand_in(vec![(201, made)]);
        let apps = [
            Use { toolkit: "github".into(), only: vec!["GITHUB_GET_AN_ISSUE".into(), "GITHUB_CREATE_AN_ISSUE".into()], off: vec!["GITHUB_CREATE_AN_ISSUE".into()], account: "ca_gh".into() },
            Use { toolkit: "gmail".into(), off: vec!["GMAIL_SEND_EMAIL".into()], ..Default::default() },
            Use { toolkit: "hackernews".into(), ..Default::default() },
        ];
        assert_eq!(client.open_apps("rivet-0a1b", &apps).unwrap().id, "trs_7");
        let body = served.join().unwrap()[0].body.clone().unwrap();
        assert_eq!(body["user_id"], "rivet-0a1b");
        assert_eq!(body["toolkits"], json!({"enable": ["github", "gmail", "hackernews"]}));
        assert_eq!(body["tools"], json!({"github": {"enable": ["GITHUB_GET_AN_ISSUE"]}, "gmail": {"disable": ["GMAIL_SEND_EMAIL"]}}));
        assert_eq!(body["connected_accounts"], json!({"github": ["ca_gh"]}));
        assert_eq!((body["search"].clone(), body["manage_connections"].clone(), body["workbench"].clone()), (json!({"enable": false}), json!({"enable": false}), json!({"enable": false})), "nothing of Composio's own");
    }

    #[test]
    fn an_apps_tools_and_the_projects_own_sign_ins_are_asked_for() {
        let list = |items: Value| (200, json!({"items": items, "next_cursor": null, "total_pages": 1, "current_page": 1, "total_items": 1}));
        let (client, served) = stand_in(vec![
            list(json!([{"slug": "HACKERNEWS_GET_ITEM", "name": "Get item", "tags": ["readOnlyHint"]}])),
            list(json!([{"id": "ac_1", "toolkit": {"slug": "acme"}, "status": "ENABLED"}, {"id": "ac_2", "toolkit": {"slug": "old"}, "status": "DISABLED"}, {"id": "ac_3", "toolkit": {"slug": "acme"}, "status": "ENABLED"}])),
        ]);
        assert_eq!(client.tools("hackernews").unwrap()[0].name, "Get item");
        assert_eq!(client.set_up().unwrap(), ["acme"], "enabled ones, each once");
        let seen = served.join().unwrap();
        assert_eq!((seen[0].path.as_str(), seen[1].path.as_str()), ("/api/v3.1/tools?toolkit_slug=hackernews&limit=1000", "/api/v3.1/auth_configs?limit=200"));
    }

    #[test]
    fn a_mark_is_kept_once_fetched_and_only_fetched_over_https() {
        let dir = std::env::temp_dir().join(format!("rivet-composio-marks-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("gmail"), b"<svg/>").unwrap();
        assert_eq!(mark("gmail", "https://unused.example.org/gmail", &dir).unwrap(), b"<svg/>", "from disk, with nothing fetched");
        assert!(mark("acme", "http://plain.example.org/acme.svg", &dir).is_err());
        assert!(mark("../escape", "https://example.org/x.svg", &dir).is_err(), "a slug never leaves the folder");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn composio_with_a_persons_own_id_serves_their_apps_instead_of_its_own_tools() {
        let legacy = crate::Integration { id: "composio".into(), source: SOURCE.into(), ..Default::default() };
        let own = crate::Integration { account: new_user(), ..legacy.clone() };
        assert!(legacy.served() && !own.served());
    }

    /// Against Composio's API, with a real project key: `COMPOSIO_PROJECT_API_KEY=... cargo test
    /// -p rivet-integrations -- --ignored composio_itself`. It reads, and what it makes (a session, and
    /// the unfinished account a connect link starts) is for a person no one is. The sessions are
    /// closed; the unfinished account stays, since the check disconnects nothing.
    #[test]
    #[ignore = "needs a project key in COMPOSIO_PROJECT_API_KEY and the network"]
    fn composio_itself_answers_as_its_reference_says() {
        const WHO: &str = "rivet-live-check";
        let key = std::env::var("COMPOSIO_PROJECT_API_KEY").expect("set COMPOSIO_PROJECT_API_KEY to run this");
        let client = Client::new(&key);

        let apps = client.toolkits().unwrap();
        let github = apps.iter().find(|t| t.slug == "github").expect("github is in the list");
        let managed = apps.iter().filter(|t| matches!(t.sign_in, SignIn::Composio(_))).count();
        println!("apps: {} ({managed} Composio signs in, {} need no account, {} with a mark, {} with a category)", apps.len(), apps.iter().filter(|t| t.sign_in == SignIn::None).count(), apps.iter().filter(|t| !t.logo.is_empty()).count(), apps.iter().filter(|t| !t.categories.is_empty()).count());
        println!("github: {:?} / {:?} / {:?} / {:?} / {} tools", github.name, github.app, github.categories, github.sign_in, github.tools);
        assert!(apps.len() > 100 && !github.logo.is_empty() && !github.description.is_empty());
        let categories = client.categories().unwrap();
        println!("categories: {}", categories.len());
        assert!(!categories.is_empty() && categories.len() < 5000, "each once");

        let search = client.open(WHO, &["github".to_string()], Tools::Search).unwrap();
        println!("search session tools: {:?}", search.tools);
        assert!(search.id.starts_with("trs_") && !search.tools.iter().any(|t| t == "COMPOSIO_MANAGE_CONNECTIONS"), "no tool that connects");
        let direct = client.open(WHO, &["hackernews".to_string()], Tools::Direct);
        match &direct {
            Ok(s) => {
                println!("direct session tools: {} (first: {:?}), any of Composio's own: {}", s.tools.len(), s.tools.iter().take(3).collect::<Vec<_>>(), s.tools.iter().any(|t| t.starts_with("COMPOSIO_")));
                let mut remote = Remote::new("Composio", &s.address, Some(key.clone())).with_key_header(KEY_HEADER);
                match remote.open().and_then(|_| remote.tools()) {
                    Ok(tools) => {
                        let hinted = |hint: &str| tools.iter().filter(|t| t["annotations"][hint] == true).count();
                        println!(
                            "direct MCP server: {} tools, {} readOnlyHint, {} destructiveHint, {} with annotations; first: {:?}",
                            tools.len(),
                            hinted("readOnlyHint"),
                            hinted("destructiveHint"),
                            tools.iter().filter(|t| t.get("annotations").is_some()).count(),
                            tools.iter().take(3).map(|t| t["name"].as_str().unwrap_or("")).collect::<Vec<_>>()
                        );
                    }
                    Err(e) => println!("direct MCP server: {e:?}"),
                }
            }
            Err(e) => println!("direct session: {e}"),
        }
        let mut remote = Remote::new("Composio", &search.address, Some(key.clone())).with_key_header(KEY_HEADER);
        match remote.open().and_then(|_| remote.tools()) {
            Ok(tools) => println!("search MCP server: {:?}", tools.iter().map(|t| format!("{} {}", t["name"].as_str().unwrap_or(""), t.get("annotations").map(Value::to_string).unwrap_or_default())).collect::<Vec<_>>()),
            Err(e) => println!("search MCP server: {e:?}"),
        }

        let link = client.link(&search.id, "github", Some("http://127.0.0.1:7719/connected"));
        let before = client.accounts(WHO);
        if let Ok(link) = &link {
            println!("link: https {}, account id given {}", link.address.starts_with("https://"), !link.account.is_empty());
            let begun = client.account(WHO, &link.account);
            println!("the link's account: {:?}", begun.as_ref().map(|a| a.as_ref().map(|a| (&a.toolkit, &a.status, a.connected()))));
            println!("someone else asking for it: {:?}", client.account("rivet-live-check-other", &link.account));
        }
        println!("accounts for {WHO}: {:?}", before.as_ref().map(|a| a.iter().map(|a| (&a.toolkit, &a.status)).collect::<Vec<_>>()));
        println!("accounts for no one: {:?}", client.accounts("rivet-live-check-nobody").map(|a| a.len()));
        println!("closing: {:?}", client.close(&search.id));
        if let Ok(s) = &direct {
            println!("closing direct: {:?}", client.close(&s.id));
        }
        assert!(link.is_ok(), "{link:?}");
        assert!(before.is_ok(), "{before:?}");
        assert_eq!(client.accounts("rivet-live-check-nobody").map(|a| a.len()), Ok(0), "the list is held to one person");
        // What the link began is disconnected, so the check leaves nothing behind.
        for a in client.accounts(WHO).unwrap_or_default() {
            println!("disconnecting {} ({}): {:?}", a.toolkit, a.id.len(), client.disconnect(WHO, &a.id));
        }
        println!("accounts for {WHO} afterwards: {:?}", client.accounts(WHO).map(|a| a.iter().map(|a| (a.toolkit.clone(), a.status.clone())).collect::<Vec<_>>()));
        assert_eq!(client.accounts(WHO).map(|a| a.len()), Ok(0));
    }

    /// The library and a Rivet's apps against Composio itself, with a real project key:
    /// `COMPOSIO_PROJECT_API_KEY=... cargo test -p rivet-integrations -- --ignored composio_library`.
    /// It reads the app list, an app's tools and a mark, runs one Hacker News read through
    /// Riveting's tool server in a session of direct tools, begins and then disconnects a Gmail
    /// connection for a person no one is, and leaves nothing behind.
    #[test]
    #[ignore = "needs a project key in COMPOSIO_PROJECT_API_KEY and the network"]
    fn composio_library_and_a_rivets_apps_work_against_composio_itself() {
        const WHO: &str = "rivet-live-check-apps";
        let key = std::env::var("COMPOSIO_PROJECT_API_KEY").expect("set COMPOSIO_PROJECT_API_KEY to run this");
        let client = Client::new(&key);

        let lib = Library::fetch(&client, 1).unwrap();
        let ready = lib.apps.iter().filter(|t| t.ready(&lib.set_up)).count();
        let cats = Library::categories(&lib.apps);
        println!("library: {} apps, {ready} connect without setup, {} set up in the project, {} categories; biggest: {:?}", lib.apps.len(), lib.set_up.len(), cats.len(), cats.iter().take(6).collect::<Vec<_>>());
        assert!(lib.apps.len() > 100 && ready > 50);
        let dir = std::env::temp_dir().join(format!("rivet-composio-live-{}", std::process::id()));
        lib.write(&dir.join("apps.json")).unwrap();
        assert_eq!(Library::read(&dir.join("apps.json")).map(|l| l.apps.len()), Some(lib.apps.len()), "kept on disk whole");
        println!("google calendar by name: {:?}", lib.find("Google Calendar").map(|t| t.slug.clone()));

        let github = client.tools("github").unwrap();
        let first = first_tools(&github);
        println!("github: {} tools, {} read, {} important; a Rivet starts with {}", github.len(), github.iter().filter(|t| t.read).count(), github.iter().filter(|t| t.important).count(), first.len());
        assert!(github.len() > MANY && !first.is_empty() && first.len() <= MANY);
        let logo = lib.get("github").map(|t| t.logo.clone()).unwrap_or_default();
        let mark = mark("github", &logo, &dir).unwrap();
        println!("github's mark: {} bytes, svg {}", mark.len(), String::from_utf8_lossy(&mark).contains("<svg"));
        std::fs::remove_dir_all(&dir).unwrap();

        // A Rivet with Hacker News, which needs no account, through Riveting's own tool server.
        let secrets = crate::secrets::Memory::default();
        crate::Secrets::set(&secrets, "composio", &key).unwrap();
        let hub = crate::Integration { id: "composio".into(), name: "Composio".into(), source: SOURCE.into(), account: WHO.into(), ..Default::default() };
        let hn = crate::Integration { id: "hacker-news".into(), name: "Hacker News".into(), entry: "hackernews".into(), source: APP_SOURCE.into(), ..Default::default() };
        {
            let mut server = crate::serve::Server::new("rivet-live-check", vec![hub, hn], Box::new(secrets), None);
            let listed = server.handle(&json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"})).unwrap();
            let tools = listed["result"]["tools"].as_array().cloned().unwrap_or_default();
            println!("through Riveting: {} tools, {} read; first {:?}", tools.len(), tools.iter().filter(|t| t["annotations"]["readOnlyHint"] == true).count(), tools.iter().take(3).map(|t| t["name"].as_str().unwrap_or("")).collect::<Vec<_>>());
            assert!(tools.iter().any(|t| t["name"] == "hacker-news__GET_BEST_STORIES"));
            let got = server.handle(&json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {"name": "hacker-news__GET_ITEM", "arguments": {"id": 1}}})).unwrap();
            let text = got["result"]["content"][0]["text"].as_str().unwrap_or("").to_string();
            println!("a read, no window to ask: error {}, {} characters back", got["result"]["isError"], text.len());
            assert_ne!(got["result"]["isError"], true, "{text}");
        }

        // Connecting Gmail: a link begins an account, which is then disconnected.
        let session = client.open(WHO, &["gmail".to_string()], Tools::Search).unwrap();
        let link = client.link(&session.id, "gmail", None).unwrap();
        let begun = client.account(WHO, &link.account).unwrap();
        println!("gmail link: https {}, its account {:?}", link.address.starts_with("https://"), begun.as_ref().map(|a| (&a.status, a.connected())));
        println!("closing: {:?}", client.close(&session.id));
        for a in client.accounts(WHO).unwrap() {
            println!("disconnecting {}: {:?}", a.toolkit, client.disconnect(WHO, &a.id));
        }
        let left = client.accounts(WHO).unwrap();
        println!("accounts for {WHO} afterwards: {}", left.len());
        assert!(left.is_empty() && begun.is_some());
    }
}
