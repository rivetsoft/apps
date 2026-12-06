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
//! one key keeps each of its people apart.

use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};

use crate::remote::{Remote, SECONDS};

/// The source name in an integration's record.
pub const SOURCE: &str = "composio";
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
/// Who the person is to Composio. Their own key is a project of theirs, so one name does, and
/// the same name everywhere means an app connected from one computer is connected on the others
/// and on Rivet Cloud too.
pub const USER: &str = "rivet";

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

    /// A client for a stand-in server on this computer.
    #[cfg(test)]
    fn at(base: &str, key: &str) -> Client {
        Client { key: key.to_string(), base: base.to_string(), proto: "=http" }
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
        let (status, text) = self.send("POST", "/tool_router/session", Some(&body))?;
        made(&answer(status, &text)?)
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

/// A connection to the person's Composio tool router, by whichever door their key opens.
pub fn remote(name: &str, key: Option<String>) -> Result<Remote, String> {
    let key = key.ok_or("Composio has no API key saved. Add it in Preferences, under Integrations.")?;
    let address = session(&key)?;
    let header = header(&key);
    Ok(Remote::new(name, &address, Some(key)).with_key_header(header))
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let mut remote = remote("Composio", Some(key)).unwrap();
        let hello = remote.open().unwrap();
        println!("server: {} / protocol {}", hello["serverInfo"], hello["protocolVersion"]);
        let tools = remote.tools().unwrap();
        for t in &tools {
            println!("{} {}", t["name"].as_str().unwrap_or(""), t.get("annotations").map(Value::to_string).unwrap_or_else(|| "(no annotations)".into()));
        }
        assert!(tools.iter().any(|t| t["name"] == "COMPOSIO_MULTI_EXECUTE_TOOL"));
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
    struct Seen {
        method: String,
        path: String,
        key: Option<String>,
        body: Option<Value>,
    }

    /// A stand-in for Composio on this computer: it answers one request per item of `answers`,
    /// in order, and gives back what it saw.
    fn stand_in(answers: Vec<(u16, Value)>) -> (Client, std::thread::JoinHandle<Vec<Seen>>) {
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

    fn seen(method: &str, path: &str, body: Option<Value>) -> Seen {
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
        println!("accounts for {WHO} afterwards: {:?}", client.accounts(WHO).map(|a| a.iter().map(|a| (a.toolkit.clone(), a.status.clone())).collect::<Vec<_>>()));
    }
}
