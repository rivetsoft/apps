//! Eye candy round windows, all of it off until the settings ask: border styles (a gradient,
//! one that turns, a glow, a second line) and a light that runs round the focused window's
//! border. What each window gets, and when the effects that go on and on rest.
//!
//! The ones that never stop (a turning gradient, a looping light) keep the display drawing,
//! so they rest on battery, while a window has the whole display, while the session is
//! locked or every display is off, and once nothing has been touched for a while. They also
//! stop where the desktop asks for less motion. A plain border is drawn as it always was.

use std::path::Path;
use std::time::{Duration, Instant};

use crate::config::{BorderStyle, Sweep, WindowRule};
use crate::state::State;

/// How long the light takes to go once round, as a window takes the focus.
pub const SWEEP: f64 = 1.1;
/// How long it takes going round and round, each time.
pub const LOOP: f64 = 3.2;
/// How long a turning gradient takes to go all the way round.
pub const TURN: f64 = 6.0;
/// After this long with nothing touched, the effects that go on and on rest.
pub const IDLE: Duration = Duration::from_secs(300);

/// What a window's border is drawn with, besides its colors.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Fx {
    pub style: BorderStyle,
    /// The turning gradient's turn, in degrees past `border_angle`.
    pub turn: f32,
    /// The light: how far round the border it is (0 to 1 from the top left, clockwise) and how
    /// bright (0 to 1).
    pub sweep: Option<(f32, f32)>,
}

impl Fx {
    /// Whether the plain border shader can't draw it.
    pub fn fancy(&self) -> bool {
        self.style != BorderStyle::Solid || self.sweep.is_some()
    }
}

/// The style of a window's border, with the focus or without.
pub fn style(state: &State, rule: &WindowRule, active: bool) -> BorderStyle {
    let c = &state.config;
    if active { rule.border_style.unwrap_or(c.border_style) } else { rule.border_style_inactive.unwrap_or(c.border_style_inactive) }
}

fn sweep_mode(state: &State, rule: &WindowRule) -> Sweep {
    rule.sweep.unwrap_or(state.config.border_sweep)
}

/// What a window's border is drawn with now. `focused_at` is when it last took the focus.
pub fn of(state: &State, rule: &WindowRule, active: bool, focused_at: Duration) -> Fx {
    let style = style(state, rule, active);
    let turn = if style == BorderStyle::Turning { (state.fx_clock / TURN * 360.0 % 360.0) as f32 } else { 0.0 };
    let sweep = if active && state.moves() {
        match sweep_mode(state, rule) {
            Sweep::Off => None,
            Sweep::Focus => focus_sweep(state.start.elapsed().saturating_sub(focused_at).as_secs_f64() * state.config.animation_speed),
            Sweep::Loop => Some(((state.fx_clock / LOOP).fract() as f32, 1.0)),
        }
    } else {
        None
    };
    Fx { style, turn, sweep }
}

/// The light, `since` seconds after the window took the focus: once round, brightening at
/// the start and fading at the end. None once it has been round.
fn focus_sweep(since: f64) -> Option<(f32, f32)> {
    let p = since / SWEEP;
    if !(0.0..1.0).contains(&p) {
        return None;
    }
    let along = 1.0 - (1.0 - p).powi(2);
    let bright = (p / 0.12).min(1.0) * ((1.0 - p) / 0.3).min(1.0);
    Some((along as f32, bright as f32))
}

/// Whether anything set needs the effects' clock: a turning border or a looping light, in
/// the settings or a window's line. False costs nothing more each frame.
fn loops_set(state: &State) -> bool {
    let c = &state.config;
    let turning = |s: BorderStyle| s == BorderStyle::Turning;
    turning(c.border_style) || turning(c.border_style_inactive) || c.border_sweep == Sweep::Loop || c.rules.iter().any(|r| r.border_style.is_some_and(turning) || r.border_style_inactive.is_some_and(turning) || r.sweep == Some(Sweep::Loop))
}

/// Whether the effects that go on and on rest now, and why not when they run.
pub fn resting(state: &State) -> bool {
    !state.moves() || state.on_battery || state.lock.locked || state.last_input.elapsed() >= IDLE || !state.outputs.iter().any(|o| state.display_on(o)) || state.outputs.iter().any(|o| state.tiles(o).iter().any(|t| t.fullscreen && !t.hidden))
}

