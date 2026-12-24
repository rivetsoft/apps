//! How things move to their places: a spring. With `spring` on it is a little loose, so a
//! column, a workspace or the overview goes a touch past its place and settles back; off, it
//! is stiff enough not to, and things ease in. Worked out exactly for each frame's time rather
//! than stepped, so it moves the same at 60 Hz, 144 Hz or after a dropped frame.

use softcore_settings::SpringStrength;

/// How loose the spring is: under 1 it goes past its place before it settles, 1 never does.
const SOFT: f64 = 0.78;
const MEDIUM: f64 = 0.62;
const BOUNCY: f64 = 0.45;
const PLAIN: f64 = 1.0;

/// How quick it is, in radians a second, at an `animation_speed` of 1.
const QUICK: f64 = 21.0;

/// A spring's tension and looseness.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spring {
    omega: f64,
    zeta: f64,
}

impl Spring {
    /// The spring things slide on: `speed` as `animation_speed` says (0: no sliding at all).
    pub fn new(speed: f64, bounce: Option<SpringStrength>) -> Spring {
        let zeta = match bounce {
            Some(SpringStrength::Soft) => SOFT,
            Some(SpringStrength::Medium) => MEDIUM,
            Some(SpringStrength::Bouncy) => BOUNCY,
            None => PLAIN,
        };
        Spring { omega: QUICK * speed.max(0.0), zeta }
    }

    /// A spring of its own looseness, `omega` radians a second.
    pub const fn with(omega: f64, zeta: f64) -> Spring {
        Spring { omega, zeta }
    }

    pub fn instant(&self) -> bool {
        self.omega <= 0.0
    }

    /// Move `x`, how far something is from its place, and `v`, how fast it is going, on by
    /// `dt` seconds.
    pub fn step(&self, x: &mut f64, v: &mut f64, dt: f64) {
        if self.instant() {
            (*x, *v) = (0.0, 0.0);
            return;
        }
        let (w, z, t) = (self.omega, self.zeta, dt.max(0.0));
        let (x0, v0) = (*x, *v);
        let decay = (-z * w * t).exp();
        if z < 1.0 {
            let wd = w * (1.0 - z * z).sqrt();
            let (s, c) = (wd * t).sin_cos();
            *x = decay * (x0 * c + (v0 + z * w * x0) / wd * s);
            *v = decay * (v0 * c - (w * w * x0 + z * w * v0) / wd * s);
        } else {
            let b = v0 + w * x0;
            *x = decay * (x0 + b * t);
            *v = decay * (v0 - w * b * t);
        }
    }

    /// How far along something is `t` seconds after setting off from rest: 0 to 1, a little
    /// past 1 on the way with a loose spring.
    pub fn along(&self, t: f64) -> f64 {
        let (mut x, mut v) = (1.0, 0.0);
        self.step(&mut x, &mut v, t);
        1.0 - x
    }
}

/// Move `now` towards `to` on `spring` by `dt` seconds, `v` its speed. True while it is
/// still on its way: further than `near` from its place, or going faster than `near` a frame.
pub fn towards(spring: &Spring, now: &mut f64, v: &mut f64, to: f64, dt: f64, near: f64) -> bool {
    let mut x = *now - to;
    spring.step(&mut x, v, dt);
    if x.abs() < near && v.abs() < near * 60.0 {
        (*now, *v) = (to, 0.0);
        false
    } else {
        *now = to + x;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where something is after `secs`, stepped at `hz`.
    fn run(s: &Spring, hz: f64, secs: f64) -> (f64, f64) {
        let (mut x, mut v, mut peak) = (100.0, 0.0, 0.0f64);
        let n = (secs * hz).round() as usize;
        for _ in 0..n {
            s.step(&mut x, &mut v, 1.0 / hz);
            peak = peak.min(x);
        }
        (x, -peak)
    }

    #[test]
    fn it_moves_the_same_at_any_refresh_rate() {
        let s = Spring::new(1.0, Some(SpringStrength::Soft));
        let (a, _) = run(&s, 60.0, 0.25);
        let (b, _) = run(&s, 144.0, 0.25);
        let (c, _) = run(&s, 240.0, 0.25);
        assert!((a - b).abs() < 1e-9 && (b - c).abs() < 1e-9, "{a} {b} {c}");
    }

    #[test]
    fn bouncy_goes_a_little_past_and_plain_does_not() {
        let (_, over) = run(&Spring::new(1.0, Some(SpringStrength::Soft)), 144.0, 1.0);
        assert!(over > 0.5 && over < 4.0, "{over}% past");
        let (_, over) = run(&Spring::new(1.0, None), 144.0, 1.0);
        assert!(over <= 1e-9, "{over}% past");
    }

    #[test]
    fn stronger_springs_go_further_past() {
        let over = |how| run(&Spring::new(1.0, Some(how)), 144.0, 1.5).1;
        let (soft, medium, bouncy) = (over(SpringStrength::Soft), over(SpringStrength::Medium), over(SpringStrength::Bouncy));
        assert!(soft < 4.0 && medium > 6.0 && medium < 12.0 && bouncy > 17.0, "{soft} {medium} {bouncy}");
    }

    #[test]
    fn it_settles_within_six_tenths_of_a_second() {
        for bounce in [Some(SpringStrength::Soft), None] {
            let s = Spring::new(1.0, bounce);
            let (mut now, mut v, mut t) = (0.0, 0.0, 0.0);
            while towards(&s, &mut now, &mut v, 1000.0, 1.0 / 60.0, 0.5) {
                t += 1.0 / 60.0;
            }
            assert!(t < 0.6, "{bounce:?}: {t}s");
            assert_eq!(now, 1000.0);
        }
    }

    #[test]
    fn every_strength_settles_at_any_frame_rate_without_running_away() {
        for bounce in [None, Some(SpringStrength::Soft), Some(SpringStrength::Medium), Some(SpringStrength::Bouncy)] {
            let s = Spring::new(1.0, bounce);
            // From a slide of 1000 points, and from a flick at its place, stepped at 1000 Hz,
            // 144 Hz, 60 Hz and the longest frame a slide is given (0.1 s).
            for (from, flick) in [(0.0, 0.0), (1000.0, 8000.0)] {
                for dt in [0.001, 1.0 / 144.0, 1.0 / 60.0, 0.1] {
                    let (mut now, mut v, mut t, mut far) = (from, flick, 0.0, 0.0f64);
                    while towards(&s, &mut now, &mut v, 1000.0, dt, 0.5) {
                        t += dt;
                        far = far.max((now - 1000.0).abs());
                        assert!(t < 1.0, "{bounce:?} at {dt}s frames: still going after {t}s");
                    }
                    assert_eq!(now, 1000.0);
                    assert!(far < 1000.0, "{bounce:?} at {dt}s frames: {far} from its place");
                }
            }
        }
    }

    #[test]
    fn speed_zero_is_there_at_once() {
        let (mut now, mut v) = (0.0, 5.0);
        assert!(!towards(&Spring::new(0.0, Some(SpringStrength::Soft)), &mut now, &mut v, 300.0, 0.001, 0.5));
        assert_eq!((now, v), (300.0, 0.0));
    }
}
