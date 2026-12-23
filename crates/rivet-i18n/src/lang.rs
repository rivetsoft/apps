//! Which language the words are in: the system's, matched to the languages Rivet has.

use std::sync::OnceLock;

/// The languages Rivet has words in, English first: it's the source, and what every message
/// falls back to. [crate::catalog!] embeds one file for each.
pub const LANGS: [&str; 7] = ["en", "es", "de", "fr", "pt-BR", "ja", "zh-CN"];

/// The language this process shows, one of [LANGS], picked once from the environment. English
/// until the app registers its catalog ([crate::register], first thing in main): an app not
/// converted yet stays all English rather than showing the shared crates' words translated
/// around its own.
pub fn lang() -> &'static str {
    static LANG: OnceLock<&'static str> = OnceLock::new();
    LANG.get_or_init(|| if crate::registered() { pick(&wanted(&|k| std::env::var(k).ok())) } else { "en" })
}

/// The languages the person asked for, most wanted first: \`LANGUAGE\`'s list (GNU's, which wins
/// unless the locale is C), then the first of \`LC_ALL\`, \`LC_MESSAGES\` and \`LANG\` that's set.
/// Empty for C and POSIX, which mean English.
pub(crate) fn wanted(env: &dyn Fn(&str) -> Option<String>) -> Vec<String> {
    let locale = ["LC_ALL", "LC_MESSAGES", "LANG"].iter().filter_map(|k| env(k)).find(|v| !v.is_empty());
    let Some(locale) = locale.as_deref().and_then(tag) else {
        return Vec::new();
    };
    let mut out: Vec<String> = env("LANGUAGE").unwrap_or_default().split(':').filter_map(tag).collect();
    out.push(locale);
    out
}

/// A locale (\`pt_BR.UTF-8@euro\`) as a language tag (\`pt-BR\`); None for C and POSIX.
fn tag(locale: &str) -> Option<String> {
    let l = locale.split(['.', '@']).next().unwrap_or("").trim();
    if l.is_empty() || l == "C" || l == "POSIX" {
        return None;
    }
    Some(l.replace('_', "-"))
}

/// The language of [LANGS] to show for these wishes: the first one Rivet has exactly, else in
/// another country (\`de-AT\` gets \`de\`, \`pt-PT\` gets \`pt-BR\`), else English.
pub fn pick(wanted: &[String]) -> &'static str {
    for w in wanted {
        if let Some(l) = LANGS.iter().find(|l| l.eq_ignore_ascii_case(w)) {
            return l;
        }
        let base = w.split('-').next().unwrap_or(w);
        if traditional_chinese(w) {
            continue;
        }
        if let Some(l) = LANGS.iter().find(|l| l.split('-').next().is_some_and(|b| b.eq_ignore_ascii_case(base))) {
            return l;
        }
    }
    "en"
}

/// Chinese in Traditional characters, which Simplified Chinese doesn't stand in for.
fn traditional_chinese(tag: &str) -> bool {
    let mut parts = tag.split('-');
    parts.next().is_some_and(|b| b.eq_ignore_ascii_case("zh")) && parts.any(|p| ["tw", "hk", "mo", "hant"].iter().any(|t| p.eq_ignore_ascii_case(t)))
}

/// The languages to look a message up in: this one, then English.
pub(crate) fn chain(l: &'static str) -> Vec<&'static str> {
    if l == "en" { vec!["en"] } else { vec![l, "en"] }
}

/// The Chinese, Japanese or Korean the person reads, as fontconfig names it (`ja`, `ko`,
/// `zh-cn`, `zh-tw`, `zh-hk`), for the fonts to draw it in: the interface's language when it's
/// Japanese or Chinese, else the first of the person's locales (`LANGUAGE`'s list, `LC_ALL`,
/// `LC_CTYPE`, `LANG`) that is one of them. None when none is.
pub fn cjk() -> Option<&'static str> {
    static CJK: OnceLock<Option<&'static str>> = OnceLock::new();
    *CJK.get_or_init(|| match lang() {
        "ja" => Some("ja"),
        "zh-CN" => Some("zh-cn"),
        _ => cjk_in(&|k| std::env::var(k).ok()),
    })
}

pub(crate) fn cjk_in(env: &dyn Fn(&str) -> Option<String>) -> Option<&'static str> {
    let mut tags: Vec<String> = env("LANGUAGE").unwrap_or_default().split(':').map(str::to_string).collect();
    tags.extend(["LC_ALL", "LC_CTYPE", "LANG"].iter().filter_map(|k| env(k)));
    tags.iter().find_map(|t| {
        let t = t.split(['.', '@']).next().unwrap_or("").replace('_', "-").to_lowercase();
        let mut parts = t.split('-');
        match parts.next()? {
            "ja" => Some("ja"),
            "ko" => Some("ko"),
            "zh" => {
                let rest: Vec<&str> = parts.collect();
                Some(if rest.iter().any(|p| ["hk", "mo"].contains(p)) {
                    "zh-hk"
                } else if rest.iter().any(|p| ["tw", "hant"].contains(p)) {
                    "zh-tw"
                } else {
                    "zh-cn"
                })
            }
            _ => None,
        }
    })
}
