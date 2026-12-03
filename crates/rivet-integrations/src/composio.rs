//! Composio, on the person's own account: their Composio API key opens a session on Composio's
//! tool router, whose MCP server then gives a Rivet Composio's toolkits (Gmail, Slack, Notion and
//! the rest), connecting each app the first time a Rivet needs it. No Rivetsoft account is
//! involved, and the calls count against the person's own Composio plan.

use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};

use crate::remote::{Remote, SECONDS};

/// The source name in an integration's record.
pub const SOURCE: &str = "composio";
/// Where a session is made.
const SESSIONS: &str = "https://backend.composio.dev/api/v3.1/tool_router/session";
/// The header Composio takes the key in.
pub const KEY_HEADER: &str = "x-api-key";
/// Who the person is to Composio. Their own key is a project of theirs, so one name does, and
/// the same name everywhere means an app connected from one computer is connected on the others
/// and on Rivet Cloud too.
pub const USER: &str = "rivet";

/// Makes a session with `key`, and gives back its MCP server's address.
pub fn session(key: &str) -> Result<String, String> {
    let body = json!({ "user_id": USER }).to_string();
    let config = format!("url = \"{SESSIONS}\"\nrequest = \"POST\"\nheader = \"Content-Type: application/json\"\nheader = \"{KEY_HEADER}: {}\"\ndata-binary = {}\n", key.replace(['"', '\\', '\n', '\r'], ""), serde_json::to_string(&body).unwrap_or_default());
    let mut child = Command::new("curl").args(["-sS", "-K", "-", "-w", "\n%{http_code}", "--max-time", &SECONDS.to_string(), "--proto", "=https"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|_| "Reaching Composio needs curl. Install curl.".to_string())?;
    child.stdin.take().ok_or("no pipe")?.write_all(config.as_bytes()).map_err(|e| e.to_string())?;
    drop(config);
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(format!("Composio can't be reached: {}", String::from_utf8_lossy(&out.stderr).trim().trim_start_matches("curl: ")));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let (body, status) = text.rsplit_once('\n').unwrap_or((&text, ""));
    address(status.trim().parse().unwrap_or(0), body)
}

/// The MCP server's address in a session Composio made, or what went wrong, in words.
fn address(status: u16, body: &str) -> Result<String, String> {
    match status {
        200 | 201 => {}
        401 | 403 => return Err("Composio turned the API key down. Make a new one in Composio's dashboard and add it again.".into()),
        429 => return Err("Composio says too many requests for now. Try again in a minute.".into()),
        s => return Err(format!("Composio answered with an error ({s}).")),
    }
    let v: Value = serde_json::from_str(body).map_err(|_| "Composio sent an answer Riveting can't read.".to_string())?;
    v["mcp"]["url"].as_str().filter(|u| u.starts_with("https://")).map(str::to_string).ok_or_else(|| "Composio's answer had no MCP server in it.".to_string())
}

/// A connection to the person's Composio tool router: a new session, then its MCP server.
pub fn remote(name: &str, key: Option<String>) -> Result<Remote, String> {
    let key = key.ok_or("Composio has no API key saved. Add it in Preferences, under Integrations.")?;
    let address = session(&key)?;
    Ok(Remote::new(name, &address, Some(key)).with_key_header(KEY_HEADER))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_session_gives_its_mcp_address() {
        let made = r#"{"session_id":"trs_1a2b3c","mcp":{"type":"http","url":"https://app.composio.dev/tool_router/v3/trs_1a2b3c/mcp"}}"#;
        assert_eq!(address(201, made).as_deref(), Ok("https://app.composio.dev/tool_router/v3/trs_1a2b3c/mcp"));
        assert!(address(401, "{}").unwrap_err().contains("turned the API key down"));
        assert!(address(201, r#"{"mcp":{"url":"http://plain.example/mcp"}}"#).is_err(), "only an https address is used");
        assert!(address(500, "").unwrap_err().contains("(500)"));
    }

    #[test]
    fn the_key_goes_in_composios_header_not_as_a_bearer() {
        let seen = std::sync::Arc::new(std::sync::Mutex::new(None));
        let s = seen.clone();
        let mut r = Remote::with_sender(
            "Composio",
            "https://app.composio.dev/tool_router/v3/trs_1/mcp",
            Some("sample-not-a-key".into()),
            Box::new(move |q: &crate::remote::Request| {
                *s.lock().unwrap() = Some((q.token.clone(), q.key_header));
                Err("offline".into())
            }),
        )
        .with_key_header(KEY_HEADER);
        let _ = r.open();
        assert_eq!(seen.lock().unwrap().clone(), Some((Some("sample-not-a-key".to_string()), Some("x-api-key"))));
    }
}
