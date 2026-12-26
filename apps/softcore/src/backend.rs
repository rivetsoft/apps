//! Where Softcore's picture goes: a window on another desktop (to try it out), or nowhere at
//! all (`--headless`: a display in memory, for checks and screenshots that never wait for a
//! screen). Both draw with the same renderer and the same frame.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use smithay::backend::allocator::Fourcc;
use smithay::backend::allocator::format::FormatSet;
use smithay::backend::allocator::gbm::GbmDevice;
use smithay::backend::drm::DrmNode;
use smithay::backend::egl::{EGLContext, EGLDevice, EGLDisplay};
use smithay::backend::renderer::damage::OutputDamageTracker;
use smithay::backend::renderer::gles::{GlesRenderbuffer, GlesRenderer};
use smithay::backend::renderer::{Bind, ImportDma, Offscreen};
use smithay::backend::winit::{self, WinitEvent, WinitGraphicsBackend};
use smithay::output::{Mode, Output, PhysicalProperties, Subpixel};
use smithay::reexports::calloop::EventLoop;
use smithay::reexports::calloop::timer::{TimeoutAction, Timer};
use smithay::utils::Transform;
use smithay::wayland::dmabuf::{DmabufFeedback, DmabufFeedbackBuilder};

use crate::render;
use crate::state::State;

// One for the whole run, so the size of its biggest kind costs nothing.
#[allow(clippy::large_enum_variant)]
pub enum Backend {
    Winit(Winit),
    Headless(Headless),
    Udev(Box<crate::udev::Udev>),
}

impl Backend {
    pub fn renderer(&mut self) -> &mut GlesRenderer {
        match self {
            Backend::Winit(w) => w.backend.renderer(),
            Backend::Headless(h) => &mut h.renderer,
            Backend::Udev(u) => &mut u.renderer,
        }
    }

    /// Switch to another TTY (only a real session has any). Says whether it was asked for.
    pub fn change_vt(&mut self, vt: i32) -> bool {
        match self {
            Backend::Udev(u) => u.change_vt(vt),
            _ => false,
        }
    }

    /// How many entries a gamma ramp for this display has, when a program may set one
    /// (wlr-gamma-control). A display in memory keeps a ramp of 256 as a real one would, so
    /// night light programs can be tried, and shows it nowhere, as a real one's isn't in
    /// screenshots either. A window on another desktop has no gamma of its own.
    pub fn gamma_size(&self, name: &str) -> Option<usize> {
        match self {
            Backend::Udev(u) => u.gamma_size(name),
            Backend::Headless(h) => (h.screens.iter().any(|s| s.output.name() == name) && !headless_hdr()).then_some(256),
            _ => None,
        }
    }

    /// Frames sent to a display (drawn into it, in memory), since Softcore started.
    pub fn frames(&self, name: &str) -> Option<u64> {
        match self {
            Backend::Udev(u) => u.frames(name),
            Backend::Headless(h) => h.screens.iter().find(|s| s.output.name() == name).map(|s| s.frames),
            _ => None,
        }
    }

    /// Set a program's gamma ramp on a display, or take it off. The caller asks for a frame:
    /// the atomic tables reach the display with the next commit.
    pub fn set_gamma(&mut self, name: &str, ramp: Option<crate::color::kms::Ramp>) -> Result<(), String> {
        match self {
            Backend::Udev(u) => u.set_gamma(name, ramp),
            _ if ramp.is_none() || self.gamma_size(name).is_some() => Ok(()),
            _ => Err(format!("{name} has no gamma table")),
        }
    }

    /// Softcore is quitting: leave the displays without its color profile.
    pub fn leave(&mut self) {
        if let Backend::Udev(u) = self
            && let Err(e) = u.take_off_color()
        {
            tracing::warn!("couldn't take the color tables off the display: {e}");
        }
    }

    fn draw(&mut self, state: &mut State, visit: &crate::udev::Visit) {
        match self {
            Backend::Winit(w) => w.draw(state),
            Backend::Headless(h) => h.draw(state),
            Backend::Udev(u) => u.draw(state, visit),
        }
    }
}

