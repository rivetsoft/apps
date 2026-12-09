//! What's typed in the search bar as a filter: plain words, and keys such as `from:`, `to:`,
//! `subject:`, `has:attachment`, `is:unread`, `before:`, `older_than:`, `larger:` and `in:`.
//! A filter is matched against the messages kept here (`Cache::search`) and made into an IMAP
//! `UID SEARCH` for the messages only on the server (`criteria`). The syntax is in
//! `docs/mail.md`.

use chrono::{Duration, Local, NaiveDate, TimeZone};

use crate::cache::{Kept, Summary};
use crate::imap::{Role, quote};

/// One part of a filter.
#[derive(Clone, Debug, PartialEq)]
pub enum Term {
    /// A word anywhere: the people, the subject or the text.
    Word(String),
    From(String),
    /// To or Cc.
    To(String),
    Subject(String),
    Attachment,
    Unread,
    Read,
    Starred,
    /// Came before the start of this day.
    Before(NaiveDate),
    /// Came on this day or after.
    After(NaiveDate),
    /// Came more than this many days ago.
    OlderThan(u32),
    /// Came within this many days.
    NewerThan(u32),
    /// Bigger than this many bytes.
    Larger(u64),
    Smaller(u64),
    /// A folder by name or by what it's for (`inbox`, `sent`, `archive`…); `anywhere` is
    /// every folder, Trash and Junk too.
    In(String),
    /// Sorted as a newsletter, a promotion, or either (`sort`).
    Kind(Option<crate::sort::Kind>),
}

/// The keys the search bar suggests as a filter's key is typed, with what each takes.
pub const KEYS: &[(&str, &str)] = &[
    ("from:", "A sender's name or address"),
    ("to:", "Who it went to, Cc too"),
    ("subject:", "Words in the subject"),
    ("has:attachment", "Messages with files attached"),
    ("is:unread", "Unread messages"),
    ("is:read", "Read messages"),
    ("is:starred", "Starred messages"),
    ("is:newsletter", "Newsletters"),
    ("is:promotion", "Promotions"),
    ("is:bulk", "Newsletters and promotions"),
    ("before:", "A date: 2026-05-01"),
    ("after:", "A date: 2026-05-01"),
    ("older_than:", "An age: 30d, 6w, 3m or 1y"),
    ("newer_than:", "An age: 30d, 6w, 3m or 1y"),
    ("larger:", "A size: 500K or 5M"),
    ("smaller:", "A size: 500K or 5M"),
    ("in:", "A folder: inbox, sent, archive or a name"),
];

/// The subject words that make bulk mail on the server a promotion, for `UID SEARCH`.
const SERVER_DEAL_WORDS: &[&str] = &["% off", "sale", "deal", "discount", "coupon", "offer", "free shipping", "last chance"];

/// A search: every term must match.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Filter {
    pub terms: Vec<Term>,
}

