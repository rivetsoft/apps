//! What the virtual keyboard presses: a text, one key after another, or key combinations such
//! as `ctrl+s`, and the keymap it hands the compositor, which has exactly the keys those need.
//! Each character gets a key of its own, so any text can be typed whatever the layout.

use xkbcommon::xkb;

/// One key pressed with modifiers held, each a keysym.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Press {
    pub mods: Vec<u32>,
    pub key: u32,
}

const SHIFT: u32 = 0xffe1;
const CONTROL: u32 = 0xffe3;
const ALT: u32 = 0xffe9;
const SUPER: u32 = 0xffeb;
const RETURN: u32 = 0xff0d;
const TAB: u32 = 0xff09;

/// The longest text one call types.
pub const TEXT_MAX: usize = 4000;

fn modifier(name: &str) -> Option<u32> {
    match name.to_ascii_lowercase().as_str() {
        "shift" => Some(SHIFT),
        "ctrl" | "control" => Some(CONTROL),
        "alt" => Some(ALT),
        "super" | "win" | "meta" | "logo" | "mod4" => Some(SUPER),
        _ => None,
    }
}

/// A key by its name (`Return`, `F5`, `Left`, `a`), any case, or a few common short names.
fn key(name: &str) -> Result<u32, String> {
    let mut chars = name.chars();
    if let (Some(c), None) = (chars.next(), chars.next()) {
        return character(c);
    }
    if let Some(m) = modifier(name) {
        return Ok(m);
    }
    let name = match name.to_ascii_lowercase().as_str() {
        "enter" => "Return",
        "esc" => "Escape",
        "backspace" => "BackSpace",
        "del" => "Delete",
        "ins" => "Insert",
        "pageup" | "pgup" => "Prior",
        "pagedown" | "pgdn" => "Next",
        "plus" => "plus",
        _ => name,
    };
    let found = xkb::keysym_from_name(name, xkb::KEYSYM_NO_FLAGS).raw();
    let found = if found == 0 { xkb::keysym_from_name(name, xkb::KEYSYM_CASE_INSENSITIVE).raw() } else { found };
    if found == 0 {
        return Err(format!("There's no key called {name}. Use names like Return, Escape, Tab, BackSpace, Delete, Left, Page_Down, F5 or a single character, with ctrl+, shift+, alt+ or super+ in front."));
    }
    Ok(found)
}

fn character(c: char) -> Result<u32, String> {
    match c {
        '\n' | '\r' => Ok(RETURN),
        '\t' => Ok(TAB),
        c if c.is_control() => Err(format!("A control character (U+{:04X}) can't be typed. Use key for keys such as Escape.", c as u32)),
        c => match xkb::utf32_to_keysym(c as u32).raw() {
            0 => Err(format!("{c} can't be typed.")),
            k => Ok(k),
        },
    }
}

/// Key combinations split by spaces, each keys joined by +: `ctrl+shift+t`, `alt+Left Return`.
/// A + on its own is the plus key: `ctrl++`.
pub fn combos(text: &str) -> Result<Vec<Press>, String> {
    let mut out = Vec::new();
    for combo in text.split_whitespace() {
        let mut parts: Vec<&str> = combo.split('+').collect();
        if combo.ends_with("++") || combo == "+" {
            parts.retain(|p| !p.is_empty());
            parts.push("+");
        }
        if parts.iter().any(|p| p.is_empty()) {
            return Err(format!("{combo} isn't a key combination. Write it like ctrl+s or alt+Left."));
        }
        let (last, held) = parts.split_last().ok_or("Say which keys to press, like ctrl+s.")?;
        let mods = held.iter().map(|m| modifier(m).ok_or_else(|| format!("{m} isn't a modifier. Use ctrl, shift, alt or super in front of the key."))).collect::<Result<Vec<_>, _>>()?;
        out.push(Press { mods, key: key(last)? });
    }
    if out.is_empty() {
        return Err("Say which keys to press, like ctrl+s or Return.".into());
    }
    Ok(out)
}

/// A text, one key a character.
pub fn typed(text: &str) -> Result<Vec<Press>, String> {
    if text.is_empty() {
        return Err("Say what text to type.".into());
    }
    if text.chars().count() > TEXT_MAX {
        return Err(format!("That's over {TEXT_MAX} characters. Type it in parts."));
    }
    text.chars().map(|c| character(c).map(|key| Press { mods: Vec::new(), key })).collect()
}

