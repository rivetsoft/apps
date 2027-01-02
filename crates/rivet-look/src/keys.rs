//! Keyboard shortcuts, written once. Each app declares its actions ([Action]) beside the menu
//! code that shows them; a [Keymap] holds each action's keys now (its defaults, changed by the
//! person's `keys.ACTION=…` lines in the app's settings file) and is read by the menus
//! (`rivet_menu::Menus::action`), the Keyboard page ([page]) and Quick Actions, and turns the
//! keys pressed into actions ([Keymap::take]). `rivet_menu::standard` holds the actions most apps
//! share, on their standard keys.
//!
//! How a key press is matched, the same in every app:
//!
//! 1. Ctrl, Alt and Shift must match exactly, so Ctrl+P never fires on Ctrl+Shift+P.
//! 2. Letters match the letter typed, across every action, before any matches by the key's place
//!    on the keyboard; the place is tried only for a key that doesn't type a Latin letter
//!    (Cyrillic, Greek). AZERTY's Ctrl+A is the key marked A, and its Ctrl+Z is never Ctrl+W.
//! 3. Digits match by place, always, and first, so Ctrl+1 works on AZERTY without Shift, and
//!    AZERTY's 6 key (which types "-") is Ctrl+6 where an action has Ctrl+6.
//! 4. A symbol (`+`, `?`, `]`) matches with or without Shift, after an exact match failed:
//!    Ctrl+? is Ctrl+Shift+/ on a US keyboard and Ctrl+Shift+, on AZERTY.
//! 5. A symbol egui has no key for (`#`) matches the text typed, with no Ctrl or Alt.
//! 6. The key pressed is taken out of the frame's input, so a text field never sees it.
//!
//! Ctrl+C, Ctrl+X and Ctrl+V reach an app as copy, cut and paste, not as keys, so an action on
//! them never sees them; those stay with the widgets that handle the clipboard.

pub mod layout;
mod page;

use std::collections::BTreeSet;

use rivet_i18n::t;
use std::fmt;

use eframe::egui::{self, Event, Key, Modifiers};

pub use page::{Fixed, listening, page};

/// Where an action's keys work.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Scope {
    /// Anywhere in the window, also while a text field has the keyboard.
    Window,
    /// Only while no text field has the keyboard: lists, viewers, the canvas.
    Browse,
    /// Only inside the app's own editor.
    Text,
}

impl Scope {
    /// Whether one key could reach an action of each scope at once.
    pub fn overlaps(self, other: Scope) -> bool {
        self == other || self == Scope::Window || other == Scope::Window
    }
}

/// Something a key can do, declared once as a constant beside the menu row that shows it:
///
/// ```ignore
/// pub const NEW_FOLDER: Action = Action::new("new_folder", "New Folder", "File", "Ctrl+Shift+N").browse();
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Action {
    /// Written in settings files, so it never changes once shipped.
    pub id: &'static str,
    /// The menu row's words, and the Keyboard page's.
    pub label: &'static str,
    /// The Keyboard page's card the row is on.
    pub group: &'static str,
    /// The keys it has before anyone changes them, as the menus write them ("Ctrl+Shift+N",
    /// "Ctrl++"), several separated by ", "; empty for none.
    pub keys: &'static str,
    pub scope: Scope,
}

impl Action {
    /// An action whose keys work anywhere in the window.
    pub const fn new(id: &'static str, label: &'static str, group: &'static str, keys: &'static str) -> Action {
        Action { id, label, group, keys, scope: Scope::Window }
    }

    /// Its keys work only while no text field has the keyboard.
    pub const fn browse(self) -> Action {
        Action { scope: Scope::Browse, ..self }
    }

    /// Its keys work only inside the app's own editor.
    pub const fn text(self) -> Action {
        Action { scope: Scope::Text, ..self }
    }

    /// The same action with other default keys (a standard action on an app's own keys).
    pub const fn keys(self, keys: &'static str) -> Action {
        Action { keys, ..self }
    }

    /// The same action with other words.
    pub const fn titled(self, label: &'static str) -> Action {
        Action { label, ..self }
    }

