//! The magnifier, end to end: a small Wayland client against a headless Softcore. A window
//! shows red; the display is magnified and copied with wlr-screencopy, then the window turns
//! blue and the display is copied again. The magnified picture is kept from one frame to the
//! next and only what changed is drawn into it, so the second copy has to show the blue and
//! none of the red.
//!
//! Not run by default (it starts a compositor). Run it with:
//!
//!     cargo test -p softcore --test magnifier -- --ignored --nocapture

use std::io::{BufRead, BufReader, Write};
use std::os::fd::{AsFd, FromRawFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::Value;
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_buffer, wl_compositor, wl_output, wl_registry, wl_shm, wl_shm_pool, wl_surface};
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle, WEnum, delegate_noop};
use wayland_protocols::xdg::shell::client::{xdg_surface, xdg_toplevel, xdg_wm_base};
use wayland_protocols_wlr::screencopy::v1::client::{zwlr_screencopy_frame_v1, zwlr_screencopy_manager_v1};

const RED: [u8; 3] = [0, 0, 255];
const BLUE: [u8; 3] = [255, 0, 0];

#[derive(Default, Debug, Clone)]
struct FrameEvents {
    shm: Option<(u32, u32, u32, u32)>,
    buffer_done: bool,
    ready: bool,
    failed: bool,
}

#[derive(Default)]
struct App {
    configured: Option<u32>,
    size: (i32, i32),
    frame: FrameEvents,
}

struct Softcore {
    child: Child,
    runtime: PathBuf,
    display: String,
}

impl Drop for Softcore {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_dir_all(&self.runtime);
    }
}

/// A headless Softcore in a runtime folder of its own, with settings of its own, so nothing
/// of the desktop this runs under is touched.
fn start() -> Softcore {
    let runtime = std::env::temp_dir().join(format!("softcore-magnifier-check-{}", std::process::id()));
    std::fs::create_dir_all(&runtime).unwrap();
    std::fs::set_permissions(&runtime, std::os::unix::fs::PermissionsExt::from_mode(0o700)).unwrap();
    let settings = runtime.join("settings");
    std::fs::write(&settings, "xwayland = false\n").unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_softcore"))
        .args(["--headless", "--size", "640x480"])
        .env("XDG_RUNTIME_DIR", &runtime)
        .env("SOFTCORE_CONFIG", &settings)
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("DISPLAY")
        .env_remove("SOFTCORE_SOCKET")
        .stdout(Stdio::piped())
        .stdin(Stdio::null())
        .spawn()
        .expect("couldn't start softcore");
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    let mut display = String::new();
    while display.is_empty() {
        let line = lines.next().expect("softcore ended before saying where it is").unwrap();
        if let Some(v) = line.strip_prefix("WAYLAND_DISPLAY=") {
            display = v.to_string();
        }
    }
    // The rest of what it prints, so its pipe never fills.
    std::thread::spawn(move || for _ in lines {});
    Softcore { child, runtime, display }
}

impl Softcore {
    /// Ask over Softcore's socket, as `softcore msg -j` does.
    fn msg(&self, words: &[&str]) -> Value {
        let sock = std::fs::read_dir(&self.runtime).unwrap().filter_map(Result::ok).map(|e| e.path()).find(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("softcore.") && n.to_string_lossy().ends_with(".sock"))).expect("softcore's socket");
        let mut s = UnixStream::connect(sock).unwrap();
        writeln!(s, "{}", serde_json::json!(words)).unwrap();
        let mut line = String::new();
        BufReader::new(s).read_line(&mut line).unwrap();
        let v: Value = serde_json::from_str(&line).unwrap();
        v["ok"].clone()
    }
}

fn memfd(len: usize) -> std::fs::File {
    let fd = unsafe { OwnedFd::from_raw_fd(libc::memfd_create(c"magnifier-check".as_ptr(), libc::MFD_CLOEXEC)) };
    let file = std::fs::File::from(fd);
    file.set_len(len as u64).unwrap();
    file
}

fn map(file: &std::fs::File, len: usize) -> &'static mut [u8] {
    use std::os::fd::AsRawFd;
    let ptr = unsafe { libc::mmap(std::ptr::null_mut(), len, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_SHARED, file.as_raw_fd(), 0) };
    assert_ne!(ptr, libc::MAP_FAILED);
    unsafe { std::slice::from_raw_parts_mut(ptr.cast(), len) }
}

