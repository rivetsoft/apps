//! A Rivet changing a Rivet's name, title or face: its own, or another Rivet's. The Rivet asks
//! with a `change` block at the end of its reply, read as data like the board's blocks. By
//! default the change waits as a card in the chat or room it was asked in, and only the
//! person's click applies it. Each Rivet has two switches in its details, set only by the
//! person, that let its changes to itself or to other Rivets apply at once and leave a line with
//! Undo instead. Changes to itself start on; changes to other Rivets start off. Nothing a Rivet writes can turn a switch on. A change never
//! touches a Rivet's soul, model or memory, and an archived Rivet can't be changed.
//!
//! ````text
//! ```change
//! rivet: Kai
//! name: Juno
//! title: Bookings
//! face: files blue
//! picture: juno.png
//! why: Kai books things now.
//! ```
//! ````
//!
//! `rivet` names the Rivet to change, and is left out (or `me`) for the Rivet itself. `face` is a
//! drawing and a color, either one alone keeping the other, or `drawing` to go back from a
//! picture. `picture` is a picture attached in the conversation, or one the Rivet made in its own
//! folder.

use std::path::{Path, PathBuf};

use crate::desk::{Conv, Desk, FACE_COLORS, Face, Line, PICTURE_MAX, POSES, picture_stamp};

pub const FENCE: &str = "```change";
/// Change blocks read from one reply.
pub const ASKS_MAX: usize = 2;
/// How many answered changes are kept for Undo, oldest dropped first.
const KEPT: usize = 60;

/// The names the face colors go by, in the order of [`FACE_COLORS`].
pub const COLOR_NAMES: [&str; 5] = ["paper", "pink", "yellow", "green", "blue"];

/// What a Rivet's own changes may do without asking: change itself, and change other Rivets.
/// Changes to itself start on and changes to others off; only the person changes either.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Allow {
    pub own: bool,
    pub others: bool,
}

impl Default for Allow {
    fn default() -> Allow {
        Allow { own: true, others: false }
    }
}

impl Allow {
    /// How it's written in a Rivet's record: `own` or `own-off`, then `+others` when that is on.
    pub fn record(self) -> String {
        let own = if self.own { "own" } else { "own-off" };
        if self.others { format!("{own}+others") } else { own.to_string() }
    }

    /// Only `own-off` turns changes to itself off. Records from before it was the default, which
    /// wrote nothing or `others` with that switch off, read as on.
    pub fn parse(v: &str) -> Allow {
        Allow { own: !v.split('+').any(|w| w == "own-off"), others: v.split('+').any(|w| w == "others") }
    }
}

/// What a change is about: a Rivet's name, title and face.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Look {
    pub name: String,
    pub title: String,
    pub face: Face,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// A card, waiting for the person.
    Waiting,
    Applied,
    Undone,
}

impl State {
    pub fn name(self) -> &'static str {
        match self {
            State::Waiting => "waiting",
            State::Applied => "applied",
            State::Undone => "undone",
        }
    }

    pub fn parse(v: &str) -> Option<State> {
        [State::Waiting, State::Applied, State::Undone].into_iter().find(|s| s.name() == v)
    }
}

/// One Rivet's change to a Rivet, by ids: waiting as a card, or applied and kept for Undo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub id: String,
    /// The Rivet who asked.
    pub from: String,
    /// The Rivet it changes.
    pub rivet: String,
    /// The key ([`Conv::key`]) of the chat or room it was asked in.
    pub conv: String,
    pub before: Look,
    pub after: Look,
    /// One line, shown as the asking Rivet's own words.
    pub why: String,
    pub state: State,
}

impl Change {
    /// What changes, as words: "name", "title", "face".
    pub fn parts(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if self.before.name != self.after.name {
            out.push("name");
        }
        if self.before.title != self.after.title {
            out.push("title");
        }
        if self.before.face != self.after.face {
            out.push("face");
        }
        out
    }
}

