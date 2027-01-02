//! Recording's windows: what to record, the stop control where there's no tray, the finished
//! file (with trimming) and the frame a region is dragged on. Each is a program's only window.
//!
//! Screenshot runs draw sample data. RIVET_SNIP_RECORD=controls, trim or problem picks the
//! state, and RIVET_SNIP_THEME the theme.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::Instant;

use eframe::egui::{self, Align, Color32, Key, Layout, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use rivet_i18n::t;
use rivet_kit::app::Window;
use rivet_look::live::LiveLook;
use rivet_look::{fonts, prefs, widgets};

use super::{Area, Kind, Options, Target, Tools, clock, stop, stopping};
use crate::capture;
use crate::settings::{self, Settings};

const BUTTON: Vec2 = Vec2::new(96.0, 30.0);

/// A trimmed copy: its file, size and length.
struct Cut {
    file: PathBuf,
    size: u64,
    length: Option<f64>,
}

/// The finished recording, and what's being done with it.
#[derive(Default)]
struct Saved {
    file: PathBuf,
    size: u64,
    length: Option<f64>,
    trimming: bool,
    from: f64,
    to: f64,
    /// The frames at `from` and `to`.
    frames: [Option<egui::TextureHandle>; 2],
    /// The times the frames were last asked for.
    asked: Option<(f64, f64)>,
    loading: Option<Receiver<[Option<egui::ColorImage>; 2]>>,
    cutting: Option<Receiver<Result<Cut, String>>>,
}

enum Screen {
    Setup {
        options: Options,
        tools: Option<Box<Tools>>,
        looking: Receiver<Tools>,
    },
    Controls {
        started: Instant,
    },
    Saved(Box<Saved>),
    Problem(String),
    Pick {
        image: Option<egui::ColorImage>,
        texture: Option<egui::TextureHandle>,
        /// The frame's own size in pixels.
        size: [u32; 2],
        from: Option<Pos2>,
        to: Pos2,
    },
}

struct App {
    s: Settings,
    look: LiveLook,
    shot: Option<rivet_kit::Shot>,
    screen: Screen,
    /// What can be trimmed with.
    tools: Option<(Tools, Option<Receiver<Tools>>)>,
    note: Option<String>,
}

fn open(screen: Screen, size: [f32; 2], screenshot: Option<PathBuf>) -> ExitCode {
    let w = Window { program: "rivet-snip", title: "Rivet Snip", icon: &crate::gui::ICON, size, min_size: size, shot_size: None, glow: false };
    rivet_kit::app::run(&w, screenshot, move |_, shot| Box::new(App::new(screen, shot)))
}

impl App {
    fn new(screen: Screen, shot: Option<rivet_kit::Shot>) -> App {
        let mut s = Settings::load();
        if shot.is_some() {
            settings::NO_SAVE.store(true, std::sync::atomic::Ordering::Relaxed);
            let look = s.look;
            s = Settings::default();
            s.look = look;
        }
        if let Ok(theme) = std::env::var("RIVET_SNIP_THEME") {
            s.look.for_shot(&theme);
        }
        App { s, look: LiveLook::new(), shot, screen, tools: None, note: None }
    }
}

/// Look for what's installed without holding up the window.
fn look_around() -> Receiver<Tools> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let _ = tx.send(Tools::detect());
    });
    rx
}

/// Tools for a screenshot run: everything is here.
fn sample_tools() -> Tools {
    let all = |names: &[&str]| names.iter().map(|n| n.to_string()).collect();
    Tools { gst: all(&["pipewiresrc", "videoconvert", "videoscale", "rawvideoparse", "x264enc", "h264parse", "mp4mux", "webmmux", "vp9enc"]), ffmpeg: all(&["aac", "libopus", "libx264"]), wf: true, slurp: true, portal: true, screencopy: true, ..Tools::default() }
}

