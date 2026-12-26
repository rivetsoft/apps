//! Live mode in the editor: the text box lays the note out with [`crate::live`]'s styles, so
//! Markdown marks fold away off the line being edited, and bullets, check boxes, quote bars and
//! rules are drawn over the text afterwards.

use eframe::egui::text::{CCursor, LayoutJob, TextFormat};
use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Vec2};
use rivet_i18n::t;
use rivet_look::highlight;

use crate::live::{self, Deco, Hide};

/// Something in the rendered text that a press acts on.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Hit {
    /// A check box: the byte of its space or x.
    Check(usize),
    /// A link to a note, by name, and the heading or bullet (`^abc123`) in it.
    Link(String, Option<String>),
    /// A code block's Copy button: the code.
    Copy(String),
    /// A super todo's button: its line, and where its popover hangs.
    Task(usize, Pos2),
    /// A journal bullet's fold: its line.
    Fold(usize),
    /// A journal bullet's dot (a node): a click selects it, Ctrl+click zooms into it. Its line.
    Node(usize),
}

/// Whether a point is on the note itself, rather than on an in-app window, menu or popover
/// drawn over it (the line handle beside the note counts as the note).
pub(super) fn on_note(ctx: &egui::Context, layer: egui::LayerId, p: Pos2) -> bool {
    ctx.layer_id_at(p).is_none_or(|l| l == layer || l.id == egui::Id::unique("line-grip"))
}

/// The pointer, when it's on the note: nothing the note draws reacts to a pointer that's on a
/// window over it.
pub(super) fn pointer_on_note(ui: &egui::Ui) -> Option<Pos2> {
    ui.ctx().pointer_hover_pos().filter(|p| on_note(ui.ctx(), ui.layer_id(), *p))
}

/// The colors and sizes live mode draws with.
pub(super) struct LiveLook {
    pub size: f32,
    pub line_spacing: f32,
    pub text: Color32,
    pub strong: Color32,
    pub weak: Color32,
    pub link: Color32,
    pub tag: Color32,
    pub accent: Color32,
    pub code_bg: Color32,
    pub code: Color32,
    /// The tags that make a task a super todo.
    pub todo_tags: Vec<String>,
    /// Pictures the note shows (by the address written), with the size they're shown at.
    pub images: std::collections::HashMap<String, (egui::TextureHandle, Vec2)>,
    /// The note's journal bullets folded (true) or opened, by key.
    pub folds: std::collections::BTreeMap<String, bool>,
    /// The Journal blocks module: bullets are nodes (selected, zoomed into, folded). Off, a
    /// list is a plain list, nothing folded.
    pub journal: bool,
    /// The notes linking to each of its bullets, by block ID.
    pub linked: std::collections::HashMap<String, Vec<String>>,
    /// The line of the bullet the note is zoomed into.
    pub zoom: Option<usize>,
    /// The note's links to blocks and headings, with what each shows on hover.
    pub cards: super::journal::Cards,
    /// The line of the selected node (a bullet whose dot was clicked).
    pub active: Option<usize>,
    /// The line of the bullet the caret or the selected node is in: its branch gets guides.
    pub branch: Option<usize>,
    /// Colored headings: H1 to H6 (else headings are in the strong text color).
    pub headings: Option<[Color32; 6]>,
    /// Code blocks plugins draw (API 3): each view by its key ([live::view_key]), with the
    /// width it's laid out at and its height.
    pub views: std::collections::HashMap<u64, (std::sync::Arc<rivet_ext::protocol::view::Node>, f32, f32)>,
    /// The languages a plugin on draws, in small letters.
    pub view_langs: Vec<String>,
    /// Blocks of those languages laid out: (language, code), for the app to ask for their views
    /// and lay them out next frame.
    pub wanted: std::cell::RefCell<Vec<(String, String)>>,
}

/// The text size a code block's view is drawn at, for the note's text size.
pub(super) fn view_size(note: f32) -> f32 {
    (note * 0.9).max(10.0)
}

/// What [decorate] drew for the nodes, for checks.
#[derive(Default)]
pub(super) struct Nodes {
    /// The node whose dot the pointer is on (it wears a faint ring).
    pub hover: Option<usize>,
    /// The bullets whose guides were drawn: the current branch.
    pub guides: Vec<usize>,
}

/// The ring around a node's dot: faint under the pointer, solid when the node is selected.
/// Modern draws it in the accent; Retro in ink.
fn node_ring(p: &egui::Painter, centre: Pos2, size: f32, look: &LiveLook, active: bool) {
    let r = (size * 0.45).max(6.5);
    let ink = if rivet_look::theme::retro() { look.text } else { look.accent };
    let s = match (active, rivet_look::theme::retro()) {
        (true, true) => Stroke::new(1.5, ink),
        (true, false) => Stroke::new(1.6, ink),
        (false, true) => Stroke::new(1.5, ink.gamma_multiply(0.3)),
        (false, false) => Stroke::new(1.2, ink.gamma_multiply(0.45)),
    };
    p.circle_stroke(centre, r, s);
}

impl LiveLook {
    fn analyze(&self, text: &str, raw: Option<(usize, usize)>, held: Option<(usize, u8)>) -> live::Live {
        let view_h = |lang: &str, code: &str| {
            let lang = lang.trim().to_lowercase();
            if !self.view_langs.contains(&lang) {
                return None;
            }
            let h = self.views.get(&live::view_key(&lang, code)).map(|v| v.2 + 12.0);
            self.wanted.borrow_mut().push((lang, code.to_string()));
            h
        };
        live::analyze_views(text, raw, held, &self.todo_tags, &|s| self.images.get(s).map(|i| i.1.y + 12.0), &|k, c| self.journal && self.folds.get(k).copied().unwrap_or(c), self.zoom, &view_h)
    }
}

/// How much bigger each heading level is.
fn heading_scale(level: u8) -> f32 {
    match level {
        1 => 1.75,
        2 => 1.45,
        3 => 1.25,
        4 => 1.12,
        _ => 1.0,
    }
}

