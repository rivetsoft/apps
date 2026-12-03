//! Computers on this machine: each one a container, through Podman when it's installed
//! (rootless on Fedora), else Docker. The first provider, and the one a desktop always uses.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use crate::provider::{Made, Provider, Spec, Tagged};
use crate::{HOME, IMAGE, MISSING, OUTPUT_LIMIT, Ran, SEP, SHARED, State, last_line, tail};

const CONTAINERFILE: &str = include_str!("../Containerfile");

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
    /// Another machine's Podman, reached over its socket, instead of this machine's own: a
    /// server in a container makes its Rivets' computers beside itself on the machine it runs on.
    pub socket: Option<PathBuf>,
}

impl Runtime {
    /// This machine's own runtime, run as `program`.
    pub fn new(kind: Kind, program: &str) -> Runtime {
        Runtime { kind, program: program.into(), socket: None }
    }

    /// The Podman that answers on `socket`, through `podman-remote` when it's installed, else
    /// `podman`. Err is a sentence saying what's wrong: no socket there, no program, or no answer.
    pub fn at_socket(socket: &Path) -> Result<Runtime, String> {
        if !socket.exists() {
            return Err(format!("There's no Podman socket at {}.", socket.display()));
        }
        let mut last = "Install podman-remote to reach the Podman socket.".to_string();
        for program in ["podman-remote", "podman"] {
            let runtime = Runtime { kind: Kind::Podman, program: program.into(), socket: Some(socket.to_path_buf()) };
            match runtime.text(&["info", "--format", "{{.Host.Security.Rootless}}"]) {
                Ok(_) => return Ok(runtime),
                Err(e) if e != MISSING => last = format!("Podman doesn't answer on {}. {}", socket.display(), last_line(&e)),
                Err(_) => {}
            }
        }
        Err(last)
    }

    /// Whether the Podman on the socket runs without root. None when it can't be asked.
    pub fn rootless(&self) -> Option<bool> {
        self.text(&["info", "--format", "{{.Host.Security.Rootless}}"]).ok().map(|r| r == "true")
    }

    /// The program with what reaches the socket, when there is one.
    fn program(&self) -> Command {
        let mut c = Command::new(&self.program);
        if let Some(socket) = &self.socket {
            c.arg("--remote").env("CONTAINER_HOST", format!("unix://{}", socket.display()));
        }
        c
    }

    /// Podman when it answers, else a Docker whose daemon answers. None without either.
    pub fn detect() -> Option<Runtime> {
        let podman = Runtime::new(Kind::Podman, "podman");
        if podman.quiet(&["--version"]) {
            return Some(podman);
        }
        let docker = Runtime::new(Kind::Docker, "docker");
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
        let mut c = self.program();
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

/// The provider that keeps computers on this machine, in [Runtime]'s containers. A computer
/// is one container with its home folder in one volume, the container's name and `-home`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Local {
    pub runtime: Runtime,
}

impl Local {
    pub fn new(runtime: Runtime) -> Local {
        Local { runtime }
    }

    /// The container's name: `rivet-computer-RIVET` on a desktop, and with a server,
    /// `rivet-computer-SERVER.RIVET`, so two servers' Rivets of one name never share one.
    pub fn id(server: &str, rivet: &str) -> String {
        if server.is_empty() { format!("rivet-computer-{rivet}") } else { format!("rivet-computer-{server}.{rivet}") }
    }

    fn volume(id: &str) -> String {
        format!("{id}-home")
    }

