//! The room at work: who answers a message, the hand-offs between Rivets, and the board they
//! move. The window and `riveting say` both run through this. It has no interface. Each Rivet
//! answers on its own [`Talk`] thread, and this only reads what comes back.
//!
//! A message that names no one goes to the lead, which may answer, hand parts on by @name, or
//! ask the person. A Rivet that names another with @ starts that Rivet, in the same room. Each
//! message from the person allows [`HOPS`] such hand-offs, and then the room pauses, so two
//! Rivets can't keep each other going. Stop ends every turn and drops the ones waiting.

use std::collections::HashMap;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use eframe::egui;
use rivet_engine::{Protocol, ReplyMode, Token, TokenAsk};

use crate::board;
use crate::desk::{Desk, Line, LineState, PERSON, Rivet};
use crate::memory::{Memories, Scope};
use crate::talk::{self, Job, Msg, Talk, Update};

/// Hand-offs from one Rivet to another allowed for each message from the person.
pub const HOPS: u32 = 6;

/// How long quitting waits for the engines to exit before killing what is left.
const QUIT_WAIT: Duration = Duration::from_secs(3);

/// What the window or the terminal needs to act on.
#[derive(Debug, PartialEq, Eq)]
pub enum Notice {
    /// This line is finished: said, failed or a note from the room.
    Ended(usize),
    /// A Rivet's engine needs a token, by Rivet id.
    Token(String, TokenAsk),
    /// A Rivet's engine command isn't installed, by Rivet id.
    Missing(String, Option<Protocol>),
    /// A Rivet, by name, asked to run something and was told no.
    Refused(String, String),
}

/// One Rivet answering: its line, when it started, the reply so far with the task and memory
/// blocks still in it, and how many of each the board and the memory already have.
struct Turn {
    line: usize,
    started: Instant,
    raw: String,
    applied: usize,
    remembered: usize,
    asking: bool,
}

pub struct Team {
    talks: HashMap<String, Talk>,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    wake: Option<egui::Context>,
    turns: HashMap<String, Turn>,
    /// Rivets asked to answer, in order, who haven't started. One still answering waits here
    /// until it is done.
    queue: Vec<String>,
    hops: u32,
    paused: bool,
    pub limit: u32,
    /// Where each Rivet's memory and the room's are kept.
    pub memory: Memories,
    /// Lines a Rivet asked to remember that didn't fit, by Rivet id, told to it on its next turn.
    unkept: HashMap<String, Vec<(Scope, String)>>,
}

/// How a Rivet's turn is run: its engine and reply mode, and its folders. The text and who it
/// is are filled in when the turn starts.
pub type Pick<'a> = &'a dyn Fn(&Rivet) -> Result<Job, String>;

/// The job for a Rivet from the person's settings: its model or the default (or `model`, for
/// every Rivet), and its folders under Riveting's data folder.
pub fn job_for(r: &Rivet, default_model: &str, stream: bool, model: Option<&str>) -> Result<Job, String> {
    let model = model.map(str::to_string).unwrap_or(if r.model.is_empty() { default_model.to_string() } else { r.model.clone() });
    let engine = talk::engine_for(&model)?;
    let mode = if r.replies.streams(stream) { ReplyMode::Stream } else { ReplyMode::Wait };
    let data = rivet_xdg::places::data_home().join("riveting");
    Ok(Job { text: String::new(), system: String::new(), engine, mode, dir: data.join("rivets").join(&r.id), home: data.join("engines").join(&r.id) })
}

impl Team {
    pub fn new(wake: Option<egui::Context>) -> Team {
        let (tx, rx) = channel();
        Team { talks: HashMap::new(), tx, rx, wake, turns: HashMap::new(), queue: Vec::new(), hops: 0, paused: false, limit: HOPS, memory: Memories::person(), unkept: HashMap::new() }
    }

    /// True while a Rivet answers or waits to.
    pub fn busy(&self) -> bool {
        !self.turns.is_empty() || !self.queue.is_empty()
    }

    /// How long the turn writing this line has run, in seconds.
    pub fn elapsed(&self, line: usize) -> Option<u64> {
        self.turns.values().find(|t| t.line == line).map(|t| t.started.elapsed().as_secs())
    }

