//! Fingers that move Softcore itself: three or four on a touchpad, three on a touchscreen.
//! What is in view follows them one to one, and when they let go it keeps their speed and
//! springs to its place.
//!
//! Along the strip the windows scroll. Up and down, three fingers move the workspaces and
//! four open and close the overview (`gesture_up_down=overview` swaps the two).
//!
//! One finger swiped in from a touchscreen's top or bottom edge is Softcore's too: the
//! overview or the launcher, as `touch_edge_top` and `touch_edge_bottom` say.
//!
//! A touchscreen's other fingers are the apps': a finger on an app that doesn't take touch
//! works as the pointer.

use smithay::backend::input::{ButtonState, InputTime, TouchSlot};
use smithay::input::touch::{DownEvent, MotionEvent, UpEvent};
use smithay::reexports::wayland_server::Resource;
use smithay::utils::{Logical, Point, SERIAL_COUNTER, Size, Transform};

use crate::state::State;
use crate::ui::{Panel, ScrollTo};

/// How far on a fling carries what is in view: where it would be after this many seconds
/// at the fingers' speed.
pub const FLING: f64 = 0.15;

/// How long the fingers' last movements count towards their speed, in microseconds.
const RECENT: u64 = 100_000;

/// Fingers that were still for this long before they let go had stopped.
const STILL: u64 = 60_000;

/// How far the fingers go before it is clear which way they are going.
const DECIDE: f64 = 8.0;

/// How far fingers go up a touchpad to open the overview all the way.
const OVERVIEW_PAD: f64 = 300.0;

/// On a touchscreen, a part of the display's height.
const OVERVIEW_SCREEN: f64 = 0.4;

/// A finger on an app without touch has to move this far before it holds the button
/// down: a finger that lands and lifts is a click, and one joined by two more is nothing.
const DRAG: f64 = 6.0;

/// How near a display's edge a finger lands to be coming in from it, and how far in it goes
/// before it has swiped.
const EDGE: f64 = 12.0;
const EDGE_SWIPE: f64 = 48.0;

/// What opens the launcher (`SOFTCORE_LAUNCHER` names something else, for a session with
/// another shell and for checks).
const LAUNCHER: &str = "rivet-shell msg launcher";

/// The left button, as Linux numbers it.
pub const BTN_LEFT: u32 = 0x110;

/// How fast the fingers were going, from their last few movements.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fling {
    /// When, and by how much.
    moves: Vec<(u64, f64, f64)>,
}

impl Fling {
    pub fn push(&mut self, at: u64, dx: f64, dy: f64) {
        self.moves.push((at, dx, dy));
        let keep = self.moves.iter().position(|m| at.saturating_sub(m.0) <= RECENT).unwrap_or(self.moves.len());
        self.moves.drain(..keep);
    }

    /// Their speed a second when they let go at `at`: nothing if they had stopped.
    pub fn speed(&self, at: u64) -> (f64, f64) {
        let (Some(first), Some(last)) = (self.moves.first(), self.moves.last()) else { return (0.0, 0.0) };
        let span = last.0.saturating_sub(first.0) as f64 / 1e6;
        if at.saturating_sub(last.0) > STILL || span <= 0.0 {
            return (0.0, 0.0);
        }
        // The first movement happened before its time: it is where the span starts.
        let (dx, dy) = self.moves[1..].iter().fold((0.0, 0.0), |(x, y), m| (x + m.1, y + m.2));
        (dx / span, dy / span)
    }
}

/// Fingers moving Softcore, from down to up.
#[derive(Clone, Debug, PartialEq)]
pub struct Swipe {
    fingers: u32,
    /// On a touchscreen, where they move in the display's own pixels.
    screen: bool,
    /// How far they have gone, in pixels on the screen.
    moved: (f64, f64),
    way: Way,
    fling: Fling,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    /// Not far enough yet to say.
    Unsure,
    /// The strip or the workspaces, as the layout has it.
    Layout,
    /// The overview opens or closes: whether it was open, and how far is all the way.
    Overview { from: bool, all: f64 },
}

/// What the fingers on the touchscreens are doing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Touches {
    /// Each finger down, and where it is.
    at: Vec<(TouchSlot, Point<f64, Logical>)>,
    mode: Mode,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Mode {
    /// The apps get them.
    #[default]
    Apps,
    /// This finger works the pointer for an app without touch: where it landed, and whether
    /// it holds the button down yet.
    Pointer { slot: TouchSlot, from: Point<f64, Logical>, held: bool },
    /// This finger landed on a display's edge (its top, or its bottom): Softcore's if it
    /// swipes in, and the app's under it, from where it landed, if it does anything else.
    Edge { slot: TouchSlot, from: Point<f64, Logical>, top: bool },
    /// This finger scrolls the keys panel: how far down the screen it is.
    Keys { slot: TouchSlot, y: f64 },
    /// Softcore's, until every finger is up.
    Softcore,
    /// Nobody's, until every finger is up.
    Done,
}

