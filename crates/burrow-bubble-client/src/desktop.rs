//! Follow your desktop: this computer's desktop colors, sent to the paired Burrow Bubble server
//! whenever they change, so the web app and the phone can wear them ("Follow NAME's desktop" in
//! the web app's Preferences). The colors are the ones every Rivet app already reads to match
//! the desktop (rivet-look's palette: ~/.config/rivet/colors.css or the GTK color files a theme
//! generator writes), so it works on any desktop that has them, under any shell or compositor.
//!
//! Every app that shows the sync status icon does this, from one thread per program
//! (`keep_sending`). Nothing is read or sent while this computer isn't paired. Colors go out
//! once they've held still for a moment, no more often than every fifteen seconds, and never
//! twice: what was last sent is kept in the cache folder, which every Rivet app shares, so two
//! apps open at once send one request between them, and the server tells no one about colors it
//! already has.

use serde_json::{Map, Value, json};
use std::time::{Duration, Instant};

/// How long colors must hold still before they're sent: a theme generator writes several files.
pub const SETTLE: Duration = Duration::from_secs(2);
/// The least time between two sends.
pub const GAP: Duration = Duration::from_secs(15);
/// How long to leave the server alone after a send failed.
pub const RETRY: Duration = Duration::from_secs(60);

/// The request's body for a palette's colors: (name, color) for each one the desktop has, the
/// names as rivet-look's, the colors as #rrggbb.
pub fn body(colors: &[(&str, Option<[u8; 3]>)]) -> Option<String> {
    let mut map = Map::new();
    for (name, c) in colors {
        if let Some([r, g, b]) = c {
            map.insert(name.to_string(), Value::String(format!("#{r:02x}{g:02x}{b:02x}")));
        }
    }
    if !["accent", "window_bg", "view_bg"].iter().any(|k| map.contains_key(*k)) {
        return None;
    }
    Some(json!({ "colors": map }).to_string())
}

/// When to send: the throttle, apart from the reading and the sending so it can be checked.
#[derive(Default)]
pub struct Sender {
    /// What the server has, as far as this program knows.
    sent: Option<String>,
    /// The colors waiting to go, and since when they've been the same.
    waiting: Option<(String, Instant)>,
    last: Option<Instant>,
    failed: Option<Instant>,
}

impl Sender {
    /// Whether to send `colors` now. `paired`: this computer has a server. `kept`: what the cache
    /// folder says was last sent, by this app or another.
    pub fn due(&mut self, now: Instant, colors: Option<&str>, paired: bool, kept: Option<&str>) -> bool {
        if !paired {
            // Paired again later, with this server or another, everything is sent anew.
            *self = Sender::default();
            return false;
        }
        let Some(colors) = colors else {
            self.waiting = None;
            return false;
        };
        if self.sent.as_deref() == Some(colors) || kept == Some(colors) {
            self.sent = Some(colors.to_string());
            self.waiting = None;
            return false;
        }
        let since = match &self.waiting {
            Some((c, since)) if c == colors => *since,
            _ => {
                self.waiting = Some((colors.to_string(), now));
                now
            }
        };
        now.duration_since(since) >= SETTLE && self.last.is_none_or(|l| now.duration_since(l) >= GAP) && self.failed.is_none_or(|f| now.duration_since(f) >= RETRY)
    }

    /// A send ended.
    pub fn done(&mut self, now: Instant, colors: &str, ok: bool) {
        self.last = Some(now);
        if ok {
            self.sent = Some(colors.to_string());
            self.waiting = None;
            self.failed = None;
        } else {
            self.failed = Some(now);
        }
    }
}

#[cfg(feature = "ui")]
fn kept_file() -> std::path::PathBuf {
    rivet_xdg::places::cache_home().join("burrow-bubble/desktop-colors-sent")
}

/// What was last sent to `server`, by any Rivet app on this computer.
#[cfg(feature = "ui")]
fn kept(server: &str) -> Option<String> {
    let text = std::fs::read_to_string(kept_file()).ok()?;
    let (url, colors) = text.split_once('\n')?;
    (url == server).then(|| colors.to_string())
}

#[cfg(feature = "ui")]
fn keep(server: &str, colors: &str) {
    let file = kept_file();
    if let Some(dir) = file.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = rivet_marks::write_atomic(&file, &format!("{server}\n{colors}"));
}

/// The desktop's colors as the request's body, with the files to watch for a change.
#[cfg(feature = "ui")]
fn read() -> (Option<String>, Vec<std::path::PathBuf>) {
    let (palette, watched) = rivet_look::palette::load();
    let Some(p) = palette else { return (None, watched) };
    let c = |c: Option<egui::Color32>| c.map(|c| [c.r(), c.g(), c.b()]);
    let colors = [
        ("accent", c(p.accent)),
        ("accent_fg", c(p.accent_fg)),
        ("window_bg", c(p.window_bg)),
        ("window_fg", c(p.window_fg)),
        ("view_bg", c(p.view_bg)),
        ("view_fg", c(p.view_fg)),
        ("headerbar_bg", c(p.headerbar_bg)),
        ("sidebar_bg", c(p.sidebar_bg)),
        ("popover_bg", c(p.popover_bg)),
        ("secondary", c(p.secondary)),
        ("tertiary", c(p.tertiary)),
    ];
    (body(&colors), watched)
}

