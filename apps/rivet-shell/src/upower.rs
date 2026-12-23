//! The battery and the power mode, over the system bus: UPower for the charge, the time left,
//! the battery's health and the batteries of connected devices (a mouse, a headset), and
//! power-profiles-daemon for the power mode (tuned-ppd answers to the same name). A computer with
//! neither has no battery item and no power mode; a battery UPower can't be asked about is read
//! from /sys by sys.rs.

use rivet_i18n::t;
use std::collections::HashMap;

use zbus::blocking::Connection;
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};

use crate::mpris::{flag, num, text};

const UPOWER: &str = "org.freedesktop.UPower";
const UPOWER_PATH: &str = "/org/freedesktop/UPower";
const DEVICE: &str = "org.freedesktop.UPower.Device";
const DISPLAY: &str = "/org/freedesktop/UPower/devices/DisplayDevice";
const PROPS: &str = "org.freedesktop.DBus.Properties";
/// The power mode's service by its first name and its newer one, each with its path.
const PROFILES: [(&str, &str); 2] = [("net.hadess.PowerProfiles", "/net/hadess/PowerProfiles"), ("org.freedesktop.UPower.PowerProfiles", "/org/freedesktop/UPower/PowerProfiles")];
/// The power modes in the order they're shown, from the least power to the most.
pub const MODES: [&str; 3] = ["power-saver", "balanced", "performance"];

/// What the charger is doing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Charge {
    Charging,
    Discharging,
    Full,
    /// Plugged in but held where it is (a charge limit, or waiting to start).
    NotCharging,
    #[default]
    Unknown,
}

/// The computer's battery (all of them as one, as UPower adds them up).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Battery {
    pub pct: u32,
    pub charge: Charge,
    /// Seconds until full or empty, as UPower guesses them (0: no guess yet).
    pub to_full: u64,
    pub to_empty: u64,
    /// How much of what it held new it holds now, in percent, when the battery says.
    pub health: Option<u32>,
    /// Connected devices with batteries of their own.
    pub devices: Vec<Gadget>,
}

