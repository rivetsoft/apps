//! wlr-output-power-management: wlopm, wayvnc and idle daemons turn displays off and on
//! (DPMS). `softcore msg action power-off-monitors` and `power-on-monitors` do the same for
//! every display, and any key, pointer movement or click turns every display back on. Each
//! program holding a display's control is told whenever its display turns off or on,
//! whoever did it. A display stays off when it's unplugged and plugged in again (some go to
//! sleep that way) until something turns it on.

use smithay::output::Output;
use smithay::reexports::wayland_protocols_wlr::output_power_management::v1::server::zwlr_output_power_manager_v1::{self, ZwlrOutputPowerManagerV1};
use smithay::reexports::wayland_protocols_wlr::output_power_management::v1::server::zwlr_output_power_v1::{self, Mode, ZwlrOutputPowerV1};
use smithay::reexports::wayland_server::backend::ClientId;
use smithay::reexports::wayland_server::{Client, DataInit, DisplayHandle, New, Resource, WEnum};
use smithay::wayland::{Dispatch2, GlobalDispatch2};

use crate::state::State;

#[derive(Default)]
pub struct OutputPower {
    /// The displays turned off, by name.
    off: Vec<String>,
    /// Each control, its display and what it was last told.
    controls: Vec<(ZwlrOutputPowerV1, String, bool)>,
}

impl OutputPower {
    pub fn is_on(&self, name: &str) -> bool {
        !self.off.iter().any(|n| n == name)
    }

    pub fn any_off(&self) -> bool {
        !self.off.is_empty()
    }
}

pub struct Global;
pub struct ManagerData;
pub struct PowerData;

pub fn init(dh: &DisplayHandle) {
    dh.create_global::<State, ZwlrOutputPowerManagerV1, _>(1, Global);
}

/// Turn one display, or every display (`None`), off or on.
pub fn set(state: &mut State, name: Option<&str>, on: bool) {
    let names: Vec<String> = match name {
        Some(n) => vec![n.to_string()],
        None if on => std::mem::take(&mut state.output_power.off),
        None => state.outputs.iter().map(|o| o.name()).collect(),
    };
    for n in names {
        let p = &mut state.output_power;
        if on {
            p.off.retain(|o| *o != n);
        } else if p.is_on(&n) {
            p.off.push(n);
        }
    }
    state.queue_redraw();
}

impl GlobalDispatch2<ZwlrOutputPowerManagerV1, State> for Global {
    fn can_view(&self, client: &Client) -> bool {
        crate::sandbox::trusted(client)
    }

    fn bind(&self, _: &mut State, _: &DisplayHandle, _: &Client, resource: New<ZwlrOutputPowerManagerV1>, data_init: &mut DataInit<'_, State>) {
        data_init.init(resource, ManagerData);
    }
}

fn mode(on: bool) -> Mode {
    if on { Mode::On } else { Mode::Off }
}

impl Dispatch2<ZwlrOutputPowerManagerV1, State> for ManagerData {
    fn request(&self, state: &mut State, _: &Client, _: &ZwlrOutputPowerManagerV1, request: zwlr_output_power_manager_v1::Request, _: &DisplayHandle, data_init: &mut DataInit<'_, State>) {
        if let zwlr_output_power_manager_v1::Request::GetOutputPower { id, output } = request {
            let obj = data_init.init(id, PowerData);
            match Output::from_resource(&output).map(|o| o.name()).filter(|n| state.outputs.iter().any(|o| o.name() == *n)) {
                Some(name) => {
                    let on = state.output_power.is_on(&name);
                    obj.mode(mode(on));
                    state.output_power.controls.push((obj, name, on));
                }
                None => obj.failed(),
            }
        }
    }
}

impl Dispatch2<ZwlrOutputPowerV1, State> for PowerData {
    fn request(&self, state: &mut State, _: &Client, resource: &ZwlrOutputPowerV1, request: zwlr_output_power_v1::Request, _: &DisplayHandle, _: &mut DataInit<'_, State>) {
        let zwlr_output_power_v1::Request::SetMode { mode } = request else { return };
        let Some(name) = state.output_power.controls.iter().find(|c| c.0 == *resource).map(|c| c.1.clone()) else { return };
        match mode {
            WEnum::Value(m) => set(state, Some(&name), m == Mode::On),
            WEnum::Unknown(v) => resource.post_error(zwlr_output_power_v1::Error::InvalidMode, format!("{v} isn't a power mode")),
        }
    }

    fn destroyed(&self, state: &mut State, _: ClientId, resource: &ZwlrOutputPowerV1) {
        state.output_power.controls.retain(|c| c.0 != *resource);
    }
}

/// After every batch of events: tell each control its display's mode when it changed, and
/// that it failed when its display went away.
pub fn refresh(state: &mut State) {
    let outputs: Vec<String> = state.outputs.iter().map(|o| o.name()).collect();
    let p = &mut state.output_power;
    p.controls.retain_mut(|(obj, name, told)| {
        if !outputs.contains(name) {
            obj.failed();
            return false;
        }
        let on = !p.off.contains(name);
        if on != *told {
            obj.mode(mode(on));
            *told = on;
        }
        true
    });
}
