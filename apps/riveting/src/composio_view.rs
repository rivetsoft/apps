//! Composio's apps in the library: with Composio added on a project API key, the library lists
//! Composio's apps, read from Composio on a thread and kept on disk
//! ([rivet_integrations::composio::Library]), each with its mark fetched only when its card is on
//! screen. An app's page connects it in the browser through Composio's connect link, and a
//! connected app is an integration of its own, with its account, its tools one switch each, and
//! Disconnect. An app Composio can't sign in to by itself waits behind Show Apps That Need Setup,
//! and its page says what it needs.
//!
//! The same screens show the apps of Rivets on a Rivet Cloud server ([Source::Server]): the data
//! then comes from the server's API ([server]), which holds the owner's key, so this window holds
//! none. Only what the server lets this device change is offered.

use std::collections::HashSet;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

use rivet_cloud_client::Server;
use rivet_integrations::composio::{self, Account, Library, SignIn, Status, Tool, Toolkit};
use rivet_kit::mem::ByteCache;
use serde_json::Value;

use super::*;

#[path = "composio_server.rs"]
pub(crate) mod server;
pub(super) use server::Overview;

/// One row of app cards in the library, in points.
const ROW: f32 = 86.0;
/// One row of an app's tools.
const TOOL_ROW: f32 = 26.0;
/// How long Connect waits for the person to finish in the browser.
const CONNECT_WAIT: Duration = Duration::from_secs(10 * 60);
/// The memory kept for app marks drawn, in bytes.
const MARKS_BUDGET: usize = 6 * 1024 * 1024;
/// Composio's dashboard, where an app's own sign-in is set up.
const DASHBOARD: &str = "https://platform.composio.dev";

/// A mark's slug and size in pixels.
type MarkKey = (String, u32);
/// Marks drawn on the thread, waiting to become textures.
type MarksBack = Arc<Mutex<Vec<(MarkKey, Option<egui::ColorImage>)>>>;
/// What the library list was filtered with: the search, the category, Show Apps That Need
/// Setup, and how many apps and integrations there were.
type ShownKey = (String, Option<String>, bool, usize, usize);
/// An app's tools as the server switched them, from a thread: the ones on, and whether only
/// those are used.
type Flags = Arc<Mutex<Option<(Vec<String>, bool)>>>;

/// How often the server's overview is read again while the page shows it.
const OVERVIEW_EVERY: Duration = Duration::from_secs(30);
/// How many times the library is asked for again while the server is still reading it.
const LIBRARY_TRIES: usize = 40;

/// A finished connect.
enum Connected {
    /// On this computer: the account it made, when one was needed, and the tools a Rivet gets.
    Here(Option<Account>, Vec<String>),
    /// On the server: the app as it added it, and its account.
    There(Box<Integration>, Option<Account>),
}

/// Where Composio's apps come from.
pub(super) enum Source {
    /// This computer's own Composio key, in the keyring.
    Own,
    /// The paired Rivet Cloud server the Rivets live on, which holds the key.
    Server(Box<Remote>),
}

/// The server's side: what it last said, and the requests under way.
pub(super) struct Remote {
    server: Server,
    /// None until it answers; Some(None) from a server without Composio's API.
    said: Option<Option<Overview>>,
    back: FromOp<Option<Overview>>,
    reading: bool,
    read_at: Option<Instant>,
    /// Each app's tools as the server has them switched (the ones on, and whether only those are
    /// used), as read with its tools, and as kept since with the window's changes.
    flags: HashMap<String, Flags>,
    switched: HashMap<String, (Vec<String>, bool)>,
    /// The window's changes, sent in order on one thread, and what went wrong sending them.
    send: Option<Sender<(String, Vec<Value>)>>,
    failed: Arc<Mutex<Vec<String>>>,
    /// The project key as the owner types it: sent once, then cleared.
    pub(super) key: String,
    pub(super) key_open: bool,
    pub(super) key_sure: bool,
    key_busy: Option<FromOp<()>>,
}

impl Remote {
    fn new(server: Server) -> Remote {
        Remote { server, said: None, back: Arc::default(), reading: false, read_at: None, flags: HashMap::new(), switched: HashMap::new(), send: None, failed: Arc::default(), key: String::new(), key_open: false, key_sure: false, key_busy: None }
    }

    /// Reads the overview on a thread.
    fn read(&mut self, ctx: &egui::Context) {
        if self.reading {
            return;
        }
        self.reading = true;
        self.read_at = Some(Instant::now());
        let (server, back, ctx) = (self.server.clone(), self.back.clone(), ctx.clone());
        std::thread::spawn(move || {
            let got = server::read_overview(&server);
            if let Ok(mut b) = back.lock() {
                *b = Some(got);
            }
            ctx.request_repaint();
        });
    }

    /// Sends changes to an app, after the ones before.
    fn change(&mut self, ctx: &egui::Context, slug: &str, bodies: Vec<Value>) {
        if self.send.is_none() {
            let (tx, rx) = std::sync::mpsc::channel::<(String, Vec<Value>)>();
            let (server, failed, ctx) = (self.server.clone(), self.failed.clone(), ctx.clone());
            std::thread::spawn(move || {
                for (slug, bodies) in rx {
                    if let Err(e) = server::change(&server, &slug, &bodies)
                        && let Ok(mut f) = failed.lock()
                    {
                        f.push(e);
                    }
                    ctx.request_repaint();
                }
            });
            self.send = Some(tx);
        }
        if let Some(tx) = &self.send {
            let _ = tx.send((slug.to_string(), bodies));
        }
    }
}

/// A connect waiting on the browser, on a thread: the account it made, when one was needed, and
/// the tools a Rivet starts with.
pub(super) struct Connecting {
    pub(super) slug: String,
    pub(super) name: String,
    cancel: Arc<AtomicBool>,
    done: FromOp<Connected>,
}

impl Connecting {
    /// One waiting on the browser, for screenshot runs.
    pub(super) fn sample(slug: &str, name: &str) -> Connecting {
        Connecting { slug: slug.into(), name: name.into(), cancel: Arc::default(), done: Arc::default() }
    }
}

/// App marks: fetched and drawn on a thread, kept as textures within [MARKS_BUDGET].
pub(super) struct Marks {
    cache: ByteCache<MarkKey, egui::TextureHandle>,
    /// Asked for and not back, or not to be had.
    asked: HashSet<MarkKey>,
    ask: Option<std::sync::mpsc::Sender<(String, String, u32)>>,
    back: MarksBack,
    /// The server marks come from, for Rivets on one: it fetched them from Composio already.
    via: Option<Server>,
}

impl Marks {
    fn new() -> Marks {
        Marks { cache: ByteCache::new(MARKS_BUDGET), asked: HashSet::new(), ask: None, back: Arc::default(), via: None }
    }

    /// The mark of `t` at `px` pixels, or None until it's fetched (or when it has none). In
    /// screenshot runs a mark comes from the library's own, drawn at once.
    fn get(&mut self, ctx: &egui::Context, t: &Toolkit, px: u32, sample: bool) -> Option<egui::TextureHandle> {
        let ready: Vec<_> = self.back.lock().map(|mut b| std::mem::take(&mut *b)).unwrap_or_default();
        for (key, image) in ready {
            if let Some(image) = image {
                let bytes = image.pixels.len() * 4;
                let tex = ctx.load_texture(format!("composio-mark-{}-{}", key.0, key.1), image, egui::TextureOptions::LINEAR);
                self.asked.remove(&key);
                self.cache.insert(key, tex, bytes);
            }
        }
        let key = (t.slug.clone(), px);
        if let Some(tex) = self.cache.get(&key) {
            return Some(tex.clone());
        }
        if !self.asked.insert(key.clone()) {
            return None;
        }
        if sample {
            let image = sample_mark(&t.slug).and_then(|svg| rivet_look::icons::render_svg(svg.as_bytes(), px));
            if let Ok(mut b) = self.back.lock() {
                b.push((key, image));
            }
            ctx.request_repaint();
            return None;
        }
        if self.ask.is_none() {
            let (tx, rx) = std::sync::mpsc::channel::<(String, String, u32)>();
            let (back, ctx, via) = (self.back.clone(), ctx.clone(), self.via.clone());
            std::thread::spawn(move || {
                let dir = rivet_xdg::places::cache_home().join("riveting/composio-marks");
                for (slug, logo, px) in rx {
                    let bytes = match &via {
                        Some(server) => server::mark(server, &slug, &dir),
                        None => composio::mark(&slug, &logo, &dir),
                    };
                    let image = bytes.ok().and_then(|b| rivet_look::icons::render_svg(&b, px));
                    if let Ok(mut b) = back.lock() {
                        b.push(((slug, px), image));
                    }
                    ctx.request_repaint();
                }
            });
            self.ask = Some(tx);
        }
        if let Some(tx) = &self.ask {
            let _ = tx.send((t.slug.clone(), t.logo.clone(), px));
        }
        None
    }
}

/// What an app's mark is drawn on: rivet-look's bright light surface, the same in both looks.
fn plate() -> Color32 {
    let [r, g, b] = theme::SURFACES_LIGHT.iter().find(|(_, name)| *name == "Bright").and_then(|(c, _)| *c).unwrap_or([0xff, 0xff, 0xff]);
    Color32::from_rgb(r, g, b)
}

