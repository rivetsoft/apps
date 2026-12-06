//! The board: the Rivets' cards in four columns, each in order, through a filter by
//! conversation and by Rivet; a card's face; the panel a click on a card opens at the right,
//! with what the card holds and its history; and New Card, changes, moves and Delete, which are
//! the person's own hand on the board.
//!
//! On the person's own desk every change is made here. While the Rivets run on Rivet Cloud the
//! board is the server's: a change goes to it (`crate::cloud_board`), and only what the server
//! says this computer may do is drawn, which on a server from before the board's API is
//! nothing that changes a card. An answer to a Needs you card is sent as any message is.

use eframe::egui::{self, Align2, Color32, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::fonts::ui_font;
use rivet_look::palette::mix;
use rivet_look::theme::{self, r_button, r_md};
use rivet_look::{ink, windows};
use rivet_team::card::{Change, Clock, Due, Priority, Step, Who};
use rivet_team::cards::{self, CardEdit, Filter};

use crate::desk::{Conv, Desk, Face, Line, PERSON, Task, TaskState};
use crate::gui::{App, View, person_face, when};

/// How wide the card's panel is: the details' width, so the two sidebars are one size.
pub(crate) const WIDTH: f32 = crate::details::WIDTH;
/// A window narrower than this shows a card's panel in the roster's place, as the details do.
const ROOMY: f32 = 1240.0;
/// The tag on a late card's face, beside its priority.
const LATE: &str = "Late";
/// What a due date's field says while it's empty, and what its error offers.
const DUE_HINT: &str = "Dec 10, Friday, tomorrow 14:00";

/// A card being dragged to another column.
struct DragCard(String);

/// What the Board view keeps between frames.
#[derive(Default)]
pub struct Board {
    pub(crate) filter: Filter,
    /// The card whose panel shows, by id.
    pub(crate) open: Option<String>,
    panel: Panel,
    /// What is typed to answer the open Needs you card.
    answer: String,
    pub(crate) new: Option<NewCard>,
    pub(crate) delete: Option<(String, windows::WinState)>,
    /// Bring the open card's column into view once, after its panel opens.
    reveal: bool,
}

/// The open card's fields while they're typed in. `seen` is the card as last read, so a change
/// a Rivet makes shows in fields the person isn't in the middle of.
#[derive(Default)]
struct Panel {
    id: String,
    seen: CardEdit,
    title: String,
    due: String,
    notes: String,
    error: String,
}

pub(crate) struct NewCard {
    pub(crate) edit: CardEdit,
    due: String,
    pub(crate) error: String,
    win: windows::WinState,
    focus: bool,
}

/// What a card's face is drawn with beside the card itself.
pub(crate) struct Around<'a> {
    pub now: Clock,
    /// The name of the conversation the card came from, empty to leave it out.
    pub conv: &'a str,
    /// Whether a click opens it.
    pub opens: bool,
    pub open: bool,
}

/// The words for a late or coming due day on a card's face and in its panel.
fn due_words(t: &Task, now: &Clock) -> Option<(String, bool)> {
    let due = t.due?;
    let late = t.late(now.local);
    Some((format!("{} {}", if late { "Was due" } else { "Due" }, due.shown(now.today())), late))
}

/// A color that reads as a warning on a card: the status color, pulled toward the text.
pub(crate) fn warn_text(ui: &egui::Ui) -> Color32 {
    let warn = theme::status(ui.ctx()).warning;
    if ui.visuals().dark_mode { mix(warn, Color32::WHITE, 0.2) } else { mix(warn, Color32::BLACK, 0.45) }
}

/// One step of a card's history as a sentence, with who did it first.
fn step_words(s: &Step) -> String {
    let who = match &s.by {
        Who::Person => "You".to_string(),
        Who::Rivet(name) | Who::Guest(name) => name.clone(),
        Who::Unknown => "Someone".to_string(),
    };
    match &s.what {
        Change::Moved => format!("{who} moved it to {}", s.to.label()),
        Change::Title => format!("{who} changed the title"),
        Change::Notes => format!("{who} changed the notes"),
        Change::Priority(Priority::None) => format!("{who} took the priority off"),
        Change::Priority(p) => format!("{who} set the priority to {}", p.label()),
        Change::Due(None) => format!("{who} took the due date off"),
        Change::Due(Some(d)) => format!("{who} set the due date to {}{}", d.day.format("%b %-d, %Y"), d.time.map(|t| format!(" {}", rivet_team::routines::clock(t))).unwrap_or_default()),
        Change::Rivet(name) => format!("{who} gave it to {name}"),
    }
}

/// What an empty column will hold.
fn empty_words(state: TaskState) -> &'static str {
    match state {
        TaskState::ToDo => "Cards not started yet",
        TaskState::Working => "Cards a Rivet is on",
        TaskState::NeedsYou => "Cards waiting on you",
        TaskState::Done => "Finished cards",
    }
}

/// The conversations and the Rivets that have cards, for the filters: conversations by key
/// and name, Rivets by name, each in the order its first card is in.
fn filter_lists(desk: &Desk) -> (Vec<(String, String)>, Vec<String>) {
    let mut convs: Vec<(String, String)> = Vec::new();
    let mut rivets: Vec<String> = Vec::new();
    for t in &desk.tasks {
        if !t.rivet.is_empty() && !rivets.contains(&t.rivet) {
            rivets.push(t.rivet.clone());
        }
        if t.conv.is_empty() || convs.iter().any(|(k, _)| *k == t.conv) {
            continue;
        }
        if let Some(name) = Conv::parse(&t.conv).map(|c| desk.title(&c)).filter(|n| !n.is_empty()) {
            convs.push((t.conv.clone(), name));
        }
    }
    (convs, rivets)
}

/// A due date as typed, read against today. Empty is no date; words that aren't one say so.
fn read_due(typed: &str, now: &Clock) -> Result<Option<Due>, String> {
    if typed.trim().is_empty() {
        return Ok(None);
    }
    Due::from_words(typed, now.today()).map(Some).ok_or_else(|| format!("Riveting can't read that date. Write it like {DUE_HINT}."))
}

