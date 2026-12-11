//! Late cards on the desktop: the count on the Board tab, and the notification when a card turns
//! late, through the desktop's notification service. A click on it opens the board at that card.
//! A one-off routine coming due, such as a reminder a Rivet set, is told the same way, and a
//! click opens its Rivet's chat.
//!
//! On the person's own desk the window notices: each frame tells about the cards that turned
//! late ([`rivet_team::late`]), marks them told and saves, and a frame is asked for when the
//! next one will. While the Rivets run on Burrow Bubble the server notices, and its board event
//! carries the mark; the window notifies for a card whose mark the event brought, so one card is
//! never told twice. Someone a room is shared with is told nothing, and sees only the mark on a
//! card's face.

use std::sync::mpsc;
use std::time::Duration;

use eframe::egui;
use rivet_team::desk::Task;

use crate::gui::{App, View};

/// Clicks on notifications, waiting for the next frame: for late cards a card's id, or empty for
/// the board itself; for reminders the Rivet's id.
pub(crate) struct Clicks {
    tx: mpsc::Sender<String>,
    rx: mpsc::Receiver<String>,
}

impl Default for Clicks {
    fn default() -> Self {
        let (tx, rx) = mpsc::channel();
        Clicks { tx, rx }
    }
}

/// The cards a server's board event marked told that weren't marked so before it: `before` is
/// the window's copy of the board as it was.
pub(crate) fn newly_told(before: &[Task], after: &[Task]) -> Vec<String> {
    after.iter().filter(|t| t.told.is_some() && t.told == t.due && !before.iter().any(|b| b.id == t.id && b.told == t.told)).map(|t| t.id.clone()).collect()
}

/// A new line from Burrow Bubble that is a one-off's run starting ("Reminder: NAME"), which the
/// window tells about as it does a one-off run here: its Rivet's id and the notification. The
/// line saying a reminder was set opens the same routine, and is no news.
pub(crate) fn due_heard(book: &rivet_team::routines::Book, desk: &rivet_team::desk::Desk, line: &rivet_team::desk::Line) -> Option<(String, (String, String))> {
    let r = book.get(line.run.as_deref()?.strip_prefix("routine:")?)?;
    let note = r.due_note(desk).filter(|(_, body)| line.text.starts_with(body.as_str()))?;
    Some((r.rivet.clone(), note))
}

impl App {
    /// How many cards on the board, through its filter, are late now. None for no count, when
    /// none are.
    pub(crate) fn late_shown(&self) -> Option<usize> {
        Some(self.settings.desk.late_count(&self.board.filter)).filter(|n| *n > 0)
    }

