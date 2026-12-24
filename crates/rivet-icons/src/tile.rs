//! The tile every app sits on: its shape, and its finish (how it's lit), in 128 units. Only
//! what every SVG reader draws is used, no filters, masks or clip paths, so GTK's, Qt's and
//! Rivet's own readers all show the same tile: a soft shadow is a few see-through copies of the
//! shape, a lit edge is a stroke inside it.

use crate::colors::{BLACK, Rgb, WHITE, hex, shade};
use crate::{Finish, Shape};

/// The tile's shape, its finish and the finish's strength (0 to 1), and the ink Retro draws in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub shape: Shape,
    pub finish: Finish,
    pub strength: f32,
    pub ink: Rgb,
}

/// What a tile is painted: its color and how solid it is, and a ring around it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Paint {
    pub fill: Rgb,
    pub opacity: f32,
    pub ring: Option<Rgb>,
}

impl Paint {
    pub fn solid(fill: Rgb) -> Paint {
        Paint { fill, opacity: 1.0, ring: None }
    }
}

/// A drawn tile: its SVG, and the square on it the artwork goes in.
pub struct Drawn {
    pub svg: String,
    pub x: f32,
    pub y: f32,
    pub side: f32,
}

impl Drawn {
    /// The square of `part` of the tile's side, at its middle.
    pub fn inner(&self, part: f32) -> (f32, f32, f32) {
        let s = self.side * part;
        (self.x + (self.side - s) / 2.0, self.y + (self.side - s) / 2.0, s)
    }
}

