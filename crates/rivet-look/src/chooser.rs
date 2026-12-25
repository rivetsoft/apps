//! The file picker every Rivet app uses for Open, Save and choosing a folder.
//!
//! It asks the desktop's own picker through the portal (Rivet Files' when it's set as the
//! picker, else GTK's, KDE's…), on a thread so a frame never waits, and tells the picker which
//! window it belongs to so it opens over it. When there is no picker to ask (no portal, or it
//! fails), a small picker of Rivet's own opens in the window instead.
//!
//! An app keeps one `Chooser`, tags each question with what it's for, and calls
//! `watch` and `show` every frame:
//!
//! ```ignore
//! self.chooser.watch(frame);
//! if let Some((Want::Open, paths)) = self.chooser.show(ctx) { … }
//! self.chooser.ask(Want::Open, Ask::open("Open a Picture").filter(Filter::pictures()));
//! ```
//!
//! `RIVET_CHOOSER=builtin` skips the desktop's picker, for checks and screenshots.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, TryRecvError};

use eframe::egui::{self, Vec2};
pub use rivet_xdg::portal::{Ask, Filter, Mode};

use crate::windows::{self, Chrome, WinState};
use rivet_i18n::t;

/// The app's window as the toolkit gave it, kept as numbers so the app's state stays `Send`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Parent {
    #[default]
    None,
    X11(u64),
    Wayland {
        display: usize,
        surface: usize,
    },
}

type Answer = Result<Vec<PathBuf>, String>;
/// A folder's contents read for the built-in picker: each name, and whether it's a folder.
type Listing = Result<Vec<(String, bool)>, String>;

pub struct Chooser<T> {
    parent: Parent,
    /// The app's context, kept from `show` to wake a frame when the answer comes.
    ctx: Option<egui::Context>,
    waiting: Option<(T, Ask, Receiver<Answer>)>,
    builtin: Option<(T, Builtin)>,
}

impl<T> Default for Chooser<T> {
    fn default() -> Self {
        Chooser { parent: Parent::None, ctx: None, waiting: None, builtin: None }
    }
}

impl<T: Send + 'static> Chooser<T> {
    /// Note which window the picker belongs to. Cheap; call it every frame.
    pub fn watch(&mut self, frame: &eframe::Frame) {
        use raw_window_handle::{HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle};
        let display = frame.display_handle().map(|d| d.as_raw());
        let window = frame.window_handle().map(|w| w.as_raw());
        self.parent = match (display, window) {
            (Ok(RawDisplayHandle::Wayland(d)), Ok(RawWindowHandle::Wayland(w))) => Parent::Wayland { display: d.display.as_ptr() as usize, surface: w.surface.as_ptr() as usize },
            (_, Ok(RawWindowHandle::Xlib(w))) => Parent::X11(w.window),
            (_, Ok(RawWindowHandle::Xcb(w))) => Parent::X11(w.window.get() as u64),
            _ => Parent::None,
        };
    }

    /// A picker is open (the desktop's or Rivet's own).
    pub fn busy(&self) -> bool {
        self.waiting.is_some() || self.builtin.is_some()
    }

    /// Open the picker, unless one is open already. The answer comes from `show` with `tag`.
    pub fn ask(&mut self, tag: T, ask: Ask) {
        if self.busy() {
            return;
        }
        if std::env::var("RIVET_CHOOSER").is_ok_and(|v| v == "builtin") {
            self.builtin = Some((tag, Builtin::new(ask)));
            return;
        }
        let (tx, rx) = mpsc::channel();
        let (parent, question, repaint) = (self.parent, ask.clone(), self.ctx.clone());
        std::thread::Builder::new()
            .name("rivet-chooser".into())
            .spawn(move || {
                // Held until the picker answers: on Wayland the window stays exported that long.
                let held = export::hold(parent);
                let answer = rivet_xdg::portal::ask(&question, &held.id);
                drop(held);
                let _ = tx.send(answer);
                if let Some(c) = repaint {
                    c.request_repaint();
                }
            })
            .ok();
        self.waiting = Some((tag, ask, rx));
    }

    /// Draw Rivet's own picker when it's open, and give back what was chosen with its tag:
    /// the files or folder, or nothing when it was cancelled. Call it every frame.
    pub fn show(&mut self, ctx: &egui::Context) -> Option<(T, Vec<PathBuf>)> {
        if self.ctx.is_none() {
            self.ctx = Some(ctx.clone());
        }
        if let Some((_, _, rx)) = &self.waiting {
            let answer = match rx.try_recv() {
                Err(TryRecvError::Empty) => return None,
                Ok(a) => a,
                Err(TryRecvError::Disconnected) => Err("the picker's thread stopped".into()),
            };
            let (tag, ask, _) = self.waiting.take()?;
            match answer {
                Ok(paths) => return Some((tag, paths)),
                Err(e) => {
                    eprintln!("rivet: the desktop's file picker didn't open, so Rivet's own is shown ({e})");
                    self.builtin = Some((tag, Builtin::new(ask)));
                }
            }
        }
        let (_, b) = self.builtin.as_mut()?;
        let paths = b.show(ctx)?;
        let (tag, _) = self.builtin.take()?;
        Some((tag, paths))
    }
}

