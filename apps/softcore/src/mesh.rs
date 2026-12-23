//! A window's picture drawn on a mesh of triangles, each corner with its own place and
//! opacity: wobbly windows bend it, and the open, close and minimize effects bend, break up,
//! melt or burn it. Its own small GLES program, since the renderer's draw rectangles only.

use std::cell::RefCell;

use smithay::backend::renderer::Texture;
use smithay::backend::renderer::element::{Element, Id, Kind, RenderElement, UnderlyingStorage};
use smithay::backend::renderer::gles::{GlesError, GlesFrame, GlesRenderer, GlesTexture, ffi};
use smithay::backend::renderer::utils::{CommitCounter, DamageSet, OpaqueRegions};
use smithay::utils::{Buffer, Physical, Point, Rectangle, Scale, Size};

/// One corner of a triangle: where it goes on the display (physical pixels), where it is on
/// the picture (0 to 1 each way), and how opaque it is.
#[derive(Clone, Copy, Debug)]
pub struct Vertex {
    pub at: [f32; 2],
    pub uv: [f32; 2],
    pub alpha: f32,
}

/// A picture on a mesh.
#[derive(Debug, Clone)]
pub struct MeshElement {
    id: Id,
    commit: CommitCounter,
    texture: GlesTexture,
    /// Three to a triangle.
    vertices: Vec<f32>,
    bounds: Rectangle<i32, Physical>,
    /// Burning: how far the fire has eaten (0 to 1); below 0, none.
    burn: f32,
    /// The picture's size, for the fire's grain.
    size: [f32; 2],
}

impl MeshElement {
    pub fn new(id: Id, commit: CommitCounter, texture: GlesTexture, triangles: &[Vertex], burn: Option<f32>) -> MeshElement {
        let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
        let mut vertices = Vec::with_capacity(triangles.len() * 5);
        // A picture drawn by the renderer may be stored bottom row first.
        let flip = texture.is_y_inverted();
        for v in triangles {
            for a in 0..2 {
                lo[a] = lo[a].min(v.at[a]);
                hi[a] = hi[a].max(v.at[a]);
            }
            vertices.extend_from_slice(&[v.at[0], v.at[1], v.uv[0], if flip { 1.0 - v.uv[1] } else { v.uv[1] }, v.alpha]);
        }
        if triangles.is_empty() {
            (lo, hi) = ([0.0; 2], [0.0; 2]);
        }
        let bounds = Rectangle::new(Point::from((lo[0].floor() as i32, lo[1].floor() as i32)), Size::from(((hi[0] - lo[0].floor()).ceil() as i32 + 1, (hi[1] - lo[1].floor()).ceil() as i32 + 1)));
        let s = texture.size();
        MeshElement { id, commit, texture, vertices, bounds, burn: burn.unwrap_or(-1.0), size: [s.w as f32, s.h as f32] }
    }

    /// A grid of `cols` by `rows` cells over the picture, each corner placed by `place`
    /// (given its place on the picture, 0 to 1 each way), which also says how opaque it is.
    pub fn grid(cols: usize, rows: usize, mut place: impl FnMut(f32, f32) -> ([f32; 2], f32)) -> Vec<Vertex> {
        let mut points = Vec::with_capacity((cols + 1) * (rows + 1));
        for r in 0..=rows {
            for c in 0..=cols {
                let uv = [c as f32 / cols as f32, r as f32 / rows as f32];
                let (at, alpha) = place(uv[0], uv[1]);
                points.push(Vertex { at, uv, alpha });
            }
        }
        let mut out = Vec::with_capacity(cols * rows * 6);
        let at = |r: usize, c: usize| points[r * (cols + 1) + c];
        for r in 0..rows {
            for c in 0..cols {
                for (dr, dc) in [(0, 0), (0, 1), (1, 1), (0, 0), (1, 1), (1, 0)] {
                    out.push(at(r + dr, c + dc));
                }
            }
        }
        out
    }

