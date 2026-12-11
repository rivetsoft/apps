//! Syncing the bookmarks with Burrow Bubble, with no network: what the file becomes as records the
//! server keeps, and the file again from them. Rivet Bookmarks sends what changed here and takes
//! what changed elsewhere; Burrow Bubble keeps the records and writes its copy of the file from them.
//!
//! Each group and link is a record with a stable id ("g:ID" or "l:ID"), and each of its fields
//! (name, address, group, order, tags…) is kept with the clock it was written at. Two devices
//! editing different fields of one bookmark both keep their change; the same field edited on both
//! keeps the later one. A deleted bookmark keeps a deleted=yes field, so a device that still has it
//! deletes it too instead of bringing it back.
//!
//! A clock is the device's time in milliseconds, a counter and the device's id, written so that
//! comparing them as text puts them in order. A device never writes a clock behind one it has seen,
//! and Burrow Bubble moves a clock from the future back to its own time, so a device whose time is
//! wrong can't keep winning.

use std::collections::BTreeMap;

use crate::{Book, Group, Link};

/// A record's fields: each one's value and the clock it was written at.
pub type Fields = BTreeMap<String, (String, String)>;
/// Every record, by id.
pub type Records = BTreeMap<String, Fields>;

/// The fields a device may send for a group. A group's `ai` field isn't one: only Burrow Bubble
/// writes it, when the person turns AI on or off for the group, and devices take it from there.
pub const GROUP_FIELDS: &[&str] = &["name", "icon", "order", "deleted"];
pub const LINK_FIELDS: &[&str] = &["group", "name", "url", "note", "tags", "icon", "favorite", "order", "deleted"];

/// A record id and field that can be synced.
pub fn allowed(record: &str, field: &str) -> bool {
    let fields = match record.split_once(':') {
        Some(("g", id)) if plain_id(id) => GROUP_FIELDS,
        Some(("l", id)) if plain_id(id) => LINK_FIELDS,
        _ => return false,
    };
    fields.contains(&field)
}

fn plain_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

/// One field's new value.
#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub record: String,
    pub field: String,
    pub value: String,
    pub clock: String,
}

/// A device's clock.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Clock {
    pub ms: u64,
    pub n: u32,
    pub device: String,
}

impl Clock {
    pub fn parse(s: &str) -> Option<Clock> {
        let mut p = s.splitn(3, '.');
        let (ms, n, device) = (p.next()?, p.next()?, p.next()?);
        if ms.len() != 13 || n.len() != 4 {
            return None;
        }
        Some(Clock { ms: ms.parse().ok()?, n: n.parse().ok()?, device: device.to_string() })
    }

    pub fn text(&self) -> String {
        format!("{:013}.{:04}.{}", self.ms, self.n, self.device)
    }

    /// The clock for a change made now (milliseconds): never behind one seen before.
    pub fn tick(&mut self, now: u64) -> String {
        if now > self.ms {
            self.ms = now;
            self.n = 0;
        } else if self.n >= 9999 {
            self.ms += 1;
            self.n = 0;
        } else {
            self.n += 1;
        }
        self.text()
    }

    /// Catch up with a clock seen from another device.
    pub fn saw(&mut self, other: &str) {
        if let Some(o) = Clock::parse(other)
            && (o.ms, o.n) > (self.ms, self.n)
        {
            (self.ms, self.n) = (o.ms, o.n);
        }
    }
}

/// A link's icon that is a picture on this computer, which stays here rather than syncing.
fn local_icon(icon: &str) -> bool {
    !icon.is_empty() && !icon.contains("://")
}

/// Gives every group and link without an id (or with one another already has) a new id. Says
/// whether it gave any.
pub fn ensure_ids(book: &mut Book, mut new_id: impl FnMut() -> String) -> bool {
    let mut seen = std::collections::HashSet::new();
    let mut gave = false;
    let mut fix = |id: &mut String, kind: char| {
        if id.is_empty() || !plain_id(id) || !seen.insert(format!("{kind}{id}")) {
            *id = new_id();
            seen.insert(format!("{kind}{id}"));
            gave = true;
        }
    };
    for g in &mut book.groups {
        fix(&mut g.id, 'g');
        for l in &mut g.links {
            fix(&mut l.id, 'l');
        }
    }
    gave
}

