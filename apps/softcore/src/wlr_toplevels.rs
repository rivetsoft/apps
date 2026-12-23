//! wlr-foreign-toplevel-management: taskbars that aren't Rivet's own (waybar's wlr/taskbar,
//! nwg-panel, sfwbar) ask here which windows there are, and for one to be focused, closed,
//! put away or given the whole screen.
//!
//! After every batch of events what each client was last told about each window is compared
//! with the windows now, and it is sent the difference.

use std::collections::HashMap;

use smithay::output::Output;
use smithay::reexports::wayland_protocols_wlr::foreign_toplevel::v1::server::zwlr_foreign_toplevel_handle_v1::{self, ZwlrForeignToplevelHandleV1};
use smithay::reexports::wayland_protocols_wlr::foreign_toplevel::v1::server::zwlr_foreign_toplevel_manager_v1::{self, ZwlrForeignToplevelManagerV1};
use smithay::reexports::wayland_server::backend::ClientId;
use smithay::reexports::wayland_server::protocol::wl_output::WlOutput;
use smithay::reexports::wayland_server::{Client, DataInit, DisplayHandle, New, Resource};
use smithay::wayland::{Dispatch2, GlobalDispatch2};

use crate::layout::WinId;
use crate::state::State;

const VERSION: u32 = 3;

#[derive(Default)]
pub struct Toplevels {
    managers: Vec<Manager>,
}

struct Manager {
    obj: ZwlrForeignToplevelManagerV1,
    wins: HashMap<WinId, Told>,
}

/// What a client has been told about one window.
struct Told {
    obj: ZwlrForeignToplevelHandleV1,
    title: Option<String>,
    app_id: Option<String>,
    outputs: Vec<WlOutput>,
    flags: Option<Flags>,
    parent: Option<Option<WinId>>,
}

/// How a window is, as the protocol's states say it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Flags {
    pub activated: bool,
    pub maximized: bool,
    pub minimized: bool,
    pub fullscreen: bool,
}

impl Flags {
    /// The state event's array: each state as a 32-bit number. Fullscreen came in version 2.
    pub fn encode(self, version: u32) -> Vec<u8> {
        use zwlr_foreign_toplevel_handle_v1::State as S;
        let all = [(self.maximized, S::Maximized), (self.minimized, S::Minimized), (self.activated, S::Activated), (self.fullscreen && version >= 2, S::Fullscreen)];
        all.into_iter().filter(|(on, _)| *on).flat_map(|(_, s)| (s as u32).to_ne_bytes()).collect()
    }
}

/// A window as it is now.
struct Want {
    id: WinId,
    title: String,
    app_id: String,
    output: Option<Output>,
    flags: Flags,
    parent: Option<WinId>,
}

pub struct Global;
pub struct ManagerData;
/// The window's id.
pub struct HandleData(WinId);

pub fn init(dh: &DisplayHandle) {
    dh.create_global::<State, ZwlrForeignToplevelManagerV1, _>(VERSION, Global);
}

impl GlobalDispatch2<ZwlrForeignToplevelManagerV1, State> for Global {
    fn can_view(&self, client: &Client) -> bool {
        crate::sandbox::trusted(client)
    }

    fn bind(&self, state: &mut State, _: &DisplayHandle, _: &Client, resource: New<ZwlrForeignToplevelManagerV1>, data_init: &mut DataInit<'_, State>) {
        let obj = data_init.init(resource, ManagerData);
        // The next refresh tells it everything.
        state.wlr_toplevels.managers.push(Manager { obj, wins: HashMap::new() });
    }
}

impl Dispatch2<ZwlrForeignToplevelManagerV1, State> for ManagerData {
    fn request(&self, state: &mut State, _: &Client, resource: &ZwlrForeignToplevelManagerV1, request: zwlr_foreign_toplevel_manager_v1::Request, _: &DisplayHandle, _: &mut DataInit<'_, State>) {
        if let zwlr_foreign_toplevel_manager_v1::Request::Stop = request {
            state.wlr_toplevels.managers.retain(|m| m.obj != *resource);
            resource.finished();
        }
    }

