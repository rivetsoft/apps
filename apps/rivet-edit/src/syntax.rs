//! Syntax highlighting. Tree-sitter parses the languages it has a grammar for here (Rust,
//! Python, JavaScript, TypeScript and TSX, JSON, shell, C, C++, Go, HTML, CSS, TOML, YAML); every
//! other file gets the shared highlighter Rivet Files' Peek and Rivet Notes use. Colors come
//! from the theme (`rivet_look::highlight::Colors`), so they follow the desktop's palette.

use std::collections::HashMap;
use std::hash::Hash;
use std::ops::Range;
use std::sync::OnceLock;
use std::sync::atomic::AtomicUsize;

use eframe::egui::{Color32, FontId, text::LayoutJob};
use rivet_look::highlight::{self, Colors};
use tree_sitter_highlight::{HighlightConfiguration, HighlightEvent, Highlighter};

/// The capture names the queries use, in the order `configure` numbers them.
const NAMES: &[&str] = &[
    "attribute",
    "boolean",
    "character",
    "comment",
    "constant",
    "constant.builtin",
    "constructor",
    "embedded",
    "escape",
    "float",
    "function",
    "function.builtin",
    "function.macro",
    "function.method",
    "keyword",
    "label",
    "module",
    "number",
    "operator",
    "property",
    "punctuation",
    "punctuation.bracket",
    "punctuation.delimiter",
    "punctuation.special",
    "string",
    "string.special",
    "tag",
    "type",
    "type.builtin",
    "variable",
    "variable.builtin",
    "variable.parameter",
];

/// A language tree-sitter knows here.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lang {
    Rust,
    Python,
    JavaScript,
    TypeScript,
    Tsx,
    Json,
    Bash,
    C,
    Cpp,
    Go,
    Html,
    Css,
    Toml,
    Yaml,
}

/// The language a tab is shown as: told from the file (the default), plain text, or one
/// chosen by hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Pick {
    #[default]
    Auto,
    Plain,
    Lang(Lang),
}

/// The language of a file: by its name, else by its first line (a `#!` line naming python,
/// node or a shell; `<!DOCTYPE html>`).
pub fn detect(name: &str, text: &str) -> Option<Lang> {
    if let Some(l) = Lang::for_file(name) {
        // A `.h` file is C++ as often as C: told by what's near its top.
        if l == Lang::C && name.to_lowercase().ends_with(".h") && looks_like_cpp(text) {
            return Some(Lang::Cpp);
        }
        return Some(l);
    }
    let first = text.lines().next().unwrap_or("").trim().to_lowercase();
    if let Some(bang) = first.strip_prefix("#!") {
        let prog = bang.split_whitespace().flat_map(|w| w.rsplit('/').next()).find(|w| *w != "env" && !w.starts_with('-')).unwrap_or("");
        return match prog.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.') {
            "python" | "pypy" => Some(Lang::Python),
            "node" | "deno" | "bun" | "nodejs" => Some(Lang::JavaScript),
            "sh" | "bash" | "zsh" | "dash" | "ksh" => Some(Lang::Bash),
            _ => None,
        };
    }
    if first.starts_with("<!doctype html") || first.starts_with("<html") {
        return Some(Lang::Html);
    }
    None
}

/// Whether a header's first 16 KB use anything only C++ has.
fn looks_like_cpp(text: &str) -> bool {
    let mut end = text.len().min(16 * 1024);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    let head = &text[..end];
    ["namespace ", "template <", "template<", "class ", "public:", "private:", "std::", "#include <iostream>", "constexpr "].iter().any(|w| head.contains(w))
}

/// What the status bar calls a tab's language.
pub fn shown_name(name: &str, text: &str, pick: Pick) -> &'static str {
    match pick {
        Pick::Plain => "Plain Text",
        Pick::Lang(l) => l.name(),
        Pick::Auto => match detect(name, text) {
            Some(l) => l.name(),
            None => language_name(name),
        },
    }
}

