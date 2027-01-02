//! What the panel and widgets show about the computer (workspaces, open apps, volume, network,
//! battery, processor and memory), read on a background thread so drawing never waits, and the
//! things the shell does (switch workspace, change the volume, launch, power).
//!
//! Workspaces and open windows come from the compositor: niri, Hyprland and Sway are asked
//! through their own tools; on other compositors the panel simply has no workspace buttons.
//!
//! Asking means running a program, so the thread asks only when something says there's news:
//! the compositor's event stream and `pactl subscribe` are left running
//! and each line from one marks its part to be read again (`follow`). A part whose program
//! isn't there, or has stopped, is read every second as before.

use rivet_i18n::t;
use std::io::BufRead;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Compositor {
    Niri,
    /// Softcore, Rivet's own. `softcore msg` answers as `niri msg` does.
    Softcore,
    Hyprland,
    /// mango (mangowm), talked to with mmsg.
    Mango,
    Sway,
    Other,
}

impl Compositor {
    /// From the session's environment: each compositor's socket variable, else
    /// XDG_CURRENT_DESKTOP (for a program started some other way).
    pub fn detect() -> Compositor {
        let has = |k: &str| std::env::var_os(k).is_some_and(|v| !v.is_empty());
        if has("SOFTCORE_SOCKET") {
            return Compositor::Softcore;
        } else if has("NIRI_SOCKET") {
            return Compositor::Niri;
        } else if has("HYPRLAND_INSTANCE_SIGNATURE") {
            return Compositor::Hyprland;
        } else if has("MANGO_INSTANCE_SIGNATURE") {
            return Compositor::Mango;
        } else if has("SWAYSOCK") {
            return Compositor::Sway;
        }
        Compositor::named(&std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default())
    }

    /// From XDG_CURRENT_DESKTOP's names. The Rivetsoft desktop is Softcore, whether or not
    /// softcore is named after it.
    fn named(desktops: &str) -> Compositor {
        let desk = desktops.to_lowercase();
        let named = |n: &str| desk.split(':').any(|d| d == n);
        if named("softcore") || named("rivetsoft") {
            Compositor::Softcore
        } else if named("niri") {
            Compositor::Niri
        } else if named("hyprland") {
            Compositor::Hyprland
        } else if named("mango") || named("mangowc") || named("mangowm") {
            Compositor::Mango
        } else if named("sway") {
            Compositor::Sway
        } else {
            Compositor::Other
        }
    }

