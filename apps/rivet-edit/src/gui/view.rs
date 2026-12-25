//! The editor's text view: the code laid out a line at a time (`lines.rs`), drawn, clicked and
//! typed into without going through the whole file. egui's own text box copies the whole text a
//! few times a frame and walks every row of it, which a large file can't afford.
//!
//! The cursor and selection live where egui's text box keeps them (`TextEditState`), so the
//! rest of the editor reads and moves them as before. Undo is the editor's own (`History`).

use std::ops::Range;

use eframe::egui::emath::TSTransform;
use eframe::egui::text::{CCursor, CCursorRange};
use eframe::egui::{self, CursorIcon, Event, EventFilter, Id, ImeEvent, Key, Modifiers, Pos2, Rect, Response, Sense, Ui, Vec2};

use crate::lines::Cache;
use crate::text::Text;
use crate::words::is_word;

pub(crate) struct Output {
    pub response: Response,
    /// Where the text's top left is on screen.
    pub pos: Pos2,
    pub cursor_range: Option<CCursorRange>,
}

/// What the view keeps from frame to frame besides the cursor.
#[derive(Clone, Default)]
struct Kept {
    /// Where up and down keep the cursor to, across short lines.
    want_x: Option<f32>,
    /// The selection is text an input method is composing.
    composing: bool,
    /// When the cursor last moved or the text changed, for the cursor's blink.
    moved_at: f64,
    /// The last selection given to the desktop as the primary selection.
    reported: Option<(usize, usize)>,
    /// When and where the pointer was last pressed, and how many presses in a row that was.
    last_press: (f64, Pos2, u32),
    /// After a double or triple press: words (2) or lines (3), and the characters first
    /// selected, which a drag keeps while it takes in more of the same.
    drag_by: Option<(u32, usize, usize)>,
}

/// The characters of `text` from `a` to `b`.
pub(super) fn slice(text: &Text, a: usize, b: usize) -> &str {
    &text[text.byte_of(a)..text.byte_of(b)]
}

/// The start of line `c` is on, and the end (before its line break).
pub(super) fn line_around(text: &Text, c: usize) -> Range<usize> {
    let (line, _) = text.line_col(c);
    let start = text.line_start(line);
    let end = if line < text.line_count() { text.line_start(line + 1) - 1 } else { text.char_count() };
    start..end
}

/// Where a word move from `c` stops: over any spaces and punctuation, then over a word. Moves
/// stay in the line, and from its start or end go over the line break.
fn word_move(text: &Text, c: usize, forward: bool) -> usize {
    let line = line_around(text, c);
    if forward && c >= line.end {
        return (c + 1).min(text.char_count());
    }
    if !forward && c <= line.start {
        return c.saturating_sub(1);
    }
    if forward {
        let rest = slice(text, c, line.end);
        let skipped = rest.chars().take_while(|ch| !is_word(*ch)).count();
        let word = rest.chars().skip(skipped).take_while(|ch| is_word(*ch)).count();
        c + skipped + word
    } else {
        let before = slice(text, line.start, c);
        let skipped = before.chars().rev().take_while(|ch| !is_word(*ch)).count();
        let word = before.chars().rev().skip(skipped).take_while(|ch| is_word(*ch)).count();
        c - skipped - word
    }
}

/// The word (or run of other characters) at `c`, for a double click.
fn word_at(text: &Text, c: usize) -> CCursorRange {
    let line = line_around(text, c);
    let s = slice(text, line.start, line.end);
    let col = c - line.start;
    let chars: Vec<char> = s.chars().collect();
    let Some(&at) = chars.get(col).or_else(|| col.checked_sub(1).and_then(|i| chars.get(i))) else { return CCursorRange::one(CCursor::new(c)) };
    let kind = |ch: char| {
        if is_word(ch) {
            0
        } else if ch.is_whitespace() {
            1
        } else {
            2
        }
    };
    let k = kind(at);
    let mid = if col < chars.len() { col } else { col - 1 };
    let a = (0..=mid).rev().take_while(|&i| kind(chars[i]) == k).last().unwrap_or(mid);
    let b = (mid..chars.len()).take_while(|&i| kind(chars[i]) == k).last().map_or(mid, |i| i + 1);
    CCursorRange::two(CCursor::new(line.start + a), CCursor::new(line.start + b))
}

