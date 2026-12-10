//! Rivet's icon family: one source per icon (crates/rivet-look/icons, a 24 grid with a tone, a
//! line and a solid layer), drawn for the size and the style it's asked for. Modern is a thin
//! line with a second tone in the accent; Retro is a heavier line with a halftone screen where
//! Modern has its tone. The shapes never change between styles: a style is a [`Treatment`].
//!
//! Every line is snapped to the pixel grid at the size it's drawn, every corner between two
//! straight edges is rounded, and every end gets a small rounded cap, so no source draws an arc
//! for a corner. Construction rules and the checker: plans/icons.md and
//! utilities/lib/check-icons.py.

use eframe::egui::{self, Color32, Pos2, Rect, Vec2};
use resvg::tiny_skia::{self as sk, FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, PathSegment, Pixmap, Point, Transform};
use resvg::usvg;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

include!(concat!(env!("OUT_DIR"), "/icon_set.rs"));

impl Icon {
    /// The icon standing in for a built-in key (`s:back`) or a freedesktop icon name (`edit-copy`),
    /// if one does.
    pub fn for_key(key: &str) -> Option<Icon> {
        Icon::ALL.into_iter().find(|i| i.aliases().contains(&key))
    }

    /// The icon by its name.
    pub fn named(name: &str) -> Option<Icon> {
        Icon::ALL.into_iter().find(|i| i.name() == name)
    }
}

/// How the second tone is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tone {
    /// The accent at this share at rest, and at that share on an active item (as the selected
    /// tile tints it).
    Flat { rest: f32, active: f32 },
    /// A halftone screen in the line's color: dots on a grid turned 45°, `pitch` pixels apart and
    /// `fill` full (1 is touching). Left out below `from` pixels, where a few dots are noise.
    Dots { pitch: f32, fill: f32, from: f32 },
}

/// A hard shadow under small icons, one pixel down and right.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shadow {
    None,
    Ink,
    Accent,
}

/// Retro's line and shadow at 16 px, kept as one setting.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Small {
    pub line: f32,
    pub shadow: Shadow,
}

/// Retro at 16 px: a 1.5 px line over a 1 px accent shadow (Aaron, 2026-12-10).
pub const RETRO_SMALL: Small = Small { line: 1.5, shadow: Shadow::Accent };

/// What a style does to the shapes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Treatment {
    /// The line in pixels at 16, 24 and 48 (between them it's interpolated; past 48 it grows).
    pub line: [f32; 3],
    /// The radius of every end and outside corner, as a share of half the line.
    pub cap: f32,
    /// How far along each edge a corner is rounded, in grid units (a 24 grid).
    pub round: f32,
    pub tone: Tone,
    /// A hard shadow under icons up to 16 px.
    pub shadow: Shadow,
}

/// Modern: a 1 px line at 16 and 24, flowing corners, and the accent as the second tone.
pub const MODERN: Treatment = Treatment { line: [1.0, 1.0, 2.0], cap: 0.5, round: 4.0, tone: Tone::Flat { rest: 0.30, active: 0.65 }, shadow: Shadow::None };

/// Retro: the same shapes in a heavier ink line with the website's dot screen.
pub const RETRO: Treatment = Treatment { line: [RETRO_SMALL.line, 3.0, 4.5], cap: 0.5, round: 4.0, tone: Tone::Dots { pitch: 3.5, fill: 0.6, from: 20.0 }, shadow: RETRO_SMALL.shadow };

/// The treatment for the look in use.
pub fn treatment() -> &'static Treatment {
    if crate::theme::retro() { &RETRO } else { &MODERN }
}

impl Treatment {
    /// The line for an icon `px` pixels across.
    pub fn line_at(&self, px: f32) -> f32 {
        let [a, b, c] = self.line;
        if px <= 16.0 {
            a * px / 16.0
        } else if px <= 24.0 {
            a + (b - a) * (px - 16.0) / 8.0
        } else if px <= 48.0 {
            b + (c - b) * (px - 24.0) / 24.0
        } else {
            c * px / 48.0
        }
    }
}

// ---------------------------------------------------------------- sources

#[derive(Clone, Copy, PartialEq)]
enum Layer {
    Line,
    Tone,
    Solid,
}

