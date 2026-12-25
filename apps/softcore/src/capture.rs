//! Pictures of a display or of one window, read back from the GPU: for screenshots, for
//! programs that ask to capture the screen, for screen sharing, and for the small pictures in
//! the sharing picker. One path serves them all.

use std::cell::RefCell;
use std::collections::HashMap;

use smithay::backend::allocator::Fourcc;
use smithay::backend::allocator::dmabuf::Dmabuf;
use smithay::backend::renderer::damage::OutputDamageTracker;
use smithay::backend::renderer::gles::{GlesRenderer, GlesTarget, GlesTexture};
use smithay::backend::renderer::{Bind, Blit, ExportMem, Offscreen, TextureFilter};
use smithay::output::{Output, WeakOutput};
use smithay::reexports::wayland_server::protocol::wl_shm;
use smithay::utils::{Buffer, Physical, Point, Rectangle, Scale, Size, Transform};
use smithay::wayland::foreign_toplevel_list::ForeignToplevelHandle;
use smithay::wayland::image_capture_source::{ImageCaptureSource, ImageCaptureSourceHandler, OutputCaptureSourceHandler, OutputCaptureSourceState, ToplevelCaptureSourceHandler, ToplevelCaptureSourceState};
use smithay::wayland::image_copy_capture::{BufferConstraints, CaptureFailureReason, Frame, ImageCopyCaptureHandler, ImageCopyCaptureState, Session, SessionRef};
use smithay::wayland::shm::with_buffer_contents_mut;

use crate::layout::WinId;
use crate::render::{self, Elem};
use crate::state::State;

/// What a picture is of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    Output(String),
    Window(WinId),
}

/// Pixels as red, green, blue, alpha, top row first.
pub struct Shot {
    pub rgba: Vec<u8>,
    pub w: i32,
    pub h: i32,
}

impl Shot {
    /// Nothing is behind the desktop: a picture of it isn't see-through.
    pub fn make_opaque(&mut self) {
        for px in self.rgba.as_chunks_mut::<4>().0 {
            px[3] = 255;
        }
    }
}

/// A frame of its own that one source is drawn into again and again (a cast's), kept from one
/// picture to the next so only what changed is drawn, and nothing when nothing did.
pub struct Canvas {
    texture: GlesTexture,
    tracker: OutputDamageTracker,
    size: Size<i32, Physical>,
    scale: f64,
    /// What its last picture changed: all of it when the canvas was new.
    damage: Vec<Rectangle<i32, Physical>>,
}

impl Canvas {
    /// What its last picture changed.
    pub fn damage(&self) -> &[Rectangle<i32, Physical>] {
        &self.damage
    }
}

/// What captures need between frames.
#[derive(Default)]
pub struct Captures {
    /// Frames to draw into, by size, so a stream doesn't make a new one each time.
    textures: HashMap<(i32, i32), GlesTexture>,
    /// Programs capturing the screen, and the frames they are waiting for, each filled once
    /// its source has changed since that program's last frame.
    pub sessions: Vec<Session>,
    pub waiting: Vec<(SessionRef, Frame)>,
}

impl State {
    /// How big a picture of a source is, in pixels.
    pub fn source_size(&self, source: &Source) -> Option<Size<i32, Physical>> {
        match source {
            Source::Output(name) => {
                let o = self.output_named(name)?;
                // Turned on its side, its picture is as it looks, not as the panel is wired.
                o.current_mode().map(|m| o.current_transform().transform_size(m.size))
            }
            Source::Window(id) => {
                let win = self.wins.get(id)?;
                let scale = win.output.as_deref().and_then(|n| self.output_named(n)).map(|o| o.current_scale().fractional_scale()).unwrap_or(1.0);
                let size = win.window.geometry().size.to_f64().to_physical(scale).to_i32_round::<i32>();
                drawable(size).then_some(size)
            }
        }
    }
}

