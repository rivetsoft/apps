//! Language servers (LSP): completion and errors from the server a language has installed
//! (rust-analyzer, clangd, pyright, typescript-language-server, gopls…). Each runs as its own
//! program, talked to over its standard input and output; nothing is downloaded.

use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::syntax::Lang;

/// The servers tried for a language, first found wins: (program, arguments, install hint).
fn candidates(lang: Lang) -> &'static [(&'static str, &'static [&'static str])] {
    match lang {
        Lang::Rust => &[("rust-analyzer", &[])],
        Lang::Python => &[("pyright-langserver", &["--stdio"]), ("basedpyright-langserver", &["--stdio"]), ("pylsp", &[]), ("jedi-language-server", &[])],
        Lang::JavaScript | Lang::TypeScript | Lang::Tsx => &[("typescript-language-server", &["--stdio"])],
        Lang::Go => &[("gopls", &[])],
        Lang::C | Lang::Cpp => &[("clangd", &[])],
        Lang::Bash => &[("bash-language-server", &["start"])],
        Lang::Json => &[("vscode-json-language-server", &["--stdio"])],
        Lang::Html => &[("vscode-html-language-server", &["--stdio"])],
        Lang::Css => &[("vscode-css-language-server", &["--stdio"])],
        Lang::Toml => &[("taplo", &["lsp", "stdio"])],
        Lang::Yaml => &[("yaml-language-server", &["--stdio"])],
    }
}

/// What to install for a language without a server.
pub fn install_hint(lang: Lang) -> &'static str {
    match lang {
        Lang::Rust => "rust-analyzer (rustup component add rust-analyzer)",
        Lang::Python => "pyright or python-lsp-server",
        Lang::JavaScript | Lang::TypeScript | Lang::Tsx => "typescript-language-server",
        Lang::Go => "gopls",
        Lang::C | Lang::Cpp => "clangd",
        Lang::Bash => "bash-language-server",
        Lang::Json | Lang::Html | Lang::Css => "vscode-langservers-extracted",
        Lang::Toml => "taplo",
        Lang::Yaml => "yaml-language-server",
    }
}

pub(crate) fn language_id(lang: Lang) -> &'static str {
    match lang {
        Lang::Rust => "rust",
        Lang::Python => "python",
        Lang::JavaScript => "javascript",
        Lang::TypeScript => "typescript",
        Lang::Tsx => "typescriptreact",
        Lang::Json => "json",
        Lang::Bash => "shellscript",
        Lang::C => "c",
        Lang::Cpp => "cpp",
        Lang::Go => "go",
        Lang::Html => "html",
        Lang::Css => "css",
        Lang::Toml => "toml",
        Lang::Yaml => "yaml",
    }
}

/// A program on the PATH (and the usual per-user folders a desktop launcher may leave out).
fn find_program(name: &str) -> Option<PathBuf> {
    let home = rivet_xdg::places::home();
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default();
    for extra in [".cargo/bin", ".local/bin", "go/bin", ".npm-global/bin", ".bun/bin", ".deno/bin"] {
        dirs.push(home.join(extra));
    }
    dirs.into_iter().map(|d| d.join(name)).find(|p| p.is_file())
}

// ---------------------------------------------------------------- positions and addresses

/// A file's address for the server (`file:///…`, odd characters escaped).
pub fn uri(p: &Path) -> String {
    let mut out = String::from("file://");
    for b in p.to_string_lossy().bytes() {
        if b.is_ascii_alphanumeric() || b"/-._~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub fn path_of(uri: &str) -> Option<PathBuf> {
    let rest = uri.strip_prefix("file://")?;
    let bytes = rest.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let Ok(b) = u8::from_str_radix(&rest[i + 1..i + 3], 16)
        {
            out.push(b);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    Some(PathBuf::from(String::from_utf8_lossy(&out).into_owned()))
}

/// A character index in `text` as the server's (line, character): UTF-8 bytes or UTF-16 units.
pub fn to_pos(text: &str, ch: usize, utf8: bool) -> (u32, u32) {
    let (mut line, mut col) = (0u32, 0u32);
    for c in text.chars().take(ch) {
        if c == '\n' {
            line += 1;
            col = 0;
        } else {
            col += if utf8 { c.len_utf8() } else { c.len_utf16() } as u32;
        }
    }
    (line, col)
}

/// The server's (line, character) as a character index in `text` (clamped to the line).
pub fn from_pos(text: &str, line: u32, col: u32, utf8: bool) -> usize {
    let mut idx = 0usize;
    let mut l = 0u32;
    let mut it = text.chars().peekable();
    while l < line {
        match it.next() {
            Some('\n') => {
                l += 1;
                idx += 1;
            }
            Some(_) => idx += 1,
            None => return idx,
        }
    }
    let mut units = 0u32;
    while units < col {
        match it.next() {
            Some('\n') | None => break,
            Some(c) => {
                units += if utf8 { c.len_utf8() } else { c.len_utf16() } as u32;
                idx += 1;
            }
        }
    }
    idx
}

// ---------------------------------------------------------------- what comes back

/// One suggestion.
#[derive(Clone, Debug)]
pub struct Item {
    pub label: String,
    pub detail: String,
    /// LSP's kind number (3 function, 6 variable, 7 class, 14 keyword…); 0 for a word of the file.
    pub kind: u32,
    pub insert: String,
    /// The text it's matched against.
    pub filter: String,
    pub sort: String,
    /// The server's range to replace: (line, character) start and end.
    pub range: Option<((u32, u32), (u32, u32))>,
    /// `insert` is a snippet, with tab stops (`$1`, `${2:name}`, `$0`).
    pub snippet: bool,
    /// Other changes that come with it, such as an import at the top of the file.
    pub extra: Vec<TextEdit>,
    /// The characters it takes the place of, when a plugin gave them (in place of `range`).
    pub chars: Option<(usize, usize)>,
    /// The documentation, as markdown (filled in by a resolve when the server sends it later).
    pub doc: String,
    /// The item as the server sent it, to ask for the rest (`completionItem/resolve`); Null once
    /// asked, or when there's nothing to ask.
    pub raw: Value,
}

/// A change the server asks for: (line, character) start and end, and the new text.
#[derive(Clone, Debug, PartialEq)]
pub struct TextEdit {
    pub start: (u32, u32),
    pub end: (u32, u32),
    pub text: String,
}

/// What the server says about the call being typed: its label, where each parameter is in the
/// label (character ranges), which one the cursor is on, and the documentation (markdown).
#[derive(Clone, Debug, PartialEq)]
pub struct Signature {
    pub label: String,
    pub params: Vec<(usize, usize)>,
    pub active: Option<usize>,
    pub doc: String,
    /// "1 of 3" when there are overloads.
    pub count: (usize, usize),
}

/// A problem the server found.
#[derive(Clone, Debug)]
pub struct Diag {
    pub start: (u32, u32),
    pub end: (u32, u32),
    /// 1 error, 2 warning, 3 information, 4 hint.
    pub severity: u8,
    pub message: String,
    /// As the server sent it, to hand back when asking for quick fixes.
    pub raw: Value,
}

/// Changes to one file.
#[derive(Clone, Debug, PartialEq)]
pub struct FileEdit {
    pub path: PathBuf,
    pub edits: Vec<TextEdit>,
}

/// A quick fix or refactoring the server offers: its title and kind, and its changes, or a
/// command for the server to run (which sends the changes back), or neither yet (ask with
/// `Lsp::resolve_action`).
#[derive(Clone, Debug)]
pub struct Action {
    pub title: String,
    pub kind: String,
    pub preferred: bool,
    pub edit: Option<Vec<FileEdit>>,
    pub command: Option<Value>,
    pub raw: Value,
}

pub enum Event {
    /// `incomplete`: the server's list is partial and should be asked for again as typing goes
    /// on. `failed`: an error came back instead (often the server still loading the project).
    Completion { seq: u64, items: Vec<Item>, incomplete: bool, failed: bool },
    /// The rest of a suggestion: its documentation (markdown) and detail.
    Resolved { seq: u64, doc: String, detail: String },
    /// Help for the call being typed (None: not in a call).
    Signature { seq: u64, help: Option<Signature> },
    /// Where something is defined, or used.
    Places { seq: u64, places: Vec<Place> },
    /// Changes the server worked out for a question (a rename, or a quick fix asked about).
    Edit { seq: u64, edit: Vec<FileEdit> },
    /// A file's formatting changes.
    Formatted { seq: u64, edits: Vec<TextEdit> },
    /// The quick fixes and refactorings offered at a place.
    Actions { seq: u64, actions: Vec<Action> },
    /// Changes the server asks for on its own (after running a command).
    ServerEdit { edit: Vec<FileEdit> },
    /// A question failed: the server's message.
    Refused { seq: u64, message: String },
    /// What the server says about what's under the pointer (markdown; empty when nothing).
    Hover { seq: u64, text: String },
}

/// A place in a file: (line, character) start and end, as the server counts.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub path: PathBuf,
    pub start: (u32, u32),
    pub end: (u32, u32),
}

/// What to ask the server about a place in the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    Definition,
    References,
    Hover,
}

