//! Sticky, slow and bounce keys, which xkbcommon leaves to the compositor. Each key from a
//! keyboard goes through here before Softcore and the focused app see it, and comes out as
//! the presses and releases they should see instead.
//!
//! - Sticky keys: a modifier pressed and let go alone stays down for the next key, and is let
//!   go after it; pressed twice it stays down until it's pressed again. Softcore's bindings
//!   see it as held, so shortcuts work one key at a time.
//! - Slow keys: a press counts once the key has been held `slow_keys_delay`; one let go
//!   sooner never happened.
//! - Bounce keys: a press of a key within `bounce_keys_delay` of letting it go is ignored.

use std::collections::HashMap;

use crate::config::Config;

/// Shift, Ctrl, Alt and Super, left and right, as xkb numbers them (evdev's codes plus 8).
const MODIFIERS: [u32; 8] = [50, 62, 37, 105, 64, 108, 133, 134];

pub fn is_modifier(code: u32) -> bool {
    MODIFIERS.contains(&code)
}

/// What Softcore and the app are told.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Out {
    Press(u32),
    Release(u32),
}

#[derive(Default)]
pub struct Access {
    pub sticky: bool,
    /// Milliseconds a key is held before it counts; None: off.
    pub slow: Option<u64>,
    /// Milliseconds after letting go a key's next press is ignored; None: off.
    pub bounce: Option<u64>,
    /// Modifiers sticky keys holds down after they were let go, and whether each is locked.
    held: Vec<(u32, bool)>,
    /// Modifiers down now, and whether each is still alone (no other key since it went down).
    mods_down: Vec<(u32, bool)>,
    /// Other keys down now.
    keys_down: Vec<u32>,
    /// Locked modifiers pressed again: let go of when this press is.
    unlocking: Vec<u32>,
    /// Keys whose press was dropped or kept back: their release is dropped too.
    eaten: Vec<u32>,
    /// Slow keys: keys down, waiting for the delay, and since when.
    waiting: Vec<(u32, u64)>,
    /// When each key was last let go.
    released: HashMap<u32, u64>,
}

impl Access {
    /// Take the settings; what to let go of when sticky keys was turned off with modifiers held.
    pub fn configure(&mut self, c: &Config) -> Vec<Out> {
        self.slow = c.slow_keys.then_some(c.slow_keys_delay as u64);
        self.bounce = c.bounce_keys.then_some(c.bounce_keys_delay as u64);
        self.sticky = c.sticky_keys;
        if self.sticky {
            return Vec::new();
        }
        self.unlocking.clear();
        self.held.drain(..).map(|(m, _)| Out::Release(m)).collect()
    }

    /// Whether any is on, so keys need to go through here.
    pub fn any(&self) -> bool {
        self.sticky || self.slow.is_some() || self.bounce.is_some() || !self.held.is_empty() || !self.waiting.is_empty()
    }

    /// A key went down or up at `now` (milliseconds).
    pub fn key(&mut self, code: u32, pressed: bool, now: u64) -> Vec<Out> {
        if !pressed {
            if let Some(i) = self.eaten.iter().position(|k| *k == code) {
                self.eaten.remove(i);
                return Vec::new();
            }
            if let Some(i) = self.waiting.iter().position(|(k, _)| *k == code) {
                // Let go before it counted.
                self.waiting.remove(i);
                return Vec::new();
            }
            self.released.insert(code, now);
            return self.sticky_release(code);
        }
        if let Some(delay) = self.bounce
            && self.released.get(&code).is_some_and(|t| now.saturating_sub(*t) < delay)
        {
            self.eaten.push(code);
            return Vec::new();
        }
        if self.slow.is_some() {
            self.waiting.retain(|(k, _)| *k != code);
            self.waiting.push((code, now));
            return Vec::new();
        }
        self.sticky_press(code)
    }

