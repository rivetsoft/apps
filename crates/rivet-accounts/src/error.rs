//! Why signing in didn't work, so an app can act on it without reading the words, which are in
//! English here and in the person's language elsewhere.

/// What went wrong. New kinds may come, so ask [`ErrorKind::needs_sign_in`] or
/// [`ErrorKind::about_sign_in`] rather than matching every kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ErrorKind {
    /// The provider signed the account out.
    SignedOut,
    /// No token or password is kept for the account on this computer.
    NotSignedIn,
    /// The provider or the server turned the sign-in down.
    Refused,
    /// Anything else, such as the server being out of reach or busy.
    Other,
}

impl ErrorKind {
    /// Only signing in again can fix it.
    pub fn needs_sign_in(self) -> bool {
        matches!(self, ErrorKind::SignedOut | ErrorKind::NotSignedIn)
    }

    /// It's about the sign-in at all, rather than the server being out of reach: what
    /// `needs_sign_in` says, or a sign-in turned down.
    pub fn about_sign_in(self) -> bool {
        self.needs_sign_in() || self == ErrorKind::Refused
    }
}

/// An error with its kind. The message is for the person. `?` makes it a plain `String` where
/// the kind doesn't matter, and a `String` an error of kind `Other`.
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

impl std::error::Error for Error {}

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_message_is_never_about_signing_in() {
        let e: Error = "The server didn't answer.".to_string().into();
        assert_eq!(e.kind, ErrorKind::Other);
        assert!(!e.kind.about_sign_in());
        assert!(ErrorKind::Refused.about_sign_in() && !ErrorKind::Refused.needs_sign_in());
        assert!(ErrorKind::SignedOut.needs_sign_in() && ErrorKind::NotSignedIn.needs_sign_in());
    }
}
