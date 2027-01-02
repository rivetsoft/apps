//! `rivet-reader mcp`: Rivet Reader's tools for AI assistants, served by `rivet-tools` on
//! standard input and output, with no window. Each tool is declared once in `tools()`: what it
//! does, its arguments' schema and whether it reads, changes or destroys something. The AI Tools
//! page in Preferences lists the same tools. The rules are in docs/app-tools.md.
//!
//! The documents are `rivet-doc`'s, opened in this process and only read: a PDF's text is what
//! Copy gives in the window, and a search finds what Find does. Pages are counted from 1, as
//! the window shows them. `open_document` is the one that opens a window.

use std::path::PathBuf;

use rivet_doc::{Document, Kind, OpenError, OutlineItem};
use rivet_tools::{App, Tool, answer, refused};
use serde_json::{Value, json};

use crate::places;

const INSTRUCTIONS: &str = "Tools for Rivet Reader, a reader for PDFs, comic books and pictures. Paths are absolute, and pages are counted from 1. read_document says how long a document is, what it says about itself and its outline; read_pages gives pages as text (a PDF's; comic books and pictures are drawn and have none); search_document finds words and says which pages they are on. list_recent has the documents opened lately and the page each was left at. open_document shows one to the person in a window.";

/// The most pages one call reads, and the most characters it gives back.
const MOST_PAGES: usize = 50;
const MOST_CHARS: usize = 120_000;
/// The most places a search gives.
const MOST_FOUND: usize = 100;

fn doc_arg() -> Value {
    json!({ "type": "string", "description": "The document's absolute path." })
}

/// The tools, as Preferences lists them and the tool server serves them.
pub fn tools() -> Vec<Tool> {
    vec![
        Tool::reads("read_document", "Read about a document", "How many pages a document has, its title and author, and its outline with the page each heading is on.", json!({ "type": "object", "properties": { "path": doc_arg() }, "required": ["path"], "additionalProperties": false })),
        Tool::reads(
            "read_pages",
            "Read pages as text",
            "The text of a PDF's pages, as copying it from the window gives it. Up to 50 pages at a time.",
            json!({ "type": "object", "properties": { "path": doc_arg(), "first": { "type": "integer", "minimum": 1, "description": "The first page to read. 1 unless said." }, "last": { "type": "integer", "minimum": 1, "description": "The last page to read. The same as first unless said." } }, "required": ["path"], "additionalProperties": false }),
        ),
        Tool::reads(
            "search_document",
            "Search a document",
            "Find words in a PDF: each place they are, with its page and the words around it. Case is ignored unless asked for.",
            json!({ "type": "object", "properties": { "path": doc_arg(), "words": { "type": "string", "description": "The words to find, as a phrase." }, "match_case": { "type": "boolean" } }, "required": ["path", "words"], "additionalProperties": false }),
        ),
        Tool::reads(
            "list_recent",
            "List recent documents",
            "The documents opened lately, the latest first, with the page each was left at.",
            json!({ "type": "object", "properties": { "limit": { "type": "integer", "minimum": 1, "maximum": 100, "description": "How many. 20 unless said." } }, "additionalProperties": false }),
        ),
        Tool::changes(
            "open_document",
            "Open a document in Rivet Reader",
            "Show a document to the person in a Rivet Reader window, on a page if one is given, else where they left it.",
            json!({ "type": "object", "properties": { "path": doc_arg(), "page": { "type": "integer", "minimum": 1, "description": "The page to open on." } }, "required": ["path"], "additionalProperties": false }),
        )
        .idempotent()
        .open_world(),
    ]
}

/// The document file at the argument `path`.
fn file(args: &Value) -> Result<PathBuf, Value> {
    let p = PathBuf::from(args["path"].as_str().unwrap_or(""));
    if !p.is_absolute() {
        return Err(refused("Give path as an absolute path, such as /home/me/Documents/lease.pdf."));
    }
    if !p.is_file() {
        return Err(refused(format!("There's no file at {}.", p.display())));
    }
    if !rivet_doc::can_open(&p) {
        return Err(refused(format!("{} isn't a document Rivet Reader opens. It opens PDFs, comic books (cbz, cbr, cb7) and pictures.", p.display())));
    }
    Ok(p)
}

/// The document at the argument `path`, open.
fn open(args: &Value) -> Result<(PathBuf, Box<dyn Document>), Value> {
    let p = file(args)?;
    match rivet_doc::open(&p, None) {
        Ok(doc) => Ok((p, doc)),
        Err(OpenError::NeedsPassword { .. }) => Err(refused(format!("{} is locked with a password. The person can open it in Rivet Reader, which asks them for it.", p.display()))),
        Err(OpenError::NoPdfium(_)) => Err(refused("PDFs can't be read on this computer yet: PDFium isn't installed. Rivet Reader's own download carries it.")),
        Err(OpenError::TooBig) => Err(refused(format!("{} unpacks to more than Rivet Reader opens without asking. The person can open it in Rivet Reader, which asks them first.", p.display()))),
        Err(OpenError::Failed(e)) => Err(refused(format!("{} couldn't be opened: {e}", p.display()))),
    }
}