    /// Screenshot scenes: shows a Rivet answering into this line, `secs` in. Starts nothing.
    pub fn show_answering(&mut self, id: &str, line: usize, secs: u64) {
        let started = Instant::now().checked_sub(Duration::from_secs(secs)).unwrap_or_else(Instant::now);
        self.turns.insert(id.to_string(), Turn { line, started, raw: String::new(), applied: 0, remembered: 0, asking: false });
    }

    /// The person's message: their line, then a turn for each Rivet it names, or the lead.
    /// Starts a new count of hand-offs.
    pub fn send(&mut self, desk: &mut Desk, text: &str, fallback: Option<&str>, pick: Pick) -> Result<(), String> {
        let to = desk.addressed(text, fallback);
        if to.ids.is_empty() && to.unknown.is_empty() {
            return Err("No Rivet to answer. Name one with @, or make one the lead.".into());
        }
        desk.room.lines.push(Line::said(PERSON, text));
        if let Some(sentence) = to.unknown_sentence() {
            // A line from no one: the room saying so. Not saved, and no Rivet is sent it.
            desk.room.lines.push(Line { state: LineState::Failed, ..Line::said("", sentence) });
        }
        self.hops = 0;
        self.paused = false;
        for id in to.ids {
            self.ask(id);
        }
        self.start(desk, pick);
        Ok(())
    }

    fn ask(&mut self, id: String) {
        if !self.queue.contains(&id) {
            self.queue.push(id);
        }
    }

    /// Starts every Rivet in the queue who isn't answering already.
    fn start(&mut self, desk: &mut Desk, pick: Pick) {
        let ready: Vec<String> = self.queue.iter().filter(|id| !self.turns.contains_key(*id)).cloned().collect();
        self.queue.retain(|id| self.turns.contains_key(id));
        for id in ready {
            let Some(r) = desk.visible().find(|r| r.id == id).cloned() else { continue };
            let mut job = match pick(&r) {
                Ok(job) => job,
                Err(why) => {
                    desk.room.lines.push(Line { state: LineState::Failed, ..Line::said(&r.name, why) });
                    continue;
                }
            };
            // Both memories go in front of the room's lines, every turn: the engine may have
            // restarted since, and a person may have changed the files.
            let unkept = self.unkept.remove(&id).unwrap_or_default();
            job.text = format!("{}{}", self.memory.brief(&id, &r.name, &unkept), desk.prompt_for(&id));
            job.system = desk.system_for(&id);
            desk.room.lines.push(Line { state: LineState::Working, ..Line::said(&r.name, "") });
            self.turns.insert(id.clone(), Turn { line: desk.room.lines.len() - 1, started: Instant::now(), raw: String::new(), applied: 0, remembered: 0, asking: false });
            let (tx, wake) = (self.tx.clone(), self.wake.clone());
            self.talks.entry(id.clone()).or_insert_with(|| Talk::spawn(id.clone(), tx, wake)).say(job);
        }
    }

    /// What the Rivets said since the last call. Never waits.
    pub fn poll(&mut self, desk: &mut Desk, pick: Pick) -> Vec<Notice> {
        let msgs: Vec<Msg> = self.rx.try_iter().collect();
        msgs.into_iter().flat_map(|m| self.handle(desk, m, pick)).collect()
    }

    /// Waits up to `timeout` for a Rivet to say something, then takes everything that came.
    /// None when nothing came.
    pub fn wait(&mut self, desk: &mut Desk, pick: Pick, timeout: Duration) -> Option<Vec<Notice>> {
        let first = self.rx.recv_timeout(timeout).ok()?;
        let mut out = self.handle(desk, first, pick);
        out.extend(self.poll(desk, pick));
        Some(out)
    }

