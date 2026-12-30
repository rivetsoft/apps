//! Rivet Lockbox on a private session bus, driven by the Secret Service's real clients:
//! libsecret's secret-tool and Python's libsecret and Gio bindings. Nothing here touches the
//! session it runs in: the bus, home, data and config folders are all temporary, and the bus
//! starts nothing on its own. Skipped, saying so, where dbus-daemon, secret-tool or Python's
//! bindings aren't installed.

mod common;

use common::{Bus, files_in, have, have_python_secret};
use std::time::{Duration, Instant};

/// Asks for a new password for the login collection and prints the prompt's Completed.
const CHANGE: &str = r#"
from gi.repository import Gio, GLib
bus = Gio.bus_get_sync(Gio.BusType.SESSION, None)
name = "org.rivetsoft.Lockbox1"
p = bus.call_sync(name, "/org/rivetsoft/Lockbox1", name, "ChangePassword", GLib.Variant("(s)", ("login",)), None, Gio.DBusCallFlags.NONE, 5000, None).unpack()[0]
loop, out = GLib.MainLoop(), []
def done(conn, sender, path, iface, signal, params):
    out.append(tuple(params))
    loop.quit()
bus.signal_subscribe(name, "org.freedesktop.Secret.Prompt", "Completed", p, None, Gio.DBusSignalFlags.NONE, done)
bus.call_sync(name, p, "org.freedesktop.Secret.Prompt", "Prompt", GLib.Variant("(s)", ("",)), None, Gio.DBusCallFlags.NONE, 5000, None)
GLib.timeout_add(30000, loop.quit)
loop.run()
print(out)
"#;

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

    // A new password through ChangePassword's prompt (Settings' button), after a wrong one.
    if have_python_secret() {
        bus.answers(&["wrong guess>new horse", "correct horse battery>new horse"]);
        let out = bus.python(CHANGE);
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "[(False, True)]", "{}", String::from_utf8_lossy(&out.stderr));
        assert!(bus.asks().contains("\"ask\": \"change\""), "{}", bus.asks());
        // It stays unlocked, with the new data key: saving needs no password.
        bus.answers(&[]);
        let out = bus.secret_tool(&["store", "--label", "after", "service", "rivet-test", "account", "after"], Some("after-change"));
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        bus.lockbox(&["lock"]);
        bus.answers(&["new horse"]);
        assert_eq!(bus.lookup(&["service", "rivet-test", "account", "home"]).as_deref(), Some("changed-password"));
        assert_eq!(bus.lookup(&["service", "rivet-test", "account", "after"]).as_deref(), Some("after-change"));
    }

    let out = bus.secret_tool(&["clear", "service", "rivet-test", "account", "home"], None);
    assert!(out.status.success());
    assert_eq!(bus.lookup(&["service", "rivet-test", "account", "home"]), None);
}

