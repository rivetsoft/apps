//! Softcore on displays of its own: started from a TTY (or a login manager), it takes the
//! seat, the GPU and the input devices itself. One GPU draws and shows everything.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use smithay::backend::allocator::Fourcc;
use smithay::backend::allocator::gbm::{GbmAllocator, GbmBufferFlags, GbmDevice};
use smithay::backend::drm::compositor::{FrameFlags, PrimaryPlaneElement};
use smithay::backend::drm::exporter::gbm::GbmFramebufferExporter;
use smithay::backend::drm::output::{DrmOutput, DrmOutputManager, DrmOutputRenderElements};
use smithay::backend::drm::{DrmDevice, DrmDeviceFd, DrmEvent, DrmEventMetadata, DrmEventTime, DrmNode, NodeType, VrrSupport};
use smithay::backend::egl::{EGLContext, EGLDisplay};
use smithay::backend::input::{InputEvent, Switch, SwitchState, SwitchToggleEvent};
use smithay::backend::libinput::{LibinputInputBackend, LibinputSessionInterface};
use smithay::backend::renderer::gles::GlesRenderer;
use smithay::backend::renderer::{ImportDma, PresentationMode};
use smithay::backend::session::libseat::LibSeatSession;
use smithay::backend::session::{Event as SessionEvent, Session};
use smithay::backend::udev::{UdevBackend, UdevEvent, primary_gpu};
use smithay::desktop::utils::OutputPresentationFeedback;
use smithay::output::{Mode, Output, PhysicalProperties};
use smithay::reexports::calloop::EventLoop;
use smithay::reexports::drm::control::{ModeTypeFlags, connector, crtc};
use smithay::reexports::input::Libinput;
use smithay::reexports::rustix::fs::OFlags;
use smithay::reexports::wayland_protocols::wp::presentation_time::server::wp_presentation_feedback;
use smithay::utils::DeviceFd;
use smithay::wayland::presentation::Refresh;
use smithay_drm_extras::display_info;
use smithay_drm_extras::drm_scanner::{DrmScanEvent, DrmScanner};

use crate::backend::Backend;
use crate::render::{self, Elem};
use crate::state::State;

type Manager = DrmOutputManager<GbmAllocator<DrmDeviceFd>, GbmFramebufferExporter<DrmDeviceFd>, Option<OutputPresentationFeedback>, DrmDeviceFd>;
type Surface = DrmOutput<GbmAllocator<DrmDeviceFd>, GbmFramebufferExporter<DrmDeviceFd>, Option<OutputPresentationFeedback>, DrmDeviceFd>;

struct Screen {
    output: Output,
    global: smithay::reexports::wayland_server::backend::GlobalId,
    surface: Surface,
    /// Whether the display can follow what is drawn (VRR).
    vrr: VrrSupport,
    /// What windows on it are told about buffers.
    feedback: Option<crate::present::Feedback>,
    /// Whether the log said that `vrr=fullscreen` stays off here, the display needing to be set
    /// again to switch it.
    vrr_told: bool,
    /// Frames shown torn, since Softcore started: a frame asked to tear may still wait for the
    /// refresh, when the display can't flip it at once.
    torn: u64,
    timing: Timing,
    /// Its connector, for its HDR properties.
    connector: connector::Handle,
    /// What it shows in color: SDR or HDR, and how windows' colors are turned into that.
    color: crate::color::render::OutputColor,
    /// What its connector and CRTC can do with color.
    caps: crate::color::display::Caps,
    /// The color steps set on it.
    applied: crate::color::display::Applied,
    status: crate::color::display::Status,
    profile: Option<crate::color::icc::Profile>,
    /// The gamma ramp a program set on it (wlr-gamma-control: night light).
    gamma: Option<crate::color::kms::Ramp>,
    /// Its color tables changed while another TTY had the display: set them on return.
    stale: bool,
    /// Frames queued for it, since Softcore started.
    frames: u64,
}

/// When to draw a display's next frame. Drawn as late before the display refreshes as it
/// safely can, a frame takes in what windows sent until then, so a game's frame reaches the
/// screen a refresh sooner than if Softcore drew right after the last refresh.
#[derive(Default)]
struct Pace {
    /// When the display last refreshed with a frame of Softcore's.
    vblank: Option<Instant>,
    refresh: Duration,
    /// How long the last frames took to put together, the longest of them.
    cost: Duration,
    costs: [Duration; 16],
    at: usize,
    /// Kept spare on top of `cost`, grown when a frame was late and shrunk while none is.
    margin: Duration,
    /// When the frame queued last should reach the screen, when it was drawn late.
    expected: Option<Instant>,
    /// When the display last had its turn, whether or not the frame had anything new.
    passed: Option<Instant>,
    /// Frames that missed their refresh, since Softcore started.
    pub missed: u64,
}

/// What the displays free to take a frame are waiting for (`backend::wait_for`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Free {
    /// One of them draws as soon as something changes.
    pub idle: bool,
    /// One that draws late has reached its time, and hasn't had its turn.
    pub due: bool,
    /// The soonest time of those that draw late and haven't reached it.
    pub late: Option<Instant>,
}

impl Pace {
    const MARGIN: Duration = Duration::from_micros(1500);
    const MARGIN_DRAWN: Duration = Duration::from_millis(4);

    fn new(refresh_mhz: i32) -> Pace {
        let refresh = Duration::from_secs_f64(1000.0 / refresh_mhz.max(1) as f64);
        Pace { refresh, margin: Self::MARGIN, ..Default::default() }
    }

    fn drawn(&mut self, took: Duration) {
        self.costs[self.at] = took;
        self.at = (self.at + 1) % self.costs.len();
        self.cost = self.costs.iter().copied().max().unwrap_or_default();
    }

    /// The display refreshed at `at`.
    fn shown(&mut self, at: Instant) {
        if let Some(expected) = self.expected.take() {
            if at > expected + self.refresh / 2 {
                self.missed += 1;
                self.margin = (self.margin + Duration::from_millis(1)).min(self.refresh / 2);
            } else {
                self.margin = self.margin.saturating_sub(Duration::from_micros(50)).max(Self::MARGIN);
            }
        }
        self.vblank = Some(at);
    }

    /// When the frame for the next refresh is drawn from: shortly before that refresh.
    fn from(&self, now: Instant, least: Duration) -> Option<Instant> {
        let last = self.vblank?;
        let since = now.checked_duration_since(last)?;
        // After a pause the display's own timing is too far back to go by.
        if since > Duration::from_secs(1) || self.refresh.is_zero() {
            return None;
        }
        let next = last + self.refresh * (since.as_nanos() / self.refresh.as_nanos()) as u32 + self.refresh;
        let budget = (self.cost + self.margin.max(least)).min(self.refresh.saturating_sub(Duration::from_millis(1)));
        next.checked_sub(budget)
    }

    /// When the next frame should be drawn: shortly before the next refresh, else now.
    fn deadline(&self, now: Instant, least: Duration) -> Option<Instant> {
        self.from(now, least).filter(|at| *at > now)
    }

    /// Whether the time to draw the next refresh's frame has come, and the display hasn't
    /// had its turn for that refresh yet.
    fn due(&self, now: Instant, least: Duration) -> bool {
        self.from(now, least).is_some_and(|at| at <= now && self.passed.is_none_or(|p| p < at))
    }

    /// When a frame drawn after `now` reaches the screen at the soonest: the next refresh, or
    /// the one after it while a frame waits for that one (`queued`).
    fn lands(&self, now: Instant, queued: bool) -> Option<Instant> {
        let since = now.checked_duration_since(self.vblank?)?;
        if since > Duration::from_secs(1) || self.refresh.is_zero() {
            return None;
        }
        let next = self.next_refresh(now)?;
        Some(if queued { next + self.refresh } else { next })
    }

    fn next_refresh(&self, now: Instant) -> Option<Instant> {
        let last = self.vblank?;
        let since = now.checked_duration_since(last)?;
        Some(last + self.refresh * (since.as_nanos() / self.refresh.as_nanos()) as u32 + self.refresh)
    }
}

