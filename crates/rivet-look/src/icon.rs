//! Rivet's icon family: one source per icon (crates/rivet-look/icons, a 24 grid with a tone, a
//! line and a solid layer), drawn for the size and the style it's asked for. Modern is a thin
//! line with a second tone in the accent; Retro is a stronger line with a halftone screen where
//! Modern has its tone and the area is big enough for dots, and a flat tint where it isn't. The
//! shapes never change between styles: a style is a [`Treatment`]. No style may merge two parts
//! of an icon or close a counter, at any size: a test holds every icon to that.
//!
//! Every line is snapped to the pixel grid at the size it's drawn, every corner between two
//! straight edges is rounded, and every end gets a small rounded cap, so no source draws an arc
//! for a corner. Construction rules and the checker: plans/icons.md and
//! utilities/lib/check-icons.py.

use eframe::egui::{self, Color32, Pos2, Rect, Vec2};
use resvg::tiny_skia::{self as sk, FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, PathSegment, Pixmap, Point, Transform};
use resvg::usvg;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

include!(concat!(env!("OUT_DIR"), "/icon_set.rs"));

impl Icon {
    /// The icon standing in for a built-in key (`s:back`) or a freedesktop icon name (`edit-copy`),
    /// if one does.
    pub fn for_key(key: &str) -> Option<Icon> {
        // Asked for every icon a frame draws, so looked up, not searched for: the first icon
        // with the key, as a search through them in order finds.
        static BY_KEY: OnceLock<HashMap<&'static str, Icon>> = OnceLock::new();
        let by_key = BY_KEY.get_or_init(|| {
            let mut m = HashMap::new();
            for icon in Icon::ALL {
                for key in icon.aliases() {
                    m.entry(*key).or_insert(icon);
                }
            }
            m
        });
        by_key.get(key).copied()
    }

    /// The icon by its name.
    pub fn named(name: &str) -> Option<Icon> {
        Icon::ALL.into_iter().find(|i| i.name() == name)
    }

    /// The symbol for a place in a sidebar (Home, Documents, a drive, the Trash), by the
    /// freedesktop name a file manager asks an icon theme for, with or without `-symbolic`. A
    /// sidebar draws places as symbols in its text color; full-color folders are for file lists,
    /// and their pictures can't be read at 16 px.
    pub fn for_place(name: &str) -> Option<Icon> {
        let name = name.strip_suffix("-symbolic").unwrap_or(name);
        Icon::named(match name {
            "user-home" | "go-home" => "home",
            "user-desktop" => "displays",
            "folder-documents" => "document",
            "folder-music" => "music",
            "folder-pictures" => "picture",
            "folder-videos" => "video",
            "folder-download" => "download",
            "document-open-recent" | "folder-recent" => "clock",
            "drive-harddisk" | "drive-harddisk-system" | "drive-removable-media" | "media-removable" => "drive",
            "user-trash" | "user-trash-full" => "trash",
            "network-workgroup" => "network",
            "network-server" | "folder-remote" => "server",
            "folder" => "folder",
            _ => return None,
        })
    }
}

/// How the second tone is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tone {
    /// The accent at this share at rest, and at that share on an active item (as the selected
    /// tile tints it).
    Flat { rest: f32, active: f32 },
    /// A halftone screen in the line's color: dots on a grid turned 45°, `pitch` pixels apart and
    /// `fill` full (1 is touching). Left out below `from` pixels, where a few dots are noise. An
    /// area that can't hold a square `span` dots across would read as noise too: it's a flat
    /// tint at `small` of the line's color instead (0 leaves it empty).
    Dots { pitch: f32, fill: f32, from: f32, span: f32, small: f32 },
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
    /// Whether icons marked dense in the index (close lines, like List) get the shadow too.
    pub dense_shadow: bool,
    /// The line for icons marked fine in the index, whose parts are too close for `line`.
    pub fine: f32,
}

