//! `rivetctl mcp`: the controller for the Rivet apps, over the Model Context Protocol on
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

use rivet_install::catalog;
use rivet_install::channel::Channel;
use rivet_install::releases::Version;
use rivet_install::tools::tools;
use rivet_tools::client::{self, Local, Runner, Target};
use rivet_tools::server::{self, About, Asker, Provider, Reply};
use rivet_tools::{Effect, Switches, answer, known, refused};
use serde_json::{Value, json};

use crate::apps::{self, Done, World};

const INSTRUCTIONS: &str = "Tools for Rivetsoft's apps on this computer (a file manager, editor, terminal, notes and more, from github.com/rivetsoft/apps). Use list_apps or app_status to see what is installed and what each channel offers. An app kept at a version (pinned) is never updated until pin_app lets it go. install_app, update_apps, pin_app, remove_app, install_plugin, turn_plugin and remove_plugin change the computer: call them first without confirm to see what they would do, tell the person, and call again with confirm set to true only once they agree. Apps are installed for this user alone, in ~/.local/bin. Softcore, the compositor, also goes on the login screen, which shows the person a password window; if they decline, install_app again tries again. Plugins add to Rivet Notes, Edit and Files (list_plugins); they're off until turned on, and one that's on runs as the person. The tools named for an app (notes_search, files_list, calendar_list_events) are that installed app's own: they work with its files whether its window is open or not, and one that changes something asks the person first.";

fn flag(args: &Value, k: &str) -> bool {
    args.get(k).and_then(Value::as_bool).unwrap_or(false)
}

