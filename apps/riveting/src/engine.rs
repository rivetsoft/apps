//! Stand-in for `crates/rivet-engine`.
//!
//! The window calls this module so it works before that crate lands. Do not add
//! `rivet-engine` to the workspace from here. When the crate arrives, these calls
//! move there. Nothing in this module starts a process.

use eframe::egui::Color32;

/// The person in the room. Sample data uses this name, and a teammate cannot take it.
pub const PERSON: &str = "Rivet";

/// A letter on a color, until a pose from `docs/mascot/scenes-retro/` is wired.
/// That folder is written by `docs/mascot/retro.py`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Face {
    pub letter: char,
    pub color: [u8; 3],
}

impl Face {
    pub fn color32(&self) -> Color32 {
        Color32::from_rgb(self.color[0], self.color[1], self.color[2])
    }
}

/// Palette shifts already in the mascot set. Not a new palette.
const FACE_COLORS: [[u8; 3]; 5] = [[0xe0, 0x7a, 0xab], [0xff, 0xf2, 0x70], [0x5e, 0x9c, 0x3c], [0x35, 0x84, 0xe4], [0xe6, 0x61, 0x00]];

/// One teammate. Soul and model are kept even though nothing runs them yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rivet {
    pub id: String,
    pub name: String,
    pub title: String,
    pub soul: String,
    pub model: String,
    pub face: Face,
    pub lead: bool,
    pub archived: bool,
}

/// A line in the room. The speaker is the person, or a Rivet's name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub speaker: String,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Room {
    pub name: String,
    pub lines: Vec<Line>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskState {
    Done,
    Live,
    NeedsYou,
}

impl TaskState {
    pub fn label(self) -> &'static str {
        match self {
            TaskState::Done => "Done",
            TaskState::Live => "Live",
            TaskState::NeedsYou => "Needs you",
        }
    }

    pub fn parse(v: &str) -> Option<TaskState> {
        match v {
            "done" => Some(TaskState::Done),
            "live" => Some(TaskState::Live),
            "needs" => Some(TaskState::NeedsYou),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            TaskState::Done => "done",
            TaskState::Live => "live",
            TaskState::NeedsYou => "needs",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Task {
    pub title: String,
    pub rivet: String,
    pub state: TaskState,
}

/// What Add a Rivet collects. The engine crate will take this later.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewRivet {
    pub name: String,
    pub title: String,
    pub soul: String,
    pub model: String,
}

/// The roster, the room, and the board. The window reads and changes this.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Desk {
    pub rivets: Vec<Rivet>,
    pub room: Room,
    pub tasks: Vec<Task>,
}

impl Desk {
    pub fn empty() -> Desk {
        Desk { rivets: Vec::new(), room: Room { name: String::new(), lines: Vec::new() }, tasks: Vec::new() }
    }

    /// Sample data for screenshots and checks. The person is named Rivet.
    pub fn sample() -> Desk {
        let rivets = [
            ("nova", "Nova", "Travel", "Shortlist places and keep the plan.", true, [0xe0, 0x7a, 0xab]),
            ("ada", "Ada", "Invites", "Write the invite, and keep it short.", false, [0xff, 0xf2, 0x70]),
            ("milo", "Milo", "Pages", "Make the page people answer on.", false, [0x35, 0x84, 0xe4]),
            ("kai", "Kai", "Errands", "Run the errands the others name.", false, [0x5e, 0x9c, 0x3c]),
        ]
        .map(|(id, name, title, soul, lead, color)| Rivet { id: id.into(), name: name.into(), title: title.into(), soul: soul.into(), model: String::new(), face: Face { letter: name.chars().next().unwrap_or('?'), color }, lead, archived: false });
        Desk {
            rivets: rivets.into(),
            room: Room {
                name: "Sam's birthday".into(),
                lines: vec![
                    Line { speaker: PERSON.into(), text: "@everyone Sam turns 30 Saturday. Dinner for 8 in Brooklyn.".into() },
                    Line { speaker: "Nova".into(), text: "I'll lead. Ada writes the invite, Milo makes the page, I'll shortlist three places.".into() },
                    Line { speaker: "Ada".into(), text: "Invite's ready. No gifts, no fuss.".into() },
                    Line { speaker: "Milo".into(), text: "RSVP page is up. Five of eight are coming.".into() },
                ],
            },
            tasks: vec![
                Task { title: "Shortlist three places".into(), rivet: "Nova".into(), state: TaskState::Done },
                Task { title: "Write the invite".into(), rivet: "Ada".into(), state: TaskState::Done },
                Task { title: "RSVP page".into(), rivet: "Milo".into(), state: TaskState::Live },
                Task { title: "Book the table".into(), rivet: "Nova".into(), state: TaskState::NeedsYou },
            ],
        }
    }

    pub fn visible(&self) -> impl Iterator<Item = &Rivet> {
        self.rivets.iter().filter(|r| !r.archived)
    }

    pub fn lead(&self) -> Option<&Rivet> {
        self.visible().find(|r| r.lead)
    }

