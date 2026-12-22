//! Standard and scientific sums. Numbers are exact rationals, so 0.1 + 0.2 is 0.3 and
//! 1 / 3 × 3 is 1. Trigonometry and logarithms go through `f64` and are marked inexact, as are
//! roots that don't come out whole.

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Pow, Signed, ToPrimitive, Zero};

use super::{Error, MAX_DEPTH, MAX_LEN, group};

/// The most bits a numerator or denominator may have: about 6000 digits.
const MAX_BITS: u64 = 20_000;
/// Decimal digits kept for roots and the constants.
const ROOT_DIGITS: u32 = 40;
const PI: &str = "3.1415926535897932384626433832795028841971";
const E: &str = "2.7182818284590452353602874713526624977572";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Angle {
    #[default]
    Degrees,
    Radians,
}

impl Angle {
    pub fn name(self) -> &'static str {
        match self {
            Angle::Degrees => "deg",
            Angle::Radians => "rad",
        }
    }

    pub fn parse(s: &str) -> Option<Angle> {
        [Angle::Degrees, Angle::Radians].into_iter().find(|a| a.name() == s)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Value {
    pub n: BigRational,
    /// False once anything along the way was rounded.
    pub exact: bool,
}

impl Value {
    pub fn zero() -> Value {
        Value::whole(0)
    }

    pub fn whole(i: i64) -> Value {
        Value { n: BigRational::from_integer(BigInt::from(i)), exact: true }
    }

    fn ratio(a: i64, b: i64) -> Value {
        Value { n: BigRational::new(a.into(), b.into()), exact: true }
    }

    fn checked(n: BigRational, exact: bool) -> Result<Value, Error> {
        if n.numer().bits() > MAX_BITS || n.denom().bits() > MAX_BITS {
            return Err(Error::TooBig);
        }
        Ok(Value { n, exact })
    }
}

/// What `ans` and `mem` stand for, and the unit angles are in.
#[derive(Clone, Copy)]
pub struct Context<'a> {
    pub ans: &'a Value,
    pub mem: &'a Value,
    pub angle: Angle,
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Number(BigRational),
    Name(String),
    Op(char),
}

pub fn evaluate(text: &str, ctx: Context) -> Result<Value, Error> {
    let tokens = tokens(text)?;
    if tokens.is_empty() {
        return Err(Error::Incomplete);
    }
    let mut p = Parser { tokens: &tokens, at: 0, depth: 0, ctx };
    let v = p.expr()?;
    match p.peek() {
        None => Ok(v),
        Some(_) => Err(Error::Misplaced),
    }
}

fn tokens(text: &str) -> Result<Vec<Token>, Error> {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() > MAX_LEN {
        return Err(Error::TooLong);
    }
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() || c == '=' && out.is_empty() {
            i += 1;
        } else if c.is_ascii_digit() || c == '.' {
            let (n, next) = number(&chars, i)?;
            out.push(Token::Number(n));
            i = next;
        } else if c == 'π' {
            out.push(Token::Name("pi".into()));
            i += 1;
        } else if c.is_ascii_alphabetic() {
            let start = i;
            while i < chars.len() && chars[i].is_ascii_alphabetic() {
                i += 1;
            }
            // log2 is the one name with a digit in it.
            if chars.get(i) == Some(&'2') && chars[start..i].iter().collect::<String>().eq_ignore_ascii_case("log") {
                i += 1;
            }
            let name = chars[start..i].iter().collect::<String>().to_ascii_lowercase();
            match name.as_str() {
                "x" => out.push(Token::Op('*')),
                "mod" => out.push(Token::Op('m')),
                _ => out.push(Token::Name(name)),
            }
        } else {
            let op = match c {
                '*' if chars.get(i + 1) == Some(&'*') => {
                    i += 1;
                    '^'
                }
                '+' | '-' | '*' | '/' | '^' | '!' | '%' | '(' | ')' | '√' | '∛' | '²' | '³' => c,
                '−' | '–' => '-',
                '×' | '·' => '*',
                '÷' => '/',
                ',' => return Err(Error::Comma),
                _ => return Err(Error::Unexpected(c)),
            };
            out.push(Token::Op(op));
            i += 1;
        }
    }
    Ok(out)
}