/// A mark for screenshot runs: the library's own, in its brand color, for the apps it has one
/// for. GitHub's is black, as Composio's is, so the dark look shows a mark of one dark color.
fn sample_mark(slug: &str) -> Option<String> {
    let e = catalog::all().into_iter().find(|e| composio::squash(&e.id) == slug || composio::squash(&e.icon) == slug)?;
    let svg = e.mark()?;
    let color = if slug == "github" { "#181717".to_string() } else { e.color.clone() };
    Some(svg.replacen("<svg ", &format!("<svg fill=\"{color}\" "), 1))
}

/// Composio's part of the integrations page.
pub(super) struct Composio {
    /// The app list, once read from disk or Composio.
    library: Arc<Mutex<Option<Arc<Library>>>>,
    pub(super) reading: Arc<AtomicBool>,
    /// What went wrong reading it, shown above the list.
    pub(super) problem: Arc<Mutex<String>>,
    /// The person's connected accounts, for their names.
    accounts: FromOp<Vec<Account>>,
    pub(super) connecting: Option<Connecting>,
    disconnecting: Option<(String, FromOp<()>)>,
    /// Each app's tools, read when its page opens.
    tools: HashMap<String, FromOp<Vec<Tool>>>,
    pub(super) tool_query: String,
    pub(super) category: Option<String>,
    /// Apps that need the person's own setup at Composio are listed too.
    pub(super) show_all: bool,
    marks: Marks,
    sample: bool,
    /// The filtered list, by what it was filtered with.
    shown: Option<(ShownKey, Vec<usize>)>,
    pub(super) confirm: bool,
    pub(super) source: Source,
}

impl Composio {
    pub(super) fn new() -> Composio {
        Composio {
            library: Arc::default(),
            reading: Arc::default(),
            problem: Arc::default(),
            accounts: Arc::default(),
            connecting: None,
            disconnecting: None,
            tools: HashMap::new(),
            tool_query: String::new(),
            category: None,
            show_all: false,
            marks: Marks::new(),
            sample: false,
            shown: None,
            confirm: false,
            source: Source::Own,
        }
    }

    /// Composio for Rivets on `server`, through its API.
    pub(super) fn on(server: Server) -> Composio {
        let mut c = Composio::new();
        c.marks.via = Some(server.clone());
        c.source = Source::Server(Box::new(Remote::new(server)));
        c
    }

    pub(super) fn library(&self) -> Option<Arc<Library>> {
        self.library.lock().ok().and_then(|l| l.clone())
    }

    pub(super) fn remote(&self) -> Option<&Remote> {
        match &self.source {
            Source::Server(r) => Some(r),
            Source::Own => None,
        }
    }

    pub(super) fn remote_mut(&mut self) -> Option<&mut Remote> {
        match &mut self.source {
            Source::Server(r) => Some(r),
            Source::Own => None,
        }
    }

    /// The address of the server the apps come from, or None for this computer's own.
    pub(super) fn server_url(&self) -> Option<&str> {
        self.remote().map(|r| r.server.url.as_str())
    }

    /// What the server says, when the apps come from one that has Composio's API.
    pub(super) fn server_view(&self) -> Option<&Overview> {
        self.remote()?.said.as_ref()?.as_ref()
    }

    /// The apps come from the server, and it has the API. A server without it leaves the page
    /// as it is for this computer's own integrations.
    pub(super) fn on_server(&self) -> bool {
        self.server_view().is_some()
    }

    /// The server's connected app for `slug`, as the window has it.
    pub(super) fn server_app(&self, slug: &str) -> Option<Integration> {
        self.server_view()?.apps.iter().find(|i| i.entry == slug).cloned()
    }

    /// The app a Rivet's request names, when the library has it.
    pub(super) fn named(&self, name: &str) -> Option<Toolkit> {
        self.library()?.find(name).cloned()
    }
}

/// Gives the server's connected apps their tools' switches, as last read or changed.
fn switch_all(r: &mut Remote, tools: &HashMap<String, FromOp<Vec<Tool>>>) {
    let Some(Some(o)) = &mut r.said else { return };
    for (slug, (on, chosen)) in &r.switched {
        let list = tools.get(slug).and_then(|f| f.lock().ok()?.clone()?.ok()).unwrap_or_default();
        if let Some(i) = o.apps.iter_mut().find(|i| i.entry == *slug) {
            *i = server::with_tools(i, &list, on, *chosen);
        }
    }
}

/// Overwrites a typed key before it's dropped, so its bytes don't stay in memory.
fn zero(s: &mut String) {
    let mut b = std::mem::take(s).into_bytes();
    b.fill(0);
}

/// Seconds since 1970, for how old the kept list is.
fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// The words for how an app signs in, for a sentence.
fn schemes(s: &[String]) -> String {
    let words: Vec<&str> = s
        .iter()
        .map(|x| match x.as_str() {
            "API_KEY" => "an API key",
            "OAUTH2" | "OAUTH1" => "a sign-in with its own OAuth app",
            "BEARER_TOKEN" => "a token",
            "BASIC" | "BASIC_WITH_JWT" => "a username and password",
            _ => "details of its own",
        })
        .collect::<Vec<_>>();
    let mut out: Vec<&str> = Vec::new();
    for w in words {
        if !out.contains(&w) {
            out.push(w);
        }
    }
    match out.as_slice() {
        [] => "details of its own".into(),
        [one] => one.to_string(),
        [rest @ .., last] => format!("{} or {last}", rest.join(", ")),
    }
}

impl Integrations {
    /// The Composio integration with the person's own user id: where apps are connected.
    pub(super) fn composio_hub(&self) -> Option<&Integration> {
        if self.composio.on_server() {
            return None;
        }
        self.list.iter().find(|i| i.source == composio::SOURCE && !i.account.is_empty())
    }

    /// Whether Composio's apps fill the library: from the server with its key, or from this
    /// computer's own Composio.
    pub(super) fn composio_apps_on(&self) -> bool {
        match self.composio.server_view() {
            Some(o) => o.key,
            None => self.composio_hub().is_some(),
        }
    }

    /// The connected apps the page shows: the server's, or this computer's.
    pub(super) fn composio_added(&self) -> Vec<Integration> {
        match self.composio.server_view() {
            Some(o) => o.apps.clone(),
            None => self.list.iter().filter(|i| i.source == composio::APP_SOURCE).cloned().collect(),
        }
    }

    /// Takes the apps from `server` when the Rivets live on it, or from this computer, starting
    /// again when that changes.
    pub(super) fn composio_from(&mut self, server: Option<&Server>) {
        if self.composio.sample || self.composio.server_url() == server.map(|s| s.url.as_str()) {
            return;
        }
        self.composio = match server {
            Some(s) => Composio::on(s.clone()),
            None => Composio::new(),
        };
    }

    /// Takes what the server's requests brought back, and reads its overview again when it's
    /// old. Called each frame the page shows.
    pub(super) fn composio_server_poll(&mut self, ctx: &egui::Context) {
        if self.composio.sample {
            return;
        }
        let mut reread_library = false;
        let mut error = None;
        let c = &mut self.composio;
        let Source::Server(r) = &mut c.source else { return };
        if let Some(got) = r.back.lock().ok().and_then(|mut b| b.take()) {
            r.reading = false;
            match got {
                Ok(said) => {
                    let had = r.said.as_ref().and_then(|s| s.as_ref()).map(|o| o.key);
                    if let Some(o) = &said {
                        if had != Some(o.key) {
                            reread_library = true;
                        }
                        if let Ok(mut a) = c.accounts.lock() {
                            *a = Some(Ok(o.accounts.clone()));
                        }
                    }
                    r.said = Some(said);
                    switch_all(r, &c.tools);
                }
                Err(e) => {
                    if r.said.is_none() {
                        // Not known yet: the page stays as it is until the server answers.
                        r.read_at = Some(Instant::now());
                    } else if let Ok(mut p) = c.problem.lock() {
                        *p = e;
                    }
                }
            }
        }
        // An app's tools as the server switched them, once read.
        let arrived: Vec<(String, (Vec<String>, bool))> = r.flags.iter().filter_map(|(slug, f)| f.lock().ok()?.take().map(|x| (slug.clone(), x))).collect();
        if !arrived.is_empty() {
            r.switched.extend(arrived);
            switch_all(r, &c.tools);
        }
        let failed: Vec<String> = r.failed.lock().map(|mut f| std::mem::take(&mut *f)).unwrap_or_default();
        if let Some(e) = failed.into_iter().last() {
            // What the server has wins: its overview and each app's switches are read again.
            error = Some(e);
            r.read_at = None;
            r.flags.clear();
            r.switched.clear();
            c.tools.clear();
        }
        if let Some(done) = r.key_busy.as_ref().and_then(|d| d.lock().ok().and_then(|mut d| d.take())) {
            r.key_busy = None;
            match done {
                Ok(()) => {
                    r.key_open = false;
                    r.key_sure = false;
                    r.read_at = None;
                    reread_library = true;
                }
                Err(e) => error = Some(e),
            }
        }
        if !r.reading && r.read_at.is_none_or(|t| t.elapsed() > OVERVIEW_EVERY) {
            r.read(ctx);
        }
        if reread_library {
            if let Ok(mut l) = c.library.lock() {
                *l = None;
            }
            c.shown = None;
            c.tools.clear();
            if let Ok(mut p) = c.problem.lock() {
                p.clear();
            }
            if let Source::Server(r) = &mut c.source {
                r.flags.clear();
                r.switched.clear();
            }
        }
        if let Some(e) = error {
            self.error = e;
        }
    }

