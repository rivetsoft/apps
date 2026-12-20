//! To, Cc and Bcc: the people as chips, a box to type the next one in, and suggestions from
//! contacts and the people mail came from or went to, drawn by `rivet_look::people` (Calendar's
//! Invite is the same field). Tab, Enter or a comma makes what's typed a chip; Backspace in the
//! empty box takes the last chip off; the arrows move through suggestions.

use eframe::egui::{self, Vec2};
use rivet_mailbox::compose::take_addresses;
use rivet_mailbox::mime::{Addr, parse_addrs};

/// The people a field has, as the draft keeps them: "Name <address>" with commas between.
pub(super) fn join(list: &[Addr]) -> String {
    list.iter().map(Addr::display).collect::<Vec<_>>().join(", ")
}

/// How wide the labels in front of the composer's lines are, so what follows them lines up.
pub(super) const LABEL_W: f32 = 60.0;

/// The label in front of one of the composer's lines, in its column.
pub(super) fn row_label(ui: &mut egui::Ui, text: &str) {
    let weak = ui.visuals().weak_text_color();
    ui.allocate_ui_with_layout(Vec2::new(LABEL_W, 24.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.set_min_size(Vec2::new(LABEL_W, 24.0));
        ui.add(egui::Label::new(egui::RichText::new(text).color(weak)).selectable(false));
    });
}

/// People whose name or address matches what's typed, best first: contacts, then the people
/// mail came from or went to, each address once and none already in the field.
pub(super) fn suggest(typed: &str, contacts: &[Addr], known: &[Addr], taken: &[Addr], most: usize) -> Vec<Addr> {
    let q = typed.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let score = |a: &Addr| -> Option<u8> {
        let (name, email) = (a.name.to_lowercase(), a.email.to_lowercase());
        if email.starts_with(&q) || name.starts_with(&q) {
            Some(0)
        } else if name.split_whitespace().any(|w| w.starts_with(&q)) || email.split(['.', '@', '_', '-']).any(|w| w.starts_with(&q)) {
            Some(1)
        } else if name.contains(&q) || email.contains(&q) {
            Some(2)
        } else {
            None
        }
    };
    let mut rows: Vec<(u8, usize, Addr)> = Vec::new();
    for (k, a) in contacts.iter().chain(known).enumerate() {
        if a.email.is_empty() || taken.iter().any(|t| t.email.eq_ignore_ascii_case(&a.email)) || rows.iter().any(|r| r.2.email.eq_ignore_ascii_case(&a.email)) {
            continue;
        }
        if let Some(s) = score(a) {
            rows.push((s, k, a.clone()));
        }
    }
    rows.sort_by_key(|r| (r.0, r.1));
    rows.truncate(most);
    rows.into_iter().map(|r| r.2).collect()
}

/// What the field did this frame.
pub(super) use rivet_look::people::Field;

fn person(a: &Addr) -> rivet_look::people::Person {
    rivet_look::people::Person { name: a.name.clone(), email: a.email.clone() }
}

fn addr(p: rivet_look::people::Person) -> Addr {
    Addr { name: p.name, email: p.email }
}

/// One field's row: its label, its chips and the box (`rivet_look::people`). `list` is the
/// draft's text for it, `typing` what's typed and not yet a chip, `pick` the suggestion the
/// arrows are on.
#[allow(clippy::too_many_arguments)]
pub(super) fn field(ui: &mut egui::Ui, label: &str, id: egui::Id, list: &mut String, typing: &mut String, pick: &mut usize, find: &dyn Fn(&str, &[Addr]) -> Vec<Addr>, focus: bool, hint: &str, right: f32) -> Field {
    let mut people: Vec<rivet_look::people::Person> = parse_addrs(list).iter().map(person).collect();
    let mut t = rivet_look::people::Typing { text: std::mem::take(typing), pick: *pick };
    let find = |typed: &str, taken: &[rivet_look::people::Person]| -> Vec<rivet_look::people::Person> {
        let taken: Vec<Addr> = taken.iter().cloned().map(addr).collect();
        find(typed, &taken).iter().map(person).collect()
    };
    let parse = |typed: &str, all: bool| {
        let (done, rest) = take_addresses(typed, all);
        (done.iter().map(person).collect(), rest)
    };
    let out = rivet_look::people::field(ui, id, label, &mut people, &mut t, &find, &parse, focus, hint, right, |ui| row_label(ui, label));
    *typing = t.text;
    *pick = t.pick;
    if out.changed {
        *list = join(&people.into_iter().map(addr).collect::<Vec<_>>());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggestions_rank_and_skip_people_already_there() {
        let contacts = [Addr::new("Sam Lee", "sam@example.org"), Addr::new("Samira Khan", "samira@example.org")];
        let known = [Addr::new("Lee Chen", "lee@example.org"), Addr::new("Sam", "SAM@example.org"), Addr::new("", "osam@example.net")];
        let got: Vec<String> = suggest("sam", &contacts, &known, &[], 6).into_iter().map(|a| a.email).collect();
        assert_eq!(got, ["sam@example.org", "samira@example.org", "osam@example.net"]);
        let got: Vec<String> = suggest("lee", &contacts, &known, &[Addr::new("", "lee@example.org")], 6).into_iter().map(|a| a.email).collect();
        assert_eq!(got, ["sam@example.org"]);
        assert!(suggest("  ", &contacts, &known, &[], 6).is_empty());
    }
}
