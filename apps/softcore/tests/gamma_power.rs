//! wlr-gamma-control and wlr-output-power-management, end to end: small Wayland clients
//! against a headless Softcore, checked through what they're told and `softcore msg outputs`.
//!
//! - Night light: one program at a time has a display's gamma, a second is told it failed; the
//!   ramp set is the one Softcore holds; a table too short is a protocol error; the ramp comes
//!   off when its program quits, and the display is free again. A display showing HDR takes
//!   no ramp.
//! - Display power: a control is told the display's mode at once, and every control is told
//!   when anyone (another program, or `softcore msg action`) turns it off or on.
//!
//! Not run by default (it starts a compositor). Run it with:
//!
//!     cargo test -p softcore --test gamma_power -- --ignored --nocapture

use std::io::{BufRead, BufReader, Write};
use std::os::fd::{AsFd, FromRawFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

use serde_json::Value;
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_output, wl_registry};
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle, WEnum, delegate_noop};
use wayland_protocols_wlr::gamma_control::v1::client::{zwlr_gamma_control_manager_v1, zwlr_gamma_control_v1};
use wayland_protocols_wlr::output_power_management::v1::client::{zwlr_output_power_manager_v1, zwlr_output_power_v1};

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

fn start(tag: &str, hdr: bool) -> Softcore {
    let runtime = std::env::temp_dir().join(format!("softcore-{tag}-check-{}", std::process::id()));
    std::fs::create_dir_all(&runtime).unwrap();
    std::fs::set_permissions(&runtime, std::os::unix::fs::PermissionsExt::from_mode(0o700)).unwrap();
    let settings = runtime.join("settings");
    std::fs::write(&settings, "xwayland = false\n").unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_softcore"))
        .args(["--headless", "--size", "320x240"])
        .env("XDG_RUNTIME_DIR", &runtime)
        .env("SOFTCORE_CONFIG", &settings)
        .env("SOFTCORE_HEADLESS_HDR", if hdr { "1" } else { "0" })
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
        let v: Value = serde_json::from_str(&line).unwrap();
        v["ok"].clone()
    }

    fn output(&self) -> Value {
        self.msg(&["outputs"])["headless"].clone()
    }

    fn connect(&self) -> Client {
        let stream = UnixStream::connect(self.runtime.join(&self.display)).unwrap();
        let conn = Connection::from_socket(stream).unwrap();
        let (globals, queue) = registry_queue_init::<App>(&conn).unwrap();
        let qh = queue.handle();
        let output: wl_output::WlOutput = globals.bind(&qh, 1..=4, ()).unwrap();
        let gamma: zwlr_gamma_control_manager_v1::ZwlrGammaControlManagerV1 = globals.bind(&qh, 1..=1, ()).unwrap();
        let power: zwlr_output_power_manager_v1::ZwlrOutputPowerManagerV1 = globals.bind(&qh, 1..=1, ()).unwrap();
        Client { conn, queue, app: App::default(), output, gamma, power }
    }
}

#[derive(Default)]
struct App {
    gamma_size: Option<u32>,
    gamma_failed: bool,
    modes: Vec<u32>,
    power_failed: bool,
}

struct Client {
    conn: Connection,
    queue: EventQueue<App>,
    app: App,
    output: wl_output::WlOutput,
    gamma: zwlr_gamma_control_manager_v1::ZwlrGammaControlManagerV1,
    power: zwlr_output_power_manager_v1::ZwlrOutputPowerManagerV1,
}

