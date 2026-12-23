//! A plugin's `plugin.conf`: `key=value` lines, as Rivet Shell's plugins have them, so a Shell
//! plugin's file is a manifest already and a plugin for the apps can be one for the shell too.
//! The apps read the keys below; the shell's own (`exec`, `mode`, `interval`, `events`,
//! `keyword`) are left to it, and keys neither knows are skipped, so an older app or shell still
//! loads a newer file.
//!
//! ```ini
//! name=Writing Stats
//! description=Reading time and sentence lengths for the open note
//! author=Rivetsoft
//! version=1.0
//! license=MIT
//! api=1
//! program=./stats.py
//! permissions=read
//! panel.stats=notes|Writing stats
//! command.copy-stats=notes|Copy Writing Stats
//! template.meeting=notes|Meeting|templates/meeting.md
//! formatter.rustfmt=edit|rust|rustfmt --emit stdout
//! action.resize=files|Make Smaller Copies|png,jpg,jpeg
//! cursor.bubbly=softcore|Bubbly|cursors
//! ```
//!
//! Each contribution is `KIND.ID=APPS|…`: the apps it's for by their ids (`notes`, `edit`,
//! `files`, comma-separated), then its own fields. One that names no app, or that can't work as
//! written (a panel with no program to answer it, a template outside the plugin's folder), is
//! left out, and [Manifest::dropped] says why for `rivet check` and the plugin's author.

use std::path::{Component, Path, PathBuf};

/// What a plugin may see and do beyond showing what it adds: what the app gives it and takes
/// from it, and what its program's sandbox lets it reach (docs/extensions.md, Permissions).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Permission {
    /// The open note's or file's text is sent with each call (else only its path).
    Read,
    /// What it answers may change the open note or file.
    Write,
    /// It reaches the network. Without it, its sandbox has none (bubblewrap; TCP only under Landlock).
    Network,
}

