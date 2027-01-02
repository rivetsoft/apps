//! The tools for AI assistants that list, install, update, keep and remove the apps and their
//! plugins: declared and run here, for two programs. `rivet-tui mcp` serves them as they are
//! ([tools], [call]): a change takes `confirm`, and says what it would do without it.
//! `rivet-manager mcp` serves them as an app's tools ([manager_tools], [run]): there is no
//! `confirm`, because the person is asked before a change, as in every app. Their switches are
//! in Rivet Manager's settings file ([crate::channel::settings_path]) for both
//! (docs/app-tools.md).

use rivet_tools::{Tool, answer, refused};
use serde_json::{Value, json};

use crate::apps::{self, Done, World};
use crate::channel::Channel;
use crate::releases::Version;
use crate::{build, catalog, plugins, report};

/// The tools as `rivet-tui mcp` serves them.
pub fn tools() -> Vec<Tool> {
    declare(true)
}

/// The tools as `rivet-manager mcp` serves them and its AI Tools page lists them: no `confirm`,
/// and no apps held back from release.
pub fn manager_tools() -> Vec<Tool> {
    let mut tools = declare(false);
    for t in &mut tools {
        if let Some(p) = t.schema["properties"].as_object_mut() {
            p.remove("confirm");
            p.remove("held");
        }
    }
    tools
}

/// `confirm`: a change takes `confirm: true`, and its description says so.
fn declare(confirms: bool) -> Vec<Tool> {
    let says = |with: &'static str, without: &'static str| if confirms { with } else { without };
    let app = json!({ "type": "string", "description": "The app: files, notes, edit, terminal, ftp, fetch… (list_apps has every id)" });
    let held = json!({ "type": "boolean", "description": "Include the apps held back from release", "default": false });
    let plugin = json!({ "type": "string", "description": "The plugin's id, such as case (list_plugins has every id)" });
    let confirm = json!({ "type": "boolean", "description": "true to go ahead. Without it, nothing changes and the answer says what would happen" });
    vec![
        Tool::reads("list_apps", "List Rivetsoft's apps", "See Rivetsoft's apps, with what is installed, the version each channel (stable, alpha, edge) offers and which have updates.", json!({ "type": "object", "properties": { "held": held }, "additionalProperties": false })).open_world(),
        Tool::reads(
            "app_status",
            "See one app's details",
            "For one Rivetsoft app, see what is installed and where, its channel, what each channel offers and whether there is an update.",
            json!({ "type": "object", "properties": { "app": app, "held": held }, "required": ["app"], "additionalProperties": false }),
        )
        .open_world(),
        Tool::changes(
            "install_app",
            "Install an app",
            says(
                "Install a Rivetsoft app from its release, or update it if it is already installed. With channel, the app follows that channel from now on. Installing Softcore also adds it to the login screen, which asks the person for their password. Needs confirm: true to change anything.",
                "Install a Rivetsoft app from its release, or update it if it is already installed. With channel, the app follows that channel from now on.",
            ),
            json!({
                "type": "object",
                "properties": {
                    "app": app,
                    "channel": { "type": "string", "enum": ["stable", "alpha", "edge"], "description": "The channel to install from; the app keeps it" },
                    "held": held,
                    "confirm": confirm,
                },
                "required": ["app"],
                "additionalProperties": false,
            }),
        )
        .idempotent()
        .open_world(),
        Tool::changes(
            "update_apps",
            "Install updates",
            says("Install the updates for one Rivetsoft app, or for all of them at once when app is left out. Needs confirm: true to change anything.", "Install the updates for one Rivetsoft app, or for all of them at once when app is left out."),
            json!({ "type": "object", "properties": { "app": app, "held": held, "confirm": confirm }, "additionalProperties": false }),
        )
        .idempotent()
        .open_world(),
        Tool::changes(
            "pin_app",
            "Keep an app at a version",
            says(
                "Keep a Rivetsoft app at the version it has, or at version (installed first when it isn't the one here), so updates leave it alone; with unpin: true, let it update again. Needs confirm: true to change anything.",
                "Keep a Rivetsoft app at the version it has, or at version (installed first when it isn't the one here), so updates leave it alone; with unpin: true, let it update again.",
            ),
            json!({
                "type": "object",
                "properties": {
                    "app": app,
                    "version": { "type": "string", "description": "The version to keep it at, such as 0.6.0; left out, the one installed" },
                    "unpin": { "type": "boolean", "description": "true to let the app update again", "default": false },
                    "held": held,
                    "confirm": confirm,
                },
                "required": ["app"],
                "additionalProperties": false,
            }),
        )
        .idempotent()
        .open_world(),
        Tool::destroys(
            "remove_app",
            "Remove an app",
            says(
                "Remove a Rivetsoft app the person installed, with its launcher entry and icons. Its settings and documents stay. Removing Softcore also takes it off the login screen, which asks the person for their password. Needs confirm: true to change anything.",
                "Remove a Rivetsoft app the person installed, with its launcher entry and icons. Its settings and documents stay.",
            ),
            json!({ "type": "object", "properties": { "app": app, "held": held, "confirm": confirm }, "required": ["app"], "additionalProperties": false }),
        )
        .idempotent(),
        Tool::reads(
            "list_plugins",
            "List plugins",
            "See the plugins for Rivet Notes, Rivet Edit and Rivet Files, installed or in the plugin list. Each has the apps it adds to, its version, whether it is on and whether there is an update.",
            json!({ "type": "object", "properties": {}, "additionalProperties": false }),
        )
        .open_world(),
        Tool::changes(
            "install_plugin",
            "Install a plugin",
            says(
                "Install a plugin from the plugin list, or update it if it is already installed. A new plugin stays off until it is turned on with turn_plugin. Needs confirm: true to change anything.",
                "Install a plugin from the plugin list, or update it if it is already installed. A new plugin stays off until it is turned on with turn_plugin.",
            ),
            json!({ "type": "object", "properties": { "plugin": plugin, "confirm": confirm }, "required": ["plugin"], "additionalProperties": false }),
        )
        .idempotent()
        .open_world(),
        Tool::changes(
            "turn_plugin",
            "Turn a plugin on or off",
            says(
                "Turn an installed plugin on or off, in every app it adds to. A plugin that is on runs as the person and sees what its permissions name. Needs confirm: true to change anything.",
                "Turn an installed plugin on or off, in every app it adds to. A plugin that is on runs as the person and sees what its permissions name.",
            ),
            json!({ "type": "object", "properties": { "plugin": plugin, "on": { "type": "boolean", "description": "true to turn it on, false to turn it off" }, "confirm": confirm }, "required": ["plugin", "on"], "additionalProperties": false }),
        )
        .idempotent(),
        Tool::destroys(
            "remove_plugin",
            "Remove a plugin",
            says("Remove a plugin the person installed. Its settings stay. Needs confirm: true to change anything.", "Remove a plugin the person installed. Its settings stay."),
            json!({ "type": "object", "properties": { "plugin": plugin, "confirm": confirm }, "required": ["plugin"], "additionalProperties": false }),
        )
        .idempotent(),
        Tool::reads(
            "doctor",
            "Check what installed apps are missing",
            "See which programs and libraries the installed apps are missing (such as libmpv for Rivet Cinema), what each one adds and how to install it. Also checks PATH, the login screen, the file picker and the tray, and says what to do.",
            json!({ "type": "object", "properties": {}, "additionalProperties": false }),
        ),
    ]
}

