//! wp-security-context-v1: Flatpak and other sandboxes hand their apps a Wayland socket of
//! their own, made through Softcore, and every client that comes in through it is sandboxed.
//! A sandboxed client doesn't see the privileged globals at all: the ones that read the screen,
//! the clipboard, other windows or the keyboard, type or point for someone, or draw above
//! every window. Everything else works as for any other app.
//!
//! The two lists below are the rule, and the check at the bottom keeps them true: every global
//! Softcore makes is in one or the other, a privileged one is hidden from a sandboxed client, and
//! an unsandboxed client still sees it. A new privileged global is created with [`trusted`] as
//! its filter (`new_with_filter`, or a `can_view` that calls it) and named in [`PRIVILEGED`].

use std::sync::Arc;

use smithay::reexports::wayland_server::Client;
use smithay::wayland::security_context::{SecurityContext, SecurityContextHandler, SecurityContextListenerSource};

use crate::state::{ClientState, State};

/// Hidden from sandboxed clients, by interface name, with why.
#[cfg_attr(not(test), allow(dead_code))]
pub const PRIVILEGED: &[(&str, &str)] = &[
    ("wp_security_context_manager_v1", "would let a sandboxed app make itself a socket without the sandbox"),
    ("zwlr_layer_shell_v1", "draws above every window, and can take every key"),
    ("ext_session_lock_manager_v1", "locks the screen, and could fake the lock screen"),
    ("zwlr_data_control_manager_v1", "reads and sets the clipboard without having the focus"),
    ("zwp_virtual_keyboard_manager_v1", "types into other windows"),
    ("zwlr_virtual_pointer_manager_v1", "moves the pointer and clicks in other windows"),
    ("zwp_input_method_manager_v2", "sees every key typed into a text field"),
    ("ext_foreign_toplevel_list_v1", "lists every window's title and app"),
    ("ext_image_copy_capture_manager_v1", "copies the screen and other windows"),
    ("ext_output_image_capture_source_manager_v1", "names a screen to copy"),
    ("ext_foreign_toplevel_image_capture_source_manager_v1", "names another window to copy"),
    ("ext_workspace_manager_v1", "lists workspaces and switches them"),
    ("ext_data_control_manager_v1", "reads and sets the clipboard without having the focus"),
    ("zwlr_output_manager_v1", "changes every display's mode, place and scale, or turns it off"),
    ("zwlr_foreign_toplevel_manager_v1", "lists every window, and focuses, closes or fullscreens it"),
    ("zwlr_screencopy_manager_v1", "copies the screen"),
    ("zwlr_gamma_control_manager_v1", "tints or darkens every display, and could make it unreadable"),
    ("zwlr_output_power_manager_v1", "turns displays off"),
    ("wp_drm_lease_device_v1", "takes a display (a VR headset) from Softcore and drives it directly"),
];

/// Privileged globals made only on displays of Softcore's own, so the check, which runs with
/// no display, can't see them offered.
#[cfg_attr(not(test), allow(dead_code))]
pub const OWN_DISPLAYS_ONLY: &[&str] = &["wp_drm_lease_device_v1"];

