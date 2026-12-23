//! Address books on disk, in the layout khard and vdirsyncer use: a folder of address books, each
//! a folder of `.vcf` files with one contact in each. An address book's name and color are the
//! files `displayname` and `color` beside its contacts. Any program that speaks the layout sees
//! the same books.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::contact::Contact;
use crate::vcard;

/// One `.vcf` file.
#[derive(Clone, Debug)]
pub struct Item {
    pub path: PathBuf,
    pub mtime: Option<SystemTime>,
    pub contact: Contact,
}

/// One address book: a folder of contacts.
#[derive(Clone, Debug)]
pub struct Book {
    /// Its folder's name.
    pub id: String,
    pub dir: PathBuf,
    pub name: String,
    pub color: Option<[u8; 3]>,
    /// Can't be changed here (a folder that can't be written).
    pub read_only: bool,
    pub items: Vec<Item>,
}

/// A name and an email, for a To field or an invitation. One row per email.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Suggestion {
    pub name: String,
    pub email: String,
}

#[derive(Clone, Debug, Default)]
pub struct Store {
    pub root: PathBuf,
    pub books: Vec<Book>,
}

/// Where Rivet keeps address books unless told otherwise.
pub fn default_root() -> PathBuf {
    rivet_xdg::places::data_home().join("rivet-contacts")
}

fn mtime(p: &Path) -> Option<SystemTime> {
    std::fs::metadata(p).and_then(|m| m.modified()).ok()
}

/// `#rrggbb` (or `#rrggbbaa`).
pub fn parse_color(s: &str) -> Option<[u8; 3]> {
    let h = s.trim().trim_start_matches('#');
    if h.len() < 6 {
        return None;
    }
    let n = |i: usize| u8::from_str_radix(h.get(i..i + 2)?, 16).ok();
    Some([n(0)?, n(2)?, n(4)?])
}

fn color_text(c: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

fn read_item(path: &Path) -> Option<Item> {
    let text = std::fs::read_to_string(path).ok()?;
    let card = vcard::parse(&text).into_iter().find(|c| c.name == "VCARD")?;
    Some(Item { path: path.to_path_buf(), mtime: mtime(path), contact: Contact::from_card(card) })
}

fn read_book(dir: &Path) -> Book {
    let id = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let name = std::fs::read_to_string(dir.join("displayname")).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).unwrap_or_else(|| id.clone());
    let color = std::fs::read_to_string(dir.join("color")).ok().as_deref().and_then(parse_color);
    let read_only = dir.join(".read-only").exists() || std::fs::metadata(dir).is_ok_and(|m| m.permissions().readonly());
    let mut items: Vec<Item> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("vcf"))).filter_map(|p| read_item(&p)).collect();
    items.sort_by(|a, b| a.contact.sort_key().cmp(&b.contact.sort_key()).then(a.path.cmp(&b.path)));
    Book { id, dir: dir.to_path_buf(), name, color, read_only, items }
}

/// A file name for a contact: its UID, with what can't go in a name replaced.
pub fn file_name(uid: &str) -> String {
    let safe: String = uid.chars().map(|c| if c.is_ascii_alphanumeric() || "-_.@".contains(c) { c } else { '_' }).collect();
    format!("{}.vcf", safe.chars().take(120).collect::<String>())
}

fn write_atomic(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = path.with_extension("vcf.tmp");
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, path)
}

impl Store {
    /// The address books under `root` (each folder in it is one). A missing root has none.
    pub fn open(root: &Path) -> Store {
        let mut s = Store { root: root.to_path_buf(), books: Vec::new() };
        s.reload();
        s
    }

