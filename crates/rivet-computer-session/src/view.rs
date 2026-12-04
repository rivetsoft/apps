//! The live view: the screen as pictures of what changed, for a person watching it through Rivet
//! Cloud, and their clicks and keys back. "rivet-computer-session view" runs until its standard
//! input ends, or nothing comes on it for [QUIET]. It opens no port: it speaks only through its
//! standard input and output, which the computer's provider carries.
//!
//! Standard output is a line of JSON for each message, followed by as many bytes as its "bytes"
//! says. First {"size": [w, h], "started": seconds or null}, then a frame each time the screen
//! changes, at most [FPS] a second: {"frame": n, "x", "y", "w", "h", "full"} and a PNG of that
//! part of the screen. An input that fails is {"error": sentence}.
//!
//! Standard input is a line of JSON for each event: {"do": "ping"} (the viewer is still there),
//! "full" (send the whole screen, for a viewer that just came), and the person's input: "move",
//! "down", "up", "click", "scroll", "type" and "key" ([act]).
//!
//! Where the computer's provider carries only text out of it, it sets RIVET_COMPUTER_PIPE to
//! "base64": each message, its line and its bytes together, is then written as one line of
//! base64, which the provider turns back into what's described above.
//!
//! Frames come from the compositor's ext-image-copy-capture, which holds a frame back until
//! something on the screen changed and says what did, so a still screen costs nothing to watch.

use std::io::{BufRead, Write};
use std::os::fd::{AsFd, AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_buffer, wl_output, wl_registry, wl_shm, wl_shm_pool};
use wayland_client::{Connection, Dispatch, QueueHandle, WEnum, delegate_noop};
use wayland_protocols::ext::image_capture_source::v1::client::ext_image_capture_source_v1::ExtImageCaptureSourceV1;
use wayland_protocols::ext::image_capture_source::v1::client::ext_output_image_capture_source_manager_v1::ExtOutputImageCaptureSourceManagerV1;
use wayland_protocols::ext::image_copy_capture::v1::client::ext_image_copy_capture_frame_v1::{self, ExtImageCopyCaptureFrameV1};
use wayland_protocols::ext::image_copy_capture::v1::client::ext_image_copy_capture_manager_v1::{self, ExtImageCopyCaptureManagerV1};
use wayland_protocols::ext::image_copy_capture::v1::client::ext_image_copy_capture_session_v1::{self, ExtImageCopyCaptureSessionV1};

use crate::input::Live;
use crate::keys;
use crate::session::{self, Session};

/// The most frames a second. Enough to follow typing and a pointer; each one is drawn in
/// software in the computer, so more would cost the computer more than it shows.
pub const FPS: u64 = 8;
/// With no line on standard input for this long, the viewer is gone and the view ends. The
/// server sends a ping every few seconds.
pub const QUIET: Duration = Duration::from_secs(30);

