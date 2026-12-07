//! Who spoke. The microphone track is you. The others' track is split into speakers by gaps,
//! and the calendar's invitees are the names on offer.
//!
//! Voiceprints, when turned on, are a file per person under `voices/`. The embedding model
//! Recap would download for them is 3D-Speaker's CAM++ `iic/speech_campplus_sv_zh-cn_16k-common`:
//! Apache-2.0 on its model card, trained on a Chinese speaker set of about 200,000 speakers,
//! not on VoxCeleb. The English weights (`speech_campplus_sv_en_voxceleb_16k`) are not used.
//! VoxCeleb's metadata is CC BY-SA 4.0, the audio is celebrity speech from YouTube and is no
//! longer distributed by the dataset site, and an Apache-2.0 claim on those weights is the
//! toolkit's license, not a clear grant to download them into a desktop app.

use std::path::PathBuf;

use crate::transcribe::{Line, Saved};

/// The model a later voiceprint download uses, and why it is this one.
/// The embedding model a voiceprint download uses, and its license. Kept here so the choice
/// is in the program, not only in the docs.
#[allow(dead_code)]
pub const EMBEDDING_MODEL: &str = "iic/speech_campplus_sv_zh-cn_16k-common";
#[allow(dead_code)]
pub const EMBEDDING_LICENSE: &str = "Apache-2.0";

/// A gap this long on the others' track starts the next speaker.
const GAP_MS: u64 = 8_000;

/// Label the tracks. `speakers` is how many people, besides you, to look for. Zero leaves
/// the others' track as one speaker.
pub fn apply(saved: &mut Saved, you: &str, speakers: usize) {
    let you = you.trim();
    if !you.is_empty() {
        for line in &mut saved.you {
            if line.speaker.is_empty() {
                line.speaker = you.to_string();
            }
        }
    }
    if speakers == 0 {
        return;
    }
    label_gaps(&mut saved.others, speakers, GAP_MS);
}

/// Split lines into Speaker 1, Speaker 2, … A gap of `gap_ms` or more moves to the next
/// speaker, wrapping so a long pause doesn't invent a new person past `speakers`.
pub fn label_gaps(lines: &mut [Line], speakers: usize, gap_ms: u64) {
    if lines.is_empty() || speakers == 0 {
        return;
    }
    let mut n = 0usize;
    let mut prev = lines[0].end_ms;
    for (i, line) in lines.iter_mut().enumerate() {
        if i > 0 && line.start_ms.saturating_sub(prev) >= gap_ms {
            n = (n + 1) % speakers;
        }
        if line.speaker.is_empty() {
            line.speaker = format!("Speaker {}", n + 1);
        }
        prev = line.end_ms;
    }
}

/// Names from a calendar line stored as `A|B`.
pub fn split_names(stored: &str) -> Vec<String> {
    stored.split('|').map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).collect()
}

pub fn join_names(names: &[String]) -> String {
    names.iter().map(|s| s.replace('|', " ")).collect::<Vec<_>>().join("|")
}

pub fn voices_dir() -> PathBuf {
    rivet_xdg::places::data_home().join("rivet-recap/voices")
}

/// Saved voices, by the name of the file.
pub fn voices() -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(voices_dir())
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            (p.extension().is_some_and(|x| x == "voice")).then(|| p.file_stem().map(|s| s.to_string_lossy().into_owned())).flatten()
        })
        .collect();
    v.sort();
    v
}

pub fn delete_voice(name: &str) -> Result<(), String> {
    let Some(path) = voice_path(name) else { return Err("That voice can't be deleted.".into()) };
    if path.is_file() {
        std::fs::remove_file(&path).map_err(|e| format!("Couldn't delete {name} ({e})"))?;
    }
    Ok(())
}

