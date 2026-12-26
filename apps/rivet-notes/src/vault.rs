//! A vault: a folder of Markdown notes. Each note may start with a frontmatter block
//! (`---` … `---`, YAML) whose fields are kept in order; `tags` come from the frontmatter
//! (`tags: [a, b]` or a `- item` list) and from `#tags` in the text.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// One frontmatter field's value.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// `key: text` (quotes removed).
    Text(String),
    /// `key: [a, b]` or a `- item` list under the key.
    List(Vec<String>),
    /// Anything else (nested maps, block text): kept exactly as written, shown read-only.
    Raw(String),
}

impl Value {
    pub fn as_text(&self) -> String {
        match self {
            Value::Text(t) => t.clone(),
            Value::List(v) => v.join(", "),
            Value::Raw(r) => r.trim().to_string(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Frontmatter {
    pub fields: Vec<(String, Value)>,
}

impl Frontmatter {
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.fields.iter().find(|(k, _)| k.eq_ignore_ascii_case(key)).map(|(_, v)| v)
    }

    pub fn set(&mut self, key: &str, v: Value) {
        match self.fields.iter_mut().find(|(k, _)| k.eq_ignore_ascii_case(key)) {
            Some((_, old)) => *old = v,
            None => self.fields.push((key.to_string(), v)),
        }
    }

    /// The frontmatter's own tags (`tags` or `tag`), without a leading `#`.
    pub fn tags(&self) -> Vec<String> {
        let v = self.get("tags").or_else(|| self.get("tag"));
        let raw: Vec<String> = match v {
            Some(Value::List(l)) => l.clone(),
            Some(Value::Text(t)) => t.split([',', ' ']).map(str::to_string).collect(),
            _ => Vec::new(),
        };
        raw.into_iter().map(|t| t.trim().trim_start_matches('#').to_string()).filter(|t| !t.is_empty()).collect()
    }

    /// Written back as YAML: text as is (quoted when it needs to be), lists in brackets,
    /// raw values exactly as they were.
    pub fn to_yaml(&self) -> String {
        let mut s = String::new();
        for (k, v) in &self.fields {
            match v {
                Value::Text(t) => s.push_str(&format!("{k}: {}\n", quote(t))),
                Value::List(l) => s.push_str(&format!("{k}: [{}]\n", l.iter().map(|x| quote_item(x)).collect::<Vec<_>>().join(", "))),
                Value::Raw(r) => {
                    s.push_str(&format!("{k}:"));
                    s.push_str(r);
                    if !r.ends_with('\n') {
                        s.push('\n');
                    }
                }
            }
        }
        s
    }
}

fn quote(t: &str) -> String {
    let needs = t.starts_with(['[', '{', '"', '\'', '#', '&', '*', '!', '|', '>', '%', '@', '`', '-', '?', ' ']) || t.contains(": ") || t.contains(" #") || t.ends_with(':') || t.ends_with(' ');
    if needs { format!("\"{}\"", t.replace('\\', "\\\\").replace('"', "\\\"")) } else { t.to_string() }
}

/// A list item in brackets is quoted also when it holds what would split it or end the list.
fn quote_item(t: &str) -> String {
    if t.contains([',', '[', ']', '{', '}', '"']) { format!("\"{}\"", t.replace('\\', "\\\\").replace('"', "\\\"")) } else { quote(t) }
}

/// The items of a list in brackets, split at commas outside quotes.
fn flow_items(inner: &str) -> Vec<String> {
    let mut out = Vec::new();
    let (mut start, mut open, mut escaped) = (0, None, false);
    for (i, c) in inner.char_indices() {
        match open {
            Some(_) if escaped => escaped = false,
            Some('"') if c == '\\' => escaped = true,
            Some(q) if c == q => open = None,
            Some(_) => {}
            None if c == '"' || c == '\'' => open = Some(c),
            None if c == ',' => {
                out.push(unquote(&inner[start..i]));
                start = i + 1;
            }
            None => {}
        }
    }
    out.push(unquote(&inner[start..]));
    out.into_iter().filter(|s| !s.is_empty()).collect()
}

fn unquote(v: &str) -> String {
    let v = v.trim();
    if v.len() >= 2 && ((v.starts_with('"') && v.ends_with('"')) || (v.starts_with('\'') && v.ends_with('\''))) {
        let inner = &v[1..v.len() - 1];
        if v.starts_with('"') { inner.replace("\\\"", "\"").replace("\\\\", "\\") } else { inner.replace("''", "'") }
    } else {
        v.to_string()
    }
}

/// Split a note into (frontmatter, body). Without a frontmatter block, the whole text is body.
pub fn split(text: &str) -> (Option<Frontmatter>, &str) {
    match block(text) {
        Some((yaml, body)) => (Some(parse_yaml(&text[yaml])), &text[body..]),
        None => (None, text),
    }
}

/// Where a note's frontmatter block is: the YAML between the `---` lines, and where the body
/// starts.
fn block(text: &str) -> Option<(std::ops::Range<usize>, usize)> {
    let skip = if text.starts_with('\u{feff}') { '\u{feff}'.len_utf8() } else { 0 };
    let t = &text[skip..];
    let open = if t.starts_with("---\n") {
        4
    } else if t.starts_with("---\r\n") {
        5
    } else {
        return None;
    };
    let at = skip + open;
    let rest = &text[at..];
    // The block ends at a line that is just `---` (or `...`).
    let mut pos = 0;
    for line in rest.split_inclusive('\n') {
        let l = line.trim_end_matches(['\n', '\r']);
        if l == "---" || l == "..." {
            return Some((at..at + pos, at + pos + line.len()));
        }
        pos += line.len();
    }
    if rest.trim_end() == "---" {
        return Some((at..at, text.len()));
    }
    None
}

fn parse_yaml(yaml: &str) -> Frontmatter {
    Frontmatter { fields: entries(yaml).into_iter().map(|(k, v, _)| (k, v)).collect() }
}

/// Each field of a frontmatter block, with the bytes of the block it was read from (its line,
/// up to its last line that isn't blank).
fn entries(yaml: &str) -> Vec<(String, Value, std::ops::Range<usize>)> {
    let mut out = Vec::new();
    let mut at = Vec::new();
    let mut pos = 0;
    for l in yaml.split_inclusive('\n') {
        at.push(pos..pos + l.len());
        pos += l.len();
    }
    let lines: Vec<&str> = at.iter().map(|r| yaml[r.clone()].trim_end_matches(['\n', '\r'])).collect();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        let first = i;
        i += 1;
        if line.trim().is_empty() || line.trim_start().starts_with('#') || line.starts_with([' ', '\t']) {
            continue;
        }
        let Some((k, v)) = line.split_once(':') else { continue };
        let key = k.trim().to_string();
        let v = v.trim();
        // The indented lines that belong to this key, and a `- item` list under it written
        // without indenting (as PyYAML, Jekyll and Hugo write them).
        let start = i;
        while i < lines.len() && (lines[i].starts_with([' ', '\t']) || lines[i].trim().is_empty() || (v.is_empty() && (lines[i].starts_with("- ") || lines[i] == "-"))) {
            i += 1;
        }
        let last = (first..i).rev().find(|&n| !lines[n].trim().is_empty()).unwrap_or(first);
        let span = at[first].start..at[last].end;
        let child: Vec<&str> = lines[start..i].iter().copied().filter(|l| !l.trim().is_empty()).collect();
        let value = if v.starts_with('[') && v.ends_with(']') && !v.starts_with("[[") {
            Value::List(flow_items(&v[1..v.len() - 1]))
        } else if v.is_empty() && !child.is_empty() && child.iter().all(|l| l.trim_start().starts_with("- ") || l.trim() == "-") {
            Value::List(child.iter().map(|l| unquote(l.trim_start().trim_start_matches('-'))).filter(|s| !s.is_empty()).collect())
        } else if v.is_empty() && child.is_empty() {
            Value::Text(String::new())
        } else if child.is_empty() && !v.starts_with(['|', '>', '{', '&', '*']) {
            Value::Text(unquote(v))
        } else {
            // Kept as written: the rest of the key's line, and its indented lines.
            let mut raw = if v.is_empty() { String::from("\n") } else { format!(" {v}\n") };
            for l in &lines[start..i] {
                raw.push_str(l);
                raw.push('\n');
            }
            Value::Raw(raw)
        };
        out.push((key, value, span));
    }
    out
}

/// `#tags` in the text (not inside code, not headings, not `#123` numbers or URLs' anchors).
pub fn inline_tags(body: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut fence = false;
    for line in body.lines() {
        let t = line.trim_start();
        if t.starts_with("```") || t.starts_with("~~~") {
            fence = !fence;
            continue;
        }
        if fence || t.starts_with("    ") {
            continue;
        }
        let mut in_code = false;
        let chars: Vec<char> = line.chars().collect();
        let mut k = 0;
        while k < chars.len() {
            let c = chars[k];
            if c == '`' {
                in_code = !in_code;
            } else if c == '#' && !in_code && (k == 0 || chars[k - 1].is_whitespace() || chars[k - 1] == '(') {
                let tag: String = chars[k + 1..].iter().take_while(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '/')).collect();
                if !tag.is_empty() && !tag.chars().all(|c| c.is_ascii_digit()) && !(k == 0 && chars.get(1) == Some(&' ')) {
                    out.push(tag.trim_end_matches('/').to_string());
                }
                k += tag.len();
            }
            k += 1;
        }
    }
    out
}

#[derive(Clone, Debug)]
pub struct Note {
    pub path: PathBuf,
    /// Path inside the vault ("Projects/Rivet.md").
    pub rel: String,
    /// `title` from the frontmatter, else the first `# heading`, else the file name.
    pub title: String,
    /// Frontmatter and inline tags, without `#`, each once.
    pub tags: Vec<String>,
    pub modified: Option<SystemTime>,
    /// The first line of text (for the list).
    pub snippet: String,
    /// Its links to other notes.
    pub links: Vec<crate::links::Link>,
    /// Its Markdown tasks (`- [ ] …`).
    pub tasks: Vec<crate::tasks::Item>,
    /// The block IDs in it.
    pub ids: Vec<String>,
}

impl Note {
    /// The folder it's in, inside the vault ("" for the top).
    pub fn folder(&self) -> &str {
        self.rel.rsplit_once('/').map(|(d, _)| d).unwrap_or("")
    }
}

/// Where a note's title comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TitleFrom {
    /// The `title` property.
    Property,
    /// The file's name.
    File,
}

