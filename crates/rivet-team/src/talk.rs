//! A Rivet answering. Each Rivet's engine runs on a thread of its own and reports back through
//! a channel, so a frame never waits on it. The engine process stays up between turns, so it
//! remembers the conversation. Screenshot runs never make one of these.
//!
//! A token typed into the secure form comes here as a [`Token`], goes to the engine, and is
//! dropped. It is never in an [`Update`], a line, the settings file or a log.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};

use rivet_engine::{Engine, Error, Event, Protocol, Reply, ReplyMode, Session, Stopper, Token, TokenAsk};

/// One turn for one Rivet.
pub struct Job {
    /// What the Rivet is sent: the room since it last spoke (`Desk::prompt_for`).
    pub text: String,
    /// Who the Rivet is (`Desk::system_for`).
    pub system: String,
    /// The engine for this Rivet's model. None: the first of claude, codex and grok installed.
    pub engine: Option<Engine>,
    pub mode: ReplyMode,
    /// Where the engine starts.
    pub dir: PathBuf,
    /// The Rivet's own folder for its engine's settings and sign-in (`Engine::home`), so it
    /// starts with none of the person's MCP servers, plugins, hooks or memory.
    pub home: PathBuf,
    /// The Rivet's computer, when it has one: the only tools its engine gets.
    pub tools: Option<rivet_engine::Tools>,
}

/// What a Rivet's thread reports.
#[derive(Debug, PartialEq, Eq)]
pub enum Update {
    Text(String),
    Reasoning(String),
    /// The turn ended. A waited-for reply carries its text and reasoning here; a streamed one
    /// already sent them piece by piece, and these are empty.
    Done {
        text: String,
        reasoning: String,
    },
    /// The engine needs a token. The window asks for it in the secure form.
    NeedsToken(TokenAsk),
    /// The engine's command isn't installed. None when none of the three is.
    Missing(Option<Protocol>),
    /// The engine asked to run a command or change a file, and was told no. Rivets have no
    /// computer of their own yet, and the only one here is the person's.
    Refused(String),
    Failed(String),
    Stopped,
}

pub struct Msg {
    pub rivet: String,
    pub update: Update,
}

enum Input {
    Say(Box<Job>),
    Token(Token),
    Forget,
}

/// The handle the window keeps for one Rivet's thread. Dropping it ends the thread, and the
/// engine process with it; [`Talk::close`] also waits for that.
pub struct Talk {
    tx: Option<Sender<Input>>,
    stopper: Arc<Mutex<Option<Stopper>>>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Talk {
    pub fn spawn(rivet: String, out: Sender<Msg>, wake: Option<crate::Wake>) -> Talk {
        let (tx, rx) = channel();
        let stopper = Arc::new(Mutex::new(None));
        let worker = Worker { rivet, out, wake, stopper: stopper.clone(), session: None, waiting: None };
        let thread = std::thread::Builder::new().name("riveting-talk".into()).spawn(move || worker.run(rx)).ok();
        Talk { tx: Some(tx), stopper, thread }
    }

    fn send(&self, input: Input) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(input);
        }
    }

    pub fn say(&self, job: Job) {
        self.send(Input::Say(Box::new(job)));
    }

    /// Hand the token typed into the form to the turn that asked for it.
    pub fn give(&self, token: Token) {
        self.send(Input::Token(token));
    }

    /// The form was closed without a token: the turn that asked is dropped.
    pub fn forget(&self) {
        self.send(Input::Forget);
    }

    /// Ends the thread and waits until `deadline` for its engine process to exit. An engine
    /// still there then is killed outright. Call [`Talk::stop`] first to end a turn in progress.
    pub fn close(mut self, deadline: std::time::Instant) {
        self.tx = None;
        let Some(thread) = self.thread.take() else { return };
        while !thread.is_finished() && std::time::Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        if !thread.is_finished() {
            if let Some(s) = self.stopper.lock().ok().and_then(|g| g.clone()) {
                s.force();
            }
            let grace = std::time::Instant::now() + std::time::Duration::from_secs(1);
            while !thread.is_finished() && std::time::Instant::now() < grace {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
        }
        if thread.is_finished() {
            let _ = thread.join();
        }
    }

    /// Ends the engine process, even in the middle of a read. The next message starts a new one.
    pub fn stop(&self) {
        if let Some(s) = self.stopper.lock().ok().and_then(|g| g.clone()) {
            s.stop();
        }
    }
}

