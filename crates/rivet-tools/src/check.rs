//! For an app's own checks of its tools (`tests/tools.rs`): the built program in a throwaway
//! home, its tools listed and called as a controller does ([crate::client]), and a conversation
//! with `PROGRAM mcp` as an AI app has it. Nothing here reads or writes the person's own files.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use serde_json::{Value, json};

use crate::client::{self, Client, Local, Ran, Runner, Target};

const ME: Client = Client { name: "check", version: "1" };
const LIMIT: Duration = Duration::from_secs(60);

/// A throwaway home folder, removed when it goes.
pub struct Home(PathBuf);

impl Home {
    /// A new, empty one. `label` names it among the temporary folders.
    pub fn new(label: &str) -> Home {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("rivet-tools-check-{label}-{}-{}", std::process::id(), NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a temporary folder");
        Home(std::fs::canonicalize(&dir).unwrap_or(dir))
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    /// A file in it with this text, its folders made.
    pub fn file(&self, path: &str, text: impl AsRef<[u8]>) -> PathBuf {
        let p = self.0.join(path);
        std::fs::create_dir_all(p.parent().expect("a folder")).expect("the file's folder");
        std::fs::write(&p, text).expect("the file");
        p
    }

    /// The home's folders as environment variables: `HOME` and the XDG folders under it, the
    /// runtime folder too, and no session bus, so no tool reaches an app the person has running
    /// or their keyring.
    pub fn env(&self) -> Vec<(String, String)> {
        let p = |s: &str| self.0.join(s).to_string_lossy().into_owned();
        vec![
            ("HOME".into(), p("")),
            ("XDG_CONFIG_HOME".into(), p(".config")),
            ("XDG_DATA_HOME".into(), p(".local/share")),
            ("XDG_STATE_HOME".into(), p(".local/state")),
            ("XDG_CACHE_HOME".into(), p(".cache")),
            ("XDG_RUNTIME_DIR".into(), p(".run")),
            ("DBUS_SESSION_BUS_ADDRESS".into(), format!("unix:path={}", p(".run/no-bus"))),
            ("LC_ALL".into(), "C".into()),
        ]
    }

    /// The names of the tools `program` lists for the app `id`.
    pub fn list(&self, id: &str, program: &str) -> Vec<String> {
        let tools = client::list(self, &Target { id, program, name: id }, ME, LIMIT).unwrap_or_else(|| panic!("{program} mcp lists its tools"));
        tools.iter().filter_map(|t| t["name"].as_str().map(str::to_string)).collect()
    }

    /// Calls the tool `tool` (its own name) of the app `id`. `asked`: with the person's OK in hand.
    pub fn call(&self, id: &str, program: &str, tool: &str, args: Value, asked: bool) -> Value {
        match client::call(self, &Target { id, program, name: id }, tool, args, asked, ME, LIMIT) {
            Ok(v) => v,
            Err(e) => panic!("{program} mcp failed at {tool}: {e}"),
        }
    }

    /// One conversation with `program ARGS` after the handshake: the messages in, every line
    /// it printed out. `can_ask`: the AI app can ask the person (elicitation).
    pub fn talk(&self, program: &str, args: &[&str], can_ask: bool, messages: &[Value]) -> Vec<Value> {
        let caps = if can_ask { json!({ "elicitation": {} }) } else { json!({}) };
        let init = json!({ "jsonrpc": "2.0", "id": 0, "method": "initialize", "params": { "protocolVersion": "2025-06-18", "capabilities": caps, "clientInfo": { "name": "check", "version": "1" } } });
        let mut child = Command::new(program).args(args).envs(self.env()).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().expect("the program runs");
        let text: String = std::iter::once(&init).chain(messages).map(|m| format!("{m}\n")).collect();
        child.stdin.take().expect("its input").write_all(text.as_bytes()).expect("the messages go in");
        let out = child.wait_with_output().expect("it ends");
        String::from_utf8_lossy(&out.stdout).lines().filter_map(|l| serde_json::from_str(l).ok()).collect()
    }
}

/// Runs tool servers on this computer, in this home.
impl Runner for Home {
    fn run(&self, argv: &[&str], input: &[u8], env: &[(String, String)], limit: Duration) -> Result<Ran, String> {
        let env: Vec<(String, String)> = self.env().into_iter().chain(env.iter().cloned()).collect();
        Local.run(argv, input, &env, limit)
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A `tools/call` message.
pub fn call(id: u64, name: &str, args: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "method": "tools/call", "params": { "name": name, "arguments": args } })
}

/// The answer to the `n`th question asked (`ask-N`): yes or no.
pub fn reply(n: u64, yes: bool) -> Value {
    json!({ "jsonrpc": "2.0", "id": format!("ask-{n}"), "result": { "action": if yes { "accept" } else { "decline" }, "content": {} } })
}

/// A result's text.
pub fn text(result: &Value) -> &str {
    result["content"][0]["text"].as_str().unwrap_or("")
}
