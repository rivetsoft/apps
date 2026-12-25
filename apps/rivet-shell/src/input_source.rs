//! What the keyboard types: the input method's sources (fcitx5 over D-Bus, IBus through its
//! own program), or the keyboard's layouts where there is no input method and Softcore runs
//! the session. The panel's Input Source item shows the one in use and switches between them,
//! and Settings' Input Methods card says which input method there is.

use std::process::Command;

use zbus::blocking::Connection;

use crate::sys::Compositor;

const FCITX: &str = "org.fcitx.Fcitx5";
const FCITX_PATH: &str = "/controller";
const FCITX_IFACE: &str = "org.fcitx.Fcitx.Controller1";

/// Who switches between the sources.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Engine {
    Fcitx5,
    Ibus,
    /// The compositor's keyboard layouts (Softcore).
    Layouts,
}

/// One thing to type with: an input method or a layout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    /// What the engine calls it ("pinyin", "xkb:us::eng", a layout's number).
    pub id: String,
    /// Its name in full ("Pinyin", "English (US)").
    pub name: String,
    /// A few characters for the panel ("拼", "あ", "us").
    pub label: String,
}

/// The sources to switch between and the one in use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sources {
    pub engine: Engine,
    pub list: Vec<Source>,
    pub current: usize,
}

impl Sources {
    pub fn now(&self) -> Option<&Source> {
        self.list.get(self.current)
    }

    /// The source `by` places on from the one in use, round and round.
    pub fn step(&self, by: i32) -> Option<&Source> {
        let n = self.list.len() as i32;
        (n > 0).then(|| &self.list[(self.current as i32 + by).rem_euclid(n) as usize])
    }
}

/// A short label for a source with none of its own, from its id or its language.
pub fn label(id: &str, language: &str) -> String {
    let lower = id.to_lowercase();
    // IBus's layouts are "xkb:us::eng", fcitx5's "keyboard-us" or "keyboard-de-nodeadkeys".
    if let Some(rest) = lower.strip_prefix("xkb:").or_else(|| lower.strip_prefix("keyboard-")) {
        return rest.split([':', '-']).next().unwrap_or(rest).chars().take(3).collect();
    }
    let has = |words: &[&str]| words.iter().any(|w| lower.contains(w));
    if has(&["pinyin", "shuangpin", "wubi", "rime", "chewing", "cangjie", "zhuyin", "table"]) || language.starts_with("zh") {
        "中".into()
    } else if has(&["mozc", "anthy", "kkc", "skk"]) || language.starts_with("ja") {
        "あ".into()
    } else if has(&["hangul"]) || language.starts_with("ko") {
        "한".into()
    } else if !language.is_empty() {
        language.chars().take(2).collect()
    } else {
        id.chars().take(2).collect()
    }
}

/// fcitx5's sources: the current group's input methods in order (`group`), named and labelled
/// from everything it has (`all`: id, name, native name, icon, label, language, configurable).
pub fn fcitx_sources(group: &[(String, String)], all: &[(String, String, String, String, String, String, bool)], current: &str) -> Sources {
    let list: Vec<Source> = group
        .iter()
        .map(|(id, _)| match all.iter().find(|a| &a.0 == id) {
            // Layouts' labels are their codes ("us") already; an input method's own label
            // ("拼", "あ") is kept when it has one.
            Some(a) => Source { id: id.clone(), name: if a.2.is_empty() { a.1.clone() } else { a.2.clone() }, label: if a.4.is_empty() || id.starts_with("keyboard-") { label(id, &a.5) } else { a.4.clone() } },
            None => Source { id: id.clone(), name: id.clone(), label: label(id, "") },
        })
        .collect();
    let current = list.iter().position(|s| s.id == current).unwrap_or(0);
    Sources { engine: Engine::Fcitx5, list, current }
}

/// IBus's sources, from `gsettings get org.freedesktop.ibus.general preload-engines`
/// (`['xkb:us::eng', 'libpinyin']`) and `ibus engine`.
pub fn ibus_sources(preload: &str, current: &str) -> Sources {
    let list: Vec<Source> = preload.trim().trim_start_matches("@as").trim().trim_matches(['[', ']']).split(',').map(|e| e.trim().trim_matches(['\'', '"'])).filter(|e| !e.is_empty()).map(|e| Source { id: e.into(), name: e.into(), label: label(e, "") }).collect();
    let current = list.iter().position(|s| s.id == current.trim()).unwrap_or(0);
    Sources { engine: Engine::Ibus, list, current }
}