#[derive(Default)]
struct Capture {
    size: Option<(u32, u32)>,
    formats: Vec<wl_shm::Format>,
    done: bool,
    stopped: bool,
    damage: Vec<(i32, i32, i32, i32)>,
    ready: bool,
    failed: bool,
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Capture {
    fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}

impl Dispatch<ExtImageCopyCaptureSessionV1, ()> for Capture {
    fn event(state: &mut Self, _: &ExtImageCopyCaptureSessionV1, event: ext_image_copy_capture_session_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match event {
            ext_image_copy_capture_session_v1::Event::BufferSize { width, height } => state.size = Some((width, height)),
            ext_image_copy_capture_session_v1::Event::ShmFormat { format: WEnum::Value(f) } => state.formats.push(f),
            ext_image_copy_capture_session_v1::Event::Done => state.done = true,
            ext_image_copy_capture_session_v1::Event::Stopped => state.stopped = true,
            _ => {}
        }
    }
}

impl Dispatch<ExtImageCopyCaptureFrameV1, ()> for Capture {
    fn event(state: &mut Self, _: &ExtImageCopyCaptureFrameV1, event: ext_image_copy_capture_frame_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match event {
            ext_image_copy_capture_frame_v1::Event::Damage { x, y, width, height } => state.damage.push((x, y, width, height)),
            ext_image_copy_capture_frame_v1::Event::Ready => state.ready = true,
            ext_image_copy_capture_frame_v1::Event::Failed { .. } => state.failed = true,
            _ => {}
        }
    }
}

delegate_noop!(Capture: ignore wl_output::WlOutput);
delegate_noop!(Capture: ignore wl_shm::WlShm);
delegate_noop!(Capture: wl_shm_pool::WlShmPool);
delegate_noop!(Capture: ignore wl_buffer::WlBuffer);
delegate_noop!(Capture: ExtOutputImageCaptureSourceManagerV1);
delegate_noop!(Capture: ExtImageCaptureSourceV1);
delegate_noop!(Capture: ExtImageCopyCaptureManagerV1);

/// Memory the compositor copies the screen into, shared through a file only this program and
/// the compositor hold.
struct Shared {
    fd: OwnedFd,
    ptr: *mut u8,
    len: usize,
}

impl Shared {
    fn new(len: usize) -> Result<Shared, String> {
        let fd = unsafe { libc::memfd_create(c"rivet-computer-view".as_ptr(), libc::MFD_CLOEXEC) };
        if fd < 0 {
            return Err(std::io::Error::last_os_error().to_string());
        }
        let fd = unsafe { OwnedFd::from_raw_fd(fd) };
        if unsafe { libc::ftruncate(fd.as_raw_fd(), len as libc::off_t) } != 0 {
            return Err(std::io::Error::last_os_error().to_string());
        }
        let ptr = unsafe { libc::mmap(std::ptr::null_mut(), len, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_SHARED, fd.as_raw_fd(), 0) };
        if ptr == libc::MAP_FAILED {
            return Err(std::io::Error::last_os_error().to_string());
        }
        Ok(Shared { fd, ptr: ptr.cast(), len })
    }

