//! Input that isn't a key, a button or plain pointer movement: fingers on a touchpad, a
//! touchscreen, a drawing tablet, and a pointer a game has locked in place.

use smithay::backend::input::{
    AbsolutePositionEvent, ButtonState, Device, DeviceCapability, Event, GestureBeginEvent, GestureEndEvent, GesturePinchUpdateEvent as _, GestureSwipeUpdateEvent as _, InputBackend, InputEvent, InputTime, PointerMotionEvent, ProximityState, TabletToolButtonEvent, TabletToolDescriptor,
    TabletToolEvent, TabletToolProximityEvent, TabletToolTipEvent, TabletToolTipState, TouchEvent,
};
use smithay::input::pointer::{GestureHoldBeginEvent, GestureHoldEndEvent, GesturePinchBeginEvent, GesturePinchEndEvent, GesturePinchUpdateEvent, GestureSwipeBeginEvent, GestureSwipeEndEvent, GestureSwipeUpdateEvent, MotionEvent, RelativeMotionEvent};
use smithay::input::tablet::{self, TabletDescriptor, TabletSeatTrait};
use smithay::reexports::wayland_server::Resource;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::utils::{Logical, Point, SERIAL_COUNTER};
use smithay::wayland::pointer_constraints::{PointerConstraint, with_pointer_constraint};

use crate::gestures::BTN_LEFT;
use crate::state::State;

/// A pen's two buttons, as Linux numbers them: the one nearer the tip, then the other. What
/// each clicks as in an app that doesn't take pens is `pen_button_1` and `pen_button_2`.
pub const PEN_BUTTONS: [u32; 2] = [0x14b, 0x14c];

/// Whether a display is the laptop's own screen.
fn built_in(name: &str) -> bool {
    ["eDP", "LVDS", "DSI"].iter().any(|p| name.starts_with(p))
}

impl State {
    /// A point on a touchscreen or tablet, on the display it lies over: the one its
    /// `input.NAME=output=` line names, else the one `touch_output` or `pen_output` names
    /// for them all, else the laptop's own screen, else the first. A display that is turned
    /// or flipped is turned with it.
    fn device_position<I: InputBackend, E: AbsolutePositionEvent<I>>(&self, event: &E, pen: bool) -> Option<Point<f64, Logical>> {
        self.device_point(&event.device().name(), pen, (event.x_transformed(1), event.y_transformed(1)))
    }

    /// The same, for the device called `name` and a point from 0 to 1 across and down it.
    pub fn device_point(&self, name: &str, pen: bool, at: (f64, f64)) -> Option<Point<f64, Logical>> {
        let named = self.config.device_output(name, pen).and_then(|n| self.outputs.iter().find(|o| o.name() == n));
        let output = named.or_else(|| self.outputs.iter().find(|o| built_in(&o.name()))).or(self.outputs.first())?;
        let g = State::output_geometry(output);
        // The far edges of the device are the display's last pixels, not the one past them.
        let p = crate::gestures::on_display(output.current_transform(), at, g.size);
        Some(Point::from((p.x.clamp(0.0, g.size.w as f64 - 0.01), p.y.clamp(0.0, g.size.h as f64 - 0.01))) + g.loc.to_f64())
    }

