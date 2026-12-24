//! What a window says about itself beyond its title: that it is another window's dialog
//! (xdg_toplevel.set_parent, or xdg-foreign for another program's window), and a modal one
//! (xdg-dialog); a tag naming what kind of window it is (xdg-toplevel-tag), which window
//! rules can match; and that it rang the bell (xdg-system-bell).
//!
//! A dialog floats over the columns, and over its parent when that has the whole display.
//! While a modal dialog is open, its parent doesn't take
//! the keyboard: focusing the parent focuses the dialog. A window that rings the bell while
//! it doesn't have the focus is marked urgent, as is its workspace, until it gets the focus.

use smithay::reexports::wayland_protocols::xdg::shell::server::xdg_toplevel::XdgToplevel;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::wayland::compositor::with_states;
use smithay::wayland::shell::xdg::dialog::{ToplevelDialogHint, XdgDialogHandler};
use smithay::wayland::shell::xdg::{ToplevelSurface, XdgToplevelSurfaceData};
use smithay::wayland::xdg_system_bell::XdgSystemBellHandler;
use smithay::wayland::xdg_toplevel_tag::{XdgToplevelTagHandler, XdgToplevelTagSurfaceData};

use crate::layout::WinId;
use crate::state::{State, root_surface};

pub fn init(dh: &smithay::reexports::wayland_server::DisplayHandle) {
    smithay::wayland::shell::xdg::dialog::XdgDialogState::new::<State>(dh);
    smithay::wayland::xdg_toplevel_tag::XdgToplevelTagManager::new::<State>(dh);
    smithay::wayland::xdg_system_bell::XdgSystemBellState::new::<State>(dh);
    crate::winicon::init(dh);
}

/// The window's tag, if it set one.
pub fn tag(surface: &WlSurface) -> Option<String> {
    with_states(surface, |s| s.data_map.get::<XdgToplevelTagSurfaceData>().and_then(|d| d.tag()).map(|t| t.to_string()))
}

fn parent(surface: &WlSurface) -> Option<WlSurface> {
    with_states(surface, |s| s.data_map.get::<XdgToplevelSurfaceData>().and_then(|d| d.lock().unwrap().parent.clone()))
}

fn is_modal(surface: &WlSurface) -> bool {
    with_states(surface, |s| s.data_map.get::<XdgToplevelSurfaceData>().is_some_and(|d| d.lock().unwrap().dialog_hint == ToplevelDialogHint::Modal))
}

impl State {
    /// A window became another's dialog, or stopped being one. One already in a column
    /// floats over it then, unless its window rule says it doesn't float. The dialog of a
    /// window with the whole display floats over that window, which stays full screen.
    pub fn parent_changed(&mut self, surface: &WlSurface) {
        let Some(id) = self.win_for_surface(surface) else { return };
        let Some(parent) = parent(surface) else { return };
        let floated = !self.layout.is_floating(id) && self.wins[&id].rule.floating != Some(false);
        if floated {
            self.layout.toggle_floating(id);
        }
        let full = self.win_for_surface(&parent).filter(|p| self.layout.is_fullscreen(*p));
        if let Some(p) = full {
            self.layout.put_over_fullscreen(id, p);
        }
        let over = self.layout.find(id).is_some_and(|(mi, wi)| self.layout.mons[mi].wss[wi].is_over(id));
        if floated || over {
            self.layout.focus_window(id);
            self.queue_redraw();
        }
    }

    /// The modal dialog open over a window, which takes the keyboard in its place: the one
    /// focused last, and the dialog over that one if it has one too. Only one on the same
    /// workspace, so a parent isn't pulled away to another.
    pub fn modal_over(&self, id: WinId) -> Option<WinId> {
        let mut at = id;
        let place = self.layout.find(id)?;
        for _ in 0..8 {
            let surface = self.wins.get(&at)?.window.toplevel()?.wl_surface().clone();
            let next = self.wins.iter().filter(|(other, w)| **other != at && w.window.toplevel().is_some_and(|t| is_modal(t.wl_surface()) && parent(t.wl_surface()).as_ref() == Some(&surface)) && self.layout.find(**other) == Some(place)).max_by_key(|(_, w)| w.focused_at).map(|(other, _)| *other);
            match next {
                Some(n) => at = n,
                None => break,
            }
        }
        (at != id).then_some(at)
    }

    /// Whether a window rang the bell since it last had the focus.
    pub fn is_urgent(&self, id: WinId) -> bool {
        self.layout.active_window() != Some(id) && self.wins.get(&id).is_some_and(|w| w.bell_at.is_some_and(|b| b > w.focused_at))
    }
}

impl XdgDialogHandler for State {
    fn dialog_hint_changed(&mut self, toplevel: ToplevelSurface, hint: ToplevelDialogHint) {
        // A dialog made modal while its parent has the keyboard takes it.
        if hint == ToplevelDialogHint::Modal {
            self.queue_redraw();
        }
        let _ = toplevel;
    }
}

impl XdgToplevelTagHandler for State {
    // A tag given once the window is open may fit other lines of the settings.
    fn set_tag(&mut self, toplevel: XdgToplevel, tag: String) {
        let Some(id) = self.wins.iter().find(|(_, w)| w.window.toplevel().is_some_and(|t| t.xdg_toplevel() == &toplevel)).map(|(id, _)| *id) else { return };
        let (title, app_id) = State::title_and_app_id(&self.wins[&id].window);
        let rule = self.config.window_rule_tagged(&app_id, &title, Some(&tag));
        if let Some(w) = self.wins.get_mut(&id) {
            w.rule = rule;
        }
        self.queue_redraw();
    }
}

impl XdgSystemBellHandler for State {
    fn ring(&mut self, surface: Option<WlSurface>) {
        let Some(surface) = surface else { return };
        let Some(id) = self.win_for_surface(&root_surface(&surface)) else { return };
        if self.layout.active_window() == Some(id) {
            return;
        }
        let now = self.start.elapsed();
        if let Some(w) = self.wins.get_mut(&id) {
            w.bell_at = Some(now);
        }
    }
}