impl Permission {
    pub fn parse(s: &str) -> Option<Permission> {
        match s.trim() {
            "read" => Some(Permission::Read),
            "write" => Some(Permission::Write),
            "network" => Some(Permission::Network),
            _ => None,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Permission::Read => "read",
            Permission::Write => "write",
            Permission::Network => "network",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SettingKind {
    #[default]
    Text,
    Folder,
    Toggle,
}

/// A setting the plugin asks for: `setting.KEY=kind|Label|Hint`, as in Rivet Shell. Its program
/// finds it in its environment as `RIVET_SET_KEY`.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Setting {
    pub key: String,
    pub kind: SettingKind,
    pub label: String,
    pub hint: String,
}

/// A command in the app's Quick Actions: `command.ID=APPS|Title`. Choosing it calls `command`.
#[derive(Clone, Debug, PartialEq)]
pub struct Command {
    pub id: String,
    pub apps: Vec<String>,
    pub title: String,
}

/// A panel the app shows rows in: `panel.ID=APPS|Title`. The app calls `panel` for its rows.
#[derive(Clone, Debug, PartialEq)]
pub struct Panel {
    pub id: String,
    pub apps: Vec<String>,
    pub title: String,
}

/// A Notes template: `template.ID=APPS|Name|FILE`, a Markdown file in the plugin's folder.
#[derive(Clone, Debug, PartialEq)]
pub struct Template {
    pub id: String,
    pub apps: Vec<String>,
    pub name: String,
    pub file: PathBuf,
}

/// A cursor theme: `cursor.ID=softcore|Name|FOLDER`, a folder in the plugin's folder holding
/// one SVG per cursor and a `cursors.conf` (rivet-cursor's `folder`). It runs nothing.
#[derive(Clone, Debug, PartialEq)]
pub struct Cursor {
    pub id: String,
    pub apps: Vec<String>,
    pub name: String,
    pub dir: PathBuf,
}

/// An Edit formatter: `formatter.ID=APPS|LANGUAGES|FILTER`. With a filter, that program gets
/// the text on its standard input and prints it formatted (`{file}` in it is the file's path);
/// without one, the plugin's program answers `format`.
#[derive(Clone, Debug, PartialEq)]
pub struct Formatter {
    pub id: String,
    pub apps: Vec<String>,
    /// Language ids, as Edit names them (`rust`, `python`, `markdown`).
    pub languages: Vec<String>,
    pub filter: Vec<String>,
}

/// A Files action on chosen files: `action.ID=APPS|Title|TYPES`. TYPES are file name
/// extensions, `*` for any file, or `folder`. Choosing it calls `action` with the paths.
#[derive(Clone, Debug, PartialEq)]
pub struct Action {
    pub id: String,
    pub apps: Vec<String>,
    pub title: String,
    pub types: Vec<String>,
}

impl Action {
    /// True when it's offered for this path.
    pub fn fits(&self, path: &Path) -> bool {
        let ext = path.extension().and_then(|e| e.to_str()).map(str::to_lowercase);
        let dir = path.is_dir();
        self.types.iter().any(|t| if dir { t == "folder" } else { t == "*" || ext.as_deref() == Some(t.as_str()) })
    }
}

/// The program a plugin needs (an app's, usually): `requires=program|Name`.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Requires {
    pub program: String,
    pub name: String,
}

impl Requires {
    /// Is its program here: beside this app's own, or on the PATH?
    pub fn here(&self) -> bool {
        program_here(&self.program)
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Manifest {
    /// Its folder's name.
    pub id: String,
    pub dir: PathBuf,
    pub name: String,
    pub description: String,
    pub author: String,
    pub version: String,
    pub license: String,
    /// The plugin API it was written for (`api=`, 1 when left out).
    pub api: u32,
    /// The apps' program, from its folder or on the PATH, with its arguments: `program=`.
    /// Rivet Shell's is `exec=`, which speaks the shell's own JSON lines.
    pub program: Vec<String>,
    pub permissions: Vec<Permission>,
    pub requires: Option<Requires>,
    pub settings: Vec<Setting>,
    pub commands: Vec<Command>,
    pub panels: Vec<Panel>,
    pub templates: Vec<Template>,
    pub formatters: Vec<Formatter>,
    pub actions: Vec<Action>,
    pub cursors: Vec<Cursor>,
    /// It has `exec=`: Rivet Shell runs it too.
    pub shell: bool,
    /// Lines left out, and why.
    pub dropped: Vec<String>,
}

/// A plugin's id, as its folder is named: small letters, digits, `-` and `_`.
pub fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

fn list(v: &str) -> Vec<String> {
    v.split(',').map(|x| x.trim().to_lowercase()).filter(|x| !x.is_empty()).collect()
}

/// A path inside the plugin's folder, never above it.
fn inside(dir: &Path, rel: &str) -> Option<PathBuf> {
    let p = Path::new(rel.trim());
    (!rel.trim().is_empty() && p.components().all(|c| matches!(c, Component::Normal(_) | Component::CurDir))).then(|| dir.join(p))
}

impl Manifest {
    /// Reads a `plugin.conf`. A line is a comment only when it starts with `#`.
    pub fn parse(id: &str, dir: &Path, text: &str) -> Manifest {
        let mut m = Manifest { id: id.to_string(), dir: dir.to_path_buf(), name: id.to_string(), api: 1, ..Default::default() };
        let mut later = Vec::new();
        for line in text.lines() {
            let line = line.trim();
            if line.starts_with('#') {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else { continue };
            let (k, v) = (k.trim(), v.trim());
            match k {
                "name" => m.name = v.to_string(),
                "description" => m.description = v.to_string(),
                "author" => m.author = v.to_string(),
                "version" => m.version = v.to_string(),
                "license" => m.license = v.to_string(),
                "api" => m.api = v.parse().unwrap_or(u32::MAX),
                "program" => m.program = v.split_whitespace().map(String::from).collect(),
                "exec" => m.shell = !v.is_empty(),
                "permissions" => {
                    for p in v.split(',').map(str::trim).filter(|p| !p.is_empty()) {
                        match Permission::parse(p) {
                            Some(p) if !m.permissions.contains(&p) => m.permissions.push(p),
                            Some(_) => {}
                            None => m.dropped.push(format!("permissions: {p} isn't a permission")),
                        }
                    }
                }
                "requires" => {
                    let (program, name) = v.split_once('|').unwrap_or((v, ""));
                    let program = program.trim();
                    if !program.is_empty() && !program.contains(['/', ' ']) {
                        let name = Some(name.trim()).filter(|n| !n.is_empty()).unwrap_or(program);
                        m.requires = Some(Requires { program: program.to_string(), name: name.to_string() });
                    }
                }
                k => later.push((k.to_string(), v.to_string())),
            }
        }
        // Contributions after the plain keys, so `program=` and `permissions=` may come anywhere.
        for (k, v) in later {
            m.contribution(&k, &v);
        }
        m
    }

    fn contribution(&mut self, k: &str, v: &str) {
        let Some((kind, id)) = k.split_once('.') else { return };
        let ok_id = !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
        if kind == "setting" {
            if ok_id {
                let mut parts = v.splitn(3, '|').map(str::trim);
                let kind = match parts.next().unwrap_or("") {
                    "folder" => SettingKind::Folder,
                    "toggle" => SettingKind::Toggle,
                    _ => SettingKind::Text,
                };
                let label = parts.next().filter(|l| !l.is_empty()).unwrap_or(id).to_string();
                self.settings.push(Setting { key: id.to_string(), kind, label, hint: parts.next().unwrap_or("").to_string() });
            }
            return;
        }
        if !matches!(kind, "command" | "panel" | "template" | "formatter" | "action" | "cursor") {
            return;
        }
        let drop = |m: &mut Manifest, why: &str| m.dropped.push(format!("{k}: {why}"));
        if !ok_id {
            return drop(self, "its id may hold only letters, digits, - and _");
        }
        let mut parts = v.splitn(3, '|').map(str::trim);
        let apps = list(parts.next().unwrap_or(""));
        let (a, b) = (parts.next().unwrap_or("").to_string(), parts.next().unwrap_or("").to_string());
        if apps.is_empty() {
            return drop(self, "it names no app");
        }
        let id = id.to_string();
        let program = !self.program.is_empty();
        match kind {
            "command" | "panel" if !program => drop(self, "there's no program= to answer it"),
            "command" | "panel" if a.is_empty() => drop(self, "it has no title"),
            "command" => self.commands.push(Command { id, apps, title: a }),
            "panel" => self.panels.push(Panel { id, apps, title: a }),
            "template" => match inside(&self.dir, &b) {
                Some(file) if !a.is_empty() => self.templates.push(Template { id, apps, name: a, file }),
                _ => drop(self, "it needs a name and a file inside the plugin's folder"),
            },
            "cursor" => match inside(&self.dir, &b) {
                Some(dir) if !a.is_empty() => self.cursors.push(Cursor { id, apps, name: a, dir }),
                _ => drop(self, "it needs a name and a folder inside the plugin's folder"),
            },
            "formatter" => {
                let filter: Vec<String> = b.split_whitespace().map(String::from).collect();
                if list(&a).is_empty() {
                    drop(self, "it names no language")
                } else if filter.is_empty() && !program {
                    drop(self, "it has no filter and there's no program= to answer it")
                } else if !(self.can(Permission::Read) && self.can(Permission::Write)) {
                    drop(self, "a formatter needs permissions=read,write")
                } else {
                    self.formatters.push(Formatter { id, apps, languages: list(&a), filter })
                }
            }
            _ if !program => drop(self, "there's no program= to answer it"),
            _ if a.is_empty() || list(&b).is_empty() => drop(self, "it needs a title and file types"),
            _ => self.actions.push(Action { id, apps, title: a, types: list(&b) }),
        }
    }

    pub fn can(&self, p: Permission) -> bool {
        self.permissions.contains(&p)
    }

    /// True when it adds something to this app.
    pub fn for_app(&self, app: &str) -> bool {
        let has = |apps: &Vec<String>| apps.iter().any(|a| a == app);
        self.commands.iter().any(|c| has(&c.apps)) || self.panels.iter().any(|c| has(&c.apps)) || self.templates.iter().any(|c| has(&c.apps)) || self.formatters.iter().any(|c| has(&c.apps)) || self.actions.iter().any(|c| has(&c.apps)) || self.cursors.iter().any(|c| has(&c.apps))
    }

    /// True when it runs a program of its own, or a filter, in this app.
    pub fn runs(&self, app: &str) -> bool {
        let has = |apps: &Vec<String>| apps.iter().any(|a| a == app);
        (!self.program.is_empty() && (self.commands.iter().any(|c| has(&c.apps)) || self.panels.iter().any(|c| has(&c.apps)) || self.actions.iter().any(|c| has(&c.apps)))) || self.formatters.iter().any(|f| has(&f.apps))
    }

    /// What it needs that isn't here, for a person: a newer app, or a program.
    pub fn needs(&self) -> Option<String> {
        if self.api > crate::API {
            return Some(rivet_i18n::t!("newer-app").into());
        }
        if let Some(r) = self.requires.as_ref().filter(|r| !program_here(&r.program)) {
            return Some(r.name.clone());
        }
        let prog = self.program.first()?;
        (!(self.dir.join(prog).is_file() || program_here(prog))).then(|| prog.clone())
    }
}

/// A program beside this app's own (another Rivet app's), or on the PATH.
pub fn program_here(prog: &str) -> bool {
    which(prog).is_some()
}

/// Where a program is: beside this app's own, on the PATH, or in the per-user folders a
/// desktop's launcher may leave off the PATH (`~/.cargo/bin`, where rustfmt is, and the like).
pub fn which(prog: &str) -> Option<PathBuf> {
    use std::os::unix::fs::PermissionsExt;
    if prog.is_empty() || prog.contains('/') {
        return None;
    }
    let runs = |p: &Path| std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0);
    let mut dirs: Vec<PathBuf> = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)).into_iter().collect();
    dirs.extend(std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect::<Vec<_>>()).unwrap_or_default());
    let home = rivet_xdg::places::home();
    dirs.extend([".cargo/bin", ".local/bin", "go/bin", ".npm-global/bin", ".bun/bin", ".deno/bin"].map(|d| home.join(d)));
    dirs.into_iter().map(|d| d.join(prog)).find(|p| runs(p))
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONF: &str = "name=Stats
# a comment = not a key
description=Numbers for the open note
api=1
panel.stats=notes|Writing stats
program=./stats.py --rpc
permissions=read, write,teleport
command.copy=notes,edit|Copy Stats
template.meeting=notes|Meeting|templates/meeting.md
template.escape=notes|Escape|../../.bashrc
formatter.rustfmt=edit|rust|rustfmt --emit stdout
formatter.own=edit|markdown, text|
action.small=files|Make Smaller Copies|PNG,jpg
panel.nobody=|Nobody's
setting.vault=folder|Vault|The folder of notes
exec=./shell.sh
mode=stream
";

