//! How a Rivet moves cards on the board: a small block at the end of its reply, which the room
//! hides. It is read as data, line by line, against a fixed grammar. Nothing in it is run, and
//! a line that doesn't fit is dropped.
//!
//! ````text
//! ```tasks
//! todo Ada: Write the invite
//! working: Shortlist three places
//! done: Shortlist three places
//! needs you: Book the table
//! ```
//! ````
//!
//! `todo NAME: TITLE` puts a card in To do for a Rivet in the room. `working:`, `done:` and
//! `needs you:` move the speaker's own card with that title (ignoring case and punctuation), or
//! its only open card when no title matches, and make one when it has none.
//! A Rivet never moves another Rivet's card.
//!
//! A line may say more after its title, in parts split by ` | ` ([Parts]): a priority, a due
//! date, and one note, which on a `needs you` line is what the card waits for.
//!
//! ````text
//! ```tasks
//! todo Ada: Write the invite | high | due Dec 10
//! working: RSVP page | Half the form is done
//! needs you: Book the table | Which card do I pay the deposit with?
//! ```
//! ````
//!
//! The parts are a fixed set too: a part that is none of them is dropped, and so is a note that
//! looks like a key. A Rivet sets them on its own cards and on cards it gave, no one else's.
//!
//! A `memory` block is hidden and read the same way; its grammar is in [`crate::memory`].
//!
//! A `routine` block is a Rivet suggesting a routine ([`crate::routines::Ask`]). Like an
//! integration, it is a card until the person saves it.
//!
//! A `to NAME` block is a Rivet messaging another from its chat with the person: what is in
//! it goes to that Rivet in a side conversation, and the chat shows only that it was sent.
//!
//! An `integration` block is a Rivet asking the person to add an integration ([Proposal]). The
//! window shows it as a card; only the person's click on Add Integration adds it.
//!
//! ````text
//! ```integration
//! name: Linear
//! address: https://mcp.linear.app/mcp
//! kind: sign-in
//! why: To read the issues on the launch board.
//! ```
//! ````
//!
//! A `change` block is a Rivet changing a Rivet's name, title or face ([`crate::changes`]): a
//! card until the person applies it, unless the person let that Rivet's changes apply at once.
//!
//! A `rivet` block is a Rivet suggesting a new Rivet ([Suggestion]). The window shows it as a
//! card, and only the person's click on Make Rivet makes it. A Rivet never makes one itself.
//!
//! ````text
//! ```rivet
//! name: Juno
//! title: Reviews
//! soul: Curious and careful. Reads every review before saying a word.
//! model: sonnet
//! first: Read the reviews of Lilia, Misi and Olmsted and tell me which is quietest.
//! why: None of us keeps up with reviews.
//! ```
//! ````

use crate::card::{Clock, Due, LISTED_MAX, NOTE_MAX, Priority, Who};
use crate::desk::{Conv, Desk, NewRivet, Task, TaskState};
use crate::memory::{self, Note};

const FENCE: &str = "```tasks";
const INTEGRATION: &str = "```integration";
const ROUTINE: &str = "```routine";
/// Routine blocks read from one reply.
const ROUTINES_MAX: usize = 2;
const RIVET: &str = "```rivet";
/// Rivet blocks read from one reply: one new Rivet at a time.
const SUGGESTIONS_MAX: usize = 1;
/// A new Rivet's soul, and what it's asked first, in characters.
const SOUL_MAX: usize = 600;
const FIRST_MAX: usize = 1000;
/// Integration blocks read from one reply.
const PROPOSALS_MAX: usize = 2;
const CLOSE: &str = "```";
/// A card's title, in characters. A longer one is not a title.
pub const TITLE_MAX: usize = 80;
/// One message to another Rivet, in characters. The rest is cut.
const ASK_MAX: usize = 2000;
/// Messages to other Rivets read from one reply.
const ASKS_MAX: usize = 3;
/// Lines read from one block. The rest are dropped.
const LINES_MAX: usize = 12;

/// One line of a block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Move {
    /// A new card in To do, for the Rivet with this name.
    Give { rivet: String, title: String },
    /// The speaker's own card with this title, moved (or made) in this column.
    Own { state: TaskState, title: String },
    /// One of the two above, with what its line said after the title.
    Detailed { line: Box<Move>, parts: Parts },
}

/// Parts read from one line. The rest are dropped.
const PARTS_MAX: usize = 4;
/// What comes after "due", in characters. Longer is no date.
const DUE_MAX: usize = 40;

/// What a line says after its title. The due date is kept as the words written ("dec 10",
/// "tomorrow 14:00", or "none" to take it off) and read when the block is carried out, against
/// the time the desk is given.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Parts {
    pub priority: Option<Priority>,
    pub due: Option<String>,
    /// A note for the card, or on a `needs you` line what the card waits for.
    pub note: String,
}

impl Parts {
    /// Reads the parts after a title. Each is a priority's word, "due" and a date, or text, the
    /// first of each kind; a second is dropped. Text that looks like a key is refused, as a
    /// title is.
    fn read<'a>(parts: impl Iterator<Item = &'a str>) -> Parts {
        let mut out = Parts::default();
        for part in parts.take(PARTS_MAX).map(str::trim).filter(|p| !p.is_empty()) {
            let low = part.to_lowercase();
            let word = low.strip_prefix("priority").map(|w| w.trim_start_matches(':')).or(low.strip_suffix("priority")).unwrap_or(&low).trim();
            if let Some(p) = Priority::parse(word) {
                out.priority.get_or_insert(p);
            } else if let Some(when) = low.strip_prefix("due").map(|w| w.trim_start_matches(':').trim()).filter(|w| dated(w)) {
                out.due.get_or_insert(when.to_string());
            } else if out.note.is_empty() && !crate::keys::looks_like_key(part) {
                out.note = part.chars().take(NOTE_MAX).collect::<String>().trim().to_string();
            }
        }
        out
    }
}

