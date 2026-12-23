//! What's playing, from every MPRIS player on the session bus: the players there are, which one
//! the shell shows, and where each is in its track. A thread listens for the players' signals
//! (a property changed, a jump, a player coming or going) and asks only the player that spoke,
//! so nothing is polled while nothing changes. Between readings, the position is counted from
//! the last one at the player's rate (`Clock`), which is how the progress moves smoothly.
//!
//! Without a session bus the shell falls back to playerctl, where it's installed (`sys`).

use rivet_i18n::t;
use std::collections::HashMap;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use zbus::blocking::Connection;
use zbus::message::Type as MsgType;
use zbus::zvariant::{OwnedValue, Value};

const PREFIX: &str = "org.mpris.MediaPlayer2.";
const PATH: &str = "/org/mpris/MediaPlayer2";
const ROOT: &str = "org.mpris.MediaPlayer2";
const PLAYER: &str = "org.mpris.MediaPlayer2.Player";
const PROPS: &str = "org.freedesktop.DBus.Properties";
/// How long the item keeps showing a player that stopped or left, in case it comes straight
/// back (a browser between videos, a player between tracks).
pub const LINGER: Duration = Duration::from_millis(1500);
/// How often the shown player's position is asked again while it plays, in case a jump went
/// untold.
const RESYNC: Duration = Duration::from_secs(10);
/// Signals that come in a burst are read once, this long after the first.
const SETTLE: Duration = Duration::from_millis(40);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Repeat {
    #[default]
    Off,
    Track,
    All,
}

impl Repeat {
    fn parse(v: &str) -> Option<Repeat> {
        Some(match v {
            "None" => Repeat::Off,
            "Track" => Repeat::Track,
            "Playlist" => Repeat::All,
            _ => return None,
        })
    }
    fn name(self) -> &'static str {
        match self {
            Repeat::Off => "None",
            Repeat::Track => "Track",
            Repeat::All => "Playlist",
        }
    }
    /// What a click on the repeat button turns it to.
    pub fn next(self) -> Repeat {
        match self {
            Repeat::Off => Repeat::All,
            Repeat::All => Repeat::Track,
            Repeat::Track => Repeat::Off,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Repeat::Off => t!("mpris-repeat-off"),
            Repeat::All => t!("mpris-repeat-all"),
            Repeat::Track => t!("mpris-repeat-this-track"),
        }
    }
}

/// Where a player is in its track: `at` seconds when it was read (`since`), moving at `rate`
/// while it plays. Counted forward when drawn, so it needs no reading between.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Clock {
    pub at: f64,
    /// How long the track is, in seconds (0: the player doesn't say).
    pub len: f64,
    pub rate: f64,
    /// When `at` was read, while it plays (None: it stands still).
    pub since: Option<Instant>,
}

impl Clock {
    pub fn at(&self, now: Instant) -> f64 {
        let ran = self.since.map_or(0.0, |s| now.saturating_duration_since(s).as_secs_f64() * self.rate);
        let t = (self.at + ran).max(0.0);
        if self.len > 0.0 { t.min(self.len) } else { t }
    }
    /// How far through, 0 to 1 (0 when the length isn't known).
    pub fn part(&self, now: Instant) -> f32 {
        if self.len > 0.0 { (self.at(now) / self.len).clamp(0.0, 1.0) as f32 } else { 0.0 }
    }
    fn set(&mut self, at_us: i64, playing: bool, rate: f64, now: Instant) {
        self.at = at_us.max(0) as f64 / 1e6;
        self.rate = if rate.is_finite() && rate > 0.0 { rate } else { 1.0 };
        self.since = playing.then_some(now);
    }
}

/// One player on the bus.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Player {
    /// Its well-known name (org.mpris.MediaPlayer2.…) and the connection behind it.
    pub bus: String,
    pub unique: String,
    /// What it calls itself (Identity), and its desktop entry without .desktop.
    pub name: String,
    pub app: String,
    pub playing: bool,
    pub stopped: bool,
    pub title: String,
    pub artist: String,
    pub album: String,
    /// The cover as the player gave it (file://, http(s)://).
    pub art_url: String,
    /// The track's own address (a browser's: the page).
    pub url: String,
    pub track: String,
    pub clock: Clock,
    pub can_prev: bool,
    pub can_next: bool,
    pub can_play: bool,
    pub can_pause: bool,
    pub can_seek: bool,
    pub can_raise: bool,
    pub shuffle: Option<bool>,
    pub repeat: Option<Repeat>,
    /// 0 to 1 (None: the player has no volume of its own).
    pub volume: Option<f64>,
    /// When it last began to play, as an order (higher is later; 0: not since it appeared).
    pub started: u64,
}

