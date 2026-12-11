//! The person's hand on the board while the Rivets run on Burrow Bubble: New Card, a change, a
//! move, a card given to another Rivet and a card deleted go to the server's API, each on a
//! thread of its own. A change shows at once in the window's copy and is put back, with a
//! sentence, when the server refuses it or can't be reached; a new card shows when the server
//! has made it, since the server tells its Rivet. The server's `board` events keep the copy
//! true to what every device does.
//!
//! The server says in its overview what this device may do to cards. One from before the
//! board's API says nothing, and the board then draws no control that would change a card.

use crate::board_view::NewCard;
use crate::gui::App;
use crate::remote::Done;
use burrow_bubble_client::Server;
use rivet_team::cards::CardEdit;
use rivet_team::desk::{Desk, Task};
use serde_json::{Value, json};

const CARDS: &str = "/api/v1/riveting/board/cards";

/// What the person may do to cards in this window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct May {
    pub add: bool,
    /// A card's title, notes, priority, due day, Rivet and column.
    pub change: bool,
    pub delete: bool,
}

impl May {
    pub const ALL: May = May { add: true, change: true, delete: true };

    /// What the server's overview says this device may do. A server from before the board's
    /// API says nothing, which is no to each.
    pub fn of(overview: &Value) -> May {
        let may = |what: &str| overview["board"][what].as_bool().unwrap_or(false);
        May { add: may("add"), change: may("change"), delete: may("delete") }
    }
}

/// What a request about a card brought back.
pub(crate) enum CardDone {
    /// New Card: the card the server made, or what was typed with why it wasn't made.
    Added(Box<NewCard>, Result<Box<Task>, String>),
    /// A change: the card as the server has it now, or the card as it was before with why not.
    Changed(Box<Task>, Result<Box<Task>, String>),
    /// A card deleted, or the card and its place on the board with why it wasn't.
    Deleted(Box<Task>, usize, Result<(), String>),
    /// The board read again after a change that didn't go.
    Read(Result<Vec<Task>, String>),
}

fn card_of(v: &Value) -> Result<Task, String> {
    Task::from_json(&v["card"]).ok_or_else(|| "The server's answer had no card in it.".to_string())
}

/// What New Card sends.
fn new_body(e: &CardEdit) -> Value {
    json!({ "title": e.title, "rivet": e.rivet, "priority": e.priority.name(), "due": e.due.map(|d| d.text()), "notes": e.notes })
}

/// What changed on a card, as the server's API takes it: only the fields that differ. Null
/// when nothing did.
pub(crate) fn changed(before: &Task, now: &Task) -> Value {
    let mut body = serde_json::Map::new();
    if before.title != now.title {
        body.insert("title".into(), json!(now.title));
    }
    if before.notes != now.notes {
        body.insert("notes".into(), json!(now.notes));
    }
    if before.priority != now.priority {
        body.insert("priority".into(), json!(now.priority.name()));
    }
    if before.due != now.due {
        body.insert("due".into(), json!(now.due.map(|d| d.text())));
    }
    if before.rivet != now.rivet {
        body.insert("rivet".into(), json!(now.rivet));
    }
    if before.state != now.state {
        body.insert("state".into(), json!(now.state.name()));
    }
    if body.is_empty() { Value::Null } else { Value::Object(body) }
}

pub(crate) fn add(server: &Server, new: &CardEdit) -> Result<Task, String> {
    card_of(&server.call("POST", CARDS, Some(new_body(new)))?)
}

pub(crate) fn change(server: &Server, id: &str, body: Value) -> Result<Task, String> {
    card_of(&server.call("PATCH", &format!("{CARDS}/{id}"), Some(body))?)
}

pub(crate) fn delete(server: &Server, id: &str) -> Result<(), String> {
    server.call("DELETE", &format!("{CARDS}/{id}"), None).map(drop)
}

/// The server's cards, in its order.
pub(crate) fn read(server: &Server) -> Result<Vec<Task>, String> {
    let board = server.call("GET", "/api/v1/riveting/board", None)?;
    Ok(board["tasks"].as_array().into_iter().flatten().filter_map(Task::from_json).collect())
}

/// Puts a card from the server in the window's copy: in its own place when the copy has it,
/// else at the end.
fn keep(desk: &mut Desk, card: Task) {
    match desk.tasks.iter_mut().find(|t| t.id == card.id) {
        Some(t) => *t = card,
        None => desk.tasks.push(card),
    }
}

