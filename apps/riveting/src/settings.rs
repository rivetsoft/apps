//! Riveting's settings, in `~/.config/riveting/settings` as plain `key=value` lines.
//! Lines this build doesn't know are kept as they are and written back, so a newer file loses
//! nothing here. No token is ever written here.
//!
//! The Rivets, the conversations and the board are Riveting's data, in `~/.local/share/riveting`,
//! kept by `rivet_team::store` in the same kind of lines, so a server can keep each person's in a
//! folder of their own. Rivets saved here by earlier builds are read once and move there on the
//! next save. Checks (screenshot runs) never save.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use rivet_look::theme::Mode;

use rivet_team::store::{Old, field, parse_line, parse_rivet, parse_task};

use crate::desk::Desk;
use crate::memory::Memories;
use crate::profile::Profile;
use crate::providers::{self, Pick, Providers};

pub static NO_SAVE: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub theme: Mode,
    pub accent: [u8; 3],
    pub follow_desktop_colors: bool,
    /// Modern or Retro of its own (None follows the desktop's).
    pub style: Option<rivet_look::style::Style>,
    pub text_size: f32,
    /// Replies appear as they're written. Off, each appears once it's finished.
    pub stream_replies: bool,
    /// A notification when a card on the board turns late.
    pub late_notes: bool,
    /// Your messages in a Rivet's chat take that Rivet's color instead of the accent.
    pub rivet_bubbles: bool,
    /// The sidebar of Rivets and rooms shows, at the left.
    pub show_sidebar: bool,
    /// The open Rivet's details show, at the right, in a window wide enough for them.
    pub show_details: bool,
    /// The menu bar shows in the window, in place of the menu button.
    pub show_menubar: bool,
    /// The default provider and model, each provider's default model, and providers turned off.
    pub providers: Providers,
    /// You: your name, what the Rivets call you, and your color.
    pub profile: Profile,
    pub desk: Desk,
    /// Lines this build doesn't know, kept in order.
    pub other: Vec<String>,
    /// The room a build before chats had, by id, when this load made it into a room of its own.
    /// Its memory moves with it.
    pub migrated: Option<String>,
    /// The Rivets run on the paired Burrow Bubble server, and the window shows them from there.
    pub on_cloud: bool,
    /// The models at the top of the model picker, as `provider:model`, in the order they were added.
    pub favorite_models: Vec<String>,
    /// Each action's keys, with the person's changes (`keys.ID=` lines).
    pub keys: rivet_look::keys::Keymap,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            theme: Mode::System,
            accent: [0xd5, 0x3f, 0x8c],
            follow_desktop_colors: true,
            style: None,
            text_size: 0.0,
            stream_replies: true,
            late_notes: true,
            rivet_bubbles: false,
            show_sidebar: true,
            show_details: true,
            show_menubar: false,
            providers: Providers::default(),
            profile: Profile::default(),
            desk: Desk::empty(),
            other: Vec::new(),
            migrated: None,
            on_cloud: false,
            favorite_models: Vec::new(),
            keys: rivet_look::keys::Keymap::new(crate::keys::ALL),
        }
    }
}

/// The keys this build reads and writes itself, besides each provider's model lines.
const KEYS: &[&str] = &["theme", "accent", "rivets_run", "follow_desktop_colors", "style", "text_size", "stream_replies", "late_notes", "bubbles", "show_sidebar", "show_details", rivet_menu::bar::KEY, "default_model", "favorite_models", "providers_off", "name", "call_me", "color"];

/// Whether a line is an action's keys this build reads and writes itself (`keys.ID=`, which
/// parse); others stay in the file as they are.
fn own_keys(k: &str, v: &str) -> bool {
    k.strip_prefix("keys.").is_some_and(|id| crate::keys::ALL.iter().any(|a| a.id == id)) && rivet_look::keys::parse_list(v).is_ok()
}

