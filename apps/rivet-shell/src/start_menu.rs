//! The Start Menu: an official plugin that comes with the shell, off until it's turned on in
//! Settings, Plugins. It's a plugin like any other (`rivet-shell start-menu`, a stream plugin of
//! API 2, `data/plugins/start-menu`): it gives the shell a popup (`plugin_view`) with a search,
//! the person's pinned apps, every app by category or A to Z, recent files, the person and the
//! power buttons, and puts Pin to Start in apps' menus. Its pins are its own, in
//! `~/.local/share/rivet-shell/start-menu/pins`.

use std::io::{BufRead, Write};
use std::path::PathBuf;

use rivet_i18n::t;
use serde_json::{Value, json};

/// The apps pinned on first run, where they're installed, in this order.
const FIRST_PINS: &[&str] = &["rivet-files", "rivet-terminal", "rivet-edit", "rivet-notes", "rivet-mail", "rivet-calendar", "firefox", "org.mozilla.firefox", "chromium", "rivet-cinema", "rivet-longshot", "rivet-calc", "rivet-shell-settings"];

/// How many recent files it lists.
const RECENT: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    Home,
    All,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Sort {
    #[default]
    Category,
    Alpha,
}

/// A file opened lately: its path, name and icon.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct File {
    pub path: String,
    pub name: String,
    pub icon: String,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Menu {
    pub pins: Vec<String>,
    pub page: Page,
    pub sort: Sort,
    pub recent: Vec<File>,
}

fn pins_path() -> PathBuf {
    rivet_xdg::places::data_home().join("rivet-shell/start-menu/pins")
}

/// The pins saved, or None before the first run.
fn load_pins() -> Option<Vec<String>> {
    std::fs::read_to_string(pins_path()).ok().map(|t| t.lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect())
}

fn save_pins(pins: &[String]) {
    let p = pins_path();
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let _ = std::fs::write(p, pins.join("\n") + "\n");
}

/// The first run's pins: the usual apps that are installed (`have`: the installed ids).
pub fn first_pins(have: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for want in FIRST_PINS {
        // One browser is enough.
        if (want.contains("firefox") || *want == "chromium") && out.iter().any(|o| o.contains("firefox") || o == "chromium") {
            continue;
        }
        if have.iter().any(|h| h == want) {
            out.push(want.to_string());
        }
    }
    out
}

impl Menu {
    pub fn pin(&mut self, app: &str) {
        if !self.pins.iter().any(|p| p == app) {
            self.pins.push(app.to_string());
        }
    }

    pub fn unpin(&mut self, app: &str) {
        self.pins.retain(|p| p != app);
    }

    /// `app` moved to place `to` among the pins shown (`shown`: whether a pin's app is
    /// installed; the ones that aren't keep their place beside the one before them).
    pub fn place(&mut self, app: &str, to: usize, shown: impl Fn(&str) -> bool) {
        let Some(from) = self.pins.iter().position(|p| p == app) else { return };
        let moved = self.pins.remove(from);
        let at = self.pins.iter().enumerate().filter(|(_, p)| shown(p)).map(|(i, _)| i).nth(to).unwrap_or(self.pins.len());
        self.pins.insert(at, moved);
    }

    /// The popup, as the shell draws it.
    pub fn view(&self) -> Value {
        let power = json!({"kind": "power", "actions": ["lock", "suspend", "logout", "restart", "shutdown"]});
        let strip = json!({"kind": "strip", "items": [{"kind": "user"}, power]});
        let pin_menu = json!([{"id": "pin", "label": t!("start-menu-pin-to-start"), "when": "unmarked"}, {"id": "unpin", "label": t!("start-menu-unpin-from-start"), "when": "marked"}]);
        let search = json!({"kind": "search", "hint": t!("start-menu-search-hint")});
        let (body, back) = match self.page {
            Page::Home => {
                let recent: Vec<Value> = self.recent.iter().take(RECENT).map(|f| json!({"id": f.path, "label": f.name, "sub": folder_of(&f.path), "icon": f.icon})).collect();
                (
                    json!([
                        search,
                        {"kind": "section", "title": t!("start-menu-pinned"), "button": {"id": "all", "label": t!("start-menu-all-apps")}},
                        {"kind": "scroll", "body": [
                            {"kind": "apps", "id": "pinned", "apps": self.pins, "marked": self.pins, "columns": 6, "reorder": true, "menu": pin_menu, "empty": t!("start-menu-pins-go-here")},
                            {"kind": "section", "title": t!("start-menu-recent")},
                            {"kind": "rows", "id": "recent", "rows": recent, "empty": t!("start-menu-recent-files-show-up-here")}
                        ]},
                        strip
                    ]),
                    "",
                )
            }
            Page::All => (
                json!([
                    search,
                    {"kind": "section", "title": t!("start-menu-all-apps"), "button": {"id": "home", "label": t!("start-menu-back"), "back": true}},
                    {"kind": "choice", "id": "sort", "value": if self.sort == Sort::Category { "category" } else { "alpha" }, "options": [{"id": "category", "label": t!("start-menu-by-category")}, {"id": "alpha", "label": t!("start-menu-a-to-z")}]},
                    {"kind": "scroll", "body": [
                        {"kind": "apps", "id": "all", "layout": "list", "group": if self.sort == Sort::Category { "category" } else { "alpha" }, "marked": self.pins, "menu": pin_menu}
                    ]},
                    strip
                ]),
                "home",
            ),
        };
        json!({"title": t!("start-menu-start"), "banner": "Rivet", "back": back, "width": 580, "height": 660, "body": body})
    }