/// Starts the thread that sends this computer's desktop colors to its server as they change.
/// Safe to call every frame: only the first call in a program does anything. The thread waits
/// five seconds before its first look, so a program that only draws a picture and leaves does
/// nothing, and while this computer isn't paired it only checks, from the saved connection,
/// whether it is.
#[cfg(feature = "ui")]
pub fn keep_sending() {
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        let _ = std::thread::Builder::new().name("desktop-colors".into()).spawn(|| {
            let mut watch = Watch::default();
            loop {
                std::thread::sleep(Duration::from_secs(5));
                watch.look(Instant::now());
            }
        });
    });
}

/// The thread's state: the throttle, and the desktop's colors as last read with the files they
/// came from.
#[cfg(feature = "ui")]
#[derive(Default)]
struct Watch {
    sender: Sender,
    colors: Option<String>,
    watched: Vec<std::path::PathBuf>,
    times: Vec<Option<std::time::SystemTime>>,
    looked: bool,
}

#[cfg(feature = "ui")]
impl Watch {
    /// One look: reads the colors if their files changed, and sends them when they're due.
    /// True when it sent them.
    fn look(&mut self, now: Instant) -> bool {
        let mtimes = |files: &[std::path::PathBuf]| -> Vec<Option<std::time::SystemTime>> { files.iter().map(|p| std::fs::metadata(p).and_then(|m| m.modified()).ok()).collect() };
        let Some((server, _)) = crate::status::Status::paired() else {
            self.sender.due(now, None, false, None);
            return false;
        };
        // The color files are read again only when one of them changed.
        if !self.looked || mtimes(&self.watched) != self.times {
            (self.colors, self.watched) = read();
            self.times = mtimes(&self.watched);
            self.looked = true;
        }
        let Some(colors) = self.colors.clone() else { return false };
        if !self.sender.due(now, Some(&colors), true, kept(&server).as_deref()) {
            return false;
        }
        // Only now is the keyring opened, for the token.
        let ok = crate::Server::saved().is_some_and(|s| serde_json::from_str::<Value>(&colors).is_ok_and(|b| s.call("PUT", "/api/v1/look/desktop", Some(b)).is_ok()));
        self.sender.done(now, &colors, ok);
        if ok {
            keep(&server, &colors);
        }
        ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_body_holds_the_colors_the_desktop_has() {
        assert_eq!(body(&[("accent", Some([0x88, 0xc0, 0xd0])), ("window_bg", Some([0x2e, 0x34, 0x40])), ("secondary", None)]).unwrap(), r##"{"colors":{"accent":"#88c0d0","window_bg":"#2e3440"}}"##);
        assert_eq!(body(&[("secondary", Some([1, 2, 3]))]), None, "an accent or a background, or nothing to wear");
        assert_eq!(body(&[]), None);
    }

    #[test]
    fn colors_go_once_they_hold_still_and_never_twice() {
        let t = Instant::now();
        let s = |n: u64| t + Duration::from_secs(n);
        let (blue, red) = (r##"{"colors":{"accent":"#0000ff"}}"##, r##"{"colors":{"accent":"#ff0000"}}"##);
        let mut sender = Sender::default();
        // An unpaired computer sends nothing, however long the colors have been there.
        for n in 0..100 {
            assert!(!sender.due(s(n), Some(blue), false, None));
        }
        // Paired: the colors wait until they've held still, then go once.
        assert!(!sender.due(s(100), Some(blue), true, None));
        assert!(!sender.due(s(101), Some(blue), true, None));
        assert!(sender.due(s(102), Some(blue), true, None));
        sender.done(s(102), blue, true);
        for n in 103..200 {
            assert!(!sender.due(s(n), Some(blue), true, None), "the same colors aren't sent again");
        }
        // A new wallpaper: still settling, then held back until fifteen seconds after the last send.
        let mut sender = Sender::default();
        assert!(!sender.due(s(0), Some(blue), true, None));
        assert!(sender.due(s(2), Some(blue), true, None));
        sender.done(s(2), blue, true);
        assert!(!sender.due(s(4), Some(red), true, None));
        assert!(!sender.due(s(10), Some(red), true, None), "settled, but too soon after the last");
        assert!(sender.due(s(17), Some(red), true, None));
        // Colors that keep moving wait for the last of them.
        sender.done(s(17), red, true);
        assert!(!sender.due(s(40), Some(blue), true, None));
        assert!(!sender.due(s(41), Some(red), true, Some(red)), "back to what's sent: nothing to do");
        assert!(!sender.due(s(42), Some(blue), true, None));
        assert!(!sender.due(s(43), Some(blue), true, None));
        assert!(sender.due(s(44), Some(blue), true, None));
    }

    /// Against a running server: BURROW_BUBBLE_E2E_URL and a computer's BURROW_BUBBLE_E2E_TOKEN, with
    /// the ui feature (cargo test -p burrow-bubble-client --features ui -- --ignored sends_this).
    /// Pairs as a second computer in folders of its own, gives that desktop a color file as a
    /// theme generator writes one, and checks the server has its colors; then changes the file,
    /// as a new wallpaper does, and checks the server has the new ones. Nothing is sent before
    /// it's paired or after it's forgotten.
    #[cfg(feature = "ui")]
    #[test]
    #[ignore]
    fn sends_this_desktops_colors_as_they_change() {
        use crate::Server;
        let url = std::env::var("BURROW_BUBBLE_E2E_URL").unwrap();
        let owner = Server::with_token(&url, &std::env::var("BURROW_BUBBLE_E2E_TOKEN").unwrap()).unwrap();
        let dir = std::env::temp_dir().join(format!("burrow-bubble-desktop-{}", std::process::id()));
        // SAFETY: this test is run on its own, so no other thread reads the environment.
        unsafe {
            std::env::set_var("XDG_CONFIG_HOME", dir.join("config"));
            std::env::set_var("XDG_CACHE_HOME", dir.join("cache"));
        }
        let css = |accent: &str, bg: &str| format!("@define-color accent_bg_color {accent};\n@define-color window_bg_color {bg};\n@define-color window_fg_color #d8dee9;\n@define-color view_bg_color {bg};\n");
        let file = dir.join("config/rivet/colors.css");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, css("#88c0d0", "#2e3440")).unwrap();
        let listed = || owner.call("GET", "/api/v1/look/desktops", None).unwrap()["desktops"].as_array().unwrap().iter().find(|d| d["name"] == "Colors test").cloned();
        let t = Instant::now();
        let mut watch = Watch::default();
        assert!(!watch.look(t) && !watch.looked, "an unpaired computer reads and sends nothing");

        let code = owner.call("POST", "/api/v1/pairings", Some(json!({ "kind": "computer" }))).unwrap()["code"].as_str().unwrap().to_string();
        let paired = Server::pair(&url, &code, "Colors test").unwrap();
        assert!(!watch.look(t + Duration::from_secs(10)), "the colors settle first");
        assert!(watch.look(t + Duration::from_secs(13)));
        assert_eq!(listed().unwrap()["colors"], json!({ "accent": "#88c0d0", "window_bg": "#2e3440", "window_fg": "#d8dee9", "view_bg": "#2e3440" }));
        assert!(!watch.look(t + Duration::from_secs(60)), "the same colors aren't sent again");
        // Another Rivet app starting up on this computer finds they're sent already.
        assert!(!Watch::default().look(t + Duration::from_secs(70)) && !Watch::default().look(t + Duration::from_secs(80)));

        // A new wallpaper.
        std::thread::sleep(Duration::from_millis(1100));
        std::fs::write(&file, css("#d08770", "#1e2030")).unwrap();
        assert!(!watch.look(t + Duration::from_secs(100)));
        assert!(watch.look(t + Duration::from_secs(103)));
        assert_eq!(listed().unwrap()["colors"]["accent"], "#d08770");

        paired.forget().unwrap();
        assert!(listed().is_none(), "forgotten, its colors are gone from the server");
        assert!(!watch.look(t + Duration::from_secs(200)));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn another_apps_send_counts_and_a_failed_one_waits() {
        let t = Instant::now();
        let s = |n: u64| t + Duration::from_secs(n);
        let blue = r##"{"colors":{"accent":"#0000ff"}}"##;
        // Another Rivet app on this computer already sent these.
        let mut sender = Sender::default();
        for n in 0..10 {
            assert!(!sender.due(s(n), Some(blue), true, Some(blue)));
        }
        // The server couldn't be reached: a minute before the next try, not every five seconds.
        let mut sender = Sender::default();
        sender.due(s(0), Some(blue), true, None);
        assert!(sender.due(s(2), Some(blue), true, None));
        sender.done(s(2), blue, false);
        assert!(!sender.due(s(30), Some(blue), true, None));
        assert!(sender.due(s(62), Some(blue), true, None));
        // No palette on this desktop: nothing to send.
        assert!(!sender.due(s(100), None, true, None));
        // Unpaired and paired again: the new server hasn't these colors yet.
        sender.done(s(100), blue, true);
        assert!(!sender.due(s(200), Some(blue), false, None));
        assert!(!sender.due(s(201), Some(blue), true, None));
        assert!(sender.due(s(203), Some(blue), true, None));
    }
}
