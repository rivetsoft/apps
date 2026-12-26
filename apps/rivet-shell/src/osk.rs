//! The on-screen keyboard: a layer surface that types into whatever has the keyboard, through
//! the compositor's virtual keyboard (zwp_virtual_keyboard_v1). Its keys are the person's own
//! layout, read from the keymap the compositor hands every client, so the letters on it are the
//! letters it types, in any layout. Shift, Ctrl, Alt, Super and AltGr are sticky: one click holds
//! one for the next key, a second keeps it, a third lets go. A held key repeats, because the
//! key really is held down for as long as the pointer is.
//!
//! On a touchscreen each finger is its own: a key goes down as its finger lands, and a second
//! finger landing before the first has lifted types the first key and then its own, so two
//! thumbs can run ahead of each other and nothing is lost or swapped.
//!
//! It comes up from its panel item, 'rivet-shell msg osk' and, where the compositor has
//! input-method-v2 and no other input method runs, when a text field takes the keyboard.
//! Design in docs/accessibility.md.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};
use rivet_i18n::t;
use rivet_look::a11y::{Access, Role};
use rivet_look::fonts::ui_font;
use rivet_look::palette::{mix, on_fill};
use rivet_look::style::Style;
use xkbcommon::xkb;

use crate::config::Settings;

/// The keys' numbers, as evdev and the virtual keyboard count them (a keymap's are 8 higher).
const ESC: u32 = 1;
const BACKSPACE: u32 = 14;
const TAB: u32 = 15;
const ENTER: u32 = 28;
const CAPS: u32 = 58;
const SPACE: u32 = 57;
const LSGT: u32 = 86;

/// The sizes the keyboard comes in, as a percentage.
pub const SIZES: [u32; 5] = [70, 85, 100, 120, 140];
/// How long the pointer rests on a key before it types, in milliseconds.
pub const DWELLS: [u32; 4] = [500, 800, 1200, 2000];

/// A key's height at 100%, the strip of controls above the keys, and the room around them.
const ROW: f32 = 46.0;
const HEAD: f32 = 30.0;
const PAD: f32 = 8.0;
const GAP: f32 = 4.0;
/// How wide a floating keyboard is at 100%, and the widest a docked one's keys spread.
const FLOAT_W: f32 = 760.0;
const DOCK_W: f32 = 1000.0;

/// A key that holds for the keys after it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mod {
    Shift,
    Ctrl,
    Alt,
    Super,
    AltGr,
}

impl Mod {
    const ALL: [Mod; 5] = [Mod::Shift, Mod::Ctrl, Mod::Alt, Mod::Super, Mod::AltGr];

    fn code(self) -> u32 {
        match self {
            Mod::Shift => 42,
            Mod::Ctrl => 29,
            Mod::Alt => 56,
            Mod::Super => 125,
            Mod::AltGr => 100,
        }
    }

    fn at(self) -> usize {
        Mod::ALL.iter().position(|m| *m == self).unwrap_or(0)
    }

    /// The word on the key.
    fn word(self) -> &'static str {
        match self {
            Mod::Shift => t!("osk-shift"),
            Mod::Ctrl => t!("osk-ctrl"),
            Mod::Alt => "Alt",
            Mod::Super => "Super",
            Mod::AltGr => "AltGr",
        }
    }
}

/// How a sticky key stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Stick {
    #[default]
    Off,
    /// For the next key.
    Once,
    /// Until it's clicked again.
    Kept,
}

/// A key with a name of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Name {
    Esc,
    Backspace,
    Tab,
    Enter,
    Space,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    PageUp,
    PageDown,
    Insert,
    Delete,
    F(u8),
}

impl Name {
    fn code(self) -> u32 {
        match self {
            Name::Esc => ESC,
            Name::Backspace => BACKSPACE,
            Name::Tab => TAB,
            Name::Enter => ENTER,
            Name::Space => SPACE,
            Name::Home => 102,
            Name::Up => 103,
            Name::PageUp => 104,
            Name::Left => 105,
            Name::Right => 106,
            Name::End => 107,
            Name::Down => 108,
            Name::PageDown => 109,
            Name::Insert => 110,
            Name::Delete => 111,
            Name::F(n @ 1..=10) => 58 + n as u32,
            Name::F(11) => 87,
            Name::F(_) => 88,
        }
    }

    /// What a screen reader calls it.
    fn said(self) -> String {
        match self {
            Name::Esc => t!("osk-escape").into(),
            Name::Backspace => t!("osk-backspace").into(),
            Name::Tab => t!("osk-tab").into(),
            Name::Enter => t!("osk-enter").into(),
            Name::Space => t!("osk-space").into(),
            Name::Left => t!("osk-left").into(),
            Name::Right => t!("osk-right").into(),
            Name::Up => t!("osk-up").into(),
            Name::Down => t!("osk-down").into(),
            Name::Home => t!("osk-home").into(),
            Name::End => t!("osk-end").into(),
            Name::PageUp => t!("osk-page-up").into(),
            Name::PageDown => t!("osk-page-down").into(),
            Name::Insert => t!("osk-insert").into(),
            Name::Delete => t!("osk-delete").into(),
            Name::F(n) => format!("F{n}"),
        }
    }

    /// The word on the key (none: it is drawn).
    fn word(self) -> Option<String> {
        Some(match self {
            Name::Esc => "Esc".into(),
            Name::Tab => "Tab".into(),
            Name::Enter => t!("osk-enter").into(),
            Name::Home => t!("osk-home").into(),
            Name::End => t!("osk-end").into(),
            Name::PageUp => t!("osk-page-up-short").into(),
            Name::PageDown => t!("osk-page-down-short").into(),
            Name::Insert => t!("osk-insert-short").into(),
            Name::Delete => t!("osk-delete-short").into(),
            Name::F(n) => format!("F{n}"),
            Name::Backspace | Name::Space | Name::Left | Name::Right | Name::Up | Name::Down => return None,
        })
    }
}

/// What a key is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum What {
    /// A key of the layout, by its number: it shows what the layout types with it.
    Code(u32),
    Named(Name),
    Mod(Mod),
    Caps,
    /// A character, wherever the layout has it.
    Sym(char),
    /// To the symbols, or back to the letters.
    Page,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Key {
    pub what: What,
    /// How wide it is, in keys.
    pub w: f32,
}

fn key(what: What, w: f32) -> Key {
    Key { what, w }
}

/// Which keys a character takes: plain, with Shift, with AltGr, or with both.
type Combo = u8;
const SHIFT: Combo = 1;
const ALTGR: Combo = 2;

