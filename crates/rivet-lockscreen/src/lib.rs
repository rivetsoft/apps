//! What Rivet Shell's lock screen and Rivet Greeter (greetd's login screen) share, so the two
//! look the same and stay that way:
//!
//! - `face`: the screen itself, drawn with egui: the time, who, the password field, power.
//! - `look`: the part of a person's settings the screen uses (accent, style, font, clock), as
//!   text and as an egui theme.
//! - `screen`: the Wayland program that shows the face on one screen, the wallpaper on the
//!   rest, and asks for the password, as a session lock, a layer over the desktop or one full-screen window.
//! - `handoff`: `/var/lib/rivet-greeter`, where each person's session leaves its wallpaper,
//!   look, name, picture and session for the login screen, and the login screen finds them.
//! - `shot`: the face drawn in memory and saved as a picture, for checks and screenshots.
//! - `greetd`: signing in through greetd, and `greet`, the whole login screen, which Rivet
//!   Greeter runs and `rivet-shell greeter` runs too when Rivet Greeter isn't installed, so a
//!   login screen set up with Rivet Shell 0.1.2 keeps working.
//!
//! Checking the password is left to the program: PAM for the lock screen, greetd for the
//! greeter.

pub mod face;
pub mod greetd;
pub mod greetd_config;
pub mod handoff;
pub mod look;
mod modern;
pub mod screen;
pub mod shot;

pub use face::glyph;

rivet_i18n::catalog!("rivet-lockscreen");

/// What the screen says when the password is wrong; the lock screen counts tries by it.
pub fn wrong_password() -> &'static str {
    rivet_i18n::t!("wrong-password")
}
pub use look::{Layout, Look, Style};

/// The login screen: sign in through greetd, which starts the session when this returns.
/// `app_id` and `title` name the program showing it.
pub fn greet(app_id: &'static str, title: &'static str) -> Result<u8, String> {
    screen::run(screen::Screen { mode: screen::Mode::Greet, people: handoff::people(), sessions: handoff::sessions(), check: greetd::sign_in, on_locked: |_| {}, app_id, title })
}

use std::path::{Path, PathBuf};

/// Someone the screen is for: who, how their screen looks, and the session to start (the
/// greeter's).
#[derive(Clone, Debug)]
pub struct Person {
    pub login: String,
    pub name: String,
    pub look: Look,
    pub wallpaper: Option<PathBuf>,
    /// Pictures of them, tried in order.
    pub faces: Vec<PathBuf>,
    pub session: Vec<String>,
}

/// Wipe a password from memory, then empty it.
pub fn wipe(s: &mut String) {
    // SAFETY: zeros are valid UTF-8.
    unsafe { s.as_bytes_mut().fill(0) };
    s.clear();
}

/// The login name of who's running this: the real user, not $USER (which anyone can set).
pub fn login_name() -> String {
    let uid = unsafe { libc::getuid() };
    let pw = unsafe { libc::getpwuid(uid) };
    if !pw.is_null() {
        let name = unsafe { std::ffi::CStr::from_ptr((*pw).pw_name) };
        return name.to_string_lossy().into_owned();
    }
    std::env::var("USER").unwrap_or_default()
}

/// A person's picture as AccountsService keeps it.
pub fn accounts_face(login: &str) -> PathBuf {
    PathBuf::from(format!("/var/lib/AccountsService/icons/{login}"))
}

/// A picture's file, opened only when it's an ordinary file of a sensible size, and without
/// waiting: the login screen opens what each person left as its own user, and a pipe in a
/// picture's place would never answer.
fn open_picture(path: &Path) -> Option<std::io::BufReader<std::fs::File>> {
    use std::os::unix::fs::OpenOptionsExt;
    let f = std::fs::File::options().read(true).custom_flags(libc::O_NONBLOCK).open(path).ok()?;
    f.metadata().is_ok_and(|m| m.is_file() && m.len() <= 256 * 1024 * 1024).then(|| std::io::BufReader::new(f))
}

