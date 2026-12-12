//! vCard text (RFC 2426 and RFC 6350), read and written without losing anything: a file is one or
//! more cards (`BEGIN:VCARD` … `END:VCARD`), each a list of properties (`group.NAME;PARAM=x:value`).
//! What Rivet doesn't use is kept as it was and written back unchanged.
//!
//! A property may belong to a group (`item1.TEL` with `item1.X-ABLabel`), which is how some
//! address books name a phone. The group is kept on the property so a write puts it back.

use std::fmt::Write as _;

/// One property: `item1.TEL;TYPE=CELL:+1-555-0100`.
#[derive(Clone, Debug, PartialEq)]
pub struct Prop {
    /// `item1`, or empty when the property has no group.
    pub group: String,
    /// In capitals, without the group.
    pub name: String,
    /// Each parameter's name (in capitals) and value (without quotes).
    pub params: Vec<(String, String)>,
    /// As written, still escaped for text values (see [`unescape`]).
    pub value: String,
}

impl Prop {
    pub fn new(name: &str, value: impl Into<String>) -> Prop {
        Prop { group: String::new(), name: name.to_ascii_uppercase(), params: Vec::new(), value: value.into() }
    }

    pub fn grouped(group: &str, name: &str, value: impl Into<String>) -> Prop {
        let mut p = Prop::new(name, value);
        p.group = group.to_string();
        p
    }

    pub fn param(&self, name: &str) -> Option<&str> {
        self.params.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
    }

    pub fn with_param(mut self, name: &str, value: &str) -> Prop {
        self.params.retain(|(k, _)| !k.eq_ignore_ascii_case(name));
        self.params.push((name.to_ascii_uppercase(), value.to_string()));
        self
    }

    /// Every value of a parameter that may be repeated or comma-separated (`TYPE=home,work`).
    pub fn param_list(&self, name: &str) -> Vec<String> {
        self.params.iter().filter(|(k, _)| k.eq_ignore_ascii_case(name)).flat_map(|(_, v)| v.split(',')).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()
    }

    /// The value of a text property, unescaped.
    pub fn text(&self) -> String {
        unescape(&self.value)
    }
}

/// A card, or a component nested in one (rare; kept so a write doesn't drop it).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Card {
    pub name: String,
    pub props: Vec<Prop>,
    pub subs: Vec<Card>,
}

impl Card {
    pub fn new(name: &str) -> Card {
        Card { name: name.to_ascii_uppercase(), ..Default::default() }
    }

    pub fn prop(&self, name: &str) -> Option<&Prop> {
        self.props.iter().find(|p| p.name.eq_ignore_ascii_case(name))
    }

    pub fn all<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Prop> {
        self.props.iter().filter(move |p| p.name.eq_ignore_ascii_case(name))
    }

    pub fn text(&self, name: &str) -> String {
        self.prop(name).map(Prop::text).unwrap_or_default()
    }

    /// Put `prop` in place of every ungrouped property of its name.
    pub fn set(&mut self, prop: Prop) {
        match self.props.iter().position(|p| p.group.is_empty() && p.name == prop.name) {
            Some(i) => {
                self.props[i] = prop.clone();
                let name = prop.name.clone();
                let mut seen = false;
                self.props.retain(|p| {
                    if !p.group.is_empty() || p.name != name {
                        return true;
                    }
                    let keep = !seen;
                    seen = true;
                    keep
                });
            }
            None => self.props.push(prop),
        }
    }

    pub fn set_text(&mut self, name: &str, value: &str) {
        if value.is_empty() {
            self.remove(name);
        } else {
            self.set(Prop::new(name, escape(value)));
        }
    }

    pub fn remove(&mut self, name: &str) {
        self.props.retain(|p| !p.name.eq_ignore_ascii_case(name));
    }

    /// As text, with CRLF line ends and long lines folded, as the format asks.
    pub fn write(&self) -> String {
        let mut out = String::new();
        self.write_into(&mut out);
        out
    }

    fn write_into(&self, out: &mut String) {
        fold_into(out, &format!("BEGIN:{}", self.name));
        for p in &self.props {
            let mut line = String::new();
            if !p.group.is_empty() {
                let _ = write!(line, "{}.", p.group);
            }
            line.push_str(&p.name);
            for (k, v) in &p.params {
                let quote = v.contains([':', ';', ',']);
                if quote {
                    let _ = write!(line, ";{k}=\"{v}\"");
                } else {
                    let _ = write!(line, ";{k}={v}");
                }
            }
            line.push(':');
            line.push_str(&p.value);
            fold_into(out, &line);
        }
        for c in &self.subs {
            c.write_into(out);
        }
        fold_into(out, &format!("END:{}", self.name));
    }
}

