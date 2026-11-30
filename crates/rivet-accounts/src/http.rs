//! Requests over HTTP, made with curl. Everything, the password and the body too, goes to curl as
//! its config on its input, never on a command line or in a file.

use std::io::Write;
use std::process::{Command, Stdio};

/// An answer from the server.
#[derive(Debug, Default)]
pub struct Resp {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

impl Resp {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
    }

    /// A 2xx answer.
    pub fn ok(&self) -> bool {
        (200..300).contains(&self.status)
    }
}

/// Who to sign in as, for a request: a user name and password, or a token from a sign-in.
#[derive(Clone, Default)]
pub struct Login {
    pub user: String,
    pub pass: String,
    pub token: String,
}

/// A string for curl's config: quoted, with what needs it escaped.
fn quoted(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// One request. Redirects are followed, keeping the method.
pub fn request(method: &str, url: &str, login: &Login, headers: &[(&str, &str)], body: Option<&str>) -> Result<Resp, String> {
    let mut cfg = format!("url = {}\nrequest = {}\nsilent\nshow-error\nlocation\nmax-time = 60\ndump-header = \"-\"\n", quoted(url), quoted(method));
    if !login.user.is_empty() {
        cfg.push_str(&format!("user = {}\n", quoted(&format!("{}:{}", login.user, login.pass))));
    }
    if !login.token.is_empty() {
        cfg.push_str(&format!("header = {}\n", quoted(&format!("Authorization: Bearer {}", login.token))));
    }
    for (k, v) in headers {
        cfg.push_str(&format!("header = {}\n", quoted(&format!("{k}: {v}"))));
    }
    if let Some(b) = body {
        cfg.push_str(&format!("data-binary = {}\n", quoted(b)));
    }
    let mut child = Command::new("curl").args(["-K", "-"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|_| "Reaching the server needs curl, which isn't installed.".to_string())?;
    child.stdin.take().ok_or("no input")?.write_all(cfg.as_bytes()).map_err(|e| e.to_string())?;
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if !out.status.success() && out.stdout.is_empty() {
        let why = String::from_utf8_lossy(&out.stderr);
        return Err(format!("The server didn't answer ({}).", why.trim().trim_start_matches("curl: ")));
    }
    Ok(parse_response(&String::from_utf8_lossy(&out.stdout)))
}

/// A file from the web as bytes, up to `max` bytes (a picture in a message). Only http and https.
pub fn download(url: &str, max: u64) -> Result<Vec<u8>, String> {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err("Only web addresses can be fetched.".into());
    }
    let cfg = format!("url = {}\nsilent\nshow-error\nfail\nlocation\nmax-time = 30\nmax-filesize = {max}\nproto = \"=http,https\"\n", quoted(url));
    let mut child = Command::new("curl").args(["-K", "-"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|_| "Reaching the server needs curl, which isn't installed.".to_string())?;
    child.stdin.take().ok_or("no input")?.write_all(cfg.as_bytes()).map_err(|e| e.to_string())?;
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().trim_start_matches("curl: ").to_string());
    }
    Ok(out.stdout)
}

/// Headers then body, as curl gives them; after a redirect or a `100 Continue` the last block of
/// headers is the answer's.
fn parse_response(text: &str) -> Resp {
    let mut r = Resp::default();
    let mut rest = text;
    while rest.starts_with("HTTP/") {
        let (block, after) = match rest.find("\r\n\r\n") {
            Some(i) => (&rest[..i], &rest[i + 4..]),
            None => (rest, ""),
        };
        let mut lines = block.lines();
        r.status = lines.next().and_then(|l| l.split_whitespace().nth(1)).and_then(|s| s.parse().ok()).unwrap_or(0);
        r.headers = lines.filter_map(|l| l.split_once(':')).map(|(k, v)| (k.trim().to_string(), v.trim().to_string())).collect();
        rest = after;
    }
    r.body = rest.to_string();
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curl_config_strings_are_escaped() {
        assert_eq!(quoted("a\"b\\c\nd"), "\"a\\\"b\\\\c\\nd\"");
    }

    #[test]
    fn the_last_header_block_is_the_answer() {
        let r = parse_response("HTTP/1.1 100 Continue\r\n\r\nHTTP/1.1 201 Created\r\nETag: \"42\"\r\n\r\nbody");
        assert_eq!(r.status, 201);
        assert_eq!(r.header("etag"), Some("\"42\""));
        assert_eq!(r.body, "body");
        assert!(r.ok());
    }
}
