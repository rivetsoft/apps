//! Previews shared by the Rivet apps: loading pictures, video frames, album art and text
//! (`preview`), freedesktop thumbnails (`thumbs`), the full-window light box (`lightbox`),
//! pictures at full size with their frames and camera details (`picture`), and the stage that
//! zooms, moves and turns a picture (`stage`), which Rivet Long Shot and the light box share. With the
//! `mpv` feature, playback through libmpv (`mpv`); with `doc`, the first pages of PDFs and comic
//! zips (`rivet_doc::cover`).

rivet_i18n::catalog!("rivet-media");

use rivet_look::icons;
use rivet_xdg::places;

pub mod lightbox;
pub mod picture;
#[cfg(feature = "mpv")]
pub mod mpv;
pub mod preview;
pub mod stage;
pub mod thumbs;

/// Call first in `main`: when the program was started to draw a document's cover, this draws
/// it and gives the code to exit with.
#[cfg(feature = "doc")]
pub use rivet_doc::cover::helper as doc_helper;

#[cfg(test)]
mod words {
    #[test]
    fn every_language_has_every_message() {
        assert_eq!(crate::I18N.problems(), Vec::<String>::new());
    }
}
