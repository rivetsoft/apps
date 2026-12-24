//! The declarative view a plugin shows (docs/extensions-api.md): a tree of nodes from a closed
//! list, which the app draws with its own look, so it fits Retro, Modern and Glass and no plugin
//! ever draws a pixel. A Notes code block's renderer answers with one ([CodeBlock](super::CodeBlock)).
//!
//! ```json
//! {"view": {"kind": "list", "items": [
//!   {"kind": "section", "title": "Coffee this week"},
//!   {"kind": "progress", "label": "Mon", "value": 0.6, "sub": "3"},
//!   {"kind": "text", "text": "Most on Tuesday", "quiet": true}]}}
//! ```
//!
//! A kind the app doesn't know is skipped with everything under it, and a tree past
//! [MAX_NODES] nodes or [MAX_DEPTH] levels is cut there.

use serde_json::{Value, json};

/// The most nodes in one view; the rest are left out.
pub const MAX_NODES: usize = 2000;
/// The deepest a view nests.
pub const MAX_DEPTH: usize = 8;

/// A color from the theme, never one of the plugin's own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    #[default]
    Normal,
    Accent,
    Success,
    Warning,
    Danger,
    Quiet,
}

impl Tone {
    pub fn key(self) -> &'static str {
        match self {
            Tone::Normal => "normal",
            Tone::Accent => "accent",
            Tone::Success => "success",
            Tone::Warning => "warning",
            Tone::Danger => "danger",
            Tone::Quiet => "quiet",
        }
    }

    pub fn parse(s: &str) -> Tone {
        [Tone::Accent, Tone::Success, Tone::Warning, Tone::Danger, Tone::Quiet].into_iter().find(|t| t.key() == s).unwrap_or(Tone::Normal)
    }
}

/// One node of a view.
#[derive(Clone, Debug, PartialEq)]
pub enum Node {
    /// Nodes one under another.
    List(Vec<Node>),
    /// A small heading over what follows.
    Section { title: String },
    /// A line of words, with quieter ones at its right in `tone`.
    Row { label: String, sub: String, tone: Tone },
    /// A paragraph; `quiet` in the quiet color, `mono` in the code font.
    Text { text: String, quiet: bool, mono: bool },
    /// A bar `value` (0 to 1) full, in `tone`, with its label before it and `sub` after: a
    /// chart's bar, or how far along something is.
    Progress { label: String, sub: String, value: f32, tone: Tone },
    /// A label with its children under it, one step in: an outline, a diagram's branches.
    Tree { label: String, children: Vec<Node> },
}

fn text(v: &Value, k: &str, max: usize) -> String {
    v.get(k).and_then(Value::as_str).unwrap_or("").chars().take(max).collect()
}

impl Node {
    pub fn list(items: Vec<Node>) -> Node {
        Node::List(items)
    }

    pub fn section(title: impl Into<String>) -> Node {
        Node::Section { title: title.into() }
    }

    pub fn row(label: impl Into<String>, sub: impl Into<String>) -> Node {
        Node::Row { label: label.into(), sub: sub.into(), tone: Tone::Normal }
    }

    pub fn text(text: impl Into<String>) -> Node {
        Node::Text { text: text.into(), quiet: false, mono: false }
    }

    pub fn progress(label: impl Into<String>, value: f32, sub: impl Into<String>) -> Node {
        Node::Progress { label: label.into(), sub: sub.into(), value, tone: Tone::Accent }
    }

    pub fn tree(label: impl Into<String>, children: Vec<Node>) -> Node {
        Node::Tree { label: label.into(), children }
    }

    /// The same node in another theme color (rows and bars).
    pub fn tone(mut self, t: Tone) -> Node {
        if let Node::Row { tone, .. } | Node::Progress { tone, .. } = &mut self {
            *tone = t;
        }
        self
    }

    /// A text node in the quiet color.
    pub fn quiet(mut self) -> Node {
        if let Node::Text { quiet, .. } = &mut self {
            *quiet = true;
        }
        self
    }

    pub fn to_json(&self) -> Value {
        match self {
            Node::List(items) => json!({"kind": "list", "items": items.iter().map(Node::to_json).collect::<Vec<_>>()}),
            Node::Section { title } => json!({"kind": "section", "title": title}),
            Node::Row { label, sub, tone } => json!({"kind": "row", "label": label, "sub": sub, "state": tone.key()}),
            Node::Text { text, quiet, mono } => json!({"kind": "text", "text": text, "quiet": quiet, "mono": mono}),
            Node::Progress { label, sub, value, tone } => json!({"kind": "progress", "label": label, "sub": sub, "value": value, "state": tone.key()}),
            Node::Tree { label, children } => json!({"kind": "tree", "label": label, "children": children.iter().map(Node::to_json).collect::<Vec<_>>()}),
        }
    }

