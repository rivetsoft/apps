//! A contact, projected from a vCard and written back onto it. Fields this doesn't use stay on
//! the card: a note edited here doesn't drop a server's own property, a custom parameter, or a
//! label grouped with a phone.

use base64::Engine;

use crate::vcard::{self, Card, Prop};

/// Which vCard a card is written as. A card is kept in the version it was read in; a new one is
/// 3.0, which khard and the CardDAV servers people already use both accept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Version {
    V3,
    V4,
}

impl Version {
    fn parse(s: &str) -> Version {
        if s.trim().starts_with('4') { Version::V4 } else { Version::V3 }
    }

    fn text(self) -> &'static str {
        match self {
            Version::V3 => "3.0",
            Version::V4 => "4.0",
        }
    }
}

/// The structured name (`N`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Name {
    pub family: String,
    pub given: String,
    pub additional: String,
    pub prefix: String,
    pub suffix: String,
}

impl Name {
    fn from_value(value: &str) -> Name {
        let p = vcard::structured(value);
        let at = |i: usize| p.get(i).cloned().unwrap_or_default();
        Name { family: at(0), given: at(1), additional: at(2), prefix: at(3), suffix: at(4) }
    }

    fn parts(&self) -> Vec<String> {
        vec![self.family.clone(), self.given.clone(), self.additional.clone(), self.prefix.clone(), self.suffix.clone()]
    }

    pub fn is_empty(&self) -> bool {
        self.parts().iter().all(|s| s.is_empty())
    }
}

/// An email or a phone: the value, the kinds (`home`, `work`, `mobile`), a custom label, and
/// the parameters this doesn't use, so a write puts them back.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Labeled {
    pub value: String,
    pub kinds: Vec<String>,
    pub pref: bool,
    pub label: String,
    pub extra: Vec<(String, String)>,
    pub group: String,
}

/// A postal address (`ADR`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Address {
    pub po_box: String,
    pub extended: String,
    pub street: String,
    pub locality: String,
    pub region: String,
    pub code: String,
    pub country: String,
    pub kinds: Vec<String>,
    pub label: String,
    pub extra: Vec<(String, String)>,
    pub group: String,
}

impl Address {
    pub fn is_empty(&self) -> bool {
        [self.po_box.as_str(), self.extended.as_str(), self.street.as_str(), self.locality.as_str(), self.region.as_str(), self.code.as_str(), self.country.as_str()].iter().all(|s| s.is_empty())
    }

    /// One line, for a list and for the handler that opens a map.
    pub fn line(&self) -> String {
        [self.street.as_str(), self.locality.as_str(), self.region.as_str(), self.code.as_str(), self.country.as_str()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ")
    }

    fn parts(&self) -> Vec<String> {
        vec![self.po_box.clone(), self.extended.clone(), self.street.clone(), self.locality.clone(), self.region.clone(), self.code.clone(), self.country.clone()]
    }

    fn from_parts(parts: &[String], kinds: Vec<String>, label: String, extra: Vec<(String, String)>, group: String) -> Address {
        let at = |i: usize| parts.get(i).cloned().unwrap_or_default();
        Address { po_box: at(0), extended: at(1), street: at(2), locality: at(3), region: at(4), code: at(5), country: at(6), kinds, label, extra, group }
    }
}

/// A birthday, with the year left out when the card has none (`--1207`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Day {
    pub year: Option<i32>,
    pub month: u32,
    pub day: u32,
}

impl Day {
    pub fn parse(s: &str) -> Option<Day> {
        let s = s.trim();
        let date = s.split('T').next().unwrap_or(s);
        if let Some(rest) = date.strip_prefix("--") {
            let (month, day) = if let Some((m, d)) = rest.split_once('-') {
                (m.parse().ok()?, d.parse().ok()?)
            } else if rest.len() == 4 {
                (rest[..2].parse().ok()?, rest[2..].parse().ok()?)
            } else {
                return None;
            };
            return valid(None, month, day);
        }
        if let Some((y, rest)) = date.split_once('-') {
            let (m, d) = rest.split_once('-')?;
            return valid(y.parse().ok(), m.parse().ok()?, d.parse().ok()?);
        }
        if date.len() == 8 && date.chars().all(|c| c.is_ascii_digit()) {
            return valid(date[..4].parse().ok(), date[4..6].parse().ok()?, date[6..].parse().ok()?);
        }
        None
    }