/// Keys an earlier build wrote that this one moves elsewhere or leaves out when it has nothing to
/// say, so a save takes them out of the file.
fn dropped() -> Vec<String> {
    let mut keys: Vec<String> = ["room", "rivet", "line", "task", "favorite_models"].map(str::to_string).to_vec();
    for p in providers::ALL {
        let id = providers::id(p);
        keys.extend([format!("model_{id}"), format!("models_off_{id}"), format!("models_on_{id}")]);
    }
    keys
}

pub fn path() -> PathBuf {
    rivet_xdg::places::config_home().join("riveting/settings")
}

/// The folder the conversations and the board are kept in.
pub fn data_dir() -> PathBuf {
    rivet_xdg::places::data_home().join("riveting")
}

/// What the window last read from Burrow Bubble, in the same files as the data folder, so the
/// Rivets show while the server can't be reached.
pub fn cloud_cache() -> PathBuf {
    rivet_xdg::places::cache_home().join("riveting/cloud")
}

/// The person's memories: `memory` in Riveting's data folder.
pub fn memories() -> Memories {
    Memories::at(data_dir().join("memory"))
}

impl Settings {
    /// The settings, then the Rivets from the data folder, or from the read cache when they run
    /// on Burrow Bubble.
    pub fn load() -> Settings {
        let text = std::fs::read_to_string(path()).unwrap_or_default();
        let (mut s, old) = Settings::parse_old(&text);
        let folder = s.data_folder();
        s.migrated = rivet_team::store::read_data(&mut s.desk, old, &folder);
        s
    }

    /// Where the Rivets shown are kept: the data folder, or the read cache on Burrow Bubble.
    pub fn data_folder(&self) -> PathBuf {
        if self.on_cloud { cloud_cache() } else { data_dir() }
    }

    /// The settings file, then the conversations and the board from the data folder. A data
    /// folder from before chats is read as it was and becomes one room.
    #[cfg(test)]
    pub fn read(path: &Path, data: &Path) -> Settings {
        let text = std::fs::read_to_string(path).unwrap_or_default();
        let (mut s, old) = Settings::parse_old(&text);
        s.migrated = rivet_team::store::read_data(&mut s.desk, old, data);
        s
    }

    #[cfg(test)]
    pub fn parse(text: &str) -> Settings {
        Settings::parse_old(text).0
    }

