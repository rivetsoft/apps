//! Documents in a process of their own. A PDF is read by PDFium, a large library given bytes
//! someone else wrote: a fault in it should end a helper, not the window, and a document built
//! to keep it busy should be given up on. So the window's [Worker](crate::worker::Worker) can
//! run the same thread of documents in a second copy of the program (`PROGRAM --doc-worker`),
//! held to a memory limit, and talk to it over its standard input and output.
//!
//! The window never trusts what comes back: every count is checked against the bytes that
//! came, a drawing is taken only for a job that was asked for, and a page number only when the
//! document has that page.

use std::collections::{HashMap, HashSet};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use rivet_i18n::t;

use crate::dark::DarkLook;
use crate::worker::{DocId, Job, Opened, Reply, Request};
use crate::{Bitmap, Info, Kind, Link, OpenError, OutlineItem, PageText, Target};

/// The argument that makes the program a helper.
pub const HELPER_ARG: &str = "--doc-worker";
/// The most memory the helper may take for its data.
const MEMORY: u64 = 3 << 30;
/// How long one page may take to draw or read before the helper is given up on. Opening is
/// left to finish (a comic book can take minutes to unpack) until the person stops it.
pub(crate) const PATIENCE: Duration = Duration::from_secs(60);
/// The biggest message taken from the helper: a page drawn 16,000 pixels square.
const MOST: u64 = 1 << 30;

// ------------------------------------------------------------------ what a task has taken

/// When the task the thread is on started, for the window to tell a busy helper from a stuck
/// one.
#[derive(Default)]
pub(crate) struct Beat(AtomicU64);

fn clock() -> u64 {
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_millis() as u64 + 1
}

impl Beat {
    pub(crate) fn busy(&self) {
        self.0.store(clock(), Ordering::Relaxed);
    }

    pub(crate) fn idle(&self) {
        self.0.store(0, Ordering::Relaxed);
    }

    /// Milliseconds the task under way has taken; 0 when there is none.
    fn taken(&self) -> u64 {
        match self.0.load(Ordering::Relaxed) {
            0 => 0,
            since => clock().saturating_sub(since),
        }
    }
}

// ------------------------------------------------------------------ the bytes between them

struct Out(Vec<u8>);

impl Out {
    fn u8(&mut self, v: u8) {
        self.0.push(v);
    }
    fn bool(&mut self, v: bool) {
        self.0.push(v as u8);
    }
    fn u32(&mut self, v: u32) {
        self.0.extend(v.to_le_bytes());
    }
    fn u64(&mut self, v: u64) {
        self.0.extend(v.to_le_bytes());
    }
    fn f32(&mut self, v: f32) {
        self.0.extend(v.to_le_bytes());
    }
    fn bytes(&mut self, v: &[u8]) {
        self.u64(v.len() as u64);
        self.0.extend(v);
    }
    fn str(&mut self, v: &str) {
        self.bytes(v.as_bytes());
    }
    fn opt_str(&mut self, v: &Option<String>) {
        self.bool(v.is_some());
        if let Some(s) = v {
            self.str(s);
        }
    }
    fn area(&mut self, a: &[f32; 4]) {
        for v in a {
            self.f32(*v);
        }
    }
}

struct In<'a>(&'a [u8]);

impl<'a> In<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (head, rest) = self.0.split_at_checked(n)?;
        self.0 = rest;
        Some(head)
    }
    fn u8(&mut self) -> Option<u8> {
        self.take(1).map(|b| b[0])
    }
    fn bool(&mut self) -> Option<bool> {
        self.u8().map(|b| b != 0)
    }
    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }
    fn u64(&mut self) -> Option<u64> {
        Some(u64::from_le_bytes(self.take(8)?.try_into().ok()?))
    }
    fn usize(&mut self) -> Option<usize> {
        usize::try_from(self.u64()?).ok()
    }
    fn f32(&mut self) -> Option<f32> {
        Some(f32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }
    /// How many things follow, each at least `each` bytes: never more than the bytes left hold.
    fn count(&mut self, each: usize) -> Option<usize> {
        let n = self.usize()?;
        (n.checked_mul(each.max(1))? <= self.0.len()).then_some(n)
    }
    fn bytes(&mut self) -> Option<&'a [u8]> {
        let n = self.count(1)?;
        self.take(n)
    }
    fn str(&mut self) -> Option<String> {
        self.bytes().map(|b| String::from_utf8_lossy(b).into_owned())
    }
    fn opt_str(&mut self) -> Option<Option<String>> {
        Some(if self.bool()? { Some(self.str()?) } else { None })
    }
    fn area(&mut self) -> Option<[f32; 4]> {
        Some([self.f32()?, self.f32()?, self.f32()?, self.f32()?])
    }
}

fn put_job(o: &mut Out, j: &Job) {
    o.u64(j.doc);
    o.u64(j.page as u64);
    o.u32(j.width);
    o.u32(j.height);
    o.bool(j.clip.is_some());
    for v in j.clip.unwrap_or_default() {
        o.u32(v);
    }
    o.bool(j.dark.is_some());
    let look = j.dark.unwrap_or(DarkLook { paper: [0; 3], ink: [0; 3] });
    o.0.extend(look.paper);
    o.0.extend(look.ink);
    o.bool(j.thumb);
}

