//! Computers on this machine: each one a container, through Podman when it's installed
//! (rootless on Fedora), else Docker. The first provider, and the one a desktop always uses.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use crate::image::Image;
use crate::provider::{Made, Provider, SETTLE, Spec, Tagged, USER, USER_IDS};
use crate::{HOME, IMAGE, MISSING, OUTPUT_LIMIT, PRINT_MAX, PRINTED_TOO_MUCH, Ran, SEP, SHARED, State, last_line, tail_of_cut};

const CONTAINERFILE: &str = include_str!("../Containerfile");
/// The two files the plain image shares with the one that has the Rivet apps, by the names its
/// Containerfile copies them under.
const SHARED_FILES: [(&str, &str); 2] = [("rivet-computer.sh", include_str!("../image/files/etc/profile.d/rivet-computer.sh")), ("apt-get", include_str!("../image/files/usr/local/bin/apt-get"))];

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

    fn has(&self, image: &str) -> bool {
        self.quiet(&["image", "inspect", image])
    }

    /// Builds [IMAGE] when this desktop doesn't have it yet.
    pub fn ensure_image(&self) -> Result<(), String> {
        if self.has(IMAGE) {
            return Ok(());
        }
        // A folder of this build's own: two computers made at once would otherwise share one, and
        // the first to finish would take it from under the other.
        static BUILDS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!("rivet-computer-build-{}-{}", std::process::id(), BUILDS.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let file = dir.join("Containerfile");
        std::fs::write(&file, CONTAINERFILE).map_err(|e| e.to_string())?;
        for (name, text) in SHARED_FILES {
            std::fs::write(dir.join(name), text).map_err(|e| e.to_string())?;
        }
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

    /// The image a computer for `image` is made from here, pulling or building it when needed:
    /// the Rivet image when it's here, or when it may be pulled and the pull works, else the
    /// plain [IMAGE], built here. A pull that fails is said in the log.
    pub fn image(&self, image: &Image) -> Result<String, String> {
        if let Image::Rivet { name, pull } = image {
            if self.runtime.has(name) {
                return Ok(name.clone());
            }
            if *pull {
                match self.runtime.text(&["pull", "--quiet", name]) {
                    Ok(_) => return Ok(name.clone()),
                    Err(e) => eprintln!("rivet-computer: {name} couldn't be pulled, so computers are made from the plain image, without the Rivet apps. {}", last_line(&e)),
                }
            }
        }
        self.runtime.ensure_image()?;
        Ok(IMAGE.to_string())
    }

    /// Makes the container from `image`, with its home folder's volume as it is.
    fn make(&self, spec: &Spec, image: &str) -> Result<Made, String> {
        let args = self.create_args(spec, image, !self.has_init(image), self.runtime.kind == Kind::Podman && self.runtime.rootless() == Some(true));
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        self.runtime.text(&args).map_err(|e| said(&e))?;
        Ok(Made { id: Local::id(&spec.server, &spec.rivet), state: State::Asleep })
    }

    /// Whether `image` starts its command through an init program of its own, as the images
    /// made here do. Only an image without one, such as one a server's owner names, is given the
    /// runtime's, which the machine may not have.
    fn has_init(&self, image: &str) -> bool {
        let entrypoint = self.runtime.text(&["image", "inspect", "--format", "{{json .Config.Entrypoint}}", image]).unwrap_or_default();
        let first = serde_json::from_str::<Vec<String>>(&entrypoint).ok().and_then(|e| e.into_iter().next()).unwrap_or_default();
        ["tini", "catatonit", "dumb-init"].contains(&first.rsplit('/').next().unwrap_or_default())
    }

    /// How the container is made from `image`: its limits, its volume, its network and the
    /// shared folder. With `init`, the runtime puts its own init program first in it. With
    /// `keep_id`, for a Podman without root, the user in the computer is the person who runs
    /// Podman: a home folder kept from before is already that user's, with nothing to change,
    /// and files in the shared folder stay the person's own.
    pub fn create_args(&self, spec: &Spec, image: &str, init: bool, keep_id: bool) -> Vec<String> {
        let s = &spec.settings;
        let id = Local::id(&spec.server, &spec.rivet);
        let mut a: Vec<String> = vec!["create".into(), "--name".into(), id.clone(), "--hostname".into(), host_name(&spec.rivet), "--label".into(), format!("rivet.computer={}", spec.rivet), "--label".into(), format!("rivet.computer.settings={}", made_from(spec))];
        if init {
            a.push("--init".into());
        }
        if !spec.server.is_empty() {
            a.extend(["--label".into(), format!("rivet.computer.server={}", spec.server)]);
        }
        a.extend(["--memory".into(), format!("{}m", s.memory_mb), "--memory-swap".into(), format!("{}m", s.memory_mb), "--cpus".into(), format!("{}", s.cpus), "--pids-limit".into(), "1024".into()]);
        // SYS_CHROOT stays in the container's set, and only there: no program in the computer
        // holds it, since they run as a plain user that can't gain a capability. What it
        // allows is the chroot call inside a user namespace that user made, which is how the
        // web browser's own sandbox shuts a page in.
        for cap in ["NET_RAW", "MKNOD", "AUDIT_WRITE"] {
            a.extend(["--cap-drop".into(), cap.into()]);
        }
        a.extend(["--security-opt".into(), "no-new-privileges".into()]);
        if keep_id {
            let (uid, gid) = USER_IDS.split_once(':').unwrap_or_default();
            a.extend([format!("--userns=keep-id:uid={uid},gid={gid}"), "--passwd-entry".into(), format!("{USER}:*:$UID:$GID:{USER}:{HOME}:/bin/bash")]);
        }
        let home = if self.runtime.kind == Kind::Podman { ":Z" } else { "" };
        a.extend(["-v".into(), format!("{}:{HOME}{home}", Local::volume(&id))]);
        // The only places outside the home folder a Rivet's programs can write are kept in
        // memory, each to half the computer's, so filling them fills its memory, not the disk.
        let size = (s.memory_mb / 2).max(64);
        for (folder, options) in TMP_FOLDERS {
            a.extend(["--tmpfs".into(), format!("{folder}:{options},size={size}m")]);
        }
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
            // Podman would copy what the folder holds into the cover, where the Rivet could read it.
            let cover = if self.runtime.kind == Kind::Podman { "ro,notmpcopyup" } else { "ro" };
            for inside in covered(&shared.path, &crate::riveting_folders()) {
                a.extend(["--tmpfs".into(), format!("{inside}:{cover}")]);
            }
        }
        a.extend([image.into(), "sleep".into(), "infinity".into()]);
        a
    }

    fn network(&self, spec: &Spec) -> String {
        self.network_for(spec.settings.network, spec.settings.host)
    }

    /// The runtime's network option for a computer. pasta keeps a computer off the host's
    /// localhost unless the person allows it (host.containers.internal, 169.254.1.2), and
    /// nothing more: it connects out from the host's own network, so a computer reaches
    /// whatever the host reaches, its local network and private addresses included, unless the
    /// host's firewall stops the runtime's user there. Docker's bridge is the same.
    fn network_for(&self, network: bool, host: bool) -> String {
        match (network, self.runtime.kind) {
            (false, _) => "none".into(),
            (true, Kind::Podman) => (if host { "pasta:--no-map-gw,--map-host-loopback,169.254.1.2" } else { "pasta:--no-map-gw" }).into(),
            (true, Kind::Docker) => "bridge".into(),
        }
    }

    /// Runs `script` with bash, given `args`, in a throwaway container from `image` (already
    /// here) on the network a computer with its network on gets, and gives what it printed. The
    /// container is removed after, and stopped past `limit`. For checking what that network
    /// reaches.
    pub fn try_network(&self, image: &str, script: &str, args: &[String], limit: Duration) -> Result<Ran, String> {
        static RUNS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let name = format!("rivet-computer-check-{}-{}", std::process::id(), RUNS.fetch_add(1, std::sync::atomic::Ordering::Relaxed));
        let network = self.network_for(true, false);
        let mut a: Vec<&str> = vec!["run", "--rm", "--pull", "never", "--name", &name, "--network", &network, "--memory", "128m", "--pids-limit", "64", "--cap-drop", "NET_RAW", "--security-opt", "no-new-privileges", "--entrypoint", "bash", image, "-c", script, "check"];
        a.extend(args.iter().map(String::as_str));
        let child = self.runtime.command().args(&a).spawn().map_err(|e| self.missing(e))?;
        let ran = finish(child, None, limit)?;
        if ran.code.is_none() {
            let _ = self.runtime.text(&["rm", "--force", &name]);
        }
        Ok(ran)
    }

    fn missing(&self, e: std::io::Error) -> String {
        if e.kind() == std::io::ErrorKind::NotFound { MISSING.to_string() } else { format!("{} couldn't be run: {e}", self.runtime.name()) }
    }
}

