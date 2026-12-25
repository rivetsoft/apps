//! Sharing a display or a window as video: a PipeWire stream that other programs (a browser
//! in a call, a recorder) read. Softcore draws each frame into memory and copies it into the
//! stream's buffers.
//!
//! A cast lives as long as the connection that asked for it (`softcore msg cast …`, or the
//! portal): when that closes, the cast stops, so nothing is ever left sharing by accident.

use std::cell::RefCell;
use std::io::Write;
use std::os::unix::net::UnixStream;
use std::rc::Rc;
use std::time::{Duration, Instant};

use pipewire as pw;
use pw::properties::properties;
use pw::spa;
use pw::spa::pod::Pod;
use pw::stream::{StreamFlags, StreamState};
use serde_json::json;
use smithay::backend::renderer::gles::GlesRenderer;
use smithay::reexports::calloop::generic::Generic;
use smithay::reexports::calloop::timer::{TimeoutAction, Timer};
use smithay::reexports::calloop::{Interest, Mode, PostAction, RegistrationToken};

use crate::capture::{Canvas, Source, read_back};
use crate::state::State;

/// At most this many frames a second.
const FRAME_GAP: Duration = Duration::from_millis(32);
/// And at least one a second, however still the source: a reader may not have been ready to
/// show the frame before, and it mustn't be left with nothing until something moves.
const KEEP_GAP: Duration = Duration::from_secs(1);

struct Pipewire {
    _main_loop: pw::main_loop::MainLoopRc,
    _context: pw::context::ContextRc,
    core: pw::core::CoreRc,
}

/// What the stream's callbacks tell the rest.
#[derive(Default)]
struct Shared {
    node_id: Option<u32>,
    streaming: bool,
    /// The size agreed with whoever is reading.
    size: Option<(u32, u32)>,
    /// The reader took RGBA rather than RGBx, so alpha has to say opaque.
    alpha: bool,
    failed: Option<String>,
}

pub struct Cast {
    pub id: u32,
    pub source: Source,
    pub cursor: bool,
    stream: pw::stream::StreamRc,
    _listener: pw::stream::StreamListener<()>,
    shared: Rc<RefCell<Shared>>,
    /// Who asked: told the stream's number once there is one, and watched for leaving.
    owner: Option<UnixStream>,
    _hangup: crate::state::Hangup,
    told: bool,
    /// The size last offered.
    offered: (u32, u32),
    last_frame: Instant,
    /// What the reader was last sent, kept on the GPU so the next frame draws only changes.
    canvas: Option<Canvas>,
    /// Frames sent, for each frame's number in its header.
    sent: u64,
}

#[derive(Default)]
pub struct Casts {
    pipewire: Option<Pipewire>,
    pub list: Vec<Cast>,
    next: u32,
    /// When casts next want a frame drawn (a change came sooner than they take one, or one is
    /// due to be sent again), so it comes even if nothing else happens.
    wake: Option<(RegistrationToken, Instant)>,
}

fn pod(value: spa::pod::Value) -> Vec<u8> {
    spa::pod::serialize::PodSerializer::serialize(std::io::Cursor::new(Vec::new()), &value).map(|r| r.0.into_inner()).unwrap_or_default()
}

/// The video Softcore can give: four bytes a pixel, at the source's own size.
fn format_pod(size: (u32, u32)) -> Vec<u8> {
    use spa::param::format::{FormatProperties, MediaSubtype, MediaType};
    use spa::param::video::VideoFormat;
    let rect = spa::utils::Rectangle { width: size.0, height: size.1 };
    pod(spa::pod::Value::Object(spa::pod::object!(
        spa::utils::SpaTypes::ObjectParamFormat,
        spa::param::ParamType::EnumFormat,
        spa::pod::property!(FormatProperties::MediaType, Id, MediaType::Video),
        spa::pod::property!(FormatProperties::MediaSubtype, Id, MediaSubtype::Raw),
        spa::pod::property!(FormatProperties::VideoFormat, Choice, Enum, Id, VideoFormat::RGBx, VideoFormat::RGBx, VideoFormat::RGBA),
        spa::pod::property!(FormatProperties::VideoSize, Rectangle, rect),
        spa::pod::property!(FormatProperties::VideoFramerate, Fraction, spa::utils::Fraction { num: 0, denom: 1 }),
        spa::pod::property!(FormatProperties::VideoMaxFramerate, Choice, Range, Fraction, spa::utils::Fraction { num: 30, denom: 1 }, spa::utils::Fraction { num: 1, denom: 1 }, spa::utils::Fraction { num: 60, denom: 1 }),
    )))
}