/// The bytes being edited: the cursor, or the selection, while the text has the keyboard.
pub(super) fn raw_range(ctx: &egui::Context, id: egui::Id, text: &str) -> Option<(usize, usize)> {
    if !ctx.memory(|m| m.has_focus(id)) {
        return None;
    }
    let r = egui::TextEdit::load_state(ctx, id)?.cursor.char_range()?;
    let to_byte = |c: usize| text.char_indices().nth(c).map(|(b, _)| b).unwrap_or(text.len());
    let (a, b) = (r.primary.index.0.min(r.secondary.index.0), r.primary.index.0.max(r.secondary.index.0));
    Some((to_byte(a), to_byte(b)))
}

/// The edited range moved to fit text that changed since it was read: the cursor was read
/// before this frame's typing, so text typed (or deleted) at it shifts it along.
pub(super) fn shift_raw(old: &str, new: &str, raw: Option<(usize, usize)>) -> Option<(usize, usize)> {
    let (a, b) = raw?;
    if old.len() == new.len() && old == new {
        return Some((a, b));
    }
    // Most edits happen at the cursor: typing or pasting there, or Backspace / Delete.
    if a == b && a <= old.len() && old.is_char_boundary(a) {
        let d = new.len() as isize - old.len() as isize;
        if d > 0 {
            let k = d as usize;
            if new.get(..a) == old.get(..a) && new.get(a + k..) == old.get(a..) {
                return Some((a + k, a + k));
            }
        } else if d < 0 {
            let k = (-d) as usize;
            if a >= k && new.get(..a - k) == old.get(..a - k) && new.get(a - k..) == old.get(a..) {
                return Some((a - k, a - k));
            }
            if new.get(..a) == old.get(..a) && new.get(a..) == old.get(a + k..) {
                return Some((a, a));
            }
        }
    }
    // Otherwise: where the two texts first differ.
    let p = old.char_indices().zip(new.chars()).find(|((_, x), y)| x != y).map(|((i, _), _)| i).unwrap_or(old.len().min(new.len()));
    let delta = new.len() as isize - old.len() as isize;
    let fix = |x: usize| {
        let mut y = if x >= p { ((x as isize + delta).max(p as isize)) as usize } else { x };
        y = y.min(new.len());
        while !new.is_char_boundary(y) {
            y += 1;
        }
        y
    };
    Some((fix(a), fix(b)))
}

/// Color the code inside fences for its language (Source mode: the rest is Markdown).
pub(super) fn color_blocks(job: &mut LayoutJob, text: &str, colors: &highlight::Colors, size: f32) {
    let l = live::analyze(text, None, None);
    if l.blocks.is_empty() {
        return;
    }
    let mut hl: Vec<Option<Color32>> = vec![None; text.len()];
    for b in l.blocks.iter().filter(|b| !b.inner.is_empty()) {
        let name = if b.lang.is_empty() { "code.txt".to_string() } else { format!("code.{}", b.lang) };
        let j = highlight::layout(&text[b.inner.clone()], &name, colors, egui::FontId::monospace(size));
        for s in &j.sections {
            for k in s.byte_range.start.0..s.byte_range.end.0 {
                if let Some(h) = hl.get_mut(b.inner.start + k) {
                    *h = Some(s.format.color);
                }
            }
        }
    }
    let mut out = Vec::with_capacity(job.sections.len());
    for sec in std::mem::take(&mut job.sections) {
        let (a, e) = (sec.byte_range.start.0, sec.byte_range.end.0);
        let mut k = a;
        while k < e {
            let c = hl[k];
            let mut m = k + 1;
            while m < e && (hl[m] == c || !text.is_char_boundary(m)) {
                m += 1;
            }
            let mut part = sec.clone();
            part.byte_range = egui::text::ByteIndex(k)..egui::text::ByteIndex(m);
            if k > a {
                part.leading_space = 0.0;
            }
            if let Some(c) = c {
                part.format.color = c;
            }
            out.push(part);
            k = m;
        }
    }
    job.sections = out;
}

