//! A drawing tablet's pad: the buttons, rings and strips on the tablet itself, beside the pen.
//! The app with the keyboard gets them (tablet-v2's zwp_tablet_pad_v2), told which tablet the
//! pad belongs to: libinput puts a tablet's pen and its pad in one device group, and a pad
//! found before its tablet is matched once the tablet shows up. Each group of buttons, rings
//! and strips says which of its modes it is in before the first thing it sends in a new one.

use smithay::backend::input::InputTime;
use smithay::input::tablet::{TabletDescriptor, TabletSeatTrait};
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::utils::SERIAL_COUNTER;
use smithay::wayland::tablet_manager::{PadAxisSource, TabletPadDescriptor, TabletPadGroupDescriptor, TabletPadHandle};

use crate::state::State;

/// A pad Softcore knows of, and the tablet it belongs to.
pub struct Pad {
    pub handle: TabletPadHandle,
    /// The device group it shares with its tablet: libinput's, or the debug tablet's name.
    pub group: String,
}

/// What a pad did.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PadInput {
    Button(u32, bool),
    /// A ring turned to an angle in degrees, or let go of.
    Ring(u32, Option<f64>, PadAxisSource),
    /// A finger on a strip, from 0 to 1, or let go of.
    Strip(u32, Option<f64>, PadAxisSource),
}

impl State {
    /// A tablet is there: it is the tablet of the pads in its device group.
    pub fn tablet_added(&mut self, tablet: &TabletDescriptor, group: String) {
        self.tablet_groups.retain(|(g, _)| *g != group);
        self.tablet_groups.push((group.clone(), tablet.clone()));
        if let Some(t) = self.seat.tablet_seat().get_tablet(tablet) {
            for pad in self.pads.iter().filter(|p| p.group == group) {
                pad.handle.set_tablet(Some(&t));
            }
        }
        self.pads_follow_keyboard();
    }

    /// A pad is there: every app hears of it, and it belongs to the tablet in its device group.
    pub fn pad_added(&mut self, desc: TabletPadDescriptor, group: String) -> TabletPadHandle {
        self.pad_removed(&desc);
        let tablets = self.seat.tablet_seat();
        let tablet = self.tablet_groups.iter().find(|(g, _)| *g == group).and_then(|(_, t)| tablets.get_tablet(t));
        let handle = tablets.add_wp_pad(&self.dh.clone(), &desc, tablet.as_ref());
        self.pads.push(Pad { handle: handle.clone(), group });
        self.pads_follow_keyboard();
        handle
    }

    pub fn pad_removed(&mut self, desc: &TabletPadDescriptor) {
        self.pads.retain(|p| p.handle.descriptor() != *desc);
        self.seat.tablet_seat().remove_pad(desc);
    }

    /// The pads go to the surface with the keyboard. An app that bound the tablets since, or
    /// whose tablet showed up since, hears them enter now.
    pub fn pads_follow_keyboard(&mut self) {
        let focus: Option<WlSurface> = self.seat.get_keyboard().and_then(|k| k.current_focus());
        self.pads_follow(focus.as_ref());
    }

    /// The pads go to `focus`, which has the keyboard now.
    pub fn pads_follow(&mut self, focus: Option<&WlSurface>) {
        let time = self.start.elapsed().as_millis() as u32;
        for pad in &self.pads {
            pad.handle.set_focus(focus, SERIAL_COUNTER.next_serial(), time);
        }
    }

    /// The pad did something, in `mode` of the group `group` it belongs to (when the pad says).
    pub fn pad_input(&mut self, handle: &TabletPadHandle, input: PadInput, mode: Option<(usize, u32)>, time: InputTime) {
        self.pads_follow_keyboard();
        let ms = time.millis();
        if let Some((group, mode)) = mode {
            handle.mode_switch(ms, SERIAL_COUNTER.next_serial(), group, mode);
        }
        match input {
            PadInput::Button(n, pressed) => handle.button(ms, n, pressed),
            PadInput::Ring(n, angle, source) => handle.ring(ms, n, angle, source),
            PadInput::Strip(n, position, source) => handle.strip(ms, n, position, source),
        }
    }

