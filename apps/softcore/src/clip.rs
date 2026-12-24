//! Windows' round corners. The border's ring has round inner corners, but a window under it
//! is square, and where the ring's curve is wider than the ring the window's corner pokes out
//! past it. So a window's surfaces, its title bar and the popups inside it are cut to the
//! rounded box the ring's inner edge draws, with the same smoothing, and nothing shows
//! between the two.
//!
//! What a client draws past its window, under the ring (its own shadow or outline), is cut to
//! the ring's outer edge at the corners, so no square tip shows outside the curve there
//! either. Further out its shadow is left as it is, and so is a menu reaching past the window.
//!
//! Only the squares at the corners go through the cutting shader. The rest of each surface is
//! drawn as before, opaque where it was, so a window costs a few hundred pixels more whatever
//! its size.

use smithay::backend::renderer::Frame;
use smithay::backend::renderer::element::{Element, Id, Kind, RenderElement, UnderlyingStorage};
use smithay::backend::renderer::gles::{GlesError, GlesFrame, GlesRenderer, GlesTexProgram, Uniform, UniformName, UniformType};
use smithay::backend::renderer::utils::{CommitCounter, DamageSet, OpaqueRegions};
use smithay::utils::user_data::UserDataMap;
use smithay::utils::{Buffer, Logical, Physical, Point, Rectangle, Scale, Transform};

use crate::layout::Rect;
use crate::render::Elem;

/// A texture drawn with what lies outside two rounded boxes' corners left out: the window's
/// (`u_half`, `u_radius`) and the ring's outer edge (`u_outer`, `u_round`). They are worked
/// out where the border's shader works them out: in logical pixels across the border's area,
/// from the fragment's place on the display (`u_x`, `u_y` take `gl_FragCoord` there, with the
/// area's middle at 0). The boxes' straight edges are left as the plain texture draws them, so
/// a corner joins the rest of the window without a seam.
const SHADER: &str = r#"#version 100

//_DEFINES_

#if defined(EXTERNAL)
#extension GL_OES_EGL_image_external : require
#endif

#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
#if defined(EXTERNAL)
uniform samplerExternalOES tex;
#else
uniform sampler2D tex;
#endif

uniform float alpha;
varying vec2 v_coords;
#if defined(DEBUG_FLAGS)
uniform float tint;
#endif
uniform vec3 u_x;
uniform vec3 u_y;
uniform vec2 u_half;
uniform float u_radius;
uniform vec2 u_outer;
uniform float u_round;

float rounded(vec2 p, vec2 half_size, float r) {
    vec2 q = abs(p) - half_size + r;
    return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r;
}

// How much of the pixel at p a box's round corners keep, of what its square corners would.
float corner(vec2 p, vec2 half_size, float r) {
    float edge = clamp(0.5 - rounded(p, half_size, 0.0), 0.0, 1.0);
    float cut = clamp(0.5 - rounded(p, half_size, r), 0.0, 1.0);
    return edge > 0.0 ? min(cut / edge, 1.0) : 1.0;
}

void main() {
    vec4 color = texture2D(tex, v_coords);
#if defined(NO_ALPHA)
    color = vec4(color.rgb, 1.0);
#endif
    vec3 f = vec3(gl_FragCoord.xy, 1.0);
    vec2 p = vec2(dot(u_x, f), dot(u_y, f));
    color *= alpha * min(corner(p, u_half, u_radius), corner(p, u_outer, u_round));
#if defined(DEBUG_FLAGS)
    if (tint == 1.0)
        color = vec4(0.0, 0.2, 0.0, 0.2) + color * 0.8;
#endif
    gl_FragColor = color;
}
"#;

pub fn compile(renderer: &mut GlesRenderer) -> Option<GlesTexProgram> {
    let names = [UniformName::new("u_x", UniformType::_3f), UniformName::new("u_y", UniformType::_3f), UniformName::new("u_half", UniformType::_2f), UniformName::new("u_radius", UniformType::_1f), UniformName::new("u_outer", UniformType::_2f), UniformName::new("u_round", UniformType::_1f)];
    renderer.compile_custom_texture_shader(SHADER, &names).map_err(|e| tracing::warn!("the round corners' shader didn't compile ({e:?}): windows keep square corners under their borders")).ok()
}

