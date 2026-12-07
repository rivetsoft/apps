//! Where a desk lives on disk: one data folder, as plain key=value lines. The Rivets are in
//! rivets.conf, the conversations in chats/RIVET, rooms/ROOM and sides/SIDE (one file each), and the
//! board and what was seen in tasks and seen. Builds before this kept the Rivets as rivet= lines
//! in the app's settings file: those are read until rivets.conf is written. Builds before chats had one room,
//! in room (or in the settings before that), and a lead mark on a Rivet: that room becomes a
//! room of its own with every Rivet in it, led by the Rivet that was marked, and its cards and
//! memory go with it.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::changes::{Change, Look, State};
use crate::desk::{Aside, Conv, Desk, Face, Layout, Line, LineState, NewRivet, Noted, Offer, Replies, Rivet, Room, Section, Side, Task, TaskState};

/// The Rivets' file in the data folder. Not `rivets`, which is the folder each Rivet's engine
/// starts in (`rivets/ID`).
pub const RIVETS: &str = "rivets.conf";
/// Each Rivet's computer settings, for the Rivets that have one turned on or set up:
/// `computer=ID`, then the settings (`rivet_computer::Settings::record`).
pub const COMPUTERS: &str = "computers.conf";
/// The folder of the tools each Rivet's computer listed last, one file a Rivet
/// (`computer-tools/ID`, `rivet_computer::mcp::save_list`), for the switches that block them.
/// The computer's tool server writes it whenever it lists the tools.
pub const COMPUTER_TOOLS: &str = "computer-tools";

/// Where a Rivet's computer's tools are saved in the data folder `data`.
pub fn computer_tools(data: &Path, rivet: &str) -> PathBuf {
    data.join(COMPUTER_TOOLS).join(rivet)
}
/// The sidebar's pinned Rivets and sections: `pinned=ID` a line in their order, then
/// `section=ID`, its name, 1 when it is folded, and its Rivets, apart by [`SEP`]; then
/// `lead=SECTION`, [`SEP`] and the Rivet leading that team, and `overall=ID` for the Rivet leading
/// every team. Builds before teams skip those lines and keep the sections.
pub const LAYOUT: &str = "layout";
/// New Rivets other Rivets suggested, waiting for the person: `offer=` a line ([`offer_record`]).
pub const OFFERS: &str = "offers";
/// Rivets' changes to Rivets' names, titles and faces, waiting or kept for Undo: `change=` a
/// line ([`change_record`]).
pub const CHANGES: &str = "changes";

pub const SEP: char = '\u{1f}';
/// Stands for a line break inside a said line, so a message keeps its paragraphs, lists and code
/// across a restart. Files from before it have none.
const NL: char = '\u{1e}';

/// What a settings file from before chats said that this build keeps elsewhere.
#[derive(Default)]
pub struct Old {
    pub lead: Option<String>,
    pub room: Option<String>,
    pub lines: Vec<Line>,
    pub tasks: Vec<Task>,
}

/// Reads the conversations, the board and what was seen from the data folder into the desk. A
/// data folder from before chats is read as it was and becomes one room, whose id is returned.
pub fn read_data(desk: &mut Desk, mut old: Old, data: &Path) -> Option<String> {
    let mut migrated = None;
    if let Ok(text) = std::fs::read_to_string(data.join(RIVETS)) {
        desk.rivets = text.lines().filter_map(|l| l.strip_prefix("rivet=")).filter_map(parse_rivet).map(|(r, _)| r).collect();
    }
    if let Ok(text) = std::fs::read_to_string(data.join(COMPUTERS)) {
        for (id, record) in text.lines().filter_map(|l| l.strip_prefix("computer=")?.split_once(SEP)) {
            if let Some(r) = desk.rivets.iter_mut().find(|r| r.id == id) {
                r.computer = rivet_computer::Settings::parse(record);
            }
        }
    }
    if data.join("rooms").is_dir() || data.join("chats").is_dir() {
        desk.chats = read_dir(&data.join("chats")).into_iter().filter(|(id, _)| desk.rivets.iter().any(|r| &r.id == id)).map(|(id, text)| (id, lines_of(&text))).collect();
        desk.rooms = read_dir(&data.join("rooms")).into_iter().map(|(id, text)| parse_room(&id, &text)).collect();
        desk.sides = read_dir(&data.join("sides")).into_iter().filter_map(|(id, text)| parse_side(&id, &text)).collect();
    } else {
        if let Ok(text) = std::fs::read_to_string(data.join("room")) {
            let room = parse_room("", &text);
            old.room = Some(room.name);
            old.lines = room.lines;
        }
        if old.room.is_some() || !old.lines.is_empty() || !desk.rivets.is_empty() {
            let name = old.room.clone().filter(|n| !n.trim().is_empty()).unwrap_or_else(|| "Room".into());
            let id = crate::desk::slug(&name);
            let members: Vec<String> = desk.rivets.iter().map(|r| r.id.clone()).collect();
            let lead = old.lead.clone().filter(|l| desk.visible().any(|r| &r.id == l)).or_else(|| desk.visible().next().map(|r| r.id.clone()));
            desk.rooms.push(Room { id: id.clone(), name, members, lead, lines: std::mem::take(&mut old.lines) });
            migrated = Some(id);
        }
    }
    let tasks = std::fs::read_to_string(data.join("tasks")).map(|t| t.lines().filter_map(|l| l.strip_prefix("task=")).filter_map(parse_task).collect()).unwrap_or(old.tasks);
    let room_key = migrated.as_ref().map(|id| Conv::Room(id.clone()).key()).unwrap_or_default();
    desk.tasks = tasks.into_iter().map(|t| if t.conv.is_empty() { Task { conv: room_key.clone(), ..t } } else { t }).collect();
    crate::card::give_ids(&mut desk.tasks);
    if let Ok(text) = std::fs::read_to_string(data.join(LAYOUT)) {
        desk.set_layout(parse_layout(&text));
    }
    if let Ok(text) = std::fs::read_to_string(data.join(OFFERS)) {
        desk.offers = text.lines().filter_map(|l| l.strip_prefix("offer=")).filter_map(parse_offer).filter(|o| desk.rivet(&o.from).is_some()).collect();
    }
    if let Ok(text) = std::fs::read_to_string(data.join(CHANGES)) {
        desk.changes = text.lines().filter_map(|l| l.strip_prefix("change=")).filter_map(parse_change).filter(|c| desk.rivet(&c.rivet).is_some()).collect();
    }
    if let Ok(text) = std::fs::read_to_string(data.join("seen")) {
        desk.seen = text.lines().filter_map(|l| l.rsplit_once('=')).filter_map(|(k, v)| Some((k.to_string(), v.trim().parse().ok()?))).collect::<BTreeMap<_, _>>();
    }
    migrated
}

