//! wlr-screencopy: the older way programs capture a display, which grim before 1.5,
//! wf-recorder, wayvnc before 0.9, hyprlock and others still use. Filled the same way
//! ext-image-copy-capture's frames are (`capture::read_back`), into shared-memory buffers,
//! or on the GPU into a dmabuf (`capture::blit_back`). Version 3 offers both where the
//! renderer can draw into dmabufs; hyprlock takes only a dmabuf.

use std::collections::HashMap;
use std::sync::Mutex;

use smithay::backend::allocator::{Buffer as _, Fourcc};
use smithay::backend::renderer::gles::GlesRenderer;
use smithay::output::Output;
use smithay::reexports::wayland_protocols_wlr::screencopy::v1::server::zwlr_screencopy_frame_v1::{self, ZwlrScreencopyFrameV1};
use smithay::reexports::wayland_protocols_wlr::screencopy::v1::server::zwlr_screencopy_manager_v1::{self, ZwlrScreencopyManagerV1};
use smithay::reexports::wayland_server::backend::ClientId;
use smithay::reexports::wayland_server::protocol::wl_buffer::WlBuffer;
use smithay::reexports::wayland_server::protocol::wl_output::WlOutput;
use smithay::reexports::wayland_server::protocol::wl_shm;
use smithay::reexports::wayland_server::{Client, DataInit, DisplayHandle, New, Resource};
use smithay::utils::{Physical, Rectangle};
use smithay::wayland::dmabuf::get_dmabuf;
use smithay::wayland::shm::with_buffer_contents_mut;
use smithay::wayland::{Dispatch2, GlobalDispatch2};

use crate::capture::{Canvas, Source};
use crate::state::State;

const FORMAT: wl_shm::Format = wl_shm::Format::Xrgb8888;

#[derive(Default)]
pub struct Screencopy {
    /// The dmabuf format frames are offered in, when the renderer can fill one.
    pub dmabuf: Option<Fourcc>,
    /// Frames to fill after the next draw, and whether only a change fills them.
    waiting: Vec<(ZwlrScreencopyFrameV1, WlBuffer, bool)>,
    /// What each program was last sent of each display, so a copy with damage waits for a
    /// change and says what it was.
    canvases: HashMap<(ClientId, String), Option<Canvas>>,
}

pub struct Global;
pub struct ManagerData;
pub struct FrameData {
    output: String,
    /// In the display's pixels; None for all of it.
    region: Option<Rectangle<i32, Physical>>,
    cursor: bool,
    size: (i32, i32),
    used: Mutex<bool>,
}

pub fn init(dh: &DisplayHandle) {
    dh.create_global::<State, ZwlrScreencopyManagerV1, _>(3, Global);
}

impl GlobalDispatch2<ZwlrScreencopyManagerV1, State> for Global {
    fn can_view(&self, client: &Client) -> bool {
        crate::sandbox::trusted(client)
    }

    fn bind(&self, _: &mut State, _: &DisplayHandle, _: &Client, resource: New<ZwlrScreencopyManagerV1>, data_init: &mut DataInit<'_, State>) {
        data_init.init(resource, ManagerData);
    }
}

/// The part of a display a region asks for, in its pixels, inside it. None when nothing is
/// left.
fn region_pixels((x, y, w, h): (i32, i32, i32, i32), scale: f64, full: (i32, i32)) -> Option<Rectangle<i32, Physical>> {
    // A program may ask for any 32-bit numbers: a size below zero, or a corner so far out that
    // the far edge is past what an i32 holds. Worked out as floats, and cut to the display
    // before anything is an integer again.
    if w <= 0 || h <= 0 {
        return None;
    }
    let edge = |from: i32, len: i32, most: i32| {
        let start = (from as f64 * scale).round().clamp(0.0, most as f64);
        let end = ((from as f64 + len as f64) * scale).round().clamp(0.0, most as f64);
        (start as i32, end as i32 - start as i32)
    };
    let ((x, w), (y, h)) = (edge(x, w, full.0), edge(y, h, full.1));
    (w > 0 && h > 0).then(|| Rectangle::new((x, y).into(), (w, h).into()))
}

