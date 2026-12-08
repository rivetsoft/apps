//! Deepgram, AssemblyAI and ElevenLabs. Each labels speakers. The key goes to curl on its
//! input, never on a command line. No SDK.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::{Segment, Transcript, clean};

const WAIT: Duration = Duration::from_secs(2);
const GIVE_UP: Duration = Duration::from_secs(15 * 60);

/// Which service, and how many speakers to ask for when the meeting lists them.
pub struct Ask<'a> {
    pub key: &'a str,
    pub audio: &'a Path,
    pub language: &'a str,
    pub speakers: Option<u32>,
}

pub fn deepgram(ask: &Ask) -> Result<Transcript, String> {
    need(ask.key, "Deepgram")?;
    let mut url = "https://api.deepgram.com/v1/listen?model=nova-3&diarize=true&utterances=true&punctuate=true&smart_format=true".to_string();
    if ask.language != "auto" && !ask.language.is_empty() {
        url.push_str(&format!("&language={}", ask.language));
    }
    let cfg = format!(
        "url = {}\nheader = {}\nheader = {}\ndata-binary = {}\nsilent\nshow-error\nwrite-out = \"\\n%{{http_code}}\"\n",
        quote(&url),
        quote(&format!("Authorization: Token {}", ask.key.trim())),
        quote("Content-Type: audio/wav"),
        quote(&format!("@{}", ask.audio.display())),
    );
    let (code, body) = curl(&cfg)?;
    refused(code, "Deepgram")?;
    parse_deepgram(&body).map(clean).map_err(|e| fail("Deepgram", &e))
}

pub fn assemblyai(ask: &Ask) -> Result<Transcript, String> {
    need(ask.key, "AssemblyAI")?;
    let key = ask.key.trim();
    let upload = format!("url = {}\nheader = {}\nheader = {}\ndata-binary = {}\nsilent\nshow-error\nwrite-out = \"\\n%{{http_code}}\"\n", quote("https://api.assemblyai.com/v2/upload"), quote(&format!("Authorization: {key}")), quote("Content-Type: application/octet-stream"), quote(&format!("@{}", ask.audio.display())));
    let (code, body) = curl(&upload)?;
    refused(code, "AssemblyAI")?;
    let uploaded: Value = serde_json::from_str(&body).map_err(|e| format!("AssemblyAI didn't take the audio ({e})"))?;
    let audio_url = uploaded["upload_url"].as_str().ok_or_else(|| fail("AssemblyAI", "the upload didn't return an address"))?;
    let mut job = serde_json::json!({"audio_url": audio_url, "speaker_labels": true});
    if ask.language != "auto" && !ask.language.is_empty() {
        job["language_code"] = ask.language.into();
    }
    if let Some(n) = ask.speakers.filter(|n| *n > 0) {
        job["speakers_expected"] = n.into();
    }
    let start = format!("url = {}\nheader = {}\nheader = {}\ndata = {}\nsilent\nshow-error\nwrite-out = \"\\n%{{http_code}}\"\n", quote("https://api.assemblyai.com/v2/transcript"), quote(&format!("Authorization: {key}")), quote("Content-Type: application/json"), quote(&job.to_string()));
    let (code, body) = curl(&start)?;
    refused(code, "AssemblyAI")?;
    let id = serde_json::from_str::<Value>(&body).ok().and_then(|v| v["id"].as_str().map(str::to_string)).ok_or_else(|| fail("AssemblyAI", "the transcription didn't start"))?;
    let begun = Instant::now();
    loop {
        if begun.elapsed() > GIVE_UP {
            return Err("AssemblyAI is taking too long. Try again.".into());
        }
        sleep(WAIT);
        let poll = format!("url = {}\nheader = {}\nsilent\nshow-error\nwrite-out = \"\\n%{{http_code}}\"\n", quote(&format!("https://api.assemblyai.com/v2/transcript/{id}")), quote(&format!("Authorization: {key}")));
        let (code, body) = curl(&poll)?;
        refused(code, "AssemblyAI")?;
        let v: Value = serde_json::from_str(&body).map_err(|e| format!("AssemblyAI's answer couldn't be read ({e})"))?;
        match v["status"].as_str().unwrap_or("") {
            "completed" => return parse_assembly(&body).map(clean).map_err(|e| fail("AssemblyAI", &e)),
            "error" => return Err(fail("AssemblyAI", v["error"].as_str().unwrap_or("the transcription failed"))),
            _ => {}
        }
    }
}