    #[test]
    fn reads_every_kind() {
        let m = Manifest::parse("stats", Path::new("/p/stats"), CONF);
        assert_eq!(m.name, "Stats");
        assert_eq!(m.program, ["./stats.py", "--rpc"]);
        assert_eq!(m.permissions, [Permission::Read, Permission::Write]);
        assert_eq!(m.panels, [Panel { id: "stats".into(), apps: vec!["notes".into()], title: "Writing stats".into() }]);
        assert_eq!(m.commands[0].apps, ["notes", "edit"]);
        assert_eq!(m.templates.len(), 1);
        assert_eq!(m.templates[0].file, Path::new("/p/stats/templates/meeting.md"));
        assert_eq!(m.formatters[0].filter, ["rustfmt", "--emit", "stdout"]);
        assert_eq!(m.formatters[1].languages, ["markdown", "text"]);
        assert!(m.formatters[1].filter.is_empty());
        assert_eq!(m.actions[0].types, ["png", "jpg"]);
        assert_eq!(m.settings[0].kind, SettingKind::Folder);
        assert!(m.shell);
        assert!(m.for_app("notes") && m.for_app("edit") && m.for_app("files") && !m.for_app("mail"));
        assert_eq!(m.dropped.len(), 3, "{:?}", m.dropped);
    }

