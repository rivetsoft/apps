//! Drawing in color: windows whose colors mean something else than sRGB are turned into what
//! the display takes as they are drawn, and a display showing HDR gets its whole frame put
//! together first and then turned into BT.2100 PQ.
//!
//! - On an SDR display, a window that said nothing is drawn as it is, so its buffer can still
//!   go to the screen as it is. One that said its colors are something else (HDR, a wider
//!   gamut) is drawn through the conversion shader, tone mapped to the display.
//! - On a display showing HDR, the frame is put together in a buffer of half floats holding
//!   sRGB, where 1.0 is the white of SDR windows and brighter is above 1, then drawn once more
//!   onto the display, turned into PQ. A window with the whole display that already draws in
//!   PQ skips that, so its buffer can go to the screen as it is.

use std::collections::HashMap;
use std::sync::Arc;

use smithay::backend::allocator::Fourcc;
use smithay::backend::renderer::damage::OutputDamageTracker;
use smithay::backend::renderer::element::{Element, Id, Kind, RenderElement, UnderlyingStorage};
use smithay::backend::renderer::gles::{GlesError, GlesFrame, GlesRenderer, GlesTexProgram, GlesTexture, Uniform, UniformName, UniformType, UniformValue};
use smithay::backend::renderer::utils::{CommitCounter, DamageBag, DamageSet, DamageSnapshot, OpaqueRegions};
use smithay::backend::renderer::{Bind, Offscreen};
use smithay::output::Output;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::utils::user_data::UserDataMap;
use smithay::utils::{Buffer, Physical, Point, Rectangle, Scale, Size, Transform};
use smithay::wayland::compositor::with_surface_tree_downward;

use super::math::{ConvertOpts, Conversion};
use super::{Description, Luminances, Primaries, Tf};
use crate::render::Elem;
use crate::state::State;

/// The texture shader every conversion is drawn with: the picture's color, out of
/// premultiplied alpha, through `sc_convert` and back.
fn shader_source() -> String {
    format!(
        r#"//_DEFINES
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

{}

void main() {{
    vec4 color = texture2D(tex, v_coords);
#if defined(NO_ALPHA)
    color = vec4(color.rgb, 1.0);
#endif
    vec3 rgb = color.a > 0.0 ? color.rgb / color.a : vec3(0.0);
    rgb = sc_convert(rgb);
    color = vec4(rgb * color.a, color.a) * alpha;
#if defined(DEBUG_FLAGS)
    if (tint == 1.0)
        color = vec4(0.0, 0.2, 0.0, 0.2) + color * 0.8;
#endif
    gl_FragColor = color;
}}
"#,
        super::math::GLSL
    )
}

/// The conversion shader, compiled once per renderer.
#[derive(Clone, Debug)]
pub struct Programs {
    convert: GlesTexProgram,
}

impl Programs {
    pub fn compile(renderer: &mut GlesRenderer) -> Option<Programs> {
        let names: Vec<UniformName<'static>> = Conversion::new(&Description::srgb(), &Description::srgb(), ConvertOpts::default()).params().values().iter().map(|(name, v)| UniformName::new(*name, uniform_type(v.len()))).collect();
        match renderer.compile_custom_texture_shader(shader_source(), &names) {
            Ok(convert) => Some(Programs { convert }),
            Err(e) => {
                tracing::warn!("the color conversion shader didn't compile ({e:?}): HDR and windows' own color spaces are off");
                None
            }
        }
    }
}

fn uniform_type(n: usize) -> UniformType {
    match n {
        1 => UniformType::_1f,
        2 => UniformType::_2f,
        3 => UniformType::_3f,
        4 => UniformType::_4f,
        _ => UniformType::Matrix3x3,
    }
}

