//! Search: every said line of every chat, room and side conversation that has all the words
//! typed, in any case, newest first, with a short piece of the line around the first word.

use crate::desk::{Conv, Desk, LineState, PERSON};

/// One line that matched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    pub conv: Conv,
    /// The line's place in its conversation.
    pub line: usize,
    pub speaker: String,
    pub at: u64,
    /// The words around the first match, on one row.
    pub piece: String,
}

/// At most `max` lines with every word of `query`, newest first. A side conversation's line
/// opens in the chat it was started from.
pub fn find(desk: &Desk, query: &str, you: &str, max: usize) -> Vec<Hit> {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    if words.is_empty() {
        return Vec::new();
    }
    let convs = desk.chats.keys().map(|id| Conv::Chat(id.clone())).chain(desk.rooms.iter().map(|r| Conv::Room(r.id.clone()))).chain(desk.sides.iter().map(|s| Conv::Side(s.id.clone())));
    let mut hits: Vec<Hit> = Vec::new();
    for conv in convs {
        for (i, l) in desk.lines(&conv).iter().enumerate() {
            if l.state != LineState::Said || l.text.is_empty() {
                continue;
            }
            let lower = l.text.to_lowercase();
            if !words.iter().all(|w| lower.contains(w.as_str())) {
                continue;
            }
            let speaker = if l.speaker == PERSON { you.to_string() } else { l.speaker.clone() };
            hits.push(Hit { conv: conv.clone(), line: i, speaker, at: l.at, piece: piece(&l.text, &words[0]) });
        }
    }
    hits.sort_by_key(|h| std::cmp::Reverse(h.at));
    hits.truncate(max);
    hits
}

/// The text around `word` on one row: about 40 characters before it and 80 after.
fn piece(text: &str, word: &str) -> String {
    let flat: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let lower = flat.to_lowercase();
    let at = lower.find(word).unwrap_or(0);
    let chars: Vec<(usize, char)> = flat.char_indices().collect();
    let pos = chars.iter().position(|(b, _)| *b >= at).unwrap_or(0);
    let start = pos.saturating_sub(40);
    let end = (pos + 80).min(chars.len());
    let mut out: String = chars[start..end].iter().map(|(_, c)| c).collect();
    if start > 0 {
        out.insert(0, '…');
    }
    if end < chars.len() {
        out.push('…');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_finds_lines_with_every_word_in_any_conversation_newest_first() {
        let desk = Desk::sample();
        let hits = find(&desk, "lilia", "Jordan", 20);
        assert!(hits.len() >= 3, "{hits:?}");
        assert!(hits.windows(2).all(|w| w[0].at >= w[1].at), "newest first");
        assert!(hits.iter().any(|h| matches!(h.conv, Conv::Side(_))), "side conversations are searched");
        assert!(hits.iter().any(|h| matches!(h.conv, Conv::Chat(_))));
        let both = find(&desk, "Long TABLE kai", "Jordan", 20);
        assert!(both.is_empty(), "every word must be in the line");
        let mine = find(&desk, "brooklyn eight", "Jordan", 20);
        assert_eq!(mine.first().map(|h| h.speaker.as_str()), Some("Jordan"), "your lines go by your name");
        assert!(find(&desk, "   ", "Jordan", 20).is_empty());
        assert_eq!(find(&desk, "lilia", "Jordan", 1).len(), 1);
    }

    #[test]
    fn a_piece_is_one_row_around_the_word() {
        let text = format!("{} needle {}", "a ".repeat(60), "b ".repeat(80));
        let p = piece(&text, "needle");
        assert!(p.starts_with('…') && p.ends_with('…') && p.contains("needle"), "{p}");
        assert!(p.chars().count() <= 122);
        assert_eq!(
            piece(
                "Short line
with a break",
                "line"
            ),
            "Short line with a break"
        );
    }
}
