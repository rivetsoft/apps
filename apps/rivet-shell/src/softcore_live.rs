//! The Softcore item's popover, read and changed on a thread of its own, since every answer
//! is a run of Softcore's program: the layout of the workspace in view on the focused display,
//! the title bars, the gaps and the focused display.
//!
//! Each thing is changed where Settings already keeps it, so the popover and the Settings
//! window never disagree:
//! - the layout is the workspace's own for this session (`softcore msg action
//!   set-workspace-layout`, `set-workspace-scroll`), as Softcore's keys change it;
//! - the title bars and the gaps are lines of Softcore's settings file, as on the Softcore
//!   page, except the gaps while Window Look (Appearance) is on, which it writes;
//! - the scale, resolution and refresh rate are the Displays page's, in the shell's settings,
//!   and a new resolution goes back by itself unless it is kept, as there.

use rivet_i18n::t;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::config::Settings;
use crate::displays::{Display, Mode};
use crate::sys::Compositor;

/// How long a new resolution waits to be kept.
pub const KEEP_FOR: Duration = Duration::from_secs(15);

/// How the workspace in view places its windows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    /// In columns on a strip that scrolls sideways.
    Columns,
    /// In rows on a strip that scrolls up and down.
    Rows,
    Floating,
}

impl Layout {
    pub const ALL: [Layout; 3] = [Layout::Columns, Layout::Rows, Layout::Floating];

    pub fn label(self) -> &'static str {
        match self {
            Layout::Columns => t!("softcore-live-columns"),
            Layout::Rows => t!("softcore-live-rows"),
            Layout::Floating => t!("softcore-live-floating"),
        }
    }
}

/// The focused display.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Screen {
    pub name: String,
    /// "Dell Inc. AW2725DM".
    pub what: String,
    pub mode: Option<Mode>,
    pub modes: Vec<Mode>,
    pub scale: f32,
    /// Softcore's settings include the shell's, so the Displays page's settings reach it.
    pub settable: bool,
}

impl Screen {
    /// The resolutions it has, largest first.
    pub fn sizes(&self) -> Vec<(u32, u32)> {
        let mut out: Vec<(u32, u32)> = Vec::new();
        for m in &self.modes {
            if !out.contains(&(m.w, m.h)) {
                out.push((m.w, m.h));
            }
        }
        out.sort_by_key(|(w, h)| std::cmp::Reverse((u64::from(*w) * u64::from(*h), *w)));
        out
    }

    /// The refresh rates at a resolution, fastest first.
    pub fn rates(&self, size: (u32, u32)) -> Vec<Mode> {
        let mut out: Vec<Mode> = self.modes.iter().copied().filter(|m| (m.w, m.h) == size).collect();
        out.sort_by_key(|m| std::cmp::Reverse(m.mhz));
        out.dedup();
        out
    }

