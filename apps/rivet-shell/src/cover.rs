//! Covers of what's playing, read off the frame thread: a picture file is decoded and sized on a
//! thread of its own, once for every surface, and kept in a small cache by bytes. Each cover
//! also gets a blurred copy (for the player card's background) and its tone, the color it
//! leans toward.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, LazyLock, Mutex};

use eframe::egui::{self, Color32};
use rivet_kit::mem::ByteCache;

/// The largest side a cover is kept at, in pixels.
const SIDE: u32 = 512;
/// The blurred copy's side: drawn stretched, its smooth sampling is the blur.
const BLUR: u32 = 24;
/// How many bytes of decoded covers are kept (about 10 at full size).
const BUDGET: usize = 12 * 1024 * 1024;

pub struct Decoded {
    pub image: egui::ColorImage,
    pub blur: egui::ColorImage,
    pub tone: Color32,
}

#[derive(Default)]
struct Store {
    done: Option<ByteCache<String, Option<Arc<Decoded>>>>,
    busy: HashSet<String>,
}

static STORE: LazyLock<Mutex<Store>> = LazyLock::new(Mutex::default);

/// The decoded cover, or None while it's being read (`wait`: read it here and now, for
/// screenshots). A file that can't be read is remembered as such.
fn decoded(path: &str, wait: bool) -> Option<Arc<Decoded>> {
    {
        let mut s = STORE.lock().ok()?;
        let s = &mut *s;
        let done = s.done.get_or_insert_with(|| ByteCache::new(BUDGET));
        if let Some(d) = done.get(&path.to_string()) {
            return d.clone();
        }
        if s.busy.contains(path) {
            return None;
        }
        s.busy.insert(path.to_string());
    }
    let read = |path: String| {
        let d = decode(std::path::Path::new(&path)).map(Arc::new);
        if let Ok(mut s) = STORE.lock() {
            s.busy.remove(&path);
            let bytes = d.as_ref().map_or(64, |d| (d.image.pixels.len() + d.blur.pixels.len()) * 4);
            s.done.get_or_insert_with(|| ByteCache::new(BUDGET)).insert(path, d.clone(), bytes);
        }
        d
    };
    if wait {
        return read(path.to_string());
    }
    let path = path.to_string();
    let _ = std::thread::Builder::new().name("rivet-shell cover".into()).spawn(move || read(path));
    None
}

pub fn decode(path: &std::path::Path) -> Option<Decoded> {
    let img = image::ImageReader::open(path).ok()?.with_guessed_format().ok()?.decode().ok()?;
    let img = if img.width() > SIDE || img.height() > SIDE { img.thumbnail(SIDE, SIDE) } else { img };
    let rgba = img.to_rgba8();
    let small = image::imageops::resize(&rgba, BLUR, BLUR, image::imageops::FilterType::Triangle);
    let blur = image::imageops::blur(&small, 2.5);
    let tone = tone(small.pixels().map(|p| p.0));
    let color = |w: u32, h: u32, raw: &[u8]| egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], raw);
    Some(Decoded { image: color(rgba.width(), rgba.height(), rgba.as_raw()), blur: color(BLUR, BLUR, blur.as_raw()), tone })
}

/// The color a picture leans toward: its pixels averaged, the vivid ones counting most, so a
/// gray picture with a red sun comes out red rather than gray.
pub fn tone(pixels: impl Iterator<Item = [u8; 4]>) -> Color32 {
    let (mut sum, mut weight) = ([0f32; 3], 0f32);
    for [r, g, b, a] in pixels {
        if a < 64 {
            continue;
        }
        let (mx, mn) = (r.max(g).max(b) as f32, r.min(g).min(b) as f32);
        let sat = if mx > 0.0 { (mx - mn) / mx } else { 0.0 };
        // Near black and near white say little about the picture's color.
        let light = mx / 255.0;
        let w = 0.05 + sat * sat * (1.0 - (light - 0.6).abs());
        sum[0] += r as f32 * w;
        sum[1] += g as f32 * w;
        sum[2] += b as f32 * w;
        weight += w;
    }
    if weight <= 0.0 {
        return Color32::from_gray(128); // check-app: allow (a cover with no colors: the neutral middle its tint starts from)
    }
    Color32::from_rgb((sum[0] / weight).round() as u8, (sum[1] / weight).round() as u8, (sum[2] / weight).round() as u8)
}

