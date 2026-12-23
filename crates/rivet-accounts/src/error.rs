//! Why signing in didn't work, so an app can act on it without reading the words.

/// What went wrong.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ErrorKind {
    /// The provider signed the account out: only signing in again helps.
    SignedOut,
    /// No sign-in token is kept for it on this computer.
    NotSignedIn,
    /// The provider answered the sign-in with an error.
    Refused,
    /// Anything else, such as the provider being out of reach.
    #[default]
    Other,
}

/// An error with its kind. The message is for the person; it becomes a plain `String` with `?`
/// wherever the kind doesn't matter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    pub kind: ErrorKind,
    pub message: String,
}

impl Error {
    pub fn new(kind: ErrorKind, message: impl Into<String>) -> Error {
        Error { kind, message: message.into() }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl From<String> for Error {
    fn from(message: String) -> Error {
        Error::new(ErrorKind::Other, message)
    }
}

impl From<&str> for Error {
    fn from(message: &str) -> Error {
        Error::new(ErrorKind::Other, message)
    }
}

impl From<Error> for String {
    fn from(e: Error) -> String {
        e.message
    }
}

impl PartialEq<&str> for Error {
    fn eq(&self, message: &&str) -> bool {
        self.message == *message
    }
}
