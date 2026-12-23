//! xdg-foreign, versions 1 and 2: a program shares a handle for one of its windows, and
//! another program puts its own window over it. A portal's file chooser or sharing question
//! opens over the app that asked, as that app's dialog, and Flatpak apps' dialogs do the
//! same. GTK 3 (Firefox, Thunderbird, the GTK portal) speaks version 1 and GTK 4 and Qt
//! version 2, so both share one list of handles: a handle from one can be taken by the other.

use std::collections::HashMap;

use smithay::reexports::wayland_protocols::xdg::foreign::zv1::server::{
    zxdg_exported_v1::ZxdgExportedV1,
    zxdg_exporter_v1::{self, ZxdgExporterV1},
    zxdg_imported_v1::{self, ZxdgImportedV1},
    zxdg_importer_v1::{self, ZxdgImporterV1},
};
use smithay::reexports::wayland_protocols::xdg::foreign::zv2::server::{
    zxdg_exported_v2::ZxdgExportedV2,
    zxdg_exporter_v2::{self, ZxdgExporterV2},
    zxdg_imported_v2::{self, ZxdgImportedV2},
    zxdg_importer_v2::{self, ZxdgImporterV2},
};
use smithay::reexports::wayland_server::backend::ClientId;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::reexports::wayland_server::{Client, DataInit, DisplayHandle, New, Resource};
use smithay::wayland::compositor::{add_destruction_hook, get_role, with_states};
use smithay::wayland::shell::is_valid_parent;
use smithay::wayland::shell::xdg::{XDG_TOPLEVEL_ROLE, XdgToplevelSurfaceData};
use smithay::wayland::{Dispatch2, GlobalDispatch2};

use crate::state::State;

pub fn init(dh: &DisplayHandle) {
    dh.create_global::<State, ZxdgExporterV1, _>(1, Global);
    dh.create_global::<State, ZxdgImporterV1, _>(1, Global);
    dh.create_global::<State, ZxdgExporterV2, _>(1, Global);
    dh.create_global::<State, ZxdgImporterV2, _>(1, Global);
}

/// The windows shared now, by handle.
#[derive(Default)]
pub struct Foreign {
    exported: HashMap<String, Export>,
}

struct Export {
    surface: WlSurface,
    imports: Vec<Imported>,
    /// Windows put over it, and through which import.
    children: Vec<(WlSurface, Imported)>,
}

#[derive(Clone, PartialEq)]
enum Imported {
    V1(ZxdgImportedV1),
    V2(ZxdgImportedV2),
}

impl Imported {
    fn destroyed(&self) {
        match self {
            Imported::V1(i) => i.destroyed(),
            Imported::V2(i) => i.destroyed(),
        }
    }
}

pub struct Global;
pub struct Exporter;
pub struct Importer;
/// An exported window's handle.
pub struct Exported(String);
/// The handle an import named.
pub struct Import(String);

/// A handle no one can guess: 32 letters and digits from the kernel's random numbers.
fn new_handle() -> String {
    const LETTERS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let mut bytes = [0u8; 32];
    let mut filled = 0;
    while filled < bytes.len() {
        let n = unsafe { libc::getrandom(bytes[filled..].as_mut_ptr().cast(), bytes.len() - filled, 0) };
        if n > 0 {
            filled += n as usize;
        }
    }
    bytes.iter().map(|b| LETTERS[*b as usize % LETTERS.len()] as char).collect()
}

fn is_toplevel(surface: &WlSurface) -> bool {
    get_role(surface) == Some(XDG_TOPLEVEL_ROLE)
}

fn export(state: &mut State, surface: WlSurface) -> String {
    let handle = new_handle();
    state.foreign.exported.insert(handle.clone(), Export { surface: surface.clone(), imports: Vec::new(), children: Vec::new() });
    let gone = handle.clone();
    add_destruction_hook::<State, _>(&surface, move |state, _| unexport(state, &gone));
    handle
}

/// A handle stops working: its window or its exported object went. Every import of it is
/// told, and the windows put over it through them are on their own again.
fn unexport(state: &mut State, handle: &str) {
    let Some(export) = state.foreign.exported.remove(handle) else { return };
    for import in &export.imports {
        import.destroyed();
    }
    for (child, _) in &export.children {
        unparent(child, &export.surface);
    }
}

fn import(state: &mut State, handle: &str, imported: Imported) {
    match state.foreign.exported.get_mut(handle) {
        Some(export) => export.imports.push(imported),
        None => imported.destroyed(),
    }
}