/// Put `with` in place of the selection; the cursor goes after it.
fn replace(text: &mut Text, range: &mut CCursorRange, with: &str) {
    let [a, b] = range.sorted_cursors();
    let (a, b) = (a.index.0.min(text.char_count()), b.index.0.min(text.char_count()));
    let bytes = text.byte_of(a)..text.byte_of(b);
    text.replace_range(bytes, with);
    *range = CCursorRange::one(CCursor::new(a + with.chars().count()));
}

/// Take away the characters from `a` to `b` (either way round); the cursor goes where they were.
fn delete(text: &mut Text, range: &mut CCursorRange, a: usize, b: usize) {
    *range = CCursorRange::two(CCursor::new(a.min(b)), CCursor::new(a.max(b)));
    replace(text, range, "");
}

/// Show the text, with its top left where `ui` is, at least `min_size` big, and take what's
/// clicked and typed into it. `lay` lays the text out for the part of it on screen
/// (from the text's top), and again after an edit.
pub(crate) fn show(ui: &mut Ui, id: Id, text: &mut Text, cache: &mut Cache, min_size: Vec2, filter: EventFilter, mut lay: impl FnMut(&mut Cache, &Ui, &Text, Range<f32>)) -> Output {
    let ctx = ui.ctx().clone();
    let origin = ui.cursor().min;
    let clip = ui.clip_rect();
    let view = clip.top() - origin.y..clip.bottom() - origin.y;
    lay(cache, ui, text, view.clone());
    let (_, rect) = ui.allocate_space(cache.size().max(min_size));
    let response = ui.interact(rect, id, Sense::click_and_drag());
    let now = ui.input(|i| i.time);
    let mut st = egui::TextEdit::load_state(&ctx, id).unwrap_or_default();
    let kept_id = id.with("rivet-view");
    let mut kept: Kept = ctx.data(|d| d.get_temp(kept_id)).unwrap_or_default();
    let len = text.char_count();
    let clamp = |r: CCursorRange| CCursorRange::two(CCursor::new(r.secondary.index.0.min(len)), CCursor::new(r.primary.index.0.min(len)));
    let mut range = clamp(st.cursor.char_range().unwrap_or_default());
    let before = range;
    let mut changed = false;
    let mut focused = ui.memory(|m| m.has_focus(id));
    if !focused {
        kept.composing = false;
    }

    // The pointer: a click puts the cursor there (Shift+click takes the selection to it), a drag
    // selects, a double click selects a word and a triple click the line.
    if response.hovered() {
        ctx.set_cursor_icon(CursorIcon::Text);
    }
    if let Some(p) = response.interact_pointer_pos() {
        let c = cache.char_at(p - origin);
        let shift = ui.input(|i| i.modifiers.shift);
        let unit = |presses: u32, c: usize| {
            if presses == 2 {
                word_at(text, c)
            } else {
                let line = line_around(text, c);
                CCursorRange::two(CCursor::new(line.start), CCursor::new((line.end + 1).min(len)))
            }
        };
        if response.hovered() && ui.input(|i| i.pointer.any_pressed()) {
            // A press soon after another, close by, counts on from it.
            let (delay, dist) = ctx.options(|o| (o.input_options.max_double_click_delay, o.input_options.max_click_dist));
            let (at, was, n) = kept.last_press;
            let presses = if now - at <= delay && was.distance(p) <= dist { (n % 3) + 1 } else { 1 };
            kept.last_press = (now, p, presses);
            kept.drag_by = None;
            if presses > 1 && !shift {
                range = unit(presses, c);
                let [a, b] = range.sorted_cursors();
                kept.drag_by = Some((presses, a.index.0, b.index.0));
            } else {
                range = if shift { CCursorRange::two(range.secondary, CCursor::new(c)) } else { CCursorRange::one(CCursor::new(c)) };
            }
        } else if response.dragged() {
            range = match kept.drag_by {
                // Whole words or lines, from those first selected to the one under the pointer.
                Some((presses, a, b)) => {
                    let [ua, ub] = unit(presses, c).sorted_cursors();
                    if c < a {
                        CCursorRange::two(CCursor::new(b), ua)
                    } else if c > b {
                        CCursorRange::two(CCursor::new(a), ub)
                    } else {
                        CCursorRange::two(CCursor::new(a), CCursor::new(b))
                    }
                }
                None => CCursorRange::two(range.secondary, CCursor::new(c)),
            };
        }
        if range != before || response.clicked() {
            ui.memory_mut(|m| m.request_focus(id));
            focused = true;
            kept.composing = false;
            kept.want_x = None;
        }
    }
    // Middle-click pastes the primary selection where it's clicked.
    if response.contains_pointer()
        && let Some((p, pasted)) = ui.input(|i| i.events.iter().find_map(|e| if let Event::MiddleClickPaste { pos, text } = e { Some((*pos, text.clone())) } else { None }))
    {
        let mut at = CCursorRange::one(CCursor::new(cache.char_at(p - origin)));
        replace(text, &mut at, &pasted);
        (range, changed, focused) = (at, true, true);
        ui.memory_mut(|m| m.request_focus(id));
    }

    if focused {
        ui.memory_mut(|m| m.set_focus_lock_filter(id, filter));
        if filter.tab {
            rivet_look::a11y::takes_tab(ui.ctx(), id);
        }
        for e in ui.input(|i| i.filtered_events(&filter)) {
            let old_text = text.generation();
            let vertical = matches!(e, Event::Key { key: Key::ArrowUp | Key::ArrowDown, pressed: true, .. });
            match e {
                Event::Copy if !range.is_empty() => {
                    let [a, b] = range.sorted_cursors();
                    ctx.copy_text(slice(text, a.index.0, b.index.0).to_string());
                }
                Event::Cut if !range.is_empty() => {
                    let [a, b] = range.sorted_cursors();
                    ctx.copy_text(slice(text, a.index.0, b.index.0).to_string());
                    replace(text, &mut range, "");
                }
                Event::Paste(s) => replace(text, &mut range, &s),
                Event::Text(s) if s != "\n" && s != "\r" && !kept.composing => replace(text, &mut range, &s),
                Event::Key { key, pressed: true, modifiers, .. } => key_press(text, cache, &mut range, &mut kept, &ctx, key, modifiers),
                Event::Ime(ime) => match ime {
                    ImeEvent::Preedit { text: t, .. } | ImeEvent::Commit(t) if (t.is_empty() && !kept.composing) || t == "\n" || t == "\r" => {}
                    ImeEvent::Preedit { text: t, .. } => {
                        let start = range.sorted_cursors()[0].index.0;
                        replace(text, &mut range, &t);
                        kept.composing = !t.is_empty();
                        if kept.composing {
                            range = CCursorRange::two(CCursor::new(start), range.primary);
                        }
                    }
                    ImeEvent::Commit(t) => {
                        replace(text, &mut range, &t);
                        kept.composing = false;
                    }
                    ImeEvent::DeleteSurrounding { before_chars, after_chars } => {
                        let [a, b] = range.sorted_cursors();
                        let (a, b) = (a.index.0.saturating_sub(before_chars), (b.index.0 + after_chars).min(text.char_count()));
                        delete(text, &mut range, a, b);
                    }
                    #[allow(deprecated)]
                    ImeEvent::Enabled | ImeEvent::Disabled => {}
                },
                Event::AccessKitActionRequest(egui::accesskit::ActionRequest { action: egui::accesskit::Action::ReplaceSelectedText, target_node, data: Some(egui::accesskit::ActionData::Value(s)), .. }) if target_node == id.accesskit_id() => {
                    replace(text, &mut range, &s);
                }
                _ => {}
            }
            changed |= text.generation() != old_text;
            if !vertical {
                kept.want_x = None;
            }
        }
    }
    if changed {
        lay(cache, ui, text, view.clone());
    }
    let cursor_rect = cache.rect_of(range.primary.index.0).translate(origin.to_vec2());
    if changed || range != before {
        kept.moved_at = now;
        if focused {
            ui.scroll_to_rect(cursor_rect.expand2(Vec2::new(0.0, 2.0)), None);
        }
    }

    // The selection (or the text being composed, underlined), the text, and the cursor.
    let painter = ui.painter_at(clip);
    let v = ui.visuals().clone();
    if !range.is_empty() {
        let [a, b] = range.sorted_cursors();
        paint_range(cache, origin, clip, a.index.0..b.index.0, |r| {
            if kept.composing {
                painter.line_segment([r.left_bottom(), r.right_bottom()], v.text_cursor.stroke);
            } else {
                painter.rect_filled(r, egui::CornerRadius::ZERO, v.selection.bg_fill);
            }
        });
    }
    let selected = if kept.composing {
        0..0
    } else {
        let [a, b] = range.sorted_cursors();
        a.index.0..b.index.0
    };
    cache.paint(&painter, origin, clip, v.text_color(), selected, v.selection.stroke.color);
    if focused && ui.input(|i| i.focused) {
        egui::text_selection::visuals::paint_text_cursor(ui, &painter, cursor_rect, now - kept.moved_at);
        let to_global = ctx.layer_transform_to_global(ui.layer_id()).unwrap_or_default();
        ctx.output_mut(|o| {
            o.ime = Some(egui::output::IMEOutput { purpose: egui::IMEPurpose::Normal, rect: to_global * rect.intersect(clip), cursor_rect: to_global * cursor_rect, should_interrupt_composition: false });
        });
    }

    // A screen reader gets the lines on screen, and the selection in them.
    if ctx
        .accesskit_node_builder(id, |b| {
            b.set_role(egui::accesskit::Role::MultilineTextInput);
            b.add_action(egui::accesskit::Action::ReplaceSelectedText);
        })
        .is_some()
        && let Some((start, galley)) = cache.joined(view)
    {
        let n = galley.text().chars().count();
        let at = |c: CCursor| CCursor::new(c.index.0.saturating_sub(start).min(n));
        let top = cache.line(cache.line_of(start)).map_or(0.0, |(t, _)| t);
        egui::text_selection::accesskit_text::update_accesskit_for_text_widget(&ctx, id, Some(CCursorRange::two(at(range.secondary), at(range.primary))), TSTransform::from_translation(origin.to_vec2() + Vec2::new(0.0, top)), &galley);
    }

    // The selection, once it has settled, is the desktop's primary selection.
    let sel = (!range.is_empty()).then_some((range.secondary.index.0, range.primary.index.0));
    if sel != kept.reported && !ui.input(|i| i.pointer.any_down()) {
        kept.reported = sel;
        if let Some((a, b)) = sel {
            ctx.send_cmd(egui::OutputCommand::TextSelectionSettled(slice(text, a.min(b), a.max(b)).to_string()));
        }
    }

    let mut response = response;
    if changed {
        response.mark_changed();
    }
    st.cursor.set_char_range(Some(range));
    st.store(&ctx, id);
    ctx.data_mut(|d| d.insert_temp(kept_id, kept));
    Output { response, pos: origin, cursor_range: focused.then_some(range) }
}

