//! An event's details, shown when it's clicked: when it is in words, how it repeats, its
//! calendar, its place, a Join button for its online meeting with the numbers to dial in, the
//! people on it with their answers, and its notes drawn as formatted text with links that open,
//! the service's joining instructions folded away. When you're invited through the calendar's
//! account, Yes, Maybe and No answer it (for a repeating one, this occurrence or every one), and
//! the next sync tells the organizer. Edit opens the
//! editor; nothing else here changes the event but Delete.

use std::path::PathBuf;

use chrono::{Datelike, Duration, Local};
use eframe::egui::{self, Color32, Vec2};
use rivet_cal::meeting::{self, Meeting};
use rivet_cal::{Answer, Event, Occurrence, Person};
use rivet_look::dialog::{self, Answer as Reply, Question};
use rivet_look::fonts::ui_font;
use rivet_look::reading;
use rivet_look::theme::r_xs;
use rivet_look::widgets;
use rivet_look::windows::{self, WinState};

use super::CalendarApp;
use crate::t;

/// People listed before "Show All".
const FEW: usize = 4;

/// The event whose details are open.
#[derive(Clone, Debug)]
pub struct Details {
    pub o: Occurrence,
    pub uid: String,
    pub dir: PathBuf,
    /// Every person listed, not only the first few.
    pub everyone: bool,
    /// The service's joining instructions, unfolded.
    pub joining: bool,
    /// Asking before deleting, and whether for every occurrence.
    pub confirm: bool,
    pub every: bool,
    /// The address the calendar's account goes by, which an invitation to you names.
    pub me: Option<String>,
    /// For a repeating invitation: an answer is for every occurrence (else only this one).
    pub answer_every: bool,
}

impl Details {
    pub fn new(o: &Occurrence, ev: &Event, dir: PathBuf, me: Option<String>) -> Details {
        Details { o: o.clone(), uid: ev.uid.clone(), dir, everyone: false, joining: false, confirm: false, every: false, me, answer_every: true }
    }
}

pub fn new_win() -> WinState {
    WinState::new(43, Vec2::new(460.0, 660.0))
}

/// Whether notes are HTML (as Google writes them once they're formatted) rather than plain text.
pub fn is_html(text: &str) -> bool {
    let t = text.to_ascii_lowercase();
    ["<br", "<p>", "<p ", "<a ", "<b>", "<i>", "<u>", "<ul", "<ol", "<li", "<div", "<span", "</"].iter().any(|tag| t.contains(tag)) && t.contains('>')
}

/// Notes as formatted text: HTML made into blocks, plain text a block a line, links in both.
pub fn doc_of(text: &str) -> rivet_html::Doc {
    if is_html(text) { rivet_html::convert(text) } else { rivet_html::from_text(text) }
}

/// The notes to show and the joining instructions folded out of them (when there's a meeting to
/// join, so the Join button stands for them). The notes themselves are never changed.
pub fn notes_and_joining(description: &str, meeting: Option<&Meeting>) -> (String, Option<String>) {
    match meeting.and_then(|_| meeting::fold(description)) {
        Some((before, block, after)) => {
            let shown = [before, after].into_iter().filter(|s| !s.trim().is_empty()).collect::<Vec<_>>().join("\n\n");
            (shown, Some(block))
        }
        None => (description.trim().to_string(), None),
    }
}

/// A link as a person reads it: its host and path, without the scheme or a long query.
fn short_link(url: &str) -> String {
    let s = url.trim_start_matches("https://").trim_start_matches("http://");
    let s = s.split(['?', '#']).next().unwrap_or(s).trim_end_matches('/');
    // A long path (a Teams link's) reads as its host alone.
    match s.split_once('/') {
        Some((host, _)) if s.chars().count() > 44 => format!("{host}/…"),
        _ => s.to_string(),
    }
}

/// An answer in words, and its color.
fn answer_words(a: Answer, ctx: &egui::Context, weak: Color32) -> (&'static str, Color32) {
    let s = rivet_look::theme::status(ctx);
    match a {
        Answer::Yes => (t!("answer-accepted"), s.success),
        Answer::No => (t!("answer-declined"), s.danger),
        Answer::Maybe => (t!("answer-maybe"), s.warning),
        Answer::Waiting => (t!("answer-waiting"), weak),
    }
}

