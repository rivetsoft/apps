//! Recording tracks at once, one `pw-record` each, read as raw samples and written as WAV files
//! here, so each file is whole to the last few seconds and its levels are known as it records.

use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::RATE;
use crate::wav::Writer;

/// Where a track's sound comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// A microphone: the person at this computer.
    Microphone,
    /// What an output plays (its monitor): everyone else on a call. Taken before the output's
    /// volume, so it records with the speakers muted.
    Output,
}

/// One track to record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Track {
    /// The file's name without `.wav` (`you`), and what PipeWire shows as the stream's name.
    pub name: String,
    pub source: Source,
    /// A device by its PipeWire name; None follows the system's default.
    pub device: Option<String>,
}

/// How tracks are recorded. The default is what transcription takes: 16 kHz mono.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Format {
    pub rate: u32,
    pub channels: u16,
    /// PipeWire's media role. "Communication" lets a headset switch to its call profile.
    pub role: &'static str,
}

impl Default for Format {
    fn default() -> Self {
        Format { rate: RATE, channels: 1, role: "Communication" }
    }
}

impl Format {
    /// 48 kHz stereo, for sound that is kept to be listened to.
    pub const LISTENING: Format = Format { rate: 48_000, channels: 2, role: "Production" };
}

/// How loud a track is: over the last tenth of a second, from 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Level {
    pub peak: f32,
    pub rms: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TrackState {
    /// Waiting for PipeWire to send sound.
    Starting,
    Recording,
    /// It couldn't record, in PipeWire's words ("no target node available" for no microphone).
    Failed(String),
    /// Stopped.
    Ended,
}

struct Live {
    level: Level,
    state: TrackState,
    seconds: f64,
}

struct Running {
    track: Track,
    path: PathBuf,
    child: Child,
    live: Arc<Mutex<Live>>,
    reader: Option<JoinHandle<()>>,
}

/// Tracks being recorded.
pub struct Recorder {
    tracks: Vec<Running>,
    started: Instant,
}

/// How often the files' headers are written again.
const SYNC_EVERY: Duration = Duration::from_secs(5);
/// A tenth of a second of 16-bit samples.
const CHUNK: usize = RATE as usize / 10 * 2;

impl Recorder {
    /// Start recording each track into `dir/NAME.wav`. `app` is the name the streams carry in
    /// PipeWire (and in a desktop's list of what's recording). A track PipeWire can't record
    /// shows as [TrackState::Failed] while the others go on.
    pub fn start(dir: &Path, app: &str, tracks: &[Track]) -> Result<Recorder, String> {
        Recorder::start_as(dir, app, tracks, Format::default())
    }

    /// [Recorder::start] in another format.
    pub fn start_as(dir: &Path, app: &str, tracks: &[Track], format: Format) -> Result<Recorder, String> {
        if crate::which("pw-record").is_none() {
            return Err("PipeWire's recording tool, pw-record, isn't installed".into());
        }
        std::fs::create_dir_all(dir).map_err(|e| format!("couldn't make {} ({e})", dir.display()))?;
        let mut running = Vec::new();
        for t in tracks {
            let path = dir.join(format!("{}.wav", t.name));
            let writer = Writer::create_with(&path, format.rate, format.channels).map_err(|e| format!("couldn't write {} ({e})", path.display()))?;
            let mut child = command(app, t, format).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| format!("couldn't start pw-record ({e})"))?;
            let live = Arc::new(Mutex::new(Live { level: Level::default(), state: TrackState::Starting, seconds: 0.0 }));
            // pw-record's last line of trouble, there once its standard error closes.
            let problem = child.stderr.take().and_then(|err| std::thread::Builder::new().name(format!("record {} errors", t.name)).spawn(move || BufReader::new(err).lines().map_while(Result::ok).last().unwrap_or_default()).ok());
            let out = child.stdout.take().expect("piped");
            let l = live.clone();
            let reader = std::thread::Builder::new().name(format!("record {}", t.name)).spawn(move || read(out, writer, l, problem)).ok();
            running.push(Running { track: t.clone(), path, child, live, reader });
        }
        Ok(Recorder { tracks: running, started: Instant::now() })
    }

    /// Each track, its file and how it's doing.
    pub fn tracks(&self) -> Vec<(Track, PathBuf, TrackState, Level)> {
        self.tracks
            .iter()
            .map(|r| {
                let (state, level) = r.live.lock().map(|l| (l.state.clone(), l.level)).unwrap_or((TrackState::Ended, Level::default()));
                (r.track.clone(), r.path.clone(), state, level)
            })
            .collect()
    }

    /// How long it's been recording.
    pub fn elapsed(&self) -> Duration {
        self.started.elapsed()
    }

    /// How much sound the longest file holds, in seconds.
    pub fn seconds(&self) -> f64 {
        self.tracks.iter().filter_map(|r| r.live.lock().ok().map(|l| l.seconds)).fold(0.0, f64::max)
    }

    /// Stop every track and finish its file. Returns the files that hold sound.
    pub fn stop(mut self) -> Vec<PathBuf> {
        for r in &mut self.tracks {
            // pw-record ends its stream and output cleanly on SIGINT.
            unsafe { libc::kill(r.child.id() as i32, libc::SIGINT) };
        }
        let deadline = Instant::now() + Duration::from_secs(3);
        for r in &mut self.tracks {
            while Instant::now() < deadline && matches!(r.child.try_wait(), Ok(None)) {
                std::thread::sleep(Duration::from_millis(20));
            }
            let _ = r.child.kill();
            let _ = r.child.wait();
            if let Some(h) = r.reader.take() {
                let _ = h.join();
            }
        }
        self.tracks.iter().filter(|r| r.live.lock().map(|l| l.seconds > 0.0).unwrap_or(false)).map(|r| r.path.clone()).collect()
    }
}