/// Writes the Rivets, the conversations, the board and what was seen, one file per conversation.
pub fn write_data(desk: &Desk, data: &Path) -> std::io::Result<()> {
    put(&data.join(RIVETS), &desk.rivets.iter().map(|r| format!("rivet={}\n", rivet_record(r))).collect::<String>())?;
    let computers: String = desk.rivets.iter().filter(|r| r.computer != rivet_computer::Settings::default()).map(|r| format!("computer={}{SEP}{}\n", r.id, r.computer.record())).collect();
    if computers.is_empty() {
        remove(&data.join(COMPUTERS))?;
    } else {
        put(&data.join(COMPUTERS), &computers)?;
    }
    // A deleted Rivet's saved tool list goes with it. Anything else in the folder, such as the
    // temporary file a computer's tool server is writing at this moment, isn't ours to remove.
    for gone in std::fs::read_dir(data.join(COMPUTER_TOOLS)).into_iter().flatten().flatten().filter(|f| {
        let name = f.file_name().to_string_lossy().into_owned();
        let id = name.strip_suffix(rivet_computer::mcp::KEPT).unwrap_or(&name);
        safe(id) && desk.rivet(id).is_none()
    }) {
        remove(&gone.path())?;
    }
    let chats: Vec<(String, String)> = desk.chats.iter().filter(|(_, l)| !l.is_empty()).map(|(id, l)| (id.clone(), lines_text(l))).collect();
    let rooms: Vec<(String, String)> = desk.rooms.iter().map(|r| (r.id.clone(), room_text(r))).collect();
    let sides: Vec<(String, String)> = desk.sides.iter().map(|s| (s.id.clone(), side_text(s))).collect();
    for (dir, files) in [("chats", chats), ("rooms", rooms), ("sides", sides)] {
        write_dir(&data.join(dir), &files)?;
    }
    put(&data.join("tasks"), &tasks_text(desk))?;
    put(&data.join(LAYOUT), &layout_text(&desk.layout))?;
    put(&data.join(OFFERS), &desk.offers.iter().map(|o| format!("offer={}\n", offer_record(o))).collect::<String>())?;
    put(&data.join(CHANGES), &desk.changes.iter().map(|c| format!("change={}\n", change_record(c))).collect::<String>())?;
    put(&data.join("seen"), &desk.seen.iter().map(|(k, v)| format!("{k}={v}\n")).collect::<String>())?;
    remove(&data.join("room"))
}

/// Removes a file; one that's already gone is fine.
fn remove(path: &Path) -> std::io::Result<()> {
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(at(path, e)),
        _ => Ok(()),
    }
}

/// An error that names the file it happened to, so a report says which one.
fn at(path: &Path, e: std::io::Error) -> std::io::Error {
    std::io::Error::new(e.kind(), format!("{}: {e}", path.display()))
}

/// The layout's file.
pub fn layout_text(layout: &Layout) -> String {
    let pinned = layout.pinned.iter().map(|id| format!("pinned={id}\n"));
    let sections = layout.sections.iter().map(|s| {
        let mut parts = vec![s.id.as_str(), s.name.as_str(), if s.collapsed { "1" } else { "0" }];
        parts.extend(s.rivets.iter().map(String::as_str));
        format!("section={}\n", parts.join(&SEP.to_string()))
    });
    let leads = layout.sections.iter().filter_map(|s| Some(format!("lead={}{SEP}{}\n", s.id, s.lead.as_ref()?)));
    let overall = layout.overall.iter().map(|o| format!("overall={o}\n"));
    pinned.chain(sections).chain(leads).chain(overall).collect()
}

