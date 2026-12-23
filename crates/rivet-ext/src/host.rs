//! An app's side: the plugins with something for it, which are on, and its calls to them.

use rivet_i18n::t;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use serde_json::{Map, Value, json};

use crate::manifest::{Action, Command, Formatter, Manifest, Panel, Permission, Template};
use crate::places::{self, Included};
use crate::rpc::{Process, Starts, Ticket};
use crate::sandbox::{self, Grant, Kind};
use crate::state::{self, State};
use crate::store::Store;

/// How long each kind of call may take.
const PANEL: Duration = Duration::from_secs(5);
const COMMAND: Duration = Duration::from_secs(30);
const FORMAT: Duration = Duration::from_secs(10);
const ACTION: Duration = Duration::from_secs(60);

/// A plugin with something for this app.
#[derive(Clone, Debug)]
pub struct Plugin {
    pub manifest: Manifest,
    pub on: bool,
    /// What it needs that isn't here (a program, a newer app); it isn't run until it is.
    pub needs: Option<String>,
    /// Why the list took this version back, when it did: it isn't run, whatever its switch says.
    pub revoked: Option<String>,
    /// It runs a program and there's no sandbox here: it runs only once the person allows it
    /// ([Host::allow_unsandboxed]).
    pub no_sandbox: bool,
}

/// Where a call is made from: the open note or file, and what's chosen in it. The text goes to
/// plugins with `permissions=read` only.
#[derive(Clone, Debug, Default)]
pub struct Context {
    pub file: Option<PathBuf>,
    /// The vault (Notes) or the open folder (Edit).
    pub folder: Option<PathBuf>,
    pub text: Option<String>,
    /// The selection, in characters from the start of the text.
    pub selection: Option<(usize, usize)>,
    /// Edit's language id for the file.
    pub language: Option<String>,
}

impl Context {
    fn json(&self, m: &Manifest) -> Value {
        let mut o = Map::new();
        let path = |p: &Option<PathBuf>| p.as_ref().map(|p| Value::from(p.to_string_lossy().into_owned()));
        if let Some(f) = path(&self.file) {
            o.insert("file".into(), f);
        }
        if let Some(f) = path(&self.folder) {
            o.insert("folder".into(), f);
        }
        if let Some(l) = &self.language {
            o.insert("language".into(), l.clone().into());
        }
        if m.can(Permission::Read) {
            if let Some(t) = &self.text {
                o.insert("text".into(), t.clone().into());
            }
            if let Some((a, b)) = self.selection {
                o.insert("selection".into(), json!([a, b]));
            }
        }
        Value::Object(o)
    }

    /// What a plugin's sandbox lets it reach for this call: the open file and the folder, only
    /// for a plugin that may read them, and change them only with `write` too.
    fn grants(&self, m: &Manifest) -> Vec<Grant> {
        if !m.can(Permission::Read) {
            return Vec::new();
        }
        let write = m.can(Permission::Write);
        self.file.iter().chain(self.folder.iter()).map(|p| Grant { path: p.clone(), write }).collect()
    }
}

/// The command that starts a plugin's program, held by `kind`.
fn sandbox_command(kind: Kind, m: &Manifest, env: &[(String, String)], grants: &[Grant]) -> Result<std::process::Command, String> {
    let path = crate::rpc::resolve(&m.program, &m.dir)?;
    sandbox::command(kind, m, &path, env, grants).map_err(|e| t!("cant-start", program = m.program[0].as_str(), error = e.to_string()))
}

/// What a command, a click or an action asks the app to do. A change to the open text needs
/// `permissions=write`; one from a plugin without it is left out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outcome {
    /// A line shown where the app shows its notes.
    pub message: Option<String>,
    /// The open text's new whole text.
    pub replace: Option<String>,
    /// Text put in at the cursor, over the selection.
    pub insert: Option<String>,
    /// A file to open.
    pub open: Option<PathBuf>,
    /// Text put on the clipboard.
    pub copy: Option<String>,
}

impl Outcome {
    pub fn from(v: &Value, m: &Manifest) -> Outcome {
        let s = |k: &str| v.get(k).and_then(Value::as_str).map(String::from);
        let write = m.can(Permission::Write);
        Outcome { message: s("message").map(|m| m.chars().take(300).collect()), replace: s("replace").filter(|_| write), insert: s("insert").filter(|_| write), open: s("open").map(PathBuf::from).filter(|p| p.is_absolute()), copy: s("copy") }
    }
}

/// A row in a plugin's panel: the same shape as a Rivet Shell plugin's menu rows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row {
    /// Set when it can be clicked: the plugin is told `click` with it.
    pub id: Option<String>,
    pub label: String,
    pub sub: String,
    /// A small title over the rows after it.
    pub heading: bool,
    pub quiet: bool,
    /// `normal`, `accent`, `warning` or `danger`: the color of `sub`.
    pub state: String,
}