/// A note's title, the same everywhere (sidebar, editor, search): the `title` property, else
/// the file name. Headings in the text are just headings.
pub fn note_title(fm: Option<&Frontmatter>, path: &Path) -> (String, TitleFrom) {
    if let Some(t) = fm.and_then(|f| f.get("title")).map(|v| v.as_text()).filter(|t| !t.trim().is_empty()) {
        return (t, TitleFrom::Property);
    }
    (path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(), TitleFrom::File)
}

/// The note a link names, seen from the note at `from`: a path next to it, a path in the vault,
/// a file name, or a title (any case).
pub fn resolve<'a>(notes: &'a [Note], from: &Path, target: &str) -> Option<&'a Note> {
    let t = target.trim().replace("%20", " ");
    let t = t.trim_end_matches(".md").trim_end_matches(".markdown");
    if t.is_empty() {
        return None;
    }
    let low = t.to_lowercase();
    if let Some(dir) = from.parent() {
        let near = dir.join(format!("{t}.md"));
        if let Some(n) = notes.iter().find(|n| n.path == near) {
            return Some(n);
        }
    }
    let stem = |n: &Note| n.path.file_stem().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
    notes.iter().find(|n| n.rel.trim_end_matches(".md").to_lowercase() == low).or_else(|| notes.iter().find(|n| stem(n) == low)).or_else(|| notes.iter().find(|n| n.title.to_lowercase() == low))
}

