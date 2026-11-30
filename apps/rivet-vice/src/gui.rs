//! Rivet Vice's window: Rivet Files' toolbar (icon buttons, the location bar with the archive's
//! folders, find, sort and the menu), what is in the folder shown, and a line along the bottom
//! that says what is happening. Listing, extracting, adding and compressing all run on threads
//! and report back, so the window never waits on an archive tool.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};

use eframe::egui::{self, Align2, Color32, Id, Key, Pos2, Rect, Sense, Stroke, Vec2};
use rivet_archive::{Entry, Format};
use rivet_look::a11y::{self, Access, Role};
use rivet_look::builtin_icons::BuiltinColors;
use rivet_look::fonts::ui_font;
use rivet_look::icons::IconTheme;
use rivet_look::live::{Choice, LiveLook};
use rivet_look::theme::{Mode, StatusColors, paint_tex, r_button, r_md, r_sm, retro_ink, retro_line};
use rivet_look::{toolbar, windows};
use rivet_xdg::mime::MimeDb;
use rivet_look::chooser::{self, Chooser, Filter};

pub const ICON_SVG: &str = include_str!("../data/rivet-vice.svg");

/// What the window opens on.
pub enum Start {
    Empty,
    Open(PathBuf),
    /// Files to make an archive of.
    Compress(Vec<PathBuf>),
}

/// What a thread reports back.
enum Msg {
    Listed(PathBuf, Result<Vec<Entry>, String>),
    /// Work finished: what to say, whether it went wrong, and something made to point at.
    Done(String, bool, Option<PathBuf>),
    /// A new archive was made: open it.
    Made(PathBuf),
    /// Things were put into the archive: read it again, and say what was added.
    Added(PathBuf, String),
}

/// What the file picker was asked for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ask {
    Archive,
    /// Where to extract everything, or only what is selected.
    ExtractAll,
    ExtractSome,
    /// A folder, or some files, to make a new archive of.
    Folder,
    Files,
    /// Files to put into the archive that is open.
    Add,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Sort {
    Name,
    Size,
    Type,
    Changed,
}

/// The archive being made: what goes in, its name without the ending, and its kind.
struct Making {
    sources: Vec<PathBuf>,
    name: String,
    format: Format,
}

pub struct ViceApp {
    look: LiveLook,
    /// Light or dark; the desktop's unless a check asks for one.
    mode: Mode,
    /// The desktop's icon theme, and Rivet's own icons for what it hasn't got.
    icons: IconTheme,
    own: IconTheme,
    mime: MimeDb,
    shot: Option<rivet_kit::Shot>,
    archive: Option<PathBuf>,
    entries: Vec<Entry>,
    /// Each entry's file type, from its name.
    kinds: Vec<String>,
    /// The archive being read (its list hasn't arrived).
    loading: bool,
    /// The folder shown, as a path in the archive ("" at its top).
    folder: String,
    /// The folder to come back to once the archive has been read again (after adding to it).
    keep: Option<String>,
    selected: BTreeSet<String>,
    /// The row a range selection starts from.
    anchor: Option<String>,
    sort: (Sort, bool),
    /// The rows shown: indexes into `entries`, in order. Made again when `stale`.
    rows: Vec<usize>,
    stale: bool,
    /// Find: whether its field is in the location bar, what it has, and whether to focus it.
    finding: bool,
    find: String,
    find_focus: bool,
    /// Work under way: what it says, and the flag that stops it.
    busy: Option<(String, Arc<AtomicBool>)>,
    /// The line along the bottom: what it says, whether it is trouble, something to show.
    note: Option<(String, bool, Option<PathBuf>)>,
    chooser: Chooser<Ask>,
    making: Option<Making>,
    making_win: windows::WinState,
    /// Checks draw what dropping files would do, without files being dragged.
    drop_preview: bool,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
}

/// Bytes as a person reads them: "5 bytes", "1.2 MB".
pub fn human_size(n: u64) -> String {
    const UNITS: [&str; 5] = ["kB", "MB", "GB", "TB", "PB"];
    if n < 1000 {
        return if n == 1 { "1 byte".into() } else { format!("{n} bytes") };
    }
    let (mut v, mut i) = (n as f64 / 1000.0, 0);
    while v >= 1000.0 && i < UNITS.len() - 1 {
        v /= 1000.0;
        i += 1;
    }
    if v < 10.0 { format!("{v:.1} {}", UNITS[i]) } else { format!("{v:.0} {}", UNITS[i]) }
}

/// An entry's time as "2026-11-24 00:10" (the clock the archive tool printed, as it reads).
pub fn when(stamp: i64) -> String {
    if stamp <= 0 {
        return String::new();
    }
    let (days, secs) = (stamp.div_euclid(86400), stamp.rem_euclid(86400));
    // A day count back to a date, in the calendar in use everywhere now.
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}", secs / 3600, secs % 3600 / 60)
}


/// "1 item", "3 items".
fn items(n: usize) -> String {
    if n == 1 { "1 item".to_string() } else { format!("{n} items") }
}

/// Each entry's file type, from its name, for its icon and its Type.
fn kinds(mime: &MimeDb, entries: &[Entry]) -> Vec<String> {
    entries.iter().map(|e| if e.dir { "inode/directory".to_string() } else { mime.guess_by_name(Path::new(e.name())).unwrap_or_else(|| "application/octet-stream".to_string()) }).collect()
}

/// The rows to show: the entries right inside `folder`, or, while finding, every entry in the
/// archive whose name has `find` in it. Folders first, sorted as asked.
fn rows(entries: &[Entry], kinds: &[String], folder: &str, find: &str, sort: (Sort, bool)) -> Vec<usize> {
    let find = find.trim().to_lowercase();
    let mut rows: Vec<usize> = entries.iter().enumerate().filter(|(_, e)| if find.is_empty() { e.parent() == folder } else { e.name().to_lowercase().contains(&find) }).map(|(i, _)| i).collect();
    rows.sort_by(|a, b| {
        let (x, y) = (&entries[*a], &entries[*b]);
        let by = match sort.0 {
            Sort::Name => std::cmp::Ordering::Equal,
            Sort::Size => x.size.cmp(&y.size),
            Sort::Type => kinds.get(*a).cmp(&kinds.get(*b)),
            Sort::Changed => x.modified.cmp(&y.modified),
        };
        let by = by.then_with(|| x.name().to_lowercase().cmp(&y.name().to_lowercase()));
        y.dir.cmp(&x.dir).then(if sort.1 { by } else { by.reverse() })
    });
    rows
}

/// How many files are under a folder, and how big they are together.
fn inside(entries: &[Entry], folder: &str) -> (usize, u64) {
    let under = format!("{folder}/");
    entries.iter().filter(|e| !e.dir && e.path.starts_with(&under)).fold((0, 0), |(n, s), e| (n + 1, s + e.size))
}

