//! Riveting's settings, in `~/.config/riveting/settings` as plain `key=value` lines.
//! Lines this build doesn't know are kept as they are and written back, so a newer file loses
//! nothing here. A Rivet's soul, model and title live here too. No token is ever written here.
//!
//! The conversations and the board are Riveting's data, in `~/.local/share/riveting`, in the
//! same kind of lines: `chats/RIVET`, `rooms/ROOM` and `sides/SIDE` (one file each), `tasks`
//! and `seen`. Builds before chats had one room, in `room` (or in the settings before that),
//! and a lead mark on a Rivet: that room becomes a room of its own with every Rivet in it, led
//! by the Rivet that was marked, and its cards and memory go with it. Checks (screenshot runs)
//! never save.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use rivet_look::theme::Mode;

use crate::desk::{Aside, Conv, Desk, Face, Line, LineState, Replies, Rivet, Room, Side, Task, TaskState};

pub static NO_SAVE: AtomicBool = AtomicBool::new(false);

const SEP: char = '\u{1f}';
/// Stands for a line break inside a said line, so a message keeps its paragraphs, lists and code
/// across a restart. Files from before it have none.
const NL: char = '\u{1e}';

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
    /// The model a Rivet with none of its own uses. Empty: the first engine installed.
    pub default_model: String,
    pub desk: Desk,
    /// Lines this build doesn't know, kept in order.
    pub other: Vec<String>,
    /// The room a build before chats had, by id, when this load made it into a room of its own.
    /// Its memory moves with it.
    pub migrated: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { theme: Mode::System, accent: [0xd5, 0x3f, 0x8c], follow_desktop_colors: true, style: None, text_size: 0.0, stream_replies: true, default_model: String::new(), desk: Desk::empty(), other: Vec::new(), migrated: None }
    }
}

pub fn path() -> PathBuf {
    rivet_xdg::places::config_home().join("riveting/settings")
}

/// The folder the conversations and the board are kept in.
pub fn data_dir() -> PathBuf {
    rivet_xdg::places::data_home().join("riveting")
}

/// What a settings file from before chats said that this build keeps elsewhere.
#[derive(Default)]
struct Old {
    lead: Option<String>,
    room: Option<String>,
    lines: Vec<Line>,
    tasks: Vec<Task>,
}

impl Settings {
    pub fn load() -> Settings {
        Settings::read(&path(), &data_dir())
    }

    /// The settings file, then the conversations and the board from the data folder. A data
    /// folder from before chats is read as it was and becomes one room.
    pub fn read(path: &Path, data: &Path) -> Settings {
        let text = std::fs::read_to_string(path).unwrap_or_default();
        let (mut s, mut old) = Settings::parse_old(&text);
        if data.join("rooms").is_dir() || data.join("chats").is_dir() {
            s.desk.chats = read_dir(&data.join("chats")).into_iter().filter(|(id, _)| s.desk.rivets.iter().any(|r| &r.id == id)).map(|(id, text)| (id, lines_of(&text))).collect();
            s.desk.rooms = read_dir(&data.join("rooms")).into_iter().map(|(id, text)| parse_room(&id, &text)).collect();
            s.desk.sides = read_dir(&data.join("sides")).into_iter().filter_map(|(id, text)| parse_side(&id, &text)).collect();
        } else {
            if let Ok(text) = std::fs::read_to_string(data.join("room")) {
                let room = parse_room("", &text);
                old.room = Some(room.name);
                old.lines = room.lines;
            }
            if old.room.is_some() || !old.lines.is_empty() || !s.desk.rivets.is_empty() {
                let name = old.room.clone().filter(|n| !n.trim().is_empty()).unwrap_or_else(|| "Room".into());
                let id = crate::desk::slug(&name);
                let members: Vec<String> = s.desk.rivets.iter().map(|r| r.id.clone()).collect();
                let lead = old.lead.clone().filter(|l| s.desk.visible().any(|r| &r.id == l)).or_else(|| s.desk.visible().next().map(|r| r.id.clone()));
                s.desk.rooms.push(Room { id: id.clone(), name, members, lead, lines: std::mem::take(&mut old.lines) });
                s.migrated = Some(id);
            }
        }
        let tasks = std::fs::read_to_string(data.join("tasks")).map(|t| t.lines().filter_map(|l| l.strip_prefix("task=")).filter_map(parse_task).collect()).unwrap_or(old.tasks);
        let room_key = s.migrated.as_ref().map(|id| Conv::Room(id.clone()).key()).unwrap_or_default();
        s.desk.tasks = tasks.into_iter().map(|t| if t.conv.is_empty() { Task { conv: room_key.clone(), ..t } } else { t }).collect();
        if let Ok(text) = std::fs::read_to_string(data.join("seen")) {
            s.desk.seen = text.lines().filter_map(|l| l.rsplit_once('=')).filter_map(|(k, v)| Some((k.to_string(), v.trim().parse().ok()?))).collect::<BTreeMap<_, _>>();
        }
        s
    }

