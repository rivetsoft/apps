//! The real lock screen under a finger, end to end: Rivet Shell's lock screen (the one Rivet
//! Greeter shares) on a headless Softcore with two displays, and a finger put on the second
//! through 'softcore msg debug touch'. The face goes to the display the finger is on, as it
//! does for a click, and the finger is the lock screen's own (wl_touch), not a click Softcore
//! makes for it.
//! The lock screen's buttons under a tap are rivet-lockscreen's own check (face.rs).
//!
//! Not run by default (it starts a compositor and needs Rivet Shell built next to Softcore):
//!
//!     cargo build -p rivet-shell
//!     cargo test -p softcore --test lock_touch -- --ignored --nocapture

use std::io::{BufRead, BufReader, Write};
use std::os::fd::{AsFd, FromRawFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::Value;
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_buffer, wl_output, wl_registry, wl_shm, wl_shm_pool};
use wayland_client::{Connection, Dispatch, EventQueue, Proxy, QueueHandle, delegate_noop};
use wayland_protocols_wlr::screencopy::v1::client::{zwlr_screencopy_frame_v1, zwlr_screencopy_manager_v1};

struct Running {
    softcore: Child,
    lock: Option<Child>,
    runtime: PathBuf,
    display: String,
}

impl Drop for Running {
    fn drop(&mut self) {
        if let Some(lock) = &mut self.lock {
            let _ = lock.kill();
            let _ = lock.wait();
        }
        let _ = self.softcore.kill();
        let _ = self.softcore.wait();
        let _ = std::fs::remove_dir_all(&self.runtime);
    }
}

impl Running {
    fn msg(&self, words: &[&str]) -> Value {
        let sock = std::fs::read_dir(&self.runtime).unwrap().filter_map(Result::ok).map(|e| e.path()).find(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("softcore.") && n.to_string_lossy().ends_with(".sock"))).expect("softcore's socket");
        let mut s = UnixStream::connect(sock).unwrap();
        writeln!(s, "{}", serde_json::json!(words)).unwrap();
        let mut line = String::new();
        BufReader::new(s).read_line(&mut line).unwrap();
        let said: Value = serde_json::from_str(&line).unwrap();
        assert!(said.get("error").is_none(), "{words:?}: {said}");
        said["ok"].clone()
    }
}

#[derive(Default)]
struct App {
    shm: Option<(u32, u32, u32)>,
    buffer_done: bool,
    ready: bool,
    failed: bool,
}

/// What a display shows, as BGRX pixels.
fn copy(queue: &mut EventQueue<App>, app: &mut App, shm: &wl_shm::WlShm, copies: &zwlr_screencopy_manager_v1::ZwlrScreencopyManagerV1, output: &wl_output::WlOutput) -> Vec<u8> {
    *app = App::default();
    let qh = queue.handle();
    let frame = copies.capture_output(0, output, &qh, ());
    let until = |queue: &mut EventQueue<App>, app: &mut App, done: fn(&App) -> bool| {
        let deadline = Instant::now() + Duration::from_secs(10);
        while !done(app) {
            assert!(Instant::now() < deadline, "the copy never came");
            queue.roundtrip(app).unwrap();
            std::thread::sleep(Duration::from_millis(20));
        }
    };
    until(queue, app, |a| a.buffer_done || a.failed);
    let (w, h, stride) = app.shm.expect("no shm buffer offered");
    let len = (stride * h) as usize;
    let file = std::fs::File::from(unsafe { OwnedFd::from_raw_fd(libc::memfd_create(c"lock-touch".as_ptr(), libc::MFD_CLOEXEC)) });
    file.set_len(len as u64).unwrap();
    let pool = shm.create_pool(file.as_fd(), len as i32, &qh, ());
    let buffer = pool.create_buffer(0, w as i32, h as i32, stride as i32, wl_shm::Format::Xrgb8888, &qh, ());
    frame.copy(&buffer);
    until(queue, app, |a| a.ready || a.failed);
    assert!(app.ready, "the copy failed");
    let mut out = vec![0u8; len];
    std::os::unix::fs::FileExt::read_exact_at(&file, &mut out, 0).unwrap();
    out
}

/// How many pixels differ between two copies of a display.
fn changed(a: &[u8], b: &[u8]) -> usize {
    a.chunks(4).zip(b.chunks(4)).filter(|(x, y)| x[..3].iter().zip(&y[..3]).any(|(p, q)| p.abs_diff(*q) > 24)).count()
}

