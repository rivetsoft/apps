//! The Print portal's settings: what the print window shows and asks, in the portal's words
//! (GTK's print settings and page setup, as strings), and the `lp` command that sends a file
//! with them to CUPS. The app has already drawn the pages, in the size and orientation chosen
//! and only the pages asked for; the printer is told the copies, paper, color and sides.

use serde_json::{Value as Json, json};

/// Paper sizes offered: the portal's name, CUPS' name, and the size in millimeters.
pub const PAPERS: &[(&str, &str, f64, f64)] = &[("na_letter", "Letter", 215.9, 279.4), ("na_legal", "Legal", 215.9, 355.6), ("iso_a4", "A4", 210.0, 297.0), ("iso_a5", "A5", 148.0, 210.0), ("iso_a3", "A3", 297.0, 420.0), ("jis_b5", "B5", 182.0, 257.0), ("na_executive", "Executive", 184.15, 266.7)];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sides {
    One,
    /// Turned like a book's pages.
    LongEdge,
    /// Turned like a notepad's.
    ShortEdge,
}

impl Sides {
    fn portal(self) -> &'static str {
        match self {
            Sides::One => "simplex",
            Sides::LongEdge => "horizontal",
            Sides::ShortEdge => "vertical",
        }
    }

    fn cups(self) -> &'static str {
        match self {
            Sides::One => "one-sided",
            Sides::LongEdge => "two-sided-long-edge",
            Sides::ShortEdge => "two-sided-short-edge",
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Sides::One => "one",
            Sides::LongEdge => "long",
            Sides::ShortEdge => "short",
        }
    }

    pub fn from_word(w: &str) -> Sides {
        match w {
            "long" | "horizontal" => Sides::LongEdge,
            "short" | "vertical" => Sides::ShortEdge,
            _ => Sides::One,
        }
    }
}

/// One print job's settings.
#[derive(Clone, Debug, PartialEq)]
pub struct Job {
    /// The CUPS queue.
    pub printer: String,
    pub copies: u32,
    /// The pages to print as "1-3,5", or None for all of them.
    pub pages: Option<String>,
    /// The portal's paper name (`PAPERS`).
    pub paper: String,
    pub landscape: bool,
    pub color: bool,
    pub sides: Sides,
}

/// The paper the person's country uses: Letter in the US, Canada, Mexico and the Philippines
/// (and a few more), A4 everywhere else.
pub fn local_paper() -> &'static str {
    let lang = ["LC_PAPER", "LC_ALL", "LANG"].iter().filter_map(|k| std::env::var(k).ok()).find(|v| !v.is_empty()).unwrap_or_default();
    paper_for(&lang)
}

fn paper_for(lang: &str) -> &'static str {
    let country = lang.split(['.', '@']).next().unwrap_or_default().split('_').nth(1).unwrap_or_default();
    if ["US", "CA", "MX", "PH", "CL", "CO", "VE", "PR", "GT", "CR", "SV"].contains(&country) { "na_letter" } else { "iso_a4" }
}

/// A page range as the person typed it, made tidy, or None when it can't be read: numbers and
/// ranges ("1-3, 5") from 1 up, ranges low to high.
pub fn tidy_pages(typed: &str) -> Option<String> {
    let mut out = Vec::new();
    for part in typed.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        match part.split_once('-') {
            Some((a, b)) => {
                let (a, b): (u32, u32) = (a.trim().parse().ok()?, b.trim().parse().ok()?);
                if a == 0 || b < a {
                    return None;
                }
                out.push(format!("{a}-{b}"));
            }
            None => {
                let n: u32 = part.parse().ok()?;
                if n == 0 {
                    return None;
                }
                out.push(n.to_string());
            }
        }
    }
    (!out.is_empty()).then(|| out.join(","))
}

impl Job {
    /// The settings the app passed in (what it printed with last), filled in with this
    /// computer's defaults: `default_printer` and the local paper.
    pub fn from_settings(get: impl Fn(&str) -> Option<String>, default_printer: &str) -> Job {
        let pages = match get("print-pages").as_deref() {
            Some("ranges") => get("page-ranges").and_then(|r| tidy_pages(&r.replace(':', ","))),
            _ => None,
        };
        let paper = get("paper-format").filter(|p| PAPERS.iter().any(|(n, ..)| n == p)).unwrap_or_else(|| local_paper().to_string());
        Job {
            printer: get("printer").filter(|p| !p.is_empty()).unwrap_or_else(|| default_printer.to_string()),
            copies: get("n-copies").and_then(|n| n.parse().ok()).unwrap_or(1).clamp(1, 999),
            pages,
            paper,
            landscape: get("orientation").is_some_and(|o| o.contains("landscape")),
            color: get("use-color").is_none_or(|c| c != "false"),
            sides: Sides::from_word(get("duplex").as_deref().unwrap_or("simplex")),
        }
    }

    /// The print settings the app gets back.
    pub fn settings(&self) -> Vec<(&'static str, String)> {
        let mut out = vec![
            ("printer", self.printer.clone()),
            ("n-copies", self.copies.to_string()),
            ("print-pages", if self.pages.is_some() { "ranges" } else { "all" }.to_string()),
            ("orientation", if self.landscape { "landscape" } else { "portrait" }.to_string()),
            ("use-color", self.color.to_string()),
            ("duplex", self.sides.portal().to_string()),
            ("paper-format", self.paper.clone()),
        ];
        if let Some(p) = &self.pages {
            out.push(("page-ranges", p.clone()));
        }
        if let Some((_, _, w, h)) = PAPERS.iter().find(|(n, ..)| *n == self.paper) {
            out.push(("paper-width", w.to_string()));
            out.push(("paper-height", h.to_string()));
        }
        out
    }