    fn write(self, version: Version) -> String {
        match (self.year, version) {
            (Some(y), Version::V4) => format!("{y:04}{:02}{:02}", self.month, self.day),
            (Some(y), Version::V3) => format!("{y:04}-{:02}-{:02}", self.month, self.day),
            (None, _) => format!("--{:02}{:02}", self.month, self.day),
        }
    }
}

fn valid(year: Option<i32>, month: u32, day: u32) -> Option<Day> {
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    Some(Day { year, month, day })
}

/// A photo kept in the card, decoded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Photo {
    /// `image/jpeg`, `image/png` or `image/gif`.
    pub media: String,
    pub bytes: Vec<u8>,
}

impl Photo {
    pub fn from_bytes(bytes: Vec<u8>) -> Option<Photo> {
        let media = sniff(&bytes)?.to_string();
        Some(Photo { media, bytes })
    }
}

fn sniff(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        Some("image/jpeg")
    } else if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        Some("image/png")
    } else if bytes.starts_with(b"GIF8") {
        Some("image/gif")
    } else {
        None
    }
}

/// A contact. `card` is what was read; a write starts from it and replaces only the fields here.
#[derive(Clone, Debug, PartialEq)]
pub struct Contact {
    pub uid: String,
    pub version: Version,
    pub name: Name,
    pub formatted: String,
    pub nickname: String,
    pub emails: Vec<Labeled>,
    pub phones: Vec<Labeled>,
    pub addresses: Vec<Address>,
    pub birthday: Option<Day>,
    pub org: String,
    pub unit: String,
    pub title: String,
    pub notes: String,
    pub categories: Vec<String>,
    pub photo: Option<Photo>,
    /// The person cleared the photo, so a write removes it. Otherwise a photo this couldn't
    /// decode (a link, usually) stays on the card.
    pub photo_clear: bool,
    pub card: Card,
}

impl Default for Contact {
    fn default() -> Self {
        Self::new()
    }
}

impl Contact {
    pub fn new() -> Contact {
        Contact {
            uid: new_uid(),
            version: Version::V3,
            name: Name::default(),
            formatted: String::new(),
            nickname: String::new(),
            emails: Vec::new(),
            phones: Vec::new(),
            addresses: Vec::new(),
            birthday: None,
            org: String::new(),
            unit: String::new(),
            title: String::new(),
            notes: String::new(),
            categories: Vec::new(),
            photo: None,
            photo_clear: false,
            card: Card::new("VCARD"),
        }
    }

    pub fn from_card(card: Card) -> Contact {
        let version = Version::parse(&card.text("VERSION"));
        let name = card.prop("N").map(|p| Name::from_value(&p.value)).unwrap_or_default();
        let mut formatted = card.text("FN");
        if formatted.is_empty() {
            formatted = derive_formatted(&name);
        }
        let labels = group_labels(&card);
        let emails = card.all("EMAIL").map(|p| labeled(p, &labels)).filter(|l| !l.value.is_empty()).collect();
        let phones = card.all("TEL").map(|p| labeled_phone(p, &labels)).filter(|l| !l.value.is_empty()).collect();
        let addresses = card.all("ADR").map(|p| address_of(p, &labels)).filter(|a| !a.is_empty()).collect();
        let org_parts = card.prop("ORG").map(|p| vcard::structured(&p.value)).unwrap_or_default();
        let photo = card.all("PHOTO").find_map(photo_of);
        Contact {
            uid: card.text("UID"),
            version,
            name,
            formatted,
            nickname: card.text("NICKNAME"),
            emails,
            phones,
            addresses,
            birthday: card.prop("BDAY").and_then(|p| Day::parse(&p.value)),
            org: org_parts.first().cloned().unwrap_or_default(),
            unit: org_parts.get(1).cloned().unwrap_or_default(),
            title: card.text("TITLE"),
            notes: card.text("NOTE"),
            categories: card.all("CATEGORIES").flat_map(|p| vcard::comma_list(&p.value)).collect(),
            photo,
            photo_clear: false,
            card,
        }
    }

