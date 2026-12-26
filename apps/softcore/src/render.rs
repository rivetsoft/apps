//! What a frame is made of: the cursor, the lock screen or else Softcore's own panel, the
//! shell's layers, and the windows with their borders and shadows.

use std::time::Duration;

use smithay::backend::allocator::Fourcc;
use smithay::backend::renderer::damage::OutputDamageTracker;
use smithay::backend::renderer::element::texture::TextureRenderElement;
use smithay::backend::renderer::element::utils::{CropRenderElement, RescaleRenderElement};
use smithay::backend::renderer::element::{Id, Kind};
use smithay::backend::renderer::{Bind, Offscreen, Renderer, Texture};
use smithay::backend::renderer::element::memory::MemoryRenderBufferRenderElement;
use smithay::backend::renderer::element::surface::{WaylandSurfaceRenderElement, render_elements_from_surface_tree};
use smithay::backend::renderer::gles::element::PixelShaderElement;
use smithay::backend::renderer::gles::{GlesPixelProgram, GlesRenderer, GlesTexProgram, GlesTexture, Uniform, UniformName, UniformType};
use smithay::desktop::utils::send_frames_surface_tree;
use smithay::desktop::{PopupManager, layer_map_for_output};
use smithay::input::pointer::{CursorImageStatus, CursorImageSurfaceData};
use smithay::output::Output;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::utils::{Logical, Physical, Point, Rectangle, Scale, Transform};
use smithay::wayland::background_effect::BackgroundEffectSurfaceCachedState;
use smithay::wayland::compositor::with_states;
use smithay::wayland::shell::wlr_layer::Layer;

use crate::blur::{Backdrop, For, Programs};
use crate::layout::{Rect, Tile, WinId};
use crate::state::State;

smithay::backend::renderer::element::render_elements! {
    pub Elem<=GlesRenderer>;
    Surface=WaylandSurfaceRenderElement<GlesRenderer>,
    Memory=MemoryRenderBufferRenderElement<GlesRenderer>,
    Shader=PixelShaderElement,
    Scaled=RescaleRenderElement<WaylandSurfaceRenderElement<GlesRenderer>>,
    Cropped=CropRenderElement<WaylandSurfaceRenderElement<GlesRenderer>>,
    Texture=TextureRenderElement<GlesTexture>,
    Solid=smithay::backend::renderer::element::solid::SolidColorRenderElement,
    Piece=crate::blur::Piece,
    Color=crate::color::render::ColorElement,
    Encode=crate::color::render::Encode,
    Mesh=crate::mesh::MeshElement,
    Clipped=crate::clip::Clipped,
}

/// A ring with round outer corners, and inner corners rounded by the same centre: drawn over
/// the window, it gives the window round corners too.
const BORDER_SHADER: &str = r#"
precision mediump float;
uniform float alpha;
uniform vec2 size;
varying vec2 v_coords;
uniform vec4 u_color;
uniform vec4 u_color2;
uniform vec2 u_dir;
uniform float u_radius;
uniform float u_width;
uniform float u_alpha;
uniform vec2 u_off;
uniform vec2 u_frac;

float rounded(vec2 p, vec2 half_size, float r) {
    vec2 q = abs(p) - half_size + r;
    return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r;
}

void main() {
    // This piece is the part u_frac of the whole ring, u_off into it.
    vec2 full = size / u_frac;
    vec2 p = (u_off + v_coords * u_frac) * full - full * 0.5;
    float outer = rounded(p, full * 0.5, u_radius);
    float inner = rounded(p, full * 0.5 - u_width, max(u_radius - u_width, 0.0));
    float a = clamp(0.5 - outer, 0.0, 1.0) * clamp(inner + 0.5, 0.0, 1.0);
    // From one colour to the other across the whole border, along u_dir.
    float reach = abs(full.x * u_dir.x) + abs(full.y * u_dir.y);
    float t = clamp(dot(p, u_dir) / max(reach, 1.0) + 0.5, 0.0, 1.0);
    gl_FragColor = mix(u_color, u_color2, t) * a * alpha * u_alpha;
}
"#;

/// The border with eye candy (`fx`): a gradient, a glow, a second line outside it and the
/// light that runs round it. A plain border keeps the shader above, so it costs what it did.
const FANCY_SHADER: &str = r#"
precision mediump float;
uniform float alpha;
uniform vec2 size;
varying vec2 v_coords;
uniform vec4 u_color;
uniform vec4 u_color2;
uniform vec2 u_dir;
uniform float u_radius;
uniform float u_width;
uniform float u_alpha;
uniform vec2 u_off;
uniform vec2 u_frac;
// How far the piece reaches past the border: room for the glow, the line and the light.
uniform float u_pad;
uniform float u_glow;
// The second line outside the border: how wide, and how far out; 0 wide for none.
uniform float u_line;
uniform float u_gap;
// The light: how far round the border its head is, from the top left clockwise, and how bright.
uniform float u_sweep;
uniform float u_lit;

float rounded(vec2 p, vec2 half_size, float r) {
    vec2 q = abs(p) - half_size + r;
    return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r;
}

// How far round a box's edge p is, from its top left corner clockwise, as a part of the way.
float around(vec2 p, vec2 h) {
    vec2 q = p / max(h, vec2(1.0));
    float s;
    if (abs(q.y) >= abs(q.x)) {
        s = q.y < 0.0 ? p.x + h.x : 3.0 * h.x + 2.0 * h.y - p.x;
    } else {
        s = q.x > 0.0 ? 2.0 * h.x + h.y + p.y : 4.0 * h.x + 3.0 * h.y - p.y;
    }
    return s / (4.0 * (h.x + h.y));
}

void main() {
    vec2 full = size / u_frac;
    vec2 p = (u_off + v_coords * u_frac) * full - full * 0.5;
    vec2 box = full * 0.5 - u_pad;
    float outer = rounded(p, box, u_radius);
    float inner = rounded(p, box - u_width, max(u_radius - u_width, 0.0));
    float ring = clamp(0.5 - outer, 0.0, 1.0) * clamp(inner + 0.5, 0.0, 1.0);
    if (u_line > 0.0) {
        ring = max(ring, clamp(0.5 - (outer - u_gap - u_line), 0.0, 1.0) * clamp(outer - u_gap + 0.5, 0.0, 1.0));
    }
    float reach = abs(full.x * u_dir.x) + abs(full.y * u_dir.y);
    float t = clamp(dot(p, u_dir) / max(reach, 1.0) + 0.5, 0.0, 1.0);
    vec4 color = mix(u_color, u_color2, t);
    // The light: a short bright head and a long tail behind it.
    float light = 0.0;
    if (u_lit > 0.0) {
        float way = 4.0 * (box.x + box.y);
        float d = (fract(around(p, box) - u_sweep + 0.5) - 0.5) * way;
        float len = d > 0.0 ? 18.0 : 190.0;
        light = u_lit * exp(-d * d / (len * len));
    }
    float out_d = max(outer, 0.0);
    float soft = max(u_pad * 0.38, 0.5);
    float halo = min((u_glow + 0.9 * light) * exp(-out_d * out_d / (2.0 * soft * soft)), 1.0) * clamp(outer + 0.5, 0.0, 1.0);
    vec4 lit = mix(color, vec4(1.0), 0.75 * light);
    gl_FragColor = lit * (ring + halo * (1.0 - ring)) * alpha * u_alpha;
}
"#;

/// A soft shadow around a rounded box, a little lower than the box, with the box cut out so
/// nothing shows through a window that isn't opaque.
const SHADOW_SHADER: &str = r#"
precision mediump float;
uniform float alpha;
uniform vec2 size;
varying vec2 v_coords;
uniform float u_margin;
uniform float u_reach;
uniform float u_offset;
uniform float u_radius;
uniform vec4 u_color;
uniform float u_alpha;
uniform vec2 u_off;
uniform vec2 u_frac;

float rounded(vec2 p, vec2 half_size, float r) {
    vec2 q = abs(p) - half_size + r;
    return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r;
}

void main() {
    vec2 full = size / u_frac;
    vec2 p = (u_off + v_coords * u_frac) * full - full * 0.5;
    vec2 box = full * 0.5 - u_margin;
    float d = rounded(p - vec2(0.0, u_offset), box, u_radius);
    float sigma = u_reach * 0.4;
    float a = u_color.a * exp(-max(d, 0.0) * max(d, 0.0) / (2.0 * sigma * sigma));
    float cut = clamp(rounded(p, box, u_radius) + 0.5, 0.0, 1.0);
    gl_FragColor = vec4(u_color.rgb, 1.0) * a * cut * alpha * u_alpha;
}
"#;

/// Retro's hard shadow: a rounded box of solid ink fallen down and right of the window, with
/// the window cut out, so nothing shows through one that isn't opaque.
const HARD_SHADOW_SHADER: &str = r#"
precision mediump float;
uniform float alpha;
uniform vec2 size;
varying vec2 v_coords;
uniform float u_lift;
uniform float u_radius;
uniform vec4 u_color;
uniform float u_alpha;
uniform vec2 u_off;
uniform vec2 u_frac;

float rounded(vec2 p, vec2 half_size, float r) {
    vec2 q = abs(p) - half_size + r;
    return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r;
}

void main() {
    vec2 full = size / u_frac;
    vec2 p = (u_off + v_coords * u_frac) * full;
    vec2 half_box = (full - u_lift) * 0.5;
    float shade = rounded(p - half_box - u_lift, half_box, u_radius);
    float window = rounded(p - half_box, half_box, u_radius);
    float a = clamp(0.5 - shade, 0.0, 1.0) * clamp(window + 0.5, 0.0, 1.0);
    gl_FragColor = u_color * a * alpha * u_alpha;
}
"#;

#[derive(Clone, Debug)]
pub struct Shaders {
    border: GlesPixelProgram,
    shadow: GlesPixelProgram,
    /// Retro's hard shadow, when it compiled.
    hard: Option<GlesPixelProgram>,
    /// The border with eye candy, when it compiled: else borders are plain.
    fancy: Option<GlesPixelProgram>,
    /// What cuts a window's corners round, when it compiled.
    clip: Option<GlesTexProgram>,
}

