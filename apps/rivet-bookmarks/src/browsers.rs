//! The start page as a browser's home page.
//!
//! Firefox and its forks read `user.js` in a profile each time they start and take its lines
//! over their own, so turning this on adds a marked block to the default profile's `user.js`
//! (a copy of the file as it was is kept beside it). Writing it while the browser runs loses
//! nothing; it's taken up at the next start. Turning it off takes the block out, puts back the
//! two settings it changed in `prefs.js` as they were, and needs the browser closed, because a
//! running Firefox writes `prefs.js` over when it quits.
//!
//! Chromium and the browsers made from it keep the home page in the profile's `Preferences`, a
//! JSON file they write over while running and when they quit. So it's changed only while the
//! browser is closed: the settings it had are kept beside it, along with a copy of the whole
//! file, and put back when this is turned off.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::store::write_atomic;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Firefox,
    Chromium,
}

/// The browsers looked for: name, kind, the commands that start them, and their folders under
/// the home folder (the usual one, then a Flatpak's).
const FAMILIES: &[(&str, Kind, &[&str], &[&str])] = &[
    ("Firefox", Kind::Firefox, &["firefox", "firefox-esr"], &[".mozilla/firefox", ".config/mozilla/firefox", ".var/app/org.mozilla.firefox/.mozilla/firefox"]),
    ("LibreWolf", Kind::Firefox, &["librewolf"], &[".librewolf", ".config/librewolf/librewolf", ".var/app/io.gitlab.librewolf-community/.librewolf"]),
    ("Waterfox", Kind::Firefox, &["waterfox"], &[".waterfox"]),
    ("Floorp", Kind::Firefox, &["floorp"], &[".floorp", ".var/app/one.ablaze.floorp/.floorp"]),
    ("Zen", Kind::Firefox, &["zen-browser", "zen"], &[".zen", ".var/app/app.zen_browser.zen/.zen"]),
    ("Chromium", Kind::Chromium, &["chromium", "chromium-browser"], &[".config/chromium", ".var/app/org.chromium.Chromium/config/chromium"]),
    ("Chrome", Kind::Chromium, &["google-chrome-stable", "google-chrome"], &[".config/google-chrome", ".var/app/com.google.Chrome/config/google-chrome"]),
    ("Brave", Kind::Chromium, &["brave-browser", "brave"], &[".config/BraveSoftware/Brave-Browser", ".var/app/com.brave.Browser/config/BraveSoftware/Brave-Browser"]),
    ("Vivaldi", Kind::Chromium, &["vivaldi-stable", "vivaldi"], &[".config/vivaldi"]),
    ("Edge", Kind::Chromium, &["microsoft-edge-stable", "microsoft-edge"], &[".config/microsoft-edge"]),
];

/// A browser on this computer.
#[derive(Clone, Debug, PartialEq)]
pub struct Browser {
    pub name: String,
    pub kind: Kind,
    /// Its folder: Firefox's profiles folder, or Chromium's user data folder.
    pub root: PathBuf,
    /// The profile it starts with (None: it hasn't been opened yet).
    pub profile: Option<PathBuf>,
}

fn on_path(cmd: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(cmd).is_file()))
}

/// The browsers installed for this person, each with its default profile.
pub fn found(home: &Path) -> Vec<Browser> {
    let mut out = Vec::new();
    for (name, kind, cmds, roots) in FAMILIES {
        let root = roots.iter().map(|r| home.join(r)).find(|r| r.is_dir());
        let installed = cmds.iter().any(|c| on_path(c));
        let Some(root) = root.or_else(|| installed.then(|| home.join(roots[0]))) else { continue };
        let profile = match kind {
            Kind::Firefox => firefox_profile(&root),
            Kind::Chromium => chromium_profile(&root),
        };
        out.push(Browser { name: name.to_string(), kind: *kind, root, profile });
    }
    out
}

