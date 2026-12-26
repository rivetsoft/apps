//! Touchscreens and pen tablets, end to end: small Wayland clients against a headless Softcore,
//! with fingers and a pen put on it through 'softcore msg debug touch' and 'debug pen'.
//!
//! - An app that takes touch gets each finger where it is on its window; one that doesn't
//!   gets clicks. Three fingers are Softcore's, and the app hears its own were taken back.
//! - One finger in from the top edge opens the overview, and from the bottom edge runs the
//!   launcher; a tap on the edge is still a tap.
//! - An app that takes pens gets the tablet, the pen with its pressure, its tip and buttons,
//!   and an eraser as an eraser; one that doesn't gets clicks, the buttons as the settings say.
//! - A touchscreen named in the settings lies over the display its line gives it.
//! - A tablet's pad, put on it through 'debug pad': an app that takes pens hears of the pad,
//!   its buttons, rings and strips in their groups, and gets them while it has the keyboard,
//!   told the pad is the tablet's; each group says its mode first.
//!
//! Not run by default (it starts a compositor). Run it with:
//!
//!     cargo test -p softcore --test touch_tablet -- --ignored --nocapture

use std::io::{BufRead, BufReader, Write};
use std::os::fd::{AsFd, FromRawFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::Value;
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_buffer, wl_compositor, wl_pointer, wl_registry, wl_seat, wl_shm, wl_shm_pool, wl_surface, wl_touch};
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle, WEnum, delegate_noop, event_created_child};
use wayland_protocols::wp::tablet::zv2::client::{zwp_tablet_manager_v2, zwp_tablet_pad_group_v2, zwp_tablet_pad_ring_v2, zwp_tablet_pad_strip_v2, zwp_tablet_pad_v2, zwp_tablet_seat_v2, zwp_tablet_tool_v2, zwp_tablet_v2};
use wayland_protocols::xdg::shell::client::{xdg_surface, xdg_toplevel, xdg_wm_base};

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

