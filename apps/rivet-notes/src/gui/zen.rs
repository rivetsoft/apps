//! Zen mode (F12, as in Rivet Files): only the note, its text centered at a reading width, the
//! window full screen. The sidebar, Peek, the toolbar, the status bar and the breadcrumbs go; a
//! slim bar comes down when the pointer reaches the top edge, to leave. Kept for the session only.

use rivet_i18n::t;
use std::ops::Range;

use eframe::egui::{self, Id, Rect, Stroke, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::{fonts, palette};

use super::NotesApp;

/// How close to the top edge (in points) the pointer must come to bring the bar down.
const EDGE: f32 = 6.0;
/// The bar's height.
pub(super) const BAR_H: f32 = 38.0;
/// How far below the bar the pointer may stray before it goes away.
const SLACK: f32 = 28.0;
/// On the way in, the bar shows this long (seconds), to say where it lives.
const INTRO: f64 = 1.6;
/// Dim other paragraphs: how much of their color they keep.
const DIMMED: f32 = 0.38;

pub(super) struct Zen {
    /// The window was full screen already, so leaving keeps it so.
    was_fullscreen: bool,
    /// When Zen mode came on (the window's clock).
    since: f64,
    /// The bar is down, and where it was drawn last.
    bar_open: bool,
    bar_rect: Option<Rect>,
    /// The properties stay while one is being added, renamed or typed in.
    pub(super) props_kept: bool,
    /// Nothing had Esc when the frame began (no menu, panel, question or field but the note's text).
    esc_free: bool,
}

impl NotesApp {
    pub(super) fn toggle_zen(&mut self, ctx: &egui::Context) {
        match self.zen.take() {
            Some(z) => {
                if !z.was_fullscreen {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
                }
            }
            None => {
                let was_fullscreen = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
                if !was_fullscreen {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));
                }
                self.zen = Some(Zen { was_fullscreen, since: ctx.input(|i| i.time), bar_open: false, bar_rect: None, props_kept: false, esc_free: false });
            }
        }
    }

    /// Before the frame's keys: whether Esc is Zen mode's when nothing else takes it.
    pub(super) fn zen_begin(&mut self, ctx: &egui::Context) {
        let free = self.quick.is_none()
            && self.prompt.is_none()
            && !self.prefs_open
            && self.reading.is_none()
            && self.share.is_none()
            && self.task_pop.is_none()
            && self.crash.is_none()
            && self.memories_offer.is_none()
            && !egui::Popup::is_any_open(ctx)
            && ctx.memory(|m| m.focused().is_none_or(|f| f == Id::unique("note-body")));
        if let Some(z) = self.zen.as_mut() {
            z.esc_free = free;
        }
    }

    /// After the frame: an Esc nothing used (zooming out takes it first) leaves Zen mode.
    pub(super) fn zen_end(&mut self, ctx: &egui::Context) {
        if self.zen.as_ref().is_some_and(|z| z.esc_free) && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            self.toggle_zen(ctx);
        }
    }

    /// The slim bar at the top: down while the pointer is at the top edge or on it, and for a
    /// moment on the way in.
    pub(super) fn zen_bar(&mut self, ctx: &egui::Context) {
        let title = self.doc.as_ref().map(|d| crate::vault::note_title(d.fm.as_ref(), &d.path).0).unwrap_or_else(|| self.vault_name());
        let modal = self.quick.is_some() || self.prompt.is_some() || self.prefs_open || self.reading.is_some() || self.share.is_some();
        let Some(z) = self.zen.as_mut() else { return };
        let screen = ctx.content_rect();
        let now = ctx.input(|i| i.time);
        let ptr = ctx.input(|i| i.pointer.latest_pos().filter(|_| i.pointer.has_pointer()));
        let near = ptr.is_some_and(|p| screen.contains(p) && p.y <= screen.top() + EDGE);
        let inside = matches!((ptr, z.bar_rect), (Some(p), Some(r)) if r.expand2(Vec2::new(0.0, SLACK)).contains(p));
        let intro = now - z.since < INTRO;
        if intro {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(INTRO - (now - z.since) + 0.05));
        }
        // Test hook: RIVET_NOTES_ZEN=bar keeps the bar down.
        let held = self.shot.is_some() && std::env::var("RIVET_NOTES_ZEN").as_deref() == Ok("bar");
        z.bar_open = !modal && (near || intro || held || (z.bar_open && (inside || egui::Popup::is_any_open(ctx))));
        let t = ctx.animate_bool_responsive(Id::unique("zen-bar"), z.bar_open);
        if t <= 0.0 {
            z.bar_rect = None;
            return;
        }
        let v = ctx.global_style().visuals.clone();
        let mut leave = false;
        let r = egui::Area::new(Id::unique("zen-bar-area")).order(egui::Order::Foreground).fixed_pos(screen.left_top() - Vec2::new(0.0, BAR_H * (1.0 - t))).constrain(false).show(ctx, |ui| {
            ui.multiply_opacity(t);
            let rect = Rect::from_min_size(ui.max_rect().min, Vec2::new(screen.width(), BAR_H));
            ui.painter().rect_filled(rect, 0.0, v.panel_fill); // check-app: allow (a bar flush with the window's edges)
            ui.painter().hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0, palette::mix(v.panel_fill, v.text_color(), 0.12)));
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(Vec2::new(14.0, 0.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
            child.add(egui::Label::new(egui::RichText::new(&title).font(fonts::ui_font(13.0)).color(v.weak_text_color())).truncate().selectable(false));
            child.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button(t!("zen-leave")).role(Role::Button, t!("zen-leave")).on_hover_text(t!("zen-leave-tip")).clicked() {
                    leave = true;
                }
            });
            ui.allocate_rect(rect, egui::Sense::hover());
        });
        z.bar_rect = Some(r.response.rect);
        if t < 1.0 {
            ctx.request_repaint();
        }
        if leave {
            self.toggle_zen(ctx);
        }
    }

    /// Zen mode as it is at rest, with no bar on the way in (for checks that start in it).
    pub(super) fn zen_settled(&mut self) {
        if let Some(z) = self.zen.as_mut() {
            z.since = f64::NEG_INFINITY;
        }
    }

    /// The zen bar's rect as last drawn (for checks).
    #[cfg(test)]
    pub(super) fn zen_bar_rect(&self) -> Option<Rect> {
        self.zen.as_ref().and_then(|z| z.bar_rect)
    }
}