impl Lang {
    /// The line comment (Ctrl+/), or none.
    pub fn comment(self) -> Option<&'static str> {
        match self {
            Lang::Python | Lang::Bash | Lang::Toml | Lang::Yaml => Some("#"),
            Lang::Json | Lang::Html | Lang::Css => None,
            _ => Some("//"),
        }
    }

    pub const ALL: [Lang; 14] = [Lang::Rust, Lang::Python, Lang::JavaScript, Lang::TypeScript, Lang::Tsx, Lang::Json, Lang::Bash, Lang::C, Lang::Cpp, Lang::Go, Lang::Html, Lang::Css, Lang::Toml, Lang::Yaml];

    pub fn name(self) -> &'static str {
        match self {
            Lang::Rust => "Rust",
            Lang::Python => "Python",
            Lang::JavaScript => "JavaScript",
            Lang::TypeScript => "TypeScript",
            Lang::Tsx => "TSX",
            Lang::Json => "JSON",
            Lang::Bash => "Shell",
            Lang::C => "C",
            Lang::Cpp => "C++",
            Lang::Go => "Go",
            Lang::Html => "HTML",
            Lang::Css => "CSS",
            Lang::Toml => "TOML",
            Lang::Yaml => "YAML",
        }
    }

    /// The language a file is, by its name.
    pub fn for_file(name: &str) -> Option<Lang> {
        let lower = name.to_lowercase();
        let ext = lower.rsplit_once('.').map(|(_, e)| e).unwrap_or("");
        Some(match ext {
            "rs" => Lang::Rust,
            "py" | "pyw" | "pyi" => Lang::Python,
            "js" | "mjs" | "cjs" | "jsx" => Lang::JavaScript,
            "ts" | "mts" | "cts" => Lang::TypeScript,
            "tsx" => Lang::Tsx,
            "json" | "jsonc" | "geojson" => Lang::Json,
            "sh" | "bash" | "zsh" | "ksh" => Lang::Bash,
            "c" | "h" => Lang::C,
            "cpp" | "cc" | "cxx" | "c++" | "hpp" | "hh" | "hxx" | "h++" | "ipp" | "tpp" | "inl" => Lang::Cpp,
            "go" => Lang::Go,
            "html" | "htm" | "xhtml" => Lang::Html,
            "css" => Lang::Css,
            "toml" => Lang::Toml,
            "yaml" | "yml" => Lang::Yaml,
            _ => match lower.as_str() {
                ".bashrc" | ".zshrc" | ".profile" | "pkgbuild" => Lang::Bash,
                "cargo.lock" => Lang::Toml,
                _ => return None,
            },
        })
    }

    /// The grammar, for the trees folding and Expand Selection read (`structure.rs`).
    pub fn grammar(self) -> tree_sitter::Language {
        self.parts().0.into()
    }

    fn config(self) -> Option<HighlightConfiguration> {
        let (lang, name, hl) = self.parts();
        let mut c = HighlightConfiguration::new(lang.into(), name, &hl, "", "").ok()?;
        c.configure(NAMES);
        Some(c)
    }

    /// The grammar, its name and its highlight query.
    fn parts(self) -> (tree_sitter_language::LanguageFn, &'static str, String) {
        match self {
            Lang::Rust => (tree_sitter_rust::LANGUAGE, "rust", tree_sitter_rust::HIGHLIGHTS_QUERY.into()),
            Lang::Python => (tree_sitter_python::LANGUAGE, "python", tree_sitter_python::HIGHLIGHTS_QUERY.into()),
            Lang::JavaScript => (tree_sitter_javascript::LANGUAGE, "javascript", format!("{}\n{}", tree_sitter_javascript::HIGHLIGHT_QUERY, tree_sitter_javascript::JSX_HIGHLIGHT_QUERY)),
            // TypeScript's queries add to JavaScript's.
            Lang::TypeScript => (tree_sitter_typescript::LANGUAGE_TYPESCRIPT, "typescript", format!("{}\n{}", tree_sitter_typescript::HIGHLIGHTS_QUERY, tree_sitter_javascript::HIGHLIGHT_QUERY)),
            Lang::Tsx => (tree_sitter_typescript::LANGUAGE_TSX, "tsx", format!("{}\n{}\n{}", tree_sitter_typescript::HIGHLIGHTS_QUERY, tree_sitter_javascript::HIGHLIGHT_QUERY, tree_sitter_javascript::JSX_HIGHLIGHT_QUERY)),
            Lang::Json => (tree_sitter_json::LANGUAGE, "json", tree_sitter_json::HIGHLIGHTS_QUERY.into()),
            Lang::Bash => (tree_sitter_bash::LANGUAGE, "bash", tree_sitter_bash::HIGHLIGHT_QUERY.into()),
            Lang::C => (tree_sitter_c::LANGUAGE, "c", tree_sitter_c::HIGHLIGHT_QUERY.into()),
            // C++'s queries add to C's.
            Lang::Cpp => (tree_sitter_cpp::LANGUAGE, "cpp", format!("{}\n{}", tree_sitter_cpp::HIGHLIGHT_QUERY, tree_sitter_c::HIGHLIGHT_QUERY)),
            Lang::Go => (tree_sitter_go::LANGUAGE, "go", tree_sitter_go::HIGHLIGHTS_QUERY.into()),
            Lang::Html => (tree_sitter_html::LANGUAGE, "html", tree_sitter_html::HIGHLIGHTS_QUERY.into()),
            Lang::Css => (tree_sitter_css::LANGUAGE, "css", tree_sitter_css::HIGHLIGHTS_QUERY.into()),
            Lang::Toml => (tree_sitter_toml_ng::LANGUAGE, "toml", tree_sitter_toml_ng::HIGHLIGHTS_QUERY.into()),
            Lang::Yaml => (tree_sitter_yaml::LANGUAGE, "yaml", tree_sitter_yaml::HIGHLIGHTS_QUERY.into()),
        }
    }
}

