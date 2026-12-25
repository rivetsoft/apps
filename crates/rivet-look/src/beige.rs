//! Aged Beige: the fourth style, an homage to the desktops of the late 1990s. Light is warm
//! putty beige, a little yellowed, with two-tone bevels (a light edge on the top and left, a dark
//! one on the bottom and right, round a dark outer line), sunken wells for fields and lists,
//! square buttons that press in, title bars that run from deep blue to teal and dotted focus
//! rectangles. Dark is charcoal and black with a soft gloss on title bars and buttons and a warm
//! orange accent, still with crisp bevels. Every color and shape here is drawn for Rivet; none is
//! taken from another desktop. docs/aged-beige.md has the details.
//!
//! The bevels are drawn by a plugin ([Bevels]) that turns a frame's edge into two tones as the
//! window's shapes go out to be painted. A frame asks for one with [stroke]: its width is the
//! bevel's, and a tiny fraction on it says which bevel. So egui's own check boxes, radio buttons,
//! menus and windows, and every frame the apps draw from the theme's edges, get bevels without
//! knowing about them. An edge the plugin can't turn (a plain line) is drawn in the shadow color.

use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Shape, Stroke, Vec2, epaint};

use crate::palette::mix;

/// The style's own colors for one look (light or dark).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colors {
    pub dark_mode: bool,
    /// Buttons, bars, menus and windows.
    pub face: Color32,
    /// The brightest edge: the top and left of something raised.
    pub highlight: Color32,
    /// The inner light edge, between the highlight and the face.
    pub light: Color32,
    /// The inner dark edge: the bottom and right of something raised.
    pub shadow: Color32,
    /// The outermost dark edge.
    pub dark: Color32,
    /// Fields, lists and check boxes: the wells sunk into the face.
    pub well: Color32,
    /// Every other row of a list, and cards on a well.
    pub well_alt: Color32,
    pub text: Color32,
    pub weak: Color32,
    /// What is chosen: list rows, menu items under the pointer, text selection.
    pub accent: Color32,
    /// A window's title bar with the focus, from its left end to its right (top to bottom in
    /// the dark look, which is glossy).
    pub title: [Color32; 2],
    /// A title bar without the focus.
    pub title_off: [Color32; 2],
    pub title_text: Color32,
    pub title_text_off: Color32,
}

const fn hex(n: u32) -> Color32 {
    Color32::from_rgb((n >> 16) as u8, (n >> 8) as u8, n as u8)
}

/// The accent every Rivet app starts with: in Aged Beige it gives way to the style's own (deep
/// blue on light, orange on dark), and any other accent is kept.
const STOCK: Color32 = hex(0x3584e4);

/// The style's own accent on light: a deep, slightly warm blue.
pub const NAVY: Color32 = hex(0x1f2a7a);
/// The style's own accent on dark: a warm orange.
pub const ORANGE: Color32 = hex(0xe8831e);
/// The other warm accent the dark look suits.
pub const GREEN: Color32 = hex(0x7cb342);

/// The accent Aged Beige draws with: Rivet's stock blue becomes the style's own, any other
/// accent the person chose is theirs.
pub fn accent(accent: Color32, dark: bool) -> Color32 {
    if accent != STOCK {
        accent
    } else if dark {
        ORANGE
    } else {
        NAVY
    }
}

/// The colors for a look, with the accent already passed through [accent].
pub fn colors(dark: bool, accent: Color32) -> Colors {
    if dark {
        Colors {
            dark_mode: true,
            face: hex(0x2a2b2f),
            highlight: hex(0x616369),
            light: hex(0x3d3f45),
            shadow: hex(0x141518),
            dark: hex(0x000000),
            well: hex(0x17181b),
            well_alt: hex(0x1f2024),
            text: hex(0xecebe6),
            weak: hex(0xaeaca4),
            accent,
            title: [hex(0x4a4c53), hex(0x0e0f11)],
            title_off: [hex(0x3a3b40), hex(0x232428)],
            title_text: hex(0xffffff),
            title_text_off: hex(0x9c9a93),
        }
    } else {
        let title = if accent == NAVY { [hex(0x14206e), hex(0x2b8a88)] } else { [mix(accent, hex(0x0a0f30), 0.45), mix(accent, Color32::WHITE, 0.2)] };
        Colors {
            dark_mode: false,
            face: hex(0xd4ccb4),
            highlight: hex(0xfffbf0),
            light: hex(0xe8e1cd),
            shadow: hex(0x8f8672),
            dark: hex(0x24201a),
            well: hex(0xfffcf3),
            well_alt: hex(0xf4efe1),
            text: hex(0x1a1710),
            weak: hex(0x5a5444),
            accent,
            title,
            title_off: [hex(0x8f8672), hex(0xbdb59f)],
            title_text: hex(0xffffff),
            title_text_off: hex(0xece6d4),
        }
    }
}