/// The person's layout: what each key types, and where each character is.
pub struct Board {
    labels: HashMap<u32, [String; 4]>,
    places: HashMap<char, (u32, Combo)>,
    /// The layout has a third level, so the keyboard has an AltGr key.
    pub altgr: bool,
    /// The layout needs the key between the left Shift and the first letter.
    pub iso: bool,
    /// The keymap as text, for the virtual keyboard.
    pub keymap: String,
}

/// What a dead key shows: the accent on its own.
fn dead(name: &str) -> &'static str {
    match name {
        "dead_acute" => "´",
        "dead_grave" => "`",
        "dead_circumflex" => "^",
        "dead_tilde" => "~",
        "dead_diaeresis" => "¨",
        "dead_cedilla" => "¸",
        "dead_caron" => "ˇ",
        "dead_abovering" => "°",
        "dead_macron" => "¯",
        "dead_breve" => "˘",
        "dead_abovedot" => "˙",
        "dead_doubleacute" => "˝",
        "dead_ogonek" => "˛",
        _ => "",
    }
}

impl Board {
    /// From a keymap as the compositor sends it, on the layout in use (its group).
    pub fn from_text(text: &str, group: u32) -> Option<Board> {
        let context = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
        let keymap = xkb::Keymap::new_from_string(&context, text.trim_end_matches('\0').to_string(), xkb::KEYMAP_FORMAT_TEXT_V1, xkb::KEYMAP_COMPILE_NO_FLAGS)?;
        Some(Board::of(&keymap, group))
    }

    /// From a layout's name ("de", "fr"), read from the system's layouts: for a picture or a
    /// check, and where the compositor sent no keymap.
    pub fn from_names(layout: &str, variant: &str) -> Option<Board> {
        let context = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
        let keymap = xkb::Keymap::new_from_names(&context, "", "", layout, variant, None, xkb::KEYMAP_COMPILE_NO_FLAGS)?;
        Some(Board::of(&keymap, 0))
    }

    /// The layout the session's environment names, else a US one.
    pub fn from_env() -> Option<Board> {
        let layout = std::env::var("XKB_DEFAULT_LAYOUT").unwrap_or_default();
        let layout = layout.split(',').next().unwrap_or_default().trim();
        let variant = std::env::var("XKB_DEFAULT_VARIANT").unwrap_or_default();
        let variant = variant.split(',').next().unwrap_or_default().trim();
        Board::from_names(if layout.is_empty() { "us" } else { layout }, variant).or_else(|| Board::from_names("us", ""))
    }

    fn of(keymap: &xkb::Keymap, group: u32) -> Board {
        let mut labels: HashMap<u32, [String; 4]> = HashMap::new();
        let mut places: HashMap<char, (u32, Combo)> = HashMap::new();
        for combo in 0..4u8 {
            let mut state = xkb::State::new(keymap);
            state.update_mask(0, 0, 0, 0, 0, group);
            if combo & SHIFT != 0 {
                state.update_key(xkb::Keycode::new(Mod::Shift.code() + 8), xkb::KeyDirection::Down);
            }
            if combo & ALTGR != 0 {
                state.update_key(xkb::Keycode::new(Mod::AltGr.code() + 8), xkb::KeyDirection::Down);
            }
            for code in 1..=120u32 {
                let kc = xkb::Keycode::new(code + 8);
                let sym = state.key_get_one_sym(kc);
                let typed = state.key_get_utf8(kc);
                let mut chars = typed.chars();
                let text = match (chars.next(), chars.next()) {
                    (Some(c), None) if !c.is_control() && c != ' ' => c.to_string(),
                    _ => dead(&xkb::keysym_get_name(sym)).to_string(),
                };
                let row = labels.entry(code).or_default();
                // With AltGr it types what it does without: the layout has no third level there.
                if text.is_empty() || (combo & ALTGR != 0 && row[(combo & SHIFT) as usize] == text) {
                    continue;
                }
                // Only the main block's keys: a digit is on the number row, not the keypad.
                if let (true, Some(c)) = (text == typed && (code < 60 || code == LSGT), text.chars().next()) {
                    places.entry(c).or_insert((code, combo));
                }
                row[combo as usize] = text;
            }
        }
        let main = |code: &u32| (2..=13).contains(code) || (16..=27).contains(code) || (30..=41).contains(code) || (43..=53).contains(code);
        let altgr = labels.iter().any(|(code, row)| main(code) && !row[ALTGR as usize].is_empty());
        let extra = labels.get(&LSGT).map(|r| r[0].clone()).unwrap_or_default();
        let iso = !extra.is_empty() && !labels.iter().any(|(code, row)| main(code) && (row[0] == extra || row[1] == extra));
        Board { labels, places, altgr, iso, keymap: keymap.get_as_string(xkb::KEYMAP_FORMAT_TEXT_V1) }
    }

    /// What a key types with these held, as it shows on the key.
    pub fn label(&self, code: u32, combo: Combo, caps: bool) -> String {
        let Some(row) = self.labels.get(&code) else { return String::new() };
        let mut text = row[combo as usize].clone();
        if text.is_empty() && combo & ALTGR != 0 {
            text = row[(combo & SHIFT) as usize].clone();
        }
        let mut chars = text.chars();
        if let (true, Some(c), None) = (caps, chars.next(), chars.next())
            && c.is_alphabetic()
        {
            // Caps Lock with Shift gives the small letter again.
            let turned: String = if c.is_lowercase() { c.to_uppercase().collect() } else { c.to_lowercase().collect() };
            if turned.chars().count() == 1 {
                return turned;
            }
        }
        text
    }

    /// The key a character is on, and what is held with it.
    pub fn place(&self, c: char) -> Option<(u32, Combo)> {
        self.places.get(&c).copied()
    }