/// A made-up archive, for screenshots.
fn demo() -> Vec<Entry> {
    let at = 1_795_000_000;
    let f = |path: &str, size: u64, days: i64| Entry { path: path.into(), dir: false, size, modified: at - days * 86400 - size as i64 % 80000 };
    let d = |path: &str, days: i64| Entry { path: path.into(), dir: true, size: 0, modified: at - days * 86400 };
    vec![
        d("Trip", 3),
        d("Trip/Maps", 15),
        f("Trip/Maps/coast.pdf", 1_204_880, 16),
        f("Trip/Maps/town.png", 742_116, 15),
        d("Trip/Notes", 4),
        f("Trip/Notes/day one.md", 3_120, 9),
        f("Trip/Notes/day two.md", 2_874, 8),
        f("Trip/Notes/places to eat.md", 1_874, 4),
        d("Trip/Photos", 3),
        f("Trip/Photos/beach huts.jpg", 2_611_004, 9),
        f("Trip/Photos/cliff path.jpg", 3_002_517, 8),
        f("Trip/Photos/harbor.jpg", 3_412_880, 9),
        f("Trip/Photos/lighthouse.jpg", 2_904_112, 9),
        f("Trip/Photos/low tide.jpg", 4_120_034, 8),
        f("Trip/Photos/market.jpg", 2_250_870, 7),
        f("Trip/Photos/pier at dusk.jpg", 3_780_221, 7),
        f("Trip/Photos/rock pools.jpg", 2_488_660, 6),
        d("Trip/Receipts", 5),
        f("Trip/Receipts/ferry.pdf", 88_410, 12),
        f("Trip/Receipts/hotel.pdf", 131_902, 11),
        f("Trip/Receipts/museum.pdf", 46_220, 8),
        d("Trip/Videos", 6),
        f("Trip/Videos/ferry.mp4", 48_220_114, 9),
        f("Trip/Videos/waves.mp4", 31_880_402, 6),
        f("Trip/bookings.ics", 5_610, 21),
        f("Trip/budget.ods", 18_204, 18),
        f("Trip/contacts.vcf", 2_118, 22),
        f("Trip/ferry times.pdf", 152_330, 19),
        f("Trip/itinerary.md", 4_211, 20),
        f("Trip/packing list.txt", 912, 25),
        f("Trip/playlist.m3u", 1_480, 17),
        f("Trip/route.gpx", 248_330, 14),
        f("Trip/souvenirs.txt", 640, 5),
        f("Trip/tickets.pdf", 96_118, 23),
        f("Trip/tide tables.csv", 7_942, 16),
        f("Trip/trail map.png", 1_884_506, 15),
        f("Trip/weather.json", 3_306, 10),
    ]
}


impl ViceApp {
    pub fn new(_cc: &eframe::CreationContext, start: Start, screenshot: Option<PathBuf>) -> ViceApp {
        let (tx, rx) = channel();
        let mut app = ViceApp {
            look: LiveLook::new(),
            mode: Mode::System,
            icons: IconTheme::new(&rivet_look::icons::detect_system_theme()),
            own: IconTheme::new("hicolor"),
            mime: MimeDb::load(),
            shot: screenshot.map(rivet_kit::Shot::new),
            archive: None,
            entries: Vec::new(),
            kinds: Vec::new(),
            loading: false,
            folder: String::new(),
            keep: None,
            selected: BTreeSet::new(),
            anchor: None,
            sort: (Sort::Name, true),
            rows: Vec::new(),
            stale: true,
            finding: false,
            find: String::new(),
            find_focus: false,
            busy: None,
            note: None,
            chooser: Chooser::default(),
            making: None,
            making_win: windows::WinState::new(1, Vec2::new(440.0, 230.0)),
            drop_preview: false,
            tx,
            rx,
        };
        if app.shot.is_some() {
            // Checks draw a made-up archive and run nothing. RIVET_THEME=light|dark picks the
            // look. RIVET_VICE_SCENE picks another state: "empty" (no archive), "compress" (the
            // question asked before making one), "busy" (extracting), "selected" (two rows
            // chosen, inside a folder), "done" (what was extracted), "find" (finding "pdf"),
            // "drop" (files dragged over the archive), "drop-empty" (over the empty window).
            app.mode = match std::env::var("RIVET_THEME").as_deref() {
                Ok("light") => Mode::Light,
                Ok("dark") => Mode::Dark,
                _ => Mode::System,
            };
            let scene = std::env::var("RIVET_VICE_SCENE").unwrap_or_default();
            if !scene.contains("empty") {
                app.archive = Some(PathBuf::from("/home/sam/Documents/Trip.zip"));
                app.entries = demo();
                app.kinds = kinds(&app.mime, &app.entries);
                app.folder = "Trip".into();
            }
            match scene.as_str() {
                "compress" => app.making = Some(Making { sources: vec![PathBuf::from("/home/sam/Documents/Trip")], name: "Trip".into(), format: Format::TarGz }),
                "busy" => app.busy = Some(("Extracting Trip.zip…".into(), Arc::default())),
                "selected" => {
                    app.folder = "Trip/Photos".into();
                    app.selected = ["Trip/Photos/harbor.jpg", "Trip/Photos/low tide.jpg"].into_iter().map(String::from).collect();
                }
                "done" => app.note = Some(("Extracted to Documents/Trip.".into(), false, Some(PathBuf::from("/home/sam/Documents/Trip")))),
                "find" => {
                    app.finding = true;
                    app.find = "pdf".into();
                }
                "drop" | "drop-empty" => app.drop_preview = true,
                _ => {}
            }
            return app;
        }
        match start {
            Start::Empty => {}
            Start::Open(p) => app.open(p),
            Start::Compress(files) => app.ask_compress(files),
        }
        app
    }

    fn live(&self) -> bool {
        self.shot.is_none()
    }

    /// An icon at `px` points: the desktop's icon theme's, else Rivet's own.
    fn icon(&mut self, ctx: &egui::Context, names: &[&str], px: f32) -> Option<egui::TextureHandle> {
        let px = (px * ctx.pixels_per_point()).round() as u32;
        self.icons.texture(ctx, names, px).or_else(|| self.own.texture(ctx, names, px))
    }

    /// An entry's icon for its type, or its shape in one color (to tint) for a selected row.
    fn kind_icon(&mut self, ctx: &egui::Context, i: usize, px: f32, mask: bool) -> Option<egui::TextureHandle> {
        let names = if self.entries[i].dir { vec!["folder".to_string(), "inode-directory".to_string()] } else { self.mime.icon_names(&self.kinds[i]) };
        let mut refs: Vec<&str> = names.iter().map(String::as_str).collect();
        refs.push("text-x-generic");
        let px = (px * ctx.pixels_per_point()).round() as u32;
        if mask { self.icons.mask(ctx, &refs, px).or_else(|| self.own.mask(ctx, &refs, px)) } else { self.icons.texture(ctx, &refs, px).or_else(|| self.own.texture(ctx, &refs, px)) }
    }

