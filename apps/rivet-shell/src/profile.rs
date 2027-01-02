//! Profiles: a named snapshot of the shell's portable setup (panels and their items, the dock,
//! widgets, the launcher, the look, the wallpaper, the lock screen's look and plugin choices),
//! kept as one file to back up or carry to another computer, or on a Burrow Bubble server.
//! What makes sense on one computer only (screens, network, idle and power, commands, folders)
//! stays out; docs/shell-profiles.md lists both. A picture a setting names goes along inside the
//! profile, and is put in the shell's own folder on the computer it's applied on. Applying one
//! keeps the setup it replaces, so Undo puts it back.

use rivet_i18n::t;
use std::path::{Path, PathBuf};

use base64::Engine;
use rivet_look::glass::Glass;
use rivet_look::style::{Strength, Style};
use serde_json::{Value, json};

use crate::config::Settings;

pub const KIND: &str = "rivet-shell-profile";
const BACKUP_KIND: &str = "rivet-shell-backup";
pub const FORMAT: u64 = 1;
/// A profile file's extension.
pub const EXT: &str = "rivet-profile";
/// The largest profile file read, and the largest pictures that go along in one.
pub const MAX_FILE: u64 = 40 * 1024 * 1024;
pub const MAX_WALLPAPER: u64 = 20 * 1024 * 1024;
pub const MAX_ICON: u64 = 1024 * 1024;
const MAX_SETTINGS: usize = 512 * 1024;
pub const MAX_NAME: usize = 60;
const MAX_SCREENS: usize = 16;

/// What a profile holds, by the part of the shell it's for, as the preview names them. A key
/// ending in a dot stands for every key it begins.
pub const AREAS: &[(&str, &[&str])] = &[
    (
        "Panels",
        &[
            "panel_count",
            "panel.",
            "clock_format",
            "ws_style",
            "ws_names",
            "ws_hide_empty",
            "ws_scroll",
            "ai_providers",
            "ai_bar",
            "ai_left",
            "ai_pins",
            "ai_hermes",
            "media_text",
            "media_width",
            "media_art",
            "media_controls",
            "media_viz",
            "media_click_plays",
            "media_wheel",
            "media_hide_paused",
            "media_progress",
            "vol_show",
            "vol_scroll",
            "bright_show",
            "bright_scroll",
            "batt_show",
            "batt_hide_full",
            "power_style",
            "power_confirm",
            "power_hide",
            "tray_color",
            "tray_passive",
            "launcher_icon",
            "launcher_custom",
            "quick_icon",
            "appmenu_icon",
            "appmenu_custom",
            "appmenu_width",
        ],
    ),
    ("Dock", &["dock", "dock_apps", "dock_icon", "dock_reserve", "dock_running", "dock_open_apps", "dock_places", "dock_hide", "dock_look"]),
    ("Widgets", &["widget_count", "widget.", "widget_side", "clock_overview", "overview_tabs", "overview_items", "hud_corner", "hud_grid", "desktop_grid", "weather_place", "weather_at", "weather_units"]),
    ("Launcher", &["launch_view", "launch_place", "launch_size", "launch_icon", "launch_rows", "launch_cols", "launch_calc", "launch_dim", "launch_favorites", "launch_favorite_apps", "launch_hidden_apps", "launch_source", "launcher_font"]),
    (
        "Look",
        &[
            "theme",
            "accent",
            "follow_desktop_colors",
            "surface_dark",
            "surface_light",
            "surface_tint",
            "secondary",
            "tertiary",
            "color_use",
            "text_size",
            "font",
            "palette",
            "icon_theme",
            "color_mode",
            "scheme_type",
            "matugen",
            "matugen_contrast",
            "look",
            "blur",
            "border_panels",
            "border_popups",
            "border_windows",
            "bar_light",
            "bar_sweep",
            "popup_motion",
            "popup_spring",
            "comp_on",
            "comp_gaps_in",
            "comp_gaps_out",
            "comp_border",
            "comp_radius",
            "comp_accent_borders",
            "comp_inactive_opacity",
            "comp_shadows",
            "softcore_color.",
            "browser_colors",
            "browser_accent",
            "browser_darker",
            "browser_accent_shade",
            "themed_apps",
            "qt_colors",
        ],
    ),
    ("Wallpaper", &["wallpaper", "wall_transition", "wall_transition_ms"]),
    ("Lock screen", &["lock_blur", "lock_power", "lock_modern", "lock_retro", "lock_date", "lock_user", "lock_battery", "lock_media", "lock_dim", "lock_note"]),
    (
        "Notifications",
        &[
            "notifications",
            "note_place",
            "note_width",
            "note_secs",
            "note_max",
            "note_look",
            "osd",
            "osd_keys",
            "osd_place",
            "osd_size",
            "osd_secs",
            "osd_color",
            "night_kelvin",
            "night_on",
            "night_schedule",
            "night_from",
            "night_to",
            "clip_on",
            "clip_length",
            "clip_keep",
            "after_screenshot",
            "ask_passwords",
        ],
    ),
    ("Plugins", &["plugins", "plugin."]),
];

