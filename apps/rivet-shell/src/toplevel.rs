//! Open windows from the compositor's own window list, for compositors the shell has no other
//! way to ask (Sway, mango and others built on wlroots): each window's app id and title, which
//! one has the focus, and closing them.
//!
//! A thread of its own holds a second Wayland connection and follows the window list through
//! wlr-foreign-toplevel-management, which also closes windows. Where a compositor has only
//! ext-foreign-toplevel-list, the shell knows which apps are open but not which has the focus,
//! and can't close them. Where it has neither, nothing here is used and the shell asks the
//! compositor the way it did before.

use std::sync::Mutex;

use wayland_client::backend::ObjectId;
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::wl_registry;
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle, event_created_child};
use wayland_protocols::ext::foreign_toplevel_list::v1::client::{ext_foreign_toplevel_handle_v1 as ext_handle, ext_foreign_toplevel_list_v1 as ext_list};
use wayland_protocols_wlr::foreign_toplevel::v1::client::{zwlr_foreign_toplevel_handle_v1 as wlr_handle, zwlr_foreign_toplevel_manager_v1 as wlr_manager};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Window {
    pub app_id: String,
    pub title: String,
    /// Has the focus (always false from the list-only protocol, which doesn't say).
    pub active: bool,
}

/// What the status thread reads, while the connection lasts.
struct Shared {
    windows: Vec<Window>,
    /// The list can close windows (the full protocol).
    closes: bool,
    /// Each window that can be closed, with its app id in lower case.
    closable: Vec<(String, wlr_handle::ZwlrForeignToplevelHandleV1)>,
    conn: Connection,
}

static SHARED: Mutex<Option<Shared>> = Mutex::new(None);

/// Follow the window list on a thread; `changed` is called after each change. Nothing happens
/// on a compositor with neither protocol.
pub fn start(changed: impl Fn() + Send + 'static) {
    let _ = std::thread::Builder::new().name("rivet-shell windows".into()).spawn(move || {
        if let Err(e) = run(&changed) {
            eprintln!("rivet-shell: the window list stopped: {e}");
        }
        if let Ok(mut s) = SHARED.lock() {
            *s = None;
        }
        changed();
    });
}

/// The open windows, or None when the compositor doesn't list them this way.
pub fn windows() -> Option<Vec<Window>> {
    SHARED.lock().ok()?.as_ref().map(|s| s.windows.clone())
}

/// Whether windows can be closed through the list.
pub fn can_close() -> bool {
    SHARED.lock().is_ok_and(|s| s.as_ref().is_some_and(|s| s.closes))
}

/// Close every window whose app id (lowercase) is one of `ids`.
pub fn close(ids: &[String]) {
    let Ok(s) = SHARED.lock() else { return };
    let Some(s) = s.as_ref() else { return };
    for (_, h) in s.closable.iter().filter(|(id, _)| ids.contains(id)) {
        h.close();
    }
    let _ = s.conn.flush();
}

enum Handle {
    Wlr(wlr_handle::ZwlrForeignToplevelHandleV1),
    Ext(ext_handle::ExtForeignToplevelHandleV1),
}

impl Handle {
    fn id(&self) -> ObjectId {
        match self {
            Handle::Wlr(h) => h.id(),
            Handle::Ext(h) => h.id(),
        }
    }
}

/// One window: what it is (once the compositor has said all of it), and what is still arriving.
struct Entry {
    handle: Handle,
    now: Option<Window>,
    next: Window,
}

#[derive(Default)]
struct Worker {
    list: Vec<Entry>,
    changed: bool,
}

impl Worker {
    fn add(&mut self, handle: Handle) {
        self.list.push(Entry { handle, now: None, next: Window::default() });
    }

    fn next(&mut self, id: ObjectId, f: impl FnOnce(&mut Window)) {
        if let Some(e) = self.list.iter_mut().find(|e| e.handle.id() == id) {
            f(&mut e.next);
        }
    }

    fn done(&mut self, id: ObjectId) {
        if let Some(e) = self.list.iter_mut().find(|e| e.handle.id() == id) {
            e.now = Some(e.next.clone());
            self.changed = true;
        }
    }

    fn closed(&mut self, id: ObjectId) {
        self.list.retain(|e| e.handle.id() != id);
        self.changed = true;
    }

    fn publish(&self, conn: &Connection, closes: bool) {
        let shown: Vec<(&Entry, &Window)> = self.list.iter().filter_map(|e| e.now.as_ref().map(|w| (e, w))).collect();
        let windows = shown.iter().map(|(_, w)| (*w).clone()).collect();
        let closable = shown
            .iter()
            .filter_map(|(e, w)| match &e.handle {
                Handle::Wlr(h) => Some((w.app_id.to_lowercase(), h.clone())),
                Handle::Ext(_) => None,
            })
            .collect();
        if let Ok(mut s) = SHARED.lock() {
            *s = Some(Shared { windows, closes, closable, conn: conn.clone() });
        }
    }
}