/// A buffer of one color for the window.
fn filled(shm: &wl_shm::WlShm, qh: &QueueHandle<App>, (w, h): (i32, i32), color: [u8; 3]) -> wl_buffer::WlBuffer {
    let file = memfd((w * h * 4) as usize);
    for px in map(&file, (w * h * 4) as usize).chunks_mut(4) {
        px.copy_from_slice(&[color[0], color[1], color[2], 255]);
    }
    let pool = shm.create_pool(file.as_fd(), w * h * 4, qh, ());
    pool.create_buffer(0, w, h, w * 4, wl_shm::Format::Xrgb8888, qh, ())
}

/// Copy the display into shared memory: the pixels as BGRX rows, packed.
fn copy(queue: &mut EventQueue<App>, app: &mut App, manager: &zwlr_screencopy_manager_v1::ZwlrScreencopyManagerV1, output: &wl_output::WlOutput, shm: &wl_shm::WlShm) -> Vec<u8> {
    app.frame = FrameEvents::default();
    let qh = queue.handle();
    let frame = manager.capture_output(0, output, &qh, ());
    while !app.frame.buffer_done && !app.frame.failed {
        queue.blocking_dispatch(app).unwrap();
    }
    let (format, w, h, stride) = app.frame.shm.expect("no shm buffer offered");
    assert_eq!(format, wl_shm::Format::Xrgb8888 as u32);
    let len = (stride * h) as usize;
    let file = memfd(len);
    let pool = shm.create_pool(file.as_fd(), len as i32, &qh, ());
    let buffer = pool.create_buffer(0, w as i32, h as i32, stride as i32, wl_shm::Format::Xrgb8888, &qh, ());
    frame.copy(&buffer);
    let deadline = Instant::now() + Duration::from_secs(10);
    while !app.frame.ready && !app.frame.failed {
        assert!(Instant::now() < deadline, "the frame never became ready");
        queue.blocking_dispatch(app).unwrap();
    }
    assert!(app.frame.ready, "the copy failed");
    map(&file, len).chunks(stride as usize).flat_map(|r| r[..w as usize * 4].to_vec()).collect()
}

fn count(px: &[u8], c: [u8; 3]) -> usize {
    px.chunks(4).filter(|p| p[..3] == c).count()
}