pub struct Winit {
    backend: WinitGraphicsBackend<GlesRenderer>,
    /// Whether swapping has been told not to wait for the desktop outside.
    unthrottled: bool,
    /// The request for the outer desktop's key bindings, when Mod is Super here too.
    keys: Option<crate::host::Keys>,
    output: Output,
    tracker: OutputDamageTracker,
}

pub struct Headless {
    renderer: GlesRenderer,
    /// Each display in memory in use, side by side: the frame it is drawn into, and what changed on it.
    screens: Vec<HeadlessScreen>,
    /// Every display in memory plugged in, in use or not: its name, size, make, model and
    /// serial number. `softcore msg debug plug` and `unplug` change these, to try what
    /// plugging displays in and out does.
    plugged: Vec<(String, (i32, i32), [String; 3])>,
}

struct HeadlessScreen {
    output: Output,
    global: smithay::reexports::wayland_server::backend::GlobalId,
    target: GlesRenderbuffer,
    tracker: OutputDamageTracker,
    /// SDR, or HDR with `SOFTCORE_HEADLESS_HDR=1`: drawn as a display showing HDR would be,
    /// into a 10-bit frame.
    color: crate::color::render::OutputColor,
    /// Frames drawn into it, since Softcore started.
    frames: u64,
}

/// Whether displays in memory show HDR, to try HDR without an HDR display.
fn headless_hdr() -> bool {
    std::env::var_os("SOFTCORE_HEADLESS_HDR").is_some_and(|v| v == "1")
}

fn new_output(name: &str, model: &str) -> Output {
    new_output_from(name, "Softcore", model, "Unknown")
}

fn new_output_from(name: &str, make: &str, model: &str, serial: &str) -> Output {
    Output::new(name.to_string(), PhysicalProperties { size: (0, 0).into(), subpixel: Subpixel::Unknown, make: make.into(), model: model.into(), serial_number: serial.into() })
}

/// What both need once there is a renderer: the shaders, and buffers straight from the GPU.
pub fn renderer_ready(state: &mut State, renderer: &mut GlesRenderer) {
    state.software = in_software(renderer);
    if state.software {
        tracing::info!("drawing in software: only the parts of windows that change are drawn again");
    }
    state.shaders = render::Shaders::compile(renderer);
    state.color_programs = crate::color::render::Programs::compile(renderer);
    state.blur.programs = crate::blur::Programs::compile(renderer);
    // A screencopy frame can be a dmabuf where the renderer draws into one and can blit.
    state.screencopy.dmabuf = crate::screencopy::pick_dmabuf_format(renderer.egl_context().dmabuf_render_formats().iter().map(|f| f.code)).filter(|_| crate::capture::can_blit(renderer));
    if let Some(code) = state.screencopy.dmabuf {
        tracing::info!("screencopy frames are offered as dmabufs too ({code:?})");
    }
    let formats = renderer.dmabuf_formats();
    if formats.iter().next().is_none() {
        return;
    }
    let node = render_node(renderer);
    let global = match node.map(|n| dmabuf_feedback(n.dev_id(), formats.clone())) {
        Some(Ok(feedback)) => {
            // Version 6 drops main_device, without which Mesa ignores a window's feedback, so a
            // game's buffers never suit the display.
            state.dmabuf_state.set_feedback_version(5);
            tracing::info!("programs draw on {}", node.and_then(|n| n.dev_path()).map_or_else(|| "the GPU".to_string(), |p| p.display().to_string()));
            state.dmabuf_state.create_global_with_default_feedback::<State>(&state.dh, &feedback)
        }
        failed => {
            if let Some(Err(e)) = failed {
                tracing::warn!("couldn't tell programs which GPU to draw on ({e}); they may draw in software");
            }
            state.dmabuf_state.create_global::<State>(&state.dh, formats)
        }
    };
    state.dmabuf_global = Some(global);
}

/// Whether the renderer draws on the processor: Mesa's llvmpipe or softpipe, as in a virtual
/// machine without a GPU, or its software EGL device.
fn in_software(renderer: &mut GlesRenderer) -> bool {
    let name = renderer
        .with_context(|gl| unsafe {
            let s = gl.GetString(smithay::backend::renderer::gles::ffi::RENDERER);
            if s.is_null() { String::new() } else { std::ffi::CStr::from_ptr(s as *const std::ffi::c_char).to_string_lossy().into_owned() }
        })
        .unwrap_or_default();
    name.contains("llvmpipe") || name.contains("softpipe") || EGLDevice::device_for_display(renderer.egl_context().display()).is_ok_and(|d| d.is_software())
}