/// Each buffer carries a header with its frame's time and number. Recorders time frames by it:
/// without one, every frame has the same time and all but the first are taken as repeats.
fn header_pod() -> Vec<u8> {
    use spa::pod::{Property, PropertyFlags, Value};
    let prop = |key: u32, value: Value| Property { key, flags: PropertyFlags::empty(), value };
    pod(Value::Object(spa::pod::Object {
        type_: spa::utils::SpaTypes::ObjectParamMeta.as_raw(),
        id: spa::param::ParamType::Meta.as_raw(),
        properties: vec![
            prop(spa::sys::SPA_PARAM_META_type, Value::Id(spa::utils::Id(spa::sys::SPA_META_Header))),
            prop(spa::sys::SPA_PARAM_META_size, Value::Int(std::mem::size_of::<spa::sys::spa_meta_header>() as i32)),
        ],
    }))
}

/// Copies a frame into a buffer taken from the stream, with its header when the buffer has one.
///
/// # Safety
/// `raw` is a buffer this stream handed out and hasn't been given back yet.
unsafe fn fill(raw: *mut pw::sys::pw_buffer, rgba: &[u8], stride: u32, alpha: bool, seq: u64) -> bool {
    let b = unsafe { (*raw).buffer };
    if b.is_null() || unsafe { (*b).n_datas == 0 || (*b).datas.is_null() } {
        return false;
    }
    let data = unsafe { &mut *((*b).datas as *mut spa::buffer::Data) };
    let bytes = rgba.len();
    let Some(out) = data.data().filter(|o| o.len() >= bytes) else { return false };
    out[..bytes].copy_from_slice(rgba);
    if alpha {
        for px in out[..bytes].as_chunks_mut::<4>().0 {
            px[3] = 255;
        }
    }
    let chunk = data.chunk_mut();
    *chunk.offset_mut() = 0;
    *chunk.size_mut() = bytes as u32;
    *chunk.stride_mut() = stride as i32;
    let header = unsafe { spa::sys::spa_buffer_find_meta_data(b, spa::sys::SPA_META_Header, std::mem::size_of::<spa::sys::spa_meta_header>()) } as *mut spa::sys::spa_meta_header;
    if let Some(h) = unsafe { header.as_mut() } {
        let mut now = libc::timespec { tv_sec: 0, tv_nsec: 0 };
        unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut now) };
        h.flags = 0;
        h.offset = 0;
        h.pts = now.tv_sec * 1_000_000_000 + now.tv_nsec;
        h.dts_offset = 0;
        h.seq = seq;
    }
    true
}

/// What the stream asks of its reader once a format is agreed: the buffers, and a header on each.
fn agreed_params(size: (u32, u32)) -> [Vec<u8>; 2] {
    [buffers_pod(size), header_pod()]
}

/// The buffers frames are copied into: plain shared memory, one block, whole frames.
fn buffers_pod(size: (u32, u32)) -> Vec<u8> {
    use spa::pod::{Property, PropertyFlags, Value};
    let prop = |key: u32, value: Value| Property { key, flags: PropertyFlags::empty(), value };
    let stride = size.0 as i32 * 4;
    pod(Value::Object(spa::pod::Object {
        type_: spa::utils::SpaTypes::ObjectParamBuffers.as_raw(),
        id: spa::param::ParamType::Buffers.as_raw(),
        properties: vec![
            prop(spa::sys::SPA_PARAM_BUFFERS_buffers, Value::Int(4)),
            prop(spa::sys::SPA_PARAM_BUFFERS_blocks, Value::Int(1)),
            prop(spa::sys::SPA_PARAM_BUFFERS_size, Value::Int(stride * size.1 as i32)),
            prop(spa::sys::SPA_PARAM_BUFFERS_stride, Value::Int(stride)),
            prop(spa::sys::SPA_PARAM_BUFFERS_dataType, Value::Int(1 << spa::sys::SPA_DATA_MemFd)),
        ],
    }))
}