    #[cfg(test)]
    pub fn parse(text: &str) -> Settings {
        Settings::parse_old(text).0
    }

    fn parse_old(text: &str) -> (Settings, Old) {
        let mut s = Settings::default();
        let mut old = Old::default();
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else {
                if !line.trim().is_empty() {
                    s.other.push(line.to_string());
                }
                continue;
            };
            let v = v.trim();
            let known = match k.trim() {
                "theme" => {
                    s.theme = match v {
                        "light" => Mode::Light,
                        "dark" => Mode::Dark,
                        _ => Mode::System,
                    };
                    true
                }
                "accent" => {
                    if let Some(h) = v.strip_prefix('#').filter(|h| h.len() == 6)
                        && let Ok(n) = u32::from_str_radix(h, 16)
                    {
                        s.accent = [(n >> 16) as u8, (n >> 8) as u8, n as u8];
                    }
                    true
                }
                "follow_desktop_colors" => {
                    s.follow_desktop_colors = v == "true";
                    true
                }
                "style" => {
                    s.style = rivet_look::style::parse_override(v);
                    true
                }
                "text_size" => {
                    s.text_size = v.parse::<f32>().unwrap_or(0.0).clamp(0.0, 24.0);
                    true
                }
                "stream_replies" => {
                    s.stream_replies = v != "false";
                    true
                }
                "default_model" => {
                    s.default_model = v.to_string();
                    true
                }
                "room" => {
                    old.room = Some(v.to_string());
                    true
                }
                "rivet" => parse_rivet(v)
                    .map(|(r, lead)| {
                        if lead {
                            old.lead = Some(r.id.clone());
                        }
                        s.desk.rivets.push(r)
                    })
                    .is_some(),
                "line" => parse_line(v).map(|l| old.lines.push(l)).is_some(),
                "task" => parse_task(v).map(|t| old.tasks.push(t)).is_some(),
                _ => false,
            };
            if !known {
                s.other.push(line.to_string());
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
        let mut out =
            format!("theme={theme}\naccent=#{r:02x}{g:02x}{b:02x}\nfollow_desktop_colors={}\nstyle={}\ntext_size={}\nstream_replies={}\ndefault_model={}\n", self.follow_desktop_colors, rivet_look::style::override_name(self.style), self.text_size, self.stream_replies, field(&self.default_model),);
        for rivet in &self.desk.rivets {
            out.push_str(&format!("rivet={}\n", rivet_record(rivet)));
        }
        for line in &self.other {
            out.push_str(line);
            out.push('\n');
        }
        out
    }

    /// The board's file: one card a line.
    pub fn tasks_text(&self) -> String {
        self.desk.tasks.iter().map(|t| format!("task={}\n", join(&[&t.title, &t.rivet, t.state.name(), &t.conv]))).collect()
    }

    pub fn save(&self) -> Result<(), String> {
        if NO_SAVE.load(Ordering::Relaxed) {
            return Ok(());
        }
        self.write(&path(), &data_dir())
    }

    pub fn write(&self, path: &Path, data: &Path) -> Result<(), String> {
        put(path, &self.text()).map_err(|_| "Couldn't save the changes. Check that your settings folder can be written to.".to_string())?;
        self.write_data(data).map_err(|_| "Couldn't save the conversations. Check that your Riveting data folder can be written to.".to_string())
    }

    fn write_data(&self, data: &Path) -> std::io::Result<()> {
        let desk = &self.desk;
        let chats: Vec<(String, String)> = desk.chats.iter().filter(|(_, l)| !l.is_empty()).map(|(id, l)| (id.clone(), lines_text(l))).collect();
        let rooms: Vec<(String, String)> = desk.rooms.iter().map(|r| (r.id.clone(), room_text(r))).collect();
        let sides: Vec<(String, String)> = desk.sides.iter().map(|s| (s.id.clone(), side_text(s))).collect();
        for (dir, files) in [("chats", chats), ("rooms", rooms), ("sides", sides)] {
            write_dir(&data.join(dir), &files)?;
        }
        put(&data.join("tasks"), &self.tasks_text())?;
        put(&data.join("seen"), &desk.seen.iter().map(|(k, v)| format!("{k}={v}\n")).collect::<String>())?;
        match std::fs::remove_file(data.join("room")) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }
}

/// An id as a file name: the ids are slugs, but the files can be edited by hand.
fn safe(id: &str) -> bool {
    !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// Every file in a folder, by name, with its text. A missing folder is none.
fn read_dir(dir: &Path) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            safe(&name).then_some(())?;
            Some((name, std::fs::read_to_string(e.path()).ok()?))
        })
        .collect();
    out.sort();
    out
}