/// Where a US keyboard has the keysym without Shift, as an evdev key number: digits, the
/// unshifted letters and symbols, and the keys that edit, move and modify. Apps match Ctrl and a
/// digit, and symbols such as Ctrl+comma, by the key's place, so those keys are put there.
fn place(sym: u32) -> Option<u32> {
    const ROWS: [(&str, u32); 4] = [("1234567890-=", 2), ("qwertyuiop[]", 16), ("asdfghjkl;'`", 30), ("zxcvbnm,./", 44)];
    if let Some(c) = char::from_u32(sym).filter(|c| c.is_ascii_graphic()) {
        if c == '\\' {
            return Some(43);
        }
        return ROWS.iter().find_map(|(row, first)| row.find(c).map(|i| first + i as u32));
    }
    Some(match sym {
        0x20 => 57,
        0xff1b => 1,
        0xff08 => 14,
        TAB => 15,
        RETURN => 28,
        CONTROL => 29,
        SHIFT => 42,
        ALT => 56,
        SUPER => 125,
        0xffbe..=0xffc7 => 59 + (sym - 0xffbe),
        0xffc8 => 87,
        0xffc9 => 88,
        0xff50 => 102,
        0xff52 => 103,
        0xff55 => 104,
        0xff51 => 105,
        0xff53 => 106,
        0xff57 => 107,
        0xff54 => 108,
        0xff56 => 109,
        0xff63 => 110,
        0xffff => 111,
        _ => return None,
    })
}

/// The key numbers left for keysyms with no place: past the keyboard's main block and keypad,
/// clear of every place, and below 248 (key numbers stop at 255, 8 above the keymap's own).
fn spare() -> impl Iterator<Item = u32> {
    (122..248).filter(|n| *n != 125)
}

/// How many keysyms without a place a keymap can hold.
pub fn spare_keys() -> usize {
    spare().count()
}

/// Whether a keymap can hold all of `syms`.
pub fn fits(syms: &[u32]) -> bool {
    syms.iter().filter(|s| place(**s).is_none()).count() <= spare_keys()
}

