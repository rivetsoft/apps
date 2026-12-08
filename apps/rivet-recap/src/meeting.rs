//! Meetings on disk: a folder each in `~/.local/share/rivet-recap/meetings`, named by when it
//! started and its title (`2026-12-07-1400-weekly-sync`), holding a `meeting` file of `key=value`
//! lines, a WAV file per track and `notes.md`, what was typed during the call.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use chrono::{DateTime, Datelike, Local, TimeZone};

/// Set for checks (screenshot runs): nothing is written.
pub static NO_SAVE: AtomicBool = AtomicBool::new(false);

/// Where meetings are kept.
pub fn root() -> PathBuf {
    rivet_xdg::places::data_home().join("rivet-recap/meetings")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Recording,
    /// Stopped with Stop.
    Recorded,
    /// Recap or the computer stopped while it recorded; the files are whole to their last few seconds.
    StoppedEarly,
}

impl State {
    fn key(self) -> &'static str {
        match self {
            State::Recording => "recording",
            State::Recorded => "recorded",
            State::StoppedEarly => "stopped-early",
        }
    }

    fn parse(v: &str) -> State {
        match v {
            "recording" => State::Recording,
            "stopped-early" => State::StoppedEarly,
            _ => State::Recorded,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            State::Recording => "Recording",
            State::Recorded => "Recorded",
            State::StoppedEarly => "Stopped early",
        }
    }
}

/// Where a meeting is, for the list, its page and the tray.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Recording,
    /// The better transcript is being made, this far along (0 to 1).
    Transcribing(f32),
    /// Speakers were found and wait for names.
    Naming,
    /// The transcript couldn't be made.
    Failed,
    Done,
}

impl Phase {
    /// From the meeting's state and its transcript's phase (`live`, `final`, `naming` or
    /// `failed`) and progress, when it has one. A meeting that stopped early with its transcript
    /// still live was cut off, not being transcribed.
    pub fn of(state: State, transcript: Option<(&str, f32)>) -> Phase {
        match (state, transcript) {
            (State::Recording, _) => Phase::Recording,
            (_, Some(("failed", _))) => Phase::Failed,
            (_, Some(("naming", _))) => Phase::Naming,
            (State::Recorded, Some(("live", p))) => Phase::Transcribing(p.clamp(0.0, 1.0)),
            _ => Phase::Done,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Phase::Recording => "Recording",
            Phase::Transcribing(_) => "Transcribing",
            Phase::Naming => "Needs names",
            Phase::Failed => "No transcript",
            Phase::Done => "Done",
        }
    }
}

/// The phase and progress in a meeting folder's transcript, when it has one.
pub fn transcript_phase(dir: &Path) -> Option<(String, f32)> {
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(crate::transcribe::Saved::path(dir)).ok()?).ok()?;
    Some((v["phase"].as_str().unwrap_or("live").to_string(), v["progress"].as_f64().unwrap_or(0.0) as f32))
}