/// Writes one file per conversation and removes the ones that are gone.
fn write_dir(dir: &Path, files: &[(String, String)]) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    for (id, text) in files.iter().filter(|(id, _)| safe(id)) {
        let path = dir.join(id);
        if std::fs::read_to_string(&path).ok().as_deref() != Some(text.as_str()) {
            put(&path, text)?;
        }
    }
    for (name, _) in read_dir(dir) {
        if !files.iter().any(|(id, _)| *id == name) {
            std::fs::remove_file(dir.join(name))?;
        }
    }
    Ok(())
}

/// Writes a whole file through a temporary one beside it, so a crash leaves the old file.
fn put(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("new");
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, path)
}

/// The lines worth keeping: said lines and notes, not a reply still being written or a failure.
fn lines_text(lines: &[Line]) -> String {
    let mut out = String::new();
    for line in lines.iter().filter(|l| matches!(l.state, LineState::Said | LineState::Note)) {
        let (side, from) = line.aside.as_ref().map(|a| (a.side.clone(), a.from.to_string())).unwrap_or_default();
        let (text, reasoning) = (keep_breaks(&line.text), keep_breaks(&line.reasoning));
        out.push_str(&format!("line={}\n", join(&[&line.speaker, &text, &reasoning, &line.secs.to_string(), &line.at.to_string(), &side, &from])));
    }
    out
}

fn lines_of(text: &str) -> Vec<Line> {
    text.lines().filter_map(|l| l.strip_prefix("line=")).filter_map(parse_line).collect()
}

fn room_text(r: &Room) -> String {
    let mut out = format!("name={}\n", field(&r.name));
    for m in &r.members {
        out.push_str(&format!("member={}\n", field(m)));
    }
    if let Some(l) = &r.lead {
        out.push_str(&format!("lead={}\n", field(l)));
    }
    out.push_str(&lines_text(&r.lines));
    out
}

/// A room's file. The room file of a build before chats has only the name and lines.
fn parse_room(id: &str, text: &str) -> Room {
    let mut room = Room { id: id.to_string(), name: String::new(), members: Vec::new(), lead: None, lines: lines_of(text) };
    for line in text.lines() {
        if let Some(v) = line.strip_prefix("name=") {
            room.name = v.trim().to_string();
        } else if let Some(v) = line.strip_prefix("member=") {
            room.members.push(v.trim().to_string());
        } else if let Some(v) = line.strip_prefix("lead=") {
            room.lead = Some(v.trim().to_string()).filter(|l| !l.is_empty());
        }
    }
    room
}

fn side_text(s: &Side) -> String {
    format!("chat={}\nfrom={}\nto={}\n{}", field(&s.chat), field(&s.from), field(&s.to), lines_text(&s.lines))
}

fn parse_side(id: &str, text: &str) -> Option<Side> {
    let get = |key: &str| text.lines().find_map(|l| l.strip_prefix(key)).map(|v| v.trim().to_string()).filter(|v| !v.is_empty());
    Some(Side { id: id.to_string(), chat: get("chat=")?, from: get("from=")?, to: get("to=")?, lines: lines_of(text) })
}

