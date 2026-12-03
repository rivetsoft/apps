//! The engine for Riveting, with no user interface. It runs a command the person already
//! has, one process per Rivet. It does not open a socket, and it does not store a token.
//!
//! - [`Engine::start`] starts that process. A missing token comes back as
//!   [`Error::NeedsToken`], a structured ask the caller shows in a secure form. Pass the
//!   token into a later `start`, or into [`Session::give`] when the ask id is `login`.
//!   The value is placed in the child environment and then dropped. It is not kept on the
//!   engine, not written to a file, and not put on the command line.
//! - [`Session::send`] is one turn. [`ReplyMode::Stream`] yields each piece as it arrives.
//!   [`ReplyMode::Wait`] blocks until the turn ends and returns the whole reply.
//! - [`Session::stop`] ends the process. [`Session::stopper`] is the same stop from another
//!   thread, so a turn blocked in a read can be cut off.
//! - A token ask is [`TokenAsk`]. The sentence is what the form shows. The value never
//!   appears in an [`Event`], an error, or [`Token`]'s debug output.
//!
//! The three protocols are [`Protocol::Claude`], [`Protocol::Codex`], and [`Protocol::Grok`].
//! A custom program that speaks one of them is [`Engine::program`]. Tests point that at a
//! fake command. This crate never turns on a mode that accepts edits or skips the ask.
//!
//! A Rivet's engine starts with nothing of the person's: no MCP servers, plugins, hooks or
//! memory. Each runs in a folder of the Rivet's own, set with [`Engine::home`], sharing only
//! the person's sign-in. Claude is also kept apart by its flags.
//!
//! A Rivet gets tool servers of its own with [`Engine::tools`], one call for each: its computer,
//! whose tools run in that computer, and any other server the app runs for it. The engine is
//! told to allow those servers' tools without asking. Every other tool stays refused, and
//! claude, codex and grok keep their built-in tools off.
//!
//! Apps call this from a thread of their own. A frame never waits on it.

mod claude;
mod confine;
mod codex;
mod grok;
mod home;
mod io;
mod token;

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::Child;

pub use confine::{Confine, available as confinable, hides_sockets};
pub use token::Token;

use claude::Item;
use home::Home;
use io::Pipes;

/// Which command protocol to speak.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Protocol {
    Claude,
    Codex,
    Grok,
}

/// A picture sent with a turn, for an engine that can look at one ([Protocol::sees_pictures]):
/// its media type and its bytes in base64.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    pub media_type: &'static str,
    pub data: String,
}

impl Picture {
    /// The biggest picture sent, in bytes: Claude takes up to 5 MB once it is in base64.
    pub const MAX: u64 = 3_750_000;

    /// A PNG, JPEG, GIF or WebP file, told by its first bytes. None for anything else, a file
    /// that can't be read, or one bigger than [Picture::MAX].
    pub fn read(path: &Path) -> Option<Picture> {
        if std::fs::metadata(path).ok()?.len() > Self::MAX {
            return None;
        }
        let bytes = std::fs::read(path).ok()?;
        let media_type = match bytes.as_slice() {
            [0x89, b'P', b'N', b'G', ..] => "image/png",
            [0xff, 0xd8, 0xff, ..] => "image/jpeg",
            [b'G', b'I', b'F', b'8', ..] => "image/gif",
            [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => "image/webp",
            _ => return None,
        };
        Some(Picture { media_type, data: io::base64(&bytes) })
    }
}

impl Protocol {
    /// Whether a picture can go to this engine with a turn. Codex is told a picture's name only.
    pub fn sees_pictures(self) -> bool {
        matches!(self, Protocol::Claude | Protocol::Grok)
    }

    /// The name in a sentence: "Claude", "Codex", "Grok".
    pub fn name(self) -> &'static str {
        match self {
            Protocol::Claude => "Claude",
            Protocol::Codex => "Codex",
            Protocol::Grok => "Grok",
        }
    }

    fn program(self) -> &'static str {
        match self {
            Protocol::Claude => "claude",
            Protocol::Codex => "codex",
            Protocol::Grok => "grok",
        }
    }

    fn env_key(self) -> &'static str {
        match self {
            Protocol::Claude => "ANTHROPIC_API_KEY",
            Protocol::Codex => "OPENAI_API_KEY",
            Protocol::Grok => "XAI_API_KEY",
        }
    }

    fn args(self, model: Option<&str>, effort: Option<&str>, system: Option<&str>, tools: &[Tools]) -> Vec<String> {
        match self {
            Protocol::Claude => claude::Claude::args(model, effort, system, tools),
            Protocol::Codex => codex::Codex::args(),
            Protocol::Grok => grok::Grok::args(model, tools),
        }
    }
}