impl Battery {
    /// Charging or full: the panel draws the plug's bolt.
    pub fn charging(&self) -> bool {
        matches!(self.charge, Charge::Charging | Charge::Full)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GadgetKind {
    Mouse,
    Keyboard,
    Headset,
    Phone,
    Gamepad,
    Other,
}

/// A connected device's battery.
#[derive(Clone, Debug, PartialEq)]
pub struct Gadget {
    pub name: String,
    pub kind: GadgetKind,
    pub pct: u32,
    pub charging: bool,
}

/// The power modes offered, and the one in use.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Profiles {
    pub active: String,
    pub offered: Vec<String>,
}

pub fn system() -> Option<Connection> {
    Connection::system().ok()
}

fn get_all(conn: &Connection, bus: &str, path: &str, iface: &str) -> Option<HashMap<String, OwnedValue>> {
    let m = conn.call_method(Some(bus), path, Some(PROPS), "GetAll", &(iface,)).ok()?;
    m.body().deserialize::<HashMap<String, OwnedValue>>().ok()
}

fn charge(state: u32) -> Charge {
    match state {
        1 => Charge::Charging,
        2 | 3 | 6 => Charge::Discharging,
        4 => Charge::Full,
        5 => Charge::NotCharging,
        _ => Charge::Unknown,
    }
}

fn number(p: &HashMap<String, OwnedValue>, k: &str) -> f64 {
    p.get(k).and_then(|v| num(v)).unwrap_or(0.0)
}

fn yes(p: &HashMap<String, OwnedValue>, k: &str) -> bool {
    p.get(k).and_then(|v| flag(v)).unwrap_or(false)
}

/// The battery as UPower sums it up: None with no battery, or no UPower (`Err`, to read /sys).
pub fn battery(conn: &Connection) -> Result<Option<Battery>, ()> {
    let p = get_all(conn, UPOWER, DISPLAY, DEVICE).ok_or(())?;
    // Type 2 is a battery; a desktop's display device is present-less and of no type.
    if !yes(&p, "IsPresent") || number(&p, "Type") as u32 != 2 {
        return Ok(None);
    }
    Ok(Some(Battery { pct: number(&p, "Percentage").round().clamp(0.0, 100.0) as u32, charge: charge(number(&p, "State") as u32), to_full: number(&p, "TimeToFull").max(0.0) as u64, to_empty: number(&p, "TimeToEmpty").max(0.0) as u64, health: None, devices: Vec::new() }))
}

/// What only the single devices tell: the computer's battery's health, and connected devices'
/// batteries.
pub fn details(conn: &Connection) -> (Option<u32>, Vec<Gadget>) {
    let Some(paths) = conn.call_method(Some(UPOWER), UPOWER_PATH, Some(UPOWER), "EnumerateDevices", &()).ok().and_then(|m| m.body().deserialize::<Vec<OwnedObjectPath>>().ok()) else {
        return (None, Vec::new());
    };
    let mut health = None;
    let mut devices = Vec::new();
    for path in paths {
        let Some(p) = get_all(conn, UPOWER, path.as_str(), DEVICE) else { continue };
        let kind = number(&p, "Type") as u32;
        if yes(&p, "PowerSupply") {
            let cap = number(&p, "Capacity");
            if kind == 2 && cap > 0.0 && health.is_none() {
                health = Some(cap.round().min(100.0) as u32);
            }
            continue;
        }
        // Line power, a UPS, a monitor: no battery of a device's own.
        if matches!(kind, 0..=4) || !yes(&p, "IsPresent") && number(&p, "Percentage") <= 0.0 {
            continue;
        }
        let kind = match kind {
            5 => GadgetKind::Mouse,
            6 => GadgetKind::Keyboard,
            17 | 19 => GadgetKind::Headset,
            8 => GadgetKind::Phone,
            12 => GadgetKind::Gamepad,
            _ => GadgetKind::Other,
        };
        let s = |k: &str| p.get(k).and_then(|v| text(v)).unwrap_or_default().trim().to_string();
        let name = [s("Model"), s("Vendor")].into_iter().find(|n| !n.is_empty()).unwrap_or_else(|| "Device".into());
        devices.push(Gadget { name, kind, pct: number(&p, "Percentage").round().clamp(0.0, 100.0) as u32, charging: number(&p, "State") as u32 == 1 });
    }
    devices.sort_by_key(|d| d.name.to_lowercase());
    (health, devices)
}

/// The power modes, from whichever name the daemon answers to; None with no daemon.
pub fn profiles(conn: &Connection) -> Option<Profiles> {
    PROFILES.iter().find_map(|(bus, path)| {
        let p = get_all(conn, bus, path, bus)?;
        let active = p.get("ActiveProfile").and_then(|v| text(v))?;
        let mut offered: Vec<String> = match p.get("Profiles").map(|v| &**v) {
            Some(Value::Array(a)) => a
                .iter()
                .filter_map(|d| match d {
                    Value::Dict(d) => d.iter().find(|(k, _)| text(k).as_deref() == Some("Profile")).and_then(|(_, v)| text(v)),
                    _ => None,
                })
                .collect(),
            _ => Vec::new(),
        };
        offered.retain(|m| MODES.contains(&m.as_str()));
        offered.sort_by_key(|m| MODES.iter().position(|x| x == m));
        Some(Profiles { active, offered })
    })
}

/// Switch the power mode, off the drawing thread.
pub fn set_profile(mode: &str) {
    let mode = mode.to_string();
    let _ = std::thread::Builder::new().name("rivet-shell power mode".into()).spawn(move || {
        let Some(conn) = system() else { return };
        for (bus, path) in PROFILES {
            if conn.call_method(Some(bus), path, Some(PROPS), "Set", &(bus, "ActiveProfile", Value::from(mode.as_str()))).is_ok() {
                return;
            }
        }
    });
}

/// The mode after `now` among those offered, round to the first.
pub fn next(now: &str, offered: &[String]) -> Option<String> {
    let i = offered.iter().position(|m| m == now).map(|i| (i + 1) % offered.len()).unwrap_or(0);
    offered.get(i).cloned()
}

/// "2 h 5 min", "40 min", "under a minute".
pub fn span(secs: u64) -> String {
    let m = secs.div_ceil(60);
    match (m / 60, m % 60) {
        (0, 0) => t!("upower-under-a-minute").into(),
        (0, m) => t!("upower-minutes", minutes = m.to_string()),
        (h, 0) => t!("upower-hours", hours = h.to_string()),
        (h, m) => t!("upower-hours-minutes", hours = h.to_string(), minutes = m.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spans_read_as_hours_and_minutes() {
        assert_eq!(span(0), "under a minute");
        assert_eq!(span(59), "1 min");
        assert_eq!(span(3600), "1 h");
        assert_eq!(span(7500), "2 h 5 min");
    }

    #[test]
    fn the_next_mode_goes_round() {
        let all: Vec<String> = MODES.iter().map(|s| s.to_string()).collect();
        assert_eq!(next("balanced", &all).as_deref(), Some("performance"));
        assert_eq!(next("performance", &all).as_deref(), Some("power-saver"));
        let two = vec!["power-saver".to_string(), "balanced".to_string()];
        assert_eq!(next("balanced", &two).as_deref(), Some("power-saver"));
        assert_eq!(next("balanced", &[]), None);
    }

    #[test]
    fn full_counts_as_plugged_in() {
        let b = |charge| Battery { charge, ..Default::default() };
        assert!(b(Charge::Charging).charging() && b(Charge::Full).charging());
        assert!(!b(Charge::Discharging).charging() && !b(Charge::NotCharging).charging());
    }
}
