use std::fmt;
use std::path::{Path, PathBuf};

use egui::{Color32, ColorImage};

use crate::Picture;

/// Comparing a picture with its reference, `DIR/NAME.png`.
///
/// - The same (within the tolerance): passes, and removes a `NAME.new.png` and `NAME.diff.png`
///   left by an earlier failure.
/// - Different: fails, and writes the new picture as `NAME.new.png` and the differences in red
///   over a faded reference as `NAME.diff.png` (in `SNAPSET_OUT` instead, when that's set).
/// - `SNAPSET_UPDATE=1`: a different picture becomes the reference, and passes.
/// - No reference yet: written, and passes, except in CI (`CI` set), where it fails.
#[derive(Clone, Debug)]
pub struct Check {
    name: String,
    dir: PathBuf,
    tolerance: u8,
    max_pixels: usize,
}

/// What a check found.
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    Same,
    /// There was no reference, and the picture became it.
    Created,
    /// The picture differed, and `SNAPSET_UPDATE` made it the reference.
    Updated,
    /// No reference, in CI.
    Missing {
        reference: PathBuf,
    },
    Differs(Difference),
}

/// How a picture differs from its reference.
#[derive(Clone, Debug, PartialEq)]
pub struct Difference {
    pub reference: PathBuf,
    /// Pixels whose largest channel difference is over the tolerance.
    pub pixels: usize,
    /// The largest channel difference anywhere, 0–255.
    pub largest: u8,
    /// The smallest box around the differing pixels: x, y, width, height.
    pub area: Option<[usize; 4]>,
    /// Said when the sizes or the fonts differ, which explain everything else.
    pub note: Option<String>,
    pub new: Option<PathBuf>,
    pub diff: Option<PathBuf>,
}

impl fmt::Display for Outcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Outcome::Same => write!(f, "same as the reference"),
            Outcome::Created => write!(f, "no reference yet, so this picture is it now"),
            Outcome::Updated => write!(f, "the reference was updated"),
            Outcome::Missing { reference } => write!(f, "no reference at {} (run the test with SNAPSET_UPDATE=1 and commit the picture)", reference.display()),
            Outcome::Differs(d) => {
                write!(f, "{} pixels differ from {} (largest difference {})", d.pixels, d.reference.display(), d.largest)?;
                if let Some([x, y, w, h]) = d.area {
                    write!(f, ", within {w}x{h} at {x},{y}")?;
                }
                if let Some(n) = &d.note {
                    write!(f, "; {n}")?;
                }
                if let Some(p) = &d.new {
                    write!(f, "\n  new picture: {}", p.display())?;
                }
                if let Some(p) = &d.diff {
                    write!(f, "\n  differences: {}", p.display())?;
                }
                write!(f, "\n  SNAPSET_UPDATE=1 makes the new picture the reference")
            }
        }
    }
}

fn on(var: &str) -> bool {
    std::env::var(var).is_ok_and(|v| !v.is_empty() && v != "0" && !v.eq_ignore_ascii_case("false") && !v.eq_ignore_ascii_case("no"))
}

