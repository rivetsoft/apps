//! Turning a meeting's two tracks into a transcript, on a thread of its own so recording never
//! waits. The live pass uses the smaller model on each new stretch; after Stop the better model
//! runs over each whole track and replaces the live lines. The result is `transcript.json` in
//! the meeting's folder, which the window reads.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};

use rivet_transcribe::{Segment, Transcript, echo, models, openai, services, whisper};

use crate::settings::Settings;

/// How often a new stretch is sent, and how much sound it needs before it's worth sending.
const LIVE_EVERY_MS: u64 = 20_000;
/// A stretch quieter than this is silence, not speech.
const QUIET: f32 = 0.008;

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
    /// A name, when one has been given. Empty until then.
    pub speaker: String,
}

impl Line {
    fn from(s: &Segment) -> Line {
        Line { start_ms: s.start_ms, end_ms: s.end_ms, text: s.text.clone(), speaker: s.speaker.clone() }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Saved {
    /// `live`, `final` or `failed`.
    pub phase: String,
    pub progress: f32,
    pub problem: String,
    pub you: Vec<Line>,
    pub others: Vec<Line>,
    covered_you: u64,
    covered_others: u64,
}

impl Default for Saved {
    fn default() -> Self {
        Saved { phase: "live".into(), progress: 0.0, problem: String::new(), you: Vec::new(), others: Vec::new(), covered_you: 0, covered_others: 0 }
    }
}

impl Saved {
    pub fn path(dir: &Path) -> PathBuf {
        dir.join("transcript.json")
    }

    pub fn load(dir: &Path) -> Option<Saved> {
        let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(Self::path(dir)).ok()?).ok()?;
        let lines = |k: &str| {
            v[k].as_array()
                .into_iter()
                .flatten()
                .map(|l| Line { start_ms: l["start_ms"].as_u64().unwrap_or(0), end_ms: l["end_ms"].as_u64().unwrap_or(0), text: l["text"].as_str().unwrap_or("").to_string(), speaker: l["speaker"].as_str().unwrap_or("").to_string() })
                .filter(|l| !l.text.is_empty())
                .collect()
        };
        Some(Saved {
            phase: v["phase"].as_str().unwrap_or("live").to_string(),
            progress: v["progress"].as_f64().unwrap_or(0.0) as f32,
            problem: v["problem"].as_str().unwrap_or("").to_string(),
            you: lines("you"),
            others: lines("others"),
            covered_you: v["covered_you"].as_u64().unwrap_or(0),
            covered_others: v["covered_others"].as_u64().unwrap_or(0),
        })
    }

    pub fn save(&self, dir: &Path) {
        let line = |l: &Line| serde_json::json!({"start_ms": l.start_ms, "end_ms": l.end_ms, "text": l.text, "speaker": l.speaker});
        let v = serde_json::json!({
            "phase": self.phase, "progress": self.progress, "problem": self.problem,
            "you": self.you.iter().map(line).collect::<Vec<_>>(),
            "others": self.others.iter().map(line).collect::<Vec<_>>(),
            "covered_you": self.covered_you, "covered_others": self.covered_others,
        });
        let _ = std::fs::write(Self::path(dir), v.to_string());
    }

    /// Both tracks, in the order they were said.
    pub fn merged(&self) -> Vec<(String, Line)> {
        let who = |fallback: &str, l: &Line| if l.speaker.is_empty() { fallback.to_string() } else { l.speaker.clone() };
        let mut all: Vec<(String, Line)> = self.you.iter().cloned().map(|l| (who("You", &l), l)).chain(self.others.iter().cloned().map(|l| (who("Others", &l), l))).collect();
        all.sort_by_key(|(_, l)| l.start_ms);
        all
    }
}

pub fn models_dir() -> PathBuf {
    rivet_xdg::places::data_home().join("rivet-recap/models")
}

pub enum Work {
    /// Transcribe any new stretch of a meeting still recording.
    Tick(PathBuf),
    /// The better model, over each whole track.
    Final(PathBuf),
}

/// A thread that transcribes one meeting at a time.
pub fn start() -> Sender<Work> {
    let (tx, rx) = channel();
    std::thread::Builder::new().name("recap transcribe".into()).spawn(move || run(rx)).ok();
    tx
}

fn run(rx: Receiver<Work>) {
    while let Ok(work) = rx.recv() {
        // A tick that arrived while a final pass ran is stale; take the newest waiting job.
        let work = latest(work, &rx);
        match work {
            Work::Tick(dir) => live(&dir),
            Work::Final(dir) => final_pass(&dir),
        }
    }
}

fn latest(mut work: Work, rx: &Receiver<Work>) -> Work {
    while let Ok(next) = rx.try_recv() {
        work = match (work, next) {
            (Work::Final(d), Work::Tick(_)) => Work::Final(d),
            (_, next) => next,
        };
    }
    work
}

fn live(dir: &Path) {
    let s = Settings::load();
    let mut saved = Saved::load(dir).unwrap_or_default();
    if saved.phase == "final" {
        return;
    }
    for (name, covered) in [("you", saved.covered_you), ("others", saved.covered_others)] {
        let wav = dir.join(format!("{name}.wav"));
        let secs = rivet_capture::wav::seconds(&wav).unwrap_or(0.0);
        let have_ms = (secs * 1000.0) as u64;
        if have_ms < covered + LIVE_EVERY_MS {
            continue;
        }
        let from = covered;
        let to = have_ms.saturating_sub(500);
        if rivet_capture::wav::rms(&wav, from, to).unwrap_or(0.0) < QUIET {
            set_covered(&mut saved, name, to);
            continue;
        }
        match one(&s, &wav, &s.live_model, from) {
            Ok(t) => {
                push(&mut saved, name, &t);
                set_covered(&mut saved, name, to);
                saved.problem.clear();
                saved.phase = "live".into();
            }
            Err(e) => {
                saved.problem = e;
                saved.phase = "failed".into();
                saved.save(dir);
                return;
            }
        }
    }
    saved.save(dir);
}

fn final_pass(dir: &Path) {
    let s = Settings::load();
    let mut saved = Saved::load(dir).unwrap_or_default();
    saved.phase = "live".into();
    saved.progress = 0.05;
    saved.problem.clear();
    saved.save(dir);
    let mut you = Vec::new();
    let mut others = Vec::new();
    for (i, (name, into)) in [("you", &mut you), ("others", &mut others)].into_iter().enumerate() {
        let wav = dir.join(format!("{name}.wav"));
        if !wav.is_file() {
            continue;
        }
        match one(&s, &wav, &s.final_model, 0) {
            Ok(t) => *into = t.segments.iter().map(Line::from).collect(),
            Err(e) => {
                saved.problem = e;
                saved.phase = "failed".into();
                saved.progress = 0.0;
                saved.save(dir);
                return;
            }
        }
        saved.progress = if i == 0 { 0.5 } else { 0.9 };
        saved.save(dir);
    }
    let you_seg: Vec<Segment> = you.iter().map(line_seg).collect();
    let others_seg: Vec<Segment> = others.iter().map(line_seg).collect();
    saved.you = echo::drop_echo(&you_seg, &others_seg).iter().map(Line::from).collect();
    saved.others = others;
    saved.phase = "final".into();
    saved.progress = 1.0;
    saved.save(dir);
    let s = Settings::load();
    if saved.others.iter().any(|l| !l.speaker.is_empty()) {
        crate::people::apply(&mut saved, &s.your_name, 0);
        saved.save(dir);
        crate::note::publish(dir);
        return;
    }
    if s.separate_speakers {
        let invitees = crate::meeting::Meeting::load(dir).map(|m| crate::people::split_names(&m.people)).unwrap_or_default();
        match crate::speakers::separate(dir, &invitees, &s.your_name) {
            Ok(_) => return,
            Err(e) => {
                let mut again = Saved::load(dir).unwrap_or(saved);
                crate::people::apply(&mut again, &s.your_name, 4);
                again.problem = e;
                again.phase = "naming".into();
                again.save(dir);
                return;
            }
        }
    }
    crate::note::publish(dir);
}

fn set_covered(saved: &mut Saved, name: &str, ms: u64) {
    if name == "you" { saved.covered_you = ms } else { saved.covered_others = ms }
}

fn push(saved: &mut Saved, name: &str, t: &Transcript) {
    let lines = if name == "you" { &mut saved.you } else { &mut saved.others };
    lines.extend(t.segments.iter().map(Line::from));
}

fn line_seg(l: &Line) -> Segment {
    Segment { start_ms: l.start_ms, end_ms: l.end_ms, text: l.text.clone(), speaker: l.speaker.clone() }
}

fn one(s: &Settings, wav: &Path, model_id: &str, offset_ms: u64) -> Result<Transcript, String> {
    let slice = if offset_ms == 0 {
        None
    } else {
        let secs = rivet_capture::wav::seconds(wav).unwrap_or(0.0);
        let to = (secs * 1000.0) as u64;
        let dest = wav.with_extension(format!("slice-{offset_ms}.wav"));
        if !rivet_capture::wav::slice(wav, offset_ms, to, &dest).map_err(|e| e.to_string())? {
            return Ok(Transcript::default());
        }
        Some(dest)
    };
    let audio = slice.as_deref().unwrap_or(wav);
    let t = match s.transcriber.as_str() {
        "openai" => {
            let key = transcription_key("openai");
            openai::transcribe(&s.openai_base, &key, &s.openai_model, audio, &s.language, &s.prompt)
        }
        "deepgram" | "assemblyai" | "elevenlabs" => {
            let ask = services::Ask { key: &transcription_key(&s.transcriber), audio, language: &s.language, speakers: None };
            match s.transcriber.as_str() {
                "deepgram" => services::deepgram(&ask),
                "assemblyai" => services::assemblyai(&ask),
                _ => services::elevenlabs(&ask),
            }
        }
        _ => {
            let program = whisper_program(s)?;
            let model = model_file(model_id)?;
            whisper::transcribe(&whisper::Ask { program: &program, model: &model, audio, language: &s.language, prompt: &s.prompt, threads: std::thread::available_parallelism().map(|n| n.get() as u32).unwrap_or(2).min(4) })
        }
    };
    if let Some(p) = &slice {
        let _ = std::fs::remove_file(p);
    }
    t.map(|t| rivet_transcribe::clean(rivet_transcribe::shift(t, offset_ms)))
}

/// The key for a transcription service. An OpenAI-compatible server still finds a key saved
/// before each service had its own.
pub fn transcription_key(provider: &str) -> String {
    let specific = [("service", "rivet-recap"), ("kind", "transcription"), ("provider", provider)];
    if let Some(k) = rivet_xdg::keyring::lookup(&specific)
        && !k.is_empty()
    {
        return k;
    }
    if provider == "openai" { rivet_xdg::keyring::lookup(&[("service", "rivet-recap"), ("kind", "transcription")]).unwrap_or_default() } else { String::new() }
}

pub fn have_key(provider: &str) -> bool {
    !transcription_key(provider).is_empty()
}

fn whisper_program(s: &Settings) -> Result<PathBuf, String> {
    if !s.whisper_program.is_empty() {
        return Ok(PathBuf::from(&s.whisper_program));
    }
    whisper::find().ok_or_else(|| "Install whisper-cpp to transcribe on this computer, or choose a service.".into())
}

fn model_file(id: &str) -> Result<PathBuf, String> {
    let model = models::get(id).ok_or_else(|| format!("Unknown model {id}"))?;
    models::have(&models_dir(), model).ok_or_else(|| format!("Download the {} model in Preferences. It's {}.", model.label, models::size_words(model.bytes)))
}

/// Ask the worker for a live stretch. Safe to call often; it does nothing while one is running
/// only in the sense that the worker takes one job at a time.
pub fn tick(tx: &Sender<Work>, dir: &Path) {
    let _ = tx.send(Work::Tick(dir.to_path_buf()));
}

pub fn finish(tx: &Sender<Work>, dir: &Path) {
    let _ = tx.send(Work::Final(dir.to_path_buf()));
}

/// A clock time for a transcript line: "12:04".
pub fn stamp(ms: u64) -> String {
    let s = ms / 1000;
    format!("{}:{:02}", s / 60, s % 60)
}

/// Sample lines for checks.
pub fn sample() -> Saved {
    let line = |start, end, text: &str| Line { start_ms: start, end_ms: end, text: text.into(), speaker: String::new() };
    Saved {
        phase: "live".into(),
        progress: 0.0,
        problem: String::new(),
        others: vec![line(700_000, 712_000, "Let's start with the beta."), line(721_000, 734_000, "I'll send them the pricing today.")],
        you: vec![line(712_000, 720_000, "Friday works if legal signs off.")],
        covered_you: 734_000,
        covered_others: 734_000,
    }
}

/// A long meeting for checks: 60 lines, many of them long, as a real recording gives.
pub fn long_sample() -> Saved {
    const SAID: [&str; 10] = [
        "Okay, the estimate for the warehouse project has been approved, so we need to get started on that work whenever the team has room, ideally before the end of the month.",
        "And then, how are we feeling about the scanner testing and the other things you were looking at last week?",
        "Mostly good.",
        "The scanners pair fine, but two of them drop the connection after about an hour, and we still don't know whether that's the firmware or the access points on the loading dock.",
        "Can we get the vendor on a call for that?",
        "I asked on Tuesday. They said Thursday at the earliest, and they want logs from both units first, so I'll pull those tomorrow morning and send them over before lunch.",
        "Right.",
        "For the rollout itself I'd rather start with one shift, see what breaks, and only then move the second and third shifts over, because the night crew has nobody on call if it goes wrong.",
        "That works for me. Let's write that down as the plan and check in again next week.",
        "One more thing: the label printers need the new templates, and someone has to own that, otherwise it slips again like it did in October.",
    ];
    let mut s = Saved { phase: "final".into(), progress: 1.0, ..Saved::default() };
    let mut at = 0;
    for i in 0..60 {
        let text = SAID[(i * 7) % SAID.len()];
        let ms = 2_000 + text.len() as u64 * 55;
        let speaker = ["Speaker 1", "Speaker 2", "", "Speaker 1"][i % 4];
        let line = Line { start_ms: at, end_ms: at + ms, text: text.into(), speaker: speaker.into() };
        if speaker.is_empty() {
            s.you.push(line);
        } else {
            s.others.push(line);
        }
        at += ms + 1_500;
    }
    s.covered_you = at;
    s.covered_others = at;
    s
}
