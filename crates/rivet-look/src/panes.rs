//! Split panes (Rivet Terminal, Rivet Mail): one arrangement, one look and one set of moves.
//!
//! - **Arranging:** a tab's panes sit in a [`Layout`]: Tall, Fat, Grid, Side by Side, Stacked,
//!   or One at a Time. [`Layout::rects`] says where each pane goes, [`GAP`] apart.
//! - **Moving between them:** [`step`] goes to the next pane or the one before, round the end;
//!   [`swap_with`] says which pane the focused one trades places with.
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
            Layout::Tall => "Tall",
            Layout::Fat => "Fat",
            Layout::Grid => "Grid",
            Layout::SideBySide => "Side by Side",
            Layout::Stacked => "Stacked",
            Layout::One => "One at a Time",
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
    fn moving_between_panes() {
        assert_eq!(step(2, 3, 1), 0);
        assert_eq!(step(0, 3, -1), 2);
        assert_eq!(step(0, 0, 1), 0);
        assert_eq!(swap_with(0, 3, -1), None);
        assert_eq!(swap_with(0, 3, 1), Some(1));
        assert_eq!(swap_with(2, 3, 1), None);
    }
}
