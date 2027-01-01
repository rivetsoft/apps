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

/// Set `cursor:zoom_factor` through `ctl`, which runs `hyprctl` and returns what it said.
/// A Lua config takes `eval`. Hyprland refuses that one with a conf config (and before 0.55
/// doesn't know it), which is when `keyword` applies. `hyprctl` exits 0 on "unknown
/// request", so only "ok" counts as done.
fn hyprland_set(to: f64, mut ctl: impl FnMut(&[&str]) -> Result<String, String>) -> Result<(), String> {
    let mut said = ctl(&["eval", &format!("hl.config({{ cursor = {{ zoom_factor = {to} }} }})")])?;
    if said == "unknown request" || said.starts_with("eval is only supported") {
        said = ctl(&["keyword", "cursor:zoom_factor", &to.to_string()])?;
    }
    if said == "ok" { Ok(()) } else { Err(refused(&said)) }
}

fn refused(said: &str) -> String {
    format!("Hyprland refused the zoom: {}", if said.is_empty() { "hyprctl said nothing" } else { said })
}

fn hyprctl(args: &[&str]) -> Result<String, String> {
    let out = std::process::Command::new("hyprctl").args(args).stdin(std::process::Stdio::null()).output().map_err(|e| format!("hyprctl didn't run: {e}"))?;
    let said = if out.stdout.is_empty() { out.stderr } else { out.stdout };
    Ok(String::from_utf8_lossy(&said).trim().to_string())
}

/// Run it on the compositor this is under.
pub fn run(comp: Compositor, what: &str) -> Result<(), String> {
    match comp {
        Compositor::Softcore => {
            let out = std::process::Command::new("softcore").args(["msg", "zoom", what]).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).output().map_err(|e| e.to_string())?;
            if out.status.success() { Ok(()) } else { Err(String::from_utf8_lossy(&out.stderr).trim().to_string()) }
        }
        Compositor::Hyprland => {
            let said = hyprctl(&["-j", "getoption", "cursor:zoom_factor"])?;
            let now = serde_json::from_str::<serde_json::Value>(&said).ok().and_then(|v| v.get("float").and_then(serde_json::Value::as_f64)).ok_or_else(|| refused(&said))?;
            let Some(to) = hyprland_level(now, what) else { return Ok(()) };
            hyprland_set(to, hyprctl)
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

    /// Run `hyprland_set` against a Hyprland that answers `replies` in turn, and list what it ran.
    fn set(replies: &[&str]) -> (Result<(), String>, Vec<String>) {
        let (mut ran, mut replies) = (Vec::new(), replies.iter());
        let done = hyprland_set(1.5, |args| {
            ran.push(args.join(" "));
            Ok(replies.next().expect("one command too many").to_string())
        });
        (done, ran)
    }

    #[test]
    fn hyprland_takes_the_command_its_config_wants() {
        const EVAL: &str = "eval hl.config({ cursor = { zoom_factor = 1.5 } })";
        const KEYWORD: &str = "keyword cursor:zoom_factor 1.5";
        assert_eq!(set(&["ok"]), (Ok(()), vec![EVAL.to_string()]));
        for conf in ["eval is only supported with the lua config manager", "unknown request"] {
            assert_eq!(set(&[conf, "ok"]), (Ok(()), vec![EVAL.to_string(), KEYWORD.to_string()]));
        }
        assert_eq!(set(&["error: no such thing"]), (Err("Hyprland refused the zoom: error: no such thing".into()), vec![EVAL.to_string()]));
        assert_eq!(set(&["unknown request", "unknown request"]).0, Err("Hyprland refused the zoom: unknown request".into()));
    }
}