/// The most pixels across or down that Softcore draws a picture of a window at: its closing
/// effect, a floating window's picture, a capture. More than any display shows.
pub const LARGEST_PICTURE: i32 = 8192;

/// Whether a picture of this size can be made. A window says how large it is, and with a
/// viewport it can say two billion pixels: a texture that size is refused by a GPU, and
/// overruns the stack in Mesa's software renderer.
pub fn drawable(size: Size<i32, Physical>) -> bool {
    (1..=LARGEST_PICTURE).contains(&size.w) && (1..=LARGEST_PICTURE).contains(&size.h)
}

/// Draw a source into memory and read it back, alpha as drawn (`Shot::make_opaque` for a
/// picture of the desktop).
/// `panels`: with Softcore's own panels (a screenshot shows them; a shared screen doesn't).
pub fn capture(state: &mut State, renderer: &mut GlesRenderer, source: &Source, cursor: bool, panels: bool) -> Option<Shot> {
    read_back(state, renderer, source, cursor, panels, None, |rgba, w, h| Shot { rgba: rgba.to_vec(), w, h })
}

/// Draw a source and hand `read` its pixels where the GPU put them, with no copy between:
/// red, green, blue and alpha as drawn, top row first, rows packed, and the width and height.
/// With a canvas, only what changed since its last picture is drawn, and when nothing did
/// `read` isn't called and the answer is None.
pub fn read_back<R>(state: &mut State, renderer: &mut GlesRenderer, source: &Source, cursor: bool, panels: bool, canvas: Option<&mut Option<Canvas>>, read: impl FnOnce(&[u8], i32, i32) -> R) -> Option<R> {
    draw(state, renderer, source, cursor, panels, canvas, |renderer, fb, size| {
        let region = Rectangle::<i32, Buffer>::from_size((size.w, size.h).into());
        let mapping = renderer.copy_framebuffer(fb, region, Fourcc::Abgr8888).ok()?;
        let pixels = renderer.map_texture(&mapping).ok()?;
        Some(read(pixels, size.w, size.h))
    })
}

/// Draw a source and copy `region` of it (all of it when None) into a program's dmabuf, at
/// its top left, on the GPU. With a canvas, as `read_back`: None when nothing changed.
/// Some(false) when the dmabuf can't be drawn into.
#[allow(clippy::too_many_arguments)]
pub fn blit_back(state: &mut State, renderer: &mut GlesRenderer, source: &Source, cursor: bool, panels: bool, canvas: Option<&mut Option<Canvas>>, region: Option<Rectangle<i32, Physical>>, dmabuf: &Dmabuf) -> Option<bool> {
    draw(state, renderer, source, cursor, panels, canvas, |renderer, fb, size| {
        let mut dmabuf = dmabuf.clone();
        let Ok(mut to) = renderer.bind(&mut dmabuf) else { return Some(false) };
        let from = region.unwrap_or(Rectangle::from_size(size));
        let done = renderer.blit(fb, &mut to, from, Rectangle::from_size(from.size), TextureFilter::Nearest);
        // Finished before the program is told it's ready.
        Some(done.is_ok_and(|sync| sync.wait().is_ok()))
    })
}

/// Whether a dmabuf the GPU draws into can be filled from a frame of Softcore's: blitting
/// needs GLES 3.
pub fn can_blit(renderer: &mut GlesRenderer) -> bool {
    let (Ok(mut a), Ok(mut b)) = (Offscreen::<GlesTexture>::create_buffer(renderer, Fourcc::Abgr8888, (1, 1).into()), Offscreen::<GlesTexture>::create_buffer(renderer, Fourcc::Abgr8888, (1, 1).into())) else { return false };
    let (Ok(from), Ok(mut to)) = (renderer.bind(&mut a), renderer.bind(&mut b)) else { return false };
    let one = Rectangle::from_size((1, 1).into());
    renderer.blit(&from, &mut to, one, one, TextureFilter::Nearest).is_ok()
}