/// What a sandboxed client may bind: what an ordinary app needs to show windows, take input
/// while it has the focus, and draw well.
#[cfg_attr(not(test), allow(dead_code))]
pub const ALLOWED: &[(&str, &str)] = &[
    ("wl_compositor", "surfaces"),
    ("wl_subcompositor", "surfaces inside surfaces"),
    ("wl_shm", "buffers in shared memory"),
    ("zwp_linux_dmabuf_v1", "buffers on the GPU"),
    ("wp_linux_drm_syncobj_manager_v1", "explicit sync for those buffers"),
    ("wl_output", "the displays, as any window needs to know its own"),
    ("zxdg_output_manager_v1", "the displays' names and logical sizes"),
    ("wl_seat", "input, delivered only to the window with the focus"),
    ("wl_data_device_manager", "copy and paste, and drag and drop, while it has the focus"),
    ("zwp_primary_selection_device_manager_v1", "middle-click paste, while it has the focus"),
    ("xdg_wm_base", "windows and menus"),
    ("zxdg_decoration_manager_v1", "who draws the title bar"),
    ("xdg_activation_v1", "asking for the focus with a token another app hands it; its own tokens only while it has the keyboard"),
    ("wp_viewporter", "scaling a buffer to its surface"),
    ("wp_fractional_scale_manager_v1", "drawing sharp at fractional scales"),
    ("wp_single_pixel_buffer_manager_v1", "solid colors"),
    ("wp_cursor_shape_manager_v1", "naming its pointer's shape"),
    ("zwp_idle_inhibit_manager_v1", "keeping the screen on while a video plays"),
    ("ext_idle_notifier_v1", "being told the person is away (Smithay offers no filter for it yet)"),
    ("wp_presentation", "when a frame reached the screen"),
    ("wp_content_type_manager_v1", "saying a surface is a video or a game"),
    ("wp_tearing_control_manager_v1", "a game asking for frames at once"),
    ("wp_color_manager_v1", "saying what its own colors mean, and reading its display's, as wl_output tells its size"),
    ("ext_background_effect_manager_v1", "blur behind its own surfaces"),
    ("zwp_pointer_constraints_v1", "a game holding the pointer in its window"),
    ("zwp_relative_pointer_manager_v1", "how the pointer moves, for games"),
    ("zwp_pointer_gestures_v1", "touchpad gestures over its window"),
    ("zwp_tablet_manager_v2", "pens over its window"),
    ("zwp_text_input_manager_v3", "typing through an input method into its own fields"),
    ("zwp_keyboard_shortcuts_inhibit_manager_v1", "a virtual machine taking keys while it has the focus; Softcore's binding takes them back"),
    ("wp_fifo_manager_v1", "a game's frame waiting for the one before to be shown (Vulkan's FIFO)"),
    ("wp_commit_timing_manager_v1", "a frame waiting for the time it's meant for"),
    ("wp_alpha_modifier_v1", "fading its own surfaces"),
    ("zxdg_exporter_v1", "sharing a handle for its own window, so a portal's dialog opens over it"),
    ("zxdg_exporter_v2", "the same, in version 2"),
    ("zxdg_importer_v1", "putting its own window over one whose handle it was given"),
    ("zxdg_importer_v2", "the same, in version 2"),
    ("xdg_wm_dialog_v1", "saying its window is a dialog, or a modal one"),
    ("xdg_toplevel_tag_manager_v1", "naming what kind of window it is, for window rules"),
    ("xdg_system_bell_v1", "ringing the bell"),
    ("xdg_toplevel_icon_manager_v1", "giving its own window an icon"),
    ("wl_fixes", "destroying its registry"),
];

/// Whether the client may see privileged globals: false for one that came in through a
/// sandbox's socket.
pub fn trusted(client: &Client) -> bool {
    client.get_data::<ClientState>().is_none_or(|c| c.sandbox.is_none())
}

/// Whether a client's request for an activation token (xdg-activation-v1) is kept. The token
/// is what lets a window come forward and take the keyboard, so a sandboxed app is given one
/// only for something the person did (`has_serial`) while it had the keyboard (`focused`), to
/// hand to the app it opens. Apps outside a sandbox, the shell among them, are given one as before.
pub fn may_ask_for_focus(trusted: bool, has_serial: bool, focused: bool) -> bool {
    trusted || (has_serial && focused)
}

/// Whether a client's menu (an xdg popup's grab) is given the keyboard. A sandboxed app gets
/// it only while the keyboard or the pointer is already on one of its surfaces (`focused`),
/// which is where a menu the person opened comes from. Apps outside a sandbox, the shell's
/// panels among them, open menus from surfaces that never have the keyboard.
pub fn may_take_keyboard(trusted: bool, focused: bool) -> bool {
    trusted || focused
}

