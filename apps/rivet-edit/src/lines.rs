//! How the editor lays out a file: a line at a time, and only the lines near the screen.
//!
//! Laying out every line of a large file takes most of a second, so each line here is laid out
//! on its own: the lines on screen and a screen above and below them properly, in their colors,
//! and every other line as a stand-in of the same size with nothing to draw. Scrolling lays out
//! the lines coming into view, and an edit lays out again only the lines it changed. The text
//! view (`gui/view.rs`) draws the lines on screen and finds characters by where each line's top
//! is, so nothing it does goes through the whole file.
//!
//! Colors follow the same rule. A language tree-sitter knows is colored from the tab's syntax
//! tree (`structure.rs`, kept up to date on another thread), only for the lines near the
//! screen, and those again whenever a newer tree arrives. Until it does, an edit keeps the
//! colors it had, moved along. Other files get the shared highlighter's colors, worked out on
//! another thread when they're large.

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::ops::Range;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, mpsc};

use eframe::egui::emath::GuiRounding;
use eframe::egui::epaint::text::{Glyph, PlacedRow, Row};
use eframe::egui::text::{ByteIndex, CCursor, LayoutJob, LayoutSection};
use eframe::egui::{Color32, FontId, Galley, Pos2, Rect, TextFormat, Ui, Vec2};
use rivet_look::highlight::Colors;
use tree_sitter::Tree;

use crate::syntax::{self, Lang, Pick};
use crate::text::{Change, Text};

/// Files up to this size are colored as they're edited, on the window's thread (they take a few
/// milliseconds); larger ones on another thread.
const SYNC_HIGHLIGHT: usize = 32 * 1024;

/// A line's colors: each run goes up to byte `end` of the line.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Run {
    end: u32,
    color: Color32,
    italic: bool,
}

#[derive(Clone, Default)]
struct Line {
    bytes: usize,
    chars: usize,
    /// None until it's colored (it's shown plain until then).
    runs: Option<Vec<Run>>,
    /// The tree or highlighter pass the colors came from (an edit number); 0 for colors moved
    /// along with an edit.
    from: u64,
    /// Inside folded code: it takes no space.
    hidden: bool,
    /// Laid out properly (`real`) or as a stand-in.
    galley: Option<Arc<Galley>>,
    real: bool,
}

/// Where a file's colors come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum Source {
    #[default]
    Plain,
    Tree(Lang),
    Highlighter,
}

impl Source {
    fn of(text: &str, name: &str, pick: Pick) -> Source {
        if pick == Pick::Plain || text.len() > syntax::MAX_HIGHLIGHT {
            return Source::Plain;
        }
        match pick {
            Pick::Lang(l) => Source::Tree(l),
            _ => syntax::detect(name, text).map_or(Source::Highlighter, Source::Tree),
        }
    }
}

/// What stand-ins are made of: an empty row and galley, a glyph, the height of a row and the
/// width of each ASCII character, all from laying out one character in the file's font.
struct Metrics {
    galley: Galley,
    row: Row,
    glyph: Glyph,
    height: f32,
    ascii: [f32; 128],
}

/// A thread running the shared highlighter over the whole text; dropping it stops the thread.
struct Worker {
    generation: u64,
    done: mpsc::Receiver<LayoutJob>,
    cancel: Arc<AtomicUsize>,
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.cancel.store(1, Ordering::Relaxed);
    }
}

/// A tab's laid-out text, kept from frame to frame.
#[derive(Default)]
pub struct Cache {
    /// The file name, language, colors and font it was laid out with.
    style: u64,
    /// The edit of the text it was laid out for (`crate::text::Text::generation`).
    generation: u64,
    wrap: f32,
    pixels_per_point: f32,
    /// How full egui's glyph atlas was. It only fills up until egui starts it over, which
    /// leaves the laid-out lines pointing at glyphs that are no longer there.
    atlas_fill: f32,
    lines: Vec<Line>,
    /// The byte and the character each line starts at.
    starts: Vec<usize>,
    cstarts: Vec<usize>,
    /// The top of each line, and the bottom of the last; empty until every line has a galley.
    tops: Vec<f32>,
    /// The widest line.
    width: f32,
    /// Folded lines (character ranges, in order), and whether any line is in one.
    hidden: Vec<Range<usize>>,
    any_hidden: bool,
    source: Source,
    /// The edit the newest colors are for: lines colored from anything else are colored again
    /// when they come near the screen.
    colors_from: u64,
    /// A small file's tree, parsed here until the tab's own is ready.
    small_tree: Option<(u64, Tree)>,
    worker: Option<Worker>,
    /// The lines laid out properly and colored from the newest colors.
    ready: Range<usize>,
    /// Every line laid out properly is in here; those far from the screen go back to stand-ins.
    span: Range<usize>,
    metrics: Option<Metrics>,
    /// Stand-ins for lines of each length (and folded or not), shared by every such line.
    shared: HashMap<(usize, bool), Arc<Galley>>,
}