/// Where a display is in its frames, apart from the display itself: what the frame loop
/// decides from, so the decisions can be played over displays that aren't there (the tests'
/// harness in `frame_harness`).
#[derive(Default)]
struct Timing {
    /// A frame is on its way to the display; the next waits for it to be shown.
    pending: bool,
    /// Turned off (DPMS) by wlr-output-power-management or `power-off-monitors`.
    off: bool,
    /// Whether the last frame was a window's own buffer, shown with nothing drawn.
    direct: bool,
    /// Whether a window has the whole display.
    fullscreen: bool,
    /// Whether its frames are shown at once, torn: the window with the whole display asked to
    /// (tearing-control), and the display's line allows it.
    tearing: bool,
    pace: Pace,
    /// When its windows were last told their frame is done.
    told: Option<Instant>,
    /// It was asked for in a pass, and skipped its turn: the next pass visits it.
    skipped: bool,
    /// When the frame on its way was queued.
    queued_at: Option<Instant>,
    /// Frames in a row that couldn't be queued.
    failed: u32,
}

/// The displays a pass visits: every one, or those named; and those that skipped their turn.
pub struct Visit {
    pub all: bool,
    pub named: Vec<String>,
}

/// What a display does in a pass over the displays.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Turn {
    /// Nothing asked for it.
    Unasked,
    /// Its frame before is still on its way: its turn comes when that is shown.
    Pending,
    /// It draws late, and its time hasn't come: closer to its refresh.
    NotYet,
    Draw,
}

impl Timing {
    /// How many frames in a row that couldn't be queued are asked for again.
    const RETRIES: u32 = 3;
    /// How long a display may go without saying its frame was shown.
    const STUCK: Duration = Duration::from_secs(1);

    fn new(refresh_mhz: i32) -> Timing {
        Timing { pace: Pace::new(refresh_mhz), ..Default::default() }
    }

    /// Whether this display's frames are drawn late: while a window has the whole of it at a
    /// fixed refresh rate, when there is little to put together. With the refresh rate following
    /// the game, the display waits for the frame instead, so it is drawn as soon as it comes.
    fn late(&self, vrr: bool) -> bool {
        self.fullscreen && !vrr && !self.tearing
    }

    /// When its next frame should be drawn, if that's later than `now`.
    fn deadline(&self, now: Instant, vrr: bool) -> Option<Instant> {
        if !self.late(vrr) {
            return None;
        }
        self.pace.deadline(now, self.spare())
    }

    /// Whether it draws late, and the time for its next frame has come without it having
    /// had its turn.
    fn due(&self, now: Instant, vrr: bool) -> bool {
        self.late(vrr) && self.pace.due(now, self.spare())
    }

    /// Drawn by the GPU, the frame needs time after Softcore has asked for it, which
    /// isn't measured: more is kept spare than for a window's own buffer.
    fn spare(&self) -> Duration {
        if self.direct { Pace::MARGIN } else { Pace::MARGIN_DRAWN }
    }

    /// Its part in a pass at `now`, `asked` for or not. A display that draws has had its
    /// turn; one asked for that can't take it yet keeps it for a later pass.
    fn turn(&mut self, now: Instant, vrr: bool, asked: bool) -> Turn {
        if !asked && !self.skipped {
            return Turn::Unasked;
        }
        self.skipped = true;
        if self.pending {
            return Turn::Pending;
        }
        if self.deadline(now, vrr).is_some() {
            return Turn::NotYet;
        }
        self.skipped = false;
        self.pace.passed = Some(now);
        Turn::Draw
    }

    /// A frame that took `took` to put together was queued at `now`.
    fn queued(&mut self, took: Duration, vrr: bool, now: Instant) {
        self.pending = true;
        self.queued_at = Some(now);
        self.failed = 0;
        self.pace.drawn(took);
        self.pace.expected = if self.late(vrr) { self.pace.next_refresh(now) } else { None };
    }

    /// Whether its windows are told their frame is done after a pass at `now`: always after a
    /// frame was queued, and after one with nothing new once a refresh, so a program that
    /// commits nothing new for each frame callback doesn't keep the loop drawing for it. Else
    /// the time they are due.
    fn tell(&mut self, now: Instant, queued: bool) -> Option<Instant> {
        // A pass a little before the refresh is up counts: passes a refresh apart each start
        // a little early or late, and holding one would wait a second refresh.
        if !queued && let Some(at) = self.told.map(|t| t + self.pace.refresh).filter(|at| now + self.pace.refresh / 8 < *at) {
            return Some(at);
        }
        self.told = Some(now);
        None
    }

    /// The display refreshed with its frame at `at`, or showed it at once, torn. Says whether
    /// it takes its next frame as soon as something changes, and not late before it refreshes.
    fn shown(&mut self, at: Instant, torn: bool, vrr: bool) -> bool {
        self.pending = false;
        self.queued_at = None;
        // A torn frame is shown as soon as it's flipped, not at a refresh: no guide to the next.
        if !torn {
            self.pace.shown(at);
        }
        !self.late(vrr)
    }
}

impl Timing {
    /// A frame couldn't be queued. Says whether the next is asked for: a few times in a row,
    /// then it is left to the next change.
    fn refused(&mut self) -> bool {
        self.failed = self.failed.saturating_add(1);
        self.failed <= Self::RETRIES
    }

    /// Whether it has waited too long at `now` for word that its frame was shown.
    fn stuck(&self, now: Instant) -> bool {
        self.pending && self.queued_at.is_some_and(|at| now.saturating_duration_since(at) > Self::STUCK)
    }
}

impl Free {
    /// Count a display in, if it is free to take a frame. A display that is off draws nothing,
    /// and waits for nothing.
    fn add(&mut self, t: &Timing, now: Instant, vrr: bool) {
        if t.pending || t.off {
            return;
        }
        match t.deadline(now, vrr) {
            Some(at) => self.late = Some(self.late.map_or(at, |x| x.min(at))),
            None if t.due(now, vrr) => self.due = true,
            None => self.idle = true,
        }
    }
}

/// Whether every display waits for the frame it has to be shown (its vblank draws the next).
fn all_pending<'a>(timings: impl IntoIterator<Item = &'a Timing>) -> bool {
    let mut any = false;
    for t in timings {
        if !t.pending {
            return false;
        }
        any = true;
    }
    any
}

pub struct Udev {
    session: LibSeatSession,
    pub renderer: GlesRenderer,
    manager: Manager,
    scanner: DrmScanner,
    screens: HashMap<crtc::Handle, Screen>,
    /// Every display plugged in, in use or not, to set again when the settings change.
    known: Vec<(connector::Info, crtc::Handle)>,
    active: bool,
    /// Softcore's own TTY switch took the color tables off, so they're no longer on the display.
    took_off: bool,
    /// The GPU programs draw on, which their buffers come from.
    main: Option<libc::dev_t>,
}

/// Run something with the display backend taken out of the state, so both can be changed.
fn with_udev(state: &mut State, f: impl FnOnce(&mut Udev, &mut State)) {
    if let Some(mut backend) = state.backend.take() {
        if let Backend::Udev(u) = &mut backend {
            f(u, state);
        }
        state.backend = Some(backend);
    }
}

/// Every so often: a display that has waited too long for word of its frame draws again.
pub fn unstick(state: &mut State) {
    let mut any = false;
    with_udev(state, |u, _| any = u.unstick());
    if any {
        state.queue_redraw();
    }
}

