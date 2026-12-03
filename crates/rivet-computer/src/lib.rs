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

use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

pub mod mcp;

/// The image every computer is made from, built on this desktop.
pub const IMAGE: &str = "localhost/rivet-computer:1";
const CONTAINERFILE: &str = include_str!("../Containerfile");
/// The Rivet's home folder inside its computer, kept in its volume.
pub const HOME: &str = "/home/rivet";
/// Where the person's shared folder appears inside the computer.
pub const SHARED: &str = "/home/rivet/Shared";
/// What to install when there is no container runtime, in a sentence for the window.
pub const MISSING: &str = "Install Podman to give Rivets computers of their own.";
const SEP: char = '\u{1f}';
/// The most a tool call's output keeps, from its end.
const OUTPUT_LIMIT: usize = 30_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Podman,
    Docker,
}

/// The container runtime on this desktop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Runtime {
    pub kind: Kind,
    pub program: PathBuf,
}

impl Runtime {
    /// Podman when it answers, else a Docker whose daemon answers. None without either.
    pub fn detect() -> Option<Runtime> {
        let podman = Runtime { kind: Kind::Podman, program: "podman".into() };
        if podman.quiet(&["--version"]) {
            return Some(podman);
        }
        let docker = Runtime { kind: Kind::Docker, program: "docker".into() };
        docker.quiet(&["info", "--format", "{{.ServerVersion}}"]).then_some(docker)
    }

    /// "Podman" or "Docker", for a sentence.
    pub fn name(&self) -> &'static str {
        match self.kind {
            Kind::Podman => "Podman",
            Kind::Docker => "Docker",
        }
    }

    fn command(&self) -> Command {
        let mut c = Command::new(&self.program);
        c.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        c
    }

    fn quiet(&self, args: &[&str]) -> bool {
        self.command().args(args).output().is_ok_and(|o| o.status.success())
    }

    fn text(&self, args: &[&str]) -> Result<String, String> {
        let out = self.command().args(args).output().map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { MISSING.to_string() } else { format!("{} couldn't be run: {e}", self.name()) })?;
        if out.status.success() { Ok(String::from_utf8_lossy(&out.stdout).trim().to_string()) } else { Err(String::from_utf8_lossy(&out.stderr).trim().to_string()) }
    }

    /// Builds [IMAGE] when this desktop doesn't have it yet.
    pub fn ensure_image(&self) -> Result<(), String> {
        if self.quiet(&["image", "inspect", IMAGE]) {
            return Ok(());
        }
        let dir = std::env::temp_dir().join(format!("rivet-computer-build-{}", std::process::id()));
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let file = dir.join("Containerfile");
        std::fs::write(&file, CONTAINERFILE).map_err(|e| e.to_string())?;
        let built = self.text(&["build", "-t", IMAGE, "-f", &file.to_string_lossy(), &dir.to_string_lossy()]);
        let _ = std::fs::remove_dir_all(&dir);
        built.map(|_| ()).map_err(|e| format!("The Rivet computer image couldn't be built. {}", last_line(&e)))
    }
}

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
    /// The home folder's size limit. Checked after each tool call rather than enforced by the
    /// volume, which neither runtime can cap without root.
    pub disk_gb: u32,
    /// The internet, on by default.
    pub network: bool,
    /// Programs listening on this desktop (its localhost), off by default.
    pub host: bool,
    pub shared: Option<Shared>,
}

/// A folder of the person's that the Rivet sees at [SHARED].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shared {
    pub path: PathBuf,
    pub writable: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { on: false, cpus: 2, memory_mb: 2048, disk_gb: 10, network: true, host: false, shared: None }
    }
}

impl Settings {
    /// Refuses a shared folder that is kept from AI, or holds one: the Rivet would read it
    /// through its computer. The error is a sentence naming the folder.
    pub fn check_shared(&self) -> Result<(), String> {
        match self.shared.as_ref().and_then(|s| rivet_xdg::ai::kept_from_ai(&s.path)) {
            Some(off) => Err(hidden_from_ai(&off)),
            None => Ok(()),
        }
    }

    /// on, cpus, memory, disk, network, host, shared folder, writable: one record, the fields
    /// joined by a unit separator.
    pub fn record(&self) -> String {
        let flag = |b: bool| if b { "1" } else { "0" }.to_string();
        let (path, writable) = self.shared.as_ref().map(|s| (s.path.to_string_lossy().to_string(), s.writable)).unwrap_or_default();
        [flag(self.on), self.cpus.to_string(), self.memory_mb.to_string(), self.disk_gb.to_string(), flag(self.network), flag(self.host), path, flag(writable)].join(&SEP.to_string())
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
        }
    }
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