fn get_job(i: &mut In) -> Option<Job> {
    let (doc, page, width, height) = (i.u64()?, i.usize()?, i.u32()?, i.u32()?);
    let has_clip = i.bool()?;
    let clip = [i.u32()?, i.u32()?, i.u32()?, i.u32()?];
    let has_dark = i.bool()?;
    let (paper, ink) = (i.take(3)?, i.take(3)?);
    let look = DarkLook { paper: [paper[0], paper[1], paper[2]], ink: [ink[0], ink[1], ink[2]] };
    Some(Job { doc, page, width, height, clip: has_clip.then_some(clip), dark: has_dark.then_some(look), thumb: i.bool()? })
}

/// What the window sends: a request, or a question about how the helper is doing.
pub(crate) enum ToHelper {
    Ask(Request),
    Ping,
}

/// What the helper sends: an answer, or how long its task under way has taken.
pub(crate) enum FromHelper {
    Answer(Reply),
    Pong(u64),
}

pub(crate) fn encode_to(m: &ToHelper) -> Vec<u8> {
    let mut o = Out(Vec::new());
    match m {
        ToHelper::Ask(Request::Open { doc, path, password, past_limit }) => {
            o.u8(0);
            o.u64(*doc);
            o.bytes(path.as_os_str().as_encoded_bytes());
            o.opt_str(password);
            o.bool(*past_limit);
        }
        ToHelper::Ask(Request::Close { doc }) => {
            o.u8(1);
            o.u64(*doc);
        }
        ToHelper::Ask(Request::Showing { doc, pages }) => {
            o.u8(2);
            o.u64(*doc);
            let mut pages: Vec<usize> = pages.iter().copied().collect();
            pages.sort_unstable();
            o.u64(pages.len() as u64);
            for p in pages {
                o.u64(p as u64);
            }
        }
        ToHelper::Ask(Request::Render(job)) => {
            o.u8(3);
            put_job(&mut o, job);
        }
        ToHelper::Ask(Request::Text { doc, page }) => {
            o.u8(4);
            o.u64(*doc);
            o.u64(*page as u64);
        }
        ToHelper::Ask(Request::Find { doc, query, match_case, from, serial }) => {
            o.u8(5);
            o.u64(*doc);
            o.str(query);
            o.bool(*match_case);
            o.u64(*from as u64);
            o.u64(*serial);
        }
        ToHelper::Ping => o.u8(6),
    }
    o.0
}

pub(crate) fn decode_to(bytes: &[u8]) -> Option<ToHelper> {
    let mut i = In(bytes);
    Some(match i.u8()? {
        0 => {
            let doc = i.u64()?;
            // SAFETY: these bytes are a path's own, written by encode_to in the same program.
            let path = PathBuf::from(unsafe { std::ffi::OsString::from_encoded_bytes_unchecked(i.bytes()?.to_vec()) });
            ToHelper::Ask(Request::Open { doc, path, password: i.opt_str()?, past_limit: i.bool()? })
        }
        1 => ToHelper::Ask(Request::Close { doc: i.u64()? }),
        2 => {
            let doc = i.u64()?;
            let n = i.count(8)?;
            let mut pages = HashSet::with_capacity(n);
            for _ in 0..n {
                pages.insert(i.usize()?);
            }
            ToHelper::Ask(Request::Showing { doc, pages })
        }
        3 => ToHelper::Ask(Request::Render(get_job(&mut i)?)),
        4 => ToHelper::Ask(Request::Text { doc: i.u64()?, page: i.usize()? }),
        5 => ToHelper::Ask(Request::Find { doc: i.u64()?, query: i.str()?, match_case: i.bool()?, from: i.usize()?, serial: i.u64()? }),
        6 => ToHelper::Ping,
        _ => return None,
    })
}

fn put_outline(o: &mut Out, items: &[OutlineItem]) {
    o.u64(items.len() as u64);
    for it in items {
        o.str(&it.title);
        o.bool(it.page.is_some());
        o.u64(it.page.unwrap_or(0) as u64);
        put_outline(o, &it.children);
    }
}

/// An outline no deeper than `depth` more levels: one nested without end would use up the stack.
fn get_outline(i: &mut In, depth: usize) -> Option<Vec<OutlineItem>> {
    let n = i.count(18)?;
    if n > 0 && depth == 0 {
        return None;
    }
    let mut out = Vec::with_capacity(n.min(4096));
    for _ in 0..n {
        let title = i.str()?;
        let has_page = i.bool()?;
        let page = i.usize()?;
        out.push(OutlineItem { title, page: has_page.then_some(page), children: get_outline(i, depth - 1)? });
    }
    Some(out)
}

