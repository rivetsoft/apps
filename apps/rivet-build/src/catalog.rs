//! \`rivet-build catalog\`: the catalog of apps Rivet Manager and rivet-tui fetch, made from each app's
//! \`[package.metadata.rivet]\` and rivet.toml's \`[catalog]\` (docs/catalog.md). It writes the copy
//! compiled into rivet-install (\`crates/rivet-install/catalog.json\`), checks that copy against the
//! workspace, or writes the published catalog with the apps' icons beside it.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::Result;
use crate::project::{AppKind, CatalogSection, Channel, Project, Role, Workspace};

/// The catalog's format. A change older clients can't read raises it; a field they can do
/// without doesn't (docs/catalog.md).
pub const SCHEMA: u32 = 1;

/// The systems an app can run on (\`runs-on\`).
pub const SYSTEMS: &[&str] = &["linux", "freebsd"];

/// The programs that read the catalog, by their ids (\`min-client\`).
pub const CLIENTS: &[&str] = &["manager", "tui"];

/// A `min-client` table as the catalog has it. Rivet Manager TUI was rivetctl, and a rivetctl
/// from then looks its minimum up under that name, so `tui` is written under both.
fn for_clients(min: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    let mut out = min.clone();
    if let Some(v) = min.get("tui") {
        out.insert("rivetctl".into(), v.clone());
    }
    out
}

pub const HELP: &str = "rivet-build catalog: the catalog of apps Rivet Manager and rivet-tui fetch (docs/catalog.md)

Usage:
  rivet-build catalog                 Write the built-in copy rivet-install compiles in
  rivet-build catalog --check         Fail when the built-in copy isn't what the apps' metadata says
  rivet-build catalog --publish DIR   Write catalog.json, stamped with the time and commit, and every
                                app's icons into DIR, for the catalog release
";

/// A version like 0.13.0.
pub fn is_version(v: &str) -> bool {
    !v.is_empty() && v.split('.').all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

#[derive(Serialize)]
struct Catalog {
    schema: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    generated: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    commit: Option<String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    min_client: BTreeMap<String, String>,
    apps: Vec<App>,
}

#[derive(Serialize)]
struct App {
    id: String,
    title: String,
    blurb: String,
    kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    category: Option<&'static str>,
    bin: String,
    dist: String,
    tag_prefix: String,
    held: bool,
    edge_while_held: bool,
    system: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    was: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    bin_was: Option<String>,
    os: Vec<String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    min_client: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    yanked: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    signed_from: Option<String>,
    icons: Icons,
}

#[derive(Serialize)]
struct Icons {
    retro: Icon,
    modern: Icon,
}

#[derive(Serialize)]
struct Icon {
    url: String,
    sha256: String,
}

/// An icon file the published catalog carries: its name beside catalog.json, and where it is here.
pub struct IconFile {
    pub name: String,
    pub path: PathBuf,
}

fn section(ws: &Workspace) -> Result<&CatalogSection> {
    ws.config.as_ref().and_then(|c| c.catalog.as_ref()).ok_or_else(|| "rivet.toml has no [catalog] (docs/catalog.md)".to_string())
}

/// What Rivet Manager does with it: an app it opens, the shell (Open is its settings), itself, a
/// command for the terminal, or a compositor.
fn kind(p: &Project) -> &'static str {
    match (p.meta.role, p.meta.kind) {
        (Some(Role::Manager), _) => "manager",
        (Some(Role::Shell), _) => "shell",
        (_, AppKind::Compositor) => "compositor",
        _ if p.meta.release.system => "command",
        (_, AppKind::Gui) => "app",
        _ => "command",
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// The folder the catalog's URL is in, where its icons are.
fn base_of(url: &str) -> &str {
    url.rsplit_once('/').map_or(url, |(b, _)| b)
}

/// The apps in the catalog, in its order.
pub fn listed<'a>(ws: &'a Workspace, c: &CatalogSection) -> Vec<&'a Project> {
    c.order.iter().filter_map(|id| ws.projects.iter().find(|p| &p.meta.id == id)).collect()
}