/// The render node of the GPU the renderer draws with. Programs' OpenGL, Vulkan and video
/// decoding open it to draw on the same GPU; without it Mesa falls back to llvmpipe.
fn render_node(renderer: &GlesRenderer) -> Option<DrmNode> {
    let device = EGLDevice::device_for_display(renderer.egl_context().display()).ok()?;
    if device.is_software() {
        return None;
    }
    device.try_get_render_node().ok().flatten()
}

/// What linux-dmabuf version 4 tells every program: the GPU to draw on, and the formats and
/// modifiers it can read back.
fn dmabuf_feedback(main_device: libc::dev_t, formats: FormatSet) -> std::io::Result<DmabufFeedback> {
    DmabufFeedbackBuilder::new(main_device, formats).build()
}

/// The first frame, as soon as the loop runs. Every one after is asked for by
/// `schedule_frame`.
pub fn start_frames(event_loop: &EventLoop<'static, State>) -> Result<(), String> {
    event_loop
        .handle()
        .insert_source(Timer::immediate(), |_, _, state| {
            schedule_frame(state);
            TimeoutAction::Drop
        })
        .map(|_| ())
        .map_err(|e| format!("couldn't start drawing: {e}"))
}

/// Move everything sliding on, and draw if anything changed.
pub fn draw_frame(state: &mut State) {
    state.last_draw = Instant::now();
    // What was asked for, before `advance` takes it: every display while something moves.
    let (all, was) = (state.redraw, state.animating);
    let named = std::mem::take(&mut state.redraw_on);
    let skipped = matches!(&state.backend, Some(Backend::Udev(u)) if u.skipped());
    if (state.advance() || !named.is_empty() || skipped)
        && let Some(mut backend) = state.backend.take()
    {
        let visit = crate::udev::Visit { all: all || was || state.animating, named };
        backend.draw(state, &visit);
        state.backend = Some(backend);
        // Windows that moved to another display are told what it wants now.
        crate::color::protocol::refresh_feedback(state);
    }
}

/// The shortest time between two frames: one refresh of the fastest display.
pub fn frame_gap(state: &State) -> Duration {
    one_refresh(state.outputs.iter().filter_map(|o| o.current_mode()).map(|m| m.refresh))
}

/// One refresh at the fastest of these rates, in millihertz, or at 60 Hz when none is known.
pub(crate) fn one_refresh(rates: impl Iterator<Item = i32>) -> Duration {
    let fastest = rates.max().filter(|&r| r > 0).unwrap_or(60_000);
    Duration::from_secs_f64(1000.0 / fastest as f64)
}

/// What asks for the next frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Why {
    /// Something changed, or is still moving.
    Changed,
    /// A display that draws as soon as something changes has shown its frame.
    Shown,
    /// The frame just drawn asked for another.
    Drawn,
}

/// How long displays of Softcore's own wait for their next frame. A display that has shown
/// its last frame takes the next at once, as soon as something changed, so nothing waits a
/// refresh for its turn; or a little before it refreshes, when it shows a game's own frames.
/// What a frame asked for in turn, and a display with nothing new, wait a refresh as
/// everywhere else (`gap`), and never past the time of a display that draws late. So does
/// what is drawn while no display is free to show it (none plugged in, or all turned off).
pub(crate) fn wait_for(free: crate::udev::Free, now: Instant, since_draw: Duration, gap: Duration, why: Why) -> Duration {
    if free.due {
        return Duration::ZERO;
    }
    let late = free.late.map(|at| at.saturating_duration_since(now));
    if let Some(late) = late.filter(|_| !free.idle) {
        return late;
    }
    let idle = match why {
        Why::Shown => Duration::ZERO,
        Why::Drawn => gap,
        Why::Changed if since_draw < Duration::from_millis(1) => gap,
        Why::Changed => Duration::ZERO,
    };
    late.map_or(idle, |late| late.min(idle))
}

