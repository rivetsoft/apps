//! An app's side: the plugins with something for it, which are on, and its calls to them.

use rivet_i18n::t;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use serde_json::{Map, Value, json};

use crate::manifest::{Action, CodeRenderer, Command, Completer, Formatter, Manifest, Panel, Permission, Provider, StatusItem, Template};
use crate::places::{self, Included};
use crate::protocol::{self, CompletionItem, Diagnostic, Diagnostics, Document, EditRequest, Event, EventKind, Hover, Status, budget, caps, methods, view};
use crate::rpc::{Answer, Process, Starts, Ticket};
use crate::sandbox::{self, Grant, Kind};
use crate::state::{self, State};
use crate::store::Store;

/// How long each kind of call may take.
const PANEL: Duration = Duration::from_secs(5);
const COMMAND: Duration = Duration::from_secs(30);
const FORMAT: Duration = Duration::from_secs(10);
const ACTION: Duration = Duration::from_secs(60);
/// How long a document must stay still before `change` is sent.
const CHANGE_AFTER: Duration = Duration::from_millis(300);
/// The most requests one plugin may have waiting for the app at once; more are refused.
const MAX_ASKS: usize = 16;
/// The most files one plugin has problems kept for at once; more are left out until it clears
/// some. A file's name is at most a path's length.
const MAX_DIAGNOSED: usize = 64;
const MAX_PATH: usize = 4096;

/// A plugin with something for this app.
#[derive(Clone, Debug)]
pub struct Plugin {
    pub manifest: Manifest,
    pub on: bool,
    /// What it needs that isn't here (a program, a newer app); it isn't run until it is.
    pub needs: Option<String>,
    /// Why the list took this version back, when it did: it isn't run, whatever its switch says.
    pub revoked: Option<String>,
    /// It runs a program (its own, or a formatter's filter) and there's no sandbox here: it runs
    /// only once the person allows it ([Host::allow_unsandboxed]).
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
    /// The document's version: it goes up with every change (API 2).
    pub version: u64,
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

