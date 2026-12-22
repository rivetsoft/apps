//! The arithmetic, with no interface: standard and scientific sums on exact rationals
//! (`decimal`) and programmer sums on two's complement words (`programmer`).

pub mod decimal;
pub mod programmer;

/// The longest sum that is read, so a huge paste can't stall a frame.
pub const MAX_LEN: usize = 1000;
/// How deeply brackets, signs and powers can nest.
const MAX_DEPTH: u32 = 64;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// Nothing typed yet, or the sum stops half way.
    Incomplete,
    DivideByZero,
    /// Outside what the operation is defined for.
    NoAnswer,
    Factorial,
    TooBig,
    TooLong,
    Comma,
    Unknown(String),
    Unexpected(char),
    Misplaced,
    Digit(char, programmer::Base),
    Word(programmer::Word),
    Fraction,
}

impl Error {
    pub fn words(&self) -> String {
        match self {
            Error::Incomplete => "Finish the calculation first".into(),
            Error::DivideByZero => "Can't divide by zero".into(),
            Error::NoAnswer => "No real answer".into(),
            Error::Factorial => "Factorial takes a whole number from 0 to 1000".into(),
            Error::TooBig => "That number is too big".into(),
            Error::TooLong => "That calculation is too long".into(),
            Error::Comma => "Use a point for decimals. Commas only group thousands.".into(),
            Error::Unknown(w) => format!("Unknown name: {w}"),
            Error::Unexpected(c) => format!("Unexpected character: {c}"),
            Error::Misplaced => "Check the calculation".into(),
            Error::Digit(c, b) => format!("{c} isn't a digit in {}", b.label()),
            Error::Word(w) => format!("Too big for {} bits", w.bits()),
            Error::Fraction => "Programmer mode takes whole numbers".into(),
        }
    }
}

/// Splits digits into groups of `size` from the right.
pub fn group(digits: &str, size: usize, separator: char) -> String {
    let mut out = String::with_capacity(digits.len() + digits.len() / size);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(size) {
            out.push(separator);
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod fuzz {
    use super::decimal::{self, Angle, Format, Value};
    use super::programmer::{self, Base, Word};

    /// Random calculations from the pieces people type and the ones they mistype: no input
    /// panics, and each answer the evaluator gives can be written out and read back.
    #[test]
    fn no_input_panics() {
        const PIECES: &[&str] = &[
            "0",
            "1",
            "7",
            "9",
            "12",
            "255",
            ".",
            "5",
            "e",
            "E",
            "1e9",
            "2e-7",
            "999999999999",
            ",",
            ",000",
            "+",
            "-",
            "−",
            "*",
            "×",
            "/",
            "÷",
            "^",
            "**",
            "%",
            "!",
            "(",
            ")",
            "√",
            "∛",
            "²",
            "³",
            "π",
            "pi",
            "sin",
            "cos(",
            "tan ",
            "asin(",
            "ln",
            "log2(",
            "log",
            "exp",
            "abs",
            "sinh",
            "ans",
            "mem",
            "mod",
            " ",
            "=",
            "x",
            "0x",
            "0b",
            "0o",
            "FF",
            "A",
            "z",
            "AND",
            "or",
            "xor",
            "not",
            "~",
            "&",
            "|",
            "<<",
            ">>",
            ">>>",
            "nand",
            "1000!",
            "9^9",
            "é",
            "∞",
            "\t",
            "$",
            "0.000001",
            "-0",
        ];
        let mut seed: u64 = 0x2545_f491_4f6c_dd1d;
        let mut next = |n: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % n as u64) as usize
        };
        let (ans, mem) = (Value::whole(-3), decimal::evaluate("1/7", decimal::Context { ans: &Value::zero(), mem: &Value::zero(), angle: Angle::Degrees }).unwrap());
        for round in 0..30000 {
            let len = 1 + next(12);
            let text: String = (0..len).map(|_| PIECES[next(PIECES.len())]).collect();
            let angle = if round % 2 == 0 { Angle::Degrees } else { Angle::Radians };
            if let Ok(v) = decimal::evaluate(&text, decimal::Context { ans: &ans, mem: &mem, angle }) {
                for places in [None, Some(0), Some(4)] {
                    let (shown, _) = decimal::format(&v, Format { places, separators: round % 3 == 0 });
                    let back = decimal::evaluate(&shown.replace(',', ""), decimal::Context { ans: &ans, mem: &mem, angle });
                    assert!(back.is_ok(), "{text:?} came to {shown:?}, which doesn't read back: {back:?}");
                }
            }
            for base in Base::ALL {
                let word = Word::ALL[next(4)];
                if let Ok(v) = programmer::evaluate(&text, programmer::Context { base, word, ans: 5, mem: word.mask() }) {
                    assert!(v <= word.mask(), "{text:?} in {} bits came to {v:#x}", word.bits());
                    let written = programmer::format(v, base, word, false);
                    assert_eq!(programmer::evaluate(&written, programmer::Context { base, word, ans: 0, mem: 0 }).map(|w| w & word.mask()), Ok(v), "{text:?} as {written:?}");
                }
                let _ = programmer::rebase(&text, base, Base::ALL[next(4)], word);
            }
            for cursor in 0..=text.chars().count() {
                let from = crate::sum::back_from(&text, cursor);
                assert!(from <= cursor, "{text:?} at {cursor}");
                let mut line = text.clone();
                crate::sum::replace(&mut line, from, cursor + next(3), "1");
            }
        }
    }
}