impl Casts {
    /// Reach PipeWire, once, and have its events handled with everything else's.
    fn pipewire(&mut self, state_handle: &smithay::reexports::calloop::LoopHandle<'static, State>) -> Result<&Pipewire, String> {
        if self.pipewire.is_none() {
            pw::init();
            let err = |e: pw::Error| format!("couldn't reach PipeWire: {e}");
            let main_loop = pw::main_loop::MainLoopRc::new(None).map_err(err)?;
            let context = pw::context::ContextRc::new(&main_loop, None).map_err(err)?;
            let core = context.connect_rc(None).map_err(err)?;
            let fd = main_loop.loop_().fd().try_clone_to_owned().map_err(|e| format!("couldn't reach PipeWire: {e}"))?;
            let pump = main_loop.clone();
            state_handle
                .insert_source(Generic::new(fd, Interest::READ, Mode::Level), move |_, _, _| {
                    pump.loop_().iterate(pw::loop_::Timeout::Finite(Duration::ZERO));
                    Ok(PostAction::Continue)
                })
                .map_err(|e| format!("couldn't reach PipeWire: {e}"))?;
            self.pipewire = Some(Pipewire { _main_loop: main_loop, _context: context, core });
        }
        Ok(self.pipewire.as_ref().unwrap())
    }
}

/// Start sharing. The asker is told `{"ok": {"id", "node_id"}}` once PipeWire has given the
/// stream a number, and the cast ends when the asker's connection does.
pub fn start(state: &mut State, source: Source, cursor: bool, owner: UnixStream) -> Result<(), (String, UnixStream)> {
    let Some(size) = state.source_size(&source).map(|s| (s.w as u32, s.h as u32)) else {
        return Err(("there is no such display or window to share".into(), owner));
    };
    let handle = state.handle.clone();
    let core = match state.casts.pipewire(&handle) {
        Ok(p) => p.core.clone(),
        Err(e) => return Err((e, owner)),
    };
    let made = (|| -> Result<_, pw::Error> {
        let stream = pw::stream::StreamRc::new(core, "softcore-screen-cast", properties! { *pw::keys::MEDIA_CLASS => "Video/Source", *pw::keys::MEDIA_ROLE => "Screen", *pw::keys::NODE_NAME => "softcore-screen-cast" })?;
        let shared = Rc::new(RefCell::new(Shared::default()));
        let (on_state, on_param) = (shared.clone(), shared.clone());
        let listener = stream
            .add_local_listener::<()>()
            .state_changed(move |stream, _, _, new| {
                let mut s = on_state.borrow_mut();
                match new {
                    StreamState::Paused => {
                        s.node_id = Some(stream.node_id());
                        s.streaming = false;
                    }
                    StreamState::Streaming => s.streaming = true,
                    StreamState::Error(e) => s.failed = Some(e),
                    _ => s.streaming = false,
                }
            })
            .param_changed(move |stream, _, id, param| {
                let Some(param) = param else { return };
                if id != spa::param::ParamType::Format.as_raw() {
                    return;
                }
                let mut info = spa::param::video::VideoInfoRaw::default();
                if info.parse(param).is_err() {
                    return;
                }
                let size = (info.size().width, info.size().height);
                let mut s = on_param.borrow_mut();
                s.size = Some(size);
                s.alpha = info.format() == spa::param::video::VideoFormat::RGBA;
                drop(s);
                let [buffers, header] = agreed_params(size);
                if let (Some(b), Some(h)) = (Pod::from_bytes(&buffers), Pod::from_bytes(&header)) {
                    let _ = stream.update_params(&mut [b, h]);
                }
            })
            .register()?;
        let bytes = format_pod(size);
        let mut params = [Pod::from_bytes(&bytes).expect("a format made here is a pod")];
        stream.connect(spa::utils::Direction::Output, None, StreamFlags::DRIVER | StreamFlags::MAP_BUFFERS, &mut params)?;
        Ok((stream, listener, shared))
    })();
    let (stream, listener, shared) = match made {
        Ok(m) => m,
        Err(e) => return Err((format!("couldn't start sharing: {e}"), owner)),
    };
    let _ = owner.set_nonblocking(true);
    state.casts.next += 1;
    let id = state.casts.next;
    let hangup = crate::state::Hangup::new(&state.handle, &owner);
    state.casts.list.push(Cast { id, source, cursor, stream, _listener: listener, shared, owner: Some(owner), _hangup: hangup, told: false, offered: size, last_frame: Instant::now() - FRAME_GAP, canvas: None, sent: 0 });
    state.queue_redraw();
    Ok(())
}

