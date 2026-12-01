//! Riveting's settings, in `~/.config/riveting/settings` as plain `key=value` lines.
//! Lines this build doesn't know are kept as they are and written back, so a newer file loses
//! nothing here. A Rivet's soul, model and title live here even though nothing runs them yet.
//! Checks (screenshot runs) never save.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use rivet_look::theme::Mode;

use crate::engine::{Desk, Face, Line, Rivet, Task, TaskState};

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
    pub desk: Desk,
    /// Lines this build doesn't know, kept in order.
    pub other: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { theme: Mode::System, accent: [0xd5, 0x3f, 0x8c], follow_desktop_colors: true, style: None, text_size: 0.0, desk: Desk::empty(), other: Vec::new() }
    }
}

pub fn path() -> PathBuf {
    rivet_xdg::places::config_home().join("riveting/settings")
}

impl Settings {
    pub fn load() -> Settings {
        match std::fs::read_to_string(path()) {
            Ok(text) => Settings::parse(&text),
            Err(_) => Settings::default(),
        }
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
                "room" => {
                    s.desk.room.name = v.to_string();
                    true
                }
                "rivet" => parse_rivet(v).map(|r| s.desk.rivets.push(r)).is_some(),
                "line" => split2(v).map(|(speaker, text)| lines.push(Line { speaker, text })).is_some(),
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
        let mut out = format!("theme={theme}\naccent=#{r:02x}{g:02x}{b:02x}\nfollow_desktop_colors={}\nstyle={}\ntext_size={}\nroom={}\n", self.follow_desktop_colors, rivet_look::style::override_name(self.style), self.text_size, field(&self.desk.room.name),);
        for rivet in &self.desk.rivets {
            out.push_str(&format!("rivet={}\n", rivet_record(rivet)));
        }
        for line in &self.desk.room.lines {
            out.push_str(&format!("line={}\n", join(&[&line.speaker, &line.text])));
        }
        for task in &self.desk.tasks {
            out.push_str(&format!("task={}\n", join(&[&task.title, &task.rivet, task.state.name()])));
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
        self.write(&path())
    }

    pub fn write(&self, path: &Path) -> Result<(), String> {
        let problem = |_| "Couldn't save the changes. Check that your settings folder can be written to.".to_string();
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(problem)?;
        }
        std::fs::write(path, self.text()).map_err(problem)
    }
}

fn field(s: &str) -> String {
    s.replace(['\n', '\r', SEP], " ")
}

fn join(parts: &[&str]) -> String {
    parts.iter().map(|p| field(p)).collect::<Vec<_>>().join(&SEP.to_string())
}

fn split2(v: &str) -> Option<(String, String)> {
    let mut p = v.split(SEP);
    Some((p.next()?.to_string(), p.next()?.to_string()))
}

/// id, name, title, soul, model, color, lead, archived, pose.
fn rivet_record(r: &Rivet) -> String {
    let [a, b, c] = r.face.color;
    let color = format!("{a:02x}{b:02x}{c:02x}");
    join(&[&r.id, &r.name, &r.title, &r.soul, &r.model, &color, if r.lead { "1" } else { "0" }, if r.archived { "1" } else { "0" }, &r.face.pose])
}

fn parse_rivet(v: &str) -> Option<Rivet> {
    let p: Vec<&str> = v.split(SEP).collect();
    if p.len() < 8 || p[0].is_empty() || p[1].is_empty() {
        return None;
    }
    let color = u32::from_str_radix(p[5], 16).ok()?;
    // The first build wrote no pose: those Rivets get the solo pose.
    let pose = p.get(8).filter(|n| crate::face::POSES.iter().any(|x| x.0 == **n)).unwrap_or(&"solo").to_string();
    Some(Rivet { id: p[0].to_string(), name: p[1].to_string(), title: p[2].to_string(), soul: p[3].to_string(), model: p[4].to_string(), face: Face { pose, color: [(color >> 16) as u8, (color >> 8) as u8, color as u8] }, lead: p[6] == "1", archived: p[7] == "1" })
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
    use crate::engine::{NewRivet, Room};

    #[test]
    fn soul_model_title_and_face_round_trip() {
        let mut s = Settings { theme: Mode::Dark, style: Some(rivet_look::style::Style::Retro), ..Settings::default() };
        s.desk.room = Room { name: "Sam's birthday".into(), lines: vec![Line { speaker: "Nova".into(), text: "I'll lead.".into() }] };
        let id = s.desk.add(NewRivet { name: "Ada Lane".into(), title: "Invites".into(), soul: "Keep it short.".into(), model: "left unused".into() }).unwrap();
        s.desk.archive(&id);
        let back = Settings::parse(&s.text());
        assert_eq!(back, s);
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
        assert!(s.other.is_empty());
    }
}
