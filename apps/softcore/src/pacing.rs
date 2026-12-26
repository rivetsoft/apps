//! wp-fifo and wp-commit-timing: how games and players pace their frames without frame
//! callbacks, as Mesa's Vulkan does in FIFO mode. A commit may wait for the frame before it
//! to have reached a refresh (fifo), or for a time (commit-timing). Smithay holds such a commit
//! back; Softcore lets it go after each frame it draws on the surface's display: every fifo
//! barrier of what was shown, and every commit due by the time the next frame reaches the
//! screen. A window out of sight (covered by a window with the whole display, or behind the
//! lock screen), or on a display that is off, is let go about once a second, as its frame
//! callbacks are, so it keeps going without drawing at full speed.

use std::cell::Cell;
use std::time::{Duration, Instant};

use smithay::desktop::layer_map_for_output;
use smithay::desktop::utils::with_surfaces_surface_tree;
use smithay::input::pointer::CursorImageStatus;
use smithay::output::Output;
use smithay::reexports::calloop::timer::{TimeoutAction, Timer};
use smithay::reexports::rustix::fs::Timespec;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::reexports::wayland_server::{Client, DisplayHandle, Resource};
use smithay::utils::{Monotonic, Time};
use smithay::wayland::commit_timing::{CommitTimerBarrierStateUserData, CommitTimerStateUserData, CommitTimingManagerState};
use smithay::wayland::compositor::{SurfaceAttributes, SurfaceData, with_states};
use smithay::wayland::fifo::{FifoBarrierCachedState, FifoCachedState, FifoManagerState};

use crate::layout::WinId;
use crate::state::State;

/// How long a window out of sight waits between frames.
pub const HIDDEN: Duration = Duration::from_millis(995);

pub fn init(dh: &DisplayHandle) {
    FifoManagerState::new::<State>(dh);
    CommitTimingManagerState::new::<State>(dh);
}

/// When the next wake-up is set for, if one is.
#[derive(Default)]
pub struct Pacing {
    wake: Cell<Option<Instant>>,
}

/// When a window out of sight was last let go.
struct LastLetGo(Cell<Option<Instant>>);

/// Before a commit is held back: one that waits for a time or a frame needs a frame drawn
/// to be let go, even when nothing else changed.
pub fn before_commit(state: &mut State, surface: &WlSurface) {
    let (waits, frame) = with_states(surface, |s| {
        let timed = s.data_map.get::<CommitTimerStateUserData>().is_some_and(|t| t.borrow().timestamp.is_some());
        let frame = !s.cached_state.get::<SurfaceAttributes>().pending().frame_callbacks.is_empty();
        (timed || s.cached_state.get::<FifoCachedState>().pending().wait_barrier, frame)
    });
    if waits {
        state.queue_redraw();
    }
    // A display that is off draws nothing, so nothing else lets it go or answers its frame
    // callbacks.
    if (waits || frame) && state.outputs.iter().any(|o| !state.display_on(o)) {
        arm(state, Instant::now() + HIDDEN);
    }
}

/// A frame was drawn for `output`: let go what waited for it. `visible` are the windows
/// shown on it; the rest of its windows are out of sight. `lands`: when the next frame
/// reaches the screen at the soonest, where the display knows; else a refresh from now.
pub fn frame_done(state: &State, output: &Output, visible: &[WinId], lands: Option<Duration>) {
    let refresh = output.current_mode().map(|m| m.refresh).filter(|r| *r > 0).unwrap_or(60_000);
    let frame = Duration::from_secs_f64(1000.0 / refresh as f64);
    let now = crate::capture::monotonic_now();
    // What is let go now goes into the next frame: a commit for the refresh that frame
    // reaches goes now, or it would be a refresh late.
    let lands = lands.unwrap_or(now + frame);
    let due = Time::<Monotonic>::from(lands);
    let mut out = LetGo::default();
    let name = output.name();
    let instant = Instant::now();
    for (id, win) in &state.wins {
        if win.output.as_deref() != Some(name.as_str()) {
            continue;
        }
        let Some(root) = win.window.toplevel().map(|t| t.wl_surface().clone()) else { continue };
        if !visible.contains(id) && !hidden_turn(&root, instant) {
            out.held |= waiting(&root);
            continue;
        }
        win.window.with_surfaces(|s, d| out.surface(s, d, due));
    }
    for w in &state.unmapped {
        w.with_surfaces(|s, d| out.surface(s, d, due));
    }
    for layer in layer_map_for_output(output).layers() {
        layer.with_surfaces(|s, d| out.surface(s, d, due));
    }
    for (o, s) in &state.lock.surfaces {
        if o == output {
            with_surfaces_surface_tree(s.wl_surface(), |s, d| out.surface(s, d, due));
        }
    }
    if let CursorImageStatus::Surface(s) = &state.cursor_status {
        with_surfaces_surface_tree(s, |s, d| out.surface(s, d, due));
    }
    out.finish(state, now, frame, lands);
}