pub fn init(event_loop: &EventLoop<'static, State>, state: &mut State) -> Result<(), String> {
    let (mut session, notifier) = LibSeatSession::new().map_err(|e| format!("couldn't take the seat ({e}). Softcore needs a TTY of its own, with seatd or logind running."))?;
    let seat = session.seat();

    let gpu = primary_gpu(&seat).ok().flatten().ok_or("no GPU with a display was found")?;
    let node = DrmNode::from_path(&gpu).map_err(|e| format!("couldn't use {}: {e}", gpu.display()))?;
    let fd = session.open(&gpu, OFlags::RDWR | OFlags::CLOEXEC | OFlags::NOCTTY | OFlags::NONBLOCK).map_err(|e| format!("couldn't open {}: {e}", gpu.display()))?;
    let fd = DrmDeviceFd::new(DeviceFd::from(fd));
    // Before smithay notes the state to put back on quitting, so that isn't a stale profile.
    let cleared = crate::color::display::clear_left_over(&fd);
    if cleared > 0 {
        tracing::info!("took off color tables an earlier program left on {cleared} display(s)");
    }
    let (drm, drm_events) = DrmDevice::new(fd.clone(), true).map_err(|e| format!("couldn't use {}: {e}", gpu.display()))?;
    let syncobj_fd = fd.clone();
    let gbm = GbmDevice::new(fd).map_err(|e| format!("couldn't use {}: {e}", gpu.display()))?;
    let egl = unsafe { EGLDisplay::new(gbm.clone()) }.map_err(|e| format!("couldn't draw with {}: {e}", gpu.display()))?;
    let ctx = EGLContext::new(&egl).map_err(|e| format!("couldn't draw with {}: {e}", gpu.display()))?;
    let mut renderer = unsafe { GlesRenderer::new(ctx) }.map_err(|e| format!("couldn't draw with {}: {e}", gpu.display()))?;

    let allocator = GbmAllocator::new(gbm.clone(), GbmBufferFlags::RENDERING | GbmBufferFlags::SCANOUT);
    let render_node = node.node_with_type(NodeType::Render).and_then(Result::ok);
    let exporter = GbmFramebufferExporter::new(gbm.clone(), render_node.into());
    let render_formats = renderer.egl_context().dmabuf_render_formats().clone();
    let manager: Manager = DrmOutputManager::new(drm, allocator, exporter, Some(gbm), [Fourcc::Abgr8888, Fourcc::Argb8888], render_formats);

    crate::backend::renderer_ready(state, &mut renderer);
    // Explicit sync, which NVIDIA's driver needs and Mesa's Vulkan uses where it can: a buffer
    // comes with a point on a timeline that says when it is drawn, and Softcore says on
    // another when it is done with it.
    if smithay::wayland::drm_syncobj::supports_syncobj_eventfd(&syncobj_fd) {
        state.syncobj_state = Some(smithay::wayland::drm_syncobj::DrmSyncobjState::new::<State>(&state.dh, syncobj_fd));
        tracing::info!("explicit sync (linux-drm-syncobj) is on");
    } else {
        tracing::info!("the GPU can't wait on sync timelines: no explicit sync, buffers are synced implicitly");
    }
    let main = render_node.map(|n| n.dev_id()).or(Some(node.dev_id()));
    // VR headsets, leased to the programs that drive them.
    state.lease = crate::lease::Lease::new(&state.dh, &node);
    state.backend = Some(Backend::Udev(Box::new(Udev { session: session.clone(), renderer, manager, scanner: DrmScanner::new(), screens: HashMap::new(), known: Vec::new(), active: true, took_off: false, main })));

    let handle = event_loop.handle();
    handle
        .insert_source(drm_events, |event, metadata, state| match event {
            DrmEvent::VBlank(crtc) => {
                let mut at_once = false;
                with_udev(state, |u, _| at_once = u.shown(crtc, metadata.take()));
                // On to the next frame when there is one to draw: slides run at the display's
                // own rate, and a game's frames are taken in as late as is safe.
                crate::backend::frame_shown(state, at_once);
            }
            DrmEvent::Error(e) => tracing::warn!("the display: {e}"),
        })
        .map_err(|e| format!("couldn't watch the display: {e}"))?;

    // Keyboards, mice and touchpads.
    let mut libinput = Libinput::new_with_udev::<LibinputSessionInterface<LibSeatSession>>(session.clone().into());
    libinput.udev_assign_seat(&seat).map_err(|_| "couldn't find the input devices".to_string())?;
    handle
        .insert_source(LibinputInputBackend::new(libinput.clone()), |mut event, _, state| {
            if let InputEvent::SwitchToggle { event: toggle } = &event
                && SwitchToggleEvent::switch(toggle) == Some(Switch::Lid)
            {
                state.set_lid(SwitchToggleEvent::state(toggle) == SwitchState::On);
            }
            if let InputEvent::DeviceAdded { device } = &mut event {
                crate::pointers::apply(device, &state.config);
                state.input_devices.push(device.clone());
                state.show_leds();
            }
            if let InputEvent::DeviceRemoved { device } = &event {
                state.input_devices.retain(|d| d != device);
            }
            // A tablet's pad (pads.rs): libinput's own events, and the tablet it goes with.
            match &event {
                InputEvent::Special(pad) => {
                    let device = smithay::reexports::input::event::EventTrait::device(pad);
                    let desc = crate::pads::describe(&device);
                    let handle = state.pads.iter().find(|p| p.handle.descriptor() == desc).map(|p| p.handle.clone());
                    if let (Some(handle), Some((input, mode))) = (handle, crate::pads::from_libinput(pad)) {
                        let time = smithay::backend::input::InputTime::from_micros(smithay::reexports::input::event::tablet_pad::TabletPadEventTrait::time_usec(pad));
                        state.pad_input(&handle, input, Some(mode), time);
                    }
                    return;
                }
                InputEvent::DeviceAdded { device } if device.has_capability(smithay::reexports::input::DeviceCapability::TabletPad) => {
                    state.pad_added(crate::pads::describe(device), crate::pads::group_of(device));
                }
                InputEvent::DeviceRemoved { device } if device.has_capability(smithay::reexports::input::DeviceCapability::TabletPad) => {
                    state.pad_removed(&crate::pads::describe(device));
                }
                _ => {}
            }
            let tablet = match &event {
                InputEvent::DeviceAdded { device } if device.has_capability(smithay::reexports::input::DeviceCapability::TabletTool) => Some((smithay::input::tablet::TabletDescriptor::from(device), crate::pads::group_of(device))),
                _ => None,
            };
            state.process_input(event, None);
            if let Some((tablet, group)) = tablet {
                state.tablet_added(&tablet, group);
            }
        })
        .map_err(|e| format!("couldn't watch the input devices: {e}"))?;

    // Another TTY takes the screen, and gives it back.
    handle
        .insert_source(notifier, move |event, _, state| match event {
            SessionEvent::PauseSession => {
                libinput.suspend();
                with_udev(state, |u, _| {
                    // Switched by another program (chvt, a key logind handles): DRM master is
                    // usually gone by now. Softcore's own switch took them off already.
                    if let Err(e) = u.take_off_color()
                        && !u.took_off
                    {
                        tracing::debug!("the color tables stay on the display for the next TTY: {e}");
                    }
                    u.active = false;
                    u.manager.pause();
                });
                if let Some(l) = &mut state.lease {
                    l.suspend();
                }
            }
            SessionEvent::ActivateSession => {
                let _ = libinput.resume();
                with_udev(state, |u, state| {
                    u.active = true;
                    u.took_off = false;
                    if let Err(e) = u.manager.lock().activate(false) {
                        tracing::warn!("couldn't take the display back: {e}");
                    }
                    let dev = u.manager.device();
                    for (crtc, s) in u.screens.iter_mut() {
                        s.timing.pending = false;
                        // Turned off again on the next frame, if it still should be.
                        s.timing.off = false;
                        if std::mem::take(&mut s.stale) {
                            // A ramp set or taken off while another TTY had the display:
                            // smithay's full commit on return sets what is pending.
                            let _ = Udev::put_tables(dev, *crtc, s);
                            s.surface.reset_buffers();
                        }
                        // The gamma ramp is the hardware's, and another program may have changed it.
                        crate::color::display::restore_legacy(dev, *crtc, &s.caps, &s.applied, s.profile.as_ref(), s.gamma.as_ref());
                    }
                    // A display plugged in while another TTY had the screen couldn't be set
                    // up then, with the GPU not Softcore's to set: it is now.
                    u.reconfigure(state);
                });
                if let Some(l) = &mut state.lease {
                    l.resume();
                }
                state.queue_redraw();
            }
        })
        .map_err(|e| format!("couldn't watch the session: {e}"))?;

    // Displays plugged in and pulled out.
    let udev = UdevBackend::new(&seat).map_err(|e| format!("couldn't watch for displays: {e}"))?;
    handle
        .insert_source(udev, move |event, _, state| {
            if let UdevEvent::Changed { device_id } = event
                && device_id == node.dev_id()
            {
                with_udev(state, |u, state| u.scan(state));
            }
        })
        .map_err(|e| format!("couldn't watch for displays: {e}"))?;

    with_udev(state, |u, state| u.scan(state));
    if state.outputs.is_empty() {
        return Err("no display is connected".into());
    }
    crate::backend::start_frames(event_loop)
}