/// A `board` event from the server: the cards that are new or changed, and the ones gone.
/// Returns whether the copy changed.
pub(crate) fn heard(desk: &mut Desk, e: &Value) -> bool {
    let before = desk.tasks.len();
    let gone: Vec<&str> = e["gone"].as_array().into_iter().flatten().filter_map(|g| g["id"].as_str()).collect();
    desk.tasks.retain(|t| !gone.contains(&t.id.as_str()));
    let mut changed = desk.tasks.len() != before;
    for card in e["cards"].as_array().into_iter().flatten().filter_map(Task::from_json).filter(|c| !c.id.is_empty()) {
        if desk.card(&card.id) != Some(&card) {
            keep(desk, card);
            changed = true;
        }
    }
    changed
}

impl App {
    /// What the person may do to cards here: anything on their own desk, and on Burrow Bubble
    /// what the server said this computer may.
    pub(crate) fn board_may(&self) -> May {
        if self.settings.on_cloud { self.cloud.cards } else { May::ALL }
    }

    /// Whether a change to a card can be made now. On Burrow Bubble that takes the server; when
    /// it can't be reached this says so and the card is left alone.
    pub(crate) fn cards_reachable(&mut self) -> bool {
        if self.checking {
            return false;
        }
        if self.settings.on_cloud && self.cloud.online != Some(true) {
            self.note = Some("Burrow Bubble can't be reached, so the board can't be changed until it's back.".into());
            return false;
        }
        true
    }

    /// Keeps a change the window made to a card, which was `before` until then: saved on the
    /// person's own desk, sent to the server on Burrow Bubble.
    pub(crate) fn card_changed(&mut self, before: Task) {
        self.save();
        if !self.settings.on_cloud {
            return;
        }
        let Some(now) = self.settings.desk.card(&before.id) else { return };
        let body = changed(&before, now);
        let Some(server) = self.cloud.server.clone().filter(|_| !body.is_null()) else { return };
        self.cloud.run(&self.ctx, move || {
            let result = change(&server, &before.id, body).map(Box::new);
            Done::Card(CardDone::Changed(Box::new(before), result))
        });
    }

    /// New Card on Burrow Bubble: the server makes the card and tells its Rivet.
    pub(crate) fn cloud_add_card(&mut self, new: NewCard) {
        let Some(server) = self.cloud.server.clone() else { return };
        self.cloud.run(&self.ctx, move || {
            let result = add(&server, &new.edit).map(Box::new);
            Done::Card(CardDone::Added(Box::new(new), result))
        });
    }

    /// Delete Card on Burrow Bubble: off the window's copy at once, then off the server.
    pub(crate) fn cloud_delete_card(&mut self, id: &str) {
        let Some(server) = self.cloud.server.clone() else { return };
        let Some(at) = self.settings.desk.tasks.iter().position(|t| t.id == id) else { return };
        let card = self.settings.desk.tasks.remove(at);
        self.save();
        self.cloud.run(&self.ctx, move || {
            let result = delete(&server, &card.id);
            Done::Card(CardDone::Deleted(Box::new(card), at, result))
        });
    }

    /// Reads the server's board again, after a change that didn't go: what the window shows is
    /// then the server's, whatever else was under way.
    fn read_cards(&mut self) {
        let Some(server) = self.cloud.server.clone().filter(|_| self.cloud.online == Some(true)) else { return };
        self.cloud.run(&self.ctx, move || Done::Card(CardDone::Read(read(&server))));
    }