pub(crate) fn encode_from(m: &FromHelper) -> Vec<u8> {
    let mut o = Out(Vec::new());
    match m {
        FromHelper::Answer(Reply::Opened { doc, result }) => {
            o.u8(0);
            o.u64(*doc);
            match result {
                Ok(opened) => {
                    o.u8(0);
                    o.u8(match opened.kind {
                        Kind::Pdf => 0,
                        Kind::Comic => 1,
                        Kind::Picture => 2,
                    });
                    o.u64(opened.sizes.len() as u64);
                    for s in &opened.sizes {
                        o.f32(s[0]);
                        o.f32(s[1]);
                    }
                    put_outline(&mut o, &opened.outline);
                    for s in [&opened.info.title, &opened.info.author, &opened.info.subject, &opened.info.producer, &opened.info.version] {
                        o.opt_str(s);
                    }
                }
                Err(OpenError::NeedsPassword { wrong }) => {
                    o.u8(1);
                    o.bool(*wrong);
                }
                Err(OpenError::NoPdfium(why)) => {
                    o.u8(2);
                    o.str(why);
                }
                Err(OpenError::TooBig) => o.u8(3),
                Err(OpenError::Failed(why)) => {
                    o.u8(4);
                    o.str(why);
                }
            }
        }
        FromHelper::Answer(Reply::Rendered { job, bitmap }) => {
            o.u8(1);
            put_job(&mut o, job);
            match bitmap {
                Ok(b) => {
                    o.u8(0);
                    o.u32(b.width);
                    o.u32(b.height);
                    o.bytes(&b.rgba);
                }
                Err(why) => {
                    o.u8(1);
                    o.str(why);
                }
            }
        }
        FromHelper::Answer(Reply::Text { doc, page, text, links }) => {
            o.u8(2);
            o.u64(*doc);
            o.u64(*page as u64);
            o.bool(text.is_some());
            if let Some(t) = text {
                o.u64(t.chars.len() as u64);
                for c in &t.chars {
                    o.u32(*c as u32);
                }
                o.u64(t.boxes.len() as u64);
                for b in &t.boxes {
                    o.area(b);
                }
            }
            o.u64(links.len() as u64);
            for l in links {
                o.area(&l.area);
                match &l.to {
                    Target::Page(p, y) => {
                        o.u8(0);
                        o.u64(*p as u64);
                        o.bool(y.is_some());
                        o.f32(y.unwrap_or(0.0));
                    }
                    Target::Url(u) => {
                        o.u8(1);
                        o.str(u);
                    }
                }
            }
        }
        FromHelper::Answer(Reply::Found { doc, serial, page, hits, searched, done }) => {
            o.u8(3);
            o.u64(*doc);
            o.u64(*serial);
            o.u64(*page as u64);
            o.u64(hits.len() as u64);
            for hit in hits {
                o.u64(hit.len() as u64);
                for a in hit {
                    o.area(a);
                }
            }
            o.u64(*searched as u64);
            o.bool(*done);
        }
        // Made by the window, never sent to it.
        FromHelper::Answer(Reply::Lost { doc, .. }) => {
            o.u8(5);
            o.u64(*doc);
        }
        FromHelper::Pong(taken) => {
            o.u8(4);
            o.u64(*taken);
        }
    }
    o.0
}

