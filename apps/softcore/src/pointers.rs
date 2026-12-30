//! Mice and touchpads as the settings say, set on each device as it's plugged in and again when
//! the settings file changes.

use smithay::reexports::input::{AccelProfile, ClickMethod, Device, DeviceCapability, ScrollMethod};

use crate::config::{Accel, ClickBy, Config};

/// What the settings ask of one device. None: the device's own.
#[derive(Debug, PartialEq)]
struct Wanted {
    speed: f64,
    accel: Option<Accel>,
    natural_scroll: bool,
    left_handed: bool,
}

fn wanted(c: &Config, touchpad: bool) -> Wanted {
    let (speed, accel) = if touchpad { (c.touchpad_speed, c.touchpad_accel) } else { (c.mouse_speed, c.mouse_accel) };
    let natural_scroll = if touchpad { c.natural_scroll } else { c.mouse_natural_scroll.unwrap_or(c.natural_scroll) };
    Wanted { speed: speed.clamp(-1.0, 1.0), accel, natural_scroll, left_handed: c.left_handed }
}

/// A touchpad is what taps; anything else that moves a pointer is taken as a mouse.
fn is_touchpad(device: &Device) -> bool {
    device.config_tap_finger_count() > 0
}

/// Set a device as the settings say. What it can't do it refuses, and that is left as it is.
pub fn apply(device: &mut Device, c: &Config) {
    if !device.has_capability(DeviceCapability::Pointer) {
        return;
    }
    let touchpad = is_touchpad(device);
    let w = wanted(c, touchpad);
    if device.config_accel_is_available() {
        let profile = match w.accel {
            Some(Accel::Adaptive) => Some(AccelProfile::Adaptive),
            Some(Accel::Flat) => Some(AccelProfile::Flat),
            None => device.config_accel_default_profile(),
        };
        if let Some(p) = profile {
            let _ = device.config_accel_set_profile(p);
        }
        let _ = device.config_accel_set_speed(w.speed);
    }
    let _ = device.config_scroll_set_natural_scroll_enabled(w.natural_scroll);
    let _ = device.config_left_handed_set(w.left_handed);
    if !touchpad {
        return;
    }
    let _ = device.config_tap_set_enabled(c.tap_to_click);
    let _ = device.config_tap_set_drag_enabled(c.tap_and_drag);
    if device.config_dwt_is_available() {
        let _ = device.config_dwt_set_enabled(c.disable_while_typing);
    }
    let click = match c.click_method {
        ClickBy::Areas => Some(ClickMethod::ButtonAreas),
        ClickBy::Fingers => Some(ClickMethod::Clickfinger),
        ClickBy::Default => device.config_click_default_method(),
    };
    if let Some(m) = click {
        let _ = device.config_click_set_method(m);
    }
    let scroll = if c.edge_scroll { ScrollMethod::Edge } else { ScrollMethod::TwoFinger };
    let _ = device.config_scroll_set_method(scroll);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mouse_and_a_touchpad_are_set_apart() {
        let c = Config::from_text("natural_scroll=true\nmouse_natural_scroll=off\nmouse_speed=-0.5\ntouchpad_speed=0.25\nmouse_accel=flat\n");
        assert_eq!(wanted(&c, false), Wanted { speed: -0.5, accel: Some(Accel::Flat), natural_scroll: false, left_handed: false });
        assert_eq!(wanted(&c, true), Wanted { speed: 0.25, accel: None, natural_scroll: true, left_handed: false });
    }

    #[test]
    fn a_mouse_scrolls_as_the_touchpad_until_told() {
        let c = Config::from_text("natural_scroll=true\n");
        assert!(wanted(&c, false).natural_scroll);
    }
}
