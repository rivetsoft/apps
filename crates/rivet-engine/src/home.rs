//! A Rivet's own home for its engine. Grok and Codex keep everything that is theirs in one
//! folder: settings, MCP servers, plugins, hooks, skills, memory and sessions (`GROK_HOME`,
//! `CODEX_HOME`). The crate points that at a folder of the Rivet's own, so none of the
//! person's are loaded, and writes the settings there itself.
//!
//! Only the sign-in is carried over: the engine's `auth.json`, copied mode 600 into the
//! Rivet's folder and never read for anything but the copy. An engine renews its sign-in by
//! rewriting that file, so whenever the two copies differ, the newer one is copied over the
//! older, at start and at stop. That keeps the person signed in in both places. When the
//! person has signed out, the Rivet's copy is removed too.
//!
//! Grok also reads Claude's and Cursor's MCP servers, hooks, skills and rules from the
//! person's home folder. Its own switches turn those off, both in the settings written here
//! and in the environment, along with cross-session memory and the updater.

use std::ffi::OsString;
use std::fs;
use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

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

const CODEX_CONFIG: &str = "# Written by Riveting for one Rivet. Rewritten each time the Rivet starts.
check_for_update_on_startup = false

[features]
hooks = false
plugins = false
apps = false
memories = false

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

/// Where one Rivet's engine keeps its things, and where the person's own sign-in is.
#[derive(Clone, Debug)]
pub(crate) struct Home {
    dir: PathBuf,
    person: PathBuf,
}

impl Home {
    /// None for Claude, which is kept apart by its flags instead.
    pub(crate) fn new(protocol: Protocol, rivet: &Path, person: Option<&Path>) -> Option<Home> {
        let (folder, var, default) = match protocol {
            Protocol::Claude => return None,
            Protocol::Codex => ("codex", "CODEX_HOME", ".codex"),
            Protocol::Grok => ("grok", "GROK_HOME", ".grok"),
        };
        let person = person.map(Path::to_path_buf).or_else(|| std::env::var_os(var).filter(|v| !v.is_empty()).map(PathBuf::from)).unwrap_or_else(|| std::env::home_dir().unwrap_or_default().join(default));
        Some(Home { dir: rivet.join(folder), person })
    }

    /// Makes the folder, writes the settings and brings the sign-in up to date. Returns the
    /// environment the engine runs with. Any failure stops the start: the engine never falls
    /// back to the person's own folder.
    pub(crate) fn prepare(&self, protocol: Protocol) -> Result<Vec<(&'static str, OsString)>> {
        let name = protocol.name();
        let failed = |_| Error::Failed(format!("{name} couldn't get a folder of its own for this Rivet, so it didn't start."));
        fs::DirBuilder::new().recursive(true).mode(0o700).create(&self.dir).map_err(failed)?;
        let (config, var) = match protocol {
            Protocol::Grok => (GROK_CONFIG, "GROK_HOME"),
            _ => (CODEX_CONFIG, "CODEX_HOME"),
        };
        write_private(&self.dir.join("config.toml"), config.as_bytes()).map_err(failed)?;
        self.sync().map_err(failed)?;
        let mut env = vec![(var, self.dir.clone().into_os_string())];
        if protocol == Protocol::Grok {
            env.extend(GROK_ENV.iter().map(|(k, v)| (*k, OsString::from(v))));
        }
        Ok(env)
    }

    /// Copies the newer sign-in over the older. Neither value leaves this function.
    pub(crate) fn sync(&self) -> std::io::Result<()> {
        let theirs = self.person.join("auth.json");
        let ours = self.dir.join("auth.json");
        let mut a = read_if_there(&theirs)?;
        let mut b = read_if_there(&ours)?;
        let result = match (&a, &b) {
            (None, Some(_)) => fs::remove_file(&ours),
            (Some(a), None) => write_private(&ours, a),
            (Some(a), Some(b)) if a != b => {
                if modified(&ours) > modified(&theirs) {
                    write_private(&theirs, b)
                } else {
                    write_private(&ours, a)
                }
            }
            _ => Ok(()),
        };
        for buf in [&mut a, &mut b].into_iter().flatten() {
            buf.fill(0);
        }
        result
    }
}

fn read_if_there(path: &Path) -> std::io::Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

fn modified(path: &Path) -> Option<std::time::SystemTime> {
    fs::metadata(path).and_then(|m| m.modified()).ok()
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
