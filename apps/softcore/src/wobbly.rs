//! A floating window being dragged bends behind the pointer and settles like jelly
//! (`wobbly`). Off until the settings ask, and only while things move (`State::moves`).
//!
//! The window, with its border and title bar, is drawn into a picture of its own, and that
//! picture is drawn on a mesh whose points are moved by sixteen control points (a cubic
//! Bezier patch). Each control point is a little spring: the window carries the one by the
//! pointer at once, the far ones lag behind as it moves, and all of them swing back to their
//! places when it stops.

use std::cell::RefCell;

use smithay::backend::renderer::Texture;
use smithay::backend::renderer::element::{Element, Id, Kind, RenderElement, UnderlyingStorage};
use smithay::backend::renderer::gles::{GlesError, GlesFrame, GlesRenderer, GlesTexture, ffi};
use smithay::backend::renderer::utils::{CommitCounter, DamageSet, OpaqueRegions};
use smithay::utils::{Buffer, Physical, Point, Rectangle, Scale, Size};

use crate::config::Wobbly;
use crate::layout::{Rect, WinId};
use crate::state::State;

/// Control points each way.
const N: usize = 4;
/// Mesh cells each way the picture is drawn on.
const CELLS: usize = 16;

/// The springs of one window.
pub struct Jelly {
    pub id: WinId,
    /// Where on the window it is held, 0 to 1 each way.
    grab: (f64, f64),
    /// Each control point's offset from its place, and its speed, in logical pixels.
    x: [[f64; 2]; N * N],
    v: [[f64; 2]; N * N],
    /// Where the window was last step, and its size.
    last: Option<Rect>,
    /// Still held by the pointer.
    pub held: bool,
    pub commit: CommitCounter,
    pub element_id: Id,
    /// What it's drawn from, kept to draw the next frame into.
    pub picture: Option<GlesTexture>,
}

impl Jelly {
    pub fn new(id: WinId, grab: (f64, f64)) -> Jelly {
        Jelly { id, grab: (grab.0.clamp(0.0, 1.0), grab.1.clamp(0.0, 1.0)), x: [[0.0; 2]; N * N], v: [[0.0; 2]; N * N], last: None, held: true, commit: CommitCounter::default(), element_id: Id::new(), picture: None }
    }

    /// How stiff the springs are, how much they're held back, and how far a point may lag,
    /// as a part of the window's smaller side.
    fn springs(how: Wobbly) -> (f64, f64, f64) {
        match how {
            Wobbly::Bouncy => (170.0, 0.26, 0.16),
            _ => (260.0, 0.5, 0.07),
        }
    }

    /// The window moved to `rect`, and `dt` seconds passed. True while it still moves.
    fn step(&mut self, rect: Rect, dt: f64, how: Wobbly) -> bool {
        let (w, h) = (rect.w.max(1) as f64, rect.h.max(1) as f64);
        let (k, zeta, reach) = Self::springs(how);
        if let Some(l) = self.last {
            let (dx, dy) = ((rect.x - l.x) as f64, (rect.y - l.y) as f64);
            let big = w.max(h);
            for (i, x) in self.x.iter_mut().enumerate() {
                let (u, v) = ((i % N) as f64 / (N - 1) as f64, (i / N) as f64 / (N - 1) as f64);
                let d = ((u - self.grab.0) * w).hypot((v - self.grab.1) * h) / big;
                let held = (-d * d / (2.0 * 0.3 * 0.3)).exp();
                x[0] -= dx * (1.0 - held);
                x[1] -= dy * (1.0 - held);
            }
        }
        self.last = Some(rect);
        let most = reach * w.min(h);
        let c = 2.0 * zeta * k.sqrt();
        let steps = (dt / (1.0 / 240.0)).ceil().max(1.0) as usize;
        let h_dt = dt / steps as f64;
        for _ in 0..steps {
            for (x, v) in self.x.iter_mut().zip(self.v.iter_mut()) {
                for a in 0..2 {
                    v[a] += (-k * x[a] - c * v[a]) * h_dt;
                    x[a] += v[a] * h_dt;
                }
            }
        }
        for x in &mut self.x {
            let len = x[0].hypot(x[1]);
            if len > most {
                x[0] *= most / len;
                x[1] *= most / len;
            }
        }
        self.held || self.x.iter().zip(&self.v).any(|(x, v)| x[0].abs().max(x[1].abs()) > 0.25 || v[0].abs().max(v[1].abs()) > 4.0)
    }

