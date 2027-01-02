//! App tools: what a Rivet app lets an AI assistant do, declared once and served the same way in
//! every app. An app lists its tools ([Tool]): a short name, a title, a description, the schema
//! of its arguments and whether it reads, changes or destroys something ([Effect]). They are
//! served over the Model Context Protocol on standard input and output as `PROGRAM mcp`
//! ([server]), named `APP_NAME` (`notes_search`), with the person's switches from the app's
//! Preferences applied ([Switches]) and the person's OK asked for before a change where it's
//! needed. `PROGRAM mcp --all` serves every installed Rivetsoft app's tools ([hub]), found in the
//! registry each app writes itself into when it starts ([announce], [registry]). A controller
//! (rivet-tui, a Rivet's computer) lists and calls the apps' tools through [client]. Design and
//! rules: docs/app-tools.md.
//!
//! The protocol, the switches, the registry and the hub are Driftpin (crates/driftpin, from
//! rivetsoft/driftpin), a library any desktop app can use. This crate is Rivetsoft's layer over
//! it ([Rivet]): the switches in each app's own settings file (`rivet_xdg::settings`), the
//! registry's folder, the apps known to have tools ([known]) and the older name for a
//! controller's OK ([ASKED]).

#![forbid(unsafe_code)]

pub use driftpin::{Effect, Family, KEYS, Keys, Switches, Tool, answer, first_sentence, full_name, hub, refused, registry, said, setup, valid_name};

pub mod check;
pub mod known;

pub use server::{About, Asker, Provider, Reply, serve, serve_stdio};

/// Set (to anything) in a tool server's environment by a controller that has the person's OK
/// already, or answers for them: the server asks nothing. Driftpin's own name for it
/// (`driftpin::ASKED`) counts too.
pub const ASKED: &str = "RIVET_TOOLS_ASKED";

/// The Rivetsoft apps as a family: one registry (`~/.local/share/rivet-tools/apps`), the
/// switches in each app's settings file, and the apps with tools for `PROGRAM mcp --all`.
pub struct Rivet;

impl Family for Rivet {
    const NAME: &'static str = "rivet-tools";
    const TITLE: &'static str = "Rivetsoft apps";
    const ALSO_ASKED: Option<&'static str> = Some(ASKED);

    fn switches(program: &str) -> Switches {
        let mut s = Switches::from_file(&rivet_xdg::settings::Settings::load(program));
        // Rivet Manager's tools are rivet-tui's own too, and are switched off under the names
        // rivet-tui lists (`remove_app`), so one switch turns a tool off in both.
        if program == "rivet-manager" {
            s.off = s.off.iter().map(|n| full_name("manager", n)).collect();
        }
        s
    }

    fn known() -> Vec<(&'static str, &'static str, &'static str)> {
        known::APPS.iter().map(|a| (a.id, a.program, a.name)).collect()
    }
}

/// An app's settings file holds its switches (`Switches::from_file`, `Switches::store`).
impl Keys<Rivet> for rivet_xdg::settings::Settings {
    fn get(&self, key: &str) -> Option<&str> {
        rivet_xdg::settings::Settings::get(self, key)
    }

    fn set(&mut self, key: &str, value: &str) {
        rivet_xdg::settings::Settings::set(self, key, value);
    }

    fn remove(&mut self, key: &str) {
        rivet_xdg::settings::Settings::remove(self, key);
    }
}

/// An app's tools: what it declares, and the code that runs them. `App::serve()` is the whole
/// of `PROGRAM mcp`, and of `PROGRAM mcp --all`.
pub type App<'a> = driftpin::server::AppIn<'a, Rivet>;

/// The protocol over standard input and output (`driftpin::server`), for Rivetsoft's apps.
pub mod server {
    pub use crate::{ASKED, App};
    pub use driftpin::server::{About, AppIn, Asker, MAX_SHOWN, NoAsker, Provider, Reply, VERSIONS, ask_first, question, serve, serve_stdio, switched_off};
}

/// A controller's side (`driftpin::client`): listing other apps' tools and calling them.
pub mod client {
    use std::time::Duration;

    pub use driftpin::client::{Client, Local, Ran, Runner, Target, answer, call_with, find, last_line, list, named, session};
    use serde_json::Value;

