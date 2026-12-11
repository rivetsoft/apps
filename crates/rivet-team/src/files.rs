//! Files in conversations: what the person attached, copied into the conversation's own folder
//! under the data folder, and what Rivets made in their own working folders. Nothing here
//! reaches outside the data folder.

use std::path::{Path, PathBuf};

use crate::desk::{Conv, Desk, PERSON};

/// A text file up to this size goes into the prompt whole.
pub const TEXT_MAX: u64 = 64 * 1024;

/// The folder a conversation's attachments are copied into.
pub fn folder(root: &Path, conv: &Conv) -> PathBuf {
    root.join(conv.key().replace(':', "-"))
}

/// Copies a file into the conversation's folder, under its own name or the first free one
/// ("menu 2.pdf"), and returns that name.
pub fn attach(root: &Path, conv: &Conv, src: &Path) -> std::io::Result<String> {
    let name = src.file_name().and_then(|n| n.to_str()).unwrap_or_default();
    let (mut file, pick) = claim(root, conv, name)?;
    std::io::copy(&mut std::fs::File::open(src)?, &mut file)?;
    Ok(pick)
}

/// Writes bytes in as a file, as a pasted picture or a file sent to Burrow Bubble is.
pub fn attach_bytes(root: &Path, conv: &Conv, name: &str, bytes: &[u8]) -> std::io::Result<String> {
    use std::io::Write;
    let (mut file, pick) = claim(root, conv, name)?;
    file.write_all(bytes)?;
    Ok(pick)
}

/// Where a Rivet's computer leaves the files the Rivet sends into the conversation it's
/// answering (`rivet_computer::mcp::SEND`), in the data folder `data`. The tool server only
/// writes there. The team empties it when the Rivet's turn starts and takes what's there when
/// the turn ends, so a file goes to the conversation the turn is in and no other.
pub fn outbox(data: &Path, rivet: &str) -> PathBuf {
    data.join("outbox").join(rivet)
}

/// Attaches what a Rivet sent from its computer to the conversation its turn is in, and empties
/// its outbox. Returns the names they're kept under, in the order sent.
pub fn take_sent(root: &Path, outbox: &Path, conv: &Conv) -> Vec<String> {
    let names = rivet_computer::mcp::sent(outbox).iter().take(rivet_computer::mcp::SEND_FILES).filter_map(|f| attach(root, conv, f).ok()).collect();
    rivet_computer::mcp::clear_sent(outbox);
    names
}

/// A name an attachment can be kept under: a plain file name, not hidden, or "file".
pub fn clean_name(name: &str) -> String {
    let name = name.rsplit(['/', '\\']).next().unwrap_or_default().trim();
    let name: String = name.chars().filter(|c| !c.is_control()).take(120).collect();
    if name.is_empty() || name.starts_with('.') { "file".into() } else { name }
}

/// Makes the file a new attachment goes in, under its name or the first free one, so two
/// arriving at once never take the same name.
fn claim(root: &Path, conv: &Conv, name: &str) -> std::io::Result<(std::fs::File, String)> {
    let dir = folder(root, conv);
    std::fs::create_dir_all(&dir)?;
    let name = clean_name(name);
    let (stem, ext) = match name.rsplit_once('.') {
        Some((s, e)) if !s.is_empty() => (s.to_string(), format!(".{e}")),
        _ => (name.clone(), String::new()),
    };
    let mut pick = name.clone();
    let mut n = 2;
    loop {
        match std::fs::OpenOptions::new().write(true).create_new(true).open(dir.join(&pick)) {
            Ok(file) => return Ok((file, pick)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                pick = format!("{stem} {n}{ext}");
                n += 1;
            }
            Err(e) => return Err(e),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Picture,
    Text,
    Other,
}

pub fn kind(name: &str) -> Kind {
    let ext = name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default();
    match ext.as_str() {
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" => Kind::Picture,
        "txt" | "md" | "markdown" | "csv" | "tsv" | "json" | "toml" | "yaml" | "yml" | "ini" | "conf" | "log" | "rs" | "py" | "js" | "ts" | "html" | "css" | "sh" | "c" | "h" | "go" | "java" | "xml" | "sql" | "ics" => Kind::Text,
        _ => Kind::Other,
    }
}

/// A file's text, when it is text and small enough to send whole.
pub fn text_of(path: &Path) -> Option<String> {
    let meta = std::fs::metadata(path).ok()?;
    if meta.len() > TEXT_MAX {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    let text = String::from_utf8(bytes).ok()?;
    (!text.contains('\0')).then_some(text)
}

/// "240 KB".
pub fn size_text(bytes: u64) -> String {
    match bytes {
        1 => "1 byte".into(),
        b if b < 1024 => format!("{b} bytes"),
        b if b < 1024 * 1024 => format!("{} KB", b.div_ceil(1024)),
        b => format!("{:.1} MB", b as f64 / (1024.0 * 1024.0)),
    }
}

/// How an attachment is put in a prompt: a text file whole, anything else by name, with what
/// the Rivet can't do with it.
pub fn for_prompt(root: &Path, conv: &Conv, name: &str) -> String {
    let path = folder(root, conv).join(name);
    let size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
    if kind(name) == Kind::Text
        && let Some(text) = text_of(&path)
    {
        return format!("Attached {name}:\n~~~~\n{}\n~~~~\n", text.trim_end());
    }
    let what = if kind(name) == Kind::Picture { "a picture" } else { "a file" };
    format!("Attached {name} ({what}, {}). You can't open it here, so say so if you need what's in it.\n", size_text(size))
}

/// One file in the library: where it came from and who shared or made it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shared {
    pub path: PathBuf,
    pub name: String,
    pub size: u64,
    /// When it was shared or last changed, in seconds since 1970.
    pub at: u64,
    /// Who: the person or a Rivet's name.
    pub by: String,
    /// The conversation it was attached in, or None for a file a Rivet made.
    pub conv: Option<Conv>,
    /// The Rivet whose working folder it is in, by id.
    pub rivet: Option<String>,
}

fn modified(path: &Path) -> u64 {
    std::fs::metadata(path).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0)
}

/// Every file attached in a conversation and every file a Rivet made in its working folder
/// (data/rivets/ID, hidden files left out), newest first.
pub fn library(desk: &Desk, data: &Path) -> Vec<Shared> {
    let root = data.join("files");
    let mut out = Vec::new();
    let convs = desk.chats.keys().map(|id| Conv::Chat(id.clone())).chain(desk.rooms.iter().map(|r| Conv::Room(r.id.clone())));
    for conv in convs {
        for line in desk.lines(&conv) {
            for name in &line.files {
                let path = folder(&root, &conv).join(name);
                let Ok(meta) = std::fs::metadata(&path) else { continue };
                let rivet = match &conv {
                    Conv::Chat(id) => Some(id.clone()),
                    _ => desk.by_name(&line.speaker).map(|r| r.id.clone()),
                };
                out.push(Shared { name: name.clone(), size: meta.len(), at: if line.at > 0 { line.at } else { modified(&path) }, by: line.speaker.clone(), conv: Some(conv.clone()), rivet, path });
            }
        }
    }
    for r in &desk.rivets {
        let mut stack = vec![(data.join("rivets").join(&r.id), 0)];
        while let Some((dir, depth)) = stack.pop() {
            let Ok(entries) = std::fs::read_dir(&dir) else { continue };
            for e in entries.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if name.starts_with('.') {
                    continue;
                }
                let path = e.path();
                match e.file_type() {
                    Ok(t) if t.is_dir() && depth < 3 => stack.push((path, depth + 1)),
                    Ok(t) if t.is_file() => {
                        let size = e.metadata().map(|m| m.len()).unwrap_or(0);
                        out.push(Shared { at: modified(&path), name, size, by: r.name.clone(), conv: None, rivet: Some(r.id.clone()), path });
                    }
                    _ => {}
                }
            }
        }
    }
    out.sort_by_key(|f| std::cmp::Reverse(f.at));
    out
}