/// Rivet's own picker: a folder's contents, a path to type, and a name when saving.
struct Builtin {
    ask: Ask,
    win: WinState,
    dir: PathBuf,
    typed: String,
    name: String,
    filter: usize,
    entries: Vec<(String, bool)>,
    loading: Option<Receiver<Listing>>,
    selected: Vec<String>,
    problem: Option<String>,
    /// Saving over the file there was asked about once; asking again replaces it.
    replace: bool,
}

enum Act {
    Up,
    Go(String),
    Enter(String),
    Pick(String, bool),
    Accept,
    Cancel,
}

impl Builtin {
    fn new(ask: Ask) -> Self {
        let dir = ask.folder.clone().filter(|d| d.is_dir()).unwrap_or_else(rivet_xdg::places::home);
        let name = if let Mode::Save(n) = &ask.mode { n.clone() } else { String::new() };
        let mut b = Builtin { ask, win: WinState::new(0x7269_7665, Vec2::new(520.0, 440.0)), dir: PathBuf::new(), typed: String::new(), name, filter: 0, entries: Vec::new(), loading: None, selected: Vec::new(), problem: None, replace: false };
        b.go(dir);
        b
    }

    /// Show this folder, read on a thread.
    fn go(&mut self, dir: PathBuf) {
        self.typed = dir.display().to_string();
        self.dir = dir.clone();
        self.selected.clear();
        self.problem = None;
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(list(&dir));
        });
        self.loading = Some(rx);
    }

    fn shown(&self) -> impl Iterator<Item = &(String, bool)> {
        let folders_only = self.ask.mode == Mode::Folder;
        let filter = self.ask.filters.get(self.filter);
        self.entries.iter().filter(move |(name, dir)| *dir || (!folders_only && filter.is_none_or(|f| f.matches(name))))
    }

    fn accept_label(&self) -> &'static str {
        match self.ask.mode {
            Mode::Open | Mode::OpenMany => t!("chooser-open"),
            Mode::Folder => t!("chooser-choose-folder"),
            Mode::Save(_) if self.replace => t!("chooser-replace"),
            Mode::Save(_) => t!("chooser-save"),
        }
    }

    /// Some(paths) once it's done: what was chosen, or nothing when cancelled.
    fn show(&mut self, ctx: &egui::Context) -> Option<Vec<PathBuf>> {
        if let Some(rx) = &self.loading {
            match rx.try_recv() {
                Ok(Ok(e)) => {
                    self.entries = e;
                    self.loading = None;
                }
                Ok(Err(e)) => {
                    self.entries.clear();
                    self.problem = Some(e);
                    self.loading = None;
                }
                Err(_) => ctx.request_repaint_after(std::time::Duration::from_millis(50)),
            }
        }
        let mut act = None;
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            act = Some(Act::Cancel);
        }
        let mut win = std::mem::replace(&mut self.win, WinState::new(0, Vec2::ZERO));
        let chrome = Chrome { title: self.ask.title.clone(), icon: None, close: None, flush: false };
        let shown = windows::show(ctx, &mut win, &chrome, ctx.content_rect().shrink(16.0), Vec2::new(380.0, 300.0), |ui| {
            let v = ui.visuals().clone();
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
            ui.label(egui::RichText::new(t!("chooser-own")).color(v.weak_text_color()).size(12.5 * crate::fonts::scale()));
            ui.horizontal(|ui| {
                if ui.add_enabled(self.dir.parent().is_some(), egui::Button::new(t!("chooser-up"))).on_hover_text(t!("chooser-up-tip")).clicked() {
                    act = Some(Act::Up);
                }
                let r = ui.add(egui::TextEdit::singleline(&mut self.typed).desired_width(f32::INFINITY)).accessible_name(t!("chooser-folder"));
                if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    act = Some(Act::Go(self.typed.clone()));
                }
            });
            let bottom = if matches!(self.ask.mode, Mode::Save(_)) { 110.0 } else { 76.0 };
            let height = (ui.available_height() - bottom).max(80.0);
            egui::Frame::group(ui.style()).show(ui, |ui| {
                egui::ScrollArea::vertical().max_height(height).min_scrolled_height(height).auto_shrink([false, false]).show(ui, |ui| {
                    if self.loading.is_some() {
                        ui.label(egui::RichText::new(t!("chooser-reading")).color(v.weak_text_color()));
                    }
                    let mut any = false;
                    for (name, dir) in self.shown() {
                        any = true;
                        let label = if *dir { egui::RichText::new(format!("{name}/")).strong() } else { egui::RichText::new(name.as_str()) };
                        let r = ui.add(egui::Button::selectable(self.selected.contains(name), label).min_size(Vec2::new(ui.available_width(), 0.0)));
                        if r.double_clicked() {
                            act = Some(if *dir { Act::Enter(name.clone()) } else { Act::Accept });
                        } else if r.clicked() {
                            act = Some(Act::Pick(name.clone(), ui.input(|i| i.modifiers.command || i.modifiers.shift)));
                        }
                    }
                    if !any && self.loading.is_none() && self.problem.is_none() {
                        ui.label(egui::RichText::new(t!("chooser-empty")).color(v.weak_text_color()));
                    }
                });
            });
            if matches!(self.ask.mode, Mode::Save(_)) {
                ui.horizontal(|ui| {
                    ui.label(t!("chooser-name"));
                    let r = ui.add(egui::TextEdit::singleline(&mut self.name).desired_width(f32::INFINITY)).accessible_name(t!("chooser-name"));
                    if r.changed() {
                        self.replace = false;
                    }
                    if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        act = Some(Act::Accept);
                    }
                });
            }
            if let Some(p) = &self.problem {
                ui.label(egui::RichText::new(p.as_str()).color(crate::theme::status(ui.ctx()).danger));
            }
            ui.horizontal(|ui| {
                if self.ask.filters.len() > 1 && self.ask.mode != Mode::Folder {
                    let now = self.ask.filters.get(self.filter).map(|f| f.name.clone()).unwrap_or_default();
                    egui::ComboBox::from_id_salt("rivet-chooser-filter")
                        .selected_text(now)
                        .show_ui(ui, |ui| {
                            for (i, f) in self.ask.filters.iter().enumerate() {
                                ui.selectable_value(&mut self.filter, i, f.name.as_str());
                            }
                        })
                        .response
                        .accessible_name(t!("chooser-show"));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(self.accept_label()).clicked() {
                        act = Some(Act::Accept);
                    }
                    if ui.button(crate::dialog::cancel()).clicked() {
                        act = Some(Act::Cancel);
                    }
                });
            });
        });
        self.win = win;
        if !shown.open {
            return Some(Vec::new());
        }
        match act? {
            Act::Cancel => return Some(Vec::new()),
            Act::Up => {
                if let Some(up) = self.dir.parent() {
                    self.go(up.to_path_buf());
                }
            }
            Act::Enter(name) => self.go(self.dir.join(name)),
            Act::Go(text) => {
                let p = expand(&text, &self.dir);
                if p.is_dir() {
                    self.go(p);
                } else if p.is_file() && matches!(self.ask.mode, Mode::Open | Mode::OpenMany) {
                    return Some(vec![p]);
                } else if let (Mode::Save(_), Some(dir), Some(name)) = (&self.ask.mode, p.parent().filter(|d| d.is_dir()), p.file_name()) {
                    self.name = name.to_string_lossy().into_owned();
                    self.go(dir.to_path_buf());
                } else {
                    self.problem = Some(t!("chooser-no-folder", path = p.display().to_string()));
                }
            }
            Act::Pick(name, add) => {
                let is_dir = self.entries.iter().any(|(n, d)| *n == name && *d);
                if let Mode::Save(_) = self.ask.mode
                    && !is_dir
                {
                    self.name = name.clone();
                    self.replace = false;
                }
                if add && self.ask.mode == Mode::OpenMany && !is_dir {
                    match self.selected.iter().position(|n| *n == name) {
                        Some(i) => {
                            self.selected.remove(i);
                        }
                        None => self.selected.push(name),
                    }
                } else {
                    self.selected = vec![name];
                }
            }
            Act::Accept => return self.accept(),
        }
        None
    }

    fn accept(&mut self) -> Option<Vec<PathBuf>> {
        let dirs: Vec<&String> = self.selected.iter().filter(|n| self.entries.iter().any(|(e, d)| e == *n && *d)).collect();
        match &self.ask.mode {
            Mode::Folder => Some(vec![dirs.first().map(|d| self.dir.join(d)).unwrap_or_else(|| self.dir.clone())]),
            Mode::Open | Mode::OpenMany => {
                if let [only] = dirs.as_slice() {
                    let d = self.dir.join(only);
                    self.go(d);
                    return None;
                }
                let files: Vec<PathBuf> = self.selected.iter().filter(|n| !dirs.contains(n)).map(|n| self.dir.join(n)).collect();
                if files.is_empty() {
                    self.problem = Some(t!("chooser-pick-file").into());
                    return None;
                }
                Some(files)
            }
            Mode::Save(_) => {
                let name = self.name.trim().replace('/', "_");
                if name.is_empty() {
                    self.problem = Some(t!("chooser-type-name").into());
                    return None;
                }
                let to = self.dir.join(&name);
                if to.is_dir() {
                    self.go(to);
                    return None;
                }
                if to.exists() && !self.replace {
                    self.replace = true;
                    self.problem = Some(t!("chooser-exists", name = name.to_string()));
                    return None;
                }
                Some(vec![to])
            }
        }
    }
}