/// The window that asks what to record.
pub fn setup(screenshot: Option<PathBuf>) -> ExitCode {
    let s = Settings::load();
    let options = if screenshot.is_some() { Options { computer: true, ..Options::default() } } else { Options::saved(&s) };
    let looking = if screenshot.is_some() { channel().1 } else { look_around() };
    let tools = screenshot.is_some().then(|| Box::new(sample_tools()));
    match std::env::var("RIVET_SNIP_RECORD").as_deref() {
        Ok("controls") if screenshot.is_some() => open(Screen::Controls { started: Instant::now().checked_sub(std::time::Duration::from_secs(83)).unwrap_or_else(Instant::now) }, [300.0, 150.0], screenshot),
        _ => open(Screen::Setup { options, tools, looking }, [460.0, 430.0], screenshot),
    }
}

/// The stop control where no panel takes a tray item. Returns once it's closed.
pub fn controls(started: Instant) {
    let _ = open(Screen::Controls { started }, [300.0, 150.0], None);
}

/// What happened, when a recording couldn't be made.
pub fn problem(text: String, screenshot: Option<PathBuf>) -> ExitCode {
    open(Screen::Problem(text), [460.0, 190.0], screenshot)
}

/// The window on a finished recording.
pub fn saved(file: PathBuf, screenshot: Option<PathBuf>) -> ExitCode {
    let sample = std::env::var("RIVET_SNIP_RECORD").unwrap_or_default();
    if screenshot.is_some() && sample == "problem" {
        return problem(t!("record-missing-screen").into(), screenshot);
    }
    let mut v = Saved { size: std::fs::metadata(&file).map(|m| m.len()).unwrap_or(0), file, ..Saved::default() };
    let mut size = [460.0, 190.0];
    let tools = if screenshot.is_some() {
        v.file = super::folder().join("Screen recording from 2026-12-22 14-05-09.mp4");
        (v.size, v.length, v.to) = (4_300_000, Some(42.0), 42.0);
        if sample == "trim" {
            (v.trimming, v.from, v.to) = (true, 4.0, 31.0);
            size = [560.0, 420.0];
        }
        Some((sample_tools(), None))
    } else {
        v.length = super::seconds(&v.file);
        v.to = v.length.unwrap_or(0.0);
        Some((Tools::default(), Some(look_around())))
    };
    let w = Window { program: "rivet-snip", title: "Rivet Snip", icon: &crate::gui::ICON, size, min_size: [460.0, 190.0], shot_size: None, glow: false };
    rivet_kit::app::run(&w, screenshot, move |_, shot| {
        let mut app = App::new(Screen::Saved(Box::new(v)), shot);
        app.tools = tools;
        Box::new(app)
    })
}

/// Drag a region on `frame`, and print it with the frame's size. Nothing is printed when it's
/// cancelled.
pub fn pick(frame: &Path) -> ExitCode {
    let image = match capture::open(frame) {
        Ok(i) => i,
        Err(e) => {
            eprintln!("rivet-snip: {e}");
            return ExitCode::FAILURE;
        }
    };
    let size = [image.size[0] as u32, image.size[1] as u32];
    let screen = Screen::Pick { image: Some(image), texture: None, size, from: None, to: Pos2::ZERO };
    let viewport = egui::ViewportBuilder::default().with_title("Rivet Snip").with_app_id("rivet-snip").with_fullscreen(true);
    let options = eframe::NativeOptions { viewport, persist_window: false, ..Default::default() };
    rivet_kit::gui_libs::require();
    match eframe::run_native("Rivet Snip", options, Box::new(move |_| Ok(Box::new(App::new(screen, None))))) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("rivet-snip: {}", t!("error-window", error = e.to_string()));
            ExitCode::FAILURE
        }
    }
}

/// The frame of `file` at `at` seconds, small.
fn frame_at(file: &Path, at: f64) -> Option<egui::ColorImage> {
    let o = Command::new("ffmpeg").args(["-hide_banner", "-loglevel", "error", "-ss", &format!("{at:.3}"), "-i"]).arg(file).args(["-frames:v", "1", "-vf", "scale=480:-2", "-f", "image2pipe", "-c:v", "png", "-"]).stdin(Stdio::null()).output().ok()?;
    capture::decode(&o.stdout).ok()
}

