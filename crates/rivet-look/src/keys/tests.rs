use super::*;

const CS: Modifiers = Modifiers { ctrl: true, shift: true, alt: false, mac_cmd: false, command: true };
const C: Modifiers = Modifiers::COMMAND;

fn ev(key: Key, physical: Option<Key>, modifiers: Modifiers) -> Event {
    Event::Key { key, physical_key: physical, pressed: true, repeat: false, modifiers }
}

fn take(map: &Keymap, events: Vec<Event>) -> (Vec<&'static str>, usize) {
    let mut events = events;
    let hits = map.take_from(&mut events, Modifiers::NONE, |_| true);
    (hits, events.len())
}

fn one(map: &Keymap, e: Event) -> Option<&'static str> {
    take(map, vec![e]).0.first().copied()
}

fn chord(s: &str) -> Chord {
    Chord::parse(s).unwrap()
}

#[test]
fn keys_read_and_write_as_the_menus_write_them() {
    for k in ["Ctrl+Shift+N", "Ctrl++", "Ctrl+-", "Ctrl+,", "Alt+Up", "F9", "Ctrl+PgDn", "Ctrl+?", "#", "Alt+`", "Ctrl+Alt+Shift+.", "Shift+Insert", "Esc", "Ctrl+Shift+]", "Alt+1"] {
        assert_eq!(chord(k).to_string(), k);
    }
    assert_eq!(chord("shift+ctrl+n").to_string(), "Ctrl+Shift+N");
    assert_eq!(chord("Ctrl+PageDown").to_string(), "Ctrl+PgDn");
    assert_eq!(chord("Alt+grave"), chord("Alt+`"));
    assert_eq!(chord("Ctrl+Plus"), chord("Ctrl++"));
    assert_eq!(Chord::parse("Super+L"), Err(ParseError::Super));
    assert!(Chord::parse("Ctrl+Nope").is_err());
    assert!(Chord::parse("Ctrl+#").is_err(), "a typed symbol never comes with Ctrl");
    assert_eq!(chord("Shift+#"), chord("#"));
}

#[test]
fn lists_keep_a_comma_key() {
    assert_eq!(parse_list("Ctrl+,, Ctrl+P").unwrap(), vec![chord("Ctrl+,"), chord("Ctrl+P")]);
    assert_eq!(parse_list("Ctrl+, Ctrl+P").unwrap(), vec![chord("Ctrl+,"), chord("Ctrl+P")]);
    assert_eq!(parse_list("Ctrl++, Ctrl+-").unwrap(), vec![chord("Ctrl++"), chord("Ctrl+-")]);
    assert_eq!(parse_list("Ctrl+,").unwrap(), vec![chord("Ctrl+,")]);
    assert!(parse_list("").unwrap().is_empty());
    assert_eq!(parse_list("+, =, Ctrl++").unwrap(), vec![chord("+"), chord("="), chord("Ctrl++")]);
    for l in ["Ctrl+,, Ctrl+P", "Ctrl+Tab, Ctrl+PgDn", "F1, Ctrl+?", "+, =, Ctrl++"] {
        assert_eq!(list_text(&parse_list(l).unwrap()), l);
    }
}

const PRINT: Action = Action::new("print", "Print", "File", "Ctrl+P");
const ACTIONS_: Action = Action::new("actions", "Quick Actions", "Window", "Ctrl+Shift+P");

#[test]
fn modifiers_match_exactly_whatever_the_order() {
    for order in [[PRINT, ACTIONS_], [ACTIONS_, PRINT]] {
        let map = Keymap::new(&order);
        assert_eq!(one(&map, ev(Key::P, Some(Key::P), CS)), Some("actions"));
        assert_eq!(one(&map, ev(Key::P, Some(Key::P), C)), Some("print"));
        assert_eq!(one(&map, ev(Key::P, Some(Key::P), Modifiers::ALT | Modifiers::COMMAND)), None);
        assert_eq!(one(&map, ev(Key::P, Some(Key::P), Modifiers::NONE)), None);
    }
}