/// Panels behind the code blocks (set into `under`, painted before the text), with the
/// language at the top right, and a Copy button there while the pointer is on the block.
pub(super) fn code_panels(ui: &egui::Ui, text: &str, out: &egui::text_edit::TextEditOutput, look: &LiveLook, under: egui::layers::ShapeIdx) -> Vec<(Rect, Hit)> {
    let l = look.analyze(text, None, None);
    let mut shapes = Vec::new();
    let mut hits = Vec::new();
    if l.blocks.is_empty() {
        return hits;
    }
    let at = |b: usize| out.galley.pos_from_cursor(CCursor::new(text[..b].chars().count())).translate(out.galley_pos.to_vec2());
    let pointer = pointer_on_note(ui);
    let p = ui.painter().clone();
    for b in &l.blocks {
        let last = text[b.whole.clone()].trim_end_matches(['\n', '\r']).len();
        let (top, bottom) = (at(b.whole.start), at(b.whole.start + last));
        // Code under a bullet starts in line with its words.
        let left = if b.strip > 0 { at(b.at).left() - 10.0 } else { out.galley_pos.x - 10.0 };
        let right = (out.galley_pos.x + out.galley.rect.width() + 10.0).max(out.response.response.rect.right());
        let r = Rect::from_min_max(Pos2::new(left, top.top() - 2.0), Pos2::new(right, bottom.bottom() + 2.0));
        let rounding = rivet_look::theme::r_md();
        shapes.push(egui::Shape::rect_filled(r, rounding, look.code_bg));
        shapes.push(egui::Shape::rect_stroke(r, rounding, Stroke::new(1.0, look.weak.gamma_multiply(0.18)), egui::StrokeKind::Inside));
        let font = rivet_look::fonts::ui_font(11.0);
        let hovered = pointer.is_some_and(|q| r.contains(q));
        let code = b.code(text);
        if hovered && !code.is_empty() {
            let g = p.layout_no_wrap(t!("text-copy").into(), font.clone(), look.text);
            let br = Rect::from_min_size(Pos2::new(r.right() - g.size().x - 22.0, r.top() + 3.0), g.size() + Vec2::new(14.0, 6.0));
            let over = pointer.is_some_and(|q| br.contains(q));
            p.rect_filled(br, rivet_look::theme::r_sm(), if over { look.weak.gamma_multiply(0.35) } else { look.weak.gamma_multiply(0.18) });
            p.galley(br.min + Vec2::new(7.0, 3.0), g, look.text);
            if over {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            hits.push((br, Hit::Copy(code)));
        } else if !b.lang.is_empty() {
            p.text(Pos2::new(r.right() - 10.0, r.top() + 9.0), egui::Align2::RIGHT_CENTER, b.lang.to_lowercase(), font, look.weak);
        }
    }
    ui.painter().set(under, egui::Shape::Vec(shapes));
    hits
}

impl super::NotesApp {
    /// The pictures on lines of their own in the open note, loaded (and kept) and sized to fit
    /// `width` (at most 360 points tall), by the address written in the note.
    pub(super) fn note_pictures(&mut self, ctx: &egui::Context, width: f32) -> std::collections::HashMap<String, (egui::TextureHandle, Vec2)> {
        let mut out = std::collections::HashMap::new();
        let Some(d) = self.doc.as_ref() else { return out };
        let dir = d.path.parent().map(|p| p.to_path_buf()).unwrap_or_default();
        let srcs: Vec<String> = d.body.lines().filter_map(live::picture).filter(|s| !s.contains("://")).map(str::to_string).collect();
        for src in srcs {
            let path = dir.join(src.replace("%20", " "));
            let tex = self.note_images.entry(path.clone()).or_insert_with(|| rivet_look::icons::load_picture(&path, 1600).map(|img| ctx.load_texture(format!("note-img:{}", path.display()), img, egui::TextureOptions::LINEAR))).clone();
            if let Some(t) = tex {
                let size = t.size_vec2() / ctx.pixels_per_point();
                let scale = (width.max(80.0) / size.x).min(360.0 / size.y).min(1.0);
                out.insert(src, (t, size * scale));
            }
        }
        out
    }

    /// Files dropped on the window and pictures pasted (with a note open): copied into the
    /// attachments folder and linked at the cursor (or the end of the note).
    pub(super) fn take_drops(&mut self, ctx: &egui::Context) {
        let mut dropped = if self.doc.is_some() {
            let words = if self.s.attachments_folder.is_empty() { t!("drop-to-top").to_string() } else { t!("drop-to-folder", folder = self.s.attachments_folder.as_str()) };
            rivet_kit::wldrop::show(ctx, self.page_rect.expand(8.0), &words, "")
        } else {
            rivet_kit::wldrop::poll(ctx);
            Vec::new()
        };
        // Checks: RIVET_NOTES_DROP=file[,file] drops those (on the sample vault only).
        if self.shot.is_some()
            && !self.drop_done
            && let Ok(v) = std::env::var("RIVET_NOTES_DROP")
        {
            self.drop_done = true;
            dropped.extend(v.split(',').map(std::path::PathBuf::from));
        }
        let pasted = self.take_pasted(ctx, &mut dropped);
        if dropped.is_empty() && pasted.is_empty() {
            return;
        }
        let (Some(vault), Some(d)) = (self.vault.clone(), self.doc.as_ref()) else { return };
        let note_dir = d.path.parent().map(|p| p.to_path_buf()).unwrap_or_else(|| vault.clone());
        let dest = vault.join(self.s.attachments_folder.trim_matches('/'));
        let mut links = Vec::new();
        for f in dropped.iter().filter(|f| f.is_file()) {
            match crate::attach::copy_in(f, &dest) {
                Ok(to) => links.push(crate::attach::markdown(&to, &note_dir)),
                Err(e) => self.note_msg = Some((t!("drop-add-failed", path = f.display().to_string(), error = e.to_string()), true)),
            }
        }
        // A picture off the clipboard has no file yet: it is saved as one, named for the moment.
        for img in &pasted {
            let stem = t!("pasted-name", stamp = chrono::Local::now().format("%Y-%m-%d %H.%M.%S").to_string()); // check-app: allow (a file name)
            let saved = std::fs::create_dir_all(&dest).map_err(|e| e.to_string()).and_then(|_| {
                let to = crate::attach::free_name(&dest, &stem, ".png");
                rivet_kit::save_png(&to, img).map(|_| to)
            });
            match saved {
                Ok(to) => links.push(crate::attach::markdown(&to, &note_dir)),
                Err(e) => self.note_msg = Some((t!("pasted-failed", error = e.to_string()), true)),
            }
        }
        if links.is_empty() {
            return;
        }
        let caret = self.caret_state.map(|(_, c)| c);
        let Some(d) = self.doc.as_mut() else { return };
        let at = caret.and_then(|c| d.body.char_indices().nth(c).map(|(b, _)| b)).unwrap_or(d.body.len());
        let text = crate::attach::insert_block(&d.body, at, &links.join("\n"));
        d.body = text;
        d.dirty = true;
        self.rescan();
        ctx.request_repaint();
    }
}

impl super::NotesApp {
    /// What a paste brought that belongs in the attachments folder, taken out of this frame's
    /// input so the text box doesn't also paste it: a picture off the clipboard (returned), and
    /// picture files copied in a file manager (added to `files`). Only for a paste into the note,
    /// not into another text box.
    fn take_pasted(&mut self, ctx: &egui::Context, files: &mut Vec<std::path::PathBuf>) -> Vec<std::sync::Arc<egui::ColorImage>> {
        let mut pictures = Vec::new();
        // Checks: RIVET_NOTES_PASTE=picture pastes that picture as if it were on the clipboard.
        static PASTE_DONE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        if self.shot.is_some()
            && self.doc.is_some()
            && let Ok(v) = std::env::var("RIVET_NOTES_PASTE")
            && !PASTE_DONE.swap(true, std::sync::atomic::Ordering::Relaxed)
            && let Some(img) = rivet_look::icons::load_picture(std::path::Path::new(&v), 1600)
        {
            pictures.push(std::sync::Arc::new(img));
        }
        let focused = ctx.memory(|m| m.focused());
        let in_note = focused.is_none() || focused == self.caret_state.map(|(id, _)| id);
        if self.doc.is_none() || !in_note {
            return pictures;
        }
        // A pasted copy of a linked block leaves its ID behind when the vault has that ID
        // already (after a cut, it doesn't, so a moved block keeps it).
        if ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Paste(t) if t.contains('^'))))
            && let Some(d) = self.doc.as_ref()
        {
            let mut taken: std::collections::HashSet<String> = crate::outline::ids(&d.body).into_iter().collect();
            for n in self.notes.iter().filter(|n| n.path != d.path) {
                if let Ok(t) = std::fs::read_to_string(&n.path) {
                    taken.extend(crate::outline::ids(&t));
                }
            }
            ctx.input_mut(|i| {
                for e in &mut i.events {
                    if let egui::Event::Paste(t) = e {
                        *t = crate::outline::drop_taken_ids(t, &|id| taken.contains(id));
                    }
                }
            });
        }
        ctx.input_mut(|i| {
            i.events.retain(|e| match e {
                egui::Event::PasteImage(img) => {
                    pictures.push(img.clone());
                    false
                }
                egui::Event::Paste(text) => match crate::attach::pasted_pictures(text) {
                    Some(found) => {
                        files.extend(found);
                        false
                    }
                    None => true,
                },
                _ => true,
            });
        });
        pictures
    }
}