fn places_from(v: &Value) -> Vec<Place> {
    let pos = |p: Option<&Value>| -> (u32, u32) { (p.and_then(|p| p.get("line")).and_then(Value::as_u64).unwrap_or(0) as u32, p.and_then(|p| p.get("character")).and_then(Value::as_u64).unwrap_or(0) as u32) };
    let one = |l: &Value| -> Option<Place> {
        // A Location (uri, range) or a LocationLink (targetUri, targetSelectionRange).
        let (u, r) = match l.get("targetUri") {
            Some(u) => (u, l.get("targetSelectionRange").or_else(|| l.get("targetRange"))?),
            None => (l.get("uri")?, l.get("range")?),
        };
        Some(Place { path: path_of(u.as_str()?)?, start: pos(r.get("start")), end: pos(r.get("end")) })
    };
    match v {
        Value::Array(a) => a.iter().filter_map(one).take(2000).collect(),
        Value::Object(_) => one(v).into_iter().collect(),
        _ => Vec::new(),
    }
}

/// Documentation as markdown: MarkupContent, a MarkedString (code in a language becomes a fenced
/// block), a plain string, or a list of them.
fn markdown_of(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Object(o) => {
            let value = o.get("value").and_then(Value::as_str).unwrap_or("");
            match o.get("language").and_then(Value::as_str) {
                Some(lang) => format!("```{lang}\n{value}\n```"),
                None if o.get("kind").and_then(Value::as_str) == Some("plaintext") => value.replace('\\', "\\\\").replace('*', "\\*").replace('_', "\\_").replace('`', "\\`"),
                None => value.to_string(),
            }
        }
        Value::Array(a) => a.iter().map(markdown_of).filter(|s| !s.trim().is_empty()).collect::<Vec<_>>().join("\n\n"),
        _ => String::new(),
    }
}

/// Hover contents as markdown.
fn hover_text(v: &Value) -> String {
    v.get("contents").map(markdown_of).unwrap_or_default().trim().to_string()
}

/// A snippet's text and tab stops: (number, start, end) as character offsets into the text, in
/// the order they come. `$1` and `${1:name}` are stops (the second with `name` put in and
/// selected), `${1|a,b|}` puts in its first choice, `$0` is where the cursor ends, and variables
/// (`$TM_FILENAME`, `${NAME:default}`) become their default, or nothing.
pub fn snippet(s: &str) -> (String, Vec<(u32, usize, usize)>) {
    fn parse(cs: &[char], i: &mut usize, until_brace: bool, out: &mut String, n: &mut usize, stops: &mut Vec<(u32, usize, usize)>) {
        while *i < cs.len() {
            let c = cs[*i];
            if until_brace && c == '}' {
                return;
            }
            if c == '\\' && *i + 1 < cs.len() && matches!(cs[*i + 1], '$' | '}' | '\\' | ',' | '|') {
                out.push(cs[*i + 1]);
                *n += 1;
                *i += 2;
                continue;
            }
            if c != '$' || *i + 1 >= cs.len() {
                out.push(c);
                *n += 1;
                *i += 1;
                continue;
            }
            let next = cs[*i + 1];
            if next.is_ascii_digit() {
                let mut j = *i + 1;
                let mut num = 0u32;
                while j < cs.len() && cs[j].is_ascii_digit() {
                    num = num.saturating_mul(10).saturating_add(cs[j] as u32 - '0' as u32);
                    j += 1;
                }
                stops.push((num, *n, *n));
                *i = j;
            } else if next == '{' {
                let mut j = *i + 2;
                let numbered = j < cs.len() && cs[j].is_ascii_digit();
                let mut num = 0u32;
                let mut name = String::new();
                while j < cs.len() && (cs[j].is_alphanumeric() || cs[j] == '_') {
                    if numbered {
                        num = num.saturating_mul(10).saturating_add(cs[j].to_digit(10).unwrap_or(0));
                    } else {
                        name.push(cs[j]);
                    }
                    j += 1;
                }
                let start = *n;
                match cs.get(j) {
                    Some(':') => {
                        *i = j + 1;
                        parse(cs, i, true, out, n, stops);
                        *i += 1;
                    }
                    Some('|') => {
                        // A choice: the first one goes in.
                        let mut k = j + 1;
                        let mut first = true;
                        while k < cs.len() && !(cs[k] == '|' && cs.get(k + 1) == Some(&'}')) {
                            if cs[k] == ',' && (k == 0 || cs[k - 1] != '\\') {
                                first = false;
                            } else if first && cs[k] != '\\' {
                                out.push(cs[k]);
                                *n += 1;
                            }
                            k += 1;
                        }
                        *i = k + 2;
                    }
                    _ => {
                        // `${1}`, or a variable with no default; skip to its brace.
                        let mut k = j;
                        while k < cs.len() && cs[k] != '}' {
                            k += 1;
                        }
                        *i = k + 1;
                    }
                }
                if numbered {
                    stops.push((num, start, *n));
                }
            } else if next.is_alphabetic() || next == '_' {
                let mut j = *i + 1;
                while j < cs.len() && (cs[j].is_alphanumeric() || cs[j] == '_') {
                    j += 1;
                }
                *i = j;
            } else {
                out.push(c);
                *n += 1;
                *i += 1;
            }
        }
    }
    let cs: Vec<char> = s.chars().collect();
    let (mut out, mut n, mut stops) = (String::new(), 0, Vec::new());
    let mut i = 0;
    parse(&cs, &mut i, false, &mut out, &mut n, &mut stops);
    (out, stops)
}

fn pos_of(p: &Value) -> Option<(u32, u32)> {
    Some((p.get("line")?.as_u64()? as u32, p.get("character")?.as_u64()? as u32))
}

fn edit_of(e: &Value) -> Option<TextEdit> {
    let r = e.get("range")?;
    Some(TextEdit { start: pos_of(r.get("start")?)?, end: pos_of(r.get("end")?)?, text: e.get("newText")?.as_str()?.to_string() })
}

fn doc_of(it: &Value) -> String {
    it.get("documentation").map(markdown_of).unwrap_or_default().trim().to_string()
}

