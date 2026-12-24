//! Bar Charts, an example plugin for Rivet Notes (API 3): a fenced `chart` block drawn as bars,
//! from lines like `Mon: 3`, with `title: …` over them. It answers with the app's declarative
//! view, so Notes draws the bars in its own look; the note keeps its plain text. Its Order and
//! Most bars settings apply at once, without a restart. Its plugin.conf is beside it.
//!
//! ````markdown
//! ```chart
//! title: Coffee this week
//! Mon: 3
//! Tue: 5
//! ```
//! ````

use rivet_plugin::protocol::CodeBlock;
use rivet_plugin::protocol::view::{Node, Tone};
use rivet_plugin::{Cx, Plugin};

/// What a chart block says: its title and its bars, in the order written.
#[derive(Debug, Default, PartialEq)]
pub struct Chart {
    pub title: String,
    pub bars: Vec<(String, f64)>,
}

/// Reads `label: number` lines (`=` works too), `title: …`, and skips blank lines and `#` notes.
pub fn parse(text: &str) -> Chart {
    let mut c = Chart::default();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let Some((k, v)) = line.split_once([':', '=']) else { continue };
        let (k, v) = (k.trim(), v.trim());
        if k.eq_ignore_ascii_case("title") {
            c.title = v.to_string();
        } else if let Ok(n) = v.trim_end_matches('%').replace(',', "").parse::<f64>()
            && n.is_finite()
            && !k.is_empty()
        {
            c.bars.push((k.to_string(), n));
        }
    }
    c
}

/// A number as people write it: no `.0` on a whole one.
fn shown(n: f64) -> String {
    if n.fract() == 0.0 && n.abs() < 1e15 { format!("{}", n as i64) } else { format!("{n:.2}").trim_end_matches('0').trim_end_matches('.').to_string() }
}

/// The view: the title, a bar for each line (the longest full), and the rest past `most` added
/// up in a last bar.
pub fn view(c: &Chart, largest_first: bool, most: usize) -> Option<Node> {
    if c.bars.is_empty() {
        return None;
    }
    let mut bars = c.bars.clone();
    if largest_first {
        bars.sort_by(|a, b| b.1.total_cmp(&a.1));
    }
    if bars.len() > most {
        let rest: f64 = bars[most.saturating_sub(1)..].iter().map(|b| b.1).sum();
        let n = bars.len() - most + 1;
        bars.truncate(most.saturating_sub(1));
        bars.push((format!("{n} more"), rest));
    }
    let max = bars.iter().map(|b| b.1).fold(0.0_f64, f64::max);
    let mut items = Vec::new();
    if !c.title.is_empty() {
        items.push(Node::section(c.title.clone()));
    }
    for (label, n) in &bars {
        let value = if max > 0.0 { (n.max(0.0) / max) as f32 } else { 0.0 };
        let tone = if *n < 0.0 { Tone::Danger } else { Tone::Accent };
        items.push(Node::progress(label.clone(), value, shown(*n)).tone(tone));
    }
    let total: f64 = c.bars.iter().map(|b| b.1).sum();
    items.push(Node::row("Total", shown(total)).tone(Tone::Quiet));
    Some(Node::list(items))
}

struct Bars;

impl Plugin for Bars {
    fn codeblock(&mut self, cx: &mut Cx, block: &CodeBlock) -> Option<Node> {
        let most = cx.setting("most").parse::<usize>().ok().filter(|n| *n >= 1).unwrap_or(12);
        view(&parse(&block.text), cx.setting("order") == "largest first", most)
    }
}

fn main() {
    rivet_plugin::run(Bars);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_becomes_bars() {
        let c = parse("title: Coffee\nMon: 3\n# a note\nTue = 6\nWed: lots\n\nThu: 1,5");
        assert_eq!(c.title, "Coffee");
        assert_eq!(c.bars, [("Mon".to_string(), 3.0), ("Tue".to_string(), 6.0), ("Thu".to_string(), 15.0)]);
        let Some(Node::List(items)) = view(&c, false, 12) else { panic!() };
        assert_eq!(items[0], Node::section("Coffee"));
        assert_eq!(items[1], Node::progress("Mon", 0.2, "3"));
        assert_eq!(items[4], Node::row("Total", "24").tone(Tone::Quiet));
        let Some(Node::List(items)) = view(&c, true, 2) else { panic!() };
        assert_eq!(items[1], Node::progress("Thu", 1.0, "15"));
        assert_eq!(items[2], Node::progress("2 more", 0.6, "9"));
        assert_eq!(view(&parse("nothing here"), false, 12), None);
    }
}