impl Shaders {
    pub fn compile(renderer: &mut GlesRenderer) -> Option<Shaders> {
        let piece = [UniformName::new("u_off", UniformType::_2f), UniformName::new("u_frac", UniformType::_2f)];
        let border = renderer.compile_custom_pixel_shader(
            BORDER_SHADER,
            &[UniformName::new("u_color", UniformType::_4f), UniformName::new("u_color2", UniformType::_4f), UniformName::new("u_dir", UniformType::_2f), UniformName::new("u_radius", UniformType::_1f), UniformName::new("u_width", UniformType::_1f), UniformName::new("u_alpha", UniformType::_1f)]
                .into_iter()
                .chain(piece.clone())
                .collect::<Vec<_>>(),
        );
        let shadow = renderer.compile_custom_pixel_shader(SHADOW_SHADER, &["u_margin", "u_reach", "u_offset", "u_radius", "u_alpha"].map(|n| UniformName::new(n, UniformType::_1f)).into_iter().chain([UniformName::new("u_color", UniformType::_4f)]).chain(piece.clone()).collect::<Vec<_>>());
        let hard = renderer.compile_custom_pixel_shader(
            HARD_SHADOW_SHADER,
            &[UniformName::new("u_lift", UniformType::_1f), UniformName::new("u_radius", UniformType::_1f), UniformName::new("u_color", UniformType::_4f), UniformName::new("u_alpha", UniformType::_1f)].into_iter().chain(piece.clone()).collect::<Vec<_>>(),
        );
        let hard = hard.map_err(|e| tracing::warn!("Retro's shadow shader didn't compile ({e:?}): windows in Retro are drawn without it")).ok();
        let fancy = renderer.compile_custom_pixel_shader(
            FANCY_SHADER,
            &[UniformName::new("u_color", UniformType::_4f), UniformName::new("u_color2", UniformType::_4f), UniformName::new("u_dir", UniformType::_2f)]
                .into_iter()
                .chain(["u_radius", "u_width", "u_alpha", "u_pad", "u_glow", "u_line", "u_gap", "u_sweep", "u_lit"].map(|n| UniformName::new(n, UniformType::_1f)))
                .chain(piece.clone())
                .collect::<Vec<_>>(),
        );
        let fancy = fancy.map_err(|e| tracing::warn!("the border styles' shader didn't compile ({e:?}): borders are plain")).ok();
        let clip = crate::clip::compile(renderer);
        match (border, shadow) {
            (Ok(border), Ok(shadow)) => Some(Shaders { border, shadow, hard, fancy, clip }),
            (b, s) => {
                tracing::warn!("the border and shadow shaders didn't compile ({:?} {:?}): windows are drawn without them", b.err(), s.err());
                None
            }
        }
    }
}

fn logical(r: Rect) -> Rectangle<i32, Logical> {
    Rectangle::new((r.x, r.y).into(), (r.w, r.h).into())
}

pub fn surface_elements(renderer: &mut GlesRenderer, surface: &WlSurface, at: Point<i32, Logical>, scale: Scale<f64>, alpha: f32, out: &mut Vec<Elem>) {
    surface_elements_as(renderer, surface, at, scale, alpha, Kind::Unspecified, out);
}

/// As `surface_elements`, saying which of the display's own planes may show it without drawing
/// it: a cursor's, or (for a window with the whole display) the main one or an overlay.
pub fn surface_elements_as(renderer: &mut GlesRenderer, surface: &WlSurface, at: Point<i32, Logical>, scale: Scale<f64>, alpha: f32, kind: Kind, out: &mut Vec<Elem>) {
    let loc: Point<i32, Physical> = at.to_physical_precise_round(scale);
    out.extend(render_elements_from_surface_tree::<_, Elem>(renderer, surface, loc, scale, alpha, kind));
}

/// A surface's menus and tooltips, which go above everything else of its window.
/// An input method's list of candidates is put by the caret here, on the display (`display`, in
/// the coordinates `at` is in).
fn popup_elements(renderer: &mut GlesRenderer, surface: &WlSurface, at: Point<i32, Logical>, display: Rectangle<i32, Logical>, scale: Scale<f64>, out: &mut Vec<Elem>) {
    for (popup, mut offset) in PopupManager::popups_for_surface(surface) {
        if let smithay::desktop::PopupKind::InputMethod(list) = &popup {
            let origin = at - popup.geometry().loc;
            let size = smithay::desktop::utils::bbox_from_surface_tree(list.wl_surface(), (0, 0)).size;
            offset = crate::candidates::place(list.text_input_rectangle(), size, Rectangle::new(display.loc - origin, display.size));
            list.set_location(offset);
        }
        surface_elements(renderer, popup.wl_surface(), at + offset - popup.geometry().loc, scale, 1.0, out);
    }
}

/// The parts of a display that shell surfaces of a layer want blurred behind them: what a
/// surface asked for itself, or all of it when the settings name it. Under Glass too, whatever
/// the settings' `blur` and `blur_layers`: Rivet Shell asks for its glass.
fn layer_blur(state: &State, output: &Output, layer: Layer) -> Vec<(WlSurface, Rect)> {
    let map = layer_map_for_output(output);
    let mut out = Vec::new();
    for l in map.layers_on(layer) {
        let Some(g) = map.layer_geometry(l) else { continue };
        let asked = with_states(l.wl_surface(), |s| s.cached_state.get::<BackgroundEffectSurfaceCachedState>().current().blur_region.clone());
        // Its line in the settings has the last word, either way.
        let rule = state.config.layer_rule(l.namespace()).blur;
        if rule == Some(false) {
            continue;
        }
        match asked {
            Some(region) => {
                for r in crate::blur::region(&region, Rectangle::from_size(g.size)) {
                    out.push((l.wl_surface().clone(), Rect::new(g.loc.x + r.loc.x, g.loc.y + r.loc.y, r.size.w, r.size.h)));
                }
            }
            None if rule == Some(true) => out.push((l.wl_surface().clone(), Rect::new(g.loc.x, g.loc.y, g.size.w, g.size.h))),
            None => {}
        }
    }
    out
}

/// `blur`: the picture of what is behind, and where these surfaces want it.
#[allow(clippy::type_complexity)]
fn layer_elements(state: &mut State, renderer: &mut GlesRenderer, output: &Output, layer: Layer, scale: Scale<f64>, mut blur: Option<(&mut Backdrop, &Programs, &[(WlSurface, Rect)], &mut u32)>, out: &mut Vec<Elem>) {
    let map = layer_map_for_output(output);
    // Menus of every surface on the layer first, so a neighbour never covers one.
    let layers: Vec<_> = map.layers_on(layer).rev().filter_map(|l| map.layer_geometry(l).map(|g| (l.clone(), l.wl_surface().clone(), g, state.config.layer_rule(l.namespace())))).collect();
    for (_, surface, g, _) in &layers {
        popup_elements(renderer, surface, g.loc, Rectangle::from_size(State::output_geometry(output).size), scale, out);
    }
    let look = state.ui.look(&state.config);
    for (l, surface, g, rule) in &layers {
        let loc = &g.loc;
        surface_elements(renderer, surface, *loc, scale, rule.opacity.unwrap_or(1.0), out);
        // A shadow under it, where its line in the settings asks for one.
        if rule.shadow == Some(true) {
            let deco = l.user_data().get_or_insert(|| std::cell::RefCell::new(Deco::default()));
            let edges = Edges { border: false, shadow: true, round: false, color: [0; 3], color2: [0; 3], radius: look.radius, alpha: rule.opacity.unwrap_or(1.0), zoom: 1.0, ink: None, fx: Default::default() };
            out.extend(edges.shadow(state, &mut deco.borrow_mut(), Rect::new(g.loc.x, g.loc.y, g.size.w, g.size.h)));
        }
        if let Some((behind, programs, wanted, n)) = &mut blur {
            for (_, rect) in wanted.iter().filter(|(s, _)| s == surface) {
                **n += 1;
                out.extend(behind.piece(renderer, programs, For::Layer(**n), *rect, 1.0, None));
            }
        }
    }
}

fn cursor_elements(state: &mut State, renderer: &mut GlesRenderer, output: &Output, scale: Scale<f64>, out: &mut Vec<Elem>) {
    let geo = State::output_geometry(output);
    if !geo.to_f64().contains(state.pointer_pos) {
        return;
    }
    let at = state.pointer_pos - geo.loc.to_f64();
    // Choosing what to take a picture of: a cross, whatever is under the pointer.
    let status = if state.shooter.is_some() && !state.lock.locked { CursorImageStatus::Named(smithay::input::pointer::CursorIcon::Crosshair) } else { state.cursor_status.clone() };
    match status {
        CursorImageStatus::Hidden => {}
        CursorImageStatus::Surface(surface) => {
            let hotspot = with_states(&surface, |s| s.data_map.get::<CursorImageSurfaceData>().map(|d| d.lock().unwrap().hotspot).unwrap_or_default());
            surface_elements_as(renderer, &surface, at.to_i32_round() - hotspot, scale, 1.0, Kind::Cursor, out);
        }
        CursorImageStatus::Named(icon) => {
            let now = state.start.elapsed().as_millis() as u64;
            let Some((f, next)) = state.cursors.get(icon, scale.x, now) else { return };
            // A turning cursor (the busy ring) asks for its next frame when it's due.
            if let Some(ms) = next
                && !state.cursor_timer.replace(true)
            {
                let timer = smithay::reexports::calloop::timer::Timer::from_duration(std::time::Duration::from_millis(ms as u64));
                let _ = state.handle.insert_source(timer, |_, _, state| {
                    state.cursor_timer.set(false);
                    state.queue_redraw();
                    smithay::reexports::calloop::timer::TimeoutAction::Drop
                });
            }
            let loc = (at - Point::from(f.hot)).to_physical(scale);
            // Drawn at its logical size: on a display at the scale it was drawn for, one pixel to one.
            if let Ok(e) = f.element(renderer, loc) {
                out.push(Elem::Memory(e));
            }
        }
    }
}