/// The note laid out live.
pub(super) fn job(fonts: &mut egui::epaint::text::FontsView<'_>, text: &str, raw: Option<(usize, usize)>, held: Option<(usize, u8)>, look: &LiveLook, colors: &highlight::Colors) -> LayoutJob {
    let l = look.analyze(text, raw, held);
    let mono_size = look.size * 0.92;
    // Code blocks colored for their language.
    let mut hl: Vec<Option<Color32>> = vec![None; text.len()];
    for b in &l.blocks {
        let inner = &text[b.inner.clone()];
        let name = if b.lang.is_empty() { "code.txt".to_string() } else { format!("code.{}", b.lang) };
        let j = highlight::layout(inner, &name, colors, egui::FontId::monospace(mono_size));
        for s in &j.sections {
            for k in s.byte_range.start.0..s.byte_range.end.0 {
                if let Some(h) = hl.get_mut(b.inner.start + k) {
                    *h = Some(s.format.color);
                }
            }
        }
    }
    // Links to a block or heading that's gone are drawn faintly.
    let mut l = l;
    for link in crate::links::outgoing(text) {
        if let Some(sec) = link.section
            && matches!(look.cards.get(&(link.target.to_lowercase(), sec)), Some(None))
        {
            for s in &mut l.st[link.range] {
                s.broken = true;
            }
        }
    }
    let mut job = LayoutJob { text: text.to_string(), ..Default::default() };
    let mut start = 0;
    while start < text.len() {
        let key = (l.st[start], hl[start]);
        let mut end = start + 1;
        while end < text.len() && (l.st[end], hl[end]) == key {
            end += 1;
        }
        // Stay on character edges.
        while end < text.len() && !text.is_char_boundary(end) {
            end += 1;
        }
        let format = format(&key.0, key.1, look);
        let leading_space = pad(fonts, text, start, key.0.pad, &format.font_id, look.size);
        job.sections.push(egui::text::LayoutSection { leading_space, byte_range: egui::text::ByteIndex(start)..egui::text::ByteIndex(end), format });
        start = end;
    }
    job
}

/// How far each level of a bullet list is indented, in ems of the note's font size.
pub(super) const BULLET_STEP: f32 = 1.5;
/// Where a bullet's dot (or check box) is centred, from the start of its level.
pub(super) const BULLET_DOT: f32 = 0.6;
/// Where a bullet's words start, from the start of its level.
pub(super) const BULLET_TEXT: f32 = 1.4;

/// The room before a bullet's mark or words, so they land in their columns whatever the
/// glyphs before them measure.
fn pad(fonts: &mut egui::epaint::text::FontsView<'_>, text: &str, at: usize, pad: live::Pad, font: &egui::FontId, size: f32) -> f32 {
    use live::Pad;
    // Marks folded away before the words (a heading's) are measured at the note's size, as
    // the bullet's own mark is drawn.
    let font = &if font.size < 1.0 { egui::FontId::new(size, font.family.clone()) } else { font.clone() }; // check-app: allow (the note font the person picked, at the note's size)
    let mut w = |s: &str| s.chars().map(|c| fonts.glyph_width(font, c)).sum::<f32>();
    let level = |d: u8| d as f32 * BULLET_STEP * size;
    let before = |n: usize| text.get(at.saturating_sub(n)..at).unwrap_or("");
    let after = |n: usize| text.get(at..at + n).unwrap_or("");
    let room = match pad {
        Pad::None => return 0.0,
        Pad::Lead(d) => level(d),
        Pad::Dot(d) => level(d) + BULLET_DOT * size - w(after(1)) / 2.0,
        Pad::Box(d) => level(d) + BULLET_DOT * size - w(after(3)) / 2.0,
        Pad::DotText => (BULLET_TEXT - BULLET_DOT) * size - w(before(2).get(..1).unwrap_or("")) / 2.0 - w(" "),
        Pad::BoxText => (BULLET_TEXT - BULLET_DOT) * size - w(before(4).get(..3).unwrap_or("")) / 2.0 - w(" "),
        Pad::Cont(d) => level(d) + BULLET_TEXT * size,
    };
    room.max(0.0)
}

