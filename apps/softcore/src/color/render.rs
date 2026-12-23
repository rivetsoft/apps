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
use smithay::backend::renderer::{Bind, Offscreen, Renderer};
use smithay::output::Output;
use smithay::reexports::wayland_server::Resource;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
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
#[derive(Debug)]
pub struct ColorElement {
    inner: Box<Elem>,
    program: GlesTexProgram,
    uniforms: Vec<Uniform<'static>>,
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
    fn draw(&self, frame: &mut GlesFrame<'_, '_>, src: Rectangle<f64, Buffer>, dst: Rectangle<i32, Physical>, damage: &[Rectangle<i32, Physical>], opaque_regions: &[Rectangle<i32, Physical>]) -> Result<(), GlesError> {
        frame.override_default_tex_program(self.program.clone(), self.uniforms.clone());
        let drawn = RenderElement::<GlesRenderer>::draw(&*self.inner, frame, src, dst, damage, opaque_regions);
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
    fn draw(&self, frame: &mut GlesFrame<'_, '_>, src: Rectangle<f64, Buffer>, dst: Rectangle<i32, Physical>, damage: &[Rectangle<i32, Physical>], opaque_regions: &[Rectangle<i32, Physical>]) -> Result<(), GlesError> {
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
    offscreen: Option<Frame>,
    /// Whether the last frame skipped the half-float buffer: a window in PQ with the whole display.
    pub passthrough: bool,
}

struct Frame {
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

    /// The half-float frame starts over: after a change of size, or of what is drawn into it.
    pub fn reset(&mut self) {
        self.offscreen = None;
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
    matches!(e, Elem::Surface(_) | Elem::Memory(_) | Elem::Scaled(_) | Elem::Cropped(_) | Elem::Texture(_))
}

fn wrap(e: Elem, program: &GlesTexProgram, c: &Conversion) -> Elem {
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
            Ok(texture) => oc.offscreen = Some(Frame { texture, size, tracker: OutputDamageTracker::new(size, scale, Transform::Normal), id: Id::new(), bag: DamageBag::new(4), drawn: false }),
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
    let damage = {
        let Ok(mut fb) = renderer.bind(&mut off.texture) else { return (Vec::new(), [0.0, 0.0, 0.0, 1.0]) };
        let age = if off.drawn { 1 } else { 0 };
        match off.tracker.render_output(renderer, &mut fb, age, &elements, clear) {
            Ok(r) => r.damage.cloned(),
            Err(e) => {
                tracing::warn!("{}: couldn't put the HDR frame together ({e:?})", output.name());
                return (Vec::new(), [0.0, 0.0, 0.0, 1.0]);
            }
        }
    };
    let damage = if off.drawn { damage.unwrap_or_default() } else { vec![Rectangle::from_size(size)] };
    off.drawn = true;
    off.bag.add(damage);
    let encode = Conversion::new(&into, &oc.description, ConvertOpts { reference: None, extended: false, tone_map: true });
    let element = Encode {
        id: off.id.clone(),
        texture: off.texture.clone(),
        size,
        damage: off.bag.snapshot(),
        program: programs.convert.clone(),
        uniforms: uniforms(&encode),
    };
    (vec![Elem::Encode(element)], [0.0, 0.0, 0.0, 1.0])
}