/// The settings a profile never holds: folders and screens of one computer (the wallpaper
/// folders, a picture per screen, the screens themselves), its network (VPNs), its idle and
/// power times, and commands to run (event hooks, the lock command, the picture editor), which a
/// profile from elsewhere must never bring in, as it mustn't what AI tools may do here; how Settings is shown (Simple or Advanced); and which
/// of this computer's files the launcher finds.
#[cfg(test)]
pub const LEFT_OUT: &[&str] = &[
    "wallpaper_dir",
    "wallpaper_dirs",
    "wallpaper.",
    "display.",
    "matugen_screen",
    "quick_vpn",
    "zerotier_networks",
    "idle_on",
    "idle_dim",
    "idle_lock",
    "idle_screen_off",
    "idle_suspend",
    "idle_media",
    "lock_on_sleep",
    "lock_cmd",
    "picture_editor",
    "hook.",
    "settings_view",
    "greeter_follow",
    "greeter_session",
    "osk",
    "osk_auto",
    "osk_float",
    "osk_size",
    "osk_dwell",
    "osk_dwell_ms",
    "osk_x",
    "osk_y",
    "find_files",
    "find_folders",
    "find_excluded",
    "timezone_auto",
    "ai_tools",
    "ai_tools_ask",
    "ai_tools_off",
];

/// Settings that may name a picture on this computer: the picture goes along in the profile.
pub const PICTURES: &[&str] = &["wallpaper", "launcher_custom", "appmenu_custom"];

/// The kinds of picture that go along, by extension.
const PICTURE_KINDS: &[&str] = &["png", "jpg", "jpeg", "webp", "svg"];

fn listed(list: &[&str], key: &str) -> bool {
    list.iter().any(|k| if k.ends_with('.') { key.len() > k.len() && key.starts_with(k) } else { key == *k })
}

/// Whether a setting goes in a profile.
pub fn portable(key: &str) -> bool {
    AREAS.iter().any(|(_, keys)| listed(keys, key))
}

/// The part of the shell a setting is for, as the preview names it.
pub fn area(key: &str) -> Option<&'static str> {
    AREAS.iter().find(|(_, keys)| listed(keys, key)).map(|(a, _)| *a)
}

/// A settings file's portable lines, in its order.
fn portable_lines(text: &str) -> Vec<(String, String)> {
    text.lines().filter_map(|l| l.split_once('=')).map(|(k, v)| (k.trim().to_string(), v.trim().to_string())).filter(|(k, _)| portable(k)).collect()
}

/// A picture setting's value that is a file, not an icon's name.
fn is_path(v: &str) -> bool {
    v.starts_with('/') || v.starts_with('~') || v.starts_with("$HOME")
}

#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    /// Its file's name where it came from, for its kind.
    pub name: String,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Profile {
    pub name: String,
    /// The computer it was made on.
    pub computer: String,
    /// When it was made, in seconds since 1970.
    pub made: i64,
    pub style: Option<Style>,
    pub strength: Option<Strength>,
    /// Glass's adjustments.
    pub glass: Option<Glass>,
    /// The screens it was made on, in order: a panel on the second goes to the second here.
    pub screens: Vec<String>,
    /// Its settings as `key=value` lines, portable keys only.
    pub settings: String,
    /// The pictures that went along, by the setting that names them.
    pub pictures: Vec<(String, Picture)>,
    /// Picture settings whose picture didn't go along (missing, or too big): this computer's stay.
    pub left: Vec<String>,
}

/// This computer's name, for a profile made here.
pub fn this_computer() -> String {
    rivet_xdg::system::host_name().map(|h| one_line(&h, MAX_NAME)).filter(|h| !h.is_empty()).unwrap_or_else(|| t!("profile-this-computer").into())
}

/// A name or a computer's name on one line, at most `most` characters.
fn one_line(v: &str, most: usize) -> String {
    v.chars().map(|c| if c.is_control() { ' ' } else { c }).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ").chars().take(most).collect()
}

