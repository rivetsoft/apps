//! Split panes (Rivet Terminal, Rivet Mail): one arrangement, one look and one set of moves.
//!
//! - **Arranging:** a tab's panes sit in a [`Layout`]: Tall, Fat, Grid, Side by Side, Stacked,
//!   or One at a Time. [`Layout::rects`] says where each pane goes, [`GAP`] apart.
//! - **Moving between them:** [`step`] goes to the next pane or the one before, round the end;
//!   [`swap_with`] says which pane the focused one trades places with.
//! - **Sizing by hand:** [`across`] lays panes side by side by their shares of the width, and
//!   [`dividers`] lets the gaps between them be dragged to change those shares (a double-click
//!   evens them out).
//! - **Look:** each pane is a card. With several, the focused one has a quiet accent edge and the
//!   others are dimmed ([`edge`]); in Retro every card is outlined, the focused one in the accent.
//!
//! The app keeps its own panes (a terminal, a mailbox) and draws each in the rect it's given.

use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Vec2};

use crate::glyphs::Glyph;
use crate::theme::{r_button, r_lg, retro_line};

/// Space between panes.
pub const GAP: f32 = 8.0;

/// How a tab's panes are arranged.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Layout {
    /// The first pane on the left, the others stacked on the right.
    #[default]
    Tall,
    /// The first pane on top, the others side by side below.
    Fat,
    Grid,
    SideBySide,
    Stacked,
    /// Only the focused pane (the others keep going).
    One,
}

impl Layout {
    pub const ALL: [Layout; 6] = [Layout::Tall, Layout::Fat, Layout::Grid, Layout::SideBySide, Layout::Stacked, Layout::One];

    pub fn name(self) -> &'static str {
        match self {
            Layout::Tall => rivet_i18n::t!("layout-tall"),
            Layout::Fat => rivet_i18n::t!("layout-fat"),
            Layout::Grid => rivet_i18n::t!("layout-grid"),
            Layout::SideBySide => rivet_i18n::t!("layout-side-by-side"),
            Layout::Stacked => rivet_i18n::t!("layout-stacked"),
            Layout::One => rivet_i18n::t!("layout-one"),
        }
    }

    /// The word kept in a settings file.
    pub fn key(self) -> &'static str {
        match self {
            Layout::Tall => "tall",
            Layout::Fat => "fat",
            Layout::Grid => "grid",
            Layout::SideBySide => "side",
            Layout::Stacked => "stacked",
            Layout::One => "one",
        }
    }

    /// From [`Layout::key`] or [`Layout::name`], any case.
    pub fn parse(s: &str) -> Option<Layout> {
        let s = s.trim();
        Layout::ALL.into_iter().find(|l| l.key().eq_ignore_ascii_case(s) || l.name().eq_ignore_ascii_case(s))
    }

    /// The picture of the layout on a toolbar button.
    pub fn glyph(self) -> Glyph {
        match self {
            Layout::Tall => Glyph::PaneTall,
            Layout::Fat => Glyph::PaneFat,
            Layout::Grid => Glyph::PaneGrid,
            Layout::SideBySide => Glyph::PaneColumns,
            Layout::Stacked => Glyph::PaneRows,
            Layout::One => Glyph::PaneOne,
        }
    }

    pub fn next(self) -> Layout {
        let i = Self::ALL.iter().position(|l| *l == self).unwrap_or(0);
        Self::ALL[(i + 1) % Self::ALL.len()]
    }

    /// Where each of `n` panes goes in `area` (None: hidden), `gap` apart.
    pub fn rects(self, area: Rect, n: usize, focus: usize, gap: f32) -> Vec<Option<Rect>> {
        if n == 0 {
            return Vec::new();
        }
        if n == 1 {
            return vec![Some(area)];
        }
        let split = |r: Rect, parts: usize, across: bool| -> Vec<Rect> {
            let total = if across { r.width() } else { r.height() } - gap * (parts as f32 - 1.0);
            let each = total / parts as f32;
            (0..parts)
                .map(|i| {
                    let start = i as f32 * (each + gap);
                    if across { Rect::from_min_size(Pos2::new(r.left() + start, r.top()), Vec2::new(each, r.height())) } else { Rect::from_min_size(Pos2::new(r.left(), r.top() + start), Vec2::new(r.width(), each)) }
                })
                .collect()
        };
        match self {
            Layout::One => (0..n).map(|i| (i == focus).then_some(area)).collect(),
            Layout::SideBySide => split(area, n, true).into_iter().map(Some).collect(),
            Layout::Stacked => split(area, n, false).into_iter().map(Some).collect(),
            Layout::Tall | Layout::Fat => {
                let across = self == Layout::Tall;
                let halves = split(area, 2, across);
                let mut out = vec![Some(halves[0])];
                out.extend(split(halves[1], n - 1, !across).into_iter().map(Some));
                out
            }
            Layout::Grid => {
                let cols = (n as f32).sqrt().ceil() as usize;
                let rows = n.div_ceil(cols);
                let row_rects = split(area, rows, false);
                let mut out = Vec::new();
                for (r, rr) in row_rects.iter().enumerate() {
                    let in_row = (n - r * cols).min(cols);
                    out.extend(split(*rr, in_row, true).into_iter().map(Some));
                }
                out
            }
        }
    }
}