/// A folder's contents, folders first, then by name; hidden ones left out.
fn list(dir: &Path) -> Listing {
    let rd = std::fs::read_dir(dir).map_err(|e| t!("chooser-cant-read", path = dir.display().to_string(), error = e.to_string()))?;
    let mut out: Vec<(String, bool)> = rd
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            (!name.starts_with('.')).then(|| (name, e.path().is_dir()))
        })
        .collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.to_lowercase().cmp(&b.0.to_lowercase())));
    Ok(out)
}

/// A typed path: `~` is home, and a relative one is from the folder showing.
fn expand(text: &str, from: &Path) -> PathBuf {
    let t = text.trim();
    if t == "~" {
        return rivet_xdg::places::home();
    }
    if let Some(rest) = t.strip_prefix("~/") {
        return rivet_xdg::places::home().join(rest);
    }
    let p = PathBuf::from(t);
    if p.is_absolute() { p } else { from.join(p) }
}

/// The window id the portal wants ("wayland:HANDLE" or "x11:XID").
mod export {
    use wayland_client::protocol::wl_registry::{self, WlRegistry};
    use wayland_client::protocol::wl_surface::WlSurface;
    use wayland_client::{Connection, Dispatch, EventQueue, Proxy, QueueHandle};
    use wayland_protocols::xdg::foreign::zv2::client::zxdg_exported_v2::{self, ZxdgExportedV2};
    use wayland_protocols::xdg::foreign::zv2::client::zxdg_exporter_v2::ZxdgExporterV2;

