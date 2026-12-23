//! The light on a panel: a soft glow in the accent that follows the pointer along it, lighting
//! the bar, its items and the edge that faces the screen, and fades once the pointer leaves; and
//! a slow sweep along it now and then. Nothing is drawn again while the pointer is still.

use eframe::egui::{self, Color32, CornerRadius, Id, Mesh, Pos2, Rect, Shape};

use crate::config::Edge;

/// How long the light takes to come and go, in seconds.
const FADE: f32 = 0.3;
/// How far along the bar the light reaches, in points (its standard deviation).
const REACH: f32 = 64.0;
/// The same for the sweep.
const BAND: f32 = 90.0;
/// How long a sweep takes, and how often one comes, in seconds.
pub const SWEEP: f32 = 1.8;
pub const SWEEP_EVERY: f32 = 24.0;

/// Where the light is this frame.
#[derive(Clone, Copy)]
pub struct Light {
    /// The pointer (or where it left), and how strongly it lights, 0 to 1.
    at: Option<(Pos2, f32)>,
    /// How far a sweep has come, 0 to 1.
    sweep: Option<f32>,
}

impl Light {
    /// The light for a panel whose bar is `bar`: none when it is off and at rest.
    pub fn new(ctx: &egui::Context, panel: usize, bar: Rect, follow: bool, sweep: Option<f32>, moves: bool) -> Option<Light> {
        let id = Id::NULL.with(("rivet-bar-light", panel));
        let pointer = ctx.input(|i| i.pointer.hover_pos()).filter(|p| follow && bar.expand(2.0).contains(*p));
        if let Some(p) = pointer {
            ctx.data_mut(|d| d.insert_temp(id, p));
        }
        let strength = ctx.animate_value_with_time(id.with("on"), if pointer.is_some() { 1.0 } else { 0.0 }, if moves { FADE } else { 0.0 });
        let at = pointer.or_else(|| ctx.data(|d| d.get_temp::<Pos2>(id))).filter(|_| follow && strength > 0.001).map(|p| (p, strength));
        (at.is_some() || sweep.is_some()).then_some(Light { at, sweep })
    }

    /// How lit a point is, `along` the bar from its start, which is `len` long.
    fn level(&self, along: f32, start: f32, len: f32, vert: bool, reach: f32) -> f32 {
        let bell = |d: f32, s: f32| (-(d * d) / (2.0 * s * s)).exp();
        let pointer = self.at.map_or(0.0, |(p, k)| k * bell(along - if vert { p.y } else { p.x }, reach));
        let sweep = self.sweep.map_or(0.0, |t| {
            let head = start - 2.0 * BAND + (len + 4.0 * BAND) * t;
            0.7 * bell(along - head, BAND)
        });
        (pointer + sweep).min(1.0)
    }

    /// The light on the bar's own surface, under its items.
    pub fn under(&self, p: &egui::Painter, bar: Rect, radius: CornerRadius, vert: bool, accent: Color32) {
        let strength = if p.ctx().global_style().visuals.dark_mode { 0.34 } else { 0.24 };
        self.wash(p, bar, bar, radius, vert, |k| accent.to_opaque().gamma_multiply(k * strength));
    }

    /// The light over the items, added to what is there, and the lit line along the edge that
    /// faces the screen. `span` is the whole bar, which a sweep runs along; `bar` is it or one of
    /// its islands, which get more here, having had none under their items.
    pub fn over(&self, p: &egui::Painter, bar: Rect, span: Rect, radius: CornerRadius, edge: Edge, accent: Color32) {
        let vert = edge.vertical();
        let add = accent.to_opaque().gamma_multiply(if bar == span { 0.16 } else { 0.3 });
        self.wash(p, bar, span, radius, vert, |k| {
            let c = add.gamma_multiply(k);
            Color32::from_rgba_premultiplied(c.r(), c.g(), c.b(), 0)
        });
        // Clear of the rounded corners at the ends.
        let ends = radius.nw.max(radius.ne).max(radius.sw).max(radius.se) as f32 * 0.6;
        let line = match edge {
            Edge::Top => Rect::from_min_max(Pos2::new(bar.left() + ends, bar.bottom() - 1.5), Pos2::new(bar.right() - ends, bar.bottom())),
            Edge::Bottom => Rect::from_min_max(Pos2::new(bar.left() + ends, bar.top()), Pos2::new(bar.right() - ends, bar.top() + 1.5)),
            Edge::Left => Rect::from_min_max(Pos2::new(bar.right() - 1.5, bar.top() + ends), Pos2::new(bar.right(), bar.bottom() - ends)),
            Edge::Right => Rect::from_min_max(Pos2::new(bar.left(), bar.top() + ends), Pos2::new(bar.left() + 1.5, bar.bottom() - ends)),
        };
        if line.is_positive() {
            let (start, len) = if vert { (span.top(), span.height()) } else { (span.left(), span.width()) };
            let color = accent.to_opaque();
            p.add(strip(line, CornerRadius::ZERO, vert, |along, _| color.gamma_multiply(self.level(along, start, len, vert, REACH * 1.4))));
        }
    }

