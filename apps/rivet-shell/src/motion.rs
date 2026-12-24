//! Popups and notification cards on their way in and out, as the Settings' style says: the
//! card's picture is drawn once and then moved (`rivet_kit::motion`). Closing keeps the surface
//! with its last picture until it has gone, taking no clicks or keys meanwhile. Only the shell's
//! part of it: surfaces and their frames.

use std::time::{Duration, Instant};

use eframe::egui::Color32;
pub use rivet_kit::motion::Card;
use rivet_kit::motion::{Bounce, Move, SHADOW, Side, compose, seconds};
use smithay_client_toolkit::shell::WaylandSurface;
use smithay_client_toolkit::shell::wlr_layer::{KeyboardInteractivity, LayerSurface};
use smithay_client_toolkit::shm::slot::SlotPool;
use wayland_client::protocol::{wl_shm, wl_surface};

use super::{Kind, Shell, Surf, set_input};
use crate::config::{Edge, NotePlace, Settings};
use crate::ui::{Popup, PopupKind};

/// Whether a popup moves: not the boards and the password dialog, which fill the screen, nor an
/// app's menus, which follow the pointer along the menu bar.
pub fn moves(kind: &PopupKind) -> bool {
    !matches!(kind, PopupKind::Hud { .. } | PopupKind::WidgetEdit | PopupKind::Auth { .. } | PopupKind::AppMenu { .. })
}

fn bytes(c: Color32) -> [u8; 3] {
    [c.b(), c.g(), c.r()]
}

fn side(edge: Edge) -> Side {
    match edge {
        Edge::Top => Side::Top,
        Edge::Bottom => Side::Bottom,
        Edge::Left => Side::Left,
        Edge::Right => Side::Right,
    }
}

/// A popup's card in its surface's pixels, springing from what opened it.
pub fn popup_card(p: &Popup, width: u32, scale: i32, accent: Color32) -> Option<Card> {
    let (r, edge) = p.card?;
    let k = scale as f32;
    let rect = [r.left() * k, r.top() * k, r.right() * k, r.bottom() * k];
    // The dock's menus are placed from the screen's middle.
    let from_middle = p.from.is_none() && matches!(p.kind, PopupKind::DockMenu { .. } | PopupKind::Downloads | PopupKind::TrashMenu { .. });
    let along = if from_middle { width as f32 / 2.0 + p.anchor_x * k } else { p.anchor_x * k };
    let along = |lo: f32, hi: f32| if along.is_nan() || p.from.is_none() && !from_middle { (lo + hi) / 2.0 } else { along.clamp(lo, hi) };
    let origin = match edge {
        _ if from_middle => [along(rect[0], rect[2]), rect[3]],
        Edge::Top => [along(rect[0], rect[2]), rect[1]],
        Edge::Bottom => [along(rect[0], rect[2]), rect[3]],
        Edge::Left => [rect[0], along(rect[1], rect[3])],
        Edge::Right => [rect[2], along(rect[1], rect[3])],
    };
    Some(Card { rect, origin, side: if from_middle { Side::Bottom } else { side(edge) }, joined: p.join.is_some(), margin: SHADOW, rest: false, scale: k, walled: false, glow: bytes(accent) })
}

/// The notification cards, which are their whole surface, from the corner they sit in; or, with
/// `part`, one card joining those already there (its place and room, in points), which comes
/// in by itself.
pub fn cards_card(s: &Settings, width: u32, height: u32, scale: i32, accent: Color32, part: Option<([f32; 4], f32)>) -> Card {
    let (w, h) = (width as f32, height as f32);
    let bottom = match s.note_place {
        NotePlace::ByPanel => s.panels.first().is_some_and(|p| p.edge == Edge::Bottom),
        NotePlace::BottomLeft | NotePlace::BottomRight => true,
        _ => false,
    };
    let left = matches!(s.note_place, NotePlace::TopLeft | NotePlace::BottomLeft);
    let corner = if left { 0.0 } else { w };
    let k = scale as f32;
    if let Some((r, margin)) = part {
        let rect = r.map(|v| v * k);
        return Card { rect, origin: [corner, rect[1]], side: Side::Top, joined: false, margin, rest: true, scale: k, walled: true, glow: bytes(accent) };
    }
    let origin = [corner, if bottom { h } else { 0.0 }];
    Card { rect: [0.0, 0.0, w, h], origin, side: if bottom { Side::Bottom } else { Side::Top }, joined: false, margin: SHADOW, rest: false, scale: k, walled: true, glow: bytes(accent) }
}

