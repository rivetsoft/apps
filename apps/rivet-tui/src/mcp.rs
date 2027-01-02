//! `rivet-tui mcp`: the controller for the Rivet apps, over the Model Context Protocol on
//! standard input and output (`rivet_tools::serve`), so an AI assistant can see which Rivet apps
//! are here, install, update or remove them, and use the installed apps' own tools.
//!
//! Installing, updating and removing change the computer, so each takes `confirm`. Without
//! `confirm: true` the tool says what it would do and does nothing, so an assistant can show
//! that to the person first. With it, the person is asked through the assistant's program when
//! that program can ask (MCP elicitation), so the assistant's word isn't the only one.
//!
//! Every installed app with tools (`rivet_tools::known`) has them listed here too, named for the
//! app (`notes_search`), each listed and called through the app's own `PROGRAM mcp`. The
//! person's AI Tools switches in each app's Preferences, and in Rivet Manager's for these own
//! tools, hide a tool and refuse a call to it. Before an app's tool changes something, the
//! person is asked through the assistant's program (MCP elicitation), and the app is told it
//! has their OK. Design: docs/app-tools.md.

use std::collections::HashMap;
use std::process::ExitCode;
use std::sync::Mutex;
use std::time::Duration;

use rivet_install::tools::{call, tools};
use rivet_tools::client::{self, Local, Runner, Target};
use rivet_tools::server::{self, About, Asker, Provider, Reply};
use rivet_tools::{Effect, Switches, known, refused};
use serde_json::Value;

const INSTRUCTIONS: &str = "Tools for Rivetsoft's apps on this computer (a file manager, editor, terminal, notes and more, from github.com/rivetsoft/apps). Use list_apps or app_status to see what is installed and what each channel offers. An app kept at a version (pinned) is never updated until pin_app lets it go. install_app, update_apps, pin_app, remove_app, install_plugin, turn_plugin and remove_plugin change the computer: call them first without confirm to see what they would do, tell the person, and call again with confirm set to true only once they agree. Apps are installed for this user alone, in ~/.local/bin. Softcore, the compositor, also goes on the login screen, which shows the person a password window; if they decline, install_app again tries again. Plugins add to Rivet Notes, Edit and Files (list_plugins); they're off until turned on, and one that's on runs as the person. The tools named for an app (notes_search, files_list, calendar_list_events) are that installed app's own: they work with its files whether its window is open or not, and one that changes something asks the person first.";

/// Whether an argument is there and true.
fn flag(args: &Value, k: &str) -> bool {
    args.get(k).and_then(Value::as_bool).unwrap_or(false)
}

/// Asks the person before one of rivet-tui's own tools changes the computer, as the apps' tools
/// do: `confirm: true` is the assistant's word that they agreed, and an assistant can be talked
/// into giving it by something it read. A program that can ask (MCP elicitation) puts the
/// question to the person; with one that can't, `confirm` is all there is, as before. The
/// refusal to give, or None to go ahead. A call without `confirm` changes nothing, so asks nothing.
fn ask_own(name: &str, args: &Value, switches: &Switches, asker: &mut dyn Asker) -> Option<Value> {
    let tool = tools().into_iter().find(|t| t.name == name)?;
    if !flag(args, "confirm") || !switches.needs_ok(tool.effect) {
        return None;
    }
    match asker.ask(&server::question("rivet-tui", tool.title, args)) {
        Some(false) => Some(refused("The person said no, so nothing changed.".to_string())),
        Some(true) | None => None,
    }
}

/// The name rivet-tui gives itself to the apps' tool servers.
const CLIENT: client::Client = client::Client { name: "rivet-tui", version: env!("CARGO_PKG_VERSION") };
/// How long an app's tool server may take to list its tools, and to answer a call.
const LIST_LIMIT: Duration = Duration::from_secs(30);
const CALL_LIMIT: Duration = Duration::from_secs(120);

/// The person's switches for rivet-tui's own tools (None) or for the app with this program.
type SwitchesOf = Box<dyn Fn(Option<&str>) -> Switches + Sync>;