impl Cache {
    /// Lay out `text` (of a file called `name`) in `font` for the part of it on screen, `view`
    /// (from the text's top), wrapped at `wrap_width`. `line_height` is the space each line
    /// takes, as a multiple of the font's own. The `hidden` characters (folded lines, in order)
    /// take no space. `tree` is the tab's newest syntax tree with the edit it was parsed from.
    #[allow(clippy::too_many_arguments)]
    pub fn update(&mut self, ui: &Ui, text: &Text, name: &str, pick: Pick, colors: &Colors, font: &FontId, line_height: f32, wrap_width: f32, hidden: &[Range<usize>], view: Range<f32>, tree: Option<(u64, &Tree)>) {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        name.hash(&mut h);
        pick.hash(&mut h);
        font.hash(&mut h);
        line_height.to_bits().hash(&mut h);
        colors.hash(&mut h);
        let style = h.finish();
        let pixels_per_point = ui.ctx().pixels_per_point();
        let atlas_fill = ui.fonts_mut(|f| f.font_atlas_fill_ratio());
        let generation = text.generation();
        let change = text.take_layout_change();
        let mut changed = false;
        if self.style != style || self.lines.is_empty() || (self.generation != generation && change.is_none()) {
            *self = Cache { style, ..Default::default() };
            self.split(text);
            changed = true;
        } else if self.generation != generation
            && let Some(c) = change
        {
            self.edit(text, c, colors.text);
            changed = true;
        }
        self.generation = generation;
        if changed {
            let source = Source::of(text, name, pick);
            if source != self.source {
                self.source = source;
                self.worker = None;
                self.colors_from = 0;
                for l in &mut self.lines {
                    (l.runs, l.from, l.real) = (None, 0, false);
                }
            }
        }
        if self.wrap != wrap_width || self.pixels_per_point != pixels_per_point {
            (self.wrap, self.pixels_per_point, self.metrics) = (wrap_width, pixels_per_point, None);
            self.shared.clear();
            self.forget_layout();
        }
        if atlas_fill < self.atlas_fill {
            self.forget_layout();
        }
        if self.hidden != hidden {
            self.hidden = hidden.to_vec();
            changed = true;
        }
        if changed && (self.any_hidden || !self.hidden.is_empty()) {
            self.mark_hidden();
        }
        if self.update_colors(ui, text, tree, name, pick, colors, font) {
            self.ready = 0..0;
        }
        let height = self.metrics.get_or_insert_with(|| metrics(ui, font, line_height)).height;
        if self.tops.len() != self.lines.len() + 1 {
            self.place_all();
        }
        // The lines on screen, and those half a screen either side, must be ready; when they
        // aren't, the lines a screen either side are made so.
        let (a, b) = self.visible(&view, height);
        let half = (b - a) / 2 + 1;
        let near = a.saturating_sub(half)..(b + half).min(self.lines.len());
        if self.ready.start <= near.start && near.end <= self.ready.end {
            return;
        }
        let want = a.saturating_sub(b - a + 1)..(b + (b - a) + 1).min(self.lines.len());
        self.color(text, want.clone(), tree, colors);
        let row = (line_height > 1.0).then(|| (ui.fonts_mut(|f| f.row_height(font)) * line_height).round());
        for k in want.clone() {
            let l = &self.lines[k];
            if l.real || l.hidden || l.bytes == 0 {
                continue;
            }
            let s = self.starts[k];
            let galley = laid_out(ui, &text[s..s + l.bytes], l.runs.as_deref(), font, colors.text, row, wrap_width);
            self.put(k, galley, true);
        }
        // Lines far from the screen go back to stand-ins, so the memory a laid-out line takes is
        // only spent on a few screens of them.
        let span = self.span.start.min(want.start)..self.span.end.max(want.end).min(self.lines.len());
        let keep = a.saturating_sub(4 * (b - a + 1))..b + 4 * (b - a + 1);
        if span.len() > keep.len() {
            for k in span.clone().filter(|k| !keep.contains(k)) {
                if self.lines[k].real {
                    let g = self.stand_in(k);
                    self.put(k, g, false);
                }
            }
            self.span = want.clone();
        } else {
            self.span = span;
        }
        self.ready = want;
        self.atlas_fill = ui.fonts_mut(|f| f.font_atlas_fill_ratio());
    }

    /// Every line to be laid out again, from stand-ins.
    fn forget_layout(&mut self) {
        for l in &mut self.lines {
            (l.galley, l.real) = (None, false);
        }
        self.tops.clear();
        self.ready = 0..0;
    }

    /// A stand-in for line `k`.
    fn stand_in(&mut self, k: usize) -> Arc<Galley> {
        let Some(m) = self.metrics.as_ref() else { unreachable!("the metrics are made before the lines are laid out") };
        let l = &self.lines[k];
        stand_in_for(m, &mut self.shared, self.wrap, l.chars, l.hidden)
    }

    /// Give line `k` its galley, moving the lines under it when its height changed.
    fn put(&mut self, k: usize, g: Arc<Galley>, real: bool) {
        self.width = self.width.max(g.rect.right());
        if self.tops.len() == self.lines.len() + 1 {
            let shift = g.rect.height() - (self.tops[k + 1] - self.tops[k]);
            if shift != 0.0 {
                self.tops[k + 1..].iter_mut().for_each(|t| *t += shift);
            }
        }
        let l = &mut self.lines[k];
        (l.galley, l.real) = (Some(g), real);
    }

    /// Every line without a galley gets a stand-in, and the lines are put one under the other.
    fn place_all(&mut self) {
        self.tops.clear();
        self.tops.reserve(self.lines.len() + 1);
        let (mut y, mut width) = (0.0, 0.0_f32);
        for k in 0..self.lines.len() {
            if self.lines[k].galley.is_none() {
                let g = self.stand_in(k);
                self.lines[k].galley = Some(g);
            }
            let g = self.lines[k].galley.as_ref().map_or(Rect::ZERO, |g| g.rect);
            self.tops.push(y);
            width = width.max(g.right());
            y += g.height();
        }
        self.tops.push(y);
        self.width = width;
    }