    /// The document as this plugin may see it (API 2).
    pub fn document(&self, m: &Manifest) -> Document {
        let d = Document { file: self.file.as_ref().map(|p| p.to_string_lossy().into_owned()), version: self.version, language: self.language.clone().unwrap_or_default(), text: self.text.clone(), selections: self.selection.into_iter().collect() };
        if m.can(Permission::Read) { d } else { d.unread() }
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

/// The folders in the person's home that programs they installed for themselves live in, which a
/// filter may read: rustfmt is rustup's, in `~/.cargo/bin` with its toolchains in `~/.rustup`.
const TOOL_HOMES: &[&str] = &[".cargo/bin", ".rustup", ".local/bin", ".local/share/pipx", ".local/pipx", ".local/share/uv", "go/bin", ".npm-global", ".bun", ".deno", ".nvm", ".volta", ".asdf", ".local/share/mise", ".local/share/fnm"];

/// The command that runs a formatter's filter, held by `kind` as the plugin's program is: its
/// words come from the plugin, so `sh -c …` is one too. It reads the file's folder (the open
/// folder, when the file is in it) for the project's own settings and the person's own tools,
/// changes nothing, and has no network. A folder that holds the whole home is left out.
fn filter_command(kind: Kind, m: &Manifest, argv: &[String], ctx: &Context, env: &[(String, String)]) -> Result<std::process::Command, String> {
    let prog = argv.first().ok_or(t!("formatter-no-program"))?;
    let path = crate::manifest::which(prog).ok_or_else(|| t!("not-installed", program = prog.as_str()))?;
    let args = crate::filter::fill(&argv[1..], ctx.file.as_deref());
    let parent = ctx.file.as_deref().and_then(Path::parent).filter(|d| d.is_dir());
    let home = rivet_xdg::places::home();
    let mut grants: Vec<Grant> = Vec::new();
    let mut read = |p: &Path| {
        if p.exists() && !home.starts_with(p) && !grants.iter().any(|g| p.starts_with(&g.path)) {
            grants.push(Grant { path: p.to_path_buf(), write: false });
        }
    };
    if kind != Kind::None {
        match (&ctx.folder, parent) {
            (Some(f), Some(p)) if p.starts_with(f) => read(f),
            (_, Some(p)) => read(p),
            _ => {}
        }
        for t in TOOL_HOMES {
            read(&home.join(t));
        }
        for p in [Some(path.clone()), path.canonicalize().ok()].into_iter().flatten().filter(|p| p.starts_with(&home)) {
            if let Some(d) = p.parent() {
                read(d);
            }
        }
    }
    // It starts in the file's folder, to find the project's settings, when it can be there.
    let cwd = parent.filter(|p| kind == Kind::None || grants.iter().any(|g| p.starts_with(&g.path))).unwrap_or(&m.dir);
    sandbox::command_for(kind, m, &sandbox::Run { program: &path, args: &args, cwd, network: false }, env, &grants).map_err(|e| t!("cant-start", program = prog.as_str(), error = e.to_string()))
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

/// The path a plugin asked the app to open, when it's really inside one of `within` (the vault,
/// the open folder): `..` and links are followed first, so a path that only reads as inside one
/// isn't taken. An app that keeps a plugin to a folder opens what this gives and nothing else,
/// or a plugin that reads the open text could have any file opened for it.
pub fn inside(path: &Path, within: &[&Path]) -> Option<PathBuf> {
    let real = path.canonicalize().ok()?;
    if !within.iter().filter_map(|w| w.canonicalize().ok()).any(|w| real.starts_with(w)) {
        return None;
    }
    let plain = path.components().all(|c| matches!(c, std::path::Component::RootDir | std::path::Component::Normal(_)));
    Some(if plain { path.to_path_buf() } else { real })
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

/// A code block's view, from a renderer's answer: None when it answered null (draw it as code).
pub fn code_view(v: &Value) -> Option<view::Node> {
    view::Node::from_answer(v)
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
    /// `initialize`'s answer, until it's in.
    init: Option<Ticket>,
    /// Its requests the app hasn't answered yet.
    asks: usize,
}

/// What a plugin asks of the app (API 2), answered with [Host::answer].
#[derive(Clone, Debug, PartialEq)]
pub enum Ask {
    /// The open document, as [Context::document] gives it.
    Read,
    /// Change the open document in one step, or not at all ([protocol::apply]).
    Edit(EditRequest),
}

/// A request from a plugin's program, waiting for the app's answer.
#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub plugin: String,
    pub ask: Ask,
    id: Value,
}

/// What came from the plugins since the app last looked ([Host::poll]).
#[derive(Clone, Debug, PartialEq)]
pub enum Incoming {
    /// Ask for a panel's rows again (API 1's `refresh`).
    Refresh { plugin: String, panel: String },
    /// A line for the person.
    Message { plugin: String, text: String, error: bool },
    /// Something the app answers.
    Request(Request),
    /// A status item or the diagnostics changed: draw again.
    Shown,
}

/// A question asked of several plugins at once (API 3): each answer is taken as it comes, and
/// one that's late or failed is dropped without a word. Dropping it, or asking again in its
/// place, tells the plugins still working that the answer isn't wanted (`$/cancel`).
#[derive(Default)]
pub struct Answers {
    asks: Vec<(String, Ticket)>,
}

impl Answers {
    /// The answers in since the last look: (plugin, answer).
    pub fn take(&mut self) -> Vec<(String, Value)> {
        let mut out = Vec::new();
        self.asks.retain_mut(|(id, t)| match t.take() {
            Some(Ok(v)) => {
                out.push((id.clone(), v));
                false
            }
            Some(Err(_)) => false,
            None => true,
        });
        out
    }

    /// True while an answer may still come.
    pub fn pending(&self) -> bool {
        !self.asks.is_empty()
    }

    /// The suggestions in since the last look, each with its plugin's id.
    pub fn completions(&mut self) -> Vec<(String, CompletionItem)> {
        self.take().into_iter().flat_map(|(id, v)| protocol::Completions::from_json(&v).items.into_iter().map(move |i| (id.clone(), i))).collect()
    }

    /// The hovers in since the last look, each with its plugin's id.
    pub fn hovers(&mut self) -> Vec<(String, Hover)> {
        self.take().into_iter().filter_map(|(id, v)| Hover::from_json(&v).map(|h| (id, h))).collect()
    }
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
    /// What this app can do for plugins ([protocol::caps]), sent in `initialize`.
    capabilities: Vec<String>,
    /// Each plugin's status items' words: (plugin, item).
    statuses: HashMap<(String, String), Status>,
    /// Each plugin's problems in each file.
    diagnostics: HashMap<(String, PathBuf), Diagnostics>,
    /// A change waiting for typing to pause, and when it was last made.
    change: Option<(Instant, Context)>,
    /// The API each running plugin settled on.
    apis: HashMap<String, u32>,
    /// Called when a plugin sends something ([Host::set_waker]).
    waker: Option<crate::rpc::Waker>,
    /// Where each plugin's data folder is (API 3).
    data_root: PathBuf,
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
        let mut h = Host {
            app: app.into(),
            version: version.into(),
            dirs,
            plugins: Vec::new(),
            state,
            stamps: Vec::new(),
            checked: Instant::now(),
            running: HashMap::new(),
            sandbox: sandbox::here(),
            capabilities: vec![protocol::caps::PANELS.into()],
            statuses: HashMap::new(),
            diagnostics: HashMap::new(),
            change: None,
            apis: HashMap::new(),
            waker: None,
            data_root: if state_path.is_some() { places::data_root() } else { std::env::temp_dir().join(format!("rivet-plugins-data-{}", std::process::id())) },
            state_path,
        };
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
        self.plugins = places::scan(&self.dirs)
            .into_iter()
            .filter(|m| m.for_app(&app))
            .map(|m| Plugin { on: self.state.is_on(&m.id), needs: m.needs(), revoked: store.revoked_why(&m.id, &m.version, &m.dir, &revoked).map(String::from), no_sandbox: unheld && (!m.program.is_empty() || m.formatters.iter().any(|f| !f.filter.is_empty())), manifest: m })
            .collect();
        let keep: Vec<String> = self.plugins.iter().filter(|p| p.on).map(|p| p.manifest.id.clone()).collect();
        self.running.retain(|id, _| keep.contains(id));
        self.forget_stopped();
    }

    /// Drops what plugins no longer running showed.
    fn forget_stopped(&mut self) {
        let running = &self.running;
        self.statuses.retain(|(id, _), _| running.contains_key(id));
        self.diagnostics.retain(|(id, _), _| running.contains_key(id));
        self.apis.retain(|id, _| running.contains_key(id));
    }

    /// Called, from another thread, whenever a plugin sends something: a window passes its
    /// `request_repaint`, and so draws again only when there's something to take.
    pub fn set_waker(&mut self, wake: impl Fn() + Send + Sync + 'static) {
        self.waker = Some(std::sync::Arc::new(wake));
    }

    /// What this app can do for plugins, from [protocol::caps]: sent to each plugin started
    /// after, which uses only these.
    pub fn set_capabilities(&mut self, caps: &[&str]) {
        self.capabilities = caps.iter().map(|c| c.to_string()).collect();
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

    /// The app's own version.
    pub fn version(&self) -> &str {
        &self.version
    }

    /// A screenshot's host: its plugins are given to it, and nothing is saved or fetched.
    pub fn is_sample(&self) -> bool {
        self.state_path.is_none()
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

    /// Makes a change to the settings file as it is now, not as this app last read it. Another
    /// app, Rivet Manager or rivet-tui may have changed it since, and writing this app's older
    /// copy back would undo that: a plugin turned off there would be on again. True when what
    /// the person chose had changed there, and the plugins need looking at again ([Host::scan]).
    fn change(&mut self, f: impl FnOnce(&mut State)) -> bool {
        let mut elsewhere = false;
        if let Some(now) = self.state_path.as_deref().and_then(State::read) {
            elsewhere = now.chosen_differs(&self.state);
            self.state = now;
        }
        f(&mut self.state);
        self.save();
        elsewhere
    }

    /// Turns a plugin on or off, for every app. Turned off, it's no longer allowed to run without
    /// a sandbox, and asks again.
    pub fn set_on(&mut self, id: &str, on: bool) {
        let elsewhere = self.change(|s| {
            s.turn(id, on);
            if !on {
                s.allow_unsandboxed(id, false);
            }
        });
        for p in self.plugins.iter_mut().filter(|p| p.manifest.id == id) {
            p.on = on;
        }
        if !on {
            self.running.remove(id);
            self.forget_stopped();
        }
        if elsewhere {
            self.scan();
        }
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
        let elsewhere = self.change(|s| s.allow_unsandboxed(id, allow));
        self.running.remove(id);
        if elsewhere {
            self.scan();
        }
    }

    pub fn value(&self, id: &str, key: &str) -> &str {
        self.state.get(id, key).unwrap_or("")
    }

    /// Changes one of a plugin's settings. Its program starts again to see it, unless it speaks
    /// API 3 and the app tells it (`settings/changed`).
    pub fn set_value(&mut self, id: &str, key: &str, value: &str) {
        let elsewhere = self.change(|s| s.set(id, key, value));
        let settings = self.settings_of(id);
        let told = self.apis.get(id).is_some_and(|a| *a >= 3)
            && self.capabilities.iter().any(|c| c == caps::SETTINGS_CHANGED)
            && self.running.get_mut(id).and_then(|r| r.process.as_mut()).and_then(|p| p.alive().then_some(p)).map(|p| p.notify(methods::SETTINGS_CHANGED, json!({"settings": settings}))).is_some();
        if !told {
            self.running.remove(id);
        }
        if elsewhere {
            self.scan();
        }
    }

    /// A plugin's settings as `initialize` and `settings/changed` send them.
    fn settings_of(&self, id: &str) -> Map<String, Value> {
        self.state.values.iter().filter(|(p, _, _)| p == id).map(|(_, k, v)| (k.clone(), Value::from(v.clone()))).collect()
    }

    /// One of a plugin's own small values (`storage/set`, API 3).
    pub fn stored(&self, id: &str, key: &str) -> Option<&str> {
        self.state.stored(id, key)
    }

    /// A plugin's own data folder (API 3), whether or not it has made it yet.
    pub fn data_dir(&self, id: &str) -> PathBuf {
        self.data_root.join(id)
    }

    /// Keeps the plugins' data folders under `root` instead of the person's, for tests.
    pub fn set_data_root(&mut self, root: PathBuf) {
        self.data_root = root;
        self.running.clear();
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
        match self.process(id, need) {
            Ok(p) => p.call(method, params, limit),
            Err(e) => Ticket::ready(Err(e)),
        }
    }

    /// A plugin's running program, started (or started again to reach more) when it isn't.
    fn process(&mut self, id: &str, need: Vec<Grant>) -> Result<&mut Process, String> {
        let Some(m) = self.manifest(id).cloned() else { return Err(t!("plugin-off").into()) };
        let kind = self.sandbox;
        let mut need = need;
        // API 3: a folder of its own, writable while it holds less than its cap.
        let data = (m.api >= 3).then(|| self.data_root.join(id));
        if let Some(d) = &data
            && !self.running.get(id).is_some_and(|r| r.process.is_some())
            && std::fs::create_dir_all(d).is_ok()
        {
            need.push(Grant { path: d.clone(), write: places::size_of(d, places::DATA_CAP) <= places::DATA_CAP });
        }
        let settings = self.settings_of(id);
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
                return Err(t!("keeps-stopping", name = m.name.clone()));
            }
            let mut env = self.state.env(id);
            env.extend([("RIVET_PLUGIN".to_string(), id.to_string()), ("RIVET_PLUGIN_DIR".to_string(), m.dir.to_string_lossy().into_owned()), ("RIVET_APP".to_string(), self.app.clone())]);
            if let Some(d) = &data {
                env.push(("RIVET_PLUGIN_DATA".to_string(), d.to_string_lossy().into_owned()));
            }
            // A plugin is offered no newer an API than its manifest asks for, so an SDK newer than
            // its plugin.conf still speaks that one.
            let init = protocol::Init { api: crate::API.min(m.api.max(protocol::API_MIN)), api_min: protocol::API_MIN, app: self.app.clone(), version: self.version.clone(), plugin: id.to_string(), capabilities: self.capabilities.clone(), settings };
            let started = sandbox_command(kind, &m, &env, &r.grants).and_then(|c| Process::spawn(c, &m.program[0], init.to_json(), self.waker.clone()));
            let mut p = started?;
            r.init = (m.api >= 2).then(|| p.initialized());
            r.asks = 0;
            r.process = Some(p);
        }
        r.process.as_mut().ok_or_else(|| t!("plugin-stopped").into())
    }

    /// Something happened (API 2): sent to each plugin on for this app that listens for it,
    /// starting its program when it isn't running. A change waits until the document has been
    /// still for a moment, and only the last one is sent.
    pub fn event(&mut self, kind: EventKind, ctx: &Context) {
        if kind == EventKind::Change {
            self.change = Some((Instant::now(), ctx.clone()));
            return;
        }
        if matches!(kind, EventKind::Open | EventKind::Close | EventKind::Save) {
            self.change = None;
        }
        self.send(kind, ctx, None);
    }

    /// The window gained or lost the keyboard (API 2).
    pub fn focus(&mut self, focused: bool, ctx: &Context) {
        self.send(EventKind::Focus, ctx, Some(focused));
    }

    fn send(&mut self, kind: EventKind, ctx: &Context, focused: Option<bool>) {
        let app = self.app.clone();
        let to: Vec<(String, Document, Vec<Grant>)> = self.active().filter(|m| m.listens(&app, kind)).map(|m| (m.id.clone(), ctx.document(m), ctx.grants(m))).collect();
        let folder = ctx.folder.as_ref().map(|f| f.to_string_lossy().into_owned());
        for (id, doc, need) in to {
            let ev = Event { kind, document: (kind != EventKind::Folder).then_some(doc).filter(|d| d.file.is_some() || d.text.is_some()), folder: folder.clone(), focused };
            if let Ok(p) = self.process(&id, need) {
                p.notify(methods::EVENT, ev.to_json());
            }
        }
    }

    /// Once a frame: sends a change once typing paused, and takes what the plugins sent. Status
    /// items and diagnostics are kept here ([Host::statuses], [Host::diagnostics]); requests
    /// a plugin may not make (reading without `read`, changing without `write`) are refused
    /// here, so the app sees only ones it should answer.
    pub fn poll(&mut self) -> Vec<Incoming> {
        if let Some((at, _)) = &self.change
            && at.elapsed() >= CHANGE_AFTER
            && let Some((_, ctx)) = self.change.take()
        {
            self.send(EventKind::Change, &ctx, None);
        }
        let mut out = Vec::new();
        let mut shown = false;
        let mut stored: Vec<(String, String, Option<String>)> = Vec::new();
        let ids: Vec<String> = self.running.keys().cloned().collect();
        for id in ids {
            let Some(m) = self.manifest(&id).cloned() else { continue };
            let storage = m.api >= 3 && self.capabilities.iter().any(|c| c == caps::STORAGE);
            let Some(r) = self.running.get_mut(&id) else { continue };
            if let Some(t) = r.init.as_mut()
                && let Some(a) = t.take()
            {
                r.init = None;
                let ready = a.map(|v| protocol::Ready::from_json(&v)).unwrap_or_default();
                match protocol::negotiate((crate::API.min(m.api.max(protocol::API_MIN)), protocol::API_MIN), (ready.api, ready.api)) {
                    Some(api) => {
                        self.apis.insert(id.clone(), api);
                    }
                    None => {
                        r.process = None;
                        out.push(Incoming::Message { plugin: id.clone(), text: if ready.api > crate::API { t!("plugin-api-newer", name = m.name.clone()) } else { t!("plugin-api-mismatch", name = m.name.clone()) }, error: true });
                        continue;
                    }
                }
            }
            let Some(p) = r.process.as_mut() else { continue };
            for msg in p.notes() {
                let s = |k: &str| msg.params.get(k).and_then(Value::as_str).unwrap_or("").to_string();
                match (msg.method.as_str(), msg.id) {
                    (methods::READ, Some(rid)) if !m.can(Permission::Read) => p.respond(rid, Err("document/read needs permissions=read".into())),
                    (methods::EDIT, Some(rid)) if !(m.can(Permission::Read) && m.can(Permission::Write)) => p.respond(rid, Err("document/edit needs permissions=read,write".into())),
                    (methods::READ | methods::EDIT, Some(rid)) if r.asks >= MAX_ASKS => p.respond(rid, Err("too many requests waiting for an answer".into())),
                    (methods::READ, Some(rid)) => {
                        r.asks += 1;
                        out.push(Incoming::Request(Request { plugin: id.clone(), ask: Ask::Read, id: rid }));
                    }
                    (methods::EDIT, Some(rid)) => match EditRequest::from_json(&msg.params) {
                        Some(e) => {
                            r.asks += 1;
                            out.push(Incoming::Request(Request { plugin: id.clone(), ask: Ask::Edit(e), id: rid }));
                        }
                        None => p.respond(rid, Err("document/edit needs a version and edits with a start, an end and text".into())),
                    },
                    (methods::STORAGE_GET | methods::STORAGE_SET, Some(rid)) if !storage => p.respond(rid, Err("storage needs api=3 and an app that keeps it".into())),
                    (methods::STORAGE_GET | methods::STORAGE_SET, Some(rid)) if !protocol::storage_key_ok(&s("key")) => p.respond(rid, Err("a key is up to 64 letters, digits, -, _ and .".into())),
                    (methods::STORAGE_GET, Some(rid)) => p.respond(rid, Ok(json!({"value": self.state.stored(&id, &s("key"))}))),
                    (methods::STORAGE_SET, Some(rid)) => {
                        let key = s("key");
                        let value = msg.params.get("value").and_then(Value::as_str);
                        let answer = match value {
                            Some(v) if v.chars().count() > protocol::MAX_STORED_LEN => Err(format!("a value is at most {} characters", protocol::MAX_STORED_LEN)),
                            Some(_) if self.state.stored(&id, &key).is_none() && self.state.stored_count(&id) >= protocol::MAX_STORED => Err(format!("a plugin keeps at most {} values", protocol::MAX_STORED)),
                            _ => {
                                if self.state.stored(&id, &key) != value {
                                    self.state.store(&id, &key, value);
                                    stored.push((id.clone(), key.clone(), value.map(String::from)));
                                }
                                Ok(json!({"ok": true}))
                            }
                        };
                        p.respond(rid, answer);
                    }
                    (_, Some(rid)) => p.respond(rid, Err(format!("{} isn't a method this app answers", msg.method))),
                    (methods::REFRESH, None) => out.push(Incoming::Refresh { plugin: id.clone(), panel: s("panel") }),
                    (methods::MESSAGE, None) => {
                        let text: String = s("text").chars().take(300).collect();
                        if !text.is_empty() {
                            out.push(Incoming::Message { plugin: id.clone(), text, error: msg.params.get("error").and_then(Value::as_bool).unwrap_or(false) });
                        }
                    }
                    (methods::STATUS, None) => {
                        if let Some(st) = Status::from_json(&msg.params).filter(|st| m.statuses.iter().any(|d| d.id == st.id && d.apps.contains(&self.app))) {
                            shown |= self.statuses.get(&(id.clone(), st.id.clone())) != Some(&st);
                            self.statuses.insert((id.clone(), st.id.clone()), st);
                        }
                    }
                    (methods::STATUS_CLEAR, None) => shown |= self.statuses.remove(&(id.clone(), s("id"))).is_some(),
                    (methods::DIAGNOSTICS, None) => {
                        if let Some(d) = Diagnostics::from_json(&msg.params).filter(|d| d.file.len() <= MAX_PATH) {
                            let key = (id.clone(), PathBuf::from(&d.file));
                            if d.items.is_empty() {
                                shown |= self.diagnostics.remove(&key).is_some();
                            } else if self.diagnostics.contains_key(&key) || self.diagnostics.keys().filter(|(p, _)| *p == id).count() < MAX_DIAGNOSED {
                                shown = true;
                                self.diagnostics.insert(key, d);
                            }
                        }
                    }
                    _ => {}
                }
            }
            if !p.alive() {
                r.process = None;
                r.asks = 0;
                let before = (self.statuses.len(), self.diagnostics.len());
                self.statuses.retain(|(p, _), _| *p != id);
                self.diagnostics.retain(|(p, _), _| *p != id);
                shown |= before != (self.statuses.len(), self.diagnostics.len());
            }
        }
        // What the plugins stored goes into the file as it is now: a plugin's own values, and
        // nothing else of this app's copy. One turned off elsewhere meanwhile stops here.
        if !stored.is_empty()
            && self.change(|s| {
                for (id, key, value) in &stored {
                    s.store(id, key, value.as_deref());
                }
            })
        {
            self.scan();
        }
        if shown {
            out.push(Incoming::Shown);
        }
        out
    }

    /// Answers a plugin's request: for [Ask::Read], the document ([Context::document]); for
    /// [Ask::Edit], [protocol::Applied].
    pub fn answer(&mut self, req: &Request, answer: Answer) {
        if let Some(r) = self.running.get_mut(&req.plugin) {
            r.asks = r.asks.saturating_sub(1);
            if let Some(p) = r.process.as_mut() {
                p.respond(req.id.clone(), answer);
            }
        }
    }

    /// Answers a [Ask::Read] with the document in `ctx`.
    pub fn answer_read(&mut self, req: &Request, ctx: &Context) {
        let doc = self.manifest(&req.plugin).map(|m| ctx.document(m));
        self.answer(req, doc.map(|d| d.to_json()).ok_or_else(|| t!("plugin-off").to_string()));
    }

    /// How soon the app should look again without being woken: while a change waits for typing
    /// to pause, or `initialize`'s answer is due. None when only a waker's call can bring news.
    pub fn next_look(&self) -> Option<Duration> {
        let change = self.change.as_ref().map(|(at, _)| CHANGE_AFTER.saturating_sub(at.elapsed()));
        let init = self.running.values().any(|r| r.init.is_some()).then_some(Duration::from_millis(50));
        change.into_iter().chain(init).min()
    }

    /// The status items with words to show: (plugin, item, what it says).
    pub fn statuses(&self) -> Vec<(&Manifest, &StatusItem, &Status)> {
        let mut out: Vec<_> = self.mine(|m| &m.statuses, |c| &c.apps).into_iter().filter_map(|(m, s)| self.statuses.get(&(m.id.clone(), s.id.clone())).map(|st| (m, s, st))).collect();
        out.sort_by(|a, b| (a.0.name.as_str(), a.1.id.as_str()).cmp(&(b.0.name.as_str(), b.1.id.as_str())));
        out
    }

    /// The problems plugins found in a file, each with the plugin's name.
    pub fn diagnostics(&self, file: &Path) -> Vec<(String, Diagnostic)> {
        let mut out = Vec::new();
        for ((id, f), d) in &self.diagnostics {
            if f == file
                && let Some(m) = self.manifest(id)
            {
                out.extend(d.items.iter().map(|i| (m.name.clone(), i.clone())));
            }
        }
        out.sort_by_key(|(_, d)| (d.start, d.end));
        out
    }

    /// The commands with keys of their own: (plugin, command, keys).
    pub fn keybindings(&self) -> Vec<(String, String, String)> {
        self.commands().into_iter().filter(|(_, c)| !c.keys.is_empty()).map(|(m, c)| (m.id.clone(), c.id.clone(), c.keys.clone())).collect()
    }

    /// The API a running plugin settled on (1 until its program has answered).
    pub fn api_of(&self, id: &str) -> u32 {
        self.apis.get(id).copied().unwrap_or(1)
    }

    /// Whether a plugin may be asked an API 3 question the app names `cap` for: its manifest
    /// asks for API 3 and, once its program has answered `initialize`, it settled on 3 or later.
    fn speaks_three(&self, id: &str, cap: &str) -> bool {
        self.capabilities.iter().any(|c| c == cap) && self.manifest(id).is_some_and(|m| m.api >= 3) && self.apis.get(id).is_none_or(|a| *a >= 3)
    }

    /// Asks a question with its budget, starting the program when it isn't running.
    fn ask(&mut self, id: &str, method: &str, params: Value, limit: Duration, need: Vec<Grant>) -> Option<Ticket> {
        self.process(id, need).ok().map(|p| p.ask(method, params, limit))
    }

    /// The plugins that suggest while typing in this app (API 3).
    pub fn completers(&self) -> Vec<(&Manifest, &Completer)> {
        if !self.capabilities.iter().any(|c| c == caps::COMPLETE) {
            return Vec::new();
        }
        self.mine(|m| &m.completers, |c| &c.apps).into_iter().filter(|(m, _)| self.apis.get(&m.id).is_none_or(|a| *a >= 3)).collect()
    }

    /// The characters that open the suggestions for a plugin, beyond a word typed.
    pub fn triggers(&self) -> Vec<char> {
        let mut t: Vec<char> = self.completers().into_iter().flat_map(|(_, c)| c.triggers.clone()).collect();
        t.sort_unstable();
        t.dedup();
        t
    }

    /// Asks the plugins that suggest for what fits at `at` in `ctx`'s document (API 3, 300 ms).
    /// With `trigger`, only those it's a trigger of. Their answers go to [Answers::completions].
    pub fn complete(&mut self, ctx: &Context, at: usize, trigger: Option<char>) -> Answers {
        let to: Vec<(String, Document, Vec<Grant>)> = self.completers().into_iter().filter(|(_, c)| trigger.is_none_or(|t| c.triggers.contains(&t))).map(|(m, _)| (m.id.clone(), ctx.document(m), ctx.grants(m))).collect();
        let mut a = Answers::default();
        for (id, document, need) in to {
            let q = protocol::Complete { document, at, trigger: trigger.map(String::from) };
            if let Some(t) = self.ask(&id, methods::COMPLETE, q.to_json(), budget::COMPLETE, need) {
                a.asks.push((id, t));
            }
        }
        a
    }

    /// True when a plugin on for this app says what's under the pointer (API 3).
    pub fn hovers(&self) -> bool {
        self.capabilities.iter().any(|c| c == caps::HOVER) && self.mine(|m| &m.hovers, |c| &c.apps).into_iter().any(|(m, _)| self.apis.get(&m.id).is_none_or(|a| *a >= 3))
    }

    /// Asks the plugins that hover about the character `at` in `ctx`'s document (API 3, 500 ms).
    /// Their answers go to [Answers::hovers].
    pub fn hover(&mut self, ctx: &Context, at: usize) -> Answers {
        let ids: Vec<String> = self.mine(|m| &m.hovers, |c| &c.apps).into_iter().map(|(m, _)| m.id.clone()).filter(|id| self.speaks_three(id, caps::HOVER)).collect();
        let mut a = Answers::default();
        for id in ids {
            let Some((document, need)) = self.manifest(&id).map(|m| (ctx.document(m), ctx.grants(m))) else { continue };
            let q = protocol::Complete { document, at, trigger: None };
            if let Some(t) = self.ask(&id, methods::HOVER, q.to_json(), budget::HOVER, need) {
                a.asks.push((id, t));
            }
        }
        a
    }

    /// The plugins that draw code blocks, each with its languages (API 3).
    pub fn renderers(&self) -> Vec<(&Manifest, &CodeRenderer)> {
        self.mine(|m| &m.codeblocks, |c| &c.apps).into_iter().filter(|(m, _)| self.speaks_three(&m.id, caps::CODEBLOCKS)).collect()
    }

    /// The plugin that draws code blocks of `language` (in small letters), when one is on.
    pub fn renderer(&self, language: &str) -> Option<(&Manifest, &CodeRenderer)> {
        let lang = language.trim().to_lowercase();
        if lang.is_empty() {
            return None;
        }
        self.mine(|m| &m.codeblocks, |c| &c.apps).into_iter().find(|(m, c)| c.languages.contains(&lang) && self.speaks_three(&m.id, caps::CODEBLOCKS))
    }

    /// Asks the plugin that draws `language`'s code blocks for this one's view (API 3, 2 s). Its
    /// answer goes to [code_view]. None when no plugin on draws the language.
    pub fn codeblock(&mut self, language: &str, text: &str, file: Option<&Path>) -> Option<Ticket> {
        let id = self.renderer(language)?.0.id.clone();
        let q = protocol::CodeBlock { language: language.trim().to_lowercase(), text: text.to_string(), file: file.map(|f| f.to_string_lossy().into_owned()) };
        self.ask(&id, methods::CODEBLOCK, q.to_json(), budget::CODEBLOCK, Vec::new())
    }

    /// The plugins that give notes more links, and more tags (API 3).
    pub fn link_providers(&self) -> Vec<(&Manifest, &Provider)> {
        self.mine(|m| &m.link_providers, |c| &c.apps).into_iter().filter(|(m, _)| self.speaks_three(&m.id, caps::LINKS)).collect()
    }

    pub fn tag_providers(&self) -> Vec<(&Manifest, &Provider)> {
        self.mine(|m| &m.tag_providers, |c| &c.apps).into_iter().filter(|(m, _)| self.speaks_three(&m.id, caps::TAGS)).collect()
    }

    /// Asks the providers for the links (`tags`: false) or tags in `ctx`'s document (API 3, 2 s
    /// each). Answers read with [protocol::Links::from_json] and [protocol::Tags::from_json].
    pub fn provide(&mut self, ctx: &Context, tags: bool) -> Answers {
        let ids: Vec<String> = if tags { self.tag_providers() } else { self.link_providers() }.into_iter().map(|(m, _)| m.id.clone()).collect();
        let mut a = Answers::default();
        for id in ids {
            let Some((document, need)) = self.manifest(&id).map(|m| (ctx.document(m), ctx.grants(m))) else { continue };
            if let Some(t) = self.ask(&id, if tags { methods::TAGS } else { methods::LINKS }, json!({"document": document.to_json()}), budget::PROVIDE, need) {
                a.asks.push((id, t));
            }
        }
        a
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
            let Some(m) = self.manifest(id).cloned() else { return Ticket::ready(Err(t!("plugin-off").into())) };
            return match filter_command(self.sandbox, &m, &f.filter, ctx, &self.state.env(id)) {
                Ok(c) => crate::filter::run_command(c, f.filter[0].clone(), text, FORMAT),
                Err(e) => Ticket::ready(Err(e)),
            };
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
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A plugin's `open` is taken only where it really leads: not through `..`, and not through
    /// a link that leaves the folder.
    #[test]
    fn inside_follows_dots_and_links() {
        let t = std::env::temp_dir().join(format!("rivet-ext-inside-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        let (vault, other) = (t.join("vault"), t.join("other"));
        std::fs::create_dir_all(vault.join("sub")).unwrap();
        std::fs::create_dir_all(&other).unwrap();
        std::fs::write(vault.join("sub/note.md"), "a").unwrap();
        std::fs::write(other.join("secret"), "b").unwrap();
        std::os::unix::fs::symlink(other.join("secret"), vault.join("link.md")).unwrap();
        let within = [vault.as_path()];
        assert_eq!(inside(&vault.join("sub/note.md"), &within), Some(vault.join("sub/note.md")));
        assert_eq!(inside(&vault.join("sub/../sub/note.md"), &within), vault.join("sub/note.md").canonicalize().ok());
        assert_eq!(inside(&vault.join("../other/secret"), &within), None);
        assert_eq!(inside(&vault.join("link.md"), &within), None);
        assert_eq!(inside(&other.join("secret"), &within), None);
        assert_eq!(inside(&vault.join("gone.md"), &within), None);
        assert_eq!(inside(&other.join("secret"), &[vault.as_path(), other.as_path()]), Some(other.join("secret")));
        assert_eq!(inside(&vault.join("sub/note.md"), &[]), None);
        let _ = std::fs::remove_dir_all(&t);
    }
}
