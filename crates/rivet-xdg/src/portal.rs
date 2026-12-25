//! The desktop's file picker and other desktop dialogs, through the desktop portal
//! (xdg-desktop-portal): whichever picker the desktop uses opens (Rivet Files' when it's set as
//! the picker, else GTK's, KDE's…). Blocking: call it from a thread. Behind the `portal` feature,
//! so only the apps that ask for it build the D-Bus code. The apps reach the picker through
//! `rivet_look::chooser`, which runs it on a thread and falls back to a built-in one.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};

const DEST: &str = "org.freedesktop.portal.Desktop";
const PATH: &str = "/org/freedesktop/portal/desktop";

/// A kind of file the picker can show, by name endings and MIME types ("Pictures").
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Filter {
    pub name: String,
    /// Name patterns ("*.png"), matched as the picker matches them.
    pub globs: Vec<String>,
    /// MIME types, maybe with a wildcard ("image/*").
    pub mimes: Vec<String>,
}

impl Filter {
    pub fn new(name: &str) -> Self {
        Filter { name: name.to_string(), ..Default::default() }
    }

    /// Files ending in these (without the dot), in lower and upper case, since some pickers
    /// match case.
    pub fn exts(mut self, exts: &[&str]) -> Self {
        for e in exts {
            for g in [format!("*.{}", e.to_lowercase()), format!("*.{}", e.to_uppercase())] {
                if !self.globs.contains(&g) {
                    self.globs.push(g);
                }
            }
        }
        self
    }

    pub fn mimes(mut self, mimes: &[&str]) -> Self {
        self.mimes.extend(mimes.iter().map(|m| m.to_string()));
        self
    }

    /// Every file.
    pub fn all() -> Self {
        Filter { name: rivet_i18n::t!("filter-all").into(), globs: vec!["*".into()], mimes: Vec::new() }
    }

    pub fn pictures() -> Self {
        Filter::new(rivet_i18n::t!("filter-pictures")).exts(&["png", "jpg", "jpeg", "webp", "gif", "bmp", "tif", "tiff", "avif", "heic", "heif", "jxl", "svg"]).mimes(&["image/*"])
    }

    /// An archive: a zip, a tar of any kind, a 7z and the like.
    pub fn archives() -> Self {
        Filter::new(rivet_i18n::t!("filter-archives")).exts(&["zip", "jar", "7z", "rar", "tar", "tar.gz", "tgz", "tar.xz", "txz", "tar.bz2", "tbz2", "tar.zst", "tzst", "gz", "xz", "bz2", "zst", "iso", "cab", "deb", "rpm", "lz"])
    }

    /// Something to read: a PDF or a comic.
    pub fn documents() -> Self {
        Filter::new(rivet_i18n::t!("filter-documents")).exts(&["pdf", "cbz", "cbr", "cb7"]).mimes(&["application/pdf"])
    }

    /// A video or audio file, or a playlist.
    pub fn media() -> Self {
        Filter::new(rivet_i18n::t!("filter-media")).exts(&["mp4", "mkv", "webm", "mov", "avi", "m4v", "ogv", "mpg", "mpeg", "ts", "wmv", "flv", "mp3", "flac", "ogg", "opus", "m4a", "aac", "wav", "wma", "m3u", "m3u8", "pls"]).mimes(&["video/*", "audio/*", "application/vnd.apple.mpegurl"])
    }

    pub fn subtitles() -> Self {
        Filter::new(rivet_i18n::t!("filter-subtitles")).exts(&["srt", "ass", "ssa", "vtt", "sub", "sup"])
    }

    /// Calendar files (iCalendar).
    pub fn calendars() -> Self {
        Filter::new(rivet_i18n::t!("filter-calendars")).exts(&["ics", "ical", "ifb"]).mimes(&["text/calendar"])
    }

    /// Whether a file of this name is one of these, by its name patterns. A filter with none
    /// (only MIME types) lets every file through, since the type isn't known from here.
    pub fn matches(&self, name: &str) -> bool {
        if self.globs.is_empty() {
            return true;
        }
        let lower = name.to_lowercase();
        self.globs.iter().any(|g| crate::mime::glob_match(&g.to_lowercase(), &lower))
    }

    /// The portal's form: a name and its patterns, `(sa(us))`, 0 for a pattern and 1 for a type.
    fn portal(&self) -> (String, Vec<(u32, String)>) {
        let mut pats: Vec<(u32, String)> = self.globs.iter().map(|g| (0u32, g.clone())).collect();
        pats.extend(self.mimes.iter().map(|m| (1u32, m.clone())));
        (self.name.clone(), pats)
    }
}