/// Call `f` with the rectangle of each row's part of `chars` on screen (half a row's height past
/// the end of a line the range goes on from, for its line break).
fn paint_range(cache: &Cache, origin: Pos2, clip: Rect, chars: Range<usize>, mut f: impl FnMut(Rect)) {
    let lines = cache.lines_in(clip.top() - origin.y..clip.bottom() - origin.y);
    for k in lines.start.max(cache.line_of(chars.start))..lines.end.min(cache.line_of(chars.end) + 1) {
        let Some((top, g)) = cache.line(k) else { continue };
        let mut at = cache.line_start(k);
        for (i, row) in g.rows.iter().enumerate() {
            let n = row.char_count_excluding_newline().0;
            let (rs, re) = (at, at + n);
            at = re;
            let last = i + 1 == g.rows.len();
            let (a, b) = (chars.start.max(rs), chars.end.min(re));
            // The range goes on past this row: to its end, and past a line break.
            let on = chars.end > re && chars.start <= re && !(last && k + 1 == cache.line_count());
            if a > b || (a == b && !on) || row.size.y < 0.5 {
                continue;
            }
            let x0 = row.pos.x + row.x_offset(egui::text::CharIndex(a - rs));
            let x1 = if on { row.pos.x + row.size.x + if last { row.size.y * 0.5 } else { 0.0 } } else { row.pos.x + row.x_offset(egui::text::CharIndex(b - rs)) };
            let y = top + row.pos.y;
            f(Rect::from_min_max(origin + Vec2::new(x0, y), origin + Vec2::new(x1, y + row.size.y)));
        }
    }
}

