//! A picture already drawn, moved on its way in or out: the card in it springs from a point,
//! unfolds from a side or comes into focus. It works on premultiplied four-byte pixels in either
//! byte order, so nothing is laid out or drawn again while it moves. It lives here because this
//! crate is optimised in debug builds too.

/// How the card moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    /// Grows from the origin and settles like a spring.
    Spring(Bounce),
    /// Is uncovered from the side it came from, with a soft line of light along the edge.
    Unfold,
    /// Comes into focus while growing a little.
    Focus,
}

/// How far a spring goes past its place before it settles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Bounce {
    /// A touch past.
    Soft,
    #[default]
    Medium,
    /// Well past, and back and forth before it rests.
    Bouncy,
}

/// The side the card comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Top,
    Bottom,
    Left,
    Right,
}

/// The card in a picture, in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Card {
    /// Left, top, right, bottom.
    pub rect: [f32; 4],
    /// Where it springs from.
    pub origin: [f32; 2],
    pub side: Side,
    /// Joined to a bar along `side`: it only stretches away from it, so the two stay one shape.
    pub joined: bool,
    /// Room round it for its shadow, in points: what moves with it.
    pub margin: f32,
    /// The rest of the picture stays as drawn (a card joining others): only the card's own
    /// room is cleared and moved.
    pub rest: bool,
    /// Pixels to a point.
    pub scale: f32,
    /// Its surface has no room past its size: a stronger spring bounces back off it instead.
    pub walled: bool,
    /// The accent, in the picture's byte order.
    pub glow: [u8; 3],
}

/// Room round a card that floats on its own, for its shadow, in points.
pub const SHADOW: f32 = 56.0;

/// How long it takes, in seconds, opening or closing.
pub fn seconds(how: Move, closing: bool) -> f32 {
    match (how, closing) {
        (_, true) => 0.18,
        (Move::Spring(Bounce::Soft), false) => 0.36,
        (Move::Spring(Bounce::Medium), false) => 0.44,
        (Move::Spring(Bounce::Bouncy), false) => 0.62,
        (Move::Unfold, false) => 0.26,
        (Move::Focus, false) => 0.28,
    }
}

fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

/// How far along a spring is, `t` of the way through its time: past 1 and back.
fn spring(t: f32, bounce: Bounce) -> f32 {
    let (damping, turn) = match bounce {
        Bounce::Soft => (6.0, 9.0),
        Bounce::Medium => (5.0, 11.0),
        Bounce::Bouncy => (4.8, 16.0),
    };
    1.0 - (-damping * t).exp() * (turn * t).cos()
}

/// The size of a springing card, as a part of its own.
fn sprung(p: f32, bounce: Bounce, walled: bool) -> f32 {
    let grow = 0.7 + 0.3 * spring(p, bounce);
    if walled && bounce != Bounce::Soft && grow > 1.0 { 2.0 - grow } else { grow }
}

/// The card with its shadow, in whole pixels, inside the picture.
fn region(card: &Card, w: usize, h: usize) -> [usize; 4] {
    let m = card.margin * card.scale;
    let [x0, y0, x1, y1] = card.rect;
    [((x0 - m).max(0.0) as usize).min(w), ((y0 - m).max(0.0) as usize).min(h), ((x1 + m).ceil().max(0.0) as usize).min(w), ((y1 + m).ceil().max(0.0) as usize).min(h)]
}

/// What is behind the card (a dim over the whole screen, or nothing): the pixel in the picture's
/// corner farthest from it.
fn backdrop(img: &[u8], w: usize, h: usize, card: &Card) -> [u8; 4] {
    let r = region(card, w, h);
    let x = if r[0] + r[2] < w { w.saturating_sub(1) } else { 0 };
    let y = if r[1] + r[3] < h { h.saturating_sub(1) } else { 0 };
    if x >= r[0] && x < r[2] && y >= r[1] && y < r[3] {
        return [0; 4];
    }
    let i = (y * w + x) * 4;
    img.get(i..i + 4).map_or([0; 4], |p| [p[0], p[1], p[2], p[3]])
}

