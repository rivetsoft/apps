//! The keys panel on a screen too short for it, end to end: a headless Softcore, with keys and a
//! finger put on it through 'softcore msg debug' and a wheel turned by a small Wayland client
//! (zwlr_virtual_pointer_v1). Each of them scrolls the panel down and back to where it was.
//! What the panel shows at every size is src/ui.rs's own check.
//!
//! Not run by default (it starts a compositor). Run it with:
//!
//!     cargo test -p softcore --test keys_panel -- --ignored --nocapture

use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::Value;
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_pointer, wl_registry};
use wayland_client::{Connection, Dispatch, QueueHandle, delegate_noop};
use wayland_protocols_wlr::virtual_pointer::v1::client::{zwlr_virtual_pointer_manager_v1::ZwlrVirtualPointerManagerV1, zwlr_virtual_pointer_v1::ZwlrVirtualPointerV1};

struct App;

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for App {
    fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}
delegate_noop!(App: ZwlrVirtualPointerManagerV1);
delegate_noop!(App: ZwlrVirtualPointerV1);

struct Running {
    softcore: Child,
    runtime: PathBuf,
    socket: PathBuf,
    shots: u32,
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.softcore.kill();
        let _ = self.softcore.wait();
        let _ = std::fs::remove_dir_all(&self.runtime);
    }
}

impl Running {
    fn msg(&self, words: &[&str]) {
        let mut s = UnixStream::connect(&self.socket).unwrap();
        writeln!(s, "{}", serde_json::json!(words)).unwrap();
        let mut line = String::new();
        BufReader::new(s).read_line(&mut line).unwrap();
        let said: Value = serde_json::from_str(&line).unwrap();
        assert!(said.get("error").is_none(), "{words:?}: {said}");
    }

    fn press(&self, code: &str) {
        self.msg(&["debug", "key", code, "press"]);
        self.msg(&["debug", "key", code, "release"]);
    }

    /// What the screen shows, once the picture of it is written.
    fn shot(&mut self) -> Vec<u8> {
        self.shots += 1;
        let file = self.runtime.join(format!("{}.png", self.shots));
        self.msg(&["screenshot", file.to_str().unwrap()]);
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            if let Ok(img) = image::open(&file) {
                return img.into_rgb8().into_raw();
            }
            assert!(Instant::now() < deadline, "the picture never came");
            std::thread::sleep(Duration::from_millis(30));
        }
    }
}

#[test]
#[ignore = "starts a headless Softcore; run with --ignored"]
fn keys_the_wheel_and_a_finger_scroll_the_keys_panel() {
    let runtime = std::env::temp_dir().join(format!("softcore-keys-panel-{}", std::process::id()));
    let home = runtime.join("home");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::set_permissions(&runtime, PermissionsExt::from_mode(0o700)).unwrap();
    let settings = runtime.join("settings");
    std::fs::write(&settings, "xwayland = false\nanimations = false\n").unwrap();
    let mut softcore = Command::new(env!("CARGO_BIN_EXE_softcore"))
        .args(["--headless", "--size", "800x480"])
        .env("XDG_RUNTIME_DIR", &runtime)
        .env("SOFTCORE_CONFIG", &settings)
        .env("HOME", &home)
        .env("XDG_CONFIG_HOME", home.join(".config"))
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("DISPLAY")
        .env_remove("SOFTCORE_SOCKET")
        .stdout(Stdio::piped())
        .stdin(Stdio::null())
        .spawn()
        .expect("couldn't start softcore");
    let mut lines = BufReader::new(softcore.stdout.take().unwrap()).lines();
    let mut said = |name: &str| loop {
        let line = lines.next().expect("softcore ended before saying where it is").unwrap();
        if let Some(v) = line.strip_prefix(name) {
            return v.to_string();
        }
    };
    let display = said("WAYLAND_DISPLAY=");
    let socket = PathBuf::from(said("SOFTCORE_SOCKET="));
    std::thread::spawn(move || for _ in lines {});
    let mut run = Running { softcore, runtime: runtime.clone(), socket, shots: 0 };

    let conn = Connection::from_socket(UnixStream::connect(runtime.join(display)).unwrap()).unwrap();
    let (globals, mut queue) = registry_queue_init::<App>(&conn).unwrap();
    let qh = queue.handle();
    let manager: ZwlrVirtualPointerManagerV1 = globals.bind(&qh, 1..=2, ()).unwrap();
    let pointer = manager.create_virtual_pointer(None, &qh, ());
    let mut wheel = |clicks: i32| {
        pointer.axis_source(wl_pointer::AxisSource::Wheel);
        pointer.axis_discrete(0, wl_pointer::Axis::VerticalScroll, 15.0 * clicks as f64, clicks);
        pointer.frame();
        queue.roundtrip(&mut App).unwrap();
    };

    run.msg(&["action", "show-hotkey-overlay"]);
    let top = run.shot();
    // Down and up, then End and Home, by their evdev codes.
    for (there, back) in [("108", "103"), ("107", "102")] {
        run.press(there);
        assert!(run.shot() != top, "key {there} didn't scroll");
        run.press(back);
        assert!(run.shot() == top, "key {back} didn't scroll back");
    }
    wheel(2);
    assert!(run.shot() != top, "the wheel didn't scroll");
    wheel(-2);
    assert!(run.shot() == top, "the wheel didn't scroll back");
    let drag = |run: &Running, from: &str, to: &str| {
        run.msg(&["debug", "touch", "Screen", "down", "0", "0.5", from]);
        run.msg(&["debug", "touch", "Screen", "move", "0", "0.5", to]);
        run.msg(&["debug", "touch", "Screen", "up", "0"]);
    };
    drag(&run, "0.7", "0.4");
    assert!(run.shot() != top, "a finger didn't scroll");
    drag(&run, "0.4", "0.8");
    assert!(run.shot() == top, "a finger didn't scroll back");
}