pub(crate) fn decode_from(bytes: &[u8]) -> Option<FromHelper> {
    let mut i = In(bytes);
    Some(match i.u8()? {
        0 => {
            let doc = i.u64()?;
            let result = match i.u8()? {
                0 => {
                    let kind = match i.u8()? {
                        0 => Kind::Pdf,
                        1 => Kind::Comic,
                        2 => Kind::Picture,
                        _ => return None,
                    };
                    let n = i.count(8)?;
                    let mut sizes = Vec::with_capacity(n);
                    for _ in 0..n {
                        let (w, h) = (i.f32()?, i.f32()?);
                        // A page is a size a window can lay out: a number, above nothing.
                        let sane = |v: f32| if v.is_finite() && v >= 1.0 { v.min(1.0e6) } else { 1.0 };
                        sizes.push([sane(w), sane(h)]);
                    }
                    let pages = sizes.len();
                    let mut outline = get_outline(&mut i, 64)?;
                    fn keep_to(items: &mut [OutlineItem], pages: usize) {
                        for it in items {
                            it.page = it.page.filter(|p| *p < pages);
                            keep_to(&mut it.children, pages);
                        }
                    }
                    keep_to(&mut outline, pages);
                    let info = Info { title: i.opt_str()?, author: i.opt_str()?, subject: i.opt_str()?, producer: i.opt_str()?, version: i.opt_str()? };
                    Ok(Opened { kind, sizes, outline, info })
                }
                1 => Err(OpenError::NeedsPassword { wrong: i.bool()? }),
                2 => Err(OpenError::NoPdfium(i.str()?)),
                3 => Err(OpenError::TooBig),
                4 => Err(OpenError::Failed(i.str()?)),
                _ => return None,
            };
            FromHelper::Answer(Reply::Opened { doc, result })
        }
        1 => {
            let job = get_job(&mut i)?;
            let bitmap = match i.u8()? {
                0 => {
                    let (width, height) = (i.u32()?, i.u32()?);
                    let rgba = i.bytes()?;
                    // The pixels it says it drew are the pixels that came.
                    if (width as u64).checked_mul(height as u64)?.checked_mul(4)? != rgba.len() as u64 || width == 0 || height == 0 {
                        return None;
                    }
                    Ok(Bitmap { width, height, rgba: rgba.to_vec() })
                }
                1 => Err(i.str()?),
                _ => return None,
            };
            FromHelper::Answer(Reply::Rendered { job, bitmap })
        }
        2 => {
            let (doc, page) = (i.u64()?, i.usize()?);
            let text = if i.bool()? {
                let n = i.count(4)?;
                let mut chars = Vec::with_capacity(n);
                for _ in 0..n {
                    chars.push(char::from_u32(i.u32()?).unwrap_or('\u{fffd}'));
                }
                let m = i.count(16)?;
                let mut boxes = Vec::with_capacity(m);
                for _ in 0..m {
                    boxes.push(i.area()?);
                }
                // One box a character, as the window reads them side by side.
                if boxes.len() != chars.len() {
                    return None;
                }
                Some(PageText { chars, boxes })
            } else {
                None
            };
            let n = i.count(17)?;
            let mut links = Vec::with_capacity(n);
            for _ in 0..n {
                let area = i.area()?;
                let to = match i.u8()? {
                    0 => {
                        let p = i.usize()?;
                        let has_y = i.bool()?;
                        let y = i.f32()?;
                        Target::Page(p, has_y.then_some(y).filter(|y| y.is_finite()))
                    }
                    1 => Target::Url(i.str()?),
                    _ => return None,
                };
                links.push(Link { area, to });
            }
            FromHelper::Answer(Reply::Text { doc, page, text, links })
        }
        3 => {
            let (doc, serial, page) = (i.u64()?, i.u64()?, i.usize()?);
            let n = i.count(8)?;
            let mut hits = Vec::with_capacity(n);
            for _ in 0..n {
                let m = i.count(16)?;
                let mut hit = Vec::with_capacity(m);
                for _ in 0..m {
                    hit.push(i.area()?);
                }
                hits.push(hit);
            }
            FromHelper::Answer(Reply::Found { doc, serial, page, hits, searched: i.usize()?, done: i.bool()? })
        }
        4 => FromHelper::Pong(i.u64()?),
        _ => return None,
    })
}

/// One message: its length, then its bytes.
fn write_frame(out: &mut impl Write, bytes: &[u8]) -> std::io::Result<()> {
    out.write_all(&(bytes.len() as u64).to_le_bytes())?;
    out.write_all(bytes)?;
    out.flush()
}

/// The next message, or None when the other side is gone or sent one too big to be real.
fn read_frame(from: &mut impl Read) -> Option<Vec<u8>> {
    let mut len = [0u8; 8];
    from.read_exact(&mut len).ok()?;
    let len = u64::from_le_bytes(len);
    if len > MOST {
        return None;
    }
    // Room is made as the bytes come, so a length alone takes no memory.
    let mut bytes = Vec::new();
    from.take(len).read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64 == len).then_some(bytes)
}

// ------------------------------------------------------------------ the helper's side

/// In `main`, first: when the program was started as the documents' helper, be it, and give
/// the code to exit with.
pub fn helper() -> Option<i32> {
    if std::env::args_os().nth(1)? != HELPER_ARG {
        return None;
    }
    limit_self();
    let (tx, requests) = channel();
    let (answers, replies) = channel::<Reply>();
    let opening = crate::worker::Opening::default();
    let beat = Arc::new(Beat::default());
    let out = Arc::new(Mutex::new(std::io::stdout()));
    let (heard, pulse, pongs) = (opening.clone(), beat.clone(), out.clone());
    std::thread::spawn(move || {
        let mut input = std::io::stdin().lock();
        loop {
            // The window is done with this helper (or sent something that isn't a request):
            // what was asked so far is finished, each document is closed, and the program ends.
            let Some(message) = read_frame(&mut input).and_then(|b| decode_to(&b)) else { return };
            match message {
                ToHelper::Ping => {
                    let pong = encode_from(&FromHelper::Pong(pulse.taken()));
                    if write_frame(&mut *pongs.lock().unwrap_or_else(|e| e.into_inner()), &pong).is_err() {
                        std::process::exit(0);
                    }
                }
                ToHelper::Ask(r) => {
                    crate::worker::note_close(&heard, &r);
                    if tx.send(r).is_err() {
                        std::process::exit(0);
                    }
                }
            }
        }
    });
    std::thread::spawn(move || {
        for reply in replies {
            let bytes = encode_from(&FromHelper::Answer(reply));
            if write_frame(&mut *out.lock().unwrap_or_else(|e| e.into_inner()), &bytes).is_err() {
                std::process::exit(0);
            }
        }
    });
    crate::worker::run(requests, answers, || {}, opening, &beat);
    Some(0)
}

