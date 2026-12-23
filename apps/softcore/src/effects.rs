//! How windows open, close and are minimized, past the usual quick fade: fade, vaporize,
//! melt and burn (`open_effect`, `close_effect`, `minimize_effect`, and a rule's words).
//!
//! Each is a picture of the window, with its border, bar and shadow, drawn on a mesh
//! (`mesh.rs`) as a function of how far gone it is: 0 is the whole window, 1 is nothing. A
//! window closing plays it forwards from the last frame its client drew (kept before the
//! client let it go, `render::remember`); one opening, or coming back from the scratchpad,
//! plays it backwards on its live picture. Off while things don't move, in software, and for
//! a window with the whole display, where the usual fade (or nothing) stays.

use smithay::backend::renderer::element::Id;
use smithay::backend::renderer::gles::GlesTexture;
use smithay::backend::renderer::utils::CommitCounter;
use smithay::utils::Scale;

use crate::config::{WindowEffect, WindowRule};
use crate::layout::Rect;
use crate::mesh::{MeshElement, Vertex};
use crate::state::State;

/// When an effect plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moment {
    Open,
    Close,
    Minimize,
}

/// How long each takes, in seconds at the usual speed.
pub fn duration(e: WindowEffect) -> f64 {
    match e {
        WindowEffect::Default => 0.0,
        WindowEffect::Fade => 0.3,
        WindowEffect::Vaporize => 0.5,
        WindowEffect::Melt => 0.45,
        WindowEffect::Burn => 0.5,
    }
}

/// The effect a window gets at `moment`: its rule's, else the setting; the usual one while
/// things don't move or nothing can draw a mesh.
pub fn chosen(state: &State, rule: &WindowRule, moment: Moment) -> WindowEffect {
    if !state.moves() || state.software || state.shaders.is_none() {
        return WindowEffect::Default;
    }
    let c = &state.config;
    match moment {
        Moment::Open => rule.open_effect.unwrap_or(c.open_effect),
        Moment::Close => rule.close_effect.unwrap_or(c.close_effect),
        Moment::Minimize => rule.minimize_effect.unwrap_or(c.minimize_effect),
    }
}

/// Whether a window drawn like this plays its effect: not with the whole display (a game) or
/// zoomed, where the usual fade stays.
pub fn plays(fullscreen: bool, zoom: f64) -> bool {
    !fullscreen && zoom == 1.0
}

/// How far an appearing window gets in `dt` seconds: at its effect's pace while it plays
/// one, else at the usual fade's.
pub fn open_step(effect: Option<WindowEffect>, animations: bool, dt: f64, speed: f64) -> f64 {
    if !animations {
        return 1.0;
    }
    let d = match effect {
        Some(e) if e != WindowEffect::Default => duration(e),
        _ => crate::render::OPEN,
    };
    dt * speed / d
}

/// A playing effect's own: its id and frame count for the damage tracker, a seed so no two
/// windows break up the same, and the picture it draws from.
pub struct Playing {
    pub effect: WindowEffect,
    pub id: Id,
    pub commit: CommitCounter,
    pub seed: u32,
    pub picture: Option<GlesTexture>,
}

impl Playing {
    pub fn new(effect: WindowEffect, seed: u32) -> Playing {
        Playing { effect, id: Id::new(), commit: CommitCounter::default(), seed, picture: None }
    }
}

fn hash(n: u32) -> f32 {
    let mut x = n.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297A_2D39);
    x ^= x >> 15;
    (x & 0xFF_FFFF) as f32 / 0xFF_FFFF as f32
}

fn smooth(p: f32) -> f32 {
    let p = p.clamp(0.0, 1.0);
    p * p * (3.0 - 2.0 * p)
}

