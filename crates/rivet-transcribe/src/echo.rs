//! The microphone also hears the others when they come out of the speakers. A "you" line that
//! overlaps one of theirs and says nearly the same words is that echo, and is dropped.

use crate::Segment;

/// Whether two stretches of time overlap.
fn overlaps(a: &Segment, b: &Segment) -> bool {
    a.start_ms < b.end_ms && b.start_ms < a.end_ms
}

fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric()).filter(|w| w.len() > 2).map(|w| w.to_lowercase()).collect()
}

/// How much of `a`'s words are also in `b`, from 0 to 1.
fn shared(a: &str, b: &str) -> f32 {
    let aw = words(a);
    if aw.is_empty() {
        return 0.0;
    }
    let bw = words(b);
    let hit = aw.iter().filter(|w| bw.contains(w)).count();
    hit as f32 / aw.len() as f32
}

/// `you` with the lines that repeat `others` taken out. A line is an echo when it overlaps one
/// of theirs in time and at least two thirds of its words are theirs.
pub fn drop_echo(you: &[Segment], others: &[Segment]) -> Vec<Segment> {
    you.iter().filter(|y| !others.iter().any(|o| overlaps(y, o) && shared(&y.text, &o.text) >= 0.66)).cloned().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seg(start: u64, end: u64, text: &str) -> Segment {
        Segment { start_ms: start, end_ms: end, text: text.into(), ..Default::default() }
    }

    #[test]
    fn drops_the_speakers_coming_back_through_the_microphone() {
        let others = vec![seg(0, 4000, "Let's start with the beta on Friday")];
        let you = vec![seg(200, 3800, "Let's start with the beta on Friday"), seg(5000, 7000, "Friday works if legal signs off")];
        let kept = drop_echo(&you, &others);
        assert_eq!(kept.len(), 1);
        assert!(kept[0].text.contains("legal"));
    }

    #[test]
    fn keeps_you_talking_over_them() {
        let others = vec![seg(0, 4000, "The pricing draft goes to legal today")];
        let you = vec![seg(1000, 3000, "Can we keep the old export")];
        assert_eq!(drop_echo(&you, &others).len(), 1);
    }
}