/// The colors of the visuals a window is drawn with (they keep the accent in the selection).
pub fn of(v: &egui::Visuals) -> Colors {
    colors(v.dark_mode, v.selection.bg_fill)
}

/// The kinds of bevel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bevel {
    /// A button at rest: lit on the top and left, two pixels deep.
    Raised,
    /// A button held down: the light the other way round.
    Pressed,
    /// A field, list or check box sunk into the face.
    Sunken,
    /// A window or menu standing above the app.
    Window,
    /// One pixel up: a tool button under the pointer, a status bar's cell.
    Thin,
    /// One pixel down: a tool button held down, a status bar's sunken cell.
    ThinSunken,
    /// The button Return presses: raised, inside a dark line.
    Default,
}

impl Bevel {
    const ALL: [Bevel; 7] = [Bevel::Raised, Bevel::Pressed, Bevel::Sunken, Bevel::Window, Bevel::Thin, Bevel::ThinSunken, Bevel::Default];

    /// How many pixels deep it is.
    pub fn width(self) -> f32 {
        match self {
            Bevel::Thin | Bevel::ThinSunken => 1.0,
            Bevel::Default => 3.0,
            _ => 2.0,
        }
    }

    fn code(self) -> u32 {
        Bevel::ALL.iter().position(|b| *b == self).unwrap_or(0) as u32 + 1
    }

    fn from_width(w: f32) -> Option<Bevel> {
        let base = w.round();
        let code = ((w - base) * MARK).round();
        Bevel::ALL.into_iter().find(|b| b.width() == base && b.code() as f32 == code)
    }

    /// Its rings, outermost first: the color for the top and left, then the bottom and right.
    pub fn rings(self, c: &Colors) -> Vec<(Color32, Color32)> {
        match self {
            Bevel::Raised => vec![(c.highlight, c.dark), (c.light, c.shadow)],
            Bevel::Pressed => vec![(c.dark, c.highlight), (c.shadow, c.light)],
            Bevel::Sunken => vec![(c.shadow, c.highlight), (c.dark, c.light)],
            Bevel::Window => vec![(c.light, c.dark), (c.highlight, c.shadow)],
            Bevel::Thin => vec![(c.highlight, c.shadow)],
            Bevel::ThinSunken => vec![(c.shadow, c.highlight)],
            Bevel::Default => vec![(c.dark, c.dark), (c.highlight, c.dark), (c.light, c.shadow)],
        }
    }

    /// Whether the dark look puts its gloss on it.
    fn glossy(self) -> bool {
        matches!(self, Bevel::Raised | Bevel::Default)
    }
}

/// How finely a bevel's kind is written into its width.
const MARK: f32 = 4096.0;

/// The edge for a frame that asks for `bevel`: as wide as the bevel, in the shadow color, which
/// is how it shows if nothing turns it into a bevel.
pub fn stroke(bevel: Bevel, c: &Colors) -> Stroke {
    Stroke::new(bevel.width() + bevel.code() as f32 / MARK, c.shadow)
}

/// The bevel an edge asks for, if it asks for one.
pub fn bevel_of(stroke: Stroke) -> Option<Bevel> {
    Bevel::from_width(stroke.width)
}

/// Paint `bevel` round the inside of `r`, as the plugin does for frames.
pub fn paint(p: &egui::Painter, r: Rect, bevel: Bevel, c: &Colors) {
    p.extend(shapes(r, bevel, c, 1.0));
}