/// How [`Session::send`] delivers the reply.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReplyMode {
    /// Each piece is an [`Event`]. The caller reads them with [`Stream::next`].
    Stream,
    /// Block until the turn ends. The whole reply is in [`Turn`].
    Wait,
}

/// What a turn produced. Reasoning is separate so the app can leave it off.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Turn {
    pub text: String,
    pub reasoning: String,
}

/// One piece of a streamed turn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Text(String),
    Reasoning(String),
    NeedsToken(TokenAsk),
    NeedsDecision(DecisionAsk),
    Done,
}

/// A missing token. The caller shows `sentence` in a secure form. There is no value here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TokenAsk {
    /// `login` when the engine itself is not signed in. Any other id is an ask during a turn.
    pub id: String,
    /// "Claude", "Codex", or "Grok".
    pub engine: String,
    /// One sentence for the form.
    pub sentence: String,
}

/// Something the engine wants to do, and will not do until [`Session::decide`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecisionAsk {
    pub id: String,
    pub kind: DecisionKind,
    /// The command or path, as the engine gave it.
    pub detail: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecisionKind {
    Command,
    Write,
    Other,
}

/// A reply that is still arriving.
pub struct Stream<'a> {
    session: &'a mut Session,
}

impl Stream<'_> {
    /// The next piece, or `None` when the turn has already ended.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Result<Option<Event>> {
        if !self.session.turn_open && !self.session.pending_done {
            return Ok(None);
        }
        Ok(Some(self.session.pull()?))
    }

    /// Read the rest of the turn, including pieces not yet yielded.
    pub fn wait(self) -> Result<Turn> {
        self.session.collect()
    }
}

/// The whole reply, or a stream of pieces.
pub enum Reply<'a> {
    Stream(Stream<'a>),
    Done(Turn),
}

/// Ends the process from another thread while a turn is blocked in a read.
#[derive(Clone)]
pub struct Stopper {
    kill: io::Kill,
}

impl Stopper {
    pub fn stop(&self) {
        self.kill.signal();
    }

    /// Kill the process and its group at once (SIGKILL), for an engine that didn't end after
    /// [`Stopper::stop`]. The thread that owns the session still reaps it.
    pub fn force(&self) {
        self.kill.force();
    }
}

/// One running engine process. Dropping it stops the process.
pub struct Session {
    program: OsString,
    args: Vec<String>,
    home: Option<Home>,
    work_dir: Option<PathBuf>,
    /// What the process is kept from, with its own folders, to start it again the same way.
    confine: Option<(Confine, Vec<PathBuf>)>,
    protocol: Protocol,
    model: Option<String>,
    effort: Option<String>,
    system: Option<String>,
    tools: Vec<Tools>,
    child: Child,
    pipes: Pipes,
    kill: io::Kill,
    wire: Wire,
    turn_open: bool,
    pending_done: bool,
    paused: Option<Pause>,
    text: String,
    reasoning: String,
    alive: bool,
}

enum Wire {
    Claude(claude::Claude),
    Codex(codex::Codex),
    Grok(grok::Grok),
}

enum Pause {
    Token(TokenAsk),
    Decision(DecisionAsk),
}

impl Pause {
    fn error(&self) -> Error {
        match self {
            Pause::Token(ask) => Error::NeedsToken(ask.clone()),
            Pause::Decision(ask) => Error::NeedsDecision(ask.clone()),
        }
    }
}

