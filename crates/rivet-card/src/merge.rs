//! Finding two contacts that are the same person, and folding one into the other. Nothing is
//! merged until someone asks: the same name alone, with different emails, is not a match.

use crate::contact::{Address, Contact, Labeled};
use crate::store::Store;
use crate::vcard::Prop;

/// Why two contacts were offered as the same person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// They share an email.
    Email,
    /// They share a phone number.
    Phone,
    /// The same name, and nothing that says they are different people.
    Name,
}

/// Two contacts, each `(address book index, item index)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Duplicate {
    pub a: (usize, usize),
    pub b: (usize, usize),
    pub reason: Reason,
}

impl Store {
    /// Pairs that look like the same person, strongest reason first.
    pub fn duplicates(&self) -> Vec<Duplicate> {
        let mut people = Vec::new();
        for (bi, b) in self.books.iter().enumerate() {
            for (ii, item) in b.items.iter().enumerate() {
                if !item.contact.is_group() {
                    people.push((bi, ii));
                }
            }
        }
        let mut out = Vec::new();
        for i in 0..people.len() {
            for j in (i + 1)..people.len() {
                let (a, b) = (people[i], people[j]);
                let left = &self.books[a.0].items[a.1].contact;
                let right = &self.books[b.0].items[b.1].contact;
                if let Some(reason) = same(left, right) {
                    out.push(Duplicate { a, b, reason });
                }
            }
        }
        out.sort_by_key(|d| match d.reason {
            Reason::Email => 0,
            Reason::Phone => 1,
            Reason::Name => 2,
        });
        out
    }
}

fn same(a: &Contact, b: &Contact) -> Option<Reason> {
    if shared_email(a, b) {
        return Some(Reason::Email);
    }
    if shared_phone(a, b) {
        return Some(Reason::Phone);
    }
    let an = fold(&a.display_name());
    let bn = fold(&b.display_name());
    if an.len() < 3 || an != bn {
        return None;
    }
    // Two people with the same name and different emails are not the same person.
    if !a.emails.is_empty() && !b.emails.is_empty() && !shared_email(a, b) {
        return None;
    }
    let ao = fold(&a.org);
    let bo = fold(&b.org);
    if !ao.is_empty() && !bo.is_empty() && ao != bo {
        return None;
    }
    Some(Reason::Name)
}

fn shared_email(a: &Contact, b: &Contact) -> bool {
    a.emails.iter().any(|e| {
        let e = fold(&e.value);
        !e.is_empty() && b.emails.iter().any(|f| fold(&f.value) == e)
    })
}

fn shared_phone(a: &Contact, b: &Contact) -> bool {
    let left = phones(a);
    let right = phones(b);
    left.iter().any(|p| right.iter().any(|q| p == q || (p.len() >= 10 && q.len() >= 10 && p[p.len() - 10..] == q[q.len() - 10..])))
}

fn phones(c: &Contact) -> Vec<String> {
    c.phones.iter().map(|p| p.value.chars().filter(|ch| ch.is_ascii_digit()).collect()).filter(|p: &String| p.len() >= 7).collect()
}