/// rivet-tui as the controller: its own tools, and the tools of Rivetsoft's apps installed here,
/// named for each app (`notes_search`), listed and called through each app's own tool server.
pub struct Controller {
    apps: Vec<Target<'static>>,
    runner: Box<dyn Runner + Sync>,
    /// The person's switches: for rivet-tui's own tools (None), kept in Rivet Manager's settings,
    /// and for each app (its program), kept in the app's.
    switches: SwitchesOf,
    /// Each app tool as it was last listed, for what it does and its title.
    listed: Mutex<HashMap<String, Value>>,
}

impl Controller {
    /// The controller for this computer: the apps with tools whose program is on the path. Rivet
    /// Manager's are rivet-tui's own, so they aren't listed twice.
    pub fn here() -> Controller {
        let apps = known::APPS.iter().filter(|a| a.id != "manager" && on_path(a.program)).copied().collect();
        Controller {
            apps,
            runner: Box::new(Local),
            switches: Box::new(|program| match program {
                Some(p) => Switches::load(p),
                None => Switches::read(&rivet_install::channel::settings_path()),
            }),
            listed: Mutex::default(),
        }
    }

    fn app_tools(&self, target: &Target) -> Vec<Value> {
        let switches = (self.switches)(Some(target.program));
        let tools: Vec<Value> = client::list(self.runner.as_ref(), target, CLIENT, LIST_LIMIT).unwrap_or_default().into_iter().filter(|t| t["name"].as_str().is_some_and(|n| switches.allows(n))).collect();
        if let Ok(mut listed) = self.listed.lock() {
            for t in &tools {
                if let Some(n) = t["name"].as_str() {
                    listed.insert(n.to_string(), t.clone());
                }
            }
        }
        tools
    }
}

/// Whether a program is on the path.
fn on_path(program: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|path| std::env::split_paths(&path).any(|d| d.join(program).is_file()))
}

impl Provider for Controller {
    fn about(&self) -> About {
        About { name: "rivet-tui".into(), title: "Rivetsoft's apps".into(), version: env!("CARGO_PKG_VERSION").into(), instructions: INSTRUCTIONS.into() }
    }

    fn list(&self) -> Vec<Value> {
        let own = (self.switches)(None);
        let mut list: Vec<Value> = tools().iter().filter(|t| own.allows(t.name)).map(|t| t.listing("")).collect();
        let found: Vec<Vec<Value>> = std::thread::scope(|s| {
            let asked: Vec<_> = self.apps.iter().map(|a| s.spawn(move || self.app_tools(a))).collect();
            asked.into_iter().map(|h| h.join().unwrap_or_default()).collect()
        });
        list.extend(found.into_iter().flatten());
        list
    }

    fn call(&self, name: &str, args: &Value, asker: &mut dyn Asker) -> Reply {
        if tools().iter().any(|t| t.name == name) {
            let own = (self.switches)(None);
            if let Some(no) = server::switched_off("rivet-tui", name, &own) {
                return Ok(no);
            }
            if let Some(no) = ask_own(name, args, &own, asker) {
                return Ok(no);
            }
            return call(name, args);
        }
        let Some((target, own)) = client::find(&self.apps, name) else {
            return Err((-32602, format!("no tool called {name}")));
        };
        let switches = (self.switches)(Some(target.program));
        if let Some(no) = server::switched_off(target.name, name, &switches) {
            return Ok(no);
        }
        let known = self.listed.lock().ok().and_then(|l| l.get(name).cloned());
        let Some(tool) = known.or_else(|| self.app_tools(target).into_iter().find(|t| t["name"] == name)) else {
            return Err((-32602, format!("no tool called {name}")));
        };
        let effect = Effect::of(&tool);
        let title = tool["title"].as_str().unwrap_or(name);
        if let Some(no) = server::ask_first(target.name, title, effect, args, &switches, false, asker) {
            return Ok(no);
        }
        let asked = switches.needs_ok(effect);
        client::call(self.runner.as_ref(), target, &own, args.clone(), asked, CLIENT, CALL_LIMIT).map_err(|e| (e["code"].as_i64().unwrap_or(-32603), e["message"].as_str().unwrap_or("the app's tool server failed").to_string()))
    }
}

