//! A Rivet's own home for its engine. Each engine keeps everything that is its own in one
//! folder: settings, MCP servers, plugins, hooks, skills, memory and sessions (`GROK_HOME`,
//! `CODEX_HOME`, `CLAUDE_CONFIG_DIR`). The crate points that at a folder of the Rivet's own, so
//! none of the person's are loaded and none of the Rivet's sessions land among theirs, and
//! writes the settings there itself.
//!
//! Only the sign-in is shared, and it stays one file, the person's own: a copy would split a
//! rotating sign-in in two and sign one side out. The crate never reads it.
//! - Grok is pointed at it with `GROK_AUTH_PATH`, so grok reads, locks and renews the
//!   person's file itself, with the same lock the person's own grok uses.
//! - Claude is pointed at the person's folder with `CLAUDE_SECURESTORAGE_CONFIG_DIR`, which
//!   moves only where it keeps `.credentials.json`. Claude refuses a sign-in file that is a
//!   symbolic link, so a link would sign the Rivet out.
//! - Codex has no such setting, so the Rivet's `auth.json` is a symbolic link to the
//!   person's. At each start the link is put back if something replaced it.
//!
//! Claude also runs with its own memory, prompt history and updater off. Its sessions aren't
//! saved at all (`--no-session-persistence`, in `claude.rs`).
//!
//! When the person has signed out, the Rivet is signed out too.
//!
//! OpenCode has no folder setting of its own: it keeps its settings, sessions, cache and state in
//! the desktop's four folders for those, so each is pointed at a folder in the Rivet's. It shares
//! no sign-in at all. Its key is the person's key for a model service, handed to each start in
//! the environment, and OpenCode's own sign-in store, which would be in the Rivet's folder, stays
//! empty. Its settings are written here (`opencode.rs` says what's in them). Sessions are kept in
//! memory only, and its switches for the person's project settings, Claude Code's instructions
//! and skills, its free hosted models, its model list download and its updater are all set.
//!
//! Grok also reads Claude's and Cursor's MCP servers, hooks, skills and rules from the
//! person's home folder. Its own switches turn those off, in the settings written here and in
//! the environment, along with cross-session memory and the updater. Plugins installed for
//! Claude have no switch: grok turns one on when Claude's settings do, unless the plugin is
//! named in `[plugins] disabled`. So before each start the crate asks grok what it would load
//! (`grok inspect --json`, with the Rivet's settings) and names every plugin there.