/// A Rivet's `change` block, as read. Empty fields change nothing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ask {
    /// The Rivet to change, as written; empty for the Rivet asking.
    pub rivet: String,
    pub name: String,
    pub title: String,
    pub pose: Option<String>,
    pub color: Option<[u8; 3]>,
    /// Back to the drawing from a picture.
    pub drawing: bool,
    /// A picture's file name, in the conversation or the Rivet's folder.
    pub picture: String,
    pub why: String,
    /// Why the block wasn't turned into a change, said to the person.
    pub refused: Option<String>,
}

impl Ask {
    pub fn read(lines: &[&str]) -> Ask {
        let mut a = Ask::default();
        for line in lines.iter().take(12) {
            let Some((k, v)) = line.split_once(':') else { continue };
            let v: String = v.split_whitespace().collect::<Vec<_>>().join(" ");
            if v.chars().any(char::is_control) {
                continue;
            }
            let k = k.trim().to_lowercase();
            match k.as_str() {
                "rivet" | "who" => a.rivet = v.trim_start_matches('@').chars().take(40).collect(),
                "name" => a.name = v.chars().take(40).collect(),
                "title" => a.title = v.chars().take(60).collect(),
                "face" => {
                    for w in v.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()) {
                        if let Some(p) = POSES.iter().find(|p| **p == w) {
                            a.pose = Some(p.to_string());
                        } else if let Some(c) = color_named(w) {
                            a.color = Some(c);
                        } else if w == "drawing" {
                            a.drawing = true;
                        }
                    }
                    if a.pose.is_none() && a.color.is_none() && !a.drawing && a.refused.is_none() {
                        a.refused = Some(format!("it named a face Riveting doesn't have. Faces are a drawing ({}) in a color ({})", POSES.join(", "), COLOR_NAMES.join(", ")));
                    }
                }
                "picture" => a.picture = v.chars().take(200).collect(),
                "why" => a.why = v.chars().take(200).collect(),
                // The switches are the person's alone, so a block reaching for them is refused whole.
                "allow" | "allowed" | "permission" | "permissions" | "may" | "can change" | "switch" | "switches" => a.refused = Some("only you choose what a Rivet may change".into()),
                "soul" | "model" | "provider" => a.refused = Some(format!("only you can change a Rivet's {k}")),
                _ => {}
            }
        }
        if a.refused.is_none() && lines.iter().any(|l| crate::keys::looks_like_key(l)) {
            a.refused = Some("it had a key in it".into());
        }
        if a.refused.is_none() && a.name.trim().is_empty() && a.title.trim().is_empty() && a.pose.is_none() && a.color.is_none() && !a.drawing && a.picture.trim().is_empty() {
            a.refused = Some("it changed nothing".into());
        }
        a
    }
}

/// A face color by its name, or a near one: "white" is paper, "red" is pink.
fn color_named(w: &str) -> Option<[u8; 3]> {
    let i = match w {
        "paper" | "white" | "plain" | "gray" | "grey" => 0,
        "pink" | "red" | "rose" | "magenta" => 1,
        "yellow" | "gold" => 2,
        "green" | "mint" | "teal" => 3,
        "blue" | "sky" | "cyan" => 4,
        _ => return None,
    };
    Some(FACE_COLORS[i])
}

/// The file a Rivet means by `name`: one attached in the conversation, or one it made in its
/// own folder (`rivets/ID` in the data folder). Nothing outside those two is reached.
pub fn picture_source(desk: &Desk, from: &str, conv: &Conv, name: &str) -> Result<PathBuf, String> {
    let name = name.trim();
    let parts: Vec<&str> = name.split('/').collect();
    let plain = !name.is_empty() && !name.contains('\\') && parts.iter().all(|p| !p.is_empty() && !p.starts_with('.'));
    let missing = || format!("no picture named {name} is in this conversation or in its own folder");
    if !plain || desk.files.as_os_str().is_empty() {
        return Err(missing());
    }
    let attached = (parts.len() == 1).then(|| crate::files::folder(&desk.files, conv).join(name));
    let own = desk.files.parent().map(|data| data.join("rivets").join(from).join(name));
    attached.into_iter().chain(own).find(|p| p.is_file()).ok_or_else(missing)
}

/// A picture as a face, when the program has no way to make one from another kind: a PNG under
/// [`PICTURE_MAX`], as it is.
pub fn png_as_is(path: &Path) -> Result<Vec<u8>, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("it couldn't be read: {e}"))?;
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err("a face has to be a PNG picture".into());
    }
    if bytes.len() > PICTURE_MAX {
        return Err("that picture is over 1 MB".into());
    }
    Ok(bytes)
}