/// `r` filled in `fill` with `bevel` round its inside.
pub fn paint_filled(p: &egui::Painter, r: Rect, fill: Color32, bevel: Bevel, c: &Colors) {
    p.rect_filled(r, 0.0, fill);
    if c.dark_mode && bevel.glossy() {
        p.add(gloss(r.shrink(bevel.width()), 1.0));
    }
    paint(p, r, bevel, c);
}

/// The rings of a bevel round the inside of `r`, at `fade` of their strength.
fn shapes(r: Rect, bevel: Bevel, c: &Colors, fade: f32) -> Vec<Shape> {
    let mut out = Vec::new();
    let mut r = r;
    for (tl, br) in bevel.rings(c) {
        if r.width() < 2.0 || r.height() < 2.0 {
            break;
        }
        let (tl, br) = (tl.gamma_multiply(fade), br.gamma_multiply(fade));
        let px = |min: Pos2, max: Pos2, col: Color32| Shape::rect_filled(Rect::from_min_max(min, max), 0.0, col);
        out.push(px(Pos2::new(r.left(), r.bottom() - 1.0), r.max, br));
        out.push(px(Pos2::new(r.right() - 1.0, r.top()), Pos2::new(r.right(), r.bottom() - 1.0), br));
        out.push(px(r.min, Pos2::new(r.right() - 1.0, r.top() + 1.0), tl));
        out.push(px(Pos2::new(r.left(), r.top() + 1.0), Pos2::new(r.left() + 1.0, r.bottom() - 1.0), tl));
        r = r.shrink(1.0);
    }
    out
}

/// The dark look's gloss: a soft light over the top half of `r`.
fn gloss(r: Rect, fade: f32) -> Shape {
    let top = Rect::from_min_max(r.min, Pos2::new(r.right(), r.center().y));
    let mut mesh = epaint::Mesh::default();
    let (a, b) = (Color32::from_white_alpha((34.0 * fade) as u8), Color32::from_white_alpha((10.0 * fade) as u8));
    let base = mesh.vertices.len() as u32;
    for (pos, col) in [(top.left_top(), a), (top.right_top(), a), (top.right_bottom(), b), (top.left_bottom(), b)] {
        mesh.colored_vertex(pos, col);
    }
    mesh.add_triangle(base, base + 1, base + 2);
    mesh.add_triangle(base, base + 2, base + 3);
    Shape::mesh(mesh)
}

