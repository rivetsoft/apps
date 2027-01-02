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
//! API 3 (docs/extensions-api.md) adds what a program answers while the person works:
//! `complete.ID=APPS|TRIGGERS` (suggestions, opened too by the trigger characters),
//! `hover.ID=APPS`, `codeblock.ID=notes|LANGUAGES` (a code block drawn from a view),
//! `links.ID=notes|Name` and `tags.ID=notes|Name`, and the `choice:A,B` and `number:MIN..MAX`
//! kinds of setting.
//!
//! What a listing in a plugin list or a marketplace shows is here too, every key optional so
//! the files written before it stay valid: `id`, `publisher`, `homepage`, `repository`, `icon`,
//! `screenshot.ID=FILE|Caption`, `categories`, `tags`, and the versions of each app it runs on,
//! `app.ID=>=0.8.0, <2.0.0` (docs/extensions.md, The manifest).
//!
//! Each contribution is `KIND.ID=APPS|…`: the apps it's for by their ids (`notes`, `edit`,
//! `files`, comma-separated), then its own fields. One that names no app, or that can't work as
//! written (a panel with no program to answer it, a template outside the plugin's folder), is
//! left out, and [Manifest::dropped] says why for `rivet-build check` and the plugin's author.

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
    /// One of [Setting::choices] (`choice:compact,roomy`); the first when none is chosen. API 3.
    Choice,
    /// A number, within [Setting::range] when it has one (`number:1..50`). API 3.
    Number,
}

/// A setting the plugin asks for: `setting.KEY=kind|Label|Hint`, as in Rivet Shell. Its program
/// finds it in its environment as `RIVET_SET_KEY`, and in `initialize`. An app older than a kind
/// shows it as text.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Setting {
    pub key: String,
    pub kind: SettingKind,
    pub label: String,
    pub hint: String,
    /// A choice's values, as they're kept and shown.
    pub choices: Vec<String>,
    /// A number's lowest and highest.
    pub range: Option<(f64, f64)>,
}

impl Setting {
    /// What's kept for `value` as typed or picked: a choice it has, a number within its range;
    /// None when it can't be kept (empty means the plugin's own default).
    pub fn accepts(&self, value: &str) -> Option<String> {
        let v = value.trim();
        match self.kind {
            _ if v.is_empty() => Some(String::new()),
            SettingKind::Choice => self.choices.iter().find(|c| c.as_str() == v).cloned(),
            SettingKind::Number => {
                let n: f64 = v.parse().ok().filter(|n: &f64| n.is_finite())?;
                let n = match self.range {
                    Some((lo, hi)) => n.clamp(lo, hi),
                    None => n,
                };
                Some(if n.fract() == 0.0 && n.abs() < 1e15 { format!("{}", n as i64) } else { format!("{n}") })
            }
            _ => Some(value.to_string()),
        }
    }
}

/// Suggestions while typing: `complete.ID=APPS|TRIGGERS` (API 3, needs `read`). The app asks
/// `complete` as a word is typed, and when one of TRIGGERS (characters, such as `:`) is.
#[derive(Clone, Debug, PartialEq)]
pub struct Completer {
    pub id: String,
    pub apps: Vec<String>,
    pub triggers: Vec<char>,
}

/// Words about what's under the pointer: `hover.ID=APPS` (API 3, needs `read`).
#[derive(Clone, Debug, PartialEq)]
pub struct Hoverer {
    pub id: String,
    pub apps: Vec<String>,
}

/// Notes code blocks of these languages drawn from a view: `codeblock.ID=notes|LANGUAGES` (API 3).
#[derive(Clone, Debug, PartialEq)]
pub struct CodeRenderer {
    pub id: String,
    pub apps: Vec<String>,
    /// Fence languages, in small letters (`chart`).
    pub languages: Vec<String>,
}

/// More links (`links.ID=notes|Name`) or tags (`tags.ID=notes|Name`) for each note (API 3, needs
/// `read`).
#[derive(Clone, Debug, PartialEq)]
pub struct Provider {
    pub id: String,
    pub apps: Vec<String>,
    pub name: String,
}

