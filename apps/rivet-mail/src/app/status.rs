//! The status bar along the bottom of the window: what Mail is doing, what went wrong and how to
//! fix it, a line each with the account it's about. It stays empty while there's nothing to say.
//! The bar itself is `rivet_look::status`, shared with Calendar.

use eframe::egui;
use rivet_mailbox::account::Auth;

use super::prefs::Page;
use super::{MailApp, Step};

/// How long a line saying something finished stays up, in seconds.
const DONE_FOR: f64 = 6.0;
/// How long a finished change to many conversations can be undone, in seconds.
const UNDO_FOR: f64 = 10.0;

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

#[derive(Clone, Debug)]
pub(super) struct Notice {
    /// The account's address, or empty when it isn't about one.
    pub who: String,
    pub level: Level,
    pub text: String,
    /// The server's or the system's own words, shown after the plain sentence.
    pub detail: String,
    pub fix: Fix,
    /// When it was said, on the window's clock.
    pub at: f64,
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
        // A message waiting out Undo keeps its line until it goes.
        self.notices.retain(|n| n.who != who || (n.fix == Fix::Undo && fix != Fix::Undo));
        self.notices.push(Notice { who: who.to_string(), level, text: text.into(), detail: detail.into(), fix, at: self.clock });
    }

    /// Take down the line saying what's under way for an account, once it has ended.
    pub(super) fn done_working(&mut self, who: &str) {
        self.notices.retain(|n| n.who != who || n.level != Level::Working);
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
        let ctx = ui.ctx().clone();
        let now = self.clock;
        if !self.checking {
            let lasts = |n: &Notice| if n.fix == Fix::UndoBatch { UNDO_FOR } else { DONE_FOR };
            self.notices.retain(|n| n.level != Level::Done || now - n.at < lasts(n));
            if let Some(left) = self.notices.iter().filter(|n| n.level == Level::Done).map(|n| lasts(n) - (now - n.at)).reduce(f64::min) {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(left.max(0.05)));
            }
        }
        let notices = self.notices.clone();
        let lines: Vec<rivet_look::status::Line> = notices
            .iter()
            .map(|n| rivet_look::status::Line {
                who: n.who.clone(),
                mark: match n.level {
                    Level::Working => rivet_look::status::Mark::Working,
                    Level::Done => rivet_look::status::Mark::Done,
                    Level::Problem => rivet_look::status::Mark::Problem,
                },
                text: n.text.clone(),
                detail: n.detail.clone(),
                fix: match n.fix {
                    Fix::None => String::new(),
                    Fix::SignIn => "Sign In Again".into(),
                    Fix::Password => "Enter Password".into(),
                    Fix::Retry => "Retry".into(),
                    Fix::Undo => "Undo".into(),
                    Fix::OpenDraft => "Open Draft".into(),
                    Fix::UndoBatch => "Undo".into(),
                    Fix::TryAgain => "Try Again".into(),
                },
            })
            .collect();
        let act = rivet_look::status::panel(ui, "mail-status", &lines).map(|c| match c {
            rivet_look::status::Click::Dismiss(k) => (k, None),
            rivet_look::status::Click::Fix(k) => (k, Some(notices[k].fix)),
        });
        let Some((k, fix)) = act else { return };
        let n = notices[k].clone();
        self.notices.retain(|x| x.who != n.who || x.text != n.text);
        let i = self.accounts.iter().position(|a| a.email == n.who);
        match (fix, i) {
            (Some(Fix::SignIn), Some(i)) => self.sign_in_again(i),
            (Some(Fix::Password), Some(i)) => {
                self.open_prefs(Page::Accounts);
                if let Some(p) = self.prefs.as_mut() {
                    p.acct = i;
                }
            }
            (Some(Fix::Retry), Some(i)) => self.sync(i),
            (Some(Fix::Undo), _) => self.undo_send(&n.who),
            (Some(Fix::OpenDraft), _) => self.open_left_draft(),
            (Some(Fix::UndoBatch), _) => self.undo_batch(),
            (Some(Fix::TryAgain), _) => self.try_again(),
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
}
