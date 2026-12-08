//! Address books with no interface: contacts kept as plain vCard files, one folder per address
//! book and one `.vcf` per contact (the layout khard and vdirsyncer use). A card is read and
//! written without losing what Rivet doesn't use. Rivet Contacts edits them; Rivet Mail and Rivet
//! Calendar look people up through [`Store::suggest`].
//!
//! An address book can sync both ways with a CardDAV server, Google or Microsoft ([`sync`]). The
//! account file is the same shape Calendar uses, and a Google or Microsoft account uses the
//! sign-in Calendar and Mail already share, grown to reach contacts.

pub mod accounts;
pub mod carddav;
pub mod contact;
pub mod google;
pub mod graph;
pub mod merge;
pub mod store;
pub mod sync;
#[cfg(test)]
mod sync_tests;
pub mod vcard;

pub use accounts::Account;
pub use contact::{Address, Contact, Day, Labeled, Name, Photo, Version};
pub use merge::{Duplicate, Reason, merge};
pub use store::{Book, Store, Suggestion, default_root, format_list, insert, parse_list, token};
pub use sync::{Link, Synced};
pub use vcard::{Card, Prop};
