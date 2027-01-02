//! A Rivet's own computer: a container on this desktop that the Rivet works in, with a shell,
//! files and the web, and none of the person's home, sign-ins or other Rivets.
//!
//! The engine (claude, codex or grok) stays on the desktop with its built-in tools off. It gets
//! one tool server, [mcp::serve], whose tools run inside the Rivet's container. So the engine's
//! sign-in never enters the container, and nothing the Rivet runs touches the desktop.
//!
//! Each Rivet's computer is one container, `rivet-computer-RIVET`, with its home folder in one
//! volume, `rivet-computer-RIVET-home`. Both are made the first time it wakes, from [IMAGE],
//! which is built here from the Containerfile beside this crate. It runs with capped memory,
//! CPU and processes, no added privileges, and no folder of the desktop's except the one the
//! person shares. It sleeps (stops) when idle and wakes (starts) on the next tool call.
//!
//! Podman is used when it's installed (rootless on Fedora), else Docker. With neither, Rivets
//! have no computers and the window says what to install.
//!
//! Where a computer runs is a [Provider]: [Local] is the containers above, [boat::Boat] a
//! machine at Boat that a server's owner pays for, and [Computer] does everything through one,
//! so a computer somewhere else is another provider and nothing more.
//!
//! What a computer is made from is an [Image]: the plain one above, or the image with the Rivet
//! apps ([image]), which a desktop uses only once it has it and a server pulls.

#![forbid(unsafe_code)]

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub mod boat;
pub mod fake;
pub mod fake_boat;
pub mod files;
pub mod image;
pub mod incus;
mod local;
pub mod mcp;
pub mod provider;
pub mod terminal;
pub mod view;

pub use image::Image;
pub use local::{Kind, Local, Runtime};
pub use provider::{Provider, Spec};

/// The plain image, built on this machine: what a computer is made from when the image with the
/// Rivet apps isn't here.
/// Its tag goes up when the Containerfile beside this crate changes, so it's built again.
pub const IMAGE: &str = "localhost/rivet-computer:3";
/// The Rivet's home folder inside its computer, kept in its volume.
pub const HOME: &str = "/home/rivet";
/// Where the person's shared folder appears inside the computer.
pub const SHARED: &str = "/home/rivet/Shared";
/// What to install when there is no container runtime, in a sentence for the window.
pub const MISSING: &str = "Install Podman to give Rivets computers of their own.";
pub(crate) const SEP: char = '\u{1f}';
/// The most a tool call's output keeps, from its end.
pub(crate) const OUTPUT_LIMIT: usize = 30_000;
/// The most a program in a computer may print, both its streams together, before it's stopped.
/// Only the end of it is kept ([OUTPUT_LIMIT]); this keeps a program that prints without end
/// from keeping the machine that reads it busy forever.
pub(crate) const PRINT_MAX: u64 = 64 * 1024 * 1024;
/// What a tool call's output ends with when the program was stopped for printing past [PRINT_MAX].
pub const PRINTED_TOO_MUCH: &str = "[stopped: it printed more than 64 MB]";
/// What a tool call's output starts with when only its end was kept.
const LEFT_OUT: &str = "[earlier output left out]";

/// Why a folder can't be shared: it is, or holds, `folder`, which is hidden from AI.
pub fn hidden_from_ai(folder: &Path) -> String {
    format!("{} is hidden from AI, so it can't be shared with a Rivet's computer. Turn AI on for it, or share another folder.", folder.display())
}

/// A Rivet's computer settings. Off by default, and then nothing changes for that Rivet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    pub on: bool,
    pub cpus: u32,
    pub memory_mb: u32,
    /// The home folder's size limit. Neither runtime can cap a volume without root, so it's
    /// checked while a tool call runs, after it, and now and then while the computer is awake,
    /// and a computer over it is stopped ([Computer::stop_if_over]).
    pub disk_gb: u32,
    /// The internet, on by default.
    pub network: bool,
    /// Programs listening on this desktop (its localhost), off by default.
    pub host: bool,
    pub shared: Option<Shared>,
    /// The computer's tools the person blocked, by the names the engine sees (`run`,
    /// `notes_write_note`). Empty by default: every tool is allowed. Only the person changes it;
    /// no tool a Rivet has writes it. An entry can also stand for a whole group
    /// ([Settings::whole]): `notes_` blocks every Rivet Notes tool, ones Notes gets later included.
    pub blocked: Vec<String>,
}

/// The entry in [Settings::blocked] that blocks all of the computer's own tools (run, read_file,
/// write_file, screenshot), ones it gets later included.
pub const OWN_TOOLS: &str = "-own";
/// The entry in [Settings::blocked] that blocks all of the screen tools ([mcp::SCREEN_TOOLS]),
/// ones the screen gets later included.
pub const SCREEN_GROUP: &str = "-screen";
/// The entry in [Settings::blocked] that blocks all of the web browser's tools
/// ([mcp::BROWSER_TOOLS]), ones the browser gets later included. It's the front of their names.
pub const BROWSER_GROUP: &str = "browser_";

/// A folder of the person's that the Rivet sees at [SHARED].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shared {
    pub path: PathBuf,
    pub writable: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { on: false, cpus: 2, memory_mb: 2048, disk_gb: 10, network: true, host: false, shared: None, blocked: Vec::new() }
    }
}

impl Settings {
    /// Refuses a shared folder that is kept from AI, or holds one: the Rivet would read it
    /// through its computer. The error is a sentence naming the folder.
    pub fn check_shared(&self) -> Result<(), String> {
        let Some(shared) = &self.shared else { return Ok(()) };
        if let Some(off) = rivet_xdg::ai::kept_from_ai(&shared.path) {
            return Err(hidden_from_ai(&off));
        }
        if let Some(own) = riveting_folders().into_iter().find(|f| shared.path.starts_with(f)) {
            return Err(format!("{} is where Riveting keeps its settings, so it can't be shared with a Rivet's computer. Share another folder.", own.display()));
        }
        Ok(())
    }

    /// Whether the person blocked this tool, by its name or by turning its whole group off.
    pub fn blocks(&self, tool: &str) -> bool {
        let whole = Settings::whole(tool);
        self.blocked.iter().any(|t| t == tool || *t == whole)
    }

