//! `rivet-tui plugin`: plugins for the apps (Rivet Notes, Edit and Files) from the terminal,
//! through rivet-install's plugins, the same as Rivet Manager's Plugins view.

use std::process::ExitCode;

use rivet_install::plugins::{self, Plugin};
use rivet_install::rivet_ext::store::Listing;
use serde_json::{Value, json};

use crate::{Opts, fail, print_json};

pub const HELP: &str = "rivet-tui plugin: plugins for Rivet Notes, Rivet Edit and Rivet Files

Usage:
  rivet-tui plugin [list]            The plugins the apps see and the ones in the plugin list,
                                    with what's installed, on and updatable
  rivet-tui plugin available         The plugin list alone
  rivet-tui plugin install ID...     Install plugins from the list, or update them. An archive,
                                    a plugin's folder or an address installs that instead
  rivet-tui plugin update [ID...|--all]
                                    Install the list's updates of these plugins, or of all
  rivet-tui plugin remove ID...      Remove plugins you installed (their settings stay)
  rivet-tui plugin on ID...          Turn plugins on, in every app they add to
  rivet-tui plugin off ID...         Turn plugins off

Plugins go in ~/.local/share/rivet-plugins, for every app at once, and are off until they're
turned on. The list is apps/registry.json in https://github.com/rivetsoft/plugins, where each
release is reviewed and pinned by its checksum; RIVET_PLUGINS_REGISTRY reads another.";

pub fn row_json(p: &Plugin) -> Value {
    json!({
        "id": p.id,
        "name": p.name,
        "description": p.description,
        "author": p.author,
        "apps": p.apps,
        "installed": p.installed.as_ref().map(|m| m.version.clone()),
        "available": p.listing.as_ref().map(|l| l.version.clone()),
        "update": p.update(),
        "on": p.on,
        "came_with_an_app": p.came_with,
        "removable": p.removable,
        "revoked": p.revoked,
        "needs": p.needs,
    })
}

pub fn row_line(p: &Plugin) -> String {
    let have = match (&p.installed, p.update(), p.came_with) {
        (Some(m), Some(v), _) => format!("{} installed, update to {v}", m.version),
        (Some(_), None, true) => "comes with the app".to_string(),
        (Some(m), None, false) => format!("{} installed", m.version),
        (None, _, _) => format!("{} in the list", p.listing.as_ref().map(|l| l.version.as_str()).unwrap_or("")),
    };
    let state = match (&p.revoked, &p.needs, p.installed.is_some(), p.on) {
        (Some(why), _, _, _) => format!(", turned off by the plugin list: {why}"),
        (None, Some(n), true, _) => format!(", needs {n}"),
        (None, None, true, true) => ", on".to_string(),
        (None, None, true, false) => ", off".to_string(),
        _ => String::new(),
    };
    format!("{:<14} {:<18} {:<16} {have}{state}", p.id, p.name, p.apps.join(","))
}

/// The list, or why it couldn't be read (then what's installed is still shown).
fn list() -> (Option<Vec<Listing>>, Option<String>) {
    match plugins::fetch() {
        Ok(l) => (Some(l), None),
        Err(e) => (None, Some(e)),
    }
}

fn show(o: &Opts, only_listed: bool) -> ExitCode {
    let (listed, error) = list();
    if only_listed && listed.is_none() {
        return fail(error.unwrap_or_default());
    }
    let rows: Vec<Plugin> = plugins::look(listed.as_deref()).into_iter().filter(|p| !only_listed || p.listing.is_some()).collect();
    if o.json {
        print_json(&json!({ "plugins": rows.iter().map(row_json).collect::<Vec<_>>(), "list_error": error }));
        return ExitCode::SUCCESS;
    }
    if let Some(e) = &error {
        eprintln!("rivet-tui: {e} (showing the plugins installed here)");
    }
    if rows.is_empty() {
        println!("No plugins yet.");
    }
    for p in &rows {
        println!("{}", row_line(p));
    }
    ExitCode::SUCCESS
}

/// Something to install that isn't an id: a file, a folder or an address.
fn is_source(w: &str) -> bool {
    w.contains('/') || w.ends_with(".tar.gz")
}