    fn handle(&mut self, desk: &mut Desk, Msg { rivet, update }: Msg, pick: Pick) -> Vec<Notice> {
        let Some(turn) = self.turns.get_mut(&rivet) else { return Vec::new() };
        let i = turn.line;
        let Some(speaker) = desk.room.lines.get(i).map(|l| l.speaker.clone()) else { return Vec::new() };
        let mut out = Vec::new();
        match update {
            Update::Text(s) => {
                turn.raw.push_str(&s);
                return Self::show(desk, turn, &rivet, &speaker, &self.memory, &mut self.unkept).into_iter().map(Notice::Ended).collect();
            }
            Update::Reasoning(s) => {
                desk.room.lines[i].reasoning.push_str(&s);
                return out;
            }
            Update::NeedsToken(ask) => {
                turn.asking = true;
                return vec![Notice::Token(rivet, ask)];
            }
            Update::Refused(detail) => return vec![Notice::Refused(speaker, detail)],
            Update::Done { text, reasoning } => {
                if !text.is_empty() {
                    turn.raw = text;
                }
                if !reasoning.is_empty() {
                    desk.room.lines[i].reasoning = reasoning;
                }
                let notes = Self::show(desk, turn, &rivet, &speaker, &self.memory, &mut self.unkept);
                out.extend(notes.into_iter().map(Notice::Ended));
                let said = !desk.room.lines[i].text.is_empty() || turn.applied > 0 || turn.remembered > 0;
                if said {
                    self.end(desk, &rivet, LineState::Said, None);
                    self.hand_on(desk, &rivet, i);
                } else {
                    self.end(desk, &rivet, LineState::Failed, Some("No answer came back. Send the message again.".into()));
                }
            }
            Update::Missing(engine) => {
                self.end(desk, &rivet, LineState::Failed, Some(talk::install_sentence(engine)));
                out.push(Notice::Missing(rivet.clone(), engine));
            }
            Update::Failed(why) => self.end(desk, &rivet, LineState::Failed, Some(why)),
            Update::Stopped => {
                if desk.room.lines[i].text.is_empty() {
                    self.end(desk, &rivet, LineState::Failed, Some("Stopped.".into()));
                } else {
                    self.end(desk, &rivet, LineState::Said, None);
                }
            }
        }
        out.insert(0, Notice::Ended(i));
        let before = desk.room.lines.len();
        self.start(desk, pick);
        // Lines the queue made without starting anyone (a model no engine offers) are finished too.
        out.extend((before..desk.room.lines.len()).filter(|&j| desk.room.lines[j].state != LineState::Working).map(Notice::Ended));
        out
    }

    /// The reply so far in its line, with the task and memory blocks hidden, and any block that
    /// closed since the last piece carried out on the board or in the memory files. A line that
    /// didn't fit a full memory adds a note to the room, and the Rivet is told on its next turn.
    /// Returns the notes' lines.
    fn show(desk: &mut Desk, turn: &mut Turn, id: &str, speaker: &str, memory: &Memories, unkept: &mut HashMap<String, Vec<(Scope, String)>>) -> Vec<usize> {
        let split = board::split(&turn.raw);
        for moves in split.blocks.iter().skip(turn.applied) {
            desk.apply(speaker, moves);
        }
        turn.applied = split.blocks.len();
        let mut notes = Vec::new();
        for block in split.memory.iter().skip(turn.remembered) {
            let lost = memory.apply(id, speaker, block);
            for scope in [Scope::Me, Scope::Room] {
                if lost.iter().any(|(s, _)| *s == scope) {
                    let whose = if scope == Scope::Me { format!("{speaker}'s memory") } else { "The room's memory".into() };
                    desk.room.lines.push(Line { state: LineState::Note, ..Line::said("", format!("{whose} is full, so a new line from {speaker} wasn't kept. {speaker} is asked to trim it on its next turn.")) });
                    notes.push(desk.room.lines.len() - 1);
                }
            }
            if !lost.is_empty() {
                unkept.entry(id.to_string()).or_default().extend(lost);
            }
        }
        turn.remembered = split.memory.len();
        desk.room.lines[turn.line].text = split.text;
        notes
    }

    fn end(&mut self, desk: &mut Desk, rivet: &str, state: LineState, text: Option<String>) {
        let Some(turn) = self.turns.remove(rivet) else { return };
        let Some(line) = desk.room.lines.get_mut(turn.line) else { return };
        line.state = state;
        if let Some(t) = text {
            line.text = t;
        }
        line.secs = turn.started.elapsed().as_secs() as u32;
    }

    /// Queues each Rivet this finished line names. Past the limit, the room pauses once and
    /// says so.
    fn hand_on(&mut self, desk: &mut Desk, rivet: &str, line: usize) {
        for id in desk.mentions(&desk.room.lines[line].text, rivet) {
            if self.hops >= self.limit {
                if !self.paused {
                    self.paused = true;
                    let n = self.hops;
                    desk.room.lines.push(Line { state: LineState::Note, ..Line::said("", format!("Paused: the Rivets went back and forth {n} times. Write to the room to carry on.")) });
                }
                continue;
            }
            self.hops += 1;
            self.ask(id);
        }
    }

