//! How long Edit's frames take on a 100,000-line file: opening it, scrolling through it and
//! typing in the middle of it. Run with `utilities/rivet-dev edit-bench`, or
//! `cargo test --release -p rivet-edit edit_bench -- --ignored --nocapture`.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use eframe::App;
use eframe::egui::{self, Event, Key, Modifiers, MouseWheelSource, MouseWheelUnit, Pos2, Rect, TouchPhase, Vec2, ViewportId};

use super::{EditApp, Start};

/// The lines in the file (RIVET_EDIT_BENCH_LINES=N for another size).
fn lines() -> usize {
    std::env::var("RIVET_EDIT_BENCH_LINES").ok().and_then(|v| v.parse().ok()).unwrap_or(100_000)
}

/// A Rust file of `lines()` lines: the same few items over and over, each named apart.
fn sample(dir: &std::path::Path) -> PathBuf {
    let total = lines();
    let mut s = String::with_capacity(total * 36);
    let mut lines = 0;
    for n in 0.. {
        let block = format!(
            "/// Adds up the numbers in `items` that pass the check, number {n}.\npub fn total_{n}(items: &[u32], limit: u32) -> u64 {{\n    let mut sum = 0u64;\n    for (i, x) in items.iter().enumerate() {{\n        if *x > limit && i % 2 == 0 {{\n            sum += u64::from(*x); // counted\n        }} else {{\n            sum += 1;\n        }}\n    }}\n    let name = \"total {n}\";\n    println!(\"{{name}}: {{sum}}\");\n    sum\n}}\n\n#[derive(Debug, Clone, Default)]\npub struct Point{n} {{\n    pub x: f32,\n    pub y: f32,\n}}\n\nimpl Point{n} {{\n    pub fn length(&self) -> f32 {{ (self.x * self.x + self.y * self.y).sqrt() }}\n}}\n\n"
        );
        let more = block.matches('\n').count();
        if lines + more >= total {
            break;
        }
        s.push_str(&block);
        lines += more;
    }
    while lines + 1 < total {
        s.push_str("// end\n");
        lines += 1;
    }
    let p = dir.join("big.rs");
    std::fs::write(&p, s).unwrap();
    p
}

struct Stats(Vec<Duration>);

impl Stats {
    fn line(&self, what: &str) -> String {
        let mut v: Vec<f64> = self.0.iter().map(|d| d.as_secs_f64() * 1000.0).collect();
        v.sort_by(|a, b| a.total_cmp(b));
        let mean = v.iter().sum::<f64>() / v.len().max(1) as f64;
        let p95 = v.get((v.len() * 95 / 100).min(v.len().saturating_sub(1))).copied().unwrap_or(0.0);
        let max = v.last().copied().unwrap_or(0.0);
        format!("{what:<32} {:>4} frames  mean {mean:>8.2} ms  p95 {p95:>8.2} ms  max {max:>8.2} ms", v.len())
    }
}