    /// The program that talks to niri, or to Softcore, which takes the same words.
    pub fn msg(self) -> &'static str {
        if self == Compositor::Softcore { "softcore" } else { "niri" }
    }

    pub fn name(self) -> &'static str {
        match self {
            Compositor::Niri => "niri",
            Compositor::Softcore => "Softcore",
            Compositor::Hyprland => "Hyprland",
            Compositor::Mango => "mango",
            Compositor::Sway => "Sway",
            Compositor::Other => t!("sys-your-compositor"),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Workspace {
    /// What switching to it is given (niri's index, Hyprland's id, Sway's number).
    pub key: String,
    /// The compositor's own id for it, which its windows name (niri's and Softcore's id,
    /// Hyprland's); empty where it has none.
    pub id: String,
    pub label: String,
    pub active: bool,
    /// Has windows (where the compositor says).
    pub busy: bool,
    pub output: String,
    /// The one the compositor's actions go to: in view on the display with the focus.
    pub focused: bool,
    /// Its windows float instead of sitting in columns, where the compositor can do both and
    /// says which (Softcore). None elsewhere.
    pub floating: Option<bool>,
    /// Its windows sit in rows one under the other instead of columns (Softcore). None
    /// elsewhere.
    pub vertical: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub enum Net {
    #[default]
    None,
    Wired,
    Wifi(String),
}

/// What's playing (through MPRIS on the session bus, else through playerctl).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Media {
    pub player: String,
    pub title: String,
    pub artist: String,
    pub playing: bool,
    pub album: String,
    /// The cover's picture file (empty: none, or not fetched yet).
    pub art: String,
    /// The player's bus name (empty: read through playerctl) and its desktop entry.
    pub bus: String,
    pub app: String,
    /// A browser tab's site.
    pub site: String,
    pub can_prev: bool,
    pub can_next: bool,
    pub can_seek: bool,
    pub can_raise: bool,
    /// None: the player doesn't offer it.
    pub shuffle: Option<bool>,
    pub repeat: Option<crate::mpris::Repeat>,
    /// The player's own volume, 0 to 100.
    pub volume: Option<u32>,
}

impl Media {
    fn of(p: &crate::mpris::Player) -> Media {
        Media {
            player: p.label(),
            title: p.title.clone(),
            artist: p.artist.clone(),
            playing: p.playing,
            album: p.album.clone(),
            art: p.art_url.clone(),
            bus: p.bus.clone(),
            app: p.app.clone(),
            site: p.site(),
            can_prev: p.can_prev,
            can_next: p.can_next,
            can_seek: p.can_seek && p.clock.len > 0.0,
            can_raise: p.can_raise,
            shuffle: p.shuffle,
            repeat: p.repeat,
            volume: p.volume.map(|v| (v * 100.0).round() as u32),
        }
    }
}

/// The switcher's players: each by its name, or by its track where two have the same name
/// (two mpv windows).
fn tabs(players: &[crate::mpris::Player]) -> Vec<PlayerTab> {
    let live: Vec<_> = players.iter().filter(|p| p.has_track()).collect();
    let names: Vec<String> = live.iter().map(|p| p.label()).collect();
    live.iter()
        .zip(&names)
        .map(|(p, n)| {
            let twice = names.iter().filter(|m| *m == n).count() > 1;
            let name = if twice && !p.title.is_empty() { p.title.clone() } else { n.clone() };
            PlayerTab { bus: p.bus.clone(), name, app: p.app.clone(), title: p.title.clone(), playing: p.playing }
        })
        .collect()
}

/// A player in the switcher.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct PlayerTab {
    pub bus: String,
    pub name: String,
    pub app: String,
    pub title: String,
    pub playing: bool,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Status {
    pub workspaces: Vec<Workspace>,
    /// The window with the focus fills its screen (where the compositor says).
    pub fullscreen: bool,
    /// App ids (or window classes) with windows open, lower case, in the order first seen.
    pub running: Vec<String>,
    /// The focused window's title.
    pub window: String,
    /// The focused window's app id (lower case) and process, for the app menu (no process:
    /// the compositor doesn't say).
    pub focus_app: String,
    pub focus_pid: Option<u32>,
    /// The id of the workspace with the focused window (`Workspace::id`), where the compositor
    /// says.
    pub focus_ws: Option<String>,
    /// Volume 0–150 and muted.
    pub volume: Option<(u32, bool)>,
    /// Microphone volume and muted.
    pub mic: Option<(u32, bool)>,
    /// Screen brightness 0–100 (laptops' panels).
    pub brightness: Option<u32>,
    pub media: Option<Media>,
    /// How far into it, and how long it is, in seconds (0 long: the player doesn't say). Kept
    /// apart from `media`, which changes only with the track.
    pub media_pos: (u32, u32),
    /// The same, counted forward when drawn, for a smooth progress bar.
    pub media_clock: crate::mpris::Clock,
    /// Every player with something loaded, for switching between them.
    pub players: Vec<PlayerTab>,
    pub net: Net,
    /// Wi-Fi radio on (when NetworkManager says).
    pub wifi_on: Option<bool>,
    /// Bluetooth powered (when there's a controller).
    pub bluetooth: Option<bool>,
    /// The VPNs there are, and which are on.
    pub vpns: Vec<crate::vpn::Vpn>,
    /// The power mode in use (power-saver, balanced, performance), when a daemon offers them.
    pub profile: Option<String>,
    /// The power modes offered, least power first.
    pub profiles: Vec<String>,
    /// Battery percent and charging (or full).
    pub battery: Option<(u32, bool)>,
    /// The battery in full, when UPower tells: its state, time left, health, devices' batteries.
    pub power: Option<crate::upower::Battery>,
    /// Processor use, 0–100.
    pub cpu: f32,
    /// Memory used and total, in bytes.
    pub mem: (u64, u64),
    /// What the keyboard types: the input method's sources, or the layouts (none: neither).
    pub input: Option<crate::input_source::Sources>,
}

/// The latest status, and a counter bumped whenever it changes.
#[derive(Clone)]
pub struct Live {
    pub status: Arc<Mutex<Status>>,
    pub generation: Arc<AtomicU64>,
    poke: Arc<Mutex<Sender<bool>>>,
    /// The shell changed something itself: every part is read, told of or not.
    force: Arc<AtomicBool>,
    /// A popup of the shell's has the keyboard: the window it came from keeps the focus.
    hold: Arc<AtomicBool>,
    /// The players on the session bus (None: no bus, so playerctl is asked).
    mpris: Option<crate::mpris::Mpris>,
}

impl Live {
    pub fn get(&self) -> Status {
        self.status.lock().map(|s| s.clone()).unwrap_or_default()
    }
    pub fn generation(&self) -> u64 {
        self.generation.load(Ordering::Relaxed)
    }
    pub fn hold_focus(&self, on: bool) {
        self.hold.store(on, Ordering::Relaxed);
    }
    /// Ask the player shown to do something.
    pub fn media(&self, cmd: crate::mpris::Cmd) {
        match &self.mpris {
            Some(m) => m.run(cmd),
            None => {
                if let Some(args) = cmd.playerctl() {
                    let args: Vec<&str> = args.iter().map(String::as_str).collect();
                    spawn("playerctl", &args);
                }
                self.refresh(false);
            }
        }
    }
    /// Read again now (after the shell changed something), `all`: the slow parts too.
    pub fn refresh(&self, all: bool) {
        self.force.store(true, Ordering::Relaxed);
        if let Ok(p) = self.poke.lock() {
            let _ = p.send(all);
        }
    }
}

/// One part of the status that a program left running tells of.
#[derive(Default)]
struct Part {
    /// The program is running: without it the part is read every second.
    live: AtomicBool,
    /// It said something since the part was last read.
    news: AtomicBool,
}

impl Part {
    /// Whether to read the part now; `read` is when it last was. One with nothing telling of
    /// it is read every second; even one that's told of is read again every `RESYNC`, in case
    /// something was missed.
    fn due(&self, read: &mut Instant) -> bool {
        let every = if self.live.load(Ordering::Relaxed) { RESYNC } else { TICK - Duration::from_millis(100) };
        let due = self.news.swap(false, Ordering::Relaxed) || read.elapsed() >= every;
        if due {
            *read = Instant::now();
        }
        due
    }
}

#[derive(Default)]
struct Told {
    /// Workspaces, open apps and the focused window's title.
    comp: Part,
    /// The volume and the microphone.
    audio: Part,
    media: Part,
}

const RESYNC: Duration = Duration::from_secs(60);
/// How often to look whether the slow readings (the network, Bluetooth, VPNs, the power mode)
/// could have changed, and how often to take them even when nothing says so.
const SLOW_LOOK: Duration = Duration::from_secs(10);
const SLOW_RESYNC: Duration = Duration::from_secs(60);
/// The readings that are only files (processor, memory, battery) are taken this often.
const TICK: Duration = Duration::from_millis(900);
/// At least this long between readings that events ask for (a window's title can change many
/// times a second).
const SETTLE: Duration = Duration::from_millis(150);

/// Where a part's news comes from.
enum Source {
    Program(&'static str, Vec<&'static str>),
    Socket(std::path::PathBuf),
}

/// Keep `source` open on a thread of its own: each line `wants` marks `part` as having news and
/// wakes the status thread. A program that isn't installed is left alone (the part is read
/// every second); one that ends is started again, less and less often if it keeps ending.
fn follow(name: &str, told: Arc<Told>, part: fn(&Told) -> &Part, poke: Sender<bool>, source: Source, wants: fn(&str) -> bool) {
    let _ = std::thread::Builder::new().name(format!("rivet-shell {name}")).spawn(move || {
        let mut wait = Duration::from_secs(2);
        loop {
            let began = Instant::now();
            let mut child = None;
            let lines: Box<dyn BufRead> = match &source {
                Source::Program(cmd, args) => {
                    use std::os::unix::process::CommandExt;
                    let mut c = std::process::Command::new(cmd);
                    c.args(args).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null());
                    // It ends with the shell, even a shell that was killed.
                    unsafe {
                        c.pre_exec(|| {
                            crate::guard::end_with_parent();
                            Ok(())
                        });
                    }
                    let Ok(mut c) = c.spawn() else { return };
                    let Some(out) = c.stdout.take() else { return };
                    child = Some(c);
                    Box::new(std::io::BufReader::new(out))
                }
                Source::Socket(path) => match std::os::unix::net::UnixStream::connect(path) {
                    Ok(s) => Box::new(std::io::BufReader::new(s)),
                    Err(_) => return,
                },
            };
            let p = part(&told);
            p.live.store(true, Ordering::Relaxed);
            for line in lines.lines().map_while(Result::ok) {
                if wants(&line) {
                    p.news.store(true, Ordering::Relaxed);
                    if poke.send(false).is_err() {
                        break;
                    }
                }
            }
            p.live.store(false, Ordering::Relaxed);
            if let Some(mut c) = child {
                let _ = c.kill();
                let _ = c.wait();
            }
            if poke.send(false).is_err() {
                return;
            }
            wait = if began.elapsed() > Duration::from_secs(30) { Duration::from_secs(2) } else { (wait * 2).min(Duration::from_secs(120)) };
            std::thread::sleep(wait);
        }
    });
}

/// niri's events about workspaces and windows, but not the ones that come many times a second
/// and change nothing shown (a window's size while it's resized, when it was last focused).
fn niri_wants(line: &str) -> bool {
    (line.starts_with("{\"Workspace") || line.starts_with("{\"Window")) && !line.starts_with("{\"WindowLayoutsChanged") && !line.starts_with("{\"WindowFocusTimestampChanged")
}

/// Sound devices and the default ones: not the apps playing, and not programs coming and going
/// (every `wpctl` run is one).
fn pactl_wants(line: &str) -> bool {
    [" on sink #", " on source #", " on server"].iter().any(|k| line.contains(k))
}

