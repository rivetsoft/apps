//! Text laid out for reading, as a mail message's body is: selected by dragging across its blocks,
//! a word with a double-click and a line with a triple-click, all of it with Ctrl+A, and copied
//! with Ctrl+C or the right-click menu (`clip`) as plain text in reading order. A click on a link
//! in it opens the link; a drag that starts on one selects.
//!
//! Each block is a galley the app lays out itself. Dragging across blocks is egui's own label
//! selection, so a selection runs on from these blocks into the plain labels around them. Ctrl+A is
//! this module's: it selects every block in an [`area`], the one last clicked in.

use std::ops::Range;
use std::sync::Arc;

use egui::text_selection::{CCursorRange, LabelSelectionState};
use egui::{Context, CursorIcon, Event, Galley, Id, Key, Modifiers, Pos2, Rect, Response, Sense, Ui, Vec2};

/// A link's characters in a galley, and where it goes.
pub type Link = (Range<usize>, String);

/// Which area the last click landed in, and whether Ctrl+A selected all of it.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct Focus {
    area: Option<Id>,
    all: bool,
    /// The pass the area was last drawn in: one no longer drawn has no keys.
    pass: u64,
}

/// The area being drawn this pass: its blocks' text in the order drawn.
#[derive(Clone, Default)]
struct Drawing {
    id: Option<Id>,
    all: bool,
    texts: Vec<Piece>,
}

/// One block as drawn: where, its text, and the height of its first line.
#[derive(Clone, Debug)]
struct Piece {
    rect: Rect,
    text: String,
    row: f32,
}

fn focus_id() -> Id {
    Id::unique("rivet-reading-focus")
}

fn drawing_id() -> Id {
    Id::unique("rivet-reading-drawing")
}

fn focus(ctx: &Context) -> Focus {
    ctx.data(|d| d.get_temp(focus_id())).unwrap_or_default()
}

/// True when the last click was in a reading area, so Ctrl+A is the area's: an app that has a
/// Ctrl+A of its own (Mail's pick every conversation) leaves it alone.
pub fn has_keys(ctx: &Context) -> bool {
    let f = focus(ctx);
    f.area.is_some() && f.pass + 1 >= ctx.cumulative_pass_nr()
}

/// Draw `add`'s blocks as one area for Ctrl+A.
pub fn area<R>(ui: &mut Ui, id_salt: impl egui::AsIdSalt, add: impl FnOnce(&mut Ui) -> R) -> R {
    let id = ui.make_persistent_id(id_salt);
    let ctx = ui.ctx().clone();
    let f = focus(&ctx);
    let all = f.all && f.area == Some(id);
    ctx.data_mut(|d| d.insert_temp(drawing_id(), Drawing { id: Some(id), all, texts: Vec::new() }));
    let shown = ui.scope(add);
    let drawn: Drawing = ctx.data_mut(|d| d.remove_temp(drawing_id())).unwrap_or_default();
    let rect = shown.response.rect;
    let mut f = focus(&ctx);
    let (press, escape) = ctx.input(|i| (i.pointer.primary_pressed().then(|| i.pointer.press_origin()).flatten(), i.key_pressed(Key::Escape)));
    if let Some(at) = press {
        if rect.contains(at) {
            f.area = Some(id);
            f.all = false;
        } else if f.area == Some(id) {
            f = Focus::default();
        }
    }
    if f.area == Some(id) {
        f.pass = ctx.cumulative_pass_nr();
    }
    if escape && f.area == Some(id) {
        f.all = false;
    }
    let field = ctx.memory(|m| m.focused()).is_some_and(|w| egui::text_edit::TextEditState::load(&ctx, w).is_some());
    if f.area == Some(id) && !field && ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::A)) {
        f.all = true;
        if let Some(p) = ctx.plugin_opt::<LabelSelectionState>() {
            p.lock().clear_selection();
        }
        ctx.request_repaint();
    }
    if all && f.all && f.area == Some(id) {
        let text = join(&drawn.texts);
        crate::clip::offer(&ctx, &text);
        if ctx.input(|i| i.events.iter().any(|e| matches!(e, Event::Copy | Event::Cut))) {
            ctx.copy_text(text);
        }
    }
    ctx.data_mut(|d| d.insert_temp(focus_id(), f));
    shown.inner
}