/// The runtime's own line for a failure: the last line it printed, without its "Error: ".
fn said(error: &str) -> String {
    let line = last_line(error);
    line.strip_prefix("Error: ").unwrap_or(&line).to_string()
}

/// Waits for a program started with its standard streams piped: writes `input` to it, and
/// gives what it printed, or no exit code when it ran past `limit` and was stopped. Only the
/// end of what it printed is kept as it's read, and a program that prints more than
/// [PRINT_MAX] is stopped there, with no exit code and [PRINTED_TOO_MUCH] after its output.
pub(crate) fn finish(mut child: Child, input: Option<&[u8]>, limit: Duration) -> Result<Ran, String> {
    let mut stdin = child.stdin.take();
    let bytes = input.map(<[u8]>::to_vec).unwrap_or_default();
    let writer = std::thread::spawn(move || {
        if let Some(s) = stdin.as_mut() {
            let _ = s.write_all(&bytes);
        }
    });
    let (tx, rx) = mpsc::channel();
    let printed = Arc::new(AtomicU64::new(0));
    let streams: [Option<Box<dyn Read + Send>>; 2] = [child.stdout.take().map(|s| Box::new(s) as Box<dyn Read + Send>), child.stderr.take().map(|s| Box::new(s) as Box<dyn Read + Send>)];
    for (i, stream) in streams.into_iter().enumerate() {
        let (tx, printed) = (tx.clone(), printed.clone());
        std::thread::spawn(move || {
            let _ = tx.send((i, stream.map(|s| keep_end(s, &printed)).unwrap_or_default()));
        });
    }
    drop(tx);
    let mut deadline = Instant::now() + limit + Duration::from_secs(15);
    let mut got: [Option<Kept>; 2] = [None, None];
    let mut flooded = false;
    while got.iter().any(Option::is_none) {
        let Ok((i, kept)) = rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) else { break };
        if kept.flooded && !flooded {
            flooded = true;
            let _ = child.kill();
            // Once it's stopped, its other stream closes too; it isn't waited on for long.
            deadline = deadline.min(Instant::now() + Duration::from_secs(5));
        }
        got[i] = Some(kept);
    }
    if !flooded && got.iter().any(Option::is_none) {
        let _ = child.kill();
        let _ = child.wait();
        let _ = writer.join();
        return Ok(Ran { code: None, output: String::new() });
    }
    let status = child.wait().map_err(|e| e.to_string())?;
    let _ = writer.join();
    let [o, e] = got.map(Option::unwrap_or_default);
    let code = status.code().filter(|c| *c != 124 && *c != 137 && !flooded);
    let mut text = String::from_utf8_lossy(&o.bytes).to_string();
    let err = String::from_utf8_lossy(&e.bytes);
    if !err.trim().is_empty() {
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str(&err);
    }
    let mut output = tail_of_cut(&text, OUTPUT_LIMIT, o.cut || e.cut);
    if flooded {
        if !output.is_empty() && !output.ends_with('\n') {
            output.push('\n');
        }
        output.push_str(PRINTED_TOO_MUCH);
    }
    Ok(Ran { code, output })
}

