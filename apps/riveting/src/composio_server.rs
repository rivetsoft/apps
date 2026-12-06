//! Composio's apps for Rivets on a Rivet Cloud server, through the server's API
//! (`/api/v1/composio`) as this paired computer. The server holds the owner's project key and
//! each person's Composio user, so the window never holds a key: it reads the library, an app's
//! page and its tools, starts a connect, changes who can use an app and its switches, and
//! disconnects it, each a request to the server on a thread. The overview's `can` says what this
//! device may change, and nothing the server would refuse is offered.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use rivet_cloud_client::Server;
use rivet_integrations::composio::{self, Account, Library, SignIn, Status, Tool, Toolkit};
use rivet_integrations::{Changes, Integration, Who};
use serde_json::{Value, json};

/// The server's own word for a page of the library, and the most one request gets.
const PAGE: usize = 200;
/// How often a connect looks again while the person finishes it in the browser.
const LOOK: Duration = Duration::from_secs(3);
/// How long a connect waits, as the server does.
const CONNECT_WAIT: Duration = Duration::from_secs(10 * 60);

/// What the server says of Composio for this person and device.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Overview {
    /// The server has a project key that opens.
    pub key: bool,
    /// The server can keep a key (it has RIVET_CLOUD_SECRET_KEY).
    pub sealing: bool,
    pub problem: String,
    /// The server's owner, by name, for asking them to add a key.
    pub owner: String,
    /// This device may add, replace and remove the key.
    pub can_key: bool,
    /// This device may connect, change and disconnect apps.
    pub can_change: bool,
    /// How many apps the server read, and how many of them are ready to connect.
    pub counts: Option<(u64, u64)>,
    /// The person's connected apps, as integrations.
    pub apps: Vec<Integration>,
    /// Their accounts, by the app's slug (each app's `account` is its slug here).
    pub accounts: Vec<Account>,
    /// The connected apps' own entries in the library, for their tiles.
    pub items: Vec<(Toolkit, bool)>,
}

/// One app of the library as the server lists it, and whether it's ready to connect.
pub(super) fn toolkit(v: &Value) -> Option<(Toolkit, bool)> {
    let s = |k: &str| v[k].as_str().unwrap_or_default().to_string();
    let slug = s("slug");
    if slug.is_empty() || !slug.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
        return None;
    }
    let schemes: Vec<String> = v["schemes"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect();
    let sign_in = match v["sign_in"].as_str() {
        Some("none") => SignIn::None,
        Some("composio") => SignIn::Composio(schemes),
        Some("own") => SignIn::Own(schemes),
        _ => SignIn::Unknown,
    };
    // A server from before its list said every category gives the first.
    let mut categories: Vec<String> = v["categories"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|c| !c.is_empty()).map(str::to_string).collect();
    if categories.is_empty() && !s("category").is_empty() {
        categories.push(s("category"));
    }
    let name = if s("name").is_empty() { slug.clone() } else { s("name") };
    Some((Toolkit { app: name.clone(), name, description: s("description"), logo: String::new(), categories, sign_in, tools: v["tools"].as_u64().unwrap_or(0), slug }, v["ready"].as_bool().unwrap_or(false)))
}

/// The library from the server's apps: an app that is ready though Composio doesn't sign in to it
/// by itself had its sign-in set up by the owner, which [Toolkit::ready] reads from `set_up`.
pub(super) fn library_of(apps: Vec<(Toolkit, bool)>) -> Library {
    let mut lib = Library::default();
    for (t, ready) in apps {
        if lib.get(&t.slug).is_some() {
            continue;
        }
        if ready && !t.ready(&[]) {
            lib.set_up.push(t.slug.clone());
        }
        lib.apps.push(t);
    }
    lib
}

