//! Telling newsletters and promotions from mail people write, here and with no outside service.
//!
//! A message's headers give its signs (`signs`), kept in the cache's index: an unsubscribe link
//! (List-Unsubscribe), a mailing list (List-Id), `Precedence: bulk`, a mailing service's own
//! headers (Mailgun, Amazon SES, SendGrid, Mailchimp, a Feedback-ID…), a no-reply address, a
//! campaign. What this account has done gives the rest: a sender it has written to is a person,
//! and one that sends a lot is a sign too. `Sorter` puts them together into a `Kind`, after the
//! person's own choices for a sender (`Rules`, the plain file `~/.config/rivet-mail/senders`).

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use crate::cache::{Cache, Kept, Summary};
use crate::imap::Role;

/// An unsubscribe link or address (List-Unsubscribe).
pub const UNSUBSCRIBE: u16 = 1;
/// Unsubscribing takes one request with nothing to fill in (RFC 8058's List-Unsubscribe-Post).
pub const ONE_CLICK: u16 = 2;
/// From a mailing list (List-Id, or `Precedence: list`).
pub const LIST: u16 = 4;
/// `Precedence: bulk` or `junk`.
pub const BULK: u16 = 8;
/// Sent through a mailing service: its own headers are there.
pub const SERVICE: u16 = 16;
/// From an address no one reads (`noreply@`, `newsletter@`…).
pub const NO_REPLY: u16 = 32;
/// Part of a campaign: a campaign header, or an address for deals and offers.
pub const CAMPAIGN: u16 = 64;
/// The signs were read (an index line from before them has none).
pub const READ: u16 = 1 << 15;

/// What kind of mail a message is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// Written by a person, or anything that isn't sent to many: the inbox keeps it.
    Person,
    Newsletter,
    Promotion,
}

impl Kind {
    pub fn bulk(self) -> bool {
        self != Kind::Person
    }

    /// Its name as the window shows it.
    pub fn label(self) -> &'static str {
        match self {
            Kind::Person => "Inbox",
            Kind::Newsletter => "Newsletter",
            Kind::Promotion => "Promotion",
        }
    }
}

/// Mailing services, by a header only they add and its value's start (empty: any value). The
/// name is what the message's details say it was sent through.
const SERVICES: &[(&str, &str, &str)] = &[
    ("x-mailgun-sid", "", "Mailgun"),
    ("x-mailgun-tag", "", "Mailgun"),
    ("x-ses-outgoing", "", "Amazon SES"),
    ("x-ses-configuration-set", "", "Amazon SES"),
    ("x-sg-eid", "", "SendGrid"),
    ("x-sg-id", "", "SendGrid"),
    ("x-mc-user", "", "Mailchimp"),
    ("x-mailchimp-campaign", "", "Mailchimp"),
    ("x-mandrill-user", "", "Mailchimp"),
    ("x-campaignid", "", "a mailing service"),
    ("x-pm-message-id", "", "Postmark"),
    ("x-mailjet-campaign", "", "Mailjet"),
    ("x-mj-mid", "", "Mailjet"),
    ("x-sib-id", "", "Brevo"),
    ("x-mailin-campaign", "", "Brevo"),
    ("x-klaviyo-message-id", "", "Klaviyo"),
    ("x-kmail-account", "", "Klaviyo"),
    ("x-hs-cid", "", "HubSpot"),
    ("x-sfmc-stack", "", "Salesforce"),
    ("x-csa-complaints", "", "a mailing service"),
    ("x-cmae-score", "", "Campaign Monitor"),
    ("x-mailer", "mailchimp", "Mailchimp"),
    ("x-mailer", "sendinblue", "Brevo"),
    ("x-mailer", "brevo", "Brevo"),
    ("x-mailer", "mailerlite", "MailerLite"),
    ("x-mailer", "convertkit", "ConvertKit"),
    ("x-mailer", "hubspot", "HubSpot"),
    ("x-mailer", "substack", "Substack"),
    ("x-mailer", "beehiiv", "beehiiv"),
    ("x-mailer", "ghost", "Ghost"),
    ("feedback-id", "", "a mailing service"),
];