fn run(changed: &dyn Fn()) -> Result<(), String> {
    let conn = Connection::connect_to_env().map_err(|e| format!("no Wayland session ({e})"))?;
    let (globals, mut queue) = registry_queue_init::<Worker>(&conn).map_err(|e| e.to_string())?;
    let qh = queue.handle();
    // The full protocol first: it also says which window has the focus, and closes them.
    let closes = globals.bind::<wlr_manager::ZwlrForeignToplevelManagerV1, _, _>(&qh, 1..=3, ()).is_ok();
    if !closes && globals.bind::<ext_list::ExtForeignToplevelListV1, _, _>(&qh, 1..=1, ()).is_err() {
        return Ok(());
    }
    let mut w = Worker::default();
    queue.roundtrip(&mut w).map_err(|e| e.to_string())?;
    w.publish(&conn, closes);
    changed();
    loop {
        queue.blocking_dispatch(&mut w).map_err(|e| format!("the Wayland connection ended ({e})"))?;
        if std::mem::take(&mut w.changed) {
            w.publish(&conn, closes);
            changed();
        }
    }
}

/// Whether a wlr window's state (an array of 32-bit values) includes "activated".
fn activated(state: &[u8]) -> bool {
    state.as_chunks::<4>().0.iter().any(|c| u32::from_ne_bytes(*c) == wlr_handle::State::Activated as u32)
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Worker {
    fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}

impl Dispatch<wlr_manager::ZwlrForeignToplevelManagerV1, ()> for Worker {
    fn event(w: &mut Self, _: &wlr_manager::ZwlrForeignToplevelManagerV1, ev: wlr_manager::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let wlr_manager::Event::Toplevel { toplevel } = ev {
            w.add(Handle::Wlr(toplevel));
        }
    }

    event_created_child!(Worker, wlr_manager::ZwlrForeignToplevelManagerV1, [
        wlr_manager::EVT_TOPLEVEL_OPCODE => (wlr_handle::ZwlrForeignToplevelHandleV1, ())
    ]);
}

impl Dispatch<wlr_handle::ZwlrForeignToplevelHandleV1, ()> for Worker {
    fn event(w: &mut Self, h: &wlr_handle::ZwlrForeignToplevelHandleV1, ev: wlr_handle::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match ev {
            wlr_handle::Event::Title { title } => w.next(h.id(), |n| n.title = title),
            wlr_handle::Event::AppId { app_id } => w.next(h.id(), |n| n.app_id = app_id),
            wlr_handle::Event::State { state } => w.next(h.id(), |n| n.active = activated(&state)),
            wlr_handle::Event::Done => w.done(h.id()),
            wlr_handle::Event::Closed => {
                w.closed(h.id());
                h.destroy();
            }
            _ => {}
        }
    }
}

impl Dispatch<ext_list::ExtForeignToplevelListV1, ()> for Worker {
    fn event(w: &mut Self, _: &ext_list::ExtForeignToplevelListV1, ev: ext_list::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let ext_list::Event::Toplevel { toplevel } = ev {
            w.add(Handle::Ext(toplevel));
        }
    }

    event_created_child!(Worker, ext_list::ExtForeignToplevelListV1, [
        ext_list::EVT_TOPLEVEL_OPCODE => (ext_handle::ExtForeignToplevelHandleV1, ())
    ]);
}

impl Dispatch<ext_handle::ExtForeignToplevelHandleV1, ()> for Worker {
    fn event(w: &mut Self, h: &ext_handle::ExtForeignToplevelHandleV1, ev: ext_handle::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match ev {
            ext_handle::Event::Title { title } => w.next(h.id(), |n| n.title = title),
            ext_handle::Event::AppId { app_id } => w.next(h.id(), |n| n.app_id = app_id),
            ext_handle::Event::Done => w.done(h.id()),
            ext_handle::Event::Closed => {
                w.closed(h.id());
                h.destroy();
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_activated_from_the_state() {
        let state = |v: &[u32]| v.iter().flat_map(|x| x.to_ne_bytes()).collect::<Vec<u8>>();
        assert!(activated(&state(&[0, 2])));
        assert!(!activated(&state(&[0, 1, 3])));
        assert!(!activated(&[]));
    }

    /// In a Wayland session with either protocol: print the open windows, and close the ones
    /// whose app id is in RIVET_SHELL_CLOSE.
    /// `cargo test -p rivet-shell toplevels_live -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn toplevels_live() {
        start(|| {});
        std::thread::sleep(std::time::Duration::from_millis(500));
        println!("{:#?}\ncloses: {}", windows(), can_close());
        if let Ok(id) = std::env::var("RIVET_SHELL_CLOSE") {
            close(&[id.to_lowercase()]);
            std::thread::sleep(std::time::Duration::from_millis(500));
            println!("after closing {id}: {:#?}", windows());
        }
    }
}