/// Hold the helper to its memory, and have it end with the window that started it.
fn limit_self() {
    #[cfg(unix)]
    // SAFETY: setrlimit(2) with a struct of its own, and prctl(2) with plain numbers.
    unsafe {
        let data = libc::rlimit { rlim_cur: MEMORY as libc::rlim_t, rlim_max: MEMORY as libc::rlim_t };
        libc::setrlimit(libc::RLIMIT_DATA, &data);
        #[cfg(target_os = "linux")]
        libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL);
    }
}

// ------------------------------------------------------------------ the window's side

/// What reaches the thread that looks after the helper.
pub(crate) enum Event {
    Ask(Request),
    /// From the helper numbered so: a message, or None when it is gone.
    Heard(u64, Option<FromHelper>),
}

struct Helper {
    child: Child,
    /// Messages on their way to it, written by a thread of their own so a helper that stopped
    /// reading can't hold this one up. None once it has been told to finish.
    to: Option<Sender<Vec<u8>>>,
    number: u64,
    /// When it was last asked how it is doing, while that goes unanswered.
    asked: Option<Instant>,
    last_asked: Instant,
    /// Ended on purpose: there was nothing left open in it, or it was given up on.
    ended: Option<End>,
}

#[derive(Clone, Copy, PartialEq)]
enum End {
    Unneeded,
    Slow,
}

/// How to start a helper: the program again with [`HELPER_ARG`], unless a test says otherwise.
pub(crate) type Start = Box<dyn Fn() -> std::io::Result<Child> + Send>;

pub(crate) fn this_program() -> Start {
    Box::new(|| {
        // The running program, even after an update has replaced its file.
        let program: PathBuf = if cfg!(target_os = "linux") { "/proc/self/exe".into() } else { std::env::current_exe()? };
        Command::new(program).arg(HELPER_ARG).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn()
    })
}

