//! Templates: plain notes in a folder of the vault (`Templates/` unless Preferences says
//! otherwise) that new notes, daily notes and the open note's text are made from. Their
//! placeholders are the ones Obsidian's core Templates plugin reads, so a vault's templates
//! work in both apps: `{{date}}`, `{{time}}`, `{{title}}`, `{{date:FORMAT}}` and
//! `{{time:FORMAT}}` (Moment.js formats, like `YYYY-MM-DD`). Notes adds `{{cursor}}`, where the
//! caret goes, and any property of the note the template lands in: `{{NAME}}`, or
//! `{{prop:NAME}}` for a property whose name is also a built-in.

use std::path::Path;

use chrono::{Datelike, NaiveDateTime, Timelike};

use crate::vault::{self, Frontmatter, Value};

/// The folder templates are in when Preferences doesn't name another.
pub const FOLDER: &str = "Templates";

/// Where the caret goes.
pub const CURSOR: &str = "cursor";

/// A note's path inside the vault (`Templates/Meeting.md`) is a template's.
pub fn is_template(rel: &str, folder: &str) -> bool {
    let f = folder.trim_matches('/');
    !f.is_empty() && rel.len() > f.len() + 1 && rel.starts_with(f) && rel.as_bytes()[f.len()] == b'/'
}

/// A template's name: its file's name, with the folders under the templates folder
/// (`Work/Meeting`).
pub fn name(rel: &str, folder: &str) -> String {
    let f = folder.trim_matches('/');
    let r = rel.strip_prefix(f).and_then(|r| r.strip_prefix('/')).unwrap_or(rel);
    r.trim_end_matches(".md").trim_end_matches(".markdown").to_string()
}

/// What placeholders are filled with.
pub struct Fill<'a> {
    pub now: NaiveDateTime,
    /// `{{title}}`.
    pub title: &'a str,
    /// The properties `{{NAME}}` and `{{prop:NAME}}` read.
    pub props: Option<&'a Frontmatter>,
}

/// `text` with its placeholders filled, and where the first `{{cursor}}` was (a byte in the
/// text returned). Every `{{cursor}}` is taken out.
pub fn expand(text: &str, f: &Fill) -> (String, Option<usize>) {
    let mut out = String::with_capacity(text.len());
    let mut caret = None;
    let mut rest = text;
    while let Some(open) = rest.find("{{") {
        let after = &rest[open + 2..];
        // A placeholder stays on one line and holds no other `{{`.
        let Some(close) = after.find("}}").filter(|&c| !after[..c].contains(['\n', '{'])) else {
            out.push_str(&rest[..open + 1]);
            rest = &rest[open + 1..];
            continue;
        };
        out.push_str(&rest[..open]);
        let inner = &after[..close];
        match fill(inner, f) {
            Some(Filled::Text(t)) => out.push_str(&t),
            Some(Filled::Cursor) => {
                caret.get_or_insert(out.len());
            }
            None => out.push_str(&rest[open..open + 4 + close]),
        }
        rest = &after[close + 2..];
    }
    out.push_str(rest);
    (out, caret)
}

enum Filled {
    Text(String),
    Cursor,
}

fn fill(inner: &str, f: &Fill) -> Option<Filled> {
    let name = inner.trim();
    if name.is_empty() {
        return None;
    }
    let text = |s: String| Some(Filled::Text(s));
    match name {
        "date" => return text(moment(f.now, "YYYY-MM-DD")),
        "time" => return text(moment(f.now, "HH:mm")),
        "title" => return text(f.title.to_string()),
        CURSOR => return Some(Filled::Cursor),
        _ => {}
    }
    // The format keeps its own spaces (`{{date:D MMMM YYYY}}`).
    if let Some(fmt) = inner.trim_start().strip_prefix("date:") {
        return text(moment(f.now, fmt));
    }
    if let Some(fmt) = inner.trim_start().strip_prefix("time:") {
        return text(moment(f.now, fmt));
    }
    let key = name.strip_prefix("prop:").map(str::trim).unwrap_or(name);
    text(f.props.and_then(|p| p.get(key)).map(property).unwrap_or_default())
}

