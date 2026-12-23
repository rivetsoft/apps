//! wlr-screencopy, end to end: a small Wayland client against a headless Softcore. A window
//! shows red over blue; the display is copied into a shared-memory buffer and, where the
//! renderer can fill one, into a dmabuf the client made with GBM, as hyprlock does. The two
//! copies have to match pixel for pixel, the window's red above its blue, and a region the same.
//!
//! Not run by default (it starts a compositor). Run it with:
//!
//!     cargo test -p softcore --test screencopy -- --ignored --nocapture
//!
//! With a GPU (a render node in /dev/dri) the dmabuf copy is checked too; in software
//! (SOFTCORE_SOFTWARE=1) Softcore offers no dmabuf, and the check says so.

use std::io::{BufRead, BufReader};
use std::os::fd::{AsFd, FromRawFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use smithay::reexports::gbm;
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_buffer, wl_compositor, wl_output, wl_registry, wl_shm, wl_shm_pool, wl_surface};
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle, WEnum, delegate_noop};
use wayland_protocols::wp::linux_dmabuf::zv1::client::{zwp_linux_buffer_params_v1, zwp_linux_dmabuf_v1};
use wayland_protocols::xdg::shell::client::{xdg_surface, xdg_toplevel, xdg_wm_base};
use wayland_protocols_wlr::screencopy::v1::client::{zwlr_screencopy_frame_v1, zwlr_screencopy_manager_v1};

const XRGB8888: u32 = u32::from_le_bytes(*b"XR24");
const RED: [u8; 3] = [0, 0, 255];
const BLUE: [u8; 3] = [255, 0, 0];

#[derive(Default, Debug, Clone)]
struct FrameEvents {
    shm: Option<(u32, u32, u32, u32)>,
    dmabuf: Option<(u32, u32, u32)>,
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
    let runtime = std::env::temp_dir().join(format!("softcore-screencopy-check-{}", std::process::id()));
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

fn memfd(len: usize) -> std::fs::File {
    let fd = unsafe { OwnedFd::from_raw_fd(libc::memfd_create(c"screencopy-check".as_ptr(), libc::MFD_CLOEXEC)) };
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

/// Ask for a frame and wait for what buffers it offers.
fn offer(queue: &mut EventQueue<App>, app: &mut App, manager: &zwlr_screencopy_manager_v1::ZwlrScreencopyManagerV1, output: &wl_output::WlOutput, region: Option<(i32, i32, i32, i32)>) -> zwlr_screencopy_frame_v1::ZwlrScreencopyFrameV1 {
    app.frame = FrameEvents::default();
    let qh = queue.handle();
    let frame = match region {
        None => manager.capture_output(0, output, &qh, ()),
        Some((x, y, w, h)) => manager.capture_output_region(0, output, x, y, w, h, &qh, ()),
    };
    while !app.frame.buffer_done && !app.frame.failed {
        queue.blocking_dispatch(app).unwrap();
    }
    frame
}

fn finish(queue: &mut EventQueue<App>, app: &mut App) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !app.frame.ready && !app.frame.failed {
        assert!(Instant::now() < deadline, "the frame never became ready");
        queue.blocking_dispatch(app).unwrap();
    }
    assert!(app.frame.ready, "the copy failed");
}

/// Copy into shared memory: the pixels as BGRX rows, packed.
fn copy_shm(queue: &mut EventQueue<App>, app: &mut App, manager: &zwlr_screencopy_manager_v1::ZwlrScreencopyManagerV1, output: &wl_output::WlOutput, shm: &wl_shm::WlShm, region: Option<(i32, i32, i32, i32)>) -> (Vec<u8>, u32, u32) {
    let frame = offer(queue, app, manager, output, region);
    let (format, w, h, stride) = app.frame.shm.expect("no shm buffer offered");
    assert_eq!(format, wl_shm::Format::Xrgb8888 as u32);
    let len = (stride * h) as usize;
    let file = memfd(len);
    let qh = queue.handle();
    let pool = shm.create_pool(file.as_fd(), len as i32, &qh, ());
    let buffer = pool.create_buffer(0, w as i32, h as i32, stride as i32, wl_shm::Format::Xrgb8888, &qh, ());
    frame.copy(&buffer);
    finish(queue, app);
    let data = map(&file, len);
    let pixels = data.chunks(stride as usize).flat_map(|r| r[..w as usize * 4].to_vec()).collect();
    (pixels, w, h)
}

/// Copy into a dmabuf made with GBM, linear so it can be read back here. None when no dmabuf
/// is offered.
fn copy_dmabuf(
    queue: &mut EventQueue<App>,
    app: &mut App,
    manager: &zwlr_screencopy_manager_v1::ZwlrScreencopyManagerV1,
    output: &wl_output::WlOutput,
    dmabuf: &zwp_linux_dmabuf_v1::ZwpLinuxDmabufV1,
    gbm: &gbm::Device<std::fs::File>,
    region: Option<(i32, i32, i32, i32)>,
) -> Option<(Vec<u8>, u32, u32)> {
    let frame = offer(queue, app, manager, output, region);
    let (format, w, h) = app.frame.dmabuf?;
    assert_eq!(format, XRGB8888, "offered {format:#x}");
    let bo = gbm.create_buffer_object::<()>(w, h, gbm::Format::Xrgb8888, gbm::BufferObjectFlags::RENDERING | gbm::BufferObjectFlags::LINEAR).expect("a GBM buffer");
    let qh = queue.handle();
    let params = dmabuf.create_params(&qh, ());
    let modifier: u64 = bo.modifier().into();
    params.add(bo.fd().unwrap().as_fd(), 0, bo.offset(0), bo.stride(), (modifier >> 32) as u32, modifier as u32);
    let buffer = params.create_immed(w as i32, h as i32, XRGB8888, zwp_linux_buffer_params_v1::Flags::empty(), &qh, ());
    frame.copy(&buffer);
    finish(queue, app);
    let pixels = bo.map(0, 0, w, h, |m| m.buffer().chunks(m.stride() as usize).take(h as usize).flat_map(|r| r[..w as usize * 4].to_vec()).collect::<Vec<u8>>()).expect("the dmabuf maps");
    Some((pixels, w, h))
}

fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.chunks(4).zip(b.chunks(4)).all(|(x, y)| x[..3] == y[..3])
}

