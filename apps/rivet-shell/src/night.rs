//! Night light: warmer colors on every display that takes a gamma ramp (wlr-gamma-control),
//! by hand, between two times, or from sunset to sunrise at the person's place. One program
//! holds a display's ramp at a time, so while another night light program runs, or (on
//! Softcore, which says who holds each ramp) another program holds one, every screen is left
//! to it and the shell asks again once it's gone. A display that refuses for another reason
//! (one showing HDR) is asked again now and then. The ramps are given back before the computer
//! sleeps and taken again as it wakes; the compositor takes them off when the shell quits.

use std::io::Write;
use std::os::fd::{AsFd, FromRawFd};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_output::WlOutput, wl_registry};
use wayland_client::{Connection, Dispatch, QueueHandle};
use wayland_protocols_wlr::gamma_control::v1::client::zwlr_gamma_control_manager_v1::ZwlrGammaControlManagerV1;
use wayland_protocols_wlr::gamma_control::v1::client::zwlr_gamma_control_v1::{self, ZwlrGammaControlV1};

use crate::config::Settings;
use crate::wl::Shell;

/// The color of an untouched screen, in kelvin.
const DAY: u32 = 6500;
/// How long the warmth takes to come and go at a set time.
const FADE_MIN: f32 = 30.0;
/// How soon a display that refused is asked again.
const RETRY: Duration = Duration::from_secs(30);
/// How often the running programs are looked through for another night light.
const LOOK: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Schedule {
    /// Only the toggle in quick settings.
    Manual,
    /// From sunset to sunrise at the person's place.
    Sun,
    /// Between two times of day.
    Times,
}

impl Schedule {
    pub fn name(self) -> &'static str {
        match self {
            Schedule::Manual => "manual",
            Schedule::Sun => "sunset",
            Schedule::Times => "times",
        }
    }

    pub fn parse(v: &str) -> Schedule {
        match v {
            "sunset" => Schedule::Sun,
            "times" => Schedule::Times,
            _ => Schedule::Manual,
        }
    }
}

/// How far the sun stands above the horizon, in degrees, at a place and a time (seconds since
/// 1970). Good to a fraction of a degree, which is a minute or two of sunset.
fn sun_height(lat: f64, lon: f64, unix: f64) -> f64 {
    let days = unix / 86_400.0 + 2_440_587.5 - 2_451_545.0;
    let anomaly = (357.529 + 0.985_600_28 * days).to_radians();
    let mean = 280.459 + 0.985_647_36 * days;
    let ecliptic = (mean + 1.915 * anomaly.sin() + 0.020 * (2.0 * anomaly).sin()).to_radians();
    let tilt = (23.439 - 0.000_000_36 * days).to_radians();
    let ascension = (tilt.cos() * ecliptic.sin()).atan2(ecliptic.cos());
    let declination = (tilt.sin() * ecliptic.sin()).asin();
    let sidereal = ((18.697_374_558 + 24.065_709_824_419_08 * days) * 15.0 + lon).to_radians();
    let hour = sidereal - ascension;
    let lat = lat.to_radians();
    (lat.sin() * declination.sin() + lat.cos() * declination.cos() * hour.cos()).asin().to_degrees()
}

/// How warm the schedule wants the screen now, from 0 (untouched) to 1. `minute` is the time
/// of day here, `unix` the moment.
pub fn scheduled(s: &Settings, minute: f32, unix: f64) -> f32 {
    match s.night_schedule {
        Schedule::Manual => f32::from(u8::from(s.night_on)),
        // Coming on as the sun sets, full once it is 6 degrees under (about half an hour).
        Schedule::Sun => s.weather_at.map_or(0.0, |(lat, lon)| (-sun_height(lat as f64, lon as f64, unix) / 6.0).clamp(0.0, 1.0) as f32),
        Schedule::Times => {
            let length = (s.night_to as f32 - s.night_from as f32).rem_euclid(1440.0);
            let into = (minute - s.night_from as f32).rem_euclid(1440.0);
            if into >= length { 0.0 } else { (into / FADE_MIN).min((length - into) / FADE_MIN).min(1.0) }
        }
    }
}

