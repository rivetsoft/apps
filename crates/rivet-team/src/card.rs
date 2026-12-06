//! What a card on the board holds beside its title, its Rivet and its column: an id, a priority,
//! a due day, notes, who made it and when, the line it came from, what a Needs you card waits
//! for, and the moves it has made. All of it is data: the block's words are read against fixed
//! forms ([Due::from_words], [Priority::parse]) and against the time the desk is given
//! ([Clock]), never the computer's clock read inside a parser.

use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime, NaiveTime, TimeZone};
use serde_json::{Value, json};

use crate::desk::{Task, TaskState};

/// Moves a card remembers, the newest. Older ones are forgotten.
pub const HISTORY_MAX: usize = 20;
/// A card's notes, in characters. The oldest lines go first when a new one doesn't fit.
pub const NOTES_MAX: usize = 2000;
/// A note or a question written in a block, in characters. The rest is cut.
pub const NOTE_MAX: usize = 200;
/// Cards listed in a Rivet's turn. The rest are counted.
pub const LISTED_MAX: usize = 8;

/// How much a card matters. Most have none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Priority {
    #[default]
    None,
    Low,
    High,
    Urgent,
}

impl Priority {
    pub const ALL: [Priority; 4] = [Priority::None, Priority::Low, Priority::High, Priority::Urgent];

    /// Its word in the file and in a block; empty for none.
    pub fn name(self) -> &'static str {
        match self {
            Priority::None => "",
            Priority::Low => "low",
            Priority::High => "high",
            Priority::Urgent => "urgent",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Priority::None => "None",
            Priority::Low => "Low",
            Priority::High => "High",
            Priority::Urgent => "Urgent",
        }
    }

    /// A word a Rivet wrote: "high", "urgent", "low", and "none" or "normal" to take one off.
    pub fn parse(word: &str) -> Option<Priority> {
        match word {
            "none" | "normal" => Some(Priority::None),
            "low" => Some(Priority::Low),
            "high" => Some(Priority::High),
            "urgent" => Some(Priority::Urgent),
            _ => None,
        }
    }

    /// Where it sorts, the most pressing highest: a low card sits under one with no priority.
    pub fn rank(self) -> u8 {
        match self {
            Priority::Low => 0,
            Priority::None => 1,
            Priority::High => 2,
            Priority::Urgent => 3,
        }
    }
}

/// When a card is due: a day on the person's calendar, and a time on their clock when one was
/// given. Like a routine's schedule it is wall-clock time, never an instant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Due {
    pub day: NaiveDate,
    pub time: Option<NaiveTime>,
}

impl Due {
    /// As the file and the server's JSON keep it: "2026-12-10" or "2026-12-10 14:00".
    pub fn text(&self) -> String {
        match self.time {
            Some(t) => format!("{} {}", self.day.format("%Y-%m-%d"), t.format("%H:%M")),
            None => self.day.format("%Y-%m-%d").to_string(),
        }
    }

    pub fn parse(s: &str) -> Option<Due> {
        let (day, time) = match s.trim().split_once(' ') {
            Some((d, t)) => (d, Some(NaiveTime::parse_from_str(t.trim(), "%H:%M").ok()?)),
            None => (s.trim(), None),
        };
        Some(Due { day: NaiveDate::parse_from_str(day, "%Y-%m-%d").ok()?, time })
    }

    /// Past due at `now` on the person's clock: after its time, or after its day when it has
    /// no time.
    pub fn late(&self, now: NaiveDateTime) -> bool {
        match self.time {
            Some(t) => now > self.day.and_time(t),
            None => now.date() > self.day,
        }
    }