    /// Start over on `text`: every line uncolored and not laid out.
    fn split(&mut self, text: &str) {
        self.starts = std::iter::once(0).chain(text.match_indices('\n').map(|(i, _)| i + 1)).collect();
        let mut chars = 0;
        self.cstarts.clear();
        self.lines = self
            .starts
            .iter()
            .enumerate()
            .map(|(k, &s)| {
                let end = self.starts.get(k + 1).map_or(text.len(), |e| e - 1);
                let n = text[s..end].chars().count();
                self.cstarts.push(chars);
                chars += n + 1;
                Line { bytes: end - s, chars: n, ..Default::default() }
            })
            .collect();
    }

    /// Take in an edit (`c`, in characters) that made the text `text`: the lines it touched are
    /// replaced, colored with the colors they had, moved along; the lines before and after it
    /// stay as they were.
    fn edit(&mut self, text: &Text, c: Change, plain: Color32) {
        let old_bytes = self.starts.last().copied().unwrap_or(0) + self.lines.last().map_or(0, |l| l.bytes);
        let new: &str = text;
        // Before `prefix` and after the last `suffix` characters the text is as it was.
        let pre = text.byte_of(c.prefix);
        let new_end = text.byte_of(c.new_len - c.suffix);
        let old_end = old_bytes - (new.len() - new_end);
        let delta = new.len() as isize - old_bytes as isize;
        let cdelta = c.new_len as isize - c.old_len as isize;
        // The first line the edit touches, and the first after it whose line break before it
        // is untouched too.
        let first = self.starts.partition_point(|&s| s <= pre) - 1;
        let after = self.starts.partition_point(|&s| s <= old_end);
        let from = self.starts[first];
        let new_to = match self.starts.get(after) {
            Some(&s) => (s as isize + delta) as usize - 1,
            None => new.len(),
        };
        // The colors the touched lines had, moved along: what's before the edit stays, what's
        // after it moves by the change in length, and what was put in takes the color of the
        // character before it.
        let mut spans: Vec<(Range<usize>, Color32, bool)> = Vec::new();
        let mut typed = (plain, false);
        for (k, l) in self.lines[first..after].iter().enumerate() {
            let at = self.starts[first + k];
            let mut end = 0;
            for r in l.runs.iter().flatten() {
                let e = (r.end as usize).min(l.bytes);
                if e > end {
                    let (s, e2) = (at + end, at + e);
                    if s < pre {
                        spans.push((s..e2.min(pre), r.color, r.italic));
                        typed = (r.color, r.italic);
                    }
                    if e2 > old_end {
                        let s = s.max(old_end);
                        spans.push(((s as isize + delta) as usize..(e2 as isize + delta) as usize, r.color, r.italic));
                    }
                    end = e;
                }
            }
        }
        spans.push((pre..new_end, typed.0, typed.1));
        spans.sort_by_key(|s| s.0.start);
        let mut starts = Vec::new();
        let mut cstarts = Vec::new();
        let mut lines = Vec::new();
        let (mut s, mut cs) = (from, self.cstarts[first]);
        for piece in new[from..new_to].split('\n') {
            let n = piece.chars().count();
            starts.push(s);
            cstarts.push(cs);
            lines.push(Line { bytes: piece.len(), chars: n, ..Default::default() });
            s += piece.len() + 1;
            cs += n + 1;
        }
        let ranges: Vec<Range<usize>> = starts.iter().zip(&lines).map(|(&s, l)| s..s + l.bytes).collect();
        for (l, runs) in lines.iter_mut().zip(runs_of(&spans, &ranges, plain)) {
            l.runs = Some(runs);
        }
        let added = lines.len();
        self.lines.splice(first..after, lines);
        let tail: Vec<usize> = self.starts[after..].iter().map(|&s| (s as isize + delta) as usize).collect();
        self.starts.truncate(first);
        self.starts.extend(starts);
        self.starts.extend(tail);
        let tail: Vec<usize> = self.cstarts[after..].iter().map(|&s| (s as isize + cdelta) as usize).collect();
        self.cstarts.truncate(first);
        self.cstarts.extend(cstarts);
        self.cstarts.extend(tail);
        // The new lines get stand-ins, and the lines under them move by the change in height.
        if self.tops.len() == self.lines.len() - added + (after - first) + 1 && self.metrics.is_some() {
            let top = self.tops[first];
            let mut tops = Vec::with_capacity(added);
            let mut y = top;
            for k in first..first + added {
                let g = self.stand_in(k);
                tops.push(y);
                y += g.rect.height();
                self.width = self.width.max(g.rect.right());
                self.lines[k].galley = Some(g);
            }
            let shift = (y - top) - (self.tops[after] - top);
            let tail: Vec<f32> = self.tops[after..].iter().map(|t| t + shift).collect();
            self.tops.truncate(first);
            self.tops.extend(tops);
            self.tops.extend(tail);
        } else {
            self.tops.clear();
        }
        // Lines laid out properly after the edit moved with it.
        let end = if self.span.end > after { self.span.end + added - (after - first) } else { self.span.end.max(first + added) };
        self.span = self.span.start.min(first)..end.min(self.lines.len());
        self.ready = 0..0;
    }

    /// The lines (from 0) with some part between `y.start` and `y.end` from the text's top.
    pub fn lines_in(&self, y: Range<f32>) -> Range<usize> {
        let n = self.lines.len();
        if self.tops.len() != n + 1 {
            return 0..0;
        }
        let a = self.tops.partition_point(|&t| t <= y.start).saturating_sub(1).min(n);
        let b = self.tops.partition_point(|&t| t < y.end).min(n);
        a..b.max(a)
    }

    pub fn line_count(&self) -> usize {
        self.lines.len()
    }

    /// The top of line `k` (from 0) from the text's top, and its galley.
    pub fn line(&self, k: usize) -> Option<(f32, &Arc<Galley>)> {
        Some((*self.tops.get(k)?, self.lines.get(k)?.galley.as_ref()?))
    }