/// Draw a source into a frame of its own and hand `then` that frame, bound, with its size.
/// With a canvas, only what changed since its last picture is drawn, and when nothing did
/// `then` isn't called and the answer is None.
fn draw<R>(state: &mut State, renderer: &mut GlesRenderer, source: &Source, cursor: bool, panels: bool, canvas: Option<&mut Option<Canvas>>, then: impl FnOnce(&mut GlesRenderer, &GlesTarget<'_>, Size<i32, Physical>) -> Option<R>) -> Option<R> {
    let size = state.source_size(source)?;
    let (elements, clear, scale): (Vec<Elem>, [f32; 4], f64) = match source {
        Source::Output(name) => {
            let output = state.output_named(name)?.clone();
            let (e, c) = render::elements(state, renderer, &output, cursor, panels);
            (e, c, output.current_scale().fractional_scale())
        }
        Source::Window(id) => {
            let win = state.wins.get(id)?;
            let scale = win.output.as_deref().and_then(|n| state.output_named(n)).map(|o| o.current_scale().fractional_scale()).unwrap_or(1.0);
            let surface = win.window.toplevel()?.wl_surface().clone();
            let at = Point::from((0, 0)) - win.window.geometry().loc;
            let mut e = Vec::new();
            // A window being shared or copied is black while the screens are locked, as the
            // displays are, and comes back when they unlock.
            if !state.lock.locked {
                render::surface_elements(renderer, &surface, at, Scale::from(scale), 1.0, &mut e);
            }
            (e, [0.0, 0.0, 0.0, 1.0], scale)
        }
    };
    match canvas {
        Some(slot) => {
            let fresh = slot.as_ref().is_none_or(|c| c.size != size || c.scale != scale);
            if fresh {
                let texture: GlesTexture = renderer.create_buffer(Fourcc::Abgr8888, (size.w, size.h).into()).ok()?;
                *slot = Some(Canvas { texture, tracker: OutputDamageTracker::new(size, scale, Transform::Normal), size, scale, damage: Vec::new() });
            }
            let c = slot.as_mut()?;
            let mut fb = renderer.bind(&mut c.texture).ok()?;
            // The canvas still holds its last picture: what changed is drawn over it.
            let damage = c.tracker.render_output(renderer, &mut fb, 1, &elements, clear).ok()?.damage?.clone();
            c.damage = if fresh { vec![Rectangle::from_size(size)] } else { damage };
            then(renderer, &fb, size)
        }
        None => {
            if state.captures.textures.len() > 6 {
                state.captures.textures.clear();
            }
            let key = (size.w, size.h);
            if let std::collections::hash_map::Entry::Vacant(e) = state.captures.textures.entry(key) {
                let t: GlesTexture = renderer.create_buffer(Fourcc::Abgr8888, (size.w, size.h).into()).ok()?;
                e.insert(t);
            }
            let texture = state.captures.textures.get_mut(&key)?;
            let mut fb = renderer.bind(texture).ok()?;
            let mut tracker = OutputDamageTracker::new(size, scale, Transform::Normal);
            tracker.render_output(renderer, &mut fb, 0, &elements, clear).ok()?;
            then(renderer, &fb, size)
        }
    }
}

/// After each frame is drawn: the screenshots asked for, the frames capturing programs wait
/// for, and the next frame of every screen being shared.
pub fn after_draw(state: &mut State, renderer: &mut GlesRenderer) {
    for wanted in state.screenshots.take() {
        crate::shot::take(state, renderer, wanted);
    }
    for (session, frame) in std::mem::take(&mut state.captures.waiting) {
        if let Some(frame) = fill_frame(state, renderer, &session, frame) {
            state.captures.waiting.push((session, frame));
        }
    }
    crate::screencopy::after_draw(state, renderer);
    crate::cast::after_draw(state, renderer);
    crate::picker::after_draw(state, renderer);
    crate::switcher::after_draw(state, renderer);
}

/// What a capturing program's source is.
fn source_of(state: &State, source: &ImageCaptureSource) -> Option<Source> {
    if let Some(o) = source.user_data().get::<WeakOutput>() {
        return o.upgrade().map(|o| Source::Output(o.name()));
    }
    let handle = source.user_data().get::<ForeignToplevelHandle>()?;
    state.wins.iter().find(|(_, w)| w.foreign.matches(handle)).map(|(id, _)| Source::Window(*id))
}

/// Fill a capturing program's frame and tell it what changed since its last one (all of it
/// the first time), so it sends on only that. When nothing has, the frame is handed back to
/// wait for the next change, as the protocol intends: a program that asks again at once
/// isn't sent the same picture over and over.
fn fill_frame(state: &mut State, renderer: &mut GlesRenderer, session: &SessionRef, frame: Frame) -> Option<Frame> {
    let Some(source) = source_of(state, &session.source()) else {
        frame.fail(CaptureFailureReason::Unknown);
        return None;
    };
    let buffer = frame.buffer();
    // Each program has a canvas of its own, so what changed is what changed for it.
    session.user_data().insert_if_missing(|| RefCell::new(None::<Canvas>));
    let Some(canvas) = session.user_data().get::<RefCell<Option<Canvas>>>() else {
        frame.fail(CaptureFailureReason::Unknown);
        return None;
    };
    let mut canvas = canvas.borrow_mut();
    // Straight from the GPU's pixels into the program's buffer, turned to BGRA and made
    // opaque on the way.
    let written = read_back(state, renderer, &source, session.draw_cursor(), false, Some(&mut *canvas), |rgba, w, h| {
        with_buffer_contents_mut(&buffer, |ptr, len, data| {
            let fits = data.width == w && data.height == h && matches!(data.format, wl_shm::Format::Argb8888 | wl_shm::Format::Xrgb8888) && (data.offset + data.stride * data.height) as usize <= len;
            if !fits {
                return false;
            }
            // Safety: the rows written are inside the pool, checked above.
            let out = unsafe { std::slice::from_raw_parts_mut(ptr.add(data.offset as usize), (data.stride * data.height) as usize) };
            let row_len = w as usize * 4;
            for (row, dst) in rgba.chunks_exact(row_len).zip(out.chunks_mut(data.stride as usize)) {
                for (d, s) in dst[..row_len].as_chunks_mut::<4>().0.iter_mut().zip(row.as_chunks::<4>().0) {
                    *d = [s[2], s[1], s[0], 255];
                }
            }
            true
        })
    });
    match written {
        // Nothing changed since its last frame.
        None => return Some(frame),
        Some(Ok(true)) => frame.success(Transform::Normal, canvas.as_ref().map(|c| buffer_damage(&c.damage)), monotonic_now()),
        Some(Ok(false)) => frame.fail(CaptureFailureReason::BufferConstraints),
        Some(Err(_)) => frame.fail(CaptureFailureReason::Unknown),
    }
    // A frame that failed leaves the program without this picture: its next one is whole.
    if !matches!(written, Some(Ok(true))) {
        *canvas = None;
    }
    None
}

/// A canvas is drawn the way up its pictures are read, so its pixels are the buffer's.
fn buffer_damage(damage: &[Rectangle<i32, Physical>]) -> Vec<Rectangle<i32, Buffer>> {
    damage.iter().map(|r| Rectangle::new((r.loc.x, r.loc.y).into(), (r.size.w, r.size.h).into())).collect()
}

pub(crate) fn monotonic_now() -> std::time::Duration {
    let mut ts = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    unsafe {
        libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut ts);
    }
    std::time::Duration::new(ts.tv_sec as u64, ts.tv_nsec as u32)
}