    /// Read the address books again.
    pub fn reload(&mut self) {
        let mut dirs: Vec<PathBuf> = std::fs::read_dir(&self.root).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir() && !p.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.'))).collect();
        dirs.sort();
        self.books = dirs.iter().map(|d| read_book(d)).collect();
        self.books.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then(a.id.cmp(&b.id)));
    }

    pub fn book(&self, id: &str) -> Option<&Book> {
        self.books.iter().find(|b| b.id == id)
    }

    pub fn book_mut(&mut self, id: &str) -> Option<&mut Book> {
        self.books.iter_mut().find(|b| b.id == id)
    }

    /// Make an address book. The folder name comes from the display name, and is made unique.
    pub fn create_book(&mut self, name: &str, color: Option<[u8; 3]>) -> Result<String, String> {
        let name = name.trim();
        if name.is_empty() {
            return Err(rivet_i18n::t!("empty-name").into());
        }
        std::fs::create_dir_all(&self.root).map_err(|e| e.to_string())?;
        let mut id = slug(name);
        if id.is_empty() {
            id = "book".into();
        }
        let base = id.clone();
        let mut n = 2;
        while self.root.join(&id).exists() {
            id = format!("{base}-{n}");
            n += 1;
        }
        let dir = self.root.join(&id);
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        std::fs::write(dir.join("displayname"), name).map_err(|e| e.to_string())?;
        if let Some(c) = color {
            std::fs::write(dir.join("color"), color_text(c)).map_err(|e| e.to_string())?;
        }
        self.reload();
        Ok(id)
    }

    pub fn rename_book(&mut self, id: &str, name: &str) -> Result<(), String> {
        let name = name.trim();
        if name.is_empty() {
            return Err(rivet_i18n::t!("empty-name").into());
        }
        let dir = self.book(id).ok_or_else(|| rivet_i18n::t!("no-book", id = id))?.dir.clone();
        std::fs::write(dir.join("displayname"), name).map_err(|e| e.to_string())?;
        self.reload();
        Ok(())
    }

    pub fn set_color(&mut self, id: &str, color: [u8; 3]) -> Result<(), String> {
        let dir = self.book(id).ok_or_else(|| rivet_i18n::t!("no-book", id = id))?.dir.clone();
        std::fs::write(dir.join("color"), color_text(color)).map_err(|e| e.to_string())?;
        self.reload();
        Ok(())
    }

    /// Remove an address book and the contacts in it.
    pub fn delete_book(&mut self, id: &str) -> Result<(), String> {
        let dir = self.book(id).ok_or_else(|| rivet_i18n::t!("no-book", id = id))?.dir.clone();
        std::fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
        self.reload();
        Ok(())
    }

    /// Write a contact into an address book. A contact with no UID is given one. A contact
    /// already in the book (the same UID) is replaced.
    pub fn save(&mut self, book: &str, contact: &Contact) -> Result<(), String> {
        let dir = self.book(book).ok_or_else(|| rivet_i18n::t!("no-book", id = book))?.dir.clone();
        if self.book(book).is_some_and(|b| b.read_only) {
            return Err(rivet_i18n::t!("read-only").into());
        }
        let mut contact = contact.clone();
        if contact.uid.is_empty() {
            contact.uid = crate::contact::Contact::new().uid;
        }
        // A contact already in the book stays in its file, whatever that's called (one that came
        // from a server is named as the server named it).
        let path = self.book(book).and_then(|b| b.items.iter().find(|i| i.contact.uid == contact.uid)).map(|i| i.path.clone()).unwrap_or_else(|| dir.join(file_name(&contact.uid)));
        write_atomic(&path, &contact.write()).map_err(|e| e.to_string())?;
        self.reload();
        Ok(())
    }

    pub fn remove(&mut self, book: &str, uid: &str) -> Result<(), String> {
        let item = self.book(book).ok_or_else(|| rivet_i18n::t!("no-book", id = book))?.items.iter().find(|i| i.contact.uid == uid).ok_or_else(|| rivet_i18n::t!("no-contact", uid = uid))?;
        let path = item.path.clone();
        std::fs::remove_file(&path).map_err(|e| e.to_string())?;
        self.reload();
        Ok(())
    }

    /// Read every card in a vCard file into an address book. Returns how many were written.
    pub fn import_text(&mut self, book: &str, text: &str) -> Result<usize, String> {
        let cards: Vec<Contact> = vcard::parse(text).into_iter().filter(|c| c.name == "VCARD").map(Contact::from_card).filter(|c| !c.display_name().is_empty() || !c.emails.is_empty() || !c.phones.is_empty()).collect();
        let n = cards.len();
        for c in &cards {
            self.save(book, c)?;
        }
        Ok(n)
    }

    /// One file of every contact in an address book, people and group cards alike.
    pub fn export_book(&self, book: &str) -> Option<String> {
        let b = self.book(book)?;
        Some(b.items.iter().map(|i| i.contact.write()).collect())
    }

    pub fn export_one(&self, book: &str, uid: &str) -> Option<String> {
        self.book(book)?.items.iter().find(|i| i.contact.uid == uid).map(|i| i.contact.write())
    }

    /// Every group name: categories on contacts, then the name of a group card.
    pub fn groups(&self) -> Vec<String> {
        let mut names = Vec::new();
        for b in &self.books {
            for item in &b.items {
                if item.contact.is_group() {
                    let name = item.contact.display_name();
                    if !name.is_empty() && !names.iter().any(|n: &String| n.eq_ignore_ascii_case(&name)) {
                        names.push(name);
                    }
                } else {
                    for c in &item.contact.categories {
                        let c = c.trim();
                        if !c.is_empty() && !names.iter().any(|n: &String| n.eq_ignore_ascii_case(c)) {
                            names.push(c.to_string());
                        }
                    }
                }
            }
        }
        names.sort_by_key(|n| n.to_lowercase());
        names
    }

    /// People (not group cards) in one address book, or in every book when `book` is None,
    /// optionally only those in `group`. Sorted by name.
    pub fn people(&self, book: Option<&str>, group: Option<&str>) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        for (bi, b) in self.books.iter().enumerate() {
            if book.is_some_and(|id| b.id != id) {
                continue;
            }
            for (ii, item) in b.items.iter().enumerate() {
                if item.contact.is_group() {
                    continue;
                }
                if group.is_some_and(|g| !item.contact.categories.iter().any(|c| c.eq_ignore_ascii_case(g))) {
                    continue;
                }
                out.push((bi, ii));
            }
        }
        out.sort_by(|&(a, i), &(b, j)| self.books[a].items[i].contact.sort_key().cmp(&self.books[b].items[j].contact.sort_key()));
        out
    }

    /// Contacts whose name or email matches `query`, best first, one row per email. An empty
    /// query matches nothing: a To field asks only once someone has typed.
    pub fn suggest(&self, query: &str, limit: usize) -> Vec<Suggestion> {
        let q = query.trim();
        if q.is_empty() || limit == 0 {
            return Vec::new();
        }
        let mut rows: Vec<(i32, Suggestion)> = Vec::new();
        for b in &self.books {
            for item in &b.items {
                let c = &item.contact;
                if c.is_group() {
                    continue;
                }
                let Some(score) = c.rank(q) else { continue };
                if c.emails.is_empty() {
                    continue;
                }
                for e in &c.emails {
                    let email = e.value.trim();
                    if email.is_empty() {
                        continue;
                    }
                    let boost = if email.to_lowercase().contains(&q.to_lowercase()) { 5 } else { 0 };
                    rows.push((score + boost, Suggestion { name: c.display_name(), email: email.to_string() }));
                }
            }
        }
        rows.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.name.to_lowercase().cmp(&b.1.name.to_lowercase())).then(a.1.email.cmp(&b.1.email)));
        rows.dedup_by(|a, b| a.1.email.eq_ignore_ascii_case(&b.1.email) && a.1.name.eq_ignore_ascii_case(&b.1.name));
        rows.truncate(limit);
        rows.into_iter().map(|(_, s)| s).collect()
    }
}