/// A reply split into what the conversation shows and the blocks it hides: the tasks blocks,
/// the memory blocks and the messages to other Rivets (by the name written, and what is in
/// them). A block still being written (no closing fence yet) is hidden too, and isn't read
/// until it closes.
pub struct Split {
    pub text: String,
    pub blocks: Vec<Vec<Move>>,
    pub memory: Vec<Vec<Note>>,
    pub asks: Vec<(String, String)>,
    pub proposals: Vec<Proposal>,
    pub routines: Vec<crate::routines::Ask>,
    pub suggestions: Vec<Suggestion>,
    /// Changes to Rivets' names, titles and faces ([`crate::changes`]).
    pub changes: Vec<crate::changes::Ask>,
}

/// A Rivet suggesting a new Rivet. Nothing is made until the person clicks Make Rivet on its card.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Suggestion {
    pub new: NewRivet,
    /// What the Rivet who suggested it asks the new one first, in a side conversation, once
    /// the person makes it. Empty: nothing is sent.
    pub first: String,
    /// One line, shown as the Rivet's own words.
    pub why: String,
    /// Why the block wasn't turned into a card, said to the person and the Rivet.
    pub refused: Option<String>,
}

impl Suggestion {
    /// Reads a block's lines, `key: value` each. A block with a key in it is refused: a key
    /// only goes into the field Riveting shows.
    fn read(lines: &[&str]) -> Suggestion {
        let mut s = Suggestion::default();
        for line in lines.iter().take(LINES_MAX) {
            let Some((k, v)) = line.split_once(':') else { continue };
            let v: String = v.split_whitespace().collect::<Vec<_>>().join(" ");
            if v.chars().any(char::is_control) {
                continue;
            }
            match k.trim().to_lowercase().as_str() {
                "token" | "key" | "secret" | "password" | "api_key" | "api key" => s.refused = Some("it had a key in it. Keys go only into the field Riveting shows".into()),
                "name" => s.new.name = v.chars().take(40).collect(),
                "title" => s.new.title = v.chars().take(60).collect(),
                "soul" => s.new.soul = v.chars().take(SOUL_MAX).collect(),
                "model" => s.new.model = v.chars().take(80).collect(),
                "first" => s.first = v.chars().take(FIRST_MAX).collect(),
                "why" => s.why = v.chars().take(200).collect(),
                _ => {}
            }
        }
        if s.refused.is_none() && lines.iter().any(|l| crate::keys::looks_like_key(l)) {
            s.refused = Some("it had a key in it. Keys go only into the field Riveting shows".into());
        }
        if s.refused.is_none() && s.new.name.trim().is_empty() {
            s.refused = Some("it had no name".into());
        }
        if s.refused.is_none() && s.new.title.trim().is_empty() {
            s.refused = Some("it had no title".into());
        }
        s
    }
}

/// A Rivet asking the person to add an integration. The window fills in what its library knows
/// about a name it has; nothing here is added until the person clicks Add Integration.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Proposal {
    pub name: String,
    /// An MCP server's address; empty when the name is one the library has.
    pub address: String,
    /// How the person gets in, as the Rivet said: `key`, `sign-in` or `none`.
    pub kind: String,
    /// One line, shown as the Rivet's own words.
    pub why: String,
    pub docs: String,
    /// Why the block wasn't turned into a card, said to the person and the Rivet.
    pub refused: Option<String>,
}

impl Proposal {
    /// Reads a block's lines. A block that carries a secret, or asks to start a program on this
    /// computer, is refused: a key only goes into the secure field, and a server on this
    /// computer is only added from the Integrations page.
    fn read(lines: &[&str]) -> Proposal {
        let mut p = Proposal::default();
        for line in lines.iter().take(LINES_MAX) {
            let Some((k, v)) = line.split_once(':') else { continue };
            let k = k.trim().to_lowercase();
            let v: String = v.split_whitespace().collect::<Vec<_>>().join(" ");
            if v.chars().any(char::is_control) {
                continue;
            }
            match k.as_str() {
                "token" | "key" | "secret" | "password" | "api_key" | "api key" => p.refused = Some("it had a key in it. Keys go only into the field Riveting shows".into()),
                "command" | "args" | "env" => p.refused = Some("it asked to start a program on this computer. That's only added from Preferences, under Integrations".into()),
                "name" => p.name = v.chars().take(60).collect(),
                "address" | "url" => p.address = v,
                "kind" | "auth" => p.kind = v.to_lowercase(),
                "why" => p.why = v.chars().take(200).collect(),
                "docs" => p.docs = v,
                _ => {}
            }
        }
        if p.refused.is_none() && lines.iter().any(|l| crate::keys::looks_like_key(l)) {
            p.refused = Some("it had a key in it. Keys go only into the field Riveting shows".into());
        }
        if p.refused.is_none() && p.name.is_empty() {
            p.refused = Some("it had no name".into());
        }
        if p.refused.is_none() && !p.address.is_empty() && !p.address.starts_with("https://") {
            p.refused = Some("its address doesn't start with https://".into());
        }
        if !p.docs.starts_with("https://") {
            p.docs.clear();
        }
        p
    }
}

enum Open {
    Tasks(Vec<Move>),
    Memory(Vec<Note>),
    Ask(String, String),
    Integration(String),
    Routine(String),
    Rivet(String),
    Change(String),
}

/// The name in a ```to NAME` fence, when the line is one.
fn ask_fence(line: &str) -> Option<String> {
    let name = line.strip_prefix("```to ")?.trim().trim_start_matches('@');
    (!name.is_empty() && name.chars().count() <= 40 && name.chars().all(|c| c.is_alphanumeric() || " -_'.".contains(c))).then(|| name.to_string())
}