/// The start of an address no one reads.
const NO_REPLY_NAMES: &[&str] = &["noreply", "no-reply", "no_reply", "donotreply", "do-not-reply", "newsletter", "newsletters", "news", "digest", "updates", "mailer", "bounce", "notifications"];
/// The start of an address that sends deals.
const DEAL_NAMES: &[&str] = &["deals", "offers", "promo", "promos", "promotions", "sales", "marketing", "shop", "store", "rewards"];
/// Words in a subject or the first words that mean it's selling something.
const DEAL_WORDS: &[&str] = &[
    "% off",
    "sale",
    "deal",
    "deals",
    "discount",
    "coupon",
    "promo code",
    "offer",
    "offers",
    "save ",
    "savings",
    "free shipping",
    "limited time",
    "last chance",
    "ends tonight",
    "ends today",
    "today only",
    "black friday",
    "cyber monday",
    "clearance",
    "flash sale",
    "shop now",
    "buy now",
    "order now",
];

/// A message's signs, from its headers and its sender's address.
pub fn signs(headers: &[(String, String)], from: &str) -> u16 {
    let get = |n: &str| headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(n)).map(|(_, v)| v.trim().to_ascii_lowercase());
    let mut s = READ;
    if get("list-unsubscribe").is_some_and(|v| v.contains('<')) {
        s |= UNSUBSCRIBE;
        if get("list-unsubscribe-post").is_some_and(|v| v.replace(' ', "").contains("list-unsubscribe=one-click")) {
            s |= ONE_CLICK;
        }
    }
    let precedence = get("precedence").unwrap_or_default();
    if get("list-id").is_some() || precedence == "list" {
        s |= LIST;
    }
    if precedence == "bulk" || precedence == "junk" {
        s |= BULK;
    }
    if service(headers).is_some() {
        s |= SERVICE;
    }
    if headers.iter().any(|(k, _)| k.to_ascii_lowercase().contains("campaign")) {
        s |= CAMPAIGN;
    }
    let local = from.trim().to_ascii_lowercase();
    let local = local.split('@').next().unwrap_or("");
    let starts = |names: &[&str]| names.iter().any(|n| local == *n || local.starts_with(&format!("{n}-")) || local.starts_with(&format!("{n}.")) || local.starts_with(&format!("{n}+")));
    if starts(NO_REPLY_NAMES) {
        s |= NO_REPLY;
    }
    if starts(DEAL_NAMES) {
        s |= CAMPAIGN;
    }
    s
}

/// The mailing service a message was sent through, when its headers say.
pub fn service(headers: &[(String, String)]) -> Option<&'static str> {
    SERVICES.iter().find(|(h, start, _)| headers.iter().any(|(k, v)| k.eq_ignore_ascii_case(h) && v.trim().to_ascii_lowercase().contains(start))).map(|s| s.2)
}

/// The signs of a message's bytes, read from its headers only.
pub fn signs_of(raw: &[u8]) -> u16 {
    let (headers, _) = crate::mime::parse_headers(raw);
    let from = headers.iter().find(|(k, _)| k.eq_ignore_ascii_case("from")).map(|(_, v)| crate::mime::parse_addrs(v)).and_then(|l| l.into_iter().next()).map(|a| a.email).unwrap_or_default();
    signs(&headers, &from)
}

/// Whether a subject and first words are selling something.
pub fn selling(subject: &str, preview: &str) -> bool {
    let s = format!(" {} ", subject.to_lowercase());
    let p = preview.chars().take(120).collect::<String>().to_lowercase();
    let word = |hay: &str, w: &str| {
        let w = w.trim_end();
        hay.match_indices(w).any(|(i, _)| {
            let before = hay[..i].chars().next_back().is_none_or(|c| !c.is_alphanumeric());
            let after = hay[i + w.len()..].chars().next().is_none_or(|c| !c.is_alphanumeric());
            (before || w.starts_with('%')) && after
        })
    };
    DEAL_WORDS.iter().any(|w| word(&s, w)) || DEAL_WORDS.iter().filter(|w| word(&p, w)).count() >= 2 || s.contains('%') && s.contains("off")
}

