//! A window's icon, for its title bar. What the window sends (xdg-toplevel-icon) comes
//! first: the icon it names, when the icon theme has it, else its own pixels. A window that
//! sends nothing gets the `Icon=` of its app id's desktop entry, else an icon named as its
//! app id is. Theme icons are looked up and drawn on a thread of their own, once each.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc::Sender;

use eframe::egui::ColorImage;
use smithay::reexports::calloop::channel;
use smithay::reexports::wayland_protocols::xdg::shell::server::xdg_toplevel::XdgToplevel;
use smithay::reexports::wayland_server::protocol::{wl_shm, wl_surface::WlSurface};
use smithay::wayland::compositor::with_states;
use smithay::wayland::shm::with_buffer_contents;
use smithay::wayland::xdg_toplevel_icon::{ToplevelIconCachedState, XdgToplevelIconHandler, XdgToplevelIconManager};

use crate::state::{State, Win};

/// The largest icon a window's own pixels are read at.
const LARGEST: i32 = 1024;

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
    jobs: Option<Sender<Key>>,
    /// The look they were found under, for another icon theme to be picked up.
    look: u64,
}

/// What a window sent of its own.
#[derive(Default)]
pub struct Sent {
    /// Counts the times it set an icon.
    rev: u32,
    /// Its pixels as last read, at a size.
    pixels: Option<(u32, u32, Option<Picture>)>,
}

pub fn init(dh: &smithay::reexports::wayland_server::DisplayHandle) {
    XdgToplevelIconManager::new::<State>(dh).replace_icon_sizes([16, 32, 64]);
}

impl XdgToplevelIconHandler for State {
    fn set_icon(&mut self, _toplevel: XdgToplevel, surface: WlSurface) {
        let Some(id) = self.win_for_surface(&surface) else { return };
        if let Some(w) = self.wins.get_mut(&id) {
            w.icon.rev += 1;
            self.queue_redraw();
        }
    }
}

/// A window's icon `px` pixels square, once it is known.
pub fn of(state: &mut State, win: &mut Win, app_id: &str, px: u32) -> Option<Picture> {
    let surface = win.window.toplevel()?.wl_surface().clone();
    let (name, buffers) = with_states(&surface, |s| {
        let mut cached = s.cached_state.get::<ToplevelIconCachedState>();
        let icon = cached.current();
        (icon.icon_name().map(str::to_string), icon.buffers().to_vec())
    });
    if let Some(name) = name.filter(|n| is_name(n)) {
        match find(state, (Want::Named(name), px)) {
            None => return None,
            Some(Some(p)) => return Some(p),
            Some(None) => {}
        }
    }
    if !buffers.is_empty() {
        if win.icon.pixels.as_ref().is_none_or(|(rev, at, _)| (*rev, *at) != (win.icon.rev, px)) {
            let sizes: Vec<i32> = buffers.iter().map(|(b, _)| with_buffer_contents(b, |_, _, d| d.width).unwrap_or(0)).collect();
            let picture = best(&sizes, px).and_then(|i| {
                with_buffer_contents(&buffers[i].0, |ptr, len, d| {
                    // Safety: the pool is mapped for `len` bytes while this runs.
                    let pool = unsafe { std::slice::from_raw_parts(ptr, len) };
                    let alpha = match d.format {
                        wl_shm::Format::Argb8888 => true,
                        wl_shm::Format::Xrgb8888 => false,
                        _ => return None,
                    };
                    pixels(pool, d.offset, d.width, d.height, d.stride, alpha)
                })
                .ok()
                .flatten()
                .map(|img| Picture(Arc::new(fit(img, px))))
            });
            win.icon.pixels = Some((win.icon.rev, px, picture));
        }
        if let Some((_, _, Some(p))) = &win.icon.pixels {
            return Some(p.clone());
        }
    }
    find(state, (Want::App(app_id.to_string()), px)).flatten()
}