fn follow_all(compositor: Compositor, told: &Arc<Told>, poke: &Sender<bool>, bus: bool) {
    let any = |_: &str| true;
    let comp = match compositor {
        Compositor::Niri | Compositor::Softcore => Some((Source::Program(compositor.msg(), vec!["msg", "-j", "event-stream"]), niri_wants as fn(&str) -> bool)),
        Compositor::Hyprland => std::env::var_os("XDG_RUNTIME_DIR").zip(std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE")).map(|(run, his)| (Source::Socket(std::path::PathBuf::from(run).join("hypr").join(his).join(".socket2.sock")), any as fn(&str) -> bool)),
        Compositor::Sway => Some((Source::Program("swaymsg", vec!["-m", "-t", "subscribe", "[\"workspace\",\"window\"]"]), any as fn(&str) -> bool)),
        Compositor::Mango | Compositor::Other => None,
    };
    if let Some((source, wants)) = comp {
        follow("compositor events", told.clone(), |t| &t.comp, poke.clone(), source, wants);
    }
    // Where the shell can't ask the compositor for its windows (Sway and others) or can't close
    // them (mango), the window list every client can follow says. It only tells of news, so
    // mango's tags are still read every second.
    if matches!(compositor, Compositor::Sway | Compositor::Mango | Compositor::Other) {
        let (told, poke) = (told.clone(), poke.clone());
        crate::toplevel::start(move || {
            told.comp.news.store(true, Ordering::Relaxed);
            let _ = poke.send(false);
        });
    }
    follow("sound events", told.clone(), |t| &t.audio, poke.clone(), Source::Program("pactl", vec!["subscribe"]), pactl_wants);
    if !bus {
        follow("player events", told.clone(), |t| &t.media, poke.clone(), Source::Program("playerctl", vec!["metadata", "--follow", "--format", "{{status}}\t{{playerName}}\t{{artist}}\t{{title}}\t{{album}}\t{{mpris:artUrl}}\t{{mpris:length}}"]), any);
    }
}

/// Start reading the status on a thread; `wake` is called after each change.
pub fn start(compositor: Compositor, wake: impl Fn() + Send + 'static) -> Live {
    let (poke, poked) = channel::<bool>();
    let told = Arc::new(Told::default());
    let mpris = {
        let (told, poke) = (told.clone(), poke.clone());
        crate::mpris::Mpris::start(move || {
            told.media.news.store(true, Ordering::Relaxed);
            let _ = poke.send(false);
        })
    };
    if mpris.is_some() {
        told.media.live.store(true, Ordering::Relaxed);
    }
    follow_all(compositor, &told, &poke, mpris.is_some());
    let live = Live { status: Arc::new(Mutex::new(Status::default())), generation: Arc::new(AtomicU64::new(0)), poke: Arc::new(Mutex::new(poke)), force: Arc::default(), hold: Arc::default(), mpris };
    let l = live.clone();
    std::thread::Builder::new()
        .name("rivet-shell status".into())
        .spawn(move || {
            let mut cpu = CpuMeter::default();
            // The system bus, for UPower and the power modes; what only the slow reading asks
            // (the battery's health, devices' batteries).
            let bus = crate::upower::system();
            let mut power_details: (Option<u32>, Vec<crate::upower::Gadget>) = (None, Vec::new());
            let mut input = crate::input_source::Reader::default();
            let mut input_at = Instant::now() - Duration::from_secs(60);
            let long_ago = Instant::now() - Duration::from_secs(60);
            let (mut slow_at, mut tick_at, mut comp_at, mut audio_at, mut media_at) = (long_ago, long_ago, long_ago, long_ago, long_ago);
            // Where the track was when the player was last asked, to count on from.
            let mut media_from = (0u32, 0u32);
            let mut s = Status::default();
            let mut all = false;
            // What the slow readings stood on when they were last taken, when that was, and
            // whether to take them once more (what follows a change settles a little later).
            let (mut marks, mut slow_read_at, mut settling): (Option<String>, _, _) = (None, long_ago, false);
            loop {
                let began = Instant::now();
                let forced = l.force.swap(false, Ordering::Relaxed);
                let mut next = s.clone();
                if told.comp.due(&mut comp_at) || forced {
                    next.workspaces = workspaces(compositor);
                    next.running = running(compositor, &s.running);
                    let f = focused(compositor);
                    if f.2.is_some() || !f.1.is_empty() || !l.hold.load(Ordering::Relaxed) {
                        (next.window, next.focus_app, next.focus_pid, next.focus_ws, next.fullscreen) = f;
                    }
                }
                if told.audio.due(&mut audio_at) || forced {
                    next.volume = volume("@DEFAULT_AUDIO_SINK@");
                    next.mic = volume("@DEFAULT_AUDIO_SOURCE@");
                }
                next.brightness = brightness();
                // The player is asked when it has news, and every few seconds while it plays
                // (a jump made in the player itself); between those the seconds are counted here.
                let playing = s.media.as_ref().is_some_and(|m| m.playing);
                if let Some(mp) = &l.mpris {
                    // Told of every change; the seconds are counted from the player's clock.
                    if told.media.due(&mut media_at) || forced {
                        let shown = mp.get();
                        next.media = shown.player.as_ref().map(Media::of);
                        next.media_clock = shown.player.as_ref().map(|p| p.clock).unwrap_or_default();
                        next.players = tabs(&shown.players);
                    }
                    let c = next.media_clock;
                    next.media_pos = if next.media.is_some() { (c.at(Instant::now()) as u32, c.len as u32) } else { (0, 0) };
                } else if told.media.due(&mut media_at) || forced || (playing && media_at.elapsed() >= Duration::from_secs(4)) {
                    media_at = Instant::now();
                    (next.media, next.media_pos) = match read_media() {
                        Some((m, pos)) => (Some(m), pos),
                        None => (None, (0, 0)),
                    };
                    media_from = next.media_pos;
                    let (at, len) = next.media_pos;
                    let on = next.media.as_ref().is_some_and(|m| m.playing);
                    next.media_clock = crate::mpris::Clock { at: at as f64, len: len as f64, rate: 1.0, since: on.then(Instant::now) };
                    next.players = next.media.iter().map(|m| PlayerTab { bus: String::new(), name: m.player.clone(), app: m.player.clone(), title: m.title.clone(), playing: m.playing }).collect();
                } else if playing {
                    let now = media_from.0 + media_at.elapsed().as_secs() as u32;
                    next.media_pos = (if media_from.1 > 0 { now.min(media_from.1) } else { now }, media_from.1);
                }
                // Every couple of seconds, and at once when asked to look again (a switch).
                if all || input_at.elapsed() >= Duration::from_millis(2500) {
                    input_at = Instant::now();
                    next.input = input.read(compositor);
                }
                if tick_at.elapsed() >= TICK {
                    tick_at = Instant::now();
                    next.cpu = cpu.read();
                    next.mem = memory();
                    (next.power, next.battery) = match bus.as_ref().map(crate::upower::battery) {
                        Some(Ok(Some(b))) => (Some(crate::upower::Battery { health: power_details.0, devices: power_details.1.clone(), ..b }), Some((b.pct, b.charging()))),
                        Some(Ok(None)) => (None, None),
                        // No UPower to ask: the kernel's files.
                        _ => (None, battery()),
                    };
                }
                let publish = |next: Status, s: &mut Status| {
                    if next != *s {
                        *s = next;
                        if let Ok(mut g) = l.status.lock() {
                            *g = s.clone();
                        }
                        l.generation.fetch_add(1, Ordering::Relaxed);
                        wake();
                    }
                };
                // The slow readings each start a program or two (nmcli, bluetoothctl), so they're
                // taken when the kernel's files say something changed, and now and then.
                let look = all || slow_at.elapsed() >= SLOW_LOOK;
                let now_marks = if look { slow_marks() } else { None };
                let changed = look && (now_marks.is_none() || now_marks != marks);
                if look {
                    slow_at = Instant::now();
                }
                if all || changed || (look && (settling || slow_read_at.elapsed() >= SLOW_RESYNC)) {
                    // The quick readings show first; the slow tools (Bluetooth waits up to 2 s)
                    // follow.
                    publish(next.clone(), &mut s);
                    settling = changed;
                    marks = now_marks;
                    slow_read_at = Instant::now();
                    next.net = network();
                    next.wifi_on = wifi_radio();
                    next.bluetooth = bluetooth();
                    next.vpns = crate::vpn::read().list;
                    let modes = bus.as_ref().and_then(crate::upower::profiles);
                    (next.profile, next.profiles) = match modes {
                        Some(p) => (Some(p.active), p.offered),
                        None => (None, Vec::new()),
                    };
                    if let Some(c) = &bus {
                        power_details = crate::upower::details(c);
                        if let Some(b) = next.power.as_mut() {
                            (b.health, b.devices) = power_details.clone();
                        }
                    }
                }
                publish(next, &mut s);
                // Asked to look again (a slider moved, a toggle flipped, news from outside):
                // look soon, once it has settled.
                all = match poked.recv_timeout(TICK.saturating_sub(tick_at.elapsed()).max(Duration::from_millis(20))) {
                    Ok(a) => {
                        std::thread::sleep(SETTLE.saturating_sub(began.elapsed()).max(Duration::from_millis(60)));
                        a || poked.try_iter().collect::<Vec<bool>>().contains(&true)
                    }
                    Err(RecvTimeoutError::Timeout) => false,
                    Err(RecvTimeoutError::Disconnected) => return,
                };
            }
        })
        .ok();
    live
}

/// A command's output, or nothing (missing tools are fine: that part just doesn't show).
pub(crate) fn output(cmd: &str, args: &[&str]) -> Option<String> {
    #[cfg(test)]
    tests::RUNS.fetch_add(1, Ordering::Relaxed);
    let out = std::process::Command::new(cmd).args(args).stdin(std::process::Stdio::null()).stderr(std::process::Stdio::null()).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

fn json(cmd: &str, args: &[&str]) -> Option<Value> {
    serde_json::from_str(&output(cmd, args)?).ok()
}

fn workspaces(c: Compositor) -> Vec<Workspace> {
    let s = |v: &Value, k: &str| v.get(k).map(|x| x.as_str().map(String::from).unwrap_or_else(|| x.to_string())).unwrap_or_default();
    let b = |v: &Value, k: &str| v.get(k).and_then(Value::as_bool).unwrap_or(false);
    let mut out = match c {
        Compositor::Niri | Compositor::Softcore => {
            let Some(Value::Array(list)) = json(c.msg(), &["msg", "-j", "workspaces"]) else { return Vec::new() };
            list.iter()
                .map(|w| {
                    let idx = s(w, "idx");
                    let name = w.get("name").and_then(Value::as_str).map(String::from);
                    let floating = w.get("layout").and_then(Value::as_str).map(|l| l == "floating");
                    let vertical = w.get("scroll").and_then(Value::as_str).map(|l| l == "vertical");
                    Workspace { label: name.unwrap_or_else(|| idx.clone()), key: idx, id: s(w, "id"), active: b(w, "is_active"), busy: w.get("active_window_id").is_some_and(|x| !x.is_null()), output: s(w, "output"), focused: b(w, "is_focused"), floating, vertical }
                })
                .collect()
        }
        Compositor::Hyprland => {
            let Some(Value::Array(list)) = json("hyprctl", &["-j", "workspaces"]) else { return Vec::new() };
            let active = json("hyprctl", &["-j", "monitors"]).and_then(|m| m.as_array().cloned()).unwrap_or_default();
            let actives: Vec<String> = active.iter().filter_map(|m| m.pointer("/activeWorkspace/id").map(|x| x.to_string())).collect();
            list.iter()
                .filter(|w| w.get("id").and_then(Value::as_i64).is_some_and(|i| i > 0))
                .map(|w| {
                    let id = s(w, "id");
                    Workspace { label: s(w, "name"), active: actives.contains(&id), key: id.clone(), id, busy: w.get("windows").and_then(Value::as_u64).unwrap_or(0) > 0, output: s(w, "monitor"), focused: false, floating: None, vertical: None }
                })
                .collect()
        }
        Compositor::Mango => {
            // Tags: {"all_tags":[{"monitor":"DP-1","tags":[{"index":1,"is_active":true,"client_count":2}…]}]}
            let Some(all) = json("mmsg", &["get", "all-tags"]) else { return Vec::new() };
            let mons = all.get("all_tags").and_then(Value::as_array).cloned().unwrap_or_default();
            mons.iter()
                .flat_map(|m| {
                    let out = s(m, "monitor");
                    m.get("tags").and_then(Value::as_array).cloned().unwrap_or_default().into_iter().map(move |t| {
                        let i = s(&t, "index");
                        Workspace { label: i.clone(), key: i, id: String::new(), active: b(&t, "is_active"), busy: t.get("client_count").and_then(Value::as_u64).unwrap_or(0) > 0, output: out.clone(), focused: false, floating: None, vertical: None }
                    })
                })
                .collect()
        }
        Compositor::Sway => {
            let Some(Value::Array(list)) = json("swaymsg", &["-t", "get_workspaces", "-r"]) else { return Vec::new() };
            list.iter().map(|w| Workspace { key: s(w, "num"), id: String::new(), label: s(w, "name"), active: b(w, "visible"), busy: true, output: s(w, "output"), focused: b(w, "focused"), floating: None, vertical: None }).collect()
        }
        Compositor::Other => Vec::new(),
    };
    out.sort_by_key(|w| (w.output.clone(), w.key.parse::<i64>().unwrap_or(i64::MAX)));
    out
}

/// The screens' names (DP-1, HDMI-A-1…), from the compositor (none from others).
pub fn screens(c: Compositor) -> Vec<String> {
    let from_list = |v: Option<Value>| -> Vec<String> { v.and_then(|v| v.as_array().cloned()).unwrap_or_default().iter().filter_map(|o| o.get("name").and_then(Value::as_str).map(String::from)).collect() };
    let mut names = match c {
        Compositor::Niri | Compositor::Softcore => json(c.msg(), &["msg", "-j", "outputs"]).and_then(|v| v.as_object().map(|o| o.keys().cloned().collect())).unwrap_or_default(),
        Compositor::Hyprland => from_list(json("hyprctl", &["-j", "monitors"])),
        Compositor::Mango => from_list(json("mmsg", &["get", "all-monitors"]).and_then(|v| v.get("monitors").cloned())),
        Compositor::Sway => from_list(json("swaymsg", &["-t", "get_outputs", "-r"])),
        Compositor::Other => Vec::new(),
    };
    names.sort();
    names
}

/// Open apps, keeping the order they were first seen in (so the dock doesn't shuffle).
fn running(c: Compositor, before: &[String]) -> Vec<String> {
    let list: Vec<String> = match (c, crate::toplevel::windows()) {
        (Compositor::Niri | Compositor::Softcore, _) => json(c.msg(), &["msg", "-j", "windows"]).and_then(|v| v.as_array().cloned()).unwrap_or_default().iter().filter_map(|w| w.get("app_id").and_then(Value::as_str).map(String::from)).collect(),
        (Compositor::Hyprland, _) => json("hyprctl", &["-j", "clients"]).and_then(|v| v.as_array().cloned()).unwrap_or_default().iter().filter_map(|w| w.get("class").and_then(Value::as_str).map(String::from)).collect(),
        (Compositor::Mango, _) => json("mmsg", &["get", "all-clients"]).and_then(|v| v.get("clients").and_then(Value::as_array).cloned()).unwrap_or_default().iter().filter_map(|w| w.get("appid").and_then(Value::as_str).map(String::from)).collect(),
        (_, Some(windows)) => windows.into_iter().map(|w| w.app_id).collect(),
        _ => Vec::new(),
    };
    let now: Vec<String> = list.into_iter().map(|s| s.to_lowercase()).filter(|s| !s.is_empty()).collect();
    let mut v: Vec<String> = before.iter().filter(|b| now.contains(b)).cloned().collect();
    for n in now {
        if !v.contains(&n) {
            v.push(n);
        }
    }
    v
}

/// The focused window: its title, app id (lower case), process and workspace's id.
fn focused(c: Compositor) -> (String, String, Option<u32>, Option<String>, bool) {
    let v = match (c, crate::toplevel::windows()) {
        (Compositor::Niri | Compositor::Softcore, _) => json(c.msg(), &["msg", "-j", "focused-window"]),
        (Compositor::Hyprland, _) => json("hyprctl", &["-j", "activewindow"]),
        // mango's own answer: the window list says none has the focus while one of the shell's
        // menus has the keyboard.
        (Compositor::Mango, _) => json("mmsg", &["get", "focusing-client"]),
        (_, Some(windows)) => {
            let Some(w) = windows.into_iter().find(|w| w.active) else { return Default::default() };
            // The window list has no process; Sway's own tree does.
            let pid = if c == Compositor::Sway { json("swaymsg", &["-t", "get_tree", "-r"]).as_ref().and_then(sway_focused_pid) } else { None };
            return (w.title.trim().to_string(), w.app_id.to_lowercase(), pid, None, false);
        }
        _ => None,
    };
    let Some(w) = v else { return Default::default() };
    let text = |k: &str| w.get(k).and_then(Value::as_str).map(|t| t.trim().to_string());
    let app = text("app_id").or_else(|| text("class")).or_else(|| text("appid")).unwrap_or_default().to_lowercase();
    let pid = w.get("pid").and_then(Value::as_u64).filter(|p| *p > 0).map(|p| p as u32);
    let ws = w.get("workspace_id").or_else(|| w.pointer("/workspace/id")).filter(|x| !x.is_null()).map(|x| x.to_string());
    // Softcore says whether it fills the screen; Hyprland gives a mode, where 2 and up does.
    let fullscreen = w.get("is_fullscreen").and_then(Value::as_bool) == Some(true) || w.get("fullscreen").and_then(Value::as_u64).is_some_and(|m| m >= 2);
    (text("title").unwrap_or_default(), app, pid, ws, fullscreen)
}

/// The focused window's process in Sway's tree.
fn sway_focused_pid(node: &Value) -> Option<u32> {
    if node.get("focused").and_then(Value::as_bool) == Some(true) {
        return node.get("pid").and_then(Value::as_u64).map(|p| p as u32);
    }
    ["nodes", "floating_nodes"].iter().filter_map(|k| node.get(*k).and_then(Value::as_array)).flatten().find_map(sway_focused_pid)
}

fn volume(target: &str) -> Option<(u32, bool)> {
    // FreeBSD without PipeWire: the base system's mixer.
    #[cfg(target_os = "freebsd")]
    if !has("wpctl") {
        return crate::freebsd::volume(target == "@DEFAULT_AUDIO_SOURCE@");
    }
    // "Volume: 0.45" or "Volume: 0.45 [MUTED]"
    let t = output("wpctl", &["get-volume", target])?;
    let v: f32 = t.split_whitespace().nth(1)?.parse().ok()?;
    Some(((v * 100.0).round() as u32, t.contains("MUTED")))
}

/// The first backlight's brightness, from the kernel (no tool needed to read it).
#[cfg(not(target_os = "freebsd"))]
fn brightness() -> Option<u32> {
    let d = std::fs::read_dir("/sys/class/backlight").ok()?.flatten().next()?.path();
    let get = |f: &str| std::fs::read_to_string(d.join(f)).ok()?.trim().parse::<f32>().ok();
    let (now, max) = (get("brightness")?, get("max_brightness")?);
    (max > 0.0).then(|| (now / max * 100.0).round() as u32)
}

/// What's playing, and (seconds in, seconds long).
fn read_media() -> Option<(Media, (u32, u32))> {
    let t = output("playerctl", &["metadata", "--format", "{{status}}\t{{playerName}}\t{{artist}}\t{{title}}\t{{album}}\t{{mpris:artUrl}}\t{{mpris:length}}\t{{position}}"])?;
    parse_media(t.lines().next()?)
}

fn parse_media(line: &str) -> Option<(Media, (u32, u32))> {
    let f: Vec<&str> = line.split('\t').collect();
    if f.len() < 4 || f[0] == "Stopped" || (f[3].trim().is_empty() && f[2].trim().is_empty()) {
        return None;
    }
    let field = |i: usize| f.get(i).map(|v| v.trim()).unwrap_or("");
    // Both in millionths of a second.
    let secs = |i: usize| (field(i).parse::<u64>().unwrap_or(0) / 1_000_000) as u32;
    let (len, pos) = (secs(6), secs(7));
    let md = Media {
        playing: f[0] == "Playing",
        player: f[1].to_string(),
        artist: f[2].trim().to_string(),
        title: f[3].trim().to_string(),
        album: field(4).to_string(),
        art: art_file(field(5), Arc::new(|| {})),
        app: f[1].to_string(),
        can_prev: true,
        can_next: true,
        can_seek: len > 0,
        ..Default::default()
    };
    Some((md, (if len > 0 { pos.min(len) } else { pos }, len)))
}

/// The cover as a file on this computer: a player's own file as it is; one on the web
/// fetched (with curl, where it's installed) into the cache, there from the next reading on.
pub fn art_file(url: &str, done: Arc<dyn Fn() + Send + Sync>) -> String {
    if let Some(path) = url.strip_prefix("file://") {
        return percent_decode(path);
    }
    let data = url.starts_with("data:");
    if !(url.starts_with("https://") || url.starts_with("http://") || data) {
        return String::new();
    }
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    url.hash(&mut h);
    let dir = rivet_xdg::places::cache_home().join("rivet-shell/covers");
    let file = dir.join(format!("{:016x}", h.finish()));
    if file.is_file() {
        return file.to_string_lossy().into_owned();
    }
    // A picture in the address itself (mpv's, for a cover inside the file): written out once.
    if data {
        let bytes = url.split_once(";base64,").and_then(|(_, b)| unbase64(b));
        let saved = bytes.is_some_and(|b| std::fs::create_dir_all(&dir).is_ok() && std::fs::write(&file, b).is_ok());
        if saved {
            trim_covers(&dir);
        }
        return if saved { file.to_string_lossy().into_owned() } else { String::new() };
    }
    // Asked for once (the part file marks one on its way), and moved into place when whole.
    let part = file.with_extension("part");
    if !part.exists() && has("curl") && std::fs::create_dir_all(&dir).is_ok() && std::fs::write(&part, b"").is_ok() {
        let (url, part, file) = (url.to_string(), part, file);
        std::thread::spawn(move || {
            let ok = std::process::Command::new("curl").args(["-sfL", "-m", "10", "--max-filesize", "8000000", "-o"]).arg(&part).arg("--").arg(&url).stdin(std::process::Stdio::null()).status().is_ok_and(|s| s.success());
            if ok {
                let _ = std::fs::rename(&part, &file);
            } else {
                let _ = std::fs::remove_file(&part);
            }
            trim_covers(&dir);
            if ok {
                done();
            }
        });
    }
    String::new()
}

/// Base64 (standard or URL-safe, padded or not, line breaks allowed) to bytes.
pub fn unbase64(s: &str) -> Option<Vec<u8>> {
    let val = |c: u8| -> Option<u32> {
        Some(match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => return None,
        } as u32)
    };
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0u32);
    for c in s.bytes().filter(|c| !c.is_ascii_whitespace() && *c != b'=') {
        acc = (acc << 6) | val(c)?;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Some(out)
}

/// Keep the newest covers only.
fn trim_covers(dir: &std::path::Path) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut files: Vec<_> = rd.flatten().filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path()))).collect();
    files.sort_by_key(|f| std::cmp::Reverse(f.0));
    for (_, p) in files.into_iter().skip(60) {
        let _ = std::fs::remove_file(p);
    }
}