/// The grammars, set up once (on first use) and kept.
fn configs() -> &'static HashMap<Lang, HighlightConfiguration> {
    static C: OnceLock<HashMap<Lang, HighlightConfiguration>> = OnceLock::new();
    C.get_or_init(|| Lang::ALL.iter().filter_map(|l| l.config().map(|c| (*l, c))).collect())
}

/// Each grammar's highlight query, with the name in `NAMES` each of its captures stands for:
/// the one that shares the most parts with it, as tree-sitter's highlighter picks
/// (`function.method.call` is `function.method`). None for captures it doesn't color.
struct Highlights {
    query: tree_sitter::Query,
    names: Vec<Option<&'static str>>,
}

fn highlights(lang: Lang) -> Option<&'static Highlights> {
    static H: OnceLock<HashMap<Lang, Highlights>> = OnceLock::new();
    H.get_or_init(|| {
        Lang::ALL
            .iter()
            .filter_map(|l| {
                let query = tree_sitter::Query::new(&l.grammar(), &l.parts().2).ok()?;
                let names = query
                    .capture_names()
                    .iter()
                    .map(|capture| {
                        let parts: Vec<&str> = capture.split('.').collect();
                        NAMES.iter().filter(|n| n.split('.').all(|p| parts.contains(&p))).max_by_key(|n| n.split('.').count()).copied()
                    })
                    .collect();
                Some((*l, Highlights { query, names }))
            })
            .collect()
    })
    .get(&lang)
}

