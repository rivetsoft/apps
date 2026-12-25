//! The keys Softcore has for the shell's commands, shown in place of the commands themselves
//! and changed here: a row waits for new keys, says when Softcore already uses them for
//! something else, and writes the binding into Softcore's settings file, which Softcore reads
//! again by itself. Reset puts a command's keys back to the ones Softcore starts with.

use std::path::Path;
use std::sync::{LazyLock, Mutex};

use eframe::egui::{self, Event, Key, Pos2, Sense, Vec2};
use rivet_i18n::t;
use rivet_look::theme::r_sm;
use softcore_settings::{Action, Bind, Config, ModKey, Mods, SettingsFile, keys_id, parse_combo};

use super::{controls, hint};

/// Keys another binding has: the command they were pressed for, the keys, and what they do now.
struct Taken {
    cmd: String,
    combo: String,
    what: String,
}

/// Softcore's bindings as the cards show and change them.
struct Keys {
    file: SettingsFile,
    config: Config,
    /// The bindings that run a command, as (keys, command).
    binds: Vec<(String, String)>,
    /// The command waiting for new keys.
    listening: Option<String>,
    /// That command's row was drawn in the last frame.
    drawn: bool,
    /// Softcore was asked to pass every key to this window.
    passing: bool,
    /// Whether Softcore's own key (Super) goes with the keys pressed.
    with_mod: bool,
    /// Super is held, as far as the window was told.
    super_down: bool,
    taken: Option<Taken>,
    /// Why the last change to a command's keys didn't happen.
    said: Option<(String, String)>,
}

/// Checks never read or write Softcore's file: the change shows, and that is all.
fn checking() -> bool {
    crate::config::NO_SAVE.load(std::sync::atomic::Ordering::Relaxed)
}

static KEYS: LazyLock<Mutex<Keys>> = LazyLock::new(|| {
    let on = super::softcore_page::available();
    let (file, config) = if !on || checking() {
        (SettingsFile::from_text(Path::new(""), ""), Config::default())
    } else {
        let path = softcore_settings::config_file();
        (SettingsFile::load(&path).unwrap_or_else(|_| SettingsFile::from_text(&path, "")), Config::load())
    };
    let binds = if on { commands(&config) } else { Vec::new() };
    let mut k = Keys { file, config, binds, listening: None, drawn: false, passing: false, with_mod: true, super_down: false, taken: None, said: None };
    if on && checking() {
        // Checks: RIVET_SHELL_KEYS_LISTEN=COMMAND has that row wait for keys, and
        // RIVET_SHELL_KEYS_TAKEN="COMMAND=Mod+Q" shows those keys as pressed for it.
        k.listening = std::env::var("RIVET_SHELL_KEYS_LISTEN").ok();
        if let Ok(t) = std::env::var("RIVET_SHELL_KEYS_TAKEN")
            && let Some((cmd, combo)) = t.split_once('=')
            && let Some(what) = conflict(&k.config, cmd, combo)
        {
            k.taken = Some(Taken { cmd: cmd.to_string(), combo: combo.to_string(), what });
        }
    }
    Mutex::new(k)
});

/// Whether the cards change Softcore's keys: only under Softcore.
pub(super) fn editable() -> bool {
    super::softcore_page::available()
}

/// At the start of a frame: while a row waits for keys, Softcore passes this window the keys
/// it has bindings for too, so pressing one asks about it instead of doing what it does. A
/// row left behind, or a window left, stops waiting.
pub(super) fn settle(ctx: &egui::Context) {
    if !editable() || checking() {
        return;
    }
    let Ok(mut k) = KEYS.lock() else { return };
    if !std::mem::take(&mut k.drawn) || !ctx.input(|i| i.focused) {
        k.listening = None;
    }
    let want = k.listening.is_some();
    if want != k.passing {
        k.passing = want;
        let action = if want { "keyboard-shortcuts-inhibit-on" } else { "keyboard-shortcuts-inhibit-off" };
        crate::sys::spawn("softcore", &["msg", "action", action]);
    }
}

