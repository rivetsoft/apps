//! wlr-gamma-control: night light programs (wlsunset, gammastep) set a display's gamma ramp.
//! One program at a time has each display; a second is told it failed.
//!
//! The ramp goes into the display hardware's color tables under the display's color profile:
//! the ramp first, on the picture as it is sent, then the profile, with its calibration
//! curves last (`color::kms::plan_with`). A display showing HDR takes no ramp, because a ramp
//! made for SDR would bend PQ's brightness curve instead of tinting it, and a program holding
//! one is told it failed when the display turns HDR. The ramp comes off when its program
//! quits or lets go, and with Softcore's color tables when it switches TTY or quits.

use std::os::fd::OwnedFd;
use std::os::unix::fs::FileExt;

use serde_json::{Value, json};
use smithay::output::Output;
use smithay::reexports::wayland_protocols_wlr::gamma_control::v1::server::zwlr_gamma_control_manager_v1::{self, ZwlrGammaControlManagerV1};
use smithay::reexports::wayland_protocols_wlr::gamma_control::v1::server::zwlr_gamma_control_v1::{self, ZwlrGammaControlV1};
use smithay::reexports::wayland_server::backend::ClientId;
use smithay::reexports::wayland_server::{Client, DataInit, DisplayHandle, New, Resource};
use smithay::wayland::{Dispatch2, GlobalDispatch2};

use crate::color::kms::Ramp;
use crate::state::State;

#[derive(Default)]
pub struct Gamma {
    controls: Vec<Control>,
}

struct Control {
    obj: ZwlrGammaControlV1,
    output: String,
    size: usize,
    /// The program's name, for `softcore msg outputs`.
    program: String,
    ramp: Option<Ramp>,
}

pub struct Global;
pub struct ManagerData;
pub struct ControlData;

pub fn init(dh: &DisplayHandle) {
    dh.create_global::<State, ZwlrGammaControlManagerV1, _>(1, Global);
}

impl GlobalDispatch2<ZwlrGammaControlManagerV1, State> for Global {
    fn can_view(&self, client: &Client) -> bool {
        crate::sandbox::trusted(client)
    }

    fn bind(&self, _: &mut State, _: &DisplayHandle, _: &Client, resource: New<ZwlrGammaControlManagerV1>, data_init: &mut DataInit<'_, State>) {
        data_init.init(resource, ManagerData);
    }
}

fn program(state: &State, client: &Client) -> String {
    client.get_credentials(&state.dh).ok().and_then(|c| std::fs::read_to_string(format!("/proc/{}/comm", c.pid)).ok()).map(|c| c.trim_end().to_string()).unwrap_or_default()
}

impl Dispatch2<ZwlrGammaControlManagerV1, State> for ManagerData {
    fn request(&self, state: &mut State, client: &Client, _: &ZwlrGammaControlManagerV1, request: zwlr_gamma_control_manager_v1::Request, _: &DisplayHandle, data_init: &mut DataInit<'_, State>) {
        if let zwlr_gamma_control_manager_v1::Request::GetGammaControl { id, output } = request {
            let obj = data_init.init(id, ControlData);
            let name = Output::from_resource(&output).map(|o| o.name());
            let size = name.as_deref().and_then(|n| state.backend.as_ref()?.gamma_size(n));
            match (name, size) {
                (Some(name), Some(size)) if !state.gamma.controls.iter().any(|c| c.output == name) => {
                    obj.gamma_size(size as u32);
                    let program = program(state, client);
                    state.gamma.controls.push(Control { obj, output: name, size, program, ramp: None });
                }
                _ => obj.failed(),
            }
        }
    }
}

/// The ramps in a gamma table: `size` u16s of red, then green, then blue, in the machine's byte
/// order. Err(true) when the table is too short, Err(false) when it couldn't be read.
fn read_table(fd: OwnedFd, size: usize) -> Result<Ramp, bool> {
    let file = std::fs::File::from(fd);
    let mut bytes = vec![0u8; size * 6];
    file.read_exact_at(&mut bytes, 0).map_err(|e| e.kind() == std::io::ErrorKind::UnexpectedEof)?;
    let values: Vec<u16> = bytes.as_chunks::<2>().0.iter().map(|b| u16::from_ne_bytes(*b)).collect();
    Ok([0, 1, 2].map(|c| values[c * size..(c + 1) * size].to_vec()))
}

