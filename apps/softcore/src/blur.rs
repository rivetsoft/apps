//! Blur behind see-through windows and shell surfaces.
//!
//! What is behind is drawn into a picture of its own, blurred there (shrunk by halves and
//! grown back, each step smearing a little: cheap, and soft at any strength), and the piece
//! behind each window is drawn under it. Two such pictures a display: the wallpaper, which
//! is all there is behind a tiled window and changes rarely, so its blur is made once and
//! kept; and everything under the shell's panels, windows included, made again only when
//! something under them changed.
//!
//! Under Glass, the last step also squeezes the picture into a band of lightness (`Band`), so
//! text on the glass over it reads. The piece under a window has the window's round corners.
//! Drawing in software, pieces come from the picture at half the size, skipping its last and
//! dearest step.

use std::collections::HashMap;

use smithay::backend::allocator::Fourcc;
use smithay::backend::renderer::damage::OutputDamageTracker;
use smithay::backend::renderer::element::texture::TextureRenderElement;
use smithay::backend::renderer::element::{Element, Id, Kind, RenderElement};
use smithay::backend::renderer::gles::{GlesError, GlesFrame, GlesRenderer, GlesTexProgram, GlesTexture, Uniform, UniformName, UniformType};
use smithay::backend::renderer::utils::{CommitCounter, DamageSet, OpaqueRegions};
use smithay::backend::renderer::{Bind, Color32F, Frame, Offscreen, Renderer, Texture};
use smithay::utils::{Buffer, Logical, Physical, Point, Rectangle, Scale, Size, Transform};

use crate::glass::Band;
use crate::layout::Rect;
use crate::render::Elem;

const HEAD: &str = r#"#version 100

//_DEFINES_

#if defined(EXTERNAL)
#extension GL_OES_EGL_image_external : require
#endif

precision highp float;
#if defined(EXTERNAL)
uniform samplerExternalOES tex;
#else
uniform sampler2D tex;
#endif

uniform float alpha;
varying vec2 v_coords;
uniform vec2 u_half;
uniform float u_offset;
uniform vec2 u_band;
uniform float u_saturation;

// The colors raised, then squeezed into the band (left as they are but in the last step).
vec4 finish(vec3 c) {
    float l = dot(c, vec3(0.2126, 0.7152, 0.0722));
    c = clamp(mix(vec3(l), c, u_saturation), 0.0, 1.0);
    return vec4(u_band.x + c * (u_band.y - u_band.x), 1.0) * alpha;
}
"#;

const DOWN: &str = r#"
void main() {
    vec2 o = u_half * u_offset;
    vec4 sum = texture2D(tex, v_coords) * 4.0;
    sum += texture2D(tex, v_coords - o);
    sum += texture2D(tex, v_coords + o);
    sum += texture2D(tex, v_coords + vec2(o.x, -o.y));
    sum += texture2D(tex, v_coords - vec2(o.x, -o.y));
    gl_FragColor = finish((sum / 8.0).rgb);
}
"#;

const UP: &str = r#"
void main() {
    vec2 o = u_half * u_offset;
    vec4 sum = texture2D(tex, v_coords + vec2(-o.x * 2.0, 0.0));
    sum += texture2D(tex, v_coords + vec2(-o.x, o.y)) * 2.0;
    sum += texture2D(tex, v_coords + vec2(0.0, o.y * 2.0));
    sum += texture2D(tex, v_coords + vec2(o.x, o.y)) * 2.0;
    sum += texture2D(tex, v_coords + vec2(o.x * 2.0, 0.0));
    sum += texture2D(tex, v_coords + vec2(o.x, -o.y)) * 2.0;
    sum += texture2D(tex, v_coords + vec2(0.0, -o.y * 2.0));
    sum += texture2D(tex, v_coords + vec2(-o.x, -o.y)) * 2.0;
    gl_FragColor = finish((sum / 12.0).rgb);
}
"#;

/// A piece cut with round corners: those of the box (in the texture's coordinates, 0 to 1)
/// whose size in pixels is `u_px`, with a radius of `u_radius` pixels.
const ROUND: &str = r#"#version 100

//_DEFINES_

#if defined(EXTERNAL)
#extension GL_OES_EGL_image_external : require
#endif

precision highp float;
#if defined(EXTERNAL)
uniform samplerExternalOES tex;
#else
uniform sampler2D tex;
#endif

uniform float alpha;
varying vec2 v_coords;
uniform vec4 u_box;
uniform vec2 u_px;
uniform float u_radius;

void main() {
    vec2 p = (v_coords - u_box.xy) / (u_box.zw - u_box.xy) * u_px;
    vec2 q = abs(p - u_px * 0.5) - u_px * 0.5 + u_radius;
    float d = length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - u_radius;
    gl_FragColor = texture2D(tex, v_coords) * alpha * clamp(0.5 - d, 0.0, 1.0);
}
"#;