pub fn stop(state: &mut State, id: u32) -> bool {
    let before = state.casts.list.len();
    state.casts.list.retain(|c| c.id != id);
    before != state.casts.list.len()
}

pub fn list(state: &State) -> serde_json::Value {
    state
        .casts
        .list
        .iter()
        .map(|c| {
            let s = c.shared.borrow();
            let (kind, target) = match &c.source {
                Source::Output(n) => ("output", json!(n)),
                Source::Window(id) => ("window", json!(id)),
            };
            json!({"id": c.id, "kind": kind, "target": target, "node_id": s.node_id, "is_active": s.streaming, "cursor": c.cursor})
        })
        .collect()
}

/// Once round the loop: tell askers their stream's number, and end casts whose asker has
/// gone, whose source has gone, or that PipeWire gave up on.
pub fn refresh(state: &mut State) {
    if state.casts.list.is_empty() {
        return;
    }
    let mut wake = false;
    let mut list = std::mem::take(&mut state.casts.list);
    list.retain_mut(|c| {
        let shared = c.shared.borrow();
        if let Some(e) = &shared.failed {
            tracing::warn!("sharing stopped: {e}");
            return false;
        }
        if state.source_size(&c.source).is_none() {
            return false;
        }
        if let Some(owner) = &mut c.owner {
            if !c.told
                && let Some(node) = shared.node_id
            {
                c.told = true;
                let _ = writeln!(owner, "{}", json!({"ok": {"id": c.id, "node_id": node, "width": c.offered.0, "height": c.offered.1}}));
            }
            // Anything read is ignored; the end of the connection is the end of the cast.
            let mut byte = [0u8; 16];
            match std::io::Read::read(owner, &mut byte) {
                Ok(0) => return false,
                Err(e) if e.kind() != std::io::ErrorKind::WouldBlock => return false,
                _ => {}
            }
        }
        // Someone started reading: they need a first frame without waiting for a change.
        if shared.streaming && c.last_frame.elapsed() > Duration::from_secs(1) {
            wake = true;
        }
        true
    });
    state.casts.list = list;
    if wake {
        state.queue_redraw();
    }
}

/// After a frame is drawn: the next frame of each cast someone is reading.
pub fn after_draw(state: &mut State, renderer: &mut GlesRenderer) {
    if state.casts.list.is_empty() {
        return;
    }
    let mut list = std::mem::take(&mut state.casts.list);
    let mut owed: Option<Duration> = None;
    for c in &mut list {
        let (streaming, agreed, alpha) = {
            let s = c.shared.borrow();
            (s.streaming, s.size, s.alpha)
        };
        if !streaming {
            // Whoever reads next starts from a whole frame.
            c.canvas = None;
            continue;
        }
        let since = c.last_frame.elapsed();
        if since < FRAME_GAP {
            owed = Some(owed.map_or(FRAME_GAP - since, |o| o.min(FRAME_GAP - since)));
            continue;
        }
        if since >= KEEP_GAP {
            // Drawn whole, so it is sent whether or not anything changed.
            c.canvas = None;
        }
        let Some(size) = state.source_size(&c.source).map(|s| (s.w as u32, s.h as u32)) else { continue };
        if agreed != Some(size) {
            // The window was resized (or the display's mode changed): offer the new size and
            // carry on when the reader has taken it.
            if c.offered != size {
                c.offered = size;
                let bytes = format_pod(size);
                if let Some(p) = Pod::from_bytes(&bytes) {
                    let _ = c.stream.update_params(&mut [p]);
                }
            }
            continue;
        }
        // Drawn into the cast's own canvas, so an unchanged source sends nothing, and copied
        // from the GPU's pixels straight into the stream's buffer.
        let (stream, seq) = (&c.stream, c.sent);
        let sent = read_back(state, renderer, &c.source, c.cursor, false, Some(&mut c.canvas), |rgba, w, _| {
            // A buffer handed back is sent, so one is only taken with a frame to put in it.
            let raw = unsafe { stream.dequeue_raw_buffer() };
            if raw.is_null() {
                return false;
            }
            let filled = unsafe { fill(raw, rgba, w as u32 * 4, alpha, seq) };
            unsafe { stream.queue_raw_buffer(raw) };
            filled
        });
        match sent {
            Some(true) => {
                c.sent += 1;
                let _ = c.stream.trigger_process();
                c.last_frame = Instant::now();
            }
            // Drawn, but there was nowhere to put it: the next try draws it all again.
            Some(false) => {
                c.canvas = None;
                owed = Some(FRAME_GAP);
            }
            None => {}
        }
        let keep = KEEP_GAP.saturating_sub(c.last_frame.elapsed()).max(FRAME_GAP);
        owed = Some(owed.map_or(keep, |o| o.min(keep)));
    }
    state.casts.list = list;
    let Some(wait) = owed else { return };
    let due = Instant::now() + wait;
    if let Some((token, at)) = state.casts.wake {
        if at <= due {
            return;
        }
        state.handle.remove(token);
    }
    let timer = state.handle.insert_source(Timer::from_duration(wait), |_, _, state| {
        state.casts.wake = None;
        state.queue_redraw();
        TimeoutAction::Drop
    });
    state.casts.wake = timer.ok().map(|t| (t, due));
}