    /// Reads the app list from disk, and from Composio when it's missing or a day old, on a
    /// thread. `again` reads Composio's even when the kept one is new.
    pub(super) fn read_library(&mut self, ctx: &egui::Context, again: bool) {
        if let Some(o) = self.composio.server_view() {
            if o.key {
                self.read_server_library(ctx, again);
            }
            return;
        }
        let c = &mut self.composio;
        if c.sample || c.reading.load(Ordering::Relaxed) {
            return;
        }
        let Some(hub) = self.list.iter().find(|i| i.source == composio::SOURCE && !i.account.is_empty()).cloned() else { return };
        if !again && c.library().is_some_and(|l| !l.stale(now())) {
            return;
        }
        c.reading.store(true, Ordering::Relaxed);
        let (library, reading, problem, accounts, ctx) = (c.library.clone(), c.reading.clone(), c.problem.clone(), c.accounts.clone(), ctx.clone());
        std::thread::spawn(move || {
            let path = Library::path();
            let kept = Library::read(&path);
            if let (Some(k), Ok(mut l)) = (&kept, library.lock()) {
                *l = Some(Arc::new(k.clone()));
            }
            ctx.request_repaint();
            match Keyring.get(&hub.id).ok_or_else(|| "Composio has no API key saved. Add it on Composio's page.".to_string()) {
                Ok(key) => {
                    let client = composio::Client::new(&key);
                    if again || kept.as_ref().is_none_or(|k| k.stale(now())) {
                        match Library::fetch(&client, now()) {
                            Ok(fresh) => {
                                let _ = fresh.write(&path);
                                if let Ok(mut l) = library.lock() {
                                    *l = Some(Arc::new(fresh));
                                }
                                if let Ok(mut p) = problem.lock() {
                                    p.clear();
                                }
                            }
                            Err(e) => {
                                if let Ok(mut p) = problem.lock() {
                                    *p = if kept.is_some() { format!("Showing the apps as last read. {e}") } else { e };
                                }
                            }
                        }
                    }
                    let found = client.accounts(&hub.account);
                    if let Ok(mut a) = accounts.lock() {
                        *a = Some(found);
                    }
                }
                Err(e) => {
                    if let Ok(mut p) = problem.lock() {
                        *p = e;
                    }
                }
            }
            reading.store(false, Ordering::Relaxed);
            ctx.request_repaint();
        });
    }

    /// The server's library on a thread, every app of it, asked for again while the server is
    /// still reading it from Composio. The connected apps, which its list leaves out, are added
    /// from the overview.
    fn read_server_library(&mut self, ctx: &egui::Context, again: bool) {
        let c = &mut self.composio;
        if c.sample || c.reading.load(Ordering::Relaxed) || (!again && c.library().is_some()) {
            return;
        }
        let Some(r) = c.remote() else { return };
        let (server, items) = (r.server.clone(), c.server_view().map(|o| o.items.clone()).unwrap_or_default());
        c.reading.store(true, Ordering::Relaxed);
        let (library, reading, problem, ctx) = (c.library.clone(), c.reading.clone(), c.problem.clone(), ctx.clone());
        std::thread::spawn(move || {
            let mut tries = 0;
            let got = loop {
                match server::read_library(&server) {
                    Ok((_, true)) if tries < LIBRARY_TRIES => {
                        tries += 1;
                        std::thread::sleep(Duration::from_secs(3));
                    }
                    Ok((_, true)) => break Err("Your Rivet Cloud server hasn't read Composio's apps yet. Try again in a minute.".to_string()),
                    Ok((apps, false)) => break Ok(apps),
                    Err(e) => break Err(e),
                }
            };
            match got {
                Ok(mut apps) => {
                    apps.extend(items);
                    if let Ok(mut l) = library.lock() {
                        *l = Some(Arc::new(server::library_of(apps)));
                    }
                }
                Err(e) => {
                    if let Ok(mut p) = problem.lock() {
                        *p = e;
                    }
                }
            }
            reading.store(false, Ordering::Relaxed);
            ctx.request_repaint();
        });
    }

    /// Reads an app's tools on a thread, once per page visit.
    fn read_tools(&mut self, ctx: &egui::Context, slug: &str) {
        if self.composio.tools.contains_key(slug) || self.composio.sample {
            return;
        }
        let found: FromOp<Vec<Tool>> = Arc::default();
        self.composio.tools.insert(slug.to_string(), found.clone());
        if let Some(r) = self.composio.remote_mut() {
            let flags: Flags = Arc::default();
            r.flags.insert(slug.to_string(), flags.clone());
            let (server, slug, ctx) = (r.server.clone(), slug.to_string(), ctx.clone());
            std::thread::spawn(move || {
                // The tools first: their switches are worked out against them.
                let (tools, switched) = match server::read_tools(&server, &slug) {
                    Ok((t, on, chosen)) => (Ok(t), Some((on, chosen))),
                    Err(e) => (Err(e), None),
                };
                if let Ok(mut f) = found.lock() {
                    *f = Some(tools);
                }
                if let (Some(s), Ok(mut f)) = (switched, flags.lock()) {
                    *f = Some(s);
                }
                ctx.request_repaint();
            });
            return;
        }
        let Some(hub) = self.composio_hub().cloned() else { return };
        let (slug, ctx) = (slug.to_string(), ctx.clone());
        std::thread::spawn(move || {
            let got = Keyring.get(&hub.id).ok_or_else(|| "Composio has no API key saved.".to_string()).and_then(|k| composio::Client::new(&k).tools(&slug));
            if let Ok(mut f) = found.lock() {
                *f = Some(got);
            }
            ctx.request_repaint();
        });
    }

    /// Starts connecting an app: a connect link opened in the browser, then waiting for the
    /// account to be connected, on a thread. An app that needs no account is added at once.
    pub(super) fn connect(&mut self, ctx: &egui::Context, t: &Toolkit) {
        self.error.clear();
        if let Some(r) = self.composio.remote().filter(|_| self.composio.on_server()) {
            let (cancel, done): (Arc<AtomicBool>, FromOp<Connected>) = (Arc::default(), Arc::default());
            let (c, d, ctx, server, slug, name) = (cancel.clone(), done.clone(), ctx.clone(), r.server.clone(), t.slug.clone(), t.name.clone());
            if !self.composio.sample {
                std::thread::spawn(move || {
                    let open = |url: &str| {
                        let _ = rivet_xdg::launch::open_url(url);
                    };
                    let got = server::connect(&server, &slug, &name, &c, &open).map(|(i, a)| Connected::There(Box::new(i), a));
                    if let Ok(mut x) = d.lock() {
                        *x = Some(got);
                    }
                    ctx.request_repaint();
                });
            }
            self.composio.connecting = Some(Connecting { slug: t.slug.clone(), name: t.name.clone(), cancel, done });
            return;
        }
        let Some(hub) = self.composio_hub().cloned() else { return };
        let (cancel, done): (Arc<AtomicBool>, FromOp<Connected>) = (Arc::default(), Arc::default());
        let (c, d, ctx2, app) = (cancel.clone(), done.clone(), ctx.clone(), t.clone());
        if !self.composio.sample {
            std::thread::spawn(move || {
                let got = (|| {
                    let key = Keyring.get(&hub.id).ok_or("Composio has no API key saved. Add it on Composio's page.")?;
                    let client = composio::Client::new(&key);
                    let mut account = None;
                    if app.sign_in != SignIn::None {
                        let session = client.open(&hub.account, std::slice::from_ref(&app.slug), composio::Tools::Search)?;
                        let link = client.link(&session.id, &app.slug, None);
                        let link = match link {
                            Ok(l) => l,
                            Err(e) => {
                                let _ = client.close(&session.id);
                                return Err(e);
                            }
                        };
                        let _ = rivet_xdg::launch::open_url(&link.address);
                        let start = std::time::Instant::now();
                        let ended = loop {
                            if c.load(Ordering::Relaxed) {
                                break Err("Connecting stopped.".to_string());
                            }
                            if start.elapsed() > CONNECT_WAIT {
                                break Err(format!("{} wasn't connected in 10 minutes. Try again.", app.name));
                            }
                            std::thread::sleep(Duration::from_secs(3));
                            match client.account(&hub.account, &link.account) {
                                Ok(Some(a)) if a.connected() => break Ok(a),
                                Ok(Some(a)) if matches!(a.status, Status::Failed | Status::Expired | Status::Revoked) => break Err(format!("Composio couldn't connect {}. Try again.", app.name)),
                                _ => {}
                            }
                        };
                        let _ = client.close(&session.id);
                        account = Some(ended?);
                    }
                    let tools = if app.tools as usize > composio::MANY { composio::first_tools(&client.tools(&app.slug)?) } else { Vec::new() };
                    Ok(Connected::Here(account, tools))
                })();
                if let Ok(mut x) = d.lock() {
                    *x = Some(got);
                }
                ctx2.request_repaint();
            });
        }
        self.composio.connecting = Some(Connecting { slug: t.slug.clone(), name: t.name.clone(), cancel, done });
    }