fn start(state: &mut State, frame: New<ZwlrScreencopyFrameV1>, cursor: i32, output: &WlOutput, region: Option<(i32, i32, i32, i32)>, data_init: &mut DataInit<'_, State>) {
    let output = Output::from_resource(output);
    let full = output.as_ref().and_then(|o| state.source_size(&Source::Output(o.name())));
    let (Some(output), Some(full)) = (output, full) else {
        let obj = data_init.init(frame, FrameData { output: String::new(), region: None, cursor: false, size: (0, 0), used: Mutex::new(true) });
        obj.failed();
        return;
    };
    let region = match region {
        None => None,
        Some((x, y, w, h)) => match region_pixels((x, y, w, h), output.current_scale().fractional_scale(), (full.w, full.h)) {
            Some(r) => Some(r),
            None => {
                let obj = data_init.init(frame, FrameData { output: String::new(), region: None, cursor: false, size: (0, 0), used: Mutex::new(true) });
                obj.failed();
                return;
            }
        },
    };
    let size = region.map_or((full.w, full.h), |r| (r.size.w, r.size.h));
    let obj = data_init.init(frame, FrameData { output: output.name(), region, cursor: cursor != 0, size, used: Mutex::new(false) });
    obj.buffer(FORMAT, size.0 as u32, size.1 as u32, size.0 as u32 * 4);
    if obj.version() >= 3 {
        if let Some(code) = state.screencopy.dmabuf {
            obj.linux_dmabuf(code as u32, size.0 as u32, size.1 as u32);
        }
        obj.buffer_done();
    }
}

impl Dispatch2<ZwlrScreencopyManagerV1, State> for ManagerData {
    fn request(&self, state: &mut State, _: &Client, _: &ZwlrScreencopyManagerV1, request: zwlr_screencopy_manager_v1::Request, _: &DisplayHandle, data_init: &mut DataInit<'_, State>) {
        match request {
            zwlr_screencopy_manager_v1::Request::CaptureOutput { frame, overlay_cursor, output } => start(state, frame, overlay_cursor, &output, None, data_init),
            zwlr_screencopy_manager_v1::Request::CaptureOutputRegion { frame, overlay_cursor, output, x, y, width, height } => start(state, frame, overlay_cursor, &output, Some((x, y, width, height)), data_init),
            _ => {}
        }
    }

    fn destroyed(&self, state: &mut State, client: ClientId, _: &ZwlrScreencopyManagerV1) {
        state.screencopy.canvases.retain(|(c, _), _| *c != client);
    }
}

impl Dispatch2<ZwlrScreencopyFrameV1, State> for FrameData {
    fn request(&self, state: &mut State, _: &Client, resource: &ZwlrScreencopyFrameV1, request: zwlr_screencopy_frame_v1::Request, _: &DisplayHandle, _: &mut DataInit<'_, State>) {
        let (buffer, damage) = match request {
            zwlr_screencopy_frame_v1::Request::Copy { buffer } => (buffer, false),
            zwlr_screencopy_frame_v1::Request::CopyWithDamage { buffer } => (buffer, true),
            _ => return,
        };
        let mut used = self.used.lock().unwrap();
        if *used {
            resource.post_error(zwlr_screencopy_frame_v1::Error::AlreadyUsed, "the frame was copied already");
            return;
        }
        *used = true;
        let fits = match smithay::wayland::shm::with_buffer_contents(&buffer, |_, len, d| d.format == FORMAT && d.width == self.size.0 && d.height == self.size.1 && d.stride >= d.width * 4 && (d.offset + d.stride * d.height) as usize <= len) {
            Ok(fits) => fits,
            Err(_) => get_dmabuf(&buffer).is_ok_and(|d| dmabuf_fits(d.format().code, d.size().w, d.size().h, state.screencopy.dmabuf, self.size)),
        };
        if !fits {
            resource.post_error(zwlr_screencopy_frame_v1::Error::InvalidBuffer, "the buffer isn't the one asked for");
            return;
        }
        state.screencopy.waiting.push((resource.clone(), buffer, damage));
        state.queue_redraw();
    }

