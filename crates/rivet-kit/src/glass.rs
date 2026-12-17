//! A window drawn in Glass (docs/glass.md): see-through when it opens in Glass, cleared to
//! nothing under the app's own surfaces, with the compositor asked to blur what is behind it.
//! On Wayland that is the ext-background-effect protocol (niri, KWin, Hyprland and Softcore
//! speak it). The request goes out on the window's own connection with a queue of its own, as
//! `wldrop` does, and the compositor's answer (whether it can blur now, and again whenever that
//! changes) goes to `rivet_look::glass::set_blurs`, which turns Glass nearly solid where nothing
//! is blurred.
//!
//! An app opens its window with `with_transparent(see_through(PROGRAM))` and, when that is true,
//! hands eframe `clear(app)`.

use std::sync::OnceLock;

use eframe::egui;
use wayland_client::protocol::wl_compositor::WlCompositor;
use wayland_client::protocol::wl_region::WlRegion;
use wayland_client::protocol::wl_registry::{self, WlRegistry};
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle, WEnum};
use wayland_protocols::ext::background_effect::v1::client::ext_background_effect_manager_v1::{self, ExtBackgroundEffectManagerV1};
use wayland_protocols::ext::background_effect::v1::client::ext_background_effect_surface_v1::ExtBackgroundEffectSurfaceV1;

static STARTED: OnceLock<bool> = OnceLock::new();

/// Whether `program`'s window opens see-through: when it draws in Glass. Chosen when the window
/// opens: a window opened solid stays solid, with Glass's surfaces drawn solid in it.
pub fn see_through(program: &str) -> bool {
    rivet_look::style::of_program(program) == rivet_look::style::Style::Glass
}

/// The app for a see-through window.
pub fn clear(app: Box<dyn eframe::App>) -> Box<dyn eframe::App> {
    Box::new(Clear(app))
}

/// An app in a see-through window: everything as the app does it, but cleared to nothing.
struct Clear(Box<dyn eframe::App>);

impl eframe::App for Clear {
    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        start_for(frame, ctx);
        self.0.logic(ctx, frame)
    }
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        self.0.ui(ui, frame)
    }
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.0.save(storage)
    }
    fn auto_save_interval(&self) -> std::time::Duration {
        self.0.auto_save_interval()
    }
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }
    fn persist_egui_memory(&self) -> bool {
        self.0.persist_egui_memory()
    }
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        self.0.raw_input_hook(ctx, raw)
    }
}

/// Ask for blur behind this eframe window, once. Off Wayland, or where the compositor doesn't
/// speak the protocol, Glass is told nothing is blurred.
fn start_for(frame: &eframe::Frame, repaint: &egui::Context) {
    STARTED.get_or_init(|| {
        use raw_window_handle::{HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle};
        let on = match (frame.display_handle(), frame.window_handle()) {
            (Ok(d), Ok(w)) => match (d.as_raw(), w.as_raw()) {
                (RawDisplayHandle::Wayland(d), RawWindowHandle::Wayland(w)) => spawn(d.display.as_ptr(), w.surface.as_ptr(), repaint.clone()),
                _ => false,
            },
            _ => false,
        };
        if !on {
            rivet_look::glass::set_blurs(false);
            repaint.request_repaint();
        }
        on
    });
}

struct State {
    repaint: egui::Context,
    compositor: Option<WlCompositor>,
    manager: Option<ExtBackgroundEffectManagerV1>,
}

fn spawn(display: *mut std::ffi::c_void, surface: *mut std::ffi::c_void, repaint: egui::Context) -> bool {
    if display.is_null() || surface.is_null() {
        return false;
    }
    // SAFETY: the window's own wl_display, alive as long as the window (and so the app).
    let backend = unsafe { wayland_backend::client::Backend::from_foreign_display(display.cast()) };
    let conn = Connection::from_backend(backend);
    // SAFETY: the window's own wl_surface, alive as long as the window.
    let Ok(id) = (unsafe { wayland_backend::client::ObjectId::from_ptr(WlSurface::interface(), surface.cast()) }) else { return false };
    let Ok(surface) = WlSurface::from_id(&conn, id) else { return false };
    let mut queue = conn.new_event_queue::<State>();
    let qh = queue.handle();
    let mut state = State { repaint, compositor: None, manager: None };
    conn.display().get_registry(&qh, ());
    if queue.roundtrip(&mut state).is_err() {
        return false;
    }
    let (Some(compositor), Some(manager)) = (state.compositor.clone(), state.manager.clone()) else { return false };
    // All of the window: the compositor keeps it to the window's own shape. Applied with the
    // window's next frame.
    let region = compositor.create_region(&qh, ());
    region.add(0, 0, i32::MAX / 4, i32::MAX / 4);
    let effect = manager.get_background_effect(&surface, &qh, ());
    effect.set_blur_region(Some(&region));
    region.destroy();
    if queue.roundtrip(&mut state).is_err() {
        return false;
    }
    std::thread::Builder::new()
        .name("rivet-glass".into())
        .spawn(move || {
            let _keep = effect;
            while queue.blocking_dispatch(&mut state).is_ok() {}
        })
        .is_ok()
}

impl Dispatch<WlRegistry, ()> for State {
    fn event(state: &mut Self, reg: &WlRegistry, event: wl_registry::Event, _: &(), _: &Connection, qh: &QueueHandle<Self>) {
        if let wl_registry::Event::Global { name, interface, version } = event {
            match interface.as_str() {
                "wl_compositor" if state.compositor.is_none() => state.compositor = Some(reg.bind(name, version.min(4), qh, ())),
                "ext_background_effect_manager_v1" => state.manager = Some(reg.bind(name, 1, qh, ())),
                _ => {}
            }
        }
    }
}

impl Dispatch<ExtBackgroundEffectManagerV1, ()> for State {
    fn event(state: &mut Self, _: &ExtBackgroundEffectManagerV1, event: ext_background_effect_manager_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let ext_background_effect_manager_v1::Event::Capabilities { flags } = event {
            rivet_look::glass::set_blurs(matches!(flags, WEnum::Value(f) if f.contains(ext_background_effect_manager_v1::Capability::Blur)));
            state.repaint.request_repaint();
        }
    }
}

impl Dispatch<WlCompositor, ()> for State {
    fn event(_: &mut Self, _: &WlCompositor, _: <WlCompositor as Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
}

impl Dispatch<WlRegion, ()> for State {
    fn event(_: &mut Self, _: &WlRegion, _: <WlRegion as Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
}

impl Dispatch<ExtBackgroundEffectSurfaceV1, ()> for State {
    fn event(_: &mut Self, _: &ExtBackgroundEffectSurfaceV1, _: <ExtBackgroundEffectSurfaceV1 as Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
}
