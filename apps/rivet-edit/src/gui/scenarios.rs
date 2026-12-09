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
        let mut r = Rig { ctx, app, frame: eframe::Frame::_new_kittest(), start: Instant::now(), path };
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
        let (app, frame) = (&mut self.app, &mut self.frame);
        let mut out = self.ctx.run_ui(raw, |ui| {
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