impl Client {
    fn roundtrip(&mut self) {
        self.queue.roundtrip(&mut self.app).unwrap();
    }
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for App {
    fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}
delegate_noop!(App: ignore wl_output::WlOutput);
delegate_noop!(App: zwlr_gamma_control_manager_v1::ZwlrGammaControlManagerV1);
delegate_noop!(App: zwlr_output_power_manager_v1::ZwlrOutputPowerManagerV1);

impl Dispatch<zwlr_gamma_control_v1::ZwlrGammaControlV1, ()> for App {
    fn event(app: &mut Self, _: &zwlr_gamma_control_v1::ZwlrGammaControlV1, event: zwlr_gamma_control_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match event {
            zwlr_gamma_control_v1::Event::GammaSize { size } => app.gamma_size = Some(size),
            zwlr_gamma_control_v1::Event::Failed => app.gamma_failed = true,
            _ => {}
        }
    }
}

impl Dispatch<zwlr_output_power_v1::ZwlrOutputPowerV1, ()> for App {
    fn event(app: &mut Self, _: &zwlr_output_power_v1::ZwlrOutputPowerV1, event: zwlr_output_power_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match event {
            zwlr_output_power_v1::Event::Mode { mode: WEnum::Value(m) } => app.modes.push(m as u32),
            zwlr_output_power_v1::Event::Failed => app.power_failed = true,
            _ => {}
        }
    }
}

/// A gamma table in a memfd: `size` entries each of red, green and blue, each channel a
/// straight line to its top.
fn table(size: usize, top: [f64; 3], entries: usize) -> std::fs::File {
    let fd = unsafe { OwnedFd::from_raw_fd(libc::memfd_create(c"gamma-check".as_ptr(), libc::MFD_CLOEXEC)) };
    let mut file = std::fs::File::from(fd);
    let bytes: Vec<u8> = top.iter().flat_map(|t| (0..size).map(move |i| (t * i as f64 / (size - 1) as f64 * 65535.0).round() as u16)).take(entries).flat_map(|v| v.to_ne_bytes()).collect();
    file.write_all(&bytes).unwrap();
    file
}

#[test]
#[ignore = "starts a headless Softcore"]
fn night_light_is_one_programs_at_a_time_and_comes_off_when_it_quits() {
    let sc = start("gamma", false);
    let mut a = sc.connect();
    let control = a.gamma.get_gamma_control(&a.output, &a.queue.handle(), ());
    a.roundtrip();
    assert_eq!(a.app.gamma_size, Some(256));
    assert!(!a.app.gamma_failed);

    let mut b = sc.connect();
    let _second = b.gamma.get_gamma_control(&b.output, &b.queue.handle(), ());
    b.roundtrip();
    assert!(b.app.gamma_failed, "a second program got the display's gamma");

    let file = table(256, [1.0, 0.8, 0.5], 768);
    control.set_gamma(file.as_fd());
    a.roundtrip();
    assert!(!a.app.gamma_failed);
    let g = &sc.output()["gamma"];
    assert_eq!(g["size"], 256);
    assert_eq!(g["set"], true);
    assert_eq!(g["white"], serde_json::json!([1.0, 0.8, 0.5]), "{g}");

    // The program quits: its ramp comes off, and the display is free for the next.
    drop(control);
    drop(a);
    b.roundtrip();
    assert_eq!(sc.output()["gamma"], Value::Null);
    let mut c = sc.connect();
    let control = c.gamma.get_gamma_control(&c.output, &c.queue.handle(), ());
    c.roundtrip();
    assert_eq!(c.app.gamma_size, Some(256));

    // A table too short is the program's mistake.
    let short = table(256, [1.0, 1.0, 1.0], 700);
    control.set_gamma(short.as_fd());
    assert!(c.queue.roundtrip(&mut c.app).is_err(), "a short table was taken");
    let _ = c.conn.protocol_error().expect("a protocol error");
    b.roundtrip();
    assert_eq!(sc.output()["gamma"], Value::Null);
}

/// Frames drawn for the display once nothing has changed for a while.
fn settled_frames(sc: &Softcore) -> u64 {
    let mut last = sc.output()["frames"].as_u64().unwrap();
    loop {
        std::thread::sleep(std::time::Duration::from_millis(200));
        let now = sc.output()["frames"].as_u64().unwrap();
        if now == last {
            return now;
        }
        last = now;
    }
}

/// A display's gamma tables reach the hardware with a commit, and on a real display only a
/// frame commits: a ramp set or taken off with nothing moving on screen has to bring one.
#[test]
#[ignore = "starts a headless Softcore"]
fn a_ramp_set_or_taken_off_on_an_idle_display_brings_a_frame() {
    let sc = start("gamma-idle", false);
    let mut a = sc.connect();
    let control = a.gamma.get_gamma_control(&a.output, &a.queue.handle(), ());
    a.roundtrip();
    let before = settled_frames(&sc);
    assert_eq!(settled_frames(&sc), before, "the display kept drawing with nothing moving");

    let file = table(256, [1.0, 0.8, 0.5], 768);
    control.set_gamma(file.as_fd());
    a.roundtrip();
    let set = settled_frames(&sc);
    assert!(set > before, "setting a ramp on an idle display drew no frame");

    control.destroy();
    a.roundtrip();
    assert_eq!(sc.output()["gamma"], Value::Null);
    assert!(settled_frames(&sc) > set, "taking a ramp off an idle display drew no frame");
}

#[test]
#[ignore = "starts a headless Softcore"]
fn a_display_showing_hdr_takes_no_ramp() {
    let sc = start("gamma-hdr", true);
    let mut a = sc.connect();
    let _control = a.gamma.get_gamma_control(&a.output, &a.queue.handle(), ());
    a.roundtrip();
    assert!(a.app.gamma_failed);
    assert_eq!(a.app.gamma_size, None);
}

#[test]
#[ignore = "starts a headless Softcore"]
fn every_control_hears_when_a_display_turns_off_and_on() {
    let sc = start("power", false);
    let mut a = sc.connect();
    let mut b = sc.connect();
    let pa = a.power.get_output_power(&a.output, &a.queue.handle(), ());
    let _pb = b.power.get_output_power(&b.output, &b.queue.handle(), ());
    a.roundtrip();
    b.roundtrip();
    assert_eq!(a.app.modes, [1]);
    assert_eq!(b.app.modes, [1]);
    assert_eq!(sc.output()["power"], "on");

    pa.set_mode(zwlr_output_power_v1::Mode::Off);
    a.roundtrip();
    b.roundtrip();
    assert_eq!(sc.output()["power"], "off");
    a.roundtrip();
    b.roundtrip();
    assert_eq!(a.app.modes, [1, 0]);
    assert_eq!(b.app.modes, [1, 0]);

    sc.msg(&["action", "power-on-monitors"]);
    assert_eq!(sc.output()["power"], "on");
    a.roundtrip();
    b.roundtrip();
    assert_eq!(b.app.modes, [1, 0, 1]);

    sc.msg(&["action", "power-off-monitors"]);
    a.roundtrip();
    b.roundtrip();
    assert_eq!(a.app.modes, [1, 0, 1, 0]);
    assert!(!a.app.power_failed && !b.app.power_failed);
}
