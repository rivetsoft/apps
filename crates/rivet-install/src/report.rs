//! The doctor's report ([crate::doctor], which Rivet Manager's Doctor page shows) as text or as
//! JSON, for `rivet-tui doctor` and the `doctor` tool. It changes nothing.

use crate::doctor::{self, Action, Fix, Level, Report};
use crate::state::Row;
use serde_json::{Value, json};

/// The installed apps among the rows, checked.
pub fn run(rows: &[Row]) -> Report {
    let apps: Vec<_> = rows.iter().filter_map(|r| Some((r.entry.clone(), r.installed.clone()?))).collect();
    doctor::run(&apps)
}

/// Something set up isn't working (exit status 1); things the apps do without aren't.
pub fn failed(r: &Report) -> bool {
    r.count(Level::Problem) > 0
}

/// What to do, for the terminal: the command, or a sentence.
fn fix_text(fix: &Fix) -> Option<String> {
    let in_manager = crate::host().app == "manager";
    Some(match fix {
        Fix::None => return None,
        Fix::Command { command, .. } => command.clone(),
        Fix::Say(s) => s.clone(),
        Fix::Action(Action::Reinstall(_) | Action::LoginScreen(_) | Action::LoginProgram(_)) if in_manager => "Rivet Manager's Doctor page has a button that fixes it.".into(),
        Fix::Action(Action::Reinstall(id)) => format!("Install it again to bring it back: rivet-tui remove {id}, then rivet-tui install {id} --held."),
        Fix::Action(Action::LoginScreen(id)) => {
            format!("rivet-tui install {id} puts it back; it asks for your password.")
        }
        Fix::Action(Action::LoginProgram(id)) => format!("rivet-tui install {id} makes the login screen start it; it asks for your password. Sign out and back in after."),
        Fix::Action(Action::FilePicker(p)) => {
            format!("{} --file-picker on sets it up again.", p.display())
        }
    })
}

fn level(l: Level) -> &'static str {
    match l {
        Level::Here => "here",
        Level::Missing => "missing",
        Level::Problem => "problem",
    }
}

/// For the terminal: each app with its pieces, the fix under each missing one.
pub fn text(r: &Report) -> String {
    let mut s = String::new();
    for g in r.groups.iter().filter(|g| !g.items.is_empty()) {
        s += &format!("{}\n", g.title);
        let mut items: Vec<&doctor::Item> = g.items.iter().collect();
        items.sort_by_key(|i| std::cmp::Reverse(i.level));
        for i in items {
            s += &format!("  {:<8} {}: {}\n", level(i.level), i.what, i.about);
            if let Some(f) = fix_text(&i.fix) {
                s += &format!("  {:<8} {f}\n", "");
            }
        }
        s += "\n";
    }
    let (missing, problems) = (r.count(Level::Missing), r.count(Level::Problem));
    if missing + problems == 0 {
        s += "Everything the installed apps use is here.\n";
    } else if let Some(all) = r.install_all() {
        s += &format!("Install everything missing at once:\n  {all}\n");
    }
    if let Some(after) = r.manager.and_then(|m| m.after()).filter(|_| missing + problems > 0) {
        s += &format!("{after}\n");
    }
    if r.manager.is_none() {
        s += "This system's package manager isn't one Rivet knows, so packages are named instead of a command.\n";
    }
    s
}

pub fn json(r: &Report) -> Value {
    let item = |i: &doctor::Item| {
        let mut v = json!({ "what": i.what, "about": i.about, "level": level(i.level) });
        match &i.fix {
            Fix::None => {}
            Fix::Command { packages, command } => {
                v["packages"] = json!(packages);
                v["command"] = json!(command);
            }
            fix => v["fix"] = json!(fix_text(fix)),
        }
        v
    };
    json!({
        "system": r.manager.map(|m| m.system()),
        "groups": r.groups.iter().filter(|g| !g.items.is_empty()).map(|g| json!({ "app": g.app, "title": g.title, "items": g.items.iter().map(item).collect::<Vec<_>>() })).collect::<Vec<_>>(),
        "install_all": r.install_all(),
        "missing": r.count(Level::Missing),
        "problems": r.count(Level::Problem),
    })
}
