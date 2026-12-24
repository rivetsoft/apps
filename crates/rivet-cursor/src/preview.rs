//! A theme's cursors for a picker to show side by side. Themes pad their pictures very
//! differently (and some pictures aren't square), so a preview is sized by what's visible: every
//! theme's arrow comes out the same height, its other cursors in proportion, in the display's
//! own pixels.

use crate::{Image, Inner, Theme, draw};

/// What a picker asks for: a cursor's name and the other names a theme may have it under.
pub type Wanted<'a> = (&'a str, &'a [&'a str]);

/// Alpha from which a pixel is part of the shape; fainter ones are its shadow.
const SOLID: u8 = 128;
/// The size an SVG cursor is drawn at to measure it.
const MEASURE: u32 = 192;
/// How high an arrow is for its nominal size in most themes (Adwaita, Bibata, Breeze, DMZ): what
/// a theme with no arrow is sized by.
const ARROW_SHARE: f32 = 0.8;

impl Theme {
    /// The first frame of each wanted cursor, to be drawn one pixel to one of the display's: the
    /// theme's arrow `arrow` pixels high, and no cursor more than `max` pixels either way. The
    /// visible shape is in the middle of each picture. None for a cursor the theme hasn't.
    pub fn previews(&self, wanted: &[Wanted], arrow: u32, max: u32) -> Vec<Option<Image>> {
        let (arrow, max) = (arrow.max(1), max.max(arrow));
        match &self.inner {
            Inner::Rivet(skin) => svg_previews(wanted, arrow, max, skin.crisp, |n| draw::frames(n, skin)),
            Inner::Folder(f) => svg_previews(wanted, arrow, max, f.crisp, |n| f.frames(n)),
            Inner::System(t) => xcursor_previews(wanted, arrow, max, |n| std::fs::read(t.load_icon(n)?).ok()),
        }
    }
}

fn names<'a>((name, also): Wanted<'a>) -> impl Iterator<Item = &'a str> {
    std::iter::once(name).chain(also.iter().copied())
}

fn svg_previews(wanted: &[Wanted], arrow: u32, max: u32, crisp: bool, frames: impl Fn(&str) -> Option<(Vec<String>, (f32, f32), u32)>) -> Vec<Option<Image>> {
    let find = |w: Wanted| names(w).find_map(&frames).and_then(|(svgs, hot, _)| Some((svgs.into_iter().next()?, hot)));
    let measure = |svg: &str, hot: (f32, f32)| crate::render(svg, hot, MEASURE, crisp).and_then(|i| ink(&i)).map(|b| (b.width() as f32 / MEASURE as f32, b.height() as f32 / MEASURE as f32));
    // Pixels of the SVG's square for the arrow to come out `arrow` high.
    let side = find(("default", &["left_ptr"])).and_then(|(svg, hot)| measure(&svg, hot)).map_or(arrow as f32 / ARROW_SHARE, |(_, h)| arrow as f32 / h);
    wanted
        .iter()
        .map(|&w| {
            let (svg, hot) = find(w)?;
            let (fw, fh) = measure(&svg, hot)?;
            let px = side.min(max as f32 / fw.max(fh)).round().max(1.0) as u32;
            Some(centered(&crate::render(&svg, hot, px, crisp)?, arrow))
        })
        .collect()
}