#[test]
#[ignore = "starts a headless Softcore and Rivet Shell's lock screen; run with --ignored"]
fn a_finger_on_another_display_brings_the_lock_screen_there() {
    let shell = PathBuf::from(env!("CARGO_BIN_EXE_softcore")).with_file_name("rivet-shell");
    assert!(shell.exists(), "build Rivet Shell first: cargo build -p rivet-shell ({} isn't there)", shell.display());
    let runtime = std::env::temp_dir().join(format!("softcore-lock-touch-{}", std::process::id()));
    let home = runtime.join("home");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::set_permissions(&runtime, std::os::unix::fs::PermissionsExt::from_mode(0o700)).unwrap();
    let settings = runtime.join("settings");
    std::fs::write(&settings, "xwayland = false\ninput.Side*=output=headless-2\n").unwrap();
    let mut softcore = Command::new(env!("CARGO_BIN_EXE_softcore"))
        .args(["--headless", "--size", "640x480,640x480"])
        .env("XDG_RUNTIME_DIR", &runtime)
        .env("SOFTCORE_CONFIG", &settings)
        .env("SOFTCORE_LOCK_SCREEN", "true")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("DISPLAY")
        .env_remove("SOFTCORE_SOCKET")
        .stdout(Stdio::piped())
        .stdin(Stdio::null())
        .spawn()
        .expect("couldn't start softcore");
    let mut lines = BufReader::new(softcore.stdout.take().unwrap()).lines();
    let mut display = String::new();
    while display.is_empty() {
        let line = lines.next().expect("softcore ended before saying where it is").unwrap();
        if let Some(v) = line.strip_prefix("WAYLAND_DISPLAY=") {
            display = v.to_string();
        }
    }
    std::thread::spawn(move || for _ in lines {});
    let mut run = Running { softcore, lock: None, runtime: runtime.clone(), display };
    // The seat has touch once a touchscreen has been heard of; the lock screen binds it then.
    run.msg(&["debug", "touch", "Side Screen", "cancel"]);
    run.lock = Some(
        Command::new(&shell)
            .arg("lock")
            .env("XDG_RUNTIME_DIR", &runtime)
            .env("WAYLAND_DISPLAY", &run.display)
            .env("HOME", &home)
            .env("XDG_CONFIG_HOME", home.join(".config"))
            .env("XDG_CACHE_HOME", home.join(".cache"))
            .env("XDG_DATA_HOME", home.join(".local/share"))
            .env("DBUS_SESSION_BUS_ADDRESS", "unix:path=/nonexistent")
            .env_remove("DISPLAY")
            .stdin(Stdio::null())
            .spawn()
            .expect("couldn't start the lock screen"),
    );
    let deadline = Instant::now() + Duration::from_secs(20);
    while run.msg(&["lock-state"])["lock_screen"] != true {
        assert!(Instant::now() < deadline, "the screens never locked");
        std::thread::sleep(Duration::from_millis(100));
    }

    let conn = Connection::from_socket(UnixStream::connect(runtime.join(&run.display)).unwrap()).unwrap();
    let (globals, mut queue) = registry_queue_init::<App>(&conn).unwrap();
    let qh = queue.handle();
    let shm: wl_shm::WlShm = globals.bind(&qh, 1..=1, ()).unwrap();
    let copies: zwlr_screencopy_manager_v1::ZwlrScreencopyManagerV1 = globals.bind(&qh, 3..=3, ()).unwrap();
    let outputs: Vec<wl_output::WlOutput> = globals.contents().clone_list().into_iter().filter(|g| g.interface == wl_output::WlOutput::interface().name).map(|g| globals.registry().bind(g.name, 2, &qh, ())).collect();
    assert_eq!(outputs.len(), 2);
    let mut app = App::default();
    // Long enough for both screens to be drawn and the wallpaper read.
    std::thread::sleep(Duration::from_secs(2));
    let before: Vec<Vec<u8>> = outputs.iter().map(|o| copy(&mut queue, &mut app, &shm, &copies, o)).collect();

    // A tap in the middle of the second display.
    let down = run.msg(&["debug", "touch", "Side Screen", "down", "0", "0.5", "0.5"]);
    assert_eq!(down["to"], "touch", "the lock screen didn't take the finger itself");
    run.msg(&["debug", "touch", "Side Screen", "up", "0"]);
    std::thread::sleep(Duration::from_secs(1));
    let after: Vec<Vec<u8>> = outputs.iter().map(|o| copy(&mut queue, &mut app, &shm, &copies, o)).collect();
    let px = 640 * 480;
    let (first, second) = (changed(&before[0], &after[0]), changed(&before[1], &after[1]));
    assert!(first > px / 50 && second > px / 50, "the face didn't move: {first} pixels changed on the first display, {second} on the second");
    assert!(run.msg(&["lock-state"])["locked"] == true, "the tap unlocked the screens");
    if let Some(lock) = &run.lock {
        unsafe { libc::kill(lock.id() as i32, libc::SIGUSR1) };
    }
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for App {
    fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}

delegate_noop!(App: ignore wl_shm::WlShm);
delegate_noop!(App: ignore wl_shm_pool::WlShmPool);
delegate_noop!(App: ignore wl_buffer::WlBuffer);
delegate_noop!(App: ignore wl_output::WlOutput);
delegate_noop!(App: ignore zwlr_screencopy_manager_v1::ZwlrScreencopyManagerV1);

impl Dispatch<zwlr_screencopy_frame_v1::ZwlrScreencopyFrameV1, ()> for App {
    fn event(app: &mut Self, _: &zwlr_screencopy_frame_v1::ZwlrScreencopyFrameV1, event: zwlr_screencopy_frame_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        use zwlr_screencopy_frame_v1::Event;
        match event {
            Event::Buffer { width, height, stride, .. } => app.shm = Some((width, height, stride)),
            Event::BufferDone => app.buffer_done = true,
            Event::Ready { .. } => app.ready = true,
            Event::Failed => app.failed = true,
            _ => {}
        }
    }
}
