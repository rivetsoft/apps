//! The person's own hand on the board: a new card, a change to one, a move, a card given to
//! another Rivet, a card deleted; and how a board is laid out for them, each column in order
//! and through the filters. The window does these on its own desk, and a server does the same
//! for its owner, so both go through here.
//!
//! Every change the person makes is a step in the card's history ([`crate::card::Step`]) under
//! their name. A new card in To do is said to its Rivet in its chat ([Team::give_card]), as the
//! person's own message, so the Rivet starts on it; and the Rivet's next `tasks` block then
//! moves that card, whatever title it writes ([told]).

use crate::board::TITLE_MAX;
use crate::card::{Change, Due, NOTES_MAX, Priority, Step, Who};
use crate::desk::{Conv, Desk, Line, PERSON, Task, TaskState};
use crate::team::{Pick, Team};

/// Done cards that got there longer ago than this many days sit behind Show Older.
pub const OLDER_DAYS: u64 = 7;

/// How the message that tells a Rivet of a new card starts, and of a card given to it. The
/// card's title is the rest of that line.
const NEW: &str = "New card on the board for you: ";
const GIVEN: &str = "This card on the board is yours now: ";

/// What the person types on a card: New Card collects it, and the card's panel changes it.
/// `rivet` is the Rivet's name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CardEdit {
    pub title: String,
    pub rivet: String,
    pub priority: Priority,
    pub due: Option<Due>,
    pub notes: String,
}

impl CardEdit {
    pub fn of(t: &Task) -> CardEdit {
        CardEdit { title: t.title.clone(), rivet: t.rivet.clone(), priority: t.priority, due: t.due, notes: t.notes.clone() }
    }
}

/// Which cards a board shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Filter {
    /// Only cards from this conversation, by its key.
    pub conv: Option<String>,
    /// Only this Rivet's cards, by its name.
    pub rivet: Option<String>,
    /// Done cards from more than [OLDER_DAYS] days ago too.
    pub older: bool,
}

impl Filter {
    pub fn takes(&self, t: &Task) -> bool {
        self.conv.as_ref().is_none_or(|c| *c == t.conv) && self.rivet.as_ref().is_none_or(|r| *r == t.rivet)
    }
}

/// One column as it shows: its cards in order, and how many Done cards are behind Show Older.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Column<'a> {
    pub cards: Vec<&'a Task>,
    pub older: usize,
}

/// A title as a card keeps it: one line, no spaces at its ends. Says why when it can't be one.
fn title(typed: &str) -> Result<String, String> {
    let title = typed.split_whitespace().collect::<Vec<_>>().join(" ");
    if title.is_empty() {
        return Err("A card needs a title.".into());
    }
    if title.chars().count() > TITLE_MAX {
        return Err(format!("A card's title can be {TITLE_MAX} characters at most."));
    }
    if crate::keys::looks_like_key(&title) {
        return Err("That title looks like a key. Keys go only into the field Riveting shows.".into());
    }
    Ok(title)
}

/// Notes as a card keeps them: cut to what a card holds, and never a key.
fn notes(typed: &str) -> Result<String, String> {
    if typed.lines().any(crate::keys::looks_like_key) {
        return Err("Those notes have what looks like a key in them. Keys go only into the field Riveting shows.".into());
    }
    Ok(typed.trim().chars().filter(|c| !c.is_control() || *c == '\n').take(NOTES_MAX).collect())
}

/// The title a person's message tells a Rivet of, when it is one of those ([NEW], [GIVEN]).
fn told_title(text: &str) -> Option<&str> {
    let first = text.lines().next()?;
    first.strip_prefix(NEW).or_else(|| first.strip_prefix(GIVEN))
}

/// The card the person's newest message in a conversation told a Rivet of: the one a block in
/// the Rivet's answer moves when it names no card of its own. `line` is the answer's place.
pub(crate) fn told(desk: &Desk, speaker: &str, conv: &str, line: Option<usize>) -> Option<usize> {
    let lines = desk.lines(&Conv::parse(conv)?);
    let upto = line.map_or(lines.len(), |l| (l + 1).min(lines.len()));
    let title = told_title(&lines[..upto].iter().rev().find(|l| l.speaker == PERSON)?.text)?;
    desk.tasks.iter().position(|t| t.rivet == speaker && t.state != TaskState::Done && t.title == title)
}