    /// Its words in the person's language: the message `action-ID` from the app's catalog
    /// (registered with rivet_i18n::register), else rivet-look's for a standard action the app
    /// didn't rename with [Action::titled], else its English label.
    pub fn words(&self) -> &'static str {
        let id = format!("action-{}", self.id);
        if let Some(w) = rivet_i18n::find(&id) {
            return w;
        }
        match crate::I18N.english(&id) {
            Some(en) if en == self.label => crate::I18N.get(&id).unwrap_or(self.label),
            _ => self.label,
        }
    }

    /// The same action on another card of the Keyboard page.
    pub const fn group(self, group: &'static str) -> Action {
        Action { group, ..self }
    }
}

/// The key of a [Chord].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Code {
    Key(Key),
    /// A symbol egui has no key for (`#`), matched on the text typed.
    Char(char),
}

/// One press of keys: the modifiers held and the key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Chord {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub code: Code,
}

/// Why a key can't be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParseError {
    /// It holds Super, which belongs to the desktop.
    Super,
    /// No key Rivet knows.
    Unknown(String),
}

impl Chord {
    /// A key with no modifiers.
    pub const fn plain(key: Key) -> Chord {
        Chord { ctrl: false, alt: false, shift: false, code: Code::Key(key) }
    }

    /// One press as the menus write it: "Ctrl+Shift+N", "Ctrl++", "Alt+Up", "F9", "#".
    pub fn parse(text: &str) -> Result<Chord, ParseError> {
        let mut rest = text.trim();
        let (mut ctrl, mut alt, mut shift) = (false, false, false);
        while let Some((head, tail)) = rest.split_once('+') {
            if tail.is_empty() {
                break;
            }
            match head.trim().to_ascii_lowercase().as_str() {
                "ctrl" | "control" | "primary" => ctrl = true,
                "alt" => alt = true,
                "shift" => shift = true,
                "super" | "meta" | "logo" | "win" => return Err(ParseError::Super),
                _ => break,
            }
            rest = tail;
        }
        let code = code_from_name(rest.trim()).ok_or_else(|| ParseError::Unknown(text.trim().to_string()))?;
        if let Code::Char(_) = code {
            // Typed symbols carry their own Shift, and Ctrl or Alt never types them.
            if ctrl || alt {
                return Err(ParseError::Unknown(text.trim().to_string()));
            }
            shift = false;
        }
        Ok(Chord { ctrl, alt, shift, code })
    }

    /// The key as it was pressed: letters and symbols by what was typed, digits and keys that
    /// typed no Latin letter by their place. None for a modifier on its own.
    pub fn pressed(key: Key, physical: Option<Key>, mods: Modifiers) -> Option<Chord> {
        Chord::pressed_on(layout::current().as_deref(), key, physical, mods)
    }

    /// [pressed](Chord::pressed), with the keyboard's layout: a symbol egui could only name by
    /// its place is the layout's symbol for the key.
    pub fn pressed_on(layout: Option<&layout::Layout>, key: Key, physical: Option<Key>, mods: Modifiers) -> Option<Chord> {
        if is_modifier(key) {
            return None;
        }
        let base = base(layout, key, physical, mods);
        let key = match physical {
            Some(p) if digit(p).is_some() => p,
            Some(p) if p == key && base.is_some() => base.unwrap_or(key),
            Some(p) if !is_letter(key) && is_letter(p) => p,
            _ => key,
        };
        let (ctrl, alt, shift) = held(mods);
        Some(Chord { ctrl, alt, shift, code: Code::Key(key) })
    }

    /// Whether this is the key `key` (typed) at `physical` (its place) with `mods` held, as
    /// tried in `pass`. `base` is what the layout calls the key without Shift, when Shift is
    /// held and the layout is known: then the key's place is never read, nor what egui made of
    /// the key when that's only its place.
    fn matches(&self, key: Key, physical: Option<Key>, base: Option<Key>, mods: Modifiers, pass: Pass) -> bool {
        let Code::Key(want) = self.code else { return false };
        let (ctrl, alt, shift) = held(mods);
        let exact = self.ctrl == ctrl && self.alt == alt && self.shift == shift;
        let any_shift = self.ctrl == ctrl && self.alt == alt && is_symbol(want);
        if digit(want).is_some() {
            let at = physical.filter(|p| digit(*p).is_some()).or(Some(key).filter(|k| digit(*k).is_some()));
            return pass == Pass::Digit && exact && at == Some(want);
        }
        let typed = base.is_none() || Some(key) != physical || base == Some(key);
        match pass {
            Pass::Digit => false,
            Pass::Base => exact && base == Some(want),
            Pass::Typed => typed && exact && key == want,
            Pass::TypedAnyShift => typed && any_shift && key == want,
            Pass::Place => base.is_none() && !is_letter(key) && exact && physical == Some(want),
            Pass::PlaceAnyShift => base.is_none() && !is_letter(key) && any_shift && physical == Some(want),
        }
    }

