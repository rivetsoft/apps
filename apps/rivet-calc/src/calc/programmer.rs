//! Programmer sums: whole numbers in a word of 8, 16, 32 or 64 bits, two's complement, wrapping
//! as the processor does.

use super::{Error, MAX_DEPTH, MAX_LEN, group};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Base {
    Hex,
    #[default]
    Dec,
    Oct,
    Bin,
}

impl Base {
    pub const ALL: [Base; 4] = [Base::Hex, Base::Dec, Base::Oct, Base::Bin];

    pub fn label(self) -> &'static str {
        match self {
            Base::Hex => "HEX",
            Base::Dec => "DEC",
            Base::Oct => "OCT",
            Base::Bin => "BIN",
        }
    }

    pub fn radix(self) -> u32 {
        match self {
            Base::Hex => 16,
            Base::Dec => 10,
            Base::Oct => 8,
            Base::Bin => 2,
        }
    }

    pub fn parse(s: &str) -> Option<Base> {
        Base::ALL.into_iter().find(|b| b.label().eq_ignore_ascii_case(s))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Word {
    W8,
    W16,
    W32,
    #[default]
    W64,
}

impl Word {
    pub const ALL: [Word; 4] = [Word::W8, Word::W16, Word::W32, Word::W64];

    pub fn bits(self) -> u32 {
        match self {
            Word::W8 => 8,
            Word::W16 => 16,
            Word::W32 => 32,
            Word::W64 => 64,
        }
    }

    pub fn parse(s: &str) -> Option<Word> {
        Word::ALL.into_iter().find(|w| w.bits().to_string() == s)
    }

    pub fn mask(self) -> u64 {
        u64::MAX >> (64 - self.bits())
    }

    /// The word read as a signed number.
    pub fn signed(self, v: u64) -> i64 {
        let spare = 64 - self.bits();
        ((v << spare) as i64) >> spare
    }
}

#[derive(Clone, Copy)]
pub struct Context {
    pub base: Base,
    pub word: Word,
    /// Already cut to the word.
    pub ans: u64,
    pub mem: u64,
}

/// A piece of a sum, with where it is in the text.
struct Token {
    kind: Kind,
    start: usize,
    end: usize,
}

#[derive(Clone, Debug, PartialEq)]
enum Kind {
    Number(u64),
    Ans,
    Mem,
    Op(&'static str),
}

const WORDS: &[&str] = &["and", "or", "xor", "not", "nand", "nor", "mod", "shl", "shr", "ans", "mem"];

fn tokens(text: &str, base: Base) -> Result<Vec<Token>, Error> {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    if chars.len() > MAX_LEN {
        return Err(Error::TooLong);
    }
    let at = |i: usize| chars.get(i).map(|c| c.1);
    let offset = |i: usize| chars.get(i).map_or(text.len(), |c| c.0);
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(c) = at(i) {
        let start = i;
        if c.is_whitespace() || c == '=' && out.is_empty() {
            i += 1;
            continue;
        }
        let kind = if c.is_ascii_alphanumeric() {
            while at(i).is_some_and(|c| c.is_ascii_alphanumeric()) {
                i += 1;
            }
            // A comma between digits groups decimal thousands.
            while base == Base::Dec && at(i) == Some(',') && (1..=3).all(|k| at(i + k).is_some_and(|c| c.is_ascii_digit())) && !at(i + 4).is_some_and(|c| c.is_ascii_digit()) {
                i += 4;
            }
            let run = text[offset(start)..offset(i)].to_ascii_lowercase().replace(',', "");
            match run.as_str() {
                "ans" => Kind::Ans,
                "mem" => Kind::Mem,
                w => match WORDS.iter().find(|k| **k == w) {
                    Some(k) => Kind::Op(k),
                    None => Kind::Number(literal(&run, base)?),
                },
            }
        } else {
            let two: String = [c, at(i + 1).unwrap_or(' ')].iter().collect();
            let three: String = [c, at(i + 1).unwrap_or(' '), at(i + 2).unwrap_or(' ')].iter().collect();
            let (op, len) = if three == ">>>" {
                (">>>", 3)
            } else if two == "<<" {
                ("shl", 2)
            } else if two == ">>" {
                ("shr", 2)
            } else {
                let op = match c {
                    '+' => "+",
                    '-' | '−' | '–' => "-",
                    '*' | '×' | '·' => "*",
                    '/' | '÷' => "/",
                    '%' => "mod",
                    '&' => "and",
                    '|' => "or",
                    '^' => "xor",
                    '~' => "not",
                    '(' => "(",
                    ')' => ")",
                    '.' => return Err(Error::Fraction),
                    ',' => return Err(Error::Comma),
                    _ => return Err(Error::Unexpected(c)),
                };
                (op, 1)
            };
            i += len;
            Kind::Op(op)
        };
        out.push(Token { kind, start: offset(start), end: offset(i) });
    }
    Ok(out)
}

/// A number written in `base`, or with its own prefix: 0x, 0o and (outside hex) 0b.
fn literal(run: &str, base: Base) -> Result<u64, Error> {
    let (digits, base) = match run.get(..2) {
        Some("0x") => (&run[2..], Base::Hex),
        Some("0o") => (&run[2..], Base::Oct),
        Some("0b") if base != Base::Hex => (&run[2..], Base::Bin),
        _ => (run, base),
    };
    if digits.is_empty() {
        return Err(Error::Incomplete);
    }
    if let Some(c) = digits.chars().find(|c| !c.is_digit(base.radix())) {
        // A word that was never a number is a name nobody knows.
        return Err(if digits.starts_with(|c: char| c.is_ascii_digit()) { Error::Digit(c.to_ascii_uppercase(), base) } else { Error::Unknown(run.into()) });
    }
    u64::from_str_radix(digits, base.radix()).map_err(|_| Error::TooBig)
}

pub fn evaluate(text: &str, ctx: Context) -> Result<u64, Error> {
    let tokens = tokens(text, ctx.base)?;
    if tokens.is_empty() {
        return Err(Error::Incomplete);
    }
    let mut p = Parser { tokens: &tokens, at: 0, depth: 0, ctx };
    let v = p.expr(0)?;
    if p.at < tokens.len() { Err(Error::Misplaced) } else { Ok(v) }
}

/// The sum rewritten for another base: each number is written again and the rest kept. None when
/// the sum can't be read.
pub fn rebase(text: &str, from: Base, to: Base, word: Word) -> Option<String> {
    let tokens = tokens(text, from).ok()?;
    let mut out = String::new();
    let mut last = 0;
    for t in &tokens {
        if let Kind::Number(n) = t.kind {
            out.push_str(&text[last..t.start]);
            out.push_str(&format(n & word.mask(), to, word, false));
            last = t.end;
        }
    }
    out.push_str(&text[last..]);
    Some(out)
}

/// From loosest to tightest, as in C.
const LEVELS: &[&[&str]] = &[&["or", "nor"], &["xor"], &["and", "nand"], &["shl", "shr", ">>>"], &["+", "-"], &["*", "/", "mod"]];

struct Parser<'a> {
    tokens: &'a [Token],
    at: usize,
    depth: u32,
    ctx: Context,
}

impl Parser<'_> {
    fn peek(&self) -> Option<&Kind> {
        self.tokens.get(self.at).map(|t| &t.kind)
    }

    fn eat(&mut self, ops: &[&'static str]) -> Option<&'static str> {
        match self.peek() {
            Some(Kind::Op(op)) if ops.contains(op) => {
                let op = *op;
                self.at += 1;
                Some(op)
            }
            _ => None,
        }
    }

    fn expr(&mut self, level: usize) -> Result<u64, Error> {
        let Some(ops) = LEVELS.get(level) else { return self.unary() };
        let mut a = self.expr(level + 1)?;
        while let Some(op) = self.eat(ops) {
            let b = self.expr(level + 1)?;
            a = self.apply(op, a, b)?;
        }
        Ok(a)
    }

    fn apply(&self, op: &str, a: u64, b: u64) -> Result<u64, Error> {
        let w = self.ctx.word;
        let (x, y) = (w.signed(a), w.signed(b));
        let wide = b >= u64::from(w.bits());
        let v = match op {
            "or" => a | b,
            "nor" => !(a | b),
            "xor" => a ^ b,
            "and" => a & b,
            "nand" => !(a & b),
            "shl" if wide => 0,
            "shl" => a << b,
            // The sign bit fills in from the left.
            "shr" => (x >> b.min(63)) as u64,
            ">>>" if wide => 0,
            ">>>" => a >> b,
            "+" => a.wrapping_add(b),
            "-" => a.wrapping_sub(b),
            "*" => a.wrapping_mul(b),
            "/" | "mod" if y == 0 => return Err(Error::DivideByZero),
            "/" => x.wrapping_div(y) as u64,
            "mod" => x.wrapping_rem(y) as u64,
            _ => return Err(Error::Misplaced),
        };
        Ok(v & w.mask())
    }

    fn unary(&mut self) -> Result<u64, Error> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(Error::TooLong);
        }
        let mask = self.ctx.word.mask();
        let v = if let Some(op) = self.eat(&["-", "+", "not"]) {
            let v = self.unary()?;
            match op {
                "-" => v.wrapping_neg() & mask,
                "not" => !v & mask,
                _ => v,
            }
        } else {
            self.primary()?
        };
        self.depth -= 1;
        Ok(v)
    }

    fn primary(&mut self) -> Result<u64, Error> {
        let Some(kind) = self.peek().cloned() else { return Err(Error::Incomplete) };
        self.at += 1;
        match kind {
            Kind::Number(n) if n > self.ctx.word.mask() => Err(Error::Word(self.ctx.word)),
            Kind::Number(n) => Ok(n),
            Kind::Ans => Ok(self.ctx.ans),
            Kind::Mem => Ok(self.ctx.mem),
            Kind::Op("(") => {
                self.depth += 1;
                if self.depth > MAX_DEPTH {
                    return Err(Error::TooLong);
                }
                let v = self.expr(0)?;
                self.depth -= 1;
                if self.eat(&[")"]).is_none() && self.peek().is_some() {
                    return Err(Error::Misplaced);
                }
                Ok(v)
            }
            Kind::Op(_) => Err(Error::Misplaced),
        }
    }
}