    /// The pointer moved by this much. A program that has locked it gets the movement and
    /// the pointer stays put; one that has confined it keeps it inside its window.
    pub fn pointer_motion<I: InputBackend>(&mut self, event: I::PointerMotionEvent) {
        let pointer = self.seat.get_pointer().unwrap();
        let under = self.surface_under(self.pointer_pos);
        let (mut locked, mut confined, mut region) = (false, false, None);
        if self.drag.is_none()
            && let Some((surface, at)) = &under
        {
            let inside = (self.pointer_pos - *at).to_i32_round();
            with_pointer_constraint(surface, &pointer, |c| {
                let Some(c) = c.filter(|c| c.is_active()) else { return };
                if !c.region().is_none_or(|r| r.contains(inside)) {
                    return;
                }
                match &*c {
                    PointerConstraint::Locked(_) => locked = true,
                    PointerConstraint::Confined(conf) => {
                        confined = true;
                        region = conf.region().cloned();
                    }
                }
            });
        }
        pointer.relative_motion(self, under.clone(), &RelativeMotionEvent { delta: event.delta(), delta_unaccel: event.delta_unaccel(), time: event.time() });
        if locked {
            pointer.frame(self);
            return;
        }
        let mut pos = self.pointer_pos + event.delta();
        // Keep the pointer on a display: the nearest edge of the one it was on.
        if self.output_at(pos).is_none()
            && let Some(g) = self.output_at(self.pointer_pos).or(self.outputs.first()).map(State::output_geometry)
        {
            pos.x = pos.x.clamp(g.loc.x as f64, (g.loc.x + g.size.w - 1) as f64);
            pos.y = pos.y.clamp(g.loc.y as f64, (g.loc.y + g.size.h - 1) as f64);
        }
        if confined && let Some((surface, at)) = &under {
            // Each way on its own, so it slides along the edge it meets.
            if let Some(r) = &region {
                if !r.contains((Point::from((pos.x, self.pointer_pos.y)) - *at).to_i32_round()) {
                    pos.x = self.pointer_pos.x;
                }
                if !r.contains((Point::from((self.pointer_pos.x, pos.y)) - *at).to_i32_round()) {
                    pos.y = self.pointer_pos.y;
                }
            }
            // Off its window: as far as it can go one way or the other, or nowhere.
            let on = |state: &State, p: Point<f64, Logical>| state.surface_under(p).map(|(s, _)| s).as_ref() == Some(surface);
            if !on(self, pos) {
                let (across, down) = (Point::from((pos.x, self.pointer_pos.y)), Point::from((self.pointer_pos.x, pos.y)));
                pos = if on(self, across) {
                    across
                } else if on(self, down) {
                    down
                } else {
                    pointer.frame(self);
                    return;
                };
            }
        }
        self.pointer_moved(pos, event.time());
    }

    /// A lock or a fence a program asked for takes hold once the pointer is on its window.
    pub fn constrain_pointer(&mut self) {
        let Some(pointer) = self.seat.get_pointer() else { return };
        let Some((surface, at)) = self.surface_under(self.pointer_pos) else { return };
        let inside = (self.pointer_pos - at).to_i32_round();
        with_pointer_constraint(&surface, &pointer, |c| {
            if let Some(c) = c.filter(|c| !c.is_active())
                && c.region().is_none_or(|r| r.contains(inside))
            {
                c.activate();
            }
        });
    }

