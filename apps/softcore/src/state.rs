//! Everything Softcore knows while it runs: the Wayland globals, the windows and where the
//! layout puts them, the displays, who has the keyboard.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use smithay::desktop::space::SpaceElement;
use smithay::desktop::{LayerSurface, PopupManager, Window, WindowSurfaceType, layer_map_for_output};
use smithay::input::keyboard::XkbConfig;
use smithay::input::pointer::CursorImageStatus;
use smithay::input::{Seat, SeatState};
use smithay::output::Output;
use smithay::reexports::calloop::generic::Generic;
use smithay::reexports::calloop::{Interest, LoopHandle, LoopSignal, Mode, PostAction, RegistrationToken};
use smithay::reexports::wayland_protocols::xdg::shell::server::xdg_toplevel;
use smithay::reexports::wayland_server::backend::{ClientData, ClientId, DisconnectReason};
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::reexports::wayland_server::{Display, DisplayHandle};
use smithay::utils::{IsAlive, Logical, Point, Rectangle, SERIAL_COUNTER, Size};
use smithay::wayland::compositor::{BufferAssignment, CompositorClientState, CompositorState, SurfaceAttributes, TraversalAction, add_destruction_hook, add_pre_commit_hook, send_surface_state, with_states, with_surface_tree_downward};
use smithay::wayland::cursor_shape::CursorShapeManagerState;
use smithay::wayland::dmabuf::{DmabufGlobal, DmabufState};
use smithay::wayland::foreign_toplevel_list::{ForeignToplevelHandle, ForeignToplevelListState};
use smithay::wayland::fractional_scale::{FractionalScaleManagerState, with_fractional_scale};
use smithay::wayland::idle_inhibit::IdleInhibitManagerState;
use smithay::wayland::idle_notify::IdleNotifierState;
use smithay::wayland::output::OutputManagerState;
use smithay::wayland::selection::data_device::DataDeviceState;
use smithay::wayland::selection::primary_selection::PrimarySelectionState;
use smithay::wayland::selection::wlr_data_control::DataControlState;
use smithay::wayland::session_lock::{LockSurface, SessionLockManagerState};
use smithay::wayland::shell::wlr_layer::{KeyboardInteractivity, Layer, WlrLayerShellState};
use smithay::wayland::shell::xdg::decoration::XdgDecorationState;
use smithay::wayland::shell::xdg::{SurfaceCachedState, XdgShellState, XdgToplevelSurfaceData};
use smithay::wayland::shm::ShmState;
use smithay::wayland::single_pixel_buffer::SinglePixelBufferState;
use smithay::wayland::socket::ListeningSocketSource;
use smithay::wayland::viewporter::ViewporterState;
use smithay::wayland::xdg_activation::XdgActivationState;

use crate::config::{Action, Config, ModKey, WidthChange};
use crate::cursor::Cursors;
use crate::ipc::Ipc;
use crate::layout::{Layout, Rect, Tile, WinId};
use crate::render::Shaders;
use crate::ui::{Panel, Ui};

/// What each client carries.
#[derive(Default)]
pub struct ClientState {
    pub compositor_state: CompositorClientState,
    /// The sandbox it came in through (wp-security-context-v1); see `sandbox`.
    pub sandbox: Option<smithay::wayland::security_context::SecurityContext>,
}

impl ClientData for ClientState {
    fn initialized(&self, _client_id: ClientId) {}
    fn disconnected(&self, _client_id: ClientId, _reason: DisconnectReason) {}
}

/// A display that is there and not in use.
pub struct OffOutput {
    pub name: String,
    pub make: String,
    pub model: String,
    /// Width, height, refresh in mHz, and whether it is the display's own choice.
    pub modes: Vec<(i32, i32, i32, bool)>,
}

/// Marks a surface whose commits are already watched for it leaving.
struct Watched;

/// A window on screen.
pub struct Win {
    pub window: Window,
    pub foreign: ForeignToplevelHandle,
    /// The display it was last told it is on.
    pub output: Option<String>,
    /// Told it has the whole screen while it keeps its place among the others.
    pub windowed: bool,
    pub deco: crate::render::Deco,
    /// Its piece of a strip of tabs, as last drawn: kept while the colour is the same.
    pub tab: Option<(smithay::backend::renderer::element::Id, [u8; 4])>,
    /// How far it has faded in since it appeared, from 0 to 1.
    pub shown: f64,
    /// Its last frame, taken as it leaves, to fade out with.
    pub picture: Option<smithay::backend::renderer::gles::GlesTexture>,
    /// How it looked before it began changing size, shown where its new frame doesn't
    /// reach yet.
    pub before: Option<(smithay::backend::renderer::gles::GlesTexture, smithay::backend::renderer::element::Id)>,
    /// When it last had the focus, for `softcore msg windows`.
    pub focused_at: Duration,
    /// What the settings' lines for windows like it give it.
    pub rule: crate::config::WindowRule,
    /// Opening (or coming back from the scratchpad) with an effect past the usual fade.
    pub appear: Option<crate::effects::Playing>,
    /// Its title bar as last painted.
    pub bar: Option<(crate::titlebar::View, smithay::backend::renderer::element::memory::MemoryRenderBuffer)>,
    /// When it last rang the bell (xdg-system-bell) without the focus: urgent until it gets it.
    pub bell_at: Option<Duration>,
}

#[derive(Default)]
pub struct Lock {
    pub locked: bool,
    pub surfaces: Vec<(Output, LockSurface)>,
    /// The lock screen's lock, while its program is still there: no other program takes the
    /// lock over until it has gone.
    pub holder: Option<smithay::reexports::wayland_protocols::ext::session_lock::v1::server::ext_session_lock_v1::ExtSessionLockV1>,
    /// Since when the screens have been locked with no lock screen, and when Softcore last
    /// started one itself.
    pub orphaned: Option<Instant>,
    pub called: Option<Instant>,
}

pub struct State {
    pub start: Instant,
    pub dh: DisplayHandle,
    pub handle: LoopHandle<'static, State>,
    pub signal: LoopSignal,
    pub socket: String,
    /// In a window of another desktop (or with no screen at all), not on a display of its own.
    pub nested: bool,
    /// The X11 display kept for xwayland-satellite, if there is one.
    pub x11: Option<crate::xwayland::X11>,
    /// Apps paused while out of sight (`freeze_background`).
    pub freezer: crate::freeze::Freezer,
    pub workspaces: crate::workspaces::Workspaces,
    pub output_management: crate::output_management::OutputManagement,
    pub output_power: crate::output_power::OutputPower,
    pub gamma: crate::gamma::Gamma,
    pub screencopy: crate::screencopy::Screencopy,
    pub wlr_toplevels: crate::wlr_toplevels::Toplevels,
    /// A named scratchpad that was asked for while empty: its program has been started, and
    /// its window is shown as soon as it opens.
    pub scratch_wanted: Option<String>,
    /// The keys of a chord pressed so far, and which of what can follow is picked out.
    pub chord: Option<crate::chord::Chord>,
    /// Fingers moving Softcore: on a touchpad or a touchscreen.
    pub swipe: Option<crate::gestures::Swipe>,
    /// The touchpad's swipe now is Softcore's, not the app's.
    pub pad_swipe: bool,
    /// The fingers on the touchscreens.
    pub touches: crate::gestures::Touches,
    /// The pointer's buttons a pen holds down in an app that doesn't take pens.
    pub pen_clicks: Vec<u32>,
    /// The pens `softcore msg debug pen` has brought near, by their tablet's name.
    pub debug_pens: Vec<(String, smithay::backend::input::TabletToolDescriptor)>,
    /// The tablets' pads (pads.rs), and each tablet's device group.
    pub pads: Vec<crate::pads::Pad>,
    /// The keyboards, mice and touchpads libinput has, to set again when the settings change.
    pub input_devices: Vec<smithay::reexports::input::Device>,
    /// The layout each window was last typed in with (`layout_per_window`), and whose turn it is.
    pub layouts: crate::keyboard::Layouts,
    pub tablet_groups: Vec<(String, smithay::input::tablet::TabletDescriptor)>,

    pub config: Config,
    pub layout: Layout,
    pub wins: HashMap<WinId, Win>,
    /// Windows that haven't shown anything yet.
    pub unmapped: Vec<Window>,
    next_win: WinId,
    pub outputs: Vec<Output>,
    pub popups: PopupManager,

    pub seat: Seat<State>,
    /// In the space all displays share.
    pub pointer_pos: Point<f64, Logical>,
    pub cursor_status: CursorImageStatus,
    pub cursors: Cursors,
    /// Keys held down that started a binding: their release isn't the client's either.
    pub suppressed_keys: Vec<u32>,
    /// Super pressed with nothing else held, by its key code, until another key or a button
    /// goes down: let go, it runs a binding of Super alone (`bind.Super=`).
    pub super_tap: Option<u32>,
    /// The keyboard layout in use is a virtual keyboard's, not the settings'.
    pub borrowed_keymap: bool,
    /// A panel or launcher that took the keyboard when clicked or opened.
    pub layer_focus: Option<LayerSurface>,
    pub lock: Lock,