    /// The entry that blocks the whole group a tool is in: `notes_` for a Rivet Notes tool,
    /// [SCREEN_GROUP] for a screen tool, and [OWN_TOOLS] for one of the computer's own. With it, a
    /// tool the group gets later starts off.
    pub fn whole(tool: &str) -> String {
        if mcp::SCREEN_TOOLS.contains(&tool) {
            return SCREEN_GROUP.to_string();
        }
        if tool.starts_with(BROWSER_GROUP) {
            return BROWSER_GROUP.to_string();
        }
        let apps = image::apps();
        let app = apps.iter().map(mcp::prefix).find(|p| tool.strip_prefix(p).is_some_and(|rest| rest.starts_with('_')));
        app.map(|p| format!("{p}_")).unwrap_or_else(|| OWN_TOOLS.to_string())
    }

    /// on, cpus, memory, disk, network, host, shared folder, writable, then the blocked tools
    /// when there are any: one record, the fields joined by a unit separator.
    pub fn record(&self) -> String {
        let flag = |b: bool| if b { "1" } else { "0" }.to_string();
        let (path, writable) = self.shared.as_ref().map(|s| (s.path.to_string_lossy().to_string(), s.writable)).unwrap_or_default();
        let mut fields = vec![flag(self.on), self.cpus.to_string(), self.memory_mb.to_string(), self.disk_gb.to_string(), flag(self.network), flag(self.host), path, flag(writable)];
        if !self.blocked.is_empty() {
            fields.push(self.blocked.join(","));
        }
        fields.join(&SEP.to_string())
    }

    /// The settings in a record. A field that's missing or unreadable keeps its default.
    pub fn parse(record: &str) -> Settings {
        let d = Settings::default();
        let p: Vec<&str> = record.split(SEP).collect();
        let flag = |i: usize, or: bool| p.get(i).filter(|v| !v.is_empty()).map(|v| *v == "1").unwrap_or(or);
        let shared = p.get(6).filter(|v| !v.is_empty()).map(|v| Shared { path: PathBuf::from(v), writable: flag(7, false) });
        Settings {
            on: flag(0, d.on),
            cpus: p.get(1).and_then(|v| v.parse().ok()).unwrap_or(d.cpus).clamp(1, 64),
            memory_mb: p.get(2).and_then(|v| v.parse().ok()).unwrap_or(d.memory_mb).clamp(256, 262_144),
            disk_gb: p.get(3).and_then(|v| v.parse().ok()).unwrap_or(d.disk_gb).clamp(1, 4096),
            network: flag(4, d.network),
            host: flag(5, d.host),
            shared,
            blocked: p.get(8).map(|v| v.split(',').filter(|t| tool_name(t)).map(str::to_string).collect()).unwrap_or_default(),
        }
    }
}

/// Where Riveting keeps the person's choices about Rivets, this computer's settings among them.
/// A Rivet's computer never reaches them: they can't be shared, and a shared folder that holds
/// them has them covered inside the computer, so no Rivet can change what it's allowed.
pub fn riveting_folders() -> Vec<PathBuf> {
    vec![rivet_xdg::places::data_home().join("riveting"), rivet_xdg::places::config_home().join("riveting")]
}

/// Whether `name` can be an MCP tool's name: 1 to 64 letters, digits, `_` and `-`.
pub fn tool_name(name: &str) -> bool {
    (1..=64).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// Whether a computer is there, and running.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// Never made, or removed.
    None,
    Asleep,
    Awake,
}

/// What a command printed and how it ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ran {
    /// The exit status. None when it was stopped for taking too long.
    pub code: Option<i32>,
    /// Standard output and error together, the end kept when long.
    pub output: String,
}

/// Why a computer isn't awake.
enum Trouble {
    /// A sentence already, for whoever asked.
    Said(String),
    /// It couldn't be made or started, with the runtime's own line.
    Start(String),
}

/// One Rivet's computer, at the provider that runs it.
#[derive(Clone, Debug)]
pub struct Computer {
    provider: Arc<dyn Provider>,
    /// The server that owns it. Empty on a desktop.
    server: String,
    pub rivet: String,
    pub settings: Settings,
    image: Image,
    /// The provider's id for it, once it's known.
    id: Arc<Mutex<Option<String>>>,
    /// Whether its version was checked since it last woke.
    checked: Arc<Mutex<bool>>,
    /// How the last try to make or start it went ([Computer::last_start]).
    last_start: Arc<Mutex<Option<Result<(), String>>>>,
    /// The Rivet apps' tools, as [mcp] found them since it last woke.
    pub(crate) app_tools: Arc<Mutex<Option<Vec<serde_json::Value>>>>,
    /// Where [mcp] saves the tools it lists ([mcp::Listed]), if anywhere.
    pub(crate) listed: Option<PathBuf>,
    /// Where [mcp] leaves what the Rivet sends into its conversation ([mcp::SEND]), and the
    /// biggest file it takes, in bytes. None: the Rivet has no such tool.
    pub(crate) outbox: Option<(PathBuf, u64)>,
}

impl Computer {
    /// A Rivet's computer on this desktop, in a container.
    pub fn new(runtime: Runtime, rivet: &str, settings: Settings) -> Computer {
        Computer::at(Arc::new(Local::new(runtime)), "", rivet, settings, None)
    }

    /// A Rivet's computer at a provider, made by `server`. `id` is the provider's id for it
    /// when it was made before and the provider doesn't name its computers itself.
    /// It's made from the image with the Rivet apps when that's already at the provider, else the
    /// plain one; [Computer::with_image] chooses another.
    pub fn at(provider: Arc<dyn Provider>, server: &str, rivet: &str, settings: Settings, id: Option<String>) -> Computer {
        let spec = Spec { server: server.to_string(), rivet: rivet.to_string(), settings, image: Image::when_here() };
        let id = id.or_else(|| provider.id_for(&spec));
        Computer { provider, server: spec.server, rivet: spec.rivet, settings: spec.settings, image: spec.image, id: Arc::new(Mutex::new(id)), checked: Arc::default(), last_start: Arc::default(), app_tools: Arc::default(), listed: None, outbox: None }
    }

    /// The same Rivet's computer, made from another image: its next tool call checks its version.
    pub fn with_image(&self, image: Image) -> Computer {
        Computer { image, checked: Arc::default(), app_tools: Arc::default(), ..self.clone() }
    }