    /// How far the point at `(u, v)` of the window is moved, in logical pixels.
    fn offset(&self, u: f64, v: f64) -> (f64, f64) {
        let b = |t: f64| [(1.0 - t).powi(3), 3.0 * t * (1.0 - t).powi(2), 3.0 * t * t * (1.0 - t), t.powi(3)];
        let (bu, bv) = (b(u), b(v));
        let mut out = (0.0, 0.0);
        for j in 0..N {
            for i in 0..N {
                let f = bu[i] * bv[j];
                out.0 += f * self.x[j * N + i][0];
                out.1 += f * self.x[j * N + i][1];
            }
        }
        out
    }
}

/// The setting, or off while things don't move.
pub fn wanted(state: &State) -> Wobbly {
    if state.moves() && !state.software && state.shaders.is_some() { state.config.wobbly } else { Wobbly::Off }
}

/// A floating window is picked up at `grab` (0 to 1 each way across it).
pub fn pick_up(state: &mut State, id: WinId, grab: (f64, f64)) {
    if wanted(state) != Wobbly::Off {
        state.jelly = Some(Jelly::new(id, grab));
    }
}

/// Let go of: it settles from where it is.
pub fn let_go(state: &mut State) {
    if let Some(j) = &mut state.jelly {
        j.held = false;
    }
}

/// Move the springs on by `dt` seconds; true while they need the next frame.
pub fn advance(state: &mut State, dt: f64) -> bool {
    let Some(mut j) = state.jelly.take() else { return false };
    let how = wanted(state);
    let rect = state.layout.output_of(j.id).and_then(|n| state.output_named(n)).and_then(|o| state.tiles(o).into_iter().find(|t| t.id == j.id && t.floating && !t.fullscreen && !t.hidden)).map(|t| t.rect);
    let (Some(rect), false) = (rect, how == Wobbly::Off) else { return false };
    if j.step(rect, dt, how) {
        j.commit.increment();
        state.jelly = Some(j);
        return true;
    }
    false
}

/// A window drawn bent: its picture on a mesh.
#[derive(Debug, Clone)]
pub struct JellyElement {
    id: Id,
    commit: CommitCounter,
    texture: GlesTexture,
    /// Each mesh point, on the display in physical pixels, and the box round all of them.
    points: Vec<[f32; 2]>,
    bounds: Rectangle<i32, Physical>,
    alpha: f32,
}

impl JellyElement {
    /// `picture` of the window with its border and bar, at `at` (logical) on the display.
    pub fn new(j: &Jelly, texture: GlesTexture, at: Rect, scale: Scale<f64>, alpha: f32) -> JellyElement {
        let mut points = Vec::with_capacity((CELLS + 1) * (CELLS + 1));
        let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
        for r in 0..=CELLS {
            for c in 0..=CELLS {
                let (u, v) = (c as f64 / CELLS as f64, r as f64 / CELLS as f64);
                let (ox, oy) = j.offset(u, v);
                let p = [((at.x as f64 + u * at.w as f64 + ox) * scale.x) as f32, ((at.y as f64 + v * at.h as f64 + oy) * scale.y) as f32];
                for a in 0..2 {
                    lo[a] = lo[a].min(p[a]);
                    hi[a] = hi[a].max(p[a]);
                }
                points.push(p);
            }
        }
        let bounds = Rectangle::new(Point::from((lo[0].floor() as i32, lo[1].floor() as i32)), Size::from(((hi[0] - lo[0].floor()).ceil() as i32 + 1, (hi[1] - lo[1].floor()).ceil() as i32 + 1)));
        JellyElement { id: j.element_id.clone(), commit: j.commit, texture, points, bounds, alpha }
    }
}