impl Desk {
    pub fn card(&self, id: &str) -> Option<&Task> {
        self.tasks.iter().find(|t| t.id == id)
    }

    fn card_mut(&mut self, id: &str) -> Result<&mut Task, String> {
        self.tasks.iter_mut().find(|t| t.id == id).ok_or_else(|| "That card is gone.".to_string())
    }

    /// A visible Rivet's name as the desk has it, from the name typed.
    fn card_rivet(&self, name: &str) -> Result<(String, String), String> {
        self.visible().find(|r| r.name == name).map(|r| (r.id.clone(), r.name.clone())).ok_or_else(|| "Choose a Rivet for the card.".to_string())
    }

    /// Puts the person's new card in To do, filed under its Rivet's chat, and returns its id.
    /// Nothing is said to the Rivet here: [Team::give_card] does both.
    pub fn put_card(&mut self, new: &CardEdit) -> Result<String, String> {
        let (title, notes) = (title(&new.title)?, notes(&new.notes)?);
        let (id, name) = self.card_rivet(&new.rivet)?;
        let i = self.add_card(&title, &name, TaskState::ToDo, &Conv::Chat(id).key(), Who::Person, None);
        let t = &mut self.tasks[i];
        (t.priority, t.due, t.notes) = (new.priority, new.due, notes);
        Ok(t.id.clone())
    }

    /// What tells a card's Rivet of it, as the person's message in its chat: the title on a
    /// line that starts as [told] reads, then its priority, due day and notes when it has them.
    pub fn card_said(&self, id: &str, given: bool) -> Option<String> {
        let t = self.card(id)?;
        let mut out = format!("{}{}", if given { GIVEN } else { NEW }, t.title);
        if t.priority != Priority::None {
            out.push_str(&format!("\nPriority: {}", t.priority.name()));
        }
        if let Some(due) = t.due {
            out.push_str(&format!("\nDue: {}", due.said(self.time().today())));
        }
        if !t.notes.is_empty() {
            out.push_str(&format!("\n\n{}", t.notes));
        }
        Some(out)
    }

    /// The person's changes to a card's title, priority, due day and notes, each one that
    /// differs a step in its history. Its Rivet is changed with [Desk::give_to]. Returns how
    /// many changed.
    pub fn edit_card(&mut self, id: &str, e: &CardEdit) -> Result<usize, String> {
        let (title, notes) = (title(&e.title)?, notes(&e.notes)?);
        let at = self.time().at;
        let t = self.card_mut(id)?;
        let mut steps = Vec::new();
        if t.title != title {
            t.title = title;
            steps.push(Change::Title);
        }
        if t.priority != e.priority {
            t.priority = e.priority;
            steps.push(Change::Priority(e.priority));
        }
        if t.due != e.due {
            t.due = e.due;
            steps.push(Change::Due(e.due));
        }
        if t.notes != notes {
            t.notes = notes;
            steps.push(Change::Notes);
        }
        let n = steps.len();
        for what in steps {
            t.remember(Step { from: t.state, to: t.state, by: Who::Person, at, what });
        }
        Ok(n)
    }

    /// The person moves a card to a column. False when it was there already, or is gone.
    pub fn move_card(&mut self, id: &str, to: TaskState) -> bool {
        let at = self.time().at;
        self.card_mut(id).is_ok_and(|t| t.move_to(to, Who::Person, at))
    }

    /// The person gives a card to another Rivet, by name. False when it had it already.
    pub fn give_to(&mut self, id: &str, rivet: &str) -> Result<bool, String> {
        let (_, name) = self.card_rivet(rivet)?;
        let at = self.time().at;
        let t = self.card_mut(id)?;
        if t.rivet == name {
            return Ok(false);
        }
        t.rivet = name.clone();
        t.remember(Step { from: t.state, to: t.state, by: Who::Person, at, what: Change::Rivet(name) });
        Ok(true)
    }

    /// Takes a card off the board for good.
    pub fn delete_card(&mut self, id: &str) -> Option<Task> {
        let i = self.tasks.iter().position(|t| t.id == id)?;
        Some(self.tasks.remove(i))
    }