/// A property's value as it goes into a note: as written, lists joined with commas.
fn property(v: &Value) -> String {
    match v {
        Value::List(l) => l.join(", "),
        v => v.as_text(),
    }
}

/// A date and time in a Moment.js format (the one Obsidian's templates use): `YYYY-MM-DD`,
/// `dddd D MMMM`, `HH:mm`, with `[text]` kept as it is.
pub fn moment(t: NaiveDateTime, fmt: &str) -> String {
    const TOKENS: [&str; 30] = ["YYYY", "YY", "MMMM", "MMM", "MM", "M", "DDDD", "DDD", "Do", "DD", "D", "dddd", "ddd", "dd", "d", "HH", "H", "hh", "h", "mm", "m", "ss", "s", "A", "a", "WW", "W", "GGGG", "Q", "X"];
    let mut out = String::new();
    let mut rest = fmt;
    while let Some(c) = rest.chars().next() {
        if c == '[' {
            let end = rest.find(']').unwrap_or(rest.len());
            out.push_str(&rest[1..end]);
            rest = rest.get(end + 1..).unwrap_or("");
            continue;
        }
        let Some(tok) = TOKENS.iter().find(|t| rest.starts_with(**t)) else {
            out.push(c);
            rest = &rest[c.len_utf8()..];
            continue;
        };
        let f = |s: &str| t.format(s).to_string();
        out.push_str(&match *tok {
            "YYYY" => f("%Y"),
            "YY" => f("%y"),
            "MMMM" => f("%B"),
            "MMM" => f("%b"),
            "MM" => f("%m"),
            "M" => t.month().to_string(),
            "DDDD" => f("%j"),
            "DDD" => t.ordinal().to_string(),
            "Do" => ordinal(t.day()),
            "DD" => f("%d"),
            "D" => t.day().to_string(),
            "dddd" => f("%A"),
            "ddd" => f("%a"),
            "dd" => f("%a").chars().take(2).collect(),
            "d" => t.weekday().num_days_from_sunday().to_string(),
            "HH" => f("%H"),
            "H" => t.hour().to_string(),
            "hh" => f("%I"),
            "h" => f("%-I"),
            "mm" => f("%M"),
            "m" => t.minute().to_string(),
            "ss" => f("%S"),
            "s" => t.second().to_string(),
            "A" => f("%p"),
            "a" => f("%P"),
            "WW" => f("%V"),
            "W" => t.iso_week().week().to_string(),
            "GGGG" => f("%G"),
            "Q" => t.month().div_ceil(3).to_string(),
            _ => t.and_utc().timestamp().to_string(),
        });
        rest = &rest[tok.len()..];
    }
    out
}

