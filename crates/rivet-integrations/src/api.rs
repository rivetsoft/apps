//! An API with a key: any web API at an address, reached through one tool, `request`, that
//! only goes to that address. The key goes in the header the person named (`Authorization:
//! Bearer` when they named none), in a config on curl's standard input, so it's never on a
//! command line and never in what a Rivet sends.

use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};

use crate::record::Integration;
use crate::remote::SECONDS;

pub const SOURCE: &str = "api";
/// The one tool's name.
pub const TOOL: &str = "request";
/// The methods a Rivet may use. GET and HEAD read; the rest are changes.
const METHODS: &[&str] = &["GET", "HEAD", "POST", "PUT", "PATCH", "DELETE"];

/// The request tool, described for the API at `address`.
pub fn tools(address: &str) -> Vec<Value> {
    vec![json!({
        "name": TOOL,
        "description": format!("Sends an HTTP request to {address}, with the person's key added. path is what comes after that address, with any query. GET and HEAD read; other methods change something and may wait for the person to allow them."),
        "inputSchema": {
            "type": "object",
            "properties": {
                "method": {"type": "string", "enum": METHODS},
                "path": {"type": "string", "description": "What comes after the API's address, such as /v1/items?limit=10"},
                "body": {"description": "The request's body: JSON, sent as application/json, or text"}
            },
            "required": ["method", "path"]
        }
    })]
}

/// The method a call asks for, in capitals.
pub fn method(args: &Value) -> String {
    args.get("method").and_then(Value::as_str).unwrap_or("GET").trim().to_ascii_uppercase()
}

/// Whether a call only reads.
pub fn reads(args: &Value) -> bool {
    matches!(method(args).as_str(), "GET" | "HEAD")
}

/// What the person is asked about a call: the method, the address and the body.
pub fn asked(i: &Integration, args: &Value) -> String {
    let path = args.get("path").and_then(Value::as_str).unwrap_or("");
    let at = url(&i.address, path).unwrap_or_else(|_| path.to_string());
    match args.get("body").filter(|b| !b.is_null()) {
        Some(b) => format!("{} {at} with {}", method(args), b.as_str().map_or_else(|| b.to_string(), str::to_string)),
        None => format!("{} {at}", method(args)),
    }
}

/// The address a path reaches, held under `base`: a path can't name another server, climb
/// out of the base with `..`, or hide either behind escapes.
pub fn url(base: &str, path: &str) -> Result<String, String> {
    let lower = path.to_ascii_lowercase();
    let segments = path.split(['?', '#']).next().unwrap_or("").split('/');
    let out = path.contains("://") || path.starts_with("//") || path.contains('\\') || path.contains('#') || lower.contains("%2e") || lower.contains("%2f") || lower.contains("%5c");
    if out || path.chars().any(|c| c.is_whitespace() || c.is_control()) || segments.into_iter().any(|s| s == ".." || s == ".") {
        return Err(format!("{path} isn't a path under {base}. Give only what comes after that address."));
    }
    Ok(format!("{}/{}", base.trim_end_matches('/'), path.trim_start_matches('/')))
}

/// The key's header line: `header: key`, or a bearer token when no header is named.
pub fn header_line(header: &str, key: &str) -> String {
    match header.trim() {
        "" => format!("Authorization: Bearer {key}"),
        h => format!("{h}: {key}"),
    }
}

/// One request, and what came back as text: the status, then the body.
pub fn call(i: &Integration, key: Option<&str>, args: &Value) -> Result<String, String> {
    let method = method(args);
    if !METHODS.contains(&method.as_str()) {
        return Err(format!("{method} isn't a method request can send. Use one of {}.", METHODS.join(", ")));
    }
    let path = args.get("path").and_then(Value::as_str).unwrap_or("");
    let body = args.get("body").filter(|b| !b.is_null()).filter(|_| !matches!(method.as_str(), "GET" | "HEAD"));
    let (status, kind, text) = send(&i.name, &method, &url(&i.address, path)?, &i.header, key, body)?;
    let kind = if kind.is_empty() { String::new() } else { format!(" ({kind})") };
    Ok(format!("HTTP {status}{kind}\n\n{text}"))
}

/// Whether the API can be reached with the key: anything but no answer, or the key turned down.
pub fn check(i: &Integration, key: Option<&str>) -> Result<(), String> {
    match send(&i.name, "HEAD", &i.address, &i.header, key, None)? {
        (401 | 403, ..) => Err(format!("{} turned down the key.", i.name)),
        _ => Ok(()),
    }
}