/// One Rivet's computer.
#[derive(Clone, Debug)]
pub struct Computer {
    pub runtime: Runtime,
    pub rivet: String,
    pub settings: Settings,
}

impl Computer {
    pub fn new(runtime: Runtime, rivet: &str, settings: Settings) -> Computer {
        Computer { runtime, rivet: rivet.to_string(), settings }
    }

    pub fn name(&self) -> String {
        format!("rivet-computer-{}", self.rivet)
    }

    pub fn volume(&self) -> String {
        format!("rivet-computer-{}-home", self.rivet)
    }

    pub fn state(&self) -> State {
        match self.runtime.text(&["inspect", "--type", "container", "--format", "{{.State.Running}}", &self.name()]) {
            Ok(s) if s == "true" => State::Awake,
            Ok(_) => State::Asleep,
            Err(_) => State::None,
        }
    }

    /// How the container is made: its limits, its volume, its network and the shared folder.
    pub fn create_args(&self) -> Vec<String> {
        let s = &self.settings;
        let mut a: Vec<String> = vec!["create".into(), "--name".into(), self.name(), "--hostname".into(), self.rivet.clone(), "--label".into(), format!("rivet.computer={}", self.rivet), "--label".into(), format!("rivet.computer.settings={}", self.made_from()), "--init".into()];
        a.extend(["--memory".into(), format!("{}m", s.memory_mb), "--memory-swap".into(), format!("{}m", s.memory_mb), "--cpus".into(), format!("{}", s.cpus), "--pids-limit".into(), "1024".into()]);
        for cap in ["NET_RAW", "MKNOD", "AUDIT_WRITE", "SYS_CHROOT"] {
            a.extend(["--cap-drop".into(), cap.into()]);
        }
        a.extend(["--security-opt".into(), "no-new-privileges".into()]);
        let home = if self.runtime.kind == Kind::Podman { ":Z" } else { "" };
        a.extend(["-v".into(), format!("{}:{HOME}{home}", self.volume())]);
        a.extend(["--network".into(), self.network()]);
        if s.network && s.host && self.runtime.kind == Kind::Docker {
            a.extend(["--add-host".into(), "host.docker.internal:host-gateway".into()]);
        }
        if let Some(shared) = &s.shared {
            let mode = match (shared.writable, self.runtime.kind) {
                (true, Kind::Podman) => "rw,z",
                (false, Kind::Podman) => "ro,z",
                (true, Kind::Docker) => "rw",
                (false, Kind::Docker) => "ro",
            };
            a.extend(["-v".into(), format!("{}:{SHARED}:{mode}", shared.path.display())]);
        }
        a.extend([IMAGE.into(), "sleep".into(), "infinity".into()]);
        a
    }

    /// The settings a container is made with, as a label: when they change, the next wake
    /// makes the container again. The home folder's volume stays.
    fn made_from(&self) -> String {
        self.settings.record().replace(SEP, ",")
    }

    fn network(&self) -> String {
        let s = &self.settings;
        match (s.network, self.runtime.kind) {
            (false, _) => "none".into(),
            // pasta reaches the desktop's localhost only through an address mapped to it: none
            // here, or host.containers.internal (169.254.1.2) when the person allows it.
            (true, Kind::Podman) => (if s.host { "pasta:--no-map-gw,--map-host-loopback,169.254.1.2" } else { "pasta:--no-map-gw" }).into(),
            (true, Kind::Docker) => "bridge".into(),
        }
    }

    /// Makes the computer if it isn't there, and starts it if it sleeps.
    pub fn wake(&self) -> Result<(), String> {
        if let Err(e) = self.settings.check_shared() {
            let _ = self.sleep();
            return Err(e);
        }
        let start = || self.runtime.text(&["start", &self.name()]).map(|_| ()).map_err(|e| format!("This Rivet's computer couldn't start. {}", last_line(&e)));
        let state = self.state();
        if state != State::None && self.runtime.text(&["inspect", "--type", "container", "--format", "{{index .Config.Labels \"rivet.computer.settings\"}}", &self.name()]).ok().as_deref() != Some(self.made_from().as_str()) {
            self.runtime.text(&["rm", "-f", &self.name()]).map_err(|e| format!("This Rivet's computer couldn't be made again with its new settings. {}", last_line(&e)))?;
            return self.wake();
        }
        match state {
            State::Awake => Ok(()),
            State::Asleep => start(),
            State::None => {
                self.runtime.text(&["--version"])?;
                self.runtime.ensure_image()?;
                let args = self.create_args();
                let args: Vec<&str> = args.iter().map(String::as_str).collect();
                self.runtime.text(&args).map_err(|e| format!("This Rivet's computer couldn't be made. {}", last_line(&e)))?;
                start()
            }
        }
    }