fn fold(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// `other` folded into `keep`. The result keeps `keep`'s UID and version. Emails, phones,
/// addresses and groups are the union; a blank field is filled from the other; notes that
/// differ are both kept. A property Rivet doesn't use is kept from either card.
pub fn merge(keep: &Contact, other: &Contact) -> Contact {
    let mut out = keep.clone();
    if out.formatted.trim().is_empty() {
        out.formatted = other.formatted.clone();
    }
    fill_name(&mut out.name.family, &other.name.family);
    fill_name(&mut out.name.given, &other.name.given);
    fill_name(&mut out.name.additional, &other.name.additional);
    fill_name(&mut out.name.prefix, &other.name.prefix);
    fill_name(&mut out.name.suffix, &other.name.suffix);
    fill_name(&mut out.nickname, &other.nickname);
    fill_name(&mut out.org, &other.org);
    fill_name(&mut out.unit, &other.unit);
    fill_name(&mut out.title, &other.title);
    out.emails = union_labeled(&out.emails, &other.emails);
    out.phones = union_labeled(&out.phones, &other.phones);
    out.addresses = union_addresses(&out.addresses, &other.addresses);
    if out.birthday.is_none() {
        out.birthday = other.birthday;
    }
    if out.photo.is_none() && !out.photo_clear {
        out.photo = other.photo.clone();
    }
    for c in &other.categories {
        if !out.categories.iter().any(|h| h.eq_ignore_ascii_case(c)) {
            out.categories.push(c.clone());
        }
    }
    let notes = other.notes.trim();
    if !notes.is_empty() && notes != out.notes.trim() {
        if out.notes.trim().is_empty() {
            out.notes = other.notes.clone();
        } else {
            out.notes = format!("{}\n\n{notes}", out.notes.trim());
        }
    }
    for p in &other.card.props {
        if managed_or_present(&out.card, p) {
            continue;
        }
        out.card.props.push(p.clone());
    }
    out
}

fn fill_name(slot: &mut String, from: &str) {
    if slot.trim().is_empty() {
        *slot = from.to_string();
    }
}

fn union_labeled(keep: &[Labeled], other: &[Labeled]) -> Vec<Labeled> {
    let mut out = keep.to_vec();
    for o in other {
        let key = fold(&o.value);
        if key.is_empty() {
            continue;
        }
        if let Some(have) = out.iter_mut().find(|h| fold(&h.value) == key) {
            if have.label.is_empty() {
                have.label = o.label.clone();
            }
            for k in &o.kinds {
                if !have.kinds.iter().any(|x| x.eq_ignore_ascii_case(k)) {
                    have.kinds.push(k.clone());
                }
            }
        } else {
            out.push(o.clone());
        }
    }
    out
}

fn union_addresses(keep: &[Address], other: &[Address]) -> Vec<Address> {
    let mut out = keep.to_vec();
    for o in other {
        let key = fold(&o.line());
        if key.is_empty() || out.iter().any(|h| fold(&h.line()) == key) {
            continue;
        }
        out.push(o.clone());
    }
    out
}

fn managed_or_present(card: &crate::vcard::Card, p: &Prop) -> bool {
    matches!(p.name.as_str(), "VERSION" | "UID" | "FN" | "N" | "NICKNAME" | "ORG" | "TITLE" | "EMAIL" | "TEL" | "ADR" | "BDAY" | "CATEGORIES" | "NOTE" | "PHOTO" | "REV" | "PRODID") || card.props.iter().any(|h| h.name == p.name && h.value == p.value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contact::Labeled;
    use crate::vcard::Prop;

    fn person(name: &str, email: &str) -> Contact {
        let mut c = Contact::new();
        c.formatted = name.into();
        if !email.is_empty() {
            c.emails.push(Labeled { value: email.into(), ..Labeled::default() });
        }
        c
    }

    #[test]
    fn same_email_is_a_duplicate_same_name_with_different_emails_is_not() {
        let a = person("Ada Okonkwo", "ada@example.com");
        let b = person("Ada O.", "Ada@Example.com");
        let c = person("Ada Okonkwo", "other@example.com");
        assert_eq!(same(&a, &b), Some(Reason::Email));
        assert_eq!(same(&a, &c), None);
        let d = person("Jonah Hale", "");
        let e = person("Jonah Hale", "");
        assert_eq!(same(&d, &e), Some(Reason::Name));
    }

    #[test]
    fn merge_keeps_both_emails_and_an_unknown_field() {
        let mut keep = person("Ada Okonkwo", "ada@example.com");
        keep.notes = "From the office.".into();
        let mut other = person("Ada", "ada@home.example");
        other.notes = "Met in 2019.".into();
        other.card.props.push(Prop::new("X-SERVER", "kept"));
        other.categories.push("Friends".into());
        let m = merge(&keep, &other);
        assert_eq!(m.uid, keep.uid);
        assert_eq!(m.emails.len(), 2);
        assert!(m.notes.contains("office") && m.notes.contains("2019"));
        assert_eq!(m.categories, vec!["Friends".to_string()]);
        assert_eq!(m.card.text("X-SERVER"), "kept");
    }

    #[test]
    fn phones_match_with_or_without_a_country_code() {
        let mut a = person("Ada", "");
        a.phones.push(Labeled { value: "+1 555 010 1234".into(), ..Labeled::default() });
        let mut b = person("Ada", "");
        b.phones.push(Labeled { value: "(555) 010-1234".into(), ..Labeled::default() });
        assert_eq!(same(&a, &b), Some(Reason::Phone));
    }
}