    /// The same Rivet's computer, saving the tools it lists at `path` ([mcp::load_list]), or
    /// nowhere.
    pub fn listing_to(self, path: Option<PathBuf>) -> Computer {
        Computer { listed: path, ..self }
    }

    /// The same Rivet's computer, whose Rivet can send files into the conversation it's answering
    /// ([mcp::SEND]): each is copied out of the computer into the folder `outbox` on this machine,
    /// `max` bytes at most, for the program that runs the conversation to take ([mcp::sent]).
    /// The Rivet never names the folder or the conversation.
    pub fn sending_to(self, outbox: Option<(PathBuf, u64)>) -> Computer {
        Computer { outbox, ..self }
    }

    /// The same Rivet's computer with other settings: the next wake makes it again from them.
    pub fn with_settings(&self, settings: Settings) -> Computer {
        Computer { settings, ..self.clone() }
    }

    fn spec(&self) -> Spec {
        Spec { server: self.server.clone(), rivet: self.rivet.clone(), settings: self.settings.clone(), image: self.image.clone() }
    }

    /// The Rivet apps this computer has, as far as it's known without making or waking it.
    pub fn apps(&self) -> Vec<image::App> {
        if self.provider.has_rivet_apps(&self.spec()) { image::apps() } else { Vec::new() }
    }

    /// Whether this computer has a screen: the headless desktop its screen tools drive, which
    /// comes with the image with the Rivet apps. Known without making or waking it.
    pub fn has_screen(&self) -> bool {
        !image::session().is_empty() && self.provider.has_rivet_apps(&self.spec())
    }

    /// Whether this computer has a web browser, which comes with the screen in the image with
    /// the Rivet apps. Known without making or waking it.
    pub fn has_browser(&self) -> bool {
        image::browser().is_some() && self.has_screen()
    }

    /// Take Over: a person drives this computer's screen, and the Rivet's tools wait
    /// until they hand it back. Only the program that runs the computer calls this, for the
    /// person; no tool can. The mark is a file in this machine's runtime folder, which the
    /// computer can't reach, so the tool server sees it from another process too, and it's
    /// gone after a restart.
    ///
    /// The mark is a lease: it lasts [TAKE_OVER_LEASE] after the last `take_over(true)`, so the
    /// program holding it calls it again while the person is there, and a program that ends
    /// without handing back never leaves the Rivet waiting for long.
    pub fn take_over(&self, on: bool) -> Result<(), String> {
        self.mark("taken-over", on)
    }

    /// Whether a person has taken over this computer's screen, within the lease.
    pub fn taken_over(&self) -> bool {
        self.marked("taken-over")
    }

    /// A person is watching this computer's screen on this machine, so the tool server leaves
    /// it awake ([mcp::serve]) however long the Rivet has left it alone. A lease like
    /// [Computer::take_over]: the program showing the screen calls it again while it shows it,
    /// and one that ends without saying so keeps the computer awake for [TAKE_OVER_LEASE] at most.
    pub fn watching(&self, on: bool) -> Result<(), String> {
        self.mark("watched", on)
    }

    /// Whether a person is watching this computer's screen, within the lease.
    pub fn watched(&self) -> bool {
        self.marked("watched")
    }