    #[test]
    fn needs_a_program_for_what_it_answers() {
        let m = Manifest::parse("x", Path::new("/p/x"), "panel.a=notes|A\ncommand.b=notes|B\nformatter.c=edit|rust|\naction.d=files|D|*\ntemplate.e=notes|E|e.md");
        assert!(m.panels.is_empty() && m.commands.is_empty() && m.formatters.is_empty() && m.actions.is_empty());
        assert_eq!(m.templates.len(), 1);
        assert!(!m.runs("notes"));
    }

    #[test]
    fn a_cursor_theme_is_a_folder_and_runs_nothing() {
        let m = Manifest::parse("x", Path::new("/p/x"), "cursor.bubbly=softcore|Bubbly|cursors\ncursor.out=softcore|Out|../themes\ncursor.nameless=softcore||cursors");
        assert_eq!(m.cursors, [Cursor { id: "bubbly".into(), apps: vec!["softcore".into()], name: "Bubbly".into(), dir: "/p/x/cursors".into() }]);
        assert_eq!(m.dropped.len(), 2, "{:?}", m.dropped);
        assert!(m.for_app("softcore") && !m.runs("softcore"));
    }

    #[test]
    fn formatter_needs_read_and_write() {
        let m = Manifest::parse("x", Path::new("/p/x"), "formatter.a=edit|rust|rustfmt");
        assert!(m.formatters.is_empty());
        let m = Manifest::parse("x", Path::new("/p/x"), "formatter.a=edit|rust|rustfmt\npermissions=read,write");
        assert_eq!(m.formatters.len(), 1);
        assert!(m.runs("edit") && !m.runs("notes"));
    }

    #[test]
    fn a_shell_plugin_is_a_manifest_with_nothing_for_the_apps() {
        let disk = include_str!("../../../apps/rivet-shell/data/plugins/disk/plugin.conf");
        let m = Manifest::parse("disk", Path::new("/p/disk"), disk);
        assert!(m.shell);
        assert!(!m.for_app("notes"));
        assert!(m.dropped.is_empty());
    }

    #[test]
    fn newer_api_is_named() {
        let m = Manifest::parse("x", Path::new("/p/x"), "api=9");
        assert_eq!(m.needs().as_deref(), Some("a newer version of this app"));
    }

    #[test]
    fn ids() {
        assert!(valid_id("word-count_2"));
        assert!(!valid_id("Word") && !valid_id("../x") && !valid_id(""));
    }
}
