//! The session's windows put back, end to end: a headless Softcore with windows in columns,
//! tabs, a second workspace and one floating; Softcore is told to leave, a second one starts
//! on the same folders, starts the apps again and puts each window where it was.
//!
//! - A window goes back to its workspace, its column and its row, at its column's width and
//!   with its tabs; a floating window floats again at its size; the focus is where it was.
//! - An app is started through its desktop entry, and one without an entry by the command
//!   line it had. An app with two windows is started once.
//! - An app that shows no window is given up on, and isn't in the session kept after that, so
//!   it is never started twice.
//!
//! The apps are this program again, run as `a_window_for_the_check` with what to show.
//!
//! Not run by default (it starts a compositor). Run it with:
//!
//!     cargo test -p softcore --test session_restore -- --ignored --nocapture

use std::io::{BufRead, BufReader, Write};
use std::os::fd::{AsFd, FromRawFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::Value;
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_buffer, wl_compositor, wl_registry, wl_shm, wl_shm_pool, wl_surface};
use wayland_client::{Connection, Dispatch, QueueHandle, delegate_noop};
use wayland_protocols::xdg::shell::client::{xdg_surface, xdg_toplevel, xdg_wm_base};

struct Softcore {
    child: Child,
    runtime: PathBuf,
}

impl Drop for Softcore {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// A headless Softcore whose folders are all under `runtime`, so nothing of the desktop this
/// runs under is read or touched.
fn start(runtime: &Path) -> Softcore {
    let mut child = Command::new(env!("CARGO_BIN_EXE_softcore"))
        .args(["--headless", "--size", "1280x800"])
        .env("XDG_RUNTIME_DIR", runtime)
        .env("HOME", runtime.join("home"))
        .env("XDG_STATE_HOME", runtime.join("state"))
        .env("XDG_DATA_HOME", runtime.join("data"))
        .env("XDG_CONFIG_HOME", runtime.join("config"))
        .env("XDG_DATA_DIRS", runtime.join("none"))
        .env("SOFTCORE_CONFIG", runtime.join("settings"))
        .env("SOFTCORE_SESSION", runtime.join("session"))
        .env("SOFTCORE_SESSION_WAIT", "8")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("DISPLAY")
        .env_remove("SOFTCORE_SOCKET")
        .env_remove("DBUS_SESSION_BUS_ADDRESS")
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
    let s = Softcore { child, runtime: runtime.to_path_buf() };
    assert!(runtime.join(&display).exists());
    s
}

impl Softcore {
    fn socket(&self) -> PathBuf {
        std::fs::read_dir(&self.runtime).unwrap().filter_map(Result::ok).map(|e| e.path()).find(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("softcore.") && n.to_string_lossy().ends_with(".sock"))).expect("softcore's socket")
    }

    fn display(&self) -> String {
        std::fs::read_dir(&self.runtime).unwrap().filter_map(Result::ok).map(|e| e.file_name().to_string_lossy().into_owned()).find(|n| n.starts_with("wayland-") && !n.ends_with(".lock")).expect("softcore's display")
    }

    /// Ask over Softcore's socket, as `softcore msg -j` does.
    fn msg(&self, words: &[&str]) -> Value {
        let mut s = UnixStream::connect(self.socket()).unwrap();
        writeln!(s, "{}", serde_json::json!(words)).unwrap();
        let mut line = String::new();
        BufReader::new(s).read_line(&mut line).unwrap();
        let said: Value = serde_json::from_str(&line).unwrap();
        assert!(said.get("error").is_none(), "{words:?}: {said}");
        said["ok"].clone()
    }

    fn action(&self, words: &[&str]) {
        self.msg(&[&["action"], words].concat());
    }

    fn windows(&self) -> Vec<Value> {
        self.msg(&["windows"]).as_array().cloned().unwrap_or_default()
    }

    fn window(&self, title: &str) -> Value {
        self.windows().into_iter().find(|w| w["title"] == title).unwrap_or_else(|| panic!("no window {title:?}"))
    }

    fn focus(&self, title: &str) {
        let id = self.window(title)["id"].to_string();
        self.action(&["focus-window", "--id", &id]);
    }