    pub backend: Option<crate::backend::Backend>,
    pub ui: Ui,
    pub shaders: Option<Shaders>,
    /// The color conversion shader (HDR, and windows' own color spaces).
    pub color_programs: Option<crate::color::render::Programs>,
    /// Drawing on the processor (Mesa's llvmpipe), where every pixel drawn costs.
    pub software: bool,
    /// A redraw is on its way for a window's held frame callback.
    pub still_timer: std::cell::Cell<bool>,
    /// A timer is set for a turning cursor's next frame.
    pub cursor_timer: std::cell::Cell<bool>,
    pub redraw: bool,
    /// Displays asked to draw again by name, when not every one was (`redraw`).
    pub redraw_on: Vec<String>,
    /// A picture to take once the next frame is drawn.
    pub screenshots: crate::shot::Wants,
    pub shots: crate::shot::Shots,
    /// Choosing what to take a picture of.
    pub shooter: Option<crate::shot::Shooter>,
    pub ipc: Ipc,
    pub captures: crate::capture::Captures,
    /// Windows that have closed and are fading out.
    pub closing: Vec<crate::render::Closing>,
    pub watch: Option<crate::watch::Watch>,
    pub blur: crate::blur::Blur,
    /// A floating window being moved or resized with the pointer.
    pub drag: Option<crate::float::Drag>,
    pub bars: crate::titlebar::Bars,
    pub icons: crate::winicon::Icons,
    pub overview: crate::overview::Overview,
    /// Displays that are plugged in and turned off in the settings: still listed, so they
    /// can be turned on again.
    pub off_outputs: Vec<OffOutput>,
    /// Where each display was when it went, by `lid::identity`, so it comes back there.
    pub output_places: HashMap<String, (i32, i32)>,
    /// The laptop's lid is closed (as libinput last said; open until it says otherwise).
    pub lid_closed: bool,
    /// The window that gets every key while it has the focus, Softcore's own bindings
    /// included (all but the one that takes them back): a compositor being tried out in a
    /// window, a remote desktop, a virtual machine.
    pub all_keys: Option<WinId>,
    pub casts: crate::cast::Casts,
    /// The question of what to share, while it is being asked.
    pub picker: Option<crate::picker::Picker>,
    /// The window switcher, while Super or Ctrl is held.
    pub switcher: Option<crate::switcher::Switcher>,
    /// The modifier of the binding that is about to open or move the switcher. Taken when it does.
    pub switcher_hold: Option<crate::config::Mods>,
    /// A click that chose a window: its release is not for whatever is under the pointer by then.
    pub switcher_eat: bool,
    pub output_capture_source_state: smithay::wayland::image_capture_source::OutputCaptureSourceState,
    pub toplevel_capture_source_state: smithay::wayland::image_capture_source::ToplevelCaptureSourceState,
    pub image_copy_capture_state: smithay::wayland::image_copy_capture::ImageCopyCaptureState,
    last_frame: Instant,
    pub animating: bool,
    /// The desktop asks for less motion (GTK's `gtk-enable-animations` off): nothing slides,
    /// grows or zooms, and windows only fade in and out.
    pub still: bool,
    /// The effects' clock, in seconds: it runs while a turning border or a looping light is
    /// set and not resting (`fx::resting`), and stands still otherwise.
    pub fx_clock: f64,
    /// On battery, as last checked: the effects that go on and on rest.
    pub on_battery: bool,
    /// When a key, the pointer or a finger was last used.
    pub last_input: Instant,
    /// The floating window bending as it's dragged, or settling after.
    pub jelly: Option<crate::wobbly::Jelly>,
    /// Sticky, slow and bounce keys.
    pub access: crate::access::Access,
    /// The magnifier.
    pub zoom: crate::zoom::Zoom,
    /// When the last frame was drawn, and the wait for the next when one is due.
    pub last_draw: Instant,
    pub frame_timer: Option<RegistrationToken>,

    pub compositor_state: CompositorState,
    pub xdg_shell_state: XdgShellState,
    /// Held so the global stays up; nothing reads it.
    pub _xdg_decoration_state: XdgDecorationState,
    pub layer_shell_state: WlrLayerShellState,
    pub shm_state: ShmState,
    pub dmabuf_state: DmabufState,
    pub dmabuf_global: Option<DmabufGlobal>,
    pub _output_manager_state: OutputManagerState,
    pub seat_state: SeatState<State>,
    pub data_device_state: DataDeviceState,
    pub primary_selection_state: PrimarySelectionState,
    pub data_control_state: DataControlState,
    pub ext_data_control_state: smithay::wayland::selection::ext_data_control::DataControlState,
    pub session_lock_state: SessionLockManagerState,
    pub foreign_toplevel_state: ForeignToplevelListState,
    pub idle_notifier_state: IdleNotifierState<State>,
    pub idle_inhibitors: Vec<WlSurface>,
    /// Idle held off for apps through the portal.
    pub idle_holds: crate::idle_hold::IdleHolds,
    pub app_shortcuts: crate::app_shortcuts::AppShortcuts,
    pub xdg_activation_state: XdgActivationState,
    pub keyboard_shortcuts_inhibit_state: smithay::wayland::keyboard_shortcuts_inhibit::KeyboardShortcutsInhibitState,
    /// Explicit sync (linux-drm-syncobj), when the display's GPU can wait on its timelines.
    pub syncobj_state: Option<smithay::wayland::drm_syncobj::DrmSyncobjState>,
    /// wp-color-management's objects that hear about changes, and the surfaces it describes.
    pub color: crate::color::protocol::Objects,
    /// Commits held back for a frame or a time (wp-fifo, wp-commit-timing).
    pub pacing: crate::pacing::Pacing,
    /// Windows shared with other programs (xdg-foreign).
    pub foreign: crate::foreign::Foreign,
    /// VR headsets on offer to be leased (wp-drm-lease), on displays of Softcore's own.
    pub lease: Option<crate::lease::Lease>,
    /// The last session's windows, on their way back (`session`).
    pub session: crate::session::Session,
}