fn format(s: &live::St, hl: Option<Color32>, look: &LiveLook) -> TextFormat {
    let line_size = look.size * heading_scale(s.heading);
    let mono = s.code || s.block;
    let family = if mono {
        egui::FontFamily::Monospace
    } else if s.bold || s.heading > 0 {
        rivet_look::live::editor_bold_family()
    } else {
        rivet_look::live::editor_family()
    };
    let mut size = if mono { look.size * 0.92 } else { line_size };
    let mut color = if s.marker || (s.broken && s.link) {
        look.weak
    } else if s.link {
        look.link
    } else if s.tag {
        look.tag
    } else if s.block {
        hl.unwrap_or(look.text)
    } else if s.code {
        look.code
    } else if s.heading > 0 {
        look.headings.map_or(look.strong, |h| h[(s.heading as usize - 1).min(5)])
    } else if s.quote || s.done || s.faint {
        look.weak
    } else {
        look.text
    };
    match s.hide {
        Hide::Tiny => {
            size = 0.01;
            color = Color32::TRANSPARENT;
        }
        Hide::Clear => color = Color32::TRANSPARENT,
        Hide::No => {}
    }
    // Folded fences leave a little room above and below the code (the label sits on top).
    let line_height = if s.fold {
        Some(0.0)
    } else if s.image_h > 0 {
        Some(s.image_h as f32)
    } else if s.collapse {
        Some(if s.fence_top { 18.0 } else { 8.0 })
    } else {
        Some(line_size * look.line_spacing)
    };
    TextFormat {
        font_id: egui::FontId::new(size, family), // check-app: allow (the note font the person picked; ui_font is the interface font)
        line_height,
        color,
        // Inline code gets a background; blocks sit on a panel drawn behind the text.
        background: if s.code && !s.block && s.hide == Hide::No { look.code_bg } else { Color32::TRANSPARENT },
        italics: s.italic || s.quote,
        underline: if s.link && !s.broken && s.hide == Hide::No { Stroke::new(1.0, look.link.gamma_multiply(0.45)) } else { Stroke::NONE },
        strikethrough: if (s.strike || s.done) && s.hide == Hide::No { Stroke::new(1.0, color) } else { Stroke::NONE },
        ..Default::default()
    }
}

/// The words of an "N links" count.
fn link_count(p: &egui::Painter, count: usize, look: &LiveLook) -> std::sync::Arc<egui::Galley> {
    p.layout_no_wrap(t!("bullet-links", count = count), rivet_look::fonts::ui_font(11.0), look.weak)
}

/// An "N links" count in `r`, naming the linking notes under the pointer (in `hit`).
#[allow(clippy::too_many_arguments)]
fn paint_link_count(ui: &egui::Ui, p: &egui::Painter, hit: Rect, r: Rect, words: std::sync::Arc<egui::Galley>, id: &str, from: &[String], look: &LiveLook) {
    p.rect_filled(r, rivet_look::theme::r_sm(), look.weak.gamma_multiply(0.14));
    p.galley(r.min + Vec2::new(6.0, 2.0), words, look.weak);
    ui.interact(hit, egui::Id::unique(("bullet-links", id)), egui::Sense::hover()).on_hover_text(from.join("\n"));
}

/// A bullet-journal signifier drawn in its box's place.
pub(super) fn sign_mark(p: &egui::Painter, r: Rect, sign: rivet_md::Sign, accent: Color32, weak: Color32) {
    use rivet_md::Sign;
    let c = r.center();
    let k = r.width() / 14.0;
    let s = Stroke::new(1.6, accent);
    match sign {
        Sign::Migrated | Sign::Scheduled => {
            let d = if sign == Sign::Migrated { 1.0 } else { -1.0 };
            p.rect_stroke(r, rivet_look::theme::r_xs(), Stroke::new(1.4, weak), egui::StrokeKind::Inside);
            p.line_segment([c + Vec2::new(-2.5 * d, -3.5) * k, c + Vec2::new(2.0 * d, 0.0) * k], s);
            p.line_segment([c + Vec2::new(2.0 * d, 0.0) * k, c + Vec2::new(-2.5 * d, 3.5) * k], s);
        }
        Sign::Cancelled => {
            p.rect_stroke(r, rivet_look::theme::r_xs(), Stroke::new(1.4, weak), egui::StrokeKind::Inside);
            let s = Stroke::new(1.6, weak);
            p.line_segment([c + Vec2::new(-3.0, -3.0) * k, c + Vec2::new(3.0, 3.0) * k], s);
            p.line_segment([c + Vec2::new(3.0, -3.0) * k, c + Vec2::new(-3.0, 3.0) * k], s);
        }
        Sign::Event => {
            p.circle_stroke(c, r.width() * 0.36, Stroke::new(1.6, accent));
        }
        Sign::Note => {
            p.line_segment([c + Vec2::new(-3.5, 0.0) * k, c + Vec2::new(3.5, 0.0) * k], Stroke::new(1.8, accent));
        }
    }
}