    /// The character line `k` starts at.
    pub fn line_start(&self, k: usize) -> usize {
        self.cstarts.get(k).copied().unwrap_or(0)
    }

    /// The characters in the text, line breaks included.
    pub fn char_count(&self) -> usize {
        self.cstarts.last().copied().unwrap_or(0) + self.lines.last().map_or(0, |l| l.chars)
    }

    /// The line character `c` is in.
    pub fn line_of(&self, c: usize) -> usize {
        self.cstarts.partition_point(|&s| s <= c).max(1) - 1
    }

    /// How much room the text takes.
    pub fn size(&self) -> Vec2 {
        Vec2::new(self.width, self.tops.last().copied().unwrap_or(0.0))
    }

    /// The height of a row.
    pub fn row_height(&self) -> f32 {
        self.metrics.as_ref().map_or(16.0, |m| m.height)
    }

    /// Where the cursor before character `c` goes, from the text's top left (no height in
    /// folded lines).
    pub fn rect_of(&self, c: usize) -> Rect {
        let k = self.line_of(c);
        let Some((top, g)) = self.line(k) else { return Rect::from_min_size(Pos2::ZERO, Vec2::new(0.0, self.row_height())) };
        let col = c - self.cstarts[k];
        g.pos_from_cursor(CCursor::new(col.min(self.lines[k].chars))).translate(Vec2::new(0.0, top))
    }

    /// The character nearest to `p` (from the text's top left).
    pub fn char_at(&self, p: Vec2) -> usize {
        let n = self.lines.len();
        if self.tops.len() != n + 1 || n == 0 {
            return 0;
        }
        // The last line that starts at or above it: under a folded line's first line, that's
        // the line after the folded ones, which start where it does.
        let k = self.tops[..n].partition_point(|&t| t <= p.y).max(1) - 1;
        let Some((top, g)) = self.line(k) else { return self.cstarts[k] };
        let col = g.cursor_from_pos(Vec2::new(p.x, (p.y - top).max(0.0))).index.0;
        self.cstarts[k] + col.min(self.lines[k].chars)
    }

    /// The first and last character of the row character `c` is on (a line, or the part of a
    /// wrapped line on one row).
    pub fn row_of(&self, c: usize) -> Range<usize> {
        let k = self.line_of(c);
        let start = self.line_start(k);
        let Some(l) = self.lines.get(k) else { return c..c };
        let Some(g) = l.galley.as_ref() else { return start..start + l.chars };
        let col = c - start;
        let mut at = 0;
        for (i, r) in g.rows.iter().enumerate() {
            let len = r.char_count_excluding_newline().0;
            if col < at + len || i + 1 == g.rows.len() {
                return start + at..start + (at + len).min(l.chars);
            }
            at += len;
        }
        start..start + l.chars
    }

    /// The character a row up or down from `c`, as near as it can be to `x`: the start of the
    /// text above the first row and its end below the last.
    pub fn up_down(&self, c: usize, x: f32, down: bool) -> usize {
        let r = self.rect_of(c);
        let h = self.row_height();
        let y = if down { r.bottom() + h / 2.0 } else { r.top() - h / 2.0 };
        if y < 0.0 {
            return 0;
        }
        if y >= self.size().y {
            return self.cstarts.last().copied().unwrap_or(0) + self.lines.last().map_or(0, |l| l.chars);
        }
        self.char_at(Vec2::new(x, y))
    }

    /// Draw the lines between `clip`'s top and bottom, with the text's top left at `origin`; the
    /// `selected` characters in `selected_color`.
    pub fn paint(&self, painter: &eframe::egui::Painter, origin: Pos2, clip: Rect, color: Color32, selected: Range<usize>, selected_color: Color32) {
        for k in self.lines_in(clip.top() - origin.y..clip.bottom() - origin.y) {
            let l = &self.lines[k];
            let Some(g) = l.galley.as_ref().filter(|g| !l.hidden && g.num_vertices > 0) else { continue };
            let start = self.cstarts[k];
            let (a, b) = (selected.start.max(start), selected.end.min(start + l.chars));
            let g = if a < b { recolored(g, a - start..b - start, selected_color) } else { g.clone() };
            painter.galley(origin + Vec2::new(0.0, self.tops[k]), g, color);
        }
    }

    /// The lines between `y.start` and `y.end` (from the text's top) put together, with the
    /// character the first starts at; for a screen reader.
    pub fn joined(&self, y: Range<f32>) -> Option<(usize, Arc<Galley>)> {
        // The laid-out lines from the first shown on screen up to a fold, so that each character
        // read out is where it is in the text.
        let on = self.lines_in(y);
        let first = on.clone().find(|&k| !self.lines[k].hidden)?;
        let parts: Vec<Arc<Galley>> = (first..on.end).map_while(|k| self.lines[k].galley.clone().filter(|_| self.lines[k].real && !self.lines[k].hidden)).collect();
        if parts.is_empty() {
            return None;
        }
        let job = LayoutJob { text: parts.iter().map(|g| g.text()).collect::<Vec<_>>().join("\n"), ..Default::default() };
        Some((self.cstarts[first], Arc::new(Galley::concat(Arc::new(job), &parts, self.pixels_per_point))))
    }

