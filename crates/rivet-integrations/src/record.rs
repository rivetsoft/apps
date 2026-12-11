//! The integrations file: `[id]` then `key=value` lines, like every Rivet settings file. Unknown
//! keys are skipped, so a newer file still loads. A token is never in it: see [crate::secrets].
//!
//! ```text
//! [github]
//! name=GitHub
//! entry=github
//! source=mcp
//! address=https://api.githubcopilot.com/mcp/
//! who=all
//! rivets=
//! changes=ask
//! tools_off=delete_repository
//! tools_on=
//! added_by=
//! key_ref=
//! account=
//! header=
//! command=
//! env=
//! ```

use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};

/// The sources this version serves. An integration with another source is kept in the file
/// but gives no tools.
pub const SOURCES: &[&str] = &["mcp", crate::onepassword::SOURCE, crate::account::SOURCE, crate::composio::SOURCE, crate::composio::APP_SOURCE, crate::activepieces::SOURCE, crate::api::SOURCE, crate::local::SOURCE];

/// Who an integration is for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Who {
    /// Every Rivet, and the ones made later.
    #[default]
    All,
    /// Only the Rivets listed in [Integration::rivets].
    Rivets,
}

/// What happens when a Rivet uses a tool that changes something.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Changes {
    /// The call waits for the person to allow it.
    #[default]
    Ask,
    /// The call runs.
    Allow,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Integration {
    /// Lower case letters, digits and dashes; the front of its tools' names (`github__list_issues`).
    pub id: String,
    pub name: String,
    /// The library entry it was added from ([crate::catalog]).
    pub entry: String,
    /// How it signs in and where its tools come from: `mcp`, an MCP server at an address.
    pub source: String,
    pub address: String,
    pub who: Who,
    /// The Rivets it's for, by id, when [Integration::who] is [Who::Rivets].
    pub rivets: Vec<String>,
    pub changes: Changes,
    /// Tools the person turned off, by the server's own names. They aren't listed.
    pub tools_off: Vec<String>,
    /// For an app with more tools than a Rivet can be given at once ([crate::composio::MANY]),
    /// the only ones it gets. Empty gives every tool but [Integration::tools_off].
    pub tools_on: Vec<String>,
    /// The Rivet that asked for it, or empty when the person added it.
    pub added_by: String,
    /// Where its key is read from in 1Password (`op://Rivets/Stripe/credential`), instead of the
    /// keyring. A reference isn't a secret, so it can be in this file.
    pub key_ref: String,
    /// The sign-in it reads through (`google:me@example.org`), for an account integration. The
    /// sign-in itself is `rivet-accounts`', with its token in the keyring. For Composio, the
    /// person's own user id there; for an app connected through Composio, its connected account.
    pub account: String,
    /// The header an API's key goes in (`X-API-Key`), for an [crate::api] integration; empty
    /// sends it as `Authorization: Bearer`.
    pub header: String,
    /// The command that starts an MCP server on this computer, for a [crate::local] integration.
    pub command: String,
    /// The names of the environment variables that server is given. Their values are secrets.
    pub env: Vec<String>,
}

impl Integration {
    /// Whether the Rivet with this id may use it.
    pub fn for_rivet(&self, rivet: &str) -> bool {
        match self.who {
            Who::All => true,
            Who::Rivets => self.rivets.iter().any(|r| r == rivet),
        }
    }

    /// Whether this version can serve its tools.
    pub fn served(&self) -> bool {
        match self.source.as_str() {
            crate::onepassword::SOURCE | crate::composio::APP_SOURCE => true,
            // Composio with a person's own user id is where their apps are connected, and the
            // apps are served one by one; without one it serves Composio's own tools, as before.
            crate::composio::SOURCE => self.account.is_empty(),
            crate::account::SOURCE => !self.account.is_empty(),
            crate::local::SOURCE => !self.command.trim().is_empty(),
            s => SOURCES.contains(&s) && !self.address.is_empty(),
        }
    }

    /// Turns it on or off for one Rivet. Turning one off that is for every Rivet keeps it for
    /// `others`, the other Rivets there are now.
    pub fn set_for(&mut self, rivet: &str, on: bool, others: &[String]) {
        if self.for_rivet(rivet) == on {
            return;
        }
        if self.who == Who::All {
            self.who = Who::Rivets;
            self.rivets = others.iter().filter(|r| *r != rivet).cloned().collect();
            return;
        }
        if on {
            self.rivets.push(rivet.to_string());
        } else {
            self.rivets.retain(|r| r != rivet);
        }
    }
}

/// Where the file is: `~/.config/riveting/integrations`.
pub fn path() -> PathBuf {
    rivet_xdg::places::config_home().join("riveting/integrations")
}