    /// Reads what a Rivet wrote after "due": "today", "tomorrow", "Friday", "Dec 10",
    /// "December 10 2026", "2026-12-10", each with a time after it or not ("Dec 10 14:00",
    /// "tomorrow at 9am"). A weekday is the next one, today included. A date with no year is
    /// this year's when that is ahead or up to 60 days back, so a Rivet can name a day just
    /// missed, and next year's otherwise. Anything else is no date.
    pub fn from_words(words: &str, today: NaiveDate) -> Option<Due> {
        let words = words.trim().trim_end_matches('.').to_lowercase().replace(',', " ");
        let words: Vec<&str> = words.split_whitespace().filter(|w| !matches!(*w, "on" | "by" | "the")).collect();
        let timed = |w: &str| w.contains(':') || w.ends_with("am") || w.ends_with("pm") || matches!(w, "noon" | "midday" | "midnight");
        let (day, time) = match words.iter().position(|w| *w == "at") {
            Some(i) => (&words[..i], Some(crate::routines::time_words(&words[i + 1..].join(" "))?)),
            None => match words.split_last() {
                Some((last, rest)) if !rest.is_empty() && timed(last) => (rest, Some(crate::routines::time_words(last)?)),
                _ => (&words[..], None),
            },
        };
        let day = match day {
            ["today"] => today,
            ["tomorrow"] => today + Duration::days(1),
            [one] if crate::routines::weekday_word(one).is_some() => {
                let ahead = (7 + crate::routines::weekday_word(one)?.num_days_from_monday() - today.weekday().num_days_from_monday()) % 7;
                today + Duration::days(ahead.into())
            }
            day => crate::routines::date_words(day, today - Duration::days(60))?,
        };
        ((day.year() - today.year()).abs() <= 10).then_some(Due { day, time })
    }

    /// As a card shows it: "Today", "Tomorrow", "Yesterday", the weekday within the week ahead,
    /// else the date, with its year when that isn't this one; and its time after it when it has one.
    pub fn shown(&self, today: NaiveDate) -> String {
        let day = match (self.day - today).num_days() {
            0 => "Today".to_string(),
            1 => "Tomorrow".to_string(),
            -1 => "Yesterday".to_string(),
            2..=6 => self.day.format("%A").to_string(),
            _ if self.day.year() == today.year() => self.day.format("%b %-d").to_string(),
            _ => self.day.format("%b %-d, %Y").to_string(),
        };
        match self.time {
            Some(t) => format!("{day} {}", crate::routines::clock(t)),
            None => day,
        }
    }

    /// As a Rivet is told it, in words [Due::from_words] reads back: "today", "tomorrow 14:00",
    /// "Dec 10", and with its year when that isn't this one.
    pub fn said(&self, today: NaiveDate) -> String {
        let day = match (self.day - today).num_days() {
            0 => "today".to_string(),
            1 => "tomorrow".to_string(),
            _ if self.day.year() == today.year() => self.day.format("%b %-d").to_string(),
            _ => self.day.format("%b %-d %Y").to_string(),
        };
        match self.time {
            Some(t) => format!("{day} {}", t.format("%H:%M")),
            None => day,
        }
    }
}

/// Who made a card or moved it. Cards from before this was kept don't say.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Who {
    #[default]
    Unknown,
    /// The person whose board it is.
    Person,
    /// A Rivet, by name.
    Rivet(String),
    /// Someone a room is shared with, by the name they joined under. A build from before
    /// guests were kept reads one as not known.
    Guest(String),
}

impl Who {
    fn record(&self) -> String {
        match self {
            Who::Unknown => String::new(),
            Who::Person => "person".into(),
            Who::Rivet(name) => format!("rivet:{}", name.replace(char::is_control, " ")),
            Who::Guest(name) => format!("guest:{}", name.replace(char::is_control, " ")),
        }
    }

    fn parse(s: &str) -> Who {
        match s.split_once(':') {
            Some(("rivet", name)) if !name.is_empty() => Who::Rivet(name.to_string()),
            Some(("guest", name)) if !name.is_empty() => Who::Guest(name.to_string()),
            _ if s == "person" => Who::Person,
            _ => Who::Unknown,
        }
    }

    /// Reads [Who::json] back.
    pub fn from_json(v: &Value) -> Who {
        match (v["who"].as_str(), v["name"].as_str()) {
            (Some("person"), _) => Who::Person,
            (Some("rivet"), Some(name)) if !name.is_empty() => Who::Rivet(name.to_string()),
            (Some("guest"), Some(name)) if !name.is_empty() => Who::Guest(name.to_string()),
            _ => Who::Unknown,
        }
    }