/// A key pressed in the text: moving the cursor (Shift: the selection's end), deleting, and the
/// line break, select-all and Tab egui's text box also handles.
fn key_press(text: &mut Text, cache: &Cache, range: &mut CCursorRange, kept: &mut Kept, _ctx: &egui::Context, key: Key, m: Modifiers) {
    let len = text.char_count();
    let c = range.primary.index.0;
    let [lo, hi] = range.sorted_cursors().map(|c| c.index.0);
    let word = m.alt || m.ctrl;
    let to = |range: &mut CCursorRange, at: usize| {
        let at = CCursor::new(at.min(len));
        *range = if m.shift { CCursorRange::two(range.secondary, at) } else { CCursorRange::one(at) };
    };
    match key {
        Key::ArrowLeft | Key::ArrowRight if m.is_none() && !range.is_empty() => {
            *range = CCursorRange::one(CCursor::new(if key == Key::ArrowLeft { lo } else { hi }));
        }
        Key::ArrowLeft => to(range, if word { word_move(text, c, false) } else { c.saturating_sub(1) }),
        Key::ArrowRight => to(range, if word { word_move(text, c, true) } else { c + 1 }),
        Key::ArrowUp | Key::ArrowDown if m.command => to(range, if key == Key::ArrowUp { 0 } else { len }),
        Key::ArrowUp | Key::ArrowDown => {
            let x = *kept.want_x.get_or_insert_with(|| cache.rect_of(c).left());
            to(range, cache.up_down(c, x, key == Key::ArrowDown));
        }
        Key::Home if m.ctrl => to(range, 0),
        Key::End if m.ctrl => to(range, len),
        Key::Home => to(range, cache.row_of(c).start),
        Key::End => to(range, cache.row_of(c).end),
        Key::A if m.command => *range = CCursorRange::two(CCursor::new(0), CCursor::new(len)),
        Key::Backspace | Key::Delete if !range.is_empty() => replace(text, range, ""),
        Key::W if m.ctrl && !range.is_empty() => replace(text, range, ""),
        Key::Backspace if word => delete(text, range, word_move(text, c, false), c),
        Key::Backspace => delete(text, range, c.saturating_sub(1), c),
        Key::H if m.ctrl => delete(text, range, c.saturating_sub(1), c),
        Key::Delete if word => delete(text, range, c, word_move(text, c, true)),
        Key::Delete => delete(text, range, c, (c + 1).min(len)),
        Key::W if m.ctrl => delete(text, range, word_move(text, c, false), c),
        Key::U if m.ctrl => delete(text, range, line_around(text, c).start, c),
        Key::K if m.ctrl => delete(text, range, c, line_around(text, c).end),
        Key::Enter => replace(text, range, "\n"),
        Key::Tab if !m.shift => replace(text, range, "\t"),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::syntax::Pick;

    /// A view on `text`, focused, run a frame at a time.
    struct Rig {
        ctx: egui::Context,
        text: Text,
        cache: Cache,
        id: Id,
        copied: Vec<String>,
        /// Whether the last frame told the input method where the cursor is.
        ime: bool,
        /// What the last frame drew.
        shapes: Vec<egui::epaint::ClippedShape>,
    }

    impl Rig {
        fn new(s: &str) -> Rig {
            let mut r = Rig { ctx: egui::Context::default(), text: Text::new(s.into()), cache: Cache::default(), id: Id::unique("view-test"), copied: Vec::new(), ime: false, shapes: Vec::new() };
            r.frame(Vec::new());
            r.ctx.memory_mut(|m| m.request_focus(r.id));
            r.frame(Vec::new());
            r
        }

        fn frame(&mut self, events: Vec<Event>) -> Output {
            let raw = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 600.0))), focused: true, events, ..Default::default() };
            let mut out = None;
            let (text, cache, id) = (&mut self.text, &mut self.cache, self.id);
            let mut full = self.ctx.run_ui(raw, |ui| {
                let filter = EventFilter { tab: true, horizontal_arrows: true, vertical_arrows: true, escape: true };
                out = Some(show(ui, id, text, cache, Vec2::new(800.0, 400.0), filter, |cache, ui, text, view| {
                    let colors = rivet_look::highlight::colors(egui::Color32::WHITE, egui::Color32::BLACK, egui::Color32::RED, egui::Color32::GREEN, egui::Color32::BLUE);
                    cache.update(ui, text, "a.txt", Pick::Plain, &colors, &egui::FontId::monospace(14.0), 1.0, f32::INFINITY, &[], view, None);
                }));
            });
            full.textures_delta.clear();
            self.ime = full.platform_output.ime.is_some();
            self.shapes = std::mem::take(&mut full.shapes);
            for c in full.platform_output.commands {
                if let egui::OutputCommand::CopyText(s) = c {
                    self.copied.push(s);
                }
            }
            out.unwrap()
        }

        fn keys(&mut self, keys: &[(Key, Modifiers)]) {
            for &(key, modifiers) in keys {
                self.frame(vec![Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }]);
            }
        }

        fn sel(&self) -> (usize, usize) {
            let r = egui::TextEdit::load_state(&self.ctx, self.id).and_then(|s| s.cursor.char_range()).unwrap_or_default();
            (r.secondary.index.0, r.primary.index.0)
        }

        fn put(&mut self, a: usize, b: usize) {
            let mut st = egui::TextEdit::load_state(&self.ctx, self.id).unwrap_or_default();
            st.cursor.set_char_range(Some(CCursorRange::two(CCursor::new(a), CCursor::new(b))));
            st.store(&self.ctx, self.id);
        }

        fn s(&self) -> &str {
            &self.text
        }
    }

    const NONE: Modifiers = Modifiers::NONE;
    const SHIFT: Modifiers = Modifiers::SHIFT;
    /// Ctrl as Linux sends it: also the command key.
    const CTRL: Modifiers = Modifiers { ctrl: true, command: true, ..Modifiers::NONE };

    #[test]
    fn typing_deleting_and_replacing_the_selection() {
        let mut r = Rig::new("let x = 1;\nfoo");
        r.put(4, 5);
        r.frame(vec![Event::Text("value".into())]);
        assert_eq!((r.s(), r.sel()), ("let value = 1;\nfoo", (9, 9)));
        r.keys(&[(Key::Backspace, NONE), (Key::Delete, NONE)]);
        assert_eq!(r.s(), "let valu= 1;\nfoo");
        r.keys(&[(Key::Backspace, CTRL)]);
        assert_eq!((r.s(), r.sel()), ("let = 1;\nfoo", (4, 4)));
        r.keys(&[(Key::Enter, NONE), (Key::Tab, NONE)]);
        assert_eq!(r.s(), "let \n\t= 1;\nfoo");
        // A line break typed as text is left to Enter.
        r.frame(vec![Event::Text("\n".into())]);
        assert_eq!(r.s(), "let \n\t= 1;\nfoo");
    }

    /// Tab and Shift+Tab in the editor are the editor's (Shift+Tab outdents, in the app): it keeps the keyboard,
    /// and no focus ring or frame is drawn around it, even with the keyboard ring turned on.
    #[test]
    fn tab_in_the_editor_is_typed_and_draws_no_frame_around_it() {
        let mut r = Rig::new("a\nb");
        rivet_look::a11y::setup(&r.ctx, false);
        let area = r.frame(Vec::new()).response.rect;
        let at = area.center();
        let press = |pressed| Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: NONE };
        let tab = |modifiers| Event::Key { key: Key::Tab, physical_key: None, pressed: true, repeat: false, modifiers };
        for events in [vec![Event::PointerMoved(at)], vec![press(true)], vec![press(false)], vec![], vec![tab(NONE)], vec![], vec![], vec![tab(SHIFT)], vec![], vec![], vec![tab(NONE)], vec![], vec![]] {
            r.frame(events);
            assert_eq!(rivet_kit::access::frames_around(&r.shapes, area), Vec::<Rect>::new(), "a frame around the editor");
        }
        assert!(r.ctx.memory(|m| m.has_focus(r.id)), "the editor kept the keyboard");
        assert_eq!(r.s().matches('\t').count(), 2, "both Tabs typed: {:?}", r.s());
    }

    #[test]
    fn moving_and_selecting_with_the_keyboard() {
        let mut r = Rig::new("alpha beta_2(gamma)\nxy\nsecond line here");
        r.keys(&[(Key::ArrowRight, CTRL)]);
        assert_eq!(r.sel(), (5, 5));
        r.keys(&[(Key::ArrowRight, CTRL)]);
        assert_eq!(r.sel(), (12, 12));
        r.keys(&[(Key::ArrowLeft, CTRL | SHIFT)]);
        assert_eq!(r.sel(), (12, 6));
        // Left with a selection goes to its start.
        r.keys(&[(Key::ArrowLeft, NONE)]);
        assert_eq!(r.sel(), (6, 6));
        r.keys(&[(Key::End, SHIFT)]);
        assert_eq!(r.sel(), (6, 19));
        r.keys(&[(Key::Home, NONE)]);
        assert_eq!(r.sel(), (0, 0));
        // Down keeps the column across a short line.
        r.put(15, 15);
        r.keys(&[(Key::ArrowDown, NONE)]);
        assert_eq!(r.sel(), (22, 22));
        r.keys(&[(Key::ArrowDown, NONE)]);
        assert_eq!(r.sel(), (38, 38));
        r.keys(&[(Key::ArrowDown, NONE)]);
        assert_eq!(r.sel(), (39, 39));
        r.keys(&[(Key::Home, CTRL), (Key::A, CTRL)]);
        assert_eq!(r.sel(), (0, 39));
    }

    #[test]
    fn copy_cut_and_paste() {
        let mut r = Rig::new("one two three");
        r.put(4, 7);
        r.frame(vec![Event::Copy]);
        r.frame(vec![Event::Cut]);
        assert_eq!((r.s(), r.copied.clone()), ("one  three", vec!["two".to_string(), "two".to_string()]));
        r.frame(vec![Event::Paste("2".into())]);
        assert_eq!((r.s(), r.sel()), ("one 2 three", (5, 5)));
    }

    #[test]
    fn an_input_method_composes_in_place() {
        let mut r = Rig::new("ab");
        r.put(1, 1);
        let pre = |t: &str| Event::Ime(ImeEvent::Preedit { text: t.into(), active_range_chars: None });
        r.frame(vec![pre("n")]);
        r.frame(vec![pre("ni")]);
        assert_eq!((r.s(), r.sel()), ("anib", (1, 3)));
        // Typing goes to the input method while it composes.
        r.frame(vec![Event::Text("x".into())]);
        assert_eq!(r.s(), "anib");
        r.frame(vec![Event::Ime(ImeEvent::Commit("你".into()))]);
        assert_eq!((r.s(), r.sel()), ("a你b", (2, 2)));
        // An empty preedit with nothing composing leaves the selection alone.
        r.put(0, 2);
        r.frame(vec![pre("")]);
        assert_eq!((r.s(), r.sel()), ("a你b", (0, 2)));
        assert!(r.ime);
    }

    #[test]
    fn clicks_place_the_cursor_and_select() {
        let mut r = Rig::new("first word\nsecond");
        let at = r.cache.rect_of(7).center();
        let press = |pressed: bool| Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: NONE };
        r.frame(vec![Event::PointerMoved(at)]);
        r.frame(vec![press(true)]);
        r.frame(vec![press(false)]);
        assert_eq!(r.sel(), (7, 7));
        r.frame(vec![press(true)]);
        r.frame(vec![press(false)]);
        assert_eq!(r.sel(), (6, 10));
    }

    #[test]
    fn a_drag_after_a_double_click_selects_whole_words() {
        let mut r = Rig::new("first word\nsecond line");
        let at = r.cache.rect_of(2).center();
        let press = |pos: Pos2, pressed: bool| Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: NONE };
        r.frame(vec![Event::PointerMoved(at)]);
        r.frame(vec![press(at, true)]);
        r.frame(vec![press(at, false)]);
        r.frame(vec![press(at, true)]);
        assert_eq!(r.sel(), (0, 5));
        let to = r.cache.rect_of(14).center();
        r.frame(vec![Event::PointerMoved(at + Vec2::new(20.0, 0.0))]);
        r.frame(vec![Event::PointerMoved(to)]);
        assert_eq!(r.sel(), (0, 17), "on to the end of the word under the pointer");
        r.frame(vec![Event::PointerMoved(r.cache.rect_of(3).center())]);
        assert_eq!(r.sel(), (0, 5), "back inside the first word: just that word");
        r.frame(vec![press(at, false)]);
        // A third press selects the line, and a drag goes on by lines.
        let mut r = Rig::new("one\ntwo\nthree");
        let at = r.cache.rect_of(1).center();
        r.frame(vec![Event::PointerMoved(at)]);
        for _ in 0..2 {
            r.frame(vec![press(at, true)]);
            r.frame(vec![press(at, false)]);
        }
        r.frame(vec![press(at, true)]);
        assert_eq!(r.sel(), (0, 4));
        r.frame(vec![Event::PointerMoved(r.cache.rect_of(5).center())]);
        assert_eq!(r.sel(), (0, 8));
    }
}