/// The first of these pictures that opens, cut square.
pub fn avatar(paths: &[PathBuf]) -> Option<eframe::egui::ColorImage> {
    let img = paths.iter().find_map(|p| image::ImageReader::new(open_picture(p)?).with_guessed_format().ok()?.decode().ok())?;
    let side = img.width().min(img.height());
    let sq = img.crop_imm((img.width() - side) / 2, (img.height() - side) / 2, side, side).resize_exact(192, 192, image::imageops::FilterType::Triangle).to_rgba8();
    Some(eframe::egui::ColorImage::from_rgba_unmultiplied([192, 192], sq.as_raw()))
}

/// The wallpaper for a screen of this size (BGRA), blurred when asked.
pub fn background(path: &Path, w: u32, h: u32, blur: bool) -> Option<Vec<u8>> {
    let img = image::ImageReader::new(open_picture(path)?).with_guessed_format().ok()?.decode().ok()?.into_rgba8();
    let (iw, ih) = (img.width(), img.height());
    let px = rivet_kit::scale::cover_bgra(img.into_raw(), iw, ih, w, h)?;
    if !blur {
        return Some(px);
    }
    // Down to a small picture, softened, and back up: a wide blur for little work.
    let img = image::RgbaImage::from_raw(w, h, px)?;
    let (sw, sh) = ((w / 24).max(8), (h / 24).max(8));
    let small = image::imageops::resize(&img, sw, sh, image::imageops::FilterType::Triangle);
    let small = image::imageops::blur(&small, 2.0);
    let big = image::imageops::resize(&small, w, h, image::imageops::FilterType::CatmullRom);
    Some(big.into_raw())
}

/// The wallpaper Rivet's wallpapers package (rivet-wallpapers) installs: Rivet Shell's first
/// wallpaper, and the login screen's for anyone who hasn't left one.
pub const DEFAULT_WALLPAPER: &str = "/usr/share/backgrounds/rivet/dusk.png";

/// `DEFAULT_WALLPAPER`, when it's installed.
pub fn default_wallpaper() -> Option<PathBuf> {
    Some(PathBuf::from(DEFAULT_WALLPAPER)).filter(|p| p.is_file())
}

/// A made-up wallpaper (a soft gradient) saved in `dir`, for checks and screenshots.
pub fn demo_wallpaper(dir: &Path) -> Option<PathBuf> {
    let (w, h) = (640u32, 400u32);
    let img = image::RgbaImage::from_fn(w, h, |x, y| {
        let fx = x as f32 / w as f32;
        let fy = y as f32 / h as f32;
        let r = (40.0 + 120.0 * fx * (1.0 - fy)) as u8;
        let g = (36.0 + 60.0 * fy) as u8;
        let b = (70.0 + 110.0 * (1.0 - fx) + 40.0 * fy) as u8;
        image::Rgba([r, g, b, 255])
    });
    let p = dir.join("demo-wallpaper.png");
    img.save(&p).ok()?;
    Some(p)
}

#[cfg(test)]
mod pictures {
    use super::*;

    /// A pipe where a picture should be is passed over at once, and the next picture is used.
    #[test]
    fn a_pipe_is_not_waited_on() {
        let dir = std::env::temp_dir().join(format!("rivet-lockscreen-pipe-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let pipe = dir.join("face");
        let c = std::ffi::CString::new(pipe.to_str().unwrap()).unwrap();
        assert_eq!(unsafe { libc::mkfifo(c.as_ptr(), 0o644) }, 0);
        let real = demo_wallpaper(&dir).unwrap();
        assert!(background(&pipe, 64, 40, false).is_none());
        assert!(avatar(&[pipe, real]).is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod words {
    #[test]
    fn every_language_has_every_message() {
        assert_eq!(crate::I18N.problems(), Vec::<String>::new());
    }
}