/// `profiles.ini`'s sections, each a name and its keys.
fn ini(text: &str) -> Vec<(String, Vec<(String, String)>)> {
    let mut out: Vec<(String, Vec<(String, String)>)> = Vec::new();
    for l in text.lines().map(str::trim) {
        if l.starts_with('[') && l.ends_with(']') {
            out.push((l[1..l.len() - 1].to_string(), Vec::new()));
        } else if let (Some((k, v)), Some(s)) = (l.split_once('='), out.last_mut()) {
            s.1.push((k.trim().to_string(), v.trim().to_string()));
        }
    }
    out
}

/// The profile Firefox starts with: the one its install section names, else the one marked
/// Default, else the first.
pub fn firefox_profile(root: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(root.join("profiles.ini")).ok()?;
    let sections = ini(&text);
    let get = |s: &Vec<(String, String)>, k: &str| s.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone());
    let at = |p: String, relative: bool| if relative || !p.starts_with('/') { root.join(p) } else { PathBuf::from(p) };
    if let Some(p) = sections.iter().filter(|(n, _)| n.starts_with("Install")).find_map(|(_, s)| get(s, "Default")) {
        return Some(at(p, true)).filter(|p| p.is_dir());
    }
    let profiles: Vec<&Vec<(String, String)>> = sections.iter().filter(|(n, _)| n.starts_with("Profile")).map(|(_, s)| s).collect();
    let pick = profiles.iter().find(|s| get(s, "Default").as_deref() == Some("1")).or(profiles.first())?;
    let relative = get(pick, "IsRelative").as_deref() != Some("0");
    get(pick, "Path").map(|p| at(p, relative)).filter(|p| p.is_dir())
}

/// The profile Chromium opens: the one used last, else Default.
pub fn chromium_profile(root: &Path) -> Option<PathBuf> {
    let last = std::fs::read_to_string(root.join("Local State")).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).and_then(|v| v.pointer("/profile/last_used").and_then(Value::as_str).map(String::from));
    [last.unwrap_or_default(), "Default".into()].into_iter().filter(|n| !n.is_empty()).map(|n| root.join(n)).find(|p| p.join("Preferences").is_file())
}

/// A lock link naming a process (`host:+1234` or `host-1234`) whose process is alive.
fn lock_alive(link: &Path) -> bool {
    let Ok(target) = std::fs::read_link(link) else { return false };
    let t = target.to_string_lossy();
    let pid: String = t.chars().rev().take_while(|c| c.is_ascii_digit()).collect::<Vec<_>>().into_iter().rev().collect();
    !pid.is_empty() && Path::new("/proc").join(&pid).exists()
}

impl Browser {
    /// It's open now.
    pub fn running(&self) -> bool {
        match self.kind {
            Kind::Firefox => self.profile.as_ref().is_some_and(|p| lock_alive(&p.join("lock"))),
            Kind::Chromium => lock_alive(&self.root.join("SingletonLock")),
        }
    }

    /// The start page is its home page now.
    pub fn is_on(&self) -> bool {
        let Some(p) = &self.profile else { return false };
        match self.kind {
            Kind::Firefox => std::fs::read_to_string(p.join("user.js")).is_ok_and(|t| t.contains(BEGIN)),
            Kind::Chromium => p.join(CHROMIUM_STATE).is_file(),
        }
    }

    pub fn turn_on(&self, url: &str) -> Result<(), String> {
        let p = self.profile.as_ref().ok_or_else(|| format!("Open {} once first, so it has a profile.", self.name))?;
        match self.kind {
            Kind::Firefox => firefox_on(p, url),
            Kind::Chromium if self.running() => Err(format!("Close {} first: it writes its settings over while it's open.", self.name)),
            Kind::Chromium => chromium_on(p, url),
        }
    }

    pub fn turn_off(&self) -> Result<(), String> {
        let Some(p) = &self.profile else { return Ok(()) };
        if self.running() {
            return Err(format!("Close {} first: it would write the start page back when it quits.", self.name));
        }
        match self.kind {
            Kind::Firefox => firefox_off(p),
            Kind::Chromium => chromium_off(p),
        }
    }
}

