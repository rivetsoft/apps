//! How the editor lays out a file: a line at a time, and only the lines near the screen.
//!
//! The text box wants one laid-out galley for the whole text. Laying out every line of a large
//! file takes most of a second, so each line here is laid out on its own: the lines on screen
//! and a screen above and below them properly, in their colors, and every other line as a
//! stand-in with the line's characters in their places and nothing to draw. Scrolling lays out
//! the lines coming into view, an edit lays out again only the lines it changed, and the galley
//! the text box gets is the lines put one under the other.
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
use eframe::egui::text::{ByteIndex, LayoutJob, LayoutSection};
use eframe::egui::{Color32, FontId, Galley, Pos2, Rect, TextFormat, Ui, Vec2};
use rivet_look::highlight::Colors;
use tree_sitter::Tree;

use crate::syntax::{self, Lang, Pick};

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
    /// The byte each line starts at.
    starts: Vec<usize>,
    /// The top of each line in the galley, and the bottom of the last.
    tops: Vec<f32>,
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
    metrics: Option<Metrics>,
    /// Stand-ins for lines of each length (and folded or not), shared by every such line.
    shared: HashMap<(usize, bool), Arc<Galley>>,
    /// A screen reader is reading the text, so stand-ins have the lines' own characters.
    accessible: bool,
    galley: Option<Arc<Galley>>,
    /// Lines laid out again (or anew) since the galley was put together.
    touched: Vec<usize>,
    /// The next galley must be put together from all the lines: more changed than a few lines
    /// in place.
    whole: bool,
    /// Every line was one row in the galley.
    one_row: bool,
    /// The lines kept laid out when the galley was last put together from all of them.
    kept: Range<usize>,
}

impl Cache {
    /// Whether a screen reader is reading the text box. It reads every line, so the lines off
    /// screen then get stand-ins of their own with their characters in them; otherwise lines of
    /// the same length share one.
    pub fn set_accessible(&mut self, on: bool) {
        if on != self.accessible {
            self.accessible = on;
            for l in self.lines.iter_mut().filter(|l| !l.real) {
                l.galley = None;
            }
            self.whole = true;
        }
    }

