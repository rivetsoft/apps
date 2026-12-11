//! The editor's commands against tests/editor-vectors.json, which Burrow Bubble's web editor is
//! tested on too: a person moving between the two gets the same Markdown from the same command.
//! In the file, ▮ marks the cursor, or the two ends of a selection.

use rivet_md::format::{self, Fmt};
use crate::slash::{self, Kind};
use crate::{blocks, tasks};
use serde_json::Value;

const MARK: char = '▮';

/// A vector's text without its marks, and where they were, in characters.
fn marks(s: &str) -> (String, Vec<usize>) {
    let mut at = Vec::new();
    let mut out = String::new();
    for c in s.chars() {
        if c == MARK { at.push(out.chars().count()) } else { out.push(c) }
    }
    (out, at)
}

/// The text with marks put back at these characters (one when the two are the same place).
fn put(text: &str, at: (usize, usize)) -> String {
    let mut out = String::new();
    for (i, c) in text.chars().chain(std::iter::once('\0')).enumerate() {
        if i == at.0 {
            out.push(MARK);
        }
        if i == at.1 && at.1 != at.0 {
            out.push(MARK);
        }
        if c != '\0' {
            out.push(c);
        }
    }
    out
}

fn vectors() -> Value {
    serde_json::from_str(include_str!("../tests/editor-vectors.json")).expect("tests/editor-vectors.json")
}

fn text(v: &Value) -> &str {
    v.as_str().expect("a string")
}

fn kind(name: &str) -> Kind {
    slash::ITEMS.iter().map(|i| i.kind).find(|k| format!("{k:?}") == name).unwrap_or_else(|| panic!("no block called {name}"))
}

#[test]
fn the_slash_menu_lists_these_blocks() {
    let want: Vec<[String; 4]> = vectors()["items"].as_array().unwrap().iter().map(|i| [0, 1, 2, 3].map(|k| text(&i[k]).to_string())).collect();
    let have: Vec<[String; 4]> = slash::ITEMS.iter().map(|i| [format!("{:?}", i.kind), i.label.to_string(), i.mark.to_string(), i.hint.to_string()]).collect();
    assert_eq!(have, want);
}

#[test]
fn formatting_writes_these() {
    for v in vectors()["format"].as_array().unwrap() {
        let cmd = text(&v["cmd"]);
        let f = match cmd {
            "bold" => Fmt::Bold,
            "italic" => Fmt::Italic,
            "strike" => Fmt::Strike,
            "code" => Fmt::Code,
            "link" => Fmt::Link,
            "bullet" => Fmt::Bullet,
            "number" => Fmt::Numbered,
            "task" => Fmt::Task,
            "quote" => Fmt::Quote,
            "tick" => Fmt::ToggleDone,
            "codeblock" => Fmt::CodeBlock,
            h => Fmt::Heading(h.strip_prefix('h').and_then(|n| n.parse().ok()).unwrap_or_else(|| panic!("no command called {h}"))),
        };
        let (body, at) = marks(text(&v["in"]));
        let (out, sel) = format::apply(&body, (at[0], *at.last().unwrap()), f);
        assert_eq!(put(&out, sel), text(&v["out"]), "{cmd} on {:?}", text(&v["in"]));
    }
}

#[test]
fn the_slash_menu_opens_matches_and_writes_these() {
    let all = vectors();
    for v in all["typing"].as_array().unwrap() {
        let (body, at) = marks(text(&v[0]));
        let cursor = body.char_indices().nth(at[0]).map(|(b, _)| b).unwrap_or(body.len());
        assert_eq!(slash::typing(&body, cursor).map(|(_, q)| q), v[1].as_str().map(str::to_string), "typing {:?}", text(&v[0]));
    }
    for v in all["matches"].as_array().unwrap() {
        let have: Vec<String> = slash::matches(text(&v["q"]), v["super"].as_bool().unwrap()).iter().map(|i| format!("{:?}", i.kind)).collect();
        let want: Vec<&str> = v["kinds"].as_array().unwrap().iter().map(text).collect();
        assert_eq!(have, want, "matching {:?}", text(&v["q"]));
    }
    for v in all["slash"].as_array().unwrap() {
        let (body, at) = marks(text(&v["in"]));
        let cursor = body.char_indices().nth(at[0]).map(|(b, _)| b).unwrap_or(body.len());
        let (start, _) = slash::typing(&body, cursor).unwrap_or_else(|| panic!("no menu at {:?}", text(&v["in"])));
        let (out, cur) = slash::apply(&body, start, cursor, kind(text(&v["kind"])), text(&v["tag"]), text(&v["today"]));
        assert_eq!(put(&out, (cur, cur)), text(&v["out"]), "{} at {:?}", text(&v["kind"]), text(&v["in"]));
    }
}

#[test]
fn blocks_move_like_these() {
    let all = vectors();
    let n = |v: &Value| v.as_u64().unwrap() as usize;
    for v in all["blocks"].as_array().unwrap() {
        assert_eq!(blocks::block_at(text(&v["in"]), n(&v["line"])), (n(&v["block"][0]), n(&v["block"][1])), "the block at line {} of {:?}", v["line"], text(&v["in"]));
    }
    for v in all["moves"].as_array().unwrap() {
        assert_eq!(blocks::move_block(text(&v["in"]), n(&v["a"]), n(&v["b"]), n(&v["gap"])).as_deref(), v["out"].as_str(), "moving {} to {} before {} in {:?}", v["a"], v["b"], v["gap"], text(&v["in"]));
    }
}

#[test]
fn super_todos_are_made_like_these() {
    for v in vectors()["super"].as_array().unwrap() {
        assert_eq!(tasks::make_super(text(&v[0]), text(&v[1])), text(&v[2]), "from {:?}", text(&v[0]));
    }
}
