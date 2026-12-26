//! Typing through an input method (fcitx5, IBus): what every window needs for it.
//!
//! The windowing library reports "nothing is being composed" every time the input method
//! answers, and egui tells the input method where the caret is again whenever anything was
//! reported, which the input method answers: a window with a text field drew itself over and
//! over for as long as an input method ran. Reports that change nothing are dropped here.

use eframe::egui::{self, Event, ImeEvent};

/// Added to every window's context once by [crate::a11y::setup].
#[derive(Default)]
pub struct Quiet {
    composing: bool,
}

impl Quiet {
    /// Whether the event says something: an empty composition with none going on doesn't.
    fn keep(&mut self, e: &Event) -> bool {
        match e {
            Event::Ime(ImeEvent::Preedit { text, .. }) => {
                let was = std::mem::replace(&mut self.composing, !text.is_empty());
                was || self.composing
            }
            Event::Ime(ImeEvent::Commit(_)) => {
                self.composing = false;
                true
            }
            _ => true,
        }
    }
}

impl egui::Plugin for Quiet {
    fn debug_name(&self) -> &'static str {
        "rivet-ime-quiet"
    }

    fn input_hook(&mut self, _: &egui::Context, input: &mut egui::RawInput) {
        input.events.retain(|e| self.keep(e));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pre(t: &str) -> Event {
        Event::Ime(ImeEvent::Preedit { text: t.into(), active_range_chars: None })
    }

    #[test]
    fn an_empty_composition_is_heard_only_when_it_ends_one() {
        let mut q = Quiet::default();
        assert!(!q.keep(&pre("")), "nothing was being composed");
        assert!(q.keep(&pre("ni")));
        assert!(q.keep(&pre("")), "the composition was cancelled");
        assert!(!q.keep(&pre("")));
        assert!(q.keep(&pre("ni")));
        // Committing: the composition is cleared, then the text arrives.
        assert!(q.keep(&pre("")));
        assert!(q.keep(&Event::Ime(ImeEvent::Commit("你".into()))));
        assert!(!q.keep(&pre("")));
        assert!(q.keep(&Event::Text("a".into())));
    }
}