/// A line, folded at 75 bytes (never inside a character), ended with CRLF.
fn fold_into(out: &mut String, line: &str) {
    let mut used = 0;
    for ch in line.chars() {
        let n = ch.len_utf8();
        if used + n > 75 {
            out.push_str("\r\n ");
            used = 1;
        }
        out.push(ch);
        used += n;
    }
    out.push_str("\r\n");
}

/// How deep components nest before what's inside is skipped. A card needs one or two; a file
/// nested far deeper is only there to exhaust the stack.
pub const MAX_DEPTH: usize = 8;

/// The cards in a file's text. Lines that can't be read are skipped rather than failing the
/// whole file; components left open at the end are closed. Components nested deeper than
/// [MAX_DEPTH] are left out, with all they hold.
pub fn parse(text: &str) -> Vec<Card> {
    let mut top: Vec<Card> = Vec::new();
    let mut stack: Vec<Card> = Vec::new();
    // Components begun past MAX_DEPTH and not ended yet, which are skipped.
    let mut skipped = 0usize;
    for line in unfold(text) {
        let Some(p) = parse_line(&line) else { continue };
        if skipped > 0 {
            match p.name.as_str() {
                "BEGIN" => skipped += 1,
                "END" => skipped -= 1,
                _ => {}
            }
            continue;
        }
        match p.name.as_str() {
            "BEGIN" if stack.len() >= MAX_DEPTH => skipped = 1,
            "BEGIN" => stack.push(Card::new(&p.value)),
            "END" => {
                if let Some(c) = stack.pop() {
                    match stack.last_mut() {
                        Some(parent) => parent.subs.push(c),
                        None => top.push(c),
                    }
                }
            }
            _ => {
                if let Some(c) = stack.last_mut() {
                    c.props.push(p);
                }
            }
        }
    }
    while let Some(c) = stack.pop() {
        match stack.last_mut() {
            Some(parent) => parent.subs.push(c),
            None => top.push(c),
        }
    }
    top
}

/// The logical lines: a line starting with a space or tab goes on the one before.
fn unfold(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for raw in text.split('\n') {
        let raw = raw.strip_suffix('\r').unwrap_or(raw);
        match raw.strip_prefix([' ', '\t']) {
            Some(rest) if !out.is_empty() => out.last_mut().unwrap().push_str(rest),
            _ if raw.is_empty() => {}
            _ => out.push(raw.to_string()),
        }
    }
    out
}

/// `item1.TEL;TYPE=CELL:+1-555`, the colon that ends the name being the first outside quotes.
fn parse_line(line: &str) -> Option<Prop> {
    let mut quoted = false;
    let mut split = None;
    for (i, ch) in line.char_indices() {
        match ch {
            '"' => quoted = !quoted,
            ':' if !quoted => {
                split = Some(i);
                break;
            }
            _ => {}
        }
    }
    let i = split?;
    let (head, value) = (&line[..i], &line[i + 1..]);
    let mut parts = split_outside_quotes(head, ';').into_iter();
    let token = parts.next()?.trim();
    if token.is_empty() {
        return None;
    }
    let (group, name) = match token.split_once('.') {
        Some((g, n)) if !g.is_empty() && !n.is_empty() && !g.contains('=') => (g.to_string(), n.to_ascii_uppercase()),
        _ => (String::new(), token.to_ascii_uppercase()),
    };
    let params = parts
        .filter_map(|p| {
            let (k, v) = p.split_once('=')?;
            Some((k.trim().to_ascii_uppercase(), v.trim().trim_matches('"').to_string()))
        })
        .collect();
    Some(Prop { group, name, params, value: value.to_string() })
}

fn split_outside_quotes(s: &str, sep: char) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut quoted, mut start) = (false, 0);
    for (i, ch) in s.char_indices() {
        if ch == '"' {
            quoted = !quoted;
        } else if ch == sep && !quoted {
            out.push(&s[start..i]);
            start = i + ch.len_utf8();
        }
    }
    out.push(&s[start..]);
    out
}

/// A text value as written: backslashes, semicolons, commas and line breaks escaped.
pub fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            ';' => out.push_str("\\;"),
            ',' => out.push_str("\\,"),
            '\n' => out.push_str("\\n"),
            '\r' => {}
            c => out.push(c),
        }
    }
    out
}