/// Retro at 16 px: a 1.5 px line over a 1 px accent shadow (Aaron, 2026-12-10).
pub const RETRO_SMALL: Small = Small { line: 1.5, shadow: Shadow::Accent, dense_shadow: false, fine: 1.0 };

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
    /// Whether dense icons get the shadow too.
    pub dense_shadow: bool,
    /// The line at 16 px for icons marked fine.
    pub fine: f32,
}

/// Modern: a 1 px line at 16 and 24, flowing corners, and the accent as the second tone.
pub const MODERN: Treatment = Treatment { line: [1.0, 1.0, 2.0], cap: 0.5, round: 4.0, tone: Tone::Flat { rest: 0.30, active: 0.65 }, shadow: Shadow::None, dense_shadow: false, fine: 1.0 };

/// Retro: the same shapes in a stronger ink line (half as heavy again as Modern, never so heavy
/// that parts merge) with the website's dot screen.
pub const RETRO: Treatment = Treatment { line: [RETRO_SMALL.line, 2.0, 3.0], cap: 0.5, round: 4.0, tone: Tone::Dots { pitch: 3.5, fill: 0.6, from: 20.0, span: 4.0, small: 0.25 }, shadow: RETRO_SMALL.shadow, dense_shadow: RETRO_SMALL.dense_shadow, fine: RETRO_SMALL.fine };

/// A status bar's symbols (a panel's battery, Wi-Fi, bell) in Modern and Glass on a dense screen
/// (two pixels a point or more): one color, with no second tone, so every symbol on the bar is
/// the bar's text color, and a line as heavy as the text beside it. Drawn with [`paint_status`].
pub const STATUS: Treatment = Treatment { line: [1.5, 1.5, 2.5], tone: Tone::Flat { rest: 0.0, active: 0.0 }, ..MODERN };

/// [`STATUS`] on a screen of fewer pixels: Modern's line, one whole pixel, which is as heavy as
/// text there; a heavier one would fill the gaps between an icon's parts at a panel's size.
pub const STATUS_LOW: Treatment = Treatment { line: [1.0, 1.0, 2.0], ..STATUS };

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

/// How far each pixel of `on` is from the nearest pixel that isn't, in whole steps any way
/// (so a square `2k` across holds a pixel `k` in).
fn inset(on: &[bool], n: usize) -> Vec<u32> {
    let mut d: Vec<u32> = on.iter().map(|&v| if v { u32::MAX } else { 0 }).collect();
    let mut queue: std::collections::VecDeque<usize> = (0..on.len()).filter(|&i| !on[i]).collect();
    for i in 0..on.len() {
        let (x, y) = (i % n, i / n);
        if on[i] && (x == 0 || y == 0 || x + 1 == n || y + 1 == n) {
            d[i] = 1;
            queue.push_back(i);
        }
    }
    while let Some(i) = queue.pop_front() {
        let (x, y) = ((i % n) as i32, (i / n) as i32);
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
            let (u, v) = (x + dx, y + dy);
            if u < 0 || v < 0 || u >= n as i32 || v >= n as i32 {
                continue;
            }
            let j = v as usize * n + u as usize;
            if d[j] > d[i] + 1 {
                d[j] = d[i] + 1;
                queue.push_back(j);
            }
        }
    }
    d
}