/// A connected app as the server gives it, as an integration. Its account, when it has one, is
/// named by its slug, since the server keeps Composio's own id to itself.
pub(super) fn app(v: &Value) -> Option<Integration> {
    let s = |k: &str| v[k].as_str().unwrap_or_default().to_string();
    let (id, slug) = (s("id"), s("slug"));
    if id.is_empty() || slug.is_empty() {
        return None;
    }
    Some(Integration {
        id,
        name: s("name"),
        account: if v["account"].as_bool() == Some(true) { slug.clone() } else { String::new() },
        entry: slug,
        source: composio::APP_SOURCE.into(),
        who: if v["who"] == "rivets" { Who::Rivets } else { Who::All },
        rivets: v["rivets"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect(),
        changes: if v["changes"] == "allow" { Changes::Allow } else { Changes::Ask },
        ..Default::default()
    })
}

/// An account's state as the server gives it (`status`, `name`, `connected`), by the app's slug.
pub(super) fn account(slug: &str, v: &Value) -> Option<Account> {
    let status = match v["status"].as_str()? {
        "waiting" => Status::Waiting,
        "active" => Status::Active,
        "expired" => Status::Expired,
        "failed" => Status::Failed,
        "inactive" => Status::Inactive,
        "revoked" => Status::Revoked,
        other => Status::Other(other.to_string()),
    };
    let connected = v["connected"].as_bool().unwrap_or(false);
    Some(Account { id: slug.to_string(), toolkit: slug.to_string(), status, name: v["name"].as_str().unwrap_or_default().to_string(), disabled: !connected && v["status"] == "active" })
}

pub(super) fn overview(v: &Value) -> Overview {
    let mut o = Overview {
        key: v["key"].as_bool().unwrap_or(false),
        sealing: v["sealing"].as_bool().unwrap_or(false),
        problem: v["problem"].as_str().unwrap_or_default().to_string(),
        owner: v["owner"].as_str().unwrap_or_default().to_string(),
        can_key: v["can"]["key"].as_bool().unwrap_or(false),
        can_change: v["can"]["change"].as_bool().unwrap_or(false),
        counts: v["library"].as_object().map(|l| (l.get("apps").and_then(Value::as_u64).unwrap_or(0), l.get("ready").and_then(Value::as_u64).unwrap_or(0))),
        ..Default::default()
    };
    for c in v["connected"].as_array().into_iter().flatten() {
        let Some(i) = app(c) else { continue };
        if let Some(a) = account(&i.entry, &c["state"]).filter(|_| !i.account.is_empty()) {
            o.accounts.push(a);
        }
        if let Some(t) = toolkit(&c["app"]) {
            o.items.push(t);
        }
        o.apps.push(i);
    }
    o
}

/// An app's tools as the server lists them for this person: each tool, the ones on, and whether
/// only the ones turned on are used (an app with many).
pub(super) fn tools(v: &Value) -> (Vec<Tool>, Vec<String>, bool) {
    let mut list = Vec::new();
    let mut on = Vec::new();
    for t in v["tools"].as_array().into_iter().flatten() {
        let s = |k: &str| t[k].as_str().unwrap_or_default().to_string();
        if s("slug").is_empty() {
            continue;
        }
        if t["on"].as_bool() == Some(true) {
            on.push(s("slug"));
        }
        list.push(Tool { slug: s("slug"), name: if s("name").is_empty() { s("slug") } else { s("name") }, description: s("description"), read: t["read"].as_bool().unwrap_or(false), destructive: t["destructive"].as_bool().unwrap_or(false), important: false });
    }
    (list, on, v["chosen"].as_bool().unwrap_or(false))
}

/// `i` with its tools on and off as the server has them, so the window's switches say the same.
pub(super) fn with_tools(i: &Integration, tools: &[Tool], on: &[String], chosen: bool) -> Integration {
    let mut x = i.clone();
    if chosen {
        x.tools_on = on.to_vec();
        x.tools_off.clear();
    } else {
        x.tools_on.clear();
        x.tools_off = tools.iter().filter(|t| !on.contains(&t.slug)).map(|t| t.slug.clone()).collect();
    }
    x
}

/// What to send the server for the window's change from `before` to `after`: one body for who
/// can use it and whether a change asks, and one for each tool switched.
pub(super) fn changes(before: &Integration, after: &Integration) -> Vec<Value> {
    let mut out = Vec::new();
    let mut body = serde_json::Map::new();
    if before.who != after.who || before.rivets != after.rivets {
        body.insert("who".into(), json!(if after.who == Who::Rivets { "rivets" } else { "all" }));
        body.insert("rivets".into(), json!(after.rivets));
    }
    if before.changes != after.changes {
        body.insert("changes".into(), json!(if after.changes == Changes::Allow { "allow" } else { "ask" }));
    }
    if !body.is_empty() {
        out.push(Value::Object(body));
    }
    let mut named: Vec<&String> = before.tools_on.iter().chain(&before.tools_off).chain(&after.tools_on).chain(&after.tools_off).collect();
    named.sort();
    named.dedup();
    for t in named {
        let on = composio::tool_on(after, t);
        if composio::tool_on(before, t) != on {
            out.push(json!({ "tool": t, "on": on }));
        }
    }
    out
}

fn path(slug: &str) -> String {
    format!("/api/v1/composio/apps/{}", crate::remote::encoded(slug))
}

/// The overview, or None from a server without Composio's API, which the window then leaves out.
pub(super) fn read_overview(server: &Server) -> Result<Option<Overview>, String> {
    match server.send("GET", "/api/v1/composio", None)? {
        (200, v) if v.get("key").is_some() => Ok(Some(overview(&v))),
        (404 | 405, _) => Ok(None),
        (200, _) => Err("Your Rivet Cloud server sent an answer Riveting can't read.".into()),
        (s, v) => Err(v["error"].as_str().map(str::to_string).unwrap_or_else(|| format!("The server answered {s}."))),
    }
}

/// The whole library, every app, a page at a time, and whether the server is still reading it
/// from Composio (then it's empty and asked for again).
pub(super) fn read_library(server: &Server) -> Result<(Vec<(Toolkit, bool)>, bool), String> {
    let mut all = Vec::new();
    loop {
        let v = server.call("GET", &format!("/api/v1/composio/apps?all=1&offset={}&limit={PAGE}", all.len()), None)?;
        let page: Vec<(Toolkit, bool)> = v["apps"].as_array().into_iter().flatten().filter_map(toolkit).collect();
        let total = v["total"].as_u64().unwrap_or(0) as usize;
        let reading = v["reading"].as_bool().unwrap_or(false);
        let got = v["apps"].as_array().map_or(0, Vec::len);
        all.extend(page);
        if got == 0 || all.len() >= total {
            return Ok((all, reading && total == 0));
        }
    }
}

/// An app's page: the app added, its account, whether a connect waits, and what went wrong.
pub(super) struct AppPage {
    pub added: Option<Integration>,
    pub account: Option<Account>,
    pub waiting: bool,
    pub said: String,
}

pub(super) fn read_app(server: &Server, slug: &str) -> Result<AppPage, String> {
    let v = server.call("GET", &path(slug), None)?;
    let added = app(&v["added"]);
    let account = added.as_ref().filter(|a| !a.account.is_empty()).and_then(|_| account(slug, &v["state"]));
    Ok(AppPage { added, account, waiting: v["waiting"].as_bool().unwrap_or(false), said: v["said"].as_str().unwrap_or_default().to_string() })
}

/// Connects an app: opens Composio's page in the browser with `open` and waits for the server to
/// say it's connected, or adds an app that needs no account at once. The app as added, and its
/// account. `cancel` stops the wait.
pub(super) fn connect(server: &Server, slug: &str, name: &str, cancel: &AtomicBool, open: &dyn Fn(&str)) -> Result<(Integration, Option<Account>), String> {
    let v = server.call("POST", &format!("{}/connect", path(slug)), None)?;
    if let Some(i) = app(&v["added"]) {
        return Ok((i, None));
    }
    let url = v["url"].as_str().filter(|u| u.starts_with("https://") || u.starts_with("http://")).ok_or("Your Rivet Cloud server sent no link for Composio's page.")?;
    open(url);
    let start = std::time::Instant::now();
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err("Connecting stopped.".into());
        }
        if start.elapsed() > CONNECT_WAIT + LOOK {
            return Err(format!("{name} wasn't connected in 10 minutes. Try again."));
        }
        std::thread::sleep(LOOK);
        let page = read_app(server, slug)?;
        match page.added {
            Some(i) if i.account.is_empty() || page.account.as_ref().is_some_and(Account::connected) => return Ok((i, page.account)),
            _ if !page.said.is_empty() => return Err(page.said),
            _ if !page.waiting => return Err(format!("{name} wasn't connected. Try again.")),
            _ => {}
        }
    }
}