/// The sandbox a client came in through, if it did.
pub fn sandbox_of(client: &Client) -> Option<&SecurityContext> {
    client.get_data::<ClientState>().and_then(|c| c.sandbox.as_ref())
}

pub fn init(dh: &smithay::reexports::wayland_server::DisplayHandle) {
    smithay::wayland::security_context::SecurityContextState::new::<State, _>(dh, trusted);
}

impl SecurityContextHandler for State {
    fn context_created(&mut self, source: SecurityContextListenerSource, context: SecurityContext) {
        tracing::info!("a sandbox made a socket: {} {}", context.sandbox_engine.as_deref().unwrap_or("(unnamed)"), context.app_id.as_deref().unwrap_or("(no app id)"));
        let inserted = self.handle.insert_source(source, move |stream, _, state: &mut State| {
            let data = ClientState { sandbox: Some(context.clone()), ..Default::default() };
            if let Err(e) = state.dh.insert_client(stream, Arc::new(data)) {
                tracing::warn!("couldn't add a sandboxed client: {e}");
            }
        });
        if let Err(e) = inserted {
            tracing::warn!("couldn't listen on a sandbox's socket: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use std::os::fd::AsFd;
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    use wayland_client::protocol::wl_registry;
    use wayland_client::{Connection, Dispatch, QueueHandle};
    use wayland_protocols::wp::security_context::v1::client::{wp_security_context_manager_v1::WpSecurityContextManagerV1, wp_security_context_v1::WpSecurityContextV1};

    use super::*;

    #[derive(Default)]
    struct Seen(Vec<(u32, String)>);

    impl Dispatch<wl_registry::WlRegistry, ()> for Seen {
        fn event(state: &mut Self, _: &wl_registry::WlRegistry, event: wl_registry::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
            if let wl_registry::Event::Global { name, interface, .. } = event {
                state.0.push((name, interface));
            }
        }
    }
    wayland_client::delegate_noop!(Seen: ignore WpSecurityContextManagerV1);
    wayland_client::delegate_noop!(Seen: ignore WpSecurityContextV1);

    /// The globals a client is shown, and its connection and registry for more.
    fn look(stream: UnixStream) -> (Vec<(u32, String)>, Connection, wayland_client::EventQueue<Seen>, wl_registry::WlRegistry) {
        let conn = Connection::from_socket(stream).unwrap();
        let mut queue = conn.new_event_queue();
        let registry = conn.display().get_registry(&queue.handle(), ());
        let mut seen = Seen::default();
        queue.roundtrip(&mut seen).unwrap();
        (seen.0, conn, queue, registry)
    }

    /// A Softcore with no display of its own, run on a thread, with one ordinary client
    /// connected; a sandboxed client then comes in through a socket made with
    /// wp-security-context-v1, as Flatpak makes one.
    #[test]
    fn a_sandboxed_client_sees_no_privileged_global() {
        let dir = std::env::temp_dir().join(format!("softcore-sandbox-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // Safety: set before the compositor's thread starts, and read only by it.
        unsafe { std::env::set_var("XDG_RUNTIME_DIR", &dir) };
        let (to_client, from_server) = std::sync::mpsc::channel();
        static STOP: AtomicBool = AtomicBool::new(false);
        let server = std::thread::spawn(move || {
            let mut event_loop = smithay::reexports::calloop::EventLoop::<State>::try_new().unwrap();
            let display = smithay::reexports::wayland_server::Display::<State>::new().unwrap();
            let mut state = State::new(display, event_loop.handle(), event_loop.get_signal(), true, crate::config::Config::default());
            let (ours, theirs) = UnixStream::pair().unwrap();
            state.dh.insert_client(ours, Arc::new(ClientState::default())).unwrap();
            to_client.send(theirs).unwrap();
            while !STOP.load(Ordering::Relaxed) {
                event_loop.dispatch(Some(Duration::from_millis(5)), &mut state).unwrap();
                let _ = state.dh.flush_clients();
            }
        });
        let (trusted_sees, _conn, mut queue, registry) = look(from_server.recv().unwrap());
        let names: Vec<&str> = trusted_sees.iter().map(|(_, i)| i.as_str()).collect();
        let classified = |i: &str| PRIVILEGED.iter().chain(ALLOWED).any(|(n, _)| *n == i);
        for i in &names {
            assert!(classified(i), "{i} is neither PRIVILEGED nor ALLOWED in sandbox.rs: say which");
        }
        for (i, _) in PRIVILEGED.iter().filter(|(i, _)| !OWN_DISPLAYS_ONLY.contains(i)) {
            assert!(names.contains(i), "{i} is listed as privileged but Softcore doesn't offer it");
        }

        // As Flatpak does it: a socket to listen on, and a pipe whose closing ends it.
        let (name, _) = trusted_sees.iter().find(|(_, i)| i == "wp_security_context_manager_v1").unwrap();
        let manager: WpSecurityContextManagerV1 = registry.bind(*name, 1, &queue.handle(), ());
        let path = dir.join("sandboxed");
        let listener = UnixListener::bind(&path).unwrap();
        let (close_read, _close_write) = std::io::pipe().unwrap();
        let context = manager.create_listener(listener.as_fd(), close_read.as_fd(), &queue.handle(), ());
        context.set_sandbox_engine("org.flatpak".into());
        context.set_app_id("org.example.App".into());
        context.set_instance_id("1".into());
        context.commit();
        queue.roundtrip(&mut Seen::default()).unwrap();

        let (sandboxed_sees, ..) = look(UnixStream::connect(&path).unwrap());
        let sandboxed: Vec<&str> = sandboxed_sees.iter().map(|(_, i)| i.as_str()).collect();
        for (i, _) in PRIVILEGED {
            assert!(!sandboxed.contains(i), "a sandboxed client was shown {i}");
        }
        for i in &names {
            if ALLOWED.iter().any(|(n, _)| n == i) {
                assert!(sandboxed.contains(i), "a sandboxed client wasn't shown {i}");
            }
        }
        assert!(sandboxed.contains(&"wl_compositor") && sandboxed.contains(&"xdg_wm_base") && sandboxed.contains(&"wl_seat"));

        STOP.store(true, Ordering::Relaxed);
        server.join().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_sandboxed_app_in_the_background_cant_ask_for_the_focus() {
        assert!(may_ask_for_focus(true, false, false), "the shell asks with no window of its own in front");
        assert!(may_ask_for_focus(false, true, true), "a sandboxed app opening a link in another");
        assert!(!may_ask_for_focus(false, true, false));
        assert!(!may_ask_for_focus(false, false, true));
        assert!(!may_ask_for_focus(false, false, false));
    }

    #[test]
    fn a_sandboxed_app_in_the_background_gets_no_menu_grab() {
        assert!(may_take_keyboard(true, false), "the panel's menus open from a surface without the keyboard");
        assert!(may_take_keyboard(false, true), "a sandboxed app's own menu, where the person is");
        assert!(!may_take_keyboard(false, false));
    }

    #[test]
    fn the_lists_dont_overlap_and_say_why() {
        for (n, why) in PRIVILEGED.iter().chain(ALLOWED) {
            assert!(!why.is_empty(), "{n}");
            assert_eq!(PRIVILEGED.iter().chain(ALLOWED).filter(|(m, _)| m == n).count(), 1, "{n} is listed twice");
        }
        for n in OWN_DISPLAYS_ONLY {
            assert!(PRIVILEGED.iter().any(|(m, _)| m == n), "{n} is only made on displays of Softcore's own, but isn't privileged");
        }
    }
}