/// After every batch of events: draw when something changed or is still moving. Nothing
/// wakes Softcore while nothing does. A display that is about to show a frame draws the
/// next when it has (udev's vblank); everywhere else frames are a refresh apart at least.
pub fn schedule_frame(state: &mut State) {
    schedule(state, Why::Changed);
}

/// A display of Softcore's own showed its frame, and is free for the next. A wait set for
/// the other displays isn't this one's: with `at_once` (it draws as soon as something
/// changes) its next frame is drawn now, and else when its own time comes.
pub fn frame_shown(state: &mut State, at_once: bool) {
    if let Some(timer) = state.frame_timer.take() {
        state.handle.remove(timer);
    }
    schedule(state, if at_once { Why::Shown } else { Why::Changed });
}

/// What the frame loop does when asked for a frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Next {
    /// Nothing: a wait is set already, nothing asked, or no display is free to show a frame.
    Rest,
    Draw,
    /// Draw when the wait is up.
    Wait(Duration),
}

/// What the frame loop does: with a wait set (`timer`) it is that wait's frame, and with
/// nothing `wanted` or every display `waiting` for its frame to be shown, nothing.
pub(crate) fn next(timer: bool, wanted: bool, waiting: bool, why: Why, wait: impl FnOnce() -> Duration) -> Next {
    if timer || !wanted || waiting {
        return Next::Rest;
    }
    let wait = wait();
    // A frame that asks for another is never followed by it here: the loop goes round
    // first, so a display's refresh and what was typed meanwhile are heard in between.
    if wait.is_zero() && why != Why::Drawn { Next::Draw } else { Next::Wait(wait) }
}

/// Whether anything asks for a frame: every display, some by name, something moving, or a
/// display of Softcore's own that skipped its turn.
fn wanted(state: &State) -> bool {
    state.redraw || state.animating || !state.redraw_on.is_empty() || matches!(&state.backend, Some(Backend::Udev(u)) if u.skipped())
}

fn schedule(state: &mut State, why: Why) {
    let waiting = match &state.backend {
        None => return,
        Some(Backend::Udev(u)) => u.waiting(),
        _ => false,
    };
    let wait = || {
        let gap = frame_gap(state).saturating_sub(state.last_draw.elapsed());
        match &state.backend {
            Some(Backend::Udev(u)) => {
                let now = Instant::now();
                wait_for(u.free(now), now, state.last_draw.elapsed(), gap, why)
            }
            _ => gap,
        }
    };
    match next(state.frame_timer.is_some(), wanted(state), waiting, why, wait) {
        Next::Rest => {}
        Next::Draw => {
            draw_frame(state);
            // What drawing asked for in turn (a picker's pictures, a slide's next step) is a
            // frame later.
            if wanted(state) {
                schedule(state, Why::Drawn);
            }
        }
        Next::Wait(wait) => {
            let timer = state.handle.insert_source(Timer::from_duration(wait), |_, _, state| {
                state.frame_timer = None;
                draw_frame(state);
                TimeoutAction::Drop
            });
            match timer {
                Ok(t) => state.frame_timer = Some(t),
                Err(e) => tracing::warn!("couldn't wait for the next frame: {e}"),
            }
        }
    }
}