struct Source {
    grid: f32,
    parts: Vec<(Layer, Path)>,
}

fn parse(svg: &str) -> Source {
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default()).expect("an icon source that parses (utilities/lib/check-icons.py)");
    let mut parts = Vec::new();
    fn walk(g: &usvg::Group, out: &mut Vec<(Layer, Path)>) {
        for n in g.children() {
            match n {
                usvg::Node::Group(g) => walk(g, out),
                usvg::Node::Path(p) => {
                    let Some(data) = p.data().clone().transform(p.abs_transform()) else { continue };
                    if p.stroke().is_some() {
                        out.push((Layer::Line, data));
                    } else if let Some(f) = p.fill() {
                        let tone = matches!(f.paint(), usvg::Paint::Color(c) if (c.red, c.green, c.blue) == (0, 0, 255));
                        out.push((if tone { Layer::Tone } else { Layer::Solid }, data));
                    }
                }
                _ => {}
            }
        }
    }
    walk(tree.root(), &mut parts);
    Source { grid: tree.size().width(), parts }
}

// ---------------------------------------------------------------- drawing to masks

fn snap_val(v: f32, o: f32) -> f32 {
    (v - o).round() + o
}

enum Seg {
    Line,
    Quad(Point),
    Cubic(Point, Point),
}

struct Contour {
    nodes: Vec<Point>,
    segs: Vec<Seg>,
    closed: bool,
}

fn contours(path: &Path) -> Vec<Contour> {
    let mut out: Vec<Contour> = Vec::new();
    for s in path.segments() {
        match s {
            PathSegment::MoveTo(p) => out.push(Contour { nodes: vec![p], segs: Vec::new(), closed: false }),
            PathSegment::LineTo(p) => {
                if let Some(c) = out.last_mut() {
                    c.nodes.push(p);
                    c.segs.push(Seg::Line);
                }
            }
            PathSegment::QuadTo(a, p) => {
                if let Some(c) = out.last_mut() {
                    c.nodes.push(p);
                    c.segs.push(Seg::Quad(a));
                }
            }
            PathSegment::CubicTo(a, b, p) => {
                if let Some(c) = out.last_mut() {
                    c.nodes.push(p);
                    c.segs.push(Seg::Cubic(a, b));
                }
            }
            PathSegment::Close => {
                if let Some(c) = out.last_mut() {
                    c.closed = true;
                }
            }
        }
    }
    out
}

/// Move the ends of straight horizontal and vertical edges, and the free ends of open lines,
/// onto the pixel grid (half pixels for a line an odd number of pixels wide), carrying curve
/// handles with their ends.
fn snap(path: &Path, o: f32) -> Path {
    let mut pb = PathBuilder::new();
    for c in contours(path) {
        let n = c.nodes.len();
        let mut d = vec![(0.0f32, 0.0f32); n];
        let mut fx = vec![false; n];
        let mut fy = vec![false; n];
        let mut edge = |i: usize, j: usize| {
            let (a, b) = (c.nodes[i], c.nodes[j]);
            if (a.x - b.x).abs() < 0.01 {
                let x = snap_val(a.x, o);
                d[i].0 = x - a.x;
                d[j].0 = x - b.x;
                fx[i] = true;
                fx[j] = true;
            }
            if (a.y - b.y).abs() < 0.01 {
                let y = snap_val(a.y, o);
                d[i].1 = y - a.y;
                d[j].1 = y - b.y;
                fy[i] = true;
                fy[j] = true;
            }
        };
        for (k, s) in c.segs.iter().enumerate() {
            if matches!(s, Seg::Line) {
                edge(k, k + 1);
            }
        }
        if c.closed && n > 1 {
            edge(n - 1, 0);
        }
        if !c.closed {
            for i in [0, n - 1] {
                if !fx[i] {
                    d[i].0 = snap_val(c.nodes[i].x, o) - c.nodes[i].x;
                }
                if !fy[i] {
                    d[i].1 = snap_val(c.nodes[i].y, o) - c.nodes[i].y;
                }
            }
        }
        let mv = |p: Point, dd: (f32, f32)| Point::from_xy(p.x + dd.0, p.y + dd.1);
        pb.move_to(c.nodes[0].x + d[0].0, c.nodes[0].y + d[0].1);
        for (k, s) in c.segs.iter().enumerate() {
            let p = mv(c.nodes[k + 1], d[k + 1]);
            match s {
                Seg::Line => pb.line_to(p.x, p.y),
                Seg::Quad(a) => {
                    let a = mv(*a, ((d[k].0 + d[k + 1].0) / 2.0, (d[k].1 + d[k + 1].1) / 2.0));
                    pb.quad_to(a.x, a.y, p.x, p.y)
                }
                Seg::Cubic(a, b) => {
                    let (a, b) = (mv(*a, d[k]), mv(*b, d[k + 1]));
                    pb.cubic_to(a.x, a.y, b.x, b.y, p.x, p.y)
                }
            }
        }
        if c.closed {
            pb.close();
        }
    }
    pb.finish().unwrap_or_else(|| path.clone())
}

