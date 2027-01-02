//! Mail with no interface, for Rivet Mail: IMAP for reading (`imap`) and SMTP for sending
//! (`smtp`), over TLS (`net`); messages read and written as MIME (`mime`, `compose`, with what's written sent as HTML
//! from `markup`); mail's HTML
//! made into formatted text with its links, its remote pictures held back and its tracking pixels
//! dropped (`html`); messages grouped into conversations (`thread`); a cache of plain files that
//! opens at once and reads offline (`cache`); the accounts and finding a provider's servers
//! (`account`, `autoconfig`); each address's signature (`signature`); keeping the cache in step with
//! the server (`sync`); what's typed in the search bar as a filter (`filter`); changing many
//! messages at once (`bulk`); telling newsletters and promotions from people's mail (`sort`);
//! and unsubscribing from a list (`unsubscribe`).
//!
//! Everything here blocks: an app runs it on a thread. `docs/mail.md` is the design.

#![forbid(unsafe_code)]

pub mod account;
pub mod autoconfig;
pub mod bulk;
pub mod cache;
pub mod codec;
pub mod compose;
pub mod filter;
/// Mail's HTML as formatted text: its own crate, so Calendar reads event notes with it too.
pub use rivet_html as html;
pub mod imap;
pub mod markup;
pub mod mime;
pub mod net;
pub mod signature;
pub mod smtp;
pub mod sort;
pub mod sync;
pub mod thread;
pub mod unsubscribe;

pub use account::{Account, Auth, Security, Server};
pub use cache::{Cache, Summary};
pub use mime::{Addr, Message};
