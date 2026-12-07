//! Other apps' microphone streams, from `pw-dump`. Recap notices a meeting from these. Nothing
//! links PipeWire.

use serde_json::Value;

/// An app's stream as PipeWire describes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stream {
    pub id: u32,
    pub app: String,
    pub binary: String,
    pub pid: u32,
    /// A browser puts the tab's title here.
    pub title: String,
    /// True when the app is capturing a microphone, not playing sound.
    pub input: bool,
}

/// The streams in `pw-dump`'s JSON. Recap's own recorder is left out.
pub fn parse(json: &str) -> Vec<Stream> {
    let Ok(all) = serde_json::from_str::<Value>(json) else { return Vec::new() };
    let mut out = Vec::new();
    for o in all.as_array().into_iter().flatten() {
        if o["type"].as_str() != Some("PipeWire:Interface:Node") {
            continue;
        }
        let p = &o["info"]["props"];
        let class = p["media.class"].as_str().unwrap_or("");
        let input = class == "Stream/Input/Audio";
        if !input && class != "Stream/Output/Audio" {
            continue;
        }
        let app = p["application.name"].as_str().unwrap_or("").trim().to_string();
        let binary = p["application.process.binary"].as_str().unwrap_or("").trim().to_string();
        if is_ours(&app, &binary) {
            continue;
        }
        let id = o["id"].as_u64().unwrap_or(0) as u32;
        if id == 0 || app.is_empty() && binary.is_empty() {
            continue;
        }
        out.push(Stream { id, app: if app.is_empty() { binary.clone() } else { app }, binary, pid: p["application.process.id"].as_u64().unwrap_or(0) as u32, title: p["media.name"].as_str().unwrap_or("").trim().to_string(), input });
    }
    out
}

fn is_ours(app: &str, binary: &str) -> bool {
    let b = binary.rsplit('/').next().unwrap_or(binary);
    app.eq_ignore_ascii_case("Rivet Recap") || b == "rivet-recap" || b == "pw-record"
}

/// Ask PipeWire. Takes a moment, so call it on a thread of the caller's.
pub fn list() -> Result<Vec<Stream>, String> {
    let out = std::process::Command::new("pw-dump").arg("--no-colors").output().map_err(|_| "PipeWire's tools aren't installed".to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(parse(&String::from_utf8_lossy(&out.stdout)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_meeting_app_and_skips_recap() {
        let json = r#"[
            {"id": 40, "type": "PipeWire:Interface:Node", "info": {"props": {
                "media.class": "Stream/Input/Audio",
                "application.name": "Firefox",
                "application.process.binary": "/usr/bin/firefox",
                "application.process.id": 1200,
                "media.name": "Weekly sync - Google Meet"
            }}},
            {"id": 41, "type": "PipeWire:Interface:Node", "info": {"props": {
                "media.class": "Stream/Input/Audio",
                "application.name": "Rivet Recap",
                "application.process.binary": "pw-record"
            }}},
            {"id": 42, "type": "PipeWire:Interface:Node", "info": {"props": {
                "media.class": "Audio/Sink",
                "node.name": "alsa_output.analog"
            }}}
        ]"#;
        let s = parse(json);
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].app, "Firefox");
        assert_eq!(s[0].title, "Weekly sync - Google Meet");
        assert!(s[0].input);
    }
}