/// Round each corner where two straight edges meet: cut it `d` along both edges (at most 0.3
/// of either) and join the cuts with a curve through the corner.
fn round_corners(path: &Path, d: f32) -> Path {
    if d <= 0.0 {
        return path.clone();
    }
    let mut pb = PathBuilder::new();
    for mut c in contours(path) {
        if c.closed {
            let (a, b) = (c.nodes[0], *c.nodes.last().unwrap());
            if (a.x - b.x).abs() > 0.001 || (a.y - b.y).abs() > 0.001 {
                c.nodes.push(a);
                c.segs.push(Seg::Line);
            }
        }
        let n = c.segs.len();
        if n == 0 {
            continue;
        }
        let len = |i: usize| (c.nodes[i + 1].x - c.nodes[i].x).hypot(c.nodes[i + 1].y - c.nodes[i].y);
        let lerp = |a: Point, b: Point, t: f32| Point::from_xy(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
        let corner = |k: usize| -> Option<(Point, Point, Point)> {
            let k2 = if k + 1 < n {
                k + 1
            } else if c.closed {
                0
            } else {
                return None;
            };
            if !matches!(c.segs[k], Seg::Line) || !matches!(c.segs[k2], Seg::Line) {
                return None;
            }
            let (l1, l2) = (len(k), len(k2));
            if l1 < 0.01 || l2 < 0.01 {
                return None;
            }
            let (a, v, b) = (c.nodes[k], c.nodes[k + 1], c.nodes[k2 + 1]);
            let cross = ((v.x - a.x) / l1) * ((b.y - v.y) / l2) - ((v.y - a.y) / l1) * ((b.x - v.x) / l2);
            if cross.abs() < 0.02 {
                return None;
            }
            let dd = d.min(l1 * 0.3).min(l2 * 0.3);
            Some((lerp(v, a, dd / l1), v, lerp(v, b, dd / l2)))
        };
        let corners: Vec<_> = (0..n).map(corner).collect();
        let start = if c.closed { corners[n - 1].map(|k| k.2).unwrap_or(c.nodes[0]) } else { c.nodes[0] };
        pb.move_to(start.x, start.y);
        for k in 0..n {
            let end = c.nodes[k + 1];
            match &c.segs[k] {
                Seg::Line => match corners[k] {
                    Some((a, v, b)) => {
                        pb.line_to(a.x, a.y);
                        pb.quad_to(v.x, v.y, b.x, b.y);
                    }
                    None => pb.line_to(end.x, end.y),
                },
                Seg::Quad(q) => pb.quad_to(q.x, q.y, end.x, end.y),
                Seg::Cubic(a, b) => pb.cubic_to(a.x, a.y, b.x, b.y, end.x, end.y),
            }
        }
        if c.closed {
            pb.close();
        }
    }
    pb.finish().unwrap_or_else(|| path.clone())
}

fn white() -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color_rgba8(255, 255, 255, 255);
    p.anti_alias = true;
    p
}