/// The pane `by` along from `focus` among `n` (1 the next, -1 the one before), round the end.
pub fn step(focus: usize, n: usize, by: i32) -> usize {
    ((focus as i32 + by).rem_euclid(n.max(1) as i32)) as usize
}

/// The pane the focused one trades places with when moved `by` (1 later, -1 earlier), if any:
/// moving never wraps round.
pub fn swap_with(focus: usize, n: usize, by: i32) -> Option<usize> {
    let to = focus as i32 + by;
    (0..n as i32).contains(&to).then_some(to as usize)
}

/// Panes side by side in `area`, each as wide as its share of the room left after the gaps.
pub fn across(area: Rect, shares: &[f32], gap: f32) -> Vec<Rect> {
    let n = shares.len();
    if n == 0 {
        return Vec::new();
    }
    let room = (area.width() - gap * (n as f32 - 1.0)).max(0.0);
    let total: f32 = shares.iter().sum::<f32>().max(f32::EPSILON);
    let mut x = area.left();
    shares
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let w = if i + 1 == n { area.right() - x } else { room * s / total };
            let r = Rect::from_min_size(Pos2::new(x, area.top()), Vec2::new(w.max(0.0), area.height()));
            x += w + gap;
            r
        })
        .collect()
}

/// `n` even shares.
pub fn even(n: usize) -> Vec<f32> {
    vec![1.0 / n.max(1) as f32; n]
}

/// Move the edge between pane `at` and the next by `by` (a share of the width), keeping each
/// of the two at least `least`.
pub fn resize(shares: &mut [f32], at: usize, by: f32, least: f32) {
    if at + 1 >= shares.len() {
        return;
    }
    let (lo, hi) = (least - shares[at], shares[at + 1] - least);
    if lo > hi {
        return;
    }
    let by = by.clamp(lo, hi);
    shares[at] += by;
    shares[at + 1] -= by;
}

/// Panes side by side whose gaps drag to resize them: `shares` are evened out when they don't
/// match `n`, follow a drag of a gap, and are evened again by double-clicking one. Returns where
/// each pane goes. No pane gets narrower than `least` points.
pub fn dividers(ui: &mut egui::Ui, id: egui::Id, area: Rect, n: usize, shares: &mut Vec<f32>, gap: f32, least: f32) -> Vec<Rect> {
    if shares.len() != n {
        *shares = even(n);
    }
    let room = (area.width() - gap * (n as f32 - 1.0)).max(1.0);
    let rects = across(area, shares, gap);
    for i in 0..n.saturating_sub(1) {
        let r = Rect::from_x_y_ranges(rects[i].right()..=rects[i + 1].left(), area.y_range());
        // Wide enough for a finger where there is a touchscreen.
        let grab = r.expand2(egui::Vec2::new(crate::touch::grow(ui.ctx(), r.width()), 0.0));
        let resp = ui.interact(grab, id.with(("divider", i)), egui::Sense::click_and_drag()).on_hover_cursor(egui::CursorIcon::ResizeHorizontal);
        if resp.double_clicked() {
            *shares = even(n);
        } else if resp.dragged() {
            resize(shares, i, resp.drag_delta().x / room, (least / room).min(0.5 / n as f32));
        }
        if resp.hovered() || resp.dragged() {
            let v = ui.visuals();
            ui.painter().vline(r.center().x, area.y_range().shrink(area.height() * 0.3), Stroke::new(2.0, v.widgets.hovered.fg_stroke.color.gamma_multiply(0.5)));
        }
    }
    across(area, shares, gap)
}