impl Udev {
    /// A display showed the frame it was given: answer the presentation feedback, and note
    /// when it happened for the next frame's timing. Says whether the display takes its next
    /// frame as soon as something changes, and not late before it refreshes.
    fn shown(&mut self, crtc: crtc::Handle, metadata: Option<DrmEventMetadata>) -> bool {
        let Some(s) = self.screens.get_mut(&crtc) else { return false };
        let now = Instant::now();
        let (at, when) = match metadata.as_ref().map(|m| m.time) {
            Some(DrmEventTime::Monotonic(t)) if !t.is_zero() => {
                let late = monotonic_now().saturating_sub(t);
                (now.checked_sub(late).unwrap_or(now), Some(t))
            }
            _ => (now, None),
        };
        let torn = s.surface.with_pending_frame(|f| f.is_some_and(|f| f.presentation_mode == PresentationMode::Async));
        let vrr = s.surface.with_compositor(|c| c.vrr_enabled());
        let at_once = s.timing.shown(at, torn, vrr);
        s.torn += u64::from(torn);
        let feedback = s.surface.frame_submitted().ok().flatten().flatten();
        if let Some(mut feedback) = feedback {
            let refresh = if vrr { Refresh::variable(s.timing.pace.refresh) } else { Refresh::fixed(s.timing.pace.refresh) };
            let seq = metadata.as_ref().map_or(0, |m| m.sequence as u64);
            let vsync = if torn { wp_presentation_feedback::Kind::empty() } else { wp_presentation_feedback::Kind::Vsync };
            let (time, flags) = match when {
                Some(t) => (t, vsync | wp_presentation_feedback::Kind::HwClock | wp_presentation_feedback::Kind::HwCompletion),
                None => (monotonic_now(), vsync),
            };
            feedback.presented::<_, smithay::utils::Monotonic>(time, refresh, seq, flags);
        }
        at_once
    }

    /// What the displays that have shown their last frame wait for: each draws as soon as
    /// something changes, or a little before it refreshes while a window has the whole of it
    /// (see `Pace`). One display's turn never stands in for another's: a display with nothing
    /// new beside one that draws late leaves that one its time. A display that draws late and
    /// has had its turn for the coming refresh, with nothing new to show, counts with those
    /// that draw as soon as something changes.
    pub fn free(&self, now: Instant) -> Free {
        let mut free = Free::default();
        for s in self.screens.values() {
            free.add(&s.timing, now, s.surface.with_compositor(|c| c.vrr_enabled()));
        }
        free
    }

    /// Whether the display shows something that follows what is drawn, whether it is on, and
    /// whether switching it sets the display again.
    pub fn vrr(&self, name: &str) -> Option<(bool, bool, bool)> {
        let s = self.screens.values().find(|s| s.output.name() == name)?;
        Some((s.vrr != VrrSupport::NotSupported, s.surface.with_compositor(|c| c.vrr_enabled()), s.vrr == VrrSupport::RequiresModeset))
    }

    /// What windows on the display are told about buffers: the usual, and with the whole display.
    pub fn feedback(&self, name: &str) -> Option<&crate::present::Feedback> {
        self.screens.values().find(|s| s.output.name() == name)?.feedback.as_ref()
    }

    /// Whether the display shows a window's own buffer, whether its frames are drawn late, how
    /// many of those missed their refresh, whether its frames are asked to tear and how many were.
    pub fn scanout(&self, name: &str) -> Option<(bool, bool, u64, bool, u64)> {
        let s = self.screens.values().find(|s| s.output.name() == name)?;
        Some((s.timing.direct, s.timing.late(s.surface.with_compositor(|c| c.vrr_enabled())), s.timing.pace.missed, s.timing.tearing, s.torn))
    }

    /// Whether a display skipped its turn and waits for another pass.
    pub fn skipped(&self) -> bool {
        self.active && self.screens.values().any(|s| s.timing.skipped && !s.timing.off)
    }

    /// Whether the next frame waits: for the TTY to be Softcore's again, or for every
    /// display to show the frame it has (its vblank draws the next).
    pub fn waiting(&self) -> bool {
        !self.active || all_pending(self.screens.values().map(|s| &s.timing))
    }

    /// Displays that never said their frame was shown: each would wait for that word for
    /// good, showing nothing new. The frame is let go and every pixel drawn again. Says
    /// whether there was one.
    fn unstick(&mut self) -> bool {
        if !self.active {
            return false;
        }
        let mut any = false;
        let now = Instant::now();
        for s in self.screens.values_mut().filter(|s| s.timing.stuck(now)) {
            tracing::warn!("{}: no word that its frame was shown: drawing it again", s.output.name());
            s.timing.pending = false;
            s.timing.queued_at = None;
            let _ = s.surface.frame_submitted();
            s.surface.reset_buffers();
            any = true;
        }
        any
    }

    /// Take this Softcore's color tables off every display, while it still has them: before it
    /// switches to another TTY, and on quitting. Fails when DRM master is already gone.
    pub fn take_off_color(&mut self) -> Result<(), String> {
        if !self.active {
            return Ok(());
        }
        for (crtc, s) in &self.screens {
            crate::color::display::take_off(self.manager.device(), *crtc, &s.caps, &s.applied)?;
        }
        Ok(())
    }

    /// Set the tables `take_off_color` took off again, while the displays are still Softcore's.
    pub fn put_back_color(&mut self) {
        if !self.active {
            return;
        }
        self.took_off = false;
        for (crtc, s) in &self.screens {
            crate::color::display::put_back(self.manager.device(), *crtc, &s.caps, &s.applied, s.profile.as_ref(), s.gamma.as_ref());
        }
    }

    /// Switch to another TTY, with the color tables taken off first: once logind starts the
    /// switch Softcore no longer holds DRM master and can't. Says whether it asked for the switch.
    pub fn change_vt(&mut self, vt: i32) -> bool {
        match self.take_off_color() {
            Ok(()) => self.took_off = true,
            Err(e) => tracing::warn!("couldn't take the color tables off the display: {e}"),
        }
        match self.session.change_vt(vt) {
            Ok(()) => true,
            Err(e) => {
                tracing::warn!("couldn't switch to TTY {vt}: {e}");
                self.put_back_color();
                false
            }
        }
    }

    /// See which displays are there now.
    fn scan(&mut self, state: &mut State) {
        let Ok(found) = self.scanner.scan_connectors(self.manager.device()) else { return };
        let mut changed = false;
        for event in found {
            match event {
                DrmScanEvent::Connected { connector, crtc: Some(crtc) } if crate::lease::non_desktop(self.manager.device(), connector.handle()) => {
                    if let Some(lease) = &mut state.lease {
                        let info = display_info::for_connector(self.manager.device(), connector.handle());
                        let what = [info.as_ref().and_then(|i| i.make()), info.as_ref().and_then(|i| i.model())].into_iter().flatten().collect::<Vec<_>>().join(" ");
                        lease.offer(connector.handle(), crtc, Self::name(&connector), if what.is_empty() { "VR headset".into() } else { what });
                    }
                }
                DrmScanEvent::Disconnected { connector, .. } if state.lease.as_ref().is_some_and(|l| l.has(connector.handle())) => {
                    if let Some(lease) = &mut state.lease {
                        lease.withdraw(connector.handle());
                    }
                }
                DrmScanEvent::Connected { connector, crtc: Some(crtc) } => {
                    self.known.retain(|(c, _)| c.handle() != connector.handle());
                    self.known.push((connector.clone(), crtc));
                    self.connected(state, connector, crtc);
                    changed = true;
                }
                DrmScanEvent::Disconnected { connector, crtc: Some(crtc) } => {
                    self.known.retain(|(c, _)| c.handle() != connector.handle());
                    let name = Self::name(&connector);
                    state.off_outputs.retain(|o| o.name != name);
                    self.gone(state, crtc);
                    changed = true;
                }
                DrmScanEvent::Connected { connector, crtc: None } => tracing::warn!("{} is plugged in, but the GPU has nothing left to drive it with: it stays dark", Self::name(&connector)),
                _ => {}
            }
        }
        // A display coming or going can turn the laptop's panel off or on, with the lid closed.
        if changed {
            self.reconfigure(state);
        }
    }

    /// The GPU's display device, for leasing parts of it.
    pub fn device(&self) -> &DrmDevice {
        self.manager.device()
    }

    fn connected_names(&self) -> Vec<String> {
        self.known.iter().map(|(c, _)| Self::name(c)).collect()
    }

    fn name(connector: &connector::Info) -> String {
        format!("{}-{}", connector.interface().as_str(), connector.interface_id())
    }