    /// What it says to the shell: its item, its popup and its entries in apps' menus.
    pub fn line(&self) -> Value {
        let slots = json!([
            {"menu": "app", "id": "pin", "label": t!("start-menu-pin-to-start"), "except": self.pins},
            {"menu": "app", "id": "unpin", "label": t!("start-menu-unpin-from-start"), "only": self.pins}
        ]);
        json!({"icon": "rivet-launcher-symbolic", "tooltip": t!("start-menu-start"), "popup": self.view(), "slots": slots})
    }
}

/// The folder a file is in, as a short line under its name (`~` for home).
fn folder_of(path: &str) -> String {
    let dir = std::path::Path::new(path).parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    match std::env::var("HOME") {
        Ok(h) if !h.is_empty() && dir.starts_with(&h) => format!("~{}", &dir[h.len()..]),
        _ => dir,
    }
}

/// The apps a screenshot of the menu shows: Rivet's own, in their categories, so a picture
/// never lists what's installed on the computer that took it.
pub fn demo_apps() -> Vec<rivet_xdg::launch::DesktopApp> {
    let app = |id: &str, name: &str, cats: &[&str]| rivet_xdg::launch::DesktopApp { id: format!("{id}.desktop"), name: name.into(), exec: id.into(), icon: id.into(), mimes: Vec::new(), categories: cats.iter().map(|c| c.to_string()).collect(), terminal: false };
    let mut apps = vec![
        app("rivet-files", "Rivet Files", &["System", "FileManager"]),
        app("rivet-terminal", "Rivet Terminal", &["System", "TerminalEmulator"]),
        app("rivet-edit", "Rivet Edit", &["Development", "TextEditor"]),
        app("rivet-notes", "Rivet Notes", &["Office"]),
        app("rivet-mail", "Rivet Mail", &["Network", "Email"]),
        app("rivet-calendar", "Rivet Calendar", &["Office", "Calendar"]),
        app("rivet-contacts", "Rivet Contacts", &["Office"]),
        app("rivet-cinema", "Rivet Cinema", &["AudioVideo", "Player"]),
        app("rivet-longshot", "Rivet Long Shot", &["Graphics", "Viewer"]),
        app("rivet-reader", "Rivet Reader", &["Office", "Viewer"]),
        app("rivet-snip", "Rivet Snip", &["Graphics", "Utility"]),
        app("rivet-color", "Rivet Color", &["Graphics"]),
        app("rivet-ftp", "Rivet FTP", &["Network", "FileTransfer"]),
        app("rivet-vice", "Rivet Vice", &["Utility", "Archiving"]),
        app("rivet-bookmarks", "Rivet Bookmarks", &["Network"]),
        app("rivet-recap", "Rivet Recap", &["AudioVideo", "Recorder"]),
        app("rivet-manager", "Rivet Manager", &["System", "PackageManager"]),
        app("riveting", "Riveting", &["Utility"]),
    ];
    apps.sort_by_key(|a| a.name.to_lowercase());
    apps
}

/// A demo menu for screenshots, with made-up recent files.
pub fn demo(page: Page, sort: Sort) -> Menu {
    let f = |name: &str, dir: &str, icon: &str| File { path: format!("/home/rivet/{dir}/{name}"), name: name.into(), icon: icon.into() };
    Menu {
        pins: ["rivet-files", "rivet-terminal", "rivet-edit", "rivet-notes", "rivet-mail", "rivet-calendar", "rivet-cinema", "rivet-longshot", "rivet-reader", "rivet-snip", "rivet-color", "rivet-ftp"].map(String::from).to_vec(),
        page,
        sort,
        recent: vec![f("Garden plan.md", "Notes", "text-markdown"), f("Invoice 2026-12.pdf", "Documents", "application-pdf"), f("Beach.jpg", "Pictures", "image-jpeg"), f("budget.ods", "Documents", "x-office-spreadsheet"), f("road-trip.mp4", "Videos", "video-x-generic")],
    }
}

fn say(v: &Value) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{v}").and_then(|_| out.flush());
}

