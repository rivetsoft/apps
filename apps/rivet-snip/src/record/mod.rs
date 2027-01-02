//! Screen recording. A recording is a program of its own, `rivet-snip record --screen` (or
//! `--window`, `--region`), so it can be started and stopped by keys: it shows a tray item
//! with the time (or a small window where there is no tray), listens for
//! `rivet-snip record --stop`, saves into Videos and opens a window on the result.

mod plan;
mod relay;
mod sound;
mod tray;
pub mod windows;

use std::io::{BufRead, BufReader, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::net::{UnixListener, UnixStream};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitCode, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use rivet_capture::{Format, Recorder, Source, Track};
use rivet_i18n::t;
use rivet_xdg::portal::Screencast;

pub use plan::{Area, Backend, Kind, Target, Tools};

use crate::capture::{self, has};
use crate::settings::Settings;

/// Set by `--stop`, Ctrl+C and the stop controls.
static STOP: AtomicBool = AtomicBool::new(false);

pub fn stop() {
    STOP.store(true, Ordering::SeqCst);
}

pub fn stopping() -> bool {
    STOP.load(Ordering::SeqCst)
}

/// What to record.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Options {
    pub target: Target,
    pub microphone: bool,
    /// What the computer plays.
    pub computer: bool,
    pub kind: Kind,
}

impl Options {
    pub fn saved(s: &Settings) -> Options {
        Options { target: Target::from_name(&s.record_target), microphone: s.record_microphone, computer: s.record_computer, kind: if s.record_webm { Kind::Webm } else { Kind::Mp4 } }
    }

    pub fn sound(&self) -> bool {
        self.microphone || self.computer
    }

    /// The command line that records this.
    pub fn args(&self) -> Vec<String> {
        let mut a = vec!["record".to_string(), format!("--{}", self.target.name())];
        if self.microphone {
            a.push("--microphone".into());
        }
        if self.computer {
            a.push("--computer-sound".into());
        }
        if self.kind == Kind::Webm {
            a.push("--webm".into());
        }
        a
    }
}

/// What `rivet-snip record` was asked to do.
#[derive(Debug, Default)]
pub struct Asked {
    /// A target was named, so recording starts at once. Without one, a window asks.
    pub start: Option<Target>,
    pub options: Options,
    pub stop: bool,
    /// The frame to drag a region on (the recorder runs itself this way).
    pub pick: Option<PathBuf>,
}

/// Reads the words after `record`. The error is the word that isn't one.
pub fn parse(args: &[String]) -> Result<Asked, String> {
    let mut a = Asked::default();
    let mut words = args.iter();
    while let Some(w) = words.next() {
        match w.as_str() {
            "--screen" => a.start = Some(Target::Screen),
            "--window" => a.start = Some(Target::Window),
            "--region" => a.start = Some(Target::Region),
            "--microphone" => a.options.microphone = true,
            "--computer-sound" => a.options.computer = true,
            "--webm" => a.options.kind = Kind::Webm,
            "--mp4" => a.options.kind = Kind::Mp4,
            "--stop" => a.stop = true,
            "--pick" => a.pick = Some(PathBuf::from(words.next().ok_or_else(|| w.clone())?)),
            _ => return Err(w.clone()),
        }
    }
    if let Some(t) = a.start {
        a.options.target = t;
    }
    Ok(a)
}

/// Where the running recording listens.
fn socket() -> PathBuf {
    let dir = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let display = std::env::var("WAYLAND_DISPLAY").unwrap_or_default();
    dir.join(format!("rivet-snip-record-{}.sock", display.replace('/', "-")))
}

/// Is a recording being made, or its file finished?
pub fn running() -> bool {
    UnixStream::connect(socket()).is_ok()
}

/// Asks the running recording to end. False when there is none.
pub fn ask_to_stop() -> bool {
    UnixStream::connect(socket()).and_then(|mut s| s.write_all(b"stop\n")).is_ok()
}

/// `rivet-snip record --stop`.
pub fn send_stop() -> ExitCode {
    if ask_to_stop() {
        return ExitCode::SUCCESS;
    }
    eprintln!("rivet-snip: {}", t!("record-none-running"));
    ExitCode::FAILURE
}