    /// Take in the newest colors there are for the text as it is: a tree parsed from it, or the
    /// shared highlighter's pass over it. True when they're newer than the lines' colors.
    #[allow(clippy::too_many_arguments)]
    fn update_colors(&mut self, ui: &Ui, text: &str, tree: Option<(u64, &Tree)>, name: &str, pick: Pick, colors: &Colors, font: &FontId) -> bool {
        let generation = self.generation;
        if self.colors_from == generation {
            return false;
        }
        match self.source {
            Source::Plain => {}
            Source::Tree(lang) => {
                // Small files are parsed right here rather than shown plain (on opening) or in
                // the colors they had (after an edit) until the tab's tree is ready.
                let fresh = tree.is_some_and(|(g, _)| g == generation) || self.small_tree.as_ref().is_some_and(|(g, _)| *g == generation);
                if !fresh {
                    if text.len() > SYNC_HIGHLIGHT {
                        return false;
                    }
                    self.small_tree = syntax::parse(text, lang).map(|t| (generation, t));
                }
            }
            Source::Highlighter => {
                let mut pass = None;
                if let Some(w) = &self.worker {
                    match w.done.try_recv() {
                        Ok(job) => {
                            pass = (w.generation == generation).then_some(job);
                            self.worker = None;
                        }
                        Err(mpsc::TryRecvError::Disconnected) => self.worker = None,
                        Err(mpsc::TryRecvError::Empty) => {}
                    }
                }
                if pass.is_none() && text.len() <= SYNC_HIGHLIGHT {
                    pass = Some(syntax::build(text, name, pick, colors, font, None));
                }
                let Some(job) = pass else {
                    // One pass at a time: when it finishes on text that has changed since, the
                    // next starts.
                    if self.worker.is_none() {
                        self.worker = spawn(ui.ctx(), generation, text, name, pick, colors, font);
                    }
                    return false;
                };
                let spans: Vec<(Range<usize>, Color32, bool)> = job.sections.iter().map(|s| (s.byte_range.start.0..s.byte_range.end.0, s.format.color, s.format.italics)).collect();
                let ranges: Vec<Range<usize>> = self.starts.iter().zip(&self.lines).map(|(&s, l)| s..s + l.bytes).collect();
                for (l, runs) in self.lines.iter_mut().zip(runs_of(&spans, &ranges, colors.text)) {
                    if l.runs.as_ref() != Some(&runs) {
                        l.real = false;
                    }
                    (l.runs, l.from) = (Some(runs), generation);
                }
            }
        }
        self.colors_from = generation;
        true
    }

    /// Color the lines in `range` whose colors aren't the newest, from the tree.
    fn color(&mut self, text: &str, range: Range<usize>, tree: Option<(u64, &Tree)>, colors: &Colors) {
        let Source::Tree(lang) = self.source else { return };
        let generation = self.colors_from;
        let tree = match tree {
            Some((g, t)) if g == generation => t,
            _ => match &self.small_tree {
                Some((g, t)) if *g == generation => t,
                _ => return,
            },
        };
        let stale: Vec<usize> = range.filter(|&k| self.lines[k].from != generation).collect();
        let (Some(&a), Some(&b)) = (stale.first(), stale.last()) else { return };
        let bytes = self.starts[a]..self.starts[b] + self.lines[b].bytes;
        let spans: Vec<(Range<usize>, Color32, bool)> = syntax::colored(tree, text, bytes, lang, colors).into_iter().map(|(r, c)| (r, c, false)).collect();
        let ranges: Vec<Range<usize>> = (a..=b).map(|k| self.starts[k]..self.starts[k] + self.lines[k].bytes).collect();
        for (k, runs) in (a..=b).zip(runs_of(&spans, &ranges, colors.text)) {
            let l = &mut self.lines[k];
            if l.runs.as_ref() != Some(&runs) {
                l.real = false;
            }
            (l.runs, l.from) = (Some(runs), generation);
        }
    }

    /// Which lines are folded away, and a new stand-in for each line that went in or out.
    fn mark_hidden(&mut self) {
        let mut chars = 0;
        let mut h = 0;
        self.any_hidden = false;
        for l in &mut self.lines {
            while h < self.hidden.len() && self.hidden[h].end <= chars {
                h += 1;
            }
            let hidden = self.hidden.get(h).is_some_and(|r| r.start <= chars);
            if hidden != l.hidden {
                (l.hidden, l.galley, l.real) = (hidden, None, false);
                self.tops.clear();
                self.ready = 0..0;
            }
            self.any_hidden |= hidden;
            chars += l.chars + 1;
        }
    }

    /// The lines on screen: the first and one past the last.
    fn visible(&self, view: &Range<f32>, _height: f32) -> (usize, usize) {
        let n = self.lines.len();
        let r = self.lines_in(view.clone());
        let a = r.start.min(n.saturating_sub(1));
        (a, r.end.clamp(a + 1, n.max(a + 1)).min(n))
    }
}

/// A line's galley with the characters `cols` in `color`.
fn recolored(g: &Arc<Galley>, cols: Range<usize>, color: Color32) -> Arc<Galley> {
    let mut g = g.clone();
    let galley = Arc::make_mut(&mut g);
    let mut at = 0;
    for placed in &mut galley.rows {
        let n = placed.row.glyphs.len();
        let (a, b) = (cols.start.max(at).min(at + n) - at, cols.end.max(at).min(at + n) - at);
        at += n;
        if a >= b {
            continue;
        }
        let row = Arc::make_mut(&mut placed.row);
        let end = row.visuals.glyph_vertex_range.end;
        let vertex = |i: usize| row.glyphs.get(i).map_or(end, |gl| gl.first_vertex as usize);
        let (first, last) = (vertex(a), vertex(b));
        for v in &mut row.visuals.mesh.vertices[first..last] {
            v.color = color;
        }
    }
    g
}