pub fn init_winit(event_loop: &EventLoop<'static, State>, state: &mut State) -> Result<(), String> {
    rivet_kit::gui_libs::ensure_gui_libraries()?;
    let (mut backend, source) = winit::init::<GlesRenderer>().map_err(|e| format!("couldn't open a window: {e}"))?;
    backend.window().set_title("Softcore");
    let mode = Mode { size: backend.window_size(), refresh: 60_000 };
    let output = new_output("winit", "Window");
    let _global = output.create_global::<State>(&state.dh);
    // The window's picture is upside down to the renderer.
    output.change_current_state(Some(mode), Some(Transform::Flipped180), None, None);
    output.set_preferred(mode);
    renderer_ready(state, backend.renderer());
    let tracker = OutputDamageTracker::from_output(&output);
    state.add_output(output.clone());
    // With Mod as Super in a window, the desktop outside would act on every binding itself.
    let keys = (!state.mod_is_alt()).then(|| crate::host::ask_for_keys(backend.window())).flatten();
    if !state.mod_is_alt() {
        tracing::info!("{}", if keys.is_some() { "asked the desktop outside for its key bindings: its own key takes them back (niri: Mod+Escape)" } else { "the desktop outside has no way to give its key bindings to a window" });
    }
    state.backend = Some(Backend::Winit(Winit { backend, unthrottled: false, keys, output: output.clone(), tracker }));

    event_loop
        .handle()
        .insert_source(source, move |event, _, state| match event {
            WinitEvent::Resized { size, .. } => {
                output.change_current_state(Some(Mode { size, refresh: 60_000 }), None, None, None);
                state.output_resized(&output);
            }
            WinitEvent::Input(event) => state.process_input(event, Some(&output)),
            WinitEvent::Redraw => {
                if let Some(mut backend) = state.backend.take() {
                    backend.draw(state, &crate::udev::Visit { all: true, named: Vec::new() });
                    state.backend = Some(backend);
                }
            }
            WinitEvent::CloseRequested => state.signal.stop(),
            WinitEvent::Focus(_) => {}
        })
        .map_err(|e| format!("couldn't watch the window: {e}"))?;
    start_frames(event_loop)
}

impl Winit {
    fn draw(&mut self, state: &mut State) {
        if let Some(k) = &mut self.keys {
            k.tidy();
        }
        let egl_display = self.backend.renderer().egl_context().display().get_display_handle().handle;
        // How old the window's picture is can only be asked while the window is what is being
        // drawn to, and since the last frame something else has been (a blurred picture, a
        // capture). Without this every frame is drawn whole, and an error logged each time.
        let (surface, context) = (self.backend.egl_surface().get_surface_handle(), self.backend.renderer().egl_context().get_context_handle());
        unsafe {
            smithay::backend::egl::ffi::egl::MakeCurrent(egl_display, surface, surface, context);
        }
        let age = self.backend.buffer_age().unwrap_or(0);
        let first = !std::mem::replace(&mut self.unthrottled, true);
        let damage = {
            let (renderer, mut fb) = match self.backend.bind() {
                Ok(b) => b,
                Err(e) => {
                    tracing::warn!("couldn't draw into the window: {e}");
                    return;
                }
            };
            let (elements, clear) = render::elements(state, renderer, &self.output, true, true);
            let damage = match self.tracker.render_output(renderer, &mut fb, age, &elements, clear) {
                Ok(r) => r.damage.cloned(),
                Err(e) => {
                    tracing::warn!("couldn't draw a frame: {e:?}");
                    return;
                }
            };
            if first {
                // A hidden window is sent no frames by the desktop it is on, and a swap that
                // waits for one would stop Softcore and every client with it. Never wait.
                unsafe {
                    smithay::backend::egl::ffi::egl::SwapInterval(egl_display, 0);
                }
            }
            damage
        };
        if let Some(damage) = damage {
            let _ = self.backend.submit(Some(&damage));
        }
        render::frame_done(state, &self.output, None);
        crate::capture::after_draw(state, self.backend.renderer());
    }
}

/// One display in memory for each size, left to right. The first is `headless`, the next
/// `headless-2` and so on. Drawn with a GPU when one works, and in software (Mesa's
/// llvmpipe) when none does, so it runs where there is no /dev/dri at all, such as a
/// container. `SOFTCORE_SOFTWARE=1` draws in software even with a GPU, for checks.
pub fn init_headless(event_loop: &EventLoop<'static, State>, state: &mut State, sizes: &[(i32, i32)]) -> Result<(), String> {
    let mut tried = Vec::new();
    let mut renderer = None;
    if std::env::var_os("SOFTCORE_SOFTWARE").is_some_and(|v| v == "1") {
        tried.push("SOFTCORE_SOFTWARE=1 asked for software".to_string());
    } else {
        // Any GPU's render node will do: nothing is shown, frames are drawn into memory.
        let nodes = render_nodes(Path::new("/dev/dri"));
        if nodes.is_empty() {
            tried.push("no render node in /dev/dri".to_string());
        }
        for node in nodes {
            match gpu_renderer(&node) {
                Ok(r) => {
                    tracing::info!("drawing with {}", node.display());
                    renderer = Some(r);
                    break;
                }
                Err(e) => tried.push(format!("{}: {e}", node.display())),
            }
        }
    }
    let mut renderer = match renderer {
        Some(r) => r,
        None => match software_renderer() {
            Ok(r) => {
                tracing::info!("drawing in software (Mesa's software EGL device)");
                r
            }
            Err(e) => {
                tried.push(format!("software: {e}"));
                return Err(nothing_to_draw_with(&tried));
            }
        },
    };
    renderer_ready(state, &mut renderer);
    let plugged = sizes.iter().enumerate().map(|(i, size)| (if i == 0 { "headless".to_string() } else { format!("headless-{}", i + 1) }, *size, ["Softcore".to_string(), "Memory".to_string(), "Unknown".to_string()])).collect();
    let mut headless = Headless { renderer, screens: Vec::new(), plugged };
    headless.reconfigure(state);
    if headless.screens.is_empty() {
        return Err("couldn't make a frame to draw into".into());
    }
    state.backend = Some(Backend::Headless(headless));
    start_frames(event_loop)
}