struct Worker {
    rivet: String,
    out: Sender<Msg>,
    wake: Option<crate::Wake>,
    stopper: Arc<Mutex<Option<Stopper>>>,
    /// The running engine, and what it was started as, so a changed model or soul starts afresh.
    session: Option<(String, Session)>,
    /// A turn waiting for a token: the job, and the ask.
    waiting: Option<(Job, TokenAsk)>,
}

#[derive(Clone, Copy)]
enum Step {
    Send,
    Proceed,
}

impl Worker {
    fn run(mut self, rx: Receiver<Input>) {
        for input in rx {
            match input {
                Input::Say(job) => {
                    self.waiting = None;
                    self.turn(*job, None);
                }
                Input::Token(token) => {
                    if let Some((job, ask)) = self.waiting.take() {
                        self.turn(job, Some((ask, token)));
                    }
                }
                Input::Forget => self.waiting = None,
            }
        }
    }

    fn tell(&self, update: Update) {
        tell(&self.out, &self.wake, &self.rivet, update);
    }

    fn turn(&mut self, job: Job, given: Option<(TokenAsk, Token)>) {
        let engine = match job.engine.clone() {
            Some(e) => e,
            None => match [Protocol::Claude, Protocol::Codex, Protocol::Grok].into_iter().map(Engine::new).find(|e| e.installed()) {
                Some(e) => e,
                None => return self.tell(Update::Missing(None)),
            },
        };
        let engine = engine.system(job.system.clone()).work_dir(job.dir.clone()).home(job.home.clone());
        let engine = match job.tools.clone() {
            Some(t) => engine.tools(t),
            None => engine,
        };
        let protocol = engine.protocol();
        let key = format!("{engine:?}");
        if self.session.as_ref().is_some_and(|(k, _)| *k != key) {
            self.session = None;
        }
        let mut step = Step::Send;
        match (self.session.as_mut(), given) {
            (None, given) => {
                let _ = std::fs::create_dir_all(&job.dir);
                match engine.start(given.map(|(_, token)| token)) {
                    Ok(s) => self.session = Some((key, s)),
                    Err(e) => return self.settle(Err(e), job, protocol),
                }
            }
            (Some((_, s)), Some((ask, token))) => {
                if let Err(e) = s.give(&ask.id, token) {
                    return self.settle(Err(e), job, protocol);
                }
                if ask.id != "login" {
                    step = Step::Proceed;
                }
            }
            (Some(_), None) => {}
        }
        let Some((_, session)) = self.session.as_mut() else { return };
        if let Ok(mut g) = self.stopper.lock() {
            *g = Some(session.stopper());
        }
        let (out, wake, rivet) = (&self.out, &self.wake, &self.rivet);
        let result = answer(session, &job, step, &|u| tell(out, wake, rivet, u));
        self.settle(result, job, protocol);
    }

    fn settle(&mut self, result: rivet_engine::Result<Update>, job: Job, protocol: Protocol) {
        match result {
            Ok(done) => self.tell(done),
            Err(Error::NeedsToken(ask)) => {
                self.waiting = Some((job, ask.clone()));
                self.tell(Update::NeedsToken(ask));
            }
            Err(Error::Stopped) => {
                self.session = None;
                self.tell(Update::Stopped);
            }
            Err(e) => {
                self.session = None;
                let text = e.to_string();
                self.tell(if text == format!("{} isn't installed.", protocol.name()) { Update::Missing(Some(protocol)) } else { Update::Failed(text) });
            }
        }
    }
}

