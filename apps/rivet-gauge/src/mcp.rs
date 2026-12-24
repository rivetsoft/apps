//! `rivet-gauge mcp`: Rivet Gauge's tools for AI assistants, served by `rivet-tools` on standard
//! input and output, with no window. Each tool is declared once in `tools()`: what it does, its
//! arguments' schema and whether it reads, changes or destroys something. The AI Tools page in
//! Preferences lists the same tools. The rules are in docs/app-tools.md.

use rivet_meter::{Meter, Reading, Signal, Task, Want};
use rivet_tools::{App, Tool, answer, refused};
use serde_json::{Value, json};

const INSTRUCTIONS: &str = "Tools for Rivet Gauge, the system monitor: how busy the processor, memory, disks and network are, the processes running, and ending one.";

/// The tools, as Preferences lists them and the tool server serves them.
pub fn tools() -> Vec<Tool> {
    vec![
        Tool::reads(
            "usage",
            "How Busy the Computer Is",
            "The processor's share in use and each core's, the load, memory and swap in use, disk and network activity in bytes a second, each file system's space, temperatures and fans, the battery and graphics cards.",
            json!({ "type": "object", "properties": {}, "additionalProperties": false }),
        ),
        Tool::reads(
            "processes",
            "List Processes",
            "The processes running, with each one's pid, name, command, user, share of the processor and memory, the busiest first.",
            json!({ "type": "object", "properties": {
                "sort": { "type": "string", "enum": ["cpu", "memory"], "description": "What the busiest means: the processor (the default) or memory." },
                "limit": { "type": "integer", "minimum": 1, "maximum": 500, "description": "How many to list; 20 by default." },
                "find": { "type": "string", "description": "Only processes whose name or command holds these words." }
            }, "additionalProperties": false }),
        ),
        Tool::destroys(
            "end_process",
            "End a Process",
            "Ask a process to end (it can save and close first), or force quit it, which ends it at once and loses anything it hasn't saved.",
            json!({ "type": "object", "properties": {
                "pid": { "type": "integer", "minimum": 2, "description": "The process's pid, from processes." },
                "force": { "type": "boolean", "description": "End it at once instead of asking it to end." }
            }, "required": ["pid"], "additionalProperties": false }),
        ),
    ]
}

/// Two readings a moment apart, so the shares and rates mean something.
fn read(want: Want) -> Reading {
    let mut m = Meter::new();
    m.read(want);
    std::thread::sleep(std::time::Duration::from_millis(500));
    m.read(want)
}

fn task_json(t: &Task) -> Value {
    json!({ "pid": t.pid, "ppid": t.ppid, "name": t.name, "command": t.command, "user": t.user, "cpu_percent": (t.cpu * 10.0).round() / 10.0, "memory_bytes": t.memory, "disk_read_bytes_per_second": t.io.inward, "disk_written_bytes_per_second": t.io.outward, "threads": t.threads, "nice": t.nice, "app": t.app })
}