    fn archive_name(&self) -> String {
        self.archive.as_ref().and_then(|a| a.file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
    }

    /// Whether the archive that is open can take more.
    fn addable(&self) -> bool {
        !self.loading && self.archive.as_deref().is_some_and(rivet_archive::can_add)
    }

    /// Read an archive, and show it when its list arrives.
    fn open(&mut self, path: PathBuf) {
        if !self.live() {
            return;
        }
        self.loading = true;
        self.note = None;
        self.entries.clear();
        self.kinds.clear();
        self.selected.clear();
        self.folder.clear();
        self.close_find();
        self.stale = true;
        self.archive = Some(path.clone());
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let list = rivet_archive::list(&path, &AtomicBool::new(false));
            let _ = tx.send(Msg::Listed(path, list));
        });
    }

    /// Ask the desktop's file picker.
    fn pick(&mut self, ask: Ask) {
        if self.chooser.busy() || self.busy.is_some() || !self.live() {
            return;
        }
        let start = self.archive.as_ref().and_then(|a| a.parent().map(PathBuf::from)).or_else(|| std::env::var_os("HOME").map(PathBuf::from));
        let question = match ask {
            Ask::Archive => chooser::Ask::open("Open an Archive").filter(Filter::archives()).filter(Filter::all()),
            Ask::ExtractAll | Ask::ExtractSome => chooser::Ask::folder("Extract Into"),
            Ask::Folder => chooser::Ask::folder("Folder to Compress"),
            Ask::Files => chooser::Ask::open_many("Files to Compress"),
            Ask::Add => chooser::Ask::open_many("Add to the Archive"),
        };
        self.chooser.ask(ask, question.in_folder(start.as_deref()));
    }

    /// What the file picker answered.
    fn chosen(&mut self, ask: Ask, v: Vec<PathBuf>) {
        let Some(first) = v.first().cloned() else { return };
        match ask {
            Ask::Archive => self.open(first),
            Ask::ExtractAll => self.extract(first, false),
            Ask::ExtractSome => self.extract(first, true),
            Ask::Folder | Ask::Files => self.ask_compress(v),
            Ask::Add => self.add(v),
        }
    }

    /// Run work on a thread, with a line saying so and a way to stop it.
    fn work(&mut self, says: String, job: impl FnOnce(&AtomicBool) -> Msg + Send + 'static) {
        let stop = Arc::new(AtomicBool::new(false));
        self.busy = Some((says, stop.clone()));
        self.note = None;
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(job(&stop));
        });
    }

    fn extract(&mut self, into: PathBuf, only_selected: bool) {
        let Some(archive) = self.archive.clone() else { return };
        let name = self.archive_name();
        if only_selected {
            let paths: Vec<String> = self.selected.iter().cloned().collect();
            let count = paths.len();
            self.work(format!("Extracting from {name}…"), move |stop| match rivet_archive::extract_some(&archive, &paths, &into, stop) {
                Ok(()) => Msg::Done(format!("Extracted {} into {}.", items(count), short(&into)), false, Some(into)),
                Err(e) => Msg::Done(trouble("Couldn't extract", &e), e != "Cancelled", None),
            });
        } else {
            self.work(format!("Extracting {name}…"), move |stop| match rivet_archive::extract(&archive, &into, stop, &rivet_archive::free_name) {
                Ok(made) => Msg::Done(format!("Extracted to {}.", short(&made)), false, Some(made)),
                Err(e) => Msg::Done(trouble("Couldn't extract", &e), e != "Cancelled", None),
            });
        }
    }

    /// Put files into the folder shown in the archive, then read it again.
    fn add(&mut self, files: Vec<PathBuf>) {
        let Some(archive) = self.archive.clone() else { return };
        if files.is_empty() || !self.live() {
            return;
        }
        let folder = self.folder.clone();
        let existing: Vec<String> = self.entries.iter().map(|e| e.path.clone()).collect();
        let name = self.archive_name();
        let place = if folder.is_empty() { name.clone() } else { folder.clone() };
        self.keep = Some(folder.clone());
        self.work(format!("Adding to {name}…"), move |stop| match rivet_archive::add(&archive, &files, &folder, &existing, stop) {
            Ok(added) => Msg::Added(archive, format!("Added {} to {place}.", items(added.len()))),
            Err(e) => Msg::Done(trouble("Couldn't add to the archive", &e), e != "Cancelled", None),
        });
    }

    /// Ask what to call the archive and what kind to make, before making it.
    fn ask_compress(&mut self, sources: Vec<PathBuf>) {
        if sources.is_empty() {
            return;
        }
        let format = Format::ALL.into_iter().find(|f| f.available()).unwrap_or(Format::Zip);
        self.making = Some(Making { name: rivet_archive::suggest_name(&sources), sources, format });
    }

    fn compress(&mut self, m: Making) {
        let dir = m.sources[0].parent().map(PathBuf::from).unwrap_or_default();
        let archive = rivet_archive::free_name(&dir, &dir.join(format!("{}{}", m.name.trim(), m.format.ext())));
        let name = archive.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        self.work(format!("Making {name}…"), move |stop| match rivet_archive::compress(&m.sources, &archive, m.format, stop) {
            Ok(()) => Msg::Made(archive),
            Err(e) => Msg::Done(trouble("Couldn't make the archive", &e), e != "Cancelled", None),
        });
    }

    /// What the threads have reported since the last frame, and files dropped on the window.
    fn poll(&mut self, ctx: &egui::Context) {
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                Msg::Listed(path, list) => {
                    if self.archive.as_ref() != Some(&path) {
                        continue;
                    }
                    self.loading = false;
                    match list {
                        Ok(entries) => {
                            self.kinds = kinds(&self.mime, &entries);
                            self.entries = entries;
                            let keep = self.keep.take().filter(|f| f.is_empty() || self.entries.iter().any(|e| e.dir && e.path == *f));
                            if let Some(folder) = keep {
                                self.folder = folder;
                            } else if let [only] = rows(&self.entries, &self.kinds, "", "", self.sort).as_slice()
                                && self.entries[*only].dir
                            {
                                // One folder at the top holding everything: start inside it.
                                self.folder = self.entries[*only].path.clone();
                            }
                        }
                        Err(e) => {
                            self.archive = None;
                            self.note = Some((trouble(&format!("Couldn't open {}", path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()), &e), true, None));
                        }
                    }
                    self.stale = true;
                }
                Msg::Done(says, bad, show) => {
                    self.busy = None;
                    self.note = Some((says, bad, show));
                }
                Msg::Made(archive) => {
                    self.busy = None;
                    self.open(archive.clone());
                    self.note = Some((format!("Made {}.", short(&archive)), false, archive.parent().map(PathBuf::from)));
                }
                Msg::Added(archive, says) => {
                    self.busy = None;
                    let keep = self.keep.take();
                    self.open(archive);
                    self.keep = keep;
                    self.note = Some((says, false, None));
                }
            }
        }
        if self.busy.is_some() || self.loading {
            ctx.request_repaint_after(std::time::Duration::from_millis(120));
        }
        // Files dropped on the window: into the archive that is open when it can take more;
        // otherwise an archive opens and anything else is made into a new one.
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect());
        if !dropped.is_empty() && self.busy.is_none() && self.making.is_none() {
            match dropped.as_slice() {
                _ if self.addable() => self.add(dropped),
                [one] if rivet_archive::is_archive(one) => self.open(one.clone()),
                _ => self.ask_compress(dropped),
            }
        }
    }

    fn go(&mut self, folder: String) {
        self.folder = folder;
        self.selected.clear();
        self.anchor = None;
        self.stale = true;
    }

    fn up(&mut self) {
        if !self.folder.is_empty() {
            let parent = self.folder.rsplit_once('/').map_or(String::new(), |(p, _)| p.to_string());
            self.go(parent);
        }
    }

    fn open_find(&mut self) {
        if self.archive.is_some() && !self.loading {
            self.finding = true;
            self.find_focus = true;
        }
    }

    fn close_find(&mut self) {
        if self.finding {
            self.finding = false;
            self.find.clear();
            self.stale = true;
        }
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        if self.making.is_some() {
            return;
        }
        if self.finding && ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.close_find();
            return;
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, Key::F)) {
            self.open_find();
        }
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        let has = self.archive.is_some() && !self.loading;
        let (open, new, extract, all, up, clear) = ctx.input_mut(|i| {
            (
                i.consume_key(egui::Modifiers::COMMAND, Key::O),
                i.consume_key(egui::Modifiers::COMMAND, Key::N),
                i.consume_key(egui::Modifiers::COMMAND, Key::E),
                i.consume_key(egui::Modifiers::COMMAND, Key::A),
                i.consume_key(egui::Modifiers::NONE, Key::Backspace) || i.consume_key(egui::Modifiers::ALT, Key::ArrowUp),
                i.consume_key(egui::Modifiers::NONE, Key::Escape),
            )
        });
        if open {
            self.pick(Ask::Archive);
        }
        if new {
            self.pick(Ask::Files);
        }
        if extract && has {
            self.pick(Ask::ExtractAll);
        }
        if all {
            self.selected = self.rows.iter().map(|i| self.entries[*i].path.clone()).collect();
        }
        if up && !self.finding {
            self.up();
        }
        if clear {
            self.selected.clear();
        }
    }

    /// Rivet Files' toolbar, with Rivet Vice's actions: up a folder; open, new and add; where
    /// you are (or what to find); find, extract and sort; and the menu.
    fn toolbar(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let has = self.archive.is_some() && !self.loading;
        let free = self.busy.is_none() && !self.chooser.busy();
        let n = self.selected.len();
        let (b, gap) = (toolbar::BUTTON, toolbar::GROUP_GAP);
        ui.scope_builder(a11y::area(Role::Toolbar, "Toolbar"), |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = toolbar::SPACING;
                let icon = self.icon(&ctx, &["go-up-symbolic", "go-up"], 16.0);
                if toolbar::icon_button(ui, icon.as_ref(), "▲", "Up a folder (Backspace)", has && !self.folder.is_empty() && !self.finding, false, true, b).clicked() {
                    self.up();
                }
                ui.add_space(gap);
                let icon = self.icon(&ctx, &["document-open-symbolic", "document-open"], 16.0);
                if toolbar::icon_button(ui, icon.as_ref(), "Open", "Open an archive (Ctrl+O)", free, false, true, b).clicked() {
                    self.pick(Ask::Archive);
                }
                let icon = self.icon(&ctx, &["rivet-archive-new-symbolic"], 16.0);
                toolbar::icon_menu_button(ui, icon.as_ref(), "New", "New archive", free, |ui| self.new_menu(ui));
                let icon = self.icon(&ctx, &["rivet-archive-add-symbolic"], 16.0);
                let (addable, why) = match self.archive_name() {
                    _ if !has => (false, "Open an archive to add to it".to_string()),
                    _ if self.addable() => (true, format!("Add files to {} (or drop them here)", if self.folder.is_empty() { self.archive_name() } else { self.folder.rsplit('/').next().unwrap_or_default().to_string() })),
                    name => (false, format!("Rivet can't add to {} archives yet: zip, 7z and tar only", rivet_archive::archive_ext(&name).unwrap_or(".tar.gz"))),
                };
                if toolbar::icon_button(ui, icon.as_ref(), "Add", &why, addable && free, false, true, b).on_disabled_hover_text(&why).clicked() {
                    self.pick(Ask::Add);
                }
                ui.add_space(8.0);
                // The buttons on the right: find, two extracts, sort, menu, and two gaps.
                let right_w = 5.0 * (b.x + toolbar::SPACING) + 2.0 * gap + 14.0;
                let path_w = (ui.available_width() - right_w).max(80.0);
                let surface = toolbar::location_frame(ui.visuals(), None);
                ui.allocate_ui_with_layout(Vec2::new(path_w, 32.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    surface.show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.set_min_height(24.0);
                        if self.finding {
                            self.find_field(ui);
                        } else {
                            self.crumbs(ui);
                        }
                    });
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // Right to left: the last button first.
                    toolbar::menu_button(ui, "Menu", |ui| self.main_menu(ui));
                    let icon = self.icon(&ctx, &["view-sort-ascending-symbolic", "view-sort-ascending"], 16.0);
                    toolbar::icon_menu_button(ui, icon.as_ref(), "Sort", "Sort", has, |ui| self.sort_menu(ui));
                    ui.add_space(gap);
                    let icon = self.icon(&ctx, &["rivet-extract-symbolic"], 16.0);
                    if toolbar::icon_button(ui, icon.as_ref(), "Extract", "Extract everything (Ctrl+E)", has && free, false, true, b).clicked() {
                        self.pick(Ask::ExtractAll);
                    }
                    let icon = self.icon(&ctx, &["rivet-extract-selected-symbolic"], 16.0);
                    let tip = if n == 0 { "Select items to extract only those".to_string() } else { format!("Extract the {} selected", items(n)) };
                    if toolbar::icon_button(ui, icon.as_ref(), "Some", &tip, has && free && n > 0, false, true, b).on_disabled_hover_text(&tip).clicked() {
                        self.pick(Ask::ExtractSome);
                    }
                    ui.add_space(gap);
                    let icon = self.icon(&ctx, &["edit-find-symbolic", "system-search-symbolic", "edit-find"], 16.0);
                    if toolbar::icon_button(ui, icon.as_ref(), "Find", "Find in this archive (Ctrl+F)", has, self.finding, true, b).clicked() {
                        if self.finding {
                            self.close_find();
                        } else {
                            self.open_find();
                        }
                    }
                });
            });
        });
    }

    /// Roomier rows for the menus the toolbar opens, as in Rivet Files.
    fn roomy(ui: &mut egui::Ui) {
        ui.set_min_width(220.0);
        ui.spacing_mut().button_padding = Vec2::new(10.0, 6.0);
        ui.spacing_mut().item_spacing.y = 4.0;
    }

    fn new_menu(&mut self, ui: &mut egui::Ui) {
        Self::roomy(ui);
        self.new_menu_items(ui, true);
    }

    fn sort_menu(&mut self, ui: &mut egui::Ui) {
        Self::roomy(ui);
        for (by, label) in [(Sort::Name, "By Name"), (Sort::Size, "By Size"), (Sort::Type, "By Type"), (Sort::Changed, "By Modification Date")] {
            if ui.radio(self.sort.0 == by, label).clicked() {
                self.sort.0 = by;
                self.stale = true;
            }
        }
        ui.separator();
        let mut reversed = !self.sort.1;
        if ui.checkbox(&mut reversed, "Reversed Order").changed() {
            self.sort.1 = !reversed;
            self.stale = true;
        }
    }

    fn main_menu(&mut self, ui: &mut egui::Ui) {
        Self::roomy(ui);
        let has = self.archive.is_some() && !self.loading;
        let free = self.busy.is_none() && !self.chooser.busy();
        if ui.add_enabled(free, egui::Button::new("Open Archive…").shortcut_text("Ctrl+O")).clicked() {
            self.pick(Ask::Archive);
        }
        self.new_menu_items(ui, free);
        if ui.add_enabled(free && self.addable(), egui::Button::new("Add Files…")).clicked() {
            self.pick(Ask::Add);
        }
        ui.separator();
        if ui.add_enabled(has && free, egui::Button::new("Extract All…").shortcut_text("Ctrl+E")).clicked() {
            self.pick(Ask::ExtractAll);
        }
        if ui.add_enabled(has && free && !self.selected.is_empty(), egui::Button::new("Extract Selected…")).clicked() {
            self.pick(Ask::ExtractSome);
        }
        ui.separator();
        if ui.add_enabled(has, egui::Button::new("Select All").shortcut_text("Ctrl+A")).clicked() {
            self.selected = self.rows.iter().map(|i| self.entries[*i].path.clone()).collect();
        }
        if ui.add_enabled(has, egui::Button::new("Find").shortcut_text("Ctrl+F")).clicked() {
            self.open_find();
        }
        if let Some(a) = self.archive.clone()
            && ui.button("Show in Files").clicked()
            && self.live()
        {
            show_in_files(&a);
        }
    }

    fn new_menu_items(&mut self, ui: &mut egui::Ui, free: bool) {
        if ui.add_enabled(free, egui::Button::new("New Archive of Files…").shortcut_text("Ctrl+N")).clicked() {
            self.pick(Ask::Files);
        }
        if ui.add_enabled(free, egui::Button::new("New Archive of a Folder…")).clicked() {
            self.pick(Ask::Folder);
        }
    }

    /// Where you are, as Rivet Files' folder buttons: the archive, then each folder down to the
    /// one shown, which is drawn selected.
    fn crumbs(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let Some(archive) = self.archive.clone() else {
            ui.add_space(6.0);
            ui.label(egui::RichText::new("No archive open").color(ui.visuals().weak_text_color()));
            return;
        };
        let mut steps = vec![(self.archive_name(), String::new())];
        let mut so_far = String::new();
        for part in self.folder.split('/').filter(|p| !p.is_empty()) {
            so_far = if so_far.is_empty() { part.to_string() } else { format!("{so_far}/{part}") };
            steps.push((part.to_string(), so_far.clone()));
        }
        let names = self.mime.guess_by_name(&archive).map(|m| self.mime.icon_names(&m)).unwrap_or_default();
        let mut symbolic: Vec<String> = names.iter().map(|n| format!("{n}-symbolic")).collect();
        symbolic.push("package-x-generic-symbolic".into());
        let refs: Vec<&str> = symbolic.iter().map(String::as_str).collect();
        let px = (16.0 * ctx.pixels_per_point()).round() as u32;
        let archive_icon = self.icons.texture(&ctx, &refs, px);
        let last = steps.len() - 1;
        let mut go = None;
        egui::ScrollArea::horizontal().id_salt("crumbs").scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden).stick_to_right(true).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for (i, (label, path)) in steps.into_iter().enumerate() {
                    let icon = if i == 0 { archive_icon.as_ref() } else { None };
                    let resp = toolbar::crumb(ui, icon, &label, i == last);
                    if i != last && resp.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if i != last && resp.clicked() {
                        go = Some(path);
                    }
                }
            });
        });
        if let Some(path) = go {
            self.go(path);
        }
    }

    /// Find, in the location bar: names anywhere in the archive with these letters in them.
    fn find_field(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let fg = ui.visuals().weak_text_color();
        if let Some(t) = self.icon(&ctx, &["edit-find-symbolic", "system-search-symbolic", "edit-find"], 16.0) {
            let (r, _) = ui.allocate_exact_size(Vec2::new(20.0, 26.0), Sense::hover());
            paint_tex(ui.painter(), &t, Rect::from_center_size(r.center(), Vec2::splat(15.0)), fg);
        }
        let resp = ui.add(egui::TextEdit::singleline(&mut self.find).frame(egui::Frame::NONE).align(Align2::LEFT_CENTER).min_size(Vec2::new(0.0, 26.0)).desired_width(f32::INFINITY).hint_text("Find in this archive")).accessible_name("Find in this archive");
        if std::mem::take(&mut self.find_focus) {
            resp.request_focus();
        }
        if resp.changed() {
            self.selected.clear();
            self.stale = true;
        }
    }

    /// What is in the folder shown (or what was found), drawn as Rivet Files' list view.
    fn list(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let v = ui.visuals().clone();
        if self.loading {
            centered(ui, "Reading the archive…", "");
            return;
        }
        if self.archive.is_none() {
            self.welcome(ui);
            return;
        }
        if self.stale {
            let find = if self.finding { self.find.as_str() } else { "" };
            self.rows = rows(&self.entries, &self.kinds, &self.folder, find, self.sort);
            self.stale = false;
        }
        const ROW: f32 = 28.0;
        const ICON: f32 = 22.0;
        const HEADER: f32 = 26.0;
        let found = self.finding && !self.find.trim().is_empty();
        let full_w = ui.available_width();
        // Size, Type (or, while finding, Folder) and Date Modified share what Name's 160 points
        // leave, narrowing to 60% and then leaving out Type, Size and the date in that order.
        let mut widths: [f32; 3] = [90.0, if found { 220.0 } else { 150.0 }, 150.0];
        let room = (full_w - 16.0 - 160.0).max(0.0);
        for i in [1, 0, 2] {
            if widths.iter().sum::<f32>() * 0.6 <= room {
                break;
            }
            widths[i] = 0.0;
        }
        let fit = (room / widths.iter().sum::<f32>().max(1.0)).min(1.0);
        let [size_w, type_w, date_w] = widths.map(|w| w * fit);
        let name_w = (full_w - 16.0 - size_w - type_w - date_w).max(0.0);
        // The headings: click one to sort by it, again to turn the order round.
        let retro = rivet_look::style::retro(&ctx);
        let (hrect, _) = ui.allocate_exact_size(Vec2::new(full_w, HEADER), Sense::hover());
        ui.painter().rect_filled(hrect.shrink2(Vec2::new(4.0, 1.0)), corner(retro, r_sm()), v.faint_bg_color);
        let mut x = hrect.left() + 4.0;
        let columns = [("Name", Some(Sort::Name), name_w), ("Size", Some(Sort::Size), size_w), if found { ("Folder", None, type_w) } else { ("Type", Some(Sort::Type), type_w) }, ("Date Modified", Some(Sort::Changed), date_w)];
        for (label, key, w) in columns {
            if w <= 0.0 {
                continue;
            }
            let r = Rect::from_min_size(Pos2::new(x, hrect.top()), Vec2::new(w, HEADER));
            x += w;
            let sorted = key == Some(self.sort.0);
            let resp = ui.interact(r, Id::unique(("vice-heading", label)), if key.is_some() { Sense::click() } else { Sense::hover() });
            if key.is_some() && resp.hovered() {
                ui.painter().rect_filled(r, 0.0, v.widgets.hovered.weak_bg_fill);
            }
            let mut job = egui::text::LayoutJob::simple_singleline(label.to_string(), ui_font(12.5), v.strong_text_color());
            job.wrap = egui::text::TextWrapping::truncate_at_width((w - if sorted { 32.0 } else { 12.0 }).max(10.0));
            let g = ui.painter().layout_job(job);
            let tr = Rect::from_min_size(Pos2::new(r.left() + 8.0, r.center().y - g.size().y / 2.0), g.size());
            ui.painter().with_clip_rect(r.intersect(ui.clip_rect())).galley(tr.min, g, v.strong_text_color());
            if sorted {
                // Which way it runs, drawn: not every font has the arrows.
                let c = Pos2::new(tr.right() + 10.0, r.center().y);
                let pts = if self.sort.1 { vec![c + Vec2::new(-4.0, 2.0), c + Vec2::new(4.0, 2.0), c + Vec2::new(0.0, -3.0)] } else { vec![c + Vec2::new(-4.0, -2.0), c + Vec2::new(4.0, -2.0), c + Vec2::new(0.0, 3.0)] };
                ui.painter().add(egui::Shape::convex_polygon(pts, v.strong_text_color(), Stroke::NONE));
            }
            if let Some(by) = key {
                let resp = resp.role(Role::Button, format!("Sort by {label}"));
                let resp = if sorted { resp.described(if self.sort.1 { "Sorted ascending" } else { "Sorted descending" }) } else { resp };
                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    self.sort = if sorted { (by, !self.sort.1) } else { (by, true) };
                    self.stale = true;
                }
            }
        }
        if self.rows.is_empty() {
            if found {
                centered(ui, &format!("Nothing in this archive matches “{}”", self.find.trim()), "");
            } else if self.finding {
                centered(ui, "Type to find names anywhere in this archive", "");
            } else {
                centered(ui, "This folder is empty", "");
            }
            return;
        }
        let mut enter = None;
        let mut extract_row = None;
        let rows = self.rows.clone();
        let archive_name = self.archive_name();
        ui.scope_builder(a11y::area(Role::ListBox, "Archive contents"), |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show_rows(ui, ROW, rows.len(), |ui, range| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for k in range {
                    let i = rows[k];
                    let e = self.entries[i].clone();
                    let (row, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW), Sense::click());
                    let on = self.selected.contains(&e.path);
                    let (files, _) = if e.dir { inside(&self.entries, &e.path) } else { (0, 0) };
                    let size = if e.dir { if files == 1 { "1 file".to_string() } else { format!("{files} files") } } else { human_size(e.size) };
                    let detail = if e.dir { format!("Folder, {size}") } else { format!("{size}, {}", when(e.modified)) };
                    let resp = resp.role(Role::ListBoxOption, e.name()).selected(on).described(detail);
                    if resp.gained_focus() && !ui.input(|i| i.pointer.any_down()) && !on {
                        self.selected = BTreeSet::from([e.path.clone()]);
                        self.anchor = Some(e.path.clone());
                    }
                    if resp.has_focus() && e.dir && ui.input(|i| i.key_pressed(Key::Enter)) {
                        enter = Some(e.path.clone());
                    }
                    // Rows are inset and rounded like every other item, as in Rivet Files.
                    let pill = row.shrink2(Vec2::new(4.0, 0.0));
                    if on {
                        ui.painter().rect_filled(pill, corner(retro, r_sm()), v.selection.bg_fill);
                        // Retro: outlined in ink. Rows touch, so no shadow.
                        if retro {
                            ui.painter().rect_stroke(pill, r_button(), Stroke::new(1.5, retro_line(&v)), egui::StrokeKind::Inside);
                        }
                    } else if resp.hovered() {
                        ui.painter().rect_filled(pill, corner(retro, r_sm()), v.widgets.hovered.weak_bg_fill);
                    } else if k % 2 == 1 {
                        ui.painter().rect_filled(pill, corner(retro, r_sm()), v.faint_bg_color);
                    }
                    let fg = if on { v.selection.stroke.color } else { v.text_color() };
                    let weak = if on { v.selection.stroke.color } else { v.weak_text_color() };
                    let icon = Rect::from_min_size(Pos2::new(row.left() + 10.0, row.center().y - ICON / 2.0), Vec2::splat(ICON));
                    // On the highlight, the icon's own shape in one color.
                    if let Some(t) = self.kind_icon(&ctx, i, ICON, on) {
                        paint_tex(ui.painter(), &t, icon, if on { v.selection.stroke.color } else { Color32::WHITE });
                    }
                    let painter = ui.painter().with_clip_rect(row.intersect(ui.clip_rect()));
                    let cell = |x: f32, w: f32, text: String, color: Color32| {
                        if w <= 0.0 {
                            return;
                        }
                        let mut job = egui::text::LayoutJob::simple_singleline(text, ui_font(13.0), color);
                        job.wrap = egui::text::TextWrapping::truncate_at_width((w - 12.0).max(10.0));
                        let g = painter.layout_job(job);
                        painter.galley(Pos2::new(x, row.center().y - g.size().y / 2.0), g, color);
                    };
                    cell(icon.right() + 8.0, name_w - ICON - 12.0, e.name().to_string(), fg);
                    let x = row.left() + 4.0 + name_w;
                    cell(x + 8.0, size_w, size, weak);
                    let kind = if found { if e.parent().is_empty() { archive_name.clone() } else { e.parent().to_string() } } else { self.mime.describe(&self.kinds[i]) };
                    cell(x + size_w + 8.0, type_w, kind, weak);
                    cell(x + size_w + type_w + 8.0, date_w, when(e.modified), weak);
                    if resp.double_clicked() && e.dir {
                        enter = Some(e.path.clone());
                    } else if resp.clicked() || (resp.secondary_clicked() && !on) {
                        let (ctrl, shift) = ui.input(|i| (i.modifiers.command, i.modifiers.shift));
                        let path = e.path.clone();
                        if shift && let Some(from) = self.anchor.as_ref().and_then(|a| rows.iter().position(|i| self.entries[*i].path == *a)) {
                            let (lo, hi) = (from.min(k), from.max(k));
                            self.selected = rows[lo..=hi].iter().map(|i| self.entries[*i].path.clone()).collect();
                        } else if ctrl && !resp.secondary_clicked() {
                            if !self.selected.remove(&path) {
                                self.selected.insert(path.clone());
                            }
                            self.anchor = Some(path);
                        } else {
                            self.selected = BTreeSet::from([path.clone()]);
                            self.anchor = Some(path);
                        }
                    }
                    resp.context_menu(|ui| {
                        Self::roomy(ui);
                        if e.dir && ui.button("Open").clicked() {
                            enter = Some(e.path.clone());
                        }
                        let n = self.selected.len().max(1);
                        if ui.button(if n == 1 { "Extract…".to_string() } else { format!("Extract {}…", items(n)) }).clicked() {
                            extract_row = Some(e.path.clone());
                        }
                    });
                }
            });
        });
        if let Some(path) = enter {
            self.close_find();
            self.go(path);
        }
        if let Some(path) = extract_row {
            if !self.selected.contains(&path) {
                self.selected = BTreeSet::from([path]);
            }
            self.pick(Ask::ExtractSome);
        }
    }

    /// No archive open: what goes here, and the two ways to fill it.
    fn welcome(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let v = ui.visuals().clone();
        let r = ui.available_rect_before_wrap();
        ui.allocate_rect(r, Sense::hover());
        let c = r.center() - Vec2::new(0.0, 24.0);
        if let Some(t) = self.icon(&ctx, &["package-x-generic", "application-x-archive"], 72.0) {
            paint_tex(ui.painter(), &t, Rect::from_center_size(c - Vec2::new(0.0, 74.0), Vec2::splat(72.0)), Color32::WHITE);
        }
        ui.painter().text(c - Vec2::new(0.0, 14.0), Align2::CENTER_CENTER, "Open an archive or drop one here", ui_font(18.0), v.strong_text_color());
        ui.painter().text(c + Vec2::new(0.0, 12.0), Align2::CENTER_CENTER, "Drop other files or a folder to make a new archive.", ui_font(13.0), v.weak_text_color());
        let accent = v.selection.bg_fill;
        let free = self.busy.is_none() && !self.chooser.busy();
        // The two buttons, centered: their width is their words plus padding and the gap.
        let (pad, gap) = (14.0, 8.0);
        let font = egui::TextStyle::Button.resolve(ui.style());
        let width: f32 = ["Open Archive…", "New Archive…"].iter().map(|t| ui.painter().layout_no_wrap(t.to_string(), font.clone(), Color32::WHITE).size().x + 2.0 * pad).sum::<f32>() + gap;
        let row = Rect::from_center_size(c + Vec2::new(0.0, 56.0), Vec2::new(width + 2.0, 34.0));
        ui.scope_builder(egui::UiBuilder::new().max_rect(row).layout(egui::Layout::left_to_right(egui::Align::Center)), |ui| {
            ui.spacing_mut().button_padding = Vec2::new(pad, 7.0);
            ui.spacing_mut().item_spacing.x = gap;
            let open = egui::Button::new(egui::RichText::new("Open Archive…").color(StatusColors::on(accent))).fill(accent);
            if ui.add_enabled(free, open).clicked() {
                self.pick(Ask::Archive);
            }
            if ui.add_enabled(free, egui::Button::new("New Archive…")).clicked() {
                self.pick(Ask::Files);
            }
        });
    }

    /// What dropping the files dragged over the window would do, over the list.
    fn drop_overlay(&mut self, ctx: &egui::Context, area: Rect, accent: Color32) {
        if !self.drop_preview && ctx.input(|i| i.raw.hovered_files.is_empty()) {
            return;
        }
        let v = ctx.global_style().visuals.clone();
        let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, Id::unique("vice-drop")));
        let r = area.shrink(10.0);
        if rivet_look::style::retro(ctx) {
            // Retro: a sticker, outlined in ink with a hard shadow.
            p.rect_filled(r.translate(Vec2::splat(4.0)), r_button(), retro_ink(&v));
            p.rect_filled(r, r_button(), rivet_look::palette::mix(v.extreme_bg_color, accent, 0.10));
            p.rect_stroke(r, r_button(), Stroke::new(1.5, retro_line(&v)), egui::StrokeKind::Inside);
        } else {
            p.rect_filled(r, r_md(), rivet_look::palette::mix(v.extreme_bg_color, accent, 0.10));
            p.rect_stroke(r, r_md(), Stroke::new(2.0, accent), egui::StrokeKind::Inside);
        }
        let (title, under) = if self.addable() {
            let place = if self.folder.is_empty() { self.archive_name() } else { self.folder.rsplit('/').next().unwrap_or_default().to_string() };
            (format!("Drop to add to {place}"), format!("Nothing in {} is written over.", self.archive_name()))
        } else if self.archive.is_some() && !self.loading {
            ("Drop to open or make an archive".to_string(), format!("Rivet can't add to {} yet. An archive opens; other files become a new one.", self.archive_name()))
        } else {
            ("Drop to open or make an archive".to_string(), "An archive opens; other files become a new one.".to_string())
        };
        p.text(r.center() - Vec2::new(0.0, 12.0), Align2::CENTER_CENTER, title, ui_font(18.0), v.strong_text_color());
        p.text(r.center() + Vec2::new(0.0, 14.0), Align2::CENTER_CENTER, under, ui_font(13.0), v.weak_text_color());
        ctx.request_repaint();
    }

    /// The line along the bottom: work under way, what last happened, or what is here.
    fn status_bar(&mut self, ui: &mut egui::Ui) {
        let v = ui.visuals().clone();
        ui.horizontal(|ui| {
            ui.set_min_height(28.0);
            if let Some((says, stop)) = &self.busy {
                ui.add(egui::Spinner::new().size(14.0));
                ui.label(says).announce();
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("Stop").clicked() {
                        stop.store(true, Ordering::Relaxed);
                    }
                });
                return;
            }
            if let Some((says, bad, show)) = self.note.clone() {
                let col = if bad { rivet_look::theme::status(ui.ctx()).danger } else { v.text_color() };
                ui.add(egui::Label::new(egui::RichText::new(says).color(col)).truncate()).announce();
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(p) = show
                        && ui.small_button("Show in Files").clicked()
                        && self.live()
                    {
                        show_in_files(&p);
                    }
                });
                return;
            }
            if self.archive.is_none() || self.loading {
                return;
            }
            // What is selected, else what is shown.
            let (files, bytes) = if self.selected.is_empty() {
                self.entries.iter().filter(|e| !e.dir).fold((0usize, 0u64), |(n, s), e| (n + 1, s + e.size))
            } else {
                self.selected.iter().filter_map(|p| self.entries.iter().find(|e| e.path == *p)).fold((0, 0), |(n, s), e| if e.dir { let (m, t) = inside(&self.entries, &e.path); (n + m, s + t) } else { (n + 1, s + e.size) })
            };
            let what = if files == 1 { "1 file".to_string() } else { format!("{files} files") };
            let text = if !self.selected.is_empty() {
                format!("{what} selected, {}", human_size(bytes))
            } else if self.finding && !self.find.trim().is_empty() {
                format!("{} found", items(self.rows.len()))
            } else {
                format!("{what}, {} unpacked", human_size(bytes))
            };
            ui.centered_and_justified(|ui| {
                ui.label(text);
            });
        });
    }

    /// The question asked before an archive is made: its name and its kind, in an in-app window.
    fn making_window(&mut self, ctx: &egui::Context, accent: Color32) {
        let Some(mut m) = self.making.take() else { return };
        let v = ctx.global_style().visuals.clone();
        let (mut make, mut cancel) = (false, ctx.input(|i| i.key_pressed(Key::Escape)));
        let chrome = windows::Chrome { title: "New Archive".into(), icon: None, close: None, flush: false };
        let area = ctx.content_rect().shrink(16.0);
        let shown = windows::show(ctx, &mut self.making_win, &chrome, area, Vec2::new(380.0, 210.0), |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 10.0);
            let what = match m.sources.as_slice() {
                [one] => one.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
                many => items(many.len()),
            };
            ui.label(egui::RichText::new(format!("Compress {what}")).color(v.weak_text_color()));
            ui.horizontal(|ui| {
                let field = ui.add(egui::TextEdit::singleline(&mut m.name).desired_width((ui.available_width() - 70.0).max(120.0))).accessible_name("Archive name");
                if ui.memory(|mem| mem.focused().is_none()) {
                    field.request_focus();
                }
                ui.label(egui::RichText::new(m.format.ext()).color(v.weak_text_color()));
            });
            ui.horizontal_wrapped(|ui| {
                for f in Format::ALL {
                    if ui.add_enabled(f.available(), egui::Button::selectable(m.format == f, f.ext().trim_start_matches('.'))).on_disabled_hover_text("Install the tool that makes these to choose it.").clicked() {
                        m.format = f;
                    }
                }
            });
            ui.label(egui::RichText::new(m.format.hint()).size(12.0).color(v.weak_text_color()));
            ui.add_space(4.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let ok = !m.name.trim().is_empty() && !m.name.contains('/') && m.format.available();
                let label = egui::RichText::new("Make Archive").color(StatusColors::on(accent));
                if ui.add_enabled(ok, egui::Button::new(label).fill(accent)).clicked() || (ok && ui.input(|i| i.key_pressed(Key::Enter))) {
                    make = true;
                }
                if ui.button("Cancel").clicked() {
                    cancel = true;
                }
            });
        });
        if !shown.open {
            cancel = true;
        }
        if make && self.live() {
            self.compress(m);
        } else if !cancel || !self.live() {
            self.making = Some(m);
        }
    }
}

