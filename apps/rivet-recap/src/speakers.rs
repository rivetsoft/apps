//! Local speaker separation: pyannote segmentation 3.0 (MIT, CNRS) and 3D-Speaker's CAM++
//! `iic/speech_campplus_sv_zh-cn_16k-common` (Apache-2.0, trained on a Chinese speaker set of
//! about 200,000 speakers, not VoxCeleb). Both are downloaded on first use and checked against
//! a pinned SHA-256. sherpa-onnx runs them. Nothing is linked to PipeWire.

use std::path::{Path, PathBuf};

use sherpa_onnx::{FastClusteringConfig, OfflineSpeakerDiarization, OfflineSpeakerDiarizationConfig, OfflineSpeakerSegmentationModelConfig, OfflineSpeakerSegmentationPyannoteModelConfig, SpeakerEmbeddingExtractorConfig};

use crate::people::{assign, guess, speaker_count, Span};
use crate::transcribe::Saved;

struct File {
    name: &'static str,
    bytes: u64,
    sha256: &'static str,
    url: &'static str,
}

const SEGMENTATION: File =
    File { name: "pyannote-segmentation-3.0.onnx", bytes: 5_992_913, sha256: "220ad67ca923bef2fa91f2390c786097bf305bceb5e261d4af67b38e938e1079", url: "https://github.com/k2-fsa/sherpa-onnx/releases/download/speaker-segmentation-models/sherpa-onnx-pyannote-segmentation-3-0.tar.bz2" };
const EMBEDDING: File = File {
    name: "3dspeaker_speech_campplus_sv_zh-cn_16k-common.onnx",
    bytes: 28_281_139,
    sha256: "e6af4d4c444f3dab01d991bb9b7d5af98eb979e329f6c8880a19d5553561ed25",
    url: "https://github.com/k2-fsa/sherpa-onnx/releases/download/speaker-recongition-models/3dspeaker_speech_campplus_sv_zh-cn_16k-common.onnx",
};

fn models_dir() -> PathBuf {
    rivet_xdg::places::data_home().join("rivet-recap/models")
}

fn have(file: &File) -> Option<PathBuf> {
    let p = models_dir().join(file.name);
    (std::fs::metadata(&p).map(|m| m.len() == file.bytes).unwrap_or(false)).then_some(p)
}

fn fetch(file: &File) -> Result<PathBuf, String> {
    if let Some(p) = have(file) {
        return Ok(p);
    }
    let dir = models_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let tmp = dir.join(format!("{}.part", file.name));
    let status = std::process::Command::new("curl").args(["-fsSL", "--retry", "2", "-o", &tmp.to_string_lossy(), file.url]).status().map_err(|_| "Downloading a model needs curl, which isn't installed.".to_string())?;
    if !status.success() {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("Couldn't download {}.", file.name));
    }
    let ready = if file.url.ends_with(".tar.bz2") { extract_onnx(&tmp, &dir.join(file.name))? } else { tmp };
    let got = sha256(&ready)?;
    if got != file.sha256 || std::fs::metadata(&ready).map(|m| m.len()).unwrap_or(0) != file.bytes {
        let _ = std::fs::remove_file(&ready);
        return Err("The downloaded model didn't match its checksum, so it was deleted.".into());
    }
    let dest = dir.join(file.name);
    if ready != dest {
        std::fs::rename(&ready, &dest).map_err(|e| e.to_string())?;
    }
    Ok(dest)
}

fn extract_onnx(tar: &Path, dest: &Path) -> Result<PathBuf, String> {
    let status = std::process::Command::new("tar").args(["-xjf", &tar.to_string_lossy(), "-C", &tar.parent().unwrap_or(Path::new(".")).to_string_lossy(), "--strip-components=1", "--wildcards", "*/model.onnx"]).status().map_err(|_| "Unpacking the segmentation model needs tar.".to_string())?;
    let _ = std::fs::remove_file(tar);
    if !status.success() {
        return Err("Couldn't unpack the segmentation model.".into());
    }
    let unpacked = tar.parent().unwrap_or(Path::new(".")).join("model.onnx");
    std::fs::rename(&unpacked, dest).map_err(|e| e.to_string())?;
    Ok(dest.to_path_buf())
}