/// The window's picture, `at` on the display (logical), drawn `gone` of the way (0 to 1)
/// through `fx`.
pub fn mesh(fx: &mut Playing, gone: f32, texture: GlesTexture, at: Rect, scale: Scale<f64>) -> MeshElement {
    fx.commit.increment();
    let (sx, sy) = (scale.x as f32, scale.y as f32);
    let (x0, y0, w, h) = (at.x as f32 * sx, at.y as f32 * sy, at.w as f32 * sx, at.h as f32 * sy);
    let gone = gone.clamp(0.0, 1.0);
    let mut burn = None;
    let triangles: Vec<Vertex> = match fx.effect {
        WindowEffect::Default | WindowEffect::Fade => {
            let p = smooth(gone);
            let by = 1.0 - 0.1 * p;
            let (cx, cy) = (x0 + w / 2.0, y0 + h / 2.0 + 10.0 * sy * p);
            MeshElement::grid(1, 1, |u, v| ([cx + (u - 0.5) * w * by, cy + (v - 0.5) * h * by], 1.0 - p))
        }
        WindowEffect::Burn => {
            burn = Some(gone);
            MeshElement::grid(1, 1, |u, v| ([x0 + u * w, y0 + v * h], 1.0))
        }
        WindowEffect::Melt => {
            // Each column sags at its own pace, so it drips; the lower part stretches most.
            let seed = fx.seed;
            let p = gone.powf(1.6);
            MeshElement::grid(40, 20, |u, v| {
                let c = u * 7.0 + seed as f32 % 13.0;
                let pace = 0.35 + 0.65 * (0.5 + 0.25 * (c * 1.7).sin() + 0.25 * (c * 3.1 + 1.3).sin());
                let drop = p * h * 1.1 * pace * (0.25 + 0.75 * v);
                let squeeze = 1.0 - 0.06 * p * v;
                let alpha = 1.0 - smooth((gone - 0.55) / 0.45) * (0.4 + 0.6 * v);
                ([x0 + w / 2.0 + (u - 0.5) * w * squeeze, y0 + v * h + drop], alpha.clamp(0.0, 1.0))
            })
        }
        WindowEffect::Vaporize => {
            // Specks, each leaving a little after the one to its left, drifting up and away
            // as they shrink and fade.
            let cols = 64usize;
            let rows = ((cols as f32 * h / w.max(1.0)).round() as usize).clamp(8, 80);
            let mut out = Vec::with_capacity(cols * rows * 6);
            for r in 0..rows {
                for c in 0..cols {
                    let k = fx.seed.wrapping_mul(7919).wrapping_add((r * cols + c) as u32);
                    let (a, b, d, e) = (hash(k), hash(k ^ 0x51ED), hash(k ^ 0xA11C), hash(k ^ 0x7E57));
                    let (u0, v0) = (c as f32 / cols as f32, r as f32 / rows as f32);
                    let (u1, v1) = ((c + 1) as f32 / cols as f32, (r + 1) as f32 / rows as f32);
                    let start = 0.45 * (u0 * 0.75 + a * 0.25);
                    let q = ((gone - start) / (1.0 - 0.45)).clamp(0.0, 1.0);
                    if q >= 1.0 {
                        continue;
                    }
                    let lift = q.powf(1.4);
                    let (dx, dy) = ((b - 0.3) * 120.0 * sx * lift + (q * 9.0 + d * 6.0).sin() * 6.0 * sx * q, -(60.0 + 160.0 * e) * sy * lift);
                    let size = 1.0 - 0.7 * q;
                    let (cx, cy) = (x0 + (u0 + u1) / 2.0 * w + dx, y0 + (v0 + v1) / 2.0 * h + dy);
                    let (hw, hh) = ((u1 - u0) * w / 2.0 * size, (v1 - v0) * h / 2.0 * size);
                    let alpha = (1.0 - q).powf(1.5);
                    MeshElement::quad(&mut out, [u0, v0, u1, v1], [[cx - hw, cy - hh], [cx + hw, cy - hh], [cx + hw, cy + hh], [cx - hw, cy + hh]], alpha);
                }
            }
            out
        }
    };
    MeshElement::new(fx.id.clone(), fx.commit, texture, &triangles, burn)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_that_falls_back_opens_at_the_usual_pace() {
        let usual = open_step(None, true, 0.01, 1.0);
        assert!((usual - 0.01 / crate::render::OPEN).abs() < 1e-9);
        assert!(open_step(Some(WindowEffect::Burn), true, 0.01, 1.0) < usual);
        assert!(!plays(true, 1.0));
        assert!(!plays(false, 1.5));
        assert!(plays(false, 1.0));
        let mut appear = Some(WindowEffect::Vaporize);
        if !plays(true, 1.0) {
            appear = None;
        }
        assert_eq!(open_step(appear, true, 0.01, 1.0), usual);
        assert_eq!(open_step(Some(WindowEffect::Melt), false, 0.01, 1.0), 1.0);
    }

    #[test]
    fn every_effect_but_the_usual_takes_a_moment() {
        assert_eq!(duration(WindowEffect::Default), 0.0);
        for e in [WindowEffect::Fade, WindowEffect::Vaporize, WindowEffect::Melt, WindowEffect::Burn] {
            assert!((0.3..=0.5).contains(&duration(e)), "{e:?}");
        }
    }

    #[test]
    fn the_hash_spreads_between_0_and_1() {
        let v: Vec<f32> = (0..1000).map(hash).collect();
        assert!(v.iter().all(|x| (0.0..=1.0).contains(x)));
        let mean = v.iter().sum::<f32>() / v.len() as f32;
        assert!((0.4..0.6).contains(&mean), "{mean}");
    }
}