/// The bindings of `c` that run a command, as (keys, command).
fn commands(c: &Config) -> Vec<(String, String)> {
    let held = held(c);
    c.binds
        .iter()
        .filter_map(|b| match &b.action {
            Action::Spawn(cmd) => Some((shown(&b.shown, held), cmd.trim().to_string())),
            _ => None,
        })
        .collect()
}

/// The key Softcore's Mod is.
fn held(c: &Config) -> &'static str {
    if c.mod_key == ModKey::Alt { "Alt" } else { "Super" }
}

/// Keys as a person reads them: Softcore's Mod by the key it is, and the rest as written.
fn shown(keys: &str, held: &str) -> String {
    keys.split('+').map(|k| if k.trim().eq_ignore_ascii_case("mod") { held } else { k.trim() }).collect::<Vec<_>>().join("+")
}

/// Whether a binding runs `cmd` from keys a person presses (not a keyboard's own volume,
/// brightness and media keys).
fn runs(b: &Bind, cmd: &str) -> bool {
    matches!(&b.action, Action::Spawn(c) if c.trim() == cmd) && !b.key.starts_with("xf86")
}

/// Whether a keyboard's own volume, brightness or media key runs `cmd`.
fn has_own_key(binds: &[(String, String)], cmd: &str) -> bool {
    binds.iter().any(|(keys, c)| c == cmd && keys.contains("XF86"))
}

/// Whether only a keyboard's own keys run `cmd`.
#[cfg(test)]
fn media_only(c: &Config, cmd: &str) -> bool {
    let mut all = c.binds.iter().filter(|b| matches!(&b.action, Action::Spawn(s) if s.trim() == cmd));
    all.clone().next().is_some() && all.all(|b| b.key.starts_with("xf86"))
}

fn id(b: &Bind) -> String {
    keys_id(&b.keys())
}

/// A binding's line in the file, its keys as they were written where they are one press.
fn line(b: &Bind) -> String {
    if b.then.is_empty() { format!("bind.{}", b.shown) } else { format!("bind.{}", id(b)) }
}

/// What the bindings Softcore starts with have on these keys.
fn default_at<'a>(defaults: &'a Config, id_: &str) -> Option<&'a Bind> {
    defaults.binds.iter().find(|b| id(b) == id_)
}

/// What `combo` already does in `c`, when that isn't running `cmd`: its own binding, or the
/// first keys of a longer one.
fn conflict(c: &Config, cmd: &str, combo: &str) -> Option<String> {
    let (mods, key) = parse_combo(combo).ok()?;
    let b = c.binds.iter().find(|b| b.mods == mods && b.key == key && !matches!(&b.action, Action::Spawn(s) if s.trim() == cmd))?;
    Some(b.title.clone().filter(|t| !t.is_empty()).unwrap_or_else(|| b.action.label()))
}

/// Give `cmd` the keys `combo` in place of the ones it has. A key Softcore starts with is
/// taken away with an empty line, one of the person's own with its line, and the new keys get a
/// line unless they are the ones Softcore starts with for it.
fn rebind(file: &mut SettingsFile, c: &Config, cmd: &str, combo: &str) -> Result<(), String> {
    let (mods, key) = parse_combo(combo)?;
    let new = keys_id(&[(mods, key)]);
    let defaults = Config::default();
    // What stood before the action (works while locked, its title) stays with it.
    let like = c.binds.iter().chain(&defaults.binds).find(|b| runs(b, cmd));
    let mut value = String::new();
    if like.is_some_and(|b| b.locked) {
        value.push_str("allow-when-locked ");
    }
    if let Some(t) = like.and_then(|b| b.title.as_ref()) {
        value.push_str(&format!("title=\"{t}\" "));
    }
    value.push_str(&format!("spawn {cmd}"));
    for b in c.binds.iter().filter(|b| runs(b, cmd)) {
        let old = id(b);
        if old == new {
            continue;
        }
        match default_at(&defaults, &old) {
            Some(d) if runs(d, cmd) => file.set(&line(d), ""),
            _ => {
                file.unset(&line(b));
            }
        }
    }
    match default_at(&defaults, &new) {
        Some(d) if runs(d, cmd) && like.is_none_or(|b| b.locked == d.locked && b.title == d.title) => {
            file.unset(&format!("bind.{new}"));
        }
        _ => file.set(&format!("bind.{combo}"), &value),
    }
    Ok(())
}