impl Row {
    /// The rows in a `panel` answer: `{"rows": [...]}`, at most 200.
    pub fn list(v: &Value) -> Vec<Row> {
        let s = |r: &Value, k: &str| r.get(k).and_then(Value::as_str).unwrap_or("").chars().take(200).collect::<String>();
        let b = |r: &Value, k: &str| r.get(k).and_then(Value::as_bool).unwrap_or(false);
        v.get("rows").and_then(Value::as_array).map(|rows| rows.iter().take(200).map(|r| Row { id: Some(s(r, "id")).filter(|i| !i.is_empty()), label: s(r, "label"), sub: s(r, "sub"), heading: b(r, "heading"), quiet: b(r, "quiet"), state: s(r, "state") }).collect()).unwrap_or_default()
    }
}

/// A formatter's answer as text: a filter's output, or `{"text": …}` from a program.
pub fn formatted(v: &Value) -> Option<String> {
    v.as_str().or_else(|| v.get("text").and_then(Value::as_str)).map(String::from)
}

#[derive(Default)]
struct Running {
    process: Option<Process>,
    starts: Starts,
    /// What its calls have named, which its sandbox lets it reach.
    grants: Vec<Grant>,
}

/// An app's plugins.
pub struct Host {
    app: String,
    version: String,
    dirs: Vec<PathBuf>,
    /// None for a screenshot's sample, which never saves.
    state_path: Option<PathBuf>,
    plugins: Vec<Plugin>,
    state: State,
    stamps: Vec<Option<SystemTime>>,
    checked: Instant,
    running: HashMap<String, Running>,
    sandbox: Kind,
}

impl Host {
    /// The app's plugins from the usual folders, after writing out the ones it comes with.
    /// `app` is its id (`notes`), `version` its own.
    pub fn new(app: &str, version: &str, included: &[Included]) -> Host {
        places::write_included(&places::included_dir(), included);
        Host::with(app, version, places::dirs(), Some(state::path()))
    }

    /// The plugins in these folders, with which are on kept in `state_path`.
    pub fn with(app: &str, version: &str, dirs: Vec<PathBuf>, state_path: Option<PathBuf>) -> Host {
        let state = state_path.as_deref().map(State::load).unwrap_or_default();
        let mut h = Host { app: app.into(), version: version.into(), dirs, state_path, plugins: Vec::new(), state, stamps: Vec::new(), checked: Instant::now(), running: HashMap::new(), sandbox: sandbox::here() };
        h.scan();
        h
    }

    /// For screenshots: these plugins, with `on` turned on, saving nothing.
    pub fn sample(app: &str, plugins: Vec<Manifest>, on: &[&str]) -> Host {
        let mut h = Host::with(app, "0", Vec::new(), None);
        for id in on {
            h.state.turn(id, true);
        }
        h.plugins = plugins.into_iter().filter(|m| m.for_app(app)).map(|m| Plugin { on: h.state.is_on(&m.id), needs: None, revoked: None, no_sandbox: false, manifest: m }).collect();
        h
    }

    fn stamps(&self) -> Vec<Option<SystemTime>> {
        let mtime = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
        let kept = self.state_path.as_ref().map(|_| Store::apps().kept);
        self.state_path.iter().chain(kept.iter()).map(|p| mtime(p)).chain(self.dirs.iter().map(|d| mtime(d))).collect()
    }

    fn scan(&mut self) {
        self.stamps = self.stamps();
        let app = self.app.clone();
        let store = Store::apps();
        let revoked = if self.state_path.is_some() { store.revoked() } else { Vec::new() };
        let unheld = sandbox::required() && self.sandbox == Kind::None;
        self.plugins =
            places::scan(&self.dirs).into_iter().filter(|m| m.for_app(&app)).map(|m| Plugin { on: self.state.is_on(&m.id), needs: m.needs(), revoked: store.revoked_why(&m.id, &m.version, &m.dir, &revoked).map(String::from), no_sandbox: unheld && !m.program.is_empty(), manifest: m }).collect();
        let keep: Vec<String> = self.plugins.iter().filter(|p| p.on).map(|p| p.manifest.id.clone()).collect();
        self.running.retain(|id, _| keep.contains(id));
    }

    /// Looks again, at most every two seconds, when the settings file or a plugins folder
    /// changed (another app turned one on, one was installed). True when something did.
    pub fn refresh(&mut self) -> bool {
        if self.checked.elapsed() < Duration::from_secs(2) || self.state_path.is_none() {
            return false;
        }
        self.checked = Instant::now();
        if self.stamps() == self.stamps {
            return false;
        }
        if let Some(p) = &self.state_path {
            self.state = State::load(p);
        }
        self.scan();
        true
    }