/// Look after the helper for a window: pass its requests on, check what comes back, and say
/// so in plain words when the helper stops or takes too long.
pub(crate) fn relay(events: Receiver<Event>, own: Sender<Event>, answers: Sender<Reply>, wake: impl Fn(), start: Start, patience: Duration) {
    let mut helper: Option<Helper> = None;
    let mut number = 0u64;
    // Documents on their way open (and whether the person has given up on each), and those
    // open, with how many pages each has.
    let mut opening: HashMap<DocId, bool> = HashMap::new();
    let mut open: HashMap<DocId, usize> = HashMap::new();
    let mut jobs: Vec<Job> = Vec::new();
    let send = |r: Reply| {
        let ok = answers.send(r).is_ok();
        wake();
        ok
    };
    loop {
        let event = match events.recv_timeout(Duration::from_millis(500)) {
            Ok(e) => Some(e),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => break,
        };
        match event {
            Some(Event::Ask(request)) => {
                match &request {
                    Request::Open { doc, .. } => {
                        if helper.as_ref().is_none_or(|h| h.ended.is_some()) {
                            // One on its way out is not waited for: a new one takes its place.
                            if let Some(old) = helper.take()
                                && !over(old, &mut opening, &mut open, &mut jobs, &send)
                            {
                                break;
                            }
                            number += 1;
                            match begin(&start, number, &own) {
                                Ok(h) => helper = Some(h),
                                Err(e) => {
                                    if !send(Reply::Opened { doc: *doc, result: Err(OpenError::Failed(t!("error-helper-start", error = e.to_string()))) }) {
                                        break;
                                    }
                                    continue;
                                }
                            }
                        }
                        opening.insert(*doc, false);
                    }
                    Request::Close { doc } => {
                        open.remove(doc);
                        jobs.retain(|j| j.doc != *doc);
                        if let Some(given_up) = opening.get_mut(doc) {
                            *given_up = true;
                        }
                    }
                    Request::Render(job) => {
                        if !open.contains_key(&job.doc) {
                            continue;
                        }
                        if !jobs.contains(job) {
                            // Drawings dropped for pages scrolled past are never answered.
                            if jobs.len() >= 4096 {
                                jobs.remove(0);
                            }
                            jobs.push(job.clone());
                        }
                    }
                    Request::Showing { doc, .. } | Request::Text { doc, .. } | Request::Find { doc, .. } => {
                        if !open.contains_key(doc) {
                            continue;
                        }
                    }
                }
                if let Some(to) = helper.as_ref().filter(|h| h.ended.is_none()).and_then(|h| h.to.as_ref()) {
                    let _ = to.send(encode_to(&ToHelper::Ask(request)));
                }
                // Nothing open and nothing on its way: the helper and its memory can go.
                if open.is_empty()
                    && opening.is_empty()
                    && let Some(h) = helper.as_mut().filter(|h| h.ended.is_none())
                {
                    // Told to finish, not ended: it closes its documents, which clears a comic
                    // book's pages out of the cache.
                    h.ended = Some(End::Unneeded);
                    h.last_asked = Instant::now();
                    h.to = None;
                }
            }
            Some(Event::Heard(from, message)) => {
                if helper.as_ref().is_none_or(|h| h.number != from) {
                    continue;
                }
                match message {
                    Some(FromHelper::Pong(taken)) => {
                        let h = helper.as_mut().expect("checked");
                        h.asked = None;
                        // Opening may take as long as it takes, until the person stops it.
                        let waited_for = opening.values().any(|given_up| !given_up);
                        if taken > patience.as_millis() as u64 && !waited_for && h.ended.is_none() {
                            h.ended = Some(End::Slow);
                            let _ = h.child.kill();
                        }
                    }
                    Some(FromHelper::Answer(mut reply)) => {
                        let wanted = match &mut reply {
                            Reply::Opened { doc, result } => match opening.remove(doc) {
                                Some(given_up) => {
                                    // One the person gave up on is closed there as soon as it opens.
                                    if let (Ok(o), false) = (&result, given_up) {
                                        open.insert(*doc, o.sizes.len());
                                    }
                                    true
                                }
                                None => false,
                            },
                            Reply::Rendered { job, .. } => match jobs.iter().position(|j| j == job) {
                                Some(at) => {
                                    jobs.remove(at);
                                    true
                                }
                                None => false,
                            },
                            Reply::Text { doc, page, links, .. } => match open.get(doc) {
                                Some(pages) if *page < *pages => {
                                    // A link to a page the document doesn't have goes nowhere.
                                    links.retain(|l| !matches!(l.to, Target::Page(p, _) if p >= *pages));
                                    true
                                }
                                _ => false,
                            },
                            Reply::Found { doc, page, .. } => open.get(doc).is_some_and(|pages| *page < *pages),
                            Reply::Lost { .. } => false,
                        };
                        if wanted && !send(reply) {
                            break;
                        }
                        // An opening that failed may have been the last thing in it.
                        if open.is_empty()
                            && opening.is_empty()
                            && let Some(h) = helper.as_mut().filter(|h| h.ended.is_none())
                        {
                            // Told to finish, not ended: it closes its documents, which clears a comic
                            // book's pages out of the cache.
                            h.ended = Some(End::Unneeded);
                            h.last_asked = Instant::now();
                            h.to = None;
                        }
                    }
                    // Gone, or it sent something that isn't an answer: either way it is over.
                    None => {
                        let h = helper.take().expect("checked");
                        if !over(h, &mut opening, &mut open, &mut jobs, &send) {
                            break;
                        }
                    }
                }
            }
            None => {}
        }
        // One told to finish that hasn't, a few seconds on, is ended.
        if let Some(h) = helper.as_mut().filter(|h| h.ended == Some(End::Unneeded) && h.last_asked.elapsed() > Duration::from_secs(5)) {
            let _ = h.child.kill();
        }
        // Ask how it is doing every couple of seconds; one that doesn't answer at all in the
        // time a page may take is stuck too.
        if let Some(h) = helper.as_mut().filter(|h| h.ended.is_none()) {
            match h.asked {
                Some(since) if since.elapsed() > patience => {
                    h.ended = Some(End::Slow);
                    let _ = h.child.kill();
                }
                None if h.last_asked.elapsed() >= patience.min(Duration::from_secs(2)) / 2 => {
                    h.asked = Some(Instant::now());
                    h.last_asked = Instant::now();
                    if let Some(to) = &h.to {
                        let _ = to.send(encode_to(&ToHelper::Ping));
                    }
                }
                _ => {}
            }
        }
    }
    if let Some(mut h) = helper {
        // The window is closing: a moment for the helper to close its documents, then no more.
        h.to = None;
        let began = Instant::now();
        while began.elapsed() < Duration::from_secs(2) && matches!(h.child.try_wait(), Ok(None)) {
            std::thread::sleep(Duration::from_millis(10));
        }
        let _ = h.child.kill();
        let _ = h.child.wait();
        crate::clear_scratch(h.child.id());
    }
}

/// A helper is over: see it out, and say so for every document that was in it. False when
/// the window is gone too.
fn over(mut h: Helper, opening: &mut HashMap<DocId, bool>, open: &mut HashMap<DocId, usize>, jobs: &mut Vec<Job>, send: &impl Fn(Reply) -> bool) -> bool {
    let _ = h.child.kill();
    let _ = h.child.wait();
    // Pages a comic book left in the cache, when the helper went without closing it.
    crate::clear_scratch(h.child.id());
    let why: String = if h.ended == Some(End::Slow) { t!("error-helper-slow").into() } else { t!("error-helper-stopped").into() };
    let mut alive = true;
    for (doc, _) in opening.drain() {
        alive &= send(Reply::Opened { doc, result: Err(OpenError::Failed(why.clone())) });
    }
    for (doc, _) in open.drain() {
        alive &= send(Reply::Lost { doc, why: why.clone() });
    }
    jobs.clear();
    alive
}