pub fn elevenlabs(ask: &Ask) -> Result<Transcript, String> {
    need(ask.key, "ElevenLabs")?;
    let mut cfg = format!(
        "url = {}\nheader = {}\nform = {}\nform = {}\nform = {}\nform = {}\n",
        quote("https://api.elevenlabs.io/v1/speech-to-text"),
        quote(&format!("xi-api-key: {}", ask.key.trim())),
        quote("model_id=scribe_v2"),
        quote("diarize=true"),
        quote("timestamps_granularity=word"),
        quote(&format!("file=@{}", ask.audio.display())),
    );
    if ask.language != "auto" && !ask.language.is_empty() {
        cfg.push_str(&format!("form = {}\n", quote(&format!("language_code={}", ask.language))));
    }
    if let Some(n) = ask.speakers.filter(|n| *n > 0) {
        cfg.push_str(&format!("form = {}\n", quote(&format!("num_speakers={n}"))));
    }
    cfg.push_str("silent\nshow-error\nwrite-out = \"\\n%{http_code}\"\n");
    let (code, body) = curl(&cfg)?;
    refused(code, "ElevenLabs")?;
    parse_elevenlabs(&body).map(clean).map_err(|e| fail("ElevenLabs", &e))
}

fn need(key: &str, name: &str) -> Result<(), String> {
    if key.trim().is_empty() { Err(format!("Add a {name} key in Preferences.")) } else { Ok(()) }
}

fn refused(code: u16, name: &str) -> Result<(), String> {
    if code == 401 || code == 403 { Err(format!("{name} refused the key. Check it in Preferences.")) } else { Ok(()) }
}

fn fail(name: &str, detail: &str) -> String {
    let detail = detail.trim();
    if detail.is_empty() { format!("{name} didn't transcribe the audio.") } else { format!("{name} didn't transcribe the audio. {detail}") }
}