    /// A slow key's wait may be over: its press, if it's still down and has been long enough.
    pub fn due(&mut self, code: u32, now: u64) -> Vec<Out> {
        let delay = self.slow.unwrap_or(0);
        match self.waiting.iter().position(|(k, t)| *k == code && now.saturating_sub(*t) >= delay) {
            Some(i) => {
                self.waiting.remove(i);
                self.sticky_press(code)
            }
            None => Vec::new(),
        }
    }

    fn sticky_press(&mut self, code: u32) -> Vec<Out> {
        if !self.sticky {
            return vec![Out::Press(code)];
        }
        if !is_modifier(code) {
            for m in &mut self.mods_down {
                m.1 = false;
            }
            self.keys_down.retain(|k| *k != code);
            self.keys_down.push(code);
            return vec![Out::Press(code)];
        }
        if let Some(i) = self.held.iter().position(|(m, _)| *m == code) {
            // Held already, so this press isn't passed on: the second locks, the third unlocks.
            if self.held[i].1 {
                self.held.remove(i);
                self.unlocking.push(code);
            } else {
                self.held[i].1 = true;
                self.eaten.push(code);
            }
            return Vec::new();
        }
        // Two modifiers together are a shortcut, not two taps.
        for m in &mut self.mods_down {
            m.1 = false;
        }
        let alone = self.keys_down.is_empty();
        self.mods_down.retain(|(m, _)| *m != code);
        self.mods_down.push((code, alone));
        vec![Out::Press(code)]
    }