/// What a border was last drawn with.
#[derive(Clone, Copy, PartialEq, Debug)]
struct BorderKey {
    rect: Rect,
    color: [u8; 3],
    /// The colour it runs to, and the way it runs: 0 is upwards, 90 to the right.
    color2: [u8; 3],
    angle: i32,
    width: i32,
    radius: i32,
    alpha: f32,
}

/// What a border with eye candy was last drawn with: a style still from frame to frame is
/// drawn once, a turning or lit one has new numbers each frame.
#[derive(Clone, Copy, PartialEq, Debug)]
struct FancyKey {
    border: BorderKey,
    /// The gradient's way, turned.
    angle: f32,
    pad: i32,
    glow: f32,
    line: i32,
    gap: i32,
    sweep: (f32, f32),
}

/// What a shadow was last drawn with. `rect` is the window with its border.
#[derive(Clone, Copy, PartialEq, Debug)]
struct ShadowKey {
    rect: Rect,
    radius: i32,
    size: i32,
    offset: i32,
    opacity: f32,
    color: [u8; 3],
    alpha: f32,
}

/// What Retro's hard shadow was last drawn with. `rect` is the window with its border and outline.
#[derive(Clone, Copy, PartialEq, Debug)]
struct HardKey {
    rect: Rect,
    radius: i32,
    lift: i32,
    color: [u8; 3],
    alpha: f32,
}

/// A window's border and shadow, kept from frame to frame and touched only when something
/// about them changes, so a still window costs nothing to draw again.
#[derive(Default)]
pub struct Deco {
    border: Option<(Vec<PixelShaderElement>, BorderKey)>,
    shadow: Option<(Vec<PixelShaderElement>, ShadowKey)>,
    /// In Retro: the ink outline round the border, and the hard shadow.
    outline: Option<(Vec<PixelShaderElement>, BorderKey)>,
    hard: Option<(Vec<PixelShaderElement>, HardKey)>,
    fancy: Option<(Vec<PixelShaderElement>, FancyKey)>,
}

/// `area` less `hole`, as up to four rectangles: a band above, one below, and one each side
/// between them. All of `area` when the hole is empty.
fn around(area: Rect, hole: Rect) -> Vec<Rect> {
    let (left, top) = (hole.x.max(area.x), hole.y.max(area.y));
    let (right, bottom) = ((hole.x + hole.w).min(area.x + area.w), (hole.y + hole.h).min(area.y + area.h));
    if right <= left || bottom <= top {
        return vec![area];
    }
    let pieces = [Rect::new(area.x, area.y, area.w, top - area.y), Rect::new(area.x, bottom, area.w, area.y + area.h - bottom), Rect::new(area.x, top, left - area.x, bottom - top), Rect::new(right, top, area.x + area.w - right, bottom - top)];
    pieces.into_iter().filter(|r| r.w > 0 && r.h > 0).collect()
}

/// A shader drawn over `area` but for `hole`, where it draws nothing: only the pixels it
/// colours are drawn, so a window changing inside its border costs no shading. Software
/// rendering (llvmpipe, in a virtual machine) would shade every pixel of the window under it.
fn pieces(slot: &mut Vec<PixelShaderElement>, program: &GlesPixelProgram, area: Rect, hole: Rect, uniforms: Vec<Uniform<'static>>) -> Vec<Elem> {
    let rects = around(area, hole);
    if slot.len() != rects.len() {
        slot.clear();
    }
    for (i, r) in rects.iter().enumerate() {
        let mut u = uniforms.clone();
        u.push(Uniform::new("u_off", [(r.x - area.x) as f32 / area.w as f32, (r.y - area.y) as f32 / area.h as f32]));
        u.push(Uniform::new("u_frac", [r.w as f32 / area.w as f32, r.h as f32 / area.h as f32]));
        match slot.get_mut(i) {
            Some(e) => {
                e.resize(logical(*r), None);
                e.update_uniforms(u);
            }
            None => slot.push(PixelShaderElement::new(program.clone(), logical(*r), None, 1.0, u, Kind::Unspecified)),
        }
    }
    slot.iter().cloned().map(Elem::Shader).collect()
}

fn rgb(c: [u8; 3], a: f32) -> [f32; 4] {
    [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0, a]
}

/// The window inside `rect` that its edges' shaders leave alone: all but where its corners,
/// rounded by `radius`, may still be coloured (and a pixel for smoothing).
fn inside(rect: Rect, radius: i32) -> Rect {
    let i = radius.max(0) + 1;
    Rect::new(rect.x + i, rect.y + i, rect.w - 2 * i, rect.h - 2 * i)
}

/// A ring drawn with the border shader, kept in `slot` and touched only when its key changes.
fn ring(slot: &mut Option<(Vec<PixelShaderElement>, BorderKey)>, shaders: &Shaders, key: BorderKey) -> Vec<Elem> {
    if let Some((e, k)) = slot
        && *k == key
    {
        return e.iter().cloned().map(Elem::Shader).collect();
    }
    let w = key.width;
    let area = Rect::new(key.rect.x - w, key.rect.y - w, key.rect.w + 2 * w, key.rect.h + 2 * w);
    let turn = (key.angle as f32).to_radians();
    let uniforms = vec![Uniform::new("u_color", rgb(key.color, 1.0)), Uniform::new("u_color2", rgb(key.color2, 1.0)), Uniform::new("u_dir", [turn.sin(), -turn.cos()]), Uniform::new("u_radius", key.radius as f32), Uniform::new("u_width", w as f32), Uniform::new("u_alpha", key.alpha)];
    let (elems, k) = slot.get_or_insert_with(|| (Vec::new(), key));
    *k = key;
    pieces(elems, &shaders.border, area, inside(key.rect, key.radius - w), uniforms)
}

impl Deco {
    fn border(&mut self, shaders: &Shaders, key: BorderKey) -> Vec<Elem> {
        ring(&mut self.border, shaders, key)
    }

    fn fancy(&mut self, program: &GlesPixelProgram, key: FancyKey) -> Vec<Elem> {
        if let Some((e, k)) = &self.fancy
            && *k == key
        {
            return e.iter().cloned().map(Elem::Shader).collect();
        }
        let b = key.border;
        let reach = b.width + key.pad;
        let area = Rect::new(b.rect.x - reach, b.rect.y - reach, b.rect.w + 2 * reach, b.rect.h + 2 * reach);
        let turn = key.angle.to_radians();
        let uniforms = vec![
            Uniform::new("u_color", rgb(b.color, 1.0)),
            Uniform::new("u_color2", rgb(b.color2, 1.0)),
            Uniform::new("u_dir", [turn.sin(), -turn.cos()]),
            Uniform::new("u_radius", b.radius as f32),
            Uniform::new("u_width", b.width as f32),
            Uniform::new("u_alpha", b.alpha),
            Uniform::new("u_pad", key.pad as f32),
            Uniform::new("u_glow", key.glow),
            Uniform::new("u_line", key.line as f32),
            Uniform::new("u_gap", key.gap as f32),
            Uniform::new("u_sweep", key.sweep.0),
            Uniform::new("u_lit", key.sweep.1),
        ];
        let (elems, k) = self.fancy.get_or_insert_with(|| (Vec::new(), key));
        *k = key;
        pieces(elems, program, area, inside(b.rect, b.radius - b.width), uniforms)
    }

    fn outline(&mut self, shaders: &Shaders, key: BorderKey) -> Vec<Elem> {
        ring(&mut self.outline, shaders, key)
    }

    fn hard_shadow(&mut self, program: &GlesPixelProgram, key: HardKey) -> Vec<Elem> {
        if let Some((e, k)) = &self.hard
            && *k == key
        {
            return e.iter().cloned().map(Elem::Shader).collect();
        }
        let area = Rect::new(key.rect.x, key.rect.y, key.rect.w + key.lift, key.rect.h + key.lift);
        let uniforms = vec![Uniform::new("u_lift", key.lift as f32), Uniform::new("u_radius", key.radius as f32), Uniform::new("u_color", rgb(key.color, 1.0)), Uniform::new("u_alpha", key.alpha)];
        let (elems, k) = self.hard.get_or_insert_with(|| (Vec::new(), key));
        *k = key;
        pieces(elems, program, area, inside(key.rect, key.radius), uniforms)
    }

    fn shadow(&mut self, shaders: &Shaders, key: ShadowKey) -> Vec<Elem> {
        if let Some((e, k)) = &self.shadow
            && *k == key
        {
            return e.iter().cloned().map(Elem::Shader).collect();
        }
        let m = key.size + key.offset.abs();
        let area = Rect::new(key.rect.x - m, key.rect.y - m, key.rect.w + 2 * m, key.rect.h + 2 * m);
        let uniforms = vec![
            Uniform::new("u_margin", m as f32),
            Uniform::new("u_reach", key.size as f32),
            Uniform::new("u_offset", key.offset as f32),
            Uniform::new("u_radius", key.radius as f32),
            Uniform::new("u_color", rgb(key.color, key.opacity)),
            Uniform::new("u_alpha", key.alpha),
        ];
        let (elems, k) = self.shadow.get_or_insert_with(|| (Vec::new(), key));
        *k = key;
        pieces(elems, &shaders.shadow, area, inside(key.rect, key.radius), uniforms)
    }
}

/// How a window looks around its edges, the same for one that is there and one that is leaving.
struct Edges {
    border: bool,
    shadow: bool,
    /// Its corners are cut round: all but a window with the whole display.
    round: bool,
    color: [u8; 3],
    color2: [u8; 3],
    radius: i32,
    alpha: f32,
    /// Drawn this much smaller, with the window (in the overview).
    zoom: f64,
    /// In Retro: an ink outline round the border and a hard shadow in place of the soft one.
    ink: Option<crate::ui::Ink>,
    /// Its border's style and the light running round it.
    fx: crate::fx::Fx,
}