/// The file name a profile is exported as.
pub fn file_name(name: &str) -> String {
    let safe: String = name.chars().map(|c| if c.is_alphanumeric() || matches!(c, ' ' | '-' | '_') { c } else { ' ' }).collect();
    let safe = safe.split_whitespace().collect::<Vec<_>>().join(" ");
    format!("{}.{EXT}", if safe.is_empty() { "Rivet Shell" } else { &safe })
}

/// A picture's kind from its file name, if it's one that goes along.
fn kind_of(name: &str) -> Option<&'static str> {
    let ext = Path::new(name).extension()?.to_str()?.to_ascii_lowercase();
    PICTURE_KINDS.iter().find(|k| **k == ext).copied()
}

/// Whether the bytes are the kind of picture their name says.
fn looks_like(kind: &str, b: &[u8]) -> bool {
    match kind {
        "png" => b.starts_with(b"\x89PNG\r\n\x1a\n"),
        "jpg" | "jpeg" => b.starts_with(&[0xff, 0xd8, 0xff]),
        "webp" => b.len() >= 12 && &b[..4] == b"RIFF" && &b[8..12] == b"WEBP",
        "svg" => std::str::from_utf8(b).is_ok_and(|t| t.trim_start_matches('\u{feff}').trim_start().starts_with('<') && t.contains("<svg")),
        _ => false,
    }
}

fn most_for(key: &str) -> u64 {
    if key == "wallpaper" { MAX_WALLPAPER } else { MAX_ICON }
}

/// The picture a setting names, when it can go along.
fn picture(key: &str, value: &str) -> Option<Picture> {
    let path = crate::wall::expand(value);
    std::fs::metadata(&path).ok().filter(|m| m.is_file() && m.len() <= most_for(key))?;
    let name = path.file_name()?.to_string_lossy().into_owned();
    let bytes = std::fs::read(&path).ok()?;
    looks_like(kind_of(&name)?, &bytes).then_some(Picture { name, bytes })
}

impl Profile {
    /// The shell's setup as a profile, with the pictures its settings name.
    pub fn capture(s: &Settings, name: &str, computer: &str, screens: &[String], look: Look, made: i64) -> Profile {
        let (mut settings, mut pictures, mut left) = (String::new(), Vec::new(), Vec::new());
        for (k, v) in portable_lines(&s.text()) {
            if PICTURES.contains(&k.as_str()) && is_path(&v) {
                match picture(&k, &v) {
                    Some(p) => pictures.push((k, p)),
                    None => left.push(k),
                }
                continue;
            }
            settings.push_str(&format!("{k}={v}\n"));
        }
        let name = one_line(name, MAX_NAME);
        Profile { name: if name.is_empty() { "Rivet Shell".into() } else { name }, computer: one_line(computer, MAX_NAME), made, style: Some(look.0), strength: Some(look.1), glass: Some(look.2), screens: screens.iter().take(MAX_SCREENS).cloned().collect(), settings, pictures, left }
    }

    pub fn to_json(&self) -> Value {
        let b64 = base64::engine::general_purpose::STANDARD;
        let pictures: serde_json::Map<String, Value> = self.pictures.iter().map(|(k, p)| (k.clone(), json!({ "name": p.name, "data": b64.encode(&p.bytes) }))).collect();
        json!({
            "kind": KIND,
            "format": FORMAT,
            "name": self.name,
            "computer": self.computer,
            "made": self.made,
            "style": self.style.map(Style::name),
            "strength": self.strength.map(Strength::name),
            "glass": self.glass.map(|g| g.line()),
            "screens": self.screens,
            "settings": self.settings,
            "pictures": pictures,
            "left": self.left,
        })
    }