/// A line `w` wide whose corners and ends are rounded by `r`: stroked `w - 2r`, square-capped,
/// then grown by `r` all round.
fn stroke(pm: &mut Pixmap, path: &Path, w: f32, r: f32) {
    let r = r.min(w / 2.0);
    let inner = w - 2.0 * r;
    if inner <= 0.01 {
        let s = sk::Stroke { width: w, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() };
        pm.stroke_path(path, &white(), &s, Transform::identity(), None);
        return;
    }
    let s = sk::Stroke { width: inner, line_cap: LineCap::Square, line_join: LineJoin::Round, ..Default::default() };
    let Some(outline) = path.stroke(&s, 1.0) else { return };
    // The outline and its growth filled as one path, so where they overlap is covered once.
    let mut pb = PathBuilder::new();
    pb.push_path(&outline);
    if r > 0.01 {
        let grow = sk::Stroke { width: 2.0 * r, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() };
        if let Some(g) = outline.stroke(&grow, 1.0) {
            pb.push_path(&g);
        }
    }
    if let Some(all) = pb.finish() {
        pm.fill_path(&all, &white(), FillRule::Winding, Transform::identity(), None);
    }
}

fn dots(pitch: f32, fill: f32, x: f32, y: f32) -> f32 {
    let (u, v) = ((x + y) * std::f32::consts::FRAC_1_SQRT_2, (x - y) * std::f32::consts::FRAC_1_SQRT_2);
    let fu = u / pitch - (u / pitch).round();
    let fv = v / pitch - (v / pitch).round();
    let d = (fu * fu + fv * fv).sqrt() * pitch;
    (fill * pitch * 0.5 - d + 0.5).clamp(0.0, 1.0)
}

/// One icon drawn at a size: white masks, `px` square, coverage per pixel.
pub struct Masks {
    pub px: u32,
    pub line: Vec<u8>,
    pub tone: Vec<u8>,
    pub solid: Vec<u8>,
    pub shadow: Vec<u8>,
}

/// Draw `icon` `px` pixels across with `t`. `scale` is the screen's pixels per point: the
/// treatment's sizes are in points, so a 16 point icon on a doubled screen keeps 16's weight.
pub fn masks(icon: Icon, px: u32, scale: f32, t: &Treatment) -> Masks {
    let src = parse(icon.source());
    let k = px as f32 / src.grid;
    let pt = px as f32 / scale;
    let w = t.line_at(pt) * scale;
    let o = if (w.round() as i32) % 2 == 1 { 0.5 } else { 0.0 };
    let mut pms: Vec<Pixmap> = (0..3).map(|_| Pixmap::new(px, px).unwrap()).collect();
    for (layer, path) in &src.parts {
        let Some(p) = path.clone().transform(Transform::from_scale(k, k)) else { continue };
        let p = round_corners(&snap(&p, o), t.round * k);
        match layer {
            Layer::Line => stroke(&mut pms[0], &p, w, t.cap * w / 2.0),
            Layer::Tone => pms[1].fill_path(&p, &white(), FillRule::EvenOdd, Transform::identity(), None),
            Layer::Solid => pms[2].fill_path(&p, &white(), FillRule::Winding, Transform::identity(), None),
        }
    }
    let alpha = |pm: &Pixmap| -> Vec<u8> { pm.data().chunks(4).map(|p| p[3]).collect() };
    let (line, mut tone, solid) = (alpha(&pms[0]), alpha(&pms[1]), alpha(&pms[2]));
    if let Tone::Dots { pitch, fill, from } = t.tone {
        if pt < from {
            tone.iter_mut().for_each(|a| *a = 0);
        } else {
            let pitch = pitch * scale * if pt >= 40.0 { 1.5 } else { 1.0 };
            for (i, a) in tone.iter_mut().enumerate() {
                let (x, y) = ((i as u32 % px) as f32 + 0.5, (i as u32 / px) as f32 + 0.5);
                *a = (*a as f32 * dots(pitch, fill, x, y)).round() as u8;
            }
        }
    }
    let mut shadow = vec![0u8; line.len()];
    if t.shadow != Shadow::None && pt <= 16.5 {
        let s = scale.round().max(1.0) as usize;
        let n = px as usize;
        for y in s..n {
            for x in s..n {
                let i = (y - s) * n + (x - s);
                shadow[y * n + x] = line[i].max(solid[i]);
            }
        }
    }
    Masks { px, line, tone, solid, shadow }
}

fn image(px: u32, a: &[u8]) -> egui::ColorImage {
    egui::ColorImage::new([px as usize, px as usize], a.iter().map(|&v| Color32::from_rgba_premultiplied(v, v, v, v)).collect())
}

// ---------------------------------------------------------------- textures

