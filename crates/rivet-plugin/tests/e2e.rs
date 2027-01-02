//! The examples run under the apps' own host (rivet-ext), the way Rivet Notes and Rivet Edit
//! run them: events in, status items, diagnostics and requests out, and edits answered as the
//! app would answer them; and API 3's questions (suggestions, hovers, code blocks, links and
//! tags), each taken on a later frame within its budget, with settings changed and values kept
//! while the program runs.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use rivet_ext::host::{Answers, Ask, Incoming, Request};
use rivet_ext::protocol::view::{Node, Tone};
use rivet_ext::protocol::{self, Applied, EventKind, Severity, caps};
use rivet_ext::{Context, Host, Outcome, Ticket};

/// The example's program, built now (`cargo test` builds the examples as tests, so the program
/// beside them may be missing or left from an older build), once per example and one at a time.
fn example(name: &str) -> PathBuf {
    static BUILT: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let target = std::env::var_os("CARGO_TARGET_DIR").map(PathBuf::from).unwrap_or_else(|| manifest.join("../../target"));
    let bin = target.join("debug/examples").join(name);
    let mut built = BUILT.lock().unwrap_or_else(|e| e.into_inner());
    if !built.iter().any(|b| b == name) {
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
        assert!(std::process::Command::new(cargo).args(["build", "-p", "rivet-plugin", "--example", name]).status().unwrap().success());
        built.push(name.to_string());
    }
    bin
}

/// A plugins folder holding the example, as it would be installed, with `conf` for its plugin.conf.
fn install(name: &str, conf: Option<&str>) -> PathBuf {
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!("rivet-plugin-e2e-{name}-{}-{n}", std::process::id()));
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
    h.set_data_root(root.join("data"));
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

const NOTES: &[&str] = &[caps::EVENTS, caps::DOCUMENT_READ, caps::DOCUMENT_EDIT, caps::COMMAND_KEYS, caps::STATUS_BAR, caps::PANELS, caps::COMPLETE, caps::HOVER, caps::CODEBLOCKS, caps::LINKS, caps::TAGS, caps::STORAGE, caps::SETTINGS_CHANGED];
const EDIT: &[&str] = &[caps::EVENTS, caps::DOCUMENT_READ, caps::DOCUMENT_EDIT, caps::COMMAND_KEYS, caps::STATUS_BAR, caps::DIAGNOSTICS, caps::PANELS, caps::COMPLETE, caps::HOVER, caps::STORAGE, caps::SETTINGS_CHANGED];

/// Polls like a window's frames until every answer to `a` is in (or dropped), and returns them.
fn answers(h: &mut Host, a: &mut Answers) -> Vec<(String, serde_json::Value)> {
    let mut got = Vec::new();
    frames(h, |_, _| {
        got.extend(a.take());
        (!a.pending()).then_some(())
    });
    got
}

/// Asks until a plugin answers, and returns the answers. The host drops one that takes longer than
/// its limit (300 ms for suggestions), which a busy machine can need for the first.
fn answered(h: &mut Host, mut ask: impl FnMut(&mut Host) -> Answers) -> Vec<(String, serde_json::Value)> {
    let until = Instant::now() + Duration::from_secs(20);
    loop {
        let mut a = ask(h);
        let got = answers(h, &mut a);
        if !got.is_empty() {
            return got;
        }
        assert!(Instant::now() < until, "no plugin answered");
    }
}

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
    assert_eq!(h.api_of("word-goal"), 3);
    // The most words a note has reached is one of its own values, kept by the app.
    assert_eq!(h.stored("word-goal", "best"), Some("3"));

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

    // A new goal applies at once, without starting the program again; meeting it is written in
    // the plugin's own data folder.
    h.set_value("word-goal", "goal", "4");
    h.event(EventKind::Open, &note(&root, "One two three four five.", version, 0));
    frames(&mut h, |h, _| (status(h).as_deref() == Some("Goal met: 5 words")).then_some(()));
    assert_eq!(h.api_of("word-goal"), 3, "still the same program");
    let met = std::fs::read_to_string(root.join("data/word-goal/met.txt")).unwrap();
    assert!(met.ends_with(&format!("\t5\t{}\n", root.join("Today.md").display())), "{met}");
    assert_eq!(h.stored("word-goal", "best"), Some("6"));
    let (_, _, st) = h.statuses()[0];
    assert!(st.tooltip.ends_with("your best is 6"), "{}", st.tooltip);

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
    // An API 2 plugin under an API 3 app speaks API 2, and is asked nothing of API 3.
    assert_eq!(h.api_of("todo-highlighter"), 2);
    assert!(!h.complete(&ctx, 3, None).pending() && !h.hovers());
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

fn code(text: &str) -> Context {
    let at = text.chars().count();
    Context { file: Some(PathBuf::from("/work/party.rs")), folder: Some(PathBuf::from("/work")), text: Some(text.into()), selection: Some((at, at)), language: Some("rust".into()), version: 4 }
}

