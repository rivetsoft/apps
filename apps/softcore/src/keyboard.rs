//! The keyboard beyond its keymap: Num Lock, the lock lights, and a layout kept for each window.

use std::collections::HashMap;
use std::hash::Hash;

use smithay::input::keyboard::{Layout, LedState};
use smithay::reexports::input::{DeviceCapability, Led};
use smithay::reexports::wayland_server::Resource;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;

use crate::state::State;

pub struct Layouts<W = WlSurface> {
    kept: HashMap<W, Layout>,
    typing: Option<W>,
}

impl<W> Default for Layouts<W> {
    fn default() -> Self {
        Layouts { kept: HashMap::new(), typing: None }
    }
}

impl<W: Clone + Eq + Hash> Layouts<W> {
    /// Forget each window's layout, as when the list of layouts changes, but not which window
    /// is being typed in.
    pub fn forget(&mut self) {
        self.kept.clear();
    }

    /// The keyboard goes from the window it was in, typing in `now`, to `to`. Gives the layout
    /// `to` was left in, the first one for a new window.
    fn turn(&mut self, to: W, now: Layout) -> Option<Layout> {
        if self.typing.as_ref() == Some(&to) {
            return None;
        }
        if let Some(from) = self.typing.replace(to.clone()) {
            self.kept.insert(from, now);
        }
        Some(self.kept.get(&to).copied().unwrap_or(Layout(0)))
    }
}

impl State {
    pub fn set_num_lock(&mut self, on: bool) {
        let Some(keyboard) = self.seat.get_keyboard() else { return };
        let mut mods = keyboard.modifier_state();
        if mods.num_lock != on {
            mods.num_lock = on;
            keyboard.set_modifier_state(mods);
            // The window being typed in keeps its own copy, which is only told on request.
            keyboard.advertise_modifier_state(self);
            self.show_leds();
        }
    }

    /// Light the keyboards' lock lights as the keyboard's state is.
    pub fn show_leds(&mut self) {
        let Some(keyboard) = self.seat.get_keyboard() else { return };
        self.light(keyboard.led_state());
    }

    pub fn light(&mut self, state: LedState) {
        let mut leds = Led::empty();
        for (on, led) in [(state.num, Led::NUMLOCK), (state.caps, Led::CAPSLOCK), (state.scroll, Led::SCROLLLOCK)] {
            if on == Some(true) {
                leds |= led;
            }
        }
        for d in self.input_devices.iter_mut().filter(|d| d.has_capability(DeviceCapability::Keyboard)) {
            d.led_update(leds);
        }
    }

    /// The keyboard's focus moved: with a layout for each window, put that window's in. Done
    /// once the move is over, as the keyboard is in use while it's being told.
    pub fn follow_keyboard_layout(&mut self, to: Option<WlSurface>) {
        let Some(to) = to else { return };
        // Followed with the setting off too, so the window it's turned on in is known.
        if !self.config.layout_per_window {
            self.layouts.forget();
            self.layouts.typing = Some(to);
            return;
        }
        self.handle.insert_idle(move |state| {
            let Some(keyboard) = state.seat.get_keyboard() else { return };
            state.layouts.kept.retain(|w, _| w.is_alive());
            let now = keyboard.with_xkb_state(state, |context| context.xkb().lock().unwrap().active_layout());
            if let Some(layout) = state.layouts.turn(to, now)
                && layout != now
            {
                keyboard.with_xkb_state(state, |mut context| context.set_layout(layout));
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_window_keeps_its_layout() {
        let mut l: Layouts<u8> = Layouts::default();
        assert_eq!(l.turn(1, Layout(0)), Some(Layout(0)));
        // Switched to the second layout in window 1, then off to a new one.
        assert_eq!(l.turn(2, Layout(1)), Some(Layout(0)));
        assert_eq!(l.turn(1, Layout(0)), Some(Layout(1)));
        assert_eq!(l.turn(1, Layout(1)), None);
        // The list of layouts changed: every window starts on the first again.
        l.forget();
        assert_eq!(l.turn(2, Layout(1)), Some(Layout(0)));
        assert_eq!(l.turn(1, Layout(0)), Some(Layout(1)));
    }

    #[test]
    fn num_lock_goes_on_and_off() {
        let event_loop = smithay::reexports::calloop::EventLoop::try_new().unwrap();
        let mut state = State::new(smithay::reexports::wayland_server::Display::new().unwrap(), event_loop.handle(), event_loop.get_signal(), true, crate::config::Config::default());
        for on in [true, false] {
            state.set_num_lock(on);
            assert_eq!(state.seat.get_keyboard().unwrap().modifier_state().num_lock, on);
        }
    }
}