/// The address being typed: the text after the last comma.
pub fn token(typed: &str) -> &str {
    typed.rsplit_once(',').map(|(_, rest)| rest.trim()).unwrap_or(typed.trim())
}

/// Put a contact into a To or Invite field, replacing the address being typed, and leave a
/// comma so the next one can be typed.
pub fn insert(typed: &str, name: &str, email: &str) -> String {
    let addr = if name.is_empty() || name.eq_ignore_ascii_case(email) { email.to_string() } else { format!("{name} <{email}>") };
    let head = typed.rsplit_once(',').map(|(h, _)| h.trim()).filter(|h| !h.is_empty());
    match head {
        Some(h) => format!("{h}, {addr}, "),
        None => format!("{addr}, "),
    }
}

/// Addresses typed with commas between them: `Ada <ada@example.com>, sam@example.com`.
pub fn parse_list(typed: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for part in split_addrs(typed) {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let (name, email) = if let Some((n, rest)) = part.rsplit_once('<') {
            (n.trim().trim_matches('"').to_string(), rest.trim().trim_end_matches('>').trim().to_string())
        } else {
            (String::new(), part.to_string())
        };
        if email.contains('@') && !out.iter().any(|(_, e): &(String, String)| e.eq_ignore_ascii_case(&email)) {
            out.push((name, email));
        }
    }
    out
}