    /// For the server's JSON: null when not known, else who ("person", "rivet" or "guest") and
    /// a Rivet's or a guest's name.
    pub fn json(&self) -> Value {
        match self {
            Who::Unknown => Value::Null,
            Who::Person => json!({ "who": "person" }),
            Who::Rivet(name) => json!({ "who": "rivet", "name": name }),
            Who::Guest(name) => json!({ "who": "guest", "name": name }),
        }
    }

    pub fn is_rivet(&self, name: &str) -> bool {
        matches!(self, Who::Rivet(n) if n == name)
    }
}

/// What a step in a card's history was: a move between columns, or a change to the card
/// where it sat. The person's changes are kept; a Rivet's are in its own words in the chat.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Change {
    #[default]
    Moved,
    Title,
    Notes,
    /// The priority it was given.
    Priority(Priority),
    /// The due day it was given, or None when that was taken off.
    Due(Option<Due>),
    /// The Rivet it was given to, by name.
    Rivet(String),
}

impl Change {
    /// As the file and the server's JSON keep it: empty for a move, else "title", "notes",
    /// "priority:high", "due:2026-12-10" or "rivet:Ada".
    pub fn record(&self) -> String {
        match self {
            Change::Moved => String::new(),
            Change::Title => "title".into(),
            Change::Notes => "notes".into(),
            Change::Priority(p) => format!("priority:{}", p.name()),
            Change::Due(d) => format!("due:{}", d.map(|d| d.text()).unwrap_or_default()),
            Change::Rivet(name) => format!("rivet:{}", name.replace(char::is_control, " ")),
        }
    }

    /// Reads it back. Words a newer build wrote read as a move.
    pub fn parse(s: &str) -> Change {
        match s.split_once(':') {
            Some(("priority", p)) => Priority::ALL.into_iter().find(|x| x.name() == p).map(Change::Priority).unwrap_or_default(),
            Some(("due", "")) => Change::Due(None),
            Some(("due", d)) => Due::parse(d).map(|d| Change::Due(Some(d))).unwrap_or_default(),
            Some(("rivet", name)) if !name.is_empty() => Change::Rivet(name.to_string()),
            _ if s == "title" => Change::Title,
            _ if s == "notes" => Change::Notes,
            _ => Change::Moved,
        }
    }
}

/// One step in a card's history: a move from a column to another, or a change ([Change]) in
/// the column it was in, when `from` and `to` are the same. `at` is seconds since 1970, 0
/// when not known.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub from: TaskState,
    pub to: TaskState,
    pub by: Who,
    pub at: u64,
    pub what: Change,
}

/// The time the board works with: the instant, and the day and time on the person's clock.
/// The desk is given one ([`crate::desk::Desk::clock`]), so nothing that reads a block or a
/// file asks the computer what time it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clock {
    /// Seconds since 1970.
    pub at: u64,
    pub local: NaiveDateTime,
}

impl Clock {
    /// This computer's time, in its own zone.
    pub fn system() -> Clock {
        Clock::in_zone(crate::desk::now(), &crate::routines::local_zone())
    }

    /// An instant as a zone's clock shows it. A zone this build doesn't know reads as UTC.
    pub fn in_zone(at: u64, zone: &str) -> Clock {
        let local = crate::routines::zone(zone).timestamp_opt(at as i64, 0).single().map(|d| d.naive_local()).unwrap_or_default();
        Clock { at, local }
    }

    /// A time set by hand, for a test or a screenshot: that day and time on the person's
    /// clock, in UTC. A date there isn't is 1970's first day.
    pub fn set(year: i32, month: u32, day: u32, hour: u32, minute: u32) -> Clock {
        let local = NaiveDate::from_ymd_opt(year, month, day).and_then(|d| d.and_hms_opt(hour, minute, 0)).unwrap_or_default();
        Clock { at: local.and_utc().timestamp().max(0) as u64, local }
    }

    pub fn today(&self) -> NaiveDate {
        self.local.date()
    }
}

/// The separators inside a card's history in the file: between moves, and between a move's parts.
const STEPS: char = '\u{1d}';
const PARTS: char = '\u{1c}';

