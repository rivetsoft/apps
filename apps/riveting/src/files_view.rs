//! Files in Riveting: attachments waiting in the composer, the chips under a message, and the
//! Files view, a library of everything attached in a conversation and everything a Rivet made in
//! its working folder. Files open in the desktop's apps and are saved through its file picker.

use std::path::{Path, PathBuf};

use eframe::egui::{self, Pos2, Rect, RichText, Sense, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::fonts::ui_font;
use rivet_look::theme::{self, r_md, r_sm};
use rivet_look::{builtin_icons, highlight};
use rivet_media::lightbox::{Event, Item, LightBox, Look, Opener};
use rivet_team::desk::{Conv, PERSON};
use rivet_team::files::{self, Kind, Shared};

use crate::gui::App;
use crate::pictures::Shown;

/// A computer's files for the Files view: None until the first listing came back, then the
/// files or why there are none.
pub(crate) type Listing = Option<Result<Vec<rivet_computer::HomeFile>, String>>;

/// Each Rivet's [Listing] by Rivet id, with when it was last asked for. Filled on a thread.
pub(crate) type ComputerFiles = std::sync::Arc<std::sync::Mutex<std::collections::HashMap<String, (std::time::Instant, Listing)>>>;

/// What a file picker or a save reports back to the window.
pub enum Picked {
    /// Files chosen to attach in the conversation with this key.
    Attach(String, Vec<PathBuf>),
    /// A save finished: None, or what went wrong.
    Saved(Option<String>),
    /// A picture chosen as this Rivet's face, made into one (see `face::picture_face`), or why
    /// it couldn't be.
    Face(String, Result<Vec<u8>, String>),
    /// A file copied out of a computer, to ask where to save it.
    Fetched(PathBuf),
}

/// What a file picker was opened for, given back with what was chosen.
pub enum Pick {
    /// Files to attach in the conversation with this key.
    Attach(String),
    /// A picture to be this Rivet's face.
    Face(String),
    /// Where to save a copy of this file.
    SaveCopy(PathBuf),
    /// The folder a Rivet's computer shares, put in this slot.
    ShareFolder(std::sync::Arc<std::sync::Mutex<Option<PathBuf>>>),
    /// A file to write into this folder of this Rivet's computer on the server.
    ServerFile(String, String),
}

/// This run's own folder for copies of files (pasted pictures, files from a Rivet's computer), in
/// the temporary folder and open only to this person. Made the first time it's needed; the copies
/// stay while another app may have them open.
pub(crate) fn scratch() -> Result<PathBuf, String> {
    static DIR: std::sync::OnceLock<Result<PathBuf, String>> = std::sync::OnceLock::new();
    DIR.get_or_init(|| rivet_xdg::private::Dir::new("riveting").map(rivet_xdg::private::Dir::keep).map_err(|e| e.to_string())).clone()
}

/// Saves a pasted picture as "Pasted picture.png" in a folder of its own under [scratch], so two
/// pastes don't share a file. Sending copies it into the conversation.
pub(crate) fn save_pasted(image: &egui::ColorImage) -> Result<PathBuf, String> {
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = scratch()?.join("pasted").join(n.to_string());
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join("Pasted picture.png");
    rivet_kit::save_png(&path, image)?;
    Ok(path)
}

/// A picture's type by its name, for the thumbnailer.
pub fn mime(name: &str) -> &'static str {
    match name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default().as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "bmp" => "image/bmp",
        _ => "application/octet-stream",
    }
}

/// Copies a file to where the picker said to save it. None, or what went wrong.
fn save_copy(from: &Path, to: &Path) -> Option<String> {
    let name = from.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    std::fs::copy(from, to).err().map(|e| format!("{name} couldn't be saved: {e}."))
}

/// Opens a file in the desktop's app for it.
pub fn open(path: &Path) -> Result<(), String> {
    rivet_xdg::launch::open_url(&format!("file://{}", path.display()))
}

/// Shows a file in the desktop's file manager, selected, or opens its folder when there is no
/// file manager to ask.
pub fn show_in_folder(path: &Path) -> Result<(), String> {
    let uri = format!("file://{}", path.display());
    let asked = std::process::Command::new("dbus-send").args(["--session", "--dest=org.freedesktop.FileManager1", "--type=method_call", "/org/freedesktop/FileManager1", "org.freedesktop.FileManager1.ShowItems", &format!("array:string:{uri}"), "string:"]).status().is_ok_and(|s| s.success());
    if asked {
        return Ok(());
    }
    open(path.parent().unwrap_or(path))
}