/// The colored byte ranges of `text` within `bytes`, from its `tree`: in order, apart, and
/// cut to `bytes`. Code that starts before `bytes` (a comment, a string over several lines)
/// still colors the part inside them. The colors are the ones tree-sitter's own highlighter
/// gives: where several patterns capture the same node, the last wins, and a capture that
/// starts inside another paints over it.
pub fn colored(tree: &tree_sitter::Tree, text: &str, bytes: Range<usize>, lang: Lang, colors: &Colors) -> Vec<(Range<usize>, Color32)> {
    use streaming_iterator::StreamingIterator;
    let Some(h) = highlights(lang) else { return Vec::new() };
    let mut cursor = tree_sitter::QueryCursor::new();
    cursor.set_byte_range(bytes.clone());
    let mut found: Vec<(Range<usize>, Color32)> = Vec::new();
    // The node of the last capture, and whether it put a range in `found`.
    let mut last: Option<(usize, bool)> = None;
    let mut captures = cursor.captures(&h.query, tree.root_node(), text.as_bytes());
    while let Some((m, i)) = captures.next() {
        let c = m.captures()[*i];
        if let Some((node, pushed)) = last
            && node == c.node.id()
            && pushed
        {
            found.pop();
        }
        let r = c.node.byte_range();
        let r = r.start.max(bytes.start)..r.end.min(bytes.end);
        let color = h.names[c.index as usize].filter(|_| r.start < r.end).map(|name| color(name, colors));
        if let Some(color) = color {
            found.push((r, color));
        }
        last = Some((c.node.id(), color.is_some()));
    }
    // In the order they came, as the highlighter stacks them: by where they start, and where
    // two start together, by the order of their patterns, the later on top.
    let mut ink: Vec<Option<Color32>> = vec![None; bytes.len()];
    for (r, c) in found {
        ink[r.start - bytes.start..r.end - bytes.start].fill(Some(c));
    }
    let mut out: Vec<(Range<usize>, Color32)> = Vec::new();
    for (i, c) in ink.into_iter().enumerate() {
        let at = bytes.start + i;
        match (out.last_mut(), c) {
            (_, None) => {}
            (Some((r, last)), Some(c)) if r.end == at && *last == c => r.end = at + 1,
            (_, Some(c)) => out.push((at..at + 1, c)),
        }
    }
    out
}

/// The whole of `text` parsed, for a small file shown before its tab's own tree is ready.
pub fn parse(text: &str, lang: Lang) -> Option<tree_sitter::Tree> {
    let mut p = tree_sitter::Parser::new();
    p.set_language(&lang.grammar()).ok()?;
    p.parse(text, None)
}

/// The color of a capture.
fn color(name: &str, c: &Colors) -> Color32 {
    let head = name.split('.').next().unwrap_or(name);
    match (head, name) {
        ("comment", _) => c.comment,
        (_, "variable.builtin") | ("keyword" | "label" | "tag", _) => c.keyword,
        ("string" | "escape" | "character", _) => c.string,
        ("number" | "float" | "boolean" | "constant", _) => c.number,
        ("function" | "constructor", _) => c.function,
        ("type" | "attribute" | "module", _) => c.type_,
        ("punctuation" | "operator", _) => c.punct,
        _ => c.text,
    }
}

/// Colored byte ranges of `text`, by tree-sitter (None when it has no grammar for `lang`).
#[cfg(test)]
pub fn spans(text: &str, lang: Lang, colors: &Colors) -> Option<Vec<(Range<usize>, Color32)>> {
    spans_unless(text, lang, colors, None)
}

/// [`spans`], giving up (None) once `cancel` is set.
fn spans_unless(text: &str, lang: Lang, colors: &Colors, cancel: Option<&AtomicUsize>) -> Option<Vec<(Range<usize>, Color32)>> {
    let config = configs().get(&lang)?;
    let mut hl = Highlighter::new();
    let events = hl.highlight(config, text.as_bytes(), None, cancel, |_| None).ok()?;
    let mut out = Vec::new();
    let mut stack: Vec<Color32> = Vec::new();
    for ev in events {
        match ev.ok()? {
            HighlightEvent::HighlightStart(h) => stack.push(color(NAMES.get(h.0).copied().unwrap_or(""), colors)),
            HighlightEvent::HighlightEnd => {
                stack.pop();
            }
            HighlightEvent::Source { start, end } => out.push((start..end, stack.last().copied().unwrap_or(colors.text))),
        }
    }
    Some(out)
}