#[derive(Clone, Default)]
struct Drawn {
    line: Option<egui::TextureHandle>,
    tone: Option<egui::TextureHandle>,
    solid: Option<egui::TextureHandle>,
    shadow: Option<egui::TextureHandle>,
    /// Line and solid as one mask, for an icon handed out as a texture.
    both: Option<egui::TextureHandle>,
}

/// An icon, its size in pixels, the screen's scale (its bits) and whether it's Retro.
type Key = (Icon, u32, u32, bool);

#[derive(Clone, Default)]
struct Cache {
    drawn: Arc<Mutex<HashMap<Key, Drawn>>>,
    /// The layers under a texture handed out by [`texture`], by the texture's id.
    under: Arc<Mutex<HashMap<egui::TextureId, Drawn>>>,
}

fn cache(ctx: &egui::Context) -> Cache {
    ctx.data_mut(|d| d.get_temp_mut_or_default::<Cache>(egui::Id::unique("rivet-look::icon")).clone())
}

fn drawn(ctx: &egui::Context, icon: Icon, px: u32) -> Drawn {
    let retro = crate::theme::retro();
    let c = cache(ctx);
    let scale = ctx.pixels_per_point();
    let key = (icon, px, scale.to_bits(), retro);
    if let Some(d) = c.drawn.lock().unwrap().get(&key) {
        return d.clone();
    }
    let t = if retro { &RETRO } else { &MODERN };
    let m = masks(icon, px, scale, t);
    let style = if retro { "retro" } else { "modern" };
    let load = |layer: &str, a: &[u8]| a.iter().any(|&v| v > 0).then(|| ctx.load_texture(format!("icon:{}:{px}:{scale}:{style}:{layer}", icon.name()), image(px, a), egui::TextureOptions::NEAREST));
    let both: Vec<u8> = m.line.iter().zip(&m.solid).map(|(a, b)| (*a).max(*b)).collect();
    let d = Drawn { line: load("line", &m.line), tone: load("tone", &m.tone), solid: load("solid", &m.solid), shadow: load("shadow", &m.shadow), both: load("both", &both) };
    if let Some(b) = &d.both {
        c.under.lock().unwrap().insert(b.id(), d.clone());
    }
    c.drawn.lock().unwrap().insert(key, d.clone());
    d
}

/// The accent the second tone is drawn in.
fn accent(v: &egui::Visuals) -> Color32 {
    v.selection.bg_fill
}

/// The color a tone layer is drawn in, for a line in `color`.
pub fn tone_color(v: &egui::Visuals, color: Color32, active: bool) -> Color32 {
    match treatment().tone {
        Tone::Flat { rest, active: on } => accent(v).gamma_multiply(if active { on } else { rest }),
        Tone::Dots { .. } => color,
    }
}

/// Paint `icon` as big as fits in `r` (square, centered, on whole pixels), its line in `color`.
/// `active`: it's on a selected or pressed item, which strengthens Modern's second tone.
pub fn paint(p: &egui::Painter, r: Rect, icon: Icon, color: Color32, active: bool) {
    let ctx = p.ctx();
    let ppp = ctx.pixels_per_point();
    let side = r.width().min(r.height());
    let px = (side * ppp).round().max(1.0) as u32;
    let size = px as f32 / ppp;
    let min = r.center() - Vec2::splat(size / 2.0);
    let min = Pos2::new((min.x * ppp).round() / ppp, (min.y * ppp).round() / ppp);
    let rect = Rect::from_min_size(min, Vec2::splat(size));
    let d = drawn(ctx, icon, px);
    paint_under(p, &d, rect, color, active);
    for t in [&d.solid, &d.line].into_iter().flatten() {
        p.image(t.id(), rect, UV, color);
    }
}

const UV: Rect = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));

/// The shadow and the second tone, which go under the line.
fn paint_under(p: &egui::Painter, d: &Drawn, rect: Rect, color: Color32, active: bool) {
    let v = p.ctx().global_style().visuals.clone();
    let fade = color.a() as f32 / 255.0;
    // A faded icon (a button that can't be pressed) is flat, as Retro's faded buttons are.
    if let Some(t) = d.shadow.as_ref().filter(|_| fade > 0.99) {
        let s = match treatment().shadow {
            Shadow::Accent if !active => accent(&v),
            _ => crate::theme::retro_ink(&v),
        };
        p.image(t.id(), rect, UV, s.gamma_multiply(fade));
    }
    if let Some(t) = &d.tone {
        p.image(t.id(), rect, UV, tone_color(&v, color, active).gamma_multiply(fade));
    }
}

