//! Stand-in for `crates/rivet-engine`.
//!
//! The window calls this module so it works before that crate lands. Do not add
//! `rivet-engine` to the workspace from here. When the crate arrives, these calls
//! move there. Nothing in this module starts a process.

/// The person in the room. Sample data uses this name, and a teammate cannot take it.
pub const PERSON: &str = "Rivet";

/// A face: a pose from the mascot set and a palette shift of it (see `face.rs`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Face {
    /// A pose's name in `docs/mascot/scenes-retro/bare/` (`crate::face::POSES`).
    pub pose: String,
    pub color: [u8; 3],
}

/// The shifts the design allows: paper (the drawing as it is), pink, yellow, green and blue,
/// all colors the mascot set already uses. Not a new palette.
pub const FACE_COLORS: [[u8; 3]; 5] = [[0xe9, 0xde, 0xe5], [0xe0, 0x7a, 0xab], [0xff, 0xf2, 0x70], [0x3e, 0xcf, 0x9a], [0x40, 0xa3, 0xca]];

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

/// Where a task is, one column each on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskState {
    ToDo,
    Working,
    NeedsYou,
    Done,
}

impl TaskState {
    pub const ALL: [TaskState; 4] = [TaskState::ToDo, TaskState::Working, TaskState::NeedsYou, TaskState::Done];

