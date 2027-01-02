//! One shell (or program) in a pseudo-terminal: its screen and scrollback, kept up to date on
//! a reader thread, and what it asks of the window (a title, the bell, the clipboard).
//!
//! The pseudo-terminal is this machine's own ([Session::spawn]), or somewhere else
//! ([Session::remote]): a shell in another computer, whose output arrives as bytes from whatever
//! carries it and is given to the session's [Feed], and whose input is handed back as [Out].

use rivet_i18n::t;
use std::borrow::Cow;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use alacritty_terminal::event::{Event, EventListener, WindowSize};
use alacritty_terminal::grid::{Dimensions, Scroll};
use alacritty_terminal::sync::FairMutex;
use alacritty_terminal::term::{Config, Term};
use alacritty_terminal::tty::{self, ChildEvent, EventedPty};
use eframe::egui;

use crate::graphics::Graphics;
use crate::pump::Pump;

/// The most scrollback a session keeps. Every line is stored at the pane's full width, about
/// 24 bytes a cell, so a 200-column pane at this limit can hold close to half a gigabyte.
pub const MAX_SCROLLBACK: usize = 100_000;

/// What to start, where, and how much to remember.
#[derive(Clone, Debug, Default)]
pub struct Spawn {
    /// The program and its arguments; None for the person's shell ($SHELL).
    pub program: Option<(String, Vec<String>)>,
    pub cwd: Option<PathBuf>,
    pub env: HashMap<String, String>,
    /// Lines of scrollback, up to [`MAX_SCROLLBACK`].
    pub scrollback: usize,
}

/// The size of the screen in cells (and of a cell, for programs that ask).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size {
    pub cols: u16,
    pub lines: u16,
    pub cell_w: u16,
    pub cell_h: u16,
}

impl Dimensions for Size {
    fn total_lines(&self) -> usize {
        self.lines as usize
    }
    fn screen_lines(&self) -> usize {
        self.lines as usize
    }
    fn columns(&self) -> usize {
        self.cols as usize
    }
}

impl From<Size> for WindowSize {
    fn from(s: Size) -> WindowSize {
        WindowSize { num_lines: s.lines, num_cols: s.cols, cell_width: s.cell_w, cell_height: s.cell_h }
    }
}

/// Run on the reader thread when the program ends.
type ExitHook = Box<dyn Fn() + Send>;

/// Passes the terminal's events to the window, waking it.
#[derive(Clone)]
pub struct Listener {
    tx: Sender<Event>,
    ctx: Option<egui::Context>,
    /// The window (viewport) the session is shown in, which is the one to wake.
    viewport: Arc<std::sync::Mutex<egui::ViewportId>>,
    /// Set as soon as the program ends, without waiting for the window to poll.
    ended: Arc<AtomicBool>,
    on_exit: Arc<std::sync::Mutex<Option<ExitHook>>>,
}

impl EventListener for Listener {
    fn send_event(&self, event: Event) {
        let ended = matches!(event, Event::ChildExit(_) | Event::Exit);
        let _ = self.tx.send(event);
        // A window gets no frames while it's covered or on another workspace, so the end is
        // passed on here as well as through `poll`.
        // ChildExit and Exit both arrive for one program. The hook runs on the first, so a
        // window that isn't drawing doesn't take the pane out twice, or mistake two events
        // for two panes.
        if ended
            && !self.ended.swap(true, Ordering::SeqCst)
            && let Some(hook) = &*self.on_exit.lock().unwrap_or_else(|e| e.into_inner())
        {
            hook();
        }
        if let Some(c) = &self.ctx {
            let vp = *self.viewport.lock().unwrap_or_else(|e| e.into_inner());
            c.request_repaint_of(vp);
        }
    }
}

/// What a session whose pseudo-terminal is somewhere else hands to whoever carries it there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// Bytes for the program, as if typed.
    Input(Vec<u8>),
    /// The screen's new size.
    Resize(Size),
}