    /// How the container is made: its limits, its volume, its network and the shared folder.
    pub fn create_args(&self, spec: &Spec) -> Vec<String> {
        let s = &spec.settings;
        let id = Local::id(&spec.server, &spec.rivet);
        let mut a: Vec<String> = vec!["create".into(), "--name".into(), id.clone(), "--hostname".into(), spec.rivet.clone(), "--label".into(), format!("rivet.computer={}", spec.rivet), "--label".into(), format!("rivet.computer.settings={}", made_from(spec)), "--init".into()];
        if !spec.server.is_empty() {
            a.extend(["--label".into(), format!("rivet.computer.server={}", spec.server)]);
        }
        a.extend(["--memory".into(), format!("{}m", s.memory_mb), "--memory-swap".into(), format!("{}m", s.memory_mb), "--cpus".into(), format!("{}", s.cpus), "--pids-limit".into(), "1024".into()]);
        for cap in ["NET_RAW", "MKNOD", "AUDIT_WRITE", "SYS_CHROOT"] {
            a.extend(["--cap-drop".into(), cap.into()]);
        }
        a.extend(["--security-opt".into(), "no-new-privileges".into()]);
        let home = if self.runtime.kind == Kind::Podman { ":Z" } else { "" };
        a.extend(["-v".into(), format!("{}:{HOME}{home}", Local::volume(&id))]);
        a.extend(["--network".into(), self.network(spec)]);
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

    fn network(&self, spec: &Spec) -> String {
        let s = &spec.settings;
        match (s.network, self.runtime.kind) {
            (false, _) => "none".into(),
            // pasta reaches the desktop's localhost only through an address mapped to it: none
            // here, or host.containers.internal (169.254.1.2) when the person allows it.
            (true, Kind::Podman) => (if s.host { "pasta:--no-map-gw,--map-host-loopback,169.254.1.2" } else { "pasta:--no-map-gw" }).into(),
            (true, Kind::Docker) => "bridge".into(),
        }
    }

    fn missing(&self, e: std::io::Error) -> String {
        if e.kind() == std::io::ErrorKind::NotFound { MISSING.to_string() } else { format!("{} couldn't be run: {e}", self.runtime.name()) }
    }
}

/// The settings a container is made with, as a label: when they change, the next wake makes
/// the container again. The home folder's volume stays.
fn made_from(spec: &Spec) -> String {
    spec.settings.record().replace(SEP, ",")
}

impl Provider for Local {
    fn name(&self) -> &'static str {
        self.runtime.name()
    }

    fn id_for(&self, spec: &Spec) -> Option<String> {
        Some(Local::id(&spec.server, &spec.rivet))
    }

    fn create(&self, spec: &Spec) -> Result<Made, String> {
        let id = Local::id(&spec.server, &spec.rivet);
        let mut state = self.status(&id);
        if state != State::None && self.runtime.text(&["inspect", "--type", "container", "--format", "{{index .Config.Labels \"rivet.computer.settings\"}}", &id]).ok().as_deref() != Some(made_from(spec).as_str()) {
            self.runtime.text(&["rm", "-f", &id]).map_err(|e| format!("This Rivet's computer couldn't be made again with its new settings. {}", last_line(&e)))?;
            state = self.status(&id);
        }
        if state == State::None {
            self.runtime.text(&["--version"])?;
            self.runtime.ensure_image()?;
            let args = self.create_args(spec);
            let args: Vec<&str> = args.iter().map(String::as_str).collect();
            self.runtime.text(&args).map_err(|e| format!("This Rivet's computer couldn't be made. {}", last_line(&e)))?;
            state = State::Asleep;
        }
        Ok(Made { id, state })
    }

    fn start(&self, id: &str) -> Result<(), String> {
        self.runtime.text(&["start", id]).map(|_| ()).map_err(|e| format!("This Rivet's computer couldn't start. {}", last_line(&e)))
    }

    fn stop(&self, id: &str) -> Result<(), String> {
        self.runtime.text(&["stop", "-t", "3", id]).map(|_| ())
    }

    fn status(&self, id: &str) -> State {
        match self.runtime.text(&["inspect", "--type", "container", "--format", "{{.State.Running}}", id]) {
            Ok(s) if s == "true" => State::Awake,
            Ok(_) => State::Asleep,
            Err(_) => State::None,
        }
    }

    fn exec(&self, id: &str, argv: &[&str], input: Option<&[u8]>, env: &[(String, String)], limit: Duration) -> Result<Ran, String> {
        let secs = limit.as_secs().max(1).to_string();
        let name = id.to_string();
        let mut args: Vec<&str> = vec!["exec", "-i", "-w", HOME];
        for (k, _) in env {
            args.extend(["-e", k.as_str()]);
        }
        args.extend([name.as_str(), "timeout", "-k", "5", &secs]);
        args.extend_from_slice(argv);
        let mut child = self.runtime.program().args(&args).envs(env.iter().map(|(k, v)| (k, v))).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| self.missing(e))?;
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

    fn delete(&self, id: &str) -> Result<(), String> {
        let _ = self.runtime.text(&["rm", "-f", id]);
        let volume = Local::volume(id);
        if self.runtime.quiet(&["volume", "inspect", &volume]) {
            self.runtime.text(&["volume", "rm", "-f", &volume])?;
        }
        Ok(())
    }

    fn list_tagged(&self, server: &str) -> Result<Vec<Tagged>, String> {
        let names = self.runtime.text(&["ps", "-a", "--filter", "label=rivet.computer", "--format", "{{.Names}}"])?;
        let mut tagged = Vec::new();
        for id in names.lines().map(str::trim).filter(|n| !n.is_empty()) {
            // One that went away since the listing is left out.
            let Ok(labels) = self.runtime.text(&["inspect", "--type", "container", "--format", "{{index .Config.Labels \"rivet.computer\"}}\t{{index .Config.Labels \"rivet.computer.server\"}}\t{{.State.Running}}", id]) else { continue };
            let mut p = labels.split('\t');
            let (rivet, of, running) = (p.next().unwrap_or(""), p.next().unwrap_or(""), p.next().unwrap_or(""));
            if of == server && !rivet.is_empty() {
                tagged.push(Tagged { id: id.to_string(), rivet: rivet.to_string(), state: if running == "true" { State::Awake } else { State::Asleep } });
            }
        }
        tagged.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(tagged)
    }

