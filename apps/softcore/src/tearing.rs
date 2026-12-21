//! wp-tearing-control: a surface (a game, mostly) says it would rather show each frame at
//! once, torn, than wait for the display to refresh. The hint is kept with the surface's other
//! state and applied on commit, as the protocol says; `wants_tearing` reads it.

use std::sync::atomic::{AtomicBool, Ordering};

use smithay::reexports::wayland_protocols::wp::tearing_control::v1::server::wp_tearing_control_manager_v1::{self, WpTearingControlManagerV1};
use smithay::reexports::wayland_protocols::wp::tearing_control::v1::server::wp_tearing_control_v1::{self, WpTearingControlV1};
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::reexports::wayland_server::{Client, DataInit, DisplayHandle, New, Resource, Weak};
use smithay::wayland::compositor::{Cacheable, with_states};
use smithay::wayland::{Dispatch2, GlobalDispatch2};

use crate::state::State;

pub fn init(dh: &DisplayHandle) {
    dh.create_global::<State, WpTearingControlManagerV1, _>(1, Manager);
}

/// Whether the surface asked for its frames to be shown at once (the `async` hint).
pub fn wants_tearing(surface: &WlSurface) -> bool {
    with_states(surface, |s| s.cached_state.get::<Hint>().current().tear)
}

/// The surface's hint, double-buffered with its other state.
#[derive(Clone, Copy, Debug, Default)]
struct Hint {
    tear: bool,
}

impl Cacheable for Hint {
    fn commit(&mut self, _dh: &DisplayHandle) -> Self {
        *self
    }

    fn merge_into(self, into: &mut Self, _dh: &DisplayHandle) {
        *into = self;
    }
}

/// A surface has a tearing-control object: a second one is an error.
#[derive(Default)]
struct Taken(AtomicBool);

pub struct Manager;

pub struct Control {
    surface: Weak<WlSurface>,
}

impl GlobalDispatch2<WpTearingControlManagerV1, State> for Manager {
    fn bind(&self, _state: &mut State, _dh: &DisplayHandle, _client: &Client, resource: New<WpTearingControlManagerV1>, data_init: &mut DataInit<'_, State>) {
        data_init.init(resource, Manager);
    }
}

impl Dispatch2<WpTearingControlManagerV1, State> for Manager {
    fn request(&self, _state: &mut State, _client: &Client, manager: &WpTearingControlManagerV1, request: wp_tearing_control_manager_v1::Request, _dh: &DisplayHandle, data_init: &mut DataInit<'_, State>) {
        if let wp_tearing_control_manager_v1::Request::GetTearingControl { id, surface } = request {
            let taken = with_states(&surface, |s| {
                s.data_map.insert_if_missing_threadsafe(Taken::default);
                s.data_map.get::<Taken>().unwrap().0.swap(true, Ordering::SeqCst)
            });
            if taken {
                manager.post_error(wp_tearing_control_manager_v1::Error::TearingControlExists, "the surface already has a tearing control object");
                return;
            }
            data_init.init(id, Control { surface: surface.downgrade() });
        }
    }
}

impl Dispatch2<WpTearingControlV1, State> for Control {
    fn request(&self, _state: &mut State, _client: &Client, _resource: &WpTearingControlV1, request: wp_tearing_control_v1::Request, _dh: &DisplayHandle, _data_init: &mut DataInit<'_, State>) {
        let Ok(surface) = self.surface.upgrade() else { return };
        match request {
            wp_tearing_control_v1::Request::SetPresentationHint { hint } => {
                let tear = matches!(hint.into_result(), Ok(wp_tearing_control_v1::PresentationHint::Async));
                with_states(&surface, |s| s.cached_state.get::<Hint>().pending().tear = tear);
            }
            // Back to waiting for the refresh, from the next commit on.
            wp_tearing_control_v1::Request::Destroy => {
                with_states(&surface, |s| {
                    s.cached_state.get::<Hint>().pending().tear = false;
                    if let Some(t) = s.data_map.get::<Taken>() {
                        t.0.store(false, Ordering::SeqCst);
                    }
                });
            }
            _ => {}
        }
    }
}
