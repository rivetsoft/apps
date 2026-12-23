//! wp-color-management-v1, end to end: a small Wayland client against a headless Softcore. It
//! lists what the color manager advertises, reads the display's description and a surface's
//! preferred one, makes a PQ/BT.2020 description, sets it on a window with a small shm buffer,
//! and reads it back through `softcore msg --json windows`. It checks a few protocol errors
//! on connections of their own.
//!
//! Not run by default (it starts a compositor). Run it with:
//!
//!     SOFTCORE_SOFTWARE=1 cargo test -p softcore --test color_management -- --ignored --nocapture
//!
//! With SOFTCORE_HEADLESS_HDR=1 the headless display is HDR, and the display's and preferred
//! descriptions are expected to be PQ/BT.2020 instead of sRGB.

use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::os::fd::{AsFd, FromRawFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use wayland_client::backend::ObjectId;
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_buffer, wl_compositor, wl_output, wl_registry, wl_shm, wl_shm_pool, wl_surface};
use wayland_client::{Connection, Dispatch, EventQueue, Proxy, QueueHandle, WEnum, delegate_noop};
use wayland_protocols::wp::color_management::v1::client::wp_color_management_output_v1::{self, WpColorManagementOutputV1};
use wayland_protocols::wp::color_management::v1::client::wp_color_management_surface_feedback_v1::{self, WpColorManagementSurfaceFeedbackV1};
use wayland_protocols::wp::color_management::v1::client::wp_color_management_surface_v1::WpColorManagementSurfaceV1;
use wayland_protocols::wp::color_management::v1::client::wp_color_manager_v1::{self, RenderIntent, TransferFunction, WpColorManagerV1};
use wayland_protocols::wp::color_management::v1::client::wp_image_description_creator_params_v1::WpImageDescriptionCreatorParamsV1;
use wayland_protocols::wp::color_management::v1::client::wp_image_description_info_v1::{self, WpImageDescriptionInfoV1};
use wayland_protocols::wp::color_management::v1::client::wp_image_description_v1::{self, WpImageDescriptionV1};
use wayland_protocols::xdg::shell::client::{xdg_surface, xdg_toplevel, xdg_wm_base};