    /// One column of the board through a filter: the most pressing first, then the soonest
    /// due (cards with no due day after those with one), then the oldest. Done cards moved
    /// there more than [OLDER_DAYS] days ago are counted and left out unless the filter asks
    /// for them; one with no time known stays.
    pub fn column(&self, state: TaskState, filter: &Filter) -> Column<'_> {
        let now = self.time().at;
        let old = |t: &Task| t.state == TaskState::Done && t.moved != 0 && now.saturating_sub(t.moved) > OLDER_DAYS * 24 * 3600;
        let mut cards: Vec<&Task> = self.tasks.iter().filter(|t| t.state == state && filter.takes(t)).collect();
        let older = cards.iter().filter(|t| old(t)).count();
        if !filter.older {
            cards.retain(|t| !old(t));
        }
        cards.sort_by_key(|t| (std::cmp::Reverse(t.priority.rank()), t.due.is_none(), t.due, t.made));
        Column { cards, older }
    }
}

/// How long, in a card's few words: "3 min", "5 hr", "1 day", "2 weeks". Under a minute is
/// "just now".
pub fn age(secs: u64) -> String {
    let plural = |n: u64, one: &str| if n == 1 { format!("1 {one}") } else { format!("{n} {one}s") };
    match secs {
        s if s < 60 => "just now".into(),
        s if s < 3600 => format!("{} min", s / 60),
        s if s < 24 * 3600 => format!("{} hr", s / 3600),
        s if s < 14 * 24 * 3600 => plural(s / (24 * 3600), "day"),
        s => plural(s / (7 * 24 * 3600), "week"),
    }
}

impl Team {
    /// New Card: the card goes in To do and its Rivet is told of it in its chat, as the
    /// person's message, which starts the Rivet's turn. The card says it came from that line.
    /// When the message can't be sent (the Rivet is archived), there is no card either.
    /// Returns the card's id.
    pub fn give_card(&mut self, desk: &mut Desk, new: &CardEdit, pick: Pick) -> Result<String, String> {
        let id = desk.put_card(new)?;
        if let Err(why) = self.tell(desk, &id, false, pick) {
            desk.delete_card(&id);
            return Err(why);
        }
        Ok(id)
    }

    /// Gives a card to another Rivet, by name, and tells that Rivet in its chat when the card
    /// is still open. False when it had the card already.
    pub fn hand_card(&mut self, desk: &mut Desk, id: &str, rivet: &str, pick: Pick) -> Result<bool, String> {
        if !desk.give_to(id, rivet)? {
            return Ok(false);
        }
        if desk.card(id).is_some_and(|t| t.state != TaskState::Done) {
            self.tell(desk, id, true, pick)?;
        }
        Ok(true)
    }

