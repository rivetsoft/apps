//! Recording sound through PipeWire, with no user interface, by running PipeWire's own tools:
//! `pw-record` for each track and `pw-dump` for the devices. Nothing links PipeWire, so building
//! needs no PipeWire headers, and a computer without PipeWire says so in words instead of failing
//! to start.
//!
//! - [`Recorder`] records tracks at once: the default microphone ([`Source::Microphone`]) and what
//!   the computer plays ([`Source::Output`], the output's monitor, taken before its volume, so it
//!   records with the speakers muted). Each is a 16 kHz mono WAV file kept whole to the last
//!   few seconds, with its levels for meters and its sound for a live transcript.
//! - [`devices`] lists the microphones and outputs, by the names PipeWire knows them by.
//! - [`wav`] writes and repairs the files.
//!
//! Every call that waits (starting, stopping, listing) is meant for a thread of the caller's.

pub mod devices;
pub mod record;
pub mod streams;
pub mod wav;

pub use devices::{Device, Devices, devices};
pub use record::{Format, Level, Recorder, Source, Track, TrackState};
pub use streams::{Stream, list as streams, parse as parse_streams};

/// The rate tracks are recorded at: what whisper.cpp and the transcription services take.
pub const RATE: u32 = 16_000;

/// Whether PipeWire's tools are here.
pub fn available() -> bool {
    which("pw-record").is_some()
}

/// A program on PATH.
pub(crate) fn which(name: &str) -> Option<std::path::PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).map(|d| d.join(name)).find(|p| p.is_file())
}