    fn destroyed(&self, state: &mut State, _: ClientId, resource: &ZwlrForeignToplevelManagerV1) {
        state.wlr_toplevels.managers.retain(|m| m.obj != *resource);
    }
}

impl Dispatch2<ZwlrForeignToplevelHandleV1, State> for HandleData {
    fn request(&self, state: &mut State, _: &Client, resource: &ZwlrForeignToplevelHandleV1, request: zwlr_foreign_toplevel_handle_v1::Request, _: &DisplayHandle, _: &mut DataInit<'_, State>) {
        use zwlr_foreign_toplevel_handle_v1::Request as R;
        let id = self.0;
        if let R::SetRectangle { width, height, .. } = &request
            && (*width < 0 || *height < 0)
        {
            resource.post_error(zwlr_foreign_toplevel_handle_v1::Error::InvalidRectangle, "width and height can't be negative");
            return;
        }
        // Closed already: the client hasn't heard yet.
        if !state.wins.contains_key(&id) {
            return;
        }
        match request {
            R::Activate { .. } => activate(state, id),
            R::Close => {
                if let Some(t) = state.wins.get(&id).and_then(|w| w.window.toplevel()) {
                    t.send_close();
                }
            }
            R::SetMaximized | R::UnsetMaximized => {
                if state.layout.is_maximized(id) != matches!(request, R::SetMaximized) && state.layout.find(id).is_some() {
                    crate::titlebar::maximize(state, id);
                    state.layer_focus = None;
                }
            }
            // Minimized is put away in the scratchpad, as the scratchpad key does.
            R::SetMinimized => {
                if state.layout.find(id).is_some() {
                    crate::render::start_closing(state, id, crate::effects::Moment::Minimize);
                    state.layout.minimize(id);
                }
            }
            R::UnsetMinimized => {
                state.layout.bring_back(id);
                state.layer_focus = None;
            }
            R::SetFullscreen { output } => {
                if let Some(o) = output.as_ref().and_then(Output::from_resource) {
                    let wins = &state.wins;
                    state.layout.move_window_to_monitor(id, &o.name(), &|w| State::chosen_size(wins, w));
                }
                if let Some(w) = state.wins.get_mut(&id) {
                    w.windowed = false;
                }
                state.layout.set_fullscreen(id, Some(true));
            }
            R::UnsetFullscreen => {
                if let Some(w) = state.wins.get_mut(&id) {
                    w.windowed = false;
                }
                state.layout.set_fullscreen(id, Some(false));
            }
            // Where its button is, for a minimize animation: Softcore has none to aim.
            _ => {}
        }
        state.queue_redraw();
    }
}

/// Focus a window, switching display and workspace to it as the switcher does, and taking
/// it out of the scratchpad first if it was put away.
fn activate(state: &mut State, id: WinId) {
    if state.layout.scratch.contains(&id) {
        state.layout.bring_back(id);
    }
    state.layout.focus_window(id);
    state.layer_focus = None;
}

fn wanted(state: &State) -> Vec<Want> {
    let active = state.layout.active_window();
    let mut ids: Vec<WinId> = state.wins.keys().copied().collect();
    ids.sort_unstable();
    ids.into_iter()
        .filter_map(|id| {
            let win = state.wins.get(&id)?;
            let (title, app_id) = State::title_and_app_id(&win.window);
            // Put away, a window keeps the display it was last on, so a taskbar per display
            // still shows it.
            let output = state.layout.output_of(id).or(win.output.as_deref()).and_then(|n| state.output_named(n)).cloned();
            let flags = Flags { activated: active == Some(id), maximized: state.layout.is_maximized(id), minimized: state.layout.scratch.contains(&id), fullscreen: win.windowed || state.layout.is_fullscreen(id) };
            let parent = win.window.toplevel().and_then(|t| t.parent()).and_then(|p| state.win_for_surface(&p)).filter(|p| *p != id && state.wins.contains_key(p));
            Some(Want { id, title, app_id, output, flags, parent })
        })
        .collect()
}