    fn bytes(&self) -> &[u8] {
        unsafe { std::slice::from_raw_parts(self.ptr, self.len) }
    }
}

impl Drop for Shared {
    fn drop(&mut self) {
        unsafe { libc::munmap(self.ptr.cast(), self.len) };
    }
}

/// The last whole screen, as the compositor wrote it: four bytes a pixel, blue first.
struct Screen {
    pixels: Vec<u8>,
    w: u32,
    h: u32,
}

type Out = Arc<Mutex<std::io::Stdout>>;

/// Whether each message goes out as a line of base64, for a provider that carries only text.
static TEXT: LazyLock<bool> = LazyLock::new(|| std::env::var("RIVET_COMPUTER_PIPE").is_ok_and(|v| v == "base64"));

/// One message as it's written: its line of JSON, then its bytes.
fn message(mut head: Value, bytes: &[u8]) -> Vec<u8> {
    head["bytes"] = json!(bytes.len());
    let mut m = format!("{head}\n").into_bytes();
    m.extend_from_slice(bytes);
    m
}

pub fn base64(bytes: &[u8]) -> String {
    const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = (chunk[0] as u32) << 16 | (*chunk.get(1).unwrap_or(&0) as u32) << 8 | *chunk.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            out.push(if i <= chunk.len() { B64[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    out
}

/// Writes one message. A viewer that's gone ends the view.
fn send(out: &Out, head: Value, bytes: &[u8]) {
    let mut m = message(head, bytes);
    if *TEXT {
        m = format!("{}\n", base64(&m)).into_bytes();
    }
    let mut o = out.lock().unwrap_or_else(|e| e.into_inner());
    if o.write_all(&m).and_then(|_| o.flush()).is_err() {
        std::process::exit(0);
    }
}

/// A part of the screen as a PNG, from pixels four bytes each, blue first, w to a row.
pub fn png(pixels: &[u8], w: u32, (x, y, pw, ph): (u32, u32, u32, u32)) -> Result<Vec<u8>, String> {
    let mut rgb = Vec::with_capacity((pw * ph * 3) as usize);
    for row in y..y + ph {
        let start = ((row * w + x) * 4) as usize;
        for px in pixels[start..start + (pw * 4) as usize].as_chunks::<4>().0 {
            rgb.extend_from_slice(&[px[2], px[1], px[0]]);
        }
    }
    let mut bytes = Vec::new();
    let mut e = png::Encoder::new(&mut bytes, pw, ph);
    e.set_color(png::ColorType::Rgb);
    e.set_depth(png::BitDepth::Eight);
    e.set_compression(png::Compression::Fast);
    e.write_header().and_then(|mut w| w.write_image_data(&rgb)).map_err(|e| e.to_string())?;
    Ok(bytes)
}

/// The one rectangle that holds every damaged one, inside the screen.
pub fn bounds(damage: &[(i32, i32, i32, i32)], w: u32, h: u32) -> Option<(u32, u32, u32, u32)> {
    let (w, h) = (w as i32, h as i32);
    let mut found: Option<(i32, i32, i32, i32)> = None;
    for &(x, y, dw, dh) in damage {
        let (x0, y0, x1, y1) = (x.clamp(0, w), y.clamp(0, h), (x + dw).clamp(0, w), (y + dh).clamp(0, h));
        if x1 <= x0 || y1 <= y0 {
            continue;
        }
        found = Some(match found {
            None => (x0, y0, x1, y1),
            Some((a, b, c, d)) => (a.min(x0), b.min(y0), c.max(x1), d.max(y1)),
        });
    }
    found.map(|(x0, y0, x1, y1)| (x0 as u32, y0 as u32, (x1 - x0) as u32, (y1 - y0) as u32))
}

/// Carries out one line of the viewer's input. Errors are sentences, sent back to the viewer.
pub fn act(live: &mut Option<Live>, wayland: &Path, e: &Value) -> Result<(), String> {
    let num = |k: &str| e.get(k).and_then(Value::as_i64).ok_or_else(|| format!("{k} needs to be a whole number."));
    let what = e.get("do").and_then(Value::as_str).unwrap_or_default();
    if !matches!(what, "move" | "down" | "up" | "click" | "scroll" | "type" | "key") {
        return Err(format!("The view doesn't know {what}."));
    }
    if live.is_none() {
        *live = Some(Live::connect(wayland)?);
    }
    let l = live.as_mut().expect("just connected");
    let button = e.get("button").and_then(Value::as_str).unwrap_or("left");
    match what {
        "move" => l.move_to(num("x")?, num("y")?),
        "down" | "up" => l.button(num("x")?, num("y")?, button, what == "down"),
        "click" => {
            for _ in 0..e.get("count").and_then(Value::as_u64).unwrap_or(1).clamp(1, 3) {
                l.button(num("x")?, num("y")?, button, true)?;
                l.button(num("x")?, num("y")?, button, false)?;
            }
            Ok(())
        }
        "scroll" => l.scroll(num("x")?, num("y")?, e.get("down").and_then(Value::as_i64).unwrap_or(0) as i32, e.get("right").and_then(Value::as_i64).unwrap_or(0) as i32),
        "type" => l.keys(&keys::typed(e.get("text").and_then(Value::as_str).unwrap_or_default())?),
        _ => l.keys(&keys::combos(e.get("keys").and_then(Value::as_str).unwrap_or_default())?),
    }
}

/// Runs the view until the viewer goes.
pub fn view(s: &Session, started: Option<f64>) -> Result<(), String> {
    let out: Out = Arc::new(Mutex::new(std::io::stdout()));
    let last: Arc<Mutex<Option<Screen>>> = Arc::default();
    let heard = Arc::new(Mutex::new(Instant::now()));
    send(&out, json!({ "size": [s.size.0, s.size.1], "started": started }), &[]);
    {
        let (out, last, heard, wayland) = (out.clone(), last.clone(), heard.clone(), s.wayland.clone());
        std::thread::spawn(move || {
            let mut live = None;
            for line in std::io::stdin().lock().lines() {
                let Ok(line) = line else { break };
                *heard.lock().unwrap_or_else(|e| e.into_inner()) = Instant::now();
                let Ok(e) = serde_json::from_str::<Value>(&line) else { continue };
                match e.get("do").and_then(Value::as_str) {
                    Some("ping") => {}
                    Some("full") => {
                        let held = last.lock().unwrap_or_else(|e| e.into_inner());
                        if let Some(sc) = held.as_ref()
                            && let Ok(bytes) = png(&sc.pixels, sc.w, (0, 0, sc.w, sc.h))
                        {
                            send(&out, json!({ "frame": 0, "x": 0, "y": 0, "w": sc.w, "h": sc.h, "full": true }), &bytes);
                        }
                    }
                    _ => {
                        if let Err(why) = act(&mut live, &wayland, &e) {
                            send(&out, json!({ "error": why }), &[]);
                        }
                    }
                }
            }
            std::process::exit(0);
        });
    }
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_secs(2));
            // Someone watching keeps the screen from stopping for being unused.
            session::touch();
            if heard.lock().unwrap_or_else(|e| e.into_inner()).elapsed() > QUIET {
                std::process::exit(0);
            }
        }
    });
    capture(s, &out, &last)
}