#[test]
#[ignore = "a benchmark: run it in release with --ignored --nocapture"]
fn edit_bench() {
    let dir = std::env::temp_dir().join(format!("rivet-edit-bench-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = sample(&dir);
    let ctx = egui::Context::default();
    let cc = eframe::CreationContext::_new_kittest(ctx.clone());
    let mut app = EditApp::new(&cc, Start { folder: None, files: vec![file] }, Some(dir.join("unused.png")), None);
    let mut frame = eframe::Frame::_new_kittest();
    let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1180.0, 760.0));
    let center = screen.center() + Vec2::new(120.0, 0.0);
    let start = Instant::now();
    let mut step = |app: &mut EditApp, events: Vec<Event>| -> Duration {
        let mut raw = egui::RawInput { screen_rect: Some(screen), time: Some(start.elapsed().as_secs_f64()), predicted_dt: 1.0 / 60.0, focused: true, events, ..Default::default() };
        if let Some(info) = raw.viewports.get_mut(&ViewportId::ROOT) {
            info.native_pixels_per_point = Some(1.0);
            info.inner_rect = Some(screen);
            info.focused = Some(true);
        }
        let t = Instant::now();
        let mut out = ctx.run_ui(raw, |ui| {
            let ctx = ui.ctx().clone();
            app.logic(&ctx, &mut frame);
            app.ui(ui, &mut frame);
        });
        std::hint::black_box(ctx.tessellate(std::mem::take(&mut out.shapes), out.pixels_per_point));
        let took = t.elapsed();
        out.textures_delta.clear();
        took
    };
    let mut report = Vec::new();
    // Opening: the first frame lays the file out.
    let first = step(&mut app, vec![Event::PointerMoved(center)]);
    report.push(format!("{:<32} {:>8.2} ms", "first frame (open)", first.as_secs_f64() * 1000.0));
    report.push(Stats((0..60).map(|_| step(&mut app, vec![Event::PointerMoved(center)])).collect()).line("next 60 frames, still")); // check-app: allow (benchmark report, test only)
    let heap = || rivet_kit::mem::heap().map(|h| format!("{:.0} MB", h.used as f64 / 1e6)).unwrap_or_default();
    report.push(format!("{:<32} {}", "heap in use, opened", heap()));
    // Scrolling: a wheel turn a frame, down through the file.
    let wheel = |dy: f32| Event::MouseWheel { unit: MouseWheelUnit::Point, delta: Vec2::new(0.0, dy), phase: TouchPhase::Move, source: MouseWheelSource::Wheel, modifiers: Modifiers::NONE };
    report.push(Stats((0..240).map(|_| step(&mut app, vec![Event::PointerMoved(center), wheel(-900.0)])).collect()).line("scrolling, 900 pt a frame")); // check-app: allow (benchmark report, test only)
    // Jumping to the middle, then typing there.
    app.goto = Some(lines() / 2);
    report.push(Stats((0..3).map(|_| step(&mut app, Vec::new())).collect()).line("go to the middle line")); // check-app: allow (benchmark report, test only)
    for _ in 0..30 {
        step(&mut app, Vec::new());
    }
    let key = |key: Key| Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE };
    // The edits must reach the text, or there's nothing measured.
    let size = |app: &EditApp| app.tabs.first().map(|t| (t.text.char_count(), t.text.line_count())).unwrap_or_default();
    let (chars, lines_before) = size(&app);
    report.push(Stats((0..120).map(|i| step(&mut app, vec![Event::Text(["a", "b", "c", " "][i % 4].into())])).collect()).line("typing, a character a frame")); // check-app: allow (benchmark report, test only)
    assert_eq!(size(&app).0, chars + 120, "typing reached the text");
    report.push(Stats((0..30).map(|_| step(&mut app, vec![key(Key::Enter)])).collect()).line("Enter, one a frame")); // check-app: allow (benchmark report, test only)
    assert_eq!(size(&app).1, lines_before + 30, "Enter reached the text");
    let typed = size(&app).0;
    report.push(Stats((0..60).map(|_| step(&mut app, vec![key(Key::Backspace)])).collect()).line("Backspace, one a frame")); // check-app: allow (benchmark report, test only)
    assert_eq!(size(&app).0, typed - 60, "Backspace reached the text");
    report.push(Stats((0..60).map(|_| step(&mut app, vec![Event::PointerMoved(center)])).collect()).line("60 frames after, still")); // check-app: allow (benchmark report, test only)
    report.push(format!("{:<32} {}", "heap in use, at the end", heap()));
    let (lines, bytes) = app.tabs.first().map(|t| (t.text.line_count(), t.text.len())).unwrap_or_default();
    println!("\nRivet Edit, {lines} lines of Rust ({:.1} MB)", bytes as f64 / 1e6);
    for l in report {
        println!("  {l}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}