/// The keyboard's layouts, from `softcore msg -j keyboard-layouts` and the settings'
/// `xkb_layout` ("us,de") for their labels.
pub fn layout_sources(json: &str, codes: &str) -> Option<Sources> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    let codes: Vec<&str> = codes.split(',').map(str::trim).collect();
    let list: Vec<Source> = v["names"]
        .as_array()?
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let name = n.as_str().unwrap_or_default().to_string();
            let label = codes.get(i).filter(|c| !c.is_empty()).map(|c| c.chars().take(3).collect()).unwrap_or_else(|| name.chars().take(2).collect::<String>().to_lowercase());
            Source { id: i.to_string(), name, label }
        })
        .collect();
    let current = (v["current"].as_u64()? as usize).min(list.len().saturating_sub(1));
    Some(Sources { engine: Engine::Layouts, list, current })
}

fn said(cmd: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(cmd).args(args).stdin(std::process::Stdio::null()).stderr(std::process::Stdio::null()).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// Reads the sources, keeping its connection to the session's bus between readings.
#[derive(Default)]
pub struct Reader {
    bus: Option<Connection>,
    /// IBus was there last time: its program is only run again while it is.
    ibus: Option<bool>,
    looked: u32,
}

impl Reader {
    fn fcitx(&mut self) -> Option<Sources> {
        if self.bus.is_none() {
            self.bus = Connection::session().ok();
        }
        let bus = self.bus.as_ref()?;
        // Asking fcitx5 itself would start it (the bus runs it for whoever calls its name): only
        // one that is already there is asked.
        let there: bool = bus.call_method(Some("org.freedesktop.DBus"), "/org/freedesktop/DBus", Some("org.freedesktop.DBus"), "NameHasOwner", &(FCITX,)).ok()?.body().deserialize().ok()?;
        if !there {
            return None;
        }
        let call = |method: &str| bus.call_method(Some(FCITX), FCITX_PATH, Some(FCITX_IFACE), method, &()).ok();
        let current: String = call("CurrentInputMethod")?.body().deserialize().ok()?;
        let group: String = call("CurrentInputMethodGroup")?.body().deserialize().ok()?;
        let (_, items): (String, Vec<(String, String)>) = bus.call_method(Some(FCITX), FCITX_PATH, Some(FCITX_IFACE), "InputMethodGroupInfo", &(group.as_str(),)).ok()?.body().deserialize().ok()?;
        let all: Vec<(String, String, String, String, String, String, bool)> = call("AvailableInputMethods")?.body().deserialize().ok()?;
        Some(fcitx_sources(&items, &all, &current))
    }

    fn ibus(&mut self) -> Option<Sources> {
        // Its program takes a moment to say there is no IBus: asked every few readings then.
        self.looked = self.looked.wrapping_add(1);
        if self.ibus == Some(false) && self.looked % 15 != 0 {
            return None;
        }
        let current = said("ibus", &["engine"]);
        self.ibus = Some(current.is_some());
        Some(ibus_sources(&said("gsettings", &["get", "org.freedesktop.ibus.general", "preload-engines"])?, &current?))
    }

    /// The sources there are now: fcitx5's, else IBus's, else Softcore's layouts.
    pub fn read(&mut self, compositor: Compositor) -> Option<Sources> {
        if let Some(s) = self.fcitx() {
            return Some(s);
        }
        if let Some(s) = self.ibus() {
            return Some(s);
        }
        if compositor != Compositor::Softcore {
            return None;
        }
        let codes = said("softcore", &["settings", "get", "xkb_layout"]).unwrap_or_default();
        layout_sources(&said("softcore", &["msg", "-j", "keyboard-layouts"])?, &codes)
    }
}

/// Switch to a source. Runs a program or waits on the bus: call it from a thread.
pub fn switch(engine: Engine, id: &str) -> Result<(), String> {
    match engine {
        Engine::Fcitx5 => {
            let bus = Connection::session().map_err(|e| e.to_string())?;
            bus.call_method(Some(FCITX), FCITX_PATH, Some(FCITX_IFACE), "SetCurrentIM", &(id,)).map(|_| ()).map_err(|e| e.to_string())
        }
        Engine::Ibus => said("ibus", &["engine", id]).map(|_| ()).ok_or_else(|| "ibus didn't switch".to_string()),
        Engine::Layouts => said("softcore", &["msg", "keyboard-layout", id]).map(|_| ()).ok_or_else(|| "softcore didn't switch".to_string()),
    }
}

/// Which input method is installed and running, for Settings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Found {
    pub fcitx5: bool,
    pub ibus: bool,
    pub fcitx5_running: bool,
    pub ibus_running: bool,
}

