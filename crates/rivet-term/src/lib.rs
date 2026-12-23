//! The terminal shared by Rivet apps (Rivet Terminal, and later Rivet Edit's panel).
//!
//! * [`Session`]: one shell or program in a pseudo-terminal, its screen and scrollback kept up
//!   to date on a reader thread (the emulation is `alacritty_terminal`'s), or one somewhere
//!   else, fed its output as bytes ([`Session::remote`]);
//! * [`view::show`]: draws a session as an egui widget and sends it the keyboard and mouse;
//! * [`TermColors`]: its colours, from the app's theme or a shared colour scheme;
//! * [`graphics`]: pictures programs show in it (the kitty graphics protocol).
//!
//! Apps own the sessions and their layout (tabs, splits); this crate knows nothing of windows.

pub mod colors;
pub mod graphics;
rivet_i18n::catalog!("rivet-term");

mod pump;
pub mod session;
pub mod view;

pub use colors::TermColors;
pub use session::{Feed, MAX_SCROLLBACK, Notice, Out, Session, Size, Spawn};
pub use view::{CursorStyle, Style};

#[cfg(test)]
mod words_tests {
    #[test]
    fn every_word_is_translated() {
        assert_eq!(crate::I18N.problems(), Vec::<String>::new());
    }
}
