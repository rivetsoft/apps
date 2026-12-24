//! Sharing a display or a window as video, where Softcore has no PipeWire stream to share it
//! through (everywhere but Linux, for now: the pipewire crate doesn't build on FreeBSD). Every
//! ask is answered, and refused.

use std::os::unix::net::UnixStream;

use smithay::backend::renderer::gles::GlesRenderer;

use crate::capture::Source;
use crate::state::State;

pub struct Cast {
    pub source: Source,
}

#[derive(Default)]
pub struct Casts {
    pub list: Vec<Cast>,
}

pub fn start(_: &mut State, _: Source, _: bool, owner: UnixStream) -> Result<(), (String, UnixStream)> {
    Err(("screen sharing needs PipeWire, which Softcore uses only on Linux for now".into(), owner))
}

pub fn stop(_: &mut State, _: u32) -> bool {
    false
}

pub fn list(_: &State) -> serde_json::Value {
    serde_json::Value::Array(Vec::new())
}

pub fn refresh(_: &mut State) {}

pub fn after_draw(_: &mut State, _: &mut GlesRenderer) {}