fn on_path(program: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(program).is_file()))
}

fn running(program: &str) -> bool {
    let Ok(dir) = std::fs::read_dir("/proc") else { return false };
    dir.flatten().any(|e| e.file_name().to_str().is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit())) && std::fs::read_to_string(e.path().join("comm")).is_ok_and(|c| c.trim() == program))
}

pub fn found() -> Found {
    Found { fcitx5: on_path("fcitx5"), ibus: on_path("ibus-daemon"), fcitx5_running: running("fcitx5"), ibus_running: running("ibus-daemon") }
}

/// Whether an input method's own program has, or is about to take, the seat's place for one
/// (input-method-v2 has a single place): it runs, or Softcore's settings start it. The
/// on-screen keyboard then leaves that place alone.
pub fn has_seat() -> bool {
    let f = found();
    if f.fcitx5_running || f.ibus_running || asked_for(|k| std::env::var(k).ok()) {
        return true;
    }
    softcore_settings::SettingsFile::load(&softcore_settings::config_file()).is_ok_and(|file| starts(&file, Engine::Fcitx5) || starts(&file, Engine::Ibus))
}

/// Whether the session's environment names an input method, the way one is set up for
/// every program: it is on its way even when it hasn't started yet.
fn asked_for(var: impl Fn(&str) -> Option<String>) -> bool {
    ["XMODIFIERS", "GTK_IM_MODULE", "QT_IM_MODULE"].iter().filter_map(|k| var(k)).any(|v| v.contains("fcitx") || v.contains("ibus"))
}

/// fcitx5 started while the on-screen keyboard had the seat's place for an input method and
/// was turned away: now that the place is free, it is told to start over and take it.
pub fn retake() {
    if let Ok(bus) = Connection::session() {
        let _ = bus.call_method(Some(FCITX), FCITX_PATH, Some(FCITX_IFACE), "Restart", &());
    }
}

/// What Softcore's settings need for an input method to start with the session and reach
/// X11 programs: the line that starts it, and `XMODIFIERS` for Xwayland. GTK and Qt programs
/// reach it through Wayland's text input, so `GTK_IM_MODULE` and `QT_IM_MODULE` stay unset.
pub fn session_lines(engine: Engine) -> Option<(&'static str, &'static str)> {
    match engine {
        Engine::Fcitx5 => Some(("fcitx5 -d", "@im=fcitx")),
        Engine::Ibus => Some(("ibus-daemon -drx", "@im=ibus")),
        Engine::Layouts => None,
    }
}

/// Whether Softcore's settings start this input method with the session.
pub fn starts(file: &softcore_settings::SettingsFile, engine: Engine) -> bool {
    session_lines(engine).is_some_and(|(command, _)| file.list("spawn").iter().any(|s| s == command))
}

/// Start the input method with the session, or stop: its line in `spawn` (and no other input
/// method's), and `env.XMODIFIERS`, taken away again only where it is this one's.
pub fn set_start(file: &mut softcore_settings::SettingsFile, engine: Engine, on: bool) {
    let Some((command, xmodifiers)) = session_lines(engine) else { return };
    let others: Vec<&str> = [Engine::Fcitx5, Engine::Ibus].iter().filter_map(|e| session_lines(*e)).map(|l| l.0).collect();
    let mut spawn: Vec<String> = file.list("spawn").into_iter().filter(|s| !others.contains(&s.as_str())).collect();
    if on {
        spawn.push(command.to_string());
        file.set("env.XMODIFIERS", xmodifiers);
    } else if file.get("env.XMODIFIERS") == Some(xmodifiers) {
        file.unset("env.XMODIFIERS");
    }
    file.set_list("spawn", &spawn);
}