/// Whether a library entry was shared by the person.
pub fn by_you(f: &Shared) -> bool {
    f.by == PERSON
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desk::Line;

    #[test]
    fn a_size_reads_in_the_unit_that_fits() {
        // The web app's fileSize writes the same words for the same sizes.
        let said: Vec<String> = [0, 1, 2, 1023, 1024, 1025, 48 * 1024, 1024 * 1024 - 1, 1024 * 1024, 1_400_000, 26 * 1024 * 1024].into_iter().map(size_text).collect();
        assert_eq!(said, ["0 bytes", "1 byte", "2 bytes", "1023 bytes", "1 KB", "2 KB", "48 KB", "1024 KB", "1.0 MB", "1.3 MB", "26.0 MB"]);
    }

    #[test]
    fn an_attachment_is_copied_into_its_conversation_and_listed() {
        let data = std::env::temp_dir().join(format!("rivet-team-files-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&data);
        std::fs::create_dir_all(&data).unwrap();
        let src = data.join("menu.txt");
        std::fs::write(&src, "Soup\nBread\n").unwrap();
        let conv = Conv::Chat("nova".into());
        let root = data.join("files");
        assert_eq!(attach(&root, &conv, &src).unwrap(), "menu.txt");
        assert_eq!(attach(&root, &conv, &src).unwrap(), "menu 2.txt", "a second copy gets a free name");
        assert!(folder(&root, &conv).join("menu.txt").is_file() && src.is_file(), "copied, not moved");
        assert_eq!(attach_bytes(&root, &conv, "../../.hidden", b"x").unwrap(), "file", "a sent name can't leave the folder or hide");
        assert_eq!(attach_bytes(&root, &conv, "a/b\\menu.txt", b"x").unwrap(), "menu 3.txt");
        assert_eq!(std::fs::read(folder(&root, &conv).join("menu.txt")).unwrap(), b"Soup\nBread\n");
        let prompt = for_prompt(&root, &conv, "menu.txt");
        assert!(prompt.contains("Attached menu.txt:") && prompt.contains("Soup\nBread"), "{prompt}");
        std::fs::write(folder(&root, &conv).join("photo.png"), [0u8, 1, 2]).unwrap();
        assert!(for_prompt(&root, &conv, "photo.png").contains("a picture, 3 bytes). You can't open it here"));
        let mut desk = Desk::sample();
        desk.push(&conv, Line { files: vec!["menu.txt".into(), "photo.png".into()], ..Line::said(PERSON, "Here's the menu") });
        std::fs::create_dir_all(data.join("rivets/nova/.claude")).unwrap();
        std::fs::write(data.join("rivets/nova/plan.md"), "# Plan").unwrap();
        std::fs::write(data.join("rivets/nova/.claude/settings.json"), "{}").unwrap();
        let lib = library(&desk, &data);
        let names: Vec<&str> = lib.iter().map(|f| f.name.as_str()).collect();
        assert!(names.contains(&"menu.txt") && names.contains(&"photo.png") && names.contains(&"plan.md"), "{names:?}");
        assert!(!names.contains(&"settings.json"), "hidden folders stay out of the library");
        let plan = lib.iter().find(|f| f.name == "plan.md").unwrap();
        assert_eq!((plan.by.as_str(), plan.rivet.as_deref(), plan.conv.is_none()), ("Nova", Some("nova"), true));
        assert!(lib.iter().filter(|f| f.conv.is_some()).all(by_you));
        let _ = std::fs::remove_dir_all(&data);
    }
}