    /// Whether these keys are ones the desktop keeps for itself: Alt+F4, Ctrl+Alt+F1 to F12
    /// (the consoles) and Ctrl+Alt+Delete.
    pub fn desktops(&self) -> bool {
        let Code::Key(k) = self.code else { return false };
        (self.alt && !self.ctrl && k == Key::F4) || (self.ctrl && self.alt && (fkey(k).is_some_and(|n| n <= 12) || k == Key::Delete))
    }

    /// Whether it types text when pressed in a text field: no Ctrl or Alt, and a key that
    /// types or moves the text cursor.
    pub fn types(&self) -> bool {
        if self.ctrl || self.alt {
            return false;
        }
        match self.code {
            Code::Char(_) => true,
            Code::Key(k) => is_letter(k) || digit(k).is_some() || is_symbol(k) || matches!(k, Key::Space | Key::Enter | Key::Tab | Key::Backspace | Key::Delete | Key::ArrowLeft | Key::ArrowRight | Key::ArrowUp | Key::ArrowDown | Key::Home | Key::End),
        }
    }

    /// Ctrl and a letter, without Shift: in a terminal, the programs' keys.
    pub fn ctrl_letter(&self) -> bool {
        matches!(self.code, Code::Key(k) if is_letter(k)) && self.ctrl && !self.shift
    }
}

impl fmt::Display for Chord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.ctrl {
            f.write_str("Ctrl+")?;
        }
        if self.alt {
            f.write_str("Alt+")?;
        }
        if self.shift {
            f.write_str("Shift+")?;
        }
        match self.code {
            Code::Key(k) => f.write_str(key_name(k)),
            Code::Char(c) => write!(f, "{c}"),
        }
    }
}

/// Several presses as the menus write them, separated by ", "; empty for none.
pub fn parse_list(text: &str) -> Result<Vec<Chord>, ParseError> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for piece in text.split(", ") {
        let piece = piece.trim();
        // "Ctrl+, Ctrl+P": the comma that ended the first press was its key.
        let one = if piece.ends_with('+') && !piece.ends_with("++") && piece != "+" { format!("{piece},") } else { piece.to_string() };
        if one.is_empty() {
            continue;
        }
        out.push(Chord::parse(&one)?);
    }
    Ok(out)
}

/// Presses written the way [parse_list] reads them.
pub fn list_text(chords: &[Chord]) -> String {
    chords.iter().map(Chord::to_string).collect::<Vec<_>>().join(", ")
}

/// `text` with `keys` after it in brackets, written the language's way ("Back (Alt+Left)");
/// `text` alone when `keys` is empty. [Keymap::tip] is this for an action.
pub fn with_keys(text: &str, keys: &str) -> String {
    if keys.is_empty() { text.to_string() } else { t!("keys-tip", tip = text, keys = keys) }
}

/// The order a press is tried in against every action: digits by place first (AZERTY's 6 key
/// types "-", and is Ctrl+6 where an action has Ctrl+6), then with Shift held the layout's
/// symbol for the key without Shift, then what was typed before the key's place, each exactly
/// before a symbol with or without Shift.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pass {
    Digit,
    Base,
    Typed,
    TypedAnyShift,
    Place,
    PlaceAnyShift,
}

const PASSES: [Pass; 6] = [Pass::Digit, Pass::Base, Pass::Typed, Pass::TypedAnyShift, Pass::Place, Pass::PlaceAnyShift];

/// What `layout` calls the key without Shift, while Shift is held.
fn base(layout: Option<&layout::Layout>, key: Key, physical: Option<Key>, mods: Modifiers) -> Option<Key> {
    layout.filter(|_| mods.shift).and_then(|l| l.base(key, physical))
}

fn held(m: Modifiers) -> (bool, bool, bool) {
    (m.ctrl || m.command, m.alt, m.shift)
}

fn is_letter(k: Key) -> bool {
    matches!(k, Key::A | Key::B | Key::C | Key::D | Key::E | Key::F | Key::G | Key::H | Key::I | Key::J | Key::K | Key::L | Key::M | Key::N | Key::O | Key::P | Key::Q | Key::R | Key::S | Key::T | Key::U | Key::V | Key::W | Key::X | Key::Y | Key::Z)
}

