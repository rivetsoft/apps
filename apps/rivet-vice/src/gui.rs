//! Rivet Vice's window: Rivet Files' toolbar (icon buttons, the location bar with the archive's
//! folders, find, sort and the menu), what is in the folder shown, and a line along the bottom
//! that says what is happening. Listing, extracting, adding and compressing all run on threads
//! and report back, so the window never waits on an archive tool.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};

use eframe::egui::{self, Color32, Key, Pos2, Rect, Sense, Vec2};
use rivet_archive::{Entry, Format, Limit};
use rivet_i18n::{fmt, t};
use rivet_look::a11y::{self, Access, Role};
use rivet_look::builtin_icons::BuiltinColors;
use rivet_look::chooser::{self, Chooser, Filter};
use rivet_look::dialog::{self, Answer, Question};
use rivet_look::fonts::ui_font;
use rivet_look::glyphs::Glyph;
use rivet_look::icons::{IconSet, IconTheme};
use rivet_look::keys::{Action, Scope};
use rivet_look::list::{self, Column};
use rivet_look::live::LiveLook;
use rivet_look::search::SearchBox;
use rivet_look::status::{self, Line, Lines};
use rivet_look::theme::paint_tex;
use rivet_look::{empty, sidebar, toolbar};
use rivet_menu::{AppMenu, Menus, Placement};
use rivet_xdg::mime::MimeDb;
use rivet_xdg::text::tidy_path;

use crate::keys;
use crate::prefs::{Page, Prefs};
use crate::settings::Settings;

