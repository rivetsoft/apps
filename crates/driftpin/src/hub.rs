//! Every app's tools through one server: `PROGRAM mcp --all`. Any app on this library can be the
//! hub, so there is no extra program to install and nothing that has to be running. It serves
//! its own tools itself and the other apps' through their own `COMMAND mcp`, found in the
//! registry ([crate::registry]) and, for a family that lists its apps, on the PATH.
//!
//! Each app stays in charge of its own tools: its switches are read by its own server, which
//! also decides whether a call needs the person's OK. When it does, the app answers with the
//! question ([ASK]), the hub asks the person through the assistant's program, and on a yes runs
//! the call again with the OK in hand ([crate::ASKED]).

use std::collections::HashSet;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use serde_json::{Value, json};

use crate::client::{self, Client, Local, Runner, Target};
use crate::registry::{self, Entry, Registry};
use crate::server::{About, Asker, Provider, Reply, serve};
use crate::{Family, refused};

/// The key in a refusal's `_meta` that holds the question an app would have asked the person,
/// had the program that called it been able to ask.
pub const ASK: &str = "driftpin/ask";

/// How long an app has to list its tools, and to answer a call.
const LIST_LIMIT: Duration = Duration::from_secs(10);
const CALL_LIMIT: Duration = Duration::from_secs(120);

/// Every app's tools.
pub struct Hub<'a> {
    /// The app that is serving, with its id: its tools are answered here, not through a program.
    own: Option<(&'a str, &'a dyn Provider)>,
    about: About,
    /// The other apps: id, command, name.
    apps: Vec<(String, String, String)>,
    runner: Box<dyn Runner + Send + Sync + 'a>,
    version: String,
    /// The apps that have listed their tools, by id. Only these are called: an installed
    /// version from before an app had tools would take `mcp` for something to open.
    listed: Mutex<HashSet<String>>,
}

impl<'a> Hub<'a> {
    /// The hub an app of the family `F` serves: itself (`own`, with its id), then the family's
    /// other apps from the registry and the PATH.
    pub fn of<F: Family>(own: Option<(&'a str, &'a dyn Provider)>) -> Hub<'a> {
        let mut entries = Registry::of(F::NAME).entries();
        for (id, program, name) in F::known() {
            if !entries.iter().any(|e| e.id == id)
                && let Some(command) = registry::on_path(program).and_then(|p| p.to_str().map(str::to_string))
            {
                entries.push(Entry { id: id.into(), program: program.into(), name: name.into(), version: String::new(), command, install: registry::Install::System, tools: Vec::new() });
            }
        }
        Hub::new(F::TITLE, own, entries, Box::new(Local))
    }

    /// A hub over these apps, run by `runner`.
    pub fn new(title: &str, own: Option<(&'a str, &'a dyn Provider)>, entries: Vec<Entry>, runner: Box<dyn Runner + Send + Sync + 'a>) -> Hub<'a> {
        let me = own.map(|(_, p)| p.about());
        let mut apps: Vec<(String, String, String)> = entries.into_iter().filter(|e| own.is_none_or(|(id, _)| id != e.id)).map(|e| (e.id, e.command, e.name)).collect();
        apps.sort();
        apps.dedup_by(|a, b| a.0 == b.0);
        let names: Vec<&str> = me.iter().map(|a| a.title.as_str()).chain(apps.iter().map(|a| a.2.as_str())).collect();
        let instructions = format!(
            "Tools for the apps on this computer: {}. Each tool is named for its app (its id, then what it does) and is that app's own: it works whether the app's window is open or not, follows the switches the person set in that app, and asks the person before it changes something.",
            names.join(", ")
        );
        let version = me.as_ref().map(|a| a.version.clone()).unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_string());
        let about = About { name: me.as_ref().map(|a| a.name.clone()).unwrap_or_else(|| "driftpin".into()), title: title.into(), version: version.clone(), instructions };
        Hub { own, about, apps, runner, version, listed: Mutex::default() }
    }

    fn client(&self) -> Client<'_> {
        Client { name: &self.about.name, version: &self.version }
    }

    /// Whether an app has a tool server: it has listed its tools, or does now.
    fn serves(&self, target: &Target) -> bool {
        let mut listed = self.listed.lock().unwrap_or_else(PoisonError::into_inner);
        if !listed.contains(target.id) && client::list(self.runner.as_ref(), target, self.client(), LIST_LIMIT).is_some() {
            listed.insert(target.id.to_string());
        }
        listed.contains(target.id)
    }

    /// The app a tool's full name is for (the longest id that fits, so `notes_x` never takes
    /// `notes_x_search` from an app called `notes_x`), and the tool's own name in it.
    fn find(&self, name: &str) -> Option<(Target<'_>, String)> {
        let mut apps: Vec<&(String, String, String)> = self.apps.iter().collect();
        apps.sort_by_key(|a| std::cmp::Reverse(a.0.len()));
        apps.into_iter().find_map(|(id, command, title)| {
            let own = name.strip_prefix(id.as_str())?.strip_prefix('_')?;
            (!own.is_empty()).then(|| (Target { id, program: command, name: title }, own.to_string()))
        })
    }

    /// Serves on standard input and output until the input closes.
    pub fn serve(&self) {
        serve(self, std::io::stdin().lock(), std::io::stdout().lock());
    }
}