impl Edges {
    /// The border, and in Retro the ink outline round it.
    fn border(&self, state: &State, deco: &mut Deco, rect: Rect) -> Vec<Elem> {
        let Some(shaders) = state.shaders.as_ref().filter(|_| self.border) else { return Vec::new() };
        let small = |v: i32| if v > 0 { ((v as f64 * self.zoom).round() as i32).max(1) } else { 0 };
        let (width, radius) = (small(state.config.layout.border), small(self.radius));
        let key = BorderKey { rect, color: self.color, color2: self.color2, angle: state.config.border_angle, width, radius, alpha: self.alpha };
        // Software drawing (llvmpipe) shades every pixel on the processor: borders stay plain.
        let mut out = match shaders.fancy.as_ref().filter(|_| self.fx.fancy() && !state.software && width > 0) {
            Some(program) => deco.fancy(program, fancy_key(&self.fx, key, self.zoom)),
            None => deco.border(shaders, key),
        };
        if let Some(ink) = self.ink.filter(|_| state.config.retro_outline) {
            let line = small(crate::ui::Ink::LINE);
            let around = Rect::new(rect.x - width, rect.y - width, rect.w + 2 * width, rect.h + 2 * width);
            out.extend(deco.outline(shaders, BorderKey { rect: around, color: ink.line, color2: ink.line, angle: 0, width: line, radius: radius + line, alpha: self.alpha }));
        }
        out
    }

    /// The rounded box the window inside `rect` is cut to: the border's inner edge, or with
    /// no border its shadow's.
    fn shape(&self, state: &State, rect: Rect, scale: Scale<f64>) -> Option<(crate::clip::Shape, GlesTexProgram)> {
        let program = state.shaders.as_ref()?.clip.clone()?;
        if !self.round {
            return None;
        }
        let (width, radius) = self.ring_size(state);
        Some((crate::clip::Shape::new(rect, width, radius, scale)?, program))
    }

    /// The border's width and its outer corners' radius as drawn (0 wide with no border).
    fn ring_size(&self, state: &State) -> (i32, i32) {
        let small = |v: i32| if v > 0 { ((v as f64 * self.zoom).round() as i32).max(1) } else { 0 };
        let drawn = self.border && state.shaders.is_some();
        (if drawn { small(state.config.layout.border) } else { 0 }, small(self.radius))
    }

    fn shadow(&self, state: &State, deco: &mut Deco, rect: Rect) -> Vec<Elem> {
        let c = &state.config;
        if let Some(ink) = self.ink {
            let Some(program) = state.shaders.as_ref().and_then(|s| s.hard.as_ref()).filter(|_| self.shadow && c.shadows) else { return Vec::new() };
            let small = |v: i32| if v > 0 { ((v as f64 * self.zoom).round() as i32).max(1) } else { 0 };
            let (b, line) = if self.border { (small(c.layout.border), if c.retro_outline { small(crate::ui::Ink::LINE) } else { 0 }) } else { (0, 0) };
            let e = b + line;
            let rect = Rect::new(rect.x - e, rect.y - e, rect.w + 2 * e, rect.h + 2 * e);
            let radius = if self.border { small(self.radius) + line } else { 0 };
            return deco.hard_shadow(program, HardKey { rect, radius, lift: small(crate::ui::Ink::LIFT), color: ink.shade, alpha: self.alpha });
        }
        let Some(shaders) = state.shaders.as_ref().filter(|_| self.shadow && c.shadows && c.shadow_opacity > 0.0) else { return Vec::new() };
        let small = |v: i32| if v != 0 { (v as f64 * self.zoom).round() as i32 } else { 0 };
        let b = if self.border { small(c.layout.border).max(1) } else { 0 };
        let rect = Rect::new(rect.x - b, rect.y - b, rect.w + 2 * b, rect.h + 2 * b);
        deco.shadow(shaders, ShadowKey { rect, radius: small(self.radius), size: small(c.shadow_size).max(1), offset: small(c.shadow_offset), opacity: c.shadow_opacity, color: c.shadow_color, alpha: self.alpha })
    }
}

/// The numbers a border's style and light are drawn with, at `zoom` (in the overview).
fn fancy_key(fx: &crate::fx::Fx, mut border: BorderKey, zoom: f64) -> FancyKey {
    use crate::config::BorderStyle;
    let w = border.width;
    let px = |v: f64| ((v * zoom).round() as i32).max(1);
    if matches!(fx.style, BorderStyle::Gradient | BorderStyle::Turning) && border.color2 == border.color {
        border.color2 = crate::fx::partner(border.color);
    }
    let (mut pad, mut glow, mut line, mut gap) = (0, 0.0, 0, 0);
    match fx.style {
        BorderStyle::Glow => (pad, glow) = (px((w as f64 * 5.0).clamp(14.0, 32.0)), 0.7),
        BorderStyle::Double => {
            (line, gap) = (((w + 1) / 2).max(1), w.max(2));
            pad = line + gap + 1;
        }
        _ => {}
    }
    if fx.sweep.is_some() {
        pad = pad.max(px(14.0));
    }
    FancyKey { border, angle: border.angle as f32 + fx.turn, pad, glow, line, gap, sweep: fx.sweep.unwrap_or((0.0, 0.0)) }
}

/// A border's two colours: the one it starts with, and the one it runs to (the same, for a
/// border of one colour).
fn border_colors(state: &State, look: &crate::ui::Look, t: &Tile) -> ([u8; 3], [u8; 3]) {
    let c = &state.config;
    // A window holding every key says so with a border of the opposite colours.
    if state.all_keys == Some(t.id) {
        return (look.active.map(|v| 255 - v), c.border_active_to.unwrap_or(look.active).map(|v| 255 - v));
    }
    if t.active { (look.active, c.border_active_to.unwrap_or(look.active)) } else { (look.inactive, c.border_inactive_to.unwrap_or(look.inactive)) }
}

/// Fast at first, gentle at the end.
fn ease(p: f64) -> f64 {
    1.0 - (1.0 - p.clamp(0.0, 1.0)).powi(3)
}

/// How much smaller a window is as it starts to appear, and as it has gone.
const SMALL: f64 = 0.92;

/// How long a window takes to appear, and to go, in seconds at the usual speed.
pub const OPEN: f64 = 0.24;
pub const CLOSE: f64 = 0.14;
/// How long an appearing window takes to fade in: sooner than it takes to grow.
const FADE_IN: f64 = 0.12;

/// How an appearing window springs to its size.
pub struct Appear {
    /// How much of its size it starts at.
    from: f64,
    spring: crate::spring::Spring,
    /// How long it takes at the usual speed.
    pub seconds: f64,
}

impl Appear {
    /// As the settings say; the usual quick fade while nothing `moves`.
    pub fn of(options: &crate::config::Options, moves: bool) -> Appear {
        use softcore_settings::SpringStrength;
        let (from, omega, zeta, seconds) = match options.spring.then_some(options.spring_strength).filter(|_| moves) {
            None => (SMALL, 30.0, 1.0, OPEN),
            Some(SpringStrength::Soft) => (SMALL, 30.0, 0.6, OPEN),
            Some(SpringStrength::Medium) => (0.88, 28.0, 0.45, 0.32),
            Some(SpringStrength::Bouncy) => (0.85, 26.0, 0.3, 0.48),
        };
        Appear { from, spring: crate::spring::Spring::with(omega, zeta), seconds }
    }

    /// Its size as a part of its own, `t` seconds in.
    fn size(&self, t: f64) -> f64 {
        self.from + (1.0 - self.from) * self.spring.along(t)
    }
}

/// How see-through an appearing window is (0 to 1), and how big as a part of its size, `shown`
/// of the way through appearing. It grows on a quick spring of its own: with `spring` on, to a
/// touch past its size and back.
fn appearing(state: &State, shown: f64) -> (f64, f64) {
    if shown >= 1.0 {
        return (1.0, 1.0);
    }
    let grow = Appear::of(&state.config.layout, state.moves());
    let t = shown * grow.seconds;
    let alpha = ease(t / FADE_IN);
    if !state.moves() {
        return (alpha, 1.0);
    }
    (alpha, grow.size(t))
}

/// A rectangle made smaller (or larger) about its middle.
fn scaled(r: Rect, by: f64) -> Rect {
    let w = ((r.w as f64 * by).round() as i32).max(1);
    let h = ((r.h as f64 * by).round() as i32).max(1);
    Rect::new(r.x + (r.w - w) / 2, r.y + (r.h - h) / 2, w, h)
}

/// A window's piece of its column's strip of tabs: the accent for the one with the focus,
/// fainter for the one showing in a column without it, fainter still for the others.
fn tab_element(state: &mut State, t: &Tile, scale: Scale<f64>, out: &mut Vec<Elem>) {
    let Some(r) = t.tab else { return };
    let look = state.ui.look(&state.config);
    let color = match (t.active, t.hidden) {
        (true, _) => [look.active[0], look.active[1], look.active[2], 255],
        (false, false) => [look.active[0], look.active[1], look.active[2], 150],
        (false, true) => [look.active[0], look.active[1], look.active[2], 70],
    };
    let Some(win) = state.wins.get_mut(&t.id) else { return };
    if win.tab.as_ref().is_none_or(|(_, c)| *c != color) {
        win.tab = Some((Id::new(), color));
    }
    let a = color[3] as f32 / 255.0;
    let rgba = [color[0] as f32 / 255.0 * a, color[1] as f32 / 255.0 * a, color[2] as f32 / 255.0 * a, a];
    let geo: Rectangle<i32, Physical> = Rectangle::<i32, Logical>::new((r.x, r.y).into(), (r.w, r.h).into()).to_physical_precise_round(scale);
    out.push(Elem::Solid(smithay::backend::renderer::element::solid::SolidColorRenderElement::new(win.tab.as_ref().unwrap().0.clone(), geo, smithay::backend::renderer::utils::CommitCounter::default(), rgba, Kind::Unspecified)));
}