/// Put `cmd`'s keys back to the ones Softcore starts with: the person's own lines for it go,
/// and so do the empty lines that took Softcore's away. Keys since given to something else stay
/// with it.
fn reset(file: &mut SettingsFile, c: &Config, cmd: &str) {
    let defaults = Config::default();
    for b in c.binds.iter().filter(|b| runs(b, cmd)) {
        file.unset(&format!("bind.{}", id(b)));
    }
    for d in defaults.binds.iter().filter(|b| runs(b, cmd)) {
        let key = format!("bind.{}", id(d));
        if file.get(&key) == Some("") {
            file.unset(&key);
        }
    }
}

/// Whether `cmd`'s keys differ from the ones Softcore starts with.
fn changed(c: &Config, cmd: &str) -> bool {
    let ids = |c: &Config| {
        let mut v: Vec<String> = c.binds.iter().filter(|b| runs(b, cmd)).map(id).collect();
        v.sort();
        v
    };
    ids(c) != ids(&Config::default())
}

/// A key as Softcore's file names it.
fn key_name(key: Key) -> Option<String> {
    Some(match key {
        Key::Enter => "Return".into(),
        Key::Space => "Space".into(),
        Key::Tab => "Tab".into(),
        Key::Escape => "Escape".into(),
        Key::Backspace => "BackSpace".into(),
        Key::Insert => "Insert".into(),
        Key::Delete => "Delete".into(),
        Key::Home => "Home".into(),
        Key::End => "End".into(),
        Key::PageUp => "Page_Up".into(),
        Key::PageDown => "Page_Down".into(),
        Key::ArrowLeft => "Left".into(),
        Key::ArrowRight => "Right".into(),
        Key::ArrowUp => "Up".into(),
        Key::ArrowDown => "Down".into(),
        Key::Minus => "Minus".into(),
        Key::Equals => "Equal".into(),
        Key::Comma => "Comma".into(),
        Key::Period => "Period".into(),
        Key::Slash => "Slash".into(),
        Key::Backslash => "Backslash".into(),
        Key::Semicolon => "Semicolon".into(),
        Key::Quote => "Apostrophe".into(),
        Key::OpenBracket => "BracketLeft".into(),
        Key::CloseBracket => "BracketRight".into(),
        Key::Backtick => "Grave".into(),
        k => {
            let n = k.name();
            let letter_or_digit = n.len() == 1 && n.chars().all(|c| c.is_ascii_alphanumeric());
            let function = n.len() > 1 && n.starts_with('F') && n[1..].chars().all(|c| c.is_ascii_digit());
            if !letter_or_digit && !function {
                return None;
            }
            n.to_string()
        }
    })
}

/// What was pressed while a row waited for keys.
#[derive(Debug, PartialEq)]
enum Press {
    Cancel,
    /// Keys as Softcore's file writes them ("Mod+Shift+D").
    Keys(String),
    /// A key with nothing held, which would stop it typing.
    Bare,
}

/// One press as a binding. Softcore's own key goes first when `with_mod`; a key with nothing
/// held is no binding, and Escape with nothing held cancels.
fn press(key: Key, physical: Option<Key>, m: egui::Modifiers, with_mod: bool) -> Option<Press> {
    if key == Key::Escape && !with_mod && !m.ctrl && !m.alt && !m.shift {
        return Some(Press::Cancel);
    }
    let name = key_name(key).or_else(|| physical.and_then(key_name))?;
    if !with_mod && !m.ctrl && !m.alt {
        return Some(Press::Bare);
    }
    let mods = Mods { modkey: with_mod, ctrl: m.ctrl, shift: m.shift, alt: m.alt, logo: false };
    Some(Press::Keys(mods.combo(&name)))
}