impl Touches {
    /// Who the fingers down now are going to, for `softcore msg debug touch`: the app's own
    /// touch, the pointer for an app without it, Softcore, or not yet known (an edge).
    pub fn going_to(&self) -> &'static str {
        match self.mode {
            Mode::Apps => "touch",
            Mode::Pointer { .. } => "pointer",
            Mode::Edge { .. } => "edge",
            Mode::Softcore | Mode::Keys { .. } => "softcore",
            Mode::Done => "nobody",
        }
    }

    fn place(&mut self, slot: TouchSlot, pos: Point<f64, Logical>) -> Option<Point<f64, Logical>> {
        match self.at.iter_mut().find(|(s, _)| *s == slot) {
            Some((_, p)) => Some(std::mem::replace(p, pos)),
            None => {
                self.at.push((slot, pos));
                None
            }
        }
    }

    fn lift(&mut self, slot: TouchSlot) {
        self.at.retain(|(s, _)| *s != slot);
    }
}

/// A point on a display from where it is on a touchscreen or tablet (each from 0 to 1 across
/// the panel as it is made), with the display turned and flipped as `transform` says.
pub fn on_display(transform: Transform, at: (f64, f64), size: Size<i32, Logical>) -> Point<f64, Logical> {
    let panel = transform.invert().transform_size(size).to_f64();
    transform.transform_point_in(Point::from((at.0 * panel.w, at.1 * panel.h)), &panel)
}

impl State {
    /// Whether fingers can be Softcore's now: not on the lock screen or in its own panels.
    fn gestures_free(&self) -> bool {
        !self.lock.locked && self.ui.panel == Panel::None && self.swipe.is_none()
    }

    /// Fingers down on a touchpad (`screen` false) or a touchscreen. True when they are
    /// Softcore's.
    pub fn swipe_begin(&mut self, fingers: u32, screen: bool) -> bool {
        let on = if screen { self.config.touch_gestures } else { self.config.gestures };
        if !on || !(3..=4).contains(&fingers) || !self.gestures_free() {
            return false;
        }
        self.swipe = Some(Swipe { fingers, screen, moved: (0.0, 0.0), way: Way::Unsure, fling: Fling::default() });
        true
    }

    /// The fingers moved by this much, at `time`.
    pub fn swipe_update(&mut self, dx: f64, dy: f64, time: InputTime) {
        let Some(mut sw) = self.swipe.take() else { return };
        let gain = if sw.screen { 1.0 } else { self.config.gesture_speed };
        let (dx, dy) = (dx * gain, dy * gain);
        sw.fling.push(time.micros(), dx, dy);
        sw.moved = (sw.moved.0 + dx, sw.moved.1 + dy);
        match sw.way {
            Way::Unsure if sw.moved.0.abs().max(sw.moved.1.abs()) < DECIDE => {}
            Way::Unsure => {
                let up_down = sw.moved.1.abs() > sw.moved.0.abs();
                if up_down && (sw.fingers == 3) == self.config.gesture_up_down_overview {
                    let all = if sw.screen { self.layout.mons.get(self.layout.active_mon).map_or(600.0, |m| m.size.1 as f64) * OVERVIEW_SCREEN } else { OVERVIEW_PAD };
                    sw.way = Way::Overview { from: self.overview.on, all };
                    self.overview.held = true;
                    self.hold_overview(self.overview.on, all, sw.moved.1);
                } else {
                    sw.way = Way::Layout;
                    self.layout.swipe_begin();
                    self.layout.swipe_update(sw.moved.0, sw.moved.1);
                }
            }
            Way::Layout => self.layout.swipe_update(dx, dy),
            Way::Overview { from, all } => self.hold_overview(from, all, sw.moved.1),
        }
        self.swipe = Some(sw);
        self.queue_redraw();
    }

    /// The overview as far open as the fingers have pulled it: up opens it, down closes it.
    fn hold_overview(&mut self, from: bool, all: f64, moved: f64) {
        let p = (from as u8 as f64 - moved / all).clamp(0.0, 1.0);
        (self.overview.p, self.overview.speed) = (p, 0.0);
    }

