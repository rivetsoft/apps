//! The model services OpenCode reaches ([rivet_engine::SERVICES]): what models each lists, and
//! whether a key for it works. OpenRouter is the one there is. Its list is public and asked for
//! with no key; the key is only sent to ask the service about the key itself, on curl's standard
//! input, so it is never an argument another program could see. Neither request costs anything.
//!
//! The person pays the service for what their Rivets use, at the service's prices. Nothing here
//! goes through Rivetsoft, which has no server for it to go through.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use rivet_engine::Service;
use serde_json::Value;

/// A model as a service lists it.
#[derive(Clone, Debug, PartialEq)]
pub struct Listed {
    /// What OpenCode is given, with the service in front: `openrouter/z-ai/glm-5`.
    pub id: String,
    /// "Z.ai: GLM 5".
    pub name: String,
    /// Whether it can call tools. One that can't isn't for a Rivet with a computer or integrations.
    pub tools: bool,
    /// Whether its reasoning level can be set.
    pub reasoning: bool,
    /// What the service charges for a million tokens read and a million written, in US dollars.
    pub read: f64,
    pub written: f64,
    /// How many tokens it holds at once.
    pub context: u64,
}

impl Listed {
    /// The price in a few words: "Free", or "$3 in, $15 out per million tokens".
    pub fn price(&self) -> String {
        if self.read == 0.0 && self.written == 0.0 {
            return "Free".into();
        }
        format!("{} in, {} out per million tokens", dollars(self.read), dollars(self.written))
    }

    /// The model as the pickers hold it once it's turned on.
    pub fn kept(&self) -> &'static crate::providers::Model {
        crate::providers::kept(&self.id, &self.name, self.tools, self.reasoning)
    }

    /// Whether every word of a search is in its name or id, whatever the case.
    pub fn matches(&self, search: &str) -> bool {
        let hay = format!("{} {}", self.name, self.id).to_lowercase();
        search.to_lowercase().split_whitespace().all(|w| hay.contains(w))
    }
}

/// An amount with only the decimals it needs: $3, $0.80, $0.075.
fn dollars(n: f64) -> String {
    let s = if n >= 10.0 || n.fract() == 0.0 {
        format!("{n:.0}")
    } else if ((n * 100.0).round() - n * 100.0).abs() < 1e-6 {
        format!("{n:.2}")
    } else {
        format!("{n:.3}")
    };
    format!("${s}")
}

/// Reads a service's answer to [fetch]: every model that writes text, in the service's order,
/// which is newest first.
pub fn parse(service: &Service, body: &str) -> Result<Vec<Listed>, String> {
    let unread = || format!("{} sent a list of models that couldn't be read.", service.name);
    let v: Value = serde_json::from_str(body).map_err(|_| unread())?;
    let data = v.get("data").and_then(Value::as_array).ok_or_else(unread)?;
    let per_million = |m: &Value, k: &str| m.get("pricing").and_then(|p| p.get(k)).and_then(|p| p.as_str().and_then(|s| s.parse::<f64>().ok()).or_else(|| p.as_f64())).map_or(0.0, |per_token| (per_token * 1e9).round() / 1e3);
    let has = |m: &Value, k: &str, word: &str| m.get(k).and_then(Value::as_array).is_some_and(|all| all.iter().any(|x| x == word));
    Ok(data
        .iter()
        .filter(|m| m.get("architecture").is_none_or(|a| has(a, "output_modalities", "text")))
        .filter_map(|m| {
            let id = m.get("id").and_then(Value::as_str).filter(|i| !i.is_empty())?;
            let name = m.get("name").and_then(Value::as_str).filter(|n| !n.trim().is_empty()).unwrap_or(id);
            Some(Listed {
                id: format!("{}/{id}", service.id),
                name: name.trim().to_string(),
                tools: has(m, "supported_parameters", "tools"),
                reasoning: has(m, "supported_parameters", "reasoning"),
                read: per_million(m, "prompt"),
                written: per_million(m, "completion"),
                context: m.get("context_length").and_then(Value::as_u64).unwrap_or(0),
            })
        })
        .collect())
}