/// A document with text to read: a PDF.
fn readable(args: &Value) -> Result<(PathBuf, Box<dyn Document>), Value> {
    let (p, doc) = open(args)?;
    match doc.kind() {
        Kind::Pdf => Ok((p, doc)),
        Kind::Comic => Err(refused(format!("{} is a comic book: its pages are pictures, with no text to read.", p.display()))),
        Kind::Picture => Err(refused(format!("{} is a picture, with no text to read.", p.display()))),
    }
}

/// One page's text, as Copy gives it.
fn page_text(doc: &mut dyn Document, page: usize) -> String {
    doc.text(page).map(|t| t.slice(0, t.chars.len())).unwrap_or_default()
}

fn outline_json(items: &[OutlineItem]) -> Vec<Value> {
    items.iter().map(|i| json!({ "title": i.title, "page": i.page.map(|p| p + 1), "under": outline_json(&i.children) })).collect()
}

fn outline_lines(items: &[OutlineItem], depth: usize, out: &mut Vec<String>) {
    for i in items {
        let page = i.page.map(|p| format!(" (page {})", p + 1)).unwrap_or_default();
        out.push(format!("{}{}{page}", "  ".repeat(depth), i.title));
        outline_lines(&i.children, depth + 1, out);
    }
}

fn read_document(args: &Value) -> Result<Value, Value> {
    let (p, mut doc) = open(args)?;
    let (pages, info, outline) = (doc.page_count(), doc.info(), doc.outline());
    let kind = match doc.kind() {
        Kind::Pdf => "pdf",
        Kind::Comic => "comic",
        Kind::Picture => "picture",
    };
    let mut lines = vec![format!("{}: {pages} {}", p.file_name().unwrap_or_default().to_string_lossy(), if pages == 1 { "page" } else { "pages" })];
    lines.extend(info.title.iter().map(|t| format!("Title: {t}")));
    lines.extend(info.author.iter().map(|a| format!("Author: {a}")));
    lines.extend(info.subject.iter().map(|s| format!("Subject: {s}")));
    if !outline.is_empty() {
        lines.push("Outline:".into());
        outline_lines(&outline, 1, &mut lines);
    }
    let left_at = places::find(&p).map(|place| place.page + 1);
    Ok(answer(lines.join("\n"), json!({ "path": p, "kind": kind, "pages": pages, "title": info.title, "author": info.author, "subject": info.subject, "outline": outline_json(&outline), "left_at_page": left_at })))
}

fn read_pages(args: &Value) -> Result<Value, Value> {
    let (p, mut doc) = readable(args)?;
    let pages = doc.page_count();
    let first = args["first"].as_u64().unwrap_or(1).max(1) as usize;
    let last = args["last"].as_u64().map_or(first, |l| l as usize);
    if first > pages || last < first {
        return Err(refused(format!("{} has {pages} pages. Give first and last between 1 and {pages}, first no later than last.", p.display())));
    }
    let last = last.min(pages).min(first + MOST_PAGES - 1);
    let mut read = Vec::new();
    let mut chars = 0;
    for page in first..=last {
        let text = page_text(doc.as_mut(), page - 1);
        chars += text.chars().count();
        read.push((page, text));
        if chars > MOST_CHARS {
            break;
        }
    }
    let reached = read.last().map_or(first, |(page, _)| *page);
    let mut text: String = read.iter().map(|(page, t)| format!("--- Page {page} ---\n{}\n", t.trim_end())).collect();
    if read.iter().all(|(_, t)| t.trim().is_empty()) {
        text.push_str("These pages have no text: they may be scanned pictures of pages.\n");
    }
    if reached < pages {
        text.push_str(&format!("Read pages {first} to {reached} of {pages}. Ask from page {} for more.\n", reached + 1));
    }
    let data: Vec<Value> = read.iter().map(|(page, t)| json!({ "page": page, "text": t })).collect();
    Ok(answer(text, json!({ "path": p, "pages": pages, "first": first, "last": reached, "read": data })))
}

/// The words around a place on a page, on one line.
fn around(chars: &[char], start: usize, end: usize) -> String {
    let from = start.saturating_sub(60);
    let to = (end + 60).min(chars.len());
    let line: String = chars[from..to].iter().map(|c| if c.is_whitespace() { ' ' } else { *c }).collect();
    format!("{}{}{}", if from > 0 { "…" } else { "" }, line.split_whitespace().collect::<Vec<_>>().join(" "), if to < chars.len() { "…" } else { "" })
}