/// Take the socket, unless a recording already has it.
fn listen() -> Result<PathBuf, String> {
    let path = socket();
    if UnixStream::connect(&path).is_ok() {
        return Err(t!("record-already").into());
    }
    let _ = std::fs::remove_file(&path);
    let listener = UnixListener::bind(&path).map_err(|e| t!("record-cant-listen", error = e.to_string()))?;
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut line = String::new();
            if BufReader::new(stream).read_line(&mut line).is_ok() && line.trim() == "stop" {
                stop();
            }
        }
    });
    Ok(path)
}

extern "C" fn on_signal(_: libc::c_int) {
    stop();
}

fn catch_signals() {
    for signal in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP] {
        // SAFETY: the handler only sets an atomic.
        unsafe { libc::signal(signal, on_signal as *const () as libc::sighandler_t) };
    }
}

/// The folder recordings are saved in.
pub fn folder() -> PathBuf {
    rivet_xdg::places::user_dirs().videos.unwrap_or_else(|| rivet_xdg::places::home().join("Videos"))
}

/// `file` or, when that is taken, the first of `name 2`, `name 3`… that isn't.
pub fn free(file: PathBuf) -> PathBuf {
    if !file.exists() {
        return file;
    }
    let stem = file.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let ext = file.extension().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    (2..).map(|n| file.with_file_name(format!("{stem} {n}.{ext}"))).find(|p| !p.exists()).unwrap_or(file)
}

fn new_name(kind: Kind) -> PathBuf {
    let [y, mo, d, h, mi, s] = capture::now();
    let name = t!("record-file", date = format!("{y:04}-{mo:02}-{d:02} {h:02}-{mi:02}-{s:02}"));
    free(folder().join(format!("{name}.{}", kind.ext())))
}

/// Why nothing can record `target`, in words.
pub fn missing(tools: &Tools, target: Target) -> String {
    let gst = !tools.gst.contains("pipewiresrc");
    match target {
        Target::Window if !tools.portal => t!("record-missing-portal").into(),
        Target::Window => t!("record-missing-window").into(),
        Target::Region if tools.screencopy => t!("record-missing-region").into(),
        _ if !tools.portal && !tools.screencopy => t!("record-missing-portal").into(),
        _ if gst && tools.screencopy => t!("record-missing-screen").into(),
        _ => t!("record-missing-encoder").into(),
    }
}

/// A region, and the size of the picture it was picked on.
pub type Picked = (Area, (u32, u32));

/// How the recording ended.
enum End {
    Saved(PathBuf),
    /// The person cancelled the desktop's picker or the region.
    Cancelled,
}

/// Runs a recording from start to saved file. The exit code is failure when nothing was saved
/// for a reason other than the person's own.
pub fn run(o: Options, delay: f32) -> ExitCode {
    let exe = std::env::current_exe().ok();
    let show = |args: &[&std::ffi::OsStr]| {
        if let Some(exe) = &exe {
            let _ = Command::new(exe).args(args).stdin(Stdio::null()).stdout(Stdio::null()).spawn();
        }
    };
    match record(o, delay) {
        Ok(End::Saved(file)) => {
            println!("{}", file.display());
            show(&["video".as_ref(), file.as_os_str()]);
            ExitCode::SUCCESS
        }
        Ok(End::Cancelled) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("rivet-snip: {e}");
            show(&["video".as_ref(), "--problem".as_ref(), e.as_ref()]);
            ExitCode::FAILURE
        }
    }
}

/// What's writing the picture: a recorder of its own, or the two GStreamers.
enum Video {
    Program(Child),
    Relay(relay::Relay),
}

impl Video {
    fn ended(&mut self) -> bool {
        let child = match self {
            Video::Program(c) => c,
            Video::Relay(r) => &mut r.encoder,
        };
        !matches!(child.try_wait(), Ok(None))
    }

    /// Ask for the file to be finished. Once only: a second Ctrl+C makes these programs quit
    /// with the file unfinished.
    fn stop(&mut self) {
        match self {
            Video::Program(c) => interrupt(c),
            Video::Relay(r) => r.stop(),
        }
    }

    fn finish(&mut self) {
        match self {
            Video::Program(c) => end(c),
            Video::Relay(r) => r.finish(),
        }
    }
}