impl State {
    fn constraints(&self, source: &ImageCaptureSource) -> Option<BufferConstraints> {
        let size = self.source_size(&source_of(self, source)?)?;
        Some(BufferConstraints { size: (size.w, size.h).into(), shm: vec![wl_shm::Format::Argb8888, wl_shm::Format::Xrgb8888], dma: None })
    }

    /// A display or window changed size: tell the programs capturing it.
    pub fn update_capture_sizes(&mut self) {
        for s in &self.captures.sessions {
            if let Some(c) = self.constraints(&s.source())
                && s.current_constraints().is_none_or(|old| old.size != c.size)
            {
                s.update_constraints(c);
            }
        }
    }
}

impl ImageCaptureSourceHandler for State {}

impl OutputCaptureSourceHandler for State {
    fn output_capture_source_state(&mut self) -> &mut OutputCaptureSourceState {
        &mut self.output_capture_source_state
    }

    fn output_source_created(&mut self, source: ImageCaptureSource, output: &Output) {
        source.user_data().insert_if_missing(|| output.downgrade());
    }
}

impl ToplevelCaptureSourceHandler for State {
    fn toplevel_capture_source_state(&mut self) -> &mut ToplevelCaptureSourceState {
        &mut self.toplevel_capture_source_state
    }

    fn toplevel_source_created(&mut self, source: ImageCaptureSource, toplevel: ForeignToplevelHandle) {
        source.user_data().insert_if_missing(|| toplevel);
    }
}