pub fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%'
            && let Some(v) = s.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok())
        {
            out.push(v);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// What the slow readings depend on, from files that cost nothing to read: the network
/// interfaces and which are up, the radios' switches, Bluetooth's adapters and connections,
/// and the power mode. None where there are no such files, and the readings are always taken.
fn slow_marks() -> Option<String> {
    #[cfg(target_os = "freebsd")]
    return None;
    #[cfg(not(target_os = "freebsd"))]
    {
        let mut marks = String::new();
        let mut list = |dir: &str, files: &[&str]| {
            let mut names: Vec<_> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
            names.sort();
            for n in names {
                marks.push_str(&n);
                for f in files {
                    marks.push('=');
                    marks.push_str(&read(&format!("{dir}/{n}/{f}")).unwrap_or_default());
                }
                marks.push(';');
            }
            marks.push('|');
        };
        list("/sys/class/net", &["operstate"]);
        list("/sys/class/rfkill", &["soft", "hard"]);
        list("/sys/class/bluetooth", &[]);
        marks.push_str(&read("/sys/firmware/acpi/platform_profile").unwrap_or_default());
        Some(marks)
    }
}

pub fn wifi_radio() -> Option<bool> {
    let t = output("nmcli", &["radio", "wifi"])?;
    Some(t.trim() == "enabled")
}

/// Bluetooth's power (`timeout`, as bluetoothctl waits forever when bluetoothd isn't running).
pub fn bluetooth() -> Option<bool> {
    let any = std::fs::read_dir("/sys/class/bluetooth").ok()?.flatten().next().is_some();
    if !any {
        return None;
    }
    let t = output("timeout", &["2", "bluetoothctl", "show"])?;
    t.lines().find_map(|l| l.trim().strip_prefix("Powered:").map(|v| v.trim() == "yes"))
}

#[cfg(not(target_os = "freebsd"))]
fn read(p: &str) -> Option<String> {
    std::fs::read_to_string(p).ok().map(|s| s.trim().to_string())
}

/// The battery from the kernel's files (ACPI's on FreeBSD), as Rivet Gauge reads it.
fn battery() -> Option<(u32, bool)> {
    rivet_meter::battery().map(|b| (b.percent, b.charging))
}

#[cfg(not(target_os = "freebsd"))]
fn network() -> Net {
    let Ok(dir) = std::fs::read_dir("/sys/class/net") else { return Net::None };
    let mut wired = false;
    for e in dir.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if name == "lo" || name.starts_with("veth") || name.starts_with("docker") || name.starts_with("br-") || name.starts_with("virbr") || name.starts_with("zt") || name.starts_with("tun") {
            continue;
        }
        let p = e.path();
        if read(&format!("{}/operstate", p.display())).as_deref() != Some("up") {
            continue;
        }
        if p.join("wireless").exists() {
            let ssid = output("nmcli", &["-t", "-f", "active,ssid", "dev", "wifi"]).and_then(|t| t.lines().find_map(|l| l.strip_prefix("yes:").map(String::from))).or_else(|| output("iwgetid", &["-r"]).map(|s| s.trim().to_string())).unwrap_or_default();
            return Net::Wifi(ssid);
        }
        wired = true;
    }
    if wired { Net::Wired } else { Net::None }
}

