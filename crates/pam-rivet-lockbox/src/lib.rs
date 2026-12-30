//! pam_rivet_lockbox.so: the login password, handed to Rivet Lockbox. It does no cryptography
//! and speaks no D-Bus: it keeps the password between PAM's authenticate and open-session
//! steps, then runs `rivet-lockbox login` as the person with the password on a pipe, and on a
//! password change runs `rivet-lockbox rewrap` with the old and new ones. Everything heavy
//! happens in that program, as the person, outside the PAM stack. docs/keyring.md has the
//! whole flow.
//!
//! It fails open: every entry point returns PAM_IGNORE, whatever happens, so it never stops a
//! login or a password change, and it never logs or prints a password. Lines for the PAM file:
//!
//! ```text
//! -auth      optional  pam_rivet_lockbox.so
//! -session   optional  pam_rivet_lockbox.so
//! -password  optional  pam_rivet_lockbox.so
//! ```
//!
//! `helper=PATH` names the program; without it, `/usr/bin/rivet-lockbox` or else
//! `/usr/local/bin/rivet-lockbox`, whichever is installed.
//!
//! Linux-PAM only: elsewhere this builds to nothing.

#[cfg(target_os = "linux")]
mod linux;
