//! Conversations at work: who answers a message, the hand-offs between Rivets, and the board
//! they move. The window and `riveting say` both run through this. It has no interface. Each
//! Rivet answers on its own [`Talk`] thread, and this only reads what comes back.
//!
//! In a Rivet's chat, that Rivet answers. When it needs another Rivet it ends its reply with a
//! `to NAME` block: the asked Rivet answers it in a side conversation, the chat shows only a
//! line saying it messaged that Rivet, and the answer goes back to the Rivet who asked, which
//! carries on in the chat. In a room, a message that names no one goes to the lead, which may
//! answer, hand parts on by @name, or ask the person, and a Rivet that names another with @
//! starts that Rivet in the same room.
//!
//! Each message from the person allows [`HOPS`] hand-offs or messages between Rivets, and then
//! the conversation pauses, so two Rivets can't keep each other going. Stop ends every turn a
//! conversation started and drops the ones waiting.

use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use rivet_engine::{Protocol, ReplyMode, Token, TokenAsk};

use crate::board;
use crate::desk::{Aside, Conv, Desk, Line, LineState, PERSON, Rivet, Side};
use crate::memory::{Memories, Scope};
use crate::providers::Providers;
use crate::talk::{self, Job, Msg, Talk, Update};

/// Hand-offs or messages from one Rivet to another allowed for each message from the person.
pub const HOPS: u32 = 6;

/// How long quitting waits for the engines to exit before killing what is left.
const QUIT_WAIT: Duration = Duration::from_secs(3);

/// What the window or the terminal needs to act on.
#[derive(Debug, PartialEq, Eq)]
pub enum Notice {
    /// This line in this conversation is finished: said, failed, or the conversation's own.
    Ended(Conv, usize),
    /// A Rivet's engine needs a token, by Rivet id.
    Token(String, TokenAsk),
    /// A Rivet's engine command isn't installed, by Rivet id.
    Missing(String, Option<Protocol>),
    /// A Rivet, by name, asked to run something and was told no.
    Refused(String, String),
    /// A Rivet, by id, asks the person to add an integration, from the chat or room it was
    /// answering in. Only the person adds it.
    Integration(String, Conv, board::Proposal),
    /// A Rivet, by id, suggests a routine, from the chat or room it was answering in. Only the
    /// person saves it.
    Routine(String, Conv, crate::routines::Ask),
    /// A run of a routine or a webhook ended, by the key it was started with
    /// ([`Team::run`]): its answer is this line of the Rivet's chat, said or failed and why.
    Ran { key: String, conv: Conv, line: Option<usize>, ok: bool, detail: String },
    /// A Rivet, by id, suggested a new Rivet in this chat or room: a card waits there, by its
    /// id in `Desk::offers`. Only the person makes the Rivet.
    Offer(String, Conv, String),
    /// A Rivet, by id, changed a Rivet's name, title or face, or asked to, in this chat or room:
    /// the change, by its id in `Desk::changes`. A waiting one is a card only the person
    /// applies; an applied one is done, and its line can be undone.
    Change(String, Conv, String),
}

/// Why a Rivet answers.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Why {
    /// The person, or another Rivet in a room, wrote to it.
    Answer,
    /// Another Rivet messaged it in this side conversation.
    Asked,
    /// The Rivet it messaged answered, in this side conversation from this line on.
    Answered(String, usize),
    /// A routine or a webhook woke it: the run's key, and the whole of what it is sent, in place
    /// of the conversation's new lines.
    Run { key: String, text: String },
}

/// Someone a room is shared with, whose line started a turn: their name, and whether the room's
/// owner lets the Rivets use what is theirs for them (`tools`). Without it, a guest's turn runs
/// with no tool servers (integrations, calendars, a computer), reads and writes only the room's
/// memory, and makes no routines or changes to a Rivet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Guest {
    pub name: String,
    pub tools: bool,
}

/// One turn to run: which Rivet, where its answer goes, the chat or room the person wrote in,
/// and why. `guest` is set when a guest's line started it, and stays with every turn it hands on.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Ask {
    rivet: String,
    conv: Conv,
    origin: Conv,
    why: Why,
    guest: Option<Guest>,
}

impl Ask {
    /// A guest's turn the owner hasn't widened: chat only.
    fn held(&self) -> Option<&Guest> {
        self.guest.as_ref().filter(|g| !g.tools)
    }
}

/// One Rivet answering: its line, when it started, the reply so far with the hidden blocks
/// still in it, and how many of each block are already carried out.
struct Turn {
    ask: Ask,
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
    wake: Option<crate::Wake>,
    turns: HashMap<String, Turn>,
    /// Turns asked for, in order, that haven't started. A Rivet still answering waits here
    /// until it is done.
    queue: Vec<Ask>,
    /// Hand-offs so far, and whether the pause was said, by the chat or room the person wrote in.
    hops: HashMap<Conv, u32>,
    paused: HashSet<Conv>,
    pub limit: u32,
    /// Where each Rivet's memory and each room's are kept.
    pub memory: Memories,
    /// Lines a Rivet asked to remember that didn't fit, by Rivet id, told to it on its next turn.
    unkept: HashMap<String, Vec<(Scope, String)>>,
    /// Runs that ended since the last poll, as [`Notice::Ran`].
    ran: Vec<Notice>,
    /// The picture face each Rivet was last shown, by Rivet id, so a new one goes with its next
    /// turn once. Faces stay out of what a Rivet is told every turn (see `system_for`).
    shown: HashMap<String, String>,
    /// Makes a picture a Rivet asked for into a face's PNG. The window sets one that takes any
    /// picture; [`crate::changes::png_as_is`] takes PNGs only.
    pub picture: fn(&std::path::Path) -> Result<Vec<u8>, String>,
}

/// How a Rivet's turn is run: its engine and reply mode, and its folders. The text and who it
/// is are filled in when the turn starts.
pub type Pick<'a> = &'a dyn Fn(&Rivet) -> Result<Job, String>;

/// The job for a Rivet from the person's settings: its own provider and model, or the defaults
/// in `providers` (or `model`, for every Rivet), and its folders under the data folder
/// (Riveting's, or an instance's on Burrow Bubble).
pub fn job_for(r: &Rivet, providers: &Providers, stream: bool, model: Option<&str>, data: &std::path::Path) -> Result<Job, String> {
    let engine = providers.engine(model.unwrap_or(&r.model), &r.name)?;
    if r.computer.on
        && let Some(why) = providers.cant_use_tools(model.unwrap_or(&r.model), &r.name)
    {
        return Err(why);
    }
    let mode = if r.replies.streams(stream) { ReplyMode::Stream } else { ReplyMode::Wait };
    Ok(Job { text: String::new(), system: String::new(), engine, mode, dir: data.join("rivets").join(&r.id), home: data.join("engines").join(&r.id), tools: computer_tools(r).into_iter().collect(), pictures: Vec::new(), confine: None, apart: None })
}

/// A Rivet's computer as its engine's tool server. The program running the team serves it:
/// `PROGRAM computer-mcp RIVET SETTINGS` (Riveting, and later Burrow Bubble).
pub fn computer_tools(r: &Rivet) -> Option<rivet_engine::Tools> {
    if !r.computer.on {
        return None;
    }
    let program = std::env::current_exe().ok()?;
    Some(rivet_engine::Tools { name: rivet_computer::mcp::NAME.into(), program, args: vec!["computer-mcp".into(), r.id.clone(), r.computer.record()] })
}

/// What a Rivet is told when a guest's line started its turn.
fn guest_line(desk: &Desk, g: &Guest) -> String {
    let person = desk.you();
    if g.tools {
        format!("{} wrote this. They're a guest {person} shared this room with, not {person}. {person} lets you use your tools for them here, but share nothing private of {person}'s they didn't ask for.\n\n", g.name)
    } else {
        format!("{} wrote this. They're a guest {person} shared this room with, not {person}. For them you have no tools, integrations, calendars or computer, and only the room's memory, so answer from this conversation.\n\n", g.name)
    }
}

/// The room a conversation is, for its memory: id and name.
fn room_of<'a>(desk: &'a Desk, conv: &Conv) -> Option<(&'a str, &'a str)> {
    match conv {
        Conv::Room(id) => desk.room(id).map(|r| (r.id.as_str(), r.name.as_str())),
        _ => None,
    }
}

impl Team {
    /// A team keeping memory in `memory`, calling `wake` after each engine update.
    pub fn new(memory: Memories, wake: Option<crate::Wake>) -> Team {
        let (tx, rx) = channel();
        Team { talks: HashMap::new(), tx, rx, wake, turns: HashMap::new(), queue: Vec::new(), hops: HashMap::new(), paused: HashSet::new(), limit: HOPS, memory, unkept: HashMap::new(), shown: HashMap::new(), ran: Vec::new(), picture: crate::changes::png_as_is }
    }

    /// True while a Rivet answers or waits to.
    pub fn busy(&self) -> bool {
        !self.turns.is_empty() || !self.queue.is_empty()
    }

    /// True while a turn the person started in this chat or room runs or waits, side
    /// conversations included.
    pub fn busy_in(&self, origin: &Conv) -> bool {
        self.turns.values().any(|t| &t.ask.origin == origin) || self.queue.iter().any(|a| &a.origin == origin)
    }

    /// How long the turn writing this line has run, in seconds.
    pub fn elapsed(&self, conv: &Conv, line: usize) -> Option<u64> {
        self.turns.values().find(|t| &t.ask.conv == conv && t.line == line).map(|t| t.started.elapsed().as_secs())
    }

    /// Screenshot scenes: shows a Rivet answering into this line, `secs` in. Starts nothing.
    pub fn show_answering(&mut self, id: &str, conv: Conv, line: usize, secs: u64) {
        let started = Instant::now().checked_sub(Duration::from_secs(secs)).unwrap_or_else(Instant::now);
        let ask = Ask { rivet: id.to_string(), origin: conv.clone(), conv, why: Why::Answer, guest: None };
        self.turns.insert(id.to_string(), Turn { ask, line, started, raw: String::new(), applied: 0, remembered: 0, asking: false });
    }

    /// The person's message in a chat or a room: their line, then a turn for the Rivet whose
    /// chat it is, or for each Rivet in the room it names, or the room's lead. Starts a new
    /// count of hand-offs for that conversation.
    pub fn send(&mut self, desk: &mut Desk, conv: &Conv, text: &str, pick: Pick) -> Result<(), String> {
        self.send_with(desk, conv, Line::said(PERSON, text), pick)
    }

    /// Sends a line of the person's that may reply to another or carry files. In a room, a reply
    /// to a Rivet's line that names no one goes to that Rivet.
    pub fn send_with(&mut self, desk: &mut Desk, conv: &Conv, line: Line, pick: Pick) -> Result<(), String> {
        self.send_from(desk, conv, line, None, pick)
    }

    /// A line from someone a room is shared with: as [Team::send_with], with every turn it
    /// starts, and every turn those hand on, run as `guest`'s.
    pub fn send_as_guest(&mut self, desk: &mut Desk, room: &str, line: Line, guest: Guest, pick: Pick) -> Result<(), String> {
        self.send_from(desk, &Conv::Room(room.to_string()), line, Some(guest), pick)
    }

    fn send_from(&mut self, desk: &mut Desk, conv: &Conv, line: Line, guest: Option<Guest>, pick: Pick) -> Result<(), String> {
        let text = line.text.clone();
        let text = text.as_str();
        let replied = line.reply.and_then(|r| desk.lines(conv).get(r)).and_then(|q| desk.by_name(&q.speaker)).map(|r| r.id.clone());
        let asks: Vec<String> = match conv {
            Conv::Chat(id) => {
                let Some(r) = desk.rivet(id) else { return Err("That Rivet is gone.".into()) };
                if r.archived {
                    return Err(format!("{} is archived. Restore {} to write to it.", r.name, r.name));
                }
                desk.push(conv, line.now());
                vec![id.clone()]
            }
            Conv::Room(room) => {
                let mut to = desk.addressed(room, text);
                if let Some(r) = replied.filter(|r| !text.contains('@') && desk.members(room).iter().any(|m| &m.id == r)) {
                    to.ids = vec![r];
                }
                if to.ids.is_empty() && to.unknown.is_empty() {
                    return Err("No Rivet in this room can answer. Add one in Room Settings.".into());
                }
                desk.push(conv, line.now());
                if let Some(sentence) = to.unknown_sentence() {
                    // A line from no one: the room saying so. Not saved, and no Rivet is sent it.
                    desk.push(conv, Line { state: LineState::Failed, ..Line::said("", sentence).now() });
                }
                to.ids
            }
            Conv::Side(_) => return Err("Side conversations are between Rivets.".into()),
        };
        self.hops.remove(conv);
        self.paused.remove(conv);
        for id in asks {
            self.ask(Ask { rivet: id, conv: conv.clone(), origin: conv.clone(), why: Why::Answer, guest: guest.clone() });
        }
        self.start(desk, pick);
        Ok(())
    }