    fn parse_old(text: &str) -> (Settings, Old) {
        let f = rivet_xdg::settings::Settings::parse(text);
        let mut s = Settings::default();
        let mut old = Old::default();
        let color = |v: Option<&str>| v.and_then(|v| v.strip_prefix('#')).filter(|h| h.len() == 6).and_then(|h| u32::from_str_radix(h, 16).ok()).map(|n| [(n >> 16) as u8, (n >> 8) as u8, n as u8]);
        s.theme = match f.get("theme") {
            Some("light") => Mode::Light,
            Some("dark") => Mode::Dark,
            _ => Mode::System,
        };
        s.accent = color(f.get("accent")).unwrap_or(s.accent);
        s.on_cloud = f.get("rivets_run") == Some("cloud");
        s.follow_desktop_colors = f.get("follow_desktop_colors").is_none_or(|v| v == "true");
        s.style = f.get("style").and_then(rivet_look::style::parse_override);
        s.text_size = f.get("text_size").map(|v| v.parse::<f32>().unwrap_or(0.0).clamp(0.0, 24.0)).unwrap_or(0.0);
        s.stream_replies = f.get("stream_replies") != Some("false");
        s.late_notes = f.get("late_notes") != Some("false");
        s.rivet_bubbles = f.get("bubbles") == Some("rivet");
        s.show_sidebar = f.get("show_sidebar") != Some("false");
        s.show_details = f.get("show_details") != Some("false");
        s.show_menubar = rivet_menu::bar::shown(f.get(rivet_menu::bar::KEY), "riveting");
        if let Some(v) = f.get("default_model") {
            s.providers.default = Pick::parse(v).map(|p| p.setting()).unwrap_or_default();
        }
        if let Some(v) = f.get("favorite_models") {
            s.favorite_models = v.split(',').map(str::trim).filter(|x| !x.is_empty()).map(str::to_string).collect();
        }
        if let Some(v) = f.get("providers_off") {
            s.providers.off = v.split(',').map(str::trim).filter(|x| providers::ALL.iter().any(|p| providers::id(*p) == *x)).map(str::to_string).collect();
        }
        let mut model_keys = Vec::new();
        for p in providers::ALL {
            let id = providers::id(p);
            for k in [format!("models_off_{id}"), format!("models_on_{id}")] {
                if let Some(v) = f.get(&k)
                    && s.providers.read_model_line(&k, v)
                {
                    model_keys.push(k);
                }
            }
            let k = format!("model_{id}");
            if let Some(v) = f.get(&k) {
                if !v.is_empty() {
                    s.providers.models.insert(id.to_string(), v.to_string());
                }
                model_keys.push(k);
            }
        }
        s.profile.name = f.text_or("name", &s.profile.name);
        s.profile.call_me = f.text_or("call_me", &s.profile.call_me);
        s.profile.color = color(f.get("color")).unwrap_or(s.profile.color);
        s.keys = rivet_look::keys::Keymap::load(crate::keys::ALL, &f);
        // The first builds kept the room, its Rivets, lines and cards in this file, one line each.
        old.room = f.all("room").last().map(str::to_string);
        for v in f.all("rivet") {
            if let Some((r, lead)) = parse_rivet(v) {
                if lead {
                    old.lead = Some(r.id.clone());
                }
                s.desk.rivets.push(r);
            }
        }
        old.lines.extend(f.all("line").filter_map(parse_line));
        old.tasks.extend(f.all("task").filter_map(parse_task));
        // Lines this build doesn't read are written back: comments, then unknown keys.
        s.other.extend(text.lines().filter(|l| l.trim_start().starts_with('#')).map(str::to_string));
        for (k, v) in f.lines() {
            let known = match k {
                "room" => true,
                "rivet" => parse_rivet(v).is_some(),
                "line" => parse_line(v).is_some(),
                "task" => parse_task(v).is_some(),
                _ => KEYS.contains(&k) || model_keys.iter().any(|m| m == k) || own_keys(k, v),
            };
            if !known {
                s.other.push(format!("{k}={v}"));
            }
        }
        (s, old)
    }

    pub fn text(&self) -> String {
        let theme = match self.theme {
            Mode::System => "system",
            Mode::Light => "light",
            Mode::Dark => "dark",
        };
        let [r, g, b] = self.accent;
        let mut out = format!(
            "theme={theme}\naccent=#{r:02x}{g:02x}{b:02x}\nfollow_desktop_colors={}\nstyle={}\ntext_size={}\nstream_replies={}\ndefault_model={}\n",
            self.follow_desktop_colors,
            rivet_look::style::override_name(self.style),
            self.text_size,
            self.stream_replies,
            field(&self.providers.default),
        );
        out.push_str(&format!("late_notes={}\n", self.late_notes));
        out.push_str(&format!("bubbles={}\n", if self.rivet_bubbles { "rivet" } else { "accent" }));
        out.push_str(&format!("show_sidebar={}\nshow_details={}\n", self.show_sidebar, self.show_details));
        out.push_str(&format!("{}={}\n", rivet_menu::bar::KEY, self.show_menubar));
        out.push_str(&format!("rivets_run={}\n", if self.on_cloud { "cloud" } else { "here" }));
        out.push_str(&format!("providers_off={}\n", self.providers.off.iter().cloned().collect::<Vec<_>>().join(",")));
        for (id, model) in &self.providers.models {
            out.push_str(&format!("model_{id}={}\n", field(model)));
        }
        out.push_str(&self.providers.model_lines());
        if !self.favorite_models.is_empty() {
            out.push_str(&format!("favorite_models={}\n", self.favorite_models.join(",")));
        }
        let [r, g, b] = self.profile.color;
        out.push_str(&format!("name={}\ncall_me={}\ncolor=#{r:02x}{g:02x}{b:02x}\n", field(&self.profile.name), field(&self.profile.call_me)));
        for a in crate::keys::ALL.iter().filter(|a| self.keys.changed(a)) {
            out.push_str(&format!("{}={}\n", rivet_look::keys::setting(a.id), self.keys.text(a)));
        }
        for line in &self.other {
            out.push_str(line);
            out.push('\n');
        }
        out
    }