/// The window that sets the input method up (its own), when it is installed.
pub fn configure(engine: Engine) -> Option<&'static str> {
    let program = match engine {
        Engine::Fcitx5 => "fcitx5-configtool",
        Engine::Ibus => "ibus-setup",
        Engine::Layouts => return None,
    };
    on_path(program).then_some(program)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> Vec<(String, String, String, String, String, String, bool)> {
        let im = |id: &str, name: &str, native: &str, label: &str, lang: &str| (id.to_string(), name.to_string(), native.to_string(), String::new(), label.to_string(), lang.to_string(), false);
        vec![im("keyboard-us", "Keyboard - English (US)", "", "en", "en"), im("pinyin", "Pinyin", "拼音", "拼", "zh_CN"), im("mozc", "Mozc", "", "あ", "ja"), im("hangul", "Hangul", "한글", "", "ko")]
    }

    #[test]
    fn fcitx5s_group_is_listed_in_its_order_with_the_one_in_use() {
        let group = vec![("keyboard-us".to_string(), String::new()), ("pinyin".to_string(), String::new()), ("mozc".to_string(), String::new()), ("hangul".to_string(), String::new())];
        let s = fcitx_sources(&group, &all(), "mozc");
        assert_eq!(s.list.iter().map(|s| s.label.as_str()).collect::<Vec<_>>(), ["us", "拼", "あ", "한"]);
        assert_eq!(s.list[1].name, "拼音");
        assert_eq!(s.list[0].name, "Keyboard - English (US)");
        assert_eq!(s.now().unwrap().id, "mozc");
        assert_eq!(s.step(1).unwrap().id, "hangul");
        assert_eq!(s.step(2).unwrap().id, "keyboard-us");
        assert_eq!(s.step(-3).unwrap().id, "hangul");
    }

    #[test]
    fn ibus_lists_what_it_preloads() {
        let s = ibus_sources("['xkb:us::eng', 'libpinyin', 'anthy']", "libpinyin\n");
        assert_eq!(s.list.iter().map(|s| (s.id.as_str(), s.label.as_str())).collect::<Vec<_>>(), [("xkb:us::eng", "us"), ("libpinyin", "中"), ("anthy", "あ")]);
        assert_eq!(s.current, 1);
        assert!(ibus_sources("@as []", "").list.is_empty());
    }

    #[test]
    fn softcores_layouts_take_their_labels_from_the_settings() {
        let s = layout_sources(r#"{"names":["English (US)","German"],"current":1}"#, "us,de").unwrap();
        assert_eq!(s.list.iter().map(|s| (s.id.as_str(), s.name.as_str(), s.label.as_str())).collect::<Vec<_>>(), [("0", "English (US)", "us"), ("1", "German", "de")]);
        assert_eq!(s.current, 1);
        assert_eq!(layout_sources(r#"{"names":["English (US)"],"current":0}"#, "").unwrap().list[0].label, "en");
        assert!(layout_sources("softcore msg: say what to ask", "us").is_none());
    }

    #[test]
    fn starting_with_the_session_is_one_spawn_line_and_xmodifiers() {
        use softcore_settings::SettingsFile;
        let mut f = SettingsFile::from_text(std::path::Path::new("settings"), "# mine\ngaps=8\nspawn=rivet-shell\n");
        assert!(!starts(&f, Engine::Fcitx5));
        set_start(&mut f, Engine::Fcitx5, true);
        set_start(&mut f, Engine::Fcitx5, true);
        assert!(starts(&f, Engine::Fcitx5));
        assert_eq!(f.list("spawn"), ["rivet-shell", "fcitx5 -d"]);
        assert_eq!(f.get("env.XMODIFIERS"), Some("@im=fcitx"));
        assert_eq!(f.get("env.GTK_IM_MODULE"), None);
        assert!(f.text().starts_with("# mine\ngaps=8\n"));
        // IBus in its place, not beside it.
        set_start(&mut f, Engine::Ibus, true);
        assert_eq!(f.list("spawn"), ["rivet-shell", "ibus-daemon -drx"]);
        assert_eq!(f.get("env.XMODIFIERS"), Some("@im=ibus"));
        set_start(&mut f, Engine::Ibus, false);
        assert_eq!(f.list("spawn"), ["rivet-shell"]);
        assert_eq!(f.get("env.XMODIFIERS"), None);
        // An XMODIFIERS someone set by hand for something else is left alone.
        f.set("env.XMODIFIERS", "@im=other");
        set_start(&mut f, Engine::Fcitx5, false);
        assert_eq!(f.get("env.XMODIFIERS"), Some("@im=other"));
    }

    #[test]
    fn an_environment_that_names_an_input_method_keeps_its_place_free() {
        assert!(asked_for(|k| (k == "XMODIFIERS").then(|| "@im=fcitx".to_string())));
        assert!(asked_for(|k| (k == "GTK_IM_MODULE").then(|| "ibus".to_string())));
        assert!(!asked_for(|k| (k == "XMODIFIERS").then(|| "@im=none".to_string())));
        assert!(!asked_for(|_| None));
    }

    #[test]
    fn only_x11_programs_need_an_environment_variable() {
        assert_eq!(session_lines(Engine::Fcitx5), Some(("fcitx5 -d", "@im=fcitx")));
        assert_eq!(session_lines(Engine::Ibus), Some(("ibus-daemon -drx", "@im=ibus")));
        assert_eq!(session_lines(Engine::Layouts), None);
    }
}