/// The note a link leads to: the one it names, or, for a block ID that note doesn't have, the
/// only note in the vault that does (the block moved there).
pub fn link_home<'a>(notes: &'a [Note], from: &Path, target: &str, section: Option<&str>) -> Option<&'a Note> {
    let named = resolve(notes, from, target);
    let Some(id) = section.and_then(|s| s.strip_prefix('^')) else { return named };
    let holds = |n: &Note| n.ids.iter().any(|x| x == id);
    if named.is_some_and(holds) {
        return named;
    }
    let mut holders = notes.iter().filter(|n| holds(n));
    match (holders.next(), holders.next()) {
        (Some(n), None) => Some(n),
        _ => named,
    }
}

/// The notes linking to `to` (not itself), with the lines the links are on.
pub fn backlinks<'a>(notes: &'a [Note], to: &Path) -> Vec<(&'a Note, Vec<String>)> {
    let mut out = Vec::new();
    for n in notes.iter().filter(|n| n.path != to) {
        let lines: Vec<String> = n.links.iter().filter(|l| resolve(notes, &n.path, &l.target).is_some_and(|t| t.path == to)).map(|l| l.context.clone()).collect();
        if !lines.is_empty() {
            let mut lines = lines;
            lines.dedup();
            out.push((n, lines));
        }
    }
    out.sort_by_key(|(n, _)| n.title.to_lowercase());
    out
}

