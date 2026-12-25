//! Fingers on the shell's own surfaces (wl_touch), as egui hears them: every finger is a
//! touch, so lists scroll under a drag and a long press opens what a right click opens, and
//! the first finger down on a surface also works its pointer, so a tap is a click. The
//! on-screen keyboard reads the touches themselves (osk.rs), a key for each finger.

use eframe::egui::{Event, Modifiers, PointerButton, Pos2, TouchDeviceId, TouchId, TouchPhase};

/// Where a pointer goes to let go of what it held without clicking it.
const AWAY: Pos2 = Pos2::new(-10_000.0, -10_000.0);

/// The fingers down on one surface.
#[derive(Default, Debug)]
pub struct Fingers {
    /// The finger that works the pointer: the first one down.
    lead: Option<i32>,
    at: Vec<(i32, Pos2)>,
}

fn touch(id: i32, phase: TouchPhase, pos: Pos2) -> Event {
    Event::Touch { device_id: TouchDeviceId(0), id: TouchId(id as u64), phase, pos, force: None }
}

/// What tells a surface there is a touchscreen before a finger lands on it: egui lets a list
/// be dragged only once it knows of one, and decides that a frame before the drag starts.
pub fn known() -> Event {
    touch(0, TouchPhase::Cancel, AWAY)
}

impl Fingers {
    pub fn any(&self) -> bool {
        !self.at.is_empty()
    }

    /// A finger came down. True when it is the one that works the pointer.
    pub fn down(&mut self, id: i32, pos: Pos2, modifiers: Modifiers, out: &mut Vec<Event>) -> bool {
        self.at.retain(|(i, _)| *i != id);
        self.at.push((id, pos));
        out.push(touch(id, TouchPhase::Start, pos));
        if self.lead.is_some() {
            return false;
        }
        self.lead = Some(id);
        out.push(Event::PointerMoved(pos));
        out.push(Event::PointerButton { pos, button: PointerButton::Primary, pressed: true, modifiers });
        true
    }

    pub fn moved(&mut self, id: i32, pos: Pos2, out: &mut Vec<Event>) {
        let Some(f) = self.at.iter_mut().find(|(i, _)| *i == id) else { return };
        f.1 = pos;
        out.push(touch(id, TouchPhase::Move, pos));
        if self.lead == Some(id) {
            out.push(Event::PointerMoved(pos));
        }
    }

    /// A finger lifted. `pointer` is where the mouse's pointer rests on this surface, if it
    /// does: it goes back there, and otherwise nothing is left hovered. True when the finger
    /// was the one working the pointer.
    pub fn up(&mut self, id: i32, pointer: Option<Pos2>, modifiers: Modifiers, out: &mut Vec<Event>) -> bool {
        let Some(n) = self.at.iter().position(|(i, _)| *i == id) else { return false };
        let (_, pos) = self.at.remove(n);
        out.push(touch(id, TouchPhase::End, pos));
        if self.lead != Some(id) {
            return false;
        }
        self.lead = None;
        out.push(Event::PointerButton { pos, button: PointerButton::Primary, pressed: false, modifiers });
        out.push(pointer.map_or(Event::PointerGone, Event::PointerMoved));
        true
    }

    /// The compositor took the fingers back (they turned out to be a gesture of its own):
    /// what was pressed is let go of without being clicked.
    pub fn cancel(&mut self, pointer: Option<Pos2>, out: &mut Vec<Event>) {
        for (id, pos) in self.at.drain(..) {
            out.push(touch(id, TouchPhase::Cancel, pos));
        }
        if self.lead.take().is_some() {
            out.push(Event::PointerMoved(AWAY));
            out.push(Event::PointerButton { pos: AWAY, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
            out.push(pointer.map_or(Event::PointerGone, Event::PointerMoved));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{self, Context, RawInput, Rect, ScrollArea, Sense, Vec2};

    fn frame(ctx: &Context, events: Vec<Event>, time: f64, ui: &mut dyn FnMut(&mut egui::Ui)) {
        let input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 300.0))), time: Some(time), events, ..Default::default() };
        let mut out = ctx.run_ui(input, |u| ui(u));
        out.textures_delta.clear();
    }

    #[test]
    fn the_first_finger_works_the_pointer_and_the_rest_are_only_touches() {
        let mut f = Fingers::default();
        let mut out = Vec::new();
        assert!(f.down(4, Pos2::new(10.0, 20.0), Modifiers::NONE, &mut out));
        assert!(!f.down(5, Pos2::new(50.0, 20.0), Modifiers::NONE, &mut out));
        let presses = |out: &[Event]| out.iter().filter(|e| matches!(e, Event::PointerButton { .. })).count();
        assert_eq!((out.len(), presses(&out)), (4, 1));
        out.clear();
        f.moved(5, Pos2::new(60.0, 20.0), &mut out);
        assert!(matches!(out[..], [Event::Touch { phase: TouchPhase::Move, .. }]));
        out.clear();
        // The second finger lifts: the pointer is still down. The first: let go where it was.
        assert!(!f.up(5, None, Modifiers::NONE, &mut out));
        assert!(f.up(4, None, Modifiers::NONE, &mut out));
        assert!(matches!(out[..], [Event::Touch { .. }, Event::Touch { .. }, Event::PointerButton { pressed: false, pos, .. }, Event::PointerGone] if pos == Pos2::new(10.0, 20.0)));
        assert!(!f.any());
        // A finger that was never down says nothing.
        out.clear();
        assert!(!f.up(9, None, Modifiers::NONE, &mut out) && out.is_empty());
    }