const BEGIN: &str = "// Rivet Bookmarks: the start page as the home page. Turn it off in Rivet Bookmarks' Preferences.";
const END: &str = "// End of Rivet Bookmarks.";
const FIREFOX_BACKUP: &str = "user.js.rivet-bookmarks-backup";
const FIREFOX_STATE: &str = "rivet-bookmarks-homepage";
const FIREFOX_PREFS: [&str; 2] = ["browser.startup.homepage", "browser.startup.page"];

/// A JavaScript string, quoted.
fn js_string(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_else(|_| "\"\"".into())
}

/// `user.js` without Rivet Bookmarks' block.
pub fn strip_block(text: &str) -> String {
    let mut out = Vec::new();
    let mut inside = false;
    for l in text.lines() {
        if l.trim() == BEGIN {
            inside = true;
        } else if inside && l.trim() == END {
            inside = false;
        } else if !inside {
            out.push(l);
        }
    }
    let mut s = out.join("\n");
    if text.ends_with('\n') && !s.is_empty() {
        s.push('\n');
    }
    s
}

/// `user.js` with Rivet Bookmarks' block at the end, for this address.
pub fn with_block(text: &str, url: &str) -> String {
    let mut s = strip_block(text);
    if !s.is_empty() && !s.ends_with('\n') {
        s.push('\n');
    }
    s.push_str(&format!("{BEGIN}\nuser_pref(\"{}\", {});\nuser_pref(\"{}\", 1);\n{END}\n", FIREFOX_PREFS[0], js_string(url), FIREFOX_PREFS[1]));
    s
}

/// The line that sets a preference in `prefs.js`, if one does.
fn pref_line<'a>(prefs: &'a str, name: &str) -> Option<&'a str> {
    let needle = format!("user_pref(\"{name}\",");
    prefs.lines().find(|l| l.trim_start().starts_with(&needle))
}

/// `prefs.js` with a preference's line put back as it was (None: no line).
fn set_pref_line(prefs: &str, name: &str, line: Option<&str>) -> String {
    let needle = format!("user_pref(\"{name}\",");
    let mut out: Vec<String> = prefs.lines().filter(|l| !l.trim_start().starts_with(&needle)).map(String::from).collect();
    if let Some(l) = line.filter(|l| !l.is_empty()) {
        out.push(l.to_string());
    }
    let mut s = out.join("\n");
    if !s.is_empty() {
        s.push('\n');
    }
    s
}

fn firefox_on(profile: &Path, url: &str) -> Result<(), String> {
    let user_js = profile.join("user.js");
    let old = std::fs::read_to_string(&user_js).ok();
    let state = profile.join(FIREFOX_STATE);
    if !state.is_file() {
        // The first time: keep user.js as it was, and the two settings as prefs.js has them.
        if let Some(text) = &old {
            std::fs::write(profile.join(FIREFOX_BACKUP), text).map_err(|e| format!("Couldn't keep a copy of user.js: {e}"))?;
        }
        let prefs = std::fs::read_to_string(profile.join("prefs.js")).unwrap_or_default();
        let mut s = format!("had_user_js={}\n", old.is_some());
        for name in FIREFOX_PREFS {
            s.push_str(&format!("{name}={}\n", pref_line(&prefs, name).unwrap_or("")));
        }
        write_atomic(&state, &s).map_err(|e| e.to_string())?;
    }
    write_atomic(&user_js, &with_block(old.as_deref().unwrap_or(""), url)).map_err(|e| format!("Couldn't write user.js: {e}"))
}

