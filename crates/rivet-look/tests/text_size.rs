//! Text drawn at a fixed size follows the text size: `RichText::size` gets a size times
//! `fonts::scale()`, never a bare number (docs/accessibility.md).

use std::path::Path;

fn rust_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let p = e.path();
        let name = e.file_name();
        if p.is_dir() {
            if name != "target" && name != "tests" {
                rust_files(&p, out);
            }
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

fn bare_size(line: &str) -> bool {
    let mut rest = line;
    while let Some(i) = rest.find(".size(") {
        rest = &rest[i + 6..];
        let arg = rest.split(')').next().unwrap_or("").trim();
        if !arg.is_empty() && arg.chars().all(|c| c.is_ascii_digit() || c == '.') {
            return true;
        }
    }
    false
}

#[test]
fn rich_text_sizes_follow_the_text_size() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    rust_files(&root.join("apps"), &mut files);
    rust_files(&root.join("crates"), &mut files);
    let mut bad = Vec::new();
    for f in files {
        let Ok(text) = std::fs::read_to_string(&f) else { continue };
        for (n, line) in text.lines().enumerate() {
            if line.contains("RichText") && bare_size(line) {
                bad.push(format!("{}:{}", f.strip_prefix(&root).unwrap_or(&f).display(), n + 1));
            }
        }
    }
    assert!(bad.is_empty(), "RichText at a bare size, which the text size can't reach (multiply it by fonts::scale()):\n{}", bad.join("\n"));
}

#[test]
fn bare_sizes_are_found() {
    assert!(bare_size(r#"RichText::new("a").size(12.0).strong()"#));
    assert!(!bare_size(r#"RichText::new("a").size(12.0 * fonts::scale())"#));
    assert!(!bare_size(r#"RichText::new("a").size(size)"#));
}
