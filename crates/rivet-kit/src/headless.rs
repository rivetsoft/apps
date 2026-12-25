//! `--screenshot`, drawn in memory.
//!
//! A real window only gets new frames while the compositor is showing it: with the screen off,
//! locked or on another workspace, Wayland (and Xwayland) stop asking for frames and a window-
//! based screenshot never comes. So checks don't use a window at all: the app runs its usual
//! frames here, against a 1100×700 "window" that exists only in memory, and the last frame is
//! drawn with a small software renderer (egui's triangles, textures and premultiplied blending,
//! as its GPU painter does) and saved as a PNG. Nothing can take focus, and nothing waits for
//! the screen.

use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui::{self, Pos2, Rect, Vec2, ViewportCommand, ViewportId};

/// Give up after this long (a check stops a program at 90 s).
const LIMIT: Duration = Duration::from_secs(60);

/// For a window drawn in Glass: what the compositor shows behind it. `RIVET_SHOT_BACKDROP=wall.png`
/// is the wallpaper, shown on a screen `RIVET_SHOT_BACKDROP_SCREEN=WxH` points big (1920x1080),
/// with the window's corner at `RIVET_SHOT_BACKDROP_AT=X,Y` (0,0). `RIVET_GLASS_BAND=0` draws it
/// as a compositor that only blurs.
fn glass_backdrop(ctx: &egui::Context, px: [usize; 2], scale: f32) -> Option<egui::ColorImage> {
    let g = rivet_look::glass::of(ctx)?;
    let wall = crate::backdrop::load(std::path::Path::new(&std::env::var("RIVET_SHOT_BACKDROP").ok()?))?;
    let pair = |k: &str, sep: char, d: [f32; 2]| std::env::var(k).ok().and_then(|v| v.split_once(sep).and_then(|(a, b)| Some([a.trim().parse().ok()?, b.trim().parse().ok()?]))).unwrap_or(d);
    let screen = pair("RIVET_SHOT_BACKDROP_SCREEN", 'x', [1920.0, 1080.0]);
    let at = pair("RIVET_SHOT_BACKDROP_AT", ',', [0.0, 0.0]);
    let shown = crate::backdrop::cover(&wall, screen.map(|v| (v * scale).round() as usize));
    let dark = ctx.global_style().visuals.dark_mode;
    let behind = crate::backdrop::glass_backdrop(&shown, g.blur, dark, rivet_look::glass::banded(), g.tint == rivet_look::glass::Tint::Wallpaper);
    Some(crate::backdrop::crop(&behind, at.map(|v| (v * scale).round() as usize), px))
}

/// Run the app's frames in memory until it closes itself (after saving its screenshot).
pub fn run(size: [f32; 2], make: impl FnOnce(&eframe::CreationContext) -> Box<dyn eframe::App>) {
    if std::env::var_os("RIVET_SHOT_BACKDROP").is_some() {
        rivet_look::glass::set_blurs(std::env::var("RIVET_GLASS_NOBLUR").as_deref() != Ok("1"));
    }
    let ctx = egui::Context::default();
    // RIVET_SHOT_ACCESS=out.txt: with the screenshot, what a screen reader is given, and the
    // controls in it with no name (`access::describe`, `access::unlabeled`).
    let access = std::env::var_os("RIVET_SHOT_ACCESS").map(std::path::PathBuf::from);
    if access.is_some() {
        ctx.enable_accesskit();
    }
    let cc = eframe::CreationContext::_new_kittest(ctx.clone());
    let mut app = make(&cc);
    let mut frame = eframe::Frame::_new_kittest();
    let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(size[0], size[1]));
    // RIVET_SHOT_SCALE=2: two pixels to a point, for pictures that stay sharp on dense screens
    // (the window's size in points is the same; the picture has twice as many pixels each way).
    let scale = std::env::var("RIVET_SHOT_SCALE").ok().and_then(|v| v.parse::<f32>().ok()).filter(|s| (1.0..=4.0).contains(s)).unwrap_or(1.0);
    let mut textures = crate::soft::Textures::default();
    let mut pending_events: Vec<egui::Event> = Vec::new();
    let start = Instant::now();
    loop {
        let mut raw = egui::RawInput {
            screen_rect: Some(screen),
            time: Some(start.elapsed().as_secs_f64()),
            predicted_dt: 1.0 / 60.0,
            focused: false,
            events: std::mem::take(&mut pending_events),
            // Drawn in memory: no graphics card's limit on a picture's size.
            max_texture_side: Some(8192),
            ..Default::default()
        };
        if let Some(info) = raw.viewports.get_mut(&ViewportId::ROOT) {
            info.native_pixels_per_point = Some(scale);
            info.inner_rect = Some(screen);
            info.outer_rect = Some(screen);
            info.focused = Some(false);
        }
        app.raw_input_hook(&ctx, &mut raw);
        let mut out = ctx.run_ui(raw, |ui| {
            let ctx = ui.ctx().clone();
            app.logic(&ctx, &mut frame);
            app.ui(ui, &mut frame);
        });
        // Keep the textures the frame uses (fonts, icons, thumbnails). The update is handled
        // right here, in full; epaint panics if one is dropped unread.
        let mut delta = std::mem::take(&mut out.textures_delta);
        textures.update(&delta);
        delta.clear();
        let mut close = false;
        let commands = out.viewport_output.get(&ViewportId::ROOT).map(|v| v.commands.clone()).unwrap_or_default();
        for cmd in commands {
            match cmd {
                ViewportCommand::Close => close = true,
                ViewportCommand::Screenshot(callback) => {
                    if let (Some(path), Some(tree)) = (&access, &out.platform_output.accesskit_update) {
                        let missing = crate::access::unlabeled(tree);
                        let text = format!("{} with no name\n{}\n{}", missing.len(), missing.join("\n"), crate::access::describe(tree));
                        if let Err(e) = std::fs::write(path, text) {
                            eprintln!("{}: {e}", path.display());
                        }
                    }
                    let prims = ctx.tessellate(out.shapes.clone(), out.pixels_per_point);
                    let clear = app.clear_color(&ctx.global_style().visuals);
                    let px = [(size[0] * scale).round() as usize, (size[1] * scale).round() as usize];
                    let image = match glass_backdrop(&ctx, px, scale) {
                        Some(base) => crate::soft::render_over(&prims, &textures, &base, scale),
                        None => crate::soft::render_scaled(&prims, &textures, px, clear, scale),
                    };
                    callback.complete(Arc::new(image));
                }
                _ => {}
            }
        }
        if close || start.elapsed() > LIMIT {
            if !close {
                eprintln!("screenshot timed out");
            }
            return;
        }
        // About 60 frames a second, so background work (icons, thumbnails) has time to land.
        std::thread::sleep(Duration::from_millis(12));
        pending_events.clear();
    }
}
