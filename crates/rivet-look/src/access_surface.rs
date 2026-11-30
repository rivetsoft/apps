//! A surface drawn without winit in the screen reader's tree. Rivet Shell's panels, dock and
//! pop-ups and the lock screen are Wayland surfaces drawn with egui but not through eframe, so
//! eframe's AccessKit adapter never sees them: each gets one of these. It costs nothing until a
//! screen reader asks; then egui builds the surface's tree every frame and the adapter hands it
//! to AT-SPI, and what the screen reader asks for (a click, focus) comes back as egui input.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use accesskit::{ActionHandler, ActionRequest, ActivationHandler, DeactivationHandler, TreeUpdate};
use eframe::egui::{self, accesskit};

/// Wakes the surface's program, from AccessKit's own thread.
type Wake = Arc<dyn Fn() + Send + Sync>;

#[derive(Default)]
struct Shared {
    active: AtomicBool,
    actions: Mutex<Vec<ActionRequest>>,
}

/// The handlers run on AccessKit's own thread: they note what was asked and wake the program.
struct Handler {
    shared: Arc<Shared>,
    wake: Wake,
}

impl ActivationHandler for Handler {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        self.shared.active.store(true, Ordering::Relaxed);
        (self.wake)();
        None
    }
}

impl ActionHandler for Handler {
    fn do_action(&mut self, request: ActionRequest) {
        self.shared.actions.lock().unwrap_or_else(|e| e.into_inner()).push(request);
        (self.wake)();
    }
}

impl DeactivationHandler for Handler {
    fn deactivate_accessibility(&mut self) {
        self.shared.active.store(false, Ordering::Relaxed);
    }
}

pub struct SurfAccess {
    adapter: accesskit_unix::Adapter,
    shared: Arc<Shared>,
}

impl SurfAccess {
    /// `wake` asks the program for a frame of this surface (it runs on another thread).
    pub fn new(wake: impl Fn() + Send + Sync + 'static) -> SurfAccess {
        let shared = Arc::new(Shared::default());
        let wake: Wake = Arc::new(wake);
        let h = || Handler { shared: shared.clone(), wake: wake.clone() };
        let mut adapter = accesskit_unix::Adapter::new(h(), h(), h());
        adapter.update_window_focus_state(true);
        SurfAccess { adapter, shared }
    }

    /// Whether this surface has the keyboard, so the screen reader follows the right one.
    pub fn set_focused(&mut self, focused: bool) {
        self.adapter.update_window_focus_state(focused);
    }

    /// Before a frame: build the tree while a screen reader listens, and pass on what it asked.
    pub fn before(&self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        if !self.shared.active.load(Ordering::Relaxed) {
            ctx.disable_accesskit();
            return;
        }
        ctx.enable_accesskit();
        let asked = std::mem::take(&mut *self.shared.actions.lock().unwrap_or_else(|e| e.into_inner()));
        raw.events.extend(asked.into_iter().map(egui::Event::AccessKitActionRequest));
    }

    /// After a frame: hand its tree to the screen reader, with the surface named.
    pub fn after(&mut self, out: &mut egui::PlatformOutput, name: &str) {
        let Some(mut update) = out.accesskit_update.take() else { return };
        if let Some(root) = update.tree.as_ref().map(|t| t.root)
            && let Some((_, node)) = update.nodes.iter_mut().find(|(id, _)| *id == root)
        {
            node.set_label(name);
        }
        self.adapter.update_if_active(|| update);
    }
}
