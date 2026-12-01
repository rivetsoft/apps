//! Riveting's settings, in `~/.config/riveting/settings` as plain `key=value` lines.
//! Unknown keys are skipped, so a newer file still loads. A Rivet's soul, model and title
//! live here even though nothing runs them yet. Checks (screenshot runs) never save.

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
}

impl Default for Settings {
    fn default() -> Self {
        Settings { theme: Mode::System, accent: [0xd5, 0x3f, 0x8c], follow_desktop_colors: true, style: None, text_size: 0.0, desk: Desk::empty() }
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
            let Some((k, v)) = line.split_once('=') else { continue };
            let v = v.trim();
            match k.trim() {
                "theme" => {
                    s.theme = match v {
                        "light" => Mode::Light,
                        "dark" => Mode::Dark,
                        _ => Mode::System,
                    }
                }
                "accent" => {
                    if let Some(h) = v.strip_prefix('#').filter(|h| h.len() == 6)
                        && let Ok(n) = u32::from_str_radix(h, 16)
                    {
                        s.accent = [(n >> 16) as u8, (n >> 8) as u8, n as u8];
                    }
                }
                "follow_desktop_colors" => s.follow_desktop_colors = v == "true",
                "style" => s.style = rivet_look::style::parse_override(v),
                "text_size" => s.text_size = v.parse::<f32>().unwrap_or(0.0).clamp(0.0, 24.0),
                "room" => s.desk.room.name = v.to_string(),
                "rivet" => {
                    if let Some(r) = parse_rivet(v) {
                        s.desk.rivets.push(r);
                    }
                }
                "line" => {
                    if let Some((speaker, text)) = split2(v) {
                        lines.push(Line { speaker, text });
                    }
                }
                "task" => {
                    if let Some(t) = parse_task(v) {
                        tasks.push(t);
                    }
                }
                _ => {}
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
            out.push_str(&format!("line={}\n", join([&line.speaker, &line.text])));
        }
        for task in &self.desk.tasks {
            let state = task.state.name();
            out.push_str(&format!("task={}\n", join3([&task.title, &task.rivet, state])));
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
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|_| "Couldn't save. Check that settings can be written.".to_string())?;
        }
        std::fs::write(path, self.text()).map_err(|_| "Couldn't save. Check that settings can be written.".to_string())
    }
}

fn field(s: &str) -> String {
    s.replace(['\n', '\r', SEP], " ")
}

fn join(parts: [&str; 2]) -> String {
    parts.map(field).join(&SEP.to_string())
}

fn join3(parts: [&str; 3]) -> String {
    parts.map(field).join(&SEP.to_string())
}

fn split2(v: &str) -> Option<(String, String)> {
    let mut p = v.split(SEP);
    Some((p.next()?.to_string(), p.next()?.to_string()))
}

fn rivet_record(r: &Rivet) -> String {
    let [a, b, c] = r.face.color;
    join3([&r.id, &r.name, &r.title]) + &SEP.to_string() + &join3([&r.soul, &r.model, &format!("{a:02x}{b:02x}{c:02x}")]) + &format!("{SEP}{}{SEP}{}", if r.lead { "1" } else { "0" }, if r.archived { "1" } else { "0" })
}

fn parse_rivet(v: &str) -> Option<Rivet> {
    let p: Vec<&str> = v.split(SEP).collect();
    if p.len() < 8 {
        return None;
    }
    let color = u32::from_str_radix(p[5], 16).ok()?;
    Some(Rivet {
        id: p[0].to_string(),
        name: p[1].to_string(),
        title: p[2].to_string(),
        soul: p[3].to_string(),
        model: p[4].to_string(),
        face: Face { letter: p[1].chars().find(|c| c.is_ascii_alphabetic()).unwrap_or('?').to_ascii_uppercase(), color: [(color >> 16) as u8, (color >> 8) as u8, color as u8] },
        lead: p[6] == "1",
        archived: p[7] == "1",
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
    use crate::engine::{NewRivet, Room};

    #[test]
    fn soul_model_and_title_round_trip() {
        let mut s = Settings { theme: Mode::Dark, style: Some(rivet_look::style::Style::Retro), ..Settings::default() };
        s.desk.room = Room { name: "Sam's birthday".into(), lines: vec![Line { speaker: "Nova".into(), text: "I'll lead.".into() }] };
        let id = s.desk.add(NewRivet { name: "Ada Lane".into(), title: "Invites".into(), soul: "Keep it short.".into(), model: "left unused".into() }).unwrap();
        s.desk.archive(&id);
        let back = Settings::parse(&s.text());
        assert_eq!(back.theme, Mode::Dark);
        assert_eq!(back.style, Some(rivet_look::style::Style::Retro));
        assert_eq!(back.desk.room.name, "Sam's birthday");
        assert_eq!(back.desk.room.lines[0].text, "I'll lead.");
        let ada = &back.desk.rivets[0];
        assert_eq!(ada.title, "Invites");
        assert_eq!(ada.soul, "Keep it short.");
        assert_eq!(ada.model, "left unused");
        assert!(ada.archived);
        assert!(!ada.lead);
        assert!(s.text().contains("left unused"));
        assert!(s.text().contains("Keep it short."));
    }

    #[test]
    fn unknown_keys_are_skipped() {
        let s = Settings::parse("theme=light\nengine=claude\nrivet=nope\n");
        assert_eq!(s.theme, Mode::Light);
        assert!(s.desk.rivets.is_empty());
    }
}