/// A dozen models as a service lists them, for screenshot runs and checks, which ask no network.
pub fn sample(service: &Service) -> Vec<Listed> {
    parse(service, include_str!("services_sample.json")).unwrap_or_default()
}

/// Asks a service for its models, with no key. The text is what [parse] reads and [keep] saves.
pub fn fetch(service: &Service) -> Result<String, String> {
    if !service.has_catalog() {
        return Err(format!("{} is reached at an address you set, so its models aren't listed here.", service.name));
    }
    match get("https://openrouter.ai/api/v1/models", None) {
        (200, body) => Ok(body),
        (0, _) => Err(format!("{} couldn't be reached. Check the connection, then try again.", service.name)),
        (code, _) => Err(format!("{} didn't send its models (it answered {code}). Try again in a few minutes.", service.name)),
    }
}

/// Saves a fetched list beside the app's data, so the Providers page has it without asking again.
pub fn keep(file: &Path, body: &str) -> std::io::Result<()> {
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(file, body)
}

/// The list saved by [keep], when there is one that reads.
pub fn saved(service: &Service, file: &Path) -> Option<Vec<Listed>> {
    parse(service, &std::fs::read_to_string(file).ok()?).ok()
}

/// What a service says about a key that works.
#[derive(Clone, Debug, PartialEq)]
pub struct KeyInfo {
    /// What's left of the key's own limit in US dollars, when it has one.
    pub left: Option<f64>,
}

impl KeyInfo {
    /// One line for under the key: "The key works." with what's left when the key has a limit.
    pub fn sentence(&self, service: &Service) -> String {
        match self.left {
            Some(left) => format!("The key works. {} says it has ${left:.2} left before its limit.", service.name),
            None => "The key works.".into(),
        }
    }
}

/// Asks a service whether a key works. Nothing is charged for asking.
pub fn test(service: &Service, key: &str) -> Result<KeyInfo, String> {
    if !service.has_catalog() {
        return Err(format!("{} is reached at an address you set. A key for it isn't checked from here.", service.name));
    }
    read_test(service, get("https://openrouter.ai/api/v1/key", Some(key)))
}

fn read_test(service: &Service, (code, body): (u16, String)) -> Result<KeyInfo, String> {
    match code {
        200 => Ok(KeyInfo { left: serde_json::from_str::<Value>(&body).ok().and_then(|v| v.get("data").and_then(|d| d.get("limit_remaining")).and_then(Value::as_f64)) }),
        401 | 403 => Err(format!("{} didn't accept the key. Check that it was copied whole.", service.name)),
        0 => Err(format!("{} couldn't be reached. Check the connection, then try again.", service.name)),
        code => Err(format!("{} couldn't check the key (it answered {code}). Try again in a few minutes.", service.name)),
    }
}

