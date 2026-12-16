//! When Softcore draws in software (a virtual machine with no GPU), the windows' own damage is
//! checked against what really changed. Programs drawing with OpenGL in software, eframe's among
//! them, say all of their window changed every frame, even when the pointer only moved over
//! it: copying and drawing the whole window again then costs most of a frame. Each window's
//! last picture is kept, and its damage narrowed to the rectangle that differs from it.
//!
//! A window whose last frame came out the same as the one before (eframe draws one for every
//! move of the pointer over it) is sent its next frame callback a little later, `STILL`, so it
//! draws fewer frames for nothing. The first frame that changes brings it back to every frame.

use std::cell::RefCell;
use std::time::Duration;

use smithay::reexports::wayland_server::protocol::wl_shm;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::utils::{Buffer, Rectangle};
use smithay::wayland::compositor::{BufferAssignment, Damage, SurfaceAttributes, with_states};
use smithay::wayland::shm::with_buffer_contents;

/// How long a window whose last frame changed nothing waits for its next frame callback.
pub const STILL: Duration = Duration::from_millis(33);

/// A surface's last picture, as its rows of bytes, and its layout; and whether its last
/// frame was the same as the one before.
#[derive(Default)]
struct Last {
    bytes: Vec<u8>,
    layout: (i32, i32, i32, u32),
    still: bool,
}

/// Whether a surface's last frame was the same as the one before it, and it waits for a frame
/// callback.
pub fn still(surface: &WlSurface) -> bool {
    with_states(surface, |states| states.data_map.get::<RefCell<Last>>().is_some_and(|l| l.borrow().still) && !states.cached_state.get::<SurfaceAttributes>().current().frame_callbacks.is_empty())
}

/// Narrow the damage of a commit that brings a new buffer in shared memory. Call it before
/// the buffer is taken in.
pub fn narrow(surface: &WlSurface) {
    with_states(surface, |states| {
        let last = states.data_map.get_or_insert(|| RefCell::new(Last::default()));
        let mut last = last.borrow_mut();
        let mut attrs = states.cached_state.get::<SurfaceAttributes>();
        let attrs = attrs.current();
        let buffer = match &attrs.buffer {
            Some(BufferAssignment::NewBuffer(b)) => b.clone(),
            Some(BufferAssignment::Removed) => {
                *last = Last::default();
                return;
            }
            None => return,
        };
        let changed = with_buffer_contents(&buffer, |ptr, len, data| {
            let layout = (data.width, data.height, data.stride, data.format as u32);
            let size = (data.height * data.stride) as usize;
            if data.offset < 0 || data.offset as usize + size > len {
                return None;
            }
            let now = unsafe { std::slice::from_raw_parts(ptr.add(data.offset as usize), size) };
            if last.layout != layout || last.bytes.len() != size {
                last.layout = layout;
                last.bytes.clear();
                last.bytes.extend_from_slice(now);
                return None;
            }
            let per_pixel = if four_bytes(data.format) { 4 } else { 0 };
            Some(differs(&mut last.bytes, now, data.width, data.stride as usize, per_pixel))
        });
        last.still = matches!(changed, Ok(Some(None)));
        if let Ok(Some(changed)) = changed {
            // Nothing changed still counts as a change of a pixel: a commit with no damage
            // would have the whole buffer taken in again.
            attrs.damage = vec![Damage::Buffer(changed.unwrap_or_else(|| Rectangle::new((0, 0).into(), (1, 1).into())))];
        }
    });
}

fn four_bytes(format: wl_shm::Format) -> bool {
    matches!(format, wl_shm::Format::Argb8888 | wl_shm::Format::Xrgb8888 | wl_shm::Format::Abgr8888 | wl_shm::Format::Xbgr8888)
}

/// The rectangle where `now` differs from `last`, which is brought up to date. Rows are
/// `stride` bytes; with `per_pixel` 0 a changed row counts as changed across its width.
fn differs(last: &mut [u8], now: &[u8], width: i32, stride: usize, per_pixel: usize) -> Option<Rectangle<i32, Buffer>> {
    let (mut top, mut bottom, mut left, mut right) = (usize::MAX, 0, usize::MAX, 0);
    let row_bytes = if per_pixel > 0 { (width as usize * per_pixel).min(stride) } else { stride };
    for (y, (a, b)) in last.chunks_mut(stride).zip(now.chunks(stride)).enumerate() {
        let n = row_bytes.min(a.len()).min(b.len());
        let (a, b) = (&mut a[..n], &b[..n]);
        if a == b {
            continue;
        }
        top = top.min(y);
        bottom = y;
        let first = a.iter().zip(b).position(|(x, y)| x != y).unwrap_or(0);
        match first.checked_div(per_pixel) {
            Some(x) => {
                let end = a.len() - a.iter().rev().zip(b.iter().rev()).position(|(x, y)| x != y).unwrap_or(0);
                left = left.min(x);
                right = right.max(end.div_ceil(per_pixel));
            }
            None => (left, right) = (0, width as usize),
        }
        a.copy_from_slice(b);
    }
    (top != usize::MAX).then(|| Rectangle::new((left as i32, top as i32).into(), ((right - left) as i32, (bottom - top + 1) as i32).into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_changed_rectangle_is_damage() {
        let (w, h, stride) = (8, 6, 40);
        let mut last = vec![0u8; stride * h];
        let mut now = last.clone();
        // Pixels (2, 1) and (5, 3) change.
        now[stride + 2 * 4] = 9;
        now[3 * stride + 5 * 4 + 3] = 9;
        let r = differs(&mut last, &now, w, stride, 4).unwrap();
        assert_eq!(r, Rectangle::new((2, 1).into(), (4, 3).into()));
        assert_eq!(last, now);
        assert_eq!(differs(&mut last, &now, w, stride, 4), None);
    }

    #[test]
    fn padding_past_the_width_is_not_a_change() {
        let (w, stride) = (8, 40);
        let mut last = vec![0u8; stride * 2];
        let mut now = last.clone();
        now[stride - 1] = 1;
        assert_eq!(differs(&mut last, &now, w, stride, 4), None);
    }
}
