//! Turning recorded speech into text, with no user interface.
//!
//! - [`whisper`] runs whisper.cpp's `whisper-cli` on a WAV file. Models are downloaded on request
//!   into a folder the app names, checked against a pinned SHA-256.
//! - [`openai`] posts a file to any OpenAI-compatible `/audio/transcriptions` (OpenAI, Groq, a
//!   server the person runs). The key goes to curl on its input, never on a command line.
//! - [`echo`] drops the microphone's copy of what the speakers already played.
//!
//! Calls that wait (a model download, a transcription) are for a thread of the caller's.

pub mod echo;
pub mod models;
pub mod openai;
pub mod whisper;

use serde_json::Value;

/// One stretch of speech.
#[derive(Clone, Debug, PartialEq)]
pub struct Segment {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
}

/// A transcript of one file.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Transcript {
    pub language: String,
    pub segments: Vec<Segment>,
}

impl Transcript {
    /// The words, with sound tags such as "(music)" left out.
    pub fn text(&self) -> String {
        self.segments.iter().map(|s| s.text.as_str()).filter(|t| !is_sound_tag(t)).collect::<Vec<_>>().join(" ")
    }
}

/// A bracketed sound label and nothing else: "(dramatic music)", "[silence]".
pub fn is_sound_tag(text: &str) -> bool {
    let t = text.trim();
    (t.starts_with('(') && t.ends_with(')')) || (t.starts_with('[') && t.ends_with(']'))
}

/// Drop sound tags and empty lines. Times stay as the provider gave them.
pub fn clean(mut t: Transcript) -> Transcript {
    t.segments.retain(|s| !s.text.trim().is_empty() && !is_sound_tag(&s.text));
    for s in &mut t.segments {
        s.text = s.text.trim().to_string();
    }
    t
}

/// whisper.cpp's `-oj` file.
pub fn parse_whisper(json: &str) -> Result<Transcript, String> {
    let v: Value = serde_json::from_str(json).map_err(|e| format!("the transcript couldn't be read ({e})"))?;
    let language = v["result"]["language"].as_str().unwrap_or("").to_string();
    let mut segments = Vec::new();
    for row in v["transcription"].as_array().into_iter().flatten() {
        let text = row["text"].as_str().unwrap_or("").trim().to_string();
        if text.is_empty() {
            continue;
        }
        let start = row["offsets"]["from"].as_u64().unwrap_or(0);
        let end = row["offsets"]["to"].as_u64().unwrap_or(start);
        segments.push(Segment { start_ms: start, end_ms: end, text });
    }
    Ok(Transcript { language, segments })
}

/// An OpenAI-compatible `verbose_json` answer.
pub fn parse_openai(json: &str) -> Result<Transcript, String> {
    let v: Value = serde_json::from_str(json).map_err(|e| format!("the transcript couldn't be read ({e})"))?;
    if let Some(err) = v["error"]["message"].as_str() {
        return Err(err.to_string());
    }
    let language = v["language"].as_str().unwrap_or("").to_string();
    let mut segments = Vec::new();
    if let Some(rows) = v["segments"].as_array() {
        for row in rows {
            let text = row["text"].as_str().unwrap_or("").trim().to_string();
            if text.is_empty() {
                continue;
            }
            let start = (row["start"].as_f64().unwrap_or(0.0) * 1000.0) as u64;
            let end = (row["end"].as_f64().unwrap_or(0.0) * 1000.0) as u64;
            segments.push(Segment { start_ms: start, end_ms: end.max(start), text });
        }
    } else if let Some(text) = v["text"].as_str() {
        let text = text.trim().to_string();
        if !text.is_empty() {
            segments.push(Segment { start_ms: 0, end_ms: 0, text });
        }
    }
    Ok(Transcript { language, segments })
}

/// Shift every time by `offset_ms`, for a slice cut from a longer recording.
pub fn shift(mut t: Transcript, offset_ms: u64) -> Transcript {
    for s in &mut t.segments {
        s.start_ms += offset_ms;
        s.end_ms += offset_ms;
    }
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_whisper_and_drops_sound_tags() {
        let json = r#"{"result":{"language":"en"},"transcription":[
            {"offsets":{"from":0,"to":11000},"text":" And so my fellow Americans."},
            {"offsets":{"from":11000,"to":12000},"text":" (dramatic music)"}
        ]}"#;
        let t = clean(parse_whisper(json).unwrap());
        assert_eq!(t.language, "en");
        assert_eq!(t.segments.len(), 1);
        assert_eq!(t.segments[0].text, "And so my fellow Americans.");
        assert_eq!(t.text(), "And so my fellow Americans.");
    }

    #[test]
    fn reads_openai_verbose_json() {
        let json = r#"{"language":"english","segments":[{"start":1.5,"end":4.25,"text":" Friday works."}]}"#;
        let t = parse_openai(json).unwrap();
        assert_eq!(t.segments[0], Segment { start_ms: 1500, end_ms: 4250, text: "Friday works.".into() });
        assert!(parse_openai(r#"{"error":{"message":"Incorrect API key"}}"#).is_err());
    }
}
