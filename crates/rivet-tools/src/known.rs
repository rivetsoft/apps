//! The Rivet apps that have tools, so a controller knows which to ask without running every
//! program. Each is marked `tools = true` in its `[package.metadata.rivet]`, and a test holds this
//! list to those marks.

use crate::client::Target;

/// Every app with a tool server, `PROGRAM mcp`, in the order a controller lists them.
pub const APPS: [Target<'static>; 19] = [
    Target { id: "files", program: "rivet-files", name: "Rivet Files" },
    Target { id: "notes", program: "rivet-notes", name: "Rivet Notes" },
    Target { id: "edit", program: "rivet-edit", name: "Rivet Edit" },
    Target { id: "calendar", program: "rivet-calendar", name: "Rivet Calendar" },
    Target { id: "mail", program: "rivet-mail", name: "Rivet Mail" },
    Target { id: "bookmarks", program: "rivet-bookmarks", name: "Rivet Bookmarks" },
    Target { id: "calc", program: "rivet-calc", name: "Rivet Calc" },
    Target { id: "gauge", program: "rivet-gauge", name: "Rivet Gauge" },
    Target { id: "diskjockey", program: "rivet-diskjockey", name: "Rivet Disk Jockey" },
    Target { id: "color", program: "rivet-color", name: "Rivet Color" },
    Target { id: "longshot", program: "rivet-longshot", name: "Rivet Long Shot" },
    Target { id: "vice", program: "rivet-vice", name: "Rivet Vice" },
    Target { id: "reader", program: "rivet-reader", name: "Rivet Reader" },
    Target { id: "terminal", program: "rivet-terminal", name: "Rivet Terminal" },
    Target { id: "ftp", program: "rivet-ftp", name: "Rivet FTP" },
    Target { id: "cinema", program: "rivet-cinema", name: "Rivet Cinema" },
    Target { id: "snip", program: "rivet-snip", name: "Rivet Snip" },
    Target { id: "shell", program: "rivet-shell", name: "Rivet Shell" },
    Target { id: "manager", program: "rivet-manager", name: "Rivet Manager" },
];

/// The app with this program, if it has tools.
pub fn by_program(program: &str) -> Option<Target<'static>> {
    APPS.iter().find(|a| a.program == program).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A value in an app's `[package.metadata.rivet]` table.
    fn meta(toml: &str, key: &str) -> Option<String> {
        let table = toml.split("[package.metadata.rivet]").nth(1)?.split("\n[").next()?;
        table.lines().find_map(|l| {
            let (k, v) = l.split_once('=')?;
            (k.trim() == key).then(|| v.trim().trim_matches('"').to_string())
        })
    }

    #[test]
    fn the_list_matches_the_apps_marks() {
        let apps = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps");
        let mut marked = Vec::new();
        for dir in std::fs::read_dir(apps).unwrap().flatten() {
            let Ok(toml) = std::fs::read_to_string(dir.path().join("Cargo.toml")) else { continue };
            if meta(&toml, "tools").as_deref() == Some("true") {
                marked.push((meta(&toml, "id").unwrap(), meta(&toml, "program").unwrap(), meta(&toml, "name").unwrap()));
            }
        }
        marked.sort();
        let mut listed: Vec<(String, String, String)> = APPS.iter().map(|a| (a.id.to_string(), a.program.to_string(), a.name.to_string())).collect();
        listed.sort();
        assert_eq!(marked, listed, "mark an app with tools = true in its [package.metadata.rivet] and list it here, or neither");
        assert_eq!(by_program("rivet-notes").map(|a| a.id), Some("notes"));
    }
}