/// A conversion as the shader's uniforms.
pub fn uniforms(c: &Conversion) -> Vec<Uniform<'static>> {
    c.params()
        .values()
        .iter()
        .map(|(name, v)| {
            let value: UniformValue = match *v {
                [a] => (*a).into(),
                [a, b] => (*a, *b).into(),
                [a, b, c] => (*a, *b, *c).into(),
                [a, b, c, d] => (*a, *b, *c, *d).into(),
                m => UniformValue::Matrix3x3 { matrices: vec![m.try_into().unwrap_or([1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0])], transpose: false },
            };
            Uniform::new(*name, value)
        })
        .collect()
}

/// An element drawn through the conversion shader. It never offers its buffer to the
/// display, since the display would show it unconverted.
pub struct ColorElement {
    inner: Box<Elem>,
    program: GlesTexProgram,
    uniforms: Vec<Uniform<'static>>,
}

impl std::fmt::Debug for ColorElement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ColorElement").field("id", self.inner.id()).finish()
    }
}

impl Element for ColorElement {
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

    fn opaque_regions(&self, scale: Scale<f64>) -> OpaqueRegions<i32, Physical> {
        self.inner.opaque_regions(scale)
    }

    fn alpha(&self) -> f32 {
        self.inner.alpha()
    }

    fn kind(&self) -> Kind {
        self.inner.kind()
    }
}

impl RenderElement<GlesRenderer> for ColorElement {
    fn draw(&self, frame: &mut GlesFrame<'_, '_>, src: Rectangle<f64, Buffer>, dst: Rectangle<i32, Physical>, damage: &[Rectangle<i32, Physical>], opaque_regions: &[Rectangle<i32, Physical>], cache: Option<&UserDataMap>) -> Result<(), GlesError> {
        frame.override_default_tex_program(self.program.clone(), self.uniforms.clone());
        let drawn = RenderElement::<GlesRenderer>::draw(&*self.inner, frame, src, dst, damage, opaque_regions, cache);
        frame.clear_tex_program_override();
        drawn
    }

    fn underlying_storage(&self, _renderer: &mut GlesRenderer) -> Option<UnderlyingStorage<'_>> {
        None
    }
}

/// A display showing HDR's frame, put together in half floats, drawn onto the display
/// turned into PQ.
#[derive(Debug)]
pub struct Encode {
    id: Id,
    texture: GlesTexture,
    size: Size<i32, Physical>,
    damage: DamageSnapshot<i32, Physical>,
    program: GlesTexProgram,
    uniforms: Vec<Uniform<'static>>,
}

impl Element for Encode {
    fn id(&self) -> &Id {
        &self.id
    }

    fn current_commit(&self) -> CommitCounter {
        self.damage.current_commit()
    }

    fn src(&self) -> Rectangle<f64, Buffer> {
        Rectangle::from_size(self.size.to_f64().to_logical(1.0).to_buffer(1.0, Transform::Normal))
    }

    fn geometry(&self, _scale: Scale<f64>) -> Rectangle<i32, Physical> {
        Rectangle::from_size(self.size)
    }

    fn damage_since(&self, scale: Scale<f64>, commit: Option<CommitCounter>) -> DamageSet<i32, Physical> {
        self.damage.damage_since(commit).unwrap_or_else(|| DamageSet::from_slice(&[self.geometry(scale)]))
    }

    fn opaque_regions(&self, scale: Scale<f64>) -> OpaqueRegions<i32, Physical> {
        OpaqueRegions::from_slice(&[self.geometry(scale)])
    }
}

impl RenderElement<GlesRenderer> for Encode {
    fn draw(&self, frame: &mut GlesFrame<'_, '_>, src: Rectangle<f64, Buffer>, dst: Rectangle<i32, Physical>, damage: &[Rectangle<i32, Physical>], opaque_regions: &[Rectangle<i32, Physical>], cache: Option<&UserDataMap>) -> Result<(), GlesError> {
        let _ = cache;
        frame.render_texture_from_to(&self.texture, src, dst, damage, opaque_regions, Transform::Normal, 1.0, Some(&self.program), &self.uniforms)
    }
}