/// The processor's share busy, read the way Rivet Gauge reads it (rivet-meter), to a tenth.
#[derive(Default)]
struct CpuMeter(rivet_meter::Cpu);

impl CpuMeter {
    fn read(&mut self) -> f32 {
        (self.0.read() * 10.0).round() / 10.0
    }
}

fn memory() -> (u64, u64) {
    let Some(m) = rivet_meter::memory() else { return (0, 0) };
    // Rounded to 64 MB, so the status (and the screen) doesn't change every second.
    (m.used() / (64 << 20) * (64 << 20), m.total)
}

// ------------------------------------------------------------------ doing things

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Power {
    Lock,
    Suspend,
    LogOut,
    Restart,
    ShutDown,
}

/// Run a program without waiting for it (and without its output).
pub fn spawn(cmd: &str, args: &[&str]) {
    if let Ok(child) = std::process::Command::new(cmd).args(args).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn() {
        reap(child);
    }
}

/// Wait for a program that was started and left to itself, so that when it ends it's gone
/// (one nobody waits for stays in the process list until the shell quits).
pub fn reap(mut child: std::process::Child) {
    let _ = std::thread::Builder::new().name("rivet-shell reap".into()).stack_size(64 * 1024).spawn(move || {
        let _ = child.wait();
    });
}