/// A cover ready to draw on one surface.
#[derive(Clone)]
pub struct Cover {
    pub tex: egui::TextureHandle,
    pub blur: egui::TextureHandle,
    pub tone: Color32,
}

/// One surface's textures for the covers it shows (the last few).
#[derive(Default)]
pub struct Covers {
    tex: HashMap<String, Cover>,
}

impl Covers {
    /// The cover at `path` on this surface; None while it's read (the surface is asked to draw
    /// again soon) or when it can't be.
    pub fn get(&mut self, ctx: &egui::Context, path: &str, wait: bool) -> Option<Cover> {
        if path.is_empty() {
            return None;
        }
        if let Some(c) = self.tex.get(path) {
            return Some(c.clone());
        }
        let Some(d) = decoded(path, wait) else {
            if STORE.lock().is_ok_and(|s| s.busy.contains(path)) {
                ctx.request_repaint_after(std::time::Duration::from_millis(60));
            }
            return None;
        };
        if self.tex.len() >= 4 {
            self.tex.clear();
        }
        let opts = egui::TextureOptions::LINEAR;
        let c = Cover { tex: ctx.load_texture(format!("cover:{path}"), d.image.clone(), opts), blur: ctx.load_texture(format!("cover-blur:{path}"), d.blur.clone(), opts), tone: d.tone };
        self.tex.insert(path.to_string(), c.clone());
        Some(c)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tone_follows_the_vivid_part() {
        // Mostly gray, with a red patch: red wins.
        let px = std::iter::repeat_n([120, 120, 120, 255], 90).chain(std::iter::repeat_n([220, 40, 30, 255], 10));
        let t = tone(px);
        assert!(t.r() > t.g() + 40 && t.r() > t.b() + 40, "{t:?}");
        // All gray: gray. Clear pixels don't count.
        assert_eq!(tone(std::iter::repeat_n([90, 90, 90, 255], 4).chain([[255, 0, 0, 0]])), Color32::from_gray(90));
        assert_eq!(tone(std::iter::empty()), Color32::from_gray(128));
    }

    #[test]
    fn covers_are_sized_cached_and_failures_remembered() {
        let dir = std::env::temp_dir().join(format!("rivet-shell-covers-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let big = dir.join("big.png");
        image::RgbaImage::from_pixel(1200, 600, image::Rgba([10, 120, 200, 255])).save(&big).unwrap();
        let d = decode(&big).unwrap();
        assert_eq!(d.image.size, [512, 256]);
        assert_eq!(d.blur.size, [BLUR as usize, BLUR as usize]);
        // Read once: the second time comes from the cache, the same decoding.
        let path = big.to_string_lossy().to_string();
        let a = decoded(&path, true).unwrap();
        let b = decoded(&path, false).unwrap();
        assert!(Arc::ptr_eq(&a, &b));
        // Not a picture: None, and not read again.
        let bad = dir.join("bad.png");
        std::fs::write(&bad, b"nope").unwrap();
        let bad = bad.to_string_lossy().to_string();
        assert!(decoded(&bad, true).is_none());
        assert!(STORE.lock().unwrap().done.as_mut().unwrap().get(&bad).is_some());
        // Off the frame thread: the first ask returns at once, and the picture comes later.
        let small = dir.join("small.png");
        image::RgbaImage::from_pixel(64, 64, image::Rgba([200, 30, 30, 255])).save(&small).unwrap();
        let small = small.to_string_lossy().to_string();
        let mut got = decoded(&small, false);
        for _ in 0..200 {
            if got.is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
            got = decoded(&small, false);
        }
        assert_eq!(got.unwrap().image.size, [64, 64]);
        let _ = std::fs::remove_dir_all(dir);
    }
}
