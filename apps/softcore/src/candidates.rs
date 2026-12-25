//! Where an input method's list of candidates goes: by the caret of the text being typed.

use smithay::utils::{Logical, Point, Rectangle, Size};

/// Under the caret, a little apart from it; above it where there is no room beneath; and never
/// off the display's sides. All in the coordinates of the surface that has the text.
pub fn place(caret: Rectangle<i32, Logical>, size: Size<i32, Logical>, display: Rectangle<i32, Logical>) -> Point<i32, Logical> {
    const GAP: i32 = 2;
    let (left, right) = (display.loc.x, display.loc.x + display.size.w);
    let (top, bottom) = (display.loc.y, display.loc.y + display.size.h);
    let x = caret.loc.x.min(right - size.w).max(left);
    let under = caret.loc.y + caret.size.h + GAP;
    let over = caret.loc.y - GAP - size.h;
    let y = if under + size.h <= bottom || over < top { under } else { over };
    (x, y).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x: i32, y: i32, w: i32, h: i32) -> Rectangle<i32, Logical> {
        Rectangle::new((x, y).into(), (w, h).into())
    }

    #[test]
    fn the_list_goes_under_the_caret() {
        assert_eq!(place(rect(100, 50, 1, 20), (300, 200).into(), rect(0, 0, 1280, 800)), (100, 72).into());
    }

    #[test]
    fn with_no_room_beneath_it_goes_above() {
        assert_eq!(place(rect(100, 700, 1, 20), (300, 200).into(), rect(0, 0, 1280, 800)), (100, 498).into());
        // With no room above either, under it is: the text stays readable.
        assert_eq!(place(rect(100, 100, 1, 20), (300, 700).into(), rect(0, 0, 1280, 800)), (100, 122).into());
    }

    #[test]
    fn it_stays_on_the_display_sideways() {
        assert_eq!(place(rect(1200, 50, 1, 20), (300, 200).into(), rect(0, 0, 1280, 800)).x, 980);
        // The display's corner seen from a window part way across it.
        assert_eq!(place(rect(-50, 50, 1, 20), (300, 200).into(), rect(-20, -10, 1280, 800)).x, -20);
    }
}