/// A number starting at `i`: digits (commas allowed between groups of three), a fraction, and an
/// exponent when `e` is followed by digits.
fn number(c: &[char], mut i: usize) -> Result<(BigRational, usize), Error> {
    let digit = |i: usize| c.get(i).is_some_and(char::is_ascii_digit);
    let mut digits = String::new();
    let mut lead = 0;
    while digit(i) {
        digits.push(c[i]);
        i += 1;
        lead += 1;
    }
    while c.get(i) == Some(&',') {
        if !(1..=3).contains(&lead) || !(digit(i + 1) && digit(i + 2) && digit(i + 3) && !digit(i + 4)) {
            return Err(Error::Comma);
        }
        digits.extend(&c[i + 1..i + 4]);
        i += 4;
    }
    let mut decimals: i64 = 0;
    if c.get(i) == Some(&'.') {
        i += 1;
        while digit(i) {
            digits.push(c[i]);
            i += 1;
            decimals += 1;
        }
        if c.get(i) == Some(&'.') {
            return Err(Error::Unexpected('.'));
        }
    }
    if digits.is_empty() {
        return Err(Error::Incomplete);
    }
    let mut exponent: i64 = 0;
    if matches!(c.get(i), Some('e' | 'E')) {
        let negative = c.get(i + 1) == Some(&'-');
        let start = i + 1 + usize::from(matches!(c.get(i + 1), Some('+' | '-')));
        if digit(start) {
            i = start;
            while digit(i) {
                exponent = (exponent * 10 + i64::from(c[i] as u8 - b'0')).min(1_000_000);
                i += 1;
            }
            if negative {
                exponent = -exponent;
            }
        }
    }
    let scale = exponent - decimals;
    // Wide enough for every answer this shows (MAX_BITS is about 6000 digits) to be read back.
    if scale.unsigned_abs() > 10_000 {
        return Err(Error::TooBig);
    }
    let n: BigInt = digits.parse().map_err(|_| Error::Misplaced)?;
    let power = ten(scale.unsigned_abs() as u32);
    let n = if scale < 0 { BigRational::new(n, power) } else { BigRational::from_integer(n * power) };
    Ok((n, i))
}

fn ten(e: u32) -> BigInt {
    Pow::pow(BigInt::from(10), e)
}

struct Parser<'a> {
    tokens: &'a [Token],
    at: usize,
    depth: u32,
    ctx: Context<'a>,
}