/// The color of a black body at `kelvin`, in linear sRGB.
fn black_body(kelvin: f64) -> [f64; 3] {
    let t = kelvin.clamp(1667.0, 25_000.0);
    // The Planckian locus as cubic splines (Kim and others).
    let x = if t <= 4000.0 { -0.266_123_9e9 / t.powi(3) - 0.234_358_9e6 / t.powi(2) + 0.877_695_6e3 / t + 0.179_910 } else { -3.025_846_9e9 / t.powi(3) + 2.107_037_9e6 / t.powi(2) + 0.222_634_7e3 / t + 0.240_390 };
    let y = if t <= 2222.0 {
        -1.106_381_4 * x.powi(3) - 1.348_110_20 * x.powi(2) + 2.185_558_32 * x - 0.202_196_83
    } else if t <= 4000.0 {
        -0.954_947_6 * x.powi(3) - 1.374_185_93 * x.powi(2) + 2.091_370_15 * x - 0.167_488_67
    } else {
        3.081_758_0 * x.powi(3) - 5.873_386_70 * x.powi(2) + 3.751_129_97 * x - 0.370_014_83
    };
    let (cx, cz) = (x / y, (1.0 - x - y) / y);
    [3.2406 * cx - 1.5372 - 0.4986 * cz, -0.9689 * cx + 1.8758 + 0.0415 * cz, 0.0557 * cx - 0.2040 + 1.0570 * cz]
}

/// What red, green and blue are scaled by to show `kelvin`: all 1 at daylight's 6500 K.
fn white(kelvin: u32) -> [f64; 3] {
    let (at, day) = (black_body(kelvin as f64), black_body(DAY as f64));
    let c: [f64; 3] = std::array::from_fn(|i| (at[i] / day[i]).max(0.0));
    let top = c.iter().cloned().fold(f64::EPSILON, f64::max);
    c.map(|v| (v / top).powf(1.0 / 2.2))
}

/// The gamma table for `kelvin`: `size` entries of red, then green, then blue.
fn ramp(kelvin: u32, size: u32) -> Vec<u8> {
    let last = f64::from(size.max(2) - 1);
    white(kelvin).iter().flat_map(|&k| (0..size).flat_map(move |i| ((f64::from(i) / last * k * 65535.0).round() as u16).to_ne_bytes())).collect()
}

fn send(control: &ZwlrGammaControlV1, kelvin: u32, size: u32) -> std::io::Result<()> {
    // SAFETY: memfd_create gives a new descriptor, which the File then owns.
    let fd = unsafe { libc::memfd_create(c"rivet-night".as_ptr(), libc::MFD_CLOEXEC) };
    if fd < 0 {
        return Err(std::io::Error::last_os_error());
    }
    let mut file = unsafe { std::fs::File::from_raw_fd(fd) };
    file.write_all(&ramp(kelvin, size))?;
    // Read from the start by compositors that read where the file stands.
    std::io::Seek::rewind(&mut file)?;
    control.set_gamma(file.as_fd());
    Ok(())
}

/// Another night light program that is running, which would want the same displays.
pub fn other_program() -> Option<&'static str> {
    const NAMES: [&str; 4] = ["wlsunset", "gammastep", "hyprsunset", "redshift"];
    for e in std::fs::read_dir("/proc").ok()?.flatten() {
        if !e.file_name().to_string_lossy().bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        if let Ok(c) = std::fs::read_to_string(e.path().join("comm"))
            && let Some(name) = NAMES.iter().find(|n| **n == c.trim())
        {
            return Some(name);
        }
    }
    None
}

struct Probe;

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Probe {
    fn event(_: &mut Probe, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Probe>) {}
}

/// Whether this compositor lets a program set the displays' gamma (for the Settings window,
/// which is a process of its own).
pub fn supported() -> bool {
    static SUPPORTED: OnceLock<bool> = OnceLock::new();
    *SUPPORTED.get_or_init(|| {
        let Ok(conn) = Connection::connect_to_env() else { return false };
        let Ok((globals, _queue)) = registry_queue_init::<Probe>(&conn) else { return false };
        globals.contents().with_list(|l| l.iter().any(|g| g.interface == "zwlr_gamma_control_manager_v1"))
    })
}