pub(super) fn read_tools(server: &Server, slug: &str) -> Result<(Vec<Tool>, Vec<String>, bool), String> {
    Ok(tools(&server.call("GET", &format!("{}/tools", path(slug)), None)?))
}

/// Sends the window's changes to an app, in order.
pub(super) fn change(server: &Server, slug: &str, bodies: &[Value]) -> Result<(), String> {
    for b in bodies {
        server.call("PATCH", &path(slug), Some(b.clone()))?;
    }
    Ok(())
}

pub(super) fn disconnect(server: &Server, slug: &str) -> Result<(), String> {
    server.call("DELETE", &path(slug), None).map(|_| ())
}

/// Adds or replaces the server's key. It goes to curl on its standard input, never on a command
/// line, and the window keeps no copy.
pub(super) fn save_key(server: &Server, key: &str) -> Result<(), String> {
    server.call_private("PUT", "/api/v1/composio/key", &json!({ "key": key.trim() })).map(|_| ())
}

pub(super) fn remove_key(server: &Server) -> Result<(), String> {
    server.call("DELETE", "/api/v1/composio/key", None).map(|_| ())
}

/// An app's mark as the server keeps it: from `dir` when it was fetched before, else from the
/// server and then kept there by the app's slug.
pub(super) fn mark(server: &Server, slug: &str, dir: &std::path::Path) -> Result<Vec<u8>, String> {
    if slug.is_empty() || !slug.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
        return Err("That isn't an app.".into());
    }
    let file = dir.join(slug);
    if let Ok(b) = std::fs::read(&file) {
        return Ok(b);
    }
    server.download(&format!("/api/v1/composio/marks/{}", crate::remote::encoded(slug)), &file)?;
    std::fs::read(&file).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_servers_library_reads_as_the_window_draws_it() {
        let page = json!({ "apps": [
            { "slug": "gmail", "name": "Gmail", "description": "Mail.", "category": "Communication", "categories": ["Communication", "Productivity"], "ready": true, "sign_in": "composio", "schemes": ["OAUTH2"], "tools": 12, "mark": true },
            { "slug": "salesforce", "name": "Salesforce", "category": "CRM", "ready": true, "sign_in": "own", "schemes": ["OAUTH2"], "tools": 20 },
            { "slug": "zendesk", "name": "Zendesk", "category": "Support", "ready": false, "sign_in": "own", "schemes": ["API_KEY"], "tools": 11 },
            { "slug": "../etc", "name": "Not an app" },
        ] });
        let apps: Vec<(Toolkit, bool)> = page["apps"].as_array().unwrap().iter().filter_map(toolkit).collect();
        assert_eq!(apps.len(), 3, "a slug that isn't one is left out");
        let lib = library_of(apps);
        let gmail = lib.get("gmail").unwrap();
        assert_eq!((gmail.categories.len(), gmail.sign_in.clone(), gmail.tools), (2, SignIn::Composio(vec!["OAUTH2".into()]), 12));
        assert_eq!(lib.get("salesforce").unwrap().categories, vec!["CRM".to_string()], "a server from before every category gives its first");
        assert!(lib.get("salesforce").unwrap().ready(&lib.set_up), "an app the owner set up is ready");
        assert!(!lib.get("zendesk").unwrap().ready(&lib.set_up));
        assert!(Library::categories(lib.apps.iter()).iter().any(|c| c.0 == "Productivity"), "every category an app has is offered");
    }

    #[test]
    fn the_overview_says_what_this_device_may_change() {
        let v = json!({ "key": true, "sealing": true, "problem": null, "owner": "Sam", "can": { "key": false, "change": true }, "library": { "apps": 20, "ready": 18 },
            "connected": [
                { "id": "gmail", "slug": "gmail", "name": "Gmail", "who": "rivets", "rivets": ["nova"], "changes": "allow", "account": true, "chosen": false, "state": { "status": "active", "name": "sam@example.org", "connected": true }, "app": { "slug": "gmail", "name": "Gmail", "ready": true, "sign_in": "composio" } },
                { "id": "hacker-news", "slug": "hackernews", "name": "Hacker News", "who": "all", "rivets": [], "changes": "ask", "account": false, "chosen": false, "state": null, "app": null },
            ] });
        let o = overview(&v);
        assert!(o.key && o.sealing && !o.can_key && o.can_change);
        assert_eq!((o.owner.as_str(), o.counts, o.problem.as_str()), ("Sam", Some((20, 18)), ""));
        let gmail = &o.apps[0];
        assert_eq!((gmail.entry.as_str(), gmail.account.as_str(), gmail.who, gmail.rivets.clone(), gmail.changes), ("gmail", "gmail", Who::Rivets, vec!["nova".to_string()], Changes::Allow));
        assert!(o.apps[1].account.is_empty(), "an app that needs no account has none");
        assert_eq!(o.accounts.len(), 1);
        assert!(o.accounts[0].connected() && o.accounts[0].name == "sam@example.org");
        assert_eq!(o.items.len(), 1);
        let none = overview(&json!({ "key": false, "can": { "key": true, "change": true }, "library": null, "connected": [] }));
        assert!(!none.key && none.can_key && none.counts.is_none() && none.apps.is_empty());
    }

    #[test]
    fn a_change_in_the_window_is_sent_as_the_server_takes_it() {
        let tools: Vec<Tool> = ["A", "B", "C"].iter().map(|s| Tool { slug: s.to_string(), name: s.to_string(), ..Default::default() }).collect();
        let base = Integration { id: "gmail".into(), entry: "gmail".into(), source: composio::APP_SOURCE.into(), ..Default::default() };
        let all = with_tools(&base, &tools, &["A".into(), "C".into()], false);
        assert_eq!((all.tools_on.clone(), all.tools_off.clone()), (Vec::<String>::new(), vec!["B".to_string()]));
        let chosen = with_tools(&base, &tools, &["A".into()], true);
        assert_eq!((chosen.tools_on.clone(), chosen.tools_off.clone()), (vec!["A".to_string()], Vec::<String>::new()));
        assert!(changes(&all, &all).is_empty());
        let mut after = all.clone();
        after.tools_off = vec!["A".into()];
        after.who = Who::Rivets;
        after.rivets = vec!["nova".into()];
        after.changes = Changes::Allow;
        assert_eq!(changes(&all, &after), vec![json!({ "who": "rivets", "rivets": ["nova"], "changes": "allow" }), json!({ "tool": "A", "on": false }), json!({ "tool": "B", "on": true })]);
        let mut more = chosen.clone();
        more.tools_on.push("B".into());
        assert_eq!(changes(&chosen, &more), vec![json!({ "tool": "B", "on": true })]);
    }

    /// Run by hand against a scratch server, as the test in `remote` is: RIVET_CLOUD_E2E_URL and
    /// RIVET_CLOUD_E2E_TOKEN (a paired computer's token), on a server with a Composio key.
    /// RIVET_CLOUD_E2E_COMPOSIO_APP names the app (gmail by default; an app that needs no account,
    /// such as hackernews, against Composio itself). With a stand-in for Composio,
    /// RIVET_CLOUD_E2E_COMPOSIO_FINISH is its address, and opening the link there finishes the
    /// connect as a browser would. Drives the window's own requests: the overview, the library,
    /// the app's page, Connect, its tools, a switch changed, who can use it, and Disconnect.
    #[test]
    #[ignore]
    fn an_app_is_connected_changed_and_disconnected_through_a_live_server() {
        let server = Server::with_token(&std::env::var("RIVET_CLOUD_E2E_URL").unwrap(), &std::env::var("RIVET_CLOUD_E2E_TOKEN").unwrap()).unwrap();
        let slug = std::env::var("RIVET_CLOUD_E2E_COMPOSIO_APP").unwrap_or_else(|_| "gmail".into());
        let finish = std::env::var("RIVET_CLOUD_E2E_COMPOSIO_FINISH").ok();
        let o = read_overview(&server).unwrap().expect("the server has Composio's API");
        assert!(o.key && o.can_change, "a paired computer on a server with a key: {o:?}");
        assert!(o.apps.iter().all(|a| a.entry != slug), "{slug} is connected already");
        println!("overview: key {}, may change the key {}, {} apps connected", o.key, o.can_key, o.apps.len());

        let (apps, reading) = (0..40)
            .find_map(|_| match read_library(&server).unwrap() {
                (_, true) => {
                    std::thread::sleep(Duration::from_secs(1));
                    None
                }
                got => Some(got),
            })
            .expect("the server read Composio's apps");
        assert!(!reading);
        let lib = library_of(apps);
        let t = lib.get(&slug).cloned().unwrap_or_else(|| panic!("{slug} isn't in the library"));
        println!("library: {} apps, {} categories; {} is {:?}", lib.apps.len(), Library::categories(lib.apps.iter()).len(), t.name, t.sign_in);
        let page = read_app(&server, &slug).unwrap();
        assert!(page.added.is_none() && !page.waiting);

        let opened = std::sync::Mutex::new(String::new());
        let open = |url: &str| {
            *opened.lock().unwrap() = url.to_string();
            if let Some(f) = &finish {
                let id = url.rsplit('/').next().unwrap_or_default();
                let done = std::process::Command::new("curl").args(["-sS", "-f", "-o", "/dev/null", &format!("{f}/finish/{id}")]).status().unwrap();
                assert!(done.success(), "the stand-in finished the connect");
            }
        };
        let (added, account) = connect(&server, &slug, &t.name, &AtomicBool::new(false), &open).unwrap();
        let link = opened.lock().unwrap().clone();
        assert_eq!(added.entry, slug);
        if t.sign_in != SignIn::None {
            assert!(link.starts_with("https://"), "the browser was sent to Composio's page: {link}");
            assert!(account.as_ref().is_some_and(Account::connected), "{account:?}");
        }
        println!("connect: link opened {}, added as {}, account {:?}", !link.is_empty(), added.id, account.as_ref().map(|a| (&a.name, a.connected())));
        let o = read_overview(&server).unwrap().unwrap();
        assert!(o.apps.iter().any(|a| a.entry == slug), "the overview lists it");

        let (tools, on, chosen) = read_tools(&server, &slug).unwrap();
        assert!(!tools.is_empty());
        let before = with_tools(&added, &tools, &on, chosen);
        let first = tools[0].slug.clone();
        let mut after = before.clone();
        (after.who, after.rivets) = (Who::Rivets, vec!["nova".into()]);
        if after.tools_on.is_empty() {
            after.tools_off.push(first.clone());
        } else {
            after.tools_on.retain(|t| *t != first);
        }
        after.changes = Changes::Allow;
        let bodies = changes(&before, &after);
        change(&server, &slug, &bodies).unwrap();
        let (_, on_now, _) = read_tools(&server, &slug).unwrap();
        assert!(!on_now.contains(&first), "{first} is off on the server");
        let now = read_overview(&server).unwrap().unwrap().apps.into_iter().find(|a| a.entry == slug).unwrap();
        assert_eq!((now.who, now.rivets.clone(), now.changes), (Who::Rivets, vec!["nova".to_string()], Changes::Allow));
        println!("tools: {} listed, {} on; sent {} changes, {first} now off; for Nova only, changes allowed", tools.len(), on.len(), bodies.len());

        disconnect(&server, &slug).unwrap();
        let o = read_overview(&server).unwrap().unwrap();
        assert!(o.apps.iter().all(|a| a.entry != slug), "disconnected");
        assert!(read_app(&server, &slug).unwrap().added.is_none());
        println!("disconnect: {slug} gone, {} apps connected", o.apps.len());
    }
}
