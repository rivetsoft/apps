//! Edit run headlessly a frame at a time on a file of its own, for what only shows with the
//! whole window: problems underlined where they are, and suggestions in a large file.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use eframe::App;
use eframe::egui::{self, Event, Key, Modifiers, Pos2, Rect, Shape, Vec2, ViewportId};

use super::{EditApp, Start};
use crate::lsp::Diag;

struct Rig {
    ctx: egui::Context,
    app: EditApp,
    frame: eframe::Frame,
    start: Instant,
    path: PathBuf,
    scope: egui::Id,
}

impl Rig {
    fn new(name: &str, text: &str) -> Rig {
        let dir = std::env::temp_dir().join(format!("rivet-edit-scenario-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(name);
        std::fs::write(&path, text).unwrap();
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        let app = EditApp::new(&cc, Start { folder: None, files: vec![path.clone()] }, Some(dir.join("unused.png")), None);
        let mut r = Rig { ctx, app, frame: eframe::Frame::_new_kittest(), start: Instant::now(), path, scope: egui::Id::NULL };
        r.step(Vec::new());
        r.path = r.app.tabs[0].path.clone().unwrap();
        r
    }

    fn step(&mut self, events: Vec<Event>) -> Vec<Shape> {
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1180.0, 760.0));
        let mut raw = egui::RawInput { screen_rect: Some(screen), time: Some(self.start.elapsed().as_secs_f64()), predicted_dt: 1.0 / 60.0, focused: true, events, ..Default::default() };
        if let Some(info) = raw.viewports.get_mut(&ViewportId::ROOT) {
            info.native_pixels_per_point = Some(1.0);
            info.inner_rect = Some(screen);
            info.focused = Some(true);
        }
        let (app, frame, scope) = (&mut self.app, &mut self.frame, &mut self.scope);
        let mut out = self.ctx.run_ui(raw, |ui| {
            *scope = ui.scope_id();
            let ctx = ui.ctx().clone();
            app.logic(&ctx, frame);
            app.ui(ui, frame);
        });
        out.textures_delta.clear();
        let mut shapes = Vec::new();
        let mut todo: Vec<Shape> = out.shapes.into_iter().map(|c| c.shape).collect();
        while let Some(s) = todo.pop() {
            match s {
                Shape::Vec(v) => todo.extend(v),
                s => shapes.push(s),
            }
        }
        shapes
    }
}

/// The wavy lines under problems: where each starts, top left first.
fn squiggles(shapes: &[Shape]) -> Vec<Pos2> {
    let mut v: Vec<Pos2> = shapes
        .iter()
        .filter_map(|s| match s {
            Shape::Path(p) if p.points.len() >= 4 && p.points.windows(2).all(|w| (w[1].x - w[0].x - 2.5).abs() < 0.01 && (w[1].y - w[0].y).abs() > 2.0) => p.points.first().copied(),
            _ => None,
        })
        .collect();
    v.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
    v
}

#[test]
fn problems_are_underlined_where_they_are() {
    let text = (0..20).map(|i| format!("fn item_{i}(x: u32) -> u32 {{ x + {i} }}")).collect::<Vec<_>>().join("\n");
    let mut r = Rig::new("problems.rs", &text);
    r.app.s.lsp = true;
    let diag = |line: u32, col: u32| Diag { start: (line, col), end: (line, col + 4), severity: 1, message: format!("problem on line {line}"), raw: Default::default() };
    // The last line's problem too, where the end of the text is.
    let diags = vec![diag(1, 3), diag(4, 10), diag(19, 3)];
    let mut shapes = Vec::new();
    for _ in 0..3 {
        r.app.lsp.diags.insert(r.path.clone(), diags.clone());
        shapes = r.step(Vec::new());
    }
    let marks = squiggles(&shapes);
    assert_eq!(marks.len(), 3, "one underline for each problem: {marks:?}");
    let row = (marks[1].y - marks[0].y) / 3.0;
    assert!(row > 10.0, "the problems on lines 2 and 5 are three rows apart: {marks:?}");
    assert!((marks[2].y - marks[0].y - 18.0 * row).abs() < 1.0, "the last line's problem is on the last line: {marks:?}");
    let col = (marks[1].x - marks[0].x) / 7.0;
    assert!(col > 5.0 && (marks[2].x - marks[0].x).abs() < 0.5, "each starts at its column: {marks:?}");
}

