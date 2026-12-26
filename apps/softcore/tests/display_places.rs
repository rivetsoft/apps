//! Where displays go, end to end: a headless Softcore with two displays in memory, unplugged
//! and plugged in again through `softcore msg debug`, read back with `softcore msg outputs`.
//!
//! - A display that goes and comes back is where it was, not to the right of the others.
//! - A display never seen before goes to the right of the others.
//!
//! Not run by default (it starts a compositor). Run it with:
//!
//!     cargo test -p softcore --test display_places -- --ignored --nocapture

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

use serde_json::Value;

struct Softcore {
    child: Child,
    runtime: PathBuf,
}

impl Drop for Softcore {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_dir_all(&self.runtime);
    }
}

fn start() -> Softcore {
    let runtime = std::env::temp_dir().join(format!("softcore-places-check-{}", std::process::id()));
    std::fs::create_dir_all(&runtime).unwrap();
    std::fs::set_permissions(&runtime, std::os::unix::fs::PermissionsExt::from_mode(0o700)).unwrap();
    let settings = runtime.join("settings");
    std::fs::write(&settings, "xwayland = false\n").unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_softcore"))
        .args(["--headless", "--size", "1280x800,1024x768"])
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
    loop {
        let line = lines.next().expect("softcore ended before saying where it is").unwrap();
        if line.starts_with("WAYLAND_DISPLAY=") {
            break;
        }
    }
    std::thread::spawn(move || for _ in lines {});
    Softcore { child, runtime }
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
        assert!(v.get("error").is_none(), "softcore msg {words:?}: {v}");
        v["ok"].clone()
    }

    /// Where a display is: its top-left corner, as `softcore msg outputs` says.
    fn place(&self, name: &str) -> (i64, i64) {
        let logical = &self.msg(&["outputs"])[name]["logical"];
        (logical["x"].as_i64().unwrap_or_else(|| panic!("{name} has no place")), logical["y"].as_i64().unwrap())
    }
}

#[test]
#[ignore = "starts a headless Softcore; run with --ignored"]
fn a_display_unplugged_and_plugged_in_again_is_back_where_it_was() {
    let sc = start();
    let first = sc.place("headless");
    let second = sc.place("headless-2");
    assert_eq!(first, (0, 0));
    assert_eq!(second, (1280, 0));

    sc.msg(&["debug", "unplug", "headless"]);
    assert!(sc.msg(&["outputs"]).get("headless").is_none(), "headless is still listed after it was unplugged");
    assert_eq!(sc.place("headless-2"), second, "the display left moved");

    sc.msg(&["debug", "plug", "headless", "1280x800"]);
    assert_eq!(sc.place("headless"), first, "it came back somewhere else");
    assert_eq!(sc.place("headless-2"), second);

    sc.msg(&["debug", "plug", "headless-3", "800x600"]);
    assert_eq!(sc.place("headless-3"), (2304, 0), "a new display isn't to the right of the others");
}
