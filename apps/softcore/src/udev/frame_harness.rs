//! Displays that aren't there, for the frame loop's tests. A clock that is only moved on, and
//! a queue of what happens when (refreshes, the frame wait running out, programs committing,
//! something sliding), play a session over pretend displays through the decisions the real
//! loop makes, in the order it makes them: after every batch of events `backend::schedule`;
//! on a refresh `Udev::shown` and then `backend::frame_shown`; when the wait is up a pass over
//! the displays as `Udev::draw` makes it, and the batch's `schedule` after. Nothing sleeps.

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::time::{Duration, Instant};

use super::{Free, Timing, Turn, all_pending};
use crate::backend::{Next, Why, next, one_refresh, wait_for};

/// Which rule picks the frame wait.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Rule {
    /// Today's: each display keeps its own turn (`backend::wait_for`), and a refresh ends the wait.
    Now,
    /// The rule before that: one wait for every display, from the first display with nothing
    /// to wait for, and a wait set stays set past a refresh.
    Before,
}

/// A pretend display.
#[derive(Clone, Debug)]
struct Spec {
    mhz: i32,
    /// When its first refresh falls after the start.
    phase: Duration,
    /// A window has the whole of it, so its frames are drawn late.
    late: bool,
    /// Something slides on it the whole time.
    slides: bool,
    /// A program on it commits a new frame once a refresh, at a time in the refresh that varies.
    commits: bool,
    /// How long putting a frame with something new together takes. One with nothing new takes
    /// a quarter of that.
    cost: Duration,
    /// The display never says this frame (counted from 1) was shown.
    drops: Option<u32>,
}

/// How long after something happens the loop hears of it: a refresh, the wait running out, a
/// program's commit.
const WAKE: Duration = Duration::from_micros(100);

fn display(mhz: i32) -> Spec {
    Spec { mhz, phase: Duration::ZERO, late: false, slides: false, commits: false, cost: Duration::from_micros(500), drops: None }
}

struct Display {
    spec: Spec,
    timing: Timing,
    /// Something new to show since its last frame.
    dirty: bool,
    /// The program's frames committed so far, and the newest of them in the frame queued.
    committed: u64,
    queued: u64,
    /// When each of the program's frames was committed.
    commits: Vec<Instant>,
    /// Each refresh that showed a frame, with the newest of the program's frames in it.
    shown: Vec<(Instant, u64)>,
    /// How long after the refresh before it each frame queued was drawn.
    lag: Vec<Duration>,
    /// Frames queued.
    queued_frames: u32,
}

impl Display {
    fn refresh(&self) -> Duration {
        self.timing.pace.refresh
    }

    /// The display's `k`th refresh.
    fn at(&self, start: Instant, k: u32) -> Instant {
        start + self.spec.phase + self.refresh() * k
    }