#[derive(Clone, Debug)]
pub struct Programs {
    down: GlesTexProgram,
    up: GlesTexProgram,
    round: GlesTexProgram,
}

impl Programs {
    pub fn compile(renderer: &mut GlesRenderer) -> Option<Programs> {
        let names = || [UniformName::new("u_half", UniformType::_2f), UniformName::new("u_offset", UniformType::_1f), UniformName::new("u_band", UniformType::_2f), UniformName::new("u_saturation", UniformType::_1f)];
        let down = renderer.compile_custom_texture_shader(format!("{HEAD}{DOWN}"), &names());
        let up = renderer.compile_custom_texture_shader(format!("{HEAD}{UP}"), &names());
        let round = renderer.compile_custom_texture_shader(ROUND, &[UniformName::new("u_box", UniformType::_4f), UniformName::new("u_px", UniformType::_2f), UniformName::new("u_radius", UniformType::_1f)]);
        match (down, up, round) {
            (Ok(down), Ok(up), Ok(round)) => Some(Programs { down, up, round }),
            (d, u, r) => {
                tracing::warn!("the blur shaders didn't compile ({:?} {:?} {:?}): nothing is blurred", d.err(), u.err(), r.err());
                None
            }
        }
    }
}

/// How a picture is blurred: how strongly, into which band, and whether it stops at half the size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct How {
    pub strength: i32,
    pub band: Band,
    pub half: bool,
}

/// How many times a strength (1 to 10) halves the picture, and how far each step reaches.
fn steps(strength: i32) -> (usize, f32) {
    let s = strength.clamp(1, 10);
    // Each halving doubles the reach; the half steps between come from reaching a little
    // further, never so far that the smear shows its samples.
    ((1 + s / 2) as usize, 1.0 + (s % 2) as f32 * 0.5)
}

/// Who a piece of a blurred picture is drawn for: each needs a name of its own in a frame.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum For {
    /// A window, and which piece of what it asked for.
    Window(u32, u32),
    Layer(u32),
    /// One of Softcore's own surfaces, by its place in the frame.
    Own(u32),
}

/// What is behind, sharp and blurred, for one display.
pub struct Backdrop {
    size: Size<i32, Physical>,
    scale: f64,
    strength: i32,
    band: Band,
    /// Pieces come from the picture at half the size (`small[0]`): drawing in software, the
    /// last step, at the full size, costs as much as all the others.
    half: bool,
    tracker: OutputDamageTracker,
    sharp: GlesTexture,
    /// Half the size, a quarter, …
    small: Vec<GlesTexture>,
    blurred: GlesTexture,
    /// A name for each piece drawn, new whenever the picture is: that is how what is drawn
    /// over it learns it has to be drawn again.
    ids: HashMap<For, Id>,
    fresh: bool,
}

fn one(renderer: &mut GlesRenderer, from: &GlesTexture, to: &mut GlesTexture, program: &GlesTexProgram, offset: f32, band: Band) -> Option<()> {
    let (src, size) = (from.size(), to.size());
    let dest = Rectangle::<i32, Physical>::from_size((size.w, size.h).into());
    let mut fb = renderer.bind(to).ok()?;
    let mut frame = renderer.render(&mut fb, dest.size, Transform::Normal).ok()?;
    frame.clear(Color32F::BLACK, &[dest]).ok()?;
    let uniforms = [Uniform::new("u_half", [0.5 / src.w as f32, 0.5 / src.h as f32]), Uniform::new("u_offset", offset), Uniform::new("u_band", [band.lo, band.hi]), Uniform::new("u_saturation", band.saturation)];
    frame.render_texture_from_to(from, Rectangle::from_size((src.w as f64, src.h as f64).into()), dest, &[dest], &[], Transform::Normal, 1.0, Some(program), &uniforms).ok()?;
    let _ = frame.finish().ok()?;
    Some(())
}

impl Backdrop {
    fn new(renderer: &mut GlesRenderer, size: Size<i32, Physical>, scale: f64, how: How) -> Option<Backdrop> {
        if !crate::capture::drawable(size) {
            return None;
        }
        let mut make = |by: i32| -> Option<GlesTexture> { renderer.create_buffer(Fourcc::Abgr8888, ((size.w / by).max(1), (size.h / by).max(1)).into()).ok() };
        let sharp = make(1)?;
        let small = (1..=steps(how.strength).0).map(|i| make(1 << i)).collect::<Option<Vec<_>>>()?;
        // At half the size, the last step's picture is the first small one.
        let blurred = if how.half { small[0].clone() } else { make(1)? };
        Some(Backdrop { size, scale, strength: how.strength, band: how.band, half: how.half, tracker: OutputDamageTracker::new(size, scale, Transform::Normal), sharp, small, blurred, ids: HashMap::new(), fresh: true })
    }

