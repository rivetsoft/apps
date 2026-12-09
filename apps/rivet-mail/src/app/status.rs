//! The status bar along the bottom of the window: what Mail is doing, what went wrong and how to
//! fix it, a line each with the account it's about. It stays empty while there's nothing to say.
//! The bar and its timings are `rivet_look::status`, shared with Calendar.

use eframe::egui;
use rivet_look::status::{Line, Mark};
use rivet_mailbox::account::Auth;

use super::prefs::Page;
use super::{MailApp, Step};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Level {
    /// Under way: shown with a spinner until it ends.
    Working,
    /// Finished: goes after a few seconds.
    Done,
    /// Went wrong: stays until it's fixed, replaced or dismissed.
    Problem,
}

/// The button that fixes a problem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fix {
    None,
    /// Sign in at Google or Microsoft again.
    SignIn,
    /// Enter the account's password again, in Preferences.
    Password,
    /// Check the account again now.
    Retry,
    /// Take back the message waiting to be sent.
    Undo,
    /// Open the draft just saved.
    OpenDraft,
    /// Take back the newest change to many conversations.
    UndoBatch,
    /// Do again the part of the newest change to many conversations that failed.
    TryAgain,
}

impl Fix {
    /// The button's words.
    fn label(self) -> &'static str {
        match self {
            Fix::None => "",
            Fix::SignIn => "Sign In Again",
            Fix::Password => "Enter Password",
            Fix::Retry => "Retry",
            Fix::Undo | Fix::UndoBatch => rivet_look::status::UNDO,
            Fix::OpenDraft => "Open Draft",
            Fix::TryAgain => "Try Again",
        }
    }

    /// The fix of a line, from its button: Undo on a line about an account takes back a message
    /// waiting to be sent, and on one about no account a change to many conversations.
    pub(super) fn of(line: &Line) -> Fix {
        [Fix::SignIn, Fix::Password, Fix::Retry, Fix::OpenDraft, Fix::TryAgain].into_iter().find(|f| f.label() == line.fix).unwrap_or(if line.fix != rivet_look::status::UNDO {
            Fix::None
        } else if line.who.is_empty() {
            Fix::UndoBatch
        } else {
            Fix::Undo
        })
    }
}

/// The line of a message waiting out Undo is kept apart from the account's other line, so a
/// check for mail meanwhile leaves its Undo there: it's about the account, with a space after it.
pub(super) fn sending_key(who: &str) -> String {
    format!("{who} ")
}

/// Whether an account's problem is its sign-in being turned down or missing, rather than the
/// server being out of reach: the words rivet-accounts and rivet-mailbox use for those.
pub(super) fn sign_in_problem(problem: &str) -> bool {
    ["didn't sign in", "signed this account out", "isn't signed in", "when signing in", "didn't take the sign-in", "isn't in the keyring"].iter().any(|w| problem.contains(w))
}

fn minutes(n: u32) -> String {
    if n == 1 { "a minute".into() } else { format!("{n} minutes") }
}

impl MailApp {
    /// Put a line in the status bar, in place of the one about the same account.
    pub(super) fn say(&mut self, who: &str, level: Level, text: impl Into<String>, detail: impl Into<String>, fix: Fix) {
        let mark = match level {
            Level::Working => Mark::Working,
            Level::Done => Mark::Done,
            Level::Problem => Mark::Problem,
        };
        let who = if fix == Fix::Undo { sending_key(who) } else { who.to_string() };
        let line = Line { who, mark, text: text.into(), detail: detail.into(), fix: fix.label().into() };
        self.lines.say(&self.ctx, line);
    }

    /// Take down the line saying what's under way for an account, once it has ended.
    pub(super) fn done_working(&mut self, who: &str) {
        self.lines.done_working(who);
    }

    /// Take down an account's line unless it says something finished.
    pub(super) fn clear_unless_done(&mut self, who: &str) {
        if self.lines.lines().any(|l| l.who == who && l.mark != Mark::Done) {
            self.lines.clear(who);
        }
    }

    /// An account's check or change that failed: a sign-in turned down gets Sign In Again (or
    /// the password asked for again); anything else says `otherwise` and offers Retry.
    pub(super) fn account_problem(&mut self, i: usize, problem: &str, otherwise: String) {
        let Some(a) = self.accounts.get(i) else { return };
        let who = a.email.clone();
        let (text, fix) = match &a.auth {
            Auth::SignIn(p) if sign_in_problem(problem) => (format!("{} didn't accept Mail's sign-in. Sign in again to keep getting mail.", p.name()), Fix::SignIn),
            Auth::Password(_) if sign_in_problem(problem) => ("Mail couldn't sign in with this account's password. Enter it again to keep getting mail.".to_string(), Fix::Password),
            _ => (otherwise, Fix::Retry),
        };
        self.say(&who, Level::Problem, text, problem, fix);
    }