fn window_elements(state: &mut State, renderer: &mut GlesRenderer, t: &Tile, scale: Scale<f64>, wall: Option<(&mut Backdrop, &Programs)>, out: &mut Vec<Elem>) {
    tab_element(state, t, scale, out);
    if t.hidden {
        return;
    }
    let Some(mut win) = state.wins.remove(&t.id) else { return };
    if let Some(surface) = win.window.toplevel().map(|t| t.wl_surface().clone()) {
        let geo = win.window.geometry();
        let look = state.ui.look(&state.config);
        // Appearing: it fades in, growing a little; or as its effect says, drawn below.
        // One with the whole display, or zoomed, opens with the usual fade, at its pace.
        if !crate::effects::plays(t.fullscreen, t.zoom) {
            win.appear = None;
        }
        let effect = win.appear.is_some() && win.shown < 1.0;
        let (shown, size) = if effect { (1.0, 1.0) } else { appearing(state, win.shown) };
        let rect = if size != 1.0 { scaled(t.rect, size) } else { t.rect };
        let colors = border_colors(state, &look, t);
        let edges = Edges {
            border: t.border && !t.fullscreen && win.rule.border != Some(false),
            shadow: !t.fullscreen && win.rule.shadow != Some(false),
            round: !t.fullscreen,
            color: colors.0,
            color2: colors.1,
            radius: if state.config.layout.border > 0 { look.window_radius() } else { 0 },
            alpha: shown as f32,
            zoom: t.zoom,
            ink: look.ink,
            fx: crate::fx::of(state, &win.rule, t.active, win.focused_at),
        };
        // What its own line says, with the focus or without; else solid with the focus and
        // as the setting says without.
        let alpha = win.rule.opacity.unwrap_or(if t.active || t.fullscreen { 1.0 } else { state.config.inactive_opacity }) * shown as f32;
        // Appearing, it is drawn a little small. On its way somewhere it is drawn as it is,
        // never stretched, and cut off at where it has got to: growing shows more of it,
        // shrinking wipes across how it looked before.
        let grow = ((size != 1.0 || t.zoom != 1.0) && t.rect.w > 0).then(|| Scale::from(t.zoom * rect.w as f64 / t.rect.w as f64));
        let at = Point::<i32, Logical>::from((rect.x, rect.y));
        // The title bar goes above the window, as small as the window is drawn, and the border
        // and shadow go round both.
        let bar = if t.rect.w > 0 { (t.bar as f64 * t.zoom * rect.w as f64 / t.rect.w as f64).round() as i32 } else { 0 };
        let outer = Rect::new(rect.x, rect.y - bar, rect.w, rect.h + bar);
        let cut = edges.shape(state, outer, scale);
        if grow.is_none() {
            let from = out.len();
            let display = win.output.as_deref().and_then(|name| state.outputs.iter().find(|o| o.name() == name)).map(|o| Rectangle::from_size(State::output_geometry(o).size)).unwrap_or_else(|| Rectangle::new(at, (i32::MAX / 2, i32::MAX / 2).into()));
            popup_elements(renderer, &surface, at, display, scale, out);
            if let Some((shape, program)) = &cut {
                let window = logical(outer).to_physical_precise_round(scale);
                cut_from(out, from, |e| shape.cut_inside(program, e, scale, window));
            }
        }
        // Opening with an effect: drawn into a picture with its border, bar and shadow, and
        // that drawn on a mesh, backwards from gone to whole.
        if effect && let Some(mut fx) = win.appear.take() {
            let mut slot = fx.picture.take();
            let pic = window_picture(state, renderer, &mut win, t, &edges, &mut slot, &surface, rect, outer, bar, scale, alpha);
            fx.picture = slot;
            let gone = 1.0 - win.shown as f32;
            let drawn = pic.map(|(texture, pic)| crate::effects::mesh(&mut fx, gone, texture, pic, scale));
            if drawn.is_some() {
                win.appear = Some(fx);
            }
            if let Some(e) = drawn {
                out.push(Elem::Mesh(e));
                state.wins.insert(t.id, win);
                return;
            }
        }
        // Bending as it's dragged: drawn into a picture with its border, bar and shadow, and
        // that drawn on a mesh.
        if grow.is_none()
            && let Some(mut jelly) = state.jelly.take()
        {
            let bent = if jelly.id == t.id {
                let mut slot = jelly.picture.take();
                let pic = window_picture(state, renderer, &mut win, t, &edges, &mut slot, &surface, rect, outer, bar, scale, alpha);
                jelly.picture = slot;
                pic.map(|(texture, pic)| crate::wobbly::mesh(&jelly, texture, pic, scale))
            } else {
                None
            };
            state.jelly = Some(jelly);
            if let Some(e) = bent {
                out.push(Elem::Mesh(e));
                state.wins.insert(t.id, win);
                return;
            }
        }
        out.extend(edges.border(state, &mut win.deco, outer));
        let from = out.len();
        if bar > 0 {
            bar_element(state, renderer, &mut win, t, Rect::new(rect.x, rect.y - bar, rect.w, bar), scale, alpha, out);
        }
        let loc: Point<i32, Physical> = (at - geo.loc).to_physical_precise_round(scale);
        match grow {
            Some(by) => {
                let origin: Point<i32, Physical> = at.to_physical_precise_round(scale);
                let parts: Vec<WaylandSurfaceRenderElement<GlesRenderer>> = render_elements_from_surface_tree(renderer, &surface, loc, scale, alpha, Kind::Unspecified);
                out.extend(parts.into_iter().map(|e| Elem::Scaled(RescaleRenderElement::from_element(e, origin, by))));
            }
            None if t.moving => {
                let clip = Rectangle::<i32, Logical>::new(at, (rect.w, rect.h).into()).to_physical_precise_round(scale);
                let parts: Vec<WaylandSurfaceRenderElement<GlesRenderer>> = render_elements_from_surface_tree(renderer, &surface, loc, scale, alpha, Kind::Unspecified);
                out.extend(parts.into_iter().filter_map(|e| CropRenderElement::from_element(e, scale, clip)).map(Elem::Cropped));
                if let Some((texture, id)) = &win.before {
                    let has = texture.size();
                    let (w, h) = (rect.w.min((has.w as f64 / scale.x).floor() as i32), rect.h.min((has.h as f64 / scale.y).floor() as i32));
                    if w > 0 && h > 0 {
                        let src = Rectangle::<f64, Logical>::new((0.0, 0.0).into(), (w as f64 * scale.x, h as f64 * scale.y).into());
                        out.push(Elem::Texture(TextureRenderElement::from_static_texture(id.clone(), renderer.context_id(), at.to_f64().to_physical(scale), texture.clone(), 1, Transform::Normal, Some(alpha), Some(src), Some((w, h).into()), None, Kind::Unspecified)));
                    }
                }
            }
            // A window with the whole display can go to it as it is, with nothing drawn: the
            // game's own frame on the screen, a frame sooner and with nothing spent on it.
            None => surface_elements_as(renderer, &surface, at - geo.loc, scale, alpha, if t.fullscreen { Kind::ScanoutCandidate } else { Kind::Unspecified }, out),
        }
        if let Some((shape, program)) = &cut {
            cut_from(out, from, |e| shape.cut(program, e, scale));
        }
        // What shows through it, blurred: the wallpaper, since tiled windows have nothing else
        // behind them (a floating one shows the wallpaper too, not the windows under it). Where
        // the window asked for it, or all of it when it didn't say; with its corners rounded.
        if let Some((wall, programs)) = wall.filter(|_| !t.fullscreen && win.rule.blur != Some(false)) {
            let asked = with_states(&surface, |s| s.cached_state.get::<BackgroundEffectSurfaceCachedState>().current().blur_region.clone());
            // Round as the window is cut, inside its border.
            let inside = match edges.ring_size(state) {
                (width, radius) if radius > 0 => (radius - width).max(0),
                _ => look.window_radius(),
            };
            let round = Some((outer, inside));
            // Under Glass the title bar is glass too.
            if bar > 0 && state.ui.glass.is_some() {
                out.extend(wall.piece(renderer, programs, For::Window(t.id, u32::MAX), Rect::new(rect.x, rect.y - bar, rect.w, bar), shown as f32, round));
            }
            match asked {
                None => out.extend(wall.piece(renderer, programs, For::Window(t.id, 0), rect, shown as f32, round)),
                Some(region) => {
                    // In the window's own coordinates, past its shadow (`geo.loc`), drawn at its
                    // size now.
                    let by = if t.rect.w > 0 && geo.size.w > 0 { rect.w as f64 / geo.size.w as f64 } else { 1.0 };
                    let pieces = crate::blur::region(&region, geo);
                    for (i, r) in pieces.into_iter().enumerate() {
                        let at = |v: i32, from: i32| (((v - from) as f64) * by).round() as i32;
                        let piece = Rect::new(rect.x + at(r.loc.x, geo.loc.x), rect.y + at(r.loc.y, geo.loc.y), at(r.loc.x + r.size.w, r.loc.x), at(r.loc.y + r.size.h, r.loc.y));
                        out.extend(wall.piece(renderer, programs, For::Window(t.id, i as u32 + 1), piece, shown as f32, round));
                    }
                }
            }
        }
        out.extend(edges.shadow(state, &mut win.deco, outer));
    }
    state.wins.insert(t.id, win);
}

/// The elements from `from` on, each put through `f`.
fn cut_from(out: &mut Vec<Elem>, from: usize, f: impl Fn(Elem) -> Elem) {
    let tail: Vec<Elem> = out.drain(from..).collect();
    out.extend(tail.into_iter().map(f));
}