/// A path as a person says it: from the home folder where it is under it.
fn short(p: &Path) -> String {
    match std::env::var_os("HOME").map(PathBuf::from).and_then(|h| p.strip_prefix(h).ok().map(PathBuf::from)) {
        Some(rest) if !rest.as_os_str().is_empty() => rest.display().to_string(),
        _ => p.display().to_string(),
    }
}

/// What went wrong as a sentence, or that it was stopped.
fn trouble(what: &str, e: &str) -> String {
    if e == "Cancelled" { "Stopped.".to_string() } else { format!("{what}: {}.", e.trim_end_matches('.')) }
}

/// Open the file manager on what was made: its folder, with it selected where the file
/// manager can do that.
fn show_in_files(p: &Path) {
    let folder = if p.is_dir() { p } else { p.parent().unwrap_or(p) };
    let _ = std::process::Command::new("xdg-open").arg(folder).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn();
}

/// The corners of rows and boxes: Retro's, or `modern` in the Modern style.
fn corner(retro: bool, modern: u8) -> u8 {
    if retro { r_button() } else { modern }
}

/// A line in the middle of the empty space, with a quieter one under it.
fn centered(ui: &mut egui::Ui, title: &str, under: &str) {
    let v = ui.visuals().clone();
    let r = ui.available_rect_before_wrap();
    ui.painter().text(r.center() - Vec2::new(0.0, 12.0), Align2::CENTER_CENTER, title, egui::FontId::proportional(17.0), v.text_color());
    let g = ui.painter().layout(under.to_string(), egui::FontId::proportional(13.0), v.weak_text_color(), (r.width() - 60.0).max(120.0));
    ui.painter().galley(Pos2::new(r.center().x - g.size().x / 2.0, r.center().y + 8.0), g, v.weak_text_color());
    ui.allocate_rect(r, Sense::hover());
}


