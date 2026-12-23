//! Calendars on disk, in the layout vdirsyncer and khal use: a folder of calendars, each a
//! folder of `.ics` files with one event (and its changed occurrences) in each. A calendar's name
//! and colour are the files `displayname` and `color` beside its events. Any program that speaks
//! the layout (vdirsyncer for a CalDAV server, khal in a terminal) sees the same calendars.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use chrono::{Datelike, NaiveDate, NaiveDateTime, NaiveTime};

use crate::event::{Event, When};
use crate::expand::{Hit, hits, same_kind, wall};
use crate::ics::{self, Component, Prop};

/// One `.ics` file: the calendar component it holds, and its events.
#[derive(Clone, Debug)]
pub struct Item {
    pub path: PathBuf,
    pub mtime: Option<SystemTime>,
    /// The `VCALENDAR` around the events (its time zones and the like) without them, kept for
    /// writing back.
    pub wrapper: Component,
    pub events: Vec<Event>,
    /// Each event's start and end on this computer's clock, worked out once when it's read: a
    /// span of days then passes over thousands of events comparing times, not converting zones.
    pub spans: Vec<(NaiveDateTime, NaiveDateTime)>,
}

#[derive(Clone, Debug)]
pub struct Calendar {
    /// Its folder's name.
    pub id: String,
    pub dir: PathBuf,
    pub name: String,
    pub color: Option<[u8; 3]>,
    /// Can't be changed here (a subscription, or a folder that can't be written).
    pub read_only: bool,
    /// The address it's subscribed to, when it's a subscription.
    pub feed: Option<String>,
    /// The account it syncs with, when it's on a server.
    pub account: Option<String>,
    /// Its server says AI can't read it (the folder is marked).
    pub ai_off: bool,
    /// Shared, so a copy of the calendars (as one thread hands another) copies no events.
    pub items: Vec<std::sync::Arc<Item>>,
}

/// An occurrence on the calendar, with where its event is.
#[derive(Clone, Debug, PartialEq)]
pub struct Occurrence {
    pub cal: usize,
    pub item: usize,
    pub ev: usize,
    pub start: NaiveDateTime,
    pub end: NaiveDateTime,
    pub all_day: bool,
    /// Its start in the event's own terms, which names it among a repeating event's.
    pub original: When,
    pub repeats: bool,
    /// The other calendars the same event is in at the same time (an invitation in several
    /// people's calendars), shown as this one.
    pub also: Vec<usize>,
}

impl Occurrence {
    /// The days it covers (an all-day or overnight event covers more than one).
    pub fn days(&self) -> impl Iterator<Item = NaiveDate> {
        let first = self.start.date();
        // Ending at midnight is the day before; a moment is its one day.
        let last = if self.end > self.start { (self.end - chrono::Duration::seconds(1)).date() } else { first };
        first.iter_days().take_while(move |d| *d <= last)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Store {
    pub root: PathBuf,
    pub calendars: Vec<Calendar>,
}

/// Where Rivet keeps calendars unless told otherwise.
pub fn default_root() -> PathBuf {
    rivet_xdg::places::data_home().join("rivet-calendar")
}

fn mtime(p: &Path) -> Option<SystemTime> {
    std::fs::metadata(p).and_then(|m| m.modified()).ok()
}

/// `#rrggbb` (or `#rrggbbaa`, as some servers write).
pub fn parse_color(s: &str) -> Option<[u8; 3]> {
    let h = s.trim().trim_start_matches('#');
    if h.len() < 6 {
        return None;
    }
    let n = |i: usize| u8::from_str_radix(h.get(i..i + 2)?, 16).ok();
    Some([n(0)?, n(2)?, n(4)?])
}

fn read_item(path: &Path) -> Option<Item> {
    let text = std::fs::read_to_string(path).ok()?;
    let mut wrapper = ics::parse(&text).into_iter().find(|c| c.name == "VCALENDAR")?;
    let events: Vec<Event> = wrapper.subs("VEVENT").filter_map(Event::from_component).collect();
    // Each event keeps its own component, so the wrapper keeps only the rest (time zones and the
    // like): every write puts the events back in from the events. Held twice, a big calendar
    // took twice the memory.
    wrapper.subs.retain(|c| c.name != "VEVENT");
    let spans = events.iter().map(|e| (e.start.local(), e.end.local())).collect();
    Some(Item { path: path.to_path_buf(), mtime: mtime(path), wrapper, events, spans })
}

fn read_calendar(dir: &Path) -> Calendar {
    let mut c = read_calendar_shell(dir);
    c.items = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("ics"))).filter_map(|p| read_item(&p)).map(std::sync::Arc::new).collect();
    c.items.sort_by(|a, b| a.path.cmp(&b.path));
    c
}

/// Where an event is: its calendar, its item (file) and its place in that.
type Place = (usize, usize, usize);

/// What [`Store::search`] keeps between keystrokes, for one version of the calendars.
#[derive(Clone, Debug, Default)]
pub struct SearchMemo {
    today: Option<NaiveDate>,
    hidden: Vec<String>,
    /// The last query's words and every event they matched (calendar, item, event).
    last: Option<(Vec<String>, Vec<Place>)>,
    /// Each event's occurrence to show, once worked out.
    hits: std::collections::HashMap<Place, Option<Hit>>,
}

/// Whether every word (already in lower case) is in the event's title, place, notes or people.
fn holds_every(ev: &Event, words: &[String]) -> bool {
    let people = ev.comp.props.iter().filter(|p| p.name == "ATTENDEE" || p.name == "ORGANIZER");
    let fields: Vec<&str> = [ev.summary.as_str(), ev.location.as_str(), ev.description.as_str()].into_iter().chain(people.flat_map(|p| [p.value.as_str(), p.param("CN").unwrap_or("")])).collect();
    words.iter().all(|w| fields.iter().any(|f| holds(f, w)))
}

/// Whether `text` holds `word` (already in lower case), in any case. Nothing is copied unless
/// the word has letters outside ASCII, whose case only a full lowering finds.
fn holds(text: &str, word: &str) -> bool {
    if !word.is_ascii() {
        return text.to_lowercase().contains(word);
    }
    let (t, w) = (text.as_bytes(), word.as_bytes());
    let Some(&first) = w.first() else { return true };
    memchr::memchr2_iter(first, first.to_ascii_uppercase(), t).any(|i| t.get(i..i + w.len()).is_some_and(|s| s.eq_ignore_ascii_case(w)))
}

/// A file name for an event: its UID, with what can't go in a name replaced.
pub(crate) fn file_name(uid: &str) -> String {
    let safe: String = uid.chars().map(|c| if c.is_ascii_alphanumeric() || "-_.@".contains(c) { c } else { '_' }).collect();
    if !safe.is_empty() && safe == uid && safe.len() <= 120 {
        return format!("{safe}.ics");
    }
    // Cut short or changed, two UIDs could come to one name (Outlook's long ones differ only at
    // the end), so the name ends in a number made from the whole UID (FNV-1a).
    let whole = uid.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3));
    format!("{}-{whole:016x}.ics", safe.chars().take(100).collect::<String>())
}