impl Wire {
    fn fresh(protocol: Protocol) -> Self {
        match protocol {
            Protocol::Claude => Wire::Claude(claude::Claude::new()),
            Protocol::Codex => Wire::Codex(codex::Codex::new()),
            Protocol::Grok => Wire::Grok(grok::Grok::new()),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn handshake(&mut self, pipes: &mut Pipes, model: Option<&str>, effort: Option<&str>, system: Option<&str>, work_dir: Option<&Path>, tools: &[Tools], token_in_env: bool, engine: &str) -> Result<()> {
        match self {
            Wire::Claude(_) => Ok(()),
            Wire::Codex(c) => c.handshake(pipes, model, effort, system, engine),
            Wire::Grok(g) => g.handshake(pipes, work_dir.and_then(|p| p.to_str()).or(Some(".")), system, tools, token_in_env, engine),
        }
    }

    fn send(&mut self, pipes: &mut Pipes, text: &str, pictures: &[Picture]) -> Result<()> {
        match self {
            Wire::Claude(c) => c.send(pipes, text, pictures),
            Wire::Codex(c) => c.send(pipes, text),
            Wire::Grok(g) => g.send(pipes, text, pictures),
        }
    }

    fn read(&mut self, pipes: &mut Pipes, engine: &str) -> Result<Item> {
        match self {
            Wire::Claude(c) => c.read(pipes, engine),
            Wire::Codex(c) => c.read(pipes, engine),
            Wire::Grok(g) => g.read(pipes, engine),
        }
    }

    fn give(&mut self, pipes: &mut Pipes, id: &str, token: &Token) -> Result<()> {
        match self {
            Wire::Claude(c) => c.give(pipes, id, token),
            Wire::Codex(c) => c.give(pipes, id, token),
            Wire::Grok(g) => g.give(pipes, id, token),
        }
    }

    fn decide(&mut self, pipes: &mut Pipes, id: &str, allow: bool) -> Result<()> {
        match self {
            Wire::Claude(c) => c.decide(pipes, id, allow),
            Wire::Codex(c) => c.decide(pipes, id, allow),
            Wire::Grok(g) => g.decide(pipes, id, allow),
        }
    }
}

/// A tool server of the Rivet's own that the engine starts over standard input and output (an
/// MCP server), such as its computer. The engine allows its tools without asking.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tools {
    /// The server's name, which the engines put in front of its tools: `mcp__NAME__TOOL`.
    pub name: String,
    pub program: PathBuf,
    pub args: Vec<String>,
}

impl Tools {
    /// The allow rule claude takes for every tool of this server.
    pub(crate) fn rule(&self) -> String {
        format!("mcp__{}", self.name)
    }

    /// The same for grok, which names a server's tools `NAME__TOOL`, with no `mcp__` in front.
    pub(crate) fn grok_rule(&self) -> String {
        format!("MCPTool({}__*)", self.name)
    }
}

/// The command to run, and which protocol it speaks. Holds no token.
#[derive(Clone, Debug)]
pub struct Engine {
    protocol: Protocol,
    program: OsString,
    model: Option<String>,
    effort: Option<String>,
    system: Option<String>,
    work_dir: Option<PathBuf>,
    home: Option<PathBuf>,
    sign_in: Option<PathBuf>,
    tools: Vec<Tools>,
    confine: Option<Confine>,
}

impl Engine {
    pub fn new(protocol: Protocol) -> Self {
        Self { protocol, program: protocol.program().into(), model: None, effort: None, system: None, work_dir: None, home: None, sign_in: None, tools: Vec::new(), confine: None }
    }

    /// A tool server the engine starts for the Rivet, such as its computer. Call once for each
    /// server. Their tools are allowed; nothing else is. A server with the same name as one
    /// already given replaces it, since the engines tell servers apart by name.
    pub fn tools(mut self, tools: Tools) -> Self {
        self.tools.retain(|t| t.name != tools.name);
        self.tools.push(tools);
        self
    }

    pub fn claude() -> Self {
        Self::new(Protocol::Claude)
    }

    pub fn codex() -> Self {
        Self::new(Protocol::Codex)
    }

    pub fn grok() -> Self {
        Self::new(Protocol::Grok)
    }

    /// A program that speaks this protocol, instead of the command on `PATH`.
    pub fn program(mut self, program: impl AsRef<OsStr>) -> Self {
        self.program = program.as_ref().into();
        self
    }

    /// The model that engine offers. Omitted, the command uses its own default.
    pub fn model(mut self, model: impl Into<String>) -> Self {
        self.model = Some(model.into());
        self
    }

    /// How hard the model reasons: `low`, `medium` or `high`. Claude and Codex take it;
    /// Grok has no setting for it and leaves it out. Omitted, the command uses its own.
    pub fn effort(mut self, effort: impl Into<String>) -> Self {
        self.effort = Some(effort.into());
        self
    }