/// A gradient over `r`, from `a` to `b`: left to right, or top to bottom.
fn gradient(r: Rect, a: Color32, b: Color32, down: bool) -> Shape {
    let mut mesh = epaint::Mesh::default();
    let (tl, tr, br, bl) = if down { (a, a, b, b) } else { (a, b, b, a) };
    for (pos, col) in [(r.left_top(), tl), (r.right_top(), tr), (r.right_bottom(), br), (r.left_bottom(), bl)] {
        mesh.colored_vertex(pos, col);
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    Shape::mesh(mesh)
}

/// Paint a title bar over `r`: the light look's run from deep blue to teal (or the accent's own
/// deep and light ends), the dark look's black gloss with a line of the accent under it, and
/// grays for a window without the focus. Gives the color for its title.
pub fn paint_title(p: &egui::Painter, r: Rect, c: &Colors, active: bool) -> Color32 {
    let [a, b] = if active { c.title } else { c.title_off };
    p.add(gradient(r, a, b, c.dark_mode));
    if c.dark_mode {
        p.add(gloss(r, 1.0));
        if active {
            p.rect_filled(Rect::from_min_max(Pos2::new(r.left(), r.bottom() - 2.0), r.max), 0.0, c.accent);
        }
    }
    if active { c.title_text } else { c.title_text_off }
}

/// A small square title-bar button at `r`, raised, or pressed while `down`.
pub fn paint_title_button(p: &egui::Painter, r: Rect, c: &Colors, down: bool, lit: bool) {
    paint_filled(p, r, title_button_face(c, lit), if down { Bevel::Pressed } else { Bevel::Raised }, c);
}

/// A title bar button's face: lighter under the pointer.
pub fn title_button_face(c: &Colors, lit: bool) -> Color32 {
    if lit { crate::palette::mix(c.face, c.highlight, 0.55) } else { c.face }
}

/// The dotted rectangle around what has the keyboard, inside `r`.
pub fn paint_focus(p: &egui::Painter, r: Rect, color: Color32) {
    let r = Rect::from_min_max(r.min.round() + Vec2::splat(0.5), r.max.round() - Vec2::splat(0.5));
    let pts = vec![r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
    p.extend(Shape::dashed_line(&pts, Stroke::new(1.0, color), 1.0, 1.0));
}

/// A small arrow pointing up, down, left or right (`dir`), centered on `c`, as on a
/// scroll bar's buttons.
pub fn paint_arrow(p: &egui::Painter, c: Pos2, dir: Vec2, size: f32, color: Color32) {
    p.add(arrow(c, dir, size, color));
}

fn arrow(c: Pos2, dir: Vec2, size: f32, color: Color32) -> Shape {
    let side = Vec2::new(-dir.y, dir.x);
    let h = size * 0.5;
    Shape::convex_polygon(vec![c + dir * h, c - dir * h * 0.5 + side * h, c - dir * h * 0.5 - side * h], color, Stroke::NONE)
}

/// A check box's well and tick, for a control that paints its own.
pub fn paint_check(p: &egui::Painter, r: Rect, on: bool, c: &Colors) {
    paint_filled(p, r, c.well, Bevel::Sunken, c);
    if on {
        let m = r.center();
        let s = r.width() / 13.0;
        p.add(Shape::line(vec![m + Vec2::new(-3.0, -0.5) * s, m + Vec2::new(-1.0, 2.0) * s, m + Vec2::new(3.2, -2.6) * s], Stroke::new(2.0 * s, c.text)));
    }
}

/// The thumb and track of a scroll bar: how far a bar is across.
pub const SCROLL_BAR: f32 = 16.0;

/// The scroll bars: solid, with room for an arrow button at each end.
pub fn scroll_style() -> egui::style::ScrollStyle {
    egui::style::ScrollStyle { bar_width: SCROLL_BAR, handle_min_length: 2.0 * SCROLL_BAR, bar_inner_margin: 0.0, bar_outer_margin: 0.0, ..egui::style::ScrollStyle::solid() }
}

/// Turns the edges frames ask for ([stroke]) into bevels, and scroll bars into the style's,
/// as a window's shapes go out. Added by `theme::apply` for every window; it does nothing
/// unless the window is drawn in Aged Beige.
#[derive(Default)]
pub(crate) struct Bevels;

impl egui::Plugin for Bevels {
    fn debug_name(&self) -> &'static str {
        "rivet-aged-beige"
    }

    fn output_hook(&mut self, ctx: &egui::Context, output: &mut egui::FullOutput) {
        if crate::style::of(ctx) != crate::style::Style::Beige {
            return;
        }
        let v = ctx.global_style().visuals.clone();
        let c = of(&v);
        let shapes = std::mem::take(&mut output.shapes);
        let mut out = Vec::with_capacity(shapes.len());
        let mut it = shapes.into_iter().peekable();
        while let Some(mut cs) = it.next() {
            if let Shape::Rect(track) = &cs.shape
                && let Some(next) = it.peek()
                && let Shape::Rect(handle) = &next.shape
                && let Some(bar) = scroll_bar(track, handle, &v)
            {
                let clip = cs.clip_rect;
                it.next();
                out.extend(bar.into_iter().map(|shape| epaint::ClippedShape { clip_rect: clip, shape, ..cs.clone() }));
                continue;
            }
            turn(&mut cs.shape, &c);
            out.push(cs);
        }
        onto_accent(&mut out, &c);
        output.shapes = out;
    }
}

/// A scroll bar egui drew (its track in the content color, then its handle inside it, as wide
/// as a bar), drawn again as the style's: a stippled track, an arrow button at each end and a
/// raised thumb between them.
fn scroll_bar(track: &epaint::RectShape, handle: &epaint::RectShape, v: &egui::Visuals) -> Option<Vec<Shape>> {
    let t = track.rect;
    let across = |r: Rect, vertical: bool| if vertical { r.width() } else { r.height() };
    let vertical = t.height() > t.width();
    let fits = (across(t, vertical) - SCROLL_BAR).abs() < 0.5 && track.stroke.width == 0.0 && track.fill.a() > 0 && track.fill.to_opaque() == v.extreme_bg_color && t.contains_rect(handle.rect.shrink(0.1)) && (across(handle.rect, vertical) - SCROLL_BAR).abs() < 0.5;
    let long = if vertical { t.height() } else { t.width() };
    if !fits || long < 3.0 * SCROLL_BAR {
        return None;
    }
    let c = of(v);
    let fade = track.fill.a() as f32 / 255.0;
    let dir = if vertical { Vec2::Y } else { Vec2::X };
    let mut out = vec![Shape::rect_filled(t, 0.0, mix(c.face, c.highlight, 0.45).gamma_multiply(fade))];
    let s = Vec2::splat(SCROLL_BAR);
    let (start, end) = (Rect::from_min_size(t.min, s), Rect::from_min_size(t.max - s, s));
    let inner = if vertical { Rect::from_min_max(Pos2::new(t.left(), start.bottom()), Pos2::new(t.right(), end.top())) } else { Rect::from_min_max(Pos2::new(start.right(), t.top()), Pos2::new(end.left(), t.bottom())) };
    // The thumb keeps its place along the bar, in the room the buttons leave.
    let h = handle.rect;
    let (t0, t1, h0, h1, i0, i1) = if vertical { (t.top(), t.bottom(), h.top(), h.bottom(), inner.top(), inner.bottom()) } else { (t.left(), t.right(), h.left(), h.right(), inner.left(), inner.right()) };
    let map = |x: f32| i0 + (x - t0) / (t1 - t0) * (i1 - i0);
    let (a, b) = (map(h0), map(h1).max(map(h0) + SCROLL_BAR.min(i1 - i0)));
    let thumb = if vertical { Rect::from_min_max(Pos2::new(t.left(), a), Pos2::new(t.right(), b)) } else { Rect::from_min_max(Pos2::new(a, t.top()), Pos2::new(b, t.bottom())) };
    for (r, d) in [(start, -dir), (end, dir)] {
        out.push(Shape::rect_filled(r, 0.0, c.face.gamma_multiply(fade)));
        out.extend(shapes(r, Bevel::Raised, &c, fade));
        out.push(arrow(r.center(), d, 7.0, c.text.gamma_multiply(fade)));
    }
    out.push(Shape::rect_filled(thumb, 0.0, c.face.gamma_multiply(fade)));
    if c.dark_mode {
        out.push(gloss(thumb.shrink(2.0), fade));
    }
    out.extend(shapes(thumb, Bevel::Raised, &c, fade));
    Some(out)
}

/// What a window draws on the accent (a chosen row or tab, a lit menu item, a toggle that is on)
/// in a gray that doesn't read there, turned to the selection's own: the normal text and
/// secondary text to colors that read at 4.5 to 1, symbols and symbolic icons at 3 to 1. Aged
/// Beige fills what is chosen with the accent itself, where the other styles use a light tint
/// under the normal text, so drawing written for those reads in this one too. Colored marks and
/// full-color pictures are left as they are.
pub fn onto_accent(shapes: &mut [epaint::ClippedShape], c: &Colors) {
    let mut under = Vec::new();
    for cs in shapes {
        lift(&mut cs.shape, cs.clip_rect, c, &mut under);
    }
}

/// An opaque surface painted so far: where, in what, and whether it is the accent.
struct Under {
    rect: Rect,
    fill: Color32,
    accent: bool,
}

fn lift(shape: &mut Shape, clip: Rect, c: &Colors, under: &mut Vec<Under>) {
    let on = |at: Rect, under: &[Under]| -> Option<Color32> {
        let p = at.center();
        under.iter().rev().find(|u| u.rect.contains(p)).filter(|u| u.accent).map(|u| u.fill)
    };
    let lit = under.iter().any(|u| u.accent);
    match shape {
        Shape::Vec(v) => v.iter_mut().for_each(|s| lift(s, clip, c, under)),
        Shape::Rect(r) => {
            let rect = r.rect.intersect(clip);
            // Bevels' one-pixel rings are edges, not something drawn on.
            if r.fill.a() == 255 && rect.width() > 1.5 && rect.height() > 1.5 {
                under.push(Under { rect, fill: r.fill, accent: near(r.fill, c.accent) });
            }
        }
        Shape::Text(t) if lit => {
            let Some(fill) = on(t.visual_bounding_rect(), under) else { return };
            let colors = t.override_text_color.map(|o| vec![o]).unwrap_or_else(|| t.galley.job.sections.iter().map(|s| if s.format.color == Color32::PLACEHOLDER { t.fallback_color } else { s.format.color }).collect());
            if let Some(col) = colors.into_iter().find(|col| gray(*col) && crate::theme::contrast(*col, fill) < 4.5) {
                let weak = crate::theme::contrast(col, c.weak) < crate::theme::contrast(col, c.text);
                let to = if weak { crate::theme::weak_on(fill) } else { crate::theme::on(fill) };
                t.override_text_color = Some(keep_alpha(to, col));
            }
        }
        Shape::Mesh(m) if lit && m.texture_id != egui::TextureId::default() => {
            let Some(tint) = m.vertices.first().map(|v| v.color) else { return };
            // A full-color picture is drawn untinted (white); a symbolic icon takes a gray.
            let white = tint.r() == tint.a() && tint.g() == tint.a() && tint.b() == tint.a();
            if white || !m.vertices.iter().all(|v| v.color == tint) {
                return;
            }
            if let Some(fill) = on(m.calc_bounds(), under)
                && let Some(to) = symbol(tint, fill)
            {
                std::sync::Arc::make_mut(m).vertices.iter_mut().for_each(|v| v.color = to);
            }
        }
        Shape::LineSegment { points, stroke } if lit => {
            if let Some(fill) = on(Rect::from_two_pos(points[0], points[1]), under)
                && let Some(to) = symbol(stroke.color, fill)
            {
                stroke.color = to;
            }
        }
        Shape::Path(p) if lit => {
            let Some(fill) = on(p.visual_bounding_rect(), under) else { return };
            if let Some(to) = symbol(p.fill, fill) {
                p.fill = to;
            }
            if let epaint::ColorMode::Solid(col) = p.stroke.color
                && let Some(to) = symbol(col, fill)
            {
                p.stroke.color = epaint::ColorMode::Solid(to);
            }
        }
        Shape::Circle(ci) if lit => {
            let Some(fill) = on(ci.visual_bounding_rect(), under) else { return };
            if let Some(to) = symbol(ci.fill, fill) {
                ci.fill = to;
            }
            if let Some(to) = symbol(ci.stroke.color, fill) {
                ci.stroke.color = to;
            }
        }
        _ => {}
    }
}

/// A symbol's color on `fill` when `col` is a gray that stands under 3 to 1 off it.
fn symbol(col: Color32, fill: Color32) -> Option<Color32> {
    (col.a() > 0 && gray(col) && crate::theme::contrast(col, fill) < 3.0).then(|| keep_alpha(crate::theme::on(fill), col))
}

/// `to` as see-through as `like`.
fn keep_alpha(to: Color32, like: Color32) -> Color32 {
    if like.a() == 255 { to } else { to.gamma_multiply(like.a() as f32 / 255.0) }
}

/// Whether a color is a near-neutral, as text and symbols are; a colored mark has its own reason.
fn gray(col: Color32) -> bool {
    let [r, g, b, _] = col.to_srgba_unmultiplied();
    r.max(g).max(b) - r.min(g).min(b) < 48
}

/// Whether a fill is the accent, or the accent a shade lighter or darker under the pointer.
fn near(fill: Color32, accent: Color32) -> bool {
    let (a, b) = (fill.to_srgba_unmultiplied(), accent.to_srgba_unmultiplied());
    (0..3).all(|i| a[i].abs_diff(b[i]) <= 24)
}

/// One shape with its edges turned into bevels.
fn turn(shape: &mut Shape, c: &Colors) {
    match shape {
        Shape::Vec(v) => v.iter_mut().for_each(|s| turn(s, c)),
        Shape::Rect(r) => {
            let Some(b) = bevel_of(r.stroke) else { return };
            let fade = r.stroke.color.a() as f32 / 255.0;
            let w = r.stroke.width;
            let outer = match r.stroke_kind {
                egui::StrokeKind::Inside => r.rect,
                egui::StrokeKind::Middle => r.rect.expand(w / 2.0),
                egui::StrokeKind::Outside => r.rect.expand(w),
            };
            let mut fill = r.clone();
            fill.stroke = Stroke::NONE;
            fill.corner_radius = CornerRadius::ZERO;
            let mut out = vec![Shape::Rect(fill)];
            if c.dark_mode && b.glossy() && r.fill.a() > 0 {
                out.push(gloss(outer.shrink(b.width()), fade));
            }
            out.extend(shapes(outer, b, c, fade));
            *shape = Shape::Vec(out);
        }
        Shape::Circle(ci) => {
            if bevel_of(ci.stroke).is_none() {
                return;
            }
            let fade = ci.stroke.color.a() as f32 / 255.0;
            let mut out = vec![Shape::circle_filled(ci.center, ci.radius, ci.fill)];
            // Sunk in: dark on the top and left half, light on the bottom and right.
            for (i, (tl, br)) in Bevel::Sunken.rings(c).into_iter().enumerate() {
                let r = ci.radius - 0.5 - i as f32;
                let half = |from: f32| (0..=12).map(|k| ci.center + Vec2::angled(from + k as f32 * std::f32::consts::PI / 12.0) * r).collect::<Vec<_>>();
                out.push(Shape::line(half(std::f32::consts::PI * 0.75), Stroke::new(1.0, tl.gamma_multiply(fade))));
                out.push(Shape::line(half(-std::f32::consts::PI * 0.25), Stroke::new(1.0, br.gamma_multiply(fade))));
            }
            *shape = Shape::Vec(out);
        }
        Shape::LineSegment { stroke, .. } => plain(stroke),
        Shape::Path(p) if bevel_of(Stroke::new(p.stroke.width, Color32::BLACK)).is_some() => p.stroke.width = p.stroke.width.round().max(1.0),
        _ => {}
    }
}

/// An edge that asked for a bevel but is a plain line: a whole pixel wide.
fn plain(s: &mut Stroke) {
    if bevel_of(*s).is_some() {
        s.width = 1.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bevel_is_read_back_from_its_edge_and_a_plain_edge_is_none() {
        let c = colors(false, NAVY);
        for b in Bevel::ALL {
            assert_eq!(bevel_of(stroke(b, &c)), Some(b));
        }
        for w in [0.0, 1.0, 1.5, 2.0, 3.0] {
            assert_eq!(bevel_of(Stroke::new(w, Color32::BLACK)), None);
        }
    }

    #[test]
    fn stock_blue_becomes_the_style_s_own_and_a_chosen_accent_stays() {
        assert_eq!(accent(STOCK, false), NAVY);
        assert_eq!(accent(STOCK, true), ORANGE);
        let pink = hex(0xd53f8c);
        assert_eq!(accent(pink, true), pink);
    }

    #[test]
    fn the_text_reads_on_every_surface() {
        for dark in [false, true] {
            let c = colors(dark, accent(STOCK, dark));
            for under in [c.face, c.well, c.well_alt] {
                assert!(crate::theme::contrast(c.text, under) >= 7.0, "dark={dark}");
                assert!(crate::theme::contrast(c.weak, under) >= 4.5, "dark={dark}: weak on {under:?}");
            }
            assert!(crate::theme::contrast(crate::theme::on(c.accent), c.accent) >= 4.5);
            for t in c.title {
                assert!(crate::theme::contrast(c.title_text, t) >= 3.0, "dark={dark}: title on {t:?}");
            }
        }
    }

    #[test]
    fn light_is_aged_not_gray() {
        let c = colors(false, NAVY);
        let [r, _, b, _] = c.face.to_array();
        assert!(r > b + 20, "the face leans warm");
    }
}