#[test]
fn suggestions_wait_for_a_large_file_s_words() {
    // Over the size counted right away, so the words are counted on a thread.
    let text: String = (0..12_000).map(|i| format!("let total_{i} = tally_{i}(items);\n")).collect();
    let mut r = Rig::new("large.rs", &text);
    r.app.s.lsp = false;
    r.app.goto = Some(6_000);
    for _ in 0..5 {
        r.step(Vec::new());
    }
    r.step(vec![Event::Key { key: Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }]);
    r.step(vec![Event::Text("t".into())]);
    r.step(vec![Event::Text("o".into())]);
    assert!(r.app.tabs[0].words.counting(), "the words are still being counted when the suggestions are asked for");
    let until = Instant::now() + Duration::from_secs(20);
    while r.app.tabs[0].words.counting() && Instant::now() < until {
        r.step(Vec::new());
        std::thread::sleep(Duration::from_millis(5));
    }
    for _ in 0..3 {
        r.step(Vec::new());
    }
    assert!(r.app.complete.is_some(), "the suggestions open once the words are counted, with no other key pressed");
}

#[test]
fn language_server_edits_wait_for_the_text_they_were_made_for() {
    use super::actions::Job;
    use crate::lsp::{self, FileEdit, TextEdit};
    let mut r = Rig::new("stale.txt", "fn a() {}\n");
    let path = r.path.clone();
    let text = |r: &Rig| r.app.tabs[0].text.to_string();
    let top = vec![TextEdit { start: (0, 0), end: (0, 0), text: "// top\n".into() }];

    // Typed while the server was formatting: its answer is for the text as it was.
    let g = r.app.tabs[0].text.generation();
    r.app.tabs[0].text.set("fn a() {}\nfn b() {}\n".into());
    r.app.lsp_job = Some((7, Job::Format { path: path.clone(), generation: g }));
    r.app.lsp_change_answer(lsp::Event::Formatted { seq: 7, edits: top.clone() });
    assert_eq!(text(&r), "fn a() {}\nfn b() {}\n");
    let g = r.app.tabs[0].text.generation();
    r.app.lsp_job = Some((8, Job::Format { path: path.clone(), generation: g }));
    r.app.lsp_change_answer(lsp::Event::Formatted { seq: 8, edits: top.clone() });
    assert_eq!(text(&r), "// top\nfn a() {}\nfn b() {}\n");

    // A rename confirmed after a line was added above: nothing is made.
    let rename = |line: u32| vec![FileEdit { path: path.clone(), edits: vec![TextEdit { start: (line, 3), end: (line, 4), text: "z".into() }] }];
    let stamp = vec![(path.clone(), r.app.tabs[0].text.generation())];
    r.app.tabs[0].text.set("x\n// top\nfn a() {}\nfn b() {}\n".into());
    r.app.apply_edit(rename(1), true, Some(&stamp));
    assert_eq!(text(&r), "x\n// top\nfn a() {}\nfn b() {}\n");
    let stamp = vec![(path.clone(), r.app.tabs[0].text.generation())];
    r.app.apply_edit(rename(2), true, Some(&stamp));
    assert_eq!(text(&r), "x\n// top\nfn z() {}\nfn b() {}\n");
}

