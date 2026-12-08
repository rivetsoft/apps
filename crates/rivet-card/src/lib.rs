//! Address books with no interface: contacts kept as plain vCard files, one folder per address
//! book and one `.vcf` per contact (the layout khard and vdirsyncer use). A card is read and
//! written without losing what Rivet doesn't use. Rivet Contacts edits them; Rivet Mail and Rivet
//! Calendar look people up through [`Store::suggest`].
//!
//! Signing in and syncing (CardDAV, Google People, Microsoft Graph) is a later change. The account
//! file is the same shape Calendar uses, and the sign-in is the one Calendar and Mail already
//! share. [`accounts`] says how that change asks for its scopes.

pub mod accounts;
pub mod contact;
pub mod merge;
pub mod store;
pub mod vcard;

pub use accounts::Account;
pub use contact::{Address, Contact, Day, Labeled, Name, Photo, Version};
pub use merge::{Duplicate, Reason, merge};
pub use store::{Book, Store, Suggestion, default_root, format_list, insert, parse_list, token};
pub use vcard::{Card, Prop};