const CLOSE_TAB: Action = Action::new("close_tab", "Close Tab", "File", "Ctrl+Shift+Q");
const SELECT_ALL: Action = Action::new("select_all", "Select All", "Edit", "Ctrl+Shift+A");
const ZOOM: Action = Action::new("zoom", "Zoom Pane", "View", "Ctrl+Shift+Z");
const NEW_TAB: Action = Action::new("new_tab", "New Tab", "File", "Ctrl+Shift+T");
const CLOSE: Action = Action::new("close", "Close", "File", "Ctrl+W");
const UNDO: Action = Action::new("undo", "Undo", "Edit", "Ctrl+Z");

#[test]
fn azerty_letters_are_the_letters_typed() {
    // AZERTY's A sits where QWERTY has Q, and Close Tab is declared first.
    let map = Keymap::new(&[CLOSE_TAB, SELECT_ALL]);
    assert_eq!(one(&map, ev(Key::A, Some(Key::Q), CS)), Some("select_all"));
    assert_eq!(one(&map, ev(Key::Q, Some(Key::A), CS)), Some("close_tab"));
    // Its Z sits where QWERTY has W: Ctrl+Z is undo, never Close.
    let map = Keymap::new(&[CLOSE, UNDO]);
    assert_eq!(one(&map, ev(Key::Z, Some(Key::W), C)), Some("undo"));
    let map = Keymap::new(&[CLOSE]);
    assert_eq!(one(&map, ev(Key::Z, Some(Key::W), C)), None, "a Latin letter never falls back to its place");
}

#[test]
fn qwertz_y_is_not_z() {
    let map = Keymap::new(&[ZOOM]);
    assert_eq!(take(&map, vec![ev(Key::Y, Some(Key::Z), CS)]), (vec![], 1));
    assert_eq!(one(&map, ev(Key::Z, Some(Key::Y), CS)), Some("zoom"));
}

#[test]
fn dvorak_follows_the_letters_on_the_keys() {
    // Dvorak's P is where QWERTY has R.
    let reload = Action::new("reload", "Reload", "View", "Ctrl+R");
    let map = Keymap::new(&[reload, PRINT]);
    assert_eq!(one(&map, ev(Key::P, Some(Key::R), C)), Some("print"));
    assert_eq!(one(&map, ev(Key::R, Some(Key::O), C)), Some("reload"));
}

#[test]
fn russian_keys_work_by_place() {
    // egui has no name for Cyrillic letters, so it reports the place for both.
    let map = Keymap::new(&[NEW_TAB, SELECT_ALL]);
    assert_eq!(one(&map, ev(Key::T, Some(Key::T), CS)), Some("new_tab"));
    // A key whose typed name is no Latin letter falls back to its place.
    assert_eq!(one(&map, ev(Key::Num0, Some(Key::T), CS)), Some("new_tab"));
}

#[test]
fn digits_go_by_place() {
    let tab6 = Action::new("tab6", "Tab 6", "Go", "Alt+6");
    let view6 = Action::new("view6", "View 6", "View", "Ctrl+6");
    let smaller = Action::new("smaller", "Smaller", "View", "Ctrl+-");
    let map = Keymap::new(&[smaller, view6, tab6]);
    // AZERTY's 6 key types "-", which egui names Minus.
    assert_eq!(one(&map, ev(Key::Minus, Some(Key::Num6), C)), Some("view6"));
    assert_eq!(one(&map, ev(Key::Minus, Some(Key::Num6), Modifiers::ALT)), Some("tab6"));
    // With no Ctrl+6, the same key is Ctrl+-.
    let map = Keymap::new(&[smaller]);
    assert_eq!(one(&map, ev(Key::Minus, Some(Key::Num6), C)), Some("smaller"));
    // AZERTY's 1 types "&", which egui has no name for, so the place comes through.
    let first = Action::new("first", "First", "View", "Ctrl+1");
    assert_eq!(one(&Keymap::new(&[first]), ev(Key::Num1, Some(Key::Num1), C)), Some("first"));
}