/// Draw `img` (`w` by `h`) into `out`, the card `open` of the way in (0 gone, 1 as drawn).
/// Closing runs `open` back down.
pub fn compose(out: &mut [u8], img: &[u8], w: usize, h: usize, card: &Card, how: Move, open: f32) {
    if out.len() < w * h * 4 || img.len() < w * h * 4 {
        return;
    }
    let p = open.clamp(0.0, 1.0);
    if p >= 1.0 {
        out[..w * h * 4].copy_from_slice(&img[..w * h * 4]);
        return;
    }
    let e = ease_out(p);
    let (grow, alpha) = match how {
        // It fades in over the first 0.12 seconds, however long the spring takes.
        Move::Spring(bounce) => (sprung(p, bounce, card.walled), (p * seconds(how, false) / 0.12).min(1.0)),
        Move::Unfold => (1.0, (p * 4.0).min(1.0)),
        Move::Focus => (0.95 + 0.05 * e, e),
    };
    // The dim behind the card comes with it, and what the card adds to it is laid on top.
    let behind = if card.rest { [0; 4] } else { backdrop(img, w, h, card) };
    let under = behind.map(|c| (c as f32 * alpha) as u8);
    let r = region(card, w, h);
    if card.rest {
        out[..w * h * 4].copy_from_slice(&img[..w * h * 4]);
        for y in r[1]..r[3] {
            for px in out[(y * w + r[0]) * 4..(y * w + r[2]) * 4].as_chunks_mut::<4>().0 {
                *px = under;
            }
        }
    } else {
        for px in out[..w * h * 4].as_chunks_mut::<4>().0 {
            *px = under;
        }
    }
    if r[2] <= r[0] || r[3] <= r[1] || p <= 0.0 {
        return;
    }
    let upright = matches!(card.side, Side::Top | Side::Bottom);
    let (sx, sy) = match (card.joined, upright) {
        (false, _) => (grow, grow),
        (true, true) => (1.0, grow),
        (true, false) => (grow, 1.0),
    };
    let (rw, rh) = (r[2] - r[0], r[3] - r[1]);
    let mut src = Vec::with_capacity(rw * rh * 4);
    for y in r[1]..r[3] {
        src.extend_from_slice(&img[(y * w + r[0]) * 4..(y * w + r[2]) * 4]);
    }
    if how == Move::Focus {
        let radius = ((1.0 - e) * 12.0 * card.scale).round() as usize;
        blur(&mut src, rw, rh, radius);
    }
    // How deep into the card (from its side) is uncovered, and the soft edge of that.
    let [x0, y0, x1, y1] = card.rect;
    let depth = if upright { y1 - y0 } else { x1 - x0 };
    let feather = 22.0 * card.scale;
    let shown = e * (depth + card.margin * card.scale + feather);
    let into = |x: f32, y: f32| match card.side {
        Side::Top => y - y0,
        Side::Bottom => y1 - y,
        Side::Left => x - x0,
        Side::Right => x1 - x,
    };
    // Unfolding, what is uncovered slides the last few points out from the side.
    let slide = if how == Move::Unfold { (1.0 - e) * 10.0 * card.scale } else { 0.0 };
    let (ox, oy) = match card.side {
        Side::Top => (0.0, -slide),
        Side::Bottom => (0.0, slide),
        Side::Left => (-slide, 0.0),
        Side::Right => (slide, 0.0),
    };
    let [cx, cy] = card.origin;
    let to = |x: f32, c: f32, s: f32| c + (x - c) * s;
    let dx0 = (to(r[0] as f32, cx, sx) + ox).floor().max(0.0) as usize;
    let dx1 = ((to(r[2] as f32, cx, sx) + ox).ceil().max(0.0) as usize).min(w);
    let dy0 = (to(r[1] as f32, cy, sy) + oy).floor().max(0.0) as usize;
    let dy1 = ((to(r[3] as f32, cy, sy) + oy).ceil().max(0.0) as usize).min(h);
    // Among other cards it stays in its own room.
    let (dx0, dx1, dy0, dy1) = if card.rest { (dx0.max(r[0]), dx1.min(r[2]), dy0.max(r[1]), dy1.min(r[3])) } else { (dx0, dx1, dy0, dy1) };
    let at = |x: isize, y: isize| -> [u8; 4] {
        if x < 0 || y < 0 || x >= rw as isize || y >= rh as isize {
            return behind;
        }
        let i = (y as usize * rw + x as usize) * 4;
        [src[i], src[i + 1], src[i + 2], src[i + 3]]
    };
    let plain = sx == 1.0 && sy == 1.0 && ox == 0.0 && oy == 0.0;
    let a256 = (alpha * 256.0) as u32;
    for dy in dy0..dy1 {
        let fy = (dy as f32 + 0.5 - oy - cy) / sy + cy - 0.5 - r[1] as f32;
        for dx in dx0..dx1 {
            let fx = (dx as f32 + 0.5 - ox - cx) / sx + cx - 0.5 - r[0] as f32;
            let px = if plain {
                at(fx.round() as isize, fy.round() as isize)
            } else {
                let (ix, iy) = (fx.floor() as isize, fy.floor() as isize);
                let (tx, ty) = (((fx - ix as f32) * 256.0) as u32, ((fy - iy as f32) * 256.0) as u32);
                let (a, b, c, d) = (at(ix, iy), at(ix + 1, iy), at(ix, iy + 1), at(ix + 1, iy + 1));
                std::array::from_fn(|k| {
                    let top = a[k] as u32 * (256 - tx) + b[k] as u32 * tx;
                    let bottom = c[k] as u32 * (256 - tx) + d[k] as u32 * tx;
                    ((top * (256 - ty) + bottom * ty) >> 16) as u8
                })
            };
            let mut mix = a256;
            let mut light = 0.0;
            if how == Move::Unfold {
                let d = into(dx as f32 + 0.5, dy as f32 + 0.5);
                mix = (mix as f32 * ((shown - d) / feather).clamp(0.0, 1.0)) as u32;
                // Only on the card itself, along the edge being uncovered.
                if px[3] > 200 {
                    let near = 1.0 - ((shown - feather - d).abs() / feather).min(1.0);
                    light = near * near * (1.0 - e) * 1.2;
                }
            }
            let i = (dy * w + dx) * 4;
            let o = &mut out[i..i + 4];
            for k in 0..4 {
                o[k] = (under[k] as i32 + (((px[k] as i32 - behind[k] as i32) * mix as i32) >> 8)).clamp(0, 255) as u8;
            }
            if light > 0.0 {
                let l = light.min(0.45) * mix as f32 / 256.0;
                for k in 0..3 {
                    o[k] = (o[k] as f32 + (card.glow[k] as f32 - o[k] as f32) * l) as u8;
                    o[k] = o[k].min(o[3]);
                }
            }
        }
    }
}