/// What a display shows and how: kept with each display.
pub struct OutputColor {
    /// What the display takes: sRGB, or BT.2100 PQ while it shows HDR.
    pub description: Description,
    /// Showing HDR.
    pub hdr: bool,
    /// How bright SDR white is while it shows HDR, in cd/m².
    pub sdr_white: f64,
    offscreen: Option<HdrFrame>,
    /// Whether the last frame skipped the half-float buffer: a window in PQ with the whole display.
    pub passthrough: bool,
}

struct HdrFrame {
    texture: GlesTexture,
    size: Size<i32, Physical>,
    tracker: OutputDamageTracker,
    id: Id,
    bag: DamageBag<i32, Physical>,
    /// Whether the texture holds a frame yet.
    drawn: bool,
}

impl Default for OutputColor {
    fn default() -> Self {
        OutputColor { description: Description::srgb(), hdr: false, sdr_white: 203.0, offscreen: None, passthrough: false }
    }
}

impl OutputColor {
    /// An SDR display.
    pub fn sdr() -> OutputColor {
        OutputColor::default()
    }

    /// A display showing HDR: BT.2100 PQ, SDR white at `sdr_white`, and the colors and
    /// brightness the display says it really has.
    pub fn hdr(sdr_white: f64, target_primaries: Option<Primaries>, target: (f64, f64), max_fall: Option<f64>) -> OutputColor {
        let description = Description {
            tf: Tf::Pq,
            primaries: Primaries::BT2020,
            luminances: Luminances { min: 0.005, max: 10000.0, reference: sdr_white },
            target_primaries,
            target_luminance: Some(target),
            max_cll: Some(target.1),
            max_fall,
        };
        OutputColor { description, hdr: true, sdr_white, offscreen: None, passthrough: false }
    }

}

/// The space a display showing HDR's frame is put together in: sRGB with its white at the
/// display's SDR white, and anything brighter above 1.
fn composition(sdr_white: f64) -> Description {
    Description { tf: Tf::Srgb, primaries: Primaries::SRGB, luminances: Luminances { min: 0.0, max: sdr_white, reference: sdr_white }, target_primaries: None, target_luminance: None, max_cll: None, max_fall: None }
}

/// What each surface that isn't plain sRGB on this frame needs: its image description, and
/// its window's own SDR white.
#[derive(Default)]
struct Wanted {
    described: HashMap<Id, Arc<Description>>,
    white: HashMap<Id, f64>,
}

fn wanted(state: &State, hdr: bool) -> Wanted {
    let mut w = Wanted::default();
    for (surface, desc) in super::protocol::described(state) {
        w.described.insert(Id::from_wayland_resource(&surface), desc);
    }
    if hdr {
        for win in state.wins.values() {
            let (Some(white), Some(toplevel)) = (win.rule.sdr_white, win.window.toplevel()) else { continue };
            each_surface(toplevel.wl_surface(), |s| {
                w.white.insert(Id::from_wayland_resource(s), white);
            });
        }
    }
    w
}

fn each_surface(root: &WlSurface, mut f: impl FnMut(&WlSurface)) {
    with_surface_tree_downward(root, (), |_, _, _| smithay::wayland::compositor::TraversalAction::DoChildren(()), |s, _, _| f(s), |_, _, _| true);
}

/// Whether the element is drawn from a texture, so the conversion shader can draw it.
fn textured(e: &Elem) -> bool {
    match e {
        Elem::Clipped(c) => textured(c.inner()),
        e => matches!(e, Elem::Surface(_) | Elem::Memory(_) | Elem::Scaled(_) | Elem::Cropped(_) | Elem::Texture(_)),
    }
}

/// Converted as it is drawn. A window cut round keeps its square corners then: the two
/// shaders don't go together.
fn wrap(e: Elem, program: &GlesTexProgram, c: &Conversion) -> Elem {
    let e = match e {
        Elem::Clipped(c) => c.into_inner(),
        e => e,
    };
    Elem::Color(ColorElement { inner: Box::new(e), program: program.clone(), uniforms: uniforms(c) })
}