    /// The fingers let go at `time` (or the touchpad took the swipe back: `cancelled`).
    pub fn swipe_end(&mut self, time: InputTime, cancelled: bool) {
        let Some(sw) = self.swipe.take() else { return };
        let (vx, vy) = if cancelled { (0.0, 0.0) } else { sw.fling.speed(time.micros()) };
        match sw.way {
            Way::Unsure => {}
            Way::Layout => self.layout.swipe_end_with(vx, vy),
            Way::Overview { from, all } => {
                self.overview.held = false;
                let speed = -vy / all;
                let on = if cancelled { from } else { self.overview.p + speed * FLING >= 0.5 };
                self.set_overview(on);
                if self.moves() {
                    self.overview.speed = speed;
                } else {
                    (self.overview.p, self.overview.speed) = (on as u8 as f64, 0.0);
                }
            }
        }
        self.queue_redraw();
    }

    // ---- a touchscreen ----

    /// Whether the app that drew this surface takes touch.
    fn takes_touch(&self, surface: &smithay::reexports::wayland_server::protocol::wl_surface::WlSurface) -> bool {
        let (Some(touch), Some(client)) = (self.seat.get_touch(), surface.client()) else { return false };
        touch.client_touch(&client).next().is_some()
    }

    pub fn touch_down(&mut self, slot: TouchSlot, pos: Point<f64, Logical>, time: InputTime) {
        if self.seat.get_touch().is_none() {
            return;
        }
        self.touches.place(slot, pos);
        let fingers = self.touches.at.len();
        let mode = self.touches.mode;
        match mode {
            Mode::Softcore | Mode::Done => return,
            // The third finger: these are Softcore's, and the apps hear the others were taken.
            _ if fingers == 3 && self.swipe_begin(3, true) => {
                match mode {
                    Mode::Pointer { held: true, .. } => self.pointer_button(BTN_LEFT, ButtonState::Released, time),
                    Mode::Apps => self.take_back(slot, time),
                    _ => {}
                }
                self.touches.mode = Mode::Softcore;
                return;
            }
            Mode::Pointer { .. } | Mode::Edge { .. } | Mode::Keys { .. } => return,
            Mode::Apps => {}
        }
        if fingers == 1
            && let Some(top) = self.edge_at(pos)
        {
            self.touches.mode = Mode::Edge { slot, from: pos, top };
            return;
        }
        self.finger_lands(slot, pos, time, fingers);
    }

    /// Tell the apps their fingers were taken back. Smithay cancels only inside a frame that
    /// has an event in it, and a finger landing for Softcore (`but`) is no event of theirs, so
    /// one of their fingers is first said to be where it already is.
    fn take_back(&mut self, but: TouchSlot, time: InputTime) {
        let Some(touch) = self.seat.get_touch() else { return };
        if let Some((slot, pos)) = self.touches.at.iter().find(|(s, _)| *s != but).copied() {
            let under = self.surface_under(pos);
            touch.motion(self, under, &MotionEvent { slot, location: pos, time });
        }
        touch.cancel(self);
    }

    /// The edge of a display this point is on, if a finger swiped in from it does something:
    /// true for the top, false for the bottom.
    fn edge_at(&self, pos: Point<f64, Logical>) -> Option<bool> {
        use softcore_settings::EdgeSwipe::Nothing;
        if !self.config.touch_gestures || !self.gestures_free() {
            return None;
        }
        let g = State::output_geometry(self.output_at(pos)?);
        let (top, bottom) = (pos.y - g.loc.y as f64, (g.loc.y + g.size.h) as f64 - pos.y);
        if top < EDGE && self.config.touch_edge_top != Nothing {
            Some(true)
        } else if bottom <= EDGE && self.config.touch_edge_bottom != Nothing {
            Some(false)
        } else {
            None
        }
    }

    /// A finger swiped in from the top edge (`top`) or the bottom.
    fn edge_swiped(&mut self, top: bool) {
        use softcore_settings::EdgeSwipe;
        match if top { self.config.touch_edge_top } else { self.config.touch_edge_bottom } {
            EdgeSwipe::Nothing => {}
            EdgeSwipe::Overview => self.set_overview(!self.overview.on),
            EdgeSwipe::Launcher => self.spawn(&std::env::var("SOFTCORE_LAUNCHER").unwrap_or_else(|_| LAUNCHER.into())),
        }
        self.queue_redraw();
    }