    use super::Parent;

    /// The id, and on Wayland the export behind it, which ends when this is dropped.
    pub struct Held {
        pub id: String,
        keep: Option<(Connection, EventQueue<State>, ZxdgExporterV2, ZxdgExportedV2)>,
    }

    impl Drop for Held {
        fn drop(&mut self) {
            if let Some((conn, _queue, exporter, exported)) = self.keep.take() {
                exported.destroy();
                exporter.destroy();
                let _ = conn.flush();
            }
        }
    }

    pub fn hold(parent: Parent) -> Held {
        match parent {
            Parent::X11(xid) => Held { id: format!("x11:{xid:x}"), keep: None },
            Parent::Wayland { display, surface } => wayland(display, surface).unwrap_or(Held { id: String::new(), keep: None }),
            Parent::None => Held { id: String::new(), keep: None },
        }
    }

    #[derive(Default)]
    pub struct State {
        exporter: Option<ZxdgExporterV2>,
        handle: Option<String>,
    }

    /// Export the window (xdg-foreign) on its own connection and queue, so the picker can be
    /// placed over it. None when the compositor can't, and the picker opens on its own.
    fn wayland(display: usize, surface: usize) -> Option<Held> {
        if display == 0 || surface == 0 {
            return None;
        }
        // SAFETY: the window's own wl_display, alive as long as the window (and so the app).
        let backend = unsafe { wayland_backend::client::Backend::from_foreign_display(display as *mut _) };
        let conn = Connection::from_backend(backend);
        let mut queue = conn.new_event_queue::<State>();
        let qh = queue.handle();
        // SAFETY: the window's wl_surface, from the same display, alive as long as the window.
        let id = unsafe { wayland_backend::client::ObjectId::from_ptr(WlSurface::interface(), surface as *mut _) }.ok()?;
        let surface = WlSurface::from_id(&conn, id).ok()?;
        let mut state = State::default();
        conn.display().get_registry(&qh, ());
        queue.roundtrip(&mut state).ok()?;
        let exporter = state.exporter.take()?;
        let exported = exporter.export_toplevel(&surface, &qh, ());
        let got = queue.roundtrip(&mut state).ok().and(state.handle.take());
        let Some(handle) = got else {
            exported.destroy();
            exporter.destroy();
            let _ = conn.flush();
            return None;
        };
        Some(Held { id: format!("wayland:{handle}"), keep: Some((conn, queue, exporter, exported)) })
    }

