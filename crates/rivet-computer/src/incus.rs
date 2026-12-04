//! Computers in Incus: each one a system container in one Incus project, or a virtual machine
//! when asked, made and run through the `incus` command as [crate::Local] runs Podman. It's for a
//! server whose owner runs Incus, on the same machine or another. The server reaches Incus as a
//! remote over HTTPS, with a client certificate trusted for that one restricted project, so it
//! can't make a privileged or nested container, attach a folder or device of the machine, or touch
//! another project. [Incus::check] refuses a certificate or project with more power than that.
//!
//! A computer is one instance named `rivet-` and a hash of its server and Rivet, since Incus names
//! allow no dots. Its home folder is a custom volume in the project's storage pool, the instance's
//! name and `-home`, which outlives a stop and the instance being made again. The instance
//! carries `user.rivet.server` and `user.rivet.rivet`, which [Provider::list_tagged] reads, and
//! `user.rivet.settings`, the settings it was last set up with: when they change, its limits are
//! changed in place. Its network is the network device of the project's default profile, which
//! the owner closes to private addresses with a network ACL, or none when the person turns the
//! internet off.
//!
//! It's made from a plain Debian 12 or Ubuntu 24.04 image and gets the Rivet apps from the image's
//! bootstrap.sh the first time it wakes, through [Provider::reprovision], as at Boat.

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::boat::{registry_env, sh_quote};
use crate::image::{self, Image};
use crate::local::finish;
use crate::provider::{Made, Provider, SETTLE, Spec, Tagged, USER_IDS};
use crate::{HOME, Ran, SEP, State, last_line};

/// The instance's config keys that tag it with its server, its Rivet and its settings.
pub const SERVER_KEY: &str = "user.rivet.server";
pub const RIVET_KEY: &str = "user.rivet.rivet";
pub const SETTINGS_KEY: &str = "user.rivet.settings";
/// The image a computer is made from, before bootstrap.sh gives it the Rivet apps.
pub const IMAGE: &str = "images:debian/12";
/// The project the README has the owner make.
pub const PROJECT: &str = "rivet-computers";
const MISSING: &str = "Install the incus command to reach Incus.";
/// The storage drivers that can cap a volume's size. On the others (dir), the home folder's size
/// is checked after each tool call, as on this server.
const SIZED: [&str; 5] = ["btrfs", "zfs", "lvm", "lvmcluster", "ceph"];
const PROCESSES: u32 = 1024;
/// The smallest disk a virtual machine gets, its image's own size.
const VM_DISK_GB: u32 = 10;
/// How long bootstrap.sh may take: it installs packages and fetches the apps.
const BOOTSTRAP_MAX: Duration = Duration::from_secs(20 * 60);
/// The project restrictions that must not be `allow`: each lets a computer reach the machine.
const LOOSE: [&str; 13] = [
    "restricted.containers.privilege",
    "restricted.containers.nesting",
    "restricted.containers.lowlevel",
    "restricted.containers.interception",
    "restricted.virtual-machines.lowlevel",
    "restricted.devices.disk",
    "restricted.devices.gpu",
    "restricted.devices.usb",
    "restricted.devices.pci",
    "restricted.devices.unix-char",
    "restricted.devices.unix-block",
    "restricted.devices.unix-hotplug",
    "restricted.devices.proxy",
];

/// What the project's default profile gives each computer: its storage pool, whether that pool
/// can cap a volume's size, and its network device's name, if it has one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Setup {
    pub pool: String,
    pub sized: bool,
    pub nic: Option<String>,
}

#[derive(Debug)]
pub struct Incus {
    pub program: PathBuf,
    /// The incus command's own folder (INCUS_CONF), with the remote and the client certificate.
    /// None: the command's default.
    conf: Option<PathBuf>,
    /// The remote's name, or empty for the command's default.
    remote: String,
    project: String,
    image: String,
    vm: bool,
    setup: Mutex<Option<Setup>>,
}

impl Incus {
    /// Incus through `program`, at its default remote, in the default project.
    pub fn new(program: &str) -> Incus {
        Incus { program: program.into(), conf: None, remote: String::new(), project: "default".into(), image: IMAGE.into(), vm: false, setup: Mutex::new(None) }
    }

    /// The same, at the remote `remote` that the incus command's folder `conf` names.
    pub fn at(self, conf: &Path, remote: &str) -> Incus {
        Incus { conf: Some(conf.to_path_buf()), remote: remote.into(), ..self }
    }

    pub fn project(self, project: &str) -> Incus {
        Incus { project: project.into(), ..self }
    }

    /// The image computers are made from: `images:debian/12` by default.
    pub fn image(self, image: &str) -> Incus {
        Incus { image: image.into(), ..self }
    }

    /// Virtual machines instead of containers.
    pub fn vm(self, vm: bool) -> Incus {
        Incus { vm, ..self }
    }

    pub fn is_vm(&self) -> bool {
        self.vm
    }

    pub fn project_name(&self) -> &str {
        &self.project
    }