pub fn read_note(root: &Path, path: &Path) -> Option<Note> {
    let text = std::fs::read_to_string(path).ok()?;
    let rel = path.strip_prefix(root).ok()?.to_string_lossy().replace('\\', "/");
    let (fm, body) = split(&text);
    let mut tags = fm.as_ref().map(|f| f.tags()).unwrap_or_default();
    for t in inline_tags(body) {
        if !tags.iter().any(|x| x.eq_ignore_ascii_case(&t)) {
            tags.push(t);
        }
    }
    let (title, _) = note_title(fm.as_ref(), path);
    let snippet = body.lines().map(str::trim).find(|l| !l.is_empty() && !l.starts_with('#') && !l.starts_with("```")).unwrap_or("").chars().take(120).collect();
    let links = crate::links::outgoing(body);
    let tasks = crate::tasks::scan(body);
    Some(Note { path: path.to_path_buf(), rel, title, tags, modified: std::fs::metadata(path).and_then(|m| m.modified()).ok(), snippet, links, tasks, ids: crate::outline::ids(body) })
}

/// Every note in a vault (`.md` and `.markdown`), skipping hidden folders such as `.git`,
/// sorted by path.
pub fn scan(root: &Path) -> Vec<Note> {
    let mut out = Vec::new();
    let mut stack = vec![(root.to_path_buf(), 0)];
    while let Some((dir, depth)) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            let p = e.path();
            let Ok(t) = e.file_type() else { continue };
            if t.is_dir() && depth < 24 {
                stack.push((p, depth + 1));
            } else if (t.is_file() || t.is_symlink())
                && p.extension().is_some_and(|x| x.eq_ignore_ascii_case("md") || x.eq_ignore_ascii_case("markdown"))
                && let Some(n) = read_note(root, &p)
            {
                out.push(n);
            }
        }
    }
    out.sort_by_key(|n| n.rel.to_lowercase());
    out
}

/// The folders of a vault (including empty ones), relative, sorted.
pub fn folders(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack = vec![(root.to_path_buf(), 0)];
    while let Some((dir, depth)) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') || !e.file_type().is_ok_and(|t| t.is_dir()) || depth >= 24 {
                continue;
            }
            let p = e.path();
            if let Ok(rel) = p.strip_prefix(root) {
                out.push(rel.to_string_lossy().replace('\\', "/"));
            }
            stack.push((p, depth + 1));
        }
    }
    out.sort_by_key(|s| s.to_lowercase());
    out
}

/// Put frontmatter and body back together.
pub fn join(fm: Option<&Frontmatter>, body: &str) -> String {
    match fm {
        Some(f) => format!("---\n{}---\n{}", f.to_yaml(), body),
        None => body.to_string(),
    }
}

/// A note written back over the text it was read from: the frontmatter exactly as it was
/// (comments, quotes, layout) when no property changed, and otherwise only the lines of the
/// properties that changed written again.
pub fn rejoin(read: &str, fm: Option<&Frontmatter>, body: &str) -> String {
    let (Some((yaml, at)), Some(new)) = (block(read), fm) else { return join(fm, body) };
    let (head, close) = (&read[..yaml.start], &read[yaml.end..at]);
    let yaml = &read[yaml];
    match edit_yaml(yaml, new) {
        Some(y) => format!("{head}{y}{close}{body}"),
        None => join(fm, body),
    }
}