fn capture(s: &Session, out: &Out, last: &Mutex<Option<Screen>>) -> Result<(), String> {
    let stream = UnixStream::connect(&s.wayland).map_err(|e| format!("The screen didn't answer ({e})."))?;
    let conn = Connection::from_socket(stream).map_err(|e| e.to_string())?;
    let (globals, mut queue) = registry_queue_init::<Capture>(&conn).map_err(|e| e.to_string())?;
    let qh = queue.handle();
    let output = globals.bind::<wl_output::WlOutput, _, _>(&qh, 1..=4, ()).map_err(|_| "The screen has no display.".to_string())?;
    let shm = globals.bind::<wl_shm::WlShm, _, _>(&qh, 1..=1, ()).map_err(|_| "The screen can't share memory.".to_string())?;
    let cant = "This screen can't be watched: its compositor doesn't hand out pictures of it.";
    let sources = globals.bind::<ExtOutputImageCaptureSourceManagerV1, _, _>(&qh, 1..=1, ()).map_err(|_| cant.to_string())?;
    let copier = globals.bind::<ExtImageCopyCaptureManagerV1, _, _>(&qh, 1..=1, ()).map_err(|_| cant.to_string())?;
    let source = sources.create_source(&output, &qh, ());
    let session = copier.create_session(&source, ext_image_copy_capture_manager_v1::Options::empty(), &qh, ());
    let mut st = Capture::default();
    while !st.done && !st.stopped {
        queue.blocking_dispatch(&mut st).map_err(|e| e.to_string())?;
    }
    let (w, h) = st.size.unwrap_or(s.size);
    let Some(format) = st.formats.iter().copied().find(|f| matches!(f, wl_shm::Format::Xrgb8888 | wl_shm::Format::Argb8888)) else {
        return Err("The screen offers no picture format the view reads.".into());
    };
    let stride = w * 4;
    let memory = Shared::new((stride * h) as usize)?;
    let pool = shm.create_pool(memory.fd.as_fd(), (stride * h) as i32, &qh, ());
    let buffer = pool.create_buffer(0, w as i32, h as i32, stride as i32, format, &qh, ());
    let gap = Duration::from_millis(1000 / FPS);
    let mut sent: Option<Instant> = None;
    for n in 0u64.. {
        if let Some(at) = sent {
            std::thread::sleep(gap.saturating_sub(at.elapsed()));
        }
        (st.ready, st.failed) = (false, false);
        st.damage.clear();
        let frame = session.create_frame(&qh, ());
        frame.attach_buffer(&buffer);
        frame.damage_buffer(0, 0, w as i32, h as i32);
        frame.capture();
        while !st.ready && !st.failed && !st.stopped {
            queue.blocking_dispatch(&mut st).map_err(|e| e.to_string())?;
        }
        frame.destroy();
        if st.stopped || st.failed {
            return Err("The screen stopped.".into());
        }
        let pixels = memory.bytes();
        let part = if n == 0 { Some((0, 0, w, h)) } else { bounds(&st.damage, w, h) };
        *last.lock().unwrap_or_else(|e| e.into_inner()) = Some(Screen { pixels: pixels.to_vec(), w, h });
        sent = Some(Instant::now());
        let Some(part) = part else { continue };
        let bytes = png(pixels, w, part)?;
        send(out, json!({ "frame": n, "x": part.0, "y": part.1, "w": part.2, "h": part.3, "full": n == 0 }), &bytes);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_damaged_parts_make_one_rectangle_inside_the_screen() {
        assert_eq!(bounds(&[], 1280, 800), None);
        assert_eq!(bounds(&[(10, 20, 5, 5)], 1280, 800), Some((10, 20, 5, 5)));
        assert_eq!(bounds(&[(10, 20, 5, 5), (100, 2, 10, 10)], 1280, 800), Some((10, 2, 100, 23)));
        assert_eq!(bounds(&[(-5, -5, 10, 10), (1270, 790, 50, 50)], 1280, 800), Some((0, 0, 1280, 800)));
        assert_eq!(bounds(&[(2000, 10, 5, 5)], 1280, 800), None, "a part off the screen is left out");
    }

    #[test]
    fn a_part_of_the_screen_becomes_a_png_of_its_size_and_colors() {
        // 2x2 pixels, blue first: red, green / blue, white.
        let pixels = [0, 0, 255, 255, 0, 255, 0, 255, 255, 0, 0, 255, 255, 255, 255, 255];
        let bytes = png(&pixels, 2, (1, 0, 1, 2)).unwrap();
        let mut reader = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().unwrap();
        let mut buf = vec![0; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut buf).unwrap();
        assert_eq!((info.width, info.height), (1, 2));
        assert_eq!(&buf[..6], &[0, 255, 0, 255, 255, 255], "green over white, the right-hand column");
    }

    #[test]
    fn a_message_is_its_line_then_its_bytes_and_one_line_of_base64_for_a_provider_that_carries_text() {
        let m = message(json!({ "frame": 2, "x": 1 }), b"\x89PNG\x00\xff");
        assert_eq!(m, b"{\"bytes\":6,\"frame\":2,\"x\":1}\n\x89PNG\x00\xff");
        assert_eq!(message(json!({ "size": [1280, 800] }), &[]), b"{\"bytes\":0,\"size\":[1280,800]}\n");
        for (bytes, text) in [(&b""[..], ""), (b"R", "Ug=="), (b"Ri", "Umk="), (b"Riv", "Uml2"), (b"Rivet", "Uml2ZXQ="), (b"\x00\xff\xfe", "AP/+")] {
            assert_eq!(base64(bytes), text);
        }
        let line = base64(&m);
        assert!(line.bytes().all(|b| b.is_ascii_alphanumeric() || b"+/=".contains(&b)), "nothing a line of text can't hold: {line}");
    }

    #[test]
    fn input_the_view_doesnt_know_is_refused_without_reaching_the_screen() {
        let mut live = None;
        assert_eq!(act(&mut live, Path::new("/nowhere"), &json!({ "do": "dance" })), Err("The view doesn't know dance.".into()));
        assert!(live.is_none());
    }
}