/// A Lua string literal, for a value placed inside `hyprctl dispatch`.
fn lua_quote(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '\\' | '"' => {
                o.push('\\');
                o.push(c);
            }
            '\n' => o.push_str("\\n"),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

/// Whether `hyprctl eval` was turned away because this Hyprland doesn't run a Lua config:
/// 0.55 and later with a conf config say so, and before 0.55 there is no `eval`.
pub(crate) fn hypr_eval_refused(said: &str) -> bool {
    let said = said.trim();
    said == "unknown request" || said.starts_with("eval is only supported")
}

/// Whether the running Hyprland has a Lua config, from its answer to a harmless `eval`. A Lua
/// config takes `hyprctl dispatch`'s argument as Lua (`hl.dsp.…`); a conf config, on any
/// version, takes the old words (`dispatch workspace 2`). Reading (`hyprctl -j workspaces`)
/// is the same on both. `None` when Hyprland didn't answer.
fn hypr_lua_from(said: Option<&str>) -> Option<bool> {
    let said = said?.trim();
    if said.is_empty() { None } else { Some(!hypr_eval_refused(said)) }
}

/// Asked once per Hyprland; until it answers, Lua, as 0.57 and later only run that.
fn hypr_lua() -> bool {
    static LUA: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if let Some(lua) = LUA.get() {
        return *lua;
    }
    match hypr_lua_from(output("hyprctl", &["eval", "return true"]).as_deref()) {
        Some(lua) => *LUA.get_or_init(|| lua),
        None => true,
    }
}

/// `dispatch`'s arguments in the words this Hyprland accepts. `legacy` is the old argument
/// list (`workspace`, `2`); `expr` is the Lua dispatcher call, without `hl.dispatch`
/// around it (`hyprctl dispatch` adds that).
fn hypr_dispatch_args<'a>(lua: bool, legacy: &[&'a str], expr: &'a str) -> Vec<&'a str> {
    let mut args = vec!["dispatch"];
    if lua {
        args.push(expr);
    } else {
        args.extend_from_slice(legacy);
    }
    args
}

fn hypr_dispatch(legacy: &[&str], expr: &str) {
    spawn("hyprctl", &hypr_dispatch_args(hypr_lua(), legacy, expr));
}

/// The same, waiting for it, so a close can be told apart from a refused one.
fn hypr_dispatch_wait(legacy: &[&str], expr: &str) -> Option<String> {
    output("hyprctl", &hypr_dispatch_args(hypr_lua(), legacy, expr))
}

/// Turn Hyprland's screens off or on. 0.55 and later: `hl.dsp.dpms`.
pub fn hypr_screens(on: bool) {
    let action = if on { "on" } else { "off" };
    let expr = format!("hl.dsp.dpms({{ action = \"{action}\" }})");
    hypr_dispatch(&["dpms", action], &expr);
}

pub fn focus_workspace(c: Compositor, key: &str) {
    match c {
        Compositor::Niri | Compositor::Softcore => spawn(c.msg(), &["msg", "action", "focus-workspace", key]),
        Compositor::Hyprland => {
            let expr = format!("hl.dsp.focus({{ workspace = {} }})", lua_quote(key));
            hypr_dispatch(&["workspace", key], &expr);
        }
        Compositor::Mango => spawn("mmsg", &["dispatch", &format!("view,{key},0")]),
        Compositor::Sway => spawn("swaymsg", &["workspace", "number", key]),
        Compositor::Other => {}
    }
}

/// Bring an app's window to the front, by its app id.
pub fn focus_app(c: Compositor, app: &str) {
    let app = app.to_lowercase();
    std::thread::spawn(move || match c {
        Compositor::Niri | Compositor::Softcore => {
            let id = json(c.msg(), &["msg", "-j", "windows"]).and_then(|v| v.as_array().cloned()).unwrap_or_default().iter().find(|w| w.get("app_id").and_then(Value::as_str).is_some_and(|a| a.to_lowercase() == app)).and_then(|w| w.get("id").and_then(Value::as_u64));
            if let Some(id) = id {
                output(c.msg(), &["msg", "action", "focus-window", "--id", &id.to_string()]);
            }
        }
        Compositor::Hyprland => {
            let sel = format!("class:(?i)^{app}$");
            let expr = format!("hl.dsp.focus({{ window = {} }})", lua_quote(&sel));
            hypr_dispatch_wait(&["focuswindow", &sel], &expr);
        }
        Compositor::Sway => {
            output("swaymsg", &[&format!("[app_id=\"(?i)^{app}$\"] focus")]);
        }
        _ => {}
    });
}

/// Float the windows of the workspace with the focus, or put them back in columns.
pub fn toggle_floating(c: Compositor) {
    if c == Compositor::Softcore {
        spawn(c.msg(), &["msg", "action", "toggle-workspace-floating"]);
    }
}

