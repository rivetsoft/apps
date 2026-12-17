//! Glass, the desktop style that is Modern on see-through surfaces: what Softcore does for it.
//! With `style=glass` in Rivet's look file (`~/.config/rivet/look`), the blur behind windows
//! and shell surfaces takes its strength from the `glass=` line instead of `blur_strength`,
//! and its last step squeezes what shows through into a band of lightness, so text on a glass
//! surface reads over any backdrop: dark glass over a backdrop no lighter than half, light glass
//! over one no darker than three quarters. Softcore tells what it starts so
//! (`RIVET_GLASS_BAND=1`), and Rivet's apps and Rivet Shell work out how clear their surfaces
//! may be from the same band. The look file is read through rivet-look (docs/glass.md).

use rivet_look::glass::{BAND_DARK, BAND_LIGHT, Glass, Tint};
use rivet_look::style::Style;

/// How much the backdrop's colors are raised: a little, or a lot when the glass is tinted by
/// the wallpaper.
const SATURATION: f32 = 1.15;
const WALLPAPER_SATURATION: f32 = 1.6;

/// The desktop's Glass: None unless its style is Glass, and None when transparency is reduced
/// or the contrast is high, which turn Glass back into solid Modern.
pub fn desktop() -> Option<Glass> {
    of(rivet_look::style::desktop(), rivet_look::glass::desktop(), crate::appearance::high_contrast())
}

fn of(style: Style, glass: Glass, high_contrast: bool) -> Option<Glass> {
    (style == Style::Glass && !glass.reduce && !high_contrast).then_some(glass)
}

/// The blur's strength under Glass, on the scale of `blur_strength`.
pub fn strength(g: &Glass) -> i32 {
    g.blur.clamp(1, 10) as i32
}

/// How the blurred backdrop's colors are changed in its last step: raised by `saturation`,
/// then squeezed from 0 to 1 into `lo` to `hi`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Band {
    pub lo: f32,
    pub hi: f32,
    pub saturation: f32,
}

impl Band {
    /// Left as it is.
    pub const NONE: Band = Band { lo: 0.0, hi: 1.0, saturation: 1.0 };

    /// The band under the desktop's glass, dark or light; none without Glass.
    pub fn of(glass: Option<Glass>, dark: bool) -> Band {
        let Some(g) = glass else { return Band::NONE };
        let (lo, hi) = if dark { BAND_DARK } else { BAND_LIGHT };
        Band { lo, hi, saturation: if g.tint == Tint::Wallpaper { WALLPAPER_SATURATION } else { SATURATION } }
    }

    /// What the shader does to a color (red, green and blue from 0 to 1, as shown).
    #[cfg(test)]
    pub fn apply(&self, c: [f32; 3]) -> [f32; 3] {
        let l = c[0] * 0.2126 + c[1] * 0.7152 + c[2] * 0.0722;
        c.map(|x| self.lo + (l + (x - l) * self.saturation).clamp(0.0, 1.0) * (self.hi - self.lo))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(text: &str) -> Option<Glass> {
        of(rivet_look::style::parse_file(text), rivet_look::glass::parse_file(text), false)
    }

    #[test]
    fn glass_is_taken_only_under_its_style() {
        assert_eq!(file(""), None);
        assert_eq!(file("style=modern\nglass=blur=3\n"), None);
        assert_eq!(file("style=glass\n").map(|g| strength(&g)), Some(8));
        let g = file("style=glass\nglass=clarity=40;blur=4;tint=wallpaper;edge=35;content=off;sheen=off;reduce=off\n").unwrap();
        assert_eq!((strength(&g), g.tint), (4, Tint::Wallpaper));
        assert_eq!(file("style=glass\nglass=blur=40\n").map(|g| strength(&g)), Some(10));
    }

    #[test]
    fn reduced_transparency_and_high_contrast_turn_glass_off() {
        assert_eq!(file("style=glass\nglass=blur=3;reduce=on\n"), None);
        assert_eq!(of(Style::Glass, Glass::default(), true), None);
        assert!(of(Style::Glass, Glass::default(), false).is_some());
    }

    #[test]
    fn the_band_keeps_the_backdrop_where_text_reads() {
        let dark = Band::of(Some(Glass::default()), true);
        let light = Band::of(Some(Glass::default()), false);
        let shades = [[1.0, 1.0, 1.0], [0.0, 0.0, 0.0], [1.0, 0.9, 0.0], [0.0, 0.3, 1.0], [0.5, 0.5, 0.5], [1.0, 0.0, 1.0]];
        for c in shades {
            assert!(dark.apply(c).iter().all(|x| (BAND_DARK.0..=BAND_DARK.1).contains(x)), "{c:?}");
            assert!(light.apply(c).iter().all(|x| (BAND_LIGHT.0..=BAND_LIGHT.1).contains(x)), "{c:?}");
        }
        assert_eq!(Band::NONE.apply([0.2, 0.4, 0.6]), [0.2, 0.4, 0.6]);
        assert_eq!(Band::of(None, true), Band::NONE);
        // Grays stay gray; colors grow stronger.
        let g = dark.apply([0.6, 0.6, 0.6]);
        assert!((g[0] - g[1]).abs() < 1e-6 && (g[1] - g[2]).abs() < 1e-6);
        let raised = Band::of(Some(Glass { tint: Tint::Wallpaper, ..Glass::default() }), true).apply([0.6, 0.3, 0.3]);
        assert!(raised[0] - raised[1] > dark.apply([0.6, 0.3, 0.3])[0] - dark.apply([0.6, 0.3, 0.3])[1]);
    }

    /// Relative luminance of a color as shown (0 to 1 each).
    fn luminance(c: [f32; 3]) -> f32 {
        let l = |x: f32| if x <= 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) };
        0.2126 * l(c[0]) + 0.7152 * l(c[1]) + 0.0722 * l(c[2])
    }

    fn contrast(a: [f32; 3], b: [f32; 3]) -> f32 {
        let (x, y) = (luminance(a), luminance(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    #[test]
    fn dark_glass_can_be_more_than_half_clear_with_body_text_readable() {
        // Glass's dark body text over Modern's dark surface, 45% solid (55% clear), over the
        // lightest the band lets through, and over white with no band.
        let (text, surface, clear) = ([232.0 / 255.0; 3], [40.0 / 255.0; 3], 0.55);
        let over = |under: [f32; 3]| [0, 1, 2].map(|i| surface[i] * (1.0 - clear) + under[i] * clear);
        let worst = Band::of(Some(Glass::default()), true).apply([1.0; 3]);
        assert!(contrast(text, over(worst)) >= 4.5, "{}", contrast(text, over(worst)));
        assert!(contrast(text, over([1.0; 3])) < 4.5);
    }
}