    /// The mode the settings ask of a display, else the display's own choice.
    fn pick(state: &State, connector: &connector::Info) -> Option<smithay::reexports::drm::control::Mode> {
        let name = Self::name(connector);
        let rule = state.config.outputs.iter().find(|r| r.name == name);
        let modes = connector.modes();
        let wanted = rule.and_then(|r| r.mode).and_then(|(w, h, hz)| {
            modes.iter().filter(|m| m.size() == (w as u16, h as u16)).min_by_key(|m| match hz {
                Some(hz) => (Mode::from(**m).refresh - hz).abs(),
                None => -Mode::from(**m).refresh,
            })
        });
        wanted.or(modes.iter().find(|m| m.mode_type().contains(ModeTypeFlags::PREFERRED))).or(modes.first()).copied()
    }

    /// A display stops being used: unplugged, or turned off in the settings.
    fn gone(&mut self, state: &mut State, crtc: crtc::Handle) {
        if let Some(mut s) = self.screens.remove(&crtc) {
            s.applied.drop_blobs(self.manager.device());
            state.retire_global(s.global);
            state.remove_output(&s.output);
        }
    }

    /// The settings or the lid changed: displays turned off or on, and resolutions. A display whose
    /// mode changes switches to it in place, keeping its panels, workspaces and windows; only
    /// when the GPU refuses that is it taken down and set up again.
    pub fn reconfigure(&mut self, state: &mut State) {
        for (connector, crtc) in self.known.clone() {
            let name = Self::name(&connector);
            let off = state.wants_off(&name, &self.connected_names());
            let current = self.screens.get(&crtc).and_then(|s| s.output.current_mode());
            let picked = Self::pick(state, &connector);
            let same = current.is_some() && current == picked.map(Mode::from);
            let on = current.is_some();
            match change(off, on, same) {
                Change::Off => {
                    if on {
                        self.gone(state, crtc);
                    }
                    if !state.off_outputs.iter().any(|o| o.name == name) {
                        // Noted as there and not in use.
                        self.connected(state, connector, crtc);
                    }
                }
                Change::On => self.connected(state, connector, crtc),
                Change::Mode => {
                    if !picked.is_some_and(|m| self.switch_mode(state, crtc, m)) {
                        self.gone(state, crtc);
                        self.connected(state, connector, crtc);
                    }
                }
                Change::Nothing => {}
            }
        }
        let crtcs: Vec<crtc::Handle> = self.screens.keys().copied().collect();
        for crtc in crtcs {
            self.apply_color(state, crtc);
        }
        state.queue_redraw();
    }

    /// Show a display in another mode, keeping its output and global, so programs, panels and
    /// workspaces on it stay where they are. False when the GPU refused the mode. The frame on
    /// its way is still shown in the old mode, so `pending` stays; the next frame sets the mode.
    fn switch_mode(&mut self, state: &mut State, crtc: crtc::Handle, drm_mode: smithay::reexports::drm::control::Mode) -> bool {
        let Some(s) = self.screens.get_mut(&crtc) else { return false };
        let name = s.output.name();
        if let Err(e) = s.surface.use_mode::<_, Elem>(drm_mode, &mut self.renderer, &DrmOutputRenderElements::default()) {
            tracing::warn!("{name}: couldn't switch modes in place, setting the display up again: {e}");
            return false;
        }
        let mode = Mode::from(drm_mode);
        s.output.change_current_state(Some(mode), None, None, None);
        // The old mode's refresh timing is no guide to the new one's.
        s.timing.pace = Pace { missed: s.timing.pace.missed, ..Pace::new(mode.refresh) };
        tracing::info!("{name}: {}x{}@{:.3}", mode.size.w, mode.size.h, mode.refresh as f64 / 1000.0);
        let output = s.output.clone();
        state.output_resized(&output);
        true
    }

    fn connected(&mut self, state: &mut State, connector: connector::Info, crtc: crtc::Handle) {
        let name = Self::name(&connector);
        let modes = connector.modes();
        let Some(drm_mode) = Self::pick(state, &connector) else { return };
        let mode = Mode::from(drm_mode);
        state.off_outputs.retain(|o| o.name != name);
        if state.wants_off(&name, &self.connected_names()) {
            // Not used, but still told about, so it can be turned on again.
            let info = display_info::for_connector(self.manager.device(), connector.handle());
            state.off_outputs.push(crate::state::OffOutput {
                name,
                make: info.as_ref().and_then(|i| i.make()).unwrap_or_else(|| "Unknown".into()),
                model: info.as_ref().and_then(|i| i.model()).unwrap_or_else(|| "Unknown".into()),
                modes: modes.iter().map(|m| (m.size().0 as i32, m.size().1 as i32, Mode::from(*m).refresh, *m == drm_mode)).collect(),
            });
            return;
        }

        let device = self.manager.device();
        let info = display_info::for_connector(device, connector.handle());
        let (w, h) = connector.size().unwrap_or((0, 0));
        let output = Output::new(
            name.clone(),
            PhysicalProperties {
                size: (w as i32, h as i32).into(),
                subpixel: connector.subpixel().into(),
                make: info.as_ref().and_then(|i| i.make()).unwrap_or_else(|| "Unknown".into()),
                model: info.as_ref().and_then(|i| i.model()).unwrap_or_else(|| "Unknown".into()),
                serial_number: info.as_ref().and_then(|i| i.serial()).unwrap_or_else(|| "Unknown".into()),
            },
        );
        for m in modes {
            output.add_mode(Mode::from(*m));
        }
        output.set_preferred(mode);
        output.change_current_state(Some(mode), None, None, None);
        let planes = device.planes(&crtc).ok();
        let surface = match self.manager.lock().initialize_output::<_, Elem>(crtc, drm_mode, &[connector.handle()], &output, planes, &mut self.renderer, &DrmOutputRenderElements::default()) {
            Ok(s) => s,
            Err(e) => {
                tracing::warn!("couldn't use the display {name}: {e}");
                return;
            }
        };
        let global = output.create_global::<State>(&state.dh);
        state.add_output(output.clone());
        let vrr = surface.with_compositor(|c| c.vrr_supported(connector.handle())).unwrap_or(VrrSupport::NotSupported);
        let feedback = self.main.and_then(|main| surface.with_compositor(|c| crate::present::Feedback::new(main, &self.renderer.dmabuf_formats(), c.surface())));
        tracing::info!(
            "{name}: {}x{}@{:.3}, variable refresh rate {}",
            mode.size.w,
            mode.size.h,
            mode.refresh as f64 / 1000.0,
            match vrr {
                VrrSupport::Supported => "supported",
                VrrSupport::RequiresModeset => "supported (switching it may make the screen flicker)",
                VrrSupport::NotSupported => "not supported",
            }
        );
        let caps = crate::color::display::probe(self.manager.device(), connector.handle(), crtc);
        let screen = Screen {
            output,
            global,
            surface,
            vrr,
            feedback,
            vrr_told: false,
            torn: 0,
            timing: Timing::new(mode.refresh),
            connector: connector.handle(),
            color: crate::color::render::OutputColor::sdr(),
            caps,
            applied: Default::default(),
            status: Default::default(),
            profile: None,
            gamma: None,
            stale: false,
            frames: 0,
        };
        self.screens.insert(crtc, screen);
        self.apply_color(state, crtc);
    }

