//! The programs Softcore runs, end to end on a headless Softcore: one it runs for its answer
//! gives it one (fontconfig's, so its panels are in the desktop's font), and one it starts and
//! doesn't stop for is gone once it has ended, not left as a zombie. Softcore is started by
//! something that ignores SIGCHLD, as some login managers do, which is inherited.
//!
//! Not run by default (it starts a compositor, and needs DejaVu Serif and fontconfig):
//!
//!     cargo test -p softcore --test children -- --ignored --nocapture

use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

struct Running {
    softcore: Child,
    runtime: PathBuf,
    socket: PathBuf,
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.softcore.kill();
        let _ = self.softcore.wait();
        let _ = std::fs::remove_dir_all(&self.runtime);
    }
}

impl Running {
    fn start(name: &str, font: &str) -> Running {
        let runtime = std::env::temp_dir().join(format!("softcore-children-{name}-{}", std::process::id()));
        let config = runtime.join("home/.config");
        std::fs::create_dir_all(config.join("gtk-4.0")).unwrap();
        std::fs::set_permissions(&runtime, PermissionsExt::from_mode(0o700)).unwrap();
        std::fs::write(config.join("gtk-4.0/settings.ini"), format!("[Settings]\ngtk-font-name={font}\n")).unwrap();
        let settings = runtime.join("settings");
        std::fs::write(&settings, "xwayland = false\nanimations = false\n").unwrap();
        let mut command = Command::new(env!("CARGO_BIN_EXE_softcore"));
        command
            .args(["--headless", "--size", "1280x800"])
            .env("XDG_RUNTIME_DIR", &runtime)
            .env("SOFTCORE_CONFIG", &settings)
            .env("HOME", runtime.join("home"))
            .env("XDG_CONFIG_HOME", &config)
            .env_remove("WAYLAND_DISPLAY")
            .env_remove("DISPLAY")
            .env_remove("SOFTCORE_SOCKET")
            .stdout(Stdio::piped())
            .stdin(Stdio::null());
        // SAFETY: signal is async-signal-safe.
        unsafe {
            command.pre_exec(|| {
                libc::signal(libc::SIGCHLD, libc::SIG_IGN);
                Ok(())
            });
        }
        let mut softcore = command.spawn().expect("couldn't start softcore");
        let mut lines = BufReader::new(softcore.stdout.take().unwrap()).lines();
        let socket = loop {
            let line = lines.next().expect("softcore ended before saying where it is").unwrap();
            if let Some(v) = line.strip_prefix("SOFTCORE_SOCKET=") {
                break PathBuf::from(v);
            }
        };
        std::thread::spawn(move || for _ in lines {});
        Running { softcore, runtime, socket }
    }

    fn msg(&self, words: &[&str]) {
        let mut s = UnixStream::connect(&self.socket).unwrap();
        writeln!(s, "{}", serde_json::json!(words)).unwrap();
        let mut line = String::new();
        BufReader::new(s).read_line(&mut line).unwrap();
        assert!(line.contains("\"ok\""), "{words:?}: {line}");
    }

    /// The keys panel, as it is on the screen.
    fn keys(&self) -> Vec<u8> {
        self.msg(&["action", "show-hotkey-overlay"]);
        let file = self.runtime.join("keys.png");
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

    /// Softcore's own programs that have ended and weren't waited for.
    fn zombies(&self) -> usize {
        let softcore = self.softcore.id().to_string();
        let stats = std::fs::read_dir("/proc").unwrap().filter_map(|e| std::fs::read_to_string(e.ok()?.path().join("stat")).ok());
        stats.filter(|s| s.rsplit_once(')').is_some_and(|(_, rest)| rest.split_whitespace().take(2).eq(["Z", softcore.as_str()]))).count()
    }
}

#[test]
#[ignore = "starts a headless Softcore; run with --ignored"]
fn a_running_softcore_draws_in_the_desktops_font() {
    let usual = Running::start("usual", "No Such Font 11").keys();
    let chosen = Running::start("chosen", "DejaVu Serif 11").keys();
    assert!(usual != chosen, "the desktop's font made no difference");
}

#[test]
#[ignore = "starts a headless Softcore; run with --ignored"]
fn a_program_that_ended_is_not_left_behind() {
    let run = Running::start("ended", "No Such Font 11");
    let ran = run.runtime.join("ran");
    for _ in 0..5 {
        run.msg(&["action", "spawn", &format!("echo >> {}", ran.display())]);
    }
    let deadline = Instant::now() + Duration::from_secs(10);
    while std::fs::read_to_string(&ran).unwrap_or_default().lines().count() < 5 || run.zombies() > 0 {
        assert!(Instant::now() < deadline, "{} programs were left behind", run.zombies());
        std::thread::sleep(Duration::from_millis(30));
    }
}