    /// The laid-out text of `name` in `font`, wrapped at `wrap_width`. `line_height` is the space
    /// each line takes, as a multiple of the font's own. The `hidden` characters (folded lines,
    /// in order) take no space. `view` is the part of the galley on screen, from its top, and
    /// `tree` the tab's newest syntax tree with the edit it was parsed from.
    #[allow(clippy::too_many_arguments)]
    pub fn galley(&mut self, ui: &Ui, text: &str, generation: u64, name: &str, pick: Pick, colors: &Colors, font: &FontId, line_height: f32, wrap_width: f32, hidden: &[Range<usize>], view: Range<f32>, tree: Option<(u64, &Tree)>) -> Arc<Galley> {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        name.hash(&mut h);
        pick.hash(&mut h);
        font.hash(&mut h);
        line_height.to_bits().hash(&mut h);
        colors.hash(&mut h);
        let style = h.finish();
        let pixels_per_point = ui.ctx().pixels_per_point();
        let atlas_fill = ui.fonts_mut(|f| f.font_atlas_fill_ratio());
        let mut changed = false;
        match self.galley.take() {
            Some(old) if self.style == style && self.generation != generation => {
                self.edit(&old.job.text, text, font, colors.text);
                self.galley = Some(old);
                changed = true;
            }
            Some(old) if self.style == style => self.galley = Some(old),
            _ => {
                *self = Cache { style, accessible: self.accessible, ..Default::default() };
                self.split(text);
                changed = true;
            }
        }
        self.generation = generation;
        if changed {
            let source = Source::of(text, name, pick);
            if source != self.source {
                self.source = source;
                self.worker = None;
                self.colors_from = 0;
                for l in &mut self.lines {
                    (l.runs, l.from) = (None, 0);
                    if l.real {
                        (l.galley, l.real) = (None, false);
                    }
                }
                self.whole = true;
            }
        }
        if self.wrap != wrap_width || self.pixels_per_point != pixels_per_point {
            (self.wrap, self.pixels_per_point, self.metrics) = (wrap_width, pixels_per_point, None);
            self.shared.clear();
            self.tops.clear();
            for l in &mut self.lines {
                (l.galley, l.real) = (None, false);
            }
            (changed, self.whole) = (true, true);
        }
        if atlas_fill < self.atlas_fill {
            for l in self.lines.iter_mut().filter(|l| l.real) {
                (l.galley, l.real) = (None, false);
            }
            (changed, self.whole) = (true, true);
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
        // The lines on screen, and those half a screen either side, must be ready; when they
        // aren't, the lines a screen either side are made so.
        let (a, b) = self.visible(&view, height);
        let half = (b - a) / 2 + 1;
        let near = a.saturating_sub(half)..(b + half).min(self.lines.len());
        if !changed
            && !self.whole
            && self.ready.start <= near.start
            && near.end <= self.ready.end
            && let Some(g) = &self.galley
        {
            return g.clone();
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
            let l = &mut self.lines[k];
            (l.galley, l.real) = (Some(galley), true);
            self.touched.push(k);
        }
        self.ready = want;
        if !changed
            && !self.whole
            && self.touched.is_empty()
            && let Some(g) = &self.galley
        {
            return g.clone();
        }
        let mut job = LayoutJob { text: text.to_string(), sections: vec![LayoutSection { leading_space: 0.0, byte_range: ByteIndex(0)..ByteIndex(text.len()), format: TextFormat { font_id: font.clone(), color: colors.text, line_height: row, ..Default::default() } }], ..Default::default() };
        job.wrap.max_width = wrap_width;
        // A few lines changed in place (typing in a line, its colors coming in): only they are
        // put in the galley the text box had. Otherwise all the lines are put together again,
        // and lines far from the screen go back to stand-ins, so the memory a laid-out line
        // takes is only spent on a few screens of them.
        let galley = match self.patch(ui, text, font, &job) {
            Some(g) => g,
            None => {
                let keep = a.saturating_sub(4 * (b - a + 1))..b + 4 * (b - a + 1);
                self.assemble(ui, text, font, job, keep)
            }
        };
        self.touched.clear();
        let galley = Arc::new(galley);
        self.atlas_fill = ui.fonts_mut(|f| f.font_atlas_fill_ratio());
        self.galley = Some(galley.clone());
        galley
    }

    /// The galley the text box had with the touched lines put in it, when that's all that
    /// changed: the same lines, each one row of the height it was.
    fn patch(&mut self, ui: &Ui, text: &str, font: &FontId, job: &LayoutJob) -> Option<Galley> {
        if self.whole || !self.one_row || self.touched.len() > 64 || self.ready.start < self.kept.start || self.ready.end > self.kept.end {
            return None;
        }
        let old = self.galley.as_ref()?;
        if old.rows.len() != self.lines.len() || self.tops.len() != self.lines.len() + 1 {
            return None;
        }
        let mut g = (**old).clone();
        let Cache { lines, starts, tops, shared, metrics, accessible, wrap, touched, .. } = self;
        let m = metrics.as_ref()?;
        for &k in touched.iter() {
            let line = &mut lines[k];
            let lg = line.galley.get_or_insert_with(|| stand_in_for(ui, m, shared, *accessible, *wrap, line_text(text, starts[k], line.bytes), line.chars, line.hidden, font)).clone();
            let ([r], top) = (lg.rows.as_slice(), tops[k]) else { return None };
            if lg.rect.height() != tops[k + 1] - top {
                return None;
            }
            let was = &g.rows[k];
            g.num_vertices = g.num_vertices + r.visuals.mesh.vertices.len() - was.visuals.mesh.vertices.len();
            g.num_indices = g.num_indices + r.visuals.mesh.indices.len() - was.visuals.mesh.indices.len();
            g.rows[k] = PlacedRow { pos: r.pos + Vec2::new(0.0, top), row: r.row.clone(), ends_with_newline: was.ends_with_newline };
            g.mesh_bounds |= lg.mesh_bounds.translate(Vec2::new(0.0, top));
            g.rect.max.x = g.rect.max.x.max(lg.rect.right());
        }
        g.job = Arc::new(job.clone());
        Some(g)
    }

    /// The lines one under the other, as `Galley::concat` puts them (without rounding each
    /// row): stand-ins for the lines with nothing laid out, and for laid-out lines outside
    /// `keep`.
    fn assemble(&mut self, ui: &Ui, text: &str, font: &FontId, job: LayoutJob, keep: Range<usize>) -> Galley {
        let Cache { lines, starts, tops, shared, metrics, accessible, wrap, .. } = self;
        let Some(m) = metrics.as_ref() else { unreachable!("the metrics are made before the lines are laid out") };
        let mut rows = Vec::with_capacity(lines.len());
        let (mut y, mut width, mut bounds, mut vertices, mut indices) = (0.0, 0.0_f32, Rect::NOTHING, 0, 0);
        tops.clear();
        let last = lines.len().saturating_sub(1);
        let mut one_row = true;
        for (k, l) in lines.iter_mut().enumerate() {
            if l.real && !keep.contains(&k) {
                (l.galley, l.real) = (None, false);
            }
            let g = l.galley.get_or_insert_with(|| stand_in_for(ui, m, shared, *accessible, *wrap, line_text(text, starts[k], l.bytes), l.chars, l.hidden, font));
            tops.push(y);
            one_row &= g.rows.len() == 1;
            for (i, r) in g.rows.iter().enumerate() {
                let ends_with_newline = r.ends_with_newline || (i + 1 == g.rows.len() && k < last);
                rows.push(PlacedRow { pos: r.pos + Vec2::new(0.0, y), row: r.row.clone(), ends_with_newline });
            }
            if g.num_vertices > 0 {
                bounds |= g.mesh_bounds.translate(Vec2::new(0.0, y));
                (vertices, indices) = (vertices + g.num_vertices, indices + g.num_indices);
            }
            width = width.max(g.rect.right());
            y += g.rect.height();
        }
        tops.push(y);
        (self.one_row, self.whole, self.kept) = (one_row, false, keep);
        let mut galley = m.galley.clone();
        (galley.job, galley.rows, galley.rect, galley.mesh_bounds) = (Arc::new(job), rows, Rect::from_min_size(Pos2::ZERO, Vec2::new(width, y)), bounds);
        (galley.num_vertices, galley.num_indices, galley.pixels_per_point) = (vertices, indices, self.pixels_per_point);
        galley
    }

    /// Start over on `text`: every line uncolored and not laid out.
    fn split(&mut self, text: &str) {
        self.starts = std::iter::once(0).chain(text.match_indices('\n').map(|(i, _)| i + 1)).collect();
        self.lines = self
            .starts
            .iter()
            .enumerate()
            .map(|(k, &s)| {
                let end = self.starts.get(k + 1).map_or(text.len(), |e| e - 1);
                Line { bytes: end - s, chars: text[s..end].chars().count(), ..Default::default() }
            })
            .collect();
    }

    /// Take in an edit from `old` to `new`: the lines it touched are replaced, colored with the
    /// colors they had, moved along; the lines before and after it stay as they were.
    fn edit(&mut self, old: &str, new: &str, font: &FontId, plain: Color32) {
        let (ob, nb) = (old.as_bytes(), new.as_bytes());
        let mut pre = crate::text::same_start(ob, nb);
        while !old.is_char_boundary(pre) {
            pre -= 1;
        }
        let suf = crate::text::same_end(ob, nb, ob.len().min(nb.len()) - pre);
        let old_end = ob.len() - suf;
        // The first line the edit touches, and the first after it whose line break before it
        // is untouched too.
        let first = self.starts.partition_point(|&s| s <= pre) - 1;
        let after = self.starts.partition_point(|&s| s <= old_end);
        let delta = nb.len() as isize - ob.len() as isize;
        let from = self.starts[first];
        let (old_to, new_to) = match self.starts.get(after) {
            Some(&s) => (s - 1, (s as isize + delta) as usize - 1),
            None => (ob.len(), nb.len()),
        };
        // The colors the touched lines had, moved along with the edit.
        let mut base = LayoutJob { text: old[from..old_to].to_string(), ..Default::default() };
        let mut at = 0;
        for (k, l) in self.lines[first..after].iter().enumerate() {
            let mut end = 0;
            for r in l.runs.iter().flatten() {
                let e = (r.end as usize).min(l.bytes);
                if e > end {
                    base.sections.push(section(at + end..at + e, r.color, r.italic, font));
                    end = e;
                }
            }
            let line_end = at + l.bytes + usize::from(k + first + 1 < after);
            if at + end < line_end {
                base.sections.push(section(at + end..line_end, plain, false, font));
            }
            at = line_end;
        }
        let moved = syntax::shifted(&base, &new[from..new_to], font, plain);
        let spans: Vec<(Range<usize>, Color32, bool)> = moved.sections.iter().map(|s| (s.byte_range.start.0..s.byte_range.end.0, s.format.color, s.format.italics)).collect();
        let mut starts = Vec::new();
        let mut lines = Vec::new();
        let mut s = 0;
        for piece in new[from..new_to].split('\n') {
            starts.push(from + s);
            lines.push(Line { bytes: piece.len(), chars: piece.chars().count(), ..Default::default() });
            s += piece.len() + 1;
        }
        let ranges: Vec<Range<usize>> = starts.iter().zip(&lines).map(|(&s, l)| s - from..s - from + l.bytes).collect();
        for (l, runs) in lines.iter_mut().zip(runs_of(&spans, &ranges, plain)) {
            l.runs = Some(runs);
        }
        // The new lines are taken to be a row each until they're put together.
        if self.tops.len() == self.lines.len() + 1 {
            let height = self.metrics.as_ref().map_or(0.0, |m| m.height);
            let top = self.tops[first];
            let shift = lines.len() as f32 * height - (self.tops[after] - top);
            let tail: Vec<f32> = self.tops[after..].iter().map(|t| t + shift).collect();
            self.tops.truncate(first);
            self.tops.extend((0..lines.len()).map(|i| top + i as f32 * height));
            self.tops.extend(tail);
        }
        if lines.len() == after - first {
            self.touched.extend(first..after);
        } else {
            self.whole = true;
        }
        self.lines.splice(first..after, lines);
        let tail: Vec<usize> = self.starts[after..].iter().map(|&s| (s as isize + delta) as usize).collect();
        self.starts.truncate(first);
        self.starts.extend(starts);
        self.starts.extend(tail);
        self.ready = 0..0;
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
                    if l.runs.as_ref() != Some(&runs) && l.real {
                        (l.galley, l.real) = (None, false);
                        self.whole = true;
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
            if l.runs.as_ref() != Some(&runs) && l.real {
                (l.galley, l.real) = (None, false);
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
                self.whole = true;
            }
            self.any_hidden |= hidden;
            chars += l.chars + 1;
        }
    }

    /// The lines on screen: the first and one past the last.
    /// Before the lines are first put together, each is taken to be one row of `height`.
    fn visible(&self, view: &Range<f32>, height: f32) -> (usize, usize) {
        let n = self.lines.len();
        if self.tops.len() != n + 1 {
            let row = |y: f32| ((y.max(0.0) / height.max(1.0)) as usize).min(n);
            let a = row(view.start).min(n.saturating_sub(1));
            return (a, (row(view.end) + 1).clamp(a + 1, n.max(a + 1)).min(n));
        }
        let a = self.tops.partition_point(|&t| t <= view.start).saturating_sub(1).min(n.saturating_sub(1));
        let b = self.tops.partition_point(|&t| t < view.end).clamp(a + 1, n.max(a + 1));
        (a, b.min(n))
    }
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

/// The text of the line starting at byte `start`.
fn line_text(text: &str, start: usize, bytes: usize) -> &str {
    &text[start..start + bytes]
}

/// A stand-in for a line: one of its own with its characters when a screen reader reads them,
/// else the one every line of its length shares.
#[allow(clippy::too_many_arguments)]
fn stand_in_for(ui: &Ui, m: &Metrics, shared: &mut HashMap<(usize, bool), Arc<Galley>>, accessible: bool, wrap: f32, line: &str, chars: usize, hidden: bool, font: &FontId) -> Arc<Galley> {
    if accessible {
        let width = |c: char| if c.is_ascii() { m.ascii[c as usize] } else { ui.fonts_mut(|f| f.glyph_width(font, c)) };
        return stand_in(m, line.chars().map(|c| (c, width(c))), wrap, hidden);
    }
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

    fn colors() -> Colors {
        rivet_look::highlight::colors(Color32::WHITE, Color32::BLACK, Color32::from_rgb(200, 100, 255), Color32::from_rgb(100, 200, 255), Color32::from_rgb(255, 200, 100))
    }

    /// `text` laid out in a frame of its own, as the text box asks for it.
    fn lay(cache: &mut Cache, ctx: &egui::Context, text: &str, generation: u64, view: Range<f32>, hidden: &[Range<usize>], wrap: f32) -> Arc<Galley> {
        let mut out = None;
        let mut full = ctx.run_ui(Default::default(), |ui| {
            out = Some(cache.galley(ui, text, generation, "a.rs", Pick::Auto, &colors(), &FontId::monospace(14.0), 1.0, wrap, hidden, view.clone(), None));
        });
        // epaint wants every texture update read.
        full.textures_delta.clear();
        out.unwrap()
    }

    /// Every character in its row, the rows in order down the page, and the text the galley has
    /// is the text.
    fn check(g: &Galley, text: &str) {
        assert_eq!(g.job.text, text);
        let total: usize = g.rows.iter().map(|r| r.char_count_including_newline().0).sum();
        assert_eq!(total, text.chars().count(), "{text:?}");
        assert_eq!(g.rows.iter().filter(|r| r.ends_with_newline).count(), text.matches('\n').count());
        for w in g.rows.windows(2) {
            assert!(w[1].pos.y >= w[0].pos.y);
        }
    }

    fn sample(lines: usize) -> String {
        (0..lines).map(|i| format!("fn f{i}() {{ let x = {i}; }} // note\n")).collect()
    }

    #[test]
    fn only_lines_near_the_screen_are_laid_out() {
        let ctx = egui::Context::default();
        let mut c = Cache::default();
        let text = sample(3000);
        let g = lay(&mut c, &ctx, &text, 1, 0.0..300.0, &[], f32::INFINITY);
        check(&g, &text);
        let drawn = |g: &Galley, k: usize| !g.rows[k].visuals.mesh.is_empty();
        assert!(drawn(&g, 0) && drawn(&g, 10));
        assert!(!drawn(&g, 2000));
        // Scrolled down to line 2000: it's laid out, and the top of the file goes back to
        // stand-ins.
        let y = g.rows[2000].pos.y;
        let g = lay(&mut c, &ctx, &text, 1, y..y + 300.0, &[], f32::INFINITY);
        check(&g, &text);
        assert!(drawn(&g, 2000) && drawn(&g, 2010));
        assert!(!drawn(&g, 0));
        // The rows sit where the stand-ins were.
        assert_eq!(g.rows[2000].pos.y, y);
    }

    #[test]
    fn edits_keep_the_lines_in_step_with_the_text() {
        let ctx = egui::Context::default();
        let mut c = Cache::default();
        let mut text = sample(200);
        let mut generation = 1;
        lay(&mut c, &ctx, &text, generation, 0.0..400.0, &[], f32::INFINITY);
        let edits: [(&str, &str); 8] =
            [("let x = 5", "let xyz = 5"), ("fn f7()", "fn f7()\n// new line\n"), ("}} // note\nfn f9", "}} // é\u{20ac}\nfn f9"), ("fn f10() { let x = 10; } // note\n", ""), ("fn f0", "\n\nfn f0"), ("// note\nfn f199() { let x = 199; } // note\n", "// end"), ("fn f3", "fn f3"), ("", "")];
        for (from, to) in edits {
            if !from.is_empty() {
                text = text.replacen(from, to, 1);
            } else {
                text.clear();
            }
            generation += 1;
            let g = lay(&mut c, &ctx, &text, generation, 0.0..400.0, &[], f32::INFINITY);
            check(&g, &text);
            assert_eq!(c.lines.len(), text.split('\n').count());
            assert_eq!(c.starts, std::iter::once(0).chain(text.match_indices('\n').map(|(i, _)| i + 1)).collect::<Vec<_>>());
        }
    }

    #[test]
    fn code_on_screen_is_colored() {
        let ctx = egui::Context::default();
        let mut c = Cache::default();
        let text = sample(50);
        let g = lay(&mut c, &ctx, &text, 1, 0.0..400.0, &[], f32::INFINITY);
        let used: Vec<Color32> = g.rows[3].visuals.mesh.vertices.iter().map(|v| v.color).collect();
        let k = colors();
        assert!(used.contains(&k.keyword) && used.contains(&k.comment) && used.contains(&k.number));
        // Typing keeps the line's colors (moved along) while it's colored again.
        let typed = text.replacen("let x = 3;", "let x = 33;", 1);
        let g = lay(&mut c, &ctx, &typed, 2, 0.0..400.0, &[], f32::INFINITY);
        let used: Vec<Color32> = g.rows[3].visuals.mesh.vertices.iter().map(|v| v.color).collect();
        assert!(used.contains(&k.keyword) && used.contains(&k.comment) && used.contains(&k.number));
    }

    #[test]
    fn folded_lines_take_no_space() {
        let ctx = egui::Context::default();
        let mut c = Cache::default();
        let text = sample(40);
        let line = |n: usize| text.split_inclusive('\n').take(n).map(|l| l.chars().count()).sum::<usize>();
        let g = lay(&mut c, &ctx, &text, 1, 0.0..400.0, std::slice::from_ref(&(line(2)..line(6))), f32::INFINITY);
        check(&g, &text);
        assert!((2..6).all(|k| g.rows[k].size.y == 0.0));
        assert_eq!(g.rows[6].pos.y, g.rows[2].pos.y);
        assert!(g.rows[1].size.y > 0.0 && g.rows[6].size.y > 0.0);
        // Unfolded, they're back.
        let g = lay(&mut c, &ctx, &text, 1, 0.0..400.0, &[], f32::INFINITY);
        assert!(g.rows[6].pos.y > g.rows[2].pos.y);
    }

    #[test]
    fn long_lines_wrap_on_and_off_screen() {
        let ctx = egui::Context::default();
        let mut c = Cache::default();
        let long = "word ".repeat(80);
        let text = format!("{long}\n{}{long}\n", sample(500));
        let g = lay(&mut c, &ctx, &text, 1, 0.0..300.0, &[], 300.0);
        check(&g, &text);
        assert!(g.rows.len() > text.lines().count());
        assert!(g.rows.iter().all(|r| r.size.x <= 300.0 + 1.0));
    }

    #[test]
    fn stand_ins_have_the_lines_characters_for_a_screen_reader() {
        let ctx = egui::Context::default();
        let mut c = Cache::default();
        c.set_accessible(true);
        let text = sample(500);
        let g = lay(&mut c, &ctx, &text, 1, 0.0..300.0, &[], f32::INFINITY);
        let row: String = g.rows[400].glyphs.iter().map(|gl| gl.chr).collect();
        assert_eq!(row, text.lines().nth(400).unwrap());
        assert!(g.rows[400].visuals.mesh.is_empty());
    }
}