    /// Stops the computer. Its files and what was installed stay.
    pub fn sleep(&self) -> Result<(), String> {
        if self.state() != State::Awake {
            return Ok(());
        }
        self.runtime.text(&["stop", "-t", "3", &self.name()]).map(|_| ())
    }

    /// Removes the computer and its home folder. The shared folder is the person's and stays.
    pub fn remove(&self) -> Result<(), String> {
        let _ = self.runtime.text(&["rm", "-f", &self.name()]);
        if self.runtime.quiet(&["volume", "inspect", &self.volume()]) {
            self.runtime.text(&["volume", "rm", "-f", &self.volume()])?;
        }
        Ok(())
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
        self.wake()?;
        let name = self.name();
        let mut args: Vec<&str> = vec!["exec", "-i", "-w", HOME];
        for (k, _) in env {
            args.extend(["-e", k.as_str()]);
        }
        args.push(name.as_str());
        args.extend_from_slice(argv);
        Command::new(&self.runtime.program)
            .args(&args)
            .envs(env.iter().map(|(k, v)| (k, v)))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { MISSING.to_string() } else { format!("{} couldn't be run: {e}", self.runtime.name()) })
    }

    /// [Computer::exec] with environment variables set for that one program. Each value goes to
    /// the runtime in its own environment and is passed on by name (`-e NAME`), so it's never
    /// on a command line.
    pub fn exec_with(&self, argv: &[&str], input: Option<&[u8]>, env: &[(String, String)], limit: Duration) -> Result<Ran, String> {
        self.wake()?;
        let secs = limit.as_secs().max(1).to_string();
        let name = self.name();
        let mut args: Vec<&str> = vec!["exec", "-i", "-w", HOME];
        for (k, _) in env {
            args.extend(["-e", k.as_str()]);
        }
        args.extend([name.as_str(), "timeout", "-k", "5", &secs]);
        args.extend_from_slice(argv);
        let mut child = Command::new(&self.runtime.program)
            .args(&args)
            .envs(env.iter().map(|(k, v)| (k, v)))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { MISSING.to_string() } else { format!("{} couldn't be run: {e}", self.runtime.name()) })?;
        let mut stdin = child.stdin.take();
        let bytes = input.map(<[u8]>::to_vec).unwrap_or_default();
        let writer = std::thread::spawn(move || {
            if let Some(s) = stdin.as_mut() {
                let _ = s.write_all(&bytes);
            }
        });
        let (tx, rx) = mpsc::channel();
        let mut out = child.stdout.take();
        let mut err = child.stderr.take();
        std::thread::spawn(move || {
            let err_reader = std::thread::spawn(move || {
                let mut e = Vec::new();
                if let Some(s) = err.as_mut() {
                    let _ = s.read_to_end(&mut e);
                }
                e
            });
            let mut o = Vec::new();
            if let Some(s) = out.as_mut() {
                let _ = s.read_to_end(&mut o);
            }
            let _ = tx.send((o, err_reader.join().unwrap_or_default()));
        });
        let waited = rx.recv_timeout(limit + Duration::from_secs(15));
        let _ = writer.join();
        let Ok((o, e)) = waited else {
            let _ = child.kill();
            let _ = child.wait();
            return Ok(Ran { code: None, output: String::new() });
        };
        let status = child.wait().map_err(|e| e.to_string())?;
        let code = status.code().filter(|c| *c != 124 && *c != 137);
        let mut text = String::from_utf8_lossy(&o).to_string();
        let e = String::from_utf8_lossy(&e);
        if !e.trim().is_empty() {
            if !text.is_empty() && !text.ends_with('\n') {
                text.push('\n');
            }
            text.push_str(&e);
        }
        Ok(Ran { code, output: tail(&text, OUTPUT_LIMIT) })
    }

    /// A shell command, run with bash in the home folder.
    pub fn run(&self, command: &str, limit: Duration) -> Result<Ran, String> {
        self.exec(&["bash", "-lc", command], None, limit)
    }

    /// The home folder's size in megabytes.
    pub fn home_mb(&self) -> Option<u64> {
        let ran = self.exec(&["du", "-sxm", HOME], None, Duration::from_secs(60)).ok()?;
        ran.output.split_whitespace().next()?.parse().ok()
    }

    /// A login shell in this computer, for a terminal: the program and its arguments.
    pub fn shell_command(&self) -> Vec<String> {
        vec![self.runtime.program.to_string_lossy().to_string(), "exec".into(), "-it".into(), "-w".into(), HOME.into(), self.name(), "bash".into(), "-l".into()]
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
        self.runtime.text(&["cp", &format!("{}:{HOME}/{file}", self.name()), &dest.to_string_lossy()])?;
        Ok(dest)
    }

    /// Where the home folder is on this desktop, to show the Rivet's files.
    pub fn home_on_disk(&self) -> Option<PathBuf> {
        let p = PathBuf::from(self.runtime.text(&["volume", "inspect", "--format", "{{.Mountpoint}}", &self.volume()]).ok()?);
        p.exists().then_some(p)
    }
}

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

