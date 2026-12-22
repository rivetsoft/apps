//! The buttons: what's on them in each mode, and the grid they're drawn in.

use eframe::egui::{self, Rect, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::fonts::ui_font;

use crate::calc::programmer::Base;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    /// Text put on the line at the cursor.
    Type(&'static str),
    Clear,
    Back,
    Equals,
    /// The whole line turned into one over it.
    Reciprocal,
    MemoryClear,
    MemoryRecall,
    MemoryAdd,
    MemorySubtract,
}

#[derive(Clone, Copy)]
pub struct Key {
    pub label: &'static str,
    pub press: Press,
    /// How many columns it takes.
    pub span: u8,
}

const fn key(label: &'static str, press: Press) -> Key {
    Key { label, press, span: 1 }
}

const fn typed(label: &'static str, text: &'static str) -> Key {
    key(label, Press::Type(text))
}

const fn plain(label: &'static str) -> Key {
    typed(label, label)
}

const fn wide(label: &'static str, press: Press) -> Key {
    Key { label, press, span: 2 }
}

pub type Pad = &'static [&'static [Key]];

pub const STANDARD: Pad = &[
    &[key("MC", Press::MemoryClear), key("MR", Press::MemoryRecall), key("M+", Press::MemoryAdd), key("M−", Press::MemorySubtract), key("⌫", Press::Back)],
    &[key("AC", Press::Clear), plain("("), plain(")"), plain("%"), plain("÷")],
    &[plain("7"), plain("8"), plain("9"), plain("×"), typed("x²", "²")],
    &[plain("4"), plain("5"), plain("6"), plain("−"), typed("√", "√")],
    &[plain("1"), plain("2"), plain("3"), plain("+"), typed("Ans", "ans")],
    &[Key { label: "0", press: Press::Type("0"), span: 2 }, plain("."), wide("=", Press::Equals)],
];

pub const SCIENTIFIC: Pad = &[
    &[typed("sin", "sin("), typed("cos", "cos("), typed("tan", "tan("), plain("π")],
    &[typed("asin", "asin("), typed("acos", "acos("), typed("atan", "atan("), plain("e")],
    &[typed("sinh", "sinh("), typed("cosh", "cosh("), typed("tanh", "tanh("), typed("n!", "!")],
    &[typed("ln", "ln("), typed("log", "log("), typed("log₂", "log2("), typed("eˣ", "e^")],
    &[typed("xʸ", "^"), typed("x³", "³"), typed("∛", "∛"), key("1/x", Press::Reciprocal)],
    &[typed("|x|", "abs("), typed("mod", " mod "), typed("10ˣ", "10^"), typed("EXP", "e")],
];

pub const PROGRAMMER_BITS: Pad = &[
    &[typed("AND", " AND "), typed("OR", " OR "), typed("XOR", " XOR ")],
    &[typed("NOT", "NOT "), typed("NAND", " NAND "), typed("NOR", " NOR ")],
    &[typed("<<", " << "), typed(">>", " >> "), typed(">>>", " >>> ")],
    &[typed("mod", " mod "), plain("("), plain(")")],
    &[key("MC", Press::MemoryClear), key("MR", Press::MemoryRecall), key("M+", Press::MemoryAdd)],
    &[key("M−", Press::MemorySubtract), wide("Ans", Press::Type("ans"))],
];

pub const PROGRAMMER_DIGITS: Pad = &[
    &[plain("D"), plain("E"), plain("F"), key("AC", Press::Clear)],
    &[plain("A"), plain("B"), plain("C"), key("⌫", Press::Back)],
    &[plain("7"), plain("8"), plain("9"), plain("÷")],
    &[plain("4"), plain("5"), plain("6"), plain("×")],
    &[plain("1"), plain("2"), plain("3"), plain("−")],
    &[plain("0"), wide("=", Press::Equals), plain("+")],
];