/// Colored byte ranges (in order, apart) as each line's runs: `ranges` are the lines, in order,
/// in the same bytes. What no span covers is `plain`.
fn runs_of(spans: &[(Range<usize>, Color32, bool)], ranges: &[Range<usize>], plain: Color32) -> Vec<Vec<Run>> {
    let mut i = 0;
    ranges
        .iter()
        .map(|line| {
            let mut runs: Vec<Run> = Vec::new();
            let mut add = |end: usize, color: Color32, italic: bool| match runs.last_mut() {
                Some(r) if r.color == color && r.italic == italic => r.end = end as u32,
                _ => runs.push(Run { end: end as u32, color, italic }),
            };
            while i < spans.len() && spans[i].0.end <= line.start {
                i += 1;
            }
            let mut at = line.start;
            let mut j = i;
            while j < spans.len() && spans[j].0.start < line.end {
                let (r, c, it) = &spans[j];
                let (s, e) = (r.start.max(at), r.end.min(line.end));
                if s > at {
                    add(s - line.start, plain, false);
                }
                if e > s {
                    add(e - line.start, *c, *it);
                    at = e;
                }
                j += 1;
            }
            if at < line.end {
                add(line.end - line.start, plain, false);
            }
            runs
        })
        .collect()
}

fn section(r: Range<usize>, color: Color32, italics: bool, font: &FontId) -> LayoutSection {
    LayoutSection { leading_space: 0.0, byte_range: ByteIndex(r.start)..ByteIndex(r.end), format: TextFormat { font_id: font.clone(), color, italics, ..Default::default() } }
}

/// One line laid out in its colors.
fn laid_out(ui: &Ui, line: &str, runs: Option<&[Run]>, font: &FontId, plain: Color32, row: Option<f32>, wrap: f32) -> Arc<Galley> {
    let mut job = LayoutJob { text: line.to_string(), ..Default::default() };
    job.wrap.max_width = wrap;
    let mut at = 0;
    for r in runs.unwrap_or_default() {
        let end = (r.end as usize).min(line.len());
        if end > at {
            job.sections.push(section(at..end, r.color, r.italic, font));
            at = end;
        }
    }
    if at < line.len() {
        job.sections.push(section(at..line.len(), plain, false, font));
    }
    for s in &mut job.sections {
        s.format.line_height = row;
    }
    ui.fonts_mut(|f| f.layout_job(job))
}

fn metrics(ui: &Ui, font: &FontId, line_height: f32) -> Metrics {
    let row = (line_height > 1.0).then(|| (ui.fonts_mut(|f| f.row_height(font)) * line_height).round());
    let probe = laid_out(ui, "0", None, font, Color32::WHITE, row, f32::INFINITY);
    let mut galley = (*probe).clone();
    let first = galley.rows.first().map(|r| (*r.row).clone());
    let height = first.as_ref().map_or(galley.rect.height(), |r| r.size.y);
    let glyph = first.as_ref().and_then(|r| r.glyphs.first().copied());
    galley.rows.clear();
    let mut ascii = [0.0; 128];
    ui.fonts_mut(|f| {
        for (c, w) in ascii.iter_mut().enumerate() {
            *w = f.glyph_width(font, c as u8 as char);
        }
    });
    let mut row = first.unwrap_or_else(|| unreachable!("a laid-out character has a row"));
    row.glyphs.clear();
    row.visuals = Default::default();
    Metrics { galley, row, glyph: glyph.unwrap_or_else(|| unreachable!("a laid-out character has a glyph")), height, ascii }
}

/// The stand-in every line of its length shares.
fn stand_in_for(m: &Metrics, shared: &mut HashMap<(usize, bool), Arc<Galley>>, wrap: f32, chars: usize, hidden: bool) -> Arc<Galley> {
    let digit = m.ascii[b'0' as usize];
    shared.entry((chars, hidden)).or_insert_with(|| stand_in(m, std::iter::repeat_n((' ', digit), chars), wrap, hidden)).clone()
}

/// A line that isn't laid out: `chars` and their widths one after the other, wrapped by width
/// alone, with nothing to draw. Folded lines take no space at all.
fn stand_in(m: &Metrics, chars: impl Iterator<Item = (char, f32)>, wrap: f32, hidden: bool) -> Arc<Galley> {
    let height = if hidden { 0.0 } else { m.height };
    let mut rows: Vec<PlacedRow> = Vec::new();
    let mut glyphs: Vec<Glyph> = Vec::new();
    let mut x = 0.0;
    let mut widest: f32 = 0.0;
    let finish = |glyphs: Vec<Glyph>, x: f32, rows: &mut Vec<PlacedRow>| {
        let mut row = m.row.clone();
        row.glyphs = glyphs;
        row.size = Vec2::new(x, height).round_ui();
        rows.push(PlacedRow { pos: Pos2::new(0.0, rows.len() as f32 * height), row: Arc::new(row), ends_with_newline: false });
    };
    for (chr, w) in chars {
        let w = if hidden { 0.0 } else { w };
        if x + w > wrap && !glyphs.is_empty() {
            finish(std::mem::take(&mut glyphs), x, &mut rows);
            widest = widest.max(x);
            x = 0.0;
        }
        let mut g = m.glyph;
        (g.chr, g.pos.x, g.advance_width) = (chr, x, w);
        glyphs.push(g);
        x += w;
    }
    finish(glyphs, x, &mut rows);
    widest = widest.max(x);
    let mut galley = m.galley.clone();
    galley.rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(widest, rows.len() as f32 * height)).round_ui();
    galley.rows = rows;
    galley.mesh_bounds = Rect::NOTHING;
    galley.num_vertices = 0;
    galley.num_indices = 0;
    Arc::new(galley)
}