fn firefox_off(profile: &Path) -> Result<(), String> {
    let user_js = profile.join("user.js");
    let backup = profile.join(FIREFOX_BACKUP);
    let state_path = profile.join(FIREFOX_STATE);
    let state = std::fs::read_to_string(&state_path).unwrap_or_default();
    let get = |k: &str| state.lines().find_map(|l| l.strip_prefix(&format!("{k}="))).map(String::from);
    let now = std::fs::read_to_string(&user_js).unwrap_or_default();
    let left = strip_block(&now);
    let kept = std::fs::read_to_string(&backup).ok();
    // As it was when this was turned on, unless it was changed since: then those changes stay.
    match kept {
        Some(k) if strip_block(&k) == left || left.trim().is_empty() => std::fs::write(&user_js, k),
        _ if left.trim().is_empty() && get("had_user_js").as_deref() != Some("true") => std::fs::remove_file(&user_js).or_else(|e| if e.kind() == std::io::ErrorKind::NotFound { Ok(()) } else { Err(e) }),
        _ => std::fs::write(&user_js, &left),
    }
    .map_err(|e| format!("Couldn't put user.js back: {e}"))?;
    let prefs_path = profile.join("prefs.js");
    if state_path.is_file()
        && let Ok(mut prefs) = std::fs::read_to_string(&prefs_path)
    {
        for name in FIREFOX_PREFS {
            prefs = set_pref_line(&prefs, name, get(name).as_deref());
        }
        write_atomic(&prefs_path, &prefs).map_err(|e| format!("Couldn't put the home page back in prefs.js: {e}"))?;
    }
    let _ = std::fs::remove_file(backup);
    let _ = std::fs::remove_file(state_path);
    Ok(())
}

const CHROMIUM_STATE: &str = "Rivet Bookmarks Home Page.json";
const CHROMIUM_BACKUP: &str = "Preferences.rivet-bookmarks-backup";
/// The settings changed, as paths into `Preferences`.
const CHROMIUM_KEYS: [&str; 5] = ["/homepage", "/homepage_is_newtabpage", "/browser/show_home_button", "/session/restore_on_startup", "/session/startup_urls"];

/// Set a value at a path like `/a/b`, making the objects on the way (None takes it away).
fn put(v: &mut Value, path: &str, value: Option<Value>) {
    let parts: Vec<&str> = path.trim_start_matches('/').split('/').collect();
    let mut cur = v;
    for p in &parts[..parts.len() - 1] {
        if !cur.get(*p).is_some_and(Value::is_object) {
            if value.is_none() {
                return;
            }
            cur[*p] = json!({});
        }
        cur = &mut cur[*p];
    }
    let Some(obj) = cur.as_object_mut() else { return };
    let last = parts[parts.len() - 1].to_string();
    match value {
        Some(x) => {
            obj.insert(last, x);
        }
        None => {
            obj.remove(&last);
        }
    }
}

/// `Preferences` with the start page as the home page and the page opened at start.
pub fn chromium_set(prefs: &mut Value, url: &str) {
    put(prefs, CHROMIUM_KEYS[0], Some(json!(url)));
    put(prefs, CHROMIUM_KEYS[1], Some(json!(false)));
    put(prefs, CHROMIUM_KEYS[2], Some(json!(true)));
    put(prefs, CHROMIUM_KEYS[3], Some(json!(4)));
    put(prefs, CHROMIUM_KEYS[4], Some(json!([url])));
}

fn chromium_on(profile: &Path, url: &str) -> Result<(), String> {
    let path = profile.join("Preferences");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("Couldn't read the browser's settings: {e}"))?;
    let mut prefs: Value = serde_json::from_str(&text).map_err(|_| "The browser's settings couldn't be read, so they were left alone.".to_string())?;
    let state = profile.join(CHROMIUM_STATE);
    if !state.is_file() {
        std::fs::write(profile.join(CHROMIUM_BACKUP), &text).map_err(|e| format!("Couldn't keep a copy of the browser's settings: {e}"))?;
        let was: serde_json::Map<String, Value> = CHROMIUM_KEYS.iter().map(|k| (k.to_string(), prefs.pointer(k).cloned().unwrap_or(Value::Null))).collect();
        write_atomic(&state, &serde_json::to_string_pretty(&Value::Object(was)).unwrap_or_default()).map_err(|e| e.to_string())?;
    }
    chromium_set(&mut prefs, url);
    write_atomic(&path, &serde_json::to_string(&prefs).unwrap_or_default()).map_err(|e| format!("Couldn't write the browser's settings: {e}"))
}