impl Parser<'_> {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.at)
    }

    fn eat(&mut self, op: char) -> bool {
        if self.peek() == Some(&Token::Op(op)) {
            self.at += 1;
            return true;
        }
        false
    }

    fn expr(&mut self) -> Result<Value, Error> {
        let mut v = self.term()?.0;
        loop {
            let minus = if self.eat('+') {
                false
            } else if self.eat('-') {
                true
            } else {
                return Ok(v);
            };
            let (mut b, percent) = self.term()?;
            // 200 + 10% is 220: a lone percentage after + or - is a share of what came before.
            if percent {
                b = mul(&v, &b)?;
            }
            v = add(&v, &b, minus)?;
        }
    }

    /// A product, and whether it was a single number with a percent sign.
    fn term(&mut self) -> Result<(Value, bool), Error> {
        let (mut v, mut percent) = self.unary()?;
        loop {
            let op = match self.peek() {
                Some(Token::Op(op @ ('*' | '/' | 'm'))) => {
                    let op = *op;
                    self.at += 1;
                    op
                }
                // 2π, 2(3+4) and 2sin(30) multiply.
                Some(Token::Op('(' | '√' | '∛') | Token::Name(_)) => '*',
                _ => return Ok((v, percent)),
            };
            let b = self.unary()?.0;
            percent = false;
            v = match op {
                '*' => mul(&v, &b)?,
                '/' => div(&v, &b)?,
                _ => modulo(&v, &b)?,
            };
        }
    }

    fn unary(&mut self) -> Result<(Value, bool), Error> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(Error::TooLong);
        }
        let out = if self.eat('-') {
            let (v, percent) = self.unary()?;
            Ok((Value { n: -v.n, exact: v.exact }, percent))
        } else if self.eat('+') {
            self.unary()
        } else if self.eat('√') {
            let v = self.unary()?.0;
            Ok((root(&v, 2)?, false))
        } else if self.eat('∛') {
            let v = self.unary()?.0;
            Ok((root(&v, 3)?, false))
        } else {
            self.power()
        };
        self.depth -= 1;
        out
    }

    fn power(&mut self) -> Result<(Value, bool), Error> {
        let (v, percent) = self.postfix()?;
        if self.eat('^') {
            let e = self.unary()?.0;
            return Ok((pow(&v, &e)?, false));
        }
        Ok((v, percent))
    }

    fn postfix(&mut self) -> Result<(Value, bool), Error> {
        let mut v = self.primary()?;
        let mut percent = false;
        loop {
            if self.eat('!') {
                v = factorial(&v)?;
                percent = false;
            } else if self.eat('²') {
                v = mul(&v, &v)?;
                percent = false;
            } else if self.eat('³') {
                v = mul(&mul(&v, &v)?, &v)?;
                percent = false;
            } else if self.eat('%') {
                v = div(&v, &Value::whole(100))?;
                percent = true;
            } else {
                return Ok((v, percent));
            }
        }
    }

    fn primary(&mut self) -> Result<Value, Error> {
        let Some(token) = self.peek().cloned() else { return Err(Error::Incomplete) };
        self.at += 1;
        match token {
            Token::Number(n) => Value::checked(n, true),
            Token::Op('(') => self.bracketed(),
            Token::Name(name) => match name.as_str() {
                "pi" => Ok(constant(PI)),
                "e" => Ok(constant(E)),
                "ans" => Ok(self.ctx.ans.clone()),
                "mem" => Ok(self.ctx.mem.clone()),
                _ if FUNCTIONS.contains(&name.as_str()) => {
                    let arg = if self.eat('(') { self.bracketed()? } else { self.unary()?.0 };
                    function(&name, &arg, self.ctx.angle)
                }
                _ => Err(Error::Unknown(name)),
            },
            _ => Err(Error::Misplaced),
        }
    }

    /// The inside of a bracket already opened. One left open at the end of the sum counts as closed.
    fn bracketed(&mut self) -> Result<Value, Error> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(Error::TooLong);
        }
        let v = self.expr()?;
        self.depth -= 1;
        if !self.eat(')') && self.peek().is_some() {
            return Err(Error::Misplaced);
        }
        Ok(v)
    }
}

const FUNCTIONS: &[&str] = &["sin", "cos", "tan", "asin", "acos", "atan", "sinh", "cosh", "tanh", "ln", "log", "log2", "exp", "sqrt", "cbrt", "abs"];

fn constant(digits: &str) -> Value {
    let c: Vec<char> = digits.chars().collect();
    let n = number(&c, 0).map(|(n, _)| n).unwrap_or_else(|_| BigRational::zero());
    Value { n, exact: false }
}

/// Adds or subtracts. When rounded numbers all but cancel, what's left is rounding noise and
/// counts as zero, so √2 × √2 − 2 is 0.
fn add(a: &Value, b: &Value, minus: bool) -> Result<Value, Error> {
    let exact = a.exact && b.exact;
    let mut n = if minus { &a.n - &b.n } else { &a.n + &b.n };
    if !exact && !n.is_zero() {
        let largest = a.n.abs().max(b.n.abs());
        if n.abs() * BigRational::from_integer(ten(14)) <= largest {
            n = BigRational::zero();
        }
    }
    Value::checked(n, exact)
}