/// The end of what one of a program's streams printed.
#[derive(Default)]
struct Kept {
    bytes: Vec<u8>,
    /// Whether anything before it was left out.
    cut: bool,
    /// Whether the program printed past [PRINT_MAX], so reading stopped.
    flooded: bool,
}

/// Reads a stream to its end in pieces, keeping only the last [OUTPUT_LIMIT] bytes or so, and
/// stops once everything the program printed, `printed` counted across its streams, is past
/// [PRINT_MAX].
fn keep_end(mut from: impl Read, printed: &AtomicU64) -> Kept {
    let mut kept = Kept::default();
    let mut piece = vec![0; 64 * 1024];
    loop {
        let n = match from.read(&mut piece) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => break,
        };
        kept.bytes.extend_from_slice(&piece[..n]);
        if kept.bytes.len() > 2 * OUTPUT_LIMIT {
            kept.bytes.drain(..kept.bytes.len() - OUTPUT_LIMIT);
            kept.cut = true;
        }
        if printed.fetch_add(n as u64, Ordering::Relaxed) + n as u64 > PRINT_MAX {
            kept.flooded = true;
            break;
        }
    }
    kept
}

/// The folders outside the home folder that a Rivet's programs may write in, each made a
/// folder in memory ([Local::create_args]), with how it's mounted.
const TMP_FOLDERS: [(&str, &str); 3] = [("/tmp", "rw,exec,nosuid,nodev,mode=1777"), ("/var/tmp", "rw,exec,nosuid,nodev,mode=1777"), ("/run/rivet-computer", "rw,noexec,nosuid,nodev,mode=0700")];

/// The computer's host name, which its terminal's prompt shows: the Rivet's own id, without the
/// server's instance before it, in the letters, digits and hyphens a host name may have. A name
/// that leaves nothing is "computer".
fn host_name(rivet: &str) -> String {
    let own = rivet.rsplit('.').next().unwrap_or_default().to_ascii_lowercase();
    let mut name = String::new();
    for c in own.chars() {
        if c.is_ascii_alphanumeric() {
            name.push(c);
        } else if !name.is_empty() && !name.ends_with('-') {
            name.push('-');
        }
    }
    name.truncate(63);
    let name = name.trim_end_matches('-');
    if name.is_empty() { "computer".into() } else { name.into() }
}

/// The settings a container is made with, as a label: when they change, the next wake makes
/// the container again. The home folder's volume stays.
/// The blocked tools are left out: blocking one never makes the container again. A folder
/// covered in the shared one is in it, so a share that comes to hold one is made again.
fn made_from(spec: &Spec) -> String {
    let s = &spec.settings;
    let mut label = crate::Settings { blocked: Vec::new(), ..s.clone() }.record().replace(SEP, ",");
    // A computer made when programs in it ran as root has no such mark, so it's made again, and
    // so is one made before its writable folders were kept in memory.
    label.push_str(",tmp,user");
    for inside in s.shared.iter().flat_map(|shared| covered(&shared.path, &crate::riveting_folders())) {
        label.push_str(&format!(",{inside}"));
    }
    label
}

