//! An OpenAI-compatible `/audio/transcriptions`: OpenAI, Groq, or a server the person runs.
//! The key goes to curl as its config on standard input, never on a command line.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::{Transcript, clean, parse_openai};

/// Post one file. `base` is the server, such as `https://api.openai.com/v1` (no trailing slash
/// needed). `key` may be empty for a server that doesn't ask for one.
pub fn transcribe(base: &str, key: &str, model: &str, audio: &Path, language: &str, prompt: &str) -> Result<Transcript, String> {
    let base = base.trim().trim_end_matches('/');
    if base.is_empty() {
        return Err("Set the service's address in Preferences.".into());
    }
    if model.trim().is_empty() {
        return Err("Set the service's model in Preferences.".into());
    }
    let url = format!("{base}/audio/transcriptions");
    let mut cfg = format!("url = {}\n", quoted(&url));
    if !key.is_empty() {
        cfg.push_str(&format!("header = {}\n", quoted(&format!("Authorization: Bearer {key}"))));
    }
    cfg.push_str(&format!("form = {}\nform = {}\nform = {}\n", quoted(&format!("model={}", model.trim())), quoted("response_format=verbose_json"), quoted(&format!("file=@{}", audio.display()))));
    if !language.is_empty() && language != "auto" {
        cfg.push_str(&format!("form = {}\n", quoted(&format!("language={language}"))));
    }
    if !prompt.trim().is_empty() {
        cfg.push_str(&format!("form = {}\n", quoted(&format!("prompt={}", prompt.trim()))));
    }
    cfg.push_str("silent\nshow-error\nwrite-out = \"\\n%{http_code}\"\n");
    let mut child = Command::new("curl").args(["-K", "-"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|_| "Reaching the service needs curl, which isn't installed.".to_string())?;
    child.stdin.take().ok_or("no stdin")?.write_all(cfg.as_bytes()).map_err(|e| e.to_string())?;
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if !out.status.success() && out.stdout.is_empty() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(err.trim().trim_start_matches("curl: ").to_string());
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let (body, status) = text.rsplit_once('\n').unwrap_or((text.as_ref(), ""));
    let code: u16 = status.trim().parse().unwrap_or(0);
    if !(200..300).contains(&code) {
        let msg = parse_openai(body).err().unwrap_or_else(|| "The service didn't transcribe the audio.".into());
        return Err(if code == 401 { "The service refused the key. Check it in Preferences.".into() } else { format!("The service didn't transcribe the audio. {msg}") });
    }
    parse_openai(body).map(clean)
}

fn quoted(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_address_says_where_to_set_it() {
        let err = transcribe("", "", "whisper-1", Path::new("a.wav"), "en", "").unwrap_err();
        assert!(err.contains("Preferences"), "{err}");
    }
}