    #[test]
    fn fingers_taken_back_click_nothing_and_the_mouse_gets_its_place_back() {
        let ctx = Context::default();
        let mut f = Fingers::default();
        let clicked = std::cell::Cell::new(false);
        let mut button = |ui: &mut egui::Ui| clicked.set(clicked.get() | ui.interact(Rect::from_min_size(Pos2::new(20.0, 20.0), Vec2::splat(60.0)), ui.scope_id().with("b"), Sense::click()).clicked());
        let mut out = Vec::new();
        f.down(1, Pos2::new(40.0, 40.0), Modifiers::NONE, &mut out);
        frame(&ctx, std::mem::take(&mut out), 0.0, &mut button);
        f.cancel(Some(Pos2::new(5.0, 5.0)), &mut out);
        assert!(matches!(out.last(), Some(Event::PointerMoved(p)) if *p == Pos2::new(5.0, 5.0)));
        frame(&ctx, std::mem::take(&mut out), 0.05, &mut button);
        frame(&ctx, Vec::new(), 0.1, &mut button);
        assert!(!clicked.get() && !f.any() && !ctx.input(|i| i.pointer.any_down()));
    }

    #[test]
    fn the_first_finger_ever_on_a_surface_scrolls_a_list_it_drags() {
        let ctx = Context::default();
        let mut f = Fingers::default();
        let offset = std::cell::Cell::new(0.0);
        let mut ui = |ui: &mut egui::Ui| {
            let out = ScrollArea::vertical().max_height(200.0).show(ui, |ui| {
                for _ in 0..40 {
                    ui.allocate_exact_size(Vec2::new(300.0, 30.0), Sense::click());
                }
            });
            offset.set(out.state.clamped_offset().y);
        };
        frame(&ctx, vec![known()], 0.0, &mut ui);
        frame(&ctx, Vec::new(), 0.05, &mut ui);
        let mut out = Vec::new();
        f.down(1, Pos2::new(100.0, 150.0), Modifiers::NONE, &mut out);
        frame(&ctx, std::mem::take(&mut out), 1.0, &mut ui);
        for step in 1..=10 {
            f.moved(1, Pos2::new(100.0, 150.0 - step as f32 * 10.0), &mut out);
            frame(&ctx, std::mem::take(&mut out), 1.0 + step as f64 * 0.016, &mut ui);
        }
        assert!(offset.get() > 50.0, "scrolled {}", offset.get());
    }

    #[test]
    fn a_tap_clicks_a_long_press_is_a_right_click_and_a_drag_scrolls() {
        let ctx = Context::default();
        let mut f = Fingers::default();
        let (clicks, rights, offset) = (std::cell::Cell::new(0), std::cell::Cell::new(0), std::cell::Cell::new(0.0));
        let mut ui = |ui: &mut egui::Ui| {
            let out = ScrollArea::vertical().max_height(200.0).show(ui, |ui| {
                for row in 0..40 {
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(300.0, 30.0), Sense::click());
                    let _ = r;
                    if row == 1 {
                        clicks.set(clicks.get() + resp.clicked() as u32);
                        rights.set(rights.get() + resp.secondary_clicked() as u32);
                    }
                }
            });
            offset.set(out.state.clamped_offset().y);
        };
        let at = Pos2::new(100.0, 60.0);
        let mut out = Vec::new();
        frame(&ctx, Vec::new(), 0.0, &mut ui);

        // A tap.
        f.down(1, at, Modifiers::NONE, &mut out);
        frame(&ctx, std::mem::take(&mut out), 0.1, &mut ui);
        f.up(1, None, Modifiers::NONE, &mut out);
        frame(&ctx, std::mem::take(&mut out), 0.15, &mut ui);
        assert_eq!((clicks.get(), rights.get()), (1, 0));

        // A finger that rests.
        f.down(1, at, Modifiers::NONE, &mut out);
        frame(&ctx, std::mem::take(&mut out), 1.0, &mut ui);
        for step in 1..=12 {
            frame(&ctx, Vec::new(), 1.0 + step as f64 * 0.1, &mut ui);
        }
        f.up(1, None, Modifiers::NONE, &mut out);
        frame(&ctx, std::mem::take(&mut out), 2.3, &mut ui);
        assert_eq!((clicks.get(), rights.get()), (1, 1), "a long press is a right click and not a click as well");

        // A drag up the list scrolls it down, and clicks nothing.
        f.down(1, Pos2::new(100.0, 150.0), Modifiers::NONE, &mut out);
        frame(&ctx, std::mem::take(&mut out), 3.0, &mut ui);
        for step in 1..=10 {
            f.moved(1, Pos2::new(100.0, 150.0 - step as f32 * 10.0), &mut out);
            frame(&ctx, std::mem::take(&mut out), 3.0 + step as f64 * 0.016, &mut ui);
        }
        f.up(1, None, Modifiers::NONE, &mut out);
        frame(&ctx, std::mem::take(&mut out), 3.2, &mut ui);
        assert!(offset.get() > 60.0, "the list scrolled by {}", offset.get());
        assert_eq!((clicks.get(), rights.get()), (1, 1));
    }
}
