//! Riveting with no window. The Riveting window and Rivet Cloud's server run the same code:
//! the Rivets and their conversations (`desk`), how the room routes a message and hands work on
//! (`team`), one engine per Rivet on its own thread (`talk`), the board's cards (`board`), each
//! Rivet's and each room's memory (`memory`), the providers a Rivet answers through and the
//! person's choices about them (`providers`), the routines Rivets run on a schedule
//! (`routines`), and where all of it is kept (`store`).
//!
//! Nothing here draws or knows a window. A caller that wants to hear when something changed
//! passes a `Wake`, which the engine threads call after each update.

pub mod board;
pub mod desk;
pub mod files;
pub mod keys;
pub mod memory;
pub mod providers;
pub mod routines;
pub mod store;
pub mod talk;
pub mod team;

/// Called from an engine's thread after it sends an update, so a window can redraw or a server
/// can tell its clients.
pub type Wake = std::sync::Arc<dyn Fn() + Send + Sync>;