impl Player {
    /// It has something to show: not stopped, and a title or an artist.
    pub fn has_track(&self) -> bool {
        !self.stopped && !(self.title.is_empty() && self.artist.is_empty())
    }
    pub fn is_browser(&self) -> bool {
        const BROWSERS: [&str; 15] = ["firefox", "chromium", "chrome", "brave", "vivaldi", "librewolf", "zen", "edge", "opera", "epiphany", "falkon", "qutebrowser", "floorp", "waterfox", "ladybird"];
        let me = format!("{} {}", self.bus.to_lowercase(), self.app.to_lowercase());
        BROWSERS.iter().any(|b| me.contains(b))
    }
    /// A browser tab's site, as its address names it (empty for other players).
    pub fn site(&self) -> String {
        if self.is_browser() { site(&self.url) } else { String::new() }
    }
    /// A short name for the player: a browser tab by its site.
    pub fn label(&self) -> String {
        let s = self.site();
        if !s.is_empty() {
            return s;
        }
        if !self.name.is_empty() {
            return self.name.clone();
        }
        self.bus.strip_prefix(PREFIX).unwrap_or(&self.bus).split('.').next().unwrap_or_default().to_string()
    }
}

/// A web address's site: its host without www. (empty for anything that isn't a web page).
pub fn site(url: &str) -> String {
    let Some(rest) = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://")) else { return String::new() };
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host = host.rsplit_once('@').map_or(host, |h| h.1);
    let host = host.split(':').next().unwrap_or_default();
    host.strip_prefix("www.").or_else(|| host.strip_prefix("m.")).unwrap_or(host).to_lowercase()
}

/// Which player to show: the one picked by hand while no other has started playing since;
/// else the one that began playing last; else (none playing) the one paused last.
pub fn choose(players: &[Player], pin: Option<&(String, u64)>) -> Option<usize> {
    if let Some((bus, at)) = pin
        && let Some(i) = players.iter().position(|p| &p.bus == bus && p.has_track())
        && !players.iter().any(|p| p.playing && p.started > *at && &p.bus != bus)
    {
        return Some(i);
    }
    players.iter().enumerate().filter(|(_, p)| p.has_track()).max_by_key(|(i, p)| (p.playing, p.started, std::cmp::Reverse(*i))).map(|(i, _)| i)
}

/// The player last shown, kept for `LINGER` once nothing is there to show.
#[derive(Default)]
pub struct Held {
    last: Option<Player>,
    lost: Option<Instant>,
}

impl Held {
    /// What to show now, given what `choose` picked; and when to look again if it's lingering.
    pub fn settle(&mut self, picked: Option<&Player>, now: Instant) -> (Option<Player>, Option<Instant>) {
        if let Some(p) = picked {
            self.last = Some(p.clone());
            self.lost = None;
            return (Some(p.clone()), None);
        }
        let Some(last) = &self.last else { return (None, None) };
        let lost = *self.lost.get_or_insert(now);
        if now.saturating_duration_since(lost) < LINGER {
            (Some(last.clone()), Some(lost + LINGER))
        } else {
            self.last = None;
            self.lost = None;
            (None, None)
        }
    }
}

/// What the shell asks a player to do.
#[derive(Clone, Debug, PartialEq)]
pub enum Cmd {
    PlayPause,
    Play,
    Pause,
    Stop,
    Next,
    Previous,
    /// Go to this many seconds in.
    SetPosition(f64),
    /// Jump this many seconds (back when below 0).
    SeekBy(f64),
    Shuffle(bool),
    Repeat(Repeat),
    /// 0 to 1.
    Volume(f64),
    VolumeBy(f64),
    Raise,
    /// Show this player (its bus name) from now on.
    Pick(String),
}