/// The wake-up: displays that draw nothing (turned off) let their windows go as if out of
/// sight, and the rest draw a frame, which lets go what is due.
fn wake(state: &mut State) {
    state.pacing.wake.set(None);
    state.queue_redraw();
    for output in state.outputs.clone() {
        if !state.display_on(&output) {
            crate::render::frame_done(state, &output, None);
        }
    }
}

/// Whether a window out of sight may go again, and if so, that it went now.
fn hidden_turn(root: &WlSurface, now: Instant) -> bool {
    with_states(root, |s| {
        s.data_map.insert_if_missing(|| LastLetGo(Cell::new(None)));
        let last = &s.data_map.get::<LastLetGo>().unwrap().0;
        if last.get().is_some_and(|t| now.duration_since(t) < HIDDEN) {
            return false;
        }
        last.set(Some(now));
        true
    })
}

/// Whether anything in the window's tree is held back.
fn waiting(root: &WlSurface) -> bool {
    let mut any = false;
    with_surfaces_surface_tree(root, |_, d| {
        any |= d.cached_state.get::<FifoBarrierCachedState>().current().barrier.is_some();
        any |= d.data_map.get::<CommitTimerBarrierStateUserData>().is_some_and(|t| t.lock().unwrap().next_deadline().is_some());
    });
    any
}

#[derive(Default)]
struct LetGo {
    clients: Vec<Client>,
    /// The soonest time a held commit is for.
    next: Option<Duration>,
    /// A window out of sight is still held.
    held: bool,
}

impl LetGo {
    fn surface(&mut self, surface: &WlSurface, data: &SurfaceData, due: Time<Monotonic>) {
        let mut freed = false;
        if let Some(barrier) = data.cached_state.get::<FifoBarrierCachedState>().current().barrier.take() {
            barrier.signal();
            freed = true;
        }
        if let Some(timers) = data.data_map.get::<CommitTimerBarrierStateUserData>() {
            let mut timers = timers.lock().unwrap();
            freed |= timers.signal_until(due);
            if let Some(next) = timers.next_deadline() {
                let at = duration(Time::<Monotonic>::from(next).into());
                self.next = Some(self.next.map_or(at, |n| n.min(at)));
            }
        }
        if freed
            && let Some(client) = surface.client()
            && !self.clients.contains(&client)
        {
            self.clients.push(client);
        }
    }

    fn finish(self, state: &State, now: Duration, frame: Duration, lands: Duration) {
        if !self.clients.is_empty() {
            let clients = self.clients;
            // Let go once drawing is over: a commit let go can open a window, which wants the
            // display's backend, out of the state while it draws.
            state.handle.insert_idle(move |state| {
                for client in &clients {
                    let _ = crate::handlers::unblock(state, client);
                }
            });
        }
        let mut wait: Option<Duration> = self.held.then_some(HIDDEN);
        if let Some(next) = self.next {
            // Inside the refresh before it's due, so the frame drawn then reaches the screen
            // at that time; and not before the next frame lands, which is too soon for it.
            let until = next.saturating_sub(frame / 2).max(lands).saturating_sub(now);
            wait = Some(wait.map_or(until, |w| w.min(until)));
        }
        let Some(wait) = wait else { return };
        arm(state, Instant::now() + wait);
    }
}

/// Wake up at `at`, unless a wake-up is set for sooner.
pub fn arm(state: &State, at: Instant) {
    if state.pacing.wake.get().is_some_and(|w| w <= at) {
        return;
    }
    state.pacing.wake.set(Some(at));
    let _ = state.handle.insert_source(Timer::from_deadline(at), move |_, _, state| {
        if state.pacing.wake.get() == Some(at) {
            wake(state);
        }
        TimeoutAction::Drop
    });
}

fn duration(t: Timespec) -> Duration {
    Duration::new(t.tv_sec.max(0) as u64, t.tv_nsec.max(0) as u32)
}