fn search_document(args: &Value) -> Result<Value, Value> {
    let (p, mut doc) = readable(args)?;
    let words = args["words"].as_str().map(str::trim).filter(|w| !w.is_empty()).ok_or_else(|| refused("Give the words to find as words."))?;
    let match_case = args["match_case"].as_bool().unwrap_or(false);
    let mut found = Vec::new();
    let mut total = 0;
    for page in 0..doc.page_count() {
        let Some(text) = doc.text(page) else { continue };
        for (start, end) in rivet_doc::find::matches(&text, words, match_case) {
            total += 1;
            if found.len() < MOST_FOUND {
                found.push((page + 1, around(&text.chars, start, end)));
            }
        }
    }
    if found.is_empty() {
        return Ok(answer(format!("{words:?} isn't in {}.", p.display()), json!({ "path": p, "found": [], "total": 0 })));
    }
    let mut lines: Vec<String> = found.iter().map(|(page, line)| format!("Page {page}: {line}")).collect();
    if total > found.len() {
        lines.push(format!("… and {} more places.", total - found.len()));
    }
    let data: Vec<Value> = found.iter().map(|(page, line)| json!({ "page": page, "around": line })).collect();
    Ok(answer(lines.join("\n"), json!({ "path": p, "found": data, "total": total })))
}

fn list_recent(args: &Value) -> Result<Value, Value> {
    let limit = args["limit"].as_u64().unwrap_or(20).clamp(1, 100) as usize;
    let all: Vec<places::Place> = places::all().into_iter().filter(|p| p.path.is_file()).take(limit).collect();
    if all.is_empty() {
        return Ok(answer("No documents have been opened in Rivet Reader yet.", json!({ "documents": [] })));
    }
    let lines: Vec<String> = all.iter().map(|p| format!("{} (left at page {})", p.path.display(), p.page + 1)).collect();
    let data: Vec<Value> = all.iter().map(|p| json!({ "path": p.path, "left_at_page": p.page + 1, "opened": p.opened })).collect();
    Ok(answer(lines.join("\n"), json!({ "documents": data })))
}

fn open_document(args: &Value) -> Result<Value, Value> {
    let p = file(args)?;
    // The window opens a file where it was left, so the page asked for is left there first.
    if let Some(page) = args["page"].as_u64().filter(|n| *n >= 1) {
        let (size, modified) = places::stamp(&p);
        let mut place = places::find(&p).unwrap_or(places::Place { path: p.clone(), size, modified, page: 0, zoom: String::new(), continuous: true, rotation: 0, sidebar: String::new(), opened: 0 });
        place.page = page as usize - 1;
        places::remember(place);
    }
    let me = std::env::current_exe().map_err(|e| refused(format!("Rivet Reader couldn't find its own program: {e}")))?;
    rivet_xdg::launch::spawn(&me, &[p.to_string_lossy().into_owned()]).map_err(|e| refused(format!("Rivet Reader's window couldn't be opened: {e}")))?;
    Ok(answer(format!("Opened {} in Rivet Reader.", p.display()), json!({ "opened": p })))
}

fn call(name: &str, args: &Value) -> Value {
    let done = match name {
        "read_document" => read_document(args),
        "read_pages" => read_pages(args),
        "search_document" => search_document(args),
        "list_recent" => list_recent(args),
        "open_document" => open_document(args),
        other => Err(refused(format!("There's no tool called {other}."))),
    };
    match done {
        Ok(v) | Err(v) => v,
    }
}

/// The app's tools with the code that runs them.
pub fn app() -> App<'static> {
    App::new("reader", "rivet-reader", "Rivet Reader", env!("CARGO_PKG_VERSION"), INSTRUCTIONS, tools(), call)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_tools::Provider;

    #[test]
    fn lists_its_tools_with_their_effects() {
        let listed = app().with_switches(rivet_tools::Switches::default()).list();
        let names: Vec<&str> = listed.iter().map(|t| t["name"].as_str().unwrap()).collect();
        assert_eq!(names, ["reader_read_document", "reader_read_pages", "reader_search_document", "reader_list_recent", "reader_open_document"]);
        let changes: Vec<&str> = listed.iter().filter(|t| rivet_tools::Effect::of(t) != rivet_tools::Effect::Reads).map(|t| t["name"].as_str().unwrap()).collect();
        assert_eq!(changes, ["reader_open_document"]);
    }

    #[test]
    fn shows_the_words_around_a_place() {
        let chars: Vec<char> = "The  quick\nbrown fox".chars().collect();
        assert_eq!(around(&chars, 5, 10), "The quick brown fox");
        let long: Vec<char> = format!("{} needle {}", "a".repeat(100), "b".repeat(100)).chars().collect();
        let line = around(&long, 101, 107);
        assert!(line.starts_with('…') && line.ends_with('…') && line.contains(" needle "));
    }

    #[test]
    fn says_what_to_send() {
        assert!(call("read_pages", &json!({ "path": "lease.pdf" }))["content"][0]["text"].as_str().unwrap().contains("absolute path"));
        assert!(call("read_document", &json!({ "path": "/no/such/lease.pdf" }))["content"][0]["text"].as_str().unwrap().starts_with("There's no file at"));
    }
}