impl Cmd {
    /// `rivet-shell msg media …`'s words.
    pub fn parse(v: &str) -> Option<Cmd> {
        Some(match v {
            "play-pause" => Cmd::PlayPause,
            "play" => Cmd::Play,
            "pause" => Cmd::Pause,
            "stop" => Cmd::Stop,
            "next" => Cmd::Next,
            "previous" => Cmd::Previous,
            "raise" => Cmd::Raise,
            _ => return None,
        })
    }
    /// The same through playerctl, where there's no bus.
    pub fn playerctl(&self) -> Option<Vec<String>> {
        let w = |s: &[&str]| Some(s.iter().map(|x| x.to_string()).collect());
        match self {
            Cmd::PlayPause => w(&["play-pause"]),
            Cmd::Play => w(&["play"]),
            Cmd::Pause => w(&["pause"]),
            Cmd::Stop => w(&["stop"]),
            Cmd::Next => w(&["next"]),
            Cmd::Previous => w(&["previous"]),
            Cmd::SetPosition(s) => Some(vec!["position".into(), format!("{:.2}", s.max(0.0))]),
            Cmd::SeekBy(d) => Some(vec!["position".into(), format!("{:.2}{}", d.abs(), if *d < 0.0 { "-" } else { "+" })]),
            Cmd::Shuffle(on) => Some(vec!["shuffle".into(), if *on { "On" } else { "Off" }.into()]),
            Cmd::Repeat(r) => Some(vec!["loop".into(), r.name().into()]),
            Cmd::Volume(v) => Some(vec!["volume".into(), format!("{:.2}", v.clamp(0.0, 1.0))]),
            Cmd::VolumeBy(d) => Some(vec!["volume".into(), format!("{:.2}{}", d.abs(), if *d < 0.0 { "-" } else { "+" })]),
            Cmd::Raise | Cmd::Pick(_) => None,
        }
    }
}

/// What the shell reads: the player shown, and every player there is (for the switcher).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shown {
    pub player: Option<Player>,
    pub players: Vec<Player>,
}

enum Ev {
    /// A name came, went or changed hands: name, old owner, new owner.
    Owner(String, String, String),
    /// A player's properties changed (its connection).
    Changed(String),
    /// A player jumped: its connection, and where to (microseconds).
    Seeked(String, i64),
    Do(Cmd),
    /// A cover finished downloading.
    Art,
}

#[derive(Clone)]
pub struct Mpris {
    shown: Arc<Mutex<Shown>>,
    tx: Sender<Ev>,
}

impl Mpris {
    /// Listen on the session bus; None when there's no bus to listen on.
    pub fn start(changed: impl Fn() + Send + 'static) -> Option<Mpris> {
        let conn = zbus::blocking::connection::Builder::session().and_then(|b| b.method_timeout(Duration::from_secs(2)).build()).map_err(|e| eprintln!("rivet-shell: media: no session bus ({e})")).ok()?;
        let (tx, rx) = channel();
        let m = Mpris { shown: Arc::default(), tx: tx.clone() };
        listen(&conn, tx.clone()).map_err(|e| eprintln!("rivet-shell: media: {e}")).ok()?;
        let shown = m.shown.clone();
        std::thread::Builder::new().name("rivet-shell media".into()).spawn(move || run(conn, tx, rx, shown, changed)).ok()?;
        Some(m)
    }
    pub fn get(&self) -> Shown {
        self.shown.lock().map(|s| s.clone()).unwrap_or_default()
    }
    pub fn run(&self, cmd: Cmd) {
        let _ = self.tx.send(Ev::Do(cmd));
    }
}

