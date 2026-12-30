//! The computer's clock, through systemd's timedated: whether the time is set from the
//! network, and the time zone. timedated asks polkit, which asks the person through the shell.
//! An automatic time zone is GeoClue's idea of where the computer is, looked up at Open-Meteo.

use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use zbus::blocking::Connection;
use zbus::zvariant::OwnedObjectPath;

use crate::sysbus::{call, connect, property, there};

const NAME: &str = "org.freedesktop.timedate1";
const PATH: &str = "/org/freedesktop/timedate1";

const GEOCLUE: &str = "org.freedesktop.GeoClue2";
/// GeoClue answers only while an agent is there to allow it; GNOME's shell is one, and this is
/// the one GeoClue ships for other desktops.
const AGENTS: [&str; 2] = ["/usr/lib/geoclue-2.0/demos/agent", "/usr/libexec/geoclue-2.0/demos/agent"];

fn agent() -> Option<&'static str> {
    AGENTS.into_iter().find(|a| std::path::Path::new(a).is_file())
}

#[derive(Clone, Debug, Default)]
pub struct Time {
    pub ntp: bool,
    /// Whether there is a time service to turn on.
    pub can_ntp: bool,
    pub zone: String,
    pub zones: Vec<String>,
}

pub fn available() -> bool {
    there(NAME)
}

pub fn read() -> Result<Time, String> {
    let conn = connect()?;
    let zones = call(&conn, NAME, PATH, NAME, "ListTimezones", &())?.body().deserialize().map_err(|e| e.to_string())?;
    Ok(Time { ntp: property(&conn, NAME, PATH, NAME, "NTP")?, can_ntp: property(&conn, NAME, PATH, NAME, "CanNTP")?, zone: property(&conn, NAME, PATH, NAME, "Timezone")?, zones })
}

pub fn set_ntp(on: bool) -> Result<(), String> {
    call(&connect()?, NAME, PATH, NAME, "SetNTP", &(on, true)).map(|_| ())
}

/// Set the clock to a time, in microseconds since 1970 (UTC).
pub fn set_time(micros: i64) -> Result<(), String> {
    call(&connect()?, NAME, PATH, NAME, "SetTime", &(micros, false, true)).map(|_| ())
}

pub fn set_zone(zone: &str) -> Result<(), String> {
    call(&connect()?, NAME, PATH, NAME, "SetTimezone", &(zone, true)).map(|_| ())
}

/// Whether the time zone can follow where the computer is: GeoClue to say where, and curl to
/// ask which zone that is.
pub fn can_locate() -> bool {
    there(GEOCLUE) && agent().is_some() && Command::new("curl").arg("--version").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok()
}

/// Where the computer is, from GeoClue (to the city). Waits up to 30 seconds.
fn locate(conn: &Connection) -> Result<(f64, f64), String> {
    const CLIENT: &str = "org.freedesktop.GeoClue2.Client";
    let path: OwnedObjectPath = call(conn, GEOCLUE, "/org/freedesktop/GeoClue2/Manager", "org.freedesktop.GeoClue2.Manager", "CreateClient", &())?.body().deserialize().map_err(|e| e.to_string())?;
    let set = |name: &str, value: zbus::zvariant::Value| call(conn, GEOCLUE, path.as_str(), "org.freedesktop.DBus.Properties", "Set", &(CLIENT, name, value)).map(|_| ());
    set("DesktopId", "rivet-shell-settings".into())?;
    set("RequestedAccuracyLevel", 4u32.into())?;
    call(conn, GEOCLUE, path.as_str(), CLIENT, "Start", &())?;
    let mut found = Err("GeoClue found no location".to_string());
    for _ in 0..60 {
        let at: Result<OwnedObjectPath, String> = property(conn, GEOCLUE, path.as_str(), CLIENT, "Location");
        if let Ok(at) = at
            && at.as_str() != "/"
        {
            let degrees = |name| property::<f64>(conn, GEOCLUE, at.as_str(), "org.freedesktop.GeoClue2.Location", name);
            found = degrees("Latitude").and_then(|lat| Ok((lat, degrees("Longitude")?)));
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
    let _ = call(conn, GEOCLUE, path.as_str(), CLIENT, "Stop", &());
    found
}

/// The zone Open-Meteo answers with for a place.
fn zone_in(json: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    v.get("timezone")?.as_str().filter(|z| z.contains('/')).map(str::to_string)
}

/// The time zone where the computer is now.
pub fn zone_here() -> Result<String, String> {
    let conn = connect()?;
    // Running already or not, one of our own for as long as the question takes.
    let mut helper = agent().and_then(|a| Command::new(a).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().ok());
    std::thread::sleep(Duration::from_secs(1));
    let here = locate(&conn);
    if let Some(h) = helper.as_mut() {
        let _ = h.kill();
        let _ = h.wait();
    }
    let (lat, lon) = here?;
    let url = format!("https://api.open-meteo.com/v1/forecast?latitude={lat:.2}&longitude={lon:.2}&timezone=auto");
    let out = Command::new("curl").args(["-sfL", "--max-time", "15", "--max-filesize", "100000", "--", &url]).stdin(Stdio::null()).stderr(Stdio::null()).output().map_err(|e| e.to_string())?;
    zone_in(&String::from_utf8_lossy(&out.stdout)).ok_or_else(|| "no time zone for this place".to_string())
}

/// The running shell's part of an automatic time zone: a look at where the computer is now
/// and then, and the zone changed when it moved. A zone the person turned down at the
/// password prompt isn't asked for again.
#[derive(Default)]
pub struct Follow {
    at: Option<Instant>,
    declined: Arc<Mutex<Option<String>>>,
}

impl Follow {
    const EVERY: Duration = Duration::from_secs(30 * 60);

    pub fn tick(&mut self, on: bool) {
        if !on {
            self.at = None;
            return;
        }
        if self.at.is_some_and(|t| t.elapsed() < Self::EVERY) {
            return;
        }
        self.at = Some(Instant::now());
        let declined = self.declined.clone();
        std::thread::spawn(move || {
            let (Ok(zone), Ok(now)) = (zone_here(), read()) else { return };
            let turned_down = declined.lock().is_ok_and(|d| d.as_ref() == Some(&zone));
            if zone != now.zone
                && !turned_down
                && set_zone(&zone).is_err()
                && let Ok(mut d) = declined.lock()
            {
                *d = Some(zone);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_zone_is_read_from_the_answer() {
        assert_eq!(super::zone_in(r#"{"latitude":42.3,"timezone":"America/Detroit"}"#).as_deref(), Some("America/Detroit"));
        assert_eq!(super::zone_in(r#"{"timezone":"GMT"}"#), None);
        assert_eq!(super::zone_in("<html>"), None);
    }
}