/// The GPUs' render nodes in a folder, in order.
fn render_nodes(dir: &Path) -> Vec<PathBuf> {
    let mut nodes: Vec<PathBuf> = std::fs::read_dir(dir).map(|d| d.flatten().map(|e| e.path()).filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("renderD"))).collect()).unwrap_or_default();
    nodes.sort();
    nodes
}

fn gpu_renderer(node: &Path) -> Result<GlesRenderer, String> {
    let file = std::fs::OpenOptions::new().read(true).write(true).open(node).map_err(|e| e.to_string())?;
    let gbm = GbmDevice::new(file).map_err(|e| e.to_string())?;
    let egl = unsafe { EGLDisplay::new(gbm) }.map_err(|e| e.to_string())?;
    let ctx = EGLContext::new(&egl).map_err(|e| e.to_string())?;
    unsafe { GlesRenderer::new(ctx) }.map_err(|e| e.to_string())
}

/// Mesa's software EGL device: the same GL drawing on the processor, with no GPU or /dev/dri.
/// It has no dmabuf formats, so programs send their pictures in shared memory.
pub(crate) fn software_renderer() -> Result<GlesRenderer, String> {
    let mut last = String::from("Mesa's software EGL device isn't there");
    for device in EGLDevice::enumerate().map_err(|e| e.to_string())?.filter(EGLDevice::is_software) {
        let made = (|| {
            let egl = unsafe { EGLDisplay::new(device) }.map_err(|e| e.to_string())?;
            let ctx = EGLContext::new(&egl).map_err(|e| e.to_string())?;
            unsafe { GlesRenderer::new(ctx) }.map_err(|e| e.to_string())
        })();
        match made {
            Ok(r) => return Ok(r),
            Err(e) => last = e,
        }
    }
    Err(last)
}

/// Neither a GPU nor software worked: what to install, then what was tried.
fn nothing_to_draw_with(tried: &[String]) -> String {
    format!("nothing to draw with: no GPU worked, and Mesa's software renderer isn't installed. Install Mesa's EGL and its llvmpipe driver (mesa on Arch, libegl-mesa0 and libgl1-mesa-dri on Debian and Ubuntu, mesa-libEGL and mesa-dri-drivers on Fedora). Tried: {}", tried.join("; "))
}