pub fn serve() -> ExitCode {
    rivet_tools::serve_stdio(&Controller::here());
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_tools::client::Ran;
    use serde_json::json;

    /// Rivet Notes' tool server, stood in for: two tools, one that changes, and a call answered
    /// with its name and whether the person's OK came with it.
    fn notes(argv: &[&str], input: &[u8], env: &[(String, String)], _: Duration) -> Result<Ran, String> {
        assert_eq!(argv, ["rivet-notes", "mcp"]);
        let msg: Value = serde_json::from_str(std::str::from_utf8(input).unwrap().lines().nth(2).unwrap()).unwrap();
        let result = match msg["method"].as_str() {
            Some("tools/list") => json!({ "tools": [
                { "name": "notes_search", "title": "Search notes", "description": "Find notes.", "annotations": { "readOnlyHint": true } },
                { "name": "notes_tick_todo", "title": "Check or uncheck a todo", "description": "Tick one.", "annotations": { "readOnlyHint": false, "destructiveHint": false } },
                { "name": "notes_write_note", "title": "Write a note", "description": "Replace one.", "annotations": { "readOnlyHint": false, "destructiveHint": true } },
            ] }),
            _ => {
                let asked = env.iter().any(|(k, _)| k == rivet_tools::ASKED);
                json!({ "content": [{ "type": "text", "text": format!("{} asked={asked}", msg["params"]["name"].as_str().unwrap()) }], "isError": false })
            }
        };
        Ok(Ran { code: Some(0), output: format!("{}\n{}\n", json!({ "id": 1, "result": {} }), json!({ "id": 2, "result": result })) })
    }

    fn controller(own: Switches, app: Switches) -> Controller {
        Controller { apps: vec![known::by_program("rivet-notes").unwrap()], runner: Box::new(notes), switches: Box::new(move |p| if p.is_some() { app.clone() } else { own.clone() }), listed: Mutex::default() }
    }

    struct Says(Option<bool>, Vec<String>);

    impl Asker for Says {
        fn ask(&mut self, message: &str) -> Option<bool> {
            self.1.push(message.to_string());
            self.0
        }
    }

    fn session(c: &Controller, messages: &[Value]) -> Vec<Value> {
        let text: String = messages.iter().map(|m| format!("{m}\n")).collect();
        let mut out = Vec::new();
        rivet_tools::serve(c, text.as_bytes(), &mut out);
        String::from_utf8(out).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect()
    }

    #[test]
    fn handshake_and_tools() {
        let c = controller(Switches::default(), Switches::default());
        let r = session(
            &c,
            &[
                json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "t", "version": "1" } } }),
                json!({ "jsonrpc": "2.0", "id": 2, "method": "initialize", "params": { "protocolVersion": "1999-01-01" } }),
                json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
                json!({ "jsonrpc": "2.0", "id": "a", "method": "tools/list" }),
                json!({ "jsonrpc": "2.0", "id": 3, "method": "resources/list" }),
                json!({ "jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": { "name": "format_disk" } }),
            ],
        );
        assert_eq!(r[0]["result"]["protocolVersion"], "2025-06-18");
        assert_eq!(r[0]["result"]["serverInfo"]["name"], "rivet-tui");
        // A version it doesn't know gets its newest.
        assert_eq!(r[1]["result"]["protocolVersion"], rivet_tools::server::VERSIONS[0]);
        let names: Vec<&str> = r[2]["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
        assert_eq!(names, ["list_apps", "app_status", "install_app", "update_apps", "pin_app", "remove_app", "list_plugins", "install_plugin", "turn_plugin", "remove_plugin", "doctor", "notes_search", "notes_tick_todo", "notes_write_note"]);
        assert_eq!(r[2]["id"], "a");
        assert_eq!(r[3]["error"]["code"], -32601);
        assert_eq!(r[4]["error"]["code"], -32602);
    }

    /// `confirm: true` is the assistant's word. Where its program can ask, the person's word is
    /// what counts; where it can't, confirm goes ahead as it always has.
    #[test]
    fn its_own_changes_ask_the_person_when_the_program_can() {
        let on = Switches::default();
        let go = json!({ "app": "notes", "confirm": true });
        // A dry run, or a tool that only reads, asks nothing.
        let mut asker = Says(Some(false), Vec::new());
        assert!(ask_own("install_app", &json!({ "app": "notes" }), &on, &mut asker).is_none());
        assert!(ask_own("list_apps", &json!({ "confirm": true }), &on, &mut asker).is_none());
        assert!(asker.1.is_empty());
        // Confirmed by the assistant, refused by the person: nothing happens.
        let no = ask_own("install_app", &go, &on, &mut asker).expect("refused");
        assert_eq!(no["isError"], true);
        assert!(no["content"][0]["text"].as_str().unwrap().contains("said no"));
        assert!(asker.1[0].starts_with("Let an AI assistant install an app in rivet-tui?") && asker.1[0].contains("\"notes\""), "{}", asker.1[0]);
        // Agreed, or a program that can't ask: it goes ahead.
        assert!(ask_own("install_app", &go, &on, &mut Says(Some(true), Vec::new())).is_none());
        assert!(ask_own("install_app", &go, &on, &mut Says(None, Vec::new())).is_none());
        // With Ask first off, a change isn't asked about and a removal still is.
        let quiet = Switches { ask: false, ..Switches::default() };
        let mut asker = Says(Some(false), Vec::new());
        assert!(ask_own("install_app", &go, &quiet, &mut asker).is_none());
        assert!(ask_own("turn_plugin", &json!({ "plugin": "case", "on": true, "confirm": true }), &quiet, &mut asker).is_none());
        assert!(ask_own("remove_app", &go, &quiet, &mut asker).is_some());
        assert!(ask_own("remove_plugin", &json!({ "plugin": "case", "confirm": true }), &quiet, &mut asker).is_some());
        assert_eq!(asker.1.len(), 2);
        // Through the controller, a no stops the call before anything is looked up or fetched.
        let c = controller(Switches::default(), Switches::default());
        let r = c.call("remove_app", &go, &mut Says(Some(false), Vec::new())).unwrap();
        assert_eq!(r["isError"], true);
    }

    #[test]
    fn switches_hide_tools_of_its_own_and_the_apps() {
        let own = Switches { off: vec!["remove_app".into()], ..Switches::default() };
        let app = Switches { off: vec!["notes_search".into()], ..Switches::default() };
        let c = controller(own, app);
        let names: Vec<String> = c.list().iter().map(|t| t["name"].as_str().unwrap().to_string()).collect();
        assert!(!names.contains(&"remove_app".to_string()) && !names.contains(&"notes_search".to_string()) && names.contains(&"notes_tick_todo".to_string()));
        let mut asker = Says(Some(true), Vec::new());
        let no = c.call("notes_search", &json!({}), &mut asker).unwrap();
        assert!(no["content"][0]["text"].as_str().unwrap().contains("turned off notes_search in Rivet Notes' Preferences"));
        assert_eq!(c.call("remove_app", &json!({ "app": "snip" }), &mut asker).unwrap()["isError"], true);
        let off = controller(Switches::default(), Switches { on: false, ..Switches::default() });
        assert_eq!(off.list().len(), tools().len());
        assert!(asker.1.is_empty());
    }

    #[test]
    fn an_apps_change_asks_the_person_through_this_program() {
        let c = controller(Switches::default(), Switches::default());
        let text = |r: Reply| r.unwrap()["content"][0]["text"].as_str().unwrap().to_string();
        let mut yes = Says(Some(true), Vec::new());
        assert_eq!(text(c.call("notes_search", &json!({ "query": "x" }), &mut yes)), "search asked=false", "reading asks nothing");
        assert!(yes.1.is_empty());
        assert_eq!(text(c.call("notes_tick_todo", &json!({ "note": "Inbox" }), &mut yes)), "tick_todo asked=true");
        assert!(yes.1[0].starts_with("Let an AI assistant check or uncheck a todo in Rivet Notes?"), "{}", yes.1[0]);
        assert!(text(c.call("notes_write_note", &json!({}), &mut Says(Some(false), Vec::new()))).contains("said no"));
        assert!(text(c.call("notes_write_note", &json!({}), &mut Says(None, Vec::new()))).contains("always asks the person"));
        // With Ask first off, a change goes ahead and a tool that destroys still asks.
        let c = controller(Switches::default(), Switches { ask: false, ..Switches::default() });
        let mut yes = Says(Some(true), Vec::new());
        assert_eq!(text(c.call("notes_tick_todo", &json!({}), &mut yes)), "tick_todo asked=false");
        assert_eq!(text(c.call("notes_write_note", &json!({}), &mut yes)), "write_note asked=true");
        assert_eq!(yes.1.len(), 1);
    }
}