/// A window bending as it's dragged: it, its border, title bar and shadow drawn into a
/// picture, with room round them for a glow, and the picture on the jelly's mesh.
#[allow(clippy::too_many_arguments)]
fn window_picture(state: &mut State, renderer: &mut GlesRenderer, win: &mut crate::state::Win, t: &Tile, edges: &Edges, slot: &mut Option<GlesTexture>, surface: &WlSurface, rect: Rect, outer: Rect, bar: i32, scale: Scale<f64>, alpha: f32) -> Option<(GlesTexture, Rect)> {
    let pic = picture_area(state, outer);
    let local = |r: Rect| Rect::new(r.x - pic.x, r.y - pic.y, r.w, r.h);
    let mut parts = Vec::new();
    parts.extend(edges.border(state, &mut win.deco, local(outer)));
    let from = parts.len();
    if bar > 0 {
        bar_element(state, renderer, win, t, local(Rect::new(rect.x, rect.y - bar, rect.w, bar)), scale, alpha, &mut parts);
    }
    let geo = win.window.geometry();
    surface_elements(renderer, surface, Point::<i32, Logical>::from((rect.x - pic.x, rect.y - pic.y)) - geo.loc, scale, alpha, &mut parts);
    if let Some((shape, program)) = edges.shape(state, local(outer), scale) {
        cut_from(&mut parts, from, |e| shape.cut(&program, e, scale));
    }
    parts.extend(edges.shadow(state, &mut win.deco, local(outer)));
    Some((render_picture(renderer, &parts, pic, scale, slot)?, pic))
}

/// The part of the display a window's picture covers: the window with room round it for its
/// glow and shadow.
fn picture_area(state: &State, outer: Rect) -> Rect {
    let c = &state.config;
    let m = c.layout.border.max(0) + 34.max(c.shadow_size + c.shadow_offset.abs() + 2);
    Rect::new(outer.x - m, outer.y - m, outer.w + 2 * m, outer.h + 2 * m)
}

/// `parts`, placed from `pic`'s corner, drawn into a picture of `pic`'s size: the one in
/// `slot` while it is that size, else a new one, kept there for the next frame.
fn render_picture(renderer: &mut GlesRenderer, parts: &[Elem], pic: Rect, scale: Scale<f64>, slot: &mut Option<GlesTexture>) -> Option<GlesTexture> {
    let size: smithay::utils::Size<i32, Physical> = smithay::utils::Size::<i32, Logical>::from((pic.w.max(0), pic.h.max(0))).to_physical_precise_round(scale);
    if !crate::capture::drawable(size) {
        return None;
    }
    let mut texture = match slot.take().filter(|t| t.size().w == size.w && t.size().h == size.h) {
        Some(t) => t,
        None => renderer.create_buffer(Fourcc::Abgr8888, (size.w, size.h).into()).ok()?,
    };
    {
        let mut fb = renderer.bind(&mut texture).ok()?;
        OutputDamageTracker::new(size, scale, Transform::Normal).render_output(renderer, &mut fb, 0, parts, [0.0, 0.0, 0.0, 0.0]).ok()?;
    }
    *slot = Some(texture.clone());
    Some(texture)
}

/// A window's title bar, drawn at `at`: painted again only when what it shows changed.
#[allow(clippy::too_many_arguments)]
fn bar_element(state: &mut State, renderer: &mut GlesRenderer, win: &mut crate::state::Win, t: &Tile, at: Rect, scale: Scale<f64>, alpha: f32, out: &mut Vec<Elem>) {
    let (title, app_id) = State::title_and_app_id(&win.window);
    let bar = crate::titlebar::bar(&state.config);
    // As large as decor draws it, in the display's pixels.
    let px = (t.bar as f32 * 0.55).round() as u32 * scale.x.ceil() as u32;
    let icon = win.window.toplevel().map(|top| top.wl_surface().clone()).filter(|_| bar.icon).and_then(|s| crate::winicon::of(state, &s, &app_id, px));
    let view = crate::titlebar::View {
        title: if title.is_empty() { app_id } else { title },
        icon,
        size: (((t.rect.w as f64 / t.zoom).round() as i32).max(1), t.bar),
        scale: scale.x.ceil() as i32,
        active: t.active,
        hover: state.bars.hover.filter(|(id, _)| *id == t.id).map(|(_, p)| p),
        floating: t.floating,
        maximized: if t.floating { state.layout.float(t.id).before.is_some() } else { state.layout.column_maximized(t.id) },
        bar,
        over_buttons: state.bars.hover.is_some_and(|(id, _)| id == t.id),
        look: state.ui.look_count,
    };
    if win.bar.as_ref().is_none_or(|(v, _)| *v != view) {
        let buffer = state.ui.title_buffer(&state.config, &view);
        win.bar = Some((view, buffer));
    }
    let Some((_, buffer)) = &win.bar else { return };
    let loc = Point::<i32, Logical>::from((at.x, at.y)).to_f64().to_physical(scale);
    if let Ok(e) = MemoryRenderBufferRenderElement::from_buffer(renderer, loc, buffer, Some(alpha), None, Some((at.w, at.h).into()), Kind::Unspecified) {
        out.push(Elem::Memory(e));
    }
}

/// A window that has closed, fading out where it stood: a picture of its last frame.
pub struct Closing {
    output: String,
    rect: Rect,
    texture: GlesTexture,
    id: Id,
    deco: Deco,
    edges: Edges,
    /// From 0 to 1, when it is gone.
    pub t: f64,
    /// Its effect, when it has one past the usual fade, and how long it takes in seconds.
    fx: Option<crate::effects::Playing>,
    pub duration: f64,
}

/// Keep a picture of a window that is about to leave, so it can fade out.
pub fn start_closing(state: &mut State, id: WinId, moment: crate::effects::Moment) {
    if !state.config.animations {
        return;
    }
    let Some(output) = state.wins.get(&id).and_then(|w| w.output.as_deref()).and_then(|n| state.output_named(n)).cloned() else { return };
    let Some(t) = state.tiles(&output).into_iter().find(|t| t.id == id && !t.hidden) else { return };
    remember(state, id);
    let Some(texture) = state.wins.get_mut(&id).and_then(|w| w.picture.take()) else { return };
    let look = state.ui.look(&state.config);
    let colors = border_colors(state, &look, &t);
    let rule = state.wins.get(&id).map(|w| w.rule.clone()).unwrap_or_default();
    let edges = Edges {
        border: t.border && !t.fullscreen && rule.border != Some(false),
        shadow: !t.fullscreen && rule.shadow != Some(false),
        round: !t.fullscreen,
        color: colors.0,
        color2: colors.1,
        radius: if state.config.layout.border > 0 { look.window_radius() } else { 0 },
        alpha: 1.0,
        zoom: t.zoom,
        ink: look.ink,
        fx: crate::fx::Fx { sweep: None, ..state.wins.get(&id).map(|w| crate::fx::of(state, &rule, t.active, w.focused_at)).unwrap_or_default() },
    };
    // A window with the whole display (a game) just goes, faded as before.
    let effect = if !crate::effects::plays(t.fullscreen, t.zoom) { crate::config::WindowEffect::Default } else { crate::effects::chosen(state, &rule, moment) };
    let fx = (effect != crate::config::WindowEffect::Default).then(|| crate::effects::Playing::new(effect, id));
    let duration = if fx.is_some() { crate::effects::duration(effect) } else { CLOSE };
    state.closing.push(Closing { output: output.name(), rect: t.rect, texture, id: Id::new(), deco: Deco::default(), edges, t: 0.0, fx, duration });
}

/// Windows about to change size on their way somewhere: keep how each looks now, to show
/// where its new frame doesn't reach yet. Those that have arrived let theirs go.
pub fn keep_before(state: &mut State) {
    let resizing: Vec<(WinId, f64)> = state.outputs.clone().iter().flat_map(|o| state.tiles(o).into_iter().filter(|t| t.resizing).map(|t| (t.id, o.current_scale().fractional_scale())).collect::<Vec<_>>()).collect();
    for w in state.wins.iter_mut().filter(|(id, _)| !resizing.iter().any(|(r, _)| r == *id)) {
        w.1.before = None;
    }
    let new: Vec<(WinId, f64)> = resizing.into_iter().filter(|(id, _)| state.wins.get(id).is_some_and(|w| w.before.is_none())).collect();
    if new.is_empty() {
        return;
    }
    let Some(mut backend) = state.backend.take() else { return };
    for (id, scale) in new {
        let texture = snapshot(state, backend.renderer(), id, scale);
        if let Some(w) = state.wins.get_mut(&id) {
            w.before = texture.map(|t| (t, Id::new()));
        }
    }
    state.backend = Some(backend);
}

/// Take a window's picture while it has one to take: just before its client takes the frame
/// away, or the window goes. By the time it is gone there is nothing left to draw (which is
/// why a program that is killed outright just vanishes: its frame went with it).
pub fn remember(state: &mut State, id: WinId) {
    if !state.config.animations || state.wins.get(&id).is_none_or(|w| w.picture.is_some()) {
        return;
    }
    let scale = state.wins.get(&id).and_then(|w| w.output.as_deref()).and_then(|n| state.output_named(n)).map(|o| o.current_scale().fractional_scale()).unwrap_or(1.0);
    let Some(mut backend) = state.backend.take() else { return };
    let texture = snapshot(state, backend.renderer(), id, scale);
    state.backend = Some(backend);
    if let Some(w) = state.wins.get_mut(&id) {
        w.picture = texture;
    }
}

fn snapshot(state: &State, renderer: &mut GlesRenderer, id: WinId, scale: f64) -> Option<GlesTexture> {
    let size = state.source_size(&crate::capture::Source::Window(id))?;
    let win = state.wins.get(&id)?;
    let surface = win.window.toplevel()?.wl_surface().clone();
    let mut elements = Vec::new();
    let at = Point::from((0, 0)) - win.window.geometry().loc;
    surface_elements(renderer, &surface, at, Scale::from(scale), 1.0, &mut elements);
    // A surface on its way out has let go of its subsurfaces, and of itself as the tree's
    // first, but still has its own frame: that, alone.
    if elements.is_empty() && !smithay::utils::IsAlive::alive(&surface) {
        let loc = at.to_physical_precise_round::<_, i32>(Scale::from(scale)).to_f64();
        if let Ok(Some(e)) = with_states(&surface, |states| WaylandSurfaceRenderElement::from_surface(renderer, &surface, states, loc, 1.0, Kind::Unspecified)) {
            elements.push(Elem::Surface(e));
        }
    }
    if elements.is_empty() {
        return None;
    }
    let mut texture: GlesTexture = renderer.create_buffer(Fourcc::Abgr8888, (size.w, size.h).into()).ok()?;
    {
        let mut fb = renderer.bind(&mut texture).ok()?;
        OutputDamageTracker::new(size, scale, Transform::Normal).render_output(renderer, &mut fb, 0, &elements, [0.0, 0.0, 0.0, 0.0]).ok()?;
    }
    Some(texture)
}