/// A card on its way in.
pub struct Opening {
    how: Move,
    /// A notification card joining others: where it is among them (`cc::card_place`).
    pub part: Option<([f32; 4], f32)>,
    at: Option<Instant>,
    /// Frames laid out so far: the first may only be finding its sizes.
    laid: u8,
}

impl Opening {
    pub fn new(how: Move) -> Opening {
        Opening { how, part: None, at: None, laid: 0 }
    }

    /// A notification card coming in among those already on screen.
    pub fn joining(how: Move, part: ([f32; 4], f32)) -> Opening {
        Opening { part: Some(part), ..Opening::new(how) }
    }

    /// Laid out: from here only the picture moves.
    pub fn settled(&self) -> bool {
        self.laid >= 2
    }

    fn open(&self) -> f32 {
        self.at.map_or(0.0, |t| t.elapsed().as_secs_f32() / seconds(self.how, false)).min(1.0)
    }

    /// A frame just laid out (`drawn`), shown as far in as it is by now.
    pub fn present(&mut self, out: &mut [u8], drawn: &[u8], w: u32, h: u32, card: &Card) {
        self.laid = self.laid.saturating_add(1);
        self.at.get_or_insert_with(Instant::now);
        compose(out, drawn, w as usize, h as usize, card, self.how, self.open());
    }
}

/// A closed popup or card, going.
pub struct Leaving {
    layer: LayerSurface,
    pool: SlotPool,
    picture: Vec<u8>,
    size: (u32, u32),
    card: Card,
    how: Move,
    at: Instant,
    /// How far in it was when closed.
    from: f32,
    waiting: bool,
}

impl Leaving {
    pub fn is(&self, layer: &LayerSurface) -> bool {
        &self.layer == layer
    }

    /// When the loop should wake for its next frame.
    pub fn due(&self) -> Option<Instant> {
        (!self.waiting).then(|| Instant::now() + Duration::from_millis(16))
    }
}

/// Put a picture composed by `paint` on a layer surface, and ask to hear when it's shown.
fn show(layer: &LayerSurface, pool: &mut SlotPool, size: (u32, u32), qh: &wayland_client::QueueHandle<Shell>, paint: impl FnOnce(&mut [u8])) -> bool {
    let (w, h) = (size.0 as i32, size.1 as i32);
    let Ok((buffer, canvas)) = pool.create_buffer(w, h, w * 4, wl_shm::Format::Argb8888) else { return false };
    paint(canvas);
    let ws = layer.wl_surface();
    ws.damage_buffer(0, 0, w, h);
    ws.frame(qh, ws.clone());
    let sent = buffer.attach_to(ws).is_ok();
    if sent {
        layer.commit();
    }
    sent
}

/// Done coming in: drawn as usual from the next frame.
pub(super) fn finish(surf: &mut Surf) {
    surf.opening = None;
    surf.last.clear();
    surf.marks_over = None;
    surf.shown = None;
    surf.dirty = true;
    surf.repaint_at = None;
}

/// A click, a key or typing: what a surface on its way in jumps to its place for, rather than
/// keep a person waiting.
pub(super) fn wants_now(events: &[eframe::egui::Event]) -> bool {
    use eframe::egui::Event;
    events.iter().any(|e| matches!(e, Event::PointerButton { pressed: true, .. } | Event::Key { pressed: true, .. } | Event::Text(_) | Event::Paste(_) | Event::MouseWheel { .. }))
}

impl Shell {
    /// Whether anything may move: the desktop's animations, and reduced motion.
    pub(super) fn animates(&self) -> bool {
        self.animate && !rivet_look::a11y::reduced_motion()
    }

    /// The way popups and cards move now, if they do.
    pub(super) fn motion(&self) -> Option<Move> {
        self.s.popup_motion.moves(self.s.popup_spring.bounce()).filter(|_| self.animates())
    }

    /// The next frame of a surface on its way in. The last one is drawn as usual again, so the
    /// blur behind comes back.
    pub(super) fn open_frame(&mut self, i: usize) {
        let qh = self.qh.clone();
        let surf = &mut self.surfs[i];
        let (w, h) = surf.physical();
        let done = match (surf.opening.as_ref(), surf.card) {
            (Some(o), Some(card)) if o.open() < 1.0 && surf.last.len() == w as usize * h as usize * 4 => {
                let (p, how, last) = (o.open(), o.how, &surf.last);
                surf.waiting_frame = show(&surf.layer, &mut surf.pool, (w, h), &qh, |out| compose(out, last, w as usize, h as usize, &card, how, p));
                false
            }
            _ => true,
        };
        if done {
            finish(surf);
        } else {
            surf.dirty = false;
            surf.repaint_at = Some(Instant::now() + Duration::from_millis(16));
        }
    }