    /// Set a display's HDR and color profile as the settings say, when they changed.
    fn apply_color(&mut self, state: &mut State, crtc: crtc::Handle) {
        use crate::color::display::{self, DEEP, Want};
        let Some(s) = self.screens.get_mut(&crtc) else { return };
        let name = s.output.name();
        let rule = state.config.outputs.iter().find(|r| r.name == name);
        let want = Want { hdr: rule.and_then(|r| r.hdr).unwrap_or(false), icc: rule.and_then(|r| r.icc.clone()).map(std::path::PathBuf::from), sdr_white: rule.and_then(|r| r.sdr_white).unwrap_or(state.config.sdr_white) };
        if s.applied.want.as_ref() == Some(&want) {
            return;
        }
        let dev = self.manager.device();
        let atomic = s.surface.with_compositor(|c| c.surface().has_property(smithay::backend::drm::PropertyOwner::Crtc, "MODE_ID"));
        s.status.hdr_supported = display::hdr_supported(&s.caps, atomic);
        s.status.hdr_why = None;
        let deep = s.surface.with_compositor(|c| DEEP.contains(&c.format()));
        let mut hdr = false;
        if want.hdr {
            match s.status.hdr_supported.clone() {
                Err(why) => s.status.hdr_why = Some(why),
                Ok(()) => match s.surface.with_compositor(|c| display::set_hdr(dev, c.surface(), s.connector, &s.caps, &mut s.applied, true, want.sdr_white)) {
                    Err(why) => s.status.hdr_why = Some(format!("the GPU's driver refused HDR: {why}")),
                    Ok(()) => {
                        let allocator = self.manager.allocator().clone();
                        let formats = self.renderer.egl_context().dmabuf_render_formats().clone();
                        let set = DEEP.iter().find(|code| {
                            let modifiers: Vec<_> = formats.iter().filter(|f| f.code == **code).map(|f| f.modifier).collect();
                            !modifiers.is_empty() && s.surface.with_compositor(|c| c.set_format(allocator.clone(), **code, modifiers)).is_ok()
                        });
                        if set.is_some() {
                            hdr = true;
                        } else {
                            s.status.hdr_why = Some("the GPU can't show 10-bit frames on this display".into());
                            let _ = s.surface.with_compositor(|c| display::set_hdr(dev, c.surface(), s.connector, &s.caps, &mut s.applied, false, want.sdr_white));
                        }
                    }
                },
            }
            if let Some(why) = &s.status.hdr_why {
                tracing::warn!("{name}: HDR is off: {why}");
            }
        }
        if !hdr {
            let _ = s.surface.with_compositor(|c| display::set_hdr(dev, c.surface(), s.connector, &s.caps, &mut s.applied, false, want.sdr_white));
            if deep {
                let allocator = self.manager.allocator().clone();
                let formats = self.renderer.egl_context().dmabuf_render_formats().clone();
                for code in [Fourcc::Abgr8888, Fourcc::Argb8888] {
                    let modifiers: Vec<_> = formats.iter().filter(|f| f.code == code).map(|f| f.modifier).collect();
                    if !modifiers.is_empty() && s.surface.with_compositor(|c| c.set_format(allocator.clone(), code, modifiers)).is_ok() {
                        break;
                    }
                }
            }
        }
        s.status.hdr = hdr;
        s.status.format = Some(s.surface.with_compositor(|c| c.format()));

        // The color profile: in the display hardware's tables, for SDR. HDR is BT.2100 and the
        // display maps it itself.
        s.status.icc = want.icc.as_ref().map(|p| p.display().to_string());
        s.status.icc_applied = None;
        s.status.icc_why = None;
        s.status.icc_name = None;
        s.profile = None;
        if let Some(path) = want.icc.as_ref().filter(|_| !hdr) {
            match display::read_profile(path) {
                Ok((profile, found)) => {
                    s.status.icc_name = Some(profile.description.clone()).filter(|d| !d.is_empty());
                    s.profile = Some(profile);
                    tracing::info!("{name}: color profile {}", found.display());
                }
                Err(why) => s.status.icc_why = Some(why),
            }
        } else if want.icc.is_some() {
            s.status.icc_why = Some("not used while the display shows HDR".into());
        }
        if hdr {
            // A night light's ramp is for SDR; the program was told it failed.
            s.gamma = None;
        }
        if let Err(why) = Self::put_tables(dev, crtc, s)
            && s.gamma.is_some()
        {
            tracing::warn!("{name}: the gamma ramp isn't applied: {why}");
        }
        if let Some(why) = &s.status.icc_why {
            tracing::warn!("{name}: the color profile isn't applied: {why}");
        }

        s.color = if hdr {
            let edid = s.caps.edid.clone().unwrap_or_default();
            let peak = edid.max_luminance.unwrap_or(1000.0);
            let black = edid.min_luminance.unwrap_or(0.005);
            s.status.range = Some((black, peak));
            crate::color::render::OutputColor::hdr(want.sdr_white, edid.primaries, (black, peak), edid.max_fall)
        } else {
            s.status.range = None;
            crate::color::render::OutputColor::sdr()
        };
        tracing::info!("{name}: {}", if hdr { "HDR (BT.2100 PQ)" } else { "SDR" });
        crate::color::protocol::set_output_description(state, &s.output, s.color.description.clone());
        s.applied.want = Some(want);
        state.queue_redraw();
    }

    /// Put the display's profile and gamma ramp in its color tables, noting how much of the
    /// profile is in use.
    fn put_tables(dev: &DrmDevice, crtc: crtc::Handle, s: &mut Screen) -> Result<(), String> {
        use crate::color::kms::Correction;
        let profile = s.profile.as_ref();
        let result = s.surface.with_compositor(|c| crate::color::display::set_tables(dev, c.surface(), crtc, &s.caps, &mut s.applied, profile, s.gamma.as_ref()));
        match &result {
            Ok(Correction::None(why)) if profile.is_some() => {
                s.status.icc_applied = None;
                s.status.icc_why = Some(why.to_string());
            }
            Ok(c) => s.status.icc_applied = profile.map(|_| c.clone()),
            Err(why) if profile.is_some() => s.status.icc_why = Some(why.clone()),
            Err(_) => {}
        }
        result.map(|_| ())
    }

    /// How many entries a program's gamma ramp for this display has: None when it can't take
    /// one (no gamma table, or showing HDR).
    pub fn gamma_size(&self, name: &str) -> Option<usize> {
        let s = self.screens.values().find(|s| s.output.name() == name)?;
        if s.status.hdr {
            return None;
        }
        s.surface.with_compositor(|c| crate::color::display::gamma_size(c.surface(), &s.caps))
    }

    /// Set a program's gamma ramp on a display, laid under its color profile, or take it off.
    pub fn set_gamma(&mut self, name: &str, ramp: Option<crate::color::kms::Ramp>) -> Result<(), String> {
        let Some((crtc, s)) = self.screens.iter_mut().find(|(_, s)| s.output.name() == name) else { return Err(format!("no display {name}")) };
        if s.gamma.is_none() && ramp.is_none() {
            return Ok(());
        }
        s.gamma = ramp;
        if !self.active {
            // Set when the display comes back.
            s.stale = true;
            return Ok(());
        }
        let result = Self::put_tables(self.manager.device(), *crtc, s);
        if result.is_err() && s.gamma.is_some() {
            s.gamma = None;
            let _ = Self::put_tables(self.manager.device(), *crtc, s);
        }
        // The atomic tables are only pending until the next commit, and a frame with nothing
        // new on screen isn't committed: every pixel is drawn again so one is.
        s.surface.reset_buffers();
        result
    }

    pub fn frames(&self, name: &str) -> Option<u64> {
        self.screens.values().find(|s| s.output.name() == name).map(|s| s.frames)
    }

    /// What a display is doing with color, for `softcore msg outputs`.
    pub fn color(&self, name: &str) -> Option<serde_json::Value> {
        let s = self.screens.values().find(|s| s.output.name() == name)?;
        Some(s.status.json())
    }