fn closing_elements(state: &mut State, renderer: &mut GlesRenderer, output: &Output, scale: Scale<f64>, out: &mut Vec<Elem>) {
    let mut closing = std::mem::take(&mut state.closing);
    let name = output.name();
    for c in closing.iter_mut().rev().filter(|c| c.output == name) {
        // With an effect: its last frame, border and shadow drawn once into a picture, and
        // that drawn on a mesh, from whole to gone.
        if let Some(fx) = c.fx.as_mut() {
            if fx.picture.is_none() {
                let pic = picture_area(state, c.rect);
                let local = Rect::new(c.rect.x - pic.x, c.rect.y - pic.y, c.rect.w, c.rect.h);
                let mut parts = c.edges.border(state, &mut c.deco, local);
                let loc = Point::<i32, Logical>::from((local.x, local.y)).to_f64().to_physical(scale);
                let last = Elem::Texture(TextureRenderElement::from_static_texture(c.id.clone(), renderer.context_id(), loc, c.texture.clone(), 1, Transform::Normal, Some(1.0), None, Some((local.w, local.h).into()), None, Kind::Unspecified));
                parts.push(match c.edges.shape(state, local, scale) {
                    Some((shape, program)) => shape.cut(&program, last, scale),
                    None => last,
                });
                parts.extend(c.edges.shadow(state, &mut c.deco, local));
                let mut slot = None;
                if render_picture(renderer, &parts, pic, scale, &mut slot).is_none() {
                    c.fx = None;
                    continue;
                }
                fx.picture = slot;
            }
            if let Some(texture) = fx.picture.clone() {
                out.push(Elem::Mesh(crate::effects::mesh(fx, c.t as f32, texture, picture_area(state, c.rect), scale)));
            }
            continue;
        }
        let gone = ease(c.t);
        let rect = if state.moves() { scaled(c.rect, 1.0 - (1.0 - SMALL) * gone) } else { c.rect };
        c.edges.alpha = 1.0 - gone as f32;
        out.extend(c.edges.border(state, &mut c.deco, rect));
        let loc = Point::<i32, Logical>::from((rect.x, rect.y)).to_f64().to_physical(scale);
        let last = Elem::Texture(TextureRenderElement::from_static_texture(c.id.clone(), renderer.context_id(), loc, c.texture.clone(), 1, Transform::Normal, Some(c.edges.alpha), None, Some((rect.w, rect.h).into()), None, Kind::Unspecified));
        out.push(match c.edges.shape(state, rect, scale) {
            Some((shape, program)) => shape.cut(&program, last, scale),
            None => last,
        });
        out.extend(c.edges.shadow(state, &mut c.deco, rect));
    }
    state.closing = closing;
}

/// Where a carried window would be put down: an outline in the accent, faintly filled.
fn spot_elements(state: &mut State, output: &str, scale: Scale<f64>, out: &mut Vec<Elem>) {
    let Some(mut d) = state.drag.take() else { return };
    // Where a carried window would go among the columns, or the part of the screen a
    // floating one would snap to.
    let mark = d.spot.as_ref().filter(|s| s.1 == output).map(|s| s.2).or_else(|| d.snap.as_ref().filter(|s| s.0 == output).map(|s| s.1));
    if let Some(r) = mark.as_ref()
        && let Some(shaders) = state.shaders.as_ref()
    {
        let look = state.ui.look(&state.config);
        let w = 2;
        let inner = Rect::new(r.x + w, r.y + w, (r.w - 2 * w).max(1), (r.h - 2 * w).max(1));
        out.extend(d.mark.border(shaders, BorderKey { rect: inner, color: look.active, color2: look.active, angle: 0, width: w, radius: look.radius.min(r.w / 2).min(r.h / 2), alpha: 1.0 }));
        let a = 0.25;
        let rgba = [look.active[0] as f32 / 255.0 * a, look.active[1] as f32 / 255.0 * a, look.active[2] as f32 / 255.0 * a, a];
        let geo: Rectangle<i32, Physical> = Rectangle::<i32, Logical>::new((r.x, r.y).into(), (r.w, r.h).into()).to_physical_precise_round(scale);
        out.push(Elem::Solid(smithay::backend::renderer::element::solid::SolidColorRenderElement::new(d.mark_id.clone(), geo, smithay::backend::renderer::utils::CommitCounter::default(), rgba, Kind::Unspecified)));
    }
    state.drag = Some(d);
}

/// The window switcher, over a dimmed display, on the display that has the focus.
fn switcher_elements(state: &mut State, renderer: &mut GlesRenderer, output: &Output, scale: Scale<f64>, screen: (i32, i32), out: &mut Vec<Elem>) {
    if state.switcher.is_none() || state.active_output() != Some(output) {
        return;
    }
    if let Some((buffer, (w, h))) = state.ui.switcher_buffer(&state.config, screen, state.switcher.as_mut().unwrap()) {
        let loc = Point::<i32, Logical>::from(((screen.0 - w) / 2, (screen.1 - h) / 2)).to_f64().to_physical(scale);
        if let Ok(e) = MemoryRenderBufferRenderElement::from_buffer(renderer, loc, &buffer, None, None, None, Kind::Unspecified) {
            out.push(Elem::Memory(e));
        }
    }
    let Some(id) = state.switcher.as_ref().map(|s| s.dim.clone()) else { return };
    let a = 140.0 / 255.0;
    let geo: Rectangle<i32, Physical> = Rectangle::<i32, Logical>::new((0, 0).into(), (screen.0, screen.1).into()).to_physical_precise_round(scale);
    out.push(Elem::Solid(smithay::backend::renderer::element::solid::SolidColorRenderElement::new(id, geo, smithay::backend::renderer::utils::CommitCounter::default(), [0.0, 0.0, 0.0, a], Kind::Unspecified)));
}

/// Everything on a display, top first, and the colour behind it all: magnified when the
/// magnifier is on.
pub fn elements(state: &mut State, renderer: &mut GlesRenderer, output: &Output, cursor: bool, panels: bool) -> (Vec<Elem>, [f32; 4]) {
    let (out, clear) = scene(state, renderer, output, cursor, panels);
    if out.is_empty() {
        return (out, clear);
    }
    match crate::zoom::view(state, output) {
        Some(view) => match magnified(state, renderer, output, (cursor, panels), &out, clear, view) {
            Some(e) => (vec![e], clear),
            None => (out, clear),
        },
        None => (out, clear),
    }
}

/// The frame drawn at its usual size into a picture, and the view's part of that picture
/// drawn over the whole display.
fn magnified(state: &mut State, renderer: &mut GlesRenderer, output: &Output, (cursor, panels): (bool, bool), out: &[Elem], clear: [f32; 4], view: Rectangle<f64, Logical>) -> Option<Elem> {
    let fraction = output.current_scale().fractional_scale();
    let scale = Scale::from(fraction);
    let mode = output.current_mode().map(|m| output.current_transform().transform_size(m.size))?;
    let key = (output.name(), cursor, panels);
    let context = renderer.context_id();
    let kept = state.zoom.pictures.remove(&key).filter(|p| p.context == context && p.size == mode && p.scale == fraction);
    // A kept picture holds what its tracker drew last, so only what changed since is drawn.
    let (mut picture, age) = match kept {
        Some(p) => (p, 1),
        None => {
            let texture = renderer.create_buffer(Fourcc::Abgr8888, (mode.w, mode.h).into()).ok()?;
            (crate::zoom::Picture { context: context.clone(), texture, size: mode, scale: fraction, tracker: OutputDamageTracker::new(mode, scale, Transform::Normal), id: Id::new() }, 0)
        }
    };
    let changed = {
        let mut fb = renderer.bind(&mut picture.texture).ok()?;
        picture.tracker.render_output(renderer, &mut fb, age, out, clear).ok()?.damage.is_some()
    };
    if changed {
        picture.id = Id::new();
    }
    let (id, texture) = (picture.id.clone(), picture.texture.clone());
    state.zoom.pictures.insert(key, picture);
    let size = State::output_size(output);
    let src = Rectangle::<f64, Logical>::new((view.loc.x * scale.x, view.loc.y * scale.y).into(), (view.size.w * scale.x, view.size.h * scale.y).into());
    Some(Elem::Texture(TextureRenderElement::from_static_texture(id, context, (0.0, 0.0), texture, 1, Transform::Normal, None, Some(src), Some(size), None, Kind::Unspecified)))
}

