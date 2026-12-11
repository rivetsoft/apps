//! Late cards: open cards past their due day or time ([`Task::late`]). The Board tab counts
//! them, and the person is told about each one once. A card keeps the due date it was told about
//! (`Task::told`, saved at the end of its line in the tasks file), so a restart tells nothing
//! again, and a card whose due date moves is told about again when the new one passes.
//!
//! Whoever runs the Rivets tells: the Riveting window for the person's own desk, while it runs
//! and once when it starts; Burrow Bubble's server for Rivets there, which marks the card told and
//! sends it to the person's devices, so a desktop paired to it shows what the server told and
//! never decides for itself. A program from before this that saves the board drops the mark, and
//! a card still late then is told about once more.
//!
//! Nothing here reads the computer's clock: the desk's time ([`Desk::time`]) is used, which a
//! test sets.

use std::path::Path;

use chrono::{Duration, NaiveDateTime};

use crate::cards::Filter;
use crate::desk::{Desk, Task, TaskState};

/// The most cards one notification names. The rest are counted.
pub const NAMED_MAX: usize = 3;

impl Task {
    /// Late at `now` and not told about for the due date it has now.
    pub fn untold(&self, now: NaiveDateTime) -> bool {
        self.late(now) && self.told != self.due
    }

    /// The first moment on the person's clock it is late: a second after its time, or the start
    /// of the day after its day. None for a card with no due date, or done.
    pub fn turns_late(&self) -> Option<NaiveDateTime> {
        let due = self.due.filter(|_| self.state != TaskState::Done)?;
        match due.time {
            Some(t) => Some(due.day.and_time(t) + Duration::seconds(1)),
            None => (due.day + Duration::days(1)).and_hms_opt(0, 0, 0),
        }
    }
}

impl Desk {
    /// How many cards through a board's filter are late now.
    pub fn late_count(&self, filter: &Filter) -> usize {
        let now = self.time().local;
        self.tasks.iter().filter(|t| filter.takes(t) && t.late(now)).count()
    }

    /// Marks every card that is late and wasn't told about for its due date as told, and
    /// returns their ids, in the board's order. The caller tells the person and saves.
    pub fn tell_late(&mut self) -> Vec<String> {
        let now = self.time().local;
        let mut told = Vec::new();
        for t in self.tasks.iter_mut().filter(|t| t.untold(now)) {
            t.told = t.due;
            told.push(t.id.clone());
        }
        told
    }

    /// Seconds until the next card not yet told about turns late, for a timer to wake then.
    /// 0 when one is late already; None when none will be.
    pub fn next_late(&self) -> Option<u64> {
        let now = self.time().local;
        self.tasks.iter().filter(|t| t.told != t.due).filter_map(Task::turns_late).min().map(|at| (at - now).num_seconds().max(0) as u64)
    }
}

/// What tells the person about cards that just turned late: a heading and a line. One card has
/// its Rivet's name over "Late: TITLE"; more are counted and the first few named. None for none.
pub fn note(cards: &[&Task]) -> Option<(String, String)> {
    match cards {
        [] => None,
        [t] => Some((if t.rivet.is_empty() { "Late card".to_string() } else { t.rivet.clone() }, format!("Late: {}", t.title))),
        _ => {
            let mut names: Vec<String> = cards.iter().take(NAMED_MAX).map(|t| t.title.clone()).collect();
            let more = cards.len() - names.len();
            if more > 0 {
                names.push(format!("{more} more"));
            }
            let last = names.pop().unwrap_or_default();
            Some(("Late cards".to_string(), format!("{} cards are late: {} and {last}.", cards.len(), names.join(", "))))
        }
    }
}