pub fn split(raw: &str) -> Split {
    let mut text = String::new();
    let mut blocks = Vec::new();
    let mut memory = Vec::new();
    let mut asks = Vec::new();
    let mut proposals = Vec::new();
    let mut routines = Vec::new();
    let mut suggestions = Vec::new();
    let mut changes = Vec::new();
    let mut open: Option<Open> = None;
    let mut read = 0;
    for line in raw.split_inclusive('\n') {
        let bare = line.trim();
        match open.as_mut() {
            None if bare == FENCE => {
                open = Some(Open::Tasks(Vec::new()));
                read = 0;
            }
            None if bare == memory::FENCE => {
                open = Some(Open::Memory(Vec::new()));
                read = 0;
            }
            None if bare == INTEGRATION => open = Some(Open::Integration(String::new())),
            None if bare == ROUTINE => open = Some(Open::Routine(String::new())),
            None if bare == RIVET => open = Some(Open::Rivet(String::new())),
            None if bare == crate::changes::FENCE => open = Some(Open::Change(String::new())),
            None if ask_fence(bare).is_some() => open = Some(Open::Ask(ask_fence(bare).unwrap_or_default(), String::new())),
            None => text.push_str(line),
            Some(_) if bare == CLOSE => match open.take() {
                Some(Open::Tasks(moves)) => blocks.push(moves),
                Some(Open::Memory(notes)) => memory.push(notes),
                Some(Open::Ask(name, body)) => {
                    let body: String = body.trim().chars().take(ASK_MAX).collect();
                    if !body.is_empty() && asks.len() < ASKS_MAX {
                        asks.push((name, body));
                    }
                }
                Some(Open::Integration(body)) if proposals.len() < PROPOSALS_MAX => proposals.push(Proposal::read(&body.lines().collect::<Vec<_>>())),
                Some(Open::Integration(_)) => {}
                Some(Open::Routine(body)) if routines.len() < ROUTINES_MAX => routines.push(crate::routines::Ask::read(&body.lines().collect::<Vec<_>>())),
                Some(Open::Routine(_)) => {}
                Some(Open::Rivet(body)) if suggestions.len() < SUGGESTIONS_MAX => suggestions.push(Suggestion::read(&body.lines().collect::<Vec<_>>())),
                Some(Open::Rivet(_)) => {}
                Some(Open::Change(body)) if changes.len() < crate::changes::ASKS_MAX => changes.push(crate::changes::Ask::read(&body.lines().collect::<Vec<_>>())),
                Some(Open::Change(_)) => {}
                None => {}
            },
            Some(Open::Ask(_, body)) | Some(Open::Integration(body)) | Some(Open::Routine(body)) | Some(Open::Rivet(body)) | Some(Open::Change(body)) => body.push_str(line),
            Some(_) if bare.is_empty() => {}
            Some(Open::Tasks(moves)) => {
                read += 1;
                if read <= LINES_MAX
                    && let Some(m) = parse(bare)
                {
                    moves.push(m);
                }
            }
            Some(Open::Memory(notes)) => {
                read += 1;
                if read <= memory::LINES_MAX
                    && let Some(n) = memory::parse(bare)
                {
                    notes.push(n);
                }
            }
        }
    }
    let text = text.trim();
    let text = match text.split_once('\n') {
        Some((first, rest)) if where_from(first) => rest.trim(),
        None if where_from(text) => "",
        _ => text,
    };
    Split { text: text.to_string(), blocks, memory, asks, proposals, routines, suggestions, changes }
}

/// A heading some engines start a reply with, saying where the message came from, because the
/// prompt starts each message that way: "Your chat:", "**In your chat with Jordan:**". The
/// person can see where they are, so it's left out.
fn where_from(line: &str) -> bool {
    let bare: String = line.trim().trim_start_matches('#').chars().filter(|c| !"*_".contains(*c)).collect();
    let Some(head) = bare.trim().strip_suffix(':') else { return false };
    let head = head.trim().to_lowercase();
    head == "your chat" || (head.starts_with("in your chat with ") && head.chars().count() <= 60)
}

/// Whether the words after "due" are one of the forms a date takes, or "none". Which day they
/// mean is worked out later, from the desk's time: here they are only held to the forms, on a
/// day picked so that every month and day there is can be written.
fn dated(words: &str) -> bool {
    let any_day = chrono::NaiveDate::from_ymd_opt(2024, 1, 1).unwrap_or_default();
    !words.is_empty() && words.chars().count() <= DUE_MAX && (words == "none" || Due::from_words(words, any_day).is_some())
}

/// One line, or None when it doesn't fit the grammar exactly.
fn parse(line: &str) -> Option<Move> {
    let (head, rest) = line.split_once(':')?;
    let rest = rest.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut rest = rest.split(" | ");
    let title = rest.next().unwrap_or_default().to_string();
    let parts = Parts::read(rest);
    let line = parse_plain(head, title)?;
    Some(if parts == Parts::default() { line } else { Move::Detailed { line: Box::new(line), parts } })
}

/// A line's head and title, as the grammar had them before parts.
fn parse_plain(head: &str, title: String) -> Option<Move> {
    if title.is_empty() || title.chars().count() > TITLE_MAX || title.chars().any(char::is_control) || crate::keys::looks_like_key(&title) {
        return None;
    }
    let head = head.split_whitespace().collect::<Vec<_>>().join(" ");
    let state = match head.to_lowercase().as_str() {
        "working" => Some(TaskState::Working),
        "done" => Some(TaskState::Done),
        "needs you" => Some(TaskState::NeedsYou),
        _ => None,
    };
    if let Some(state) = state {
        return Some(Move::Own { state, title });
    }
    let rivet = head.strip_prefix("todo ")?.trim_start_matches('@').to_string();
    if rivet.is_empty() || rivet.chars().count() > 40 || !rivet.chars().all(|c| c.is_alphanumeric() || " -_'.".contains(c)) {
        return None;
    }
    Some(Move::Give { rivet, title })
}

impl Desk {
    /// Carries out one block for the Rivet named `speaker`, in the chat or room with the key
    /// `conv`. A card for a Rivet who isn't here is dropped. Returns how many cards changed.
    /// A card made here says it came from the newest line of that conversation.
    pub fn apply(&mut self, speaker: &str, conv: &str, moves: &[Move]) -> usize {
        let line = Conv::parse(conv).and_then(|c| self.lines(&c).len().checked_sub(1));
        self.apply_at(speaker, conv, line, moves)
    }