    /// The page setup the app gets back: the paper's name and size in millimeters, its margins,
    /// and the orientation. Strings are the first list; numbers the second.
    #[allow(clippy::type_complexity)]
    pub fn page_setup(&self) -> (Vec<(&'static str, String)>, Vec<(&'static str, f64)>) {
        let (name, cups, w, h) = PAPERS.iter().find(|(n, ..)| *n == self.paper).copied().unwrap_or(PAPERS[2]);
        let strings = vec![("PPDName", cups.to_string()), ("Name", name.to_string()), ("DisplayName", cups.to_string()), ("Orientation", if self.landscape { "landscape" } else { "portrait" }.to_string())];
        // A quarter of an inch, which nearly every printer can reach.
        let margin = 6.35;
        let numbers = vec![("Width", w), ("Height", h), ("MarginTop", margin), ("MarginBottom", margin), ("MarginLeft", margin), ("MarginRight", margin)];
        (strings, numbers)
    }

    /// What `lp` is told after the queue: the copies, paper, color and sides. Page ranges and
    /// orientation are left out: the app drew only those pages, already turned.
    pub fn lp_args(&self, title: &str) -> Vec<String> {
        let cups = PAPERS.iter().find(|(n, ..)| *n == self.paper).map(|(_, c, ..)| *c).unwrap_or("A4");
        let title: String = title.chars().filter(|c| !c.is_control()).take(120).collect();
        let mut out = vec!["-n".to_string(), self.copies.to_string()];
        if !title.trim().is_empty() {
            out.extend(["-t".to_string(), title]);
        }
        for o in [format!("media={cups}"), format!("sides={}", self.sides.cups()), format!("print-color-mode={}", if self.color { "color" } else { "monochrome" })] {
            out.extend(["-o".to_string(), o]);
        }
        out
    }

    pub fn to_json(&self) -> Json {
        json!({ "printer": self.printer, "copies": self.copies, "pages": self.pages, "paper": self.paper, "landscape": self.landscape, "color": self.color, "sides": self.sides.word() })
    }

    /// The job as the print window answered it, on top of what it was asked with.
    pub fn from_json(j: &Json, was: &Job) -> Job {
        Job {
            printer: j["printer"].as_str().filter(|p| !p.is_empty()).unwrap_or(&was.printer).to_string(),
            copies: j["copies"].as_u64().map(|c| c.clamp(1, 999) as u32).unwrap_or(was.copies),
            pages: j["pages"].as_str().and_then(tidy_pages),
            paper: j["paper"].as_str().filter(|p| PAPERS.iter().any(|(n, ..)| n == p)).unwrap_or(&was.paper).to_string(),
            landscape: j["landscape"].as_bool().unwrap_or(was.landscape),
            color: j["color"].as_bool().unwrap_or(was.color),
            sides: j["sides"].as_str().map(Sides::from_word).unwrap_or(was.sides),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn job() -> Job {
        Job { printer: "Office".into(), copies: 2, pages: Some("1-3,5".into()), paper: "iso_a4".into(), landscape: true, color: false, sides: Sides::LongEdge }
    }

    #[test]
    fn page_ranges_are_read_or_refused() {
        assert_eq!(tidy_pages(" 1-3, 5 ,"), Some("1-3,5".into()));
        assert_eq!(tidy_pages("3-1"), None);
        assert_eq!(tidy_pages("0"), None);
        assert_eq!(tidy_pages("two"), None);
        assert_eq!(tidy_pages(""), None);
    }

    #[test]
    fn the_paper_follows_the_country() {
        assert_eq!(paper_for("en_US.UTF-8"), "na_letter");
        assert_eq!(paper_for("fr_CA.UTF-8"), "na_letter");
        assert_eq!(paper_for("de_DE.UTF-8"), "iso_a4");
        assert_eq!(paper_for("C.UTF-8"), "iso_a4");
    }

    #[test]
    fn settings_go_both_ways() {
        let j = job();
        let s = j.settings();
        let back = Job::from_settings(|k| s.iter().find(|(n, _)| *n == k).map(|(_, v)| v.clone()), "Other");
        assert_eq!(back, j);
        let fresh = Job::from_settings(|_| None, "Office");
        assert_eq!((fresh.printer.as_str(), fresh.copies, fresh.pages.clone(), fresh.color, fresh.sides), ("Office", 1, None, true, Sides::One));
    }

    #[test]
    fn lp_is_told_what_the_printer_does() {
        assert_eq!(job().lp_args("Trip\nreport"), ["-n", "2", "-t", "Tripreport", "-o", "media=A4", "-o", "sides=two-sided-long-edge", "-o", "print-color-mode=monochrome"]);
    }

    #[test]
    fn the_page_setup_is_in_millimeters() {
        let (strings, numbers) = Job { paper: "na_letter".into(), ..job() }.page_setup();
        assert!(strings.contains(&("Name", "na_letter".to_string())));
        assert!(numbers.contains(&("Width", 215.9)));
    }

    #[test]
    fn the_window_s_answer_is_checked() {
        let was = job();
        let j = Job::from_json(&json!({ "printer": "Photo", "copies": 5000, "pages": "x", "paper": "huge", "sides": "short" }), &was);
        assert_eq!((j.printer.as_str(), j.copies, j.pages, j.paper.as_str(), j.sides), ("Photo", 999, None, "iso_a4", Sides::ShortEdge));
    }
}