#[test]
fn symbols_match_with_or_without_shift() {
    let keys = Action::new("keys", "Keyboard Shortcuts", "Help", "F1, Ctrl+?");
    let map = Keymap::new(&[keys]);
    // US: Ctrl+Shift+/ types "?".
    assert_eq!(one(&map, ev(Key::Questionmark, Some(Key::Slash), CS)), Some("keys"));
    // AZERTY: Ctrl+Shift+, types "?".
    assert_eq!(one(&map, ev(Key::Questionmark, Some(Key::M), CS)), Some("keys"));
    assert_eq!(one(&map, ev(Key::F1, Some(Key::F1), Modifiers::NONE)), Some("keys"));
    // Terminal's Ctrl+Shift+=: US types "+", the place is "=".
    let bigger = Action::new("bigger", "Bigger Text", "View", "Ctrl+Shift+=");
    assert_eq!(one(&Keymap::new(&[bigger]), ev(Key::Plus, Some(Key::Equals), CS)), Some("bigger"));
}

#[test]
fn an_exact_symbol_wins_over_one_with_any_shift() {
    let indent = Action::new("indent", "Indent", "Edit", "Ctrl+]");
    let unfold = Action::new("unfold", "Unfold", "Edit", "Ctrl+Shift+]");
    let map = Keymap::new(&[indent, unfold]);
    assert_eq!(one(&map, ev(Key::CloseBracket, Some(Key::CloseBracket), C)), Some("indent"));
    assert_eq!(one(&map, ev(Key::CloseBracket, Some(Key::CloseBracket), CS)), Some("unfold"));
    // US: Ctrl+Shift+] types "}".
    assert_eq!(one(&map, ev(Key::CloseCurlyBracket, Some(Key::CloseBracket), CS)), Some("unfold"));
}

#[test]
fn typed_symbols_match_the_text() {
    let delete = Action::new("delete", "Delete", "Message", "Delete, #").browse();
    let map = Keymap::new(&[delete]);
    let mut events = vec![Event::Text("#".into())];
    assert_eq!(map.take_from(&mut events, Modifiers::SHIFT, |_| true), vec!["delete"]);
    assert!(events.is_empty());
    let mut events = vec![Event::Text("#".into())];
    assert!(map.take_from(&mut events, C, |_| true).is_empty());
    let mut events = vec![Event::Text("##".into())];
    assert!(map.take_from(&mut events, Modifiers::NONE, |_| true).is_empty());
}

#[test]
fn only_reachable_scopes_take_keys() {
    let rename = Action::new("rename", "Rename", "Edit", "F2").browse();
    let bold = Action::new("bold", "Bold", "Format", "Ctrl+B").text();
    let map = Keymap::new(&[rename, bold]);
    let typing = |s: Scope| s != Scope::Browse;
    let mut events = vec![ev(Key::F2, Some(Key::F2), Modifiers::NONE), ev(Key::B, Some(Key::B), C)];
    assert_eq!(map.take_from(&mut events, Modifiers::NONE, typing), vec!["bold"]);
    assert_eq!(events.len(), 1, "the key no action took stays for the widgets");
}

#[test]
fn several_keys_in_a_frame_run_in_order() {
    let map = Keymap::new(&[CLOSE, NEW_TAB]);
    let (hits, left) = take(&map, vec![ev(Key::T, Some(Key::T), CS), Event::Text("x".into()), ev(Key::W, Some(Key::W), C)]);
    assert_eq!(hits, vec!["new_tab", "close"]);
    assert_eq!(left, 1);
    // A key let go is never an action.
    let up = Event::Key { key: Key::W, physical_key: Some(Key::W), pressed: false, repeat: false, modifiers: C };
    assert_eq!(take(&map, vec![up]), (vec![], 1));
}