impl ImageCopyCaptureHandler for State {
    fn image_copy_capture_state(&mut self) -> &mut ImageCopyCaptureState {
        &mut self.image_copy_capture_state
    }

    fn capture_constraints(&mut self, source: &ImageCaptureSource) -> Option<BufferConstraints> {
        self.constraints(source)
    }

    fn new_session(&mut self, session: Session) {
        // Smithay keeps every session it was asked for until told to let the dead ones go,
        // each with the canvas Softcore drew for it: a program that takes a picture a second
        // would otherwise leave a display's worth of memory behind each time.
        self.image_copy_capture_state.cleanup();
        self.captures.sessions.push(session);
    }

    fn session_destroyed(&mut self, session: SessionRef) {
        self.captures.sessions.retain(|s| *s != session);
        self.captures.waiting.retain(|(s, _)| *s != session);
        self.image_copy_capture_state.cleanup();
    }

    fn cursor_session_destroyed(&mut self, _session: smithay::wayland::image_copy_capture::CursorSessionRef) {
        self.image_copy_capture_state.cleanup();
    }

    fn frame(&mut self, session: &SessionRef, frame: Frame) {
        // Filled in when the next frame is drawn, or held until something changes.
        self.captures.waiting.push((session.clone(), frame));
        self.queue_redraw();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_is_made_only_at_a_size_a_texture_can_be() {
        let size = |w, h| Size::<i32, Physical>::from((w, h));
        assert!(drawable(size(1, 1)) && drawable(size(3840, 2160)) && drawable(size(LARGEST_PICTURE, LARGEST_PICTURE)));
        // What a window with a viewport can claim to be: nothing is drawn into at that size.
        for (w, h) in [(0, 0), (0, 100), (LARGEST_PICTURE + 1, 100), (100, 100_000), (1 << 24, 1 << 24), (i32::MAX, i32::MAX)] {
            assert!(!drawable(size(w, h)), "{w}x{h}");
        }
    }

    #[test]
    fn damage_is_told_in_the_buffer_s_pixels_as_drawn() {
        let drawn = [Rectangle::<i32, Physical>::new((0, 0).into(), (1280, 800).into()), Rectangle::new((40, 520).into(), (300, 24).into())];
        let told = buffer_damage(&drawn);
        assert_eq!(told, vec![Rectangle::<i32, Buffer>::new((0, 0).into(), (1280, 800).into()), Rectangle::new((40, 520).into(), (300, 24).into())]);
        assert!(buffer_damage(&[]).is_empty());
    }
}