/// A GET through curl: the status and the body. A key is a header on standard input.
fn get(url: &str, key: Option<&str>) -> (u16, String) {
    let child = Command::new("curl").args(["-sS", "-m", "30", "-w", "\n%{http_code}", "-H", "@-", "-H", "Accept: application/json", url]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn();
    let Ok(mut child) = child else { return (0, String::new()) };
    if let Some(mut stdin) = child.stdin.take() {
        let mut header = key.map(|k| format!("Authorization: Bearer {k}")).unwrap_or_default().into_bytes();
        let _ = stdin.write_all(&header);
        header.fill(0);
    }
    let Ok(out) = child.wait_with_output() else { return (0, String::new()) };
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    match text.rsplit_once('\n') {
        Some((body, code)) => (code.trim().parse().unwrap_or(0), body.to_string()),
        None => (0, String::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OPENROUTER: &Service = &rivet_engine::SERVICES[0];

    /// Entries in the shape OpenRouter's list has, cut to the fields read here.
    const LIST: &str = r#"{"data": [
        {"id": "z-ai/glm-5", "name": "Z.ai: GLM 5", "context_length": 200000, "architecture": {"output_modalities": ["text"]}, "pricing": {"prompt": "0.0000008", "completion": "0.0000031"}, "supported_parameters": ["reasoning", "tools", "top_p"]},
        {"id": "acme/words-only:free", "name": "Acme: Words Only (free)", "context_length": 32000, "architecture": {"output_modalities": ["text"]}, "pricing": {"prompt": "0", "completion": "0"}, "supported_parameters": ["temperature"]},
        {"id": "acme/painter", "name": "Acme: Painter", "architecture": {"output_modalities": ["image"]}, "pricing": {"prompt": "0.00001", "completion": "0.00003"}, "supported_parameters": []},
        {"id": "big/thinker", "name": " ", "context_length": 1000000, "pricing": {"prompt": "0.000015", "completion": "0.000075"}, "supported_parameters": ["tools"]}
    ]}"#;

    #[test]
    fn a_services_list_says_what_each_model_costs_and_whether_it_calls_tools() {
        let all = parse(OPENROUTER, LIST).unwrap();
        assert_eq!(all.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), ["openrouter/z-ai/glm-5", "openrouter/acme/words-only:free", "openrouter/big/thinker"], "a model that draws isn't one a Rivet answers on");
        assert_eq!((all[0].name.as_str(), all[0].tools, all[0].reasoning, all[0].context), ("Z.ai: GLM 5", true, true, 200000));
        assert_eq!(all[0].price(), "$0.80 in, $3.10 out per million tokens");
        assert_eq!((all[1].tools, all[1].price().as_str()), (false, "Free"));
        assert_eq!((all[2].name.as_str(), all[2].price().as_str()), ("big/thinker", "$15 in, $75 out per million tokens"));
        assert!(all[0].matches("glm z.ai") && all[0].matches("GLM-5") && !all[0].matches("glm 6"));
        assert_eq!(parse(OPENROUTER, "<html>").unwrap_err(), "OpenRouter sent a list of models that couldn't be read.");
        let kept = all[1].kept();
        assert_eq!((kept.id, kept.name, kept.tools), ("openrouter/acme/words-only:free", "Acme: Words Only (free)", false));
        assert!(std::ptr::eq(kept, all[1].kept()), "kept once");
    }

    #[test]
    fn a_saved_list_reads_back() {
        let file = std::env::temp_dir().join(format!("rivet-team-services-{}/models.json", std::process::id()));
        keep(&file, LIST).unwrap();
        assert_eq!(saved(OPENROUTER, &file).unwrap().len(), 3);
        assert_eq!(saved(OPENROUTER, &file.with_extension("none")), None);
        let _ = std::fs::remove_dir_all(file.parent().unwrap());
    }

    #[test]
    fn an_addressed_server_is_not_listed_from_here() {
        let err = fetch(&rivet_engine::SERVICES[1]).unwrap_err();
        assert!(err.contains("address"), "{err}");
        assert!(test(&rivet_engine::SERVICES[1], "local").is_err());
    }

    #[test]
    fn a_key_test_says_what_happened() {
        let ok = read_test(OPENROUTER, (200, r#"{"data": {"label": "sample", "limit": 10, "limit_remaining": 7.5}}"#.into())).unwrap();
        assert_eq!(ok.sentence(OPENROUTER), "The key works. OpenRouter says it has $7.50 left before its limit.");
        assert_eq!(read_test(OPENROUTER, (200, r#"{"data": {"limit": null, "limit_remaining": null}}"#.into())).unwrap().sentence(OPENROUTER), "The key works.");
        assert_eq!(read_test(OPENROUTER, (401, String::new())).unwrap_err(), "OpenRouter didn't accept the key. Check that it was copied whole.");
        assert_eq!(read_test(OPENROUTER, (0, String::new())).unwrap_err(), "OpenRouter couldn't be reached. Check the connection, then try again.");
        assert_eq!(read_test(OPENROUTER, (503, String::new())).unwrap_err(), "OpenRouter couldn't check the key (it answered 503). Try again in a few minutes.");
    }
}