    fn how(&self) -> How {
        How { strength: self.strength, band: self.band, half: self.half }
    }

    /// Bring the picture up to date with what is behind now. Nothing is done when nothing
    /// there changed.
    fn update(&mut self, renderer: &mut GlesRenderer, programs: &Programs, elements: &[Elem], clear: [f32; 4]) -> Option<()> {
        let age = if std::mem::take(&mut self.fresh) { 0 } else { 1 };
        let changed = {
            let mut fb = renderer.bind(&mut self.sharp).ok()?;
            self.tracker.render_output(renderer, &mut fb, age, elements, clear).ok()?.damage.is_some()
        };
        if !changed {
            return Some(());
        }
        let offset = steps(self.strength).1;
        let n = self.small.len();
        // The band goes into whichever step is the last: the one to the full size, or at half
        // the size the one into the first small picture (a step down when it is the only one).
        let (band, half) = (self.band, self.half);
        let into_first = |down: bool| if half && down == (n == 1) { band } else { Band::NONE };
        one(renderer, &self.sharp, &mut self.small[0], &programs.down, offset, into_first(true))?;
        for i in 1..n {
            let (a, b) = self.small.split_at_mut(i);
            one(renderer, &a[i - 1], &mut b[0], &programs.down, offset, Band::NONE)?;
        }
        for i in (1..n).rev() {
            let band = if i == 1 { into_first(false) } else { Band::NONE };
            let (a, b) = self.small.split_at_mut(i);
            one(renderer, &b[0], &mut a[i - 1], &programs.up, offset, band)?;
        }
        if !half {
            one(renderer, &self.small[0], &mut self.blurred, &programs.up, offset, band)?;
        }
        self.ids.clear();
        Some(())
    }

    /// The piece of the blurred picture behind `rect` (in the display's own logical pixels),
    /// with the round corners of `round` (a rectangle and its corners' radius) when given.
    pub fn piece(&mut self, renderer: &GlesRenderer, programs: &Programs, who: For, rect: Rect, alpha: f32, round: Option<(Rect, i32)>) -> Option<Elem> {
        // Only what is on the display: there is no picture of anything else.
        let whole = self.size.to_f64().to_logical(self.scale);
        let (x0, y0) = (rect.x.max(0), rect.y.max(0));
        let (x1, y1) = ((rect.x + rect.w).min(whole.w.ceil() as i32), (rect.y + rect.h).min(whole.h.ceil() as i32));
        if x1 <= x0 || y1 <= y0 || alpha <= 0.0 {
            return None;
        }
        let id = self.ids.entry(who).or_insert_with(Id::new).clone();
        let at = Point::<f64, Logical>::from((x0 as f64, y0 as f64)).to_physical(self.scale);
        // The picture's pixels for each logical one: the display's scale, halved at half the size.
        let has = self.blurred.size();
        let (sx, sy) = (self.scale * has.w as f64 / self.size.w as f64, self.scale * has.h as f64 / self.size.h as f64);
        let src = Rectangle::<f64, Logical>::new((x0 as f64 * sx, y0 as f64 * sy).into(), ((x1 - x0) as f64 * sx, (y1 - y0) as f64 * sy).into());
        let element = TextureRenderElement::from_static_texture(id, renderer.context_id(), at, self.blurred.clone(), 1, Transform::Normal, Some(alpha), Some(src), Some((x1 - x0, y1 - y0).into()), None, Kind::Unspecified);
        let Some((r, radius)) = round.filter(|(r, radius)| *radius > 0 && r.w > 0 && r.h > 0) else { return Some(Elem::Texture(element)) };
        let (w, h) = (whole.w as f32, whole.h as f32);
        let uniforms = vec![Uniform::new("u_box", [r.x as f32 / w, r.y as f32 / h, (r.x + r.w) as f32 / w, (r.y + r.h) as f32 / h]), Uniform::new("u_px", [(r.w as f64 * self.scale) as f32, (r.h as f64 * self.scale) as f32]), Uniform::new("u_radius", (radius as f64 * self.scale) as f32)];
        Some(Elem::Piece(Piece { inner: element, texture: self.blurred.clone(), program: programs.round.clone(), uniforms }))
    }
}

/// A piece of a blurred picture cut with round corners. It keeps its name from one frame to
/// the next, so it is drawn again only when the picture or where it goes changed.
#[derive(Debug)]
pub struct Piece {
    inner: TextureRenderElement<GlesTexture>,
    texture: GlesTexture,
    program: GlesTexProgram,
    uniforms: Vec<Uniform<'static>>,
}

