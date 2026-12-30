//! Rivet Lockbox on a private session bus, driven by the Secret Service's real clients:
//! libsecret's secret-tool and Python's libsecret and Gio bindings. Nothing here touches the
//! session it runs in: the bus, home, data and config folders are all temporary, and the bus
//! starts nothing on its own. Skipped, saying so, where dbus-daemon, secret-tool or Python's
//! bindings aren't installed.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

const BIN: &str = env!("CARGO_BIN_EXE_rivet-lockbox");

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
    else:
        reply = {"password": answers[0]}
    with open(os.path.join(here, "answers.txt"), "w") as f:
        f.write("\n".join(answers[1:]) + ("\n" if answers[1:] else ""))
    print(json.dumps(reply), flush=True)
"#;

fn have(program: &str, arg: &str) -> bool {
    Command::new(program).arg(arg).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok()
}

fn have_python_secret() -> bool {
    Command::new("python3").args(["-c", "import gi; gi.require_version('Secret', '1'); from gi.repository import Secret, Gio"]).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success())
}

struct Bus {
    dir: PathBuf,
    address: String,
    bus: Child,
    daemon: Option<Child>,
}

impl Bus {
    fn new(name: &str) -> Option<Self> {
        if !have("dbus-daemon", "--version") || !have("secret-tool", "--version") {
            eprintln!("skipped: needs dbus-daemon and secret-tool");
            return None;
        }
        let dir = std::env::temp_dir().join(format!("rivet-lockbox-it-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for d in ["home", "data", "config", "runtime", "prompter"] {
            std::fs::create_dir_all(dir.join(d)).unwrap();
        }
        let socket = dir.join("bus");
        let config = format!(
            "<!DOCTYPE busconfig PUBLIC \"-//freedesktop//DTD D-Bus Bus Configuration 1.0//EN\" \"http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd\">
<busconfig><type>session</type><listen>unix:path={}</listen><auth>EXTERNAL</auth>
<limit name=\"max_match_rules_per_connection\">100000</limit>
<policy context=\"default\"><allow send_destination=\"*\" eavesdrop=\"true\"/><allow eavesdrop=\"true\"/><allow own=\"*\"/></policy></busconfig>",
            socket.display()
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

    fn command(&self, program: &str) -> Command {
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

    fn start(&mut self) {
        self.daemon = Some(self.command(BIN).spawn().unwrap());
        self.wait_for("org.rivetsoft.Lockbox1");
    }

    fn has_owner(&self, name: &str) -> bool {
        let out = self.command("gdbus").args(["call", "--address", &self.address, "--dest", "org.freedesktop.DBus", "--object-path", "/org/freedesktop/DBus", "--method", "org.freedesktop.DBus.NameHasOwner", name]).output().unwrap();
        String::from_utf8_lossy(&out.stdout).contains("true")
    }

    fn wait_for(&self, name: &str) {
        let start = Instant::now();
        while !self.has_owner(name) {
            assert!(start.elapsed() < Duration::from_secs(10), "{name} never appeared");
            std::thread::sleep(Duration::from_millis(30));
        }
    }

    fn answers(&self, lines: &[&str]) {
        std::fs::write(self.dir.join("prompter/answers.txt"), lines.iter().map(|l| format!("{l}\n")).collect::<String>()).unwrap();
    }

    fn asks(&self) -> String {
        std::fs::read_to_string(self.dir.join("prompter/asks.log")).unwrap_or_default()
    }

    fn secret_tool(&self, args: &[&str], input: Option<&str>) -> Output {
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

    fn lookup(&self, args: &[&str]) -> Option<String> {
        let mut a = vec!["lookup"];
        a.extend_from_slice(args);
        let out = self.secret_tool(&a, None);
        out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
    }

    fn lockbox(&self, args: &[&str]) -> Output {
        self.command(BIN).args(args).output().unwrap()
    }

    fn python(&self, script: &str) -> Output {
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

fn files_in(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir).map(|r| r.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
    v.sort();
    v
}

#[test]
fn secret_tool_stores_finds_locks_unlocks_and_clears() {
    let Some(mut bus) = Bus::new("tool") else { return };
    bus.start();
    assert!(bus.has_owner("org.freedesktop.secrets"));
    // Once its own name is there (what bus activation waits for), it already says it answers.
    let first = String::from_utf8_lossy(&bus.lockbox(&["status"]).stdout).into_owned();
    assert!(first.contains("Rivet Lockbox answers as the Secret Service."), "{first}");

    // No login collection yet: libsecret makes the default one, and the prompt asks for its password.
    bus.answers(&["correct horse battery"]);
    let out = bus.secret_tool(&["store", "--label", "FTP: home", "service", "rivet-test", "account", "home"], Some("sample-password"));
    assert!(out.status.success(), "store: {}", String::from_utf8_lossy(&out.stderr));
    assert!(bus.asks().contains("\"ask\": \"create\""), "{}", bus.asks());
    assert_eq!(bus.lookup(&["service", "rivet-test", "account", "home"]).as_deref(), Some("sample-password"));

    // Stored again with the same attributes, it's replaced, not doubled.
    let out = bus.secret_tool(&["store", "--label", "FTP: home", "service", "rivet-test", "account", "home"], Some("changed-password"));
    assert!(out.status.success());
    assert_eq!(bus.lookup(&["service", "rivet-test", "account", "home"]).as_deref(), Some("changed-password"));
    let out = bus.secret_tool(&["search", "--all", "service", "rivet-test"], None);
    let listing = String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    assert_eq!(listing.matches("attribute.account = home").count(), 1, "{listing}");
    assert!(listing.contains("label = FTP: home"), "{listing}");

    // On disk: one encrypted file, nothing readable in it, owned by the person alone.
    let data = bus.dir.join("data/rivet-lockbox");
    assert!(files_in(&data).contains(&"login.lockbox".to_string()), "{:?}", files_in(&data));
    let bytes = std::fs::read(data.join("login.lockbox")).unwrap();
    for needle in ["changed-password", "sample-password", "rivet-test", "FTP: home", "correct horse"] {
        assert!(!bytes.windows(needle.len()).any(|w| w == needle.as_bytes()), "{needle} is readable on disk");
    }
    use std::os::unix::fs::PermissionsExt;
    assert_eq!(std::fs::metadata(data.join("login.lockbox")).unwrap().permissions().mode() & 0o777, 0o600);
    assert_eq!(std::fs::metadata(&data).unwrap().permissions().mode() & 0o777, 0o700);

    // Locked, a lookup still finds it, and asks to unlock: a wrong password, then the right one.
    let out = bus.lockbox(&["lock"]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let status = String::from_utf8_lossy(&bus.lockbox(&["status"]).stdout).into_owned();
    assert!(status.contains("Rivet Lockbox answers as the Secret Service.") && status.contains("login\tLogin\tlocked"), "{status}");
    bus.answers(&["wrong guess", "correct horse battery"]);
    assert_eq!(bus.lookup(&["service", "rivet-test", "account", "home"]).as_deref(), Some("changed-password"));
    let asks = bus.asks();
    assert!(asks.contains("\"wrong\": true"), "{asks}");
    assert!(asks.contains("\"collection\": \"Login\""), "{asks}");

    // Dismissed, the lookup finds nothing and the keyring stays locked.
    bus.lockbox(&["lock"]);
    bus.answers(&["dismiss"]);
    assert_eq!(bus.lookup(&["service", "rivet-test", "account", "home"]), None);
    let status = String::from_utf8_lossy(&bus.lockbox(&["status"]).stdout).into_owned();
    assert!(status.contains("login\tLogin\tlocked"), "{status}");

    // A restarted daemon reads it back, locked.
    let mut d = bus.daemon.take().unwrap();
    d.kill().unwrap();
    d.wait().unwrap();
    let start = Instant::now();
    while bus.has_owner("org.rivetsoft.Lockbox1") {
        assert!(start.elapsed() < Duration::from_secs(5));
        std::thread::sleep(Duration::from_millis(20));
    }
    bus.start();
    bus.answers(&["correct horse battery"]);
    assert_eq!(bus.lookup(&["service", "rivet-test", "account", "home"]).as_deref(), Some("changed-password"));

    let out = bus.secret_tool(&["clear", "service", "rivet-test", "account", "home"], None);
    assert!(out.status.success());
    assert_eq!(bus.lookup(&["service", "rivet-test", "account", "home"]), None);
}

#[test]
fn one_keyring_owns_the_name() {
    let Some(mut bus) = Bus::new("owner") else { return };
    if !have_python_secret() {
        eprintln!("skipped: needs Python's GObject bindings");
        return;
    }
    // Another program holds org.freedesktop.secrets first.
    let mut other = bus.command("python3").args(["-c", "from gi.repository import Gio, GLib\nGio.bus_own_name(Gio.BusType.SESSION, 'org.freedesktop.secrets', Gio.BusNameOwnerFlags.NONE, None, None, None)\nGLib.MainLoop().run()"]).spawn().unwrap();
    bus.wait_for("org.freedesktop.secrets");
    bus.start();
    let status = bus.lockbox(&["status"]);
    let text = String::from_utf8_lossy(&status.stdout).into_owned();
    assert!(text.contains("python3 answers as the Secret Service, not Rivet Lockbox."), "{text}");
    // A second Rivet Lockbox in the same session refuses to start.
    let second = bus.lockbox(&["serve"]);
    assert!(!second.status.success());
    assert!(String::from_utf8_lossy(&second.stderr).contains("already running"));
    // When the other one leaves, Rivet Lockbox takes the name.
    other.kill().unwrap();
    other.wait().unwrap();
    let start = Instant::now();
    loop {
        let text = String::from_utf8_lossy(&bus.lockbox(&["status"]).stdout).into_owned();
        if text.contains("Rivet Lockbox answers as the Secret Service.") {
            break;
        }
        assert!(start.elapsed() < Duration::from_secs(10), "{text}");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// libsecret's own calls, over the encrypted transport, many sessions over: a key agreement that
/// disagreed with libsecret's even once in 256 would show here.
#[test]
fn libsecret_in_many_sessions_and_plain_sessions_over_gio() {
    let Some(mut bus) = Bus::new("libsecret") else { return };
    if !have_python_secret() {
        eprintln!("skipped: needs Python's libsecret bindings");
        return;
    }
    bus.start();
    bus.answers(&["pw-for-tests"]);
    let script = r#"
import gi, sys
gi.require_version('Secret', '1')
from gi.repository import Secret, Gio, GLib
schema = Secret.Schema.new("org.rivetsoft.Test", Secret.SchemaFlags.NONE, {"n": Secret.SchemaAttributeType.STRING})
assert Secret.password_store_sync(schema, {"n": "0"}, Secret.COLLECTION_DEFAULT, "zero", "secret-0", None)
for i in range(1, 400):
    Secret.Service.disconnect()
    assert Secret.password_store_sync(schema, {"n": str(i)}, Secret.COLLECTION_DEFAULT, "item %d" % i, "secret-%d \u00e9" % i, None)
    got = Secret.password_lookup_sync(schema, {"n": str(i)}, None)
    assert got == "secret-%d \u00e9" % i, (i, got)
service = Secret.Service.get_sync(Secret.ServiceFlags.OPEN_SESSION | Secret.ServiceFlags.LOAD_COLLECTIONS, None)
cols = {c.get_label(): c for c in service.get_collections()}
assert "Login" in cols, cols.keys()
items = service.search_sync(schema, {"n": "7"}, Secret.SearchFlags.LOAD_SECRETS | Secret.SearchFlags.UNLOCK, None)
assert len(items) == 1 and items[0].get_secret().get_text() == "secret-7 \u00e9"
assert items[0].get_label() == "item 7"
items[0].set_label_sync("seven", None)
assert service.search_sync(schema, {"n": "7"}, Secret.SearchFlags.NONE, None)[0].get_label() == "seven"
assert Secret.password_clear_sync(schema, {"n": "7"}, None)
assert Secret.password_lookup_sync(schema, {"n": "7"}, None) is None

# The plain transport, and refusals, straight over Gio in one connection.
bus = Gio.bus_get_sync(Gio.BusType.SESSION, None)
def call(path, iface, method, args, reply):
    return bus.call_sync("org.freedesktop.secrets", path, iface, method, args, GLib.VariantType(reply), Gio.DBusCallFlags.NONE, 5000, None).unpack()
_, session = call("/org/freedesktop/secrets", "org.freedesktop.Secret.Service", "OpenSession", GLib.Variant("(sv)", ("plain", GLib.Variant("s", ""))), "(vo)")
props = {"org.freedesktop.Secret.Item.Label": GLib.Variant("s", "plain one"), "org.freedesktop.Secret.Item.Attributes": GLib.Variant("a{ss}", {"kind": "plain"})}
item, prompt = call("/org/freedesktop/secrets/aliases/default", "org.freedesktop.Secret.Collection", "CreateItem", GLib.Variant("(a{sv}(oayays)b)", (props, (session, b"", b"plain secret", "text/plain"), True)), "(oo)")
assert prompt == "/" and item.startswith("/org/freedesktop/secrets/collection/login/"), item
secret = call(item, "org.freedesktop.Secret.Item", "GetSecret", GLib.Variant("(o)", (session,)), "((oayays))")[0]
assert bytes(secret[2]) == b"plain secret" and secret[3] == "text/plain", secret
unlocked, locked = call("/org/freedesktop/secrets", "org.freedesktop.Secret.Service", "SearchItems", GLib.Variant("(a{ss})", ({"kind": "plain"},)), "(aoao)")
assert unlocked == [item] and locked == [], (unlocked, locked)
assert call("/org/freedesktop/secrets", "org.freedesktop.Secret.Service", "ReadAlias", GLib.Variant("(s)", ("default",)), "(o)")[0] == "/org/freedesktop/secrets/collection/login"
assert call("/org/freedesktop/secrets", "org.freedesktop.Secret.Service", "ReadAlias", GLib.Variant("(s)", ("nothing",)), "(o)")[0] == "/"
def refused(f, name):
    try:
        f()
    except GLib.Error as e:
        assert name in e.message, (name, e.message)
        return
    raise AssertionError("not refused: " + name)
refused(lambda: call("/org/freedesktop/secrets", "org.freedesktop.Secret.Service", "OpenSession", GLib.Variant("(sv)", ("rot13", GLib.Variant("s", ""))), "(vo)"), "org.freedesktop.DBus.Error.NotSupported")
refused(lambda: call(item, "org.freedesktop.Secret.Item", "GetSecret", GLib.Variant("(o)", ("/org/freedesktop/secrets/session/nope",)), "((oayays))"), "org.freedesktop.Secret.Error.NoSession")
refused(lambda: call("/org/freedesktop/secrets/collection/login/99999", "org.freedesktop.Secret.Item", "GetSecret", GLib.Variant("(o)", (session,)), "((oayays))"), "UnknownObject")
# Locked: the item's secret is refused, and a search lists it as locked.
call("/org/freedesktop/secrets", "org.freedesktop.Secret.Service", "Lock", GLib.Variant("(ao)", ([item],)), "(aoo)")
refused(lambda: call(item, "org.freedesktop.Secret.Item", "GetSecret", GLib.Variant("(o)", (session,)), "((oayays))"), "org.freedesktop.Secret.Error.IsLocked")
unlocked, locked = call("/org/freedesktop/secrets", "org.freedesktop.Secret.Service", "SearchItems", GLib.Variant("(a{ss})", ({"kind": "plain"},)), "(aoao)")
assert unlocked == [] and locked == [item], (unlocked, locked)
print("ok")
"#;
    let out = bus.python(script);
    let text = String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success() && text.contains("ok"), "{text}");
}