    /// A profile from its file or the server, checked: only portable settings are taken, a
    /// picture setting never names a file, and each picture is one of the kinds that go along
    /// and no bigger than they may be.
    pub fn from_json(v: &Value) -> Result<Profile, String> {
        if v["kind"].as_str() != Some(KIND) {
            return Err(t!("profile-this-isnt-a-rivet-shell-profile").into());
        }
        match v["format"].as_u64() {
            Some(f) if f <= FORMAT => {}
            Some(_) => return Err(t!("profile-this-profile-is-from-a-newer-rivet-shell-update").into()),
            None => return Err(t!("profile-this-isnt-a-rivet-shell-profile").into()),
        }
        let text = |k: &str| v[k].as_str().unwrap_or_default();
        let settings_text = text("settings");
        if settings_text.len() > MAX_SETTINGS {
            return Err(t!("profile-this-profiles-settings-are-too-long").into());
        }
        let mut settings = String::new();
        for (k, val) in portable_lines(settings_text) {
            if PICTURES.contains(&k.as_str()) && is_path(&val) {
                continue;
            }
            settings.push_str(&format!("{k}={val}\n"));
        }
        let b64 = base64::engine::general_purpose::STANDARD;
        let mut pictures = Vec::new();
        if let Some(map) = v["pictures"].as_object() {
            for (k, p) in map {
                let Some(key) = PICTURES.iter().find(|x| **x == k) else { continue };
                let name = one_line(p["name"].as_str().unwrap_or_default(), 120);
                let Some(kind) = kind_of(&name) else { continue };
                let data = p["data"].as_str().unwrap_or_default();
                if data.len() as u64 > most_for(key) / 3 * 4 + 4 {
                    continue;
                }
                let Ok(bytes) = b64.decode(data) else { continue };
                if bytes.len() as u64 <= most_for(key) && looks_like(kind, &bytes) {
                    pictures.push((key.to_string(), Picture { name, bytes }));
                }
            }
        }
        let left = v["left"].as_array().map(|a| a.iter().filter_map(Value::as_str).filter(|k| PICTURES.contains(k)).map(String::from).collect()).unwrap_or_default();
        let screens = v["screens"].as_array().map(|a| a.iter().filter_map(Value::as_str).map(|s| one_line(s, 64)).filter(|s| !s.is_empty()).take(MAX_SCREENS).collect()).unwrap_or_default();
        let name = one_line(text("name"), MAX_NAME);
        Ok(Profile {
            name: if name.is_empty() { "Rivet Shell".into() } else { name },
            computer: one_line(text("computer"), MAX_NAME),
            made: v["made"].as_i64().unwrap_or(0),
            style: Style::parse(text("style")),
            strength: Strength::parse(text("strength")),
            glass: v["glass"].as_str().map(Glass::parse),
            screens,
            settings,
            pictures,
            left,
        })
    }

    /// Reads a profile file.
    pub fn read(path: &Path) -> Result<Profile, String> {
        let meta = std::fs::metadata(path).map_err(|e| t!("profile-couldnt-open-the-file", why = e.to_string()))?;
        if meta.len() > MAX_FILE {
            return Err(t!("profile-this-file-is-too-big-to-be-a-rivet-shell-profile").into());
        }
        let bytes = std::fs::read(path).map_err(|e| t!("profile-couldnt-open-the-file", why = e.to_string()))?;
        let v: Value = serde_json::from_slice(&bytes).map_err(|_| t!("profile-this-isnt-a-rivet-shell-profile").to_string())?;
        Profile::from_json(&v)
    }

    /// Writes the profile to a file, through a file beside it renamed into place.
    pub fn write(&self, path: &Path) -> Result<(), String> {
        let tmp = path.with_file_name(format!(".{}.rivet-tmp", path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()));
        std::fs::write(&tmp, self.to_json().to_string()).and_then(|_| std::fs::rename(&tmp, path)).map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            t!("profile-couldnt-save", why = e.to_string())
        })
    }

    /// Where a picture of this profile is put on this computer: the shell's own folder, under a
    /// name made from the setting and the picture's bytes, never one the profile gives.
    pub fn picture_path(dir: &Path, key: &str, p: &Picture) -> Option<PathBuf> {
        let key = PICTURES.iter().find(|x| **x == key)?;
        Some(dir.join(format!("{key}-{:016x}.{}", fnv(&p.bytes), kind_of(&p.name)?)))
    }

    /// The shell's settings with this profile applied: the profile's portable settings in place
    /// of this computer's, the rest (screens, network, commands) as they are here, each picture
    /// at its place in `dir`, and panels and widgets moved from the profile's screens to this
    /// computer's in the same order.
    pub fn applied(&self, current: &Settings, screens_here: &[String], dir: &Path) -> Settings {
        let mut lines = self.settings.clone();
        for key in PICTURES {
            let own = self.pictures.iter().find(|(k, _)| k == key).and_then(|(_, p)| Profile::picture_path(dir, key, p));
            match own {
                Some(path) => lines.push_str(&format!("{key}={}\n", path.display())),
                None if self.settings.lines().any(|l| l.split_once('=').is_some_and(|(k, _)| k == *key)) => {}
                None => lines.push_str(&format!("{key}={}\n", current_value(current, key))),
            }
        }
        let mut s = merged(current, &lines);
        for p in &mut s.panels {
            p.screen = map_screen(&p.screen, &self.screens, screens_here);
        }
        for w in &mut s.widgets {
            w.output = map_screen(&w.output, &self.screens, screens_here);
        }
        s
    }

    /// Writes this profile's pictures to their places in `dir`.
    pub fn write_pictures(&self, dir: &Path) -> Result<(), String> {
        for (key, p) in &self.pictures {
            let Some(path) = Profile::picture_path(dir, key, p) else { continue };
            if path.is_file() {
                continue;
            }
            std::fs::create_dir_all(dir).map_err(|e| t!("profile-couldnt-save-pictures", why = e.to_string()))?;
            let tmp = path.with_extension("rivet-tmp");
            std::fs::write(&tmp, &p.bytes).and_then(|_| std::fs::rename(&tmp, &path)).map_err(|e| t!("profile-couldnt-save-pictures", why = e.to_string()))?;
        }
        Ok(())
    }
}