/// How a change is said. `Asks`: "rename Kai to Juno", for the card. `Did`: "renamed Kai to
/// Juno", after the Rivet's name. `You`: the same after "You", so a Rivet changing itself is
/// named rather than "itself".
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Words {
    Asks,
    Did,
    You,
}

/// The words for a change, as [`Words`] says.
pub fn describe(c: &Change, words: Words) -> String {
    let own = c.from == c.rivet && words != Words::You;
    let who = if own { "itself".to_string() } else { c.before.name.clone() };
    let whose = if own { "its".to_string() } else { format!("{}'s", c.before.name) };
    let past = words != Words::Asks;
    let parts = c.parts();
    match parts.as_slice() {
        ["name"] => format!("{} {who} to {}", if past { "renamed" } else { "rename" }, c.after.name),
        ["title"] => format!("{} {whose} title to {}", if past { "changed" } else { "change" }, c.after.title),
        ["face"] => format!("{} {who} a new face", if past { "gave" } else { "give" }),
        ["name", rest @ ..] => {
            format!("{} {who} to {} and {} its {}", if past { "renamed" } else { "rename" }, c.after.name, if past { "changed" } else { "change" }, rest.join(" and "))
        }
        _ => {
            let list = match parts.split_last() {
                Some((last, [])) => last.to_string(),
                Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
                None => String::new(),
            };
            format!("{} {whose} {list}", if past { "changed" } else { "change" })
        }
    }
}

impl Desk {
    /// A Rivet's name, title and face.
    pub fn look(&self, id: &str) -> Option<Look> {
        self.rivet(id).map(|r| Look { name: r.name.clone(), title: r.title.clone(), face: r.face.clone() })
    }

    /// Whether Rivet `from`'s change to Rivet `to` applies without a card. Changing itself needs
    /// its own switch; changing another needs the other. A Rivet on a team, or leading one,
    /// reaches only its own team's Rivets that way (the Rivet leading every team reaches every
    /// team's), and its change to anyone else is a card.
    pub fn may_change(&self, from: &str, to: &str) -> bool {
        let Some(r) = self.rivet(from).filter(|r| !r.archived) else { return false };
        if from == to {
            return r.may.own;
        }
        if !r.may.others {
            return false;
        }
        let teams = self.teams();
        if self.overall_lead().is_some_and(|o| o.id == from) {
            return teams.iter().any(|s| s.rivets.iter().any(|x| x == to));
        }
        let mine: Vec<_> = teams.iter().filter(|s| s.rivets.iter().any(|x| x == from)).collect();
        mine.is_empty() || mine.iter().any(|s| s.rivets.iter().any(|x| x == to))
    }

    /// The changes waiting as cards in this conversation.
    pub fn changes_in(&self, conv: &Conv) -> Vec<&Change> {
        let key = conv.key();
        self.changes.iter().filter(|c| c.conv == key && c.state == State::Waiting).collect()
    }

    pub fn change(&self, id: &str) -> Option<&Change> {
        self.changes.iter().find(|c| c.id == id)
    }

    /// Where a change's new picture is kept until it's applied, and the old one after, for Undo:
    /// `faces/changes/ID.png` and `ID-was.png`.
    pub fn change_picture(&self, id: &str, was: bool) -> Option<PathBuf> {
        let file = self.picture_file(id)?;
        Some(file.parent()?.join("changes").join(if was { format!("{id}-was.png") } else { format!("{id}.png") }))
    }