fn scene(state: &mut State, renderer: &mut GlesRenderer, output: &Output, cursor: bool, panels: bool) -> (Vec<Elem>, [f32; 4]) {
    let scale = Scale::from(output.current_scale().fractional_scale());
    let mut out = Vec::new();
    if !state.display_on(output) {
        return (out, [0.0, 0.0, 0.0, 1.0]);
    }
    if cursor {
        cursor_elements(state, renderer, output, scale, &mut out);
    }
    if state.lock.locked {
        // Nothing of the session is drawn while locked, whether or not the lock screen has
        // shown up yet.
        if let Some((_, s)) = state.lock.surfaces.iter().find(|(o, _)| o == output) {
            surface_elements(renderer, s.wl_surface(), (0, 0).into(), scale, 1.0, &mut out);
        }
        return (out, [0.0, 0.0, 0.0, 1.0]);
    }

    let size = State::output_size(output);
    // Softcore's own surfaces, which under Glass show the blur of what is under them: where
    // each is in `out` (its piece goes right under it) and where it is on the display.
    let mut own: Vec<(usize, Rect)> = Vec::new();
    let glass = state.ui.glass.is_some();
    // Each of them is the first thing it puts in `out`, and only that is a picture.
    let mut mark = |out: &Vec<Elem>, from: usize, at: Option<Rect>| {
        if let Some(r) = at.filter(|_| glass && matches!(out.get(from), Some(Elem::Memory(_)))) {
            own.push((from + 1, r));
        }
    };
    if panels {
        let from = out.len();
        switcher_elements(state, renderer, output, scale, (size.w, size.h), &mut out);
        mark(&out, from, state.ui.switcher_size().map(|(w, h)| Rect::new((size.w - w) / 2, (size.h - h) / 2, w, h)));
        let from = out.len();
        crate::shot::elements(state, renderer, output, scale, &mut out);
        mark(&out, from, state.ui.shot_size().map(|(w, h)| Rect::new((size.w - w) / 2, (size.h - h - 48).max(0), w, h)));
    }
    if panels
        && state.active_output() == Some(output)
        && let Some((buffer, (w, h))) = state.ui.panel_buffer(&state.config, state.mod_is_alt(), (size.w, size.h), state.picker.as_mut())
    {
        let loc = Point::<i32, Logical>::from(((size.w - w) / 2, (size.h - h) / 2)).to_f64().to_physical(scale);
        if let Ok(e) = MemoryRenderBufferRenderElement::from_buffer(renderer, loc, &buffer, None, None, None, Kind::Unspecified) {
            let from = out.len();
            out.push(Elem::Memory(e));
            mark(&out, from, Some(Rect::new((size.w - w) / 2, (size.h - h) / 2, w, h)));
        }
    }

    // The list of what can follow a chord's keys, low in the middle of the screen.
    if panels
        && state.config.chord_panel
        && state.active_output() == Some(output)
        && let Some(chord) = &state.chord
    {
        let view = crate::chord::view(&state.config, chord);
        let (buffer, (w, h)) = state.ui.chord_buffer(&state.config, state.mod_is_alt(), (size.w, size.h), &view);
        let loc = Point::<i32, Logical>::from(((size.w - w) / 2, (size.h - h - 48).max(0))).to_f64().to_physical(scale);
        if let Ok(e) = MemoryRenderBufferRenderElement::from_buffer(renderer, loc, &buffer, None, None, None, Kind::Unspecified) {
            let from = out.len();
            out.push(Elem::Memory(e));
            mark(&out, from, Some(Rect::new((size.w - w) / 2, (size.h - h - 48).max(0), w, h)));
        }
    }

    let bg = state.ui.look(&state.config).background;
    let clear = [bg[0] as f32 / 255.0, bg[1] as f32 / 255.0, bg[2] as f32 / 255.0, 1.0];
    let mut tiles = state.tiles(output);
    let name = output.name();
    // A window being carried by the pointer, over everything, and the mark of where it
    // would be put down.
    if let Some(t) = crate::float::carried(state, output, &mut tiles) {
        window_elements(state, renderer, &t, scale, None, &mut out);
    }
    spot_elements(state, &name, scale, &mut out);
    // Under Glass, what is behind is always blurred, as strongly as Glass says and squeezed
    // into its band.
    let glass = state.ui.glass;
    let programs = state.blur.programs.clone().filter(|_| state.config.blur || glass.is_some());
    let mut behind = state.blur.outputs.remove(&name).unwrap_or_default();
    let mode = output.current_mode().map(|m| output.current_transform().transform_size(m.size)).unwrap_or_default();
    let how = crate::blur::How { strength: glass.as_ref().map_or(state.config.blur_strength, crate::glass::strength), band: crate::glass::Band::of(glass, state.ui.dark()), half: state.software };

    // From the bottom up, since what is above may want a blurred picture of what is below.
    let mut low = Vec::new();
    layer_elements(state, renderer, output, Layer::Bottom, scale, None, &mut low);
    layer_elements(state, renderer, output, Layer::Background, scale, None, &mut low);
    match &programs {
        Some(p) if !tiles.is_empty() => crate::blur::update(&mut behind.wall, renderer, p, mode, scale.x, how, &low, clear),
        _ => behind.wall = None,
    }
    let mut under = Vec::new();
    closing_elements(state, renderer, output, scale, &mut under);
    for t in tiles.iter().rev().filter(|t| !t.fullscreen && !t.above) {
        window_elements(state, renderer, t, scale, behind.wall.as_mut().zip(programs.as_ref()), &mut under);
    }
    crate::overview::backdrop(state, output, scale, &mut under);
    under.append(&mut low);

    let wanted: Vec<(WlSurface, Rect)> = if programs.is_some() { [Layer::Overlay, Layer::Top].into_iter().flat_map(|l| layer_blur(state, output, l)).collect() } else { Vec::new() };
    match &programs {
        Some(p) if !wanted.is_empty() || !own.is_empty() => crate::blur::update(&mut behind.scene, renderer, p, mode, scale.x, how, &under, clear),
        _ => behind.scene = None,
    }
    let mut n = 0;
    layer_elements(state, renderer, output, Layer::Overlay, scale, behind.scene.as_mut().zip(programs.as_ref()).map(|(b, p)| (b, p, wanted.as_slice(), &mut n)), &mut out);
    for t in tiles.iter().rev().filter(|t| t.fullscreen || t.above) {
        window_elements(state, renderer, t, scale, None, &mut out);
    }
    layer_elements(state, renderer, output, Layer::Top, scale, behind.scene.as_mut().zip(programs.as_ref()).map(|(b, p)| (b, p, wanted.as_slice(), &mut n)), &mut out);
    out.append(&mut under);
    // Under Softcore's own surfaces, last placed first so the places before stay where they were.
    if let (Some(scene), Some(p)) = (behind.scene.as_mut(), programs.as_ref()) {
        let radius = rivet_look::theme::r_lg() as i32;
        for (i, (at, r)) in own.into_iter().enumerate().rev() {
            if let Some(piece) = scene.piece(renderer, p, For::Own(i as u32), r, 1.0, Some((r, radius))) {
                out.insert(at, piece);
            }
        }
    }
    state.blur.outputs.insert(name, behind);

    (out, clear)
}

/// After a frame is shown: tell clients they may draw the next one. Windows out of sight are
/// told once a second, so they keep working without drawing at full speed: so are the
/// windows a window with the whole display covers, and every window while the session is
/// locked or the display is off. `lands`: when a frame drawn after this one reaches the screen at the soonest, on
/// CLOCK_MONOTONIC, where the display knows (else a refresh from now).
pub fn frame_done(state: &State, output: &Output, lands: Option<Duration>) {
    let time = state.start.elapsed();
    let visible = shown(state, output);
    let to = |_: &WlSurface, _: &smithay::wayland::compositor::SurfaceData| Some(output.clone());
    let mut held = false;
    for (id, win) in &state.wins {
        if win.output.as_deref() != Some(output.name().as_str()) {
            continue;
        }
        // Drawing in software, a window whose last frame changed nothing gets its next frame
        // callback `STILL` after the one before.
        if state.software && visible.contains(id) && win.window.toplevel().is_some_and(|t| crate::shm_damage::still(t.wl_surface())) {
            win.window.send_frame(output, time, Some(crate::shm_damage::STILL), |_, _| None);
            held = true;
            continue;
        }
        if visible.contains(id) {
            win.window.send_frame(output, time, Some(Duration::ZERO), to);
        } else {
            // Shown on no display: Smithay then sends only once the throttle is up.
            win.window.send_frame(output, time, Some(crate::pacing::HIDDEN), |_, _| None);
        }
    }
    // A held callback goes out with a frame drawn after it is due, even if nothing else
    // asks for one.
    if held && !state.still_timer.replace(true) {
        let timer = smithay::reexports::calloop::timer::Timer::from_duration(crate::shm_damage::STILL);
        let _ = state.handle.insert_source(timer, |_, _, state| {
            state.still_timer.set(false);
            state.queue_redraw();
            smithay::reexports::calloop::timer::TimeoutAction::Drop
        });
    }
    for w in &state.unmapped {
        w.send_frame(output, time, Some(Duration::ZERO), to);
    }
    for layer in layer_map_for_output(output).layers() {
        layer.send_frame(output, time, Some(Duration::ZERO), to);
    }
    for (o, s) in &state.lock.surfaces {
        if o == output {
            send_frames_surface_tree(s.wl_surface(), output, time, Some(Duration::ZERO), to);
        }
    }
    if let CursorImageStatus::Surface(s) = &state.cursor_status {
        send_frames_surface_tree(s, output, time, Some(Duration::ZERO), to);
    }
    crate::pacing::frame_done(state, output, &visible, lands);
}

/// The windows in sight on a display.
fn shown(state: &State, output: &Output) -> Vec<crate::layout::WinId> {
    if state.lock.locked || !state.display_on(output) {
        return Vec::new();
    }
    let tiles = state.tiles(output);
    let screen = state.layout.monitor(&output.name()).map(|m| state.layout.mons[m].size).map(|(w, h)| crate::layout::Rect::new(0, 0, w, h));
    let covered = tiles.iter().any(|t| t.fullscreen && !t.hidden && !t.moving && Some(t.rect) == screen);
    tiles.iter().filter(|t| !t.hidden && (!covered || t.fullscreen || t.above)).map(|t| t.id).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(rects: &[Rect]) -> i32 {
        rects.iter().map(|r| r.w * r.h).sum()
    }

    #[test]
    fn around_a_hole_covers_the_rest_once() {
        let outer = Rect::new(-3, -3, 106, 86);
        let hole = inside(Rect::new(0, 0, 100, 80), 9);
        let pieces = around(outer, hole);
        assert_eq!(pieces.len(), 4);
        assert_eq!(area(&pieces), outer.w * outer.h - hole.w * hole.h);
        for (i, a) in pieces.iter().enumerate() {
            assert!(!a.intersects(&hole));
            for b in &pieces[i + 1..] {
                assert!(!a.intersects(b));
            }
        }
    }

    #[test]
    fn a_window_too_small_for_a_hole_is_drawn_whole() {
        let outer = Rect::new(0, 0, 20, 20);
        assert_eq!(around(outer, inside(Rect::new(2, 2, 16, 16), 12)), vec![outer]);
    }
}