    /// The number of the refresh at or after `t`.
    fn after(&self, start: Instant, t: Instant) -> u32 {
        let since = t.saturating_duration_since(start + self.spec.phase).as_nanos();
        since.div_ceil(self.refresh().as_nanos()) as u32
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Event {
    Vblank(usize),
    /// The frame wait set with this number ran out.
    Timer(u64),
    Commit(usize),
    /// The check every 2 seconds for displays that never said their frame was shown
    /// (`udev::unstick`).
    Unstick,
}

/// What a display did, from its tenth refresh to the end.
#[derive(Debug, Default)]
struct Stats {
    /// Refreshes that showed a frame.
    shown: u32,
    /// Refreshes with nothing new shown while something slides on the display, or the
    /// program's frames that didn't reach the refresh after they were committed.
    missed: u32,
    /// Frames queued, from the start.
    queued: u32,
    /// The longest a frame was drawn after the refresh before it.
    lag: Duration,
}

struct Loop {
    rule: Rule,
    start: Instant,
    now: Instant,
    displays: Vec<Display>,
    events: BinaryHeap<Reverse<(Instant, u64, Event)>>,
    seq: u64,
    redraw: bool,
    animating: bool,
    last_draw: Instant,
    timer: Option<u64>,
}

impl Loop {
    fn new(specs: &[Spec], rule: Rule) -> Loop {
        let start = Instant::now();
        let displays = specs
            .iter()
            .map(|spec| {
                let mut timing = Timing::new(spec.mhz);
                timing.fullscreen = spec.late;
                Display { spec: spec.clone(), timing, dirty: false, committed: 0, queued: 0, commits: Vec::new(), shown: Vec::new(), lag: Vec::new(), queued_frames: 0 }
            })
            .collect();
        Loop { rule, start, now: start, displays, events: BinaryHeap::new(), seq: 0, redraw: true, animating: false, last_draw: start, timer: None }
    }

    fn push(&mut self, at: Instant, event: Event) {
        self.seq += 1;
        self.events.push(Reverse((at, self.seq, event)));
    }

    /// Play `refreshes` refreshes of the slowest display.
    fn run(&mut self, refreshes: u32) {
        let slowest = self.displays.iter().map(|d| d.refresh()).max().unwrap_or_default();
        let end = self.start + slowest * refreshes + Duration::from_millis(1);
        let mut seed = 0x2545_f491_u64;
        let mut rand = move |max: u64| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 33) % max.max(1)
        };
        for i in 0..self.displays.len() {
            if !self.displays[i].spec.commits {
                continue;
            }
            // Anywhere in the refresh up to a millisecond before the display's frame is drawn.
            let d = &self.displays[i];
            let room = d.refresh().saturating_sub(d.spec.cost + super::Pace::MARGIN_DRAWN + Duration::from_millis(1));
            let mut k = 0;
            while self.displays[i].at(self.start, k) < end {
                let at = self.displays[i].at(self.start, k) + Duration::from_micros(200 + rand(room.as_micros() as u64));
                self.push(at, Event::Commit(i));
                k += 1;
            }
        }
        let mut at = self.start + Duration::from_secs(2);
        while at < end {
            self.push(at, Event::Unstick);
            at += Duration::from_secs(2);
        }
        // The first frame, as soon as the loop runs (`backend::start_frames`).
        self.schedule(Why::Changed);
        while let Some(Reverse((at, _, event))) = self.events.pop() {
            if at > end {
                break;
            }
            self.now = self.now.max(at + WAKE);
            match event {
                Event::Vblank(i) => {
                    let d = &mut self.displays[i];
                    let at_once = d.timing.shown(at, false, false);
                    d.shown.push((at, d.queued));
                    match self.rule {
                        Rule::Now => {
                            self.timer = None;
                            self.schedule(if at_once { Why::Shown } else { Why::Changed });
                        }
                        Rule::Before => self.schedule(Why::Changed),
                    }
                }
                Event::Timer(id) => {
                    // A wait taken back never runs out.
                    if self.timer != Some(id) {
                        continue;
                    }
                    self.timer = None;
                    self.draw_frame();
                }
                Event::Unstick => {
                    let now = self.now;
                    for d in self.displays.iter_mut().filter(|d| d.timing.stuck(now)) {
                        d.timing.pending = false;
                        d.timing.queued_at = None;
                        self.redraw = true;
                    }
                }
                Event::Commit(i) => {
                    let d = &mut self.displays[i];
                    d.committed += 1;
                    d.dirty = true;
                    d.commits.push(at);
                    self.redraw = true;
                }
            }
            self.schedule(Why::Changed);
        }
    }

    fn schedule(&mut self, why: Why) {
        let waiting = all_pending(self.displays.iter().map(|d| &d.timing));
        let (now, rule) = (self.now, self.rule);
        let since = now.saturating_duration_since(self.last_draw);
        let gap = one_refresh(self.displays.iter().map(|d| d.spec.mhz)).saturating_sub(since);
        let displays = &self.displays;
        let wait = || match rule {
            Rule::Now => {
                let mut free = Free::default();
                for d in displays {
                    free.add(&d.timing, now, false);
                }
                wait_for(free, now, since, gap, why)
            }
            Rule::Before => before(displays, now, since, gap),
        };
        match next(self.timer.is_some(), self.redraw || self.animating, waiting, why, wait) {
            Next::Rest => {}
            Next::Draw => {
                self.draw_frame();
                if self.redraw || self.animating {
                    self.schedule(if rule == Rule::Now { Why::Drawn } else { Why::Changed });
                }
            }
            Next::Wait(wait) => {
                let id = self.seq + 1;
                self.timer = Some(id);
                self.push(now + wait, Event::Timer(id));
            }
        }
    }

