//! Markdown as language servers write it (hover, documentation, signature help), drawn in the
//! window: paragraphs, headings, lists, rules, code blocks in the code's colors, and inline code,
//! bold, italics and links. Anything else shows as its text.

use eframe::egui::{self, Color32, FontId, Stroke, text::LayoutJob};
use rivet_look::fonts;
use rivet_look::highlight::Colors;

/// A file name that picks the colors for a code block's language.
fn file_for(lang: &str) -> String {
    let lang = lang.trim().to_lowercase();
    let ext = match lang.as_str() {
        "rust" | "rs" => "rs",
        "python" | "py" => "py",
        "javascript" | "js" => "js",
        "typescript" | "ts" => "ts",
        "c" | "h" => "c",
        "cpp" | "c++" => "cpp",
        "go" => "go",
        "sh" | "bash" | "shell" | "shellscript" => "sh",
        "json" => "json",
        "toml" => "toml",
        "yaml" | "yml" => "yaml",
        "html" => "html",
        "css" => "css",
        "" => "rs",
        other => other,
    };
    format!("code.{ext}")
}

/// One piece of a document.
#[derive(Debug, PartialEq)]
enum Block {
    Para(String),
    Heading(String),
    Item(String),
    Rule,
    Code(String, String),
}

fn blocks(md: &str) -> Vec<Block> {
    let mut out = Vec::new();
    let mut para: Vec<String> = Vec::new();
    let flush = |para: &mut Vec<String>, out: &mut Vec<Block>| {
        if !para.is_empty() {
            out.push(Block::Para(para.join(" ")));
            para.clear();
        }
    };
    let mut lines = md.lines();
    while let Some(line) = lines.next() {
        let l = line.trim();
        if let Some(lang) = l.strip_prefix("```") {
            flush(&mut para, &mut out);
            let mut code = Vec::new();
            for c in lines.by_ref() {
                if c.trim_start().starts_with("```") {
                    break;
                }
                code.push(c);
            }
            out.push(Block::Code(lang.to_string(), code.join("\n")));
        } else if l.is_empty() {
            flush(&mut para, &mut out);
        } else if l.len() >= 3 && (l.chars().all(|c| c == '-') || l.chars().all(|c| c == '*') || l.chars().all(|c| c == '_')) {
            flush(&mut para, &mut out);
            out.push(Block::Rule);
        } else if l.starts_with('#') {
            flush(&mut para, &mut out);
            out.push(Block::Heading(l.trim_start_matches('#').trim().to_string()));
        } else if let Some(rest) = l.strip_prefix("- ").or_else(|| l.strip_prefix("* ")).or_else(|| l.strip_prefix("+ ")) {
            flush(&mut para, &mut out);
            out.push(Block::Item(rest.to_string()));
        } else if let Some((n, rest)) = l.split_once(". ").filter(|(n, _)| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit())) {
            flush(&mut para, &mut out);
            out.push(Block::Item(format!("{n}. {rest}")));
        } else if line.ends_with("  ") || line.ends_with('\\') {
            para.push(l.trim_end_matches('\\').to_string());
            let joined = para.join(" ");
            para.clear();
            para.push(format!("{joined}\n"));
        } else {
            para.push(l.to_string());
        }
    }
    flush(&mut para, &mut out);
    // Blank lines inside a paragraph's hard break leave "\n " behind.
    for b in &mut out {
        if let Block::Para(p) = b {
            *p = p.replace("\n ", "\n");
        }
    }
    out
}

/// Inline marks: `code`, **bold**, *italic* or _italic_, [links](…), escapes and a few entities.
/// The colors text is drawn in: plain, strong (bold, code), links, and behind inline code.
#[derive(Clone, Copy)]
struct Ink {
    color: Color32,
    strong: Color32,
    link: Color32,
    code_bg: Color32,
}