/// Start a helper, with a thread writing to it and one reading from it.
fn begin(start: &Start, number: u64, own: &Sender<Event>) -> std::io::Result<Helper> {
    let mut child = start()?;
    let (Some(mut stdin), Some(mut stdout)) = (child.stdin.take(), child.stdout.take()) else {
        let _ = child.kill();
        let _ = child.wait();
        return Err(std::io::Error::other("no pipes"));
    };
    let (to, frames) = channel::<Vec<u8>>();
    std::thread::spawn(move || {
        for bytes in frames {
            if write_frame(&mut stdin, &bytes).is_err() {
                break;
            }
        }
    });
    let heard = own.clone();
    std::thread::spawn(move || {
        loop {
            let message = read_frame(&mut stdout).and_then(|b| decode_from(&b));
            let over = message.is_none();
            if heard.send(Event::Heard(number, message)).is_err() || over {
                break;
            }
        }
    });
    Ok(Helper { child, to: Some(to), number, asked: None, last_asked: Instant::now(), ended: None })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn job() -> Job {
        Job { doc: 7, page: 3, width: 640, height: 480, clip: Some([1, 2, 300, 200]), dark: Some(DarkLook { paper: [10, 20, 30], ink: [200, 210, 220] }), thumb: true }
    }

    fn requests() -> Vec<ToHelper> {
        vec![
            ToHelper::Ask(Request::Open { doc: 7, path: PathBuf::from("/home/sam/Documents/Lease 50%.pdf"), password: Some("pass word".into()), past_limit: true }),
            ToHelper::Ask(Request::Close { doc: 7 }),
            ToHelper::Ask(Request::Showing { doc: 7, pages: [0, 1, 2].into_iter().collect() }),
            ToHelper::Ask(Request::Render(job())),
            ToHelper::Ask(Request::Text { doc: 7, page: 2 }),
            ToHelper::Ask(Request::Find { doc: 7, query: "naïve".into(), match_case: true, from: 4, serial: 9 }),
            ToHelper::Ping,
        ]
    }

    fn answers() -> Vec<FromHelper> {
        let outline = vec![OutlineItem { title: "One".into(), page: Some(0), children: vec![OutlineItem { title: "Inside".into(), page: None, children: Vec::new() }] }];
        let info = Info { title: Some("Lease".into()), author: None, subject: Some("A flat".into()), producer: None, version: Some("1.7".into()) };
        vec![
            FromHelper::Answer(Reply::Opened { doc: 7, result: Ok(Opened { kind: Kind::Pdf, sizes: vec![[612.0, 792.0], [792.0, 612.0]], outline, info }) }),
            FromHelper::Answer(Reply::Opened { doc: 7, result: Err(OpenError::NeedsPassword { wrong: true }) }),
            FromHelper::Answer(Reply::Opened { doc: 7, result: Err(OpenError::NoPdfium("not here".into())) }),
            FromHelper::Answer(Reply::Opened { doc: 7, result: Err(OpenError::TooBig) }),
            FromHelper::Answer(Reply::Opened { doc: 7, result: Err(OpenError::Failed("It isn't a PDF.".into())) }),
            FromHelper::Answer(Reply::Rendered { job: job(), bitmap: Ok(Bitmap { width: 2, height: 3, rgba: (0..24).collect() }) }),
            FromHelper::Answer(Reply::Rendered { job: job(), bitmap: Err("no such page".into()) }),
            FromHelper::Answer(Reply::Text {
                doc: 7,
                page: 1,
                text: Some(PageText { chars: vec!['h', 'é', '字'], boxes: vec![[0.0, 1.0, 2.0, 3.0]; 3] }),
                links: vec![Link { area: [1.0, 2.0, 3.0, 4.0], to: Target::Page(1, Some(40.5)) }, Link { area: [5.0, 6.0, 7.0, 8.0], to: Target::Url("https://example.org".into()) }],
            }),
            FromHelper::Answer(Reply::Text { doc: 7, page: 1, text: None, links: Vec::new() }),
            FromHelper::Answer(Reply::Found { doc: 7, serial: 9, page: 1, hits: vec![vec![[0.0, 1.0, 2.0, 3.0]], vec![[4.0, 5.0, 6.0, 7.0], [8.0, 9.0, 10.0, 11.0]]], searched: 2, done: true }),
            FromHelper::Pong(1234),
        ]
    }

    /// Every message comes out of its bytes as it went in.
    #[test]
    fn messages_come_back_as_they_went() {
        for m in requests() {
            let bytes = encode_to(&m);
            assert_eq!(encode_to(&decode_to(&bytes).expect("a request")), bytes);
        }
        for m in answers() {
            let bytes = encode_from(&m);
            assert_eq!(encode_from(&decode_from(&bytes).expect("an answer")), bytes);
        }
    }

    /// What a helper sends is never trusted: a message cut short, one with a count or a
    /// picture size that the bytes don't bear out, or noise, is refused and never a panic.
    #[test]
    fn a_helper_gone_wrong_is_refused() {
        for m in answers() {
            let bytes = encode_from(&m);
            for cut in 0..bytes.len() {
                let _ = decode_from(&bytes[..cut]);
            }
            for at in 0..bytes.len() {
                let mut noisy = bytes.clone();
                noisy[at] ^= 0xff;
                let _ = decode_from(&noisy);
            }
        }
        // A picture that says it is bigger than the pixels sent.
        let mut o = Out(Vec::new());
        o.u8(1);
        put_job(&mut o, &job());
        o.u8(0);
        o.u32(4000);
        o.u32(4000);
        o.bytes(&[0; 16]);
        assert!(decode_from(&o.0).is_none());
        // A page count far past the bytes that came.
        let mut o = Out(Vec::new());
        o.u8(0);
        o.u64(7);
        o.u8(0);
        o.u8(0);
        o.u64(u64::MAX / 2);
        assert!(decode_from(&o.0).is_none());
        // Page sizes that aren't sizes come back as ones a window can lay out.
        let odd = encode_from(&FromHelper::Answer(Reply::Opened { doc: 1, result: Ok(Opened { kind: Kind::Pdf, sizes: vec![[f32::NAN, -5.0], [f32::INFINITY, 0.0]], outline: Vec::new(), info: Info::default() }) }));
        let Some(FromHelper::Answer(Reply::Opened { result: Ok(o), .. })) = decode_from(&odd) else { panic!("an opened document") };
        assert_eq!(o.sizes, [[1.0, 1.0], [1.0, 1.0]]);
        // A message's length alone takes no memory, and one too long is the end.
        assert!(read_frame(&mut &u64::MAX.to_le_bytes()[..]).is_none());
        assert!(read_frame(&mut &[(1u64 << 29).to_le_bytes().as_slice(), b"short"].concat()[..]).is_none());
    }

    fn worker(script: &'static str, patience: Duration) -> crate::worker::Worker {
        let start = move || Command::new("sh").args(["-c", script]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn();
        crate::worker::Worker::apart(|| {}, Box::new(start), patience)
    }

    fn next(w: &crate::worker::Worker) -> Reply {
        let began = Instant::now();
        loop {
            if let Some(r) = w.try_recv() {
                return r;
            }
            assert!(began.elapsed() < Duration::from_secs(30), "no answer");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn open(doc: DocId) -> Request {
        Request::Open { doc, path: PathBuf::from("/nonexistent/a.pdf"), password: None, past_limit: false }
    }

    /// A helper that ends while a document is opening, one that never answers, and one that
    /// can't start each fail the opening in words, and the next document gets a new helper.
    #[test]
    fn a_helper_that_stops_or_stalls_fails_the_opening() {
        let w = worker("exit 1", Duration::from_secs(60));
        w.send(open(1));
        let Reply::Opened { doc: 1, result: Err(OpenError::Failed(why)) } = next(&w) else { panic!("a failed opening") };
        assert_eq!(why, t!("error-helper-stopped"));
        w.send(open(2));
        assert!(matches!(next(&w), Reply::Opened { doc: 2, result: Err(OpenError::Failed(_)) }));

        // Opening is waited for until the person gives up on it; then a helper that says
        // nothing is ended.
        let w = worker("exec sleep 600", Duration::from_millis(300));
        let began = Instant::now();
        w.send(open(1));
        let Reply::Opened { doc: 1, result: Err(OpenError::Failed(why)) } = next(&w) else { panic!("a failed opening") };
        assert_eq!(why, t!("error-helper-slow"));
        assert!(began.elapsed() < Duration::from_secs(10), "{:?}", began.elapsed());

        let w = crate::worker::Worker::apart(|| {}, Box::new(|| Err(std::io::Error::other("no such program"))), Duration::from_secs(60));
        w.send(open(1));
        let Reply::Opened { doc: 1, result: Err(OpenError::Failed(why)) } = next(&w) else { panic!("a failed opening") };
        assert!(why.contains("no such program"), "{why}");
    }

    /// A helper that goes while a document is open in it: the window is told the document is
    /// lost, and answers it never asked for are dropped.
    #[test]
    fn a_helper_gone_loses_its_documents() {
        let dir = std::env::temp_dir().join(format!("rivet-doc-apart-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // What a helper would say: document 1 opened with two pages, then a drawing nobody
        // asked for, a page of text for a page it doesn't have, and then nothing.
        let mut said = Vec::new();
        let opened = Reply::Opened { doc: 1, result: Ok(Opened { kind: Kind::Pdf, sizes: vec![[612.0, 792.0]; 2], outline: Vec::new(), info: Info::default() }) };
        for m in [FromHelper::Answer(opened), FromHelper::Answer(Reply::Rendered { job: job(), bitmap: Err("x".into()) }), FromHelper::Answer(Reply::Text { doc: 1, page: 9, text: None, links: Vec::new() })] {
            write_frame(&mut said, &encode_from(&m)).unwrap();
        }
        std::fs::write(dir.join("said"), &said).unwrap();
        // SAFETY: no other test in this program reads this variable.
        unsafe { std::env::set_var("RIVET_DOC_TEST_SAID", dir.join("said")) };
        let w = worker("cat \"$RIVET_DOC_TEST_SAID\"; sleep 1", Duration::from_secs(60));
        w.send(open(1));
        assert!(matches!(next(&w), Reply::Opened { doc: 1, result: Ok(o) } if o.sizes.len() == 2));
        let Reply::Lost { doc: 1, why } = next(&w) else { panic!("a lost document") };
        assert_eq!(why, t!("error-helper-stopped"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
