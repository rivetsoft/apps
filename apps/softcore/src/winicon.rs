//! A window's icon, for its title bar. What the window sends (xdg-toplevel-icon) comes
//! first: the icon it names, when the icon theme has it, else its own pixels. A window that
//! sends nothing gets the `Icon=` of its app id's desktop entry, else an icon named as its
//! app id is. Theme icons are looked up and drawn on a thread of their own, once each.
//!
//! A window's own pixels are copied the moment it sets the icon, one buffer of at most
//! [`LARGEST`] square, kept at most [`KEPT`] square, so a buffer it destroys or rewrites
//! later never matters. What it names is held to [`NAME_MAX`] bytes, the lookups waiting to
//! [`WAITING`], and what has been found to [`FOUND`], so a window that keeps naming new
//! icons can't grow Softcore's memory.

use std::collections::HashMap;
use std::path::Path;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

use eframe::egui::ColorImage;
use smithay::reexports::calloop::channel;
use smithay::reexports::wayland_protocols::xdg::shell::server::xdg_toplevel::XdgToplevel;
use smithay::reexports::wayland_server::Resource;
use smithay::reexports::wayland_server::backend::ObjectId;
use smithay::reexports::wayland_server::protocol::{wl_buffer::WlBuffer, wl_shm, wl_surface::WlSurface};
use smithay::wayland::compositor::with_states;
use smithay::wayland::shm::with_buffer_contents;
use smithay::wayland::xdg_toplevel_icon::{ToplevelIconCachedState, XdgToplevelIconHandler, XdgToplevelIconManager};

use crate::state::State;

/// The largest buffer of a window's own that is read.
const LARGEST: i32 = 512;
/// The size a window's own pixels are kept at: larger than any title bar draws them.
const KEPT: u32 = 128;
/// The longest icon name a window may give.
const NAME_MAX: usize = 255;
/// How many lookups may wait for the thread at once.
const WAITING: usize = 32;
/// How many lookups are remembered before they are all forgotten.
const FOUND: usize = 256;

/// An icon ready to draw, the same as another only when it is the same picture.
#[derive(Clone, Debug)]
pub struct Picture(pub Arc<ColorImage>);