impl Check {
    /// `name` may hold `/` for a subfolder. The folder is `tests/snapshots` in the crate being
    /// tested (`CARGO_MANIFEST_DIR`, else the current one); the [`crate::check!`] macro sets it
    /// from the calling crate at compile time.
    pub fn new(name: impl Into<String>) -> Check {
        let root = std::env::var_os("CARGO_MANIFEST_DIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
        Check { name: name.into(), dir: root.join("tests").join("snapshots"), tolerance: 0, max_pixels: 0 }
    }

    pub fn dir(mut self, dir: impl Into<PathBuf>) -> Check {
        self.dir = dir.into();
        self
    }

    /// How far a channel (0–255) may be off before a pixel counts as different. 0 by default:
    /// the renderer gives the same bytes everywhere.
    pub fn tolerance(mut self, t: u8) -> Check {
        self.tolerance = t;
        self
    }

    /// How many pixels may differ before the check fails. 0 by default.
    pub fn max_pixels(mut self, n: usize) -> Check {
        self.max_pixels = n;
        self
    }

    pub fn reference(&self) -> PathBuf {
        self.dir.join(format!("{}.png", self.name))
    }

    fn out(&self, suffix: &str) -> PathBuf {
        let file = format!("{}.{suffix}.png", self.name);
        match std::env::var_os("SNAPSET_OUT") {
            Some(d) if !d.is_empty() => PathBuf::from(d).join(file),
            _ => self.dir.join(file),
        }
    }

    /// Compare, writing and removing files as described on [`Check`].
    pub fn run(&self, picture: &Picture) -> Result<Outcome, String> {
        if self.name.is_empty() || self.name.split('/').any(|p| p.is_empty() || p == "." || p == "..") {
            return Err(format!("{:?} isn't a usable picture name", self.name));
        }
        let path = self.reference();
        let save = |p: &Path| picture.save(p).map_err(|e| format!("{}: {e}", p.display()));
        if !path.exists() {
            if on("CI") && !on("SNAPSET_UPDATE") {
                let _ = save(&self.out("new"));
                return Ok(Outcome::Missing { reference: path });
            }
            save(&path)?;
            return Ok(Outcome::Created);
        }
        let old = Picture::load(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let (new_path, diff_path) = (self.out("new"), self.out("diff"));
        let mut d = compare(&old.image, &picture.image, self.tolerance);
        if d.pixels <= self.max_pixels && d.note.is_none() {
            let _ = std::fs::remove_file(&new_path);
            let _ = std::fs::remove_file(&diff_path);
            return Ok(Outcome::Same);
        }
        if on("SNAPSET_UPDATE") {
            save(&path)?;
            let _ = std::fs::remove_file(&new_path);
            let _ = std::fs::remove_file(&diff_path);
            return Ok(Outcome::Updated);
        }
        if let (Some(a), Some(b)) = (&old.fonts, &picture.fonts)
            && a != b
        {
            let fonts = format!("the reference was drawn with fonts {a}, this picture with {b}");
            d.note = Some(d.note.map_or(fonts.clone(), |n| format!("{n}; {fonts}")));
        }
        save(&new_path)?;
        let diff = Picture { image: diff_image(&old.image, &picture.image, self.tolerance), fonts: None, scale: picture.scale };
        save_plain(&diff, &diff_path)?;
        d.reference = path;
        d.new = Some(new_path);
        d.diff = Some(diff_path);
        Ok(Outcome::Differs(d))
    }

    /// [`Check::run`], panicking when the picture differs or has no reference in CI.
    #[track_caller]
    pub fn assert(&self, picture: &Picture) {
        match self.run(picture) {
            Ok(o @ (Outcome::Same | Outcome::Updated | Outcome::Created)) => {
                if o != Outcome::Same {
                    eprintln!("snapset: {}: {o}", self.name);
                }
            }
            Ok(o) => panic!("snapset: {}: {o}", self.name),
            Err(e) => panic!("snapset: {}: {e}", self.name),
        }
    }
}

/// [`Check::new`] and [`Check::run`] with the defaults.
pub fn check_picture(name: &str, picture: &Picture) -> Result<Outcome, String> {
    Check::new(name).run(picture)
}

fn save_plain(p: &Picture, path: &Path) -> Result<(), String> {
    p.save(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn straight(c: Color32) -> [u8; 4] {
    c.to_srgba_unmultiplied()
}

fn delta(a: [u8; 4], b: [u8; 4]) -> u8 {
    (0..4).map(|k| a[k].abs_diff(b[k])).max().unwrap_or(0)
}

/// Pixels compared as a PNG holds them (straight alpha), so a picture read back compares equal.
fn compare(old: &ColorImage, new: &ColorImage, tolerance: u8) -> Difference {
    let mut d = Difference { reference: PathBuf::new(), pixels: 0, largest: 0, area: None, note: None, new: None, diff: None };
    if old.size != new.size {
        d.note = Some(format!("the picture is {}x{}, the reference {}x{}", new.size[0], new.size[1], old.size[0], old.size[1]));
    }
    let (w, h) = (old.size[0].min(new.size[0]), old.size[1].min(new.size[1]));
    let (mut lo, mut hi) = ([usize::MAX; 2], [0usize; 2]);
    for y in 0..h {
        for x in 0..w {
            let m = delta(straight(old.pixels[y * old.size[0] + x]), straight(new.pixels[y * new.size[0] + x]));
            d.largest = d.largest.max(m);
            if m > tolerance {
                d.pixels += 1;
                lo = [lo[0].min(x), lo[1].min(y)];
                hi = [hi[0].max(x), hi[1].max(y)];
            }
        }
    }
    // What only one of them covers differs too.
    let (ow, oh) = (old.size[0].max(new.size[0]), old.size[1].max(new.size[1]));
    d.pixels += ow * oh - w * h;
    if d.pixels > 0 {
        if ow * oh > w * h {
            (lo, hi) = ([lo[0].min(if oh > h { 0 } else { w }), lo[1].min(if ow > w { 0 } else { h })], [ow - 1, oh - 1]);
        }
        d.area = Some([lo[0], lo[1], hi[0] - lo[0] + 1, hi[1] - lo[1] + 1]);
    }
    d
}

/// The differing pixels in red over a faded grey copy of the reference.
fn diff_image(old: &ColorImage, new: &ColorImage, tolerance: u8) -> ColorImage {
    let (w, h) = (old.size[0].max(new.size[0]), old.size[1].max(new.size[1]));
    let at = |img: &ColorImage, x: usize, y: usize| (x < img.size[0] && y < img.size[1]).then(|| straight(img.pixels[y * img.size[0] + x]));
    let mut out = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            out.push(match (at(old, x, y), at(new, x, y)) {
                (Some(a), Some(b)) if delta(a, b) <= tolerance => {
                    let luma = (a[0] as u32 * 54 + a[1] as u32 * 183 + a[2] as u32 * 19) >> 8;
                    let g = (200 + luma * 55 / 255) as u8;
                    Color32::from_gray(g)
                }
                _ => Color32::from_rgb(230, 20, 60),
            });
        }
    }
    ColorImage::new([w, h], out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn img(size: [usize; 2], c: Color32) -> ColorImage {
        ColorImage::filled(size, c)
    }

    #[test]
    fn the_same_picture_has_no_differences() {
        let a = img([4, 3], Color32::from_rgb(10, 20, 30));
        let d = compare(&a, &a, 0);
        assert_eq!((d.pixels, d.largest, d.area, d.note), (0, 0, None, None));
    }

    #[test]
    fn differences_are_counted_and_boxed() {
        let a = img([8, 8], Color32::BLACK);
        let mut b = a.clone();
        b.pixels[2 * 8 + 3] = Color32::from_rgb(5, 0, 0);
        b.pixels[5 * 8 + 6] = Color32::from_rgb(0, 40, 0);
        let d = compare(&a, &b, 0);
        assert_eq!((d.pixels, d.largest, d.area), (2, 40, Some([3, 2, 4, 4])));
        // Within a tolerance of 5, only the green one.
        assert_eq!(compare(&a, &b, 5).pixels, 1);
    }

    #[test]
    fn a_different_size_is_said_and_counted() {
        let d = compare(&img([4, 4], Color32::BLACK), &img([5, 4], Color32::BLACK), 0);
        assert_eq!(d.pixels, 4);
        assert_eq!(d.area, Some([4, 0, 1, 4]));
        assert!(d.note.unwrap().contains("5x4"));
    }
}
