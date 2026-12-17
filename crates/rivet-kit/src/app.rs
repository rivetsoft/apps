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

/// An app in a see-through window: everything as the app does it, but cleared to nothing.
struct Clear(Box<dyn eframe::App>);

impl eframe::App for Clear {
    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.0.logic(ctx, frame)
    }
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        self.0.ui(ui, frame)
    }
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.0.save(storage)
    }
    fn on_exit(&mut self, gl: Option<&eframe::glow::Context>) {
        self.0.on_exit(gl)
    }
    fn auto_save_interval(&self) -> std::time::Duration {
        self.0.auto_save_interval()
    }
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }
    fn persist_egui_memory(&self) -> bool {
        self.0.persist_egui_memory()
    }
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        self.0.raw_input_hook(ctx, raw)
    }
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
    // Glass: a window the compositor can see through, cleared to nothing under the app's own
    // see-through surfaces. Chosen when the window opens: a window made solid stays solid.
    let glass = rivet_look::style::desktop() == rivet_look::style::Style::Glass;
    let mut viewport = egui::ViewportBuilder::default().with_title(w.title).with_app_id(w.program).with_inner_size(w.size).with_min_inner_size(w.min_size).with_transparent(glass);
    if let Some(icon) = rivet_look::app_icon::start(w.icon) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions { viewport, persist_window: false, ..Default::default() };
    crate::gui_libs::require();
    match eframe::run_native(w.title, options, Box::new(move |cc| Ok(if glass { Box::new(Clear(make(cc, None))) as Box<dyn eframe::App> } else { make(cc, None) }))) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{}: couldn't open the window: {e}", w.program);
            ExitCode::FAILURE
        }
    }
}
