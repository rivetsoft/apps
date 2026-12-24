//! The examples run under the apps' own host (rivet-ext), the way Rivet Notes and Rivet Edit
//! run them: events in, status items, diagnostics and requests out, and edits answered as the
//! app would answer them.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use rivet_ext::host::{Ask, Incoming, Request};
use rivet_ext::protocol::{self, Applied, EventKind, Severity, caps};
use rivet_ext::{Context, Host, Outcome, Ticket};

/// The example's program, built by `cargo test` beside the tests (or built now when it isn't).
fn example(name: &str) -> PathBuf {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let target = std::env::var_os("CARGO_TARGET_DIR").map(PathBuf::from).unwrap_or_else(|| manifest.join("../../target"));
    let bin = target.join("debug/examples").join(name);
    if !bin.is_file() {
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
        assert!(std::process::Command::new(cargo).args(["build", "-p", "rivet-plugin", "--example", name]).status().unwrap().success());
    }
    bin
}

/// A plugins folder holding the example, as it would be installed, with `conf` for its plugin.conf.
fn install(name: &str, conf: Option<&str>) -> PathBuf {
    let root = std::env::temp_dir().join(format!("rivet-plugin-e2e-{name}-{}-{}", std::process::id(), conf.map_or(0, str::len)));
    let _ = std::fs::remove_dir_all(&root);
    let dir = root.join(name);
    std::fs::create_dir_all(&dir).unwrap();
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples").join(name);
    let text = conf.map(String::from).unwrap_or_else(|| std::fs::read_to_string(src.join("plugin.conf")).unwrap());
    std::fs::write(dir.join("plugin.conf"), text).unwrap();
    std::fs::copy(example(name), dir.join(name)).unwrap();
    root
}

fn host(app: &str, root: &Path, id: &str, caps: &[&str]) -> Host {
    let mut h = Host::with(app, "0.9.0", vec![root.to_path_buf()], None);
    h.set_capabilities(caps);
    h.set_on(id, true);
    if h.plugins()[0].no_sandbox {
        h.allow_unsandboxed(id, true);
    }
    assert!(h.plugins()[0].manifest.dropped.is_empty(), "{:?}", h.plugins()[0].manifest.dropped);
    h
}