fn n<T: Into<u32>>(v: WEnum<T>) -> u32 {
    match v {
        WEnum::Value(v) => v.into(),
        WEnum::Unknown(n) => n,
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Image {
    Ready(u64),
    Failed(u32, String),
}

#[derive(Default)]
struct App {
    intents: Vec<u32>,
    features: Vec<u32>,
    tfs: Vec<u32>,
    primaries: Vec<u32>,
    advertised: bool,
    images: HashMap<ObjectId, Image>,
    info: HashMap<String, Vec<String>>,
    info_done: Vec<String>,
    configured: Option<u32>,
    preferred_changed: Vec<u64>,
}

struct Softcore {
    child: Child,
    runtime: PathBuf,
    display: String,
    socket: String,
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
    let runtime = std::env::temp_dir().join(format!("softcore-color-check-{}", std::process::id()));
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
    let (mut display, mut socket) = (String::new(), String::new());
    while display.is_empty() || socket.is_empty() {
        let line = lines.next().expect("softcore ended before saying where it is").unwrap();
        if let Some(v) = line.strip_prefix("WAYLAND_DISPLAY=") {
            display = v.to_string();
        } else if let Some(v) = line.strip_prefix("SOFTCORE_SOCKET=") {
            socket = v.to_string();
        }
    }
    println!("softcore up: WAYLAND_DISPLAY={display} SOFTCORE_SOCKET={socket}");
    Softcore { child, runtime, display, socket }
}

fn connect(sc: &Softcore) -> (Connection, EventQueue<App>, wayland_client::globals::GlobalList) {
    let stream = UnixStream::connect(Path::new(&sc.runtime).join(&sc.display)).unwrap();
    let conn = Connection::from_socket(stream).unwrap();
    let (globals, queue) = registry_queue_init::<App>(&conn).unwrap();
    (conn, queue, globals)
}

fn msg(sc: &Softcore, what: &str) -> serde_json::Value {
    let out = Command::new(env!("CARGO_BIN_EXE_softcore")).args(["msg", "--json", what]).env("SOFTCORE_SOCKET", &sc.socket).output().unwrap();
    serde_json::from_slice(&out.stdout).unwrap_or_else(|_| panic!("softcore msg {what}: {}", String::from_utf8_lossy(&out.stderr)))
}

fn wait_image(queue: &mut EventQueue<App>, app: &mut App, image: &WpImageDescriptionV1) -> Image {
    for _ in 0..20 {
        if let Some(i) = app.images.get(&image.id()) {
            return i.clone();
        }
        queue.roundtrip(app).unwrap();
    }
    panic!("the image description never became ready or failed");
}

fn info(queue: &mut EventQueue<App>, app: &mut App, image: &WpImageDescriptionV1, label: &str) -> Vec<String> {
    image.get_information(&queue.handle(), label.to_string());
    queue.roundtrip(app).unwrap();
    assert!(app.info_done.iter().any(|l| l == label), "no done for {label}");
    app.info.remove(label).unwrap_or_default()
}

/// A protocol error the compositor sends on a connection: (interface, code).
fn protocol_error(conn: &Connection, queue: &mut EventQueue<App>, app: &mut App) -> Option<(String, u32)> {
    let _ = queue.roundtrip(app);
    conn.protocol_error().map(|e| (e.object_interface, e.code))
}

#[test]
#[ignore = "starts a headless Softcore; run with --ignored"]
fn color_management_end_to_end() {
    let hdr = std::env::var_os("SOFTCORE_HEADLESS_HDR").is_some_and(|v| v == "1");
    let sc = start();
    let (conn, mut queue, globals) = connect(&sc);
    let qh = queue.handle();
    let mut app = App::default();

    let manager: WpColorManagerV1 = globals.bind(&qh, 1..=3, ()).expect("no wp_color_manager_v1");
    println!("wp_color_manager_v1 version {}", manager.version());
    assert_eq!(manager.version(), 3);
    let compositor: wl_compositor::WlCompositor = globals.bind(&qh, 4..=6, ()).unwrap();
    let shm: wl_shm::WlShm = globals.bind(&qh, 1..=1, ()).unwrap();
    let wm: xdg_wm_base::XdgWmBase = globals.bind(&qh, 1..=5, ()).unwrap();
    let output: wl_output::WlOutput = globals.bind(&qh, 2..=4, ()).unwrap();
    queue.roundtrip(&mut app).unwrap();
    assert!(app.advertised, "no done after the advertisements");
    println!("intents {:?}\nfeatures {:?}\ntf_named {:?}\nprimaries_named {:?}", app.intents, app.features, app.tfs, app.primaries);
    assert_eq!(app.intents, [0, 1]);
    assert_eq!(app.features, [1, 2, 3, 4, 5, 6, 7, 8]);
    assert_eq!(app.tfs, [14, 2, 3, 1, 4, 5, 6, 7, 11, 13, 12]);
    assert_eq!(app.primaries, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);

    // The display's description.
    let cm_output = manager.get_output(&output, &qh, ());
    let out_image = cm_output.get_image_description(&qh, ());
    let ready = wait_image(&mut queue, &mut app, &out_image);
    let out_info = info(&mut queue, &mut app, &out_image, "output");
    println!("output description {ready:?}: {out_info:?}");
    assert!(matches!(ready, Image::Ready(id) if id > 0));
    let expected_tf = if hdr { "tf_named 11" } else { "tf_named 14" };
    assert!(out_info.iter().any(|l| l == expected_tf), "{out_info:?}");

    // A window, with feedback on its surface.
    let surface = compositor.create_surface(&qh, ());
    let xdg = wm.get_xdg_surface(&surface, &qh, ());
    let toplevel = xdg.get_toplevel(&qh, ());
    toplevel.set_title("color check".into());
    toplevel.set_app_id("softcore.color-check".into());
    let feedback = manager.get_surface_feedback(&surface, &qh, ());
    surface.commit();
    for _ in 0..20 {
        if app.configured.is_some() {
            break;
        }
        queue.blocking_dispatch(&mut app).unwrap();
    }
    xdg.ack_configure(app.configured.expect("no configure"));

    // A PQ, BT.2020 description with HDR metadata.
    let creator = manager.create_parametric_creator(&qh, ());
    creator.set_tf_named(TransferFunction::St2084Pq);
    creator.set_primaries_named(wp_color_manager_v1::Primaries::Bt2020);
    creator.set_mastering_luminance(50, 1000);
    creator.set_max_cll(1000);
    creator.set_max_fall(400);
    let pq = creator.create(&qh, ());
    let pq_ready = wait_image(&mut queue, &mut app, &pq);
    println!("PQ/BT.2020 description {pq_ready:?}");
    assert!(matches!(pq_ready, Image::Ready(_)));
    assert_ne!(pq_ready, ready, "a new description needs an identity of its own");

    // Primaries on a line: no color space, so it fails gracefully.
    let creator = manager.create_parametric_creator(&qh, ());
    creator.set_tf_named(TransferFunction::Gamma22);
    creator.set_primaries(100000, 100000, 200000, 200000, 300000, 300000, 312700, 329000);
    let bad = creator.create(&qh, ());
    let bad = wait_image(&mut queue, &mut app, &bad);
    println!("primaries on a line: {bad:?}");
    assert!(matches!(bad, Image::Failed(1, _)));

    // Set it on the window with a small buffer, and commit.
    let cm_surface = manager.get_surface(&surface, &qh, ());
    cm_surface.set_image_description(&pq, RenderIntent::Perceptual);
    let (w, h) = (64, 64);
    let fd = unsafe { OwnedFd::from_raw_fd(libc::memfd_create(c"color-check".as_ptr(), libc::MFD_CLOEXEC)) };
    let file = std::fs::File::from(fd);
    file.set_len((w * h * 4) as u64).unwrap();
    let pool = shm.create_pool(file.as_fd(), w * h * 4, &qh, ());
    let buffer = pool.create_buffer(0, w, h, w * 4, wl_shm::Format::Argb8888, &qh, ());
    surface.attach(Some(&buffer), 0, 0);
    surface.damage_buffer(0, 0, w, h);
    surface.commit();
    queue.roundtrip(&mut app).unwrap();

    // The preferred description: the display's.
    let preferred = feedback.get_preferred(&qh, ());
    let pref_ready = wait_image(&mut queue, &mut app, &preferred);
    let pref_info = info(&mut queue, &mut app, &preferred, "preferred");
    println!("preferred description {pref_ready:?}: {pref_info:?}");
    assert_eq!(pref_ready, ready, "the preferred description is the display's record");
    assert_eq!(pref_info, out_info);

    // Read it back through softcore msg.
    let deadline = Instant::now() + Duration::from_secs(10);
    let window = loop {
        let windows = msg(&sc, "windows");
        if let Some(w) = windows.as_array().unwrap().iter().find(|w| w["title"] == "color check" && !w["image_description"].is_null()) {
            break w.clone();
        }
        assert!(Instant::now() < deadline, "the window never showed its description: {windows}");
        queue.roundtrip(&mut app).unwrap();
        std::thread::sleep(Duration::from_millis(100));
    };
    println!("softcore msg windows: image_description {}", window["image_description"]);
    assert_eq!(window["image_description"], serde_json::json!({"tf": "st2084_pq", "primaries": "bt2020", "reference": 203.0}));
    let outputs = msg(&sc, "outputs");
    for (name, o) in outputs.as_object().unwrap() {
        println!("softcore msg outputs: {name} image_description {}", o["image_description"]);
    }

    // Unset, commit: the window says nothing again.
    cm_surface.unset_image_description();
    surface.commit();
    queue.roundtrip(&mut app).unwrap();
    let windows = msg(&sc, "windows");
    let window = windows.as_array().unwrap().iter().find(|w| w["title"] == "color check").unwrap();
    assert!(window["image_description"].is_null(), "{window}");
    println!("after unset: image_description null");
    println!("preferred_changed events: {:?}", app.preferred_changed);
    drop((toplevel, buffer, pool, cm_output));

    // Protocol errors, each on a connection of its own.
    let check = |what: &str, f: &dyn Fn(&WpColorManagerV1, &WlSurfaceMaker, &QueueHandle<App>), want: (&str, u32)| {
        let (conn, mut queue, globals) = connect(&sc);
        let qh = queue.handle();
        let mut app = App::default();
        let manager: WpColorManagerV1 = globals.bind(&qh, 1..=3, ()).unwrap();
        let compositor: wl_compositor::WlCompositor = globals.bind(&qh, 4..=6, ()).unwrap();
        f(&manager, &WlSurfaceMaker(compositor), &qh);
        let got = protocol_error(&conn, &mut queue, &mut app);
        println!("{what}: {got:?}");
        assert_eq!(got, Some((want.0.to_string(), want.1)), "{what}");
    };
    check(
        "tf set twice",
        &|m, _, qh| {
            let c = m.create_parametric_creator(qh, ());
            c.set_tf_named(TransferFunction::Gamma22);
            c.set_tf_named(TransferFunction::Gamma22);
        },
        ("wp_image_description_creator_params_v1", 1),
    );
    check(
        "deprecated srgb tf at version 3",
        &|m, _, qh| {
            m.create_parametric_creator(qh, ()).set_tf_named(TransferFunction::Srgb);
        },
        ("wp_image_description_creator_params_v1", 3),
    );
    check(
        "no primaries",
        &|m, _, qh| {
            let c = m.create_parametric_creator(qh, ());
            c.set_tf_named(TransferFunction::Gamma22);
            c.create(qh, ());
        },
        // create is a destructor, so the creator is already gone when its error is sent: the
        // client sees the code without the object.
        ("", 0),
    );
    check(
        "reference white below black",
        &|m, _, qh| {
            m.create_parametric_creator(qh, ()).set_luminances(10000, 80, 0);
        },
        ("wp_image_description_creator_params_v1", 5),
    );
    check(
        "ICC creator",
        &|m, _, qh| {
            m.create_icc_creator(qh, ());
        },
        ("wp_color_manager_v1", 0),
    );
    check(
        "second surface object",
        &|m, s, qh| {
            let surface = s.make(qh);
            m.get_surface(&surface, qh, ());
            m.get_surface(&surface, qh, ());
        },
        ("wp_color_manager_v1", 1),
    );
    check(
        "get_information on Windows-scRGB",
        &|m, _, qh| {
            m.create_windows_scrgb(qh, ()).get_information(qh, "scrgb".into());
        },
        ("wp_image_description_v1", 1),
    );
    check(
        "saturation intent",
        &|m, s, qh| {
            let image = m.create_windows_bt2100(qh, ());
            let surface = s.make(qh);
            m.get_surface(&surface, qh, ()).set_image_description(&image, RenderIntent::Saturation);
        },
        ("wp_color_management_surface_v1", 0),
    );
    drop(conn);
}

struct WlSurfaceMaker(wl_compositor::WlCompositor);

impl WlSurfaceMaker {
    fn make(&self, qh: &QueueHandle<App>) -> wl_surface::WlSurface {
        self.0.create_surface(qh, ())
    }
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for App {
    fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}

delegate_noop!(App: ignore wl_compositor::WlCompositor);
delegate_noop!(App: ignore wl_surface::WlSurface);
delegate_noop!(App: ignore wl_shm::WlShm);
delegate_noop!(App: ignore wl_shm_pool::WlShmPool);
delegate_noop!(App: ignore wl_buffer::WlBuffer);
delegate_noop!(App: ignore wl_output::WlOutput);
delegate_noop!(App: ignore xdg_toplevel::XdgToplevel);
delegate_noop!(App: ignore WpColorManagementSurfaceV1);
delegate_noop!(App: ignore WpImageDescriptionCreatorParamsV1);
delegate_noop!(App: ignore wayland_protocols::wp::color_management::v1::client::wp_image_description_creator_icc_v1::WpImageDescriptionCreatorIccV1);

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

impl Dispatch<WpColorManagerV1, ()> for App {
    fn event(app: &mut Self, _: &WpColorManagerV1, event: wp_color_manager_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        use wp_color_manager_v1::Event;
        match event {
            Event::SupportedIntent { render_intent } => app.intents.push(n(render_intent)),
            Event::SupportedFeature { feature } => app.features.push(n(feature)),
            Event::SupportedTfNamed { tf } => app.tfs.push(n(tf)),
            Event::SupportedPrimariesNamed { primaries } => app.primaries.push(n(primaries)),
            Event::Done => app.advertised = true,
            _ => {}
        }
    }
}

impl Dispatch<WpColorManagementOutputV1, ()> for App {
    fn event(_: &mut Self, _: &WpColorManagementOutputV1, event: wp_color_management_output_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        println!("output event {event:?}");
    }
}

impl Dispatch<WpColorManagementSurfaceFeedbackV1, ()> for App {
    fn event(app: &mut Self, _: &WpColorManagementSurfaceFeedbackV1, event: wp_color_management_surface_feedback_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let wp_color_management_surface_feedback_v1::Event::PreferredChanged2 { identity_hi, identity_lo } = event {
            app.preferred_changed.push(((identity_hi as u64) << 32) | identity_lo as u64);
        }
    }
}

impl Dispatch<WpImageDescriptionV1, ()> for App {
    fn event(app: &mut Self, image: &WpImageDescriptionV1, event: wp_image_description_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        use wp_image_description_v1::Event;
        match event {
            Event::Ready2 { identity_hi, identity_lo } => {
                app.images.insert(image.id(), Image::Ready(((identity_hi as u64) << 32) | identity_lo as u64));
            }
            Event::Failed { cause, msg } => {
                app.images.insert(image.id(), Image::Failed(n(cause), msg));
            }
            _ => {}
        }
    }
}

impl Dispatch<WpImageDescriptionInfoV1, String> for App {
    fn event(app: &mut Self, _: &WpImageDescriptionInfoV1, event: wp_image_description_info_v1::Event, label: &String, _: &Connection, _: &QueueHandle<Self>) {
        use wp_image_description_info_v1::Event;
        let line = match event {
            Event::Done => {
                app.info_done.push(label.clone());
                return;
            }
            Event::Primaries { r_x, r_y, g_x, g_y, b_x, b_y, w_x, w_y } => format!("primaries {r_x} {r_y} {g_x} {g_y} {b_x} {b_y} {w_x} {w_y}"),
            Event::PrimariesNamed { primaries } => format!("primaries_named {}", n(primaries)),
            Event::TfNamed { tf } => format!("tf_named {}", n(tf)),
            Event::TfPower { eexp } => format!("tf_power {eexp}"),
            Event::Luminances { min_lum, max_lum, reference_lum } => format!("luminances {min_lum} {max_lum} {reference_lum}"),
            Event::TargetPrimaries { r_x, r_y, g_x, g_y, b_x, b_y, w_x, w_y } => format!("target_primaries {r_x} {r_y} {g_x} {g_y} {b_x} {b_y} {w_x} {w_y}"),
            Event::TargetLuminance { min_lum, max_lum } => format!("target_luminance {min_lum} {max_lum}"),
            Event::TargetMaxCll { max_cll } => format!("target_max_cll {max_cll}"),
            Event::TargetMaxFall { max_fall } => format!("target_max_fall {max_fall}"),
            other => format!("{other:?}"),
        };
        app.info.entry(label.clone()).or_default().push(line);
    }
}