impl eframe::App for ViceApp {
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        if let Some(shot) = &self.shot {
            raw.focused = true;
            rivet_kit::scripted_click("RIVET_VICE", shot.frames(), raw);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let choice = Choice { mode: self.mode, accent: [0x35, 0x84, 0xe4], follow_desktop_colors: true, text_size: 0.0 };
        self.look.frame(&ctx, &choice, self.live());
        self.poll(&ctx);
        self.chooser.watch(frame);
        if let Some((ask, paths)) = self.chooser.show(&ctx) {
            self.chosen(ask, paths);
        }
        self.shortcuts(&ctx);
        let v = ctx.global_style().visuals.clone();
        let accent = self.look.accent(&choice);
        self.own.set_builtin(Some(BuiltinColors { accent, bg: v.extreme_bg_color, fg: v.text_color(), dark: v.dark_mode }));
        egui::Panel::top("vice-toolbar").show_separator_line(false).frame(toolbar::frame(v.panel_fill)).show(ui, |ui| self.toolbar(ui));
        let side = toolbar::SIDE_PAD;
        let status = egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin { left: side, right: side, top: 5, bottom: 4 });
        egui::Panel::bottom("vice-status").show_separator_line(false).frame(status).show(ui, |ui| self.status_bar(ui));
        let list = egui::Frame::NONE.fill(v.extreme_bg_color).inner_margin(egui::Margin { left: 4, right: 4, top: 6, bottom: 4 });
        let area = egui::CentralPanel::default().frame(list).show(ui, |ui| self.list(ui)).response.rect;
        self.drop_overlay(&ctx, area, accent);
        self.making_window(&ctx, accent);
        if let Some(shot) = self.shot.as_mut() {
            shot.step(&ctx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_and_times() {
        assert_eq!(human_size(1), "1 byte");
        assert_eq!(human_size(999), "999 bytes");
        assert_eq!(human_size(4_211), "4.2 kB");
        assert_eq!(human_size(3_412_880), "3.4 MB");
        assert_eq!(human_size(131_902), "132 kB");
        assert_eq!(when(1795479022), "2026-11-24 00:10");
        assert_eq!(when(86401), "1970-01-02 00:00");
        assert_eq!(when(0), "");
    }

    #[test]
    fn a_folders_rows() {
        let all = demo();
        let name = |i: &usize| all[*i].name().to_string();
        let children = |folder: &str, sort| rows(&all, &[], folder, "", sort);
        // Folders first, then by name.
        assert_eq!(
            children("Trip", (Sort::Name, true)).iter().map(name).collect::<Vec<_>>(),
            ["Maps", "Notes", "Photos", "Receipts", "Videos", "bookings.ics", "budget.ods", "contacts.vcf", "ferry times.pdf", "itinerary.md", "packing list.txt", "playlist.m3u", "route.gpx", "souvenirs.txt", "tickets.pdf", "tide tables.csv", "trail map.png", "weather.json"]
        );
        // Turned round, the biggest file comes first; folders stay on top, in turned-round order too.
        assert_eq!(
            children("Trip", (Sort::Size, false)).iter().map(name).collect::<Vec<_>>(),
            ["Videos", "Receipts", "Photos", "Notes", "Maps", "trail map.png", "route.gpx", "ferry times.pdf", "tickets.pdf", "budget.ods", "tide tables.csv", "bookings.ics", "itinerary.md", "weather.json", "contacts.vcf", "playlist.m3u", "packing list.txt", "souvenirs.txt"]
        );
        assert_eq!(children("", (Sort::Name, true)).iter().map(name).collect::<Vec<_>>(), ["Trip"]);
        assert_eq!(inside(&all, "Trip/Receipts"), (3, 88_410 + 131_902 + 46_220));
        assert_eq!(inside(&all, "Trip").0, 31);
    }

    #[test]
    fn finding_and_sorting_by_type() {
        let all = demo();
        let name = |i: &usize| all[*i].name().to_string();
        // Finding looks in every folder, whatever folder is shown.
        assert_eq!(rows(&all, &[], "Trip/Photos", " PDF", (Sort::Name, true)).iter().map(name).collect::<Vec<_>>(), ["coast.pdf", "ferry times.pdf", "ferry.pdf", "hotel.pdf", "museum.pdf", "tickets.pdf"]);
        assert!(rows(&all, &[], "Trip", "no such name", (Sort::Name, true)).is_empty());
        // By type: files of a kind together, by name within it.
        let kinds: Vec<String> = all.iter().map(|e| if e.dir { "inode/directory".into() } else { e.name().rsplit('.').next().unwrap_or_default().to_string() }).collect();
        let by_type: Vec<String> = rows(&all, &kinds, "Trip", "", (Sort::Type, true)).iter().map(name).collect();
        assert_eq!(by_type[4..9], ["Videos", "tide tables.csv", "route.gpx", "bookings.ics", "weather.json"]);
        let pos = |n: &str| by_type.iter().position(|x| x == n).unwrap();
        assert_eq!(pos("ferry times.pdf") + 1, pos("tickets.pdf"));
    }

    #[test]
    fn counting() {
        assert_eq!(items(1), "1 item");
        assert_eq!(items(3), "3 items");
    }
}