/// Tells every client what has changed since it was last told.
pub fn refresh(state: &mut State) {
    if state.wlr_toplevels.managers.is_empty() {
        return;
    }
    let want = wanted(state);
    let dh = state.dh.clone();
    state.wlr_toplevels.managers.retain(|m| m.obj.is_alive());
    for m in &mut state.wlr_toplevels.managers {
        let Some(client) = m.obj.client() else { continue };
        let version = m.obj.version();

        // Every new window first, so a parent can be named in the same batch.
        for w in &want {
            if m.wins.contains_key(&w.id) {
                continue;
            }
            let Ok(obj) = client.create_resource::<ZwlrForeignToplevelHandleV1, _, State>(&dh, version, HandleData(w.id)) else { continue };
            m.obj.toplevel(&obj);
            m.wins.insert(w.id, Told { obj, title: None, app_id: None, outputs: Vec::new(), flags: None, parent: None });
        }

        for w in &want {
            let parent = w.parent.and_then(|p| m.wins.get(&p)).filter(|p| p.obj.is_alive()).map(|p| p.obj.clone());
            let Some(t) = m.wins.get_mut(&w.id) else { continue };
            // The client let go of it: nothing more is sent, nor is it made again.
            if !t.obj.is_alive() {
                continue;
            }
            let mut changed = false;
            if t.title.as_ref() != Some(&w.title) {
                t.obj.title(w.title.clone());
                t.title = Some(w.title.clone());
                changed = true;
            }
            if t.app_id.as_ref() != Some(&w.app_id) {
                t.obj.app_id(w.app_id.clone());
                t.app_id = Some(w.app_id.clone());
                changed = true;
            }
            // The client may bind the display after the window shows, or more than once.
            let bound: Vec<WlOutput> = w.output.as_ref().map(|o| o.client_outputs(&client).collect()).unwrap_or_default();
            for o in &bound {
                if !t.outputs.contains(o) {
                    t.obj.output_enter(o);
                    changed = true;
                }
            }
            for o in &t.outputs {
                if !bound.contains(o) && o.is_alive() {
                    t.obj.output_leave(o);
                    changed = true;
                }
            }
            t.outputs = bound;
            if t.flags != Some(w.flags) {
                t.obj.state(w.flags.encode(version));
                t.flags = Some(w.flags);
                changed = true;
            }
            let named = parent.as_ref().map(|_| w.parent).unwrap_or(None);
            if version >= 3 && t.parent != Some(named) {
                t.obj.parent(parent.as_ref());
                t.parent = Some(named);
                changed = true;
            }
            if changed {
                t.obj.done();
            }
        }

        // Windows that have gone.
        m.wins.retain(|id, t| {
            let stays = want.iter().any(|w| w.id == *id);
            if !stays && t.obj.is_alive() {
                t.obj.closed();
            }
            stays
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn states(bytes: &[u8]) -> Vec<u32> {
        bytes.chunks(4).map(|c| u32::from_ne_bytes(c.try_into().unwrap())).collect()
    }

    #[test]
    fn states_are_sent_as_the_protocol_numbers_them() {
        assert!(Flags::default().encode(VERSION).is_empty());
        let all = Flags { activated: true, maximized: true, minimized: true, fullscreen: true };
        assert_eq!(states(&all.encode(3)), vec![0, 1, 2, 3]);
        assert_eq!(states(&Flags { activated: true, ..Default::default() }.encode(3)), vec![2]);
        // A client that bound version 1 has never heard of fullscreen.
        assert_eq!(states(&all.encode(1)), vec![0, 1, 2]);
    }
}
