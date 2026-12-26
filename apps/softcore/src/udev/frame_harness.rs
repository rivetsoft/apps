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
    /// A program on it commits nothing new each time its frame callback comes, 2 ms after.
    idles: bool,
    /// Past the 300th refresh, while that program's callback is held, it commits something new.
    then_damage: bool,
    /// The display never says this frame (counted from 1) was shown.
    drops: Option<u32>,
}

/// How long after something happens the loop hears of it: a refresh, the wait running out, a
/// program's commit.
const WAKE: Duration = Duration::from_micros(100);

fn display(mhz: i32) -> Spec {
    Spec { mhz, phase: Duration::ZERO, late: false, slides: false, commits: false, cost: Duration::from_micros(500), idles: false, then_damage: false, drops: None }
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
    /// When each frame was queued.
    queued_at: Vec<Instant>,
    /// The idle program waits for its frame callback.
    asked: bool,
    /// Frame callbacks it got.
    callbacks: u32,
    /// Passes that drew it, with or without anything new.
    visits: u32,
    /// When the idle program committed something new while its callback was held.
    damage_at: Option<Instant>,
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
    /// The idle program commits nothing new, and asks for a frame callback.
    Ask(usize),
    /// The wake-up `pacing::arm` set for this time.
    Wake(Instant),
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
    /// Displays asked for by name (`State::redraw_on`).
    named: Vec<usize>,
    /// A commit asks for its display only (`handlers::drawn_on`); false is the rule before,
    /// which asked for every display.
    per_display: bool,
    animating: bool,
    last_draw: Instant,
    timer: Option<u64>,
    /// The wake-up set (`pacing::arm`).
    wake: Option<Instant>,
    /// Passes over the displays.
    passes: u32,
    /// Frame callbacks are held after a frame with nothing new (`Timing::tell`); false is
    /// the rule before, which answered them after every pass.
    hold: bool,
}

