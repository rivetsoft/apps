//! Which language the words are in: the system's, matched to the languages Rivet has.

use std::sync::OnceLock;

/// The languages Rivet has words in, English first: it's the source, and what every message
/// falls back to. [crate::catalog!] embeds one file for each.
pub const LANGS: [&str; 5] = ["en", "es", "de", "fr", "pt-BR"];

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
        if let Some(l) = LANGS.iter().find(|l| l.split('-').next().is_some_and(|b| b.eq_ignore_ascii_case(base))) {
            return l;
        }
    }
    "en"
}

/// The languages to look a message up in: this one, then English.
pub(crate) fn chain(l: &'static str) -> Vec<&'static str> {
    if l == "en" { vec!["en"] } else { vec![l, "en"] }
}