    /// Everything a device sends that `process_input` doesn't handle itself.
    pub fn device_input<I: InputBackend>(&mut self, event: InputEvent<I>) {
        let Some(pointer) = self.seat.get_pointer() else { return };
        let serial = SERIAL_COUNTER.next_serial();
        match event {
            InputEvent::DeviceAdded { device } => {
                if device.has_capability(DeviceCapability::TabletTool) {
                    self.seat.tablet_seat().add_wp_tablet(&self.dh, &TabletDescriptor::from(&device));
                }
                if device.has_capability(DeviceCapability::Touch) && self.seat.get_touch().is_none() {
                    self.seat.add_touch();
                }
            }
            InputEvent::DeviceRemoved { device } => {
                if device.has_capability(DeviceCapability::TabletTool) {
                    let tablets = self.seat.tablet_seat();
                    tablets.remove_tablet(&TabletDescriptor::from(&device));
                    if tablets.count_tablets() == 0 {
                        tablets.clear_tools();
                    }
                }
            }

            // ---- fingers on the touchpad ----
            // Three and four fingers are Softcore's (`gestures.rs`); the rest is the
            // program's under the pointer.
            InputEvent::GestureSwipeBegin { event, .. } => {
                if !self.swipe_begin(event.fingers(), false) {
                    self.pad_swipe = false;
                    pointer.gesture_swipe_begin(self, &GestureSwipeBeginEvent { serial, time: event.time(), fingers: event.fingers() });
                } else {
                    self.pad_swipe = true;
                }
            }
            InputEvent::GestureSwipeUpdate { event, .. } => {
                if self.pad_swipe {
                    let d = event.delta();
                    self.swipe_update(d.x, d.y, event.time());
                } else {
                    pointer.gesture_swipe_update(self, &GestureSwipeUpdateEvent { time: event.time(), delta: event.delta() });
                }
            }
            InputEvent::GestureSwipeEnd { event, .. } => {
                if std::mem::take(&mut self.pad_swipe) {
                    self.swipe_end(event.time(), event.cancelled());
                } else {
                    pointer.gesture_swipe_end(self, &GestureSwipeEndEvent { serial, time: event.time(), cancelled: event.cancelled() });
                }
            }
            InputEvent::GesturePinchBegin { event, .. } => pointer.gesture_pinch_begin(self, &GesturePinchBeginEvent { serial, time: event.time(), fingers: event.fingers() }),
            InputEvent::GesturePinchUpdate { event, .. } => pointer.gesture_pinch_update(self, &GesturePinchUpdateEvent { time: event.time(), delta: event.delta(), scale: event.scale(), rotation: event.rotation() }),
            InputEvent::GesturePinchEnd { event, .. } => pointer.gesture_pinch_end(self, &GesturePinchEndEvent { serial, time: event.time(), cancelled: event.cancelled() }),
            InputEvent::GestureHoldBegin { event, .. } => pointer.gesture_hold_begin(self, &GestureHoldBeginEvent { serial, time: event.time(), fingers: event.fingers() }),
            InputEvent::GestureHoldEnd { event, .. } => pointer.gesture_hold_end(self, &GestureHoldEndEvent { serial, time: event.time(), cancelled: event.cancelled() }),

            // ---- a touchscreen ----
            // The apps' (`gestures.rs`), but for three fingers together.
            InputEvent::TouchDown { event, .. } => {
                if let Some(pos) = self.device_position(&event, false) {
                    self.touch_down(event.slot(), pos, event.time());
                }
            }
            InputEvent::TouchMotion { event, .. } => {
                if let Some(pos) = self.device_position(&event, false) {
                    self.touch_motion(event.slot(), pos, event.time());
                }
            }
            InputEvent::TouchUp { event, .. } => self.touch_up(event.slot(), event.time()),
            InputEvent::TouchFrame { .. } => self.touch_frame(),
            InputEvent::TouchCancel { event, .. } => self.touch_cancel(event.time()),

            // ---- a drawing tablet ----
            InputEvent::TabletToolAxis { event, .. } => {
                if let Some(pos) = self.device_position(&event, true) {
                    self.pen_axis(&event.tool(), pos, pen_axes::<I, _>(&event), event.time());
                }
            }
            InputEvent::TabletToolProximity { event, .. } => {
                if let Some(pos) = self.device_position(&event, true) {
                    self.pen_proximity(&TabletDescriptor::from(&event.device()), &event.tool(), pos, event.state() == ProximityState::In, pen_axes::<I, _>(&event), event.time());
                }
            }
            InputEvent::TabletToolTip { event, .. } => self.pen_tip(&event.tool(), event.tip_state() == TabletToolTipState::Down, event.time()),
            InputEvent::TabletToolButton { event, .. } => self.pen_button(&event.tool(), event.button(), event.button_state(), event.time()),
            _ => {}
        }
    }

    // ---- a drawing tablet ----
    // The pointer goes where the pen is, so there is something to see, and the program gets
    // the pen itself with its pressure and tilt, an eraser as an eraser. A program that
    // doesn't take pens gets clicks: the tip is the left button, and the pen's two buttons
    // what `pen_button_1` and `pen_button_2` say (the right and the middle, as it comes).

    /// The pen moved, or pressed harder or leaned.
    pub fn pen_axis(&mut self, desc: &TabletToolDescriptor, pos: Point<f64, Logical>, axes: tablet::tool::AxisFrame, time: InputTime) {
        let under = self.pen_moved(pos, time);
        if let Some(tool) = self.seat.tablet_seat().get_tool(desc) {
            tool.axis(self, axes);
            tool.motion(self, under, &tablet::tool::MotionEvent { location: pos, serial: SERIAL_COUNTER.next_serial(), time });
            tool.frame(self, time);
        }
    }

    /// The pen came near its tablet (`near`) or left it.
    pub fn pen_proximity(&mut self, tablet: &TabletDescriptor, desc: &TabletToolDescriptor, pos: Point<f64, Logical>, near: bool, axes: tablet::tool::AxisFrame, time: InputTime) {
        let serial = SERIAL_COUNTER.next_serial();
        let under = self.pen_moved(pos, time);
        let tablets = self.seat.tablet_seat();
        let Some(tablet) = tablets.get_tablet(tablet) else { return };
        let dh = self.dh.clone();
        let tool = tablets.get_tool(desc).unwrap_or_else(|| tablets.add_wp_tool(self, &dh, desc));
        if near {
            tool.proximity_in(self, under, tablet, &tablet::tool::ProximityInEvent { location: pos, axis: Some(axes), serial, time });
        } else {
            tool.proximity_out(self, &tablet::tool::ProximityOutEvent { serial, time });
        }
        tool.frame(self, time);
    }