#[test]
fn extra_cursors_past_the_end_move_back_into_the_text() {
    let text: String = (0..40).map(|i| format!("let word_{i} = {i};\n")).collect();
    let mut r = Rig::new("cursors.txt", &text);
    let n = r.app.tabs[0].text.char_count();
    let ctrl_left = || Event::Key { key: Key::ArrowLeft, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::COMMAND };
    let body = egui::Id::unique(("edit-body", r.app.tabs[0].path.clone()));
    r.ctx.memory_mut(|m| m.request_focus(body));
    r.step(Vec::new());
    assert!(r.ctx.memory(|m| m.has_focus(body)));

    // Changed on disk under two cursors near the end: the reload drops them.
    r.app.tabs[0].sels = vec![crate::ops::Sel::caret(n - 3), crate::ops::Sel::caret(n - 1)];
    std::fs::write(&r.path, "let a = 1;\n").unwrap();
    r.app.tabs[0].disk = None;
    r.app.check_disk();
    assert_eq!(r.app.tabs[0].text.to_string(), "let a = 1;\n");
    assert!(r.app.tabs[0].sels.is_empty());
    r.step(vec![ctrl_left()]);

    // Left behind some other way, they're held inside the text.
    r.app.tabs[0].sels = vec![crate::ops::Sel::caret(n - 3), crate::ops::Sel::caret(n - 1)];
    r.step(vec![ctrl_left()]);
    r.step(vec![Event::Key { key: Key::D, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::COMMAND }]);
    assert!(r.app.tabs[0].sels.iter().all(|s| s.hi() <= 11), "{:?}", r.app.tabs[0].sels);
}

#[test]
fn ctrl_shift_tab_goes_to_the_tab_before() {
    let mut r = Rig::new("one.txt", "one");
    let dir = r.path.parent().unwrap().to_path_buf();
    for name in ["two.txt", "three.txt"] {
        std::fs::write(dir.join(name), name).unwrap();
        r.app.open_file(&dir.join(name));
    }
    r.step(Vec::new());
    assert_eq!(r.app.tabs.len(), 3);
    r.app.active = 1;
    let tab = |modifiers| Event::Key { key: Key::Tab, physical_key: None, pressed: true, repeat: false, modifiers };
    r.step(vec![tab(Modifiers::COMMAND | Modifiers::SHIFT)]);
    assert_eq!(r.app.active, 0, "Ctrl+Shift+Tab goes back");
    r.step(vec![tab(Modifiers::COMMAND | Modifiers::SHIFT)]);
    assert_eq!(r.app.active, 2, "and round from the first to the last");
    r.step(vec![tab(Modifiers::COMMAND)]);
    assert_eq!(r.app.active, 0, "Ctrl+Tab goes forward");
}

/// A folder that is a Git repository with one commit, its head detached.
fn detached_repo(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rivet-edit-scenario-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("README.md"), "# Hello\n").unwrap();
    let git = |args: &[&str]| assert!(std::process::Command::new("git").args(["-c", "user.name=Rivet", "-c", "user.email=rivet@example.com", "-c", "commit.gpgsign=false"]).args(args).current_dir(&dir).output().unwrap().status.success(), "git {args:?}");
    git(&["init", "-q"]);
    git(&["add", "."]);
    git(&["commit", "-q", "-m", "First"]);
    git(&["checkout", "-q", "--detach"]);
    dir
}

/// The sidebar's width, as its panel keeps it.
fn side_width(r: &Rig) -> f32 {
    egui::containers::panel::PanelState::load(&r.ctx, r.scope.with("edit-side")).expect("the sidebar is shown").outer_rect.width()
}

