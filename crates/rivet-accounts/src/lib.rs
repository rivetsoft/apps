//! Online accounts with no interface, shared by the Rivet apps that reach servers: signing in to
//! Google and Microsoft in the browser (`oauth`), the sign-ins one app makes and another can use
//! (`signins`), requests over HTTP through curl (`http`), and just enough XML for WebDAV's
//! answers (`xml`, for CalDAV and CardDAV). Rivet Calendar, Rivet Mail and Rivet
//! Contacts use it; passwords and tokens are kept in the desktop's keyring through `rivet-xdg`.
//! Contacts adds its scopes to a sign-in those two already made (`Service::incremental`), rather
//! than signing in a second time.

pub mod http;
pub mod net;
pub mod oauth;
pub mod signins;
pub mod xml;

pub use oauth::{Client, Provider, Service, Tokens};
pub use signins::SignIn;