    /// The mode at another resolution: the rate nearest the one now.
    pub fn at_size(&self, size: (u32, u32)) -> Option<Mode> {
        let mhz = self.mode.map(|m| m.mhz).unwrap_or(60_000);
        self.rates(size).into_iter().min_by_key(|m| m.mhz.abs_diff(mhz))
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Now {
    pub read: bool,
    /// The workspace in view on the focused display, by its name or number.
    pub workspace: String,
    pub layout: Option<Layout>,
    /// It was given a layout of its own (else it does as its display does).
    pub own: bool,
    pub screen: Option<Screen>,
    /// off, floating or on.
    pub title_bars: String,
    pub gaps: u32,
    pub gaps_default: u32,
    /// Window Look (Appearance) sets the gaps.
    pub gaps_look: bool,
    /// A new resolution waiting to be kept, until then.
    pub keep: Option<Instant>,
    pub error: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Job {
    Layout(Layout),
    /// The workspace does as its display does again.
    LayoutDefault,
    TitleBars(String),
    Gaps(u32),
    GapsReset,
    Scale(f32),
    Mode(Mode),
    /// Keep the new resolution.
    Keep,
    /// Go back to the resolution before, now.
    Undo,
}

/// The gaps' slider's top: as far as Window Look goes.
pub const GAPS_MAX: u32 = 64;

#[derive(Clone)]
pub struct SoftcoreLive {
    state: Arc<Mutex<Now>>,
    generation: Arc<AtomicU64>,
    want: Arc<AtomicBool>,
    poke: Arc<Mutex<Sender<Option<Job>>>>,
}

impl SoftcoreLive {
    pub fn get(&self) -> Now {
        self.state.lock().map(|s| s.clone()).unwrap_or_default()
    }
    pub fn generation(&self) -> u64 {
        self.generation.load(Ordering::Relaxed)
    }
    /// The popover opened or closed: read only while it's open.
    pub fn want(&self, on: bool) {
        if self.want.swap(on, Ordering::Relaxed) != on && on {
            self.update(|n| n.error = None);
            self.poke(None);
        }
    }
    pub fn run(&self, job: Job) {
        // Shown at once; what Softcore then says replaces it.
        self.update(|n| guess(n, &job));
        self.poke(Some(job));
    }
    fn poke(&self, j: Option<Job>) {
        if let Ok(p) = self.poke.lock() {
            let _ = p.send(j);
        }
    }
    fn update(&self, f: impl FnOnce(&mut Now)) {
        let changed = match self.state.lock() {
            Ok(mut s) => {
                let before = s.clone();
                f(&mut s);
                *s != before
            }
            Err(_) => false,
        };
        if changed {
            self.generation.fetch_add(1, Ordering::Relaxed);
        }
    }
}

/// What a change will look like, before Softcore says.
fn guess(n: &mut Now, job: &Job) {
    match job {
        Job::Layout(l) => (n.layout, n.own) = (Some(*l), true),
        Job::LayoutDefault => n.own = false,
        Job::TitleBars(v) => n.title_bars = v.clone(),
        Job::Gaps(g) => n.gaps = *g,
        Job::GapsReset => n.gaps = n.gaps_default,
        Job::Scale(s) => {
            if let Some(sc) = n.screen.as_mut() {
                sc.scale = *s;
            }
        }
        Job::Mode(m) => {
            if let Some(sc) = n.screen.as_mut() {
                sc.mode = Some(*m);
            }
            n.keep = Some(Instant::now() + KEEP_FOR);
        }
        Job::Keep | Job::Undo => n.keep = None,
    }
}

/// Start the thread; `wake` is called after each change.
pub fn start(wake: impl Fn() + Send + Sync + 'static) -> SoftcoreLive {
    let (poke, poked) = channel::<Option<Job>>();
    let live = SoftcoreLive { state: Arc::default(), generation: Arc::default(), want: Arc::default(), poke: Arc::new(Mutex::new(poke)) };
    let l = live.clone();
    std::thread::Builder::new()
        .name("rivet-shell softcore".into())
        .spawn(move || {
            // The displays as they were before a new resolution, and until when it waits.
            let mut pending: Option<(Instant, Vec<Display>)> = None;
            let mut defaults: Option<(u32, String)> = None;
            loop {
                if pending.as_ref().is_some_and(|(until, _)| Instant::now() >= *until)
                    && let Some((_, old)) = pending.take()
                {
                    let e = put_back(old).err();
                    l.update(|n| (n.keep, n.error) = (None, e));
                }
                if l.want.load(Ordering::Relaxed) {
                    let keep = pending.as_ref().map(|p| p.0);
                    let defaults = defaults.get_or_insert_with(gap_default);
                    let mut n = read(defaults);
                    n.keep = keep;
                    let before = l.generation();
                    l.update(|s| {
                        n.error = s.error.clone();
                        *s = n;
                    });
                    if l.generation() != before {
                        wake();
                    }
                }
                // Now and then while open (the workspace or display in view changes), at once
                // after something was asked, and when a new resolution is due to go back.
                let mut wait = if l.want.load(Ordering::Relaxed) { Duration::from_millis(1500) } else { Duration::from_secs(3600) };
                if let Some((until, _)) = &pending {
                    wait = wait.min(until.saturating_duration_since(Instant::now()));
                }
                match poked.recv_timeout(wait) {
                    Ok(first) => {
                        // A slider dragged sends many: only the last of each counts.
                        let mut jobs: Vec<Job> = first.into_iter().collect();
                        while let Ok(j) = poked.try_recv() {
                            jobs.extend(j);
                        }
                        let mut last: Vec<Job> = Vec::new();
                        for j in jobs {
                            if matches!(j, Job::Gaps(_) | Job::GapsReset | Job::Scale(_)) {
                                last.retain(|x| !matches!((x, &j), (Job::Gaps(_) | Job::GapsReset, Job::Gaps(_) | Job::GapsReset) | (Job::Scale(_), Job::Scale(_))));
                            }
                            last.push(j);
                        }
                        let mut error = None;
                        for j in last {
                            if let Err(e) = run(&j, &mut pending) {
                                error = Some(e);
                            }
                        }
                        l.update(|n| n.error = error);
                        wake();
                    }
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            }
        })
        .ok();
    live
}

fn msg(args: &[&str]) -> Result<String, String> {
    let mut all = vec!["msg"];
    all.extend_from_slice(args);
    crate::softcore::ask(&all)
}

fn action(args: &[&str]) -> Result<(), String> {
    let mut all = vec!["action"];
    all.extend_from_slice(args);
    msg(&all).map(|_| ())
}

fn run(job: &Job, pending: &mut Option<(Instant, Vec<Display>)>) -> Result<(), String> {
    match job {
        Job::Layout(Layout::Columns) => action(&["set-workspace-layout", "scrolling"]).and_then(|_| action(&["set-workspace-scroll", "horizontal"])),
        Job::Layout(Layout::Rows) => action(&["set-workspace-layout", "scrolling"]).and_then(|_| action(&["set-workspace-scroll", "vertical"])),
        Job::Layout(Layout::Floating) => action(&["set-workspace-layout", "floating"]),
        Job::LayoutDefault => action(&["set-workspace-layout", "default"]).and_then(|_| action(&["set-workspace-scroll", "default"])),
        Job::TitleBars(v) => crate::softcore::set("title_bars", v),
        Job::Gaps(g) => set_gaps(Some(*g)),
        Job::GapsReset => set_gaps(None),
        Job::Scale(s) => focused_display(|d| d.scale = *s).map(|_| ()),
        Job::Mode(m) => {
            let old = focused_display(|d| d.mode = Some(*m))?;
            // The first one's displays are what a second change goes back to as well.
            let old = pending.take().map(|p| p.1).unwrap_or(old);
            *pending = Some((Instant::now() + KEEP_FOR, old));
            Ok(())
        }
        Job::Keep => {
            *pending = None;
            Ok(())
        }
        Job::Undo => match pending.take() {
            Some((_, old)) => put_back(old),
            None => Ok(()),
        },
    }
}

/// The gaps between windows (None: back to the default), where they are kept.
fn set_gaps(to: Option<u32>) -> Result<(), String> {
    let mut s = Settings::load();
    if s.comp_on {
        s.comp_gaps_in = to.unwrap_or(Settings::default().comp_gaps_in).min(GAPS_MAX);
        s.save();
        return crate::comp::apply_now(Compositor::Softcore, &s);
    }
    match to {
        Some(g) => crate::softcore::set("gaps", &g.to_string()),
        None => crate::softcore::unset("gaps"),
    }
}

/// Change the focused display as the Displays page does: every connected screen is written
/// as it is now (ones set before and not connected now are kept), with this one changed.
/// Gives back the displays as they were set before.
fn focused_display(change: impl FnOnce(&mut Display)) -> Result<Vec<Display>, String> {
    let name = focused_output()?.ok_or(t!("softcore-live-no-display-has-the-focus"))?;
    let outs = crate::displays::read(Compositor::Softcore)?;
    let mut s = Settings::load();
    let old = s.displays.clone();
    let mut all: Vec<Display> = old.iter().filter(|d| !outs.iter().any(|o| o.name == d.name)).cloned().collect();
    all.extend(outs.iter().map(|o| {
        let mut d = o.now.clone();
        d.keep_color(&old);
        d
    }));
    let d = all.iter_mut().find(|d| d.name == name).ok_or(t!("softcore-live-the-focused-display-wasnt-found"))?;
    change(d);
    all.sort_by(|a, b| a.name.cmp(&b.name));
    s.displays = all;
    s.save();
    crate::comp::apply_now(Compositor::Softcore, &s)?;
    Ok(old)
}

fn put_back(old: Vec<Display>) -> Result<(), String> {
    let mut s = Settings::load();
    s.displays = old;
    s.save();
    crate::comp::apply_now(Compositor::Softcore, &s)
}

fn focused_output() -> Result<Option<String>, String> {
    let v: Value = serde_json::from_str(&msg(&["-j", "focused-output"])?).unwrap_or(Value::Null);
    Ok(v.get("name").and_then(Value::as_str).map(String::from))
}

/// Softcore's own default gaps and title bars, from its description of its settings.
fn gap_default() -> (u32, String) {
    let table = crate::softcore::ask(&["settings", "describe"]).ok().and_then(|t| crate::softcore::parse_table(&t).ok()).map(|t| t.0).unwrap_or_default();
    let default = |k: &str| table.iter().find(|s| s.key == k).map(|s| s.default.clone());
    (default("gaps").and_then(|g| g.parse().ok()).unwrap_or(12), default("title_bars").unwrap_or_else(|| "off".into()))
}

/// The focused workspace's layout, from `softcore msg -j workspaces`: whether it floats,
/// which way it scrolls, and whether it was told either itself.
pub fn parse_workspace(json: &str) -> Option<(String, Layout, bool)> {
    let list: Vec<Value> = serde_json::from_str(json).ok()?;
    let w = list.iter().find(|w| w.get("is_focused").and_then(Value::as_bool) == Some(true))?;
    let word = |k: &str| w.get(k).and_then(Value::as_str);
    let layout = match (word("layout"), word("scroll")) {
        (Some("floating"), _) => Layout::Floating,
        (_, Some("vertical")) => Layout::Rows,
        _ => Layout::Columns,
    };
    let own = ["own_layout", "own_scroll"].iter().any(|k| w.get(*k).is_some_and(|v| !v.is_null()));
    let name = word("name").map(String::from).unwrap_or_else(|| w.get("idx").map(|i| i.to_string()).unwrap_or_default());
    Some((name, layout, own))
}

fn read(defaults: &(u32, String)) -> Now {
    let mut n = Now { read: true, gaps_default: defaults.0, title_bars: defaults.1.clone(), ..Default::default() };
    if let Some((name, layout, own)) = msg(&["-j", "workspaces"]).ok().and_then(|j| parse_workspace(&j)) {
        (n.workspace, n.layout, n.own) = (name, Some(layout), own);
    }
    let focused = focused_output().ok().flatten();
    if let (Some(name), Ok(outs)) = (focused, crate::displays::read(Compositor::Softcore)) {
        n.screen = outs.into_iter().find(|o| o.name == name).map(|o| Screen { name: o.name, what: o.what, mode: o.now.mode, modes: o.modes, scale: o.now.scale, settable: crate::comp::target(Compositor::Softcore).is_some_and(|t| crate::comp::included(&t)) });
    }
    if let Ok(t) = crate::softcore::ask(&["settings", "get", "title_bars"]) {
        n.title_bars = t.trim().to_string();
    }
    let s = Settings::load();
    n.gaps_look = s.comp_on;
    if s.comp_on {
        (n.gaps, n.gaps_default) = (s.comp_gaps_in, Settings::default().comp_gaps_in);
    } else {
        n.gaps = crate::softcore::ask(&["settings", "get", "gaps"]).ok().and_then(|g| g.trim().parse().ok()).unwrap_or(defaults.0);
    }
    n
}

/// Made-up values, for screenshots and checks.
pub fn demo() -> Now {
    let m = |w, h, hz| Mode { w, h, mhz: hz };
    Now {
        read: true,
        workspace: "2".into(),
        layout: Some(Layout::Columns),
        own: false,
        screen: Some(Screen { name: "DP-1".into(), what: "Dell Inc. AW2725DM".into(), mode: Some(m(2560, 1440, 143_998)), modes: vec![m(2560, 1440, 143_998), m(2560, 1440, 59_951), m(1920, 1080, 60_000), m(1280, 720, 60_000)], scale: 1.25, settable: true }),
        title_bars: "floating".into(),
        gaps: 12,
        gaps_default: 12,
        gaps_look: false,
        keep: None,
        error: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_focused_workspace() {
        let j = r#"[{"id":1,"idx":1,"name":null,"is_focused":false,"layout":"floating","scroll":"horizontal","own_layout":"floating","own_scroll":null},
                    {"id":2,"idx":2,"name":"mail","is_focused":true,"layout":"scrolling","scroll":"vertical","own_layout":null,"own_scroll":null}]"#;
        assert_eq!(parse_workspace(j), Some(("mail".into(), Layout::Rows, false)));
        let j = r#"[{"idx":3,"is_focused":true,"layout":"floating","scroll":"vertical","own_layout":"floating"}]"#;
        assert_eq!(parse_workspace(j), Some(("3".into(), Layout::Floating, true)));
        // An older Softcore says nothing of its own: the display's way.
        let j = r#"[{"idx":1,"is_focused":true,"layout":"scrolling","scroll":"horizontal"}]"#;
        assert_eq!(parse_workspace(j), Some(("1".into(), Layout::Columns, false)));
        assert_eq!(parse_workspace("[]"), None);
        assert_eq!(parse_workspace("nonsense"), None);
    }

    #[test]
    fn a_displays_resolutions_and_rates() {
        let s = demo().screen.unwrap();
        assert_eq!(s.sizes(), vec![(2560, 1440), (1920, 1080), (1280, 720)]);
        assert_eq!(s.rates((2560, 1440)).iter().map(|m| m.mhz).collect::<Vec<_>>(), vec![143_998, 59_951]);
        // Another resolution keeps the rate nearest the one now.
        assert_eq!(s.at_size((1920, 1080)).map(|m| m.mhz), Some(60_000));
    }

    #[test]
    fn a_change_shows_before_softcore_answers() {
        let mut n = demo();
        guess(&mut n, &Job::Layout(Layout::Floating));
        assert_eq!((n.layout, n.own), (Some(Layout::Floating), true));
        guess(&mut n, &Job::Gaps(30));
        assert_eq!(n.gaps, 30);
        guess(&mut n, &Job::GapsReset);
        assert_eq!(n.gaps, 12);
        guess(&mut n, &Job::Mode(Mode { w: 1920, h: 1080, mhz: 60_000 }));
        assert!(n.keep.is_some());
        guess(&mut n, &Job::Keep);
        assert!(n.keep.is_none());
    }
}