    /// `backend::draw_frame` and `Udev::draw`.
    fn draw_frame(&mut self) {
        self.last_draw = self.now;
        let moving = self.displays.iter().any(|d| d.spec.slides);
        let wanted = std::mem::take(&mut self.redraw);
        let was = std::mem::replace(&mut self.animating, moving);
        if !(wanted || moving || was) {
            return;
        }
        let now = self.now;
        for i in 0..self.displays.len() {
            let d = &mut self.displays[i];
            if d.timing.turn(now, false) != Turn::Draw {
                self.redraw = true;
                continue;
            }
            let new = d.dirty || d.spec.slides;
            self.now += if new { d.spec.cost } else { d.spec.cost / 4 };
            if !new {
                continue;
            }
            d.dirty = false;
            d.queued = d.committed;
            d.queued_frames += 1;
            d.timing.queued(d.spec.cost, false, self.now);
            let before = d.after(self.start, now + Duration::from_nanos(1)).saturating_sub(1);
            d.lag.push(now.saturating_duration_since(d.at(self.start, before)));
            if d.spec.drops != Some(d.queued_frames) {
                let at = d.at(self.start, d.after(self.start, self.now));
                self.push(at, Event::Vblank(i));
            }
        }
    }

    fn stats(&self, i: usize) -> Stats {
        let d = &self.displays[i];
        let from = d.at(self.start, 10);
        let mut stats = Stats { queued: d.queued_frames, ..Default::default() };
        stats.shown = d.shown.iter().filter(|(at, _)| *at >= from).count() as u32;
        stats.lag = d.lag.iter().skip(10).copied().max().unwrap_or_default();
        let last = d.shown.last().map_or(from, |s| s.0);
        if d.spec.slides {
            let (first, end) = (d.after(self.start, from), d.after(self.start, last));
            stats.missed = (end + 1 - first).saturating_sub(stats.shown);
        }
        for (n, at) in d.commits.iter().enumerate() {
            let v = n as u64 + 1;
            if *at < from || *at > last {
                continue;
            }
            let target = d.at(self.start, d.after(self.start, *at));
            let shown = d.shown.iter().find(|(_, s)| *s >= v).map(|s| s.0);
            stats.missed += u32::from(shown.is_none_or(|s| s > target));
        }
        stats
    }
}

/// The wait before each display kept its own turn: the soonest time of the displays that draw
/// late, unless any free display has nothing to wait for; then now, or a refresh after a frame.
fn before(displays: &[Display], now: Instant, since: Duration, gap: Duration) -> Duration {
    let idle = if since < Duration::from_millis(1) { gap } else { Duration::ZERO };
    let mut soonest: Option<Instant> = None;
    for d in displays.iter().filter(|d| !d.timing.pending) {
        let Some(at) = d.timing.deadline(now, false) else { return idle };
        soonest = Some(soonest.map_or(at, |x| x.min(at)));
    }
    soonest.map_or(idle, |at| at.saturating_duration_since(now))
}

fn play(specs: &[Spec], rule: Rule) -> (Loop, Vec<Stats>) {
    let mut l = Loop::new(specs, rule);
    l.run(600);
    let stats = (0..specs.len()).map(|i| l.stats(i)).collect();
    (l, stats)
}

fn sliding(mhz: i32) -> Spec {
    Spec { slides: true, ..display(mhz) }
}

fn game(mhz: i32) -> Spec {
    Spec { late: true, commits: true, ..display(mhz) }
}

/// Refreshes from the tenth to the end of a run of 600 of the slowest display.
fn refreshes(mhz: i32, slowest: i32) -> u32 {
    (600 * mhz / slowest - 10) as u32
}

#[test]
fn a_slide_gets_a_frame_every_refresh() {
    let (_, s) = play(&[sliding(60_000)], Rule::Now);
    assert_eq!(s[0].missed, 0, "{s:?}");
    assert!(s[0].shown >= refreshes(60_000, 60_000), "{s:?}");
}