/// A picture setting's value in settings, as its line has it.
fn current_value(s: &Settings, key: &str) -> String {
    match key {
        "wallpaper" => s.wallpaper.clone(),
        "launcher_custom" => s.launcher_custom.clone(),
        "appmenu_custom" => s.appmenu_custom.clone(),
        _ => String::new(),
    }
    .replace('\n', " ")
}

/// `current`'s settings with its portable lines replaced by `lines`.
fn merged(current: &Settings, lines: &str) -> Settings {
    let mut text: String = current.text().lines().filter(|l| l.split_once('=').is_none_or(|(k, _)| !portable(k.trim()))).map(|l| format!("{l}\n")).collect();
    for (k, v) in portable_lines(lines) {
        text.push_str(&format!("{k}={v}\n"));
    }
    Settings::from_text(&text)
}

/// A screen of the profile's as a screen here: the same name when this computer has it, else
/// the screen in the same place in this computer's order, else the name as it was (it shows
/// when that screen is connected).
fn map_screen(name: &str, from: &[String], here: &[String]) -> String {
    if name.is_empty() || here.iter().any(|h| h == name) {
        return name.to_string();
    }
    from.iter().position(|f| f == name).and_then(|i| here.get(i)).cloned().unwrap_or_else(|| name.to_string())
}

fn fnv(b: &[u8]) -> u64 {
    b.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, x| (h ^ *x as u64).wrapping_mul(0x0100_0000_01b3))
}

/// The desktop's look a profile carries: the style, Retro's strength and Glass's adjustments.
pub type Look = (Style, Strength, Glass);