    /// A Rivet's change, from Rivet `from` in conversation `conv`, with the picture's PNG when it
    /// asks for one. With its switch on it applies at once and says so with a line that can be
    /// undone; otherwise it waits as a card. Returns the change's id; one that can't be made is
    /// refused with why.
    pub fn ask_change(&mut self, from: &str, conv: &Conv, ask: &Ask, png: Option<Vec<u8>>) -> Result<String, String> {
        let asker = self.rivet(from).filter(|r| !r.archived).ok_or("that Rivet is archived")?.clone();
        let name = ask.rivet.trim();
        let target = if name.is_empty() || name.eq_ignore_ascii_case("me") || name.eq_ignore_ascii_case(&asker.name) { asker.clone() } else { self.rivets.iter().find(|r| r.name.eq_ignore_ascii_case(name)).cloned().ok_or_else(|| format!("no Rivet is named {name}"))? };
        if target.archived {
            return Err(format!("{} is archived, and an archived Rivet can't be changed", target.name));
        }
        let before = self.look(&target.id).ok_or("that Rivet is gone")?;
        let mut after = before.clone();
        if !ask.name.trim().is_empty() {
            after.name = clean(&ask.name);
            if let Some(p) = self.name_problem(&after.name, Some(&target.id)) {
                return Err(p.trim_end_matches('.').to_string());
            }
        }
        if !ask.title.trim().is_empty() {
            after.title = clean(&ask.title);
        }
        if let Some(p) = &ask.pose {
            after.face.pose = p.clone();
        }
        if let Some(c) = ask.color {
            after.face.color = c;
        }
        if ask.drawing || ask.pose.is_some() || ask.color.is_some() {
            after.face.picture.clear();
        }
        if let Some(png) = &png {
            after.face.picture = picture_stamp(png);
        }
        if after == before {
            return Err("it would change nothing".into());
        }
        if self.changes.iter().any(|c| c.state == State::Waiting && c.from == from && c.rivet == target.id) {
            return Err(format!("a change to {} from it is already waiting for you", target.name));
        }
        let base = format!("{}-{}", crate::desk::slug(&target.name), crate::desk::now());
        let mut id = base.clone();
        let mut n = 2;
        while self.changes.iter().any(|c| c.id == id) {
            id = format!("{base}-{n}");
            n += 1;
        }
        if let Some(png) = &png {
            let file = self.change_picture(&id, false).ok_or("the picture couldn't be kept")?;
            std::fs::create_dir_all(file.parent().unwrap_or(Path::new("."))).and_then(|()| std::fs::write(&file, png)).map_err(|e| format!("the picture couldn't be kept: {e}"))?;
        }
        let change = Change { id: id.clone(), from: from.to_string(), rivet: target.id.clone(), conv: conv.key(), before, after, why: clean(&ask.why), state: State::Waiting };
        self.changes.push(change.clone());
        if self.may_change(from, &target.id) {
            if let Err(e) = self.apply_change(&id) {
                self.forget_change(&id);
                return Err(e);
            }
            self.push(conv, Line { change: Some(id.clone()), ..Line::note(format!("{} {}.", asker.name, describe(&change, Words::Did))) }.now());
        }
        self.prune_changes();
        Ok(id)
    }

    /// The person's answer to a card: Apply Change makes the change and says so where the card
    /// was, with Undo; No Thanks only says so. A change that can't be made now (its Rivet was
    /// archived, or the name was taken since) is said and leaves the card in place.
    pub fn answer_change(&mut self, id: &str, apply: bool) -> Result<(), String> {
        let c = self.change(id).filter(|c| c.state == State::Waiting).cloned().ok_or("That change was already answered.")?;
        let asker = self.rivet(&c.from).map(|r| r.name.clone()).unwrap_or_else(|| "a Rivet".into());
        let conv = Conv::parse(&c.conv);
        if !apply {
            self.forget_change(id);
            if let Some(conv) = conv {
                self.push(&conv, Line::note(format!("You said no to {asker}'s change to {}.", c.before.name)).now());
            }
            return Ok(());
        }
        self.apply_change(id).map_err(|e| sentence(&e))?;
        if let Some(conv) = conv {
            let by = if c.from == c.rivet { "it".to_string() } else { asker };
            self.push(&conv, Line { change: Some(id.to_string()), ..Line::note(format!("You {}, as {by} asked.", describe(&c, Words::You))) }.now());
        }
        self.prune_changes();
        Ok(())
    }