fn ordinal(n: u32) -> String {
    let suffix = match (n % 10, n % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{n}{suffix}")
}

/// A note made from a template.
#[derive(Debug, PartialEq)]
pub struct Made {
    /// The whole file.
    pub text: String,
    /// Where the caret goes, a byte in the body (the text after the frontmatter).
    pub caret: Option<usize>,
}

/// The note `template` makes, called `title`. Its frontmatter is the template's as written
/// (placeholders filled), with `add`'s fields after it where the template has none of that
/// name, and a `title` changed to `set_title` when given. The body's placeholders read the
/// properties of that frontmatter.
pub fn make(template: &str, title: &str, now: NaiveDateTime, add: &Frontmatter, set_title: bool) -> Made {
    let (tfm, body) = vault::split(template);
    let head = &template[..template.len() - body.len()];
    // The title line holds the title made from it, written so YAML reads it back.
    let head = match (&tfm, set_title) {
        (Some(t), true) if t.get("title").is_some() => {
            let mut t = t.clone();
            t.set("title", Value::Text(title.to_string()));
            vault::rejoin(head, Some(&t), "")
        }
        _ => head.to_string(),
    };
    let (head, _) = expand(&head, &Fill { now, title, props: tfm.as_ref() });
    let (fm, _) = vault::split(&head);
    let mut merged = fm.clone().unwrap_or_default();
    for (k, v) in &add.fields {
        if merged.get(k).is_none() {
            merged.set(k, v.clone());
        }
    }
    let head = if merged.fields.is_empty() && fm.is_none() {
        String::new()
    } else if fm.is_some() {
        vault::rejoin(&head, Some(&merged), "")
    } else {
        vault::join(Some(&merged), "")
    };
    let (body, caret) = expand(body, &Fill { now, title, props: Some(&merged) });
    let body = if body.is_empty() { "\n".to_string() } else { body };
    Made { text: format!("{head}{body}"), caret }
}

/// A new note's title from its template: the template's `title` property (a pattern like
/// `Meeting {{date}}`, where `{{title}}` is the template's name), else the template's name and
/// the date.
pub fn title_for(template: &str, name: &str, now: NaiveDateTime) -> String {
    let (fm, _) = vault::split(template);
    let pattern = fm.as_ref().and_then(|f| f.get("title")).map(Value::as_text).filter(|t| !t.trim().is_empty()).unwrap_or_else(|| "{{title}} {{date}}".to_string());
    let leaf = name.rsplit('/').next().unwrap_or(name);
    let (t, _) = expand(&pattern, &Fill { now, title: leaf, props: fm.as_ref() });
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    if t.is_empty() { leaf.to_string() } else { t }
}

/// A new note from a template in `dir`: its file (named from the title, with a number when
/// that name is taken), its title and where the caret goes.
pub fn create(dir: &Path, template: &str, name: &str, now: NaiveDateTime) -> std::io::Result<(std::path::PathBuf, Option<usize>)> {
    std::fs::create_dir_all(dir)?;
    let title = title_for(template, name, now);
    let path = vault::note_file(dir, &title);
    let mut add = Frontmatter::default();
    add.set("title", Value::Text(title.clone()));
    add.set("created", Value::Text(now.format("%Y-%m-%d %H:%M").to_string())); // check-app: allow (ISO 8601, as the files and their names have it)
    add.set("tags", Value::List(Vec::new()));
    let made = make(template, &title, now, &add, true);
    write_new(&path, &made.text)?;
    Ok((path, made.caret))
}

/// Writes a new note, never over one that's there.
pub fn write_new(path: &Path, text: &str) -> std::io::Result<()> {
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new().write(true).create_new(true).open(path)?;
    f.write_all(text.as_bytes())
}

/// What inserting a template into a note adds: its body (placeholders filled from the note's
/// properties and title) with where the caret goes in it, and the note's frontmatter with the
/// template's properties it didn't have (tags and lists gain the template's items).
pub fn insert(template: &str, note: Option<&Frontmatter>, title: &str, now: NaiveDateTime) -> (String, Option<usize>, Option<Frontmatter>) {
    let (tfm, body) = vault::split(template);
    let head = &template[..template.len() - body.len()];
    let fm = match tfm {
        None => note.cloned(),
        Some(_) => {
            let (head, _) = expand(head, &Fill { now, title, props: note });
            let mut fm = note.cloned().unwrap_or_default();
            for (k, v) in vault::split(&head).0.unwrap_or_default().fields {
                match (fm.get(&k).cloned(), v) {
                    (None, v) => fm.set(&k, v),
                    (Some(Value::List(mut have)), Value::List(more)) => {
                        let before = have.len();
                        for x in more {
                            if !have.iter().any(|h| h.eq_ignore_ascii_case(&x)) {
                                have.push(x);
                            }
                        }
                        if have.len() != before {
                            fm.set(&k, Value::List(have));
                        }
                    }
                    _ => {}
                }
            }
            Some(fm)
        }
    };
    let (body, caret) = expand(body, &Fill { now, title, props: fm.as_ref() });
    (body, caret, fm)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(s: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M").unwrap()
    }

    fn props(yaml: &str) -> Frontmatter {
        vault::split(&format!("---\n{yaml}---\n")).0.unwrap()
    }

    #[test]
    fn placeholders_obsidian_reads() {
        let now = at("2026-12-03 09:05");
        let f = Fill { now, title: "Standup", props: None };
        let (t, c) = expand("# {{title}}\n{{date}} at {{time}}\n{{date:dddd, MMMM Do YYYY}} {{time:h:mm A}} {{ date:[week] W }}", &f);
        assert_eq!(t, "# Standup\n2026-12-03 at 09:05\nThursday, December 3rd 2026 9:05 AM week 49 ");
        assert_eq!(c, None);
        assert_eq!(moment(now, "YY/M/D DDDD Q d dd"), "26/12/3 337 4 4 Th");
        assert_eq!(moment(at("2026-12-11 21:00"), "Do hh a"), "11th 09 pm");
    }

    #[test]
    fn the_cursor_marks_the_caret() {
        let f = Fill { now: at("2026-12-03 09:05"), title: "Ä", props: None };
        let (t, c) = expand("## {{title}}\n- {{cursor}}\n{{cursor}}", &f);
        assert_eq!(t, "## Ä\n- \n");
        assert_eq!(c, Some("## Ä\n- ".len()));
    }

    #[test]
    fn properties_fill_in() {
        let p = props("project: \"[[Rivet]]\"\ntags: [work, plans]\ndate: 2027-01-01\nempty:\nnested:\n  a: 1\n");
        let f = Fill { now: at("2026-12-03 09:05"), title: "T", props: Some(&p) };
        let (t, _) = expand("{{project}} | {{tags}} | {{missing}} | {{empty}} | {{date}} | {{prop:date}} | {{ prop: project }} | {{nested}}", &f);
        assert_eq!(t, "[[Rivet]] | work, plans |  |  | 2026-12-03 | 2027-01-01 | [[Rivet]] | a: 1");
    }

    #[test]
    fn what_isnt_a_placeholder_stays() {
        let f = Fill { now: at("2026-12-03 09:05"), title: "T", props: None };
        for s in ["{{", "}}", "{{}}", "{{ }}", "a {{b\nc}} d", "{{{title}}}", "`{x}` {{ title", "é{{"] {
            let (t, _) = expand(s, &f);
            let want = match s {
                "{{{title}}}" => "{T}".to_string(),
                _ => s.to_string(),
            };
            assert_eq!(t, want, "{s}");
        }
    }

    #[test]
    fn templates_folder() {
        assert!(is_template("Templates/Meeting.md", "Templates"));
        assert!(is_template("Templates/Work/Meeting.md", "/Templates/"));
        assert!(!is_template("Templates.md", "Templates"));
        assert!(!is_template("TemplatesOld/Meeting.md", "Templates"));
        assert!(!is_template("Meeting.md", ""));
        assert_eq!(name("Templates/Work/Meeting.md", "Templates"), "Work/Meeting");
    }

    #[test]
    fn a_daily_note_from_a_template() {
        let now = at("2026-12-03 07:30");
        let template = "---\n# kept as written\ntags: [daily, journal]\nmood:\nweekday: {{date:dddd}}\n---\n# {{date:dddd D MMMM}}\n\n- {{cursor}}\n  - [ ] Plan {{title}}\n";
        let mut add = Frontmatter::default();
        add.set("created", Value::Text("2026-12-03 07:30".into()));
        add.set("tags", Value::List(vec!["daily".into()]));
        let m = make(template, "2026-12-03", now, &add, false);
        assert_eq!(m.text, "---\n# kept as written\ntags: [daily, journal]\nmood:\nweekday: Thursday\ncreated: 2026-12-03 07:30\n---\n# Thursday 3 December\n\n- \n  - [ ] Plan 2026-12-03\n");
        let body = vault::split(&m.text).1;
        assert_eq!(&body[..m.caret.unwrap()], "# Thursday 3 December\n\n- ");
        // Without frontmatter of its own, the note gets the fields Notes adds.
        let m = make("{{date:YYYY}}", "2026-12-03", now, &add, false);
        assert_eq!(m.text, "---\ncreated: 2026-12-03 07:30\ntags: [daily]\n---\n2026");
    }

    #[test]
    fn body_reads_the_merged_properties() {
        let now = at("2026-12-03 09:05");
        let template = "---\ntitle: \"{{title}}: {{date}}\"\nproject: \"[[Rivet]]\"\n---\nFor {{project}}, made {{created}} as {{title}}.\n";
        let mut add = Frontmatter::default();
        add.set("created", Value::Text("2026-12-03 09:05".into()));
        let m = make(template, "Meeting: 2026-12-03", now, &add, true);
        assert_eq!(m.text, "---\ntitle: \"Meeting: 2026-12-03\"\nproject: \"[[Rivet]]\"\ncreated: 2026-12-03 09:05\n---\nFor [[Rivet]], made 2026-12-03 09:05 as Meeting: 2026-12-03.\n");
    }

    #[test]
    fn new_from_template_names_and_collisions() {
        let now = at("2026-12-03 09:05");
        assert_eq!(title_for("---\ntitle: \"{{title}} {{date:YYYY-MM-DD}}\"\n---\n", "Work/Meeting", now), "Meeting 2026-12-03");
        assert_eq!(title_for("No frontmatter", "Idea", now), "Idea 2026-12-03");
        assert_eq!(title_for("---\ntitle: Weekly review\n---\n", "Review", now), "Weekly review");
        assert_eq!(title_for("---\ntitle: \"{{missing}}\"\n---\n", "Review", now), "Review");

        let dir = std::env::temp_dir().join(format!("rivet-notes-templates-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let t = "---\ntitle: \"Plans: {{date}}\"\ntags: [plans]\n---\nGoal: {{cursor}}\n";
        let (a, ca) = create(&dir, t, "Plans", now).unwrap();
        let (b, _) = create(&dir, t, "Plans", now).unwrap();
        assert_eq!(a.file_name().unwrap(), "Plans 2026-12-03.md");
        assert_eq!(b.file_name().unwrap(), "Plans 2026-12-03 2.md");
        let text = std::fs::read_to_string(&a).unwrap();
        assert_eq!(text, "---\ntitle: \"Plans: 2026-12-03\"\ntags: [plans]\ncreated: 2026-12-03 09:05\n---\nGoal: \n");
        assert_eq!(&vault::split(&text).1[..ca.unwrap()], "Goal: ");
        let (c, _) = create(&dir, "Just text", "Scratch", now).unwrap();
        assert_eq!(std::fs::read_to_string(&c).unwrap(), "---\ntitle: Scratch 2026-12-03\ncreated: 2026-12-03 09:05\ntags: []\n---\nJust text");
        assert!(write_new(&a, "x").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn inserting_merges_properties() {
        let now = at("2026-12-03 09:05");
        let read = "---\n# kept as written\ntitle: Kickoff\ntags: [work]\nowner: Sam\n---\nText\n";
        let note = vault::split(read).0.unwrap();
        let template = "---\ntags: [meeting, Work]\nowner: Alex\nstatus: draft\n---\n## Notes for {{title}} ({{owner}}, {{status}})\n{{cursor}}";
        let (body, caret, fm) = insert(template, Some(&note), "Kickoff", now);
        assert_eq!(body, "## Notes for Kickoff (Sam, draft)\n");
        assert_eq!(caret, Some(body.len()));
        let fm = fm.unwrap();
        assert_eq!(fm.to_yaml(), "title: Kickoff\ntags: [work, meeting]\nowner: Sam\nstatus: draft\n");
        // Written back over the note as read, only the changed and added lines are new.
        assert_eq!(vault::rejoin(read, Some(&fm), "Text\n"), "---\n# kept as written\ntitle: Kickoff\ntags: [work, meeting]\nowner: Sam\nstatus: draft\n---\nText\n");
        // A template without frontmatter leaves the note's alone.
        let (body, _, fm) = insert("- {{date}}", Some(&note), "Kickoff", now);
        assert_eq!((body.as_str(), fm.as_ref()), ("- 2026-12-03", Some(&note)));
    }
}