/// An import went: the windows put over its window through it are on their own again.
fn unimport(state: &mut State, handle: &str, imported: &Imported) {
    let Some(export) = state.foreign.exported.get_mut(handle) else { return };
    export.imports.retain(|i| i != imported);
    let (gone, kept) = std::mem::take(&mut export.children).into_iter().partition(|(_, i)| i == imported);
    export.children = kept;
    let parent = export.surface.clone();
    for (child, _) in gone {
        unparent(&child, &parent);
    }
}

/// Put `child` over the exported window. False when it can't be: it isn't a window, or it
/// would end up over itself.
fn set_parent_of(state: &mut State, handle: &str, imported: Imported, child: WlSurface) -> bool {
    if !is_toplevel(&child) {
        return false;
    }
    let Some(export) = state.foreign.exported.get_mut(handle) else { return true };
    let parent = export.surface.clone();
    if !is_valid_parent(&child, &parent) {
        return false;
    }
    with_states(&child, |s| {
        if let Some(data) = s.data_map.get::<XdgToplevelSurfaceData>() {
            data.lock().unwrap().parent = Some(parent.clone());
        }
    });
    export.children.retain(|(c, _)| c != &child);
    export.children.push((child.clone(), imported));
    state.parent_changed(&child);
    true
}

fn unparent(child: &WlSurface, parent: &WlSurface) {
    if !child.is_alive() {
        return;
    }
    with_states(child, |s| {
        if let Some(data) = s.data_map.get::<XdgToplevelSurfaceData>() {
            let mut role = data.lock().unwrap();
            if role.parent.as_ref() == Some(parent) {
                role.parent = None;
            }
        }
    });
}

macro_rules! globals {
    ($($interface:ty => $data:expr),*) => {$(
        impl GlobalDispatch2<$interface, State> for Global {
            fn bind(&self, _: &mut State, _: &DisplayHandle, _: &Client, resource: New<$interface>, data_init: &mut DataInit<'_, State>) {
                data_init.init(resource, $data);
            }
        }
    )*};
}
globals!(ZxdgExporterV1 => Exporter, ZxdgExporterV2 => Exporter, ZxdgImporterV1 => Importer, ZxdgImporterV2 => Importer);

impl Dispatch2<ZxdgExporterV1, State> for Exporter {
    fn request(&self, state: &mut State, _: &Client, _: &ZxdgExporterV1, request: zxdg_exporter_v1::Request, _: &DisplayHandle, data_init: &mut DataInit<'_, State>) {
        if let zxdg_exporter_v1::Request::Export { id, surface } = request {
            let handle = export(state, surface);
            data_init.init(id, Exported(handle.clone())).handle(handle);
        }
    }
}

impl Dispatch2<ZxdgExporterV2, State> for Exporter {
    fn request(&self, state: &mut State, _: &Client, exporter: &ZxdgExporterV2, request: zxdg_exporter_v2::Request, _: &DisplayHandle, data_init: &mut DataInit<'_, State>) {
        if let zxdg_exporter_v2::Request::ExportToplevel { id, surface } = request {
            if !is_toplevel(&surface) {
                exporter.post_error(zxdg_exporter_v2::Error::InvalidSurface, "the surface isn't an xdg_toplevel");
                return;
            }
            let handle = export(state, surface);
            data_init.init(id, Exported(handle.clone())).handle(handle);
        }
    }
}

impl Dispatch2<ZxdgExportedV1, State> for Exported {
    fn request(&self, _: &mut State, _: &Client, _: &ZxdgExportedV1, _: <ZxdgExportedV1 as Resource>::Request, _: &DisplayHandle, _: &mut DataInit<'_, State>) {}

    fn destroyed(&self, state: &mut State, _: ClientId, _: &ZxdgExportedV1) {
        unexport(state, &self.0);
    }
}

impl Dispatch2<ZxdgExportedV2, State> for Exported {
    fn request(&self, _: &mut State, _: &Client, _: &ZxdgExportedV2, _: <ZxdgExportedV2 as Resource>::Request, _: &DisplayHandle, _: &mut DataInit<'_, State>) {}

    fn destroyed(&self, state: &mut State, _: ClientId, _: &ZxdgExportedV2) {
        unexport(state, &self.0);
    }
}

impl Dispatch2<ZxdgImporterV1, State> for Importer {
    fn request(&self, state: &mut State, _: &Client, _: &ZxdgImporterV1, request: zxdg_importer_v1::Request, _: &DisplayHandle, data_init: &mut DataInit<'_, State>) {
        if let zxdg_importer_v1::Request::Import { id, handle } = request {
            let imported = data_init.init(id, Import(handle.clone()));
            import(state, &handle, Imported::V1(imported));
        }
    }
}

impl Dispatch2<ZxdgImporterV2, State> for Importer {
    fn request(&self, state: &mut State, _: &Client, _: &ZxdgImporterV2, request: zxdg_importer_v2::Request, _: &DisplayHandle, data_init: &mut DataInit<'_, State>) {
        if let zxdg_importer_v2::Request::ImportToplevel { id, handle } = request {
            let imported = data_init.init(id, Import(handle.clone()));
            import(state, &handle, Imported::V2(imported));
        }
    }
}

impl Dispatch2<ZxdgImportedV1, State> for Import {
    fn request(&self, state: &mut State, _: &Client, imported: &ZxdgImportedV1, request: zxdg_imported_v1::Request, _: &DisplayHandle, _: &mut DataInit<'_, State>) {
        if let zxdg_imported_v1::Request::SetParentOf { surface } = request {
            // Version 1 has no error for a surface that isn't a window: it's ignored.
            set_parent_of(state, &self.0, Imported::V1(imported.clone()), surface);
        }
    }

