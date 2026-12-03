//! Telling a key from ordinary words: the shapes services give their keys and tokens. A line
//! that looks like one is never kept in a memory or on a card, and a message that looks like
//! one waits for the person before it goes into a chat.

/// Prefixes services put on their keys, with how long the whole key is at least.
const PREFIXES: &[(&str, usize)] =
    &[("github_pat_", 40), ("ghp_", 36), ("gho_", 36), ("ghu_", 36), ("ghs_", 36), ("glpat-", 26), ("sk-ant-", 30), ("sk-", 30), ("xai-", 30), ("xoxb-", 24), ("xoxp-", 24), ("hf_", 30), ("sk_live_", 24), ("rk_live_", 24), ("sk_test_", 24), ("rk_test_", 24), ("ops_", 40), ("AKIA", 20)];

/// Whether a word is shaped like a key.
fn key_word(word: &str) -> bool {
    let w = word.trim_matches(|c: char| !(c.is_ascii_alphanumeric() || "_-".contains(c)));
    PREFIXES.iter().any(|(p, n)| w.starts_with(p) && w.len() >= *n && w[p.len()..].chars().all(|c| c.is_ascii_alphanumeric() || "_-".contains(c)) && w[p.len()..].chars().any(|c| c.is_ascii_digit()))
}

/// Whether some text holds something shaped like a key: a word with a key's prefix, or a long
/// value after "Bearer".
pub fn looks_like_key(text: &str) -> bool {
    let words: Vec<&str> = text.split_whitespace().collect();
    words.iter().any(|w| key_word(w)) || words.windows(2).any(|p| p[0].eq_ignore_ascii_case("bearer") && p[1].len() >= 20 && !p[1].contains(' '))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_told_from_words() {
        assert!(looks_like_key("my token is ghp_ab12CD34ef56GH78ij90KL12mn34OP56qr78"));
        assert!(looks_like_key("sk-ant-api03-abcdefghijklmnop1234567890"));
        assert!(looks_like_key("Authorization: Bearer eyJhbGciOiJIUzI1NiJ9.abc"));
        assert!(looks_like_key("AKIAIOSFODNN7EXAMPLE"));
        assert!(looks_like_key("(xai-AbCdEfGh1234567890IjKlMnOpQr)"));
        assert!(!looks_like_key("Use sk-learn for the model, and the ghp_ prefix means a GitHub token."));
        assert!(!looks_like_key("Sam is vegetarian."));
        assert!(!looks_like_key("hf_hub_download fetches a file from the hub"));
        assert!(!looks_like_key("A bearer bond"));
    }
}