/// [Theme::previews] for an Xcursor theme, whose files `file` reads by cursor name.
fn xcursor_previews(wanted: &[Wanted], arrow: u32, max: u32, file: impl Fn(&str) -> Option<Vec<u8>>) -> Vec<Option<Image>> {
    let load = |w: Wanted| names(w).find_map(|n| xcursor::parser::parse_xcursor(&file(n)?));
    let picture = |i: &xcursor::parser::Image| Image { width: i.width, height: i.height, pixels: i.pixels_rgba.clone(), hot: (i.xhot, i.yhot), scale: 1.0 };
    // The first frame of each nominal size's arrow, smallest first.
    let mut sizes: Vec<(u32, u32)> = Vec::new();
    let mut arrows = load(("default", &["left_ptr"])).unwrap_or_default();
    arrows.sort_by_key(|i| i.size);
    for i in &arrows {
        if sizes.last().is_none_or(|s| s.0 != i.size)
            && let Some(b) = ink(&picture(i))
        {
            sizes.push((i.size, b.height()));
        }
    }
    // The smallest size with an arrow at least as high as asked, else the biggest there is, and
    // what takes its arrow to that height. A theme with no arrow goes by its nominal size.
    let (nominal, arrow_at) = sizes.iter().find(|s| s.1 >= arrow).or(sizes.last()).map_or(((arrow as f32 / ARROW_SHARE).round() as u32, None), |&(n, h)| (n, Some(h)));
    // Pixels of the preview to one of a picture `size` nominally.
    let factor = |size: u32| match arrow_at {
        Some(h) => arrow as f32 * nominal as f32 / (h * size.max(1)) as f32,
        None => arrow as f32 / (ARROW_SHARE * size.max(1) as f32),
    };
    wanted
        .iter()
        .map(|&w| {
            let images = load(w)?;
            // The next size up, made smaller, else the biggest there is; of an animated cursor,
            // its first frame.
            let img = images.iter().filter(|i| i.size >= nominal).min_by_key(|i| i.size).or_else(|| images.iter().min_by_key(|i| std::cmp::Reverse(i.size)))?;
            let full = picture(img);
            let b = ink(&full)?;
            let factor = factor(img.size);
            let factor = factor.min(max as f32 / b.width().max(b.height()) as f32);
            Some(centered(&resample(&full, factor), arrow))
        })
        .collect()
}

/// A box of pixels, its right and bottom edges outside it.
#[derive(Clone, Copy, Debug)]
struct Bounds {
    left: u32,
    top: u32,
    right: u32,
    bottom: u32,
}

impl Bounds {
    fn width(self) -> u32 {
        self.right - self.left
    }

    fn height(self) -> u32 {
        self.bottom - self.top
    }
}

/// Where a picture's visible shape is.
fn ink(img: &Image) -> Option<Bounds> {
    let mut b: Option<Bounds> = None;
    for (i, p) in img.pixels.as_chunks::<4>().0.iter().enumerate() {
        if p[3] >= SOLID {
            let (x, y) = (i as u32 % img.width, i as u32 / img.width);
            let b = b.get_or_insert(Bounds { left: x, top: y, right: x + 1, bottom: y + 1 });
            (b.left, b.right, b.bottom) = (b.left.min(x), b.right.max(x + 1), y + 1);
        }
    }
    b
}

/// The picture cut or padded so its visible shape is in the middle, with room round it for the
/// shadow.
fn centered(img: &Image, arrow: u32) -> Image {
    let Some(b) = ink(img) else { return img.clone() };
    let room = (arrow / 6).max(2);
    let (width, height) = (b.width() + 2 * room, b.height() + 2 * room);
    let (dx, dy) = (b.left as i64 - room as i64, b.top as i64 - room as i64);
    let mut pixels = vec![0u8; (width * height * 4) as usize];
    for y in 0..height {
        for x in 0..width {
            let (sx, sy) = (x as i64 + dx, y as i64 + dy);
            if sx >= 0 && sy >= 0 && sx < img.width as i64 && sy < img.height as i64 {
                let (s, d) = (((sy as u32 * img.width + sx as u32) * 4) as usize, ((y * width + x) * 4) as usize);
                pixels[d..d + 4].copy_from_slice(&img.pixels[s..s + 4]);
            }
        }
    }
    let hot = ((img.hot.0 as i64 - dx).clamp(0, width as i64 - 1) as u32, (img.hot.1 as i64 - dy).clamp(0, height as i64 - 1) as u32);
    Image { width, height, pixels, hot, scale: img.scale }
}