fn mul(a: &Value, b: &Value) -> Result<Value, Error> {
    Value::checked(&a.n * &b.n, a.exact && b.exact)
}

fn div(a: &Value, b: &Value) -> Result<Value, Error> {
    if b.n.is_zero() {
        return Err(Error::DivideByZero);
    }
    Value::checked(&a.n / &b.n, a.exact && b.exact)
}

/// The remainder, with the sign of the number divided.
fn modulo(a: &Value, b: &Value) -> Result<Value, Error> {
    if b.n.is_zero() {
        return Err(Error::DivideByZero);
    }
    let q = (&a.n / &b.n).trunc();
    Value::checked(&a.n - &b.n * q, a.exact && b.exact)
}

fn factorial(v: &Value) -> Result<Value, Error> {
    let n = v.n.is_integer().then(|| v.n.numer().to_u32()).flatten().filter(|n| *n <= 1000).ok_or(Error::Factorial)?;
    let product = (2..=n).fold(BigInt::one(), |acc, i| acc * i);
    Value::checked(BigRational::from_integer(product), v.exact)
}

fn pow(base: &Value, exponent: &Value) -> Result<Value, Error> {
    let exact = base.exact && exponent.exact;
    if exponent.n.is_integer() {
        return int_pow(base, exponent.n.numer(), exact);
    }
    // A fraction: take the root first when it's a small one, so 8^(1/3) is exactly 2.
    if let (Some(k), Some(p)) = (exponent.n.denom().to_u32().filter(|k| *k <= 10), exponent.n.numer().to_i64().filter(|p| p.unsigned_abs() <= 1000)) {
        let r = root(base, k)?;
        return int_pow(&r, &BigInt::from(p), r.exact && exponent.exact);
    }
    if base.n.is_negative() {
        return Err(Error::NoAnswer);
    }
    if base.n.is_zero() {
        return if exponent.n.is_negative() { Err(Error::DivideByZero) } else { Ok(Value::zero()) };
    }
    from_float(float(base)?.powf(float(exponent)?))
}

fn int_pow(base: &Value, exponent: &BigInt, exact: bool) -> Result<Value, Error> {
    if exponent.is_zero() {
        return Value::checked(BigRational::one(), exact);
    }
    if base.n.is_zero() {
        return if exponent.is_negative() { Err(Error::DivideByZero) } else { Value::checked(BigRational::zero(), exact) };
    }
    if base.n.abs().is_one() {
        let odd = !(exponent % 2u32).is_zero();
        return Value::checked(if base.n.is_negative() && odd { -BigRational::one() } else { BigRational::one() }, exact);
    }
    let times = exponent.magnitude().to_u32().ok_or(Error::TooBig)?;
    let bits = base.n.numer().bits().max(base.n.denom().bits());
    if (bits - 1).max(1).saturating_mul(u64::from(times)) > MAX_BITS {
        return Err(Error::TooBig);
    }
    let n = Pow::pow(base.n.numer().clone(), times);
    let d = Pow::pow(base.n.denom().clone(), times);
    let r = if exponent.is_negative() { BigRational::new(d, n) } else { BigRational::new(n, d) };
    Value::checked(r, exact)
}

/// The `k`th root: exact when it comes out whole (or a whole fraction), else to 40 digits.
fn root(v: &Value, k: u32) -> Result<Value, Error> {
    if v.n.is_negative() {
        if k.is_multiple_of(2) {
            return Err(Error::NoAnswer);
        }
        let r = root(&Value { n: -v.n.clone(), exact: v.exact }, k)?;
        return Ok(Value { n: -r.n, exact: r.exact });
    }
    let (a, b) = (v.n.numer(), v.n.denom());
    let (ra, rb) = (a.nth_root(k), b.nth_root(k));
    if Pow::pow(ra.clone(), k) == *a && Pow::pow(rb.clone(), k) == *b {
        return Value::checked(BigRational::new(ra, rb), v.exact);
    }
    // More digits for tiny numbers, so their roots don't round to nothing.
    let small = (b.bits().saturating_sub(a.bits()) / u64::from(k) / 3) as u32;
    let scale = ten(ROOT_DIGITS + small);
    let r = ((a * Pow::pow(scale.clone(), k)) / b).nth_root(k);
    Value::checked(BigRational::new(r, scale), false)
}