/// Turn a display's elements into what it shows: see the module's notes. `fullscreen` is the
/// surface of the window with the whole display, if one has it.
pub fn prepare(state: &State, renderer: &mut GlesRenderer, oc: &mut OutputColor, output: &Output, elements: Vec<Elem>, clear: [f32; 4], fullscreen: Option<&WlSurface>) -> (Vec<Elem>, [f32; 4]) {
    let Some(programs) = state.color_programs.as_ref() else { return (elements, clear) };
    let want = wanted(state, oc.hdr);
    if !oc.hdr {
        oc.passthrough = false;
        oc.offscreen = None;
        let out = elements
            .into_iter()
            .map(|e| match want.described.get(e.id()) {
                Some(desc) if textured(&e) => {
                    let c = Conversion::new(desc, &oc.description, ConvertOpts { reference: None, extended: false, tone_map: true });
                    if c.is_identity() { e } else { wrap(e, &programs.convert, &c) }
                }
                _ => e,
            })
            .collect();
        return (out, clear);
    }

    // A window with the whole display that draws in PQ already: everything else is turned
    // into PQ as it is drawn, and the window's own buffer may go to the screen.
    let pq = fullscreen.and_then(|s| want.described.get(&Id::from_wayland_resource(s))).filter(|d| d.tf == Tf::Pq && d.primaries == Primaries::BT2020);
    if pq.is_some() && elements.iter().all(textured) {
        oc.passthrough = true;
        oc.offscreen = None;
        let out = elements
            .into_iter()
            .map(|e| {
                let desc = want.described.get(e.id()).map(|d| (**d).clone()).unwrap_or_else(Description::srgb);
                let reference = want.white.get(e.id()).copied().or(Some(oc.sdr_white));
                let c = Conversion::new(&desc, &oc.description, ConvertOpts { reference: if desc.tf.absolute() { None } else { reference }, extended: false, tone_map: true });
                if c.is_identity() { e } else { wrap(e, &programs.convert, &c) }
            })
            .collect();
        // Black is black in PQ too.
        return (out, [0.0, 0.0, 0.0, 1.0]);
    }
    oc.passthrough = false;

    // Put the frame together in half floats.
    let scale = output.current_scale().fractional_scale();
    let size: Size<i32, Physical> = output.current_mode().map(|m| output.current_transform().transform_size(m.size)).unwrap_or_default();
    if oc.offscreen.as_ref().is_none_or(|o| o.size != size) {
        match renderer.create_buffer(Fourcc::Abgr16161616f, size.to_logical(1).to_buffer(1, Transform::Normal)) {
            Ok(texture) => oc.offscreen = Some(HdrFrame { texture, size, tracker: OutputDamageTracker::new(size, scale, Transform::Normal), id: Id::new(), bag: DamageBag::new(4), drawn: false }),
            Err(e) => {
                tracing::warn!("{}: couldn't make the half-float buffer HDR is put together in ({e:?})", output.name());
                return (elements, clear);
            }
        }
    }
    let Some(off) = oc.offscreen.as_mut() else { return (elements, clear) };
    let into = composition(oc.sdr_white);
    let elements: Vec<Elem> = elements
        .into_iter()
        .map(|e| {
            let desc = want.described.get(e.id());
            let white = want.white.get(e.id()).copied();
            if !textured(&e) || (desc.is_none() && white.is_none()) {
                return e;
            }
            let desc = desc.map(|d| (**d).clone()).unwrap_or_else(Description::srgb);
            let c = Conversion::new(&desc, &into, ConvertOpts { reference: if desc.tf.absolute() { None } else { white }, extended: true, tone_map: false });
            if c.is_identity() { e } else { wrap(e, &programs.convert, &c) }
        })
        .collect();
    let encode = Conversion::new(&into, &oc.description, ConvertOpts { reference: None, extended: false, tone_map: true });
    match compose(renderer, off, &elements, clear, &programs.convert, &encode) {
        Ok(element) => (vec![Elem::Encode(element)], [0.0, 0.0, 0.0, 1.0]),
        Err(e) => {
            tracing::warn!("{}: couldn't put the HDR frame together ({e})", output.name());
            (Vec::new(), [0.0, 0.0, 0.0, 1.0])
        }
    }
}

