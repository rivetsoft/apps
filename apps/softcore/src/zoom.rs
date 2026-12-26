//! The magnifier: a display drawn larger around a part of it that follows the pointer, or a
//! window as it takes the focus. Only what is drawn changes: the pointer moves, clicks and
//! lands where it would unzoomed, and the cursor is drawn at its place in the larger picture.

use std::collections::HashMap;

use serde_json::{Value, json};
use smithay::backend::renderer::ContextId;
use smithay::backend::renderer::damage::OutputDamageTracker;
use smithay::backend::renderer::element::Id;
use smithay::backend::renderer::gles::GlesTexture;
use smithay::output::Output;
use smithay::utils::{Logical, Physical, Point, Rectangle, Size};

use crate::config::ZoomChange;
use crate::layout::WinId;
use crate::state::State;

/// Below this, the display is drawn as it is.
const ON: f64 = 1.001;
/// How near the edge of the view the pointer may come before it pushes the view, as a part
/// of the view.
const MARGIN: f64 = 0.1;
/// With animations, a change of level comes most of the way in about this many seconds.
const EASE: f64 = 0.05;

/// What the view follows now.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Follow {
    #[default]
    Pointer,
    /// A window that took the focus, until the pointer moves.
    Window(WinId),
}

pub struct Zoom {
    /// The level asked for: 1 is off.
    pub target: f64,
    /// The level drawn now, on its way to `target`.
    pub level: f64,
    /// The level turning it on again goes back to.
    last: f64,
    pub follow: Follow,
    /// The window that had the focus last, to see when another takes it.
    focused: Option<WinId>,
    /// Each display's view: its top-left corner in the display's coordinates, and the level
    /// it was drawn at.
    views: HashMap<String, (Point<f64, Logical>, f64)>,
    /// Each display's frame drawn at its usual size, kept to be drawn into again, by the
    /// display's name and whether the cursor and the panels are in it: a capture can ask for
    /// the frame without them, and with a picture of its own it never makes the display's
    /// look changed.
    pub pictures: HashMap<(String, bool, bool), Picture>,
}

/// A display's frame drawn at its usual size. Only what changed is drawn into it again, and
/// it takes a new name only then, so a display whose magnified picture didn't change isn't
/// drawn again.
pub struct Picture {
    pub context: ContextId<GlesTexture>,
    pub texture: GlesTexture,
    pub size: Size<i32, Physical>,
    pub scale: f64,
    pub tracker: OutputDamageTracker,
    pub id: Id,
}

impl Default for Zoom {
    fn default() -> Zoom {
        Zoom { target: 1.0, level: 1.0, last: 2.0, follow: Follow::Pointer, focused: None, views: HashMap::new(), pictures: HashMap::new() }
    }
}

impl Zoom {
    pub fn on(&self) -> bool {
        self.level > ON || self.target > ON
    }

    /// A display has gone: its view and its picture go with it.
    pub fn forget(&mut self, output: &str) {
        self.views.remove(output);
        self.pictures.retain(|(n, _, _), _| n != output);
    }

    /// The level after a change: `(target, last)`, where `last` is what turning it on goes back to.
    pub fn changed(target: f64, last: f64, change: ZoomChange, step: f64, max: f64) -> (f64, f64) {
        let on = target > ON;
        let to = match change {
            ZoomChange::In => target + step,
            ZoomChange::Out => target - step,
            ZoomChange::Off => 1.0,
            ZoomChange::Toggle if on => 1.0,
            ZoomChange::Toggle => last,
            ZoomChange::To(n) => n,
        };
        let to = to.clamp(1.0, max.max(1.0));
        (to, if on { target } else { last })
    }

    /// Move the level drawn towards the one asked for; true while it is still on its way.
    pub fn advance(&mut self, dt: f64, moves: bool) -> bool {
        self.level = eased(self.level, self.target, dt, moves);
        self.level != self.target
    }
}

/// `now` moved towards `target`, `dt` seconds on: at once without motion.
pub fn eased(now: f64, target: f64, dt: f64, moves: bool) -> f64 {
    if !moves || (target - now).abs() < 0.002 {
        return target;
    }
    now + (target - now) * (1.0 - (-dt / EASE).exp())
}

/// How much of the display shows at a level.
pub fn view_size(size: Size<f64, Logical>, level: f64) -> Size<f64, Logical> {
    (size.w / level, size.h / level).into()
}