    pub(crate) fn card_done(&mut self, done: CardDone) {
        if !self.settings.on_cloud {
            return;
        }
        match done {
            CardDone::Added(_, Ok(card)) => {
                let id = card.id.clone();
                keep(&mut self.settings.desk, *card);
                self.open_card(&id);
            }
            // What was typed comes back in New Card, with why the card wasn't made.
            CardDone::Added(mut new, Err(why)) => {
                new.error = why;
                if self.board.new.is_none() {
                    self.board.new = Some(*new);
                }
            }
            CardDone::Changed(_, Ok(card)) => keep(&mut self.settings.desk, *card),
            CardDone::Changed(before, Err(why)) => {
                if self.settings.desk.card(&before.id).is_some() {
                    keep(&mut self.settings.desk, *before);
                }
                self.note = Some(format!("{why} The card is as it was."));
                self.read_cards();
            }
            CardDone::Deleted(_, _, Ok(())) => {}
            CardDone::Deleted(card, at, Err(why)) => {
                if self.settings.desk.card(&card.id).is_none() {
                    let at = at.min(self.settings.desk.tasks.len());
                    self.settings.desk.tasks.insert(at, *card);
                }
                self.note = Some(format!("{why} The card is back on the board."));
                self.read_cards();
            }
            CardDone::Read(Ok(cards)) => self.settings.desk.tasks = cards,
            CardDone::Read(Err(_)) => {}
        }
        self.save();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_team::card::{Clock, Due, Priority};
    use rivet_team::desk::TaskState;

    fn desk() -> Desk {
        Desk { tasks: Vec::new(), clock: Some(Clock::set(2026, 12, 5, 12, 0)), ..Desk::sample() }
    }

    #[test]
    fn a_server_says_what_this_device_may_do_and_an_older_one_says_nothing() {
        assert_eq!(May::of(&json!({ "board": { "add": true, "change": true, "delete": false } })), May { add: true, change: true, delete: false });
        assert_eq!(May::of(&json!({ "board": { "add": true, "change": true, "delete": true } })), May::ALL);
        assert_eq!(May::of(&json!({ "rivets": [] })), May::default(), "a server from before the board's API: no control is drawn");
        assert_eq!(May::of(&json!({ "board": "yes" })), May::default());
    }

    #[test]
    fn only_what_changed_on_a_card_is_sent() {
        let mut desk = desk();
        let id = desk.put_card(&CardEdit { title: "Order the cake".into(), rivet: "Kai".into(), priority: Priority::High, due: Due::parse("2026-12-10"), notes: "No nuts.".into() }).unwrap();
        let before = desk.card(&id).unwrap().clone();
        assert_eq!(changed(&before, &before), Value::Null);
        assert!(desk.move_card(&id, TaskState::Working));
        assert_eq!(changed(&before, desk.card(&id).unwrap()), json!({ "state": "working" }));
        let mut edit = CardEdit::of(&before);
        (edit.title, edit.priority, edit.due, edit.notes) = ("Order the chocolate cake".into(), Priority::None, None, "No nuts.\nPick up Friday.".into());
        desk.edit_card(&id, &edit).unwrap();
        desk.give_to(&id, "Ada").unwrap();
        assert_eq!(changed(&before, desk.card(&id).unwrap()), json!({ "title": "Order the chocolate cake", "notes": "No nuts.\nPick up Friday.", "priority": "", "due": null, "rivet": "Ada", "state": "working" }));
        assert_eq!(new_body(&CardEdit::of(&before)), json!({ "title": "Order the cake", "rivet": "Kai", "priority": "high", "due": "2026-12-10", "notes": "No nuts." }));
    }

    #[test]
    fn a_board_event_adds_changes_and_takes_off_cards_in_the_windows_copy() {
        let mut desk = desk();
        let first = desk.put_card(&CardEdit { title: "Order the cake".into(), rivet: "Kai".into(), ..CardEdit::default() }).unwrap();
        let second = desk.put_card(&CardEdit { title: "Book the table".into(), rivet: "Ada".into(), ..CardEdit::default() }).unwrap();
        let mut theirs = desk.card(&first).unwrap().clone();
        theirs.move_to(TaskState::NeedsYou, rivet_team::card::Who::Rivet("Kai".into()), 50);
        theirs.waiting = "Chocolate or lemon?".into();
        let new = Task { id: "0123456789".into(), title: "Send the invites".into(), rivet: "Ada".into(), state: TaskState::ToDo, conv: "chat:ada".into(), ..Task::default() };
        let event = json!({ "type": "board", "cards": [theirs.json(), new.json(), { "title": "No id, so not kept", "state": "todo" }], "gone": [{ "id": second, "conv": "chat:ada" }, { "id": "never-here" }] });
        assert!(heard(&mut desk, &event));
        assert_eq!(desk.tasks.iter().map(|t| (t.title.as_str(), t.state)).collect::<Vec<_>>(), [("Order the cake", TaskState::NeedsYou), ("Send the invites", TaskState::ToDo)]);
        assert_eq!(desk.card(&first).map(|t| (t.waiting.as_str(), t.history.len())), Some(("Chocolate or lemon?", 1)));
        assert!(!heard(&mut desk, &event), "heard again, nothing changes");
        assert!(!heard(&mut desk, &json!({ "type": "board" })), "an event with nothing in it changes nothing");
    }

    /// Run by hand against a scratch server, as the test in `remote` is, with BURROW_BUBBLE_E2E_URL
    /// and BURROW_BUBBLE_E2E_TOKEN (a paired computer's token) for an instance with at least two
    /// Rivets. Adds a card, changes it, moves it, gives it away and deletes it with the
    /// window's own requests, reading the board back after each and following the events.
    #[test]
    #[ignore]
    fn cards_are_added_changed_moved_given_and_deleted_on_a_live_server() {
        use burrow_bubble_client::Heard;
        let server = Server::with_token(&std::env::var("BURROW_BUBBLE_E2E_URL").unwrap(), &std::env::var("BURROW_BUBBLE_E2E_TOKEN").unwrap()).unwrap();
        let overview = server.call("GET", "/api/v1/riveting", None).unwrap();
        assert_eq!(May::of(&overview), May::ALL, "a paired computer may do all of it: {}", overview["board"]);
        let names: Vec<String> = overview["rivets"].as_array().unwrap().iter().filter(|r| r["archived"] != true).filter_map(|r| r["name"].as_str().map(str::to_string)).collect();
        assert!(names.len() >= 2, "the instance needs two Rivets: {names:?}");
        let follow = server.follow(overview["event"].as_u64().unwrap(), None);
        // The window's copy, kept true by the events alone.
        let mut copy = Desk::empty();
        copy.tasks = read(&server).unwrap();
        let had = copy.tasks.len();
        let hear = |copy: &mut Desk, done: &dyn Fn(&Desk) -> bool| {
            let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
            while !done(copy) && std::time::Instant::now() < until {
                if let Ok(Heard::Event(e)) = follow.rx.recv_timeout(std::time::Duration::from_secs(1))
                    && e["type"] == "board"
                {
                    heard(copy, &e);
                }
            }
            assert!(done(copy), "the events didn't bring it: {:?}", copy.tasks);
        };

        let new = CardEdit { title: "Order the cake".into(), rivet: names[0].clone(), priority: Priority::High, due: Due::parse("2026-12-10 14:00"), notes: "No nuts.".into() };
        let made = add(&server, &new).unwrap();
        assert_eq!((made.title.as_str(), made.rivet.as_str(), made.state, made.priority, made.due, made.notes.as_str(), made.by.clone()), ("Order the cake", names[0].as_str(), TaskState::ToDo, Priority::High, new.due, "No nuts.", rivet_team::card::Who::Person));
        let id = made.id.clone();
        hear(&mut copy, &|d| d.card(&id).is_some());
        assert_eq!(read(&server).unwrap().len(), had + 1);

        // Edit, as the panel does: change the window's copy, send what differs.
        let before = copy.card(&id).unwrap().clone();
        let mut edit = CardEdit::of(&before);
        (edit.title, edit.priority, edit.due, edit.notes) = ("Order the chocolate cake".into(), Priority::Urgent, None, "No nuts.\nPick up Friday.".into());
        copy.edit_card(&id, &edit).unwrap();
        let after = change(&server, &id, changed(&before, copy.card(&id).unwrap())).unwrap();
        assert_eq!((after.title.as_str(), after.priority, after.due, after.notes.as_str()), ("Order the chocolate cake", Priority::Urgent, None, "No nuts.\nPick up Friday."));

        // Move, then give.
        let before = after.clone();
        let mut moved = after.clone();
        moved.state = TaskState::Working;
        assert_eq!(change(&server, &id, changed(&before, &moved)).unwrap().state, TaskState::Working);
        let mut given = moved.clone();
        given.rivet = names[1].clone();
        let back = change(&server, &id, changed(&moved, &given)).unwrap();
        assert_eq!((back.rivet.as_str(), back.state), (names[1].as_str(), TaskState::Working));
        hear(&mut copy, &|d| d.card(&id).is_some_and(|t| t.rivet == names[1] && t.state == TaskState::Working && t.title == "Order the chocolate cake"));
        let theirs = read(&server).unwrap();
        assert_eq!(theirs.iter().find(|t| t.id == id), copy.card(&id), "the copy the events kept is the server's card");

        // What the server refuses comes back as its sentence.
        assert_eq!(change(&server, &id, json!({ "state": "later" })), Err("A card's column is todo, working, needs or done.".to_string()));
        assert!(change(&server, "nope", json!({ "state": "done" })).is_err());

        delete(&server, &id).unwrap();
        hear(&mut copy, &|d| d.card(&id).is_none());
        assert_eq!(read(&server).unwrap().len(), had);
        assert!(delete(&server, &id).is_err(), "it is gone");
    }
}