fn digit(k: Key) -> Option<u8> {
    Some(match k {
        Key::Num0 => 0,
        Key::Num1 => 1,
        Key::Num2 => 2,
        Key::Num3 => 3,
        Key::Num4 => 4,
        Key::Num5 => 5,
        Key::Num6 => 6,
        Key::Num7 => 7,
        Key::Num8 => 8,
        Key::Num9 => 9,
        _ => return None,
    })
}

fn is_symbol(k: Key) -> bool {
    matches!(
        k,
        Key::Colon
            | Key::Comma
            | Key::Backslash
            | Key::Slash
            | Key::Pipe
            | Key::Questionmark
            | Key::Exclamationmark
            | Key::OpenBracket
            | Key::CloseBracket
            | Key::OpenCurlyBracket
            | Key::CloseCurlyBracket
            | Key::Backtick
            | Key::Minus
            | Key::Period
            | Key::Plus
            | Key::Equals
            | Key::Semicolon
            | Key::Quote
    )
}

fn fkey(k: Key) -> Option<u8> {
    let name = k.name();
    name.strip_prefix('F').and_then(|n| n.parse().ok()).filter(|_| name.len() > 1)
}

fn is_modifier(k: Key) -> bool {
    matches!(k.name(), "ShiftLeft" | "ShiftRight" | "ControlLeft" | "ControlRight" | "AltLeft" | "AltRight" | "SuperLeft" | "SuperRight" | "CapsLock")
}

/// A key as the menus write it.
fn key_name(k: Key) -> &'static str {
    match k {
        Key::PageUp => "PgUp",
        Key::PageDown => "PgDn",
        Key::Escape => "Esc",
        Key::Minus => "-",
        k if is_symbol(k) => k.symbol_or_name(),
        k => k.name(),
    }
}

fn code_from_name(name: &str) -> Option<Code> {
    let key = match name {
        "" => return None,
        "PgUp" | "Page Up" | "Prior" => Key::PageUp,
        "PgDn" | "Page Down" | "Next" => Key::PageDown,
        "Del" => Key::Delete,
        "Ins" => Key::Insert,
        "grave" => Key::Backtick,
        "Equal" => Key::Equals,
        n => match Key::from_name(n) {
            Some(k) => k,
            None => {
                let mut chars = n.chars();
                let (Some(c), None) = (chars.next(), chars.next()) else { return None };
                if c.is_alphanumeric() || c.is_whitespace() || c.is_control() {
                    return None;
                }
                return Some(Code::Char(c));
            }
        },
    };
    Some(Code::Key(key))
}

/// Why a key can't be given to an action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The desktop keeps it for itself.
    Desktop,
    /// It would type into text fields, and the action works while typing.
    Types,
    /// Terminal: Ctrl and a letter go to the programs in it.
    NeedsShift,
    /// Softcore takes it before the app sees it.
    Softcore,
}

/// A Keyboard page group's name ("Tabs") in the person's language: the message `group-SLUG`
/// from the app's catalog or rivet-look's, else as it is.
pub fn group_words(group: &str) -> &str {
    let id = format!("group-{}", rivet_i18n::slug(group));
    rivet_i18n::find(&id).or_else(|| crate::I18N.get(&id)).unwrap_or(group)
}

impl Refusal {
    /// What the Keyboard page says.
    pub fn words(self) -> &'static str {
        match self {
            Refusal::Desktop => t!("keys-taken-by-desktop"),
            Refusal::Types => t!("keys-needs-ctrl-or-alt"),
            Refusal::NeedsShift => t!("keys-needs-shift"),
            Refusal::Softcore => t!("keys-taken-by-softcore"),
        }
    }
}

/// Two actions that a key would reach at once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clash {
    pub first: &'static str,
    pub second: &'static str,
    pub keys: String,
}

/// What's wrong with a list of actions as declared: ids used twice, default keys that don't
/// parse, and two actions with the same default key in scopes that overlap. Every app's tests
/// call it and expect nothing; `rivet-build check` reads the same.
pub fn check(actions: &[Action]) -> Vec<String> {
    let mut out = Vec::new();
    let mut ids = BTreeSet::new();
    for a in actions {
        if !ids.insert(a.id) {
            out.push(format!("{} is declared twice", a.id));
        }
        if a.id.is_empty() || !a.id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_') {
            out.push(format!("{:?} isn't a plain id (a-z, 0-9 and _)", a.id));
        }
        if let Err(e) = parse_list(a.keys) {
            out.push(format!("{}: {:?} doesn't parse ({e:?})", a.id, a.keys));
        }
    }
    for c in clashes(actions) {
        out.push(format!("{} and {} both have {}", c.first, c.second, c.keys));
    }
    out
}