fn icon_for(name: &str) -> &'static str {
    match files::kind(name) {
        Kind::Picture => "preferences-desktop-wallpaper-symbolic",
        Kind::Text => "document-edit-symbolic",
        Kind::Other => "mail-attachment-symbolic",
    }
}

impl App {
    /// Starts the file picker for the conversation (or shared room) with this key, on its own
    /// thread so the window keeps drawing.
    pub(crate) fn pick_attachments(&mut self, key: String) {
        if self.checking {
            return;
        }
        self.chooser.ask(Pick::Attach(key), rivet_xdg::portal::Ask::open_many("Attach Files"));
    }

    /// Attaches a picture pasted in the conversation with this key: it's saved as a PNG on its
    /// own thread, then waits in the composer like a file picked.
    pub(crate) fn paste_picture(&mut self, key: String, image: std::sync::Arc<egui::ColorImage>) {
        let tx = self.picked_tx.clone();
        let ctx = self.ctx.clone();
        std::thread::spawn(move || {
            let msg = match save_pasted(&image) {
                Ok(path) => Picked::Attach(key, vec![path]),
                Err(e) => Picked::Saved(Some(format!("The pasted picture couldn't be attached: {e}."))),
            };
            let _ = tx.send(msg);
            ctx.request_repaint();
        });
    }

    /// Asks for a picture to be Rivet `id`'s face, and makes it one, on its own thread.
    pub(crate) fn choose_face(&mut self, id: &str) {
        if self.checking {
            return;
        }
        self.chooser.ask(Pick::Face(id.to_string()), rivet_xdg::portal::Ask::open("Choose a Picture").filter(rivet_xdg::portal::Filter::pictures()));
    }

    /// What a file picker gave back: attachments, a face, where to save a copy, a shared folder
    /// or a file for a computer on the server.
    fn take_picked(&mut self, ctx: &egui::Context) {
        let Some((pick, paths)) = self.chooser.show(ctx) else { return };
        let Some(first) = paths.first().cloned() else { return };
        let (tx, repaint) = (self.picked_tx.clone(), self.ctx.clone());
        match pick {
            Pick::Attach(key) => self.add_pending(key, paths),
            Pick::Face(id) => {
                std::thread::spawn(move || {
                    let _ = tx.send(Picked::Face(id, crate::face::picture_face(&first)));
                    repaint.request_repaint();
                });
            }
            Pick::SaveCopy(from) => {
                std::thread::spawn(move || {
                    let _ = tx.send(Picked::Saved(save_copy(&from, &first)));
                    repaint.request_repaint();
                });
            }
            Pick::ShareFolder(slot) => {
                if let Ok(mut slot) = slot.lock() {
                    *slot = Some(first);
                }
            }
            Pick::ServerFile(rivet, folder) => self.put_server_file(&rivet, &folder, first),
        }
    }

    /// Asks where to save a copy of a file, and copies it there.
    pub(crate) fn save_as(&mut self, path: &Path) {
        if self.checking {
            return;
        }
        let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        self.chooser.ask(Pick::SaveCopy(path.to_path_buf()), rivet_xdg::portal::Ask::save("Save a Copy", &name));
    }

    /// Opens a file in a Rivet's computer, or asks where to save a copy of it: it's copied out
    /// to a folder under [scratch] first, on its own thread.
    fn computer_file(&mut self, computer: rivet_computer::Computer, file: &str, save: bool) {
        if self.checking {
            return;
        }
        let tx = self.picked_tx.clone();
        let ctx = self.ctx.clone();
        let file = file.to_string();
        let to = scratch().map(|d| d.join("computer").join(computer.name()).join(Path::new(&file).parent().unwrap_or(Path::new(""))));
        std::thread::spawn(move || {
            let result = match to.and_then(|to| computer.copy_out(&file, &to).map_err(|e| e.to_string())) {
                Ok(copy) if save => {
                    let _ = tx.send(Picked::Fetched(copy));
                    ctx.request_repaint();
                    return;
                }
                Ok(copy) => open(&copy).err(),
                Err(e) => Some(format!("{file} couldn't be copied out of the computer: {e}")),
            };
            let _ = tx.send(Picked::Saved(result));
            ctx.request_repaint();
        });
    }