/// Where each of `folders` that is inside the shared folder appears in the computer: each is
/// covered with an empty folder there, so the Rivet never sees or changes them.
fn covered(shared: &Path, folders: &[PathBuf]) -> Vec<String> {
    folders.iter().filter(|f| f.is_dir()).filter_map(|f| f.strip_prefix(shared).ok()).filter(|rel| !rel.as_os_str().is_empty()).map(|rel| format!("{SHARED}/{}", rel.display())).collect()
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
        // A newer build of the image came since this computer was made, with Debian's fixes for
        // its packages and its browser: asleep, it's made again from it. Its home folder stays.
        if state == State::Asleep
            && let Image::Rivet { name, pull: true } = &spec.image
            && let (Some(made_from), Some(now)) = (self.runtime.text(&["inspect", "--type", "container", "--format", "{{.Image}}", &id]).ok(), self.runtime.text(&["image", "inspect", "--format", "{{.Id}}", name]).ok())
            && made_from != now
        {
            self.runtime.text(&["rm", "-f", &id]).map_err(|e| format!("This Rivet's computer couldn't be made again from the newer image. {}", last_line(&e)))?;
            state = State::None;
        }
        if state == State::None {
            self.runtime.text(&["--version"])?;
            let image = self.image(&spec.image)?;
            return self.make(spec, &image);
        }
        Ok(Made { id, state })
    }

    fn refresh(&self, image: &Image) -> bool {
        let Image::Rivet { name, pull: true } = image else { return false };
        let id = || self.runtime.text(&["image", "inspect", "--format", "{{.Id}}", name]).ok();
        let Some(before) = id() else { return false };
        self.runtime.text(&["pull", "--quiet", name]).is_ok() && id().is_some_and(|now| now != before)
    }

    fn reprovision(&self, id: &str, spec: &Spec) -> Result<Made, String> {
        let image = self.image(&spec.image)?;
        let made_from = self.runtime.text(&["inspect", "--type", "container", "--format", "{{.Image}}", id]).ok();
        if made_from.is_some() && made_from == self.runtime.text(&["image", "inspect", "--format", "{{.Id}}", &image]).ok() {
            return Ok(Made { id: id.to_string(), state: self.status(id) });
        }
        self.runtime.text(&["rm", "-f", id]).map_err(|e| format!("Your computer couldn't be made again with the Rivet apps at version {}. {}", crate::image::VERSION, last_line(&e)))?;
        self.make(spec, &image)
    }

    fn has_rivet_apps(&self, spec: &Spec) -> bool {
        matches!(&spec.image, Image::Rivet { name, .. } if self.runtime.has(name))
    }

    fn fails_in_its_own_words(&self) -> bool {
        true
    }

    fn start(&self, id: &str) -> Result<(), String> {
        self.runtime.text(&["start", id]).map_err(|e| said(&e))?;
        self.runtime.text(&["exec", "--user", "0:0", id, "sh", "-c", SETTLE]).map(|_| ()).map_err(|e| format!("The computer's home folder couldn't be handed to the user its programs run as. {}", last_line(&e)))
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
        let mut args: Vec<&str> = vec!["exec", "-i", "--user", USER_IDS, "-w", HOME];
        for (k, _) in env {
            args.extend(["-e", k.as_str()]);
        }
        args.extend([name.as_str(), "timeout", "-k", "5", &secs]);
        args.extend_from_slice(argv);
        let child = self.runtime.program().args(&args).envs(env.iter().map(|(k, v)| (k, v))).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| self.missing(e))?;
        finish(child, input, limit)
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
                tagged.push(Tagged { id: id.to_string(), rivet: rivet.to_string(), state: if running == "true" { State::Awake } else { State::Asleep }, stopped_at: None });
            }
        }
        tagged.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(tagged)
    }

    fn spawn(&self, id: &str, argv: &[&str], env: &[(String, String)]) -> Result<Child, String> {
        let mut args: Vec<&str> = vec!["exec", "-i", "--user", USER_IDS, "-w", HOME];
        for (k, _) in env {
            args.extend(["-e", k.as_str()]);
        }
        args.push(id);
        args.extend_from_slice(argv);
        self.runtime.program().args(&args).envs(env.iter().map(|(k, v)| (k, v))).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|e| self.missing(e))
    }

    fn shell_command(&self, id: &str) -> Vec<String> {
        vec![self.runtime.program.to_string_lossy().to_string(), "exec".into(), "-it".into(), "--user".into(), USER_IDS.into(), "-w".into(), HOME.into(), id.into(), "bash".into(), "-l".into()]
    }

    fn copy_out(&self, id: &str, file: &str, to: &Path) -> Result<(), String> {
        let path = format!("{HOME}/{file}");
        if self.status(id) != State::Awake {
            return self.runtime.text(&["cp", &format!("{id}:{path}"), &to.to_string_lossy()]).map(|_| ());
        }
        // A running computer hands the file over itself, as its user. Podman's own copy out of
        // a running computer whose user is mapped to the person's keeps hold of the computer's
        // storage afterwards, and its next start then fails as busy.
        let out = std::fs::File::create(to).map_err(|e| e.to_string())?;
        let done = self.runtime.program().args(["exec", "--user", USER_IDS, id, "sh", "-c", r#"[ -f "$1" ] && [ ! -L "$1" ] && exec cat -- "$1""#, "sh", &path]).stdin(Stdio::null()).stdout(out).stderr(Stdio::piped()).output().map_err(|e| self.missing(e))?;
        if done.status.success() {
            return Ok(());
        }
        let _ = std::fs::remove_file(to);
        let why = last_line(&String::from_utf8_lossy(&done.stderr));
        Err(if why.is_empty() { "It isn't a plain file.".into() } else { why })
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
        Spec { server: String::new(), rivet: rivet.into(), settings, image: Image::when_here() }
    }

    #[test]
    fn a_computer_gets_limits_its_own_volume_and_no_folder_of_the_desktop() {
        let a = Local::new(podman()).create_args(&spec("ada", Settings { on: true, ..Settings::default() }), IMAGE, true, false).join(" ");
        for want in ["--name rivet-computer-ada", "--memory 2048m", "--memory-swap 2048m", "--cpus 2", "--pids-limit 1024", "--security-opt no-new-privileges", "-v rivet-computer-ada-home:/home/rivet:Z", "--network pasta:--no-map-gw"] {
            assert!(a.contains(want), "{want} in {a}");
        }
        assert_eq!(a.matches(" -v ").count(), 1, "only its own volume is mounted");
        assert!(!a.contains("--privileged") && !a.contains("--cap-add"));
    }

    #[test]
    fn a_rivets_programs_run_as_the_plain_user_and_only_setting_up_runs_as_root() {
        let (local, calls) = stand_in("user", &[], false, true);
        let id = Local::id("", "ada");
        local.start(&id).unwrap();
        local.exec(&id, &["id", "-u"], None, &[], Duration::from_secs(5)).unwrap();
        let done = commands(&calls);
        assert_eq!(done[0], format!("start {id}"));
        assert!(done[1].starts_with(&format!("exec --user 0:0 {id} sh -c id -u rivet")) && done[1].contains("-path /home/rivet/Shared -prune") && done[1].ends_with("chown 1000:1000 /home/rivet"), "each start hands the home folder over as root, the shared folder left alone: {done:?}");
        assert_eq!(done[2], format!("exec -i --user 1000:1000 -w /home/rivet {id} timeout -k 5 5 id -u"), "the Rivet's own program");
        assert!(local.shell_command(&id).join(" ").ends_with(&format!("exec -it --user 1000:1000 -w /home/rivet {id} bash -l")), "the person's terminal is the same user");
        let args = |keep_id: bool| local.create_args(&spec("ada", Settings::default()), IMAGE, true, keep_id).join(" ");
        assert!(args(true).contains("--userns=keep-id:uid=1000,gid=1000 --passwd-entry rivet:*:$UID:$GID:rivet:/home/rivet:/bin/bash"), "without root, the user is the person who runs Podman: {}", args(true));
        assert!(!args(false).contains("--userns") && !args(false).contains("--passwd-entry"), "{}", args(false));
        for a in [args(true), args(false)] {
            assert!(["NET_RAW", "MKNOD", "AUDIT_WRITE"].iter().all(|cap| a.contains(&format!("--cap-drop {cap}"))) && !a.contains("SYS_CHROOT") && !a.contains("--cap-add") && !a.contains("--privileged") && a.contains("--security-opt no-new-privileges"), "nothing is added for the user: {a}");
            assert!(a.contains("--label rivet.computer.settings=") && a.contains(",user "), "a computer made before, whose programs ran as root, is made again: {a}");
        }
    }

    #[test]
    fn the_network_and_the_shared_folder_follow_the_settings() {
        let args = |s: Settings| Local::new(podman()).create_args(&spec("kai", s), IMAGE, true, false).join(" ");
        assert!(args(Settings { network: false, ..Settings::default() }).contains("--network none"));
        assert!(args(Settings { host: true, ..Settings::default() }).contains("--network pasta:--no-map-gw,--map-host-loopback,169.254.1.2"));
        assert!(args(Settings { shared: Some(Shared { path: "/home/a/site".into(), writable: false }), ..Settings::default() }).contains("-v /home/a/site:/home/rivet/Shared:ro,z"));
        let docker = Local::new(Runtime::new(Kind::Docker, "docker")).create_args(&spec("kai", Settings { host: true, shared: Some(Shared { path: "/home/a/site".into(), writable: true }), ..Settings::default() }), IMAGE, true, false);
        let a = docker.join(" ");
        assert!(a.contains("-v /home/a/site:/home/rivet/Shared:rw") && a.contains("-v rivet-computer-kai-home:/home/rivet ") && a.contains("--network bridge") && a.contains("--add-host host.docker.internal:host-gateway"), "{a}");
    }

    #[test]
    fn rivetings_folders_in_a_shared_folder_are_covered_and_blocking_a_tool_makes_nothing_again() {
        let root = std::env::temp_dir().join(format!("rivet-computer-covered-{}", std::process::id()));
        let (data, config) = (root.join(".local/share/riveting"), root.join(".config/riveting"));
        std::fs::create_dir_all(&data).unwrap();
        let folders = [data.clone(), config.clone()];
        assert_eq!(covered(&root, &folders), ["/home/rivet/Shared/.local/share/riveting"], "a folder that isn't there yet isn't covered");
        std::fs::create_dir_all(&config).unwrap();
        assert_eq!(covered(&root, &folders).len(), 2);
        assert!(covered(&root.join("site"), &folders).is_empty() && covered(&data, &folders).is_empty(), "a share beside them or one of them covers nothing");
        std::fs::remove_dir_all(&root).unwrap();
        let s = Settings { on: true, ..Settings::default() };
        let blocking = Settings { blocked: vec!["run".into()], ..s.clone() };
        assert_eq!(super::made_from(&spec("ada", blocking.clone())), super::made_from(&spec("ada", s)));
        let a = Local::new(podman()).create_args(&spec("ada", blocking), IMAGE, true, false).join(" ");
        assert!(!a.contains(",run"), "the label leaves the blocked tools out: {a}");
    }

    #[test]
    fn a_servers_computer_carries_its_tag_and_a_desktops_carries_none() {
        let local = Local::new(podman());
        let desktop = local.create_args(&spec("ada", Settings::default()), IMAGE, true, false).join(" ");
        assert!(desktop.contains("--name rivet-computer-ada ") && !desktop.contains("rivet.computer.server"), "{desktop}");
        let server = Spec { server: "home".into(), ..spec("ada", Settings::default()) };
        let a = local.create_args(&server, IMAGE, true, false).join(" ");
        for want in ["--name rivet-computer-home.ada ", "--hostname ada ", "--label rivet.computer=ada ", "--label rivet.computer.server=home ", "-v rivet-computer-home.ada-home:/home/rivet:Z"] {
            assert!(a.contains(want), "{want} in {a}");
        }
        assert_eq!(local.id_for(&server).as_deref(), Some("rivet-computer-home.ada"));
    }

    /// A stand-in for Podman: a script that writes down each command and answers as told. The
    /// images in `here` are on this machine, a pull works when `pulls`, and the container
    /// is there (made from the plain image) when `made`. Returns it and its list of commands.
    fn stand_in(name: &str, here: &[&str], pulls: bool, made: bool) -> (Local, PathBuf) {
        let dir = std::env::temp_dir().join(format!("rivet-computer-podman-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let calls = dir.join("calls");
        let here: String = here.iter().map(|i| format!("  'image inspect {i}') exit 0 ;;\n")).collect();
        let script = format!(
            "#!/bin/sh\necho \"$*\" >> '{}'\ncase \"$*\" in\n  'image inspect --format {{{{json .Config.Entrypoint}}}} registry.example/with-init:1') echo '[\"/usr/bin/tini\",\"--\"]' ;;\n  'image inspect --format {{{{json .Config.Entrypoint}}}} '*) echo null ;;\n  'image inspect --format {{{{.Id}}}} {IMAGE}') echo plain ;;\n  'image inspect --format {{{{.Id}}}} '*) echo rivet ;;\n{here}  'image inspect '*) exit 1 ;;\n  'pull '*) exit {} ;;\n  'inspect --type container --format {{{{.Image}}}} '*) echo plain ;;\n  'inspect '*) [ {} = 1 ] && echo false || exit 1 ;;\nesac\nexit 0\n",
            calls.display(),
            if pulls { 0 } else { 1 },
            u8::from(made)
        );
        let program = dir.join("podman");
        crate::fake::program(&program, &script);
        (Local::new(Runtime::new(Kind::Podman, &program.to_string_lossy())), calls)
    }

    fn commands(calls: &Path) -> Vec<String> {
        std::fs::read_to_string(calls).unwrap_or_default().lines().map(str::to_string).collect()
    }

    fn made_from(calls: &Path) -> Option<String> {
        commands(calls).iter().find(|c| c.starts_with("create ")).map(|c| c.trim_end_matches(" sleep infinity").rsplit(' ').next().unwrap_or_default().to_string())
    }

    #[test]
    fn a_desktop_never_pulls_and_uses_the_rivet_image_only_when_it_has_it() {
        let rivet = crate::image::published();
        let (local, calls) = stand_in("desktop-plain", &[], false, false);
        local.create(&spec("ada", Settings::default())).unwrap();
        assert_eq!(made_from(&calls).as_deref(), Some(IMAGE), "the plain image, as before");
        assert!(commands(&calls).iter().any(|c| c.starts_with(&format!("build -t {IMAGE}"))) && !commands(&calls).iter().any(|c| c.starts_with("pull")), "{:?}", commands(&calls));
        assert!(!local.has_rivet_apps(&spec("ada", Settings::default())));
        let (local, calls) = stand_in("desktop-rivet", &[&rivet], false, false);
        local.create(&spec("ada", Settings::default())).unwrap();
        assert_eq!(made_from(&calls), Some(rivet.clone()), "the Rivet image the person already has");
        assert!(local.has_rivet_apps(&spec("ada", Settings::default())));
        assert!(!commands(&calls).iter().any(|c| c.starts_with("pull") || c.starts_with("build")));
    }

    /// Each build has a folder of its own, so one finishing doesn't take the other's files.
    #[test]
    fn builds_at_the_same_time_dont_share_a_folder() {
        let builders: Vec<_> = (0..8)
            .map(|n| {
                std::thread::spawn(move || {
                    let (local, calls) = stand_in(&format!("together-{n}"), &[], false, false);
                    for _ in 0..20 {
                        local.runtime.ensure_image().unwrap();
                    }
                    commands(&calls).iter().filter(|c| c.starts_with("build ")).map(|c| c.rsplit(' ').next().unwrap_or_default().to_string()).collect::<Vec<_>>()
                })
            })
            .collect();
        let folders: Vec<String> = builders.into_iter().flat_map(|b| b.join().unwrap()).collect();
        let mut once = folders.clone();
        once.sort();
        once.dedup();
        assert_eq!((folders.len(), once.len()), (160, 160), "every build in a folder no other used");
    }

    #[test]
    fn a_server_pulls_the_rivet_image_and_falls_back_to_the_plain_one() {
        let server = |image: Image| Spec { server: "home".into(), image, ..spec("ada", Settings::default()) };
        let (local, calls) = stand_in("server-pull", &[], true, false);
        local.create(&server(Image::pulled(Some("registry.example/computer:7")))).unwrap();
        assert_eq!(made_from(&calls).as_deref(), Some("registry.example/computer:7"));
        assert!(commands(&calls).contains(&"pull --quiet registry.example/computer:7".to_string()));
        let (local, calls) = stand_in("server-offline", &[], false, false);
        local.create(&server(Image::pulled(None))).unwrap();
        assert_eq!(made_from(&calls).as_deref(), Some(IMAGE), "a pull that fails falls back to building the plain image");
        assert!(commands(&calls).contains(&format!("pull --quiet {}", crate::image::published())));
        let (local, calls) = stand_in("plain", &[], true, false);
        local.create(&server(Image::Plain)).unwrap();
        assert_eq!(made_from(&calls).as_deref(), Some(IMAGE));
        assert!(!commands(&calls).iter().any(|c| c.starts_with("pull")));
    }

    #[test]
    fn only_an_image_without_an_init_of_its_own_is_given_the_runtimes() {
        let server = |image: &str| Spec { server: "home".into(), image: Image::pulled(Some(image)), ..spec("ada", Settings::default()) };
        let created = |calls: &Path| commands(calls).into_iter().find(|c| c.starts_with("create ")).unwrap();
        let (local, calls) = stand_in("own-init", &[], true, false);
        local.create(&server("registry.example/with-init:1")).unwrap();
        assert!(!created(&calls).contains("--init"), "the image starts through its own, so the machine needs none: {}", created(&calls));
        let (local, calls) = stand_in("no-init", &[], true, false);
        local.create(&server("registry.example/without:1")).unwrap();
        assert!(created(&calls).contains(" --init "), "{}", created(&calls));
        assert!(local.fails_in_its_own_words());
    }

    #[test]
    fn a_computers_host_name_is_the_rivets_own_name() {
        for (rivet, host) in [("ada", "ada"), ("910bc8ccd4e796fbe4e34226140c3114.nova", "nova"), ("i1.Nova_2 !", "nova-2"), ("i1.zoë", "zo"), ("i1.日本", "computer"), ("i1.--", "computer"), ("", "computer")] {
            assert_eq!(host_name(rivet), host, "{rivet}");
        }
        assert_eq!(host_name(&"a".repeat(80)).len(), 63);
        let local = Local::new(podman());
        let a = local.create_args(&Spec { server: "home".into(), ..spec("910bc8ccd4e796fbe4e34226140c3114.nova", Settings::default()) }, IMAGE, true, false).join(" ");
        assert!(a.contains(" --hostname nova ") && a.contains("--label rivet.computer=910bc8ccd4e796fbe4e34226140c3114.nova "), "{a}");
        // The mark a computer is made again for doesn't hold the host name, so no computer is made again for this.
        assert!(!super::made_from(&spec("910bc8ccd4e796fbe4e34226140c3114.nova", Settings::default())).contains("nova"));
    }

    #[test]
    fn a_pulled_image_is_fetched_again_and_a_sleeping_computer_is_made_again_from_a_newer_build() {
        let (local, calls) = stand_in("refresh-desktop", &[&crate::image::published()], true, true);
        assert!(!local.refresh(&Image::Rivet { name: crate::image::published(), pull: false }) && !local.refresh(&Image::Plain));
        assert!(!commands(&calls).iter().any(|c| c.starts_with("pull")), "an image this machine built or was given is never fetched: {:?}", commands(&calls));
        let name = "registry.example/computer:7";
        let (local, calls) = stand_in("refresh-server", &[name], true, true);
        assert!(!local.refresh(&Image::pulled(Some(name))), "the build this machine has came back");
        assert!(commands(&calls).contains(&format!("pull --quiet {name}")));
        // The stand-in's computer is asleep and was made from another build than the image is now.
        let id = Local::id("home", "ada");
        local.create(&Spec { server: "home".into(), image: Image::pulled(Some(name)), ..spec("ada", Settings::default()) }).unwrap();
        let done = commands(&calls);
        assert!(done.contains(&format!("rm -f {id}")) && !done.iter().any(|c| c.starts_with("volume rm")), "{done:?}");
        assert!(done.iter().find(|c| c.starts_with("create ")).unwrap().contains(&format!("-v {id}-home:/home/rivet:Z")), "made again with the same home folder");
        assert_eq!(made_from(&calls).as_deref(), Some(name));
    }

    #[test]
    fn reprovisioning_makes_the_container_again_only_for_another_image_and_keeps_the_volume() {
        let rivet = crate::image::published();
        let id = Local::id("", "ada");
        let (local, calls) = stand_in("same", &[], false, true);
        assert_eq!(local.reprovision(&id, &spec("ada", Settings::default())).unwrap(), Made { id: id.clone(), state: State::Asleep });
        assert!(!commands(&calls).iter().any(|c| c.starts_with("rm") || c.starts_with("create")), "a desktop without the Rivet image keeps its plain computer as it is: {:?}", commands(&calls));
        let (local, calls) = stand_in("other", &[&rivet], false, true);
        assert_eq!(local.reprovision(&id, &spec("ada", Settings::default())).unwrap(), Made { id: id.clone(), state: State::Asleep });
        let done = commands(&calls);
        assert!(done.contains(&format!("rm -f {id}")) && !done.iter().any(|c| c.starts_with("volume rm")), "{done:?}");
        assert_eq!(made_from(&calls), Some(rivet));
        assert!(done.iter().find(|c| c.starts_with("create ")).unwrap().contains(&format!("-v {id}-home:/home/rivet:Z")), "made again with the same home folder");
    }

    #[test]
    fn the_folders_a_rivet_may_write_outside_its_home_are_kept_in_memory_and_capped() {
        for runtime in [podman(), Runtime::new(Kind::Docker, "docker")] {
            let a = Local::new(runtime).create_args(&spec("ada", Settings { memory_mb: 2048, ..Settings::default() }), IMAGE, true, false).join(" ");
            for want in ["--tmpfs /tmp:rw,exec,nosuid,nodev,mode=1777,size=1024m", "--tmpfs /var/tmp:rw,exec,nosuid,nodev,mode=1777,size=1024m", "--tmpfs /run/rivet-computer:rw,noexec,nosuid,nodev,mode=0700,size=1024m"] {
                assert!(a.contains(want), "{want} in {a}");
            }
        }
        assert!(super::made_from(&spec("ada", Settings::default())).ends_with(",tmp,user"), "a computer made before they were is made again");
    }

    #[test]
    fn a_program_that_prints_without_end_is_stopped_and_only_the_end_of_its_output_is_kept() {
        let child = Command::new("cat").arg("/dev/zero").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        let ran = finish(child, None, Duration::from_secs(120)).unwrap();
        assert_eq!(ran.code, None);
        assert!(ran.output.starts_with("[earlier output left out]\n") && ran.output.ends_with(PRINTED_TOO_MUCH), "{:?}", &ran.output[ran.output.len() - 80..]);
        assert!(ran.output.len() < OUTPUT_LIMIT + 200, "{}", ran.output.len());
        let child = Command::new("sh").args(["-c", "seq 1 100000; echo done >&2"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        let ran = finish(child, None, Duration::from_secs(60)).unwrap();
        assert_eq!(ran.code, Some(0));
        assert!(ran.output.starts_with("[earlier output left out]\n") && ran.output.ends_with("99999\n100000\ndone\n") && ran.output.len() < OUTPUT_LIMIT + 100, "a long output that ends keeps its end, as before");
    }
}