/// Two passes of a box blur, across then down: close enough to soft focus.
fn blur(px: &mut [u8], w: usize, h: usize, radius: usize) {
    if radius == 0 || w == 0 || h == 0 {
        return;
    }
    let mut line = vec![[0u8; 4]; w.max(h)];
    for _ in 0..2 {
        for y in 0..h {
            box_line(px, y * w * 4, 4, w, radius, &mut line);
        }
        for x in 0..w {
            box_line(px, x * 4, w * 4, h, radius, &mut line);
        }
    }
}

fn box_line(px: &mut [u8], start: usize, step: usize, n: usize, radius: usize, line: &mut [[u8; 4]]) {
    for (i, v) in line.iter_mut().take(n).enumerate() {
        let at = start + i * step;
        v.copy_from_slice(&px[at..at + 4]);
    }
    let last = n as isize - 1;
    let get = |i: isize| line[i.clamp(0, last) as usize];
    let count = 2 * radius as u32 + 1;
    let r = radius as isize;
    let mut sum = [0u32; 4];
    for i in -r..=r {
        let v = get(i);
        for k in 0..4 {
            sum[k] += v[k] as u32;
        }
    }
    for i in 0..n {
        let at = start + i * step;
        for k in 0..4 {
            px[at + k] = (sum[k] / count) as u8;
        }
        let (add, drop) = (get(i as isize + r + 1), get(i as isize - r));
        for k in 0..4 {
            sum[k] = sum[k] + add[k] as u32 - drop[k] as u32;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: usize = 200;
    const H: usize = 200;

    fn picture(dim: u8) -> Vec<u8> {
        let mut img = [0, 0, 0, dim].repeat(W * H);
        for y in 60..120 {
            for x in 60..140 {
                img[(y * W + x) * 4..(y * W + x) * 4 + 4].copy_from_slice(&[10, 200, 30, 255]);
            }
        }
        img
    }

    fn card() -> Card {
        Card { rect: [60.0, 60.0, 140.0, 120.0], origin: [100.0, 60.0], side: Side::Top, joined: false, margin: SHADOW, rest: false, scale: 1.0, walled: false, glow: [255, 0, 0] }
    }

    fn covered(out: &[u8]) -> usize {
        out.as_chunks::<4>().0.iter().filter(|p| p[1] > 100).count()
    }

    #[test]
    fn open_is_the_picture_and_closed_is_empty() {
        for how in [Move::Spring(Bounce::Soft), Move::Spring(Bounce::Medium), Move::Spring(Bounce::Bouncy), Move::Unfold, Move::Focus] {
            let img = picture(0);
            let mut out = vec![7; img.len()];
            compose(&mut out, &img, W, H, &card(), how, 1.0);
            assert_eq!(out, img, "{how:?}");
            compose(&mut out, &img, W, H, &card(), how, 0.0);
            assert!(out.iter().all(|b| *b == 0), "{how:?}");
        }
    }

    #[test]
    fn spring_grows_and_unfold_uncovers_from_its_side() {
        let img = picture(0);
        let mut out = vec![0; img.len()];
        compose(&mut out, &img, W, H, &card(), Move::Spring(Bounce::Soft), 0.08);
        assert!(covered(&out) < covered(&img));
        compose(&mut out, &img, W, H, &card(), Move::Unfold, 0.15);
        let at = |x: usize, y: usize| out[(y * W + x) * 4 + 3];
        assert!(at(100, 65) > 0 && at(100, 118) == 0);
    }

    #[test]
    fn stronger_springs_go_further_past_and_wobble() {
        // The furthest past its size, and how often it crosses it, at each strength.
        let run = |bounce| {
            let sizes: Vec<f32> = (0..=100).map(|i| sprung(i as f32 / 100.0, bounce, false)).collect();
            let peak = sizes.iter().fold(0.0f32, |a, b| a.max(*b)) - 1.0;
            (peak, sizes.windows(2).filter(|w| (w[0] < 1.0) != (w[1] < 1.0)).count())
        };
        let (soft, medium, bouncy) = (run(Bounce::Soft), run(Bounce::Medium), run(Bounce::Bouncy));
        assert!(soft.0 > 0.03 && soft.0 < 0.06 && medium.0 > 0.06 && medium.0 < 0.09 && bouncy.0 > 0.11, "{soft:?} {medium:?} {bouncy:?}");
        assert!(bouncy.1 >= 4, "{bouncy:?}");
        for bounce in [Bounce::Soft, Bounce::Medium, Bounce::Bouncy] {
            assert!((sprung(1.0, bounce, false) - 1.0).abs() < 0.004, "{bounce:?}");
        }
        assert!((0..=100).all(|i| sprung(i as f32 / 100.0, Bounce::Bouncy, true) <= 1.0));
    }

    #[test]
    fn a_dim_behind_fades_with_it() {
        let img = picture(80);
        let mut out = vec![0; img.len()];
        compose(&mut out, &img, W, H, &card(), Move::Focus, 0.25);
        assert!(out[3] > 0 && out[3] < 80);
        // The same dim right beside the card, so no box shows round it.
        assert_eq!(out[(90 * W + 35) * 4 + 3], out[3]);
    }

    #[test]
    fn a_card_joining_others_leaves_them_be() {
        let mut img = picture(0);
        // Another card below the one coming in.
        for y in 150..190 {
            for x in 60..140 {
                img[(y * W + x) * 4..(y * W + x) * 4 + 4].copy_from_slice(&[200, 10, 30, 255]);
            }
        }
        let joining = Card { margin: 8.0, rest: true, ..card() };
        for how in [Move::Spring(Bounce::Soft), Move::Unfold, Move::Focus] {
            let mut out = vec![7; img.len()];
            compose(&mut out, &img, W, H, &joining, how, 0.3);
            for y in 150..190 {
                assert_eq!(out[(y * W + 100) * 4..(y * W + 100) * 4 + 4], [200, 10, 30, 255], "{how:?}");
            }
            assert!(out[(90 * W + 100) * 4 + 1] < 200, "{how:?}: the new card is on its way");
            compose(&mut out, &img, W, H, &joining, how, 0.0);
            assert_eq!(out[(90 * W + 100) * 4 + 3], 0, "{how:?}");
            assert_eq!(out[(170 * W + 100) * 4], 200, "{how:?}");
        }
    }
}