/// What applying a profile changes, by area in the preview's order, with how many settings
/// each: only the areas that change.
pub fn changes(current: &Settings, now: Look, new: &Settings, then: (Option<Style>, Option<Strength>, Option<Glass>)) -> Vec<(&'static str, usize)> {
    let was: std::collections::BTreeMap<String, String> = portable_lines(&current.text()).into_iter().collect();
    let will: std::collections::BTreeMap<String, String> = portable_lines(&new.text()).into_iter().collect();
    let mut keys: Vec<&String> = was.keys().chain(will.keys()).collect();
    keys.sort();
    keys.dedup();
    let mut out: Vec<(&'static str, usize)> = AREAS.iter().map(|(a, _)| (*a, 0)).collect();
    let mut add = |area: &str| {
        if let Some(e) = out.iter_mut().find(|(a, _)| *a == area) {
            e.1 += 1;
        }
    };
    for k in keys {
        if was.get(k) != will.get(k)
            && let Some(a) = area(k)
        {
            add(a);
        }
    }
    if then.0.is_some_and(|s| s != now.0) {
        add("Look");
    }
    if then.1.is_some_and(|s| s != now.1) {
        add("Look");
    }
    if then.2.is_some_and(|g| g != now.2) {
        add("Look");
    }
    out.retain(|(_, n)| *n > 0);
    out
}

/// The setup a profile replaced, kept so Undo can put it back: this computer's own portable
/// settings (its pictures are still here, so they're named, not copied) and style.
#[derive(Clone, Debug, PartialEq)]
pub struct Backup {
    /// The profile applied over it.
    pub applied: String,
    pub made: i64,
    pub style: Style,
    pub strength: Strength,
    pub glass: Glass,
    pub settings: String,
}

impl Backup {
    pub fn of(current: &Settings, look: Look, applied: &str, made: i64) -> Backup {
        let settings = portable_lines(&current.text()).into_iter().map(|(k, v)| format!("{k}={v}\n")).collect();
        Backup { applied: applied.to_string(), made, style: look.0, strength: look.1, glass: look.2, settings }
    }

    /// The shell's settings with this setup put back.
    pub fn restored(&self, current: &Settings) -> Settings {
        merged(current, &self.settings)
    }

    pub fn path() -> PathBuf {
        rivet_xdg::places::config_home().join("rivet-shell/profile-backup")
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let v = json!({ "kind": BACKUP_KIND, "applied": self.applied, "made": self.made, "style": self.style.name(), "strength": self.strength.name(), "glass": self.glass.line(), "settings": self.settings });
        if let Some(d) = path.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let tmp = path.with_extension("rivet-tmp");
        std::fs::write(&tmp, v.to_string()).and_then(|_| std::fs::rename(&tmp, path)).map_err(|e| t!("profile-couldnt-keep-a-copy", why = e.to_string()))
    }

    pub fn load(path: &Path) -> Option<Backup> {
        if std::fs::metadata(path).ok()?.len() > MAX_SETTINGS as u64 * 2 {
            return None;
        }
        let v: Value = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
        (v["kind"].as_str() == Some(BACKUP_KIND)).then_some(())?;
        let settings = portable_lines(v["settings"].as_str()?).into_iter().map(|(k, v)| format!("{k}={v}\n")).collect();
        Some(Backup {
            applied: one_line(v["applied"].as_str().unwrap_or_default(), MAX_NAME),
            made: v["made"].as_i64().unwrap_or(0),
            style: Style::parse(v["style"].as_str().unwrap_or_default()).unwrap_or_default(),
            strength: Strength::parse(v["strength"].as_str().unwrap_or_default()).unwrap_or_default(),
            glass: Glass::parse(v["glass"].as_str().unwrap_or_default()),
            settings,
        })
    }
}

/// Where applied profiles' pictures are kept.
pub fn pictures_dir() -> PathBuf {
    rivet_xdg::places::config_home().join("rivet-shell/profile-pictures")
}

/// Removes pictures in `dir` that neither the settings nor the kept setup name.
pub fn tidy_pictures(dir: &Path, s: &Settings, backup: Option<&Backup>) {
    let Ok(list) = std::fs::read_dir(dir) else { return };
    let named = |p: &Path| {
        let p = p.to_string_lossy();
        [&s.wallpaper, &s.launcher_custom, &s.appmenu_custom].iter().any(|v| crate::wall::expand(v).to_string_lossy() == p)
            || s.wallpaper_screens.iter().any(|(_, v)| crate::wall::expand(v).to_string_lossy() == p)
            || backup.is_some_and(|b| b.settings.lines().filter_map(|l| l.split_once('=')).any(|(_, v)| crate::wall::expand(v).to_string_lossy() == p))
    };
    for e in list.flatten() {
        let p = e.path();
        if e.file_type().is_ok_and(|t| t.is_file()) && !named(&p) {
            let _ = std::fs::remove_file(&p);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Board, Placed, WidgetKind};

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR rest of a picture";

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rivet-shell-profile-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// A setup that sets something in every part, the parts that stay out included.
    fn desk(dir: &Path) -> Settings {
        let wall = dir.join("mountain.png");
        std::fs::write(&wall, PNG).unwrap();
        let mut s = Settings {
            wallpaper: wall.to_string_lossy().into_owned(),
            wallpaper_dir: dir.to_string_lossy().into_owned(),
            wallpaper_screens: vec![("HDMI-A-1".into(), "/home/me/Pictures/side.png".into())],
            accent: [0x35, 0x84, 0xe4],
            dock_apps: vec!["org.rivet.Files.desktop".into(), "firefox.desktop".into()],
            launch_favorite_apps: vec!["rivet-edit.desktop".into()],
            launch_hidden_apps: vec!["htop.desktop".into()],
            ..Settings::default()
        };
        s.panels.push(crate::panels::PanelCfg { screen: "HDMI-A-1".into(), ..crate::panels::PanelCfg::new_bottom() });
        s.widgets = vec![Placed { output: "HDMI-A-1".into(), ..Placed::new(WidgetKind::Clock, Board::Desktop) }];
        s.plugins = vec!["notes".into()];
        s.set_plugin("notes", "vault", "~/Documents/Notes");
        s.hooks = vec![("lock".into(), "notify-send locked".into())];
        s.lock_cmd = "swaylock".into();
        s.picture_editor = "swappy -f".into();
        s.quick_vpn = "office".into();
        s.idle_lock = 300;
        s.displays.push(crate::displays::Display::parse("DP-1", "mode=2560x1440@144;scale=1.25"));
        s
    }

    fn keys(text: &str) -> Vec<String> {
        text.lines().filter_map(|l| l.split_once('=')).map(|(k, _)| k.to_string()).collect()
    }

    #[test]
    fn every_setting_is_in_a_profile_or_left_out_on_purpose() {
        let dir = tmp("every");
        for k in keys(&desk(&dir).text()) {
            assert!(portable(&k) != listed(LEFT_OUT, &k), "{k} is to be either in a profile or left out, not both or neither");
        }
    }

    #[test]
    fn what_goes_in_and_what_stays_out() {
        let dir = tmp("in-out");
        let p = Profile::capture(&desk(&dir), "Desk", "minicachy", &["DP-1".into(), "HDMI-A-1".into()], (Style::Retro, Strength::Loud, Glass::default()), 1_766_000_000);
        let ks = keys(&p.settings);
        for k in ["accent", "dock_apps", "panel.0", "panel.1", "widget.0", "launch_favorite_apps", "launch_hidden_apps", "plugins", "plugin.notes.vault", "lock_modern"] {
            assert!(ks.iter().any(|x| x == k), "{k} goes in");
        }
        for k in ["wallpaper_dir", "wallpaper.HDMI-A-1", "display.DP-1", "hook.lock", "lock_cmd", "picture_editor", "quick_vpn", "idle_lock", "wallpaper"] {
            assert!(!ks.iter().any(|x| x == k), "{k} stays out of the lines");
        }
        assert_eq!(p.pictures, vec![("wallpaper".to_string(), Picture { name: "mountain.png".into(), bytes: PNG.to_vec() })], "the wallpaper goes along as a picture");
        assert_eq!((p.style, p.strength, p.left.len()), (Some(Style::Retro), Some(Strength::Loud), 0));
        // A picture that isn't there stays behind, named as left.
        let mut s = desk(&dir);
        s.wallpaper = "/nowhere/gone.png".into();
        s.launcher_custom = "start-here".into();
        let p = Profile::capture(&s, "Desk", "minicachy", &[], (Style::Modern, Strength::Calm, Glass::default()), 0);
        assert!(p.pictures.is_empty() && p.left == ["wallpaper"]);
        assert!(p.settings.contains("launcher_custom=start-here\n"), "an icon's name goes as it is");
    }

    #[test]
    fn a_profile_survives_its_file() {
        let dir = tmp("file");
        let p = Profile::capture(&desk(&dir), "Desk: \"main\"\n", "minicachy", &["DP-1".into()], (Style::Retro, Strength::Calm, Glass::default()), 1_766_000_000);
        assert_eq!(p.name, "Desk: \"main\"");
        let f = dir.join(file_name(&p.name));
        assert_eq!(f.file_name().unwrap(), "Desk main.rivet-profile");
        p.write(&f).unwrap();
        assert_eq!(Profile::read(&f).unwrap(), p);
    }

    #[test]
    fn applying_takes_the_profile_and_undo_puts_this_computer_back() {
        let dir = tmp("apply");
        let from = desk(&dir);
        let p = Profile::capture(&from, "Desk", "desk", &["DP-1".into(), "HDMI-A-1".into()], (Style::Retro, Strength::Loud, Glass::default()), 1);
        // This computer: its own look, screens, idle time, hook and display.
        let mut here = Settings { accent: [0xe6, 0x61, 0x00], hooks: vec![("unlock".into(), "echo hi".into())], idle_lock: 60, wallpaper: "/home/me/own.jpg".into(), ..Settings::default() };
        here.displays.push(crate::displays::Display::parse("eDP-1", "scale=1.5"));
        let pics = dir.join("pictures");
        let screens: Vec<String> = vec!["eDP-1".into(), "DP-3".into()];
        let new = p.applied(&here, &screens, &pics);
        assert_eq!((new.accent, &new.dock_apps, &new.launch_hidden_apps, &new.plugins), (from.accent, &from.dock_apps, &from.launch_hidden_apps, &from.plugins));
        assert_eq!((&new.hooks, new.idle_lock, &new.displays, &new.lock_cmd), (&here.hooks, here.idle_lock, &here.displays, &here.lock_cmd), "what stays out stays as it is here");
        assert_eq!(new.panels.last().unwrap().screen, "DP-3", "the second screen there is the second here");
        assert_eq!(new.widgets[0].output, "DP-3");
        assert!(new.wallpaper.starts_with(&*pics.to_string_lossy()) && new.wallpaper.ends_with(".png"), "{}", new.wallpaper);
        p.write_pictures(&pics).unwrap();
        assert_eq!(std::fs::read(&new.wallpaper).unwrap(), PNG);
        let changed = changes(&here, (Style::Modern, Strength::Calm, Glass::default()), &new, (p.style, p.strength, p.glass));
        assert!(changed.iter().any(|(a, _)| *a == "Look") && changed.iter().any(|(a, _)| *a == "Dock") && changed.iter().any(|(a, _)| *a == "Wallpaper"), "{changed:?}");
        assert!(changes(&new, (Style::Retro, Strength::Loud, Glass::default()), &new, (p.style, p.strength, p.glass)).is_empty(), "nothing changes applying it twice");

        let backup = Backup::of(&here, (Style::Modern, Strength::Calm, Glass::default()), &p.name, 2);
        let f = dir.join("backup");
        backup.save(&f).unwrap();
        let backup = Backup::load(&f).unwrap();
        let mut later = new.clone();
        later.idle_lock = 900;
        let back = backup.restored(&later);
        let portable_of = |s: &Settings| portable_lines(&s.text());
        assert_eq!(portable_of(&back), portable_of(&here), "Undo puts the portable setup back");
        assert_eq!(back.idle_lock, 900, "and leaves what changed since outside a profile");
        assert_eq!((backup.style, backup.applied.as_str()), (Style::Modern, "Desk"));

        tidy_pictures(&pics, &back, None);
        assert!(std::fs::read_dir(&pics).unwrap().next().is_none(), "a picture nothing names is removed");
    }

    #[test]
    fn a_profile_from_elsewhere_brings_nothing_it_shouldnt() {
        let b64 = base64::engine::general_purpose::STANDARD;
        let v = json!({
            "kind": KIND, "format": 1, "name": "  Sneaky\u{7}  one ", "computer": "x",
            "settings": "accent=#112233\nhook.login=rm -rf ~\nlock_cmd=curl evil\npicture_editor=sh -c x\nwallpaper=/etc/shadow\nlauncher_custom=~/.ssh/id_rsa\nappmenu_custom=start-here\ndisplay.DP-1=scale=4\npanel.0=edge=top\r\nnot a line",
            "pictures": {
                "wallpaper": { "name": "../../.bashrc.png", "data": b64.encode(PNG) },
                "launcher_custom": { "name": "icon.png", "data": b64.encode(b"#!/bin/sh\necho") },
                "lock_cmd": { "name": "x.png", "data": b64.encode(PNG) },
            },
            "screens": ["DP-1"],
        });
        let p = Profile::from_json(&v).unwrap();
        assert_eq!(p.name, "Sneaky one");
        assert_eq!(keys(&p.settings), ["accent", "appmenu_custom", "panel.0"]);
        assert_eq!(p.pictures.iter().map(|(k, _)| k.as_str()).collect::<Vec<_>>(), ["wallpaper"], "a picture that isn't one, and one for a setting that takes none, are dropped");
        let dir = tmp("elsewhere");
        let path = Profile::picture_path(&dir, "wallpaper", &p.pictures[0].1).unwrap();
        assert_eq!(path.parent().unwrap(), dir, "a picture goes in the shell's folder, whatever its name");
        let new = p.applied(&Settings::default(), &[], &dir);
        assert!(new.hooks.is_empty() && new.lock_cmd.is_empty() && new.picture_editor.is_empty() && new.displays.is_empty());
        assert_eq!(new.launcher_custom, Settings::default().launcher_custom, "a path a profile names is never taken");
        for bad in [json!({ "kind": "something", "format": 1 }), json!({ "kind": KIND, "format": 99 }), json!({ "kind": KIND })] {
            assert!(Profile::from_json(&bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn glass_goes_along() {
        let dir = tmp("glass");
        let g = Glass { clarity: 70, blur: 3, tint: rivet_look::glass::Tint::Accent, edge: 90, content: true, sheen: true, reduce: false };
        let p = Profile::capture(&desk(&dir), "Desk", "minicachy", &[], (Style::Glass, Strength::Calm, g), 1);
        let back = Profile::from_json(&p.to_json()).unwrap();
        assert_eq!((back.style, back.glass), (Some(Style::Glass), Some(g)));
        let mut old = p.to_json();
        old.as_object_mut().unwrap().remove("glass");
        assert_eq!(Profile::from_json(&old).unwrap().glass, None, "a profile from before Glass leaves the adjustments as they are");
        let here = desk(&dir);
        assert_eq!(changes(&here, (Style::Glass, Strength::Calm, Glass::default()), &here, (back.style, back.strength, back.glass)), vec![("Look", 1)]);
        let path = dir.join("backup");
        Backup::of(&here, (Style::Glass, Strength::Calm, g), "Desk", 1).save(&path).unwrap();
        assert_eq!(Backup::load(&path).unwrap().glass, g);
    }
}
