//! A live transcript from a service's socket. Deepgram and AssemblyAI speak JSON over a
//! WebSocket; this reads those messages. Opening the socket is the caller's, so a test never
//! reaches the network. A service without a socket is sent the last stretch of speech instead.

use serde_json::Value;

use crate::services::{label, parse_deepgram};
use crate::{Segment, Transcript};

/// One finished stretch from a live socket. Partial guesses are left out, so the window
/// doesn't rewrite a line that is still being heard.
#[derive(Clone, Debug, PartialEq)]
pub struct Heard {
    pub segments: Vec<Segment>,
}

/// Deepgram's `Results` message. Only a final one is kept.
pub fn deepgram(json: &str) -> Option<Heard> {
    let v: Value = serde_json::from_str(json).ok()?;
    if v["type"].as_str() != Some("Results") {
        return None;
    }
    if !v["is_final"].as_bool().unwrap_or(false) && !v["speech_final"].as_bool().unwrap_or(false) {
        return Some(Heard { segments: Vec::new() });
    }
    let start = v["start"].as_f64().unwrap_or(0.0);
    let words = &v["channel"]["alternatives"][0];
    if words["words"].as_array().is_some_and(|w| !w.is_empty()) {
        let wrapped = serde_json::json!({"results": {"utterances": words["words"].as_array().unwrap().iter().map(|w| {
            serde_json::json!({
                "start": w["start"],
                "end": w["end"],
                "transcript": w["punctuated_word"].as_str().unwrap_or(w["word"].as_str().unwrap_or("")),
                "speaker": w["speaker"],
            })
        }).collect::<Vec<_>>()}});
        let t = parse_deepgram(&wrapped.to_string()).ok()?;
        return Some(group(t));
    }
    let text = words["transcript"].as_str().unwrap_or("").trim().to_string();
    if text.is_empty() {
        return Some(Heard { segments: Vec::new() });
    }
    let end = start + v["duration"].as_f64().unwrap_or(0.0);
    Some(Heard { segments: vec![Segment { start_ms: (start * 1000.0) as u64, end_ms: (end * 1000.0) as u64, text, ..Default::default() }] })
}

/// AssemblyAI's `Turn`. Only the end of a turn is kept. Times are milliseconds.
pub fn assembly(json: &str) -> Option<Heard> {
    let v: Value = serde_json::from_str(json).ok()?;
    if v["type"].as_str() != Some("Turn") || !v["end_of_turn"].as_bool().unwrap_or(false) {
        return if v["type"].as_str() == Some("Turn") { Some(Heard { segments: Vec::new() }) } else { None };
    }
    let mut segments = Vec::new();
    if let Some(words) = v["words"].as_array().filter(|w| !w.is_empty()) {
        let mut cur: Option<Segment> = None;
        for w in words {
            let text = w["text"].as_str().unwrap_or("").trim().to_string();
            if text.is_empty() {
                continue;
            }
            let speaker = w["speaker"].as_str().unwrap_or("").to_string();
            let start = w["start"].as_u64().unwrap_or(0);
            let end = w["end"].as_u64().unwrap_or(start);
            match cur.as_mut() {
                Some(s) if s.speaker == speaker => {
                    s.text.push(' ');
                    s.text.push_str(&text);
                    s.end_ms = end.max(s.end_ms);
                }
                _ => {
                    if let Some(s) = cur.take() {
                        segments.push(s);
                    }
                    cur = Some(Segment { start_ms: start, end_ms: end, text, speaker });
                }
            }
        }
        if let Some(s) = cur {
            segments.push(s);
        }
    } else if let Some(text) = v["transcript"].as_str() {
        let text = text.trim().to_string();
        if !text.is_empty() {
            segments.push(Segment { text, ..Default::default() });
        }
    }
    Some(Heard { segments: label(Transcript { segments, ..Default::default() }).segments })
}