    /// Leaves or removes a mark for this computer: a file in this machine's runtime folder.
    fn mark(&self, what: &str, on: bool) -> Result<(), String> {
        let file = self.mark_file(what);
        if !on {
            return match std::fs::remove_file(&file) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
                _ => Ok(()),
            };
        }
        if let Some(dir) = file.parent() {
            use std::os::unix::fs::DirBuilderExt;
            std::fs::DirBuilder::new().recursive(true).mode(0o700).create(dir).map_err(|e| e.to_string())?;
        }
        std::fs::write(&file, b"").map_err(|e| e.to_string())
    }

    /// Whether a mark was left or renewed within [TAKE_OVER_LEASE].
    fn marked(&self, what: &str) -> bool {
        std::fs::metadata(self.mark_file(what)).and_then(|m| m.modified()).is_ok_and(|at| at.elapsed().unwrap_or_default() < TAKE_OVER_LEASE)
    }

    /// Named by the server and the Rivet, which are known before the provider's id is, and which
    /// no two computers share.
    fn mark_file(&self, what: &str) -> PathBuf {
        let runtime = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).unwrap_or_else(|| std::env::temp_dir().join(format!("rivet-computer-{}", std::env::var("USER").unwrap_or_default())));
        let name: String = Local::id(&self.server, &self.rivet).chars().map(|c| if c.is_ascii_alphanumeric() || "-_.".contains(c) { c } else { '_' }).collect();
        runtime.join("rivet-computer").join(what).join(name)
    }

    /// The provider's id for this computer. None until it's made, at a provider that picks
    /// the id: keep it then, and give it to [Computer::at] the next time.
    pub fn id(&self) -> Option<String> {
        self.id.lock().ok()?.clone()
    }

    pub fn provider(&self) -> &Arc<dyn Provider> {
        &self.provider
    }

    /// A name for this computer that's safe in a path.
    pub fn name(&self) -> String {
        self.id().unwrap_or_else(|| Local::id(&self.server, &self.rivet))
    }

    pub fn state(&self) -> State {
        self.id().map(|id| self.provider.status(&id)).unwrap_or(State::None)
    }

    /// Makes the computer if it isn't there, and starts it if it sleeps. The first time after
    /// it wakes, checks its version too, and the apps' tools are found again. Returns its id.
    /// Err is a sentence for the Rivet. When the computer couldn't be made or started, it says
    /// so plainly and who needs to look, with the runtime's own line after it.
    pub(crate) fn woken(&self) -> Result<String, String> {
        self.rouse().map_err(|trouble| match trouble {
            Trouble::Said(e) => e,
            Trouble::Start(line) => {
                let who = if self.server.is_empty() { "Tell the person that it needs a look on their computer." } else { "Tell the person that their server's owner needs to look at it." };
                format!("Your computer couldn't start. {who} {} said: {line}", self.provider.name())
            }
        })
    }

    fn rouse(&self) -> Result<String, Trouble> {
        if let Err(e) = self.settings.check_shared() {
            let _ = self.sleep();
            return Err(Trouble::Said(e));
        }
        let mut checked = self.checked.lock().unwrap_or_else(|e| e.into_inner());
        let made = self.provider.create(&self.spec()).map_err(|e| self.trouble(e))?;
        if let Ok(mut id) = self.id.lock() {
            *id = Some(made.id.clone());
        }
        if made.state != State::Awake {
            self.provider.start(&made.id).map_err(|e| self.trouble(e))?;
            *checked = false;
            if let Ok(mut tools) = self.app_tools.lock() {
                *tools = None;
            }
        }
        let id = if *checked { made.id } else { self.checked_version(&made.id)? };
        *checked = true;
        if let Ok(mut last) = self.last_start.lock() {
            *last = Some(Ok(()));
        }
        Ok(id)
    }

    /// What a provider's failure to make or start this computer is: its runtime's own line,
    /// which is kept, when the provider fails in its own words, else a sentence already. Having
    /// no runtime at all is a sentence of its own.
    fn trouble(&self, e: String) -> Trouble {
        if !self.provider.fails_in_its_own_words() || e == MISSING {
            return Trouble::Said(e);
        }
        if let Ok(mut last) = self.last_start.lock() {
            *last = Some(Err(e.clone()));
        }
        Trouble::Start(e)
    }

    /// How the last try to make or start this computer went, at a provider that fails in its
    /// runtime's own words: Err is what the runtime said, as "Podman said: …", until a start
    /// works. None when nothing was tried yet.
    pub fn last_start(&self) -> Option<Result<(), String>> {
        let last = self.last_start.lock().ok()?.clone()?;
        Some(last.map_err(|line| format!("{} said: {line}", self.provider.name())))
    }

    /// A computer meant to have the Rivet apps reads its [image::VERSION_FILE]. When it holds
    /// another version, or there's none, the provider makes the computer again from the right
    /// image, keeping its home folder. Returns its id, which a provider may have changed.
    fn checked_version(&self, id: &str) -> Result<String, Trouble> {
        if self.image == Image::Plain {
            return Ok(id.to_string());
        }
        let ran = self.provider.read_file(id, image::VERSION_FILE, Duration::from_secs(30)).map_err(Trouble::Said)?;
        if ran.code == Some(0) && ran.output.trim() == image::VERSION {
            return Ok(id.to_string());
        }
        let made = self.provider.reprovision(id, &self.spec()).map_err(|e| self.trouble(e))?;
        if let Ok(mut id) = self.id.lock() {
            *id = Some(made.id.clone());
        }
        if made.state != State::Awake {
            self.provider.start(&made.id).map_err(|e| self.trouble(e))?;
        }
        Ok(made.id)
    }

    /// Makes the computer if it isn't there, and starts it if it sleeps. Err is a sentence for
    /// the person.
    pub fn wake(&self) -> Result<(), String> {
        self.rouse().map(|_| ()).map_err(|trouble| match trouble {
            Trouble::Said(e) => e,
            Trouble::Start(line) => format!("This Rivet's computer couldn't start. {line}"),
        })
    }

    /// Stops the computer. Its files and what was installed stay.
    pub fn sleep(&self) -> Result<(), String> {
        match self.id() {
            Some(id) if self.provider.status(&id) == State::Awake => self.provider.stop(&id),
            _ => Ok(()),
        }
    }

    /// Removes the computer and its home folder. The shared folder is the person's and stays.
    pub fn remove(&self) -> Result<(), String> {
        match self.id() {
            Some(id) => self.provider.delete(&id),
            None => Ok(()),
        }
    }

    /// Runs a program inside the computer, waking it first, with `input` on its standard input.
    /// It's stopped after `limit`.
    pub fn exec(&self, argv: &[&str], input: Option<&[u8]>, limit: Duration) -> Result<Ran, String> {
        self.exec_with(argv, input, &[], limit)
    }

    /// Starts a program inside the computer, waking it first, with these environment variables
    /// passed by name as [Computer::exec_with] does, and its standard input and output piped.
    /// It runs until it ends or the returned child is stopped, as a tool server does.
    pub fn spawn(&self, argv: &[&str], env: &[(String, String)]) -> Result<std::process::Child, String> {
        self.provider.spawn(&self.woken()?, argv, env)
    }

    /// [Computer::spawn] for a program someone follows live, wherever the computer runs
    /// ([Provider::pipe]). Unlike a tool call it never makes or wakes the computer, since
    /// looking at one mustn't start it: one that isn't awake answers [provider::ASLEEP].
    pub fn pipe(&self, argv: &[&str], env: &[(String, String)]) -> Result<provider::Piped, String> {
        let id = match self.id() {
            Some(id) => Some(id).filter(|id| self.provider.status(id) == State::Awake),
            None => self.provider.list_tagged(&self.server)?.into_iter().find(|t| t.rivet == self.rivet && t.state == State::Awake).map(|t| t.id),
        };
        let id = id.ok_or(provider::ASLEEP)?;
        if let Ok(mut known) = self.id.lock() {
            *known = Some(id.clone());
        }
        self.provider.pipe(&id, argv, env)
    }

    /// [Computer::exec] with environment variables set for that one program. Each value goes to
    /// the provider apart from the command, so it's never on a command line.
    pub fn exec_with(&self, argv: &[&str], input: Option<&[u8]>, env: &[(String, String)], limit: Duration) -> Result<Ran, String> {
        self.provider.exec(&self.woken()?, argv, input, env, limit)
    }

    /// A shell command, run with bash in the home folder.
    pub fn run(&self, command: &str, limit: Duration) -> Result<Ran, String> {
        self.exec(&["bash", "-lc", command], None, limit)
    }

    /// A text file's content, waking the computer first. A relative path is from the home folder.
    pub fn read_file(&self, path: &str, limit: Duration) -> Result<Ran, String> {
        self.provider.read_file(&self.woken()?, path, limit)
    }

    /// Writes a file, waking the computer first, making its folders and replacing it if it's there.
    pub fn write_file(&self, path: &str, content: &[u8], limit: Duration) -> Result<Ran, String> {
        self.provider.write_file(&self.woken()?, path, content, limit)
    }

    /// The home folder's size in megabytes, in a computer that is awake: an asleep one isn't
    /// woken to be measured.
    pub fn home_mb(&self) -> Option<u64> {
        let id = self.id().filter(|id| self.provider.status(id) == State::Awake)?;
        let ran = self.provider.exec(&id, &["du", "-sxm", HOME], None, &[], Duration::from_secs(60)).ok()?;
        ran.output.split_whitespace().next()?.parse().ok()
    }

    /// How far over its disk limit the home folder is, in megabytes. None when it's within it,
    /// or the computer is asleep.
    pub fn over_disk(&self) -> Option<u64> {
        let limit = u64::from(self.settings.disk_gb) * 1024;
        self.home_mb().filter(|mb| *mb > limit).map(|mb| mb - limit)
    }

    /// Stops the computer when its home folder is over its disk limit, which also stops whatever
    /// was still writing there. True when it was stopped. Its files stay, and the next tool call
    /// wakes it, so the Rivet can delete some.
    pub fn stop_if_over(&self) -> bool {
        self.over_disk().is_some() && self.sleep().is_ok()
    }

    /// A login shell in this computer, for a terminal: the program and its arguments.
    pub fn shell_command(&self) -> Vec<String> {
        self.provider.shell_command(&self.name())
    }

    /// The files in the home folder, newest first and [FILES_MAX] at most, without hidden files
    /// or folders and without the shared folder, which is the person's own. Runs only in a
    /// computer that is awake: an asleep one isn't woken to be looked at.
    pub fn files(&self) -> Result<Vec<HomeFile>, String> {
        if self.state() != State::Awake {
            return Err("asleep".into());
        }
        let find = format!("find {HOME} -xdev \\( -path {SHARED} -o -name '.*' \\) -prune -o -type f -printf '%T@\\t%s\\t%P\\n' 2>/dev/null | sort -rn | head -n {FILES_MAX}");
        let ran = self.exec(&["bash", "-c", &find], None, Duration::from_secs(20))?;
        if ran.code.is_none() {
            return Err("Listing its files took too long.".into());
        }
        Ok(home_files(&ran.output))
    }

    /// Copies a file from the home folder (a path from [Computer::files]) into the folder `to`,
    /// asleep or awake. Returns the copy.
    pub fn copy_out(&self, file: &str, to: &Path) -> Result<PathBuf, String> {
        if file.is_empty() || file.starts_with('/') || file.split('/').any(|p| p == ".." || p.is_empty()) {
            return Err("That isn't a file in its home folder.".into());
        }
        std::fs::create_dir_all(to).map_err(|e| e.to_string())?;
        let name = file.rsplit('/').next().unwrap_or(file);
        let dest = to.join(name);
        let id = self.id().ok_or("This Rivet has no computer yet.")?;
        self.provider.copy_out(&id, file, &dest)?;
        Ok(dest)
    }

    /// Where the home folder is on this desktop, to show the Rivet's files.
    pub fn home_on_disk(&self) -> Option<PathBuf> {
        self.provider.home_on_disk(&self.id()?)
    }
}