    fn spawn(&self, id: &str, argv: &[&str], env: &[(String, String)]) -> Result<Child, String> {
        let mut args: Vec<&str> = vec!["exec", "-i", "-w", HOME];
        for (k, _) in env {
            args.extend(["-e", k.as_str()]);
        }
        args.push(id);
        args.extend_from_slice(argv);
        self.runtime.program().args(&args).envs(env.iter().map(|(k, v)| (k, v))).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|e| self.missing(e))
    }

    fn shell_command(&self, id: &str) -> Vec<String> {
        vec![self.runtime.program.to_string_lossy().to_string(), "exec".into(), "-it".into(), "-w".into(), HOME.into(), id.into(), "bash".into(), "-l".into()]
    }

    fn copy_out(&self, id: &str, file: &str, to: &Path) -> Result<(), String> {
        self.runtime.text(&["cp", &format!("{id}:{HOME}/{file}"), &to.to_string_lossy()]).map(|_| ())
    }

    fn home_on_disk(&self, id: &str) -> Option<PathBuf> {
        let p = PathBuf::from(self.runtime.text(&["volume", "inspect", "--format", "{{.Mountpoint}}", &Local::volume(id)]).ok()?);
        p.exists().then_some(p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Settings, Shared};

    fn podman() -> Runtime {
        Runtime::new(Kind::Podman, "podman")
    }

    fn spec(rivet: &str, settings: Settings) -> Spec {
        Spec { server: String::new(), rivet: rivet.into(), settings }
    }

    #[test]
    fn a_computer_gets_limits_its_own_volume_and_no_folder_of_the_desktop() {
        let a = Local::new(podman()).create_args(&spec("ada", Settings { on: true, ..Settings::default() })).join(" ");
        for want in ["--name rivet-computer-ada", "--memory 2048m", "--memory-swap 2048m", "--cpus 2", "--pids-limit 1024", "--security-opt no-new-privileges", "-v rivet-computer-ada-home:/home/rivet:Z", "--network pasta:--no-map-gw"] {
            assert!(a.contains(want), "{want} in {a}");
        }
        assert_eq!(a.matches(" -v ").count(), 1, "only its own volume is mounted");
        assert!(!a.contains("--privileged") && !a.contains("--cap-add"));
    }

    #[test]
    fn the_network_and_the_shared_folder_follow_the_settings() {
        let args = |s: Settings| Local::new(podman()).create_args(&spec("kai", s)).join(" ");
        assert!(args(Settings { network: false, ..Settings::default() }).contains("--network none"));
        assert!(args(Settings { host: true, ..Settings::default() }).contains("--network pasta:--no-map-gw,--map-host-loopback,169.254.1.2"));
        assert!(args(Settings { shared: Some(Shared { path: "/home/a/site".into(), writable: false }), ..Settings::default() }).contains("-v /home/a/site:/home/rivet/Shared:ro,z"));
        let docker = Local::new(Runtime::new(Kind::Docker, "docker")).create_args(&spec("kai", Settings { host: true, shared: Some(Shared { path: "/home/a/site".into(), writable: true }), ..Settings::default() }));
        let a = docker.join(" ");
        assert!(a.contains("-v /home/a/site:/home/rivet/Shared:rw") && a.contains("-v rivet-computer-kai-home:/home/rivet ") && a.contains("--network bridge") && a.contains("--add-host host.docker.internal:host-gateway"), "{a}");
    }

    #[test]
    fn a_servers_computer_carries_its_tag_and_a_desktops_carries_none() {
        let local = Local::new(podman());
        let desktop = local.create_args(&spec("ada", Settings::default())).join(" ");
        assert!(desktop.contains("--name rivet-computer-ada ") && !desktop.contains("rivet.computer.server"), "{desktop}");
        let server = Spec { server: "home".into(), ..spec("ada", Settings::default()) };
        let a = local.create_args(&server).join(" ");
        for want in ["--name rivet-computer-home.ada ", "--hostname ada ", "--label rivet.computer=ada ", "--label rivet.computer.server=home ", "-v rivet-computer-home.ada-home:/home/rivet:Z"] {
            assert!(a.contains(want), "{want} in {a}");
        }
        assert_eq!(local.id_for(&server).as_deref(), Some("rivet-computer-home.ada"));
    }
}