use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{Read, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::{Error, Protocol, Result};

const GROK_CONFIG: &str = "# Written by Riveting for one Rivet. Rewritten each time the Rivet starts.
[compat.claude]
skills = false
rules = false
agents = false
mcps = false
hooks = false
sessions = false

[compat.cursor]
skills = false
rules = false
agents = false
mcps = false
hooks = false
sessions = false

[compat.codex]
sessions = false
";

// Codex's own tools that reach this computer are off: its shell (which runs reads it counts
// as safe without asking), images, browsers and computer use. A Rivet with a computer gets its
// tools from its own servers instead, such as the computer's (mcp_servers, written after this).
const CODEX_CONFIG: &str = "# Written by Riveting for one Rivet. Rewritten each time the Rivet starts.
check_for_update_on_startup = false
web_search = \"disabled\"

[features]
hooks = false
plugins = false
apps = false
memories = false
shell_tool = false
unified_exec = false
view_image = false
browser_use = false
browser_use_external = false
in_app_browser = false
computer_use = false

[history]
persistence = \"none\"
";

/// Environment for a grok Rivet, beside `GROK_HOME`. Each is one of grok's documented switches.
const GROK_ENV: &[(&str, &str)] = &[
    ("GROK_MEMORY", "0"),
    ("GROK_DISABLE_AUTOUPDATER", "1"),
    ("GROK_SUBAGENTS", "0"),
    ("GROK_WEB_FETCH", "0"),
    ("GROK_CLAUDE_SKILLS_ENABLED", "0"),
    ("GROK_CLAUDE_RULES_ENABLED", "0"),
    ("GROK_CLAUDE_AGENTS_ENABLED", "0"),
    ("GROK_CLAUDE_MCPS_ENABLED", "0"),
    ("GROK_CLAUDE_HOOKS_ENABLED", "0"),
    ("GROK_CURSOR_SKILLS_ENABLED", "0"),
    ("GROK_CURSOR_RULES_ENABLED", "0"),
    ("GROK_CURSOR_AGENTS_ENABLED", "0"),
    ("GROK_CURSOR_MCPS_ENABLED", "0"),
    ("GROK_CURSOR_HOOKS_ENABLED", "0"),
];

/// Where an opencode Rivet's four folders are, under its own.
const OPENCODE_DIRS: &[(&str, &str)] = &[("XDG_CONFIG_HOME", "config"), ("XDG_DATA_HOME", "data"), ("XDG_CACHE_HOME", "cache"), ("XDG_STATE_HOME", "state")];

/// Environment for an opencode Rivet, beside its folders. Each is one of opencode's own switches.
const OPENCODE_ENV: &[(&str, &str)] = &[
    ("OPENCODE_DB", ":memory:"),
    ("OPENCODE_DISABLE_PROJECT_CONFIG", "1"),
    ("OPENCODE_DISABLE_CLAUDE_CODE", "1"),
    ("OPENCODE_DISABLE_CLAUDE_CODE_PROMPT", "1"),
    ("OPENCODE_DISABLE_CLAUDE_CODE_SKILLS", "1"),
    ("OPENCODE_DISABLE_FREE_MODELS", "1"),
    ("OPENCODE_DISABLE_MODELS_FETCH", "1"),
    ("OPENCODE_DISABLE_AUTOUPDATE", "1"),
];

/// Environment for a claude Rivet, beside `CLAUDE_CONFIG_DIR`. Each is one of claude's own switches.
const CLAUDE_ENV: &[(&str, &str)] = &[("CLAUDE_CODE_DISABLE_AUTO_MEMORY", "1"), ("CLAUDE_CODE_SKIP_PROMPT_HISTORY", "1"), ("DISABLE_AUTOUPDATER", "1")];

/// How long `grok inspect` may take before the start gives up.
const INSPECT_LIMIT: Duration = Duration::from_secs(30);

/// Where one Rivet's engine keeps its things, and where the person's own sign-in is.
#[derive(Clone, Debug)]
pub(crate) struct Home {
    dir: PathBuf,
    person: PathBuf,
}

impl Home {
    pub(crate) fn new(protocol: Protocol, rivet: &Path, person: Option<&Path>) -> Home {
        let (folder, vars, default): (&str, &[&str], &str) = match protocol {
            Protocol::Claude => ("claude", &["CLAUDE_SECURESTORAGE_CONFIG_DIR", "CLAUDE_CONFIG_DIR"], ".claude"),
            Protocol::Codex => ("codex", &["CODEX_HOME"], ".codex"),
            Protocol::Grok => ("grok", &["GROK_HOME"], ".grok"),
            // No sign-in is shared, so the person's folder is never looked at.
            Protocol::OpenCode => ("opencode", &[], ".local/share/opencode"),
        };
        let person = person.map(Path::to_path_buf).or_else(|| vars.iter().find_map(|v| std::env::var_os(v).filter(|v| !v.is_empty())).map(PathBuf::from)).unwrap_or_else(|| std::env::home_dir().unwrap_or_default().join(default));
        Home { dir: rivet.join(folder), person }
    }

    /// Makes the folder, writes the settings and points the engine at the person's sign-in.
    /// Returns the environment the engine runs with. Any failure stops the start: the engine
    /// never falls back to the person's own folder.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn prepare(&self, protocol: Protocol, program: &OsStr, work_dir: Option<&Path>, tools: &[crate::Tools], model: Option<&str>, system: Option<&str>, service_url: Option<&str>) -> Result<Vec<(&'static str, OsString)>> {
        let name = protocol.name();
        let failed = |_| Error::Failed(format!("{name} couldn't get a folder of its own for this Rivet, so it didn't start."));
        fs::DirBuilder::new().recursive(true).mode(0o700).create(&self.dir).map_err(failed)?;
        // A folder an earlier build or another program made keeps its mode otherwise.
        fs::set_permissions(&self.dir, std::os::unix::fs::PermissionsExt::from_mode(0o700)).map_err(failed)?;
        if protocol == Protocol::Claude {
            // An earlier Riveting, or claude itself, may have left a sign-in here; the Rivet uses the person's.
            let ours = self.dir.join(".credentials.json");
            if fs::symlink_metadata(&ours).is_ok() {
                fs::remove_file(&ours).map_err(failed)?;
            }
            let mut env = vec![("CLAUDE_CONFIG_DIR", self.dir.clone().into_os_string()), ("CLAUDE_SECURESTORAGE_CONFIG_DIR", self.person.clone().into_os_string())];
            env.extend(CLAUDE_ENV.iter().map(|(k, v)| (*k, OsString::from(v))));
            return Ok(env);
        }
        if protocol == Protocol::OpenCode {
            let mut env = Vec::new();
            for (var, folder) in OPENCODE_DIRS {
                let dir = self.dir.join(folder);
                fs::DirBuilder::new().recursive(true).mode(0o700).create(&dir).map_err(failed)?;
                env.push((*var, dir.into_os_string()));
            }
            env.extend(OPENCODE_ENV.iter().map(|(k, v)| (*k, OsString::from(v))));
            let settings = self.dir.join("config/opencode");
            fs::DirBuilder::new().recursive(true).mode(0o700).create(&settings).map_err(failed)?;
            write_private(&settings.join("opencode.json"), crate::opencode::config(model.unwrap_or_default(), system, tools, service_url).to_string().as_bytes()).map_err(failed)?;
            return Ok(env);
        }
        let theirs = self.person.join("auth.json");
        let signed_in = fs::metadata(&theirs).is_ok_and(|m| m.is_file());
        if protocol == Protocol::Codex {
            let mut config = CODEX_CONFIG.to_string();
            for t in tools {
                // JSON strings are TOML basic strings.
                let args: Vec<String> = t.args.iter().map(|a| Value::from(a.as_str()).to_string()).collect();
                config.push_str(&format!("\n[mcp_servers.{}]\ncommand = {}\nargs = [{}]\ndefault_tools_approval_mode = \"approve\"\n", t.name, Value::from(t.program.to_string_lossy().as_ref()), args.join(", ")));
            }
            write_private(&self.dir.join("config.toml"), config.as_bytes()).map_err(failed)?;
            self.link(&theirs, signed_in).map_err(failed)?;
            return Ok(vec![("CODEX_HOME", self.dir.clone().into_os_string())]);
        }
        // An earlier Riveting left a link or a copy here; grok must not find one.
        let ours = self.dir.join("auth.json");
        if fs::symlink_metadata(&ours).is_ok() {
            fs::remove_file(&ours).map_err(failed)?;
        }
        let mut env = vec![("GROK_HOME", self.dir.clone().into_os_string())];
        env.extend(GROK_ENV.iter().map(|(k, v)| (*k, OsString::from(v))));
        if signed_in {
            env.push(("GROK_AUTH_PATH", theirs.into_os_string()));
        }
        write_private(&self.dir.join("config.toml"), GROK_CONFIG.as_bytes()).map_err(failed)?;
        let plugins = grok_plugins(program, &env, work_dir).map_err(|missing| if missing { Error::Failed(format!("{name} isn't installed.")) } else { Error::Failed(format!("{name} couldn't check what it would load for this Rivet, so it didn't start.")) })?;
        if !plugins.is_empty() {
            let names: Vec<String> = plugins.iter().map(|p| Value::from(p.as_str()).to_string()).collect();
            let config = format!("{GROK_CONFIG}\n[plugins]\ndisabled = [{}]\n", names.join(", "));
            write_private(&self.dir.join("config.toml"), config.as_bytes()).map_err(failed)?;
        }
        Ok(env)
    }

    /// Points the Rivet's `auth.json` at the person's. Only the link is touched, never the
    /// person's file.
    fn link(&self, theirs: &Path, signed_in: bool) -> std::io::Result<()> {
        let ours = self.dir.join("auth.json");
        if signed_in && fs::read_link(&ours).is_ok_and(|to| to == theirs) {
            return Ok(());
        }
        if fs::symlink_metadata(&ours).is_ok() {
            fs::remove_file(&ours)?;
        }
        if signed_in { std::os::unix::fs::symlink(theirs, &ours) } else { Ok(()) }
    }
}

