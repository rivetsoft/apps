//! The face drawn in memory over a made-up wallpaper and saved as a picture, for checks and
//! screenshots. Made-up state from the environment: RIVET_LOCK_TYPED=N (dots),
//! RIVET_LOCK_ERROR=1 (a wrong password, with Caps Lock on), RIVET_LOCK_CONFIRM=1 (Shut Down
//! asking for a second click), RIVET_LOCK_SIZE=1920x1080 (the screen, else 1280 by 800),
//! RIVET_LOCK_TIME=9:41 (the clock, else now), RIVET_LOCK_LAYOUT=widgets|sidebar|sticker|poster|desk,
//! RIVET_LOCK_BLUR=0 (the wallpaper sharp), RIVET_STYLE=glass with RIVET_GLASS=... (the screen in Glass),
//! RIVET_LOCK_EXTRAS=1 (a note, the battery and a track playing),
//! RIVET_LOCK_TRACK=TITLE|ARTIST (that track playing; `long` for a made-up one too long for its card),
//! RIVET_LOCK_NAME=NAME (the person's name, else Rivet),
//! RIVET_LOCK_SESSION=NAME (the login screen's desktop to start, as its control shows it).

use std::path::PathBuf;
use std::time::Duration;

use chrono::{Local, NaiveTime, TimeZone};
use eframe::egui::{self, Pos2, Rect};

use crate::face::{self, LockAct, Track};
use crate::look::{Layout, Look, Theme};

/// Draw the screen and save it to `path`, over `wallpaper` (else a made-up one).
/// `greeter`: the login screen, with its hint for other accounts.
pub fn run(path: PathBuf, mut look: Look, greeter: bool, wallpaper: Option<PathBuf>) {
    let size = std::env::var("RIVET_LOCK_SIZE").ok().and_then(|s| s.split_once('x').and_then(|(w, h)| Some([w.parse::<u32>().ok()?, h.parse::<u32>().ok()?]))).unwrap_or([1280, 800]);
    if let Ok(l) = std::env::var("RIVET_LOCK_LAYOUT") {
        let layout = Layout::from_key(&l);
        look.style = layout.style();
        match look.style {
            crate::look::Style::Modern | crate::look::Style::Glass | crate::look::Style::Mono | crate::look::Style::Blueprint | crate::look::Style::Pixel => look.modern = layout,
            crate::look::Style::Retro => look.retro = layout,
        }
    }
    // RIVET_STYLE=glass with RIVET_GLASS=... : the screen in Glass, with those adjustments.
    if std::env::var("RIVET_STYLE").as_deref() == Ok("glass") {
        look.style = crate::look::Style::Glass;
    }
    if let Ok(g) = std::env::var("RIVET_GLASS") {
        look.glass = rivet_look::glass::Glass::parse(&g);
    }
    if std::env::var("RIVET_LOCK_BLUR").as_deref() == Ok("0") {
        look.blur = false;
    }
    rivet_kit::headless::run([size[0] as f32, size[1] as f32], move |cc| Box::new(Shot::new(cc, path, look, greeter, wallpaper, size)));
}

/// A track whose title and artist are far longer than the media card, for RIVET_LOCK_TRACK=long.
const LONG: &str = "Everything You Ever Wanted to Know About the Sea but Were Afraid to Ask (Extended Harbor Mix)|The Harbor Lights Orchestra and the Low Tide Choir featuring Marina Vale";

struct Shot {
    look: Look,
    theme: Theme,
    wall: Option<egui::TextureHandle>,
    shot: rivet_kit::Shot,
    greeter: bool,
}

impl Shot {
    fn new(cc: &eframe::CreationContext, path: PathBuf, look: Look, greeter: bool, wallpaper: Option<PathBuf>, [w, h]: [u32; 2]) -> Shot {
        let dir = std::env::temp_dir().join(format!("rivet-lock-shot-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let wall = wallpaper.or_else(|| crate::demo_wallpaper(&dir)).and_then(|p| {
            let px = crate::background(&p, w, h, look.blur)?;
            // BGRA: back to RGBA for egui.
            let rgba: Vec<u8> = px.as_chunks::<4>().0.iter().flat_map(|c| [c[2], c[1], c[0], 255]).collect();
            Some(egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba))
        });
        let _ = std::fs::remove_dir_all(&dir);
        let wall = wall.map(|img| cc.egui_ctx.load_texture("lock-wall", img, egui::TextureOptions::LINEAR));
        Shot { look, theme: Theme::new(false), wall, shot: rivet_kit::Shot::new(path), greeter }
    }
}

impl eframe::App for Shot {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.theme.begin(&ctx, &self.look);
        let full = ui.max_rect();
        if let Some(t) = &self.wall {
            ui.painter().image(t.id(), full, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), egui::Color32::WHITE);
        }
        let env = |k: &str| std::env::var(k).ok();
        let error = env("RIVET_LOCK_ERROR").as_deref() == Some("1");
        let extras = env("RIVET_LOCK_EXTRAS").as_deref() == Some("1");
        let session = env("RIVET_LOCK_SESSION");
        let name = env("RIVET_LOCK_NAME");
        let track = env("RIVET_LOCK_TRACK").map(|t| if t == "long" { LONG.to_string() } else { t });
        let now = env("RIVET_LOCK_TIME").and_then(|t| NaiveTime::parse_from_str(&t, "%H:%M").ok()).and_then(|t| Local.from_local_datetime(&Local::now().date_naive().and_time(t)).single()).unwrap_or_else(Local::now);
        let [accent, second, third] = self.theme.colors(&self.look);
        let view = face::View {
            name: name.as_deref().unwrap_or("Rivet"),
            avatar: None,
            typed: env("RIVET_LOCK_TYPED").and_then(|v| v.parse().ok()).unwrap_or(0),
            caps_lock: error,
            busy: false,
            message: error.then_some(("Wrong password", true)).or(self.greeter.then_some((face::ANOTHER, false))),
            since_error: error.then_some(Duration::from_secs(1)),
            power: self.look.power,
            confirm: (env("RIVET_LOCK_CONFIRM").as_deref() == Some("1")).then_some(LockAct::ShutDown),
            accent,
            second,
            third,
            clock_format: &self.look.clock_format,
            now,
            layout: self.look.layout(),
            radius: self.look.radius,
            date: self.look.date,
            user: self.look.user || self.greeter,
            locked: !self.greeter,
            dim: self.look.dim as f32 / 100.0,
            note: if extras { Some("Back at 2") } else { Some(self.look.note.as_str()).filter(|n| !n.is_empty()) },
            battery: (extras && self.look.battery).then_some(82),
            track: match track.as_deref().map(|t| t.split_once('|').unwrap_or((t, ""))) {
                Some((title, artist)) => Some(Track { title, artist, playing: true }),
                None => (extras && self.look.media).then_some(Track { title: "Low Tide", artist: "Harbor Lights", playing: true }),
            },
            session: session.as_deref().filter(|_| self.greeter),
            glass: (self.look.style == crate::look::Style::Glass).then_some((self.look.glass, self.look.blur)),
        };
        face::draw(ui, &view);
        self.shot.step(&ctx);
    }
}