    /// Lists each awake computer's files for the Files view, on a thread, at most every 10
    /// seconds while the view is open.
    fn ask_computer_files(&mut self) {
        let Some(Some(runtime)) = self.computers.runtime() else { return };
        for r in self.settings.desk.visible().filter(|r| r.computer.on) {
            if self.checking || self.computers.state(&r.id) != Some(rivet_computer::State::Awake) {
                continue;
            }
            let Ok(mut all) = self.computer_files.lock() else { return };
            if all.get(&r.id).is_some_and(|(asked, _)| asked.elapsed() < std::time::Duration::from_secs(10)) {
                continue;
            }
            let previous = all.get(&r.id).and_then(|(_, list)| list.clone());
            all.insert(r.id.clone(), (std::time::Instant::now(), previous));
            let (computer, store, ctx, id) = (rivet_computer::Computer::new(runtime.clone(), &r.id, r.computer.clone()), self.computer_files.clone(), self.ctx.clone(), r.id.clone());
            std::thread::spawn(move || {
                let listed = computer.files();
                if let Ok(mut all) = store.lock() {
                    all.insert(id, (std::time::Instant::now(), Some(listed)));
                }
                ctx.request_repaint();
            });
        }
    }

    /// Adds files to what the open conversation's composer will send.
    pub(crate) fn add_pending(&mut self, key: String, paths: Vec<PathBuf>) {
        let list = self.pending.entry(key).or_default();
        for p in paths.into_iter().filter(|p| p.is_file()) {
            if !list.contains(&p) {
                list.push(p);
            }
        }
    }

    /// Reads what the file pickers and drops brought in this frame.
    pub(crate) fn take_files(&mut self, ctx: &egui::Context) {
        self.take_picked(ctx);
        while let Ok(p) = self.picked_rx.try_recv() {
            match p {
                Picked::Attach(key, paths) => self.add_pending(key, paths),
                Picked::Saved(err) => self.note = err,
                Picked::Fetched(path) => self.save_as(&path),
                Picked::Face(id, made) => match made.and_then(|png| self.settings.desk.set_picture(&id, &png)) {
                    Ok(()) => self.save(),
                    Err(e) => self.note = Some(e),
                },
            }
        }
        // Files dropped on the window go to the open conversation's message.
        let key = match self.open.clone() {
            Some(Conv::Side(_)) => None,
            Some(conv) => Some(conv.key()),
            None => self.cloud.shared.writable().map(|share| crate::shared_view::pending_key(&share)),
        };
        match key {
            Some(key) => {
                let dropped = rivet_kit::wldrop::show(ctx, ctx.content_rect(), "Drop to attach to this message", "");
                if !dropped.is_empty() {
                    self.add_pending(key, dropped);
                }
            }
            None => drop(rivet_kit::wldrop::poll(ctx)),
        }
        self.thumbs.poll(ctx);
        self.pictures.poll(ctx);
        // A screenshot run draws a fixed number of frames, so it waits for its pictures.
        if self.checking {
            self.pictures.settle(ctx);
        }
    }