/// The first keys pressed this frame, taken out of the input with everything typed. Super's own
/// presses are followed, for the windows that are told of them.
fn capture(ui: &mut egui::Ui, k: &mut Keys) -> Option<Press> {
    let with_mod = k.with_mod;
    let mut super_down = k.super_down;
    let found = ui.input_mut(|i| {
        let mut found = None;
        i.events.retain(|e| match e {
            Event::Key { key: Key::SuperLeft | Key::SuperRight, pressed, .. } => {
                super_down = *pressed;
                false
            }
            Event::Key { key, physical_key, pressed: true, modifiers, .. } if found.is_none() => {
                // Escape alone always cancels; with Super held it is a key like any other.
                found = press(*key, *physical_key, *modifiers, (with_mod && *key != Key::Escape) || super_down);
                found.is_none()
            }
            Event::Key { .. } | Event::Text(_) | Event::Copy | Event::Cut | Event::Paste(_) => false,
            _ => true,
        });
        found
    });
    k.super_down = super_down;
    found
}

impl Keys {
    /// Write the file and read Softcore's settings again.
    fn save(&mut self) -> Result<(), String> {
        if checking() {
            self.config = Config::from_text(&self.file.text());
        } else {
            self.file.save().map_err(|e| e.to_string())?;
            self.config = Config::load();
        }
        self.binds = commands(&self.config);
        Ok(())
    }

    /// The file as it is on disk now, so a change made elsewhere since isn't written over.
    fn fresh(&mut self) {
        if !checking()
            && let Ok(f) = SettingsFile::load(&softcore_settings::config_file())
        {
            self.file = f;
            self.config = Config::load();
        }
    }

    fn give(&mut self, cmd: &str, combo: &str) {
        self.fresh();
        let done = rebind(&mut self.file, &self.config, cmd, combo).and_then(|()| self.save());
        self.said = done.err().map(|e| (cmd.to_string(), e));
    }

    fn put_back(&mut self, cmd: &str) {
        self.fresh();
        reset(&mut self.file, &self.config, cmd);
        self.said = self.save().err().map(|e| (cmd.to_string(), e));
    }
}

/// The keys that run `cmd`, leaving out a keyboard's own volume, brightness and media keys.
pub(super) fn keys_for(cmd: &str) -> Vec<String> {
    let Ok(k) = KEYS.lock() else { return Vec::new() };
    k.binds.iter().filter(|(keys, c)| c == cmd && !keys.contains("XF86")).map(|(keys, _)| keys.clone()).collect()
}

/// Whether a Keys card has something for these commands: under Softcore their keys, set or
/// not, since they are changed there.
pub(super) fn any(cmds: &[&str]) -> bool {
    editable() || cmds.iter().any(|c| !keys_for(c).is_empty())
}

/// The line over a card's rows: that Softcore has the keys, else `bind`.
pub(super) fn lead(ui: &mut egui::Ui, cmds: &[&str], bind: &str) {
    hint(ui, if any(cmds) { t!("set-shortcuts-softcore-has-these-keys") } else { bind });
}

fn what_label(ui: &mut egui::Ui, what: &str) {
    let v = ui.visuals().clone();
    let g = crate::ui::wrapped(ui.painter(), what, egui::TextStyle::Body.resolve(ui.style()), v.text_color(), 180.0, 2);
    let (r, _) = ui.allocate_exact_size(Vec2::new(184.0, g.size().y.max(28.0)), Sense::hover());
    ui.painter().galley(Pos2::new(r.left(), r.center().y - g.size().y / 2.0), g, v.text_color());
}

fn chip(ui: &mut egui::Ui, keys: &str) {
    let v = ui.visuals().clone();
    egui::Frame::NONE.fill(v.widgets.inactive.weak_bg_fill).corner_radius(r_sm()).inner_margin(egui::Margin::symmetric(8, 4)).show(ui, |ui| {
        ui.add(egui::Label::new(egui::RichText::new(keys).size(12.5 * rivet_look::fonts::scale())).selectable(false));
    });
}

