//! The text in a file, by what kind of file it is: plain text and code as they are, PDFs
//! through `rivet-doc` (when PDFium is installed), and OpenDocument and Office files from the
//! XML inside their zips. Everything else is found by its name only.

use std::io::Read;
use std::path::Path;
use std::time::{Duration, Instant};

/// The most of a file's folded text that's kept.
pub const TEXT_LIMIT: usize = 256 * 1024;
/// The most of a plain file that's read to get it.
const READ_LIMIT: u64 = 2 * 1024 * 1024;
/// Documents past this are found by name only.
const DOC_LIMIT: u64 = 96 * 1024 * 1024;
/// The most a zipped XML part may unpack to.
const XML_LIMIT: u64 = 16 * 1024 * 1024;
/// How long one PDF may take, and how many of its pages are read.
const PDF_TIME: Duration = Duration::from_secs(8);
const PDF_PAGES: usize = 400;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Read as text, unless it turns out not to be.
    Text,
    Pdf,
    /// OpenDocument: text, spreadsheets, presentations.
    Odf,
    Word,
    Sheet,
    Slides,
    /// Pictures, sound, video, archives, programs: the name only.
    Name,
}

/// File endings that are never text, so the file isn't opened to find out.
const NOT_TEXT: &[&str] = &[
    "png", "jpg", "jpeg", "jfif", "gif", "webp", "bmp", "tif", "tiff", "ico", "heic", "heif", "avif", "raw", "cr2", "nef", "dng", "psd", "xcf", "kra", "mp3", "flac", "ogg", "oga", "opus", "wav", "m4a", "aac", "wma", "mid", "mp4", "mkv", "webm", "avi", "mov", "wmv", "m4v", "mpg", "mpeg", "zip",
    "gz", "tgz", "bz2", "xz", "zst", "7z", "rar", "tar", "iso", "img", "dmg", "deb", "rpm", "apk", "appimage", "flatpak", "jar", "exe", "dll", "so", "o", "a", "bin", "dat", "db", "sqlite", "sqlite3", "ttf", "otf", "woff", "woff2", "epub", "mobi", "djvu", "cbz", "cbr", "cb7", "doc", "xls", "ppt",
    "pages", "numbers", "key", "class", "pyc", "wasm", "blend", "stl", "pak",
];

pub fn kind(path: &Path) -> Kind {
    let end = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    match end.as_str() {
        "pdf" => Kind::Pdf,
        "odt" | "ods" | "odp" | "ott" | "fodt" => Kind::Odf,
        "docx" | "docm" => Kind::Word,
        "xlsx" | "xlsm" => Kind::Sheet,
        "pptx" | "pptm" => Kind::Slides,
        e if NOT_TEXT.contains(&e) => Kind::Name,
        _ => Kind::Text,
    }
}

/// The file's text, or None when it has none worth keeping (or can't be read).
pub fn text(path: &Path, kind: Kind, size: u64) -> Option<String> {
    match kind {
        Kind::Name => None,
        Kind::Text => plain(path),
        _ if size > DOC_LIMIT => None,
        Kind::Pdf => pdf(path),
        Kind::Odf if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("fodt")) => plain(path).map(|x| strip_xml(&x)),
        Kind::Odf => zipped(path, |n| n == "content.xml"),
        Kind::Word => zipped(path, |n| n == "word/document.xml"),
        Kind::Sheet => zipped(path, |n| n == "xl/sharedStrings.xml"),
        Kind::Slides => zipped(path, |n| n.starts_with("ppt/slides/slide") && n.ends_with(".xml")),
    }
}

/// Whether a kind is parsed by code that a damaged file could crash, so the indexer notes
/// which file it is on before it starts.
pub fn risky(kind: Kind) -> bool {
    !matches!(kind, Kind::Text | Kind::Name)
}

fn plain(path: &Path) -> Option<String> {
    let mut bytes = Vec::new();
    std::fs::File::open(path).ok()?.take(READ_LIMIT).read_to_end(&mut bytes).ok()?;
    // A zero byte early on: not text (UTF-16 is, and says so first).
    let utf16 = bytes.starts_with(&[0xFF, 0xFE]) || bytes.starts_with(&[0xFE, 0xFF]);
    if utf16 {
        let le = bytes[0] == 0xFF;
        let units: Vec<u16> = bytes[2..].as_chunks::<2>().0.iter().map(|c| if le { u16::from_le_bytes(*c) } else { u16::from_be_bytes(*c) }).collect();
        return Some(String::from_utf16_lossy(&units));
    }
    if bytes.iter().take(8192).any(|b| *b == 0) {
        return None;
    }
    match String::from_utf8(bytes) {
        Ok(s) => Some(s),
        // Cut mid-letter by the limit, or another encoding: what reads, with the rest marked.
        Err(e) => {
            let s = String::from_utf8_lossy(e.as_bytes());
            let bad = s.chars().filter(|c| *c == '\u{fffd}').count();
            (bad * 10 < s.chars().count().max(1)).then(|| s.into_owned())
        }
    }
}

fn pdf(path: &Path) -> Option<String> {
    if rivet_doc::pdfium_status() == rivet_doc::PdfiumStatus::Missing {
        return None;
    }
    let mut doc = rivet_doc::open(path, None).ok()?;
    let (mut out, started) = (String::new(), Instant::now());
    for page in 0..doc.page_count().min(PDF_PAGES) {
        if let Some(t) = doc.text(page) {
            out.extend(t.chars.iter());
            out.push('\n');
        }
        if out.len() >= TEXT_LIMIT * 2 || started.elapsed() > PDF_TIME {
            break;
        }
    }
    Some(out)
}

