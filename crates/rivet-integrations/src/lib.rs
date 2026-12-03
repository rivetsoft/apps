//! Integrations: what a Rivet can reach outside Riveting, with no user interface.
//!
//! - [`catalog`]: the library, every integration Riveting offers, from one file.
//! - [`record`]: the integrations file (`key=value` lines), who each one is for, and whether a
//!   change asks first. No secret is ever in it.
//! - [`secrets`]: each integration's token, in the keyring and nowhere else.
//! - [`signin`]: signing in to an MCP server in the browser, the way MCP's authorization spec
//!   asks, and keeping the sign-in fresh.
//! - [`remote`]: an MCP server at an address, reached through `curl` with the token on curl's
//!   standard input, never on a command line.
//! - [`serve`]: the tool server a Rivet's provider starts (`riveting integration-mcp`). It lists
//!   the tools of every integration the Rivet has, fetches each token itself when a call needs
//!   it, asks the person before a change, and takes the tokens out of what comes back. The
//!   provider never holds a token, so neither does the Rivet.
//! - [`onepassword`]: 1Password through its `op` command: a key read from a reference
//!   (`op://Rivets/Stripe/credential`) when a call needs it, and the 1Password integration's own
//!   tools, which work with references so no Rivet sees a value.
//! - [`account`]: services reached through an account signed in with Rivetsoft's own OAuth app
//!   (`rivet-accounts`), starting with Google Calendar, read only.
//! - [`ask`]: how that server asks the window, over a socket only the person's own programs can
//!   open.

pub mod account;
pub mod ask;
pub mod catalog;
pub mod onepassword;
pub mod record;
pub mod remote;
pub mod secrets;
pub mod serve;
pub mod signin;

pub use record::{Changes, Integration, Who};
pub use secrets::Secrets;

/// The tool server's name, which the providers put in front of its tools
/// (`mcp__integrations__github__list_issues`).
pub const NAME: &str = "integrations";
