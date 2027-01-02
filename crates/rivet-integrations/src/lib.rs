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
//! - [`activepieces`]: Activepieces Community on the person's Burrow Bubble server, its apps
//!   reached through its MCP server.
//! - [`account`]: services reached through an account signed in with Rivetsoft's own OAuth app
//!   (`rivet-accounts`), starting with Google Calendar, read only.
//! - [`api`]: any web API at an address, through one `request` tool held to that address,
//!   with the person's key in the header they named.
//! - [`local`]: an MCP server Riveting starts as a command on this computer, or in the Rivet's
//!   computer when it has one, with the values it needs in its environment.
//! - [`ask`]: how that server asks the window, over a socket only the person's own programs can
//!   open.

#![forbid(unsafe_code)]

pub mod account;
pub mod activepieces;
pub mod api;
pub mod ask;
pub mod catalog;
pub mod composio;
pub mod local;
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

/// What a Rivet is told about its integrations, after who it is.
pub fn system_line(list: &[Integration], rivet: &str) -> String {
    let names: Vec<&str> = list.iter().filter(|i| i.for_rivet(rivet) && i.served()).map(|i| i.name.as_str()).collect();
    let mut out = String::new();
    if !names.is_empty() {
        out.push_str(&format!("\nYou can use these integrations through their tools: {}. Use them when a task needs them. A tool that changes something can wait for the person to allow it, so say what you are about to change before you do.", names.join(", ")));
    }
    if list.iter().any(|i| i.source == crate::composio::SOURCE && i.for_rivet(rivet) && i.served()) {
        out.push_str("\nWith Composio, an app that isn't connected yet gives you a link to connect it: give the person that link, and carry on once they say it's connected.");
    }
    if list.iter().any(|i| i.source == crate::activepieces::SOURCE && i.for_rivet(rivet) && i.served()) {
        out.push_str("\nWith Activepieces, the person connects each app in Activepieces itself. When an app you need isn't connected, tell them which one to connect there, and carry on once they say it is.");
    }
    if list.iter().any(|i| i.source == onepassword::SOURCE && i.for_rivet(rivet)) {
        out.push_str("\nWith 1Password you work with op:// references, never values: list_items shows them, and run_with_secrets gives a command on your computer the values without you seeing them.");
    }
    out.push_str("\nWhen a task needs a service you can't reach, ask the person to add it as an integration: end your reply with a block like this, which they see as a card with Add Integration and Not Now.\n```integration\nname: Linear\naddress: https://mcp.linear.app/mcp\nkind: sign-in\nwhy: To read the issues on the launch board.\n```\n\"address\" is the service's MCP server and can be left out for a well-known service. \"kind\" is key, sign-in or none. Only the person adds it, by clicking Add Integration. Never ask for a key, token or password in the chat or put one in the block: the card has the only field for it.");
    out
}