struct Control {
    output: WlOutput,
    obj: ZwlrGammaControlV1,
    /// The table's size, once the compositor has said, and the warmth last sent.
    size: Option<u32>,
    sent: Option<u32>,
}

/// What quick settings shows.
#[derive(Clone, Debug, PartialEq)]
pub struct Tile {
    pub on: bool,
    pub kelvin: u32,
    /// Why it is on and no display is tinted.
    pub blocked: Option<Blocked>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Blocked {
    /// Another program has the screens.
    Program(String),
    /// A screen refused, as one showing HDR does.
    Display,
}

/// The program, other than this one, that Softcore says holds a display's ramp, from
/// `softcore msg -j outputs`.
fn holder_in(outputs: &str, me: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(outputs).ok()?;
    v.as_object()?.values().filter_map(|o| o.get("gamma")?.get("program")?.as_str()).find(|p| !p.is_empty() && *p != me).map(String::from)
}

fn my_name() -> String {
    std::fs::read_to_string("/proc/self/comm").map(|c| c.trim_end().to_string()).unwrap_or_else(|_| "rivet-shell".into())
}

/// Asks Softcore on a thread who holds the ramps, so a frame never waits for it.
#[derive(Default)]
struct Holder {
    name: Arc<Mutex<Option<String>>>,
    asking: Arc<AtomicBool>,
    asked: Option<Instant>,
}

impl Holder {
    fn ask(&mut self) {
        if crate::sys::Compositor::detect() != crate::sys::Compositor::Softcore || self.asking.swap(true, Ordering::AcqRel) {
            return;
        }
        self.asked = Some(Instant::now());
        let (name, asking) = (self.name.clone(), self.asking.clone());
        std::thread::spawn(move || {
            let found = crate::softcore::ask(&["msg", "-j", "outputs"]).ok().and_then(|j| holder_in(&j, &my_name()));
            if let Ok(mut n) = name.lock() {
                *n = found;
            }
            asking.store(false, Ordering::Release);
        });
    }

    fn get(&self) -> Option<String> {
        self.name.lock().ok().and_then(|n| n.clone())
    }

    fn forget(&mut self) {
        if let Ok(mut n) = self.name.lock() {
            *n = None;
        }
        self.asked = None;
    }
}

pub struct Night {
    manager: Option<ZwlrGammaControlManagerV1>,
    controls: Vec<Control>,
    refused: Vec<(WlOutput, Instant)>,
    /// The toggle used against the schedule: what was chosen, and what the schedule said
    /// then. It holds until the schedule changes its mind.
    over: Option<(bool, bool)>,
    /// Another night light program found running, and when the programs were last looked at.
    other: Option<&'static str>,
    looked: Option<Instant>,
    /// Another program Softcore says holds a ramp.
    holder: Holder,
    kelvin: Option<u32>,
    /// The computer is going to sleep: the ramps are given back until it wakes.
    asleep: bool,
}

/// What the schedule is made of: a change to it forgets the toggle.
pub fn plan(s: &Settings) -> (Schedule, u32, u32, Option<(f32, f32)>) {
    (s.night_schedule, s.night_from, s.night_to, s.weather_at)
}

fn now() -> (f32, f64) {
    use chrono::Timelike;
    let t = chrono::Local::now();
    ((t.hour() * 60 + t.minute()) as f32 + t.second() as f32 / 60.0, t.timestamp() as f64)
}

impl Night {
    pub fn new(manager: Option<ZwlrGammaControlManagerV1>) -> Night {
        Night { manager, controls: Vec::new(), refused: Vec::new(), over: None, other: None, looked: None, holder: Holder::default(), kelvin: None, asleep: false }
    }

    /// How warm it should be now, from 0 to 1.
    fn strength(&mut self, s: &Settings) -> f32 {
        let (minute, unix) = now();
        let due = scheduled(s, minute, unix);
        match self.over {
            Some((on, then)) if then == (due > 0.0) => f32::from(u8::from(on)),
            _ => {
                self.over = None;
                due
            }
        }
    }