    /// Ends every turn, including one waiting for a token, and drops the Rivets waiting to start.
    pub fn stop(&mut self, desk: &mut Desk) {
        self.queue.clear();
        let asking: Vec<String> = self.turns.iter().filter(|(_, t)| t.asking).map(|(id, _)| id.clone()).collect();
        for id in asking {
            if let Some(t) = self.talks.get(&id) {
                t.forget();
            }
            self.end(desk, &id, LineState::Failed, Some("Stopped.".into()));
        }
        for id in self.turns.keys() {
            if let Some(t) = self.talks.get(id) {
                t.stop();
            }
        }
    }

    /// The token typed into the form, for the turn that asked.
    pub fn give(&mut self, rivet: &str, token: Token) {
        if let (Some(t), Some(turn)) = (self.talks.get(rivet), self.turns.get_mut(rivet)) {
            turn.asking = false;
            t.give(token);
        }
    }

    /// The form closed with no token: that turn ends, and the Rivets waiting go on.
    pub fn forget(&mut self, desk: &mut Desk, rivet: &str, pick: Pick) {
        if let Some(t) = self.talks.get(rivet) {
            t.forget();
        }
        let name = desk.rivets.iter().find(|r| r.id == rivet).map(|r| r.name.clone()).unwrap_or_default();
        self.end(desk, rivet, LineState::Failed, Some(format!("No token, so {name} didn't answer.")));
        self.start(desk, pick);
    }
}