impl Element for JellyElement {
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
        // It bends every frame it's drawn: all of it.
        DamageSet::from_slice(&[Rectangle::from_size(self.geometry(scale).size)])
    }

    fn opaque_regions(&self, _scale: Scale<f64>) -> OpaqueRegions<i32, Physical> {
        OpaqueRegions::default()
    }

    fn alpha(&self) -> f32 {
        self.alpha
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
    proj: i32,
    tex: i32,
    alpha: i32,
}

thread_local! {
    static PROGRAM: RefCell<Option<Program>> = const { RefCell::new(None) };
}

const VERTEX: &str = "
attribute vec2 pos;
attribute vec2 uv;
uniform mat3 proj;
varying vec2 v_uv;
void main() {
    vec3 p = proj * vec3(pos, 1.0);
    gl_Position = vec4(p.xy, 0.0, 1.0);
    v_uv = uv;
}
\0";

const FRAGMENT: &str = "
precision mediump float;
uniform sampler2D tex;
uniform float alpha;
varying vec2 v_uv;
void main() {
    gl_FragColor = texture2D(tex, v_uv) * alpha;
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
        let (vs, fs) = (shader(ffi::VERTEX_SHADER, VERTEX)?, shader(ffi::FRAGMENT_SHADER, FRAGMENT)?);
        let program = gl.CreateProgram();
        gl.AttachShader(program, vs);
        gl.AttachShader(program, fs);
        gl.LinkProgram(program);
        gl.DeleteShader(vs);
        gl.DeleteShader(fs);
        let mut ok = 0;
        gl.GetProgramiv(program, ffi::LINK_STATUS, &mut ok);
        if ok == 0 {
            tracing::warn!("the wobbly windows' shader didn't link: they're drawn flat");
            return None;
        }
        let at = |n: &[u8]| gl.GetAttribLocation(program, n.as_ptr() as *const _) as u32;
        let un = |n: &[u8]| gl.GetUniformLocation(program, n.as_ptr() as *const _);
        Some(Program { context: 0, program, pos: at(b"pos\0"), uv: at(b"uv\0"), proj: un(b"proj\0"), tex: un(b"tex\0"), alpha: un(b"alpha\0") })
    }
}