/// The corner kept so the view stays on the display.
pub fn clamp(origin: Point<f64, Logical>, size: Size<f64, Logical>, level: f64) -> Point<f64, Logical> {
    let view = view_size(size, level);
    (origin.x.clamp(0.0, (size.w - view.w).max(0.0)), origin.y.clamp(0.0, (size.h - view.h).max(0.0))).into()
}

/// The corner after the level changes from `from` to `to`, keeping `p` where it is on screen.
pub fn rezoom(origin: Point<f64, Logical>, from: f64, to: f64, p: Point<f64, Logical>) -> Point<f64, Logical> {
    let k = from / to;
    (p.x - (p.x - origin.x) * k, p.y - (p.y - origin.y) * k).into()
}

/// The corner moved as little as it takes to keep `p` a margin inside the view, then kept on
/// the display (where the margin may give way at the display's edges).
pub fn push(origin: Point<f64, Logical>, size: Size<f64, Logical>, level: f64, p: Point<f64, Logical>) -> Point<f64, Logical> {
    let view = view_size(size, level);
    let along = |o: f64, len: f64, p: f64| {
        let m = len * MARGIN;
        if p < o + m {
            p - m
        } else if p > o + len - m {
            p - len + m
        } else {
            o
        }
    };
    clamp((along(origin.x, view.w, p.x), along(origin.y, view.h, p.y)).into(), size, level)
}

/// The corner with the view centered on a rectangle, kept on the display.
pub fn center_on(rect: Rectangle<f64, Logical>, size: Size<f64, Logical>, level: f64) -> Point<f64, Logical> {
    let view = view_size(size, level);
    let c = rect.loc + Point::from((rect.size.w / 2.0, rect.size.h / 2.0));
    clamp((c.x - view.w / 2.0, c.y - view.h / 2.0).into(), size, level)
}

/// The view on a display this frame, in its coordinates; None when it isn't magnified.
pub fn view(state: &mut State, output: &Output) -> Option<Rectangle<f64, Logical>> {
    let name = output.name();
    let level = state.zoom.level;
    if level <= ON {
        state.zoom.views.remove(&name);
        state.zoom.pictures.retain(|(n, _, _), _| *n != name);
        return None;
    }
    let geo = State::output_geometry(output);
    let size = geo.size.to_f64();
    let (origin, was) = state.zoom.views.get(&name).copied().unwrap_or(((0.0, 0.0).into(), 1.0));
    let pointer = state.pointer_pos - geo.loc.to_f64();
    let window = match state.zoom.follow {
        Follow::Window(id) => state.tiles(output).iter().find(|t| t.id == id && !t.hidden).map(|t| Rectangle::<f64, Logical>::new((t.rect.x as f64, t.rect.y as f64).into(), (t.rect.w as f64, t.rect.h as f64).into())),
        Follow::Pointer => None,
    };
    let origin = match window {
        Some(r) => center_on(r, size, level),
        None if state.config.zoom_follows_pointer && geo.to_f64().contains(state.pointer_pos) => push(rezoom(origin, was, level, pointer), size, level, pointer),
        // Nothing to follow here: the middle of the view stays where it is.
        None => {
            let half = view_size(size, was);
            clamp(rezoom(origin, was, level, origin + Point::from((half.w / 2.0, half.h / 2.0))), size, level)
        }
    };
    state.zoom.views.insert(name, (origin, level));
    Some(Rectangle::new(origin, view_size(size, level)))
}

/// A key or `softcore msg zoom` changed the level.
pub fn change(state: &mut State, change: ZoomChange) {
    let moves = state.moves();
    let z = &mut state.zoom;
    (z.target, z.last) = Zoom::changed(z.target, z.last, change, state.config.zoom_step, state.config.zoom_max);
    z.level = eased(z.level, z.target, 0.0, moves);
    state.queue_redraw();
}

/// The pointer moved: the view follows it again.
pub fn pointer_moved(state: &mut State) {
    if state.config.zoom_follows_pointer {
        state.zoom.follow = Follow::Pointer;
    }
}

/// The focus may have moved to another window: the view goes to it, unless the pointer is
/// on it already (it was clicked), so a click never moves the view.
pub fn focus_moved(state: &mut State) {
    let id = state.layout.active_window();
    if id == std::mem::replace(&mut state.zoom.focused, id) || !state.config.zoom_follows_focus {
        return;
    }
    let Some(id) = id else { return };
    let under = state.window_under(state.pointer_pos);
    if under != Some(id) {
        state.zoom.follow = Follow::Window(id);
        if state.zoom.on() {
            state.queue_redraw();
        }
    }
}