/// How many messages from one sender make it a lot.
pub const MANY: usize = 10;

/// The person's own choice for a sender, kept in `Rules`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Inbox,
    Newsletters,
    Promotions,
}

impl Place {
    fn key(self) -> &'static str {
        match self {
            Place::Inbox => "inbox",
            Place::Newsletters => "newsletters",
            Place::Promotions => "promotions",
        }
    }

    pub fn kind(self) -> Kind {
        match self {
            Place::Inbox => Kind::Person,
            Place::Newsletters => Kind::Newsletter,
            Place::Promotions => Kind::Promotion,
        }
    }
}

/// The person's choices for senders: where their mail goes, the ones kept off the Senders
/// clean-up, and the ones unsubscribed from (with the day). In
/// `~/.config/rivet-mail/senders` as `key=address` lines, an address or `@domain`; lines it
/// doesn't know are kept as they are, so a newer file still loads and saves.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rules {
    pub places: Vec<(String, Place)>,
    pub keep: Vec<String>,
    pub unsubscribed: Vec<(String, String)>,
    /// Comments and lines it doesn't know, kept in order at the top.
    pub other: Vec<String>,
}

const HEAD: &str = "# Where Rivet Mail puts mail from a sender: inbox=, newsletters= or promotions=, then an\n# address or @domain. keep= leaves a sender off Senders' clean-up list.\n";

impl Rules {
    pub fn path() -> PathBuf {
        match std::env::var_os("RIVET_MAIL_SENDERS") {
            Some(p) => PathBuf::from(p),
            None => rivet_xdg::places::config_home().join("rivet-mail/senders"),
        }
    }

    pub fn load() -> Rules {
        Rules::load_at(&Rules::path())
    }

    pub fn load_at(p: &Path) -> Rules {
        Rules::parse(&std::fs::read_to_string(p).unwrap_or_default())
    }

    pub fn parse(text: &str) -> Rules {
        let mut r = Rules::default();
        for line in text.lines() {
            let t = line.trim();
            let Some((k, v)) = t.split_once('=').filter(|_| !t.starts_with('#')) else {
                if !t.is_empty() && !HEAD.lines().any(|h| h == t) {
                    r.other.push(line.to_string());
                }
                continue;
            };
            let v = v.trim();
            let addr = v.split_whitespace().next().unwrap_or("").to_ascii_lowercase();
            if addr.is_empty() {
                continue;
            }
            match k.trim() {
                "inbox" => r.set(&addr, Some(Place::Inbox)),
                "newsletters" => r.set(&addr, Some(Place::Newsletters)),
                "promotions" => r.set(&addr, Some(Place::Promotions)),
                "keep" => r.set_keep(&addr, true),
                "unsubscribed" => r.unsubscribed.push((addr, v.split_whitespace().nth(1).unwrap_or("").to_string())),
                _ => r.other.push(line.to_string()),
            }
        }
        r
    }

    pub fn text(&self) -> String {
        let mut out = String::from(HEAD);
        for l in &self.other {
            out.push_str(l);
            out.push('\n');
        }
        for (a, p) in &self.places {
            out.push_str(&format!("{}={a}\n", p.key()));
        }
        for a in &self.keep {
            out.push_str(&format!("keep={a}\n"));
        }
        for (a, day) in &self.unsubscribed {
            out.push_str(&format!("unsubscribed={a}{}{day}\n", if day.is_empty() { "" } else { " " }));
        }
        out
    }

    pub fn save(&self) -> Result<(), String> {
        self.save_at(&Rules::path())
    }