impl State {
    pub fn new(display: Display<State>, handle: LoopHandle<'static, State>, signal: LoopSignal, nested: bool, config: Config) -> State {
        let dh = display.handle();

        let source = ListeningSocketSource::new_auto().expect("couldn't open a Wayland socket");
        let socket = source.socket_name().to_string_lossy().into_owned();
        handle
            .insert_source(source, |stream, _, state: &mut State| {
                if let Err(e) = state.dh.insert_client(stream, Arc::new(ClientState::default())) {
                    tracing::warn!("couldn't add a client: {e}");
                }
            })
            .expect("couldn't listen on the Wayland socket");
        handle
            .insert_source(Generic::new(display, Interest::READ, Mode::Level), |_, display, state| {
                // Safety: the display is never dropped while the loop runs.
                unsafe {
                    display.get_mut().dispatch_clients(state).unwrap();
                }
                Ok(PostAction::Continue)
            })
            .expect("couldn't watch the Wayland display");

        let compositor_state = CompositorState::new::<State>(&dh);
        let xdg_shell_state = XdgShellState::new::<State>(&dh);
        let xdg_decoration_state = XdgDecorationState::new::<State>(&dh);
        // A sandboxed client sees none of the privileged globals (`sandbox::PRIVILEGED`).
        let trusted = crate::sandbox::trusted;
        let layer_shell_state = WlrLayerShellState::new_with_filter::<State, _>(&dh, trusted);
        let shm_state = ShmState::new::<State>(&dh, vec![]);
        let output_manager_state = OutputManagerState::new_with_xdg_output::<State>(&dh);
        let data_device_state = DataDeviceState::new::<State>(&dh);
        let primary_selection_state = PrimarySelectionState::new::<State>(&dh);
        let data_control_state = DataControlState::new::<State, _>(&dh, Some(&primary_selection_state), trusted);
        // Clipboard managers: the wlr protocol and the ext one newer ones ask for.
        let ext_data_control_state = smithay::wayland::selection::ext_data_control::DataControlState::new::<State, _>(&dh, Some(&primary_selection_state), trusted);
        let session_lock_state = SessionLockManagerState::new::<State, _>(&dh, trusted);
        let foreign_toplevel_state = ForeignToplevelListState::new_with_filter::<State>(&dh, trusted);
        let idle_notifier_state = IdleNotifierState::new(&dh, handle.clone());
        let xdg_activation_state = XdgActivationState::new::<State>(&dh);
        ViewporterState::new::<State>(&dh);
        FractionalScaleManagerState::new::<State>(&dh);
        SinglePixelBufferState::new::<State>(&dh);
        CursorShapeManagerState::new::<State>(&dh);
        IdleInhibitManagerState::new::<State>(&dh);
        // When each frame reached the screen, for players and games that pace themselves; and
        // what a surface shows (a game, a video), which the window list reports.
        smithay::wayland::presentation::PresentationState::new::<State>(&dh, libc::CLOCK_MONOTONIC as u32);
        smithay::wayland::content_type::ContentTypeState::new::<State>(&dh);
        crate::workspaces::init(&dh);
        crate::output_management::init(&dh);
        crate::output_power::init(&dh);
        crate::gamma::init(&dh);
        crate::screencopy::init(&dh);
        crate::wlr_toplevels::init(&dh);
        crate::tearing::init(&dh);
        // What programs' colors mean, and what each display wants.
        crate::color::protocol::init(&dh);
        // Surfaces may say which part of themselves wants blur behind it.
        smithay::wayland::background_effect::BackgroundEffectState::new::<State>(&dh);
        // Typing and pointing by programs: on-screen keyboards, remote control, checks.
        smithay::wayland::virtual_keyboard::VirtualKeyboardManagerState::new::<State, _>(&dh, trusted);
        smithay::wayland::virtual_pointer::VirtualPointerManagerState::new::<State, _>(&dh, trusted);

        // Games that hold the pointer still and read how it moves; fingers on a touchpad;
        // pens; and typing through an input method (text-input for the programs,
        // input-method for the method itself).
        smithay::wayland::pointer_constraints::PointerConstraintsState::new::<State>(&dh);
        smithay::wayland::relative_pointer::RelativePointerManagerState::new::<State>(&dh);
        smithay::wayland::pointer_gestures::PointerGesturesState::new::<State>(&dh);
        smithay::wayland::tablet_manager::TabletManagerState::new::<State>(&dh);
        smithay::wayland::text_input::TextInputManagerState::new::<State>(&dh);
        smithay::wayland::input_method::InputMethodManagerState::new::<State, _>(&dh, trusted);
        crate::sandbox::init(&dh);
        // Games and players pacing their frames (Mesa's Vulkan in FIFO mode).
        crate::pacing::init(&dh);
        // Another program's dialog over a window (portals); dialogs, tags and the bell.
        crate::foreign::init(&dh);
        crate::window_hints::init(&dh);
        // A surface faded by its program as a whole, and fixes to the core protocol.
        smithay::wayland::alpha_modifier::AlphaModifierState::new::<State>(&dh);
        smithay::wayland::fixes::FixesState::new::<State>(&dh);

        let mut seat_state = SeatState::new();
        let mut seat = seat_state.new_wl_seat(&dh, "seat0");
        let xkb = XkbConfig { layout: &config.xkb_layout, variant: &config.xkb_variant, options: (!config.xkb_options.is_empty()).then(|| config.xkb_options.clone()), ..Default::default() };
        if seat.add_keyboard(xkb, config.repeat_delay, config.repeat_rate).is_err() {
            seat.add_keyboard(XkbConfig::default(), config.repeat_delay, config.repeat_rate).expect("no keyboard layout could be loaded");
        }
        seat.add_pointer();
        if config.numlock
            && let Some(k) = seat.get_keyboard()
        {
            let mut mods = k.modifier_state();
            mods.num_lock = true;
            k.set_modifier_state(mods);
        }

        let still = !rivet_look::palette::animations_enabled();
        let layout = Layout::new(Self::layout_options(&config, still));
        let ui = Ui::new();
        let (style, accent) = ui.cursor_look(&config);
        let cursors = Cursors::new(&config.cursor_theme, config.cursor_size, style, accent);
        let ipc = Ipc::start(&handle, &socket);
        let mut access = crate::access::Access::default();
        access.configure(&config);

        let dh2 = dh.clone();
        State {
            start: Instant::now(),
            dh,
            handle,
            signal,
            socket,
            nested,
            x11: None,
            freezer: Default::default(),
            workspaces: Default::default(),
            output_management: Default::default(),
            output_power: Default::default(),
            gamma: Default::default(),
            screencopy: Default::default(),
            wlr_toplevels: Default::default(),
            scratch_wanted: None,
            chord: None,
            swipe: None,
            pad_swipe: false,
            pads: Vec::new(),
            input_devices: Vec::new(),
            layouts: Default::default(),
            tablet_groups: Vec::new(),
            touches: Default::default(),
            pen_clicks: Vec::new(),
            debug_pens: Vec::new(),
            layout,
            wins: HashMap::new(),
            unmapped: Vec::new(),
            next_win: 1,
            outputs: Vec::new(),
            popups: PopupManager::default(),
            seat,
            pointer_pos: (0.0, 0.0).into(),
            cursor_status: CursorImageStatus::default_named(),
            cursors,
            suppressed_keys: Vec::new(),
            super_tap: None,
            borrowed_keymap: false,
            layer_focus: None,
            lock: Lock::default(),
            backend: None,
            ui,
            shaders: None,
            color_programs: None,
            software: false,
            still_timer: std::cell::Cell::new(false),
            cursor_timer: std::cell::Cell::new(false),
            redraw: true,
            redraw_on: Vec::new(),
            screenshots: Default::default(),
            shots: Default::default(),
            shooter: None,
            ipc,
            captures: Default::default(),
            closing: Vec::new(),
            watch: None,
            blur: Default::default(),
            drag: None,
            bars: Default::default(),
            icons: Default::default(),
            overview: Default::default(),
            off_outputs: Vec::new(),
            output_places: HashMap::new(),
            lid_closed: false,
            all_keys: None,
            casts: Default::default(),
            picker: None,
            switcher: None,
            switcher_hold: None,
            switcher_eat: false,
            output_capture_source_state: smithay::wayland::image_capture_source::OutputCaptureSourceState::new_with_filter::<State, _>(&dh2, trusted),
            toplevel_capture_source_state: smithay::wayland::image_capture_source::ToplevelCaptureSourceState::new_with_filter::<State, _>(&dh2, trusted),
            image_copy_capture_state: smithay::wayland::image_copy_capture::ImageCopyCaptureState::new_with_filter::<State, _>(&dh2, trusted),
            last_frame: Instant::now(),
            animating: false,
            still,
            fx_clock: 0.0,
            on_battery: false,
            last_input: Instant::now(),
            jelly: None,
            access,
            zoom: Default::default(),
            last_draw: Instant::now(),
            frame_timer: None,
            config,
            compositor_state,
            xdg_shell_state,
            _xdg_decoration_state: xdg_decoration_state,
            layer_shell_state,
            shm_state,
            dmabuf_state: DmabufState::new(),
            dmabuf_global: None,
            _output_manager_state: output_manager_state,
            seat_state,
            data_device_state,
            primary_selection_state,
            data_control_state,
            ext_data_control_state,
            session_lock_state,
            foreign_toplevel_state,
            idle_notifier_state,
            idle_inhibitors: Vec::new(),
            idle_holds: Default::default(),
            app_shortcuts: Default::default(),
            xdg_activation_state,
            keyboard_shortcuts_inhibit_state: smithay::wayland::keyboard_shortcuts_inhibit::KeyboardShortcutsInhibitState::new::<State>(&dh2),
            syncobj_state: None,
            color: Default::default(),
            pacing: Default::default(),
            foreign: Default::default(),
            lease: None,
            session: Default::default(),
        }
    }

    /// The window with the whole of a display, shown on it now.
    pub fn fullscreen_window(&self, output: &Output) -> Option<crate::layout::WinId> {
        self.tiles(output).into_iter().find(|t| t.fullscreen && !t.hidden).map(|t| t.id)
    }

    /// What the window with the keyboard asked for through keyboard-shortcuts-inhibit, if it did.
    pub fn shortcuts_inhibitor(&self) -> Option<smithay::wayland::keyboard_shortcuts_inhibit::KeyboardShortcutsInhibitor> {
        use smithay::wayland::keyboard_shortcuts_inhibit::KeyboardShortcutsInhibitorSeat;
        let focus = self.seat.get_keyboard()?.current_focus()?;
        self.seat.keyboard_shortcuts_inhibitor_for_surface(&focus)
    }

    pub fn queue_redraw(&mut self) {
        self.redraw = true;
    }

    /// Draw one display again (by name), or every display with `None`. Displays of Softcore's
    /// own draw only those asked for; the others draw every display either way.
    pub fn queue_redraw_on(&mut self, output: Option<String>) {
        match output {
            Some(name) if !self.redraw_on.contains(&name) => self.redraw_on.push(name),
            Some(_) => {}
            None => self.redraw = true,
        }
    }

    /// Whether Mod is Alt (in a window of another desktop) or Super.
    pub fn mod_is_alt(&self) -> bool {
        match self.config.mod_key {
            ModKey::Alt => true,
            ModKey::Super => false,
            ModKey::Auto => self.nested,
        }
    }

    // ---- displays ----

    pub fn output_size(output: &Output) -> Size<i32, Logical> {
        let Some(mode) = output.current_mode() else { return (0, 0).into() };
        let size = output.current_transform().transform_size(mode.size);
        size.to_f64().to_logical(output.current_scale().fractional_scale()).to_i32_round()
    }

    pub fn output_geometry(output: &Output) -> Rectangle<i32, Logical> {
        Rectangle::new(output.current_location(), Self::output_size(output))
    }

    /// The way the settings turn a display. Not a window on another desktop: its picture
    /// has a way up of its own.
    fn rule_transform(output: &Output, rule: Option<&crate::config::OutputRule>) -> Option<smithay::utils::Transform> {
        use smithay::utils::Transform as T;
        let (turn, flip) = rule?.transform.filter(|_| output.name() != "winit")?;
        Some(match (flip, turn) {
            (false, 90) => T::_90,
            (false, 180) => T::_180,
            (false, 270) => T::_270,
            (true, 90) => T::Flipped90,
            (true, 180) => T::Flipped180,
            (true, 270) => T::Flipped270,
            (true, _) => T::Flipped,
            (false, _) => T::Normal,
        })
    }

    pub fn add_output(&mut self, output: Output) {
        let rule = self.config.outputs.iter().find(|r| r.name == output.name()).cloned();
        let scale = rule.as_ref().and_then(|r| r.scale).map(smithay::output::Scale::Fractional);
        output.change_current_state(None, Self::rule_transform(&output, rule.as_ref()), scale, None);
        let size = Self::output_size(&output);
        let props = output.physical_properties();
        let ident = crate::lid::identity(&output.name(), &props.make, &props.model, &props.serial_number);
        let others: Vec<_> = self.outputs.iter().map(Self::output_geometry).map(|g| (g.loc.x, g.loc.y, g.size.w, g.size.h)).collect();
        let loc = crate::lid::place(rule.as_ref().and_then(|r| r.position), self.output_places.get(&ident).copied(), (size.w, size.h), &others);
        output.change_current_state(None, None, None, Some(loc.into()));
        self.layout.add_monitor_as(&output.name(), &ident, (size.w, size.h));
        self.layout.set_scroll(&output.name(), rule.as_ref().and_then(|r| r.scroll));
        self.layout.set_output_layout(&output.name(), rule.as_ref().and_then(|r| r.layout));
        self.apply_names();
        if self.outputs.is_empty() {
            self.pointer_pos = (loc.0 as f64 + size.w as f64 / 2.0, loc.1 as f64 + size.h as f64 / 2.0).into();
        }
        self.outputs.push(output);
        self.update_areas();
        self.queue_redraw();
    }