/// Whether the board in a Riveting folder has an open card with a due date it wasn't told
/// about, which will need telling when that passes or already does. Read from the tasks file
/// alone, so a server can tell whose Rivets to start for it.
pub fn waiting(data: &Path) -> bool {
    std::fs::read_to_string(data.join("tasks")).is_ok_and(|text| text.lines().filter_map(|l| l.strip_prefix("task=")).filter_map(crate::store::parse_task).any(|t| t.turns_late().is_some() && t.told != t.due))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::{Clock, Due, Who};

    fn desk_at(clock: Clock) -> Desk {
        Desk { clock: Some(clock), ..Desk::sample() }
    }

    fn card(desk: &mut Desk, title: &str, due: &str) -> String {
        let i = desk.add_card(title, "Ada", TaskState::ToDo, "chat:ada", Who::Person, None);
        desk.tasks[i].due = Due::parse(due);
        desk.tasks[i].id.clone()
    }

    fn only(desk: &mut Desk, ids: &[&str]) {
        desk.tasks.retain(|t| ids.contains(&t.id.as_str()));
    }

    #[test]
    fn a_card_turns_late_after_its_time_or_its_day_and_is_told_once() {
        let mut desk = desk_at(Clock::set(2026, 12, 10, 13, 0));
        let timed = card(&mut desk, "Write the invite", "2026-12-10 14:00");
        let daily = card(&mut desk, "Order the cake", "2026-12-10");
        only(&mut desk, &[&timed, &daily]);
        assert_eq!(desk.tell_late(), Vec::<String>::new(), "nothing is late yet");
        assert_eq!(desk.next_late(), Some(3601), "the timer wakes a second after 14:00");
        desk.clock = Some(Clock::set(2026, 12, 10, 14, 0));
        assert!(desk.tell_late().is_empty(), "at its minute it is still due, not late");
        desk.clock = Some(Clock::set(2026, 12, 10, 14, 1));
        assert_eq!(desk.tell_late(), [timed.as_str()]);
        assert_eq!(desk.late_count(&Filter::default()), 1);
        assert!(desk.tell_late().is_empty(), "told once, not on every look");
        assert_eq!(desk.next_late(), Some(10 * 3600 - 60), "the next is the cake, at midnight");
        desk.clock = Some(Clock::set(2026, 12, 11, 0, 0));
        assert_eq!(desk.tell_late(), [daily.as_str()], "a card with no time is late the day after");
        assert_eq!(desk.next_late(), None, "nothing is left to tell");
        assert_eq!(desk.late_count(&Filter::default()), 2);
        assert_eq!(desk.late_count(&Filter { rivet: Some("Kai".into()), ..Filter::default() }), 0, "the count follows the board's filter");
    }

    #[test]
    fn a_card_whose_due_date_moves_is_told_again_when_the_new_one_passes() {
        let mut desk = desk_at(Clock::set(2026, 12, 11, 9, 0));
        let id = card(&mut desk, "Write the invite", "2026-12-10");
        only(&mut desk, &[&id]);
        assert_eq!(desk.tell_late(), [id.as_str()]);
        let mut edit = crate::cards::CardEdit::of(desk.card(&id).unwrap());
        edit.due = Due::parse("2026-12-12 17:00");
        desk.edit_card(&id, &edit).unwrap();
        assert_eq!(desk.late_count(&Filter::default()), 0, "moved later, it isn't late");
        assert!(desk.tell_late().is_empty());
        desk.clock = Some(Clock::set(2026, 12, 12, 17, 30));
        assert_eq!(desk.tell_late(), [id.as_str()], "late again, so told again");
        assert!(desk.tell_late().is_empty());
    }

    #[test]
    fn a_done_card_is_never_late_and_never_told() {
        let mut desk = desk_at(Clock::set(2026, 12, 20, 9, 0));
        let id = card(&mut desk, "Write the invite", "2026-12-10");
        only(&mut desk, &[&id]);
        desk.move_card(&id, TaskState::Done);
        assert_eq!((desk.late_count(&Filter::default()), desk.tell_late(), desk.next_late()), (0, Vec::new(), None));
        desk.move_card(&id, TaskState::Working);
        assert_eq!(desk.tell_late(), [id], "opened again, it is late and told");
    }

    #[test]
    fn the_mark_is_kept_in_the_file_and_an_older_program_that_saves_drops_only_it() {
        use crate::store::{Old, read_data, tasks_text, write_data};
        let data = std::env::temp_dir().join(format!("rivet-team-late-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&data);
        std::fs::create_dir_all(&data).unwrap();
        let load = || {
            let mut d = Desk { clock: Some(Clock::set(2026, 12, 11, 9, 0)), ..Desk::empty() };
            read_data(&mut d, Old::default(), &data);
            d
        };
        let mut desk = Desk { clock: Some(Clock::set(2026, 12, 11, 9, 0)), ..Desk::empty() };
        let late = card(&mut desk, "Write the invite", "2026-12-10");
        let coming = card(&mut desk, "Order the cake", "2026-12-12");
        assert!(!waiting(&data), "no board, nothing waits");
        write_data(&desk, &data).unwrap();
        assert!(waiting(&data), "a late card no one was told about waits");
        assert_eq!(desk.tell_late(), [late.as_str()]);
        write_data(&desk, &data).unwrap();
        assert!(waiting(&data), "the cake still will be late");
        let mut back = load();
        assert_eq!(back.tasks, desk.tasks, "the mark comes back with the card");
        assert!(back.tell_late().is_empty(), "so a restart tells nothing again");
        assert_eq!(back.card(&late).unwrap().told.map(|d| d.text()).as_deref(), Some("2026-12-10"));

        // A build from before late cards keeps the ten fields after the first four and writes
        // those back: every card and its due date stay, and the mark goes.
        let older: String = tasks_text(&back).lines().map(|l| format!("{}\n", l.split('\u{1f}').take(14).collect::<Vec<_>>().join("\u{1f}"))).collect();
        assert_ne!(older, tasks_text(&back), "the mark is the field it drops");
        std::fs::write(data.join("tasks"), older).unwrap();
        let mut after = load();
        let kept: Vec<(String, Option<String>)> = after.tasks.iter().map(|t| (t.id.clone(), t.due.map(|d| d.text()))).collect();
        assert_eq!(kept, [(late.clone(), Some("2026-12-10".into())), (coming, Some("2026-12-12".into()))], "the cards, their ids and due dates are kept");
        assert_eq!(after.card(&late).unwrap().told, None);
        assert_eq!(after.tell_late(), [late], "so a card still late is told about once more");
        assert!(after.tell_late().is_empty());
        let _ = std::fs::remove_dir_all(&data);
    }

    #[test]
    fn the_note_names_one_card_or_counts_them() {
        let t = |title: &str| Task { title: title.into(), rivet: "Ada".into(), ..Task::default() };
        let (a, b, c, d) = (t("Write the invite"), t("Order the cake"), t("Book the table"), t("Pick a playlist"));
        assert_eq!(note(&[]), None);
        assert_eq!(note(&[&a]), Some(("Ada".into(), "Late: Write the invite".into())));
        assert_eq!(note(&[&a, &b]).unwrap().1, "2 cards are late: Write the invite and Order the cake.");
        assert_eq!(note(&[&a, &b, &c, &d]), Some(("Late cards".into(), "4 cards are late: Write the invite, Order the cake, Book the table and 1 more.".into())));
    }
}