    pub fn save_at(&self, p: &Path) -> Result<(), String> {
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        let tmp = p.with_extension("new");
        std::fs::write(&tmp, self.text()).and_then(|()| std::fs::rename(&tmp, p)).map_err(|e| format!("Couldn't save the senders file: {e}"))
    }

    /// The choice for an address: its own, else its domain's.
    pub fn place(&self, email: &str) -> Option<Place> {
        let e = email.trim().to_ascii_lowercase();
        let domain = e.find('@').map(|i| &e[i..]);
        self.places.iter().find(|(a, _)| *a == e).or_else(|| self.places.iter().find(|(a, _)| Some(a.as_str()) == domain)).map(|p| p.1)
    }

    /// Put a sender's mail somewhere for good, or (None) let Mail decide again.
    pub fn set(&mut self, email: &str, place: Option<Place>) {
        let e = email.trim().to_ascii_lowercase();
        self.places.retain(|(a, _)| *a != e);
        if let Some(p) = place {
            self.places.push((e, p));
        }
    }

    pub fn kept(&self, email: &str) -> bool {
        let e = email.trim().to_ascii_lowercase();
        self.keep.contains(&e)
    }

    pub fn set_keep(&mut self, email: &str, on: bool) {
        let e = email.trim().to_ascii_lowercase();
        self.keep.retain(|a| *a != e);
        if on {
            self.keep.push(e);
        }
    }

    pub fn unsubscribed(&self, email: &str) -> bool {
        let e = email.trim().to_ascii_lowercase();
        self.unsubscribed.iter().any(|(a, _)| *a == e)
    }

    pub fn set_unsubscribed(&mut self, email: &str, day: &str) {
        let e = email.trim().to_ascii_lowercase();
        self.unsubscribed.retain(|(a, _)| *a != e);
        self.unsubscribed.push((e, day.to_string()));
    }
}

/// What an account's mail and the person's choices say about each sender, to sort messages
/// with. Made once per change to the mail, and cheap to ask.
#[derive(Clone, Debug, Default)]
pub struct Sorter {
    /// Addresses this account has written to (To and Cc of its sent mail).
    pub written: HashSet<String>,
    /// Messages kept here from each address, Sent's left out.
    pub counts: HashMap<String, usize>,
    pub rules: Rules,
}

/// Why a message is sorted as it is, for its details.
#[derive(Clone, Debug, PartialEq)]
pub struct Why {
    pub kind: Kind,
    /// Short reasons: "List-Unsubscribe", "never written to"…
    pub reasons: Vec<String>,
}

/// The sender's address, in lower case.
pub fn sender(m: &Summary) -> String {
    m.from.first().map(|a| a.email.trim().to_ascii_lowercase()).unwrap_or_default()
}

/// Addresses written to from every Sent folder kept here, the account's own left out.
pub fn written_to(folders: &[Kept], own: &[String]) -> HashSet<String> {
    let own: Vec<String> = own.iter().map(|o| o.trim().to_ascii_lowercase()).collect();
    let mut out = HashSet::new();
    for k in folders.iter().filter(|k| k.folder.role == Role::Sent) {
        for m in &k.messages {
            for a in m.to.iter().chain(&m.cc) {
                let e = a.email.trim().to_ascii_lowercase();
                if !e.is_empty() && !own.contains(&e) {
                    out.insert(e);
                }
            }
        }
    }
    out
}

impl Sorter {
    /// For an account's mail, its own addresses and the person's choices.
    pub fn new(cache: &Cache, own: &[String], rules: Rules) -> Sorter {
        let mut counts: HashMap<String, usize> = HashMap::new();
        for k in cache.folders.iter().filter(|k| !matches!(k.folder.role, Role::Sent | Role::Drafts | Role::All | Role::Flagged)) {
            for m in &k.messages {
                *counts.entry(sender(m)).or_default() += 1;
            }
        }
        Sorter { written: written_to(&cache.folders, own), counts, rules }
    }

