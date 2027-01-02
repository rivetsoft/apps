//! Spell checking for Rivet's apps, with no interface: the dictionaries the system already has
//! (Hunspell's `.aff` and `.dic` files, the ones Firefox and LibreOffice use) found in the usual
//! folders (`dicts`), the language the system is set to, the words in a piece of text
//! (`words`), checking them and suggesting others (`Speller`), the personal word list that
//! Enchant, and so GTK apps' spell checking, keeps too (`personal`), and a checker on its own
//! thread for an app's window (`Checker`).
//!
//! An app says which parts of its text aren't words to check (code, links, tags) as byte
//! ranges; everything else is split into words here, skipping addresses, paths, numbers,
//! words in capitals and words with capitals inside (`camelCase`).

#![forbid(unsafe_code)]

rivet_i18n::catalog!("rivet-spell");

pub mod dicts;
pub mod personal;
mod speller;
pub mod words;
mod worker;

pub use dicts::Dict;
pub use speller::Speller;
pub use worker::{Checker, Status};