/// What installing a plugin says: how to turn it on, or that it's on already (its switch stays
/// when it's removed).
fn installed_line(m: &rivet_install::rivet_ext::Manifest) -> String {
    if plugins::is_on(&m.id) { format!("Installed {} {}. It's on, as it was before it was removed.", m.name, m.version) } else { format!("Installed {} {}. Turn it on with rivet-tui plugin on {}.", m.name, m.version, m.id) }
}

fn report(o: &Opts, results: Vec<(String, Result<String, String>)>) -> ExitCode {
    let failed = results.iter().any(|(_, r)| r.is_err());
    if o.json {
        print_json(&Value::Array(
            results
                .iter()
                .map(|(id, r)| match r {
                    Ok(_) => json!({ "plugin": id, "ok": true }),
                    Err(e) => json!({ "plugin": id, "ok": false, "error": e }),
                })
                .collect(),
        ));
    } else {
        for (_, r) in &results {
            match r {
                Ok(line) => println!("{line}"),
                Err(e) => eprintln!("rivet-tui: {e}"),
            }
        }
    }
    if failed { ExitCode::FAILURE } else { ExitCode::SUCCESS }
}

/// Install (or update) each named plugin; `updates` only touches what has an update.
fn install(o: &Opts, words: &[String], updates: bool) -> ExitCode {
    let needs_list = updates || words.iter().any(|w| !is_source(w));
    let listed = if needs_list {
        match plugins::fetch() {
            Ok(l) => l,
            Err(e) => return fail(e),
        }
    } else {
        Vec::new()
    };
    let here = plugins::look(Some(&listed));
    let words: Vec<String> = if updates && words.is_empty() { here.iter().filter(|p| p.update().is_some()).map(|p| p.id.clone()).collect() } else { words.to_vec() };
    if updates && words.is_empty() {
        if o.json {
            print_json(&json!([]));
        } else {
            println!("Every plugin is up to date.");
        }
        return ExitCode::SUCCESS;
    }
    let mut results = Vec::new();
    for w in &words {
        let r = if is_source(w) {
            plugins::install_from(w).map(|m| installed_line(&m))
        } else {
            match here.iter().find(|p| &p.id == w) {
                None => Err(format!("no plugin called {w} is in the list (see rivet-tui plugin available)")),
                Some(p) if p.came_with => Err(format!("{} comes with an app, which updates it", p.name)),
                Some(p) if updates && p.update().is_none() => Ok(format!("{} is up to date.", p.name)),
                Some(Plugin { listing: None, name, .. }) => Err(format!("{name} isn't in the plugin list, so there's nothing to install")),
                Some(p) if p.installed.is_some() && p.update().is_none() => Ok(format!("{} is installed and up to date.", p.name)),
                Some(p) => {
                    let was = p.installed.as_ref().map(|m| m.version.clone());
                    let l = p.listing.as_ref().expect("checked above");
                    plugins::install(l).map(|m| match was {
                        Some(v) => format!("Updated {} from {v} to {}.", m.name, m.version),
                        None => installed_line(&m),
                    })
                }
            }
        };
        results.push((w.clone(), r));
    }
    report(o, results)
}

fn remove(o: &Opts, words: &[String]) -> ExitCode {
    let here = plugins::look(None);
    let results = words
        .iter()
        .map(|w| {
            let r = match here.iter().find(|p| &p.id == w) {
                Some(p) if p.came_with => Err(format!("{} comes with an app; turn it off with rivet-tui plugin off {w}", p.name)),
                Some(p) if !p.removable => Err(format!("{} wasn't installed by you, so it stays", p.name)),
                Some(p) => plugins::remove(w).map(|()| format!("Removed {}.", p.name)),
                None => Err(format!("no plugin called {w} is installed")),
            };
            (w.clone(), r)
        })
        .collect();
    report(o, results)
}

fn turn(o: &Opts, words: &[String], on: bool) -> ExitCode {
    let here = plugins::look(None);
    let results = words
        .iter()
        .map(|w| {
            let r = match here.iter().find(|p| &p.id == w) {
                Some(p) if on && p.revoked.is_some() => Err(format!("{} was turned off by the plugin list: {}", p.name, p.revoked.as_deref().unwrap_or(""))),
                Some(p) => plugins::set_on(w, on).map(|()| format!("{} is {}.", p.name, if on { "on" } else { "off" })),
                None => Err(format!("no plugin called {w} is installed")),
            };
            (w.clone(), r)
        })
        .collect();
    report(o, results)
}