impl Task {
    /// Moves the card to a column and remembers the move. False when it was there already.
    /// What a Needs you card waited for goes when it leaves that column.
    pub fn move_to(&mut self, to: TaskState, by: Who, at: u64) -> bool {
        if self.state == to {
            return false;
        }
        self.remember(Step { from: self.state, to, by, at, what: Change::Moved });
        self.state = to;
        self.moved = at;
        if to != TaskState::NeedsYou {
            self.waiting.clear();
        }
        true
    }

    /// Adds a step to the history, which keeps the newest [HISTORY_MAX].
    pub(crate) fn remember(&mut self, step: Step) {
        self.history.push(step);
        let over = self.history.len().saturating_sub(HISTORY_MAX);
        self.history.drain(..over);
    }

    /// How long the card has been in its column at `now`, in seconds. None when that isn't known.
    pub fn in_column(&self, now: u64) -> Option<u64> {
        (self.moved != 0).then(|| now.saturating_sub(self.moved))
    }

    /// Adds a line to the notes, unless it is the last line already. Past [NOTES_MAX] the
    /// oldest lines go. False when nothing changed.
    pub fn add_note(&mut self, note: &str) -> bool {
        let note = note.trim();
        if note.is_empty() || self.notes.lines().last() == Some(note) {
            return false;
        }
        if !self.notes.is_empty() {
            self.notes.push('\n');
        }
        self.notes.push_str(note);
        while self.notes.chars().count() > NOTES_MAX {
            match self.notes.split_once('\n') {
                Some((_, rest)) => self.notes = rest.to_string(),
                None => self.notes = self.notes.chars().take(NOTES_MAX).collect(),
            }
        }
        true
    }

    /// Open and past its due day or time, at `now` on the person's clock.
    pub fn late(&self, now: NaiveDateTime) -> bool {
        self.state != TaskState::Done && self.due.is_some_and(|d| d.late(now))
    }

    /// The card for the server's board. `title`, `rivet`, `state`, `column` and `conv` are the
    /// keys the board has always had; the rest came with the card's details. Times are seconds
    /// since 1970 and null when not known, `due` is "2026-12-10" or "2026-12-10 14:00" on the
    /// person's clock, and `line` is the place in `conv` the card came from.
    pub fn json(&self) -> Value {
        let time = |t: u64| if t == 0 { Value::Null } else { json!(t) };
        let history: Vec<Value> = self.history.iter().map(|s| json!({ "from": s.from.name(), "to": s.to.name(), "by": s.by.json(), "at": time(s.at), "what": s.what.record() })).collect();
        json!({
            "title": self.title,
            "rivet": self.rivet,
            "state": self.state.name(),
            "column": self.state.label(),
            "conv": self.conv,
            "id": self.id,
            "priority": self.priority.name(),
            "due": self.due.map(|d| d.text()),
            "notes": self.notes,
            "by": self.by.json(),
            "made": time(self.made),
            "moved": time(self.moved),
            "line": self.line,
            "waiting": self.waiting,
            "history": history,
            "told": self.told.map(|d| d.text()),
        })
    }

    /// Reads a card of the server's board ([Task::json]). A card needs its title and its
    /// column; anything else it doesn't say, or says in a way that doesn't read, is left at
    /// nothing, so a board from a server before the details is still a board.
    pub fn from_json(v: &Value) -> Option<Task> {
        let text = |key: &str| v[key].as_str().unwrap_or_default().to_string();
        let history: Vec<Step> = v["history"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|s| Some(Step { from: TaskState::parse(s["from"].as_str()?)?, to: TaskState::parse(s["to"].as_str()?)?, by: Who::from_json(&s["by"]), at: s["at"].as_u64().unwrap_or(0), what: Change::parse(s["what"].as_str().unwrap_or_default()) }))
            .collect();
        Some(Task {
            title: v["title"].as_str()?.to_string(),
            rivet: text("rivet"),
            state: TaskState::parse(v["state"].as_str()?)?,
            conv: text("conv"),
            id: Some(text("id")).filter(|id| safe_id(id)).unwrap_or_default(),
            priority: Priority::ALL.into_iter().find(|p| p.name() == text("priority")).unwrap_or_default(),
            due: v["due"].as_str().and_then(Due::parse),
            notes: text("notes"),
            by: Who::from_json(&v["by"]),
            made: v["made"].as_u64().unwrap_or(0),
            moved: v["moved"].as_u64().unwrap_or(0),
            line: v["line"].as_u64().map(|l| l as usize),
            waiting: text("waiting"),
            history: history[history.len().saturating_sub(HISTORY_MAX)..].to_vec(),
            told: v["told"].as_str().and_then(Due::parse),
        })
    }