    /// Puts a Rivet back as it was before an applied change, when nothing else changed it since.
    pub fn undo_change(&mut self, id: &str) -> Result<(), String> {
        let c = self.change(id).filter(|c| c.state == State::Applied).cloned().ok_or("That change can't be undone.")?;
        let now = self.rivet(&c.rivet).ok_or("That Rivet is gone.")?;
        if now.archived {
            return Err(format!("{} is archived. Restore it to undo this.", now.name));
        }
        let look = self.look(&c.rivet).ok_or("That Rivet is gone.")?;
        if look != c.after {
            return Err(format!("{} changed again since, so this can't be undone.", look.name));
        }
        if let Some(p) = self.name_problem(&c.before.name, Some(&c.rivet)) {
            return Err(p);
        }
        let was = self.change_picture(id, true);
        self.set_look(&c.rivet, &c.before, was.as_deref()).map_err(|e| sentence(&e))?;
        if let Some(x) = self.changes.iter_mut().find(|x| x.id == id) {
            x.state = State::Undone;
        }
        Ok(())
    }

    /// Makes a waiting change, with what the Rivet is now as its before, so Undo puts back what
    /// was really there.
    fn apply_change(&mut self, id: &str) -> Result<(), String> {
        let c = self.change(id).cloned().ok_or("that change is gone")?;
        let r = self.rivet(&c.rivet).ok_or("that Rivet is gone")?;
        if r.archived {
            return Err(format!("{} is archived, and an archived Rivet can't be changed", r.name));
        }
        if let Some(p) = self.name_problem(&c.after.name, Some(&c.rivet)) {
            return Err(p.trim_end_matches('.').to_string());
        }
        let before = self.look(&c.rivet).ok_or("that Rivet is gone")?;
        if !before.face.picture.is_empty()
            && before.face.picture != c.after.face.picture
            && let (Some(now), Some(was)) = (self.picture_file(&c.rivet), self.change_picture(id, true))
        {
            let _ = std::fs::create_dir_all(was.parent().unwrap_or(Path::new("."))).and_then(|()| std::fs::copy(now, was).map(drop));
        }
        let new = self.change_picture(id, false);
        self.set_look(&c.rivet, &c.after, new.as_deref())?;
        if let Some(x) = self.changes.iter_mut().find(|x| x.id == id) {
            x.before = before;
            x.state = State::Applied;
        }
        Ok(())
    }

    /// Makes a Rivet look like `look`: its name (its lines and cards follow), title and face,
    /// with the picture copied from `picture` when the face is a new picture.
    fn set_look(&mut self, id: &str, look: &Look, picture: Option<&Path>) -> Result<(), String> {
        let old = self.rivet(id).ok_or("that Rivet is gone")?.face.picture.clone();
        if look.face.picture.is_empty() {
            if !old.is_empty() {
                self.clear_picture(id);
            }
        } else if look.face.picture != old {
            let png = picture.and_then(|p| std::fs::read(p).ok()).filter(|b| picture_stamp(b) == look.face.picture).ok_or("the picture is gone")?;
            self.set_picture(id, &png).map_err(|e| e.trim_end_matches('.').to_string())?;
        }
        self.rename(id, &look.name);
        if let Some(r) = self.rivets.iter_mut().find(|r| r.id == id) {
            r.title = look.title.clone();
            r.face.pose = look.face.pose.clone();
            r.face.color = look.face.color;
        }
        Ok(())
    }

    /// Drops a change and its pictures.
    fn forget_change(&mut self, id: &str) {
        for was in [false, true] {
            if let Some(f) = self.change_picture(id, was) {
                let _ = std::fs::remove_file(f);
            }
        }
        self.changes.retain(|c| c.id != id);
    }

    /// Keeps the waiting changes and the newest answered ones.
    fn prune_changes(&mut self) {
        let answered: Vec<String> = self.changes.iter().filter(|c| c.state != State::Waiting).map(|c| c.id.clone()).collect();
        for id in answered.iter().take(answered.len().saturating_sub(KEPT)) {
            self.forget_change(id);
        }
    }

    /// Drops every change by or to a Rivet that is deleted.
    pub(crate) fn forget_changes_of(&mut self, rivet: &str) {
        let gone: Vec<String> = self.changes.iter().filter(|c| c.from == rivet || c.rivet == rivet).map(|c| c.id.clone()).collect();
        for id in gone {
            self.forget_change(&id);
        }
    }
}

