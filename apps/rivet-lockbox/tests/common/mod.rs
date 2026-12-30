//! What the integration tests share: a private session bus with Rivet Lockbox on it, in a
//! temporary home, and a scripted prompter.
#![allow(dead_code)]

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

pub const BIN: &str = env!("CARGO_BIN_EXE_rivet-lockbox");

/// The prompter the daemon runs: answers each ask with the next line of answers.txt (a line
/// "dismiss" dismisses), and writes each ask to asks.log.
const PROMPTER: &str = r#"
import json, sys, os
here = os.path.dirname(os.path.abspath(__file__))
for line in sys.stdin:
    ask = json.loads(line)
    with open(os.path.join(here, "asks.log"), "a") as log:
        log.write(json.dumps(ask) + "\n")
    with open(os.path.join(here, "answers.txt")) as f:
        answers = f.read().splitlines()
    if not answers or answers[0] == "dismiss":
        reply = {"dismiss": True}
    elif ">" in answers[0]:
        old, new = answers[0].split(">", 1)
        reply = {"password": old, "new_password": new}
    else:
        reply = {"password": answers[0]}
    with open(os.path.join(here, "answers.txt"), "w") as f:
        f.write("\n".join(answers[1:]) + ("\n" if answers[1:] else ""))
    print(json.dumps(reply), flush=True)
"#;

pub fn have(program: &str, arg: &str) -> bool {
    Command::new(program).arg(arg).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok()
}

pub fn have_python_secret() -> bool {
    Command::new("python3").args(["-c", "import gi; gi.require_version('Secret', '1'); from gi.repository import Secret, Gio"]).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success())
}

pub struct Bus {
    pub dir: PathBuf,
    pub address: String,
    pub bus: Child,
    pub daemon: Option<Child>,
}

impl Bus {
    pub fn new(name: &str) -> Option<Self> {
        if !have("dbus-daemon", "--version") || !have("secret-tool", "--version") {
            eprintln!("skipped: needs dbus-daemon and secret-tool");
            return None;
        }
        let dir = std::env::temp_dir().join(format!("rivet-lockbox-it-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for d in ["home", "data", "config", "runtime", "prompter", "services"] {
            std::fs::create_dir_all(dir.join(d)).unwrap();
        }
        let socket = dir.join("bus");
        let config = format!(
            "<!DOCTYPE busconfig PUBLIC \"-//freedesktop//DTD D-Bus Bus Configuration 1.0//EN\" \"http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd\">
<busconfig><type>session</type><listen>unix:path={}</listen><auth>EXTERNAL</auth><servicedir>{}</servicedir>
<limit name=\"max_match_rules_per_connection\">100000</limit>
<policy context=\"default\"><allow send_destination=\"*\" eavesdrop=\"true\"/><allow eavesdrop=\"true\"/><allow own=\"*\"/></policy></busconfig>",
            socket.display(),
            dir.join("services").display()
        );
        std::fs::write(dir.join("bus.conf"), config).unwrap();
        let bus = Command::new("dbus-daemon").arg(format!("--config-file={}", dir.join("bus.conf").display())).arg("--nofork").stdout(Stdio::null()).spawn().unwrap();
        let address = format!("unix:path={}", socket.display());
        let start = Instant::now();
        while !socket.exists() {
            assert!(start.elapsed() < Duration::from_secs(10), "the private bus didn't start");
            std::thread::sleep(Duration::from_millis(20));
        }
        std::fs::write(dir.join("prompter/prompter.py"), PROMPTER).unwrap();
        std::fs::write(dir.join("prompter/answers.txt"), "").unwrap();
        Some(Self { dir, address, bus, daemon: None })
    }

    pub fn command(&self, program: &str) -> Command {
        let mut c = Command::new(program);
        c.env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.dir.join("home"))
            .env("XDG_DATA_HOME", self.dir.join("data"))
            .env("XDG_CONFIG_HOME", self.dir.join("config"))
            .env("XDG_RUNTIME_DIR", self.dir.join("runtime"))
            .env("DBUS_SESSION_BUS_ADDRESS", &self.address)
            .env("DBUS_SYSTEM_BUS_ADDRESS", &self.address)
            .env("RIVET_LOCKBOX_PROMPTER", format!("python3 {}", self.dir.join("prompter/prompter.py").display()));
        c
    }

    pub fn start(&mut self) {
        self.daemon = Some(self.command(BIN).spawn().unwrap());
        self.wait_for("org.rivetsoft.Lockbox1");
    }

    /// Makes `name` one the bus starts `exec` for, as an installed activation file does.
    #[allow(dead_code)]
    pub fn activates(&self, name: &str, exec: &str) {
        std::fs::write(self.dir.join("services").join(format!("{name}.service")), format!("[D-BUS Service]\nName={name}\nExec={exec}\n")).unwrap();
        let out = self.command("gdbus").args(["call", "--address", &self.address, "--dest", "org.freedesktop.DBus", "--object-path", "/org/freedesktop/DBus", "--method", "org.freedesktop.DBus.ReloadConfig"]).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    }

    pub fn has_owner(&self, name: &str) -> bool {
        let out = self.command("gdbus").args(["call", "--address", &self.address, "--dest", "org.freedesktop.DBus", "--object-path", "/org/freedesktop/DBus", "--method", "org.freedesktop.DBus.NameHasOwner", name]).output().unwrap();
        String::from_utf8_lossy(&out.stdout).contains("true")
    }

    pub fn wait_for(&self, name: &str) {
        let start = Instant::now();
        while !self.has_owner(name) {
            assert!(start.elapsed() < Duration::from_secs(10), "{name} never appeared");
            std::thread::sleep(Duration::from_millis(30));
        }
    }

    pub fn answers(&self, lines: &[&str]) {
        std::fs::write(self.dir.join("prompter/answers.txt"), lines.iter().map(|l| format!("{l}\n")).collect::<String>()).unwrap();
    }

    pub fn asks(&self) -> String {
        std::fs::read_to_string(self.dir.join("prompter/asks.log")).unwrap_or_default()
    }

    pub fn secret_tool(&self, args: &[&str], input: Option<&str>) -> Output {
        let mut c = self.command("secret-tool");
        c.args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = c.spawn().unwrap();
        let mut stdin = child.stdin.take().unwrap();
        if let Some(i) = input {
            stdin.write_all(i.as_bytes()).unwrap();
        }
        drop(stdin);
        child.wait_with_output().unwrap()
    }

    pub fn lookup(&self, args: &[&str]) -> Option<String> {
        let mut a = vec!["lookup"];
        a.extend_from_slice(args);
        let out = self.secret_tool(&a, None);
        out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
    }

    pub fn lockbox(&self, args: &[&str]) -> Output {
        self.command(BIN).args(args).output().unwrap()
    }

    pub fn python(&self, script: &str) -> Output {
        self.command("python3").arg("-c").arg(script).output().unwrap()
    }
}

impl Drop for Bus {
    fn drop(&mut self) {
        if let Some(d) = &mut self.daemon {
            let _ = d.kill();
            let _ = d.wait();
        }
        let _ = self.bus.kill();
        let _ = self.bus.wait();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

pub fn files_in(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir).map(|r| r.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
    v.sort();
    v
}