    /// What the tasks file keeps after the four fields it has always had, in order: the id,
    /// priority, due day, who made it, when it was made and last moved, its line, what it waits
    /// for, its notes, its history, and the due day the person was told it is late for.
    pub(crate) fn record_more(&self) -> Vec<String> {
        let number = |n: u64| if n == 0 { String::new() } else { n.to_string() };
        let history: Vec<String> = self.history.iter().map(|s| [s.from.name().to_string(), s.to.name().to_string(), s.by.record(), number(s.at), s.what.record()].join(&PARTS.to_string())).collect();
        vec![
            self.id.clone(),
            self.priority.name().to_string(),
            self.due.map(|d| d.text()).unwrap_or_default(),
            self.by.record(),
            number(self.made),
            number(self.moved),
            self.line.map(|l| l.to_string()).unwrap_or_default(),
            self.waiting.clone(),
            crate::store::keep_breaks(&self.notes),
            history.join(&STEPS.to_string()),
            self.told.map(|d| d.text()).unwrap_or_default(),
        ]
    }

    /// Reads those fields back. Each is optional, and one that doesn't read is left at nothing,
    /// so a line from before them, or cut short, is still a card.
    pub(crate) fn read_more(&mut self, more: &[&str]) {
        let get = |i: usize| more.get(i).copied().unwrap_or_default();
        self.id = Some(get(0)).filter(|id| safe_id(id)).unwrap_or_default().to_string();
        self.priority = Priority::ALL.into_iter().find(|p| p.name() == get(1)).unwrap_or_default();
        self.due = Due::parse(get(2));
        self.by = Who::parse(get(3));
        self.made = get(4).parse().unwrap_or(0);
        self.moved = get(5).parse().unwrap_or(0);
        self.line = get(6).parse().ok();
        self.waiting = get(7).to_string();
        self.notes = crate::store::breaks_back(get(8));
        let steps: Vec<Step> = get(9)
            .split(STEPS)
            .filter_map(|s| {
                let p: Vec<&str> = s.split(PARTS).collect();
                Some(Step { from: TaskState::parse(p.first()?)?, to: TaskState::parse(p.get(1)?)?, by: Who::parse(p.get(2).unwrap_or(&"")), at: p.get(3).and_then(|a| a.parse().ok()).unwrap_or(0), what: Change::parse(p.get(4).unwrap_or(&"")) })
            })
            .collect();
        self.history = steps[steps.len().saturating_sub(HISTORY_MAX)..].to_vec();
        self.told = Due::parse(get(10));
    }
}

/// An id as this module makes them: a few letters and digits, nothing a path or a query minds.
fn safe_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 32 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

/// A new card's id: ten hex digits from what the card is and when it was made, tried again
/// until `taken` doesn't know it. The same card in the same file gets the same id.
pub fn fresh_id(taken: impl Fn(&str) -> bool, title: &str, rivet: &str, conv: &str, made: u64) -> String {
    let mut n = 0u32;
    loop {
        // FNV-1a, written out so the id doesn't change with the compiler's own hasher.
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for part in [title.as_bytes(), rivet.as_bytes(), conv.as_bytes(), &made.to_le_bytes(), &n.to_le_bytes()] {
            for byte in part.iter().chain(&[0xff]) {
                hash = (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3);
            }
        }
        let id = format!("{:010x}", hash & 0xff_ffff_ffff);
        if !taken(&id) {
            return id;
        }
        n += 1;
    }
}

