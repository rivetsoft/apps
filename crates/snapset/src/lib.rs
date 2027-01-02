//! Headless screenshot tests for egui.
//!
//! Draw a piece of UI, a screen or a whole `eframe::App` in memory ([`Scene`]), with no display
//! and no GPU: egui's triangles are filled on the CPU by [`soft`], so a picture comes out the
//! same, byte for byte, on any machine with the same fonts. Then [`check`] it against a reference
//! PNG. When it differs, the new picture and a diff picture are written next to the reference;
//! `SNAPSET_UPDATE=1` makes the new picture the reference.
//!
//! ```no_run
//! let mut scene = snapset::Scene::new([320.0, 120.0], |ui: &mut egui::Ui| {
//!     ui.heading("Hello");
//!     let _ = ui.button("Press me");
//! });
//! scene.settle();
//! snapset::check!("hello", scene.picture());
//! ```
//!
//! Whole apps read their settings from the person's folders: [`Home`] gives a test a throwaway
//! home with the XDG variables pointed into it. [`Fonts`] pins the font files a picture is drawn
//! with, and a reference remembers which fonts drew it, so a font change is named as such.

mod check;
mod fonts;
mod home;
mod picture;
mod scene;
pub mod soft;

pub use check::{Check, Outcome, check_picture};
pub use fonts::Fonts;
pub use home::Home;
pub use picture::{Picture, filmstrip};
pub use scene::{Draw, Scene};

/// Compare a picture with `tests/snapshots/NAME.png` in the calling crate, and panic with what
/// differs. `check!("name", picture, tolerance = 2, max_pixels = 10)` loosens the comparison.
#[macro_export]
macro_rules! check {
    ($name:expr, $picture:expr $(, $key:ident = $value:expr)* $(,)?) => {{
        let check = $crate::Check::new($name).dir(::std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("snapshots"));
        $(let check = check.$key($value);)*
        check.assert(&$crate::Picture::from($picture));
    }};
}
