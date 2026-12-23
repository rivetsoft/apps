//! How an app's sync with Burrow Bubble is going, as one small struct every app's sync code fills
//! in, and the words for it. The `ui` feature draws it as the cloud icon on an app's status bar
//! and its popover; the words are here, so an app without a window says the same.

use rivet_i18n::t;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

/// The sentence every app uses when the server can't be reached, in English, as errors carry it
/// ([unreachable] looks for it). Show [unreachable_text] instead.
pub const UNREACHABLE: &str = "Burrow Bubble can't be reached.";

/// [UNREACHABLE] in the person's language, to show.
pub fn unreachable_text() -> &'static str {
    t!("unreachable")
}

/// Where a sync stands. When more than one is true, the first in this order that applies shows:
/// off, syncing, offline, problem, waiting, synced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Synced,
    Syncing,
    /// Changes made here haven't been sent yet.
    Waiting,
    /// The server can't be reached.
    Offline,
    /// The last pass failed, or a conflict copy was made.
    Problem,
    /// This computer is paired and the app syncs, but not this (a vault whose switch is off).
    Off,
}

impl State {
    pub const ALL: [State; 6] = [State::Synced, State::Syncing, State::Waiting, State::Offline, State::Problem, State::Off];

    /// The name the screenshot hook takes (`BURROW_BUBBLE_STATUS`).
    pub fn name(self) -> &'static str {
        match self {
            State::Synced => "synced",
            State::Syncing => "syncing",
            State::Waiting => "waiting",
            State::Offline => "offline",
            State::Problem => "problem",
            State::Off => "off",
        }
    }
}

/// How a line of the popover reads: plain, a problem to fix, or the system's own words after
/// a plain sentence, smaller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Plain,
    Problem,
    Detail,
}

/// A file changed here and on another device, with both versions kept for the person to
/// choose from.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Conflict {
    /// What changed, by the name the app lists it under.
    pub name: String,
    /// Whose version was set aside and when, for the row's tooltip.
    pub detail: String,
    /// Where the copy is, when the app can resolve it; None shows no Resolve button.
    pub path: Option<PathBuf>,
}

/// What an app knows about its sync. An empty `server` means this computer isn't paired, and
/// nothing shows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Status {
    /// The paired server's address.
    pub server: String,
    /// This computer's name on the server.
    pub device: String,
    /// Whether this syncs: false shows the Off state.
    pub on: bool,
    /// What to turn sync on for when it's off, as the middle of a sentence: "this vault".
    pub what: String,
    /// When the pass under way started.
    pub syncing: Option<SystemTime>,
    /// When the last pass that worked finished.
    pub synced: Option<SystemTime>,
    /// Changes made here and not sent yet.
    pub waiting: usize,
    /// The last pass's error, as the sync code said it.
    pub error: Option<String>,
    pub conflicts: Vec<Conflict>,
    /// How many of the conflicts the app can settle with nothing lost; Resolve All shows when
    /// there are any.
    pub obvious: usize,
    /// A made-up status for screenshots, whose popover `BURROW_BUBBLE_POPOVER=1` opens.
    pub sample: bool,
}

/// A pass shows as syncing only once it has run this long, so a quick check every few seconds
/// doesn't make the icon flicker.
pub const SHOW_SYNCING_AFTER: Duration = Duration::from_millis(700);

/// Whether an error is the server being out of reach rather than something to fix.
pub fn unreachable(error: &str) -> bool {
    error.starts_with("The server can't be reached") || error.starts_with("Burrow Bubble isn't reachable") || error.starts_with(UNREACHABLE)
}

/// How long ago, in words: "just now", "2 minutes ago", "yesterday".
pub fn ago(at: SystemTime, now: SystemTime) -> String {
    let s = now.duration_since(at).map_or(0, |d| d.as_secs());
    match s {
        0..60 => t!("ago-now").into(),
        60..120 => t!("ago-minute").into(),
        120..3600 => t!("ago-minutes", count = s / 60),
        3600..7200 => t!("ago-hour").into(),
        7200..86400 => t!("ago-hours", count = s / 3600),
        86400..172800 => t!("ago-yesterday").into(),
        _ => t!("ago-days", count = s / 86400),
    }
}

impl Status {
    /// The paired server's address and this computer's name, read from the saved connection
    /// without the keyring, so a window can ask often.
    pub fn paired() -> Option<(String, String)> {
        let text = std::fs::read_to_string(crate::file()).ok()?;
        let get = |k: &str| text.lines().find_map(|l| l.strip_prefix(k)?.strip_prefix('=')).map(str::to_string);
        Some((get("url")?, get("name").unwrap_or_default()))
    }

    /// A status for this computer's pairing, or None when it isn't paired.
    pub fn for_pairing(on: bool) -> Option<Status> {
        let (server, device) = Status::paired()?;
        Some(Status { server, device, on, ..Status::default() })
    }