    /// Whether a connected display is to be off: turned off in the settings, or the laptop's
    /// panel with the lid closed and another display there. `connected`: every display
    /// plugged in, on or off.
    pub fn wants_off(&self, name: &str, connected: &[String]) -> bool {
        let ruled_off = |n: &str| self.config.outputs.iter().any(|r| r.name == n && r.off);
        ruled_off(name) || crate::lid::panel_off(name, self.lid_closed, self.config.lid_off_when_docked, connected.iter().map(String::as_str).filter(|n| !ruled_off(n)))
    }

    /// The lid closed or opened: the laptop's panel goes off or comes on to match.
    pub fn set_lid(&mut self, closed: bool) {
        if self.lid_closed == closed {
            return;
        }
        tracing::info!("the lid is {}", if closed { "closed" } else { "open" });
        self.lid_closed = closed;
        self.reconfigure_outputs();
    }

    /// Resolutions, and displays turned off and on, as the settings and the lid say now.
    pub fn reconfigure_outputs(&mut self) {
        if let Some(mut backend) = self.backend.take() {
            match &mut backend {
                crate::backend::Backend::Udev(u) => u.reconfigure(self),
                crate::backend::Backend::Headless(h) => h.reconfigure(self),
                crate::backend::Backend::Winit(_) => {}
            }
            self.backend = Some(backend);
        }
    }

    /// Whether a display is on: not turned off (DPMS) by a program or `power-off-monitors`.
    pub fn display_on(&self, output: &Output) -> bool {
        self.output_power.is_on(&output.name())
    }

    /// A display has gone: programs are told at once, and its global is removed a while
    /// later. A program that had just heard of the display may ask for it after it has gone,
    /// and asking for a global that was removed outright ends the program.
    pub fn retire_global(&self, global: smithay::reexports::wayland_server::backend::GlobalId) {
        self.dh.disable_global::<State>(global.clone());
        let later = global.clone();
        let timer = smithay::reexports::calloop::timer::Timer::from_duration(Duration::from_secs(10));
        let set = self.handle.insert_source(timer, move |_, _, state| {
            state.dh.remove_global::<State>(later.clone());
            smithay::reexports::calloop::timer::TimeoutAction::Drop
        });
        if set.is_err() {
            self.dh.remove_global::<State>(global);
        }
    }

    pub fn remove_output(&mut self, output: &Output) {
        // The shell's surfaces there were made for that display: they are told to close, and
        // the shell makes new ones where it wants them.
        let layers: Vec<LayerSurface> = layer_map_for_output(output).layers().cloned().collect();
        for layer in layers {
            layer.layer_surface().send_close();
        }
        let props = output.physical_properties();
        let loc = output.current_location();
        self.output_places.insert(crate::lid::identity(&output.name(), &props.make, &props.model, &props.serial_number), (loc.x, loc.y));
        self.outputs.retain(|o| o != output);
        self.layout.remove_monitor(&output.name());
        self.lock.surfaces.retain(|(o, _)| o != output);
        self.blur.outputs.remove(&output.name());
        self.zoom.forget(&output.name());
        let displays: Vec<_> = self.outputs.iter().map(Self::output_geometry).map(|g| (g.loc.x, g.loc.y, g.size.w, g.size.h)).collect();
        if let Some((x, y)) = crate::lid::pointer_after((self.pointer_pos.x, self.pointer_pos.y), &displays) {
            self.pointer_pos = (x, y).into();
            self.update_pointer_focus();
        }
        self.queue_redraw();
    }

    /// A display changed size (or scale): the layout and the panels follow.
    pub fn output_resized(&mut self, output: &Output) {
        layer_map_for_output(output).arrange();
        for (o, s) in &self.lock.surfaces {
            if o == output {
                let size = Self::output_size(output);
                s.with_pending_state(|st| st.size = Some((size.w as u32, size.h as u32).into()));
                s.send_configure();
            }
        }
        self.update_areas();
        self.queue_redraw();
    }

    /// Give the layout the workspaces and scratchpads the settings name.
    pub fn apply_names(&mut self) {
        let wanted: Vec<_> = self.config.workspaces.iter().map(|w| (w.name.clone(), w.output.clone(), w.scroll, w.layout)).collect();
        self.layout.set_named_workspaces(&wanted);
        self.layout.set_scratchpad_sizes(self.config.scratchpads.iter().filter_map(|s| s.size.map(|z| (s.name.clone(), z))).collect());
    }

    pub fn output_named(&self, name: &str) -> Option<&Output> {
        self.outputs.iter().find(|o| o.name() == name)
    }

    /// The display with the focus.
    pub fn active_output(&self) -> Option<&Output> {
        self.layout.active_monitor().and_then(|m| self.output_named(&m.name)).or(self.outputs.first())
    }

    pub fn output_at(&self, pos: Point<f64, Logical>) -> Option<&Output> {
        self.outputs.iter().find(|o| Self::output_geometry(o).to_f64().contains(pos))
    }

    /// Tell the layout what room the panels leave on each display.
    pub fn update_areas(&mut self) {
        for o in &self.outputs {
            let size = Self::output_size(o);
            let zone = layer_map_for_output(o).non_exclusive_zone();
            if self.layout.set_geometry(&o.name(), (size.w, size.h), Rect::new(zone.loc.x, zone.loc.y, zone.size.w, zone.size.h)) {
                self.redraw = true;
            }
        }
    }

    // ---- windows ----

    pub fn win_for_surface(&self, surface: &WlSurface) -> Option<WinId> {
        self.wins.iter().find(|(_, w)| w.window.toplevel().is_some_and(|t| t.wl_surface() == surface)).map(|(id, _)| *id)
    }