/// The sidebar keeps its width while the pointer moves over the window, with the Git panel open
/// in every look (the branch row was wider than the sidebar, which grew to fit it on every frame).
#[test]
fn the_git_sidebar_keeps_its_width() {
    for style in [rivet_look::style::Style::Retro, rivet_look::style::Style::Modern, rivet_look::style::Style::Glass] {
        let dir = detached_repo(&format!("git-side-{}", style.name()));
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        let app = EditApp::new(&cc, Start { folder: Some(dir.clone()), files: Vec::new() }, Some(dir.join("unused.png")), None);
        let mut r = Rig { ctx, app, frame: eframe::Frame::_new_kittest(), start: Instant::now(), path: dir, scope: egui::Id::NULL };
        r.app.s.look.style = Some(style);
        r.app.s.show_sidebar = true;
        r.app.side = super::editing::Side::Git;
        let wait = Instant::now();
        while r.app.git.status.is_none() && wait.elapsed() < Duration::from_secs(20) {
            r.step(Vec::new());
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(r.app.git.status.is_some(), "{style:?}: the status was read");
        for _ in 0..3 {
            r.step(Vec::new());
        }
        let before = side_width(&r);
        let mut widths = Vec::new();
        for i in 0..40 {
            r.step(vec![Event::PointerMoved(Pos2::new(700.0 + i as f32 * 5.0, 300.0 + (i % 7) as f32 * 9.0))]);
            widths.push(side_width(&r));
        }
        assert!(widths.iter().all(|w| (w - before).abs() < 0.5), "{style:?}: the sidebar started {before} wide and went {widths:?}");
    }
}

fn press(key: Key, modifiers: Modifiers) -> Event {
    Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }
}

#[test]
fn the_terminal_toggles_and_keeps_the_shells_keys() {
    let mut r = Rig::new("term.txt", "one\n");
    let ctrl = Modifiers::COMMAND;
    let both = Modifiers::COMMAND | Modifiers::SHIFT;
    let body = egui::Id::unique(("edit-body", r.app.tabs[0].path.clone()));
    r.ctx.memory_mut(|m| m.request_focus(body));
    r.step(Vec::new());
    r.step(vec![press(Key::Backtick, ctrl)]);
    r.step(Vec::new());
    assert!(r.app.term.open && r.app.term.tabs.len() == 1);
    assert!(r.app.terminal_has_keyboard(&r.ctx));
    assert!(!r.ctx.memory(|m| m.has_focus(body)));
    // Esc is the shell's: the terminal keeps the keyboard, and typing never reaches the file.
    r.step(vec![press(Key::Escape, Modifiers::NONE)]);
    r.step(vec![Event::Text("x".into())]);
    r.step(Vec::new());
    assert!(r.app.terminal_has_keyboard(&r.ctx), "Esc took the keyboard from the terminal");
    assert_eq!(r.app.tabs[0].text.to_string(), "one\n");
    // Ctrl+W is the shell's: the file stays open.
    r.step(vec![press(Key::W, ctrl)]);
    assert_eq!(r.app.tabs.len(), 1);
    r.step(vec![press(Key::Backtick, both)]);
    r.step(Vec::new());
    assert_eq!((r.app.term.tabs.len(), r.app.term.active), (2, 1));
    r.step(vec![press(Key::PageUp, ctrl)]);
    r.step(Vec::new());
    assert_eq!(r.app.term.active, 0);
    // Hidden, the shells stay and the editor has the keyboard again.
    r.step(vec![press(Key::Backtick, ctrl)]);
    r.step(Vec::new());
    assert!(!r.app.term.open && r.app.term.tabs.len() == 2);
    assert!(r.ctx.memory(|m| m.has_focus(body)));
    // Back in the editor, typing goes to the file and Esc leaves it there.
    r.step(vec![press(Key::Escape, Modifiers::NONE)]);
    r.step(vec![Event::Text("z".into())]);
    assert!(r.app.tabs[0].text.to_string().contains('z'));
    assert!(r.ctx.memory(|m| m.has_focus(body)));
    // Shown again but not focused, the key moves to it rather than hiding it.
    r.step(vec![press(Key::Backtick, ctrl)]);
    r.step(Vec::new());
    r.ctx.memory_mut(|m| m.request_focus(body));
    r.step(Vec::new());
    assert!(r.app.term.open && !r.app.terminal_has_keyboard(&r.ctx));
    r.step(vec![press(Key::Backtick, ctrl)]);
    r.step(Vec::new());
    assert!(r.app.term.open && r.app.terminal_has_keyboard(&r.ctx));
    // The View menu's check item hides it even when the editor has the keyboard.
    r.ctx.memory_mut(|m| m.request_focus(body));
    r.step(Vec::new());
    r.app.show_terminal(&r.ctx.clone(), false);
    r.step(Vec::new());
    assert!(!r.app.term.open && r.ctx.memory(|m| m.has_focus(body)));
    // The last one closed takes the panel with it.
    while let Some(id) = r.app.term.tabs.first().map(|t| t.id) {
        r.app.close_terminal(&r.ctx.clone(), id, false);
    }
    assert!(!r.app.term.open);
}