impl Headless {
    /// Put each display in memory in use or not, as the settings and the lid say.
    pub fn reconfigure(&mut self, state: &mut State) {
        let names: Vec<String> = self.plugged.iter().map(|p| p.0.clone()).collect();
        for (name, size, [make, model, serial]) in self.plugged.clone() {
            let off = state.wants_off(&name, &names);
            let on = self.screens.iter().any(|s| s.output.name() == name);
            if off && on {
                self.take_down(state, &name);
            }
            state.off_outputs.retain(|o| o.name != name);
            if off {
                state.off_outputs.push(crate::state::OffOutput { name, make, model, modes: vec![(size.0, size.1, 60_000, true)] });
            } else if !on {
                let hdr = headless_hdr();
                let format = if hdr { Fourcc::Abgr2101010 } else { Fourcc::Abgr8888 };
                let target: GlesRenderbuffer = match self.renderer.create_buffer(format, (size.0, size.1).into()) {
                    Ok(t) => t,
                    Err(e) => {
                        tracing::warn!("couldn't make a frame to draw {name} into: {e}");
                        continue;
                    }
                };
                let mode = Mode { size: size.into(), refresh: 60_000 };
                let output = new_output_from(&name, &make, &model, &serial);
                let global = output.create_global::<State>(&state.dh);
                output.change_current_state(Some(mode), Some(Transform::Normal), None, None);
                output.set_preferred(mode);
                let tracker = OutputDamageTracker::from_output(&output);
                state.add_output(output.clone());
                let rule = state.config.outputs.iter().find(|r| r.name == name);
                let sdr_white = rule.and_then(|r| r.sdr_white).unwrap_or(state.config.sdr_white);
                // A display in memory showing HDR is a typical one: BT.2020, 1000 cd/m² at its peak.
                let color = if hdr { crate::color::render::OutputColor::hdr(sdr_white, Some(crate::color::Primaries::BT2020), (0.005, 1000.0), Some(400.0)) } else { crate::color::render::OutputColor::sdr() };
                crate::color::protocol::set_output_description(state, &output, color.description.clone());
                self.screens.push(HeadlessScreen { output, global, target, tracker, color, frames: 0 });
            }
        }
        state.queue_redraw();
    }

    fn take_down(&mut self, state: &mut State, name: &str) {
        if let Some(i) = self.screens.iter().position(|s| s.output.name() == name) {
            let s = self.screens.remove(i);
            state.retire_global(s.global);
            state.remove_output(&s.output);
        }
    }

    /// A display in memory plugged in, as a real one would be.
    pub fn plug(&mut self, state: &mut State, name: &str, size: (i32, i32), about: [String; 3]) -> Result<(), String> {
        if self.plugged.iter().any(|p| p.0 == name) {
            return Err(format!("{name} is plugged in already"));
        }
        self.plugged.push((name.to_string(), size, about));
        self.reconfigure(state);
        Ok(())
    }

    /// What a display in memory shows in color, for `softcore msg outputs`.
    pub fn color(&self, name: &str) -> Option<serde_json::Value> {
        let s = self.screens.iter().find(|s| s.output.name() == name)?;
        Some(serde_json::json!({"hdr": s.color.hdr, "hdr_supported": s.color.hdr, "sdr_white": s.color.sdr_white, "passthrough": s.color.passthrough}))
    }

    /// A display in memory pulled out.
    pub fn unplug(&mut self, state: &mut State, name: &str) -> Result<(), String> {
        let Some(i) = self.plugged.iter().position(|p| p.0 == name) else { return Err(format!("no display {name}")) };
        self.plugged.remove(i);
        self.take_down(state, name);
        state.off_outputs.retain(|o| o.name != name);
        self.reconfigure(state);
        Ok(())
    }