fn close(ctx: &egui::Context) {
    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
}

/// A row of buttons under the page, the main one at the right.
fn buttons(ui: &mut egui::Ui, body: impl FnOnce(&mut egui::Ui)) {
    ui.add_space(14.0);
    ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), BUTTON.y), Layout::right_to_left(Align::Center), body);
}

fn button(ui: &mut egui::Ui, label: &str, enabled: bool) -> bool {
    ui.add_enabled(enabled, egui::Button::new(label).min_size(BUTTON)).clicked()
}

impl App {
    fn setup_page(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let Screen::Setup { options, tools, looking } = &mut self.screen else { return };
        if let Ok(t) = looking.try_recv() {
            *tools = Some(Box::new(t));
        }
        let ready = tools.as_deref();
        let can = ready.is_some_and(|t| !t.attempts(options.target, options.kind).is_empty());
        let sound = ready.is_none_or(|t| t.can_add_sound(options.kind));
        prefs::card(ui, t!("record-what"), |ui| {
            widgets::segmented(ui, &mut options.target, &[(Target::Screen, t!("record-screen")), (Target::Window, t!("record-window")), (Target::Region, t!("record-region"))]);
            if let Some(t) = ready.filter(|_| !can) {
                ui.label(RichText::new(super::missing(t, options.target)).weak());
            }
        });
        ui.add_space(10.0);
        prefs::card(ui, t!("record-sound"), |ui| {
            prefs::grid(ui, "snip-record-sound", |ui| {
                ui.label(t!("record-microphone"));
                widgets::switch(ui, &mut options.microphone, sound, t!("record-microphone"));
                ui.end_row();
                ui.label(t!("record-computer-sound"));
                widgets::switch(ui, &mut options.computer, sound, t!("record-computer-sound"));
                ui.end_row();
                ui.label(t!("record-format"));
                widgets::segmented(ui, &mut options.kind, &[(Kind::Mp4, "MP4"), (Kind::Webm, "WebM")]);
                ui.end_row();
            });
        });
        let go = ctx.input(|i| i.key_pressed(Key::Enter));
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            close(&ctx);
        }
        let mut options = *options;
        if !sound {
            (options.microphone, options.computer) = (false, false);
        }
        let shot = self.shot.is_some();
        let mut record = false;
        buttons(ui, |ui| {
            record = button(ui, t!("record-start"), can) || (go && can);
            if button(ui, t!("record-cancel"), true) {
                close(&ctx);
            }
        });
        if record && !shot {
            self.s.record_target = options.target.name().into();
            (self.s.record_microphone, self.s.record_computer, self.s.record_webm) = (options.microphone, options.computer, options.kind == Kind::Webm);
            self.s.save();
            // A process of its own, after this window has gone from the screen.
            if let Ok(exe) = std::env::current_exe() {
                match Command::new(exe).args(options.args()).args(["--delay", "0.6"]).stdin(Stdio::null()).stdout(Stdio::null()).spawn() {
                    Ok(_) => close(&ctx),
                    Err(e) => self.screen = Screen::Problem(e.to_string()),
                }
            }
        }
    }

    fn controls_page(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let Screen::Controls { started } = self.screen else { return };
        ui.vertical_centered(|ui| {
            ui.add_space(6.0);
            ui.label(RichText::new(clock(started.elapsed().as_secs_f64())).font(fonts::ui_font(40.0)));
            ui.add_space(8.0);
            if button(ui, t!("record-stop"), true) {
                stop();
            }
        });
        if self.shot.is_none() {
            if stopping() {
                close(&ctx);
            }
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }
    }

    fn problem_page(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let Screen::Problem(text) = &self.screen else { return };
        ui.label(RichText::new(t!("record-failed")).strong());
        ui.add_space(6.0);
        egui::ScrollArea::vertical().max_height(80.0).show(ui, |ui| ui.label(text));
        buttons(ui, |ui| {
            if button(ui, t!("record-close"), true) || ctx.input(|i| i.key_pressed(Key::Escape)) {
                close(&ctx);
            }
        });
    }

    fn saved_page(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        if let Some((tools, rx)) = &mut self.tools
            && let Some(t) = rx.as_ref().and_then(|r| r.try_recv().ok())
        {
            *tools = t;
            *rx = None;
        }
        let looking = self.tools.as_ref().is_some_and(|(_, rx)| rx.is_some());
        let tools = self.tools.as_ref().map(|(t, _)| t.clone()).unwrap_or_default();
        let shot = self.shot.is_some();
        let Screen::Saved(v) = &mut self.screen else { return };
        if let Some(Ok(done)) = v.cutting.as_ref().map(|r| r.try_recv()) {
            v.cutting = None;
            match done {
                Ok(cut) => {
                    (v.size, v.length) = (cut.size, cut.length);
                    (v.from, v.to, v.trimming, v.file) = (0.0, v.length.unwrap_or(0.0), false, cut.file);
                    // The new file's frames are asked for if it's trimmed again.
                    (v.frames, v.asked) = (Default::default(), None);
                    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(Vec2::new(460.0, 190.0)));
                }
                Err(e) => self.note = Some(t!("record-trim-failed", error = e)),
            }
        }
        let name = v.file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        ui.label(RichText::new(t!("record-saved")).strong());
        ui.add(egui::Label::new(name).truncate()).on_hover_text(rivet_xdg::text::tidy_path(&v.file));
        let mut facts = vec![rivet_i18n::fmt::size(v.size)];
        if let Some(l) = v.length {
            facts.insert(0, clock(l));
        }
        ui.label(RichText::new(facts.join(" · ")).weak());
        if let Some(n) = &self.note {
            ui.label(RichText::new(n).weak());
        }
        let can_trim = !tools.ffmpeg.is_empty() && v.length.is_some_and(|l| l > 1.0);
        if v.trimming {
            let length = v.length.unwrap_or(0.0);
            trim_frames(ui, v, &ctx, shot);
            ui.spacing_mut().slider_width = 320.0;
            let time = |s: f64, _| clock(s);
            prefs::grid(ui, "snip-trim", |ui| {
                ui.label(t!("record-trim-start"));
                if ui.add(egui::Slider::new(&mut v.from, 0.0..=length).custom_formatter(time)).changed() {
                    v.to = v.to.max((v.from + 1.0).min(length));
                    v.from = v.from.min(v.to - 1.0).max(0.0);
                }
                ui.end_row();
                ui.label(t!("record-trim-end"));
                if ui.add(egui::Slider::new(&mut v.to, 0.0..=length).custom_formatter(time)).changed() {
                    v.from = v.from.min((v.to - 1.0).max(0.0));
                    v.to = v.to.max(v.from + 1.0).min(length);
                }
                ui.end_row();
            });
            let cutting = v.cutting.is_some();
            let (mut save, mut back) = (false, false);
            buttons(ui, |ui| {
                save = button(ui, t!("record-save-trimmed"), !cutting);
                back = button(ui, t!("record-cancel"), !cutting);
                if cutting {
                    widgets::spinner(ui);
                }
            });
            if back {
                v.trimming = false;
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(Vec2::new(460.0, 190.0)));
            }
            if save && !shot {
                let (tx, rx) = channel();
                let (file, from, to, ctx) = (v.file.clone(), v.from, v.to, ctx.clone());
                std::thread::spawn(move || {
                    let cut = super::trim(&tools, &file, from, to).map(|file| Cut { size: std::fs::metadata(&file).map(|m| m.len()).unwrap_or(0), length: super::seconds(&file), file });
                    let _ = tx.send(cut);
                    ctx.request_repaint();
                });
                v.cutting = Some(rx);
                self.note = None;
            }
            return;
        }
        let file = v.file.clone();
        let (mut open_it, mut copy, mut trim) = (false, false, false);
        buttons(ui, |ui| {
            open_it = button(ui, t!("record-open"), true);
            copy = button(ui, t!("record-copy-path"), true);
            trim = ui.add_enabled(can_trim, egui::Button::new(t!("record-trim")).min_size(BUTTON)).on_disabled_hover_text(t!("record-trim-needs")).clicked();
        });
        if trim {
            v.trimming = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(Vec2::new(560.0, 420.0)));
        }
        if looking {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
        if open_it
            && !shot
            && let Err(e) = rivet_xdg::launch::open_url(&file.to_string_lossy())
        {
            self.note = Some(e);
        }
        if copy && !shot {
            let path = file.to_string_lossy().into_owned();
            // wl-copy keeps offering it after this window closes.
            if std::env::var_os("WAYLAND_DISPLAY").is_some() && capture::has("wl-copy") {
                std::thread::spawn(move || Command::new("wl-copy").args(["--", &path]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status());
            } else {
                ctx.copy_text(path);
            }
            self.note = Some(t!("record-copied-path").into());
        }
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            close(&ctx);
        }
    }

    fn pick_page(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let Screen::Pick { image, texture, size, from, to } = &mut self.screen else { return };
        if let Some(i) = image.take() {
            // A screen wider than the largest texture is shown smaller; the place is kept in
            // the frame's own pixels.
            let side = ctx.input(|i| i.max_texture_side).max(2048);
            *texture = Some(ctx.load_texture("rivet-snip-frame", within(i, side), egui::TextureOptions::LINEAR));
            // Asked again once the window is up: a compositor that tiles windows may not take
            // it from the start.
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));
        }
        let Some(tex) = texture else { return };
        let full = ui.max_rect();
        let resp = ui.allocate_rect(full, Sense::click_and_drag());
        let [fw, fh] = *size;
        let scale = (full.width() / fw as f32).min(full.height() / fh as f32);
        let area = Rect::from_center_size(full.center(), Vec2::new(fw as f32, fh as f32) * scale);
        let p = ui.painter();
        p.rect_filled(full, 0.0, Color32::BLACK); // check-app: allow (behind the screen's own picture)
        p.image(tex.id(), area, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
        if resp.drag_started() {
            *from = resp.interact_pointer_pos().map(|p| area.clamp(p));
        }
        if let Some(at) = resp.interact_pointer_pos() {
            *to = area.clamp(at);
        }
        let dim = Color32::from_black_alpha(140);
        match *from {
            Some(a) => {
                let keep = Rect::from_two_pos(a, *to);
                for part in [
                    Rect::from_min_max(area.min, Pos2::new(area.max.x, keep.min.y)),
                    Rect::from_min_max(Pos2::new(area.min.x, keep.max.y), area.max),
                    Rect::from_min_max(Pos2::new(area.min.x, keep.min.y), Pos2::new(keep.min.x, keep.max.y)),
                    Rect::from_min_max(Pos2::new(keep.max.x, keep.min.y), Pos2::new(area.max.x, keep.max.y)),
                ] {
                    p.rect_filled(part, 0.0, dim); // check-app: allow (the dimmed part meets the picture's square edge)
                }
                p.rect_stroke(keep, 0.0, Stroke::new(1.5, Color32::WHITE), egui::StrokeKind::Outside); // check-app: allow (the region is square, as the video will be)
                if resp.drag_stopped() {
                    let px = |v: f32, min: f32, max: u32| (((v - min) / scale).round().max(0.0) as u32).min(max);
                    let (x, y) = (px(keep.min.x, area.min.x, fw), px(keep.min.y, area.min.y, fh));
                    let (r, b) = (px(keep.max.x, area.min.x, fw), px(keep.max.y, area.min.y, fh));
                    let area = Area { x, y, w: r - x, h: b - y };
                    if area.w >= 2 && area.h >= 2 {
                        println!("{} {} {} {} {fw} {fh}", area.x, area.y, area.w, area.h);
                        close(&ctx);
                    } else {
                        *from = None;
                    }
                }
            }
            None => {
                p.rect_filled(area, 0.0, dim); // check-app: allow (over the whole picture)
                p.text(area.center(), egui::Align2::CENTER_CENTER, t!("record-drag"), fonts::ui_font(18.0), Color32::WHITE);
            }
        }
        ctx.set_cursor_icon(egui::CursorIcon::Crosshair);
        if ctx.input(|i| i.key_pressed(Key::Escape) || i.pointer.secondary_clicked()) {
            close(&ctx);
        }
    }
}