/// The series' rule after its start moved from `was` to `now`: the day it names moves with the
/// start when it named the start's own, and its last date (`UNTIL`) moves as far.
fn moved_rule(rule: &str, was: &When, now: &When) -> String {
    let (a, b) = (wall(was, was.zone()), wall(now, now.zone()));
    const DAYS: [&str; 7] = ["MO", "TU", "WE", "TH", "FR", "SA", "SU"];
    let weekday = |t: NaiveDateTime| DAYS[t.weekday().num_days_from_monday() as usize];
    let rule = rule.trim().trim_start_matches("RRULE:").to_ascii_uppercase();
    let weekly = rule.split(';').any(|p| p == "FREQ=WEEKLY");
    rule.split(';')
        .filter(|p| !p.is_empty())
        .map(|part| match part.split_once('=') {
            Some(("BYDAY", d)) if weekly && d == weekday(a) => format!("BYDAY={}", weekday(b)),
            Some(("BYMONTHDAY", d)) if d.parse() == Ok(a.day()) => format!("BYMONTHDAY={}", b.day()),
            Some(("BYMONTH", m)) if m.parse() == Ok(a.month()) => format!("BYMONTH={}", b.month()),
            Some(("UNTIL", u)) => match When::parse(u, None) {
                Some(When::Date(d)) => format!("UNTIL={}", (d + (b.date() - a.date())).format("%Y%m%d")),
                Some(When::Utc(t)) => format!("UNTIL={}", (t + (b - a)).format("%Y%m%dT%H%M%SZ")),
                Some(u) => format!("UNTIL={}", (wall(&u, was.zone()) + (b - a)).format("%Y%m%dT%H%M%S")),
                None => part.to_string(),
            },
            _ => part.to_string(),
        })
        .collect::<Vec<_>>()
        .join(";")
}

/// Write a file whole or not at all: to a new file beside it, then moved over it.
pub fn write_atomic(path: &Path, text: &str) -> std::io::Result<()> {
    let tmp = path.with_extension("ics.tmp");
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, path)
}

impl Store {
    /// The calendars under `root` (each folder in it is one). A missing root has none.
    pub fn open(root: &Path) -> Store {
        let mut s = Store { root: root.to_path_buf(), calendars: Vec::new() };
        s.reload();
        s
    }

    /// Read the calendars again: only files that changed are read again.
    pub fn reload(&mut self) {
        let mut dirs: Vec<PathBuf> = std::fs::read_dir(&self.root).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir() && !p.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.'))).collect();
        dirs.sort();
        let old = std::mem::take(&mut self.calendars);
        for dir in dirs {
            let mut cal = match old.iter().find(|c| c.dir == dir) {
                Some(prev) => read_calendar_meta(&dir, prev),
                None => read_calendar(&dir),
            };
            cal.items.sort_by(|a, b| a.path.cmp(&b.path));
            self.calendars.push(cal);
        }
        // Named calendars first by name, the rest after.
        self.calendars.sort_by_key(|c| c.name.to_lowercase());
    }