    /// Takes a finished connect, and adds the app as an integration. Its id, when it worked.
    pub(super) fn finish_connect(&mut self) -> Option<String> {
        let got = self.composio.connecting.as_ref()?.done.lock().ok()?.take()?;
        let c = self.composio.connecting.take()?;
        let (account, tools_on) = match got {
            Ok(Connected::Here(a, t)) => (a, t),
            Ok(Connected::There(i, account)) => {
                // The server added it: the window shows it at once, and reads the rest again.
                let accounts = self.composio.accounts.clone();
                if let Some(r) = self.composio.remote_mut()
                    && let Some(Some(o)) = &mut r.said
                {
                    o.apps.retain(|x| x.entry != i.entry);
                    o.accounts.retain(|a| a.id != i.entry);
                    o.accounts.extend(account.clone());
                    o.apps.push(*i.clone());
                    if let Ok(mut all) = accounts.lock() {
                        *all = Some(Ok(o.accounts.clone()));
                    }
                    r.read_at = None;
                }
                self.composio.shown = None;
                self.page = Page::App(i.entry.clone());
                return None;
            }
            Err(e) => {
                self.error = e;
                return None;
            }
        };
        let id = record::new_id(&c.name, &self.list);
        if let Some(a) = &account
            && let Ok(mut all) = self.composio.accounts.lock()
            && let Some(Ok(list)) = all.as_mut()
        {
            list.push(a.clone());
        }
        self.list.push(Integration { id: id.clone(), name: c.name, entry: c.slug, source: composio::APP_SOURCE.into(), account: account.map(|a| a.id).unwrap_or_default(), tools_on, ..Default::default() });
        self.composio.shown = None;
        self.save();
        self.check(&id);
        Some(id)
    }

    /// Sends the window's change to a connected app on the server, and shows it at once.
    pub(super) fn composio_change(&mut self, ctx: &egui::Context, before: &Integration, after: Integration) {
        let bodies = server::changes(before, &after);
        let tools = self.composio.tools.get(&after.entry).and_then(|f| f.lock().ok()?.clone()?.ok());
        let sample = self.composio.sample;
        let Some(r) = self.composio.remote_mut() else { return };
        if let Some(t) = tools {
            let on = t.iter().filter(|t| composio::tool_on(&after, &t.slug)).map(|t| t.slug.clone()).collect();
            r.switched.insert(after.entry.clone(), (on, !after.tools_on.is_empty()));
        }
        if !bodies.is_empty() && !sample {
            r.change(ctx, &after.entry, bodies);
        }
        if let Some(Some(o)) = &mut r.said
            && let Some(slot) = o.apps.iter_mut().find(|x| x.entry == after.entry)
        {
            *slot = after;
        }
    }

    /// The account an app is connected with, when Composio has said.
    fn account_of(&self, i: &Integration) -> Option<Account> {
        self.composio.accounts.lock().ok()?.as_ref()?.as_ref().ok()?.iter().find(|a| a.id == i.account).cloned()
    }
}

/// A Composio app's tile: its mark on the window's own surface, or its letters.
fn app_tile(ui: &mut egui::Ui, marks: &mut Marks, t: &Toolkit, size: f32, sample: bool) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    paint_app_tile(ui, marks, t, rect, sample);
}

fn paint_app_tile(ui: &egui::Ui, marks: &mut Marks, t: &Toolkit, rect: egui::Rect, sample: bool) {
    let v = ui.visuals().clone();
    let mark = rect.width() * 0.62;
    let tex = marks.get(ui.ctx(), t, (mark * ui.ctx().pixels_per_point()).round() as u32, sample);
    // A mark sits on a light plate in either look, since many are one dark color; letters keep
    // the window's own surface until it loads.
    let fill = if tex.is_some() { plate() } else { v.extreme_bg_color };
    let p = ui.painter();
    if theme::retro() {
        rivet_look::ink::sticker(p, rect, &rivet_look::ink::Sticker { fill, ink: theme::retro_frame(&v), shadow: theme::retro_ink(&v), radius: theme::r_button() as f32, tilt: 0.0, lift: 2.0, line: 1.5 });
    } else {
        p.rect(rect, r_sm(), fill, Stroke::new(1.0, v.widgets.noninteractive.bg_stroke.color), egui::StrokeKind::Inside);
    }
    match tex {
        Some(tex) => theme::paint_tex(p, &tex, egui::Rect::from_center_size(rect.center(), Vec2::splat(mark)), Color32::WHITE),
        None => {
            let letters = Entry { name: t.name.clone(), ..Default::default() }.letters();
            p.text(rect.center(), egui::Align2::CENTER_CENTER, letters, egui::FontId::proportional(rect.width() * 0.38), v.text_color());
        }
    }
}

/// Whether the library shows Composio's app in place of this entry of ours.
pub(super) fn covered(e: &Entry, lib: &Library) -> bool {
    matches!(e.engine.as_str(), "mcp" | "account") && e.id != "mcp" && e.needs != "cloud" && (lib.find(&e.name).is_some() || lib.find(&e.id).is_some())
}

impl App {
    pub(super) fn app_tile(&mut self, ui: &mut egui::Ui, t: &Toolkit, size: f32) {
        let sample = self.integrations.composio.sample;
        app_tile(ui, &mut self.integrations.composio.marks, t, size, sample);
    }

    /// An app's tile, its name and its category, at the top of its page.
    pub(super) fn app_heading(&mut self, ui: &mut egui::Ui, t: &Toolkit, name: &str) {
        let weak = ui.visuals().weak_text_color();
        ui.horizontal(|ui| {
            self.app_tile(ui, t, 52.0);
            ui.vertical(|ui| {
                ui.label(RichText::new(name).size(20.0).strong());
                let cat = t.category();
                ui.label(RichText::new(if cat.is_empty() { "Through Composio".to_string() } else { format!("{cat} · through Composio") }).color(weak));
            });
        });
    }

