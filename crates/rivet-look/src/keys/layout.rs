//! The keyboard layout's own symbols, so Ctrl+Shift and a symbol key reach the action named
//! after what the key types without Shift: German's + key is Ctrl+Shift++, not Ctrl+Shift+]
//! (where the key sits on a US keyboard) or Ctrl+Shift+* (what Shift makes of it), as kitty and
//! GTK read it. egui only gives the key with Shift applied, else its US place, so the layout is
//! read from the compositor: a Wayland connection of its own asks the seat for its keymap and
//! follows its changes. Keys whose symbol isn't Latin (Russian's letters) take the Latin symbol
//! another layout in the keymap gives the same key, else their US place as before.

use std::collections::HashMap;
use std::ffi::CString;
use std::sync::{Arc, Once, RwLock};

use eframe::egui::Key;
use xkbcommon_dl::{xkb_context_flags, xkb_keymap, xkb_keymap_compile_flags, xkb_keymap_format, xkb_rule_names, xkbcommon_option};

/// Each key's symbols without and with Shift, in each layout (group) of a keymap, by evdev code.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Layout {
    keys: HashMap<u32, Vec<[Option<char>; 2]>>,
}

/// Keys whose symbol depends on the layout, by egui's name for their US place, and their evdev codes.
const PLACES: &[(Key, u32)] = &[
    (Key::Num1, 2),
    (Key::Num2, 3),
    (Key::Num3, 4),
    (Key::Num4, 5),
    (Key::Num5, 6),
    (Key::Num6, 7),
    (Key::Num7, 8),
    (Key::Num8, 9),
    (Key::Num9, 10),
    (Key::Num0, 11),
    (Key::Minus, 12),
    (Key::Equals, 13),
    (Key::Q, 16),
    (Key::W, 17),
    (Key::E, 18),
    (Key::R, 19),
    (Key::T, 20),
    (Key::Y, 21),
    (Key::U, 22),
    (Key::I, 23),
    (Key::O, 24),
    (Key::P, 25),
    (Key::OpenBracket, 26),
    (Key::CloseBracket, 27),
    (Key::A, 30),
    (Key::S, 31),
    (Key::D, 32),
    (Key::F, 33),
    (Key::G, 34),
    (Key::H, 35),
    (Key::J, 36),
    (Key::K, 37),
    (Key::L, 38),
    (Key::Semicolon, 39),
    (Key::Quote, 40),
    (Key::Backtick, 41),
    (Key::Backslash, 43),
    (Key::Z, 44),
    (Key::X, 45),
    (Key::C, 46),
    (Key::V, 47),
    (Key::B, 48),
    (Key::N, 49),
    (Key::M, 50),
    (Key::Comma, 51),
    (Key::Period, 52),
    (Key::Slash, 53),
];

/// evdev codes are xkb's less 8.
const XKB_OFFSET: u32 = 8;

fn code(place: Key) -> Option<u32> {
    PLACES.iter().find(|(k, _)| *k == place).map(|(_, c)| *c)
}

/// The key egui names after a typed symbol, letters by their capital.
fn key_of(c: char) -> Option<Key> {
    if !c.is_ascii_graphic() {
        return None;
    }
    Key::from_name(&c.to_ascii_uppercase().to_string())
}

impl Layout {
    /// A keymap in xkb's text format, as the compositor sends it. None without libxkbcommon or
    /// when it can't be read.
    pub fn from_text(text: &str) -> Option<Layout> {
        let text = CString::new(text.trim_end_matches('\0')).ok()?;
        compile(|xkb, ctx| unsafe { (xkb.xkb_keymap_new_from_string)(ctx, text.as_ptr(), xkb_keymap_format::XKB_KEYMAP_FORMAT_TEXT_V1, xkb_keymap_compile_flags::XKB_KEYMAP_COMPILE_NO_FLAGS) })
    }

    /// A keymap from the system's layout names ("de", "us" with "dvorak", "us,ru").
    pub fn from_names(layout: &str, variant: &str) -> Option<Layout> {
        let (rules, model, layout, variant, options) = (CString::new("evdev").ok()?, CString::new("pc105").ok()?, CString::new(layout).ok()?, CString::new(variant).ok()?, CString::new("").ok()?);
        let names = xkb_rule_names { rules: rules.as_ptr(), model: model.as_ptr(), layout: layout.as_ptr(), variant: variant.as_ptr(), options: options.as_ptr() };
        compile(|xkb, ctx| unsafe { (xkb.xkb_keymap_new_from_names)(ctx, &names, xkb_keymap_compile_flags::XKB_KEYMAP_COMPILE_NO_FLAGS) })
    }

    /// What `key` at `place`, pressed with Shift, is called without it: the symbol the
    /// key's layout gives it with no Shift (or a Latin one when that isn't Latin). None when the
    /// layout doesn't know the key or gives it no symbol egui has a name for.
    pub fn base(&self, key: Key, place: Option<Key>) -> Option<Key> {
        let groups = self.keys.get(&code(place?)?)?;
        // With more than one layout, the one in use is the one whose shifted symbol egui saw;
        // when egui fell back to the key's place, it saw a symbol it has no name for.
        let fits = |g: &[Option<char>; 2]| match g[1].map(key_of) {
            Some(Some(k)) => k == key,
            Some(None) => Some(key) == place,
            None => false,
        };
        let group = if groups.len() > 1 { groups.iter().position(fits).unwrap_or(0) } else { 0 };
        match groups.get(group)?[0] {
            Some(c) if c.is_ascii_graphic() => key_of(c),
            Some(c) if c.is_alphabetic() && !is_latin(c) => groups.iter().filter_map(|g| g[0]).find(char::is_ascii_graphic).and_then(key_of),
            _ => None,
        }
    }
}

