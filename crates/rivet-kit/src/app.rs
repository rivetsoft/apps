//! Starting an app's window, the same in every app: `--screenshot FILE.png` draws it in memory
//! (`headless`) with settings and crash reports never written, and otherwise it opens a real window with the app's
//! title, id and icon. Needs the `window` feature.

use std::path::PathBuf;
use std::process::ExitCode;

use eframe::egui;

use crate::Shot;

/// What the window is: `program` is also its Wayland app id and the name of its .desktop file.
pub struct Window {
    pub program: &'static str,
    pub title: &'static str,
    /// The app's icon, `data/PROGRAM.svg` and `data/PROGRAM-modern.svg`, for the window and the About page.
    pub icon: &'static rivet_look::app_icon::AppIcon,
    pub size: [f32; 2],
    pub min_size: [f32; 2],
}

/// Takes `--screenshot FILE` out of the arguments, and gives FILE.
pub fn screenshot_arg(args: &mut Vec<String>) -> Option<PathBuf> {
    let i = args.iter().position(|a| a == "--screenshot")?;
    rivet_xdg::install::mark_dev();
    args.remove(i);
    (i < args.len()).then(|| PathBuf::from(args.remove(i)))
}

/// Opens the window, or with `screenshot` draws it in memory and saves the picture there
/// (`RIVET_SHOT_SIZE=WxH` sets its size; 1280x800 is the size of every README picture). `make`
/// gets the screenshot to step each frame, or None in a real window.
pub fn run(w: &Window, screenshot: Option<PathBuf>, make: impl FnOnce(&eframe::CreationContext, Option<Shot>) -> Box<dyn eframe::App> + 'static) -> ExitCode {
    if let Some(path) = screenshot {
        rivet_xdg::settings::hold();
        rivet_xdg::install::mark_dev();
        rivet_xdg::crash::NO_WRITE.store(true, std::sync::atomic::Ordering::Relaxed);
        let size = std::env::var("RIVET_SHOT_SIZE").ok().and_then(|v| {
            let (a, b) = v.split_once('x')?;
            Some([a.parse().ok()?, b.parse().ok()?])
        });
        crate::headless::run(size.unwrap_or(w.size), move |cc| make(cc, Some(Shot::new(path))));
        return ExitCode::SUCCESS;
    }
    let glass = crate::glass::see_through(w.program);
    let mut viewport = egui::ViewportBuilder::default().with_title(w.title).with_app_id(w.program).with_inner_size(w.size).with_min_inner_size(w.min_size).with_transparent(glass);
    if let Some(icon) = rivet_look::app_icon::start(w.icon) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions { viewport, persist_window: false, ..Default::default() };
    crate::gui_libs::require();
    match eframe::run_native(w.title, options, Box::new(move |cc| Ok(if glass { crate::glass::clear(make(cc, None)) } else { make(cc, None) }))) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{}: couldn't open the window: {e}", w.program);
            ExitCode::FAILURE
        }
    }
}