#[test]
fn clashes_are_found_in_scopes_that_meet() {
    let a = Action::new("a", "A", "G", "Ctrl+N");
    let b = Action::new("b", "B", "G", "Ctrl+Shift+N, Ctrl+N").browse();
    let c = Action::new("c", "C", "G", "J").browse();
    let d = Action::new("d", "D", "G", "J").text();
    assert_eq!(clashes(&[a, b, c, d]), vec![Clash { first: "a", second: "b", keys: "Ctrl+N".into() }]);
    assert!(check(&[c, d]).is_empty(), "Browse and Text never meet");
    let bad = Action::new("Bad id", "Bad", "G", "Ctrl+Nope");
    let problems = check(&[a, a, bad]);
    assert_eq!(problems.len(), 4, "{problems:?}");
}

#[test]
fn the_settings_file_keeps_only_what_changed() {
    let file = rivet_xdg::settings::Settings::parse("theme=dark\nkeys.close=Ctrl+J\nkeys.new_tab=\nkeys.undo=Ctrl+Nope\nkeys.gone=Ctrl+G\n");
    let mut map = Keymap::load(&[CLOSE, NEW_TAB, UNDO], &file);
    assert_eq!(map.text(&CLOSE), "Ctrl+J");
    assert!(map.keys(&NEW_TAB).is_empty(), "an empty value is no key");
    assert_eq!(map.text(&UNDO), "Ctrl+Z", "a line that doesn't parse leaves the default");
    assert!(map.changed(&CLOSE) && map.changed(&NEW_TAB) && !map.changed(&UNDO));
    let mut out = file.clone();
    map.store(&mut out);
    assert_eq!(out, file, "nothing changed in this run, so nothing is written");
    map.reset(&CLOSE);
    map.set(&UNDO, vec![chord("Ctrl+U"), chord("Ctrl+Alt+Z")]);
    map.store(&mut out);
    assert_eq!(out.get("keys.close"), None);
    assert_eq!(out.get("keys.undo"), Some("Ctrl+U, Ctrl+Alt+Z"));
    assert_eq!(out.get("keys.new_tab"), Some(""));
    assert_eq!(out.get("keys.gone"), Some("Ctrl+G"), "another version's action is kept");
    assert_eq!(out.get("theme"), Some("dark"));
    let again = Keymap::load(&[CLOSE, NEW_TAB, UNDO], &out);
    assert_eq!(again.keys(&UNDO), map.keys(&UNDO));
    map.reset_all();
    map.store(&mut out);
    assert!(out.keys().iter().all(|k| !k.starts_with("keys.") || *k == "keys.gone"));
}

#[test]
fn a_rebound_key_moves() {
    let mut map = Keymap::new(&[CLOSE, NEW_TAB]);
    map.set(&CLOSE, vec![chord("Ctrl+Shift+T")]);
    assert_eq!(map.used_by(&chord("Ctrl+Shift+T"), Scope::Window, "close").map(|a| a.id), Some("new_tab"));
    map.set(&NEW_TAB, vec![]);
    assert_eq!(one(&map, ev(Key::T, Some(Key::T), CS)), Some("close"));
    assert_eq!(one(&map, ev(Key::W, Some(Key::W), C)), None);
    assert_eq!(map.shown(&NEW_TAB), "");
}