fn n(v: f32) -> String {
    let t = format!("{v:.2}");
    t.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// The shape as path data, filling the square of `side` at (`x`, `y`).
pub fn path(shape: Shape, x: f32, y: f32, side: f32) -> String {
    let h = side / 2.0;
    match shape {
        Shape::Circle => format!("M{} {}a{h2} {h2} 0 1 0 {d} 0a{h2} {h2} 0 1 0 -{d} 0z", n(x), n(y + h), h2 = n(h), d = n(side)),
        // A superellipse (exponent 4): each quarter one curve whose middle is where the
        // superellipse's is, and whose ends meet the straight edges' directions.
        Shape::Squircle => {
            let c = h * 0.09;
            let (r, b) = (x + side, y + side);
            format!(
                "M{} {}C{} {} {} {} {} {}C{} {} {} {} {} {}C{} {} {} {} {} {}C{} {} {} {} {} {}z",
                n(x + h),
                n(y),
                n(r - c),
                n(y),
                n(r),
                n(y + c),
                n(r),
                n(y + h),
                n(r),
                n(b - c),
                n(r - c),
                n(b),
                n(x + h),
                n(b),
                n(x + c),
                n(b),
                n(x),
                n(b - c),
                n(x),
                n(y + h),
                n(x),
                n(y + c),
                n(x + c),
                n(y),
                n(x + h),
                n(y),
            )
        }
        Shape::Block => format!("M{} {}h{}v{}h-{}z", n(x), n(y), n(side), n(side), n(side)),
        Shape::Rounded | Shape::Square => {
            let k = if shape == Shape::Rounded { 0.23 } else { 0.09 };
            let rr = side * k;
            let a = |dx: f32, dy: f32| format!("a{r} {r} 0 0 1 {} {}", n(dx), n(dy), r = n(rr));
            format!("M{} {}h{}{}v{}{}h-{}{}v-{}{}z", n(x + rr), n(y), n(side - 2.0 * rr), a(rr, rr), n(side - 2.0 * rr), a(-rr, rr), n(side - 2.0 * rr), a(-rr, -rr), n(side - 2.0 * rr), a(rr, -rr),)
        }
    }
}

/// A fill: the paint's color and opacity.
fn fill(c: &str, opacity: f32) -> String {
    if opacity >= 0.999 { format!("fill=\"{c}\"") } else { format!("fill=\"{c}\" fill-opacity=\"{}\"", n(opacity)) }
}

/// A vertical gradient from `top` to `bottom`, as a definition with this id.
pub fn gradient(id: &str, top: Rgb, bottom: Rgb, top_alpha: f32, bottom_alpha: f32) -> String {
    format!("<linearGradient id=\"{id}\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"{}\" stop-opacity=\"{}\"/><stop offset=\"1\" stop-color=\"{}\" stop-opacity=\"{}\"/></linearGradient>", hex(top), n(top_alpha), hex(bottom), n(bottom_alpha))
}

/// The square the tile takes for a finish, leaving room for what it casts.
fn place(finish: Finish, strength: f32) -> (f32, f32, f32) {
    match finish {
        Finish::Flat | Finish::Shaded | Finish::Rim | Finish::Bevel => (8.0, 8.0, 112.0),
        Finish::Raised => (10.0, 6.0, 108.0),
        Finish::Ink => {
            let o = 3.0 + 5.0 * strength;
            (8.0, 8.0, 112.0 - o)
        }
    }
}

/// A soft shadow under a shape: copies of it a little lower and larger, each faint.
fn soft_shadow(shape: Shape, x: f32, y: f32, side: f32, strength: f32) -> String {
    let mut out = String::new();
    for (i, grow) in [4.0f32, 2.5, 1.0].iter().enumerate() {
        let drop = 1.5 + i as f32 * 1.2;
        out.push_str(&format!("<path d=\"{}\" {}/>", path(shape, x - grow / 2.0, y + drop, side + grow), fill(&hex(BLACK), 0.05 + 0.08 * strength)));
    }
    out
}

/// Aged Beige's two-tone edges inside a shape: a band round its inside, light on the top and
/// left and dark on the bottom and right (one stroke, with a gradient that turns at the diagonal),
/// and a thin dark line round the whole. Gives its definitions and its drawing.
pub fn bevel(shape: Shape, x: f32, y: f32, side: f32, strength: f32, id: &str) -> (String, String) {
    let w = 4.0 + 4.0 * strength;
    let (lit, dim) = (0.55 + 0.3 * strength, 0.3 + 0.3 * strength);
    let defs = format!(
        "<linearGradient id=\"{id}b\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"1\"><stop offset=\"0\" stop-color=\"{white}\" stop-opacity=\"{}\"/><stop offset=\"0.5\" stop-color=\"{white}\" stop-opacity=\"{}\"/><stop offset=\"0.5\" stop-color=\"{black}\" stop-opacity=\"{}\"/><stop offset=\"1\" stop-color=\"{black}\" stop-opacity=\"{}\"/></linearGradient>",
        n(lit),
        n(lit),
        n(dim),
        n(dim),
        white = hex(WHITE),
        black = hex(BLACK),
    );
    let mut svg = format!("<path d=\"{}\" fill=\"none\" stroke=\"url(#{id}b)\" stroke-width=\"{}\"/>", path(shape, x + 2.0 + w / 2.0, y + 2.0 + w / 2.0, side - 4.0 - w), n(w));
    svg.push_str(&format!("<path d=\"{}\" fill=\"none\" stroke=\"{}\" stroke-opacity=\"0.75\" stroke-width=\"2\"/>", path(shape, x + 1.0, y + 1.0, side - 2.0), hex(BLACK)));
    (defs, svg)
}

/// The tile, with `id` making its definitions' ids unique in the icon.
pub fn draw(look: &Look, paint: &Paint, id: &str) -> Drawn {
    let k = look.strength.clamp(0.0, 1.0);
    let (x, y, side) = place(look.finish, k);
    let d = path(look.shape, x, y, side);
    let base = paint.fill;
    let mut defs = String::new();
    let mut svg = String::new();
    let body = match look.finish {
        Finish::Flat => fill(&hex(base), paint.opacity),
        Finish::Shaded => {
            defs.push_str(&gradient(&format!("{id}s"), shade(base, 0.22 * k), shade(base, -0.22 * k), paint.opacity, paint.opacity));
            format!("fill=\"url(#{id}s)\"")
        }
        Finish::Rim => {
            defs.push_str(&gradient(&format!("{id}s"), shade(base, 0.06 * k), shade(base, -0.06 * k), paint.opacity, paint.opacity));
            format!("fill=\"url(#{id}s)\"")
        }
        Finish::Raised => {
            svg.push_str(&soft_shadow(look.shape, x, y + 5.0, side, k));
            svg.push_str(&format!("<path d=\"{}\" {}/>", path(look.shape, x, y + 3.0 + 3.0 * k, side), fill(&hex(shade(base, -0.38)), paint.opacity.max(0.6))));
            defs.push_str(&gradient(&format!("{id}s"), shade(base, 0.18 * k), shade(base, -0.1 * k), paint.opacity, paint.opacity));
            format!("fill=\"url(#{id}s)\"")
        }
        Finish::Bevel => fill(&hex(base), paint.opacity),
        Finish::Ink => {
            let o = 3.0 + 5.0 * k;
            svg.push_str(&format!("<path d=\"{}\" fill=\"{}\"/>", path(look.shape, x + o, y + o, side), hex(look.ink)));
            fill(&hex(base), paint.opacity)
        }
    };
    svg.push_str(&format!("<path d=\"{d}\" {body}/>"));
    if let Some(ring) = paint.ring {
        let w = 5.0 + 3.0 * k;
        svg.push_str(&format!("<path d=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\"/>", path(look.shape, x + w / 2.0 + 3.0, y + w / 2.0 + 3.0, side - w - 6.0), hex(ring), n(w)));
    }
    match look.finish {
        // A lit edge: light along the top, fading down the sides, and a faint dark line round it.
        Finish::Rim => {
            defs.push_str(&gradient(&format!("{id}r"), WHITE, WHITE, 0.35 + 0.5 * k, 0.04));
            svg.push_str(&format!("<path d=\"{}\" fill=\"none\" stroke=\"url(#{id}r)\" stroke-width=\"{}\"/>", path(look.shape, x + 1.6, y + 1.6, side - 3.2), n(2.0 + 1.5 * k)));
            svg.push_str(&format!("<path d=\"{d}\" fill=\"none\" stroke=\"{}\" stroke-opacity=\"{}\" stroke-width=\"1\"/>", hex(BLACK), n(0.1 + 0.2 * k)));
        }
        Finish::Shaded | Finish::Raised => {
            defs.push_str(&gradient(&format!("{id}r"), WHITE, WHITE, 0.12 + 0.2 * k, 0.0));
            svg.push_str(&format!("<path d=\"{}\" fill=\"none\" stroke=\"url(#{id}r)\" stroke-width=\"1.5\"/>", path(look.shape, x + 0.75, y + 0.75, side - 1.5)));
        }
        Finish::Ink => {
            let w = 3.0 + 1.0 * k;
            svg.push_str(&format!("<path d=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\"/>", path(look.shape, x + w / 2.0, y + w / 2.0, side - w), hex(look.ink), n(w)));
        }
        Finish::Bevel => {
            let (d, b) = bevel(look.shape, x, y, side, k, id);
            defs.push_str(&d);
            svg.push_str(&b);
        }
        Finish::Flat => {}
    }
    let svg = if defs.is_empty() { svg } else { format!("<defs>{defs}</defs>{svg}") };
    Drawn { svg, x, y, side }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draws(svg: &str) -> bool {
        let doc = crate::svg::document(svg);
        let p = crate::svg::render(doc.as_bytes(), 64).expect("an SVG every reader takes");
        p.pixels().iter().any(|c| c.alpha() > 0)
    }

    #[test]
    fn every_shape_and_finish_draws() {
        for &shape in Shape::ALL {
            for &finish in Finish::ALL {
                let look = Look { shape, finish, strength: 0.5, ink: [0x1b, 0x1b, 0x1f] };
                let t = draw(&look, &Paint { fill: [0x35, 0x84, 0xe4], opacity: 1.0, ring: Some([200, 0, 0]) }, "t");
                assert!(draws(&t.svg), "{shape:?} {finish:?}");
                assert!(t.x >= 0.0 && t.y >= 0.0 && t.x + t.side <= 128.0 && t.y + t.side <= 128.0);
                assert!(!t.svg.contains("filter") && !t.svg.contains("clip-path") && !t.svg.contains("mask"));
            }
        }
    }
}