fn match_rule(iface: &'static str, member: &'static str, sender: Option<&'static str>) -> Result<zbus::MatchRule<'static>, String> {
    let mut b = zbus::MatchRule::builder().msg_type(MsgType::Signal);
    if let Some(s) = sender {
        b = b.sender(s).map_err(|e| e.to_string())?;
    }
    Ok(b.interface(iface).and_then(|b| b.member(member)).map_err(|e| e.to_string())?.build())
}

/// What a signal means to the shell, if anything.
type Signal = fn(&zbus::Message) -> Option<Ev>;

/// The signals that say a player changed, each on a thread of its own.
fn listen(conn: &Connection, tx: Sender<Ev>) -> Result<(), String> {
    let rules: [(zbus::MatchRule<'static>, Signal); 3] = [
        (match_rule("org.freedesktop.DBus", "NameOwnerChanged", Some("org.freedesktop.DBus"))?, |m| {
            let (name, old, new): (String, String, String) = m.body().deserialize().ok()?;
            (name.starts_with(PREFIX) || (name.starts_with(':') && new.is_empty())).then_some(Ev::Owner(name, old, new))
        }),
        (match_rule(PROPS, "PropertiesChanged", None)?, |m| {
            let (iface, _, _): (String, HashMap<String, OwnedValue>, Vec<String>) = m.body().deserialize().ok()?;
            (m.header().path().is_some_and(|p| p.as_str() == PATH) && (iface == PLAYER || iface == ROOT)).then(|| Ev::Changed(m.header().sender().map(|s| s.to_string()).unwrap_or_default()))
        }),
        (match_rule(PLAYER, "Seeked", None)?, |m| {
            let at: i64 = m.body().deserialize().ok()?;
            Some(Ev::Seeked(m.header().sender()?.to_string(), at))
        }),
    ];
    for (rule, f) in rules {
        let it = zbus::blocking::MessageIterator::for_match_rule(rule, conn, Some(256)).map_err(|e| e.to_string())?;
        let tx = tx.clone();
        std::thread::Builder::new()
            .name("rivet-shell media signals".into())
            .spawn(move || {
                for m in it.flatten() {
                    if let Some(ev) = f(&m)
                        && tx.send(ev).is_err()
                    {
                        break;
                    }
                }
            })
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn run(conn: Connection, tx: Sender<Ev>, rx: Receiver<Ev>, shown: Arc<Mutex<Shown>>, changed: impl Fn()) {
    let mut players: Vec<Player> = Vec::new();
    let mut order = 0u64;
    let mut pin: Option<(String, u64)> = None;
    let mut held = Held::default();
    let mut dirty: Vec<String> = Vec::new();
    let mut synced = Instant::now();
    let art_tx = Mutex::new(tx);
    let art_done = move || {
        if let Ok(t) = art_tx.lock() {
            let _ = t.send(Ev::Art);
        }
    };
    let art_done: Arc<dyn Fn() + Send + Sync> = Arc::new(art_done);
    if let Ok(names) = zbus::blocking::fdo::DBusProxy::new(&conn).and_then(|d| Ok(d.list_names()?)) {
        for n in names.iter().map(|n| n.to_string()).filter(|n: &String| n.starts_with(PREFIX)) {
            if let Some(p) = read_player(&conn, &n, &mut order) {
                players.push(p);
            }
        }
    }
    let (mut stale, mut wake_at) = (true, None::<Instant>);
    loop {
        let now = Instant::now();
        let publish = |players: &mut Vec<Player>, held: &mut Held, pin: &Option<(String, u64)>| -> Option<Instant> {
            let pick = choose(players, pin.as_ref()).map(|i| &players[i]);
            let (player, again) = held.settle(pick, Instant::now());
            let player = player.map(|mut p| {
                p.art_url = crate::sys::art_file(&p.art_url, art_done.clone());
                p
            });
            let next = Shown { player, players: players.clone() };
            let differs = shown.lock().map(|mut s| {
                let d = *s != next;
                *s = next;
                d
            });
            if differs.unwrap_or(false) {
                changed();
            }
            again
        };
        if stale || wake_at.is_some_and(|w| now >= w) {
            wake_at = publish(&mut players, &mut held, &pin);
            stale = false;
        }
        // While the shown player plays, its position is asked again now and then.
        let playing = shown.lock().ok().and_then(|s| s.player.as_ref().filter(|p| p.playing).map(|p| p.bus.clone()));
        let mut wait = if dirty.is_empty() { Duration::from_secs(60) } else { SETTLE };
        if playing.is_some() {
            wait = wait.min(RESYNC.saturating_sub(synced.elapsed()));
        }
        if let Some(w) = wake_at {
            wait = wait.min(w.saturating_duration_since(now));
        }
        let ev = match rx.recv_timeout(wait.max(Duration::from_millis(5))) {
            Ok(ev) => Some(ev),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => return,
        };
        let mut touched = false;
        match ev {
            None => {
                if !dirty.is_empty() {
                    for unique in std::mem::take(&mut dirty) {
                        for p in players.iter_mut().filter(|p| p.unique == unique) {
                            let was = p.playing;
                            if let Some(props) = get_all(&conn, &p.bus, PLAYER) {
                                apply(p, &props, Instant::now());
                                if p.playing && !was {
                                    order += 1;
                                    p.started = order;
                                }
                            }
                        }
                    }
                    touched = true;
                } else if let Some(bus) = playing.filter(|_| synced.elapsed() >= RESYNC) {
                    synced = Instant::now();
                    if let Some(p) = players.iter_mut().find(|p| p.bus == bus)
                        && let Some(at) = get(&conn, &bus, PLAYER, "Position").and_then(|v| num(&v))
                    {
                        let (playing, rate) = (p.playing, p.clock.rate);
                        p.clock.set(at as i64, playing, rate, Instant::now());
                        touched = true;
                    }
                }
            }
            Some(Ev::Owner(name, old, new)) => {
                if name.starts_with(PREFIX) {
                    players.retain(|p| p.bus != name);
                    if !new.is_empty()
                        && let Some(p) = read_player(&conn, &name, &mut order)
                    {
                        players.push(p);
                    }
                } else if new.is_empty() {
                    players.retain(|p| p.unique != name && p.unique != old);
                }
                touched = true;
            }
            Some(Ev::Changed(unique)) => {
                if !dirty.contains(&unique) {
                    dirty.push(unique);
                }
            }
            Some(Ev::Seeked(unique, at)) => {
                for p in players.iter_mut().filter(|p| p.unique == unique) {
                    let (playing, rate) = (p.playing, p.clock.rate);
                    p.clock.set(at, playing, rate, Instant::now());
                }
                touched = true;
            }
            Some(Ev::Art) => touched = true,
            Some(Ev::Do(Cmd::Pick(bus))) => {
                pin = Some((bus, order));
                touched = true;
            }
            Some(Ev::Do(cmd)) => {
                let target = shown.lock().ok().and_then(|s| s.player.clone());
                if let Some(p) = target.and_then(|t| players.iter().find(|p| p.bus == t.bus).cloned()) {
                    command(&conn, &p, &cmd);
                    // Read back soon, for players that don't say.
                    if !dirty.contains(&p.unique) {
                        dirty.push(p.unique.clone());
                    }
                }
            }
        }
        stale |= touched;
    }
}

fn get_all(conn: &Connection, bus: &str, iface: &str) -> Option<HashMap<String, OwnedValue>> {
    let m = conn.call_method(Some(bus), PATH, Some(PROPS), "GetAll", &(iface,)).ok()?;
    m.body().deserialize::<HashMap<String, OwnedValue>>().ok()
}

fn get(conn: &Connection, bus: &str, iface: &str, prop: &str) -> Option<OwnedValue> {
    let m = conn.call_method(Some(bus), PATH, Some(PROPS), "Get", &(iface, prop)).ok()?;
    m.body().deserialize::<OwnedValue>().ok()
}

fn read_player(conn: &Connection, bus: &str, order: &mut u64) -> Option<Player> {
    let unique = zbus::blocking::fdo::DBusProxy::new(conn).ok()?.get_name_owner(zbus::names::BusName::try_from(bus).ok()?).ok()?.to_string();
    let mut p = Player { bus: bus.to_string(), unique, ..Default::default() };
    if let Some(root) = get_all(conn, bus, ROOT) {
        apply_root(&mut p, &root);
    }
    let props = get_all(conn, bus, PLAYER)?;
    apply(&mut p, &props, Instant::now());
    if p.playing {
        *order += 1;
        p.started = *order;
    }
    Some(p)
}

/// The player's own details: its name, its desktop entry, whether it can come to the front.
fn apply_root(p: &mut Player, props: &HashMap<String, OwnedValue>) {
    let s = |k: &str| props.get(k).and_then(|v| text(v)).unwrap_or_default();
    p.name = s("Identity");
    p.app = s("DesktopEntry").trim_end_matches(".desktop").to_string();
    p.can_raise = props.get("CanRaise").and_then(|v| flag(v)).unwrap_or(false);
}

/// The Player interface's properties (all of them, or the ones that changed).
pub fn apply(p: &mut Player, props: &HashMap<String, OwnedValue>, now: Instant) {
    let b = |k: &str| props.get(k).and_then(|v| flag(v));
    if let Some(st) = props.get("PlaybackStatus").and_then(|v| text(v)) {
        p.playing = st == "Playing";
        p.stopped = st == "Stopped";
    }
    if let Some(md) = props.get("Metadata") {
        let md = dict(md);
        let get = |k: &str| md.iter().find(|(key, _)| key == k).map(|(_, v)| *v);
        let one = |k: &str| get(k).map(texts).map(|t| t.join(", ")).unwrap_or_default().trim().to_string();
        p.title = one("xesam:title");
        p.artist = one("xesam:artist");
        p.album = one("xesam:album");
        p.art_url = one("mpris:artUrl");
        p.url = one("xesam:url");
        p.track = get("mpris:trackid").and_then(text).unwrap_or_default();
        p.clock.len = get("mpris:length").and_then(num).map_or(0.0, |l| l.max(0.0) / 1e6);
        // A file with no title: its name, as players show it.
        if p.title.is_empty() && p.artist.is_empty() && p.url.starts_with("file://") {
            p.title = crate::sys::percent_decode(p.url.rsplit('/').next().unwrap_or_default());
        }
    }
    let can = |k: &str, was: bool| b(k).unwrap_or(was);
    p.can_prev = can("CanGoPrevious", p.can_prev);
    p.can_next = can("CanGoNext", p.can_next);
    p.can_play = can("CanPlay", p.can_play);
    p.can_pause = can("CanPause", p.can_pause);
    p.can_seek = can("CanSeek", p.can_seek);
    if let Some(on) = b("Shuffle") {
        p.shuffle = Some(on);
    }
    if let Some(r) = props.get("LoopStatus").and_then(|v| text(v)).and_then(|t| Repeat::parse(&t)) {
        p.repeat = Some(r);
    }
    if let Some(v) = props.get("Volume").and_then(|v| num(v)) {
        p.volume = Some(v.clamp(0.0, 1.0));
    }
    let rate = props.get("Rate").and_then(|v| num(v)).unwrap_or(p.clock.rate);
    match props.get("Position").and_then(|v| num(v)) {
        Some(at) => p.clock.set(at as i64, p.playing, rate, now),
        // No position this time: keep counting from the last, at the new pace.
        None => {
            let at = (p.clock.at(now) * 1e6) as i64;
            p.clock.set(at, p.playing, rate, now);
        }
    }
}

fn command(conn: &Connection, p: &Player, cmd: &Cmd) {
    let call = |method: &str| {
        let _ = conn.call_method(Some(p.bus.as_str()), PATH, Some(PLAYER), method, &());
    };
    let set = |prop: &str, v: Value| {
        let _ = conn.call_method(Some(p.bus.as_str()), PATH, Some(PROPS), "Set", &(PLAYER, prop, v));
    };
    match cmd {
        Cmd::PlayPause => call("PlayPause"),
        Cmd::Play => call("Play"),
        Cmd::Pause => call("Pause"),
        Cmd::Stop => call("Stop"),
        Cmd::Next => call("Next"),
        Cmd::Previous => call("Previous"),
        Cmd::SetPosition(secs) => {
            let to = (secs.max(0.0) * 1e6) as i64;
            let path = zbus::zvariant::ObjectPath::try_from(p.track.as_str());
            match path {
                Ok(track) if !p.track.is_empty() => {
                    let _ = conn.call_method(Some(p.bus.as_str()), PATH, Some(PLAYER), "SetPosition", &(track, to));
                }
                _ => {
                    let by = to - (p.clock.at(Instant::now()) * 1e6) as i64;
                    let _ = conn.call_method(Some(p.bus.as_str()), PATH, Some(PLAYER), "Seek", &(by,));
                }
            }
        }
        Cmd::SeekBy(d) => {
            let _ = conn.call_method(Some(p.bus.as_str()), PATH, Some(PLAYER), "Seek", &((d * 1e6) as i64,));
        }
        Cmd::Shuffle(on) => set("Shuffle", Value::from(*on)),
        Cmd::Repeat(r) => set("LoopStatus", Value::from(r.name())),
        Cmd::Volume(v) => set("Volume", Value::from(v.clamp(0.0, 1.0))),
        Cmd::VolumeBy(d) => set("Volume", Value::from((p.volume.unwrap_or(1.0) + d).clamp(0.0, 1.0))),
        Cmd::Raise => {
            let _ = conn.call_method(Some(p.bus.as_str()), PATH, Some(ROOT), "Raise", &());
        }
        Cmd::Pick(_) => {}
    }
}

pub(crate) fn text(v: &Value) -> Option<String> {
    match v {
        Value::Str(s) => Some(s.to_string()),
        Value::ObjectPath(p) => Some(p.to_string()),
        Value::Value(b) => text(b),
        _ => None,
    }
}

fn texts(v: &Value) -> Vec<String> {
    match v {
        Value::Array(a) => a.iter().filter_map(text).collect(),
        Value::Value(b) => texts(b),
        _ => text(v).into_iter().collect(),
    }
}

pub(crate) fn flag(v: &Value) -> Option<bool> {
    match v {
        Value::Bool(b) => Some(*b),
        Value::Value(b) => flag(b),
        _ => None,
    }
}

/// A number of any width (players send lengths as signed or unsigned, 32 or 64 bits).
pub(crate) fn num(v: &Value) -> Option<f64> {
    Some(match v {
        Value::I64(n) => *n as f64,
        Value::U64(n) => *n as f64,
        Value::I32(n) => *n as f64,
        Value::U32(n) => *n as f64,
        Value::I16(n) => *n as f64,
        Value::U16(n) => *n as f64,
        Value::U8(n) => *n as f64,
        Value::F64(n) => *n,
        Value::Value(b) => return num(b),
        _ => return None,
    })
}

fn dict<'a>(v: &'a Value<'a>) -> Vec<(String, &'a Value<'a>)> {
    match v {
        Value::Dict(d) => d.iter().filter_map(|(k, v)| Some((text(k)?, v))).collect(),
        Value::Value(b) => dict(b),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn player(bus: &str, playing: bool, started: u64) -> Player {
        Player { bus: bus.into(), title: format!("{bus} song"), playing, started, ..Default::default() }
    }

    #[test]
    fn the_last_to_start_playing_is_shown() {
        let ps = vec![player("a", true, 1), player("b", true, 3), player("c", false, 5)];
        assert_eq!(choose(&ps, None), Some(1));
        // None playing: the last one paused.
        let ps = vec![player("a", false, 1), player("b", false, 4), player("c", false, 2)];
        assert_eq!(choose(&ps, None), Some(1));
        // A player with nothing loaded, or stopped, is never shown.
        let mut empty = player("d", true, 9);
        empty.title.clear();
        let mut stopped = player("e", false, 10);
        stopped.stopped = true;
        assert_eq!(choose(&[empty, stopped], None), None);
        // Equal: the first found.
        assert_eq!(choose(&[player("a", false, 0), player("b", false, 0)], None), Some(0));
    }

    #[test]
    fn a_pick_holds_until_another_starts() {
        let mut ps = vec![player("a", true, 2), player("b", false, 1)];
        let pin = ("b".to_string(), 2);
        assert_eq!(choose(&ps, Some(&pin)), Some(1));
        // a pauses and plays again: started 3, after the pick.
        ps[0].started = 3;
        assert_eq!(choose(&ps, Some(&pin)), Some(0));
        // The picked player left: the usual choice.
        assert_eq!(choose(&ps[..1], Some(&("gone".to_string(), 9))), Some(0));
    }

    #[test]
    fn the_clock_counts_between_readings() {
        let t0 = Instant::now();
        let mut c = Clock { len: 200.0, ..Default::default() };
        c.set(10_000_000, true, 1.0, t0);
        assert!((c.at(t0 + Duration::from_millis(2500)) - 12.5).abs() < 1e-6);
        // At twice the speed.
        c.set(10_000_000, true, 2.0, t0);
        assert!((c.at(t0 + Duration::from_secs(3)) - 16.0).abs() < 1e-6);
        // Paused: it stands.
        c.set(10_000_000, false, 1.0, t0);
        assert_eq!(c.at(t0 + Duration::from_secs(60)), 10.0);
        // Never past the end, never before the start.
        c.set(199_000_000, true, 1.0, t0);
        assert_eq!(c.at(t0 + Duration::from_secs(30)), 200.0);
        assert!((c.part(t0 + Duration::from_secs(30)) - 1.0).abs() < 1e-6);
        c.set(-5, true, 0.0, t0);
        assert_eq!(c.at(t0), 0.0);
        assert_eq!(Clock::default().part(t0), 0.0);
    }

    #[test]
    fn a_player_that_leaves_lingers_briefly() {
        let t0 = Instant::now();
        let mut h = Held::default();
        let a = player("a", true, 1);
        assert_eq!(h.settle(Some(&a), t0).0.map(|p| p.bus), Some("a".into()));
        // Gone: still shown, and asked again when the linger ends.
        let (p, again) = h.settle(None, t0 + Duration::from_millis(100));
        assert_eq!(p.map(|p| p.bus), Some("a".into()));
        assert_eq!(again, Some(t0 + Duration::from_millis(100) + LINGER));
        assert!(h.settle(None, t0 + Duration::from_millis(900)).0.is_some());
        assert!(h.settle(None, t0 + Duration::from_millis(100) + LINGER).0.is_none());
        assert!(h.settle(None, t0 + Duration::from_secs(9)).0.is_none());
    }

    #[test]
    fn properties_are_read_whatever_their_types() {
        let t0 = Instant::now();
        let mut md: HashMap<&str, Value> = HashMap::new();
        md.insert("xesam:title", Value::from("Low Tide"));
        md.insert("xesam:artist", Value::from(vec!["The Harbor Lights", "Guest"]));
        md.insert("xesam:album", Value::from("Shorelines"));
        md.insert("mpris:artUrl", Value::from("file:///tmp/a%20b.png"));
        // Some players send the length unsigned.
        md.insert("mpris:length", Value::from(241_000_000u64));
        md.insert("mpris:trackid", Value::from(zbus::zvariant::ObjectPath::try_from("/org/mpris/track/1").unwrap()));
        let mut props: HashMap<String, OwnedValue> = HashMap::new();
        let mut put = |k: &str, v: Value| {
            props.insert(k.into(), OwnedValue::try_from(v).unwrap());
        };
        put("PlaybackStatus", Value::from("Playing"));
        put("Metadata", Value::from(md));
        put("Position", Value::from(61_500_000i64));
        put("CanGoNext", Value::from(true));
        put("LoopStatus", Value::from("Playlist"));
        put("Shuffle", Value::from(false));
        put("Volume", Value::from(0.4f64));
        let mut p = Player::default();
        apply(&mut p, &props, t0);
        assert!(p.playing && !p.stopped && p.can_next && !p.can_prev);
        assert_eq!((p.title.as_str(), p.artist.as_str(), p.album.as_str()), ("Low Tide", "The Harbor Lights, Guest", "Shorelines"));
        assert_eq!(p.track, "/org/mpris/track/1");
        assert_eq!((p.clock.at, p.clock.len), (61.5, 241.0));
        assert_eq!((p.repeat, p.shuffle, p.volume), (Some(Repeat::All), Some(false), Some(0.4)));
        // A change with no position keeps the count going, now paused.
        let mut paused: HashMap<String, OwnedValue> = HashMap::new();
        paused.insert("PlaybackStatus".into(), OwnedValue::try_from(Value::from("Paused")).unwrap());
        apply(&mut p, &paused, t0 + Duration::from_secs(2));
        assert!(!p.playing);
        assert!((p.clock.at - 63.5).abs() < 1e-3 && p.clock.since.is_none());
        assert_eq!(p.title, "Low Tide");
    }

    #[test]
    fn browser_tabs_go_by_their_site() {
        let mut p = Player { bus: "org.mpris.MediaPlayer2.firefox.instance_1_42".into(), name: "Firefox".into(), url: "https://www.youtube.com/watch?v=x".into(), ..Default::default() };
        assert_eq!(p.label(), "youtube.com");
        p.url = "https://music.youtube.com:443/x".into();
        assert_eq!(p.site(), "music.youtube.com");
        let s = Player { bus: "org.mpris.MediaPlayer2.spotify".into(), name: "Spotify".into(), url: "https://open.spotify.com/track/1".into(), ..Default::default() };
        assert_eq!((s.site().as_str(), s.label().as_str()), ("", "Spotify"));
        let mpv = Player { bus: "org.mpris.MediaPlayer2.mpv".into(), ..Default::default() };
        assert_eq!(mpv.label(), "mpv");
        assert_eq!(site("file:///home/a.mp3"), "");
    }

    #[test]
    fn commands_have_playerctl_words() {
        assert_eq!(Cmd::parse("play-pause"), Some(Cmd::PlayPause));
        assert_eq!(Cmd::parse("dance"), None);
        assert_eq!(Cmd::SeekBy(-5.0).playerctl().unwrap(), vec!["position", "5.00-"]);
        assert_eq!(Cmd::Repeat(Repeat::Track).playerctl().unwrap(), vec!["loop", "Track"]);
        assert!(Cmd::Raise.playerctl().is_none());
        assert_eq!(Repeat::Off.next().next().next(), Repeat::Off);
    }
}