fn last_line(text: &str) -> String {
    text.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("").trim().to_string()
}

fn tail(text: &str, limit: usize) -> String {
    if text.len() <= limit {
        return text.to_string();
    }
    let mut start = text.len() - limit;
    while !text.is_char_boundary(start) {
        start += 1;
    }
    format!("[earlier output left out]\n{}", &text[start..])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn podman() -> Runtime {
        Runtime { kind: Kind::Podman, program: "podman".into() }
    }

    #[test]
    fn a_computer_wont_start_with_a_folder_hidden_from_ai() {
        let root = std::env::temp_dir().join(format!("rivet-computer-ai-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let vault = root.join("Notes/Work");
        std::fs::create_dir_all(&vault).unwrap();
        rivet_xdg::ai::mark(&vault, true).unwrap();
        let none = Runtime { kind: Kind::Podman, program: "rivet-no-such-runtime".into() };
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
    fn settings_round_trip_and_bad_fields_keep_their_defaults() {
        let s = Settings { on: true, cpus: 3, memory_mb: 4096, disk_gb: 20, network: false, host: true, shared: Some(Shared { path: "/home/a/Projects/site".into(), writable: true }) };
        assert_eq!(Settings::parse(&s.record()), s);
        assert_eq!(Settings::parse(""), Settings::default());
        let odd = Settings::parse("1\u{1f}lots\u{1f}-3");
        assert_eq!((odd.on, odd.cpus, odd.memory_mb), (true, 2, 2048));
    }

    #[test]
    fn a_computer_gets_limits_its_own_volume_and_no_folder_of_the_desktop() {
        let c = Computer::new(podman(), "ada", Settings { on: true, ..Settings::default() });
        let a = c.create_args().join(" ");
        for want in ["--name rivet-computer-ada", "--memory 2048m", "--memory-swap 2048m", "--cpus 2", "--pids-limit 1024", "--security-opt no-new-privileges", "-v rivet-computer-ada-home:/home/rivet:Z", "--network pasta:--no-map-gw"] {
            assert!(a.contains(want), "{want} in {a}");
        }
        assert_eq!(a.matches(" -v ").count(), 1, "only its own volume is mounted");
        assert!(!a.contains("--privileged") && !a.contains("--cap-add"));
    }

    #[test]
    fn the_network_and_the_shared_folder_follow_the_settings() {
        let args = |s: Settings| Computer::new(podman(), "kai", s).create_args().join(" ");
        assert!(args(Settings { network: false, ..Settings::default() }).contains("--network none"));
        assert!(args(Settings { host: true, ..Settings::default() }).contains("--network pasta:--no-map-gw,--map-host-loopback,169.254.1.2"));
        assert!(args(Settings { shared: Some(Shared { path: "/home/a/site".into(), writable: false }), ..Settings::default() }).contains("-v /home/a/site:/home/rivet/Shared:ro,z"));
        let docker = Computer::new(Runtime { kind: Kind::Docker, program: "docker".into() }, "kai", Settings { host: true, shared: Some(Shared { path: "/home/a/site".into(), writable: true }), ..Settings::default() });
        let a = docker.create_args().join(" ");
        assert!(a.contains("-v /home/a/site:/home/rivet/Shared:rw") && a.contains("-v rivet-computer-kai-home:/home/rivet ") && a.contains("--network bridge") && a.contains("--add-host host.docker.internal:host-gateway"), "{a}");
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
    fn long_output_keeps_its_end() {
        let t = tail(&"é".repeat(40_000), 30_001);
        assert!(t.starts_with("[earlier output left out]\n") && t.ends_with('é'));
    }
}