/// Words from one speaker that follow each other become one line.
fn group(t: Transcript) -> Heard {
    let mut segments = Vec::new();
    let mut cur: Option<Segment> = None;
    for s in t.segments {
        match cur.as_mut() {
            Some(c) if c.speaker == s.speaker && s.start_ms.saturating_sub(c.end_ms) < 800 => {
                c.text.push(' ');
                c.text.push_str(&s.text);
                c.end_ms = s.end_ms.max(c.end_ms);
            }
            _ => {
                if let Some(c) = cur.take() {
                    segments.push(c);
                }
                cur = Some(s);
            }
        }
    }
    if let Some(c) = cur {
        segments.push(c);
    }
    Heard { segments }
}

/// The bytes a live socket wants: 16-bit little-endian samples.
pub fn pcm16(samples: &[f32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(samples.len() * 2);
    for s in samples {
        let n = (s.clamp(-1.0, 1.0) * 32767.0) as i16;
        out.extend_from_slice(&n.to_le_bytes());
    }
    out
}

/// Deepgram's listen address for 16 kHz mono, with speakers labeled.
pub fn deepgram_url(language: &str) -> String {
    let mut url = "wss://api.deepgram.com/v1/listen?model=nova-3&encoding=linear16&sample_rate=16000&channels=1&interim_results=true&diarize=true&punctuate=true&smart_format=true".to_string();
    if language != "auto" && !language.is_empty() {
        url.push_str(&format!("&language={language}"));
    }
    url
}

/// AssemblyAI's streaming address.
pub fn assembly_url() -> &'static str {
    "wss://streaming.assemblyai.com/v3/ws?sample_rate=16000&speech_model=universal-streaming-english"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_partial_deepgram_result_is_not_a_line_yet() {
        let partial = r#"{"type":"Results","is_final":false,"channel":{"alternatives":[{"transcript":"Fri"}]}}"#;
        assert!(deepgram(partial).unwrap().segments.is_empty());
        let other = r#"{"type":"Metadata"}"#;
        assert!(deepgram(other).is_none());
    }

    #[test]
    fn a_final_deepgram_result_keeps_the_speaker() {
        let json = r#"{"type":"Results","is_final":true,"start":1.0,"duration":1.2,"channel":{"alternatives":[{"transcript":"Friday works.","words":[
            {"word":"friday","punctuated_word":"Friday","start":1.0,"end":1.4,"speaker":0},
            {"word":"works","punctuated_word":"works.","start":1.4,"end":1.9,"speaker":0}
        ]}]}}"#;
        let heard = deepgram(json).unwrap();
        assert_eq!(heard.segments.len(), 1);
        assert_eq!(heard.segments[0].text, "Friday works.");
        assert_eq!(heard.segments[0].speaker, "Speaker 1");
        assert_eq!(heard.segments[0].start_ms, 1000);
    }

    #[test]
    fn an_assembly_turn_waits_until_it_ends() {
        assert!(assembly(r#"{"type":"Turn","end_of_turn":false,"transcript":"Fri"}"#).unwrap().segments.is_empty());
        let json = r#"{"type":"Turn","end_of_turn":true,"transcript":"Friday works.","words":[
            {"text":"Friday","start":1000,"end":1400,"speaker":"A"},
            {"text":"works.","start":1400,"end":1800,"speaker":"A"},
            {"text":"I'll","start":2000,"end":2300,"speaker":"B"}
        ]}"#;
        let heard = assembly(json).unwrap();
        assert_eq!(heard.segments.len(), 2);
        assert_eq!(heard.segments[0].text, "Friday works.");
        assert_eq!(heard.segments[0].speaker, "Speaker 1");
        assert_eq!(heard.segments[1].speaker, "Speaker 2");
        assert_eq!(heard.segments[1].start_ms, 2000);
    }

    #[test]
    fn samples_become_16_bit() {
        let bytes = pcm16(&[0.0, 1.0, -1.0]);
        assert_eq!(bytes, vec![0, 0, 255, 127, 1, 128]);
    }
}