#[test]
fn emoji_shortcodes_in_edit() {
    let root = install("emoji", None);
    let mut h = host("edit", &root, "emoji", EDIT);
    assert_eq!(h.triggers(), [':']);
    // `:ta` typed: the emoji in place of the colon and its letters.
    let ctx = code("// Party :ta");
    let got = answered(&mut h, |h| h.complete(&ctx, 12, None));
    let items = protocol::Completions::from_json(&got[0].1).items;
    assert_eq!(got[0].0, "emoji");
    assert_eq!((items[0].label.as_str(), items[0].text.as_str(), items[0].range, items[0].kind.as_str()), ("tada  🎉", "🎉", Some((9, 12)), "emoji"));
    assert_eq!(protocol::apply("// Party :ta", &[protocol::TextEdit { start: 9, end: 12, text: items[0].text.clone() }]).unwrap(), "// Party 🎉");
    // The colon alone is a trigger: asked, with nothing to say yet.
    let mut a = h.complete(&code("x :"), 3, Some(':'));
    assert!(answers(&mut h, &mut a).iter().all(|(_, v)| v["items"].as_array().unwrap().is_empty()));
    // A character that isn't one of its triggers asks nobody.
    assert!(!h.complete(&code("x ;"), 3, Some(';')).pending());
    // Its Insert setting, changed while it runs: the shortcode goes in instead.
    h.set_value("emoji", "insert", "shortcode");
    let items: Vec<_> = answered(&mut h, |h| h.complete(&ctx, 12, None)).into_iter().flat_map(|(_, v)| protocol::Completions::from_json(&v).items).collect();
    assert_eq!(items[0].text, ":tada:");
    // Pointing at an emoji, and at a shortcode written out.
    let (id, v) = answered(&mut h, |h| h.hover(&code("ship it 🚀 now"), 8)).remove(0);
    let hov = protocol::Hover::from_json(&v).unwrap();
    assert_eq!((id.as_str(), hov.text.as_str(), hov.range), ("emoji", "🚀 `:rocket:`", Some((8, 9))));
    let got = answered(&mut h, |h| h.hover(&code("so :coffee: please"), 6));
    assert_eq!(protocol::Hover::from_json(&got[0].1).unwrap().text, "☕ `:coffee:`");
    let mut a = h.hover(&code("plain words"), 3);
    assert!(answers(&mut h, &mut a).iter().all(|(_, v)| v.is_null()));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn emoji_shortcodes_in_notes() {
    let root = install("emoji", None);
    let mut h = host("notes", &root, "emoji", NOTES);
    let items: Vec<_> = answered(&mut h, |h| h.complete(&note(&root, "Done :spark", 1, 11), 11, None)).into_iter().flat_map(|(_, v)| protocol::Completions::from_json(&v).items).collect();
    assert_eq!((items[0].text.as_str(), items[0].range), ("✨", Some((5, 11))));
    // An address isn't a shortcode.
    let mut a = h.complete(&note(&root, "mailto:ab", 1, 9), 9, None);
    assert!(answers(&mut h, &mut a).iter().all(|(_, v)| v["items"].as_array().unwrap().is_empty()));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn bar_charts_from_a_code_block() {
    let root = install("chart", None);
    let mut h = host("notes", &root, "chart", NOTES);
    assert!(h.renderer("Chart").is_some() && h.renderer("rust").is_none());
    assert!(h.codeblock("rust", "fn x() {}", None).is_none(), "nobody draws rust");
    let text = "title: Coffee this week\nMon: 3\nTue: 6\nWed: 1.5";
    let file = root.join("Week.md");
    let mut t = h.codeblock("chart", text, Some(&file)).unwrap();
    let view = frames(&mut h, |_, _| t.take()).map(|v| rivet_ext::host::code_view(&v)).unwrap().unwrap();
    let Node::List(items) = &view else { panic!("{view:?}") };
    assert_eq!(items[0], Node::section("Coffee this week"));
    assert_eq!(items[2], Node::Progress { label: "Tue".into(), sub: "6".into(), value: 1.0, tone: Tone::Accent });
    assert_eq!(items[3], Node::Progress { label: "Wed".into(), sub: "1.5".into(), value: 0.25, tone: Tone::Accent });
    assert_eq!(items[4], Node::row("Total", "10.5").tone(Tone::Quiet));
    // Its settings, changed while it runs: largest first, at most two bars.
    h.set_value("chart", "order", "largest first");
    h.set_value("chart", "most", "2");
    let mut t = h.codeblock("chart", text, Some(&file)).unwrap();
    let Some(Node::List(items)) = frames(&mut h, |_, _| t.take()).map(|v| rivet_ext::host::code_view(&v)).unwrap() else { panic!() };
    assert_eq!(items[1], Node::Progress { label: "Tue".into(), sub: "6".into(), value: 1.0, tone: Tone::Accent });
    assert_eq!(items[2], Node::Progress { label: "2 more".into(), sub: "4.5".into(), value: 0.75, tone: Tone::Accent });
    // A block with nothing to draw is shown as code.
    let mut t = h.codeblock("chart", "just words", None).unwrap();
    assert_eq!(frames(&mut h, |_, _| t.take()).map(|v| rivet_ext::host::code_view(&v)).unwrap(), None);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn mentions_add_links_and_tags() {
    let root = install("mentions", None);
    let mut h = host("notes", &root, "mentions", NOTES);
    let ctx = note(&root, "Coffee with @Ada and @Ada_Lovelace, then mail bob@example.org.", 1, 0);
    let links = protocol::Links::from_json(&answered(&mut h, |h| h.provide(&ctx, false))[0].1).links;
    assert_eq!(links.iter().map(|l| (l.target.as_str(), l.start, l.end, l.kind.as_str())).collect::<Vec<_>>(), [("Ada", 12, 16, "mention"), ("Ada Lovelace", 21, 34, "mention")]);
    assert_eq!(protocol::Tags::from_json(&answered(&mut h, |h| h.provide(&ctx, true))[0].1).tags, ["people/ada", "people/ada-lovelace"]);
    // Without read, a provider is left out of the manifest, so it's never asked.
    let conf = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/mentions/plugin.conf")).unwrap().replace("permissions=read\n", "");
    let bare = install("mentions", Some(&conf));
    let h = Host::with("notes", "0.9.0", vec![bare.clone()], None);
    assert!(h.plugins().is_empty() || h.plugins()[0].manifest.link_providers.is_empty());
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&bare);
}