    pub fn kind(&self, m: &Summary) -> Kind {
        self.why(m).kind
    }

    /// What kind of mail a message is, and why.
    pub fn why(&self, m: &Summary) -> Why {
        let from = sender(m);
        let mut reasons = Vec::new();
        if let Some(p) = self.rules.place(&from) {
            return Why { kind: p.kind(), reasons: vec!["your choice for this sender".into()] };
        }
        if self.written.contains(&from) {
            return Why { kind: Kind::Person, reasons: vec!["you've written to them".into()] };
        }
        let s = m.signs;
        let mut score = 0;
        for (bit, points, word) in [(UNSUBSCRIBE, 3, "List-Unsubscribe"), (LIST, 2, "List-Id"), (BULK, 3, "Precedence: bulk"), (SERVICE, 3, "a mailing service"), (NO_REPLY, 1, "a no-reply address")] {
            if s & bit != 0 {
                score += points;
                reasons.push(word.to_string());
            }
        }
        let many = self.counts.get(&from).copied().unwrap_or(0);
        if many >= MANY {
            score += 1;
            reasons.push(format!("{many} messages from them"));
        }
        // A reply in a conversation, not sent through a mailing service, is a person on a list.
        if !m.parents.is_empty() && s & SERVICE == 0 {
            score -= 3;
        }
        if score < 3 {
            return Why { kind: Kind::Person, reasons: Vec::new() };
        }
        reasons.push("never written to".into());
        let deals = s & CAMPAIGN != 0 || selling(&m.subject, &m.preview);
        Why { kind: if deals { Kind::Promotion } else { Kind::Newsletter }, reasons }
    }
}

/// A sender of bulk mail, for the Senders list.
#[derive(Clone, Debug, PartialEq)]
pub struct Sender {
    pub email: String,
    pub name: String,
    pub kind: Kind,
    pub count: usize,
    pub unread: usize,
    /// Seconds since 1970.
    pub last: i64,
    /// Bytes.
    pub size: u64,
    /// The newest message's folder and UID, whose headers say how to unsubscribe.
    pub newest: (String, u32),
    pub unsubscribe: bool,
}

