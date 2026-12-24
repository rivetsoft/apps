//! Plugins for the Rivet apps (docs/extensions.md). A plugin is a folder with a `plugin.conf`:
//! the same file Rivet Shell's plugins have, with more keys for the apps. What it adds to an app
//! is declared there ([manifest]): commands for Quick Actions, panels, Notes templates, Edit
//! formatters and Files actions. Templates and formatters that run a filter program need nothing
//! more; the rest are answered by the plugin's own program, kept running and spoken to in
//! JSON-RPC 2.0, one message per line, over its standard input and output ([rpc]).
//!
//! An app holds one [Host]: the plugins with something for it, which of them are on (one switch
//! per plugin, shared by every app, kept by [state]), and the calls it makes, each a [Ticket] it
//! checks once a frame, so a frame never waits on a plugin.

rivet_i18n::catalog!("rivet-ext");

pub mod filter;
pub mod host;
pub mod manifest;
pub mod places;
pub mod rpc;
pub mod sandbox;
pub mod state;
pub mod store;
#[cfg(feature = "ui")]
pub mod ui;

pub use host::{Context, Host, Outcome, Plugin, Request, Row};
pub use manifest::{Manifest, Permission};
pub use places::Included;
/// The API's messages, versions and capabilities (docs/extensions-api.md), shared with plugins.
pub use rivet_ext_protocol as protocol;
pub use rpc::Ticket;

/// The newest version of the plugin API this crate speaks: `api=` in a `plugin.conf`, and `api`
/// in `initialize`. A plugin that asks for a newer one is listed with what it needs, and not run.
/// It speaks every one back to [protocol::API_MIN].
pub const API: u32 = protocol::API;

#[cfg(test)]
mod tests {
    #[test]
    fn catalog() {
        assert_eq!(crate::I18N.problems(), Vec::<String>::new());
    }
}