    impl Dispatch<WlRegistry, ()> for State {
        fn event(state: &mut Self, registry: &WlRegistry, event: wl_registry::Event, _: &(), _: &Connection, qh: &QueueHandle<Self>) {
            if let wl_registry::Event::Global { name, interface, .. } = event
                && interface == ZxdgExporterV2::interface().name
                && state.exporter.is_none()
            {
                state.exporter = Some(registry.bind::<ZxdgExporterV2, _, _>(name, 1, qh, ()));
            }
        }
    }

    impl Dispatch<ZxdgExporterV2, ()> for State {
        fn event(_: &mut Self, _: &ZxdgExporterV2, _: <ZxdgExporterV2 as Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
    }

    impl Dispatch<ZxdgExportedV2, ()> for State {
        fn event(state: &mut Self, _: &ZxdgExportedV2, event: zxdg_exported_v2::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
            if let zxdg_exported_v2::Event::Handle { handle } = event {
                state.handle = Some(handle);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_paths() {
        let home = rivet_xdg::places::home();
        assert_eq!(expand("~", Path::new("/tmp")), home);
        assert_eq!(expand(" ~/Pictures ", Path::new("/tmp")), home.join("Pictures"));
        assert_eq!(expand("sub/a.png", Path::new("/tmp")), PathBuf::from("/tmp/sub/a.png"));
        assert_eq!(expand("/etc", Path::new("/tmp")), PathBuf::from("/etc"));
    }

    #[test]
    fn folders_first_hidden_left_out() {
        let t = std::env::temp_dir().join(format!("rivet-chooser-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        std::fs::create_dir_all(t.join("zeta")).unwrap();
        for f in ["b.png", "A.txt", ".hidden"] {
            std::fs::write(t.join(f), b"").unwrap();
        }
        let got = list(&t).unwrap();
        assert_eq!(got, vec![("zeta".to_string(), true), ("A.txt".to_string(), false), ("b.png".to_string(), false)]);
        let mut b = Builtin::new(Ask::open("Open").filter(Filter::pictures()).in_folder(Some(&t)));
        b.entries = got;
        b.loading = None;
        assert_eq!(b.shown().map(|(n, _)| n.as_str()).collect::<Vec<_>>(), vec!["zeta", "b.png"]);
        b.ask.mode = Mode::Folder;
        assert_eq!(b.shown().map(|(n, _)| n.as_str()).collect::<Vec<_>>(), vec!["zeta"]);
        b.ask.mode = Mode::Save("b.png".into());
        b.name = "b.png".into();
        assert_eq!(b.accept(), None);
        assert!(b.replace);
        assert_eq!(b.accept(), Some(vec![t.join("b.png")]));
        let _ = std::fs::remove_dir_all(&t);
    }
}