/// Run the shared highlighter over `text` on another thread, asking for a repaint when it's done.
fn spawn(ctx: &eframe::egui::Context, generation: u64, text: &str, name: &str, pick: Pick, colors: &Colors, font: &FontId) -> Option<Worker> {
    let (tx, done) = mpsc::channel();
    let cancel = Arc::new(AtomicUsize::new(0));
    let (ctx, text, name, colors, font, stop) = (ctx.clone(), text.to_string(), name.to_string(), *colors, font.clone(), cancel.clone());
    std::thread::Builder::new()
        .name("rivet-edit-colors".into())
        .spawn(move || {
            let job = syntax::build(&text, &name, pick, &colors, &font, Some(&stop));
            if stop.load(Ordering::Relaxed) == 0 && tx.send(job).is_ok() {
                ctx.request_repaint();
            }
        })
        .ok()?;
    Some(Worker { generation, done, cancel })
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui;
    use eframe::egui::{TextBuffer, text::CharIndex};

    fn colors() -> Colors {
        rivet_look::highlight::colors(Color32::WHITE, Color32::BLACK, Color32::from_rgb(200, 100, 255), Color32::from_rgb(100, 200, 255), Color32::from_rgb(255, 200, 100))
    }

    /// `text` laid out in a frame of its own, as the view asks for it.
    fn lay(cache: &mut Cache, ctx: &egui::Context, text: &Text, view: Range<f32>, hidden: &[Range<usize>], wrap: f32) {
        let mut full = ctx.run_ui(Default::default(), |ui| {
            cache.update(ui, text, "a.rs", Pick::Auto, &colors(), &FontId::monospace(14.0), 1.0, wrap, hidden, view.clone(), None);
        });
        // epaint wants every texture update read.
        full.textures_delta.clear();
    }

    /// The lines are the text's lines, one under the other, each found where it is.
    fn check(c: &Cache, text: &str) {
        assert_eq!(c.lines.len(), text.split('\n').count());
        assert_eq!(c.starts, std::iter::once(0).chain(text.match_indices('\n').map(|(i, _)| i + 1)).collect::<Vec<_>>());
        let mut chars = 0;
        for (k, l) in text.split('\n').enumerate() {
            assert_eq!((c.cstarts[k], c.lines[k].chars), (chars, l.chars().count()), "line {k} of {text:?}");
            chars += l.chars().count() + 1;
        }
        assert_eq!(c.tops.len(), c.lines.len() + 1);
        for (k, w) in c.tops.windows(2).enumerate() {
            let g = c.lines[k].galley.as_ref().unwrap();
            assert_eq!(w[1] - w[0], g.rect.height(), "line {k}");
        }
    }

    fn sample(lines: usize) -> String {
        (0..lines).map(|i| format!("fn f{i}() {{ let x = {i}; }} // note\n")).collect()
    }

    fn drawn(c: &Cache, k: usize) -> bool {
        c.lines[k].real && c.lines[k].galley.as_ref().is_some_and(|g| g.num_vertices > 0)
    }

    #[test]
    fn only_lines_near_the_screen_are_laid_out() {
        let ctx = egui::Context::default();
        let mut c = Cache::default();
        let text = Text::new(sample(3000));
        lay(&mut c, &ctx, &text, 0.0..300.0, &[], f32::INFINITY);
        check(&c, &text);
        assert!(drawn(&c, 0) && drawn(&c, 10));
        assert!(!drawn(&c, 2000));
        // Scrolled down to line 2000: it's laid out, and the top of the file goes back to
        // stand-ins, which take the same room.
        let (y, _) = c.line(2000).unwrap();
        lay(&mut c, &ctx, &text, y..y + 300.0, &[], f32::INFINITY);
        check(&c, &text);
        assert!(drawn(&c, 2000) && drawn(&c, 2010));
        assert!(!drawn(&c, 0));
        assert_eq!(c.line(2000).unwrap().0, y);
    }

    #[test]
    fn edits_keep_the_lines_in_step_with_the_text() {
        let ctx = egui::Context::default();
        let mut c = Cache::default();
        let mut text = Text::new(sample(200));
        lay(&mut c, &ctx, &text, 0.0..400.0, &[], f32::INFINITY);
        let edits: [(&str, &str); 8] =
            [("let x = 5", "let xyz = 5"), ("fn f7()", "fn f7()\n// new line\n"), ("}} // note\nfn f9", "}} // é\u{20ac}\nfn f9"), ("fn f10() { let x = 10; } // note\n", ""), ("fn f0", "\n\nfn f0"), ("// note\nfn f199() { let x = 199; } // note\n", "// end"), ("fn f3", "fn f3"), ("", "")];
        for (from, to) in edits {
            match text.find(from).filter(|_| !from.is_empty()) {
                Some(at) => text.replace_range(at..at + from.len(), to),
                None => text.replace_range(0..text.len(), ""),
            }
            lay(&mut c, &ctx, &text, 0.0..400.0, &[], f32::INFINITY);
            check(&c, &text);
        }
        // Two edits before the layout looks again are taken as one.
        text.set(sample(50));
        text.insert_text("// a\n", CharIndex(0));
        let end = text.char_count();
        text.insert_text("x", CharIndex(end));
        lay(&mut c, &ctx, &text, 0.0..400.0, &[], f32::INFINITY);
        check(&c, &text);
    }

    #[test]
    fn code_on_screen_is_colored() {
        let ctx = egui::Context::default();
        let mut c = Cache::default();
        let k = colors();
        let mut text = Text::new(sample(50));
        lay(&mut c, &ctx, &text, 0.0..400.0, &[], f32::INFINITY);
        let used = |c: &Cache, n: usize| -> Vec<Color32> { c.lines[n].galley.as_ref().unwrap().rows.iter().flat_map(|r| r.visuals.mesh.vertices.iter().map(|v| v.color)).collect() };
        let u = used(&c, 3);
        assert!(u.contains(&k.keyword) && u.contains(&k.comment) && u.contains(&k.number));
        // Typing keeps the line's colors (moved along) while it's colored again, and what's
        // typed takes the color of what it carries on from.
        let at = text.find("let x = 3;").unwrap() + "let x = 3".len();
        text.replace_range(at..at, "3");
        let at = text.find("// note").unwrap() + "// note".len();
        text.replace_range(at..at, " more");
        lay(&mut c, &ctx, &text, 0.0..400.0, &[], f32::INFINITY);
        let u = used(&c, 3);
        assert!(u.contains(&k.keyword) && u.contains(&k.comment) && u.contains(&k.number));
        let runs = c.lines[0].runs.as_ref().unwrap();
        assert_eq!(runs.last().map(|r| (r.color, r.end as usize)), Some((k.comment, c.lines[0].bytes)));
    }

    #[test]
    fn folded_lines_take_no_space() {
        let ctx = egui::Context::default();
        let mut c = Cache::default();
        let text = Text::new(sample(40));
        let line = |n: usize| text.split_inclusive('\n').take(n).map(|l| l.chars().count()).sum::<usize>();
        lay(&mut c, &ctx, &text, 0.0..400.0, std::slice::from_ref(&(line(2)..line(6))), f32::INFINITY);
        check(&c, &text);
        assert!((2..6).all(|k| c.lines[k].hidden));
        assert_eq!(c.line(6).unwrap().0, c.line(2).unwrap().0);
        // A click under the folded line's first line is on the line after the folded ones.
        let h = c.row_height();
        assert_eq!(c.char_at(Vec2::new(0.0, 2.0 * h + 1.0)), line(6));
        // Unfolded, they're back.
        lay(&mut c, &ctx, &text, 0.0..400.0, &[], f32::INFINITY);
        check(&c, &text);
        assert!(c.line(6).unwrap().0 > c.line(2).unwrap().0);
    }

    #[test]
    fn long_lines_wrap_on_and_off_screen() {
        let ctx = egui::Context::default();
        let mut c = Cache::default();
        let long = "word ".repeat(80);
        let text = Text::new(format!("{long}\n{}{long}\n", sample(500)));
        lay(&mut c, &ctx, &text, 0.0..300.0, &[], 300.0);
        check(&c, &text);
        for k in [0, 501] {
            let g = c.lines[k].galley.as_ref().unwrap();
            assert!(g.rows.len() > 1 && g.rows.iter().all(|r| r.size.x <= 300.0 + 1.0));
        }
        // Home and End go to the start and end of a row, not the line.
        let row = c.row_of(3);
        assert_eq!(row.start, 0);
        assert!(row.end < long.len());
    }

    #[test]
    fn characters_are_found_where_they_are_drawn() {
        let ctx = egui::Context::default();
        let mut c = Cache::default();
        let text = Text::new(sample(3000));
        let (y, _) = (c.row_height() * 1500.0, ());
        lay(&mut c, &ctx, &text, y..y + 300.0, &[], f32::INFINITY);
        for ch in [0, 5, text.line_start(1501) + 7, text.line_start(2999) + 3, text.char_count()] {
            let r = c.rect_of(ch);
            assert_eq!(c.char_at(r.center().to_vec2() + Vec2::new(0.5, 0.0)), ch, "character {ch}");
        }
        // Down from a line keeps to the column, and goes to the end from the last line.
        let at = text.line_start(1501) + 7;
        assert_eq!(c.up_down(at, c.rect_of(at).left(), true), text.line_start(1502) + 7);
        assert_eq!(c.up_down(at, c.rect_of(at).left(), false), text.line_start(1500) + 7);
        assert_eq!(c.up_down(text.line_start(3001), 0.0, true), text.char_count());
        assert_eq!(c.up_down(3, 0.0, false), 0);
    }

    #[test]
    fn unfolded_lines_are_drawn() {
        let ctx = egui::Context::default();
        let mut c = Cache::default();
        let text = Text::new(sample(40));
        lay(&mut c, &ctx, &text, 0.0..400.0, &[], f32::INFINITY);
        let fold = c.line_start(2)..c.line_start(6);
        lay(&mut c, &ctx, &text, 0.0..400.0, std::slice::from_ref(&fold), f32::INFINITY);
        assert!((2..6).all(|k| !drawn(&c, k)));
        lay(&mut c, &ctx, &text, 0.0..400.0, &[], f32::INFINITY);
        assert!((0..20).all(|k| drawn(&c, k)), "the lines that were folded are laid out again");
    }

    #[test]
    fn a_screen_reader_reads_the_lines_on_screen() {
        let ctx = egui::Context::default();
        let mut c = Cache::default();
        let s = sample(200);
        let text = Text::new(s.clone());
        let h = {
            lay(&mut c, &ctx, &text, 0.0..400.0, &[], f32::INFINITY);
            c.row_height()
        };
        let from = 50.0 * h + 1.0;
        lay(&mut c, &ctx, &text, from..from + 300.0, &[], f32::INFINITY);
        let (start, galley) = c.joined(from..from + 300.0).unwrap();
        assert_eq!(start, c.line_start(50));
        let shown: Vec<&str> = s.split('\n').skip(50).take(galley.rows.len()).collect();
        assert_eq!(galley.text(), shown.join("\n"));
        // Folded lines on screen end what's read, so each character stays where it is.
        let fold = c.line_start(55)..c.line_start(60);
        lay(&mut c, &ctx, &text, from..from + 300.0, std::slice::from_ref(&fold), f32::INFINITY);
        let (start, galley) = c.joined(from..from + 300.0).unwrap();
        assert_eq!((start, galley.text().to_string()), (c.line_start(50), s.split('\n').skip(50).take(5).collect::<Vec<_>>().join("\n")));
    }
}
