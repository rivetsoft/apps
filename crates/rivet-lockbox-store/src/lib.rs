//! Rivet Lockbox's collection files, with no interface: one encrypted file per collection, the
//! keys that open it, and the folder they're kept in. The daemon, its login hand-off and its
//! password change all read and write through here, so the format has one owner. The design,
//! threat model and format are in docs/keyring.md.
//!
//! A collection on disk is [`Sealed`]: what can be read without the password, which is its
//! label, its item ids and fingerprints of their attributes for searching. [`Sealed::unlock`]
//! with the password, or [`Sealed::open`] with a data key already unwrapped, gives the
//! [`Collection`] with its items and secrets. [`seal`] writes one back.

mod crypto;
mod format;
mod memory;
mod store;

pub use crypto::{DataKey, Kdf, Password, fingerprint};
pub use format::{Collection, Error, Item, Sealed, seal};
pub use memory::harden_process;
pub use store::{Store, valid_id};

/// The most a collection file may be, in bytes.
pub const MAX_FILE: usize = 64 << 20;
/// The most items a collection holds.
pub const MAX_ITEMS: usize = 100_000;
/// The longest label, content type, attribute name or value, in bytes.
pub const MAX_TEXT: usize = 64 << 10;
/// The most attributes an item has.
pub const MAX_ATTRIBUTES: usize = 256;
/// The largest secret, in bytes.
pub const MAX_SECRET: usize = 1 << 20;