impl Element for Piece {
    fn id(&self) -> &Id {
        self.inner.id()
    }
    fn current_commit(&self) -> CommitCounter {
        self.inner.current_commit()
    }
    fn geometry(&self, scale: Scale<f64>) -> Rectangle<i32, Physical> {
        self.inner.geometry(scale)
    }
    fn transform(&self) -> Transform {
        self.inner.transform()
    }
    fn src(&self) -> Rectangle<f64, Buffer> {
        self.inner.src()
    }
    fn damage_since(&self, scale: Scale<f64>, commit: Option<CommitCounter>) -> DamageSet<i32, Physical> {
        self.inner.damage_since(scale, commit)
    }
    /// The corners show what is under them.
    fn opaque_regions(&self, _: Scale<f64>) -> OpaqueRegions<i32, Physical> {
        OpaqueRegions::default()
    }
    fn alpha(&self) -> f32 {
        self.inner.alpha()
    }
    fn kind(&self) -> Kind {
        self.inner.kind()
    }
}

impl RenderElement<GlesRenderer> for Piece {
    fn draw(&self, frame: &mut GlesFrame<'_, '_>, src: Rectangle<f64, Buffer>, dst: Rectangle<i32, Physical>, damage: &[Rectangle<i32, Physical>], opaque: &[Rectangle<i32, Physical>], _: Option<&smithay::utils::user_data::UserDataMap>) -> Result<(), GlesError> {
        frame.render_texture_from_to(&self.texture, src, dst, damage, opaque, self.transform(), self.alpha(), Some(&self.program), &self.uniforms)
    }
}

/// The rectangles a surface asked to have blurred behind it (its own coordinates), cut to
/// `within`: those it added, less those it took away.
pub fn region(asked: &smithay::wayland::compositor::RegionAttributes, within: Rectangle<i32, Logical>) -> Vec<Rectangle<i32, Logical>> {
    use smithay::wayland::compositor::RectangleKind;
    let mut out: Vec<Rectangle<i32, Logical>> = Vec::new();
    for (kind, r) in &asked.rects {
        match kind {
            RectangleKind::Add => out.extend(r.intersection(within)),
            RectangleKind::Subtract => out = out.into_iter().flat_map(|o| o.subtract_rect(*r)).collect(),
        }
    }
    out
}

/// The blurred pictures of one display.
#[derive(Default)]
pub struct Behind {
    /// The wallpaper: what is behind every window.
    pub wall: Option<Backdrop>,
    /// Everything under the shell's panels.
    pub scene: Option<Backdrop>,
}

#[derive(Default)]
pub struct Blur {
    pub programs: Option<Programs>,
    pub outputs: HashMap<String, Behind>,
}

/// Bring one of a display's pictures up to date, making it first when there is none of the
/// right size and kind. None when it couldn't be made: then nothing is blurred.
#[allow(clippy::too_many_arguments)]
pub fn update(slot: &mut Option<Backdrop>, renderer: &mut GlesRenderer, programs: &Programs, size: Size<i32, Physical>, scale: f64, how: How, elements: &[Elem], clear: [f32; 4]) {
    if slot.as_ref().is_none_or(|b| b.size != size || b.scale != scale || b.how() != how) {
        *slot = Backdrop::new(renderer, size, scale, how);
    }
    if let Some(b) = slot
        && b.update(renderer, programs, elements, clear).is_none()
    {
        *slot = None;
    }
}

#[cfg(test)]
mod tests {
    use smithay::wayland::compositor::{RectangleKind, RegionAttributes};

    use super::*;

    #[test]
    fn a_region_is_what_was_added_less_what_was_taken_away() {
        let r = |x, y, w, h| Rectangle::<i32, Logical>::new((x, y).into(), (w, h).into());
        let within = r(0, 0, 100, 50);
        let asked = RegionAttributes { rects: vec![(RectangleKind::Add, r(-10, -10, 200, 200)), (RectangleKind::Subtract, r(0, 0, 10, 10))] };
        let got = region(&asked, within);
        let area: i32 = got.iter().map(|g| g.size.w * g.size.h).sum();
        assert_eq!(area, 100 * 50 - 100);
        assert!(got.iter().all(|g| g.intersection(r(0, 0, 10, 10)).is_none() && within.contains_rect(*g)));
        assert!(region(&RegionAttributes { rects: Vec::new() }, within).is_empty());
    }

    #[test]
    fn stronger_blurs_halve_more() {
        assert_eq!(steps(1).0, 1);
        assert!(steps(10).0 > steps(5).0);
        assert_eq!(steps(-3), steps(1));
    }
}