/// A due date as its field shows it, in words the field reads back.
fn due_field(due: Option<Due>, now: &Clock) -> String {
    let Some(due) = due else { return String::new() };
    let said = due.said(now.today());
    let mut c = said.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

/// A card's history in its panel, the newest step first, down to who made it.
fn card_history(ui: &mut egui::Ui, t: &Task, clock: u64) {
    let weak = ui.visuals().weak_text_color();
    ui.label(RichText::new("History").strong());
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 5.0;
        let row = |ui: &mut egui::Ui, text: String, at: u64| {
            ui.horizontal_top(|ui| {
                let at = if at == 0 { String::new() } else { when(at, clock) };
                let room = ui.painter().layout_no_wrap(at.clone(), egui::FontId::proportional(12.0), weak).size().x + 10.0;
                ui.scope(|ui| {
                    ui.set_max_width((ui.available_width() - room).max(60.0));
                    ui.add(egui::Label::new(RichText::new(text).size(13.0)).wrap());
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| ui.label(RichText::new(at).size(12.0).color(weak)));
            });
        };
        for s in t.history.iter().rev() {
            row(ui, step_words(s), s.at);
        }
        let made = match &t.by {
            Who::Person => "You made the card".to_string(),
            Who::Rivet(name) | Who::Guest(name) => format!("{name} made the card"),
            Who::Unknown => String::new(),
        };
        if !made.is_empty() {
            row(ui, made, t.made);
        } else if t.history.is_empty() {
            ui.label(RichText::new("This card is from before Riveting kept a history.").size(13.0).color(weak));
        }
    });
}

impl App {
    /// Whether a card's panel shows, and whether it takes the roster's place.
    pub(crate) fn card_panel_shown(&self, ctx: &egui::Context) -> (bool, bool) {
        let shown = self.view == View::Tasks && self.board.open.as_ref().is_some_and(|id| self.settings.desk.card(id).is_some());
        (shown, shown && ctx.content_rect().width() < ROOMY)
    }

    /// Opens the Board with a card's panel showing.
    pub(crate) fn open_card(&mut self, id: &str) {
        self.view = View::Tasks;
        self.board.open = Some(id.to_string());
        self.board.reveal = true;
    }

    pub(crate) fn board_window_open(&self) -> bool {
        self.board.new.is_some() || self.board.delete.is_some()
    }