fn render_node() -> Option<std::fs::File> {
    let mut nodes: Vec<_> = std::fs::read_dir("/dev/dri").ok()?.flatten().map(|e| e.path()).filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("renderD"))).collect();
    nodes.sort();
    nodes.into_iter().find_map(|n| std::fs::OpenOptions::new().read(true).write(true).open(n).ok())
}

#[test]
#[ignore = "starts a headless Softcore; run with --ignored"]
fn screencopy_into_shm_and_dmabuf() {
    let sc = start();
    let stream = UnixStream::connect(Path::new(&sc.runtime).join(&sc.display)).unwrap();
    let conn = Connection::from_socket(stream).unwrap();
    let (globals, mut queue) = registry_queue_init::<App>(&conn).unwrap();
    let qh = queue.handle();
    let mut app = App::default();
    let compositor: wl_compositor::WlCompositor = globals.bind(&qh, 4..=6, ()).unwrap();
    let shm: wl_shm::WlShm = globals.bind(&qh, 1..=1, ()).unwrap();
    let wm: xdg_wm_base::XdgWmBase = globals.bind(&qh, 1..=5, ()).unwrap();
    let output: wl_output::WlOutput = globals.bind(&qh, 2..=4, ()).unwrap();
    let manager: zwlr_screencopy_manager_v1::ZwlrScreencopyManagerV1 = globals.bind(&qh, 3..=3, ()).expect("no zwlr_screencopy_manager_v1 version 3");
    let dmabuf: Option<zwp_linux_dmabuf_v1::ZwpLinuxDmabufV1> = globals.bind(&qh, 3..=4, ()).ok();

    // A window: red over blue.
    let surface = compositor.create_surface(&qh, ());
    let xdg = wm.get_xdg_surface(&surface, &qh, ());
    let toplevel = xdg.get_toplevel(&qh, ());
    toplevel.set_title("screencopy check".into());
    surface.commit();
    while app.configured.is_none() {
        queue.blocking_dispatch(&mut app).unwrap();
    }
    xdg.ack_configure(app.configured.unwrap());
    let (w, h) = if app.size.0 > 0 && app.size.1 > 0 { app.size } else { (320, 240) };
    let file = memfd((w * h * 4) as usize);
    let data = map(&file, (w * h * 4) as usize);
    for (i, px) in data.chunks_mut(4).enumerate() {
        let c = if (i as i32 / w) < h / 2 { RED } else { BLUE };
        px.copy_from_slice(&[c[0], c[1], c[2], 255]);
    }
    let pool = shm.create_pool(file.as_fd(), w * h * 4, &qh, ());
    let buffer = pool.create_buffer(0, w, h, w * 4, wl_shm::Format::Xrgb8888, &qh, ());
    surface.attach(Some(&buffer), 0, 0);
    surface.damage_buffer(0, 0, w, h);
    surface.commit();
    queue.roundtrip(&mut app).unwrap();
    std::thread::sleep(Duration::from_millis(800));
    queue.roundtrip(&mut app).unwrap();

    // Shared memory: the window's red is above its blue.
    let (shm_px, sw, sh) = copy_shm(&mut queue, &mut app, &manager, &output, &shm, None);
    println!("shm copy {sw}x{sh}");
    let rows_with = |px: &[u8], c: [u8; 3], w: u32| px.chunks(w as usize * 4).enumerate().filter(|(_, r)| r.chunks(4).any(|p| p[..3] == c)).map(|(y, _)| y).collect::<Vec<_>>();
    let (red, blue) = (rows_with(&shm_px, RED, sw), rows_with(&shm_px, BLUE, sw));
    assert!(!red.is_empty() && !blue.is_empty(), "the window isn't in the copy");
    assert!(red.iter().max() < blue.iter().min(), "red isn't above blue");

    // A dmabuf, where the renderer can fill one.
    let gbm = render_node().and_then(|f| gbm::Device::new(f).ok());
    let offered = offer(&mut queue, &mut app, &manager, &output, None);
    offered.destroy();
    let Some(dmabuf_offer) = app.frame.dmabuf else {
        assert!(std::env::var_os("SOFTCORE_SOFTWARE").is_some_and(|v| v == "1") || gbm.is_none(), "a GPU, and no dmabuf offered");
        println!("no dmabuf offered (drawing in software): shared memory only");
        return;
    };
    println!("dmabuf offered: {dmabuf_offer:?}");
    let (dmabuf, gbm) = (dmabuf.expect("no zwp_linux_dmabuf_v1"), gbm.expect("no render node to make a dmabuf with"));
    let (dma_px, dw, dh) = copy_dmabuf(&mut queue, &mut app, &manager, &output, &dmabuf, &gbm, None).expect("dmabuf");
    assert_eq!((dw, dh), (sw, sh));
    assert!(same(&dma_px, &shm_px), "the dmabuf copy differs from the shm copy");

    // A region: the same in both, cut from the same place.
    let region = Some((40, 30, 200, 300));
    let (a, aw, ah) = copy_shm(&mut queue, &mut app, &manager, &output, &shm, region);
    let (b, bw, bh) = copy_dmabuf(&mut queue, &mut app, &manager, &output, &dmabuf, &gbm, region).expect("dmabuf");
    assert_eq!((aw, ah), (bw, bh));
    assert!(same(&a, &b), "the dmabuf region differs from the shm region");
    let cut: Vec<u8> = shm_px.chunks(sw as usize * 4).skip(30).take(ah as usize).flat_map(|r| r[40 * 4..(40 + aw as usize) * 4].to_vec()).collect();
    assert!(same(&a, &cut), "the region isn't the display's pixels there");
    println!("dmabuf and shm copies match, whole and as a region {aw}x{ah}");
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
            Event::LinuxDmabuf { format, width, height } => app.frame.dmabuf = Some((format, width, height)),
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
delegate_noop!(App: ignore zwp_linux_dmabuf_v1::ZwpLinuxDmabufV1);
delegate_noop!(App: ignore zwp_linux_buffer_params_v1::ZwpLinuxBufferParamsV1);