/// Polls like a window's frames until `done` says so, or fails after five seconds.
fn frames<T>(h: &mut Host, mut done: impl FnMut(&mut Host, Vec<Incoming>) -> Option<T>) -> T {
    let until = Instant::now() + Duration::from_secs(5);
    loop {
        let got = h.poll();
        if let Some(t) = done(h, got) {
            return t;
        }
        assert!(Instant::now() < until, "nothing came");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn status(h: &Host) -> Option<String> {
    h.statuses().first().map(|(_, _, s)| s.text.clone())
}

const NOTES: &[&str] = &[caps::EVENTS, caps::DOCUMENT_READ, caps::DOCUMENT_EDIT, caps::COMMAND_KEYS, caps::STATUS_BAR, caps::PANELS];

fn note(dir: &Path, text: &str, version: u64, cursor: usize) -> Context {
    Context { file: Some(dir.join("Today.md")), folder: Some(dir.to_path_buf()), text: Some(text.into()), selection: Some((cursor, cursor)), language: Some("markdown".into()), version }
}

/// Answers a command's requests as Notes does, against `text`, until its outcome is in.
fn answer_as_the_app(h: &mut Host, ticket: &mut Ticket, text: &mut String, version: &mut u64, cursor: usize, dir: &Path) -> Result<Outcome, String> {
    let m = h.manifest("word-goal").cloned().unwrap();
    frames(h, |h, got| {
        for i in got {
            let Incoming::Request(r) = i else { continue };
            answer(h, &r, text, version, cursor, dir);
        }
        ticket.take().map(|a| a.map(|v| Outcome::from(&v, &m)))
    })
}

fn answer(h: &mut Host, r: &Request, text: &mut String, version: &mut u64, cursor: usize, dir: &Path) {
    match &r.ask {
        Ask::Read => h.answer_read(r, &note(dir, text, *version, cursor)),
        Ask::Edit(e) if e.version != *version => h.answer(r, Ok(Applied { applied: false, version: *version, reason: Some("the note changed".into()) }.to_json())),
        Ask::Edit(e) => {
            *text = protocol::apply(text, &e.edits).unwrap();
            *version += 1;
            h.answer(r, Ok(Applied { applied: true, version: *version, reason: None }.to_json()));
        }
    }
}

#[test]
fn word_goal_in_notes() {
    let root = install("word-goal", None);
    let mut h = host("notes", &root, "word-goal", NOTES);
    assert_eq!(h.keybindings(), [("word-goal".to_string(), "date".to_string(), "Ctrl+Alt+D".to_string())]);
    assert!(h.statuses().is_empty(), "nothing until the program says so");

    // Opening a note starts the program, and its count comes back as a status item.
    h.event(EventKind::Open, &note(&root, "One two three.", 1, 0));
    frames(&mut h, |h, _| (status(h).as_deref() == Some("3 of 500 words")).then_some(()));
    assert_eq!(h.api_of("word-goal"), 2);

    // Typing: only the last change is sent, once it pauses.
    for (i, t) in ["One two three. Four", "One two three. Four five", "One two three. Four five six"].iter().enumerate() {
        h.event(EventKind::Change, &note(&root, t, 2 + i as u64, 0));
    }
    assert_eq!(status(&h).as_deref(), Some("3 of 500 words"));
    frames(&mut h, |h, _| (status(h).as_deref() == Some("6 of 500 words")).then_some(()));

    // Insert Today's Date: the plugin reads the note, then changes it in one step at the cursor.
    let (mut text, mut version) = ("Due: ".to_string(), 7);
    let mut t = h.command("word-goal", "date", &note(&root, &text, version, 5));
    let out = answer_as_the_app(&mut h, &mut t, &mut text, &mut version, 5, &root).unwrap();
    assert_eq!(out, Outcome::default());
    assert_eq!(text, format!("Due: {}", rivet_plugin::today()));
    assert_eq!(version, 8);

    // An edit for a version the note has moved past isn't applied, and the plugin says so.
    let mut t = h.command("word-goal", "date", &note(&root, &text, version, 0));
    let mut moved = text.clone();
    let mut v = version;
    let m = h.manifest("word-goal").cloned().unwrap();
    let out = frames(&mut h, |h, got| {
        for i in got {
            let Incoming::Request(r) = i else { continue };
            if r.ask == Ask::Read {
                // The note changes between the read and the edit.
                h.answer_read(&r, &note(&root, &moved, v, 0));
                v += 1;
            } else {
                answer(h, &r, &mut moved, &mut v, 0, &root);
            }
        }
        t.take().map(|a| Outcome::from(&a.unwrap(), &m))
    });
    assert!(out.message.unwrap().contains("changed"));
    assert_eq!(moved, text);

    // Closing the note takes the count away.
    h.event(EventKind::Close, &note(&root, "", version, 0));
    frames(&mut h, |h, got| (h.statuses().is_empty() && got.contains(&Incoming::Shown)).then_some(()));
    h.set_on("word-goal", false);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_plugin_without_write_cant_change_the_note() {
    let conf = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/word-goal/plugin.conf")).unwrap().replace("permissions=read,write", "permissions=read");
    let root = install("word-goal", Some(&conf));
    let mut h = host("notes", &root, "word-goal", NOTES);
    let (mut text, mut version) = ("x".to_string(), 1);
    let mut t = h.command("word-goal", "date", &note(&root, &text, version, 1));
    let err = answer_as_the_app(&mut h, &mut t, &mut text, &mut version, 1, &root).unwrap_err();
    assert!(err.contains("permissions=read,write"), "{err}");
    assert_eq!(text, "x");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn todo_highlighter_in_edit() {
    let root = install("todo-highlighter", None);
    let mut h = host("edit", &root, "todo-highlighter", &[caps::EVENTS, caps::DOCUMENT_READ, caps::COMMAND_KEYS, caps::STATUS_BAR, caps::DIAGNOSTICS]);
    let file = root.join("main.rs");
    let code = "fn main() {\n    // TODO: say hello\n    let x = 1; // FIXME overflow\n}\n";
    let ctx = Context { file: Some(file.clone()), folder: Some(root.clone()), text: Some(code.into()), language: Some("rust".into()), version: 1, ..Default::default() };
    h.event(EventKind::Open, &ctx);
    let found = frames(&mut h, |h, _| Some(h.diagnostics(&file)).filter(|d| d.len() == 2));
    assert_eq!(status(&h).as_deref(), Some("2 TODOs"));
    let (name, todo) = &found[0];
    assert_eq!((name.as_str(), todo.severity, todo.message.as_str()), ("TODO Highlighter", Severity::Info, "TODO: say hello"));
    assert_eq!(code.chars().skip(todo.start).take(todo.end - todo.start).collect::<String>(), "TODO: say hello");
    assert_eq!(found[1].1.severity, Severity::Warning);
    let out = h.command("todo-highlighter", "list", &ctx).wait().unwrap();
    assert_eq!(out["message"], "TODOs on lines 2, 3");
    // Another file's problems are its own, and closing the file clears them.
    assert!(h.diagnostics(&root.join("other.rs")).is_empty());
    h.event(EventKind::Close, &ctx);
    frames(&mut h, |h, _| h.diagnostics(&file).is_empty().then_some(()));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn an_api_one_plugin_gets_no_events() {
    let conf = "name=Old\nversion=1.0\napi=1\nprogram=./word-goal\npermissions=read\nlisten=open\ncommand.date=notes|Date\n";
    let root = install("word-goal", Some(conf));
    let mut h = Host::with("notes", "0.9.0", vec![root.clone()], None);
    let m = &h.plugins()[0].manifest;
    assert!(m.listen.is_empty() && !m.dropped.is_empty());
    h.set_on("word-goal", true);
    h.event(EventKind::Open, &note(&root, "a b", 1, 0));
    std::thread::sleep(Duration::from_millis(200));
    assert!(h.poll().is_empty() && h.statuses().is_empty());
    let _ = std::fs::remove_dir_all(&root);
}