impl Drop for Recorder {
    fn drop(&mut self) {
        for r in &mut self.tracks {
            let _ = r.child.kill();
            let _ = r.child.wait();
        }
    }
}

fn command(app: &str, t: &Track, format: Format) -> Command {
    let mut props = format!("{{ application.name=\"{}\" media.name=\"{}\" node.name=\"{}\"", quote(app), quote(&t.name), quote(&format!("{app} {}", t.name).to_lowercase().replace(' ', "-")));
    if t.source == Source::Output {
        props.push_str(" stream.capture.sink=true");
    }
    props.push_str(" }");
    let mut c = Command::new("pw-record");
    c.args(["--raw", "--format", "s16", "--rate", &format.rate.to_string(), "--channels", &format.channels.to_string(), "--media-category", "Capture", "--media-role", format.role, "-P", &props]);
    if let Some(d) = &t.device {
        c.args(["--target", d]);
    }
    c.arg("-");
    c
}

fn quote(s: &str) -> String {
    s.replace(['"', '\\'], "")
}

/// Read a track's samples until pw-record ends, writing them and keeping its level.
fn read(mut out: impl Read, mut writer: Writer, live: Arc<Mutex<Live>>, problem: Option<JoinHandle<String>>) {
    let mut buf = vec![0u8; CHUNK];
    let mut odd: Option<u8> = None;
    let mut synced = Instant::now();
    loop {
        let n = match out.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => n,
        };
        let mut bytes = Vec::with_capacity(n + 1);
        bytes.extend(odd.take());
        bytes.extend_from_slice(&buf[..n]);
        if bytes.len() % 2 == 1 {
            odd = bytes.pop();
        }
        if writer.write(&bytes).is_err() {
            break;
        }
        let level = level(&bytes);
        if let Ok(mut l) = live.lock() {
            l.level = level;
            l.state = TrackState::Recording;
            l.seconds = writer.seconds();
        }
        if synced.elapsed() >= SYNC_EVERY {
            synced = Instant::now();
            let _ = writer.sync();
        }
    }
    let seconds = writer.seconds();
    let _ = writer.finish();
    // Its reason comes on standard error, which can still be on its way when the sound ends.
    let problem = if seconds == 0.0 { problem.and_then(|h| h.join().ok()).unwrap_or_default() } else { String::new() };
    if let Ok(mut l) = live.lock() {
        l.level = Level::default();
        l.state = if seconds == 0.0 { TrackState::Failed(why(&problem)) } else { TrackState::Ended };
    }
}

/// pw-record's last line of trouble, without its prefixes ("stream node 72 error: ").
fn why(line: &str) -> String {
    let l = line.rsplit_once("error: ").map(|(_, w)| w).unwrap_or(line).trim();
    if l.is_empty() { "PipeWire sent no sound".into() } else { l.to_string() }
}