/// Draw bullets, check boxes, quote bars and rules over the laid-out text. Returns the byte of
/// a check box's mark when one was clicked (to tick or untick it).
pub(super) fn decorate(ui: &egui::Ui, text: &str, raw: Option<(usize, usize)>, held: Option<(usize, u8)>, out: &egui::text_edit::TextEditOutput, look: &LiveLook, under: egui::layers::ShapeIdx) -> (Vec<(Rect, Hit)>, Nodes) {
    let l = look.analyze(text, raw, held);
    let p = ui.painter().with_clip_rect(ui.clip_rect());
    let at = |c: usize| out.galley.pos_from_cursor(CCursor::new(c)).translate(out.galley_pos.to_vec2());
    let pointer = pointer_on_note(ui);
    let mut boxes = Vec::new();
    let mut glows: Vec<egui::Shape> = Vec::new();
    let mut nodes = Nodes::default();
    // Where each line starts, in characters.
    let starts: Vec<usize> = std::iter::once(0)
        .chain(text.split_inclusive('\n').scan(0, |c, l| {
            *c += l.chars().count();
            Some(*c)
        }))
        .collect();
    let line_end = |n: usize| starts.get(n + 1).map(|s| s - usize::from(*s > 0 && text.split_inclusive('\n').nth(n).is_some_and(|l| l.ends_with('\n')))).unwrap_or(starts[starts.len() - 1]);
    let all = if look.active.is_some() || look.branch.is_some() { crate::outline::bullets(text) } else { Vec::new() };
    for d in &l.decos {
        match *d {
            Deco::Bullet(c) => {
                let (a, b) = (at(c), at(c + 1));
                // Beside a picture, the dot sits by its top.
                let y = if a.height() > look.size * 4.0 { a.top() + 6.0 + look.size * 0.65 } else { a.center().y };
                let centre = Pos2::new((a.left() + b.left()) / 2.0, y);
                // A folded bullet wears a ring (what's under it is hidden).
                if l.decos.iter().any(|d| matches!(d, Deco::Fold { at, folded: true, .. } if *at == c)) {
                    p.circle_filled(centre, (look.size * 0.45).max(6.5), look.weak.gamma_multiply(0.45));
                }
                p.circle_filled(centre, (look.size * 0.17).max(2.2), look.accent);
            }
            Deco::Node { .. } if !look.journal => {}
            Deco::Node { at: c, len, line, check } => {
                // A click on the node selects the bullet, a right-click opens its menu, Ctrl+click
                // zooms into it. On a check box a plain click still ticks it.
                let (a, b) = (at(c), at(c + len));
                let y = if a.height() > look.size * 4.0 { a.top() + 6.0 + look.size * 0.65 } else { a.center().y };
                let centre = Pos2::new((a.left() + b.left()) / 2.0, y);
                let side = (look.size * 0.9).max(14.0).max(b.left() - a.left());
                let hit = Rect::from_center_size(centre, Vec2::splat(side)).intersect(out.text_clip_rect);
                let over = pointer.is_some_and(|q| hit.contains(q));
                if look.active == Some(line) {
                    // Selected: its first paragraph lit up behind the words, and a solid ring.
                    let last = crate::outline::at_line(&all, line).map(|b| b.lead_end).unwrap_or(line);
                    let bottom = at(line_end(last)).bottom();
                    let row = Rect::from_min_max(Pos2::new(centre.x - (side / 2.0).max((look.size * 0.45).max(6.5)) - 5.0, a.top() - 1.0), Pos2::new(out.text_clip_rect.right(), bottom + 1.0));
                    glows.push(egui::Shape::rect_filled(row, rivet_look::theme::r_sm(), look.accent.gamma_multiply(0.10)));
                    node_ring(&p, centre, look.size, look, true);
                } else if over && !check {
                    node_ring(&p, centre, look.size, look, false);
                }
                if over {
                    if !check {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    nodes.hover = Some(line);
                }
                boxes.push((hit, Hit::Node(line)));
            }
            Deco::Fold { .. } if !look.journal => {}
            Deco::Fold { at: c, line, folded, under, end } => {
                // A disclosure left of the bullet: shown while folded, or with the pointer on its line.
                let a = at(c);
                let row = Rect::from_min_max(Pos2::new(out.galley_pos.x - 30.0, a.top()), Pos2::new(out.response.response.rect.right(), a.bottom()));
                let hot = pointer.is_some_and(|q| row.contains(q));
                // In the gutter left of the text, between the line's handle and the bullet, so
                // showing it moves nothing.
                let centre = Pos2::new(a.left() - 9.0, a.center().y);
                let r = Rect::from_center_size(centre, Vec2::new(14.0, 16.0));
                let over = pointer.is_some_and(|q| r.contains(q));
                if folded || hot {
                    let col = if over { look.text } else { look.weak };
                    let k = 3.8;
                    let pts = if folded { vec![centre + Vec2::new(-k * 0.6, -k), centre + Vec2::new(k * 0.7, 0.0), centre + Vec2::new(-k * 0.6, k)] } else { vec![centre + Vec2::new(-k, -k * 0.6), centre + Vec2::new(k, -k * 0.6), centre + Vec2::new(0.0, k * 0.7)] };
                    p.add(egui::Shape::convex_polygon(pts, col, Stroke::NONE));
                    if over {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    let gutter = Rect::from_x_y_ranges(ui.clip_rect().x_range(), out.text_clip_rect.y_range());
                    boxes.push((r.intersect(gutter), Hit::Fold(line)));
                }
                // Folded: how many bullets it holds, at the end of its line.
                if folded && under > 0 {
                    let e = at(end);
                    let g = p.layout_no_wrap(under.to_string(), rivet_look::fonts::ui_font((look.size * 0.72).max(10.0)), look.weak);
                    let pill = Rect::from_min_size(Pos2::new(e.right() + 8.0, e.center().y - g.size().y / 2.0 - 1.0), g.size() + Vec2::new(12.0, 2.0));
                    if pill.right() < out.text_clip_rect.right() {
                        p.rect_filled(pill, rivet_look::theme::r_sm(), look.code_bg);
                        p.galley(pill.min + Vec2::new(6.0, 1.0), g, look.weak);
                    }
                }
            }
            Deco::Sign { at: c, sign } => {
                let (a, b) = (at(c), at(c + 3));
                let side = (look.size * 0.95).min(b.left() - a.left()).max(10.0);
                let r = Rect::from_center_size(Pos2::new((a.left() + b.left()) / 2.0, a.center().y), Vec2::splat(side));
                sign_mark(&p, r, sign, look.accent, look.weak);
            }
            Deco::BlockId { at: c, ref id } => {
                // Other notes linking to this bullet: how many, with their names on hover.
                if let Some(from) = look.linked.get(id).filter(|v| !v.is_empty()) {
                    let a = at(c);
                    let g = link_count(&p, from.len(), look);
                    let r = Rect::from_min_size(Pos2::new(a.left() + 8.0, a.center().y - g.size().y / 2.0 - 2.0), g.size() + Vec2::new(12.0, 4.0));
                    paint_link_count(ui, &p, r.intersect(out.text_clip_rect), r, g, id, from, look);
                }
            }
            Deco::View { at: c, key } => {
                if let Some((node, w, h)) = look.views.get(&key) {
                    let a = at(c);
                    let r = Rect::from_min_size(Pos2::new(a.left(), a.top() + 6.0), Vec2::new(*w, *h));
                    rivet_ext::ui::paint_view(&p, r, node, view_size(look.size));
                }
            }
            Deco::Image { at: c, ref src } => {
                if let Some((tex, size)) = look.images.get(src) {
                    let a = at(c);
                    // Pictures under a bullet start in line with its words, and fit beside it.
                    let room = (out.text_clip_rect.right() - a.left()).max(40.0);
                    let r = Rect::from_min_size(Pos2::new(a.left(), a.top() + 6.0), *size * (room / size.x).min(1.0));
                    p.add(egui::Shape::image(tex.id(), r, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE));
                    p.rect_stroke(r, rivet_look::theme::r_sm(), Stroke::new(1.0, look.weak.gamma_multiply(0.2)), egui::StrokeKind::Outside);
                }
            }
            Deco::Super { line, start, from, to, due, priority, done } => {
                // The whole row: a click opens its panel (the line stays rendered); the box itself
                // still ticks. Under the pointer it glows softly, with some room around the task.
                let (s0, a, b) = (at(start), at(from), at(to));
                let _ = (due, priority, done);
                let row = out.response.response.rect;
                let r = Rect::from_min_max(Pos2::new(s0.left().min(a.left()) - 10.0, a.top() - 3.0), Pos2::new(row.right() + 6.0, b.bottom() + 3.0));
                if pointer.is_some_and(|q| r.contains(q)) {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    let radius = rivet_look::theme::r_md();
                    let glow = egui::epaint::Shadow { offset: [0, 0], blur: 14, spread: 0, color: look.accent.gamma_multiply(0.22) };
                    glows.push(glow.as_shape(r, radius).into());
                    glows.push(egui::Shape::rect_filled(r, radius, look.accent.gamma_multiply(0.07)));
                    glows.push(egui::Shape::rect_stroke(r, radius, Stroke::new(1.0, look.accent.gamma_multiply(0.30)), egui::StrokeKind::Inside));
                }
                boxes.push((r, Hit::Task(line, Pos2::new(a.left() - 2.0, b.bottom() + 6.0))));
            }
            Deco::Todo { at: c, due, priority, done } => {
                let a = at(c);
                let mut x = a.left() + 10.0;
                let y = a.center().y;
                if let Some(d) = due {
                    x = super::todos::due_pill(&p, Pos2::new(x, y), d, done, look.size).right() + 6.0;
                }
                if priority != crate::tasks::Priority::None {
                    super::todos::flag(&p, Pos2::new(x + 5.0, y), super::todos::priority_color(ui.ctx(), priority, look.weak));
                }
            }
            Deco::Check { at: c, done, doing, byte } => {
                let (a, b) = (at(c), at(c + 3));
                let side = (look.size * 0.95).min(b.left() - a.left()).max(10.0);
                let r = Rect::from_center_size(Pos2::new((a.left() + b.left()) / 2.0, a.center().y), Vec2::splat(side));
                if done {
                    p.rect_filled(r, rivet_look::theme::r_xs(), look.accent);
                    let cc = r.center();
                    let s = Stroke::new(1.8, Color32::WHITE);
                    let k = side / 14.0;
                    p.line_segment([cc + Vec2::new(-3.5, 0.0) * k, cc + Vec2::new(-1.0, 2.8) * k], s);
                    p.line_segment([cc + Vec2::new(-1.0, 2.8) * k, cc + Vec2::new(3.8, -2.8) * k], s);
                } else if doing {
                    p.rect_stroke(r, rivet_look::theme::r_xs(), Stroke::new(1.4, look.accent), egui::StrokeKind::Inside);
                    p.rect_filled(Rect::from_min_max(r.min, Pos2::new(r.center().x, r.max.y)).shrink(2.5), 1.5, look.accent);
                } else {
                    p.rect_stroke(r, rivet_look::theme::r_xs(), Stroke::new(1.4, look.weak), egui::StrokeKind::Inside);
                }
                // Clickable: the editor ticks it on the next press there.
                let hit = r.expand(3.0).intersect(out.text_clip_rect);
                if pointer.is_some_and(|q| hit.contains(q)) {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                boxes.push((hit, Hit::Check(byte)));
            }
            Deco::Quote(c) => {
                let a = at(c);
                p.rect_filled(Rect::from_min_size(Pos2::new(a.left() + 1.0, a.top() + 2.0), Vec2::new(3.0, (a.height() - 4.0).max(4.0))), 1.5, look.accent.gamma_multiply(0.6));
            }
            Deco::Rule(c) => {
                let a = at(c);
                let y = a.center().y;
                let x0 = out.galley_pos.x;
                let x1 = x0 + out.galley.size().x.max(out.text_clip_rect.width() - 8.0);
                p.line_segment([Pos2::new(x0, y), Pos2::new(x1, y)], Stroke::new(1.0, look.weak.gamma_multiply(0.6)));
            }
        }
    }
    // The branch the caret or the selected node is in: a faint line down from each bullet in
    // it, through what's under that bullet, in the indent left of its children.
    if let Some(at_line) = look.branch {
        let mut chain = crate::outline::ancestors(&all, at_line);
        chain.push(at_line);
        let col = if rivet_look::theme::retro() { look.text.gamma_multiply(0.22) } else { look.weak.gamma_multiply(0.32) };
        for line in chain {
            let Some(b) = crate::outline::at_line(&all, line).filter(|b| b.children && look.zoom.is_none_or(|z| b.line > z)) else { continue };
            // The node: the middle of its dot, or of its box.
            let c = starts[line] + b.ws.chars().count();
            let (x, y) = if b.mark.is_some() { ((at(c + 2).left() + at(c + 5).left()) / 2.0, at(c + 2).center().y) } else { ((at(c).left() + at(c + b.marker.chars().count()).left()) / 2.0, at(c).center().y) };
            let (y0, y1) = (y + (look.size * 0.45).max(6.5) + 2.0, at(line_end(b.end)).bottom() - 2.0);
            if y1 - y0 > 4.0 {
                p.line_segment([Pos2::new(x, y0), Pos2::new(x, y1)], Stroke::new(1.0, col));
                nodes.guides.push(line);
            }
        }
    }
    // A code block's or table's ID is on a line of its own, which takes no room: its count goes
    // at the top of the block (left of a code block's language), or after a table's first row.
    if !look.linked.is_empty() {
        for (id, from) in text.split('\n').filter_map(crate::outline::id_line).filter_map(|id| look.linked.get_key_value(id)).filter(|(_, v)| !v.is_empty()) {
            let Some(first) = crate::outline::find(text, &format!("^{id}")) else { continue };
            let Some(block) = crate::outline::block_at(text, first) else { continue };
            let byte: usize = text.split_inclusive('\n').take(first).map(str::len).sum();
            if l.st.get(byte).is_some_and(|s| s.fold) {
                continue;
            }
            let g = link_count(&p, from.len(), look);
            let size = g.size() + Vec2::new(12.0, 4.0);
            let min = match block.kind {
                crate::outline::Kind::Code => {
                    let line = text[byte..].split('\n').next().unwrap_or("").trim_start();
                    let font = rivet_look::fonts::ui_font(11.0);
                    let lang = p.layout_no_wrap(line.trim_start_matches(['`', '~']).trim().to_lowercase(), font.clone(), look.weak).size().x + 18.0;
                    let copy = p.layout_no_wrap(t!("text-copy").into(), font, look.weak).size().x + 30.0;
                    let right = (out.galley_pos.x + out.galley.rect.width() + 10.0).max(out.response.response.rect.right());
                    Pos2::new(right - lang.max(copy) - size.x, at(starts[first]).top() - 1.0)
                }
                crate::outline::Kind::Table => {
                    let end = at(line_end(first));
                    Pos2::new(end.right() + 8.0, end.center().y - size.y / 2.0)
                }
                _ => continue,
            };
            let r = Rect::from_min_size(min, size);
            paint_link_count(ui, &p, r.intersect(out.text_clip_rect.expand2(Vec2::new(12.0, 0.0))), r, g, id, from, look);
        }
    }
    ui.painter().set(under, egui::Shape::Vec(glows));
    // Rendered links to notes open with a click.
    for link in crate::links::outgoing(text) {
        if l.st.get(link.range.start).is_none_or(|s| s.hide == Hide::No) {
            continue;
        }
        let cs = text[..link.range.start].chars().count();
        let ce = cs + text[link.range.clone()].chars().count();
        let (a, b) = (at(cs), at(ce));
        let r = if (a.center().y - b.center().y).abs() < 1.0 { Rect::from_min_max(a.left_top(), b.left_bottom()) } else { Rect::from_min_max(a.left_top(), Pos2::new(out.text_clip_rect.right(), a.bottom())) };
        let r = r.intersect(out.text_clip_rect);
        let over = pointer.is_some_and(|q| r.contains(q));
        if over {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if let Some(sec) = &link.section {
            match look.cards.get(&(link.target.to_lowercase(), sec.clone())) {
                // Gone: a dotted line under it, and why on hover.
                Some(None) => {
                    let y = r.bottom() - 2.0;
                    let mut x = r.left();
                    while x < r.right() {
                        p.line_segment([Pos2::new(x, y), Pos2::new((x + 2.0).min(r.right()), y)], Stroke::new(1.0, look.weak));
                        x += 4.0;
                    }
                    if over {
                        let words = if sec.starts_with('^') { t!("link-block-gone", note = link.target.as_str()) } else { t!("link-heading-gone", note = link.target.as_str()) };
                        egui::Tooltip::always_open(ui.ctx().clone(), ui.layer_id(), egui::Id::unique("block-link-card"), r).show(|ui| ui.label(words));
                    }
                }
                // There: where it is and its first lines.
                Some(Some(card)) if over => {
                    egui::Tooltip::always_open(ui.ctx().clone(), ui.layer_id(), egui::Id::unique("block-link-card"), r).width(340.0).show(|ui| {
                        let font = rivet_look::fonts::ui_font(12.0);
                        ui.add(egui::Label::new(egui::RichText::new(card.path.join(" › ")).font(font).color(look.weak)).truncate());
                        ui.add_space(4.0);
                        for line in &card.lines {
                            let rt = egui::RichText::new(line).color(look.text);
                            ui.add(egui::Label::new(if card.code { rt.monospace() } else { rt }).truncate());
                        }
                    });
                }
                _ => {}
            }
        }
        boxes.push((r, Hit::Link(link.target, link.section)));
    }
    (boxes, nodes)
}

#[cfg(test)]
mod tests {
    use super::shift_raw;

    #[test]
    fn edited_range_follows_typing() {
        // Typing a letter at the cursor moves it along.
        assert_eq!(shift_raw("ab\ncd", "ab\ncdx", Some((5, 5))), Some((6, 6)));
        // Enter at the end of the first line: the cursor is on the new line.
        assert_eq!(shift_raw("# ab\ncd", "# ab\n\ncd", Some((4, 4))), Some((5, 5)));
        // Backspace.
        assert_eq!(shift_raw("abc", "ab", Some((3, 3))), Some((2, 2)));
        // Text changed after the cursor leaves it where it was.
        assert_eq!(shift_raw("ab\ncd", "ab\ncdx", Some((1, 1))), Some((1, 1)));
    }
}