/// The heading a meeting's day goes under in the list: Today, Yesterday, else the date.
pub fn day_heading(day: chrono::NaiveDate, today: chrono::NaiveDate) -> String {
    match (today - day).num_days() {
        0 => "Today".into(),
        1 => "Yesterday".into(),
        _ if day.year() == today.year() => day.format("%A %-d %B").to_string(),
        _ => day.format("%-d %B %Y").to_string(),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Meeting {
    pub dir: PathBuf,
    pub title: String,
    /// Seconds since 1970.
    pub started: i64,
    pub ended: Option<i64>,
    pub state: State,
    /// The note written into the vault, when there is one.
    pub note: String,
    /// Why the note wasn't written, when it wasn't.
    pub note_problem: String,
    /// Invitees, stored as `A|B`, from the calendar event when the recording started.
    pub people: String,
}

/// A title as part of a folder name: `weekly-sync`.
fn slug(title: &str) -> String {
    let s: String = title.to_lowercase().chars().map(|c| if c.is_alphanumeric() { c } else { '-' }).collect();
    let s = s.split('-').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-");
    let s: String = s.chars().take(40).collect();
    if s.is_empty() { "meeting".into() } else { s.trim_end_matches('-').to_string() }
}

impl Meeting {
    /// A new meeting starting now, in a folder of its own under `root`.
    pub fn new(root: &Path, title: &str, now: DateTime<Local>) -> std::io::Result<Meeting> {
        let base = format!("{}-{}", now.format("%Y-%m-%d-%H%M"), slug(title));
        let mut dir = root.join(&base);
        let mut n = 2;
        while dir.exists() {
            dir = root.join(format!("{base}-{n}"));
            n += 1;
        }
        let m = Meeting { dir, title: title.trim().to_string(), started: now.timestamp(), ended: None, state: State::Recording, note: String::new(), note_problem: String::new(), people: String::new() };
        if !NO_SAVE.load(Ordering::Relaxed) {
            std::fs::create_dir_all(&m.dir)?;
            m.save()?;
        }
        Ok(m)
    }

    pub fn load(dir: &Path) -> Option<Meeting> {
        let text = std::fs::read_to_string(dir.join("meeting")).ok()?;
        let mut m = Meeting { dir: dir.to_path_buf(), title: String::new(), started: 0, ended: None, state: State::Recorded, note: String::new(), note_problem: String::new(), people: String::new() };
        for (k, v) in text.lines().filter_map(|l| l.split_once('=')) {
            let v = v.trim();
            match k.trim() {
                "title" => m.title = v.to_string(),
                "started" => m.started = v.parse().unwrap_or(0),
                "ended" => m.ended = v.parse().ok(),
                "state" => m.state = State::parse(v),
                "note" => m.note = v.to_string(),
                "note_problem" => m.note_problem = v.to_string(),
                "people" => m.people = v.to_string(),
                _ => {}
            }
        }
        Some(m)
    }

    pub fn text(&self) -> String {
        let mut t = format!("title={}\nstarted={}\nstate={}\n", self.title.replace('\n', " "), self.started, self.state.key());
        if let Some(e) = self.ended {
            t.push_str(&format!("ended={e}\n"));
        }
        if !self.note.is_empty() {
            t.push_str(&format!("note={}\n", self.note.replace('\n', " ")));
        }
        if !self.note_problem.is_empty() {
            t.push_str(&format!("note_problem={}\n", self.note_problem.replace('\n', " ")));
        }
        if !self.people.is_empty() {
            t.push_str(&format!("people={}\n", self.people.replace('\n', " ")));
        }
        t
    }

    pub fn save(&self) -> std::io::Result<()> {
        if NO_SAVE.load(Ordering::Relaxed) {
            return Ok(());
        }
        let tmp = self.dir.join(".meeting.tmp");
        std::fs::write(&tmp, self.text())?;
        std::fs::rename(tmp, self.dir.join("meeting"))
    }

    /// Give it a new title. Its folder keeps its name, and a note already written keeps its own.
    pub fn rename(&mut self, title: &str) -> Result<(), String> {
        let t = title.split_whitespace().collect::<Vec<_>>().join(" ");
        if t.is_empty() {
            return Err("A meeting needs a title.".into());
        }
        self.title = t;
        self.save().map_err(|e| format!("Couldn't rename the meeting: {e}"))
    }

    pub fn notes_path(&self) -> PathBuf {
        self.dir.join("notes.md")
    }

    /// How long it lasted, or has lasted until `now`, in seconds.
    pub fn length(&self, now: i64) -> i64 {
        (self.ended.unwrap_or(now) - self.started).max(0)
    }

    pub fn started_local(&self) -> DateTime<Local> {
        Local.timestamp_opt(self.started, 0).single().unwrap_or_else(Local::now)
    }

    /// The WAV files it holds.
    pub fn tracks(&self) -> Vec<PathBuf> {
        let mut v: Vec<PathBuf> = std::fs::read_dir(&self.dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "wav")).collect();
        v.sort();
        v
    }

    /// Move it to the desktop's trash.
    pub fn delete(&self) -> Result<(), String> {
        if NO_SAVE.load(Ordering::Relaxed) {
            return Ok(());
        }
        rivet_xdg::trash::trash(&self.dir).map(|_| ()).map_err(|e| format!("Couldn't move {} to the trash: {e}", self.title))
    }
}

/// Every meeting, newest first.
pub fn list(root: &Path) -> Vec<Meeting> {
    let mut v: Vec<Meeting> = std::fs::read_dir(root).into_iter().flatten().flatten().filter_map(|e| Meeting::load(&e.path())).collect();
    v.sort_by(|a, b| b.started.cmp(&a.started).then_with(|| b.dir.cmp(&a.dir)));
    v
}

/// Meetings left as recording by a Recap that stopped (other than `live`): their files' sizes are
/// set from what's on disk and they're marked as stopped early. Returns how many.
pub fn recover(root: &Path, live: Option<&Path>) -> usize {
    let mut n = 0;
    for mut m in list(root).into_iter().filter(|m| m.state == State::Recording && Some(m.dir.as_path()) != live) {
        let mut end = m.started;
        for t in m.tracks() {
            let _ = rivet_capture::wav::repair(&t);
            if let Some(s) = rivet_capture::wav::seconds(&t) {
                end = end.max(m.started + s.round() as i64);
            }
        }
        m.state = State::StoppedEarly;
        m.ended = Some(end);
        if m.save().is_ok() {
            n += 1;
        }
    }
    n
}

/// A length as people say it: "42 min", "1 h 5 min", "20 s".
pub fn length_words(secs: i64) -> String {
    match secs {
        s if s < 60 => format!("{s} s"),
        s if s < 3600 => format!("{} min", s / 60),
        s => format!("{} h {} min", s / 3600, s % 3600 / 60),
    }
}

/// A running clock: "12:04", "1:02:09".
pub fn clock(secs: i64) -> String {
    if secs >= 3600 { format!("{}:{:02}:{:02}", secs / 3600, secs % 3600 / 60, secs % 60) } else { format!("{}:{:02}", secs / 60, secs % 60) }
}

/// Sample meetings for checks.
pub fn sample() -> Vec<Meeting> {
    let day = |d: u32, h: u32, m: u32| Local.with_ymd_and_hms(2026, 12, d, h, m, 0).single().map(|t| t.timestamp()).unwrap_or(0);
    let at = |dir: &str, title: &str, start: i64, mins: i64, state: State| Meeting {
        dir: PathBuf::from(format!("/home/you/.local/share/rivet-recap/meetings/{dir}")),
        title: title.into(),
        started: start,
        ended: Some(start + mins * 60),
        state,
        note: String::new(),
        note_problem: String::new(),
        people: String::new(),
    };
    vec![
        at("2026-12-07-1400-weekly-sync", "Weekly sync", day(7, 14, 0), 42, State::Recorded),
        at("2026-12-07-1030-design-review-search", "Design review: search", day(7, 10, 30), 55, State::Recorded),
        at("2026-12-04-1600-call-with-sam", "Call with Sam", day(4, 16, 0), 18, State::StoppedEarly),
        at("2026-12-03-0915-standup", "Standup", day(3, 9, 15), 12, State::Recorded),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_and_round_trip() {
        let root = std::env::temp_dir().join(format!("rivet-recap-meetings-{}", std::process::id()));
        let now = Local.with_ymd_and_hms(2026, 12, 7, 14, 0, 0).unwrap();
        let a = Meeting::new(&root, "Weekly sync: Q1 / plans", now).unwrap();
        assert!(a.dir.ends_with("2026-12-07-1400-weekly-sync-q1-plans"));
        let b = Meeting::new(&root, "Weekly sync: Q1 / plans", now).unwrap();
        assert!(b.dir.ends_with("2026-12-07-1400-weekly-sync-q1-plans-2"));
        assert_eq!(Meeting::load(&a.dir).unwrap(), a);
        assert_eq!(slug("  "), "meeting");
        let mut w = rivet_capture::wav::Writer::create(&a.dir.join("others.wav"), 16_000).unwrap();
        w.write(&vec![0u8; 32_000 * 90]).unwrap();
        drop(w);
        assert_eq!(recover(&root, Some(&b.dir)), 1);
        let a2 = Meeting::load(&a.dir).unwrap();
        assert_eq!((a2.state, a2.ended), (State::StoppedEarly, Some(a.started + 90)));
        assert_eq!(Meeting::load(&b.dir).unwrap().state, State::Recording);
        assert_eq!(list(&root).len(), 2);
    }

    #[test]
    fn phases() {
        assert_eq!(Phase::of(State::Recording, Some(("live", 0.2))), Phase::Recording);
        assert_eq!(Phase::of(State::Recorded, Some(("live", 0.5))), Phase::Transcribing(0.5));
        assert_eq!(Phase::of(State::StoppedEarly, Some(("live", 0.0))), Phase::Done);
        assert_eq!(Phase::of(State::Recorded, Some(("final", 1.0))), Phase::Done);
        assert_eq!(Phase::of(State::Recorded, Some(("naming", 1.0))), Phase::Naming);
        assert_eq!(Phase::of(State::StoppedEarly, Some(("failed", 0.0))), Phase::Failed);
        assert_eq!(Phase::of(State::Recorded, None), Phase::Done);
        assert_eq!(Phase::Transcribing(0.3).label(), "Transcribing");
    }

    #[test]
    fn renaming_keeps_the_folder() {
        let root = std::env::temp_dir().join(format!("rivet-recap-rename-{}", std::process::id()));
        let now = Local.with_ymd_and_hms(2026, 12, 7, 9, 15, 0).unwrap();
        let mut m = Meeting::new(&root, "Standup", now).unwrap();
        let dir = m.dir.clone();
        m.rename("  Standup:\n  release day ").unwrap();
        assert_eq!(m.title, "Standup: release day");
        assert_eq!(Meeting::load(&dir).unwrap().title, "Standup: release day");
        assert!(m.rename("   ").is_err());
        assert_eq!(Meeting::load(&dir).unwrap().title, "Standup: release day");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn day_headings() {
        let d = |y, m, day| chrono::NaiveDate::from_ymd_opt(y, m, day).unwrap();
        let today = d(2026, 12, 8);
        assert_eq!(day_heading(d(2026, 12, 8), today), "Today");
        assert_eq!(day_heading(d(2026, 12, 7), today), "Yesterday");
        assert_eq!(day_heading(d(2026, 12, 4), today), "Friday 4 December");
        assert_eq!(day_heading(d(2025, 12, 30), today), "30 December 2025");
    }

    #[test]
    fn lengths() {
        assert_eq!(length_words(20), "20 s");
        assert_eq!(length_words(42 * 60 + 5), "42 min");
        assert_eq!(length_words(3900), "1 h 5 min");
        assert_eq!(clock(724), "12:04");
        assert_eq!(clock(3729), "1:02:09");
    }
}
