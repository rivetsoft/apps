//! Folding and Expand Selection, from the file's syntax tree (`crate::structure`): the commands,
//! the fold markers beside the line numbers, the marker after a folded line, and keeping the
//! cursor out of folded lines.

use std::collections::HashSet;
use std::time::Duration;

use eframe::egui::{self, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::palette;
use rivet_look::theme::r_sm;

use super::*;
use crate::ops::Sel;

/// A folding or selection command, from a key, a menu, the command list or Vim.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TreeCmd {
    Fold,
    Unfold,
    /// Unfold the line's code when it's folded, else fold it (Vim's za).
    Toggle,
    FoldAll,
    UnfoldAll,
    Expand,
    Shrink,
}

/// The width the fold markers take in the gutter.
pub(crate) const MARKER_W: f32 = 14.0;

impl Tab {
    /// Carry out a folding or selection command on the cursor in text box `id`.
    pub(crate) fn tree_cmd(&mut self, ctx: &egui::Context, id: egui::Id, cmd: TreeCmd) {
        let (name, pick) = (self.name(), self.lang);
        let sel = editing::primary(ctx, id);
        let s = &mut self.structure;
        // The code may have just changed: its new folds are a few milliseconds away.
        let _ = s.wait(&self.text, &name, pick, ctx, Duration::from_millis(400));
        match cmd {
            TreeCmd::Fold => s.fold_at(&self.text, sel.head),
            TreeCmd::Unfold => s.unfold_at(&self.text, sel.head),
            TreeCmd::Toggle => {
                let before = s.folded.len();
                s.unfold_at(&self.text, sel.head);
                if s.folded.len() == before {
                    s.fold_at(&self.text, sel.head);
                }
            }
            TreeCmd::FoldAll => s.fold_all(&self.text),
            TreeCmd::UnfoldAll => s.unfold_all(),
            TreeCmd::Expand | TreeCmd::Shrink => {
                let next = if cmd == TreeCmd::Expand { s.expand(&self.text, &name, pick, ctx, sel) } else { s.shrink(sel) };
                if let Some(next) = next {
                    editing::set_primary(ctx, id, next);
                    self.sels.clear();
                }
                return;
            }
        }
        // A cursor in what was just folded goes to the end of the line it hangs from.
        if let Some(r) = s.hidden().into_iter().find(|r| r.contains(&sel.head)) {
            let c = r.start.saturating_sub(1);
            editing::set_primary(ctx, id, Sel::caret(c));
            s.caret = c;
        }
    }
}

impl Tab {
    /// Checks: fold `fold` ("all", or lines from 1) and take `expand` Expand Selection steps,
    /// once the tree is in.
    pub(crate) fn tree_script(&mut self, ctx: &egui::Context, id: egui::Id, fold: &str, expand: usize) {
        let (name, pick) = (self.name(), self.lang);
        let _ = self.structure.wait(&self.text, &name, pick, ctx, Duration::from_secs(5));
        if fold == "all" {
            self.structure.fold_all(&self.text);
        }
        for n in fold.split(',').filter_map(|x| x.trim().parse::<usize>().ok()) {
            self.structure.toggle(&self.text, n.saturating_sub(1));
        }
        for _ in 0..expand {
            self.tree_cmd(ctx, id, TreeCmd::Expand);
        }
    }
}

/// Where the gutter is and what it shows.
pub(crate) struct Gutter<'a> {
    pub left: f32,
    pub width: f32,
    pub numbers: bool,
    pub folding: bool,
    pub cursor_line: Option<usize>,
    pub font: &'a egui::FontId,
}