/// Actions whose default keys share a press in scopes that overlap.
pub fn clashes(actions: &[Action]) -> Vec<Clash> {
    let parsed: Vec<Vec<Chord>> = actions.iter().map(|a| parse_list(a.keys).unwrap_or_default()).collect();
    let mut out = Vec::new();
    for (i, a) in actions.iter().enumerate() {
        for (j, b) in actions.iter().enumerate().skip(i + 1) {
            if !a.scope.overlaps(b.scope) {
                continue;
            }
            if let Some(c) = parsed[i].iter().find(|c| parsed[j].contains(c)) {
                out.push(Clash { first: a.id, second: b.id, keys: c.to_string() });
            }
        }
    }
    out
}

/// The settings key an action's keys are kept under.
pub fn setting(id: &str) -> String {
    format!("keys.{id}")
}

/// Every action of an app and the keys each has now.
#[derive(Clone, Debug, PartialEq)]
pub struct Keymap {
    actions: Vec<Action>,
    defaults: Vec<Vec<Chord>>,
    now: Vec<Vec<Chord>>,
    /// Actions changed in this run, whose lines are written on the next save. Lines for the
    /// others are left as they are, even ones that don't parse.
    touched: BTreeSet<&'static str>,
    /// Ctrl and a letter needs Shift (Terminal).
    ctrl_needs_shift: bool,
}

impl Keymap {
    /// The actions on their default keys. A default that doesn't parse leaves the action with
    /// none; `check` finds it.
    pub fn new(actions: &[Action]) -> Keymap {
        let defaults: Vec<Vec<Chord>> = actions.iter().map(|a| parse_list(a.keys).unwrap_or_default()).collect();
        Keymap { actions: actions.to_vec(), now: defaults.clone(), defaults, touched: BTreeSet::new(), ctrl_needs_shift: false }
    }

    /// The actions with the person's keys from `keys.ID=` lines in the settings file: an empty
    /// value is no key, a line that doesn't parse is skipped, and lines for actions this
    /// version doesn't have stay in the file untouched.
    pub fn load(actions: &[Action], file: &rivet_xdg::settings::Settings) -> Keymap {
        let mut map = Keymap::new(actions);
        for (i, a) in actions.iter().enumerate() {
            if let Some(v) = file.get(&setting(a.id))
                && let Ok(keys) = parse_list(v)
            {
                map.now[i] = keys;
            }
        }
        map
    }

    /// Ctrl and a letter can't be given to an action without Shift: Terminal's rule.
    pub fn ctrl_needs_shift(self) -> Keymap {
        Keymap { ctrl_needs_shift: true, ..self }
    }

    /// Write the actions changed in this run: a line for one off its defaults, none for one
    /// back on them. Every other line is kept.
    pub fn store(&self, file: &mut rivet_xdg::settings::Settings) {
        for (i, a) in self.actions.iter().enumerate() {
            if !self.touched.contains(a.id) {
                continue;
            }
            if self.now[i] == self.defaults[i] {
                file.remove(&setting(a.id));
            } else {
                file.set(&setting(a.id), list_text(&self.now[i]));
            }
        }
    }

    pub fn actions(&self) -> &[Action] {
        &self.actions
    }

    fn index(&self, id: &str) -> Option<usize> {
        self.actions.iter().position(|a| a.id == id)
    }

    /// The action with this id.
    pub fn action(&self, id: &str) -> Option<&Action> {
        self.index(id).map(|i| &self.actions[i])
    }

    /// The keys an action has now.
    pub fn keys(&self, a: &Action) -> &[Chord] {
        self.index(a.id).map(|i| self.now[i].as_slice()).unwrap_or(&[])
    }

    /// The keys an action starts with.
    pub fn defaults(&self, a: &Action) -> &[Chord] {
        self.index(a.id).map(|i| self.defaults[i].as_slice()).unwrap_or(&[])
    }

    /// The key a menu row shows: the action's first, or none.
    pub fn shown(&self, a: &Action) -> String {
        self.keys(a).first().map(Chord::to_string).unwrap_or_default()
    }