impl PartialEq for Picture {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Want {
    /// An icon the window named.
    Named(String),
    /// The icon of the app with this app id.
    App(String),
}

type Key = (Want, u32);

#[derive(Default)]
pub struct Icons {
    /// None while it is being looked up; Some(None) when there is none.
    found: HashMap<Key, Option<Option<Picture>>>,
    waiting: usize,
    jobs: Option<Sender<(Key, u64)>>,
    /// Counts the times the desktop's look changed, for the thread to read the icon theme again.
    look: u64,
}

impl Icons {
    /// The desktop's look changed: its icon theme may have too.
    pub fn forget(&mut self) {
        self.look += 1;
        self.found.clear();
    }
}

/// The pixels a window gave with its last icons, by the buffers they came from, newest last.
#[derive(Default)]
struct Copied(Mutex<Vec<(Vec<ObjectId>, Option<Picture>)>>);

pub fn init(dh: &smithay::reexports::wayland_server::DisplayHandle) {
    XdgToplevelIconManager::new::<State>(dh).replace_icon_sizes([16, 32, 64]);
}

impl XdgToplevelIconHandler for State {
    // The icon takes effect at the window's next commit; its pixels are copied now, while its
    // buffers are certainly there.
    fn set_icon(&mut self, _toplevel: XdgToplevel, surface: WlSurface) {
        let buffers = with_states(&surface, |s| s.cached_state.get::<ToplevelIconCachedState>().pending().buffers().to_vec());
        if buffers.is_empty() {
            return;
        }
        let ids = buffers.iter().map(|(b, _)| b.id()).collect();
        let picture = copy(&buffers).map(|img| Picture(Arc::new(fit(img, KEPT))));
        with_states(&surface, |s| {
            let copied = s.data_map.get_or_insert_threadsafe(Copied::default);
            let mut v = copied.0.lock().unwrap_or_else(|e| e.into_inner());
            v.retain(|(i, _)| *i != ids);
            v.push((ids, picture));
            // The icon in effect and the one waiting for the commit.
            let extra = v.len().saturating_sub(2);
            v.drain(..extra);
        });
        self.queue_redraw();
    }
}

/// A window's icon `px` pixels square, once it is known.
pub fn of(state: &mut State, surface: &WlSurface, app_id: &str, px: u32) -> Option<Picture> {
    let (name, ids, own) = with_states(surface, |s| {
        let mut cached = s.cached_state.get::<ToplevelIconCachedState>();
        let icon = cached.current();
        let ids: Vec<ObjectId> = icon.buffers().iter().map(|(b, _)| b.id()).collect();
        let own = s.data_map.get::<Copied>().and_then(|c| c.0.lock().unwrap_or_else(|e| e.into_inner()).iter().rev().find(|(i, _)| *i == ids).and_then(|(_, p)| p.clone()));
        (icon.icon_name().map(str::to_string), ids, own)
    });
    if let Some(name) = name.filter(|n| is_name(n)) {
        match find(state, (Want::Named(name), px)) {
            None => return None,
            Some(Some(p)) => return Some(p),
            Some(None) => {}
        }
    }
    if !ids.is_empty()
        && let Some(p) = own
    {
        return Some(p);
    }
    find(state, (Want::App(app_id.to_string()), px)).flatten()
}

/// What is known of an icon, asking for it the first time. None while it is being looked
/// up, and while too many are.
fn find(state: &mut State, key: Key) -> Option<Option<Picture>> {
    if let Some(known) = state.icons.found.get(&key) {
        return known.clone();
    }
    if state.icons.waiting >= WAITING {
        return None;
    }
    if state.icons.found.len() >= FOUND {
        state.icons.found.retain(|_, v| v.is_none());
    }
    let look = state.icons.look;
    let asked = worker(state).is_some_and(|jobs| jobs.send((key.clone(), look)).is_ok());
    if asked {
        state.icons.waiting += 1;
    }
    state.icons.found.insert(key, (!asked).then_some(None));
    None
}

/// The thread that looks icons up, started the first time one is wanted.
fn worker(state: &mut State) -> Option<Sender<(Key, u64)>> {
    if state.icons.jobs.is_none() {
        let (done, back) = channel::channel::<(Key, Option<ColorImage>)>();
        let (jobs, todo) = std::sync::mpsc::channel::<(Key, u64)>();
        std::thread::Builder::new()
            .name("window-icons".into())
            .spawn(move || {
                // The icon theme, read again when the look has changed since.
                let mut theme: Option<(u64, rivet_look::icons::IconTheme)> = None;
                for ((want, px), look) in todo {
                    if theme.as_ref().is_none_or(|(l, _)| *l != look) {
                        theme = Some((look, rivet_look::icons::IconTheme::new(&rivet_look::icons::IconSet::System.theme_name())));
                    }
                    let img = theme.as_mut().and_then(|(_, t)| load(t, &want, px));
                    if done.send(((want, px), img)).is_err() {
                        return;
                    }
                }
            })
            .map_err(|e| tracing::warn!("couldn't start looking up window icons: {e}"))
            .ok()?;
        state
            .handle
            .insert_source(back, |event, _, state| {
                if let channel::Event::Msg((key, img)) = event {
                    state.icons.waiting = state.icons.waiting.saturating_sub(1);
                    state.icons.found.insert(key, Some(img.map(|i| Picture(Arc::new(i)))));
                    state.queue_redraw();
                }
            })
            .map_err(|e| tracing::warn!("couldn't hear back about window icons: {e}"))
            .ok()?;
        state.icons.jobs = Some(jobs);
    }
    state.icons.jobs.clone()
}

/// Whether a window's word can be an icon's name: never a path, so a window can't have
/// Softcore read a file of its choosing, and never a long one.
fn is_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= NAME_MAX && !name.contains('/')
}

fn load(theme: &mut rivet_look::icons::IconTheme, want: &Want, px: u32) -> Option<ColorImage> {
    let mut themed = |name: &str| {
        let (_, path) = theme.find(&[name], px)?;
        rivet_look::icons::load_image_file(&path, px)
    };
    match want {
        Want::Named(name) => themed(name),
        Want::App(app_id) => {
            let entry = rivet_xdg::launch::window_icon_name(app_id);
            entry.and_then(|i| if Path::new(&i).is_absolute() { rivet_look::icons::load_image_file(Path::new(&i), px) } else { themed(&i).filter(|_| is_name(&i)) }).or_else(|| if is_name(app_id) { themed(app_id) } else { None })
        }
    }
}

/// The pixels of the window's buffer that draws best at [`KEPT`], copied out of its memory.
fn copy(buffers: &[(WlBuffer, i32)]) -> Option<ColorImage> {
    let sizes: Vec<i32> = buffers.iter().map(|(b, _)| with_buffer_contents(b, |_, _, d| d.width).unwrap_or(0)).collect();
    let i = best(&sizes, KEPT)?;
    with_buffer_contents(&buffers[i].0, |ptr, len, d| {
        let alpha = match d.format {
            wl_shm::Format::Argb8888 => true,
            wl_shm::Format::Xrgb8888 => false,
            _ => return None,
        };
        let (offset, stride) = (usize::try_from(d.offset).ok()?, usize::try_from(d.stride).ok()?);
        let need = offset.checked_add(stride.checked_mul(usize::try_from(d.height).ok()?)?)?;
        if need > len || !(1..=LARGEST).contains(&d.width) || d.width != d.height {
            return None;
        }
        // Copied out, never borrowed: the window can write into its memory at any moment.
        let mut bytes = vec![0u8; need - offset];
        // Safety: the pool is mapped for `len` bytes while this runs, and `offset..need` lies inside it.
        unsafe { std::ptr::copy_nonoverlapping(ptr.add(offset), bytes.as_mut_ptr(), bytes.len()) };
        pixels(&bytes, 0, d.width, d.height, d.stride, alpha)
    })
    .ok()
    .flatten()
}