    /// Fills in the last pass, when it ended and what it said, and when one last worked.
    pub fn with_pass(mut self, last: Option<&(SystemTime, Result<String, String>)>, synced: Option<SystemTime>) -> Status {
        self.synced = synced;
        if let Some((at, r)) = last {
            match r {
                Ok(_) => self.synced = Some(self.synced.map_or(*at, |s| s.max(*at))),
                Err(e) => self.error = Some(e.clone()),
            }
        }
        self
    }

    /// For screenshots: `BURROW_BUBBLE_STATUS` names a state (or `conflict`, a problem with a
    /// conflict copy). None when it isn't set.
    pub fn sample(what: &str) -> Option<Status> {
        let v = std::env::var("BURROW_BUBBLE_STATUS").ok()?;
        Some(Status::sample_of(&v, what))
    }

    pub fn sample_of(state: &str, what: &str) -> Status {
        let now = SystemTime::now();
        let mut s = Status { server: "https://cloud.example.org".into(), device: "Latitude".into(), on: true, what: what.into(), synced: Some(now - Duration::from_secs(150)), sample: true, ..Status::default() };
        match state {
            "syncing" => s.syncing = Some(now - Duration::from_secs(2)),
            "waiting" => s.waiting = 3,
            "offline" => {
                s.waiting = 2;
                s.synced = Some(now - Duration::from_secs(25 * 60 + 30));
                s.error = Some("The server can't be reached: Could not resolve host: cloud.example.org".into());
            }
            "problem" => s.error = Some("This computer isn't paired with the server any more. Pair it again.".into()),
            "conflict" => s.conflicts = vec![Conflict { name: "Q1 goals".into(), detail: "Latitude's version from Dec 1 was set aside.".into(), path: Some(PathBuf::from("Plans/Q1 goals (conflict, Latitude, 2026-12-01).md")) }],
            "off" => s.on = false,
            _ => {}
        }
        s
    }

    /// Where it stands, or None when nothing should show (this computer isn't paired).
    pub fn state(&self) -> Option<State> {
        self.state_at(SystemTime::now())
    }

    pub fn state_at(&self, now: SystemTime) -> Option<State> {
        if self.server.is_empty() {
            return None;
        }
        Some(if !self.on {
            State::Off
        } else if self.syncing.is_some_and(|t| now.duration_since(t).unwrap_or_default() >= SHOW_SYNCING_AFTER) {
            State::Syncing
        } else if self.error.as_deref().is_some_and(unreachable) {
            State::Offline
        } else if self.error.is_some() || !self.conflicts.is_empty() {
            State::Problem
        } else if self.waiting > 0 {
            State::Waiting
        } else {
            State::Synced
        })
    }

    /// The popover's heading.
    pub fn headline(&self, state: State) -> String {
        match state {
            State::Synced => t!("headline-synced").into(),
            State::Syncing => t!("headline-syncing").into(),
            State::Waiting => t!("headline-waiting", count = self.waiting),
            State::Offline => t!("headline-offline").into(),
            State::Problem if self.error.is_none() => t!("headline-conflicts", count = self.conflicts.len()),
            State::Problem => t!("headline-problem").into(),
            State::Off => t!("headline-off").into(),
        }
    }

    /// The icon's tooltip: the headline, and when it last synced.
    pub fn tooltip(&self, state: State, now: SystemTime) -> String {
        match (state, self.synced) {
            (State::Synced, Some(_)) => self.last(now),
            (State::Off | State::Syncing, _) | (_, None) => self.headline(state),
            (_, Some(_)) => t!("tooltip", headline = self.headline(state), last = self.last(now)),
        }
    }

    /// When the last pass that worked was.
    pub fn last(&self, now: SystemTime) -> String {
        match self.synced {
            Some(at) => t!("last-synced", ago = ago(at, now)),
            None => t!("last-never").into(),
        }
    }

    /// The popover's lines under the heading, each with how it reads.
    pub fn lines(&self, state: State, now: SystemTime) -> Vec<(String, Tone)> {
        let mut out = Vec::new();
        if state == State::Off {
            let line = if self.what.is_empty() { t!("off-line").into() } else { t!("off-line-for", what = self.what.as_str()) };
            out.push((line, Tone::Plain));
            return out;
        }
        out.push((self.last(now), Tone::Plain));
        if state == State::Offline {
            out.push((t!("offline-line").into(), Tone::Plain));
        } else if let Some(e) = &self.error {
            out.push((e.clone(), Tone::Problem));
        }
        if let Some(d) = self.detail() {
            out.push((d.to_string(), Tone::Detail));
        }
        if self.waiting > 0 && state != State::Waiting {
            out.push((t!("waiting-line", count = self.waiting), Tone::Plain));
        }
        if !self.conflicts.is_empty() {
            out.push((t!("conflicts-line").into(), Tone::Plain));
        }
        out
    }

    /// The server's address as shown: without https://.
    pub fn server_shown(&self) -> &str {
        self.server.strip_prefix("https://").unwrap_or(&self.server)
    }