/// What is known of an icon, asking for it the first time.
fn find(state: &mut State, key: Key) -> Option<Option<Picture>> {
    if state.icons.look != state.ui.look_count {
        state.icons.look = state.ui.look_count;
        state.icons.found.clear();
    }
    if let Some(known) = state.icons.found.get(&key) {
        return known.clone();
    }
    let asked = worker(state).is_some_and(|jobs| jobs.send(key.clone()).is_ok());
    state.icons.found.insert(key, (!asked).then_some(None));
    None
}

/// The thread that looks icons up, started the first time one is wanted.
fn worker(state: &mut State) -> Option<Sender<Key>> {
    if state.icons.jobs.is_none() {
        let (done, back) = channel::channel::<(Key, Option<ColorImage>)>();
        let (jobs, todo) = std::sync::mpsc::channel::<Key>();
        std::thread::Builder::new()
            .name("window-icons".into())
            .spawn(move || {
                for (want, px) in todo {
                    let img = load(&want, px);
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
/// Softcore read a file of its choosing.
fn is_name(name: &str) -> bool {
    !name.is_empty() && !name.contains('/')
}

fn load(want: &Want, px: u32) -> Option<ColorImage> {
    let theme = rivet_look::icons::IconSet::System.theme_name();
    let mut themes = rivet_look::icons::IconTheme::new(&theme);
    let mut themed = |name: &str| {
        let (_, path) = themes.find(&[name], px)?;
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

/// Which of a window's buffers to draw at `px`: the smallest that is large enough, else the
/// largest.
fn best(sizes: &[i32], px: u32) -> Option<usize> {
    let usable = sizes.iter().enumerate().filter(|(_, s)| (1..=LARGEST).contains(*s));
    usable.clone().filter(|(_, s)| **s >= px as i32).min_by_key(|(_, s)| **s).or_else(|| usable.max_by_key(|(_, s)| **s)).map(|(i, _)| i)
}

/// The picture in a buffer of premultiplied ARGB, or None when the pool is too small for what
/// the window says is in it.
fn pixels(pool: &[u8], offset: i32, width: i32, height: i32, stride: i32, alpha: bool) -> Option<ColorImage> {
    if !(1..=LARGEST).contains(&width) || !(1..=LARGEST).contains(&height) {
        return None;
    }
    let (offset, stride) = (usize::try_from(offset).ok()?, usize::try_from(stride).ok()?);
    let row = width as usize * 4;
    let mut rgba = Vec::with_capacity(row * height as usize);
    for y in 0..height as usize {
        let start = offset.checked_add(y.checked_mul(stride)?)?;
        for p in pool.get(start..start.checked_add(row)?)?.as_chunks::<4>().0 {
            rgba.extend_from_slice(&[p[2], p[1], p[0], if alpha { p[3] } else { 255 }]);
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
        assert_eq!(best(&[16, 64, 32], 20), Some(2));
        assert_eq!(best(&[16, 32], 64), Some(1));
        assert_eq!(best(&[0, 4096], 20), None);
    }

    #[test]
    fn a_buffer_is_read_as_argb_and_a_short_pool_is_refused() {
        let pool = [3, 2, 1, 4];
        assert_eq!(pixels(&pool, 0, 1, 1, 4, true).unwrap().pixels[0].to_array(), [1, 2, 3, 4]);
        assert_eq!(pixels(&pool, 0, 1, 1, 4, false).unwrap().pixels[0].to_array(), [1, 2, 3, 255]);
        assert!(pixels(&pool, 0, 2, 1, 8, true).is_none());
        assert!(pixels(&pool, -4, 1, 1, 4, true).is_none());
    }

    #[test]
    fn a_window_never_names_a_file() {
        assert!(is_name("firefox"));
        assert!(!is_name("/etc/passwd"));
        assert!(!is_name("../x"));
        assert!(!is_name(""));
    }
}