/// Whether the shell can close an app's windows on this compositor.
pub fn can_close(c: Compositor) -> bool {
    matches!(c, Compositor::Niri | Compositor::Softcore | Compositor::Hyprland) || crate::toplevel::can_close()
}

/// Closes every window whose app id (lowercase) is one of `ids`, on a thread.
pub fn close_windows(c: Compositor, ids: Vec<String>) {
    std::thread::spawn(move || {
        let has = |w: &Value, key: &str| w.get(key).and_then(Value::as_str).is_some_and(|a| ids.contains(&a.to_lowercase()));
        match c {
            Compositor::Niri | Compositor::Softcore => {
                for w in json(c.msg(), &["msg", "-j", "windows"]).and_then(|v| v.as_array().cloned()).unwrap_or_default() {
                    if has(&w, "app_id")
                        && let Some(id) = w.get("id").and_then(Value::as_u64)
                    {
                        output(c.msg(), &["msg", "action", "close-window", "--id", &id.to_string()]);
                    }
                }
            }
            Compositor::Hyprland => {
                for w in json("hyprctl", &["-j", "clients"]).and_then(|v| v.as_array().cloned()).unwrap_or_default() {
                    if has(&w, "class")
                        && let Some(at) = w.get("address").and_then(Value::as_str)
                    {
                        let sel = format!("address:{at}");
                        let expr = format!("hl.dsp.window.close({{ window = {} }})", lua_quote(&sel));
                        hypr_dispatch_wait(&["closewindow", &sel], &expr);
                    }
                }
            }
            _ => crate::toplevel::close(&ids),
        }
    });
}

pub fn change_volume(up: bool) {
    #[cfg(target_os = "freebsd")]
    if !has("wpctl") {
        return crate::freebsd::change_volume(up);
    }
    spawn("wpctl", &["set-volume", "-l", "1.5", "@DEFAULT_AUDIO_SINK@", if up { "5%+" } else { "5%-" }]);
}

pub fn toggle_mute() {
    #[cfg(target_os = "freebsd")]
    if !has("wpctl") {
        return crate::freebsd::toggle_mute(false);
    }
    spawn("wpctl", &["set-mute", "@DEFAULT_AUDIO_SINK@", "toggle"]);
}

pub fn set_mute(muted: bool) {
    #[cfg(target_os = "freebsd")]
    if !has("wpctl") {
        return crate::freebsd::set_mute(muted);
    }
    spawn("wpctl", &["set-mute", "@DEFAULT_AUDIO_SINK@", if muted { "1" } else { "0" }]);
}

pub fn toggle_mic() {
    #[cfg(target_os = "freebsd")]
    if !has("wpctl") {
        return crate::freebsd::toggle_mute(true);
    }
    spawn("wpctl", &["set-mute", "@DEFAULT_AUDIO_SOURCE@", "toggle"]);
}

pub fn set_volume(pct: u32) {
    #[cfg(target_os = "freebsd")]
    if !has("wpctl") {
        return crate::freebsd::set_volume(pct);
    }
    spawn("wpctl", &["set-volume", "@DEFAULT_AUDIO_SINK@", &format!("{}%", pct.min(150))]);
}

#[cfg(not(target_os = "freebsd"))]
pub fn set_brightness(pct: u32) {
    // Never quite dark: a black screen can't be turned back up by looking at it.
    spawn("brightnessctl", &["-q", "set", &format!("{}%", pct.clamp(1, 100))]);
}

#[cfg(not(target_os = "freebsd"))]
pub fn change_brightness(up: bool) {
    spawn("brightnessctl", &["-q", "-n2", "set", if up { "5%+" } else { "5%-" }]);
}

pub fn set_wifi(on: bool) {
    spawn("nmcli", &["radio", "wifi", if on { "on" } else { "off" }]);
}

pub fn set_bluetooth(on: bool) {
    spawn("timeout", &["5", "bluetoothctl", "power", if on { "on" } else { "off" }]);
}

/// Text to the clipboard (wl-copy).
pub fn copy(text: &str) {
    use std::io::Write;
    if let Ok(mut c) = std::process::Command::new("wl-copy").stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn() {
        if let Some(mut i) = c.stdin.take() {
            let _ = i.write_all(text.as_bytes());
        }
        std::thread::spawn(move || c.wait());
    }
}

pub fn has(cmd: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(cmd).is_file()))
}

/// Watch the keyboards' Caps Lock and Num Lock lights (/sys/class/leds, readable by anyone, so
/// it works whichever window has the keyboard): `f(caps, on)` when one changes.
pub fn watch_lock_keys(f: impl Fn(bool, bool) + Send + 'static) {
    std::thread::Builder::new()
        .name("rivet-shell lock keys".into())
        .spawn(move || {
            // Each keyboard's light is a file; which keyboards there are is looked up now and then
            // (one may be plugged in), the lights themselves each time.
            let lights = |suffix: &str| -> Vec<std::path::PathBuf> { std::fs::read_dir("/sys/class/leds").into_iter().flatten().flatten().filter(|e| e.file_name().to_string_lossy().ends_with(suffix)).map(|e| e.path().join("brightness")).collect() };
            let read = |files: &[std::path::PathBuf]| -> Option<bool> { (!files.is_empty()).then(|| files.iter().any(|f| std::fs::read_to_string(f).is_ok_and(|t| t.trim() != "0"))) };
            let (mut caps, mut num) = (lights("::capslock"), lights("::numlock"));
            let mut last = (read(&caps), read(&num));
            if last == (None, None) {
                return;
            }
            let mut listed = Instant::now();
            loop {
                std::thread::sleep(Duration::from_millis(250));
                if listed.elapsed() >= Duration::from_secs(5) {
                    listed = Instant::now();
                    (caps, num) = (lights("::capslock"), lights("::numlock"));
                }
                let now = (read(&caps), read(&num));
                if let (Some(a), Some(b)) = (last.0, now.0)
                    && a != b
                {
                    f(true, b);
                }
                if let (Some(a), Some(b)) = (last.1, now.1)
                    && a != b
                {
                    f(false, b);
                }
                last = now;
            }
        })
        .ok();
}

/// Who's logged in: their full name (or login name).
pub fn user_name() -> String {
    let login = std::env::var("USER").unwrap_or_default();
    let full = std::fs::read_to_string("/etc/passwd").ok().and_then(|t| t.lines().find(|l| l.split(':').next() == Some(login.as_str())).and_then(|l| l.split(':').nth(4).map(|g| g.split(',').next().unwrap_or("").trim().to_string())));
    full.filter(|f| !f.is_empty()).unwrap_or(login)
}

/// How long the computer has been up, in seconds.
pub fn uptime() -> u64 {
    if crate::config::NO_SAVE.load(std::sync::atomic::Ordering::Relaxed) {
        return 3 * 3600 + 12 * 60;
    }
    rivet_xdg::system::uptime().unwrap_or(0)
}

// FreeBSD's battery, network and backlight: crate::freebsd.
#[cfg(target_os = "freebsd")]
use crate::freebsd::{brightness, network};
#[cfg(target_os = "freebsd")]
pub use crate::freebsd::{change_brightness, set_brightness};

/// Whether the power menu offers this here. Everything on Linux; on FreeBSD what this person
/// may do (crate::freebsd::offers).
pub fn offers(p: Power, s: &crate::config::Settings) -> bool {
    #[cfg(target_os = "freebsd")]
    return crate::freebsd::offers(p, s);
    #[cfg(not(target_os = "freebsd"))]
    {
        let _ = (p, s);
        true
    }
}

/// Put the computer to sleep.
pub fn suspend() {
    #[cfg(target_os = "freebsd")]
    crate::freebsd::suspend();
    #[cfg(not(target_os = "freebsd"))]
    spawn("systemctl", &["suspend"]);
}

