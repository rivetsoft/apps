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