    /// For an unreachable server, the system's own words after the plain sentence (curl's), for
    /// the popover's weaker line.
    pub fn detail(&self) -> Option<&str> {
        let e = self.error.as_deref()?;
        if !unreachable(e) {
            return None;
        }
        e.split_once(": ").map(|(_, d)| d)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(secs: u64) -> (SystemTime, SystemTime) {
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
        (now - Duration::from_secs(secs), now)
    }

    #[test]
    fn every_language_has_the_words() {
        assert_eq!(crate::I18N.problems(), Vec::<String>::new());
    }

    #[test]
    fn time_reads_as_words() {
        let say = |s| {
            let (a, n) = at(s);
            ago(a, n)
        };
        assert_eq!(say(5), "just now");
        assert_eq!(say(65), "a minute ago");
        assert_eq!(say(150), "2 minutes ago");
        assert_eq!(say(3700), "an hour ago");
        assert_eq!(say(3 * 3600), "3 hours ago");
        assert_eq!(say(90_000), "yesterday");
        assert_eq!(say(4 * 86_400), "4 days ago");
        let (a, n) = at(30);
        assert_eq!(ago(n, a), "just now", "a clock that went back reads as now");
    }

    #[test]
    fn nothing_shows_until_paired() {
        assert_eq!(Status::default().state(), None);
        assert_eq!(Status { server: "https://c".into(), ..Status::default() }.state(), Some(State::Off));
    }

    #[test]
    fn each_state_comes_from_the_status() {
        let n = SystemTime::now();
        let s = |name| Status::sample_of(name, "this vault").state_at(n);
        assert_eq!(s("synced"), Some(State::Synced));
        assert_eq!(s("syncing"), Some(State::Syncing));
        assert_eq!(s("waiting"), Some(State::Waiting));
        assert_eq!(s("offline"), Some(State::Offline));
        assert_eq!(s("problem"), Some(State::Problem));
        assert_eq!(s("conflict"), Some(State::Problem));
        assert_eq!(s("off"), Some(State::Off));
        let quick = Status { syncing: Some(n), ..Status::sample_of("synced", "") };
        assert_eq!(quick.state_at(n), Some(State::Synced), "a pass that just started doesn't show yet");
        for st in State::ALL {
            assert_eq!(Status::sample_of(st.name(), "").state_at(n), Some(st));
        }
    }

    #[test]
    fn the_words_for_each_state() {
        let n = SystemTime::now();
        let words = |name: &str| {
            let s = Status::sample_of(name, "this vault");
            let st = s.state_at(n).unwrap();
            (s.headline(st), s.tooltip(st, n), s.lines(st, n).into_iter().map(|(l, _)| l).collect::<Vec<_>>())
        };
        assert_eq!(words("synced"), ("Synced".into(), "Synced 2 minutes ago.".into(), vec!["Synced 2 minutes ago.".to_string()]));
        assert_eq!(words("syncing").1, "Syncing…");
        assert_eq!(words("waiting").0, "3 changes waiting to send");
        assert_eq!(words("waiting").1, "3 changes waiting to send. Synced 2 minutes ago.");
        let off = words("offline");
        assert_eq!(off.0, "Can't reach Burrow Bubble");
        assert_eq!(off.2, vec!["Synced 25 minutes ago.", "Burrow Bubble can't be reached. Changes made here are sent when it's back.", "Could not resolve host: cloud.example.org", "2 changes waiting to send."]);
        assert_eq!(words("problem").0, "Couldn't sync");
        assert!(words("problem").2.contains(&"This computer isn't paired with the server any more. Pair it again.".to_string()));
        assert_eq!(words("conflict").0, "1 conflict to resolve");
        assert_eq!(words("off"), ("Sync is off".into(), "Sync is off".into(), vec!["Turn it on for this vault in Burrow Bubble Preferences.".to_string()]));
        assert_eq!(Status { waiting: 1, ..Status::sample_of("synced", "") }.headline(State::Waiting), "1 change waiting to send");
        assert_eq!(Status { synced: None, ..Status::sample_of("synced", "") }.last(n), "Not synced yet.");
    }

    #[test]
    fn an_unreachable_server_is_offline_and_keeps_its_detail() {
        let s = Status::sample_of("offline", "");
        assert_eq!(s.detail(), Some("Could not resolve host: cloud.example.org"));
        assert!(unreachable("Burrow Bubble isn't reachable."));
        assert!(!unreachable("The server answered 500."));
        assert_eq!(Status::sample_of("problem", "").detail(), None);
        assert_eq!(s.server_shown(), "cloud.example.org");
    }

    #[test]
    fn a_pass_fills_in_the_status() {
        let (then, now) = at(30);
        let ok = Status::default().with_pass(Some(&(then, Ok("Up to date.".into()))), None);
        assert_eq!((ok.synced, ok.error), (Some(then), None));
        let failed = Status::default().with_pass(Some(&(now, Err("The server answered 500.".into()))), Some(then));
        assert_eq!((failed.synced, failed.error.as_deref()), (Some(then), Some("The server answered 500.")));
    }
}
