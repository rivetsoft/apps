//! The session lock, end to end: small Wayland clients against a headless Softcore, with keys
//! typed and displays plugged in through `softcore msg debug`.
//!
//! - A menu open when the screens lock is closed, and what's typed goes to the lock screen,
//!   not to the menu's app; a menu opened while locked gets nothing either.
//! - Nothing of the session is on a display while locked, one plugged in after included.
//! - A second lock screen is refused while the first is there. One that dies leaves the
//!   screens locked, and the next takes over and can unlock.
//!
//! Not run by default (it starts a compositor). Run it with:
//!
//!     cargo test -p softcore --test session_lock -- --ignored --nocapture

use std::io::{BufRead, BufReader, Write};
use std::os::fd::{AsFd, FromRawFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::Value;
use wayland_client::globals::{GlobalList, GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_buffer, wl_compositor, wl_keyboard, wl_output, wl_registry, wl_seat, wl_shm, wl_shm_pool, wl_surface};
use wayland_client::{Connection, Dispatch, EventQueue, Proxy, QueueHandle, WEnum, delegate_noop};
use wayland_protocols::ext::session_lock::v1::client::{ext_session_lock_manager_v1, ext_session_lock_surface_v1, ext_session_lock_v1};
use wayland_protocols::xdg::shell::client::{xdg_popup, xdg_positioner, xdg_surface, xdg_toplevel, xdg_wm_base};
use wayland_protocols_wlr::screencopy::v1::client::{zwlr_screencopy_frame_v1, zwlr_screencopy_manager_v1};

/// The window's color and the lock screen's, as BGR.
const RED: [u8; 3] = [0, 0, 255];
const GREEN: [u8; 3] = [0, 255, 0];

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

fn start() -> Softcore {
    let runtime = std::env::temp_dir().join(format!("softcore-lock-check-{}", std::process::id()));
    std::fs::create_dir_all(&runtime).unwrap();
    std::fs::set_permissions(&runtime, std::os::unix::fs::PermissionsExt::from_mode(0o700)).unwrap();
    let settings = runtime.join("settings");
    std::fs::write(&settings, "xwayland = false\n").unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_softcore"))
        .args(["--headless", "--size", "320x240"])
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
        serde_json::from_str(&line).unwrap()
    }

    /// A key pressed and let go on the keyboard, by its evdev code.
    fn tap(&self, code: u32) {
        for how in ["press", "release"] {
            let said = self.msg(&["debug", "key", &code.to_string(), how]);
            assert!(said.get("error").is_none(), "{said}");
        }
    }

    fn connect(&self) -> Client {
        let stream = UnixStream::connect(self.runtime.join(&self.display)).unwrap();
        let conn = Connection::from_socket(stream).unwrap();
        let (globals, queue) = registry_queue_init::<App>(&conn).unwrap();
        let qh = queue.handle();
        let compositor = globals.bind(&qh, 4..=6, ()).unwrap();
        let shm = globals.bind(&qh, 1..=1, ()).unwrap();
        let wm = globals.bind(&qh, 1..=5, ()).unwrap();
        let seat: wl_seat::WlSeat = globals.bind(&qh, 1..=7, ()).unwrap();
        let _keyboard = seat.get_keyboard(&qh, ());
        let output = globals.bind(&qh, 2..=4, ()).unwrap();
        let locks = globals.bind(&qh, 1..=1, ()).unwrap();
        let copies = globals.bind(&qh, 3..=3, ()).unwrap();
        let mut c = Client { conn, globals, queue, app: App::default(), compositor, shm, wm, seat, _keyboard, output, locks, copies };
        c.settle();
        c
    }
}

#[derive(Default)]
struct App {
    configured: Option<u32>,
    size: (i32, i32),
    popups_done: u32,
    /// The surface with the keyboard, and the serial it came with.
    entered: Option<(wl_surface::WlSurface, u32)>,
    keys: Vec<u32>,
    locked: bool,
    finished: bool,
    lock_configured: Option<(u32, u32, u32)>,
    frame: Frame,
}

#[derive(Default)]
struct Frame {
    shm: Option<(u32, u32, u32)>,
    buffer_done: bool,
    ready: bool,
    failed: bool,
}