    /// A group card (`KIND:group`) is not a person. It stays in the file and is listed with the
    /// groups rather than the people.
    pub fn is_group(&self) -> bool {
        self.card.prop("KIND").is_some_and(|p| p.value.eq_ignore_ascii_case("group"))
    }

    /// The name shown in a list: the formatted name, or the structured one, or the email.
    pub fn display_name(&self) -> String {
        if !self.formatted.trim().is_empty() {
            return self.formatted.trim().to_string();
        }
        let derived = derive_formatted(&self.name);
        if !derived.is_empty() {
            return derived;
        }
        self.emails.first().map(|e| e.value.clone()).unwrap_or_default()
    }

    /// Family name, then given name, for sorting. A missing name sorts by what's shown.
    pub fn sort_key(&self) -> String {
        let family = self.name.family.trim();
        let given = self.name.given.trim();
        let key = if family.is_empty() && given.is_empty() { self.display_name() } else { format!("{family} {given}") };
        key.to_lowercase()
    }

    /// The letter jump's letter, or `#` when the name doesn't start with one.
    pub fn letter(&self) -> char {
        let ch = self.sort_key().chars().find(|c| !c.is_whitespace()).unwrap_or('#');
        if ch.is_alphabetic() { ch.to_ascii_uppercase() } else { '#' }
    }

    /// How well `query` matches, or None. A name that starts with it ranks above an email that
    /// contains it, which ranks above a note.
    pub fn rank(&self, query: &str) -> Option<i32> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return Some(0);
        }
        let mut best = None::<i32>;
        let consider = |best: &mut Option<i32>, score: i32| {
            if score > 0 {
                *best = Some(best.unwrap_or(0).max(score));
            }
        };
        let name = self.display_name().to_lowercase();
        consider(&mut best, text_score(&name, &q, 100, 80));
        consider(&mut best, text_score(&self.name.given.to_lowercase(), &q, 90, 70));
        consider(&mut best, text_score(&self.name.family.to_lowercase(), &q, 90, 70));
        consider(&mut best, text_score(&self.nickname.to_lowercase(), &q, 70, 50));
        consider(&mut best, text_score(&self.org.to_lowercase(), &q, 40, 30));
        for e in &self.emails {
            consider(&mut best, text_score(&e.value.to_lowercase(), &q, 60, 45));
        }
        let digits: String = q.chars().filter(|c| c.is_ascii_digit()).collect();
        if digits.len() >= 3 {
            for p in &self.phones {
                let have: String = p.value.chars().filter(|c| c.is_ascii_digit()).collect();
                if have.contains(&digits) {
                    consider(&mut best, 55);
                }
            }
        }
        consider(&mut best, text_score(&self.notes.to_lowercase(), &q, 10, 10));
        for a in &self.addresses {
            consider(&mut best, text_score(&a.line().to_lowercase(), &q, 20, 15));
        }
        best
    }

    /// The card to write: the one that was read, with the fields here put in and everything
    /// else left as it was.
    pub fn to_card(&self) -> Card {
        let mut card = self.card.clone();
        card.name = "VCARD".into();
        let owned = owned_groups(&card);
        card.props.retain(|p| !managed(&p.name) && !(p.name == "X-ABLABEL" && owned.contains(&p.group)));
        let mut props = Vec::new();
        props.push(Prop::new("VERSION", self.version.text()));
        let uid = if self.uid.is_empty() { new_uid() } else { self.uid.clone() };
        props.push(Prop::new("UID", uid));
        let formatted = if self.formatted.trim().is_empty() { derive_formatted(&self.name) } else { self.formatted.trim().to_string() };
        if !formatted.is_empty() {
            props.push(Prop::new("FN", vcard::escape(&formatted)));
        }
        if !self.name.is_empty() {
            props.push(Prop::new("N", vcard::join_structured(&self.name.parts())));
        }
        if !self.nickname.is_empty() {
            props.push(Prop::new("NICKNAME", vcard::escape(&self.nickname)));
        }
        if !self.org.is_empty() || !self.unit.is_empty() {
            props.push(Prop::new("ORG", vcard::join_structured(&[self.org.clone(), self.unit.clone()])));
        }
        if !self.title.is_empty() {
            props.push(Prop::new("TITLE", vcard::escape(&self.title)));
        }
        let mut n = 1;
        for e in self.emails.iter().filter(|e| !e.value.trim().is_empty()) {
            props.extend(write_labeled("EMAIL", e, self.version, &mut n));
        }
        for p in self.phones.iter().filter(|p| !p.value.trim().is_empty()) {
            props.extend(write_labeled("TEL", p, self.version, &mut n));
        }
        for a in self.addresses.iter().filter(|a| !a.is_empty()) {
            props.extend(write_address(a, self.version, &mut n));
        }
        if let Some(day) = self.birthday {
            props.push(Prop::new("BDAY", day.write(self.version)));
        }
        if !self.categories.is_empty() {
            let value = self.categories.iter().map(|c| vcard::escape(c.trim())).filter(|c| !c.is_empty()).collect::<Vec<_>>().join(",");
            if !value.is_empty() {
                props.push(Prop::new("CATEGORIES", value));
            }
        }
        if !self.notes.is_empty() {
            props.push(Prop::new("NOTE", vcard::escape(&self.notes)));
        }
        match (&self.photo, self.photo_clear) {
            (Some(photo), _) => props.push(photo_prop(photo, self.version)),
            (None, false) => props.extend(self.card.props.iter().filter(|p| p.name == "PHOTO").cloned()),
            (None, true) => {}
        }
        // Known fields first, then whatever the card already held that we don't write.
        props.append(&mut card.props);
        card.props = props;
        if card.prop("PRODID").is_none() {
            card.props.insert(2, Prop::new("PRODID", "-//Rivet//Rivet Contacts//EN"));
        }
        card
    }

    pub fn write(&self) -> String {
        self.to_card().write()
    }
}

