//! The glow under the pointer: a button that does something that matters lights up when it is
//! pointed at, in the color of what it does: the accent for the main thing to do, green for a
//! yes, red for what removes or loses something. Ordinary buttons don't glow. A button says what
//! it does with a class ([`crate::widgets::with_role`]), and the theme's button styles ask here.
//!
//! The halo is a soft shadow with no offset, like Softcore's glowing window border: it fades in
//! over [`FADE`] seconds and then holds still, so nothing is drawn again until the pointer
//! moves on. With reduced motion it is there at once. The desktop turns it off with `glow=off`
//! in its look file ([`crate::style::glow`]).

use eframe::egui::{self, Color32, CornerRadius, Id, Rect, Shadow};
use egui::class::HasClasses as _;
use egui::widget_style::{StyleArgs, WidgetState};

/// What a button does, which picks the color it glows in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// An ordinary button: no glow.
    Plain,
    /// The main thing to do in a dialog or on a page, filled in the accent: glows in the accent.
    Primary,
    /// Says yes to something (Allow, Pair): glows green.
    Confirm,
    /// Removes or loses something (Delete, Remove, Empty Trash): glows red.
    Danger,
}

/// The class of a button that removes or loses something ([`Role::Danger`]).
pub const DANGER: &str = "rivet::button::danger";
/// The class of a button that says yes to something ([`Role::Confirm`]).
pub const CONFIRM: &str = "rivet::button::confirm";

/// How long the glow takes to come up, in seconds.
pub const FADE: f64 = 0.14;
/// How far the glow reaches past the button's edge, in points: its blur and its spread.
pub const BLUR: u8 = 14;
pub const SPREAD: u8 = 1;

impl Role {
    /// A button's role, from its own classes (never its ui's, so a quiet row stays ordinary).
    pub fn of(args: &StyleArgs<'_>) -> Role {
        let c = args.classes;
        if c.has_class(DANGER) {
            Role::Danger
        } else if c.has_class(CONFIRM) {
            Role::Confirm
        } else if c.has_class(crate::theme::PRIMARY) {
            Role::Primary
        } else {
            Role::Plain
        }
    }

    /// The color it glows in, from the theme's accent and status colors; None for an ordinary one.
    pub fn color(self, ctx: &egui::Context, v: &egui::Visuals) -> Option<Color32> {
        let s = crate::theme::status(ctx);
        match self {
            Role::Plain => None,
            Role::Primary => Some(v.selection.bg_fill),
            Role::Confirm => Some(s.success),
            Role::Danger => Some(s.danger),
        }
        .map(Color32::to_opaque)
    }
}

/// How strong the glow is at its brightest: more on dark surfaces, where light reads as light.
fn strength(dark: bool) -> f32 {
    if dark { 0.7 } else { 0.5 }
}

/// The halo for a button being styled, or None: it isn't pointed at, it's ordinary, or the
/// desktop has the glow off.
pub(crate) fn halo(args: &StyleArgs<'_>) -> Option<Shadow> {
    if args.state != WidgetState::Hovered {
        return None;
    }
    let v = &args.style.visuals;
    let color = Role::of(args).color(args.ctx, v)?;
    if !crate::style::glow() {
        return None;
    }
    Some(shadow(color, strength(v.dark_mode) * fade(args.ctx)))
}

/// A see-through button's `fill` laid over the surface it sits on, so the halo under it doesn't
/// show through and wash out its words. As it is when no surface under it is known.
pub(crate) fn solid(args: &StyleArgs<'_>, fill: Color32) -> Color32 {
    if fill.a() == 255 {
        return fill;
    }
    args.stack.iter().map(|s| s.frame().fill).find(|c| c.a() == 255).map_or(fill, |under| under.blend(fill))
}

/// The halo in `color` at `alpha` (0 to 1).
pub fn shadow(color: Color32, alpha: f32) -> Shadow {
    Shadow { offset: [0, 0], blur: BLUR, spread: SPREAD, color: color.gamma_multiply(alpha.clamp(0.0, 1.0)) }
}