#[test]
#[ignore = "starts a headless Softcore; run with --ignored"]
fn the_magnified_display_shows_what_changed_under_it() {
    let sc = start();
    let stream = UnixStream::connect(sc.runtime.join(&sc.display)).unwrap();
    let conn = Connection::from_socket(stream).unwrap();
    let (globals, mut queue) = registry_queue_init::<App>(&conn).unwrap();
    let qh = queue.handle();
    let mut app = App::default();
    let compositor: wl_compositor::WlCompositor = globals.bind(&qh, 4..=6, ()).unwrap();
    let shm: wl_shm::WlShm = globals.bind(&qh, 1..=1, ()).unwrap();
    let wm: xdg_wm_base::XdgWmBase = globals.bind(&qh, 1..=5, ()).unwrap();
    let output: wl_output::WlOutput = globals.bind(&qh, 2..=4, ()).unwrap();
    let manager: zwlr_screencopy_manager_v1::ZwlrScreencopyManagerV1 = globals.bind(&qh, 3..=3, ()).expect("no zwlr_screencopy_manager_v1 version 3");

    let surface = compositor.create_surface(&qh, ());
    let xdg = wm.get_xdg_surface(&surface, &qh, ());
    let toplevel = xdg.get_toplevel(&qh, ());
    toplevel.set_title("magnifier check".into());
    surface.commit();
    while app.configured.is_none() {
        queue.blocking_dispatch(&mut app).unwrap();
    }
    xdg.ack_configure(app.configured.unwrap());
    let size = if app.size.0 > 0 && app.size.1 > 0 { app.size } else { (320, 240) };
    surface.attach(Some(&filled(&shm, &qh, size, RED)), 0, 0);
    surface.damage_buffer(0, 0, size.0, size.1);
    surface.commit();
    queue.roundtrip(&mut app).unwrap();
    std::thread::sleep(Duration::from_millis(800));
    queue.roundtrip(&mut app).unwrap();
    let plain = copy(&mut queue, &mut app, &manager, &output, &shm);
    assert!(count(&plain, RED) > 0, "the window isn't on the display");

    // Magnified twice over, once it has eased all the way in.
    sc.msg(&["zoom", "set", "2"]);
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let level = sc.msg(&["zoom"])["views"]["headless"]["level"].as_f64().unwrap_or(1.0);
        if level > 1.99 {
            break;
        }
        assert!(Instant::now() < deadline, "the magnifier never came in: {}", sc.msg(&["zoom"]));
        std::thread::sleep(Duration::from_millis(50));
    }
    let zoomed = copy(&mut queue, &mut app, &manager, &output, &shm);
    println!("red pixels: {} unmagnified, {} magnified", count(&plain, RED), count(&zoomed, RED));
    assert!(count(&zoomed, RED) > count(&plain, RED), "the display isn't magnified");

    // The window changes under the magnifier: only that part is drawn again, and it shows.
    surface.attach(Some(&filled(&shm, &qh, size, BLUE)), 0, 0);
    surface.damage_buffer(0, 0, size.0, size.1);
    surface.commit();
    queue.roundtrip(&mut app).unwrap();
    std::thread::sleep(Duration::from_millis(300));
    queue.roundtrip(&mut app).unwrap();
    let changed = copy(&mut queue, &mut app, &manager, &output, &shm);
    assert_eq!(count(&changed, RED), 0, "the magnified picture still shows the window's old red");
    let (blue, red) = (count(&changed, BLUE), count(&zoomed, RED));
    assert!(blue.abs_diff(red) * 100 <= red, "the window's new blue ({blue} pixels) isn't where its red ({red}) was");
    println!("after the change: {} blue, no red", count(&changed, BLUE));
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for App {
    fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}

impl Dispatch<xdg_wm_base::XdgWmBase, ()> for App {
    fn event(_: &mut Self, wm: &xdg_wm_base::XdgWmBase, event: xdg_wm_base::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let xdg_wm_base::Event::Ping { serial } = event {
            wm.pong(serial);
        }
    }
}

impl Dispatch<xdg_surface::XdgSurface, ()> for App {
    fn event(app: &mut Self, _: &xdg_surface::XdgSurface, event: xdg_surface::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let xdg_surface::Event::Configure { serial } = event {
            app.configured = Some(serial);
        }
    }
}

impl Dispatch<xdg_toplevel::XdgToplevel, ()> for App {
    fn event(app: &mut Self, _: &xdg_toplevel::XdgToplevel, event: xdg_toplevel::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let xdg_toplevel::Event::Configure { width, height, .. } = event {
            app.size = (width, height);
        }
    }
}

impl Dispatch<zwlr_screencopy_frame_v1::ZwlrScreencopyFrameV1, ()> for App {
    fn event(app: &mut Self, _: &zwlr_screencopy_frame_v1::ZwlrScreencopyFrameV1, event: zwlr_screencopy_frame_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        use zwlr_screencopy_frame_v1::Event;
        match event {
            Event::Buffer { format, width, height, stride } => {
                let format = match format {
                    WEnum::Value(f) => f as u32,
                    WEnum::Unknown(n) => n,
                };
                app.frame.shm = Some((format, width, height, stride));
            }
            Event::BufferDone => app.frame.buffer_done = true,
            Event::Ready { .. } => app.frame.ready = true,
            Event::Failed => app.frame.failed = true,
            _ => {}
        }
    }
}

delegate_noop!(App: ignore wl_compositor::WlCompositor);
delegate_noop!(App: ignore wl_surface::WlSurface);
delegate_noop!(App: ignore wl_shm::WlShm);
delegate_noop!(App: ignore wl_shm_pool::WlShmPool);
delegate_noop!(App: ignore wl_buffer::WlBuffer);
delegate_noop!(App: ignore wl_output::WlOutput);
delegate_noop!(App: ignore zwlr_screencopy_manager_v1::ZwlrScreencopyManagerV1);