    /// The size a floating window has chosen.
    pub fn float_size(&self) -> impl Fn(WinId) -> (i32, i32) + '_ {
        |id| Self::chosen_size(&self.wins, id)
    }

    /// The same, from the windows alone, for while the layout is being changed.
    pub fn chosen_size(wins: &HashMap<WinId, Win>, id: WinId) -> (i32, i32) {
        wins.get(&id).map(|w| w.window.geometry().size).map(|s| (s.w.max(1), s.h.max(1))).unwrap_or((1, 1))
    }

    /// Dialogs and windows that can't be resized float over the columns.
    pub fn wants_floating(window: &Window) -> bool {
        let Some(top) = window.toplevel() else { return false };
        if top.parent().is_some() {
            return true;
        }
        with_states(top.wl_surface(), |states| {
            let mut guard = states.cached_state.get::<SurfaceCachedState>();
            let s = guard.current();
            s.min_size.w > 0 && s.min_size.h > 0 && s.min_size == s.max_size
        })
    }

    /// Whether two windows are one program's: the same client, and for X11 programs (one
    /// client, xwayland-satellite) the same app id as well.
    fn same_app(a: &Window, b: &Window) -> bool {
        let client = |w: &Window| w.toplevel().and_then(|t| smithay::reexports::wayland_server::Resource::client(t.wl_surface())).map(|c| c.id());
        client(a).is_some() && client(a) == client(b) && Self::title_and_app_id(a).1 == Self::title_and_app_id(b).1
    }

    /// Whether `dialog` was opened over `window`.
    fn is_dialog_of(dialog: &Window, window: &Window) -> bool {
        let (Some(d), Some(w)) = (dialog.toplevel(), window.toplevel()) else { return false };
        d.parent().as_ref() == Some(w.wl_surface())
    }

    pub fn title_and_app_id(window: &Window) -> (String, String) {
        let Some(top) = window.toplevel() else { return Default::default() };
        with_states(top.wl_surface(), |states| {
            let data = states.data_map.get::<XdgToplevelSurfaceData>().unwrap().lock().unwrap();
            (data.title.clone().unwrap_or_default(), data.app_id.clone().unwrap_or_default())
        })
    }

    /// Its picture is needed after it has gone, to fade out with, and has to be taken while
    /// there still is one: before a commit that takes the frame away, and before the surface
    /// goes. Watched from the start, so this goes before Smithay's own hook, which lets the
    /// frame go when the surface does (a program killed outright).
    pub fn watch(surface: &WlSurface) {
        if !with_states(surface, |s| s.data_map.insert_if_missing(|| Watched)) {
            return;
        }
        add_pre_commit_hook::<State, _>(surface, |state, _, surface| {
            let leaving = with_states(surface, |s| matches!(s.cached_state.get::<SurfaceAttributes>().pending().buffer, Some(BufferAssignment::Removed)));
            if leaving && let Some(id) = state.win_for_surface(surface) {
                crate::render::remember(state, id);
            }
        });
        add_destruction_hook::<State, _>(surface, |state, surface| {
            if let Some(id) = state.win_for_surface(surface) {
                crate::render::remember(state, id);
            }
        });
    }

    /// A window has drawn its first frame: into the layout it goes.
    pub fn map_window(&mut self, window: Window) {
        let id = self.next_win;
        self.next_win += 1;
        let (title, app_id) = Self::title_and_app_id(&window);
        let asked_fullscreen = window.toplevel().is_some_and(|t| crate::handlers::asked_fullscreen(t.wl_surface()));
        let foreign = self.foreign_toplevel_state.new_toplevel::<State>(&title, &app_id);
        let tag = window.toplevel().and_then(|t| crate::window_hints::tag(t.wl_surface()));
        let rule = self.config.window_rule_tagged(&app_id, &title, tag.as_deref());
        // A dialog or a window of one size floats wherever it is; the rest go as their rule,
        // else their workspace, says.
        let floating = rule.floating.or_else(|| Self::wants_floating(&window).then_some(true));
        self.wins.insert(id, Win { window, foreign, output: None, windowed: false, deco: Default::default(), tab: None, shown: if self.config.animations { 0.0 } else { 1.0 }, picture: None, before: None, focused_at: self.start.elapsed(), rule: rule.clone(), bar: None, appear: None, bell_at: None });
        let effect = crate::effects::chosen(self, &rule, crate::effects::Moment::Open);
        if effect != crate::config::WindowEffect::Default
            && let Some(w) = self.wins.get_mut(&id)
        {
            w.appear = Some(crate::effects::Playing::new(effect, id));
        }
        // Another program's window doesn't take the focus, or the whole display, from a window
        // that has it (a game): it opens behind, unless its rule says `focus=true`.
        // A dialog over it is its own, even from another program (a portal's file chooser).
        let full = self.layout.fullscreen_where(rule.output.as_deref(), rule.workspace.as_ref()).and_then(|f| self.wins.get(&f)).zip(self.wins.get(&id));
        let focus = rule.focus.unwrap_or_else(|| full.is_none_or(|(f, new)| Self::same_app(&f.window, &new.window) || Self::is_dialog_of(&new.window, &f.window)));
        // A dialog of the window with the whole display floats over it, which stays full
        // screen.
        let over = full.is_some_and(|(f, new)| Self::is_dialog_of(&new.window, &f.window));
        // One of the last session's windows goes back where it was, whatever its rule says
        // about where windows like it open.
        let dialog = self.wins.get(&id).and_then(|w| w.window.toplevel()).is_some_and(|t| t.parent().is_some());
        let kept = if dialog { None } else { crate::session::claim(self, &app_id, &title) };
        let mut focus = focus;
        if let Some(name) = &rule.scratchpad {
            // Put away as it opens; shown at once when it is what the scratchpad key is
            // waiting for.
            self.layout.put_away(id, Some(name));
            if self.scratch_wanted.as_deref() == Some(name.as_str()) {
                self.scratch_wanted = None;
                self.layout.toggle_scratchpad(Some(name));
            }
        } else if let Some(kept) = kept {
            self.layout.set_bar_rule(id, rule.title_bar);
            match &kept.stand {
                Some(at) => {
                    // The window that had the focus has it again; until it comes, the first
                    // one back is what there is to look at.
                    focus = kept.focused || self.layout.active_workspace().is_none_or(|w| w.is_empty());
                    self.layout.open_restored(id, at, focus);
                }
                None => {
                    focus = false;
                    self.layout.put_away(id, None);
                }
            }
            crate::session::placed(self);
        } else {
            self.layout.set_bar_rule(id, rule.title_bar);
            let open = crate::layout::Open { floating, output: rule.output.as_deref(), workspace: rule.workspace.as_ref(), width: rule.width, maximized: rule.maximized == Some(true), focus, over };
            self.layout.open_window(id, open);
            if focus && (rule.fullscreen == Some(true) || asked_fullscreen) {
                self.layout.set_fullscreen(id, Some(true));
            }
        }
        if focus {
            self.layer_focus = None;
        }
        self.queue_redraw();
    }

    pub fn unmap_window(&mut self, id: WinId) -> Option<Window> {
        crate::session::closing(self);
        crate::render::start_closing(self, id, crate::effects::Moment::Close);
        if self.all_keys == Some(id) {
            self.all_keys = None;
        }
        let win = self.wins.remove(&id)?;
        crate::switcher::refresh(self);
        self.layout.remove_window(id);
        self.foreign_toplevel_state.remove_toplevel(&win.foreign);
        for o in &self.outputs {
            win.window.output_leave(o);
        }
        self.queue_redraw();
        Some(win.window)
    }

    /// The windows on a display now, bottom first.
    pub fn tiles(&self, output: &Output) -> Vec<Tile> {
        match self.layout.monitor(&output.name()) {
            Some(m) => match self.overview_map(&self.layout.mons[m]) {
                Some(map) => self.overview_tiles(m, &map),
                None => self.layout.tiles(m, &self.float_size()),
            },
            None => Vec::new(),
        }
    }

    /// Tell every window its size and whether it is the active one, and which display it is on.
    fn sync_windows(&mut self) {
        let active = self.layout.active_window();
        for mi in 0..self.layout.mons.len() {
            let name = self.layout.mons[mi].name.clone();
            let Some(output) = self.output_named(&name).cloned() else { continue };
            let sizes = self.layout.sizes(mi, &self.float_size());
            for t in sizes {
                // A floating window chooses its size, but one from the scratchpad is given one.
                let scratch = self.layout.float_size(t.id);
                let Some(win) = self.wins.get_mut(&t.id) else { continue };
                let Some(top) = win.window.toplevel() else { continue };
                top.with_pending_state(|s| {
                    s.size = if t.floating { scratch.map(Into::into) } else { Some((t.rect.w, t.rect.h).into()) };
                    for st in [xdg_toplevel::State::TiledLeft, xdg_toplevel::State::TiledRight, xdg_toplevel::State::TiledTop, xdg_toplevel::State::TiledBottom] {
                        if t.floating {
                            s.states.unset(st);
                        } else {
                            s.states.set(st);
                        }
                    }
                    if t.fullscreen || win.windowed {
                        s.states.set(xdg_toplevel::State::Fullscreen);
                    } else {
                        s.states.unset(xdg_toplevel::State::Fullscreen);
                    }
                    if active == Some(t.id) {
                        s.states.set(xdg_toplevel::State::Activated);
                    } else {
                        s.states.unset(xdg_toplevel::State::Activated);
                    }
                });
                // Which formats to draw in, ahead of the size that goes with them.
                if let Some(crate::backend::Backend::Udev(u)) = &self.backend
                    && let Some(feedback) = u.feedback(&name)
                {
                    let wanted = if t.fullscreen { &feedback.scanout } else { &feedback.render };
                    smithay::desktop::utils::send_dmabuf_feedback_surface_tree(top.wl_surface(), &output, |_, _| Some(output.clone()), |_, _| wanted);
                }
                if top.is_initial_configure_sent() {
                    top.send_pending_configure();
                }
                if win.output.as_deref() != Some(name.as_str()) {
                    for o in &self.outputs {
                        if *o != output {
                            win.window.output_leave(o);
                        }
                    }
                    win.window.output_enter(&output, Rectangle::from_size((i32::MAX, i32::MAX).into()));
                    win.output = Some(name.clone());
                    send_scale(win.window.toplevel().unwrap().wl_surface(), &output);
                }
            }
        }
    }

    // ---- who has the keyboard ----

    fn focus_target(&self) -> Option<WlSurface> {
        if self.lock.locked {
            let on = self.active_output();
            return self.lock.surfaces.iter().find(|(o, _)| Some(o) == on).or(self.lock.surfaces.first()).map(|(_, s)| s.wl_surface().clone());
        }
        if self.ui.panel != Panel::None {
            return None;
        }
        // A launcher or menu that asks for every key gets them, wherever the pointer is.
        for o in &self.outputs {
            let map = layer_map_for_output(o);
            for layer in [Layer::Overlay, Layer::Top] {
                if let Some(l) = map.layers_on(layer).rev().find(|l| l.cached_state().keyboard_interactivity == KeyboardInteractivity::Exclusive) {
                    return Some(l.wl_surface().clone());
                }
            }
        }
        if let Some(l) = &self.layer_focus {
            return Some(l.wl_surface().clone());
        }
        let id = self.layout.active_window()?;
        self.wins.get(&id).and_then(|w| w.window.toplevel()).map(|t| t.wl_surface().clone())
    }

    /// The screens lock: from here on nothing but lock surfaces is drawn, and nothing of the
    /// session keeps the keyboard, the pointer or a finger. An open menu, a drag or a window
    /// being moved would otherwise hold them, and what's typed for the lock screen would go
    /// to the menu's app.
    pub fn lock_session(&mut self) {
        self.lock.locked = true;
        crate::switcher::cancel(self);
        self.lock.surfaces.clear();
        let roots: Vec<WlSurface> = self.wins.values().filter_map(|w| w.window.toplevel().map(|t| t.wl_surface().clone())).chain(self.outputs.iter().flat_map(|o| layer_map_for_output(o).layers().map(|l| l.wl_surface().clone()).collect::<Vec<_>>())).collect();
        for root in roots {
            for (popup, _) in smithay::desktop::PopupManager::popups_for_surface(&root) {
                let _ = smithay::desktop::PopupManager::dismiss_popup(&root, &popup);
            }
        }
        if let Some(touch) = self.seat.get_touch() {
            touch.unset_grab(self);
        }
        // Nor an app's own pointer picture: the lock screen sets its own.
        self.cursor_status = CursorImageStatus::default_named();
        self.update_focus();
        self.update_pointer_focus();
        self.queue_redraw();
    }

    /// Whether the program that locked the screens is still there.
    pub fn lock_screen_alive(&self) -> bool {
        use smithay::reexports::wayland_server::Resource as _;
        self.lock.holder.as_ref().is_some_and(|l| l.is_alive())
    }

    /// Now and then: the screens are locked and the lock screen has gone (it crashed, or was
    /// killed before it drew anything), so they are black with nowhere to give the password.
    /// Rivet Shell starts its own again; when nothing has after a moment, Softcore starts one:
    /// through the shell, which knows the person's lock program, else Rivet Shell's directly.
    /// Again every few seconds while there is still none.
    pub fn watch_lock(&mut self) {
        if !self.lock.locked || self.lock_screen_alive() {
            self.lock.orphaned = None;
            return;
        }
        let now = Instant::now();
        let since = *self.lock.orphaned.get_or_insert(now);
        if now.duration_since(since) < Duration::from_secs(1) || self.lock.called.is_some_and(|t| now.duration_since(t) < Duration::from_secs(6)) {
            return;
        }
        self.lock.called = Some(now);
        let command = std::env::var("SOFTCORE_LOCK_SCREEN").ok().filter(|c| !c.trim().is_empty()).unwrap_or_else(|| "rivet-shell msg lock 2>/dev/null || exec rivet-shell lock".into());
        tracing::warn!("the screens are locked with no lock screen; starting one ({command})");
        self.spawn(&command);
    }

    pub fn update_focus(&mut self) {
        if self.layer_focus.as_ref().is_some_and(|l| !l.alive() || l.cached_state().keyboard_interactivity == KeyboardInteractivity::None) {
            self.layer_focus = None;
        }
        // A window with a modal dialog open gives the keyboard to the dialog.
        if let Some(dialog) = self.layout.active_window().and_then(|id| self.modal_over(id)) {
            self.layout.focus_window(dialog);
        }
        let target = self.focus_target();
        let Some(keyboard) = self.seat.get_keyboard() else { return };
        // An open menu holds the keyboard until it closes, but never over the lock screen.
        if keyboard.is_grabbed() {
            if !self.lock.locked {
                return;
            }
            keyboard.unset_grab(self);
        }
        if keyboard.current_focus() != target {
            keyboard.set_focus(self, target, SERIAL_COUNTER.next_serial());
            if let Some(id) = self.layout.active_window() {
                let now = self.start.elapsed();
                if let Some(w) = self.wins.get_mut(&id) {
                    w.focused_at = now;
                }
            }
        }
    }

    /// What is under the pointer can change without the pointer moving (a window opens, a
    /// column scrolls away): tell the old surface it left and the new one it entered.
    fn update_pointer_focus(&mut self) {
        if let CursorImageStatus::Surface(s) = &self.cursor_status
            && !s.alive()
        {
            self.cursor_status = CursorImageStatus::default_named();
        }
        let Some(pointer) = self.seat.get_pointer() else { return };
        if pointer.is_grabbed() {
            if !self.lock.locked {
                return;
            }
            let time = self.start.elapsed().as_millis() as u32;
            pointer.unset_grab(self, SERIAL_COUNTER.next_serial(), smithay::backend::input::InputTime::from_millis(time));
        }
        let under = self.surface_under(self.pointer_pos);
        if pointer.current_focus() != under.as_ref().map(|(s, _)| s.clone()) {
            let time = self.start.elapsed().as_millis() as u32;
            pointer.motion(self, under, &smithay::input::pointer::MotionEvent { location: self.pointer_pos, serial: SERIAL_COUNTER.next_serial(), time: smithay::backend::input::InputTime::from_millis(time) });
            pointer.frame(self);
        }
    }

    // ---- once round the loop ----

    /// After every batch of events: drop what has gone, and bring windows, focus and anyone
    /// listening up to date.
    pub fn refresh(&mut self) {
        let dead: Vec<WinId> = self.wins.iter().filter(|(_, w)| !w.window.alive()).map(|(id, _)| *id).collect();
        for id in dead {
            self.unmap_window(id);
        }
        self.unmapped.retain(|w| w.alive());
        self.lock.surfaces.retain(|(_, s)| s.alive());
        self.popups.cleanup();
        for o in &self.outputs {
            layer_map_for_output(o).cleanup();
        }
        self.foreign_toplevel_state.cleanup_closed_handles();
        self.update_areas();
        // Before windows are told their new sizes, while they still look as they did.
        crate::render::keep_before(self);
        self.sync_windows();
        self.update_focus();
        crate::zoom::focus_moved(self);
        self.update_pointer_focus();
        self.update_capture_sizes();
        crate::cast::refresh(self);
        crate::picker::refresh(self);
        crate::shot::refresh(self);
        crate::idle_hold::refresh(self);
        crate::app_shortcuts::refresh(self);
        crate::ipc::notify(self);
        crate::workspaces::refresh(self);
        crate::output_management::refresh(self);
        crate::output_power::refresh(self);
        crate::gamma::refresh(self);
        crate::wlr_toplevels::refresh(self);
        crate::freeze::refresh(self);
        crate::backend::schedule_frame(self);
        let _ = self.dh.flush_clients();
    }

    /// Move everything that is sliding or fading on; true when a frame should be drawn.
    pub fn advance(&mut self) -> bool {
        let now = Instant::now();
        let dt = step(now.duration_since(self.last_frame).as_secs_f64(), self.animating, crate::backend::frame_gap(self).as_secs_f64());
        self.last_frame = now;
        let mut moving = self.layout.advance(dt);
        // Windows appearing, and going.
        let speed = self.config.animation_speed;
        let close = if self.config.animations { dt * speed / crate::render::CLOSE } else { 1.0 };
        // A stronger spring takes a window longer to appear.
        let appear = speed * crate::render::OPEN / crate::render::Appear::of(&self.config.layout, self.moves()).seconds;
        for w in self.wins.values_mut().filter(|w| w.shown < 1.0) {
            let effect = w.appear.as_ref().map(|fx| fx.effect);
            let pace = if effect.is_none_or(|e| e == crate::config::WindowEffect::Default) { appear } else { speed };
            w.shown = (w.shown + crate::effects::open_step(effect, self.config.animations, dt, pace)).min(1.0);
            if w.shown >= 1.0 {
                w.appear = None;
            }
            moving = true;
        }
        // The overview zooms out on the spring, and back in without going past the usual size.
        let spring = crate::spring::Spring::new(if self.moves() { speed } else { 0.0 }, self.config.layout.spring.then_some(self.config.layout.spring_strength));
        let o = &mut self.overview;
        if !o.held && (o.p != o.on as u8 as f64 || o.speed != 0.0) {
            moving |= crate::spring::towards(&spring, &mut o.p, &mut o.speed, o.on as u8 as f64, dt, 0.001);
            if !o.on && o.p < 0.0 {
                (o.p, o.speed) = (0.0, 0.0);
            }
        }
        moving |= !self.closing.is_empty();
        let animated = self.config.animations;
        self.closing.retain_mut(|c| {
            c.t += if animated { dt * speed / c.duration } else { close };
            c.t < 1.0
        });
        moving |= self.ui.fade_on(dt);
        moving |= crate::fx::advance(self, dt);
        moving |= crate::wobbly::advance(self, dt);
        let moves = self.moves();
        moving |= self.zoom.advance(dt, moves);
        let was = std::mem::replace(&mut self.animating, moving);
        let wanted = std::mem::take(&mut self.redraw);
        wanted || moving || was
    }

    /// The moment a watched file changes, and every two seconds besides: the settings and
    /// the desktop's colours.
    pub fn check_files(&mut self) {
        if self.config.changed_on_disk() {
            self.reload_config();
        }
        crate::fx::check_power(self);
        let still = !rivet_look::palette::animations_enabled();
        if still != self.still {
            self.still = still;
            self.layout.set_options(Self::layout_options(&self.config, still));
        }
        if self.ui.check_look(self.config.animations) {
            self.update_cursors();
            self.icons.forget();
            // A title bar as tall as the look's follows it.
            self.layout.set_options(Self::layout_options(&self.config, self.still));
            self.queue_redraw();
        }
    }

    /// The pointer's pictures again, when the setting, the style or the accent changed.
    fn update_cursors(&mut self) {
        let (style, accent) = self.ui.cursor_look(&self.config);
        if self.cursors.update(&self.config.cursor_theme, self.config.cursor_size, style, accent) {
            self.queue_redraw();
        }
    }

    /// What the layout is told: the settings' options, with nothing sliding while the desktop
    /// asks for less motion.
    fn layout_options(config: &crate::config::Config, still: bool) -> crate::config::Options {
        let mut o = config.layout.clone();
        if still {
            o.animation_speed = 0.0;
        }
        if o.title_bar == 0 {
            o.title_bar = crate::titlebar::bar(config).points().round() as i32;
        }
        o
    }

    /// Whether things move on their way: slide, grow and zoom.
    pub fn moves(&self) -> bool {
        self.config.animations && !self.still
    }

    /// Back to the keyboard layout of the settings, after a virtual keyboard used its own.
    pub fn restore_keymap(&mut self) {
        if !std::mem::take(&mut self.borrowed_keymap) {
            return;
        }
        let Some(k) = self.seat.get_keyboard() else { return };
        let c = self.config.clone();
        let xkb = XkbConfig { layout: &c.xkb_layout, variant: &c.xkb_variant, options: (!c.xkb_options.is_empty()).then(|| c.xkb_options.clone()), ..Default::default() };
        if k.set_xkb_config(self, xkb).is_err() {
            let _ = k.set_xkb_config(self, XkbConfig::default());
        }
    }

    /// Each display as its rule says now: way up, scale and place, then on or off and its mode.
    pub fn apply_output_rules(&mut self) {
        for o in self.outputs.clone() {
            self.layout.set_scroll(&o.name(), self.config.outputs.iter().find(|r| r.name == o.name()).and_then(|r| r.scroll));
            self.layout.set_output_layout(&o.name(), self.config.outputs.iter().find(|r| r.name == o.name()).and_then(|r| r.layout));
            if let Some(r) = self.config.outputs.iter().find(|r| r.name == o.name()).cloned() {
                o.change_current_state(None, Self::rule_transform(&o, Some(&r)), r.scale.map(smithay::output::Scale::Fractional), r.position.map(Into::into));
                self.output_resized(&o);
            }
        }
        self.reconfigure_outputs();
    }

    pub fn reload_config(&mut self) {
        let new = crate::config::load();
        let old = std::mem::replace(&mut self.config, new);
        crate::output_management::keep_applied(self);
        self.layout.set_options(Self::layout_options(&self.config, self.still));
        self.apply_names();
        self.chord = None;
        for (id, w) in self.wins.iter_mut() {
            let (title, app_id) = Self::title_and_app_id(&w.window);
            let tag = w.window.toplevel().and_then(|t| crate::window_hints::tag(t.wl_surface()));
            w.rule = self.config.window_rule_tagged(&app_id, &title, tag.as_deref());
            self.layout.set_bar_rule(*id, w.rule.title_bar);
        }
        let num_lock = self.seat.get_keyboard().map(|k| k.modifier_state().num_lock);
        if let Some(k) = self.seat.get_keyboard() {
            if (&old.xkb_layout, &old.xkb_variant, &old.xkb_options) != (&self.config.xkb_layout, &self.config.xkb_variant, &self.config.xkb_options) {
                let c = self.config.clone();
                let xkb = XkbConfig { layout: &c.xkb_layout, variant: &c.xkb_variant, options: (!c.xkb_options.is_empty()).then(|| c.xkb_options.clone()), ..Default::default() };
                if k.set_xkb_config(self, xkb).is_err() {
                    self.config.errors.push("the keyboard layout couldn't be loaded".into());
                }
                // A window's layout was a place in the old list, which may now be another one.
                self.layouts.forget();
            }
            k.change_repeat_info(self.config.repeat_rate, self.config.repeat_delay);
        }
        // Num Lock is set when it's asked for anew, and otherwise left as the person has it,
        // which a new layout would forget.
        if old.numlock != self.config.numlock {
            self.set_num_lock(self.config.numlock);
        } else if let Some(on) = num_lock {
            self.set_num_lock(on);
        }
        for d in &mut self.input_devices {
            crate::pointers::apply(d, &self.config);
        }
        if !self.config.middle_click_paste {
            smithay::wayland::selection::primary_selection::clear_primary_selection(&self.dh, &self.seat);
        }
        let config = self.config.clone();
        let out = self.access.configure(&config);
        self.keys_out(out, None);
        self.update_cursors();
        self.apply_output_rules();
        self.ui.settings_changed(&self.config);
        if !self.config.errors.is_empty() {
            self.ui.show(Panel::Errors);
        } else if self.ui.panel == Panel::Errors {
            self.ui.show(Panel::None);
        }
        self.queue_redraw();
    }

    // ---- actions ----

    /// XCURSOR_THEME and XCURSOR_SIZE for what Softcore starts: the installed Xcursor theme
    /// that is the cursor in use (docs/cursors.md), else nothing, leaving them as they are.
    pub fn cursor_env(&self) -> Vec<(&'static str, String)> {
        self.cursors.xcursor_theme().map(|t| vec![("XCURSOR_THEME", t), ("XCURSOR_SIZE", self.config.cursor_size.to_string())]).unwrap_or_default()
    }

    pub fn spawn(&self, command: &str) {
        let _ = self.start(command);
    }

    /// Start a command as `spawn` does, and give back the program running it.
    pub fn start(&self, command: &str) -> Option<std::process::Child> {
        let mut c = std::process::Command::new("sh");
        c.arg("-c").arg(command);
        crate::limits::restore(&mut c);
        c.env("WAYLAND_DISPLAY", &self.socket).env("SOFTCORE_SOCKET", self.ipc.path()).env("XDG_CURRENT_DESKTOP", &crate::desktop::names().current).env("XDG_SESSION_DESKTOP", &crate::desktop::names().session).env("XDG_SESSION_TYPE", "wayland");
        // Under Glass, what shows through is kept to a band of lightness: Rivet's apps may then
        // make their surfaces clearer (rivet-look's `glass::banded`).
        c.env("RIVET_GLASS_BAND", "1");
        // In a window of another desktop, its own sockets would send clients' questions there.
        for k in ["NIRI_SOCKET", "HYPRLAND_INSTANCE_SIGNATURE", "SWAYSOCK", "DISPLAY"] {
            c.env_remove(k);
        }
        if let Some(x11) = &self.x11 {
            c.env("DISPLAY", format!(":{}", x11.display));
        }
        // What Softcore starts can ask it things with `softcore msg` (Rivet Shell does, for
        // its workspaces), wherever this Softcore was started from.
        if let Some(dir) = std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.to_path_buf())) {
            let path = std::env::var_os("PATH").unwrap_or_default();
            if !std::env::split_paths(&path).any(|p| p == dir)
                && let Ok(joined) = std::env::join_paths(std::env::split_paths(&path).chain([dir]))
            {
                c.env("PATH", joined);
            }
        }
        // Qt apps in the desktop's colors, while Rivet Shell keeps a color scheme for them
        // (looked at on each start, so turning it on or off counts from the next app). A
        // platform theme named before Softcore started, or in its `env.` settings, wins.
        if std::env::var_os("QT_QPA_PLATFORMTHEME").is_none()
            && let Some(theme) = rivet_look::qt::session_theme()
        {
            c.env("QT_QPA_PLATFORMTHEME", theme);
        }
        // The same cursor in apps that load their own (GTK 3, X11 programs), when the theme in
        // use is installed as an Xcursor theme. `env.` settings win.
        for (k, v) in self.cursor_env() {
            c.env(k, v);
        }
        for (k, v) in &self.config.env {
            c.env(k, v);
        }
        c.stdin(std::process::Stdio::null());
        // Softcore doesn't wait for what it starts (see main), and a program started that way
        // would inherit not being able to wait for anything either: every command it ran
        // itself would seem to fail. Give it back the usual way.
        unsafe {
            use std::os::unix::process::CommandExt;
            c.pre_exec(|| {
                libc::signal(libc::SIGCHLD, libc::SIG_DFL);
                Ok(())
            });
        }
        c.spawn().inspect_err(|e| tracing::warn!("couldn't run {command:?}: {e}")).ok()
    }

    pub fn do_action(&mut self, action: Action) {
        if crate::float::action(self, &action) {
            self.queue_redraw();
            return;
        }
        use crate::layout::Dir;
        let active = self.layout.active_window();
        match action {
            Action::Spawn(c) => self.spawn(&c),
            Action::Quit { confirm: true } => self.ui.show(Panel::Quit),
            Action::Quit { confirm: false } => self.signal.stop(),
            Action::CloseWindow => {
                if let Some(top) = active.and_then(|id| self.wins.get(&id)).and_then(|w| w.window.toplevel()) {
                    top.send_close();
                }
            }
            Action::Focus(d) => self.layout.focus(d),
            Action::FocusColumnFirst => self.layout.focus_column_edge(false),
            Action::FocusColumnLast => self.layout.focus_column_edge(true),
            Action::MoveColumn(d) => self.layout.move_column(d),
            Action::ConsumeOrExpel(d) => self.layout.consume_or_expel(if d == Dir::Left { Dir::Left } else { Dir::Right }),
            Action::SwitchPresetWidth => self.layout.switch_preset_width(),
            Action::SetColumnWidth(WidthChange::By(b)) => self.layout.change_width(b),
            Action::SetColumnWidth(WidthChange::To(w)) => self.layout.set_width(w),
            Action::SetWindowHeight(WidthChange::By(b)) => self.layout.set_height(Some(b), true),
            Action::SetWindowHeight(WidthChange::To(h)) => self.layout.set_height(Some(h), false),
            Action::ResetWindowHeight => self.layout.set_height(None, false),
            Action::MaximizeColumn => self.layout.toggle_maximized(),
            Action::ToggleTabbed => self.layout.toggle_tabbed(),
            Action::WorkspaceScroll(to) => self.layout.set_workspace_scroll(to),
            Action::WorkspaceLayout(to) => self.layout.set_workspace_layout(to),
            Action::FullscreenWindow => {
                if let Some(id) = active {
                    if let Some(w) = self.wins.get_mut(&id) {
                        w.windowed = false;
                    }
                    self.layout.set_fullscreen(id, None);
                }
            }
            Action::WindowedFullscreen => {
                if let Some(id) = active {
                    self.layout.set_fullscreen(id, Some(false));
                    if let Some(w) = self.wins.get_mut(&id) {
                        w.windowed = !w.windowed;
                    }
                }
            }
            Action::CenterColumn => self.layout.center_column(),
            Action::ToggleFloating => {
                if let Some(id) = active {
                    self.layout.toggle_floating(id);
                }
            }
            // Put away, a window fades out as one that closed does; shown, it fades in.
            Action::MoveToScratchpad(name) => {
                if let Some(id) = active {
                    crate::render::start_closing(self, id, crate::effects::Moment::Minimize);
                    self.layout.move_to_scratchpad(name.as_deref());
                }
            }
            Action::ToggleScratchpad(name) => {
                for id in self.layout.scratchpad_in_view(name.as_deref()) {
                    crate::render::start_closing(self, id, crate::effects::Moment::Minimize);
                }
                match self.layout.toggle_scratchpad(name.as_deref()) {
                    crate::layout::Scratch::Shown(id) => {
                        if self.config.animations {
                            let effect = self.wins.get(&id).map(|w| crate::effects::chosen(self, &w.rule, crate::effects::Moment::Minimize)).unwrap_or_default();
                            if let Some(w) = self.wins.get_mut(&id) {
                                w.shown = 0.0;
                                w.appear = (effect != crate::config::WindowEffect::Default).then(|| crate::effects::Playing::new(effect, id));
                            }
                        }
                    }
                    // A named scratchpad with nothing in it starts its program, and shows
                    // the window when it comes.
                    crate::layout::Scratch::Empty => {
                        let command = name.as_ref().and_then(|n| self.config.scratchpads.iter().find(|s| s.name == *n)).and_then(|s| s.command.clone());
                        if let Some(c) = command {
                            self.scratch_wanted = name;
                            self.spawn(&c);
                        }
                    }
                    crate::layout::Scratch::Hidden => {}
                }
            }
            Action::AppShortcut(app, id) => crate::app_shortcuts::fire(self, &app, &id),
            Action::ToggleShortcutsInhibit => match self.shortcuts_inhibitor() {
                // A window that asked for every key: taken back, and given again.
                Some(i) if i.is_active() => i.inactivate(),
                Some(i) => i.activate(),
                None => self.all_keys = if self.all_keys.is_some() && self.all_keys == active { None } else { active },
            },
            Action::ShortcutsInhibit(on) => self.all_keys = if on { active } else { None },
            Action::SwitchFloatingFocus => self.layout.switch_floating_focus(),
            Action::FocusWorkspace(w) => {
                let was = self.layout.active_mon;
                self.layout.focus_workspace_ref(&w);
                if self.layout.active_mon != was {
                    self.warp_pointer_to_active_output();
                }
            }
            Action::FocusWorkspaceBy(b) => self.layout.focus_workspace_by(b),
            Action::MoveToWorkspace { to, column } => self.layout.move_to_workspace_ref(&to, column),
            Action::MoveToWorkspaceBy { by, column } => self.layout.move_to_workspace_by(by, column),
            Action::FocusMonitor(b) => {
                if self.layout.focus_monitor(b) {
                    self.warp_pointer_to_active_output();
                }
            }
            Action::MoveColumnToMonitor(b) => {
                let wins = &self.wins;
                self.layout.move_column_to_monitor(b, &|id| Self::chosen_size(wins, id));
            }
            Action::Overview(on) => {
                self.set_overview(on.unwrap_or(!self.overview.on));
                return;
            }
            Action::SwitchWindows { back, app } => {
                crate::switcher::press(self, back, app);
                return;
            }
            Action::Zoom(change) => {
                crate::zoom::change(self, change);
                return;
            }
            Action::ShowHotkeyOverlay => self.ui.show(if self.ui.panel == Panel::Keys { Panel::None } else { Panel::Keys }),
            Action::PowerOffMonitors => crate::output_power::set(self, None, false),
            Action::PowerOnMonitors => crate::output_power::set(self, None, true),
            Action::ReloadConfig => self.reload_config(),
            Action::ChangeVt(n) => {
                if self.backend.as_mut().is_some_and(|b| b.change_vt(n)) {
                    // A switch that doesn't happen (to the TTY already shown) leaves Softcore on
                    // screen with its color tables taken off: put them back.
                    let _ = self.handle.insert_source(smithay::reexports::calloop::timer::Timer::from_duration(std::time::Duration::from_secs(3)), |_, _, state| {
                        if let Some(crate::backend::Backend::Udev(u)) = state.backend.as_mut() {
                            u.put_back_color();
                        }
                        smithay::reexports::calloop::timer::TimeoutAction::Drop
                    });
                }
            }
            Action::Screenshot => {
                crate::shot::open(self);
                return;
            }
            Action::ScreenshotScreen(file) => {
                if let Some(o) = self.active_output().map(|o| o.name()) {
                    self.screenshots.ask(crate::shot::Wanted { what: crate::shot::What::Screen(o), file: file.map(PathBuf::from), pointer: false, save: true, edit: false, reply: None, color: false });
                }
                self.queue_redraw();
                return;
            }
            Action::ScreenshotWindow(file) => {
                if let Some(id) = self.layout.active_window() {
                    self.screenshots.ask(crate::shot::Wanted { what: crate::shot::What::Window(id), file: file.map(PathBuf::from), pointer: false, save: true, edit: false, reply: None, color: false });
                }
                self.queue_redraw();
                return;
            }
        }
        self.layer_focus = None;
        self.queue_redraw();
    }

    fn warp_pointer_to_active_output(&mut self) {
        if let Some(g) = self.active_output().map(Self::output_geometry) {
            self.pointer_pos = (g.loc.x as f64 + g.size.w as f64 / 2.0, g.loc.y as f64 + g.size.h as f64 / 2.0).into();
        }
    }

    // ---- what is under the pointer ----

    /// The surface at a point, and where that surface's corner is.
    pub fn surface_under(&self, pos: Point<f64, Logical>) -> Option<(WlSurface, Point<f64, Logical>)> {
        // An open panel of Softcore's own takes the pointer: nothing under it is clicked.
        if self.ui.panel != Panel::None && !self.lock.locked {
            return None;
        }
        let output = self.output_at(pos)?;
        let origin = Self::output_geometry(output).loc.to_f64();
        let local = pos - origin;
        if self.lock.locked {
            return self.lock.surfaces.iter().find(|(o, _)| o == output).map(|(_, s)| (s.wl_surface().clone(), origin));
        }
        let map = layer_map_for_output(output);
        // The top-most surface of a layer whose input region takes the point: one that lets the
        // pointer through (a panel that only takes it along a strip) hands it to those beneath.
        let layer_under = |layer: Layer| {
            map.layers_on(layer).rev().find_map(|l| {
                let geo = map.layer_geometry(l)?;
                l.surface_under(local - geo.loc.to_f64(), WindowSurfaceType::ALL).map(|(s, p)| (s, (p + geo.loc).to_f64() + origin))
            })
        };
        // In the overview the windows are pictures to pick from: only the shell's panels,
        // which stay as they are, hear from the pointer.
        if self.overview.on {
            return layer_under(Layer::Overlay).or_else(|| layer_under(Layer::Top));
        }
        let tiles = self.tiles(output);
        // A window's surface at the point, or Some(None) where Softcore's title bar over a
        // window is, which keeps the pointer from whatever is beneath.
        let window_under = |fullscreen: bool| {
            tiles.iter().rev().filter(|t| (t.fullscreen || t.above) == fullscreen && !t.hidden).find_map(|t| {
                let on_bar = t.bar > 0 && local.x >= t.rect.x as f64 && local.x < (t.rect.x + t.rect.w) as f64 && local.y >= (t.rect.y - t.bar) as f64 && local.y < t.rect.y as f64;
                if on_bar {
                    return Some(None);
                }
                let w = &self.wins.get(&t.id)?.window;
                let loc = Point::<i32, Logical>::from((t.rect.x, t.rect.y)) - w.geometry().loc;
                w.surface_under(local - loc.to_f64(), WindowSurfaceType::ALL).map(|(s, p)| Some((s, (p + loc).to_f64() + origin)))
            })
        };
        if let Some(hit) = layer_under(Layer::Overlay).or_else(|| window_under(true).flatten()).or_else(|| layer_under(Layer::Top)) {
            return Some(hit);
        }
        if let Some(hit) = window_under(false) {
            return hit;
        }
        layer_under(Layer::Bottom).or_else(|| layer_under(Layer::Background))
    }

    /// The window at a point (its popups count as the window).
    pub fn window_under(&self, pos: Point<f64, Logical>) -> Option<WinId> {
        let (surface, _) = self.surface_under(pos)?;
        let root = root_surface(&surface);
        self.win_for_surface(&root).or_else(|| {
            // A popup: find the window it belongs to.
            let popup = self.popups.find_popup(&root)?;
            let parent = smithay::desktop::find_popup_root_surface(&popup).ok()?;
            self.win_for_surface(&parent)
        })
    }

    pub fn layer_under(&self, pos: Point<f64, Logical>) -> Option<LayerSurface> {
        let (surface, _) = self.surface_under(pos)?;
        let root = root_surface(&surface);
        let root = match self.popups.find_popup(&root) {
            Some(p) => smithay::desktop::find_popup_root_surface(&p).ok()?,
            None => root,
        };
        self.outputs.iter().find_map(|o| layer_map_for_output(o).layer_for_surface(&root, WindowSurfaceType::TOPLEVEL).cloned())
    }
}