    pub fn app(&self) -> &str {
        &self.app
    }

    /// Every plugin with something for this app, on or not.
    pub fn plugins(&self) -> &[Plugin] {
        &self.plugins
    }

    fn save(&mut self) {
        if let Some(p) = &self.state_path {
            let _ = self.state.save(p);
            self.stamps = self.stamps();
        }
    }

    /// Turns a plugin on or off, for every app. Turned off, it's no longer allowed to run without
    /// a sandbox, and asks again.
    pub fn set_on(&mut self, id: &str, on: bool) {
        self.state.turn(id, on);
        if !on {
            self.state.allow_unsandboxed(id, false);
        }
        for p in self.plugins.iter_mut().filter(|p| p.manifest.id == id) {
            p.on = on;
        }
        if !on {
            self.running.remove(id);
        }
        self.save();
    }

    /// What holds the plugins' programs here.
    pub fn sandbox(&self) -> Kind {
        self.sandbox
    }

    /// Holds the plugins' programs with `kind` instead of the one found here, for tests.
    pub fn set_sandbox(&mut self, kind: Kind) {
        self.sandbox = kind;
        self.running.clear();
        self.scan();
    }

    /// Whether a plugin may run without a sandbox, where there's none.
    pub fn allows_unsandboxed(&self, id: &str) -> bool {
        self.state.allows_unsandboxed(id)
    }

    /// Lets a plugin run without a sandbox, where there's none, for every app; or not.
    pub fn allow_unsandboxed(&mut self, id: &str, allow: bool) {
        self.state.allow_unsandboxed(id, allow);
        self.running.remove(id);
        self.save();
    }

    pub fn value(&self, id: &str, key: &str) -> &str {
        self.state.get(id, key).unwrap_or("")
    }

    /// Changes one of a plugin's settings; its program starts again to see it.
    pub fn set_value(&mut self, id: &str, key: &str, value: &str) {
        self.state.set(id, key, value);
        self.running.remove(id);
        self.save();
    }

    /// The plugins that are on and can run.
    fn active(&self) -> impl Iterator<Item = &Manifest> {
        self.plugins.iter().filter(|p| p.on && p.needs.is_none() && p.revoked.is_none() && (!p.no_sandbox || self.state.allows_unsandboxed(&p.manifest.id))).map(|p| &p.manifest)
    }

    fn mine<'a, T>(&'a self, pick: impl Fn(&'a Manifest) -> &'a [T], apps: impl Fn(&T) -> &[String]) -> Vec<(&'a Manifest, &'a T)> {
        self.active().flat_map(|m| pick(m).iter().filter(|c| apps(c).contains(&self.app)).map(move |c| (m, c))).collect()
    }

    pub fn commands(&self) -> Vec<(&Manifest, &Command)> {
        self.mine(|m| &m.commands, |c| &c.apps)
    }

    pub fn panels(&self) -> Vec<(&Manifest, &Panel)> {
        self.mine(|m| &m.panels, |c| &c.apps)
    }

    pub fn templates(&self) -> Vec<(&Manifest, &Template)> {
        self.mine(|m| &m.templates, |c| &c.apps)
    }

    /// The formatter for a language: the first plugin's, by name, whose filter is installed.
    pub fn formatter(&self, language: &str) -> Option<(&Manifest, &Formatter)> {
        self.mine(|m| &m.formatters, |c| &c.apps).into_iter().find(|(_, f)| f.languages.iter().any(|l| l == language) && f.filter.first().is_none_or(|p| crate::manifest::program_here(p)))
    }

    /// The actions offered for all of these files.
    pub fn actions(&self, paths: &[PathBuf]) -> Vec<(&Manifest, &Action)> {
        if paths.is_empty() {
            return Vec::new();
        }
        self.mine(|m| &m.actions, |c| &c.apps).into_iter().filter(|(_, a)| paths.iter().all(|p| a.fits(p))).collect()
    }

    pub fn manifest(&self, id: &str) -> Option<&Manifest> {
        self.active().find(|m| m.id == id)
    }