    pub fn save(&self) -> Result<(), String> {
        if NO_SAVE.load(Ordering::Relaxed) {
            return Ok(());
        }
        self.write(&path(), &self.data_folder())
    }

    pub fn write(&self, path: &Path, data: &Path) -> Result<(), String> {
        rivet_team::store::write_data(&self.desk, data).map_err(|e| failed("Couldn't save the Rivets and conversations. Check that your Riveting data folder can be written to.", data, &e))?;
        let mut file = rivet_xdg::settings::Settings::read(path);
        for k in dropped() {
            file.remove(&k);
        }
        file.update(&self.text());
        file.write(path).map_err(|e| failed("Couldn't save the changes. Check that your settings folder can be written to.", path.parent().unwrap_or(path), &e))
    }
}

/// A save that failed: the whole error goes to the log, and the message ends with what failed,
/// the file named from the folder it's in, so a report says which file and why.
fn failed(what: &str, folder: &Path, e: &std::io::Error) -> String {
    eprintln!("Riveting: {what} {e}");
    let detail = e.to_string();
    let prefix = format!("{}/", folder.display());
    format!("{what} ({})", detail.strip_prefix(&prefix).unwrap_or(&detail))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desk::NewRivet;
    use crate::desk::{Conv, Line, LineState, Replies, TaskState};

    #[test]
    fn a_failed_save_says_which_file_and_why() {
        let data = std::env::temp_dir().join(format!("riveting-failed-save-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&data);
        std::fs::create_dir_all(&data).unwrap();
        std::fs::write(data.join("chats"), "a file where the folder goes").unwrap();
        let s = Settings { desk: Desk::sample(), ..Default::default() };
        let e = s.write(&data.join("settings"), &data).unwrap_err();
        assert!(e.starts_with("Couldn't save the Rivets and conversations. Check that your Riveting data folder can be written to. (chats: "), "{e}");
        let _ = std::fs::remove_dir_all(&data);
    }

    #[test]
    fn changed_keys_are_written_once_and_read_back() {
        let mut s = Settings::parse("keys.sidebar=Ctrl+B\nkeys.unknown=Ctrl+J\n");
        assert_eq!(s.keys.text(&crate::keys::SIDEBAR), "Ctrl+B");
        s.keys.set(&crate::keys::NEW_ROOM, Vec::new());
        let text = s.text();
        assert_eq!(text.matches("keys.sidebar=Ctrl+B").count(), 1);
        assert!(text.contains("keys.new_room=\n"));
        assert!(text.contains("keys.unknown=Ctrl+J"));
        let back = Settings::parse(&text);
        assert_eq!(back.keys.text(&crate::keys::NEW_ROOM), "");
        assert_eq!(back.keys.text(&crate::keys::ADD_RIVET), "Ctrl+N");
    }

    fn scratch(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("riveting-settings-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn rivets_and_every_conversation_round_trip() {
        let mut s = Settings { theme: Mode::Dark, style: Some(rivet_look::style::Style::Retro), ..Settings::default() };
        s.providers.default = "grok".into();
        s.providers.off.insert("codex".into());
        s.providers.models.insert("claude".into(), "haiku".into());
        s.providers.set_model_on(rivet_engine::Protocol::Claude, "claude-opus-5-5", false).unwrap();
        s.favorite_models = vec!["claude:claude-opus-5-5".into(), "grok:grok-4.7".into()];
        s.profile.name = "Jordan Lee".into();
        s.profile.call_me = "Jordan".into();
        s.stream_replies = false;
        s.late_notes = false;
        s.rivet_bubbles = true;
        s.show_sidebar = false;
        s.show_details = false;
        s.desk = Desk::sample();
        let id = s.desk.add(NewRivet { name: "Ada Lane".into(), title: "Invites".into(), soul: "Keep it short.".into(), model: "left unused".into() }).unwrap();
        s.desk.archive(&id);
        s.desk.edit(&id, crate::desk::Edit { name: "Ada Lane".into(), title: "Invites".into(), soul: "Keep it short.".into(), model: "left unused".into(), replies: Replies::Stream }).unwrap();
        s.desk.push(&Conv::Chat(id.clone()), Line { at: 1_800_000_000, ..Line::said("Ada Lane", "Hi") });
        s.desk.push(&Conv::Chat(id.clone()), Line { reasoning: "First,\nthen".into(), ..Line::said("Ada Lane", "Two things:\n\n- one\n- two\n\n```\nlet x = 1;\n```") });
        s.desk.push(&Conv::Room("sams-birthday".into()), Line::note("Paused: the Rivets went back and forth 6 times. Write to the room to carry on."));
        let dir = scratch("trip");
        let (file, data) = (dir.join("config/settings"), dir.join("data"));
        s.write(&file, &data).unwrap();
        let back = Settings::read(&file, &data);
        assert_eq!(back, s, "a restart keeps every conversation and the board");
        let saved = std::fs::read_to_string(&file).unwrap();
        assert!(!saved.contains("line=") && !saved.contains("rivet="), "the Rivets and conversations are in the data folder, not the settings");
        let room = Conv::Room("sams-birthday".into());
        s.desk.push(&room, Line { state: LineState::Working, ..Line::said("Ada", "Half a rep") });
        s.desk.push(&room, Line { state: LineState::Failed, ..Line::said("", "No Rivet named Davis in this room.") });
        s.write(&file, &data).unwrap();
        assert_eq!(Settings::read(&file, &data).desk.lines(&room).len(), back.desk.lines(&room).len(), "a reply still being written, and a failure, aren't saved");
        s.desk.delete("ada");
        s.desk.delete_room("sams-birthday");
        s.write(&file, &data).unwrap();
        assert!(!data.join("chats/ada").exists() && !data.join("rooms/sams-birthday").exists(), "a deleted Rivet's chat and a deleted room leave no file");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rivets_in_the_settings_move_to_the_data_folder() {
        let dir = scratch("move");
        let (file, data) = (dir.join("settings"), dir.join("data"));
        std::fs::create_dir_all(data.join("chats")).unwrap();
        std::fs::write(&file, "theme=dark\nrivet=ada\u{1f}Ada\u{1f}Invites\u{1f}\u{1f}\u{1f}fff270\u{1f}0\u{1f}0\u{1f}notes\n").unwrap();
        std::fs::write(data.join("chats/ada"), "line=Ada\u{1f}Hi\n").unwrap();
        let s = Settings::read(&file, &data);
        assert_eq!((s.desk.rivets.len(), s.desk.chats.len(), s.migrated.as_deref()), (1, 1, None), "an earlier build's Rivets and chats load");
        s.write(&file, &data).unwrap();
        assert!(!std::fs::read_to_string(&file).unwrap().contains("rivet="), "the settings no longer hold them");
        assert!(std::fs::read_to_string(data.join("rivets.conf")).unwrap().starts_with("rivet=ada"), "the data folder does");
        assert_eq!(Settings::read(&file, &data), s, "and they load from there");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_rivets_file_sits_beside_the_folders_their_engines_start_in() {
        let dir = scratch("beside");
        let (file, data) = (dir.join("settings"), dir.join("data"));
        std::fs::create_dir_all(data.join("rivets/nova")).unwrap();
        let s = Settings { desk: Desk::sample(), ..Settings::default() };
        s.write(&file, &data).unwrap();
        assert!(data.join("rivets/nova").is_dir(), "an engine's folder stays as it was");
        assert_eq!(Settings::read(&file, &data), s);
        let job = rivet_team::team::job_for(&s.desk.rivets[0], &rivet_team::providers::Providers { default: "claude".into(), ..Default::default() }, true, None, &data).unwrap();
        std::fs::create_dir_all(&job.dir).unwrap();
        s.write(&file, &data).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn unknown_lines_are_kept() {
        let s = Settings::parse("theme=light\nengine=claude\nrivet=nope\n# a note\n");
        assert_eq!(s.theme, Mode::Light);
        assert!(s.desk.rivets.is_empty());
        let text = s.text();
        for line in ["engine=claude", "rivet=nope", "# a note"] {
            assert!(text.lines().any(|l| l == line), "{line} kept");
        }
    }

    #[test]
    fn the_room_before_chats_becomes_a_room_with_its_lead_cards_and_memory() {
        let dir = scratch("old");
        let (file, data) = (dir.join("settings"), dir.join("data"));
        std::fs::create_dir_all(&data).unwrap();
        let rivet = |id: &str, name: &str, lead: &str| format!("rivet={id}\u{1f}{name}\u{1f}Invites\u{1f}\u{1f}\u{1f}fff270\u{1f}{lead}\u{1f}0\u{1f}notes\n");
        std::fs::write(&file, format!("theme=dark\n{}{}", rivet("ada", "Ada", "0"), rivet("milo", "Milo", "1"))).unwrap();
        std::fs::write(data.join("room"), "name=Sam's birthday\nline=Rivet\u{1f}Plan dinner\nline=Milo\u{1f}On it\u{1f}\u{1f}4\n").unwrap();
        std::fs::write(data.join("tasks"), "task=RSVP page\u{1f}Milo\u{1f}working\n").unwrap();
        let s = Settings::read(&file, &data);
        assert_eq!(s.migrated.as_deref(), Some("sam-s-birthday"));
        let room = &s.desk.rooms[0];
        assert_eq!((room.name.as_str(), room.members.len(), room.lead.as_deref(), room.lines.len()), ("Sam's birthday", 2, Some("milo"), 2));
        assert_eq!(s.desk.tasks[0].conv, "room:sam-s-birthday", "its cards come with it");
        assert!(s.desk.chats.is_empty(), "each Rivet starts with an empty chat");
        let mems = crate::memory::Memories::at(data.join("memory"));
        std::fs::create_dir_all(&mems.dir).unwrap();
        std::fs::write(mems.dir.join("room.md"), "# The room's memory\n\n- Lilia at 7\n").unwrap();
        mems.migrate_room("sam-s-birthday");
        assert_eq!(mems.read(&crate::memory::Whose::Room("sam-s-birthday".into())).items.len(), 1, "the room's memory moves with it");
        s.write(&file, &data).unwrap();
        assert!(!data.join("room").exists(), "the old room file goes once the new ones are written");
        let again = Settings::read(&file, &data);
        assert_eq!((again.migrated, again.desk.rooms.len(), again.desk.rooms[0].lead.as_deref()), (None, 1, Some("milo")), "and it isn't made twice");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_first_builds_file_still_loads() {
        let old = "rivet=ada\u{1f}Ada\u{1f}Invites\u{1f}\u{1f}\u{1f}fff270\u{1f}1\u{1f}0\ntask=RSVP page\u{1f}Ada\u{1f}live\n";
        let dir = scratch("first");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("settings"), format!("room=Sam's birthday\n{old}line=Ada\u{1f}Hi\n")).unwrap();
        let s = Settings::read(&dir.join("settings"), &dir.join("no-data-yet"));
        assert_eq!(s.desk.rivets[0].face.pose, "solo");
        assert_eq!(s.desk.rivets[0].replies, Replies::Default);
        assert!(s.stream_replies);
        assert!(s.late_notes, "late cards notify unless turned off");
        assert!(s.other.is_empty());
        assert_eq!(s.desk.tasks[0].state, TaskState::Working);
        let room = &s.desk.rooms[0];
        assert_eq!((room.name.as_str(), room.lines.len(), room.lead.as_deref(), s.desk.tasks.len()), ("Sam's birthday", 1, Some("ada"), 1), "a room kept in the settings still loads");
        assert_eq!(room.lines[0], Line::said("Ada", "Hi"));
        assert!(Settings::read(&dir.join("none"), &dir.join("none")).desk.rooms.is_empty(), "a first start makes no room");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