impl RenderElement<GlesRenderer> for JellyElement {
    fn draw(&self, frame: &mut GlesFrame<'_, '_>, _src: Rectangle<f64, Buffer>, _dst: Rectangle<i32, Physical>, _damage: &[Rectangle<i32, Physical>], _opaque: &[Rectangle<i32, Physical>], _cache: Option<&smithay::utils::user_data::UserDataMap>) -> Result<(), GlesError> {
        let context = frame.egl_context().get_context_handle() as usize;
        let proj = *frame.projection();
        let (tex, alpha) = (self.texture.tex_id(), self.alpha);
        // Each cell is two triangles; the picture's corners go to the mesh's corners.
        let mut pos = Vec::with_capacity(CELLS * CELLS * 12);
        let mut uv = Vec::with_capacity(CELLS * CELLS * 12);
        let at = |r: usize, c: usize| self.points[r * (CELLS + 1) + c];
        // A picture drawn by the renderer may be stored bottom row first.
        let down = |v: f32| if self.texture.is_y_inverted() { 1.0 - v } else { v };
        for r in 0..CELLS {
            for c in 0..CELLS {
                for (dr, dc) in [(0, 0), (0, 1), (1, 1), (0, 0), (1, 1), (1, 0)] {
                    pos.extend_from_slice(&at(r + dr, c + dc));
                    uv.extend_from_slice(&[(c + dc) as f32 / CELLS as f32, down((r + dr) as f32 / CELLS as f32)]);
                }
            }
        }
        frame.with_context(|gl| unsafe {
            PROGRAM.with_borrow_mut(|slot| {
                if slot.as_ref().is_none_or(|p| p.context != context) {
                    *slot = compile(gl).map(|p| Program { context, ..p });
                }
                let Some(p) = slot.as_ref() else { return };
                gl.UseProgram(p.program);
                gl.ActiveTexture(ffi::TEXTURE0);
                gl.BindTexture(ffi::TEXTURE_2D, tex);
                gl.TexParameteri(ffi::TEXTURE_2D, ffi::TEXTURE_MIN_FILTER, ffi::LINEAR as i32);
                gl.TexParameteri(ffi::TEXTURE_2D, ffi::TEXTURE_MAG_FILTER, ffi::LINEAR as i32);
                gl.TexParameteri(ffi::TEXTURE_2D, ffi::TEXTURE_WRAP_S, ffi::CLAMP_TO_EDGE as i32);
                gl.TexParameteri(ffi::TEXTURE_2D, ffi::TEXTURE_WRAP_T, ffi::CLAMP_TO_EDGE as i32);
                gl.Uniform1i(p.tex, 0);
                gl.Uniform1f(p.alpha, alpha);
                gl.UniformMatrix3fv(p.proj, 1, ffi::FALSE, proj.as_ptr());
                gl.BindBuffer(ffi::ARRAY_BUFFER, 0);
                gl.EnableVertexAttribArray(p.pos);
                gl.EnableVertexAttribArray(p.uv);
                // The renderer's own drawing leaves attributes stepping once per instance.
                if gl.VertexAttribDivisor.is_loaded() {
                    gl.VertexAttribDivisor(p.pos, 0);
                    gl.VertexAttribDivisor(p.uv, 0);
                }
                gl.VertexAttribPointer(p.pos, 2, ffi::FLOAT, ffi::FALSE, 0, pos.as_ptr() as *const _);
                gl.VertexAttribPointer(p.uv, 2, ffi::FLOAT, ffi::FALSE, 0, uv.as_ptr() as *const _);
                gl.DrawArrays(ffi::TRIANGLES, 0, (pos.len() / 2) as i32);
                gl.DisableVertexAttribArray(p.pos);
                gl.DisableVertexAttribArray(p.uv);
                gl.BindTexture(ffi::TEXTURE_2D, 0);
            })
        })
    }

    fn underlying_storage(&self, _renderer: &mut GlesRenderer) -> Option<UnderlyingStorage<'_>> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dragged_window_bends_and_settles_back() {
        let mut j = Jelly::new(1, (0.5, 0.0));
        let r = |x: i32| Rect::new(x, 100, 600, 400);
        j.step(r(0), 1.0 / 60.0, Wobbly::Subtle);
        for i in 1..=20 {
            j.step(r(i * 15), 1.0 / 60.0, Wobbly::Subtle);
        }
        let (held, far) = (j.offset(0.5, 0.0), j.offset(0.5, 1.0));
        assert!(far.0 < -5.0, "the far edge lags behind: {far:?}");
        assert!(held.0.abs() < far.0.abs(), "the part held follows the pointer");
        assert!(far.0.abs() <= 0.07 * 400.0 + 0.01, "and never lags far");
        j.held = false;
        let mut frames = 0;
        while j.step(r(300), 1.0 / 60.0, Wobbly::Subtle) {
            frames += 1;
            assert!(frames < 240, "it settles within four seconds");
        }
        let rest = j.offset(0.5, 1.0);
        assert!(rest.0.abs() < 0.5 && rest.1.abs() < 0.5);
    }

    #[test]
    fn bouncy_lags_further_than_subtle() {
        let lag = |how| {
            let mut j = Jelly::new(1, (0.0, 0.0));
            for i in 0..=10 {
                j.step(Rect::new(i * 30, 0, 500, 500), 1.0 / 60.0, how);
            }
            j.offset(1.0, 1.0).0.abs()
        };
        assert!(lag(Wobbly::Bouncy) > lag(Wobbly::Subtle));
    }
}