/// A connection that wakes the loop when the other end writes to it or hangs up, so whoever
/// keeps it (a cast, the picker) notices then rather than whenever something else happens.
/// Watching stops when this is dropped.
pub struct Hangup {
    handle: LoopHandle<'static, State>,
    token: Option<RegistrationToken>,
}

impl Hangup {
    pub fn new(handle: &LoopHandle<'static, State>, stream: &std::os::unix::net::UnixStream) -> Self {
        let token = stream.try_clone().ok().and_then(|copy| handle.insert_source(Generic::new(copy, Interest::READ, Mode::Edge), |_, _, _| Ok(PostAction::Continue)).ok());
        Hangup { handle: handle.clone(), token }
    }
}

impl Drop for Hangup {
    fn drop(&mut self) {
        if let Some(t) = self.token.take() {
            self.handle.remove(t);
        }
    }
}

pub fn root_surface(surface: &WlSurface) -> WlSurface {
    let mut root = surface.clone();
    while let Some(parent) = smithay::wayland::compositor::get_parent(&root) {
        root = parent;
    }
    root
}

/// Tell a surface and everything under it the scale of the display it is on.
pub fn send_scale(surface: &WlSurface, output: &Output) {
    let scale = output.current_scale();
    let transform = output.current_transform();
    with_surface_tree_downward(
        surface,
        (),
        |_, _, _| TraversalAction::DoChildren(()),
        |s, states, _| {
            send_surface_state(s, states, scale.integer_scale(), transform);
            with_fractional_scale(states, |f| f.set_preferred_scale(scale.fractional_scale()));
        },
        |_, _, _| true,
    );
}

/// How far to move what slides on, `since` seconds after the last step. The first step after
/// a rest is one refresh of the fastest display (`refresh`), however long the rest was; while
/// moving, what passed, up to a tenth of a second.
fn step(since: f64, animating: bool, refresh: f64) -> f64 {
    since.min(if animating { 0.1 } else { refresh })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_step_after_a_rest_is_one_refresh() {
        assert_eq!(step(5.0, false, 1.0 / 144.0), 1.0 / 144.0);
        assert_eq!(step(5.0, false, 1.0 / 60.0), 1.0 / 60.0);
        assert_eq!(step(0.002, false, 1.0 / 60.0), 0.002);
        assert_eq!(step(0.03, true, 1.0 / 144.0), 0.03);
        assert_eq!(step(5.0, true, 1.0 / 144.0), 0.1);
    }
}