/// The 4-connected areas of `on`, an `n` square, as lists of pixel indexes.
fn areas(on: &[bool], n: usize) -> Vec<Vec<usize>> {
    let mut seen = vec![false; on.len()];
    let mut out = Vec::new();
    for start in 0..on.len() {
        if seen[start] || !on[start] {
            continue;
        }
        seen[start] = true;
        let (mut area, mut stack) = (Vec::new(), vec![start]);
        while let Some(i) = stack.pop() {
            area.push(i);
            let (x, y) = (i % n, i / n);
            let near = [(x > 0).then(|| i - 1), (x + 1 < n).then(|| i + 1), (y > 0).then(|| i - n), (y + 1 < n).then(|| i + n)];
            for j in near.into_iter().flatten() {
                if on[j] && !seen[j] {
                    seen[j] = true;
                    stack.push(j);
                }
            }
        }
        out.push(area);
    }
    out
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
    let w = if icon.fine() && pt <= 16.5 { t.line_at(pt).min(t.fine) } else { t.line_at(pt) } * scale;
    // Centered so the whole pixels of the line are crisp: a 1.5 px line is one full pixel and a
    // half-covered fringe, not two pixels three quarters covered.
    let o = if (w.floor() as i32) % 2 == 1 { 0.5 } else { 0.0 };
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
    if let Tone::Dots { pitch, fill, from, span, small } = t.tone {
        if pt < from {
            tone.iter_mut().for_each(|a| *a = 0);
        } else {
            let pitch = pitch * scale * if pt >= 40.0 { 1.5 } else { 1.0 };
            // Each area as it shows between the lines, screened only when it's wide enough.
            let open: Vec<bool> = tone.iter().zip(&line).zip(&solid).map(|((t, l), s)| *t >= 128 && *l < 128 && *s < 128).collect();
            let mut screened = vec![false; tone.len()];
            let room = inset(&open, px as usize);
            for area in areas(&open, px as usize) {
                if area.iter().map(|&i| room[i]).max().unwrap_or(0) as f32 * 2.0 >= span * pitch {
                    area.iter().for_each(|&i| screened[i] = true);
                }
            }
            for (i, a) in tone.iter_mut().enumerate() {
                let (x, y) = ((i as u32 % px) as f32 + 0.5, (i as u32 / px) as f32 + 0.5);
                let k = if screened[i] { dots(pitch, fill, x, y) } else { small };
                *a = (*a as f32 * k).round() as u8;
            }
        }
    }
    let mut shadow = vec![0u8; line.len()];
    if t.shadow != Shadow::None && pt <= 16.5 && (t.dense_shadow || !icon.dense()) {
        let s = scale.round().max(1.0) as usize;
        let n = px as usize;
        let ink = |x: usize, y: usize| x < n && y < n && line[y * n + x].max(solid[y * n + x]) >= 64;
        for y in s..n {
            for x in s..n {
                // The shadow never fills a gap: none where it would touch another part beside or
                // below it.
                if [(0, 0), (1, 0), (0, 1), (1, 1), (2, 0), (0, 2)].iter().any(|&(dx, dy)| ink(x + dx, y + dy)) {
                    continue;
                }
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
    /// The icon drawn, so a texture handed out at one size is drawn again at the size it's shown.
    icon: Option<Icon>,
}

/// The treatments the cache keeps apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Look {
    Modern,
    Retro,
    Status,
    StatusLow,
}

/// An icon, its size in pixels, the screen's scale (its bits) and the treatment.
type Key = (Icon, u32, u32, Look);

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
    drawn_as(ctx, icon, px, if crate::theme::retro() { Look::Retro } else { Look::Modern })
}

fn drawn_as(ctx: &egui::Context, icon: Icon, px: u32, look: Look) -> Drawn {
    let c = cache(ctx);
    let scale = ctx.pixels_per_point();
    let key = (icon, px, scale.to_bits(), look);
    if let Some(d) = c.drawn.lock().unwrap().get(&key) {
        return d.clone();
    }
    let (t, style) = match look {
        Look::Modern => (&MODERN, "modern"),
        Look::Retro => (&RETRO, "retro"),
        Look::Status => (&STATUS, "status"),
        Look::StatusLow => (&STATUS_LOW, "status-low"),
    };
    let m = masks(icon, px, scale, t);
    let load = |layer: &str, a: &[u8]| a.iter().any(|&v| v > 0).then(|| ctx.load_texture(format!("icon:{}:{px}:{scale}:{style}:{layer}", icon.name()), image(px, a), egui::TextureOptions::LINEAR));
    let both: Vec<u8> = m.line.iter().zip(&m.solid).map(|(a, b)| (*a).max(*b)).collect();
    let d = Drawn { line: load("line", &m.line), tone: load("tone", &m.tone), solid: load("solid", &m.solid), shadow: load("shadow", &m.shadow), both: load("both", &both), icon: Some(icon) };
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
    let (rect, px) = on_pixels(p.ctx(), r);
    let d = drawn(p.ctx(), icon, px);
    paint_under(p, &d, rect, color, active);
    for t in [&d.solid, &d.line].into_iter().flatten() {
        p.image(t.id(), rect, UV, color);
    }
}

/// Paint `icon` as a status bar's symbol (a panel's battery, Wi-Fi, bell) as big as fits in `r`,
/// all in `color`: in Modern and Glass with [`STATUS`] or [`STATUS_LOW`], one color and as heavy
/// as text; in Retro
/// as [`paint`] draws it, its screen already in the line's color.
pub fn paint_status(p: &egui::Painter, r: Rect, icon: Icon, color: Color32) {
    if crate::theme::retro() {
        return paint(p, r, icon, color, false);
    }
    let (rect, px) = on_pixels(p.ctx(), r);
    let look = if p.ctx().pixels_per_point() >= 2.0 { Look::Status } else { Look::StatusLow };
    if let Some(t) = drawn_as(p.ctx(), icon, px, look).both {
        p.image(t.id(), rect, UV, color);
    }
}

/// The square an icon fills in `r`, on whole pixels, and how many pixels across it is.
fn on_pixels(ctx: &egui::Context, r: Rect) -> (Rect, u32) {
    let ppp = ctx.pixels_per_point();
    let px = (r.width().min(r.height()) * ppp).round().max(1.0) as u32;
    let size = px as f32 / ppp;
    let min = r.center() - Vec2::splat(size / 2.0);
    let min = Pos2::new((min.x * ppp).round() / ppp, (min.y * ppp).round() / ppp);
    (Rect::from_min_size(min, Vec2::splat(size)), px)
}

/// The icon a texture from [`texture`] draws, if it's one.
fn handed(ctx: &egui::Context, tex: egui::TextureId) -> Option<Icon> {
    cache(ctx).under.lock().unwrap().get(&tex).and_then(|d| d.icon)
}

/// Paint a texture from [`texture`] into `r` drawn again for the pixels it covers there, so a
/// texture made at another size or scale keeps whole, crisp lines. False, painting nothing, for
/// any other texture.
pub fn paint_texture(p: &egui::Painter, tex: egui::TextureId, r: Rect, color: Color32) -> bool {
    let Some(icon) = handed(p.ctx(), tex) else { return false };
    let (rect, px) = on_pixels(p.ctx(), r);
    if let Some(t) = drawn(p.ctx(), icon, px).both {
        p.image(t.id(), rect, UV, color);
    }
    true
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
    if let Some(icon) = handed(p.ctx(), tex) {
        let (rect, px) = on_pixels(p.ctx(), r);
        paint_under(p, &drawn(p.ctx(), icon, px), rect, color, active);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn covered(a: &[u8]) -> usize {
        a.iter().filter(|&&v| v > 0).count()
    }

    /// The separate parts of a mask and the counters they enclose: (parts, counters). A pixel a
    /// quarter covered is ink, so two parts with no clear pixel between them are one; parts are
    /// 8-connected, counters 4-connected background that doesn't reach the edge.
    fn shape(a: &[u8], n: usize) -> (usize, usize) {
        let on: Vec<bool> = a.iter().map(|&v| v >= 64).collect();
        let mut seen = vec![false; n * n];
        let (mut parts, mut holes) = (0, 0);
        for start in 0..n * n {
            if seen[start] {
                continue;
            }
            let fg = on[start];
            let mut stack = vec![start];
            seen[start] = true;
            let mut edge = false;
            while let Some(i) = stack.pop() {
                let (x, y) = ((i % n) as i32, (i / n) as i32);
                edge |= x == 0 || y == 0 || x == n as i32 - 1 || y == n as i32 - 1;
                let near: &[(i32, i32)] = if fg { &[(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] } else { &[(1, 0), (-1, 0), (0, 1), (0, -1)] };
                for (dx, dy) in near {
                    let (u, v) = (x + dx, y + dy);
                    if u < 0 || v < 0 || u >= n as i32 || v >= n as i32 {
                        continue;
                    }
                    let j = v as usize * n + u as usize;
                    if !seen[j] && on[j] == fg {
                        seen[j] = true;
                        stack.push(j);
                    }
                }
            }
            if fg {
                parts += 1;
            } else if !edge {
                holes += 1;
            }
        }
        (parts, holes)
    }

    fn ink(m: &Masks) -> Vec<u8> {
        m.line.iter().zip(&m.solid).zip(&m.shadow).map(|((a, b), c)| (*a).max(*b).max(*c)).collect()
    }

    /// Where an icon loses a part or a counter: at 16, 24 and 48 it has at least the parts and
    /// counters Modern at 48 has, its shadow included.
    fn merged(t: &Treatment) -> Vec<String> {
        let mut bad = Vec::new();
        for icon in Icon::ALL {
            let want = shape(&ink(&masks(icon, 48, 1.0, &MODERN)), 48);
            for px in [16, 24, 48] {
                let got = shape(&ink(&masks(icon, px, 1.0, t)), px as usize);
                if got.0 < want.0 || got.1 < want.1 {
                    bad.push(format!("{} at {px}: {got:?} parts and counters, not {want:?}", icon.name()));
                }
            }
        }
        bad
    }

    /// Every place a file manager's sidebar shows has a symbol: the user folders, the Trash,
    /// drives, network shares, and a plain folder for a bookmark.
    #[test]
    fn places_have_symbols() {
        let places = [
            "user-home",
            "user-desktop",
            "folder-documents",
            "folder-music",
            "folder-pictures",
            "folder-videos",
            "folder-download",
            "document-open-recent",
            "drive-harddisk",
            "drive-harddisk-system",
            "drive-removable-media",
            "user-trash",
            "user-trash-full",
            "network-workgroup",
            "folder-remote",
            "folder",
            "user-home-symbolic",
        ];
        for name in places {
            assert!(Icon::for_place(name).is_some(), "{name}");
        }
        assert_eq!(Icon::for_place("folder-documents"), Icon::named("document"));
        assert_eq!(Icon::for_place("folder-templates"), None);
    }

    /// For an icon that merges in Retro: which flags would fix it at 16, or that it needs redrawing.
    #[test]
    #[ignore]
    fn suggest_flags() {
        let ok = |icon: Icon, px: u32, t: &Treatment| {
            let want = shape(&ink(&masks(icon, 48, 1.0, &MODERN)), 48);
            let got = shape(&ink(&masks(icon, px, 1.0, t)), px as usize);
            got.0 >= want.0 && got.1 >= want.1
        };
        let fine = Treatment { line: [1.0, RETRO.line[1], RETRO.line[2]], ..RETRO };
        let dense = Treatment { shadow: Shadow::None, ..RETRO };
        let both = Treatment { shadow: Shadow::None, ..fine };
        for icon in Icon::ALL {
            for px in [24, 48] {
                if !ok(icon, px, &RETRO) {
                    println!("{} REDRAW at {px}", icon.name());
                }
            }
            if ok(icon, 16, &RETRO) {
                continue;
            }
            let s = if ok(icon, 16, &dense) {
                "dense"
            } else if ok(icon, 16, &fine) {
                "fine"
            } else if ok(icon, 16, &both) {
                "dense,fine"
            } else if ok(icon, 16, &MODERN) {
                "REDRAW16"
            } else {
                "REDRAW16 (Modern too)"
            };
            println!("{} {s}", icon.name());
        }
    }

    #[test]
    fn status_symbols_keep_their_parts_at_panel_sizes() {
        // The shell's status symbols, at 18 points (the battery at 22) on screens of one and two
        // pixels a point.
        let status = [
            Icon::BatteryEmpty,
            Icon::BatteryLow,
            Icon::BatteryMedium,
            Icon::BatteryHigh,
            Icon::BatteryFull,
            Icon::BatteryCharging,
            Icon::Wifi,
            Icon::Wifi1,
            Icon::Wifi2,
            Icon::Wifi3,
            Icon::WifiOff,
            Icon::Wired,
            Icon::Bell,
            Icon::DoNotDisturb,
            Icon::Bluetooth,
            Icon::BluetoothOff,
            Icon::VolumeHigh,
            Icon::VolumeMedium,
            Icon::VolumeLow,
            Icon::VolumeMuted,
            Icon::Brightness,
            Icon::Microphone,
            Icon::MicrophoneMuted,
            Icon::Vpn,
            Icon::VpnOff,
            Icon::QuickSettings,
            Icon::Power,
            Icon::PowerSaver,
            Icon::Balanced,
            Icon::Performance,
        ];
        for icon in status {
            let want = shape(&ink(&masks(icon, 48, 1.0, &MODERN)), 48);
            for (px, scale, t) in [(18, 1.0, &STATUS_LOW), (22, 1.0, &STATUS_LOW), (36, 2.0, &STATUS), (44, 2.0, &STATUS)] {
                let got = shape(&ink(&masks(icon, px, scale, t)), px as usize);
                assert!(got.0 >= want.0 && got.1 >= want.1, "{} at {px}: {got:?}, not {want:?}", icon.name());
            }
        }
    }

    #[test]
    fn a_battery_fills_left_to_right() {
        let fill = |i| covered(&masks(i, 24, 1.0, &MODERN).solid);
        let steps = [Icon::BatteryEmpty, Icon::BatteryLow, Icon::BatteryMedium, Icon::BatteryHigh, Icon::BatteryFull].map(fill);
        assert!(steps.windows(2).all(|w| w[0] < w[1]), "{steps:?}");
    }

    #[test]
    fn no_icon_merges_or_closes_up() {
        for t in [&MODERN, &RETRO] {
            let bad = merged(t);
            assert!(bad.is_empty(), "redraw these, or flag them fine or dense in icons/index.tsv (cargo test -p rivet-look --lib suggest_flags -- --ignored --nocapture):\n{}", bad.join("\n"));
        }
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
        let ink = |m: &Masks| m.line.iter().map(|&v| v as u32).sum::<u32>();
        assert!(ink(&small) < ink(&masks(Icon::Folder, 16, 1.0, &Treatment { line: [2.0, 3.0, 4.5], ..RETRO })), "1.5 px at 16");
        assert!(ink(&small) > ink(&masks(Icon::Folder, 16, 1.0, &MODERN)), "heavier than Modern");
        assert!(Icon::List.fine() && ink(&masks(Icon::List, 16, 1.0, &RETRO)) == ink(&masks(Icon::List, 16, 1.0, &MODERN)), "a fine icon is Modern's weight at 16");
        assert_eq!(covered(&masks(Icon::Folder, 24, 1.0, &RETRO).shadow), 0);
        assert_eq!(covered(&masks(Icon::Folder, 16, 1.0, &MODERN).shadow), 0);
        assert!(Icon::List.dense() && !Icon::Folder.dense());
        let no_dense = Treatment { dense_shadow: false, ..RETRO };
        assert_eq!(covered(&masks(Icon::List, 16, 1.0, &no_dense).shadow), 0);
        assert!(covered(&masks(Icon::Folder, 16, 1.0, &no_dense).shadow) > 0);
    }

    #[test]
    fn retro_screens_only_areas_wide_enough_for_dots() {
        let darkest = |m: &Masks| m.tone.iter().copied().max().unwrap_or(0);
        // Copy's front page at 48 is a few dots across: a light flat tint, no dots.
        let copy = darkest(&masks(Icon::Copy, 48, 1.0, &RETRO));
        assert!(copy > 0 && copy <= 64, "{copy}");
        // Bookmark's is tall and wide enough: a screen, whose dots are solid.
        assert!(darkest(&masks(Icon::Bookmark, 48, 1.0, &RETRO)) > 200);
    }

    #[test]
    fn built_in_keys_reach_their_icon() {
        assert_eq!(Icon::for_key("s:back"), Some(Icon::Back));
        assert_eq!(Icon::for_key("s:nothing"), None);
        assert_eq!(Icon::for_key("edit-copy"), Some(Icon::Copy));
        // Every key reaches the first icon that answers to it, as a search in order would.
        for icon in Icon::ALL {
            for key in icon.aliases() {
                assert_eq!(Icon::for_key(key), Icon::ALL.into_iter().find(|i| i.aliases().contains(key)), "{key}");
            }
        }
    }
}