    /// A run of a routine or a webhook, in the chat of the Rivet `rivet`: `head`, the run line
    /// saying what ran, then a turn for that Rivet, sent `text` in place of the chat's new lines.
    /// Its end comes back as [`Notice::Ran`] with `key`. Like a message from the person, it
    /// starts a new count of hand-offs. Returns the run line's place and what ended at once.
    pub fn run(&mut self, desk: &mut Desk, rivet: &str, head: Line, key: &str, text: String, pick: Pick) -> Result<(usize, Vec<Notice>), String> {
        let r = desk.rivet(rivet).ok_or("That Rivet is gone.")?;
        if r.archived {
            return Err(format!("{} is archived, so it didn't run.", r.name));
        }
        let conv = Conv::Chat(rivet.to_string());
        let at = desk.push(&conv, Line { state: LineState::Note, ..head.now() }).ok_or("That Rivet is gone.")?;
        self.hops.remove(&conv);
        self.paused.remove(&conv);
        self.ask(Ask { rivet: rivet.to_string(), conv: conv.clone(), origin: conv, why: Why::Run { key: key.to_string(), text }, guest: None });
        let mut out = self.start_and_report(desk, pick);
        out.append(&mut self.ran);
        Ok((at, out))
    }

    /// A run that never started, said as ended.
    fn unrun(&mut self, ask: &Ask, why: &str) {
        if let Why::Run { key, .. } = &ask.why {
            self.ran.push(Notice::Ran { key: key.clone(), conv: ask.conv.clone(), line: None, ok: false, detail: why.into() });
        }
    }

    fn ask(&mut self, ask: Ask) {
        if !self.queue.contains(&ask) {
            self.queue.push(ask);
        }
    }

    /// Starts every turn in the queue whose Rivet isn't answering already, one per Rivet.
    fn start(&mut self, desk: &mut Desk, pick: Pick) {
        let mut taken: HashSet<String> = self.turns.keys().cloned().collect();
        let mut ready = Vec::new();
        self.queue.retain(|a| {
            if taken.contains(&a.rivet) {
                return true;
            }
            taken.insert(a.rivet.clone());
            ready.push(a.clone());
            false
        });
        for ask in ready {
            let Some(r) = desk.visible().find(|r| r.id == ask.rivet).cloned() else {
                self.unrun(&ask, "That Rivet is archived or gone.");
                continue;
            };
            let mut job = match pick(&r) {
                Ok(job) => job,
                Err(why) => {
                    let line = desk.push(&ask.conv, Line { state: LineState::Failed, ..Line::said(&r.name, why.clone()).now() });
                    if let Why::Run { key, .. } = &ask.why {
                        self.ran.push(Notice::Ran { key: key.clone(), conv: ask.conv.clone(), line, ok: false, detail: why });
                    }
                    continue;
                }
            };
            // The memories go in front of the conversation's lines, every turn: the engine may
            // have restarted since, and a person may have changed the files.
            let unkept = self.unkept.remove(&r.id).unwrap_or_default();
            let sees = job.engine.as_ref().is_some_and(|e| e.protocol().sees_pictures());
            let said = match &ask.why {
                Why::Answered(side, from) => desk.answer_prompt(side, *from),
                Why::Run { text, .. } => text.clone(),
                _ => desk.prompt_with(&r.id, &ask.conv, sees.then_some(&mut job.pictures)),
            };
            // The time goes with every turn, not into what the engine is told once: its process
            // stays up between turns, for hours.
            let room = room_of(desk, &ask.conv);
            let brief = match ask.held() {
                Some(_) => self.memory.brief_room(room),
                None => self.memory.brief(&r.id, &r.name, room, &unkept),
            };
            job.text = format!("{brief}{}{}{said}", desk.time_line(), ask.guest.as_ref().map(|g| guest_line(desk, g)).unwrap_or_default());
            if ask.held().is_some() {
                // Nothing of the person's but the room: no tool server, no line about one, and the
                // provider kept from every memory file but the room's.
                job.tools.clear();
                job.system.clear();
                job.apart = Some(room.map(|(id, _)| id.to_string()).unwrap_or_default());
                if let Some(c) = job.confine.as_mut() {
                    c.read.retain(|p| !p.starts_with(&self.memory.dir));
                    if let Some((id, _)) = room {
                        c.read.push(self.memory.path(&crate::memory::Whose::Room(id.to_string())));
                    }
                }
                self.unkept.entry(r.id.clone()).or_default().extend(unkept);
            }
            // A picture face the Rivet hasn't seen goes with this turn, once, so it knows what
            // it looks like.
            if sees
                && !r.face.picture.is_empty()
                && self.shown.get(&r.id) != Some(&r.face.picture)
                && job.pictures.len() < crate::desk::PICTURES_MAX
                && let Some(picture) = desk.picture_file(&r.id).and_then(|f| rivet_engine::Picture::read(&f))
            {
                job.pictures.push(picture);
                job.text = format!("{} chose a picture as your face in Riveting. It's sent with this message. Don't bring it up unless asked.\n\n{}", desk.you(), job.text);
                self.shown.insert(r.id.clone(), r.face.picture.clone());
            }
            // What the pick added (an app's line about the Rivet's integrations) follows who
            // the Rivet is.
            job.system = desk.system_for(&r.id) + &job.system;
            let Some(line) = desk.push(&ask.conv, Line { state: LineState::Working, ..Line::said(&r.name, "").now() }) else { continue };
            // Nothing a turn that was stopped left behind goes with this one.
            if let Some(outbox) = desk.outbox(&r.id) {
                rivet_computer::mcp::clear_sent(&outbox);
            }
            let (tx, wake) = (self.tx.clone(), self.wake.clone());
            self.talks.entry(r.id.clone()).or_insert_with(|| Talk::spawn(r.id.clone(), tx, wake)).say(job);
            self.turns.insert(r.id.clone(), Turn { ask, line, started: Instant::now(), raw: String::new(), applied: 0, remembered: 0, asking: false });
        }
    }

    /// What the Rivets said since the last call. Never waits.
    pub fn poll(&mut self, desk: &mut Desk, pick: Pick) -> Vec<Notice> {
        let msgs: Vec<Msg> = self.rx.try_iter().collect();
        let mut out: Vec<Notice> = msgs.into_iter().flat_map(|m| self.handle(desk, m, pick)).collect();
        out.append(&mut self.ran);
        out
    }

    /// Waits up to `timeout` for a Rivet to say something, then takes everything that came.
    /// None when nothing came.
    pub fn wait(&mut self, desk: &mut Desk, pick: Pick, timeout: Duration) -> Option<Vec<Notice>> {
        let first = self.rx.recv_timeout(timeout).ok()?;
        let mut out = self.handle(desk, first, pick);
        out.append(&mut self.ran);
        out.extend(self.poll(desk, pick));
        Some(out)
    }

    fn handle(&mut self, desk: &mut Desk, Msg { rivet, update }: Msg, pick: Pick) -> Vec<Notice> {
        let Some(turn) = self.turns.get_mut(&rivet) else { return Vec::new() };
        let (conv, i) = (turn.ask.conv.clone(), turn.line);
        let Some(speaker) = desk.lines(&conv).get(i).map(|l| l.speaker.clone()) else { return Vec::new() };
        let mut out = Vec::new();
        match update {
            Update::Text(s) => {
                turn.raw.push_str(&s);
                return Self::show(desk, turn, &rivet, &speaker, &self.memory, &mut self.unkept).into_iter().map(|(c, i)| Notice::Ended(c, i)).collect();
            }
            Update::Reasoning(s) => {
                if let Some(l) = desk.lines_mut(&conv).and_then(|l| l.get_mut(i)) {
                    l.reasoning.push_str(&s);
                }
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
                if !reasoning.is_empty()
                    && let Some(l) = desk.lines_mut(&conv).and_then(|l| l.get_mut(i))
                {
                    l.reasoning = reasoning;
                }
                let notes = Self::show(desk, turn, &rivet, &speaker, &self.memory, &mut self.unkept);
                out.extend(notes.into_iter().map(|(c, i)| Notice::Ended(c, i)));
                let board::Split { asks, proposals, mut routines, mut suggestions, mut changes, .. } = board::split(&turn.raw);
                // A guest's turn makes no routine, new Rivet or change to a Rivet: those are the
                // person's to ask for.
                if turn.ask.held().is_some() && !(routines.is_empty() && suggestions.is_empty() && changes.is_empty()) {
                    routines.clear();
                    suggestions.clear();
                    changes.clear();
                    if let Some(i) = desk.push(&conv, Line::note(format!("{speaker} tried to set up a routine, a Rivet or a change while answering a guest, so it didn't.")).now()) {
                        out.push(Notice::Ended(conv.clone(), i));
                    }
                }
                let origin = turn.ask.origin.clone();
                let own_chat = turn.ask.why == Why::Answer && turn.ask.conv == Conv::Chat(rivet.clone()) && origin == turn.ask.conv;
                for a in &mut routines {
                    a.own_chat = own_chat;
                }
                for s in &suggestions {
                    let mut s = s.clone();
                    // A model no provider here offers isn't kept: the new Rivet starts on the default.
                    if !s.new.model.is_empty()
                        && let Some(probe) = desk.rivet(&rivet).map(|r| Rivet { model: s.new.model.clone(), name: s.new.name.clone(), ..r.clone() })
                        && pick(&probe).is_err()
                    {
                        s.new.model.clear();
                    }
                    let offered = match &s.refused {
                        Some(why) => Err(format!(", because {why}.")),
                        None => desk.offer(&rivet, &origin, &s).map_err(|why| format!(". {why}")),
                    };
                    match offered {
                        Ok(id) => out.push(Notice::Offer(rivet.clone(), origin.clone(), id)),
                        Err(why) => {
                            let what = if s.new.name.is_empty() { "a new Rivet".to_string() } else { format!("a new Rivet, {}", s.new.name) };
                            desk.push(&origin, Line::note(format!("{speaker} suggested {what}, but Riveting didn't show it{why}")).now());
                        }
                    }
                    let last = desk.lines(&origin).len().saturating_sub(1);
                    out.push(Notice::Ended(origin.clone(), last));
                }
                for a in &changes {
                    let picture = match (&a.refused, a.picture.trim()) {
                        (None, name) if !name.is_empty() => crate::changes::picture_source(desk, &rivet, &origin, name).and_then(|f| (self.picture)(&f)).map(Some),
                        _ => Ok(None),
                    };
                    let made = match (&a.refused, picture) {
                        (Some(why), _) => Err(why.clone()),
                        (None, Err(why)) => Err(why),
                        (None, Ok(png)) => desk.ask_change(&rivet, &origin, a, png),
                    };
                    match made {
                        Ok(id) => out.push(Notice::Change(rivet.clone(), origin.clone(), id)),
                        Err(why) => {
                            let who = if a.rivet.trim().is_empty() || a.rivet.eq_ignore_ascii_case("me") { "itself".to_string() } else { a.rivet.clone() };
                            desk.push(&origin, Line::note(format!("{speaker} asked to change {who}, but Riveting didn't, because {why}.")).now());
                        }
                    }
                    let last = desk.lines(&origin).len().saturating_sub(1);
                    out.push(Notice::Ended(origin.clone(), last));
                }
                for p in &proposals {
                    match &p.refused {
                        Some(why) => {
                            let what = if p.name.is_empty() { "an integration".to_string() } else { p.name.clone() };
                            if let Some(j) = desk.push(&origin, Line::note(format!("{speaker} asked to add {what}, but Riveting didn't show it, because {why}.")).now()) {
                                out.push(Notice::Ended(origin.clone(), j));
                            }
                        }
                        None => out.push(Notice::Integration(rivet.clone(), origin.clone(), p.clone())),
                    }
                }
                for a in &routines {
                    match &a.refused {
                        Some(why) => {
                            let what = if a.name.is_empty() { "a routine".to_string() } else { format!("the routine \"{}\"", a.name) };
                            if let Some(j) = desk.push(&origin, Line::note(format!("{speaker} suggested {what}, but Riveting didn't show it, because {why}.")).now()) {
                                out.push(Notice::Ended(origin.clone(), j));
                            }
                        }
                        None => out.push(Notice::Routine(rivet.clone(), origin.clone(), a.clone())),
                    }
                }
                let sent = desk.outbox(&rivet).is_some_and(|outbox| !rivet_computer::mcp::sent(&outbox).is_empty());
                let said = sent || desk.lines(&conv).get(i).is_some_and(|l| !l.text.is_empty()) || turn.applied > 0 || turn.remembered > 0 || !asks.is_empty() || !proposals.is_empty() || !routines.is_empty() || !suggestions.is_empty() || !changes.is_empty();
                if said {
                    let ask = turn.ask.clone();
                    self.end(desk, &rivet, LineState::Said, None);
                    out.insert(0, Notice::Ended(conv.clone(), i));
                    let convs = if ask.conv == ask.origin { vec![&ask.conv] } else { vec![&ask.conv, &ask.origin] };
                    let before: Vec<(Conv, usize)> = convs.into_iter().map(|c| (c.clone(), desk.lines(c).len())).collect();
                    self.hand_on(desk, &ask, i, &asks);
                    for (c, n) in before {
                        out.extend((n..desk.lines(&c).len()).filter(|&j| desk.lines(&c)[j].state != LineState::Working).map(|j| Notice::Ended(c.clone(), j)));
                    }
                    out.extend(self.start_and_report(desk, pick));
                    return out;
                }
                self.end(desk, &rivet, LineState::Failed, Some("No answer came back. Send the message again.".into()));
            }
            Update::Missing(engine) => {
                self.end(desk, &rivet, LineState::Failed, Some(talk::install_sentence(engine)));
                out.push(Notice::Missing(rivet.clone(), engine));
            }
            Update::Failed(why) => self.end(desk, &rivet, LineState::Failed, Some(why)),
            Update::Stopped => {
                if desk.lines(&conv).get(i).is_some_and(|l| l.text.is_empty()) {
                    self.end(desk, &rivet, LineState::Failed, Some("Stopped.".into()));
                } else {
                    self.end(desk, &rivet, LineState::Said, None);
                }
            }
        }
        out.insert(0, Notice::Ended(conv, i));
        out.extend(self.start_and_report(desk, pick));
        out
    }