/// `image`, made smaller when a side of it is longer than `side`.
fn within(image: egui::ColorImage, side: usize) -> egui::ColorImage {
    let [w, h] = image.size;
    if w.max(h) <= side {
        return image;
    }
    let scale = side as f32 / w.max(h) as f32;
    let (nw, nh) = ((w as f32 * scale) as u32, (h as f32 * scale) as u32);
    let bytes: Vec<u8> = image.pixels.iter().flat_map(|c| c.to_array()).collect();
    match image::RgbaImage::from_raw(w as u32, h as u32, bytes) {
        Some(full) => {
            let small = image::imageops::resize(&full, nw.max(1), nh.max(1), image::imageops::FilterType::Triangle);
            egui::ColorImage::from_rgba_premultiplied([small.width() as usize, small.height() as usize], small.as_raw())
        }
        None => image,
    }
}

/// The frames where the trimmed video starts and ends.
fn trim_frames(ui: &mut egui::Ui, v: &mut Saved, ctx: &egui::Context, shot: bool) {
    if let Some(Ok(images)) = v.loading.as_ref().map(|r| r.try_recv()) {
        v.loading = None;
        for (i, image) in images.into_iter().enumerate() {
            v.frames[i] = image.map(|img| ctx.load_texture(format!("rivet-snip-trim-{i}"), img, egui::TextureOptions::LINEAR));
        }
    }
    if shot && v.frames[0].is_none() {
        for (i, frame) in v.frames.iter_mut().enumerate() {
            *frame = Some(ctx.load_texture(format!("rivet-snip-trim-{i}"), crate::gui::demo::picture(), egui::TextureOptions::LINEAR));
        }
    }
    let want = (v.from, v.to);
    let dragging = ctx.input(|i| i.pointer.any_down());
    if !shot && !dragging && v.loading.is_none() && v.asked != Some(want) {
        v.asked = Some(want);
        let (tx, rx) = channel();
        let (file, ctx, length) = (v.file.clone(), ctx.clone(), v.length.unwrap_or(0.0));
        std::thread::spawn(move || {
            // The very end has no frame after it.
            let _ = tx.send([frame_at(&file, want.0), frame_at(&file, want.1.min(length - 0.2).max(0.0))]);
            ctx.request_repaint();
        });
        v.loading = Some(rx);
    }
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let size = Vec2::new((ui.available_width() - 10.0) / 2.0, 140.0);
        ui.spacing_mut().item_spacing.x = 10.0;
        for tex in &v.frames {
            let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
            ui.painter().rect_filled(rect, rivet_look::theme::r_sm(), ui.visuals().extreme_bg_color);
            if let Some(t) = tex {
                let s = t.size_vec2();
                let fit = (rect.width() / s.x).min(rect.height() / s.y);
                ui.painter().image(t.id(), Rect::from_center_size(rect.center(), s * fit), Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
            }
        }
    });
    ui.add_space(6.0);
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let c = self.s.look.choice();
        self.look.set_fonts(&ctx, "", "", "");
        self.look.set_style(self.s.look.style);
        self.look.frame(&ctx, &c, self.shot.is_none());
        let pick = matches!(self.screen, Screen::Pick { .. });
        let v = ctx.global_style().visuals.clone();
        let frame = egui::Frame::new().fill(v.panel_fill).inner_margin(if pick { 0 } else { 14 });
        egui::CentralPanel::default().frame(frame).show(ui, |ui| match self.screen {
            Screen::Setup { .. } => self.setup_page(ui),
            Screen::Controls { .. } => self.controls_page(ui),
            Screen::Saved(_) => self.saved_page(ui),
            Screen::Problem(_) => self.problem_page(ui),
            Screen::Pick { .. } => self.pick_page(ui),
        });
        if matches!(self.screen, Screen::Setup { tools: None, .. }) {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
        if let Some(shot) = self.shot.as_mut() {
            shot.step(&ctx);
        }
    }
}
