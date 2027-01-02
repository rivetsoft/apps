//! Riveting with no window. The Riveting window and Burrow Bubble's server run the same code:
//! the Rivets and their conversations (`desk`), how the room routes a message and hands work on
//! (`team`), one engine per Rivet on its own thread (`talk`), the board's cards (`board`, what a card holds in `card`, the person's own changes to them in `cards`, and late ones in `late`), each
//! Rivet's and each room's memory (`memory`), the providers a Rivet answers through and the
//! person's choices about them (`providers`), the models a service OpenCode reaches lists
//! (`services`), the routines Rivets run on a schedule
//! (`routines`), and where all of it is kept (`store`).
//!
//! Nothing here draws or knows a window. A caller that wants to hear when something changed
//! passes a `Wake`, which the engine threads call after each update.

#![forbid(unsafe_code)]

//!
//! Without the `team` feature only `memory` is built, for Rivet Notes, which reads and checks
//! memory files and runs no Rivets.

#[cfg(feature = "team")]
pub mod board;
pub mod bots;
#[cfg(feature = "team")]
pub mod card;
#[cfg(feature = "team")]
pub mod cards;
#[cfg(feature = "team")]
pub mod changes;
#[cfg(feature = "team")]
pub mod desk;
#[cfg(feature = "team")]
pub mod files;
#[cfg(feature = "team")]
pub mod keys;
#[cfg(feature = "team")]
pub mod late;
pub mod memory;
#[cfg(feature = "team")]
pub mod providers;
#[cfg(feature = "team")]
pub mod routines;
#[cfg(feature = "team")]
pub mod services;
#[cfg(feature = "team")]
pub mod store;
#[cfg(feature = "team")]
pub mod talk;
#[cfg(feature = "team")]
pub mod team;

/// Called from an engine's thread after it sends an update, so a window can redraw or a server
/// can tell its clients.
#[cfg(feature = "team")]
pub type Wake = std::sync::Arc<dyn Fn() + Send + Sync>;
