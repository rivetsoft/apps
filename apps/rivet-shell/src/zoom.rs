//! `rivet-shell msg zoom in|out|off|toggle`: the compositor's magnifier. Softcore's own, through
//! `softcore msg zoom`; Hyprland's `cursor:zoom_factor`; elsewhere there is none, and
//! nothing happens.

use crate::sys::Compositor;

/// The words `msg zoom` takes.
pub const WORDS: [&str; 4] = ["in", "out", "off", "toggle"];

/// Hyprland's zoom after `what`, from `now`: steps of a half, from 1 (off) to 8. Toggling on
/// goes to 2, as Hyprland keeps no level to go back to.
pub fn hyprland_level(now: f64, what: &str) -> Option<f64> {
    let to = match what {
        "in" => now + 0.5,
        "out" => now - 0.5,
        "off" => 1.0,
        "toggle" if now > 1.001 => 1.0,
        "toggle" => 2.0,
        _ => return None,
    };
    Some(to.clamp(1.0, 8.0))
}

/// Run it on the compositor this is under.
pub fn run(comp: Compositor, what: &str) -> Result<(), String> {
    match comp {
        Compositor::Softcore => {
            let out = std::process::Command::new("softcore").args(["msg", "zoom", what]).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).output().map_err(|e| e.to_string())?;
            if out.status.success() { Ok(()) } else { Err(String::from_utf8_lossy(&out.stderr).trim().to_string()) }
        }
        Compositor::Hyprland => {
            let now = crate::sys::output("hyprctl", &["-j", "getoption", "cursor:zoom_factor"]).and_then(|o| serde_json::from_str::<serde_json::Value>(&o).ok()).and_then(|v| v.get("float").and_then(serde_json::Value::as_f64)).unwrap_or(1.0);
            let Some(to) = hyprland_level(now, what) else { return Ok(()) };
            crate::sys::output("hyprctl", &["keyword", "cursor:zoom_factor", &format!("{to}")]).map(|_| ()).ok_or_else(|| "hyprctl keyword cursor:zoom_factor failed".into())
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hyprland_zoom_steps_and_stays_in_range() {
        assert_eq!(hyprland_level(1.0, "in"), Some(1.5));
        assert_eq!(hyprland_level(8.0, "in"), Some(8.0));
        assert_eq!(hyprland_level(1.5, "out"), Some(1.0));
        assert_eq!(hyprland_level(1.0, "out"), Some(1.0));
        assert_eq!(hyprland_level(3.0, "off"), Some(1.0));
        assert_eq!(hyprland_level(3.0, "toggle"), Some(1.0));
        assert_eq!(hyprland_level(1.0, "toggle"), Some(2.0));
        assert_eq!(hyprland_level(1.0, "sideways"), None);
    }
}