/// A command in the app's Quick Actions: `command.ID=APPS|Title`, or `command.ID=APPS|Title|Keys`
/// with the keys that run it too (`Ctrl+Alt+D`; API 2). Choosing it calls `command`.
#[derive(Clone, Debug, PartialEq)]
pub struct Command {
    pub id: String,
    pub apps: Vec<String>,
    pub title: String,
    /// The keys it asks for, as the menus write them; the app's own keys win over them.
    pub keys: String,
}

/// A status bar item: `status.ID=APPS|Name` (API 2). The plugin's program says what it shows
/// (`status/set`); `Name` is what it's called where the app lists them.
#[derive(Clone, Debug, PartialEq)]
pub struct StatusItem {
    pub id: String,
    pub apps: Vec<String>,
    pub name: String,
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

/// A picture of the plugin at work: `screenshot.ID=FILE|Caption`, a PNG or JPEG in its folder.
#[derive(Clone, Debug, PartialEq)]
pub struct Screenshot {
    pub id: String,
    pub file: PathBuf,
    pub caption: String,
}

/// The versions of one app a plugin runs on: `app.ID=>=MIN, <BELOW`, either end optional.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Compat {
    pub app: String,
    /// The oldest version it runs on (empty: any).
    pub min: String,
    /// The first version it doesn't run on (empty: none).
    pub below: String,
}

impl Compat {
    /// Does it run on this version of the app?
    pub fn allows(&self, version: &str) -> bool {
        (self.min.is_empty() || crate::store::at_most(&self.min, version)) && (self.below.is_empty() || !crate::store::at_most(&self.below, version))
    }
}

/// The categories a plugin can be filed under, for a list or a marketplace to group them by.
pub const CATEGORIES: &[&str] = &["writing", "code", "files", "appearance", "productivity", "integrations", "utilities"];