/// A row of a Keys card: what it does and Softcore's keys for it, with Change and Reset. Away
/// from Softcore, the command to bind (which Simple leaves out).
pub(super) fn row(ui: &mut egui::Ui, simple: bool, what: &str, cmd: &str) {
    if !editable() {
        if !simple {
            controls::command(ui, what, cmd);
        }
        return;
    }
    let Ok(mut k) = KEYS.lock() else { return };
    let k = &mut *k;
    let held = held(&k.config);
    let danger = rivet_look::theme::status(ui.ctx()).danger;
    let small = 12.0 * rivet_look::fonts::scale();
    if k.listening.as_deref() == Some(cmd) {
        k.drawn = true;
        let mut stop = false;
        // Before the row's own controls, so a key meant for the binding doesn't press one.
        let pressed = capture(ui, k);
        // Wrapped, so a narrow window puts what doesn't fit on a second line.
        ui.horizontal_wrapped(|ui| {
            what_label(ui, what);
            ui.label(egui::RichText::new(t!("set-shortcuts-press-the-new-keys")).strong());
            ui.checkbox(&mut k.with_mod, t!("set-shortcuts-with-key", key = held));
            stop = controls::button(ui, controls::Icon::Off, t!("set-connect-cancel")).clicked();
        });
        match pressed {
            Some(Press::Cancel) => stop = true,
            Some(Press::Bare) => k.said = Some((cmd.to_string(), t!("set-shortcuts-hold-a-key-with-it", key = held).to_string())),
            Some(Press::Keys(combo)) => {
                stop = true;
                k.said = None;
                match conflict(&k.config, cmd, &combo) {
                    Some(what) => k.taken = Some(Taken { cmd: cmd.to_string(), combo, what }),
                    None => k.give(cmd, &combo),
                }
            }
            None => {}
        }
        if stop {
            k.listening = None;
        }
        ui.ctx().request_repaint();
    } else {
        let (mut change, mut back) = (false, false);
        ui.horizontal_wrapped(|ui| {
            what_label(ui, what);
            let keys: Vec<&String> = k.binds.iter().filter(|(keys, c)| c == cmd && !keys.contains("XF86")).map(|(keys, _)| keys).collect();
            // Its volume, brightness or media key stays with it; keys given here go beside it.
            let own = has_own_key(&k.binds, cmd);
            if own {
                chip(ui, t!("set-shortcuts-keyboard-key"));
            }
            if keys.is_empty() && !own {
                ui.label(egui::RichText::new(t!("set-shortcuts-no-keys")).color(ui.visuals().weak_text_color()));
            }
            for keys in keys {
                chip(ui, keys);
            }
            change = controls::button(ui, controls::Icon::Forward, t!("set-shortcuts-change")).clicked();
            if changed(&k.config, cmd) {
                back = controls::reset(ui).clicked();
            }
        });
        if change {
            k.listening = Some(cmd.to_string());
            k.drawn = true;
            k.taken = None;
            k.said = None;
        }
        if back {
            k.taken = None;
            k.put_back(cmd);
        }
    }
    if k.taken.as_ref().is_some_and(|t| t.cmd == cmd) {
        let (mut yes, mut no) = (false, false);
        if let Some(t) = &k.taken {
            ui.add(egui::Label::new(egui::RichText::new(t!("set-shortcuts-keys-already-do", keys = shown(&t.combo, held), what = t.what.as_str())).size(small)).wrap());
        }
        ui.horizontal(|ui| {
            yes = controls::button(ui, controls::Icon::Check, t!("set-shortcuts-use-them-here")).clicked();
            no = controls::button(ui, controls::Icon::Off, t!("set-connect-cancel")).clicked();
        });
        if (yes || no)
            && let Some(t) = k.taken.take()
            && yes
        {
            k.give(cmd, &t.combo);
        }
    }
    if let Some((_, why)) = k.said.as_ref().filter(|(c, _)| c == cmd) {
        ui.add(egui::Label::new(egui::RichText::new(why).size(small).color(danger)).wrap());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mod_reads_as_the_key_it_is() {
        assert_eq!(shown("Mod+Space", "Super"), "Super+Space");
        assert_eq!(shown("Mod+Shift+Escape", "Alt"), "Alt+Shift+Escape");
        assert_eq!(shown("XF86AudioMute", "Super"), "XF86AudioMute");
    }

    #[test]
    fn a_settings_file_changes_the_keys_shown() {
        let keys = |c: &Config, cmd: &str| commands(c).into_iter().filter(|(_, c)| c == cmd).map(|(k, _)| k).collect::<Vec<_>>();
        let launcher = "rivet-shell msg launcher";
        assert_eq!(keys(&Config::default(), launcher), ["Super+Space"]);
        // A binding of the person's own is shown beside Softcore's.
        let added = Config::from_text("bind.Mod+D=spawn rivet-shell msg launcher\n");
        assert_eq!(keys(&added, launcher), ["Super+Space", "Super+D"]);
        // One taken away is gone, and with none left the row falls back to its command.
        let removed = Config::from_text("bind.Mod+Space=\n");
        assert!(keys(&removed, launcher).is_empty());
        // Without Softcore's own bindings, only the file's.
        let own = Config::from_text("default_binds=false\nbind.Mod+R=spawn rivet-shell msg launcher\n");
        assert_eq!(keys(&own, launcher), ["Super+R"]);
        // Softcore's Mod set to Alt reads as Alt.
        let alt = Config::from_text("mod=alt\n");
        assert_eq!(keys(&alt, launcher), ["Alt+Space"]);
    }

    #[test]
    fn softcore_starts_with_keys_for_the_launcher_and_the_lock() {
        let c = Config::default();
        let has = |cmd: &str| c.binds.iter().any(|b| matches!(&b.action, Action::Spawn(s) if s.trim() == cmd));
        assert!(has("rivet-shell msg launcher") && has("rivet-shell msg lock"));
    }
    fn file(text: &str) -> (SettingsFile, Config) {
        (SettingsFile::from_text(Path::new("settings"), text), Config::from_text(text))
    }

    fn keys(text: &str, cmd: &str) -> Vec<String> {
        commands(&Config::from_text(text)).into_iter().filter(|(_, c)| c == cmd).map(|(k, _)| k).collect()
    }

    const LAUNCHER: &str = "rivet-shell msg launcher";
    const LOCK: &str = "rivet-shell msg lock";

    #[test]
    fn new_keys_replace_softcores_and_comments_stay() {
        let (mut f, c) = file("# mine\ngaps=12\n\n# keys\nbind.Mod+T=spawn rivet-terminal\n");
        rebind(&mut f, &c, LAUNCHER, "Mod+D").unwrap();
        assert_eq!(f.text(), "# mine\ngaps=12\n\n# keys\nbind.Mod+T=spawn rivet-terminal\nbind.Mod+Space=\nbind.Mod+D=spawn rivet-shell msg launcher\n");
        assert_eq!(keys(&f.text(), LAUNCHER), ["Super+D"]);
        // Softcore's other keys are as they were.
        assert_eq!(keys(&f.text(), LOCK), ["Super+Escape"]);
    }

    #[test]
    fn changing_again_takes_the_last_keys_line_out() {
        let (mut f, c) = file("");
        rebind(&mut f, &c, LAUNCHER, "Mod+D").unwrap();
        let c = Config::from_text(&f.text());
        rebind(&mut f, &c, LAUNCHER, "Ctrl+Alt+Space").unwrap();
        assert_eq!(f.text(), "bind.Mod+Space=\nbind.Ctrl+Alt+Space=spawn rivet-shell msg launcher\n");
        assert_eq!(keys(&f.text(), LAUNCHER), ["Ctrl+Alt+Space"]);
    }

    #[test]
    fn softcores_own_keys_again_leave_no_line() {
        let (mut f, c) = file("# mine\n");
        rebind(&mut f, &c, LAUNCHER, "Mod+D").unwrap();
        let c = Config::from_text(&f.text());
        rebind(&mut f, &c, LAUNCHER, "Mod+Space").unwrap();
        assert_eq!(f.text(), "# mine\n");
        assert!(!changed(&Config::from_text(&f.text()), LAUNCHER));
    }

    #[test]
    fn the_lock_still_works_while_locked() {
        let (mut f, c) = file("");
        rebind(&mut f, &c, LOCK, "Mod+Shift+L").unwrap();
        let c = Config::from_text(&f.text());
        let b = c.binds.iter().find(|b| runs(b, LOCK)).unwrap();
        assert!(b.locked);
        assert_eq!(id(b), "Mod+Shift+l");
    }

    #[test]
    fn keys_in_use_are_named() {
        let c = Config::default();
        assert_eq!(conflict(&c, LAUNCHER, "Mod+Q").as_deref(), Some("Close the window"));
        // Its own keys are no conflict, nor are free ones.
        assert_eq!(conflict(&c, LAUNCHER, "Mod+Space"), None);
        assert_eq!(conflict(&c, LAUNCHER, "Mod+Ctrl+Alt+F11"), None);
        // The first keys of a longer binding are in use too.
        let chord = Config::from_text("bind.Mod+G,T=spawn rivet-terminal\n");
        assert!(conflict(&chord, LAUNCHER, "Mod+G").is_some());
    }

    #[test]
    fn taking_keys_from_another_binding_replaces_it() {
        let (mut f, c) = file("");
        rebind(&mut f, &c, LAUNCHER, "Mod+Q").unwrap();
        let c = Config::from_text(&f.text());
        assert_eq!(keys(&f.text(), LAUNCHER), ["Super+Q"]);
        assert!(!c.binds.iter().any(|b| b.action == Action::CloseWindow && b.key == "q"));
        // Changing again gives Softcore's binding its keys back.
        rebind(&mut f, &c, LAUNCHER, "Mod+D").unwrap();
        let c = Config::from_text(&f.text());
        assert!(c.binds.iter().any(|b| b.action == Action::CloseWindow && b.key == "q"));
    }

    #[test]
    fn reset_puts_softcores_keys_back() {
        let (mut f, c) = file("# mine\nbind.Mod+T=spawn rivet-terminal\n");
        rebind(&mut f, &c, LAUNCHER, "Mod+D").unwrap();
        let c = Config::from_text(&f.text());
        assert!(changed(&c, LAUNCHER));
        reset(&mut f, &c, LAUNCHER);
        assert_eq!(f.text(), "# mine\nbind.Mod+T=spawn rivet-terminal\n");
        assert_eq!(keys(&f.text(), LAUNCHER), ["Super+Space"]);
        // A key the person took away by hand comes back too.
        let (mut f, c) = file("bind.Mod+Space=\n");
        assert!(changed(&c, LAUNCHER));
        reset(&mut f, &c, LAUNCHER);
        assert_eq!(f.text(), "");
    }

    #[test]
    fn the_keyboards_own_keys_are_left_alone() {
        let c = Config::default();
        assert!(media_only(&c, "rivet-shell msg volume up"));
        assert!(!media_only(&c, LAUNCHER));
        // A command with no keys at all can be given some.
        assert!(!media_only(&c, "rivet-shell msg quick"));
    }

    #[test]
    fn a_command_with_a_keyboard_key_can_have_keys_too() {
        let (mut f, c) = file("");
        let up = "rivet-shell msg volume up";
        assert!(has_own_key(&commands(&c), up));
        rebind(&mut f, &c, up, "Mod+F11").unwrap();
        let c = Config::from_text(&f.text());
        assert_eq!(keys(&f.text(), up), ["XF86AudioRaiseVolume", "Super+F11"]);
        reset(&mut f, &c, up);
        assert_eq!(f.text(), "");
    }

    #[test]
    fn presses_become_bindings() {
        let none = egui::Modifiers::NONE;
        let shift = egui::Modifiers::SHIFT;
        let ctrl_alt = egui::Modifiers { ctrl: true, alt: true, ..none };
        assert_eq!(press(Key::D, None, none, true), Some(Press::Keys("Mod+D".into())));
        assert_eq!(press(Key::Enter, None, shift, true), Some(Press::Keys("Mod+Shift+Return".into())));
        assert_eq!(press(Key::L, None, ctrl_alt, false), Some(Press::Keys("Ctrl+Alt+L".into())));
        assert_eq!(press(Key::F5, None, ctrl_alt, false), Some(Press::Keys("Ctrl+Alt+F5".into())));
        // A key alone, or with Shift, would stop it typing.
        assert_eq!(press(Key::D, None, none, false), Some(Press::Bare));
        assert_eq!(press(Key::D, None, shift, false), Some(Press::Bare));
        assert_eq!(press(Key::Escape, None, none, false), Some(Press::Cancel));
        assert_eq!(press(Key::Escape, None, none, true), Some(Press::Keys("Mod+Escape".into())));
        // Every key written is one Softcore reads.
        for key in Key::ALL {
            if let Some(Press::Keys(combo)) = press(*key, None, none, true) {
                assert!(softcore_settings::parse_bind(&combo, "spawn true").is_ok(), "{combo}");
            }
        }
    }
}