    /// The toggle. With no schedule the choice is the setting (true: save it).
    pub fn toggle(&mut self, s: &mut Settings, on: bool) -> bool {
        self.refused.clear();
        self.looked = None;
        self.holder.forget();
        if s.night_schedule == Schedule::Manual {
            self.over = None;
            s.night_on = on;
            return true;
        }
        let (minute, unix) = now();
        let due = scheduled(s, minute, unix) > 0.0;
        self.over = (on != due).then_some((on, due));
        false
    }

    pub fn forget_toggle(&mut self) {
        self.over = None;
    }

    pub fn is_on(&mut self, s: &Settings) -> bool {
        self.strength(s) > 0.0
    }

    /// None where the compositor has no gamma control.
    pub fn tile(&mut self, s: &Settings) -> Option<Tile> {
        self.manager.as_ref()?;
        let on = self.strength(s) > 0.0;
        let tinted = self.controls.iter().any(|c| c.sent.is_some());
        let other = self.other.map(String::from).or_else(|| self.holder.get());
        let blocked = match other {
            _ if !on || tinted => None,
            Some(name) => Some(Blocked::Program(name)),
            None => (!self.refused.is_empty()).then_some(Blocked::Display),
        };
        Some(Tile { on, kelvin: s.night_kelvin, blocked })
    }

    /// Bring the displays to what the schedule says. Cheap to call often.
    pub fn tick(&mut self, s: &Settings, outputs: impl Iterator<Item = WlOutput>, qh: &QueueHandle<Shell>) {
        let Some(manager) = self.manager.clone() else { return };
        let strength = self.strength(s);
        if strength <= 0.0 || self.asleep {
            self.release();
            return;
        }
        // Another night light: every screen is left to it, even ones it hasn't taken yet, and
        // the shell asks again once it has gone.
        if self.looked.is_none_or(|at| at.elapsed() >= LOOK) {
            self.looked = Some(Instant::now());
            self.other = other_program();
            if self.holder.get().is_some() && self.holder.asked.is_none_or(|at| at.elapsed() >= RETRY) {
                self.holder.ask();
            }
        }
        if self.other.is_some() || self.holder.get().is_some() {
            self.drop_controls();
            return;
        }
        // In steps too small to see, so a fade doesn't send a table for every tick.
        let warm = DAY as f32 - (DAY.saturating_sub(s.night_kelvin)) as f32 * strength;
        let kelvin = (warm / 25.0).round() as u32 * 25;
        self.kelvin = Some(kelvin);
        let outputs: Vec<WlOutput> = outputs.collect();
        self.controls.retain(|c| {
            let here = outputs.contains(&c.output);
            if !here {
                c.obj.destroy();
            }
            here
        });
        self.refused.retain(|(o, at)| outputs.contains(o) && at.elapsed() < RETRY);
        let wanting: Vec<&WlOutput> = outputs.iter().filter(|o| !self.controls.iter().any(|c| c.output == **o) && !self.refused.iter().any(|r| r.0 == **o)).collect();
        for output in wanting {
            let obj = manager.get_gamma_control(output, qh, ());
            self.controls.push(Control { output: output.clone(), obj, size: None, sent: None });
        }
        for c in &mut self.controls {
            if let Some(size) = c.size
                && c.sent != Some(kelvin)
                && send(&c.obj, kelvin, size).is_ok()
            {
                c.sent = Some(kelvin);
            }
        }
    }

    /// The computer is going to sleep (true) or has woken.
    pub fn sleep(&mut self, going: bool) {
        self.asleep = going;
        if going {
            self.release();
        }
    }

    /// Give every display back, and forget what stood in the way.
    pub fn release(&mut self) {
        self.drop_controls();
        self.refused.clear();
        self.other = None;
        self.looked = None;
        self.holder.forget();
    }

    fn drop_controls(&mut self) {
        for c in self.controls.drain(..) {
            c.obj.destroy();
        }
    }