/// What goes to this machine's pseudo-terminal, on its writer thread.
enum ToPty {
    Input(Cow<'static, [u8]>),
    Resize(Size),
    Shutdown,
}

/// Where a session's typing and size go.
enum Link {
    /// This machine's pseudo-terminal, through its writer thread.
    Pty(Sender<ToPty>),
    /// Somewhere else, through whoever made the session.
    Remote(Box<dyn Fn(Out) + Send>),
}

/// The way into a session made with [Session::remote]: the program's output, as it arrives, and
/// its end. It can go to another thread, which is where output is read.
pub struct Feed {
    term: Arc<FairMutex<Term<Listener>>>,
    pump: Pump,
    listener: Listener,
}

impl Feed {
    /// Takes what the program printed, in the order it printed it, and wakes the window.
    pub fn feed(&mut self, bytes: &[u8]) {
        if bytes.is_empty() {
            return;
        }
        self.pump.feed(&mut *self.term.lock(), bytes);
        self.listener.send_event(Event::Wakeup);
    }

    /// The program ended, or what carried it did.
    pub fn end(&mut self) {
        // What a program held back for one whole redraw is shown, since no more is coming.
        self.pump.stop_sync(&mut *self.term.lock());
        self.listener.send_event(Event::Exit);
    }
}

/// A pump whose answers go back to the program through the window, in order with the
/// terminal's own.
fn pump(graphics: &Arc<Mutex<Graphics>>, listener: &Listener) -> Pump {
    let l = listener.clone();
    Pump::new(graphics.clone(), move |answer| l.send_event(Event::PtyWrite(answer)))
}

/// Reads the program's output into the screen until it ends, or `stop` is set.
fn read_loop(mut pty: tty::Pty, term: Arc<FairMutex<Term<Listener>>>, mut pump: Pump, listener: Listener, stop: Arc<AtomicBool>) {
    use std::io::{ErrorKind, Read};
    use std::os::fd::AsRawFd;
    let fd = pty.file().as_raw_fd();
    let mut buf = vec![0u8; 0x10000];
    let mut status = None;
    // Read all that's waiting (in a few pieces, letting the window in between); false at the
    // end of the output.
    let mut drain = |pty: &mut tty::Pty, pump: &mut Pump| -> bool {
        loop {
            let mut t = term.lock();
            let mut taken = 0;
            while taken < 1 << 20 {
                match pty.file().read(&mut buf) {
                    Ok(0) => {
                        drop(t);
                        return false;
                    }
                    Ok(n) => {
                        pump.feed(&mut *t, &buf[..n]);
                        taken += n;
                    }
                    Err(e) if e.kind() == ErrorKind::Interrupted => {}
                    Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                    Err(_) => return false,
                }
            }
            drop(t);
            if taken > 0 && !pump.holding() {
                listener.send_event(Event::Wakeup);
            }
            if taken < 1 << 20 {
                return true;
            }
        }
    };
    while !stop.load(Ordering::Relaxed) {
        let wait = pump.sync_deadline().map_or(500, |at| at.saturating_duration_since(std::time::Instant::now()).as_millis().min(500) as i32);
        let mut fds = libc::pollfd { fd, events: libc::POLLIN, revents: 0 };
        // SAFETY: one valid pollfd.
        let ready = unsafe { libc::poll(&mut fds, 1, wait) };
        if ready > 0 && !drain(&mut pty, &mut pump) {
            break;
        }
        if pump.sync_deadline().is_some_and(|at| at <= std::time::Instant::now()) {
            pump.stop_sync(&mut *term.lock());
            listener.send_event(Event::Wakeup);
        }
        if let Some(ChildEvent::Exited(s)) = pty.next_child_event() {
            // Whatever it printed last is still shown.
            status = s;
            drain(&mut pty, &mut pump);
            break;
        }
    }
    pump.stop_sync(&mut *term.lock());
    for _ in 0..50 {
        if status.is_some() || stop.load(Ordering::Relaxed) {
            break;
        }
        match pty.next_child_event() {
            Some(ChildEvent::Exited(s)) => status = s,
            None => std::thread::sleep(std::time::Duration::from_millis(10)),
        }
    }
    listener.send_event(match status {
        Some(s) => Event::ChildExit(s),
        None => Event::Exit,
    });
}

/// Writes typing to the pseudo-terminal and gives it each new size.
fn write_loop(file: std::fs::File, rx: Receiver<ToPty>) {
    use std::io::{ErrorKind, Write};
    use std::os::fd::AsRawFd;
    let fd = file.as_raw_fd();
    while let Ok(m) = rx.recv() {
        match m {
            ToPty::Input(bytes) => {
                let mut rest = &bytes[..];
                while !rest.is_empty() {
                    match (&file).write(rest) {
                        Ok(0) => return,
                        Ok(n) => rest = &rest[n..],
                        Err(e) if e.kind() == ErrorKind::Interrupted => {}
                        Err(e) if e.kind() == ErrorKind::WouldBlock => {
                            let mut fds = libc::pollfd { fd, events: libc::POLLOUT, revents: 0 };
                            // SAFETY: one valid pollfd.
                            unsafe { libc::poll(&mut fds, 1, 1000) };
                        }
                        Err(_) => return,
                    }
                }
            }
            ToPty::Resize(s) => {
                let ws = libc::winsize { ws_row: s.lines, ws_col: s.cols, ws_xpixel: s.cols.saturating_mul(s.cell_w), ws_ypixel: s.lines.saturating_mul(s.cell_h) };
                // SAFETY: the pseudo-terminal's descriptor and a valid winsize.
                unsafe { libc::ioctl(fd, libc::TIOCSWINSZ, &ws) };
            }
            ToPty::Shutdown => return,
        }
    }
}

/// Something the window should know about.
#[derive(Clone, Debug, PartialEq)]
pub enum Notice {
    Title(String),
    Bell,
    /// A program asked to put text on the clipboard (OSC 52).
    Clipboard(String),
    /// The program ended.
    Exited,
}

pub struct Session {
    pub term: Arc<FairMutex<Term<Listener>>>,
    /// The pictures programs sent (the kitty graphics protocol) and where they're shown.
    pub graphics: Arc<Mutex<Graphics>>,
    link: Link,
    rx: Receiver<Event>,
    pub size: Size,
    /// The program's own title (OSC 0/2), when it set one.
    pub title: Option<String>,
    pub exited: bool,
    /// The program's process id, to find its current folder. 0 when the program isn't on this
    /// machine ([Session::remote]).
    pub pid: u32,
    /// The last bell, by the window's clock (for a short flash).
    pub bell_at: Option<f64>,
    viewport: Arc<std::sync::Mutex<egui::ViewportId>>,
    ended: Arc<AtomicBool>,
    on_exit: Arc<std::sync::Mutex<Option<ExitHook>>>,
    /// The reader thread, which owns the other reference to `term` until it ends.
    reader: Option<JoinHandle<()>>,
    /// Tells the reader thread to stop.
    stop: Arc<AtomicBool>,
}

impl Session {
    /// Start a program in a new pseudo-terminal of `size`.
    pub fn spawn(spawn: &Spawn, size: Size, ctx: Option<egui::Context>) -> Result<Session, String> {
        let viewport = Arc::new(std::sync::Mutex::new(egui::ViewportId::ROOT));
        let mut env = spawn.env.clone();
        env.entry("TERM".into()).or_insert_with(|| "xterm-256color".into());
        env.entry("COLORTERM".into()).or_insert_with(|| "truecolor".into());
        env.entry("TERM_PROGRAM".into()).or_insert_with(|| "rivet-terminal".into());
        let options = tty::Options { shell: spawn.program.clone().map(|(p, a)| tty::Shell::new(p, a)), working_directory: spawn.cwd.clone(), drain_on_exit: true, env };
        let pty = tty::new(&options, size.into(), 0).map_err(|e| t!("error-shell", error = e.to_string()))?;
        let pid = pty.child().id();
        let (tx, rx) = channel();
        let ended = Arc::new(AtomicBool::new(false));
        let on_exit = Arc::new(std::sync::Mutex::new(None));
        let listener = Listener { tx, ctx, viewport: viewport.clone(), ended: ended.clone(), on_exit: on_exit.clone() };
        let config = Config { scrolling_history: spawn.scrollback.clamp(100, MAX_SCROLLBACK), ..Default::default() };
        let term = Arc::new(FairMutex::new(Term::new(config, &size, listener.clone())));
        let graphics = Arc::new(Mutex::new(Graphics::new(true, (size.cell_w, size.cell_h))));
        let writer = pty.file().try_clone().map_err(|e| t!("error-shell", error = e.to_string()))?;
        let (to_pty, from_window) = channel();
        std::thread::Builder::new().name("terminal writer".into()).spawn(move || write_loop(writer, from_window)).map_err(|e| e.to_string())?;
        let stop = Arc::new(AtomicBool::new(false));
        let (t, p, l, s) = (term.clone(), pump(&graphics, &listener), listener, stop.clone());
        let reader = Some(std::thread::Builder::new().name("terminal reader".into()).spawn(move || read_loop(pty, t, p, l, s)).map_err(|e| e.to_string())?);
        Ok(Session { term, graphics, link: Link::Pty(to_pty), rx, size, title: None, exited: false, pid, bell_at: None, viewport, ended, on_exit, reader, stop })
    }