/// The integrations in a file's text. A section with no usable id is skipped.
pub fn parse(text: &str) -> Vec<Integration> {
    let mut out: Vec<Integration> = Vec::new();
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(id) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            if safe_id(id) && !out.iter().any(|i| i.id == id) {
                out.push(Integration { id: id.to_string(), source: "mcp".into(), ..Default::default() });
            } else {
                out.push(Integration::default());
            }
            continue;
        }
        let (Some(i), Some((k, v))) = (out.last_mut(), line.split_once('=')) else { continue };
        let list = |v: &str| v.split(',').map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).collect::<Vec<_>>();
        match k.trim() {
            "name" => i.name = v.to_string(),
            "entry" => i.entry = v.to_string(),
            "source" => i.source = v.to_string(),
            "address" => i.address = v.to_string(),
            "who" => i.who = if v == "rivets" { Who::Rivets } else { Who::All },
            "rivets" => i.rivets = list(v),
            "changes" => i.changes = if v == "allow" { Changes::Allow } else { Changes::Ask },
            "tools_off" => i.tools_off = list(v),
            "tools_on" => i.tools_on = list(v),
            "added_by" => i.added_by = v.to_string(),
            "key_ref" => i.key_ref = v.to_string(),
            "account" => i.account = v.to_string(),
            "header" => i.header = v.to_string(),
            "command" => i.command = v.to_string(),
            "env" => i.env = list(v),
            _ => {}
        }
    }
    out.retain(|i| !i.id.is_empty());
    out
}

/// The file's text.
pub fn text(all: &[Integration]) -> String {
    let mut out = String::from("# Riveting's integrations. Tokens are in your keyring, never here.\n");
    for i in all {
        let who = if i.who == Who::Rivets { "rivets" } else { "all" };
        let changes = if i.changes == Changes::Allow { "allow" } else { "ask" };
        out.push_str(&format!(
            "\n[{}]\nname={}\nentry={}\nsource={}\naddress={}\nwho={who}\nrivets={}\nchanges={changes}\ntools_off={}\ntools_on={}\nadded_by={}\nkey_ref={}\naccount={}\nheader={}\ncommand={}\nenv={}\n",
            i.id,
            one_line(&i.name),
            one_line(&i.entry),
            one_line(&i.source),
            one_line(&i.address),
            i.rivets.join(","),
            i.tools_off.join(","),
            i.tools_on.join(","),
            one_line(&i.added_by),
            one_line(&i.key_ref),
            one_line(&i.account),
            one_line(&i.header),
            one_line(&i.command),
            i.env.join(",")
        ));
    }
    out
}

/// The integrations in the file, or none when there's no file.
pub fn load(path: &Path) -> Vec<Integration> {
    std::fs::read_to_string(path).map(|t| parse(&t)).unwrap_or_default()
}

/// Writes the file, readable by the person only.
pub fn save(path: &Path, all: &[Integration]) -> Result<(), String> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension("tmp");
    let mut f = std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&tmp).map_err(|e| e.to_string())?;
    f.write_all(text(all).as_bytes()).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())
}

/// An id for a new integration named `name`, not one of `taken`.
pub fn new_id(name: &str, taken: &[Integration]) -> String {
    let mut base: String = name.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    base = base.split('-').filter(|s| !s.is_empty()).collect::<Vec<_>>().join("-");
    base.truncate(24);
    let base = base.trim_end_matches('-').to_string();
    let base = if base.is_empty() { "integration".to_string() } else { base };
    let mut id = base.clone();
    let mut n = 2;
    while taken.iter().any(|i| i.id == id) {
        id = format!("{base}-{n}");
        n += 1;
    }
    id
}