    pub fn label(self) -> &'static str {
        match self {
            TaskState::ToDo => "To do",
            TaskState::Working => "Working",
            TaskState::NeedsYou => "Needs you",
            TaskState::Done => "Done",
        }
    }

    /// Its word in the settings file. `live` is what the first build wrote for Working.
    pub fn parse(v: &str) -> Option<TaskState> {
        match v {
            "todo" => Some(TaskState::ToDo),
            "working" | "live" => Some(TaskState::Working),
            "needs" => Some(TaskState::NeedsYou),
            "done" => Some(TaskState::Done),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            TaskState::ToDo => "todo",
            TaskState::Working => "working",
            TaskState::NeedsYou => "needs",
            TaskState::Done => "done",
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

/// A change to one Rivet from Preferences.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edit {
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
            ("nova", "Nova", "Travel", "Shortlist places and keep the plan.", true, "hello", FACE_COLORS[1]),
            ("ada", "Ada", "Invites", "Write the invite, and keep it short.", false, "notes", FACE_COLORS[2]),
            ("milo", "Milo", "Pages", "Make the page people answer on.", false, "docs", FACE_COLORS[4]),
            ("kai", "Kai", "Errands", "Run the errands the others name.", false, "files", FACE_COLORS[3]),
        ]
        .map(|(id, name, title, soul, lead, pose, color)| Rivet { id: id.into(), name: name.into(), title: title.into(), soul: soul.into(), model: String::new(), face: Face { pose: pose.into(), color }, lead, archived: false });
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
                Task { title: "RSVP page".into(), rivet: "Milo".into(), state: TaskState::Working },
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

    /// The Rivet who speaks under this name, archived or not, so old lines keep their face.
    pub fn by_name(&self, name: &str) -> Option<&Rivet> {
        self.rivets.iter().find(|r| r.name == name)
    }

    /// True when one Rivet's line follows another's, not the person's.
    #[cfg(test)]
    pub fn has_rivet_reply(&self) -> bool {
        self.room.lines.windows(2).any(|w| w[0].speaker != PERSON && w[1].speaker != PERSON && w[0].speaker != w[1].speaker)
    }

    /// Why a name can't be used for the Rivet `except` (or a new one), if it can't.
    fn name_problem(&self, name: &str, except: Option<&str>) -> Option<String> {
        if name.is_empty() || !name.chars().any(|c| c.is_alphabetic()) {
            return Some("A Rivet needs a name.".into());
        }
        if name.eq_ignore_ascii_case(PERSON) {
            return Some("That name is yours. Pick another.".into());
        }
        let other = self.rivets.iter().filter(|r| Some(r.id.as_str()) != except).find(|r| r.name.eq_ignore_ascii_case(name))?;
        Some(if other.archived { format!("An archived Rivet is named {name}. Pick another name.") } else { format!("{name} is already here. Pick another name.") })
    }

    pub fn add(&mut self, new: NewRivet) -> Result<String, String> {
        let name = clean(&new.name);
        let title = clean(&new.title);
        if let Some(e) = self.name_problem(&name, None) {
            return Err(e);
        }
        if title.is_empty() {
            return Err("A Rivet needs a title.".into());
        }
        let id = unique_id(&slug(&name), &self.rivets);
        let used_colors: Vec<[u8; 3]> = self.visible().map(|r| r.face.color).collect();
        let color = FACE_COLORS.into_iter().find(|c| !used_colors.contains(c)).unwrap_or(FACE_COLORS[self.rivets.len() % FACE_COLORS.len()]);
        let used_poses: Vec<&str> = self.visible().map(|r| r.face.pose.as_str()).collect();
        let poses = crate::face::POSES;
        let pose = poses.iter().map(|p| p.0).find(|p| !used_poses.contains(p)).unwrap_or(poses[self.rivets.len() % poses.len()].0).to_string();
        let lead = self.lead().is_none();
        self.rivets.push(Rivet { id: id.clone(), name, title, soul: clean(&new.soul), model: clean(&new.model), face: Face { pose, color }, lead, archived: false });
        Ok(id)
    }

    /// Changes one Rivet's name, title, soul and model. A new name renames that Rivet's
    /// lines and cards too, so the room and the board keep pointing at the same Rivet.
    pub fn edit(&mut self, id: &str, e: Edit) -> Result<(), String> {
        let name = clean(&e.name);
        if let Some(p) = self.name_problem(&name, Some(id)) {
            return Err(p);
        }
        let title = clean(&e.title);
        if title.is_empty() {
            return Err("A Rivet needs a title.".into());
        }
        let Some(r) = self.rivets.iter_mut().find(|r| r.id == id) else { return Err("That Rivet is gone.".into()) };
        let old = std::mem::replace(&mut r.name, name.clone());
        r.title = title;
        r.soul = e.soul.trim().to_string();
        r.model = clean(&e.model);
        if old != name {
            for l in self.room.lines.iter_mut().filter(|l| l.speaker == old) {
                l.speaker = name.clone();
            }
            for t in self.tasks.iter_mut().filter(|t| t.rivet == old) {
                t.rivet = name.clone();
            }
        }
        Ok(())
    }

    /// Takes a Rivet off the sidebar. The room keeps the lines. The lead mark goes too.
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

    /// No lead at all.
    pub fn clear_lead(&mut self) {
        for r in &mut self.rivets {
            r.lead = false;
        }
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

    fn new(name: &str, title: &str) -> NewRivet {
        NewRivet { name: name.into(), title: title.into(), soul: String::new(), model: String::new() }
    }

    #[test]
    fn sample_room_has_one_rivet_answering_another() {
        let desk = Desk::sample();
        assert!(desk.has_rivet_reply());
        assert_eq!(desk.room.lines[0].speaker, PERSON);
        assert_eq!(desk.lead().map(|r| r.name.as_str()), Some("Nova"));
        assert!(desk.tasks.iter().any(|t| t.state == TaskState::NeedsYou));
        for r in &desk.rivets {
            assert!(crate::face::POSES.iter().any(|p| p.0 == r.face.pose), "{} has a pose from the set", r.name);
        }
    }

    #[test]
    fn add_archive_and_lead() {
        let mut desk = Desk::empty();
        let ada = desk.add(NewRivet { soul: "Keep it short.".into(), ..new("Ada", "Invites") }).unwrap();
        assert!(desk.rivets[0].lead, "the first Rivet is the lead");
        let milo = desk.add(NewRivet { model: "left unused".into(), ..new("Milo", "Pages") }).unwrap();
        assert_ne!(desk.rivets[0].face.pose, desk.rivets[1].face.pose, "two Rivets get two poses");
        assert_ne!(desk.rivets[0].face.color, desk.rivets[1].face.color);
        assert!(!desk.rivets.iter().find(|r| r.id == milo).unwrap().lead);
        assert!(desk.make_lead(&milo));
        assert_eq!(desk.lead().map(|r| r.id.as_str()), Some(milo.as_str()));
        assert!(desk.archive(&milo));
        assert!(desk.lead().is_none(), "archiving the lead takes the mark too");
        assert_eq!(desk.visible().count(), 1);
        desk.room.lines.push(Line { speaker: "Ada".into(), text: "Invite's ready.".into() });
        assert!(desk.archive(&ada));
        assert_eq!(desk.visible().count(), 0);
        assert_eq!(desk.room.lines.len(), 1, "archiving keeps the lines");
    }

    #[test]
    fn refuses_a_blank_a_duplicate_and_the_persons_name() {
        let mut desk = Desk::sample();
        assert!(desk.add(new("  ", "X")).is_err());
        assert!(desk.add(new("Rivet", "X")).is_err());
        assert!(desk.add(new("ada", "Other")).is_err());
        desk.archive("ada");
        let err = desk.add(new("Ada", "Other")).unwrap_err();
        assert!(err.contains("archived"), "{err}");
    }

    #[test]
    fn renaming_carries_the_lines_and_cards() {
        let mut desk = Desk::sample();
        desk.edit("ada", Edit { name: "Ada Lane".into(), title: "Invites".into(), soul: "Short.".into(), model: "m".into() }).unwrap();
        assert!(desk.room.lines.iter().any(|l| l.speaker == "Ada Lane"));
        assert!(desk.tasks.iter().any(|t| t.rivet == "Ada Lane"));
        assert!(desk.edit("ada", Edit { name: "Nova".into(), title: "x".into(), soul: String::new(), model: String::new() }).is_err());
        assert!(desk.edit("ada", Edit { name: "Ada Lane".into(), title: " ".into(), soul: String::new(), model: String::new() }).is_err());
    }

    #[test]
    fn old_task_words_still_load() {
        assert_eq!(TaskState::parse("live"), Some(TaskState::Working));
        for s in TaskState::ALL {
            assert_eq!(TaskState::parse(s.name()), Some(s));
        }
    }
}