    /// True when one Rivet's line follows another's, not the person's.
    #[cfg(test)]
    pub fn has_rivet_reply(&self) -> bool {
        self.room.lines.windows(2).any(|w| w[0].speaker != PERSON && w[1].speaker != PERSON && w[0].speaker != w[1].speaker)
    }

    pub fn add(&mut self, new: NewRivet) -> Result<String, String> {
        let name = clean(&new.name);
        let title = clean(&new.title);
        if name.is_empty() || !name.chars().any(|c| c.is_ascii_alphabetic()) {
            return Err("A Rivet needs a name.".into());
        }
        if name.eq_ignore_ascii_case(PERSON) {
            return Err("That name is yours. Pick another.".into());
        }
        if let Some(existing) = self.rivets.iter().find(|r| r.name.eq_ignore_ascii_case(&name)) {
            return Err(if existing.archived { format!("{name} is archived. The room still has his lines.") } else { format!("{name} is already here.") });
        }
        if title.is_empty() {
            return Err("A Rivet needs a title.".into());
        }
        let id = unique_id(&slug(&name), &self.rivets);
        let used: Vec<[u8; 3]> = self.visible().map(|r| r.face.color).collect();
        let color = FACE_COLORS.into_iter().find(|c| !used.contains(c)).unwrap_or(FACE_COLORS[self.rivets.len() % FACE_COLORS.len()]);
        let letter = name.chars().find(|c| c.is_ascii_alphabetic()).unwrap_or('?').to_ascii_uppercase();
        let lead = self.lead().is_none();
        self.rivets.push(Rivet { id: id.clone(), name, title, soul: clean(&new.soul), model: clean(&new.model), face: Face { letter, color }, lead, archived: false });
        Ok(id)
    }

    /// Takes him off the sidebar. The room keeps his lines. The lead mark goes with him.
    pub fn archive(&mut self, id: &str) -> bool {
        let Some(r) = self.rivets.iter_mut().find(|r| r.id == id && !r.archived) else {
            return false;
        };
        r.archived = true;
        r.lead = false;
        true
    }

    /// One lead. The previous mark comes off.
    pub fn make_lead(&mut self, id: &str) -> bool {
        if !self.rivets.iter().any(|r| r.id == id && !r.archived) {
            return false;
        }
        for r in &mut self.rivets {
            r.lead = r.id == id;
        }
        true
    }
}

fn clean(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn slug(name: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
            dash = false;
        } else if !dash && !out.is_empty() {
            out.push('-');
            dash = true;
        }
    }
    let out = out.trim_matches('-');
    if out.is_empty() { "rivet".into() } else { out.into() }
}

fn unique_id(base: &str, rivets: &[Rivet]) -> String {
    if rivets.iter().all(|r| r.id != base) {
        return base.to_string();
    }
    let mut n = 2;
    loop {
        let id = format!("{base}-{n}");
        if rivets.iter().all(|r| r.id != id) {
            return id;
        }
        n += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_room_has_one_rivet_answering_another() {
        let desk = Desk::sample();
        assert!(desk.has_rivet_reply());
        assert_eq!(desk.room.lines[0].speaker, PERSON);
        assert_eq!(desk.lead().map(|r| r.name.as_str()), Some("Nova"));
        assert!(desk.tasks.iter().any(|t| t.state == TaskState::NeedsYou));
    }

    #[test]
    fn add_archive_and_lead() {
        let mut desk = Desk::empty();
        let ada = desk.add(NewRivet { name: "Ada".into(), title: "Invites".into(), soul: "Keep it short.".into(), model: String::new() }).unwrap();
        assert!(desk.rivets[0].lead, "the first Rivet is the lead");
        let milo = desk.add(NewRivet { name: "Milo".into(), title: "Pages".into(), soul: String::new(), model: "left unused".into() }).unwrap();
        assert!(!desk.rivets.iter().find(|r| r.id == milo).unwrap().lead);
        assert!(desk.make_lead(&milo));
        assert_eq!(desk.lead().map(|r| r.id.as_str()), Some(milo.as_str()));
        assert!(desk.archive(&milo));
        assert!(desk.lead().is_none(), "archiving the lead takes the mark with him");
        assert_eq!(desk.visible().count(), 1);
        desk.room.lines.push(Line { speaker: "Ada".into(), text: "Invite's ready.".into() });
        assert!(desk.archive(&ada));
        assert_eq!(desk.visible().count(), 0);
        assert_eq!(desk.room.lines.len(), 1, "archiving keeps his lines");
    }

    #[test]
    fn refuses_a_blank_a_duplicate_and_the_persons_name() {
        let mut desk = Desk::sample();
        assert!(desk.add(NewRivet { name: "  ".into(), title: "X".into(), soul: String::new(), model: String::new() }).is_err());
        assert!(desk.add(NewRivet { name: "Rivet".into(), title: "X".into(), soul: String::new(), model: String::new() }).is_err());
        assert!(desk.add(NewRivet { name: "ada".into(), title: "Other".into(), soul: String::new(), model: String::new() }).is_err());
        desk.archive("ada");
        let err = desk.add(NewRivet { name: "Ada".into(), title: "Other".into(), soul: String::new(), model: String::new() }).unwrap_err();
        assert!(err.contains("archived"), "{err}");
    }
}