    /// A session whose program runs somewhere else, such as a shell in another computer: no
    /// pseudo-terminal is made here. What the program prints is given to the returned [Feed] by
    /// whoever carries it, and `out` is called with what the session sends the program: typing,
    /// the terminal's own answers, and each new size. `out` is called on the window's thread, so
    /// it hands the work on instead of waiting. [Feed::end] is the program's end.
    pub fn remote(scrollback: usize, size: Size, ctx: Option<egui::Context>, out: impl Fn(Out) + Send + 'static) -> (Session, Feed) {
        let viewport = Arc::new(std::sync::Mutex::new(egui::ViewportId::ROOT));
        let (tx, rx) = channel();
        let ended = Arc::new(AtomicBool::new(false));
        let on_exit = Arc::new(std::sync::Mutex::new(None));
        let listener = Listener { tx, ctx, viewport: viewport.clone(), ended: ended.clone(), on_exit: on_exit.clone() };
        let config = Config { scrolling_history: scrollback.clamp(100, MAX_SCROLLBACK), ..Default::default() };
        let term = Arc::new(FairMutex::new(Term::new(config, &size, listener.clone())));
        // Its files aren't on this machine, so pictures come only in the escape codes.
        let graphics = Arc::new(Mutex::new(Graphics::new(false, (size.cell_w, size.cell_h))));
        let feed = Feed { term: term.clone(), pump: pump(&graphics, &listener), listener };
        (Session { term, graphics, link: Link::Remote(Box::new(out)), rx, size, title: None, exited: false, pid: 0, bell_at: None, viewport, ended, on_exit, reader: None, stop: Arc::new(AtomicBool::new(false)) }, feed)
    }

