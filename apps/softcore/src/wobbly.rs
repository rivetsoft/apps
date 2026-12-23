//! A floating window being dragged bends behind the pointer and settles like jelly
//! (`wobbly`). Off until the settings ask, and only while things move (`State::moves`).
//!
//! The window, with its border and title bar, is drawn into a picture of its own, and that
//! picture is drawn on a mesh whose points are moved by sixteen control points (a cubic
//! Bezier patch). Each control point is a little spring: the window carries the one by the
//! pointer at once, the far ones lag behind as it moves, and all of them swing back to their
//! places when it stops.

use smithay::backend::renderer::element::Id;
use smithay::backend::renderer::gles::GlesTexture;
use smithay::backend::renderer::utils::CommitCounter;
use smithay::utils::Scale;

use crate::config::Wobbly;
use crate::layout::{Rect, WinId};
use crate::mesh::MeshElement;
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

/// The window's picture (its border, bar and shadow with it, at `at` on the display) bent
/// as the springs say.
pub fn mesh(j: &Jelly, texture: GlesTexture, at: Rect, scale: Scale<f64>) -> MeshElement {
    let triangles = MeshElement::grid(CELLS, CELLS, |u, v| {
        let (ox, oy) = j.offset(u as f64, v as f64);
        ([((at.x as f64 + u as f64 * at.w as f64 + ox) * scale.x) as f32, ((at.y as f64 + v as f64 * at.h as f64 + oy) * scale.y) as f32], 1.0)
    });
    MeshElement::new(j.element_id.clone(), j.commit, texture, &triangles, None)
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