/// Draw the line numbers, the cursor's line, the fold markers and the marker after each
/// folded line, for the lines on screen. Returns the line (from 0) whose fold was clicked.
pub(crate) fn paint_gutter(ui: &egui::Ui, out: &egui::text_edit::TextEditOutput, text: &crate::text::Text, s: &crate::structure::Structure, g: &Gutter, id: egui::Id) -> Option<usize> {
    let v = ui.visuals().clone();
    let p = ui.painter();
    let clip = ui.clip_rect();
    let hidden = s.hidden();
    // The lines with folded code under them (also folds inside a folded one, for when it opens).
    let closed: HashSet<usize> = s.folded.iter().map(|r| text.line_col(r.start.saturating_sub(1)).0 - 1).collect();
    // Markers for open folds show while the pointer is over the gutter.
    let hover = ui.ctx().pointer_hover_pos().is_some_and(|pp| clip.contains(pp) && pp.x >= g.left && pp.x < g.left + g.width);
    let marker_x = g.left + g.width - 9.0 - MARKER_W / 2.0 - 3.0;
    let number_x = g.left + g.width - 14.0 - if g.folding { MARKER_W } else { 0.0 };
    let mut clicked = None;
    let (mut n, mut first, mut ch, mut fi, mut hi) = (0usize, true, 0usize, 0usize, 0usize);
    for row in &out.galley.rows {
        let top = out.galley_pos.y + row.pos.y;
        if top > clip.bottom() {
            break;
        }
        let h = row.rect().height();
        // Folded lines have no height: nothing to draw beside them.
        let shown = h > 0.5 && top + h >= clip.top();
        if first && shown {
            let y = top + h / 2.0;
            let on = g.cursor_line == Some(n);
            if g.numbers {
                let col = if on { v.text_color() } else { v.weak_text_color().gamma_multiply(0.7) };
                p.text(Pos2::new(number_x, y), egui::Align2::RIGHT_CENTER, (n + 1).to_string(), g.font.clone(), col);
                if on {
                    p.rect_filled(Rect::from_min_max(Pos2::new(g.left, top), Pos2::new(clip.right(), top + h)), 0.0, v.text_color().gamma_multiply(0.035));
                }
            }
            while fi < s.folds.len() && s.folds[fi].header < n {
                fi += 1;
            }
            if g.folding && s.folds.get(fi).is_some_and(|f| f.header == n) {
                let folded = closed.contains(&n);
                let r = Rect::from_center_size(Pos2::new(marker_x, y), Vec2::new(MARKER_W, h.min(18.0)));
                let resp = ui.interact(r, id.with(("fold", n)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand).role(Role::Button, if folded { "Unfold" } else { "Fold" });
                if folded || hover {
                    let col = if resp.hovered() || folded { v.text_color() } else { v.weak_text_color() };
                    let c = r.center();
                    let pts = if folded { vec![c + Vec2::new(-2.0, -4.0), c + Vec2::new(-2.0, 4.0), c + Vec2::new(3.0, 0.0)] } else { vec![c + Vec2::new(-4.0, -2.0), c + Vec2::new(4.0, -2.0), c + Vec2::new(0.0, 3.0)] };
                    p.add(Shape::convex_polygon(pts, col, Stroke::NONE));
                }
                if resp.clicked() {
                    clicked = Some(n);
                }
            }
        }
        ch += row.char_count_including_newline().0;
        if row.ends_with_newline && h > 0.5 {
            while hi < hidden.len() && hidden[hi].start < ch {
                hi += 1;
            }
            // The marker after a folded line: a click opens it.
            if shown && hidden.get(hi).is_some_and(|r| r.start == ch) {
                let x = out.galley_pos.x + row.rect().right() + 8.0;
                let r = Rect::from_min_size(Pos2::new(x, top + h / 2.0 - 7.0), Vec2::new(24.0, 14.0));
                let resp = ui.interact(r, id.with(("folded", n)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand).role(Role::Button, "Unfold");
                let fill = palette::mix(v.extreme_bg_color, v.text_color(), if resp.hovered() { 0.2 } else { 0.1 });
                p.rect_filled(r, r_sm(), fill);
                for k in [-6.0, 0.0, 6.0] {
                    p.circle_filled(r.center() + Vec2::new(k, 0.0), 1.4, v.weak_text_color());
                }
                if resp.clicked() {
                    clicked = Some(n);
                }
            }
        }
        first = row.ends_with_newline;
        if row.ends_with_newline {
            n += 1;
        }
    }
    clicked
}