    fn destroyed(&self, state: &mut State, _: ClientId, imported: &ZxdgImportedV1) {
        unimport(state, &self.0, &Imported::V1(imported.clone()));
    }
}

impl Dispatch2<ZxdgImportedV2, State> for Import {
    fn request(&self, state: &mut State, _: &Client, imported: &ZxdgImportedV2, request: zxdg_imported_v2::Request, _: &DisplayHandle, _: &mut DataInit<'_, State>) {
        if let zxdg_imported_v2::Request::SetParentOf { surface } = request
            && !set_parent_of(state, &self.0, Imported::V2(imported.clone()), surface)
        {
            imported.post_error(zxdg_imported_v2::Error::InvalidSurface, "the surface isn't an xdg_toplevel, or can't go over this one");
        }
    }

    fn destroyed(&self, state: &mut State, _: ClientId, imported: &ZxdgImportedV2) {
        unimport(state, &self.0, &Imported::V2(imported.clone()));
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::net::UnixStream;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    use wayland_client::protocol::{wl_compositor::WlCompositor, wl_registry, wl_surface::WlSurface as ClientSurface};
    use wayland_client::{Connection, Dispatch, EventQueue, Proxy, QueueHandle};
    use wayland_protocols::xdg::foreign::zv1::client::{
        zxdg_imported_v1::{self as imported_v1, ZxdgImportedV1 as ClientImportedV1},
        zxdg_importer_v1::ZxdgImporterV1 as ClientImporterV1,
    };
    use wayland_protocols::xdg::foreign::zv2::client::{
        zxdg_exported_v2::{self as exported_v2, ZxdgExportedV2 as ClientExportedV2},
        zxdg_exporter_v2::ZxdgExporterV2 as ClientExporterV2,
    };
    use wayland_protocols::xdg::shell::client::{
        xdg_surface::XdgSurface,
        xdg_toplevel::XdgToplevel as ClientToplevel,
        xdg_wm_base::{self, XdgWmBase},
    };

    use super::*;
    use crate::state::ClientState;

    #[derive(Default)]
    struct Client {
        globals: Vec<(u32, String)>,
        handle: Option<String>,
        destroyed: bool,
    }

    impl Dispatch<wl_registry::WlRegistry, ()> for Client {
        fn event(state: &mut Self, _: &wl_registry::WlRegistry, event: wl_registry::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
            if let wl_registry::Event::Global { name, interface, .. } = event {
                state.globals.push((name, interface));
            }
        }
    }
    impl Dispatch<XdgWmBase, ()> for Client {
        fn event(_: &mut Self, base: &XdgWmBase, event: xdg_wm_base::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
            if let xdg_wm_base::Event::Ping { serial } = event {
                base.pong(serial);
            }
        }
    }
    impl Dispatch<ClientExportedV2, ()> for Client {
        fn event(state: &mut Self, _: &ClientExportedV2, event: exported_v2::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
            if let exported_v2::Event::Handle { handle } = event {
                state.handle = Some(handle);
            }
        }
    }
    impl Dispatch<ClientImportedV1, ()> for Client {
        fn event(state: &mut Self, _: &ClientImportedV1, event: imported_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
            if let imported_v1::Event::Destroyed = event {
                state.destroyed = true;
            }
        }
    }
    wayland_client::delegate_noop!(Client: ignore WlCompositor);
    wayland_client::delegate_noop!(Client: ignore ClientSurface);
    wayland_client::delegate_noop!(Client: ignore XdgSurface);
    wayland_client::delegate_noop!(Client: ignore ClientToplevel);
    wayland_client::delegate_noop!(Client: ignore ClientExporterV2);
    wayland_client::delegate_noop!(Client: ignore ClientImporterV1);

    struct Connected {
        queue: EventQueue<Client>,
        state: Client,
        registry: wl_registry::WlRegistry,
        _conn: Connection,
    }

    impl Connected {
        fn new(stream: UnixStream) -> Connected {
            let conn = Connection::from_socket(stream).unwrap();
            let mut queue = conn.new_event_queue();
            let registry = conn.display().get_registry(&queue.handle(), ());
            let mut state = Client::default();
            queue.roundtrip(&mut state).unwrap();
            Connected { queue, state, registry, _conn: conn }
        }

        fn bind<I: Proxy + 'static>(&self, version: u32) -> I
        where
            Client: Dispatch<I, ()>,
        {
            let name = self.state.globals.iter().find(|(_, i)| i == I::interface().name).unwrap().0;
            self.registry.bind(name, version, &self.queue.handle(), ())
        }

        /// A window with nothing drawn yet: an xdg_toplevel.
        fn window(&self) -> ClientSurface {
            let surface = self.bind::<WlCompositor>(4).create_surface(&self.queue.handle(), ());
            let xdg = self.bind::<XdgWmBase>(1).get_xdg_surface(&surface, &self.queue.handle(), ());
            xdg.get_toplevel(&self.queue.handle(), ());
            surface.commit();
            surface
        }

        fn roundtrip(&mut self) {
            self.queue.roundtrip(&mut self.state).unwrap();
        }
    }

    /// One program exports its window with version 2 (GTK 4); another, speaking only version 1
    /// as GTK 3 and the GTK portal do, imports it and puts its own window over it. When the
    /// export goes, the import is told, and the dialog is on its own again.
    #[test]
    fn a_window_exported_with_v2_takes_a_v1_dialog() {
        let dir = std::env::temp_dir().join(format!("softcore-foreign-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // Safety: set before the compositor's thread starts, and read only by it.
        unsafe { std::env::set_var("XDG_RUNTIME_DIR", &dir) };
        let (to_test, streams) = std::sync::mpsc::channel();
        let (ask, asked) = std::sync::mpsc::channel::<()>();
        let (answer, answers) = std::sync::mpsc::channel();
        static STOP: AtomicBool = AtomicBool::new(false);
        let server = std::thread::spawn(move || {
            let mut event_loop = smithay::reexports::calloop::EventLoop::<State>::try_new().unwrap();
            let display = smithay::reexports::wayland_server::Display::<State>::new().unwrap();
            let mut state = State::new(display, event_loop.handle(), event_loop.get_signal(), true, crate::config::Config::default());
            for _ in 0..2 {
                let (ours, theirs) = UnixStream::pair().unwrap();
                state.dh.insert_client(ours, Arc::new(ClientState::default())).unwrap();
                to_test.send(theirs).unwrap();
            }
            while !STOP.load(Ordering::Relaxed) {
                event_loop.dispatch(Some(Duration::from_millis(5)), &mut state).unwrap();
                let _ = state.dh.flush_clients();
                if asked.try_recv().is_ok() {
                    // How many windows have a parent.
                    let parented = state.xdg_shell_state.toplevel_surfaces().iter().filter(|t| t.parent().is_some()).count();
                    answer.send((parented, state.foreign.exported.len())).unwrap();
                }
            }
        });
        let mut app = Connected::new(streams.recv().unwrap());
        let mut portal = Connected::new(streams.recv().unwrap());
        let parented = || {
            ask.send(()).unwrap();
            answers.recv().unwrap()
        };

        let parent = app.window();
        let exported = app.bind::<ClientExporterV2>(1).export_toplevel(&parent, &app.queue.handle(), ());
        app.roundtrip();
        let handle = app.state.handle.clone().expect("no handle for the exported window");
        assert_eq!(handle.len(), 32);

        let dialog = portal.window();
        let imported = portal.bind::<ClientImporterV1>(1).import(handle, &portal.queue.handle(), ());
        imported.set_parent_of(&dialog);
        portal.roundtrip();
        assert_eq!(parented(), (1, 1));

        exported.destroy();
        app.roundtrip();
        portal.roundtrip();
        assert!(portal.state.destroyed, "the import wasn't told its window went");
        assert_eq!(parented(), (0, 0));

        // A handle no one exported: told at once.
        let unknown = portal.bind::<ClientImporterV1>(1).import("nothing".into(), &portal.queue.handle(), ());
        portal.state.destroyed = false;
        portal.roundtrip();
        assert!(portal.state.destroyed);
        drop(unknown);

        STOP.store(true, Ordering::Relaxed);
        server.join().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn handles_are_long_and_differ() {
        let (a, b) = (new_handle(), new_handle());
        assert_eq!(a.len(), 32);
        assert!(a.chars().all(|c| c.is_ascii_alphanumeric()));
        assert_ne!(a, b);
    }
}