pub fn parse_layout(text: &str) -> Layout {
    let mut layout = Layout::default();
    for line in text.lines() {
        if let Some(id) = line.strip_prefix("pinned=") {
            layout.pinned.push(id.to_string());
        } else if let Some(rest) = line.strip_prefix("section=") {
            let mut parts = rest.split(SEP);
            let (Some(id), Some(name)) = (parts.next(), parts.next()) else { continue };
            let collapsed = parts.next() == Some("1");
            layout.sections.push(Section { id: id.into(), name: name.into(), collapsed, rivets: parts.filter(|p| !p.is_empty()).map(str::to_string).collect(), lead: None });
        } else if let Some((section, lead)) = line.strip_prefix("lead=").and_then(|r| r.split_once(SEP)) {
            if let Some(s) = layout.sections.iter_mut().find(|s| s.id == section) {
                s.lead = Some(lead.to_string()).filter(|l| !l.is_empty());
            }
        } else if let Some(id) = line.strip_prefix("overall=") {
            layout.overall = Some(id.to_string()).filter(|o| !o.is_empty());
        }
    }
    layout
}

/// The board's file: one card a line.
pub fn tasks_text(desk: &Desk) -> String {
    desk.tasks
        .iter()
        .map(|t| {
            let more = t.record_more();
            let mut fields = vec![t.title.as_str(), t.rivet.as_str(), t.state.name(), t.conv.as_str()];
            fields.extend(more.iter().map(String::as_str));
            format!("task={}\n", join(&fields))
        })
        .collect()
}

/// An id as a file name: the ids are slugs, but the files can be edited by hand.
pub fn safe(id: &str) -> bool {
    !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// Every file in a folder, by name, with its text. A missing folder is none.
pub fn read_dir(dir: &Path) -> Vec<(String, String)> {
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
pub fn write_dir(dir: &Path, files: &[(String, String)]) -> std::io::Result<()> {
    std::fs::create_dir_all(dir).map_err(|e| at(dir, e))?;
    for (id, text) in files.iter().filter(|(id, _)| safe(id)) {
        let path = dir.join(id);
        if std::fs::read_to_string(&path).ok().as_deref() != Some(text.as_str()) {
            put(&path, text)?;
        }
    }
    for (name, _) in read_dir(dir) {
        if !files.iter().any(|(id, _)| *id == name) {
            remove(&dir.join(name))?;
        }
    }
    Ok(())
}

/// Writes a whole file through a temporary one beside it, so a crash leaves the old file. The
/// temporary file's name is this write's own, so two programs saving the same file at once
/// can't take each other's away, and the folders' readers skip it (its name has dots).
pub fn put(path: &Path, text: &str) -> std::io::Result<()> {
    static WRITES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| at(dir, e))?;
    }
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let n = WRITES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = path.with_file_name(format!(".{name}.{}.{n}.new", std::process::id()));
    match std::fs::write(&tmp, text).map_err(|e| at(&tmp, e)).and_then(|()| std::fs::rename(&tmp, path).map_err(|e| at(path, e))) {
        Ok(()) => Ok(()),
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            Err(e)
        }
    }
}

/// The lines worth keeping: said lines and notes, not a reply still being written or a failure.
pub fn lines_text(lines: &[Line]) -> String {
    let mut out = String::new();
    for line in lines.iter().filter(|l| matches!(l.state, LineState::Said | LineState::Note)) {
        let (side, from) = line.aside.as_ref().map(|a| (a.side.clone(), a.from.to_string())).unwrap_or_default();
        let (text, reasoning) = (keep_breaks(&line.text), keep_breaks(&line.reasoning));
        let reply = line.reply.map(|r| r.to_string()).unwrap_or_default();
        let (whose, kept, undone) = line.noted.as_ref().map(|n| (n.whose.clone(), n.text.clone(), if n.undone { "1" } else { "0" })).unwrap_or_default();
        let (reactions, files) = (line.reactions.join(" "), line.files.join("/"));
        let (run, change, heard) = (line.run.clone().unwrap_or_default(), line.change.clone().unwrap_or_default(), line.heard.clone().unwrap_or_default());
        out.push_str(&format!("line={}\n", join(&[&line.speaker, &text, &reasoning, &line.secs.to_string(), &line.at.to_string(), &side, &from, &reply, &reactions, &files, &whose, &kept, undone, &run, &change, &heard])));
    }
    out
}

pub fn lines_of(text: &str) -> Vec<Line> {
    text.lines().filter_map(|l| l.strip_prefix("line=")).filter_map(parse_line).collect()
}