fn signature_of(v: &Value) -> Option<Signature> {
    let sigs = v.get("signatures")?.as_array()?;
    if sigs.is_empty() {
        return None;
    }
    let k = (v.get("activeSignature").and_then(Value::as_u64).unwrap_or(0) as usize).min(sigs.len() - 1);
    let s = &sigs[k];
    let label = s.get("label")?.as_str()?.to_string();
    let chars = |byte: usize| label.char_indices().position(|(b, _)| b >= byte).unwrap_or(label.chars().count());
    let utf16_to_char = |u: u64| {
        let mut units = 0u64;
        for (i, c) in label.chars().enumerate() {
            if units >= u {
                return i;
            }
            units += c.len_utf16() as u64;
        }
        label.chars().count()
    };
    let params = s
        .get("parameters")
        .and_then(Value::as_array)
        .map(|ps| {
            ps.iter()
                .filter_map(|p| match p.get("label")? {
                    Value::String(name) => label.find(name.as_str()).map(|b| (chars(b), chars(b + name.len()))),
                    Value::Array(a) if a.len() == 2 => Some((utf16_to_char(a[0].as_u64()?), utf16_to_char(a[1].as_u64()?))),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default();
    let active = s.get("activeParameter").or_else(|| v.get("activeParameter")).and_then(Value::as_u64).map(|a| a as usize);
    Some(Signature { label, params, active, doc: doc_of(s), count: (k + 1, sigs.len()) })
}

/// The suggestions in an answer, and whether the server says the list is partial.
fn items_from(v: &Value, resolvable: bool) -> (Vec<Item>, bool) {
    let (list, incomplete) = match v {
        Value::Array(a) => (a.as_slice(), false),
        Value::Object(_) => (v.get("items").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]), v.get("isIncomplete").and_then(Value::as_bool).unwrap_or(false)),
        _ => (&[][..], false),
    };
    let items = list
        .iter()
        .take(2000)
        .filter_map(|it| {
            let label = it.get("label")?.as_str()?.to_string();
            let snippet = it.get("insertTextFormat").and_then(Value::as_u64) == Some(2);
            let (insert, range) = match it.get("textEdit") {
                Some(e) => {
                    let r = e.get("range").or_else(|| e.get("replace")).or_else(|| e.get("insert"));
                    let range = r.and_then(|r| Some((pos_of(r.get("start")?)?, pos_of(r.get("end")?)?)));
                    (e.get("newText").and_then(Value::as_str).unwrap_or(&label).to_string(), range)
                }
                None => (it.get("insertText").and_then(Value::as_str).unwrap_or(&label).to_string(), None),
            };
            let detail = it.get("detail").and_then(Value::as_str).or_else(|| it.get("labelDetails").and_then(|d| d.get("description")).and_then(Value::as_str)).unwrap_or("").lines().next().unwrap_or("").to_string();
            let doc = doc_of(it);
            Some(Item {
                filter: it.get("filterText").and_then(Value::as_str).unwrap_or(&label).to_string(),
                sort: it.get("sortText").and_then(Value::as_str).unwrap_or(&label).to_string(),
                kind: it.get("kind").and_then(Value::as_u64).unwrap_or(1) as u32,
                label: label.trim().to_string(),
                detail,
                insert,
                range,
                snippet,
                extra: it.get("additionalTextEdits").and_then(Value::as_array).map(|a| a.iter().filter_map(edit_of).collect()).unwrap_or_default(),
                chars: None,
                raw: if resolvable && doc.is_empty() { it.clone() } else { Value::Null },
                doc,
            })
        })
        .collect();
    (items, incomplete)
}

/// A WorkspaceEdit's text changes by file (`changes` or `documentChanges`; creating, renaming
/// and deleting files are left out).
fn workspace_edit(v: &Value) -> Vec<FileEdit> {
    let mut out: Vec<FileEdit> = Vec::new();
    let mut add = |u: &str, edits: &[Value]| {
        let Some(path) = path_of(u) else { return };
        let edits: Vec<TextEdit> = edits.iter().filter_map(edit_of).collect();
        match out.iter_mut().find(|f| f.path == path) {
            Some(f) => f.edits.extend(edits),
            None => out.push(FileEdit { path, edits }),
        }
    };
    if let Some(dc) = v.get("documentChanges").and_then(Value::as_array) {
        for d in dc {
            if let (Some(u), Some(e)) = (d.pointer("/textDocument/uri").and_then(Value::as_str), d.get("edits").and_then(Value::as_array)) {
                add(u, e);
            }
        }
    } else if let Some(ch) = v.get("changes").and_then(Value::as_object) {
        for (u, e) in ch {
            if let Some(e) = e.as_array() {
                add(u, e);
            }
        }
    }
    out
}

fn action_of(v: &Value) -> Option<Action> {
    let title = v.get("title")?.as_str()?.to_string();
    // A bare Command (not a CodeAction): run it.
    if v.get("command").is_some_and(Value::is_string) {
        return Some(Action { title, kind: String::new(), preferred: false, edit: None, command: Some(v.clone()), raw: Value::Null });
    }
    if v.get("disabled").is_some() {
        return None;
    }
    Some(Action { title, kind: v.get("kind").and_then(Value::as_str).unwrap_or("").to_string(), preferred: v.get("isPreferred").and_then(Value::as_bool).unwrap_or(false), edit: v.get("edit").map(workspace_edit), command: v.get("command").cloned(), raw: v.clone() })
}

/// `text` with `edits` made (their positions as the server counts, in the text before any of
/// them); edits are made from the last back, so each one's place still holds.
pub fn apply(text: &str, edits: &[TextEdit], utf8: bool) -> String {
    let mut ranges: Vec<(usize, usize, usize, &str)> = edits.iter().enumerate().map(|(i, e)| (from_pos(text, e.start.0, e.start.1, utf8), from_pos(text, e.end.0, e.end.1, utf8), i, e.text.as_str())).collect();
    // From the end back, so earlier positions stay put. Edits at the same place go in last to
    // first, which leaves them in the server's order.
    ranges.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.cmp(&a.1)).then(b.2.cmp(&a.2)));
    let mut out = text.to_string();
    for (a, b, _, with) in ranges {
        let byte = |ch: usize| out.char_indices().nth(ch).map(|(i, _)| i).unwrap_or(out.len());
        let (ba, bb) = (byte(a), byte(b.max(a)));
        out.replace_range(ba..bb, with);
    }
    out
}

/// What a server can do beyond suggestions and going places.
#[derive(Clone, Copy, Debug, Default)]
pub struct Can {
    pub rename: bool,
    pub format: bool,
    pub actions: bool,
    pub resolve_action: bool,
}

// ---------------------------------------------------------------- one server

enum Pending {
    Init,
    Completion(u64),
    Resolve(u64),
    Signature(u64),
    Places(u64),
    Hover(u64),
    Rename(u64),
    Format(u64),
    Actions(u64),
    ResolveAction(u64),
    Command,
}

pub struct Server {
    pub program: &'static str,
    /// None for a server talked to in a test.
    child: Option<Child>,
    stdin: Input,
    rx: Receiver<Option<Value>>,
    next_id: i64,
    pending: HashMap<i64, Pending>,
    /// Answered `initialize`, and when.
    pub ready: bool,
    ready_at: Option<Instant>,
    /// Work the server says it's doing (loading the project, indexing), by token, with its title.
    progress: HashMap<String, String>,
    /// It can send a suggestion's documentation later (`completionItem/resolve`).
    resolve: bool,
    /// Characters that open and update signature help ("(" ",").
    pub sig_triggers: Vec<char>,
    sig_retriggers: Vec<char>,
    /// What else it can do: rename, format, quick fixes (and send a quick fix's changes later).
    pub can: Can,
    /// Ended (or never started properly): why.
    pub failed: Option<String>,
    pub utf8: bool,
    pub triggers: Vec<char>,
    /// Open documents by address.
    docs: HashMap<String, Open>,
    /// Sent before `initialize` was answered.
    queued: Vec<Value>,
}

/// Where messages to the server go: its standard input (or a pipe, in tests).
type Input = Arc<Mutex<Box<dyn Write + Send>>>;

fn send(stdin: &Input, msg: &Value) -> bool {
    let body = msg.to_string();
    let Ok(mut w) = stdin.lock() else { return false };
    write!(w, "Content-Length: {}\r\n\r\n{body}", body.len()).and_then(|_| w.flush()).is_ok()
}

/// A document the server has open.
struct Open {
    version: i32,
    /// The edit last sent.
    sent: u64,
    /// The newest edit seen, and when.
    seen: u64,
    seen_at: Instant,
    /// When the first edit not sent yet was seen.
    waiting: Option<Instant>,
}

/// Typing sends the text once it pauses this long…
const QUIET: Duration = Duration::from_millis(250);
/// …or at least this often while it doesn't. Each send is the whole file, and the server
/// works through each one.
const MOST: Duration = Duration::from_secs(1);
/// How long after starting a server counts as still loading even when it reports nothing.
const SETTLING: Duration = Duration::from_secs(4);
/// The longest message taken from a server.
const MAX_MESSAGE: usize = 64 << 20;