#[test]
fn a_game_s_frames_each_reach_the_next_refresh() {
    let (_, s) = play(&[game(60_000)], Rule::Now);
    assert_eq!(s[0].missed, 0, "{s:?}");
    assert!(s[0].shown >= refreshes(60_000, 60_000), "{s:?}");
}

#[test]
fn a_display_with_nothing_new_leaves_a_game_its_refreshes() {
    let idle = Spec { phase: Duration::from_micros(7300), ..display(60_000) };
    let (_, s) = play(&[game(60_000), idle.clone()], Rule::Now);
    assert_eq!(s[0].missed, 0, "{s:?}");
    assert!(s[0].shown >= refreshes(60_000, 60_000), "{s:?}");
    assert_eq!(s[1].queued, 0, "{s:?}");
    // The same with the still display listed first.
    let (_, s) = play(&[idle, game(60_000)], Rule::Now);
    assert_eq!((s[1].missed, s[0].queued), (0, 0), "{s:?}");
    // Before each display kept its turn, the still display stood in for the game's.
    let (_, s) = play(&[game(60_000), Spec { phase: Duration::from_micros(7300), ..display(60_000) }], Rule::Before);
    assert!(s[0].missed > 50, "{s:?}");
}

#[test]
fn a_slide_beside_a_still_display_keeps_to_its_refresh() {
    let still = Spec { phase: Duration::from_micros(4100), ..display(60_000) };
    let (_, s) = play(&[sliding(60_000), still.clone()], Rule::Now);
    assert_eq!(s[0].missed, 0, "{s:?}");
    assert!(s[0].shown >= refreshes(60_000, 60_000), "{s:?}");
    // Drawn as soon as the frame before is shown, every time: no drift.
    assert!(s[0].lag <= Duration::from_millis(1), "{s:?}");
    assert_eq!(s[1].queued, 0, "{s:?}");
    // Before, a wait set for the still display held the slide's frame past its refresh.
    let (_, s) = play(&[sliding(60_000), still], Rule::Before);
    assert!(s[0].missed > 0 || s[0].lag > Duration::from_millis(1), "{s:?}");
}

#[test]
fn a_slide_keeps_to_its_refresh_beside_a_still_display_of_another_rate() {
    for (slide, still) in [(60_000, 144_000), (144_000, 60_000)] {
        let other = Spec { phase: Duration::from_micros(2900), ..display(still) };
        let (_, s) = play(&[sliding(slide), other], Rule::Now);
        let slowest = slide.min(still);
        assert_eq!(s[0].missed, 0, "{slide} beside {still}: {s:?}");
        assert!(s[0].shown >= refreshes(slide, slowest), "{slide} beside {still}: {s:?}");
        assert!(s[0].lag <= Duration::from_millis(1), "{slide} beside {still}: {s:?}");
        assert_eq!(s[1].queued, 0, "{slide} beside {still}: {s:?}");
    }
}

#[test]
fn slides_on_displays_of_two_rates_each_keep_to_theirs() {
    let fast = Spec { phase: Duration::from_micros(2900), ..sliding(144_000) };
    let (_, s) = play(&[sliding(60_000), fast], Rule::Now);
    assert_eq!((s[0].missed, s[1].missed), (0, 0), "{s:?}");
    assert!(s[0].shown >= refreshes(60_000, 60_000) && s[1].shown >= refreshes(144_000, 60_000), "{s:?}");
}

#[test]
fn a_display_that_never_shows_its_frame_draws_again() {
    // The 100th frame of a slide is never said to be shown: the display waits for it until the
    // check after it has waited a second, and then slides on.
    let (l, s) = play(&[Spec { drops: Some(100), ..sliding(60_000) }, sliding(144_000)], Rule::Now);
    let d = &l.displays[0];
    let last = d.shown.last().map(|s| s.0).unwrap();
    assert!(last + d.refresh() * 2 > l.now, "{s:?}");
    // Stuck from about the 100th refresh until the check at 4 seconds, and no longer.
    assert!(s[0].missed > 100 && s[0].missed < 160, "{s:?}");
    // The display beside it keeps its refreshes all along.
    assert_eq!(s[1].missed, 0, "{s:?}");
}