/// `rivet-shell start-menu`: the plugin's program. Talks to the shell on its input and output.
pub fn run() -> std::process::ExitCode {
    let mut menu = Menu { pins: load_pins().unwrap_or_default(), ..Default::default() };
    let first = load_pins().is_none();
    let mut installed: Vec<String> = Vec::new();
    say(&menu.line());
    say(&json!({"call": "apps", "id": "apps"}));
    say(&json!({"call": "recent", "id": "recent"}));
    // Super opens it, when the person asked (the shell binds it on Softcore).
    let super_key = std::env::var("RIVET_SET_SUPER_KEY").is_ok_and(|v| v == "true");
    say(&json!({"call": "key", "keys": if super_key { "Super" } else { "" }}));
    for line in std::io::stdin().lock().lines().map_while(Result::ok) {
        let Ok(v) = serde_json::from_str::<Value>(&line) else { continue };
        let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        let before = menu.clone();
        match (v.get("reply").and_then(Value::as_str), s("event").as_str()) {
            (Some("apps"), _) => {
                installed = v.get("apps").and_then(Value::as_array).map(|a| a.iter().filter_map(|x| x.get("id").and_then(Value::as_str)).map(String::from).collect()).unwrap_or_default();
                if first && menu.pins.is_empty() {
                    menu.pins = first_pins(&installed);
                    save_pins(&menu.pins);
                }
            }
            (Some("recent"), _) => {
                let f = |x: &Value, k: &str| x.get(k).and_then(Value::as_str).unwrap_or("").to_string();
                menu.recent = v.get("files").and_then(Value::as_array).map(|a| a.iter().map(|x| File { path: f(x, "path"), name: f(x, "name"), icon: f(x, "icon") }).collect()).unwrap_or_default();
            }
            (Some(_), _) => {}
            // Opened (from its item, or a key): the first page, with the recent files read again.
            (None, "popup") => {
                menu.page = Page::Home;
                say(&json!({"call": "recent", "id": "recent"}));
            }
            (None, "view") => match (s("id").as_str(), s("action").as_str()) {
                ("all", "click") => menu.page = Page::All,
                ("home", "click" | "back") => menu.page = Page::Home,
                ("sort", "choose") => menu.sort = if s("value") == "alpha" { Sort::Alpha } else { Sort::Category },
                (_, "menu") if s("value") == "pin" => menu.pin(&s("app")),
                (_, "menu") if s("value") == "unpin" => menu.unpin(&s("app")),
                ("pinned", "move") => {
                    let to = s("to").parse().unwrap_or(0);
                    let known = installed.clone();
                    menu.place(&s("app"), to, |p| known.is_empty() || known.iter().any(|k| k == p));
                }
                ("recent", "click") => say(&json!({"call": "launch", "path": s("value")})),
                (_, "launch") => menu.page = Page::Home,
                _ => {}
            },
            (None, "slot") if s("menu") == "app" => match s("id").as_str() {
                "pin" => menu.pin(&s("app")),
                "unpin" => menu.unpin(&s("app")),
                _ => {}
            },
            _ => {}
        }
        if menu.pins != before.pins {
            save_pins(&menu.pins);
        }
        if menu != before {
            say(&menu.line());
        }
    }
    std::process::ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_pins_are_the_usual_apps_with_one_browser() {
        let have: Vec<String> = ["chromium", "rivet-notes", "org.mozilla.firefox", "rivet-files", "gimp"].map(String::from).to_vec();
        assert_eq!(first_pins(&have), ["rivet-files", "rivet-notes", "org.mozilla.firefox"]);
    }

    #[test]
    fn pins_move_among_the_ones_shown() {
        let mut m = Menu { pins: ["a", "gone", "b", "c"].map(String::from).to_vec(), ..Default::default() };
        m.place("c", 0, |p| p != "gone");
        assert_eq!(m.pins, ["c", "a", "gone", "b"]);
        m.place("c", 2, |p| p != "gone");
        assert_eq!(m.pins, ["a", "gone", "b", "c"]);
        m.pin("a");
        m.pin("d");
        m.unpin("gone");
        assert_eq!(m.pins, ["a", "b", "c", "d"]);
    }

    /// The shell can draw both pages: every node is one it knows.
    #[test]
    fn both_pages_are_views_the_shell_draws() {
        for page in [Page::Home, Page::All] {
            let m = demo(page, Sort::Alpha);
            let line = m.line();
            let view = crate::plugin_view::parse(&line["popup"]).unwrap();
            assert_eq!(view.body.len(), line["popup"]["body"].as_array().unwrap().len(), "{page:?}");
            assert_eq!(view.back, if page == Page::All { "home" } else { "" });
        }
        let mut it = crate::plugins::Item { api: 2, ..Default::default() };
        crate::plugins::take(&mut it, &demo(Page::Home, Sort::Category).line().to_string(), false);
        assert!(it.popup.is_some());
        assert_eq!(it.slots.len(), 2);
    }
}