/// How long a take-over lasts after it was last renewed ([Computer::take_over]).
pub const TAKE_OVER_LEASE: Duration = Duration::from_secs(30);

/// The most files [Computer::files] lists.
pub const FILES_MAX: usize = 300;

/// A file in a computer's home folder: its path under the home folder, size in bytes, and when
/// it last changed, in seconds since 1970.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HomeFile {
    pub path: String,
    pub size: u64,
    pub at: u64,
}

/// Reads `find -printf '%T@\t%s\t%P\n'`: newest first, [FILES_MAX] at most. A line that doesn't
/// fit, such as a name with a tab or a line break in it, is left out.
fn home_files(listing: &str) -> Vec<HomeFile> {
    let mut files: Vec<HomeFile> = listing
        .lines()
        .filter_map(|l| {
            let mut p = l.splitn(3, '\t');
            let at = p.next()?.split('.').next()?.parse().ok()?;
            let size = p.next()?.parse().ok()?;
            let path = p.next().filter(|p| !p.is_empty() && !p.contains('\t'))?.to_string();
            Some(HomeFile { path, size, at })
        })
        .collect();
    files.sort_by(|a, b| b.at.cmp(&a.at).then_with(|| a.path.cmp(&b.path)));
    files.truncate(FILES_MAX);
    files
}

/// What the window shows about computers: whether there's a runtime, and each one's state,
/// checked on a thread of its own every few seconds so a frame never waits on Podman.
#[derive(Clone)]
pub struct Watch {
    shared: Arc<Mutex<Seen>>,
}

#[derive(Default)]
struct Seen {
    /// None until the first check.
    runtime: Option<Option<Runtime>>,
    wanted: Vec<String>,
    states: HashMap<String, State>,
}

impl Watch {
    /// Starts checking. `wake` is called when something changed, to draw again.
    pub fn start(wake: impl Fn() + Send + 'static) -> Watch {
        let watch = Watch { shared: Arc::default() };
        let shared = watch.shared.clone();
        std::thread::spawn(move || {
            let runtime = Runtime::detect();
            if let Ok(mut s) = shared.lock() {
                s.runtime = Some(runtime.clone());
            }
            wake();
            let Some(runtime) = runtime else { return };
            loop {
                let wanted = shared.lock().map(|s| s.wanted.clone()).unwrap_or_default();
                let states: HashMap<String, State> = wanted.iter().map(|id| (id.clone(), Computer::new(runtime.clone(), id, Settings::default()).state())).collect();
                let changed = shared.lock().map(|mut s| std::mem::replace(&mut s.states, states.clone()) != states).unwrap_or(false);
                if changed {
                    wake();
                }
                std::thread::sleep(Duration::from_secs(3));
            }
        });
        watch
    }

    /// A watch that only reports what it's given, for screenshots.
    pub fn fixed(runtime: Option<Runtime>, states: &[(&str, State)]) -> Watch {
        let seen = Seen { runtime: Some(runtime), wanted: Vec::new(), states: states.iter().map(|(id, s)| (id.to_string(), *s)).collect() };
        Watch { shared: Arc::new(Mutex::new(seen)) }
    }

    /// The runtime on this desktop. None until the first check, then Some(None) when there's
    /// neither Podman nor Docker.
    pub fn runtime(&self) -> Option<Option<Runtime>> {
        self.shared.lock().ok()?.runtime.clone()
    }

    /// The Rivets whose computers to check.
    pub fn want(&self, ids: Vec<String>) {
        if let Ok(mut s) = self.shared.lock() {
            s.wanted = ids;
        }
    }