fn inline(s: &str, job: &mut LayoutJob, font: &FontId, code: &FontId, ink: Ink) {
    let Ink { color, strong, link, code_bg } = ink;
    let s = s.replace("&nbsp;", " ").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&");
    let cs: Vec<char> = s.chars().collect();
    let mut buf = String::new();
    let (mut bold, mut italic) = (false, false);
    let fmt = |bold: bool, italic: bool| egui::TextFormat { font_id: font.clone(), color: if bold { strong } else { color }, italics: italic, ..Default::default() };
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        let flush = |buf: &mut String, job: &mut LayoutJob, bold: bool, italic: bool| {
            if !buf.is_empty() {
                job.append(buf, 0.0, fmt(bold, italic));
                buf.clear();
            }
        };
        if c == '\\' && i + 1 < cs.len() && cs[i + 1].is_ascii_punctuation() {
            buf.push(cs[i + 1]);
            i += 2;
        } else if c == '`' {
            let ticks = cs[i..].iter().take_while(|c| **c == '`').count();
            let close = (i + ticks..cs.len()).find(|&j| cs[j..].iter().take_while(|c| **c == '`').count() == ticks);
            match close {
                Some(j) => {
                    flush(&mut buf, job, bold, italic);
                    let inner: String = cs[i + ticks..j].iter().collect();
                    job.append(inner.trim(), 0.0, egui::TextFormat { font_id: code.clone(), color: strong, background: code_bg, ..Default::default() });
                    i = j + ticks;
                }
                None => {
                    buf.extend(&cs[i..i + ticks]);
                    i += ticks;
                }
            }
        } else if (c == '*' || c == '_') && i + 1 < cs.len() && cs[i + 1] == c {
            flush(&mut buf, job, bold, italic);
            bold = !bold;
            i += 2;
        } else if (c == '*' || c == '_') && (c == '*' || i == 0 || !cs[i - 1].is_alphanumeric()) && (italic || cs.get(i + 1).is_some_and(|n| !n.is_whitespace())) && (c == '*' || !italic || cs.get(i + 1).is_none_or(|n| !n.is_alphanumeric())) {
            flush(&mut buf, job, bold, italic);
            italic = !italic;
            i += 1;
        } else if c == '[' {
            // [text](address): the text, as a link would look.
            let close = cs[i..].iter().position(|c| *c == ']').map(|p| i + p);
            match close.filter(|&j| cs.get(j + 1) == Some(&'(') || (j > i + 1 && cs[i + 1] == '`')) {
                Some(j) => {
                    flush(&mut buf, job, bold, italic);
                    let text: String = cs[i + 1..j].iter().collect();
                    let text = text.trim_matches('`');
                    job.append(text, 0.0, egui::TextFormat { font_id: font.clone(), color: link, underline: Stroke::new(1.0, link.gamma_multiply(0.5)), ..Default::default() });
                    // A Rust doc link ([`Vec`]) has no address after it.
                    i = if cs.get(j + 1) == Some(&'(') { cs[j..].iter().position(|c| *c == ')').map(|p| j + p + 1).unwrap_or(cs.len()) } else { j + 1 };
                }
                None => {
                    buf.push(c);
                    i += 1;
                }
            }
        } else {
            buf.push(c);
            i += 1;
        }
    }
    if !buf.is_empty() {
        job.append(&buf, 0.0, fmt(bold, italic));
    }
}

/// Draw `md`, at most about `max_blocks` pieces of it; `code` is the font for code.
pub(crate) fn show(ui: &mut egui::Ui, md: &str, code: &FontId, colors: &Colors, max_blocks: usize) {
    let v = ui.visuals().clone();
    let text_font = fonts::ui_font(13.0);
    let ink = Ink { color: v.text_color(), strong: v.strong_text_color(), link: v.hyperlink_color, code_bg: v.text_color().gamma_multiply(0.08) };
    ui.spacing_mut().item_spacing.y = 4.0;
    let all = blocks(md);
    let more = all.len() > max_blocks;
    for b in all.into_iter().take(max_blocks) {
        match b {
            Block::Code(lang, body) => {
                let mut job = rivet_look::highlight::layout(&body, &file_for(&lang), colors, code.clone());
                job.wrap.max_width = ui.available_width();
                ui.add(egui::Label::new(job).wrap());
            }
            Block::Rule => {
                ui.separator();
            }
            Block::Heading(h) => {
                let mut job = LayoutJob::default();
                inline(&h, &mut job, &fonts::ui_font(14.0), code, Ink { color: ink.strong, ..ink });
                ui.add(egui::Label::new(job).wrap());
            }
            Block::Item(t) => {
                let mut job = LayoutJob::default();
                let bullet = if t.chars().next().is_some_and(|c| c.is_ascii_digit()) { "" } else { "•  " };
                job.append(bullet, 0.0, egui::TextFormat { font_id: text_font.clone(), color: v.weak_text_color(), ..Default::default() });
                inline(&t, &mut job, &text_font, code, ink);
                ui.add(egui::Label::new(job).wrap());
            }
            Block::Para(p) => {
                let mut job = LayoutJob::default();
                inline(&p, &mut job, &text_font, code, ink);
                ui.add(egui::Label::new(job).wrap());
            }
        }
    }
    if more {
        ui.label(egui::RichText::new("…").color(v.weak_text_color()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(s: &str) -> String {
        let mut job = LayoutJob::default();
        let f = FontId::monospace(12.0);
        inline(s, &mut job, &f, &f, Ink { color: Color32::WHITE, strong: Color32::WHITE, link: Color32::WHITE, code_bg: Color32::BLACK });
        job.text
    }

    #[test]
    fn blocks_and_marks() {
        let md = "```rust\nfn len(&self) -> usize\n```\n\n---\n\nThe **length**, in\nbytes.\n\n# Panics\n- when `x` is empty\n1. first";
        assert_eq!(blocks(md), vec![Block::Code("rust".into(), "fn len(&self) -> usize".into()), Block::Rule, Block::Para("The **length**, in bytes.".into()), Block::Heading("Panics".into()), Block::Item("when `x` is empty".into()), Block::Item("1. first".into()),]);
        // No marks left showing.
        assert_eq!(plain("The **length** of `self`, *really*."), "The length of self, really.");
        assert_eq!(plain("see [`Vec`](https://doc.rust-lang.org) and snake_case_name"), "see Vec and snake_case_name");
        assert_eq!(plain("a\\_b \\*c\\* &lt;T&gt;"), "a_b *c* <T>");
        assert_eq!(plain("of this [`Iterator`] are [x]"), "of this Iterator are [x]");
        assert_eq!(plain("``a`b``"), "a`b");
    }
}