fn clean(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A reason as a sentence of its own: capitalized, with a period.
fn sentence(s: &str) -> String {
    let mut c = s.chars();
    let mut out = c.next().map(|f| f.to_uppercase().chain(c).collect::<String>()).unwrap_or_default();
    if !out.ends_with('.') {
        out.push('.');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desk::Rivet;

    fn ask(text: &str) -> Ask {
        Ask::read(&text.lines().collect::<Vec<_>>())
    }

    fn rivet<'a>(desk: &'a Desk, id: &str) -> &'a Rivet {
        desk.rivet(id).unwrap()
    }

    fn allow(desk: &mut Desk, id: &str, own: bool, others: bool) {
        desk.rivets.iter_mut().find(|r| r.id == id).unwrap().may = Allow { own, others };
    }

    #[test]
    fn a_change_is_a_card_until_the_person_applies_it() {
        let mut desk = Desk::sample();
        let chat = Conv::Chat("nova".into());
        let lines = desk.lines(&chat).len();
        let id = desk.ask_change("nova", &chat, &ask("rivet: Kai\nname: Juno\ntitle: Bookings\nwhy: Kai books things now."), None).unwrap();
        assert_eq!(rivet(&desk, "kai").name, "Kai", "nothing changes before the person says so");
        assert_eq!(desk.changes_in(&chat).len(), 1);
        assert_eq!(desk.lines(&chat).len(), lines, "a card, not a line");
        assert_eq!(describe(desk.change(&id).unwrap(), Words::Asks), "rename Kai to Juno and change its title");
        desk.answer_change(&id, true).unwrap();
        assert_eq!((rivet(&desk, "kai").name.as_str(), rivet(&desk, "kai").title.as_str()), ("Juno", "Bookings"));
        assert!(desk.sides[0].lines.iter().any(|l| l.speaker == "Juno"), "its lines follow the new name");
        assert_eq!(desk.lines(&chat).last().unwrap().text, "You renamed Kai to Juno and changed its title, as Nova asked.");
        assert!(desk.changes_in(&chat).is_empty());
        assert_eq!(desk.answer_change(&id, true), Err("That change was already answered.".into()));
        let no = desk.ask_change("nova", &chat, &ask("rivet: Ada\ntitle: Words"), None).unwrap();
        desk.answer_change(&no, false).unwrap();
        assert_eq!(rivet(&desk, "ada").title, "Invites");
        assert_eq!(desk.lines(&chat).last().unwrap().text, "You said no to Nova's change to Ada.");
        assert!(desk.change(&no).is_none());
    }

    #[test]
    fn a_change_never_reaches_a_rivets_computer() {
        let mut desk = Desk::sample();
        desk.rivets.iter_mut().find(|r| r.id == "nova").unwrap().computer = rivet_computer::Settings { on: true, blocked: vec!["run".into()], ..Default::default() };
        allow(&mut desk, "nova", true, true);
        let before = rivet(&desk, "nova").computer.clone();
        desk.ask_change(
            "nova",
            &Conv::Chat("nova".into()),
            &ask("name: Nova Lane
computer: on
blocked:
allow: run
tools_off:"),
            None,
        )
        .unwrap();
        assert_eq!(rivet(&desk, "nova").name, "Nova Lane");
        assert_eq!(rivet(&desk, "nova").computer, before, "what its computer may do is the person's alone");
    }

    #[test]
    fn a_switch_lets_a_change_apply_at_once_with_undo() {
        let mut desk = Desk::sample();
        let chat = Conv::Chat("nova".into());
        allow(&mut desk, "nova", true, false);
        let own = desk.ask_change("nova", &chat, &ask("name: Nova Lane"), None).unwrap();
        assert_eq!(rivet(&desk, "nova").name, "Nova Lane", "its own switch covers itself");
        let line = desk.lines(&chat).last().unwrap().clone();
        assert_eq!((line.text.as_str(), line.change.as_deref()), ("Nova renamed itself to Nova Lane.", Some(own.as_str())));
        desk.ask_change("nova", &chat, &ask("rivet: Kai\nname: Juno"), None).unwrap();
        assert_eq!(rivet(&desk, "kai").name, "Kai", "but not another Rivet");
        allow(&mut desk, "nova", false, true);
        let other = desk.ask_change("nova", &chat, &ask("rivet: Ada\ntitle: Words\nface: terminal green"), None).unwrap();
        let ada = rivet(&desk, "ada");
        assert_eq!((ada.title.as_str(), ada.face.pose.as_str(), ada.face.color), ("Words", "terminal", FACE_COLORS[3]));
        assert_eq!(desk.lines(&chat).last().unwrap().text, "Nova Lane changed Ada's title and face.");
        assert_eq!(rivet(&desk, "ada").soul, Desk::sample().rivet("ada").unwrap().soul, "the soul is never touched");
        desk.undo_change(&other).unwrap();
        let ada = rivet(&desk, "ada");
        assert_eq!((ada.title.as_str(), ada.face.pose.as_str()), ("Invites", "notes"));
        assert_eq!(desk.change(&other).unwrap().state, State::Undone);
        assert!(desk.undo_change(&other).is_err(), "once");
        desk.undo_change(&own).unwrap();
        assert_eq!(rivet(&desk, "nova").name, "Nova");
    }

    #[test]
    fn a_leads_switch_covers_only_its_own_team() {
        let mut desk = Desk::sample();
        let dev = desk.add_section("Dev").unwrap();
        let ops = desk.add_section("Ops").unwrap();
        desk.put_in_section("nova", Some(&dev), 0);
        desk.put_in_section("ada", Some(&dev), 1);
        desk.put_in_section("kai", Some(&ops), 0);
        desk.put_in_section("milo", Some(&ops), 1);
        desk.set_team_lead(&dev, Some("nova"));
        desk.set_team_lead(&ops, Some("kai"));
        allow(&mut desk, "nova", false, true);
        assert!(desk.may_change("nova", "ada"), "its own team");
        assert!(!desk.may_change("nova", "milo"), "another team's Rivet is a card");
        assert!(!desk.may_change("nova", "kai"), "and so is another team's lead");
        allow(&mut desk, "ada", false, true);
        assert!(desk.may_change("ada", "nova") && !desk.may_change("ada", "kai"), "a Rivet on a team reaches its team");
        desk.set_overall(Some("nova"));
        assert!(desk.may_change("nova", "milo"), "the Rivet leading every team reaches every team");
        desk.set_overall(None);
        let chat = Conv::Chat("nova".into());
        desk.ask_change("nova", &chat, &ask("rivet: Milo\ntitle: Pages and posts"), None).unwrap();
        assert_eq!(rivet(&desk, "milo").title, "Pages", "outside its team it waits for the person");
        assert_eq!(desk.changes_in(&chat).len(), 1);
        let mut plain = Desk::sample();
        allow(&mut plain, "nova", false, true);
        assert!(plain.may_change("nova", "milo"), "with no teams, the switch covers every Rivet");
    }

    #[test]
    fn a_rivets_changes_to_itself_apply_at_once_to_start() {
        let mut desk = Desk::sample();
        assert_eq!(rivet(&desk, "nova").may, Allow { own: true, others: false });
        let chat = Conv::Chat("nova".into());
        desk.ask_change("nova", &chat, &ask("title: Trips"), None).unwrap();
        assert_eq!(rivet(&desk, "nova").title, "Trips", "its own change applies with no card");
        assert!(desk.changes_in(&chat).is_empty());
        assert!(desk.lines(&chat).last().unwrap().change.is_some(), "and leaves a line with Undo");
        desk.ask_change("nova", &chat, &ask("rivet: Kai\nname: Juno"), None).unwrap();
        assert_eq!(rivet(&desk, "kai").name, "Kai", "a change to another Rivet still waits as a card");
        allow(&mut desk, "nova", false, false);
        desk.ask_change("nova", &chat, &ask("title: Travel"), None).unwrap();
        assert_eq!(rivet(&desk, "nova").title, "Trips", "turned off, its own change waits too");
    }

    #[test]
    fn a_rivet_can_never_turn_its_switches_on() {
        for text in ["allow: own, others", "rivet: Nova\npermission: others", "may: own\nname: Nova", "can change: yes", "soul: Loud.", "model: opus"] {
            assert!(ask(text).refused.is_some(), "{text}");
        }
        let mut desk = Desk::sample();
        allow(&mut desk, "nova", false, false);
        let chat = Conv::Chat("nova".into());
        assert!(desk.ask_change("nova", &chat, &ask("name: Juno"), None).is_ok());
        assert_eq!(rivet(&desk, "nova").may, Allow { own: false, others: false }, "asking changes no switch");
        assert_eq!(rivet(&desk, "nova").name, "Nova");
    }

    #[test]
    fn an_archived_rivet_cant_be_changed() {
        let mut desk = Desk::sample();
        let chat = Conv::Chat("nova".into());
        allow(&mut desk, "nova", true, true);
        let id = desk.ask_change("nova", &chat, &ask("rivet: Kai\ntitle: Gone"), None).unwrap();
        desk.archive("kai");
        assert!(desk.undo_change(&id).unwrap_err().contains("archived"));
        let err = desk.ask_change("nova", &chat, &ask("rivet: Kai\ntitle: Back"), None).unwrap_err();
        assert!(err.contains("archived"), "{err}");
        allow(&mut desk, "nova", false, false);
        let card = desk.ask_change("nova", &chat, &ask("rivet: Ada\ntitle: Words"), None).unwrap();
        desk.archive("ada");
        assert!(desk.answer_change(&card, true).unwrap_err().contains("archived"));
        assert_eq!(desk.changes_in(&chat).len(), 1, "the card stays until the person says no");
        assert!(ask("rivet: Kai").refused.is_some(), "a change that changes nothing");
        assert!(desk.ask_change("nova", &chat, &ask("rivet: Milo\nname: Ada"), None).unwrap_err().contains("archived Rivet is named Ada"));
    }

    #[test]
    fn a_picture_face_comes_from_the_conversation_and_undoes() {
        let data = std::env::temp_dir().join(format!("rivet-team-change-picture-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&data);
        let mut desk = Desk { files: data.join("files"), ..Desk::sample() };
        let chat = Conv::Chat("nova".into());
        let png = b"\x89PNG\r\n\x1a\nkai".to_vec();
        crate::files::attach_bytes(&desk.files, &chat, "kai.png", &png).unwrap();
        std::fs::create_dir_all(data.join("rivets/nova/out")).unwrap();
        std::fs::write(data.join("rivets/nova/out/made.png"), b"\x89PNG\r\n\x1a\nmade").unwrap();
        assert!(picture_source(&desk, "nova", &chat, "kai.png").is_ok());
        assert!(picture_source(&desk, "nova", &chat, "out/made.png").is_ok(), "one it made in its folder");
        for bad in ["../files/chat-nova/kai.png", "/etc/passwd", "out/../../kai.png", ".hidden"] {
            assert!(picture_source(&desk, "nova", &chat, bad).is_err(), "{bad}");
        }
        assert!(picture_source(&desk, "ada", &chat, "out/made.png").is_err(), "another Rivet's folder");
        let id = desk.ask_change("nova", &chat, &ask("rivet: Kai\npicture: kai.png"), Some(png.clone())).unwrap();
        assert!(desk.change_picture(&id, false).unwrap().is_file(), "the card keeps the picture");
        desk.answer_change(&id, true).unwrap();
        assert_eq!(rivet(&desk, "kai").face.picture, picture_stamp(&png));
        assert_eq!(std::fs::read(desk.picture_file("kai").unwrap()).unwrap(), png);
        allow(&mut desk, "nova", false, true);
        let back = desk.ask_change("nova", &chat, &ask("rivet: Kai\nface: drawing"), None).unwrap();
        assert!(rivet(&desk, "kai").face.picture.is_empty());
        desk.undo_change(&back).unwrap();
        assert_eq!(rivet(&desk, "kai").face.picture, picture_stamp(&png), "undo brings the picture back");
        assert_eq!(png_as_is(&data.join("rivets/nova/out/made.png")).unwrap(), b"\x89PNG\r\n\x1a\nmade");
        std::fs::write(data.join("rivets/nova/out/photo.jpg"), b"\xff\xd8\xff").unwrap();
        assert!(png_as_is(&data.join("rivets/nova/out/photo.jpg")).is_err());
        let _ = std::fs::remove_dir_all(&data);
    }
}