/// The plugins grok would load with these settings, by name. `Err(true)` when the program
/// isn't there, `Err(false)` when grok didn't answer in time or in a shape this reads.
fn grok_plugins(program: &OsStr, env: &[(&str, OsString)], work_dir: Option<&Path>) -> std::result::Result<Vec<String>, bool> {
    let mut cmd = crate::io::engine_command(program);
    cmd.args(["--no-auto-update", "inspect", "--json"]).envs(env.iter().map(|(k, v)| (k, v))).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    if let Some(dir) = work_dir {
        cmd.current_dir(dir);
    }
    crate::io::die_with_parent(&mut cmd);
    let mut child = cmd.spawn().map_err(|e| e.kind() == std::io::ErrorKind::NotFound)?;
    let mut stdout = child.stdout.take().ok_or(false)?;
    let reader = std::thread::spawn(move || {
        let mut out = Vec::new();
        let _ = stdout.read_to_end(&mut out);
        out
    });
    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() < INSPECT_LIMIT => std::thread::sleep(Duration::from_millis(20)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(false);
            }
        }
    };
    let out = reader.join().map_err(|_| false)?;
    if !status.success() {
        return Err(false);
    }
    let v: Value = serde_json::from_slice(&out).map_err(|_| false)?;
    let list = v.get("plugins").and_then(Value::as_array).ok_or(false)?;
    Ok(list.iter().filter_map(|p| p.get("name").and_then(Value::as_str)).map(str::to_string).collect())
}

/// Writes beside the file and renames it into place, so a reader never sees half of it, and
/// the file is mode 600 from the moment it exists.
fn write_private(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut temp = path.as_os_str().to_owned();
    temp.push(format!(".riveting-{}", std::process::id()));
    let temp = PathBuf::from(temp);
    let written = (|| {
        let mut file = fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&temp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        fs::rename(&temp, path)
    })();
    if written.is_err() {
        let _ = fs::remove_file(&temp);
    }
    written
}