    /// Whether the program has ended, known as soon as it does (`exited` waits for [`Session::poll`]).
    pub fn ended(&self) -> bool {
        self.ended.load(Ordering::SeqCst)
    }

    /// Call `hook` on the reader thread when the program ends (right away when it already has),
    /// so a window that isn't drawing can still let go of the pane.
    pub fn on_exit(&self, hook: impl Fn() + Send + 'static) {
        let mut slot = self.on_exit.lock().unwrap_or_else(|e| e.into_inner());
        let hook = slot.insert(Box::new(hook));
        if self.ended() {
            hook();
        }
    }

    /// Say which window shows the session now, so its output wakes that one (an app with
    /// several windows).
    pub fn show_in(&self, vp: egui::ViewportId) {
        let mut v = self.viewport.lock().unwrap_or_else(|e| e.into_inner());
        if *v != vp {
            *v = vp;
        }
    }

    /// Send bytes to the program, as if typed.
    pub fn write(&self, bytes: impl Into<Cow<'static, [u8]>>) {
        match &self.link {
            Link::Pty(sender) => {
                let _ = sender.send(ToPty::Input(bytes.into()));
            }
            Link::Remote(out) => out(Out::Input(bytes.into().into_owned())),
        }
    }

    /// Fit the screen to a new size.
    pub fn resize(&mut self, size: Size) {
        if size == self.size || size.cols < 2 || size.lines < 1 {
            return;
        }
        self.size = size;
        self.term.lock().resize(size);
        self.graphics.lock().unwrap_or_else(|e| e.into_inner()).cell = (size.cell_w, size.cell_h);
        match &self.link {
            Link::Pty(sender) => {
                let _ = sender.send(ToPty::Resize(size));
            }
            Link::Remote(out) => out(Out::Resize(size)),
        }
    }