pub fn cli(o: &Opts) -> ExitCode {
    let (verb, rest) = match o.words.split_first() {
        Some((v, rest)) => (v.as_str(), rest),
        None => ("list", &[][..]),
    };
    match verb {
        "list" | "ls" => show(o, false),
        "available" => show(o, true),
        "install" if rest.is_empty() => fail("install which plugin? (see rivet-tui plugin available)"),
        "install" => install(o, rest, false),
        "update" | "upgrade" => install(o, if o.all { &[] } else { rest }, true),
        "remove" | "uninstall" if rest.is_empty() => fail("remove which plugin? (see rivet-tui plugin list)"),
        "remove" | "uninstall" => remove(o, rest),
        "on" | "off" if rest.is_empty() => fail(format!("turn which plugin {verb}? (see rivet-tui plugin list)")),
        "on" => turn(o, rest, true),
        "off" => turn(o, rest, false),
        "help" | "-h" => {
            println!("{HELP}");
            ExitCode::SUCCESS
        }
        other => fail(format!("unknown plugin command {other} (see rivet-tui plugin help)")),
    }
}

/// What an assistant's call would do to this plugin, said for the person, or why it can't.
pub fn plan(tool: &str, p: &Plugin, on: Option<bool>) -> Result<String, String> {
    match tool {
        "install_plugin" if p.came_with => Err(format!("{} comes with an app, which updates it.", p.name)),
        "install_plugin" => match (&p.installed, &p.listing, p.update()) {
            (_, None, _) => Err(format!("{} isn't in the plugin list, so there's nothing to install.", p.name)),
            (Some(m), Some(_), Some(v)) => Ok(format!("update {} from {} to {v}", p.name, m.version)),
            (Some(_), Some(_), None) => Err(format!("{} is installed and up to date.", p.name)),
            (None, Some(l), _) => Ok(format!("install {} {} by {} for {}, off until it's turned on", p.name, l.version, p.author, p.apps.join(", "))),
        },
        "remove_plugin" if p.came_with => Err(format!("{} comes with an app; turn it off with turn_plugin instead.", p.name)),
        "remove_plugin" if !p.removable => Err(format!("{} isn't one the person installed, so it stays.", p.name)),
        "remove_plugin" => Ok(format!("remove {}; its settings stay", p.name)),
        _ if p.installed.is_none() => Err(format!("{} isn't installed; install_plugin installs it.", p.name)),
        _ if on == Some(true) && p.revoked.is_some() => Err(format!("{} was turned off by the plugin list: {}", p.name, p.revoked.as_deref().unwrap_or(""))),
        _ if on == Some(p.on) => Err(format!("{} is already {}.", p.name, if p.on { "on" } else { "off" })),
        _ if on == Some(true) => Ok(format!("turn {} on in {}, where it runs as the person", p.name, p.apps.join(", "))),
        _ => Ok(format!("turn {} off", p.name)),
    }
}

/// Does what [plan] said.
pub fn act(tool: &str, p: &Plugin, on: Option<bool>) -> Result<String, String> {
    match tool {
        "install_plugin" => {
            let l = p.listing.as_ref().ok_or_else(|| format!("{} isn't in the plugin list.", p.name))?;
            let was = p.installed.as_ref().map(|m| m.version.clone());
            plugins::install(l).map(|m| match was {
                Some(v) => format!("Updated {} from {v} to {}.", m.name, m.version),
                None => format!("Installed {} {}. {}", m.name, m.version, if plugins::is_on(&m.id) { "It's on, as it was before it was removed." } else { "It's off until it's turned on." }),
            })
        }
        "remove_plugin" => plugins::remove(&p.id).map(|()| format!("Removed {}.", p.name)),
        _ => {
            let on = on.unwrap_or(false);
            plugins::set_on(&p.id, on).map(|()| format!("{} is {}.", p.name, if on { "on" } else { "off" }))
        }
    }
}