/// Peak and loudness of little-endian 16-bit samples, from 0 to 1.
pub fn level(pcm: &[u8]) -> Level {
    let mut peak = 0f32;
    let mut sum = 0f64;
    let mut n = 0usize;
    for s in pcm.as_chunks::<2>().0 {
        let v = i16::from_le_bytes([s[0], s[1]]) as f32 / 32768.0;
        peak = peak.max(v.abs());
        sum += (v * v) as f64;
        n += 1;
    }
    Level { peak, rms: if n == 0 { 0.0 } else { (sum / n as f64).sqrt() as f32 } }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels() {
        let pcm: Vec<u8> = [16384i16, -16384, 16384, -16384].iter().flat_map(|v| v.to_le_bytes()).collect();
        let l = level(&pcm);
        assert!((l.peak - 0.5).abs() < 1e-6 && (l.rms - 0.5).abs() < 1e-6);
        assert_eq!(level(&[]), Level::default());
    }

    #[test]
    fn pipewire_trouble_in_words() {
        assert_eq!(why("stream node 72 error: no target node available"), "no target node available");
        assert_eq!(why(""), "PipeWire sent no sound");
    }

    #[test]
    fn the_command_asks_for_the_monitor() {
        let t = Track { name: "others".into(), source: Source::Output, device: Some("alsa_output.x".into()) };
        let c = command("Rivet Recap", &t, Format::default());
        let args: Vec<String> = c.get_args().map(|a| a.to_string_lossy().into_owned()).collect();
        let props = &args[args.iter().position(|a| a == "-P").unwrap() + 1];
        assert!(props.contains("stream.capture.sink=true") && props.contains("media.name=\"others\"") && props.contains("node.name=\"rivet-recap-others\""), "{props}");
        assert_eq!(&args[args.len() - 3..], ["--target", "alsa_output.x", "-"]);
        let mic = command("Rivet Recap", &Track { name: "you".into(), source: Source::Microphone, device: None }, Format::default());
        assert!(!mic.get_args().any(|a| a.to_string_lossy().contains("capture.sink")));
    }

    /// A stand-in pw-record on PATH sends a second of a tone, then stops on SIGINT.
    #[test]
    fn records_through_pw_record() {
        let dir = std::env::temp_dir().join(format!("rivet-capture-rec-{}", std::process::id()));
        let bin = dir.join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        let fake = bin.join("pw-record");
        let script = "#!/bin/sh\ncase \"$*\" in *nomic*) echo 'stream node 9 error: no target node available' >&2; exit 1;; esac\nhead -c 32000 /dev/urandom\nexec sleep 30\n";
        let mut w = Command::new("sh").args(["-c", "cat > \"$1\" && chmod 755 \"$1\"", "sh"]).arg(&fake).stdin(Stdio::piped()).spawn().unwrap();
        std::io::Write::write_all(&mut w.stdin.take().unwrap(), script.as_bytes()).unwrap();
        assert!(w.wait().unwrap().success());
        let path = std::env::var("PATH").unwrap_or_default();
        // Safe here: no other test in this crate reads PATH or starts a program by name.
        unsafe { std::env::set_var("PATH", format!("{}:{path}", bin.display())) };
        let tracks = [Track { name: "you".into(), source: Source::Microphone, device: Some("nomic".into()) }, Track { name: "others".into(), source: Source::Output, device: None }];
        let rec = Recorder::start(&dir.join("m"), "Rivet Recap", &tracks).unwrap();
        let t0 = Instant::now();
        // Until the tone's second is in and the track without a microphone has its outcome.
        let settled = |rec: &Recorder| rec.seconds() >= 1.0 && rec.tracks()[0].2 != TrackState::Starting;
        while !settled(&rec) && t0.elapsed() < Duration::from_secs(10) {
            std::thread::sleep(Duration::from_millis(20));
        }
        let states = rec.tracks();
        assert!(matches!(&states[0].2, TrackState::Failed(w) if w == "no target node available"), "{:?}", states[0].2);
        assert_eq!(states[1].2, TrackState::Recording);
        assert!(states[1].3.peak > 0.0);
        let kept = rec.stop();
        assert_eq!(kept, vec![dir.join("m/others.wav")]);
        assert_eq!(crate::wav::seconds(&kept[0]), Some(1.0));
    }
}