fn flag(args: &Value, k: &str) -> bool {
    args.get(k).and_then(Value::as_bool).unwrap_or(false)
}

/// Runs a tool as `rivet-manager mcp` does, once the person has agreed where that's needed.
pub fn run(name: &str, args: &Value) -> Value {
    let mut args = args.as_object().cloned().unwrap_or_default();
    args.remove("held");
    args.insert("confirm".into(), true.into());
    call(name, &Value::Object(args)).unwrap_or_else(|(_, e)| refused(format!("{e}.")))
}

/// Runs a tool as `rivet-tui mcp` does: a change without `confirm: true` only says what it
/// would do. The error is for a call that isn't one of these tools' (JSON-RPC's code and message).
pub fn call(name: &str, args: &Value) -> Result<Value, (i64, String)> {
    let held = flag(args, "held");
    let confirm = flag(args, "confirm");
    let app = args.get("app").and_then(Value::as_str);
    Ok(match name {
        "list_apps" => {
            let w = World::load(held);
            let list: Vec<Value> = apps::ordered(&w.rows).iter().map(|r| apps::row_json(&w, r)).collect();
            let lines: Vec<String> = apps::ordered(&w.rows)
                .iter()
                .map(|r| {
                    let have = r.installed.as_ref().map(|i| format!("{} installed", apps::short(i.version.as_ref()))).unwrap_or_else(|| "not installed".into());
                    let up = match (r.update(), &r.pinned) {
                        (Some((_, v)), _) => format!(", update to {}", v.short()),
                        (None, Some(p)) => match r.available() {
                            Some((_, v)) => format!(", kept at {}, {} waits", p.short(), v.short()),
                            None => format!(", kept at {}", p.short()),
                        },
                        (None, None) => String::new(),
                    };
                    format!("{} ({}): {have}{up}, follows {}", r.entry.title, r.entry.id, r.channel.name())
                })
                .collect();
            let mut text = lines.join("\n");
            if let Some(e) = &w.offline {
                text = format!("GitHub couldn't be reached ({e}); these are the releases from the last check.\n{text}");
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
                    answer(serde_json::to_string_pretty(&data).unwrap_or_default(), data)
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
                        return Err((-32602, format!("{c} isn't a channel: use stable, alpha or edge")));
                    }
                },
                None => None,
            };
            let mut w = World::load(held);
            let picked: Vec<String> = match app {
                Some(a) => match w.find(a, held) {
                    Ok(r) if !install && r.installed.is_none() => {
                        return Ok(refused(format!("{} isn't installed, so there is nothing to update; install_app installs it", r.entry.title)));
                    }
                    Ok(r) => vec![r.entry.id.clone()],
                    Err(e) => return Ok(refused(e)),
                },
                None => crate::state::updates(&w.rows).iter().map(|r| r.entry.id.clone()).collect(),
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
                            return format!("{}: kept at {k}, so nothing would change (pin_app with unpin: true lets it update)", p["title"].as_str().unwrap_or(""));
                        }
                        let to = p["would_install"].as_str().unwrap_or("nothing (no release on that channel)");
                        let from = p["installed"].as_str().map(|v| format!(" over {v}")).unwrap_or_default();
                        let login = if p["app"] == "softcore" { ", and add it to the login screen if it isn't there (a password window asks the person first)" } else { "" };
                        format!("{}: would install {to}{from} from the {} channel{login}", p["title"].as_str().unwrap_or(""), p["channel"].as_str().unwrap_or(""))
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                return Ok(answer(format!("Nothing changed yet.\n{text}\nCall {name} again with confirm set to true to go ahead."), json!({ "confirmed": false, "plan": plan })));
            }
            if let Some(c) = channel {
                for id in &picked {
                    if let Err(e) = crate::channel::set_own(id, Some(c)) {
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
                // A build takes minutes, longer than an AI app or `mcp --all` waits for an answer.
                if crate::host().app == "manager" && build::wanted(id) {
                    failed = true;
                    let e = "it's built from source, which takes too long for an AI app to wait for. Install it in Rivet Manager";
                    lines.push(format!("{}: {e}.", r.entry.title));
                    done.push(json!({ "app": id, "ok": false, "error": e }));
                    continue;
                }
                match apps::install(r, &|_| {}) {
                    Ok(Done::Installed(v)) => {
                        lines.push(format!("Installed {} {}.", r.entry.title, v.label()));
                        done.push(json!({ "app": id, "ok": true, "installed": v.to_string() }));
                    }
                    Ok(Done::Already(v)) => {
                        lines.push(format!("{} {} is already installed.", r.entry.title, v.label()));
                        done.push(json!({ "app": id, "ok": true, "already": v.to_string() }));
                    }
                    Ok(Done::Kept(v)) => {
                        lines.push(format!("{} is kept at {}; its update waits.", r.entry.title, v.label()));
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
            let w = if version.is_some() { World::load(held) } else { World::cached(held) };
            let r = match w.find(app, held) {
                Ok(r) => r,
                Err(e) => return Ok(refused(e)),
            };
            let have = r.installed.as_ref().and_then(|i| i.version.as_ref());
            if !confirm {
                let what = match (unpin, version) {
                    (true, _) if r.pinned.is_none() => {
                        return Ok(refused(format!("{} isn't kept at a version", r.entry.title)));
                    }
                    (true, _) => format!("pin_app would let {} update again", r.entry.title),
                    (false, Some(v)) if have.is_none_or(|h| Some(h) != Version::parse(v).as_ref()) => {
                        format!("pin_app would install {} {v}{} and keep it there", r.entry.title, have.map(|h| format!(" over {h}")).unwrap_or_default())
                    }
                    (false, _) => match have.map(|h| h.to_string()).or(version.map(String::from)) {
                        Some(v) => format!("pin_app would keep {} at {v}", r.entry.title),
                        None => {
                            return Ok(refused(format!("{} isn't installed; give a version to install and keep", r.entry.title)));
                        }
                    },
                };
                return Ok(answer(format!("Nothing changed yet. {what}. Call pin_app again with confirm set to true to go ahead."), json!({ "confirmed": false, "app": r.entry.id })));
            }
            if unpin {
                return Ok(match apps::unpin_app(r) {
                    Ok(()) => answer(format!("{} updates again.", r.entry.title), json!({ "confirmed": true, "app": r.entry.id, "pinned": null, "update": r.available().map(|(_, v)| v.to_string()) })),
                    Err(e) => refused(e),
                });
            }
            match apps::pin_app(&w, r, version, &|_| {}) {
                Ok(v) => answer(format!("{} stays at {} until it's let go.", r.entry.title, v.label()), json!({ "confirmed": true, "app": r.entry.id, "pinned": v.to_string() })),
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
                let login = if r.session.is_some_and(|s| s.ours()) { ", and take it off the login screen (a password window asks the person first)" } else { "" };
                let what = match &r.installed {
                    Some(i) if i.ours => {
                        format!("Nothing changed yet. remove_app would remove {} {} ({}), its launcher entry and icons{login}; its settings and documents stay. Call remove_app again with confirm set to true to go ahead.", r.entry.title, apps::short(i.version.as_ref()), i.path.display())
                    }
                    None if !login.is_empty() => format!("Nothing changed yet. {} is already removed, but the login screen still lists it: remove_app would take it off (a password window asks the person first). Call remove_app again with confirm set to true to go ahead.", r.entry.title),
                    Some(i) => {
                        return Ok(refused(format!("{} can't be removed here: {}", r.entry.title, i.left_alone())));
                    }
                    None => return Ok(refused(format!("{} isn't installed", r.entry.title))),
                };
                return Ok(answer(what, json!({ "confirmed": false, "app": r.entry.id })));
            }
            match apps::remove(r) {
                Ok(()) => answer(format!("Removed {}. Its settings and documents are still there.", r.entry.title), json!({ "confirmed": true, "app": r.entry.id, "removed": true })),
                Err(e) => refused(e),
            }
        }
        "list_plugins" => {
            let (listed, error) = match crate::plugins::fetch() {
                Ok(l) => (Some(l), None),
                Err(e) => (None, Some(e)),
            };
            let rows = crate::plugins::look(listed.as_deref());
            let mut text: String = rows.iter().map(|p| format!("{}\n", plugins::row_line(p))).collect();
            if rows.is_empty() {
                text = "No plugins yet.".into();
            }
            if let Some(e) = &error {
                text = format!("{e}; these are the plugins installed here.\n{text}");
            }
            answer(text, json!({ "plugins": rows.iter().map(plugins::row_json).collect::<Vec<_>>(), "list_error": error }))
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
                match crate::plugins::fetch() {
                    Ok(l) => l,
                    Err(e) => return Ok(refused(e)),
                }
            } else {
                Vec::new()
            };
            let here = crate::plugins::look(Some(&listed));
            let Some(p) = here.iter().find(|p| p.id == id) else {
                return Ok(refused(format!("No plugin called {id} is here or in the plugin list; list_plugins has every id.")));
            };
            match plugins::plan(name, p, on) {
                Err(e) => refused(e),
                Ok(what) if !confirm => answer(format!("Nothing changed yet. {name} would {what}. Call {name} again with confirm set to true to go ahead."), json!({ "plugin": id, "done": false })),
                Ok(_) => match plugins::act(name, p, on) {
                    Ok(done) => answer(done, json!({ "plugin": id, "done": true })),
                    Err(e) => refused(e),
                },
            }
        }
        "doctor" => {
            let w = World::cached(true);
            let report = report::run(&w.rows);
            answer(report::text(&report), report::json(&report))
        }
        other => return Err((-32602, format!("no tool called {other}"))),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manager_has_the_same_tools_without_confirm() {
        let (tui, manager) = (tools(), manager_tools());
        assert_eq!(tui.iter().map(|t| (t.name, t.effect)).collect::<Vec<_>>(), manager.iter().map(|t| (t.name, t.effect)).collect::<Vec<_>>());
        for t in &manager {
            assert!(!t.description.contains("confirm") && t.schema["properties"].get("confirm").is_none() && t.schema["properties"].get("held").is_none(), "{}", t.name);
        }
        for t in tui.iter().filter(|t| t.schema["properties"].get("confirm").is_some()) {
            assert!(t.description.ends_with("Needs confirm: true to change anything."), "{}", t.name);
        }
    }
}