/// What the picker is asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mode {
    /// One file to open.
    Open,
    /// Any number of files to open.
    OpenMany,
    /// A folder.
    Folder,
    /// Where to save, suggesting this name.
    Save(String),
}

/// One question for the picker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ask {
    pub mode: Mode,
    /// The picker's title, in Title Case ("Open a Picture").
    pub title: String,
    /// The kinds of file to show, the first chosen at the start. Empty: every file.
    pub filters: Vec<Filter>,
    /// The folder to start in.
    pub folder: Option<PathBuf>,
}

impl Ask {
    pub fn open(title: &str) -> Self {
        Ask { mode: Mode::Open, title: title.to_string(), filters: Vec::new(), folder: None }
    }

    pub fn open_many(title: &str) -> Self {
        Ask { mode: Mode::OpenMany, ..Ask::open(title) }
    }

    pub fn folder(title: &str) -> Self {
        Ask { mode: Mode::Folder, ..Ask::open(title) }
    }

    pub fn save(title: &str, name: &str) -> Self {
        Ask { mode: Mode::Save(name.to_string()), ..Ask::open(title) }
    }

    pub fn filter(mut self, f: Filter) -> Self {
        self.filters.push(f);
        self
    }

    /// Start in this folder, when it is one.
    pub fn in_folder(mut self, dir: Option<&Path>) -> Self {
        self.folder = dir.filter(|d| d.is_dir()).map(Path::to_path_buf);
        self
    }

    /// The options the portal is sent, besides the request's token.
    fn options(&self) -> HashMap<&'static str, Value<'static>> {
        let mut opts: HashMap<&str, Value> = HashMap::new();
        opts.insert("modal", Value::from(true));
        match &self.mode {
            Mode::Open | Mode::Save(_) => {}
            Mode::OpenMany => {
                opts.insert("multiple", Value::from(true));
            }
            Mode::Folder => {
                opts.insert("directory", Value::from(true));
            }
        }
        if let Mode::Save(name) = &self.mode {
            opts.insert("current_name", Value::from(name.replace('/', "_")));
        }
        if !self.filters.is_empty() && self.mode != Mode::Folder {
            // A typed list, `a(sa(us))`: the portal turns down a list of variants (`av`).
            opts.insert("filters", Value::from(self.filters.iter().map(Filter::portal).collect::<Vec<_>>()));
            opts.insert("current_filter", Value::from(self.filters[0].portal()));
        }
        if let Some(d) = &self.folder {
            let mut bytes = d.as_os_str().as_encoded_bytes().to_vec();
            bytes.push(0);
            opts.insert("current_folder", Value::from(bytes));
        }
        opts
    }
}

/// Ask the desktop's picker. `parent` is the window it belongs to in the portal's form
/// ("wayland:HANDLE", "x11:XID", or empty), so it opens over that window. Empty when it was
/// cancelled; an error when there is no picker to ask or it failed, so the caller can offer
/// another way.
pub fn ask(a: &Ask, parent: &str) -> Result<Vec<PathBuf>, String> {
    let conn = Connection::session().map_err(|e| format!("no session bus ({e})"))?;
    let (token, mut answers) = request(&conn)?;
    let mut opts = a.options();
    opts.insert("handle_token", Value::from(token));
    let method = if matches!(a.mode, Mode::Save(_)) { "SaveFile" } else { "OpenFile" };
    let chooser = Proxy::new(&conn, DEST, PATH, "org.freedesktop.portal.FileChooser").map_err(|e| e.to_string())?;
    let _: OwnedObjectPath = chooser.call(method, &(parent, a.title.as_str(), opts)).map_err(|e| format!("the desktop has no file picker (xdg-desktop-portal): {e}"))?;
    let msg = answers.next().ok_or("the file picker gave no answer")?;
    let (code, results): (u32, HashMap<String, OwnedValue>) = msg.body().deserialize().map_err(|e| e.to_string())?;
    answer(code, &results)
}

/// What a picker's answer means: 0 chosen, 1 cancelled, anything else failed.
fn answer(code: u32, results: &HashMap<String, OwnedValue>) -> Result<Vec<PathBuf>, String> {
    match code {
        0 => Ok(paths_of(results)),
        1 => Ok(Vec::new()),
        _ => Err("the file picker stopped without an answer".into()),
    }
}