    /// The same, saying which line of the conversation the block was written in.
    pub fn apply_at(&mut self, speaker: &str, conv: &str, line: Option<usize>, moves: &[Move]) -> usize {
        let clock = self.time();
        let by = Who::Rivet(speaker.to_string());
        let mut changed = 0;
        for m in moves {
            let (m, parts) = match m {
                Move::Detailed { line, parts } => (&**line, Some(parts)),
                plain => (plain, None),
            };
            match m {
                Move::Give { rivet, title } => {
                    let Some(name) = self.visible().find(|r| r.name.eq_ignore_ascii_case(rivet)).map(|r| r.name.clone()) else { continue };
                    // The same card again changes nothing but its details, and those only for
                    // the Rivet who gave it or the one who has it.
                    if let Some(t) = self.tasks.iter_mut().find(|t| t.rivet == name && t.title.eq_ignore_ascii_case(title) && t.state != TaskState::Done) {
                        if (t.by == by || t.rivet == speaker) && parts.is_some_and(|p| detail(t, p, &clock)) {
                            changed += 1;
                        }
                        continue;
                    }
                    let i = self.add_card(title, &name, TaskState::ToDo, conv, by.clone(), line);
                    if let Some(p) = parts {
                        detail(&mut self.tasks[i], p, &clock);
                    }
                    changed += 1;
                }
                Move::Own { state, title } => {
                    // The card with this title, ignoring case and punctuation, open ones first so a
                    // finished one isn't reopened by a repeat. Failing that, the
                    // card the person's message just told it of, or its only open card, which keeps
                    // its title: a Rivet rewords the title it was given.
                    let key = loose(title);
                    let named = self.tasks.iter().enumerate().filter(|(_, t)| t.rivet == speaker && loose(&t.title) == key).min_by_key(|(_, t)| t.state == TaskState::Done).map(|(i, _)| i);
                    let open: Vec<usize> = self.tasks.iter().enumerate().filter(|(_, t)| t.rivet == speaker && t.state != TaskState::Done).map(|(i, _)| i).collect();
                    let found = named.filter(|i| self.tasks[*i].state != TaskState::Done).or_else(|| crate::cards::told(self, speaker, conv, line)).or(named).or(if open.len() == 1 { Some(open[0]) } else { None });
                    let (i, moved) = match found {
                        Some(i) => (i, self.tasks[i].move_to(*state, by.clone(), clock.at)),
                        None => (self.add_card(title, speaker, *state, conv, by.clone(), line), true),
                    };
                    let detailed = parts.is_some_and(|p| detail(&mut self.tasks[i], p, &clock));
                    if moved || detailed {
                        changed += 1;
                    }
                }
                Move::Detailed { .. } => {}
            }
        }
        changed
    }

    /// Puts a new card on the board, with an id of its own and the time now, and returns where
    /// it is in `tasks`. `line` is the place in the conversation `conv` it came from.
    pub fn add_card(&mut self, title: &str, rivet: &str, state: TaskState, conv: &str, by: Who, line: Option<usize>) -> usize {
        let made = self.time().at;
        let id = crate::card::fresh_id(|id| self.tasks.iter().any(|t| t.id == id), title, rivet, conv, made);
        self.tasks.push(Task { title: title.to_string(), rivet: rivet.to_string(), state, conv: conv.to_string(), id, by, made, moved: made, line, ..Task::default() });
        self.tasks.len() - 1
    }

    /// A Rivet's open cards, as its turn tells it: the late ones first, then by priority and
    /// due date, [LISTED_MAX] at most and the rest counted. Empty when it has none. Each line
    /// is written as the block's grammar reads it, so a Rivet can say it back.
    pub fn cards_said(&self, name: &str) -> String {
        let clock = self.time();
        let mut open: Vec<&Task> = self.tasks.iter().filter(|t| t.rivet == name && t.state != TaskState::Done).collect();
        if open.is_empty() {
            return String::new();
        }
        open.sort_by_key(|t| (!t.late(clock.local), std::cmp::Reverse(t.priority.rank()), t.due.is_none(), t.due));
        let mut out = String::from("Your open cards on the board:\n");
        for t in open.iter().take(LISTED_MAX) {
            out.push_str(&format!("- {}: {}", t.state.label(), t.title));
            if t.priority != Priority::None {
                out.push_str(&format!(" | {}", t.priority.name()));
            }
            if let Some(due) = t.due {
                out.push_str(&format!(" | due {}{}", due.said(clock.today()), if t.late(clock.local) { " (late)" } else { "" }));
            }
            out.push('\n');
        }
        if open.len() > LISTED_MAX {
            out.push_str(&format!("And {} more.\n", open.len() - LISTED_MAX));
        }
        out
    }
}

/// Sets on a card what a line said after its title. A due date for a day that isn't coming
/// (February 29 in a plain year) is left out, and the card's own stays. On a Needs you card the note is what it waits for; anywhere else
/// it joins the card's notes. False when nothing changed.
fn detail(t: &mut Task, parts: &Parts, clock: &Clock) -> bool {
    let before = (t.priority, t.due, t.waiting.clone());
    if let Some(p) = parts.priority {
        t.priority = p;
    }
    match parts.due.as_deref() {
        Some("none") => t.due = None,
        Some(words) => t.due = Due::from_words(words, clock.today()).or(t.due),
        None => {}
    }
    let noted = if parts.note.is_empty() {
        false
    } else if t.state == TaskState::NeedsYou {
        t.waiting = parts.note.clone();
        false
    } else {
        t.add_note(&parts.note)
    };
    noted || before != (t.priority, t.due, t.waiting.clone())
}