/// What `softcore msg zoom` says.
pub fn status(state: &State) -> Value {
    let views: serde_json::Map<String, Value> = state.zoom.views.iter().map(|(n, (o, l))| (n.clone(), json!({"x": o.x, "y": o.y, "level": l}))).collect();
    json!({
        "level": state.zoom.target,
        "follows": match state.zoom.follow { Follow::Pointer => json!("pointer"), Follow::Window(id) => json!({"window": id}) },
        "views": views,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn size() -> Size<f64, Logical> {
        (1000.0, 800.0).into()
    }

    fn pt(x: f64, y: f64) -> Point<f64, Logical> {
        (x, y).into()
    }

    #[test]
    fn the_pointer_pushes_the_view_only_near_its_edge() {
        // At 2x the view is 500x400, from (100, 100).
        let o = pt(100.0, 100.0);
        assert_eq!(push(o, size(), 2.0, pt(350.0, 300.0)), o, "well inside: still");
        // The margin is a tenth of the view: 50 across, 40 down.
        assert_eq!(push(o, size(), 2.0, pt(580.0, 300.0)), pt(130.0, 100.0), "near the right: pushed right");
        assert_eq!(push(o, size(), 2.0, pt(120.0, 130.0)), pt(70.0, 90.0), "near the top left: pushed back");
    }

    #[test]
    fn the_view_stays_on_the_display() {
        assert_eq!(push(pt(100.0, 100.0), size(), 2.0, pt(999.0, 799.0)), pt(500.0, 400.0));
        assert_eq!(push(pt(100.0, 100.0), size(), 2.0, pt(0.0, 0.0)), pt(0.0, 0.0));
        assert_eq!(clamp(pt(-5.0, 900.0), size(), 4.0), pt(0.0, 600.0));
        // Unzoomed there is nowhere to move.
        assert_eq!(clamp(pt(30.0, 30.0), size(), 1.0), pt(0.0, 0.0));
    }

    #[test]
    fn zooming_keeps_the_pointer_where_it_is_on_screen() {
        let p = pt(800.0, 200.0);
        let o = rezoom(pt(0.0, 0.0), 1.0, 2.0, p);
        assert_eq!(o, pt(400.0, 100.0));
        // On screen it was at (800, 200), and is still: (p - o) * level.
        assert_eq!(((p.x - o.x) * 2.0, (p.y - o.y) * 2.0), (800.0, 200.0));
        assert_eq!(rezoom(o, 2.0, 1.0, p), pt(0.0, 0.0), "and back out");
    }

    #[test]
    fn focus_jumps_to_the_window() {
        let w = Rectangle::new(pt(600.0, 500.0), (200.0, 100.0).into());
        assert_eq!(center_on(w, size(), 2.0), pt(450.0, 350.0));
        // A window by the corner: as near as the display allows.
        let corner = Rectangle::new(pt(900.0, 700.0), (100.0, 100.0).into());
        assert_eq!(center_on(corner, size(), 2.0), pt(500.0, 400.0));
    }

    #[test]
    fn levels_step_toggle_and_stay_in_range() {
        let ch = |t, l, c| Zoom::changed(t, l, c, 0.5, 4.0);
        assert_eq!(ch(1.0, 2.0, ZoomChange::In), (1.5, 2.0));
        assert_eq!(ch(4.0, 2.0, ZoomChange::In), (4.0, 4.0), "no higher than the most");
        assert_eq!(ch(1.5, 2.0, ZoomChange::Out), (1.0, 1.5));
        assert_eq!(ch(1.0, 2.0, ZoomChange::Out), (1.0, 2.0), "no lower than off");
        // Toggling off remembers the level; toggling on goes back to it.
        assert_eq!(ch(3.0, 2.0, ZoomChange::Toggle), (1.0, 3.0));
        assert_eq!(ch(1.0, 3.0, ZoomChange::Toggle), (3.0, 3.0));
        assert_eq!(ch(3.0, 2.0, ZoomChange::Off), (1.0, 3.0));
        assert_eq!(ch(1.0, 2.0, ZoomChange::To(9.0)), (4.0, 2.0));
    }

    #[test]
    fn without_motion_a_change_jumps() {
        assert_eq!(eased(1.0, 2.0, 0.016, false), 2.0);
        let step = eased(1.0, 2.0, 0.016, true);
        assert!(step > 1.0 && step < 2.0, "{step}");
        // Quick: there in half a second.
        let mut l = 1.0;
        for _ in 0..30 {
            l = eased(l, 2.0, 0.016, true);
        }
        assert_eq!(l, 2.0);
    }
}