pub fn delete_all_voices() {
    if let Ok(read) = std::fs::read_dir(voices_dir()) {
        for e in read.flatten() {
            if e.path().extension().is_some_and(|x| x == "voice") {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
}

/// Whether a saved voice file is one Recap wrote: a name and nothing else executable.
pub fn voice_path(name: &str) -> Option<PathBuf> {
    let name = name.trim();
    if name.is_empty() || name.contains('/') || name.contains("..") {
        return None;
    }
    Some(voices_dir().join(format!("{name}.voice")))
}

/// The event happening now, from 10 minutes before it starts until it ends.
pub fn happening(now: chrono::DateTime<chrono::Local>) -> Option<(String, Vec<String>)> {
    let store = rivet_cal::Store::open(&rivet_cal::default_root());
    let day = now.date_naive();
    let t = now.naive_local();
    let mut best: Option<(chrono::NaiveDateTime, String, Vec<String>)> = None;
    for o in store.occurrences(day, day + chrono::Duration::days(1), &[]) {
        let open = o.start - chrono::Duration::minutes(10);
        if t < open || t >= o.end {
            continue;
        }
        let Some(ev) = store.event(&o) else { continue };
        let title = ev.summary.trim().to_string();
        if title.is_empty() {
            continue;
        }
        if best.as_ref().is_none_or(|(start, _, _)| o.start > *start) {
            best = Some((o.start, title, ev.attendees()));
        }
    }
    best.map(|(_, title, people)| (title, people))
}

/// Apps Recap never asks about, from the settings line.
pub fn ignored(list: &str) -> Vec<String> {
    list.split(',').map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).collect()
}

pub fn ignore_add(list: &str, app: &str) -> String {
    let mut apps = ignored(list);
    if !apps.iter().any(|a| a.eq_ignore_ascii_case(app)) {
        apps.push(app.to_string());
    }
    apps.join(", ")
}

/// A stream Recap should offer to record: an input that isn't ignored, held `held` already.
pub fn offer<'a>(streams: &'a [rivet_capture::Stream], ignored: &[String], held: &[(u32, std::time::Instant)], wait: std::time::Duration) -> Option<&'a rivet_capture::Stream> {
    let now = std::time::Instant::now();
    streams.iter().filter(|s| s.input).filter(|s| !ignored.iter().any(|a| a.eq_ignore_ascii_case(&s.app))).find(|s| held.iter().any(|(id, since)| *id == s.id && now.duration_since(*since) >= wait))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(start: u64, end: u64, text: &str) -> Line {
        Line { start_ms: start, end_ms: end, text: text.into(), speaker: String::new() }
    }

    #[test]
    fn gaps_make_speakers_and_wrap() {
        let mut lines = vec![line(0, 1_000, "Morning."), line(2_000, 3_000, "The beta."), line(20_000, 21_000, "Pricing."), line(40_000, 41_000, "Friday.")];
        label_gaps(&mut lines, 2, 8_000);
        assert_eq!(lines[0].speaker, "Speaker 1");
        assert_eq!(lines[1].speaker, "Speaker 1");
        assert_eq!(lines[2].speaker, "Speaker 2");
        assert_eq!(lines[3].speaker, "Speaker 1");
    }

    #[test]
    fn your_name_is_on_your_lines() {
        let mut saved = Saved::default();
        saved.you = vec![line(0, 1_000, "Friday works.")];
        apply(&mut saved, "Aaron", 1);
        assert_eq!(saved.you[0].speaker, "Aaron");
    }

    #[test]
    fn names_round_trip_and_an_app_is_added_once() {
        assert_eq!(split_names(&join_names(&["Sam Ortiz".into(), "Kit".into()])), vec!["Sam Ortiz".to_string(), "Kit".to_string()]);
        assert_eq!(ignore_add("Zoom", "zoom"), "Zoom");
        assert_eq!(ignore_add("Zoom", "Firefox"), "Zoom, Firefox");
        assert_eq!(EMBEDDING_LICENSE, "Apache-2.0");
        assert!(EMBEDDING_MODEL.contains("zh-cn"));
        assert!(voice_path("../x").is_none());
    }
}