    /// The pad called `name` for `softcore msg debug pad`, made the first time: four buttons,
    /// a ring and a strip in two groups, on the tablet of the same name (made too if it isn't
    /// there yet).
    pub fn debug_pad(&mut self, name: &str) -> TabletPadHandle {
        if let Some(p) = self.pads.iter().find(|p| p.group == name) {
            return p.handle.clone();
        }
        let tablet = TabletDescriptor { name: name.to_string(), usb_id: None, syspath: None };
        let tablets = self.seat.tablet_seat();
        if tablets.get_tablet(&tablet).is_none() {
            tablets.add_wp_tablet(&self.dh.clone(), &tablet);
        }
        self.tablet_added(&tablet, name.to_string());
        let desc =
            TabletPadDescriptor { name: format!("{name} Pad"), syspath: None, buttons: 4, groups: vec![TabletPadGroupDescriptor { buttons: vec![0, 1], rings: vec![0], strips: Vec::new(), modes: 3 }, TabletPadGroupDescriptor { buttons: vec![2, 3], rings: Vec::new(), strips: vec![0], modes: 0 }] };
        self.pad_added(desc, name.to_string())
    }
}

/// A pad libinput found, as the protocol describes it.
pub fn describe(device: &smithay::reexports::input::Device) -> TabletPadDescriptor {
    let count = |n: i32| n.max(0) as u32;
    let (buttons, rings, strips) = (count(device.tablet_pad_number_of_buttons()), count(device.tablet_pad_number_of_rings()), count(device.tablet_pad_number_of_strips()));
    let groups = (0..count(device.tablet_pad_number_of_mode_groups()))
        .filter_map(|i| device.tablet_pad_mode_group(i))
        .map(|g| TabletPadGroupDescriptor { buttons: (0..buttons).filter(|b| g.has_button(*b)).collect(), rings: (0..rings).filter(|r| g.has_ring(*r)).collect(), strips: (0..strips).filter(|s| g.has_strip(*s)).collect(), modes: g.number_of_modes() })
        .collect();
    TabletPadDescriptor { name: device.name().to_string(), syspath: smithay::backend::input::Device::syspath(device), buttons, groups }
}

/// A libinput device's group, the same for a tablet's pen and its pad.
pub fn group_of(device: &smithay::reexports::input::Device) -> String {
    use smithay::reexports::input::AsRaw;
    format!("libinput-{:x}", device.device_group().as_raw() as usize)
}

/// What libinput's pad event says, as `PadInput`, with its group and mode.
pub fn from_libinput(event: &smithay::reexports::input::event::TabletPadEvent) -> Option<(PadInput, (usize, u32))> {
    use smithay::reexports::input::event::TabletPadEvent as E;
    use smithay::reexports::input::event::tablet_pad::{ButtonState, RingAxisSource, StripAxisSource, TabletPadEventTrait};
    let (input, mode, group) = match event {
        E::Button(e) => (PadInput::Button(e.button_number(), e.button_state() == ButtonState::Pressed), e.mode(), e.mode_group()),
        E::Ring(e) => {
            let source = if e.source() == RingAxisSource::Finger { PadAxisSource::Finger } else { PadAxisSource::Unknown };
            (PadInput::Ring(e.number(), Some(e.position()).filter(|p| *p >= 0.0), source), e.mode(), e.mode_group())
        }
        E::Strip(e) => {
            let source = if e.source() == StripAxisSource::Finger { PadAxisSource::Finger } else { PadAxisSource::Unknown };
            (PadInput::Strip(e.number(), Some(e.position()).filter(|p| *p >= 0.0), source), e.mode(), e.mode_group())
        }
        _ => return None,
    };
    Some((input, (group.index() as usize, mode)))
}