/// A premultiplied picture `factor` times the size, each new pixel the average of what it covers.
fn resample(img: &Image, factor: f32) -> Image {
    let size = |v: u32| ((v as f32 * factor - 0.001).ceil() as u32).max(1);
    let (width, height) = (size(img.width), size(img.height));
    let step = 1.0 / factor;
    // The source pixels a new one covers along one side, and how much of each.
    let covers = |at: u32, len: u32| {
        let (from, to) = (at as f32 * step, (at + 1) as f32 * step);
        (from.floor() as u32..(to.ceil() as u32).min(len)).map(move |s| (s, (to.min(s as f32 + 1.0) - from.max(s as f32)).max(0.0)))
    };
    let mut pixels = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            let mut sum = [0.0f32; 4];
            for (sy, wy) in covers(y, img.height) {
                for (sx, wx) in covers(x, img.width) {
                    let s = ((sy * img.width + sx) * 4) as usize;
                    for c in 0..4 {
                        sum[c] += img.pixels[s + c] as f32 * wx * wy;
                    }
                }
            }
            pixels.extend(sum.map(|v| (v / (step * step)).round().min(255.0) as u8));
        }
    }
    let at = |v: u32, len: u32| ((v as f32 * factor) as u32).min(len - 1);
    Image { width, height, pixels, hot: (at(img.hot.0, width), at(img.hot.1, height)), scale: img.scale }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Look;

    const WANTED: [Wanted; 3] = [("default", &["left_ptr"]), ("text", &["xterm"]), ("wait", &["watch"])];

    fn high(i: &Image) -> u32 {
        ink(i).unwrap().height()
    }

    /// A solid `w`×`h` shape in the corner of a `side` square picture.
    fn block(side: u32, w: u32, h: u32) -> Image {
        let mut pixels = vec![0u8; (side * side * 4) as usize];
        for y in 0..h {
            for x in 0..w {
                pixels[((y * side + x) * 4) as usize..][..4].fill(255);
            }
        }
        Image { width: side, height: side, pixels, hot: (0, 0), scale: 1.0 }
    }

    #[test]
    fn every_look_has_the_same_arrow_at_every_scale() {
        for look in Look::ALL {
            for arrow in [24, 30, 48] {
                let got = Theme::rivet(look, [0xe6, 0x61, 0x00]).previews(&WANTED, arrow, arrow * 3 / 2);
                assert!(high(got[0].as_ref().unwrap()).abs_diff(arrow) <= 2, "{look:?} {arrow}");
                for i in got.into_iter().flatten() {
                    let b = ink(&i).unwrap();
                    assert!(b.width().max(b.height()) <= arrow * 3 / 2 + 1, "{look:?} {arrow}");
                }
            }
        }
    }

    #[test]
    fn padded_small_and_oblong_themes_come_out_alike() {
        // A padded theme with two sizes, one that fills its picture, and one small size only.
        let themes: [(&str, Vec<(u32, Image)>); 3] = [("padded", vec![(24, block(32, 10, 16)), (48, block(64, 20, 32))]), ("full", vec![(24, block(24, 16, 24))]), ("small", vec![(16, block(16, 8, 12))])];
        for (name, images) in &themes {
            let images: Vec<(u32, &Image, u32)> = images.iter().map(|(s, i)| (*s, i, 0)).collect();
            let bytes = crate::export::xcursor(&images);
            let got = xcursor_previews(&WANTED, 30, 45, |n| (n == "left_ptr").then(|| bytes.clone()));
            assert_eq!(high(got[0].as_ref().unwrap()), 30, "{name}");
            assert!(got[1].is_none(), "{name}");
        }
    }

    #[test]
    fn no_arrow_and_animated() {
        // No arrow: sized by the nominal size. A turning cursor: its first frame.
        let (first, second) = (block(24, 8, 16), block(24, 16, 16));
        let bytes = crate::export::xcursor(&[(24, &first, 50), (24, &second, 50)]);
        let got = xcursor_previews(&WANTED, 24, 36, |n| (n == "watch").then(|| bytes.clone()));
        assert!(got[0].is_none());
        let b = ink(got[2].as_ref().unwrap()).unwrap();
        assert_eq!((b.width(), b.height()), (10, 20));
    }

    #[test]
    fn scaling_down_averages() {
        let half = resample(&block(4, 2, 4), 0.5);
        assert_eq!((half.width, half.height), (2, 2));
        assert_eq!(&half.pixels[..8], &[255, 255, 255, 255, 0, 0, 0, 0]);
    }
}