fn float(v: &Value) -> Result<f64, Error> {
    v.n.to_f64().filter(|f| f.is_finite()).ok_or(Error::TooBig)
}

/// A `f64` result, rounded to the 15 digits it can be trusted to.
fn from_float(f: f64) -> Result<Value, Error> {
    if f.is_nan() {
        return Err(Error::NoAnswer);
    }
    if f.is_infinite() {
        return Err(Error::TooBig);
    }
    let text: Vec<char> = format!("{:.14e}", f.abs()).chars().collect();
    let n = number(&text, 0)?.0;
    Ok(Value { n: if f < 0.0 { -n } else { n }, exact: false })
}

fn function(name: &str, v: &Value, angle: Angle) -> Result<Value, Error> {
    match name {
        "sqrt" => root(v, 2),
        "cbrt" => root(v, 3),
        "abs" => Ok(Value { n: v.n.abs(), exact: v.exact }),
        "sin" | "cos" | "tan" => trig(name, v, angle),
        "asin" | "acos" | "atan" => {
            let x = float(v)?;
            let r = match name {
                "asin" => x.asin(),
                "acos" => x.acos(),
                _ => x.atan(),
            };
            from_float(if angle == Angle::Degrees { r.to_degrees() } else { r })
        }
        "ln" | "log" | "log2" => {
            if !v.n.is_positive() {
                return Err(Error::NoAnswer);
            }
            // Through the bit lengths, so numbers past what f64 holds still have a logarithm.
            let shift = v.n.numer().bits() as i64 - v.n.denom().bits() as i64;
            let two = BigRational::from_integer(BigInt::one() << shift.unsigned_abs());
            let near = if shift >= 0 { &v.n / two } else { &v.n * two };
            let x = near.to_f64().ok_or(Error::TooBig)?;
            let l = x.log2() + shift as f64;
            from_float(match name {
                "ln" => l * std::f64::consts::LN_2,
                "log" => l * std::f64::consts::LOG10_2,
                _ => l,
            })
        }
        "exp" => from_float(float(v)?.exp()),
        "sinh" => from_float(float(v)?.sinh()),
        "cosh" => from_float(float(v)?.cosh()),
        "tanh" => from_float(float(v)?.tanh()),
        _ => Err(Error::Unknown(name.into())),
    }
}

fn trig(name: &str, v: &Value, angle: Angle) -> Result<Value, Error> {
    let radians = match angle {
        Angle::Degrees => {
            let turn = BigRational::from_integer(360.into());
            let mut d = &v.n - (&v.n / &turn).floor() * &turn;
            if name == "cos" {
                d += BigRational::from_integer(90.into());
                if d >= turn {
                    d -= &turn;
                }
            }
            // The angles with a rational answer give it exactly.
            if d.is_integer() && v.exact {
                let d = d.numer().to_i64().unwrap_or(0);
                if name == "tan" {
                    match d % 180 {
                        0 => return Ok(Value::zero()),
                        45 => return Ok(Value::whole(1)),
                        135 => return Ok(Value::whole(-1)),
                        90 => return Err(Error::NoAnswer),
                        _ => {}
                    }
                } else {
                    match d {
                        0 | 180 => return Ok(Value::zero()),
                        30 | 150 => return Ok(Value::ratio(1, 2)),
                        90 => return Ok(Value::whole(1)),
                        210 | 330 => return Ok(Value::ratio(-1, 2)),
                        270 => return Ok(Value::whole(-1)),
                        _ => {}
                    }
                }
            }
            let d = float(&Value { n: d, exact: false })?.to_radians();
            return from_float(if name == "tan" { d.tan() } else { d.sin() });
        }
        Angle::Radians => float(v)?,
    };
    let r = match name {
        "sin" => radians.sin(),
        "cos" => radians.cos(),
        _ => radians.tan(),
    };
    // sin(π) is 0, not the sliver left over from π's last digit.
    if radians.abs() > 1.0 && r.abs() < 1e-15 * radians.abs() {
        return Ok(Value { n: BigRational::zero(), exact: false });
    }
    if r.abs() > 1e15 {
        return Err(Error::NoAnswer);
    }
    from_float(r)
}