    fn sticky_release(&mut self, code: u32) -> Vec<Out> {
        if let Some(i) = self.unlocking.iter().position(|k| *k == code) {
            self.unlocking.remove(i);
            return vec![Out::Release(code)];
        }
        if !self.sticky {
            return vec![Out::Release(code)];
        }
        if let Some(i) = self.mods_down.iter().position(|(m, _)| *m == code) {
            let (_, alone) = self.mods_down.remove(i);
            if alone {
                // Let go alone: it stays down for the next key.
                self.held.push((code, false));
                return Vec::new();
            }
            return vec![Out::Release(code)];
        }
        self.keys_down.retain(|k| *k != code);
        let mut out = vec![Out::Release(code)];
        if self.keys_down.is_empty() {
            // The key they were held for is done: latched ones go, locked ones stay.
            self.held.retain(|(m, locked)| {
                if !locked {
                    out.push(Out::Release(*m));
                }
                *locked
            });
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Out::{Press, Release};

    const SHIFT: u32 = 50;
    const CTRL: u32 = 37;
    const A: u32 = 38;
    const B: u32 = 56;

    fn sticky() -> Access {
        Access { sticky: true, ..Default::default() }
    }

    #[test]
    fn off_passes_everything_on() {
        let mut a = Access::default();
        assert_eq!(a.key(SHIFT, true, 0), vec![Press(SHIFT)]);
        assert_eq!(a.key(SHIFT, false, 5), vec![Release(SHIFT)]);
        assert_eq!(a.key(A, true, 6), vec![Press(A)]);
        assert!(!a.any());
    }

    #[test]
    fn a_modifier_tapped_alone_latches_for_the_next_key() {
        let mut a = sticky();
        assert_eq!(a.key(SHIFT, true, 0), vec![Press(SHIFT)]);
        assert_eq!(a.key(SHIFT, false, 10), vec![], "Shift stays down");
        assert_eq!(a.key(A, true, 20), vec![Press(A)]);
        assert_eq!(a.key(A, false, 30), vec![Release(A), Release(SHIFT)], "and goes after the key");
        // The next key is plain.
        assert_eq!(a.key(B, true, 40), vec![Press(B)]);
        assert_eq!(a.key(B, false, 50), vec![Release(B)]);
    }

    #[test]
    fn modifiers_latch_together_for_a_shortcut() {
        let mut a = sticky();
        a.key(CTRL, true, 0);
        a.key(CTRL, false, 1);
        a.key(SHIFT, true, 2);
        a.key(SHIFT, false, 3);
        assert_eq!(a.key(A, true, 4), vec![Press(A)]);
        assert_eq!(a.key(A, false, 5), vec![Release(A), Release(CTRL), Release(SHIFT)]);
    }

    #[test]
    fn a_modifier_held_through_a_key_is_an_ordinary_shortcut() {
        let mut a = sticky();
        assert_eq!(a.key(CTRL, true, 0), vec![Press(CTRL)]);
        assert_eq!(a.key(A, true, 1), vec![Press(A)]);
        assert_eq!(a.key(A, false, 2), vec![Release(A)]);
        assert_eq!(a.key(CTRL, false, 3), vec![Release(CTRL)], "not latched");
        assert_eq!(a.key(B, true, 4), vec![Press(B)]);
    }

    #[test]
    fn pressed_twice_it_locks_until_pressed_again() {
        let mut a = sticky();
        a.key(SHIFT, true, 0);
        a.key(SHIFT, false, 1);
        assert_eq!(a.key(SHIFT, true, 2), vec![], "locked");
        assert_eq!(a.key(SHIFT, false, 3), vec![]);
        for t in [10, 20] {
            assert_eq!(a.key(A, true, t), vec![Press(A)]);
            assert_eq!(a.key(A, false, t + 1), vec![Release(A)], "still held");
        }
        assert_eq!(a.key(SHIFT, true, 30), vec![], "unlocking");
        assert_eq!(a.key(SHIFT, false, 31), vec![Release(SHIFT)]);
        assert_eq!(a.key(A, true, 40), vec![Press(A)]);
        assert_eq!(a.key(A, false, 41), vec![Release(A)]);
    }

    #[test]
    fn turning_sticky_keys_off_lets_go_of_held_modifiers() {
        let mut a = sticky();
        a.key(SHIFT, true, 0);
        a.key(SHIFT, false, 1);
        let c = Config::default();
        assert_eq!(a.configure(&c), vec![Release(SHIFT)]);
        assert!(!a.any());
    }

    #[test]
    fn a_slow_key_let_go_too_soon_is_dropped() {
        let mut a = Access { slow: Some(300), ..Default::default() };
        assert_eq!(a.key(A, true, 0), vec![]);
        assert_eq!(a.due(A, 100), vec![], "not yet");
        assert_eq!(a.key(A, false, 200), vec![]);
        assert_eq!(a.due(A, 300), vec![], "the timer finds nothing");
    }

    #[test]
    fn a_slow_key_held_long_enough_counts() {
        let mut a = Access { slow: Some(300), ..Default::default() };
        assert_eq!(a.key(A, true, 0), vec![]);
        assert_eq!(a.due(A, 300), vec![Press(A)]);
        assert_eq!(a.key(A, false, 500), vec![Release(A)]);
    }

    #[test]
    fn a_bounce_is_ignored_and_a_later_press_is_not() {
        let mut a = Access { bounce: Some(300), ..Default::default() };
        assert_eq!(a.key(A, true, 0), vec![Press(A)]);
        assert_eq!(a.key(A, false, 50), vec![Release(A)]);
        assert_eq!(a.key(A, true, 100), vec![], "bounced");
        assert_eq!(a.key(A, false, 120), vec![], "and its release with it");
        // Another key isn't held up.
        assert_eq!(a.key(B, true, 130), vec![Press(B)]);
        assert_eq!(a.key(A, true, 500), vec![Press(A)], "long enough after");
    }

    #[test]
    fn slow_and_sticky_work_together() {
        let mut a = Access { sticky: true, slow: Some(300), ..Default::default() };
        a.key(SHIFT, true, 0);
        assert_eq!(a.due(SHIFT, 300), vec![Press(SHIFT)]);
        assert_eq!(a.key(SHIFT, false, 400), vec![]);
        a.key(A, true, 500);
        assert_eq!(a.due(A, 800), vec![Press(A)]);
        assert_eq!(a.key(A, false, 900), vec![Release(A), Release(SHIFT)]);
    }
}