/// `base`'s colors on `text`, an edit of `base`'s text: runs before the change stay, runs after
/// it move along with it, and what was typed takes the color of the run it carries on from.
pub(crate) fn shifted(base: &LayoutJob, text: &str, font: &FontId, plain: Color32) -> LayoutJob {
    let (old, new) = (base.text.as_bytes(), text.as_bytes());
    // What's the same at the start and at the end, in whole characters (the same bytes end a
    // character in both texts).
    let mut pre = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    while !text.is_char_boundary(pre) {
        pre -= 1;
    }
    let room = old.len().min(new.len()) - pre;
    let mut suf = old.iter().rev().zip(new.iter().rev()).take(room).take_while(|(a, b)| a == b).count();
    while !text.is_char_boundary(new.len() - suf) {
        suf -= 1;
    }
    let (old_end, new_end) = (old.len() - suf, new.len() - suf);
    let mut j = LayoutJob { text: text.to_string(), sections: Vec::with_capacity(base.sections.len() + 2), ..Default::default() };
    let mut covered = 0;
    // The old runs are joined already: only same-colored neighbours (around the change) join.
    let mut add = |j: &mut LayoutJob, r: Range<usize>, c: Color32| {
        let r = r.start.max(covered)..r.end.min(text.len());
        if r.start >= r.end {
            return;
        }
        for (r, c) in [(covered..r.start, plain), (r.clone(), c)] {
            if r.is_empty() {
                continue;
            }
            match j.sections.last_mut() {
                Some(last) if last.format.color == c => last.byte_range.end.0 = r.end,
                _ => j.sections.push(section(r, c, font)),
            }
        }
        covered = r.end;
    };
    let mut typed = plain;
    for s in &base.sections {
        let (a, b) = (s.byte_range.start.0, s.byte_range.end.0);
        if a < pre {
            add(&mut j, a..b.min(pre), s.format.color);
            if b >= pre {
                typed = s.format.color;
            }
        }
    }
    add(&mut j, pre..new_end, typed);
    for s in &base.sections {
        let (a, b) = (s.byte_range.start.0, s.byte_range.end.0);
        if b > old_end {
            add(&mut j, a.max(old_end) - old_end + new_end..b - old_end + new_end, s.format.color);
        }
    }
    // Anything the old runs didn't reach.
    add(&mut j, 0..text.len(), plain);
    j
}

fn plain(text: &str, font: &FontId, color: Color32) -> LayoutJob {
    let mut j = LayoutJob::default();
    j.append(text, 0.0, eframe::egui::TextFormat { font_id: font.clone(), color, ..Default::default() });
    j
}

/// Larger files are shown plain: parsing one takes seconds, and its tree a lot of memory.
pub const MAX_HIGHLIGHT: usize = 8_000_000;

pub(crate) fn build(text: &str, name: &str, pick: Pick, colors: &Colors, font: &FontId, cancel: Option<&AtomicUsize>) -> LayoutJob {
    let plain = || plain(text, font, colors.text);
    if text.len() > MAX_HIGHLIGHT || pick == Pick::Plain {
        return plain();
    }
    let lang = match pick {
        Pick::Lang(l) => Some(l),
        _ => detect(name, text),
    };
    if let Some(lang) = lang
        && let Some(sp) = spans_unless(text, lang, colors, cancel)
    {
        let mut j = LayoutJob { text: text.to_string(), ..Default::default() };
        let mut covered = 0;
        for (r, c) in sp {
            if r.start < covered || r.end > text.len() || !text.is_char_boundary(r.start) || !text.is_char_boundary(r.end) {
                continue;
            }
            if r.start > covered {
                push(&mut j, text, covered..r.start, colors.text, font);
            }
            push(&mut j, text, r.clone(), c, font);
            covered = r.end;
        }
        if covered < text.len() {
            push(&mut j, text, covered..text.len(), colors.text, font);
        }
        return j;
    }
    if lang.is_some() {
        return plain();
    }
    // Everything else: the shared highlighter.
    let mut j = highlight::layout(text, name, colors, font.clone());
    j.wrap = Default::default();
    j
}