/// The text of the XML parts of a zip that `pick` chooses, in the order of their names.
fn zipped(path: &Path, pick: impl Fn(&str) -> bool) -> Option<String> {
    let mut zip = zip::ZipArchive::new(std::fs::File::open(path).ok()?).ok()?;
    let mut names: Vec<String> = zip.file_names().filter_map(Result::ok).filter(|n| pick(n)).map(|n| n.into_owned()).collect();
    // slide2 before slide10.
    names.sort_by_key(|n| (n.len(), n.clone()));
    let (mut out, mut left) = (String::new(), XML_LIMIT);
    for name in names {
        let mut xml = Vec::new();
        zip.by_name(&name).ok()?.take(left).read_to_end(&mut xml).ok()?;
        left = left.saturating_sub(xml.len() as u64);
        out.push_str(&strip_xml(&String::from_utf8_lossy(&xml)));
        out.push('\n');
        if left == 0 || out.len() >= TEXT_LIMIT * 2 {
            break;
        }
    }
    Some(out)
}

/// Elements that end a run of words: paragraphs, headings, line breaks, tabs, cells.
const BREAKS: &[&str] = &["w:p", "w:br", "w:tab", "w:tc", "text:p", "text:h", "text:line-break", "text:tab", "text:s", "table:table-cell", "a:p", "a:br", "si", "draw:page"];

/// The words of an XML document: what's between its tags, with a space where a paragraph,
/// cell or line ends and none where a word is only split between two runs.
fn strip_xml(xml: &str) -> String {
    let mut out = String::with_capacity(xml.len() / 4);
    let mut rest = xml;
    while let Some(lt) = rest.find('<') {
        unescape(&rest[..lt], &mut out);
        let Some(gt) = rest[lt..].find('>') else { return out };
        let tag = &rest[lt + 1..lt + gt];
        let name = tag.trim_start_matches('/').split(|c: char| c.is_whitespace() || c == '/').next().unwrap_or("");
        if BREAKS.contains(&name) && !out.ends_with(' ') {
            out.push(' ');
        }
        rest = &rest[lt + gt + 1..];
    }
    unescape(rest, &mut out);
    out
}

fn unescape(text: &str, out: &mut String) {
    let mut rest = text;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        rest = &rest[amp..];
        let Some(semi) = rest.find(';').filter(|s| *s <= 10) else {
            out.push('&');
            rest = &rest[1..];
            continue;
        };
        let name = &rest[1..semi];
        let c = match name {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ => name.strip_prefix("#x").or_else(|| name.strip_prefix("#X")).map(|h| u32::from_str_radix(h, 16)).or_else(|| name.strip_prefix('#').map(|d| d.parse::<u32>())).and_then(|n| n.ok()).and_then(char::from_u32),
        };
        match c {
            Some(c) => {
                out.push(c);
                rest = &rest[semi + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn kinds_by_ending() {
        assert_eq!(kind(Path::new("a/Report.PDF")), Kind::Pdf);
        assert_eq!(kind(Path::new("a/notes.md")), Kind::Text);
        assert_eq!(kind(Path::new("a/Makefile")), Kind::Text);
        assert_eq!(kind(Path::new("a/letter.docx")), Kind::Word);
        assert_eq!(kind(Path::new("a/photo.JPG")), Kind::Name);
    }

    #[test]
    fn words_of_xml_keep_split_words_whole() {
        let xml = r#"<w:p><w:r><w:t>Hel</w:t></w:r><w:r><w:t>lo</w:t></w:r></w:p><w:p><w:r><w:t xml:space="preserve">Tom &amp; Jerry &#233;t&#xE9; &bogus; a &lt; b</w:t></w:r></w:p>"#;
        assert_eq!(strip_xml(xml).trim(), "Hello Tom & Jerry été &bogus; a < b");
    }

    /// A zip with one stored part, as a document's would be.
    pub(crate) fn zip_with(path: &Path, name: &str, xml: &str) {
        let mut z = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
        z.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
        z.write_all(xml.as_bytes()).unwrap();
        z.finish().unwrap();
    }

    #[test]
    fn reads_documents_and_leaves_binaries() {
        let dir = std::env::temp_dir().join(format!("rivet-search-extract-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let docx = dir.join("a.docx");
        zip_with(&docx, "word/document.xml", "<w:document><w:body><w:p><w:r><w:t>Lease agreement</w:t></w:r></w:p></w:body></w:document>");
        assert_eq!(text(&docx, kind(&docx), 100).unwrap().trim(), "Lease agreement");
        let odt = dir.join("a.odt");
        zip_with(&odt, "content.xml", "<office:text><text:h>Minutes</text:h><text:p>Budget approved</text:p></office:text>");
        assert_eq!(text(&odt, kind(&odt), 100).unwrap().trim(), "Minutes Budget approved");
        let bin = dir.join("thing");
        std::fs::write(&bin, [1u8, 2, 0, 0, 3]).unwrap();
        assert_eq!(text(&bin, kind(&bin), 5), None);
        let txt = dir.join("plain");
        std::fs::write(&txt, "héllo").unwrap();
        assert_eq!(text(&txt, kind(&txt), 5).as_deref(), Some("héllo"));
        let utf16 = dir.join("wide.txt");
        std::fs::write(&utf16, [0xFF, 0xFE, b'h', 0, b'i', 0]).unwrap();
        assert_eq!(text(&utf16, kind(&utf16), 6).as_deref(), Some("hi"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