    /// One rectangle of the picture (`uv`: left, top, right, bottom) drawn at the four
    /// corners given, clockwise from the top left.
    pub fn quad(out: &mut Vec<Vertex>, uv: [f32; 4], corners: [[f32; 2]; 4], alpha: f32) {
        let c = [(corners[0], [uv[0], uv[1]]), (corners[1], [uv[2], uv[1]]), (corners[2], [uv[2], uv[3]]), (corners[3], [uv[0], uv[3]])];
        for i in [0, 1, 2, 0, 2, 3] {
            out.push(Vertex { at: c[i].0, uv: c[i].1, alpha });
        }
    }
}

impl Element for MeshElement {
    fn id(&self) -> &Id {
        &self.id
    }

    fn current_commit(&self) -> CommitCounter {
        self.commit
    }

    fn src(&self) -> Rectangle<f64, Buffer> {
        Rectangle::from_size(self.texture.size().to_f64())
    }

    fn geometry(&self, _scale: Scale<f64>) -> Rectangle<i32, Physical> {
        self.bounds
    }

    fn damage_since(&self, scale: Scale<f64>, _commit: Option<CommitCounter>) -> DamageSet<i32, Physical> {
        // It changes every frame it's drawn: all of it.
        DamageSet::from_slice(&[Rectangle::from_size(self.geometry(scale).size)])
    }

    fn opaque_regions(&self, _scale: Scale<f64>) -> OpaqueRegions<i32, Physical> {
        OpaqueRegions::default()
    }

    fn alpha(&self) -> f32 {
        1.0
    }

    fn kind(&self) -> Kind {
        Kind::Unspecified
    }
}

/// The mesh's program, made once for each GL context.
struct Program {
    context: usize,
    program: u32,
    pos: u32,
    uv: u32,
    alpha: u32,
    proj: i32,
    tex: i32,
    burn: i32,
    size: i32,
}

thread_local! {
    static PROGRAM: RefCell<Option<Program>> = const { RefCell::new(None) };
}

const VERTEX: &str = "
attribute vec2 pos;
attribute vec2 uv;
attribute float alpha;
uniform mat3 proj;
varying vec2 v_uv;
varying float v_alpha;
void main() {
    vec3 p = proj * vec3(pos, 1.0);
    gl_Position = vec4(p.xy, 0.0, 1.0);
    v_uv = uv;
    v_alpha = alpha;
}
\0";

// The fire: a burnt line that a rough grain pushes back and forth, eating up from the
// bottom, with a hot edge ahead of it and scorching ahead of that.
const FRAGMENT: &str = "
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
uniform sampler2D tex;
uniform float burn;
uniform vec2 size;
varying vec2 v_uv;
varying float v_alpha;

float hash(vec2 p) {
    return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453);
}

float noise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    vec2 u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), u.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), u.x), u.y);
}

void main() {
    vec4 c = texture2D(tex, v_uv) * v_alpha;
    if (burn >= 0.0) {
        vec2 q = v_uv * size / 90.0;
        float grain = noise(q) * 0.55 + noise(q * 2.3) * 0.3 + noise(q * 5.1) * 0.15;
        float f = (1.0 - v_uv.y) * 0.6 + grain * 0.4;
        float d = f - (burn * 1.2 - 0.1);
        float left = smoothstep(0.0, 0.012, d);
        float hot = 1.0 - smoothstep(0.0, 0.05, d);
        float scorch = 1.0 - smoothstep(0.0, 0.14, d);
        vec3 fire = mix(vec3(1.0, 0.28, 0.02), vec3(1.0, 0.85, 0.35), hot * hot);
        // Only what is there burns: the window, a little of its shadow, nothing past it.
        float there = min(c.a * 2.5, 1.0);
        vec3 rgb = c.rgb * (1.0 - 0.55 * scorch) * there;
        rgb = mix(rgb, fire * there, hot * there);
        c = vec4(rgb, max(c.a, hot * there)) * left;
    }
    gl_FragColor = c;
}
\0";