#[test]
fn some_keys_are_refused() {
    let map = Keymap::new(&[CLOSE, Action::new("rename", "Rename", "Edit", "F2").browse()]);
    let rename = *map.action("rename").unwrap();
    assert_eq!(map.refusal(&CLOSE, &chord("Alt+F4")), Some(Refusal::Desktop));
    assert_eq!(map.refusal(&CLOSE, &chord("Ctrl+Alt+F2")), Some(Refusal::Desktop));
    assert_eq!(map.refusal(&CLOSE, &chord("Ctrl+Alt+Delete")), Some(Refusal::Desktop));
    assert_eq!(map.refusal(&CLOSE, &chord("J")), Some(Refusal::Types));
    assert_eq!(map.refusal(&CLOSE, &chord("Shift+J")), Some(Refusal::Types));
    assert_eq!(map.refusal(&CLOSE, &chord("Space")), Some(Refusal::Types));
    assert_eq!(map.refusal(&CLOSE, &chord("F7")), None);
    assert_eq!(map.refusal(&CLOSE, &chord("Ctrl+J")), None);
    assert_eq!(map.refusal(&rename, &chord("J")), None, "a key for lists may be a plain letter");
    let term = Keymap::new(&[CLOSE]).ctrl_needs_shift();
    assert_eq!(term.refusal(&CLOSE, &chord("Ctrl+J")), Some(Refusal::NeedsShift));
    assert_eq!(term.refusal(&CLOSE, &chord("Ctrl+Shift+J")), None);
    assert_eq!(term.refusal(&CLOSE, &chord("Ctrl+,")), None);
}

#[test]
fn keys_are_recorded_as_pressed() {
    let p = |k, ph, m| Chord::pressed(k, ph, m).map(|c| c.to_string());
    assert_eq!(p(Key::A, Some(Key::Q), CS), Some("Ctrl+Shift+A".into()));
    assert_eq!(p(Key::Minus, Some(Key::Num6), Modifiers::ALT), Some("Alt+6".into()));
    assert_eq!(p(Key::Num0, Some(Key::T), C), Some("Ctrl+T".into()));
    assert_eq!(p(Key::Questionmark, Some(Key::Slash), CS), Some("Ctrl+Shift+?".into()));
    assert_eq!(p(Key::F5, Some(Key::F5), Modifiers::NONE), Some("F5".into()));
    assert_eq!(Chord::pressed(Key::from_name("ShiftLeft").unwrap(), None, Modifiers::SHIFT), None);
}

#[test]
fn softcore_keys_an_app_could_get() {
    let binds: Vec<softcore_settings::Bind> = ["Mod+Q close-window", "Super+Tab switch-windows", "Alt+grave switch-app-windows", "Alt+Shift+grave switch-app-windows-previous", "Ctrl+Print screenshot-screen", "Mod+G,T spawn x"]
        .iter()
        .map(|l| {
            let (k, a) = l.split_once(' ').unwrap();
            softcore_settings::parse_bind(k, a).unwrap()
        })
        .collect();
    let on_super = softcore::chords(&binds, false);
    assert_eq!(on_super, vec![chord("Alt+`"), chord("Alt+Shift+`")]);
    let on_alt = softcore::chords(&binds, true);
    assert!(on_alt.contains(&chord("Alt+Q")));
    assert!(!on_alt.iter().any(|c| c.to_string().contains('G')), "chords of several presses are left out");
}

#[test]
fn softcore_no_longer_takes_ctrl_tab() {
    let c = softcore_settings::Config::default();
    let taken = softcore::chords(&c.binds, false);
    assert!(!taken.contains(&chord("Ctrl+Tab")) && !taken.contains(&chord("Ctrl+Shift+Tab")));
    assert!(taken.contains(&chord("Alt+`")));
}

fn input(key: Key, modifiers: Modifiers) -> egui::InputState {
    let mut i = egui::InputState::default();
    i.events.push(Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers });
    i
}

#[test]
fn one_key_is_taken_with_its_exact_modifiers() {
    let mut i = input(Key::P, CS);
    assert!(!super::take(&mut i, C, Key::P));
    assert!(super::take(&mut i, CS, Key::P));
    assert!(!super::take(&mut i, CS, Key::P), "taken once");
    let mut i = input(Key::R, Modifiers::SHIFT);
    assert!(!super::take(&mut i, Modifiers::NONE, Key::R));
    assert!(super::take(&mut i, Modifiers::SHIFT, Key::R));
    let mut i = input(Key::Tab, CS);
    assert!(!super::take(&mut i, C, Key::Tab));
    let mut i = input(Key::N, Modifiers { alt: true, ..C });
    assert!(!super::take(&mut i, C, Key::N));
    assert!(super::take(&mut i, Modifiers { alt: true, ..C }, Key::N));
    // Plus is typed with Shift on many layouts.
    let mut i = input(Key::Plus, CS);
    assert!(super::take(&mut i, C, Key::Plus));
}