struct Client {
    conn: Connection,
    globals: GlobalList,
    queue: EventQueue<App>,
    app: App,
    compositor: wl_compositor::WlCompositor,
    shm: wl_shm::WlShm,
    wm: xdg_wm_base::XdgWmBase,
    seat: wl_seat::WlSeat,
    _keyboard: wl_keyboard::WlKeyboard,
    output: wl_output::WlOutput,
    locks: ext_session_lock_manager_v1::ExtSessionLockManagerV1,
    copies: zwlr_screencopy_manager_v1::ZwlrScreencopyManagerV1,
}

fn memfd(len: usize) -> std::fs::File {
    let fd = unsafe { OwnedFd::from_raw_fd(libc::memfd_create(c"lock-check".as_ptr(), libc::MFD_CLOEXEC)) };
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

impl Client {
    fn roundtrip(&mut self) {
        self.queue.roundtrip(&mut self.app).unwrap();
    }

    /// Long enough for Softcore to act on what was sent and say so.
    fn settle(&mut self) {
        for _ in 0..4 {
            self.roundtrip();
            std::thread::sleep(Duration::from_millis(60));
        }
        self.roundtrip();
    }

    fn until(&mut self, what: &str, done: impl Fn(&App) -> bool) {
        let deadline = Instant::now() + Duration::from_secs(10);
        while !done(&self.app) {
            assert!(Instant::now() < deadline, "never happened: {what}");
            self.roundtrip();
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// A buffer of one color.
    fn buffer(&self, (w, h): (i32, i32), color: [u8; 3]) -> wl_buffer::WlBuffer {
        let len = (w * h * 4) as usize;
        let file = memfd(len);
        for px in map(&file, len).chunks_mut(4) {
            px.copy_from_slice(&[color[0], color[1], color[2], 255]);
        }
        let qh = self.queue.handle();
        let pool = self.shm.create_pool(file.as_fd(), len as i32, &qh, ());
        pool.create_buffer(0, w, h, w * 4, wl_shm::Format::Xrgb8888, &qh, ())
    }

    fn show(&mut self, surface: &wl_surface::WlSurface, size: (i32, i32), color: [u8; 3]) {
        let buffer = self.buffer(size, color);
        surface.attach(Some(&buffer), 0, 0);
        surface.damage_buffer(0, 0, size.0, size.1);
        surface.commit();
    }

    /// A red window, with the keyboard.
    fn window(&mut self) -> (wl_surface::WlSurface, xdg_surface::XdgSurface, xdg_toplevel::XdgToplevel) {
        let qh = self.queue.handle();
        let surface = self.compositor.create_surface(&qh, ());
        let xdg = self.wm.get_xdg_surface(&surface, &qh, ());
        let toplevel = xdg.get_toplevel(&qh, ());
        toplevel.set_title("lock check".into());
        surface.commit();
        self.until("the window's configure", |a| a.configured.is_some());
        xdg.ack_configure(self.app.configured.take().unwrap());
        let size = if self.app.size.0 > 0 && self.app.size.1 > 0 { self.app.size } else { (300, 200) };
        self.show(&surface, size, RED);
        self.until("the window has the keyboard", |a| a.entered.is_some());
        (surface, xdg, toplevel)
    }

    /// A menu on the window that asks for the keyboard, as menus do.
    fn menu(&mut self, parent: &xdg_surface::XdgSurface) -> (wl_surface::WlSurface, xdg_popup::XdgPopup) {
        let qh = self.queue.handle();
        let positioner = self.wm.create_positioner(&qh, ());
        positioner.set_size(80, 60);
        positioner.set_anchor_rect(10, 10, 20, 20);
        let surface = self.compositor.create_surface(&qh, ());
        let xdg = self.wm.get_xdg_surface(&surface, &qh, ());
        let popup = xdg.get_popup(Some(parent), &positioner, &qh, ());
        let serial = self.app.entered.as_ref().map_or(0, |(_, s)| *s);
        popup.grab(&self.seat, serial);
        surface.commit();
        self.settle();
        if let Some(serial) = self.app.configured.take() {
            xdg.ack_configure(serial);
            self.show(&surface, (80, 60), RED);
        }
        self.settle();
        (surface, popup)
    }

    /// Ask for the lock and wait for the answer.
    fn lock(&mut self) -> ext_session_lock_v1::ExtSessionLockV1 {
        let lock = self.locks.lock(&self.queue.handle(), ());
        self.until("an answer to the lock", |a| a.locked || a.finished);
        lock
    }

    /// The lock screen on a display: green all over.
    fn lock_surface(&mut self, lock: &ext_session_lock_v1::ExtSessionLockV1, output: &wl_output::WlOutput) -> wl_surface::WlSurface {
        let qh = self.queue.handle();
        let surface = self.compositor.create_surface(&qh, ());
        let ls = lock.get_lock_surface(&surface, output, &qh, ());
        self.until("the lock surface's configure", |a| a.lock_configured.is_some());
        let (serial, w, h) = self.app.lock_configured.take().unwrap();
        ls.ack_configure(serial);
        self.show(&surface, (w as i32, h as i32), GREEN);
        self.settle();
        surface
    }

    /// What a display shows, as BGRX pixels.
    fn copy(&mut self, output: &wl_output::WlOutput) -> Vec<u8> {
        self.app.frame = Frame::default();
        let qh = self.queue.handle();
        let frame = self.copies.capture_output(0, output, &qh, ());
        self.until("the copy's buffer", |a| a.frame.buffer_done || a.frame.failed);
        let (w, h, stride) = self.app.frame.shm.expect("no shm buffer offered");
        let len = (stride * h) as usize;
        let file = memfd(len);
        let pool = self.shm.create_pool(file.as_fd(), len as i32, &qh, ());
        let buffer = pool.create_buffer(0, w as i32, h as i32, stride as i32, wl_shm::Format::Xrgb8888, &qh, ());
        frame.copy(&buffer);
        self.until("the copy", |a| a.frame.ready || a.frame.failed);
        assert!(self.app.frame.ready, "the copy failed");
        map(&file, len).chunks(stride as usize).flat_map(|r| r[..w as usize * 4].to_vec()).collect()
    }

    /// Every display there is now, the first one included.
    fn outputs(&mut self) -> Vec<wl_output::WlOutput> {
        self.roundtrip();
        let qh = self.queue.handle();
        let names: Vec<u32> = self.globals.contents().clone_list().into_iter().filter(|g| g.interface == wl_output::WlOutput::interface().name).map(|g| g.name).collect();
        names.into_iter().map(|n| self.globals.registry().bind(n, 2, &qh, ())).collect()
    }
}

fn has(pixels: &[u8], color: [u8; 3]) -> bool {
    pixels.chunks(4).any(|p| p[..3] == color)
}

#[test]
#[ignore = "starts a headless Softcore; run with --ignored"]
fn the_lock_screen_has_the_keyboard_and_the_displays() {
    let sc = start();
    let mut app = sc.connect();
    let (_surface, xdg, _toplevel) = app.window();
    sc.tap(30);
    app.settle();
    assert_eq!(app.app.keys, [30], "the window isn't typed into before locking");

    // A menu is open, with the keyboard, when the screens lock.
    let _menu = app.menu(&xdg);
    app.app.keys.clear();
    sc.tap(31);
    app.settle();
    assert_eq!(app.app.keys, [31], "the open menu isn't typed into");
    let mut watcher = sc.connect();
    assert!(has(&watcher.copy(&watcher.output.clone()), RED), "the window isn't on the display");

    let mut locker = sc.connect();
    let lock = locker.lock();
    assert!(locker.app.locked, "the lock was refused");
    let face = locker.lock_surface(&lock, &locker.output.clone());
    locker.until("the lock screen has the keyboard", |a| a.entered.as_ref().is_some_and(|(s, _)| *s == face));
    app.settle();
    assert!(app.app.popups_done >= 1, "the menu wasn't closed");
    app.app.keys.clear();
    sc.tap(32);
    app.settle();
    locker.settle();
    assert_eq!((app.app.keys.as_slice(), locker.app.keys.as_slice()), (&[][..], &[32][..]), "what was typed went to the menu's app, not the lock screen");

    // A menu opened while locked gets nothing, and is closed.
    let before = app.app.popups_done;
    let _menu = app.menu(&xdg);
    sc.tap(33);
    app.settle();
    locker.settle();
    assert!(app.app.popups_done > before, "a menu opened while locked wasn't closed");
    assert_eq!((app.app.keys.as_slice(), locker.app.keys.as_slice()), (&[][..], &[32, 33][..]));

    // Only the lock screen is on the display, and nothing of the session on one plugged in now.
    let shown = watcher.copy(&watcher.output.clone());
    assert!(has(&shown, GREEN) && !has(&shown, RED), "the window shows through the lock");
    assert!(sc.msg(&["debug", "plug", "HEADLESS-2", "200x100"]).get("error").is_none());
    watcher.settle();
    let outputs = watcher.outputs();
    assert_eq!(outputs.len(), 2, "the second display isn't there");
    watcher.settle();
    for o in &outputs {
        assert!(!has(&watcher.copy(o), RED), "the session is on a display while locked");
    }

    // A second lock screen is refused while the first is there.
    let mut second = sc.connect();
    let _refused = second.lock();
    assert!(second.app.finished && !second.app.locked, "a second lock screen took the lock");
    sc.tap(34);
    locker.settle();
    assert_eq!(locker.app.keys, [32, 33, 34], "the first lock screen lost the keyboard");

    // The lock screen dies: still locked, and nothing is typed into the session.
    drop(lock);
    drop(locker);
    std::thread::sleep(Duration::from_millis(300));
    sc.tap(35);
    app.settle();
    assert!(app.app.keys.is_empty(), "the session got the keyboard when the lock screen died");
    for o in &outputs {
        assert!(!has(&watcher.copy(o), RED), "the session shows once the lock screen died");
    }

    // The next lock screen takes over, and unlocks: the window is back, with the keyboard.
    let mut next = sc.connect();
    let lock = next.lock();
    assert!(next.app.locked, "a new lock screen couldn't take over from one that died");
    lock.unlock_and_destroy();
    next.settle();
    app.settle();
    sc.tap(36);
    app.settle();
    assert_eq!(app.app.keys, [36], "the window isn't typed into after unlocking");
    assert!(has(&watcher.copy(&watcher.output.clone()), RED), "the window isn't back after unlocking");
    let _ = (app.conn.flush(), next.conn.flush());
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

impl Dispatch<xdg_popup::XdgPopup, ()> for App {
    fn event(app: &mut Self, _: &xdg_popup::XdgPopup, event: xdg_popup::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let xdg_popup::Event::PopupDone = event {
            app.popups_done += 1;
        }
    }
}

impl Dispatch<wl_keyboard::WlKeyboard, ()> for App {
    fn event(app: &mut Self, _: &wl_keyboard::WlKeyboard, event: wl_keyboard::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match event {
            wl_keyboard::Event::Enter { serial, surface, .. } => app.entered = Some((surface, serial)),
            wl_keyboard::Event::Leave { .. } => app.entered = None,
            wl_keyboard::Event::Key { key, state: WEnum::Value(wl_keyboard::KeyState::Pressed), .. } => app.keys.push(key),
            _ => {}
        }
    }
}

impl Dispatch<ext_session_lock_v1::ExtSessionLockV1, ()> for App {
    fn event(app: &mut Self, _: &ext_session_lock_v1::ExtSessionLockV1, event: ext_session_lock_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match event {
            ext_session_lock_v1::Event::Locked => app.locked = true,
            ext_session_lock_v1::Event::Finished => app.finished = true,
            _ => {}
        }
    }
}

impl Dispatch<ext_session_lock_surface_v1::ExtSessionLockSurfaceV1, ()> for App {
    fn event(app: &mut Self, _: &ext_session_lock_surface_v1::ExtSessionLockSurfaceV1, event: ext_session_lock_surface_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let ext_session_lock_surface_v1::Event::Configure { serial, width, height } = event {
            app.lock_configured = Some((serial, width, height));
        }
    }
}

impl Dispatch<zwlr_screencopy_frame_v1::ZwlrScreencopyFrameV1, ()> for App {
    fn event(app: &mut Self, _: &zwlr_screencopy_frame_v1::ZwlrScreencopyFrameV1, event: zwlr_screencopy_frame_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        use zwlr_screencopy_frame_v1::Event;
        match event {
            Event::Buffer { width, height, stride, .. } => app.frame.shm = Some((width, height, stride)),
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
delegate_noop!(App: ignore wl_seat::WlSeat);
delegate_noop!(App: ignore xdg_positioner::XdgPositioner);
delegate_noop!(App: ignore ext_session_lock_manager_v1::ExtSessionLockManagerV1);
delegate_noop!(App: ignore zwlr_screencopy_manager_v1::ZwlrScreencopyManagerV1);