/// The rounded box a window is cut to, on one display.
#[derive(Clone, Debug, PartialEq)]
pub struct Shape {
    /// The border's whole area on the display, and its size in logical pixels.
    area: Rectangle<i32, Physical>,
    size: (f64, f64),
    /// How far in from the area's edge the box is (the border's width), its corners' radius,
    /// and the ring's outer corners' radius, in logical pixels.
    inset: f64,
    radius: f64,
    outer: f64,
    /// How far past the ring's inner edge the window still shows, under the ring: the ring's
    /// smoothing is drawn over the window, not over what is behind it, so no faint line of
    /// the wallpaper shows round the curve.
    grow: f64,
    /// The squares at the box's corners, where it is cut, reaching out to the area's edge; on
    /// the display.
    corners: Vec<Rectangle<i32, Physical>>,
}

impl Shape {
    /// The box `rect` (logical, as the border is given it), inside a border `width` wide whose
    /// outer corners have `radius`: the ring's inner edge. None when it has square corners.
    pub fn new(rect: Rect, width: i32, radius: i32, scale: Scale<f64>) -> Option<Shape> {
        let width = width.max(0);
        let inner = (radius - width).max(0);
        if inner == 0 || rect.w <= 0 || rect.h <= 0 {
            return None;
        }
        let area = Rectangle::<i32, Logical>::new((rect.x - width, rect.y - width).into(), (rect.w + 2 * width, rect.h + 2 * width).into());
        let window: Rectangle<i32, Physical> = Rectangle::<i32, Logical>::new((rect.x, rect.y).into(), (rect.w, rect.h).into()).to_physical_precise_round(scale);
        // Wide enough for the curve and its smoothing, and never overlapping: a pixel drawn
        // twice would be drawn twice as strong.
        let s = scale.x.max(scale.y);
        let side = ((inner as f64 + 1.0) * s).ceil() as i32 + 1;
        let out = ((width as f64 + 1.0) * s).ceil() as i32;
        let (left, top) = (side.min(window.size.w / 2), side.min(window.size.h / 2));
        let (right, bottom) = (side.min(window.size.w - left), side.min(window.size.h - top));
        let (x0, y0, x1, y1) = (window.loc.x - out, window.loc.y - out, window.loc.x + window.size.w + out, window.loc.y + window.size.h + out);
        let (left, top, right, bottom) = (left + out, top + out, right + out, bottom + out);
        let corners = [Rectangle::new((x0, y0).into(), (left, top).into()), Rectangle::new((x1 - right, y0).into(), (right, top).into()), Rectangle::new((x0, y1 - bottom).into(), (left, bottom).into()), Rectangle::new((x1 - right, y1 - bottom).into(), (right, bottom).into())];
        Some(Shape {
            area: area.to_physical_precise_round(scale),
            size: (area.size.w as f64, area.size.h as f64),
            inset: width as f64,
            radius: inner as f64,
            outer: radius.max(inner) as f64,
            grow: (width as f64 - 1.0).clamp(0.0, 1.0),
            corners: corners.into_iter().filter(|r| !r.is_empty()).collect(),
        })
    }

    /// `e` cut to the box where it covers a corner, or as it is where it doesn't.
    pub fn cut(&self, program: &GlesTexProgram, e: Elem, scale: Scale<f64>) -> Elem {
        if !matches!(e, Elem::Surface(_) | Elem::Memory(_) | Elem::Scaled(_) | Elem::Cropped(_) | Elem::Texture(_)) {
            return e;
        }
        let at = e.geometry(scale);
        if !self.corners.iter().any(|c| c.overlaps(at)) {
            return e;
        }
        Elem::Clipped(Clipped { inner: Box::new(e), shape: self.clone(), program: program.clone() })
    }

    /// As `cut`, for a popup: cut only when it lies within the window, as part of it. One
    /// reaching past the window's edge floats over it and keeps its own corners.
    pub fn cut_inside(&self, program: &GlesTexProgram, e: Elem, scale: Scale<f64>, window: Rectangle<i32, Physical>) -> Elem {
        if window.contains_rect(e.geometry(scale)) { self.cut(program, e, scale) } else { e }
    }