/// The programs recording now.
struct Running {
    video: Video,
    sound: Option<Recorder>,
    started: Instant,
    /// The desktop's sharing, kept while the video program reads it.
    _cast: Option<Screencast>,
}

fn record(o: Options, delay: f32) -> Result<End, String> {
    let socket = listen()?;
    catch_signals();
    let dir = folder();
    let work = dir.join(format!(".rivet-snip-recording-{}", std::process::id()));
    let done = (|| {
        std::fs::create_dir_all(&work).map_err(|e| t!("record-cant-write", path = dir.display().to_string(), error = e.to_string()))?;
        let tools = Tools::detect();
        let attempts = tools.attempts(o.target, o.kind);
        if attempts.is_empty() {
            return Err(missing(&tools, o.target));
        }
        if o.sound() && !tools.can_add_sound(o.kind) {
            return Err(t!("record-missing-sound").into());
        }
        if o.sound() && !rivet_capture::available() {
            return Err(t!("record-missing-pipewire").into());
        }
        let wait = Instant::now() + Duration::from_secs_f32(delay);
        while Instant::now() < wait && !stopping() {
            std::thread::sleep(Duration::from_millis(20));
        }
        let video = work.join(format!("picture.{}", o.kind.ext()));
        let Some(running) = start(&tools, o, &attempts, &work, &video)? else { return Ok(End::Cancelled) };
        finish(&tools, o, running, &work, &video)
    })();
    // What couldn't be put together stays, so nothing recorded is lost.
    if !(done.is_err() && work.join(format!("picture.{}", o.kind.ext())).metadata().is_ok_and(|m| m.len() > 0)) {
        let _ = std::fs::remove_dir_all(&work);
    }
    let _ = std::fs::remove_file(socket);
    done
}

/// Ask for what only the person can choose (the desktop's picker, a region), then try each way
/// of recording until one starts. `Ok(None)`: cancelled.
fn start(tools: &Tools, o: Options, attempts: &[plan::Attempt], work: &Path, video: &Path) -> Result<Option<Running>, String> {
    let mut cast: Option<Screencast> = None;
    let mut crop = None;
    let mut place: Option<plan::Place> = None;
    let mut why = String::new();
    for a in attempts {
        if stopping() {
            return Ok(None);
        }
        let mut relayed = None;
        let mut command = match a.backend {
            Backend::Wf => {
                let p = match &place {
                    Some(p) => p.clone(),
                    None => match wf_place(tools, o.target)? {
                        Some(p) => place.insert(p).clone(),
                        None => return Ok(None),
                    },
                };
                plan::wf(&p, a.encoder, tools.render_node.as_deref(), video)
            }
            Backend::Gsr => {
                // It asks the desktop itself.
                cast = None;
                plan::gsr(a.encoder, o.kind, video)
            }
            Backend::Gst => {
                if cast.is_none() {
                    let types = match o.target {
                        Target::Window => rivet_xdg::portal::CAST_WINDOW,
                        _ => rivet_xdg::portal::CAST_SCREEN,
                    };
                    match share(types) {
                        Ok(Some(c)) => cast = Some(c),
                        Ok(None) => return Ok(None),
                        Err(e) => {
                            why = e;
                            continue;
                        }
                    }
                }
                let c = cast.as_ref().ok_or_else(|| why.clone())?;
                if o.target == Target::Region && crop.is_none() {
                    match pick_region(c, work)? {
                        Some(picked) => crop = Some(picked),
                        None => return Ok(None),
                    }
                }
                let remote = c.open_remote()?;
                let mut shared = plan::Shared { node: c.node, fd: remote.as_raw_fd(), size: c.size, crop };
                // A desktop that doesn't say the size is asked with a picture.
                if plan::frame_size(&shared).is_none() {
                    shared.size = Some(grab(c, &work.join("frame.png"))?);
                }
                let size = plan::frame_size(&shared).ok_or_else(|| t!("record-no-frame").to_string())?;
                let mut reader = plan::gst_read(&shared, size);
                inherit(&mut reader, shared.fd);
                relayed = Some((remote, size, plan::gst_encode(size, a.encoder, o.kind, video)));
                reader
            }
        };
        let _ = std::fs::remove_file(video);
        let sound = if o.sound() { Some(record_sound(o, work)?) } else { None };
        let started = match relayed {
            // `remote` stays open until the reader has started with it.
            Some((_remote, (w, h), encoder)) => relay::Relay::start(command, encoder, relay::nv12_len(w, h), &work.join("log")).map(Video::Relay),
            None => {
                command.stdin(Stdio::null());
                launch(command, work).map(Video::Program)
            }
        };
        match started {
            Ok(v) => return Ok(Some(Running { video: v, sound, started: Instant::now(), _cast: cast })),
            Err(e) => {
                why = e;
                if let Some(s) = sound {
                    s.stop();
                }
            }
        }
    }
    Err(t!("record-didnt-start", error = why))
}