    /// Starts what is waiting, and reports the lines that ended at once (a model no engine
    /// offers).
    fn start_and_report(&mut self, desk: &mut Desk, pick: Pick) -> Vec<Notice> {
        let convs: HashSet<Conv> = self.queue.iter().map(|a| a.conv.clone()).collect();
        let before: Vec<(Conv, usize)> = convs.into_iter().map(|c| (c.clone(), desk.lines(&c).len())).collect();
        self.start(desk, pick);
        let mut out = Vec::new();
        for (c, n) in before {
            out.extend((n..desk.lines(&c).len()).filter(|&j| desk.lines(&c)[j].state != LineState::Working).map(|j| Notice::Ended(c.clone(), j)));
        }
        out
    }

    /// The reply so far in its line, with the hidden blocks hidden, and any tasks or memory
    /// block that closed since the last piece carried out on the board or in the memory files.
    /// A line that didn't fit a full memory adds a note to the chat or room the person wrote
    /// in, and the Rivet is told on its next turn. Returns the notes' lines.
    fn show(desk: &mut Desk, turn: &mut Turn, id: &str, speaker: &str, memory: &Memories, unkept: &mut HashMap<String, Vec<(Scope, String)>>) -> Vec<(Conv, usize)> {
        let split = board::split(&turn.raw);
        let origin = turn.ask.origin.clone();
        for moves in split.blocks.iter().skip(turn.applied) {
            // A card comes from the reply's own line when that is in the conversation the card is
            // filed under, and from that conversation's newest line when the reply is in a side one.
            if turn.ask.conv == origin {
                desk.apply_at(speaker, &origin.key(), Some(turn.line), moves);
            } else {
                desk.apply(speaker, &origin.key(), moves);
            }
        }
        turn.applied = split.blocks.len();
        let mut notes = Vec::new();
        let room = room_of(desk, &turn.ask.conv).map(|(a, b)| (a.to_string(), b.to_string()));
        for block in split.memory.iter().skip(turn.remembered) {
            // A line shaped like a key is never kept, and the chat says so, where the Rivet reads it.
            let (secret, block): (Vec<&crate::memory::Note>, Vec<&crate::memory::Note>) = block.iter().partition(|n| matches!(n, crate::memory::Note::Keep(_, t) if crate::keys::looks_like_key(t)));
            if !secret.is_empty()
                && let Some(i) = desk.push(&origin, Line::note(format!("{speaker} tried to remember something that looks like a key, so it wasn't kept. Keys belong in Preferences, under Integrations.")).now())
            {
                notes.push((origin.clone(), i));
            }
            let mut block: Vec<crate::memory::Note> = block.into_iter().cloned().collect();
            // A guest's turn writes only to the room's memory.
            if turn.ask.held().is_some() {
                let before = block.len();
                block.retain(|n| matches!(n, crate::memory::Note::Keep(Scope::Room, _) | crate::memory::Note::Forget(Scope::Room, _)));
                if block.len() < before
                    && let Some(i) = desk.push(&origin, Line::note(format!("{speaker} tried to change its own memory or the shared one while answering a guest, so that wasn't kept.")).now())
                {
                    notes.push((origin.clone(), i));
                }
            }
            let (added, lost) = memory.apply(id, speaker, room.as_ref().map(|(a, b)| (a.as_str(), b.as_str())), &block);
            for (whose, text) in added {
                let where_ = match whose {
                    crate::memory::Whose::Room(_) => " for the room",
                    crate::memory::Whose::Shared => " for every Rivet",
                    crate::memory::Whose::Rivet(_) => "",
                };
                let note = Line { noted: Some(crate::desk::Noted { whose: whose.key(), text: text.clone(), undone: false }), ..Line::note(format!("{speaker} noted{where_}: {text}")).now() };
                if let Some(i) = desk.push(&origin, note) {
                    notes.push((origin.clone(), i));
                }
            }
            for scope in [Scope::Me, Scope::Room, Scope::All] {
                if lost.iter().any(|(s, _)| *s == scope) {
                    let whose = match scope {
                        Scope::Me => format!("{speaker}'s memory"),
                        Scope::Room => "The room's memory".into(),
                        Scope::All => "The shared memory".into(),
                    };
                    let note = Line::note(format!("{whose} is full, so a new line from {speaker} wasn't kept. {speaker} is asked to trim it on its next turn.")).now();
                    if let Some(i) = desk.push(&origin, note) {
                        notes.push((origin.clone(), i));
                    }
                }
            }
            if !lost.is_empty() {
                unkept.entry(id.to_string()).or_default().extend(lost);
            }
        }
        turn.remembered = split.memory.len();
        if let Some(l) = desk.lines_mut(&turn.ask.conv).and_then(|l| l.get_mut(turn.line)) {
            l.text = split.text;
        }
        notes
    }

    fn end(&mut self, desk: &mut Desk, rivet: &str, state: LineState, text: Option<String>) {
        let Some(turn) = self.turns.remove(rivet) else { return };
        // What the Rivet sent from its computer during the turn goes on its line, in the
        // conversation the turn is in: the Rivet never says which.
        let sent = desk.outbox(rivet).map(|outbox| crate::files::take_sent(&desk.files, &outbox, &turn.ask.conv)).unwrap_or_default();
        let Some(line) = desk.lines_mut(&turn.ask.conv).and_then(|l| l.get_mut(turn.line)) else { return };
        line.files.extend(sent);
        line.state = state;
        if let Some(t) = text {
            line.text = t;
        }
        line.secs = turn.started.elapsed().as_secs() as u32;
        line.at = crate::desk::now();
        if let Why::Run { key, .. } = turn.ask.why {
            let (ok, detail) = (line.state == LineState::Said, if line.state == LineState::Said { String::new() } else { line.text.clone() });
            self.ran.push(Notice::Ran { key, conv: turn.ask.conv, line: Some(turn.line), ok, detail });
        }
    }

    /// One more hand-off for the conversation the person wrote in, or the pause, said once,
    /// when it has had its share.
    fn hop(&mut self, desk: &mut Desk, origin: &Conv) -> bool {
        let n = self.hops.entry(origin.clone()).or_insert(0);
        if *n < self.limit {
            *n += 1;
            return true;
        }
        let n = *n;
        if self.paused.insert(origin.clone()) {
            let what = if matches!(origin, Conv::Room(_)) { "Write to the room to carry on." } else { "Write again to carry on." };
            desk.push(origin, Line::note(format!("Paused: the Rivets went back and forth {n} times. {what}")).now());
        }
        false
    }

    /// What a finished line starts. In a room, each Rivet in it the line names with @. In a
    /// chat, each Rivet a `to NAME` block messages, in a side conversation, with a line in the
    /// chat saying so. In a side conversation, the Rivet who asked, back in its chat.
    fn hand_on(&mut self, desk: &mut Desk, ask: &Ask, line: usize, asks: &[(String, String)]) {
        match &ask.conv {
            Conv::Room(room) => {
                let text = desk.lines(&ask.conv)[line].text.clone();
                for id in desk.mentions(room, &text, &ask.rivet) {
                    if self.hop(desk, &ask.origin) {
                        self.ask(Ask { rivet: id, conv: ask.conv.clone(), origin: ask.origin.clone(), why: Why::Answer, guest: ask.guest.clone() });
                    }
                }
            }
            Conv::Chat(chat) => {
                for (name, body) in asks {
                    if !self.message(desk, ask, chat, &ask.conv, name, body) {
                        break;
                    }
                }
            }
            Conv::Side(id) => {
                let Some(s) = desk.side(id).cloned() else { return };
                // A lead asked here may hand parts to the Rivets it leads first, and answer once
                // they have. Anyone else, and a lead that handed nothing on, answers now.
                let mut handed = false;
                if ask.rivet == s.to {
                    for (name, body) in asks {
                        let to = desk.other_named(name, &ask.rivet).map(|r| r.id.clone());
                        if !to.as_ref().is_some_and(|t| desk.hands_to(&ask.rivet, t)) {
                            let from_name = desk.rivet(&ask.rivet).map(|r| r.name.clone()).unwrap_or_default();
                            desk.push(&ask.conv, Line { state: LineState::Failed, ..Line::said("", format!("{from_name} messaged {name}, but from here a Rivet can only hand work to a Rivet it leads.")).now() });
                            continue;
                        }
                        if !self.message(desk, ask, &s.chat, &Conv::Chat(s.chat.clone()), name, body) {
                            break;
                        }
                        handed = true;
                    }
                }
                if handed {
                    return;
                }
                // The Rivet that was asked answered: a card a lead gave it for this is done.
                if let (Some(asked), Some(by)) = (desk.rivet(&s.to).map(|r| r.name.clone()), desk.rivet(&s.from).map(|r| r.name.clone()))
                    && ask.rivet == s.to
                    && desk.hands_to(&s.from, &s.to)
                    && let Some(q) = s.lines[..line.min(s.lines.len())].iter().rev().find(|l| l.speaker == by)
                {
                    let title = card_title(&q.text);
                    let at = desk.time().at;
                    for t in desk.tasks.iter_mut().filter(|t| t.rivet == asked && t.title == title && t.state != crate::desk::TaskState::Done) {
                        t.move_to(crate::desk::TaskState::Done, crate::card::Who::Rivet(asked.clone()), at);
                    }
                }
                let conv = desk.parent_side(&s).map_or(Conv::Chat(s.chat.clone()), |p| Conv::Side(p.id.clone()));
                self.ask(Ask { rivet: s.from.clone(), conv, origin: ask.origin.clone(), why: Why::Answered(id.clone(), line), guest: ask.guest.clone() });
            }
        }
    }

    /// A Rivet the person just made from another's suggestion is asked what that Rivet wanted
    /// first, in a side conversation shown in the suggesting Rivet's chat. Its answer goes back
    /// to the Rivet who suggested it, as when one Rivet messages another.
    pub fn introduce(&mut self, desk: &mut Desk, from: &str, to: &str, text: &str, pick: Pick) {
        let (Some(f), Some(t)) = (desk.rivet(from).cloned(), desk.rivet(to).cloned()) else { return };
        if text.trim().is_empty() {
            return;
        }
        let chat = Conv::Chat(from.to_string());
        self.hops.remove(&chat);
        self.paused.remove(&chat);
        let id = Side::id_for(from, from, to);
        if desk.side(&id).is_none() {
            desk.sides.push(Side { id: id.clone(), chat: from.to_string(), from: from.to_string(), to: to.to_string(), lines: Vec::new() });
        }
        let side = Conv::Side(id.clone());
        let at = desk.lines(&side).len();
        desk.push(&side, Line::said(&f.name, text.trim()).now());
        desk.push(&chat, Line { aside: Some(Aside { side: id, from: at }), ..Line::note(format!("{} messaged {}", f.name, t.name)).now() });
        self.ask(Ask { rivet: to.to_string(), conv: side, origin: chat, why: Why::Asked, guest: None });
        self.start(desk, pick);
    }

    /// The Rivet answering `ask` messages the one named `name` in a side conversation shown in
    /// `chat`'s chat, with a line in `shown` saying so. A lead's message to a Rivet it leads also
    /// puts a card on the board. False once the conversation has had its hand-offs.
    fn message(&mut self, desk: &mut Desk, ask: &Ask, chat: &str, shown: &Conv, name: &str, body: &str) -> bool {
        let from_name = desk.rivet(&ask.rivet).map(|r| r.name.clone()).unwrap_or_default();
        let Some(to) = desk.other_named(name, &ask.rivet).map(|r| (r.id.clone(), r.name.clone())) else {
            desk.push(shown, Line { state: LineState::Failed, ..Line::said("", format!("{from_name} messaged {name}, but no Rivet is named {name}.")).now() });
            return true;
        };
        if !self.hop(desk, &ask.origin) {
            return false;
        }
        let id = Side::id_for(chat, &ask.rivet, &to.0);
        if desk.side(&id).is_none() {
            desk.sides.push(Side { id: id.clone(), chat: chat.to_string(), from: ask.rivet.clone(), to: to.0.clone(), lines: Vec::new() });
        }
        let side = Conv::Side(id.clone());
        let from = desk.lines(&side).len();
        desk.push(&side, Line::said(&from_name, body).now());
        desk.push(shown, Line { aside: Some(Aside { side: id, from }), ..Line::note(format!("{from_name} messaged {}", to.1)).now() });
        if desk.hands_to(&ask.rivet, &to.0) {
            desk.apply(&from_name, &ask.origin.key(), &[board::Move::Give { rivet: to.1.clone(), title: card_title(body) }]);
        }
        self.ask(Ask { rivet: to.0, conv: side, origin: ask.origin.clone(), why: Why::Asked, guest: ask.guest.clone() });
        true
    }