/// Draw the elements into the half-float frame, and give back the element that draws it
/// onto the display through `encode`.
fn compose(renderer: &mut GlesRenderer, off: &mut HdrFrame, elements: &[Elem], clear: [f32; 4], program: &GlesTexProgram, encode: &Conversion) -> Result<Encode, String> {
    let damage = {
        let mut fb = renderer.bind(&mut off.texture).map_err(|e| format!("{e:?}"))?;
        let age = if off.drawn { 1 } else { 0 };
        off.tracker.render_output(renderer, &mut fb, age, elements, clear).map_err(|e| format!("{e:?}"))?.damage.cloned()
    };
    let damage = if off.drawn { damage.unwrap_or_default() } else { vec![Rectangle::from_size(off.size)] };
    off.drawn = true;
    off.bag.add(damage);
    Ok(Encode { id: off.id.clone(), texture: off.texture.clone(), size: off.size, damage: off.bag.snapshot(), program: program.clone(), uniforms: uniforms(encode) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use smithay::backend::renderer::{Frame, ImportMem, Renderer};

    /// Draws a row of sRGB pixels through the conversion shader into half floats, on Mesa's
    /// software renderer, and checks the GPU's numbers against `Conversion::apply`.
    #[test]
    fn the_shader_converts_as_the_cpu_does() {
        let Ok(mut renderer) = crate::backend::software_renderer() else {
            eprintln!("skipped: no software EGL here");
            return;
        };
        let programs = Programs::compile(&mut renderer).expect("the conversion shader compiles");
        let pixels: [[u8; 4]; 5] = [[255, 255, 255, 255], [128, 128, 128, 255], [255, 0, 0, 255], [0, 0, 0, 255], [10, 200, 90, 255]];
        let data: Vec<u8> = pixels.iter().flatten().copied().collect();
        let n = pixels.len() as i32;
        let source = renderer.import_memory(&data, Fourcc::Abgr8888, (n, 1).into(), false).unwrap();
        let pq = OutputColor::hdr(203.0, Some(Primaries::BT2020), (0.005, 600.0), None).description;
        let cases = [
            ("sRGB onto an HDR display", Description::srgb(), pq.clone(), ConvertOpts { reference: Some(203.0), extended: false, tone_map: true }),
            ("an SDR window with its own white, into the HDR frame", Description::srgb(), composition(203.0), ConvertOpts { reference: Some(400.0), extended: true, tone_map: false }),
            ("PQ onto an SDR display", Description::bt2100_pq(), Description::srgb(), ConvertOpts { reference: None, extended: false, tone_map: true }),
            ("the HDR frame onto the display", composition(203.0), pq, ConvertOpts { reference: None, extended: false, tone_map: true }),
        ];
        for (what, src, dst, opts) in cases {
            let c = Conversion::new(&src, &dst, opts);
            let mut target: GlesTexture = renderer.create_buffer(Fourcc::Abgr16161616f, (n, 1).into()).expect("a half-float target");
            let mut read = vec![0f32; n as usize * 4];
            let mut fb = renderer.bind(&mut target).unwrap();
            {
                let mut frame = renderer.render(&mut fb, (n, 1).into(), Transform::Normal).unwrap();
                frame.clear([0.0, 0.0, 0.0, 0.0].into(), &[Rectangle::from_size((n, 1).into())]).unwrap();
                let whole = Rectangle::from_size((n, 1).into());
                frame.render_texture_from_to(&source, Rectangle::<f64, Buffer>::from_size((n as f64, 1.0).into()), whole, &[whole], &[], Transform::Normal, 1.0, Some(&programs.convert), &uniforms(&c)).unwrap();
                // Read as floats, which keeps what is above 1.
                frame
                    .with_context(|gl| unsafe {
                        use smithay::backend::renderer::gles::ffi;
                        gl.ReadPixels(0, 0, n, 1, ffi::RGBA, ffi::FLOAT, read.as_mut_ptr() as *mut _);
                    })
                    .unwrap();
                frame.finish().unwrap().wait().unwrap();
            }
            drop(fb);
            for (i, p) in pixels.iter().enumerate() {
                let gpu = [read[i * 4], read[i * 4 + 1], read[i * 4 + 2]];
                if what.starts_with("sRGB onto") && i == 0 {
                    // SDR white at 203 cd/m² is PQ's 0.5806.
                    assert!((gpu[0] - 0.5806).abs() < 2e-3, "{gpu:?}");
                }
                let cpu = c.apply([p[0] as f64 / 255.0, p[1] as f64 / 255.0, p[2] as f64 / 255.0]);
                for k in 0..3 {
                    // Half floats keep about three decimal digits.
                    let tolerance = 2e-3 * cpu[k].abs().max(1.0) as f32;
                    assert!((gpu[k] - cpu[k] as f32).abs() <= tolerance, "{what}: pixel {i} {p:?}: GPU {gpu:?}, CPU {cpu:?}");
                }
            }
        }
    }

    /// The HDR frame is drawn the right way up: an element through the half-float frame
    /// lands where it lands drawn straight onto the display.
    #[test]
    fn the_hdr_frame_keeps_its_orientation() {
        use smithay::backend::renderer::element::texture::TextureRenderElement;
        let Ok(mut renderer) = crate::backend::software_renderer() else {
            eprintln!("skipped: no software EGL here");
            return;
        };
        let programs = Programs::compile(&mut renderer).unwrap();
        // White on top, black below, on a frame 1 wide and 2 tall.
        let source = renderer.import_memory(&[255, 255, 255, 255, 0, 0, 0, 255], Fourcc::Abgr8888, (1, 2).into(), false).unwrap();
        let size: Size<i32, Physical> = (1, 2).into();
        let context = renderer.context_id();
        let element = || Elem::Texture(TextureRenderElement::from_static_texture(Id::new(), context.clone(), (0.0, 0.0), source.clone(), 1, Transform::Normal, None, None, None, None, Kind::Unspecified));
        let read = |renderer: &mut GlesRenderer, elements: &[Elem]| -> Vec<f32> {
            let mut target: GlesTexture = renderer.create_buffer(Fourcc::Abgr16161616f, (1, 2).into()).unwrap();
            let mut tracker = OutputDamageTracker::new(size, 1.0, Transform::Normal);
            let mut out = vec![0f32; 8];
            let mut fb = renderer.bind(&mut target).unwrap();
            tracker.render_output(renderer, &mut fb, 0, elements, [0.0, 0.0, 0.0, 1.0]).unwrap();
            let mut frame = renderer.render(&mut fb, size, Transform::Normal).unwrap();
            frame
                .with_context(|gl| unsafe {
                    use smithay::backend::renderer::gles::ffi;
                    gl.ReadPixels(0, 0, 1, 2, ffi::RGBA, ffi::FLOAT, out.as_mut_ptr() as *mut _);
                })
                .unwrap();
            let _ = frame.finish();
            out
        };
        let straight = read(&mut renderer, &[element()]);
        let texture = renderer.create_buffer(Fourcc::Abgr16161616f, (1, 2).into()).unwrap();
        let mut off = HdrFrame { texture, size, tracker: OutputDamageTracker::new(size, 1.0, Transform::Normal), id: Id::new(), bag: DamageBag::new(4), drawn: false };
        let same = Conversion::new(&composition(203.0), &composition(203.0), ConvertOpts::default());
        let encode = compose(&mut renderer, &mut off, &[element()], [0.0, 0.0, 0.0, 1.0], &programs.convert, &same).unwrap();
        let through = read(&mut renderer, &[Elem::Encode(encode)]);
        assert!(straight[0] != straight[4], "the two rows differ: {straight:?}");
        for (a, b) in straight.iter().zip(&through) {
            assert!((a - b).abs() < 1e-3, "straight {straight:?}, through the HDR frame {through:?}");
        }
    }
}