    /// Escape closes the open card's panel, unless a field in it is being typed in.
    pub(crate) fn board_keys(&mut self, ctx: &egui::Context) {
        if self.view != View::Tasks || self.board.open.is_none() || self.board_window_open() {
            return;
        }
        if !ctx.text_edit_focused() && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            self.board.open = None;
        }
    }

    pub(crate) fn start_new_card(&mut self) {
        let desk = &self.settings.desk;
        let rivet = self.board.filter.rivet.clone().filter(|n| desk.visible().any(|r| r.name == *n)).or_else(|| self.selected_rivet().map(|r| r.name.clone())).or_else(|| desk.visible().next().map(|r| r.name.clone())).unwrap_or_default();
        self.board.new = Some(NewCard { edit: CardEdit { rivet, ..CardEdit::default() }, due: String::new(), error: String::new(), win: windows::WinState::new(95, Vec2::new(440.0, 400.0)), focus: true });
    }

    pub(crate) fn board(&mut self, ui: &mut egui::Ui) {
        let may = self.board_may();
        let desk = &self.settings.desk;
        if desk.visible().next().is_none() && desk.tasks.is_empty() {
            Self::empty(ui, "No cards yet. Add a Rivet, and the work it takes on shows here.");
            return;
        }
        let now = desk.time();
        let (convs, rivets) = filter_lists(desk);
        let filter = &mut self.board.filter;
        if filter.conv.as_ref().is_some_and(|f| !convs.iter().any(|(k, _)| k == f)) {
            filter.conv = None;
        }
        if filter.rivet.as_ref().is_some_and(|f| !rivets.contains(f)) {
            filter.rivet = None;
        }
        if self.board.open.as_ref().is_some_and(|id| desk.card(id).is_none()) {
            self.board.open = None;
        }
        if self.board.open.is_none() {
            self.board.panel = Panel::default();
        }
        let mut new = false;
        if convs.len() > 1 || rivets.len() > 1 || may.add {
            ui.horizontal(|ui| {
                let filter = &mut self.board.filter;
                if convs.len() > 1 {
                    ui.label("Show cards from");
                    let shown = filter.conv.as_ref().and_then(|f| convs.iter().find(|(k, _)| k == f)).map(|(_, n)| n.clone()).unwrap_or_else(|| "Every conversation".into());
                    egui::ComboBox::from_id_salt("board-filter").selected_text(shown).width(170.0).show_ui(ui, |ui| {
                        ui.selectable_value(&mut filter.conv, None, "Every conversation");
                        for (k, n) in &convs {
                            ui.selectable_value(&mut filter.conv, Some(k.clone()), n);
                        }
                    });
                }
                if rivets.len() > 1 {
                    ui.label(if convs.len() > 1 { "for" } else { "Show cards for" });
                    let shown = filter.rivet.clone().unwrap_or_else(|| "Every Rivet".into());
                    egui::ComboBox::from_id_salt("board-filter-rivet").selected_text(shown).width(120.0).show_ui(ui, |ui| {
                        ui.selectable_value(&mut filter.rivet, None, "Every Rivet");
                        for n in &rivets {
                            ui.selectable_value(&mut filter.rivet, Some(n.clone()), n);
                        }
                    });
                }
                if may.add && desk.visible().next().is_some() {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let accent = ui.visuals().selection.bg_fill;
                        new = ui.add(egui::Button::new(RichText::new("New Card…").color(theme::StatusColors::on(accent))).fill(accent)).clicked();
                    });
                }
            });
            ui.add_space(12.0);
        }
        if desk.tasks.is_empty() {
            Self::empty(ui, if may.add { "No cards yet. A Rivet adds one when it takes on work, and New Card gives one to a Rivet." } else { "No cards yet. A Rivet adds one when it takes on work." });
            if new {
                self.start_new_card();
            }
            return;
        }
        let filter = self.board.filter.clone();
        let columns: Vec<(TaskState, Vec<Task>, usize)> = TaskState::ALL
            .into_iter()
            .map(|state| {
                let col = desk.column(state, &filter);
                (state, col.cards.into_iter().cloned().collect(), col.older)
            })
            .collect();
        let gap = 16.0;
        let cols = TaskState::ALL.len() as f32;
        let w = ((ui.available_width() - gap * (cols - 1.0)) / cols).max(150.0);
        let retro = theme::retro();
        let dragging = egui::DragAndDrop::payload::<DragCard>(ui.ctx()).map(|d| d.0.clone());
        let dragged_from = dragging.as_ref().and_then(|id| self.settings.desk.card(id)).map(|t| t.state);
        let released = ui.input(|i| i.pointer.any_released());
        let pointer = ui.ctx().pointer_interact_pos();
        let reveal = std::mem::take(&mut self.board.reveal);
        let mut opened: Option<String> = None;
        let mut dropped: Option<(String, TaskState)> = None;
        let mut older = self.board.filter.older;
        egui::ScrollArea::both().id_salt("board").auto_shrink([false, false]).show(ui, |ui| {
            let tall = ui.available_height();
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (i, (state, here, hidden)) in columns.iter().enumerate() {
                    let column = ui.scope_builder(rivet_look::a11y::area(Role::List, state.label()), |ui| {
                        ui.vertical(|ui| {
                            ui.set_width(w);
                            ui.set_min_height(tall - 8.0);
                            ui.spacing_mut().item_spacing.y = 10.0;
                            ui.horizontal(|ui| {
                                if retro {
                                    let fill = if *state == TaskState::NeedsYou { theme::status(ui.ctx()).warning } else { rivet_look::style::drawn(ui.ctx()).bold(i) };
                                    ink::tag_heading(ui, state.label(), 12.0, fill, i);
                                } else {
                                    ui.label(RichText::new(state.label()).font(ui_font(14.0)).color(ui.visuals().strong_text_color()));
                                }
                                ui.label(RichText::new(here.len().to_string()).size(12.0).color(ui.visuals().weak_text_color()));
                            });
                            if here.is_empty() {
                                // An empty column keeps a card's place, so the columns line up.
                                let (r, _) = ui.allocate_exact_size(Vec2::new(w, 56.0), Sense::hover());
                                let weak = ui.visuals().weak_text_color();
                                let edge = mix(ui.visuals().extreme_bg_color, weak, 0.35);
                                let rad = if retro { r_button() } else { r_md() };
                                ui.painter().rect_stroke(r.shrink(0.5), rad, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
                                ui.painter().text(r.center(), Align2::CENTER_CENTER, empty_words(*state), ui_font(12.5), weak);
                            }
                            for t in here {
                                let face = self.settings.desk.by_name(&t.rivet).map(|x| x.face.clone());
                                // A card from its own Rivet's chat says so in a word: the name is on the card already.
                                let conv = convs.iter().find(|(k, _)| *k == t.conv).map(|(_, n)| if t.conv.starts_with("chat:") && *n == t.rivet { "Chat" } else { n.as_str() }).unwrap_or_default();
                                let open = self.board.open.as_deref() == Some(t.id.as_str());
                                let resp = self.card_draw(ui, t, w, face, &Around { now, conv, opens: true, open });
                                if resp.clicked() {
                                    opened = Some(t.id.clone());
                                }
                                if may.change {
                                    resp.dnd_set_drag_payload(DragCard(t.id.clone()));
                                    if resp.dragged() {
                                        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                                    }
                                }
                                if open && reveal {
                                    ui.scroll_to_rect(resp.rect, None);
                                }
                            }
                            if *hidden > 0 {
                                let text = if older { "Hide Older".to_string() } else { format!("Show Older ({hidden})") };
                                if ui.button(text).on_hover_text("Cards finished more than 7 days ago").clicked() {
                                    older = !older;
                                }
                            }
                        });
                    });
                    // A card dragged over another column lights it, and lands in it when let go.
                    let r = column.response.rect;
                    if may.change && dragged_from.is_some_and(|from| from != *state) && pointer.is_some_and(|p| r.expand2(Vec2::new(gap / 2.0, 0.0)).contains(p)) {
                        let accent = ui.visuals().selection.bg_fill;
                        ui.painter().rect_stroke(r.expand(6.0), if retro { r_button() } else { r_md() }, Stroke::new(2.0, accent), egui::StrokeKind::Outside);
                        if released && let Some(id) = &dragging {
                            dropped = Some((id.clone(), *state));
                        }
                    }
                }
            });
        });
        self.board.filter.older = older;
        if let Some((id, to)) = dropped {
            egui::DragAndDrop::clear_payload(ui.ctx());
            self.move_card(&id, to);
        }
        // The card under the pointer while it's dragged, so the hand shows what it holds.
        if let (Some(t), Some(at)) = (dragging.as_ref().and_then(|id| self.settings.desk.card(id)), pointer) {
            let p = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::unique("board-drag")));
            let v = ui.visuals();
            let g = p.layout_no_wrap(t.title.clone(), ui_font(13.0), v.strong_text_color());
            let r = Rect::from_min_size(at + Vec2::new(12.0, 12.0), g.size() + Vec2::new(20.0, 12.0));
            p.rect(r, if retro { r_button() } else { r_md() }, v.window_fill, Stroke::new(1.5, v.selection.bg_fill), egui::StrokeKind::Inside);
            p.galley(r.min + Vec2::new(10.0, 6.0), g, v.strong_text_color());
        }
        if let Some(id) = opened {
            self.commit_card();
            self.board.open = if self.board.open.as_deref() == Some(id.as_str()) { None } else { Some(id) };
            self.board.reveal = self.board.open.is_some();
        }
        if new {
            self.start_new_card();
        }
    }

    /// A card as a shared room's board shows it: its face, which opens nothing.
    pub(crate) fn card_with(&mut self, ui: &mut egui::Ui, t: &Task, w: f32, face: Option<Face>, now: Clock) -> egui::Response {
        self.card_draw(ui, t, w, face, &Around { now, conv: "", opens: false, open: false })
    }

    /// One card's face: its title, on a Needs you card what it waits for, its priority and due
    /// day, the Rivet doing it with that Rivet's face, and the conversation it came from with
    /// how long it has been in its column. A sticker in Retro. `face` is None for a board
    /// whose Rivets aren't this person's own, which draws the person's face or none.
    fn card_draw(&mut self, ui: &mut egui::Ui, t: &Task, w: f32, face: Option<Face>, a: &Around) -> egui::Response {
        let v = ui.visuals().clone();
        let retro = theme::retro();
        let pad = 12.0;
        let w = w - if retro { 4.0 } else { 0.0 };
        let inner = w - 2.0 * pad;
        let weak = v.weak_text_color();
        let status = theme::status(ui.ctx());
        let title = ui.painter().layout(t.title.clone(), ui_font(14.0), v.strong_text_color(), inner);
        let asks = (t.state == TaskState::NeedsYou && !t.waiting.is_empty()).then(|| {
            let mut job = egui::text::LayoutJob::simple(t.waiting.clone(), ui_font(12.5), v.text_color(), inner - 10.0);
            job.wrap.max_rows = 4;
            ui.painter().layout_job(job)
        });
        let due = due_words(t, &a.now);
        let marks = t.priority != Priority::None || due.is_some();
        // The due day sits beside the priority, or under it on a card too narrow for both.
        let late = due.as_ref().is_some_and(|(_, late)| *late);
        let tag_w = |words: &str| ui.painter().layout_no_wrap(words.to_string(), ui_font(11.5), weak).size().x + 14.0 + 8.0;
        let tag_w = if t.priority == Priority::None { 0.0 } else { tag_w(t.priority.label()) } + if late { tag_w(LATE) } else { 0.0 };
        let due_w = due.as_ref().map_or(0.0, |(words, _)| ui.painter().layout_no_wrap(words.clone(), ui_font(12.0), weak).size().x);
        let two_rows = tag_w > 0.0 && due_w > 0.0 && tag_w + due_w > inner;
        let marks_h = if two_rows { 20.0 + 4.0 + 16.0 } else { 20.0 };
        let age = t.in_column(a.now.at).map(cards::age);
        let foot = match (a.conv.is_empty(), &age) {
            (false, Some(age)) => format!("{} · {age}", a.conv),
            (false, None) => a.conv.to_string(),
            (true, Some(age)) => age.clone(),
            (true, None) => String::new(),
        };
        // A card for any of a shared room's Rivets has no one's face and no name.
        let named = face.is_some() || !t.rivet.is_empty();
        let h = pad + title.size().y + asks.as_ref().map_or(0.0, |g| 8.0 + g.size().y) + if marks { 10.0 + marks_h } else { 0.0 } + if named { 10.0 + 22.0 } else { 0.0 } + if foot.is_empty() { 0.0 } else { 6.0 + 15.0 } + pad;
        let (r, resp) = ui.allocate_exact_size(Vec2::new(w, h), if a.opens { Sense::click_and_drag() } else { Sense::hover() });
        let p = ui.painter();
        let lit = a.opens && (resp.hovered() || resp.has_focus());
        let fill = mix(v.window_fill, v.extreme_bg_color, if lit { 0.05 } else { 0.25 });
        let accent = v.selection.bg_fill;
        if retro {
            ink::sticker(p, r, &ink::Sticker { fill, ink: if a.open { accent } else { theme::retro_frame(&v) }, shadow: theme::retro_ink(&v), radius: r_button() as f32, tilt: 0.0, lift: 3.0, line: if a.open { 2.5 } else { 1.5 } });
        } else {
            let edge = if a.open { Stroke::new(2.0, accent) } else { v.widgets.noninteractive.bg_stroke };
            p.rect(r, r_md(), fill, edge, egui::StrokeKind::Inside);
        }
        if t.state == TaskState::NeedsYou {
            p.line_segment([Pos2::new(r.left() + 1.5, r.top() + 8.0), Pos2::new(r.left() + 1.5, r.bottom() - 8.0)], Stroke::new(3.0, status.warning));
        }
        let left = r.left() + pad;
        let mut y = r.top() + pad;
        y += title.size().y;
        p.galley(Pos2::new(left, r.top() + pad), title, v.strong_text_color());
        if let Some(g) = asks {
            y += 8.0;
            // What the Rivet asks, set in from a rule in the warning color.
            p.line_segment([Pos2::new(left + 1.0, y + 1.0), Pos2::new(left + 1.0, y + g.size().y - 1.0)], Stroke::new(2.0, status.warning.gamma_multiply(0.7)));
            let gh = g.size().y;
            p.galley(Pos2::new(left + 10.0, y), g, v.text_color());
            y += gh;
        }
        if marks {
            y += 10.0;
            let mut x = left;
            let row = Rect::from_min_size(Pos2::new(left, y), Vec2::new(inner, 20.0));
            if t.priority != Priority::None {
                let (fg, bg, edge) = match t.priority {
                    Priority::Urgent => (theme::StatusColors::on(status.danger), status.danger, Stroke::NONE),
                    Priority::High => {
                        let c = if v.dark_mode { mix(status.danger, Color32::WHITE, 0.45) } else { mix(status.danger, Color32::BLACK, 0.25) };
                        (c, status.danger.gamma_multiply(0.14), Stroke::new(1.0, status.danger.gamma_multiply(0.7)))
                    }
                    _ => (weak, Color32::TRANSPARENT, Stroke::new(1.0, mix(v.extreme_bg_color, weak, 0.45))),
                };
                let g = p.layout_no_wrap(t.priority.label().to_string(), ui_font(11.5), fg);
                let tag = Rect::from_min_size(Pos2::new(x, row.top()), Vec2::new(g.size().x + 14.0, 20.0));
                let edge = if retro && t.priority != Priority::Low { Stroke::new(1.5, theme::retro_frame(&v)) } else { edge };
                p.rect(tag, if retro { r_button() } else { theme::r_sm() }, bg, edge, egui::StrokeKind::Inside);
                p.galley(Pos2::new(tag.left() + 7.0, tag.center().y - g.size().y / 2.0), g, fg);
                x = tag.right() + 8.0;
            }
            // A late card says so in a tag of its own, so the warning color isn't all that marks it.
            if late {
                let fg = warn_text(ui);
                let g = p.layout_no_wrap(LATE.to_string(), ui_font(11.5), fg);
                let tag = Rect::from_min_size(Pos2::new(x, row.top()), Vec2::new(g.size().x + 14.0, 20.0));
                let edge = if retro { Stroke::new(1.5, theme::retro_frame(&v)) } else { Stroke::new(1.0, status.warning.gamma_multiply(0.7)) };
                p.rect(tag, if retro { r_button() } else { theme::r_sm() }, status.warning.gamma_multiply(0.14), edge, egui::StrokeKind::Inside);
                p.galley(Pos2::new(tag.left() + 7.0, tag.center().y - g.size().y / 2.0), g, fg);
                x = tag.right() + 8.0;
            }
            if let Some((words, late)) = &due {
                let color = if *late { warn_text(ui) } else { v.text_color() };
                let (x, mid) = if two_rows { (left, row.bottom() + 4.0 + 8.0) } else { (x, row.center().y) };
                let g = egui::WidgetText::from(RichText::new(words).font(ui_font(12.0)).color(color)).into_galley(ui, Some(egui::TextWrapMode::Truncate), (row.right() - x).max(20.0), egui::TextStyle::Body);
                ui.painter().galley(Pos2::new(x, mid - g.size().y / 2.0), g, color);
            }
            y += marks_h;
        }
        if named {
            y += 10.0;
            let spot = Rect::from_min_size(Pos2::new(left, y), Vec2::splat(22.0));
            let mut name_x = left + 30.0;
            match &face {
                Some(c) => self.faces.small_face(ui, spot, c),
                None if t.rivet.is_empty() => name_x = left,
                None => person_face(ui, spot, &self.me()),
            }
            let g = egui::WidgetText::from(RichText::new(&t.rivet).font(ui_font(12.5)).color(v.text_color())).into_galley(ui, Some(egui::TextWrapMode::Truncate), (r.right() - pad - name_x).max(20.0), egui::TextStyle::Body);
            ui.painter().galley(Pos2::new(name_x, y + 11.0 - g.size().y / 2.0), g, v.text_color());
            y += 22.0;
        }
        if !foot.is_empty() {
            y += 6.0;
            let g = egui::WidgetText::from(RichText::new(&foot).font(ui_font(11.5)).color(weak)).into_galley(ui, Some(egui::TextWrapMode::Truncate), inner, egui::TextStyle::Body);
            ui.painter().galley(Pos2::new(left, y), g, weak);
        }
        let mut label = format!("{}, {}, {}", t.title, t.rivet, t.state.label());
        if t.priority != Priority::None {
            label.push_str(&format!(", {} priority", t.priority.label()));
        }
        if let Some((words, late)) = &due {
            label.push_str(&format!("{}, {words}", if *late { ", Late" } else { "" }));
        }
        if t.state == TaskState::NeedsYou && !t.waiting.is_empty() {
            label.push_str(&format!(", asks: {}", t.waiting));
        }
        let resp = if a.opens { resp.on_hover_cursor(egui::CursorIcon::PointingHand).role(Role::Button, label).selected(a.open) } else { resp.role(Role::ListItem, label) };
        if a.opens && resp.has_focus() && !retro {
            ui.painter().rect_stroke(r.expand(2.0), r_md(), Stroke::new(1.5, accent), egui::StrokeKind::Outside);
        }
        resp
    }

    /// The person moves a card to a column.
    fn move_card(&mut self, id: &str, to: TaskState) {
        let Some(before) = self.settings.desk.card(id).filter(|t| t.state != to).cloned() else { return };
        if !self.board_may().change || !self.cards_reachable() {
            return;
        }
        if self.settings.desk.move_card(id, to) {
            self.card_changed(before);
        }
    }

    /// Whether an answer can be sent where the card came from, and to whom it would go.
    fn card_answers(&self, t: &Task) -> Option<Conv> {
        let desk = &self.settings.desk;
        let conv = Conv::parse(&t.conv)?;
        let there = match &conv {
            Conv::Chat(id) => desk.rivet(id).is_some_and(|r| !r.archived),
            Conv::Room(id) => desk.room(id).is_some(),
            Conv::Side(_) => false,
        };
        (there && t.state == TaskState::NeedsYou && desk.visible().any(|r| r.name == t.rivet)).then_some(conv)
    }

    /// Sends what is typed under a Needs you card's question, as the person's message in the
    /// card's conversation. In a room it names the card's Rivet, so that Rivet answers.
    fn answer_card(&mut self, t: &Task) {
        let Some(conv) = self.card_answers(t) else { return };
        let typed = self.board.answer.trim().to_string();
        if typed.is_empty() || self.checking {
            return;
        }
        if rivet_team::keys::looks_like_key(&typed) {
            self.note = Some("That looks like a key, so it wasn't sent. Keys go only into the field Riveting shows.".into());
            return;
        }
        let text = if matches!(conv, Conv::Room(_)) && !typed.contains('@') { format!("@{} {typed}", t.rivet) } else { typed };
        let sent = if self.settings.on_cloud {
            self.cloud_send(&conv, text, Vec::new())
        } else {
            let pick = self.pick();
            match self.team.send_with(&mut self.settings.desk, &conv, Line::said(PERSON, text), &pick) {
                Ok(()) => {
                    self.save();
                    true
                }
                Err(why) => {
                    self.note = Some(why);
                    false
                }
            }
        };
        if sent {
            self.board.answer.clear();
            let title = self.settings.desk.title(&conv);
            self.note = Some(format!("Your answer is in {}.", if matches!(conv, Conv::Chat(_)) { format!("your chat with {title}") } else { title }));
        }
    }

    /// Open Conversation: the card's conversation, at the line the card came from when it has one.
    fn open_card_conv(&mut self, t: &Task) {
        let Some(conv) = Conv::parse(&t.conv) else { return };
        self.open_conv(conv.clone());
        self.view = View::Chat;
        if let Some(line) = t.line.filter(|l| *l < self.settings.desk.lines(&conv).len()) {
            self.reveal_line(&conv, line);
        }
    }

    /// Keeps what the panel's fields hold on the card, each change a step in its history.
    fn commit_card(&mut self) {
        if self.checking || !self.board_may().change {
            return;
        }
        let now = self.settings.desk.time();
        let p = &mut self.board.panel;
        let Some(t) = self.settings.desk.card(&p.id) else { return };
        let before = t.clone();
        let due = if p.due.trim() == due_field(t.due, &now) {
            t.due
        } else {
            match read_due(&p.due, &now) {
                Ok(d) => d,
                Err(e) => {
                    p.error = e;
                    return;
                }
            }
        };
        let edit = CardEdit { title: p.title.clone(), due, notes: p.notes.clone(), ..p.seen.clone() };
        self.edit_card(before, &edit);
    }

    /// Makes the person's change to a card's title, priority, due day or notes, and says in the
    /// panel why when it can't be made.
    fn edit_card(&mut self, before: Task, edit: &CardEdit) {
        // Nothing to change is nothing to say, even while the server can't be reached.
        if *edit == CardEdit::of(&before) || !self.cards_reachable() {
            return;
        }
        match self.settings.desk.edit_card(&before.id, edit) {
            Ok(n) => {
                self.board.panel.error.clear();
                // Read the card back into the fields, so a title tidied on the way shows tidied.
                self.board.panel.id.clear();
                if n > 0 {
                    self.card_changed(before);
                }
            }
            Err(e) => self.board.panel.error = e,
        }
    }

    /// Gives a card to another Rivet, who is told in its chat: by this computer's team on the
    /// person's own desk, by the server on Rivet Cloud.
    fn give_card(&mut self, before: Task, to: &str) {
        if !self.cards_reachable() {
            return;
        }
        let given = if self.settings.on_cloud {
            self.settings.desk.give_to(&before.id, to)
        } else {
            let pick = self.pick();
            self.team.hand_card(&mut self.settings.desk, &before.id, to, &pick)
        };
        if let Err(e) = &given {
            self.board.panel.error = e.clone();
        }
        // On this desk the card is the Rivet's even when it couldn't be told, so it is kept.
        self.card_changed(before);
    }

    /// What a Needs you card waits for, with a field to answer it when an answer can be sent:
    /// `posts_in` is where it would go. Returns whether Send Answer was chosen.
    fn card_asks(&mut self, ui: &mut egui::Ui, t: &Task, posts_in: Option<&str>) -> bool {
        let v = ui.visuals().clone();
        let retro = theme::retro();
        let status = theme::status(ui.ctx());
        let mut send = false;
        let frame = egui::Frame::NONE.fill(mix(v.panel_fill, status.warning, if v.dark_mode { 0.14 } else { 0.12 })).corner_radius(if retro { r_button() } else { r_md() }).inner_margin(egui::Margin::symmetric(12, 10));
        let frame = if retro { frame.stroke(Stroke::new(1.5, theme::retro_frame(&v))) } else { frame.stroke(Stroke::new(1.0, status.warning.gamma_multiply(0.5))) };
        frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 6.0;
            ui.label(RichText::new(if t.waiting.is_empty() { format!("{} is waiting on you", t.rivet) } else { format!("{} asks", t.rivet) }).size(12.0).strong().color(warn_text(ui)));
            if !t.waiting.is_empty() {
                ui.add(egui::Label::new(RichText::new(&t.waiting).color(v.strong_text_color())).wrap());
            }
            if let Some(posts_in) = posts_in {
                let field = ui.add(egui::TextEdit::multiline(&mut self.board.answer).desired_rows(2).desired_width(f32::INFINITY).hint_text(format!("Answer {}", t.rivet))).accessible_name(format!("Answer {}", t.rivet));
                let enter = field.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter) && i.modifiers.command);
                ui.horizontal(|ui| {
                    let accent = ui.visuals().selection.bg_fill;
                    let ready = !self.board.answer.trim().is_empty();
                    let b = egui::Button::new(RichText::new("Send Answer").color(theme::StatusColors::on(accent))).fill(accent);
                    send = ui.add_enabled(ready, b).on_hover_text(format!("Posts in {posts_in} (Ctrl+Enter)")).clicked() || (enter && ready);
                });
            }
        });
        send
    }

    /// The open card at the right of the board: what it holds, where it came from and its
    /// history. Its fields change the card where the person may change cards.
    pub(crate) fn card_panel(&mut self, ui: &mut egui::Ui) {
        let Some(t) = self.board.open.as_ref().and_then(|id| self.settings.desk.card(id)).cloned() else { return };
        let may = self.board_may();
        let mine = may.change;
        let now = self.settings.desk.time();
        let clock = self.now();
        let v = ui.visuals().clone();
        let weak = v.weak_text_color();
        let status = theme::status(ui.ctx());
        // The fields start from the card, and follow it while the person isn't typing in them.
        let seen = CardEdit::of(&t);
        let typing = ui.ctx().text_edit_focused();
        // What was typed on the card open before this one is kept before its fields go.
        if mine && !self.board.panel.id.is_empty() && self.board.panel.id != t.id {
            self.commit_card();
        }
        if self.board.panel.id != t.id || (self.board.panel.seen != seen && !typing) {
            let error = if self.board.panel.id == t.id { std::mem::take(&mut self.board.panel.error) } else { String::new() };
            if self.board.panel.id != t.id {
                self.board.answer.clear();
            }
            self.board.panel = Panel { id: t.id.clone(), title: t.title.clone(), due: due_field(t.due, &now), notes: t.notes.clone(), seen: seen.clone(), error };
        }
        let rivets: Vec<String> = self.settings.desk.visible().map(|r| r.name.clone()).collect();
        let conv = Conv::parse(&t.conv).filter(|c| match c {
            Conv::Chat(id) => self.settings.desk.rivet(id).is_some(),
            Conv::Room(id) => self.settings.desk.room(id).is_some(),
            Conv::Side(_) => false,
        });
        let conv_name = conv.as_ref().map(|c| self.settings.desk.title(c)).unwrap_or_default();
        let from = if matches!(conv, Some(Conv::Chat(_))) { format!("Chat with {conv_name}") } else { conv_name.clone() };
        let answers = self.card_answers(&t).is_some();
        let close_icon = self.icon(ui.ctx(), "window-close-symbolic");
        let mut close = false;
        let mut commit = false;
        let mut send = false;
        let mut open_conv = false;
        let mut delete = false;
        let mut to_state = t.state;
        let mut to_rivet = t.rivet.clone();
        let mut to_priority = t.priority;
        let key = |text: &str| RichText::new(text).size(13.5).color(weak);
        egui::ScrollArea::vertical().id_salt("card-panel").auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            ui.horizontal(|ui| {
                ui.label(RichText::new("Card").size(12.0).strong().color(weak));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    close = rivet_look::toolbar::icon_button(ui, close_icon.as_ref(), "×", "Close (Esc)", true, false, true, Vec2::splat(26.0)).clicked();
                });
            });
            let p = &mut self.board.panel;
            if mine {
                let field = ui.add(egui::TextEdit::multiline(&mut p.title).font(ui_font(17.0)).desired_rows(1).desired_width(f32::INFINITY).char_limit(rivet_team::board::TITLE_MAX).hint_text("Title")).accessible_name("Title");
                // A title is one line: Enter keeps it.
                if p.title.contains('\n') {
                    p.title = p.title.replace('\n', " ").trim().to_string();
                    field.surrender_focus();
                    commit = true;
                }
                commit |= field.lost_focus();
            } else {
                ui.add(egui::Label::new(RichText::new(&t.title).font(ui_font(17.0)).color(v.strong_text_color())).wrap());
            }
            if t.state == TaskState::NeedsYou {
                let posts_in = if matches!(conv, Some(Conv::Chat(_))) { format!("your chat with {conv_name}") } else { conv_name.clone() };
                send = self.card_asks(ui, &t, answers.then_some(posts_in.as_str()));
            }
            ui.add_space(2.0);
            egui::Grid::new("card-fields").num_columns(2).spacing(Vec2::new(14.0, 8.0)).min_col_width(64.0).show(ui, |ui| {
                ui.label(key("Column"));
                if mine {
                    egui::ComboBox::from_id_salt("card-column").selected_text(to_state.label()).width(170.0).show_ui(ui, |ui| {
                        for s in TaskState::ALL {
                            ui.selectable_value(&mut to_state, s, s.label());
                        }
                    });
                } else {
                    ui.label(t.state.label());
                }
                ui.end_row();
                ui.label(key("Rivet"));
                if mine && !rivets.is_empty() {
                    egui::ComboBox::from_id_salt("card-rivet").selected_text(&to_rivet).width(170.0).show_ui(ui, |ui| {
                        for n in &rivets {
                            ui.selectable_value(&mut to_rivet, n.clone(), n);
                        }
                    });
                } else {
                    ui.label(&t.rivet);
                }
                ui.end_row();
                if mine || t.priority != Priority::None {
                    ui.label(key("Priority"));
                    if mine {
                        egui::ComboBox::from_id_salt("card-priority").selected_text(to_priority.label()).width(170.0).show_ui(ui, |ui| {
                            for pr in [Priority::Urgent, Priority::High, Priority::None, Priority::Low] {
                                ui.selectable_value(&mut to_priority, pr, pr.label());
                            }
                        });
                    } else {
                        ui.label(t.priority.label());
                    }
                    ui.end_row();
                }
                if mine || t.due.is_some() {
                    ui.label(key("Due"));
                    if mine {
                        let p = &mut self.board.panel;
                        let field = ui.add(egui::TextEdit::singleline(&mut p.due).desired_width(162.0).hint_text(DUE_HINT)).accessible_name("Due");
                        commit |= field.lost_focus();
                    } else if let Some((words, late)) = due_words(&t, &now) {
                        ui.label(RichText::new(words.trim_start_matches("Due ")).color(if late { warn_text(ui) } else { v.text_color() }));
                    }
                    ui.end_row();
                }
                if mine && t.late(now.local) {
                    ui.label("");
                    ui.label(RichText::new("This card is late.").small().color(warn_text(ui)));
                    ui.end_row();
                }
                if !conv_name.is_empty() {
                    ui.label(key("From"));
                    ui.add(egui::Label::new(&from).truncate());
                    ui.end_row();
                }
                if let Some(age) = t.in_column(now.at).filter(|_| t.state != TaskState::Done) {
                    ui.label(key("Here for"));
                    ui.label(cards::age(age).replace("just now", "under a minute"));
                    ui.end_row();
                }
            });
            if !self.board.panel.error.is_empty() {
                ui.add(egui::Label::new(RichText::new(&self.board.panel.error).color(status.danger)).wrap());
            }
            if conv.is_some() && ui.button("Open Conversation").on_hover_text(if t.line.is_some() { "Goes to the message this card came from" } else { "Goes to where this card came from" }).clicked() {
                open_conv = true;
            }
            if mine || !t.notes.is_empty() {
                ui.add_space(6.0);
                ui.label(RichText::new("Notes").strong());
                if mine {
                    let p = &mut self.board.panel;
                    let field = ui.add(egui::TextEdit::multiline(&mut p.notes).desired_rows(3).desired_width(f32::INFINITY).hint_text(format!("What {} should know", t.rivet))).accessible_name("Notes");
                    commit |= field.lost_focus();
                } else {
                    ui.add(egui::Label::new(&t.notes).wrap());
                }
            }
            ui.add_space(6.0);
            card_history(ui, &t, clock);
            if may.delete {
                ui.add_space(10.0);
                delete = rivet_look::widgets::danger_button(ui, "Delete Card…").clicked();
            }
            ui.add_space(8.0);
        });
        if commit || close {
            self.commit_card();
        }
        if close {
            self.board.open = None;
            return;
        }
        if to_state != t.state {
            self.move_card(&t.id, to_state);
        }
        if to_priority != t.priority && mine {
            self.edit_card(t.clone(), &CardEdit { priority: to_priority, ..seen.clone() });
        }
        if to_rivet != t.rivet && mine {
            self.give_card(t.clone(), &to_rivet);
        }
        if send {
            self.answer_card(&t);
        }
        if delete {
            self.board.delete = Some((t.id.clone(), windows::WinState::new(96, Vec2::new(400.0, 160.0))));
        }
        if open_conv {
            self.open_card_conv(&t);
        }
    }

    /// New Card: a title, the Rivet it's for, and what else the card should say.
    pub(crate) fn new_card_window(&mut self, ctx: &egui::Context) {
        let Some(mut d) = self.board.new.take() else { return };
        if !self.board_may().add {
            return;
        }
        let chrome = windows::Chrome { title: "New Card".into(), icon: self.icon(ctx, "list-add-symbolic"), close: self.icon(ctx, "window-close-symbolic"), flush: false };
        let accent = ctx.global_style().visuals.selection.bg_fill;
        let rivets: Vec<String> = self.settings.desk.visible().map(|r| r.name.clone()).collect();
        let mut submit = false;
        let mut cancel = false;
        let mut win = std::mem::replace(&mut d.win, windows::WinState::new(0, Vec2::ZERO));
        let shown = windows::show(ctx, &mut win, &chrome, ctx.content_rect().shrink(16.0), Vec2::new(400.0, 360.0), |ui| {
            let weak = ui.visuals().weak_text_color();
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
            egui::Grid::new("new-card").num_columns(2).spacing(Vec2::new(12.0, 8.0)).show(ui, |ui| {
                ui.label("Title");
                let field = ui.add(egui::TextEdit::singleline(&mut d.edit.title).hint_text("What needs doing").char_limit(rivet_team::board::TITLE_MAX).desired_width(f32::INFINITY)).accessible_name("Title");
                if std::mem::take(&mut d.focus) {
                    field.request_focus();
                }
                ui.end_row();
                ui.label("Rivet");
                egui::ComboBox::from_id_salt("new-card-rivet").selected_text(&d.edit.rivet).width(200.0).show_ui(ui, |ui| {
                    for n in &rivets {
                        ui.selectable_value(&mut d.edit.rivet, n.clone(), n);
                    }
                });
                ui.end_row();
                ui.label("Priority");
                egui::ComboBox::from_id_salt("new-card-priority").selected_text(d.edit.priority.label()).width(200.0).show_ui(ui, |ui| {
                    for pr in [Priority::Urgent, Priority::High, Priority::None, Priority::Low] {
                        ui.selectable_value(&mut d.edit.priority, pr, pr.label());
                    }
                });
                ui.end_row();
                ui.label("Due");
                ui.add(egui::TextEdit::singleline(&mut d.due).hint_text(DUE_HINT).desired_width(192.0)).accessible_name("Due");
                ui.end_row();
                ui.label("Notes");
                ui.add(egui::TextEdit::multiline(&mut d.edit.notes).desired_rows(4).desired_width(f32::INFINITY).hint_text("What the Rivet should know")).accessible_name("Notes");
                ui.end_row();
            });
            if !d.edit.rivet.is_empty() {
                ui.add(egui::Label::new(RichText::new(format!("The card goes in To do, and {} is told in its chat so it can start.", d.edit.rivet)).small().color(weak)).wrap());
            }
            if !d.error.is_empty() {
                ui.add(egui::Label::new(RichText::new(&d.error).color(theme::status(ui.ctx()).danger)).wrap());
            }
            ui.add_space(4.0);
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 30.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
                submit = ui.add(egui::Button::new(RichText::new("Add Card").color(theme::StatusColors::on(accent))).fill(accent)).clicked();
                cancel = ui.button("Cancel").clicked();
            });
        });
        d.win = win;
        if submit && self.cards_reachable() {
            let now = self.settings.desk.time();
            let due = read_due(&d.due, &now).map(|due| d.edit.due = due);
            // On Rivet Cloud the server makes the card and tells its Rivet; what was typed comes
            // back here with why if it can't.
            if due.is_ok() && self.settings.on_cloud {
                d.error.clear();
                self.cloud_add_card(d);
                return;
            }
            let made = due.and_then(|()| {
                let pick = self.pick();
                self.team.give_card(&mut self.settings.desk, &d.edit, &pick)
            });
            match made {
                Ok(id) => {
                    self.save();
                    self.board.open = Some(id);
                    self.board.reveal = true;
                    return;
                }
                Err(e) => d.error = e,
            }
        }
        if shown.open && !cancel {
            self.board.new = Some(d);
        }
    }

    pub(crate) fn delete_card_window(&mut self, ctx: &egui::Context) {
        let Some((id, mut win)) = self.board.delete.take() else { return };
        let Some(title) = self.settings.desk.card(&id).map(|t| t.title.clone()).filter(|_| self.board_may().delete) else { return };
        let chrome = windows::Chrome { title: "Delete this card?".into(), icon: None, close: self.icon(ctx, "window-close-symbolic"), flush: false };
        let mut go = false;
        let mut keep = false;
        let shown = windows::show(ctx, &mut win, &chrome, ctx.content_rect().shrink(16.0), Vec2::new(380.0, 150.0), |ui| {
            ui.add(egui::Label::new(format!("\u{201c}{title}\u{201d} comes off the board with its notes and history. This can't be undone.")).wrap());
            ui.add_space(12.0);
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 30.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
                go = rivet_look::widgets::danger_button(ui, "Delete Card").clicked();
                keep = ui.button("Keep It").clicked();
            });
        });
        if go {
            if self.cards_reachable() {
                self.board.open = None;
                if self.settings.on_cloud {
                    self.cloud_delete_card(&id);
                } else {
                    self.settings.desk.delete_card(&id);
                    self.save();
                }
            }
            return;
        }
        if shown.open && !keep {
            self.board.delete = Some((id, win));
        }
    }

    /// Screenshot runs. Test hooks: RIVET_RIVETING_CARD=TITLE opens the panel of the card with
    /// that title on the board. RIVET_RIVETING_BOARD is a list split by commas: `new` opens New
    /// Card filled in, `delete` asks to delete the open card, `older` shows the Done cards
    /// behind Show Older, `rivet=NAME` and `conv=KEY` set the filters, and `bare` takes every
    /// card off, for the empty board.
    pub(crate) fn sample_board(&mut self, card: Option<String>, board: Option<String>) {
        self.settings.desk.clock = Some(Clock::in_zone(self.now(), "UTC"));
        if let Some(id) = card.and_then(|title| self.settings.desk.tasks.iter().find(|t| t.title == title).map(|t| t.id.clone())) {
            self.open_card(&id);
        }
        for word in board.as_deref().unwrap_or_default().split(',').map(str::trim) {
            match word.split_once('=') {
                Some(("rivet", name)) => self.board.filter.rivet = Some(name.to_string()),
                Some(("conv", key)) => self.board.filter.conv = Some(key.to_string()),
                _ if word == "older" => self.board.filter.older = true,
                _ if word == "bare" => self.settings.desk.tasks.clear(),
                _ if word == "delete" => self.board.delete = self.board.open.clone().map(|id| (id, windows::WinState::new(96, Vec2::new(400.0, 160.0)))),
                _ if word == "new" => {
                    self.start_new_card();
                    if let Some(d) = self.board.new.as_mut() {
                        d.edit = CardEdit { title: "Pick up the balloons".into(), rivet: "Kai".into(), priority: Priority::High, due: None, notes: "Gold and white, a dozen.\nThe party shop on Court Street closes at 6.".into() };
                        d.due = "Friday 17:00".into();
                        d.focus = false;
                    }
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn now() -> Clock {
        Clock::set(2026, 12, 5, 12, 0)
    }

    #[test]
    fn a_cards_due_day_reads_as_due_or_was_due() {
        let mut t = Task { state: TaskState::ToDo, ..Task::default() };
        assert_eq!(due_words(&t, &now()), None, "no due day, no words");
        for (due, words, late) in
            [("2026-12-05", "Due Today", false), ("2026-12-05 11:00", "Was due Today 11:00", true), ("2026-12-06", "Due Tomorrow", false), ("2026-12-09", "Due Wednesday", false), ("2026-12-20", "Due Dec 20", false), ("2026-12-04", "Was due Yesterday", true), ("2026-11-27", "Was due Nov 27", true)]
        {
            t.due = Due::parse(due);
            assert_eq!(due_words(&t, &now()), Some((words.to_string(), late)), "{due}");
        }
        t.state = TaskState::Done;
        assert_eq!(due_words(&t, &now()), Some(("Due Nov 27".into(), false)), "a finished card is never late");
    }

    #[test]
    fn a_due_date_typed_is_read_against_the_desks_day_and_shown_in_words_it_reads_back() {
        assert_eq!(read_due("  ", &now()), Ok(None), "an empty field takes the date off");
        assert_eq!(read_due("tomorrow 14:00", &now()), Ok(Due::parse("2026-12-06 14:00")));
        assert_eq!(read_due("Friday", &now()), Ok(Due::parse("2026-12-11")));
        assert_eq!(read_due("soon", &now()), Err("Riveting can't read that date. Write it like Dec 10, Friday, tomorrow 14:00.".into()));
        for due in ["2026-12-05", "2026-12-06 14:00", "2026-12-20", "2027-03-01 09:30", "2026-12-01"] {
            let shown = due_field(Due::parse(due), &now());
            assert!(shown.starts_with(char::is_uppercase), "{shown}");
            assert_eq!(read_due(&shown, &now()), Ok(Due::parse(due)), "{shown}");
        }
        assert_eq!(due_field(None, &now()), "");
    }

    #[test]
    fn history_reads_as_sentences_and_empty_columns_say_what_they_hold() {
        let step = |by: Who, what: Change| Step { from: TaskState::ToDo, to: TaskState::Working, by, at: 0, what };
        assert_eq!(step_words(&step(Who::Rivet("Ada".into()), Change::Moved)), "Ada moved it to Working");
        assert_eq!(step_words(&step(Who::Person, Change::Priority(Priority::Urgent))), "You set the priority to Urgent");
        assert_eq!(step_words(&step(Who::Person, Change::Priority(Priority::None))), "You took the priority off");
        assert_eq!(step_words(&step(Who::Person, Change::Due(None))), "You took the due date off");
        assert_eq!(step_words(&step(Who::Person, Change::Rivet("Kai".into()))), "You gave it to Kai");
        assert_eq!(step_words(&step(Who::Unknown, Change::Title)), "Someone changed the title");
        let words: Vec<&str> = TaskState::ALL.into_iter().map(empty_words).collect();
        assert_eq!(words.len(), 4);
        assert!(words.iter().all(|w| !w.is_empty() && !w.ends_with('.')));
    }

    #[test]
    fn the_filters_offer_the_conversations_and_rivets_that_have_cards() {
        let desk = Desk::sample();
        let (convs, rivets) = filter_lists(&desk);
        assert_eq!(convs.iter().map(|(k, n)| (k.as_str(), n.as_str())).collect::<Vec<_>>(), [("room:sams-birthday", "Sam's birthday"), ("chat:nova", "Nova"), ("chat:kai", "Kai")]);
        assert_eq!(rivets, ["Nova", "Ada", "Milo", "Kai"]);
    }
}