/// The block's text with only what changed from what it says to `new` written again: fields in
/// the same places (changed, renamed), removed, or added at the end. None for anything else.
fn edit_yaml(yaml: &str, new: &Frontmatter) -> Option<String> {
    let old = entries(yaml);
    let one = |k: &str, v: &Value| Frontmatter { fields: vec![(k.to_string(), v.clone())] }.to_yaml();
    let mut swap: Vec<Option<String>> = Vec::with_capacity(old.len());
    let mut added = String::new();
    if old.len() == new.fields.len() {
        for ((k, v, _), (nk, nv)) in old.iter().zip(&new.fields) {
            swap.push((k != nk || v != nv).then(|| one(nk, nv)));
        }
    } else {
        let key = |k: &str| k.to_lowercase();
        let kept: Vec<String> = new.fields.iter().map(|(k, _)| key(k)).filter(|k| old.iter().any(|(o, _, _)| key(o) == *k)).collect();
        let still: Vec<String> = old.iter().map(|(k, _, _)| key(k)).filter(|k| kept.contains(k)).collect();
        let first_new = new.fields.iter().position(|(k, _)| !old.iter().any(|(o, _, _)| key(o) == key(k))).unwrap_or(new.fields.len());
        if kept != still || new.fields[first_new..].iter().any(|(k, _)| old.iter().any(|(o, _, _)| key(o) == key(k))) || still.iter().enumerate().any(|(i, k)| still[i + 1..].contains(k)) {
            return None;
        }
        for (k, v, _) in &old {
            swap.push(match new.fields.iter().find(|(nk, _)| key(nk) == key(k)) {
                None => Some(String::new()),
                Some((nk, nv)) => (nk != k || nv != v).then(|| one(nk, nv)),
            });
        }
        for (k, v) in &new.fields[first_new..] {
            added.push_str(&one(k, v));
        }
    }
    let mut out = String::new();
    let mut pos = 0;
    for ((_, _, span), s) in old.iter().zip(swap) {
        out.push_str(&yaml[pos..span.start]);
        out.push_str(&s.unwrap_or_else(|| yaml[span.clone()].to_string()));
        pos = span.end;
    }
    out.push_str(&yaml[pos..]);
    if !added.is_empty() && !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(&added);
    Some(out)
}

/// What saving a note did.
#[derive(Debug, PartialEq)]
pub enum Saved {
    /// The text was written as it was.
    Written,
    /// The file changed since it was read, and both changes are in it now: its text.
    Merged(String),
    /// The file changed on the same lines since it was read: it keeps that text, and the text
    /// being saved went to the conflict copy beside it.
    Copied(String, PathBuf),
}

/// Writes `text` to the note at `path`, which was `read` when its file had the date `disk`. A
/// file something else changed since (another program, an AI tool, sync) is never written over:
/// both changes are merged, or this text goes to a conflict copy named for `device`.
pub fn save(path: &Path, read: &str, disk: Option<SystemTime>, text: &str, device: &str) -> std::io::Result<Saved> {
    let now = std::fs::metadata(path).and_then(|m| m.modified()).ok();
    let theirs = if now != disk { std::fs::read_to_string(path).ok().filter(|t| t != read && t != text) } else { None };
    let (out, saved) = match theirs {
        None => (text.to_string(), Saved::Written),
        Some(theirs) => match rivet_merge::merge3(read, text, &theirs) {
            Some(m) => (m.clone(), Saved::Merged(m)),
            None => {
                let dir = path.parent().unwrap_or(Path::new("."));
                let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let copy = dir.join(rivet_merge::copy::name(&name, device, &chrono::Local::now().format("%Y-%m-%d").to_string(), &|n| dir.join(n).exists())); // check-app: allow (ISO 8601, as the files and their names have it)
                std::fs::write(&copy, text)?;
                return Ok(Saved::Copied(theirs, copy));
            }
        },
    };
    let tmp = path.with_extension("md.rivet-tmp");
    std::fs::write(&tmp, &out).and_then(|_| std::fs::rename(&tmp, path))?;
    Ok(saved)
}