    pub fn scroll(&self, s: Scroll) {
        self.term.lock().scroll_display(s);
    }

    /// Take in the terminal's events: answer what it asks, and pass the rest on. `now` is the
    /// window's clock.
    pub fn poll(&mut self, now: f64, colors: &crate::TermColors) -> Vec<Notice> {
        let mut out = Vec::new();
        while let Ok(e) = self.rx.try_recv() {
            match e {
                Event::Title(t) => {
                    self.title = Some(t.clone());
                    out.push(Notice::Title(t));
                }
                Event::ResetTitle => self.title = None,
                Event::Bell => {
                    self.bell_at = Some(now);
                    out.push(Notice::Bell);
                }
                Event::PtyWrite(s) => self.write(s.into_bytes()),
                Event::ColorRequest(i, fmt) => {
                    let c = {
                        let term = self.term.lock();
                        let set = |k: usize| term.colors()[k];
                        let named = match i {
                            256 => alacritty_terminal::vte::ansi::Color::Named(alacritty_terminal::vte::ansi::NamedColor::Foreground),
                            257 => alacritty_terminal::vte::ansi::Color::Named(alacritty_terminal::vte::ansi::NamedColor::Background),
                            258 => alacritty_terminal::vte::ansi::Color::Named(alacritty_terminal::vte::ansi::NamedColor::Cursor),
                            k => alacritty_terminal::vte::ansi::Color::Indexed(k.min(255) as u8),
                        };
                        colors.resolve(named, &set)
                    };
                    self.write(fmt(alacritty_terminal::vte::ansi::Rgb { r: c.r(), g: c.g(), b: c.b() }).into_bytes());
                }
                Event::TextAreaSizeRequest(fmt) => self.write(fmt(self.size.into()).into_bytes()),
                Event::ClipboardStore(_, text) => out.push(Notice::Clipboard(text)),
                Event::ChildExit(_) | Event::Exit if !self.exited => {
                    self.exited = true;
                    out.push(Notice::Exited);
                }
                _ => {}
            }
        }
        out
    }

    /// The text on the screen now, a line at a time, without the blanks after each.
    pub fn screen_text(&self) -> Vec<String> {
        let term = self.term.lock();
        let grid = term.grid();
        (0..grid.screen_lines()).map(|l| (0..grid.columns()).map(|c| grid[alacritty_terminal::index::Line(l as i32)][alacritty_terminal::index::Column(c)].c).collect::<String>().trim_end().to_string()).collect()
    }

    /// The last `most` lines of the scrollback and the screen together, without the blanks after
    /// each line or the empty lines below the last one written.
    pub fn last_lines(&self, most: usize) -> Vec<String> {
        let term = self.term.lock();
        let grid = term.grid();
        let (top, bottom) = (-(grid.history_size() as i32), grid.screen_lines() as i32);
        let from = top.max(bottom.saturating_sub(most.saturating_add(grid.screen_lines()) as i32));
        let mut lines: Vec<String> = (from..bottom).map(|l| (0..grid.columns()).map(|c| grid[alacritty_terminal::index::Line(l)][alacritty_terminal::index::Column(c)].c).collect::<String>().trim_end().to_string()).collect();
        while lines.last().is_some_and(String::is_empty) {
            lines.pop();
        }
        lines.split_off(lines.len().saturating_sub(most))
    }

