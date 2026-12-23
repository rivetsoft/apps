//! The slash menu: `/` at the start of a line (or after a space) offers blocks to insert —
//! headings, lists, a task, a quote, code, a divider, a link, today's date — filtered by what's
//! typed after it.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    H1,
    H2,
    H3,
    Bullet,
    Numbered,
    Journal,
    Task,
    SuperTodo,
    Quote,
    Code,
    Divider,
    Link,
    Date,
    /// More words under a journal bullet, after a blank line.
    Text,
    /// A table under a journal bullet.
    Table,
}

pub struct Item {
    pub kind: Kind,
    pub label: &'static str,
    /// Other words it's found by.
    pub words: &'static str,
    /// A short mark for its tile.
    pub mark: &'static str,
    /// Its line in English, as the editor vectors list it; shown as `slash-…-hint`.
    #[cfg_attr(not(test), allow(dead_code))]
    pub hint: &'static str,
}

pub const ITEMS: [Item; 13] = [
    Item { kind: Kind::H1, label: "Heading 1", words: "h1 title big", mark: "H1", hint: "Big section heading" },
    Item { kind: Kind::H2, label: "Heading 2", words: "h2 subtitle", mark: "H2", hint: "Medium heading" },
    Item { kind: Kind::H3, label: "Heading 3", words: "h3", mark: "H3", hint: "Small heading" },
    Item { kind: Kind::Bullet, label: "Bulleted list", words: "ul bullet unordered list", mark: "•", hint: "A simple list" },
    Item { kind: Kind::Numbered, label: "Numbered list", words: "ol ordered number list", mark: "1.", hint: "A list with numbers" },
    Item { kind: Kind::Journal, label: "Journal block", words: "bullet journal outline outliner bujo log fold", mark: "\u{203a}", hint: "Bullets that fold, move and link" },
    Item { kind: Kind::Task, label: "Todo", words: "task checkbox check todo", mark: "[ ]", hint: "A box to tick" },
    Item { kind: Kind::SuperTodo, label: "Super todo", words: "task due priority todo", mark: "[!]", hint: "A todo with a due date and priority" },
    Item { kind: Kind::Quote, label: "Quote", words: "blockquote cite", mark: "\u{201c}", hint: "Set a passage apart" },
    Item { kind: Kind::Code, label: "Code block", words: "code fence snippet pre", mark: "</>", hint: "Code, colored for its language" },
    Item { kind: Kind::Divider, label: "Divider", words: "hr rule line separator", mark: "\u{2014}", hint: "A line across the page" },
    Item { kind: Kind::Link, label: "Link to note", words: "wiki link note [[", mark: "[[", hint: "Link another note" },
    Item { kind: Kind::Date, label: "Today's date", words: "date today now", mark: "D", hint: "Insert today's date" },
];

/// What the menu offers only on a journal bullet's words: blocks written under it.
pub const UNDER: [Item; 2] = [Item { kind: Kind::Text, label: "Paragraph", words: "text paragraph words note more", mark: "\u{b6}", hint: "More words under this bullet" }, Item { kind: Kind::Table, label: "Table", words: "table grid columns rows", mark: "\u{229e}", hint: "Rows and columns" }];

impl Item {
    /// Its name and its line in the person's language (`label` and `hint` are English, and
    /// `words` are more English words it's found by).
    pub fn shown(&self) -> (&'static str, &'static str) {
        use rivet_i18n::t;
        match self.kind {
            Kind::H1 => (t!("slash-h1"), t!("slash-h1-hint")),
            Kind::H2 => (t!("slash-h2"), t!("slash-h2-hint")),
            Kind::H3 => (t!("slash-h3"), t!("slash-h3-hint")),
            Kind::Bullet => (t!("slash-bullet"), t!("slash-bullet-hint")),
            Kind::Numbered => (t!("slash-numbered"), t!("slash-numbered-hint")),
            Kind::Journal => (t!("slash-journal"), t!("slash-journal-hint")),
            Kind::Task => (t!("slash-todo"), t!("slash-todo-hint")),
            Kind::SuperTodo => (t!("slash-super-todo"), t!("slash-super-todo-hint")),
            Kind::Quote => (t!("slash-quote"), t!("slash-quote-hint")),
            Kind::Code => (t!("slash-code"), t!("slash-code-hint")),
            Kind::Divider => (t!("slash-divider"), t!("slash-divider-hint")),
            Kind::Link => (t!("slash-link"), t!("slash-link-hint")),
            Kind::Date => (t!("slash-date"), t!("slash-date-hint")),
            Kind::Text => (t!("slash-paragraph"), t!("slash-paragraph-hint")),
            Kind::Table => (t!("slash-table"), t!("slash-table-hint")),
        }
    }
}