/// A headless Softcore of its own for the check called 'name', with these displays and
/// these lines in its settings.
fn start(name: &str, sizes: &str, settings: &str) -> Softcore {
    let runtime = std::env::temp_dir().join(format!("softcore-touch-check-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&runtime).unwrap();
    std::fs::set_permissions(&runtime, std::os::unix::fs::PermissionsExt::from_mode(0o700)).unwrap();
    let file = runtime.join("settings");
    std::fs::write(&file, format!("xwayland = false\n{settings}")).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_softcore"))
        .args(["--headless", "--size", sizes])
        .env("XDG_RUNTIME_DIR", &runtime)
        .env("SOFTCORE_CONFIG", &file)
        // What a swipe for the launcher runs: here, only a mark that it did.
        .env("SOFTCORE_LAUNCHER", format!("touch '{}'", runtime.join("launcher-opened").display()))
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
    /// Ask over Softcore's socket, as 'softcore msg -j' does: what it answered.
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

    /// A finger on the touchscreen called 'name': down or moved to a place from 0 to 1
    /// across and down it. Where that is on the displays.
    fn finger(&self, name: &str, verb: &str, slot: u32, (x, y): (f64, f64)) -> (f64, f64) {
        let at = self.msg(&["debug", "touch", name, verb, &slot.to_string(), &x.to_string(), &y.to_string()]);
        (at["x"].as_f64().unwrap(), at["y"].as_f64().unwrap())
    }

    fn lift(&self, name: &str, slot: u32) {
        self.msg(&["debug", "touch", name, "up", &slot.to_string()]);
    }

    fn pen(&self, words: &[&str]) -> Value {
        self.msg(&[&["debug", "pen", "Tablet"], words].concat())
    }

    fn overview(&self) -> bool {
        self.msg(&["overview-state"])["is_open"] == true
    }

    /// The first window's place on its display: left, top, width and height.
    fn window(&self) -> (f64, f64, f64, f64) {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let on = self.msg(&["windows"])[0]["on_screen"].clone();
            if let (Some(x), Some(y), Some(w), Some(h)) = (on["x"].as_f64(), on["y"].as_f64(), on["width"].as_f64(), on["height"].as_f64()) {
                return (x, y, w, h);
            }
            assert!(Instant::now() < deadline, "the window never showed");
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// A client with a window. 'touch' and 'pens': whether it takes fingers and pens.
    fn connect(&self, touch: bool, pens: bool) -> Client {
        // The seat has touch once a touchscreen is there: here, once one has been heard of.
        self.msg(&["debug", "touch", "Screen", "cancel"]);
        let stream = UnixStream::connect(self.runtime.join(&self.display)).unwrap();
        let conn = Connection::from_socket(stream).unwrap();
        let (globals, queue) = registry_queue_init::<App>(&conn).unwrap();
        let qh = queue.handle();
        let compositor: wl_compositor::WlCompositor = globals.bind(&qh, 4..=6, ()).unwrap();
        let shm: wl_shm::WlShm = globals.bind(&qh, 1..=1, ()).unwrap();
        let wm: xdg_wm_base::XdgWmBase = globals.bind(&qh, 1..=5, ()).unwrap();
        let seat: wl_seat::WlSeat = globals.bind(&qh, 1..=7, ()).unwrap();
        let _pointer = seat.get_pointer(&qh, ());
        let _touch = touch.then(|| seat.get_touch(&qh, ()));
        let _tablets = pens.then(|| {
            let manager: zwp_tablet_manager_v2::ZwpTabletManagerV2 = globals.bind(&qh, 1..=1, ()).unwrap();
            manager.get_tablet_seat(&seat, &qh, ())
        });
        let mut c = Client { _conn: conn, queue, app: App::default(), _pointer, _touch, _tablets };
        // The window.
        let surface = compositor.create_surface(&qh, ());
        let xdg = wm.get_xdg_surface(&surface, &qh, ());
        let toplevel = xdg.get_toplevel(&qh, ());
        toplevel.set_title("touch check".into());
        surface.commit();
        c.until("the window's configure", |a| a.configured.is_some());
        xdg.ack_configure(c.app.configured.take().unwrap());
        let (w, h) = if c.app.size.0 > 0 && c.app.size.1 > 0 { c.app.size } else { (300, 200) };
        let len = (w * h * 4) as usize;
        let fd = unsafe { OwnedFd::from_raw_fd(libc::memfd_create(c"touch-check".as_ptr(), libc::MFD_CLOEXEC)) };
        let file = std::fs::File::from(fd);
        file.set_len(len as u64).unwrap();
        let pool = shm.create_pool(file.as_fd(), len as i32, &qh, ());
        let buffer = pool.create_buffer(0, w, h, w * 4, wl_shm::Format::Xrgb8888, &qh, ());
        surface.attach(Some(&buffer), 0, 0);
        surface.damage_buffer(0, 0, w, h);
        surface.commit();
        c.settle();
        c.app.log.clear();
        c
    }
}

/// What the client heard, a line for each event.
#[derive(Default)]
struct App {
    configured: Option<u32>,
    size: (i32, i32),
    log: Vec<String>,
    /// The tablets' names, by their object.
    tablets: Vec<(wayland_client::backend::ObjectId, String)>,
    /// The pad's groups, in the order they came.
    groups: Vec<wayland_client::backend::ObjectId>,
    /// The tablet whose pad is on the window now, and the mode each of the pad's groups is in.
    pad_on: Option<String>,
    modes: Vec<u32>,
}

struct Client {
    _conn: Connection,
    queue: EventQueue<App>,
    app: App,
    _pointer: wl_pointer::WlPointer,
    _touch: Option<wl_touch::WlTouch>,
    _tablets: Option<zwp_tablet_seat_v2::ZwpTabletSeatV2>,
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

    /// What it has heard since the last time, with the pointer's own wanderings left out.
    fn heard(&mut self) -> Vec<String> {
        self.settle();
        std::mem::take(&mut self.app.log).into_iter().filter(|l| !l.starts_with("pointer enter") && !l.starts_with("pointer leave") && !l.starts_with("pointer motion")).collect()
    }
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for App {
    fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}

delegate_noop!(App: ignore wl_compositor::WlCompositor);
delegate_noop!(App: ignore wl_shm::WlShm);
delegate_noop!(App: ignore wl_shm_pool::WlShmPool);
delegate_noop!(App: ignore wl_buffer::WlBuffer);
delegate_noop!(App: ignore wl_surface::WlSurface);
delegate_noop!(App: ignore wl_seat::WlSeat);
delegate_noop!(App: ignore zwp_tablet_manager_v2::ZwpTabletManagerV2);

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

impl Dispatch<wl_pointer::WlPointer, ()> for App {
    fn event(app: &mut Self, _: &wl_pointer::WlPointer, event: wl_pointer::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match event {
            wl_pointer::Event::Enter { .. } => app.log.push("pointer enter".into()),
            wl_pointer::Event::Leave { .. } => app.log.push("pointer leave".into()),
            wl_pointer::Event::Motion { surface_x, surface_y, .. } => app.log.push(format!("pointer motion {surface_x:.0} {surface_y:.0}")),
            wl_pointer::Event::Button { button, state, .. } => app.log.push(format!("pointer button {button:#x} {}", if state == WEnum::Value(wl_pointer::ButtonState::Pressed) { "press" } else { "release" })),
            _ => {}
        }
    }
}

impl Dispatch<wl_touch::WlTouch, ()> for App {
    fn event(app: &mut Self, _: &wl_touch::WlTouch, event: wl_touch::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match event {
            wl_touch::Event::Down { id, x, y, .. } => app.log.push(format!("touch down {id} {x:.0} {y:.0}")),
            wl_touch::Event::Motion { id, x, y, .. } => app.log.push(format!("touch motion {id} {x:.0} {y:.0}")),
            wl_touch::Event::Up { id, .. } => app.log.push(format!("touch up {id}")),
            wl_touch::Event::Frame => app.log.push("touch frame".into()),
            wl_touch::Event::Cancel => app.log.push("touch cancel".into()),
            _ => {}
        }
    }
}

impl Dispatch<zwp_tablet_seat_v2::ZwpTabletSeatV2, ()> for App {
    fn event(app: &mut Self, _: &zwp_tablet_seat_v2::ZwpTabletSeatV2, event: zwp_tablet_seat_v2::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match event {
            zwp_tablet_seat_v2::Event::TabletAdded { .. } => app.log.push("tablet added".into()),
            zwp_tablet_seat_v2::Event::ToolAdded { .. } => app.log.push("tool added".into()),
            zwp_tablet_seat_v2::Event::PadAdded { .. } => app.log.push("pad added".into()),
            _ => {}
        }
    }

    event_created_child!(App, zwp_tablet_seat_v2::ZwpTabletSeatV2, [
        zwp_tablet_seat_v2::EVT_TABLET_ADDED_OPCODE => (zwp_tablet_v2::ZwpTabletV2, ()),
        zwp_tablet_seat_v2::EVT_TOOL_ADDED_OPCODE => (zwp_tablet_tool_v2::ZwpTabletToolV2, ()),
        zwp_tablet_seat_v2::EVT_PAD_ADDED_OPCODE => (zwp_tablet_pad_v2::ZwpTabletPadV2, ()),
    ]);
}

impl Dispatch<zwp_tablet_v2::ZwpTabletV2, ()> for App {
    fn event(app: &mut Self, tablet: &zwp_tablet_v2::ZwpTabletV2, event: zwp_tablet_v2::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let zwp_tablet_v2::Event::Name { name } = event {
            app.log.push(format!("tablet name {name}"));
            app.tablets.push((wayland_client::Proxy::id(tablet), name));
        }
    }
}

impl Dispatch<zwp_tablet_tool_v2::ZwpTabletToolV2, ()> for App {
    fn event(app: &mut Self, _: &zwp_tablet_tool_v2::ZwpTabletToolV2, event: zwp_tablet_tool_v2::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        use zwp_tablet_tool_v2::Event;
        match event {
            Event::Type { tool_type } => app.log.push(format!(
                "tool type {}",
                match tool_type {
                    WEnum::Value(zwp_tablet_tool_v2::Type::Pen) => "pen",
                    WEnum::Value(zwp_tablet_tool_v2::Type::Eraser) => "eraser",
                    _ => "other",
                }
            )),
            Event::ProximityIn { .. } => app.log.push("pen in".into()),
            Event::ProximityOut => app.log.push("pen out".into()),
            Event::Down { .. } => app.log.push("pen down".into()),
            Event::Up => app.log.push("pen up".into()),
            Event::Motion { x, y } => app.log.push(format!("pen motion {x:.0} {y:.0}")),
            // From 0 to 65535: said here in hundredths.
            Event::Pressure { pressure } => app.log.push(format!("pen pressure {:.2}", pressure as f64 / 65535.0)),
            Event::Button { button, state, .. } => app.log.push(format!("pen button {button:#x} {}", if state == WEnum::Value(zwp_tablet_tool_v2::ButtonState::Pressed) { "press" } else { "release" })),
            _ => {}
        }
    }
}

impl Dispatch<zwp_tablet_pad_v2::ZwpTabletPadV2, ()> for App {
    fn event(app: &mut Self, _: &zwp_tablet_pad_v2::ZwpTabletPadV2, event: zwp_tablet_pad_v2::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        use zwp_tablet_pad_v2::Event;
        match event {
            Event::Group { .. } => app.log.push("pad group".into()),
            Event::Buttons { buttons } => app.log.push(format!("pad buttons {buttons}")),
            Event::Done => app.log.push("pad done".into()),
            Event::Enter { tablet, .. } => {
                let name = app.tablets.iter().find(|(id, _)| *id == wayland_client::Proxy::id(&tablet)).map_or("?", |(_, n)| n.as_str()).to_string();
                app.log.push(format!("pad enter {name}"));
                app.pad_on = Some(name);
            }
            Event::Leave { .. } => {
                app.log.push("pad leave".into());
                app.pad_on = None;
            }
            Event::Button { button, state, .. } => app.log.push(format!("pad button {button} {}", if state == WEnum::Value(zwp_tablet_pad_v2::ButtonState::Pressed) { "press" } else { "release" })),
            Event::Removed => app.log.push("pad removed".into()),
            _ => {}
        }
    }

    event_created_child!(App, zwp_tablet_pad_v2::ZwpTabletPadV2, [
        zwp_tablet_pad_v2::EVT_GROUP_OPCODE => (zwp_tablet_pad_group_v2::ZwpTabletPadGroupV2, ()),
    ]);
}

impl Dispatch<zwp_tablet_pad_group_v2::ZwpTabletPadGroupV2, ()> for App {
    fn event(app: &mut Self, group: &zwp_tablet_pad_group_v2::ZwpTabletPadGroupV2, event: zwp_tablet_pad_group_v2::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        use zwp_tablet_pad_group_v2::Event;
        let id = wayland_client::Proxy::id(group);
        if !app.groups.contains(&id) {
            app.groups.push(id.clone());
        }
        let n = app.groups.iter().position(|g| *g == id).unwrap();
        match event {
            Event::Buttons { buttons } => app.log.push(format!("group {n} buttons {:?}", buttons.chunks(4).map(|b| u32::from_ne_bytes(b.try_into().unwrap())).collect::<Vec<_>>())),
            Event::Ring { .. } => app.log.push(format!("group {n} ring")),
            Event::Strip { .. } => app.log.push(format!("group {n} strip")),
            Event::Modes { modes } => app.log.push(format!("group {n} modes {modes}")),
            Event::Done => app.log.push(format!("group {n} done")),
            Event::ModeSwitch { mode, .. } => {
                app.log.push(format!("group {n} mode {mode}"));
                app.modes.resize(app.modes.len().max(n + 1), 0);
                app.modes[n] = mode;
            }
            _ => {}
        }
    }

    event_created_child!(App, zwp_tablet_pad_group_v2::ZwpTabletPadGroupV2, [
        zwp_tablet_pad_group_v2::EVT_RING_OPCODE => (zwp_tablet_pad_ring_v2::ZwpTabletPadRingV2, ()),
        zwp_tablet_pad_group_v2::EVT_STRIP_OPCODE => (zwp_tablet_pad_strip_v2::ZwpTabletPadStripV2, ()),
    ]);
}

impl Dispatch<zwp_tablet_pad_ring_v2::ZwpTabletPadRingV2, ()> for App {
    fn event(app: &mut Self, _: &zwp_tablet_pad_ring_v2::ZwpTabletPadRingV2, event: zwp_tablet_pad_ring_v2::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        use zwp_tablet_pad_ring_v2::Event;
        match event {
            Event::Source { source } => app.log.push(format!("ring source {}", if source == WEnum::Value(zwp_tablet_pad_ring_v2::Source::Finger) { "finger" } else { "other" })),
            Event::Angle { degrees } => app.log.push(format!("ring angle {degrees:.0}")),
            Event::Stop => app.log.push("ring stop".into()),
            Event::Frame { .. } => app.log.push("ring frame".into()),
            _ => {}
        }
    }
}

impl Dispatch<zwp_tablet_pad_strip_v2::ZwpTabletPadStripV2, ()> for App {
    fn event(app: &mut Self, _: &zwp_tablet_pad_strip_v2::ZwpTabletPadStripV2, event: zwp_tablet_pad_strip_v2::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        use zwp_tablet_pad_strip_v2::Event;
        match event {
            Event::Source { .. } => app.log.push("strip source".into()),
            Event::Position { position } => app.log.push(format!("strip position {:.2}", position as f64 / 65535.0)),
            Event::Stop => app.log.push("strip stop".into()),
            Event::Frame { .. } => app.log.push("strip frame".into()),
            _ => {}
        }
    }
}

fn has(log: &[String], line: &str) -> bool {
    log.iter().any(|l| l == line)
}

#[test]
#[ignore = "starts a headless Softcore; run with --ignored"]
fn fingers_go_to_the_app_under_them_or_click_for_it() {
    let sc = start("fingers", "640x480", "");
    // An app that takes touch: each finger, where it is on the window.
    let mut app = sc.connect(true, false);
    let (x, y, w, h) = sc.window();
    let on = |fx: f64, fy: f64| ((x + w * fx) / 640.0, (y + h * fy) / 480.0);
    let local = |fx: f64, fy: f64| format!("{:.0} {:.0}", w * fx, h * fy);
    sc.finger("Screen", "down", 0, on(0.5, 0.5));
    sc.finger("Screen", "down", 1, on(0.25, 0.25));
    sc.finger("Screen", "move", 0, on(0.75, 0.5));
    sc.lift("Screen", 1);
    sc.lift("Screen", 0);
    let heard = app.heard();
    let touches: Vec<&str> = heard.iter().map(String::as_str).filter(|l| *l != "touch frame").collect();
    assert_eq!(touches, [format!("touch down 0 {}", local(0.5, 0.5)), format!("touch down 1 {}", local(0.25, 0.25)), format!("touch motion 0 {}", local(0.75, 0.5)), "touch up 1".into(), "touch up 0".into()], "{heard:?}");
    assert!(has(&heard, "touch frame"));

    // Three fingers are Softcore's: the app hears its two were taken back, and no more.
    sc.finger("Screen", "down", 0, on(0.3, 0.5));
    sc.finger("Screen", "down", 1, on(0.5, 0.5));
    sc.finger("Screen", "down", 2, on(0.7, 0.5));
    sc.finger("Screen", "move", 2, on(0.6, 0.5));
    let heard = app.heard();
    assert!(has(&heard, "touch cancel") && !heard.iter().any(|l| l.starts_with("touch down 2") || l.starts_with("touch motion 2")), "{heard:?}");
    sc.msg(&["debug", "touch", "Screen", "cancel"]);
    app.heard();
    drop(app);

    // An app that doesn't take touch: a tap is a click, and a drag holds the button down.
    std::thread::sleep(Duration::from_millis(200));
    let mut app = sc.connect(false, false);
    let (x, y, w, h) = sc.window();
    let on = |fx: f64, fy: f64| ((x + w * fx) / 640.0, (y + h * fy) / 480.0);
    sc.finger("Screen", "down", 0, on(0.5, 0.5));
    sc.lift("Screen", 0);
    assert_eq!(app.heard(), ["pointer button 0x110 press", "pointer button 0x110 release"]);
    sc.finger("Screen", "down", 0, on(0.5, 0.5));
    sc.finger("Screen", "move", 0, on(0.7, 0.5));
    assert_eq!(app.heard(), ["pointer button 0x110 press"]);
    sc.lift("Screen", 0);
    assert_eq!(app.heard(), ["pointer button 0x110 release"]);
}

#[test]
#[ignore = "starts a headless Softcore; run with --ignored"]
fn a_finger_in_from_an_edge_opens_the_overview_and_the_launcher() {
    let sc = start("edges", "640x480", "");
    let mut app = sc.connect(false, false);
    let launched = sc.runtime.join("launcher-opened");
    // Down from the top edge: the overview, and nothing clicked in the app.
    sc.finger("Screen", "down", 0, (0.5, 0.0));
    sc.finger("Screen", "move", 0, (0.5, 0.2));
    assert!(sc.overview(), "the overview didn't open");
    sc.lift("Screen", 0);
    sc.finger("Screen", "down", 0, (0.4, 0.0));
    sc.finger("Screen", "move", 0, (0.4, 0.3));
    sc.lift("Screen", 0);
    assert!(!sc.overview(), "a second swipe didn't close the overview");
    assert_eq!(app.heard(), [""; 0], "the app was clicked");
    // Up from the bottom edge: the launcher.
    assert!(!launched.exists());
    sc.finger("Screen", "down", 0, (0.5, 1.0));
    sc.finger("Screen", "move", 0, (0.5, 0.8));
    sc.lift("Screen", 0);
    let deadline = Instant::now() + Duration::from_secs(5);
    while !launched.exists() {
        assert!(Instant::now() < deadline, "the launcher wasn't run");
        std::thread::sleep(Duration::from_millis(30));
    }
    assert!(!sc.overview());
}

#[test]
#[ignore = "starts a headless Softcore; run with --ignored"]
fn edges_set_to_nothing_are_the_apps() {
    let sc = start("no-edges", "640x480", "touch_edge_top = nothing\ntouch_edge_bottom = nothing\n");
    let _app = sc.connect(false, false);
    sc.finger("Screen", "down", 0, (0.5, 0.0));
    sc.finger("Screen", "move", 0, (0.5, 0.3));
    sc.lift("Screen", 0);
    sc.finger("Screen", "down", 0, (0.5, 1.0));
    sc.finger("Screen", "move", 0, (0.5, 0.7));
    sc.lift("Screen", 0);
    std::thread::sleep(Duration::from_millis(300));
    assert!(!sc.overview() && !sc.runtime.join("launcher-opened").exists());
}

#[test]
#[ignore = "starts a headless Softcore; run with --ignored"]
fn a_pen_draws_in_an_app_that_takes_pens_and_clicks_in_one_that_doesnt() {
    let sc = start("pen", "640x480", "pen_button_2 = back\n");
    let mut app = sc.connect(false, true);
    let (x, y, w, h) = sc.window();
    let on = |fx: f64, fy: f64| ((x + w * fx) / 640.0, (y + h * fy) / 480.0);
    let place = |(px, py): (f64, f64)| [px.to_string(), py.to_string()];
    let local = |fx: f64, fy: f64| format!("{:.0} {:.0}", w * fx, h * fy);
    let [px, py] = place(on(0.5, 0.5));
    sc.pen(&["in", &px, &py]);
    let heard = app.heard();
    for line in ["tablet added", "tablet name Tablet", "tool added", "tool type pen", "pen in"] {
        assert!(has(&heard, line), "no {line:?} in {heard:?}");
    }
    // The tip down, a stroke pressing harder, a button, and away. The pen's own, not clicks.
    sc.pen(&["down"]);
    let [px, py] = place(on(0.6, 0.5));
    sc.pen(&["move", &px, &py, "0.5"]);
    sc.pen(&["button", "1", "press"]);
    sc.pen(&["button", "1", "release"]);
    sc.pen(&["up"]);
    sc.pen(&["out"]);
    // (The tablet says where the pen is and that it presses no more as it lifts and leaves:
    // each line is counted the first time it is heard.)
    let mut heard = app.heard();
    let mut seen = std::collections::HashSet::new();
    heard.retain(|l| l != "pen pressure 0.00" && seen.insert(l.clone()));
    assert_eq!(heard, ["pen down".to_string(), "pen pressure 0.50".into(), format!("pen motion {}", local(0.6, 0.5)), "pen button 0x14b press".into(), "pen button 0x14b release".into(), "pen up".into(), "pen out".into()]);
    // Turned over, it is an eraser.
    let [px, py] = place(on(0.5, 0.5));
    sc.pen(&["eraser", &px, &py]);
    let heard = app.heard();
    assert!(has(&heard, "tool type eraser") && has(&heard, "pen in"), "{heard:?}");
    sc.pen(&["out"]);
    app.heard();
    drop(app);

    // An app that doesn't take pens: the tip is the left button, the first button the right
    // one, and the second what the settings say (here, back).
    std::thread::sleep(Duration::from_millis(200));
    let mut app = sc.connect(false, false);
    let (x, y, w, h) = sc.window();
    let on = |fx: f64, fy: f64| ((x + w * fx) / 640.0, (y + h * fy) / 480.0);
    let [px, py] = place(on(0.5, 0.5));
    sc.pen(&["in", &px, &py]);
    sc.pen(&["down"]);
    sc.pen(&["up"]);
    for n in ["1", "2"] {
        sc.pen(&["button", n, "press"]);
        sc.pen(&["button", n, "release"]);
    }
    sc.pen(&["out"]);
    assert_eq!(app.heard(), ["pointer button 0x110 press", "pointer button 0x110 release", "pointer button 0x111 press", "pointer button 0x111 release", "pointer button 0x116 press", "pointer button 0x116 release"]);
}

#[test]
#[ignore = "starts a headless Softcore; run with --ignored"]
fn a_touchscreen_and_a_tablet_lie_over_the_display_the_settings_name() {
    let sc = start("displays", "640x480,400x300", "input.Side*=output=headless-2\npen_output=headless-2\n");
    // Nothing said for it: the first display. Named: the second, to the right of the first.
    assert_eq!(sc.finger("Screen", "down", 0, (0.5, 0.5)), (320.0, 240.0));
    sc.lift("Screen", 0);
    assert_eq!(sc.finger("Side Screen", "down", 0, (0.5, 0.5)), (840.0, 150.0));
    sc.lift("Side Screen", 0);
    let at = sc.pen(&["in", "0.25", "0.5"]);
    assert_eq!((at["x"].as_f64(), at["y"].as_f64()), (Some(740.0), Some(150.0)));
    sc.pen(&["out"]);
}

#[test]
#[ignore = "starts a headless Softcore; run with --ignored"]
fn a_tablets_pad_goes_to_the_app_with_the_keyboard() {
    let sc = start("pad", "640x480", "");
    let mut app = sc.connect(false, true);
    let pad = |words: &[&str]| sc.msg(&[&["debug", "pad", "Tablet"], words].concat());
    // The first press: the pad is there, with its tablet, and the app with the keyboard has it.
    pad(&["button", "0", "press"]);
    let heard = app.heard();
    assert_eq!(
        heard,
        [
            "tablet added",
            "tablet name Tablet",
            "pad added",
            "pad buttons 4",
            "pad group",
            "group 0 buttons [0, 1]",
            "group 0 ring",
            "group 0 modes 3",
            "group 0 done",
            "pad group",
            "group 1 buttons [2, 3]",
            "group 1 strip",
            "group 1 done",
            "pad done",
            "pad enter Tablet",
            "group 0 mode 0",
            "group 1 mode 0",
            "pad button 0 press",
        ],
    );
    pad(&["button", "0", "release"]);
    // A finger round the ring and off it, and along the strip.
    pad(&["ring", "0", "45"]);
    pad(&["ring", "0", "stop"]);
    pad(&["strip", "0", "0.5"]);
    assert_eq!(app.heard(), ["pad button 0 release", "ring source finger", "ring angle 45", "ring frame", "ring source finger", "ring stop", "ring frame", "strip source", "strip position 0.50", "strip frame"]);
    // Another mode for the ring's group: said once, before what comes in it.
    pad(&["mode", "0", "2"]);
    pad(&["mode", "0", "2"]);
    pad(&["button", "1", "press"]);
    assert_eq!(app.heard(), ["group 0 mode 2", "pad button 1 press"]);
    pad(&["button", "1", "release"]);
    app.heard();

    // A second app takes the keyboard: the first hears the pad leave, and the second, which
    // hears of the pad as it binds the tablets, has it, in the mode it is in.
    let mut other = sc.connect(false, true);
    assert!(has(&app.heard(), "pad leave") && app.app.pad_on.is_none());
    assert_eq!((other.app.pad_on.as_deref(), other.app.modes.as_slice()), (Some("Tablet"), [2, 0].as_slice()));
    pad(&["button", "2", "press"]);
    assert_eq!(other.heard(), ["pad button 2 press"]);
    assert!(app.heard().is_empty());
}
