//! Riveting's settings, in `~/.config/riveting/settings` as plain `key=value` lines.
//! Lines this build doesn't know are kept as they are and written back, so a newer file loses
//! nothing here. A Rivet's soul, model and title live here too. No token is ever written here.
//! The room and the board are Riveting's data, in `~/.local/share/riveting/room` and `tasks`,
//! in the same kind of lines. Builds before those files kept them in the settings, which still
//! load. Checks (screenshot runs) never save.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use rivet_look::theme::Mode;

use crate::desk::{Desk, Face, Line, LineState, Replies, Rivet, Task, TaskState};

pub static NO_SAVE: AtomicBool = AtomicBool::new(false);

const SEP: char = '\u{1f}';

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
}

impl Default for Settings {
    fn default() -> Self {
        Settings { theme: Mode::System, accent: [0xd5, 0x3f, 0x8c], follow_desktop_colors: true, style: None, text_size: 0.0, stream_replies: true, default_model: String::new(), desk: Desk::empty(), other: Vec::new() }
    }
}

pub fn path() -> PathBuf {
    rivet_xdg::places::config_home().join("riveting/settings")
}

/// The folder the room and the board are kept in.
pub fn data_dir() -> PathBuf {
    rivet_xdg::places::data_home().join("riveting")
}

impl Settings {
    pub fn load() -> Settings {
        Settings::read(&path(), &data_dir())
    }

    /// The settings file, then the room and the board from the data folder when they are there.
    pub fn read(path: &Path, data: &Path) -> Settings {
        let mut s = std::fs::read_to_string(path).map(|t| Settings::parse(&t)).unwrap_or_default();
        if let Ok(text) = std::fs::read_to_string(data.join("room")) {
            s.desk.room = parse_room(&text);
        }
        if let Ok(text) = std::fs::read_to_string(data.join("tasks")) {
            s.desk.tasks = text.lines().filter_map(|l| l.strip_prefix("task=")).filter_map(parse_task).collect();
        }
        s
    }

    pub fn parse(text: &str) -> Settings {
        let mut s = Settings::default();
        let mut lines = Vec::new();
        let mut tasks = Vec::new();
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
                    s.desk.room.name = v.to_string();
                    true
                }
                "rivet" => parse_rivet(v).map(|r| s.desk.rivets.push(r)).is_some(),
                "line" => parse_line(v).map(|l| lines.push(l)).is_some(),
                "task" => parse_task(v).map(|t| tasks.push(t)).is_some(),
                _ => false,
            };
            if !known {
                s.other.push(line.to_string());
            }
        }
        s.desk.room.lines = lines;
        s.desk.tasks = tasks;
        s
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

    /// The room's file: its name, then each line said, and the room's own notes.
    pub fn room_text(&self) -> String {
        let mut out = format!("name={}\n", field(&self.desk.room.name));
        for line in self.desk.room.lines.iter().filter(|l| matches!(l.state, LineState::Said | LineState::Note)) {
            out.push_str(&format!("line={}\n", join(&[&line.speaker, &line.text, &line.reasoning, &line.secs.to_string()])));
        }
        out
    }

    /// The board's file: one card a line.
    pub fn tasks_text(&self) -> String {
        self.desk.tasks.iter().map(|t| format!("task={}\n", join(&[&t.title, &t.rivet, t.state.name()]))).collect()
    }

    pub fn save(&self) -> Result<(), String> {
        if NO_SAVE.load(Ordering::Relaxed) {
            return Ok(());
        }
        self.write(&path(), &data_dir())
    }

    pub fn write(&self, path: &Path, data: &Path) -> Result<(), String> {
        put(path, &self.text()).map_err(|_| "Couldn't save the changes. Check that your settings folder can be written to.".to_string())?;
        put(&data.join("room"), &self.room_text()).and_then(|_| put(&data.join("tasks"), &self.tasks_text())).map_err(|_| "Couldn't save the room. Check that your Riveting data folder can be written to.".to_string())
    }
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

fn parse_room(text: &str) -> crate::desk::Room {
    let mut room = crate::desk::Room { name: String::new(), lines: Vec::new() };
    for line in text.lines() {
        if let Some(v) = line.strip_prefix("name=") {
            room.name = v.trim().to_string();
        } else if let Some(l) = line.strip_prefix("line=").and_then(parse_line) {
            room.lines.push(l);
        }
    }
    room
}

fn field(s: &str) -> String {
    s.replace(['\n', '\r', SEP], " ")
}

fn join(parts: &[&str]) -> String {
    parts.iter().map(|p| field(p)).collect::<Vec<_>>().join(&SEP.to_string())
}

/// speaker, text, reasoning, seconds. The first build wrote only the first two.
fn parse_line(v: &str) -> Option<Line> {
    let mut p = v.split(SEP);
    let mut line = Line::said(p.next()?, p.next()?);
    if line.speaker.is_empty() {
        line.state = LineState::Note;
    }
    line.reasoning = p.next().unwrap_or_default().to_string();
    line.secs = p.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    Some(line)
}