/// The list kinds, which a journal bullet already is.
fn is_list(kind: Kind) -> bool {
    matches!(kind, Kind::Bullet | Kind::Numbered | Kind::Journal | Kind::Divider)
}

/// The bullet whose words the `/` at `slash` is typed in.
pub fn bullet_at(body: &str, slash: usize) -> Option<crate::outline::Bullet> {
    let line_start = body[..slash].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let n = body[..line_start].matches('\n').count();
    crate::outline::bullets(body).into_iter().find(|b| b.line == n && b.marker.len() == 1 && line_start + b.text_at <= slash)
}

/// A `/` being typed at the cursor: where the `/` is, and what's typed after it.
pub fn typing(body: &str, cursor: usize) -> Option<(usize, String)> {
    let cursor = cursor.min(body.len());
    if !body.is_char_boundary(cursor) {
        return None;
    }
    let line_start = body[..cursor].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let before = &body[line_start..cursor];
    let slash = before.rfind('/')?;
    let query = &before[slash + 1..];
    // At the line's start or after a space; a short word or two after it.
    let ok_before = slash == 0 || before[..slash].ends_with([' ', '\t']);
    if !ok_before || query.len() > 20 || query.starts_with(' ') || query.contains("  ") || !query.chars().all(|c| c.is_alphanumeric() || c == ' ') {
        return None;
    }
    // Not inside a code block.
    let fences = body[..line_start].lines().filter(|l| l.trim_start().starts_with("```")).count();
    if fences % 2 == 1 {
        return None;
    }
    Some((line_start + slash, query.to_string()))
}

/// The items matching `query`, best first (Super todo only with that module on).
#[cfg(test)]
pub fn matches(query: &str, super_todos: bool) -> Vec<&'static Item> {
    matches_in(query, super_todos, true, false)
}

/// [`matches`], with the Journal blocks module on (`journal`) or not, on a journal bullet's
/// words (`in_bullet`) or not: on one, the menu offers what a bullet's words can be (a
/// heading, a todo, a quote) and blocks to write under it (more words, code, a table), not lists.
pub fn matches_in(query: &str, super_todos: bool, journal: bool, in_bullet: bool) -> Vec<&'static Item> {
    let in_bullet = journal && in_bullet;
    let q = query.trim().to_lowercase();
    let under: &[Item] = if in_bullet { &UNDER } else { &[] };
    let mut scored: Vec<(i32, &Item)> = ITEMS
        .iter()
        .chain(under)
        .filter(|i| super_todos || i.kind != Kind::SuperTodo)
        .filter(|i| journal || i.kind != Kind::Journal)
        .filter(|i| !(in_bullet && is_list(i.kind)))
        .filter_map(|i| {
            if q.is_empty() {
                return Some((0, i));
            }
            let l = format!("{} {}", i.shown().0, i.label).to_lowercase();
            if l.starts_with(&q) || i.label.to_lowercase().starts_with(&q) {
                Some((300, i))
            } else if l.split(' ').any(|w| w.starts_with(&q)) || i.words.split(' ').any(|w| w.starts_with(&q)) {
                Some((200, i))
            } else if l.contains(&q) {
                Some((100, i))
            } else {
                None
            }
        })
        .collect();
    scored.sort_by_key(|s| std::cmp::Reverse(s.0));
    scored.into_iter().map(|(_, i)| i).collect()
}

/// `body` with the `/query` at `slash..end` turned into `kind`, and where the cursor goes (a
/// character index).
pub fn apply(body: &str, slash: usize, end: usize, kind: Kind, todo_tag: &str, today: &str) -> (String, usize) {
    if !matches!(kind, Kind::Link | Kind::Date)
        && let Some(b) = bullet_at(body, slash)
    {
        return apply_on_bullet(body, slash, end, kind, todo_tag, &b);
    }
    let line_start = body[..slash].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let at_start = body[line_start..slash].trim().is_empty();
    // On an indented line (under a bullet), the lines it adds are indented as much.
    let ws = &body[line_start..slash];
    let ws = if at_start { ws } else { "" };
    // Line kinds go on a line of their own.
    let nl = if at_start { "" } else { "\n" };
    let (insert, back): (String, usize) = match kind {
        Kind::H1 => (format!("{nl}# "), 0),
        Kind::H2 => (format!("{nl}## "), 0),
        Kind::H3 => (format!("{nl}### "), 0),
        Kind::Bullet => (format!("{nl}- "), 0),
        Kind::Numbered => (format!("{nl}1. "), 0),
        Kind::Journal => (if at_start { "- ".to_string() } else { "\n\n- ".to_string() }, 0),
        Kind::Task => (format!("{nl}- [ ] "), 0),
        Kind::SuperTodo => {
            let tail = format!(" #{todo_tag}");
            let n = tail.chars().count();
            (format!("{nl}- [ ] {tail}"), n)
        }
        Kind::Quote => (format!("{nl}> "), 0),
        Kind::Code => (format!("{nl}```\n{ws}\n{ws}```"), 4 + ws.chars().count()),
        Kind::Divider => (format!("{nl}---\n"), 0),
        Kind::Text => (format!("{nl}\n"), 0),
        Kind::Table => (format!("{nl}| | |\n{ws}| --- | --- |\n{ws}| | |"), 0),
        Kind::Link => ("[[".to_string(), 0),
        Kind::Date => (today.to_string(), 0),
    };
    let mut out = String::with_capacity(body.len() + insert.len());
    out.push_str(&body[..slash]);
    out.push_str(&insert);
    out.push_str(&body[end..]);
    let cursor = body[..slash].chars().count() + insert.chars().count() - back;
    (out, cursor)
}