    /// The uniforms that take a fragment's place in `frame` to the box's logical pixels.
    fn uniforms(&self, frame: &GlesFrame<'_, '_>) -> Vec<Uniform<'static>> {
        let to_display = from_fragment(frame);
        // From the display to logical pixels across the area, with its middle at 0.
        let (kx, ky) = (self.size.0 / self.area.size.w.max(1) as f64, self.size.1 / self.area.size.h.max(1) as f64);
        let x = [to_display[0][0] * kx, to_display[0][1] * kx, (to_display[0][2] - self.area.loc.x as f64) * kx - self.size.0 / 2.0];
        let y = [to_display[1][0] * ky, to_display[1][1] * ky, (to_display[1][2] - self.area.loc.y as f64) * ky - self.size.1 / 2.0];
        let half = [(self.size.0 / 2.0 - self.inset + self.grow) as f32, (self.size.1 / 2.0 - self.inset + self.grow) as f32];
        vec![
            Uniform::new("u_x", x.map(|v| v as f32)),
            Uniform::new("u_y", y.map(|v| v as f32)),
            Uniform::new("u_half", half),
            Uniform::new("u_radius", (self.radius + self.grow) as f32),
            Uniform::new("u_outer", [(self.size.0 / 2.0) as f32, (self.size.1 / 2.0) as f32]),
            Uniform::new("u_round", self.outer as f32),
        ]
    }
}

/// The affine map from `gl_FragCoord` to where on the display (physical pixels, before the
/// display's transform) a fragment of `frame` is: the inverse of its projection and viewport.
fn from_fragment(frame: &GlesFrame<'_, '_>) -> [[f64; 3]; 2] {
    let m = frame.projection().map(|v| v as f64);
    // Column-major: ndc = [a c; b d] p + t.
    let (a, b, c, d, tx, ty) = (m[0], m[1], m[3], m[4], m[6], m[7]);
    let size = frame.output_size();
    let (w, h) = match frame.transformation() {
        Transform::_90 | Transform::_270 | Transform::Flipped90 | Transform::Flipped270 => (size.h, size.w),
        _ => (size.w, size.h),
    };
    let (sx, sy) = (2.0 / w.max(1) as f64, 2.0 / h.max(1) as f64);
    let det = a * d - b * c;
    if det.abs() < 1e-12 {
        return [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    }
    let (i00, i01, i10, i11) = (d / det, -c / det, -b / det, a / det);
    // ndc = f * s - 1, so p = inverse * (f * s - 1 - t).
    let (ox, oy) = (-1.0 - tx, -1.0 - ty);
    [[i00 * sx, i01 * sy, i00 * ox + i01 * oy], [i10 * sx, i11 * sy, i10 * ox + i11 * oy]]
}

/// An element drawn with a window's corners cut round. It is never offered to the display as
/// it is, since the display wouldn't cut it.
pub struct Clipped {
    inner: Box<Elem>,
    shape: Shape,
    program: GlesTexProgram,
}

impl Clipped {
    pub fn inner(&self) -> &Elem {
        &self.inner
    }

    /// The element as it was before it was cut.
    pub fn into_inner(self) -> Elem {
        *self.inner
    }

    /// The corners, from `at`'s corner.
    fn corners(&self, at: Point<i32, Physical>) -> impl Iterator<Item = Rectangle<i32, Physical>> + '_ {
        self.shape.corners.iter().map(move |c| Rectangle::new(c.loc - at, c.size))
    }
}

impl std::fmt::Debug for Clipped {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Clipped").field("id", self.inner.id()).field("shape", &self.shape).finish()
    }
}

impl Element for Clipped {
    fn id(&self) -> &Id {
        self.inner.id()
    }

    fn current_commit(&self) -> CommitCounter {
        self.inner.current_commit()
    }

    fn location(&self, scale: Scale<f64>) -> Point<i32, Physical> {
        self.inner.location(scale)
    }

    fn src(&self) -> Rectangle<f64, Buffer> {
        self.inner.src()
    }

    fn transform(&self) -> Transform {
        self.inner.transform()
    }

    fn geometry(&self, scale: Scale<f64>) -> Rectangle<i32, Physical> {
        self.inner.geometry(scale)
    }

    fn damage_since(&self, scale: Scale<f64>, commit: Option<CommitCounter>) -> DamageSet<i32, Physical> {
        self.inner.damage_since(scale, commit)
    }