    /// A finger that is the apps' lands: on an app that takes touch as a touch, and on one
    /// that doesn't as the pointer.
    fn finger_lands(&mut self, slot: TouchSlot, pos: Point<f64, Logical>, time: InputTime, fingers: usize) {
        let Some(touch) = self.seat.get_touch() else { return };
        if fingers == 1 && !self.lock.locked {
            // A finger put down gives the keyboard to what it lands on, as a click does.
            self.touched(pos);
        }
        if fingers == 1 && self.ui.scrolls() && !self.lock.locked {
            self.touches.mode = Mode::Keys { slot, y: pos.y };
            return;
        }
        let under = self.surface_under(pos);
        if fingers == 1 && self.config.touch_clicks && under.as_ref().is_none_or(|(s, _)| !self.takes_touch(s)) {
            self.touches.mode = Mode::Pointer { slot, from: pos, held: false };
            self.pointer_moved(pos, time);
            return;
        }
        touch.down(self, under, &DownEvent { slot, location: pos, serial: SERIAL_COUNTER.next_serial(), time });
    }

    pub fn touch_motion(&mut self, slot: TouchSlot, pos: Point<f64, Logical>, time: InputTime) {
        let Some(touch) = self.seat.get_touch() else { return };
        let was = self.touches.place(slot, pos);
        match self.touches.mode {
            Mode::Softcore => {
                // The middle of the fingers moves by a share of this one's movement.
                if let Some(was) = was {
                    let n = self.touches.at.len() as f64;
                    self.swipe_update((pos.x - was.x) / n, (pos.y - was.y) / n, time);
                }
            }
            Mode::Pointer { slot: s, from, held } if s == slot => {
                if !held {
                    let gone = pos - from;
                    if gone.x.hypot(gone.y) < DRAG {
                        return;
                    }
                    // Pressed where it landed, then dragged from there.
                    self.touches.mode = Mode::Pointer { slot, from, held: true };
                    self.pointer_moved(from, time);
                    self.pointer_button(BTN_LEFT, ButtonState::Pressed, time);
                }
                self.pointer_moved(pos, time);
            }
            Mode::Edge { slot: s, from, top } if s == slot => {
                let gone = pos - from;
                let inward = if top { gone.y } else { -gone.y };
                if inward >= EDGE_SWIPE && inward > gone.x.abs() {
                    self.touches.mode = Mode::Done;
                    self.edge_swiped(top);
                } else if gone.x.abs() >= DECIDE * 2.0 && gone.x.abs() > inward.abs() {
                    // Along the edge, not in from it: the app's, from where it landed.
                    self.touches.mode = Mode::Apps;
                    self.finger_lands(slot, from, time, 1);
                    self.touch_motion(slot, pos, time);
                }
            }
            Mode::Keys { slot: s, y } if s == slot => {
                self.touches.mode = Mode::Keys { slot, y: pos.y };
                self.scroll_keys(ScrollTo::By((y - pos.y) as f32));
            }
            Mode::Pointer { .. } | Mode::Edge { .. } | Mode::Keys { .. } | Mode::Done => {}
            Mode::Apps => {
                let under = self.surface_under(pos);
                touch.motion(self, under, &MotionEvent { slot, location: pos, time });
            }
        }
    }

    pub fn touch_up(&mut self, slot: TouchSlot, time: InputTime) {
        let Some(touch) = self.seat.get_touch() else { return };
        self.touches.lift(slot);
        let none_left = self.touches.at.is_empty();
        if let Mode::Edge { slot: s, from, .. } = self.touches.mode
            && s == slot
        {
            // It landed on the edge and lifted: a tap on what is there.
            self.touches.mode = Mode::Apps;
            self.finger_lands(slot, from, time, 1);
        }
        match self.touches.mode {
            Mode::Softcore => {
                if none_left {
                    self.swipe_end(time, false);
                }
            }
            Mode::Pointer { slot: s, from, held } if s == slot => {
                if !held {
                    // A tap: a click where it landed.
                    self.pointer_moved(from, time);
                    self.pointer_button(BTN_LEFT, ButtonState::Pressed, time);
                }
                self.pointer_button(BTN_LEFT, ButtonState::Released, time);
                self.touches.mode = Mode::Done;
            }
            Mode::Keys { slot: s, .. } if s == slot => self.touches.mode = Mode::Done,
            Mode::Pointer { .. } | Mode::Edge { .. } | Mode::Keys { .. } | Mode::Done => {}
            Mode::Apps => touch.up(self, &UpEvent { slot, serial: SERIAL_COUNTER.next_serial(), time }),
        }
        if none_left {
            self.touches.mode = Mode::Apps;
        }
    }