/// The catalog as JSON, and the icon files it names.
pub fn build(ws: &Workspace, stamp: Option<(String, String)>) -> Result<(String, Vec<IconFile>)> {
    let c = section(ws)?;
    let base = base_of(&c.url);
    let mut icons = Vec::new();
    let mut apps = Vec::new();
    for p in listed(ws, c) {
        let m = &p.meta;
        let r = &m.release;
        let icon = m.icon.as_ref().ok_or_else(|| format!("{}: the catalog needs its icon", p.rel))?;
        let mut pair = Vec::new();
        for name in [format!("{icon}.svg"), format!("{icon}-modern.svg")] {
            let path = p.dir.join("data").join(&name);
            let bytes = std::fs::read(&path).map_err(|e| format!("couldn't read {}: {e}", path.display()))?;
            pair.push(Icon { url: format!("{base}/{name}"), sha256: sha256_hex(&bytes) });
            icons.push(IconFile { name, path });
        }
        let modern = pair.pop().unwrap_or(Icon { url: String::new(), sha256: String::new() });
        let retro = pair.pop().unwrap_or(Icon { url: String::new(), sha256: String::new() });
        let blurb = m.copy.as_ref().map(|w| w.short.clone()).unwrap_or_else(|| p.description.clone());
        apps.push(App {
            id: m.id.clone(),
            title: m.name.clone(),
            blurb,
            kind: kind(p),
            category: m.category.map(|c| c.word()),
            bin: m.program.clone(),
            dist: r.dist.clone(),
            tag_prefix: r.tag.clone(),
            held: r.held,
            edge_while_held: r.edge_while_held,
            system: r.system,
            was: r.old_name.clone(),
            bin_was: r.old_program.clone(),
            os: m.runs_on.clone(),
            min_client: for_clients(&r.min_client),
            yanked: r.yanked.clone(),
            signed_from: r.signed_from.clone(),
            icons: Icons { retro, modern },
        });
    }
    let (generated, commit) = match stamp {
        Some((g, c)) => (Some(g), Some(c)),
        None => (None, None),
    };
    let cat = Catalog { schema: SCHEMA, generated, commit, min_client: for_clients(&c.min_client), apps };
    let mut json = serde_json::to_string_pretty(&cat).map_err(|e| format!("couldn't write the catalog: {e}"))?;
    json.push('\n');
    Ok((json, icons))
}

/// What's wrong with \`[catalog]\`, each as one line.
pub fn problems(ws: &Workspace) -> Vec<String> {
    let Some(c) = ws.config.as_ref().and_then(|c| c.catalog.as_ref()) else { return Vec::new() };
    let mut out = Vec::new();
    for p in ws.projects.iter().filter(|p| p.meta.release.channel != Channel::Unreleased) {
        match c.order.iter().filter(|id| **id == p.meta.id).count() {
            0 => out.push(format!("rivet.toml: [catalog] order doesn't list {}, which is released", p.meta.id)),
            1 => {}
            _ => out.push(format!("rivet.toml: [catalog] order lists {} twice", p.meta.id)),
        }
    }
    for id in &c.order {
        match ws.projects.iter().find(|p| &p.meta.id == id) {
            None => out.push(format!("rivet.toml: [catalog] order lists {id}, which isn't an app")),
            Some(p) if p.meta.release.channel == Channel::Unreleased => out.push(format!("rivet.toml: [catalog] order lists {id}, which isn't released")),
            Some(_) => {}
        }
    }
    for p in listed(ws, c) {
        match &p.meta.icon {
            Some(icon) if !p.dir.join("data").join(format!("{icon}-modern.svg")).is_file() => out.push(format!("{}: no Modern icon data/{icon}-modern.svg, which the catalog carries", p.rel)),
            None => out.push(format!("{}: no icon, which the catalog carries", p.rel)),
            _ => {}
        }
    }
    for p in listed(ws, c) {
        // Rivet Manager and rivet-tui update themselves from their own entries: one that needs a
        // newer copy of itself is refused by every copy that could install it.
        if CLIENTS.contains(&p.meta.id.as_str()) && p.meta.release.min_client.contains_key(&p.meta.id) {
            out.push(format!("{}: min-client names {} itself, which could never update to it: set [catalog] min-client in rivet.toml to make older ones update first", p.rel, p.meta.id));
        }
    }
    for (client, v) in &c.min_client {
        if !CLIENTS.contains(&client.as_str()) || !is_version(v) {
            out.push(format!("rivet.toml: [catalog] min-client: {client} = \"{v}\" is one of {} with a version like 0.13.0", CLIENTS.join(", ")));
        }
    }
    if !c.url.starts_with("https://") || !c.url.ends_with("/catalog.json") {
        out.push(format!("rivet.toml: [catalog] url {} is an https address ending in /catalog.json", c.url));
    }
    out
}

