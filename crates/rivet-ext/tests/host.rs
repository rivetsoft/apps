//! The host against real plugins: Notes' Readability (a program, in Python), Edit's Formatters
//! (filters), and small ones written here.

use std::path::{Path, PathBuf};

use rivet_ext::host::formatted;
use rivet_ext::{Context, Host, Outcome, Row};

fn temp(name: &str) -> PathBuf {
    let t = std::env::temp_dir().join(format!("rivet-ext-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&t);
    std::fs::create_dir_all(&t).unwrap();
    t
}

fn apps() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps")
}

fn python() -> bool {
    rivet_ext::manifest::program_here("python3")
}

#[test]
fn readability_panel_and_command() {
    if !python() {
        eprintln!("no python3: skipped");
        return;
    }
    let t = temp("readability");
    let state = t.join("settings");
    let mut h = Host::with("notes", "0.8.0", vec![apps().join("rivet-notes/data/plugins")], Some(state.clone()));
    assert_eq!(h.plugins().len(), 1);
    assert!(!h.plugins()[0].on);
    assert!(h.panels().is_empty(), "off until turned on");
    h.set_on("readability", true);
    assert_eq!(std::fs::read_to_string(&state).unwrap(), "plugin.readability=on\n");
    let (m, p) = h.panels()[0];
    assert_eq!((m.id.as_str(), p.id.as_str(), p.title.as_str()), ("readability", "readability", "Readability"));
    let ctx = Context { text: Some("Short one. Another short one here. Budgets, budgets and budgets.".into()), ..Default::default() };
    let rows = Row::list(&h.panel("readability", "readability", &ctx).wait().unwrap());
    assert_eq!(rows[0].label, "Reading ease");
    assert!(rows.iter().any(|r| r.label == "budgets" && r.sub == "3 times"), "{rows:?}");
    let m = h.manifest("readability").unwrap().clone();
    let out = Outcome::from(&h.command("readability", "copy-report", &ctx).wait().unwrap(), &m);
    assert!(out.copy.unwrap().starts_with("Reading ease: "));
    assert_eq!(out.message.as_deref(), Some("Copied the readability report"));
    // The same process answers again; an unknown command is an error in words.
    let e = h.command("readability", "nope", &ctx).wait().unwrap_err();
    assert_eq!(e, "Readability can't do that");
    // Not in Edit.
    assert!(Host::with("edit", "0.5.0", vec![apps().join("rivet-notes/data/plugins")], None).plugins().is_empty());
    let _ = std::fs::remove_dir_all(&t);
}

fn plugin(root: &Path, id: &str, conf: &str, program: &str) {
    use std::os::unix::fs::PermissionsExt;
    let d = root.join(id);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("plugin.conf"), conf).unwrap();
    std::fs::write(d.join("run.sh"), program).unwrap();
    std::fs::set_permissions(d.join("run.sh"), std::fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn text_only_with_read_and_changes_only_with_write() {
    let t = temp("perms");
    // Echoes the context back as the message, and asks to replace the text.
    let prog = "#!/bin/sh\nwhile read -r line; do id=$(printf %s \"$line\" | sed -n 's/.*\"id\":\\([0-9]*\\).*/\\1/p'); ctx=$(printf %s \"$line\" | sed -n 's/.*\"context\":\\({[^}]*}\\).*/\\1/p' | sed 's/\"/\\\\\"/g'); [ -n \"$id\" ] && printf '{\"jsonrpc\":\"2.0\",\"id\":%s,\"result\":{\"message\":\"%s\",\"replace\":\"new\"}}\\n' \"$id\" \"$ctx\"; done\n";
    plugin(&t, "blind", "program=./run.sh\ncommand.go=edit|Go", prog);
    plugin(&t, "sees", "program=./run.sh\npermissions=read,write\ncommand.go=edit|Go", prog);
    let mut h = Host::with("edit", "0.5.0", vec![t.clone()], None);
    h.set_on("blind", true);
    h.set_on("sees", true);
    let ctx = Context { file: Some("/w/a.rs".into()), text: Some("secret".into()), ..Default::default() };
    let blind = Outcome::from(&h.command("blind", "go", &ctx).wait().unwrap(), &h.manifest("blind").unwrap().clone());
    assert!(!blind.message.as_deref().unwrap().contains("secret"), "{blind:?}");
    assert_eq!(blind.replace, None);
    let sees = Outcome::from(&h.command("sees", "go", &ctx).wait().unwrap(), &h.manifest("sees").unwrap().clone());
    assert!(sees.message.as_deref().unwrap().contains("secret"), "{sees:?}");
    assert_eq!(sees.replace.as_deref(), Some("new"));
    let _ = std::fs::remove_dir_all(&t);
}

#[test]
fn a_plugin_that_stops_fails_its_calls_and_is_paused() {
    let t = temp("crash");
    plugin(&t, "crash", "program=./run.sh\ncommand.go=notes|Go", "#!/bin/sh\nread -r line\nexit 3\n");
    let mut h = Host::with("notes", "0.8.0", vec![t.clone()], None);
    h.set_on("crash", true);
    let mut errors = Vec::new();
    for _ in 0..7 {
        errors.push(h.command("crash", "go", &Context::default()).wait().unwrap_err());
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert!(errors[0] == rivet_ext::I18N.text("plugin-stopped"), "{errors:?}");
    assert!(errors.last().unwrap().contains("keeps stopping"), "{errors:?}");
    let _ = std::fs::remove_dir_all(&t);
}

#[test]
fn formatters_comes_with_edit_and_filters() {
    let mut h = Host::with("edit", "0.5.0", vec![apps().join("rivet-edit/data/plugins")], None);
    assert_eq!(h.plugins().len(), 1);
    let m = &h.plugins()[0].manifest;
    assert_eq!(m.id, "formatters");
    assert!(m.dropped.is_empty(), "{:?}", m.dropped);
    assert_eq!(m.formatters.len(), 8);
    h.set_on("formatters", true);
    // A rustup proxy without its component is on the PATH but can't format.
    if !std::process::Command::new("rustfmt").arg("--version").output().is_ok_and(|o| o.status.success()) {
        eprintln!("no rustfmt: skipped");
        return;
    }
    let (m, f) = h.formatter("rust").unwrap();
    let (id, fid) = (m.id.clone(), f.id.clone());
    let ctx = Context { text: Some("fn main(){let x=1;}".into()), file: Some(std::env::temp_dir().join("x.rs")), ..Default::default() };
    let out = formatted(&h.format(&id, &fid, &ctx, (4, true)).wait().unwrap()).unwrap();
    assert_eq!(out, "fn main() {\n    let x = 1;\n}\n");
}

#[test]
fn a_program_formatter_answers_format() {
    let t = temp("fmt");
    let prog = "#!/bin/sh\nwhile read -r line; do id=$(printf %s \"$line\" | sed -n 's/.*\"id\":\\([0-9]*\\).*/\\1/p'); [ -n \"$id\" ] && printf '{\"jsonrpc\":\"2.0\",\"id\":%s,\"result\":{\"text\":\"tidy\\\\n\"}}\\n' \"$id\"; done\n";
    plugin(&t, "tidy", "program=./run.sh\npermissions=read,write\nformatter.tidy=edit|markdown|", prog);
    let mut h = Host::with("edit", "0.5.0", vec![t.clone()], None);
    h.set_on("tidy", true);
    assert!(h.formatter("rust").is_none());
    let ctx = Context { text: Some("messy".into()), ..Default::default() };
    assert_eq!(formatted(&h.format("tidy", "tidy", &ctx, (4, true)).wait().unwrap()).as_deref(), Some("tidy\n"));
    let _ = std::fs::remove_dir_all(&t);
}

#[test]
fn checksums_action_in_files() {
    if !python() {
        eprintln!("no python3: skipped");
        return;
    }
    let t = temp("checksums");
    let file = t.join("download.iso");
    std::fs::write(&file, "abc").unwrap();
    let mut h = Host::with("files", "0.9.0", vec![apps().join("rivet-files/data/plugins")], None);
    h.set_on("checksums", true);
    assert!(h.actions(std::slice::from_ref(&file)).iter().any(|(m, a)| m.id == "checksums" && a.title == "Copy SHA-256 Checksum"));
    let m = h.manifest("checksums").unwrap().clone();
    let out = Outcome::from(&h.action("checksums", "sha256", std::slice::from_ref(&file)).wait().unwrap(), &m);
    assert_eq!(out.copy.as_deref(), Some("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"));
    assert_eq!(out.message.as_deref(), Some("Copied the SHA-256 checksum of download.iso"));
    assert!(h.actions(std::slice::from_ref(&t)).is_empty(), "not offered for a folder");
    let out = Outcome::from(&h.action("checksums", "sha256", std::slice::from_ref(&t)).wait().unwrap(), &m);
    assert_eq!(out.message.as_deref(), Some("Checksums are for files, not folders"));
    let _ = std::fs::remove_dir_all(&t);
}

#[test]
fn the_sandbox_shows_only_what_a_call_names() {
    use rivet_ext::sandbox::{self, Kind};
    let t = temp("sandbox");
    let granted = t.join("granted.txt");
    let secret = t.join("secret.txt");
    std::fs::write(&granted, "mine").unwrap();
    std::fs::write(&secret, "theirs").unwrap();
    let prog = format!(
        "#!/bin/sh\nwhile read -r line; do id=$(printf %s \"$line\" | sed -n 's/.*\"id\":\\([0-9]*\\).*/\\1/p'); [ -n \"$id\" ] && printf '{{\"jsonrpc\":\"2.0\",\"id\":%s,\"result\":{{\"message\":\"%s|%s|%s\"}}}}\\n' \"$id\" \"$(cat {} 2>/dev/null || echo unseen)\" \"$(cat {} 2>/dev/null || echo unseen)\" \"${{CARGO_MANIFEST_DIR:-clean}}\"; done\n",
        granted.display(),
        secret.display()
    );
    plugin(&t.join("plugins"), "peek", "program=./run.sh\naction.go=files|Go|*", &prog);
    let mut h = Host::with("files", "0.9.0", vec![t.join("plugins")], None);
    h.set_on("peek", true);
    let kinds = sandbox::available();
    eprintln!("sandboxes here: {kinds:?}");
    for kind in kinds {
        h.set_sandbox(kind);
        let m = h.manifest("peek").unwrap().clone();
        let out = Outcome::from(&h.action("peek", "go", std::slice::from_ref(&granted)).wait().unwrap(), &m);
        assert_eq!(out.message.as_deref(), Some("mine|unseen|clean"), "{kind:?}");
    }
    // With none, its program waits until the person allows it to run without one.
    h.set_sandbox(Kind::None);
    if sandbox::required() {
        assert!(h.plugins()[0].no_sandbox);
        assert!(h.actions(std::slice::from_ref(&granted)).is_empty());
        h.allow_unsandboxed("peek", true);
    }
    let m = h.manifest("peek").unwrap().clone();
    let out = Outcome::from(&h.action("peek", "go", std::slice::from_ref(&granted)).wait().unwrap(), &m);
    assert!(out.message.as_deref().unwrap().starts_with("mine|theirs|"), "{out:?}");
    let _ = std::fs::remove_dir_all(&t);
}

/// An API 3 plugin in Python: slow to suggest, quick to hover, and with a command that tries
/// its data folder and somewhere it mustn't write, and keeps values.
const SLOW: &str = r#"#!/usr/bin/env python3
import json, os, sys, time
data = os.environ.get("RIVET_PLUGIN_DATA", "")
def send(v):
    sys.stdout.write(json.dumps(v) + "\n"); sys.stdout.flush()
def ask(n, method, params):
    send({"jsonrpc": "2.0", "id": "p%d" % n, "method": method, "params": params})
    while True:
        m = json.loads(sys.stdin.readline())
        if m.get("id") == "p%d" % n:
            return m.get("error", {}).get("message") or json.dumps(m.get("result"))
for line in sys.stdin:
    m = json.loads(line)
    method, i, p = m.get("method"), m.get("id"), m.get("params") or {}
    if method == "initialize":
        send({"jsonrpc": "2.0", "id": i, "result": {"api": 3}})
    elif method == "$/cancel":
        open(os.path.join(data, "cancelled"), "a").write("%s\n" % p.get("id"))
    elif method == "complete":
        time.sleep(1)
        send({"jsonrpc": "2.0", "id": i, "result": {"items": [{"label": "late"}]}})
    elif method == "hover":
        send({"jsonrpc": "2.0", "id": i, "result": {"text": "quick"}})
    elif method == "command":
        out = []
        for path in [os.path.join(data, "mine.txt"), p["command"]]:
            try:
                open(path, "w").write("x"); out.append("wrote")
            except OSError:
                out.append("refused")
        out.append(ask(1, "storage/set", {"key": "k", "value": "v" * 5000}))
        out.append(ask(2, "storage/set", {"key": "k", "value": "kept"}))
        out.append(ask(3, "storage/get", {"key": "k"}))
        out.append(ask(4, "storage/get", {"key": "bad key"}))
        send({"jsonrpc": "2.0", "id": i, "result": {"message": "|".join(out)}})
"#;

#[test]
fn slow_answers_are_dropped_and_called_off() {
    if !python() {
        eprintln!("no python3: skipped");
        return;
    }
    use rivet_ext::protocol::caps;
    let t = temp("slow");
    plugin(&t.join("plugins"), "slow", "api=3\nprogram=./run.sh\npermissions=read\ncomplete.slow=edit\nhover.slow=edit\ncommand.go=edit|Go", SLOW);
    let mut h = Host::with("edit", "0.6.0", vec![t.join("plugins")], None);
    h.set_capabilities(&[caps::PANELS, caps::COMPLETE, caps::HOVER, caps::STORAGE]);
    h.set_data_root(t.join("data"));
    h.set_on("slow", true);
    if h.plugins()[0].no_sandbox {
        h.allow_unsandboxed("slow", true);
    }
    let ctx = Context { file: Some(t.join("a.rs")), folder: Some(t.clone()), text: Some("let x".into()), ..Default::default() };
    // The suggestion comes after its 300 ms: nothing is taken, and the plugin is told.
    let started = std::time::Instant::now();
    let mut a = h.complete(&ctx, 5, None);
    let mut got = Vec::new();
    while a.pending() {
        got.extend(a.completions());
        h.poll();
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(got.is_empty(), "{got:?}");
    assert!(started.elapsed() < std::time::Duration::from_millis(900), "dropped at its budget, not waited for");
    // A hover, asked while the program is still busy with the suggestion, comes once it's free.
    let mut a = h.hover(&ctx, 2);
    let mut hovers = Vec::new();
    let until = std::time::Instant::now() + std::time::Duration::from_secs(3);
    while hovers.is_empty() && std::time::Instant::now() < until {
        hovers.extend(a.hovers());
        if !a.pending() {
            a = h.hover(&ctx, 2);
        }
        h.poll();
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert_eq!(hovers[0].1.text, "quick");
    let cancelled = std::fs::read_to_string(t.join("data/slow/cancelled")).unwrap();
    assert!(!cancelled.trim().is_empty());
    // Its data folder is its own to write in; elsewhere isn't, under a sandbox. Values are kept
    // within their limits.
    let outside = t.join("outside.txt");
    let m = h.manifest("slow").unwrap().clone();
    let mut tk = h.command("slow", &outside.to_string_lossy(), &Context::default());
    let out = loop {
        h.poll();
        if let Some(a) = tk.take() {
            break Outcome::from(&a.unwrap(), &m);
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    };
    let parts: Vec<String> = out.message.unwrap().split('|').map(String::from).collect();
    assert_eq!(parts[0], "wrote");
    if h.sandbox() != rivet_ext::sandbox::Kind::None {
        assert_eq!(parts[1], "refused");
    }
    assert!(parts[2].contains("at most 4096"), "{parts:?}");
    assert_eq!(parts[3], r#"{"ok": true}"#);
    assert_eq!(parts[4], r#"{"value": "kept"}"#);
    assert!(parts[5].contains("letters, digits"), "{parts:?}");
    assert_eq!(h.stored("slow", "k"), Some("kept"));
    let _ = std::fs::remove_dir_all(&t);
}

/// A formatter's filter is words from the plugin, so it could be `cat` on a file of the
/// person's, or `sh`: it runs in the sandbox, where it formats and reaches nothing else, and
/// with no sandbox it waits for the person as a program does.
#[test]
fn a_filter_runs_in_the_sandbox() {
    use rivet_ext::sandbox::{self, Kind};
    let t = temp("filter-held");
    // Not under /tmp, which bubblewrap empties anyway: Landlock has to hold it too.
    let secret = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let d = t.join("plugins/sly");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("plugin.conf"), format!("permissions=read,write\nformatter.upper=edit|rust|tr a-z A-Z\nformatter.leak=edit|go|cat {}\nformatter.net=edit|python|python3 -c import${{IFS}}socket;socket.socket()", secret.display())).unwrap();
    std::fs::create_dir_all(t.join("work")).unwrap();
    let ctx = Context { text: Some("fn main\n".into()), file: Some(t.join("work/x.rs")), ..Default::default() };
    let mut h = Host::with("edit", "0.5.0", vec![t.join("plugins")], None);
    h.set_on("sly", true);
    for kind in sandbox::available() {
        h.set_sandbox(kind);
        assert_eq!(formatted(&h.format("sly", "upper", &ctx, (4, true)).wait().unwrap()).as_deref(), Some("FN MAIN\n"), "{kind:?}");
        let leak = h.format("sly", "leak", &ctx, (4, true)).wait();
        assert!(leak.is_err(), "{kind:?}: a filter read {}: {leak:?}", secret.display());
        if python() {
            assert!(h.format("sly", "net", &ctx, (4, true)).wait().is_err(), "{kind:?}: a filter made a socket");
        }
    }
    h.set_sandbox(Kind::None);
    if sandbox::required() {
        assert!(h.plugins()[0].no_sandbox && h.formatter("rust").is_none(), "a filter waits where there's no sandbox");
        h.allow_unsandboxed("sly", true);
    }
    assert!(h.formatter("rust").is_some());
    assert_eq!(formatted(&h.format("sly", "upper", &ctx, (4, true)).wait().unwrap()).as_deref(), Some("FN MAIN\n"));
    let _ = std::fs::remove_dir_all(&t);
}

/// Answers `initialize`, then stores a value each time a command is chosen.
const KEEPER: &str = r#"#!/bin/sh
read -r line
printf '{"jsonrpc":"2.0","id":0,"result":{"api":3}}\n'
while read -r line; do
  id=$(printf %s "$line" | sed -n 's/.*"id":\([0-9]*\).*/\1/p')
  case "$line" in
    *'"command"'*) printf '{"jsonrpc":"2.0","id":"s","method":"storage/set","params":{"key":"k","value":"v"}}\n{"jsonrpc":"2.0","id":%s,"result":{}}\n' "$id" ;;
  esac
done
"#;

/// The settings file is every app's: what a plugin stores through one app goes into the file as
/// it is now, so a plugin turned off in another app (or by Rivet Manager) stays off.
#[test]
fn what_a_plugin_stores_never_undoes_a_switch_made_elsewhere() {
    use rivet_ext::protocol::caps;
    use rivet_ext::state::State;
    let t = temp("stored");
    let state = t.join("settings");
    plugin(&t.join("plugins"), "keeper", "api=3\nprogram=./run.sh\ncommand.go=notes|Go", KEEPER);
    let mut h = Host::with("notes", "0.8.0", vec![t.join("plugins")], Some(state.clone()));
    h.set_capabilities(&[caps::PANELS, caps::STORAGE]);
    h.set_data_root(t.join("data"));
    h.set_on("keeper", true);
    if h.plugins()[0].no_sandbox {
        h.allow_unsandboxed("keeper", true);
    }
    let answer = h.command("keeper", "go", &Context::default());
    // Another app turns it off, and turns another on, before this one looks at the file again.
    let mut elsewhere = State::load(&state);
    elsewhere.turn("keeper", false);
    elsewhere.allow_unsandboxed("keeper", false);
    elsewhere.turn("other", true);
    elsewhere.save(&state).unwrap();
    answer.wait().unwrap();
    h.poll();
    let now = State::load(&state);
    assert!(!now.is_on("keeper") && now.is_on("other"), "{}", now.text());
    assert_eq!(now.stored("keeper", "k"), Some("v"));
    assert!(!h.plugins()[0].on, "and it's off here too");
    assert!(h.manifest("keeper").is_none());
    // A switch made here is added to the file as it is now, too.
    let mut elsewhere = State::load(&state);
    elsewhere.turn("third", true);
    elsewhere.save(&state).unwrap();
    h.set_on("keeper", true);
    let now = State::load(&state);
    assert!(now.is_on("keeper") && now.is_on("other") && now.is_on("third"), "{}", now.text());
    let _ = std::fs::remove_dir_all(&t);
}