/// What a button whose face is a symbol does, as its tooltip and the name a screen reader says.
/// None for a face that reads as itself (7, sin, AND).
pub fn tip(label: &str) -> Option<&'static str> {
    Some(match label {
        "⌫" => "Delete",
        "AC" => "Clear",
        "MC" => "Clear Memory",
        "MR" => "Use the number in memory",
        "M+" => "Add the answer to memory",
        "M−" => "Subtract the answer from memory",
        "Ans" => "Use the last answer",
        "x²" => "Square",
        "x³" => "Cube",
        "xʸ" => "Power",
        "√" => "Square root",
        "∛" => "Cube root",
        "1/x" => "One divided by the number",
        "|x|" => "Absolute value",
        "n!" => "Factorial",
        "eˣ" => "e to the power",
        "10ˣ" => "10 to the power",
        "EXP" => "Times 10 to the power",
        "ln" => "Natural logarithm",
        "log" => "Logarithm, base 10",
        "log₂" => "Logarithm, base 2",
        "mod" => "Remainder",
        "<<" => "Shift left",
        ">>" => "Shift right, keeping the sign",
        ">>>" => "Shift right, filling with zeros",
        "÷" => "Divide",
        "×" => "Multiply",
        "−" => "Subtract",
        "+" => "Add",
        "%" => "Percent",
        "=" => "Get the answer",
        _ => return None,
    })
}

/// Whether a button can be pressed while numbers are written in `base`.
pub fn usable(key: &Key, base: Option<Base>) -> bool {
    let Some(base) = base else { return true };
    match key.press {
        Press::Type(t) if t.len() == 1 && t.chars().all(|c| c.is_ascii_hexdigit()) => t.chars().all(|c| c.is_digit(base.radix())),
        _ => true,
    }
}

/// Draws `pad` filling `area`, and returns the button clicked.
pub fn show(ui: &mut egui::Ui, id: &str, area: Rect, pad: Pad, base: Option<Base>) -> Option<Press> {
    const GAP: f32 = 7.0;
    let columns = pad.first().map_or(1, |row| row.iter().map(|k| usize::from(k.span)).sum::<usize>()) as f32;
    let cell = Vec2::new((area.width() - GAP * (columns - 1.0)) / columns, (area.height() - GAP * (pad.len() as f32 - 1.0)) / pad.len() as f32);
    let size = (cell.y * 0.38).clamp(12.0, 19.0);
    let mut pressed = None;
    for (r, row) in pad.iter().enumerate() {
        let mut column = 0.0;
        for (c, k) in row.iter().enumerate() {
            let span = f32::from(k.span);
            let min = area.min + Vec2::new(column * (cell.x + GAP), r as f32 * (cell.y + GAP));
            let rect = Rect::from_min_size(min, Vec2::new(cell.x * span + GAP * (span - 1.0), cell.y));
            column += span;
            let button = egui::Button::new(egui::RichText::new(k.label).font(ui_font(size))).wrap_mode(egui::TextWrapMode::Extend);
            let button = if k.press == Press::Equals { rivet_look::widgets::primary(ui, button) } else { button };
            let inner = ui.scope_builder(egui::UiBuilder::new().id_salt((id, r, c)).max_rect(rect), |ui| {
                ui.spacing_mut().button_padding = Vec2::ZERO;
                if !usable(k, base) {
                    ui.disable();
                }
                let response = ui.add_sized(rect.size(), button);
                match tip(k.label) {
                    Some(tip) => response.role(Role::Button, tip).on_hover_text(tip),
                    None => response,
                }
            });
            if inner.inner.clicked() {
                pressed = Some(k.press);
            }
        }
    }
    pressed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_row_of_a_pad_is_as_wide_as_the_first() {
        for pad in [STANDARD, SCIENTIFIC, PROGRAMMER_BITS, PROGRAMMER_DIGITS] {
            let width = |row: &[Key]| row.iter().map(|k| usize::from(k.span)).sum::<usize>();
            assert!(pad.iter().all(|row| width(row) == width(pad[0])));
        }
    }

    #[test]
    fn digits_past_the_base_are_off() {
        let off = |base: Base| PROGRAMMER_DIGITS.iter().flat_map(|r| r.iter()).filter(|k| !usable(k, Some(base))).count();
        assert_eq!((off(Base::Hex), off(Base::Dec), off(Base::Oct), off(Base::Bin)), (0, 6, 8, 14));
    }
}
