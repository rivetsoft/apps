//! Online accounts with no interface, shared by the Rivet apps that reach servers: signing in to
//! Google and Microsoft in the browser (`oauth`), the sign-ins one app makes and another can use
//! (`signins`), and requests over HTTP through curl (`http`). Rivet Calendar and Rivet Mail use
//! it; passwords and tokens are kept in the desktop's keyring through `rivet-xdg`.

pub mod http;
pub mod oauth;
pub mod signins;

pub use oauth::{Client, Provider, Service, Tokens};
pub use signins::SignIn;