fn call(name: &str, args: &Value) -> Result<Value, (i64, String)> {
    let held = flag(args, "held");
    let confirm = flag(args, "confirm");
    let app = args.get("app").and_then(Value::as_str);
    Ok(match name {
        "list_apps" => {
            let w = World::load(held);
            let list: Vec<Value> = apps::ordered(&w.rows)
                .iter()
                .map(|r| apps::row_json(&w, r))
                .collect();
            let lines: Vec<String> = apps::ordered(&w.rows)
                .iter()
                .map(|r| {
                    let have = r
                        .installed
                        .as_ref()
                        .map(|i| format!("{} installed", apps::short(i.version.as_ref())))
                        .unwrap_or_else(|| "not installed".into());
                    let up = match (r.update(), &r.pinned) {
                        (Some((_, v)), _) => format!(", update to {}", v.short()),
                        (None, Some(p)) => match r.available() {
                            Some((_, v)) => format!(", kept at {}, {} waits", p.short(), v.short()),
                            None => format!(", kept at {}", p.short()),
                        },
                        (None, None) => String::new(),
                    };
                    format!(
                        "{} ({}): {have}{up}, follows {}",
                        r.entry.title,
                        r.entry.id,
                        r.channel.name()
                    )
                })
                .collect();
            let mut text = lines.join("\n");
            if let Some(e) = &w.offline {
                text = format!(
                    "GitHub couldn't be reached ({e}); these are the releases from the last check.\n{text}"
                );
            }
            answer(text, json!({ "apps": list, "offline": w.offline }))
        }
        "app_status" => {
            let Some(app) = app else {
                return Err((-32602, "app_status needs app".into()));
            };
            let w = World::load(held);
            match w.find(app, held) {
                Ok(r) => {
                    let data = apps::row_json(&w, r);
                    answer(
                        serde_json::to_string_pretty(&data).unwrap_or_default(),
                        data,
                    )
                }
                Err(e) => refused(e),
            }
        }
        "install_app" | "update_apps" => {
            let install = name == "install_app";
            if install && app.is_none() {
                return Err((-32602, "install_app needs app".into()));
            }
            let channel = match args.get("channel").and_then(Value::as_str) {
                Some(c) => match Channel::parse(c) {
                    Some(c) => Some(c),
                    None => {
                        return Err((
                            -32602,
                            format!("{c} isn't a channel: use stable, alpha or edge"),
                        ));
                    }
                },
                None => None,
            };
            let mut w = World::load(held);
            let picked: Vec<String> = match app {
                Some(a) => match w.find(a, held) {
                    Ok(r) if !install && r.installed.is_none() => {
                        return Ok(refused(format!(
                            "{} isn't installed, so there is nothing to update; install_app installs it",
                            r.entry.title
                        )));
                    }
                    Ok(r) => vec![r.entry.id.clone()],
                    Err(e) => return Ok(refused(e)),
                },
                None => rivet_install::state::updates(&w.rows)
                    .iter()
                    .map(|r| r.entry.id.clone())
                    .collect(),
            };
            if picked.is_empty() {
                return Ok(answer(apps::up_to_date(&w.rows), json!({ "done": [] })));
            }
            if !confirm {
                let plan: Vec<Value> = picked
                    .iter()
                    .filter_map(|id| w.rows.iter().find(|r| &r.entry.id == id))
                    .map(|r| {
                        let c = channel.unwrap_or(r.channel);
                        let offered = catalog::latest(&r.entry, &w.releases, c).map(|(_, v)| v);
                        let have = r.installed.as_ref().and_then(|i| i.version.as_ref()).map(|v| v.to_string());
                        let offered = offered.filter(|_| r.pinned.is_none());
                        json!({ "app": r.entry.id, "title": r.entry.title, "channel": c.name(), "installed": have, "would_install": offered.map(|v| v.to_string()), "pinned": r.pinned.as_ref().map(|v| v.to_string()) })
                    })
                    .collect();
                let text = plan
                    .iter()
                    .map(|p| {
                        if let Some(k) = p["pinned"].as_str() {
                            return format!(
                                "{}: kept at {k}, so nothing would change (pin_app with unpin: true lets it update)",
                                p["title"].as_str().unwrap_or("")
                            );
                        }
                        let to = p["would_install"]
                            .as_str()
                            .unwrap_or("nothing (no release on that channel)");
                        let from = p["installed"]
                            .as_str()
                            .map(|v| format!(" over {v}"))
                            .unwrap_or_default();
                        let login = if p["app"] == "softcore" {
                            ", and add it to the login screen if it isn't there (a password window asks the person first)"
                        } else {
                            ""
                        };
                        format!(
                            "{}: would install {to}{from} from the {} channel{login}",
                            p["title"].as_str().unwrap_or(""),
                            p["channel"].as_str().unwrap_or("")
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                return Ok(answer(
                    format!(
                        "Nothing changed yet.\n{text}\nCall {name} again with confirm set to true to go ahead."
                    ),
                    json!({ "confirmed": false, "plan": plan }),
                ));
            }
            if let Some(c) = channel {
                for id in &picked {
                    if let Err(e) = rivet_install::channel::set_own(id, Some(c)) {
                        return Ok(refused(e));
                    }
                }
                w = World::from(w.releases, w.offline, held);
            }
            let mut done = Vec::new();
            let mut lines = Vec::new();
            let mut failed = false;
            for id in &picked {
                let Some(r) = w.rows.iter().find(|r| &r.entry.id == id) else {
                    continue;
                };
                match apps::install(r, &|_| {}) {
                    Ok(Done::Installed(v)) => {
                        lines.push(format!("Installed {} {}.", r.entry.title, v.label()));
                        done.push(json!({ "app": id, "ok": true, "installed": v.to_string() }));
                    }
                    Ok(Done::Already(v)) => {
                        lines.push(format!(
                            "{} {} is already installed.",
                            r.entry.title,
                            v.label()
                        ));
                        done.push(json!({ "app": id, "ok": true, "already": v.to_string() }));
                    }
                    Ok(Done::Kept(v)) => {
                        lines.push(format!(
                            "{} is kept at {}; its update waits.",
                            r.entry.title,
                            v.label()
                        ));
                        done.push(json!({ "app": id, "ok": true, "kept": v.to_string() }));
                    }
                    Err(e) => {
                        failed = true;
                        lines.push(format!("{}: {e}", r.entry.title));
                        done.push(json!({ "app": id, "ok": false, "error": e }));
                    }
                }
            }
            let mut r = answer(lines.join("\n"), json!({ "confirmed": true, "done": done }));
            r["isError"] = failed.into();
            r
        }
        "pin_app" => {
            let Some(app) = app else {
                return Err((-32602, "pin_app needs app".into()));
            };
            let version = args.get("version").and_then(Value::as_str);
            let unpin = flag(args, "unpin");
            let w = if version.is_some() {
                World::load(held)
            } else {
                World::cached(held)
            };
            let r = match w.find(app, held) {
                Ok(r) => r,
                Err(e) => return Ok(refused(e)),
            };
            let have = r.installed.as_ref().and_then(|i| i.version.as_ref());
            if !confirm {
                let what = match (unpin, version) {
                    (true, _) if r.pinned.is_none() => {
                        return Ok(refused(format!(
                            "{} isn't kept at a version",
                            r.entry.title
                        )));
                    }
                    (true, _) => format!("pin_app would let {} update again", r.entry.title),
                    (false, Some(v))
                        if have.is_none_or(|h| Some(h) != Version::parse(v).as_ref()) =>
                    {
                        format!(
                            "pin_app would install {} {v}{} and keep it there",
                            r.entry.title,
                            have.map(|h| format!(" over {h}")).unwrap_or_default()
                        )
                    }
                    (false, _) => match have.map(|h| h.to_string()).or(version.map(String::from)) {
                        Some(v) => format!("pin_app would keep {} at {v}", r.entry.title),
                        None => {
                            return Ok(refused(format!(
                                "{} isn't installed; give a version to install and keep",
                                r.entry.title
                            )));
                        }
                    },
                };
                return Ok(answer(
                    format!(
                        "Nothing changed yet. {what}. Call pin_app again with confirm set to true to go ahead."
                    ),
                    json!({ "confirmed": false, "app": r.entry.id }),
                ));
            }
            if unpin {
                return Ok(match apps::unpin_app(r) {
                    Ok(()) => answer(
                        format!("{} updates again.", r.entry.title),
                        json!({ "confirmed": true, "app": r.entry.id, "pinned": null, "update": r.available().map(|(_, v)| v.to_string()) }),
                    ),
                    Err(e) => refused(e),
                });
            }
            match apps::pin_app(&w, r, version, &|_| {}) {
                Ok(v) => answer(
                    format!(
                        "{} stays at {} until it's let go.",
                        r.entry.title,
                        v.label()
                    ),
                    json!({ "confirmed": true, "app": r.entry.id, "pinned": v.to_string() }),
                ),
                Err(e) => refused(e),
            }
        }
        "remove_app" => {
            let Some(app) = app else {
                return Err((-32602, "remove_app needs app".into()));
            };
            let w = World::cached(held);
            let r = match w.find(app, held) {
                Ok(r) => r,
                Err(e) => return Ok(refused(e)),
            };
            if !confirm {
                let login = if r.session.is_some_and(|s| s.ours()) {
                    ", and take it off the login screen (a password window asks the person first)"
                } else {
                    ""
                };
                let what = match &r.installed {
                    Some(i) if i.ours => format!(
                        "Nothing changed yet. remove_app would remove {} {} ({}), its launcher entry and icons{login}; its settings and documents stay. Call remove_app again with confirm set to true to go ahead.",
                        r.entry.title,
                        apps::short(i.version.as_ref()),
                        i.path.display()
                    ),
                    None if !login.is_empty() => format!(
                        "Nothing changed yet. {} is already removed, but the login screen still lists it: remove_app would take it off (a password window asks the person first). Call remove_app again with confirm set to true to go ahead.",
                        r.entry.title
                    ),
                    Some(i) => {
                        return Ok(refused(format!(
                            "{} can't be removed here: {}",
                            r.entry.title,
                            i.left_alone()
                        )));
                    }
                    None => return Ok(refused(format!("{} isn't installed", r.entry.title))),
                };
                return Ok(answer(
                    what,
                    json!({ "confirmed": false, "app": r.entry.id }),
                ));
            }
            match apps::remove(r) {
                Ok(()) => answer(
                    format!(
                        "Removed {}. Its settings and documents are still there.",
                        r.entry.title
                    ),
                    json!({ "confirmed": true, "app": r.entry.id, "removed": true }),
                ),
                Err(e) => refused(e),
            }
        }
        "list_plugins" => {
            let (listed, error) = match rivet_install::plugins::fetch() {
                Ok(l) => (Some(l), None),
                Err(e) => (None, Some(e)),
            };
            let rows = rivet_install::plugins::look(listed.as_deref());
            let mut text: String = rows.iter().map(|p| format!("{}\n", crate::plugins::row_line(p))).collect();
            if rows.is_empty() {
                text = "No plugins yet.".into();
            }
            if let Some(e) = &error {
                text = format!("{e}; these are the plugins installed here.\n{text}");
            }
            answer(text, json!({ "plugins": rows.iter().map(crate::plugins::row_json).collect::<Vec<_>>(), "list_error": error }))
        }
        "install_plugin" | "remove_plugin" | "turn_plugin" => {
            let Some(id) = args.get("plugin").and_then(Value::as_str) else {
                return Err((-32602, format!("{name} needs plugin")));
            };
            let on = args.get("on").and_then(Value::as_bool);
            if name == "turn_plugin" && on.is_none() {
                return Err((-32602, "turn_plugin needs on".into()));
            }
            let listed = if name == "install_plugin" {
                match rivet_install::plugins::fetch() {
                    Ok(l) => l,
                    Err(e) => return Ok(refused(e)),
                }
            } else {
                Vec::new()
            };
            let here = rivet_install::plugins::look(Some(&listed));
            let Some(p) = here.iter().find(|p| p.id == id) else {
                return Ok(refused(format!("No plugin called {id} is here or in the plugin list; list_plugins has every id.")));
            };
            match crate::plugins::plan(name, p, on) {
                Err(e) => refused(e),
                Ok(what) if !confirm => answer(format!("Nothing changed yet. {name} would {what}. Call {name} again with confirm set to true to go ahead."), json!({ "plugin": id, "done": false })),
                Ok(_) => match crate::plugins::act(name, p, on) {
                    Ok(done) => answer(done, json!({ "plugin": id, "done": true })),
                    Err(e) => refused(e),
                },
            }
        }
        "doctor" => {
            let w = World::cached(true);
            let report = crate::doctor::run(&w.rows);
            answer(crate::doctor::text(&report), crate::doctor::json(&report))
        }
        other => return Err((-32602, format!("no tool called {other}"))),
    })
}

/// Asks the person before one of rivetctl's own tools changes the computer, as the apps' tools
/// do: `confirm: true` is the assistant's word that they agreed, and an assistant can be talked
/// into giving it by something it read. A program that can ask (MCP elicitation) puts the
/// question to the person; with one that can't, `confirm` is all there is, as before. The
/// refusal to give, or None to go ahead. A call without `confirm` changes nothing, so asks nothing.
fn ask_own(name: &str, args: &Value, switches: &Switches, asker: &mut dyn Asker) -> Option<Value> {
    let tool = tools().into_iter().find(|t| t.name == name)?;
    if !flag(args, "confirm") || !switches.needs_ok(tool.effect) {
        return None;
    }
    match asker.ask(&server::question("rivetctl", tool.title, args)) {
        Some(false) => Some(refused("The person said no, so nothing changed.".to_string())),
        Some(true) | None => None,
    }
}

/// The name rivetctl gives itself to the apps' tool servers.
const CLIENT: client::Client = client::Client {
    name: "rivetctl",
    version: env!("CARGO_PKG_VERSION"),
};
/// How long an app's tool server may take to list its tools, and to answer a call.
const LIST_LIMIT: Duration = Duration::from_secs(30);
const CALL_LIMIT: Duration = Duration::from_secs(120);

/// The person's switches for rivetctl's own tools (None) or for the app with this program.
type SwitchesOf = Box<dyn Fn(Option<&str>) -> Switches + Sync>;

/// rivetctl as the controller: its own tools, and the tools of Rivetsoft's apps installed here,
/// named for each app (`notes_search`), listed and called through each app's own tool server.
pub struct Controller {
    apps: Vec<Target<'static>>,
    runner: Box<dyn Runner + Sync>,
    /// The person's switches: for rivetctl's own tools (None), kept in Rivet Manager's settings,
    /// and for each app (its program), kept in the app's.
    switches: SwitchesOf,
    /// Each app tool as it was last listed, for what it does and its title.
    listed: Mutex<HashMap<String, Value>>,
}

impl Controller {
    /// The controller for this computer: the apps with tools whose program is on the path.
    pub fn here() -> Controller {
        let apps = known::APPS
            .iter()
            .filter(|a| on_path(a.program))
            .copied()
            .collect();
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
        let tools: Vec<Value> = client::list(self.runner.as_ref(), target, CLIENT, LIST_LIMIT)
            .unwrap_or_default()
            .into_iter()
            .filter(|t| t["name"].as_str().is_some_and(|n| switches.allows(n)))
            .collect();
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
    std::env::var_os("PATH")
        .is_some_and(|path| std::env::split_paths(&path).any(|d| d.join(program).is_file()))
}

impl Provider for Controller {
    fn about(&self) -> About {
        About {
            name: "rivetctl".into(),
            title: "Rivetsoft's apps".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            instructions: INSTRUCTIONS.into(),
        }
    }

    fn list(&self) -> Vec<Value> {
        let own = (self.switches)(None);
        let mut list: Vec<Value> = tools()
            .iter()
            .filter(|t| own.allows(t.name))
            .map(|t| t.listing(""))
            .collect();
        let found: Vec<Vec<Value>> = std::thread::scope(|s| {
            let asked: Vec<_> = self
                .apps
                .iter()
                .map(|a| s.spawn(move || self.app_tools(a)))
                .collect();
            asked
                .into_iter()
                .map(|h| h.join().unwrap_or_default())
                .collect()
        });
        list.extend(found.into_iter().flatten());
        list
    }

    fn call(&self, name: &str, args: &Value, asker: &mut dyn Asker) -> Reply {
        if tools().iter().any(|t| t.name == name) {
            let own = (self.switches)(None);
            if let Some(no) = server::switched_off("rivetctl", name, &own) {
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
        let Some(tool) = known.or_else(|| {
            self.app_tools(target)
                .into_iter()
                .find(|t| t["name"] == name)
        }) else {
            return Err((-32602, format!("no tool called {name}")));
        };
        let effect = Effect::of(&tool);
        let title = tool["title"].as_str().unwrap_or(name);
        if let Some(no) =
            server::ask_first(target.name, title, effect, args, &switches, false, asker)
        {
            return Ok(no);
        }
        let asked = switches.needs_ok(effect);
        client::call(
            self.runner.as_ref(),
            target,
            &own,
            args.clone(),
            asked,
            CLIENT,
            CALL_LIMIT,
        )
        .map_err(|e| {
            (
                e["code"].as_i64().unwrap_or(-32603),
                e["message"]
                    .as_str()
                    .unwrap_or("the app's tool server failed")
                    .to_string(),
            )
        })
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

    /// Rivet Notes' tool server, stood in for: two tools, one that changes, and a call answered
    /// with its name and whether the person's OK came with it.
    fn notes(
        argv: &[&str],
        input: &[u8],
        env: &[(String, String)],
        _: Duration,
    ) -> Result<Ran, String> {
        assert_eq!(argv, ["rivet-notes", "mcp"]);
        let msg: Value =
            serde_json::from_str(std::str::from_utf8(input).unwrap().lines().nth(2).unwrap())
                .unwrap();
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
        Ok(Ran {
            code: Some(0),
            output: format!(
                "{}\n{}\n",
                json!({ "id": 1, "result": {} }),
                json!({ "id": 2, "result": result })
            ),
        })
    }

    fn controller(own: Switches, app: Switches) -> Controller {
        Controller {
            apps: vec![known::by_program("rivet-notes").unwrap()],
            runner: Box::new(notes),
            switches: Box::new(move |p| {
                if p.is_some() {
                    app.clone()
                } else {
                    own.clone()
                }
            }),
            listed: Mutex::default(),
        }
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
        String::from_utf8(out)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect()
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
        assert_eq!(r[0]["result"]["serverInfo"]["name"], "rivetctl");
        // A version it doesn't know gets its newest.
        assert_eq!(
            r[1]["result"]["protocolVersion"],
            rivet_tools::server::VERSIONS[0]
        );
        let names: Vec<&str> = r[2]["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["name"].as_str().unwrap())
            .collect();
        assert_eq!(
            names,
            [
                "list_apps",
                "app_status",
                "install_app",
                "update_apps",
                "pin_app",
                "remove_app",
                "list_plugins",
                "install_plugin",
                "turn_plugin",
                "remove_plugin",
                "doctor",
                "notes_search",
                "notes_tick_todo",
                "notes_write_note"
            ]
        );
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
        assert!(asker.1[0].starts_with("Let an AI assistant install an app in rivetctl?") && asker.1[0].contains("\"notes\""), "{}", asker.1[0]);
        // Agreed, or a program that can't ask: it goes ahead.
        assert!(ask_own("install_app", &go, &on, &mut Says(Some(true), Vec::new())).is_none());
        assert!(ask_own("install_app", &go, &on, &mut Says(None, Vec::new())).is_none());
        // With Ask before a change off, a change isn't asked about and a removal still is.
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
        let own = Switches {
            off: vec!["remove_app".into()],
            ..Switches::default()
        };
        let app = Switches {
            off: vec!["notes_search".into()],
            ..Switches::default()
        };
        let c = controller(own, app);
        let names: Vec<String> = c
            .list()
            .iter()
            .map(|t| t["name"].as_str().unwrap().to_string())
            .collect();
        assert!(
            !names.contains(&"remove_app".to_string())
                && !names.contains(&"notes_search".to_string())
                && names.contains(&"notes_tick_todo".to_string())
        );
        let mut asker = Says(Some(true), Vec::new());
        let no = c.call("notes_search", &json!({}), &mut asker).unwrap();
        assert!(
            no["content"][0]["text"]
                .as_str()
                .unwrap()
                .contains("turned off notes_search in Rivet Notes' Preferences")
        );
        assert_eq!(
            c.call("remove_app", &json!({ "app": "snip" }), &mut asker)
                .unwrap()["isError"],
            true
        );
        let off = controller(
            Switches::default(),
            Switches {
                on: false,
                ..Switches::default()
            },
        );
        assert_eq!(off.list().len(), tools().len());
        assert!(asker.1.is_empty());
    }

    #[test]
    fn an_apps_change_asks_the_person_through_this_program() {
        let c = controller(Switches::default(), Switches::default());
        let text = |r: Reply| {
            r.unwrap()["content"][0]["text"]
                .as_str()
                .unwrap()
                .to_string()
        };
        let mut yes = Says(Some(true), Vec::new());
        assert_eq!(
            text(c.call("notes_search", &json!({ "query": "x" }), &mut yes)),
            "search asked=false",
            "reading asks nothing"
        );
        assert!(yes.1.is_empty());
        assert_eq!(
            text(c.call("notes_tick_todo", &json!({ "note": "Inbox" }), &mut yes)),
            "tick_todo asked=true"
        );
        assert!(
            yes.1[0].starts_with("Let an AI assistant check or uncheck a todo in Rivet Notes?"),
            "{}",
            yes.1[0]
        );
        assert!(
            text(c.call(
                "notes_write_note",
                &json!({}),
                &mut Says(Some(false), Vec::new())
            ))
            .contains("said no")
        );
        assert!(
            text(c.call("notes_write_note", &json!({}), &mut Says(None, Vec::new())))
                .contains("always asks the person")
        );
        // With Ask before a change off, a change goes ahead and a tool that destroys still asks.
        let c = controller(
            Switches::default(),
            Switches {
                ask: false,
                ..Switches::default()
            },
        );
        let mut yes = Says(Some(true), Vec::new());
        assert_eq!(
            text(c.call("notes_tick_todo", &json!({}), &mut yes)),
            "tick_todo asked=false"
        );
        assert_eq!(
            text(c.call("notes_write_note", &json!({}), &mut yes)),
            "write_note asked=true"
        );
        assert_eq!(yes.1.len(), 1);
    }
}