    /// The instance's name: `rivet-` and 16 hex digits of a hash of the server and the Rivet.
    pub fn id(server: &str, rivet: &str) -> String {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for b in server.bytes().chain([0]).chain(rivet.bytes()) {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
        format!("rivet-{h:016x}")
    }

    fn volume(id: &str) -> String {
        format!("{id}-home")
    }

    /// An instance or a pool on the remote, as the incus command names it.
    fn on(&self, name: &str) -> String {
        if self.remote.is_empty() { name.to_string() } else { format!("{}:{name}", self.remote) }
    }

    /// A path of Incus's API on the remote, in the project.
    fn api(&self, path: &str) -> String {
        let join = if path.contains('?') { '&' } else { '?' };
        self.on(&format!("{path}{join}project={}", self.project))
    }

    fn command(&self) -> Command {
        let mut c = Command::new(&self.program);
        if let Some(conf) = &self.conf {
            c.env("INCUS_CONF", conf);
        }
        c
    }

    fn missing(e: std::io::Error) -> String {
        if e.kind() == std::io::ErrorKind::NotFound { MISSING.to_string() } else { format!("Incus couldn't be run: {e}") }
    }

    fn text(&self, args: &[String]) -> Result<String, String> {
        let out = self.command().args(args).stdin(Stdio::null()).output().map_err(Incus::missing)?;
        if out.status.success() { Ok(String::from_utf8_lossy(&out.stdout).trim().to_string()) } else { Err(String::from_utf8_lossy(&out.stderr).trim().trim_start_matches("Error: ").to_string()) }
    }

    /// What the API answers at `path`; None when there's nothing there.
    fn query(&self, path: &str) -> Result<Option<Value>, String> {
        match self.text(&["query".into(), self.api(path)]) {
            Ok(text) => serde_json::from_str(&text).map(Some).map_err(|e| format!("Incus answered something unexpected: {e}")),
            Err(e) if e.to_ascii_lowercase().contains("not found") => Ok(None),
            Err(e) => Err(e),
        }
    }

    fn instance(&self, id: &str) -> Result<Option<Value>, String> {
        self.query(&format!("/1.0/instances/{id}"))
    }

    /// Whether the incus command's folder `conf` already has the remote `remote`.
    pub fn joined(program: &str, conf: &Path, remote: &str) -> bool {
        let out = Command::new(program).env("INCUS_CONF", conf).args(["remote", "list", "--format", "csv"]).stdin(Stdio::null()).output();
        out.is_ok_and(|o| o.status.success() && String::from_utf8_lossy(&o.stdout).lines().any(|l| l.split(',').next().is_some_and(|n| n.trim().trim_end_matches(" (current)") == remote)))
    }

    /// Adds the remote `remote` to the incus command's folder `conf` with a trust token from
    /// `incus config trust add`, which holds the remote's addresses and its certificate's
    /// fingerprint. The command makes the client certificate there. A token works once.
    pub fn join(program: &str, conf: &Path, remote: &str, token: &str) -> Result<(), String> {
        let out = Command::new(program).env("INCUS_CONF", conf).args(["remote", "add", remote, token.trim()]).stdin(Stdio::null()).output().map_err(Incus::missing)?;
        if out.status.success() { Ok(()) } else { Err(last_line(String::from_utf8_lossy(&out.stderr).trim()).trim_start_matches("Error: ").to_string()) }
    }

    /// Checks that what this server was given reaches one restricted project and nothing more, and
    /// learns the project's pool and network. Err is a sentence for the log, saying what to change.
    pub fn check(&self) -> Result<Setup, String> {
        let projects = self.query("/1.0/projects")?.unwrap_or_default();
        let names: Vec<&str> = projects.as_array().map(|a| a.iter().filter_map(Value::as_str).map(|p| p.trim_start_matches("/1.0/projects/")).collect()).unwrap_or_default();
        if names.contains(&"default") {
            return Err("its certificate reaches every project of that Incus, which is as much as root on its machine. Trust one restricted to a single project instead, as the README says.".into());
        }
        let p = &self.project;
        let Some(project) = self.query(&format!("/1.0/projects/{p}"))? else {
            return Err(format!("its certificate can't reach the project {p}. Make the project and trust the certificate for it, as the README says."));
        };
        let config = |key: &str| project.get("config").and_then(|c| c.get(key)).and_then(Value::as_str).unwrap_or("").to_string();
        if config("restricted") != "true" {
            return Err(format!("the project {p} isn't restricted, so a computer in it could be made privileged. Set restricted=true on it, as the README says."));
        }
        if let Some(key) = LOOSE.iter().find(|k| config(k) == "allow") {
            return Err(format!("the project {p} sets {key}=allow, which lets a computer reach the machine itself. Set it to block, as the README says."));
        }
        if !config("restricted.idmap.uid").is_empty() || !config("restricted.idmap.gid").is_empty() {
            return Err(format!("the project {p} lets a computer share a user id with the machine. Remove restricted.idmap.uid and restricted.idmap.gid from it."));
        }
        let profile = self.query("/1.0/profiles/default")?.unwrap_or_default();
        let devices = profile.get("devices").and_then(Value::as_object).cloned().unwrap_or_default();
        let kind = |d: &Value| d.get("type").and_then(Value::as_str).unwrap_or("").to_string();
        let Some(pool) = devices.values().find(|d| kind(d) == "disk" && d.get("path").and_then(Value::as_str) == Some("/")).and_then(|d| d.get("pool")).and_then(Value::as_str).map(str::to_string) else {
            return Err(format!("the default profile of the project {p} has no root disk. Add one, as the README says."));
        };
        let nic = devices.iter().find(|(_, d)| kind(d) == "nic");
        if let Some((_, d)) = nic
            && d.get("security.acls").and_then(Value::as_str).unwrap_or("").trim().is_empty()
        {
            return Err(format!("the network device in the default profile of the project {p} has no network ACL, so its computers could reach this machine's own addresses. Give it one, as the README says."));
        }
        let driver = self.query(&format!("/1.0/storage-pools/{pool}"))?.and_then(|v| v.get("driver").and_then(Value::as_str).map(str::to_string)).unwrap_or_default();
        let setup = Setup { pool, sized: SIZED.contains(&driver.as_str()), nic: nic.map(|(n, _)| n.clone()) };
        *self.setup.lock().unwrap_or_else(|e| e.into_inner()) = Some(setup.clone());
        Ok(setup)
    }

    /// The project's pool and network, as [Incus::check] found them, checking first if it hasn't.
    fn setup(&self) -> Result<Setup, String> {
        if let Some(s) = self.setup.lock().unwrap_or_else(|e| e.into_inner()).clone() {
            return Ok(s);
        }
        self.check().map_err(|e| format!("Incus can't make computers here: {e}"))
    }

    fn base(&self, verb: &[&str]) -> Vec<String> {
        verb.iter().map(|s| s.to_string()).collect()
    }

    fn with_project(&self, mut a: Vec<String>) -> Vec<String> {
        a.extend(["--project".into(), self.project.clone()]);
        a
    }

    /// How the home folder's volume is made.
    pub fn volume_args(&self, setup: &Setup, id: &str, spec: &Spec) -> Vec<String> {
        let mut a = self.base(&["storage", "volume", "create"]);
        a.extend([self.on(&setup.pool), Incus::volume(id)]);
        if setup.sized {
            a.push(format!("size={}GiB", spec.settings.disk_gb.max(1)));
        }
        self.with_project(a)
    }

    /// How the instance is made: from the image, tagged with its server and Rivet. Its limits and
    /// devices are set after, by [Incus::apply_args].
    pub fn create_args(&self, spec: &Spec) -> Vec<String> {
        let id = Incus::id(&spec.server, &spec.rivet);
        let mut a = self.base(&["create"]);
        a.extend([self.image.clone(), self.on(&id)]);
        a = self.with_project(a);
        if self.vm {
            a.push("--vm".into());
        }
        a.extend(["--config".into(), format!("{SERVER_KEY}={}", spec.server), "--config".into(), format!("{RIVET_KEY}={}", spec.rivet)]);
        a
    }

    /// The limits as config keys: memory, processors and processes, and no privilege or nesting,
    /// which the project forbids anyway. A restricted project can't turn swap off (it's a
    /// low-level key), and a virtual machine has no process limit of its own.
    pub fn limits(&self, spec: &Spec) -> Vec<String> {
        let s = &spec.settings;
        let mut a = vec![format!("limits.memory={}MiB", s.memory_mb), format!("limits.cpu={}", s.cpus.max(1))];
        if !self.vm {
            a.extend([format!("limits.processes={PROCESSES}"), "security.privileged=false".into(), "security.nesting=false".into()]);
        }
        a
    }

    /// The commands that bring an instance `instance` (as the API shows it) in line with `spec`:
    /// its limits, its disk sizes where the pool can cap them, its home folder, its network on or
    /// off (a running one restarts to get its network back), and last its settings tag, so one
    /// that stopped partway is set up again on the next wake.
    pub fn apply_args(&self, setup: &Setup, id: &str, spec: &Spec, instance: &Value) -> Vec<Vec<String>> {
        let s = &spec.settings;
        let target = self.on(id);
        let device = |name: &str| instance.get("devices").and_then(|d| d.get(name)).cloned();
        let mut out = Vec::new();
        let mut set = self.base(&["config", "set"]);
        set.push(target.clone());
        set.extend(self.limits(spec));
        out.push(self.with_project(set));
        if setup.sized {
            let size = format!("size={}GiB", s.disk_gb.max(1));
            // A virtual machine's disk can't shrink below its image's 10 GiB.
            let root = if self.vm { format!("size={}GiB", s.disk_gb.max(VM_DISK_GB)) } else { size.clone() };
            let verb = if device("root").is_some() { "set" } else { "override" };
            let mut a = self.base(&["config", "device", verb]);
            a.extend([target.clone(), "root".into(), root]);
            out.push(self.with_project(a));
            let mut a = self.base(&["storage", "volume", "set"]);
            a.extend([self.on(&setup.pool), Incus::volume(id), size]);
            out.push(self.with_project(a));
        }
        if device("home").is_none() {
            let mut a = self.base(&["config", "device", "add"]);
            a.extend([target.clone(), "home".into(), "disk".into(), format!("pool={}", setup.pool), format!("source={}", Incus::volume(id)), format!("path={HOME}")]);
            out.push(self.with_project(a));
        }
        if let Some(nic) = &setup.nic {
            let cut = device(nic).is_some_and(|d| d.get("type").and_then(Value::as_str) == Some("none"));
            if !s.network && !cut {
                let mut a = self.base(&["config", "device", "add"]);
                a.extend([target.clone(), nic.clone(), "none".into()]);
                out.push(self.with_project(a));
            } else if s.network && cut {
                let mut a = self.base(&["config", "device", "remove"]);
                a.extend([target.clone(), nic.clone()]);
                out.push(self.with_project(a));
                // A network device added to a running container isn't brought up by its system.
                if state_of(instance) == State::Awake {
                    out.push(self.with_project(vec!["restart".into(), target.clone()]));
                }
            }
        }
        let mut a = self.base(&["config", "set"]);
        a.extend([target, format!("{SETTINGS_KEY}={}", made_from(spec))]);
        out.push(self.with_project(a));
        out
    }

    fn apply(&self, id: &str, spec: &Spec, instance: &Value) -> Result<(), String> {
        let setup = self.setup()?;
        for args in self.apply_args(&setup, id, spec, instance) {
            self.text(&args).map_err(|e| format!("This Rivet's computer couldn't be set up in Incus. {}", last_line(&e)))?;
        }
        Ok(())
    }

    /// How a Rivet's program runs in the instance: as the plain user in its home folder, with
    /// nothing else of the caller's environment.
    pub fn exec_args(&self, id: &str, interactive: bool, command: &[String]) -> Vec<String> {
        self.args_as(id, interactive, false, command)
    }

    /// How setting the instance up runs in it: as its root, which in an unprivileged container
    /// is no one on the machine. Never a Rivet's own program.
    pub fn root_args(&self, id: &str, command: &[String]) -> Vec<String> {
        self.args_as(id, false, true, command)
    }

    fn args_as(&self, id: &str, interactive: bool, root: bool, command: &[String]) -> Vec<String> {
        let mut a = self.base(&["exec"]);
        a.push(self.on(id));
        a = self.with_project(a);
        a.extend([(if interactive { "-t" } else { "-T" }).into(), "--cwd".into(), HOME.into(), "--env".into(), format!("HOME={HOME}")]);
        if !root {
            let (uid, gid) = USER_IDS.split_once(':').unwrap_or_default();
            a.extend(["--user".into(), uid.into(), "--group".into(), gid.into()]);
        }
        a.push("--".into());
        a.extend_from_slice(command);
        a
    }

    /// Runs a program in the instance as the plain user, or as root to set the instance up.
    fn run(&self, id: &str, root: bool, argv: &[&str], input: Option<&[u8]>, env: &[(String, String)], limit: Duration) -> Result<Ran, String> {
        let file = self.env_file(id, root, env)?;
        let mut command: Vec<String> = vec!["timeout".into(), "-k".into(), "5".into(), limit.as_secs().max(1).to_string()];
        command.extend(argv.iter().map(|s| s.to_string()));
        let args = self.args_as(id, false, root, &Incus::with_env(file, command));
        let child = self.command().args(&args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(Incus::missing)?;
        finish(child, input, limit)
    }

    /// Makes the plain user and hands it the home folder and the screen session's folder, as
    /// root ([SETTLE]). Each start runs it, and it changes nothing once it's done.
    fn settle(&self, id: &str) -> Result<(), String> {
        let ran = self.run(id, true, &["sh", "-c", SETTLE], None, &[], Duration::from_secs(600))?;
        if ran.code == Some(0) { Ok(()) } else { Err(format!("This Rivet's computer in Incus couldn't be set up for the user its programs run as: {}. Tell the person.", last_line(&ran.output))) }
    }

    /// Writes `env` to a file only the program's user in the instance can read, which the
    /// program's shell reads and removes before it runs, so no value is ever on a command line.
    /// Returns the file.
    fn env_file(&self, id: &str, root: bool, env: &[(String, String)]) -> Result<Option<String>, String> {
        let env: Vec<_> = env.iter().filter(|(k, _)| !k.is_empty() && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')).collect();
        if env.is_empty() {
            return Ok(None);
        }
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.subsec_nanos()).unwrap_or(0);
        let file = format!("/tmp/.rivet-env-{}-{nanos}", std::process::id());
        let text: String = env.iter().map(|(k, v)| format!("export {k}={}\n", sh_quote(v))).collect();
        let args = self.args_as(id, false, root, &["sh".into(), "-c".into(), r#"umask 077 && cat > "$0""#.into(), file.clone()]);
        let child = self.command().args(&args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(Incus::missing)?;
        let ran = finish(child, Some(text.as_bytes()), Duration::from_secs(30))?;
        if ran.code == Some(0) { Ok(Some(file)) } else { Err(format!("The program couldn't be given its settings. {}", last_line(&ran.output))) }
    }

    /// `argv`, run after the variables in `file` are read, when there's one.
    fn with_env(file: Option<String>, argv: Vec<String>) -> Vec<String> {
        match file {
            None => argv,
            Some(file) => [vec!["sh".into(), "-c".into(), r#". "$0" && rm -f "$0" && exec "$@""#.into(), file], argv].concat(),
        }
    }

    /// Waits until a virtual machine's agent answers, which is when commands can run in it.
    fn wait_for_agent(&self, id: &str) -> Result<(), String> {
        let deadline = Instant::now() + Duration::from_secs(180);
        loop {
            if self.text(&self.exec_args(id, false, &["true".into()])).is_ok() {
                return Ok(());
            }
            if Instant::now() > deadline {
                return Err("This Rivet's computer started in Incus, but its virtual machine didn't answer within 3 minutes. Tell the person.".into());
            }
            std::thread::sleep(Duration::from_secs(2));
        }
    }
}

/// The settings an instance was set up with, as its tag. The blocked tools are left out, so
/// blocking one sets nothing up again.
fn made_from(spec: &Spec) -> String {
    crate::Settings { blocked: Vec::new(), ..spec.settings.clone() }.record().replace(SEP, ",")
}

fn state_of(instance: &Value) -> State {
    match instance.get("status").and_then(Value::as_str) {
        Some("Running") => State::Awake,
        _ => State::Asleep,
    }
}

fn config(instance: &Value, key: &str) -> String {
    instance.get("config").and_then(|c| c.get(key)).and_then(Value::as_str).unwrap_or("").to_string()
}

/// Whether an error from the incus command means what was asked was already so.
fn already(e: &str) -> bool {
    let e = e.to_ascii_lowercase();
    e.contains("already exists") || e.contains("already running") || e.contains("already stopped") || e.contains("is not running") || e.contains("not found")
}

/// Waits up to 30 seconds for the network, which a container just started may not have yet, then
/// runs the script on standard input.
const WAIT_THEN_SH: &str = r#"i=0; while [ $i -lt 30 ] && ! getent hosts deb.debian.org >/dev/null 2>&1; do i=$((i+1)); sleep 1; done; exec sh -s"#;

impl Provider for Incus {
    fn name(&self) -> &'static str {
        "Incus"
    }

    fn id_for(&self, spec: &Spec) -> Option<String> {
        Some(Incus::id(&spec.server, &spec.rivet))
    }

    fn create(&self, spec: &Spec) -> Result<Made, String> {
        let id = Incus::id(&spec.server, &spec.rivet);
        if let Some(instance) = self.instance(&id)? {
            if config(&instance, RIVET_KEY) != spec.rivet || config(&instance, SERVER_KEY) != spec.server {
                return Err(format!("Incus already has an instance named {id} that isn't this Rivet's computer. Tell the person."));
            }
            if config(&instance, SETTINGS_KEY) != made_from(spec) {
                self.apply(&id, spec, &instance)?;
            }
            return Ok(Made { id, state: state_of(&instance) });
        }
        let setup = self.setup()?;
        // A home folder kept from before is used again.
        if let Err(e) = self.text(&self.volume_args(&setup, &id, spec))
            && !already(&e)
        {
            return Err(format!("This Rivet's computer couldn't be made in Incus. {}", last_line(&e)));
        }
        self.text(&self.create_args(spec)).map_err(|e| format!("This Rivet's computer couldn't be made in Incus. {}", last_line(&e)))?;
        let instance = self.instance(&id)?.ok_or("Incus made this Rivet's computer, then couldn't find it. Try again.")?;
        self.apply(&id, spec, &instance)?;
        Ok(Made { id, state: State::Asleep })
    }

    /// Installs the Rivet apps with the image's bootstrap.sh, as root, keeping the home folder.
    /// The computer reaches the internet for it even when its settings say not.
    fn reprovision(&self, id: &str, spec: &Spec) -> Result<Made, String> {
        let Image::Rivet { name, .. } = &spec.image else { return Ok(Made { id: id.to_string(), state: self.status(id) }) };
        let nic = self.setup()?.nic.filter(|_| !spec.settings.network);
        let toggle = |verb: &str, nic: &str| {
            let mut a = self.base(&["config", "device", verb]);
            a.extend([self.on(id), nic.to_string()]);
            if verb == "add" {
                a.push("none".into());
            }
            self.text(&self.with_project(a))
        };
        if let Some(nic) = &nic {
            toggle("remove", nic).map_err(|e| format!("Your computer couldn't reach the internet to get the Rivet apps. {}", last_line(&e)))?;
        }
        let ran = self.run(id, true, &["sh", "-c", WAIT_THEN_SH], Some(image::BOOTSTRAP.as_bytes()), &registry_env(name), BOOTSTRAP_MAX);
        if let Some(nic) = &nic {
            toggle("add", nic).map_err(|e| format!("Your computer's internet couldn't be turned off again after getting the Rivet apps. {}", last_line(&e)))?;
        }
        let ran = ran?;
        if ran.code != Some(0) {
            return Err(format!("Your computer in Incus couldn't get the Rivet apps: {}. Tell the person.", last_line(&ran.output)));
        }
        Ok(Made { id: id.to_string(), state: State::Awake })
    }

    fn has_rivet_apps(&self, spec: &Spec) -> bool {
        matches!(spec.image, Image::Rivet { .. })
    }

    fn start(&self, id: &str) -> Result<(), String> {
        if let Err(e) = self.text(&self.with_project(vec!["start".into(), self.on(id)]))
            && !already(&e)
        {
            return Err(format!("This Rivet's computer couldn't start in Incus. {}", last_line(&e)));
        }
        if self.vm {
            self.wait_for_agent(id)?;
        }
        self.settle(id)?;
        // The browser here is Debian's package, so Debian's newer one is looked for, at most
        // once a day and without the start waiting for it.
        if let Some(freshen) = image::freshen() {
            let _ = self.run(id, true, &["sh", "-c", &freshen], None, &[], Duration::from_secs(30));
        }
        Ok(())
    }

    fn stop(&self, id: &str) -> Result<(), String> {
        let stop = |how: &str| self.text(&self.with_project(vec!["stop".into(), self.on(id), how.into()]));
        match stop("--timeout=10") {
            Ok(_) => Ok(()),
            Err(e) if already(&e) => Ok(()),
            Err(_) => stop("--force").map(|_| ()).map_err(|e| format!("This Rivet's computer couldn't be stopped in Incus. {}", last_line(&e))),
        }
    }

    fn status(&self, id: &str) -> State {
        match self.instance(id) {
            Ok(Some(i)) => state_of(&i),
            _ => State::None,
        }
    }

    fn exec(&self, id: &str, argv: &[&str], input: Option<&[u8]>, env: &[(String, String)], limit: Duration) -> Result<Ran, String> {
        self.run(id, false, argv, input, env, limit)
    }

    fn delete(&self, id: &str) -> Result<(), String> {
        if let Err(e) = self.text(&self.with_project(vec!["delete".into(), self.on(id), "--force".into()]))
            && !already(&e)
        {
            return Err(format!("This Rivet's computer couldn't be removed from Incus. {}", last_line(&e)));
        }
        let setup = self.setup()?;
        let mut a = self.base(&["storage", "volume", "delete"]);
        a.extend([self.on(&setup.pool), Incus::volume(id)]);
        match self.text(&self.with_project(a)) {
            Err(e) if !already(&e) => Err(format!("This Rivet's computer's home folder couldn't be removed from Incus. {}", last_line(&e))),
            _ => Ok(()),
        }
    }

    fn list_tagged(&self, server: &str) -> Result<Vec<Tagged>, String> {
        let all = self.query("/1.0/instances?recursion=1")?.unwrap_or_default();
        let mut tagged: Vec<Tagged> = all
            .as_array()
            .into_iter()
            .flatten()
            .filter(|i| config(i, SERVER_KEY) == server && !config(i, RIVET_KEY).is_empty())
            .map(|i| Tagged { id: i.get("name").and_then(Value::as_str).unwrap_or("").to_string(), rivet: config(i, RIVET_KEY), state: state_of(i), stopped_at: None })
            .filter(|t| !t.id.is_empty())
            .collect();
        tagged.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(tagged)
    }

    fn spawn(&self, id: &str, argv: &[&str], env: &[(String, String)]) -> Result<Child, String> {
        let file = self.env_file(id, false, env)?;
        let args = self.exec_args(id, false, &Incus::with_env(file, argv.iter().map(|s| s.to_string()).collect()));
        self.command().args(&args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(Incus::missing)
    }

    fn shell_command(&self, id: &str) -> Vec<String> {
        let mut c = Vec::new();
        if let Some(conf) = &self.conf {
            c.extend(["env".into(), format!("INCUS_CONF={}", conf.display())]);
        }
        c.push(self.program.to_string_lossy().to_string());
        c.extend(self.exec_args(id, true, &["bash".into(), "-l".into()]));
        c
    }

    fn copy_out(&self, id: &str, file: &str, to: &Path) -> Result<(), String> {
        let a = self.with_project(vec!["file".into(), "pull".into(), self.on(&format!("{id}{HOME}/{file}")), to.to_string_lossy().to_string()]);
        self.text(&a).map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Settings;

    fn spec(server: &str, rivet: &str, settings: Settings) -> Spec {
        Spec { server: server.into(), rivet: rivet.into(), settings, image: Image::pulled(None) }
    }

    fn remote() -> Incus {
        Incus::new("incus").at(Path::new("/data/incus"), "rivet").project(PROJECT)
    }

    fn setup() -> Setup {
        Setup { pool: "default".into(), sized: true, nic: Some("eth0".into()) }
    }

    fn line(a: &[String]) -> String {
        a.join(" ")
    }

    #[test]
    fn a_computer_is_named_for_its_server_and_rivet_in_a_way_incus_allows() {
        let id = Incus::id("s1a2b3", "i9.ada");
        assert!(id.starts_with("rivet-") && id.len() == 22 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'), "{id}");
        assert_eq!(id, Incus::id("s1a2b3", "i9.ada"), "the same each time, so asking twice finds the one made");
        assert_ne!(id, Incus::id("s1a2b3", "i9.kai"));
        assert_ne!(Incus::id("ab", "c"), Incus::id("a", "bc"), "the server and the Rivet are kept apart");
        assert_eq!(remote().id_for(&spec("s1", "i.ada", Settings::default())), Some(Incus::id("s1", "i.ada")));
    }

    #[test]
    fn the_home_folder_and_the_instance_are_made_in_the_project_and_tagged() {
        let s = spec("s1", "i.ada", Settings { on: true, ..Settings::default() });
        let id = Incus::id("s1", "i.ada");
        assert_eq!(line(&remote().volume_args(&setup(), &id, &s)), format!("storage volume create rivet:default {id}-home size=10GiB --project rivet-computers"));
        let dir_pool = Setup { sized: false, ..setup() };
        assert_eq!(line(&remote().volume_args(&dir_pool, &id, &s)), format!("storage volume create rivet:default {id}-home --project rivet-computers"), "a dir pool can't cap it");
        assert_eq!(line(&remote().create_args(&s)), format!("create images:debian/12 rivet:{id} --project rivet-computers --config user.rivet.server=s1 --config user.rivet.rivet=i.ada"));
        let vm = remote().vm(true).image("images:ubuntu/24.04");
        assert_eq!(line(&vm.create_args(&s)), format!("create images:ubuntu/24.04 rivet:{id} --project rivet-computers --vm --config user.rivet.server=s1 --config user.rivet.rivet=i.ada"));
        let local = Incus::new("incus");
        assert_eq!(line(&local.create_args(&s)), format!("create images:debian/12 {id} --project default --config user.rivet.server=s1 --config user.rivet.rivet=i.ada"), "no remote: the command's default");
    }

    #[test]
    fn a_new_instance_gets_its_limits_home_folder_and_network_and_its_settings_tag_last() {
        let s = spec("s1", "i.ada", Settings { on: true, memory_mb: 1024, cpus: 1, disk_gb: 4, network: false, ..Settings::default() });
        let id = Incus::id("s1", "i.ada");
        let fresh = serde_json::json!({ "devices": {} });
        let all: Vec<String> = remote().apply_args(&setup(), &id, &s, &fresh).iter().map(|a| line(a)).collect();
        assert_eq!(
            all,
            [
                format!("config set rivet:{id} limits.memory=1024MiB limits.cpu=1 limits.processes=1024 security.privileged=false security.nesting=false --project rivet-computers"),
                format!("config device override rivet:{id} root size=4GiB --project rivet-computers"),
                format!("storage volume set rivet:default {id}-home size=4GiB --project rivet-computers"),
                format!("config device add rivet:{id} home disk pool=default source={id}-home path=/home/rivet --project rivet-computers"),
                format!("config device add rivet:{id} eth0 none --project rivet-computers"),
                format!("config set rivet:{id} user.rivet.settings={} --project rivet-computers", made_from(&s)),
            ]
        );
        assert!(!all.iter().any(|c| c.contains("privileged=true") || c.contains("nesting=true") || c.contains("source=/")), "no privilege, no nesting, no folder of the machine");
    }

    #[test]
    fn new_settings_change_only_what_differs_and_bring_the_internet_back() {
        let s = spec("s1", "i.ada", Settings { on: true, ..Settings::default() });
        let id = Incus::id("s1", "i.ada");
        let made = serde_json::json!({ "devices": { "root": { "type": "disk", "size": "10GiB" }, "home": { "type": "disk" }, "eth0": { "type": "none" } } });
        let all: Vec<String> = remote().apply_args(&setup(), &id, &s, &made).iter().map(|a| line(a)).collect();
        assert!(all.contains(&format!("config device set rivet:{id} root size=10GiB --project rivet-computers")), "{all:?}");
        assert!(all.contains(&format!("config device remove rivet:{id} eth0 --project rivet-computers")), "the internet back on: {all:?}");
        assert!(!all.iter().any(|c| c.contains("device add")), "its home folder is there already: {all:?}");
        assert!(!all.iter().any(|c| c.starts_with("restart")), "a stopped one gets its network when it starts: {all:?}");
        let running = serde_json::json!({ "status": "Running", "devices": { "eth0": { "type": "none" } } });
        let all: Vec<String> = remote().apply_args(&setup(), &id, &s, &running).iter().map(|a| line(a)).collect();
        let back = all.iter().position(|c| c.starts_with("config device remove")).unwrap();
        assert_eq!(all[back + 1], format!("restart rivet:{id} --project rivet-computers"), "{all:?}");
        let bare = Setup { nic: None, sized: false, ..setup() };
        let all: Vec<String> = remote().apply_args(&bare, &id, &spec("s1", "i.ada", Settings { network: false, ..Settings::default() }), &made).iter().map(|a| line(a)).collect();
        assert_eq!(all.len(), 2, "a profile with no network and a pool with no sizes: the limits and the tag: {all:?}");
        assert_eq!(remote().vm(true).limits(&s), ["limits.memory=2048MiB", "limits.cpu=2"], "a virtual machine has no process limit");
        let small = spec("s1", "i.ada", Settings { disk_gb: 4, ..Settings::default() });
        let vm: Vec<String> = remote().vm(true).apply_args(&setup(), &id, &small, &serde_json::json!({})).iter().map(|a| line(a)).collect();
        assert!(vm.contains(&format!("config device override rivet:{id} root size=10GiB --project rivet-computers")) && vm.contains(&format!("storage volume set rivet:default {id}-home size=4GiB --project rivet-computers")), "{vm:?}");
    }

    #[test]
    fn programs_run_in_the_home_folder_and_the_command_lines_say_where() {
        let id = Incus::id("s1", "i.ada");
        let r = remote();
        assert_eq!(line(&r.exec_args(&id, false, &["ls".into(), "-l".into()])), format!("exec rivet:{id} --project rivet-computers -T --cwd /home/rivet --env HOME=/home/rivet --user 1000 --group 1000 -- ls -l"), "a Rivet's program runs as the plain user");
        assert_eq!(line(&r.root_args(&id, &["sh".into(), "-s".into()])), format!("exec rivet:{id} --project rivet-computers -T --cwd /home/rivet --env HOME=/home/rivet -- sh -s"), "setting the computer up runs as root");
        let wrapped = Incus::with_env(Some("/tmp/.rivet-env-1".into()), vec!["printenv".into(), "TOKEN".into()]);
        assert_eq!(wrapped, ["sh", "-c", r#". "$0" && rm -f "$0" && exec "$@""#, "/tmp/.rivet-env-1", "printenv", "TOKEN"]);
        assert_eq!(Incus::with_env(None, vec!["true".into()]), ["true"]);
        assert_eq!(r.shell_command(&id), ["env", "INCUS_CONF=/data/incus", "incus", "exec", &format!("rivet:{id}"), "--project", "rivet-computers", "-t", "--cwd", "/home/rivet", "--env", "HOME=/home/rivet", "--user", "1000", "--group", "1000", "--", "bash", "-l"]);
        assert_eq!(r.api("/1.0/instances?recursion=1"), "rivet:/1.0/instances?recursion=1&project=rivet-computers");
        assert_eq!(r.api("/1.0/projects"), "rivet:/1.0/projects?project=rivet-computers");
    }

    /// A stand-in for the incus command: a script that writes down each command, keeps the
    /// standard input of the last program run, and answers the API from files in its folder. The
    /// instance is there once a `create` ran. Returns it and its folder.
    fn stand_in(name: &str) -> (Incus, PathBuf) {
        let dir = std::env::temp_dir().join(format!("rivet-computer-incus-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let d = dir.display();
        let script = format!(
            r#"#!/bin/sh
echo "$*" >> '{d}/calls'
case "$*" in
  "query "*"/1.0/instances?"*) cat '{d}/list.json' 2>/dev/null || echo '[]' ;;
  "query "*"/1.0/instances/"*) if [ -f '{d}/made' ]; then cat '{d}/instance.json'; else echo 'Error: Instance not found' >&2; exit 1; fi ;;
  "query "*"/1.0/projects?"*) cat '{d}/projects.json' ;;
  "query "*"/1.0/projects/"*) cat '{d}/project.json' ;;
  "query "*"/1.0/profiles/"*) cat '{d}/profile.json' ;;
  "query "*"/1.0/storage-pools/"*) echo '{{"driver": "btrfs"}}' ;;
  "create "*) touch '{d}/made' ; [ -f '{d}/instance.json' ] || echo '{{"devices": {{}}}}' > '{d}/instance.json' ;;
  "start "*) if [ -f '{d}/start-fails' ]; then echo 'Error: The instance is already running' >&2; exit 1; fi ;;
  "stop "*) if [ -f '{d}/start-fails' ]; then echo 'Error: The instance is already stopped' >&2; exit 1; fi ;;
  "exec "*) cat > '{d}/stdin'; [ -f '{d}/exec-out' ] && cat '{d}/exec-out'; exit "$(cat '{d}/exec-code' 2>/dev/null || echo 0)" ;;
esac
exit 0
"#
        );
        let program = dir.join("incus");
        crate::fake::program(&program, &script);
        std::fs::write(dir.join("projects.json"), r#"["/1.0/projects/rivet-computers"]"#).unwrap();
        std::fs::write(dir.join("project.json"), r#"{"name": "rivet-computers", "config": {"restricted": "true", "restricted.networks.access": "incusbr0"}}"#).unwrap();
        std::fs::write(dir.join("profile.json"), r#"{"devices": {"root": {"type": "disk", "path": "/", "pool": "default"}, "eth0": {"type": "nic", "network": "incusbr0", "security.acls": "rivet-computers"}}}"#).unwrap();
        let incus = Incus::new(&program.to_string_lossy()).at(&dir.join("conf"), "rivet").project(PROJECT);
        (incus, dir)
    }

    fn calls(dir: &Path) -> Vec<String> {
        std::fs::read_to_string(dir.join("calls")).unwrap_or_default().lines().map(str::to_string).collect()
    }

    #[test]
    fn only_a_certificate_for_one_restricted_and_closed_project_is_used() {
        let (incus, dir) = stand_in("check");
        assert_eq!(incus.check(), Ok(setup()));
        std::fs::write(dir.join("projects.json"), r#"["/1.0/projects/default", "/1.0/projects/rivet-computers"]"#).unwrap();
        assert!(incus.check().unwrap_err().contains("as much as root"), "an admin's certificate, or the machine's own socket");
        std::fs::write(dir.join("projects.json"), r#"["/1.0/projects/rivet-computers"]"#).unwrap();
        std::fs::write(dir.join("project.json"), r#"{"config": {"restricted": "false"}}"#).unwrap();
        assert!(incus.check().unwrap_err().contains("isn't restricted"));
        std::fs::write(dir.join("project.json"), r#"{"config": {"restricted": "true", "restricted.containers.nesting": "allow"}}"#).unwrap();
        assert!(incus.check().unwrap_err().contains("restricted.containers.nesting=allow"));
        std::fs::write(dir.join("project.json"), r#"{"config": {"restricted": "true", "restricted.idmap.uid": "1000"}}"#).unwrap();
        assert!(incus.check().unwrap_err().contains("user id"));
        std::fs::write(dir.join("project.json"), r#"{"config": {"restricted": "true"}}"#).unwrap();
        std::fs::write(dir.join("profile.json"), r#"{"devices": {"root": {"type": "disk", "path": "/", "pool": "default"}, "eth0": {"type": "nic", "network": "incusbr0"}}}"#).unwrap();
        assert!(incus.check().unwrap_err().contains("no network ACL"), "a computer could reach the machine's own addresses");
        std::fs::write(dir.join("profile.json"), r#"{"devices": {"root": {"type": "disk", "path": "/", "pool": "tank"}}}"#).unwrap();
        assert_eq!(incus.check(), Ok(Setup { pool: "tank".into(), sized: true, nic: None }), "a profile with no network makes computers with none");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn making_a_computer_twice_makes_one_and_keeps_its_home_folder() {
        let (incus, dir) = stand_in("create");
        let s = spec("s1", "i.ada", Settings { on: true, ..Settings::default() });
        let id = Incus::id("s1", "i.ada");
        assert_eq!(incus.create(&s), Ok(Made { id: id.clone(), state: State::Asleep }));
        let made = calls(&dir);
        let at = |prefix: &str| made.iter().position(|c| c.starts_with(prefix)).unwrap_or_else(|| panic!("{prefix} in {made:?}"));
        assert!(at("storage volume create") < at("create images:debian/12") && at("create images:debian/12") < at("config device add"), "{made:?}");
        assert!(made.last().unwrap().contains(SETTINGS_KEY), "the settings tag goes last: {made:?}");
        std::fs::write(dir.join("instance.json"), format!(r#"{{"name": "{id}", "status": "Stopped", "config": {{"{SERVER_KEY}": "s1", "{RIVET_KEY}": "i.ada", "{SETTINGS_KEY}": "{}"}}, "devices": {{}}}}"#, made_from(&s))).unwrap();
        std::fs::remove_file(dir.join("calls")).unwrap();
        assert_eq!(incus.create(&s), Ok(Made { id: id.clone(), state: State::Asleep }));
        assert_eq!(calls(&dir), [format!("query rivet:/1.0/instances/{id}?project=rivet-computers")], "found as it was, with nothing set up again");
        let other = spec("s1", "i.ada", Settings { on: true, memory_mb: 512, ..Settings::default() });
        incus.create(&other).unwrap();
        assert!(calls(&dir).iter().any(|c| c.contains("limits.memory=512MiB")) && !calls(&dir).iter().any(|c| c.starts_with("create ") || c.starts_with("delete")), "new settings change it in place");
        std::fs::write(dir.join("instance.json"), format!(r#"{{"name": "{id}", "status": "Running", "config": {{"{SERVER_KEY}": "s2", "{RIVET_KEY}": "i.ada"}}}}"#)).unwrap();
        assert!(incus.create(&s).unwrap_err().contains("isn't this Rivet's computer"), "an instance of that name from elsewhere is never taken over");
        std::fs::remove_file(dir.join("calls")).unwrap();
        incus.delete(&id).unwrap();
        assert_eq!(calls(&dir), [format!("delete rivet:{id} --force --project rivet-computers"), format!("storage volume delete rivet:default {id}-home --project rivet-computers")]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn reprovisioning_runs_bootstrap_as_root_with_the_internet_on_for_it() {
        let (incus, dir) = stand_in("reprovision");
        let id = Incus::id("s1", "i.ada");
        let offline = spec("s1", "i.ada", Settings { on: true, network: false, ..Settings::default() });
        assert_eq!(incus.reprovision(&id, &offline), Ok(Made { id: id.clone(), state: State::Awake }));
        let done = calls(&dir);
        let run = done.iter().position(|c| c.starts_with("exec ")).unwrap();
        assert!(done[run - 1].starts_with(&format!("config device remove rivet:{id} eth0")) && done[run + 1].starts_with(&format!("config device add rivet:{id} eth0 none")), "{done:?}");
        assert!(done[run].contains("-- timeout -k 5 1200 sh -c") && done[run].contains("exec sh -s"), "{}", done[run]);
        assert!(!done[run].contains("--user"), "the Rivet apps are installed as root, not as the Rivet's user: {}", done[run]);
        assert_eq!(std::fs::read_to_string(dir.join("stdin")).unwrap(), image::BOOTSTRAP);
        std::fs::write(dir.join("exec-code"), "1").unwrap();
        std::fs::write(dir.join("exec-out"), "rivet-computer: There's no Rivet computer image for riscv64.").unwrap();
        let e = incus.reprovision(&id, &spec("s1", "i.ada", Settings::default())).unwrap_err();
        assert!(e.contains("couldn't get the Rivet apps: rivet-computer: There's no Rivet computer image for riscv64."), "{e}");
        std::fs::remove_file(dir.join("calls")).unwrap();
        let plain = Spec { image: Image::Plain, ..spec("s1", "i.ada", Settings::default()) };
        incus.reprovision(&id, &plain).unwrap();
        assert!(!calls(&dir).iter().any(|c| c.starts_with("exec")), "a plain computer gets no apps");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_programs_variables_go_in_a_file_through_standard_input() {
        let (incus, dir) = stand_in("env");
        let id = Incus::id("s1", "i.ada");
        incus.exec(&id, &["printenv", "TOKEN"], None, &[("TOKEN".into(), "it's s3cret".into())], Duration::from_secs(5)).unwrap();
        let done = calls(&dir);
        assert!(!done.iter().any(|c| c.contains("s3cret")), "{done:?}");
        assert!(done[0].contains(r#"-- sh -c umask 077 && cat > "$0" /tmp/.rivet-env-"#), "{done:?}");
        assert!(done.iter().all(|c| c.contains(" --user 1000 --group 1000 -- ")), "the file is the plain user's, who reads it: {done:?}");
        assert!(done[1].contains(r#"-- sh -c . "$0" && rm -f "$0" && exec "$@" /tmp/.rivet-env-"#) && done[1].ends_with("timeout -k 5 5 printenv TOKEN"), "{done:?}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_cleanup_pass_lists_only_this_servers_computers() {
        let (incus, dir) = stand_in("list");
        let list = format!(
            r#"[{{"name": "rivet-b", "status": "Running", "config": {{"{SERVER_KEY}": "s1", "{RIVET_KEY}": "i.kai"}}}},
                {{"name": "rivet-a", "status": "Stopped", "config": {{"{SERVER_KEY}": "s1", "{RIVET_KEY}": "i.ada"}}}},
                {{"name": "rivet-c", "status": "Running", "config": {{"{SERVER_KEY}": "s2", "{RIVET_KEY}": "i.ada"}}}},
                {{"name": "web", "status": "Running", "config": {{}}}}]"#
        );
        std::fs::write(dir.join("list.json"), list).unwrap();
        let tagged = incus.list_tagged("s1").unwrap();
        assert_eq!(tagged, [Tagged { id: "rivet-a".into(), rivet: "i.ada".into(), state: State::Asleep, stopped_at: None }, Tagged { id: "rivet-b".into(), rivet: "i.kai".into(), state: State::Awake, stopped_at: None }]);
        assert_eq!(calls(&dir), ["query rivet:/1.0/instances?recursion=1&project=rivet-computers"]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn starting_one_already_running_and_stopping_one_already_stopped_are_fine() {
        let (incus, dir) = stand_in("start");
        std::fs::write(dir.join("start-fails"), "").unwrap();
        incus.start("rivet-a").unwrap();
        incus.stop("rivet-a").unwrap();
        let done = calls(&dir);
        assert_eq!((done.len(), done[0].as_str(), done[3].as_str()), (4, "start rivet:rivet-a --project rivet-computers", "stop rivet:rivet-a --timeout=10 --project rivet-computers"));
        assert!(done[2].contains("-- timeout -k 5 30 sh -c command -v chromium") && done[2].contains("--only-upgrade chromium") && done[2].contains("nohup"), "then Debian's newer browser is looked for as root, without waiting: {done:?}");
        assert!(
            done[1].starts_with("exec rivet:rivet-a --project rivet-computers -T --cwd /home/rivet --env HOME=/home/rivet -- timeout -k 5 600 sh -c id -u rivet") && done[1].contains("-path /home/rivet/Shared -prune") && !done[1].contains("--user 1000"),
            "each start hands the home folder to the plain user, as root: {done:?}"
        );
        assert_eq!(incus.status("rivet-a"), State::None, "nothing made");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn without_the_command_it_says_what_to_install() {
        let incus = Incus::new("/nonexistent/incus").at(Path::new("/tmp"), "rivet");
        assert_eq!(incus.check().unwrap_err(), MISSING);
        assert!(!Incus::joined("/nonexistent/incus", Path::new("/tmp"), "rivet"));
    }
}
