//! Mentions, an example plugin for Rivet Notes (API 3): `@Ada` in a note is a link to the note
//! called Ada (`@Ada_Lovelace` to "Ada Lovelace"), so it shows in that note's backlinks and on
//! the graph, and the note gets the tag `people/ada`. Notes keeps its own links and tags; these
//! are added to them. An address (`me@example.org`) isn't a mention. Its plugin.conf is beside it.

use rivet_plugin::protocol::{Document, Link};
use rivet_plugin::{Cx, Plugin};

/// Every `@Name` in the text, skipping fenced code: (name as written, start, end) in characters.
pub fn mentions(text: &str) -> Vec<(String, usize, usize)> {
    let mut out = Vec::new();
    let mut fence = false;
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        let chars: Vec<char> = line.chars().collect();
        let t = line.trim_start();
        if t.starts_with("```") || t.starts_with("~~~") {
            fence = !fence;
        } else if !fence {
            let mut i = 0;
            while i < chars.len() {
                let after_word = i > 0 && (chars[i - 1].is_alphanumeric() || matches!(chars[i - 1], '.' | '_' | '-'));
                if chars[i] == '@' && !after_word {
                    let name: String = chars[i + 1..].iter().take_while(|c| c.is_alphanumeric() || **c == '_').collect();
                    let n = name.chars().count();
                    if n > 0 && name.chars().next().is_some_and(char::is_alphabetic) {
                        out.push((name, at + i, at + i + 1 + n));
                    }
                    i += 1 + n;
                    continue;
                }
                i += 1;
            }
        }
        at += chars.len();
    }
    out
}

/// The note a mention names: `Ada_Lovelace` is "Ada Lovelace".
fn target(name: &str) -> String {
    name.replace('_', " ")
}

struct Mentions;

impl Plugin for Mentions {
    fn links(&mut self, _cx: &mut Cx, doc: &Document) -> Vec<Link> {
        mentions(doc.text.as_deref().unwrap_or("")).into_iter().map(|(name, start, end)| Link { target: target(&name), start, end, kind: "mention".into() }).collect()
    }

    fn tags(&mut self, _cx: &mut Cx, doc: &Document) -> Vec<String> {
        let mut tags: Vec<String> = mentions(doc.text.as_deref().unwrap_or("")).into_iter().map(|(name, ..)| format!("people/{}", name.to_lowercase().replace('_', "-"))).collect();
        tags.sort();
        tags.dedup();
        tags
    }
}

fn main() {
    rivet_plugin::run(Mentions);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mentions_but_not_addresses_or_code() {
        let m = mentions("Lunch with @Ada and @Ada_Lovelace.\nmail me@example.org\n```\n@Code\n```\n(@Bob) @42");
        assert_eq!(m, [("Ada".to_string(), 11, 15), ("Ada_Lovelace".to_string(), 20, 33), ("Bob".to_string(), 70, 74)]);
        assert_eq!(target("Ada_Lovelace"), "Ada Lovelace");
    }
}