fn tell(out: &Sender<Msg>, wake: &Option<crate::Wake>, rivet: &str, update: Update) {
    let _ = out.send(Msg { rivet: rivet.to_string(), update });
    if let Some(wake) = wake {
        wake();
    }
}

/// One turn, through to its end. A command or a file change the engine asks for is refused,
/// and the turn goes on without it.
fn answer(session: &mut Session, job: &Job, mut step: Step, tell: &dyn Fn(Update)) -> rivet_engine::Result<Update> {
    loop {
        let reply = match step {
            Step::Send => session.send(&job.text, job.mode),
            Step::Proceed => session.proceed(job.mode),
        };
        let result = match reply {
            Ok(Reply::Done(turn)) => Ok(Update::Done { text: turn.text, reasoning: turn.reasoning }),
            Ok(Reply::Stream(mut stream)) => loop {
                match stream.next() {
                    Ok(Some(Event::Text(s))) => tell(Update::Text(s)),
                    Ok(Some(Event::Reasoning(s))) => tell(Update::Reasoning(s)),
                    Ok(Some(Event::Done) | None) => break Ok(Update::Done { text: String::new(), reasoning: String::new() }),
                    Ok(Some(Event::NeedsToken(ask))) => break Err(Error::NeedsToken(ask)),
                    Ok(Some(Event::NeedsDecision(ask))) => break Err(Error::NeedsDecision(ask)),
                    Err(e) => break Err(e),
                }
            },
            Err(e) => Err(e),
        };
        match result {
            Err(Error::NeedsDecision(ask)) => {
                tell(Update::Refused(ask.detail));
                session.decide(&ask.id, false)?;
                step = Step::Proceed;
            }
            other => return other,
        }
    }
}

/// The engine a model names: claude, codex or grok itself, or a model one of them offers.
/// Empty is the engine's own default, picked when the turn starts.
pub fn engine_for(model: &str) -> Result<Option<Engine>, String> {
    let model = model.trim();
    if model.is_empty() {
        return Ok(None);
    }
    let lower = model.to_ascii_lowercase();
    let protocol = if ["claude", "opus", "sonnet", "haiku", "fable"].iter().any(|p| lower.starts_with(p)) {
        Protocol::Claude
    } else if ["codex", "gpt", "o1", "o3", "o4"].iter().any(|p| lower.starts_with(p)) {
        Protocol::Codex
    } else if lower.starts_with("grok") {
        Protocol::Grok
    } else {
        return Err(format!("No engine offers {model}. Use claude, codex or grok, or a model one of them offers."));
    };
    let engine = Engine::new(protocol);
    Ok(Some(if ["claude", "codex", "grok"].contains(&lower.as_str()) { engine } else { engine.model(model) }))
}