/// How many said what: "3 accepted · 1 declined · 2 no reply".
pub fn answers_line(people: &[Person]) -> String {
    let count = |a: Answer| people.iter().filter(|p| p.answer == a).count();
    let said = |a: Answer, n: usize| match a {
        Answer::Yes => t!("answers-accepted", count = n),
        Answer::No => t!("answers-declined", count = n),
        Answer::Maybe => t!("answers-maybe", count = n),
        Answer::Waiting => t!("answers-waiting", count = n),
    };
    let parts: Vec<String> = [Answer::Yes, Answer::No, Answer::Maybe, Answer::Waiting].into_iter().filter(|a| count(*a) > 0).map(|a| said(a, count(a))).collect();
    parts.join(" · ")
}

/// Set when a link in an event was one Calendar doesn't open, for the window to say so once.
pub(super) static LINK_REFUSED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn open(url: &str, checking: bool) {
    if checking {
        return;
    }
    if rivet_html::opens_outside(url) {
        let _ = rivet_xdg::launch::open_url(url);
    } else {
        LINK_REFUSED.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

/// One block of formatted text, wrapped to the room it has; the link clicked, if one was.
fn draw_spans(ui: &mut egui::Ui, spans: &[rivet_html::Span], prefix: &str, size: f32, color: Color32, strong: bool) -> Option<String> {
    let v = ui.visuals().clone();
    let width = ui.available_width().max(40.0);
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = width;
    let fmt = |bold: bool, italic: bool, mono: bool, link: bool| {
        let font = if mono { egui::FontId::monospace(size - 1.0) } else { ui_font(size) };
        let c = if link {
            v.hyperlink_color
        } else if bold || strong {
            v.strong_text_color()
        } else {
            color
        };
        egui::TextFormat { font_id: font, color: c, italics: italic, underline: if link { egui::Stroke::new(1.0, v.hyperlink_color) } else { egui::Stroke::NONE }, ..Default::default() }
    };
    if !prefix.is_empty() {
        job.append(prefix, 0.0, fmt(false, false, false, false));
    }
    let mut links: Vec<reading::Link> = Vec::new();
    for s in spans {
        if s.text.is_empty() {
            continue;
        }
        let start = job.text.chars().count();
        job.append(&s.text, 0.0, fmt(s.bold, s.italic, s.mono, s.link.is_some()));
        if let Some(u) = &s.link {
            links.push((start..job.text.chars().count(), u.clone()));
        }
    }
    let galley = ui.painter().layout_job(job);
    let size = galley.size();
    reading::text(ui, galley, size, &links)
}

/// Notes drawn as formatted text; the link clicked, if one was.
fn draw_doc(ui: &mut egui::Ui, doc: &rivet_html::Doc, size: f32, color: Color32) -> Option<String> {
    let mut clicked = None;
    for b in &doc.blocks {
        if b.is_gap() {
            ui.add_space(6.0);
            continue;
        }
        let hit = match &b.kind {
            rivet_html::Kind::Heading(_) => draw_spans(ui, &b.spans, "", size + 1.0, color, true),
            rivet_html::Kind::Item(depth, mark) => {
                let indent = "    ".repeat(depth.saturating_sub(1) as usize);
                draw_spans(ui, &b.spans, &format!("{indent}{mark} "), size, color, false)
            }
            rivet_html::Kind::Rule => {
                ui.separator();
                None
            }
            rivet_html::Kind::Image(_) => None,
            rivet_html::Kind::Table(rows) => {
                let mut hit = None;
                for row in rows {
                    let spans: Vec<rivet_html::Span> = row.iter().enumerate().flat_map(|(k, c)| (if k > 0 { vec![rivet_html::Span { text: "  ".into(), ..Default::default() }] } else { Vec::new() }).into_iter().chain(c.spans.iter().cloned())).collect();
                    hit = hit.or(draw_spans(ui, &spans, "", size, color, false));
                }
                hit
            }
            rivet_html::Kind::Pre => {
                let spans: Vec<rivet_html::Span> = b.spans.iter().map(|s| rivet_html::Span { mono: true, ..s.clone() }).collect();
                draw_spans(ui, &spans, "", size, color, false)
            }
            rivet_html::Kind::Para => draw_spans(ui, &b.spans, if b.quote > 0 { "▍ " } else { "" }, size, color, false),
        };
        clicked = clicked.or(hit);
    }
    clicked
}

/// A heading over a part of the details.
fn heading(ui: &mut egui::Ui, text: &str) {
    ui.add_space(6.0);
    ui.label(egui::RichText::new(text).font(ui_font(12.5)).color(ui.visuals().weak_text_color()));
}

/// What a click in the details asks for.
enum Do {
    Edit,
    Delete,
    Close,
    Answer(Answer),
}

impl CalendarApp {
    /// The details of an occurrence.
    pub(super) fn show_details(&mut self, o: &Occurrence) {
        let Some(ev) = self.store.event(o) else { return };
        let Some(cal) = self.store.calendars.get(o.cal) else { return };
        // Checks: RIVET_CALENDAR_ME=ADDRESS answers as that address.
        let me = match std::env::var("RIVET_CALENDAR_ME").ok().filter(|_| self.shot.is_some()) {
            Some(me) => Some(me),
            None => rivet_cal::caldav::address_of(&cal.dir),
        };
        self.details = Some(Details::new(o, ev, cal.dir.clone(), me));
        self.details_win = new_win();
    }

    /// The details' occurrence, found again after the calendars were read again (its place among
    /// them may have changed); None when it's gone.
    fn details_event(&mut self) -> Option<Event> {
        let d = self.details.as_ref()?;
        if let Some(ev) = self.store.event(&d.o).filter(|e| e.uid == d.uid)
            && self.store.calendars.get(d.o.cal).is_some_and(|c| c.dir == d.dir)
        {
            return Some(ev.clone());
        }
        let (uid, original, day, dir) = (d.uid.clone(), d.o.original.clone(), d.o.start.date(), d.dir.clone());
        let found = self.occurrences(day - Duration::days(1), day + Duration::days(2)).into_iter().find(|o| o.original == original && self.store.event(o).is_some_and(|e| e.uid == uid) && self.store.calendars.get(o.cal).is_some_and(|c| c.dir == dir));
        let o = found?;
        let ev = self.store.event(&o).cloned();
        if let Some(d) = self.details.as_mut() {
            d.o = o;
        }
        ev
    }

    /// The rule an occurrence repeats by: its event's, or its series' for a changed one.
    fn rule_of(&self, o: &Occurrence, ev: &Event) -> Option<String> {
        if ev.recurrence_id.is_some() {
            let cal = self.store.calendars.get(o.cal)?;
            return cal.items.get(o.item)?.events.iter().find(|e| e.uid == ev.uid && e.recurrence_id.is_none()).and_then(|e| e.rrule.clone());
        }
        ev.rrule.clone()
    }

    pub(super) fn details_window(&mut self, ctx: &egui::Context) {
        if self.details.is_none() || self.editor.is_some() {
            return;
        }
        let Some(ev) = self.details_event() else {
            self.details = None;
            return;
        };
        let Some(d) = self.details.clone() else { return };
        let o = d.o.clone();
        let Some(cal) = self.store.calendars.get(o.cal) else { return };
        let (cal_name, read_only) = (cal.name.clone(), cal.read_only);
        let color = self.color_of(o.cal);
        let also = self.in_calendars(&o);
        let checking = self.shot.is_some();
        let meeting = meeting::of(&ev);
        let rule = self.rule_of(&o, &ev);
        let when = rivet_cal::face::span_words(o.start, o.end, o.all_day, self.s.clock_24, Local::now().year());
        let repeats = rule.as_deref().map(|r| rivet_cal::face::repeat_words(r, o.start.date(), ev.start.zone()));
        let people = ev.people();
        let mine = if read_only { None } else { d.me.as_deref().and_then(|me| ev.answer_of(me)) };
        let repeating = ev.rrule.is_some() || ev.recurrence_id.is_some() || o.repeats;
        let (notes, joining) = notes_and_joining(&ev.description, meeting.as_ref());
        let notes_doc = (!notes.trim().is_empty()).then(|| doc_of(&notes));
        let place = ev.location.trim().to_string();
        // The place said again only when it isn't the meeting's link or its service's name.
        let place_shown = !place.is_empty() && !meeting.as_ref().is_some_and(|m| place.contains(&m.url) || place.eq_ignore_ascii_case(&format!("{} Meeting", m.service.name())) || place.eq_ignore_ascii_case(m.service.name()));
        let place_link = meeting::links(&place).into_iter().next().filter(|u| place.trim() == u);
        let title = if ev.summary.trim().is_empty() { t!("untitled").to_string() } else { ev.summary.trim().to_string() };
        let mut act: Option<Do> = None;
        let mut copy: Option<String> = None;
        let mut d = d;
        let chrome = windows::Chrome { title: t!("editor-title").into(), icon: None, close: None, flush: false };
        let area = ctx.content_rect().shrink(16.0);
        let mut win = std::mem::replace(&mut self.details_win, WinState::new(43, Vec2::ZERO));
        let shown = windows::show(ctx, &mut win, &chrome, area, Vec2::new(360.0, 320.0), |ui| {
            let v = ui.visuals().clone();
            let weak = v.weak_text_color();
            let foot = 44.0;
            let body = (ui.available_height() - foot).max(80.0);
            egui::ScrollArea::vertical().max_height(body).auto_shrink([false, false]).show(ui, |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                reading::area(ui, ("calendar-details", &d.uid), |ui| {
                    // Its title, by its calendar's color.
                    ui.horizontal_top(|ui| {
                        let (r, _) = ui.allocate_exact_size(Vec2::new(12.0, 22.0), egui::Sense::hover());
                        ui.painter().rect_filled(egui::Rect::from_center_size(r.center(), Vec2::splat(12.0)), r_xs(), color);
                        ui.vertical(|ui| {
                            ui.add(egui::Label::new(egui::RichText::new(&title).font(ui_font(18.0)).color(v.strong_text_color())).wrap());
                            if ev.cancelled() {
                                widgets::tag(ui, t!("canceled"), rivet_look::theme::status(ui.ctx()).danger);
                            }
                            ui.label(egui::RichText::new(&when).font(ui_font(14.0)).color(v.text_color()));
                            if let Some(r) = &repeats {
                                ui.label(egui::RichText::new(r).font(ui_font(13.0)).color(weak));
                            }
                        });
                    });
                    // Join, with the link and the numbers to dial in.
                    if let Some(m) = &meeting {
                        ui.add_space(6.0);
                        let label = t!("join", service = if matches!(m.service, meeting::Service::Other) { t!("meeting") } else { m.service.name() });
                        if widgets::text_button(ui, &label, true, 34.0).on_hover_text(&m.url).clicked() {
                            open(&m.url, checking);
                        }
                        ui.horizontal_wrapped(|ui| {
                            ui.label(egui::RichText::new(short_link(&m.url)).font(ui_font(12.5)).color(weak));
                            widgets::quiet(ui, |ui| {
                                if ui.button(egui::RichText::new(t!("copy-link")).font(ui_font(12.5))).clicked() {
                                    copy = Some(m.url.clone());
                                }
                            });
                        });
                        for dial in &m.dial {
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                let n = ui.add(egui::Label::new(egui::RichText::new(&dial.number).font(ui_font(13.0)).color(v.hyperlink_color)).sense(egui::Sense::click()));
                                if n.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(t!("call")).clicked() {
                                    open(&dial.uri, checking);
                                }
                                let mut rest: Vec<String> = Vec::new();
                                if !dial.region.is_empty() {
                                    rest.push(dial.region.clone());
                                }
                                if !dial.pin.is_empty() {
                                    rest.push(t!("pin", pin = dial.pin.as_str()));
                                }
                                if !rest.is_empty() {
                                    ui.label(egui::RichText::new(rest.join(" · ")).font(ui_font(12.5)).color(weak));
                                }
                            });
                        }
                    }
                    // Your answer, when you're invited.
                    if let Some(was) = mine {
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(t!("reply-going")).font(ui_font(13.0)).color(weak));
                            let mut now = was;
                            widgets::segmented(ui, &mut now, &[(Answer::Yes, t!("reply-yes")), (Answer::Maybe, t!("reply-maybe")), (Answer::No, t!("reply-no"))]);
                            if now != was {
                                act = Some(Do::Answer(now));
                            }
                        });
                        if repeating {
                            widgets::segmented(ui, &mut d.answer_every, &[(false, t!("this-one")), (true, t!("every-one"))]);
                        }
                    }
                    ui.add_space(4.0);
                    egui::Grid::new("details-rows").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
                        ui.label(egui::RichText::new(t!("field-calendar")).font(ui_font(13.0)).color(weak));
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(Vec2::splat(10.0), egui::Sense::hover());
                            ui.painter().circle_filled(r.center(), 5.0, color);
                            ui.label(egui::RichText::new(also.clone().unwrap_or_else(|| cal_name.clone())).font(ui_font(13.0)));
                        });
                        ui.end_row();
                        if place_shown {
                            ui.label(egui::RichText::new(t!("field-place")).font(ui_font(13.0)).color(weak));
                            match &place_link {
                                Some(u) => {
                                    if ui.add(egui::Label::new(egui::RichText::new(short_link(u)).font(ui_font(13.0)).color(v.hyperlink_color)).sense(egui::Sense::click())).on_hover_text(u).clicked() {
                                        open(u, checking);
                                    }
                                }
                                None => {
                                    ui.add(egui::Label::new(egui::RichText::new(&place).font(ui_font(13.0))).wrap());
                                }
                            }
                            ui.end_row();
                        }
                    });
                    // The people, with their answers.
                    if !people.is_empty() {
                        heading(ui, &t!("guests", count = people.len()));
                        ui.label(egui::RichText::new(answers_line(&people)).font(ui_font(12.5)).color(weak));
                        let shown = if d.everyone || people.len() <= FEW + 1 { people.len() } else { FEW };
                        for p in people.iter().take(shown) {
                            ui.horizontal(|ui| {
                                widgets::avatar(ui, 26.0, p.shown(), widgets::avatar_color(&p.email));
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 0.0;
                                    let name = if p.organizer {
                                        t!("guest-organizer", name = p.shown())
                                    } else if p.optional {
                                        t!("guest-optional", name = p.shown())
                                    } else {
                                        p.shown().to_string()
                                    };
                                    ui.label(egui::RichText::new(name).font(ui_font(13.0)).color(v.text_color()));
                                    let (words, c) = answer_words(p.answer, ui.ctx(), weak);
                                    let line = if p.name.is_empty() { words.to_string() } else { format!("{words} · {}", p.email) };
                                    // The answer by a dot in its color, its words as quiet as the address.
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 5.0;
                                        let (r, _) = ui.allocate_exact_size(Vec2::new(7.0, 14.0), egui::Sense::hover());
                                        ui.painter().circle_filled(r.center(), 3.5, c);
                                        ui.label(egui::RichText::new(line).font(ui_font(12.0)).color(weak));
                                    });
                                });
                            });
                        }
                        if shown < people.len() {
                            widgets::quiet(ui, |ui| {
                                if ui.button(t!("show-all", count = people.len())).clicked() {
                                    d.everyone = true;
                                }
                            });
                        }
                    }
                    // The notes, with the joining instructions folded away.
                    if notes_doc.is_some() || joining.is_some() {
                        heading(ui, t!("field-notes"));
                        if let Some(doc) = &notes_doc
                            && let Some(u) = draw_doc(ui, doc, 13.5, v.text_color())
                        {
                            open(&u, checking);
                        }
                        if let Some(block) = &joining {
                            widgets::quiet(ui, |ui| {
                                let label = if d.joining { t!("joining-hide") } else { t!("joining-show") };
                                if ui.button(egui::RichText::new(label).font(ui_font(12.5))).clicked() {
                                    d.joining = !d.joining;
                                }
                            });
                            if d.joining
                                && let Some(u) = draw_doc(ui, &doc_of(block), 12.5, weak)
                            {
                                open(&u, checking);
                            }
                        }
                    }
                });
            });
            ui.separator();
            ui.horizontal(|ui| {
                if !read_only && ui.add(rivet_look::widgets::with_role(ui, egui::Button::new(t!("button-delete")), rivet_look::glow::Role::Danger)).clicked() {
                    act = Some(Do::Delete);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if !read_only && ui.button(t!("edit")).on_hover_text(t!("tip-with-keys", tip = t!("edit"), keys = "E")).clicked() {
                        act = Some(Do::Edit);
                    }
                });
            });
        });
        self.details_win = win;
        if let Some(u) = copy {
            ctx.copy_text(u);
            self.note = Some(t!("link-copied").into());
        }
        if !shown.open {
            act = Some(Do::Close);
        }
        if matches!(act, Some(Do::Delete)) {
            d.confirm = true;
            d.every = !o.repeats;
        }
        if d.confirm {
            let repeating = ev.rrule.is_some() || ev.recurrence_id.is_some() || o.repeats;
            let head = if repeating && !d.every { t!("delete-titled-occurrence-ask", title = title.as_str()) } else { t!("delete-titled-ask", title = title.as_str()) };
            let line = if repeating && !d.every { t!("delete-occurrence-line") } else { t!("delete-line") };
            let mut every = d.every;
            let answer = dialog::confirm_with(ctx, "calendar-details-delete", &Question::danger(&head, t!("delete-button")).line(line), |ui| {
                if repeating {
                    widgets::segmented(ui, &mut every, &[(false, t!("this-one")), (true, t!("every-one"))]);
                }
            });
            d.every = every;
            match answer {
                Some(Reply::Yes) => {
                    d.confirm = false;
                    match self.delete_event(&ev, &d.dir, &o.original, d.every) {
                        Ok(()) => {
                            self.details = None;
                            self.sync_soon = Some(ctx.input(|i| i.time) + 3.0);
                            self.changed();
                            return;
                        }
                        Err(p) => self.fail(p),
                    }
                }
                Some(Reply::No) => d.confirm = false,
                None => {}
            }
        }
        if let (Some(Do::Answer(a)), Some(me)) = (&act, d.me.as_deref()) {
            let answered = if repeating && !d.answer_every { self.store.answer_one(&d.dir, &ev.uid, ev.recurrence_id.as_ref().unwrap_or(&o.original), me, *a) } else { self.store.answer(&d.dir, &ev.uid, me, *a) };
            match answered {
                Ok(_) => {
                    self.sync_soon = Some(ctx.input(|i| i.time) + 3.0);
                    self.changed();
                }
                Err(e) => self.fail(t!("cant-answer", error = e.to_string())),
            }
        }
        self.details = Some(d);
        match act {
            Some(Do::Edit) => self.edit_from_details(),
            Some(Do::Close) => self.details = None,
            _ => {}
        }
    }

    /// Ask before deleting the details' event, as their Delete button does.
    pub(super) fn ask_delete_from_details(&mut self) {
        if let Some(d) = self.details.as_mut() {
            d.every = !d.o.repeats;
            d.confirm = true;
        }
    }

    /// The editor on the details' occurrence; Cancel comes back to the details.
    pub(super) fn edit_from_details(&mut self) {
        let Some(d) = self.details.take() else { return };
        let o = d.o.clone();
        self.edit(&o);
        match self.editor.as_mut() {
            Some(ed) => ed.back = Some(d),
            None => self.details = Some(d),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_notes_are_told_from_plain_ones() {
        assert!(is_html("Agenda:<br><b>Budget</b>"));
        assert!(is_html("<a href=\"https://example.org\">Doc</a>"));
        assert!(!is_html("Bring 2 < 3 snacks"));
        assert!(!is_html("Agenda in the doc."));
    }

    #[test]
    fn google_notes_keep_what_was_written_and_fold_the_meet_block() {
        let ev = Event::from_component(&rivet_cal::ics::parse(GOOGLE).remove(0)).unwrap();
        let m = meeting::of(&ev);
        let (notes, joining) = notes_and_joining(&ev.description, m.as_ref());
        assert_eq!(notes, "Agenda in the doc.");
        assert!(joining.unwrap().contains("Please do not edit this section."));
        // With no meeting found, nothing is folded.
        let (all, none) = notes_and_joining(&ev.description, None);
        assert!(all.contains("Join with Google Meet") && none.is_none());
        // The links in the notes open.
        let doc = doc_of("See https://example.org/doc and <b>bring snacks</b>");
        assert!(doc.blocks.iter().flat_map(|b| b.spans.iter()).any(|s| s.link.is_some()));
    }

    #[test]
    fn answers_counted() {
        let p = |a: Answer| Person { name: String::new(), email: "x@example.org".into(), answer: a, organizer: false, optional: false };
        assert_eq!(answers_line(&[p(Answer::Yes), p(Answer::Yes), p(Answer::Waiting), p(Answer::No)]), "2 accepted · 1 declined · 1 no reply");
        assert_eq!(short_link("https://us02web.zoom.us/j/81234567890?pwd=abc"), "us02web.zoom.us/j/81234567890");
        assert_eq!(short_link("https://teams.microsoft.com/l/meetup-join/19%3ameeting_x%40thread.v2/0?context=y"), "teams.microsoft.com/…");
    }

    const GOOGLE: &str = "BEGIN:VEVENT\r\nUID:prod@google.com\r\nSUMMARY:Production Meeting\r\nDTSTART:20261218T134500Z\r\nDTEND:20261218T140000Z\r\nX-GOOGLE-CONFERENCE:https://meet.google.com/abc-defg-hij\r\nDESCRIPTION:Agenda in the doc.\\n\\n-::~:~::~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~::~:~::-\\nJoin with Google Meet: https://meet.google.com/abc-defg-hij\\nOr dial: (US) +1 234-567-8901 PIN: 123456789#\\n\\nPlease do not edit this section.\\n-::~:~::~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~::~:~::-\r\nEND:VEVENT\r\n";
}
