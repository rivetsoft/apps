//! whisper.cpp, run as `whisper-cli`. The program is the distro's; this never links its library.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::{Transcript, clean, parse_whisper};

/// `whisper-cli` on PATH, or None.
pub fn find() -> Option<PathBuf> {
    std::env::var_os("PATH").and_then(|path| std::env::split_paths(&path).map(|d| d.join("whisper-cli")).find(|p| p.is_file()))
}

/// What to ask whisper.cpp for.
pub struct Ask<'a> {
    pub program: &'a Path,
    pub model: &'a Path,
    pub audio: &'a Path,
    /// `en`, or `auto`.
    pub language: &'a str,
    /// Names and words to listen for, as the initial prompt.
    pub prompt: &'a str,
    pub threads: u32,
}

/// Transcribe one file. Takes as long as the model needs, so call it on a thread.
pub fn transcribe(ask: &Ask) -> Result<Transcript, String> {
    if !ask.program.is_file() {
        return Err("Install whisper-cpp to transcribe on this computer, or choose a service.".into());
    }
    if !ask.model.is_file() {
        return Err("The transcription model isn't downloaded yet.".into());
    }
    let dir = std::env::temp_dir().join(format!("rivet-transcribe-{}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let out = dir.join(format!("out-{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0)));
    let mut cmd = Command::new(ask.program);
    cmd.args(["-m", &ask.model.to_string_lossy(), "-f", &ask.audio.to_string_lossy(), "-t", &ask.threads.max(1).to_string(), "-l", if ask.language.is_empty() { "auto" } else { ask.language }, "-oj", "-of", &out.to_string_lossy(), "-np"]);
    if !ask.prompt.trim().is_empty() {
        cmd.args(["--prompt", ask.prompt.trim()]);
    }
    let run = cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped()).output().map_err(|e| format!("couldn't run whisper-cli ({e})"))?;
    let json_path = PathBuf::from(format!("{}.json", out.display()));
    let json = match std::fs::read_to_string(&json_path) {
        Ok(j) => j,
        Err(_) => {
            let err = String::from_utf8_lossy(&run.stderr);
            let line = err.lines().find(|l| !l.trim().is_empty()).unwrap_or("whisper.cpp didn't write a transcript");
            return Err(line.to_string());
        }
    };
    let _ = std::fs::remove_file(&json_path);
    if !run.status.success() && json.trim().is_empty() {
        return Err("whisper.cpp didn't finish the transcript.".into());
    }
    parse_whisper(&json).map(clean)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_program_says_what_to_install() {
        let err = transcribe(&Ask { program: Path::new("/no/whisper-cli"), model: Path::new("/no/model"), audio: Path::new("/no/a.wav"), language: "en", prompt: "", threads: 1 }).unwrap_err();
        assert!(err.contains("whisper-cpp"), "{err}");
    }
}