    /// A message's attachments: its pictures in place, each opening in the light box on a click,
    /// then its other files as chips that open them. A picture that isn't on this computer yet,
    /// or can't be decoded, is a chip too.
    pub(crate) fn attachments(&mut self, ui: &mut egui::Ui, files: &[(PathBuf, String)], salt: &str) {
        let mut pictures = Vec::new();
        let mut chips = Vec::new();
        for (path, name) in files {
            let meta = std::fs::metadata(path).ok().filter(|m| m.is_file());
            let mtime = meta.as_ref().and_then(|m| m.modified().ok());
            match if meta.is_some() && files::kind(name) == Kind::Picture { self.pictures.get(path, mtime) } else { Shown::Chip } {
                Shown::Chip => chips.push((path, name, meta.map(|m| m.len()))),
                Shown::Waiting(room) => pictures.push((path, name, mtime, None, room)),
                Shown::Ready(texture, room) => pictures.push((path, name, mtime, Some(texture), room)),
            }
        }
        // Your own lines are laid out from the right, and so are their rows here.
        let row = if ui.layout().prefer_right_to_left() { egui::Layout::right_to_left(egui::Align::TOP) } else { egui::Layout::left_to_right(egui::Align::TOP) }.with_main_wrap(true);
        ui.vertical(|ui| {
            if !pictures.is_empty() {
                ui.with_layout(row, |ui| {
                    for (path, name, mtime, texture, room) in pictures {
                        let (r, resp) = ui.allocate_exact_size(room, Sense::click());
                        if ui.is_rect_visible(r) {
                            let v = ui.visuals().clone();
                            ui.painter().rect_filled(r, r_md(), v.faint_bg_color);
                            match &texture {
                                Some(t) => egui::Image::from_texture((t.id(), room)).corner_radius(r_md()).paint_at(ui, r),
                                None => self.pictures.want(path, mtime, ui.ctx().pixels_per_point()),
                            }
                            let line = if theme::retro() { egui::Stroke::new(1.5, theme::retro_line(&v)) } else { v.widgets.noninteractive.bg_stroke };
                            ui.painter().rect_stroke(r, r_md(), line, egui::StrokeKind::Inside);
                        }
                        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(format!("Open {name}")).role(Role::Button, format!("Open {name}")).clicked() {
                            self.view_pictures(files, path);
                        }
                    }
                });
            }
            if !chips.is_empty() {
                ui.with_layout(row, |ui| {
                    for (path, name, size) in chips {
                        if self.sized_chip(ui, path, name, size, salt).clicked() {
                            let _ = open(path);
                        }
                    }
                });
            }
        });
    }

    /// Opens the light box on one of a message's pictures, with the message's other pictures to
    /// step through.
    pub(crate) fn view_pictures(&mut self, files: &[(PathBuf, String)], first: &Path) {
        let items: Vec<Item> = files
            .iter()
            .filter(|(_, name)| files::kind(name) == Kind::Picture)
            .filter_map(|(path, name)| {
                let size = std::fs::metadata(path).ok().filter(|m| m.is_file())?.len();
                Some(Item { path: path.clone(), name: name.clone(), mime: mime(name).to_string(), size, ready: true })
            })
            .collect();
        let Some(at) = items.iter().position(|i| i.path == first) else { return };
        // The composer stops taking keys while the light box has them.
        self.ctx.memory_mut(|m| {
            if let Some(id) = m.focused() {
                m.surrender_focus(id);
            }
        });
        self.viewer = Some(LightBox::new(items, at));
    }

    /// Draws the light box while a picture is open in it. Open hands the picture to the
    /// desktop's app for it.
    pub(crate) fn picture_viewer(&mut self, ctx: &egui::Context) {
        let Some(viewer) = self.viewer.as_mut() else { return };
        let v = ctx.global_style().visuals.clone();
        let accent = v.selection.bg_fill;
        let look = Look { accent, code_colors: highlight::colors(v.text_color(), v.extreme_bg_color, accent, builtin_icons::derive_secondary(accent), builtin_icons::derive_tertiary(accent)), code_bg: v.extreme_bg_color };
        let events = viewer.show(ctx, &look, &Opener { label: "Open".into(), icon: None, choose: false });
        let path = viewer.current().path.clone();
        for event in events {
            match event {
                Event::Open => {
                    let _ = open(&path);
                }
                Event::Close => self.viewer = None,
                Event::Moved(_) | Event::ChooseApp => {}
            }
        }
    }

    /// A file as a chip: a thumbnail for a picture, else its kind's icon, the name and the size.
    /// Click opens it.
    pub(crate) fn file_chip(&mut self, ui: &mut egui::Ui, path: &Path, name: &str, salt: &str) -> egui::Response {
        let size = std::fs::metadata(path).ok().map(|m| m.len());
        self.sized_chip(ui, path, name, size, salt)
    }