/// The time now as UTC, like 2026-12-22T07:00:00Z.
fn now_utc() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let (days, rest) = ((secs / 86400) as i64, secs % 86400);
    // Days since 1970 to a date (Howard Hinnant's civil_from_days).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rest / 3600, rest % 3600 / 60, rest % 60)
}

/// The commit it's made from: the checkout's, else CI's.
fn commit(root: &Path) -> String {
    let git = std::process::Command::new("git").args(["rev-parse", "HEAD"]).current_dir(root).output().ok().filter(|o| o.status.success()).map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());
    git.filter(|s| !s.is_empty()).or_else(|| std::env::var("GITHUB_SHA").ok()).unwrap_or_default()
}

pub fn run(ws: &Workspace, args: &[String]) -> Result<ExitCode> {
    let problems = problems(ws);
    if !problems.is_empty() {
        return Err(problems.join("\n"));
    }
    let builtin = ws.root.join(&section(ws)?.builtin);
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        [] => {
            let (json, _) = build(ws, None)?;
            std::fs::write(&builtin, json).map_err(|e| format!("couldn't write {}: {e}", builtin.display()))?;
            println!("Wrote {}", builtin.display());
            Ok(ExitCode::SUCCESS)
        }
        ["--check"] => {
            let (json, _) = build(ws, None)?;
            let have = std::fs::read_to_string(&builtin).unwrap_or_default();
            if have != json {
                return Err(format!("{} isn't what the apps' metadata says: run rivet-build catalog", builtin.display()));
            }
            println!("Catalog: the built-in copy matches the workspace");
            Ok(ExitCode::SUCCESS)
        }
        ["--publish", dir] => {
            let dir = PathBuf::from(dir);
            std::fs::create_dir_all(&dir).map_err(|e| format!("couldn't make {}: {e}", dir.display()))?;
            let (json, icons) = build(ws, Some((now_utc(), commit(&ws.root))))?;
            for i in &icons {
                std::fs::copy(&i.path, dir.join(&i.name)).map_err(|e| format!("couldn't copy {}: {e}", i.path.display()))?;
            }
            std::fs::write(dir.join("catalog.json"), json).map_err(|e| format!("couldn't write the catalog: {e}"))?;
            println!("Wrote {} and {} icons", dir.join("catalog.json").display(), icons.len());
            Ok(ExitCode::SUCCESS)
        }
        ["-h" | "--help"] => {
            print!("{HELP}");
            Ok(ExitCode::SUCCESS)
        }
        _ => Err("rivet-build catalog [--check | --publish DIR] (rivet-build catalog --help)".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_are_utc() {
        assert!(now_utc().starts_with("20") && now_utc().ends_with('Z') && now_utc().len() == 20);
        assert!(is_version("0.13.0") && !is_version("0.13.x") && !is_version(""));
    }
}
