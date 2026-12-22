//! The calculation on the line: what it comes to in each mode, what Enter leaves behind, and the
//! editing the keypad does. No interface, so it's tested on its own.

use num_bigint::BigInt;
use num_integer::Integer;
use num_traits::ToPrimitive;

use crate::calc::Error;
use crate::calc::decimal::{self, Value};
use crate::calc::programmer::{self, Word};
use crate::history::Entry;
use crate::settings::{Mode, Settings};

/// What `ans` and `mem` hold.
#[derive(Clone, Debug, PartialEq)]
pub struct Memory {
    pub ans: Value,
    pub mem: Value,
}

impl Default for Memory {
    fn default() -> Self {
        Memory { ans: Value::zero(), mem: Value::zero() }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Answer {
    pub value: Value,
    /// As the window shows it, with separators.
    pub shown: String,
    /// As it's copied and typed back: no separators.
    pub plain: String,
    /// Whether `plain` is the value exactly.
    pub exact: bool,
}

/// A value as a programmer's word: the whole part, cut to the word.
pub fn word_of(v: &Value, word: Word) -> u64 {
    let modulus = BigInt::from(1) << word.bits();
    v.n.trunc().to_integer().mod_floor(&modulus).to_u64().unwrap_or(0)
}

/// A value written the way the current mode writes answers.
pub fn answer(value: Value, s: &Settings) -> Answer {
    if s.mode == Mode::Programmer {
        let w = word_of(&value, s.word);
        let value = Value::whole(s.word.signed(w));
        return Answer { value, shown: programmer::format(w, s.base, s.word, true), plain: programmer::format(w, s.base, s.word, false), exact: true };
    }
    let (shown, exact) = decimal::format(&value, decimal::Format { places: s.places, separators: s.separators });
    let (plain, _) = decimal::format(&value, decimal::Format { places: s.places, separators: false });
    Answer { value, shown, plain, exact }
}

pub fn evaluate(line: &str, s: &Settings, m: &Memory) -> Result<Answer, Error> {
    let value = if s.mode == Mode::Programmer {
        let ctx = programmer::Context { base: s.base, word: s.word, ans: word_of(&m.ans, s.word), mem: word_of(&m.mem, s.word) };
        Value::whole(s.word.signed(programmer::evaluate(line, ctx)?))
    } else {
        decimal::evaluate(line, decimal::Context { ans: &m.ans, mem: &m.mem, angle: s.angle })?
    };
    Ok(answer(value, s))
}

/// The history's record of a calculation. `ans` and `mem` are written out, so using it again
/// later gives the same answer.
pub fn entry(line: &str, result: &Answer, s: &Settings, m: &Memory) -> Entry {
    let written = |v: &Value| {
        let a = answer(v.clone(), s);
        // A third has no exact decimal, so it's written as the division it is.
        if !a.exact && v.exact && s.mode != Mode::Programmer {
            format!("({}÷{})", v.n.numer(), v.n.denom())
        } else if a.plain.starts_with('-') {
            format!("({})", a.plain)
        } else {
            a.plain
        }
    };
    let mut sum = String::new();
    let mut word = String::new();
    for c in line.trim().chars().chain([' ']) {
        if c.is_ascii_alphanumeric() {
            word.push(c);
            continue;
        }
        match word.to_ascii_lowercase().as_str() {
            "ans" => sum.push_str(&written(&m.ans)),
            "mem" => sum.push_str(&written(&m.mem)),
            _ => sum.push_str(&word),
        }
        word.clear();
        sum.push(c);
    }
    sum.pop();
    Entry { mode: s.mode, base: s.base, word: s.word, angle: s.angle, sum, answer: result.shown.clone() }
}

/// Whether typing `text` after an answer carries on from it rather than starting again.
pub fn carries_on(text: &str) -> bool {
    let t = text.trim_start();
    t.starts_with(['+', '-', '−', '*', '×', '/', '÷', '^', '!', '%', '²', '³', '&', '|', '<', '>']) || ["mod ", "AND ", "OR ", "XOR ", "NAND ", "NOR "].iter().any(|w| t.starts_with(w))
}

/// What the line starts from when `next` carries on from `last`.
pub fn carried(last: &Answer, next: &str) -> String {
    let t = next.trim_start();
    if !last.exact {
        "ans".into()
    } else if last.plain.starts_with('-') && t.starts_with(['^', '!', '²', '³']) {
        format!("({})", last.plain)
    } else {
        last.plain.clone()
    }
}

/// Puts `text` in place of the characters from `from` to `to`, and says where the cursor lands.
pub fn replace(line: &mut String, from: usize, to: usize, text: &str) -> usize {
    let at = |n: usize| line.char_indices().nth(n).map_or(line.len(), |(i, _)| i);
    let (a, b) = (at(from.min(to)), at(from.max(to)));
    line.replace_range(a..b, text);
    line[..a].chars().count() + text.chars().count()
}

/// Where Backspace starts deleting from: a whole `sin(` or ` AND ` goes at once.
pub fn back_from(line: &str, cursor: usize) -> usize {
    let before: Vec<char> = line.chars().take(cursor).collect();
    let mut i = before.len();
    let letters = |i: &mut usize| {
        while *i > 0 && before[*i - 1].is_ascii_alphabetic() {
            *i -= 1;
        }
    };
    match before.last() {
        None => return 0,
        Some('(') => {
            i -= 1;
            letters(&mut i);
        }
        Some(' ') => {
            i -= 1;
            while i > 0 && !before[i - 1].is_alphanumeric() && !"() ".contains(before[i - 1]) {
                i -= 1;
            }
            letters(&mut i);
            if i > 0 && before[i - 1] == ' ' {
                i -= 1;
            }
        }
        _ => i -= 1,
    }
    i
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(mode: Mode) -> Settings {
        Settings { mode, ..Settings::default() }
    }

    #[test]
    fn history_writes_out_ans_and_mem() {
        let s = settings(Mode::Standard);
        let m = Memory { ans: Value::whole(-3), mem: Value::whole(10) };
        let a = evaluate("ans^2+mem", &s, &m).unwrap();
        assert_eq!((a.plain.as_str(), entry("ans^2+mem", &a, &s, &m).sum.as_str()), ("19", "(-3)^2+10"));
    }

    #[test]
    fn a_third_times_three_stays_one_in_the_history() {
        let s = settings(Mode::Standard);
        let mut m = Memory::default();
        m.ans = evaluate("1/3", &s, &m).unwrap().value;
        let a = evaluate("ans×3", &s, &m).unwrap();
        let kept = entry("ans×3", &a, &s, &m);
        assert_eq!((a.shown.as_str(), kept.sum.as_str(), kept.answer.as_str()), ("1", "(1÷3)×3", "1"));
        assert_eq!(evaluate(&kept.sum, &s, &Memory::default()).unwrap().shown, "1");
    }

    #[test]
    fn carrying_on_from_an_answer_keeps_it_exact() {
        let s = settings(Mode::Standard);
        let third = evaluate("1/3", &s, &Memory::default()).unwrap();
        assert!(carries_on("×") && !carries_on("7") && !carries_on("("));
        assert_eq!(carried(&third, "*"), "ans");
        let five = evaluate("0-5", &s, &Memory::default()).unwrap();
        assert_eq!((carried(&five, "+"), carried(&five, "^")), ("-5".to_string(), "(-5)".to_string()));
    }

    #[test]
    fn programmer_answers_are_cut_to_the_word() {
        let s = Settings { word: Word::W8, ..settings(Mode::Programmer) };
        let m = Memory { ans: Value::whole(300), mem: Value::zero() };
        assert_eq!(evaluate("ans", &s, &m).unwrap().plain, "44");
        assert_eq!(word_of(&Value::whole(-1), Word::W16), 0xFFFF);
    }

    #[test]
    fn editing_the_line() {
        let mut line = String::from("2×3");
        assert_eq!(replace(&mut line, 1, 1, "+1"), 3);
        assert_eq!(line, "2+1×3");
        assert_eq!(back_from("1+sin(", 6), 2);
        assert_eq!(back_from("5 AND ", 6), 1);
        assert_eq!(back_from("1 << ", 5), 1);
        assert_eq!(back_from("12", 2), 1);
        assert_eq!(back_from("", 0), 0);
    }
}