    /// The library's Composio apps: categories, Show Apps That Need Setup, and the cards that
    /// are on screen.
    pub(super) fn composio_apps(&mut self, ui: &mut egui::Ui, lib: &Arc<Library>, query: &str) {
        let weak = ui.visuals().weak_text_color();
        // What's added already, through Composio or ours, isn't offered again. The server's list
        // leaves out its own integrations already.
        let mine = if self.integrations.composio.on_server() { self.integrations.composio_added() } else { self.integrations.list.clone() };
        let added: Vec<String> = mine.iter().flat_map(|i| [composio::squash(&i.name), if i.source == composio::APP_SOURCE { i.entry.clone() } else { String::new() }]).filter(|s| !s.is_empty()).collect();
        let c = &mut self.integrations.composio;
        let key = (query.trim().to_lowercase(), c.category.clone(), c.show_all, lib.apps.len(), added.len());
        if c.shown.as_ref().is_none_or(|(k, _)| *k != key) {
            let list = lib
                .apps
                .iter()
                .enumerate()
                .filter(|(_, t)| !added.contains(&t.slug) && !added.contains(&composio::squash(&t.name)) && (key.2 || t.ready(&lib.set_up)) && t.matches(query) && key.1.as_ref().is_none_or(|cat| t.categories.iter().any(|x| composio::category_name(x).eq_ignore_ascii_case(cat))))
                .map(|(n, _)| n)
                .collect();
            c.shown = Some((key.clone(), list));
        }
        let shown = c.shown.as_ref().map(|(_, l)| l.clone()).unwrap_or_default();
        let needing = lib.apps.iter().filter(|t| !t.ready(&lib.set_up)).count();
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Apps through Composio").size(12.0).strong().color(weak));
            ui.label(RichText::new(format!("{}", shown.len())).size(12.0).color(weak));
            if self.integrations.composio.reading.load(Ordering::Relaxed) {
                ui.spinner();
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.checkbox(&mut self.integrations.composio.show_all, "Show apps that need setup").on_hover_text(format!("{needing} apps need their sign-in set up in Composio first"));
            });
        });
        let problem = self.integrations.composio.problem.lock().map(|p| p.clone()).unwrap_or_default();
        if !problem.is_empty() {
            ui.add(egui::Label::new(RichText::new(problem).small().color(theme::status(ui.ctx()).warning)).wrap());
        }
        let in_view: Vec<&Toolkit> = lib.apps.iter().filter(|t| self.integrations.composio.show_all || t.ready(&lib.set_up)).collect();
        let cats = Library::categories(in_view);
        ui.horizontal_wrapped(|ui| {
            let c = &mut self.integrations.composio;
            if ui.selectable_label(c.category.is_none(), "All").clicked() {
                c.category = None;
            }
            for (cat, _) in cats.iter().take(8) {
                if ui.selectable_label(c.category.as_deref() == Some(cat), cat).clicked() {
                    c.category = Some(cat.clone());
                }
            }
            if cats.len() > 8 {
                let more = c.category.as_ref().filter(|x| !cats.iter().take(8).any(|(n, _)| n == *x)).cloned();
                egui::ComboBox::from_id_salt("composio-more-categories").selected_text(more.clone().unwrap_or_else(|| "More".into())).show_ui(ui, |ui| {
                    for (cat, n) in cats.iter().skip(8) {
                        if ui.selectable_label(more.as_deref() == Some(cat), format!("{cat} ({n})")).clicked() {
                            c.category = Some(cat.clone());
                        }
                    }
                });
            }
        });
        ui.add_space(6.0);
        if shown.is_empty() {
            ui.label(RichText::new(if query.trim().is_empty() { "No apps in this category." } else { "No apps match that." }).color(weak));
            return;
        }
        let per_row = if ui.available_width() >= 560.0 { 3 } else { 2 };
        let rows = shown.len().div_ceil(per_row);
        // The whole grid's space is taken at once, and only the rows on screen are drawn.
        let width = ui.available_width();
        let (all, _) = ui.allocate_exact_size(Vec2::new(width, rows as f32 * ROW), Sense::hover());
        let clip = ui.clip_rect();
        let first = (((clip.top() - all.top()) / ROW).floor().max(0.0) as usize).min(rows);
        let last = (((clip.bottom() - all.top()) / ROW).ceil().max(0.0) as usize).min(rows);
        let w = (width - 8.0 * (per_row - 1) as f32) / per_row as f32;
        let mut open = None;
        for row in first..last {
            for col in 0..per_row {
                let Some(&n) = shown.get(row * per_row + col) else { break };
                let t = &lib.apps[n];
                let card = egui::Rect::from_min_size(all.min + Vec2::new(col as f32 * (w + 8.0), row as f32 * ROW), Vec2::new(w, ROW - 8.0));
                if self.app_card(ui, card, t, t.ready(&lib.set_up)) {
                    open = Some(t.slug.clone());
                }
            }
        }
        if let Some(slug) = open {
            self.open_app(&slug);
        }
    }

    /// One app's card in `rect`. True when clicked.
    fn app_card(&mut self, ui: &mut egui::Ui, rect: egui::Rect, t: &Toolkit, ready: bool) -> bool {
        let v = ui.visuals().clone();
        let sample = self.integrations.composio.sample;
        ui.painter().rect(rect, r_md(), v.faint_bg_color, Stroke::new(1.0, v.widgets.noninteractive.bg_stroke.color), egui::StrokeKind::Inside);
        let inner = rect.shrink(10.0);
        paint_app_tile(ui, &mut self.integrations.composio.marks, t, egui::Rect::from_min_size(inner.min, Vec2::splat(34.0)), sample);
        let text = egui::Rect::from_min_max(inner.min + Vec2::new(44.0, -1.0), inner.max);
        {
            let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(text));
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.add(egui::Label::new(RichText::new(&t.name).strong().color(v.strong_text_color())).truncate());
            ui.add(egui::Label::new(RichText::new(&t.description).small().color(v.weak_text_color())).truncate());
            let (words, color) = if !ready {
                ("Needs setup in Composio".to_string(), theme::status(ui.ctx()).warning)
            } else if t.sign_in == SignIn::None {
                ("No account needed".to_string(), v.weak_text_color())
            } else {
                (t.category(), v.weak_text_color())
            };
            ui.add(egui::Label::new(RichText::new(words).small().color(color)).truncate());
        }
        let r = ui.interact(rect, ui.scope_id().with(("composio-app", &t.slug)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        if r.hovered() {
            ui.painter().rect_stroke(rect, r_md(), Stroke::new(1.0, v.selection.bg_fill), egui::StrokeKind::Inside);
        }
        r.clicked()
    }

    pub(super) fn open_app(&mut self, slug: &str) {
        if self.integrations.composio.on_server() {
            let n = &mut self.integrations;
            n.page = Page::App(slug.to_string());
            n.error.clear();
            n.composio.confirm = false;
            n.composio.tool_query.clear();
            return;
        }
        if let Some(id) = self.integrations.list.iter().find(|i| i.source == composio::APP_SOURCE && i.entry == slug).map(|i| i.id.clone()) {
            self.open_added(&id);
            return;
        }
        let n = &mut self.integrations;
        n.page = Page::App(slug.to_string());
        n.error.clear();
    }

    /// A Composio app's page before it's connected: Connect, or what it needs first.
    pub(super) fn app_page(&mut self, ui: &mut egui::Ui, slug: &str) {
        let Some(lib) = self.integrations.composio.library() else {
            self.integrations.page = Page::Library;
            return;
        };
        let Some(t) = lib.get(slug).cloned() else {
            self.integrations.page = Page::Library;
            return;
        };
        // On a server, a connected app's page is this one's address.
        let server = self.integrations.composio.server_view().map(|o| (o.can_key, o.can_change));
        if let Some(i) = self.integrations.composio.server_app(slug) {
            self.added_page(ui, &i);
            return;
        }
        if let Some(id) = self.integrations.list.iter().find(|i| i.source == composio::APP_SOURCE && i.entry == slug).map(|i| i.id.clone()) {
            self.open_added(&id);
            return;
        }
        self.back(ui);
        let weak = ui.visuals().weak_text_color();
        let sample = self.integrations.composio.sample;
        self.app_heading(ui, &t, &t.name);
        ui.add_space(8.0);
        ui.add(egui::Label::new(&t.description).wrap());
        ui.add_space(10.0);
        let accent = ui.visuals().selection.bg_fill;
        let on = theme::StatusColors::on(accent);
        if let Some(c) = self.integrations.composio.connecting.as_ref().filter(|c| c.slug == slug) {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(format!("Finish connecting {} in the browser window that opened.", c.name));
            });
            ui.add(egui::Label::new(RichText::new("Riveting waits 10 minutes. If no window opened, check your browser.").small().color(weak)).wrap());
            if ui.button("Stop").clicked() {
                c.cancel.store(true, Ordering::Relaxed);
            }
            return;
        }
        if !t.ready(&lib.set_up) {
            let how = match &t.sign_in {
                SignIn::Own(s) => schemes(s),
                _ => "details of its own".into(),
            };
            if let Some((owner, _)) = server {
                ui.add(egui::Label::new(RichText::new(format!("Composio can't sign in to {} for you yet.", t.name)).color(theme::status(ui.ctx()).warning)).wrap());
                ui.add(egui::Label::new(RichText::new(if owner { format!("{} signs in with {how}. Add it under Auth Configs in Composio's dashboard, then come back.", t.name) } else { "The server's owner sets up its sign-in in Composio first.".to_string() }).small().color(weak)).wrap());
                if owner {
                    ui.add_space(6.0);
                    if ui.button("Open Composio").on_hover_text(DASHBOARD).clicked() && !sample {
                        let _ = rivet_xdg::launch::open_url(DASHBOARD);
                    }
                }
                return;
            }
            ui.add(egui::Label::new(RichText::new(format!("Composio can't sign in to {} for you. Set up its sign-in in your Composio project first.", t.name)).color(theme::status(ui.ctx()).warning)).wrap());
            ui.add(egui::Label::new(RichText::new(format!("{} signs in with {how}. In Composio's dashboard, add it under Auth Configs.", t.name)).small().color(weak)).wrap());
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.button("Open Composio").on_hover_text(DASHBOARD).clicked() && !sample {
                    let _ = rivet_xdg::launch::open_url(DASHBOARD);
                }
                if ui.button("Check Again").on_hover_text("Read your Composio project again").clicked() {
                    let ctx = ui.ctx().clone();
                    self.integrations.read_library(&ctx, true);
                }
            });
            return;
        }
        let none = t.sign_in == SignIn::None;
        ui.add(egui::Label::new(RichText::new(if none { format!("{} needs no account. Your Rivets reach it through Composio.", t.name) } else { format!("You connect {} in your browser, on Composio's page. Composio keeps the sign-in, and no Rivet sees it.", t.name) }).color(weak)).wrap());
        if t.tools as usize > composio::MANY {
            ui.add(egui::Label::new(RichText::new(format!("It has {} tools. Rivets start with its main ones, and you can turn on more.", t.tools)).small().color(weak)).wrap());
        }
        ui.add(egui::Label::new(RichText::new("Every Rivet can use it. You can choose which ones once it's connected.").small().color(weak)).wrap());
        if !self.integrations.error.is_empty() {
            ui.add(egui::Label::new(RichText::new(&self.integrations.error).color(theme::status(ui.ctx()).danger)).wrap());
        }
        ui.add_space(8.0);
        if server.is_some_and(|(_, change)| !change) {
            ui.label(RichText::new("Your Rivet Cloud server doesn't let this computer connect apps.").color(weak));
            return;
        }
        let busy = self.integrations.composio.connecting.is_some();
        if ui.add_enabled(!busy, egui::Button::new(RichText::new(if none { "Add App" } else { "Connect" }).color(on)).fill(accent)).clicked() {
            let ctx = ui.ctx().clone();
            self.integrations.connect(&ctx, &t);
        }
        if let Some(c) = self.integrations.composio.connecting.as_ref().filter(|c| c.slug != slug) {
            ui.label(RichText::new(format!("Finish connecting {} first.", c.name)).color(weak));
        }
    }

    /// A connected app's account, on its page.
    pub(super) fn app_account(&mut self, ui: &mut egui::Ui, i: &Integration) {
        let weak = ui.visuals().weak_text_color();
        ui.add_space(14.0);
        ui.label(RichText::new("Account").size(12.0).strong().color(weak));
        if i.account.is_empty() {
            ui.label(format!("{} needs no account.", i.name));
            return;
        }
        match self.integrations.account_of(i) {
            Some(a) if a.connected() && !a.name.is_empty() => {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Connected").color(theme::status(ui.ctx()).success));
                    ui.label(format!("as {}", a.name));
                });
            }
            Some(a) if a.connected() => {
                ui.label(RichText::new("Connected").color(theme::status(ui.ctx()).success));
            }
            Some(_) => {
                ui.add(egui::Label::new(RichText::new(format!("Composio says {} needs connecting again.", i.name)).color(theme::status(ui.ctx()).warning)).wrap());
            }
            None => {
                ui.label("Connected through Composio.");
            }
        }
        ui.add(egui::Label::new(RichText::new("Composio keeps the sign-in. No Rivet sees it.").small().color(weak)).wrap());
    }

    /// A connected app's tools, a switch each, with a search for apps with many.
    pub(super) fn app_tools(&mut self, ui: &mut egui::Ui, i: &Integration, changed: &mut Option<Integration>) {
        let weak = ui.visuals().weak_text_color();
        let ctx = ui.ctx().clone();
        self.integrations.read_tools(&ctx, &i.entry);
        let found = self.integrations.composio.tools.get(&i.entry).and_then(|f| f.lock().ok().and_then(|x| x.clone()));
        let tools = match found {
            None => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Reading its tools…");
                });
                return;
            }
            Some(Err(e)) => {
                ui.add(egui::Label::new(RichText::new(e).color(theme::status(ui.ctx()).danger)).wrap());
                return;
            }
            Some(Ok(t)) => t,
        };
        let current = changed.clone().unwrap_or_else(|| i.clone());
        let on = tools.iter().filter(|t| composio::tool_on(&current, &t.slug)).count();
        let reads = tools.iter().filter(|t| t.read && composio::tool_on(&current, &t.slug)).count();
        ui.label(format!("{on} of {} tools on: {reads} read, {} change", tools.len(), on - reads));
        if !current.tools_on.is_empty() {
            ui.add(egui::Label::new(RichText::new("It has too many tools to give a Rivet all of them, so only the ones you turn on are used.").small().color(weak)).wrap());
        }
        if tools.len() > 12 {
            ui.add(egui::TextEdit::singleline(&mut self.integrations.composio.tool_query).hint_text("Search its tools").desired_width(ui.available_width().min(460.0))).accessible_name("Search its tools");
        }
        let q = self.integrations.composio.tool_query.trim().to_lowercase();
        let shown: Vec<&Tool> = tools.iter().filter(|t| q.is_empty() || t.name.to_lowercase().contains(&q) || t.slug.to_lowercase().contains(&q)).collect();
        let total = shown.len();
        let (all, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), total as f32 * TOOL_ROW), Sense::hover());
        let clip = ui.clip_rect();
        let first = (((clip.top() - all.top()) / TOOL_ROW).floor().max(0.0) as usize).min(total);
        let last = (((clip.bottom() - all.top()) / TOOL_ROW).ceil().max(0.0) as usize).min(total);
        let ask = i.changes == Changes::Ask;
        for (n, t) in shown.iter().enumerate().take(last).skip(first) {
            let rect = egui::Rect::from_min_size(all.min + Vec2::new(0.0, n as f32 * TOOL_ROW), Vec2::new(all.width(), TOOL_ROW));
            {
                let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
                let mut is_on = composio::tool_on(&current, &t.slug);
                if ui.checkbox(&mut is_on, &t.name).on_hover_text(&t.description).changed() {
                    let x = changed.get_or_insert_with(|| i.clone());
                    if x.tools_on.is_empty() {
                        x.tools_off.retain(|s| *s != t.slug);
                        if !is_on {
                            x.tools_off.push(t.slug.clone());
                        }
                    } else {
                        x.tools_on.retain(|s| *s != t.slug);
                        x.tools_off.retain(|s| *s != t.slug);
                        if is_on {
                            x.tools_on.push(t.slug.clone());
                        }
                    }
                }
                let (words, color) = if t.read {
                    ("reads", weak)
                } else if t.destructive {
                    (if ask { "deletes, asks first" } else { "deletes" }, theme::status(ui.ctx()).warning)
                } else {
                    (if ask { "changes, asks first" } else { "changes" }, weak)
                };
                ui.label(RichText::new(words).small().color(color));
            }
        }
        if total == 0 {
            ui.label(RichText::new("No tools match that.").color(weak));
        }
    }

    /// Disconnect, in place of Remove Integration for a connected app.
    pub(super) fn app_disconnect(&mut self, ui: &mut egui::Ui, i: &Integration) {
        if self.integrations.composio.server_view().is_some_and(|o| !o.can_change) {
            return;
        }
        if let Some((id, done)) = &self.integrations.composio.disconnecting
            && *id == i.id
        {
            match done.lock().ok().and_then(|mut d| d.take()) {
                None => {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(format!("Disconnecting {}…", i.name));
                    });
                    return;
                }
                Some(Ok(())) => {
                    self.integrations.composio.disconnecting = None;
                    let n = &mut self.integrations;
                    if let Some(r) = n.composio.remote_mut()
                        && let Some(Some(o)) = &mut r.said
                    {
                        o.apps.retain(|x| x.entry != i.entry);
                        o.accounts.retain(|a| a.id != i.entry);
                        r.switched.remove(&i.entry);
                        r.read_at = None;
                        n.composio.shown = None;
                        n.composio.confirm = false;
                        n.page = Page::Library;
                        return;
                    }
                    n.list.retain(|x| x.id != i.id);
                    n.composio.shown = None;
                    n.composio.confirm = false;
                    n.save();
                    n.page = Page::Library;
                    return;
                }
                Some(Err(e)) => {
                    self.integrations.composio.disconnecting = None;
                    self.integrations.error = e;
                }
            }
        }
        let what = if i.account.is_empty() { "Remove" } else { "Disconnect" };
        if self.integrations.composio.confirm {
            let text = if i.account.is_empty() { format!("Remove {}? Your Rivets lose its tools.", i.name) } else { format!("Disconnect {}? Composio forgets the connection, and your Rivets lose its tools.", i.name) };
            ui.add(egui::Label::new(text).wrap());
            ui.horizontal(|ui| {
                if rivet_look::widgets::danger_button(ui, what).clicked() {
                    let done: FromOp<()> = Arc::default();
                    let (d, ctx, x, hub) = (done.clone(), ui.ctx().clone(), i.clone(), self.integrations.composio_hub().cloned());
                    let sample = self.integrations.composio.sample;
                    let on_server = self.integrations.composio.remote().filter(|_| self.integrations.composio.on_server()).map(|r| r.server.clone());
                    std::thread::spawn(move || {
                        let got = if sample {
                            Ok(())
                        } else if let Some(server) = on_server {
                            server::disconnect(&server, &x.entry)
                        } else if x.account.is_empty() {
                            Ok(())
                        } else {
                            hub.ok_or_else(|| "Composio isn't added.".to_string()).and_then(|h| Keyring.get(&h.id).ok_or_else(|| "Composio has no API key saved.".to_string()).and_then(|k| composio::Client::new(&k).disconnect(&h.account, &x.account)))
                        };
                        if let Ok(mut z) = d.lock() {
                            *z = Some(got);
                        }
                        ctx.request_repaint();
                    });
                    self.integrations.composio.disconnecting = Some((i.id.clone(), done));
                }
                if ui.button("Keep It").clicked() {
                    self.integrations.composio.confirm = false;
                }
            });
        } else if rivet_look::widgets::danger_button(ui, &format!("{what}…")).clicked() {
            self.integrations.composio.confirm = true;
        }
    }

    /// Composio on the server the Rivets live on, above its apps in the library: the owner's key
    /// row, when this device may change the key, or what to do while the server has none.
    pub(super) fn server_composio(&mut self, ui: &mut egui::Ui, o: &Overview) {
        let weak = ui.visuals().weak_text_color();
        if !o.key {
            ui.add_space(14.0);
            ui.label(RichText::new("Apps through Composio").size(12.0).strong().color(weak));
            let text = if o.can_key {
                "Add your Composio project key, and everyone on your server can connect their own apps.".to_string()
            } else {
                let owner = if o.owner.is_empty() { "the server's owner".to_string() } else { o.owner.clone() };
                format!("Ask {owner} to add a Composio key to your Rivet Cloud server. Then you can connect apps such as Gmail and Slack here.")
            };
            ui.add(egui::Label::new(text).wrap());
            if !o.problem.is_empty() {
                ui.add(egui::Label::new(RichText::new(&o.problem).small().color(theme::status(ui.ctx()).warning)).wrap());
            }
        }
        if o.can_key {
            self.server_key_row(ui, o);
        }
    }

    /// The server's Composio project key: added once for everyone on it, replaced or removed
    /// here. It goes to the server and is never shown or kept here.
    fn server_key_row(&mut self, ui: &mut egui::Ui, o: &Overview) {
        let v = ui.visuals().clone();
        let (weak, status) = (v.weak_text_color(), theme::status(ui.ctx()));
        let accent = v.selection.bg_fill;
        let sample = self.integrations.composio.sample;
        let ctx = ui.ctx().clone();
        let Some(r) = self.integrations.composio.remote_mut() else { return };
        ui.add_space(10.0);
        egui::Frame::NONE.fill(v.faint_bg_color).stroke(Stroke::new(1.0, v.widgets.noninteractive.bg_stroke.color)).corner_radius(r_md()).inner_margin(egui::Margin::symmetric(12, 9)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 4.0;
            let busy = r.key_busy.is_some();
            if r.key_open {
                ui.label(RichText::new("Composio project key").strong().color(v.strong_text_color()));
                ui.add(egui::Label::new(RichText::new("Make it in Composio's developer dashboard, under Settings. Everyone on your server connects their apps under it.").small().color(weak)).wrap());
                let mut send = false;
                ui.horizontal(|ui| {
                    let field = ui.add(egui::TextEdit::singleline(&mut r.key).password(true).hint_text("Paste the project API key").desired_width(ui.available_width().min(460.0) - 190.0)).accessible_name("Project API key");
                    send = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    send |= ui.add_enabled(!busy && !r.key.trim().is_empty(), egui::Button::new(RichText::new("Save Key").color(theme::StatusColors::on(accent))).fill(accent)).clicked();
                    if ui.add_enabled(!busy, egui::Button::new("Cancel")).clicked() {
                        r.key_open = false;
                        zero(&mut r.key);
                    }
                });
                ui.add(egui::Label::new(RichText::new("Your server keeps it encrypted. Nobody there sees it, and no Rivet does.").small().color(weak)).wrap());
                if send && !busy && !r.key.trim().is_empty() {
                    let done: FromOp<()> = Arc::default();
                    let mut key = std::mem::take(&mut r.key);
                    let (d, server, ctx) = (done.clone(), r.server.clone(), ctx.clone());
                    std::thread::spawn(move || {
                        let got = if sample { Ok(()) } else { server::save_key(&server, &key) };
                        zero(&mut key);
                        if let Ok(mut x) = d.lock() {
                            *x = Some(got);
                        }
                        ctx.request_repaint();
                    });
                    r.key_busy = Some(done);
                }
            } else if r.key_sure {
                ui.label(RichText::new("Remove the Composio key?").strong().color(v.strong_text_color()));
                ui.add(egui::Label::new(RichText::new("Nobody on your server can use their apps until a key is added again. The apps stay connected in your Composio project.").small().color(weak)).wrap());
                ui.horizontal(|ui| {
                    if ui.add_enabled_ui(!busy, |ui| rivet_look::widgets::danger_button(ui, "Remove Key")).inner.clicked() && !busy {
                        let done: FromOp<()> = Arc::default();
                        let (d, server, ctx) = (done.clone(), r.server.clone(), ctx.clone());
                        std::thread::spawn(move || {
                            let got = if sample { Ok(()) } else { server::remove_key(&server) };
                            if let Ok(mut x) = d.lock() {
                                *x = Some(got);
                            }
                            ctx.request_repaint();
                        });
                        r.key_busy = Some(done);
                    }
                    if ui.add_enabled(!busy, egui::Button::new("Keep It")).clicked() {
                        r.key_sure = false;
                    }
                });
            } else {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Composio project key").strong().color(v.strong_text_color()));
                            if o.key {
                                ui.label(RichText::new("Saved").small().color(status.success));
                            }
                        });
                        let sub = if !o.sealing {
                            "Your server can't keep keys, because RIVET_CLOUD_SECRET_KEY isn't set there.".to_string()
                        } else if !o.key {
                            "Only you can see this. Nobody else on your server types a key.".to_string()
                        } else {
                            match o.counts {
                                Some((apps, ready)) => format!("{apps} apps, {ready} ready to connect"),
                                None => "Reading Composio's apps…".to_string(),
                            }
                        };
                        ui.add(egui::Label::new(RichText::new(sub).small().color(weak)).wrap());
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if o.key && rivet_look::widgets::danger_button(ui, "Remove…").clicked() {
                            r.key_sure = true;
                        }
                        if o.sealing {
                            let add = if o.key { egui::Button::new("Replace Key") } else { egui::Button::new(RichText::new("Add Key").color(theme::StatusColors::on(accent))).fill(accent) };
                            if ui.add(add).clicked() {
                                r.key_open = true;
                            }
                        }
                    });
                });
            }
            if busy {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(RichText::new("Asking your server…").small().color(weak));
                });
            }
        });
    }

    /// Composio's page with the person's own user id: their apps, and where to find more.
    pub(super) fn hub_apps(&mut self, ui: &mut egui::Ui) {
        let weak = ui.visuals().weak_text_color();
        ui.add_space(14.0);
        ui.label(RichText::new("Apps").size(12.0).strong().color(weak));
        let n = self.integrations.list.iter().filter(|i| i.source == composio::APP_SOURCE).count();
        ui.add(
            egui::Label::new(match n {
                0 => "No apps connected yet. Connect them from the library, each for the Rivets you choose.".to_string(),
                1 => "1 app connected. Each app is an integration of its own, for the Rivets you choose.".to_string(),
                n => format!("{n} apps connected. Each app is an integration of its own, for the Rivets you choose."),
            })
            .wrap(),
        );
        if ui.button("Browse Apps").clicked() {
            self.integrations.page = Page::Library;
        }
    }

    /// Composio's own tools, with a Connect key or from before the library: a switch for each
    /// kind, since Composio's shared server always lists them.
    pub(super) fn hub_own_tools(&mut self, ui: &mut egui::Ui, i: &Integration, changed: &mut Option<Integration>) {
        let weak = ui.visuals().weak_text_color();
        ui.add_space(14.0);
        ui.label(RichText::new("What Rivets can do through Composio").size(12.0).strong().color(weak));
        ui.add(egui::Label::new(RichText::new("They can always find an app's actions and run them. While changes ask first, each action asks you, and Allow for This Chat covers that action only.").small().color(weak)).wrap());
        let choices: [(&[&str], &str, &str); 4] = [
            (composio::CONNECTING, "Connect apps from a chat", "A Rivet gives you Composio's link for an app it needs."),
            (&[composio::PROXY], "Send requests to an app's own API", "Reading runs at once. Anything else asks you first."),
            (composio::SKILLS, "Use your Composio skills", "Steps saved in your Composio organization."),
            (composio::SANDBOX, "Run code in Composio's sandbox", "Code there can run any app's actions at once. It asks you first, and Allow for This Chat covers the same code only."),
        ];
        for (tools, label, help) in choices {
            let mut on = !tools.iter().all(|t| i.tools_off.iter().any(|o| o == t));
            if ui.checkbox(&mut on, label).changed() {
                let x = changed.get_or_insert_with(|| i.clone());
                x.tools_off.retain(|t| !tools.contains(&t.as_str()));
                if !on {
                    x.tools_off.extend(tools.iter().map(|t| t.to_string()));
                }
            }
            ui.horizontal(|ui| {
                ui.add_space(22.0);
                ui.add(egui::Label::new(RichText::new(help).small().color(weak)).wrap());
            });
        }
        if self.integrations.hub_kind == Some(composio::Kind::Project) {
            ui.add_space(14.0);
            ui.label(RichText::new("App library").size(12.0).strong().color(weak));
            ui.add(egui::Label::new("Your key is a project API key, so Composio's apps can be in the library, each connected on its own, with its own tools, for the Rivets you choose.").wrap());
            ui.add(egui::Label::new(RichText::new("Your Rivets then stop using Composio's own tools. Apps you connected before need connecting again.").small().color(weak)).wrap());
            if ui.button("Use the App Library").clicked() {
                *changed = Some(Integration { account: composio::new_user(), ..changed.clone().unwrap_or_else(|| i.clone()) });
                self.integrations.page = Page::Library;
            }
        }
    }

    /// A Rivet asking for an app Composio's library has: its card, with Connect. What the
    /// conversation is told once the person answers.
    pub(super) fn app_card_in_chat(&mut self, ui: &mut egui::Ui, name: &str, who: Option<&(String, [u8; 3])>, why: &str, t: &Toolkit, ready: bool) -> Option<String> {
        let v = ui.visuals().clone();
        let accent = v.selection.bg_fill;
        let weak = v.weak_text_color();
        let mut said = None;
        ui.add_space(12.0);
        let frame = egui::Frame::NONE.fill(rivet_look::palette::mix(v.extreme_bg_color, accent, if v.dark_mode { 0.1 } else { 0.07 })).corner_radius(r_md()).stroke(Stroke::new(1.0, accent.gamma_multiply(0.6))).inner_margin(egui::Margin::symmetric(14, 10));
        let sample = self.integrations.composio.sample;
        frame.show(ui, |ui| {
            ui.set_width(ui.available_width().min(580.0));
            ui.horizontal_top(|ui| {
                if let Some((_, color)) = who {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
                    self.faces.small(ui, r, *color);
                }
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    ui.label(RichText::new("Connect an app?").size(12.0).strong().color(accent));
                    ui.horizontal(|ui| {
                        app_tile(ui, &mut self.integrations.composio.marks, t, 30.0, sample);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.label(RichText::new(format!("{name} asks to connect {}", t.name)).strong().color(v.strong_text_color()));
                            ui.label(RichText::new("Through Composio").small().color(weak));
                        });
                    });
                    if !why.is_empty() {
                        ui.add(egui::Label::new(RichText::new(format!("\u{201c}{why}\u{201d}")).italics()).wrap());
                    }
                    let connecting = self.integrations.composio.connecting.as_ref().is_some_and(|c| c.slug == t.slug);
                    if !ready {
                        ui.add(egui::Label::new(RichText::new(format!("Composio can't sign in to {} for you. Set up its sign-in in your Composio project first.", t.name)).small().color(theme::status(ui.ctx()).warning)).wrap());
                    } else {
                        ui.add(egui::Label::new(RichText::new(format!("Every Rivet can use it. Composio keeps the sign-in, and {name} never sees it.")).small().color(weak)).wrap());
                    }
                    ui.horizontal(|ui| {
                        let on = theme::StatusColors::on(accent);
                        if ready && !connecting && ui.add_enabled(self.integrations.composio.connecting.is_none(), egui::Button::new(RichText::new(if t.sign_in == SignIn::None { "Add App" } else { "Connect" }).color(on)).fill(accent)).clicked() {
                            let ctx = ui.ctx().clone();
                            self.integrations.connect(&ctx, t);
                        }
                        if !ready && ui.button("Open Composio").clicked() && !sample {
                            let _ = rivet_xdg::launch::open_url(DASHBOARD);
                        }
                        if ui.button("Not Now").clicked() {
                            if let Some(c) = self.integrations.composio.connecting.as_ref().filter(|c| c.slug == t.slug) {
                                c.cancel.store(true, Ordering::Relaxed);
                            }
                            said = Some(format!("You chose Not Now for {}.", t.name));
                        }
                    });
                    if connecting {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(RichText::new(format!("Finish connecting {} in the browser window that opened.", t.name)).small());
                        });
                    }
                });
            });
        });
        said
    }
}