/// Gives an id to each card without one, and a new one to a card whose id another card above
/// it has. Cards from before ids get theirs here, the same each time the file loads.
pub fn give_ids(tasks: &mut [Task]) {
    for i in 0..tasks.len() {
        if !tasks[i].id.is_empty() && !tasks[..i].iter().any(|t| t.id == tasks[i].id) {
            continue;
        }
        let t = &tasks[i];
        let id = fresh_id(|id| tasks.iter().any(|t| t.id == id), &t.title, &t.rivet, &t.conv, t.made);
        tasks[i].id = id;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn due(y: i32, m: u32, d: u32, time: Option<(u32, u32)>) -> Option<Due> {
        Some(Due { day: day(y, m, d), time: time.map(|(h, min)| NaiveTime::from_hms_opt(h, min, 0).unwrap()) })
    }

    #[test]
    fn a_due_date_is_read_in_a_few_fixed_forms_against_the_day_given() {
        // A Saturday.
        let today = day(2026, 12, 5);
        for (words, want) in [
            ("Dec 10", due(2026, 12, 10, None)),
            ("december 10", due(2026, 12, 10, None)),
            ("December 10, 2026", due(2026, 12, 10, None)),
            ("10 Dec", due(2026, 12, 10, None)),
            ("2026-12-10", due(2026, 12, 10, None)),
            ("Dec 10 14:00", due(2026, 12, 10, Some((14, 0)))),
            ("2026-12-10 09:30", due(2026, 12, 10, Some((9, 30)))),
            ("Dec 10 at 2pm", due(2026, 12, 10, Some((14, 0)))),
            ("today", due(2026, 12, 5, None)),
            ("today 17:00", due(2026, 12, 5, Some((17, 0)))),
            ("tomorrow", due(2026, 12, 6, None)),
            ("tomorrow at 9am", due(2026, 12, 6, Some((9, 0)))),
            ("Friday", due(2026, 12, 11, None)),
            ("by Monday", due(2026, 12, 7, None)),
            ("Saturday", due(2026, 12, 5, None)),
            ("Dec 1", due(2026, 12, 1, None)),
            ("Jan 3", due(2027, 1, 3, None)),
            ("Mar 1", due(2027, 3, 1, None)),
            ("Mar 1 2026", due(2026, 3, 1, None)),
        ] {
            assert_eq!(Due::from_words(words, today), want, "{words}");
        }
        for no in ["", "soon", "next week", "14:00", "Dec 40", "Dec 10 25:00", "Dec 10 at lunch", "2099-01-01", "$(date)", "Dec 10; rm -rf ~"] {
            assert_eq!(Due::from_words(no, today), None, "{no}");
        }
        assert_eq!(Due::from_words("Dec 20", day(2027, 1, 10)), due(2026, 12, 20, None), "a day just missed, across the new year");
        assert_eq!(Due::from_words("Jan 20", day(2027, 1, 10)), due(2027, 1, 20, None));
    }

    #[test]
    fn a_due_date_is_said_in_words_that_read_back() {
        let today = day(2026, 12, 5);
        for (d, said) in [(due(2026, 12, 5, None), "today"), (due(2026, 12, 6, Some((14, 0))), "tomorrow 14:00"), (due(2026, 12, 10, None), "Dec 10"), (due(2026, 12, 1, Some((9, 5))), "Dec 1 09:05"), (due(2027, 1, 3, None), "Jan 3 2027")] {
            let d = d.unwrap();
            assert_eq!(d.said(today), said);
            assert_eq!(Due::from_words(said, today), Some(d), "{said}");
            assert_eq!(Due::parse(&d.text()), Some(d), "and the file's form reads back");
        }
        assert_eq!(due(2026, 12, 10, Some((14, 0))).unwrap().text(), "2026-12-10 14:00");
        assert_eq!(Due::parse("Dec 10"), None, "the file holds only the one form");
    }

    #[test]
    fn a_card_is_late_after_its_day_or_its_time() {
        let at = |d: u32, h: u32| day(2026, 12, d).and_hms_opt(h, 0, 0).unwrap();
        let by_day = due(2026, 12, 10, None).unwrap();
        assert!(!by_day.late(at(10, 23)), "all of its day counts");
        assert!(by_day.late(at(11, 0)));
        let by_time = due(2026, 12, 10, Some((14, 0))).unwrap();
        assert!(!by_time.late(at(10, 14)) && by_time.late(at(10, 15)));
        let mut card = Task { due: Some(by_day), ..Task::default() };
        assert!(card.late(at(12, 9)));
        card.state = TaskState::Done;
        assert!(!card.late(at(12, 9)), "a finished card is never late");
        assert!(!Task::default().late(at(12, 9)), "nor one with no due day");
    }

    #[test]
    fn a_card_remembers_its_newest_moves_and_who_made_them() {
        let mut card = Task::default();
        assert!(!card.move_to(TaskState::ToDo, Who::Person, 5), "staying put is no move");
        assert!(card.history.is_empty());
        for n in 0..(HISTORY_MAX as u64 + 5) {
            let to = if n % 2 == 0 { TaskState::Working } else { TaskState::ToDo };
            assert!(card.move_to(to, Who::Rivet("Ada".into()), 100 + n));
        }
        assert_eq!(card.history.len(), HISTORY_MAX, "kept to a length");
        assert_eq!(card.history[0].at, 105, "the oldest go first");
        assert_eq!(card.history.last(), Some(&Step { from: TaskState::ToDo, to: TaskState::Working, by: Who::Rivet("Ada".into()), at: 124, what: Change::Moved }));
        assert_eq!(card.moved, 124);
        card.move_to(TaskState::NeedsYou, Who::Rivet("Ada".into()), 130);
        card.waiting = "Which card?".into();
        card.move_to(TaskState::Working, Who::Person, 140);
        assert_eq!(card.waiting, "", "an answered card waits for nothing");
    }

    #[test]
    fn notes_keep_their_newest_lines() {
        let mut card = Task::default();
        assert!(card.add_note("Half the form is done"));
        assert!(!card.add_note(" Half the form is done "), "the same line twice is one line");
        assert!(card.add_note("The form is live"));
        assert_eq!(card.notes, "Half the form is done\nThe form is live");
        for n in 0..40 {
            card.add_note(&format!("{n} {}", "x".repeat(NOTE_MAX - 4)));
        }
        assert!(card.notes.chars().count() <= NOTES_MAX);
        assert!(card.notes.ends_with(&"x".repeat(NOTE_MAX - 4)) && card.notes.lines().last().unwrap().starts_with("39 "), "the newest stay");
        assert!(!card.notes.contains("Half the form"), "the oldest go");
    }

    #[test]
    fn a_due_day_shows_in_the_words_people_use() {
        // Saturday 5 December 2026.
        let today = day(2026, 12, 5);
        let shown = |y, m, d, time| due(y, m, d, time).unwrap().shown(today);
        assert_eq!(shown(2026, 12, 5, None), "Today");
        assert_eq!(shown(2026, 12, 5, Some((14, 0))), "Today 14:00");
        assert_eq!(shown(2026, 12, 6, Some((9, 5))), "Tomorrow 9:05");
        assert_eq!(shown(2026, 12, 4, None), "Yesterday");
        assert_eq!(shown(2026, 12, 7, None), "Monday");
        assert_eq!(shown(2026, 12, 11, None), "Friday", "the weekday through the sixth day ahead");
        assert_eq!(shown(2026, 12, 12, None), "Dec 12", "a week ahead is a date, so it isn't taken for today's weekday");
        assert_eq!(shown(2026, 12, 3, None), "Dec 3", "and so is a day past");
        assert_eq!(shown(2027, 1, 2, Some((8, 0))), "Jan 2, 2027 8:00");
    }

    #[test]
    fn ids_differ_for_like_cards_and_come_out_the_same_each_time() {
        let card = |title: &str| Task { title: title.into(), rivet: "Ada".into(), conv: "chat:ada".into(), ..Task::default() };
        let mut cards = vec![card("Write the invite"), card("Write the invite"), card("Book the table")];
        give_ids(&mut cards);
        let ids: Vec<String> = cards.iter().map(|t| t.id.clone()).collect();
        assert!(ids.iter().all(|id| safe_id(id) && id.len() == 10), "{ids:?}");
        assert!(ids[0] != ids[1] && ids[1] != ids[2] && ids[0] != ids[2], "{ids:?}");
        let mut again = vec![card("Write the invite"), card("Write the invite"), card("Book the table")];
        give_ids(&mut again);
        assert_eq!(again.iter().map(|t| t.id.clone()).collect::<Vec<_>>(), ids, "the same file gives the same ids");
        give_ids(&mut cards);
        assert_eq!(cards.iter().map(|t| t.id.clone()).collect::<Vec<_>>(), ids, "a card with an id keeps it");
        cards[2].id = ids[0].clone();
        give_ids(&mut cards);
        assert!(cards[2].id != ids[0] && cards[0].id == ids[0], "an id two cards have stays with the first");
        assert_eq!(ids[0], "bc244c2a9f", "and a new build makes the same id from the same card");
    }

    #[test]
    fn the_boards_json_keeps_its_first_keys_and_adds_the_rest() {
        let mut card = Task { title: "Write the invite".into(), rivet: "Ada".into(), state: TaskState::ToDo, conv: "room:sams-birthday".into(), id: "abc123".into(), ..Task::default() };
        let v = card.json();
        for (key, want) in [("title", json!("Write the invite")), ("rivet", json!("Ada")), ("state", json!("todo")), ("column", json!("To do")), ("conv", json!("room:sams-birthday"))] {
            assert_eq!(v[key], want, "{key}");
        }
        assert_eq!(
            v,
            json!({ "title": "Write the invite", "rivet": "Ada", "state": "todo", "column": "To do", "conv": "room:sams-birthday", "id": "abc123", "priority": "", "due": null, "notes": "", "by": null, "made": null, "moved": null, "line": null, "waiting": "", "history": [], "told": null }),
            "a card from before says nothing it doesn't know"
        );
        card.priority = Priority::High;
        card.due = due(2026, 12, 10, Some((14, 0)));
        card.by = Who::Rivet("Nova".into());
        card.made = 100;
        card.line = Some(3);
        card.move_to(TaskState::NeedsYou, Who::Rivet("Ada".into()), 200);
        card.waiting = "Which card?".into();
        let v = card.json();
        assert_eq!((&v["priority"], &v["due"], &v["by"], &v["made"], &v["moved"], &v["line"], &v["waiting"]), (&json!("high"), &json!("2026-12-10 14:00"), &json!({ "who": "rivet", "name": "Nova" }), &json!(100), &json!(200), &json!(3), &json!("Which card?")));
        assert_eq!(v["history"], json!([{ "from": "todo", "to": "needs", "by": { "who": "rivet", "name": "Ada" }, "at": 200, "what": "" }]));
        assert_eq!((&v["state"], &v["column"]), (&json!("needs"), &json!("Needs you")));
    }

    #[test]
    fn a_guest_who_made_a_card_is_kept_and_an_older_build_reads_no_one() {
        let mut card = Task { title: "Find a dinner place".into(), rivet: "Kai".into(), state: TaskState::ToDo, conv: "room:trip".into(), id: "abc123".into(), by: Who::Guest("Sam".into()), ..Task::default() };
        card.move_to(TaskState::Working, Who::Guest("Sam\n(guest)".into()), 10);
        let v = card.json();
        assert_eq!(v["by"], json!({ "who": "guest", "name": "Sam" }));
        assert_eq!(Task::from_json(&v).map(|t| t.by), Some(Who::Guest("Sam".into())));
        let more = card.record_more();
        assert_eq!(more[3], "guest:Sam");
        let mut back = Task::default();
        back.read_more(&more.iter().map(String::as_str).collect::<Vec<_>>());
        assert_eq!((back.by, back.history[0].by.clone()), (Who::Guest("Sam".into()), Who::Guest("Sam (guest)".into())));
        // What a build from before guests does with the same words: a name it has no kind for.
        assert_eq!(Who::parse("visitor:Sam"), Who::Unknown);
        assert_eq!(Who::from_json(&json!({ "who": "visitor", "name": "Sam" })), Who::Unknown);
        assert!(!Who::Guest("Ada".into()).is_rivet("Ada"), "a guest with a Rivet's name is no Rivet");
    }

    #[test]
    fn a_time_set_by_hand_is_that_day_on_the_persons_clock() {
        let clock = Clock::set(2026, 12, 5, 12, 0);
        assert_eq!((clock.today(), clock.at), (day(2026, 12, 5), 1_796_472_000));
        assert_eq!(Clock::in_zone(clock.at, "America/New_York").local, day(2026, 12, 5).and_hms_opt(7, 0, 0).unwrap(), "an instant reads as its zone's clock shows it");
    }
}