    /// A tooltip with the action's key after it, as a toolbar button shows it ("Back (Alt+Left)"),
    /// or `text` alone while the action has no key.
    pub fn tip(&self, text: &str, a: &Action) -> String {
        with_keys(text, &self.shown(a))
    }

    /// Every key of the action, as the Keyboard page and Quick Actions write them.
    pub fn text(&self, a: &Action) -> String {
        list_text(self.keys(a))
    }

    /// Whether the action is off its defaults.
    pub fn changed(&self, a: &Action) -> bool {
        self.index(a.id).is_some_and(|i| self.now[i] != self.defaults[i])
    }

    /// Whether any action is off its defaults.
    pub fn any_changed(&self) -> bool {
        self.now != self.defaults
    }

    /// Give the action these keys.
    pub fn set(&mut self, a: &Action, keys: Vec<Chord>) {
        if let Some(i) = self.index(a.id) {
            let id = self.actions[i].id;
            self.now[i] = keys;
            self.touched.insert(id);
        }
    }

    /// Put the action back on its defaults.
    pub fn reset(&mut self, a: &Action) {
        if let Some(i) = self.index(a.id) {
            self.set(a, self.defaults[i].clone());
        }
    }

    /// Put every action back on its defaults.
    pub fn reset_all(&mut self) {
        for a in self.actions.clone() {
            self.reset(&a);
        }
    }

    /// The action other than `except` that has `chord` now, in a scope that overlaps `scope`.
    pub fn used_by(&self, chord: &Chord, scope: Scope, except: &str) -> Option<&Action> {
        self.actions.iter().zip(&self.now).find(|(a, keys)| a.id != except && a.scope.overlaps(scope) && keys.contains(chord)).map(|(a, _)| a)
    }

    /// Why `chord` can't be given to `a`, if it can't.
    pub fn refusal(&self, a: &Action, chord: &Chord) -> Option<Refusal> {
        if chord.desktops() {
            Some(Refusal::Desktop)
        } else if a.scope == Scope::Window && chord.types() {
            Some(Refusal::Types)
        } else if self.ctrl_needs_shift && chord.ctrl_letter() {
            Some(Refusal::NeedsShift)
        } else if softcore::takes(chord) {
            Some(Refusal::Softcore)
        } else {
            None
        }
    }

    /// The actions whose keys were pressed this frame, in the order pressed, each key taken
    /// out of the input. `active` says which scopes can be reached now. Nothing is taken while
    /// the Keyboard page waits for new keys.
    pub fn take(&self, ctx: &egui::Context, active: impl Fn(Scope) -> bool) -> Vec<&'static str> {
        self.take_where(ctx, active, |_, _| true)
    }

    /// [take](Keymap::take), with each of an action's keys counting only where `keep` says so.
    /// The keys it turns down stay in the input for the control that has the keyboard, as Rivet
    /// Edit's terminal panel keeps most keys for the program running in it. The app still owns
    /// its quit key, so Ctrl+Q isn't taken behind its back.
    pub fn take_where(&self, ctx: &egui::Context, active: impl Fn(Scope) -> bool, keep: impl Fn(&Action, &Chord) -> bool) -> Vec<&'static str> {
        if self.actions.iter().any(|a| QUITS.contains(&a.id)) {
            let now = ctx.cumulative_frame_nr();
            ctx.data_mut(|d| d.insert_temp(owns_quit_id(), now));
        }
        if page::listening(ctx) {
            return Vec::new();
        }
        let layout = layout::current();
        ctx.input_mut(|i| {
            let mods = i.modifiers;
            self.take_from_on(layout.as_deref(), &mut i.events, mods, active, keep)
        })
    }

    /// [take](Keymap::take), on a list of events; `mods` are the modifiers held for typed text.
    pub fn take_from(&self, events: &mut Vec<Event>, mods: Modifiers, active: impl Fn(Scope) -> bool) -> Vec<&'static str> {
        self.take_from_where(events, mods, active, |_, _| true)
    }

    /// [take_where](Keymap::take_where), on a list of events.
    pub fn take_from_where(&self, events: &mut Vec<Event>, mods: Modifiers, active: impl Fn(Scope) -> bool, keep: impl Fn(&Action, &Chord) -> bool) -> Vec<&'static str> {
        self.take_from_on(None, events, mods, active, keep)
    }

    /// [take_from_where](Keymap::take_from_where), reading symbol keys by `layout` (the
    /// keyboard's, [layout::current]) where Shift is held.
    pub fn take_from_on(&self, layout: Option<&layout::Layout>, events: &mut Vec<Event>, mods: Modifiers, active: impl Fn(Scope) -> bool, keep: impl Fn(&Action, &Chord) -> bool) -> Vec<&'static str> {
        let mut hits = Vec::new();
        let mut i = 0;
        while i < events.len() {
            let hit = match &events[i] {
                Event::Key { key, physical_key, pressed: true, modifiers, .. } => {
                    let base = base(layout, *key, *physical_key, *modifiers);
                    self.find(&active, &keep, |c, pass| c.matches(*key, *physical_key, base, *modifiers, pass))
                }
                Event::Text(t) if !mods.ctrl && !mods.command && !mods.alt => {
                    let mut chars = t.chars();
                    match (chars.next(), chars.next()) {
                        (Some(ch), None) => self.find(&active, &keep, |c, pass| pass == Pass::Typed && c.code == Code::Char(ch)),
                        _ => None,
                    }
                }
                _ => None,
            };
            match hit {
                Some(id) => {
                    events.remove(i);
                    hits.push(id);
                }
                None => i += 1,
            }
        }
        hits
    }

    fn find(&self, active: &impl Fn(Scope) -> bool, keep: &impl Fn(&Action, &Chord) -> bool, hit: impl Fn(&Chord, Pass) -> bool) -> Option<&'static str> {
        for pass in PASSES {
            for (a, keys) in self.actions.iter().zip(&self.now) {
                if active(a.scope) && keys.iter().any(|c| hit(c, pass) && keep(a, c)) {
                    return Some(a.id);
                }
            }
        }
        None
    }
}

