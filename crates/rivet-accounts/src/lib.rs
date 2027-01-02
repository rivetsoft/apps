//! Online accounts with no interface, shared by the Rivet apps that reach servers: signing in to
//! Google and Microsoft in the browser (`oauth`), as Rivet's app or the person's own (`clients`),
//! the sign-ins one app makes and another can use (`signins`), accounts with an app password
//! (`passwords`), every account as one list that any app or the Online Accounts page changes (`store`),
//! the providers known by name (`hosts`), requests over HTTP through curl (`http`), and just
//! enough XML for WebDAV's answers (`xml`, for CalDAV and CardDAV). Rivet Calendar, Rivet Mail,
//! Rivet Contacts and Riveting use it; passwords and tokens are kept in the desktop's keyring
//! through `rivet-xdg`. Contacts adds its scopes to a sign-in those two already made
//! (`Service::incremental`), rather than signing in a second time.
//!
//! With the `ui` feature, the account setup every app shows and the Online Accounts page Rivet Manager
//! and Rivet Shell show (`ui`), drawn with `rivet-look`.

#![forbid(unsafe_code)]

pub mod clients;
pub mod error;
pub mod hosts;
pub mod http;
pub mod net;
pub mod oauth;
pub mod passwords;
pub mod signins;
pub mod store;
#[cfg(feature = "ui")]
pub mod ui;

// The words of the accounts interface; the rest of the crate has none of its own yet.
#[cfg(feature = "ui")]
rivet_i18n::catalog!("rivet-accounts");
pub mod verify;
pub mod xml;

pub use error::{Error, ErrorKind};
pub use oauth::{Audience, Client, Provider, Service, Tokens};
pub use signins::SignIn;

/// The docs page on connecting accounts, linked from the setup and the Online Accounts page.
pub const DOCS: &str = "https://rivetsoft.org/docs/accounts/";

/// Where the docs page says how to make your own app for a provider.
pub fn own_app_docs(p: oauth::Provider) -> String {
    format!("{DOCS}#make-your-own-{}-app", p.name().to_lowercase())
}

/// The folder the shared accounts are in: `RIVET_ACCOUNTS_DIR` when set (tests), else
/// `~/.config/rivet-accounts`.
pub fn dir() -> std::path::PathBuf {
    match std::env::var_os("RIVET_ACCOUNTS_DIR") {
        Some(d) => std::path::PathBuf::from(d),
        None => rivet_xdg::places::config_home().join("rivet-accounts"),
    }
}

/// Write a file whole, so a reader never sees half of it.
pub(crate) fn write_atomic(path: &std::path::Path, text: &str) -> std::io::Result<()> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = path.with_extension("new");
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, path)
}
