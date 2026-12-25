//! `rivet-diskjockey mcp`: Rivet Disk Jockey's tools for AI assistants, served by `rivet-tools` on standard
//! input and output, with no window. It only reads: nothing here mounts, formats or writes.
//! The rules are in docs/app-tools.md.

use rivet_tools::{App, Tool, answer, refused};
use serde_json::{Value, json};

use crate::disks::{self, Disk};

const INSTRUCTIONS: &str = "Tools for Rivet Disk Jockey. They list the computer's drives and change nothing.";

/// The tools, as Preferences lists them and the tool server serves them.
pub fn tools() -> Vec<Tool> {
    vec![Tool::reads("list_drives", "List drives", "The computer's drives and partitions, with sizes, filesystems, mount points and health.", json!({ "type": "object", "properties": {}, "additionalProperties": false }))]
}

fn drive(d: &Disk) -> Value {
    let volumes: Vec<Value> = d.volumes.iter().map(|v| json!({ "device": v.device, "size": v.size, "filesystem": v.fs, "label": v.label, "mounted_at": v.mounts, "used": v.used })).collect();
    let health = d.health.map(|h| json!({ "failing": h.failing, "celsius": h.celsius, "powered_on_hours": h.hours, "bad_sectors": h.bad_sectors }));
    json!({ "device": d.device, "name": d.name, "size": d.size, "connection": d.bus, "removable": d.portable(), "system": d.system, "health": health, "partitions": volumes })
}

fn call(name: &str, _args: &Value) -> Value {
    match name {
        "list_drives" => {
            let drives: Vec<Value> = disks::list().0.iter().map(drive).collect();
            let value = json!({ "drives": drives });
            answer(value.to_string(), value)
        }
        other => refused(format!("There's no tool called {other}.")),
    }
}

/// The app's tools with the code that runs them.
pub fn app() -> App<'static> {
    App::new("diskjockey", "rivet-diskjockey", "Rivet Disk Jockey", env!("CARGO_PKG_VERSION"), INSTRUCTIONS, tools(), call)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_tools::Provider;

    #[test]
    fn offers_only_a_listing() {
        let listed = app().with_switches(rivet_tools::Switches::default()).list();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0]["name"], "diskjockey_list_drives");
    }
}