/// The local files in an answer's `uris`.
fn paths_of(results: &HashMap<String, OwnedValue>) -> Vec<PathBuf> {
    let uris: Vec<String> = results.get("uris").and_then(|v| v.try_clone().ok()).and_then(|v| Vec::<String>::try_from(v).ok()).unwrap_or_default();
    uris.iter().filter_map(|u| file_path(u)).collect()
}

/// The path of a `file://` address, with `%20`-style escapes undone.
fn file_path(uri: &str) -> Option<PathBuf> {
    let rest = uri.strip_prefix("file://")?;
    let rest = rest.strip_prefix("localhost").unwrap_or(rest);
    rest.starts_with('/').then(|| PathBuf::from(crate::places::percent_decode(rest)))
}

/// The object a portal request answers on, known before asking so its answer can't be missed.
fn request(conn: &Connection) -> Result<(String, zbus::blocking::proxy::SignalIterator<'static>), String> {
    let sender = conn.unique_name().map(|n| n.trim_start_matches(':').replace('.', "_")).ok_or("no bus name")?;
    let token = format!("rivet_{}_{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.subsec_nanos()).unwrap_or(0));
    let handle = format!("{PATH}/request/{sender}/{token}");
    let request = Proxy::new(conn, DEST, handle, "org.freedesktop.portal.Request").map_err(|e| e.to_string())?;
    let answers = request.receive_signal("Response").map_err(|e| e.to_string())?;
    Ok((token, answers))
}

/// The file a portal answered with (`key` holds one address or a list of them).
fn answered(answers: &mut zbus::blocking::proxy::SignalIterator<'static>, key: &str) -> Result<Option<PathBuf>, String> {
    let msg = answers.next().ok_or("the desktop gave no answer")?;
    let (code, results): (u32, HashMap<String, OwnedValue>) = msg.body().deserialize().map_err(|e| e.to_string())?;
    if code != 0 {
        return Ok(None);
    }
    let value = results.get(key).and_then(|v| v.try_clone().ok());
    let uri = match value {
        Some(v) => match v.try_clone().ok().and_then(|v| Vec::<String>::try_from(v).ok()) {
            Some(list) => list.into_iter().next(),
            None => String::try_from(v).ok(),
        },
        None => None,
    };
    Ok(uri.as_deref().and_then(file_path))
}

/// Asks the desktop for a picture of the screen (xdg-desktop-portal's Screenshot), for
/// desktops where programs can't take one themselves. `Ok(None)` when it was refused.
pub fn screenshot() -> Result<Option<PathBuf>, String> {
    let conn = Connection::session().map_err(|e| format!("no session bus ({e})"))?;
    let (token, mut answers) = request(&conn)?;
    let mut opts: HashMap<&str, Value> = HashMap::new();
    opts.insert("handle_token", Value::from(token.as_str()));
    opts.insert("interactive", Value::from(false));
    let shots = Proxy::new(&conn, DEST, PATH, "org.freedesktop.portal.Screenshot").map_err(|e| e.to_string())?;
    let _: OwnedObjectPath = shots.call("Screenshot", &("", opts)).map_err(|e| format!("the desktop can't take a screenshot for an app (xdg-desktop-portal): {e}"))?;
    answered(&mut answers, "uri")
}

/// A screen or window being shared to this program (xdg-desktop-portal's ScreenCast). The
/// sharing ends when this is dropped.
pub struct Screencast {
    /// The PipeWire node the picture comes from.
    pub node: u32,
    /// Its size in pixels, when the desktop says.
    pub size: Option<(u32, u32)>,
    conn: Connection,
    session: OwnedObjectPath,
}

impl Screencast {
    /// A connection to the PipeWire that has the node, for one program to read it.
    pub fn open_remote(&self) -> Result<std::os::fd::OwnedFd, String> {
        let cast = Proxy::new(&self.conn, DEST, PATH, CAST).map_err(|e| e.to_string())?;
        let none: HashMap<&str, Value> = HashMap::new();
        let fd: zbus::zvariant::OwnedFd = cast.call("OpenPipeWireRemote", &(&self.session, none)).map_err(|e| format!("the desktop didn't open the shared screen: {e}"))?;
        Ok(fd.into())
    }
}

impl Drop for Screencast {
    fn drop(&mut self) {
        if let Ok(session) = Proxy::new(&self.conn, DEST, self.session.as_str(), "org.freedesktop.portal.Session") {
            let _: Result<(), _> = session.call("Close", &());
        }
    }
}

const CAST: &str = "org.freedesktop.portal.ScreenCast";

/// What can be shared, as ScreenCast's source types.
pub const CAST_SCREEN: u32 = 1;
pub const CAST_WINDOW: u32 = 2;

/// Whether the desktop can share its screen with a program. Blocking.
pub fn can_screencast() -> bool {
    let Ok(conn) = Connection::session() else { return false };
    Proxy::new(&conn, DEST, PATH, CAST).ok().and_then(|p| p.get_property::<u32>("version").ok()).is_some()
}

/// One ScreenCast request: `call` is handed the token to ask with, and its answer's results come
/// back. `Ok(None)` when the person said no.
fn cast_step(conn: &Connection, call: impl FnOnce(&Proxy, String) -> zbus::Result<OwnedObjectPath>) -> Result<Option<HashMap<String, OwnedValue>>, String> {
    let (token, mut answers) = request(conn)?;
    let cast = Proxy::new(conn, DEST, PATH, CAST).map_err(|e| e.to_string())?;
    call(&cast, token).map_err(|e| format!("the desktop can't share the screen with an app (xdg-desktop-portal): {e}"))?;
    let msg = answers.next().ok_or("the desktop gave no answer")?;
    let (code, results): (u32, HashMap<String, OwnedValue>) = msg.body().deserialize().map_err(|e| e.to_string())?;
    match code {
        0 => Ok(Some(results)),
        1 => Ok(None),
        _ => Err("the desktop stopped sharing the screen".into()),
    }
}

/// Ask to see a screen or a window (`types`: [CAST_SCREEN], [CAST_WINDOW] or both). The desktop
/// asks the person which, and the pointer is drawn in the picture where it can be.
/// `Ok(None)` when it was cancelled. Blocking: call it from a thread.
pub fn screencast(types: u32) -> Result<Option<Screencast>, String> {
    let conn = Connection::session().map_err(|e| format!("no session bus ({e})"))?;
    let session_token = format!("rivet_cast_{}", std::process::id());
    let Some(made) = cast_step(&conn, |cast, token| {
        let mut opts: HashMap<&str, Value> = HashMap::new();
        opts.insert("handle_token", Value::from(token));
        opts.insert("session_handle_token", Value::from(session_token.as_str()));
        cast.call("CreateSession", &(opts,))
    })?
    else {
        return Ok(None);
    };
    let handle = made.get("session_handle").and_then(|v| v.try_clone().ok()).and_then(|v| String::try_from(v).ok()).ok_or("the desktop gave no sharing session")?;
    let session = OwnedObjectPath::try_from(handle).map_err(|e| e.to_string())?;
    let cursors = Proxy::new(&conn, DEST, PATH, CAST).ok().and_then(|p| p.get_property::<u32>("AvailableCursorModes").ok()).unwrap_or(0);
    let selected = cast_step(&conn, |cast, token| {
        let mut opts: HashMap<&str, Value> = HashMap::new();
        opts.insert("handle_token", Value::from(token));
        opts.insert("types", Value::from(types));
        opts.insert("multiple", Value::from(false));
        // 2 draws the pointer into the picture.
        if cursors & 2 != 0 {
            opts.insert("cursor_mode", Value::from(2u32));
        }
        cast.call("SelectSources", &(&session, opts))
    })?;
    if selected.is_none() {
        return Ok(None);
    }
    let Some(started) = cast_step(&conn, |cast, token| {
        let mut opts: HashMap<&str, Value> = HashMap::new();
        opts.insert("handle_token", Value::from(token));
        cast.call("Start", &(&session, "", opts))
    })?
    else {
        return Ok(None);
    };
    let streams = started.get("streams").and_then(|v| v.try_clone().ok()).and_then(|v| <Vec<(u32, HashMap<String, OwnedValue>)>>::try_from(v).ok()).unwrap_or_default();
    let (node, props) = streams.into_iter().next().ok_or("the desktop shared nothing")?;
    let size = props.get("size").and_then(|v| v.try_clone().ok()).and_then(|v| <(i32, i32)>::try_from(v).ok()).filter(|(w, h)| *w > 0 && *h > 0).map(|(w, h)| (w as u32, h as u32));
    Ok(Some(Screencast { node, size, conn, session }))
}

/// Asks the desktop to let the person pick a color from the screen (xdg-desktop-portal's
/// Screenshot, PickColor): red, green and blue, 0 to 1. `Ok(None)` when it was cancelled.
pub fn pick_color() -> Result<Option<[f64; 3]>, String> {
    let conn = Connection::session().map_err(|e| format!("no session bus ({e})"))?;
    let (token, mut answers) = request(&conn)?;
    let mut opts: HashMap<&str, Value> = HashMap::new();
    opts.insert("handle_token", Value::from(token.as_str()));
    let shots = Proxy::new(&conn, DEST, PATH, "org.freedesktop.portal.Screenshot").map_err(|e| e.to_string())?;
    let _: OwnedObjectPath = shots.call("PickColor", &("", opts)).map_err(|e| format!("the desktop can't pick a color for an app (xdg-desktop-portal): {e}"))?;
    let msg = answers.next().ok_or("the desktop gave no answer")?;
    let (code, results): (u32, HashMap<String, OwnedValue>) = msg.body().deserialize().map_err(|e| e.to_string())?;
    if code != 0 {
        return Ok(None);
    }
    let color = results.get("color").and_then(|v| v.try_clone().ok()).and_then(|v| <(f64, f64, f64)>::try_from(v).ok());
    Ok(color.map(|(r, g, b)| [r, g, b]))
}

/// Whether the desktop can print for an app (xdg-desktop-portal's Print). Blocking.
pub fn can_print() -> bool {
    let Ok(conn) = Connection::session() else { return false };
    Proxy::new(&conn, DEST, PATH, "org.freedesktop.portal.Print").ok().and_then(|p| p.get_property::<u32>("version").ok()).is_some()
}

/// Print a PDF through the desktop's print dialog (xdg-desktop-portal's Print): the dialog
/// chooses the printer, the pages and the copies, then the file is printed as it is.
/// `Ok(false)` when the dialog was cancelled. Blocking: call it from a thread.
pub fn print_pdf(path: &Path, title: &str) -> Result<bool, String> {
    let file = std::fs::File::open(path).map_err(|e| format!("couldn't read {} ({e})", path.display()))?;
    let conn = Connection::session().map_err(|e| format!("no session bus ({e})"))?;
    let printer = Proxy::new(&conn, DEST, PATH, "org.freedesktop.portal.Print").map_err(|e| e.to_string())?;
    // First the dialog, which answers with a token for what was chosen in it.
    let (token, mut answers) = request(&conn)?;
    let mut opts: HashMap<&str, Value> = HashMap::new();
    opts.insert("handle_token", Value::from(token.as_str()));
    opts.insert("modal", Value::from(true));
    let none: HashMap<&str, Value> = HashMap::new();
    let _: OwnedObjectPath = printer.call("PreparePrint", &("", title, &none, &none, opts)).map_err(|_| rivet_i18n::t!("no-print-dialog").to_string())?;
    let msg = answers.next().ok_or("the print dialog gave no answer")?;
    let (code, results): (u32, HashMap<String, OwnedValue>) = msg.body().deserialize().map_err(|e| e.to_string())?;
    if code != 0 {
        return Ok(false);
    }
    let chosen = results.get("token").and_then(|v| v.try_clone().ok()).and_then(|v| u32::try_from(v).ok());
    // Then the file itself, handed over open.
    let (token, mut answers) = request(&conn)?;
    let mut opts: HashMap<&str, Value> = HashMap::new();
    opts.insert("handle_token", Value::from(token.as_str()));
    opts.insert("modal", Value::from(true));
    if let Some(t) = chosen {
        opts.insert("token", Value::from(t));
    }
    let fd = zbus::zvariant::Fd::from(&file);
    let _: OwnedObjectPath = printer.call("Print", &("", title, fd, opts)).map_err(|e| format!("the print didn't start: {e}"))?;
    let msg = answers.next().ok_or("the printer gave no answer")?;
    let (code, _): (u32, HashMap<String, OwnedValue>) = msg.body().deserialize().map_err(|e| e.to_string())?;
    Ok(code == 0)
}

/// While this is kept, the desktop doesn't dim, lock or turn off the screen for being idle
/// (xdg-desktop-portal's Inhibit). Dropping it lets the screen sleep again.
pub struct IdleInhibit {
    conn: Connection,
    handle: OwnedObjectPath,
}

impl Drop for IdleInhibit {
    fn drop(&mut self) {
        if let Ok(request) = Proxy::new(&self.conn, DEST, self.handle.as_str(), "org.freedesktop.portal.Request") {
            let _: Result<(), _> = request.call("Close", &());
        }
    }
}

/// Keep the screen awake, saying why (the desktop may show `reason`). Blocking: call it from a
/// thread. An error means the desktop has no way to be asked, and the screen sleeps as usual.
pub fn inhibit_idle(reason: &str) -> Result<IdleInhibit, String> {
    // The flag for "idle" in the Inhibit portal (1 logout, 2 user switch, 4 suspend, 8 idle).
    const IDLE: u32 = 8;
    let conn = Connection::session().map_err(|e| format!("no session bus ({e})"))?;
    let (token, _answers) = request(&conn)?;
    let mut opts: HashMap<&str, Value> = HashMap::new();
    opts.insert("handle_token", Value::from(token.as_str()));
    opts.insert("reason", Value::from(reason));
    let inhibit = Proxy::new(&conn, DEST, PATH, "org.freedesktop.portal.Inhibit").map_err(|e| e.to_string())?;
    let handle: OwnedObjectPath = inhibit.call("Inhibit", &("", IDLE, opts)).map_err(|e| format!("the desktop can't keep the screen awake for an app (xdg-desktop-portal): {e}"))?;
    Ok(IdleInhibit { conn, handle })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endings_in_both_cases_once() {
        let f = Filter::new("Pictures").exts(&["png", "PNG", "tar.gz"]);
        assert_eq!(f.globs, vec!["*.png", "*.PNG", "*.tar.gz", "*.TAR.GZ"]);
    }

    #[test]
    fn filter_in_the_portals_form() {
        let f = Filter::new("Calendars").exts(&["ics"]).mimes(&["text/calendar"]);
        let (name, pats) = f.portal();
        assert_eq!(name, "Calendars");
        assert_eq!(pats, vec![(0, "*.ics".into()), (0, "*.ICS".into()), (1, "text/calendar".into())]);
    }

    #[test]
    fn matching_names() {
        let f = Filter::archives();
        assert!(f.matches("backup.TAR.GZ"));
        assert!(f.matches("a.zip"));
        assert!(!f.matches("notes.txt"));
        assert!(Filter::all().matches("anything"));
        assert!(Filter::new("Videos").mimes(&["video/*"]).matches("clip.mkv"));
        assert!(Filter::pictures().matches("Cat.GIF"));
    }

    #[test]
    fn options_for_each_mode() {
        let dir = std::env::temp_dir();
        let open = Ask::open_many("Add Files").filter(Filter::pictures()).filter(Filter::all()).in_folder(Some(&dir)).options();
        assert_eq!(open.get("multiple"), Some(&Value::from(true)));
        assert_eq!(open.get("filters").map(|v| v.value_signature().to_string()).as_deref(), Some("a(sa(us))"));
        assert_eq!(open.get("current_filter").map(|v| v.value_signature().to_string()).as_deref(), Some("(sa(us))"));
        let mut folder = dir.as_os_str().as_encoded_bytes().to_vec();
        folder.push(0);
        assert_eq!(open.get("current_folder"), Some(&Value::from(folder)));

        let pick = Ask::folder("Extract Into").filter(Filter::all()).options();
        assert_eq!(pick.get("directory"), Some(&Value::from(true)));
        assert!(!pick.contains_key("filters"));
        assert!(!pick.contains_key("multiple"));

        let save = Ask::save("Save a Copy", "a/b.png").in_folder(Some(Path::new("/no/such/folder"))).options();
        assert_eq!(save.get("current_name"), Some(&Value::from("a_b.png")));
        assert!(!save.contains_key("current_folder"));
    }

    #[test]
    fn reading_answers() {
        let uris = vec!["file:///home/me/My%20Pictures/cat.png".to_string(), "file://localhost/tmp/x".to_string(), "https://example.com/y".to_string()];
        let mut results = HashMap::new();
        results.insert("uris".to_string(), OwnedValue::try_from(Value::from(uris)).unwrap());
        assert_eq!(answer(0, &results), Ok(vec![PathBuf::from("/home/me/My Pictures/cat.png"), PathBuf::from("/tmp/x")]));
        assert_eq!(answer(1, &HashMap::new()), Ok(Vec::new()));
        assert!(answer(2, &HashMap::new()).is_err());
        assert_eq!(answer(0, &HashMap::new()), Ok(Vec::new()));
    }
}