#[test]
fn a_dragged_terminal_keeps_its_height() {
    let mut r = Rig::new("height.txt", "one\n");
    r.step(vec![press(Key::Backtick, Modifiers::COMMAND)]);
    for _ in 0..3 {
        r.step(Vec::new());
    }
    let before = r.app.s.terminal_height;
    let resize = r.scope.with_salt(egui::IdSalt::new("edit-terminal")).with("__resize");
    let at = r.ctx.read_response(resize).expect("the panel's edge").rect.center();
    let button = |pos, pressed| Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    let up = at - Vec2::new(0.0, 90.0);
    r.step(vec![Event::PointerMoved(at)]);
    r.step(vec![button(at, true)]);
    r.step(vec![Event::PointerMoved(up)]);
    r.step(vec![Event::PointerMoved(up)]);
    r.step(vec![button(up, false)]);
    r.step(Vec::new());
    assert!(r.app.s.terminal_height > before + 50.0, "{before} -> {}", r.app.s.terminal_height);
}

/// Waits up to five seconds, a frame every 50 ms, for `done`.
fn until(r: &mut Rig, done: impl Fn(&Rig) -> bool) -> bool {
    for _ in 0..100 {
        if done(r) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
        r.step(Vec::new());
    }
    done(r)
}

/// Whether process `pid` is still there, a zombie included.
fn alive(pid: u32) -> bool {
    std::path::Path::new(&format!("/proc/{pid}")).exists()
}

#[test]
fn a_terminal_runs_a_real_shell_and_leaves_nothing_behind() {
    let mut r = Rig::new("shell.txt", "one\n");
    // A real shell, not a screenshot's sample.
    r.app.shot = None;
    let ctx = r.ctx.clone();
    let dir = r.path.parent().unwrap().to_path_buf();
    r.app.new_terminal(&ctx, Some(dir.clone()));
    let pid = r.app.term.tabs[0].session.pid;
    assert!(until(&mut r, |r| r.app.term.tabs[0].session.cwd() == Some(dir.clone())), "it starts in the folder asked for");
    assert!(r.app.terminal_running().is_none(), "a shell waiting at its prompt isn't running anything");
    r.step(vec![Event::Text("sleep 30".into()), press(Key::Enter, Modifiers::NONE)]);
    assert!(until(&mut r, |r| r.app.terminal_running().is_some()), "the shell started sleep");
    let id = r.app.term.tabs[0].id;
    r.app.close_terminal(&ctx, id, false);
    assert!(matches!(r.app.prompt, Some(super::Prompt::CloseTerminal(_))), "closing asks first");
    assert_eq!(r.app.term.tabs.len(), 1);
    // N keeps it, and Y closes it.
    r.step(Vec::new());
    r.step(vec![press(Key::N, Modifiers::NONE)]);
    assert!(r.app.prompt.is_none() && r.app.term.tabs.len() == 1);
    r.app.close_terminal(&ctx, id, false);
    r.step(Vec::new());
    r.step(Vec::new());
    r.step(vec![press(Key::Y, Modifiers::NONE)]);
    assert!(r.app.term.tabs.is_empty() && !r.app.term.open);
    r.step(Vec::new());
    assert!(until(&mut r, |_| !alive(pid)), "the shell is gone, not left as a zombie");

    // A shell that exits takes its tab and the panel with it, and is gone too.
    r.app.new_terminal(&ctx, Some(dir));
    let pid = r.app.term.tabs[0].session.pid;
    assert!(until(&mut r, |r| r.app.terminal_running().is_none() && r.app.term.tabs[0].session.cwd().is_some()));
    r.step(vec![Event::Text("exit".into()), press(Key::Enter, Modifiers::NONE)]);
    assert!(until(&mut r, |r| r.app.term.tabs.is_empty()), "an ended shell closes its tab");
    assert!(!r.app.term.open);
    assert!(until(&mut r, |_| !alive(pid)));
}