/// Takes one press of `key` with exactly `mods` held, matched as an action's keys are (the
/// letter typed before the key's place, digits by place, a symbol with or without Shift), so it
/// isn't seen again this frame. For code whose keys aren't on a [Keymap] yet.
pub fn take(i: &mut egui::InputState, mods: Modifiers, key: Key) -> bool {
    let (ctrl, alt, shift) = held(mods);
    let chord = Chord { ctrl, alt, shift, code: Code::Key(key) };
    let one = Keymap { actions: vec![Action::new("key", "", "", "")], defaults: vec![vec![chord]], now: vec![vec![chord]], touched: BTreeSet::new(), ctrl_needs_shift: false };
    let held = i.modifiers;
    !one.take_from_on(layout::current().as_deref(), &mut i.events, held, |_| true, |_, _| true).is_empty()
}

/// What Quick Actions (Ctrl+Shift+P) did this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quick {
    /// Run this action.
    Run(&'static str),
    /// Esc, or a click outside.
    Close,
}

/// Quick Actions for an app with no list of its own: every action of `map` but those in
/// `leave_out` (Quick Actions itself), ranked by what's typed, with their keys now. `state`
/// gives a check box to actions that are on or off. Call it every frame while `panel` is open.
pub fn quick_actions(ctx: &egui::Context, panel: &mut crate::quick::QuickPanel, map: &Keymap, leave_out: &[&str], state: impl Fn(&Action) -> Option<bool>) -> Option<Quick> {
    use crate::quick::{QuickEvent, QuickRow, QuickText, fuzzy_score, legend};
    let q = panel.query.trim().to_string();
    let mut ranked: Vec<(i32, &Action)> = map
        .actions()
        .iter()
        .filter(|a| !leave_out.contains(&a.id))
        .filter_map(|a| {
            let label = a.words().trim_end_matches('…');
            fuzzy_score(label, &q).max(fuzzy_score(&format!("{} {label}", group_words(a.group)), &q).map(|v| v - 200)).map(|v| (v, a))
        })
        .collect();
    if !q.is_empty() {
        ranked.sort_by_key(|r| std::cmp::Reverse(r.0));
    }
    let rows: Vec<QuickRow> = ranked.iter().map(|(_, a)| QuickRow::Command { group: group_words(a.group).to_string(), label: a.words().to_string(), keys: map.shown(a), state: state(a) }).collect();
    let keys = legend(&[("Up/Down", t!("quick-choose")), ("Enter", t!("quick-run")), ("Esc", t!("quick-close"))]);
    let text = QuickText { hint: t!("quick-actions-hint"), empty: t!("quick-actions-none"), legend: &keys, none: "" };
    match panel.show(ctx, "rivet-quick-actions", &rows, &text, None)? {
        QuickEvent::Pick(i) => ranked.get(i).map(|(_, a)| Quick::Run(a.id)).or(Some(Quick::Close)),
        QuickEvent::Close => Some(Quick::Close),
    }
}