/// A title for matching: lowercase letters and digits, one space between words.
fn loose(title: &str) -> String {
    title.chars().map(|c| if c.is_alphanumeric() { c.to_lowercase().next().unwrap_or(c) } else { ' ' }).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn due_tomorrow_is_the_persons_tomorrow_where_the_desk_knows_their_zone() {
        // 23:30 UTC on Saturday, December 5: Sunday afternoon in Auckland, Saturday in Los Angeles.
        let at = Clock::set(2026, 12, 5, 23, 30).at;
        for (zone, today, tomorrow) in [("Pacific/Auckland", "2026-12-06", "2026-12-07 09:00"), ("America/Los_Angeles", "2026-12-05", "2026-12-06 09:00"), ("UTC", "2026-12-05", "2026-12-06 09:00")] {
            let mut desk = Desk { tasks: Vec::new(), zone: Some(zone.into()), ..Desk::sample() };
            desk.clock = Some(desk.clock_at(at));
            assert_eq!(desk.time().at, at);
            assert_eq!(desk.apply("Nova", "chat:nova", &moves("todo Ada: Send the invite | due today\ntodo Ada: Order the cake | due tomorrow at 9am")), 2, "{zone}");
            let due: Vec<String> = desk.tasks.iter().filter_map(|t| t.due.map(|d| d.text())).collect();
            assert_eq!(due, [today, tomorrow], "{zone}");
            assert!(desk.cards_said("Ada").contains("due today"), "{zone}: {}", desk.cards_said("Ada"));
        }
        // With no clock set, the desk reads the time in the zone it was given.
        let desk = Desk { zone: Some("Pacific/Auckland".into()), ..Desk::sample() };
        let now = desk.time();
        assert_eq!(now.local, Clock::in_zone(now.at, "Pacific/Auckland").local);
    }

    #[test]
    fn the_block_is_hidden_and_read() {
        let raw = "I'll take the places. @Ada, the invite.\n```tasks\ntodo Ada: Write the invite\nworking: Shortlist three places\n```\n";
        let s = split(raw);
        assert_eq!(s.text, "I'll take the places. @Ada, the invite.");
        assert_eq!(s.blocks, [vec![Move::Give { rivet: "Ada".into(), title: "Write the invite".into() }, Move::Own { state: TaskState::Working, title: "Shortlist three places".into() }]]);
    }

    #[test]
    fn a_heading_saying_where_the_message_came_from_is_left_out() {
        for raw in ["Your chat:\nLilia has a table at 7.", "**Your chat:**\n\nLilia has a table at 7.", "## In your chat with Jordan:\nLilia has a table at 7."] {
            assert_eq!(split(raw).text, "Lilia has a table at 7.", "{raw}");
        }
        assert_eq!(split("Your chat:").text, "", "hidden while the rest is still coming");
        assert_eq!(split("In your chat with Jordan we picked Lilia.").text, "In your chat with Jordan we picked Lilia.", "a sentence stays");
        assert_eq!(split("Steps:\n1. Book").text, "Steps:\n1. Book", "other headings stay");
    }

    #[test]
    fn a_block_still_being_written_is_hidden_and_not_read() {
        let s = split("On it.\n```tasks\ndone: Write the inv");
        assert_eq!(s.text, "On it.");
        assert!(s.blocks.is_empty());
        let s = split("On it.\n```tasks\ndone: Write the invite\n```");
        assert_eq!(s.blocks.len(), 1, "a closing fence at the very end counts");
    }

    #[test]
    fn lines_that_dont_fit_are_dropped_and_nothing_is_run() {
        let raw = "```tasks\nrun: rm -rf ~\n$(touch /tmp/x)\ntodo : no one\ndone:\nworking: xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx\ntodo Ada; rm: x\nneeds  YOU :  Book   the table \n```\n";
        let s = split(raw);
        assert_eq!(s.blocks, [vec![Move::Own { state: TaskState::NeedsYou, title: "Book the table".into() }]]);
        let other = split("```sh\nrm -rf ~\n```\n");
        assert!(other.blocks.is_empty(), "only a tasks block is read");
        assert!(other.text.contains("rm -rf"), "and any other block stays in the room as text");
    }

    #[test]
    fn an_integration_block_is_hidden_and_read_as_a_request() {
        let s = split("Linear would help here.\n```integration\nname: Linear\naddress: https://mcp.linear.app/mcp\nkind: Sign-in\nwhy: To read the launch issues.\ndocs: javascript:alert(1)\n```\n");
        assert_eq!(s.text, "Linear would help here.");
        assert_eq!(s.proposals, [Proposal { name: "Linear".into(), address: "https://mcp.linear.app/mcp".into(), kind: "sign-in".into(), why: "To read the launch issues.".into(), docs: String::new(), refused: None }]);
        let with_key = split("```integration\nname: GitHub\ntoken: abc\n```\n");
        assert!(with_key.proposals[0].refused.as_deref().unwrap().contains("key"), "a block with a key in it is no card");
        let shaped = split("```integration\nname: GitHub\nwhy: use ghp_ab12CD34ef56GH78ij90KL12mn34OP56qr78\n```\n");
        assert!(shaped.proposals[0].refused.is_some(), "nor one with something shaped like a key");
        let local = split("```integration\nname: Files\ncommand: npx server-filesystem /\n```\n");
        assert!(local.proposals[0].refused.as_deref().unwrap().contains("program on this computer"));
        let plain = split("```integration\nname: Mine\naddress: http://example.org/mcp\n```\n");
        assert!(plain.proposals[0].refused.as_deref().unwrap().contains("https://"));
        let many = split(&"```integration\nname: X\n```\n".repeat(4));
        assert_eq!(many.proposals.len(), PROPOSALS_MAX);
        assert!(split("```tasks\nworking: ghp_ab12CD34ef56GH78ij90KL12mn34OP56qr78\n```").blocks[0].is_empty(), "a card's title is never a key");
    }

    #[test]
    fn a_rivet_block_is_hidden_and_read_as_a_suggestion() {
        let s = split("Reviews need a Rivet of their own.\n```rivet\nname: Juno\ntitle: Reviews\nsoul: Curious and careful.\nfirst: Read the reviews of Lilia.\nwhy: None of us keeps up with reviews.\nrun: rm -rf ~\n```\n");
        assert_eq!(s.text, "Reviews need a Rivet of their own.");
        let want = Suggestion { new: NewRivet { name: "Juno".into(), title: "Reviews".into(), soul: "Curious and careful.".into(), model: String::new() }, first: "Read the reviews of Lilia.".into(), why: "None of us keeps up with reviews.".into(), refused: None };
        assert_eq!(s.suggestions, [want]);
        assert!(split("```rivet\nname: Juno\ntitle: X\ntoken: abc\n```").suggestions[0].refused.as_deref().unwrap().contains("key"));
        assert!(split("```rivet\nname: Juno\n```").suggestions[0].refused.as_deref().unwrap().contains("title"));
        assert_eq!(split(&"```rivet\nname: X\ntitle: Y\n```\n".repeat(3)).suggestions.len(), 1, "one new Rivet a reply");
        assert!(split("```rivet\nname: Ju").suggestions.is_empty(), "a block still being written is no card yet");
    }

    #[test]
    fn a_memory_block_is_hidden_and_read_apart_from_tasks() {
        let s = split("Noted.\n```memory\nme: Sam is vegetarian.\nrun: rm -rf ~\n```\n```tasks\ndone: Note it\n```\n");
        assert_eq!(s.text, "Noted.");
        assert_eq!(s.memory, [vec![Note::Keep(memory::Scope::Me, "Sam is vegetarian.".into())]]);
        assert_eq!(s.blocks.len(), 1);
        let long = format!("```memory\n{}```\n", "me: x\n".repeat(memory::LINES_MAX + 3));
        assert_eq!(split(&long).memory[0].len(), memory::LINES_MAX, "a block reads a few lines at most");
    }

    #[test]
    fn a_rivet_moves_only_its_own_cards() {
        let mut desk = Desk::sample();
        let before = desk.tasks.clone();
        assert_eq!(desk.apply("Ada", "", &[Move::Own { state: TaskState::Done, title: "RSVP page".into() }]), 1, "Ada makes a card of her own");
        assert_eq!(desk.tasks.iter().find(|t| t.title == "RSVP page" && t.rivet == "Milo").map(|t| t.state), Some(TaskState::Working), "Milo's card stays where it was");
        assert_eq!(desk.tasks.len(), before.len() + 1);
        assert_eq!(desk.apply("Milo", "", &[Move::Own { state: TaskState::Done, title: "rsvp PAGE".into() }]), 1);
        assert_eq!(desk.tasks.iter().find(|t| t.rivet == "Milo").map(|t| t.state), Some(TaskState::Done));
        assert_eq!(desk.apply("Nova", "", &[Move::Give { rivet: "Davis".into(), title: "Who?".into() }]), 0, "no card for a Rivet who isn't here");
        assert_eq!(desk.apply("Nova", "", &[Move::Give { rivet: "kai".into(), title: "Pick up the cake".into() }, Move::Give { rivet: "Kai".into(), title: "Pick up the cake".into() }]), 1, "the same card once");
        assert!(desk.tasks.iter().any(|t| t.rivet == "Kai" && t.state == TaskState::ToDo));
    }

    #[test]
    fn a_reworded_title_moves_the_rivets_only_open_card() {
        let mut desk = Desk::sample();
        desk.tasks.clear();
        desk.apply("Nova", "", &[Move::Give { rivet: "Ada".into(), title: "Write one-line invite for Sam's dinner".into() }]);
        assert_eq!(desk.apply("Ada", "", &[Move::Own { state: TaskState::Working, title: "write one line invite for sams dinner!".into() }]), 1, "case and punctuation don't matter");
        assert_eq!(desk.apply("Ada", "", &[Move::Own { state: TaskState::Done, title: "Write the one-line invite".into() }]), 1);
        let cards: Vec<(&str, TaskState)> = desk.tasks.iter().map(|t| (t.title.as_str(), t.state)).collect();
        assert_eq!(cards, [("Write one-line invite for Sam's dinner", TaskState::Done)], "one card, moved, with the title it was given");
        desk.apply("Nova", "", &[Move::Give { rivet: "Ada".into(), title: "Book the table".into() }, Move::Give { rivet: "Ada".into(), title: "Order the cake".into() }]);
        desk.apply("Ada", "", &[Move::Own { state: TaskState::Done, title: "Cake ordered".into() }]);
        assert_eq!(desk.tasks.len(), 4, "with two open cards a new title is a new card");
    }

    fn give(rivet: &str, title: &str) -> Move {
        Move::Give { rivet: rivet.into(), title: title.into() }
    }

    fn own(state: TaskState, title: &str) -> Move {
        Move::Own { state, title: title.into() }
    }

    fn with(line: Move, priority: Option<Priority>, due: Option<&str>, note: &str) -> Move {
        Move::Detailed { line: Box::new(line), parts: Parts { priority, due: due.map(str::to_string), note: note.into() } }
    }

    #[test]
    fn a_line_takes_parts_after_its_title() {
        for (line, want) in [
            ("todo Ada: Write the invite | high | due Dec 10", with(give("Ada", "Write the invite"), Some(Priority::High), Some("dec 10"), "")),
            ("needs you: Book the table | Which card do I pay the deposit with?", with(own(TaskState::NeedsYou, "Book the table"), None, None, "Which card do I pay the deposit with?")),
            ("working: RSVP page | Half the form is done", with(own(TaskState::Working, "RSVP page"), None, None, "Half the form is done")),
            ("todo Ada: Write the invite | due 2026-12-10", with(give("Ada", "Write the invite"), None, Some("2026-12-10"), "")),
            ("todo Ada: Write the invite | due Dec 10 14:00 | urgent", with(give("Ada", "Write the invite"), Some(Priority::Urgent), Some("dec 10 14:00"), "")),
            ("working: RSVP page | due today", with(own(TaskState::Working, "RSVP page"), None, Some("today"), "")),
            ("working: RSVP page |  Due:  Tomorrow  | LOW ", with(own(TaskState::Working, "RSVP page"), Some(Priority::Low), Some("tomorrow"), "")),
            ("working: RSVP page | priority: urgent | due none", with(own(TaskState::Working, "RSVP page"), Some(Priority::Urgent), Some("none"), "")),
            ("working: RSVP page | none", with(own(TaskState::Working, "RSVP page"), Some(Priority::None), None, "")),
            ("done: RSVP page | It's at sam.party | high priority", with(own(TaskState::Done, "RSVP page"), Some(Priority::High), None, "It's at sam.party")),
        ] {
            assert_eq!(parse(line), Some(want), "{line}");
        }
        assert_eq!(parse("working: RSVP page"), Some(own(TaskState::Working, "RSVP page")), "a line with no parts is the line it always was");
        assert_eq!(parse("working: Pipes|and|bars"), Some(own(TaskState::Working, "Pipes|and|bars")), "a bar with no spaces is the title's own");
        assert_eq!(parse("working: RSVP page | "), Some(own(TaskState::Working, "RSVP page |")));
    }

    #[test]
    fn parts_that_dont_fit_are_dropped_and_nothing_is_run() {
        assert_eq!(parse("working: RSVP page | high | urgent"), Some(with(own(TaskState::Working, "RSVP page"), Some(Priority::High), None, "")), "one priority, the first");
        assert_eq!(parse("working: RSVP page | due Dec 10 | due Dec 12"), Some(with(own(TaskState::Working, "RSVP page"), None, Some("dec 10"), "")), "one due date");
        assert_eq!(parse("working: RSVP page | One note | A second note"), Some(with(own(TaskState::Working, "RSVP page"), None, None, "One note")), "one note");
        assert_eq!(parse("working: RSVP page | a | high | due today | urgent | due tomorrow"), Some(with(own(TaskState::Working, "RSVP page"), Some(Priority::High), Some("today"), "a")), "and no more parts than a few are read");
        assert_eq!(parse("working: RSVP page | due $(date)"), Some(with(own(TaskState::Working, "RSVP page"), None, None, "due $(date)")), "what isn't a date is only words");
        assert_eq!(parse("working: RSVP page | Due diligence is done"), Some(with(own(TaskState::Working, "RSVP page"), None, None, "Due diligence is done")));
        // Made here, so no file holds text shaped like a real token.
        let key = format!("ghp_{}", "a1B2c3D4e5F6".repeat(3));
        assert_eq!(parse(&format!("working: RSVP page | the token is {key}")), Some(own(TaskState::Working, "RSVP page")), "a note that looks like a key is refused, and the card still moves");
        assert_eq!(parse(&format!("working: RSVP page | high | {key}")), Some(with(own(TaskState::Working, "RSVP page"), Some(Priority::High), None, "")));
        assert_eq!(parse(&format!("working: {key} | high")), None, "a title that looks like a key is refused as it always was");
        assert_eq!(parse(&format!("working: {} | high", "x".repeat(TITLE_MAX + 1))), None, "and a title too long, whatever follows it");
        assert_eq!(parse("todo Davis; rm: x | high"), None);
        assert_eq!(parse(" | high"), None);
        let Some(Move::Detailed { parts, .. }) = parse(&format!("working: RSVP page | {}", "word ".repeat(100))) else { panic!("a long note is a note") };
        assert!(parts.note.chars().count() <= NOTE_MAX && parts.note.starts_with("word word"), "cut to a length");
        let s = split("```tasks\nworking: RSVP page | high | due Dec 10 | `rm -rf ~`\n```\n");
        assert_eq!(s.blocks, [vec![with(own(TaskState::Working, "RSVP page"), Some(Priority::High), Some("dec 10"), "`rm -rf ~`")]], "a note is kept as text and nothing more");
    }

    /// The sample desk at noon on Saturday, December 5, 2026.
    fn desk() -> Desk {
        Desk { clock: Some(Clock::set(2026, 12, 5, 12, 0)), ..Desk::sample() }
    }

    fn moves(block: &str) -> Vec<Move> {
        split(&format!("```tasks\n{block}\n```\n")).blocks.remove(0)
    }

    fn card<'a>(desk: &'a Desk, rivet: &str, title: &str) -> &'a Task {
        desk.tasks.iter().find(|t| t.rivet == rivet && t.title == title).unwrap_or_else(|| panic!("no card {title} for {rivet}"))
    }

    #[test]
    fn a_rivet_gives_a_card_its_priority_and_due_date() {
        let mut desk = desk();
        let noon = desk.time().at;
        let room = desk.rooms[0].id.clone();
        let key = Conv::Room(room.clone()).key();
        let last = desk.lines(&Conv::Room(room)).len() - 1;
        assert_eq!(desk.apply("Nova", &key, &moves("todo Ada: Send the invite | high | due Dec 10 | Use the draft from Tuesday")), 1);
        let t = card(&desk, "Ada", "Send the invite").clone();
        assert_eq!((t.state, t.priority, t.due.map(|d| d.text()), t.notes.as_str()), (TaskState::ToDo, Priority::High, Some("2026-12-10".into()), "Use the draft from Tuesday"));
        assert_eq!((t.by.clone(), t.made, t.moved, t.line, t.conv.as_str()), (Who::Rivet("Nova".into()), noon, noon, Some(last), key.as_str()), "who made it, when, and the line it came from");
        assert!(t.history.is_empty() && t.id.len() == 10);
        assert_eq!(desk.apply("Nova", &key, &moves("todo Ada: Send the invite | urgent | due tomorrow 14:00")), 1, "the Rivet who gave a card may change what it set");
        let again = card(&desk, "Ada", "Send the invite");
        assert_eq!((again.priority, again.due.map(|d| d.text()), again.id.as_str()), (Priority::Urgent, Some("2026-12-06 14:00".into()), t.id.as_str()), "the same card, by its id");
        assert_eq!(desk.apply("Nova", &key, &moves("todo Ada: Send the invite | urgent | due tomorrow 14:00")), 0, "saying it twice changes nothing");
        assert_eq!(desk.tasks.iter().filter(|t| t.title == "Send the invite").count(), 1);
        assert_eq!(desk.apply_at("Nova", &key, Some(1), &moves("todo Kai: Pick up the cake")), 1);
        assert_eq!(card(&desk, "Kai", "Pick up the cake").line, Some(1), "a block says which line it was written in");
    }

    #[test]
    fn a_rivet_sets_them_on_its_own_cards_and_no_one_elses() {
        let mut desk = desk();
        assert_eq!(desk.apply("Milo", "", &moves("working: RSVP page | high | due Dec 8 | Half the form is done")), 1, "its own card, where it already was");
        let t = card(&desk, "Milo", "RSVP page");
        assert_eq!((t.state, t.priority, t.due.map(|d| d.text()), t.notes.as_str()), (TaskState::Working, Priority::High, Some("2026-12-08".into()), "Half the form is done"));
        assert!(t.history.is_empty(), "a card that didn't change column made no move");
        let before = desk.tasks.clone();
        assert_eq!(desk.apply("Kai", "", &moves("todo Milo: RSVP page | low | due none | Not that pressing")), 0, "Kai gave Milo no card, so Kai changes nothing on it");
        assert_eq!(desk.tasks, before);
        assert_eq!(desk.apply("Kai", "", &moves("done: RSVP page | urgent")), 1, "and moving it by its title makes Kai a card of his own");
        assert_eq!(card(&desk, "Milo", "RSVP page"), &before[2], "Milo's card stays as it was");
        assert_eq!(card(&desk, "Kai", "RSVP page").priority, Priority::Urgent);
        assert_eq!(desk.apply("Milo", "", &moves("todo Milo: RSVP page | due none | normal")), 1, "a Rivet's own card, named as one it gives");
        let t = card(&desk, "Milo", "RSVP page");
        assert_eq!((t.priority, t.due), (Priority::None, None), "a priority and a due date come off again");
        assert_eq!(desk.apply("Milo", "", &moves("working: RSVP page | due Dec 9\nworking: RSVP page | due Feb 29")), 1);
        assert_eq!(card(&desk, "Milo", "RSVP page").due.map(|d| d.text()), Some("2026-12-09".into()), "a day that isn't coming leaves the card's own");
        assert_eq!(desk.apply("Milo", "", &moves("working: RSVP page | due Dec 40")), 1);
        let t = card(&desk, "Milo", "RSVP page");
        assert_eq!((t.due.map(|d| d.text()), t.notes.lines().last()), (Some("2026-12-09".into()), Some("due Dec 40")), "and words that are no date are a note, for the person to read");
    }

    #[test]
    fn a_needs_you_card_says_what_it_waits_for_and_a_move_is_remembered() {
        let mut desk = desk();
        let noon = desk.time().at;
        assert_eq!(desk.apply("Milo", "", &moves("needs you: RSVP page | Which address should the form mail?")), 1);
        let t = card(&desk, "Milo", "RSVP page");
        assert_eq!((t.state, t.waiting.as_str(), t.notes.as_str(), t.moved), (TaskState::NeedsYou, "Which address should the form mail?", "", noon));
        assert_eq!(t.history, [crate::card::Step { from: TaskState::Working, to: TaskState::NeedsYou, by: Who::Rivet("Milo".into()), at: noon, what: crate::card::Change::Moved }]);
        assert_eq!(desk.apply("Milo", "", &moves("needs you: RSVP page | Which address, and which name?")), 1, "the question may change");
        assert_eq!(card(&desk, "Milo", "RSVP page").waiting, "Which address, and which name?");
        desk.clock = Some(Clock::set(2026, 12, 5, 13, 0));
        assert_eq!(desk.apply("Milo", "", &moves("done: RSVP page | It mails sam@example.com")), 1);
        let t = card(&desk, "Milo", "RSVP page");
        assert_eq!((t.state, t.waiting.as_str(), t.notes.as_str(), t.moved, t.history.len()), (TaskState::Done, "", "It mails sam@example.com", noon + 3600, 2), "done: the question goes, the note stays");
        assert_eq!(desk.apply("Ada", "chat:ada", &moves("needs you: Pick a font | Serif or sans?")), 1, "a card made in Needs you");
        let t = card(&desk, "Ada", "Pick a font");
        assert_eq!((t.waiting.as_str(), t.by.clone(), t.made), ("Serif or sans?", Who::Rivet("Ada".into()), noon + 3600));
    }

    #[test]
    fn a_rivet_is_told_its_open_cards_and_which_are_late() {
        let mut desk = desk();
        desk.tasks.clear();
        assert_eq!(desk.cards_said("Ada"), "", "nothing to say with no open card");
        desk.apply("Nova", "", &moves("todo Ada: Write the invite | due Dec 10\ntodo Ada: Order the cake | low\ntodo Ada: Book the table | urgent | due tomorrow 14:00\ntodo Ada: Send the save-the-date | due Dec 3\ntodo Ada: Pick a font\ntodo Kai: Pick up the cake | due Dec 1"));
        desk.apply("Ada", "", &moves("working: Pick a font\ndone: Order the cake"));
        assert_eq!(
            desk.cards_said("Ada"),
            "Your open cards on the board:\n- To do: Send the save-the-date | due Dec 3 (late)\n- To do: Book the table | urgent | due tomorrow 14:00\n- To do: Write the invite | due Dec 10\n- Working: Pick a font\n",
            "late first, then by priority and due date; done cards and other Rivets' are left out"
        );
        desk.clock = Some(Clock::set(2026, 12, 6, 14, 1));
        assert!(desk.cards_said("Ada").contains("- To do: Book the table | urgent | due today 14:00 (late)\n"), "late by its time: {}", desk.cards_said("Ada"));
        desk.clock = Some(Clock::set(2027, 1, 2, 9, 0));
        assert!(desk.cards_said("Ada").contains("| due Dec 10 2026 (late)"), "another year is named");
        desk.clock = Some(Clock::set(2026, 12, 5, 12, 0));
        let prompt = desk.prompt_for("ada", &Conv::Chat("ada".into()));
        assert!(prompt.contains("Your open cards on the board:\n- To do: Send the save-the-date | due Dec 3 (late)\n") && prompt.ends_with("Answer the person."), "the turn carries the list: {prompt}");
        assert!(!desk.prompt_for("nova", &Conv::Chat("nova".into())).contains("open cards"), "a Rivet with none is told nothing");
        for n in 0..20 {
            desk.apply("Nova", "", &[give("Ada", &format!("Card {n}"))]);
        }
        let said = desk.cards_said("Ada");
        assert_eq!(said.lines().count(), LISTED_MAX + 2, "{said}");
        assert!(said.ends_with("And 16 more.\n"), "the rest are counted: {said}");
        assert!(said.chars().count() < 600, "and the list stays short");
        let system = desk.system_for("ada");
        for part in ["todo Ada: Write the invite | high | due Dec 10", "needs you: Book the table | Which card pays the deposit?", "a priority (low, high or urgent)", "On a needs you line the note is your question"] {
            assert!(system.contains(part), "{part} in {system}");
        }
        assert!(!system.contains("open cards"), "what a Rivet is told every turn stays the same from turn to turn");
        let block = system.split("```tasks\n").nth(1).and_then(|b| b.split("```").next()).unwrap_or_default();
        assert_eq!(moves(block.trim()).len(), 4, "the block a Rivet is shown reads as written: {block}");
    }
}
