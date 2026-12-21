//! What a frame on a display of its own did with each surface: which display each one is
//! shown on first (its frames and its feedback follow that one), whether it went to the
//! screen as it is or was drawn, and when it got there (wp-presentation-time). Also the
//! formats a window with the whole display should draw in to go to the screen as it is.

use smithay::backend::allocator::Modifier;
use smithay::backend::allocator::format::FormatSet;
use smithay::backend::drm::DrmSurface;
use smithay::backend::renderer::element::{RenderElementStates, default_primary_scanout_output_compare};
use smithay::desktop::layer_map_for_output;
use smithay::desktop::utils::{OutputPresentationFeedback, surface_presentation_feedback_flags_from_states, surface_primary_scanout_output, take_presentation_feedback_surface_tree, update_surface_primary_scanout_output, with_surfaces_surface_tree};
use smithay::input::pointer::CursorImageStatus;
use smithay::output::Output;
use smithay::reexports::wayland_protocols::wp::linux_dmabuf::zv1::server::zwp_linux_dmabuf_feedback_v1::TrancheFlags;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::wayland::dmabuf::{DmabufFeedback, DmabufFeedbackBuilder};

use crate::state::State;

/// What a window is told about buffers: the usual (draw on the GPU, in a format it can read),
/// and for one with the whole display, the display's own formats first, which can go to the
/// screen without being drawn again. A window with the whole display is told as it gets it,
/// before the size that comes with it, since most programs choose their buffers' format only
/// when their size changes.
pub struct Feedback {
    pub render: DmabufFeedback,
    pub scanout: DmabufFeedback,
}

impl Feedback {
    /// For a display: `main` is the GPU that draws, `render` what it can read, `surface`
    /// the display's main plane and overlays.
    pub fn new(main: libc::dev_t, render: &FormatSet, surface: &DrmSurface) -> Option<Feedback> {
        // Only formats Softcore can also draw from, so a frame that can't go to the screen as
        // it is can always be drawn instead; and only with modifiers named, since a buffer laid
        // out as its driver chose can't be known to suit the display.
        let planes = surface.planes();
        let scanout_formats: FormatSet = surface.plane_info().formats.iter().copied().chain(planes.overlay.iter().flat_map(|p| p.formats.iter().copied())).collect::<FormatSet>().intersection(render).copied().filter(|f| f.modifier != Modifier::Invalid).collect();
        let builder = DmabufFeedbackBuilder::new(main, render.clone());
        let render_feedback = builder.clone().build().ok()?;
        let device = surface.device_fd().dev_id().ok()?;
        let scanout = builder.add_preference_tranche(device, TrancheFlags::Scanout, scanout_formats, 4u32..=6).build().ok()?;
        Some(Feedback { render: render_feedback, scanout })
    }
}

/// Every surface on a display, with what to call it by: windows with their menus, the
/// shell's layers, the lock screen and the pointer's own picture.
fn each_surface(state: &State, output: &Output, mut f: impl FnMut(&WlSurface, &smithay::wayland::compositor::SurfaceData)) {
    let name = output.name();
    for win in state.wins.values() {
        if win.output.as_deref() == Some(name.as_str()) {
            win.window.with_surfaces(&mut f);
        }
    }
    for layer in layer_map_for_output(output).layers() {
        layer.with_surfaces(&mut f);
    }
    for (o, s) in &state.lock.surfaces {
        if o == output {
            with_surfaces_surface_tree(s.wl_surface(), &mut f);
        }
    }
    if let CursorImageStatus::Surface(s) = &state.cursor_status {
        with_surfaces_surface_tree(s, &mut f);
    }
}

/// After a frame is put together: note which display each surface was shown on.
pub fn after_render(state: &State, output: &Output, states: &RenderElementStates) {
    each_surface(state, output, |surface, data| {
        update_surface_primary_scanout_output(surface, output, data, None, states, default_primary_scanout_output_compare);
    });
}

/// The presentation feedback asked for by everything in this frame, answered when it reaches
/// the screen. A surface that went there as it is says so (zero-copy).
pub fn take_feedback(state: &State, output: &Output, states: &RenderElementStates) -> OutputPresentationFeedback {
    let mut feedback = OutputPresentationFeedback::new(output);
    let mut roots = Vec::new();
    for win in state.wins.values() {
        if win.output.as_deref() == Some(output.name().as_str())
            && let Some(t) = win.window.toplevel()
        {
            roots.push(t.wl_surface().clone());
            for (popup, _) in smithay::desktop::PopupManager::popups_for_surface(t.wl_surface()) {
                roots.push(popup.wl_surface().clone());
            }
        }
    }
    for layer in layer_map_for_output(output).layers() {
        roots.push(layer.wl_surface().clone());
    }
    for (o, s) in &state.lock.surfaces {
        if o == output {
            roots.push(s.wl_surface().clone());
        }
    }
    if let CursorImageStatus::Surface(s) = &state.cursor_status {
        roots.push(s.clone());
    }
    for root in roots {
        take_presentation_feedback_surface_tree(&root, &mut feedback, surface_primary_scanout_output, |surface, _| surface_presentation_feedback_flags_from_states(surface, None, states));
    }
    feedback
}