impl Server {
    fn start(program: &'static str, args: &[&str], root: &Path, ctx: Option<eframe::egui::Context>) -> Result<Server, String> {
        let exe = find_program(program).ok_or_else(|| rivet_i18n::t!("lsp-not-installed", server = program))?;
        let mut child = Command::new(exe).args(args).current_dir(root).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|e| rivet_i18n::t!("lsp-start-failed", server = program, error = e.to_string()))?;
        let stdin: Box<dyn Write + Send> = Box::new(child.stdin.take().ok_or("no input")?);
        let stdout = child.stdout.take().ok_or("no output")?;
        Ok(Server::over(program, Some(child), stdin, Box::new(stdout), root, ctx))
    }

    /// A server that reads `input` and answers on `output`: `initialize` is sent at once.
    fn over(program: &'static str, child: Option<Child>, input: Box<dyn Write + Send>, output: Box<dyn Read + Send>, root: &Path, ctx: Option<eframe::egui::Context>) -> Server {
        let stdin = Arc::new(Mutex::new(input));
        let stdout = output;
        let (tx, rx): (Sender<Option<Value>>, Receiver<Option<Value>>) = channel();
        std::thread::spawn(move || {
            let mut r = BufReader::new(stdout);
            loop {
                let mut len = 0usize;
                loop {
                    let mut line = String::new();
                    match r.read_line(&mut line) {
                        Ok(0) | Err(_) => {
                            let _ = tx.send(None);
                            if let Some(c) = &ctx {
                                c.request_repaint();
                            }
                            return;
                        }
                        Ok(_) => {}
                    }
                    let l = line.trim();
                    if l.is_empty() {
                        break;
                    }
                    if let Some(v) = l.strip_prefix("Content-Length:") {
                        len = v.trim().parse().unwrap_or(usize::MAX);
                    }
                }
                // A length no answer has means the server is writing something else: stop
                // listening to it rather than set aside that much memory.
                if len > MAX_MESSAGE {
                    let _ = tx.send(None);
                    if let Some(c) = &ctx {
                        c.request_repaint();
                    }
                    return;
                }
                let mut buf = vec![0u8; len];
                if r.read_exact(&mut buf).is_err() {
                    let _ = tx.send(None);
                    return;
                }
                if let Ok(v) = serde_json::from_slice::<Value>(&buf) {
                    if tx.send(Some(v)).is_err() {
                        return;
                    }
                    // Wake the window to take it in.
                    if let Some(c) = &ctx {
                        c.request_repaint();
                    }
                }
            }
        });
        let mut s = Server {
            program,
            child,
            stdin,
            rx,
            next_id: 1,
            pending: HashMap::new(),
            ready: false,
            ready_at: None,
            progress: HashMap::new(),
            resolve: false,
            sig_triggers: Vec::new(),
            sig_retriggers: Vec::new(),
            can: Can::default(),
            failed: None,
            utf8: false,
            triggers: Vec::new(),
            docs: HashMap::new(),
            queued: Vec::new(),
        };
        let name = root.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let params = json!({
            "processId": std::process::id(),
            "clientInfo": { "name": "Rivet Edit", "version": env!("CARGO_PKG_VERSION") },
            "rootUri": uri(root),
            "rootPath": root.to_string_lossy(),
            "workspaceFolders": [{ "uri": uri(root), "name": name }],
            "capabilities": {
                "general": { "positionEncodings": ["utf-8", "utf-16"] },
                "workspace": { "configuration": true, "workspaceFolders": true, "applyEdit": true, "workspaceEdit": { "documentChanges": true } },
                "textDocument": {
                    "synchronization": { "didSave": true, "dynamicRegistration": false },
                    "completion": {
                        "completionItem": {
                            "snippetSupport": true,
                            "insertReplaceSupport": false,
                            "labelDetailsSupport": true,
                            "documentationFormat": ["markdown", "plaintext"],
                            "resolveSupport": { "properties": ["documentation", "detail"] }
                        },
                        "contextSupport": true
                    },
                    "signatureHelp": {
                        "signatureInformation": {
                            "documentationFormat": ["markdown", "plaintext"],
                            "parameterInformation": { "labelOffsetSupport": true },
                            "activeParameterSupport": true
                        },
                        "contextSupport": true
                    },
                    "publishDiagnostics": { "relatedInformation": false },
                    "definition": { "linkSupport": true },
                    "references": {},
                    "hover": { "contentFormat": ["plaintext", "markdown"] },
                    "rename": { "prepareSupport": false },
                    "formatting": {},
                    "codeAction": {
                        "codeActionLiteralSupport": { "codeActionKind": { "valueSet": ["", "quickfix", "refactor", "refactor.extract", "refactor.inline", "refactor.rewrite", "source", "source.organizeImports"] } },
                        "isPreferredSupport": true,
                        "dataSupport": true,
                        "resolveSupport": { "properties": ["edit"] }
                    }
                },
                "window": { "workDoneProgress": true }
            }
        });
        s.request_now("initialize", params, Pending::Init);
        s
    }

    /// Still loading: `initialize` not answered, work in progress, or only just ready (a server
    /// often starts loading the project a moment after it says it's ready).
    pub fn busy(&self) -> bool {
        !self.ready || !self.progress.is_empty() || self.ready_at.is_some_and(|t| t.elapsed() < SETTLING)
    }

    /// What it says it's doing, when it says.
    pub fn doing(&self) -> Option<&str> {
        self.progress.values().next().map(String::as_str)
    }

    fn request_now(&mut self, method: &str, params: Value, kind: Pending) {
        let id = self.next_id;
        self.next_id += 1;
        self.pending.insert(id, kind);
        send(&self.stdin, &json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }));
    }

    fn notify(&mut self, method: &str, params: Value) {
        let msg = json!({ "jsonrpc": "2.0", "method": method, "params": params });
        if self.ready {
            send(&self.stdin, &msg);
        } else {
            self.queued.push(msg);
        }
    }

    /// Give the server this document's latest text: `now` before a question about it, else once
    /// typing pauses. While it waits, how long until it's due.
    fn sync(&mut self, path: &Path, lang: Lang, text: &str, generation: u64, now: bool) -> Option<Duration> {
        let u = uri(path);
        let at = Instant::now();
        let Some(d) = self.docs.get_mut(&u) else {
            self.docs.insert(u.clone(), Open { version: 1, sent: generation, seen: generation, seen_at: at, waiting: None });
            self.notify("textDocument/didOpen", json!({ "textDocument": { "uri": u, "languageId": language_id(lang), "version": 1, "text": text } }));
            return None;
        };
        if d.sent == generation {
            d.waiting = None;
            return None;
        }
        if d.seen != generation {
            d.seen = generation;
            d.seen_at = at;
        }
        let waiting = *d.waiting.get_or_insert(at);
        let left = QUIET.saturating_sub(at - d.seen_at).min(MOST.saturating_sub(at - waiting));
        if !now && !left.is_zero() {
            return Some(left);
        }
        d.version += 1;
        d.sent = generation;
        d.waiting = None;
        let ver = d.version;
        self.notify("textDocument/didChange", json!({ "textDocument": { "uri": u, "version": ver }, "contentChanges": [{ "text": text }] }));
        None
    }

    /// Take in what the server sent; completions go to `out`, problems into `diags`.
    fn poll(&mut self, out: &mut Vec<Event>, diags: &mut HashMap<PathBuf, Vec<Diag>>) {
        while let Ok(msg) = self.rx.try_recv() {
            let Some(msg) = msg else {
                if self.failed.is_none() {
                    self.failed = Some(if self.ready { rivet_i18n::t!("lsp-stopped", server = self.program) } else { rivet_i18n::t!("lsp-couldnt-start", server = self.program) });
                }
                self.ready = false;
                return;
            };
            let id = msg.get("id").cloned();
            match (msg.get("method").and_then(Value::as_str), id) {
                // A question from the server: answer it (blank answers are fine).
                (Some(method), Some(id)) => {
                    if method == "workspace/applyEdit" {
                        out.push(Event::ServerEdit { edit: msg.pointer("/params/edit").map(workspace_edit).unwrap_or_default() });
                        send(&self.stdin, &json!({ "jsonrpc": "2.0", "id": id, "result": { "applied": true } }));
                        continue;
                    }
                    let result = if method == "workspace/configuration" {
                        let n = msg.pointer("/params/items").and_then(Value::as_array).map(|a| a.len()).unwrap_or(1);
                        Value::Array(vec![Value::Null; n])
                    } else if method == "workspace/workspaceFolders" {
                        Value::Array(Vec::new())
                    } else {
                        Value::Null
                    };
                    send(&self.stdin, &json!({ "jsonrpc": "2.0", "id": id, "result": result }));
                }
                (Some("textDocument/publishDiagnostics"), None) => {
                    let Some(p) = msg.pointer("/params/uri").and_then(Value::as_str).and_then(path_of) else { continue };
                    let pos = |v: Option<&Value>| -> (u32, u32) { (v.and_then(|v| v.get("line")).and_then(Value::as_u64).unwrap_or(0) as u32, v.and_then(|v| v.get("character")).and_then(Value::as_u64).unwrap_or(0) as u32) };
                    let list = msg.pointer("/params/diagnostics").and_then(Value::as_array).cloned().unwrap_or_default();
                    let ds = list
                        .iter()
                        .map(|d| Diag { start: pos(d.pointer("/range/start")), end: pos(d.pointer("/range/end")), severity: d.get("severity").and_then(Value::as_u64).unwrap_or(1) as u8, message: d.get("message").and_then(Value::as_str).unwrap_or("").to_string(), raw: d.clone() })
                        .collect();
                    diags.insert(p, ds);
                }
                (Some("$/progress"), None) => {
                    let token = match msg.pointer("/params/token") {
                        Some(Value::String(s)) => s.clone(),
                        Some(t) => t.to_string(),
                        None => continue,
                    };
                    match msg.pointer("/params/value/kind").and_then(Value::as_str) {
                        Some("begin") => {
                            let title = msg.pointer("/params/value/title").and_then(Value::as_str).unwrap_or(rivet_i18n::t!("git-working")).to_string();
                            self.progress.insert(token, title);
                        }
                        Some("end") => {
                            self.progress.remove(&token);
                        }
                        _ => {}
                    }
                }
                (Some(_), None) => {}
                (None, Some(id)) => {
                    let Some(id) = id.as_i64() else { continue };
                    match self.pending.remove(&id) {
                        Some(Pending::Init) => {
                            let caps = msg.pointer("/result/capabilities").cloned().unwrap_or(Value::Null);
                            if msg.get("error").is_some() {
                                self.failed = Some(rivet_i18n::t!("lsp-refused", server = self.program));
                                continue;
                            }
                            self.utf8 = caps.get("positionEncoding").and_then(Value::as_str) == Some("utf-8");
                            let chars = |p: &str| caps.pointer(p).and_then(Value::as_array).map(|a| a.iter().filter_map(|c| c.as_str()?.chars().next()).collect()).unwrap_or_default();
                            self.triggers = chars("/completionProvider/triggerCharacters");
                            self.resolve = caps.pointer("/completionProvider/resolveProvider").and_then(Value::as_bool).unwrap_or(false);
                            self.sig_triggers = chars("/signatureHelpProvider/triggerCharacters");
                            self.sig_retriggers = chars("/signatureHelpProvider/retriggerCharacters");
                            let has = |p: &str| caps.pointer(p).is_some_and(|v| !matches!(v, Value::Null | Value::Bool(false)));
                            self.can = Can { rename: has("/renameProvider"), format: has("/documentFormattingProvider"), actions: has("/codeActionProvider"), resolve_action: caps.pointer("/codeActionProvider/resolveProvider").and_then(Value::as_bool).unwrap_or(false) };
                            send(&self.stdin, &json!({ "jsonrpc": "2.0", "method": "initialized", "params": {} }));
                            self.ready = true;
                            self.ready_at = Some(Instant::now());
                            for m in std::mem::take(&mut self.queued) {
                                send(&self.stdin, &m);
                            }
                        }
                        Some(Pending::Completion(seq)) => {
                            let (items, incomplete) = msg.get("result").map(|r| items_from(r, self.resolve)).unwrap_or_default();
                            out.push(Event::Completion { seq, items, incomplete, failed: msg.get("error").is_some() });
                        }
                        Some(Pending::Resolve(seq)) => {
                            let r = msg.get("result").cloned().unwrap_or(Value::Null);
                            let detail = r.get("detail").and_then(Value::as_str).unwrap_or("").to_string();
                            out.push(Event::Resolved { seq, doc: doc_of(&r), detail });
                        }
                        Some(Pending::Rename(seq) | Pending::Format(seq) | Pending::Actions(seq) | Pending::ResolveAction(seq)) if msg.get("error").is_some() => {
                            let message = msg.pointer("/error/message").and_then(Value::as_str).unwrap_or("").to_string();
                            out.push(Event::Refused { seq, message });
                        }
                        Some(Pending::Rename(seq)) => {
                            out.push(Event::Edit { seq, edit: msg.get("result").map(workspace_edit).unwrap_or_default() });
                        }
                        Some(Pending::ResolveAction(seq)) => {
                            out.push(Event::Edit { seq, edit: msg.pointer("/result/edit").map(workspace_edit).unwrap_or_default() });
                        }
                        Some(Pending::Format(seq)) => {
                            let edits = msg.get("result").and_then(Value::as_array).map(|a| a.iter().filter_map(edit_of).collect()).unwrap_or_default();
                            out.push(Event::Formatted { seq, edits });
                        }
                        Some(Pending::Actions(seq)) => {
                            let actions = msg.get("result").and_then(Value::as_array).map(|a| a.iter().filter_map(action_of).collect()).unwrap_or_default();
                            out.push(Event::Actions { seq, actions });
                        }
                        Some(Pending::Signature(seq)) => {
                            out.push(Event::Signature { seq, help: msg.get("result").and_then(signature_of) });
                        }
                        Some(Pending::Places(seq)) => {
                            let places = msg.get("result").map(places_from).unwrap_or_default();
                            out.push(Event::Places { seq, places });
                        }
                        Some(Pending::Hover(seq)) => {
                            let text = msg.get("result").map(hover_text).unwrap_or_default();
                            out.push(Event::Hover { seq, text });
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        if self.ready {
            send(&self.stdin, &json!({ "jsonrpc": "2.0", "id": 0, "method": "shutdown" }));
            send(&self.stdin, &json!({ "jsonrpc": "2.0", "method": "exit" }));
        }
        if let Some(c) = self.child.as_mut() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

// ---------------------------------------------------------------- every server

/// The running servers, one per (program, folder).
#[derive(Default)]
pub struct Lsp {
    servers: HashMap<(&'static str, PathBuf), Server>,
    /// Languages with no server installed (not looked for again).
    missing: HashSet<Lang>,
    /// Problems by file, as last reported.
    pub diags: HashMap<PathBuf, Vec<Diag>>,
    /// The window, woken when a server says something.
    pub ctx: Option<eframe::egui::Context>,
}

/// A file as a server sees it.
pub struct Doc<'a> {
    pub path: &'a Path,
    pub root: &'a Path,
    pub lang: Lang,
    pub text: &'a str,
    /// The text's edit number (`crate::text::Text::generation`).
    pub generation: u64,
}

/// The language server state for the status bar.
pub enum State {
    None(Lang),
    Starting(&'static str),
    /// Ready, but loading or indexing (what it says it's doing).
    Working(&'static str, String),
    Ready(&'static str),
    Failed(String),
}

/// Why suggestions were asked for (LSP's trigger kinds).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trigger {
    /// Typing a name, or Ctrl+Space.
    Invoked,
    /// One of the server's characters ("." "::").
    Char(char),
    /// Typing on after a partial list.
    Incomplete,
}

/// What became of a question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asked {
    Sent,
    /// The server is starting: ask again once it's ready.
    Later,
    /// No server to ask.
    No,
}

impl Lsp {
    pub fn new(ctx: Option<eframe::egui::Context>) -> Lsp {
        Lsp { ctx, ..Default::default() }
    }

    fn key(&mut self, lang: Lang, root: &Path) -> Option<(&'static str, PathBuf)> {
        if self.missing.contains(&lang) {
            return None;
        }
        if let Some(k) = self.servers.keys().find(|(p, r)| r == root && candidates(lang).iter().any(|(c, _)| c == p)) {
            return Some(k.clone());
        }
        for (prog, args) in candidates(lang) {
            if find_program(prog).is_none() {
                continue;
            }
            if let Ok(s) = Server::start(prog, args, root, self.ctx.clone()) {
                let k = (*prog, root.to_path_buf());
                self.servers.insert(k.clone(), s);
                return Some(k);
            }
        }
        self.missing.insert(lang);
        None
    }

    /// Make sure a server knows the file (starting one when needed); its state.
    pub fn touch(&mut self, doc: Doc) -> State {
        let Doc { path, root, lang, text, generation } = doc;
        let Some(k) = self.key(lang, root) else { return State::None(lang) };
        let Some(s) = self.servers.get_mut(&k) else { return State::None(lang) };
        if let Some(f) = &s.failed {
            return State::Failed(f.clone());
        }
        if let Some(wait) = s.sync(path, lang, text, generation, false)
            && let Some(c) = &self.ctx
        {
            c.request_repaint_after(wait);
        }
        match (s.ready, s.doing()) {
            (false, _) => State::Starting(s.program),
            (true, Some(what)) => State::Working(s.program, what.to_string()),
            (true, None) => State::Ready(s.program),
        }
    }

    /// The running server for this language and folder (whether or not it's ready).
    fn running(&self, lang: Lang, root: &Path) -> Option<&Server> {
        self.servers.iter().find(|((p, r), s)| r == root && s.failed.is_none() && candidates(lang).iter().any(|(c, _)| c == p)).map(|(_, s)| s)
    }

    /// Whether the server is still loading (see `Server::busy`); false with no server.
    pub fn busy(&self, lang: Lang, root: &Path) -> bool {
        self.running(lang, root).is_some_and(Server::busy)
    }

    /// The characters that open signature help, and those that update it.
    pub fn sig_triggers(&self, lang: Lang, root: &Path) -> (Vec<char>, Vec<char>) {
        self.running(lang, root).map(|s| (s.sig_triggers.clone(), s.sig_retriggers.clone())).unwrap_or_default()
    }

    /// The server's characters that open suggestions ("." "::" …).
    pub fn triggers(&self, lang: Lang, root: &Path) -> Vec<char> {
        self.servers.iter().find(|((p, r), _)| r == root && candidates(lang).iter().any(|(c, _)| c == p)).map(|(_, s)| s.triggers.clone()).unwrap_or_default()
    }

    fn server(&mut self, lang: Lang, root: &Path) -> Option<&mut Server> {
        self.servers.iter_mut().find(|((p, r), s)| r == root && s.failed.is_none() && candidates(lang).iter().any(|(c, _)| c == p)).map(|(_, s)| s)
    }

    /// Whether positions are counted in UTF-8 bytes for this language's server.
    pub fn utf8(&mut self, lang: Lang, root: &Path) -> bool {
        self.server(lang, root).map(|s| s.utf8).unwrap_or(false)
    }

    /// Ask for suggestions at `ch` (a character index); the answer comes back as `seq`.
    pub fn complete(&mut self, doc: Doc, ch: usize, trigger: Trigger, seq: u64) -> Asked {
        let Doc { path, root, lang, text, generation } = doc;
        let Some(s) = self.server(lang, root) else { return Asked::No };
        if !s.ready {
            return Asked::Later;
        }
        s.sync(path, lang, text, generation, true);
        let (line, character) = to_pos(text, ch, s.utf8);
        let context = match trigger {
            Trigger::Char(c) => json!({ "triggerKind": 2, "triggerCharacter": c.to_string() }),
            Trigger::Invoked => json!({ "triggerKind": 1 }),
            Trigger::Incomplete => json!({ "triggerKind": 3 }),
        };
        s.request_now("textDocument/completion", json!({ "textDocument": { "uri": uri(path) }, "position": { "line": line, "character": character }, "context": context }), Pending::Completion(seq));
        Asked::Sent
    }

    /// Ask for the rest of a suggestion (its documentation); the answer comes back as `seq`.
    pub fn resolve(&mut self, lang: Lang, root: &Path, raw: &Value, seq: u64) -> bool {
        let Some(s) = self.server(lang, root).filter(|s| s.ready && s.resolve) else { return false };
        s.request_now("completionItem/resolve", raw.clone(), Pending::Resolve(seq));
        true
    }

    /// Ask for help with the call at `ch`: `trigger` is the character typed that asked for it,
    /// `again` whether help is already showing. The answer comes back as `seq`.
    pub fn signature(&mut self, doc: Doc, ch: usize, trigger: Option<char>, again: bool, seq: u64) -> bool {
        let Doc { path, root, lang, text, generation } = doc;
        let Some(s) = self.server(lang, root).filter(|s| s.ready) else { return false };
        s.sync(path, lang, text, generation, true);
        let (line, character) = to_pos(text, ch, s.utf8);
        let mut context = json!({ "triggerKind": if trigger.is_some() { 2 } else { 3 }, "isRetrigger": again });
        if let Some(c) = trigger {
            context["triggerCharacter"] = json!(c.to_string());
        }
        s.request_now("textDocument/signatureHelp", json!({ "textDocument": { "uri": uri(path) }, "position": { "line": line, "character": character }, "context": context }), Pending::Signature(seq));
        true
    }

    /// Ask where the thing at `ch` is defined or used, or about it (hover); the answer comes
    /// back as `seq`. False when there's no server ready.
    pub fn ask(&mut self, doc: Doc, ch: usize, what: Ask, seq: u64) -> bool {
        let Doc { path, root, lang, text, generation } = doc;
        let Some(s) = self.server(lang, root) else { return false };
        if !s.ready {
            return false;
        }
        s.sync(path, lang, text, generation, true);
        let (line, character) = to_pos(text, ch, s.utf8);
        let mut params = json!({ "textDocument": { "uri": uri(path) }, "position": { "line": line, "character": character } });
        let (method, pending) = match what {
            Ask::Definition => ("textDocument/definition", Pending::Places(seq)),
            Ask::References => {
                params["context"] = json!({ "includeDeclaration": true });
                ("textDocument/references", Pending::Places(seq))
            }
            Ask::Hover => ("textDocument/hover", Pending::Hover(seq)),
        };
        s.request_now(method, params, pending);
        true
    }

    /// What the ready server for this language can do (nothing when there's none).
    pub fn can(&mut self, lang: Lang, root: &Path) -> Can {
        self.server(lang, root).filter(|s| s.ready).map(|s| s.can).unwrap_or_default()
    }

    /// Ask for the changes that rename the thing at `ch` to `name`; they come back as `seq`.
    pub fn rename(&mut self, doc: Doc, ch: usize, name: &str, seq: u64) -> bool {
        let Doc { path, root, lang, text, generation } = doc;
        let Some(s) = self.server(lang, root).filter(|s| s.ready && s.can.rename) else { return false };
        s.sync(path, lang, text, generation, true);
        let (line, character) = to_pos(text, ch, s.utf8);
        s.request_now("textDocument/rename", json!({ "textDocument": { "uri": uri(path) }, "position": { "line": line, "character": character }, "newName": name }), Pending::Rename(seq));
        true
    }

    /// Ask for the file's formatting changes, indented with `tab_size` spaces or tabs.
    pub fn format(&mut self, doc: Doc, tab_size: usize, spaces: bool, seq: u64) -> bool {
        let Doc { path, root, lang, text, generation } = doc;
        let Some(s) = self.server(lang, root).filter(|s| s.ready && s.can.format) else { return false };
        s.sync(path, lang, text, generation, true);
        s.request_now("textDocument/formatting", json!({ "textDocument": { "uri": uri(path) }, "options": { "tabSize": tab_size, "insertSpaces": spaces, "trimTrailingWhitespace": true } }), Pending::Format(seq));
        true
    }

    /// Ask for the quick fixes and refactorings for characters `a` to `b`, with the problems
    /// found there.
    pub fn actions(&mut self, doc: Doc, (a, b): (usize, usize), diags: &[Diag], seq: u64) -> bool {
        let Doc { path, root, lang, text, generation } = doc;
        let Some(s) = self.server(lang, root).filter(|s| s.ready && s.can.actions) else { return false };
        s.sync(path, lang, text, generation, true);
        let (start, end) = (to_pos(text, a, s.utf8), to_pos(text, b, s.utf8));
        let range = json!({ "start": { "line": start.0, "character": start.1 }, "end": { "line": end.0, "character": end.1 } });
        let near: Vec<Value> = diags.iter().filter(|d| d.start <= end && d.end >= start).map(|d| d.raw.clone()).collect();
        s.request_now("textDocument/codeAction", json!({ "textDocument": { "uri": uri(path) }, "range": range, "context": { "diagnostics": near, "triggerKind": 1 } }), Pending::Actions(seq));
        true
    }

    /// Ask for a quick fix's changes (sent without them); they come back as an `Edit`.
    pub fn resolve_action(&mut self, lang: Lang, root: &Path, raw: &Value, seq: u64) -> bool {
        let Some(s) = self.server(lang, root).filter(|s| s.ready && s.can.resolve_action) else { return false };
        s.request_now("codeAction/resolve", raw.clone(), Pending::ResolveAction(seq));
        true
    }

    /// Have the server run a command (it sends any changes back as a `ServerEdit`).
    pub fn run_command(&mut self, lang: Lang, root: &Path, command: &Value) -> bool {
        let Some(s) = self.server(lang, root).filter(|s| s.ready) else { return false };
        let params = json!({ "command": command.get("command").cloned().unwrap_or(Value::Null), "arguments": command.get("arguments").cloned().unwrap_or(json!([])) });
        s.request_now("workspace/executeCommand", params, Pending::Command);
        true
    }

    /// Whether a server for this language is running and ready.
    pub fn ready(&mut self, lang: Lang, root: &Path) -> bool {
        self.server(lang, root).is_some_and(|s| s.ready)
    }

    pub fn saved(&mut self, path: &Path) {
        let u = uri(path);
        for s in self.servers.values_mut() {
            if s.docs.contains_key(&u) {
                s.notify("textDocument/didSave", json!({ "textDocument": { "uri": u } }));
            }
        }
    }

    /// Tell the servers about files no longer open.
    pub fn close_others(&mut self, open: &HashSet<PathBuf>) {
        let keep: HashSet<String> = open.iter().map(|p| uri(p)).collect();
        for s in self.servers.values_mut() {
            let gone: Vec<String> = s.docs.keys().filter(|u| !keep.contains(*u)).cloned().collect();
            for u in gone {
                s.docs.remove(&u);
                s.notify("textDocument/didClose", json!({ "textDocument": { "uri": u } }));
            }
        }
        self.diags.retain(|p, _| open.contains(p));
    }

    /// Take in every server's messages.
    pub fn poll(&mut self) -> Vec<Event> {
        let mut out = Vec::new();
        for s in self.servers.values_mut() {
            s.poll(&mut out, &mut self.diags);
        }
        out
    }
}

// ---------------------------------------------------------------- words of the file

/// A suggestion of a word already in the file (when there's no server, or it has none).
pub fn word_item(word: String) -> Item {
    Item { label: word.clone(), detail: String::new(), kind: 0, insert: word.clone(), filter: word.clone(), sort: word, range: None, snippet: false, extra: Vec::new(), chars: None, doc: String::new(), raw: Value::Null }
}

/// How well `filter` matches what's typed: None when it doesn't (letters in order, any case).
pub fn score(filter: &str, typed: &str) -> Option<i32> {
    if typed.is_empty() {
        return Some(0);
    }
    let f: Vec<char> = filter.chars().flat_map(char::to_lowercase).collect();
    let t: Vec<char> = typed.chars().flat_map(char::to_lowercase).collect();
    if f.starts_with(&t) {
        return Some(1000 - f.len() as i32 + if filter.starts_with(typed) { 50 } else { 0 });
    }
    let mut j = 0;
    let mut gaps = 0;
    for c in &f {
        if j < t.len() && *c == t[j] {
            j += 1;
        } else if j > 0 && j < t.len() {
            gaps += 1;
        }
    }
    (j == t.len() && t.first() == f.first()).then_some(500 - gaps - f.len() as i32)
}

// ---------------------------------------------------------------- asking again

/// How long a suggestion list keeps asking a server that's starting or still loading.
const KEEP_ASKING: Duration = Duration::from_secs(30);
/// How soon to ask again after an empty answer or an error while the server is loading.
const ASK_AGAIN: Duration = Duration::from_millis(400);

/// One suggestion list's questions to its server: what's in flight, and when to ask again. A
/// question made while the server is starting waits for it to be ready; an empty answer or an
/// error while it's loading is asked again shortly; a partial list (`isIncomplete`) is asked again
/// as typing goes on.
#[derive(Debug)]
pub struct Asking {
    /// The question in flight.
    in_flight: Option<u64>,
    /// What was typed when the last question went out (None: not asked yet).
    asked: Option<String>,
    /// The last answer was partial.
    incomplete: bool,
    /// Ask again then (after an empty answer while loading).
    again_at: Option<Instant>,
    since: Instant,
}

impl Asking {
    pub fn new(now: Instant) -> Asking {
        Asking { in_flight: None, asked: None, incomplete: false, again_at: None, since: now }
    }

    /// Whether to ask now, with `typed` the word typed so far and `ready` the server's state.
    pub fn due(&self, typed: &str, ready: bool, now: Instant) -> bool {
        if self.in_flight.is_some() || !ready {
            return false;
        }
        match &self.asked {
            None => now - self.since < KEEP_ASKING,
            Some(a) => (self.incomplete && a != typed) || self.again_at.is_some_and(|t| now >= t),
        }
    }

    /// The kind of question to ask now (see `due`): `first` for the first one.
    pub fn trigger(&self, first: Trigger) -> Trigger {
        match &self.asked {
            None => first,
            Some(_) if self.incomplete => Trigger::Incomplete,
            Some(_) => Trigger::Invoked,
        }
    }

    pub fn sent(&mut self, seq: u64, typed: &str) {
        self.in_flight = Some(seq);
        self.asked = Some(typed.to_string());
        self.again_at = None;
    }

    /// An answer came back: whether it's this list's. `busy`: the server is still loading.
    pub fn answered(&mut self, seq: u64, empty: bool, incomplete: bool, failed: bool, busy: bool, now: Instant) -> bool {
        if self.in_flight != Some(seq) {
            return false;
        }
        self.in_flight = None;
        self.incomplete = incomplete && !failed;
        if (failed || (empty && busy)) && now - self.since < KEEP_ASKING {
            self.again_at = Some(now + ASK_AGAIN);
        }
        true
    }

    /// Something may still come, so the list stays open with nothing to show yet.
    pub fn pending(&self, now: Instant) -> bool {
        self.in_flight.is_some() || self.again_at.is_some() || (self.asked.is_none() && now - self.since < KEEP_ASKING)
    }

    /// How long until a question waiting on a timer is due.
    pub fn wake_in(&self, now: Instant) -> Option<Duration> {
        self.again_at.map(|t| t.saturating_duration_since(now))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{PipeReader, PipeWriter};

    #[test]
    fn positions_and_addresses() {
        let t = "ab\nçd😀x\n";
        assert_eq!(to_pos(t, 7, false), (1, 5));
        assert_eq!(to_pos(t, 7, true), (1, 8));
        assert_eq!(from_pos(t, 1, 5, false), 7);
        assert_eq!(from_pos(t, 1, 8, true), 7);
        assert_eq!(from_pos(t, 0, 99, false), 2);
        let p = Path::new("/home/a b/ça.rs");
        assert_eq!(uri(p), "file:///home/a%20b/%C3%A7a.rs");
        assert_eq!(path_of(&uri(p)).unwrap(), p);
    }

    #[test]
    fn places_and_hover() {
        let p = places_from(&json!([{ "uri": "file:///a%20b/x.rs", "range": { "start": { "line": 3, "character": 4 }, "end": { "line": 3, "character": 9 } } }]));
        assert_eq!(p, vec![Place { path: PathBuf::from("/a b/x.rs"), start: (3, 4), end: (3, 9) }]);
        let l = places_from(&json!([{ "targetUri": "file:///y.c", "targetRange": { "start": { "line": 0, "character": 0 } }, "targetSelectionRange": { "start": { "line": 2, "character": 7 }, "end": { "line": 2, "character": 9 } } }]));
        assert_eq!(l[0].start, (2, 7));
        assert_eq!(places_from(&Value::Null), vec![]);
        // Hover stays markdown, for the hover box to draw; code in a language becomes a fence.
        assert_eq!(hover_text(&json!({ "contents": { "kind": "markdown", "value": "```rust\nfn len(&self) -> usize\n```\n\nThe length.\n" } })), "```rust\nfn len(&self) -> usize\n```\n\nThe length.");
        assert_eq!(hover_text(&json!({ "contents": [{ "language": "c", "value": "int x" }, "a value"] })), "```c\nint x\n```\n\na value");
        assert_eq!(hover_text(&json!({ "contents": { "kind": "plaintext", "value": "a_b *c*" } })), "a\\_b \\*c\\*");
    }

    #[test]
    fn snippets_words_and_scores() {
        assert_eq!(snippet("push(${1:value})$0").0, "push(value)");
        assert_eq!(snippet("fn ${1:name}(${2})").0, "fn name()");
        assert!(score("count_words", "cw").is_some());
        assert!(score("counts", "xo").is_none());
        assert!(score("counts", "cou").unwrap() > score("count_words", "cou").unwrap());
        let (items, incomplete) = items_from(&json!({ "items": [{ "label": "len", "kind": 2, "detail": "fn(&self) -> usize", "insertText": "len()", "insertTextFormat": 1 }] }), false);
        assert_eq!((items[0].insert.as_str(), items[0].kind, incomplete), ("len()", 2, false));
    }

    #[test]
    fn snippet_stops() {
        // Placeholders are put in and become stops; $0 is where the cursor ends.
        assert_eq!(snippet("push(${1:value})$0"), ("push(value)".into(), vec![(1, 5, 10), (0, 11, 11)]));
        assert_eq!(snippet("fn ${1:name}(${2:arg}: ${3:u8})"), ("fn name(arg: u8)".into(), vec![(1, 3, 7), (2, 8, 11), (3, 13, 15)]));
        // Nested placeholders, choices, variables and escapes.
        assert_eq!(snippet("${1:a ${2:b}}"), ("a b".into(), vec![(2, 2, 3), (1, 0, 3)]));
        assert_eq!(snippet("${1|one,two|}"), ("one".into(), vec![(1, 0, 3)]));
        assert_eq!(snippet("$TM_FILENAME ${NAME:x} \\$1"), (" x $1".into(), vec![]));
    }

    #[test]
    fn items_signatures_and_more() {
        let (items, incomplete) = items_from(
            &json!({ "isIncomplete": true, "items": [{
                "label": "HashSet", "insertTextFormat": 2,
                "textEdit": { "range": { "start": { "line": 4, "character": 2 }, "end": { "line": 4, "character": 5 } }, "newText": "HashSet::new()$0" },
                "additionalTextEdits": [{ "range": { "start": { "line": 0, "character": 0 }, "end": { "line": 0, "character": 0 } }, "newText": "use std::collections::HashSet;\n" }],
                "data": { "id": 7 }
            }, { "label": "len", "documentation": { "kind": "markdown", "value": "The **length**." } }] }),
            true,
        );
        assert!(incomplete);
        assert!(items[0].snippet);
        assert_eq!(items[0].range, Some(((4, 2), (4, 5))));
        assert_eq!(items[0].extra, vec![TextEdit { start: (0, 0), end: (0, 0), text: "use std::collections::HashSet;\n".into() }]);
        // Asked about later when there's no documentation yet; not when there is.
        assert_eq!(items[0].raw["data"]["id"], 7);
        assert_eq!((items[1].doc.as_str(), &items[1].raw), ("The **length**.", &Value::Null));
        let s = signature_of(&json!({ "signatures": [{ "label": "fn add(a: u8, b: u8) -> u8", "parameters": [{ "label": "a: u8" }, { "label": [14, 19] }], "documentation": "Adds." }], "activeSignature": 0, "activeParameter": 1 })).unwrap();
        assert_eq!((s.params, s.active, s.doc.as_str(), s.count), (vec![(7, 12), (14, 19)], Some(1), "Adds.", (1, 1)));
        assert_eq!(signature_of(&json!({ "signatures": [] })), None);
    }

    /// A language server in a thread, over pipes: it answers `initialize` once told to, and
    /// each completion with the next of `answers` (a result, or an error with `{"error": …}`).
    /// What it was asked comes back on the returned channel.
    fn fake_server(answers: Vec<Value>) -> (Server, Sender<()>, Receiver<Value>) {
        let (to_server_r, to_server_w): (PipeReader, PipeWriter) = std::io::pipe().unwrap();
        let (from_server_r, mut from_server_w): (PipeReader, PipeWriter) = std::io::pipe().unwrap();
        let (go_tx, go_rx) = channel::<()>();
        let (seen_tx, seen_rx) = channel::<Value>();
        std::thread::spawn(move || {
            let mut r = BufReader::new(to_server_r);
            let mut answers = answers.into_iter();
            let reply = |w: &mut PipeWriter, v: Value| {
                let body = v.to_string();
                let _ = write!(w, "Content-Length: {}\r\n\r\n{body}", body.len());
            };
            loop {
                let mut len = 0usize;
                loop {
                    let mut line = String::new();
                    if r.read_line(&mut line).unwrap_or(0) == 0 {
                        return;
                    }
                    if line.trim().is_empty() {
                        break;
                    }
                    if let Some(v) = line.trim().strip_prefix("Content-Length:") {
                        len = v.trim().parse().unwrap();
                    }
                }
                let mut buf = vec![0u8; len];
                r.read_exact(&mut buf).unwrap();
                let msg: Value = serde_json::from_slice(&buf).unwrap();
                let _ = seen_tx.send(msg.clone());
                let id = msg.get("id").cloned();
                match msg.get("method").and_then(Value::as_str) {
                    Some("initialize") => {
                        let _ = go_rx.recv();
                        reply(&mut from_server_w, json!({ "jsonrpc": "2.0", "id": id, "result": { "capabilities": { "positionEncoding": "utf-8", "completionProvider": { "triggerCharacters": ["."], "resolveProvider": true } } } }));
                        reply(&mut from_server_w, json!({ "jsonrpc": "2.0", "method": "$/progress", "params": { "token": "load", "value": { "kind": "begin", "title": "Indexing" } } }));
                    }
                    Some("textDocument/completion") => {
                        let a = answers.next().unwrap_or(Value::Null);
                        let m = match a.get("error") {
                            Some(e) => json!({ "jsonrpc": "2.0", "id": id, "error": e }),
                            None => json!({ "jsonrpc": "2.0", "id": id, "result": a }),
                        };
                        reply(&mut from_server_w, m);
                        if answers.len() == 0 {
                            reply(&mut from_server_w, json!({ "jsonrpc": "2.0", "method": "$/progress", "params": { "token": "load", "value": { "kind": "end" } } }));
                        }
                    }
                    _ => {}
                }
            }
        });
        (Server::over("rust-analyzer", None, Box::new(to_server_w), Box::new(from_server_r), Path::new("/p"), None), go_tx, seen_rx)
    }

    #[test]
    fn a_huge_message_length_stops_the_server() {
        let out: &[u8] = b"Content-Length: 99999999999999999\r\n\r\n{}";
        let mut s = Server::over("rust-analyzer", None, Box::new(std::io::sink()), Box::new(out), Path::new("/p"), None);
        let end = Instant::now() + Duration::from_secs(2);
        while s.failed.is_none() && Instant::now() < end {
            s.poll(&mut Vec::new(), &mut HashMap::new());
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(s.failed.as_deref(), Some("rust-analyzer couldn't start"));
    }

    /// Poll until `f` finds what it wants among the events (or two seconds pass).
    fn poll_until<T>(lsp: &mut Lsp, mut f: impl FnMut(&mut Lsp, Event) -> Option<T>) -> Option<T> {
        let end = Instant::now() + Duration::from_secs(2);
        while Instant::now() < end {
            for ev in lsp.poll() {
                if let Some(t) = f(lsp, ev) {
                    return Some(t);
                }
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        None
    }

    #[test]
    fn completion_waits_for_a_starting_server_and_asks_again() {
        let answers = vec![json!({ "error": { "code": -32801, "message": "content modified" } }), json!({ "isIncomplete": false, "items": [] }), json!({ "isIncomplete": true, "items": [{ "label": "len" }] }), json!({ "isIncomplete": false, "items": [{ "label": "len" }, { "label": "let" }] })];
        let (server, go, seen) = fake_server(answers);
        let mut lsp = Lsp::default();
        lsp.servers.insert(("rust-analyzer", PathBuf::from("/p")), server);
        let (path, root, text) = (Path::new("/p/src/main.rs"), Path::new("/p"), "fn main() {\n    counts.le\n}\n");
        let doc = |g| Doc { path, root, lang: Lang::Rust, text, generation: g };
        let t0 = Instant::now();
        let mut ask = Asking::new(t0);

        // Typed while the server starts: nothing is sent, and the list waits for it.
        assert_eq!(lsp.complete(doc(1), 23, Trigger::Char('.'), 1), Asked::Later);
        assert!(!ask.due("", lsp.ready(Lang::Rust, root), t0));
        assert!(ask.pending(t0));
        assert!(matches!(lsp.touch(doc(1)), State::Starting(_)));

        // Ready: the question goes out, as typed with ".".
        go.send(()).unwrap();
        poll_until(&mut lsp, |l, _| l.ready(Lang::Rust, root).then_some(())).or_else(|| lsp.ready(Lang::Rust, root).then_some(())).expect("ready");
        assert!(lsp.busy(Lang::Rust, root));
        assert!(ask.due("", true, t0));
        assert_eq!(ask.trigger(Trigger::Char('.')), Trigger::Char('.'));
        assert_eq!(lsp.complete(doc(1), 23, Trigger::Char('.'), 2), Asked::Sent);
        ask.sent(2, "");

        // An error while loading: asked again a little later.
        let (failed, empty) = poll_until(&mut lsp, |_, e| match e {
            Event::Completion { seq: 2, items, failed, .. } => Some((failed, items.is_empty())),
            _ => None,
        })
        .unwrap();
        assert!(failed);
        assert!(ask.answered(2, empty, false, failed, true, t0));
        assert!(!ask.due("", true, t0));
        assert!(ask.pending(t0));
        let t1 = t0 + Duration::from_millis(500);
        assert!(ask.due("", true, t1));
        assert_eq!(lsp.complete(doc(1), 23, ask.trigger(Trigger::Char('.')), 3), Asked::Sent);
        ask.sent(3, "");

        // Empty while still loading: again.
        let e3 = poll_until(&mut lsp, |l, e| match e {
            Event::Completion { seq: 3, items, incomplete, failed } => Some((items.is_empty(), incomplete, failed, l.busy(Lang::Rust, root))),
            _ => None,
        })
        .unwrap();
        assert_eq!(e3, (true, false, false, true));
        assert!(ask.answered(3, e3.0, e3.1, e3.2, e3.3, t1));
        let t2 = t1 + Duration::from_millis(500);
        assert!(ask.due("l", true, t2));
        assert_eq!(lsp.complete(doc(1), 24, ask.trigger(Trigger::Char('.')), 4), Asked::Sent);
        ask.sent(4, "l");

        // A partial list: asked again as typing goes on, as "incomplete".
        let e4 = poll_until(&mut lsp, |_, e| match e {
            Event::Completion { seq: 4, items, incomplete, failed } => Some((items.len(), incomplete, failed)),
            _ => None,
        })
        .unwrap();
        assert_eq!(e4, (1, true, false));
        assert!(ask.answered(4, false, true, false, true, t2));
        assert!(!ask.due("l", true, t2));
        assert!(ask.due("le", true, t2));
        assert_eq!(ask.trigger(Trigger::Char('.')), Trigger::Incomplete);
        assert_eq!(lsp.complete(doc(1), 25, Trigger::Incomplete, 5), Asked::Sent);
        ask.sent(5, "le");

        // A whole list: no more questions, and the server is done loading.
        let e5 = poll_until(&mut lsp, |_, e| match e {
            Event::Completion { seq: 5, items, incomplete, .. } => Some((items.len(), incomplete)),
            _ => None,
        })
        .unwrap();
        assert_eq!(e5, (2, false));
        assert!(ask.answered(5, false, false, false, false, t2));
        assert!(!ask.due("let", true, t2));
        assert!(!ask.pending(t2));
        // An answer to an older question isn't this list's.
        assert!(!ask.answered(4, false, false, false, false, t2));

        // What the server was asked, in order.
        let asked: Vec<Value> = seen.try_iter().filter(|m| m.get("method").and_then(Value::as_str) == Some("textDocument/completion")).collect();
        let kinds: Vec<u64> = asked.iter().map(|m| m.pointer("/params/context/triggerKind").and_then(Value::as_u64).unwrap()).collect();
        assert_eq!(kinds, vec![2, 1, 1, 3]);
        assert_eq!(asked[3].pointer("/params/position/character"), Some(&json!(13)));
    }

    #[test]
    fn asking_gives_up_on_a_server_that_never_starts() {
        let t0 = Instant::now();
        let ask = Asking::new(t0);
        assert!(ask.pending(t0));
        assert!(!ask.pending(t0 + KEEP_ASKING));
        assert!(!ask.due("x", true, t0 + KEEP_ASKING));
    }

    #[test]
    fn workspace_edits_actions_and_apply() {
        let r = |l1: u32, c1: u32, l2: u32, c2: u32| json!({ "start": { "line": l1, "character": c1 }, "end": { "line": l2, "character": c2 } });
        let e = workspace_edit(&json!({ "changes": { "file:///p/a.rs": [{ "range": r(0, 3, 0, 8), "newText": "total" }, { "range": r(1, 4, 1, 9), "newText": "total" }] } }));
        assert_eq!(e.len(), 1);
        assert_eq!(e[0].path, PathBuf::from("/p/a.rs"));
        assert_eq!(apply("fn count() {\n    count();\n}\n", &e[0].edits, true), "fn total() {\n    total();\n}\n");
        let dc = workspace_edit(&json!({ "documentChanges": [{ "textDocument": { "uri": "file:///p/b.rs", "version": 3 }, "edits": [{ "range": r(0, 0, 0, 0), "newText": "use x;\n" }] }, { "kind": "create", "uri": "file:///p/c.rs" }] }));
        assert_eq!((dc.len(), dc[0].edits[0].text.as_str()), (1, "use x;\n"));
        // Edits are made from the last back, so each one's place holds; UTF-16 positions count 😀 as two.
        let t = "a😀b\n";
        assert_eq!(apply(t, &[TextEdit { start: (0, 3), end: (0, 4), text: "B".into() }, TextEdit { start: (0, 0), end: (0, 1), text: "AA".into() }], false), "AA😀B\n");
        // Inserts at one place keep the server's order.
        let ins = |s: &str| TextEdit { start: (0, 0), end: (0, 0), text: s.into() };
        assert_eq!(apply("fn x() {}\n", &[ins("use a;\n"), ins("use b;\n"), ins("use c;\n")], true), "use a;\nuse b;\nuse c;\nfn x() {}\n");
        let a = action_of(&json!({ "title": "Import HashSet", "kind": "quickfix", "isPreferred": true, "edit": { "changes": { "file:///p/a.rs": [{ "range": r(0, 0, 0, 0), "newText": "use std::collections::HashSet;\n" }] } } })).unwrap();
        assert!(a.preferred && a.edit.as_ref().is_some_and(|e| e.len() == 1));
        let c = action_of(&json!({ "title": "Run", "command": "rust-analyzer.run", "arguments": [] })).unwrap();
        assert!(c.command.is_some() && c.edit.is_none());
        assert!(action_of(&json!({ "title": "Not here", "disabled": { "reason": "no" } })).is_none());
    }
}