pub const ICON: rivet_look::app_icon::AppIcon = rivet_look::app_icon::AppIcon { program: "rivet-vice", retro: include_str!("../data/rivet-vice.svg"), modern: include_str!("../data/rivet-vice-modern.svg") };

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
    /// Work finished: what to say, and something made to point at.
    Said(Line, Option<PathBuf>),
    /// This archive unpacks to more than the limit: where it was going, and which part of it.
    OverLimit(PathBuf, PathBuf, Option<Vec<String>>),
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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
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
    pub(crate) look: LiveLook,
    pub(crate) s: Settings,
    pub(crate) prefs: Prefs,
    appmenu: AppMenu,
    /// The desktop's icon theme, for the window's own symbols.
    pub(crate) icons: IconTheme,
    /// What files and folders are drawn with: Rivet's own icons unless changed.
    files: IconTheme,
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
    sort: list::Sort<Sort>,
    /// The rows shown: indexes into `entries`, in order. Made again when `stale`.
    rows: Vec<usize>,
    stale: bool,
    /// Find: whether its field is in the location bar, what it has, and whether to focus it.
    finding: bool,
    find: String,
    find_focus: bool,
    /// Work under way: what it says, and the flag that stops it.
    busy: Option<(String, Arc<AtomicBool>)>,
    /// The line along the bottom: what last happened, and the folder its Show in Files opens.
    lines: Lines,
    shown: Option<PathBuf>,
    chooser: Chooser<Ask>,
    making: Option<Making>,
    /// An extraction stopped at the limit, waiting on the person: where to, and which part.
    past_limit: Option<(PathBuf, Option<Vec<String>>)>,
    /// Quick Actions (Ctrl+Shift+P), while it's open.
    quick: Option<rivet_look::quick::QuickPanel>,
    /// Listening for files dropped on the window (Wayland) has been started.
    drops: bool,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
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
    t!("items", count = n)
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
    pub fn new(cc: &eframe::CreationContext, start: Start, screenshot: Option<PathBuf>) -> ViceApp {
        let (tx, rx) = channel();
        let live = screenshot.is_none();
        let mut app = ViceApp {
            look: LiveLook::new(),
            s: if live { Settings::load() } else { Settings::default() },
            prefs: Prefs::new(),
            appmenu: if live { AppMenu::start() } else { AppMenu::inert() },
            icons: IconTheme::new(&rivet_look::icons::detect_system_theme()),
            files: IconTheme::for_set(&IconSet::default()),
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
            sort: list::Sort { key: Sort::Name, descending: false },
            rows: Vec::new(),
            stale: true,
            finding: false,
            find: String::new(),
            find_focus: false,
            busy: None,
            lines: Lines::new(),
            shown: None,
            chooser: Chooser::default(),
            making: None,
            past_limit: None,
            quick: None,
            drops: false,
            tx,
            rx,
        };
        if app.shot.is_some() {
            // Checks draw a made-up archive and run nothing. RIVET_THEME=light|dark picks the
            // look. RIVET_VICE_SCENE picks another state: "empty" (no archive), "compress" (the
            // question asked before making one), "busy" (extracting), "selected" (two rows
            // chosen, inside a folder), "done" (what was extracted), "find" (finding "pdf"),
            // "drop" (files dragged over the archive), "drop-empty" (over the empty window).
            // RIVET_VICE_PREFS opens Preferences on a page (general, appearance, keyboard, about),
            // and RIVET_VICE_MENUBAR=1 shows the menu bar.
            if let Ok(t) = std::env::var("RIVET_THEME") {
                app.s.look.for_shot(&t);
            }
            if let Ok(p) = std::env::var("RIVET_VICE_PREFS") {
                app.open_prefs(Page::from_name(&p));
            }
            app.s.show_menubar = std::env::var_os("RIVET_VICE_MENUBAR").is_some();
            let scene = std::env::var("RIVET_VICE_SCENE").unwrap_or_default();
            if !scene.contains("empty") {
                app.archive = Some(PathBuf::from("/home/sam/Documents/Trip.zip"));
                app.entries = demo();
                app.kinds = kinds(&app.mime, &app.entries);
                app.folder = "Trip".into();
            }
            match scene.as_str() {
                "compress" => app.making = Some(Making { sources: vec![PathBuf::from("/home/sam/Documents/Trip")], name: "Trip".into(), format: Format::TarGz }),
                "busy" => app.busy = Some((t!("work-extracting", name = "Trip.zip"), Arc::default())),
                "selected" => {
                    app.folder = "Trip/Photos".into();
                    app.selected = ["Trip/Photos/harbor.jpg", "Trip/Photos/low tide.jpg"].into_iter().map(String::from).collect();
                }
                "done" => app.say(&cc.egui_ctx, Line::done(t!("said-extracted", place = "~/Documents/Trip")), Some(PathBuf::from("/home/sam/Documents/Trip"))),
                "past-limit" => app.past_limit = Some((PathBuf::from("/home/sam/Documents"), None)),
                "find" => {
                    app.finding = true;
                    app.find = "pdf".into();
                }
                "drop" | "drop-empty" => rivet_kit::wldrop::set_preview(true),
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

    pub(crate) fn live(&self) -> bool {
        self.shot.is_none()
    }

    /// Put up the line along the bottom; one about something made gets Show in Files.
    fn say(&mut self, ctx: &egui::Context, line: Line, show: Option<PathBuf>) {
        let line = if show.is_some() && line.mark == status::Mark::Done { Line { fix: show_words().into(), ..line } } else { line };
        self.shown = show;
        self.lines.say(ctx, line);
    }

    /// An icon at `px` points: the desktop's icon theme's, else Rivet's own.
    fn icon(&mut self, ctx: &egui::Context, names: &[&str], px: f32) -> Option<egui::TextureHandle> {
        let px = (px * ctx.pixels_per_point()).round() as u32;
        self.icons.texture(ctx, names, px).or_else(|| self.files.texture(ctx, names, px))
    }

    /// An entry's icon for its type.
    fn kind_icon(&mut self, ctx: &egui::Context, i: usize, px: f32) -> Option<egui::TextureHandle> {
        let names = if self.entries[i].dir { vec!["folder".to_string(), "inode-directory".to_string()] } else { self.mime.icon_names(&self.kinds[i]) };
        let mut refs: Vec<&str> = names.iter().map(String::as_str).collect();
        refs.push("text-x-generic");
        let px = (px * ctx.pixels_per_point()).round() as u32;
        self.files.texture(ctx, &refs, px)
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
        self.lines.clear("");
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
            Ask::Archive => chooser::Ask::open(t!("picker-archive")).filter(Filter::archives()).filter(Filter::all()),
            Ask::ExtractAll | Ask::ExtractSome => chooser::Ask::folder(t!("picker-extract")),
            Ask::Folder => chooser::Ask::folder(t!("picker-folder")),
            Ask::Files => chooser::Ask::open_many(t!("picker-files")),
            Ask::Add => chooser::Ask::open_many(t!("picker-add")),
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
        self.lines.clear("");
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(job(&stop));
        });
    }

    fn extract(&mut self, into: PathBuf, only_selected: bool) {
        let some = only_selected.then(|| self.selected.iter().cloned().collect());
        self.extract_within(into, some, Limit::USUAL);
    }

    /// Extract all of the archive, or `some` of it, held to `limit`: over it, nothing is left
    /// and the person is asked whether to go on.
    fn extract_within(&mut self, into: PathBuf, some: Option<Vec<String>>, limit: Limit) {
        let Some(archive) = self.archive.clone() else { return };
        let name = self.archive_name();
        if let Some(paths) = some {
            let count = paths.len();
            self.work(t!("work-extracting-from", name = name.as_str()), move |stop| match rivet_archive::extract_some_within(&archive, &paths, &into, limit, stop) {
                Ok(_) => Msg::Said(Line::done(t!("said-extracted-some", count = count, place = tidy_path(&into))), Some(into)),
                Err(e) if e == rivet_archive::OVER_LIMIT => Msg::OverLimit(archive, into, Some(paths)),
                Err(e) => Msg::Said(trouble(t!("error-extract"), &e), None),
            });
        } else {
            self.work(t!("work-extracting", name = name.as_str()), move |stop| match rivet_archive::extract_within(&archive, &into, limit, stop, &rivet_archive::free_name) {
                Ok(made) => Msg::Said(Line::done(t!("said-extracted", place = tidy_path(&made))), Some(made)),
                Err(e) if e == rivet_archive::OVER_LIMIT => Msg::OverLimit(archive, into, None),
                Err(e) => Msg::Said(trouble(t!("error-extract"), &e), None),
            });
        }
    }

    /// The question asked when an archive unpacks to more than the limit: go on, or leave it.
    fn past_limit_window(&mut self, ctx: &egui::Context) {
        let Some((into, some)) = self.past_limit.take() else { return };
        let (title, line, yes) = rivet_archive::past_limit_question(&self.archive_name());
        match dialog::confirm(ctx, "vice-past-limit", &Question::new(&title, &yes).line(&line)) {
            Some(Answer::Yes) if self.live() => self.extract_within(into, some, Limit::NONE),
            Some(Answer::No) => {}
            _ => self.past_limit = Some((into, some)),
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
        self.work(t!("work-adding", name = name.as_str()), move |stop| match rivet_archive::add(&archive, &files, &folder, &existing, stop) {
            Ok(added) => Msg::Added(archive, t!("said-added", count = added.len(), place = place.as_str())),
            Err(e) => Msg::Said(trouble(t!("error-add"), &e), None),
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
        self.work(t!("work-making", name = name.as_str()), move |stop| match rivet_archive::compress(&m.sources, &archive, m.format, stop) {
            Ok(()) => Msg::Made(archive),
            Err(e) => Msg::Said(trouble(t!("error-make"), &e), None),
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
                            } else if let [only] = rows(&self.entries, &self.kinds, "", "", (self.sort.key, !self.sort.descending)).as_slice()
                                && self.entries[*only].dir
                            {
                                // One folder at the top holding everything: start inside it.
                                self.folder = self.entries[*only].path.clone();
                            }
                        }
                        Err(e) => {
                            self.archive = None;
                            let line = trouble(&t!("error-open", name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()), &e);
                            self.say(ctx, line, None);
                        }
                    }
                    self.stale = true;
                }
                Msg::Said(line, show) => {
                    self.busy = None;
                    self.say(ctx, line, show);
                }
                Msg::OverLimit(archive, into, some) => {
                    self.busy = None;
                    if self.archive.as_ref() == Some(&archive) {
                        self.past_limit = Some((into, some));
                    }
                }
                Msg::Made(archive) => {
                    self.busy = None;
                    self.open(archive.clone());
                    self.say(ctx, Line::done(t!("said-made", place = tidy_path(&archive))), archive.parent().map(PathBuf::from));
                }
                Msg::Added(archive, says) => {
                    self.busy = None;
                    let keep = self.keep.take();
                    self.open(archive);
                    self.keep = keep;
                    self.say(ctx, Line::done(says), None);
                }
            }
        }
        if self.busy.is_some() || self.loading {
            ctx.request_repaint_after(std::time::Duration::from_millis(120));
        }
    }

    /// Files dropped on the window, with the one drop highlight over `area` while they're held
    /// there: into the archive that is open when it can take more; otherwise an archive opens
    /// and anything else is made into a new one.
    fn drops(&mut self, ctx: &egui::Context, area: Rect) {
        let (title, hint) = if self.addable() {
            let place = if self.folder.is_empty() { self.archive_name() } else { self.folder.rsplit('/').next().unwrap_or_default().to_string() };
            (t!("drop-add", place = place), t!("drop-add-line", archive = self.archive_name()))
        } else if self.archive.is_some() && !self.loading {
            (t!("drop-open").to_string(), t!("drop-cant-add", archive = self.archive_name()))
        } else {
            (t!("drop-open").to_string(), t!("drop-open-line").to_string())
        };
        let dropped = rivet_kit::wldrop::show(ctx, area, &title, &hint);
        if !dropped.is_empty() && self.busy.is_none() && self.making.is_none() && self.past_limit.is_none() {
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

    /// The keys: Quit, Preferences, the menu bar and Keyboard Shortcuts always; the rest while
    /// no question or Preferences is up, the list's only while no text field has the keyboard.
    fn shortcuts(&mut self, ctx: &egui::Context) {
        let asking = self.making.is_some() || self.past_limit.is_some() || self.prefs.open || self.quick.is_some();
        if !asking && self.finding && ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.close_find();
            return;
        }
        let typing = ctx.egui_wants_keyboard_input();
        let hits = self.s.keys.take(ctx, |s| match s {
            Scope::Window => true,
            Scope::Browse => !typing && !asking,
            Scope::Text => false,
        });
        for cmd in hits.into_iter().filter_map(cmd_of) {
            if !asking || matches!(cmd, Cmd::Quit | Cmd::Preferences | Cmd::MenuBar | Cmd::KeyboardShortcuts) {
                self.run(ctx, cmd);
            }
        }
    }

    /// Does what a key, a menu row or Quick Actions asked.
    fn run(&mut self, ctx: &egui::Context, cmd: Cmd) {
        let has = self.archive.is_some() && !self.loading;
        match cmd {
            Cmd::Open => self.pick(Ask::Archive),
            Cmd::CompressFiles => self.pick(Ask::Files),
            Cmd::CompressFolder => self.pick(Ask::Folder),
            Cmd::AddFiles if self.addable() => self.pick(Ask::Add),
            Cmd::ExtractAll if has => self.pick(Ask::ExtractAll),
            Cmd::ExtractSelected if has && !self.selected.is_empty() => self.pick(Ask::ExtractSome),
            Cmd::ShowInFiles => {
                if let Some(a) = self.archive.clone()
                    && self.live()
                {
                    show_in_files(&a);
                }
            }
            Cmd::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Cmd::SelectAll => self.select_all(),
            Cmd::ClearSelection => self.selected.clear(),
            Cmd::Find => self.open_find(),
            Cmd::Preferences => self.open_prefs(Page::General),
            Cmd::MenuBar => self.toggle_menubar(),
            Cmd::Up if !self.finding => self.up(),
            Cmd::QuickActions => self.quick = Some(rivet_look::quick::QuickPanel::new()),
            Cmd::KeyboardShortcuts => self.open_prefs(Page::Keyboard),
            Cmd::About => self.open_prefs(Page::About),
            Cmd::AddFiles | Cmd::ExtractAll | Cmd::ExtractSelected | Cmd::Up => {}
        }
    }

    /// Quick Actions, while it's open: every action, run by its name.
    fn quick_actions(&mut self, ctx: &egui::Context) {
        let Some(mut panel) = self.quick.take() else { return };
        let on = self.s.show_menubar;
        match rivet_look::keys::quick_actions(ctx, &mut panel, &self.s.keys, &[keys::QUICK_ACTIONS.id], |a| (a.id == keys::MENU_BAR.id).then_some(on)) {
            Some(rivet_look::keys::Quick::Run(id)) => {
                if let Some(cmd) = cmd_of(id) {
                    self.run(ctx, cmd);
                }
            }
            Some(rivet_look::keys::Quick::Close) => {}
            None => self.quick = Some(panel),
        }
    }

    /// A tooltip's words, with the action's key after them when it has one.
    fn tip(&self, text: &str, a: &Action) -> String {
        self.s.keys.tip(text, a)
    }

    /// A menu row for an action, with the key it has now; true when it was chosen.
    fn item(&mut self, m: &mut Menus, ctx: &egui::Context, a: &Action, enabled: bool) {
        let Some(cmd) = BINDINGS.iter().find(|(b, _)| b.id == a.id).map(|(_, c)| *c) else { return };
        if m.action(&self.s.keys, a, enabled) {
            self.run(ctx, cmd);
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
        let hamburger = self.appmenu.placement(self.s.show_menubar) == Placement::Hamburger;
        ui.scope_builder(a11y::area(Role::Toolbar, t!("toolbar-name")), |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = toolbar::SPACING;
                let icon = self.icon(&ctx, &["go-up-symbolic", "go-up"], 16.0);
                if toolbar::icon_button(ui, icon_or(&icon, Glyph::Up), "", &self.tip(t!("tip-up"), &keys::UP), has && !self.folder.is_empty() && !self.finding, false, true, b).clicked() {
                    self.up();
                }
                ui.add_space(gap);
                let icon = self.icon(&ctx, &["document-open-symbolic", "document-open"], 16.0);
                if toolbar::icon_button(ui, icon_or(&icon, Glyph::Open), "", &self.tip(t!("tip-open"), &keys::OPEN), free, false, true, b).clicked() {
                    self.pick(Ask::Archive);
                }
                let icon = self.icon(&ctx, &["rivet-archive-new-symbolic"], 16.0);
                toolbar::icon_menu_button(ui, icon.as_ref(), t!("toolbar-new"), t!("tip-new"), free, |ui| self.new_menu(ui));
                let icon = self.icon(&ctx, &["rivet-archive-add-symbolic"], 16.0);
                let (addable, why) = match self.archive_name() {
                    _ if !has => (false, t!("tip-add-closed").to_string()),
                    _ if self.addable() => (true, t!("tip-add", place = if self.folder.is_empty() { self.archive_name() } else { self.folder.rsplit('/').next().unwrap_or_default().to_string() })),
                    name => (false, t!("tip-add-cant", kind = rivet_archive::archive_ext(&name).unwrap_or(".tar.gz"))),
                };
                if toolbar::icon_button(ui, icon_or(&icon, Glyph::Add), "", &why, addable && free, false, true, b).on_disabled_hover_text(&why).clicked() {
                    self.pick(Ask::Add);
                }
                ui.add_space(8.0);
                // The buttons on the right: find, two extracts, sort, the menu, and two gaps.
                let right_w = (if hamburger { 5.0 } else { 4.0 }) * (b.x + toolbar::SPACING) + 2.0 * gap + 14.0;
                let path_w = (ui.available_width() - right_w).max(80.0);
                let surface = toolbar::location_frame(ui.visuals(), None);
                ui.allocate_ui_with_layout(Vec2::new(path_w, 32.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    if self.finding {
                        self.find_field(ui);
                    } else {
                        surface.show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.set_min_height(24.0);
                            self.crumbs(ui);
                        });
                    }
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // Right to left: the last button first.
                    if hamburger {
                        rivet_menu::hamburger(ui, t!("menu-button"), |m| self.menus(m, &ctx));
                    }
                    let icon = self.icon(&ctx, &["view-sort-ascending-symbolic", "view-sort-ascending"], 16.0);
                    toolbar::icon_menu_button(ui, icon.as_ref(), t!("menu-sort"), t!("menu-sort"), has, |ui| self.sort_menu(ui));
                    ui.add_space(gap);
                    let icon = self.icon(&ctx, &["rivet-extract-symbolic"], 16.0);
                    if toolbar::icon_button(ui, icon.as_ref(), t!("toolbar-extract"), &self.tip(t!("tip-extract"), &keys::EXTRACT_ALL), has && free, false, true, b).clicked() {
                        self.pick(Ask::ExtractAll);
                    }
                    let icon = self.icon(&ctx, &["rivet-extract-selected-symbolic"], 16.0);
                    let tip = if n == 0 { t!("tip-some-none").to_string() } else { t!("tip-some", count = n) };
                    if toolbar::icon_button(ui, icon.as_ref(), t!("toolbar-some"), &tip, has && free && n > 0, false, true, b).on_disabled_hover_text(&tip).clicked() {
                        self.pick(Ask::ExtractSome);
                    }
                    ui.add_space(gap);
                    let icon = self.icon(&ctx, &["edit-find-symbolic", "system-search-symbolic", "edit-find"], 16.0);
                    if toolbar::icon_button(ui, icon_or(&icon, Glyph::Find), "", &self.tip(t!("tip-find"), &keys::FIND), has, self.finding, true, b).clicked() {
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

    fn new_menu(&mut self, ui: &mut egui::Ui) {
        let free = self.busy.is_none() && !self.chooser.busy();
        let ctx = ui.ctx().clone();
        self.new_items(&mut Menus::popup(ui), &ctx, free);
    }

    fn sort_menu(&mut self, ui: &mut egui::Ui) {
        self.sort_items(&mut Menus::popup(ui));
    }

    fn sort_items(&mut self, m: &mut Menus) {
        for (by, label) in [(Sort::Name, t!("sort-name")), (Sort::Size, t!("sort-size")), (Sort::Type, t!("sort-type")), (Sort::Changed, t!("sort-changed"))] {
            if m.radio(label, "", self.sort.key == by) {
                self.sort.key = by;
                self.stale = true;
            }
        }
        m.separator();
        if m.check(t!("sort-reversed"), "", self.sort.descending) {
            self.sort.descending = !self.sort.descending;
            self.stale = true;
        }
    }

    fn new_items(&mut self, m: &mut Menus, ctx: &egui::Context, free: bool) {
        self.item(m, ctx, &keys::COMPRESS_FILES, free);
        self.item(m, ctx, &keys::COMPRESS_FOLDER, free);
    }

    fn toggle_menubar(&mut self) {
        self.s.show_menubar = !self.s.show_menubar;
        if self.live() {
            self.s.save();
        }
    }

    fn select_all(&mut self) {
        self.selected = self.rows.iter().map(|i| self.entries[*i].path.clone()).collect();
    }

    /// The app's menus, written once: the menu bar, the toolbar's menu button, or the panel's
    /// App Menu.
    fn menus(&mut self, m: &mut Menus, ctx: &egui::Context) {
        let has = self.archive.is_some() && !self.loading;
        let free = self.busy.is_none() && !self.chooser.busy();
        m.menu(t!("menu-file"), |m| {
            self.item(m, ctx, &keys::OPEN, free);
            self.new_items(m, ctx, free);
            self.item(m, ctx, &keys::ADD_FILES, free && self.addable());
            m.separator();
            self.item(m, ctx, &keys::EXTRACT_ALL, has && free);
            self.item(m, ctx, &keys::EXTRACT_SELECTED, has && free && !self.selected.is_empty());
            m.separator();
            self.item(m, ctx, &keys::SHOW_IN_FILES, self.archive.is_some());
            m.separator();
            self.item(m, ctx, &keys::QUIT, true);
        });
        m.menu(t!("menu-edit"), |m| {
            self.item(m, ctx, &keys::SELECT_ALL, has);
            self.item(m, ctx, &keys::CLEAR_SELECTION, !self.selected.is_empty());
            self.item(m, ctx, &keys::FIND, has);
            m.separator();
            self.item(m, ctx, &keys::PREFERENCES, true);
        });
        m.menu(t!("menu-view"), |m| {
            m.menu(t!("menu-sort"), |m| self.sort_items(m));
            m.separator();
            if m.action_check(&self.s.keys, &keys::MENU_BAR, self.s.show_menubar) {
                self.toggle_menubar();
            }
        });
        m.menu(t!("menu-go"), |m| {
            self.item(m, ctx, &keys::UP, has && !self.folder.is_empty() && !self.finding);
        });
        m.menu(t!("menu-help"), |m| {
            self.item(m, ctx, &keys::QUICK_ACTIONS, true);
            self.item(m, ctx, &keys::KEYBOARD_SHORTCUTS, true);
            self.item(m, ctx, &keys::ABOUT, true);
        });
    }

    /// Where you are, as Rivet Files' folder buttons: the archive, then each folder down to the
    /// one shown, which is drawn selected.
    fn crumbs(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let Some(archive) = self.archive.clone() else {
            ui.add_space(6.0);
            ui.label(egui::RichText::new(t!("no-archive")).color(ui.visuals().weak_text_color()));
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
        let icon = self.icon(&ctx, &["edit-find-symbolic", "system-search-symbolic", "edit-find"], 16.0);
        let focus = std::mem::take(&mut self.find_focus);
        if SearchBox::new(&mut self.find, "vice-find", t!("find-hint")).icon(icon.as_ref()).focus(focus).show(ui).changed {
            self.selected.clear();
            self.stale = true;
        }
    }

    /// What is in the folder shown (or what was found), drawn as Rivet Files' list view.
    fn list(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let v = ui.visuals().clone();
        if self.loading {
            ui.add_space(ui.available_height() * empty::TOP);
            ui.vertical_centered(|ui| {
                rivet_look::widgets::page_spinner(ui);
                ui.add_space(8.0);
                ui.label(egui::RichText::new(t!("reading")).color(v.weak_text_color()));
            });
            return;
        }
        if self.archive.is_none() {
            self.welcome(ui);
            return;
        }
        if self.stale {
            let find = if self.finding { self.find.as_str() } else { "" };
            self.rows = rows(&self.entries, &self.kinds, &self.folder, find, (self.sort.key, !self.sort.descending));
            self.stale = false;
        }
        const ROW: f32 = list::ROW;
        const ICON: f32 = 22.0;
        let found = self.finding && !self.find.trim().is_empty();
        let full_w = ui.available_width();
        // Size, Type (or, while finding, Folder) and Date Modified share what Name's 160 points
        // leave, narrowing to 60% and then leaving out Type, Size and the date in that order.
        let files_w = ui.painter().layout_no_wrap(t!("files", count = 888), ui_font(13.0), Color32::WHITE).size().x + 20.0;
        let mut widths: [f32; 3] = [files_w.max(90.0), if found { 220.0 } else { 150.0 }, 150.0];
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
        let columns = [
            Column { title: t!("column-name"), width: name_w + 4.0, sort: Some(Sort::Name) },
            Column { title: t!("column-size"), width: size_w, sort: Some(Sort::Size) },
            if found { Column { title: t!("column-folder"), width: type_w, sort: None } } else { Column { title: t!("column-type"), width: type_w, sort: Some(Sort::Type) } },
            Column { title: t!("column-changed"), width: date_w, sort: Some(Sort::Changed) },
        ];
        if list::header(ui, &columns, &mut self.sort) {
            self.stale = true;
        }
        if self.rows.is_empty() {
            if found {
                sidebar::empty(ui, &t!("list-no-match", find = self.find.trim()), "");
            } else if self.finding {
                sidebar::empty(ui, t!("list-type-to-find"), "");
            } else {
                sidebar::empty(ui, t!("list-empty-folder"), "");
            }
            return;
        }
        let mut enter = None;
        let mut extract_row = None;
        let rows = self.rows.clone();
        let archive_name = self.archive_name();
        ui.scope_builder(a11y::area(Role::ListBox, t!("list-name")), |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show_rows(ui, ROW, rows.len(), |ui, range| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for k in range {
                    let i = rows[k];
                    let e = self.entries[i].clone();
                    let (row, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW), Sense::click());
                    let on = self.selected.contains(&e.path);
                    let (files, _) = if e.dir { inside(&self.entries, &e.path) } else { (0, 0) };
                    let size = if e.dir { t!("files", count = files) } else { fmt::size(e.size) };
                    let detail = if e.dir { t!("row-folder", files = files) } else { t!("row-file", size = size.as_str(), date = when(e.modified)) };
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
                    let ink = list::paint(ui.painter(), pill, &v, v.extreme_bg_color, on, resp.hovered(), Some(k));
                    let (fg, weak) = (ink.text, ink.weak);
                    let icon = Rect::from_min_size(Pos2::new(row.left() + 10.0, row.center().y - ICON / 2.0), Vec2::splat(ICON));
                    if let Some(t) = self.kind_icon(&ctx, i, ICON) {
                        paint_tex(ui.painter(), &t, icon, Color32::WHITE);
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
                    rivet_menu::context(&resp, |m| {
                        if e.dir && m.item(t!("menu-open"), "", true) {
                            enter = Some(e.path.clone());
                        }
                        let n = self.selected.len().max(1);
                        if m.item(&if n == 1 { t!("menu-extract").to_string() } else { t!("menu-extract-many", count = n) }, "", true) {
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

    /// No archive open: what goes here, and the way to fill it.
    fn welcome(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let icon = self.icon(&ctx, &["package-x-generic", "application-x-archive"], empty::ICON);
        let free = self.busy.is_none() && !self.chooser.busy();
        let pressed = empty::page(ui, icon.as_ref(), t!("welcome-title"), t!("welcome-line"), if free { t!("welcome-open") } else { "" });
        if pressed {
            self.pick(Ask::Archive);
        }
    }

    /// The line along the bottom: work under way, what last happened, or what is here.
    fn status_bar(&mut self, ui: &mut egui::Ui) {
        if let Some((says, stop)) = &self.busy {
            let line = Line { fix: t!("status-stop").into(), ..Line::working(says.clone()) };
            if status::panel(ui, "vice-status", &[line]).is_some() {
                stop.store(true, Ordering::Relaxed);
            }
            return;
        }
        if !self.lines.is_empty() {
            if let Some(line) = self.lines.panel(ui, "vice-status")
                && line.fix == show_words()
                && let Some(p) = self.shown.clone()
                && self.live()
            {
                show_in_files(&p);
            }
            return;
        }
        let text = self.summary();
        let v = ui.visuals().clone();
        egui::Panel::bottom("vice-status").show_separator_line(true).frame(egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin { left: 12, right: 12, top: 3, bottom: 4 })).show(ui, |ui| {
            ui.set_min_height(24.0);
            ui.centered_and_justified(|ui| {
                ui.label(egui::RichText::new(text).size(12.5 * rivet_look::fonts::scale()).color(v.weak_text_color()));
            });
        });
    }

    /// What is selected, else what is shown: files and their size.
    fn summary(&self) -> String {
        if self.archive.is_none() || self.loading {
            return String::new();
        }
        let (files, bytes) = if self.selected.is_empty() {
            self.entries.iter().filter(|e| !e.dir).fold((0usize, 0u64), |(n, s), e| (n + 1, s + e.size))
        } else {
            self.selected.iter().filter_map(|p| self.entries.iter().find(|e| e.path == *p)).fold((0, 0), |(n, s), e| {
                if e.dir {
                    let (m, t) = inside(&self.entries, &e.path);
                    (n + m, s + t)
                } else {
                    (n + 1, s + e.size)
                }
            })
        };
        if !self.selected.is_empty() {
            t!("status-selected", files = files, size = fmt::size(bytes))
        } else if self.finding && !self.find.trim().is_empty() {
            t!("status-found", count = self.rows.len())
        } else {
            t!("status-total", files = files, size = fmt::size(bytes))
        }
    }

    /// The question asked before an archive is made: its name and its kind.
    fn making_window(&mut self, ctx: &egui::Context) {
        let Some(mut m) = self.making.take() else { return };
        let what = match m.sources.as_slice() {
            [one] => one.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
            many => items(many.len()),
        };
        let line = t!("making-line-one", name = what);
        let ok = !m.name.trim().is_empty() && !m.name.contains('/') && m.format.available();
        let mut enter = false;
        let answer = dialog::confirm_with(ctx, "vice-new-archive", &Question::new(t!("making-title"), t!("making-button")).line(&line), |ui| {
            let v = ui.visuals().clone();
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 10.0);
            ui.horizontal(|ui| {
                let field = ui.add(egui::TextEdit::singleline(&mut m.name).desired_width((ui.available_width() - 70.0).max(120.0))).accessible_name(t!("making-name"));
                if ui.memory(|mem| mem.focused().is_none()) {
                    field.request_focus();
                }
                enter = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                ui.label(egui::RichText::new(m.format.ext()).color(v.weak_text_color()));
            });
            // Only the kinds whose tool is installed.
            let kinds: Vec<(Format, &str)> = Format::ALL.into_iter().filter(|f| f.available()).map(|f| (f, f.ext().trim_start_matches('.'))).collect();
            rivet_look::widgets::segmented(ui, &mut m.format, &kinds);
            ui.label(egui::RichText::new(m.format.hint()).small().color(v.weak_text_color()));
        });
        let make = ok && (enter || answer == Some(Answer::Yes));
        if make && self.live() {
            self.compress(m);
        } else if answer != Some(Answer::No) || !self.live() {
            self.making = Some(m);
        }
    }
}

/// What a key, a menu row or Quick Actions can ask for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Cmd {
    Open,
    CompressFiles,
    CompressFolder,
    AddFiles,
    ExtractAll,
    ExtractSelected,
    ShowInFiles,
    Quit,
    SelectAll,
    ClearSelection,
    Find,
    Preferences,
    MenuBar,
    Up,
    QuickActions,
    KeyboardShortcuts,
    About,
}

/// Each action and the command it runs.
const BINDINGS: &[(Action, Cmd)] = &[
    (keys::OPEN, Cmd::Open),
    (keys::COMPRESS_FILES, Cmd::CompressFiles),
    (keys::COMPRESS_FOLDER, Cmd::CompressFolder),
    (keys::ADD_FILES, Cmd::AddFiles),
    (keys::EXTRACT_ALL, Cmd::ExtractAll),
    (keys::EXTRACT_SELECTED, Cmd::ExtractSelected),
    (keys::SHOW_IN_FILES, Cmd::ShowInFiles),
    (keys::QUIT, Cmd::Quit),
    (keys::SELECT_ALL, Cmd::SelectAll),
    (keys::CLEAR_SELECTION, Cmd::ClearSelection),
    (keys::FIND, Cmd::Find),
    (keys::PREFERENCES, Cmd::Preferences),
    (keys::MENU_BAR, Cmd::MenuBar),
    (keys::UP, Cmd::Up),
    (keys::QUICK_ACTIONS, Cmd::QuickActions),
    (keys::KEYBOARD_SHORTCUTS, Cmd::KeyboardShortcuts),
    (keys::ABOUT, Cmd::About),
];

fn cmd_of(id: &str) -> Option<Cmd> {
    BINDINGS.iter().find(|(a, _)| a.id == id).map(|(_, c)| *c)
}

/// The button on a line about something made, which opens its folder.
fn show_words() -> &'static str {
    t!("show-in-files")
}

/// What went wrong, with the archive tool's own words after it, or that it was stopped.
fn trouble(what: &str, e: &str) -> Line {
    if e == "Cancelled" { Line::done(t!("said-stopped")) } else { Line::problem(what, e.trim_end_matches('.'), "") }
}

/// A toolbar button's icon from the icon theme, else Rivet's glyph for it.
fn icon_or(icon: &Option<egui::TextureHandle>, g: Glyph) -> toolbar::Icon<'_> {
    icon.as_ref().map_or(toolbar::Icon::Glyph(g), toolbar::Icon::Texture)
}

/// Open the file manager on what was made: its folder, with it selected where the file
/// manager can do that.
fn show_in_files(p: &Path) {
    let folder = if p.is_dir() { p } else { p.parent().unwrap_or(p) };
    let _ = rivet_xdg::launch::show_folder(folder);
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
        if !self.drops && self.live() {
            self.drops = true;
            rivet_kit::wldrop::start_for(frame, &ctx);
        }
        self.look.set_fonts(&ctx, "", "", "");
        self.look.set_style(self.s.look.style);
        let choice = self.s.look.choice();
        self.look.frame(&ctx, &choice, self.live());
        rivet_look::crash::show_unseen(&ctx, rivet_app::crash());
        let appmenu = self.appmenu.clone();
        appmenu.keys(&ctx);
        appmenu.frame(&ctx, |m| self.menus(m, &ctx));
        self.poll(&ctx);
        self.chooser.watch(frame);
        if let Some((ask, paths)) = self.chooser.show(&ctx) {
            self.chosen(ask, paths);
        }
        self.shortcuts(&ctx);
        let v = ctx.global_style().visuals.clone();
        let accent = self.look.accent(&choice);
        self.files.use_set(&IconSet::default(), BuiltinColors::new(accent, &v));
        if appmenu.placement(self.s.show_menubar) == Placement::Bar {
            egui::Panel::top("vice-menubar").show_separator_line(false).frame(egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin::symmetric(toolbar::SIDE_PAD, 2))).show(ui, |ui| {
                egui::MenuBar::new().ui(ui, |ui| self.menus(&mut Menus::draw(ui), &ctx));
            });
        }
        toolbar::panel("vice-toolbar", v.panel_fill).show(ui, |ui| self.toolbar(ui));
        self.status_bar(ui);
        let list = egui::Frame::NONE.fill(v.extreme_bg_color).inner_margin(egui::Margin { left: 4, right: 4, top: 6, bottom: 4 });
        let area = egui::CentralPanel::default().frame(list).show(ui, |ui| self.list(ui)).response.rect;
        self.drops(&ctx, area);
        self.making_window(&ctx);
        self.past_limit_window(&ctx);
        self.prefs_window(&ctx);
        self.quick_actions(&ctx);
        if let Some(shot) = self.shot.as_mut() {
            shot.step(&ctx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times() {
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