fn call(name: &str, args: &Value) -> Value {
    match name {
        "usage" => {
            let r = read(Want { tasks: false, disks: true, sensors: true, gpus: true });
            let mem = r.memory.unwrap_or_default();
            let text = format!(
                "Processor {:.1}% busy; memory {} of {} in use; disks reading {}/s and writing {}/s; network receiving {}/s and sending {}/s.",
                r.cpu,
                rivet_i18n::fmt::size(mem.used()),
                rivet_i18n::fmt::size(mem.total),
                rivet_i18n::fmt::size(r.disk.inward),
                rivet_i18n::fmt::size(r.disk.outward),
                rivet_i18n::fmt::size(r.net.inward),
                rivet_i18n::fmt::size(r.net.outward)
            );
            let disks: Vec<Value> = r.disks.iter().map(|d| json!({ "mount": d.mount, "device": d.device, "kind": d.kind, "total_bytes": d.total, "free_bytes": d.free })).collect();
            answer(
                text,
                json!({
                    "cpu_percent": (r.cpu * 10.0).round() / 10.0,
                    "cores_percent": r.cores.iter().map(|c| c.round()).collect::<Vec<_>>(),
                    "memory": { "total_bytes": mem.total, "used_bytes": mem.used(), "swap_total_bytes": mem.swap_total, "swap_used_bytes": mem.swap_total.saturating_sub(mem.swap_free) },
                    "disk": { "read_bytes_per_second": r.disk.inward, "written_bytes_per_second": r.disk.outward },
                    "network": { "received_bytes_per_second": r.net.inward, "sent_bytes_per_second": r.net.outward },
                    "disks": disks,
                    "load": r.load,
                    "battery": r.battery.map(|b| json!({ "percent": b.percent, "charging": b.charging, "watts": b.watts })),
                    "gpus": r.gpus.iter().map(|g| json!({ "name": g.name, "busy_percent": g.busy, "vram_used_bytes": g.vram_used, "vram_total_bytes": g.vram_total, "celsius": g.temperature })).collect::<Vec<_>>(),
                    "sensors": r.sensors.iter().map(|s| json!({ "chip": s.chip, "label": s.label, "kind": if s.kind == rivet_meter::SensorKind::Fan { "fan_rpm" } else { "celsius" }, "value": s.value })).collect::<Vec<_>>(),
                    "uptime_seconds": r.uptime,
                }),
            )
        }
        "processes" => {
            let by_memory = args["sort"].as_str() == Some("memory");
            let limit = args["limit"].as_u64().unwrap_or(20).clamp(1, 500) as usize;
            let find = args["find"].as_str().unwrap_or("").trim().to_lowercase();
            let mut tasks: Vec<Task> = read(Want { tasks: true, ..Want::default() }).tasks.into_iter().filter(|t| find.is_empty() || t.name.to_lowercase().contains(&find) || t.command.to_lowercase().contains(&find)).collect();
            if by_memory {
                tasks.sort_by_key(|t| std::cmp::Reverse(t.memory));
            } else {
                tasks.sort_by(|a, b| b.cpu.total_cmp(&a.cpu));
            }
            let total = tasks.len();
            tasks.truncate(limit);
            let text = tasks.iter().map(|t| format!("{} {} ({:.1}% CPU, {})", t.pid, t.name, t.cpu, rivet_i18n::fmt::size(t.memory))).collect::<Vec<_>>().join("\n");
            answer(if text.is_empty() { "No process matches.".to_string() } else { text }, json!({ "processes": tasks.iter().map(task_json).collect::<Vec<_>>(), "total": total }))
        }
        "end_process" => {
            let Some(pid) = args["pid"].as_u64().filter(|p| *p >= 2 && *p <= i32::MAX as u64).map(|p| p as u32) else { return refused("pid must be a process's pid, 2 or more.") };
            if pid == std::process::id() {
                return refused("That's this tool server's own process.");
            }
            let force = args["force"].as_bool().unwrap_or(false);
            let name = rivet_xdg::system::process(pid).map(|p| p.name).unwrap_or_else(|| pid.to_string());
            match rivet_meter::send(pid, if force { Signal::Kill } else { Signal::End }) {
                Ok(()) => answer(if force { format!("Force quit {name} ({pid}).") } else { format!("Asked {name} ({pid}) to end.") }, json!({ "pid": pid, "name": name, "forced": force })),
                Err(e) if e.raw_os_error() == Some(libc::ESRCH) => refused(format!("There's no process {pid}.")),
                Err(e) if e.raw_os_error() == Some(libc::EPERM) => refused(format!("{name} ({pid}) belongs to another user.")),
                Err(e) => refused(format!("Couldn't end {name} ({pid}): {e}")),
            }
        }
        other => refused(format!("There's no tool called {other}.")),
    }
}

/// The app's tools with the code that runs them.
pub fn app() -> App<'static> {
    App::new("gauge", "rivet-gauge", "Rivet Gauge", env!("CARGO_PKG_VERSION"), INSTRUCTIONS, tools(), call)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_tools::Provider;

    #[test]
    fn lists_its_tools() {
        let names: Vec<String> = app().with_switches(rivet_tools::Switches::default()).list().iter().map(|t| t["name"].as_str().unwrap_or("").to_string()).collect();
        assert!(names.contains(&"gauge_usage".to_string()) && names.contains(&"gauge_processes".to_string()), "{names:?}");
    }

    #[test]
    fn reads_and_ends() {
        let r = call("usage", &json!({}));
        assert_eq!(r["isError"], false, "{r}");
        let mut child = std::process::Command::new("sleep").arg("30").spawn().unwrap();
        let found = call("processes", &json!({ "find": "sleep", "limit": 500 }));
        assert!(found["structuredContent"]["processes"].as_array().unwrap().iter().any(|p| p["pid"] == child.id()), "{found}");
        assert_eq!(call("end_process", &json!({ "pid": child.id() }))["isError"], false);
        child.wait().unwrap();
        assert_eq!(call("end_process", &json!({ "pid": 1 }))["isError"], true);
        assert_eq!(call("end_process", &json!({ "pid": 0 }))["isError"], true);
    }
}