/// Which of a window's buffers to draw at `px`: the smallest that is large enough, else the
/// largest.
fn best(sizes: &[i32], px: u32) -> Option<usize> {
    let usable = sizes.iter().enumerate().filter(|(_, s)| (1..=LARGEST).contains(*s));
    usable.clone().filter(|(_, s)| **s >= px as i32).min_by_key(|(_, s)| **s).or_else(|| usable.max_by_key(|(_, s)| **s)).map(|(i, _)| i)
}

/// The picture in a buffer of premultiplied ARGB, or None when the bytes are too few for what
/// the window says is in them.
fn pixels(pool: &[u8], offset: i32, width: i32, height: i32, stride: i32, alpha: bool) -> Option<ColorImage> {
    if !(1..=LARGEST).contains(&width) || !(1..=LARGEST).contains(&height) {
        return None;
    }
    let (offset, stride) = (usize::try_from(offset).ok()?, usize::try_from(stride).ok()?);
    let row = width as usize * 4;
    if stride < row {
        return None;
    }
    let mut rgba = Vec::with_capacity(row * height as usize);
    for y in 0..height as usize {
        let start = offset.checked_add(y.checked_mul(stride)?)?;
        for p in pool.get(start..start.checked_add(row)?)?.as_chunks::<4>().0 {
            // Premultiplied: no channel brighter than its alpha, whatever the window sent.
            let a = if alpha { p[3] } else { 255 };
            rgba.extend_from_slice(&[p[2].min(a), p[1].min(a), p[0].min(a), a]);
        }
    }
    Some(ColorImage::from_rgba_premultiplied([width as usize, height as usize], &rgba))
}

/// `img` shrunk to `px` square when it is larger.
fn fit(img: ColorImage, px: u32) -> ColorImage {
    if img.size[0] <= px as usize {
        return img;
    }
    let raw: Vec<u8> = img.pixels.iter().flat_map(|c| c.to_array()).collect();
    let Some(full) = image::RgbaImage::from_raw(img.size[0] as u32, img.size[1] as u32, raw) else { return img };
    let small = image::imageops::resize(&full, px, px, image::imageops::FilterType::Triangle);
    ColorImage::from_rgba_premultiplied([px as usize, px as usize], small.as_raw())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_smallest_large_enough_buffer_is_drawn_else_the_largest() {
        assert_eq!(best(&[16, 256, 32], 20), Some(2));
        assert_eq!(best(&[16, 32], 64), Some(1));
        assert_eq!(best(&[0, 4096], 20), None);
    }

    #[test]
    fn a_buffer_is_read_as_argb_and_bad_ones_are_refused() {
        let pool = [3, 2, 1, 4];
        assert_eq!(pixels(&pool, 0, 1, 1, 4, true).unwrap().pixels[0].to_array(), [1, 2, 3, 4]);
        assert_eq!(pixels(&pool, 0, 1, 1, 4, false).unwrap().pixels[0].to_array(), [1, 2, 3, 255]);
        // Too few bytes, a negative offset, rows that overlap, and a size past the cap.
        assert!(pixels(&pool, 0, 2, 1, 8, true).is_none());
        assert!(pixels(&pool, -4, 1, 1, 4, true).is_none());
        assert!(pixels(&[0; 32], 0, 2, 2, 4, true).is_none());
        assert!(pixels(&[], 0, 4096, 4096, 16384, true).is_none());
    }

    #[test]
    fn channels_never_pass_their_alpha() {
        assert_eq!(pixels(&[255, 255, 255, 10], 0, 1, 1, 4, true).unwrap().pixels[0].to_array(), [10, 10, 10, 10]);
    }

    #[test]
    fn a_window_never_names_a_file_or_a_long_name() {
        assert!(is_name("firefox"));
        assert!(!is_name("/etc/passwd"));
        assert!(!is_name("../x"));
        assert!(!is_name(""));
        assert!(!is_name(&"a".repeat(NAME_MAX + 1)));
    }

    #[test]
    fn a_large_picture_is_kept_small() {
        let img = ColorImage::from_rgba_premultiplied([512, 512], &vec![255; 512 * 512 * 4]);
        assert_eq!(fit(img, KEPT).size, [KEPT as usize, KEPT as usize]);
    }
}