fn sha256(path: &Path) -> Result<String, String> {
    let out = std::process::Command::new("sha256sum").arg(path).output().map_err(|_| "Checking a download needs sha256sum, which isn't installed.".to_string())?;
    if !out.status.success() {
        return Err("The download couldn't be checked.".into());
    }
    String::from_utf8_lossy(&out.stdout).split_whitespace().next().map(|s| s.to_string()).ok_or_else(|| "The download couldn't be checked.".into())
}

/// 16-bit mono samples after the 44-byte header our recorder writes.
fn samples(path: &Path) -> Result<Vec<f32>, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    if bytes.len() < 46 {
        return Err("The recording is too short to separate speakers.".into());
    }
    let mut out = Vec::with_capacity((bytes.len() - 44) / 2);
    let mut i = 44;
    while i + 1 < bytes.len() {
        let s = i16::from_le_bytes([bytes[i], bytes[i + 1]]);
        out.push(s as f32 / 32768.0);
        i += 2;
    }
    Ok(out)
}

/// Separate speakers on the others' track and label the transcript. Returns the guesses.
pub fn separate(dir: &Path, invitees: &[String], you: &str) -> Result<Vec<crate::people::Guess>, String> {
    let wav = dir.join("others.wav");
    if !wav.is_file() {
        return Ok(Vec::new());
    }
    let seg = fetch(&SEGMENTATION)?;
    let emb = fetch(&EMBEDDING)?;
    let count = speaker_count(invitees, you);
    let config = OfflineSpeakerDiarizationConfig {
        segmentation: OfflineSpeakerSegmentationModelConfig { pyannote: OfflineSpeakerSegmentationPyannoteModelConfig { model: Some(seg.display().to_string()), ..Default::default() }, ..Default::default() },
        embedding: SpeakerEmbeddingExtractorConfig { model: Some(emb.display().to_string()), ..Default::default() },
        clustering: FastClusteringConfig { num_clusters: count.map(|n| n as i32).unwrap_or(-1), ..Default::default() },
        ..Default::default()
    };
    let sd = OfflineSpeakerDiarization::create(&config).ok_or("Couldn't start speaker separation.")?;
    let audio = samples(&wav)?;
    let result = sd.process(&audio).ok_or("Speaker separation didn't finish.")?;
    let spans: Vec<Span> = result.sort_by_start_time().into_iter().map(|s| Span { start_ms: (s.start * 1000.0) as u64, end_ms: (s.end * 1000.0) as u64, speaker: s.speaker.max(0) as u32 }).collect();
    let mut saved = Saved::load(dir).unwrap_or_default();
    assign(&mut saved.others, &spans);
    let guesses = guess(&saved.others, invitees);
    saved.phase = "naming".into();
    saved.save(dir);
    let _ = std::fs::write(dir.join("guesses.json"), serde_json::to_string(&guesses.iter().map(|g| serde_json::json!({"speaker": g.speaker, "name": g.name, "cue": g.cue})).collect::<Vec<_>>()).unwrap_or_else(|_| "[]".into()));
    Ok(guesses)
}

/// Apply confirmed names, then the note can be written.
pub fn confirm(dir: &Path, names: &[(String, String)]) {
    let Some(mut saved) = Saved::load(dir) else { return };
    for line in saved.you.iter_mut().chain(saved.others.iter_mut()) {
        let Some((_, name)) = names.iter().find(|(speaker, _)| speaker == &line.speaker) else { continue };
        let name = name.trim();
        if name.is_empty() {
            continue;
        }
        line.speaker = name.to_string();
    }
    saved.phase = "named".into();
    saved.save(dir);
}