    pub fn touch_frame(&mut self) {
        if self.touches.mode == Mode::Apps
            && let Some(touch) = self.seat.get_touch()
        {
            touch.frame(self);
        }
    }

    /// The touchscreen took every finger back.
    pub fn touch_cancel(&mut self, time: InputTime) {
        match self.touches.mode {
            Mode::Apps => self.take_back(TouchSlot::from(None), time),
            Mode::Pointer { held: true, .. } => self.pointer_button(BTN_LEFT, ButtonState::Released, time),
            Mode::Softcore => self.swipe_end(time, true),
            Mode::Pointer { .. } | Mode::Edge { .. } | Mode::Keys { .. } | Mode::Done => {}
        }
        self.touches = Touches::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smithay::output::{Mode as OutputMode, Output, PhysicalProperties, Subpixel};
    use smithay::reexports::calloop::EventLoop;
    use smithay::reexports::wayland_server::Display;

    /// A Softcore with no screen but one display, 1200x600, its sockets in a folder of its own.
    fn softcore(config: crate::config::Config) -> (EventLoop<'static, State>, State) {
        let dir = std::env::temp_dir().join(format!("softcore-gestures-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // Safety: the only test that sets it, and to the same folder each time.
        unsafe { std::env::set_var("XDG_RUNTIME_DIR", &dir) };
        let event_loop = EventLoop::try_new().unwrap();
        let mut state = State::new(Display::new().unwrap(), event_loop.handle(), event_loop.get_signal(), true, config);
        let output = Output::new("eDP-1".into(), PhysicalProperties { size: (0, 0).into(), subpixel: Subpixel::Unknown, make: "".into(), model: "".into(), serial_number: "".into() });
        output.change_current_state(Some(OutputMode { size: (1200, 600).into(), refresh: 60_000 }), Some(Transform::Normal), None, None);
        state.add_output(output);
        state.seat.add_touch();
        (event_loop, state)
    }

    fn at(ms: u64) -> InputTime {
        InputTime::from_micros(ms * 1000)
    }

    fn slot(n: u32) -> TouchSlot {
        TouchSlot::from(Some(n))
    }

    /// Something of the session's holding the keyboard, as an open menu does.
    struct Held(smithay::input::keyboard::GrabStartData<State>);

    impl smithay::input::keyboard::KeyboardGrab<State> for Held {
        fn input(&mut self, _: &mut State, _: &mut smithay::input::keyboard::KeyboardInnerHandle<'_, State>, _: smithay::input::keyboard::Keycode, _: smithay::backend::input::KeyState, _: Option<smithay::input::keyboard::ModifiersState>, _: smithay::utils::Serial, _: InputTime) {}
        fn set_focus(&mut self, _: &mut State, _: &mut smithay::input::keyboard::KeyboardInnerHandle<'_, State>, _: Option<<State as smithay::input::SeatHandler>::KeyboardFocus>, _: smithay::utils::Serial) {}
        fn start_data(&self) -> &smithay::input::keyboard::GrabStartData<State> {
            &self.0
        }
        fn unset(&mut self, _: &mut State) {}
    }

    /// A menu open when the screens lock, or opened after, would keep what's typed for the
    /// lock screen: the lock takes the keyboard from it.
    #[test]
    fn nothing_of_the_session_keeps_the_keyboard_once_locked() {
        let (_lp, mut s) = softcore(Default::default());
        let keyboard = s.seat.get_keyboard().unwrap();
        let hold = |s: &mut State| keyboard.set_grab(s, Held(smithay::input::keyboard::GrabStartData { focus: None }), smithay::utils::SERIAL_COUNTER.next_serial());
        hold(&mut s);
        s.update_focus();
        assert!(keyboard.is_grabbed(), "an open menu keeps the keyboard in the session");
        s.lock_session();
        assert!(s.lock.locked && !keyboard.is_grabbed() && keyboard.current_focus().is_none());
        hold(&mut s);
        s.update_focus();
        assert!(!keyboard.is_grabbed(), "nor does one taken while locked");
    }

    #[test]
    fn fingers_on_softcore_itself() {
        let (_lp, mut s) = softcore(Default::default());
        for id in 1..=6 {
            s.layout.add_window(id, false, None);
        }
        s.layout.focus_column_edge(false);
        s.layout.finish_animations();
        let view = |s: &State| s.layout.mons[0].wss[0].view;

        // A tap where no app is works the pointer, and leaves nothing held.
        s.touch_down(slot(0), (300.0, 200.0).into(), at(0));
        s.touch_up(slot(0), at(40));
        assert_eq!((s.pointer_pos, s.touches.clone()), (Point::from((300.0, 200.0)), Touches::default()));

        // Three fingers on the screen move the strip with the middle of them, pixel for pixel.
        for (i, x) in [200.0, 300.0, 400.0].into_iter().enumerate() {
            s.touch_down(slot(i as u32), (x, 300.0).into(), at(100));
        }
        assert!(s.swipe.is_some());
        for step in 1..=10u64 {
            for (i, x) in [200.0, 300.0, 400.0].into_iter().enumerate() {
                s.touch_motion(slot(i as u32), (x - 30.0 * step as f64, 300.0).into(), at(100 + step * 10));
            }
        }
        assert!((view(&s) - 300.0).abs() < 1e-6, "{}", view(&s));
        // Let go still: the strip stays.
        for i in 0..3 {
            s.touch_up(slot(i), at(400));
        }
        assert!(s.swipe.is_none() && s.layout.mons[0].wss[0].view_to == 300.0);
        // Two fingers are the apps'.
        s.touch_down(slot(0), (200.0, 300.0).into(), at(500));
        s.touch_down(slot(1), (300.0, 300.0).into(), at(500));
        assert!(s.swipe.is_none());
        s.touch_cancel(at(510));

        // Four on the touchpad pull the overview open as far as they go, and a flick up opens it.
        assert!(s.swipe_begin(4, false));
        s.swipe_update(0.0, -50.0, at(1000));
        s.swipe_update(0.0, -100.0, at(1010));
        assert!((s.overview.p - 0.5).abs() < 1e-9 && s.overview.held && !s.overview.on, "{}", s.overview.p);
        s.advance();
        assert!((s.overview.p - 0.5).abs() < 1e-9, "the spring leaves it where the fingers hold it");
        s.swipe_update(0.0, -20.0, at(1020));
        s.swipe_end(at(1025), false);
        assert!(s.overview.on && !s.overview.held && s.overview.speed > 0.0);
        // Four down, slowly, not far enough: it stays open.
        assert!(s.swipe_begin(4, false));
        s.swipe_update(0.0, 60.0, at(2000));
        s.swipe_end(at(2500), false);
        assert!(s.overview.on);
        // Swapped: three fingers down shut it.
        s.config.gesture_up_down_overview = true;
        assert!(s.swipe_begin(3, false));
        s.swipe_update(0.0, 200.0, at(3000));
        s.swipe_end(at(3010), false);
        assert!(!s.overview.on);

        // Two, five, turned off, or on the lock screen: not Softcore's.
        assert!(!s.swipe_begin(2, false) && !s.swipe_begin(5, false));
        s.config.gestures = false;
        assert!(!s.swipe_begin(3, false));
        s.config.touch_gestures = false;
        for i in 0..3 {
            s.touch_down(slot(i), (100.0 * i as f64, 300.0).into(), at(4000));
        }
        assert!(s.swipe.is_none());
        s.touch_cancel(at(4010));
        s.config.touch_gestures = true;
        s.lock.locked = true;
        assert!(!s.swipe_begin(3, true));
    }

    #[test]
    fn a_finger_in_from_the_top_or_bottom_edge_is_softcores() {
        use softcore_settings::EdgeSwipe;
        let (_lp, mut s) = softcore(Default::default());
        s.config.touch_edge_bottom = EdgeSwipe::Overview;
        // Down from the top edge: the overview opens once the finger is far enough in.
        s.touch_down(slot(0), (600.0, 3.0).into(), at(0));
        s.touch_motion(slot(0), (604.0, 30.0).into(), at(10));
        assert!(!s.overview.on);
        s.touch_motion(slot(0), (610.0, 80.0).into(), at(20));
        assert!(s.overview.on);
        // Going on does nothing more, and nothing is clicked when it lifts.
        s.touch_motion(slot(0), (610.0, 300.0).into(), at(30));
        s.touch_up(slot(0), at(40));
        assert!(s.overview.on && s.touches == Touches::default() && s.pointer_pos != Point::from((600.0, 3.0)));
        // Up from the bottom edge: closed again.
        s.touch_down(slot(0), (300.0, 598.0).into(), at(100));
        s.touch_motion(slot(0), (300.0, 500.0).into(), at(120));
        s.touch_up(slot(0), at(140));
        assert!(!s.overview.on);
        // A tap on the edge is a tap on what is there, where it landed.
        s.touch_down(slot(0), (700.0, 2.0).into(), at(200));
        s.touch_motion(slot(0), (701.0, 4.0).into(), at(210));
        s.touch_up(slot(0), at(240));
        assert_eq!((s.pointer_pos, s.overview.on, s.touches.clone()), (Point::from((700.0, 2.0)), false, Touches::default()));
        // Along the edge is a drag for what is there, from where it landed.
        s.touch_down(slot(0), (100.0, 5.0).into(), at(300));
        s.touch_motion(slot(0), (160.0, 9.0).into(), at(320));
        assert!(matches!(s.touches.mode, Mode::Pointer { held: true, .. }) && s.pointer_pos == Point::from((160.0, 9.0)));
        s.touch_up(slot(0), at(340));
        assert!(!s.overview.on);
        // In from the side, set to nothing, gestures off or locked: the app's from the start.
        s.touch_down(slot(0), (2.0, 300.0).into(), at(400));
        assert!(matches!(s.touches.mode, Mode::Pointer { .. }));
        s.touch_up(slot(0), at(410));
        s.config.touch_edge_top = EdgeSwipe::Nothing;
        s.touch_down(slot(0), (600.0, 3.0).into(), at(500));
        assert!(matches!(s.touches.mode, Mode::Pointer { .. }));
        s.touch_up(slot(0), at(510));
        s.config.touch_gestures = false;
        s.touch_down(slot(0), (300.0, 598.0).into(), at(600));
        assert!(matches!(s.touches.mode, Mode::Pointer { .. }));
        s.touch_up(slot(0), at(610));
        // Three fingers with the first on the edge are still the strip's.
        s.config.touch_gestures = true;
        s.touch_down(slot(0), (300.0, 598.0).into(), at(700));
        s.touch_down(slot(1), (400.0, 500.0).into(), at(700));
        s.touch_down(slot(2), (500.0, 500.0).into(), at(700));
        assert!(s.swipe.is_some() && s.touches.mode == Mode::Softcore);
        s.touch_cancel(at(710));
    }

    #[test]
    fn a_pen_and_a_touchscreen_find_the_display_they_are_set_to() {
        use smithay::backend::input::{TabletToolCapabilities, TabletToolDescriptor, TabletToolType};
        use smithay::input::tablet::{TabletDescriptor, TabletSeatTrait};
        let (_lp, mut s) = softcore(Default::default());
        let second = Output::new("DP-1".into(), PhysicalProperties { size: (0, 0).into(), subpixel: Subpixel::Unknown, make: "".into(), model: "".into(), serial_number: "".into() });
        second.change_current_state(Some(OutputMode { size: (800, 400).into(), refresh: 60_000 }), Some(Transform::Normal), None, None);
        s.add_output(second);
        let dp = State::output_geometry(s.outputs.iter().find(|o| o.name() == "DP-1").unwrap());
        // Nothing said: the laptop's own screen. Said for them all, then for one by name.
        assert_eq!(s.device_point("Some Pen", true, (0.5, 0.5)), Some(Point::from((600.0, 300.0))));
        s.config.pen_output = "DP-1".into();
        assert_eq!(s.device_point("Some Pen", true, (0.5, 0.5)), Some(Point::from((dp.loc.x as f64 + 400.0, dp.loc.y as f64 + 200.0))));
        assert_eq!(s.device_point("Some Touchscreen", false, (0.5, 0.5)), Some(Point::from((600.0, 300.0))));
        s.config.touch_output = "DP-1".into();
        s.config.inputs.push(softcore_settings::InputRule { device: "Some*".into(), output: Some("eDP-1".into()) });
        assert_eq!(s.device_point("Some Touchscreen", false, (1.0, 1.0)), Some(Point::from((1199.99, 599.99))));
        assert_eq!(s.device_point("Other Touchscreen", false, (0.0, 0.0)), Some(dp.loc.to_f64()));
        // A display that isn't there: the laptop's own.
        s.config.pen_output = "HDMI-A-9".into();
        assert_eq!(s.device_point("Other Pen", true, (0.0, 0.0)), Some(Point::from((0.0, 0.0))));

        // The pointer goes where the pen is, and where no app takes pens its tip and buttons click.
        let tablet = TabletDescriptor { name: "Other Pen".into(), usb_id: None, syspath: None };
        let pen = TabletToolDescriptor { tool_type: TabletToolType::Pen, hardware_serial: 1, hardware_id_wacom: 0, capabilities: TabletToolCapabilities::PRESSURE };
        s.seat.tablet_seat().add_wp_tablet(&s.dh.clone(), &tablet);
        s.pen_proximity(&tablet, &pen, (250.0, 120.0).into(), true, Default::default(), at(0));
        assert_eq!(s.pointer_pos, Point::from((250.0, 120.0)));
        s.pen_tip(&pen, true, at(10));
        s.pen_button(&pen, crate::devices::PEN_BUTTONS[0], ButtonState::Pressed, at(20));
        assert_eq!(s.pen_clicks, [BTN_LEFT, 0x111]);
        s.pen_button(&pen, crate::devices::PEN_BUTTONS[0], ButtonState::Released, at(30));
        s.pen_axis(&pen, (300.0, 150.0).into(), Default::default(), at(40));
        s.pen_tip(&pen, false, at(50));
        assert!(s.pen_clicks.is_empty() && s.pointer_pos == Point::from((300.0, 150.0)));
        // A button set to nothing clicks nothing.
        s.config.pen_buttons = [None, Some(0x116)];
        s.pen_button(&pen, crate::devices::PEN_BUTTONS[0], ButtonState::Pressed, at(60));
        assert!(s.pen_clicks.is_empty());
        s.pen_button(&pen, crate::devices::PEN_BUTTONS[0], ButtonState::Released, at(70));
        s.pen_button(&pen, crate::devices::PEN_BUTTONS[1], ButtonState::Pressed, at(80));
        assert_eq!(s.pen_clicks, [0x116]);
        s.pen_button(&pen, crate::devices::PEN_BUTTONS[1], ButtonState::Released, at(90));
        s.pen_proximity(&tablet, &pen, (300.0, 150.0).into(), false, Default::default(), at(100));
        assert!(s.pen_clicks.is_empty());
    }

    #[test]
    fn a_fling_is_the_speed_of_the_last_movements() {
        let mut f = Fling::default();
        // 10 px every 10 ms to the left: 1000 px a second.
        for i in 0..20u64 {
            f.push(i * 10_000, -10.0, 0.0);
        }
        let (vx, vy) = f.speed(190_000 + 5_000);
        assert!((vx + 1000.0).abs() < 1.0 && vy == 0.0, "{vx}");
        // Only the last tenth of a second counts: a fast start and a slow end is slow.
        let mut f = Fling::default();
        for i in 0..10u64 {
            f.push(i * 10_000, 100.0, 0.0);
        }
        for i in 10..30u64 {
            f.push(i * 10_000, 1.0, 0.0);
        }
        assert!((f.speed(290_000).0 - 100.0).abs() < 1.0);
        // Fingers that stopped before letting go don't fling.
        assert_eq!(f.speed(290_000 + STILL + 1), (0.0, 0.0));
        assert_eq!(Fling::default().speed(5), (0.0, 0.0));
    }

    #[test]
    fn a_touchscreen_finds_its_corner_however_the_display_is_turned() {
        // A panel made 1920x1080; turned, the display is 1080x1920 to the windows.
        let wide = Size::from((1920, 1080));
        let tall = Size::from((1080, 1920));
        assert_eq!(on_display(Transform::Normal, (0.25, 0.5), wide), Point::from((480.0, 540.0)));
        assert_eq!(on_display(Transform::_180, (0.0, 0.0), wide), Point::from((1920.0, 1080.0)));
        assert_eq!(on_display(Transform::Flipped, (0.0, 0.0), wide), Point::from((1920.0, 0.0)));
        // A quarter turn: the panel's corners go to the display's corners, each its own, and
        // the middle stays the middle.
        for t in [Transform::_90, Transform::_270, Transform::Flipped90, Transform::Flipped270] {
            let corners: Vec<Point<f64, Logical>> = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)].into_iter().map(|c| on_display(t, c, tall)).collect();
            for c in &corners {
                assert!((c.x == 0.0 || c.x == 1080.0) && (c.y == 0.0 || c.y == 1920.0), "{t:?} {c:?}");
            }
            assert_eq!(corners.iter().map(|c| (c.x as i32, c.y as i32)).collect::<std::collections::HashSet<_>>().len(), 4);
            assert_eq!(on_display(t, (0.5, 0.5), tall), Point::from((540.0, 960.0)));
        }
        // Along the panel's long side is along the turned display's long side.
        let a = on_display(Transform::_90, (0.0, 0.5), tall);
        let b = on_display(Transform::_90, (1.0, 0.5), tall);
        assert_eq!(((a.x - b.x).abs(), (a.y - b.y).abs()), (0.0, 1920.0));
    }
}