/// A string for a curl config: in double quotes, with backslashes and quotes escaped.
fn quoted(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n").replace('\r', "\\r"))
}

/// Sends a request with curl, everything in the config on its standard input. Redirects aren't
/// followed, so an answer can't send the key somewhere else. The status, the content type and
/// the body.
fn send(name: &str, method: &str, url: &str, header: &str, key: Option<&str>, body: Option<&Value>) -> Result<(u16, String, String), String> {
    let mut config = format!("url = {}\nrequest = {}\ngloboff\nheader = \"Accept: application/json, text/*;q=0.9, */*;q=0.5\"\n", quoted(url), quoted(method));
    if method == "HEAD" {
        config.push_str("head\n");
    }
    if let Some(k) = key {
        config.push_str(&format!("header = {}\n", quoted(&header_line(header, k))));
    }
    match body {
        Some(Value::String(s)) => config.push_str(&format!("header = \"Content-Type: text/plain; charset=utf-8\"\ndata-binary = {}\n", quoted(s))),
        Some(v) => config.push_str(&format!("header = \"Content-Type: application/json\"\ndata-binary = {}\n", quoted(&v.to_string()))),
        None => {}
    }
    let mut child = Command::new("curl")
        .args(["-sS", "-K", "-", "-w", "\n%{http_code} %{content_type}", "--max-time", &SECONDS.to_string(), "--proto", "=https,http", "--max-filesize", "20000000"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_| "Reaching an integration needs curl. Install curl.".to_string())?;
    child.stdin.take().ok_or("no pipe")?.write_all(config.as_bytes()).map_err(|e| e.to_string())?;
    drop(config);
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(if err.contains("timed out") { format!("{name} didn't answer in a minute.") } else { format!("{name} can't be reached: {}", err.trim().trim_start_matches("curl: ").chars().take(200).collect::<String>()) });
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let (body, last) = text.rsplit_once('\n').ok_or("the answer was cut off")?;
    let (status, kind) = last.split_once(' ').unwrap_or((last, ""));
    Ok((status.trim().parse().map_err(|_| "the answer was cut off")?, kind.trim().to_string(), body.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_stays_under_the_address() {
        let base = "https://home.example.org/api/";
        assert_eq!(url(base, "/states/light.kitchen").unwrap(), "https://home.example.org/api/states/light.kitchen");
        assert_eq!(url(base, "states?limit=5").unwrap(), "https://home.example.org/api/states?limit=5");
        assert_eq!(url("https://api.example.org", "").unwrap(), "https://api.example.org/");
        for bad in ["https://elsewhere.example.org/x", "//elsewhere.example.org/x", "../admin", "a/../../admin", "./x", "%2e%2e/admin", "a%2Fb", "a\\b", "a b", "a#b", "a\nb"] {
            assert!(url(base, bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn reads_and_what_the_person_is_asked() {
        assert!(reads(&json!({"method": "get"})) && reads(&json!({"method": "HEAD"})) && reads(&json!({})));
        assert!(!reads(&json!({"method": "POST"})) && !reads(&json!({"method": "delete"})));
        let ha = Integration { name: "Home Assistant".into(), address: "https://home.example.org/api".into(), ..Default::default() };
        assert_eq!(asked(&ha, &json!({"method": "post", "path": "/services/light/turn_on", "body": {"entity_id": "light.kitchen"}})), r#"POST https://home.example.org/api/services/light/turn_on with {"entity_id":"light.kitchen"}"#);
        assert_eq!(asked(&ha, &json!({"method": "DELETE", "path": "/x"})), "DELETE https://home.example.org/api/x");
    }

    #[test]
    fn the_key_goes_in_the_header_named() {
        assert_eq!(header_line("", "sample-not-a-key"), "Authorization: Bearer sample-not-a-key");
        assert_eq!(header_line(" X-API-Key ", "sample-not-a-key"), "X-API-Key: sample-not-a-key");
    }

    #[test]
    fn an_unknown_method_or_path_is_refused_before_sending() {
        let i = Integration { name: "Weather".into(), address: "https://weather.example.org".into(), ..Default::default() };
        assert!(call(&i, None, &json!({"method": "TRACE", "path": "/"})).unwrap_err().contains("isn't a method"));
        assert!(call(&i, None, &json!({"method": "GET", "path": "https://elsewhere.example.org"})).unwrap_err().contains("isn't a path"));
    }
}