    /// Standing instructions added to the engine's own system prompt: who this Rivet is.
    /// Not a secret. Claude takes it on the command line, Codex as the thread's developer
    /// instructions, and Grok, which has no place for it, in front of the first prompt.
    pub fn system(mut self, text: impl Into<String>) -> Self {
        let text = text.into();
        self.system = (!text.trim().is_empty()).then_some(text);
        self
    }

    /// Where the process starts. The app points this at that Rivet's computer.
    pub fn work_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.work_dir = Some(dir.into());
        self
    }

    /// A folder of this Rivet's own where each engine keeps its settings and sessions, in a
    /// folder named for it. Required: without it no engine starts, rather than load the
    /// person's MCP servers, plugins, hooks and memory or leave sessions among theirs.
    pub fn home(mut self, dir: impl Into<PathBuf>) -> Self {
        self.home = Some(dir.into());
        self
    }

    /// Keeps the process, and everything it starts, away from the folders it hides (see
    /// [Confine]). Its work folder, home and sign-in stay open to it.
    pub fn confine(mut self, confine: Confine) -> Self {
        self.confine = Some(confine);
        self
    }

    /// Where the person's own sign-in for this command is. By default `$CODEX_HOME` or
    /// `~/.codex`, `$GROK_HOME` or `~/.grok`, and `$CLAUDE_SECURESTORAGE_CONFIG_DIR`,
    /// `$CLAUDE_CONFIG_DIR` or `~/.claude`.
    pub fn sign_in_from(mut self, dir: impl Into<PathBuf>) -> Self {
        self.sign_in = Some(dir.into());
        self
    }

    pub fn protocol(&self) -> Protocol {
        self.protocol
    }

    /// Whether the program can be started. Does not open a session and does not use the network.
    pub fn installed(&self) -> bool {
        std::process::Command::new(&self.program).arg("--version").stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status().is_ok_and(|s| s.success())
    }

    /// Start the process. `token` is the child's environment for this process only, then dropped.
    /// A missing sign-in is [`Error::NeedsToken`], not a stored prompt for a key.
    pub fn start(&self, token: Option<Token>) -> Result<Session> {
        let name = self.protocol.name();
        let args = self.protocol.args(self.model.as_deref(), self.effort.as_deref(), self.system.as_deref(), &self.tools);
        let token_in_env = token.is_some();
        let home = match (self.protocol, &self.home) {
            (protocol, Some(dir)) => Some(Home::new(protocol, dir, self.sign_in.as_deref())),
            (_, None) => return Err(Error::Failed(format!("{name} needs a folder of its own for this Rivet, so it didn't start."))),
        };
        let env = match &home {
            Some(home) => home.prepare(self.protocol, &self.program, self.work_dir.as_deref(), &self.tools)?,
            None => Vec::new(),
        };
        let own: Vec<PathBuf> = [&self.work_dir, &self.home, &self.sign_in].into_iter().flatten().cloned().collect();
        let confine = self.confine.clone().map(|c| (c, own));
        let rules = match &confine {
            Some((c, own)) => c.ruleset(&own.iter().map(PathBuf::as_path).collect::<Vec<_>>())?,
            None => None,
        };
        let mut secret = token.map(|t| t.as_str().to_string());
        let kill = io::Kill::new();
        let spawned = io::spawn(&self.program, &args, &env, secret.as_deref().map(|v| (self.protocol.env_key(), v)), self.work_dir.as_deref(), rules.as_ref(), kill.clone());
        zero(&mut secret);
        let mut spawned = spawned.map_err(|e| map_start(e, name))?;
        let mut wire = Wire::fresh(self.protocol);
        if let Err(e) = wire.handshake(&mut spawned.pipes, self.model.as_deref(), self.effort.as_deref(), self.system.as_deref(), self.work_dir.as_deref(), &self.tools, token_in_env, name) {
            io::reap(&mut spawned.child, &spawned.kill);
            spawned.pipes.join_stderr();
            return Err(e);
        }
        Ok(Session {
            program: self.program.clone(),
            args,
            home,
            work_dir: self.work_dir.clone(),
            confine,
            protocol: self.protocol,
            model: self.model.clone(),
            effort: self.effort.clone(),
            system: self.system.clone(),
            tools: self.tools.clone(),
            child: spawned.child,
            pipes: spawned.pipes,
            kill: spawned.kill,
            wire,
            turn_open: false,
            pending_done: false,
            paused: None,
            text: String::new(),
            reasoning: String::new(),
            alive: true,
        })
    }
}