/// A keymap with one key for each keysym the presses need, and each keysym's key number as the
/// virtual keyboard sends it (the evdev number, 8 below the keymap's). A keysym with a place on a
/// US keyboard (`place`) has that key, and the rest have spare ones.
pub fn keymap(presses: &[Press]) -> (String, Vec<(u32, u32)>) {
    let mut syms: Vec<u32> = Vec::new();
    for p in presses {
        for s in p.mods.iter().chain([&p.key]) {
            if !syms.contains(s) {
                syms.push(*s);
            }
        }
    }
    let mut codes = String::new();
    let mut symbols = String::new();
    let mut map = Vec::new();
    let mut spare = spare();
    for s in &syms {
        let Some(n) = place(*s).or_else(|| spare.next()) else { break };
        codes.push_str(&format!("    <K{n}> = {};\n", n + 8));
        symbols.push_str(&format!("    key <K{n}> {{ [ {} ] }};\n", xkb::keysym_get_name(xkb::Keysym::new(*s))));
        let group = match *s {
            SHIFT => Some("Shift"),
            CONTROL => Some("Control"),
            ALT => Some("Mod1"),
            SUPER => Some("Mod4"),
            _ => None,
        };
        if let Some(group) = group {
            symbols.push_str(&format!("    modifier_map {group} {{ <K{n}> }};\n"));
        }
        map.push((*s, n));
    }
    let most = map.iter().map(|(_, n)| *n).max().unwrap_or(1);
    let text = format!("xkb_keymap {{\nxkb_keycodes \"rivet\" {{\n    minimum = 8;\n    maximum = {};\n{codes}}};\nxkb_types \"rivet\" {{ include \"complete\" }};\nxkb_compatibility \"rivet\" {{ include \"complete\" }};\nxkb_symbols \"rivet\" {{\n{symbols}}};\n}};\n", most + 8);
    (text, map)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combinations_are_read_with_modifiers_held() {
        assert_eq!(combos("ctrl+s").unwrap(), [Press { mods: vec![CONTROL], key: 0x73 }]);
        assert_eq!(combos("Ctrl+Shift+T  alt+Left return").unwrap(), [Press { mods: vec![CONTROL, SHIFT], key: 0x54 }, Press { mods: vec![ALT], key: 0xff51 }, Press { mods: vec![], key: RETURN }]);
        assert_eq!(combos("ctrl++").unwrap(), [Press { mods: vec![CONTROL], key: 0x2b }]);
        assert_eq!(combos("enter esc pagedown F5 super").unwrap().iter().map(|p| p.key).collect::<Vec<_>>(), [RETURN, 0xff1b, 0xff56, 0xffc2, SUPER]);
        assert!(combos("ctrl+Nothing").unwrap_err().starts_with("There's no key called Nothing."));
        assert!(combos("hyper+a").unwrap_err().starts_with("hyper isn't a modifier."));
        assert!(combos(" ").unwrap_err().starts_with("Say which keys"));
    }

    #[test]
    fn any_text_is_typed_a_key_a_character() {
        assert_eq!(typed("Hé\n").unwrap().iter().map(|p| p.key).collect::<Vec<_>>(), [0x48, 0xe9, RETURN]);
        assert_eq!(typed("✓🙂").unwrap().iter().map(|p| p.key).collect::<Vec<_>>(), [0xaf3, 0x101f642], "a legacy keysym where there is one, else the character's own");
        assert!(typed("a\u{1b}").unwrap_err().contains("control character"));
        assert!(typed("").is_err() && typed(&"x".repeat(TEXT_MAX + 1)).is_err());
    }

    #[test]
    fn the_keymap_has_one_key_for_each_keysym() {
        let presses = [typed("aba🙂").unwrap(), combos("ctrl+a").unwrap()].concat();
        let (text, map) = keymap(&presses);
        assert_eq!(map, [(0x61, 30), (0x62, 48), (0x101f642, 122), (CONTROL, 29)]);
        assert!(text.contains("<K30> = 38;") && text.contains("maximum = 130;"), "{text}");
        assert!(text.contains("key <K30> { [ a ] };") && text.contains("key <K122> { [ U1F642 ] };") && text.contains("key <K29> { [ Control_L ] };"), "{text}");
        assert!(text.contains("modifier_map Control { <K29> };"), "{text}");
        let context = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
        assert!(xkb::Keymap::new_from_string(&context, text, xkb::KEYMAP_FORMAT_TEXT_V1, xkb::KEYMAP_COMPILE_NO_FLAGS).is_some(), "the compositor can read it");
    }

    #[test]
    fn digits_and_symbols_are_where_a_keyboard_has_them() {
        // Apps match Ctrl and a digit by the key's place: Ctrl+2 has to come from the 2 key.
        let (_, map) = keymap(&combos("ctrl+2 ctrl+comma ctrl+0 ctrl+minus ctrl+slash shift+Tab alt+F4 F12 Escape Left").unwrap());
        let at = |sym: u32| map.iter().find(|(s, _)| *s == sym).map(|(_, n)| *n);
        assert_eq!([at(0x32), at(0x2c), at(0x30), at(0x2d), at(0x2f), at(TAB), at(0xffc1), at(0xffc9), at(0xff1b), at(0xff51)], [Some(3), Some(51), Some(11), Some(12), Some(53), Some(15), Some(62), Some(88), Some(1), Some(105)]);
        // Characters with no place of their own (shifted, or not on a US keyboard) take spare keys, never a place.
        let (_, map) = keymap(&typed("!A€").unwrap());
        assert!(map.iter().all(|(_, n)| (122..248).contains(n) && *n != 125), "{map:?}");
    }

    #[test]
    fn every_place_is_one_key() {
        let syms: Vec<u32> = (0x20..=0x7e).chain([0xff0d, 0xff09, 0xff08, 0xff1b, 0xffff, 0xff63, 0xff50, 0xff57, 0xff55, 0xff56, 0xff51, 0xff52, 0xff53, 0xff54, 0xffe1, 0xffe3, 0xffe9, 0xffeb]).chain(0xffbe..=0xffc9).collect();
        let mut places: Vec<u32> = syms.iter().filter_map(|s| place(*s)).collect();
        let count = places.len();
        places.sort_unstable();
        places.dedup();
        assert_eq!(places.len(), count, "two keysyms on one key");
        assert!(places.iter().all(|n| !spare().any(|s| s == *n)), "a place among the spare keys");
        assert!(fits(&syms));
    }
}