    pub fn draw(&mut self, state: &mut State, visit: &Visit) {
        if !self.active {
            return;
        }
        let now = Instant::now();
        for screen in self.screens.values_mut() {
            if !state.display_on(&screen.output) {
                if !screen.timing.off {
                    // DPMS off: the CRTC off with nothing on its planes, until the next frame.
                    screen.timing.off = true;
                    screen.timing.pending = false;
                    match screen.surface.with_compositor(|c| c.clear()) {
                        Ok(()) => tracing::info!("{}: off", screen.output.name()),
                        Err(e) => tracing::warn!("couldn't turn {} off: {e}", screen.output.name()),
                    }
                }
                continue;
            }
            // A display turned on draws, asked for or not.
            let mut asked = visit.all || visit.named.iter().any(|n| *n == screen.output.name());
            if screen.timing.off {
                screen.timing.off = false;
                // Every pixel drawn again: the frame that turns it on has to show something.
                screen.surface.reset_buffers();
                tracing::info!("{}: on", screen.output.name());
                asked = true;
            }
            if screen.timing.turn(now, screen.surface.with_compositor(|c| c.vrr_enabled()), asked) != Turn::Draw {
                continue;
            }
            let fullscreen = state.fullscreen_window(&screen.output);
            screen.timing.fullscreen = fullscreen.is_some();
            screen.use_vrr(state, screen.timing.fullscreen);
            let tearing = fullscreen.is_some_and(|id| screen.tearing_allowed(state) && state.wins.get(&id).and_then(|w| w.window.toplevel()).is_some_and(|t| crate::tearing::wants_tearing(t.wl_surface())));
            if tearing != screen.timing.tearing {
                screen.timing.tearing = tearing;
                tracing::info!("{}: {}", screen.output.name(), if tearing { "the window with the whole display tears: its frames are shown at once" } else { "frames wait for the display's refresh" });
            }
            let fullscreen = screen.timing.fullscreen;
            let vrr = screen.surface.with_compositor(|c| c.vrr_enabled());
            // A window with the whole display may go to it as it is, in whatever format it drew
            // in. With the refresh rate following a game, the pointer moving alone doesn't
            // make the display refresh.
            let mut flags = FrameFlags::DEFAULT | FrameFlags::ALLOW_PRIMARY_PLANE_SCANOUT_ANY;
            if vrr && fullscreen {
                flags |= FrameFlags::SKIP_CURSOR_ONLY_UPDATES;
            }
            let started = Instant::now();
            let (elements, clear) = render::elements(state, &mut self.renderer, &screen.output, true, true);
            let whole = state.fullscreen_window(&screen.output).and_then(|id| state.wins.get(&id)).and_then(|w| w.window.toplevel()).map(|t| t.wl_surface().clone());
            let (elements, clear) = crate::color::render::prepare(state, &mut self.renderer, &mut screen.color, &screen.output, elements, clear, whole.as_ref());
            let mode = if tearing { PresentationMode::Async } else { PresentationMode::VSync };
            let (is_empty, states, direct) = match screen.surface.render_frame(&mut self.renderer, &elements, clear, flags, mode) {
                Ok(frame) => {
                    // A display that can't wait for the drawing itself (no fences: llvmpipe, and
                    // virtual GPUs such as QEMU's) would show the frame half drawn, and keep the
                    // half it missed until that part changes again.
                    if frame.needs_sync()
                        && let PrimaryPlaneElement::Swapchain(primary) = &frame.primary_element
                    {
                        let _ = primary.sync.wait();
                    }
                    let direct = matches!(frame.primary_element, PrimaryPlaneElement::Element(_));
                    (frame.is_empty, frame.states, direct)
                }
                Err(e) => {
                    tracing::warn!("couldn't draw a frame for {}: {e}", screen.output.name());
                    render::frame_done(state, &screen.output, screen.lands());
                    continue;
                }
            };
            crate::present::after_render(state, &screen.output, &states);
            if direct != screen.timing.direct {
                screen.timing.direct = direct;
                tracing::info!("{}: {}", screen.output.name(), if direct { "a window's own frames go to the screen as they are" } else { "frames are drawn again" });
            }
            let mut queued = false;
            if !is_empty {
                let feedback = crate::present::take_feedback(state, &screen.output, &states);
                match screen.surface.queue_frame(Some(feedback)) {
                    Ok(()) => {
                        queued = true;
                        screen.frames += 1;
                        screen.timing.queued(started.elapsed(), vrr, Instant::now());
                    }
                    Err(e) => {
                        tracing::warn!("couldn't show a frame on {}: {e}", screen.output.name());
                        // The frame is spent though it never reached the screen: what changed
                        // in it would stay as it was. Every pixel is drawn again with the next
                        // frame, which is asked for a few times and then left to the next change.
                        screen.surface.reset_buffers();
                        if screen.timing.refused() {
                            state.queue_redraw_on(Some(screen.output.name()));
                        }
                    }
                }
            }
            match screen.timing.tell(now, queued) {
                None => render::frame_done(state, &screen.output, screen.lands()),
                // Held: a frame once they are due, though nothing else asks for one.
                Some(at) => crate::pacing::arm(state, at),
            }
        }
        crate::capture::after_draw(state, &mut self.renderer);
    }
}

impl Screen {
    /// Whether the display's line lets a game tear on it.
    fn tearing_allowed(&self, state: &State) -> bool {
        let name = self.output.name();
        state.config.outputs.iter().find(|r| r.name == name).is_some_and(|r| r.tearing)
    }

    /// When what programs commit now reaches the screen at the soonest, on CLOCK_MONOTONIC.
    /// None where frames don't wait for a fixed refresh (variable refresh rate, tearing).
    fn lands(&self) -> Option<Duration> {
        if self.timing.tearing || self.surface.with_compositor(|c| c.vrr_enabled()) {
            return None;
        }
        let now = Instant::now();
        let at = self.timing.pace.lands(now, self.timing.pending)?;
        Some(monotonic_now() + at.saturating_duration_since(now))
    }

    /// Turn the variable refresh rate on or off as the settings say for what is on screen.
    fn use_vrr(&mut self, state: &State, fullscreen: bool) {
        if self.vrr == VrrSupport::NotSupported {
            return;
        }
        let name = self.output.name();
        let setting = state.config.outputs.iter().find(|r| r.name == name).and_then(|r| r.vrr);
        if setting == Some(softcore_settings::Vrr::Fullscreen) && self.vrr == VrrSupport::RequiresModeset && !std::mem::replace(&mut self.vrr_told, true) {
            tracing::info!("{name}: vrr=fullscreen leaves the variable refresh rate off here: switching it sets the display again, which blanks the screen. vrr=on keeps it on all the time.");
        }
        let wanted = vrr_wanted(setting, self.vrr, fullscreen);
        if self.surface.with_compositor(|c| c.vrr_enabled()) == wanted {
            return;
        }
        match self.surface.with_compositor(|c| c.use_vrr(wanted)) {
            Ok(()) => tracing::info!("{name}: variable refresh rate {}", if wanted { "on" } else { "off" }),
            Err(e) => {
                tracing::warn!("{name}: couldn't turn the variable refresh rate {}: {e}", if wanted { "on" } else { "off" });
                // Not asked again: the display says it can't.
                self.vrr = VrrSupport::NotSupported;
            }
        }
    }
}

/// What a plugged-in display needs when the settings or the lid change.
#[derive(Debug, PartialEq)]
enum Change {
    /// To be off: taken down if it was in use, and noted as there.
    Off,
    /// To be used, and not in use yet: set up.
    On,
    /// In use, and asked for another mode: switched to it.
    Mode,
    Nothing,
}

/// `off`: it is to be off; `on`: it is in use; `same`: it shows the mode its settings ask for.
fn change(off: bool, on: bool, same: bool) -> Change {
    match (off, on, same) {
        (true, ..) => Change::Off,
        (false, false, _) => Change::On,
        (false, true, false) => Change::Mode,
        (false, true, true) => Change::Nothing,
    }
}

/// Whether a display's variable refresh rate should be on now, from its `vrr` setting, what it
/// can do and whether a window has the whole of it. Where switching it needs the display set
/// again, which blanks the screen, only `vrr=on` turns it on: `vrr=fullscreen` would blank it
/// each time a window took or left the whole display.
fn vrr_wanted(setting: Option<softcore_settings::Vrr>, support: VrrSupport, fullscreen: bool) -> bool {
    use softcore_settings::Vrr;
    match (setting, support) {
        (_, VrrSupport::NotSupported) => false,
        (Some(Vrr::On), _) => true,
        (Some(Vrr::Fullscreen), VrrSupport::Supported) => fullscreen,
        _ => false,
    }
}

/// CLOCK_MONOTONIC now, the clock the display's timestamps are on.
fn monotonic_now() -> Duration {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    unsafe {
        libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut t);
    }
    Duration::new(t.tv_sec as u64, t.tv_nsec as u32)
}