/// Paint `halo` behind the button under the pointer, before its frame is drawn: for a style that
/// keeps its frame's shadow for something else (Retro's hard shadow). `margin` is the room
/// between where the button was laid out and its frame.
pub(crate) fn paint_behind(ctx: &egui::Context, halo: Shadow, radius: CornerRadius, margin: egui::Margin) {
    let Some(r) = pointed(ctx).and_then(|id| ctx.read_response(id)) else { return };
    let rect = r.rect - margin;
    if !rect.is_positive() {
        return;
    }
    // A button cut off by a scrolled list glows only where it shows.
    let clip = if r.interact_rect == r.rect { Rect::EVERYTHING } else { r.interact_rect };
    ctx.layer_painter(r.layer_id).with_clip_rect(clip).add(halo.as_shape(rect, radius));
}

/// The widget under the pointer: the smallest, when one sits inside another.
fn pointed(ctx: &egui::Context) -> Option<Id> {
    // Copied out first: a response can't be read while the snapshot holds the context.
    let mut under = [None; 4];
    ctx.interaction_snapshot(|s| s.hovered.iter().zip(&mut under).for_each(|(id, slot)| *slot = Some(*id)));
    under.into_iter().flatten().min_by(|a, b| area(ctx, *a).total_cmp(&area(ctx, *b)))
}

fn area(ctx: &egui::Context, id: Id) -> f32 {
    ctx.read_response(id).map_or(f32::INFINITY, |r| r.rect.area())
}

/// When the pointer came onto what it points at now, and the last pass it was still there.
#[derive(Clone, Copy)]
struct Since {
    on: Option<Id>,
    at: f64,
    pass: u64,
}

/// How far the glow has come up, 0 to 1, eased. Asks for the next frame only while it's coming
/// up, so a button that is pointed at and still costs nothing.
fn fade(ctx: &egui::Context) -> f32 {
    if crate::a11y::reduced_motion() || ctx.global_style().animation_time <= 0.0 {
        return 1.0;
    }
    let on = ctx.interaction_snapshot(|s| s.hovered.iter().copied().min_by_key(|id| id.value()));
    let now = ctx.input(|i| i.time);
    let pass = ctx.cumulative_pass_nr();
    let at = ctx.data_mut(|d| {
        let s = d.get_temp_mut_or_insert_with(Id::NULL.with("rivet-glow-since"), || Since { on, at: now, pass });
        // Pointed at again after a pass away: it comes up again.
        if s.on != on || s.pass + 1 < pass {
            *s = Since { on, at: now, pass };
        }
        s.pass = pass;
        s.at
    });
    let t = ((now - at) / FADE).clamp(0.0, 1.0) as f32;
    if t < 1.0 {
        ctx.request_repaint();
    }
    t * (2.0 - t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_role_glows_in_its_own_color_and_ordinary_buttons_dont() {
        let ctx = egui::Context::default();
        let v = egui::Visuals::dark();
        let s = crate::theme::status(&ctx);
        assert_eq!(Role::Plain.color(&ctx, &v), None);
        assert_eq!(Role::Primary.color(&ctx, &v), Some(v.selection.bg_fill.to_opaque()));
        assert_eq!(Role::Confirm.color(&ctx, &v), Some(s.success));
        assert_eq!(Role::Danger.color(&ctx, &v), Some(s.danger));
    }

    #[test]
    fn a_role_comes_from_the_button_not_its_row() {
        let ctx = egui::Context::default();
        let style = ctx.global_style();
        let mut found = Vec::new();
        let mut out = ctx.run_ui(Default::default(), |ui| {
            let role = |t, r| crate::widgets::with_role(ui, egui::Button::new(t), r);
            for b in [role("a", Role::Plain), role("b", Role::Danger), role("c", Role::Confirm), role("d", Role::Primary)] {
                let classes = b.classes().clone();
                found.push(Role::of(&StyleArgs { classes: &classes, state: WidgetState::Hovered, stack: ui.stack(), style: &style, ctx: ui.ctx() }));
            }
        });
        out.textures_delta.clear();
        assert_eq!(found, [Role::Plain, Role::Danger, Role::Confirm, Role::Primary]);
    }

    #[test]
    fn the_glow_is_a_soft_halo_with_no_offset() {
        let h = shadow(Color32::from_rgb(0x35, 0x84, 0xe4), 0.5);
        assert_eq!((h.offset, h.blur, h.spread), ([0, 0], BLUR, SPREAD));
        assert!(h.color.a() > 100 && h.color.a() < 140);
        assert_eq!(shadow(Color32::RED, 2.0).color, Color32::RED);
    }
}