fn quit_frame(ctx: &egui::Context, modifiers: Modifiers, own: Option<&Keymap>) -> bool {
    let events = vec![Event::Key { key: Key::Q, physical_key: Some(Key::Q), pressed: true, repeat: false, modifiers }];
    let mut out = ctx.run_ui(egui::RawInput { events, ..Default::default() }, |ui| {
        if let Some(map) = own {
            map.take(ui.ctx(), |_| true);
        }
    });
    out.textures_delta.clear();
    out.viewport_output.values().any(|v| v.commands.contains(&egui::ViewportCommand::Close))
}

#[test]
fn only_ctrl_q_itself_quits() {
    let ctx = egui::Context::default();
    quit_exactly(&ctx);
    assert!(quit_frame(&ctx, C, None));
    assert!(!quit_frame(&ctx, CS, None), "Ctrl+Shift+Q is no quit");
    assert!(!quit_frame(&ctx, Modifiers { alt: true, ..C }, None));
    // An app with a quit of its own, on other keys, decides.
    let mut map = Keymap::new(&[Action::new("quit", "Quit", "File", "Ctrl+Q")]);
    map.set(&Action::new("quit", "Quit", "File", "Ctrl+Q"), vec![chord("Ctrl+Alt+X")]);
    assert!(!quit_frame(&ctx, C, Some(&map)));
}

#[test]
fn take_where_leaves_the_keys_it_turns_down_in_the_input() {
    let map = Keymap::new(&[Action::new("quit", "Quit", "File", "Ctrl+Q"), Action::new("new", "New", "File", "Ctrl+N")]);
    let only_new = |a: &Action, _: &Chord| a.id == "new";
    let mut events = vec![ev(Key::Q, None, C), ev(Key::N, None, C)];
    assert_eq!(map.take_from_where(&mut events, Modifiers::NONE, |_| true, only_new), vec!["new"]);
    assert_eq!(events, vec![ev(Key::Q, None, C)]);
    // Ctrl+Q stays for the control with the keyboard: the window doesn't quit behind the app's back.
    let ctx = egui::Context::default();
    quit_exactly(&ctx);
    let mut out = ctx.run_ui(egui::RawInput { events: vec![ev(Key::Q, Some(Key::Q), C)], ..Default::default() }, |ui| {
        assert!(map.take_where(ui.ctx(), |_| true, only_new).is_empty());
        assert!(ui.input(|i| i.key_pressed(Key::Q)), "the key is still in the input");
    });
    out.textures_delta.clear();
    assert!(!out.viewport_output.values().any(|v| v.commands.contains(&egui::ViewportCommand::Close)));
}

/// Ctrl+Shift and a key, as `layout` and egui report it: egui's key is what Shift typed when
/// it has a name for it, else the key's US place.
fn on(layout: &str, variant: &str, typed: Key, place: Key, keys: &str) -> Option<String> {
    let layout = super::layout::Layout::from_names(layout, variant).expect("the layout compiles (libxkbcommon and xkeyboard-config)");
    let a = Action::new("it", "It", "", "");
    let map = Keymap { actions: vec![a], defaults: vec![parse_list(keys).unwrap()], now: vec![parse_list(keys).unwrap()], touched: BTreeSet::new(), ctrl_needs_shift: false };
    let mut events = vec![Event::Key { key: typed, physical_key: Some(place), pressed: true, repeat: false, modifiers: CS }];
    let hit = !map.take_from_on(Some(&layout), &mut events, Modifiers::NONE, |_| true, |_, _| true).is_empty();
    let recorded = Chord::pressed_on(Some(&layout), typed, Some(place), CS).map(|c| c.to_string());
    hit.then_some(recorded.unwrap_or_default())
}