/// The book as each record's field values (a record that isn't deleted has no deleted field).
pub fn values(book: &Book) -> BTreeMap<String, BTreeMap<String, String>> {
    let mut out = BTreeMap::new();
    for (gi, g) in book.groups.iter().enumerate() {
        let f = |pairs: &[(&str, String)]| pairs.iter().map(|(k, v)| (k.to_string(), v.clone())).collect::<BTreeMap<_, _>>();
        out.insert(format!("g:{}", g.id), f(&[("name", g.name.clone()), ("icon", g.icon.clone()), ("order", format!("{gi:06}"))]));
        for (li, l) in g.links.iter().enumerate() {
            out.insert(format!("l:{}", l.id), f(&[("group", g.id.clone()), ("name", l.name.clone()), ("url", l.url.clone()), ("note", l.note.clone()), ("tags", l.tags.join(", ")), ("icon", l.icon.clone()), ("favorite", if l.favorite { "yes" } else { "no" }.into()), ("order", format!("{li:06}"))]));
        }
    }
    out
}

fn value<'a>(records: &'a Records, record: &str, field: &str) -> Option<&'a str> {
    records.get(record).and_then(|f| f.get(field)).map(|(v, _)| v.as_str())
}

fn deleted(fields: &Fields) -> bool {
    fields.get("deleted").is_some_and(|(v, _)| v == "yes")
}

/// What changed here since `base`, the records as they were after the last sync, each with a new
/// clock. A link's picture from this computer isn't sent.
pub fn diff(base: &Records, book: &Book, clock: &mut Clock, now: u64) -> Vec<Change> {
    let mut out = Vec::new();
    let mut change = |record: &str, field: &str, value: &str, clock: &mut Clock| out.push(Change { record: record.into(), field: field.into(), value: value.into(), clock: clock.tick(now) });
    let here = values(book);
    for (record, fields) in &here {
        let was = base.get(record);
        if was.is_some_and(deleted) {
            change(record, "deleted", "", clock);
        }
        for (field, v) in fields {
            if field == "icon" && record.starts_with("l:") && local_icon(v) {
                continue;
            }
            if value(base, record, field) != Some(v.as_str()) {
                change(record, field, v, clock);
            }
        }
    }
    for (record, fields) in base {
        if !deleted(fields) && !here.contains_key(record) {
            change(record, "deleted", "yes", clock);
        }
    }
    out
}

/// Takes changes into the records: a field keeps whichever value has the later clock. Gives the
/// changes taken.
pub fn apply(records: &mut Records, changes: &[Change]) -> usize {
    let mut taken = 0;
    for c in changes {
        let fields = records.entry(c.record.clone()).or_default();
        if fields.get(&c.field).is_none_or(|(_, clock)| c.clock > *clock) {
            fields.insert(c.field.clone(), (c.value.clone(), c.clock.clone()));
            taken += 1;
        }
    }
    taken
}