    /// The pen's tip touched the tablet (`down`) or lifted.
    pub fn pen_tip(&mut self, desc: &TabletToolDescriptor, down: bool, time: InputTime) {
        let Some(tool) = self.seat.tablet_seat().get_tool(desc) else { return };
        let serial = SERIAL_COUNTER.next_serial();
        if down && !self.takes_pens(&tool) {
            self.pen_clicks.push(BTN_LEFT);
            self.pointer_button(BTN_LEFT, ButtonState::Pressed, time);
        } else if down {
            if !self.lock.locked {
                self.touched(self.pointer_pos);
            }
            tool.down(self, &tablet::tool::DownEvent { serial, time });
        } else if self.pen_clicks.contains(&BTN_LEFT) {
            self.pen_clicks.retain(|b| *b != BTN_LEFT);
            self.pointer_button(BTN_LEFT, ButtonState::Released, time);
        } else {
            tool.up(self, &tablet::tool::UpEvent { serial, time });
        }
        tool.frame(self, time);
    }

    /// One of the pen's buttons, as Linux numbers it.
    pub fn pen_button(&mut self, desc: &TabletToolDescriptor, button: u32, state: ButtonState, time: InputTime) {
        let Some(tool) = self.seat.tablet_seat().get_tool(desc) else { return };
        let which = PEN_BUTTONS.iter().position(|pen| *pen == button);
        let click = which.and_then(|i| self.config.pen_buttons[i]);
        match (click, state) {
            (Some(b), ButtonState::Pressed) if !self.takes_pens(&tool) => {
                self.pen_clicks.push(b);
                self.pointer_button(b, ButtonState::Pressed, time);
            }
            (Some(b), ButtonState::Released) if self.pen_clicks.contains(&b) => {
                self.pen_clicks.retain(|c| *c != b);
                self.pointer_button(b, ButtonState::Released, time);
            }
            // Set to click as nothing, in an app that would only have got a click.
            (None, _) if which.is_some() && !self.takes_pens(&tool) => {}
            _ => {
                tool.button(self, &tablet::tool::ButtonEvent { serial: SERIAL_COUNTER.next_serial(), button, state, time });
                tool.frame(self, time);
            }
        }
    }

    /// Whether the app under the pen takes pens: it has been told of this one.
    fn takes_pens(&self, tool: &smithay::input::tablet::tool::TabletToolHandle<State>) -> bool {
        let Some(client) = self.surface_under(self.pointer_pos).and_then(|(s, _)| s.client()) else { return false };
        tool.client_tools(&client).next().is_some()
    }

    /// The pen is over this point: the pointer follows it. Says what is under it.
    fn pen_moved(&mut self, pos: Point<f64, Logical>, time: InputTime) -> Option<(WlSurface, Point<f64, Logical>)> {
        self.pointer_pos = pos;
        crate::zoom::pointer_moved(self);
        let under = self.surface_under(pos);
        let pointer = self.seat.get_pointer().unwrap();
        pointer.motion(self, under.clone(), &MotionEvent { location: pos, serial: SERIAL_COUNTER.next_serial(), time });
        pointer.frame(self);
        self.queue_redraw();
        under
    }
}

/// What a pen says about itself with a movement, where it has changed.
fn pen_axes<I: InputBackend, E: TabletToolEvent<I>>(e: &E) -> tablet::tool::AxisFrame {
    tablet::tool::AxisFrame {
        pressure: e.pressure_has_changed().then(|| e.pressure()),
        distance: e.distance_has_changed().then(|| e.distance()),
        tilt: e.tilt_has_changed().then(|| e.tilt()),
        rotation: e.rotation_has_changed().then(|| e.rotation()),
        slider: e.slider_has_changed().then(|| e.slider_position()),
        wheel: e.wheel_has_changed().then(|| (e.wheel_delta(), e.wheel_delta_discrete())),
    }
}