    /// The program's current folder. None when the program isn't on this machine.
    pub fn cwd(&self) -> Option<PathBuf> {
        if self.pid == 0 {
            return None;
        }
        rivet_xdg::system::folder(self.pid)
    }

    /// Whether a program other than the shell is running in front (worth asking before closing).
    pub fn busy(&self) -> bool {
        if self.exited || self.pid == 0 {
            return false;
        }
        rivet_xdg::system::front_group(self.pid).is_some_and(|g| g != self.pid)
    }

    /// The name of what's running in front (the shell, or the program it started).
    pub fn foreground(&self) -> Option<String> {
        if self.pid == 0 {
            return None;
        }
        let pid = rivet_xdg::system::front_group(self.pid).unwrap_or(self.pid);
        Some(rivet_xdg::system::process(pid)?.name)
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        // A program somewhere else is ended by whoever carries it: there's no process here, and
        // process id 0 would mean this program's own group.
        if let Link::Pty(sender) = &self.link {
            let _ = sender.send(ToPty::Shutdown);
            self.stop.store(true, Ordering::Relaxed);
            // The shell gets a hangup, as when a terminal window closes.
            unsafe {
                libc::kill(self.pid as i32, libc::SIGHUP);
            }
        }
        // A long scrollback is freed in many small pieces that the allocator keeps for itself, so
        // the app would stay at its largest size after the pane is gone. Once the reader thread
        // and this session have let go of the screen, ask for the free memory to go back to the
        // system (one trim for all the panes of a closing window).
        let Some(reader) = self.reader.take() else { return };
        let term = Arc::downgrade(&self.term);
        let _ = std::thread::Builder::new().name("terminal cleanup".into()).spawn(move || {
            drop(reader.join());
            for _ in 0..100 {
                if term.strong_count() == 0 {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            rivet_mem::alloc::trim_soon();
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn the_end_is_known_without_polling() {
        let spawn = Spawn { program: Some(("true".into(), Vec::new())), ..Default::default() };
        let size = Size { cols: 80, lines: 24, cell_w: 8, cell_h: 16 };
        let session = Session::spawn(&spawn, size, None).unwrap();
        let (tx, rx) = channel();
        session.on_exit(move || {
            let _ = tx.send(());
        });
        // Nothing polls the session, as when its window is covered and gets no frames.
        rx.recv_timeout(Duration::from_secs(10)).expect("the hook runs when the program ends");
        assert!(session.ended() && !session.exited);
        // A hook set after the end runs at once.
        let (tx, rx) = channel();
        session.on_exit(move || {
            let _ = tx.send(());
        });
        assert!(rx.try_recv().is_ok());
    }

    #[test]
    fn a_session_with_no_pseudo_terminal_here_is_fed_bytes_and_hands_back_typing_and_sizes() {
        let size = Size { cols: 40, lines: 6, cell_w: 8, cell_h: 16 };
        let colors = crate::TermColors::from_theme(egui::Color32::BLACK, egui::Color32::WHITE, egui::Color32::BLUE);
        let (tx, rx) = channel();
        let (mut session, mut feed) = Session::remote(1000, size, None, move |out| {
            let _ = tx.send(out);
        });
        assert_eq!(session.pid, 0);
        assert!(session.cwd().is_none() && !session.busy() && session.foreground().is_none(), "nothing of this machine's is asked about a program that isn't on it");

        // Output arrives in pieces, an escape sequence split across two of them, from a thread.
        let fed = std::thread::spawn(move || {
            feed.feed(b"rivet@nova:~$ echo hi\r\nhi\r\n\x1b[1;3");
            feed.feed(b"1mred\x1b[0m\x1b]0;nova\x07\x1b[6n");
            feed
        });
        let mut feed = fed.join().unwrap();
        assert_eq!(session.screen_text()[..3], ["rivet@nova:~$ echo hi", "hi", "red"]);
        let notices = session.poll(0.0, &colors);
        assert_eq!(notices, [Notice::Title("nova".into())]);
        assert_eq!(rx.try_recv(), Ok(Out::Input(b"\x1b[3;4R".to_vec())), "the terminal's own answer (where the cursor is) goes back to the program");

        // Typing and a new size are handed out, not written to anything here.
        session.write(b"ls\r".to_vec());
        assert_eq!(rx.try_recv(), Ok(Out::Input(b"ls\r".to_vec())));
        let wider = Size { cols: 100, lines: 30, ..size };
        session.resize(wider);
        assert_eq!(rx.try_recv(), Ok(Out::Resize(wider)));
        session.resize(wider);
        assert!(rx.try_recv().is_err(), "the same size again says nothing");
        assert_eq!(session.term.lock().grid().columns(), 100);

        // The end is known at once, and to a window that polls.
        let (done, was_done) = channel();
        session.on_exit(move || {
            let _ = done.send(());
        });
        assert!(!session.ended());
        feed.end();
        assert!(session.ended() && was_done.try_recv().is_ok());
        assert_eq!(session.poll(0.0, &colors), [Notice::Exited]);
        // Dropping it signals no process: this test is still here afterwards.
        drop(session);
    }

    #[test]
    fn the_picture_query_is_answered_before_the_device_attributes() {
        // How programs find out whether pictures work: the query, then a request every
        // terminal answers. The query's answer has to come first.
        let size = Size { cols: 40, lines: 6, cell_w: 9, cell_h: 18 };
        let colors = crate::TermColors::from_theme(egui::Color32::BLACK, egui::Color32::WHITE, egui::Color32::BLUE);
        let (tx, rx) = channel();
        let (mut session, mut feed) = Session::remote(1000, size, None, move |out| {
            let _ = tx.send(out);
        });
        feed.feed(b"\x1b_Gi=31,s=1,v=1,a=q,t=d,f=24;AAAA\x1b\\\x1b[16t\x1b[c");
        session.poll(0.0, &colors);
        let answers: Vec<Out> = rx.try_iter().collect();
        assert_eq!(answers[..2], [Out::Input(b"\x1b_Gi=31;OK\x1b\\".to_vec()), Out::Input(b"\x1b[6;18;9t".to_vec())]);
        assert_eq!(answers[2], Out::Input(b"\x1b[?62;22c".to_vec()));
        // The cell size follows the window's.
        session.resize(Size { cols: 50, cell_w: 10, cell_h: 20, ..size });
        feed.feed(b"\x1b[16t");
        session.poll(0.0, &colors);
        assert_eq!(rx.try_iter().last(), Some(Out::Input(b"\x1b[6;20;10t".to_vec())));
    }

    #[test]
    fn a_local_program_can_show_a_picture() {
        // A picture sent by a program in this machine's pseudo-terminal lands on its screen.
        let script = "printf '\\033_Ga=T,i=3,f=24,s=1,v=1;AAAA\\033\\\\'; printf 'done'";
        let spawn = Spawn { program: Some(("sh".into(), vec!["-c".into(), script.into()])), ..Default::default() };
        let size = Size { cols: 20, lines: 4, cell_w: 8, cell_h: 16 };
        let session = Session::spawn(&spawn, size, None).unwrap();
        let (tx, rx) = channel();
        session.on_exit(move || {
            let _ = tx.send(());
        });
        rx.recv_timeout(Duration::from_secs(10)).unwrap();
        assert_eq!(session.screen_text()[0], " done", "the cursor moved past the picture");
        let term = session.term.lock();
        assert_eq!(session.graphics.lock().unwrap().shown(&*term).into_values().collect::<Vec<_>>(), [(0, 0)]);
    }
}