    fn destroyed(&self, state: &mut State, _: ClientId, resource: &ZwlrScreencopyFrameV1) {
        state.screencopy.waiting.retain(|(f, _, _)| f != resource);
    }
}

/// After each frame is drawn: fill the frames waiting, or keep those waiting for a change.
pub fn after_draw(state: &mut State, renderer: &mut GlesRenderer) {
    for (frame, buffer, with_damage) in std::mem::take(&mut state.screencopy.waiting) {
        if !frame.is_alive() {
            continue;
        }
        let Some(data) = frame.data::<FrameData>() else { continue };
        let Some(client) = frame.client() else { continue };
        let key = (client.id(), data.output.clone());
        let mut canvas = if with_damage { state.screencopy.canvases.remove(&key).unwrap_or(None) } else { None };
        let region = data.region;
        let source = Source::Output(data.output.clone());
        let written = if let Ok(dmabuf) = get_dmabuf(&buffer).cloned() {
            crate::capture::blit_back(state, renderer, &source, data.cursor, false, with_damage.then_some(&mut canvas), region, &dmabuf).map(Ok)
        } else {
            crate::capture::read_back(state, renderer, &source, data.cursor, false, with_damage.then_some(&mut canvas), |rgba, w, _| {
                with_buffer_contents_mut(&buffer, |ptr, len, d| {
                    let area = region.unwrap_or(Rectangle::from_size((d.width, d.height).into()));
                    if (d.offset + d.stride * d.height) as usize > len || area.loc.x + area.size.w > w {
                        return false;
                    }
                    // Safety: the rows written are inside the pool, checked above.
                    let out = unsafe { std::slice::from_raw_parts_mut(ptr.add(d.offset as usize), (d.stride * d.height) as usize) };
                    let row_len = area.size.w as usize * 4;
                    let src_rows = rgba.chunks_exact(w as usize * 4).skip(area.loc.y as usize).take(area.size.h as usize);
                    for (row, dst) in src_rows.zip(out.chunks_mut(d.stride as usize)) {
                        let row = &row[area.loc.x as usize * 4..][..row_len];
                        for (px, s) in dst[..row_len].as_chunks_mut::<4>().0.iter_mut().zip(row.as_chunks::<4>().0) {
                            *px = [s[2], s[1], s[0], 255];
                        }
                    }
                    true
                })
            })
        };
        match written {
            // Nothing changed for this program since its last copy: wait for something to.
            None if with_damage && state.output_named(&data.output).is_some() => {
                state.screencopy.canvases.insert(key, canvas);
                state.screencopy.waiting.push((frame, buffer, with_damage));
                continue;
            }
            Some(Ok(true)) => {
                frame.flags(zwlr_screencopy_frame_v1::Flags::empty());
                if with_damage && frame.version() >= 2 {
                    let damage = canvas.as_ref().map(|c| c.damage().to_vec()).unwrap_or_default();
                    for r in damage {
                        let r = match region {
                            Some(a) => match r.intersection(a) {
                                Some(i) => Rectangle::new(i.loc - a.loc, i.size),
                                None => continue,
                            },
                            None => r,
                        };
                        frame.damage(r.loc.x as u32, r.loc.y as u32, r.size.w as u32, r.size.h as u32);
                    }
                }
                let t = crate::capture::monotonic_now();
                frame.ready((t.as_secs() >> 32) as u32, t.as_secs() as u32, t.subsec_nanos());
                if with_damage {
                    state.screencopy.canvases.insert(key, canvas);
                }
            }
            _ => frame.failed(),
        }
    }
}