fn derive_formatted(name: &Name) -> String {
    [name.prefix.as_str(), name.given.as_str(), name.additional.as_str(), name.family.as_str(), name.suffix.as_str()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ")
}

fn text_score(hay: &str, q: &str, prefix: i32, contains: i32) -> i32 {
    if hay.is_empty() {
        return 0;
    }
    if hay.starts_with(q) {
        prefix
    } else if hay.contains(q) {
        contains
    } else {
        0
    }
}

fn group_labels(card: &Card) -> Vec<(String, String)> {
    card.all("X-ABLABEL").filter(|p| !p.group.is_empty()).map(|p| (p.group.clone(), p.text())).collect()
}

fn labeled(p: &Prop, labels: &[(String, String)]) -> Labeled {
    let (kinds, pref, extra) = kinds_of(p);
    let label = labels.iter().find(|(g, _)| g == &p.group).map(|(_, l)| l.clone()).or_else(|| p.param("LABEL").map(str::to_string)).unwrap_or_default();
    Labeled { value: p.text(), kinds, pref, label, extra, group: p.group.clone() }
}

fn labeled_phone(p: &Prop, labels: &[(String, String)]) -> Labeled {
    let mut l = labeled(p, labels);
    l.value = l.value.strip_prefix("tel:").unwrap_or(&l.value).to_string();
    l.kinds = l.kinds.into_iter().map(|k| canonical_kind(&k)).collect();
    l
}

fn kinds_of(p: &Prop) -> (Vec<String>, bool, Vec<(String, String)>) {
    let mut kinds = Vec::new();
    let mut pref = false;
    let mut extra = Vec::new();
    for (k, v) in &p.params {
        if k == "TYPE" {
            for part in v.split(',') {
                let part = part.trim();
                if part.eq_ignore_ascii_case("pref") {
                    pref = true;
                } else if !part.is_empty() {
                    kinds.push(canonical_kind(part));
                }
            }
        } else if k == "PREF" {
            pref = true;
        } else if k != "LABEL" && k != "ENCODING" && k != "CHARSET" {
            extra.push((k.clone(), v.clone()));
        }
    }
    (kinds, pref, extra)
}

fn canonical_kind(s: &str) -> String {
    match s.to_ascii_lowercase().as_str() {
        "cell" | "mobile" => "mobile".into(),
        other => other.to_string(),
    }
}

fn address_of(p: &Prop, labels: &[(String, String)]) -> Address {
    let (kinds, _, extra) = kinds_of(p);
    let label = labels.iter().find(|(g, _)| g == &p.group).map(|(_, l)| l.clone()).unwrap_or_default();
    Address::from_parts(&vcard::structured(&p.value), kinds, label, extra, p.group.clone())
}

fn owned_groups(card: &Card) -> Vec<String> {
    card.props.iter().filter(|p| matches!(p.name.as_str(), "EMAIL" | "TEL" | "ADR") && !p.group.is_empty()).map(|p| p.group.clone()).collect()
}

fn managed(name: &str) -> bool {
    matches!(name, "VERSION" | "UID" | "FN" | "N" | "NICKNAME" | "ORG" | "TITLE" | "EMAIL" | "TEL" | "ADR" | "BDAY" | "CATEGORIES" | "NOTE" | "PHOTO" | "REV")
}

fn write_labeled(name: &str, item: &Labeled, version: Version, n: &mut u32) -> Vec<Prop> {
    let mut prop = Prop::new(name, value_for(name, &item.value, version));
    prop.params = item.extra.clone();
    if !item.kinds.is_empty() || item.pref {
        let mut types: Vec<String> = item.kinds.iter().map(|k| type_token(k, version)).collect();
        if item.pref && version == Version::V3 {
            types.push("PREF".into());
        }
        if !types.is_empty() {
            prop.params.push(("TYPE".into(), types.join(",")));
        }
        if item.pref && version == Version::V4 {
            prop.params.push(("PREF".into(), "1".into()));
        }
    }
    let mut out = Vec::new();
    if item.label.is_empty() {
        prop.group = item.group.clone();
        out.push(prop);
    } else {
        let group = if item.group.is_empty() {
            let g = format!("item{n}");
            *n += 1;
            g
        } else {
            item.group.clone()
        };
        prop.group = group.clone();
        out.push(prop);
        out.push(Prop::grouped(&group, "X-ABLABEL", vcard::escape(&item.label)));
    }
    out
}

fn value_for(name: &str, value: &str, version: Version) -> String {
    if name == "TEL" && version == Version::V4 && !value.starts_with("tel:") {
        format!("tel:{}", value.trim())
    } else if name == "EMAIL" {
        vcard::escape(value.trim())
    } else {
        value.trim().to_string()
    }
}

fn type_token(kind: &str, version: Version) -> String {
    let token = match kind {
        "mobile" => "cell",
        other => other,
    };
    if version == Version::V3 { token.to_ascii_uppercase() } else { token.to_ascii_lowercase() }
}

fn write_address(a: &Address, version: Version, n: &mut u32) -> Vec<Prop> {
    let labeled = Labeled { value: String::new(), kinds: a.kinds.clone(), pref: false, label: a.label.clone(), extra: a.extra.clone(), group: a.group.clone() };
    let mut props = write_labeled("ADR", &labeled, version, n);
    if let Some(p) = props.first_mut() {
        p.value = vcard::join_structured(&a.parts());
    }
    props
}

fn photo_of(p: &Prop) -> Option<Photo> {
    let value = p.value.trim();
    if let Some(rest) = value.strip_prefix("data:") {
        let (meta, data) = rest.split_once(',')?;
        let media = meta.split(';').next().unwrap_or("image/jpeg").to_string();
        let bytes = decode_b64(data)?;
        return Some(Photo { media, bytes });
    }
    let encoding = p.param("ENCODING").unwrap_or("").eq_ignore_ascii_case("b") || p.param("ENCODING").is_some_and(|e| e.eq_ignore_ascii_case("base64"));
    if encoding || p.param("MEDIATYPE").is_some() {
        let bytes = decode_b64(value)?;
        let media = p.param("MEDIATYPE").map(str::to_string).or_else(|| p.param("TYPE").map(type_to_media)).unwrap_or_else(|| sniff(&bytes).unwrap_or("image/jpeg").to_string());
        return Some(Photo { media, bytes });
    }
    None
}

fn type_to_media(t: &str) -> String {
    match t.to_ascii_lowercase().as_str() {
        "jpeg" | "jpg" => "image/jpeg".into(),
        "png" => "image/png".into(),
        "gif" => "image/gif".into(),
        other => format!("image/{other}"),
    }
}

fn decode_b64(s: &str) -> Option<Vec<u8>> {
    let cleaned: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    base64::engine::general_purpose::STANDARD.decode(cleaned).ok()
}

fn photo_prop(photo: &Photo, version: Version) -> Prop {
    let data = base64::engine::general_purpose::STANDARD.encode(&photo.bytes);
    match version {
        Version::V3 => {
            let kind = photo.media.rsplit('/').next().unwrap_or("jpeg").to_ascii_uppercase();
            Prop::new("PHOTO", data).with_param("ENCODING", "b").with_param("TYPE", &kind)
        }
        Version::V4 => Prop::new("PHOTO", format!("data:{};base64,{data}", photo.media)),
    }
}

fn new_uid() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(1);
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    format!("{nanos:x}-{n:x}@rivet")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(text: &str) -> Contact {
        Contact::from_card(vcard::parse(text).into_iter().find(|c| c.name == "VCARD").unwrap())
    }

    #[test]
    fn keeps_fields_it_does_not_use() {
        let text = "BEGIN:VCARD\r\nVERSION:4.0\r\nUID:one\r\nFN:Ada Okonkwo\r\nN:Okonkwo;Ada;;;\r\nEMAIL;TYPE=work:ada@example.com\r\nIMPP:xmpp:ada@example.com\r\nANNIVERSARY:20100601\r\nX-SERVER:kept\r\nitem1.URL:https://example.com\r\nitem1.X-ABLabel:Site\r\nEND:VCARD\r\n";
        let mut c = card(text);
        c.notes = "A note".into();
        c.emails[0].value = "ada@work.example".into();
        let back = c.to_card();
        assert_eq!(back.text("NOTE"), "A note");
        assert_eq!(back.text("X-SERVER"), "kept");
        assert_eq!(back.text("ANNIVERSARY"), "20100601");
        assert_eq!(back.text("IMPP"), "xmpp:ada@example.com");
        assert_eq!(back.prop("URL").unwrap().group, "item1");
        assert_eq!(back.prop("X-ABLABEL").unwrap().text(), "Site");
        assert!(back.text("EMAIL").contains("ada@work.example"));
        assert_eq!(back.text("VERSION"), "4.0");
    }

    #[test]
    fn reads_grouped_phone_and_writes_it_back() {
        let text = "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Ada\r\nitem1.TEL;TYPE=CELL:+1-555-0100\r\nitem1.X-ABLabel:Mobile\r\nEND:VCARD\r\n";
        let c = card(text);
        assert_eq!(c.phones[0].value, "+1-555-0100");
        assert_eq!(c.phones[0].label, "Mobile");
        assert_eq!(c.phones[0].kinds, vec!["mobile".to_string()]);
        let back = Contact::from_card(c.to_card());
        assert_eq!(back.phones[0].value, "+1-555-0100");
        assert_eq!(back.phones[0].label, "Mobile");
    }

    #[test]
    fn photo_round_trips_both_versions() {
        let bytes = vec![0xff, 0xd8, 0xff, 0x00, 0x01, 0x02, 0x03];
        let photo = Photo { media: "image/jpeg".into(), bytes: bytes.clone() };
        for version in [Version::V3, Version::V4] {
            let mut c = Contact::new();
            c.version = version;
            c.formatted = "Ada".into();
            c.photo = Some(photo.clone());
            let back = Contact::from_card(c.to_card());
            assert_eq!(back.photo.unwrap().bytes, bytes);
            assert_eq!(back.version, version);
        }
    }

    #[test]
    fn birthday_with_and_without_a_year() {
        assert_eq!(Day::parse("1990-05-12"), Some(Day { year: Some(1990), month: 5, day: 12 }));
        assert_eq!(Day::parse("19900512"), Some(Day { year: Some(1990), month: 5, day: 12 }));
        assert_eq!(Day::parse("--0512"), Some(Day { year: None, month: 5, day: 12 }));
        let mut c = Contact::new();
        c.birthday = Some(Day { year: None, month: 5, day: 12 });
        let back = Contact::from_card(c.to_card());
        assert_eq!(back.birthday, Some(Day { year: None, month: 5, day: 12 }));
    }

    #[test]
    fn rank_prefers_a_name_prefix() {
        let mut c = Contact::new();
        c.formatted = "Ada Okonkwo".into();
        c.emails.push(Labeled { value: "ada@example.com".into(), ..Labeled::default() });
        c.notes = "met at the market".into();
        assert!(c.rank("ada").unwrap() > c.rank("market").unwrap());
        assert!(c.rank("nope").is_none());
    }
}