    fn wash(&self, p: &egui::Painter, bar: Rect, span: Rect, radius: CornerRadius, vert: bool, color: impl Fn(f32) -> Color32) {
        let (start, len) = if vert { (span.top(), span.height()) } else { (span.left(), span.width()) };
        let (mid, half) = if vert { (bar.center().x, bar.width() / 2.0) } else { (bar.center().y, bar.height() / 2.0) };
        p.add(strip(bar, radius, vert, |along, across| {
            let soft = 1.0 - 0.45 * ((across - mid).abs() / half.max(1.0)).min(1.0);
            color(self.level(along, start, len, vert, REACH) * soft)
        }));
    }
}

/// A rounded rectangle as a fine grid, each point colored by where it is along the bar and
/// across it.
fn strip(r: Rect, radius: CornerRadius, vert: bool, color: impl Fn(f32, f32) -> Color32) -> Shape {
    const ACROSS: usize = 4;
    let (a0, a1) = if vert { (r.top(), r.bottom()) } else { (r.left(), r.right()) };
    let (c0, c1) = if vert { (r.left(), r.right()) } else { (r.top(), r.bottom()) };
    // The corners at the start and end of the bar, on its near and far sides.
    let corners = if vert { [(radius.nw, radius.sw), (radius.ne, radius.se)] } else { [(radius.nw, radius.ne), (radius.sw, radius.se)] };
    let cut = |along: f32, (at_start, at_end): (u8, u8)| {
        let limit = ((a1 - a0) / 2.0).min(c1 - c0);
        let one = |d: f32, r: f32| {
            let r = r.min(limit);
            if d >= r { 0.0 } else { r - (r * r - (r - d) * (r - d)).max(0.0).sqrt() }
        };
        one(along - a0, at_start as f32).max(one(a1 - along, at_end as f32))
    };
    let most = [radius.nw, radius.ne, radius.sw, radius.se].into_iter().max().unwrap_or(0) as f32;
    let mut stops = Vec::new();
    let mut a = a0;
    while a < a1 {
        stops.push(a);
        a += if a - a0 < most || a1 - a < most + 8.0 { 1.5 } else { 8.0 };
    }
    stops.push(a1);
    let mut mesh = Mesh::default();
    for (i, along) in stops.iter().enumerate() {
        let (near, far) = (c0 + cut(*along, corners[0]), c1 - cut(*along, corners[1]));
        for k in 0..=ACROSS {
            let across = near + (far - near).max(0.0) * k as f32 / ACROSS as f32;
            let pos = if vert { Pos2::new(across, *along) } else { Pos2::new(*along, across) };
            mesh.colored_vertex(pos, color(*along, across));
        }
        if i > 0 {
            let n = (ACROSS + 1) as u32;
            let base = (i as u32 - 1) * n;
            for k in 0..ACROSS as u32 {
                mesh.add_triangle(base + k, base + k + 1, base + n + k);
                mesh.add_triangle(base + k + 1, base + n + k + 1, base + n + k);
            }
        }
    }
    Shape::mesh(mesh)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(ctx: &egui::Context, time: f64, events: Vec<egui::Event>) -> (bool, bool) {
        let bar = Rect::from_min_max(Pos2::ZERO, Pos2::new(800.0, 36.0));
        let mut lit = false;
        let mut out = ctx.run_ui(egui::RawInput { time: Some(time), events, ..Default::default() }, |ui| {
            lit = Light::new(ui.ctx(), 0, bar, true, None, true).is_some();
        });
        out.textures_delta.clear();
        (lit, ctx.has_requested_repaint())
    }

    #[test]
    fn follows_the_pointer_then_rests() {
        let ctx = egui::Context::default();
        frame(&ctx, 0.0, vec![egui::Event::PointerMoved(Pos2::new(200.0, 18.0))]);
        for i in 1..40 {
            frame(&ctx, i as f64 * 0.05, Vec::new());
        }
        assert_eq!(frame(&ctx, 2.0, Vec::new()), (true, false), "still and lit: no more frames");
        frame(&ctx, 2.05, vec![egui::Event::PointerGone]);
        for i in 1..40 {
            frame(&ctx, 2.05 + i as f64 * 0.05, Vec::new());
        }
        assert_eq!(frame(&ctx, 5.0, Vec::new()), (false, false), "gone: nothing lit, no more frames");
    }
}