    /// The letters: the layout's own rows, as on a keyboard.
    pub fn letters(&self) -> Vec<Vec<Key>> {
        let codes = |r: std::ops::RangeInclusive<u32>| r.map(|c| key(What::Code(c), 1.0)).collect::<Vec<_>>();
        let mut rows = Vec::new();
        let mut r = vec![key(What::Named(Name::Esc), 1.0), key(What::Code(41), 1.0)];
        r.extend(codes(2..=13));
        r.push(key(What::Named(Name::Backspace), 2.0));
        rows.push(r);
        let mut r = vec![key(What::Named(Name::Tab), 1.5)];
        r.extend(codes(16..=27));
        r.push(key(What::Code(43), 1.5));
        r.push(key(What::Named(Name::Delete), 1.0));
        rows.push(r);
        let mut r = vec![key(What::Caps, 1.75)];
        r.extend(codes(30..=40));
        r.push(key(What::Named(Name::Enter), 3.25));
        rows.push(r);
        let mut r = if self.iso { vec![key(What::Mod(Mod::Shift), 1.25), key(What::Code(LSGT), 1.0)] } else { vec![key(What::Mod(Mod::Shift), 2.25)] };
        r.extend(codes(44..=53));
        r.push(key(What::Mod(Mod::Shift), 2.75));
        r.push(key(What::Named(Name::Up), 1.0));
        rows.push(r);
        rows.push(self.bottom(vec![key(What::Named(Name::Space), if self.altgr { 4.5 } else { 5.75 })]));
        rows
    }

    /// The last row: the page key and the sticky keys, what the page puts in the middle, and the arrows.
    fn bottom(&self, middle: Vec<Key>) -> Vec<Key> {
        let mut r = vec![key(What::Page, 1.5), key(What::Mod(Mod::Ctrl), 1.25), key(What::Mod(Mod::Super), 1.25), key(What::Mod(Mod::Alt), 1.25)];
        r.extend(middle);
        if self.altgr {
            r.push(key(What::Mod(Mod::AltGr), 1.25));
        }
        r.extend([Name::Left, Name::Down, Name::Right].map(|n| key(What::Named(n), 1.0)));
        r
    }

    /// The symbols page: the function keys, the signs the layout can type, and the keys that
    /// move through a text.
    pub fn symbols(&self) -> Vec<Vec<Key>> {
        let signs = |text: &str| text.chars().filter(|c| self.place(*c).is_some()).map(|c| key(What::Sym(c), 1.0)).collect::<Vec<_>>();
        let mut rows = Vec::new();
        let mut r = vec![key(What::Named(Name::Esc), 1.0)];
        r.extend((1..=12).map(|n| key(What::Named(Name::F(n)), 1.0)));
        r.push(key(What::Named(Name::Backspace), 2.0));
        rows.push(r);
        let mut r = vec![key(What::Named(Name::Tab), 1.5)];
        r.extend(signs("!@#$%^&*()_+="));
        r.push(key(What::Named(Name::Delete), 1.5));
        rows.push(r);
        let mut r = signs("-/\\|:;'\"`~€£");
        r.push(key(What::Named(Name::Enter), 3.0));
        rows.push(r);
        let mut r = signs("[]{}<>,.?§°µ");
        r.push(key(What::Named(Name::PageUp), 1.5));
        r.push(key(What::Named(Name::Up), 1.0));
        r.push(key(What::Named(Name::PageDown), 1.5));
        rows.push(r);
        rows.push(self.bottom([Name::Home, Name::End, Name::Insert].map(|n| key(What::Named(n), 1.5)).to_vec()));
        rows
    }
}

/// What the keyboard asks of the shell.
#[derive(Clone, Debug, PartialEq)]
pub enum Out {
    /// A key goes down (true) or comes up, by its evdev number.
    Key(u32, bool),
    Hide,
    /// Docked along the bottom, or floating.
    Float(bool),
    /// One size smaller (-1) or larger.
    Size(i32),
    /// A drag took hold of the grip.
    Grab,
    /// The grip is held: the keyboard follows the pointer.
    Drag,
    /// The drag ended.
    Moved,
}

/// A key the pointer rests on, for dwell typing.
struct Dwell {
    key: usize,
    since: Instant,
    /// Where it typed: resting on there doesn't type again until the pointer moves.
    typed_at: Option<Pos2>,
}

/// The keyboard as it stands.
#[derive(Default)]
pub struct Osk {
    pub board: Option<Board>,
    /// On screen.
    pub shown: bool,
    /// Because a text field took the keyboard: it goes when the field lets go.
    pub auto: bool,
    symbols: bool,
    stick: [Stick; 5],
    pub caps: bool,
    /// The key held down by the pointer, and the keys that went down with it.
    held: Option<(usize, Vec<u32>)>,
    /// The finger holding that key, on a touchscreen.
    finger: Option<u64>,
    dwell: Option<Dwell>,
}

/// The size of the keyboard's surface in points: across (none: the screen's width) and down.
pub fn size(s: &Settings) -> (Option<u32>, u32) {
    let k = s.osk_size as f32 / 100.0;
    let h = (HEAD + PAD * 2.0 + 5.0 * ROW * k + 4.0 * GAP).round() as u32;
    (s.osk_float.then(|| (FLOAT_W * k + PAD * 2.0).round() as u32), h)
}

/// Where a point on a floating keyboard is on its screen, as its margins count: from the left
/// and from the bottom. `at` is the keyboard's place (`osk_x`, `osk_y`), `h` its height.
pub fn on_screen(at: (i32, i32), h: u32, local: Pos2) -> (f32, f32) {
    (at.0 as f32 + local.x, at.1 as f32 + h as f32 - local.y)
}

/// A floating keyboard's place kept on its screen: all of it when it fits, else its top left.
pub fn clamp(at: (i32, i32), size: (u32, u32), screen: (u32, u32)) -> (i32, i32) {
    let room = |screen: u32, size: u32| (screen as i32 - size as i32).max(0);
    (at.0.clamp(0, room(screen.0, size.0)), at.1.clamp(0, room(screen.1, size.1)))
}

/// Where a drag puts the keyboard: where it was when the grip was taken, moved as far as the
/// pointer has moved on screen since, kept on the screen when that's known.
pub fn dragged(from: (i32, i32), grab: (f32, f32), now: (f32, f32), size: (u32, u32), screen: Option<(u32, u32)>) -> (i32, i32) {
    let at = (from.0 + (now.0 - grab.0).round() as i32, from.1 + (now.1 - grab.1).round() as i32);
    match screen {
        Some(screen) => clamp(at, size, screen),
        None => (at.0.max(0), at.1.max(0)),
    }
}

/// The next size up or down from this one.
pub fn step_size(now: u32, by: i32) -> u32 {
    let at = SIZES.iter().position(|s| *s >= now).unwrap_or(SIZES.len() - 1) as i32;
    SIZES[(at + by).clamp(0, SIZES.len() as i32 - 1) as usize]
}

impl Osk {
    fn combo(&self) -> Combo {
        (if self.stick[Mod::Shift.at()] != Stick::Off { SHIFT } else { 0 }) | (if self.stick[Mod::AltGr.at()] != Stick::Off { ALTGR } else { 0 })
    }