/// Sample apps for screenshot runs, with categories as Composio writes them.
pub(super) fn sample_library() -> Library {
    let app = |slug: &str, name: &str, about: &str, cats: &[&str], sign_in: SignIn, tools: u64| Toolkit { slug: slug.into(), name: name.into(), app: name.into(), description: about.into(), logo: String::new(), categories: cats.iter().map(|c| c.to_string()).collect(), sign_in, tools };
    let oauth = || SignIn::Composio(vec!["OAUTH2".into()]);
    let own = |s: &str| SignIn::Own(vec![s.into()]);
    let apps = vec![
        app("gmail", "Gmail", "Read, search, label and send mail in your Gmail account.", &["email", "productivity"], oauth(), 61),
        app("github", "GitHub", "Issues, pull requests, code and workflows in your repositories.", &["developer tools", "CRM"], oauth(), 1310),
        app("slack", "Slack", "Read channels, post messages and find threads in your workspace.", &["team chat", "productivity"], oauth(), 152),
        app("notion", "Notion", "Pages, databases and comments in your workspace.", &["productivity", "documents"], oauth(), 47),
        app("googlecalendar", "Google Calendar", "Events, calendars and free times in your Google account.", &["scheduling", "productivity"], oauth(), 46),
        app("linear", "Linear", "Issues, projects and cycles in your Linear workspace.", &["developer tools", "project management"], oauth(), 28),
        app("googledrive", "Google Drive", "Find, read and share files and folders in your Drive.", &["documents", "productivity"], oauth(), 64),
        app("hackernews", "Hacker News", "Stories, comments and users on Hacker News.", &["news"], SignIn::None, 14),
        app("figma", "Figma", "Files, comments and components in your Figma team.", &["design"], oauth(), 43),
        app("stripe", "Stripe", "Customers, payments, invoices and subscriptions.", &["payments", "finance"], oauth(), 210),
        app("sentry", "Sentry", "Issues, events and releases in your Sentry projects.", &["developer tools"], oauth(), 96),
        app("hubspot", "HubSpot", "Contacts, companies, deals and tickets in your CRM.", &["CRM", "marketing"], oauth(), 230),
        app("trello", "Trello", "Boards, lists and cards in your Trello workspaces.", &["project management"], oauth(), 120),
        app("dropbox", "Dropbox", "Files and folders in your Dropbox, and links to share them.", &["documents"], oauth(), 22),
        app("asana", "Asana", "Tasks, projects and comments in your Asana workspace.", &["project management"], oauth(), 140),
        app("weathermap", "Weather Map", "Current weather and forecasts for any place.", &["data"], SignIn::None, 6),
        app("canva", "Canva", "Designs, folders and exports in your Canva account.", &["design"], oauth(), 30),
        app("intercom", "Intercom", "Conversations, contacts and articles in your help desk.", &["customer support"], oauth(), 75),
        app("acme_crm", "Acme CRM", "Accounts, leads and notes in Acme CRM.", &["CRM"], own("API_KEY"), 18),
        app("shipfast", "Shipfast", "Orders, labels and tracking for your shipments.", &["e-commerce"], own("OAUTH2"), 24),
    ];
    Library { fetched: 0, apps, set_up: Vec::new() }
}