/// The words of a query, a quoted phrase (`subject:"year end"`) kept as one.
fn tokens(q: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    for c in q.chars() {
        match c {
            '"' => quoted = !quoted,
            c if c.is_whitespace() && !quoted => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            c => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// A date as `2026-05-01`, `2026/05/01` or `2026-5-1`.
pub fn date(s: &str) -> Option<NaiveDate> {
    let p: Vec<&str> = s.split(['-', '/', '.']).collect();
    if p.len() != 3 {
        return None;
    }
    NaiveDate::from_ymd_opt(p[0].parse().ok()?, p[1].parse().ok()?, p[2].parse().ok()?)
}

/// An age in days: `30d`, `6w`, `3m` (30 days each), `1y` (365), or a plain number of days.
pub fn age(s: &str) -> Option<u32> {
    let s = s.trim().to_ascii_lowercase();
    let (n, unit) = match s.char_indices().find(|(_, c)| !c.is_ascii_digit()) {
        Some((i, _)) => (&s[..i], &s[i..]),
        None => (s.as_str(), "d"),
    };
    let n: u32 = n.parse().ok()?;
    let per = match unit {
        "d" | "day" | "days" => 1,
        "w" | "week" | "weeks" => 7,
        "m" | "month" | "months" => 30,
        "y" | "year" | "years" => 365,
        _ => return None,
    };
    n.checked_mul(per)
}

/// A size in bytes: `500K`, `5M`, `1G` (with or without a B), or plain bytes.
pub fn size(s: &str) -> Option<u64> {
    let s = s.trim().to_ascii_uppercase();
    let s = s.strip_suffix('B').unwrap_or(&s);
    let (n, mul) = match s.chars().last()? {
        'K' => (&s[..s.len() - 1], 1u64 << 10),
        'M' => (&s[..s.len() - 1], 1 << 20),
        'G' => (&s[..s.len() - 1], 1 << 30),
        _ => (s, 1),
    };
    let n: f64 = n.parse().ok()?;
    (n >= 0.0).then_some((n * mul as f64) as u64)
}

/// One word of a query as a term: a filter, or a plain word when it isn't one.
pub fn term(t: &str) -> Term {
    let known = match t.split_once(':') {
        Some((k, v)) if !v.is_empty() => {
            let v = v.to_string();
            match k.to_ascii_lowercase().as_str() {
                "from" => Some(Term::From(v)),
                "to" => Some(Term::To(v)),
                "subject" => Some(Term::Subject(v)),
                "has" if v.eq_ignore_ascii_case("attachment") || v.eq_ignore_ascii_case("attachments") => Some(Term::Attachment),
                "is" => match v.to_ascii_lowercase().as_str() {
                    "unread" => Some(Term::Unread),
                    "read" => Some(Term::Read),
                    "starred" | "flagged" => Some(Term::Starred),
                    "newsletter" | "newsletters" => Some(Term::Kind(Some(crate::sort::Kind::Newsletter))),
                    "promotion" | "promotions" => Some(Term::Kind(Some(crate::sort::Kind::Promotion))),
                    "bulk" => Some(Term::Kind(None)),
                    _ => None,
                },
                "before" => date(&v).map(Term::Before),
                "after" | "since" => date(&v).map(Term::After),
                "older_than" => age(&v).map(Term::OlderThan),
                "newer_than" => age(&v).map(Term::NewerThan),
                "larger" => size(&v).map(Term::Larger),
                "smaller" => size(&v).map(Term::Smaller),
                "in" => Some(Term::In(v)),
                _ => None,
            }
        }
        _ => None,
    };
    known.unwrap_or_else(|| Term::Word(t.to_string()))
}

/// A query's words (a quoted phrase as one), each with its term.
pub fn split(q: &str) -> Vec<(String, Term)> {
    // A key still being typed (`is:`) isn't searched for until it has its value.
    let typing = |t: &str| t.ends_with(':') && KEYS.iter().any(|(k, _)| k.starts_with(&t.to_lowercase()));
    tokens(q).into_iter().filter(|t| !typing(t)).map(|t| (t.clone(), term(&t))).collect()
}

/// Words back into a query, quoting a value with a space in it.
pub fn join(words: &[String]) -> String {
    words
        .iter()
        .map(|w| match w.split_once(':') {
            Some((k, v)) if v.contains(char::is_whitespace) => format!("{k}:\"{v}\""),
            _ if w.contains(char::is_whitespace) => format!("\"{w}\""),
            _ => w.clone(),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

impl Term {
    /// The term as a chip under the search bar says it.
    pub fn label(&self) -> String {
        let bytes = |n: u64| if n >= 1 << 20 { format!("{:.0} MB", n as f64 / (1u64 << 20) as f64) } else { format!("{:.0} KB", n as f64 / 1024.0) };
        let days = |n: u32| if n == 1 { "1 day".to_string() } else { format!("{n} days") };
        match self {
            Term::Word(w) => w.clone(),
            Term::From(v) => format!("From {v}"),
            Term::To(v) => format!("To {v}"),
            Term::Subject(v) => format!("Subject: {v}"),
            Term::Attachment => "Has attachments".into(),
            Term::Unread => "Unread".into(),
            Term::Read => "Read".into(),
            Term::Starred => "Starred".into(),
            Term::Before(d) => format!("Before {}", d.format("%b %-d, %Y")),
            Term::After(d) => format!("Since {}", d.format("%b %-d, %Y")),
            Term::OlderThan(n) => format!("Older than {}", days(*n)),
            Term::NewerThan(n) => format!("Newer than {}", days(*n)),
            Term::Larger(n) => format!("Larger than {}", bytes(*n)),
            Term::Smaller(n) => format!("Smaller than {}", bytes(*n)),
            Term::In(f) => format!("In {f}"),
            Term::Kind(Some(k)) => format!("{}s", k.label()),
            Term::Kind(None) => "Newsletters and promotions".into(),
        }
    }
}

impl Filter {
    /// What's typed, read as a filter. A key it doesn't know, or a value it can't read, is
    /// searched for as words.
    pub fn parse(q: &str) -> Filter {
        Filter { terms: split(q).into_iter().map(|(_, t)| t).collect() }
    }

    pub fn is_empty(&self) -> bool {
        self.terms.is_empty()
    }

    /// Whether it has keys besides plain words.
    pub fn has_keys(&self) -> bool {
        self.terms.iter().any(|t| !matches!(t, Term::Word(_)))
    }

    /// The folders it looks in, by their place in `folders`: those named with `in:`, else
    /// every folder but the Trash and Junk (as other mail apps search).
    pub fn scope(&self, folders: &[Kept]) -> Vec<usize> {
        let named: Vec<&str> = self.terms.iter().filter_map(|t| if let Term::In(f) = t { Some(f.as_str()) } else { None }).collect();
        let shown = |k: &Kept| k.folder.selectable() && !matches!(k.folder.role, Role::All | Role::Flagged);
        (0..folders.len())
            .filter(|&i| {
                let k = &folders[i];
                if named.is_empty() {
                    return shown(k) && !matches!(k.folder.role, Role::Trash | Role::Junk);
                }
                named.iter().any(|n| n.eq_ignore_ascii_case("anywhere") && shown(k) || in_folder(n, k))
            })
            .collect()
    }

    /// Whether a message matches. `text` gives its text, read only when a word isn't found in
    /// its people, subject or first words. `is:newsletter` goes by its headers alone.
    pub fn matches(&self, m: &Summary, text: &mut dyn FnMut() -> String, today: NaiveDate) -> bool {
        let headers = crate::sort::Sorter::default();
        self.matches_with(m, text, today, &|m| headers.kind(m))
    }

    /// Whether a message matches, sorted by `kind` (an account's `sort::Sorter`).
    pub fn matches_with(&self, m: &Summary, text: &mut dyn FnMut() -> String, today: NaiveDate, kind: &dyn Fn(&Summary) -> crate::sort::Kind) -> bool {
        let has = |hay: &str, needle: &str| hay.to_lowercase().contains(&needle.to_lowercase());
        let people = |l: &[crate::Addr]| l.iter().map(|a| format!("{} {}", a.name, a.email)).collect::<Vec<_>>().join(" ");
        let day = Local.timestamp_opt(m.date, 0).single().map(|d| d.date_naive()).unwrap_or_default();
        let mut body: Option<String> = None;
        self.terms.iter().all(|t| match t {
            Term::Word(w) => {
                let head = format!("{} {} {} {} {}", people(&m.from), people(&m.to), people(&m.cc), m.subject, m.preview);
                has(&head, w) || has(body.get_or_insert_with(&mut *text), w)
            }
            Term::From(v) => has(&people(&m.from), v),
            Term::To(v) => has(&people(&m.to), v) || has(&people(&m.cc), v),
            Term::Subject(v) => has(&m.subject, v),
            Term::Attachment => m.attachments,
            Term::Unread => !m.seen(),
            Term::Read => m.seen(),
            Term::Starred => m.flagged(),
            Term::Before(d) => day < *d,
            Term::After(d) => day >= *d,
            Term::OlderThan(n) => day < today - Duration::days(*n as i64),
            Term::NewerThan(n) => day >= today - Duration::days(*n as i64),
            Term::Larger(n) => m.size as u64 > *n,
            Term::Smaller(n) => (m.size as u64) < *n,
            Term::In(_) => true,
            Term::Kind(want) => {
                let k = kind(m);
                want.map_or(k.bulk(), |w| k == w)
            }
        })
    }

    /// The filter as IMAP SEARCH criteria for `UID SEARCH` (`in:` picks the folders and isn't
    /// part of it). Dates are the day the server got the message. With no other term, `ALL`.
    pub fn criteria(&self, today: NaiveDate) -> String {
        let day = |d: NaiveDate| d.format("%-d-%b-%Y").to_string();
        let mut parts: Vec<String> = Vec::new();
        for t in &self.terms {
            parts.push(match t {
                Term::Word(w) => format!("TEXT {}", quote(w)),
                Term::From(v) => format!("FROM {}", quote(v)),
                Term::To(v) => format!("OR TO {} CC {}", quote(v), quote(v)),
                Term::Subject(v) => format!("SUBJECT {}", quote(v)),
                // IMAP has no key for attachments: messages in parts that are more than text.
                Term::Attachment => "OR HEADER Content-Type \"multipart/mixed\" HEADER Content-Disposition \"attachment\"".into(),
                Term::Unread => "UNSEEN".into(),
                Term::Read => "SEEN".into(),
                Term::Starred => "FLAGGED".into(),
                Term::Before(d) => format!("BEFORE {}", day(*d)),
                Term::After(d) => format!("SINCE {}", day(*d)),
                Term::OlderThan(n) => format!("BEFORE {}", day(today - Duration::days(*n as i64))),
                Term::NewerThan(n) => format!("SINCE {}", day(today - Duration::days(*n as i64))),
                Term::Larger(n) => format!("LARGER {n}"),
                Term::Smaller(n) => format!("SMALLER {n}"),
                Term::In(_) => continue,
                // The server can't know whom this account writes to: the headers, and the words
                // a promotion's subject has.
                Term::Kind(k) => {
                    let bulk = "OR HEADER List-Unsubscribe \"\" OR HEADER List-Id \"\" HEADER Precedence \"bulk\"";
                    let deals = SERVER_DEAL_WORDS[1..].iter().fold(format!("SUBJECT {}", quote(SERVER_DEAL_WORDS[0])), |acc, w| format!("OR SUBJECT {} {acc}", quote(w)));
                    match k {
                        None => bulk.to_string(),
                        Some(crate::sort::Kind::Promotion) => format!("{bulk} {deals}"),
                        Some(_) => format!("{bulk} NOT {deals}"),
                    }
                }
            });
        }
        let joined = if parts.is_empty() { "ALL".to_string() } else { parts.join(" ") };
        if joined.is_ascii() { joined } else { format!("CHARSET UTF-8 {joined}") }
    }
}

/// Whether `in:NAME` names this folder: its role (`inbox`, `sent`, `drafts`, `archive`,
/// `trash`, `junk` or `spam`), its name, or its name as shown, in any case.
pub fn in_folder(name: &str, k: &Kept) -> bool {
    let n = name.to_lowercase();
    let role = match n.as_str() {
        "inbox" => Some(Role::Inbox),
        "sent" => Some(Role::Sent),
        "drafts" => Some(Role::Drafts),
        "archive" => Some(Role::Archive),
        "trash" | "bin" => Some(Role::Trash),
        "junk" | "spam" => Some(Role::Junk),
        _ => None,
    };
    role.is_some_and(|r| k.folder.role == r) || k.folder.name.to_lowercase() == n || k.folder.shown().to_lowercase() == n
}

/// The filter key being typed at the end of `q`: where its word starts, and what's typed of
/// it. None when the last word is done (a space after it) or already has its value.
pub fn typing_key(q: &str) -> Option<(usize, &str)> {
    if q.ends_with(char::is_whitespace) {
        return None;
    }
    let start = q.rfind(char::is_whitespace).map_or(0, |i| i + 1);
    let word = &q[start..];
    if word.is_empty() || word.starts_with('"') {
        return None;
    }
    match word.split_once(':') {
        Some((_, v)) if !v.is_empty() => None,
        _ => Some((start, word)),
    }
}

/// The keys that start with what's typed, for the suggestions under the search bar.
pub fn keys_for(typed: &str) -> Vec<(&'static str, &'static str)> {
    let t = typed.to_lowercase();
    KEYS.iter().copied().filter(|(k, _)| k.starts_with(&t) && *k != t).collect()
}

/// The value of a `from:` or `to:` being typed at the end of `q`: where the value starts, and
/// what's typed of it.
pub fn typing_person(q: &str) -> Option<(usize, &str)> {
    let start = q.rfind(char::is_whitespace).map_or(0, |i| i + 1);
    let word = &q[start..];
    let (k, v) = word.split_once(':')?;
    (k.eq_ignore_ascii_case("from") || k.eq_ignore_ascii_case("to")).then_some((start + k.len() + 1, v))
}

/// Today, where the computer is.
pub fn today() -> NaiveDate {
    Local::now().date_naive()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::imap::Folder;

    fn d(s: &str) -> NaiveDate {
        date(s).unwrap()
    }

    #[test]
    fn keys_values_and_words() {
        let f = Filter::parse("from:news@x.org  subject:\"year end\" has:attachment is:UNREAD report older_than:30d in:inbox");
        assert_eq!(f.terms, vec![Term::From("news@x.org".into()), Term::Subject("year end".into()), Term::Attachment, Term::Unread, Term::Word("report".into()), Term::OlderThan(30), Term::In("inbox".into())]);
        assert!(f.has_keys());
        assert!(!Filter::parse("lunch friday").has_keys());
        assert_eq!(Filter::parse("lunch is: from:").terms, vec![Term::Word("lunch".into())]);
    }

    #[test]
    fn chips_and_taking_one_away() {
        let parts = split("from:sam subject:\"year end\" older_than:30d larger:5M lunch");
        let labels: Vec<String> = parts.iter().map(|p| p.1.label()).collect();
        assert_eq!(labels, ["From sam", "Subject: year end", "Older than 30 days", "Larger than 5 MB", "lunch"]);
        let rest: Vec<String> = parts.iter().filter(|p| !matches!(p.1, Term::OlderThan(_))).map(|p| p.0.clone()).collect();
        assert_eq!(join(&rest), "from:sam subject:\"year end\" larger:5M lunch");
        assert_eq!(Filter::parse(&join(&rest)).terms.len(), 4);
    }

    #[test]
    fn values_it_cant_read_are_words() {
        let f = Filter::parse("before:soon is:happy color: http://example.org");
        assert_eq!(f.terms, vec![Term::Word("before:soon".into()), Term::Word("is:happy".into()), Term::Word("color:".into()), Term::Word("http://example.org".into())]);
    }

    #[test]
    fn dates_ages_and_sizes() {
        assert_eq!(date("2026-5-1"), Some(d("2026-05-01")));
        assert_eq!(date("2026/05/01"), Some(d("2026-05-01")));
        assert_eq!(date("2026-13-01"), None);
        assert_eq!(age("30d"), Some(30));
        assert_eq!(age("6w"), Some(42));
        assert_eq!(age("3m"), Some(90));
        assert_eq!(age("1y"), Some(365));
        assert_eq!(age("12"), Some(12));
        assert_eq!(age("3x"), None);
        assert_eq!(size("500K"), Some(512_000));
        assert_eq!(size("5MB"), Some(5 << 20));
        assert_eq!(size("1.5m"), Some(1_572_864));
        assert_eq!(size("2048"), Some(2048));
        assert_eq!(size("big"), None);
    }

    #[test]
    fn imap_search_from_a_filter() {
        let today = d("2026-12-09");
        let f = Filter::parse("from:newsletter@x.org older_than:30d");
        assert_eq!(f.criteria(today), "FROM \"newsletter@x.org\" BEFORE 9-Nov-2026");
        let f = Filter::parse("to:sam is:unread is:starred larger:1M after:2026-01-02 before:2026-02-01 newer_than:1y smaller:10K");
        assert_eq!(f.criteria(today), "OR TO \"sam\" CC \"sam\" UNSEEN FLAGGED LARGER 1048576 SINCE 2-Jan-2026 BEFORE 1-Feb-2026 SINCE 9-Dec-2025 SMALLER 10240");
        assert_eq!(Filter::parse("in:archive").criteria(today), "ALL");
        assert_eq!(Filter::parse("has:attachment").criteria(today), "OR HEADER Content-Type \"multipart/mixed\" HEADER Content-Disposition \"attachment\"");
        assert_eq!(Filter::parse("café").criteria(today), "CHARSET UTF-8 TEXT \"café\"");
    }

    fn msg(from: &str, subject: &str, date: &str, flags: &[&str], size: u32) -> Summary {
        let at = Local.from_local_datetime(&d(date).and_hms_opt(12, 0, 0).unwrap()).unwrap().timestamp();
        Summary { uid: 1, from: vec![crate::Addr::new("News", from)], subject: subject.into(), date: at, flags: flags.iter().map(|f| f.to_string()).collect(), size, preview: "first words".into(), ..Default::default() }
    }

    #[test]
    fn matching_what_is_kept_here() {
        let today = d("2026-12-09");
        let old = msg("newsletter@x.org", "December deals", "2026-10-01", &["\\Seen"], 2_000_000);
        let new = msg("sam@example.org", "Lunch", "2026-12-08", &["\\Flagged"], 4_000);
        let none = &mut || String::new();
        let m = |q: &str, s: &Summary| Filter::parse(q).matches(s, &mut || "the body has a kayak".into(), today);
        assert!(m("from:NEWSLETTER older_than:30d", &old));
        assert!(!m("from:newsletter older_than:30d", &new));
        assert!(m("is:read larger:1M", &old) && !m("is:unread", &old));
        assert!(m("is:starred newer_than:7d is:unread", &new));
        assert!(m("before:2026-10-02 after:2026-10-01", &old) && !m("after:2026-10-02", &old));
        assert!(m("deals", &old) && m("first", &old) && m("kayak", &old));
        assert!(!Filter::parse("kayak").matches(&old, none, today));
        assert!(m("subject:\"december deals\"", &old) && !m("subject:lunch", &old));
        assert!(!m("has:attachment", &old));
    }

    #[test]
    fn newsletters_and_promotions() {
        use crate::sort::{self, Kind};
        let today = d("2026-12-09");
        assert_eq!(Filter::parse("is:newsletter").terms, [Term::Kind(Some(Kind::Newsletter))]);
        assert_eq!(Filter::parse("is:promotions").terms, [Term::Kind(Some(Kind::Promotion))]);
        assert_eq!(Filter::parse("is:bulk").terms, [Term::Kind(None)]);
        assert_eq!(Term::Kind(Some(Kind::Newsletter)).label(), "Newsletters");
        let mut deals = msg("deals@pine.example", "Winter sale", "2026-12-01", &[], 4_000);
        deals.signs = sort::READ | sort::UNSUBSCRIBE | sort::CAMPAIGN;
        let mut weekly = msg("newsletter@weekly.example", "Issue 42", "2026-12-01", &[], 4_000);
        weekly.signs = sort::READ | sort::UNSUBSCRIBE | sort::LIST;
        let sam = msg("sam@example.org", "Lunch", "2026-12-08", &[], 4_000);
        let m = |q: &str, s: &Summary| Filter::parse(q).matches(s, &mut String::new, today);
        assert!(m("is:promotion", &deals) && !m("is:newsletter", &deals) && m("is:bulk", &deals));
        assert!(m("is:newsletter", &weekly) && !m("is:promotion", &weekly));
        assert!(!m("is:bulk", &sam));
        // An account's sorter decides: a sender put in the inbox isn't bulk.
        let mut s = sort::Sorter::default();
        s.rules.set("newsletter@weekly.example", Some(sort::Place::Inbox));
        assert!(!Filter::parse("is:bulk").matches_with(&weekly, &mut String::new, today, &|m| s.kind(m)));
        let bulk = "OR HEADER List-Unsubscribe \"\" OR HEADER List-Id \"\" HEADER Precedence \"bulk\"";
        assert_eq!(Filter::parse("is:bulk from:x@y.example").criteria(today), format!("{bulk} FROM \"x@y.example\""));
        let promo = Filter::parse("is:promotion").criteria(today);
        assert!(promo.starts_with(&format!("{bulk} OR SUBJECT \"last chance\"")) && promo.ends_with("SUBJECT \"% off\""), "{promo}");
        assert!(Filter::parse("is:newsletter").criteria(today).starts_with(&format!("{bulk} NOT OR SUBJECT")));
    }

    #[test]
    fn folders_searched() {
        let k = |name: &str, role: Role| Kept { folder: Folder { name: name.into(), role, ..Default::default() }, ..Default::default() };
        let folders = vec![k("INBOX", Role::Inbox), k("Archive", Role::Archive), k("Trash", Role::Trash), k("Junk", Role::Junk), k("Receipts", Role::Other)];
        assert_eq!(Filter::parse("lunch").scope(&folders), vec![0, 1, 4]);
        assert_eq!(Filter::parse("in:inbox").scope(&folders), vec![0]);
        assert_eq!(Filter::parse("in:spam in:receipts").scope(&folders), vec![3, 4]);
        assert_eq!(Filter::parse("in:anywhere").scope(&folders), vec![0, 1, 2, 3, 4]);
    }

    #[test]
    fn suggesting_keys_as_they_are_typed() {
        assert_eq!(typing_key("report fr"), Some((7, "fr")));
        assert_eq!(typing_key("report "), None);
        assert_eq!(typing_key("from:sam"), None);
        assert_eq!(typing_key("is:"), Some((0, "is:")));
        let keys: Vec<&str> = keys_for("is:").into_iter().map(|k| k.0).collect();
        assert_eq!(keys, vec!["is:unread", "is:read", "is:starred", "is:newsletter", "is:promotion", "is:bulk"]);
        assert_eq!(keys_for("o").into_iter().map(|k| k.0).collect::<Vec<_>>(), vec!["older_than:"]);
        assert_eq!(typing_person("older_than:30d from:sa"), Some((20, "sa")));
        assert_eq!(typing_person("subject:x"), None);
    }
}