    /// The keys that go down, in order, for this key: the sticky keys held, then the key.
    fn presses(&self, what: What) -> Vec<u32> {
        let Some(board) = &self.board else { return Vec::new() };
        let held = |m: Mod| self.stick[m.at()] != Stick::Off;
        let mut mods: Vec<Mod> = [Mod::Ctrl, Mod::Alt, Mod::Super].into_iter().filter(|m| held(*m)).collect();
        let code = match what {
            What::Code(c) => {
                mods.extend([Mod::Shift, Mod::AltGr].into_iter().filter(|m| held(*m)));
                c
            }
            What::Named(n) => {
                mods.extend([Mod::Shift].into_iter().filter(|m| held(*m)));
                n.code()
            }
            What::Sym(c) => {
                let Some((code, combo)) = board.place(c) else { return Vec::new() };
                if combo & SHIFT != 0 {
                    mods.push(Mod::Shift);
                }
                if combo & ALTGR != 0 {
                    mods.push(Mod::AltGr);
                }
                code
            }
            What::Caps => CAPS,
            What::Mod(_) | What::Page => return Vec::new(),
        };
        mods.into_iter().map(Mod::code).chain([code]).collect()
    }

    /// After a key was typed: the sticky keys held for one key let go.
    fn typed(&mut self, what: What) {
        if what == What::Caps {
            self.caps = !self.caps;
            return;
        }
        for s in &mut self.stick {
            if *s == Stick::Once {
                *s = Stick::Off;
            }
        }
    }

    fn down(&mut self, idx: usize, what: What, out: &mut Vec<Out>) {
        let codes = self.presses(what);
        out.extend(codes.iter().map(|c| Out::Key(*c, true)));
        self.held = Some((idx, codes));
    }

    /// Let go of the key the pointer held.
    pub fn up(&mut self, what: Option<What>, out: &mut Vec<Out>) {
        if let Some((_, codes)) = self.held.take() {
            out.extend(codes.iter().rev().map(|c| Out::Key(*c, false)));
            if let Some(what) = what {
                self.typed(what);
            }
        }
    }

    /// A finger on a touchscreen came down on this key (none: beside them all), moved, or
    /// lifted. A key that types is down while its finger is, until the next finger lands;
    /// a sticky key and the page key turn as the finger lands.
    fn touched(&mut self, id: u64, phase: egui::TouchPhase, on: Option<(usize, What)>, flat: &[(What, Rect)], out: &mut Vec<Out>) {
        let held_what = |osk: &Osk| osk.held.as_ref().and_then(|(i, _)| flat.get(*i)).map(|f| f.0);
        match phase {
            egui::TouchPhase::Start => {
                let Some((idx, what)) = on else { return };
                let what_held = held_what(self);
                self.up(what_held, out);
                self.finger = None;
                if matches!(what, What::Mod(_) | What::Page) {
                    self.tap(what, out);
                } else {
                    self.down(idx, what, out);
                    self.finger = Some(id);
                }
            }
            egui::TouchPhase::Move => {}
            egui::TouchPhase::End if self.finger == Some(id) => {
                let what_held = held_what(self);
                self.up(what_held, out);
                self.finger = None;
            }
            egui::TouchPhase::Cancel if self.finger == Some(id) => {
                self.up(None, out);
                self.finger = None;
            }
            egui::TouchPhase::End | egui::TouchPhase::Cancel => {}
        }
    }

    /// A key pressed and let go at once: a click from a screen reader, or a rest of the pointer.
    fn tap(&mut self, what: What, out: &mut Vec<Out>) {
        match what {
            What::Mod(m) => {
                let s = &mut self.stick[m.at()];
                *s = match *s {
                    Stick::Off => Stick::Once,
                    Stick::Once => Stick::Kept,
                    Stick::Kept => Stick::Off,
                };
            }
            What::Page => self.symbols = !self.symbols,
            _ => {
                let codes = self.presses(what);
                out.extend(codes.iter().map(|c| Out::Key(*c, true)));
                out.extend(codes.iter().rev().map(|c| Out::Key(*c, false)));
                if !codes.is_empty() {
                    self.typed(what);
                }
            }
        }
    }

    /// Type a text, a character at a time, for 'rivet-shell msg osk type TEXT': each character
    /// the layout has, on the key it is on.
    pub fn type_text(&mut self, text: &str) -> Vec<Out> {
        let mut out = Vec::new();
        for c in text.chars() {
            let what = match c {
                '\n' => What::Named(Name::Enter),
                '\t' => What::Named(Name::Tab),
                ' ' => What::Named(Name::Space),
                c => What::Sym(c),
            };
            self.tap(what, &mut out);
        }
        out
    }

    /// For a picture: a layout by name, on the symbols page, with Shift held or Ctrl kept, as
    /// the words in `how` ask ("symbols", "shift", "ctrl", "caps").
    pub fn for_shot(how: &str, layout: &str) -> Option<Osk> {
        let mut o = Osk { board: Some(Board::from_names(layout, "")?), shown: true, ..Default::default() };
        for word in how.split(',') {
            match word {
                "symbols" => o.symbols = true,
                "shift" => o.stick[Mod::Shift.at()] = Stick::Once,
                "ctrl" => o.stick[Mod::Ctrl.at()] = Stick::Kept,
                "caps" => o.caps = true,
                _ => {}
            }
        }
        Some(o)
    }

    /// When it goes off screen: nothing stays held.
    pub fn reset(&mut self) -> Vec<Out> {
        let mut out = Vec::new();
        self.up(None, &mut out);
        self.stick = Default::default();
        self.dwell = None;
        self.finger = None;
        out
    }

    fn rows(&self) -> Vec<Vec<Key>> {
        match &self.board {
            Some(b) if self.symbols => b.symbols(),
            Some(b) => b.letters(),
            None => Vec::new(),
        }
    }

    /// What a key shows, and what a screen reader calls it.
    fn words(&self, what: What) -> (String, String) {
        let board = self.board.as_ref();
        match what {
            What::Code(c) => {
                let l = board.map(|b| b.label(c, self.combo(), self.caps)).unwrap_or_default();
                (l.clone(), l)
            }
            What::Sym(c) => (c.to_string(), c.to_string()),
            What::Named(n) => (n.word().unwrap_or_default(), n.said()),
            What::Mod(m) => (m.word().to_string(), m.word().to_string()),
            What::Caps => (t!("osk-caps").to_string(), t!("osk-caps-lock").to_string()),
            What::Page => (if self.symbols { "abc" } else { "?123" }.to_string(), if self.symbols { t!("osk-letters") } else { t!("osk-symbols") }.to_string()),
        }
    }