/// Lay out `icon` `size` points square in `ui`, in the text color.
pub fn show(ui: &mut egui::Ui, icon: Icon, size: f32) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
    paint(ui.painter(), r, icon, ui.visuals().text_color(), false);
    resp
}

/// `icon` as one white texture (line and solid) `px` pixels across, to tint like any symbolic
/// icon; its tone is kept beside it for [`paint_tone`].
pub fn texture(ctx: &egui::Context, icon: Icon, px: u32) -> Option<egui::TextureHandle> {
    drawn(ctx, icon, px).both
}

/// Paint what goes under a texture from [`texture`] into `r`, before the texture: its second
/// tone, and Retro's shadow at small sizes. Nothing for any other texture.
pub fn paint_tone(p: &egui::Painter, tex: egui::TextureId, r: Rect, color: Color32, active: bool) {
    let under = cache(p.ctx()).under.lock().unwrap().get(&tex).cloned();
    if let Some(d) = under {
        paint_under(p, &d, r, color, active);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn covered(a: &[u8]) -> usize {
        a.iter().filter(|&&v| v > 0).count()
    }

    #[test]
    fn every_icon_draws_at_every_size_in_both_styles() {
        for icon in Icon::ALL {
            for px in [16, 24, 32, 48] {
                for t in [&MODERN, &RETRO] {
                    let m = masks(icon, px, 1.0, t);
                    assert!(covered(&m.line) + covered(&m.solid) > 0, "{} draws nothing at {px}", icon.name());
                }
            }
        }
    }

    #[test]
    fn names_are_unique_and_found_again() {
        for icon in Icon::ALL {
            assert_eq!(Icon::named(icon.name()), Some(icon));
            assert!(!icon.label().is_empty());
        }
    }

    #[test]
    fn a_one_pixel_line_is_crisp() {
        // A vertical edge of the folder at 24 px, 1 px wide: every pixel of the line on its
        // straight run is fully covered or not at all.
        let m = masks(Icon::Menu, 24, 1.0, &MODERN);
        let row: Vec<u8> = (0..24).map(|x| m.line[12 * 24 + x]).collect();
        assert!(row.iter().filter(|&&v| v == 255).count() >= 14, "{row:?}");
        let col: Vec<u8> = (0..24).map(|y| m.line[y * 24 + 12]).collect();
        assert!(col.iter().all(|&v| v == 0 || v == 255), "{col:?}");
    }

    #[test]
    fn retro_is_heavier_and_screens_its_tone() {
        let modern = masks(Icon::Folder, 24, 1.0, &MODERN);
        let retro = masks(Icon::Folder, 24, 1.0, &RETRO);
        assert!(covered(&retro.line) > covered(&modern.line));
        assert!(covered(&retro.tone) < covered(&modern.tone));
        let small = masks(Icon::Folder, 16, 1.0, &RETRO);
        assert_eq!(covered(&small.tone), 0, "no screen at 16");
    }

    #[test]
    fn retro_casts_a_shadow_at_sixteen_only() {
        let small = masks(Icon::Folder, 16, 1.0, &RETRO);
        assert!(covered(&small.shadow) > 0);
        assert!(covered(&small.line) < covered(&masks(Icon::Folder, 16, 1.0, &Treatment { line: [2.0, 3.0, 4.5], ..RETRO }).line), "1.5 px at 16");
        assert_eq!(covered(&masks(Icon::Folder, 24, 1.0, &RETRO).shadow), 0);
        assert_eq!(covered(&masks(Icon::Folder, 16, 1.0, &MODERN).shadow), 0);
    }

    #[test]
    fn built_in_keys_reach_their_icon() {
        assert_eq!(Icon::for_key("s:back"), Some(Icon::Back));
        assert_eq!(Icon::for_key("s:nothing"), None);
        assert_eq!(Icon::for_key("edit-copy"), Some(Icon::Copy));
    }
}