/// One block of text, given the room it takes: drawn where `allocate_exact_size` puts it, or on
/// the right of that room when it reads right to left. Returns the link clicked, if one was.
pub fn text(ui: &mut Ui, galley: Arc<Galley>, size: Vec2, links: &[Link]) -> Option<String> {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click_and_drag());
    let origin = if galley.job.halign == egui::Align::RIGHT { rect.right_top() } else { rect.min };
    show(ui, &resp, origin, galley, links)
}

/// One block of text at `origin`, laid out by the caller as part of something bigger (a table's
/// cell): it takes the pointer over `rect` as the widget `id`.
pub fn placed(ui: &mut Ui, id: Id, rect: Rect, origin: Pos2, galley: Arc<Galley>, links: &[Link]) -> Option<String> {
    let resp = ui.interact(rect, id, Sense::click_and_drag());
    show(ui, &resp, origin, galley, links)
}

fn show(ui: &mut Ui, resp: &Response, origin: Pos2, mut galley: Arc<Galley>, links: &[Link]) -> Option<String> {
    let color = ui.visuals().text_color();
    let ctx = ui.ctx().clone();
    // It takes clicks (for its links and selecting), so a screen reader lists it: as the text it is.
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, galley.text()));
    let all = ctx.data_mut(|d| {
        let drawing = d.get_temp_mut_or_default::<Drawing>(drawing_id());
        if drawing.id.is_some() {
            let row = galley.rows.first().map_or(galley.size().y, |r| r.height());
            drawing.texts.push(Piece { rect: galley.rect.translate(origin.to_vec2()), text: galley.text().to_string(), row });
        }
        drawing.all
    });
    if all {
        let everything = CCursorRange::select_all(&galley);
        egui::text_selection::visuals::paint_text_selection(&mut galley, ui.visuals(), &everything, None);
        ui.painter().galley(origin, galley.clone(), color);
        if resp.hovered() {
            ctx.set_cursor_icon(CursorIcon::Text);
        }
    } else {
        LabelSelectionState::label_text_selection(ui, resp, origin, galley.clone(), color, egui::Stroke::NONE);
    }
    let at = |pos: Pos2| link_at(&galley, pos - origin, links);
    if let Some(pos) = resp.hover_pos()
        && !resp.dragged()
        && let Some(url) = at(pos)
    {
        resp.clone().on_hover_text(&url);
        ctx.set_cursor_icon(CursorIcon::PointingHand);
    }
    if resp.clicked()
        && let Some(pos) = resp.interact_pointer_pos()
    {
        return at(pos);
    }
    None
}

/// The link under a point in a laid-out block, if the point is on its text.
pub fn link_at(galley: &Galley, rel: Vec2, links: &[Link]) -> Option<String> {
    let row = galley.rows.iter().find(|r| r.min_y() <= rel.y && rel.y <= r.max_y())?;
    let rect = row.rect();
    if rel.x < rect.left() - 1.0 || rel.x > rect.right() + 1.0 {
        return None;
    }
    let i = galley.cursor_from_pos(rel).index.0;
    links.iter().find(|(range, _)| range.contains(&i) || i > 0 && range.contains(&(i - 1))).map(|(_, url)| url.clone())
}