    /// Take a closed popup's or the cards' surface: on its way out when it moves, keeping its
    /// screen state for the next popup either way.
    pub(super) fn retire(&mut self, mut s: Surf, how: Option<Move>) {
        let popup = s.kind == Kind::Popup;
        let (w, h) = s.physical();
        if let (Some(how), Some(card)) = (how, s.card)
            && s.last.len() == w as usize * h as usize * 4
            && !s.last.is_empty()
        {
            let mut from = s.opening.as_ref().map_or(1.0, Opening::open);
            // All the cards go together, the one still joining them too.
            let card = if card.rest {
                from = 1.0;
                Card { rect: [0.0, 0.0, w as f32, h as f32], margin: SHADOW, rest: false, ..card }
            } else {
                card
            };
            set_input(&mut s, &self.compositor, Some(Vec::new()));
            s.layer.set_keyboard_interactivity(KeyboardInteractivity::None);
            if let Some(effect) = &s.effect {
                effect.0.set_blur_region(None);
            }
            let Surf { layer, pool, last, ctx, kit, tex, start, .. } = s;
            if popup {
                self.spare = Some((ctx, kit, tex, start));
            }
            layer.commit();
            // Going is the same at every strength, as a wobble run backwards this fast only
            // shakes; one closed on its way in goes back the way it came, so its size doesn't jump.
            let how = if matches!(how, Move::Spring(_)) && from >= 1.0 { Move::Spring(Bounce::Soft) } else { how };
            self.leaving.push(Leaving { layer, pool, picture: last, size: (w, h), card, how, at: Instant::now(), from, waiting: false });
        } else if popup {
            self.spare = Some((s.ctx, s.kit, s.tex, s.start));
        }
    }

    /// The notification cards are all gone.
    pub(super) fn drop_cards(&mut self) {
        let how = self.motion();
        self.cards_ids.clear();
        while let Some(i) = self.surfs.iter().position(|s| s.kind == Kind::Cards) {
            let s = self.surfs.remove(i);
            self.retire(s, how);
        }
    }

    /// Draw the next frame of everything on its way out, and let go of what has gone.
    pub(super) fn leave_frames(&mut self) {
        let qh = self.qh.clone();
        self.leaving.retain_mut(|l| {
            let open = l.from - l.at.elapsed().as_secs_f32() / seconds(l.how, true);
            // A compositor that never says the frame was shown doesn't keep it forever.
            if open <= 0.0 || l.at.elapsed() > Duration::from_secs(1) {
                return false;
            }
            if !l.waiting {
                let (w, h) = (l.size.0 as usize, l.size.1 as usize);
                let (picture, card, how) = (&l.picture, l.card, l.how);
                l.waiting = show(&l.layer, &mut l.pool, l.size, &qh, |out| compose(out, picture, w, h, &card, how, open));
            }
            true
        });
    }

    pub(super) fn leaving_frame_done(&mut self, surface: &wl_surface::WlSurface) {
        for l in self.leaving.iter_mut().filter(|l| l.layer.wl_surface() == surface) {
            l.waiting = false;
        }
    }

    /// Start a light sweep along the panels when one is due, and keep them drawing while it runs.
    /// None on battery, over a full screen window or with reduced motion.
    pub(super) fn sweep(&mut self, now: Instant) {
        // Without UPower, the kernel's files say only charging or not, read as the battery
        // pop-up reads them.
        let st = &self.prev_status;
        let on_battery = match &st.power {
            Some(b) => b.charge == crate::upower::Charge::Discharging,
            None => st.battery.is_some_and(|(_, charging)| !charging),
        };
        if !(self.s.bar_light && self.s.bar_sweep) || !self.animates() || on_battery || self.prev_status.fullscreen {
            self.sweep_next = self.sweep_next.max(now + Duration::from_secs(4));
            return;
        }
        if now >= self.sweep_next {
            self.sweep_next = now + Duration::from_secs_f32(crate::barlight::SWEEP_EVERY);
            self.sweep_at = Some(now);
            self.redraw_kinds(&[Kind::Panel]);
        }
    }
}