/// A version as `MAJOR.MINOR.PATCH`, with an optional `-prerelease` and `+build` (semver). One
/// or two numbers, as plugins written before it have (`1.0`), are read with the rest as 0.
pub fn version_ok(v: &str) -> bool {
    let (core, rest) = v.split_once(['-', '+']).map_or((v, ""), |(c, _)| (c, &v[c.len()..]));
    let parts: Vec<&str> = core.split('.').collect();
    let numbers = (1..=3).contains(&parts.len()) && parts.iter().all(|p| !p.is_empty() && p.len() <= 9 && p.chars().all(|c| c.is_ascii_digit()) && (p.len() == 1 || !p.starts_with('0')));
    let label = |s: &str| !s.is_empty() && s.split('.').all(|w| !w.is_empty() && w.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'));
    let tail = match rest.strip_prefix('-') {
        Some(r) => match r.split_once('+') {
            Some((pre, build)) => label(pre) && label(build),
            None => label(r),
        },
        None => rest.strip_prefix('+').is_none_or(label),
    };
    numbers && tail && v.len() <= 40
}

/// `>=0.8.0`, `>=0.8.0, <2.0.0`, `<2.0.0`, a bare version (the oldest), or `*`. None when
/// it isn't a range.
pub fn parse_range(app: &str, v: &str) -> Option<Compat> {
    let mut c = Compat { app: app.to_string(), ..Default::default() };
    for part in v.split(',').map(str::trim) {
        let (slot, ver) = if let Some(x) = part.strip_prefix(">=") {
            (&mut c.min, x.trim())
        } else if let Some(x) = part.strip_prefix('<') {
            (&mut c.below, x.trim())
        } else if part == "*" {
            continue;
        } else {
            (&mut c.min, part)
        };
        if !slot.is_empty() || !version_ok(ver) {
            return None;
        }
        *slot = ver.to_string();
    }
    let ok = c.min.is_empty() || c.below.is_empty() || !crate::store::at_most(&c.below, &c.min);
    ok.then_some(c)
}

/// An address a listing can link to: https.
fn https(v: &str) -> bool {
    v.starts_with("https://") && v.len() > 8 && !v.contains(char::is_whitespace)
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Manifest {
    /// Its folder's name.
    pub id: String,
    /// The id its plugin.conf gives itself (`id=`), when it does: the same as the folder's, and
    /// the same for as long as the plugin is listed.
    pub declared_id: String,
    /// Who publishes it, as an id (`publisher=rivetsoft`); `author` is the name people read.
    pub publisher: String,
    /// Where to read about it, and where its source is (both https).
    pub homepage: String,
    pub repository: String,
    /// A square SVG or PNG in its folder.
    pub icon: Option<PathBuf>,
    pub screenshots: Vec<Screenshot>,
    /// From [CATEGORIES].
    pub categories: Vec<String>,
    /// Words people might search for it by.
    pub tags: Vec<String>,
    /// The versions of each app it runs on (`app.notes=>=0.8.0`); an app not named: any.
    pub compat: Vec<Compat>,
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
    pub statuses: Vec<StatusItem>,
    pub completers: Vec<Completer>,
    pub hovers: Vec<Hoverer>,
    pub codeblocks: Vec<CodeRenderer>,
    pub link_providers: Vec<Provider>,
    pub tag_providers: Vec<Provider>,
    /// What it listens for (`listen=open,change`, API 2): its program is started as soon as the
    /// app has one of these to send, and gets them as `event`s.
    pub listen: Vec<rivet_ext_protocol::EventKind>,
    /// It has `exec=`: Rivet Shell runs it too.
    pub shell: bool,
    /// Lines left out, and why.
    pub dropped: Vec<String>,
}

/// Rivet Shell's permissions (its plugin API 2), which share `permissions=` with the apps': each
/// reads its own names and passes over the other's.
pub const SHELL_PERMISSIONS: &[&str] = &["apps", "launch", "pins", "recent", "user", "power", "keys"];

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
                "version" => {
                    m.version = v.to_string();
                    if !version_ok(v) {
                        m.dropped.push(format!("version: {v} isn't a version like 1.2.0"));
                    }
                }
                "license" => m.license = v.to_string(),
                "id" => {
                    m.declared_id = v.to_string();
                    if v != id {
                        m.dropped.push(format!("id: it says {v}, but it's installed as {id}"));
                    }
                }
                "publisher" if crate::store::valid_id(v) => m.publisher = v.to_string(),
                "publisher" => m.dropped.push("publisher: small letters, digits, - and _, as an id".into()),
                "homepage" | "repository" if !https(v) => m.dropped.push(format!("{k}: it isn't an https address")),
                "homepage" => m.homepage = v.to_string(),
                "repository" => m.repository = v.to_string(),
                "icon" => match inside(dir, v).filter(|_| v.ends_with(".svg") || v.ends_with(".png")) {
                    Some(icon) => m.icon = Some(icon),
                    None => m.dropped.push("icon: it needs an .svg or .png inside the plugin's folder".into()),
                },
                "categories" => {
                    for c in list(v) {
                        if !CATEGORIES.contains(&c.as_str()) {
                            m.dropped.push(format!("categories: {c} isn't one ({})", CATEGORIES.join(", ")));
                        } else if !m.categories.contains(&c) {
                            m.categories.push(c);
                        }
                    }
                }
                "tags" => {
                    for t in list(v) {
                        if t.len() > 24 || !t.chars().all(|c| c.is_alphanumeric() || c == '-') {
                            m.dropped.push(format!("tags: {t} isn't one word of at most 24 letters"));
                        } else if !m.tags.contains(&t) && m.tags.len() < 8 {
                            m.tags.push(t);
                        }
                    }
                }
                "api" => m.api = v.parse().unwrap_or(u32::MAX),
                "program" => m.program = v.split_whitespace().map(String::from).collect(),
                "exec" => m.shell = !v.is_empty(),
                "permissions" => {
                    for p in v.split(',').map(str::trim).filter(|p| !p.is_empty()) {
                        match Permission::parse(p) {
                            Some(p) if !m.permissions.contains(&p) => m.permissions.push(p),
                            Some(_) => {}
                            None if SHELL_PERMISSIONS.contains(&p) => {}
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
                "listen" => {
                    for e in v.split(',').map(str::trim).filter(|e| !e.is_empty()) {
                        match rivet_ext_protocol::EventKind::parse(e) {
                            Some(k) if !m.listen.contains(&k) => m.listen.push(k),
                            Some(_) => {}
                            None => m.dropped.push(format!("listen: {e} isn't an event (open, save, change, focus, folder, close)")),
                        }
                    }
                }
                k => later.push((k.to_string(), v.to_string())),
            }
        }
        if !m.listen.is_empty() && (m.api < 2 || m.program.is_empty()) {
            m.dropped.push("listen: it needs api=2 and a program= to send events to".into());
            m.listen.clear();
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
        if kind == "app" {
            match parse_range(id, v).filter(|_| crate::store::valid_id(id)) {
                Some(c) if !self.compat.iter().any(|o| o.app == c.app) => self.compat.push(c),
                Some(_) => self.dropped.push(format!("{k}: the app is named twice")),
                None => self.dropped.push(format!("{k}: it isn't a range like >=0.8.0, <2.0.0")),
            }
            return;
        }
        if kind == "screenshot" {
            let mut parts = v.splitn(2, '|').map(str::trim);
            let file = parts.next().unwrap_or("");
            match inside(&self.dir, file).filter(|_| ok_id && [".png", ".jpg", ".jpeg"].iter().any(|e| file.to_lowercase().ends_with(e))) {
                Some(file) => self.screenshots.push(Screenshot { id: id.to_string(), file, caption: parts.next().unwrap_or("").to_string() }),
                None => self.dropped.push(format!("{k}: it needs a .png or .jpg inside the plugin's folder")),
            }
            return;
        }
        if kind == "setting" {
            if ok_id {
                let mut parts = v.splitn(3, '|').map(str::trim);
                let spec = parts.next().unwrap_or("");
                let (name, args) = spec.split_once(':').map_or((spec, ""), |(n, a)| (n.trim(), a.trim()));
                let (mut choices, mut range) = (Vec::new(), None);
                let kind = match name {
                    "folder" => SettingKind::Folder,
                    "toggle" => SettingKind::Toggle,
                    "choice" | "number" if self.api < 3 => {
                        self.dropped.push(format!("{k}: a {name} setting needs api=3, so it's shown as text"));
                        SettingKind::Text
                    }
                    "choice" => {
                        choices = args.split(',').map(str::trim).filter(|c| !c.is_empty()).map(String::from).collect();
                        choices.dedup();
                        if choices.len() < 2 {
                            self.dropped.push(format!("{k}: a choice needs two values or more, like choice:compact,roomy"));
                            return;
                        }
                        SettingKind::Choice
                    }
                    "number" => {
                        if !args.is_empty() {
                            let r = args.split_once("..").and_then(|(a, b)| Some((a.trim().parse::<f64>().ok()?, b.trim().parse::<f64>().ok()?))).filter(|(a, b)| a.is_finite() && b.is_finite() && a <= b);
                            if r.is_none() {
                                self.dropped.push(format!("{k}: its range isn't one like number:1..50"));
                                return;
                            }
                            range = r;
                        }
                        SettingKind::Number
                    }
                    _ => SettingKind::Text,
                };
                let label = parts.next().filter(|l| !l.is_empty()).unwrap_or(id).to_string();
                self.settings.push(Setting { key: id.to_string(), kind, label, hint: parts.next().unwrap_or("").to_string(), choices, range });
            }
            return;
        }
        if !matches!(kind, "command" | "panel" | "template" | "formatter" | "action" | "cursor" | "status" | "complete" | "hover" | "codeblock" | "links" | "tags") {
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
        let read = self.can(Permission::Read);
        match kind {
            "complete" | "hover" | "codeblock" | "links" | "tags" if self.api < 3 => drop(self, "it needs api=3"),
            "complete" | "hover" | "codeblock" | "links" | "tags" if !program => drop(self, "there's no program= to answer it"),
            "complete" | "hover" | "links" | "tags" if !read => drop(self, "it needs permissions=read"),
            "complete" => {
                let triggers: Vec<char> = a.chars().filter(|c| !c.is_whitespace() && *c != ',' && !c.is_alphanumeric()).collect();
                self.completers.push(Completer { id, apps, triggers })
            }
            "hover" => self.hovers.push(Hoverer { id, apps }),
            "codeblock" if list(&a).is_empty() => drop(self, "it names no language"),
            "codeblock" => self.codeblocks.push(CodeRenderer { id, apps, languages: list(&a) }),
            "links" => self.link_providers.push(Provider { name: if a.is_empty() { id.clone() } else { a }, id, apps }),
            "tags" => self.tag_providers.push(Provider { name: if a.is_empty() { id.clone() } else { a }, id, apps }),
            "command" | "panel" | "status" if !program => drop(self, "there's no program= to answer it"),
            "command" | "panel" | "status" if a.is_empty() => drop(self, "it has no title"),
            "status" if self.api < 2 => drop(self, "a status item needs api=2"),
            "status" => self.statuses.push(StatusItem { id, apps, name: a }),
            "command" if !b.is_empty() && self.api < 2 => drop(self, "keys for a command need api=2"),
            "command" if !b.is_empty() && !keys_ok(&b) => drop(self, "its keys aren't ones like Ctrl+Alt+D"),
            "command" => self.commands.push(Command { id, apps, title: a, keys: b }),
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

    /// Does it run on this version of this app, by its `app.ID=` range? An app it doesn't name: yes.
    pub fn runs_on(&self, app: &str, version: &str) -> bool {
        self.compat.iter().find(|c| c.app == app).is_none_or(|c| c.allows(version))
    }

    pub fn can(&self, p: Permission) -> bool {
        self.permissions.contains(&p)
    }

    /// True when it adds something to this app.
    pub fn for_app(&self, app: &str) -> bool {
        let has = |apps: &Vec<String>| apps.iter().any(|a| a == app);
        self.commands.iter().any(|c| has(&c.apps))
            || self.panels.iter().any(|c| has(&c.apps))
            || self.templates.iter().any(|c| has(&c.apps))
            || self.formatters.iter().any(|c| has(&c.apps))
            || self.actions.iter().any(|c| has(&c.apps))
            || self.cursors.iter().any(|c| has(&c.apps))
            || self.statuses.iter().any(|c| has(&c.apps))
            || self.answers(app)
    }

    /// True when its program answers questions the app asks while the person works (API 3):
    /// suggestions, hovers, code blocks, links or tags.
    pub fn answers(&self, app: &str) -> bool {
        let has = |apps: &Vec<String>| apps.iter().any(|a| a == app);
        self.completers.iter().any(|c| has(&c.apps)) || self.hovers.iter().any(|c| has(&c.apps)) || self.codeblocks.iter().any(|c| has(&c.apps)) || self.link_providers.iter().any(|c| has(&c.apps)) || self.tag_providers.iter().any(|c| has(&c.apps))
    }

    /// True when its program listens for this event in this app.
    pub fn listens(&self, app: &str, kind: rivet_ext_protocol::EventKind) -> bool {
        self.listen.contains(&kind) && self.for_app(app)
    }

    /// True when it runs a program of its own, or a filter, in this app.
    pub fn runs(&self, app: &str) -> bool {
        let has = |apps: &Vec<String>| apps.iter().any(|a| a == app);
        (!self.program.is_empty() && (self.commands.iter().any(|c| has(&c.apps)) || self.panels.iter().any(|c| has(&c.apps)) || self.actions.iter().any(|c| has(&c.apps)) || self.statuses.iter().any(|c| has(&c.apps)) || self.answers(app))) || self.formatters.iter().any(|f| has(&f.apps))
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

/// Keys as the menus write them: modifiers (`Ctrl`, `Alt`, `Shift`) and one key, joined with `+`.
/// Super is the desktop's. The app reads them in full (rivet_look::keys); this only keeps out
/// what can't be keys.
fn keys_ok(k: &str) -> bool {
    let parts: Vec<&str> = k.split('+').map(str::trim).collect();
    let (key, mods) = parts.split_last().unwrap_or((&"", &[]));
    !key.is_empty() && key.chars().all(|c| c.is_ascii_alphanumeric()) && mods.iter().all(|m| matches!(m.to_ascii_lowercase().as_str(), "ctrl" | "alt" | "shift")) && !mods.is_empty()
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
    fn what_api_three_adds() {
        let conf = "api=3\nprogram=./p\npermissions=read\ncomplete.emoji=edit,notes|:\nhover.emoji=edit\ncodeblock.chart=notes|Chart, bars\nlinks.mentions=notes|Mentions\ntags.people=notes\nsetting.style=choice:emoji, code|Insert|What goes in\nsetting.most=number:1..50|Most bars\nsetting.any=number|Any\nsetting.bad=choice:one|Bad\nsetting.far=number:9..1|Far";
        let m = Manifest::parse("x", Path::new("/p/x"), conf);
        assert_eq!(m.completers, [Completer { id: "emoji".into(), apps: vec!["edit".into(), "notes".into()], triggers: vec![':'] }]);
        assert_eq!(m.hovers.len(), 1);
        assert_eq!(m.codeblocks[0].languages, ["chart", "bars"]);
        assert_eq!((m.link_providers[0].name.as_str(), m.tag_providers[0].name.as_str()), ("Mentions", "people"));
        assert!(m.for_app("notes") && m.runs("notes") && m.answers("edit") && !m.answers("files"));
        assert_eq!(m.settings.iter().map(|s| s.kind).collect::<Vec<_>>(), [SettingKind::Choice, SettingKind::Number, SettingKind::Number]);
        assert_eq!(m.settings[0].choices, ["emoji", "code"]);
        assert_eq!(m.settings[1].range, Some((1.0, 50.0)));
        assert_eq!(m.dropped.len(), 2, "{:?}", m.dropped);
        let s = &m.settings[1];
        assert_eq!((s.accepts("12").as_deref(), s.accepts("99").as_deref(), s.accepts("3.5").as_deref(), s.accepts("x"), s.accepts("").as_deref()), (Some("12"), Some("50"), Some("3.5"), None, Some("")));
        assert_eq!((m.settings[0].accepts("code").as_deref(), m.settings[0].accepts("both")), (Some("code"), None));
    }

    #[test]
    fn api_three_needs_its_version_and_read() {
        let m = Manifest::parse("x", Path::new("/p/x"), "api=2\nprogram=./p\npermissions=read\ncomplete.a=edit|:\nsetting.n=number:1..2|N");
        assert!(m.completers.is_empty());
        assert_eq!(m.settings[0].kind, SettingKind::Text);
        let m = Manifest::parse("x", Path::new("/p/x"), "api=3\nprogram=./p\ncomplete.a=edit\nhover.b=edit\nlinks.c=notes\ncodeblock.d=notes|chart\ncodeblock.e=notes|");
        assert!(m.completers.is_empty() && m.hovers.is_empty() && m.link_providers.is_empty());
        assert_eq!(m.codeblocks.len(), 1, "a renderer is sent only its blocks, so it needs no read");
        assert_eq!(m.dropped.len(), 4, "{:?}", m.dropped);
    }

    #[test]
    fn newer_api_is_named() {
        let m = Manifest::parse("x", Path::new("/p/x"), "api=9");
        assert_eq!(m.needs().as_deref(), Some("a newer version of this app"));
    }

    #[test]
    fn what_a_listing_shows() {
        let conf = "id=stats
publisher=rivetsoft
version=1.2.0-beta.1+b7
homepage=https://example.org/stats
repository=http://example.org/stats.git
icon=icon.svg
screenshot.peek=shots/peek.png|The panel in Peek
screenshot.out=../x.png|Outside
categories=writing, Writing, games
tags=readability,word count,stats
app.notes=>=0.8.0, <2.0.0
app.edit=0.9
app.files=<1.0.0, <2.0.0
app.mail=>=2.0.0, <1.0.0
";
        let m = Manifest::parse("stats", Path::new("/p/stats"), conf);
        assert_eq!((m.declared_id.as_str(), m.publisher.as_str(), m.homepage.as_str(), m.repository.as_str()), ("stats", "rivetsoft", "https://example.org/stats", ""));
        assert_eq!(m.icon.as_deref(), Some(Path::new("/p/stats/icon.svg")));
        assert_eq!(m.screenshots, [Screenshot { id: "peek".into(), file: "/p/stats/shots/peek.png".into(), caption: "The panel in Peek".into() }]);
        assert_eq!((m.categories.clone(), m.tags.clone()), (vec!["writing".to_string()], vec!["readability".to_string(), "stats".to_string()]));
        assert_eq!(m.compat, [Compat { app: "notes".into(), min: "0.8.0".into(), below: "2.0.0".into() }, Compat { app: "edit".into(), min: "0.9".into(), below: String::new() }]);
        assert!(m.runs_on("notes", "0.8.0") && m.runs_on("notes", "1.9.9") && !m.runs_on("notes", "0.7.9") && !m.runs_on("notes", "2.0.0"));
        assert!(m.runs_on("edit", "0.10.0") && !m.runs_on("edit", "0.8.5") && m.runs_on("shell", "0.1.0"));
        // repository, a screenshot outside, a category, a tag of two words, two ranges.
        assert_eq!(m.dropped.len(), 6, "{:?}", m.dropped);
        // A plugin that gives itself another id than its folder's says so.
        assert_eq!(Manifest::parse("other", Path::new("/p/other"), "id=stats").dropped.len(), 1);
    }

    #[test]
    fn versions_and_ranges() {
        for v in ["1", "1.0", "1.2.3", "0.1.1", "1.0.0-alpha.1", "1.0.0+20261224", "1.0.0-rc.1+b2"] {
            assert!(version_ok(v), "{v}");
        }
        for v in ["", "v1.0", "1.0.0.0", "01.2", "1..2", "1.0-", "1.0+", "1.0.0-al pha", "soon"] {
            assert!(!version_ok(v), "{v}");
        }
        assert_eq!(parse_range("x", "*").map(|c| (c.min, c.below)), Some((String::new(), String::new())));
        assert_eq!(parse_range("x", "<2").map(|c| (c.min, c.below)), Some((String::new(), "2".into())));
        assert!(parse_range("x", ">=1.0.0, >=1.1.0").is_none() && parse_range("x", "~1.0").is_none() && parse_range("x", ">=2, <2").is_none());
    }

    #[test]
    fn plugins_written_before_it_stay_valid() {
        for conf in [include_str!("../../../apps/rivet-notes/data/plugins/readability/plugin.conf"), include_str!("../../../apps/rivet-edit/data/plugins/formatters/plugin.conf"), include_str!("../../../apps/rivet-files/data/plugins/checksums/plugin.conf")] {
            let m = Manifest::parse("x", Path::new("/p/x"), conf);
            assert!(m.dropped.is_empty(), "{:?}", m.dropped);
            assert!(m.declared_id.is_empty() && m.compat.is_empty());
        }
    }

    #[test]
    fn api_two_adds_keys_status_items_and_events() {
        let conf = "api=2\nprogram=./p\nlisten=open, change,teleport\ncommand.date=notes|Insert Date|Ctrl+Alt+D\ncommand.bad=notes|Bad|Super+D\nstatus.words=notes|Word count\nstatus.empty=notes|";
        let m = Manifest::parse("x", Path::new("/p/x"), conf);
        assert_eq!(m.commands, [Command { id: "date".into(), apps: vec!["notes".into()], title: "Insert Date".into(), keys: "Ctrl+Alt+D".into() }]);
        assert_eq!(m.statuses, [StatusItem { id: "words".into(), apps: vec!["notes".into()], name: "Word count".into() }]);
        assert_eq!(m.listen, [rivet_ext_protocol::EventKind::Open, rivet_ext_protocol::EventKind::Change]);
        assert!(m.listens("notes", rivet_ext_protocol::EventKind::Change) && !m.listens("edit", rivet_ext_protocol::EventKind::Change));
        assert_eq!(m.dropped.len(), 3, "{:?}", m.dropped);
        // API 1 has none of them, and says so.
        let old = Manifest::parse("x", Path::new("/p/x"), &conf.replace("api=2", "api=1"));
        assert!(old.statuses.is_empty() && old.listen.is_empty() && old.commands.is_empty());
    }

    #[test]
    fn ids() {
        assert!(valid_id("word-count_2"));
        assert!(!valid_id("Word") && !valid_id("../x") && !valid_id(""));
    }
}
