//! The microphones and outputs there are, from `pw-dump`.

use std::process::Command;

use serde_json::Value;

/// A microphone or an output.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Device {
    /// What PipeWire calls it (`alsa_input.pci-0000_00_1f.3.analog-stereo`): what a track names
    /// as its target, and what settings keep.
    pub name: String,
    /// What a person calls it: "Built-in Audio Analog Stereo".
    pub label: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Devices {
    pub microphones: Vec<Device>,
    pub outputs: Vec<Device>,
    /// The ones the system uses now, by name.
    pub default_microphone: Option<String>,
    pub default_output: Option<String>,
}

/// Ask PipeWire. Takes a moment, so call it on a thread of the caller's.
pub fn devices() -> Result<Devices, String> {
    let out = Command::new("pw-dump").arg("--no-colors").output().map_err(|_| "PipeWire's tools aren't installed".to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    parse(&String::from_utf8_lossy(&out.stdout))
}

/// The devices in `pw-dump`'s JSON.
pub fn parse(json: &str) -> Result<Devices, String> {
    let all: Value = serde_json::from_str(json).map_err(|e| format!("PipeWire's list couldn't be read ({e})"))?;
    let mut d = Devices::default();
    for o in all.as_array().into_iter().flatten() {
        match o["type"].as_str() {
            Some("PipeWire:Interface:Node") => {
                let p = &o["info"]["props"];
                let Some(name) = p["node.name"].as_str() else { continue };
                let label = p["node.description"].as_str().or(p["node.nick"].as_str()).unwrap_or(name).to_string();
                let dev = Device { name: name.to_string(), label };
                match p["media.class"].as_str() {
                    Some("Audio/Source" | "Audio/Source/Virtual") => d.microphones.push(dev),
                    Some("Audio/Sink") => d.outputs.push(dev),
                    _ => {}
                }
            }
            Some("PipeWire:Interface:Metadata") if o["props"]["metadata.name"].as_str() == Some("default") => {
                for m in o["metadata"].as_array().into_iter().flatten() {
                    let name = m["value"]["name"].as_str().map(String::from);
                    match m["key"].as_str() {
                        Some("default.audio.sink") => d.default_output = name,
                        Some("default.audio.source") => d.default_microphone = name,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
    Ok(d)
}

impl Devices {
    /// A device's label by its name, for showing a setting.
    pub fn label(&self, name: &str) -> Option<&str> {
        self.microphones.iter().chain(&self.outputs).find(|d| d.name == name).map(|d| d.label.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_devices_and_defaults() {
        let json = r#"[
          {"id": 43, "type": "PipeWire:Interface:Metadata", "props": {"metadata.name": "default"}, "metadata": [
            {"subject": 0, "key": "default.audio.sink", "type": "Spa:String:JSON", "value": {"name": "alsa_output.analog"}},
            {"subject": 0, "key": "default.audio.source", "type": "Spa:String:JSON", "value": {"name": "alsa_input.analog"}}]},
          {"id": 55, "type": "PipeWire:Interface:Node", "info": {"props": {"node.name": "alsa_output.analog", "node.description": "Built-in Audio Analog Stereo", "media.class": "Audio/Sink"}}},
          {"id": 56, "type": "PipeWire:Interface:Node", "info": {"props": {"node.name": "alsa_input.analog", "node.description": "Built-in Audio Analog Stereo", "media.class": "Audio/Source"}}},
          {"id": 77, "type": "PipeWire:Interface:Node", "info": {"props": {"node.name": "Firefox", "media.class": "Stream/Input/Audio"}}},
          {"id": 80, "type": "PipeWire:Interface:Node", "info": {"props": {"node.name": "bluez_output.headset", "node.nick": "Headset", "media.class": "Audio/Sink"}}}
        ]"#;
        let d = parse(json).unwrap();
        assert_eq!(d.microphones.len(), 1);
        assert_eq!(d.outputs.iter().map(|o| o.label.as_str()).collect::<Vec<_>>(), ["Built-in Audio Analog Stereo", "Headset"]);
        assert_eq!(d.default_output.as_deref(), Some("alsa_output.analog"));
        assert_eq!(d.default_microphone.as_deref(), Some("alsa_input.analog"));
        assert_eq!(d.label("bluez_output.headset"), Some("Headset"));
    }
}