/// id, name, title, soul, model, color, lead, archived, pose, replies.
fn rivet_record(r: &Rivet) -> String {
    let [a, b, c] = r.face.color;
    let color = format!("{a:02x}{b:02x}{c:02x}");
    join(&[&r.id, &r.name, &r.title, &r.soul, &r.model, &color, if r.lead { "1" } else { "0" }, if r.archived { "1" } else { "0" }, &r.face.pose, r.replies.name()])
}

fn parse_rivet(v: &str) -> Option<Rivet> {
    let p: Vec<&str> = v.split(SEP).collect();
    if p.len() < 8 || p[0].is_empty() || p[1].is_empty() {
        return None;
    }
    let color = u32::from_str_radix(p[5], 16).ok()?;
    // The first build wrote no pose: those Rivets get the solo pose.
    let pose = p.get(8).filter(|n| crate::face::POSES.iter().any(|x| x.0 == **n)).unwrap_or(&"solo").to_string();
    Some(Rivet {
        id: p[0].to_string(),
        name: p[1].to_string(),
        title: p[2].to_string(),
        soul: p[3].to_string(),
        model: p[4].to_string(),
        face: Face { pose, color: [(color >> 16) as u8, (color >> 8) as u8, color as u8] },
        lead: p[6] == "1",
        archived: p[7] == "1",
        replies: Replies::parse(p.get(9).unwrap_or(&"")),
    })
}

fn parse_task(v: &str) -> Option<Task> {
    let p: Vec<&str> = v.split(SEP).collect();
    if p.len() < 3 {
        return None;
    }
    Some(Task { title: p[0].to_string(), rivet: p[1].to_string(), state: TaskState::parse(p[2])? })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desk::{NewRivet, Room};

    #[test]
    fn soul_model_title_and_face_round_trip() {
        let mut s = Settings { theme: Mode::Dark, style: Some(rivet_look::style::Style::Retro), ..Settings::default() };
        s.default_model = "grok".into();
        s.stream_replies = false;
        s.desk.room = Room { name: "Sam's birthday".into(), lines: vec![Line { reasoning: "The places are mine.".into(), secs: 6, ..Line::said("Nova", "I'll lead.") }] };
        let id = s.desk.add(NewRivet { name: "Ada Lane".into(), title: "Invites".into(), soul: "Keep it short.".into(), model: "left unused".into() }).unwrap();
        s.desk.archive(&id);
        s.desk.edit(&id, crate::desk::Edit { name: "Ada Lane".into(), title: "Invites".into(), soul: "Keep it short.".into(), model: "left unused".into(), replies: Replies::Stream }).unwrap();
        s.desk.tasks.push(Task { title: "Write the invite".into(), rivet: "Ada Lane".into(), state: TaskState::NeedsYou });
        s.desk.room.lines.push(Line { state: LineState::Note, ..Line::said("", "Paused: the Rivets went back and forth 6 times. Write to the room to carry on.") });
        let dir = std::env::temp_dir().join(format!("riveting-settings-{}", std::process::id()));
        let (file, data) = (dir.join("config/settings"), dir.join("data"));
        s.write(&file, &data).unwrap();
        let back = Settings::read(&file, &data);
        assert_eq!(back, s, "a restart keeps the room and the board");
        assert!(!std::fs::read_to_string(&file).unwrap().contains("line="), "the room is in the data folder, not the settings");
        s.desk.room.lines.push(Line { state: LineState::Working, ..Line::said("Ada Lane", "Half a rep") });
        s.desk.room.lines.push(Line { state: LineState::Failed, ..Line::said("", "No Rivet named Davis here.") });
        s.write(&file, &data).unwrap();
        assert_eq!(Settings::read(&file, &data).desk.room.lines.len(), 2, "a reply still being written, and a failure, aren't saved");
        let _ = std::fs::remove_dir_all(&dir);
        let ada = &back.desk.rivets[0];
        assert_eq!((ada.title.as_str(), ada.soul.as_str(), ada.model.as_str()), ("Invites", "Keep it short.", "left unused"));
        assert!(ada.archived && !ada.lead);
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
    fn the_first_builds_file_still_loads() {
        let old = "rivet=ada\u{1f}Ada\u{1f}Invites\u{1f}\u{1f}\u{1f}fff270\u{1f}1\u{1f}0\ntask=RSVP page\u{1f}Ada\u{1f}live\n";
        let s = Settings::parse(old);
        assert_eq!(s.desk.rivets[0].face.pose, "solo");
        assert_eq!(s.desk.tasks[0].state, TaskState::Working);
        assert_eq!(s.desk.rivets[0].replies, Replies::Default);
        assert!(s.stream_replies);
        assert_eq!(Settings::parse("line=Ada\u{1f}Hi\n").desk.room.lines[0], Line::said("Ada", "Hi"));
        assert!(s.other.is_empty());
        let dir = std::env::temp_dir().join(format!("riveting-old-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("settings"), format!("room=Sam's birthday\n{old}line=Ada\u{1f}Hi\n")).unwrap();
        let moved = Settings::read(&dir.join("settings"), &dir.join("no-data-yet"));
        assert_eq!((moved.desk.room.name.as_str(), moved.desk.room.lines.len(), moved.desk.tasks.len()), ("Sam's birthday", 1, 1), "a room kept in the settings still loads");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