/// How a number is written.
#[derive(Clone, Copy, Debug, Default)]
pub struct Format {
    /// A fixed number of decimal places; None for as many as it takes.
    pub places: Option<u32>,
    /// Commas between thousands.
    pub separators: bool,
}

/// `digits` × 10^-`places`, as text.
fn plain(digits: &BigInt, places: u32) -> (String, String) {
    let mut s = digits.magnitude().to_string();
    let places = places as usize;
    if s.len() <= places {
        s = "0".repeat(places + 1 - s.len()) + &s;
    }
    let fraction = s.split_off(s.len() - places);
    (s, fraction)
}

/// The power of ten of the first digit of `n`, which isn't zero.
fn magnitude(n: &BigRational) -> i64 {
    let (a, b) = (n.numer().magnitude().to_string(), n.denom().magnitude().to_string());
    let e = a.len() as i64 - b.len() as i64;
    let power = BigRational::from_integer(ten(e.unsigned_abs() as u32));
    let least = if e >= 0 { power } else { power.recip() };
    if n.abs() < least { e - 1 } else { e }
}

/// `n` × 10^`places`, rounded to the nearest whole number, halves away from zero.
fn scaled(n: &BigRational, places: i64) -> BigInt {
    let power = BigRational::from_integer(ten(places.unsigned_abs() as u32));
    if places >= 0 { (n * power).round().to_integer() } else { (n / power).round().to_integer() }
}