    /// The calendar folders' own times, and those of their names and colours, in one number. A
    /// file added, removed or put in place of another (as saving here, vdirsyncer and most
    /// editors do) changes its folder's time, so this sees nearly every change for a stat per
    /// calendar; a file written over where it stands doesn't, and only `stamp` sees that.
    pub fn folder_stamp(root: &Path) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        mtime(root).hash(&mut h);
        for d in std::fs::read_dir(root).into_iter().flatten().flatten() {
            let dir = d.path();
            dir.hash(&mut h);
            mtime(&dir).hash(&mut h);
            mtime(&dir.join("displayname")).hash(&mut h);
            mtime(&dir.join("color")).hash(&mut h);
        }
        h.finish()
    }

    /// Something in the folder changed since this was read: the files' times, in one number.
    /// It looks at every file, which takes a tenth of a second for tens of thousands.
    pub fn stamp(root: &Path) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        for d in std::fs::read_dir(root).into_iter().flatten().flatten() {
            d.path().hash(&mut h);
            mtime(&d.path()).hash(&mut h);
            for f in std::fs::read_dir(d.path()).into_iter().flatten().flatten() {
                mtime(&f.path()).hash(&mut h);
            }
        }
        h.finish()
    }

    /// The occurrences between two days (`to` not included), earliest first; whole-day ones first
    /// on a day. A repeating event's changed occurrence replaces the one it changes. Cancelled
    /// events, and calendars in `hidden`, are left out.
    pub fn occurrences(&self, from: NaiveDate, to: NaiveDate, hidden: &[String]) -> Vec<Occurrence> {
        let (lo, hi) = (from.and_time(NaiveTime::MIN), to.and_time(NaiveTime::MIN));
        let mut out = Vec::new();
        for (ci, cal) in self.calendars.iter().enumerate() {
            if hidden.contains(&cal.id) {
                continue;
            }
            for (ii, item) in cal.items.iter().enumerate() {
                // The occurrences a changed one takes the place of.
                let moved: Vec<NaiveDateTime> = item.events.iter().filter_map(|e| e.recurrence_id.as_ref()).map(When::local).collect();
                for (ei, ev) in item.events.iter().enumerate() {
                    if ev.cancelled() {
                        continue;
                    }
                    // Most events are single ones, nowhere near the span: passed over on their times.
                    if let Some(&(s, e)) = item.spans.get(ei) {
                        let single = ev.rrule.is_none() && ev.rdates.is_empty();
                        let near = if e > s { e > lo && s < hi } else { s >= lo && s < hi };
                        if (single && !near) || (ev.rdates.is_empty() && s >= hi) {
                            continue;
                        }
                    }
                    let repeats = ev.rrule.is_some() || ev.recurrence_id.is_some();
                    for Hit { start, end, original } in hits(ev, lo, hi) {
                        if ev.recurrence_id.is_none() && ev.rrule.is_some() && moved.contains(&original.local()) {
                            continue;
                        }
                        out.push(Occurrence { cal: ci, item: ii, ev: ei, start, end, all_day: ev.all_day(), original, repeats, also: Vec::new() });
                    }
                }
            }
        }
        out.sort_by_key(|o| (o.start.date(), !o.all_day, o.start, o.end));
        self.roll_up(out)
    }

    /// The same event at the same time in more than one calendar, as one occurrence: the one in
    /// a calendar that can be changed when there is one, else the first, with the others in
    /// `also`. Events are the same by UID (an invitation keeps its UID in every calendar it's in).
    fn roll_up(&self, list: Vec<Occurrence>) -> Vec<Occurrence> {
        let mut out: Vec<Occurrence> = Vec::with_capacity(list.len());
        let mut seen: std::collections::HashMap<(&str, NaiveDateTime, NaiveDateTime), usize> = std::collections::HashMap::new();
        for o in list {
            let uid = self.event(&o).map(|e| e.uid.as_str()).unwrap_or("");
            let key = (uid, o.start, o.end);
            match seen.get(&key) {
                Some(&k) if !uid.is_empty() && out[k].cal != o.cal && !out[k].also.contains(&o.cal) => {
                    let kept = &mut out[k];
                    if self.calendars[kept.cal].read_only && !self.calendars[o.cal].read_only {
                        // The one that can be changed is the one shown; the other joins the rest.
                        let was = kept.cal;
                        let also = std::mem::take(&mut kept.also);
                        *kept = Occurrence { also, ..o };
                        kept.also.push(was);
                    } else {
                        kept.also.push(o.cal);
                    }
                }
                _ => {
                    seen.insert(key, out.len());
                    out.push(o);
                }
            }
        }
        out
    }

    /// Answer an invitation as `email`: in every part of the event's file (the series and the
    /// occurrences changed one by one). False when they aren't invited, so nothing changed.
    pub fn answer(&mut self, cal_dir: &Path, uid: &str, email: &str, answer: crate::event::Answer) -> std::io::Result<bool> {
        let Some(it) = self.item_of(cal_dir, uid) else { return Ok(false) };
        let (path, wrapper, mut events) = (it.path.clone(), it.wrapper.clone(), it.events.clone());
        let mut changed = false;
        for e in events.iter_mut().filter(|e| e.uid == uid) {
            changed |= e.set_answer(email, answer);
        }
        if changed {
            self.write(cal_dir, &path, wrapper, &events)?;
        }
        Ok(changed)
    }

    /// Answer one occurrence of a repeating invitation as `email`, the one first due at
    /// `original`: in its changed occurrence when it has one, else in a new one beside the series
    /// (`RECURRENCE-ID`), as a server that schedules takes an answer to one occurrence. The
    /// series and the others keep their answers. False when they aren't invited.
    pub fn answer_one(&mut self, cal_dir: &Path, uid: &str, original: &When, email: &str, answer: crate::event::Answer) -> std::io::Result<bool> {
        let Some(it) = self.item_of(cal_dir, uid) else { return Ok(false) };
        let (path, wrapper, mut events) = (it.path.clone(), it.wrapper.clone(), it.events.clone());
        let changed = match events.iter_mut().find(|e| e.uid == uid && e.recurrence_id.as_ref().is_some_and(|r| r.local() == original.local())) {
            Some(one) => one.set_answer(email, answer),
            None => {
                let Some(series) = events.iter().find(|e| e.uid == uid && e.recurrence_id.is_none()) else { return Ok(false) };
                let mut one = series.clone();
                (one.rrule, one.recurrence_id) = (None, Some(original.clone()));
                one.exdates.clear();
                one.rdates.clear();
                (one.start, one.end) = (original.clone(), crate::event::add(original, series.length()));
                let changed = one.set_answer(email, answer);
                events.push(one);
                changed
            }
        };
        if changed {
            self.write(cal_dir, &path, wrapper, &events)?;
        }
        Ok(changed)
    }

    /// The events whose title, place, notes or people hold every word of `query`, in any case,
    /// each once: at its next occurrence from `today`, else its last (within three years either
    /// way), rolled up across calendars as `occurrences` does. Upcoming ones come first, soonest
    /// first, then earlier ones, latest first; at most `most`.
    ///
    /// `memo` carries work from one keystroke to the next: a query that only adds to the last
    /// one looks through what that one matched, and each event's occurrence is worked out once.
    /// Start a new one when the calendars change.
    pub fn search(&self, query: &str, hidden: &[String], today: NaiveDate, most: usize, memo: &mut SearchMemo) -> Vec<Occurrence> {
        let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
        if words.is_empty() {
            return Vec::new();
        }
        if memo.today != Some(today) || memo.hidden != hidden {
            *memo = SearchMemo { today: Some(today), hidden: hidden.to_vec(), ..SearchMemo::default() };
        }
        let now = today.and_time(NaiveTime::MIN);
        let (near, reach) = (chrono::Duration::days(40), chrono::Duration::days(3 * 366));
        let narrower = memo.last.as_ref().is_some_and(|(was, _)| was.iter().all(|w| words.iter().any(|n| n.contains(w.as_str()))));
        let candidates: Vec<Place> = match memo.last.take() {
            Some((_, matched)) if narrower => matched,
            _ => self.calendars.iter().enumerate().filter(|(_, c)| !hidden.contains(&c.id)).flat_map(|(ci, c)| c.items.iter().enumerate().flat_map(move |(ii, it)| (0..it.events.len()).map(move |ei| (ci, ii, ei)))).collect(),
        };
        let mut matched = Vec::new();
        let mut found = Vec::new();
        for (ci, ii, ei) in candidates {
            let item = &self.calendars[ci].items[ii];
            let ev = &item.events[ei];
            if ev.cancelled() || !holds_every(ev, &words) {
                continue;
            }
            matched.push((ci, ii, ei));
            let hit = memo.hits.entry((ci, ii, ei)).or_insert_with(|| {
                if ev.rrule.is_none() && ev.rdates.is_empty() {
                    return Some(Hit { start: ev.start.local(), end: ev.end.local(), original: ev.start.clone() });
                }
                // Occurrences changed one by one are found as events of their own.
                let moved: Vec<NaiveDateTime> = item.events.iter().filter_map(|e| e.recurrence_id.as_ref()).map(When::local).collect();
                let kept = |h: &Hit| ev.recurrence_id.is_some() || !moved.contains(&h.original.local());
                // Looked for close to today first: a span is walked whole, and a series that
                // comes round daily has a thousand occurrences in the farther one.
                let next = |span: chrono::Duration| hits(ev, now, now + span).into_iter().find(|h| kept(h));
                let last = |span: chrono::Duration| hits(ev, now - span, now).into_iter().rfind(|h| kept(h));
                next(near).or_else(|| next(reach)).or_else(|| last(near)).or_else(|| last(reach))
            });
            if let Some(Hit { start, end, original }) = hit.clone() {
                let repeats = ev.rrule.is_some() || ev.recurrence_id.is_some();
                found.push(Occurrence { cal: ci, item: ii, ev: ei, start, end, all_day: ev.all_day(), original, repeats, also: Vec::new() });
            }
        }
        memo.last = Some((words, matched));
        found.sort_by_key(|o| (o.start, o.end));
        let (mut upcoming, mut earlier): (Vec<Occurrence>, Vec<Occurrence>) = self.roll_up(found).into_iter().partition(|o| o.end > now || o.start >= now);
        earlier.reverse();
        upcoming.append(&mut earlier);
        upcoming.truncate(most);
        upcoming
    }

    pub fn event(&self, o: &Occurrence) -> Option<&Event> {
        self.calendars.get(o.cal)?.items.get(o.item)?.events.get(o.ev)
    }

    /// Make a calendar: a folder under the root, with its name and colour.
    pub fn create_calendar(&mut self, name: &str, color: [u8; 3]) -> std::io::Result<PathBuf> {
        let base: String = name.chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c.to_ascii_lowercase() } else { '-' }).collect();
        let base = if base.trim_matches('-').is_empty() { "calendar".to_string() } else { base.trim_matches('-').to_string() };
        let mut dir = self.root.join(&base);
        let mut n = 2;
        while dir.exists() {
            dir = self.root.join(format!("{base}-{n}"));
            n += 1;
        }
        std::fs::create_dir_all(&dir)?;
        std::fs::write(dir.join("displayname"), name)?;
        std::fs::write(dir.join("color"), format!("#{:02x}{:02x}{:02x}", color[0], color[1], color[2]))?;
        self.reload();
        Ok(dir)
    }

    /// Change a calendar's name or colour (its files beside the events).
    pub fn set_calendar(&mut self, dir: &Path, name: &str, color: [u8; 3]) -> std::io::Result<()> {
        std::fs::write(dir.join("displayname"), name)?;
        std::fs::write(dir.join("color"), format!("#{:02x}{:02x}{:02x}", color[0], color[1], color[2]))?;
        self.reload();
        Ok(())
    }

    fn item_of(&self, cal_dir: &Path, uid: &str) -> Option<&Item> {
        self.calendars.iter().find(|c| c.dir == cal_dir).and_then(|c| c.items.iter().find(|i| i.events.iter().any(|e| e.uid == uid))).map(|i| &**i)
    }

    /// Save an event to a calendar. One with the same UID there (in any file) is replaced in its
    /// file, along with that file's other parts; a new one gets a file of its own. The same event
    /// in another calendar (an invitation is in each guest's) is left as it is: to move an event,
    /// see [`Store::move_event`].
    pub fn save(&mut self, cal_dir: &Path, ev: &Event) -> std::io::Result<()> {
        let (path, wrapper, mut events) = match self.item_of(cal_dir, &ev.uid) {
            Some(it) => (it.path.clone(), it.wrapper.clone(), it.events.clone()),
            None => (cal_dir.join(file_name(&ev.uid)), new_wrapper(), Vec::new()),
        };
        match events.iter().position(|e| e.uid == ev.uid && e.recurrence_id == ev.recurrence_id) {
            Some(i) => events[i] = ev.clone(),
            None => events.push(ev.clone()),
        }
        self.write(cal_dir, &path, wrapper, &events)
    }

    /// Save a change to a repeating event as a whole. When its start moved, the occurrences
    /// deleted and changed one by one move with it, so they stay deleted and changed, and a rule
    /// that names the start's day names the new one.
    pub fn save_series(&mut self, cal_dir: &Path, ev: &Event) -> std::io::Result<()> {
        let Some(it) = self.item_of(cal_dir, &ev.uid) else { return self.save(cal_dir, ev) };
        let Some(was) = it.events.iter().find(|e| e.uid == ev.uid && e.recurrence_id.is_none()) else { return self.save(cal_dir, ev) };
        if was.start == ev.start || was.rrule.is_none() || ev.rrule.is_none() {
            return self.save(cal_dir, ev);
        }
        let (path, wrapper, mut events) = (it.path.clone(), it.wrapper.clone(), it.events.clone());
        let mut master = ev.clone();
        let by = wall(&ev.start, ev.start.zone()) - wall(&was.start, was.start.zone());
        let moved = |x: &When| same_kind(&ev.start, wall(x, was.start.zone()) + by);
        master.exdates = ev.exdates.iter().map(moved).collect();
        let same_rule = was.rrule.as_deref().zip(ev.rrule.as_deref()).is_some_and(|(a, b)| a.trim().trim_start_matches("RRULE:").eq_ignore_ascii_case(b.trim().trim_start_matches("RRULE:")));
        if same_rule {
            master.rrule = ev.rrule.as_deref().map(|r| moved_rule(r, &was.start, &ev.start));
        }
        for e in events.iter_mut().filter(|e| e.uid == ev.uid) {
            match e.recurrence_id.as_ref().map(moved) {
                Some(id) => e.recurrence_id = Some(id),
                None => *e = master.clone(),
            }
        }
        self.write(cal_dir, &path, wrapper, &events)
    }

    /// Move an event to another calendar, with its changed and deleted occurrences and whatever
    /// else its file held. It's written there before it's taken from where it was.
    pub fn move_event(&mut self, from: &Path, to: &Path, uid: &str) -> std::io::Result<()> {
        if from == to {
            return Ok(());
        }
        let Some(it) = self.item_of(from, uid) else { return Ok(()) };
        let (mut wrapper, events): (Component, Vec<Event>) = (it.wrapper.clone(), it.events.iter().filter(|e| e.uid == uid).cloned().collect());
        let path = self.item_of(to, uid).map(|i| i.path.clone()).unwrap_or_else(|| to.join(file_name(uid)));
        wrapper.subs.retain(|c| c.name != "VEVENT");
        self.write(to, &path, wrapper, &events)?;
        self.delete(from, uid)
    }

    fn write(&mut self, cal_dir: &Path, path: &Path, mut wrapper: Component, events: &[Event]) -> std::io::Result<()> {
        wrapper.subs.retain(|c| c.name != "VEVENT");
        wrapper.subs.extend(events.iter().map(Event::to_component));
        std::fs::create_dir_all(cal_dir)?;
        write_atomic(path, &wrapper.write())?;
        self.reload();
        Ok(())
    }

    /// Put the events of an `.ics` file's text in a calendar: each with the UID of one already
    /// there replaces it (in its file), the rest get files of their own. Gives how many.
    pub fn import(&mut self, cal_dir: &Path, text: &str) -> std::io::Result<usize> {
        let groups = crate::feed::split(text);
        for (uid, comp) in &groups {
            let existing = self.calendars.iter().find(|c| c.dir == cal_dir).and_then(|c| c.items.iter().find(|i| i.events.iter().any(|e| &e.uid == uid))).map(|i| i.path.clone());
            write_atomic(&existing.unwrap_or_else(|| cal_dir.join(file_name(uid))), &comp.write())?;
        }
        self.reload();
        Ok(groups.len())
    }

    /// Move a calendar's folder to the desktop's trash (it can be put back from there).
    pub fn trash_calendar(&mut self, dir: &Path) -> std::io::Result<()> {
        rivet_xdg::trash::trash(dir)?;
        self.reload();
        Ok(())
    }

    /// Delete an event, every occurrence of it (its file goes when nothing else is in it).
    pub fn delete(&mut self, cal_dir: &Path, uid: &str) -> std::io::Result<()> {
        let Some(it) = self.calendars.iter().find(|c| c.dir == cal_dir).and_then(|c| c.items.iter().find(|i| i.events.iter().any(|e| e.uid == uid))) else { return Ok(()) };
        let rest: Vec<Event> = it.events.iter().filter(|e| e.uid != uid).cloned().collect();
        if rest.is_empty() {
            std::fs::remove_file(&it.path)?;
        } else {
            let mut w = it.wrapper.clone();
            w.subs.retain(|c| c.name != "VEVENT");
            w.subs.extend(rest.iter().map(Event::to_component));
            write_atomic(&it.path, &w.write())?;
        }
        self.reload();
        Ok(())
    }

    /// Delete one occurrence of a repeating event: an exception on the event, and a change made
    /// to that occurrence goes too.
    pub fn delete_occurrence(&mut self, cal_dir: &Path, uid: &str, original: &When) -> std::io::Result<()> {
        let Some(it) = self.calendars.iter().find(|c| c.dir == cal_dir).and_then(|c| c.items.iter().find(|i| i.events.iter().any(|e| e.uid == uid))) else { return Ok(()) };
        let mut events: Vec<Event> = it.events.iter().filter(|e| !(e.uid == uid && e.recurrence_id.as_ref().is_some_and(|r| r.local() == original.local()))).cloned().collect();
        if let Some(master) = events.iter_mut().find(|e| e.uid == uid && e.recurrence_id.is_none()) {
            master.exdates.push(original.clone());
        }
        // A file with only the occurrence being deleted (an invitation to one of a series).
        if events.is_empty() {
            std::fs::remove_file(&it.path)?;
            self.reload();
            return Ok(());
        }
        let mut w = it.wrapper.clone();
        w.subs.retain(|c| c.name != "VEVENT");
        w.subs.extend(events.iter().map(Event::to_component));
        write_atomic(&it.path, &w.write())?;
        self.reload();
        Ok(())
    }
}

