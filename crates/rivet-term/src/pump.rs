//! A program's output on its way to the screen. Graphics commands (`ESC _ G … ESC \`) are taken
//! out and given to [Graphics] at the point in the output they were sent, with everything before
//! them already on the screen, since alacritty_terminal's parser drops them. The rest goes to
//! that parser. A request for the cell's size in pixels (`CSI 16 t`), which programs ask before
//! sending pictures and alacritty_terminal doesn't answer, is answered here, and so is the
//! request for the terminal's attributes (`CSI c`): alacritty_terminal's answer (`CSI ? 6 c`)
//! is one that kitty's own tools wait past, timing out.

use std::sync::{Arc, Mutex};

use alacritty_terminal::event::EventListener;
use alacritty_terminal::term::Term;
use alacritty_terminal::vte::ansi::{Processor, StdSyncHandler};

use crate::graphics::Graphics;

const ESC: u8 = 0x1b;

/// Where the scan is in an escape code.
#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    Text,
    Escape,
    /// In a control sequence, with its parameters kept in `csi`.
    Csi,
    /// In an application program command, kept in `apc`.
    Apc,
    /// An escape inside one: its end (`ESC \`) or something else that cuts it short.
    ApcEscape,
}

/// Runs a program's output into the screen.
pub struct Pump {
    parser: Processor<StdSyncHandler>,
    state: State,
    csi: Vec<u8>,
    /// Where in `out` the control sequence being read starts.
    csi_at: usize,
    apc: Vec<u8>,
    /// The command grew past what a picture may be, and is dropped.
    over: bool,
    /// Output for the parser, given to it before each command and at the end of each feed.
    out: Vec<u8>,
    pub graphics: Arc<Mutex<Graphics>>,
    /// Sends an answer to the program, in order with the terminal's own answers.
    reply: Box<dyn Fn(String) + Send>,
}

impl Pump {
    pub fn new(graphics: Arc<Mutex<Graphics>>, reply: impl Fn(String) + Send + 'static) -> Pump {
        Pump { parser: Processor::new(), state: State::Text, csi: Vec::new(), csi_at: 0, apc: Vec::new(), over: false, out: Vec::new(), graphics, reply: Box::new(reply) }
    }

    /// Takes bytes the program printed, in order.
    pub fn feed<T: EventListener>(&mut self, term: &mut Term<T>, bytes: &[u8]) {
        let mut rest = bytes;
        while !rest.is_empty() {
            if self.state == State::Text {
                // Plain output goes through in one piece, up to the next escape.
                match rest.iter().position(|b| *b == ESC) {
                    Some(i) => {
                        self.out.extend_from_slice(&rest[..i]);
                        self.state = State::Escape;
                        rest = &rest[i + 1..];
                    }
                    None => {
                        self.out.extend_from_slice(rest);
                        rest = &[];
                    }
                }
                continue;
            }
            self.step(term, rest[0]);
            rest = &rest[1..];
        }
        // A control sequence cut off at the end waits for the rest, so it can be answered here.
        if self.state == State::Csi {
            let tail = self.out.split_off(self.csi_at);
            self.flush(term);
            self.out = tail;
            self.csi_at = 0;
        } else {
            self.flush(term);
        }
    }

    fn step<T: EventListener>(&mut self, term: &mut Term<T>, b: u8) {
        match self.state {
            State::Text if b == ESC => self.state = State::Escape,
            State::Text => self.out.push(b),
            State::Escape => match b {
                b'_' => {
                    self.flush(term);
                    self.apc.clear();
                    self.over = false;
                    self.state = State::Apc;
                }
                ESC => self.out.push(ESC),
                b'[' => {
                    self.csi_at = self.out.len();
                    self.out.extend_from_slice(&[ESC, b]);
                    self.csi.clear();
                    self.state = State::Csi;
                }
                _ => {
                    self.out.extend_from_slice(&[ESC, b]);
                    self.state = State::Text;
                }
            },
            State::Csi => {
                if b == ESC {
                    self.state = State::Escape;
                    return;
                }
                self.out.push(b);
                match b {
                    0x40..=0x7e => {
                        self.state = State::Text;
                        if b == b't' && self.csi == b"16" {
                            self.flush(term);
                            let (w, h) = self.graphics.lock().unwrap_or_else(|e| e.into_inner()).cell;
                            (self.reply)(format!("\x1b[6;{h};{w}t"));
                        }
                        // The terminal's attributes: a VT220 with color (no sixels).
                        if b == b'c' && (self.csi.is_empty() || self.csi == b"0") {
                            self.out.truncate(self.csi_at);
                            self.flush(term);
                            (self.reply)("\x1b[?62;22c".into());
                        }
                    }
                    0x20..=0x3f if self.csi.len() < 16 => self.csi.push(b),
                    // Not a sequence worth holding back any longer.
                    _ if self.out.len() - self.csi_at > 256 => self.state = State::Text,
                    _ => {}
                }
            }
            State::Apc => match b {
                ESC => self.state = State::ApcEscape,
                // Cancel and substitute end it, with nothing done.
                0x18 | 0x1a => self.state = State::Text,
                _ if self.apc.len() < crate::graphics::QUOTA / 3 * 4 + 8192 => self.apc.push(b),
                _ => self.over = true,
            },
            State::ApcEscape => {
                if b == b'\\' {
                    self.state = State::Text;
                    self.command(term);
                } else {
                    // Cut short: the escape starts something else.
                    self.state = State::Escape;
                    self.step(term, b);
                }
            }
        }
    }

    fn command<T: EventListener>(&mut self, term: &mut Term<T>) {
        if !self.over && self.apc.first() == Some(&b'G') {
            let answer = self.graphics.lock().unwrap_or_else(|e| e.into_inner()).command(term, &self.apc[1..]);
            if let Some(a) = answer {
                (self.reply)(a);
            }
        }
        if self.apc.capacity() > 1 << 20 {
            self.apc = Vec::new();
        } else {
            self.apc.clear();
        }
    }

    fn flush<T: EventListener>(&mut self, term: &mut Term<T>) {
        if !self.out.is_empty() {
            self.parser.advance(term, &self.out);
            self.out.clear();
        }
        if self.out.capacity() > 1 << 20 {
            self.out = Vec::new();
        }
    }

    /// When a program's held-back redraw (synchronized output) must be shown anyway.
    pub fn sync_deadline(&self) -> Option<std::time::Instant> {
        self.parser.sync_timeout().sync_timeout()
    }

    /// Whether output is being held back for a redraw (so the window needn't wake yet).
    pub fn holding(&self) -> bool {
        self.sync_deadline().is_some()
    }

    /// Show what a program held back.
    pub fn stop_sync<T: EventListener>(&mut self, term: &mut Term<T>) {
        self.parser.stop_sync(term);
    }
}