    fn tell(&mut self, desk: &mut Desk, id: &str, given: bool, pick: Pick) -> Result<(), String> {
        let (text, name) = desk.card_said(id, given).zip(desk.card(id).map(|t| t.rivet.clone())).ok_or("That card is gone.")?;
        let conv = Conv::Chat(desk.by_name(&name).map(|r| r.id.clone()).ok_or("That Rivet is gone.")?);
        let at = desk.lines(&conv).len();
        self.send_with(desk, &conv, Line::said(PERSON, text), pick)?;
        if !given && let Ok(t) = desk.card_mut(id) {
            t.line = Some(at);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::Clock;

    const DAY: u64 = 24 * 3600;

    fn desk() -> Desk {
        Desk { tasks: Vec::new(), clock: Some(Clock::set(2026, 12, 5, 12, 0)), ..Desk::sample() }
    }

    fn put(desk: &mut Desk, title: &str, rivet: &str, priority: Priority, due: Option<&str>) -> String {
        desk.put_card(&CardEdit { title: title.into(), rivet: rivet.into(), priority, due: due.and_then(Due::parse), notes: String::new() }).unwrap()
    }

    fn titles(c: &Column) -> Vec<String> {
        c.cards.iter().map(|t| t.title.clone()).collect()
    }

    #[test]
    fn a_column_is_in_order_of_priority_then_due_day_then_age() {
        let mut desk = desk();
        for (n, (title, priority, due)) in [
            ("Plain, older", Priority::None, None),
            ("Low, due first", Priority::Low, Some("2026-12-01")),
            ("High, due later", Priority::High, Some("2026-12-12")),
            ("Urgent", Priority::Urgent, None),
            ("High, no day", Priority::High, None),
            ("High, due sooner, with a time", Priority::High, Some("2026-12-10 09:00")),
            ("High, due sooner", Priority::High, Some("2026-12-10")),
            ("Plain, newer", Priority::None, None),
            ("Plain, due", Priority::None, Some("2027-01-02")),
        ]
        .into_iter()
        .enumerate()
        {
            desk.clock = Some(Clock::set(2026, 12, 5, 12, n as u32));
            put(&mut desk, title, "Ada", priority, due);
        }
        let col = desk.column(TaskState::ToDo, &Filter::default());
        assert_eq!(titles(&col), ["Urgent", "High, due sooner", "High, due sooner, with a time", "High, due later", "High, no day", "Plain, due", "Plain, older", "Plain, newer", "Low, due first"]);
        assert_eq!(col.older, 0);
        assert!(desk.column(TaskState::Working, &Filter::default()).cards.is_empty());
    }

    #[test]
    fn filters_take_a_rivets_cards_a_conversations_or_both() {
        let mut desk = desk();
        put(&mut desk, "Ada's", "Ada", Priority::None, None);
        put(&mut desk, "Kai's", "Kai", Priority::None, None);
        desk.apply("Nova", "room:sams-birthday", &[crate::board::Move::Give { rivet: "Ada".into(), title: "From the room".into() }]);
        let show = |f: Filter| titles(&desk.column(TaskState::ToDo, &f));
        assert_eq!(show(Filter::default()), ["Ada's", "Kai's", "From the room"]);
        assert_eq!(show(Filter { rivet: Some("Ada".into()), ..Filter::default() }), ["Ada's", "From the room"]);
        assert_eq!(show(Filter { conv: Some("room:sams-birthday".into()), ..Filter::default() }), ["From the room"]);
        assert_eq!(show(Filter { conv: Some("chat:ada".into()), rivet: Some("Ada".into()), older: false }), ["Ada's"]);
        assert!(show(Filter { conv: Some("chat:kai".into()), rivet: Some("Ada".into()), older: false }).is_empty());
    }

    #[test]
    fn done_cards_from_more_than_a_week_ago_wait_behind_show_older() {
        let mut desk = desk();
        let now = desk.time().at;
        for (title, ago) in [("Eight days", 8 * DAY), ("A week and a minute", 7 * DAY + 60), ("A week to the second", 7 * DAY), ("Yesterday", DAY)] {
            let id = put(&mut desk, title, "Ada", Priority::None, None);
            let t = desk.card_mut(&id).unwrap();
            t.state = TaskState::Done;
            t.moved = now - ago;
        }
        let id = put(&mut desk, "From before times were kept", "Ada", Priority::None, None);
        let t = desk.card_mut(&id).unwrap();
        (t.state, t.moved, t.made) = (TaskState::Done, 0, 0);
        let id = put(&mut desk, "Open for a month", "Ada", Priority::None, None);
        desk.card_mut(&id).unwrap().moved = now - 30 * DAY;
        let col = desk.column(TaskState::Done, &Filter::default());
        assert_eq!((titles(&col), col.older), (vec!["From before times were kept".to_string(), "A week to the second".into(), "Yesterday".into()], 2));
        let all = desk.column(TaskState::Done, &Filter { older: true, ..Filter::default() });
        assert_eq!((all.cards.len(), all.older), (5, 2), "Show Older brings them back, and still says how many they are");
        let other = desk.column(TaskState::Done, &Filter { rivet: Some("Kai".into()), ..Filter::default() });
        assert_eq!((other.cards.len(), other.older), (0, 0), "only the filter's own cards are counted");
        assert_eq!(desk.column(TaskState::ToDo, &Filter::default()).cards.len(), 1, "an open card is never old");
    }

    #[test]
    fn the_persons_changes_are_steps_in_the_cards_history() {
        let mut desk = desk();
        let noon = desk.time().at;
        let id = put(&mut desk, "  Order   the cake ", "Kai", Priority::None, None);
        let card = desk.card(&id).unwrap();
        assert_eq!((card.title.as_str(), card.state, card.by.clone(), card.conv.as_str(), card.made, card.history.len()), ("Order the cake", TaskState::ToDo, Who::Person, "chat:kai", noon, 0));
        desk.clock = Some(Clock::set(2026, 12, 5, 12, 5));
        let mut e = CardEdit::of(desk.card(&id).unwrap());
        assert_eq!(desk.edit_card(&id, &e), Ok(0), "saving what is there changes nothing");
        e.title = "Order the chocolate cake".into();
        e.priority = Priority::Urgent;
        e.due = Due::parse("2026-12-10 14:00");
        e.notes = "No nuts.\n".into();
        assert_eq!(desk.edit_card(&id, &e), Ok(4));
        assert!(desk.move_card(&id, TaskState::Working));
        assert!(!desk.move_card(&id, TaskState::Working), "it is there already");
        assert_eq!(desk.give_to(&id, "Ada"), Ok(true));
        assert_eq!(desk.give_to(&id, "Ada"), Ok(false));
        e.due = None;
        e.rivet = "Milo".into();
        assert_eq!(desk.edit_card(&id, &e), Ok(1), "the Rivet isn't this call's to change");
        let card = desk.card(&id).unwrap();
        assert_eq!((card.title.as_str(), card.priority, card.due, card.notes.as_str(), card.rivet.as_str(), card.state, card.moved), ("Order the chocolate cake", Priority::Urgent, None, "No nuts.", "Ada", TaskState::Working, noon + 300));
        assert!(card.history.iter().all(|s| s.by == Who::Person && s.at == noon + 300), "each is the person's, at the desk's time: {:?}", card.history);
        let what: Vec<(TaskState, TaskState, Change)> = card.history.iter().map(|s| (s.from, s.to, s.what.clone())).collect();
        use TaskState::{ToDo, Working};
        assert_eq!(
            what,
            [(ToDo, ToDo, Change::Title), (ToDo, ToDo, Change::Priority(Priority::Urgent)), (ToDo, ToDo, Change::Due(Due::parse("2026-12-10 14:00"))), (ToDo, ToDo, Change::Notes), (ToDo, Working, Change::Moved), (Working, Working, Change::Rivet("Ada".into())), (Working, Working, Change::Due(None)),]
        );
        // The file and the server's JSON keep each step's kind, and read it back.
        let mut back = Task { title: card.title.clone(), rivet: card.rivet.clone(), state: card.state, conv: card.conv.clone(), ..Task::default() };
        let more = card.record_more();
        back.read_more(&more.iter().map(String::as_str).collect::<Vec<_>>());
        assert_eq!(&back, card);
        assert_eq!(Task::from_json(&card.json()).as_ref(), Some(card));
        assert_eq!(card.json()["history"][2]["what"], "due:2026-12-10 14:00");
        assert!(desk.delete_card(&id).is_some() && desk.card(&id).is_none() && desk.delete_card(&id).is_none());
        assert_eq!(desk.edit_card(&id, &e), Err("That card is gone.".into()));
    }

    #[test]
    fn a_card_needs_a_title_and_a_rivet_and_never_holds_a_key() {
        let mut desk = desk();
        let key = format!("sk-{}", "a1B2c3D4".repeat(5));
        let new = |title: &str, rivet: &str, notes: &str| CardEdit { title: title.into(), rivet: rivet.into(), notes: notes.into(), ..CardEdit::default() };
        assert_eq!(desk.put_card(&new("  ", "Ada", "")), Err("A card needs a title.".into()));
        assert_eq!(desk.put_card(&new(&"x".repeat(TITLE_MAX + 1), "Ada", "")), Err("A card's title can be 80 characters at most.".into()));
        assert_eq!(desk.put_card(&new("Cake", "", "")), Err("Choose a Rivet for the card.".into()));
        assert_eq!(desk.put_card(&new("Cake", "Davis", "")), Err("Choose a Rivet for the card.".into()));
        assert!(desk.put_card(&new(&key, "Ada", "")).is_err() && desk.put_card(&new("Cake", "Ada", &format!("Use this\n{key}"))).is_err(), "a key goes on no card");
        assert!(desk.tasks.is_empty());
        let id = desk.put_card(&new("Cake", "Ada", &"n".repeat(NOTES_MAX + 50))).unwrap();
        assert_eq!(desk.card(&id).unwrap().notes.chars().count(), NOTES_MAX);
    }

    #[test]
    fn an_age_is_a_few_words() {
        let said: Vec<String> = [0, 59, 60, 3599, 3600, 23 * 3600, DAY, 2 * DAY, 13 * DAY, 14 * DAY, 60 * DAY].into_iter().map(age).collect();
        assert_eq!(said, ["just now", "just now", "1 min", "59 min", "1 hr", "23 hr", "1 day", "2 days", "13 days", "2 weeks", "8 weeks"]);
        let mut card = Task::default();
        assert_eq!(card.in_column(100), None, "a card from before times were kept has no age");
        card.moved = 40;
        assert_eq!(card.in_column(100), Some(60));
    }
}