/// A calendar read again, reusing the files that haven't changed since `prev` was read.
fn read_calendar_meta(dir: &Path, prev: &Calendar) -> Calendar {
    let fresh_list: Vec<PathBuf> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("ics"))).collect();
    let before: std::collections::HashMap<&Path, &std::sync::Arc<Item>> = prev.items.iter().map(|i| (i.path.as_path(), i)).collect();
    let items = fresh_list
        .into_iter()
        .filter_map(|p| match before.get(p.as_path()) {
            Some(i) if i.mtime.is_some() && i.mtime == mtime(&p) => Some(std::sync::Arc::clone(i)),
            _ => read_item(&p).map(std::sync::Arc::new),
        })
        .collect();
    let mut c = read_calendar_shell(dir);
    c.items = items;
    c
}

/// A calendar's name, colour and whether it can be written, without its events.
fn read_calendar_shell(dir: &Path) -> Calendar {
    let id = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let meta = |f: &str| std::fs::read_to_string(dir.join(f)).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    let read_only = dir.join(".read-only").exists() || std::fs::metadata(dir).is_ok_and(|m| m.permissions().readonly());
    let feed = crate::feed::of(dir).map(|f| f.url);
    let account = crate::caldav::link(dir).map(|l| l.account);
    let ai_off = account.is_some() && rivet_xdg::ai::is_marked(dir);
    Calendar { name: meta("displayname").unwrap_or_else(|| id.clone()), color: meta("color").as_deref().and_then(parse_color), id, dir: dir.to_path_buf(), read_only, feed, account, ai_off, items: Vec::new() }
}