/// The desktop's picker, answered on a thread so `--stop` cancels while it's open.
fn share(types: u32) -> Result<Option<Screencast>, String> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(rivet_xdg::portal::screencast(types));
    });
    loop {
        match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(answer) => return answer,
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) if !stopping() => {}
            Err(_) => return Ok(None),
        }
    }
}

/// What a program that asks the person something prints. None when it was cancelled, by the
/// person or by `--stop`.
fn asked(mut command: Command) -> Option<String> {
    let mut child = command.stdin(Stdio::null()).stdout(Stdio::piped()).spawn().ok()?;
    while matches!(child.try_wait(), Ok(None)) {
        if stopping() {
            let _ = child.kill();
        }
        std::thread::sleep(Duration::from_millis(30));
    }
    let out = child.wait_with_output().ok()?;
    (out.status.success() && !stopping()).then(|| String::from_utf8_lossy(&out.stdout).trim().to_string()).filter(|s| !s.is_empty())
}

/// Let the program that is started keep `fd`.
fn inherit(command: &mut Command, fd: i32) {
    // SAFETY: `fcntl` is safe to call between fork and exec, and `fd` is open in this process.
    unsafe {
        command.pre_exec(move || {
            if libc::fcntl(fd, libc::F_SETFD, 0) < 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
}

/// Start a video program and see that it stays up.
fn launch(mut command: Command, work: &Path) -> Result<Child, String> {
    let program = command.get_program().to_string_lossy().into_owned();
    let log = work.join("log");
    let file = std::fs::File::create(&log).map_err(|e| e.to_string())?;
    let mut child = command
        .stdin(Stdio::null())
        .stdout(file.try_clone().map_err(|e| e.to_string())?)
        .stderr(file)
        // Its own group: Ctrl+C in a terminal reaches this process only, which stops it in order.
        .process_group(0)
        .spawn()
        .map_err(|e| format!("{program}: {e}"))?;
    let settle = Instant::now() + Duration::from_millis(1500);
    while Instant::now() < settle {
        if let Ok(Some(status)) = child.try_wait() {
            let mut text = String::new();
            let _ = std::fs::File::open(&log).and_then(|mut f| f.read_to_string(&mut text));
            let last = text.lines().rev().map(str::trim).find(|l| !l.is_empty()).map(String::from).unwrap_or_else(|| status.to_string());
            return Err(format!("{program}: {last}"));
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    Ok(child)
}

fn record_sound(o: Options, work: &Path) -> Result<Recorder, String> {
    let tracks: Vec<Track> = [(o.microphone, "microphone", Source::Microphone), (o.computer, "computer", Source::Output)].into_iter().filter(|t| t.0).map(|(_, name, source)| Track { name: name.into(), source, device: None }).collect();
    Recorder::start_as(work, "Rivet Snip", &tracks, Format::LISTENING)
}

/// Where wf-recorder records: the region dragged with slurp, or the output clicked when there
/// is more than one. `Ok(None)`: cancelled.
fn wf_place(tools: &Tools, target: Target) -> Result<Option<plan::Place>, String> {
    let slurp = |args: &[&str]| {
        let mut c = Command::new("slurp");
        c.args(args).stderr(Stdio::null());
        asked(c)
    };
    match target {
        Target::Region => Ok(slurp(&["-f", "%x %y %w %h"]).and_then(|s| {
            let n: Vec<i64> = s.split_whitespace().filter_map(|v| v.parse().ok()).collect();
            (n.len() == 4 && n[2] >= 2 && n[3] >= 2).then(|| plan::Place { output: None, region: Some((n[0] as i32, n[1] as i32, n[2] as u32, n[3] as u32)) })
        })),
        _ => {
            let listed = Command::new("wf-recorder").arg("-L").stdin(Stdio::null()).output().map(|o| String::from_utf8_lossy(&o.stdout).lines().filter(|l| l.contains("Name:")).count()).unwrap_or(1);
            if listed > 1 && tools.slurp { Ok(slurp(&["-o", "-f", "%o"]).map(|o| plan::Place { output: Some(o), region: None })) } else { Ok(Some(plan::Place::default())) }
        }
    }
}

/// Drag a region on a frame of the shared screen, in a window of its own (a second one can't
/// be opened in this process).
fn pick_region(cast: &Screencast, work: &Path) -> Result<Option<Picked>, String> {
    let frame = work.join("frame.png");
    grab(cast, &frame)?;
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut picker = Command::new(exe);
    picker.args(["record", "--pick"]).arg(&frame);
    Ok(asked(picker).as_deref().and_then(picked))
}

/// Write one frame of the shared screen to `frame`, and give its size.
fn grab(cast: &Screencast, frame: &Path) -> Result<(u32, u32), String> {
    let remote = cast.open_remote()?;
    let mut grab = plan::gst_frame(&plan::Shared { node: cast.node, fd: remote.as_raw_fd(), size: cast.size, crop: None }, frame);
    inherit(&mut grab, remote.as_raw_fd());
    let mut child = grab.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map_err(|e| e.to_string())?;
    let limit = Instant::now() + Duration::from_secs(10);
    while matches!(child.try_wait(), Ok(None)) && Instant::now() < limit {
        std::thread::sleep(Duration::from_millis(20));
    }
    let _ = child.kill();
    let _ = child.wait();
    let picture = capture::open(frame).map_err(|_| t!("record-no-frame").to_string())?;
    Ok((picture.size[0] as u32, picture.size[1] as u32))
}

/// What the region window prints: `x y w h` and the size of the picture it was picked on.
pub fn picked(line: &str) -> Option<Picked> {
    let n: Vec<u32> = line.split_whitespace().filter_map(|v| v.parse().ok()).collect();
    (n.len() == 6 && n[2] >= 2 && n[3] >= 2).then(|| (Area { x: n[0], y: n[1], w: n[2], h: n[3] }.even(), (n[4], n[5])))
}

/// Ask a video program to finish its file.
fn interrupt(child: &Child) {
    // SAFETY: the child is ours and hasn't been waited for.
    unsafe { libc::kill(child.id() as i32, libc::SIGINT) };
}

/// Wait for a video program to finish, and stop it when it doesn't.
fn end(child: &mut Child) {
    let limit = Instant::now() + Duration::from_secs(20);
    while matches!(child.try_wait(), Ok(None)) && Instant::now() < limit {
        std::thread::sleep(Duration::from_millis(20));
    }
    let _ = child.kill();
    let _ = child.wait();
}

/// Show the time and the way to stop until something stops it, then put the file together.
fn finish(tools: &Tools, o: Options, mut r: Running, work: &Path, video: &Path) -> Result<End, String> {
    let started = r.started;
    let ran_out = tray::wait(started, &mut r.video);
    let elapsed = started.elapsed().as_secs_f64();
    // The sound is stopped right after the picture, so both end together.
    if !ran_out {
        r.video.stop();
    }
    let sounds = r.sound.take().map(Recorder::stop).unwrap_or_default();
    r.video.finish();
    if !video.metadata().is_ok_and(|m| m.len() > 0) {
        let log = std::fs::read_to_string(work.join("log")).unwrap_or_default();
        return Err(t!("record-nothing", error = log.lines().last().unwrap_or("").trim().to_string()));
    }
    let target = new_name(o.kind);
    let mut source = video.to_path_buf();
    if o.sound() && !sounds.is_empty() {
        let mixed = work.join("sound.wav");
        let with = work.join(format!("with-sound.{}", o.kind.ext()));
        let length = seconds(video).unwrap_or(elapsed);
        sound::mix(&sounds, length, &mixed).map_err(|e| t!("record-sound-failed", path = work.display().to_string(), error = e.to_string()))?;
        let mut mux = tools.mux(o.kind, video, &mixed, &with).ok_or_else(|| t!("record-missing-sound").to_string())?;
        let out = mux.stdin(Stdio::null()).output().map_err(|e| t!("record-sound-failed", path = work.display().to_string(), error = e.to_string()))?;
        if !out.status.success() {
            return Err(t!("record-sound-failed", path = work.display().to_string(), error = String::from_utf8_lossy(&out.stderr).trim().to_string()));
        }
        source = with;
    }
    std::fs::rename(&source, &target).map_err(|e| t!("record-cant-write", path = target.display().to_string(), error = e.to_string()))?;
    if o.sound() && sounds.is_empty() {
        eprintln!("rivet-snip: {}", t!("record-no-sound"));
    }
    Ok(End::Saved(target))
}

/// A video's length, when ffprobe is here to say.
pub fn seconds(file: &Path) -> Option<f64> {
    if !has("ffprobe") {
        return None;
    }
    let o = Command::new("ffprobe").args(["-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0"]).arg(file).stdin(Stdio::null()).output().ok()?;
    String::from_utf8_lossy(&o.stdout).trim().parse().ok().filter(|s: &f64| s.is_finite() && *s > 0.0)
}

/// `0:07`, `12:30`, `1:02:03`.
pub fn clock(seconds: f64) -> String {
    let s = seconds.max(0.0) as u64;
    match s / 3600 {
        0 => format!("{}:{:02}", s / 60, s % 60),
        h => format!("{h}:{:02}:{:02}", s / 60 % 60, s % 60),
    }
}

/// A trimmed copy of `file` from `from` to `to` seconds, beside it. The picture is encoded again
/// so it starts on the frame chosen.
pub fn trim(tools: &Tools, file: &Path, from: f64, to: f64) -> Result<PathBuf, String> {
    let kind = Kind::of(file);
    let stem = file.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let out = free(file.with_file_name(format!("{}.{}", t!("record-file-trimmed", name = stem), kind.ext())));
    let video: &[&str] = match kind {
        Kind::Mp4 if tools.ffmpeg.contains("libx264") => &["-c:v", "libx264", "-preset", "veryfast", "-crf", "20", "-pix_fmt", "yuv420p", "-c:a", "aac"],
        Kind::Mp4 if tools.ffmpeg.contains("libopenh264") => &["-c:v", "libopenh264", "-b:v", "8M", "-c:a", "aac"],
        Kind::Webm if tools.ffmpeg.contains("libvpx") => &["-c:v", "libvpx", "-deadline", "realtime", "-cpu-used", "5", "-b:v", "8M", "-c:a", "libopus"],
        // Cut at the nearest key frame when there's nothing to encode with.
        _ => &["-c", "copy"],
    };
    let o = Command::new("ffmpeg").args(["-hide_banner", "-loglevel", "error", "-n", "-ss", &format!("{from:.3}"), "-i"]).arg(file).args(["-t", &format!("{:.3}", (to - from).max(0.1))]).args(video).arg(&out).stdin(Stdio::null()).output().map_err(|e| e.to_string())?;
    if !o.status.success() {
        let _ = std::fs::remove_file(&out);
        return Err(String::from_utf8_lossy(&o.stderr).trim().lines().last().unwrap_or("").to_string());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(s: &str) -> Vec<String> {
        s.split_whitespace().map(String::from).collect()
    }

    #[test]
    fn the_command_line_reads_back() {
        let a = parse(&words("--region --microphone --computer-sound --webm")).unwrap();
        assert_eq!(a.start, Some(Target::Region));
        assert_eq!(a.options, Options { target: Target::Region, microphone: true, computer: true, kind: Kind::Webm });
        assert_eq!(parse(&a.options.args()[1..]).unwrap().options, a.options);
        assert!(parse(&words("--stop")).unwrap().stop);
        assert_eq!(parse(&words("")).unwrap().start, None);
        assert_eq!(parse(&words("--sideways")).unwrap_err(), "--sideways");
    }

    #[test]
    fn times() {
        assert_eq!(clock(7.9), "0:07");
        assert_eq!(clock(750.0), "12:30");
        assert_eq!(clock(3723.0), "1:02:03");
    }

    #[test]
    fn a_region_from_the_picker() {
        assert_eq!(picked("10 20 301 200 1280 800\n"), Some((Area { x: 10, y: 20, w: 300, h: 200 }, (1280, 800))));
        assert_eq!(picked(""), None);
    }
}