    fn event(&mut self, obj: &ZwlrGammaControlV1, event: zwlr_gamma_control_v1::Event) {
        let Some(i) = self.controls.iter().position(|c| c.obj == *obj) else { return };
        match event {
            zwlr_gamma_control_v1::Event::GammaSize { size } => {
                let c = &mut self.controls[i];
                c.size = Some(size);
                if let Some(k) = self.kelvin
                    && send(&c.obj, k, size).is_ok()
                {
                    c.sent = Some(k);
                }
            }
            zwlr_gamma_control_v1::Event::Failed => {
                let c = self.controls.remove(i);
                c.obj.destroy();
                self.refused.push((c.output, Instant::now()));
                // Held by another program, or a screen that can't (HDR): Softcore says which.
                self.holder.ask();
            }
            _ => {}
        }
    }
}

impl Dispatch<ZwlrGammaControlManagerV1, ()> for Shell {
    fn event(_: &mut Shell, _: &ZwlrGammaControlManagerV1, _: <ZwlrGammaControlManagerV1 as wayland_client::Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Shell>) {}
}

impl Dispatch<ZwlrGammaControlV1, ()> for Shell {
    fn event(shell: &mut Shell, obj: &ZwlrGammaControlV1, event: zwlr_gamma_control_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Shell>) {
        shell.night.event(obj, event);
        shell.night_changed();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn daylight_is_untouched_and_warm_takes_blue_first() {
        assert!(white(DAY).iter().all(|v| (v - 1.0).abs() < 1e-9));
        let w = white(3000);
        assert!((w[0] - 1.0).abs() < 1e-9 && w[1] < 1.0 && w[2] < w[1]);
        let t = ramp(3000, 256);
        assert_eq!(t.len(), 3 * 256 * 2);
        let at = |i: usize| u16::from_ne_bytes([t[2 * i], t[2 * i + 1]]);
        assert_eq!((at(0), at(255)), (0, 65535));
        assert!(at(511) < 65535 && at(767) < at(511));
    }

    #[test]
    fn the_program_holding_a_ramp_is_found() {
        let j = r#"{"DP-1":{"gamma":{"program":"rivet-shell","set":true}},"DP-2":{"gamma":null},"HDMI-A-1":{"gamma":{"program":"wlsunset","set":true}}}"#;
        assert_eq!(holder_in(j, "rivet-shell").as_deref(), Some("wlsunset"));
        assert_eq!(holder_in(j, "wlsunset").as_deref(), Some("rivet-shell"));
        assert_eq!(holder_in(r#"{"DP-1":{"gamma":null}}"#, "rivet-shell"), None);
    }

    #[test]
    fn set_times_run_past_midnight_and_fade() {
        let s = Settings { night_schedule: Schedule::Times, night_from: 20 * 60, night_to: 7 * 60, ..Settings::default() };
        let at = |h: u32, m: u32| scheduled(&s, (h * 60 + m) as f32, 0.0);
        assert_eq!((at(19, 59), at(20, 15), at(23, 0), at(3, 0), at(6, 45), at(7, 0), at(12, 0)), (0.0, 0.5, 1.0, 1.0, 0.5, 0.0, 0.0));
    }

    #[test]
    fn the_sun_is_up_at_noon_and_down_at_midnight() {
        // London, 21 June and 21 December 2026, UTC.
        let (june_noon, dec_noon, dec_midnight) = (1_782_043_200.0, 1_797_854_400.0, 1_797_811_200.0);
        assert!((sun_height(51.5, -0.13, june_noon) - 61.9).abs() < 0.5);
        assert!((sun_height(51.5, -0.13, dec_noon) - 15.1).abs() < 0.5);
        let s = Settings { night_schedule: Schedule::Sun, weather_at: Some((51.5, -0.13)), ..Settings::default() };
        assert_eq!((scheduled(&s, 0.0, dec_noon), scheduled(&s, 0.0, dec_midnight)), (0.0, 1.0));
        // No place, no schedule.
        assert_eq!(scheduled(&Settings { weather_at: None, ..s }, 0.0, dec_midnight), 0.0);
    }
}