/// The `/query` on a bullet's words turned into `kind`: a heading, quote or todo changes the
/// bullet's words in place; more words, code and a table go under it, in line with its words.
fn apply_on_bullet(body: &str, slash: usize, end: usize, kind: Kind, todo_tag: &str, b: &crate::outline::Bullet) -> (String, usize) {
    let line_start = body[..slash].rfind('\n').map(|i| i + 1).unwrap_or(0);
    // The `/query` goes, with the space before it when it's after words.
    let cut = if body[..slash].ends_with(' ') && slash > line_start + b.text_at { slash - 1 } else { slash };
    let mut text = format!("{}{}", &body[..cut], &body[end..]);
    let mut cursor = cut;
    let line_end = text[line_start..].find('\n').map(|i| line_start + i).unwrap_or(text.len());
    let words_at = (line_start + b.text_at).min(line_end);
    let mark_at = line_start + b.ws.len() + b.marker.len() + 1;
    // The words' own heading or quote mark gives way to the new one.
    let words = &text[words_at..line_end];
    let old = match words.bytes().take_while(|c| *c == b'#').count() {
        n @ 1..=6 if words[n..].starts_with(' ') => n + 1,
        _ if words.starts_with("> ") => 2,
        _ => 0,
    };
    let mut put = |text: &mut String, at: usize, cut: usize, s: &str| {
        text.replace_range(at..at + cut, s);
        if cursor >= at + cut {
            cursor = cursor + s.len() - cut;
        } else if cursor > at {
            cursor = at + s.len();
        }
    };
    let ind = format!("{}{}", b.ws, " ".repeat(b.marker.len() + 1));
    match kind {
        Kind::H1 | Kind::H2 | Kind::H3 | Kind::Quote => {
            let mark = match kind {
                Kind::H1 => "# ",
                Kind::H2 => "## ",
                Kind::H3 => "### ",
                _ => "> ",
            };
            put(&mut text, words_at, old, mark);
        }
        Kind::Task | Kind::SuperTodo => {
            if b.mark.is_none() {
                put(&mut text, mark_at, 0, "[ ] ");
            }
            if kind == Kind::SuperTodo {
                let e = text[line_start..].find('\n').map(|i| line_start + i).unwrap_or(text.len());
                let tag = format!(" #{todo_tag}");
                if !text[line_start..e].contains(&tag) {
                    text.insert_str(e, &tag);
                }
            }
        }
        Kind::Code | Kind::Text | Kind::Table => {
            // Under the bullet's first paragraph, before anything else under it.
            let lines: Vec<&str> = text.split('\n').collect();
            let first = crate::outline::bullets(&text).into_iter().find(|x| x.line == b.line).map(|x| x.lead_end).unwrap_or(b.line);
            let at: usize = lines.iter().take(first + 1).map(|l| l.len() + 1).sum::<usize>() - 1;
            let (insert, back) = match kind {
                Kind::Code => (format!("\n{ind}```\n{ind}\n{ind}```"), ind.len() + 4),
                Kind::Text => (format!("\n\n{ind}"), 0),
                _ => (format!("\n\n{ind}| | |\n{ind}| --- | --- |\n{ind}| | |"), 0),
            };
            text.insert_str(at, &insert);
            cursor = at + insert.len() - back;
            if kind == Kind::Table {
                cursor = at + 2 + ind.len() + 2;
            }
        }
        _ => {}
    }
    let c = text[..cursor.min(text.len())].chars().count();
    (text, c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_only_where_it_should() {
        assert_eq!(typing("/he", 3), Some((0, "he".into())));
        assert_eq!(typing("text /co", 8), Some((5, "co".into())));
        assert_eq!(typing("a/b", 3), None);
        assert_eq!(typing("http://x", 8), None);
        assert_eq!(typing("```\n/x", 6), None);
        assert_eq!(typing("/heading 2", 10), Some((0, "heading 2".into())));
    }

    #[test]
    fn matches_and_applies() {
        assert_eq!(matches("h2", false)[0].kind, Kind::H2);
        assert_eq!(matches("todo", true)[0].kind, Kind::Task);
        assert_eq!(matches("journal", false)[0].kind, Kind::Journal);
        assert_eq!(matches("outline", false)[0].kind, Kind::Journal);
        assert_eq!(apply("Plan /jo", 5, 8, Kind::Journal, "task", "x"), ("Plan \n\n- ".into(), 9));
        assert_eq!(apply("/jo", 0, 3, Kind::Journal, "task", "x"), ("- ".into(), 2));
        assert!(matches("", false).iter().all(|i| i.kind != Kind::SuperTodo));
        assert_eq!(apply("/h1", 0, 3, Kind::H1, "task", "x"), ("# ".into(), 2));
        assert_eq!(apply("a\nsome /co", 7, 10, Kind::Code, "task", "x"), ("a\nsome \n```\n\n```".into(), 12));
        let (t, c) = apply("/su", 0, 3, Kind::SuperTodo, "task", "x");
        assert_eq!(t, "- [ ]  #task");
        assert_eq!(c, 6);
    }

    #[test]
    fn without_the_journal_module_a_bullet_is_a_plain_list_item() {
        let kinds = |b: bool| matches_in("", false, false, b).iter().map(|i| i.kind).collect::<Vec<_>>();
        assert!(!kinds(false).contains(&Kind::Journal) && kinds(false).contains(&Kind::Bullet));
        assert!(!kinds(true).contains(&Kind::Table) && kinds(true).contains(&Kind::Bullet), "a bullet's words get the plain menu");
        assert!(matches_in("journal", false, false, false).iter().all(|i| i.kind != Kind::Journal));
    }

    #[test]
    fn on_a_bullet_the_menu_changes_it_or_writes_under_it() {
        let t = "- Plan /h2\n";
        assert!(bullet_at(t, 7).is_some() && bullet_at("Plan /h2", 5).is_none());
        let kinds = |q: &str, b: bool| matches_in(q, false, true, b).iter().map(|i| i.kind).collect::<Vec<_>>();
        assert!(!kinds("", true).contains(&Kind::Journal) && kinds("", true).contains(&Kind::Table) && kinds("", true).contains(&Kind::Text));
        assert!(kinds("", false).contains(&Kind::Journal) && !kinds("", false).contains(&Kind::Table));
        assert_eq!(kinds("para", true)[0], Kind::Text);
        let put = |text: &str, kind: Kind| {
            let slash = text.find('/').unwrap();
            let end = text[slash..].find('\n').map(|e| slash + e).unwrap_or(text.len());
            let (out, c) = apply(text, slash, end, kind, "task", "x");
            let b = out.char_indices().nth(c).map(|(b, _)| b).unwrap_or(out.len());
            format!("{}‸{}", &out[..b], &out[b..])
        };
        assert_eq!(put("- Plan /h2\n", Kind::H2), "- ## Plan‸\n");
        assert_eq!(put("- /h1\n", Kind::H1), "- # ‸\n");
        assert_eq!(put("- ## Plan /h3", Kind::H3), "- ### Plan‸");
        assert_eq!(put("- call /todo", Kind::Task), "- [ ] call‸");
        assert_eq!(put("\t- [ ] said /quote", Kind::Quote), "\t- [ ] > said‸");
        assert_eq!(put("- call /code\n- next\n", Kind::Code), "- call\n  ```\n  ‸\n  ```\n- next\n");
        assert_eq!(put("- call /para\n- next\n", Kind::Text), "- call\n\n  ‸\n- next\n");
        assert_eq!(put("\t- call /table", Kind::Table), "\t- call\n\n\t  | ‸| |\n\t  | --- | --- |\n\t  | | |");
        // Under the bullet's first paragraph, before what's already under it.
        assert_eq!(put("- call /code\n  on and on\n\n  More.\n", Kind::Code), "- call\n  on and on\n  ```\n  ‸\n  ```\n\n  More.\n");
        // On an indented line under a bullet, code stays indented.
        assert_eq!(put("- a\n  /code", Kind::Code), "- a\n  ```\n  ‸\n  ```");
    }
}
