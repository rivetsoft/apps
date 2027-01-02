//! Calendars with no interface: events kept in plain `.ics` folders (the layout vdirsyncer and
//! khal use), read and written without losing what Rivet doesn't use, and the occurrences in a
//! span of days, repeating events included. Rivet Calendar edits them; Rivet Shell's calendar
//! shows them through Rivet Calendar's plugin.

#![cfg_attr(not(test), forbid(unsafe_code))]

pub mod alarm;
pub mod caldav;
pub mod event;
pub mod expand;
pub mod face;
pub mod feed;
pub mod graph;
pub mod ics;
pub mod meeting;
pub mod merge;
pub mod store;
mod winzones;

rivet_i18n::catalog!("rivet-cal");
#[cfg(test)]
mod sync_tests;
pub use rivet_accounts::xml;

pub use event::{Answer, Event, Person, When};
/// Signing in to Google and Microsoft, shared with Rivet Mail.
pub use rivet_accounts::oauth;
pub use store::{Calendar, Occurrence, Store, Watch, default_root};

#[cfg(test)]
mod i18n_tests {
    #[test]
    fn every_word_is_translated() {
        assert_eq!(crate::I18N.problems(), Vec::<String>::new());
    }
}