/// Let go of a control: its ramp comes off the display.
fn drop_control(state: &mut State, i: usize) {
    let c = state.gamma.controls.remove(i);
    if c.ramp.is_some()
        && let Some(backend) = state.backend.as_mut()
    {
        if let Err(e) = backend.set_gamma(&c.output, None) {
            tracing::debug!("{}: the gamma ramp didn't come off: {e}", c.output);
        }
        // The tables reach the display with the next frame, whether or not anything moves.
        state.queue_redraw();
    }
}

impl Dispatch2<ZwlrGammaControlV1, State> for ControlData {
    fn request(&self, state: &mut State, _: &Client, resource: &ZwlrGammaControlV1, request: zwlr_gamma_control_v1::Request, _: &DisplayHandle, _: &mut DataInit<'_, State>) {
        let zwlr_gamma_control_v1::Request::SetGamma { fd } = request else { return };
        // One that failed already is no longer listed, and has nothing to set.
        let Some(i) = state.gamma.controls.iter().position(|c| c.obj == *resource) else { return };
        let (output, size) = (state.gamma.controls[i].output.clone(), state.gamma.controls[i].size);
        let ramp = match read_table(fd, size) {
            Ok(r) => r,
            Err(short) => {
                drop_control(state, i);
                if short {
                    resource.post_error(zwlr_gamma_control_v1::Error::InvalidGamma, format!("the gamma table holds fewer than 3 × {size} entries"));
                } else {
                    resource.failed();
                }
                return;
            }
        };
        let result = match state.backend.as_mut() {
            Some(b) => b.set_gamma(&output, Some(ramp.clone())),
            None => Err("no display".into()),
        };
        state.queue_redraw();
        match result {
            Ok(()) => state.gamma.controls[i].ramp = Some(ramp),
            Err(e) => {
                tracing::warn!("{output}: the gamma ramp wasn't applied: {e}");
                state.gamma.controls[i].ramp = None;
                drop_control(state, i);
                resource.failed();
            }
        }
    }

    fn destroyed(&self, state: &mut State, _: ClientId, resource: &ZwlrGammaControlV1) {
        if let Some(i) = state.gamma.controls.iter().position(|c| c.obj == *resource) {
            drop_control(state, i);
        }
    }
}

/// After every batch of events: a program whose display went away, turned HDR or changed
/// its table's size is told its control failed.
pub fn refresh(state: &mut State) {
    let mut i = 0;
    while i < state.gamma.controls.len() {
        let c = &state.gamma.controls[i];
        let size = state.backend.as_ref().and_then(|b| b.gamma_size(&c.output));
        if size == Some(c.size) {
            i += 1;
            continue;
        }
        let obj = c.obj.clone();
        drop_control(state, i);
        obj.failed();
    }
}

/// Which program has a display's gamma, and what full white comes out as (red, green and
/// blue, 0 to 1), for `softcore msg outputs`. Null while none has it.
pub fn json(state: &State, output: &str) -> Value {
    let Some(c) = state.gamma.controls.iter().find(|c| c.output == output) else { return Value::Null };
    let white = c.ramp.as_ref().map(|r| r.each_ref().map(|ch| (ch.last().copied().unwrap_or(65535) as f64 / 65535.0 * 1000.0).round() / 1000.0));
    json!({"program": c.program, "size": c.size, "set": c.ramp.is_some(), "white": white})
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn a_table_is_three_ramps_read_from_the_start() {
        let mut f = tempfile_in_memory();
        let values: Vec<u16> = (0..12).collect();
        f.write_all(&values.iter().flat_map(|v| v.to_ne_bytes()).collect::<Vec<u8>>()).unwrap();
        // The file's offset is at its end now; the table is read from the start all the same.
        let ramp = read_table(OwnedFd::from(f.try_clone().unwrap()), 4).unwrap();
        assert_eq!(ramp, [vec![0, 1, 2, 3], vec![4, 5, 6, 7], vec![8, 9, 10, 11]]);
        assert_eq!(read_table(OwnedFd::from(f), 5), Err(true));
    }

    fn tempfile_in_memory() -> std::fs::File {
        let path = std::env::temp_dir().join(format!("softcore-gamma-test-{}", std::process::id()));
        let f = std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(true).open(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        f
    }
}