/// Every sender of newsletters and promotions in these folders, most messages first.
pub fn senders(sorter: &Sorter, folders: &[Kept], take: &dyn Fn(&Kept) -> bool) -> Vec<Sender> {
    let mut by: HashMap<String, Sender> = HashMap::new();
    for k in folders.iter().filter(|k| take(k)) {
        for m in &k.messages {
            let kind = sorter.kind(m);
            if !kind.bulk() {
                continue;
            }
            let email = sender(m);
            let s = by.entry(email.clone()).or_insert_with(|| Sender { email, name: String::new(), kind, count: 0, unread: 0, last: i64::MIN, size: 0, newest: (String::new(), 0), unsubscribe: false });
            s.count += 1;
            s.unread += usize::from(!m.seen());
            s.size += m.size as u64;
            if m.date >= s.last {
                s.last = m.date;
                s.kind = kind;
                s.name = m.from.first().map(|a| a.name.clone()).unwrap_or_default();
                s.newest = (k.folder.name.clone(), m.uid);
                s.unsubscribe = m.signs & UNSUBSCRIBE != 0;
            }
        }
    }
    let mut out: Vec<Sender> = by.into_values().collect();
    out.sort_by(|a, b| b.count.cmp(&a.count).then(b.last.cmp(&a.last)).then(a.email.cmp(&b.email)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::imap::Folder;

    fn msg(raw: &str) -> Summary {
        Summary::of(1, vec![], raw.replace('\n', "\r\n").as_bytes())
    }

    const SHOP: &str = "From: Pine & Co <deals@pine.example>\nTo: rivet@example.org\nSubject: 30% off everything, this weekend only\nList-Unsubscribe: <https://pine.example/u/1>\nList-Unsubscribe-Post: List-Unsubscribe=One-Click\nX-SG-EID: abc\n\nShop now.\n";
    const WEEKLY: &str =
        "From: The Weekly <newsletter@weekly.example>\nTo: rivet@example.org\nSubject: Issue 42: cities and rivers\nList-Id: The Weekly <weekly.example>\nList-Unsubscribe: <mailto:leave@weekly.example?subject=unsubscribe>\nFeedback-ID: 42:weekly:mailgun\nX-Mailgun-Sid: xyz\n\nThis week.\n";
    const SES: &str = "From: Cloud Status <status@cloud.example>\nTo: rivet@example.org\nSubject: Your monthly summary\nPrecedence: bulk\nX-SES-Outgoing: 2026.12.01\n\nUsage.\n";
    const SAM: &str = "From: Sam Lee <sam@example.org>\nTo: rivet@example.org\nSubject: Lunch on Friday?\n\nThe blue cafe at noon.\n";
    const LIST_REPLY: &str = "From: Kim <kim@example.net>\nTo: club@lists.example\nSubject: Re: Saturday ride\nList-Id: <club.lists.example>\nList-Unsubscribe: <mailto:club-leave@lists.example>\nIn-Reply-To: <a@lists.example>\n\nI'm in.\n";
    const RECEIPT: &str = "From: Orders <noreply@store.example>\nTo: rivet@example.org\nSubject: Your order has shipped\n\nTracking inside.\n";

    #[test]
    fn signs_from_headers() {
        let s = msg(SHOP).signs;
        assert_eq!(s & (UNSUBSCRIBE | ONE_CLICK | SERVICE | CAMPAIGN | READ), UNSUBSCRIBE | ONE_CLICK | SERVICE | CAMPAIGN | READ);
        assert_eq!(s & (LIST | BULK | NO_REPLY), 0);
        let w = msg(WEEKLY).signs;
        assert_eq!(w & (UNSUBSCRIBE | LIST | SERVICE | NO_REPLY), UNSUBSCRIBE | LIST | SERVICE | NO_REPLY);
        assert_eq!(w & ONE_CLICK, 0);
        assert_eq!(msg(SES).signs & (BULK | SERVICE), BULK | SERVICE);
        assert_eq!(msg(SAM).signs, READ);
        assert_eq!(msg(RECEIPT).signs, READ | NO_REPLY);
        let (h, _) = crate::mime::parse_headers(WEEKLY.replace('\n', "\r\n").as_bytes());
        assert_eq!(service(&h), Some("Mailgun"));
    }

    #[test]
    fn fixtures_sort_into_kinds() {
        let s = Sorter::default();
        assert_eq!(s.kind(&msg(SHOP)), Kind::Promotion);
        assert_eq!(s.kind(&msg(WEEKLY)), Kind::Newsletter);
        assert_eq!(s.kind(&msg(SES)), Kind::Newsletter);
        assert_eq!(s.kind(&msg(SAM)), Kind::Person);
        assert_eq!(s.kind(&msg(LIST_REPLY)), Kind::Person, "a reply on a list is a person");
        assert_eq!(s.kind(&msg(RECEIPT)), Kind::Person, "a receipt alone isn't bulk");
        let w = s.why(&msg(WEEKLY));
        assert_eq!(w.reasons, ["List-Unsubscribe", "List-Id", "a mailing service", "a no-reply address", "never written to"]);
    }

    #[test]
    fn history_and_choices_win() {
        let mut s = Sorter::default();
        // Many receipts from a no-reply address stay in the inbox; many from a list don't.
        s.counts.insert("noreply@store.example".into(), 12);
        assert_eq!(s.kind(&msg(RECEIPT)), Kind::Person);
        let digest = msg("From: Club <club@lists.example>\nSubject: This month\nList-Id: <club.lists.example>\n\nNews.\n");
        assert_eq!(s.kind(&digest), Kind::Person);
        s.counts.insert("club@lists.example".into(), MANY);
        assert_eq!(s.kind(&digest), Kind::Newsletter);
        // Written to: a person, whatever the headers say.
        s.written.insert("newsletter@weekly.example".into());
        assert_eq!(s.kind(&msg(WEEKLY)), Kind::Person);
        s.rules.set("newsletter@weekly.example", Some(Place::Promotions));
        assert_eq!(s.kind(&msg(WEEKLY)), Kind::Promotion);
        s.rules.set("@pine.example", Some(Place::Inbox));
        assert_eq!(s.kind(&msg(SHOP)), Kind::Person, "a domain's choice");
        s.rules.set("deals@pine.example", Some(Place::Newsletters));
        assert_eq!(s.kind(&msg(SHOP)), Kind::Newsletter, "the address's own choice before its domain's");
        s.rules.set("sam@example.org", Some(Place::Newsletters));
        assert_eq!(s.kind(&msg(SAM)), Kind::Newsletter);
        s.rules.set("sam@example.org", None);
        assert_eq!(s.kind(&msg(SAM)), Kind::Person);
    }

    #[test]
    fn selling_words() {
        assert!(selling("Flash sale: 2 days left", ""));
        assert!(selling("Your coupon is inside", ""));
        assert!(selling("Winter, 40% OFF", ""));
        assert!(!selling("Issue 42: cities and rivers", "Salem's harbor and the offing"));
        assert!(!selling("The wholesale market report", ""));
    }

    #[test]
    fn rules_round_trip() {
        let text = "# mine\ninbox=Sam@Example.org\nnewsletters=@weekly.example\npromotions=deals@pine.example\nkeep=status@cloud.example\nunsubscribed=old@shop.example 2026-12-09\nsomething-new=1\n";
        let r = Rules::parse(text);
        assert_eq!(r.place("sam@example.org"), Some(Place::Inbox));
        assert_eq!(r.place("anyone@weekly.example"), Some(Place::Newsletters));
        assert_eq!(r.place("deals@pine.example"), Some(Place::Promotions));
        assert_eq!(r.place("deals@other.example"), None);
        assert!(r.kept("Status@cloud.example"));
        assert!(r.unsubscribed("old@shop.example"));
        assert_eq!(r.other, ["# mine", "something-new=1"]);
        assert_eq!(Rules::parse(&r.text()), r);
        let dir = std::env::temp_dir().join(format!("rivet-mail-senders-{}", std::process::id()));
        let p = dir.join("senders");
        let mut r = r;
        r.set("sam@example.org", Some(Place::Newsletters));
        r.set_keep("status@cloud.example", false);
        r.save_at(&p).unwrap();
        let back = Rules::load_at(&p);
        assert_eq!(back, r);
        assert_eq!(back.place("sam@example.org"), Some(Place::Newsletters));
        assert!(!back.kept("status@cloud.example"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn senders_are_counted() {
        let inbox = |msgs: Vec<Summary>| Kept { folder: Folder { name: "INBOX".into(), role: Role::Inbox, ..Default::default() }, uidvalidity: 1, uidnext: 9, messages: msgs };
        let mut a = msg(WEEKLY);
        a.uid = 1;
        a.date = 100;
        let mut b = msg(WEEKLY);
        b.uid = 2;
        b.date = 200;
        b.flags = vec!["\\Seen".into()];
        let mut c = msg(SHOP);
        c.uid = 3;
        let folders = vec![inbox(vec![a, b, c, msg(SAM)])];
        let list = senders(&Sorter::default(), &folders, &|_| true);
        assert_eq!(list.len(), 2);
        assert_eq!((list[0].email.as_str(), list[0].count, list[0].unread, list[0].last, list[0].kind), ("newsletter@weekly.example", 2, 1, 200, Kind::Newsletter));
        assert_eq!(list[0].newest, ("INBOX".to_string(), 2));
        assert_eq!(list[1].kind, Kind::Promotion);
    }
}