    /// Calls the tool `tool` (its own name) at the app's tool server, as `driftpin::client::call`
    /// does. `asked`: the person's OK is in hand, or the controller answers for them, so the
    /// server asks nothing. It is said under both names ([crate::ASKED] and Driftpin's), so an
    /// app from before Driftpin hears it too.
    pub fn call(runner: &dyn Runner, target: &Target, tool: &str, arguments: Value, asked: bool, client: Client, limit: Duration) -> Result<Value, Value> {
        let env = if asked { vec![(crate::ASKED.to_string(), "1".to_string()), (driftpin::ASKED.to_string(), "1".to_string())] } else { Vec::new() };
        call_with(runner, target, tool, arguments, &env, client, limit)
    }
}

/// Writes this running app down in the registry, so `mcp --all` in any Rivetsoft app finds it
/// however it was installed: call it when the window starts, with what the app's tool server is
/// made from. Nothing is written in a screenshot run or a check (`rivet_xdg::settings::hold`),
/// or for a build in a cargo `target` folder.
pub fn announce(id: &str, program: &str, name: &str, version: &str, tools: &[Tool]) {
    if rivet_xdg::settings::held() {
        return;
    }
    if let Some(entry) = registry::Entry::here(id, program, name, version, tools) {
        let _ = registry::Registry::of(Rivet::NAME).announce(&entry);
    }
}

/// The command that runs this copy of the running app (`/usr/bin/rivet-notes`, the AppImage
/// file), and the lines for an AI program's settings made from it: for this app alone, or for
/// each Rivetsoft app that has tools through `mcp --all`. None when the program's path isn't text.
pub fn own_setup(all: bool) -> Option<String> {
    let here = registry::Here::now();
    let program = here.exe.file_name()?.to_str()?.to_string();
    let (command, _) = here.command(&program);
    Some(setup::json(if all { "rivetsoft" } else { &program }, command.to_str()?, all))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn switches_are_kept_in_an_apps_settings_file() {
        let f = rivet_xdg::settings::Settings::parse("theme=dark\n");
        let s = Switches::from_file(&f);
        assert_eq!(s, Switches::default());
        let mut f = rivet_xdg::settings::Settings::parse("theme=dark\nai_tools_off=notes_search, bad name ,notes_tick_todo\nai_tools_ask=false\n");
        let mut s = Switches::from_file(&f);
        assert_eq!(s.off, ["notes_search", "notes_tick_todo"]);
        assert!(!s.needs_ok(Effect::Changes) && s.needs_ok(Effect::Destroys), "a tool that destroys always asks");
        s.set("notes_search", true);
        s.set("notes_write_note", false);
        s.on = false;
        s.store(&mut f);
        assert_eq!(f.text(), "theme=dark\nai_tools_off=notes_tick_todo,notes_write_note\nai_tools_ask=false\nai_tools=false\n");
        assert!(!Switches::from_file(&f).allows("notes_open_note"), "the main switch turns every tool off");
        s.off.clear();
        s.store(&mut f);
        assert_eq!(f.get("ai_tools_off"), None);
    }

    #[test]
    fn a_controllers_ok_is_said_under_both_names() {
        let seen = std::sync::Mutex::new(Vec::new());
        let run = |_: &[&str], _: &[u8], env: &[(String, String)], _: std::time::Duration| {
            seen.lock().unwrap().push(env.iter().map(|(k, _)| k.clone()).collect::<Vec<_>>());
            Ok(client::Ran { code: Some(0), output: format!("{}\n", json!({ "jsonrpc": "2.0", "id": 2, "result": {} })) })
        };
        let notes = known::by_program("rivet-notes").unwrap();
        let me = client::Client { name: "t", version: "1" };
        client::call(&run, &notes, "add_note", json!({}), true, me, std::time::Duration::from_secs(1)).unwrap();
        client::call(&run, &notes, "search", json!({}), false, me, std::time::Duration::from_secs(1)).unwrap();
        assert_eq!(*seen.lock().unwrap(), [vec!["RIVET_TOOLS_ASKED".to_string(), "DRIFTPIN_ASKED".to_string()], Vec::new()]);
    }

    #[test]
    fn the_family_is_rivetsoft() {
        assert_eq!((Rivet::NAME, Rivet::TITLE), ("rivet-tools", "Rivetsoft apps"));
        assert!(Rivet::known().contains(&("notes", "rivet-notes", "Rivet Notes")));
        // An app's tools are its family's: the type every app's `mcp::app()` gives.
        let app: App = App::new("notes", "rivet-notes", "Rivet Notes", "1.0.0", "Notes.", vec![Tool::reads("search", "Search notes", "Find notes.", json!({ "type": "object" }))], |name, _| answer(format!("ran {name}"), json!({}))).with_switches(Switches::default());
        assert_eq!(app.list()[0]["name"], "notes_search");
    }
}