/// A file name for a new note from its title ("Plans: 2027?" → "Plans 2027.md"), not taken yet.
pub fn note_file(dir: &Path, title: &str) -> PathBuf {
    let mut base: String = title.chars().map(|c| if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '#' | '^' | '[' | ']') { ' ' } else { c }).collect();
    base = base.split_whitespace().collect::<Vec<_>>().join(" ");
    // A name starting with a dot is a hidden file: Notes and sync would never see it.
    base = base.trim_start_matches(['.', ' ']).to_string();
    if base.is_empty() {
        base = rivet_i18n::t!("untitled").into();
    }
    let mut p = dir.join(format!("{base}.md"));
    let mut n = 2;
    while p.exists() {
        p = dir.join(format!("{base} {n}.md"));
        n += 1;
    }
    p
}

/// Make a new, empty note called `title` in `dir`: its file, with the title, when it was made
/// and no tags in its frontmatter.
pub fn create_note(dir: &Path, title: &str) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(dir)?;
    let path = note_file(dir, title);
    let mut fm = Frontmatter::default();
    fm.set("title", Value::Text(title.trim().to_string()));
    fm.set("created", Value::Text(chrono::Local::now().format("%Y-%m-%d %H:%M").to_string())); // check-app: allow (ISO 8601, as the files and their names have it)
    fm.set("tags", Value::List(Vec::new()));
    std::fs::write(&path, join(Some(&fm), "\n"))?;
    Ok(path)
}

/// The name Notes gives the folder where Riveting keeps what each Rivet and each room remember.
pub const RIVET_MEMORIES: &str = "Rivet memories";

/// Riveting's memory folder on this computer: a file per Rivet in `rivets/` and per room in `rooms/`.
pub fn rivet_memories() -> PathBuf {
    rivet_xdg::places::data_home().join("riveting/memory")
}

/// Where Notes keeps Rivet memories while the Rivets run on Burrow Bubble: synced with the server's.
pub fn rivet_memories_synced() -> PathBuf {
    rivet_xdg::places::data_home().join("rivet-notes").join(RIVET_MEMORIES)
}

/// Whether a path is this folder, as typed or as Notes keeps it (with links resolved).
fn same_folder(p: &Path, folder: &Path) -> bool {
    p == folder || std::fs::canonicalize(folder).is_ok_and(|c| c == p)
}

/// Whether a vault is Riveting's memory folder on this computer.
pub fn is_local_rivet_memories(p: &Path) -> bool {
    same_folder(p, &rivet_memories())
}

/// Whether a vault is Notes' synced copy of the Rivet memories on Burrow Bubble.
pub fn is_synced_rivet_memories(p: &Path) -> bool {
    same_folder(p, &rivet_memories_synced())
}

/// Whether a vault is Rivet memories, on this computer or synced from Burrow Bubble.
pub fn is_rivet_memories(p: &Path) -> bool {
    is_local_rivet_memories(p) || is_synced_rivet_memories(p)
}