fn chromium_off(profile: &Path) -> Result<(), String> {
    let state_path = profile.join(CHROMIUM_STATE);
    let Ok(state) = std::fs::read_to_string(&state_path) else { return Ok(()) };
    let was: Value = serde_json::from_str(&state).unwrap_or(json!({}));
    let path = profile.join("Preferences");
    let mut prefs: Value = std::fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str(&t).ok()).ok_or("The browser's settings couldn't be read, so they were left alone.")?;
    for k in CHROMIUM_KEYS {
        put(&mut prefs, k, was.get(k).cloned().filter(|v| !v.is_null()));
    }
    write_atomic(&path, &serde_json::to_string(&prefs).unwrap_or_default()).map_err(|e| format!("Couldn't write the browser's settings: {e}"))?;
    let _ = std::fs::remove_file(state_path);
    let _ = std::fs::remove_file(profile.join(CHROMIUM_BACKUP));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rivet-bookmarks-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn finds_firefox_default_profile() {
        let root = scratch("ff-root");
        for p in ["abc.default", "xyz.default-release"] {
            std::fs::create_dir_all(root.join(p)).unwrap();
        }
        std::fs::write(root.join("profiles.ini"), "[Profile1]\nName=default\nIsRelative=1\nPath=abc.default\nDefault=1\n\n[Profile0]\nName=default-release\nIsRelative=1\nPath=xyz.default-release\n\n[Install4F96D1932A9F858E]\nDefault=xyz.default-release\nLocked=1\n").unwrap();
        assert_eq!(firefox_profile(&root), Some(root.join("xyz.default-release")));
        std::fs::write(root.join("profiles.ini"), "[Profile0]\nPath=xyz.default-release\n[Profile1]\nPath=abc.default\nDefault=1\n").unwrap();
        assert_eq!(firefox_profile(&root), Some(root.join("abc.default")));
        let _ = std::fs::remove_dir_all(root);
    }

    /// Turning it on and off against a scratch profile: user.js gets the block and comes back as
    /// it was, prefs.js gets back the home page it had, and the copies are cleared up.
    #[test]
    fn firefox_write_and_restore() {
        let p = scratch("ff-profile");
        let user = "// mine\nuser_pref(\"general.smoothScroll\", false);\n";
        let prefs = "// Mozilla User Preferences\nuser_pref(\"browser.startup.homepage\", \"https://old.example/\");\nuser_pref(\"other\", 1);\n";
        std::fs::write(p.join("user.js"), user).unwrap();
        std::fs::write(p.join("prefs.js"), prefs).unwrap();
        let b = Browser { name: "Firefox".into(), kind: Kind::Firefox, root: p.clone(), profile: Some(p.clone()) };
        assert!(!b.is_on());
        b.turn_on("http://127.0.0.1:7718/").unwrap();
        assert!(b.is_on());
        let now = std::fs::read_to_string(p.join("user.js")).unwrap();
        assert!(now.starts_with(user));
        assert!(now.contains("user_pref(\"browser.startup.homepage\", \"http://127.0.0.1:7718/\");\nuser_pref(\"browser.startup.page\", 1);"));
        assert_eq!(std::fs::read_to_string(p.join(FIREFOX_BACKUP)).unwrap(), user);
        // Turned on again with another port: one block, the new address, and the first copy kept.
        b.turn_on("http://127.0.0.1:9000/").unwrap();
        let now = std::fs::read_to_string(p.join("user.js")).unwrap();
        assert_eq!(now.matches(BEGIN).count(), 1);
        assert!(now.contains("9000"));
        // Firefox ran meanwhile and wrote the start page into prefs.js.
        std::fs::write(p.join("prefs.js"), "// Mozilla User Preferences\nuser_pref(\"browser.startup.homepage\", \"http://127.0.0.1:9000/\");\nuser_pref(\"browser.startup.page\", 1);\nuser_pref(\"other\", 1);\n").unwrap();
        b.turn_off().unwrap();
        assert!(!b.is_on());
        assert_eq!(std::fs::read_to_string(p.join("user.js")).unwrap(), user);
        let back = std::fs::read_to_string(p.join("prefs.js")).unwrap();
        assert!(back.contains("user_pref(\"browser.startup.homepage\", \"https://old.example/\");"));
        assert!(!back.contains("browser.startup.page"), "it had no line before, so it has none now");
        assert!(back.contains("user_pref(\"other\", 1);"));
        assert!(!p.join(FIREFOX_BACKUP).exists() && !p.join(FIREFOX_STATE).exists());
        let _ = std::fs::remove_dir_all(p);
    }

    #[test]
    fn firefox_without_a_user_js() {
        let p = scratch("ff-bare");
        let b = Browser { name: "Firefox".into(), kind: Kind::Firefox, root: p.clone(), profile: Some(p.clone()) };
        b.turn_on("http://127.0.0.1:7718/").unwrap();
        assert!(p.join("user.js").is_file());
        b.turn_off().unwrap();
        assert!(!p.join("user.js").exists(), "a user.js made here goes again");
        let _ = std::fs::remove_dir_all(p);
    }

    #[test]
    fn running_browsers_are_left_alone() {
        let p = scratch("ff-running");
        std::os::unix::fs::symlink(format!("127.0.0.1:+{}", std::process::id()), p.join("lock")).unwrap();
        let b = Browser { name: "Firefox".into(), kind: Kind::Firefox, root: p.clone(), profile: Some(p.clone()) };
        assert!(b.running());
        b.turn_on("http://127.0.0.1:7718/").unwrap();
        let err = b.turn_off().unwrap_err();
        assert!(err.starts_with("Close Firefox first"));
        assert!(b.is_on());
        let c = Browser { name: "Chromium".into(), kind: Kind::Chromium, root: p.clone(), profile: Some(p.clone()) };
        std::os::unix::fs::symlink(format!("host-{}", std::process::id()), p.join("SingletonLock")).unwrap();
        assert!(c.turn_on("http://127.0.0.1:7718/").is_err());
        let _ = std::fs::remove_dir_all(p);
    }

    #[test]
    fn chromium_write_and_restore() {
        let root = scratch("chromium");
        let p = root.join("Default");
        std::fs::create_dir_all(&p).unwrap();
        let prefs = r#"{"browser":{"window_placement":{"top":10}},"session":{"restore_on_startup":1},"extensions":{"x":1.5}}"#;
        std::fs::write(p.join("Preferences"), prefs).unwrap();
        std::fs::write(root.join("Local State"), r#"{"profile":{"last_used":"Default"}}"#).unwrap();
        assert_eq!(chromium_profile(&root), Some(p.clone()));
        let b = Browser { name: "Chromium".into(), kind: Kind::Chromium, root: root.clone(), profile: Some(p.clone()) };
        b.turn_on("http://127.0.0.1:7718/").unwrap();
        assert!(b.is_on());
        let v: Value = serde_json::from_str(&std::fs::read_to_string(p.join("Preferences")).unwrap()).unwrap();
        assert_eq!(v.pointer("/homepage"), Some(&json!("http://127.0.0.1:7718/")));
        assert_eq!(v.pointer("/session/startup_urls"), Some(&json!(["http://127.0.0.1:7718/"])));
        assert_eq!(v.pointer("/session/restore_on_startup"), Some(&json!(4)));
        assert_eq!(v.pointer("/browser/window_placement/top"), Some(&json!(10)));
        b.turn_off().unwrap();
        let back: Value = serde_json::from_str(&std::fs::read_to_string(p.join("Preferences")).unwrap()).unwrap();
        assert_eq!(back, serde_json::from_str::<Value>(prefs).unwrap(), "everything as it was");
        assert!(!p.join(CHROMIUM_STATE).exists() && !p.join(CHROMIUM_BACKUP).exists());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn blocks() {
        let t = with_block("a\n", "http://x/");
        assert_eq!(strip_block(&t), "a\n");
        assert_eq!(with_block(&t, "http://y/").matches(END).count(), 1);
        assert_eq!(strip_block(&with_block("", "http://x/")), "");
    }
}
