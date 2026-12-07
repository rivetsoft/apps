//! Pieces of a picture small enough to draw.
//!
//! A graphics card holds only so much in one texture, and until it reports its limit egui
//! assumes 2048. A full screen, several monitors side by side, or a HiDPI capture is often
//! larger than that, and sometimes larger than the card's real limit too. The picture is kept
//! whole for the crop and the saved file; only what is drawn is cut into pieces.

use eframe::egui::{self, Pos2, Rect};

use crate::paint::View;

/// One piece of a picture. `area` is the pixels it is responsible for; `tex` is what is copied
/// into its texture, a pixel wider where a neighbour exists, so filtering at the join samples
/// the real next pixel rather than a clamped edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    /// `[x0, y0, x1, y1)`, the pixels this piece draws.
    pub area: [usize; 4],
    /// `[x0, y0, x1, y1)`, including that apron. Neither edge is longer than the limit.
    pub tex: [usize; 4],
}

/// Split `size` into pieces whose textures fit in `side` × `side`. A picture that already
/// fits is one piece. An empty picture is no pieces.
pub fn pieces(size: [usize; 2], side: usize) -> Vec<Piece> {
    let side = side.max(1);
    let (w, h) = (size[0], size[1]);
    if w == 0 || h == 0 {
        return Vec::new();
    }
    if w <= side && h <= side {
        return vec![Piece { area: [0, 0, w, h], tex: [0, 0, w, h] }];
    }
    // A pixel of apron on each side, so the texture stays within the limit.
    let span = if side > 2 { side - 2 } else { side };
    let mut out = Vec::new();
    let mut y = 0;
    while y < h {
        let y1 = (y + span).min(h);
        let mut x = 0;
        while x < w {
            let x1 = (x + span).min(w);
            out.push(Piece { area: [x, y, x1, y1], tex: apron([x, y, x1, y1], size, side) });
            x = x1;
        }
        y = y1;
    }
    out
}

/// `area` plus a one-pixel apron of its neighbours, held to the picture and to `side`.
fn apron(area: [usize; 4], size: [usize; 2], side: usize) -> [usize; 4] {
    let [x0, y0, x1, y1] = area;
    let mut tex = [x0.saturating_sub(1), y0.saturating_sub(1), (x1 + 1).min(size[0]), (y1 + 1).min(size[1])];
    if tex[2] - tex[0] > side {
        tex[0] = x0;
        tex[2] = x1.min(x0 + side);
    }
    if tex[3] - tex[1] > side {
        tex[1] = y0;
        tex[3] = y1.min(y0 + side);
    }
    tex
}

/// Where the part of `piece` inside `crop` lands on screen, and which part of its texture
/// that is. None when the piece misses the crop.
pub fn place(piece: Piece, crop: Rect, view: View) -> Option<(Rect, Rect)> {
    let owned = Rect::from_min_max(Pos2::new(piece.area[0] as f32, piece.area[1] as f32), Pos2::new(piece.area[2] as f32, piece.area[3] as f32));
    let shown = owned.intersect(crop);
    if shown.width() < 0.5 || shown.height() < 0.5 {
        return None;
    }
    let tex = Rect::from_min_max(Pos2::new(piece.tex[0] as f32, piece.tex[1] as f32), Pos2::new(piece.tex[2] as f32, piece.tex[3] as f32));
    let uv = Rect::from_min_max(((shown.min - tex.min) / tex.size()).to_pos2(), ((shown.max - tex.min) / tex.size()).to_pos2());
    Some((view.rect(shown), uv))
}