impl Composio {
    /// Screenshot runs: the sample library, accounts and tools, and marks drawn at once.
    pub(super) fn sample() -> Composio {
        let c = Composio { sample: true, ..Composio::new() };
        if let Ok(mut l) = c.library.lock() {
            *l = Some(Arc::new(sample_library()));
        }
        if let Ok(mut a) = c.accounts.lock() {
            *a = Some(Ok(vec![Account { id: "ca_sample_github".into(), toolkit: "github".into(), status: Status::Active, name: "sam-rivera".into(), disabled: false }]));
        }
        c
    }

    /// Screenshot runs on the sample server (RIVET_RIVETING_CLOUD=server): its library with
    /// `apps` connected, or none while it has no key. `owner` is whether this device may change
    /// the key.
    pub(super) fn sample_server(key: bool, owner: bool, apps: Vec<Integration>) -> Composio {
        let Ok(s) = Server::with_token("https://cloud.example.com", "") else { return Composio::sample() };
        let mut c = Composio::on(s);
        c.sample = true;
        let accounts = vec![Account { id: "github".into(), toolkit: "github".into(), status: Status::Active, name: "sam-rivera".into(), disabled: false }, Account { id: "gmail".into(), toolkit: "gmail".into(), status: Status::Active, name: "sam@example.org".into(), disabled: false }];
        if key && let Ok(mut l) = c.library.lock() {
            *l = Some(Arc::new(sample_library()));
        }
        if let Ok(mut a) = c.accounts.lock() {
            *a = Some(Ok(accounts.clone()));
        }
        if let Source::Server(r) = &mut c.source {
            r.said = Some(Some(Overview { key, sealing: true, problem: String::new(), owner: "Sam Rivera".into(), can_key: owner, can_change: true, counts: key.then_some((20, 18)), apps, accounts, items: Vec::new() }));
        }
        c
    }