/// Add a colored run, joined to the one before when it can be: the same color, or either of
/// them only spaces and line breaks (whose color doesn't show). Fewer, longer runs lay out and
/// compare quicker; a source file has about one run per token otherwise.
fn push(j: &mut LayoutJob, text: &str, r: Range<usize>, color: Color32, font: &FontId) {
    let blank = |r: Range<usize>| text.as_bytes()[r].iter().all(u8::is_ascii_whitespace);
    if let Some(last) = j.sections.last_mut()
        && last.byte_range.end.0 == r.start
    {
        if last.format.color == color || blank(r.clone()) {
            last.byte_range.end.0 = r.end;
            return;
        }
        if blank(last.byte_range.start.0..last.byte_range.end.0) {
            last.format.color = color;
            last.byte_range.end.0 = r.end;
            return;
        }
    }
    j.sections.push(section(r, color, font));
}

fn section(r: Range<usize>, color: Color32, font: &FontId) -> eframe::egui::text::LayoutSection {
    eframe::egui::text::LayoutSection {
        leading_space: 0.0,
        byte_range: eframe::egui::text::ByteIndex(r.start)..eframe::egui::text::ByteIndex(r.end),
        format: eframe::egui::TextFormat { font_id: font.clone(), color, ..Default::default() },
    }
}