fn keep_breaks(s: &str) -> String {
    s.replace('\r', "").replace('\n', &NL.to_string())
}

fn field(s: &str) -> String {
    s.replace(['\n', '\r', SEP], " ")
}

fn join(parts: &[&str]) -> String {
    parts.iter().map(|p| field(p)).collect::<Vec<_>>().join(&SEP.to_string())
}

/// speaker, text, reasoning, seconds, when, and the side conversation a note points at. The
/// first build wrote only the first two.
fn parse_line(v: &str) -> Option<Line> {
    let mut p = v.split(SEP);
    let mut line = Line::said(p.next()?, p.next()?.replace(NL, "\n"));
    if line.speaker.is_empty() {
        line.state = LineState::Note;
    }
    line.reasoning = p.next().unwrap_or_default().replace(NL, "\n");
    line.secs = p.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    line.at = p.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let side = p.next().unwrap_or_default();
    if !side.is_empty() {
        line.aside = Some(Aside { side: side.to_string(), from: p.next().and_then(|s| s.parse().ok()).unwrap_or(0) });
    }
    Some(line)
}

/// id, name, title, soul, model, color, lead, archived, pose, replies. The lead mark is from
/// builds before rooms of their own, and is written as 0.
fn rivet_record(r: &Rivet) -> String {
    let [a, b, c] = r.face.color;
    let color = format!("{a:02x}{b:02x}{c:02x}");
    join(&[&r.id, &r.name, &r.title, &r.soul, &r.model, &color, "0", if r.archived { "1" } else { "0" }, &r.face.pose, r.replies.name()])
}

/// A Rivet, and whether an older build marked it the lead.
fn parse_rivet(v: &str) -> Option<(Rivet, bool)> {
    let p: Vec<&str> = v.split(SEP).collect();
    if p.len() < 8 || p[0].is_empty() || p[1].is_empty() {
        return None;
    }
    let color = u32::from_str_radix(p[5], 16).ok()?;
    // The first build wrote no pose: those Rivets get the solo pose.
    let pose = p.get(8).filter(|n| crate::face::POSES.iter().any(|x| x.0 == **n)).unwrap_or(&"solo").to_string();
    let rivet =
        Rivet { id: p[0].to_string(), name: p[1].to_string(), title: p[2].to_string(), soul: p[3].to_string(), model: p[4].to_string(), face: Face { pose, color: [(color >> 16) as u8, (color >> 8) as u8, color as u8] }, archived: p[7] == "1", replies: Replies::parse(p.get(9).unwrap_or(&"")) };
    Some((rivet, p[6] == "1"))
}

/// title, Rivet, column, and the conversation it came from (not in builds before chats).
fn parse_task(v: &str) -> Option<Task> {
    let p: Vec<&str> = v.split(SEP).collect();
    if p.len() < 3 {
        return None;
    }
    Some(Task { title: p[0].to_string(), rivet: p[1].to_string(), state: TaskState::parse(p[2])?, conv: p.get(3).unwrap_or(&"").to_string() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desk::NewRivet;

    fn scratch(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("riveting-settings-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn rivets_and_every_conversation_round_trip() {
        let mut s = Settings { theme: Mode::Dark, style: Some(rivet_look::style::Style::Retro), ..Settings::default() };
        s.default_model = "grok".into();
        s.stream_replies = false;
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
        assert!(!std::fs::read_to_string(&file).unwrap().contains("line="), "the conversations are in the data folder, not the settings");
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
        assert!(s.other.is_empty());
        assert_eq!(s.desk.tasks[0].state, TaskState::Working);
        let room = &s.desk.rooms[0];
        assert_eq!((room.name.as_str(), room.lines.len(), room.lead.as_deref(), s.desk.tasks.len()), ("Sam's birthday", 1, Some("ada"), 1), "a room kept in the settings still loads");
        assert_eq!(room.lines[0], Line::said("Ada", "Hi"));
        assert!(Settings::read(&dir.join("none"), &dir.join("none")).desk.rooms.is_empty(), "a first start makes no room");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