/// Shrink `img` so neither side exceeds `side`, averaging the pixels that land in each output
/// pixel. A picture that already fits is returned as it was. Used for a blurred patch, which
/// is blocky already, so a smaller texture stretched over the same place still hides what was
/// under it.
pub fn fit(img: egui::ColorImage, side: usize) -> egui::ColorImage {
    let side = side.max(1);
    let [w, h] = img.size;
    if w <= side && h <= side || w == 0 || h == 0 {
        return img;
    }
    let scale = (side as f32 / w as f32).min(side as f32 / h as f32);
    let nw = ((w as f32 * scale).floor() as usize).clamp(1, side);
    let nh = ((h as f32 * scale).floor() as usize).clamp(1, side);
    let mut pixels = Vec::with_capacity(nw * nh);
    for y in 0..nh {
        let y0 = y * h / nh;
        let y1 = ((y + 1) * h / nh).max(y0 + 1).min(h);
        for x in 0..nw {
            let x0 = x * w / nw;
            let x1 = ((x + 1) * w / nw).max(x0 + 1).min(w);
            let mut sum = [0u32; 4];
            let mut n = 0u32;
            for row in y0..y1 {
                for p in &img.pixels[row * w + x0..row * w + x1] {
                    for (s, c) in sum.iter_mut().zip(p.to_array()) {
                        *s += c as u32;
                    }
                    n += 1;
                }
            }
            let n = n.max(1);
            pixels.push(egui::Color32::from_rgba_premultiplied((sum[0] / n) as u8, (sum[1] / n) as u8, (sum[2] / n) as u8, (sum[3] / n) as u8));
        }
    }
    egui::ColorImage::new([nw, nh], pixels)
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Color32, Pos2, Rect};

    #[test]
    fn a_picture_that_fits_is_one_piece() {
        let parts = pieces([1920, 1080], 2048);
        assert_eq!(parts, vec![Piece { area: [0, 0, 1920, 1080], tex: [0, 0, 1920, 1080] }]);
    }

    #[test]
    fn a_picture_bigger_than_the_texture_is_covered_exactly_once() {
        // Wider and taller than egui's default of 2048, and wider than many cards' 8192.
        let size = [9000, 4200];
        let side = 2048;
        let parts = pieces(size, side);
        assert!(parts.len() > 1, "a picture past the limit was not split");
        let mut covered = vec![0u8; size[0] * size[1]];
        for p in &parts {
            assert!(p.tex[2] - p.tex[0] <= side && p.tex[3] - p.tex[1] <= side, "a piece's texture is {p:?}, past {side}");
            assert!(p.area[0] >= p.tex[0] && p.area[1] >= p.tex[1] && p.area[2] <= p.tex[2] && p.area[3] <= p.tex[3]);
            for y in p.area[1]..p.area[3] {
                for x in p.area[0]..p.area[2] {
                    covered[y * size[0] + x] += 1;
                }
            }
        }
        assert!(covered.iter().all(|&n| n == 1), "a pixel was missed or drawn twice");
        // The same picture fits a card that allows 16384, so it is one piece there.
        assert_eq!(pieces(size, 16384).len(), 1);
    }

    #[test]
    fn a_crop_reads_the_piece_it_falls_in() {
        let parts = pieces([100, 40], 30);
        let crop = Rect::from_min_max(Pos2::new(90.0, 5.0), Pos2::new(100.0, 15.0));
        let view = View { origin: Pos2::new(10.0, 20.0), zoom: 2.0 };
        let hit: Vec<_> = parts.iter().filter_map(|p| place(*p, crop, view).map(|placed| (*p, placed))).collect();
        assert_eq!(hit.len(), 1, "the crop should fall in one piece, got {hit:?}");
        let (piece, (screen, uv)) = hit[0];
        assert_eq!(piece.area, [84, 0, 100, 28]);
        assert_eq!(screen, view.rect(crop));
        let tex = Rect::from_min_max(Pos2::new(piece.tex[0] as f32, piece.tex[1] as f32), Pos2::new(piece.tex[2] as f32, piece.tex[3] as f32));
        let expect = Rect::from_min_max(((crop.min - tex.min) / tex.size()).to_pos2(), ((crop.max - tex.min) / tex.size()).to_pos2());
        assert_eq!(uv, expect);
        // A piece on the far side of the picture is not drawn.
        assert!(place(parts[0], crop, view).is_none());
    }

    #[test]
    fn a_blur_past_the_limit_shrinks_and_one_that_fits_does_not() {
        let big = egui::ColorImage::filled([100, 40], Color32::from_rgb(200, 10, 10));
        let fitted = fit(big, 32);
        assert!(fitted.size[0] <= 32 && fitted.size[1] <= 32);
        assert!(fitted.pixels.iter().all(|p| p.r() > 190), "averaging a flat colour changed it");
        let small = egui::ColorImage::filled([10, 8], Color32::from_rgb(1, 2, 3));
        let same = fit(small.clone(), 32);
        assert_eq!(same.size, small.size);
        assert_eq!(same.pixels, small.pixels);
    }
}