pub fn room_text(r: &Room) -> String {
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
pub fn parse_room(id: &str, text: &str) -> Room {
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

pub fn side_text(s: &Side) -> String {
    format!("chat={}\nfrom={}\nto={}\n{}", field(&s.chat), field(&s.from), field(&s.to), lines_text(&s.lines))
}

pub fn parse_side(id: &str, text: &str) -> Option<Side> {
    let get = |key: &str| text.lines().find_map(|l| l.strip_prefix(key)).map(|v| v.trim().to_string()).filter(|v| !v.is_empty());
    Some(Side { id: id.to_string(), chat: get("chat=")?, from: get("from=")?, to: get("to=")?, lines: lines_of(text) })
}

pub fn keep_breaks(s: &str) -> String {
    s.replace('\r', "").replace('\n', &NL.to_string())
}

/// A field written with [keep_breaks], with its line breaks again.
pub fn breaks_back(s: &str) -> String {
    s.replace(NL, "\n")
}

pub fn field(s: &str) -> String {
    s.replace(['\n', '\r', SEP], " ")
}

pub fn join(parts: &[&str]) -> String {
    parts.iter().map(|p| field(p)).collect::<Vec<_>>().join(&SEP.to_string())
}

/// speaker, text, reasoning, seconds, when, the side conversation a note points at and where
/// in it, the line replied to, the reactions (by spaces), the files (by slashes), and a noted
/// line's memory, text and whether it was undone, the routine or webhook a run line starts, and
/// the change a change line made, and what the conversation's Rivets are told of a note.
/// The first build wrote only the first two.
pub fn parse_line(v: &str) -> Option<Line> {
    let mut p = v.split(SEP);
    let mut line = Line::said(p.next()?, p.next()?.replace(NL, "\n"));
    if line.speaker.is_empty() {
        line.state = LineState::Note;
    }
    line.reasoning = p.next().unwrap_or_default().replace(NL, "\n");
    line.secs = p.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    line.at = p.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let side = p.next().unwrap_or_default();
    let from = p.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    if !side.is_empty() {
        line.aside = Some(Aside { side: side.to_string(), from });
    }
    line.reply = p.next().and_then(|s| s.parse().ok());
    line.reactions = p.next().unwrap_or_default().split_whitespace().map(String::from).collect();
    line.files = p.next().unwrap_or_default().split('/').filter(|f| !f.is_empty() && *f != "." && *f != "..").map(String::from).collect();
    let (whose, kept, undone) = (p.next().unwrap_or_default(), p.next().unwrap_or_default(), p.next().unwrap_or_default());
    if !whose.is_empty() {
        line.noted = Some(Noted { whose: whose.to_string(), text: kept.to_string(), undone: undone == "1" });
    }
    line.run = p.next().filter(|r| !r.is_empty()).map(str::to_string);
    line.change = p.next().filter(|c| safe(c)).map(str::to_string);
    line.heard = p.next().filter(|h| !h.is_empty() && line.state == LineState::Note).map(str::to_string);
    Some(line)
}

/// id, name, title, soul, model, color, lead, archived, pose, replies, picture, and what its
/// changes may do without a card. The lead mark is from builds before rooms of their own, and
/// is written as 0.
pub fn rivet_record(r: &Rivet) -> String {
    let [a, b, c] = r.face.color;
    let color = format!("{a:02x}{b:02x}{c:02x}");
    join(&[&r.id, &r.name, &r.title, &r.soul, &r.model, &color, "0", if r.archived { "1" } else { "0" }, &r.face.pose, r.replies.name(), &r.face.picture, &r.may.record()])
}

/// A Rivet, and whether an older build marked it the lead.
pub fn parse_rivet(v: &str) -> Option<(Rivet, bool)> {
    let p: Vec<&str> = v.split(SEP).collect();
    if p.len() < 8 || p[0].is_empty() || p[1].is_empty() {
        return None;
    }
    let color = u32::from_str_radix(p[5], 16).ok()?;
    // The first build wrote no pose: those Rivets get the solo pose.
    let pose = p.get(8).filter(|n| crate::desk::POSES.contains(n)).unwrap_or(&"solo").to_string();
    let rivet = Rivet {
        id: p[0].to_string(),
        name: p[1].to_string(),
        title: p[2].to_string(),
        soul: p[3].to_string(),
        model: p[4].to_string(),
        face: Face { pose, color: [(color >> 16) as u8, (color >> 8) as u8, color as u8], picture: p.get(10).filter(|s| s.len() == 16 && s.bytes().all(|b| b.is_ascii_hexdigit())).unwrap_or(&"").to_string() },
        archived: p[7] == "1",
        replies: Replies::parse(p.get(9).unwrap_or(&"")),
        computer: rivet_computer::Settings::default(),
        may: crate::changes::Allow::parse(p.get(11).unwrap_or(&"")),
    };
    Some((rivet, p[6] == "1"))
}

/// id, the Rivet who suggested it, the conversation, the new Rivet's name, title, soul and model,
/// what it's asked first and why.
pub fn offer_record(o: &Offer) -> String {
    join(&[&o.id, &o.from, &o.conv, &o.new.name, &o.new.title, &o.new.soul, &o.new.model, &keep_breaks(&o.first), &o.why])
}

pub fn parse_offer(v: &str) -> Option<Offer> {
    let p: Vec<&str> = v.split(SEP).collect();
    if p.len() < 9 || !safe(p[0]) || p[3].is_empty() {
        return None;
    }
    let new = NewRivet { name: p[3].into(), title: p[4].into(), soul: p[5].into(), model: p[6].into() };
    Some(Offer { id: p[0].into(), from: p[1].into(), conv: p[2].into(), new, first: p[7].replace(NL, "\n"), why: p[8].into() })
}

/// id, who asked, the Rivet changed, the conversation, its state and why, then the name, title,
/// pose, color and picture before and after.
pub fn change_record(c: &Change) -> String {
    let look = |l: &Look| {
        let [a, b, x] = l.face.color;
        [l.name.clone(), l.title.clone(), l.face.pose.clone(), format!("{a:02x}{b:02x}{x:02x}"), l.face.picture.clone()]
    };
    let (before, after) = (look(&c.before), look(&c.after));
    let mut parts: Vec<&str> = vec![&c.id, &c.from, &c.rivet, &c.conv, c.state.name(), &c.why];
    parts.extend(before.iter().chain(after.iter()).map(String::as_str));
    join(&parts)
}

pub fn parse_change(v: &str) -> Option<Change> {
    let p: Vec<&str> = v.split(SEP).collect();
    if p.len() < 16 || !safe(p[0]) {
        return None;
    }
    let look = |q: &[&str]| -> Option<Look> {
        let color = u32::from_str_radix(q[3], 16).ok()?;
        let picture = if q[4].len() == 16 && q[4].bytes().all(|b| b.is_ascii_hexdigit()) { q[4].to_string() } else { String::new() };
        Some(Look { name: q[0].into(), title: q[1].into(), face: Face { pose: q[2].into(), color: [(color >> 16) as u8, (color >> 8) as u8, color as u8], picture } })
    };
    Some(Change { id: p[0].into(), from: p[1].into(), rivet: p[2].into(), conv: p[3].into(), state: State::parse(p[4])?, why: p[5].into(), before: look(&p[6..11])?, after: look(&p[11..16])? })
}

/// title, Rivet, column, and the conversation it came from (not in builds before chats), then
/// what a card holds beside them ([`Task::record_more`]), which a line from before has none of.
/// A program from before reads the first four and writes only those back, so a board it saves
/// keeps its cards, their columns and conversations, and loses the rest.
pub fn parse_task(v: &str) -> Option<Task> {
    let p: Vec<&str> = v.split(SEP).collect();
    if p.len() < 3 {
        return None;
    }
    let mut task = Task { title: p[0].to_string(), rivet: p[1].to_string(), state: TaskState::parse(p[2])?, conv: p.get(3).unwrap_or(&"").to_string(), ..Task::default() };
    task.read_more(p.get(4..).unwrap_or_default());
    Some(task)
}

#[cfg(test)]
mod line_tests {
    use super::*;

    #[test]
    fn replies_reactions_files_and_noted_lines_are_kept() {
        let lines = vec![
            Line { at: 5, ..Line::said("Nova", "Two places.") },
            Line { reply: Some(0), reactions: vec!["👍".into(), "🎉".into()], files: vec!["menu 2.pdf".into(), "photo.png".into()], ..Line::said("You", "This one?\nOr that?") },
            Line { noted: Some(Noted { whose: "rivet:nova".into(), text: "Sam is vegetarian.".into(), undone: true }), ..Line::note("Nova noted: Sam is vegetarian.") },
        ];
        assert_eq!(lines_of(&lines_text(&lines)), lines);
        let old = lines_of("line=Nova\u{1f}Hi\n");
        assert_eq!(old[0], Line::said("Nova", "Hi"), "a line from an older build still reads");
    }

    #[test]
    fn a_picture_face_is_kept_and_a_record_without_one_still_reads() {
        let mut r = Desk::sample().rivets.remove(0);
        r.face.picture = "0123456789abcdef".into();
        assert_eq!(parse_rivet(&rivet_record(&r)).unwrap().0.face, r.face);
        r.face.picture.clear();
        let old = rivet_record(&r).rsplit_once(SEP).unwrap().0.to_string();
        assert_eq!(parse_rivet(&old).unwrap().0.face, r.face, "a record from before pictures");
        assert_eq!(parse_rivet(&format!("{old}{SEP}../../etc")).unwrap().0.face.picture, "", "only a stamp is read");
    }

    #[test]
    fn a_deleted_rivets_saved_tool_list_goes_with_it() {
        let data = std::env::temp_dir().join(format!("rivet-team-tool-lists-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&data);
        let mut desk = Desk::sample();
        for id in ["nova", "ada"] {
            std::fs::create_dir_all(data.join(COMPUTER_TOOLS)).unwrap();
            std::fs::write(
                computer_tools(&data, id),
                "	run	Run a command.
",
            )
            .unwrap();
        }
        write_data(&desk, &data).unwrap();
        assert!(computer_tools(&data, "nova").exists() && computer_tools(&data, "ada").exists());
        for id in ["nova", "ada"] {
            std::fs::write(data.join(COMPUTER_TOOLS).join(format!("{id}{}", rivet_computer::mcp::KEPT)), "{}").unwrap();
        }
        desk.delete("ada");
        write_data(&desk, &data).unwrap();
        assert!(computer_tools(&data, "nova").exists() && !computer_tools(&data, "ada").exists());
        assert!(data.join(COMPUTER_TOOLS).join("nova.json").exists() && !data.join(COMPUTER_TOOLS).join("ada.json").exists(), "and the tools kept whole beside it");
        let _ = std::fs::remove_dir_all(&data);
    }

    #[test]
    fn a_suggested_rivet_waits_across_a_restart() {
        let data = std::env::temp_dir().join(format!("rivet-team-offers-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&data);
        let mut desk = Desk::sample();
        let s = crate::board::Suggestion { new: NewRivet { name: "Juno".into(), title: "Reviews".into(), soul: "Careful.".into(), model: String::new() }, first: "Read the reviews.\nThen tell Nova.".into(), why: "Nobody reads reviews.".into(), refused: None };
        desk.offer("nova", &Conv::Chat("nova".into()), &s).unwrap();
        write_data(&desk, &data).unwrap();
        let mut back = Desk::empty();
        read_data(&mut back, Old::default(), &data);
        assert_eq!(back.offers, desk.offers);
        assert_eq!(back.offers[0].first, "Read the reviews.\nThen tell Nova.");
        let _ = std::fs::remove_dir_all(&data);
    }

    #[test]
    fn changes_and_what_a_rivet_may_change_are_kept() {
        let data = std::env::temp_dir().join(format!("rivet-team-changes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&data);
        let mut desk = Desk::sample();
        desk.rivets[0].may = crate::changes::Allow { own: true, others: false };
        let chat = Conv::Chat("nova".into());
        let ask = crate::changes::Ask { rivet: "Kai".into(), name: "Juno".into(), why: "Shorter.".into(), ..Default::default() };
        desk.ask_change("nova", &chat, &ask, None).unwrap();
        let own = crate::changes::Ask { title: "Trips".into(), ..Default::default() };
        desk.ask_change("nova", &chat, &own, None).unwrap();
        write_data(&desk, &data).unwrap();
        let mut back = Desk::empty();
        read_data(&mut back, Old::default(), &data);
        assert_eq!(back.changes, desk.changes);
        assert_eq!(back.rivets, desk.rivets, "the switches are kept with the Rivet");
        assert_eq!(back.lines(&chat), desk.lines(&chat), "a change line keeps its change");
        assert_eq!(crate::changes::Allow::parse(&crate::changes::Allow { own: true, others: true }.record()), crate::changes::Allow { own: true, others: true });
        let old = rivet_record(&desk.rivets[1]);
        assert_eq!(parse_rivet(old.rsplit_once(SEP).unwrap().0).unwrap().0.may, crate::changes::Allow::default(), "a record from before the switches");
        for off in [crate::changes::Allow { own: false, others: false }, crate::changes::Allow { own: false, others: true }] {
            assert_eq!(crate::changes::Allow::parse(&off.record()), off, "a switch the person turned off stays off");
        }
        for (old, own_on) in [("", true), ("others", true), ("own", true)] {
            assert_eq!(crate::changes::Allow::parse(old).own, own_on, "{old:?}, written while changes to itself started off");
        }
        let _ = std::fs::remove_dir_all(&data);
    }

    #[test]
    fn the_sidebar_layout_is_kept_with_the_rivets() {
        let data = std::env::temp_dir().join(format!("rivet-team-layout-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&data);
        let mut desk = Desk::sample();
        desk.pin("kai", 0);
        desk.pin("nova", 0);
        let dev = desk.add_section("Dev").unwrap();
        desk.add_section("Clients").unwrap();
        desk.put_in_section("milo", Some(&dev), 0);
        desk.collapse(&dev, true);
        write_data(&desk, &data).unwrap();
        let mut back = Desk::empty();
        read_data(&mut back, Old::default(), &data);
        assert_eq!(back.layout, desk.layout);
        assert_eq!(back.layout.pinned, ["nova", "kai"], "pins keep the order they were put in");
        assert!(back.layout.sections[0].collapsed, "a folded section stays folded");
        let mut teams = back.clone();
        teams.set_team_lead(&dev, Some("milo"));
        teams.set_overall(Some("nova"));
        write_data(&teams, &data).unwrap();
        let mut again = Desk::empty();
        read_data(&mut again, Old::default(), &data);
        assert_eq!((again.layout.sections[0].lead.as_deref(), again.layout.overall.as_deref()), (Some("milo"), Some("nova")), "a team keeps its lead");
        assert_eq!(Layout::from_json(&teams.layout.json()), teams.layout);
        let old: String = layout_text(&teams.layout).lines().filter(|l| l.starts_with("pinned=") || l.starts_with("section=")).map(|l| format!("{l}\n")).collect();
        assert_eq!(parse_layout(&old).sections.len(), 2, "a layout from before teams still reads");
        let mut text = layout_text(&desk.layout);
        text.push_str("pinned=gone\n");
        let mut fresh = Desk::sample();
        fresh.set_layout(parse_layout(&text));
        assert_eq!(fresh.layout, desk.layout, "a Rivet that isn't there is left out");
        let _ = std::fs::remove_dir_all(&data);
    }

    /// What a program from before the card's details does with the tasks file: it reads each
    /// line's first four fields and writes those back.
    fn old_program_saves(data: &Path) {
        let text = std::fs::read_to_string(data.join("tasks")).unwrap();
        let old: String = text.lines().filter_map(|l| l.strip_prefix("task=")).map(|v| format!("task={}\n", v.split(SEP).take(4).collect::<Vec<_>>().join(&SEP.to_string()))).collect();
        std::fs::write(data.join("tasks"), old).unwrap();
    }

    fn board_dir(name: &str) -> std::path::PathBuf {
        let data = std::env::temp_dir().join(format!("rivet-team-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&data);
        std::fs::create_dir_all(&data).unwrap();
        data
    }

    fn load(data: &Path) -> Desk {
        let mut desk = Desk::empty();
        read_data(&mut desk, Old::default(), data);
        desk
    }

    #[test]
    fn a_board_from_before_loads_and_its_cards_get_ids_that_stay() {
        let data = board_dir("old-board");
        std::fs::write(data.join("tasks"), format!("task=RSVP page{SEP}Milo{SEP}working{SEP}room:sams-birthday\ntask=RSVP page{SEP}Milo{SEP}done{SEP}room:sams-birthday\ntask=Book the table{SEP}Nova{SEP}live\n")).unwrap();
        let desk = load(&data);
        let cards: Vec<(&str, &str, TaskState, &str)> = desk.tasks.iter().map(|t| (t.title.as_str(), t.rivet.as_str(), t.state, t.conv.as_str())).collect();
        assert_eq!(cards, [("RSVP page", "Milo", TaskState::Working, "room:sams-birthday"), ("RSVP page", "Milo", TaskState::Done, "room:sams-birthday"), ("Book the table", "Nova", TaskState::Working, "")]);
        let ids: Vec<String> = desk.tasks.iter().map(|t| t.id.clone()).collect();
        assert!(ids.iter().all(|id| id.len() == 10) && ids[0] != ids[1], "each gets an id on its first load: {ids:?}");
        for t in &desk.tasks {
            assert_eq!((t.made, t.moved, t.line, t.priority, t.due, &t.by, t.history.len()), (0, 0, None, crate::card::Priority::None, None, &crate::card::Who::Unknown, 0), "and no age or anything else it never had");
        }
        assert_eq!(load(&data).tasks, desk.tasks, "loaded again before anything saved, the ids are the same");
        write_data(&desk, &data).unwrap();
        assert_eq!(load(&data).tasks, desk.tasks, "and once saved they are the file's");
        let _ = std::fs::remove_dir_all(&data);
    }

    #[test]
    fn a_cards_details_are_kept_at_the_end_of_its_line() {
        use crate::card::{Change, Clock, Due, Priority, Step, Who};
        let data = board_dir("new-board");
        let mut desk = Desk { clock: Some(Clock::set(2026, 12, 5, 12, 0)), ..Desk::sample() };
        let noon = desk.time().at;
        let i = desk.add_card("Write the invite", "Ada", TaskState::ToDo, "chat:ada", Who::Rivet("Nova".into()), Some(4));
        let t = &mut desk.tasks[i];
        t.priority = Priority::Urgent;
        t.due = Due::parse("2026-12-10 14:00");
        t.notes = "Use the draft.\nSam likes it short.".into();
        t.move_to(TaskState::Working, Who::Rivet("Ada".into()), noon + 60);
        t.move_to(TaskState::NeedsYou, Who::Person, noon + 120);
        t.waiting = "Which card pays the deposit?".into();
        let j = desk.add_card("Order the cake", "Kai", TaskState::ToDo, "chat:kai", Who::Person, None);
        desk.tasks[j].due = Due::parse("2026-12-08");
        write_data(&desk, &data).unwrap();
        let text = std::fs::read_to_string(data.join("tasks")).unwrap();
        let line = text.lines().find(|l| l.contains("Write the invite") && l.contains("chat:ada")).unwrap();
        assert!(line.starts_with(&format!("task=Write the invite{SEP}Ada{SEP}needs{SEP}chat:ada{SEP}")), "the first four fields are where they always were: {line:?}");
        assert_eq!(text.lines().count(), desk.tasks.len(), "one line a card, whatever its notes hold");
        let back = load(&data);
        assert_eq!(back.tasks, desk.tasks, "everything comes back");
        let t = &back.tasks[i];
        assert_eq!((t.priority, t.due.map(|d| d.text()), t.notes.as_str(), t.waiting.as_str(), t.line, t.made, t.moved), (Priority::Urgent, Some("2026-12-10 14:00".into()), "Use the draft.\nSam likes it short.", "Which card pays the deposit?", Some(4), noon, noon + 120));
        assert_eq!(t.history, [Step { from: TaskState::ToDo, to: TaskState::Working, by: Who::Rivet("Ada".into()), at: noon + 60, what: Change::Moved }, Step { from: TaskState::Working, to: TaskState::NeedsYou, by: Who::Person, at: noon + 120, what: Change::Moved }]);
        let cut = format!("task=Write the invite{SEP}Ada{SEP}todo{SEP}chat:ada{SEP}../../etc{SEP}loud{SEP}Dec 10{SEP}root{SEP}-4{SEP}soon{SEP}x{SEP}{SEP}{SEP}todo\u{1c}nowhere");
        let odd = parse_task(cut.strip_prefix("task=").unwrap()).unwrap();
        assert_eq!(odd, Task { title: "Write the invite".into(), rivet: "Ada".into(), state: TaskState::ToDo, conv: "chat:ada".into(), ..Task::default() }, "a field that doesn't read is left at nothing, and the card still loads");
        let _ = std::fs::remove_dir_all(&data);
    }

    #[test]
    fn a_program_from_before_keeps_the_cards_and_drops_their_details() {
        use crate::card::{Clock, Due, Priority, Who};
        let data = board_dir("old-writer");
        let mut desk = Desk { clock: Some(Clock::set(2026, 12, 5, 12, 0)), ..Desk::empty() };
        let i = desk.add_card("Write the invite", "Ada", TaskState::ToDo, "chat:ada", Who::Rivet("Nova".into()), Some(4));
        desk.tasks[i].priority = Priority::High;
        desk.tasks[i].due = Due::parse("2026-12-10");
        desk.tasks[i].notes = "Use the draft.".into();
        desk.tasks[i].move_to(TaskState::NeedsYou, Who::Rivet("Ada".into()), 99);
        desk.tasks[i].waiting = "Which card?".into();
        desk.add_card("Order the cake", "Kai", TaskState::Working, "chat:kai", Who::Person, None);
        write_data(&desk, &data).unwrap();
        old_program_saves(&data);
        let after = load(&data);
        let cards: Vec<(&str, &str, TaskState, &str)> = after.tasks.iter().map(|t| (t.title.as_str(), t.rivet.as_str(), t.state, t.conv.as_str())).collect();
        assert_eq!(cards, [("Write the invite", "Ada", TaskState::NeedsYou, "chat:ada"), ("Order the cake", "Kai", TaskState::Working, "chat:kai")], "every card, its Rivet, its column and its conversation are kept");
        for t in &after.tasks {
            let bare = Task { title: t.title.clone(), rivet: t.rivet.clone(), state: t.state, conv: t.conv.clone(), id: t.id.clone(), ..Task::default() };
            assert_eq!(t, &bare, "priority, due day, notes, the question, who and when, the line and the history are lost");
            assert_eq!(t.id.len(), 10, "and each card has an id again");
        }
        assert_ne!(after.tasks[0].id, desk.tasks[0].id, "a new id: the one it had went with the rest");
        assert_eq!(load(&data).tasks, after.tasks, "which then stays");
        let _ = std::fs::remove_dir_all(&data);
    }

    #[test]
    fn two_windows_saving_at_once_both_save() {
        let data = std::env::temp_dir().join(format!("rivet-team-two-windows-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&data);
        let desk = Desk::sample();
        let windows: Vec<_> = (0..4)
            .map(|_| {
                let (desk, data) = (desk.clone(), data.clone());
                std::thread::spawn(move || (0..100).map(|_| write_data(&desk, &data)).collect::<std::io::Result<Vec<()>>>())
            })
            .collect();
        for w in windows {
            w.join().unwrap().unwrap();
        }
        let mut back = Desk::empty();
        read_data(&mut back, Old::default(), &data);
        assert_eq!(back.rivets.len(), desk.rivets.len());
        let left: Vec<_> = std::fs::read_dir(&data).unwrap().flatten().map(|f| f.file_name().to_string_lossy().into_owned()).filter(|n| n.ends_with(".new")).collect();
        assert!(left.is_empty(), "no temporary files left behind: {left:?}");
        let _ = std::fs::remove_dir_all(&data);
    }

    #[test]
    fn a_tool_list_being_written_is_left_alone() {
        let data = std::env::temp_dir().join(format!("rivet-team-tools-writing-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&data);
        std::fs::create_dir_all(data.join(COMPUTER_TOOLS)).unwrap();
        let writing = data.join(COMPUTER_TOOLS).join("nova.json.tmp");
        std::fs::write(&writing, "{}").unwrap();
        write_data(&Desk::sample(), &data).unwrap();
        assert!(writing.exists(), "the computer's tool server renames it when it's done");
        let _ = std::fs::remove_dir_all(&data);
    }

    #[test]
    fn a_failed_save_names_the_file() {
        let data = std::env::temp_dir().join(format!("rivet-team-failed-save-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&data);
        std::fs::create_dir_all(&data).unwrap();
        std::fs::write(data.join("chats"), "a file where the folder goes").unwrap();
        let e = write_data(&Desk::sample(), &data).unwrap_err().to_string();
        assert!(e.starts_with(&data.join("chats").display().to_string()), "{e}");
        let _ = std::fs::remove_dir_all(&data);
    }
}