/// The number as text, and whether the text is the number exactly.
pub fn format(v: &Value, f: Format) -> (String, bool) {
    if v.n.is_zero() {
        let text = match f.places {
            Some(p) if p > 0 => format!("0.{}", "0".repeat(p as usize)),
            _ => "0".into(),
        };
        return (text, v.exact);
    }
    let e = magnitude(&v.n);
    // How many significant digits to show: all of a whole number, up to 32 of a fraction that
    // ends, 16 of one that doesn't, and 12 of a rounded result.
    let ends = {
        let mut d = v.n.denom().clone();
        for k in [2u32, 5] {
            while (&d % k).is_zero() {
                d /= k;
            }
        }
        d.is_one()
    };
    let significant: i64 = if !v.exact {
        12
    } else if v.n.is_integer() {
        40
    } else if ends {
        32
    } else {
        16
    };
    let negative = v.n.is_negative();
    let sign = if negative { "-" } else { "" };
    let large = e >= if v.exact { 40 } else { 15 };
    let tiny = f.places.is_none() && e < -12;
    if large || tiny {
        let shown = significant.min(12);
        let mut digits = scaled(&v.n, shown - 1 - e);
        let mut e = e;
        if digits.magnitude() >= ten(shown as u32).magnitude() {
            digits /= 10;
            e += 1;
        }
        let exact = v.exact && BigRational::from_integer(digits.clone()) == if shown - 1 - e >= 0 { &v.n * BigRational::from_integer(ten((shown - 1 - e) as u32)) } else { &v.n / BigRational::from_integer(ten((e + 1 - shown) as u32)) };
        let (whole, fraction) = plain(&digits, shown as u32 - 1);
        let fraction = fraction.trim_end_matches('0');
        let point = if fraction.is_empty() { "" } else { "." };
        return (format!("{sign}{whole}{point}{fraction}e{e}"), exact);
    }
    let places = match f.places {
        Some(p) => i64::from(p),
        None => (significant - 1 - e).clamp(0, 40),
    };
    let digits = scaled(&v.n, places);
    let exact = v.exact && BigRational::new(digits.clone(), ten(places as u32)) == v.n;
    let (whole, mut fraction) = plain(&digits, places as u32);
    if f.places.is_none() {
        fraction.truncate(fraction.trim_end_matches('0').len());
    }
    let whole = if f.separators { group(&whole, 3, ',') } else { whole };
    let sign = if digits.is_zero() { "" } else { sign };
    let point = if fraction.is_empty() { "" } else { "." };
    (format!("{sign}{whole}{point}{fraction}"), exact)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(text: &str, angle: Angle) -> Result<String, Error> {
        let (ans, mem) = (Value::whole(7), Value::ratio(1, 3));
        evaluate(text, Context { ans: &ans, mem: &mem, angle }).map(|v| format(&v, Format::default()).0)
    }

    fn is(text: &str, want: &str) {
        assert_eq!(run(text, Angle::Degrees).as_deref(), Ok(want), "{text}");
    }

    fn fails(text: &str, want: Error) {
        assert_eq!(run(text, Angle::Degrees), Err(want), "{text}");
    }

    #[test]
    fn precedence_and_brackets() {
        is("2+3*4", "14");
        is("(2+3)*4", "20");
        is("2^3^2", "512");
        is("-2^2", "-4");
        is("(-2)^2", "4");
        is("2^-2", "0.25");
        is("10-4-3", "3");
        is("100/10/5", "2");
        is("2(3+4)", "14");
        is("(1+2)(3+4)", "21");
        is("((2+3", "5");
        is("= 6 × 7", "42");
        is("6÷4−1", "0.5");
        is("7 mod 3 * 2", "2");
        is("-7 mod 3", "-1");
        is("2**10", "1024");
        is("3!^2", "36");
    }

    #[test]
    fn decimals_are_exact() {
        is("0.1+0.2", "0.3");
        is("0.1+0.2-0.3", "0");
        is("1/3*3", "1");
        is("1.1*1.1", "1.21");
        is("1/3", "0.3333333333333333");
        is("2/3", "0.6666666666666667");
        is("12345678901234567890+1", "12345678901234567891");
        is("2^64", "18446744073709551616");
        is(".5*4", "2");
        is("1,234,567+1", "1234568");
        is("2e3+1", "2001");
        is("1.5e-3", "0.0015");
        is("1e-20", "1e-20");
        is("10^45", "1e45");
    }

    #[test]
    fn unary_minus_and_implicit_products() {
        is("--2", "2");
        is("-(-2)", "2");
        is("3--2", "5");
        is("2*-3", "-6");
        is("-2(3)", "-6");
        is("2π^2/π", "6.28318530718");
        is("2sin(30)", "1");
        is("3!!", "720");
        is("-3!", "-6");
    }

    #[test]
    fn very_large_and_very_small() {
        is("2^1000/2^999", "2");
        is("1000!/999!", "1000");
        is("10^39", "1000000000000000000000000000000000000000");
        is("10^40", "1e40");
        is("-10^40+1", "-9999999999999999999999999999999999999999");
        is("-10^40-1", "-1e40");
        // The biggest answers still read back as typed, for the history's Use Answer.
        is("1.61915507072e5135/1e5135", "1.61915507072");
        is("1e-6000*1e6000", "1");
        is("1/10^13", "1e-13");
        is("1/10^12", "0.000000000001");
        is("1/3/10^13", "3.33333333333e-14");
        is("0.1^300*10^300", "1");
        is("sqrt(10^-30)", "1e-15");
        fails("10^7000", Error::TooBig);
        fails("2^20001", Error::TooBig);
    }

    #[test]
    fn percent() {
        is("50%", "0.5");
        is("200+10%", "220");
        is("200-10%", "180");
        is("200*10%", "20");
        is("200+10%*2", "200.2");
    }

    #[test]
    fn scientific() {
        is("sin(30)", "0.5");
        is("sin 30 + 1", "1.5");
        is("cos(60)", "0.5");
        is("cos(90)", "0");
        is("tan(45)", "1");
        is("sin(45)^2", "0.5");
        is("asin(0.5)", "30");
        is("atan(1)", "45");
        is("√16", "4");
        is("sqrt(2)^2", "2");
        is("sqrt(2)*sqrt(2)-2", "0");
        is("∛27", "3");
        is("cbrt(-8)", "-2");
        is("8^(1/3)", "2");
        is("4^0.5", "2");
        is("log(1000)", "3");
        is("log2(1024)", "10");
        is("ln(e)", "1");
        is("log(10^400)", "400");
        is("5!", "120");
        is("0!", "1");
        is("π", "3.14159265359");
        is("2pi", "6.28318530718");
        is("e", "2.71828182846");
        is("abs(-3)", "3");
        is("5²+3³", "52");
        is("ans*2", "14");
        is("mem*3", "1");
        is("sin(180)", "0");
        is("cos(180)", "-1");
        is("sin(-30)", "-0.5");
        is("sin(390)", "0.5");
        is("tan(225)", "1");
        is("tan(-45)", "-1");
        is("cos(-360)", "1");
        fails("tan(270)", Error::NoAnswer);
        assert_eq!(run("sin(pi)", Angle::Radians).as_deref(), Ok("0"));
        assert_eq!(run("cos(2pi)", Angle::Radians).as_deref(), Ok("1"));
        assert_eq!(run("cos(pi)", Angle::Radians).as_deref(), Ok("-1"));
        assert_eq!(run("sin(pi/2)", Angle::Radians).as_deref(), Ok("1"));
    }

    #[test]
    fn errors() {
        fails("1/0", Error::DivideByZero);
        fails("5 mod 0", Error::DivideByZero);
        fails("0^-1", Error::DivideByZero);
        fails("sqrt(-1)", Error::NoAnswer);
        fails("ln(0)", Error::NoAnswer);
        fails("asin(2)", Error::NoAnswer);
        fails("tan(90)", Error::NoAnswer);
        fails("2.5!", Error::Factorial);
        fails("(-1)!", Error::Factorial);
        fails("1001!", Error::Factorial);
        fails("9^9^9", Error::TooBig);
        fails("1e999999", Error::TooBig);
        fails("", Error::Incomplete);
        fails("2+", Error::Incomplete);
        fails("sin(", Error::Incomplete);
        fails("2 3", Error::Misplaced);
        fails("2+3)", Error::Misplaced);
        fails("*2", Error::Misplaced);
        fails("1,5", Error::Comma);
        fails("12,34", Error::Comma);
        fails("1234,567", Error::Comma);
        fails("1..2", Error::Unexpected('.'));
        fails("2 $ 2", Error::Unexpected('$'));
        fails("foo(2)", Error::Unknown("foo".into()));
        fails(&"(".repeat(500), Error::TooLong);
        fails(&"-".repeat(500), Error::TooLong);
        fails(&"1+".repeat(600), Error::TooLong);
    }

    #[test]
    fn places_and_separators() {
        let v = |t: &str| evaluate(t, Context { ans: &Value::zero(), mem: &Value::zero(), angle: Angle::Degrees }).unwrap();
        let f = Format { places: Some(2), separators: true };
        assert_eq!(format(&v("1234567.891"), f), ("1,234,567.89".into(), false));
        assert_eq!(format(&v("2"), f), ("2.00".into(), true));
        assert_eq!(format(&v("-1.005"), f), ("-1.01".into(), false));
        assert_eq!(format(&v("-0.001"), f).0, "0.00");
        assert_eq!(format(&v("2/3"), Format { places: Some(0), separators: false }).0, "1");
        assert_eq!(format(&v("1000000"), Format { places: None, separators: true }).0, "1,000,000");
    }
}