    /// Calls a method on a plugin's program, starting it first when it isn't running.
    /// `need` is what the call names, which its sandbox must let it reach: a running program
    /// whose sandbox doesn't is started again with it.
    fn call(&mut self, id: &str, method: &str, params: Value, limit: Duration, need: Vec<Grant>) -> Ticket {
        let Some(m) = self.manifest(id).cloned() else { return Ticket::ready(Err(t!("plugin-off").into())) };
        let kind = self.sandbox;
        let r = self.running.entry(id.to_string()).or_default();
        let fresh: Vec<Grant> = need.into_iter().filter(|g| !r.grants.iter().any(|h| h.covers(g))).collect();
        // Started again to reach more, which isn't the program stopping.
        let widened = !fresh.is_empty() && kind != Kind::None && r.process.is_some();
        if !fresh.is_empty() {
            r.grants.retain(|h| !fresh.iter().any(|g| g.covers(h)));
            r.grants.extend(fresh);
            if kind != Kind::None {
                r.process = None;
            }
        }
        if !r.process.as_mut().is_some_and(Process::alive) {
            r.process = None;
            if !widened && !r.starts.allow() {
                return Ticket::ready(Err(t!("keeps-stopping", name = m.name.clone())));
            }
            let mut env = self.state.env(id);
            env.extend([("RIVET_PLUGIN".to_string(), id.to_string()), ("RIVET_PLUGIN_DIR".to_string(), m.dir.to_string_lossy().into_owned()), ("RIVET_APP".to_string(), self.app.clone())]);
            let settings: Map<String, Value> = self.state.values.iter().filter(|(p, _, _)| p == id).map(|(_, k, v)| (k.clone(), Value::from(v.clone()))).collect();
            let init = json!({"api": crate::API, "app": self.app, "version": self.version, "plugin": id, "settings": settings});
            let started = sandbox_command(kind, &m, &env, &r.grants).and_then(|c| Process::spawn(c, &m.program[0], init));
            match started {
                Ok(p) => r.process = Some(p),
                Err(e) => return Ticket::ready(Err(e)),
            }
        }
        match r.process.as_mut() {
            Some(p) => p.call(method, params, limit),
            None => Ticket::ready(Err(t!("plugin-stopped").into())),
        }
    }

    /// A command chosen: its answer is an [Outcome].
    pub fn command(&mut self, id: &str, command: &str, ctx: &Context) -> Ticket {
        let Some((c, need)) = self.manifest(id).map(|m| (ctx.json(m), ctx.grants(m))) else { return Ticket::ready(Err(t!("plugin-off").into())) };
        self.call(id, "command", json!({"command": command, "context": c}), COMMAND, need)
    }

    /// A panel's rows: its answer goes to [Row::list].
    pub fn panel(&mut self, id: &str, panel: &str, ctx: &Context) -> Ticket {
        let Some((c, need)) = self.manifest(id).map(|m| (ctx.json(m), ctx.grants(m))) else { return Ticket::ready(Err(t!("plugin-off").into())) };
        self.call(id, "panel", json!({"panel": panel, "context": c}), PANEL, need)
    }

    /// A row with an id clicked in a panel: its answer is an [Outcome].
    pub fn click(&mut self, id: &str, panel: &str, row: &str, ctx: &Context) -> Ticket {
        let Some((c, need)) = self.manifest(id).map(|m| (ctx.json(m), ctx.grants(m))) else { return Ticket::ready(Err(t!("plugin-off").into())) };
        self.call(id, "click", json!({"panel": panel, "row": row, "context": c}), COMMAND, need)
    }

    /// Formats `ctx.text` with a plugin's formatter: its answer goes to [formatted].
    /// `indent` is the file's indent width, and whether it's spaces.
    pub fn format(&mut self, id: &str, formatter: &str, ctx: &Context, indent: (usize, bool)) -> Ticket {
        let Some(f) = self.manifest(id).and_then(|m| m.formatters.iter().find(|f| f.id == formatter)).cloned() else { return Ticket::ready(Err(t!("plugin-off").into())) };
        let text = ctx.text.clone().unwrap_or_default();
        if !f.filter.is_empty() {
            let env = self.state.env(id);
            return crate::filter::run(&f.filter, ctx.file.as_deref(), &env, text, FORMAT);
        }
        let (c, need) = self.manifest(id).map(|m| (ctx.json(m), ctx.grants(m))).unwrap_or_default();
        self.call(id, "format", json!({"formatter": formatter, "context": c, "tabSize": indent.0, "spaces": indent.1}), FORMAT, need)
    }

    /// A Files action on these paths: its answer is an [Outcome].
    pub fn action(&mut self, id: &str, action: &str, paths: &[PathBuf]) -> Ticket {
        let write = self.manifest(id).is_some_and(|m| m.can(Permission::Write));
        let need = paths.iter().map(|p| Grant { path: p.clone(), write }).collect();
        let paths: Vec<String> = paths.iter().map(|p| p.to_string_lossy().into_owned()).collect();
        self.call(id, "action", json!({"action": action, "paths": paths}), ACTION, need)
    }

    /// Notifications plugins sent since the last look: (plugin, method, params). `refresh`
    /// asks the app to ask for a panel's rows again (`{"panel": ID}`).
    pub fn notes(&mut self) -> Vec<(String, String, Value)> {
        let mut out = Vec::new();
        for (id, r) in &self.running {
            if let Some(p) = &r.process {
                out.extend(p.notes().into_iter().map(|(m, v)| (id.clone(), m, v)));
            }
        }
        out
    }
}