fn curl(cfg: &str) -> Result<(u16, String), String> {
    let mut child = Command::new("curl").args(["-K", "-"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|_| "Reaching the service needs curl, which isn't installed.".to_string())?;
    child.stdin.take().ok_or("no stdin")?.write_all(cfg.as_bytes()).map_err(|e| e.to_string())?;
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if !out.status.success() && out.stdout.is_empty() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(err.trim().trim_start_matches("curl: ").to_string());
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let (body, status) = text.rsplit_once('\n').unwrap_or((text.as_ref(), ""));
    Ok((status.trim().parse().unwrap_or(0), body.to_string()))
}

fn quote(s: &str) -> String {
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

/// Turn a service's own speaker id into Speaker 1, Speaker 2, in the order they first speak.
pub fn label(mut t: Transcript) -> Transcript {
    let mut seen: Vec<String> = Vec::new();
    for s in &mut t.segments {
        if s.speaker.is_empty() {
            continue;
        }
        let n = seen.iter().position(|k| k == &s.speaker).unwrap_or_else(|| {
            seen.push(s.speaker.clone());
            seen.len() - 1
        });
        s.speaker = format!("Speaker {}", n + 1);
    }
    t
}

fn ms_from_seconds(v: &Value) -> u64 {
    (v.as_f64().unwrap_or(0.0) * 1000.0) as u64
}

pub fn parse_deepgram(json: &str) -> Result<Transcript, String> {
    let v: Value = serde_json::from_str(json).map_err(|e| format!("the transcript couldn't be read ({e})"))?;
    if let Some(err) = v["err_msg"].as_str().or_else(|| v["error"].as_str()) {
        return Err(err.to_string());
    }
    let mut segments = Vec::new();
    if let Some(rows) = v["results"]["utterances"].as_array() {
        for row in rows {
            let text = row["transcript"].as_str().unwrap_or("").trim().to_string();
            if text.is_empty() {
                continue;
            }
            let start = ms_from_seconds(&row["start"]);
            let end = ms_from_seconds(&row["end"]).max(start);
            let speaker = row["speaker"].as_i64().map(|n| n.to_string()).unwrap_or_default();
            segments.push(Segment { start_ms: start, end_ms: end, text, speaker });
        }
    }
    if segments.is_empty() {
        let alt = &v["results"]["channels"][0]["alternatives"][0];
        let text = alt["transcript"].as_str().unwrap_or("").trim().to_string();
        if !text.is_empty() {
            segments.push(Segment { start_ms: 0, end_ms: 0, text, ..Default::default() });
        }
    }
    Ok(label(Transcript { language: String::new(), segments }))
}

pub fn parse_assembly(json: &str) -> Result<Transcript, String> {
    let v: Value = serde_json::from_str(json).map_err(|e| format!("the transcript couldn't be read ({e})"))?;
    if v["status"].as_str() == Some("error") {
        return Err(v["error"].as_str().unwrap_or("the transcription failed").to_string());
    }
    let mut segments = Vec::new();
    if let Some(rows) = v["utterances"].as_array() {
        for row in rows {
            let text = row["text"].as_str().unwrap_or("").trim().to_string();
            if text.is_empty() {
                continue;
            }
            let start = row["start"].as_u64().unwrap_or(0);
            let end = row["end"].as_u64().unwrap_or(start);
            let speaker = row["speaker"].as_str().unwrap_or("").to_string();
            segments.push(Segment { start_ms: start, end_ms: end, text, speaker });
        }
    } else if let Some(text) = v["text"].as_str() {
        let text = text.trim().to_string();
        if !text.is_empty() {
            segments.push(Segment { text, ..Default::default() });
        }
    }
    Ok(label(Transcript { language: v["language_code"].as_str().unwrap_or("").to_string(), segments }))
}

pub fn parse_elevenlabs(json: &str) -> Result<Transcript, String> {
    let v: Value = serde_json::from_str(json).map_err(|e| format!("the transcript couldn't be read ({e})"))?;
    if let Some(err) = v["detail"]["message"].as_str().or_else(|| v["detail"].as_str()) {
        return Err(err.to_string());
    }
    let mut segments = Vec::new();
    let mut cur: Option<Segment> = None;
    for word in v["words"].as_array().into_iter().flatten() {
        let kind = word["type"].as_str().unwrap_or("word");
        if kind == "audio_event" {
            continue;
        }
        let text = word["text"].as_str().unwrap_or("");
        if text.is_empty() {
            continue;
        }
        let speaker = word["speaker_id"].as_str().unwrap_or("").to_string();
        let start = ms_from_seconds(&word["start"]);
        let end = ms_from_seconds(&word["end"]).max(start);
        match cur.as_mut() {
            Some(s) if s.speaker == speaker => {
                s.text.push_str(text);
                s.end_ms = end.max(s.end_ms);
            }
            _ => {
                if let Some(s) = cur.take() {
                    push_words(&mut segments, s);
                }
                cur = Some(Segment { start_ms: start, end_ms: end, text: text.to_string(), speaker });
            }
        }
    }
    if let Some(s) = cur {
        push_words(&mut segments, s);
    }
    if segments.is_empty()
        && let Some(text) = v["text"].as_str()
    {
        let text = text.trim().to_string();
        if !text.is_empty() {
            segments.push(Segment { text, ..Default::default() });
        }
    }
    Ok(label(Transcript { language: v["language_code"].as_str().unwrap_or("").to_string(), segments }))
}

fn push_words(out: &mut Vec<Segment>, mut s: Segment) {
    s.text = s.text.split_whitespace().collect::<Vec<_>>().join(" ");
    if !s.text.is_empty() {
        out.push(s);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_key_says_where_to_add_it() {
        let ask = Ask { key: "  ", audio: Path::new("a.wav"), language: "en", speakers: None };
        assert!(deepgram(&ask).unwrap_err().contains("Preferences"));
        assert!(assemblyai(&ask).unwrap_err().contains("AssemblyAI"));
        assert!(elevenlabs(&ask).unwrap_err().contains("ElevenLabs"));
    }

    #[test]
    fn deepgram_utterances_become_speakers() {
        let json = r#"{"results":{"utterances":[
            {"start":1.2,"end":3.4,"transcript":"Friday works.","speaker":1},
            {"start":4.0,"end":5.5,"transcript":"I'll send it.","speaker":0},
            {"start":6.0,"end":7.0,"transcript":"Thanks.","speaker":1}
        ]}}"#;
        let t = parse_deepgram(json).unwrap();
        assert_eq!(t.segments.len(), 3);
        assert_eq!(t.segments[0].speaker, "Speaker 1");
        assert_eq!(t.segments[1].speaker, "Speaker 2");
        assert_eq!(t.segments[2].speaker, "Speaker 1");
        assert_eq!(t.segments[0].start_ms, 1200);
        assert_eq!(t.segments[0].text, "Friday works.");
    }

    #[test]
    fn assembly_utterances_are_already_in_milliseconds() {
        let json = r#"{"status":"completed","language_code":"en","utterances":[
            {"speaker":"B","start":1500,"end":3200,"text":" Friday works. "},
            {"speaker":"A","start":4000,"end":5100,"text":"I'll send it."}
        ]}"#;
        let t = parse_assembly(json).unwrap();
        assert_eq!(t.language, "en");
        assert_eq!(t.segments[0].speaker, "Speaker 1");
        assert_eq!(t.segments[1].speaker, "Speaker 2");
        assert_eq!(t.segments[0].text, "Friday works.");
        assert!(parse_assembly(r#"{"status":"error","error":"no audio"}"#).is_err());
    }

    #[test]
    fn elevenlabs_words_group_by_speaker() {
        let json = r#"{"language_code":"en","words":[
            {"text":"Friday","start":1.0,"end":1.3,"type":"word","speaker_id":"speaker_0"},
            {"text":" ","start":1.3,"end":1.3,"type":"spacing","speaker_id":"speaker_0"},
            {"text":"works.","start":1.3,"end":1.8,"type":"word","speaker_id":"speaker_0"},
            {"text":"(music)","start":1.8,"end":2.0,"type":"audio_event","speaker_id":"speaker_0"},
            {"text":"I'll","start":2.2,"end":2.4,"type":"word","speaker_id":"speaker_1"},
            {"text":" send it.","start":2.4,"end":2.9,"type":"word","speaker_id":"speaker_1"}
        ]}"#;
        let t = parse_elevenlabs(json).unwrap();
        assert_eq!(t.segments.len(), 2);
        assert_eq!(t.segments[0].text, "Friday works.");
        assert_eq!(t.segments[0].speaker, "Speaker 1");
        assert_eq!(t.segments[1].text, "I'll send it.");
        assert_eq!(t.segments[1].speaker, "Speaker 2");
        assert_eq!(t.segments[0].start_ms, 1000);
    }
}