/// A text value as meant.
pub fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        match chars.next() {
            Some('n' | 'N') => out.push('\n'),
            Some(c) => out.push(c),
            None => out.push('\\'),
        }
    }
    out
}

/// A structured value (`Family;Given;Street`) split on unescaped semicolons.
pub fn structured(value: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut chars = value.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('n' | 'N') => cur.push('\n'),
                Some(c) => cur.push(c),
                None => cur.push('\\'),
            }
        } else if ch == ';' {
            out.push(std::mem::take(&mut cur));
        } else {
            cur.push(ch);
        }
    }
    out.push(cur);
    out
}

/// The parts of a structured value, escaped and joined.
pub fn join_structured(parts: &[String]) -> String {
    parts.iter().map(|p| escape(p)).collect::<Vec<_>>().join(";")
}

/// Comma-separated text (`Friends,Work`) split on unescaped commas.
pub fn comma_list(value: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut chars = value.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('n' | 'N') => cur.push('\n'),
                Some(c) => cur.push(c),
                None => cur.push('\\'),
            }
        } else if ch == ',' {
            let s = cur.trim().to_string();
            if !s.is_empty() {
                out.push(s);
            }
            cur.clear();
        } else {
            cur.push(ch);
        }
    }
    let s = cur.trim().to_string();
    if !s.is_empty() {
        out.push(s);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn components_nested_past_the_limit_are_left_out_without_running_out_of_stack() {
        let n = 100_000;
        let text = format!("BEGIN:VCARD\r\n{}NOTE:deep\r\n{}FN:Ada\r\nEND:VCARD\r\n", "BEGIN:X\r\n".repeat(n), "END:X\r\n".repeat(n));
        let cards = parse(&text);
        assert_eq!(cards.len(), 1);
        assert!(cards[0].props.iter().any(|p| p.name == "FN" && p.value == "Ada"), "what comes after the deep part is still read");
        let mut depth = 1;
        let mut c = &cards[0];
        while let Some(next) = c.subs.first() {
            depth += 1;
            c = next;
        }
        assert_eq!(depth, MAX_DEPTH);
        assert!(c.props.is_empty(), "what's nested past the limit is left out");
        assert_eq!(parse(&"BEGIN:X\r\n".repeat(n)).len(), 1, "and a file that never ends them too");
    }

    #[test]
    fn reads_folded_lines_groups_and_quoted_params() {
        let text = "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Ada\r\nitem1.TEL;TYPE=CELL:+1-555\r\nitem1.X-ABLabel:Mobile\r\nNOTE:Line one\\, then a\r\n  walk\r\nX-FOO;BAR=\"a:b\":kept\r\nEND:VCARD\r\n";
        let cards = parse(text);
        assert_eq!(cards.len(), 1);
        let c = &cards[0];
        assert_eq!(c.text("FN"), "Ada");
        assert_eq!(c.text("NOTE"), "Line one, then a walk");
        let tel = c.prop("TEL").unwrap();
        assert_eq!(tel.group, "item1");
        assert_eq!(tel.value, "+1-555");
        assert_eq!(tel.param("TYPE"), Some("CELL"));
        assert_eq!(c.prop("X-FOO").unwrap().param("BAR"), Some("a:b"));
        assert_eq!(c.prop("X-ABLABEL").unwrap().group, "item1");
    }

    #[test]
    fn writes_what_it_read() {
        let mut c = Card::new("VCARD");
        c.set_text("FN", "Line one\nline two; with, marks \\ and a long tail that keeps going past the edge of a line");
        c.props.push(Prop::grouped("item1", "TEL", "+1-555-0100").with_param("TYPE", "CELL"));
        let text = c.write();
        assert!(text.lines().all(|l| l.trim_end_matches('\r').len() <= 75));
        let back = parse(&text).remove(0);
        assert_eq!(back.text("FN"), "Line one\nline two; with, marks \\ and a long tail that keeps going past the edge of a line");
        assert_eq!(back.prop("TEL").unwrap().group, "item1");
    }

    #[test]
    fn several_cards_in_one_file() {
        let text = "BEGIN:VCARD\r\nFN:One\r\nEND:VCARD\r\nBEGIN:VCARD\r\nFN:Two\r\nEND:VCARD\r\n";
        let cards = parse(text);
        assert_eq!(cards.len(), 2);
        assert_eq!(cards[1].text("FN"), "Two");
    }
}