    pub fn state(&self, rivet: &str) -> Option<State> {
        self.shared.lock().ok()?.states.get(rivet).copied()
    }
}

pub(crate) fn last_line(text: &str) -> String {
    text.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("").trim().to_string()
}

pub(crate) fn tail(text: &str, limit: usize) -> String {
    if text.len() <= limit {
        return text.to_string();
    }
    let mut start = text.len() - limit;
    while !text.is_char_boundary(start) {
        start += 1;
    }
    format!("{LEFT_OUT}\n{}", &text[start..])
}

/// [tail], said to have left something out even when what's kept fits: the program's own
/// output was already cut while it was read.
pub(crate) fn tail_of_cut(text: &str, limit: usize, cut: bool) -> String {
    let kept = tail(text, limit);
    if cut && !kept.starts_with(LEFT_OUT) { format!("{LEFT_OUT}\n{kept}") } else { kept }
}

/// The next line from a program in a computer, `max` bytes at most with its line break. None at
/// the end, for a line that isn't text, and for one longer than `max`: the stream is then
/// dropped, since what follows can't be trusted to start a line.
pub fn line(from: &mut impl std::io::BufRead, max: usize) -> Option<String> {
    use std::io::{BufRead, Read};
    let mut line = String::new();
    let n = from.by_ref().take(max as u64 + 1).read_line(&mut line).ok()?;
    (n > 0 && n <= max).then_some(line)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn podman() -> Runtime {
        Runtime::new(Kind::Podman, "podman")
    }

    #[test]
    fn a_computer_wont_start_with_a_folder_hidden_from_ai() {
        let root = std::env::temp_dir().join(format!("rivet-computer-ai-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let vault = root.join("Notes/Work");
        std::fs::create_dir_all(&vault).unwrap();
        rivet_xdg::ai::mark(&vault, true).unwrap();
        let none = Runtime::new(Kind::Podman, "rivet-no-such-runtime");
        for shared in [root.clone(), vault.join("Plans")] {
            let c = Computer::new(none.clone(), "ada", Settings { on: true, shared: Some(Shared { path: shared, writable: false }), ..Settings::default() });
            let e = c.wake().unwrap_err();
            assert_eq!(e, format!("{} is hidden from AI, so it can't be shared with a Rivet's computer. Turn AI on for it, or share another folder.", vault.display()));
        }
        rivet_xdg::ai::mark(&vault, false).unwrap();
        let c = Computer::new(none, "ada", Settings { on: true, shared: Some(Shared { path: root.clone(), writable: false }), ..Settings::default() });
        assert!(c.settings.check_shared().is_ok());
        assert!(!c.wake().unwrap_err().contains("hidden from AI"), "with AI on, it goes on to start");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn riveting_s_own_folders_are_never_shared() {
        for own in riveting_folders() {
            for shared in [own.clone(), own.join("rivets")] {
                let s = Settings { on: true, shared: Some(Shared { path: shared, writable: true }), ..Settings::default() };
                assert_eq!(s.check_shared().unwrap_err(), format!("{} is where Riveting keeps its settings, so it can't be shared with a Rivet's computer. Share another folder.", own.display()));
            }
        }
        let home = Settings { on: true, shared: Some(Shared { path: rivet_xdg::places::home(), writable: true }), ..Settings::default() };
        assert!(!home.check_shared().is_err_and(|e| e.contains("where Riveting keeps")), "a folder holding them can be shared, with them covered inside the computer");
    }

    #[test]
    fn a_computer_at_a_provider_is_made_once_started_when_asleep_and_removed() {
        let fake = Arc::new(fake::Fake::new());
        let c = Computer::at(fake.clone(), "home", "ada", Settings { on: true, ..Settings::default() }, None);
        assert_eq!((c.id(), c.state()), (None, State::None), "nothing is made until it's used");
        assert!(c.sleep().is_ok() && c.remove().is_ok() && fake.calls().is_empty(), "and nothing is asked of the provider for a computer that was never made");
        assert_eq!(c.run("ls", Duration::from_secs(5)).unwrap().output, "bash -lc ls");
        let id = c.id().expect("the provider's id is kept");
        assert_eq!(c.state(), State::Awake);
        c.run("pwd", Duration::from_secs(5)).unwrap();
        assert_eq!(fake.calls(), ["create ada".to_string(), format!("start {id}"), format!("read_file {id} /etc/rivet-computer-version"), format!("exec {id} bash -lc ls"), "create ada".to_string(), format!("exec {id} bash -lc pwd")], "an awake computer isn't started or checked again");
        assert_eq!(fake.computers().len(), 1);
        c.sleep().unwrap();
        assert_eq!(c.state(), State::Asleep);
        let again = Computer::at(fake.clone(), "home", "ada", c.settings.clone(), Some(id.clone()));
        assert_eq!(again.state(), State::Asleep, "the kept id finds it again");
        again.write_file("notes.md", b"kept", Duration::from_secs(5)).unwrap();
        let bigger = again.with_settings(Settings { on: true, memory_mb: 4096, ..Settings::default() });
        assert_eq!(bigger.read_file("notes.md", Duration::from_secs(5)).unwrap().output, "kept", "new settings keep the home folder");
        assert_eq!(fake.computer(&id).unwrap().spec.settings.memory_mb, 4096);
        bigger.remove().unwrap();
        assert!(fake.computers().is_empty() && bigger.state() == State::None);
    }

    #[test]
    fn a_folder_hidden_from_ai_never_reaches_a_provider() {
        let root = std::env::temp_dir().join(format!("rivet-computer-ai-fake-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        rivet_xdg::ai::mark(&root, true).unwrap();
        let fake = Arc::new(fake::Fake::new());
        let c = Computer::at(fake.clone(), "home", "ada", Settings { on: true, shared: Some(Shared { path: root.clone(), writable: false }), ..Settings::default() }, None);
        assert!(c.run("ls", Duration::from_secs(5)).unwrap_err().contains("hidden from AI"));
        assert!(fake.calls().is_empty(), "no computer is made with the folder: {:?}", fake.calls());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_provider_that_fails_says_so_and_makes_no_second_computer() {
        let fake = Arc::new(fake::Fake::new());
        let c = Computer::at(fake.clone(), "home", "ada", Settings { on: true, ..Settings::default() }, None);
        fake.lose_next_answer();
        assert!(c.wake().is_err());
        fake.fail_next("start", "It couldn't start.");
        assert_eq!(c.wake().unwrap_err(), "It couldn't start.");
        c.wake().unwrap();
        assert_eq!(fake.computers().len(), 1);
    }

    #[test]
    fn a_computer_that_cant_start_says_so_plainly_with_the_runtimes_line_after() {
        let line = r#"lookup init binary: exec: "catatonit": executable file not found in $PATH"#;
        let fake = Arc::new(fake::Fake::new());
        fake.fails_in_its_own_words();
        let on = Settings { on: true, ..Settings::default() };
        let server = Computer::at(fake.clone(), "home", "ada", on.clone(), None);
        assert_eq!(server.last_start(), None, "nothing was tried yet");
        fake.fail_next("create", line);
        assert_eq!(server.run("ls", Duration::from_secs(5)).unwrap_err(), format!("Your computer couldn't start. Tell the person that their server's owner needs to look at it. Fake said: {line}"));
        assert_eq!(server.last_start(), Some(Err(format!("Fake said: {line}"))));
        fake.fail_next("start", line);
        assert_eq!(server.wake().unwrap_err(), format!("This Rivet's computer couldn't start. {line}"), "a person who wakes it is told in their own words");
        assert!(server.last_start().is_some_and(|l| l.is_err()), "it stays so until a start works");
        server.wake().unwrap();
        assert_eq!(server.last_start(), Some(Ok(())));
        let desktop = Computer::at(fake.clone(), "", "kai", on.clone(), None);
        fake.fail_next("start", line);
        assert_eq!(desktop.read_file("a", Duration::from_secs(5)).unwrap_err(), format!("Your computer couldn't start. Tell the person that it needs a look on their computer. Fake said: {line}"));
        // Having no runtime at all keeps its own sentence, and so does a provider that fails in sentences.
        let none = Computer::at(fake.clone(), "", "mio", on.clone(), None);
        fake.fail_next("create", MISSING);
        assert_eq!((none.wake().unwrap_err().as_str(), none.last_start()), (MISSING, None));
        let sentences = Arc::new(fake::Fake::new());
        let c = Computer::at(sentences.clone(), "home", "ada", on, None);
        sentences.fail_next("start", "Boat has no machine ready right now. Try again in a few minutes.");
        assert_eq!((c.run("ls", Duration::from_secs(5)).unwrap_err().as_str(), c.last_start()), ("Boat has no machine ready right now. Try again in a few minutes.", None));
    }

    fn reprovisions(fake: &fake::Fake) -> usize {
        fake.calls().iter().filter(|c| c.starts_with("reprovision")).count()
    }

    /// A computer the provider made earlier from the Rivet image at version 0, with a note in its
    /// home folder, asleep.
    fn made_at_version_zero(fake: &fake::Fake) -> String {
        fake.image_version("0");
        let id = fake.create(&Spec { server: "home".into(), rivet: "ada".into(), settings: Settings { on: true, ..Settings::default() }, image: Image::when_here() }).unwrap().id;
        fake.start(&id).unwrap();
        fake.write_file(&id, "notes.md", b"kept", Duration::from_secs(5)).unwrap();
        fake.stop(&id).unwrap();
        id
    }

    #[test]
    fn a_computer_on_an_old_version_is_made_again_once_and_keeps_its_files() {
        let fake = Arc::new(fake::Fake::new());
        let id = made_at_version_zero(&fake);
        fake.image_version(image::VERSION);
        let c = Computer::at(fake.clone(), "home", "ada", Settings { on: true, ..Settings::default() }, Some(id.clone()));
        assert_eq!(c.read_file("notes.md", Duration::from_secs(5)).unwrap().output, "kept", "the home folder is kept");
        assert_eq!(reprovisions(&fake), 1);
        assert_eq!(fake.computer(&id).unwrap().files.get(image::VERSION_FILE).map(|v| String::from_utf8_lossy(v).trim().to_string()), Some(image::VERSION.to_string()));
        c.run("ls", Duration::from_secs(5)).unwrap();
        c.sleep().unwrap();
        c.run("ls", Duration::from_secs(5)).unwrap();
        assert_eq!(reprovisions(&fake), 1, "once it's on the right version, waking again leaves it alone");
        assert_eq!(fake.computers().len(), 1);
    }

    #[test]
    fn a_computer_on_the_right_version_or_the_plain_image_is_left_alone() {
        let fake = Arc::new(fake::Fake::new());
        let c = Computer::at(fake.clone(), "home", "ada", Settings { on: true, ..Settings::default() }, None);
        c.run("ls", Duration::from_secs(5)).unwrap();
        c.sleep().unwrap();
        c.run("ls", Duration::from_secs(5)).unwrap();
        assert_eq!(fake.calls().iter().filter(|c| c.starts_with("read_file")).count(), 2, "checked once each time it wakes");
        assert_eq!(reprovisions(&fake), 0);
        let plain = Arc::new(fake::Fake::new());
        Computer::at(plain.clone(), "home", "kai", Settings { on: true, ..Settings::default() }, None).with_image(Image::Plain).run("ls", Duration::from_secs(5)).unwrap();
        assert!(plain.calls().iter().all(|c| !c.starts_with("read_file") && !c.starts_with("reprovision")), "a plain computer has no version: {:?}", plain.calls());
    }

    #[test]
    fn a_provider_that_cant_reprovision_says_so() {
        let fake = Arc::new(fake::Fake::new());
        let id = made_at_version_zero(&fake);
        fake.cant_reprovision();
        let c = Computer::at(fake.clone(), "home", "ada", Settings { on: true, ..Settings::default() }, Some(id.clone()));
        assert_eq!(c.run("ls", Duration::from_secs(5)).unwrap_err(), format!("Your computer has the Rivet apps from another version, and Fake can't update them to version {}. Tell the person.", image::VERSION));
        assert_eq!(fake.computer(&id).unwrap().files.get("/home/rivet/notes.md").map(Vec::as_slice), Some(&b"kept"[..]), "and changes nothing");
        assert_eq!(fake.computers().len(), 1);
    }

    #[test]
    fn settings_round_trip_and_bad_fields_keep_their_defaults() {
        let s = Settings { on: true, cpus: 3, memory_mb: 4096, disk_gb: 20, network: false, host: true, shared: Some(Shared { path: "/home/a/Projects/site".into(), writable: true }), blocked: Vec::new() };
        assert_eq!(Settings::parse(&s.record()), s);
        assert_eq!(s.record().split(SEP).count(), 8, "with nothing blocked, the record is as it was");
        let blocking = Settings { blocked: vec!["run".into(), "notes_write_note".into()], ..s.clone() };
        assert_eq!(Settings::parse(&blocking.record()), blocking);
        assert!(blocking.blocks("notes_write_note") && !blocking.blocks("notes_search"));
        let whole = Settings { blocked: vec!["notes_".into(), OWN_TOOLS.into()], ..s.clone() };
        assert_eq!(Settings::parse(&whole.record()), whole);
        assert_eq!((Settings::whole("notes_search"), Settings::whole("read_file"), Settings::whole("a_tool_of_no_app")), ("notes_".to_string(), OWN_TOOLS.to_string(), OWN_TOOLS.to_string()));
        assert!(whole.blocks("notes_a_tool_notes_gets_later") && whole.blocks("run") && whole.blocks("a_tool_the_computer_gets_later"), "a whole group off covers tools it hasn't seen");
        assert!(!whole.blocks("files_list"));
        assert!(!whole.blocks("click") && !whole.blocks("screen"), "the screen tools are a group of their own, not the computer's own tools");
        assert_eq!((Settings::whole("click"), Settings::whole("run_in_terminal")), (SCREEN_GROUP.to_string(), SCREEN_GROUP.to_string()));
        let screen_off = Settings { blocked: vec![SCREEN_GROUP.into()], ..s.clone() };
        assert_eq!(Settings::parse(&screen_off.record()), screen_off);
        assert!(mcp::SCREEN_TOOLS.iter().all(|t| screen_off.blocks(t)) && !screen_off.blocks("run") && !screen_off.blocks("notes_search"), "the screen's switch covers every screen tool and nothing else");
        assert!(!Settings { blocked: vec!["notes_".into()], ..s.clone() }.blocks("notesearch"), "only a name that starts with the app and an underscore is the app's");
        assert_eq!(Settings::parse(&format!("{}{SEP}run,bad name,{}", s.record(), "x".repeat(65))).blocked, ["run"], "a name that can't be a tool's is dropped");
        assert_eq!(Settings::parse(""), Settings::default());
        let odd = Settings::parse("1\u{1f}lots\u{1f}-3");
        assert_eq!((odd.on, odd.cpus, odd.memory_mb), (true, 2, 2048));
    }

    #[test]
    fn a_home_listing_is_read_newest_first_and_a_path_out_is_checked() {
        let listing = "1764650000.5\t120\tnotes/plan.md\n1764660000.0\t2048\tsite/index.html\nnot a line\n1764640000\tbig\tx\n";
        assert_eq!(home_files(listing), [HomeFile { path: "site/index.html".into(), size: 2048, at: 1764660000 }, HomeFile { path: "notes/plan.md".into(), size: 120, at: 1764650000 }]);
        let many: String = (0..FILES_MAX + 5).map(|i| format!("{i}\t1\tf{i}\n")).collect();
        assert_eq!(home_files(&many).len(), FILES_MAX);
        let c = Computer::new(podman(), "ada", Settings::default());
        let out = std::env::temp_dir();
        for bad in ["", "/etc/passwd", "../../etc/passwd", "notes/../../x", "notes//x"] {
            assert!(c.copy_out(bad, &out).is_err(), "{bad}");
        }
    }

    #[test]
    fn only_a_computer_with_the_rivet_apps_has_a_screen_and_a_person_can_take_it_over() {
        let fake = Arc::new(fake::Fake::new());
        let c = Computer::at(fake.clone(), "home", "live-take-over-test", Settings { on: true, ..Settings::default() }, None);
        assert!(c.has_screen() && !c.with_image(Image::Plain).has_screen());
        assert!(!c.taken_over());
        c.take_over(true).unwrap();
        assert!(c.taken_over() && c.clone().taken_over(), "every handle on the computer sees it");
        let other = Computer::at(fake.clone(), "home", "live-take-over-other", Settings { on: true, ..Settings::default() }, None);
        assert!(!other.taken_over(), "and no other computer");
        c.take_over(false).unwrap();
        c.take_over(false).unwrap();
        assert!(!c.taken_over());
        assert!(fake.calls().is_empty(), "nothing is made or woken for it: {:?}", fake.calls());
    }

    #[test]
    fn a_take_over_nobody_renews_ends_by_itself() {
        let c = Computer::at(Arc::new(fake::Fake::new()), "home", "live-take-over-lease", Settings { on: true, ..Settings::default() }, None);
        c.take_over(true).unwrap();
        let mark = std::fs::OpenOptions::new().write(true).open(c.mark_file("taken-over")).unwrap();
        mark.set_modified(std::time::SystemTime::now() - TAKE_OVER_LEASE - Duration::from_secs(1)).unwrap();
        assert!(!c.taken_over(), "a mark older than the lease no longer holds the screen");
        c.take_over(true).unwrap();
        assert!(c.taken_over(), "renewing it holds the screen again");
        c.take_over(false).unwrap();
    }

    #[test]
    fn a_watched_computer_is_marked_apart_from_a_taken_over_one() {
        let c = Computer::at(Arc::new(fake::Fake::new()), "home", "live-watched", Settings { on: true, ..Settings::default() }, None);
        assert!(!c.watched());
        c.watching(true).unwrap();
        assert!(c.watched() && !c.taken_over(), "watching a screen doesn't take it");
        let mark = std::fs::OpenOptions::new().write(true).open(c.mark_file("watched")).unwrap();
        mark.set_modified(std::time::SystemTime::now() - TAKE_OVER_LEASE - Duration::from_secs(1)).unwrap();
        assert!(!c.watched(), "a viewer that went without saying so stops counting");
        c.watching(true).unwrap();
        c.watching(false).unwrap();
        c.watching(false).unwrap();
        assert!(!c.watched());
    }

    #[test]
    fn long_output_keeps_its_end() {
        let t = tail(&"é".repeat(40_000), 30_001);
        assert!(t.starts_with("[earlier output left out]\n") && t.ends_with('é'));
    }
}