    /// What was opaque, but for the corners: what is under them shows there now.
    fn opaque_regions(&self, scale: Scale<f64>) -> OpaqueRegions<i32, Physical> {
        let opaque = self.inner.opaque_regions(scale);
        if opaque.is_empty() {
            return opaque;
        }
        let at = self.geometry(scale).loc;
        Rectangle::subtract_rects_many(opaque.iter().copied(), self.corners(at)).into_iter().collect()
    }

    fn alpha(&self) -> f32 {
        self.inner.alpha()
    }

    fn kind(&self) -> Kind {
        self.inner.kind()
    }
}

impl RenderElement<GlesRenderer> for Clipped {
    fn draw(&self, frame: &mut GlesFrame<'_, '_>, src: Rectangle<f64, Buffer>, dst: Rectangle<i32, Physical>, damage: &[Rectangle<i32, Physical>], opaque_regions: &[Rectangle<i32, Physical>], cache: Option<&UserDataMap>) -> Result<(), GlesError> {
        let corners: Vec<_> = self.corners(dst.loc).collect();
        let cut: Vec<_> = damage.iter().flat_map(|d| corners.iter().filter_map(move |c| c.intersection(*d))).collect();
        let rest = if cut.is_empty() { damage.to_vec() } else { Rectangle::subtract_rects_many(damage.iter().copied(), corners.iter().copied()) };
        if !rest.is_empty() {
            RenderElement::<GlesRenderer>::draw(&*self.inner, frame, src, dst, &rest, opaque_regions, cache)?;
        }
        if cut.is_empty() {
            return Ok(());
        }
        frame.override_default_tex_program(self.program.clone(), self.shape.uniforms(frame));
        let drawn = RenderElement::<GlesRenderer>::draw(&*self.inner, frame, src, dst, &cut, opaque_regions, cache);
        frame.clear_tex_program_override();
        drawn
    }

    fn underlying_storage(&self, _renderer: &mut GlesRenderer) -> Option<UnderlyingStorage<'_>> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smithay::backend::allocator::Fourcc;
    use smithay::backend::renderer::damage::OutputDamageTracker;
    use smithay::backend::renderer::element::texture::TextureRenderElement;
    use smithay::backend::renderer::gles::GlesTexture;
    use smithay::backend::renderer::{Bind, ImportMem, Offscreen, Renderer};
    use smithay::utils::Size;