/// Move the effects on by `dt` seconds; true while one needs the next frame.
pub fn advance(state: &mut State, dt: f64) -> bool {
    let mut moving = false;
    if loops_set(state) && !resting(state) {
        state.fx_clock += dt * state.config.animation_speed;
        moving = true;
    }
    // The light going once round the window that just took the focus.
    if state.moves()
        && let Some(id) = state.layout.active_window()
        && let Some(w) = state.wins.get(&id)
        && sweep_mode(state, &w.rule) == Sweep::Focus
    {
        moving |= focus_sweep(state.start.elapsed().saturating_sub(w.focused_at).as_secs_f64() * state.config.animation_speed).is_some();
    }
    moving
}

/// Checked every two seconds, and only while something set would rest on battery.
pub fn check_power(state: &mut State) {
    let now = loops_set(state) && on_battery(Path::new("/sys/class/power_supply"));
    if std::mem::replace(&mut state.on_battery, now) != now {
        state.queue_redraw();
    }
}

/// Running on a battery: one is there, and no charger is plugged in.
fn on_battery(dir: &Path) -> bool {
    let Ok(entries) = std::fs::read_dir(dir) else { return false };
    let read = |p: &Path, f: &str| std::fs::read_to_string(p.join(f)).map(|s| s.trim().to_string()).unwrap_or_default();
    let (mut battery, mut mains) = (false, false);
    for e in entries.flatten() {
        let p = e.path();
        match read(&p, "type").as_str() {
            // Not a mouse's or a headset's battery: those say they aren't for the system.
            "Battery" if read(&p, "scope") != "Device" => battery |= read(&p, "present") != "0",
            "Mains" | "USB" => mains |= read(&p, "online") == "1",
            _ => {}
        }
    }
    battery && !mains
}

/// A second color for a gradient with none set: the first, turned round the color wheel a
/// little and a touch lighter.
pub fn partner(c: [u8; 3]) -> [u8; 3] {
    let [r, g, b] = c.map(|v| v as f32 / 255.0);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let (v, d) = (max, max - min);
    let s = if max > 0.0 { d / max } else { 0.0 };
    let h = if d == 0.0 {
        0.0
    } else if max == r {
        60.0 * (((g - b) / d).rem_euclid(6.0))
    } else if max == g {
        60.0 * ((b - r) / d + 2.0)
    } else {
        60.0 * ((r - g) / d + 4.0)
    };
    // A grey has no hue to turn: it runs to a lighter grey.
    let (h, s, v) = ((h + 55.0) % 360.0, s, (v + 0.18).min(1.0));
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match (h / 60.0) as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    [r, g, b].map(|v| ((v + m) * 255.0).round().clamp(0.0, 255.0) as u8)
}

/// Remember that someone is at the computer.
pub fn touched(state: &mut State) {
    state.last_input = Instant::now();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_focus_sweep_goes_once_round_and_stops() {
        assert!(focus_sweep(-0.1).is_none());
        let (start, dim) = focus_sweep(0.0).unwrap();
        assert_eq!((start, dim), (0.0, 0.0), "it starts at the top left, dark");
        let (mid, bright) = focus_sweep(SWEEP * 0.5).unwrap();
        assert!(mid > 0.5 && bright == 1.0);
        let (end, _) = focus_sweep(SWEEP * 0.999).unwrap();
        assert!(end > 0.99);
        assert!(focus_sweep(SWEEP).is_none());
    }

    #[test]
    fn a_partner_color_differs_and_greys_get_lighter() {
        let blue = [0x35, 0x84, 0xe4];
        assert_ne!(partner(blue), blue);
        let grey = partner([100, 100, 100]);
        assert!(grey[0] == grey[1] && grey[1] == grey[2] && grey[0] > 100);
        assert_eq!(partner([255, 255, 255]), [255, 255, 255]);
    }

    #[test]
    fn a_battery_without_a_charger_is_on_battery() {
        let dir = std::env::temp_dir().join(format!("softcore-power-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let supply = |name: &str, files: &[(&str, &str)]| {
            let p = dir.join(name);
            std::fs::create_dir_all(&p).unwrap();
            for (f, v) in files {
                std::fs::write(p.join(f), format!("{v}\n")).unwrap();
            }
        };
        assert!(!on_battery(&dir), "no folder: a desktop");
        supply("BAT0", &[("type", "Battery"), ("present", "1")]);
        supply("AC", &[("type", "Mains"), ("online", "0")]);
        assert!(on_battery(&dir));
        supply("AC", &[("type", "Mains"), ("online", "1")]);
        assert!(!on_battery(&dir));
        std::fs::remove_dir_all(dir.join("BAT0")).unwrap();
        std::fs::remove_dir_all(dir.join("AC")).unwrap();
        supply("hidpp_battery_0", &[("type", "Battery"), ("scope", "Device"), ("present", "1")]);
        assert!(!on_battery(&dir), "a mouse's battery is not the computer's");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
