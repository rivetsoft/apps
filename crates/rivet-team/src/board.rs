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

use crate::desk::{Desk, NewRivet, Task, TaskState};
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
const TITLE_MAX: usize = 80;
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

/// One line, or None when it doesn't fit the grammar exactly.
fn parse(line: &str) -> Option<Move> {
    let (head, title) = line.split_once(':')?;
    let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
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
    pub fn apply(&mut self, speaker: &str, conv: &str, moves: &[Move]) -> usize {
        let mut changed = 0;
        for m in moves {
            match m {
                Move::Give { rivet, title } => {
                    let Some(name) = self.visible().find(|r| r.name.eq_ignore_ascii_case(rivet)).map(|r| r.name.clone()) else { continue };
                    if self.tasks.iter().any(|t| t.rivet == name && t.title.eq_ignore_ascii_case(title) && t.state != TaskState::Done) {
                        continue;
                    }
                    self.tasks.push(Task { title: title.clone(), rivet: name, state: TaskState::ToDo, conv: conv.to_string() });
                    changed += 1;
                }
                Move::Own { state, title } => {
                    // The card with this title, ignoring case and punctuation, open ones first so a
                    // finished one isn't reopened by a repeat. Failing that, the Rivet's only open
                    // card, which keeps its title: a Rivet rewords the title it was given.
                    let key = loose(title);
                    let named = self.tasks.iter().enumerate().filter(|(_, t)| t.rivet == speaker && loose(&t.title) == key).min_by_key(|(_, t)| t.state == TaskState::Done).map(|(i, _)| i);
                    let open: Vec<usize> = self.tasks.iter().enumerate().filter(|(_, t)| t.rivet == speaker && t.state != TaskState::Done).map(|(i, _)| i).collect();
                    let found = named.or(if open.len() == 1 { Some(open[0]) } else { None }).map(|i| &mut self.tasks[i]);
                    match found {
                        Some(t) if t.state == *state => {}
                        Some(t) => {
                            t.state = *state;
                            changed += 1;
                        }
                        None => {
                            self.tasks.push(Task { title: title.clone(), rivet: speaker.to_string(), state: *state, conv: conv.to_string() });
                            changed += 1;
                        }
                    }
                }
            }
        }
        changed
    }
}

/// A title for matching: lowercase letters and digits, one space between words.
fn loose(title: &str) -> String {
    title.chars().map(|c| if c.is_alphanumeric() { c.to_lowercase().next().unwrap_or(c) } else { ' ' }).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