    /// The node, held to [MAX_NODES] and [MAX_DEPTH]; None when it's no kind the app knows.
    pub fn from_json(v: &Value) -> Option<Node> {
        let mut left = MAX_NODES;
        read(v, 0, &mut left)
    }

    /// The view in an answer: `{"view": node}`. None for null, or no view.
    pub fn from_answer(v: &Value) -> Option<Node> {
        v.get("view").and_then(Node::from_json)
    }

    /// How many nodes it has, itself included.
    pub fn count(&self) -> usize {
        1 + match self {
            Node::List(items) => items.iter().map(Node::count).sum(),
            Node::Tree { children, .. } => children.iter().map(Node::count).sum(),
            _ => 0,
        }
    }
}

fn read(v: &Value, depth: usize, left: &mut usize) -> Option<Node> {
    if *left == 0 || depth > MAX_DEPTH {
        return None;
    }
    let kids = |k: &str, left: &mut usize| -> Vec<Node> {
        let mut out = Vec::new();
        for c in v.get(k).and_then(Value::as_array).into_iter().flatten() {
            if *left == 0 {
                break;
            }
            if let Some(n) = read(c, depth + 1, left) {
                out.push(n);
            }
        }
        out
    };
    let tone = Tone::parse(v.get("state").and_then(Value::as_str).unwrap_or(""));
    let flag = |k: &str| v.get(k).and_then(Value::as_bool).unwrap_or(false);
    let node = match v.get("kind")?.as_str()? {
        "list" => {
            *left -= 1;
            return Some(Node::List(kids("items", left)));
        }
        "tree" => {
            *left -= 1;
            let label = text(v, "label", 300);
            return Some(Node::Tree { label, children: kids("children", left) });
        }
        "section" => Node::Section { title: text(v, "title", 300) },
        "row" => Node::Row { label: text(v, "label", 300), sub: text(v, "sub", 300), tone },
        "text" => Node::Text { text: text(v, "text", 2000), quiet: flag("quiet"), mono: flag("mono") },
        "progress" => {
            let value = v.get("value").and_then(Value::as_f64).filter(|f| f.is_finite()).unwrap_or(0.0).clamp(0.0, 1.0) as f32;
            Node::Progress { label: text(v, "label", 300), sub: text(v, "sub", 300), value, tone: if v.get("state").is_some() { tone } else { Tone::Accent } }
        }
        _ => return None,
    };
    *left -= 1;
    Some(node)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_view_round_trips() {
        let n = Node::list(vec![Node::section("Coffee"), Node::progress("Mon", 0.5, "3"), Node::row("Total", "8").tone(Tone::Quiet), Node::text("Most on Tuesday").quiet(), Node::tree("Week", vec![Node::text("a")])]);
        assert_eq!(Node::from_json(&n.to_json()), Some(n.clone()));
        assert_eq!(Node::from_answer(&json!({"view": n.to_json()})), Some(n));
        assert_eq!(Node::from_answer(&Value::Null), None);
    }

    #[test]
    fn what_isnt_known_is_skipped_and_held_to_its_limits() {
        let v = json!({"kind": "list", "items": [
            {"kind": "picture", "src": "x.png"},
            {"kind": "progress", "label": "a", "value": 7.5},
            {"kind": "progress", "label": "b", "value": -1, "state": "danger"},
            {"kind": "row", "label": "c", "state": "neon"}
        ]});
        let Some(Node::List(items)) = Node::from_json(&v) else { panic!() };
        assert_eq!(items.len(), 3);
        assert_eq!(items[0], Node::Progress { label: "a".into(), sub: String::new(), value: 1.0, tone: Tone::Accent });
        assert_eq!(items[1], Node::Progress { label: "b".into(), sub: String::new(), value: 0.0, tone: Tone::Danger });
        assert_eq!(items[2], Node::Row { label: "c".into(), sub: String::new(), tone: Tone::Normal });
        let many = json!({"kind": "list", "items": vec![json!({"kind": "text", "text": "x"}); 5000]});
        assert_eq!(Node::from_json(&many).unwrap().count(), MAX_NODES);
        let mut deep = json!({"kind": "text", "text": "bottom"});
        for _ in 0..20 {
            deep = json!({"kind": "tree", "label": "t", "children": [deep]});
        }
        assert!(Node::from_json(&deep).unwrap().count() <= MAX_DEPTH + 1);
    }
}