/// The language shown in the status bar.
pub fn language_name(name: &str) -> &'static str {
    if let Some(l) = Lang::for_file(name) {
        return l.name();
    }
    let lower = name.to_lowercase();
    match lower.rsplit_once('.').map(|(_, e)| e).unwrap_or("") {
        "md" | "markdown" => "Markdown",
        "java" => "Java",
        "kt" | "kts" => "Kotlin",
        "cs" => "C#",
        "rb" => "Ruby",
        "php" => "PHP",
        "lua" => "Lua",
        "sql" => "SQL",
        "xml" | "svg" => "XML",
        "ini" | "conf" | "cfg" => "Config",
        "txt" | "" => "Plain text",
        _ => "Text",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn colors() -> Colors {
        highlight::colors(Color32::WHITE, Color32::BLACK, Color32::from_rgb(200, 100, 255), Color32::from_rgb(100, 200, 255), Color32::from_rgb(255, 200, 100))
    }

    #[test]
    fn every_grammar_loads_and_colors_code() {
        let c = colors();
        for (lang, src) in [
            (Lang::Rust, "fn main() { let x = 1; // hi\n}"),
            (Lang::Python, "def f(x):\n    return 'a'  # hi\n"),
            (Lang::JavaScript, "const x = 'a'; // hi\nfunction f() {}"),
            (Lang::TypeScript, "let x: number = 1; // hi"),
            (Lang::Tsx, "const x = <div>hi</div>;"),
            (Lang::Json, "{\"a\": 1, \"b\": true}"),
            (Lang::Bash, "echo \"hi\" # hi\n"),
            (Lang::C, "int main(void) { return 0; } /* hi */"),
            (Lang::Cpp, "namespace a { template <class T> struct B { int f() const { return 0; } }; } // hi"),
            (Lang::Go, "package main\nfunc main() {} // hi"),
            (Lang::Html, "<p class=\"a\">hi</p>"),
            (Lang::Css, "a { color: red; }"),
            (Lang::Toml, "[a]\nb = 1 # hi\n"),
            (Lang::Yaml, "a: 1 # hi\n"),
        ] {
            let s = spans(src, lang, &c).unwrap_or_else(|| panic!("{} didn't load", lang.name()));
            assert!(s.iter().any(|(_, col)| *col != c.text), "{} colored nothing", lang.name());
            assert_eq!(s.last().unwrap().0.end, src.len(), "{} didn't cover the text", lang.name());
        }
        let r = spans("fn main() {} // note", Lang::Rust, &c).unwrap();
        assert!(r.iter().any(|(rg, col)| &"fn main() {} // note"[rg.clone()] == "fn" && *col == c.keyword));
        assert!(r.iter().any(|(rg, col)| "fn main() {} // note"[rg.clone()].contains("note") && *col == c.comment));
    }

    /// Coloring part of a file from its tree gives the colors tree-sitter's own highlighter gives
    /// the whole file.
    #[test]
    fn colors_from_the_tree_match_the_highlighter() {
        let c = colors();
        let samples = [
            (Lang::Rust, "//! Doc.\nuse std::collections::HashMap;\n#[derive(Debug)]\npub struct A<'a> { x: &'a str, n: u32 }\nimpl A<'_> {\n    pub fn f(&self) -> Option<u32> { let s = \"hi\\n\"; println!(\"{s}\"); Some(self.n + 1) } // end\n}\nconst B: f64 = 1.5e3;\nmacro_rules! m { () => {} }\n"),
            (Lang::Cpp, "// The word counter.\n#include <iostream>\n#include <map>\nnamespace hello {\ntemplate <class T>\nclass Counter {\npublic:\n    void add(const std::string& word) {\n        if (word.empty()) { return; }\n        counts_[word] += 1;\n    }\nprivate:\n    std::map<std::string, int> counts_;\n};\n}  // namespace hello\nint main() { hello::Counter<int> c; return 0; }\n"),
            (Lang::C, "#include <stdio.h>\n/* block */\nstruct node { int v; struct node *next; };\nstatic int f(int a) { return a ? 1 : 0x1f; }\n#define N 10\nint main(void) { printf(\"%d\\n\", f(N)); }\n"),
            (Lang::Python, "import os\n@dec\nclass A(B):\n    def f(self, x=1):\n        '''doc'''\n        return f\"{x}\" if x else None  # hi\n"),
            (Lang::JavaScript, "import x from 'y';\nexport function f(a) { const b = `t${a}`; return <div class=\"q\">{b}</div>; } // c\n"),
            (Lang::TypeScript, "interface A { x: number }\ntype B = A | null;\nfunction f<T>(a: T): T { return a as T; }\n"),
            (Lang::Bash, "#!/bin/bash\nset -e\nif [ -z \"$1\" ]; then\n  echo \"usage\" # hi\nfi\nfor f in *.rs; do cargo build --release; done\n"),
            (Lang::Go, "package main\nimport \"fmt\"\nfunc main() { x := 1; fmt.Println(x) } // c\n"),
            (Lang::Html, "<!DOCTYPE html>\n<html><head><link rel=\"stylesheet\" href=\"a.css\"></head><body><!-- c --><p>hi</p></body></html>\n"),
            (Lang::Css, "body { font-family: sans-serif; margin: 2rem; }\n.a > b:hover { color: #fff; }\n"),
            (Lang::Json, "{\"a\": [1, 2.5, true, null], \"b\": {\"c\": \"d\"}}\n"),
            (Lang::Toml, "[package]\nname = \"a\"\nversion = \"0.1.0\" # c\n[dependencies]\nx = { version = \"1\" }\n"),
            (Lang::Yaml, "a: 1 # c\nb:\n  - x\n  - \"y\"\n"),
        ];
        for (lang, src) in samples {
            let mut want = vec![c.text; src.len()];
            for (r, col) in spans(src, lang, &c).unwrap() {
                want[r].fill(col);
            }
            let tree = parse(src, lang).unwrap();
            // Colored a line at a time, as the editor does near the screen.
            let mut got = vec![c.text; src.len()];
            let mut at = 0;
            for line in src.split_inclusive('\n') {
                for (r, col) in colored(&tree, src, at..at + line.len(), lang, &c) {
                    got[r].fill(col);
                }
                at += line.len();
            }
            for (i, (w, g)) in want.iter().zip(&got).enumerate() {
                let blank = src.as_bytes()[i].is_ascii_whitespace();
                assert!(w == g || blank, "{}: byte {i} ({:?}) is {g:?}, the highlighter says {w:?}", lang.name(), &src[src.floor_char_boundary(i.saturating_sub(10))..src.floor_char_boundary((i + 10).min(src.len()))]);
            }
        }
    }

    #[test]
    fn runs_join_across_spaces_and_keep_their_colors() {
        let c = colors();
        let text = "fn main() {\n    let x = 1; // hi\n}\n";
        let j = build(text, "a.rs", Pick::Auto, &c, &FontId::monospace(14.0), None);
        // Every byte is in exactly one run, in order.
        let mut at = 0;
        for s in &j.sections {
            assert_eq!(s.byte_range.start.0, at);
            at = s.byte_range.end.0;
        }
        assert_eq!(at, text.len());
        let color_of = |word: &str| {
            let i = text.find(word).unwrap();
            j.sections.iter().find(|s| s.byte_range.start.0 <= i && i < s.byte_range.end.0).unwrap().format.color
        };
        assert_eq!(color_of("fn"), c.keyword);
        assert_eq!(color_of("let"), c.keyword);
        assert_eq!(color_of("// hi"), c.comment);
        // Spaces never start a run of their own.
        assert!(j.sections.iter().all(|s| !text[s.byte_range.start.0..s.byte_range.end.0].trim().is_empty()));
    }

    /// Every byte in exactly one run, in order.
    fn covers(j: &LayoutJob) {
        let mut at = 0;
        for s in &j.sections {
            assert_eq!(s.byte_range.start.0, at, "runs of {:?}", j.text);
            assert!(s.byte_range.end.0 > at);
            at = s.byte_range.end.0;
        }
        assert_eq!(at, j.text.len());
    }

    fn color_at(j: &LayoutJob, word: &str) -> Color32 {
        let i = j.text.find(word).unwrap();
        j.sections.iter().find(|s| s.byte_range.start.0 <= i && i < s.byte_range.end.0).unwrap().format.color
    }

    #[test]
    fn colors_move_along_past_an_edit() {
        let c = colors();
        let font = FontId::monospace(14.0);
        let before = "fn main() {\n    let x = \"héllo\"; // hi\n}\n";
        let base = build(before, "a.rs", Pick::Auto, &c, &font, None);
        let edits = [
            // Typing in the middle, deleting, a multibyte character, at either end, all of it.
            before.replace("let x", "let xyz"),
            before.replace("let x = ", ""),
            before.replace("héllo", "hé€llo"),
            format!("// top\n{before}"),
            format!("{before}fn more() {{}}\n"),
            String::new(),
            "something else entirely".to_string(),
        ];
        for after in &edits {
            let j = shifted(&base, after, &font, c.text);
            assert_eq!(&j.text, after);
            if !after.is_empty() {
                covers(&j);
            }
            for (word, col) in [("fn main", c.keyword), ("// hi", c.comment), ("}", c.punct)] {
                if after.contains(word) {
                    assert_eq!(color_at(&j, word), col, "{word:?} in {after:?}");
                }
            }
        }
        // What's typed carries on the run before it.
        let j = shifted(&base, &before.replace("// hi", "// hi there"), &font, c.text);
        assert_eq!(color_at(&j, "there"), c.comment);
    }

    #[test]
    fn languages_by_file_name() {
        assert_eq!(Lang::for_file("main.RS"), Some(Lang::Rust));
        assert_eq!(Lang::for_file("Cargo.lock"), Some(Lang::Toml));
        assert_eq!(Lang::for_file("README.md"), None);
        assert_eq!(language_name("README.md"), "Markdown");
        assert_eq!(Lang::for_file("widget.cc"), Some(Lang::Cpp));
        assert_eq!(Lang::for_file("widget.HPP"), Some(Lang::Cpp));
        assert_eq!(language_name("widget.cxx"), "C++");
        // A header is C unless its top says C++.
        assert_eq!(detect("list.h", "struct node { int v; };\n"), Some(Lang::C));
        assert_eq!(detect("list.h", "#pragma once\nnamespace rivet {\nclass List;\n}\n"), Some(Lang::Cpp));
    }
}