/// Whether a program's dmabuf is the frame offered: its format, and the size asked for.
fn dmabuf_fits(code: Fourcc, w: i32, h: i32, offered: Option<Fourcc>, size: (i32, i32)) -> bool {
    offered == Some(code) && (w, h) == size
}

/// The format to offer dmabuf frames in: one the renderer draws into, opaque first.
pub fn pick_dmabuf_format(renderable: impl IntoIterator<Item = Fourcc>) -> Option<Fourcc> {
    let codes: Vec<Fourcc> = renderable.into_iter().collect();
    [Fourcc::Xrgb8888, Fourcc::Argb8888].into_iter().find(|c| codes.contains(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dmabuf_frame_is_offered_in_a_format_the_renderer_draws() {
        assert_eq!(pick_dmabuf_format([Fourcc::Abgr8888, Fourcc::Argb8888, Fourcc::Xrgb8888]), Some(Fourcc::Xrgb8888));
        assert_eq!(pick_dmabuf_format([Fourcc::Argb8888]), Some(Fourcc::Argb8888));
        // Software drawing has no dmabufs: shared memory only.
        assert_eq!(pick_dmabuf_format([]), None);
        assert!(dmabuf_fits(Fourcc::Xrgb8888, 1920, 1080, Some(Fourcc::Xrgb8888), (1920, 1080)));
        assert!(!dmabuf_fits(Fourcc::Argb8888, 1920, 1080, Some(Fourcc::Xrgb8888), (1920, 1080)));
        assert!(!dmabuf_fits(Fourcc::Xrgb8888, 1280, 720, Some(Fourcc::Xrgb8888), (1920, 1080)));
        assert!(!dmabuf_fits(Fourcc::Xrgb8888, 1920, 1080, None, (1920, 1080)));
    }

    #[test]
    fn a_region_is_cut_to_the_display_in_its_pixels() {
        let r = |x, y, w, h| (x, y, w, h);
        assert_eq!(region_pixels(r(10, 20, 100, 50), 2.0, (2560, 1600)), Some(Rectangle::new((20, 40).into(), (200, 100).into())));
        assert_eq!(region_pixels(r(1200, 700, 200, 200), 1.0, (1280, 800)), Some(Rectangle::new((1200, 700).into(), (80, 100).into())));
        assert_eq!(region_pixels(r(2000, 0, 10, 10), 1.0, (1280, 800)), None);
    }

    #[test]
    fn a_region_of_any_numbers_is_cut_to_the_display_or_refused() {
        let all = Some(Rectangle::new((0, 0).into(), (1280, 800).into()));
        // Sizes below zero and of none: no region, where making one used to stop Softcore.
        for (w, h) in [(-5, -5), (0, 10), (10, 0), (i32::MIN, i32::MIN), (-1, i32::MAX)] {
            assert_eq!(region_pixels((0, 0, w, h), 1.0, (1280, 800)), None, "{w}x{h}");
        }
        // Corners and sizes whose sum is past what an i32 holds.
        assert_eq!(region_pixels((i32::MAX, i32::MAX, i32::MAX, i32::MAX), 2.0, (1280, 800)), None);
        assert_eq!(region_pixels((i32::MIN, i32::MIN, i32::MAX, i32::MAX), 1.5, (1280, 800)), None);
        assert_eq!(region_pixels((0, 0, i32::MAX, i32::MAX), 3.0, (1280, 800)), all);
        assert_eq!(region_pixels((-10, -10, i32::MAX, i32::MAX), 1.0, (1280, 800)), all);
        assert_eq!(region_pixels((1279, 799, i32::MAX, i32::MAX), 1.0, (1280, 800)), Some(Rectangle::new((1279, 799).into(), (1, 1).into())));
        assert_eq!(region_pixels((i32::MAX - 1, 0, 2, 1), 1.0, (1280, 800)), None);
    }
}
