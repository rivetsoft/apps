//! The words of Rivet apps in the person's language (docs/i18n.md).
//!
//! Each crate or app keeps its messages in Fluent files, one per language, under
//! \`locales/LANG/NAME.ftl\` with English (\`en\`) as the source, and embeds them with
//! [catalog!]. Its code reads them with [t!]:
//!
//! \`\`\`ignore
//! rivet_i18n::catalog!("rivet-files");
//!
//! ui.label(t!("sidebar-places"));
//! ui.label(t!("status-items", count = n));
//! \`\`\`
//!
//! The language is the system's (\`LC_ALL\`, \`LC_MESSAGES\`, \`LANG\`, and \`LANGUAGE\`'s list
//! when the locale isn't C), matched to the languages Rivet has, and every message falls back to
//! English on its own when a translation doesn't have it yet.

#![forbid(unsafe_code)]

catalog!("rivet-i18n");

pub mod fmt;
mod lang;

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentResource, FluentValue};

pub use fluent_bundle::FluentArgs;
pub use lang::{LANGS, cjk, lang, pick};

/// A catalog's messages in every language Rivet has, embedded from \`locales/LANG/NAME.ftl\`
/// beside the crate's Cargo.toml. A crate holds one, as \`I18N\` at its root.
#[macro_export]
#[allow(clippy::crate_in_macro_def)]
macro_rules! catalog {
    ($name:literal) => {
        /// This crate's words in every language Rivet has (rivet_i18n, docs/i18n.md).
        pub static I18N: $crate::Catalog = $crate::Catalog::new(
            $name,
            &[
                ("en", include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/locales/en/", $name, ".ftl"))),
                ("es", include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/locales/es/", $name, ".ftl"))),
                ("de", include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/locales/de/", $name, ".ftl"))),
                ("fr", include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/locales/fr/", $name, ".ftl"))),
                ("pt-BR", include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/locales/pt-BR/", $name, ".ftl"))),
                ("ja", include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/locales/ja/", $name, ".ftl"))),
                ("zh-CN", include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/locales/zh-CN/", $name, ".ftl"))),
            ],
        );
    };
}

/// A message from this crate's catalog (\`crate::I18N\`, made by [catalog!]). With no arguments
/// it's a \`&'static str\`; with arguments (\`t!("id", count = n, name = s)\`) a \`String\`. A number
/// passed picks the plural and is written the language's way.
#[macro_export]
#[allow(clippy::crate_in_macro_def)]
macro_rules! t {
    ($id:literal) => {
        crate::I18N.text($id)
    };
    ($id:literal, $($k:ident = $v:expr),+ $(,)?) => {{
        let mut args = $crate::FluentArgs::new();
        $( args.set(stringify!($k), $crate::arg($v)); )+
        crate::I18N.format($id, &args)
    }};
}

/// A value for a message's argument: text, or a number (which picks a plural).
pub fn arg<'a>(v: impl Into<FluentValue<'a>>) -> FluentValue<'a> {
    v.into()
}

pub struct Catalog {
    name: &'static str,
    sources: &'static [(&'static str, &'static str)],
    state: OnceLock<State>,
}

struct State {
    /// The bundles to look in, the person's language first and English last.
    chain: Vec<FluentBundle<FluentResource>>,
    /// Messages without arguments, formatted once: a window asks for the same words every frame.
    plain: Mutex<HashMap<String, &'static str>>,
    /// The same in English, for [Catalog::english].
    english: Mutex<HashMap<String, &'static str>>,
}

impl Catalog {
    pub const fn new(name: &'static str, sources: &'static [(&'static str, &'static str)]) -> Catalog {
        Catalog { name, sources, state: OnceLock::new() }
    }

    pub fn name(&self) -> &'static str {
        self.name
    }

    fn state(&self) -> &State {
        self.state.get_or_init(|| self.build(lang()))
    }

    fn build(&self, l: &'static str) -> State {
        State { chain: lang::chain(l).into_iter().filter_map(|l| self.bundle(l)).collect(), plain: Mutex::new(HashMap::new()), english: Mutex::new(HashMap::new()) }
    }

    fn source(&self, l: &str) -> Option<&'static str> {
        self.sources.iter().find(|(k, _)| *k == l).map(|(_, s)| *s)
    }

    fn bundle(&self, l: &str) -> Option<FluentBundle<FluentResource>> {
        let src = self.source(l)?;
        // A file with a mistake still gives the messages it could read.
        let res = FluentResource::try_new(src.to_string()).unwrap_or_else(|(res, _)| res);
        let id: unic_langid::LanguageIdentifier = l.parse().ok()?;
        let mut b = FluentBundle::new_concurrent(vec![id]);
        // Fluent wraps arguments in Unicode isolation marks for right-to-left text, which egui
        // draws as boxes. Rivet has no right-to-left language yet (docs/i18n.md).
        b.set_use_isolating(false);
        b.set_formatter(Some(fmt::fluent_number));
        let _ = b.add_resource(res);
        Some(b)
    }

    /// The message's words with no arguments, or None when no language has it.
    pub fn get(&self, id: &str) -> Option<&'static str> {
        let st = self.state();
        if let Some(s) = st.plain.lock().ok()?.get(id) {
            return Some(s);
        }
        let s = format(st, id, None)?;
        let s: &'static str = Box::leak(s.into_boxed_str());
        st.plain.lock().ok()?.insert(id.to_string(), s);
        Some(s)
    }

    /// The message's English words with no arguments: what the code's own English is compared
    /// with, to tell whether an app changed words a shared crate translates.
    pub fn english(&self, id: &str) -> Option<&'static str> {
        let st = self.state();
        if let Some(s) = st.english.lock().ok()?.get(id) {
            return Some(s);
        }
        let en = st.chain.last()?;
        let pattern = en.get_message(id)?.value()?;
        let s: &'static str = Box::leak(en.format_pattern(pattern, None, &mut Vec::new()).into_owned().into_boxed_str());
        st.english.lock().ok()?.insert(id.to_string(), s);
        Some(s)
    }

    /// The message's words with no arguments. A message no language has shows as its id, so a
    /// missing one is seen on screen rather than hidden.
    pub fn text(&self, id: &'static str) -> &'static str {
        self.get(id).unwrap_or(id)
    }

    /// The message's words with its arguments filled in.
    pub fn format(&self, id: &str, args: &FluentArgs) -> String {
        format(self.state(), id, Some(args)).unwrap_or_else(|| id.to_string())
    }

    /// Does any language have this message?
    pub fn has(&self, id: &str) -> bool {
        self.state().chain.iter().any(|b| b.has_message(id))
    }

    /// What's wrong with the catalog's files, for a test in each crate: a file that doesn't
    /// read, a translation of a message English doesn't have, a translation missing, or one
    /// using an argument English doesn't pass.
    pub fn problems(&self) -> Vec<String> {
        check::problems(self.name, self.sources)
    }
}

fn format(st: &State, id: &str, args: Option<&FluentArgs>) -> Option<String> {
    for b in &st.chain {
        if let Some(pattern) = b.get_message(id).and_then(|m| m.value()) {
            let mut errors = Vec::new();
            return Some(b.format_pattern(pattern, args, &mut errors).into_owned());
        }
    }
    None
}

/// Catalogs a shared crate looks words up in by id at run time, such as an app's own actions
/// for the Keyboard page: the app registers its catalog first thing in main, which also turns
/// on the person's language (see [lang]).
static REGISTERED: Mutex<Vec<&'static Catalog>> = Mutex::new(Vec::new());

pub fn register(c: &'static Catalog) {
    if let Ok(mut r) = REGISTERED.lock()
        && !r.iter().any(|x| std::ptr::eq(*x, c))
    {
        r.push(c);
    }
}

/// A message id made from words at run time: lowercase, with every run of other characters as
/// one "-" ("Drag a tab" is "drag-a-tab").
pub fn slug(words: &str) -> String {
    let mut out = String::new();
    for c in words.chars() {
        if c.is_alphanumeric() {
            out.extend(c.to_lowercase());
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_string()
}

/// Has an app registered its catalog? Until one has, the words are English.
pub(crate) fn registered() -> bool {
    REGISTERED.lock().is_ok_and(|r| !r.is_empty())
}

/// The message from the first registered catalog that has it.
pub fn find(id: &str) -> Option<&'static str> {
    let r: Vec<&'static Catalog> = REGISTERED.lock().ok()?.clone();
    r.into_iter().find_map(|c| c.get(id))
}

mod check;

#[cfg(test)]
mod tests;