/// A word written in `base`. Decimal reads it as signed; the others show the bits. With
/// `grouped`, digits are set in threes or fours (decimal's with commas).
pub fn format(v: u64, base: Base, word: Word, grouped: bool) -> String {
    let v = v & word.mask();
    let (sign, digits) = match base {
        Base::Hex => ("", format!("{v:X}")),
        Base::Oct => ("", format!("{v:o}")),
        Base::Bin => ("", format!("{v:b}")),
        Base::Dec => {
            let s = word.signed(v);
            (if s < 0 { "-" } else { "" }, s.unsigned_abs().to_string())
        }
    };
    if !grouped {
        return format!("{sign}{digits}");
    }
    let digits = match base {
        Base::Dec => group(&digits, 3, ','),
        Base::Oct => group(&digits, 3, ' '),
        Base::Hex | Base::Bin => group(&digits, 4, ' '),
    };
    format!("{sign}{digits}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(text: &str, base: Base, word: Word) -> Result<u64, Error> {
        evaluate(text, Context { base, word, ans: 5, mem: 3 })
    }

    fn is(text: &str, base: Base, word: Word, want: &str) {
        assert_eq!(run(text, base, word).map(|v| format(v, base, word, false)).as_deref(), Ok(want), "{text}");
    }

    #[test]
    fn converts_between_bases() {
        let v = run("255", Base::Dec, Word::W16).unwrap();
        let all: Vec<String> = Base::ALL.iter().map(|b| format(v, *b, Word::W16, false)).collect();
        assert_eq!(all, ["FF", "255", "377", "11111111"]);
        is("0xff", Base::Dec, Word::W32, "255");
        is("0b1010+0o17", Base::Dec, Word::W32, "25");
        is("0b1", Base::Hex, Word::W32, "B1");
        is("dead or beef", Base::Hex, Word::W32, "FEEF");
        is("1,000+1", Base::Dec, Word::W32, "1001");
        assert_eq!(format(0xDEADBEEF, Base::Hex, Word::W32, true), "DEAD BEEF");
        assert_eq!(format(0xFF, Base::Bin, Word::W16, true), "1111 1111");
        assert_eq!(format(1234567, Base::Dec, Word::W32, true), "1,234,567");
    }

    #[test]
    fn bitwise_and_precedence() {
        is("12 and 10", Base::Dec, Word::W8, "8");
        is("12 | 3 & 1", Base::Dec, Word::W8, "13");
        is("12 ^ 10", Base::Dec, Word::W8, "6");
        is("12 nand 10", Base::Dec, Word::W8, "-9");
        is("12 nor 10", Base::Dec, Word::W8, "-15");
        is("not 0", Base::Hex, Word::W16, "FFFF");
        is("~5", Base::Dec, Word::W8, "-6");
        is("1 << 4 + 1", Base::Dec, Word::W8, "32");
        is("1 << 8", Base::Dec, Word::W8, "0");
        is("-8 >> 1", Base::Dec, Word::W8, "-4");
        is("-8 >>> 1", Base::Dec, Word::W8, "124");
        is("2+3*4", Base::Dec, Word::W8, "14");
        is("7 % 3", Base::Dec, Word::W8, "1");
        is("ans*mem", Base::Dec, Word::W8, "15");
    }

    #[test]
    fn wraps_at_the_word() {
        is("127+1", Base::Dec, Word::W8, "-128");
        is("255+1", Base::Dec, Word::W8, "0");
        is("-1", Base::Hex, Word::W64, "FFFFFFFFFFFFFFFF");
        is("-7/2", Base::Dec, Word::W32, "-3");
        is("80/FF", Base::Hex, Word::W8, "80");
        is("FFFF*FFFF", Base::Hex, Word::W16, "1");
    }

    #[test]
    fn overflow_and_negatives_at_every_word_size() {
        for (word, max, min) in [(Word::W8, "7F", "80"), (Word::W16, "7FFF", "8000"), (Word::W32, "7FFFFFFF", "80000000"), (Word::W64, "7FFFFFFFFFFFFFFF", "8000000000000000")] {
            is(&format!("{max}+1"), Base::Hex, word, min);
            is(&format!("{min}-1"), Base::Hex, word, max);
            is(&format!("{min}/-1"), Base::Hex, word, min);
            is(&format!("{min} mod -1"), Base::Hex, word, "0");
            is("-1", Base::Hex, word, &"F".repeat(word.bits() as usize / 4));
            is("-1", Base::Bin, word, &"1".repeat(word.bits() as usize));
            is("-1", Base::Oct, word, &format(word.mask(), Base::Oct, word, false));
            is("0-1", Base::Dec, word, "-1");
            // Shifts are counted in the base being typed in, hex here.
            is(&format!("1 << {:X}", word.bits() - 1), Base::Hex, word, min);
            is(&format!("1 << {:X}", word.bits()), Base::Hex, word, "0");
            is(&format!("{min} >> {:X}", word.bits() + 5), Base::Hex, word, &"F".repeat(word.bits() as usize / 4));
            is(&format!("{min} >>> {:X}", word.bits() - 1), Base::Hex, word, "1");
        }
        is("-5", Base::Hex, Word::W16, "FFFB");
        is("-101", Base::Bin, Word::W8, "11111011");
        is("-128", Base::Dec, Word::W8, "-128");
        assert_eq!(format(0xFB, Base::Dec, Word::W8, true), "-5");
        assert_eq!(run("FFFFFFFFFFFFFFFF0", Base::Hex, Word::W64), Err(Error::TooBig));
    }

    #[test]
    fn errors() {
        let e = |t: &str, b: Base| run(t, b, Word::W8).unwrap_err();
        assert_eq!(e("1/0", Base::Dec), Error::DivideByZero);
        assert_eq!(e("1 mod 0", Base::Dec), Error::DivideByZero);
        assert_eq!(e("256", Base::Dec), Error::Word(Word::W8));
        assert_eq!(e("1.5", Base::Dec), Error::Fraction);
        assert_eq!(e("9", Base::Oct), Error::Digit('9', Base::Oct));
        assert_eq!(e("12", Base::Bin), Error::Digit('2', Base::Bin));
        assert_eq!(e("zz", Base::Dec), Error::Unknown("zz".into()));
        assert_eq!(e("1 and", Base::Dec), Error::Incomplete);
        assert_eq!(e("", Base::Dec), Error::Incomplete);
        assert_eq!(e("1 2", Base::Dec), Error::Misplaced);
        assert_eq!(e("2 $", Base::Dec), Error::Unexpected('$'));
        assert_eq!(e("99999999999999999999999", Base::Dec), Error::TooBig);
        assert_eq!(e(&"~".repeat(500), Base::Dec), Error::TooLong);
    }

    #[test]
    fn rewrites_a_sum_for_another_base() {
        assert_eq!(rebase("FF + 1 and ans", Base::Hex, Base::Dec, Word::W16).as_deref(), Some("255 + 1 and ans"));
        assert_eq!(rebase("10×(3", Base::Dec, Base::Bin, Word::W8).as_deref(), Some("1010×(11"));
        assert_eq!(rebase("1.5", Base::Dec, Base::Hex, Word::W8), None);
    }
}