unsafe fn compile(gl: &ffi::Gles2) -> Option<Program> {
    unsafe {
        let shader = |kind, src: &str| {
            let s = gl.CreateShader(kind);
            gl.ShaderSource(s, 1, &(src.as_ptr() as *const ffi::types::GLchar), std::ptr::null());
            gl.CompileShader(s);
            let mut ok = 0;
            gl.GetShaderiv(s, ffi::COMPILE_STATUS, &mut ok);
            (ok != 0).then_some(s)
        };
        let (Some(vs), Some(fs)) = (shader(ffi::VERTEX_SHADER, VERTEX), shader(ffi::FRAGMENT_SHADER, FRAGMENT)) else {
            tracing::warn!("the mesh shader didn't compile: windows that bend or break up are drawn flat");
            return None;
        };
        let program = gl.CreateProgram();
        gl.AttachShader(program, vs);
        gl.AttachShader(program, fs);
        gl.LinkProgram(program);
        gl.DeleteShader(vs);
        gl.DeleteShader(fs);
        let mut ok = 0;
        gl.GetProgramiv(program, ffi::LINK_STATUS, &mut ok);
        if ok == 0 {
            tracing::warn!("the mesh shader didn't link: windows that bend or break up are drawn flat");
            return None;
        }
        let at = |n: &[u8]| gl.GetAttribLocation(program, n.as_ptr() as *const _) as u32;
        let un = |n: &[u8]| gl.GetUniformLocation(program, n.as_ptr() as *const _);
        Some(Program { context: 0, program, pos: at(b"pos\0"), uv: at(b"uv\0"), alpha: at(b"alpha\0"), proj: un(b"proj\0"), tex: un(b"tex\0"), burn: un(b"burn\0"), size: un(b"size\0") })
    }
}

impl RenderElement<GlesRenderer> for MeshElement {
    fn draw(&self, frame: &mut GlesFrame<'_, '_>, _src: Rectangle<f64, Buffer>, _dst: Rectangle<i32, Physical>, _damage: &[Rectangle<i32, Physical>], _opaque: &[Rectangle<i32, Physical>], _cache: Option<&smithay::utils::user_data::UserDataMap>) -> Result<(), GlesError> {
        if self.vertices.is_empty() {
            return Ok(());
        }
        let context = frame.egl_context().get_context_handle() as usize;
        let proj = *frame.projection();
        let tex = self.texture.tex_id();
        let v = &self.vertices;
        frame.with_context(|gl| unsafe {
            PROGRAM.with_borrow_mut(|slot| {
                if slot.as_ref().is_none_or(|p| p.context != context) {
                    *slot = compile(gl).map(|p| Program { context, ..p });
                }
                let Some(p) = slot.as_ref() else { return };
                gl.UseProgram(p.program);
                gl.ActiveTexture(ffi::TEXTURE0);
                gl.BindTexture(ffi::TEXTURE_2D, tex);
                for (k, val) in [(ffi::TEXTURE_MIN_FILTER, ffi::LINEAR), (ffi::TEXTURE_MAG_FILTER, ffi::LINEAR), (ffi::TEXTURE_WRAP_S, ffi::CLAMP_TO_EDGE), (ffi::TEXTURE_WRAP_T, ffi::CLAMP_TO_EDGE)] {
                    gl.TexParameteri(ffi::TEXTURE_2D, k, val as i32);
                }
                gl.Uniform1i(p.tex, 0);
                gl.Uniform1f(p.burn, self.burn);
                gl.Uniform2f(p.size, self.size[0], self.size[1]);
                gl.UniformMatrix3fv(p.proj, 1, ffi::FALSE, proj.as_ptr());
                gl.BindBuffer(ffi::ARRAY_BUFFER, 0);
                let stride = 5 * std::mem::size_of::<f32>() as i32;
                for (attr, n, off) in [(p.pos, 2, 0), (p.uv, 2, 2), (p.alpha, 1, 4)] {
                    gl.EnableVertexAttribArray(attr);
                    // The renderer's own drawing leaves attributes stepping once per instance.
                    if gl.VertexAttribDivisor.is_loaded() {
                        gl.VertexAttribDivisor(attr, 0);
                    }
                    gl.VertexAttribPointer(attr, n, ffi::FLOAT, ffi::FALSE, stride, v.as_ptr().add(off) as *const _);
                }
                gl.DrawArrays(ffi::TRIANGLES, 0, (v.len() / 5) as i32);
                for attr in [p.pos, p.uv, p.alpha] {
                    gl.DisableVertexAttribArray(attr);
                }
                gl.BindTexture(ffi::TEXTURE_2D, 0);
            })
        })
    }

    fn underlying_storage(&self, _renderer: &mut GlesRenderer) -> Option<UnderlyingStorage<'_>> {
        None
    }
}
