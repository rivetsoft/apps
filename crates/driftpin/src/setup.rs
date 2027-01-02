//! The lines an assistant's settings need to reach an app's tools, with the command that works
//! for how this copy of the app was installed ([crate::registry::Here::command]). An app's
//! settings window copies them for the person: for this app alone, or for every app of its
//! family through `mcp --all`.

use serde_json::json;

/// The arguments after the command: `mcp`, or `mcp --all` for every app.
pub fn args(all: bool) -> Vec<&'static str> {
    if all { vec!["mcp", "--all"] } else { vec!["mcp"] }
}

/// The `mcpServers` entry most AI programs read (Claude Desktop, Claude Code's `.mcp.json`,
/// Cursor, VS Code, Zed and others), named `name`.
pub fn json(name: &str, command: &str, all: bool) -> String {
    let text = |s: &str| json!(s).to_string();
    let args: Vec<String> = args(all).into_iter().map(text).collect();
    format!("{{\n  \"mcpServers\": {{\n    {}: {{\n      \"command\": {},\n      \"args\": [{}]\n    }}\n  }}\n}}\n", text(name), text(command), args.join(", "))
}

/// One argument as a POSIX shell takes it: as it is when it is plain, else in single quotes.
fn quoted(word: &str) -> String {
    if !word.is_empty() && word.bytes().all(|b| b.is_ascii_alphanumeric() || b"_-./=:@%+,".contains(&b)) { word.to_string() } else { format!("'{}'", word.replace('\'', "'\\''")) }
}

/// The command line that adds it to an AI program with an `mcp add` command (`claude`,
/// `codex`): `claude mcp add notes -- /usr/bin/rivet-notes mcp`.
pub fn shell(adder: &str, name: &str, command: &str, all: bool) -> String {
    format!("{adder} mcp add {} -- {} {}", quoted(name), quoted(command), args(all).join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_the_lines_for_each_install() {
        let one = json("rivet-notes", "/usr/bin/rivet-notes", false);
        let v: serde_json::Value = serde_json::from_str(&one).unwrap();
        assert_eq!(v["mcpServers"]["rivet-notes"], json!({ "command": "/usr/bin/rivet-notes", "args": ["mcp"] }));
        let all = json("rivetsoft", "/home/me/Apps/Rivet Notes.AppImage", true);
        let v: serde_json::Value = serde_json::from_str(&all).unwrap();
        assert_eq!(v["mcpServers"]["rivetsoft"], json!({ "command": "/home/me/Apps/Rivet Notes.AppImage", "args": ["mcp", "--all"] }));
        assert_eq!(one, "{\n  \"mcpServers\": {\n    \"rivet-notes\": {\n      \"command\": \"/usr/bin/rivet-notes\",\n      \"args\": [\"mcp\"]\n    }\n  }\n}\n");
        assert_eq!(shell("claude", "notes", "/usr/bin/rivet-notes", false), "claude mcp add notes -- /usr/bin/rivet-notes mcp");
        assert_eq!(shell("codex", "rivetsoft", "/home/me/Apps/Rivet Notes.AppImage", true), "codex mcp add rivetsoft -- '/home/me/Apps/Rivet Notes.AppImage' mcp --all");
        assert_eq!(quoted("it's"), "'it'\\''s'");
    }
}