    /// Each frame. On the person's own desk: tells about the cards that turned late and saves
    /// the mark, and asks for a frame when the next card will. Then opens what a click on a
    /// notification asked for.
    pub(crate) fn late_cards(&mut self, ctx: &egui::Context) {
        while let Ok(rivet) = self.due_clicks.rx.try_recv() {
            if self.settings.desk.rivet(&rivet).is_some() {
                self.open_conv(rivet_team::desk::Conv::Chat(rivet));
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }
        while let Ok(id) = self.late_clicks.rx.try_recv() {
            if id.is_empty() || self.settings.desk.card(&id).is_none() {
                self.view = View::Tasks;
            } else {
                self.open_card(&id);
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }
        if self.settings.on_cloud {
            return;
        }
        let told = self.settings.desk.tell_late();
        if !told.is_empty() {
            self.tell_late(&told);
            self.save();
        }
        // A count on the tab changes as the clock passes a due time, with nothing else to draw.
        let next = self.settings.desk.tasks.iter().filter_map(Task::turns_late).filter(|at| *at > self.settings.desk.time().local).min();
        if let Some(at) = next {
            let secs = (at - self.settings.desk.time().local).num_seconds().max(1) as u64;
            ctx.request_repaint_after(Duration::from_secs(secs));
        }
    }

    /// A board event from Burrow Bubble changed the window's copy from `before`: the cards the
    /// server just told about are told here too.
    pub(crate) fn late_heard(&mut self, before: &[Task]) {
        let told = newly_told(before, &self.settings.desk.tasks);
        if !told.is_empty() {
            self.tell_late(&told);
        }
    }

    /// A notification that a one-off of Rivet `rivet`'s came due (`Routine::due_note`), unless
    /// this is a screenshot run. A click on it opens that Rivet's chat, where its run line is.
    pub(crate) fn tell_due(&mut self, rivet: String, (summary, body): (String, String)) {
        if self.checking {
            return;
        }
        let (tx, ctx) = (self.due_clicks.tx.clone(), self.ctx.clone());
        let _ = std::thread::Builder::new().name("reminder".into()).spawn(move || {
            if rivet_xdg::notify::notify_and_wait("Riveting", "riveting", &summary, &body) == Ok(true) && tx.send(rivet).is_ok() {
                ctx.request_repaint();
            }
        });
    }

    /// One notification for the cards that just turned late, unless the person turned these
    /// off, or this is a screenshot run.
    fn tell_late(&mut self, ids: &[String]) {
        if !self.settings.late_notes || self.checking {
            return;
        }
        let cards: Vec<&Task> = ids.iter().filter_map(|id| self.settings.desk.card(id)).collect();
        let Some((summary, body)) = rivet_team::late::note(&cards) else { return };
        let card = if let [t] = cards[..] { t.id.clone() } else { String::new() };
        let (tx, ctx) = (self.late_clicks.tx.clone(), self.ctx.clone());
        let _ = std::thread::Builder::new().name("late-card".into()).spawn(move || {
            if rivet_xdg::notify::notify_and_wait("Riveting", "riveting", &summary, &body) == Ok(true) && tx.send(card).is_ok() {
                ctx.request_repaint();
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_team::card::Due;

    #[test]
    fn a_reminder_coming_due_on_the_server_is_told_on_the_desktop() {
        use rivet_team::desk::{Desk, Line};
        use rivet_team::routines::{Book, Draft, Schedule};
        let desk = Desk::sample();
        let mut book = Book::default();
        let at = chrono::NaiveDate::from_ymd_opt(2099, 1, 1).unwrap().and_hms_opt(9, 0, 0).unwrap();
        let mail = book.add(Draft { rivet: "nova".into(), name: "Check my mail".into(), instruction: "Remind me.".into(), schedule: Schedule::Once(at), zone: "UTC".into() }, 0).unwrap();
        let brief = book.add(Draft { rivet: "nova".into(), name: "Morning brief".into(), instruction: "Brief me.".into(), schedule: Schedule::Hourly(0), zone: "UTC".into() }, 0).unwrap();
        let run = |key: &str, text: &str| Line { run: Some(format!("routine:{key}")), ..Line::note(text) };
        assert_eq!(due_heard(&book, &desk, &run(&mail, "Reminder: Check my mail")), Some(("nova".into(), ("Nova".into(), "Reminder: Check my mail".into()))));
        assert!(due_heard(&book, &desk, &run(&mail, "Reminder: Check my mail (due Fri 9:00, ran late)")).is_some(), "a late one too");
        assert_eq!(due_heard(&book, &desk, &run(&mail, "Reminder set for tomorrow at 9:00: Check my mail")), None, "being set isn't coming due");
        assert_eq!(due_heard(&book, &desk, &run(&brief, "Routine: Morning brief")), None, "a repeating routine's answer is its news");
        assert_eq!(due_heard(&book, &desk, &Line::said("Nova", "Reminder: Check my mail")), None);
    }

    #[test]
    fn a_card_is_told_on_the_desktop_when_the_servers_mark_is_new() {
        let card = |id: &str, due: &str, told: Option<&str>| Task { id: id.into(), title: id.into(), due: Due::parse(due), told: told.and_then(Due::parse), ..Task::default() };
        let before = vec![card("a", "2026-12-10", None), card("b", "2026-12-10", Some("2026-12-10")), card("c", "2026-12-12", Some("2026-12-10"))];
        let after = vec![card("a", "2026-12-10", Some("2026-12-10")), card("b", "2026-12-10", Some("2026-12-10")), card("c", "2026-12-12", Some("2026-12-10")), card("d", "2026-12-01", Some("2026-12-01"))];
        assert_eq!(newly_told(&before, &after), ["a", "d"], "a mark the copy had is old news, and one for an earlier due date isn't this one's");
        assert!(newly_told(&after, &after).is_empty(), "an event that changes something else tells nothing");
    }
}