impl Provider for Hub<'_> {
    fn about(&self) -> About {
        About { name: self.about.name.clone(), title: self.about.title.clone(), version: self.about.version.clone(), instructions: self.about.instructions.clone() }
    }

    fn list(&self) -> Vec<Value> {
        let mut tools = self.own.map(|(_, p)| p.list()).unwrap_or_default();
        // Every app at once: each is a program to start.
        let (runner, me) = (self.runner.as_ref(), self.client());
        let lists: Vec<Option<Vec<Value>>> = std::thread::scope(|s| {
            let jobs: Vec<_> = self.apps.iter().map(|(id, command, name)| s.spawn(move || client::list(runner, &Target { id, program: command, name }, me, LIST_LIMIT))).collect();
            jobs.into_iter().map(|j| j.join().unwrap_or_default()).collect()
        });
        let mut listed = self.listed.lock().unwrap_or_else(PoisonError::into_inner);
        for ((id, ..), list) in self.apps.iter().zip(lists) {
            if let Some(list) = list {
                listed.insert(id.clone());
                tools.extend(list);
            }
        }
        tools
    }

    fn call(&self, name: &str, args: &Value, asker: &mut dyn Asker) -> Reply {
        if let Some((id, own)) = self.own
            && (name.strip_prefix(id).is_some_and(|n| n.starts_with('_')) || self.find(name).is_none())
        {
            return own.call(name, args, asker);
        }
        let Some((target, tool)) = self.find(name).filter(|(target, _)| self.serves(target)) else {
            return Err((-32602, format!("There's no tool called {name}. tools/list has the tools.")));
        };
        let run = |asked: bool| client::call(self.runner.as_ref(), &target, &tool, args.clone(), asked, self.client(), CALL_LIMIT).map_err(|e| (e["code"].as_i64().unwrap_or(-32603), e["message"].as_str().unwrap_or("the app's tool server failed").to_string()));
        let first = run(false)?;
        let Some(question) = first.get("_meta").and_then(|m| m.get(ASK)).and_then(Value::as_str) else {
            return Ok(first);
        };
        match asker.ask(question) {
            Some(true) => run(true),
            Some(false) => Ok(refused(format!("The person said no, so nothing changed in {}.", target.name))),
            None => Ok(first),
        }
    }
}