/// The paragraph `at` (a byte) is in: its lines from where it begins (after a blank line, or a
/// line starting a list item, heading, quote or code fence) down to where the next begins.
pub(super) fn paragraph(text: &str, at: usize) -> Range<usize> {
    let mut lines = Vec::new();
    let mut s = 0;
    for l in text.split('\n') {
        lines.push(s..s + l.len());
        s += l.len() + 1;
    }
    let at = at.min(text.len());
    let i = lines.iter().position(|r| at <= r.end).unwrap_or(lines.len() - 1);
    let line = |k: usize| &text[lines[k].clone()];
    let blank = |k: usize| line(k).trim().is_empty();
    let heading = |k: usize| line(k).trim_start().starts_with('#');
    if blank(i) || heading(i) {
        return lines[i].clone();
    }
    let mut a = i;
    while a > 0 && !begins(line(a)) && !blank(a - 1) && !heading(a - 1) {
        a -= 1;
    }
    let mut b = i;
    while b + 1 < lines.len() && !blank(b + 1) && !begins(line(b + 1)) {
        b += 1;
    }
    lines[a].start..lines[b].end
}

/// A line that starts a block of its own.
fn begins(line: &str) -> bool {
    let t = line.trim_start();
    let numbered = t.find(['.', ')']).is_some_and(|k| k > 0 && t[..k].bytes().all(|c| c.is_ascii_digit()) && t[k + 1..].starts_with(' '));
    t.starts_with('#') || t.starts_with("- ") || t.starts_with("* ") || t.starts_with("+ ") || t.starts_with('>') || t.starts_with("```") || t == "-" || numbered
}

/// Dim the laid-out text outside `keep`, cutting sections at its ends.
pub(super) fn dim(job: &mut egui::text::LayoutJob, keep: Range<usize>) {
    let mut out = Vec::with_capacity(job.sections.len() + 2);
    for sec in std::mem::take(&mut job.sections) {
        let (start, end): (usize, usize) = (sec.byte_range.start.into(), sec.byte_range.end.into());
        let mut cuts = vec![start, end];
        for c in [keep.start, keep.end] {
            if c > start && c < end && job.text.is_char_boundary(c) {
                cuts.push(c);
            }
        }
        cuts.sort_unstable();
        for (k, w) in cuts.windows(2).enumerate() {
            let mut part = sec.clone();
            part.byte_range = egui::text::ByteIndex::from(w[0])..egui::text::ByteIndex::from(w[1]);
            if k > 0 {
                part.leading_space = 0.0;
            }
            if w[1] <= keep.start || w[0] >= keep.end {
                part.format.color = part.format.color.gamma_multiply(DIMMED);
                part.format.underline.color = part.format.underline.color.gamma_multiply(DIMMED);
                part.format.strikethrough.color = part.format.strikethrough.color.gamma_multiply(DIMMED);
            }
            out.push(part);
        }
    }
    job.sections = out;
}

/// Where the text's caret is, as a byte, while the note's text has the keyboard.
pub(super) fn caret_byte(ctx: &egui::Context, body: &str) -> Option<usize> {
    let id = Id::unique("note-body");
    if !ctx.memory(|m| m.has_focus(id)) {
        return None;
    }
    egui::TextEdit::load_state(ctx, id).and_then(|s| s.cursor.char_range()).map(|r| super::journal::byte_of(body, r.primary.index.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_paragraph_runs_between_blank_lines_and_block_starts() {
        let t = "# Title\nIntro line one\nline two\n\n- first\n  more of first\n- second\n\nLast.";
        let at = |s: &str| t.find(s).unwrap();
        assert_eq!(&t[paragraph(t, at("line two"))], "Intro line one\nline two");
        assert_eq!(&t[paragraph(t, at("Title"))], "# Title");
        assert_eq!(&t[paragraph(t, at("more of"))], "- first\n  more of first");
        assert_eq!(&t[paragraph(t, at("second"))], "- second");
        assert_eq!(&t[paragraph(t, at("Last"))], "Last.");
        assert_eq!(&t[paragraph(t, t.len())], "Last.");
    }

    #[test]
    fn dimming_keeps_the_paragraph_and_cuts_sections_at_its_ends() {
        let text = "One.\n\nTwo two.\n\nThree.";
        let mut job = egui::text::LayoutJob::single_section(text.to_string(), egui::TextFormat { color: egui::Color32::WHITE, ..Default::default() });
        let keep = paragraph(text, text.find("two").unwrap());
        dim(&mut job, keep.clone());
        for s in &job.sections {
            let r: Range<usize> = s.byte_range.start.into()..s.byte_range.end.into();
            let kept = r.start >= keep.start && r.end <= keep.end;
            assert_eq!(s.format.color == egui::Color32::WHITE, kept, "{:?}", &text[r]);
        }
        assert_eq!(job.sections.len(), 3);
    }
}