/// Blocks' text as one piece of plain text, the way egui joins a selection across labels: a block
/// below the last starts a new line, with an empty line between when there's more than half a line
/// of room between them; a block beside the last (a table's next cell) follows it after a space.
fn join(pieces: &[Piece]) -> String {
    let mut out = String::new();
    let mut last: Option<Rect> = None;
    for p in pieces.iter().filter(|p| !p.text.is_empty()) {
        if let Some(l) = last {
            if l.bottom() <= p.rect.top() {
                out.push('\n');
                if p.rect.top() - l.bottom() > p.row * 0.5 {
                    out.push('\n');
                }
            } else if !out.ends_with(char::is_whitespace) && !p.text.starts_with(char::is_whitespace) {
                out.push(' ');
            }
        }
        out.push_str(&p.text);
        last = Some(p.rect);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::text::{CCursor, LayoutJob, TextFormat};
    use egui::{FontId, OutputCommand, PointerButton, RawInput, vec2};

    /// Blocks of a short message, with the room above each.
    const BLOCKS: [(&str, f32); 4] = [("Ten new arrivals", 0.0), ("Read the guide today.", 12.0), ("•  first item", 12.0), ("•  second item", 4.0)];
    const LINK: Range<usize> = 9..14;

    /// A window with a label, then the blocks as a reading area, run a pass at a time.
    struct Win {
        ctx: Context,
        time: f64,
        /// Each block's galley and where it was drawn.
        drawn: Vec<(Arc<Galley>, Pos2)>,
        label: Rect,
        opened: Vec<String>,
    }

    impl Win {
        fn new() -> Win {
            let ctx = Context::default();
            crate::a11y::setup(&ctx, false);
            let mut w = Win { ctx, time: 0.0, drawn: Vec::new(), label: Rect::NOTHING, opened: Vec::new() };
            w.pass(vec![]);
            w
        }

        fn pass(&mut self, events: Vec<Event>) -> egui::FullOutput {
            self.time += 0.05;
            let raw = RawInput { time: Some(self.time), screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(600.0, 400.0))), events, ..Default::default() };
            let (drawn, label, opened) = (&mut self.drawn, &mut self.label, &mut self.opened);
            let mut out = self.ctx.run_ui(raw, |ui| {
                *label = ui.label("From Harbor Books").rect;
                ui.add_space(20.0);
                drawn.clear();
                area(ui, "body", |ui| {
                    for (i, (words, above)) in BLOCKS.iter().enumerate() {
                        ui.add_space(*above);
                        let mut job = LayoutJob::default();
                        let f = TextFormat { font_id: FontId::proportional(14.0), color: egui::Color32::WHITE, ..Default::default() };
                        let links: Vec<Link> = if i == 1 { vec![(LINK, "https://example.org/guide".into())] } else { Vec::new() };
                        job.append(words, 0.0, f);
                        let g = ui.painter().layout_job(job);
                        let at = ui.cursor().min;
                        if let Some(url) = text(ui, g.clone(), g.size(), &links) {
                            opened.push(url);
                        }
                        drawn.push((g, at));
                    }
                });
            });
            out.textures_delta.clear();
            out
        }

        /// Where character `i` of block `b` starts, halfway down its line.
        fn at(&self, b: usize, i: usize) -> Pos2 {
            let (g, origin) = &self.drawn[b];
            let r = g.pos_from_cursor(CCursor::new(i));
            *origin + vec2(r.left() + 0.5, r.center().y)
        }

        fn press(&mut self, at: Pos2, pressed: bool) -> egui::FullOutput {
            self.pass(vec![Event::PointerMoved(at), Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }])
        }

        fn click(&mut self, at: Pos2, count: usize) {
            self.pass(vec![Event::PointerMoved(at)]);
            for _ in 0..count {
                self.press(at, true);
                self.press(at, false);
            }
            self.pass(vec![]);
        }

        fn drag(&mut self, from: Pos2, to: Pos2) {
            self.pass(vec![Event::PointerMoved(from)]);
            self.press(from, true);
            for n in 1..=6 {
                self.pass(vec![Event::PointerMoved(from + (to - from) * n as f32 / 6.0)]);
            }
            self.press(to, false);
            self.pass(vec![]);
        }

        fn key(&mut self, key: Key, modifiers: Modifiers) {
            self.pass(vec![Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }]);
            self.pass(vec![]);
        }

        /// What Ctrl+C puts on the clipboard.
        fn copied(&mut self) -> Option<String> {
            let out = self.pass(vec![Event::Copy]);
            out.platform_output.commands.into_iter().find_map(|c| match c {
                OutputCommand::CopyText(t) => Some(t),
                _ => None,
            })
        }
    }

    #[test]
    fn a_drag_selects_across_blocks_and_copies_them_in_reading_order() {
        let mut w = Win::new();
        let (from, to) = (w.at(0, 0), w.at(3, BLOCKS[3].0.chars().count()));
        w.drag(from, to);
        assert_eq!(w.copied().as_deref(), Some("Ten new arrivals\n\nRead the guide today.\n\n•  first item\n•  second item"));
        assert!(w.opened.is_empty());
    }

    #[test]
    fn a_drag_from_a_link_selects_and_a_click_on_it_opens_it() {
        let mut w = Win::new();
        let (from, to) = (w.at(1, LINK.start), w.at(1, 20));
        w.drag(from, to);
        assert_eq!(w.copied().as_deref(), Some("guide today"));
        assert!(w.opened.is_empty());
        let on = w.at(1, LINK.start + 2);
        w.click(on, 1);
        assert_eq!(w.opened, ["https://example.org/guide"]);
    }

    #[test]
    fn a_double_click_selects_a_word_and_a_triple_click_its_line() {
        let mut w = Win::new();
        let word = w.at(2, 5);
        w.click(word, 2);
        assert_eq!(w.copied().as_deref(), Some("first"));
        w.pass(vec![]);
        w.time += 1.0;
        w.click(word, 3);
        assert_eq!(w.copied().as_deref(), Some("•  first item"));
    }

    #[test]
    fn ctrl_a_selects_the_area_last_clicked_in() {
        let mut w = Win::new();
        let all = "Ten new arrivals\n\nRead the guide today.\n\n•  first item\n•  second item";
        // A click outside it leaves Ctrl+A to the app, here the label's own.
        let outside = w.label.center();
        w.click(outside, 1);
        assert!(!has_keys(&w.ctx));
        w.key(Key::A, Modifiers::COMMAND);
        assert_eq!(w.copied().as_deref(), Some("From Harbor Books"));
        let inside = w.at(0, 3);
        w.click(inside, 1);
        assert!(has_keys(&w.ctx));
        w.key(Key::A, Modifiers::COMMAND);
        assert_eq!(w.copied().as_deref(), Some(all));
        // The right-click menu copies it too.
        let right = w.at(2, 4);
        w.pass(vec![Event::PointerMoved(right)]);
        let press = |pressed| Event::PointerButton { pos: right, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE };
        w.pass(vec![press(true), press(false)]);
        let menu = w.ctx.plugin::<crate::clip::TextMenu>();
        assert_eq!(menu.lock().selected, all);
        drop(menu);
        // Escape closes the menu, and then lets the selection go.
        w.key(Key::Escape, Modifiers::NONE);
        w.key(Key::Escape, Modifiers::NONE);
        w.pass(vec![]);
        assert_eq!(w.copied(), None);
    }

    #[test]
    fn a_selection_runs_on_from_a_label_into_the_blocks() {
        let mut w = Win::new();
        let (from, to) = (w.label.left_center() + vec2(1.0, 0.0), w.at(0, 3));
        w.drag(from, to);
        assert_eq!(w.copied().as_deref(), Some("From Harbor Books\n\nTen"));
    }

    #[test]
    fn blocks_join_by_where_they_sit() {
        let piece = |x: f32, y: f32, text: &str| Piece { rect: Rect::from_min_size(Pos2::new(x, y), vec2(80.0, 18.0)), text: text.into(), row: 18.0 };
        // A paragraph, a line right under it, a table row's two cells, and a paragraph after a gap.
        let pieces = [piece(0.0, 0.0, "Order 10482"), piece(0.0, 20.0, "Thank you"), piece(0.0, 60.0, "Beans"), piece(100.0, 60.0, "$18.00"), piece(0.0, 80.0, ""), piece(0.0, 120.0, "See you soon.")];
        assert_eq!(join(&pieces), "Order 10482\nThank you\n\nBeans $18.00\n\nSee you soon.");
    }
}