    fn lit(&self, what: What) -> bool {
        match what {
            What::Mod(m) => self.stick[m.at()] != Stick::Off,
            What::Caps => self.caps,
            _ => false,
        }
    }
}

/// How a key is drawn.
struct Cap {
    hover: bool,
    down: bool,
    /// A sticky key that is held, or Caps Lock on.
    lit: bool,
    /// Kept until clicked again: marked with a line.
    kept: bool,
}

/// A key's face in the desktop's style; gives the color for what is on it.
fn cap(p: &egui::Painter, r: Rect, v: &egui::Visuals, style: Style, c: &Cap) -> Color32 {
    let accent = rivet_look::glass::with_alpha(v.selection.bg_fill, 1.0);
    let fg = v.text_color();
    let ink = match style {
        // Aged Beige: a raised button that presses in; a held one stays in.
        Style::Beige => {
            let b = rivet_look::beige::of(v);
            let bevel = if c.down || c.lit { rivet_look::beige::Bevel::Pressed } else { rivet_look::beige::Bevel::Raised };
            rivet_look::beige::paint_filled(p, r, if c.lit { b.light } else { b.face }, bevel, &b);
            b.text
        }
        // Glass: a well the desktop shows through, filled with the accent when held.
        Style::Glass => {
            let fill = (c.down || c.lit).then_some(accent);
            p.extend(rivet_look::glass::well_shapes(v, r, rivet_look::theme::r_button(), fill, c.hover, false));
            if fill.is_some() { on_fill(accent) } else { fg }
        }
        // Retro: square keys in outline, turned to the text's color when held.
        Style::Retro => {
            let fill = if c.down || c.lit {
                fg
            } else if c.hover {
                mix(v.panel_fill, fg, 0.14)
            } else {
                rivet_look::glass::with_alpha(v.panel_fill, 1.0)
            };
            p.rect_filled(r, rivet_look::theme::r_button(), fill);
            p.rect_stroke(r, rivet_look::theme::r_button(), Stroke::new(1.0, mix(v.panel_fill, fg, 0.55)), egui::StrokeKind::Inside);
            if c.down || c.lit { on_fill(fg) } else { fg }
        }
        Style::Modern => {
            let fill = if c.down || c.lit { accent } else { mix(rivet_look::glass::with_alpha(v.panel_fill, 1.0), fg, if c.hover { 0.2 } else { 0.1 }) };
            p.rect_filled(r, rivet_look::theme::r_button(), fill);
            if c.down || c.lit { on_fill(accent) } else { fg }
        }
    };
    if c.kept {
        let y = r.bottom() - 6.0;
        p.line_segment([Pos2::new(r.center().x - 8.0, y), Pos2::new(r.center().x + 8.0, y)], Stroke::new(2.0, ink));
    }
    ink
}

/// The drawn keys: arrows, Backspace and the space bar.
fn drawn(p: &egui::Painter, r: Rect, name: Name, ink: Color32, k: f32) {
    let c = r.center();
    let s = Stroke::new(1.6 * k.max(0.8), ink);
    let a = 5.0 * k;
    let arrow = |dir: Vec2| {
        let side = Vec2::new(-dir.y, dir.x);
        p.add(egui::Shape::convex_polygon(vec![c + dir * a, c - dir * a * 0.6 + side * a, c - dir * a * 0.6 - side * a], ink, Stroke::NONE));
    };
    match name {
        Name::Left => arrow(Vec2::new(-1.0, 0.0)),
        Name::Right => arrow(Vec2::new(1.0, 0.0)),
        Name::Up => arrow(Vec2::new(0.0, -1.0)),
        Name::Down => arrow(Vec2::new(0.0, 1.0)),
        Name::Backspace => {
            // An arrow to the left with a line behind it.
            p.line_segment([c + Vec2::new(-8.0, 0.0) * k, c + Vec2::new(9.0, 0.0) * k], s);
            p.line_segment([c + Vec2::new(-8.0, 0.0) * k, c + Vec2::new(-3.0, -5.0) * k], s);
            p.line_segment([c + Vec2::new(-8.0, 0.0) * k, c + Vec2::new(-3.0, 5.0) * k], s);
        }
        Name::Space => {
            let w = (r.width() * 0.3).min(60.0 * k);
            let y = c.y + 5.0 * k;
            p.line_segment([Pos2::new(c.x - w, y), Pos2::new(c.x + w, y)], s);
            p.line_segment([Pos2::new(c.x - w, y), Pos2::new(c.x - w, y - 4.0 * k)], s);
            p.line_segment([Pos2::new(c.x + w, y), Pos2::new(c.x + w, y - 4.0 * k)], s);
        }
        _ => {}
    }
}

/// The controls above the keys.
#[derive(Clone, Copy, PartialEq)]
pub enum Tool {
    Smaller,
    Larger,
    Float,
    Hide,
}