impl Session {
    /// A handle that can stop this process from another thread.
    pub fn stopper(&self) -> Stopper {
        Stopper { kill: self.kill.clone() }
    }

    /// One turn. Fails if this Rivet is already in a turn. [`ReplyMode`] chooses stream or wait.
    pub fn send(&mut self, text: &str, mode: ReplyMode) -> Result<Reply<'_>> {
        self.send_with(text, &[], mode)
    }

    /// One turn with pictures, in front of the text for Claude and after it for Grok. Codex
    /// isn't sent them (see [Protocol::sees_pictures]), so the caller tells it their names.
    pub fn send_with(&mut self, text: &str, pictures: &[Picture], mode: ReplyMode) -> Result<Reply<'_>> {
        self.begin(text, pictures)?;
        self.finish(mode)
    }

    /// Continue a turn that stopped for a token or a decision.
    pub fn proceed(&mut self, mode: ReplyMode) -> Result<Reply<'_>> {
        if self.paused.is_some() {
            return Err(Error::Failed("Answer the ask first.".into()));
        }
        if !self.turn_open && !self.pending_done {
            return Err(Error::Failed("Nothing is waiting.".into()));
        }
        self.finish(mode)
    }

    /// Hand a token to an open ask, then drop it. A `login` ask starts the process again
    /// with the token in its environment. The value is not kept.
    pub fn give(&mut self, id: &str, token: Token) -> Result<()> {
        if id == "login" {
            return self.restart(token);
        }
        if !self.alive {
            return Err(Error::Stopped);
        }
        self.wire.give(&mut self.pipes, id, &token)?;
        self.paused = None;
        Ok(())
    }

    /// Answer a decision. This crate never answers one on its own.
    pub fn decide(&mut self, id: &str, allow: bool) -> Result<()> {
        if !self.alive {
            return Err(Error::Stopped);
        }
        self.wire.decide(&mut self.pipes, id, allow)?;
        self.paused = None;
        Ok(())
    }

    /// End the process. A second call does nothing.
    pub fn stop(&mut self) -> Result<()> {
        if self.alive {
            self.kill.signal();
            io::reap(&mut self.child, &self.kill);
            self.alive = false;
            self.turn_open = false;
            self.pending_done = false;
        }
        self.pipes.join_stderr();
        Ok(())
    }

    fn begin(&mut self, text: &str, pictures: &[Picture]) -> Result<()> {
        if !self.alive {
            return Err(Error::Stopped);
        }
        if self.turn_open || self.paused.is_some() {
            return Err(Error::Failed("This Rivet is still working.".into()));
        }
        self.text.clear();
        self.reasoning.clear();
        self.pending_done = false;
        if self.wire.send(&mut self.pipes, text, pictures).is_err() {
            return Err(self.ended());
        }
        self.turn_open = true;
        Ok(())
    }

    /// The process is gone, whether a read found the end or a write found nobody listening.
    /// A sign-in problem on its error output is a token ask; anything else is one sentence.
    fn ended(&mut self) -> Error {
        self.turn_open = false;
        self.alive = false;
        let _ = self.child.wait();
        if self.kill.stopping() {
            return Error::Stopped;
        }
        let name = self.protocol.name();
        let tail = self.pipes.stderr_tail();
        if io::is_auth(&tail) {
            let ask = claude::login_ask(name);
            self.paused = Some(Pause::Token(ask.clone()));
            return Error::NeedsToken(ask);
        }
        Error::Failed(format!("{name} stopped. Send the message again."))
    }

    fn finish(&mut self, mode: ReplyMode) -> Result<Reply<'_>> {
        match mode {
            ReplyMode::Wait => Ok(Reply::Done(self.collect()?)),
            ReplyMode::Stream => Ok(Reply::Stream(Stream { session: self })),
        }
    }

    fn collect(&mut self) -> Result<Turn> {
        loop {
            match self.pull()? {
                Event::Text(_) | Event::Reasoning(_) => {}
                Event::NeedsToken(ask) => return Err(Error::NeedsToken(ask)),
                Event::NeedsDecision(ask) => return Err(Error::NeedsDecision(ask)),
                Event::Done => {
                    return Ok(Turn { text: std::mem::take(&mut self.text), reasoning: std::mem::take(&mut self.reasoning) });
                }
            }
        }
    }

    fn pull(&mut self) -> Result<Event> {
        if self.pending_done {
            self.pending_done = false;
            self.turn_open = false;
            return Ok(Event::Done);
        }
        if let Some(pause) = &self.paused {
            return Err(pause.error());
        }
        let name = self.protocol.name();
        loop {
            if !self.alive {
                return Err(Error::Stopped);
            }
            let item = self.wire.read(&mut self.pipes, name)?;
            match item {
                Item::Ignore => continue,
                Item::Text(s) => {
                    self.text.push_str(&s);
                    return Ok(Event::Text(s));
                }
                Item::TextEnd(s) => {
                    self.text.push_str(&s);
                    self.pending_done = true;
                    return Ok(Event::Text(s));
                }
                Item::Reasoning(s) => {
                    self.reasoning.push_str(&s);
                    return Ok(Event::Reasoning(s));
                }
                Item::NeedsToken(ask) => {
                    self.paused = Some(Pause::Token(ask.clone()));
                    return Ok(Event::NeedsToken(ask));
                }
                Item::NeedsDecision(ask) => {
                    self.paused = Some(Pause::Decision(ask.clone()));
                    return Ok(Event::NeedsDecision(ask));
                }
                Item::Done => {
                    self.turn_open = false;
                    return Ok(Event::Done);
                }
                Item::Failed(s) => {
                    self.turn_open = false;
                    return Err(Error::Failed(s));
                }
                Item::Eof => return Err(self.ended()),
            }
        }
    }

    fn restart(&mut self, token: Token) -> Result<()> {
        if self.alive {
            self.kill.signal();
            io::reap(&mut self.child, &self.kill);
            self.alive = false;
        }
        self.pipes.join_stderr();
        self.kill.reset();
        let env = match &self.home {
            Some(home) => home.prepare(self.protocol, &self.program, self.work_dir.as_deref(), &self.tools)?,
            None => Vec::new(),
        };
        let rules = match &self.confine {
            Some((c, own)) => c.ruleset(&own.iter().map(PathBuf::as_path).collect::<Vec<_>>())?,
            None => None,
        };
        let mut secret = Some(token.as_str().to_string());
        let spawned = io::spawn(&self.program, &self.args, &env, secret.as_deref().map(|v| (self.protocol.env_key(), v)), self.work_dir.as_deref(), rules.as_ref(), self.kill.clone());
        zero(&mut secret);
        let mut spawned = spawned.map_err(|e| map_start(e, self.protocol.name()))?;
        let mut wire = Wire::fresh(self.protocol);
        let name = self.protocol.name();
        if let Err(e) = wire.handshake(&mut spawned.pipes, self.model.as_deref(), self.effort.as_deref(), self.system.as_deref(), self.work_dir.as_deref(), &self.tools, true, name) {
            io::reap(&mut spawned.child, &spawned.kill);
            spawned.pipes.join_stderr();
            return Err(e);
        }
        self.child = spawned.child;
        self.pipes = spawned.pipes;
        self.wire = wire;
        self.alive = true;
        self.turn_open = false;
        self.pending_done = false;
        self.paused = None;
        self.text.clear();
        self.reasoning.clear();
        Ok(())
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

fn zero(secret: &mut Option<String>) {
    if let Some(s) = secret.take() {
        let mut bytes = s.into_bytes();
        bytes.fill(0);
    }
}

fn map_start(err: Error, name: &str) -> Error {
    match err {
        Error::Failed(s) if s == "missing" => Error::Failed(format!("{name} isn't installed.")),
        Error::Failed(s) if s == "didn't start" => Error::Failed(format!("{name} didn't start. Send the message again.")),
        other => other,
    }
}

/// What went wrong. A token ask and a decision are structured so the caller can show them.
#[derive(Debug)]
pub enum Error {
    NeedsToken(TokenAsk),
    NeedsDecision(DecisionAsk),
    Stopped,
    Failed(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::NeedsToken(ask) => f.write_str(&ask.sentence),
            Error::NeedsDecision(_) => f.write_str("This engine is waiting for an answer."),
            Error::Stopped => f.write_str("Stopped."),
            Error::Failed(s) => f.write_str(s),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;