/// The field text for a list of people.
pub fn format_list(people: &[(String, String)]) -> String {
    let mut out = String::new();
    for (name, email) in people {
        if !out.is_empty() {
            out.push_str(", ");
        }
        if name.is_empty() || name.eq_ignore_ascii_case(email) {
            out.push_str(email);
        } else {
            out.push_str(name);
            out.push_str(" <");
            out.push_str(email);
            out.push('>');
        }
    }
    out
}

fn split_addrs(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut start, mut angle) = (0, false);
    for (i, ch) in s.char_indices() {
        match ch {
            '<' => angle = true,
            '>' => angle = false,
            ',' if !angle => {
                out.push(&s[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(&s[start..]);
    out
}

fn slug(name: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            dash = false;
        } else if !dash && !out.is_empty() {
            out.push('-');
            dash = true;
        }
    }
    out.trim_matches('-').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contact::{Labeled, Name};
    use crate::vcard;

    fn tmp() -> PathBuf {
        use std::sync::atomic::{AtomicU64, Ordering};
        static N: AtomicU64 = AtomicU64::new(1);
        let p = std::env::temp_dir().join(format!("rivet-card-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn saves_and_reads_without_losing_an_unknown_field() {
        let root = tmp();
        let mut store = Store::open(&root);
        let id = store.create_book("Personal", Some([0x72, 0x87, 0xfd])).unwrap();
        let mut c = Contact::new();
        c.formatted = "Ada Okonkwo".into();
        c.name = Name { family: "Okonkwo".into(), given: "Ada".into(), ..Name::default() };
        c.emails.push(Labeled { value: "ada@example.com".into(), kinds: vec!["work".into()], ..Labeled::default() });
        c.card.props.push(vcard::Prop::new("X-SERVER", "kept"));
        store.save(&id, &c).unwrap();
        let store = Store::open(&root);
        let item = &store.book(&id).unwrap().items[0];
        assert_eq!(item.contact.display_name(), "Ada Okonkwo");
        assert_eq!(item.contact.card.text("X-SERVER"), "kept");
        assert_eq!(store.book(&id).unwrap().name, "Personal");
        assert_eq!(store.book(&id).unwrap().color, Some([0x72, 0x87, 0xfd]));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn import_reads_every_card() {
        let root = tmp();
        let mut store = Store::open(&root);
        let id = store.create_book("Personal", None).unwrap();
        let text = "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:One\r\nUID:one\r\nEND:VCARD\r\nBEGIN:VCARD\r\nVERSION:3.0\r\nFN:Two\r\nUID:two\r\nEND:VCARD\r\n";
        assert_eq!(store.import_text(&id, text).unwrap(), 2);
        assert_eq!(store.book(&id).unwrap().items.len(), 2);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn suggest_matches_a_name_or_an_email() {
        let root = tmp();
        let mut store = Store::open(&root);
        let id = store.create_book("Work", None).unwrap();
        let mut c = Contact::new();
        c.formatted = "Maya Chen".into();
        c.emails.push(Labeled { value: "maya@acme.example".into(), ..Labeled::default() });
        store.save(&id, &c).unwrap();
        assert_eq!(store.suggest("maya", 5)[0].email, "maya@acme.example");
        assert_eq!(store.suggest("acme", 5)[0].name, "Maya Chen");
        assert!(store.suggest("", 5).is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_typed_address_is_replaced_by_the_contact() {
        assert_eq!(token("Ada, maya"), "maya");
        assert_eq!(insert("Ada <ada@example.com>, may", "Maya Chen", "maya@acme.example"), "Ada <ada@example.com>, Maya Chen <maya@acme.example>, ");
        assert_eq!(insert("", "Maya Chen", "maya@acme.example"), "Maya Chen <maya@acme.example>, ");
        let people = parse_list("Ada Okonkwo <ada@example.com>, sam@example.com, ");
        assert_eq!(people, vec![("Ada Okonkwo".into(), "ada@example.com".into()), (String::new(), "sam@example.com".into())]);
        assert_eq!(format_list(&people), "Ada Okonkwo <ada@example.com>, sam@example.com");
    }
}