/// A vault's name as Notes shows it: the folder's name, or Rivet memories for Riveting's folder.
pub fn vault_name(p: &Path) -> String {
    if is_rivet_memories(p) {
        return RIVET_MEMORIES.into();
    }
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_is_the_property_or_the_file_name() {
        let p = Path::new("/v/2026-11-16.md");
        // A first heading isn't the title.
        let (fm, _) = split("---\ntags: [a]\n---\n# Sunday\n\ntext\n");
        assert_eq!(note_title(fm.as_ref(), p), ("2026-11-16".to_string(), TitleFrom::File));
        let (fm, _) = split("---\ntitle: Hello\n---\n# Other\n");
        assert_eq!(note_title(fm.as_ref(), p), ("Hello".to_string(), TitleFrom::Property));
    }

    #[test]
    fn frontmatter_round_trip() {
        let text = "---\ntitle: \"Plans: 2027\"\ntags: [work, ideas]\naliases:\n  - plans\n  - roadmap\nmeta:\n  owner: me\n  level: 2\ndraft: true\n---\n# Heading\nBody with #inline and `#not` a tag.\n";
        let (fm, body) = split(text);
        let fm = fm.unwrap();
        assert_eq!(fm.get("title"), Some(&Value::Text("Plans: 2027".into())));
        assert_eq!(fm.get("aliases"), Some(&Value::List(vec!["plans".into(), "roadmap".into()])));
        assert!(matches!(fm.get("meta"), Some(Value::Raw(_))));
        assert_eq!(fm.tags(), ["work", "ideas"]);
        assert_eq!(body, "# Heading\nBody with #inline and `#not` a tag.\n");
        assert_eq!(inline_tags(body), ["inline"]);
        // Written back, it reads the same (the nested map exactly as it was).
        let again = join(Some(&fm), body);
        let (fm2, body2) = split(&again);
        assert_eq!(fm2.unwrap(), fm);
        assert_eq!(body2, body);
        assert!(again.contains("meta:\n  owner: me\n  level: 2\n"));
    }

    #[test]
    fn no_frontmatter_and_tags() {
        let (fm, body) = split("Just text\n---\nnot a block");
        assert!(fm.is_none());
        assert!(body.starts_with("Just text"));
        assert_eq!(inline_tags("# Heading\n#tag at start, issue #123, nested #area/sub\n```\n#code\n```"), ["tag", "area/sub"]);
        let (fm, _) = split("---\ntags: one two\n---\n");
        assert_eq!(fm.unwrap().tags(), ["one", "two"]);
    }

    #[test]
    fn rivet_memories_have_their_own_name() {
        let _env = crate::env_lock();
        assert_eq!(vault_name(&rivet_memories()), RIVET_MEMORIES);
        assert_eq!(vault_name(&rivet_memories_synced()), RIVET_MEMORIES);
        assert!(is_rivet_memories(&rivet_memories_synced()) && !is_local_rivet_memories(&rivet_memories_synced()));
        assert_eq!(vault_name(Path::new("/home/sam/Notes/Work")), "Work");
    }

    #[test]
    fn scans_a_vault() {
        let dir = std::env::temp_dir().join(format!("rivet-notes-test-{}", std::process::id()));
        let _ = std::fs::create_dir_all(dir.join("Projects/.git"));
        let _ = std::fs::create_dir_all(dir.join(".obsidian"));
        std::fs::write(dir.join("Inbox.md"), "Remember #todo\n").unwrap();
        std::fs::write(dir.join("Projects/Rivet.md"), "---\ntitle: Rivet\ntags: [work]\n---\nText\n").unwrap();
        std::fs::write(dir.join(".obsidian/hidden.md"), "x").unwrap();
        std::fs::write(dir.join("Projects/.git/x.md"), "x").unwrap();
        let notes = scan(&dir);
        assert_eq!(notes.iter().map(|n| n.rel.as_str()).collect::<Vec<_>>(), ["Inbox.md", "Projects/Rivet.md"]);
        assert_eq!(notes[1].title, "Rivet");
        assert_eq!(notes[1].folder(), "Projects");
        assert_eq!(notes[0].tags, ["todo"]);
        assert_eq!(folders(&dir), ["Projects"]);
        assert_eq!(note_file(&dir, "Inbox").file_name().unwrap(), "Inbox 2.md");
        for f in ["Inbox.md", "Projects/Rivet.md", ".obsidian/hidden.md", "Projects/.git/x.md"] {
            let _ = std::fs::remove_file(dir.join(f));
        }
        for d in ["Projects/.git", "Projects", ".obsidian", ""] {
            let _ = std::fs::remove_dir(dir.join(d));
        }
    }

    #[test]
    fn saving_keeps_frontmatter_as_it_was_read() {
        let read = "---\n# Imported from Jekyll\ntitle: Plans # for 2027\ntags:\n- work\n- ideas\nauthors: [\"Smith, John\"]\nup: [[Parent]]\nzip: \"01234\"\ndraft: \"true\"\n---\nOld text\n";
        let (fm, _) = split(read);
        let fm = fm.unwrap();
        // A list written without indenting is the key's list.
        assert_eq!(fm.get("tags"), Some(&Value::List(vec!["work".into(), "ideas".into()])));
        assert_eq!(fm.get("authors"), Some(&Value::List(vec!["Smith, John".into()])));
        assert_eq!(fm.get("up"), Some(&Value::Text("[[Parent]]".into())));
        // Only the text changed: the block is written back byte for byte.
        assert_eq!(rejoin(read, Some(&fm), "New text\n"), read.replace("Old text", "New text"));
        // One property changed: only its lines are written again.
        let mut edited = fm.clone();
        edited.set("tags", Value::List(vec!["work".into(), "ideas".into(), "a, b".into()]));
        let out = rejoin(read, Some(&edited), "Old text\n");
        assert_eq!(out, read.replace("tags:\n- work\n- ideas\n", "tags: [work, ideas, \"a, b\"]\n"));
        assert_eq!(split(&out).0.unwrap().get("tags"), edited.get("tags"));
        // Renamed in place, removed, and added at the end.
        let mut more = fm.clone();
        more.fields[4].0 = "postcode".into();
        more.fields.retain(|(k, _)| k != "draft");
        more.set("status", Value::Text("open".into()));
        let out = rejoin(read, Some(&more), "Old text\n");
        assert_eq!(out, read.replace("zip: \"01234\"\ndraft: \"true\"\n", "postcode: 01234\nstatus: open\n"));
        // A note without frontmatter gets a block only when it has properties.
        assert_eq!(rejoin("Text\n", None, "Text 2\n"), "Text 2\n");
    }

    #[test]
    fn a_note_changed_on_disk_is_never_written_over() {
        let dir = std::env::temp_dir().join(format!("rivet-notes-save-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("Plan.md");
        let read = "# Plan\none\ntwo\nthree\n";
        std::fs::write(&p, read).unwrap();
        let disk = std::fs::metadata(&p).unwrap().modified().ok();
        // Nothing else changed it: written as it is.
        assert_eq!(save(&p, read, disk, "# Plan\none\ntwo\nthree\nfour\n", "Desk").unwrap(), Saved::Written);
        let (read, disk) = (std::fs::read_to_string(&p).unwrap(), std::fs::metadata(&p).unwrap().modified().ok());
        // Changed elsewhere on other lines: both changes are kept.
        std::thread::sleep(std::time::Duration::from_millis(20));
        std::fs::write(&p, "# Plan\nONE\ntwo\nthree\nfour\n").unwrap();
        let saved = save(&p, &read, disk, "# Plan\none\ntwo\nthree\nfour\nfive\n", "Desk").unwrap();
        assert_eq!(saved, Saved::Merged("# Plan\nONE\ntwo\nthree\nfour\nfive\n".into()));
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "# Plan\nONE\ntwo\nthree\nfour\nfive\n");
        let (read, disk) = (std::fs::read_to_string(&p).unwrap(), std::fs::metadata(&p).unwrap().modified().ok());
        // Changed elsewhere on the same line: the file keeps that, and this text goes beside it.
        std::thread::sleep(std::time::Duration::from_millis(20));
        std::fs::write(&p, "# Plan\nTheirs\ntwo\nthree\nfour\nfive\n").unwrap();
        let Saved::Copied(kept, copy) = save(&p, &read, disk, "# Plan\nMine\ntwo\nthree\nfour\nfive\n", "Desk").unwrap() else { panic!("not copied") };
        assert_eq!((kept.as_str(), std::fs::read_to_string(&p).unwrap().as_str()), ("# Plan\nTheirs\ntwo\nthree\nfour\nfive\n", "# Plan\nTheirs\ntwo\nthree\nfour\nfive\n"));
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), "# Plan\nMine\ntwo\nthree\nfour\nfive\n");
        assert!(rivet_merge::copy::parse(&copy.file_name().unwrap().to_string_lossy()).is_some_and(|c| c.device == "Desk" && c.note == "Plan.md"));
        // A folder that's gone is an error, not a quiet loss.
        assert!(save(&dir.join("Gone/Note.md"), "", None, "text", "Desk").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_title_starting_with_a_dot_makes_a_file_notes_can_see() {
        let dir = std::env::temp_dir().join(format!("rivet-notes-dot-{}", std::process::id()));
        assert_eq!(note_file(&dir, ".plan").file_name().unwrap(), "plan.md");
        assert_eq!(note_file(&dir, "...").file_name().unwrap(), "Untitled.md");
    }
}