#[test]
fn it_stops_when_the_session_bus_goes_away() {
    let Some(mut bus) = Bus::new("gone") else { return };
    bus.start();
    bus.bus.kill().unwrap();
    let _ = bus.bus.wait();
    let daemon = bus.daemon.as_mut().unwrap();
    let start = Instant::now();
    loop {
        if let Some(status) = daemon.try_wait().unwrap() {
            assert!(status.success(), "{status}");
            break;
        }
        assert!(start.elapsed() < Duration::from_secs(10), "still running after its bus went away");
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn another_keyrings_passwords_are_never_hidden() {
    // GNOME Keyring's files are here and it can be started; Rivet Lockbox has nothing yet.
    let Some(mut bus) = Bus::new("waits") else { return };
    std::fs::create_dir_all(bus.dir.join("data/keyrings")).unwrap();
    std::fs::write(bus.dir.join("data/keyrings/login.keyring"), b"").unwrap();
    bus.activates("org.freedesktop.secrets", "/bin/false");
    bus.start();
    let status = String::from_utf8_lossy(&bus.lockbox(&["status"]).stdout).into_owned();
    assert!(status.contains("GNOME Keyring answers as the Secret Service, not Rivet Lockbox."), "{status}");
    assert!(!bus.has_owner("org.freedesktop.secrets"));
    drop(bus);

    // Files left behind by a keyring that's gone: nothing would answer, so Rivet Lockbox does.
    let Some(mut bus) = Bus::new("leftover") else { return };
    std::fs::create_dir_all(bus.dir.join("data/keyrings")).unwrap();
    std::fs::write(bus.dir.join("data/keyrings/login.keyring"), b"").unwrap();
    bus.start();
    let status = String::from_utf8_lossy(&bus.lockbox(&["status"]).stdout).into_owned();
    assert!(status.contains("Rivet Lockbox answers as the Secret Service."), "{status}");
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

/// A prompter agent on the bus (as Rivet Shell is) answers instead of the program, through the
/// pipe it's handed; when it leaves, the program answers again.
#[test]
fn a_registered_agent_draws_the_prompts() {
    let Some(mut bus) = Bus::new("agent") else { return };
    if !have_python_secret() {
        eprintln!("skipped: needs Python's GObject bindings");
        return;
    }
    bus.start();
    let log = bus.dir.join("agent.log");
    let agent = format!(
        r#"
import os, json
from gi.repository import Gio, GLib
xml = '''<node><interface name="org.rivetsoft.Lockbox1.Prompter">
<method name="Ask"><arg type="s" direction="in"/><arg type="s" direction="in"/><arg type="s" direction="in"/><arg type="s" direction="in"/><arg type="b" direction="in"/><arg type="h" direction="in"/></method>
<method name="Cancel"><arg type="s" direction="in"/></method></interface></node>'''
bus = Gio.bus_get_sync(Gio.BusType.SESSION, None)
def call(conn, sender, path, iface, method, params, inv):
    if method == "Ask":
        _id, kind, collection, app, wrong, h = params.unpack()
        fd = inv.get_message().get_unix_fd_list().get(h)
        with open("{log}", "a") as f:
            f.write(json.dumps([kind, collection, wrong]) + "\n")
        os.write(fd, (json.dumps({{"password": "agent-password"}}) + "\n").encode())
        os.close(fd)
    inv.return_value(None)
bus.register_object("/test/Prompter", Gio.DBusNodeInfo.new_for_xml(xml).interfaces[0], call, None, None)
bus.call_sync("org.rivetsoft.Lockbox1", "/org/rivetsoft/Lockbox1", "org.rivetsoft.Lockbox1", "RegisterPrompter", GLib.Variant("(o)", ("/test/Prompter",)), None, Gio.DBusCallFlags.NONE, 5000, None)
print("ready", flush=True)
GLib.MainLoop().run()
"#,
        log = log.display()
    );
    let mut child = bus.command("python3").arg("-c").arg(&agent).stdout(std::process::Stdio::piped()).spawn().unwrap();
    let mut line = String::new();
    std::io::BufRead::read_line(&mut std::io::BufReader::new(child.stdout.take().unwrap()), &mut line).unwrap();
    assert_eq!(line.trim(), "ready");
    // The program would give another password: the agent's is the one used.
    bus.answers(&["program-password"]);
    let out = bus.secret_tool(&["store", "--label", "x", "k", "v"], Some("s"));
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let asked = std::fs::read_to_string(&log).unwrap();
    assert!(asked.contains("[\"create\", \"Login\", false]"), "{asked}");
    assert!(bus.asks().is_empty(), "the program was asked too: {}", bus.asks());
    bus.lockbox(&["lock"]);
    assert_eq!(bus.lookup(&["k", "v"]).as_deref(), Some("s"));
    assert!(std::fs::read_to_string(&log).unwrap().contains("[\"unlock\", \"Login\", false]"));
    // The agent leaves; the program takes over.
    child.kill().unwrap();
    child.wait().unwrap();
    std::thread::sleep(Duration::from_millis(300));
    bus.lockbox(&["lock"]);
    bus.answers(&["agent-password"]);
    assert_eq!(bus.lookup(&["k", "v"]).as_deref(), Some("s"));
    assert!(bus.asks().contains("unlock"), "{}", bus.asks());
}

/// Asks for app ids' secrets as the portal would, holding its name when `as_portal`, and prints
/// each answer's response and secret in hex.
const PORTAL: &str = r#"
import os, sys
from gi.repository import Gio, GLib
bus = Gio.bus_get_sync(Gio.BusType.SESSION, None)
if sys.argv[1] == "portal":
    bus.call_sync("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "RequestName", GLib.Variant("(su)", ("org.freedesktop.portal.Desktop", 4)), None, Gio.DBusCallFlags.NONE, 5000, None)
for app in sys.argv[2:]:
    r, w = os.pipe()
    fds = Gio.UnixFDList.new()
    h = fds.append(w)
    os.close(w)
    args = GLib.Variant("(osha{sv})", ("/org/freedesktop/portal/desktop/request/1_1/t", app, h, {}))
    out, _ = bus.call_with_unix_fd_list_sync("org.rivetsoft.Lockbox1", "/org/freedesktop/portal/desktop", "org.freedesktop.impl.portal.Secret", "RetrieveSecret", args, None, Gio.DBusCallFlags.NONE, 30000, fds, None)
    fds = None
    data = b""
    while True:
        chunk = os.read(r, 4096)
        if not chunk:
            break
        data += chunk
    os.close(r)
    print(out.unpack()[0], data.hex())
"#;

#[test]
fn the_secret_portal_gives_each_app_its_own_secret() {
    let Some(mut bus) = Bus::new("portal") else { return };
    if !have_python_secret() {
        eprintln!("skipped: needs Python's GObject bindings");
        return;
    }
    bus.start();
    let run = |who: &str, apps: &[&str]| {
        let mut c = bus.command("python3");
        c.arg("-c").arg(PORTAL).arg(who).args(apps);
        let out = c.output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).lines().map(|l| l.split_once(' ').map(|(r, s)| (r.to_string(), s.to_string())).unwrap_or((l.to_string(), String::new()))).collect::<Vec<_>>()
    };
    // No login collection yet: the prompt makes one, then the app gets 64 bytes.
    bus.answers(&["portal password"]);
    let first = run("portal", &["org.example.Notes", "org.example.Notes", "org.example.Mail"]);
    assert_eq!(first[0].0, "0");
    assert_eq!(first[0].1.len(), 128, "{first:?}");
    assert_eq!(first[0], first[1], "the same app gets the same secret");
    assert_ne!(first[0].1, first[2].1, "another app gets another");
    // Locked, it asks to unlock first, and the secret stays.
    bus.lockbox(&["lock"]);
    bus.answers(&["portal password"]);
    assert_eq!(run("portal", &["org.example.Notes"])[0], first[0]);
    assert!(bus.asks().contains("\"ask\": \"unlock\""), "{}", bus.asks());
    // Anyone but the portal gets nothing.
    let other = run("other", &["org.example.Notes"]);
    assert_eq!(other[0], ("2".to_string(), String::new()));
}

#[test]
fn import_copies_from_the_keyring_that_answers() {
    let Some(mut bus) = Bus::new("import") else { return };
    if !have("gnome-keyring-daemon", "--version") {
        eprintln!("skipped: needs gnome-keyring-daemon to import from");
        return;
    }
    // GNOME Keyring answers first, its login keyring unlocked with a password on standard input.
    let mut gk = bus.command("gnome-keyring-daemon").args(["--unlock", "--foreground", "--components=secrets"]).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn().unwrap();
    {
        use std::io::Write;
        let mut stdin = gk.stdin.take().unwrap();
        stdin.write_all(b"gnome password").unwrap();
    }
    bus.wait_for("org.freedesktop.secrets");
    for (account, secret) in [("one", "first secret"), ("two", "second secret")] {
        let out = bus.secret_tool(&["store", "--label", &format!("Test {account}"), "service", "rivet-import", "account", account], Some(secret));
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    }
    bus.start();
    let status = String::from_utf8_lossy(&bus.lockbox(&["status"]).stdout).into_owned();
    assert!(!status.contains("Rivet Lockbox answers as the Secret Service."), "{status}");

    // Rivet Lockbox makes its login collection, then copies both.
    bus.answers(&["lockbox password"]);
    let out = bus.lockbox(&["import"]);
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "Imported 2, skipped 0 already here", "{}", String::from_utf8_lossy(&out.stderr));
    let out = bus.lockbox(&["import"]);
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "Imported 0, skipped 2 already here", "{}", String::from_utf8_lossy(&out.stderr));

    // GNOME Keyring goes; Rivet Lockbox takes the name and has them.
    gk.kill().unwrap();
    gk.wait().unwrap();
    let start = Instant::now();
    while !String::from_utf8_lossy(&bus.lockbox(&["status"]).stdout).contains("Rivet Lockbox answers as the Secret Service.") {
        assert!(start.elapsed() < Duration::from_secs(10), "Rivet Lockbox didn't take the name");
        std::thread::sleep(Duration::from_millis(50));
    }
    assert_eq!(bus.lookup(&["service", "rivet-import", "account", "two"]).as_deref(), Some("second secret"));
}