    /// The same chip with its size given, for a file that may not be on this desktop (one in a
    /// Rivet's computer), which shows its kind's icon instead of a thumbnail. A file whose size
    /// isn't known yet, one still coming from Burrow Bubble, shows its name alone.
    pub(crate) fn sized_chip(&mut self, ui: &mut egui::Ui, path: &Path, name: &str, size: Option<u64>, salt: &str) -> egui::Response {
        let v = ui.visuals().clone();
        let picture = files::kind(name) == Kind::Picture && path.is_file();
        let thumb = if picture {
            let px = (64.0 * ui.ctx().pixels_per_point()) as u32;
            self.thumbs.get(path, size.unwrap_or(0), mime(name), std::fs::metadata(path).and_then(|m| m.modified()).ok(), px)
        } else {
            None
        };
        let h = if thumb.is_some() { 72.0 } else { 34.0 };
        let label = ui.painter().layout_no_wrap(name.to_string(), ui_font(13.0), v.text_color());
        let side: f32 = h - 10.0;
        // Room for the icon or thumbnail, so a name with a space doesn't wrap beside a thumbnail.
        let w = (label.size().x + side.max(54.0) + 26.0).clamp(140.0, 280.0);
        let (r, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
        let fill = if resp.hovered() { v.widgets.hovered.weak_bg_fill } else { v.faint_bg_color };
        ui.painter().rect(r, r_sm(), fill, v.widgets.noninteractive.bg_stroke, egui::StrokeKind::Inside);
        let icon_r = Rect::from_min_size(r.min + Vec2::new(5.0, 5.0), Vec2::splat(side));
        match &thumb {
            Some(t) => {
                ui.painter().image(t.id(), icon_r, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), egui::Color32::WHITE);
            }
            None => {
                if let Some(t) = self.icon(ui.ctx(), icon_for(name)) {
                    theme::paint_tex(ui.painter(), &t, Rect::from_center_size(icon_r.center(), Vec2::splat(16.0)), v.text_color());
                }
            }
        }
        let x = icon_r.right() + 8.0;
        let text_w = r.right() - x - 6.0;
        let name_g = ui.painter().layout(name.to_string(), ui_font(13.0), v.text_color(), text_w);
        let row = name_g.rows.first().map(|r| r.text()).unwrap_or_default();
        ui.painter().text(Pos2::new(x, r.center().y - if size.is_some() { 7.0 } else { 0.0 }), egui::Align2::LEFT_CENTER, row, ui_font(13.0), v.text_color());
        if let Some(size) = size {
            ui.painter().text(Pos2::new(x, r.center().y + 9.0), egui::Align2::LEFT_CENTER, files::size_text(size), ui_font(11.0), v.weak_text_color());
        }
        let _ = salt;
        resp.on_hover_text(format!("Open {name}")).role(Role::Button, format!("Open {name}"))
    }