    /// One of the apps, started as a person would: `spec` is APP:TITLE[,TITLE].
    fn open(&self, spec: &str) -> Child {
        let n = self.windows().len() + spec.split(':').nth(1).unwrap().split(',').count();
        let child = Command::new(std::env::current_exe().unwrap()).args(app_args(spec)).env("XDG_RUNTIME_DIR", &self.runtime).env("WAYLAND_DISPLAY", self.display()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
        self.until(&format!("{spec} is open"), || self.windows().len() == n);
        child
    }

    fn until(&self, what: &str, done: impl Fn() -> bool) {
        let deadline = Instant::now() + Duration::from_secs(40);
        while !done() {
            assert!(Instant::now() < deadline, "never happened: {what}");
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// Tell it to leave, as a logout does, and wait until it has.
    fn leave(mut self) {
        unsafe { libc::kill(self.child.id() as i32, libc::SIGTERM) };
        let _ = self.child.wait();
    }
}

/// How this program is run as one of the apps.
fn app_args(spec: &str) -> Vec<String> {
    vec!["--ignored".into(), "--exact".into(), "a_window_for_the_check".into(), format!("window:{spec}")]
}

/// The kept windows, by title: each one's place, without what differs from run to run.
fn kept(file: &Path) -> std::collections::BTreeMap<String, Value> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(file).expect("the session's file")).unwrap();
    v["windows"].as_array().unwrap().iter().map(|w| (w["title"].as_str().unwrap().to_string(), serde_json::json!({"app_id": w["app_id"], "workspace": w["workspace"], "output": w["output"], "column": w["column"], "floating": w["floating"], "focused": w["focused"]}))).collect()
}

#[test]
#[ignore = "starts a headless Softcore; run with --ignored"]
fn the_windows_of_a_session_go_back_where_they_were() {
    let runtime = std::env::temp_dir().join(format!("softcore-session-check-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&runtime);
    let apps = runtime.join("data/applications");
    std::fs::create_dir_all(&apps).unwrap();
    std::fs::create_dir_all(runtime.join("home")).unwrap();
    std::fs::set_permissions(&runtime, std::os::unix::fs::PermissionsExt::from_mode(0o700)).unwrap();
    std::fs::write(runtime.join("settings"), "xwayland = false\nsession_restore = always\nanimations = false\n").unwrap();
    let exe = std::env::current_exe().unwrap();
    // Files and Edit have desktop entries; Gone's entry starts nothing that shows a window;
    // Term and Float have none, and are started by the command line they had.
    for (app, spec) in [("check.files", "check.files:Pictures"), ("check.edit", "check.edit:notes.md,todo.md")] {
        std::fs::write(apps.join(format!("{app}.desktop")), format!("[Desktop Entry]\nType=Application\nName={app}\nExec=\"{}\" {}\n", exe.display(), app_args(spec).join(" "))).unwrap();
    }
    std::fs::write(apps.join("check.gone.desktop"), "[Desktop Entry]\nType=Application\nName=Gone\nExec=true\n").unwrap();
    let file = runtime.join("session");

    // The session: Pictures | notes.md and todo.md as tabs | Gone, with Float floating over
    // them, and Term on the second workspace with the focus.
    let first = start(&runtime);
    let mut children = vec![first.open("check.files:Pictures"), first.open("check.edit:notes.md,todo.md"), first.open("check.term:Term"), first.open("check.gone:Gone"), first.open("check.float:Float")];
    first.focus("Float");
    first.action(&["toggle-window-floating"]);
    first.focus("todo.md");
    first.action(&["consume-or-expel-window-left"]);
    first.action(&["toggle-column-tabbed-display"]);
    first.focus("Pictures");
    first.action(&["set-column-width", "30%"]);
    first.focus("Term");
    first.action(&["move-column-to-workspace", "2"]);
    first.msg(&["session", "save"]);
    let before = kept(&file);
    println!("kept: {}", serde_json::to_string_pretty(&before).unwrap());
    assert_eq!(before.len(), 6);
    assert_eq!(before["Pictures"]["column"]["index"], 0);
    assert_eq!((&before["notes.md"]["column"]["index"], &before["notes.md"]["column"]["row"], &before["notes.md"]["column"]["tabbed"]), (&serde_json::json!(1), &serde_json::json!(0), &serde_json::json!(true)));
    assert_eq!((&before["todo.md"]["column"]["index"], &before["todo.md"]["column"]["row"]), (&serde_json::json!(1), &serde_json::json!(1)));
    assert_eq!(before["Gone"]["column"]["index"], 2);
    assert_eq!(before["Term"]["workspace"], 1);
    assert_eq!(before["Term"]["focused"], true);
    assert!(before["Float"]["floating"].is_object() && before["Float"]["column"].is_null());

    // Logging out: Softcore is told to leave while the apps are still there, and keeps them.
    std::fs::remove_file(&file).unwrap();
    first.leave();
    for c in &mut children {
        let _ = c.wait();
    }
    assert_eq!(kept(&file), before, "what Softcore keeps as it leaves");

    // Logging in: the apps start again, and each window goes back.
    let second = start(&runtime);
    second.until("the windows are back", || second.windows().len() == 5 && second.msg(&["session"])["waiting_for"].as_array().is_some_and(|w| w.len() == 1));
    assert_eq!(second.msg(&["session"])["waiting_for"][0]["app_id"], "check.gone");
    let w = |title: &str| second.window(title);
    assert_eq!(w("Pictures")["layout"]["pos_in_scrolling_layout"], serde_json::json!([1, 1]));
    assert_eq!(w("notes.md")["layout"]["pos_in_scrolling_layout"], serde_json::json!([2, 1]));
    assert_eq!(w("todo.md")["layout"]["pos_in_scrolling_layout"], serde_json::json!([2, 2]));
    assert_eq!(w("Float")["is_floating"], true);
    assert_eq!(w("Term")["is_focused"], true);
    assert_eq!(w("Pictures")["workspace_id"], w("notes.md")["workspace_id"]);
    assert_eq!(w("Pictures")["workspace_id"], w("Float")["workspace_id"]);
    assert_ne!(w("Pictures")["workspace_id"], w("Term")["workspace_id"]);
    // Edit is one program with two windows: started once.
    assert_eq!(w("notes.md")["pid"], w("todo.md")["pid"]);

    // Gone never shows: it is given up on, and what is kept from then on is the five that came,
    // each where it was.
    second.until("Gone is given up on", || second.msg(&["session"])["restoring"] == false);
    assert_eq!(second.msg(&["session"])["waiting_for"], serde_json::json!([]));
    let after = kept(&file);
    println!("kept after: {}", serde_json::to_string_pretty(&after).unwrap());
    let mut expected = before.clone();
    expected.remove("Gone");
    assert_eq!(after, expected);
    assert!(!runtime.join("session.restoring").exists());
    second.leave();
    let _ = std::fs::remove_dir_all(&runtime);
}

/// One of the check's apps: `window:APP:TITLE[,TITLE]` among the arguments opens a window for
/// each title and stays until Softcore goes. Without it (the whole file run with --ignored),
/// nothing.
#[test]
#[ignore = "an app for the check above, which runs it"]
fn a_window_for_the_check() {
    let Some(spec) = std::env::args().find_map(|a| a.strip_prefix("window:").map(str::to_string)) else { return };
    let (app_id, titles) = spec.split_once(':').unwrap();
    let conn = Connection::connect_to_env().unwrap();
    let (globals, mut queue) = registry_queue_init::<App>(&conn).unwrap();
    let qh = queue.handle();
    let compositor: wl_compositor::WlCompositor = globals.bind(&qh, 4..=6, ()).unwrap();
    let shm: wl_shm::WlShm = globals.bind(&qh, 1..=1, ()).unwrap();
    let wm: xdg_wm_base::XdgWmBase = globals.bind(&qh, 1..=5, ()).unwrap();
    let mut app = App::default();
    let mut windows = Vec::new();
    for (i, title) in titles.split(',').enumerate() {
        let surface = compositor.create_surface(&qh, ());
        let xdg = wm.get_xdg_surface(&surface, &qh, i);
        let toplevel = xdg.get_toplevel(&qh, i);
        toplevel.set_app_id(app_id.into());
        toplevel.set_title(title.into());
        surface.commit();
        app.windows.push(Window::default());
        windows.push((surface, xdg, toplevel));
    }
    // Until Softcore goes, or closes the last window.
    while queue.blocking_dispatch(&mut app).is_ok() && !app.closed {
        for (i, (surface, _, _)) in windows.iter().enumerate() {
            let w = &mut app.windows[i];
            if w.configured && !w.shown {
                w.shown = true;
                let (width, height) = if w.size.0 > 0 && w.size.1 > 0 { w.size } else { (320, 240) };
                let len = (width * height * 4) as usize;
                let file = std::fs::File::from(unsafe { OwnedFd::from_raw_fd(libc::memfd_create(c"session-check".as_ptr(), libc::MFD_CLOEXEC)) });
                file.set_len(len as u64).unwrap();
                let pool = shm.create_pool(file.as_fd(), len as i32, &qh, ());
                let buffer = pool.create_buffer(0, width, height, width * 4, wl_shm::Format::Xrgb8888, &qh, ());
                surface.attach(Some(&buffer), 0, 0);
                surface.damage_buffer(0, 0, width, height);
                surface.commit();
            }
        }
        let _ = conn.flush();
    }
}

#[derive(Default)]
struct App {
    windows: Vec<Window>,
    closed: bool,
}

#[derive(Default)]
struct Window {
    configured: bool,
    shown: bool,
    size: (i32, i32),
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

impl Dispatch<xdg_surface::XdgSurface, usize> for App {
    fn event(app: &mut Self, xdg: &xdg_surface::XdgSurface, event: xdg_surface::Event, i: &usize, _: &Connection, _: &QueueHandle<Self>) {
        if let xdg_surface::Event::Configure { serial } = event {
            xdg.ack_configure(serial);
            app.windows[*i].configured = true;
        }
    }
}

impl Dispatch<xdg_toplevel::XdgToplevel, usize> for App {
    fn event(app: &mut Self, _: &xdg_toplevel::XdgToplevel, event: xdg_toplevel::Event, i: &usize, _: &Connection, _: &QueueHandle<Self>) {
        match event {
            xdg_toplevel::Event::Configure { width, height, .. } => app.windows[*i].size = (width, height),
            xdg_toplevel::Event::Close => app.closed = true,
            _ => {}
        }
    }
}

delegate_noop!(App: ignore wl_compositor::WlCompositor);
delegate_noop!(App: ignore wl_surface::WlSurface);
delegate_noop!(App: ignore wl_shm::WlShm);
delegate_noop!(App: ignore wl_shm_pool::WlShmPool);
delegate_noop!(App: ignore wl_buffer::WlBuffer);