impl Loop {
    fn new(specs: &[Spec], rule: Rule) -> Loop {
        let start = Instant::now();
        let displays = specs
            .iter()
            .map(|spec| {
                let mut timing = Timing::new(spec.mhz);
                timing.fullscreen = spec.late;
                Display { spec: spec.clone(), timing, dirty: false, committed: 0, queued: 0, commits: Vec::new(), shown: Vec::new(), lag: Vec::new(), queued_frames: 0, queued_at: Vec::new(), asked: false, callbacks: 0, visits: 0, damage_at: None }
            })
            .collect();
        Loop { rule, start, now: start, displays, events: BinaryHeap::new(), seq: 0, redraw: true, named: Vec::new(), per_display: true, animating: false, last_draw: start, timer: None, wake: None, passes: 0, hold: true }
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
        for i in 0..self.displays.len() {
            if self.displays[i].spec.idles {
                self.push(self.start + Duration::from_millis(1), Event::Ask(i));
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
                    self.ask(i);
                }
                Event::Ask(i) => {
                    self.displays[i].asked = true;
                    self.ask(i);
                }
                Event::Wake(at) => {
                    if self.wake != Some(at) {
                        continue;
                    }
                    self.wake = None;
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
        match next(self.timer.is_some(), self.wanted(), waiting, why, wait) {
            Next::Rest => {}
            Next::Draw => {
                self.draw_frame();
                if self.wanted() {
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

    /// A program on display `i` committed.
    fn ask(&mut self, i: usize) {
        if !self.per_display {
            self.redraw = true;
        } else if !self.named.contains(&i) {
            self.named.push(i);
        }
    }

    /// `backend::wanted`.
    fn wanted(&self) -> bool {
        self.redraw || self.animating || !self.named.is_empty() || self.displays.iter().any(|d| d.timing.skipped)
    }

    /// `backend::draw_frame` and `Udev::draw`.
    fn draw_frame(&mut self) {
        self.last_draw = self.now;
        let moving = self.displays.iter().any(|d| d.spec.slides);
        let named = std::mem::take(&mut self.named);
        let wanted = std::mem::take(&mut self.redraw);
        let was = std::mem::replace(&mut self.animating, moving);
        let skipped = self.displays.iter().any(|d| d.timing.skipped);
        if !(wanted || moving || was || !named.is_empty() || skipped) {
            return;
        }
        let all = wanted || moving || was;
        self.passes += 1;
        let now = self.now;
        for i in 0..self.displays.len() {
            let d = &mut self.displays[i];
            if d.timing.turn(now, false, all || named.contains(&i)) != Turn::Draw {
                continue;
            }
            d.visits += 1;
            let new = d.dirty || d.spec.slides;
            self.now += if new { d.spec.cost } else { d.spec.cost / 4 };
            let held = if self.hold { d.timing.tell(now, new) } else { None };
            match held {
                None if d.asked => {
                    d.asked = false;
                    d.callbacks += 1;
                    let at = self.now + Duration::from_millis(2);
                    self.push(at, Event::Ask(i));
                }
                None => {}
                Some(at) => {
                    let d = &mut self.displays[i];
                    if d.spec.then_damage && d.asked && d.damage_at.is_none() && self.now > d.at(self.start, 300) {
                        let damage = self.now + Duration::from_millis(3);
                        d.damage_at = Some(damage);
                        self.push(damage, Event::Commit(i));
                    }
                    self.arm(at);
                }
            }
            let d = &mut self.displays[i];
            if !new {
                continue;
            }
            d.dirty = false;
            d.queued_at.push(self.now);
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

    /// `pacing::arm`: wake up at `at`, unless a wake-up is set for sooner.
    fn arm(&mut self, at: Instant) {
        if self.wake.is_some_and(|w| w <= at) {
            return;
        }
        self.wake = Some(at);
        self.push(at, Event::Wake(at));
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

// Failure messages start a line with `::error::`, so GitHub shows them on the check itself.

#[test]
fn a_slide_gets_a_frame_every_refresh() {
    let (_, s) = play(&[sliding(60_000)], Rule::Now);
    assert_eq!(s[0].missed, 0, "\n::error::{s:?}");
    assert!(s[0].shown >= refreshes(60_000, 60_000), "\n::error::{s:?}");
}

#[test]
fn a_game_s_frames_each_reach_the_next_refresh() {
    let (_, s) = play(&[game(60_000)], Rule::Now);
    assert_eq!(s[0].missed, 0, "\n::error::{s:?}");
    assert!(s[0].shown >= refreshes(60_000, 60_000), "\n::error::{s:?}");
}

#[test]
fn a_display_with_nothing_new_leaves_a_game_its_refreshes() {
    let idle = Spec { phase: Duration::from_micros(7300), ..display(60_000) };
    let (_, s) = play(&[game(60_000), idle.clone()], Rule::Now);
    assert_eq!(s[0].missed, 0, "\n::error::{s:?}");
    assert!(s[0].shown >= refreshes(60_000, 60_000), "\n::error::{s:?}");
    assert_eq!(s[1].queued, 0, "\n::error::{s:?}");
    // The same with the still display listed first.
    let (_, s) = play(&[idle, game(60_000)], Rule::Now);
    assert_eq!((s[1].missed, s[0].queued), (0, 0), "\n::error::{s:?}");
    // Before each display kept its turn, the still display stood in for the game's.
    let (_, s) = play(&[game(60_000), Spec { phase: Duration::from_micros(7300), ..display(60_000) }], Rule::Before);
    assert!(s[0].missed > 50, "\n::error::{s:?}");
}

#[test]
fn a_slide_beside_a_still_display_keeps_to_its_refresh() {
    let still = Spec { phase: Duration::from_micros(4100), ..display(60_000) };
    let (_, s) = play(&[sliding(60_000), still.clone()], Rule::Now);
    assert_eq!(s[0].missed, 0, "\n::error::{s:?}");
    assert!(s[0].shown >= refreshes(60_000, 60_000), "\n::error::{s:?}");
    // Drawn as soon as the frame before is shown, every time: no drift.
    assert!(s[0].lag <= Duration::from_millis(1), "\n::error::{s:?}");
    assert_eq!(s[1].queued, 0, "\n::error::{s:?}");
    // Before, a wait set for the still display held the slide's frame past its refresh.
    let (_, s) = play(&[sliding(60_000), still], Rule::Before);
    assert!(s[0].missed > 0 || s[0].lag > Duration::from_millis(1), "\n::error::{s:?}");
}

#[test]
fn a_slide_keeps_to_its_refresh_beside_a_still_display_of_another_rate() {
    for (slide, still) in [(60_000, 144_000), (144_000, 60_000)] {
        let other = Spec { phase: Duration::from_micros(2900), ..display(still) };
        let (_, s) = play(&[sliding(slide), other], Rule::Now);
        let slowest = slide.min(still);
        assert_eq!(s[0].missed, 0, "\n::error::{slide} beside {still}: {s:?}");
        assert!(s[0].shown >= refreshes(slide, slowest), "\n::error::{slide} beside {still}: {s:?}");
        assert!(s[0].lag <= Duration::from_millis(1), "\n::error::{slide} beside {still}: {s:?}");
        assert_eq!(s[1].queued, 0, "\n::error::{slide} beside {still}: {s:?}");
    }
}

#[test]
fn slides_on_displays_of_two_rates_each_keep_to_theirs() {
    let fast = Spec { phase: Duration::from_micros(2900), ..sliding(144_000) };
    let (_, s) = play(&[sliding(60_000), fast], Rule::Now);
    assert_eq!((s[0].missed, s[1].missed), (0, 0), "\n::error::{s:?}");
    assert!(s[0].shown >= refreshes(60_000, 60_000) && s[1].shown >= refreshes(144_000, 60_000), "\n::error::{s:?}");
}

fn idle_program(mhz: i32) -> Spec {
    Spec { idles: true, ..display(mhz) }
}

#[test]
fn a_program_committing_nothing_new_gets_a_callback_a_refresh() {
    let mut l = Loop::new(&[idle_program(60_000)], Rule::Now);
    l.run(600);
    let d = &l.displays[0];
    assert!((580..=601).contains(&d.callbacks), "\n::error::{} callbacks, {} passes", d.callbacks, l.passes);
    // One pass for each commit, to find it has nothing new, and one when its callback is due.
    assert!(l.passes <= 2 * 600 + 10, "\n::error::{} callbacks, {} passes", d.callbacks, l.passes);
    assert_eq!(d.queued_frames, 0, "\n::error::{} frames queued", d.queued_frames);
    // Before, each pass with nothing new answered it at once, and the loop ran at its pace.
    let mut l = Loop::new(&[idle_program(60_000)], Rule::Now);
    l.hold = false;
    l.run(600);
    assert!(l.displays[0].callbacks > 3000, "\n::error::{} callbacks, {} passes", l.displays[0].callbacks, l.passes);
}

#[test]
fn a_program_with_a_held_callback_has_something_new_drawn_at_once() {
    let mut l = Loop::new(&[Spec { then_damage: true, ..idle_program(60_000) }], Rule::Now);
    l.run(600);
    let d = &l.displays[0];
    let damage = d.damage_at.expect("its callback was held past the 300th refresh");
    assert!(d.queued_at.iter().any(|at| *at >= damage && *at <= damage + Duration::from_millis(1)), "\n::error::{:?} {:?}", damage, d.queued_at);
    assert!((580..=601).contains(&d.callbacks), "\n::error::with something new: {} callbacks", d.callbacks);
}

#[test]
fn held_callbacks_leave_slides_and_games_their_refreshes() {
    let (l, s) = play(&[sliding(60_000), idle_program(144_000)], Rule::Now);
    assert_eq!((s[0].missed, s[0].lag <= Duration::from_millis(1)), (0, true), "\n::error::{s:?}");
    // Never more than one a refresh of its own display. The loop's passes follow the slide
    // beside it (one as the 60 Hz display refreshes, then a frame gap apart), and a held
    // callback goes with the first pass after it is due: two for each of those refreshes,
    // 120 a second and not 144.
    assert!((1150..=1450).contains(&l.displays[1].callbacks), "\n::error::beside a slide: {} callbacks", l.displays[1].callbacks);
    let (_, s) = play(&[game(60_000), idle_program(60_000)], Rule::Now);
    assert_eq!(s[0].missed, 0, "\n::error::{s:?}");
}

#[test]
fn a_display_that_never_shows_its_frame_draws_again() {
    // The 100th frame of a slide is never said to be shown: the display waits for it until the
    // check after it has waited a second, and then slides on.
    let (l, s) = play(&[Spec { drops: Some(100), ..sliding(60_000) }, sliding(144_000)], Rule::Now);
    let d = &l.displays[0];
    let last = d.shown.last().map(|s| s.0).unwrap();
    assert!(last + d.refresh() * 2 > l.now, "\n::error::{s:?}");
    // Stuck from about the 100th refresh until the check at 4 seconds, and no longer.
    assert!(s[0].missed > 100 && s[0].missed < 160, "\n::error::{s:?}");
    // The display beside it keeps its refreshes all along.
    assert_eq!(s[1].missed, 0, "\n::error::{s:?}");
}

#[test]
fn a_program_on_one_display_leaves_the_other_alone() {
    let still = Spec { phase: Duration::from_micros(5100), ..display(144_000) };
    let mut l = Loop::new(&[game(60_000), still.clone()], Rule::Now);
    l.run(600);
    let s = l.stats(0);
    assert_eq!(s.missed, 0, "\n::error::a_program_on_one_display_leaves_the_other_alone: {s:?}");
    // Drawn once, at the start, when every display is asked for.
    assert!(l.displays[1].visits <= 1, "\n::error::a_program_on_one_display_leaves_the_other_alone: the still display drawn {} times", l.displays[1].visits);
    // Before, each commit drew every display.
    let mut l = Loop::new(&[game(60_000), still.clone()], Rule::Now);
    l.per_display = false;
    l.run(600);
    assert!(l.displays[1].visits > 500, "\n::error::a_program_on_one_display_leaves_the_other_alone: the still display drawn {} times", l.displays[1].visits);
    // A program asking for frames with nothing new: its commits leave the other display alone,
    // and the wake-up for its held callback (`pacing::arm`) still draws every display.
    let mut l = Loop::new(&[idle_program(60_000), still.clone()], Rule::Now);
    l.run(600);
    let new = l.displays[1].visits;
    let mut l = Loop::new(&[idle_program(60_000), still], Rule::Now);
    l.per_display = false;
    l.run(600);
    assert!(new <= 610 && l.displays[1].visits > 1100, "\n::error::a_program_on_one_display_leaves_the_other_alone: the still display drawn {new} times, {} before", l.displays[1].visits);
}

#[test]
fn a_display_that_skips_its_turn_gets_it_later() {
    // A game's commits ask for its display before its time, and the faster one's while its
    // frame is on its way: each takes its turn in a later pass, with nothing else asking.
    let (_, s) = play(&[game(60_000), Spec { phase: Duration::from_micros(3300), ..game(144_000) }], Rule::Now);
    assert_eq!((s[0].missed, s[1].missed), (0, 0), "\n::error::a_display_that_skips_its_turn_gets_it_later: {s:?}");
}