/// What to install for an engine, as a sentence.
pub fn install_sentence(protocol: Option<Protocol>) -> String {
    match protocol {
        Some(Protocol::Claude) => "Install Claude Code so the claude command works, then send the message again.".into(),
        Some(Protocol::Codex) => "Install the Codex CLI so the codex command works, then send the message again.".into(),
        Some(Protocol::Grok) => "Install Grok Build so the grok command works, then send the message again.".into(),
        None => "Install Claude Code, the Codex CLI or Grok Build so the claude, codex or grok command works, then send the message again.".into(),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::path::{Path, PathBuf};
    use std::sync::mpsc::{Receiver, channel};
    use std::time::Duration;

    use super::*;

    const SECRET: &str = "sample-token-not-a-key";

    /// The engine crate's fake command, as a program speaking `protocol` in `scenario`.
    pub(crate) struct Fake {
        pub dir: PathBuf,
        pub program: PathBuf,
    }

    impl Fake {
        fn new(protocol: &str, scenario: &str) -> Fake {
            Fake::with_reply(protocol, scenario, None)
        }

        /// A fake that answers every turn with `reply`, when there is one.
        pub fn with_reply(protocol: &str, scenario: &str, reply: Option<&str>) -> Fake {
            static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
            let dir = std::env::temp_dir().join(format!("riveting-talk-{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
            std::fs::create_dir_all(&dir).unwrap();
            let py = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/rivet-engine/tests/fake.py");
            let program = dir.join("program");
            // Written by another process: a file this one had open for writing could be inherited
            // by a child another test thread is starting, and then fail to run ("text file busy").
            let reply = reply.map(|r| format!("export RIVET_ENGINE_FAKE_REPLY='{}'\n", r.replace('\'', "'\\''"))).unwrap_or_default();
            let script = format!("#!/bin/sh\nexport RIVET_ENGINE_FAKE_LOG='{}/log'\n{reply}exec python3 '{}' {protocol} {scenario} \"$@\"\n", dir.display(), py.display());
            let mut sh = std::process::Command::new("sh").args(["-c", "cat > \"$1\" && chmod 755 \"$1\"", "sh"]).arg(&program).stdin(std::process::Stdio::piped()).spawn().unwrap();
            std::io::Write::write_all(&mut sh.stdin.take().unwrap(), script.as_bytes()).unwrap();
            assert!(sh.wait().unwrap().success());
            Fake { dir, program }
        }

        pub fn log(&self) -> String {
            std::fs::read_to_string(self.dir.join("log")).unwrap_or_default()
        }

        fn job(&self, protocol: Protocol, mode: ReplyMode) -> Job {
            Job { text: "Rivet: @Nova where to?".into(), system: "You are Nova, a Rivet. Your title: Travel.".into(), engine: Some(Engine::new(protocol).program(&self.program).sign_in_from(self.dir.join("person"))), mode, dir: self.dir.join("work"), home: self.dir.join("home"), tools: None }
        }
    }

    impl Drop for Fake {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    fn until_done(rx: &Receiver<Msg>) -> Vec<Update> {
        let mut seen = Vec::new();
        loop {
            let msg = rx.recv_timeout(Duration::from_secs(10)).expect("the Rivet answers");
            assert_eq!(msg.rivet, "nova");
            let end = !matches!(msg.update, Update::Text(_) | Update::Reasoning(_) | Update::Refused(_));
            seen.push(msg.update);
            if end {
                return seen;
            }
        }
    }

    #[test]
    fn a_streamed_reply_arrives_in_pieces_with_reasoning_apart() {
        let fake = Fake::new("claude", "talk");
        let (tx, rx) = channel();
        let talk = Talk::spawn("nova".into(), tx, None);
        talk.say(fake.job(Protocol::Claude, ReplyMode::Stream));
        let seen = until_done(&rx);
        assert_eq!(seen, [Update::Reasoning("Looking".into()), Update::Text("Hel".into()), Update::Text("lo".into()), Update::Done { text: String::new(), reasoning: String::new() }]);
        talk.say(fake.job(Protocol::Claude, ReplyMode::Stream));
        let again: String = until_done(&rx).into_iter().filter_map(|u| if let Update::Text(t) = u { Some(t) } else { None }).collect();
        assert_eq!(again, "Again", "the same engine process answers the next turn");
        let log = fake.log();
        assert_eq!(log.matches("pid=").count(), 1, "one process for the Rivet: {log}");
        assert!(log.contains("--append-system-prompt You are Nova, a Rivet. Your title: Travel."), "{log}");
        assert!(log.contains("cwd=") && log.contains("/work"), "{log}");
    }

    #[test]
    fn a_waited_reply_comes_whole_from_each_engine() {
        for (name, protocol) in [("claude", Protocol::Claude), ("codex", Protocol::Codex), ("grok", Protocol::Grok)] {
            let fake = Fake::new(name, "talk");
            let (tx, rx) = channel();
            let talk = Talk::spawn("nova".into(), tx, None);
            talk.say(fake.job(protocol, ReplyMode::Wait));
            assert_eq!(until_done(&rx), [Update::Done { text: "Hello".into(), reasoning: "Looking".into() }], "{name}");
        }
    }

    #[test]
    fn a_missing_token_is_asked_for_and_the_turn_goes_on_without_keeping_it() {
        let fake = Fake::new("claude", "auth");
        let (tx, rx) = channel();
        let talk = Talk::spawn("nova".into(), tx, None);
        talk.say(fake.job(Protocol::Claude, ReplyMode::Wait));
        let seen = until_done(&rx);
        let Some(Update::NeedsToken(ask)) = seen.last() else { panic!("{seen:?}") };
        assert_eq!(ask.sentence, "Claude needs a token, and it stays out of the chat.");
        talk.give(Token::new(SECRET));
        assert_eq!(until_done(&rx), [Update::Done { text: "signed-in".into(), reasoning: "Looking".into() }]);
        let log = fake.log();
        assert!(log.contains("env:ANTHROPIC_API_KEY=set"), "{log}");
        assert!(!log.contains(SECRET), "the token isn't on the command line or anywhere the fake can log");
    }

    #[test]
    fn a_command_the_engine_asks_for_is_refused() {
        let fake = Fake::new("claude", "permission");
        let (tx, rx) = channel();
        let talk = Talk::spawn("nova".into(), tx, None);
        talk.say(fake.job(Protocol::Claude, ReplyMode::Wait));
        assert_eq!(until_done(&rx), [Update::Refused("rm notes.txt".into()), Update::Done { text: "not run".into(), reasoning: String::new() }]);
    }

    #[test]
    fn a_missing_command_says_what_to_install() {
        let (tx, rx) = channel();
        let talk = Talk::spawn("nova".into(), tx, None);
        let dir = std::env::temp_dir().join(format!("riveting-missing-{}", std::process::id()));
        talk.say(Job { text: "hi".into(), system: String::new(), engine: Some(Engine::grok().program("/no/such/riveting-grok").sign_in_from(dir.join("person"))), mode: ReplyMode::Wait, home: dir.join("home"), dir: dir.clone(), tools: None });
        assert_eq!(until_done(&rx), [Update::Missing(Some(Protocol::Grok))]);
        assert!(install_sentence(Some(Protocol::Grok)).contains("grok command"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn stop_ends_a_turn_that_is_waiting_on_the_engine() {
        let fake = Fake::new("claude", "hold");
        let (tx, rx) = channel();
        let talk = Talk::spawn("nova".into(), tx, None);
        talk.say(fake.job(Protocol::Claude, ReplyMode::Stream));
        let start = std::time::Instant::now();
        while !fake.log().contains("got-line") {
            assert!(start.elapsed() < Duration::from_secs(10), "the engine got the message");
            std::thread::sleep(Duration::from_millis(20));
        }
        talk.stop();
        assert_eq!(until_done(&rx), [Update::Stopped]);
    }

    #[test]
    fn a_model_picks_its_engine() {
        let p = |m: &str| engine_for(m).map(|e| e.map(|e| e.protocol()));
        assert_eq!(p(""), Ok(None));
        assert_eq!(p("claude"), Ok(Some(Protocol::Claude)));
        assert_eq!(p("sonnet"), Ok(Some(Protocol::Claude)));
        assert_eq!(p("gpt-5.5"), Ok(Some(Protocol::Codex)));
        assert_eq!(p("Grok-4.7"), Ok(Some(Protocol::Grok)));
        assert!(p("llama").unwrap_err().starts_with("No engine offers llama."));
        assert!(!format!("{:?}", engine_for("claude").unwrap().unwrap()).contains("Some(\"claude\")"), "an engine's own name isn't passed as a model");
    }
}
