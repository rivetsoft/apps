//! A token the caller hands over. It is not cloned, not shown, and zeroed on drop.
//! The session never keeps one.

use std::fmt;

/// A token for one hand-off to the engine process. There is no way to read it back out.
pub struct Token {
    bytes: Vec<u8>,
}

impl Token {
    pub fn new(value: impl Into<String>) -> Self {
        Self { bytes: value.into().into_bytes() }
    }

    pub(crate) fn as_str(&self) -> &str {
        std::str::from_utf8(&self.bytes).unwrap_or("")
    }
}

impl Drop for Token {
    fn drop(&mut self) {
        self.bytes.fill(0);
    }
}

impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Token([redacted])")
    }
}