/// How long a `Watch` goes between looks at every file, for files written over in place.
pub const SWEEP: Duration = Duration::from_secs(300);

/// Says when the calendars under a folder changed, cheaply enough to ask every few seconds: it
/// looks at the folders' times each time (`Store::folder_stamp`), and at every file's only when
/// those moved or every `SWEEP`, which is when an edit made in place shows.
pub struct Watch {
    root: PathBuf,
    folders: u64,
    files: u64,
    /// When every file is looked at next.
    sweep_at: Instant,
}

impl Watch {
    /// Watching `root` as it is now.
    pub fn new(root: &Path) -> Watch {
        Watch { root: root.to_path_buf(), folders: Store::folder_stamp(root), files: Store::stamp(root), sweep_at: Instant::now() + SWEEP }
    }

    /// Whether anything changed since this last said so (or since it was made).
    pub fn changed(&mut self) -> bool {
        let folders = Store::folder_stamp(&self.root);
        if folders == self.folders && Instant::now() < self.sweep_at {
            return false;
        }
        let files = Store::stamp(&self.root);
        self.sweep_at = Instant::now() + SWEEP;
        let changed = folders != self.folders || files != self.files;
        (self.folders, self.files) = (folders, files);
        changed
    }
}

pub(crate) fn new_wrapper() -> Component {
    let mut c = Component::new("VCALENDAR");
    c.set(Prop::new("VERSION", "2.0"));
    c.set(Prop::new("PRODID", "-//Rivet//Rivet Calendar//EN"));
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rivet-cal-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn day(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 11, d).unwrap()
    }

    #[test]
    fn an_answer_goes_in_every_part_of_the_event_and_no_other_calendar() {
        let root = tmp("answer");
        let mut s = Store::open(&root);
        let (work, home) = (s.create_calendar("Work", [1, 2, 3]).unwrap(), s.create_calendar("Home", [4, 5, 6]).unwrap());
        let text = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//test//EN\r\nBEGIN:VEVENT\r\nUID:standup\r\nSUMMARY:Standup\r\nDTSTART:20261123T090000\r\nDTEND:20261123T091500\r\nRRULE:FREQ=DAILY\r\nORGANIZER:mailto:jo@example.com\r\nATTENDEE;PARTSTAT=NEEDS-ACTION;RSVP=TRUE:mailto:sam@example.com\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:standup\r\nRECURRENCE-ID:20261125T090000\r\nSUMMARY:Standup, later\r\nDTSTART:20261125T100000\r\nDTEND:20261125T101500\r\nORGANIZER:mailto:jo@example.com\r\nATTENDEE;PARTSTAT=NEEDS-ACTION;RSVP=TRUE:mailto:sam@example.com\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
        s.import(&work, text).unwrap();
        s.import(&home, text).unwrap();
        assert!(!s.answer(&work, "standup", "kit@example.com", crate::event::Answer::Yes).unwrap(), "not invited: nothing changes");
        assert!(s.answer(&work, "standup", "sam@example.com", crate::event::Answer::No).unwrap());
        let answers = |dir: &Path| -> Vec<Option<crate::event::Answer>> { s.calendars.iter().find(|c| c.dir == dir).unwrap().items.iter().flat_map(|i| i.events.iter().map(|e| e.answer_of("sam@example.com"))).collect() };
        assert_eq!(answers(&work), vec![Some(crate::event::Answer::No); 2], "the series and its changed occurrence");
        assert_eq!(answers(&home), vec![Some(crate::event::Answer::Waiting); 2]);
        // One occurrence: the 24th gets one of its own; the 25th, already changed, is answered there.
        let at = |d: u32, h: u32| When::Floating(day(d).and_hms_opt(h, 0, 0).unwrap());
        assert!(s.answer_one(&home, "standup", &at(24, 9), "sam@example.com", crate::event::Answer::Yes).unwrap());
        assert!(s.answer_one(&home, "standup", &at(25, 9), "sam@example.com", crate::event::Answer::Maybe).unwrap());
        assert!(!s.answer_one(&home, "standup", &at(26, 9), "kit@example.com", crate::event::Answer::Yes).unwrap(), "not invited: no occurrence made");
        type Part = (Option<When>, Option<When>, Option<crate::event::Answer>, bool);
        let parts: Vec<Part> = s.calendars.iter().find(|c| c.dir == home).unwrap().items[0].events.iter().map(|e| (e.recurrence_id.clone(), Some(e.start.clone()), e.answer_of("sam@example.com"), e.rrule.is_some())).collect();
        assert_eq!(parts, vec![(None, Some(at(23, 9)), Some(crate::event::Answer::Waiting), true), (Some(at(25, 9)), Some(at(25, 10)), Some(crate::event::Answer::Maybe), false), (Some(at(24, 9)), Some(at(24, 9)), Some(crate::event::Answer::Yes), false),]);
        let one = s.calendars.iter().find(|c| c.dir == home).unwrap().items[0].events[2].clone();
        assert_eq!(one.end, When::Floating(day(24).and_hms_opt(9, 15, 0).unwrap()), "as long as the series");
        let occurrences = s.occurrences(day(24), day(25), &[]);
        assert_eq!(occurrences.iter().filter(|o| s.calendars[o.cal].dir == home && o.start.date() == day(24)).count(), 1, "the 24th once, not twice");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_watch_sees_saves_and_renames_by_the_folders_alone() {
        let root = tmp("watch");
        let mut s = Store::open(&root);
        let dir = s.create_calendar("Personal", [1, 2, 3]).unwrap();
        let mut w = Watch::new(&root);
        assert!(!w.changed());
        let ev = Event::new("Lunch", When::Floating(day(24).and_hms_opt(12, 0, 0).unwrap()), When::Floating(day(24).and_hms_opt(13, 0, 0).unwrap()));
        s.save(&dir, &ev).unwrap();
        assert!(w.changed());
        assert!(!w.changed());
        s.set_calendar(&dir, "Home", [4, 5, 6]).unwrap();
        assert!(w.changed());
        // A file written over in place leaves the folders' times as they were: only a sweep sees it.
        let file = s.calendars[0].items[0].path.clone();
        let before = Store::folder_stamp(&root);
        let f = std::fs::OpenOptions::new().write(true).open(&file).unwrap();
        f.set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000)).unwrap();
        assert_eq!(Store::folder_stamp(&root), before);
        assert!(!w.changed());
        w.sweep_at = Instant::now();
        assert!(w.changed());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn saves_finds_and_deletes_events() {
        let root = tmp("save");
        let mut s = Store::open(&root);
        let dir = s.create_calendar("Personal", [0x72, 0x87, 0xfd]).unwrap();
        assert_eq!(s.calendars[0].name, "Personal");
        assert_eq!(s.calendars[0].color, Some([0x72, 0x87, 0xfd]));
        let ev = Event::new("Lunch", When::Floating(day(24).and_hms_opt(12, 0, 0).unwrap()), When::Floating(day(24).and_hms_opt(13, 0, 0).unwrap()));
        s.save(&dir, &ev).unwrap();
        let found = s.occurrences(day(1), day(30), &[]);
        assert_eq!(found.len(), 1);
        assert_eq!(s.event(&found[0]).unwrap().summary, "Lunch");
        // Saved again with a change: still one, changed.
        let mut ev2 = s.event(&found[0]).unwrap().clone();
        ev2.summary = "Long lunch".into();
        s.save(&dir, &ev2).unwrap();
        let found = s.occurrences(day(1), day(30), &[]);
        assert_eq!(found.len(), 1);
        assert_eq!(s.event(&found[0]).unwrap().summary, "Long lunch");
        // Hidden calendars are left out.
        assert!(s.occurrences(day(1), day(30), &[s.calendars[0].id.clone()]).is_empty());
        s.delete(&dir, &ev.uid).unwrap();
        assert!(s.occurrences(day(1), day(30), &[]).is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn the_same_event_in_several_calendars_shows_once() {
        let root = tmp("rollup");
        let mut s = Store::open(&root);
        let (a, b, c) = (s.create_calendar("Alice", [1, 1, 1]).unwrap(), s.create_calendar("Bob", [2, 2, 2]).unwrap(), s.create_calendar("Carol", [3, 3, 3]).unwrap());
        let at = |h: u32| When::Floating(day(24).and_hms_opt(h, 0, 0).unwrap());
        // Copies of one invitation, as a server puts them in each calendar.
        let file = |ev: &Event| {
            let mut cal = new_wrapper();
            cal.subs.push(ev.to_component());
            cal.write()
        };
        let meeting = Event::new("Planning", at(9), at(10));
        std::fs::write(a.join("p.ics"), file(&meeting)).unwrap();
        std::fs::write(b.join("p.ics"), file(&meeting)).unwrap();
        // Alice's copy can only be looked at: one that can be changed is the one shown.
        std::fs::write(a.join(".read-only"), "").unwrap();
        // The same event at another time in Carol's calendar is a different occurrence.
        let mut moved = meeting.clone();
        (moved.start, moved.end) = (at(11), at(12));
        std::fs::write(c.join("p.ics"), file(&moved)).unwrap();
        std::fs::write(a.join("q.ics"), file(&Event::new("Alone", at(9), at(10)))).unwrap();
        s.reload();
        let found = s.occurrences(day(24), day(25), &[]);
        let name = |i: usize| s.calendars[i].name.as_str();
        let planning: Vec<(&str, Vec<&str>)> = found.iter().filter(|o| s.event(o).unwrap().summary == "Planning").map(|o| (name(o.cal), o.also.iter().map(|&i| name(i)).collect())).collect();
        assert_eq!(planning, vec![("Bob", vec!["Alice"]), ("Carol", vec![])]);
        assert_eq!(found.len(), 3);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn one_occurrence_can_be_moved_or_taken_away() {
        let root = tmp("repeat");
        let mut s = Store::open(&root);
        let dir = s.create_calendar("Work", [1, 2, 3]).unwrap();
        let start = When::Floating(day(2).and_hms_opt(9, 0, 0).unwrap());
        let mut ev = Event::new("Standup", start, When::Floating(day(2).and_hms_opt(9, 15, 0).unwrap()));
        ev.rrule = Some("FREQ=WEEKLY".into());
        s.save(&dir, &ev).unwrap();
        // Mondays the 2nd to the 23rd (the 30th is past the span's end).
        assert_eq!(s.occurrences(day(1), day(30), &[]).len(), 4);
        // The 9th moved to 10 o'clock.
        let mut moved = ev.clone();
        moved.rrule = None;
        moved.recurrence_id = Some(When::Floating(day(9).and_hms_opt(9, 0, 0).unwrap()));
        moved.start = When::Floating(day(9).and_hms_opt(10, 0, 0).unwrap());
        moved.end = When::Floating(day(9).and_hms_opt(10, 15, 0).unwrap());
        s.save(&dir, &moved).unwrap();
        let found = s.occurrences(day(1), day(30), &[]);
        assert_eq!(found.len(), 4);
        assert!(found.iter().any(|o| o.start == day(9).and_hms_opt(10, 0, 0).unwrap()));
        assert!(!found.iter().any(|o| o.start == day(9).and_hms_opt(9, 0, 0).unwrap()));
        // The 16th taken away.
        s.delete_occurrence(&dir, &ev.uid, &When::Floating(day(16).and_hms_opt(9, 0, 0).unwrap())).unwrap();
        assert_eq!(s.occurrences(day(1), day(30), &[]).len(), 3);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn saving_one_calendars_copy_of_an_invitation_leaves_the_others() {
        let root = tmp("copies");
        let mut s = Store::open(&root);
        let (a, b) = (s.create_calendar("Alice", [1, 1, 1]).unwrap(), s.create_calendar("Bob", [2, 2, 2]).unwrap());
        let at = |h: u32| When::Floating(day(24).and_hms_opt(h, 0, 0).unwrap());
        let mut ev = Event::new("Planning", at(9), at(10));
        s.save(&a, &ev).unwrap();
        s.save(&b, &ev).unwrap();
        ev.summary = "Planning, moved rooms".into();
        s.save(&a, &ev).unwrap();
        let names: Vec<&str> = s.calendars.iter().flat_map(|c| c.items.iter()).flat_map(|i| i.events.iter()).map(|e| e.summary.as_str()).collect();
        assert_eq!(names, ["Planning, moved rooms", "Planning"]);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A weekly series on Mondays with the 9th moved to 10 o'clock and the 16th deleted.
    fn standup(s: &mut Store, dir: &Path) -> Event {
        let at = |d: u32, h: u32| When::Floating(day(d).and_hms_opt(h, 0, 0).unwrap());
        let mut ev = Event::new("Standup", at(2, 9), at(2, 10));
        ev.rrule = Some("FREQ=WEEKLY;BYDAY=MO;UNTIL=20261130T090000".into());
        s.save(dir, &ev).unwrap();
        let mut one = ev.clone();
        (one.rrule, one.recurrence_id, one.start, one.end) = (None, Some(at(9, 9)), at(9, 10), at(9, 11));
        s.save(dir, &one).unwrap();
        s.delete_occurrence(dir, &ev.uid, &at(16, 9)).unwrap();
        s.calendars.iter().find(|c| c.dir == dir).unwrap().items[0].events.iter().find(|e| e.recurrence_id.is_none()).unwrap().clone()
    }

    fn starts(s: &Store) -> Vec<(u32, u32)> {
        s.occurrences(day(1), NaiveDate::from_ymd_opt(2026, 12, 8).unwrap(), &[]).iter().map(|o| (o.start.day(), chrono::Timelike::hour(&o.start))).collect()
    }

    #[test]
    fn moving_a_series_keeps_its_deleted_and_changed_occurrences() {
        let root = tmp("series");
        let mut s = Store::open(&root);
        let dir = s.create_calendar("Work", [1, 2, 3]).unwrap();
        let mut ev = standup(&mut s, &dir);
        assert_eq!(starts(&s), [(2, 9), (9, 10), (23, 9), (30, 9)]);
        // To Tuesdays at 14:00.
        (ev.start, ev.end) = (When::Floating(day(3).and_hms_opt(14, 0, 0).unwrap()), When::Floating(day(3).and_hms_opt(15, 0, 0).unwrap()));
        s.save_series(&dir, &ev).unwrap();
        // The changed one keeps its own time, in place of that week's; the deleted week stays
        // deleted; the last one isn't lost past the old end.
        assert_eq!(starts(&s), [(3, 14), (9, 10), (24, 14), (1, 14)]);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn moving_a_series_to_another_calendar_takes_all_of_it() {
        let root = tmp("move");
        let mut s = Store::open(&root);
        let (a, b) = (s.create_calendar("Alice", [1, 1, 1]).unwrap(), s.create_calendar("Bob", [2, 2, 2]).unwrap());
        let ev = standup(&mut s, &a);
        let before = starts(&s);
        s.move_event(&a, &b, &ev.uid).unwrap();
        assert_eq!(starts(&s), before);
        assert!(s.calendars[0].items.is_empty());
        assert_eq!(s.calendars[1].items[0].events.len(), 2);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn long_and_unusual_uids_get_names_of_their_own() {
        let long = "040000008200E00074C5B7101A82E008".repeat(5);
        assert_ne!(file_name(&format!("{long}A")), file_name(&format!("{long}B")));
        assert_ne!(file_name("a/b"), file_name("a:b"));
        assert_eq!(file_name("plain-1@example.org"), "plain-1@example.org.ics");
        assert!(file_name("").len() > 4);
    }

    /// How long a search takes on 10,000 events, as each keystroke runs one:
    /// `cargo test --release -p rivet-cal search_cost -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn search_cost_on_ten_thousand_events() {
        let root = tmp("search-cost");
        let notes = "Join with Google Meet: https://meet.google.com/abc-defg-hij\\nOr dial: (US) +1 234-567-8901 PIN: 123456789#\\n".repeat(12);
        for c in 0..3 {
            let dir = root.join(format!("cal{c}"));
            std::fs::create_dir_all(&dir).unwrap();
            for i in 0..3334 {
                let day = 1 + (i * 7 + c) % 2190;
                let start = NaiveDate::from_ymd_opt(2021, 1, 1).unwrap() + chrono::Duration::days(day as i64);
                let rule = match i % 20 {
                    0 => "RRULE:FREQ=DAILY\r\n",
                    1 => "RRULE:FREQ=WEEKLY\r\n",
                    2 => "RRULE:FREQ=MONTHLY;COUNT=24\r\n",
                    _ => "",
                };
                let text = format!(
                    "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//t//EN\r\nBEGIN:VEVENT\r\nUID:e{c}-{i}\r\nSUMMARY:Event number {i} about topic {}\r\nLOCATION:Room {}\r\nDTSTART:{}T090000\r\nDTEND:{}T100000\r\n{rule}ORGANIZER;CN=Jo Park:mailto:jo@example.com\r\nATTENDEE;CN=Sam Ortiz;PARTSTAT=ACCEPTED:mailto:sam@example.com\r\nATTENDEE;CN=Kit Moreno:mailto:kit@example.com\r\nDESCRIPTION:{notes}\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n",
                    i % 97,
                    i % 13,
                    start.format("%Y%m%d"),
                    start.format("%Y%m%d")
                );
                std::fs::write(dir.join(format!("e{i}.ics")), text).unwrap();
            }
        }
        let store = Store::open(&root);
        let today = NaiveDate::from_ymd_opt(2026, 12, 23).unwrap();
        // Each afresh, then typed a letter at a time on one memo, as the window does.
        for q in ["e", "meet", "kit", "zzz", "number 3333"] {
            let t = Instant::now();
            let n = store.search(q, &[], today, 200, &mut SearchMemo::default()).len();
            println!("afresh {q:>12}: {n:>3} found in {:?}", t.elapsed());
        }
        let mut memo = SearchMemo::default();
        for q in ["e", "ev", "eve", "even", "event", "event ", "event n", "event nu", "event number 4", "event number 42", "event number 4"] {
            let t = Instant::now();
            let n = store.search(q, &[], today, 200, &mut memo).len();
            println!("typed  {q:>15}: {n:>3} found in {:?}", t.elapsed());
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn search_finds_each_event_once_at_its_next_occurrence() {
        let root = tmp("search");
        let mut s = Store::open(&root);
        let (work, mine) = (s.create_calendar("Work", [1, 1, 1]).unwrap(), s.create_calendar("Mine", [2, 2, 2]).unwrap());
        let at = |d: u32, h: u32| When::Floating(day(d).and_hms_opt(h, 0, 0).unwrap());
        let mut standup = Event::new("Team standup", at(1, 9), at(1, 10));
        standup.rrule = Some("FREQ=WEEKLY;BYDAY=TU".into());
        s.save(&work, &standup).unwrap();
        // An invitation in both calendars, with the people on it.
        let mut review = Event::new("Design review", at(30, 14), at(30, 15));
        review.comp.props.push(crate::ics::Prop::new("ATTENDEE", "mailto:ada@example.org").with_param("CN", "Ada Lovelace"));
        s.save(&work, &review).unwrap();
        s.save(&mine, &review).unwrap();
        let mut old = Event::new("Old team lunch", at(2, 12), at(2, 13));
        old.location = "Canteen".into();
        s.save(&mine, &old).unwrap();
        let mut gone = Event::new("Team party", at(28, 18), at(28, 20));
        gone.comp.set(crate::ics::Prop::new("STATUS", "CANCELLED"));
        s.save(&mine, &gone).unwrap();
        let today = day(24);
        let titles = |q: &str| s.search(q, &[], today, 50, &mut SearchMemo::default()).iter().map(|o| (s.event(o).unwrap().summary.clone(), o.start.day())).collect::<Vec<_>>();
        // Upcoming first (the standup, today), then earlier ones, latest first.
        assert_eq!(titles("TEAM"), [("Team standup".to_string(), 24), ("Old team lunch".to_string(), 2)]);
        assert_eq!(titles("lovelace"), [("Design review".to_string(), 30)]);
        assert_eq!(s.search("lovelace", &[], today, 50, &mut SearchMemo::default())[0].also.len(), 1, "one result for both calendars");
        assert_eq!(titles("team canteen"), [("Old team lunch".to_string(), 2)], "every word, from any field");
        assert!(titles("   ").is_empty() && titles("nothing like it").is_empty());
        let hidden = [s.calendars[0].id.clone(), s.calendars[1].id.clone()];
        assert!(s.search("team", &hidden, today, 50, &mut SearchMemo::default()).is_empty());
        // Typed a letter at a time, taken back and hidden calendars changed, on one memo: the same
        // as searching afresh each time.
        let mut memo = SearchMemo::default();
        for q in ["t", "te", "team", "team c", "team canteen", "team", "tea", "x", "", "TEAM"] {
            assert_eq!(s.search(q, &[], today, 50, &mut memo), s.search(q, &[], today, 50, &mut SearchMemo::default()), "{q}");
        }
        assert!(s.search("team", &hidden, today, 50, &mut memo).is_empty());
        assert_eq!(s.search("team", &[], today, 50, &mut memo).len(), 2);
        // Series near and far: one from years back is found today, one whose next time is months
        // off is found there, and one that ended is found at its last.
        let long_ago = |summary: &str, rule: &str, y: i32, m: u32, d: u32| {
            let at = |h: u32| When::Floating(NaiveDate::from_ymd_opt(y, m, d).unwrap().and_hms_opt(h, 0, 0).unwrap());
            let mut e = Event::new(summary, at(8), at(9));
            e.rrule = Some(rule.into());
            e
        };
        s.save(&work, &long_ago("Gym daily", "FREQ=DAILY", 2019, 3, 4)).unwrap();
        s.save(&work, &long_ago("Gym yearly", "FREQ=YEARLY", 2020, 6, 1)).unwrap();
        s.save(&work, &long_ago("Gym course", "FREQ=WEEKLY;COUNT=10", 2026, 1, 5)).unwrap();
        let titles = |q: &str| s.search(q, &[], today, 50, &mut SearchMemo::default()).iter().map(|o| (s.event(o).unwrap().summary.clone(), o.start.day())).collect::<Vec<_>>();
        assert_eq!(titles("gym"), [("Gym daily".to_string(), 24), ("Gym yearly".to_string(), 1), ("Gym course".to_string(), 9)]);
        let yearly = s.search("gym yearly", &[], today, 5, &mut SearchMemo::default());
        assert_eq!(yearly[0].start.date(), NaiveDate::from_ymd_opt(2027, 6, 1).unwrap(), "past the near span, within the far one");
        let course = s.search("gym course", &[], today, 5, &mut SearchMemo::default());
        assert_eq!(course[0].start.date(), NaiveDate::from_ymd_opt(2026, 3, 9).unwrap(), "the tenth and last");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn an_overnight_event_covers_both_days() {
        let o = Occurrence { cal: 0, item: 0, ev: 0, start: day(24).and_hms_opt(22, 0, 0).unwrap(), end: day(25).and_hms_opt(2, 0, 0).unwrap(), all_day: false, original: When::Date(day(24)), repeats: false, also: Vec::new() };
        assert_eq!(o.days().collect::<Vec<_>>(), vec![day(24), day(25)]);
        let whole = Occurrence { start: day(24).and_time(NaiveTime::MIN), end: day(25).and_time(NaiveTime::MIN), all_day: true, ..o };
        assert_eq!(whole.days().collect::<Vec<_>>(), vec![day(24)]);
    }
}