fn is_latin(c: char) -> bool {
    // Latin-1 Supplement up to Latin Extended Additional.
    c.is_ascii() || ('\u{00C0}'..='\u{024F}').contains(&c) || ('\u{1E00}'..='\u{1EFF}').contains(&c)
}

/// Read a keymap `make` compiles into a [Layout].
fn compile(make: impl FnOnce(&xkbcommon_dl::XkbCommon, *mut xkbcommon_dl::xkb_context) -> *mut xkb_keymap) -> Option<Layout> {
    let xkb = xkbcommon_option()?;
    // SAFETY: each pointer is checked before use and released before returning; the symbols
    // read are copied out while the keymap is alive.
    unsafe {
        let ctx = (xkb.xkb_context_new)(xkb_context_flags::XKB_CONTEXT_NO_FLAGS);
        if ctx.is_null() {
            return None;
        }
        let keymap = make(xkb, ctx);
        (xkb.xkb_context_unref)(ctx);
        if keymap.is_null() {
            return None;
        }
        let mut keys = HashMap::new();
        for &(_, evdev) in PLACES {
            let kc = evdev + XKB_OFFSET;
            let groups = (xkb.xkb_keymap_num_layouts_for_key)(keymap, kc);
            let mut row = Vec::new();
            for g in 0..groups {
                let mut levels = [None, None];
                for (level, slot) in levels.iter_mut().enumerate() {
                    let mut syms = std::ptr::null();
                    let n = (xkb.xkb_keymap_key_get_syms_by_level)(keymap, kc, g, level as u32, &mut syms);
                    if n > 0 && !syms.is_null() {
                        *slot = char::from_u32((xkb.xkb_keysym_to_utf32)(*syms)).filter(|c| *c != '\0');
                    }
                }
                row.push(levels);
            }
            if !row.is_empty() {
                keys.insert(evdev, row);
            }
        }
        (xkb.xkb_keymap_unref)(keymap);
        Some(Layout { keys })
    }
}

static CURRENT: RwLock<Option<Arc<Layout>>> = RwLock::new(None);
static FOLLOW: Once = Once::new();

/// The seat's layout, read from the compositor the first time it's asked and followed after.
/// None away from Wayland, without libxkbcommon, and in rivet-look's own checks.
pub fn current() -> Option<Arc<Layout>> {
    if cfg!(test) {
        return None;
    }
    FOLLOW.call_once(wayland::follow);
    CURRENT.read().ok()?.clone()
}

fn set(layout: Option<Layout>) {
    if let Ok(mut now) = CURRENT.write() {
        *now = layout.map(Arc::new);
    }
}

mod wayland {
    use std::os::unix::fs::FileExt;

    use wayland_client::protocol::wl_keyboard::{self, KeymapFormat, WlKeyboard};
    use wayland_client::protocol::wl_registry::{self, WlRegistry};
    use wayland_client::protocol::wl_seat::{self, Capability, WlSeat};
    use wayland_client::{Connection, Dispatch, Proxy, QueueHandle, WEnum};

    #[derive(Default)]
    struct State {
        seat: Option<WlSeat>,
        keyboard: Option<WlKeyboard>,
    }

    /// Ask for the keymap and wait for it, so the first press already has it, then follow its
    /// changes on a thread of its own.
    pub(super) fn follow() {
        let Ok(conn) = Connection::connect_to_env() else { return };
        let mut queue = conn.new_event_queue::<State>();
        let qh = queue.handle();
        let mut state = State::default();
        conn.display().get_registry(&qh, ());
        // Globals, then the seat's capabilities, then the keymap.
        for _ in 0..3 {
            if queue.roundtrip(&mut state).is_err() {
                return;
            }
        }
        if state.keyboard.is_none() {
            return;
        }
        let _ = std::thread::Builder::new().name("rivet-keymap".into()).spawn(move || while queue.blocking_dispatch(&mut state).is_ok() {});
    }

    impl Dispatch<WlRegistry, ()> for State {
        fn event(state: &mut Self, registry: &WlRegistry, event: wl_registry::Event, _: &(), _: &Connection, qh: &QueueHandle<Self>) {
            if let wl_registry::Event::Global { name, interface, version } = event
                && interface == WlSeat::interface().name
                && state.seat.is_none()
            {
                state.seat = Some(registry.bind::<WlSeat, _, _>(name, version.min(5), qh, ()));
            }
        }
    }

    impl Dispatch<WlSeat, ()> for State {
        fn event(state: &mut Self, seat: &WlSeat, event: wl_seat::Event, _: &(), _: &Connection, qh: &QueueHandle<Self>) {
            if let wl_seat::Event::Capabilities { capabilities: WEnum::Value(caps) } = event {
                let has = caps.contains(Capability::Keyboard);
                match (has, state.keyboard.take()) {
                    (true, Some(k)) => state.keyboard = Some(k),
                    (true, None) => state.keyboard = Some(seat.get_keyboard(qh, ())),
                    (false, Some(k)) => {
                        if k.version() >= 3 {
                            k.release();
                        }
                        super::set(None);
                    }
                    (false, None) => {}
                }
            }
        }
    }

    impl Dispatch<WlKeyboard, ()> for State {
        fn event(_: &mut Self, _: &WlKeyboard, event: wl_keyboard::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
            if let wl_keyboard::Event::Keymap { format: WEnum::Value(KeymapFormat::XkbV1), fd, size } = event {
                // Read where it starts, without moving an offset other clients may share.
                let mut bytes = vec![0; size as usize];
                let file = std::fs::File::from(fd);
                let layout = file.read_exact_at(&mut bytes, 0).ok().and_then(|_| super::Layout::from_text(&String::from_utf8_lossy(&bytes)));
                super::set(layout);
            }
        }
    }
}
