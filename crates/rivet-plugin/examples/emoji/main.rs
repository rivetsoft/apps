//! Emoji Shortcodes, an example plugin for Rivet Edit and Rivet Notes (API 3): typing a colon
//! and a few letters (`:tada`) suggests emoji, which go in as the emoji or as their shortcode
//! (its Insert setting, changed without a restart); pointing at an emoji, or at a shortcode
//! written out, says what it is. Its plugin.conf is beside it.

use rivet_plugin::protocol::{Complete, CompletionItem, Hover};
use rivet_plugin::{Cx, Plugin};

/// Shortcodes and their emoji, the common ones.
const EMOJI: &[(&str, &str)] = &[
    ("smile", "😄"),
    ("grin", "😁"),
    ("joy", "😂"),
    ("wink", "😉"),
    ("blush", "😊"),
    ("heart_eyes", "😍"),
    ("thinking", "🤔"),
    ("neutral_face", "😐"),
    ("sweat_smile", "😅"),
    ("sob", "😭"),
    ("scream", "😱"),
    ("sunglasses", "😎"),
    ("upside_down", "🙃"),
    ("roll_eyes", "🙄"),
    ("sleeping", "😴"),
    ("thumbsup", "👍"),
    ("thumbsdown", "👎"),
    ("clap", "👏"),
    ("wave", "👋"),
    ("pray", "🙏"),
    ("muscle", "💪"),
    ("eyes", "👀"),
    ("raised_hands", "🙌"),
    ("ok_hand", "👌"),
    ("point_right", "👉"),
    ("heart", "❤️"),
    ("broken_heart", "💔"),
    ("sparkles", "✨"),
    ("star", "⭐"),
    ("fire", "🔥"),
    ("tada", "🎉"),
    ("confetti_ball", "🎊"),
    ("gift", "🎁"),
    ("christmas_tree", "🎄"),
    ("snowflake", "❄️"),
    ("snowman", "⛄"),
    ("sunny", "☀️"),
    ("rainbow", "🌈"),
    ("zap", "⚡"),
    ("coffee", "☕"),
    ("tea", "🍵"),
    ("pizza", "🍕"),
    ("cake", "🍰"),
    ("cookie", "🍪"),
    ("apple", "🍎"),
    ("beer", "🍺"),
    ("rocket", "🚀"),
    ("bug", "🐛"),
    ("cat", "🐱"),
    ("dog", "🐶"),
    ("rabbit", "🐰"),
    ("turtle", "🐢"),
    ("unicorn", "🦄"),
    ("bulb", "💡"),
    ("memo", "📝"),
    ("book", "📖"),
    ("calendar", "📅"),
    ("pushpin", "📌"),
    ("paperclip", "📎"),
    ("lock", "🔒"),
    ("key", "🔑"),
    ("wrench", "🔧"),
    ("hammer", "🔨"),
    ("gear", "⚙️"),
    ("package", "📦"),
    ("chart", "📈"),
    ("hourglass", "⌛"),
    ("alarm_clock", "⏰"),
    ("warning", "⚠️"),
    ("x", "❌"),
    ("white_check_mark", "✅"),
    ("question", "❓"),
    ("exclamation", "❗"),
    ("100", "💯"),
    ("poop", "💩"),
    ("ghost", "👻"),
    ("robot", "🤖"),
    ("skull", "💀"),
    ("trophy", "🏆"),
    ("checkered_flag", "🏁"),
];

/// A shortcode's letters: what may follow the colon.
fn code_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '_' | '+' | '-')
}

/// The shortcodes for what's typed after the colon: those starting with it first, then those
/// holding it, at most 20.
pub fn matches(typed: &str) -> Vec<(&'static str, &'static str)> {
    let t = typed.to_lowercase();
    let mut first: Vec<_> = EMOJI.iter().copied().filter(|(c, _)| c.starts_with(&t)).collect();
    first.extend(EMOJI.iter().copied().filter(|(c, _)| !c.starts_with(&t) && c.contains(&t)));
    first.truncate(20);
    first
}

struct Emoji;

impl Plugin for Emoji {
    fn complete(&mut self, cx: &mut Cx, q: &Complete) -> Vec<CompletionItem> {
        // `:ta` before the cursor: a colon with no letter or digit before it, and two letters on.
        let (start, typed) = q.typed(|c| code_char(c) || c == ':');
        let Some(code) = typed.rfind(':').map(|i| &typed[i + 1..]) else { return Vec::new() };
        let colon = start + typed[..typed.len() - code.len() - 1].chars().count();
        let before = q.document.text.as_deref().and_then(|t| t.chars().nth(colon.wrapping_sub(1)));
        if code.chars().count() < 2 || before.is_some_and(|c| c.is_alphanumeric()) {
            return Vec::new();
        }
        let shortcode = cx.setting("insert") == "shortcode";
        matches(code).into_iter().map(|(c, e)| CompletionItem { label: format!("{c}  {e}"), detail: format!(":{c}:"), kind: "emoji".into(), filter: c.to_string(), text: if shortcode { format!(":{c}:") } else { e.to_string() }, range: Some((colon, q.at)) }).collect()
    }

    fn hover(&mut self, _cx: &mut Cx, q: &Complete) -> Option<Hover> {
        let text: Vec<char> = q.document.text.as_deref()?.chars().collect();
        let at = q.at.min(text.len().saturating_sub(1));
        // An emoji under the pointer: one or two characters (a variation selector after it).
        for (len, from) in [(2, at.saturating_sub(1)), (2, at), (1, at)] {
            let s: String = text.iter().skip(from).take(len).collect();
            if let Some((c, e)) = EMOJI.iter().find(|(_, e)| *e == s || e.trim_end_matches('\u{fe0f}') == s) {
                return Some(Hover { text: format!("{e} `:{c}:`"), range: Some((from, from + e.chars().count())) });
            }
        }
        // A shortcode written out, `:tada:`: the emoji it stands for.
        let start = (0..=at).rev().take(40).find(|&i| text[i] == ':' && (i == at || text[i + 1..=at].iter().all(|c| code_char(*c))))?;
        let end = (at + 1..text.len()).take(40).find(|&i| text[i] == ':')?;
        let code: String = text[start + 1..end].iter().collect();
        let (c, e) = EMOJI.iter().find(|(c, _)| *c == code)?;
        Some(Hover { text: format!("{e} `:{c}:`"), range: Some((start, end + 1)) })
    }
}

fn main() {
    rivet_plugin::run(Emoji);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcodes_match_their_start_first() {
        assert_eq!(matches("ta")[0], ("tada", "🎉"));
        assert!(matches("heart").iter().any(|(c, _)| *c == "broken_heart"));
        assert!(matches("zzz").is_empty());
        assert!(EMOJI.iter().all(|(c, _)| c.chars().all(code_char)));
    }
}