#[test]
fn ctrl_shift_reads_the_layouts_symbol_without_shift() {
    // US: Shift makes "}" of the ] key and egui names it; Ctrl+Shift+] is that key.
    assert_eq!(on("us", "", Key::CloseCurlyBracket, Key::CloseBracket, "Ctrl+Shift+]").as_deref(), Some("Ctrl+Shift+}"));
    assert_eq!(on("us", "", Key::Period, Key::Period, "Ctrl+Shift+.").as_deref(), Some("Ctrl+Shift+."));
    assert_eq!(on("us", "", Key::Questionmark, Key::Slash, "Ctrl+Shift+?").as_deref(), Some("Ctrl+Shift+?"));
    // German: the + key sits at US ], and Shift makes "*", which egui can't name.
    assert_eq!(on("de", "", Key::CloseBracket, Key::CloseBracket, "Ctrl+Shift++").as_deref(), Some("Ctrl+Shift++"));
    assert_eq!(on("de", "", Key::CloseBracket, Key::CloseBracket, "Ctrl+Shift+]"), None);
    // German: - at US /, Shift "_".
    assert_eq!(on("de", "", Key::Slash, Key::Slash, "Ctrl+Shift+-").as_deref(), Some("Ctrl+Shift+-"));
    // French: - at US 6, Shift "6".
    assert_eq!(on("fr", "", Key::Num6, Key::Num6, "Ctrl+Shift+-").as_deref(), Some("Ctrl+Shift+6"));
    // Russian: . at US /, Shift ",".
    assert_eq!(on("ru", "", Key::Comma, Key::Slash, "Ctrl+Shift+.").as_deref(), Some("Ctrl+Shift+,"));
    assert_eq!(on("ru", "", Key::Comma, Key::Slash, "Ctrl+Shift+,").as_deref(), Some("Ctrl+Shift+,"));
    // Russian letters aren't Latin: the US place, as before.
    assert_eq!(on("ru", "", Key::C, Key::C, "Ctrl+Shift+C").as_deref(), Some("Ctrl+Shift+C"));
    // With US beside it, the Latin letter that layout has there.
    assert_eq!(on("us,ru", "", Key::C, Key::C, "Ctrl+Shift+C").as_deref(), Some("Ctrl+Shift+C"));
    // Dvorak: - at US ', Shift "_"; , at US W, Shift "<".
    assert_eq!(on("us", "dvorak", Key::Quote, Key::Quote, "Ctrl+Shift+-").as_deref(), Some("Ctrl+Shift+-"));
    assert_eq!(on("us", "dvorak", Key::W, Key::W, "Ctrl+Shift+,").as_deref(), Some("Ctrl+Shift+,"));
    assert_eq!(on("us", "dvorak", Key::W, Key::W, "Ctrl+Shift+W"), None);
    // Two layouts, German in use: Shift's "*" has no name, so the key is German's +.
    assert_eq!(on("us,de", "", Key::CloseBracket, Key::CloseBracket, "Ctrl+Shift++").as_deref(), Some("Ctrl+Shift++"));
    // AZERTY's letters, as before.
    assert_eq!(on("fr", "", Key::A, Key::Q, "Ctrl+Shift+A").as_deref(), Some("Ctrl+Shift+A"));
}

#[test]
fn a_tip_names_its_keys_only_when_there_are_some() {
    let map = Keymap::new(&[CLOSE, UNDO]);
    assert_eq!(with_keys("Back", ""), "Back");
    let tip = map.tip("Close", &CLOSE);
    assert!(tip.starts_with("Close") && tip.contains("Ctrl+W"), "{tip}");
}