    /// The Files view: every file shared in a conversation or made by a Rivet, by conversation or
    /// by Rivet, with what can be done with the one chosen.
    pub(crate) fn files_view(&mut self, ui: &mut egui::Ui) {
        let v = ui.visuals().clone();
        let data = self.data();
        let all = files::library(&self.settings.desk, &data);
        self.ask_computer_files();
        let computers: Vec<(String, String, Option<rivet_computer::State>, Listing)> = self
            .settings
            .desk
            .visible()
            .filter(|r| !self.settings.on_cloud && r.computer.on && matches!(self.computers.state(&r.id), Some(rivet_computer::State::Awake | rivet_computer::State::Asleep)))
            .map(|r| (r.id.clone(), r.name.clone(), self.computers.state(&r.id), self.computer_files.lock().ok().and_then(|all| all.get(&r.id).and_then(|(_, l)| l.clone()))))
            .collect();
        egui::Frame::NONE.inner_margin(egui::Margin::symmetric(24, 18)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Files").font(ui_font(18.0)).color(v.strong_text_color()));
                ui.add_space(12.0);
                ui.selectable_value(&mut self.files_by_rivet, false, "By Conversation");
                ui.selectable_value(&mut self.files_by_rivet, true, "By Rivet");
            });
            ui.label(RichText::new("What you attached in a chat or room, and what Rivets made in their own folders and computers.").size(12.5 * rivet_look::fonts::scale()).color(v.weak_text_color()));
            ui.add_space(12.0);
            if all.is_empty() && computers.is_empty() && !self.has_server_files() {
                Self::empty(ui, "No files yet. Attach one in a chat with the paper clip, or drop it on the window.");
                return;
            }
            let mut groups: Vec<(String, Vec<&Shared>)> = Vec::new();
            for f in &all {
                let group = if self.files_by_rivet {
                    f.rivet.as_ref().and_then(|id| self.settings.desk.rivet(id)).map(|r| r.name.clone()).unwrap_or_else(|| "Rooms".into())
                } else {
                    match &f.conv {
                        Some(c) => self.settings.desk.title(c),
                        None => format!("Made by {}", f.by),
                    }
                };
                match groups.iter_mut().find(|(g, _)| *g == group) {
                    Some((_, list)) => list.push(f),
                    None => groups.push((group, vec![f])),
                }
            }
            let now = self.now();
            let you = self.settings.profile.name();
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                for (group, list) in groups {
                    ui.label(RichText::new(&group).strong().size(14.0 * rivet_look::fonts::scale()));
                    ui.add_space(4.0);
                    egui::Frame::NONE.fill(v.faint_bg_color).corner_radius(r_md()).inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        for f in list {
                            ui.horizontal(|ui| {
                                let chip = self.file_chip(ui, &f.path, &f.name, "library");
                                if chip.clicked() {
                                    let _ = open(&f.path);
                                }
                                ui.vertical(|ui| {
                                    ui.add_space(4.0);
                                    let who = if f.by == PERSON { you.clone() } else { f.by.clone() };
                                    let how = if f.conv.is_some() { "Shared by" } else { "Made by" };
                                    let place = if self.files_by_rivet { f.conv.as_ref().map(|c| format!(" in {}", self.settings.desk.title(c))).unwrap_or_default() } else { String::new() };
                                    ui.label(RichText::new(format!("{how} {who}{place} · {}", crate::gui::when(f.at, now))).size(12.0 * rivet_look::fonts::scale()).color(v.weak_text_color()));
                                    ui.horizontal(|ui| {
                                        if ui.small_button("Open").clicked() {
                                            let _ = open(&f.path);
                                        }
                                        if ui.small_button("Show in Folder").clicked() {
                                            let _ = show_in_folder(&f.path);
                                        }
                                        if ui.small_button("Save As…").clicked() {
                                            self.save_as(&f.path);
                                        }
                                    });
                                });
                            });
                            ui.add_space(4.0);
                        }
                    });
                    ui.add_space(14.0);
                }
                let runtime = self.computers.runtime().flatten();
                for (id, name, state, listed) in computers {
                    ui.label(RichText::new(format!("{name}'s computer")).strong().size(14.0 * rivet_look::fonts::scale()));
                    ui.add_space(4.0);
                    egui::Frame::NONE.fill(v.faint_bg_color).corner_radius(r_md()).inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        let quiet = match (state, &listed) {
                            (Some(rivet_computer::State::Asleep), _) => Some(format!("{name}'s computer is asleep. Its files show here the next time {name} uses it.")),
                            (_, None) => Some("Looking at its files…".into()),
                            (_, Some(Err(e))) => Some(format!("Its files couldn't be listed: {e}")),
                            (_, Some(Ok(list))) if list.is_empty() => Some(format!("No files in {name}'s computer yet.")),
                            _ => None,
                        };
                        if let Some(s) = quiet {
                            ui.add_space(4.0);
                            ui.label(RichText::new(s).size(12.5 * rivet_look::fonts::scale()).color(v.weak_text_color()));
                            ui.add_space(4.0);
                            return;
                        }
                        let Some(Ok(list)) = listed else { return };
                        for f in &list {
                            let file_name = f.path.rsplit('/').next().unwrap_or(&f.path).to_string();
                            let computer = runtime.clone().zip(self.settings.desk.rivet(&id)).map(|(rt, r)| rivet_computer::Computer::new(rt, &id, r.computer.clone()));
                            ui.horizontal(|ui| {
                                let chip = self.sized_chip(ui, Path::new(&f.path), &file_name, Some(f.size), "computer");
                                ui.vertical(|ui| {
                                    ui.add_space(4.0);
                                    let folder = f.path.rsplit_once('/').map(|(d, _)| format!(" in {d}")).unwrap_or_default();
                                    ui.label(RichText::new(format!("Made by {name}{folder} · {}", crate::gui::when(f.at, now))).size(12.0 * rivet_look::fonts::scale()).color(v.weak_text_color()));
                                    ui.horizontal(|ui| {
                                        let open = ui.small_button("Open").clicked() || chip.clicked();
                                        let save = ui.small_button("Save As…").clicked();
                                        if let Some(c) = computer.filter(|_| open || save) {
                                            self.computer_file(c, &f.path, save);
                                        }
                                    });
                                });
                            });
                            ui.add_space(4.0);
                        }
                    });
                    ui.add_space(14.0);
                }
                self.server_files_sections(ui);
            });
        });
    }
}
