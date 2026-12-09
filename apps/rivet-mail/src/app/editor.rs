//! The text of a message as it's written: plain text whose Markdown marks are drawn as what they
//! mean. On the line with the cursor the marks show faintly; elsewhere they fold away, and list
//! and quote marks become bullets and bars. In plain-text mode it's drawn as typed.

use eframe::egui::{self, Color32, Stroke, Vec2, text::CCursor, text::LayoutJob, text::TextFormat};
use rivet_mailbox::markup::{Kind, inline, line_kind};

/// The colors and size the text is drawn in.
pub(super) struct Look {
    pub size: f32,
    pub text: Color32,
    pub weak: Color32,
    pub link: Color32,
}

impl Look {
    pub fn of(ui: &egui::Ui, accent: Color32) -> Look {
        let v = ui.visuals();
        Look { size: 14.5, text: v.text_color(), weak: v.weak_text_color(), link: accent }
    }
}

/// The line (0-based) a character is on.
pub(super) fn line_of(text: &str, at: usize) -> usize {
    text.chars().take(at).filter(|c| *c == '\n').count()
}

/// The text laid out: \`raw\` is the line the cursor is on, whose marks show.
pub(super) fn job(text: &str, plain: bool, raw: Option<usize>, look: &Look) -> LayoutJob {
    let mut job = LayoutJob { text: text.to_string(), ..Default::default() };
    let font = rivet_look::fonts::ui_font(look.size);
    let base = TextFormat { line_height: Some(font.size * 1.45), font_id: font, color: look.text, ..Default::default() };
    if plain {
        job.sections.push(egui::text::LayoutSection { leading_space: 0.0, byte_range: egui::text::ByteIndex(0)..egui::text::ByteIndex(text.len()), format: base });
        return job;
    }
    let mut push = |range: std::ops::Range<usize>, f: TextFormat| {
        if !range.is_empty() {
            job.sections.push(egui::text::LayoutSection { leading_space: 0.0, byte_range: egui::text::ByteIndex(range.start)..egui::text::ByteIndex(range.end), format: f });
        }
    };
    let hidden = TextFormat { font_id: rivet_look::fonts::ui_font(1.0), color: Color32::TRANSPARENT, line_height: base.line_height, ..Default::default() };
    let mut at = 0;
    for (n, line) in text.split('\n').enumerate() {
        let here = raw == Some(n);
        let kind = line_kind(line);
        let (mark_end, quote) = match kind {
            Kind::Bullet(e) | Kind::Numbered(_, e) => (e, false),
            Kind::Quote(e) => (e, true),
            _ => (0, false),
        };
        let faint = TextFormat { color: look.weak, ..base.clone() };
        // A bullet's or a quote's mark keeps its room, cleared, for the bullet or bar drawn there.
        let mark = match kind {
            Kind::Bullet(_) | Kind::Quote(_) if !here => TextFormat { color: Color32::TRANSPARENT, ..base.clone() },
            Kind::Numbered(..) => TextFormat { color: look.weak, ..base.clone() },
            _ => faint.clone(),
        };
        push(at..at + mark_end, mark);
        let body = &line[mark_end..];
        // A signature's picture line names a file; it's drawn as a note, not as a link.
        if mark_end == 0 && rivet_mailbox::signature::picture_line(line).is_some() {
            push(at..at + line.len(), TextFormat { italics: true, ..faint.clone() });
            at += line.len();
            if at < text.len() {
                push(at..at + 1, base.clone());
                at += 1;
            }
            continue;
        }
        for p in inline(body) {
            let r = at + mark_end + p.range.start..at + mark_end + p.range.end;
            let f = if p.mark {
                if here { faint.clone() } else { hidden.clone() }
            } else {
                let mut f = base.clone();
                if p.bold {
                    f.font_id.family = rivet_look::live::editor_bold_family();
                }
                f.italics = p.italic || quote;
                if p.link.is_some() {
                    f.color = look.link;
                    f.underline = Stroke::new(1.0, look.link.gamma_multiply(0.5));
                } else if quote {
                    f.color = look.weak;
                }
                f
            };
            push(r, f);
        }
        at += line.len();
        if at < text.len() {
            push(at..at + 1, base.clone());
            at += 1;
        }
    }
    job
}