/// A pane's corner: Retro is hard-edged, so panes take the button's 4 px corner.
pub fn radius(ctx: &egui::Context) -> u8 {
    if crate::style::retro(ctx) { r_button() } else { r_lg() }
}

/// A pane's edge, drawn over it once its contents are: with several panes (`many`), the focused
/// one has a quiet accent edge and the others are dimmed. Retro outlines every pane, the focused
/// one in the accent, and dims none.
pub fn edge(p: &egui::Painter, r: Rect, v: &egui::Visuals, accent: Color32, retro: bool, focused: bool, many: bool) {
    if retro {
        let line = if many && focused { accent } else { retro_line(v) };
        p.rect_stroke(r, r_button(), Stroke::new(1.5, line), egui::StrokeKind::Inside);
    } else if many {
        if focused {
            p.rect_stroke(r, r_lg(), Stroke::new(1.5, accent.gamma_multiply(0.75)), egui::StrokeKind::Inside);
        } else {
            p.rect_filled(r, r_lg(), v.panel_fill.gamma_multiply(0.18));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layouts_place_every_pane() {
        let area = Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 600.0));
        for l in Layout::ALL {
            for n in 1..=5 {
                let r = l.rects(area, n, 0, GAP);
                assert_eq!(r.len(), n);
                let shown = r.iter().flatten().count();
                assert_eq!(shown, if l == Layout::One { 1 } else { n }, "{l:?} {n}");
                for x in r.iter().flatten() {
                    assert!(area.expand(0.5).contains_rect(*x), "{l:?} {n} {x:?}");
                }
            }
            assert_eq!(Layout::parse(l.key()), Some(l));
            assert_eq!(Layout::parse(l.name()), Some(l));
        }
        let r = Layout::Tall.rects(area, 3, 0, GAP);
        assert!(r[0].unwrap().width() < 500.0 && r[1].unwrap().left() > 500.0);
        let r = Layout::Stacked.rects(area, 2, 0, GAP);
        assert!(r[0].unwrap().bottom() < r[1].unwrap().top());
        assert_eq!(Layout::One.next(), Layout::Tall);
    }

    #[test]
    fn panes_side_by_side_follow_their_shares() {
        let area = Rect::from_min_size(Pos2::ZERO, Vec2::new(1008.0, 600.0));
        let r = across(area, &even(2), GAP);
        assert_eq!((r[0].width(), r[1].left(), r[1].right()), (500.0, 508.0, 1008.0));
        let mut s = even(2);
        resize(&mut s, 0, 0.2, 0.1);
        let r = across(area, &s, GAP);
        assert_eq!(r[0].width(), 700.0);
        resize(&mut s, 0, 0.5, 0.1);
        assert!((s[1] - 0.1).abs() < 1e-6, "{s:?}");
        resize(&mut s, 1, 0.1, 0.1);
        assert!((s.iter().sum::<f32>() - 1.0).abs() < 1e-6);
        assert!(across(area, &[], GAP).is_empty());
    }

    #[test]
    fn moving_between_panes() {
        assert_eq!(step(2, 3, 1), 0);
        assert_eq!(step(0, 3, -1), 2);
        assert_eq!(step(0, 0, 1), 0);
        assert_eq!(swap_with(0, 3, -1), None);
        assert_eq!(swap_with(0, 3, 1), Some(1));
        assert_eq!(swap_with(2, 3, 1), None);
    }
}