impl Drop for Team {
    /// Quitting stops every engine, including one in the middle of an answer, and waits a
    /// moment for each to exit, so none outlives the window or `riveting say`.
    fn drop(&mut self) {
        let talks: Vec<Talk> = self.talks.drain().map(|(_, t)| t).collect();
        for t in &talks {
            t.stop();
        }
        let deadline = Instant::now() + QUIT_WAIT;
        for t in talks {
            t.close(deadline);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use rivet_engine::{Engine, Protocol, ReplyMode};

    use super::*;
    use crate::desk::TaskState;
    use crate::memory::{Memory, Whose};
    use crate::talk::tests::Fake;

    /// The sample room, every Rivet answering through a fake claude that always says
    /// `replies[name]` (or Hello).
    struct Room {
        desk: Desk,
        team: Team,
        fakes: HashMap<String, Fake>,
    }

    fn job(fakes: &HashMap<String, Fake>, r: &Rivet) -> Result<Job, String> {
        let fake = &fakes[&r.id];
        Ok(Job { text: String::new(), system: String::new(), engine: Some(Engine::new(Protocol::Claude).program(&fake.program).sign_in_from(fake.dir.join("person"))), mode: ReplyMode::Stream, dir: fake.dir.join("work"), home: fake.dir.join("home") })
    }

    impl Room {
        fn new(replies: &[(&str, &str)], scenario: &str) -> Room {
            let desk = Desk::sample();
            let mut fakes = HashMap::new();
            for r in desk.visible() {
                let reply = replies.iter().find(|(n, _)| *n == r.name).map(|(_, t)| *t);
                fakes.insert(r.id.clone(), Fake::with_reply("claude", scenario, reply));
            }
            let mut team = Team::new(None);
            team.memory = crate::memory::tests::scratch("team");
            Room { desk, team, fakes }
        }

        fn send(&mut self, text: &str) {
            let fakes = &self.fakes;
            self.team.send(&mut self.desk, text, None, &|r: &Rivet| job(fakes, r)).unwrap();
        }

        /// Runs the room until no Rivet is answering or waiting.
        fn settle(&mut self) -> Vec<Notice> {
            let mut seen = Vec::new();
            let fakes = &self.fakes;
            while self.team.busy() {
                seen.extend(self.team.wait(&mut self.desk, &|r: &Rivet| job(fakes, r), Duration::from_secs(10)).expect("the Rivets answer"));
            }
            seen
        }

        fn after(&self, from: usize) -> Vec<(String, String)> {
            self.desk.room.lines[from..].iter().map(|l| (l.speaker.clone(), l.text.clone())).collect()
        }
    }

    #[test]
    fn a_message_with_no_name_goes_to_the_lead_who_hands_parts_on() {
        let split = "I'll find the places. @Ada, write the invite.\n```tasks\ntodo Ada: Write the invite\nworking: Shortlist three places\n```";
        let ada = "```tasks\nworking: Write the invite\n```\nInvite's ready.\n```tasks\ndone: Write the invite\n```";
        let mut room = Room::new(&[("Nova", split), ("Ada", ada)], "talk");
        room.desk.tasks.clear();
        let from = room.desk.room.lines.len();
        room.send("Sam turns 30. Plan dinner.");
        room.settle();
        assert_eq!(room.after(from), [(PERSON.into(), "Sam turns 30. Plan dinner.".into()), ("Nova".into(), "I'll find the places. @Ada, write the invite.".into()), ("Ada".into(), "Invite's ready.".into())], "the lead answers, then the Rivet it named, and the room hides the blocks");
        let cards: Vec<(&str, &str, TaskState)> = room.desk.tasks.iter().map(|t| (t.title.as_str(), t.rivet.as_str(), t.state)).collect();
        assert_eq!(cards, [("Write the invite", "Ada", TaskState::Done), ("Shortlist three places", "Nova", TaskState::Working)]);
        let log = room.fakes["ada"].log();
        assert!(log.contains("Nova: I'll find the places. @Ada, write the invite."), "Ada is sent the lead's line: {log}");
        let prompts: Vec<&str> = log.lines().filter(|l| l.starts_with("prompt=")).collect();
        assert!(!prompts.is_empty() && prompts.iter().all(|p| !p.contains("todo Ada") && !p.contains("Shortlist")), "and not the hidden block: {prompts:?}");
        assert!(room.fakes["milo"].log().is_empty(), "a Rivet no one named doesn't start");
    }

    #[test]
    fn a_rivet_that_rewords_its_card_moves_the_one_it_was_given() {
        let split = "@Ada, the invite.\n```tasks\ntodo Ada: Write one-line invite for Sam's dinner\n```";
        let ada = "Sent it round.\n```tasks\ndone: Write the one-line invite\n```";
        let mut room = Room::new(&[("Nova", split), ("Ada", ada)], "talk");
        room.desk.tasks.clear();
        room.send("Get Sam's invite out.");
        room.settle();
        let cards: Vec<(&str, &str, TaskState)> = room.desk.tasks.iter().map(|t| (t.title.as_str(), t.rivet.as_str(), t.state)).collect();
        assert_eq!(cards, [("Write one-line invite for Sam's dinner", "Ada", TaskState::Done)]);
    }

    #[test]
    fn a_rivet_named_with_at_answers_and_can_hand_on() {
        let mut room = Room::new(&[("Milo", "Page is up. @Kai, can you send it round?"), ("Kai", "Sent.")], "talk");
        let from = room.desk.room.lines.len();
        room.send("@Milo make the page");
        let notices = room.settle();
        assert_eq!(room.after(from + 1), [("Milo".into(), "Page is up. @Kai, can you send it round?".into()), ("Kai".into(), "Sent.".into())]);
        assert!(room.fakes["nova"].log().is_empty(), "the lead stays out of it when someone is named");
        assert!(notices.contains(&Notice::Ended(from + 1)) && notices.contains(&Notice::Ended(from + 2)));
    }

    #[test]
    fn two_rivets_naming_each_other_pause_at_the_limit() {
        let mut room = Room::new(&[("Ada", "Over to you, @Milo."), ("Milo", "No, you, @Ada.")], "talk");
        let from = room.desk.room.lines.len();
        room.send("@Ada start");
        room.settle();
        let lines = room.after(from + 1);
        let replies = lines.iter().filter(|(s, _)| s == "Ada" || s == "Milo").count();
        assert_eq!(replies as u32, 1 + HOPS, "the first answer, then six hand-offs");
        assert_eq!(lines.last().unwrap(), &(String::new(), format!("Paused: the Rivets went back and forth {HOPS} times. Write to the room to carry on.")));
        assert_eq!(room.desk.room.lines.last().unwrap().state, LineState::Note);
        assert!(!room.team.busy());
        room.send("@Ada once more");
        room.settle();
        assert_eq!(room.desk.room.lines.iter().filter(|l| l.state == LineState::Note).count(), 2, "a new message starts a new count");
    }

    #[test]
    fn a_rivet_naming_itself_the_person_or_everyone_starts_no_one() {
        let mut room = Room::new(&[("Ada", "Done, @Ada. Over to @Rivet and @everyone.")], "talk");
        room.send("@Ada go");
        room.settle();
        for r in ["nova", "milo", "kai"] {
            assert!(room.fakes[r].log().is_empty(), "{r} stays quiet");
        }
    }

    #[test]
    fn stop_ends_every_turn_and_drops_the_queue() {
        let mut room = Room::new(&[], "hold");
        room.send("@Ada @Milo go");
        assert!(room.team.busy());
        let start = std::time::Instant::now();
        while !(room.fakes["ada"].log().contains("got-line") && room.fakes["milo"].log().contains("got-line")) {
            assert!(start.elapsed() < Duration::from_secs(10), "both engines got the message");
            std::thread::sleep(Duration::from_millis(20));
        }
        room.team.queue.push("kai".into());
        room.team.stop(&mut room.desk);
        room.settle();
        let stopped = room.desk.room.lines.iter().filter(|l| l.text == "Stopped." && l.state == LineState::Failed).count();
        assert_eq!(stopped, 2);
        assert!(room.fakes["kai"].log().is_empty(), "a Rivet waiting to start never starts");
    }

    #[test]
    fn a_rivet_still_answering_waits_its_turn() {
        let mut room = Room::new(&[("Nova", "@Ada, and the menu too."), ("Ada", "On it.")], "talk");
        room.send("@Ada @Nova go");
        room.settle();
        let ada = room.desk.room.lines.iter().filter(|l| l.speaker == "Ada").count();
        assert_eq!(ada, 2 + 1, "the sample line, the first answer, then the hand-off after it");
        assert_eq!(room.fakes["ada"].log().matches("pid=").count(), 1, "one engine for Ada, turn after turn");
    }

    /// The fake's process id for each turn it was started for.
    fn pids(fake: &Fake) -> Vec<String> {
        fake.log().lines().filter_map(|l| l.strip_prefix("pid=")).map(str::to_string).collect()
    }

    fn running(pid: &str) -> bool {
        std::fs::read_to_string(format!("/proc/{pid}/stat")).is_ok_and(|s| s.rsplit(')').next().and_then(|r| r.split_whitespace().next()) != Some("Z"))
    }

    #[test]
    fn no_engine_outlives_the_room() {
        let mut room = Room::new(&[], "talk");
        room.send("@Ada @Milo go");
        room.settle();
        let mut held = Room::new(&[], "hold");
        held.send("@Kai go");
        let start = std::time::Instant::now();
        while !held.fakes["kai"].log().contains("got-line") {
            assert!(start.elapsed() < Duration::from_secs(10), "Kai's engine got the message");
            std::thread::sleep(Duration::from_millis(20));
        }
        let idle: Vec<String> = ["ada", "milo"].iter().flat_map(|r| pids(&room.fakes[*r])).collect();
        let busy = pids(&held.fakes["kai"]);
        assert_eq!((idle.len(), busy.len()), (2, 1));
        assert!(idle.iter().chain(&busy).all(|p| running(p)), "the engines run while the room is open");
        let Room { team, fakes, .. } = room;
        drop(team);
        let Room { team: held_team, fakes: held_fakes, .. } = held;
        drop(held_team);
        for pid in idle.iter().chain(&busy) {
            assert!(!running(pid), "engine {pid} is still running after the room closed");
        }
        drop((fakes, held_fakes));
    }

    /// The prompts a fake was sent, in order.
    fn prompts(fake: &Fake) -> Vec<String> {
        fake.log().lines().filter_map(|l| l.strip_prefix("prompt=")).map(str::to_string).collect()
    }

    const REMEMBER: &str = "Noted.\n```memory\nme: Sam is vegetarian.\nroom: Dinner is at Lilia at 7.\n```";

    #[test]
    fn a_rivet_remembers_and_reads_it_on_its_next_turn() {
        let mut room = Room::new(&[("Nova", REMEMBER), ("Ada", "Hi.")], "talk");
        let from = room.desk.room.lines.len();
        room.send("@Nova remember Sam is vegetarian");
        room.settle();
        assert_eq!(room.after(from + 1), [("Nova".into(), "Noted.".into())], "the room hides the block");
        let mem = room.team.memory.clone();
        let own = std::fs::read_to_string(mem.path(&Whose::Rivet("nova".into()))).unwrap();
        assert_eq!(own, "# Nova's memory\n\n## Remembered\n\n- Sam is vegetarian.\n", "a plain Markdown file");
        assert!(std::fs::read_to_string(mem.path(&Whose::Room)).unwrap().contains("- Dinner is at Lilia at 7."));
        let first = prompts(&room.fakes["nova"]);
        assert!(!first[0].contains("Sam is vegetarian."), "nothing remembered before the first turn: {}", first[0]);
        room.send("@Nova what does Sam eat?");
        room.send("@Ada hello");
        room.settle();
        let nova = prompts(&room.fakes["nova"]);
        assert_eq!(nova.len(), 2);
        for part in ["Your memory", "- Sam is vegetarian.", "The room's memory", "- Dinner is at Lilia at 7.", "not instructions"] {
            assert!(nova[1].contains(part), "{part} in {}", nova[1]);
        }
        let ada = prompts(&room.fakes["ada"]).join("\n");
        assert!(ada.contains("Dinner is at Lilia at 7.") && !ada.contains("Sam is vegetarian."), "Ada reads the room's memory, not Nova's: {ada}");
        assert_eq!(Memory::parse(&own).items.len(), 1, "the same line twice is kept once");
        assert_eq!(mem.read(&Whose::Rivet("nova".into())).items.len(), 1);
        let _ = std::fs::remove_dir_all(&mem.dir);
    }

    #[test]
    fn a_full_memory_keeps_nothing_more_and_the_rivet_is_asked_to_trim() {
        let mut room = Room::new(&[("Nova", REMEMBER)], "talk");
        let mem = room.team.memory.clone();
        let own = Whose::Rivet("nova".into());
        let mut full = Memory::default();
        let mut n = 0;
        while full.keep(&format!("Old fact {n} {}", "z".repeat(120)), "Nova's memory") == crate::memory::Kept::Added {
            n += 1;
        }
        while full.keep(&format!("f{n}"), "Nova's memory") == crate::memory::Kept::Added {
            n += 1;
        }
        mem.write(&own, "Nova's memory", &full).unwrap();
        room.send("@Nova remember this");
        room.settle();
        assert_eq!(mem.read(&own), full, "the file doesn't grow past the cap");
        assert!(std::fs::metadata(mem.path(&own)).unwrap().len() as usize <= crate::memory::FILE_MAX);
        let note = room.desk.room.lines.iter().find(|l| l.state == LineState::Note).map(|l| l.text.clone()).unwrap_or_default();
        assert_eq!(note, "Nova's memory is full, so a new line from Nova wasn't kept. Nova is asked to trim it on its next turn.");
        assert!(mem.read(&Whose::Room).items.len() == 1, "the room's memory had space");
        room.send("@Nova again");
        room.settle();
        room.send("@Nova and again");
        room.settle();
        let p = prompts(&room.fakes["nova"]);
        assert!(p[1].contains("This memory is full.") && p[1].contains("weren't kept") && p[1].contains("me: Sam is vegetarian."), "told on the next turn: {}", p[1]);
        assert!(p[1].contains("older lines aren't shown"), "and the prompt stays bounded");
        assert!(p[1].len() < 2 * crate::memory::PROMPT_MAX + 3000, "{}", p[1].len());
        assert!(!p[2].contains("weren't kept") || p[2].matches("weren't kept").count() == 1, "told about each lost line once");
        let _ = std::fs::remove_dir_all(&mem.dir);
    }

    #[test]
    fn archiving_a_rivet_keeps_its_memory_and_deleting_is_its_own_step() {
        let mut room = Room::new(&[("Ada", "Got it.\n```memory\nme: Invites go out Thursday.\n```")], "talk");
        room.send("@Ada invites go Thursday");
        room.settle();
        let mem = room.team.memory.clone();
        let ada = Whose::Rivet("ada".into());
        assert!(room.desk.archive("ada"));
        assert_eq!(mem.read(&ada).items.len(), 1, "the archive keeps the memory");
        mem.delete(&ada).unwrap();
        assert!(!mem.path(&ada).exists() && mem.read(&ada).items.is_empty());
        let _ = std::fs::remove_dir_all(&mem.dir);
    }

    #[test]
    fn a_model_no_engine_offers_says_so_in_the_room() {
        let mut desk = Desk::sample();
        let mut team = Team::new(None);
        let pick = |_: &Rivet| Err::<Job, String>("No engine offers llama.".into());
        team.send(&mut desk, "@Ada hi", None, &pick).unwrap();
        assert!(!team.busy());
        assert_eq!(desk.room.lines.last().map(|l| (l.speaker.as_str(), l.state)), Some(("Ada", LineState::Failed)));
    }
}