/// The ids of actions that close the window or quit: an app whose keymap has one decides its
/// own quit key.
const QUITS: [&str; 2] = ["quit", "close_window"];

fn owns_quit_id() -> egui::Id {
    egui::Id::unique("rivet-keys-owns-quit")
}

/// Ctrl+Q closes the window in an app whose keymap has no quit of its own, with exactly Ctrl
/// held, in place of egui's own Ctrl+Q, which also took Ctrl+Shift+Q and Ctrl+Alt+Q.
/// [crate::theme::apply] sets it up for every app.
pub fn quit_exactly(ctx: &egui::Context) {
    ctx.add_plugin(ExactQuit);
}

struct ExactQuit;

impl egui::Plugin for ExactQuit {
    fn debug_name(&self) -> &'static str {
        "rivet-exact-quit"
    }

    fn setup(&mut self, ctx: &egui::Context) {
        ctx.options_mut(|o| o.quit_shortcuts.clear());
    }

    fn on_end_pass(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let now = ctx.cumulative_frame_nr();
        if ctx.data(|d| d.get_temp::<u64>(owns_quit_id())).is_some_and(|at| at == now) || page::listening(&ctx) {
            return;
        }
        if ctx.input_mut(|i| take(i, Modifiers::COMMAND, Key::Q)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

/// The keys Softcore keeps for itself while it runs the session, so the Keyboard page can say
/// which an app would never see.
pub mod softcore {
    use std::sync::OnceLock;

    use super::{Chord, Code, Key};

    /// Whether Softcore runs this session.
    fn running() -> bool {
        std::env::var_os("SOFTCORE_SOCKET").is_some_and(|s| !s.is_empty()) || std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|d| d.split(':').any(|n| n.eq_ignore_ascii_case("softcore")))
    }

    static TAKEN: OnceLock<Vec<Chord>> = OnceLock::new();

    /// Softcore's bindings an app could otherwise get, read once from its settings file (only
    /// under Softcore).
    pub fn taken() -> &'static [Chord] {
        TAKEN.get_or_init(|| {
            if !running() {
                return Vec::new();
            }
            let c = softcore_settings::Config::load();
            chords(&c.binds, c.mod_key == softcore_settings::ModKey::Alt)
        })
    }

    /// Whether Softcore takes `chord` before the app sees it.
    pub fn takes(chord: &Chord) -> bool {
        taken().contains(chord)
    }

    /// The bindings an app could get: none with Super, nor with Mod unless Mod is Alt, nor the
    /// ones of several presses.
    pub fn chords(binds: &[softcore_settings::Bind], mod_is_alt: bool) -> Vec<Chord> {
        let mut out = Vec::new();
        for b in binds {
            if b.mods.logo || (b.mods.modkey && !mod_is_alt) || !b.then.is_empty() {
                continue;
            }
            let Some(key) = key(&b.key) else { continue };
            out.push(Chord { ctrl: b.mods.ctrl, alt: b.mods.alt || b.mods.modkey, shift: b.mods.shift, code: Code::Key(key) });
        }
        out
    }

    /// An xkb key name (lower case, as Softcore keeps them) as egui's key.
    fn key(name: &str) -> Option<Key> {
        Some(match name {
            "return" | "kp_enter" => Key::Enter,
            "escape" => Key::Escape,
            "prior" | "page_up" => Key::PageUp,
            "next" | "page_down" => Key::PageDown,
            "grave" => Key::Backtick,
            "minus" => Key::Minus,
            "equal" => Key::Equals,
            "comma" => Key::Comma,
            "period" => Key::Period,
            "slash" => Key::Slash,
            "backslash" => Key::Backslash,
            "semicolon" => Key::Semicolon,
            "apostrophe" => Key::Quote,
            "bracketleft" => Key::OpenBracket,
            "bracketright" => Key::CloseBracket,
            n if n.len() == 1 => Key::from_name(&n.to_ascii_uppercase())?,
            n if n.starts_with('f') && n[1..].chars().all(|c| c.is_ascii_digit()) => Key::from_name(&n.to_ascii_uppercase())?,
            n => {
                let mut c = n.chars();
                let first = c.next()?.to_ascii_uppercase();
                Key::from_name(&format!("{first}{}", c.as_str()))?
            }
        })
    }
}

#[cfg(test)]
mod tests;