/// The book the records make, in their order. `here` is the book on this computer, whose links
/// keep their pictures from this computer. A link whose group is gone goes in a Bookmarks group.
pub fn build(records: &Records, here: &Book) -> Book {
    let get = |f: &Fields, k: &str| f.get(k).map(|(v, _)| v.clone()).unwrap_or_default();
    let mut groups: Vec<(String, Group)> = records.iter().filter(|(r, f)| r.starts_with("g:") && !deleted(f)).map(|(r, f)| (get(f, "order"), Group { id: r[2..].to_string(), name: get(f, "name"), icon: get(f, "icon"), ai: get(f, "ai"), links: Vec::new() })).collect();
    groups.sort_by(|a, b| (&a.0, &a.1.id).cmp(&(&b.0, &b.1.id)));
    let mut groups: Vec<Group> = groups.into_iter().map(|(_, g)| g).collect();
    let local_icons: BTreeMap<&str, &str> = here.links().filter(|(_, _, l)| local_icon(&l.icon)).map(|(_, _, l)| (l.id.as_str(), l.icon.as_str())).collect();
    let mut links: Vec<(String, String, Link)> = records
        .iter()
        .filter(|(r, f)| r.starts_with("l:") && !deleted(f))
        .map(|(r, f)| {
            let id = r[2..].to_string();
            let icon = match local_icons.get(id.as_str()) {
                Some(icon) if get(f, "icon").is_empty() => icon.to_string(),
                _ => get(f, "icon"),
            };
            let link = Link { id, name: get(f, "name"), url: get(f, "url"), note: get(f, "note"), tags: get(f, "tags").split(',').map(str::trim).filter(|t| !t.is_empty()).map(String::from).collect(), icon, favorite: get(f, "favorite") != "no" };
            (get(f, "group"), get(f, "order"), link)
        })
        .collect();
    links.sort_by(|a, b| (&a.1, &a.2.id).cmp(&(&b.1, &b.2.id)));
    for (group, _, link) in links {
        match groups.iter_mut().find(|g| g.id == group) {
            Some(g) => g.links.push(link),
            None => {
                if !groups.last().is_some_and(|g| g.id.is_empty()) {
                    groups.push(Group { name: "Bookmarks".into(), ..Default::default() });
                }
                groups.last_mut().expect("a group").links.push(link);
            }
        }
    }
    Book { groups }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn book() -> Book {
        Book::parse("[Daily]\nlink=Mail\nurl=https://mail.example.org\nlink=News\nurl=https://news.example.org\n\n[Work]\nlink=Docs\nurl=https://docs.example.com\nicon=icons/docs.png\n")
    }

    struct Device {
        book: Book,
        base: Records,
        clock: Clock,
    }

    impl Device {
        fn new(name: &str, book: Book) -> Device {
            Device { book, base: Records::new(), clock: Clock { device: name.into(), ..Default::default() } }
        }
        /// One sync against `server`: send, then take everything back.
        fn sync(&mut self, server: &mut Records, now: u64) {
            let n = std::cell::Cell::new(0);
            let name = self.clock.device.clone();
            ensure_ids(&mut self.book, || {
                n.set(n.get() + 1);
                format!("{name}-{}", n.get())
            });
            let sent = diff(&self.base, &self.book, &mut self.clock, now);
            apply(server, &sent);
            self.base = server.clone();
            for f in server.values().flat_map(|f| f.values()) {
                self.clock.saw(&f.1);
            }
            self.book = build(&self.base, &self.book);
        }
    }

    #[test]
    fn a_file_never_synced_has_no_ids_and_keeps_its_text() {
        let b = book();
        assert!(!b.text().contains("id="));
        assert_eq!(Book::parse(&b.text()), b);
        let mut b = b;
        let mut n = 0;
        assert!(ensure_ids(&mut b, || {
            n += 1;
            format!("x{n}")
        }));
        assert!(b.text().contains("\nid=x1\n"));
        assert_eq!(Book::parse(&b.text()), b, "ids round-trip");
        // A copied link gets an id of its own.
        let copy = b.groups[0].links[0].clone();
        b.groups[1].links.push(copy);
        assert!(ensure_ids(&mut b, || "fresh".into()));
        assert_eq!(b.groups[1].links.last().unwrap().id, "fresh");
    }

    #[test]
    fn different_fields_both_win_and_the_same_field_keeps_the_later() {
        let mut server = Records::new();
        let mut a = Device::new("a", book());
        a.sync(&mut server, 1000);
        let mut b = Device::new("b", Book::default());
        b.sync(&mut server, 1001);
        assert_eq!(b.book.groups.len(), 2);
        assert_eq!(b.book.groups[0].links[0].name, "Mail");

        // A renames Mail; B changes its address. Both stay.
        a.book.groups[0].links[0].name = "Webmail".into();
        b.book.groups[0].links[0].url = "https://mail.example.net".into();
        a.sync(&mut server, 2000);
        b.sync(&mut server, 2001);
        a.sync(&mut server, 2002);
        for d in [&a, &b] {
            let l = &d.book.groups[0].links[0];
            assert_eq!((l.name.as_str(), l.url.as_str()), ("Webmail", "https://mail.example.net"));
        }

        // Both rename News: the later one wins everywhere.
        a.book.groups[0].links[1].name = "Headlines".into();
        b.book.groups[0].links[1].name = "Morning news".into();
        a.sync(&mut server, 3000);
        b.sync(&mut server, 3500);
        a.sync(&mut server, 3600);
        assert_eq!(a.book.groups[0].links[1].name, "Morning news");
        assert_eq!(b.book.groups[0].links[1].name, "Morning news");
    }

    #[test]
    fn a_deleted_bookmark_stays_deleted_and_moves_travel() {
        let mut server = Records::new();
        let mut a = Device::new("a", book());
        a.sync(&mut server, 1000);
        let mut b = Device::new("b", Book::default());
        b.sync(&mut server, 1001);
        // A deletes News; B, not synced since, still has it and changes nothing about it.
        a.book.groups[0].links.remove(1);
        a.sync(&mut server, 2000);
        b.sync(&mut server, 2001);
        assert_eq!(b.book.link_count(), 2, "B deletes it too");
        a.sync(&mut server, 2002);
        assert_eq!(a.book.link_count(), 2, "and it doesn't come back");
        // B moves Docs into Daily, first.
        b.book.move_link((1, 0), (0, 0));
        b.sync(&mut server, 3000);
        a.sync(&mut server, 3001);
        assert_eq!(a.book.groups[0].links[0].name, "Docs");
        assert!(a.book.groups[1].links.is_empty());
    }

    #[test]
    fn a_picture_from_this_computer_stays_here() {
        let mut server = Records::new();
        let mut a = Device::new("a", book());
        a.sync(&mut server, 1000);
        assert_eq!(value(&server, &format!("l:{}", a.book.groups[1].links[0].id), "icon"), None, "not sent");
        assert_eq!(a.book.groups[1].links[0].icon, "icons/docs.png", "kept here");
        let mut b = Device::new("b", Book::default());
        b.sync(&mut server, 1001);
        assert_eq!(b.book.groups[1].links[0].icon, "", "the other computer fetches the site's own");
    }

    #[test]
    fn clocks_order_as_text_and_never_go_back() {
        let mut c = Clock { device: "d".into(), ..Default::default() };
        let one = c.tick(5000);
        let two = c.tick(4000);
        assert!(two > one, "a clock set back still moves forward");
        c.saw("0000000009000.0003.other");
        assert!(c.tick(5000).as_str() > "0000000009000.0003.other");
        assert_eq!(Clock::parse(&one).unwrap().ms, 5000);
        assert!(Clock::parse("12.3.x").is_none());
        assert!(allowed("l:abc-1", "url") && !allowed("l:abc", "colour") && !allowed("x:abc", "name") && !allowed("g:../x", "name"));
    }

    #[test]
    fn a_groups_ai_switch_comes_only_from_the_server_and_stays_in_the_file() {
        assert!(!allowed("g:abc", "ai"), "a device can't send it");
        let mut server = Records::new();
        let field = |v: &str| (v.to_string(), "0000000001000.0000.server".to_string());
        server.insert("g:work".into(), [("name".to_string(), field("Work")), ("order".to_string(), field("000000")), ("ai".to_string(), field("yes"))].into_iter().collect());
        let built = build(&server, &Book::default());
        assert_eq!(built.groups[0].ai, "yes");
        assert_eq!(Book::parse(&built.text()).groups[0].ai, "yes", "kept in the file");
        assert!(!values(&built)["g:work"].contains_key("ai"), "never sent back");
    }
}