#[cfg(test)]
mod tests {
    use super::*;
    use spa::pod::Value;
    use spa::pod::deserialize::PodDeserializer;

    fn object(bytes: &[u8]) -> spa::pod::Object {
        match PodDeserializer::deserialize_any_from(bytes).expect("a pod").1 {
            Value::Object(o) => o,
            other => panic!("not an object: {other:?}"),
        }
    }

    fn header_asked(params: &[Vec<u8>]) -> bool {
        params.iter().map(|p| object(p)).any(|o| {
            o.type_ == spa::utils::SpaTypes::ObjectParamMeta.as_raw()
                && o.properties.iter().any(|p| p.key == spa::sys::SPA_PARAM_META_type && matches!(p.value, Value::Id(spa::utils::Id(id)) if id == spa::sys::SPA_META_Header))
                && o.properties.iter().any(|p| p.key == spa::sys::SPA_PARAM_META_size && matches!(p.value, Value::Int(n) if n as usize == std::mem::size_of::<spa::sys::spa_meta_header>()))
        })
    }

    #[test]
    fn every_buffer_is_asked_to_carry_a_header() {
        assert!(header_asked(&agreed_params((640, 400))));
    }

    /// A buffer as PipeWire hands one out: one block of memory and a header.
    struct Fake {
        chunk: spa::sys::spa_chunk,
        data: spa::sys::spa_data,
        header: spa::sys::spa_meta_header,
        meta: spa::sys::spa_meta,
        buffer: spa::sys::spa_buffer,
        pw: pw::sys::pw_buffer,
    }

    impl Fake {
        fn new(pixels: &mut [u8]) -> Box<Fake> {
            // SAFETY: plain C structs, for which all zeroes is a valid value.
            let mut f: Box<Fake> = Box::new(unsafe { std::mem::zeroed() });
            f.data.type_ = spa::sys::SPA_DATA_MemPtr;
            f.data.maxsize = pixels.len() as u32;
            f.data.data = pixels.as_mut_ptr().cast();
            f.data.chunk = &mut f.chunk;
            f.meta = spa::sys::spa_meta { type_: spa::sys::SPA_META_Header, size: std::mem::size_of::<spa::sys::spa_meta_header>() as u32, data: (&mut f.header as *mut spa::sys::spa_meta_header).cast() };
            f.buffer = spa::sys::spa_buffer { n_metas: 1, n_datas: 1, metas: &mut f.meta, datas: &mut f.data };
            f.pw.buffer = &mut f.buffer;
            f
        }
    }

    #[test]
    fn each_frame_has_its_own_time_and_number() {
        let (w, h) = (4u32, 2u32);
        let rgba = vec![7u8; (w * h * 4) as usize];
        let mut pixels = vec![0u8; rgba.len()];
        let mut f = Fake::new(&mut pixels);
        let mut seen = Vec::new();
        for seq in 0..3 {
            assert!(unsafe { fill(&mut f.pw, &rgba, w * 4, false, seq) });
            seen.push((f.header.pts, f.header.seq));
            std::thread::sleep(Duration::from_millis(2));
        }
        assert_eq!(seen.iter().map(|s| s.1).collect::<Vec<_>>(), [0, 1, 2]);
        assert!(seen[0].0 > 0, "a frame's time is the monotonic clock's, never zero");
        assert!(seen.windows(2).all(|p| p[1].0 > p[0].0), "times must move forward: {seen:?}");
        assert_eq!((f.chunk.size, f.chunk.stride), (rgba.len() as u32, (w * 4) as i32));
        drop(f);
        assert_eq!(pixels, rgba);
    }
}