    fn draw(&mut self, state: &mut State) {
        for HeadlessScreen { output, target, tracker, color, frames, .. } in &mut self.screens {
            let (elements, clear) = render::elements(state, &mut self.renderer, output, true, true);
            let whole = state.fullscreen_window(output).and_then(|id| state.wins.get(&id)).and_then(|w| w.window.toplevel()).map(|t| t.wl_surface().clone());
            let (elements, clear) = crate::color::render::prepare(state, &mut self.renderer, color, output, elements, clear, whole.as_ref());
            {
                let Ok(mut fb) = self.renderer.bind(target) else { continue };
                if let Err(e) = tracker.render_output(&mut self.renderer, &mut fb, 1, &elements, clear) {
                    tracing::warn!("couldn't draw a frame: {e:?}");
                    continue;
                }
            }
            *frames += 1;
            render::frame_done(state, output, None);
        }
        crate::capture::after_draw(state, &mut self.renderer);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smithay::backend::allocator::{Format, Modifier};

    #[test]
    fn dmabuf_feedback_names_the_gpu_programs_draw_on() {
        let formats: FormatSet = [Format { code: Fourcc::Argb8888, modifier: Modifier::Linear }, Format { code: Fourcc::Xrgb8888, modifier: Modifier::Invalid }].into_iter().collect();
        let first = dmabuf_feedback(libc::makedev(226, 128), formats.clone()).unwrap();
        assert_eq!(first, dmabuf_feedback(libc::makedev(226, 128), formats.clone()).unwrap());
        assert_ne!(first, dmabuf_feedback(libc::makedev(226, 129), formats).unwrap());
    }

    #[test]
    fn a_display_with_nothing_new_leaves_a_late_one_its_time() {
        use crate::udev::Free;
        let now = Instant::now();
        let (ms, gap) = (Duration::from_millis, Duration::from_millis(16));
        let late = Some(now + ms(10));
        // A game has the whole of one display, drawn a little before it refreshes; the other
        // has nothing new and is free. What the first frame asked for waits for the game's
        // time, not a whole refresh past it.
        let both = Free { idle: true, due: false, late };
        assert_eq!(wait_for(both, now, Duration::ZERO, gap, Why::Drawn), ms(10));
        assert_eq!(wait_for(both, now, Duration::ZERO, gap, Why::Changed), ms(10));
        // Something changed a while after the last frame: the free display draws at once.
        assert_eq!(wait_for(both, now, ms(5), gap, Why::Changed), Duration::ZERO);
        // Only the game's display is free: its time, whatever asked.
        let game = Free { idle: false, due: false, late };
        for why in [Why::Changed, Why::Shown, Why::Drawn] {
            assert_eq!(wait_for(game, now, ms(5), gap, why), ms(10));
        }
        // Its time has come: now, even right after a frame for the other display.
        let due = Free { idle: true, due: true, late: None };
        for why in [Why::Changed, Why::Shown, Why::Drawn] {
            assert_eq!(wait_for(due, now, Duration::ZERO, gap, why), Duration::ZERO);
        }
    }

    #[test]
    fn a_display_that_showed_its_frame_takes_the_next_at_once() {
        use crate::udev::Free;
        let now = Instant::now();
        let gap = Duration::from_millis(16);
        let free = Free { idle: true, due: false, late: None };
        // Another display's frame was drawn a moment ago: this one's refresh is its own clock.
        assert_eq!(wait_for(free, now, Duration::ZERO, gap, Why::Shown), Duration::ZERO);
        // With no refresh to go by, what a frame asked for in turn is a refresh later, and so
        // is a change right after a frame.
        assert_eq!(wait_for(free, now, Duration::from_millis(3), gap, Why::Drawn), gap);
        assert_eq!(wait_for(free, now, Duration::ZERO, gap, Why::Changed), gap);
        assert_eq!(wait_for(free, now, Duration::from_millis(3), gap, Why::Changed), Duration::ZERO);
    }

    #[test]
    fn render_nodes_are_the_render_ones_in_order() {
        let dir = std::env::temp_dir().join(format!("softcore-render-nodes-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for name in ["renderD129", "card0", "renderD128", "by-path"] {
            std::fs::write(dir.join(name), "").unwrap();
        }
        let found = render_nodes(&dir);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(found, vec![dir.join("renderD128"), dir.join("renderD129")]);
        assert!(render_nodes(Path::new("/nonexistent/dri")).is_empty());
    }

    #[test]
    fn a_frame_gap_is_one_refresh_of_the_fastest_display() {
        let secs = |rates: &[i32]| one_refresh(rates.iter().copied()).as_secs_f64();
        assert!((secs(&[60_000, 144_000]) - 1.0 / 144.0).abs() < 1e-9);
        assert!((secs(&[59_951]) - 1.0 / 59.951).abs() < 1e-9);
        assert!((secs(&[]) - 1.0 / 60.0).abs() < 1e-9);
        assert!((secs(&[0]) - 1.0 / 60.0).abs() < 1e-9);
    }

    #[test]
    fn nothing_to_draw_with_says_what_to_install_then_what_was_tried() {
        let message = nothing_to_draw_with(&["no render node in /dev/dri".into(), "software: Mesa's software EGL device isn't there".into()]);
        assert!(message.contains("Install Mesa"));
        assert!(message.contains("libgl1-mesa-dri"));
        assert!(message.ends_with("Tried: no render node in /dev/dri; software: Mesa's software EGL device isn't there"));
    }
}