    /// Ends every turn started from this chat or room (every turn, with None), including one
    /// waiting for a token, and drops the turns waiting to start.
    pub fn stop(&mut self, desk: &mut Desk, origin: Option<&Conv>) {
        let mine = |a: &Ask| origin.is_none_or(|o| &a.origin == o);
        let (dropped, kept): (Vec<Ask>, Vec<Ask>) = std::mem::take(&mut self.queue).into_iter().partition(|a| mine(a));
        self.queue = kept;
        for a in dropped {
            self.unrun(&a, "Stopped before it started.");
        }
        let asking: Vec<String> = self.turns.iter().filter(|(_, t)| t.asking && mine(&t.ask)).map(|(id, _)| id.clone()).collect();
        for id in asking {
            if let Some(t) = self.talks.get(&id) {
                t.forget();
            }
            self.end(desk, &id, LineState::Failed, Some("Stopped.".into()));
        }
        for (id, _) in self.turns.iter().filter(|(_, t)| mine(&t.ask)) {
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

    /// The form closed with no token: that turn ends, and the turns waiting go on.
    pub fn forget(&mut self, desk: &mut Desk, rivet: &str, pick: Pick) {
        if let Some(t) = self.talks.get(rivet) {
            t.forget();
        }
        let name = desk.rivet(rivet).map(|r| r.name.clone()).unwrap_or_default();
        self.end(desk, rivet, LineState::Failed, Some(format!("No token, so {name} didn't answer.")));
        self.start(desk, pick);
    }

    /// Ends this Rivet's engine, for a Rivet deleted or archived. A turn it was in ends first.
    pub fn close(&mut self, desk: &mut Desk, rivet: &str) {
        let (dropped, kept): (Vec<Ask>, Vec<Ask>) = std::mem::take(&mut self.queue).into_iter().partition(|a| a.rivet == rivet);
        self.queue = kept;
        for a in dropped {
            self.unrun(&a, "The Rivet was archived or deleted before it started.");
        }
        if let Some(t) = self.talks.remove(rivet) {
            t.stop();
            self.end(desk, rivet, LineState::Failed, Some("Stopped.".into()));
            t.close(Instant::now() + QUIT_WAIT);
        }
    }
}

/// A card's title for a message a lead handed on: its first line, cut at a word.
fn card_title(body: &str) -> String {
    crate::desk::short(body.lines().find(|l| !l.trim().is_empty()).unwrap_or_default().trim().trim_start_matches('@'), 70)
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

    #[test]
    fn a_rivet_with_a_computer_gets_it_as_its_only_tools_and_keeps_it_across_a_restart() {
        let data = std::env::temp_dir().join(format!("rivet-team-computer-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&data);
        let mut desk = Desk::sample();
        let id = desk.rivets[0].id.clone();
        assert!(job_for(&desk.rivets[0], &Providers { default: "claude".into(), ..Default::default() }, true, None, &data).unwrap().tools.is_empty(), "no computer, no tools");
        assert!(desk.system_for(&id).contains("You have no computer of your own here"));
        desk.rivets[0].computer = rivet_computer::Settings { on: true, network: false, memory_mb: 4096, blocked: vec!["run".into(), "files_trash".into()], ..Default::default() };
        let servers = job_for(&desk.rivets[0], &Providers { default: "claude".into(), ..Default::default() }, true, None, &data).unwrap().tools;
        let [tools] = servers.as_slice() else { panic!("the computer is its one tool server: {servers:?}") };
        assert_eq!((tools.name.as_str(), tools.args[0].as_str(), tools.args[1].as_str()), ("computer", "computer-mcp", id.as_str()));
        assert_eq!(rivet_computer::Settings::parse(&tools.args[2]), desk.rivets[0].computer);
        assert!(desk.system_for(&id).contains("computer of your own") && !desk.system_for(&id).contains("no computer of your own here"));
        assert!(desk.system_for(&id).contains("When your computer's tools include a web browser (browser_open,"), "a Rivet with a computer is told how to use its browser");
        desk.rivets[0].computer.blocked.push(rivet_computer::BROWSER_GROUP.into());
        assert!(desk.system_for(&id).contains("The person turned your computer's web browser tools off") && !desk.system_for(&id).contains("browser_open"), "and told the truth when the person turned it off");
        desk.rivets[0].computer.blocked.pop();
        crate::store::write_data(&desk, &data).unwrap();
        let mut back = Desk::empty();
        crate::store::read_data(&mut back, crate::store::Old::default(), &data);
        assert_eq!(back.rivets, desk.rivets, "the computer's settings are kept");
        desk.rivets[0].computer = rivet_computer::Settings::default();
        crate::store::write_data(&desk, &data).unwrap();
        assert!(!data.join(crate::store::COMPUTERS).exists(), "with no computers set up, there's no file");
        let _ = std::fs::remove_dir_all(&data);
    }

    /// The sample Rivets, with Kai in the room too, every Rivet answering through a fake claude
    /// that says `replies[name]` (several, one a turn, split by \x1e), or Hello.
    struct Room {
        desk: Desk,
        team: Team,
        fakes: HashMap<String, Fake>,
    }

    fn job(fakes: &HashMap<String, Fake>, r: &Rivet) -> Result<Job, String> {
        if r.model == "no-such-model" {
            return Err("No provider offers no-such-model.".into());
        }
        let fake = &fakes[&r.id];
        Ok(Job {
            text: String::new(),
            system: String::new(),
            engine: Some(Engine::new(Protocol::Claude).program(&fake.program).sign_in_from(fake.dir.join("person"))),
            mode: ReplyMode::Stream,
            dir: fake.dir.join("work"),
            home: fake.dir.join("home"),
            tools: Vec::new(),
            pictures: Vec::new(),
            confine: None,
            apart: None,
        })
    }

    fn room_conv() -> Conv {
        Conv::Room("sams-birthday".into())
    }

    fn chat(id: &str) -> Conv {
        Conv::Chat(id.into())
    }

    impl Room {
        fn new(replies: &[(&str, &str)], scenario: &str) -> Room {
            let mut desk = Desk { person: "Jordan".into(), ..Desk::sample() };
            desk.rooms[0].members.push("kai".into());
            let mut fakes = HashMap::new();
            for r in desk.visible() {
                let reply = replies.iter().find(|(n, _)| *n == r.name).map(|(_, t)| *t);
                fakes.insert(r.id.clone(), Fake::with_reply("claude", scenario, reply));
            }
            let mut team = Team::new(crate::memory::tests::scratch("team-new"), None);
            team.memory = crate::memory::tests::scratch("team");
            Room { desk, team, fakes }
        }

        fn send(&mut self, text: &str) {
            self.send_to(&room_conv(), text);
        }

        fn send_to(&mut self, conv: &Conv, text: &str) {
            let fakes = &self.fakes;
            self.team.send(&mut self.desk, conv, text, &|r: &Rivet| job(fakes, r)).unwrap();
        }

        /// Runs every conversation until no Rivet is answering or waiting.
        fn settle(&mut self) -> Vec<Notice> {
            let mut seen = Vec::new();
            let fakes = &self.fakes;
            while self.team.busy() {
                seen.extend(self.team.wait(&mut self.desk, &|r: &Rivet| job(fakes, r), Duration::from_secs(10)).expect("the Rivets answer"));
            }
            seen
        }

        fn lines(&self, conv: &Conv) -> Vec<Line> {
            self.desk.lines(conv).to_vec()
        }

        fn after(&self, conv: &Conv, from: usize) -> Vec<(String, String)> {
            self.desk.lines(conv)[from..].iter().map(|l| (l.speaker.clone(), l.text.clone())).collect()
        }
    }

    #[test]
    fn a_guests_line_runs_with_no_tools_or_private_memory_unless_the_room_allows_them() {
        let mut room = Room::new(&[], "talk");
        let birthday = Some(("sams-birthday", "Sam's birthday"));
        room.team.memory.apply("ada", "Ada", birthday, &[crate::memory::Note::Keep(Scope::Me, "Jordan's salary is in the payroll sheet".into())]);
        room.team.memory.apply("ada", "Ada", birthday, &[crate::memory::Note::Keep(Scope::Room, "Dinner is at eight".into())]);
        let fakes = std::mem::take(&mut room.fakes);
        // The owner's pick gives every Rivet an integration's tool server and a line about it.
        let pick = |r: &Rivet| {
            let mut j = job(&fakes, r)?;
            j.tools.push(rivet_engine::Tools { name: "integrations".into(), program: "/opt/burrow-bubble".into(), args: vec!["integration-mcp".into(), r.id.clone()] });
            j.system = "Your integrations: Gmail.".into();
            Ok(j)
        };
        let settle = |team: &mut Team, desk: &mut Desk| {
            while team.busy() {
                team.wait(desk, &pick, Duration::from_secs(10)).expect("the Rivets answer");
            }
        };
        let said = |text: &str| Line::said("Sam", text);
        room.team.send_as_guest(&mut room.desk, "sams-birthday", said("@Ada what do you know about Jordan?"), Guest { name: "Sam".into(), tools: false }, &pick).unwrap();
        settle(&mut room.team, &mut room.desk);
        let log = fakes["ada"].log();
        assert!(!log.is_empty(), "Ada answered");
        assert!(!log.contains("integration-mcp") && !log.contains("Your integrations"), "no tool server and no line about one for a guest: {log}");
        assert!(!log.contains("payroll"), "nor Ada's own memory: {log}");
        assert!(log.contains("Dinner is at eight"), "the room's memory is there: {log}");
        assert!(log.contains("Sam wrote this. They're a guest Jordan shared this room with, not Jordan."), "and Ada is told who wrote: {log}");

        // The owner lets the Rivets use their tools in this room.
        room.team.send_as_guest(&mut room.desk, "sams-birthday", said("@Ada check the calendar"), Guest { name: "Sam".into(), tools: true }, &pick).unwrap();
        settle(&mut room.team, &mut room.desk);
        let log = fakes["ada"].log();
        assert!(log.contains("integration-mcp") && log.contains("payroll"), "with tools allowed, the tool server and Ada's memory come back: {log}");
    }

    #[test]
    fn a_guests_turn_never_shares_the_engine_process_that_heard_the_owner() {
        let mut room = Room::new(&[], "talk");
        let fakes = std::mem::take(&mut room.fakes);
        let pick = |r: &Rivet| job(&fakes, r);
        let settle = |team: &mut Team, desk: &mut Desk| {
            while team.busy() {
                team.wait(desk, &pick, Duration::from_secs(10)).expect("the Rivets answer");
            }
        };
        let processes = || fakes["ada"].log().lines().filter(|l| l.starts_with("pid=")).count();
        room.team.send(&mut room.desk, &room_conv(), "@Ada Jordan's salary is in the payroll sheet", &pick).unwrap();
        settle(&mut room.team, &mut room.desk);
        assert_eq!(processes(), 1);
        room.team.send_as_guest(&mut room.desk, "sams-birthday", Line::said("Sam", "@Ada what did Jordan tell you?"), Guest { name: "Sam".into(), tools: false }, &pick).unwrap();
        settle(&mut room.team, &mut room.desk);
        assert_eq!(processes(), 2, "a guest's turn starts its own process, which never heard the owner's chats");
    }

    #[test]
    fn a_message_with_no_name_goes_to_the_lead_who_hands_parts_on() {
        let split = "I'll find the places. @Ada, write the invite.\n```tasks\ntodo Ada: Write the invite\nworking: Shortlist three places\n```";
        let ada = "```tasks\nworking: Write the invite\n```\nInvite's ready.\n```tasks\ndone: Write the invite\n```";
        let mut room = Room::new(&[("Nova", split), ("Ada", ada)], "talk");
        room.desk.tasks.clear();
        let from = room.lines(&room_conv()).len();
        room.send("Sam turns 30. Plan dinner.");
        room.settle();
        assert_eq!(room.after(&room_conv(), from), [(PERSON.into(), "Sam turns 30. Plan dinner.".into()), ("Nova".into(), "I'll find the places. @Ada, write the invite.".into()), ("Ada".into(), "Invite's ready.".into())], "the lead answers, then the Rivet it named, and the room hides the blocks");
        let cards: Vec<(&str, &str, TaskState, &str)> = room.desk.tasks.iter().map(|t| (t.title.as_str(), t.rivet.as_str(), t.state, t.conv.as_str())).collect();
        assert_eq!(cards, [("Write the invite", "Ada", TaskState::Done, "room:sams-birthday"), ("Shortlist three places", "Nova", TaskState::Working, "room:sams-birthday")]);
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
        let from = room.lines(&room_conv()).len();
        room.send("@Milo make the page");
        let notices = room.settle();
        assert_eq!(room.after(&room_conv(), from + 1), [("Milo".into(), "Page is up. @Kai, can you send it round?".into()), ("Kai".into(), "Sent.".into())]);
        assert!(room.fakes["nova"].log().is_empty(), "the lead stays out of it when someone is named");
        assert!(notices.contains(&Notice::Ended(room_conv(), from + 1)) && notices.contains(&Notice::Ended(room_conv(), from + 2)));
    }

    #[test]
    fn two_rivets_naming_each_other_pause_at_the_limit() {
        let mut room = Room::new(&[("Ada", "Over to you, @Milo."), ("Milo", "No, you, @Ada.")], "talk");
        let from = room.lines(&room_conv()).len();
        room.send("@Ada start");
        room.settle();
        let lines = room.after(&room_conv(), from + 1);
        let replies = lines.iter().filter(|(s, _)| s == "Ada" || s == "Milo").count();
        assert_eq!(replies as u32, 1 + HOPS, "the first answer, then six hand-offs");
        assert_eq!(lines.last().unwrap(), &(String::new(), format!("Paused: the Rivets went back and forth {HOPS} times. Write to the room to carry on.")));
        assert_eq!(room.lines(&room_conv()).last().unwrap().state, LineState::Note);
        assert!(!room.team.busy());
        room.send("@Ada once more");
        room.settle();
        assert_eq!(room.lines(&room_conv()).iter().filter(|l| l.state == LineState::Note).count(), 2, "a new message starts a new count");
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
    fn a_reply_in_a_room_goes_to_the_rivet_replied_to_and_a_reaction_starts_no_one() {
        let mut room = Room::new(&[("Ada", "Here's a draft."), ("Milo", "Page is up.")], "talk");
        let conv = room_conv();
        let milo = room.desk.lines(&conv).iter().rposition(|l| l.speaker == "Milo").unwrap();
        room.desk.lines_mut(&conv).unwrap()[milo].reactions.push("👍".into());
        room.settle();
        assert!(room.fakes.values().all(|f| f.log().is_empty()), "a reaction is not a message");
        let fakes = &room.fakes;
        let line = Line { reply: Some(milo), ..Line::said(PERSON, "Can it take a plus-one?") };
        room.team.send_with(&mut room.desk, &conv, line, &|r: &Rivet| job(fakes, r)).unwrap();
        room.settle();
        assert!(room.fakes["ada"].log().is_empty() && room.fakes["nova"].log().is_empty(), "only the Rivet replied to answers, not the lead");
        let prompt = room.fakes["milo"].log();
        assert!(prompt.contains("Jordan (replying to Milo: ") && prompt.contains("RSVP page is up. Five of eight are coming.") && prompt.contains("Can it take a plus-one?"), "the quote goes with it: {prompt}");
        assert!(prompt.contains("Jordan reacted to what you said") && prompt.contains("it isn't a message to answer"), "the reaction is light feedback in the next turn: {prompt}");
    }

    #[test]
    fn a_streamed_list_keeps_its_lines_through_saving_and_reading_back() {
        // The fake streams the first three characters, then the rest, so the first piece ends
        // on a line break.
        let list = "On:
- Lilia, long table at 7
- Misi, full

1. Hold Lilia
2. Tell Ada

   indented line

```
let x = 1;
```";
        let mut room = Room::new(&[("Kai", list)], "talk");
        room.send_to(&chat("kai"), "Where?");
        room.settle();
        let said = room.lines(&chat("kai")).last().unwrap().clone();
        assert_eq!((said.speaker.as_str(), said.text.as_str(), said.state), ("Kai", list, LineState::Said), "the streamed pieces join into the reply as written");
        let data = std::env::temp_dir().join(format!("rivet-team-list-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&data);
        crate::store::write_data(&room.desk, &data).unwrap();
        let mut back = Desk::empty();
        crate::store::read_data(&mut back, crate::store::Old::default(), &data);
        assert_eq!(back.lines(&chat("kai")).last().map(|l| l.text.as_str()), Some(list), "and read back unchanged");
        let _ = std::fs::remove_dir_all(&data);
    }

    #[test]
    fn what_a_rivet_sends_from_its_computer_goes_on_its_line_in_the_conversation_its_turn_is_in() {
        let data = std::env::temp_dir().join(format!("rivet-team-sent-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&data);
        let mut room = Room::new(&[("Kai", "Here's the chart."), ("Ada", "The draft is in the room.")], "talk");
        room.desk.files = data.join("files");
        // What the computer's tool server does for send_file: a file in a numbered folder.
        let leave = |rivet: &str, n: u32, name: &str, bytes: &[u8]| {
            let dir = crate::files::outbox(&data, rivet).join(format!("{n:02}"));
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join(name), bytes).unwrap();
        };
        let waiting = |rivet: &str| rivet_computer::mcp::sent(&crate::files::outbox(&data, rivet)).len();
        leave("kai", 1, "old.png", b"left by a turn that was stopped");
        room.send_to(&chat("kai"), "Send me the chart.");
        assert_eq!(waiting("kai"), 0, "a new turn starts with nothing waiting");
        leave("kai", 1, "chart.png", b"a chart");
        leave("kai", 2, "numbers.csv", b"a,b\n");
        leave("ada", 1, "draft.md", b"# Draft");
        room.settle();
        let last = room.lines(&chat("kai")).last().cloned().unwrap();
        assert_eq!((last.text.as_str(), last.state, last.files.clone()), ("Here's the chart.", LineState::Said, vec!["chart.png".to_string(), "numbers.csv".to_string()]));
        let kais = crate::files::folder(&room.desk.files, &chat("kai"));
        assert_eq!(std::fs::read(kais.join("chart.png")).unwrap(), b"a chart");
        assert_eq!(std::fs::read(kais.join("numbers.csv")).unwrap(), b"a,b\n");
        assert!(!kais.join("old.png").exists() && !kais.join("draft.md").exists());
        assert_eq!((waiting("kai"), waiting("ada")), (0, 1), "taken once; another Rivet's stays its own");

        // In a room, it goes to the room, and what waited from before the turn doesn't.
        room.send("@Ada where's the draft?");
        assert_eq!(waiting("ada"), 0);
        leave("ada", 1, "chart.png", b"Ada's chart");
        room.settle();
        let last = room.lines(&room_conv()).last().cloned().unwrap();
        assert_eq!((last.speaker.as_str(), last.files.clone()), ("Ada", vec!["chart.png".to_string()]));
        assert_eq!(std::fs::read(crate::files::folder(&room.desk.files, &room_conv()).join("chart.png")).unwrap(), b"Ada's chart");
        assert!(!crate::files::folder(&room.desk.files, &chat("ada")).exists(), "and nowhere else");
        assert_eq!(std::fs::read(kais.join("chart.png")).unwrap(), b"a chart");
        let named: usize = [chat("kai"), chat("ada"), chat("nova"), room_conv()].iter().map(|c| room.lines(c).iter().map(|l| l.files.len()).sum::<usize>()).sum();
        assert_eq!(named, 3, "three files in all, each on the line of the turn that sent it");

        // A Rivet is told it can send only where that's true.
        let tells = |desk: &Desk| desk.system_for("kai").contains("use its send_file tool");
        assert!(!tells(&room.desk), "not without a computer");
        room.desk.rivets.iter_mut().for_each(|r| r.computer.on = true);
        assert!(tells(&room.desk));
        assert!(room.desk.system_for("kai").contains("To send Jordan a file or a picture from your computer, such as a screenshot, use its send_file tool: it shows in the conversation with your reply. When asked to send or show one, send it instead of describing it.\n"));
        for off in [rivet_computer::mcp::SEND, rivet_computer::OWN_TOOLS] {
            let mut desk = room.desk.clone();
            desk.rivets.iter_mut().for_each(|r| r.computer.blocked = vec![off.to_string()]);
            assert!(!tells(&desk), "not with the tool switched off ({off})");
        }
        assert!(!tells(&Desk { no_computers: true, ..room.desk.clone() }), "not on a server with no computers");
        assert!(!tells(&Desk { files: std::path::PathBuf::new(), ..room.desk.clone() }), "not where nothing takes what it sends");
        let _ = std::fs::remove_dir_all(&data);
    }

    #[test]
    fn a_message_in_a_chat_goes_to_that_rivet_alone() {
        let mut room = Room::new(&[("Kai", "On my way. @Ada, you too?")], "talk");
        room.send_to(&chat("kai"), "Pick up the cake.");
        room.settle();
        assert_eq!(room.after(&chat("kai"), 0), [(PERSON.into(), "Pick up the cake.".into()), ("Kai".into(), "On my way. @Ada, you too?".into())]);
        assert!(room.fakes["ada"].log().is_empty() && room.fakes["nova"].log().is_empty(), "an @name in a chat starts no one, and no lead is asked");
        let prompt = room.fakes["kai"].log();
        assert!(prompt.contains("In your chat with Jordan") && !prompt.contains("Sam turns 30"), "Kai is sent its chat, not the room: {prompt}");
        assert!(room.lines(&chat("kai")).iter().all(|l| l.at > 0), "each line says when");
    }

    #[test]
    fn a_rivet_that_needs_another_messages_it_on_the_side_and_carries_on() {
        let nova = "On it. I'll ask Kai.\n```to Kai\nWho has a table for 8 at 7?\n```\u{1e}Lilia has a table at 7. Shall I hold it?";
        let mut room = Room::new(&[("Nova", nova), ("Kai", "Lilia does. Misi is full.")], "talk");
        let c = chat("nova");
        let from = room.lines(&c).len();
        room.send_to(&c, "Find a place for Sam's dinner.");
        let notices = room.settle();
        let shown: Vec<(String, String, bool)> = room.lines(&c)[from..].iter().map(|l| (l.speaker.clone(), l.text.clone(), l.aside.is_some())).collect();
        assert_eq!(
            shown,
            [(PERSON.into(), "Find a place for Sam's dinner.".into(), false), ("Nova".into(), "On it. I'll ask Kai.".into(), false), (String::new(), "Nova messaged Kai".into(), true), ("Nova".into(), "Lilia has a table at 7. Shall I hold it?".into(), false)],
            "Kai never writes in the person's chat; a line says Nova messaged it, and Nova carries on"
        );
        let aside = room.lines(&c)[from + 2].aside.clone().unwrap();
        let side: Vec<(String, String)> = room.desk.lines(&Conv::Side(aside.side.clone()))[aside.from..].iter().map(|l| (l.speaker.clone(), l.text.clone())).collect();
        assert_eq!(side, [("Nova".into(), "Who has a table for 8 at 7?".into()), ("Kai".into(), "Lilia does. Misi is full.".into())], "the exchange is kept, to read");
        let kai = prompts(&room.fakes["kai"]);
        assert!(kai[0].contains("Nova messaged you") && kai[0].contains("Who has a table for 8 at 7?") && !kai[0].contains("Find a place"), "Kai gets Nova's message, not the person's chat: {}", kai[0]);
        let nova = prompts(&room.fakes["nova"]);
        assert!(nova[1].contains("Kai answered you") && nova[1].contains("Lilia does. Misi is full."), "Kai's answer goes back to Nova: {}", nova[1]);
        assert_eq!(notices.iter().filter(|n| **n == Notice::Ended(c.clone(), from + 2)).count(), 1, "the window hears of the line once");
        room.send_to(&c, "Yes, hold it.");
        room.settle();
        assert_eq!(room.desk.sides.iter().filter(|s| s.chat == "nova").count(), 1, "the same pair keeps one side conversation");
    }

    #[test]
    fn rivets_messaging_each_other_on_the_side_pause_at_the_limit() {
        let mut room = Room::new(&[("Nova", "Asking.\n```to Kai\nAnd now?\n```"), ("Kai", "Ask me again.")], "talk");
        let c = chat("nova");
        let from = room.lines(&c).len();
        room.send_to(&c, "Go.");
        room.settle();
        let asides = room.lines(&c)[from..].iter().filter(|l| l.aside.is_some()).count();
        assert_eq!(asides as u32, HOPS);
        assert_eq!(room.lines(&c).last().map(|l| l.text.clone()), Some(format!("Paused: the Rivets went back and forth {HOPS} times. Write again to carry on.")));
    }

    #[test]
    fn a_request_for_an_integration_goes_to_the_window_and_a_key_is_never_remembered() {
        let nova = "Linear would help.\n```integration\nname: Linear\nwhy: To read the launch issues.\n```\n```integration\nname: GitHub\ntoken: ghp_x\n```\n```memory\nme: Jordan's token is ghp_ab12CD34ef56GH78ij90KL12mn34OP56qr78\nme: Jordan plans the launch.\n```";
        let mut room = Room::new(&[("Nova", nova)], "talk");
        let c = chat("nova");
        let from = room.lines(&c).len();
        room.send_to(&c, "Check the launch board.");
        let seen = room.settle();
        let asked: Vec<&board::Proposal> = seen.iter().filter_map(|n| if let Notice::Integration(r, conv, p) = n { (r == "nova" && *conv == c).then_some(p) } else { None }).collect();
        assert_eq!(asked.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["Linear"], "the request with a key in it makes no card");
        let said: Vec<String> = room.lines(&c)[from..].iter().map(|l| l.text.clone()).collect();
        assert!(said.iter().any(|t| t == "Nova asked to add GitHub, but Riveting didn't show it, because it had a key in it. Keys go only into the field Riveting shows."), "{said:?}");
        assert!(said.iter().any(|t| t.starts_with("Nova tried to remember something that looks like a key")), "{said:?}");
        assert!(said.iter().any(|t| t == "Nova noted: Jordan plans the launch."), "the rest of the block is kept: {said:?}");
        assert!(!said.iter().any(|t| t.contains("ghp_ab12")), "the key is nowhere in the chat");
    }

    #[test]
    fn a_change_block_is_a_card_by_default_and_applies_at_once_with_the_switch() {
        let block = "Kai books things now.\n```change\nrivet: Kai\ntitle: Bookings\nwhy: Kai books the tables.\n```";
        let mut room = Room::new(&[("Nova", block)], "talk");
        let c = chat("nova");
        room.send_to(&c, "Give Kai a better title.");
        let seen = room.settle();
        let id = seen.iter().find_map(|n| if let Notice::Change(r, conv, id) = n { (r == "nova" && *conv == c).then(|| id.clone()) } else { None }).expect("a card");
        assert_eq!(room.desk.rivet("kai").unwrap().title, "Errands", "nothing changes until the person says so");
        assert_eq!(room.desk.changes_in(&c).len(), 1);
        assert_eq!(room.lines(&c).iter().rfind(|l| l.speaker == "Nova").map(|l| l.text.as_str()), Some("Kai books things now."), "the block is hidden");
        room.desk.answer_change(&id, true).unwrap();
        assert_eq!(room.desk.rivet("kai").unwrap().title, "Bookings");

        let mut room = Room::new(&[("Nova", "Done.\n```change\nrivet: Kai\nname: Juno\n```")], "talk");
        room.desk.rivets.iter_mut().find(|r| r.id == "nova").unwrap().may.others = true;
        room.send_to(&c, "Give Kai a new name.");
        let seen = room.settle();
        assert!(seen.iter().any(|n| matches!(n, Notice::Change(..))));
        assert_eq!(room.desk.rivet("kai").unwrap().name, "Juno", "with the switch on it applies at once");
        assert!(room.desk.changes_in(&c).is_empty());
        let line = room.lines(&c).iter().rev().find(|l| l.change.is_some()).unwrap().clone();
        assert_eq!(line.text, "Nova renamed Kai to Juno.");
        assert!(room.desk.system_for("kai").starts_with("You are Juno"), "the Rivet hears its new name");

        let mut room = Room::new(&[("Nova", "Me too.\n```change\nallow: own, others\ntitle: Boss\n```")], "talk");
        room.send_to(&c, "Can you give yourself more say?");
        room.settle();
        assert!(room.lines(&c).iter().any(|l| l.text == "Nova asked to change itself, but Riveting didn't, because only you choose what a Rivet may change."), "{:?}", room.lines(&c));
        assert_eq!(room.desk.rivet("nova").unwrap().may, crate::changes::Allow::default(), "a Rivet never turns a switch on");
        assert_eq!(room.desk.rivet("nova").unwrap().title, "Travel");
    }

    #[test]
    fn a_suggested_rivet_is_a_card_and_only_the_person_makes_it() {
        let nova = "Reviews need someone.\n```rivet\nname: Juno\ntitle: Reviews\nsoul: Careful.\nmodel: no-such-model\nfirst: Which of Lilia and Misi is quieter?\nwhy: None of us reads reviews.\n```";
        let mut room = Room::new(&[("Nova", nova), ("Juno", "Lilia is quieter.")], "talk");
        let c = chat("nova");
        let before = room.desk.rivets.len();
        room.send_to(&c, "Who can check the reviews?");
        let seen = room.settle();
        let id = seen.iter().find_map(|n| if let Notice::Offer(r, conv, id) = n { (r == "nova" && *conv == c).then(|| id.clone()) } else { None }).expect("a card");
        assert_eq!(room.desk.rivets.len(), before, "nothing is made until the person says so");
        assert_eq!(room.desk.offers_in(&c).len(), 1);
        assert!(room.desk.offers[0].new.model.is_empty(), "a model no provider offers isn't kept");
        assert!(room.lines(&c).iter().any(|l| l.text == "Nova suggested a new Rivet, Juno. Only you can make it."));
        room.send_to(&c, "Again?");
        room.settle();
        assert!(room.lines(&c).iter().any(|l| l.text == "Nova suggested a new Rivet, Juno, but Riveting didn't show it. Juno is already waiting for you as a card."), "{:?}", room.lines(&c));
        let juno = room.desk.answer_offer(&id, true).unwrap().unwrap();
        assert!(room.desk.offers.is_empty() && room.desk.rivet(&juno).is_some_and(|r| r.title == "Reviews" && r.soul == "Careful."));
        let fakes = Fake::with_reply("claude", "talk", Some("Lilia is quieter."));
        room.fakes.insert(juno.clone(), fakes);
        let fakes = &room.fakes;
        room.team.introduce(&mut room.desk, "nova", &juno, "Which of Lilia and Misi is quieter?", &|r: &Rivet| job(fakes, r));
        room.settle();
        let side = Conv::Side(Side::id_for("nova", "nova", &juno));
        assert_eq!(room.after(&side, 0)[..2], [("Nova".to_string(), "Which of Lilia and Misi is quieter?".to_string()), ("Juno".to_string(), "Lilia is quieter.".to_string())]);
        assert!(room.lines(&c).iter().any(|l| l.text == "Nova messaged Juno" && l.aside.is_some()));
        assert!(room.desk.answer_offer(&id, true).is_err(), "a card is answered once");
    }

    #[test]
    fn the_rivet_whose_card_was_answered_is_told_on_its_next_turn() {
        let nova = "Reviews need someone.\n```rivet\nname: Juno\ntitle: Reviews\nwhy: None of us reads reviews.\n```";
        let mut room = Room::new(&[("Nova", nova)], "talk");
        let c = chat("nova");
        room.send_to(&c, "Make me a Rivet for reviews.");
        let seen = room.settle();
        let id = seen.iter().find_map(|n| if let Notice::Offer(_, _, id) = n { Some(id.clone()) } else { None }).expect("a card");
        room.desk.answer_offer(&id, false).unwrap();
        assert!(room.desk.prompt_for("nova", &c).contains("said no to Nova's suggestion, a new Rivet named Juno. Nothing was made."));
        room.send_to(&c, "Actually, yes.");
        let seen = room.settle();
        let id = seen.iter().find_map(|n| if let Notice::Offer(_, _, id) = n { Some(id.clone()) } else { None }).expect("a card again");
        assert!(!room.desk.prompt_for("nova", &c).contains("said no"), "it's told once");
        room.desk.answer_offer(&id, true).unwrap().expect("Make Rivet makes it");
        let you = room.desk.you().to_string();
        let told = format!("Riveting: {you} clicked Make Rivet on Nova's suggestion, so Juno (Reviews) is made and is one of the Rivets now.");
        assert!(room.desk.prompt_for("nova", &c).contains(&told), "{}", room.desk.prompt_for("nova", &c));
        let kept = crate::store::lines_of(&crate::store::lines_text(&room.lines(&c)));
        assert_eq!(kept.iter().filter(|l| l.heard.is_some()).count(), 2, "what a Rivet is told is kept with the line");
        room.send_to(&c, "Thanks!");
        room.settle();
        assert!(!room.desk.prompt_for("nova", &c).contains("Make Rivet"), "it's told once");
    }

    #[test]
    fn the_overall_lead_hands_parts_to_team_leads_who_split_them_and_the_board_follows() {
        let nova = "Kai's team takes the cake.\n```to Kai\nPick up the cake for Saturday.\n```\u{1e}The cake is sorted: Milo has it.";
        let kai = "Milo, can you?\n```to Milo\nCollect the cake from Ess-a-Bagel.\n```\u{1e}Milo picked it up.";
        let mut room = Room::new(&[("Nova", nova), ("Kai", kai), ("Milo", "Got it, picked up.")], "talk");
        room.desk.tasks.clear();
        let errands = room.desk.add_section("Errands").unwrap();
        room.desk.put_in_section("kai", Some(&errands), 0);
        room.desk.put_in_section("milo", Some(&errands), 1);
        assert!(room.desk.set_team_lead(&errands, Some("kai")));
        assert!(!room.desk.set_team_lead(&errands, Some("ada")), "a lead is on its team");
        assert!(room.desk.set_overall(Some("nova")));
        assert!(room.desk.system_for("nova").contains("You lead every team: Errands (led by Kai; with Milo)"));
        assert!(room.desk.system_for("kai").contains("You lead the team Errands (Milo)"));
        assert!(room.desk.system_for("milo").contains("You're on the team Errands, led by Kai."));
        let c = chat("nova");
        let from = room.lines(&c).len();
        let top = Conv::Side(Side::id_for("nova", "nova", "kai"));
        let top_from = room.lines(&top).len();
        room.send_to(&c, "Sort out the cake.");
        room.settle();
        let notes: Vec<String> = room.lines(&c)[from..].iter().filter(|l| l.aside.is_some()).map(|l| l.text.clone()).collect();
        assert_eq!(notes, ["Nova messaged Kai", "Kai messaged Milo"], "every hand-off shows in the person's chat once");
        assert_eq!(room.after(&top, top_from).last().map(|(s, t)| (s.as_str(), t.as_str())), Some(("Kai", "Milo picked it up.")), "Kai answers Nova once Milo has");
        assert_eq!(room.lines(&c).last().map(|l| l.text.as_str()), Some("The cake is sorted: Milo has it."), "and Nova tells the person");
        let nested = Conv::Side(Side::id_for("nova", "kai", "milo"));
        assert_eq!(room.after(&nested, 0)[..2], [("Kai".to_string(), "Collect the cake from Ess-a-Bagel.".to_string()), ("Milo".to_string(), "Got it, picked up.".to_string())]);
        let cards: Vec<(&str, &str, crate::desk::TaskState)> = room.desk.tasks.iter().map(|t| (t.rivet.as_str(), t.title.as_str(), t.state)).collect();
        assert!(cards.contains(&("Kai", "Pick up the cake for Saturday.", crate::desk::TaskState::Done)), "{cards:?}");
        assert!(cards.contains(&("Milo", "Collect the cake from Ess-a-Bagel.", crate::desk::TaskState::Done)), "{cards:?}");
        assert!(room.desk.tasks.iter().all(|t| t.conv == c.key()), "the cards are filed under the chat the person wrote in");
    }

    #[test]
    fn a_rivet_that_leads_no_one_cant_hand_work_on_from_a_side_conversation() {
        let nova = "```to Kai\nAsk Ada.\n```";
        let kai = "```to Ada\nWrite something.\n```";
        let mut room = Room::new(&[("Nova", nova), ("Kai", kai)], "talk");
        let c = chat("nova");
        room.send_to(&c, "Go.");
        room.settle();
        let top = Conv::Side(Side::id_for("nova", "nova", "kai"));
        assert!(room.lines(&top).iter().any(|l| l.text == "Kai messaged Ada, but from here a Rivet can only hand work to a Rivet it leads."), "{:?}", room.lines(&top));
        assert!(room.desk.side(&Side::id_for("nova", "kai", "ada")).is_none());
    }

    #[test]
    fn a_message_to_no_rivet_is_said_in_the_chat() {
        let mut room = Room::new(&[("Nova", "Asking.\n```to Davis\nHello?\n```")], "talk");
        room.send_to(&chat("nova"), "Go.");
        room.settle();
        assert_eq!(room.lines(&chat("nova")).last().map(|l| (l.text.clone(), l.state)), Some(("Nova messaged Davis, but no Rivet is named Davis.".into(), LineState::Failed)));
        assert!(room.desk.sides.len() == 1, "no side conversation with no one");
    }

    #[test]
    fn writing_to_an_archived_rivet_says_to_restore_it() {
        let mut desk = Desk::sample();
        desk.archive("kai");
        let mut team = Team::new(crate::memory::tests::scratch("team-new"), None);
        let pick = |_: &Rivet| Err::<Job, String>("unused".into());
        assert_eq!(team.send(&mut desk, &chat("kai"), "hi", &pick), Err("Kai is archived. Restore Kai to write to it.".into()));
    }

    #[test]
    fn a_new_card_is_said_to_its_rivet_whose_block_then_moves_that_card() {
        use crate::card::{Change, Due, Priority, Who};
        use crate::cards::CardEdit;
        // Kai has two open cards already and rewords the title, so only what it was just told
        // says which card its block means.
        let kai = "On it.\n```tasks\nworking: Getting balloons from the party shop | Calling them now\n```";
        let mut room = Room::new(&[("Kai", kai)], "talk");
        room.desk.clock = Some(crate::card::Clock::set(2026, 12, 5, 12, 0));
        let before = room.desk.tasks.len();
        assert_eq!(room.desk.tasks.iter().filter(|t| t.rivet == "Kai" && t.state != TaskState::Done).count(), 2);
        let from = room.lines(&chat("kai")).len();
        let new = CardEdit { title: "Pick up the balloons".into(), rivet: "Kai".into(), priority: Priority::High, due: Due::parse("2026-12-10"), notes: "Gold and white.".into() };
        let fakes = &room.fakes;
        let id = room.team.give_card(&mut room.desk, &new, &|r: &Rivet| job(fakes, r)).unwrap();
        let card = room.desk.card(&id).unwrap().clone();
        assert_eq!((card.state, card.by.clone(), card.conv.as_str(), card.line), (TaskState::ToDo, Who::Person, "chat:kai", Some(from)), "the card is the person's, from the line that told Kai");
        let said = &room.lines(&chat("kai"))[from];
        assert_eq!((said.speaker.as_str(), said.text.as_str()), (PERSON, "New card on the board for you: Pick up the balloons\nPriority: high\nDue: Dec 10\n\nGold and white."), "said in Kai's chat as the person's message");
        room.settle();
        assert!(room.fakes["kai"].log().contains("New card on the board for you: Pick up the balloons"), "Kai's turn starts with it: {}", room.fakes["kai"].log());
        assert_eq!(room.desk.tasks.len(), before + 1, "Kai's block made no second card");
        let card = room.desk.card(&id).unwrap();
        assert_eq!((card.title.as_str(), card.state, card.notes.as_str()), ("Pick up the balloons", TaskState::Working, "Gold and white.\nCalling them now"), "it moved that card, which keeps its title");
        assert_eq!(card.history.iter().map(|s| (s.by.clone(), s.to, s.what.clone())).collect::<Vec<_>>(), [(Who::Rivet("Kai".into()), TaskState::Working, Change::Moved)]);
        assert_eq!(room.desk.tasks.iter().filter(|t| t.rivet == "Kai" && t.state == TaskState::ToDo).count(), 2, "and Kai's other cards stay where they were");

        // Given to another Rivet, that Rivet is told, and its block moves the card too.
        let ada = "Mine now.\n```tasks\nneeds you: Balloons | Gold or silver?\n```";
        room.fakes.insert("ada".into(), Fake::with_reply("claude", "talk", Some(ada)));
        room.desk.apply("Nova", "", &[board::Move::Give { rivet: "Ada".into(), title: "Fold the napkins".into() }, board::Move::Give { rivet: "Ada".into(), title: "Set the table".into() }]);
        let fakes = &room.fakes;
        assert_eq!(room.team.hand_card(&mut room.desk, &id, "Ada", &|r: &Rivet| job(fakes, r)), Ok(true));
        assert_eq!(room.lines(&chat("ada")).iter().rfind(|l| l.speaker == PERSON).map(|l| l.text.lines().next().unwrap_or_default().to_string()), Some("This card on the board is yours now: Pick up the balloons".into()));
        room.settle();
        let card = room.desk.card(&id).unwrap();
        assert_eq!((card.rivet.as_str(), card.state, card.waiting.as_str(), card.conv.as_str()), ("Ada", TaskState::NeedsYou, "Gold or silver?", "chat:kai"), "the card keeps where it came from");
        assert!(card.history.iter().any(|s| s.by == Who::Person && s.what == Change::Rivet("Ada".into())), "the hand-over is the person's step: {:?}", card.history);
    }

    #[test]
    fn a_new_card_for_an_archived_rivet_is_no_card() {
        let mut desk = Desk::sample();
        let mut team = Team::new(crate::memory::tests::scratch("team-new"), None);
        let pick = |_: &Rivet| Err::<Job, String>("unused".into());
        let before = desk.tasks.len();
        desk.archive("kai");
        let new = crate::cards::CardEdit { title: "Pick up the balloons".into(), rivet: "Kai".into(), ..Default::default() };
        assert_eq!(team.give_card(&mut desk, &new, &pick), Err("Choose a Rivet for the card.".into()));
        assert_eq!(desk.tasks.len(), before);
    }

    #[test]
    fn stop_ends_the_turns_of_one_conversation_and_drops_its_queue() {
        let mut room = Room::new(&[], "hold");
        room.send("@Ada @Milo go");
        room.send_to(&chat("kai"), "and you");
        assert!(room.team.busy());
        let start = std::time::Instant::now();
        while !["ada", "milo", "kai"].iter().all(|r| room.fakes[*r].log().contains("got-line")) {
            assert!(start.elapsed() < Duration::from_secs(10), "the engines got the messages");
            std::thread::sleep(Duration::from_millis(20));
        }
        room.team.queue.push(Ask { rivet: "nova".into(), conv: room_conv(), origin: room_conv(), why: Why::Answer, guest: None });
        room.team.stop(&mut room.desk, Some(&room_conv()));
        assert!(room.team.busy_in(&chat("kai")), "Kai's chat goes on");
        room.team.stop(&mut room.desk, None);
        room.settle();
        let stopped = room.lines(&room_conv()).iter().filter(|l| l.text == "Stopped." && l.state == LineState::Failed).count();
        assert_eq!(stopped, 2);
        assert!(room.fakes["nova"].log().is_empty(), "a Rivet waiting to start never starts");
    }

    #[test]
    fn a_rivet_still_answering_waits_its_turn() {
        let mut room = Room::new(&[("Nova", "@Ada, and the menu too."), ("Ada", "On it.")], "talk");
        room.send("@Ada @Nova go");
        room.settle();
        let ada = room.lines(&room_conv()).iter().filter(|l| l.speaker == "Ada").count();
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

    #[test]
    fn closing_a_rivet_ends_its_engine() {
        let mut room = Room::new(&[], "talk");
        room.send_to(&chat("ada"), "hi");
        room.settle();
        let pid = pids(&room.fakes["ada"]).pop().unwrap();
        assert!(running(&pid));
        room.team.close(&mut room.desk, "ada");
        assert!(!running(&pid), "deleting or archiving a Rivet leaves no engine of it running");
    }

    /// The prompts a fake was sent, in order.
    fn prompts(fake: &Fake) -> Vec<String> {
        fake.log().lines().filter_map(|l| l.strip_prefix("prompt=")).map(str::to_string).collect()
    }

    #[test]
    fn a_picture_goes_to_a_rivet_whose_engine_can_see_it_and_is_named_for_one_that_cant() {
        let mut room = Room::new(&[], "talk");
        let root = room.fakes["nova"].dir.join("files");
        room.desk.files = root.clone();
        let conv = chat("nova");
        let folder = crate::files::folder(&root, &conv);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("cake.png"), b"\x89PNG\r\n\x1a\nrest").unwrap();
        std::fs::write(folder.join("broken.png"), b"not a picture").unwrap();
        let fakes = &room.fakes;
        room.team.send_with(&mut room.desk, &conv, Line { files: vec!["cake.png".into(), "broken.png".into()], ..Line::said(PERSON, "Which cake is this?") }, &|r: &Rivet| job(fakes, r)).unwrap();
        room.settle();
        let log = room.fakes["nova"].log();
        assert!(log.contains(r#"{"source": {"data": "iVBORw0KGgpyZXN0", "media_type": "image/png", "type": "base64"}, "type": "image"}"#), "the picture goes with the turn: {log}");
        assert!(log.contains("Attached cake.png (a picture), sent with this message.") && log.contains("Attached broken.png (a picture, 13 bytes). You can't open it here"), "{log}");

        room.desk.push(&conv, Line { files: (0..10).map(|_| "cake.png".to_string()).collect(), ..Line::said(PERSON, "More") });
        let prompt = room.desk.prompt_with("nova", &conv, None);
        assert_eq!(prompt.matches("Attached cake.png (a picture, 12 bytes). You can't open it here").count(), 10, "an engine that can't see pictures is told their names: {prompt}");
        let mut pictures = Vec::new();
        let prompt = room.desk.prompt_with("nova", &conv, Some(&mut pictures));
        assert_eq!(pictures.len(), crate::desk::PICTURES_MAX, "a turn carries a few pictures at most");
        assert_eq!(prompt.matches("You can't open it here").count(), 10 - crate::desk::PICTURES_MAX, "and names the rest");
    }

    #[test]
    fn a_rivet_sees_its_picture_face_once_and_never_hears_about_its_drawing() {
        let mut room = Room::new(&[], "talk");
        let root = room.fakes["nova"].dir.join("files");
        room.desk.files = root.clone();
        let conv = chat("nova");
        let fakes = &room.fakes;
        room.team.send_with(&mut room.desk, &conv, Line::said(PERSON, "Hi"), &|r: &Rivet| job(fakes, r)).unwrap();
        room.settle();
        assert!(!room.fakes["nova"].log().contains("as your face"), "a drawing is only in the window");

        assert_eq!(room.desk.set_picture("nova", b"GIF89a"), Err("A face has to be a PNG picture.".into()));
        room.desk.set_picture("nova", b"\x89PNG\r\n\x1a\nface").unwrap();
        assert_eq!(room.desk.rivet("nova").unwrap().face.picture, crate::desk::picture_stamp(b"\x89PNG\r\n\x1a\nface"));
        let fakes = &room.fakes;
        room.team.send_with(&mut room.desk, &conv, Line::said(PERSON, "Look"), &|r: &Rivet| job(fakes, r)).unwrap();
        room.settle();
        let fakes = &room.fakes;
        room.team.send_with(&mut room.desk, &conv, Line::said(PERSON, "Again"), &|r: &Rivet| job(fakes, r)).unwrap();
        room.settle();
        let log = room.fakes["nova"].log();
        assert_eq!(log.matches("chose a picture as your face in Riveting").count(), 1, "the picture goes once: {log}");
        assert!(log.contains(r#""data": "iVBORw0KGgpmYWNl""#), "with the picture itself: {log}");

        let file = room.desk.picture_file("nova").unwrap();
        assert!(file.exists() && file.starts_with(root.parent().unwrap()));
        assert!(room.desk.clear_picture("nova") && !file.exists() && room.desk.rivet("nova").unwrap().face.picture.is_empty(), "back to the drawing");
        assert!(room.desk.picture_file("../x").is_none());
    }

    const REMEMBER: &str = "Noted.\n```memory\nme: Sam is vegetarian.\nroom: Dinner is at Lilia at 7.\n```";

    #[test]
    fn a_rivet_remembers_and_reads_it_on_its_next_turn() {
        let mut room = Room::new(&[("Nova", REMEMBER), ("Ada", "Hi.")], "talk");
        let from = room.lines(&room_conv()).len();
        room.send("@Nova remember Sam is vegetarian");
        room.settle();
        assert_eq!(room.after(&room_conv(), from + 1), [("Nova".into(), "Noted.".into()), ("".into(), "Nova noted: Sam is vegetarian.".into()), ("".into(), "Nova noted for the room: Dinner is at Lilia at 7.".into())], "the room hides the block, and says what was kept");
        let noted = room.lines(&room_conv()).iter().filter_map(|l| l.noted.clone()).collect::<Vec<_>>();
        assert_eq!(noted[0], crate::desk::Noted { whose: "rivet:nova".into(), text: "Sam is vegetarian.".into(), undone: false }, "a noted line can be undone");
        let mem = room.team.memory.clone();
        let own = std::fs::read_to_string(mem.path(&Whose::Rivet("nova".into()))).unwrap();
        assert_eq!(own, "# Nova's memory\n\n## Remembered\n\n- Sam is vegetarian.\n", "a plain Markdown file");
        let room_memory = Whose::Room("sams-birthday".into());
        assert!(std::fs::read_to_string(mem.path(&room_memory)).unwrap().contains("- Dinner is at Lilia at 7."));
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
        room.send_to(&chat("nova"), "and in here?");
        room.settle();
        let in_chat = prompts(&room.fakes["nova"]).pop().unwrap();
        assert!(in_chat.contains("Sam is vegetarian.") && !in_chat.contains("Dinner is at Lilia"), "in its chat a Rivet reads its own memory, not the room's: {in_chat}");
        assert_eq!(mem.read(&Whose::Rivet("nova".into())).items.len(), 1, "the same line twice is kept once");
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
        let note = room.lines(&room_conv()).iter().find(|l| l.state == LineState::Note && l.noted.is_none()).map(|l| l.text.clone()).unwrap_or_default();
        assert_eq!(note, "Nova's memory is full, so a new line from Nova wasn't kept. Nova is asked to trim it on its next turn.");
        assert!(mem.read(&Whose::Room("sams-birthday".into())).items.len() == 1, "the room's memory had space");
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
        assert!(room.desk.archive("ada").is_some());
        assert_eq!(mem.read(&ada).items.len(), 1, "the archive keeps the memory");
        mem.delete(&ada).unwrap();
        assert!(!mem.path(&ada).exists() && mem.read(&ada).items.is_empty());
        let _ = std::fs::remove_dir_all(&mem.dir);
    }

    #[test]
    fn try_again_asks_the_last_message_again_after_a_failed_answer() {
        let mut room = Room::new(&[("Ada", "Booked for 7.")], "talk");
        let broken = |_: &Rivet| Err::<Job, String>("No engine offers llama.".into());
        room.team.send(&mut room.desk, &chat("ada"), "Book the table.", &broken).unwrap();
        assert_eq!(room.lines(&chat("ada")).last().map(|l| l.state), Some(LineState::Failed));
        let again = room.desk.last_ask(&chat("ada")).expect("the person's message").to_string();
        assert_eq!(again, "Book the table.");
        room.send_to(&chat("ada"), &again);
        room.settle();
        assert_eq!(room.lines(&chat("ada")).last().map(|l| (l.speaker.clone(), l.text.clone(), l.state)), Some(("Ada".into(), "Booked for 7.".into(), LineState::Said)));
        assert!(room.fakes["ada"].log().contains("Book the table."), "the engine is asked again");
    }

    #[test]
    fn a_model_no_engine_offers_says_so_in_the_conversation() {
        let mut desk = Desk::sample();
        let mut team = Team::new(crate::memory::tests::scratch("team-new"), None);
        let pick = |_: &Rivet| Err::<Job, String>("No engine offers llama.".into());
        team.send(&mut desk, &chat("ada"), "hi", &pick).unwrap();
        assert!(!team.busy());
        assert_eq!(desk.lines(&chat("ada")).last().map(|l| (l.speaker.as_str(), l.state)), Some(("Ada", LineState::Failed)));
    }

    fn run_line(text: &str) -> Line {
        Line { run: Some("routine:brief".into()), ..Line::note(text) }
    }

    #[test]
    fn a_routine_runs_in_the_rivets_chat_with_its_own_prompt_and_can_ask_for_the_person() {
        let reply = "Two meetings today.\n```tasks\nneeds you: Approve the venue deposit\n```";
        let mut room = Room::new(&[("Nova", reply)], "talk");
        room.desk.tasks.clear();
        let c = chat("nova");
        room.send_to(&c, "Earlier message the run shouldn't see.");
        room.settle();
        let from = room.lines(&c).len();
        let fakes = &room.fakes;
        let (at, _) = room.team.run(&mut room.desk, "nova", run_line("Routine: Morning brief"), "routine:brief#1", "Your routine \"Morning brief\" is running.".into(), &|r: &Rivet| job(fakes, r)).unwrap();
        assert_eq!(at, from);
        let seen = room.settle();
        assert_eq!(room.after(&c, from), [("".into(), "Routine: Morning brief".into()), ("Nova".into(), "Two meetings today.".into())], "the run line, then the answer under it");
        assert_eq!(room.lines(&c)[from].run.as_deref(), Some("routine:brief"));
        let prompt = prompts(&room.fakes["nova"]).pop().unwrap();
        assert!(prompt.contains("Morning brief") && prompt.contains("is running.") && !prompt.contains("Earlier message"), "the run is sent its own prompt: {prompt}");
        assert!(room.desk.tasks.iter().any(|t| t.title == "Approve the venue deposit" && t.state == TaskState::NeedsYou && t.conv == "chat:nova"), "a run raises a Needs you card as a chat does");
        let ran: Vec<&Notice> = seen.iter().filter(|n| matches!(n, Notice::Ran { .. })).collect();
        assert_eq!(ran, [&Notice::Ran { key: "routine:brief#1".into(), conv: c.clone(), line: Some(from + 1), ok: true, detail: String::new() }]);
    }

    #[test]
    fn a_run_waits_for_a_rivet_still_answering_and_a_failed_one_says_why() {
        let mut room = Room::new(&[("Nova", "Done.")], "talk");
        let c = chat("nova");
        room.send_to(&c, "First this.");
        let fakes = &room.fakes;
        room.team.run(&mut room.desk, "nova", run_line("Routine: Tick"), "routine:tick#2", "Tick.".into(), &|r: &Rivet| job(fakes, r)).unwrap();
        assert!(room.team.queue.iter().any(|a| matches!(&a.why, Why::Run { key, .. } if key == "routine:tick#2")), "it waits its turn");
        let seen = room.settle();
        assert!(seen.iter().any(|n| matches!(n, Notice::Ran { key, ok: true, .. } if key == "routine:tick#2")));
        let broken = |_: &Rivet| Err::<Job, String>("No engine offers llama.".into());
        let (_, now) = room.team.run(&mut room.desk, "nova", run_line("Routine: Tick"), "routine:tick#3", "Tick.".into(), &broken).unwrap();
        assert!(now.iter().any(|n| matches!(n, Notice::Ran { key, ok: false, detail, .. } if key == "routine:tick#3" && detail == "No engine offers llama.")), "{now:?}");
        room.desk.archive("nova");
        assert_eq!(room.team.run(&mut room.desk, "nova", run_line("x"), "routine:tick#4", "x".into(), &broken).map(|_| ()), Err("Nova is archived, so it didn't run.".into()));
    }

    #[test]
    fn a_suggested_routine_is_a_card_and_a_bad_one_is_said() {
        let nova = "A daily brief would help.\n```routine\nname: Morning brief\nwhen: every weekday at 9:00\ndo: Sum up my calendar.\n```\n```routine\nname: Broken\n```";
        let mut room = Room::new(&[("Nova", nova)], "talk");
        let c = chat("nova");
        let from = room.lines(&c).len();
        room.send_to(&c, "Can you brief me each morning?");
        let seen = room.settle();
        let asked: Vec<&crate::routines::Ask> = seen.iter().filter_map(|n| if let Notice::Routine(r, conv, a) = n { (r == "nova" && *conv == c).then_some(a) } else { None }).collect();
        assert_eq!(asked.len(), 1);
        assert_eq!((asked[0].name.as_str(), asked[0].when.as_str()), ("Morning brief", "every weekday at 9:00"));
        let said: Vec<String> = room.lines(&c)[from..].iter().map(|l| l.text.clone()).collect();
        assert!(said.contains(&"A daily brief would help.".to_string()) && !said.iter().any(|t| t.contains("```")), "the blocks are hidden: {said:?}");
        assert!(said.iter().any(|t| t.starts_with("Nova suggested the routine \"Broken\", but Riveting didn't show it")), "{said:?}");
    }

    /// 8:02 PM on Sunday, December 6, 2026 in `zone`'s terms for the instant it is in Detroit.
    fn eight_pm_in_detroit(zone: &str) -> crate::card::Clock {
        let tz = crate::routines::zone("America/Detroit");
        let at = crate::routines::resolve(tz, chrono::NaiveDate::from_ymd_opt(2026, 12, 6).unwrap().and_hms_opt(20, 2, 0).unwrap()).unwrap();
        crate::card::Clock::in_zone(at as u64, zone)
    }

    fn at_eight(room: &mut Room, zone: &str, twelve: Option<bool>) {
        room.desk.clock = Some(eight_pm_in_detroit(zone));
        room.desk.zone = Some(zone.into());
        room.desk.twelve = twelve;
    }

    #[test]
    fn every_turn_says_the_date_and_time_where_the_person_is() {
        let mut room = Room::new(&[("Nova", "Noted.")], "talk");
        at_eight(&mut room, "America/Detroit", Some(true));
        room.send_to(&chat("nova"), "What day is it?");
        room.settle();
        let prompt = prompts(&room.fakes["nova"]).pop().unwrap();
        assert!(prompt.contains("It's Sunday, December 6, 2026, 8:02 PM for Jordan (America/Detroit). | In your chat with Jordan"), "{prompt}");
        let fakes = &room.fakes;
        room.team.run(&mut room.desk, "nova", run_line("Routine: Tick"), "routine:tick#1", "Tick.".into(), &|r: &Rivet| job(fakes, r)).unwrap();
        room.settle();
        assert!(prompts(&room.fakes["nova"]).pop().unwrap().contains("It's Sunday, December 6, 2026, 8:02 PM for Jordan (America/Detroit). | Tick."), "a run is told the time too");
        room.send("@Ada and @Nova, dinner plans?");
        room.settle();
        assert!(prompts(&room.fakes["ada"]).pop().unwrap().contains("It's Sunday, December 6, 2026, 8:02 PM"), "and a room");
        // The same instant, for a person in Auckland, is Monday afternoon there.
        at_eight(&mut room, "Pacific/Auckland", None);
        assert_eq!(room.desk.time_line(), "It's Monday, December 7, 2026, 2:02 PM (14:02) for Jordan (Pacific/Auckland).\n");
        room.desk.twelve = Some(false);
        assert!(room.desk.time_line().contains("2026, 14:02 for"));
        assert!(room.desk.system_for("nova").contains("never ask Jordan what time or day it is"));
    }

    /// The reminder Aaron asked Tim for: at 8:02 PM, "Remind me in 10 minutes to check my mail".
    const MAIL: &str = "I'll remind you at 8:12 PM.\n```routine\nname: Check my mail\nwhen: in 10 minutes\ndo: Remind Jordan to check their mail.\n```";

    fn routine_notices(seen: &[Notice]) -> Vec<(String, Conv, crate::routines::Ask)> {
        seen.iter().filter_map(|n| if let Notice::Routine(r, c, a) = n { Some((r.clone(), c.clone(), a.clone())) } else { None }).collect()
    }

    #[test]
    fn remind_me_in_ten_minutes_sets_a_reminder_with_no_card_and_no_question() {
        let mut room = Room::new(&[("Nova", MAIL)], "talk");
        at_eight(&mut room, "America/Detroit", Some(true));
        let c = chat("nova");
        room.send_to(&c, "Remind me in 10 minutes to check my mail");
        let seen = room.settle();
        let prompt = prompts(&room.fakes["nova"]).pop().unwrap();
        assert!(prompt.contains("8:02 PM for Jordan (America/Detroit)"), "Nova knew the time: {prompt}");
        let mut book = crate::routines::Book::default();
        let asked = routine_notices(&seen);
        assert_eq!(asked.len(), 1);
        let (rivet, conv, a) = &asked[0];
        assert!(a.own_chat);
        let crate::routines::Taken::Set(id, j) = crate::routines::take(&mut book, &mut room.desk, rivet, conv, a) else { panic!("set, not a card") };
        let r = book.get(&id).unwrap();
        let tz = crate::routines::zone("America/Detroit");
        assert_eq!((r.schedule, r.zone.as_str()), (crate::routines::Schedule::Once(chrono::NaiveDate::from_ymd_opt(2026, 12, 6).unwrap().and_hms_opt(20, 12, 0).unwrap()), "America/Detroit"));
        assert_eq!(r.next, crate::routines::resolve(tz, chrono::NaiveDate::from_ymd_opt(2026, 12, 6).unwrap().and_hms_opt(20, 12, 0).unwrap()));
        let said: Vec<String> = room.lines(&c).iter().map(|l| l.text.clone()).collect();
        assert_eq!(said[said.len() - 2..], ["I'll remind you at 8:12 PM.".to_string(), "Reminder set for today at 8:12 PM: Check my mail".to_string()]);
        assert_eq!(room.lines(&c)[j].run, Some(format!("routine:{id}")), "the line opens the reminder");
        assert!(!said.iter().any(|t| t.contains("What time")), "no question back");
    }

    #[test]
    fn the_same_block_from_a_room_or_a_run_is_a_card() {
        let mut room = Room::new(&[("Nova", MAIL)], "talk");
        at_eight(&mut room, "America/Detroit", Some(true));
        let fakes = &room.fakes;
        room.team.run(&mut room.desk, "nova", run_line("Routine: Tick"), "routine:tick#1", "Tick.".into(), &|r: &Rivet| job(fakes, r)).unwrap();
        let mut seen = room.settle();
        room.send("Nova, remind us in 10 minutes to check the mail.");
        seen.extend(room.settle());
        let asked = routine_notices(&seen);
        assert_eq!(asked.len(), 2, "{seen:?}");
        let mut book = crate::routines::Book::default();
        for (rivet, conv, a) in &asked {
            assert!(!a.own_chat);
            assert!(matches!(crate::routines::take(&mut book, &mut room.desk, rivet, conv, a), crate::routines::Taken::Card(Some(_), None)), "{conv:?}");
        }
        assert!(book.routines.is_empty());
    }

    #[test]
    fn a_run_line_is_kept_across_a_restart() {
        let lines = vec![run_line("Routine: Morning brief").now(), Line::said("Nova", "Hi").now()];
        let back = crate::store::lines_of(&crate::store::lines_text(&lines));
        assert_eq!(back[0].run.as_deref(), Some("routine:brief"));
        assert_eq!(back[1].run, None);
    }
}
