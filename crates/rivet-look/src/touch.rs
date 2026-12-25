//! Fingers on a touchscreen, for the widgets that would otherwise count on a pointer that
//! hovers. eframe hands each app its fingers through winit: a tap is a click, a long press
//! opens what a right click opens, and a drag scrolls a list (egui's own doing, once it has
//! seen a touch). What is left is here: knowing a finger's press from a mouse's, and room
//! for a fingertip on what is thin.

use eframe::egui::{Context, Id};

/// The least width of something a finger takes hold of, in points.
pub const FINGER: f32 = 24.0;

/// Whether the press that is down now, or the last one let go, was a finger's and not a
/// mouse's. Nothing hovered before a finger landed, so what only shows under the pointer
/// was not there to be aimed at.
pub fn finger(ctx: &Context) -> bool {
    let id = Id::unique("rivet-look-finger");
    let (pressed, touches) = ctx.input(|i| (i.pointer.any_pressed(), i.any_touches()));
    if pressed {
        ctx.data_mut(|d| d.insert_temp(id, touches));
        return touches;
    }
    ctx.data(|d| d.get_temp(id)).unwrap_or(false)
}

/// How much to widen each side of something `width` across so a finger can take hold of it:
/// nothing until a touchscreen has been used.
pub fn grow(ctx: &Context, width: f32) -> f32 {
    if ctx.input(|i| i.has_touch_screen()) { ((FINGER - width) / 2.0).max(0.0) } else { 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Event, Modifiers, PointerButton, Pos2, RawInput, TouchDeviceId, TouchId, TouchPhase};

    fn frame(ctx: &Context, events: Vec<Event>) -> (bool, f32) {
        let mut said = (false, 0.0);
        let mut out = ctx.run_ui(RawInput { events, ..Default::default() }, |ui| said = (finger(ui.ctx()), grow(ui.ctx(), 6.0)));
        out.textures_delta.clear();
        said
    }

    #[test]
    fn a_fingers_press_is_told_from_a_mouses() {
        let ctx = Context::default();
        let at = Pos2::new(40.0, 40.0);
        let button = |pressed| Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
        let touch = |phase| Event::Touch { device_id: TouchDeviceId(0), id: TouchId(1), phase, pos: at, force: None };
        // A mouse: not a finger, and nothing grows.
        assert_eq!(frame(&ctx, vec![Event::PointerMoved(at), button(true)]), (false, 0.0));
        assert_eq!(frame(&ctx, vec![button(false)]), (false, 0.0));
        // A finger, as winit and the shell send it: a touch, and the pointer with it.
        assert_eq!(frame(&ctx, vec![touch(TouchPhase::Start), Event::PointerMoved(at), button(true)]), (true, 9.0));
        // Still the finger's on the frame it lifts and after, when the click is counted.
        assert_eq!(frame(&ctx, vec![touch(TouchPhase::End), button(false), Event::PointerGone]), (true, 9.0));
        assert_eq!(frame(&ctx, vec![]), (true, 9.0));
        // The mouse again.
        assert!(!frame(&ctx, vec![Event::PointerMoved(at), button(true)]).0);
    }
}
