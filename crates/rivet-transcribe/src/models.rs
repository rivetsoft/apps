//! Whisper models, downloaded on request and checked against a pinned SHA-256.

use std::path::{Path, PathBuf};

/// A model Recap knows how to fetch.
pub struct Model {
    /// `base.en`, the name in settings.
    pub id: &'static str,
    /// What the window shows.
    pub label: &'static str,
    /// The file's name.
    pub file: &'static str,
    pub bytes: u64,
    pub sha256: &'static str,
    /// Where it is fetched from.
    pub url: &'static str,
}

pub const MODELS: &[Model] = &[
    Model { id: "base.en", label: "Base, English", file: "ggml-base.en.bin", bytes: 147_964_211, sha256: "a03779c86df3323075f5e796cb2ce5029f00ec8869eee3fdfb897afe36c6d002", url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base.en.bin" },
    Model { id: "small.en", label: "Small, English", file: "ggml-small.en.bin", bytes: 487_614_201, sha256: "c6138d6d58ecc8322097e0f987c32f1be8bb0a18532a3f88f734d1bbf9c41e5d", url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small.en.bin" },
];

pub fn get(id: &str) -> Option<&'static Model> {
    MODELS.iter().find(|m| m.id == id)
}

/// A size in a few words: "141 MB".
pub fn size_words(bytes: u64) -> String {
    format!("{} MB", (bytes as f64 / 1_000_000.0).round() as u64)
}

/// The model file, if it's here and the right size. A short or cut-off download doesn't count.
pub fn have(dir: &Path, model: &Model) -> Option<PathBuf> {
    let p = dir.join(model.file);
    (std::fs::metadata(&p).map(|m| m.len() == model.bytes).unwrap_or(false)).then_some(p)
}

/// Download `model` into `dir`, calling `progress` with 0.0 to 1.0. A file already the right
/// size is left as it is.
pub fn download(dir: &Path, model: &Model, progress: &dyn Fn(f32)) -> Result<PathBuf, String> {
    if let Some(p) = have(dir, model) {
        progress(1.0);
        return Ok(p);
    }
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let tmp = dir.join(format!("{}.part", model.file));
    let mut child = std::process::Command::new("curl")
        .args(["-fsSL", "--retry", "2", "-o", &tmp.to_string_lossy(), model.url])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|_| "Downloading a model needs curl, which isn't installed.".to_string())?;
    // curl writes the file; poll its size for progress until it ends.
    loop {
        let n = std::fs::metadata(&tmp).map(|m| m.len()).unwrap_or(0);
        progress((n as f32 / model.bytes as f32).clamp(0.0, 0.99));
        if child.try_wait().map_err(|e| e.to_string())?.is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        let _ = std::fs::remove_file(&tmp);
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(err.lines().next().unwrap_or("The model couldn't be downloaded.").trim_start_matches("curl: ").to_string());
    }
    let got = sha256(&tmp)?;
    if got != model.sha256 {
        let _ = std::fs::remove_file(&tmp);
        return Err("The downloaded model didn't match its checksum, so it was deleted.".into());
    }
    let dest = dir.join(model.file);
    std::fs::rename(&tmp, &dest).map_err(|e| e.to_string())?;
    progress(1.0);
    Ok(dest)
}

fn sha256(path: &Path) -> Result<String, String> {
    let out = std::process::Command::new("sha256sum").arg(path).output().map_err(|_| "Checking a download needs sha256sum, which isn't installed.".to_string())?;
    if !out.status.success() {
        return Err("The download couldn't be checked.".into());
    }
    let text = String::from_utf8_lossy(&out.stdout);
    text.split_whitespace().next().map(|s| s.to_string()).ok_or_else(|| "The download couldn't be checked.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes() {
        assert_eq!(size_words(147_964_211), "148 MB");
        assert!(get("base.en").is_some() && get("nope").is_none());
    }
}