#[cfg(test)]
mod frame_harness;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_mode_is_switched_to_in_place() {
        assert_eq!(change(false, true, false), Change::Mode);
        assert_eq!(change(false, true, true), Change::Nothing);
        // Turned on, or plugged in: set up as a new display.
        assert_eq!(change(false, false, false), Change::On);
        assert_eq!(change(false, false, true), Change::On);
        // Turned off, whatever its mode.
        assert_eq!(change(true, true, false), Change::Off);
        assert_eq!(change(true, true, true), Change::Off);
        assert_eq!(change(true, false, false), Change::Off);
    }

    #[test]
    fn vrr_fullscreen_stays_off_where_switching_sets_the_display_again() {
        use softcore_settings::Vrr;
        for fullscreen in [false, true] {
            assert!(!vrr_wanted(Some(Vrr::Fullscreen), VrrSupport::RequiresModeset, fullscreen));
            assert!(vrr_wanted(Some(Vrr::On), VrrSupport::RequiresModeset, fullscreen));
            assert!(vrr_wanted(Some(Vrr::On), VrrSupport::Supported, fullscreen));
            assert_eq!(vrr_wanted(Some(Vrr::Fullscreen), VrrSupport::Supported, fullscreen), fullscreen);
            for setting in [None, Some(Vrr::Off), Some(Vrr::On), Some(Vrr::Fullscreen)] {
                assert!(!vrr_wanted(setting, VrrSupport::NotSupported, fullscreen));
            }
            for support in [VrrSupport::Supported, VrrSupport::RequiresModeset] {
                assert!(!vrr_wanted(None, support, fullscreen));
                assert!(!vrr_wanted(Some(Vrr::Off), support, fullscreen));
            }
        }
    }

    #[test]
    fn a_frame_is_drawn_late_but_before_the_next_refresh() {
        let mut pace = Pace::new(60_000);
        let start = Instant::now();
        pace.shown(start);
        pace.drawn(Duration::from_millis(1));
        // Just after a refresh: wait until shortly before the next one.
        let at = pace.deadline(start + Duration::from_millis(1), Pace::MARGIN).unwrap();
        let next = start + pace.refresh;
        assert!(at < next && next - at >= Duration::from_millis(1) + Pace::MARGIN);
        // Already inside the budget: draw now.
        assert!(pace.deadline(next - Duration::from_millis(1), Pace::MARGIN).is_none());
        // Long after the last refresh, its timing is no guide.
        assert!(pace.deadline(start + Duration::from_secs(2), Pace::MARGIN).is_none());
    }

    /// The refresh a time is next to, counted from `base`.
    fn refresh_at(t: Duration, base: Duration, period: Duration) -> u128 {
        (t.saturating_sub(base).as_nanos() + period.as_nanos() / 2) / period.as_nanos()
    }

    /// Mesa's Vulkan in FIFO mode, as its swapchain times commits (wp_commit_timing): each
    /// for the refresh after the one it timed the frame before for, counted from the last
    /// presentation feedback with a quarter refresh to spare for jitter, half a millisecond
    /// early; moved on by whole refreshes when frames reach the screen later than timed. With
    /// the fifo barrier, one commit goes for each frame drawn. The display refreshes on time,
    /// Softcore draws a little after each refresh, and what it lets go after drawing goes in
    /// the next frame. Returns how many refreshes `frames` took, and how many were shown
    /// later than timed.
    fn mesa_fifo(frames: u32, lands: impl Fn(&Pace, Instant, Instant) -> Instant) -> (u128, u32) {
        let mut pace = Pace::new(60_000);
        let p = pace.refresh;
        let start = Instant::now();
        let base = Duration::from_secs(1);
        let mut seed = 0x2545_f491_u64;
        let mut rand = move |max: u64| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 33) % max
        };
        let phase_locked = |base: Duration, from: Duration| {
            if base >= from {
                return base + p;
            }
            let cycles = ((from - base + p / 4).as_nanos() / p.as_nanos()) as u32;
            base + p * (cycles + 1)
        };
        let (mut displayed, mut last_target) = (base, base);
        let (mut error, mut correcting) = (Duration::ZERO, Duration::ZERO);
        let submit = |displayed: Duration, error: Duration, correcting: &mut Duration, last: &mut Duration| {
            let late = error.saturating_sub(*correcting);
            let fix = p * (late.as_nanos() / p.as_nanos()) as u32;
            *correcting += fix;
            let target = phase_locked(displayed, *last + fix);
            *last = target;
            (target, fix)
        };
        let mut head = Some(submit(displayed, error, &mut correcting, &mut last_target));
        // Commits as (the time each was for, the refreshes it was moved on by).
        let mut latched: Vec<(Duration, Duration)> = Vec::new();
        let mut applied: Vec<(Duration, Duration)> = Vec::new();
        let (mut shown, mut late, mut first, mut last) = (0, 0, None, 0);
        for k in 1.. {
            let refresh = base + p * k;
            pace.shown(start + refresh + Duration::from_micros(rand(40)) - Duration::from_micros(20));
            // The frame drawn after the last refresh is on screen: its feedback goes out,
            // a little off as feedback times are.
            let at = refresh + Duration::from_micros(rand(200)) - Duration::from_micros(100);
            for (target, fix) in latched.drain(..) {
                displayed = displayed.max(at);
                error = at.saturating_sub(target);
                correcting = correcting.saturating_sub(fix);
                let n = refresh_at(refresh, base, p);
                // The first few were timed before any feedback: Mesa catches up on them.
                late += u32::from(shown >= 10 && n > refresh_at(target, base, p));
                first.get_or_insert(n);
                last = n;
                shown += 1;
            }
            if shown >= frames {
                break;
            }
            let now = start + refresh + Duration::from_micros(200 + rand(3800));
            latched = std::mem::take(&mut applied);
            let lands = lands(&pace, now, start).saturating_duration_since(start);
            if let Some((target, fix)) = head.filter(|(t, _)| *t - Duration::from_micros(500) <= lands) {
                applied.push((target, fix));
                head = Some(submit(displayed, error, &mut correcting, &mut last_target));
            }
        }
        (last - first.unwrap() + 1, late)
    }

    #[test]
    fn games_timing_their_commits_get_every_refresh() {
        // Let go by when the frame after the one just drawn reaches the screen: one frame a
        // refresh, each on the refresh it was timed for.
        let (took, late) = mesa_fifo(600, |pace, now, _| pace.lands(now, true).unwrap());
        assert_eq!((took, late), (600, 0));
        // Let go by a refresh from now, as before: Mesa's frames miss the cutoff, reach the
        // screen late and are moved on, and fall behind.
        let (took, late) = mesa_fifo(600, |pace, now, _| now + pace.refresh);
        // (736 refreshes for 600 frames, 49 a second, as on the Intel laptop in APPS-428.)
        assert!(took > 700 && late > 500, "{took} refreshes, {late} late");
    }

    #[test]
    fn the_next_frame_lands_a_refresh_later_while_one_waits() {
        let mut pace = Pace::new(60_000);
        let start = Instant::now();
        assert_eq!(pace.lands(start, true), None);
        pace.shown(start);
        let now = start + Duration::from_millis(2);
        assert_eq!(pace.lands(now, false), Some(start + pace.refresh));
        assert_eq!(pace.lands(now, true), Some(start + pace.refresh * 2));
        assert_eq!(pace.lands(start + Duration::from_secs(2), false), None);
    }

    #[test]
    fn a_late_display_has_one_turn_for_each_refresh() {
        let mut pace = Pace::new(60_000);
        let start = Instant::now();
        pace.shown(start);
        pace.drawn(Duration::from_millis(1));
        let next = start + pace.refresh;
        // Before its time: not yet.
        let early = start + Duration::from_millis(2);
        assert!(pace.deadline(early, Pace::MARGIN).is_some() && !pace.due(early, Pace::MARGIN));
        // Its time: due, until it has had its turn; then it is no longer what is waited for.
        let inside = next - Duration::from_millis(1);
        assert!(pace.due(inside, Pace::MARGIN));
        pace.passed = Some(inside);
        assert!(!pace.due(inside + Duration::from_micros(200), Pace::MARGIN));
        assert!(pace.deadline(inside + Duration::from_micros(200), Pace::MARGIN).is_none());
        // The refresh after: due again.
        assert!(pace.due(next + pace.refresh - Duration::from_millis(1), Pace::MARGIN));
        // Long after the last refresh, there is no time to be due at.
        assert!(!pace.due(start + Duration::from_secs(2), Pace::MARGIN));
    }

    #[test]
    fn a_late_frame_leaves_more_spare_after_it() {
        let mut pace = Pace::new(60_000);
        let start = Instant::now();
        pace.expected = Some(start);
        pace.shown(start + pace.refresh);
        assert_eq!((pace.missed, pace.margin), (1, Pace::MARGIN + Duration::from_millis(1)));
        pace.expected = Some(start + pace.refresh * 2);
        pace.shown(start + pace.refresh * 2);
        assert_eq!(pace.missed, 1);
        assert!(pace.margin < Pace::MARGIN + Duration::from_millis(1));
    }
}