    /// The line for a check for new mail that failed.
    pub(super) fn sync_problem(&mut self, i: usize, problem: &str) {
        let otherwise = format!("Mail couldn't check for new mail. It tries again in {}.", minutes(self.s.check_minutes));
        self.account_problem(i, problem, otherwise);
    }

    /// The line for parts of a check that failed while the rest came down.
    pub(super) fn partly_synced(&mut self, i: usize, problems: &[String]) {
        let Some(a) = self.accounts.get(i) else { return };
        let who = a.email.clone();
        let text = format!("Some of the mail didn't sync. Mail tries again in {}.", minutes(self.s.check_minutes));
        self.say(&who, Level::Problem, text, problems.join("; "), Fix::Retry);
    }

    /// Sign in to an account's provider again, in the add-account window.
    pub(super) fn sign_in_again(&mut self, i: usize) {
        let Some(a) = self.accounts.get(i).cloned() else { return };
        let Some(p) = a.provider() else { return };
        let mut st = super::Setup::new();
        st.step = Step::SignIn(p);
        st.name = a.name.clone();
        st.email = a.email.clone();
        st.again = Some(a);
        self.setup = Some(st);
    }

    /// Checks: RIVET_MAIL_STATUS=signin,connection,working,sending,sent fills the status bar with those
    /// lines, made as a live session would make them.
    pub(super) fn sample_status(&mut self, which: &str) {
        for w in which.split(',') {
            match w.trim() {
                "signin" => self.sync_problem(1, "Microsoft didn't sign in: Unauthorized"),
                "connection" => self.sync_problem(0, "imap.example.com: connection timed out"),
                "working" => {
                    let who = self.accounts[0].email.clone();
                    self.say(&who, Level::Working, "Checking Inbox…", "", Fix::None);
                }
                "sending" => {
                    let who = self.accounts[0].email.clone();
                    self.say(&who, Level::Working, "Sending to Sam Lee in 4 seconds.", "", Fix::Undo);
                }
                "sent" => {
                    let who = self.accounts[0].email.clone();
                    self.say(&who, Level::Done, "Message sent.", "", Fix::None);
                }
                _ => {}
            }
        }
    }

    pub(super) fn status_bar(&mut self, ui: &mut egui::Ui) {
        let Some(line) = self.lines.panel(ui, "mail-status") else { return };
        if self.sort.toast.as_ref().is_some_and(|t| t.name == line.who) {
            return self.unsubscribe_fix(&line.fix);
        }
        let who = line.who.trim();
        let i = self.accounts.iter().position(|a| a.email == who);
        match (Fix::of(&line), i) {
            (Fix::SignIn, Some(i)) => self.sign_in_again(i),
            (Fix::Password, Some(i)) => {
                self.open_prefs(Page::Accounts);
                if let Some(p) = self.prefs.as_mut() {
                    p.acct = i;
                }
            }
            (Fix::Retry, Some(i)) => self.sync(i),
            (Fix::Undo, _) => self.undo_send(who),
            (Fix::OpenDraft, _) => self.open_left_draft(),
            (Fix::UndoBatch, _) => self.undo_batch(),
            (Fix::TryAgain, _) => self.try_again(),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sign_in_problems_are_told_apart() {
        for p in [
            "Google didn't sign in: Unauthorized",
            "Microsoft signed this account out: remove it and add it again.",
            "It isn't signed in: sign in again in the account's settings.",
            "Google answered 401 when signing in.",
            "The server didn't take the sign-in: NO [AUTHENTICATIONFAILED] Invalid credentials",
            "Its password isn't in the keyring: enter it again in the account's settings.",
        ] {
            assert!(sign_in_problem(p), "{p}");
        }
        for p in ["imap.example.com: connection timed out", "imap.example.com turned the connection away: BYE"] {
            assert!(!sign_in_problem(p), "{p}");
        }
    }

    #[test]
    fn a_lines_button_gives_its_fix_back() {
        for f in [Fix::None, Fix::SignIn, Fix::Password, Fix::Retry, Fix::OpenDraft, Fix::TryAgain] {
            assert_eq!(Fix::of(&Line { fix: f.label().into(), ..Line::done("") }), f);
        }
        assert_eq!(Fix::of(&Line::undo("Archived 4 conversations.")), Fix::UndoBatch);
        assert_eq!(Fix::of(&Line::undo("Sending to Sam Lee in 4 seconds.").about(sending_key("rivet@example.com"))), Fix::Undo);
    }
}