pub fn power(c: Compositor, p: Power) {
    match p {
        Power::Lock => spawn("loginctl", &["lock-session"]),
        Power::Suspend => suspend(),
        #[cfg(target_os = "freebsd")]
        Power::Restart => crate::freebsd::restart(),
        #[cfg(target_os = "freebsd")]
        Power::ShutDown => crate::freebsd::shut_down(),
        #[cfg(not(target_os = "freebsd"))]
        Power::Restart => spawn("systemctl", &["reboot"]),
        #[cfg(not(target_os = "freebsd"))]
        Power::ShutDown => spawn("systemctl", &["poweroff"]),
        Power::LogOut => match c {
            Compositor::Niri | Compositor::Softcore => spawn(c.msg(), &["msg", "action", "quit", "--skip-confirmation"]),
            Compositor::Hyprland => hypr_dispatch(&["exit"], "hl.dsp.exit()"),
            Compositor::Mango => spawn("mmsg", &["dispatch", "quit"]),
            Compositor::Sway => spawn("swaymsg", &["exit"]),
            Compositor::Other => {
                if let Ok(id) = std::env::var("XDG_SESSION_ID") {
                    spawn("loginctl", &["terminate-session", &id]);
                }
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Programs run to read something, counted.
    pub static RUNS: AtomicU64 = AtomicU64::new(0);

    #[test]
    fn the_rivetsoft_desktop_is_softcore() {
        assert_eq!(Compositor::named("Rivetsoft:softcore"), Compositor::Softcore);
        assert_eq!(Compositor::named("Rivetsoft"), Compositor::Softcore);
        assert_eq!(Compositor::named("softcore"), Compositor::Softcore);
        assert_eq!(Compositor::named("niri"), Compositor::Niri);
        assert_eq!(Compositor::named("GNOME"), Compositor::Other);
    }

    #[test]
    fn hyprland_dispatch_follows_the_config_not_the_version() {
        // A Lua config (0.55 and later) answers a harmless eval.
        assert_eq!(hypr_lua_from(Some("ok")), Some(true));
        assert_eq!(hypr_lua_from(Some("ok\n")), Some(true));
        // 0.55 and 0.56 with hyprland.conf refuse it; before 0.55 there is no eval.
        assert_eq!(hypr_lua_from(Some("eval is only supported with the lua config manager")), Some(false));
        assert_eq!(hypr_lua_from(Some("unknown request\n")), Some(false));
        // No answer decides nothing, so it's asked again.
        assert_eq!(hypr_lua_from(None), None);
        assert_eq!(hypr_lua_from(Some("")), None);
        assert_eq!(hypr_dispatch_args(true, &["workspace", "2"], "hl.dsp.focus({ workspace = \"2\" })"), ["dispatch", "hl.dsp.focus({ workspace = \"2\" })"]);
        assert_eq!(hypr_dispatch_args(false, &["workspace", "2"], "hl.dsp.focus({ workspace = \"2\" })"), ["dispatch", "workspace", "2"]);
        assert_eq!(lua_quote("address:0xabc"), "\"address:0xabc\"");
        assert_eq!(lua_quote("a\"b\\c"), "\"a\\\"b\\\\c\"");
    }

    #[test]
    fn events_are_picked() {
        assert!(niri_wants(r#"{"WorkspaceActivated":{"id":3,"focused":true}}"#));
        assert!(niri_wants(r#"{"WindowOpenedOrChanged":{"window":{}}}"#));
        assert!(!niri_wants(r#"{"WindowLayoutsChanged":{"changes":[]}}"#));
        assert!(!niri_wants(r#"{"KeyboardLayoutsChanged":{}}"#));
        assert!(pactl_wants("Event 'change' on sink #53"));
        assert!(pactl_wants("Event 'change' on server #4294967295"));
        // Every program that asks the sound server something is a client coming and going.
        assert!(!pactl_wants("Event 'new' on client #167774"));
        assert!(!pactl_wants("Event 'change' on sink-input #90"));
    }

    #[test]
    fn a_part_told_of_waits_for_news() {
        let p = Part::default();
        let mut read = Instant::now();
        // Nothing telling of it: read every second.
        assert!(!p.due(&mut read));
        read = Instant::now() - TICK;
        assert!(p.due(&mut read));
        // Told of: only on news, or after a long while.
        p.live.store(true, Ordering::Relaxed);
        read = Instant::now() - TICK;
        assert!(!p.due(&mut read));
        p.news.store(true, Ordering::Relaxed);
        assert!(p.due(&mut read) && !p.due(&mut read));
        read = Instant::now() - RESYNC;
        assert!(p.due(&mut read));
    }

    /// Reads this computer for real for a few seconds: `cargo test -- --ignored status_live`.
    /// With the event streams running, a quiet desktop is asked next to nothing.
    #[test]
    #[ignore]
    fn status_live() {
        let live = start(Compositor::detect(), || {});
        std::thread::sleep(Duration::from_secs(3));
        let first = RUNS.swap(0, Ordering::Relaxed);
        std::thread::sleep(Duration::from_secs(6));
        let later = RUNS.load(Ordering::Relaxed);
        let s = live.get();
        eprintln!("programs run: {first} at the start, {later} in the next 6 s; {} workspaces, window {:?}, volume {:?}, media {:?} at {:?}", s.workspaces.len(), s.window, s.volume, s.media.as_ref().map(|m| &m.title), s.media_pos);
        assert!(s.mem.1 > 0);
        assert!(later < 20, "{later} programs in 6 s");
    }

    #[test]
    fn players_with_one_name_go_by_their_tracks() {
        use crate::mpris::Player;
        let p = |bus: &str, name: &str, title: &str| Player { bus: bus.into(), name: name.into(), title: title.into(), ..Default::default() };
        let t = tabs(&[p("a", "mpv", "Low Tide"), p("b", "mpv", "Lighthouse"), p("c", "Spotify", "Song"), p("d", "mpv", "")]);
        let names: Vec<&str> = t.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, ["Low Tide", "Lighthouse", "Spotify"]);
    }

    #[test]
    fn covers_from_files_and_data() {
        assert_eq!(unbase64("aGVsbG8gd29ybGQ=").unwrap(), b"hello world");
        assert_eq!(unbase64("aGk").unwrap(), b"hi");
        assert!(unbase64("a$b").is_none());
        assert_eq!(art_file("file:///tmp/a%20b.png", Arc::new(|| {})), "/tmp/a b.png");
        assert_eq!(art_file("", Arc::new(|| {})), "");
        assert_eq!(art_file("ftp://x/y.png", Arc::new(|| {})), "");
        // A data address is written out at once, and found again by name.
        let url = "data:image/png;base64,aGVsbG8gcml2ZXQ=";
        let f = art_file(url, Arc::new(|| {}));
        assert!(!f.is_empty());
        assert_eq!(std::fs::read(&f).unwrap(), b"hello rivet");
        assert_eq!(art_file(url, Arc::new(|| {})), f);
        let _ = std::fs::remove_file(f);
    }

    #[test]
    fn reads_whats_playing() {
        let (m, pos) = parse_media("Playing\tspotify\tThe Harbor Lights\tLow Tide\tShorelines\tfile:///tmp/a%20b.png\t241000000\t61500000").unwrap();
        assert_eq!((m.title.as_str(), m.artist.as_str(), m.album.as_str(), m.art.as_str(), m.playing), ("Low Tide", "The Harbor Lights", "Shorelines", "/tmp/a b.png", true));
        assert_eq!(pos, (61, 241));
        // An older playerctl line, and a stopped player.
        assert_eq!(parse_media("Paused\tmpv\t\tA film").unwrap().1, (0, 0));
        assert!(parse_media("Stopped\tmpv\tx\ty").is_none());
    }

    #[test]
    fn reads_the_computer() {
        let (used, total) = memory();
        assert!(total > 0 && used <= total);
        let mut m = CpuMeter::default();
        let _ = m.read();
        std::thread::sleep(Duration::from_millis(50));
        assert!((0.0..=100.0).contains(&m.read()));
    }
}