/// Preferences over the editor, and over the terminal panel: each keeps Esc for itself while it
/// has the keyboard, so Preferences takes the keyboard while it's open, and Esc closes it and
/// gives the keyboard back to whichever had it.
#[test]
fn esc_closes_preferences_over_the_editor_and_the_terminal() {
    let mut r = Rig::new("prefs.txt", "one\n");
    let ctx = r.ctx.clone();
    let esc = || press(Key::Escape, Modifiers::NONE);
    let body = egui::Id::unique(("edit-body", r.app.tabs[0].path.clone()));
    ctx.memory_mut(|m| m.request_focus(body));
    r.step(Vec::new());
    r.step(Vec::new());
    assert_eq!(ctx.memory(|m| m.focused()), Some(body), "the editor has the keyboard");
    r.app.prefs_open = true;
    r.step(Vec::new());
    r.step(Vec::new());
    r.step(vec![esc()]);
    assert!(!r.app.prefs_open, "Esc closed Preferences over the editor");
    r.step(Vec::new());
    assert_eq!(ctx.memory(|m| m.focused()), Some(body), "the editor has the keyboard again");

    r.app.shot = None;
    let dir = r.path.parent().unwrap().to_path_buf();
    r.app.new_terminal(&ctx, Some(dir));
    let term = r.app.term.tabs[0].widget();
    assert!(until(&mut r, |r| r.ctx.memory(|m| m.focused()) == Some(term)), "the terminal has the keyboard");
    // A frame for the panel to see it has the keyboard.
    r.step(Vec::new());
    r.app.prefs_open = true;
    r.step(Vec::new());
    r.step(Vec::new());
    r.step(vec![esc()]);
    assert!(!r.app.prefs_open, "Esc closed Preferences over the terminal");
    assert!(until(&mut r, |r| r.ctx.memory(|m| m.focused()) == Some(term)), "the terminal has the keyboard again");
    let id = r.app.term.tabs[0].id;
    r.app.close_terminal(&ctx, id, true);
}

/// A file given on the command line opens with the caret in it: typing goes straight in.
#[test]
fn a_file_opened_at_start_has_the_keyboard() {
    let mut r = Rig::new("start.txt", "one\n");
    r.step(Vec::new());
    let body = egui::Id::unique(("edit-body", r.app.tabs[0].path.clone()));
    assert_eq!(r.ctx.memory(|m| m.focused()), Some(body), "the editor has the keyboard");
    r.step(vec![Event::Text("x".into())]);
    r.step(Vec::new());
    assert_eq!(r.app.tabs[0].text.to_string(), "xone\n");
}

/// A new file opens with the caret in it, as an opened one does.
#[test]
fn a_new_file_has_the_keyboard() {
    let mut r = Rig::new("before-new.txt", "one\n");
    r.step(Vec::new());
    r.step(vec![press(Key::N, Modifiers::COMMAND)]);
    r.step(Vec::new());
    assert_eq!(r.app.tabs.len(), 2, "Ctrl+N made a new file");
    r.step(vec![Event::Text("x".into())]);
    r.step(Vec::new());
    assert_eq!(r.app.tabs[1].text.to_string(), "x", "typing went into it");
    assert_eq!(r.app.tabs[0].text.to_string(), "one\n");
}