/// A refusal that carries the question the person would have been asked, for a hub to ask.
pub fn asking(mut refusal: Value, question: &str) -> Value {
    refusal["_meta"] = json!({ ASK: question });
    refusal
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::Ran;
    use crate::registry::Install;
    use crate::server::NoAsker;
    use crate::{App, Switches, Tool, answer};

    fn entry(id: &str, name: &str) -> Entry {
        Entry { id: id.into(), program: format!("rivet-{id}"), name: name.into(), version: "1.0.0".into(), command: format!("/usr/bin/rivet-{id}"), install: Install::System, tools: Vec::new() }
    }

    /// Stand-in apps: Files lists one tool that reads and one that changes. The change is refused
    /// with its question until the call comes with the person's OK.
    fn fake(argv: &[&str], input: &[u8], env: &[(String, String)], _: Duration) -> Result<Ran, String> {
        let lines: Vec<Value> = std::str::from_utf8(input).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        let asked = env.iter().any(|(k, _)| k == crate::ASKED);
        let reply = match (argv[0], lines[2]["method"].as_str().unwrap(), lines[2]["params"]["name"].as_str()) {
            ("/usr/bin/rivet-files", "tools/list", _) => json!({ "tools": [{ "name": "files_list", "description": "List a folder." }, { "name": "files_move", "description": "Move a file." }] }),
            ("/usr/bin/rivet-files", _, Some("list")) => json!({ "content": [{ "type": "text", "text": "a.txt" }], "isError": false }),
            ("/usr/bin/rivet-files", _, Some("move")) if asked => json!({ "content": [{ "type": "text", "text": "moved" }], "isError": false }),
            ("/usr/bin/rivet-files", _, Some("move")) => asking(refused("Rivet Files asks the person before a change."), "Let an AI assistant move a file in Rivet Files?"),
            _ => return Ok(Ran { code: Some(1), output: "no such program\n".into() }),
        };
        Ok(Ran { code: Some(0), output: format!("{}\n{}\n", json!({ "jsonrpc": "2.0", "id": 1, "result": {} }), json!({ "jsonrpc": "2.0", "id": 2, "result": reply })) })
    }

    struct Says(Option<bool>, Vec<String>);

    impl Asker for Says {
        fn ask(&mut self, message: &str) -> Option<bool> {
            self.1.push(message.to_string());
            self.0
        }
    }

    #[test]
    fn serves_its_own_tools_and_the_other_apps() {
        let notes: App = App::new("notes", "rivet-notes", "Rivet Notes", "2.0.0", "Notes.", vec![Tool::reads("search", "Search notes", "Find notes.", json!({ "type": "object" }))], |name, _| answer(format!("ran {name}"), json!({}))).with_switches(Switches::default());
        // Notes is in the registry too, as the app serving always is: it isn't run as a program.
        let hub = Hub::new("Rivetsoft apps", Some(("notes", &notes)), vec![entry("notes", "Rivet Notes"), entry("files", "Rivet Files"), entry("gone", "Gone")], Box::new(fake));
        let about = hub.about();
        assert_eq!((about.name.as_str(), about.title.as_str(), about.version.as_str()), ("rivet-notes", "Rivetsoft apps", "2.0.0"));
        assert!(about.instructions.contains("Rivet Notes, Rivet Files, Gone"));
        let names: Vec<String> = hub.list().iter().map(|t| t["name"].as_str().unwrap().to_string()).collect();
        assert_eq!(names, ["notes_search", "files_list", "files_move"], "an app that doesn't answer lists nothing");
        assert_eq!(hub.call("notes_search", &json!({}), &mut NoAsker).unwrap()["content"][0]["text"], "ran search");
        assert_eq!(hub.call("files_list", &json!({}), &mut NoAsker).unwrap()["content"][0]["text"], "a.txt");
        assert_eq!(hub.call("mail_send", &json!({}), &mut NoAsker).unwrap_err().0, -32602);
        // A change: the app's question is asked here, and a yes runs it with the OK in hand.
        let mut yes = Says(Some(true), Vec::new());
        assert_eq!(hub.call("files_move", &json!({}), &mut yes).unwrap()["content"][0]["text"], "moved");
        assert_eq!(yes.1, ["Let an AI assistant move a file in Rivet Files?"]);
        let mut no = Says(Some(false), Vec::new());
        assert_eq!(hub.call("files_move", &json!({}), &mut no).unwrap()["content"][0]["text"], "The person said no, so nothing changed in Rivet Files.");
        // A program that can't ask gets the app's own refusal.
        let r = hub.call("files_move", &json!({}), &mut NoAsker).unwrap();
        assert_eq!((r["isError"].as_bool(), r["content"][0]["text"].as_str()), (Some(true), Some("Rivet Files asks the person before a change.")));
    }

    #[test]
    fn an_app_with_no_tool_server_is_never_called() {
        let calls = std::sync::atomic::AtomicUsize::new(0);
        let old = |_: &[&str], input: &[u8], _: &[(String, String)], _: Duration| {
            if String::from_utf8_lossy(input).contains("tools/call") {
                calls.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
            Ok(Ran { code: Some(1), output: "couldn't open the window\n".into() })
        };
        let hub = Hub::new("Apps", None, vec![entry("reader", "Rivet Reader")], Box::new(old));
        assert!(hub.list().is_empty());
        assert_eq!(hub.call("reader_open_document", &json!({}), &mut NoAsker).unwrap_err().0, -32602);
        assert_eq!(calls.load(std::sync::atomic::Ordering::Relaxed), 0);
    }

    #[test]
    fn the_longest_id_takes_a_name() {
        let hub = Hub::new("Apps", None, vec![entry("notes", "Notes"), entry("notes_x", "Notes X")], Box::new(fake));
        assert_eq!(hub.find("notes_x_search").map(|(t, own)| (t.id.to_string(), own)), Some(("notes_x".into(), "search".into())));
        assert_eq!(hub.find("notes_search").map(|(t, own)| (t.id.to_string(), own)), Some(("notes".into(), "search".into())));
        assert!(hub.find("notes_").is_none());
        assert_eq!(hub.about().name, "driftpin");
    }
}