/// Bullets and quote bars, drawn where their marks were cleared (not on the cursor's line).
pub(super) fn decorate(ui: &egui::Ui, text: &str, plain: bool, raw: Option<usize>, out: &egui::text_edit::TextEditOutput, look: &Look) {
    if plain {
        return;
    }
    let p = ui.painter().with_clip_rect(ui.clip_rect());
    let pos = |c: usize| out.galley.pos_from_cursor(CCursor::new(c)).translate(out.galley_pos.to_vec2());
    let mut chars = 0;
    for (n, line) in text.split('\n').enumerate() {
        let start = chars;
        chars += line.chars().count() + 1;
        if raw == Some(n) {
            continue;
        }
        let lead = line.chars().take_while(|c| c.is_whitespace()).count();
        match line_kind(line) {
            Kind::Bullet(_) => {
                let r = pos(start + lead);
                p.circle_filled(egui::pos2(r.left() + 3.5, r.center().y), 2.6, look.text);
            }
            Kind::Quote(_) => {
                let r = pos(start + lead);
                p.line_segment([egui::pos2(r.left() + 2.0, r.top() + 1.0), egui::pos2(r.left() + 2.0, r.bottom() - 1.0)], Stroke::new(2.5, look.weak.gamma_multiply(0.6)));
            }
            _ => {}
        }
    }
}

/// The editor's formatting, from the bar or the keyboard.
pub(super) use rivet_md::format::Fmt;

/// Formatting asked for from the keyboard while the text has the cursor: Ctrl+B, Ctrl+I,
/// Ctrl+K, Shift+Ctrl+7 and 8 for lists and Shift+Ctrl+9 for a quote.
pub(super) fn keys(ui: &egui::Ui) -> Option<Fmt> {
    ui.input_mut(|i| {
        let cmd = egui::Modifiers::COMMAND;
        let shift = egui::Modifiers::COMMAND | egui::Modifiers::SHIFT;
        if i.consume_key(cmd, egui::Key::B) {
            Some(Fmt::Bold)
        } else if i.consume_key(cmd, egui::Key::I) {
            Some(Fmt::Italic)
        } else if i.consume_key(cmd, egui::Key::K) {
            Some(Fmt::Link)
        } else if i.consume_key(shift, egui::Key::Num8) {
            Some(Fmt::Bullet)
        } else if i.consume_key(shift, egui::Key::Num7) {
            Some(Fmt::Numbered)
        } else if i.consume_key(shift, egui::Key::Num9) {
            Some(Fmt::Quote)
        } else {
            None
        }
    })
}

/// Apply \`f\` to the text box \`id\`'s text at its selection, keeping the selection on the result.
pub(super) fn apply(ctx: &egui::Context, id: egui::Id, text: &mut String, f: Fmt) {
    let mut st = egui::TextEdit::load_state(ctx, id).unwrap_or_default();
    let n = text.chars().count();
    let (a, b) = st.cursor.char_range().map(|r| (r.primary.index.0.min(r.secondary.index.0), r.primary.index.0.max(r.secondary.index.0))).unwrap_or((n, n));
    let (t, (na, nb)) = rivet_md::format::apply(text, (a, b), f);
    *text = t;
    st.cursor.set_char_range(Some(egui::text::CCursorRange::two(CCursor::new(na), CCursor::new(nb))));
    st.store(ctx, id);
    ctx.memory_mut(|m| m.request_focus(id));
}

/// A button of the formatting bar.
pub(super) fn fmt_button(ui: &mut egui::Ui, icon: Option<&egui::TextureHandle>, text: egui::RichText, tip: &str) -> bool {
    let fg = ui.visuals().text_color();
    let b = match icon {
        Some(t) => egui::Button::image(egui::Image::from_texture(t).fit_to_exact_size(Vec2::splat(15.0)).tint(fg)),
        None => egui::Button::new(text),
    };
    ui.add(b.frame_when_inactive(false).min_size(Vec2::new(28.0, 26.0)).corner_radius(rivet_look::theme::r_sm())).on_hover_text(tip).clicked()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_fold_away_off_the_cursor_line() {
        let look = Look { size: 14.0, text: Color32::WHITE, weak: Color32::GRAY, link: Color32::BLUE };
        let t = "a **b**\n- c";
        let j = job(t, false, Some(1), &look);
        // Every byte is laid out once, in order.
        let mut at = 0;
        for s in &j.sections {
            assert_eq!(s.byte_range.start.0, at);
            at = s.byte_range.end.0;
        }
        assert_eq!(at, t.len());
        let hidden = j.sections.iter().filter(|s| s.format.font_id.size < 2.0).count();
        assert_eq!(hidden, 2, "the ** pair on the line without the cursor");
        assert_eq!(line_of(t, 9), 1);
        assert_eq!(job(t, true, None, &look).sections.len(), 1);
    }
}