    /// Sample tools for an app's page in screenshot runs.
    pub(super) fn sample_tools(&mut self, slug: &str) {
        let tool = |s: &str, name: &str, read: bool, destructive: bool, important: bool| Tool { slug: format!("{}_{s}", slug.to_uppercase()), name: name.into(), description: String::new(), read, destructive, important };
        let list = vec![
            tool("GET_AN_ISSUE", "Get an issue", true, false, true),
            tool("LIST_REPOSITORY_ISSUES", "List repository issues", true, false, true),
            tool("SEARCH_ISSUES_AND_PULL_REQUESTS", "Search issues and pull requests", true, false, true),
            tool("CREATE_AN_ISSUE", "Create an issue", false, false, true),
            tool("UPDATE_AN_ISSUE", "Update an issue", false, false, true),
            tool("CREATE_AN_ISSUE_COMMENT", "Comment on an issue", false, false, true),
            tool("GET_A_PULL_REQUEST", "Get a pull request", true, false, true),
            tool("LIST_PULL_REQUESTS", "List pull requests", true, false, true),
            tool("MERGE_A_PULL_REQUEST", "Merge a pull request", false, false, true),
            tool("GET_REPOSITORY_CONTENT", "Get a file's content", true, false, true),
            tool("CREATE_OR_UPDATE_FILE_CONTENTS", "Create or update a file", false, false, false),
            tool("DELETE_A_REPOSITORY", "Delete a repository", false, true, false),
            tool("LIST_WORKFLOW_RUNS", "List workflow runs", true, false, false),
            tool("STAR_A_REPOSITORY", "Star a repository", false, false, false),
        ];
        self.tools.insert(slug.to_string(), Arc::new(Mutex::new(Some(Ok(list)))));
    }
}