    /// How much of a pixel the border's ring leaves uncovered on its inside, and how much of
    /// it lies inside the ring's outer edge, worked out as its shader does.
    fn ring(px: f64, py: f64, rect: Rect, width: i32, radius: i32, scale: f64) -> (f64, f64) {
        let (aw, ah) = ((rect.w + 2 * width) as f64, (rect.h + 2 * width) as f64);
        let area: Rectangle<i32, Physical> = Rectangle::<i32, Logical>::new((rect.x - width, rect.y - width).into(), (rect.w + 2 * width, rect.h + 2 * width).into()).to_physical_precise_round(scale);
        // From physical pixels to logical ones across the area, with its middle at 0.
        let (x, y) = ((px + 0.5 - area.loc.x as f64) / area.size.w as f64 * aw - aw / 2.0, (py + 0.5 - area.loc.y as f64) / area.size.h as f64 * ah - ah / 2.0);
        let (hx, hy, r) = (aw / 2.0 - width as f64, ah / 2.0 - width as f64, (radius - width).max(0) as f64);
        let rounded = |hx: f64, hy: f64, r: f64| {
            let (qx, qy) = (x.abs() - hx + r, y.abs() - hy + r);
            qx.max(qy).min(0.0) + (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() - r
        };
        let w = width as f64;
        ((0.5 - rounded(hx, hy, r)).clamp(0.0, 1.0), (0.5 - rounded(hx + w, hy + w, radius as f64)).clamp(0.0, 1.0))
    }

    /// A white window `rect` (logical) whose client draws `margin` past it all round (a shadow),
    /// cut round and drawn at `scale` onto a frame turned by `transform`: each pixel's alpha,
    /// as the display has them before its turn, row by row.
    fn draw(renderer: &mut GlesRenderer, rect: Rect, margin: i32, width: i32, radius: i32, scale: f64, transform: Transform) -> (Size<i32, Physical>, Vec<u8>) {
        let program = compile(renderer).expect("the shader compiles");
        let window: Rectangle<i32, Physical> = Rectangle::<i32, Logical>::new((rect.x - margin, rect.y - margin).into(), (rect.w + 2 * margin, rect.h + 2 * margin).into()).to_physical_precise_round(scale);
        let white = vec![255u8; (window.size.w * window.size.h * 4) as usize];
        let texture = renderer.import_memory(&white, Fourcc::Abgr8888, (window.size.w, window.size.h).into(), false).unwrap();
        let e = Elem::Texture(TextureRenderElement::from_static_texture(Id::new(), renderer.context_id(), window.loc.to_f64(), texture, 1, Transform::Normal, None, None, None, None, Kind::Unspecified));
        let shape = Shape::new(rect, width, radius, Scale::from(scale)).expect("round corners");
        let e = shape.cut(&program, e, Scale::from(scale));
        assert!(matches!(e, Elem::Clipped(_)));
        let screen: Size<i32, Physical> = (window.loc.x * 2 + window.size.w, window.loc.y * 2 + window.size.h).into();
        let buffer = transform.transform_size(screen);
        let mut target: GlesTexture = renderer.create_buffer(Fourcc::Abgr8888, (buffer.w, buffer.h).into()).unwrap();
        let mut pixels = vec![0u8; (buffer.w * buffer.h * 4) as usize];
        let mut fb = renderer.bind(&mut target).unwrap();
        OutputDamageTracker::new(buffer, scale, transform).render_output(renderer, &mut fb, 0, &[e], [0.0, 0.0, 0.0, 0.0]).unwrap();
        let mut frame = renderer.render(&mut fb, buffer, Transform::Normal).unwrap();
        frame
            .with_context(|gl| unsafe {
                use smithay::backend::renderer::gles::ffi;
                gl.ReadPixels(0, 0, buffer.w, buffer.h, ffi::RGBA, ffi::UNSIGNED_BYTE, pixels.as_mut_ptr() as *mut _);
            })
            .unwrap();
        let _ = frame.finish();
        // Back to the display's way round, which is what `ring_inside` works in.
        let mut out = vec![0u8; (screen.w * screen.h) as usize];
        for y in 0..screen.h {
            for x in 0..screen.w {
                let at = transform.transform_rect_in(Rectangle::<i32, Physical>::new((x, y).into(), (1, 1).into()), &screen).loc;
                let (bx, by) = (at.x.clamp(0, buffer.w - 1), at.y.clamp(0, buffer.h - 1));
                out[(y * screen.w + x) as usize] = pixels[((by * buffer.w + bx) * 4 + 3) as usize];
            }
        }
        (screen, out)
    }

    /// At every scale the window reaches every pixel the ring leaves, and nothing reaches past
    /// the ring's outer curve, the client's own shadow included: no gap, and no square tip.
    /// Away from the corners nothing is cut, the shadow outside the ring included.
    #[test]
    fn the_cut_meets_the_ring_at_every_scale() {
        let Ok(mut renderer) = crate::backend::software_renderer() else {
            eprintln!("skipped: no software EGL here");
            return;
        };
        let (rect, margin) = (Rect::new(8, 8, 60, 40), 6);
        for scale in [1.0, 1.25, 1.5, 2.0] {
            let (screen, alpha) = draw(&mut renderer, rect, margin, 2, 12, scale, Transform::Normal);
            let window: Rectangle<i32, Physical> = Rectangle::<i32, Logical>::new((rect.x, rect.y).into(), (rect.w, rect.h).into()).to_physical_precise_round(scale);
            let drawn: Rectangle<i32, Physical> = Rectangle::<i32, Logical>::new((rect.x - margin, rect.y - margin).into(), (rect.w + 2 * margin, rect.h + 2 * margin).into()).to_physical_precise_round(scale);
            let mut cut = 0;
            for y in drawn.loc.y..drawn.loc.y + drawn.size.h {
                for x in drawn.loc.x..drawn.loc.x + drawn.size.w {
                    let got = alpha[(y * screen.w + x) as usize] as f64 / 255.0;
                    let (leaves, within) = ring(x as f64, y as f64, rect, 2, 12, scale);
                    let inside = window.contains(Point::from((x, y)));
                    if inside {
                        assert!(got >= leaves - 0.03, "scale {scale}: ({x}, {y}) is {got}, the ring leaves {leaves} uncovered");
                        if got < 0.5 {
                            cut += 1;
                        }
                    }
                    // Within the ring's square, nothing past its outer curve.
                    let near = (x as f64 + 0.5) > (rect.x - 2) as f64 * scale && (x as f64 + 0.5) < (rect.x + rect.w + 2) as f64 * scale && (y as f64 + 0.5) > (rect.y - 2) as f64 * scale && (y as f64 + 0.5) < (rect.y + rect.h + 2) as f64 * scale;
                    if near && within == 0.0 {
                        assert!(got <= 0.1, "scale {scale}: ({x}, {y}) is {got}, past the ring's outer curve");
                    }
                }
            }
            let r = 10.0 * scale;
            let expected = 4.0 * r * r * (1.0 - std::f64::consts::FRAC_PI_4);
            assert!(cut as f64 > expected * 0.4 && (cut as f64) < expected * 1.25 + 4.0, "scale {scale}: {cut} pixels cut, about {expected} expected");
            // Away from the corners the window and the shadow past the ring are drawn whole.
            let mid = |lx: f64, ly: f64| alpha[((ly * scale) as i32 * screen.w + (lx * scale) as i32) as usize];
            let (cx, cy) = ((rect.x + rect.w / 2) as f64, (rect.y + rect.h / 2) as f64);
            for (lx, ly) in [(cx, (rect.y - margin) as f64 + 0.5), (cx, rect.y as f64 + 0.5), ((rect.x - margin) as f64 + 0.5, cy), (cx, cy)] {
                assert_eq!(mid(lx, ly), 255, "scale {scale}: ({lx}, {ly}) is drawn whole");
            }
            assert_eq!(alpha[0], 0);
        }
    }

    /// On a display turned on its side the corners are cut where they are on the display.
    #[test]
    fn a_turned_display_has_its_corners_cut_in_place() {
        let Ok(mut renderer) = crate::backend::software_renderer() else {
            eprintln!("skipped: no software EGL here");
            return;
        };
        let rect = Rect::new(0, 0, 60, 40);
        let (_, straight) = draw(&mut renderer, rect, 0, 2, 12, 1.0, Transform::Normal);
        for transform in [Transform::_90, Transform::_270, Transform::Flipped180] {
            let (screen, turned) = draw(&mut renderer, rect, 0, 2, 12, 1.0, transform);
            assert_eq!(screen, (60, 40).into());
            assert_eq!(turned[0], 0, "{transform:?}: the top left corner is cut");
            assert_eq!(turned[59], 0, "{transform:?}: the top right corner is cut");
            assert_eq!(turned[30 + 20 * 60], 255, "{transform:?}: the middle is drawn");
            assert_eq!(turned, straight, "{transform:?}");
        }
    }

    /// The corners are no longer opaque, so what is under them is drawn; the rest still is.
    #[test]
    fn only_the_corners_stop_being_opaque() {
        let shape = Shape::new(Rect::new(0, 0, 100, 80), 2, 12, Scale::from(1.0)).unwrap();
        assert_eq!(shape.corners.len(), 4);
        // The curve and its smoothing, and out across the border.
        assert!(shape.corners.iter().all(|c| c.size == (15, 15).into()));
        assert_eq!((shape.corners[0].loc, shape.corners[3].loc), ((-3, -3).into(), (88, 68).into()));
        // Square corners, so nothing to cut.
        assert!(Shape::new(Rect::new(0, 0, 100, 80), 4, 4, Scale::from(1.0)).is_none());
        assert!(Shape::new(Rect::new(0, 0, 100, 80), 0, 0, Scale::from(2.0)).is_none());
        // A window smaller than its corners: they meet without overlapping.
        let tiny = Shape::new(Rect::new(0, 0, 15, 9), 2, 12, Scale::from(1.0)).unwrap();
        for (i, a) in tiny.corners.iter().enumerate() {
            for b in &tiny.corners[i + 1..] {
                assert!(!a.overlaps(*b), "{a:?} {b:?}");
            }
        }
    }
}