/// Whether an id is lower case letters, digits and dashes, 1 to 32 of them.
pub fn safe_id(id: &str) -> bool {
    (1..=32).contains(&id.len()) && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// An integration as Burrow Bubble takes and gives it. Never a key.
pub fn to_json(i: &Integration) -> serde_json::Value {
    serde_json::json!({
        "id": i.id, "name": i.name, "entry": i.entry, "source": i.source, "address": i.address,
        "who": if i.who == Who::Rivets { "rivets" } else { "all" }, "rivets": i.rivets,
        "changes": if i.changes == Changes::Allow { "allow" } else { "ask" }, "tools_off": i.tools_off, "tools_on": i.tools_on,
        "added_by": i.added_by, "key_ref": i.key_ref, "account": i.account, "header": i.header, "command": i.command, "env": i.env,
    })
}

/// An integration from [to_json]'s form. Anything else in it is ignored; None without a safe id
/// or a name.
pub fn from_json(v: &serde_json::Value) -> Option<Integration> {
    let s = |k: &str| v.get(k).and_then(serde_json::Value::as_str).unwrap_or("").to_string();
    let list = |k: &str| v.get(k).and_then(serde_json::Value::as_array).into_iter().flatten().filter_map(serde_json::Value::as_str).map(str::to_string).collect::<Vec<_>>();
    let i = Integration {
        id: s("id"),
        name: s("name"),
        entry: s("entry"),
        source: s("source"),
        address: s("address"),
        who: if s("who") == "rivets" { Who::Rivets } else { Who::All },
        rivets: list("rivets"),
        changes: if s("changes") == "allow" { Changes::Allow } else { Changes::Ask },
        tools_off: list("tools_off"),
        tools_on: list("tools_on"),
        added_by: s("added_by"),
        key_ref: s("key_ref"),
        account: s("account"),
        header: s("header"),
        command: s("command"),
        env: list("env"),
    };
    (safe_id(&i.id) && !i.name.is_empty()).then_some(i)
}

/// A short stamp of the integrations a Rivet has, which changes when any of them does. The
/// window puts it in the tool server's arguments, so a Rivet's provider starts again with the
/// new list.
pub fn stamp(all: &[Integration], rivet: &str) -> String {
    let mut h = DefaultHasher::new();
    all.iter().filter(|i| i.for_rivet(rivet)).for_each(|i| i.hash(&mut h));
    format!("{:016x}", h.finish())
}

fn one_line(s: &str) -> String {
    s.replace(['\n', '\r'], " ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn github() -> Integration {
        Integration { id: "github".into(), name: "GitHub".into(), entry: "github".into(), source: "mcp".into(), address: "https://api.githubcopilot.com/mcp/".into(), tools_off: vec!["delete_repository".into()], ..Default::default() }
    }

    #[test]
    fn the_file_round_trips_and_skips_what_it_doesnt_know() {
        let linear = Integration {
            id: "linear".into(),
            name: "Linear".into(),
            source: "mcp".into(),
            address: "https://mcp.linear.app/mcp".into(),
            who: Who::Rivets,
            rivets: vec!["nova".into(), "ada".into()],
            changes: Changes::Allow,
            added_by: "nova".into(),
            key_ref: "op://Rivets/Linear/credential".into(),
            ..Default::default()
        };
        let calendar = Integration { id: "google-calendar".into(), name: "Google Calendar".into(), source: "account".into(), account: "google:me@example.org".into(), ..Default::default() };
        let weather = Integration { id: "weather".into(), name: "Weather".into(), source: "api".into(), address: "https://weather.example.org/v1".into(), header: "X-API-Key".into(), ..Default::default() };
        let gmail = Integration { id: "gmail".into(), name: "Gmail".into(), entry: "gmail".into(), source: crate::composio::APP_SOURCE.into(), account: "ca_sample".into(), tools_on: vec!["GMAIL_FETCH_EMAILS".into(), "GMAIL_SEND_EMAIL".into()], ..Default::default() };
        let postgres = Integration { id: "postgres".into(), name: "Postgres".into(), source: "local-mcp".into(), command: "npx -y @example/postgres-mcp".into(), env: vec!["DATABASE_URL".into(), "PGPASSWORD".into()], ..Default::default() };
        assert!(weather.served() && postgres.served() && !Integration { command: " ".into(), ..postgres.clone() }.served());
        assert!(gmail.served());
        let all = vec![github(), linear, calendar, weather, postgres, gmail];
        assert_eq!(parse(&text(&all)), all);
        let newer = format!("{}shade=teal\n[Bad Id]\nname=Nope\n[github]\nname=Twice\n", text(&all));
        assert_eq!(parse(&newer), all, "an unknown key, a bad id and a second [github] are skipped");
    }

    #[test]
    fn who_it_is_for() {
        let mut g = github();
        assert!(g.for_rivet("nova") && g.for_rivet("someone-new"), "every Rivet by default");
        let everyone = ["nova".to_string(), "ada".to_string(), "kai".to_string()];
        g.set_for("ada", false, &everyone);
        assert_eq!((g.who, g.rivets.clone()), (Who::Rivets, vec!["nova".to_string(), "kai".to_string()]));
        g.set_for("ada", true, &everyone);
        assert!(g.for_rivet("ada") && !g.for_rivet("someone-new"));
    }

    #[test]
    fn a_new_id_is_safe_and_unique() {
        assert_eq!(new_id("GitHub", &[]), "github");
        assert_eq!(new_id("GitHub", &[github()]), "github-2");
        assert_eq!(new_id("My  Home / Assistant!", &[]), "my-home-assistant");
        assert_eq!(new_id("???", &[]), "integration");
        assert!(safe_id(&new_id("A very long name that keeps going and going", &[])));
    }

    #[test]
    fn the_stamp_changes_with_what_a_rivet_has() {
        let mut all = vec![github()];
        let before = stamp(&all, "nova");
        all[0].changes = Changes::Allow;
        assert_ne!(stamp(&all, "nova"), before);
        all[0].who = Who::Rivets;
        assert_eq!(stamp(&all, "nova"), stamp(&[], "nova"), "nothing for nova");
    }

    #[test]
    fn a_saved_file_is_private() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("rivet-integrations-{}", std::process::id()));
        let path = dir.join("integrations");
        save(&path, &[github()]).unwrap();
        assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
        assert_eq!(load(&path), vec![github()]);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