/// Draw the keyboard and take the pointer: what comes back is for the shell to send or do.
pub fn ui(ui: &mut egui::Ui, osk: &mut Osk, s: &Settings) -> Vec<Out> {
    let mut out = Vec::new();
    let v = ui.visuals().clone();
    let style = rivet_look::style::of(ui.ctx());
    let k = s.osk_size as f32 / 100.0;
    let full = ui.max_rect();
    let p = ui.painter().clone();
    // Docked, it is the screen's bottom edge: square, to the edges. Floating, a card.
    let radius = if !s.osk_float || style == Style::Beige {
        0.0
    } else if style == Style::Retro {
        4.0
    } else {
        14.0
    };
    let card = if s.osk_float { full.shrink(1.0) } else { full };
    crate::ui::surface(&p, card, &v, 0.97, radius as u8, s.border_popups || style == Style::Beige);
    let fg = v.text_color();
    let weak = v.weak_text_color();

    // ---- the strip of controls
    let head = Rect::from_min_max(card.min, Pos2::new(card.right(), card.top() + HEAD));
    let tools = [Tool::Smaller, Tool::Larger, Tool::Float, Tool::Hide];
    let mut x = head.right() - PAD;
    for tool in tools.into_iter().rev() {
        let r = Rect::from_min_max(Pos2::new(x - 28.0, head.top() + 3.0), Pos2::new(x, head.bottom() - 1.0));
        x -= 30.0;
        let tip = match tool {
            Tool::Smaller => t!("osk-smaller"),
            Tool::Larger => t!("osk-larger"),
            Tool::Float if s.osk_float => t!("osk-dock"),
            Tool::Float => t!("osk-float"),
            Tool::Hide => t!("osk-hide"),
        };
        let able = match tool {
            Tool::Smaller => s.osk_size > SIZES[0],
            Tool::Larger => s.osk_size < SIZES[SIZES.len() - 1],
            _ => true,
        };
        let resp = ui.interact(r, ui.scope_id().with(("osk-tool", tool as u8)), if able { Sense::click() } else { Sense::hover() }).tip(tip);
        if resp.hovered() && able {
            p.rect_filled(r, rivet_look::theme::r_sm(), mix(rivet_look::glass::with_alpha(v.panel_fill, 1.0), fg, 0.14));
        }
        crate::glyph::keyboard_tool(&p, r.center(), tool, s.osk_float, if able { fg } else { mix(v.panel_fill, weak, 0.5) });
        if resp.clicked() {
            out.push(match tool {
                Tool::Smaller => Out::Size(-1),
                Tool::Larger => Out::Size(1),
                Tool::Float => Out::Float(!s.osk_float),
                Tool::Hide => Out::Hide,
            });
        }
    }
    // The rest of the strip moves a floating keyboard: a grip of dots says so.
    if s.osk_float {
        let grip = Rect::from_min_max(head.min, Pos2::new(x, head.bottom()));
        let resp = ui.interact(grip, ui.scope_id().with("osk-grip"), Sense::drag()).role(Role::Button, t!("osk-move"));
        for i in -2..=2 {
            p.circle_filled(grip.center() + Vec2::new(i as f32 * 7.0, 0.0), 1.6, weak);
        }
        if resp.drag_started() {
            out.push(Out::Grab);
        }
        if resp.dragged() {
            out.push(Out::Drag);
        }
        if resp.drag_stopped() {
            out.push(Out::Moved);
        }
    }

    // ---- the keys
    let rows = osk.rows();
    let keys_w = (card.width() - PAD * 2.0).min(if s.osk_float { f32::MAX } else { DOCK_W * k });
    let area = Rect::from_min_max(Pos2::new(card.center().x - keys_w / 2.0, head.bottom() + PAD * 0.5), Pos2::new(card.center().x + keys_w / 2.0, card.bottom() - PAD));
    let row_h = (area.height() - GAP * (rows.len().max(1) - 1) as f32) / rows.len().max(1) as f32;
    let pointer = ui.input(|i| i.pointer.hover_pos());
    let mut flat: Vec<(What, Rect)> = Vec::new();
    let mut now_down: Option<usize> = None;
    let mut clicked: Vec<usize> = Vec::new();
    let mut hovered: Option<usize> = None;
    ui.scope_builder(rivet_look::a11y::area(Role::Group, t!("osk-keys")), |ui| {
        for (ri, row) in rows.iter().enumerate() {
            let total: f32 = row.iter().map(|k| k.w).sum();
            let unit = (area.width() - GAP * (row.len().max(1) - 1) as f32) / total.max(1.0);
            let y = area.top() + ri as f32 * (row_h + GAP);
            let mut x = area.left();
            for key in row {
                let r = Rect::from_min_size(Pos2::new(x, y), Vec2::new(unit * key.w, row_h));
                x += unit * key.w + GAP;
                let idx = flat.len();
                flat.push((key.what, r));
                let (shown, said) = osk.words(key.what);
                let resp = ui.interact(r, ui.scope_id().with(("osk-key", osk.symbols, idx)), Sense::click());
                let lit = osk.lit(key.what);
                let resp = match key.what {
                    What::Mod(_) | What::Caps => resp.role(Role::Switch, said).toggled(lit),
                    _ => resp.role(Role::Button, said),
                };
                // Under fingers, the key that is down is the one held, not the one the first finger's pointer rests on.
                let down = (resp.is_pointer_button_down_on() && osk.finger.is_none()) || osk.held.as_ref().is_some_and(|(h, _)| *h == idx);
                if resp.is_pointer_button_down_on() {
                    now_down = Some(idx);
                }
                if resp.clicked() {
                    clicked.push(idx);
                }
                if resp.hovered() {
                    hovered = Some(idx);
                }
                let kept = matches!(key.what, What::Mod(m) if osk.stick[m.at()] == Stick::Kept);
                let ink = cap(&p, r, &v, style, &Cap { hover: resp.hovered(), down, lit, kept });
                let at = r.center() + if style == Style::Beige && (down || lit) { Vec2::splat(1.0) } else { Vec2::ZERO };
                match key.what {
                    What::Named(n) if n.word().is_none() => drawn(&p, r.translate(at - r.center()), n, ink, k),
                    What::Code(_) | What::Sym(_) => {
                        p.text(at, egui::Align2::CENTER_CENTER, shown, ui_font(17.0 * k), ink);
                    }
                    _ => {
                        p.text(at, egui::Align2::CENTER_CENTER, shown, ui_font(12.5 * k), ink);
                    }
                }
                // Resting on it: a line along the key's foot fills as the wait runs out.
                if let Some(d) = osk.dwell.as_ref().filter(|d| d.key == idx && d.typed_at.is_none() && s.osk_dwell) {
                    let frac = (d.since.elapsed().as_secs_f32() * 1000.0 / s.osk_dwell_ms.max(1) as f32).clamp(0.0, 1.0);
                    let line = Rect::from_min_max(Pos2::new(r.left() + 3.0, r.bottom() - 5.0), Pos2::new(r.left() + 3.0 + (r.width() - 6.0) * frac, r.bottom() - 2.0));
                    p.rect_filled(line, egui::CornerRadius::ZERO, if lit || down { ink } else { rivet_look::glass::with_alpha(v.selection.bg_fill, 1.0) });
                }
            }
        }
    });

    // ---- fingers on a touchscreen, each on a key of its own
    let touches: Vec<(u64, egui::TouchPhase, Pos2)> = ui.input(|i| i.events.iter().filter_map(|e| if let egui::Event::Touch { id, phase, pos, .. } = e { Some((id.0, *phase, *pos)) } else { None }).collect());
    if !touches.is_empty() || osk.finger.is_some() {
        for (id, phase, pos) in touches {
            let on = flat.iter().position(|(_, r)| r.expand(GAP / 2.0).contains(pos)).map(|i| (i, flat[i].0));
            osk.touched(id, phase, on, &flat, &mut out);
        }
        // The pointer the first finger works is not a second press of the same key.
        osk.dwell = None;
        // Drawn again with what the fingers just did: the keys were drawn before it was known.
        ui.ctx().request_repaint();
        return out;
    }

    // ---- the pointer holding a key: it is down for as long as the pointer is
    let was = osk.held.as_ref().map(|(i, _)| *i);
    let types = |what: What| !matches!(what, What::Mod(_) | What::Page);
    let now = now_down.filter(|i| types(flat[*i].0));
    if was != now {
        if let Some(w) = was {
            // Let go on the key: it was typed. Dragged off it: let go all the same.
            osk.up(flat.get(w).map(|f| f.0), &mut out);
        }
        if let Some(n) = now {
            osk.down(n, flat[n].0, &mut out);
        }
    }
    for c in clicked {
        // A click the pointer made by holding the key is typed already.
        if was == Some(c) || now == Some(c) {
            continue;
        }
        osk.tap(flat[c].0, &mut out);
    }

    // ---- resting on a key types it
    if s.osk_dwell && now_down.is_none() {
        match (hovered, pointer) {
            (Some(h), Some(at)) => {
                let fresh = osk.dwell.as_ref().is_none_or(|d| d.key != h || d.typed_at.is_some_and(|t| (t - at).length() > 3.0));
                if fresh {
                    osk.dwell = Some(Dwell { key: h, since: Instant::now(), typed_at: None });
                }
                if let Some(d) = osk.dwell.as_mut().filter(|d| d.typed_at.is_none()) {
                    if d.since.elapsed() >= Duration::from_millis(s.osk_dwell_ms as u64) {
                        d.typed_at = Some(at);
                        osk.tap(flat[h].0, &mut out);
                    }
                    ui.ctx().request_repaint_after(Duration::from_millis(33));
                }
            }
            _ => osk.dwell = None,
        }
    } else {
        osk.dwell = None;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn board(layout: &str) -> Option<Board> {
        let b = Board::from_names(layout, "");
        if b.is_none() {
            eprintln!("no xkb layouts on this machine: skipped");
        }
        b
    }

    fn osk(layout: &str) -> Option<Osk> {
        Some(Osk { board: Some(board(layout)?), ..Default::default() })
    }

    /// The shell's side of a drag, against a compositor that moves the surface when told and
    /// reports the pointer relative to wherever the surface was when it sent the event.
    struct Drag {
        size: (u32, u32),
        screen: (u32, u32),
        /// The place the shell asked for, and the place the compositor last applied.
        at: (i32, i32),
        shown: (i32, i32),
        pointer: (f32, f32),
        grab: Option<((i32, i32), (f32, f32))>,
    }

    impl Drag {
        fn new(at: (i32, i32)) -> Drag {
            Drag { size: (600, 220), screen: (1366, 768), at, shown: at, pointer: (0.0, 0.0), grab: None }
        }
        /// The pointer at a point on screen, from the left and the top.
        fn pointer_at(&mut self, x: f32, y: f32) {
            let top = self.screen.1 as f32 - self.shown.1 as f32 - self.size.1 as f32;
            self.pointer = on_screen(self.at, self.size.1, Pos2::new(x - self.shown.0 as f32, y - top));
        }
        fn grab(&mut self, x: f32, y: f32) {
            self.pointer_at(x, y);
            self.grab = Some((self.at, self.pointer));
        }
        /// Several frames drawn while the grip is held, before the compositor catches up.
        fn frames(&mut self) {
            for _ in 0..3 {
                let (from, grab) = self.grab.unwrap();
                self.at = dragged(from, grab, self.pointer, self.size, Some(self.screen));
            }
        }
        fn applied(&mut self) {
            self.shown = self.at;
        }
        fn step(&mut self, x: f32, y: f32) {
            self.pointer_at(x, y);
            self.frames();
            self.applied();
        }
    }

    #[test]
    fn a_drag_moves_the_keyboard_as_far_as_the_pointer() {
        let mut d = Drag::new((100, 100));
        d.grab(400.0, 460.0);
        d.step(430.0, 460.0);
        assert_eq!(d.at, (130, 100), "one 30 px step");

        let mut d = Drag::new((100, 100));
        d.grab(400.0, 460.0);
        for i in 1..=60 {
            d.step(400.0 + i as f32, 460.0);
        }
        assert_eq!(d.at, (160, 100), "60 steps of 1 px to the right");

        // Up and to the left: the margin is from the bottom, so up is more.
        let mut d = Drag::new((300, 100));
        d.grab(600.0, 460.0);
        d.step(550.0, 400.0);
        assert_eq!(d.at, (250, 160));
    }

    #[test]
    fn a_late_compositor_doesnt_add_up() {
        let mut d = Drag::new((100, 100));
        d.grab(400.0, 460.0);
        // Events sent before the compositor applied the last move: off for a moment at most.
        for i in 1..=20 {
            d.pointer_at(400.0 + 5.0 * i as f32, 460.0);
            d.frames();
            if i % 3 == 0 {
                d.applied();
            }
        }
        d.applied();
        d.step(500.0, 460.0);
        assert_eq!(d.at, (200, 100));
    }

    #[test]
    fn a_drag_stays_on_the_screen() {
        let mut d = Drag::new((100, 100));
        d.grab(400.0, 460.0);
        d.step(800.0, 260.0);
        d.step(2000.0, -500.0);
        assert_eq!(d.at, (1366 - 600, 768 - 220));
        d.step(-900.0, 2000.0);
        assert_eq!(d.at, (0, 0));
    }

    #[test]
    fn a_place_off_the_screen_comes_back() {
        assert_eq!(clamp((5680, 40), (600, 220), (1366, 768)), (766, 40));
        assert_eq!(clamp((-20, 9000), (600, 220), (1366, 768)), (0, 548));
        assert_eq!(clamp((40, 40), (600, 220), (1366, 768)), (40, 40));
        // Bigger than the screen: its top left stays on it.
        assert_eq!(clamp((40, 40), (1600, 900), (1366, 768)), (0, 0));
    }

    #[test]
    fn the_keys_follow_the_layout() {
        let Some(us) = board("us") else { return };
        // Q's key, Z's key and the key right of L.
        assert_eq!([us.label(16, 0, false), us.label(44, 0, false), us.label(39, 0, false)], ["q", "z", ";"]);
        assert_eq!(us.label(3, SHIFT, false), "@");
        assert!(!us.altgr && !us.iso, "a US keyboard has no AltGr and no key beside the left Shift");
        let Some(de) = board("de") else { return };
        assert_eq!([de.label(21, 0, false), de.label(44, 0, false), de.label(39, 0, false), de.label(12, 0, false)], ["z", "y", "ö", "ß"]);
        assert_eq!(de.label(16, ALTGR, false), "@");
        assert!(de.altgr && de.iso);
        let Some(fr) = board("fr") else { return };
        assert_eq!([fr.label(16, 0, false), fr.label(30, 0, false), fr.label(3, 0, false), fr.label(3, SHIFT, false)], ["a", "q", "é", "2"]);
        let Some(es) = board("es") else { return };
        assert_eq!([es.label(39, 0, false), es.label(39, SHIFT, false)], ["ñ", "Ñ"]);
        assert_eq!(es.label(40, 0, false), "´", "a dead key shows its accent");
    }

    #[test]
    fn caps_lock_turns_letters_only() {
        let Some(us) = board("us") else { return };
        assert_eq!([us.label(16, 0, true), us.label(16, SHIFT, true), us.label(2, 0, true)], ["Q", "q", "1"]);
    }

    #[test]
    fn every_row_is_whole_in_each_layout() {
        for layout in ["us", "de", "fr", "es"] {
            let Some(b) = board(layout) else { return };
            for rows in [b.letters(), b.symbols()] {
                assert_eq!(rows.len(), 5, "{layout}");
                for row in &rows {
                    let w: f32 = row.iter().map(|k| k.w).sum();
                    assert!((10.0..=17.5).contains(&w), "{layout}: a row {w} keys wide");
                    for k in row {
                        if let What::Code(c) = k.what {
                            assert!(!b.label(c, 0, false).is_empty(), "{layout}: key {c} shows nothing");
                        }
                    }
                }
            }
            assert!(b.symbols().iter().flatten().any(|k| k.what == What::Sym('@')), "{layout} can type @");
        }
    }

    #[test]
    fn sticky_keys_hold_for_one_key_then_let_go() {
        let Some(mut o) = osk("us") else { return };
        let mut out = Vec::new();
        o.tap(What::Mod(Mod::Ctrl), &mut out);
        assert!(out.is_empty(), "a sticky key alone sends nothing");
        o.tap(What::Code(46), &mut out);
        assert_eq!(out, [Out::Key(29, true), Out::Key(46, true), Out::Key(46, false), Out::Key(29, false)], "Ctrl+C");
        out.clear();
        o.tap(What::Code(46), &mut out);
        assert_eq!(out, [Out::Key(46, true), Out::Key(46, false)], "Ctrl let go after one key");
        // Twice keeps it, a third time lets go.
        out.clear();
        o.tap(What::Mod(Mod::Shift), &mut out);
        o.tap(What::Mod(Mod::Shift), &mut out);
        o.tap(What::Code(30), &mut out);
        o.tap(What::Code(30), &mut out);
        assert_eq!(out.iter().filter(|k| **k == Out::Key(42, true)).count(), 2, "Shift kept for both");
        o.tap(What::Mod(Mod::Shift), &mut out);
        assert_eq!(o.combo(), 0);
    }

    #[test]
    fn a_held_key_stays_down_until_let_go() {
        let Some(mut o) = osk("us") else { return };
        let mut out = Vec::new();
        o.tap(What::Mod(Mod::Shift), &mut out);
        o.down(3, What::Code(30), &mut out);
        assert_eq!(out, [Out::Key(42, true), Out::Key(30, true)]);
        out.clear();
        o.up(Some(What::Code(30)), &mut out);
        assert_eq!(out, [Out::Key(30, false), Out::Key(42, false)]);
        assert_eq!(o.combo(), 0, "Shift was for that one key");
        assert!(o.reset().is_empty(), "nothing left held");
    }

    #[test]
    fn two_thumbs_type_in_the_order_they_land() {
        use egui::TouchPhase::{Cancel, End, Start};
        let Some(mut o) = osk("us") else { return };
        let flat: Vec<(What, Rect)> = [What::Code(35), What::Code(23), What::Mod(Mod::Shift), What::Page].into_iter().map(|w| (w, Rect::NOTHING)).collect();
        let on = |i: usize| Some((i, flat[i].0));
        let mut out = Vec::new();
        // Shift for one key, then H and I with the second thumb down before the first is up.
        o.touched(1, Start, on(2), &flat, &mut out);
        o.touched(1, End, on(2), &flat, &mut out);
        assert!(out.is_empty() && o.combo() == SHIFT);
        o.touched(1, Start, on(0), &flat, &mut out);
        o.touched(2, Start, on(1), &flat, &mut out);
        o.touched(1, End, on(0), &flat, &mut out);
        o.touched(2, End, on(1), &flat, &mut out);
        assert_eq!(out, [Out::Key(42, true), Out::Key(35, true), Out::Key(35, false), Out::Key(42, false), Out::Key(23, true), Out::Key(23, false)], "Hi");
        // A finger beside the keys does nothing, and one taken back lets its key go.
        out.clear();
        o.touched(3, Start, None, &flat, &mut out);
        o.touched(3, End, None, &flat, &mut out);
        assert!(out.is_empty());
        o.touched(4, Start, on(0), &flat, &mut out);
        o.touched(4, Cancel, None, &flat, &mut out);
        assert_eq!(out, [Out::Key(35, true), Out::Key(35, false)]);
        assert!(o.held.is_none() && o.finger.is_none());
        // The page key turns as the finger lands.
        o.touched(5, Start, on(3), &flat, &mut out);
        assert!(o.symbols);
    }

    #[test]
    fn a_sign_is_typed_where_the_layout_has_it() {
        let Some(mut o) = osk("de") else { return };
        // On a German keyboard @ is AltGr+Q and / is Shift+7.
        assert_eq!(o.type_text("@/"), [Out::Key(100, true), Out::Key(16, true), Out::Key(16, false), Out::Key(100, false), Out::Key(42, true), Out::Key(8, true), Out::Key(8, false), Out::Key(42, false)]);
        let Some(mut o) = osk("us") else { return };
        assert_eq!(o.type_text("Hi\n"), [Out::Key(42, true), Out::Key(35, true), Out::Key(35, false), Out::Key(42, false), Out::Key(23, true), Out::Key(23, false), Out::Key(28, true), Out::Key(28, false)]);
    }

    #[test]
    fn sizes_step_and_stop_at_the_ends() {
        assert_eq!([step_size(100, 1), step_size(100, -1), step_size(140, 1), step_size(70, -1), step_size(90, 1)], [120, 85, 140, 70, 120]);
    }
}
