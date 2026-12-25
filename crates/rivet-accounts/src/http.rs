//! Requests over HTTP, made with curl. Everything, the password and the body too, goes to curl as
//! its config on its input, never on a command line or in a file.

use std::io::Write;
use std::net::IpAddr;
use std::process::{Command, Stdio};

/// The most redirects a held-in request follows.
const HOPS: usize = 5;
/// The most a held-in request reads of an answer.
const MAX_ANSWER: u64 = 64 * 1024 * 1024;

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
    /// Holds requests in: with it set, each address on the way (redirects too) must pass it, curl
    /// is pinned to the address checked, and an answer is read up to 64 MiB. A server that makes
    /// requests for the people using it sets it (`net::public`); an app on a person's own
    /// computer leaves it unset and reaches their network as well.
    pub reach: Option<fn(IpAddr) -> bool>,
}

/// A string for curl's config: quoted, with what needs it escaped.
pub(crate) fn quoted(s: &str) -> String {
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

/// One request, over http or https only. Redirects are followed, keeping the method; the sign-in
/// goes only to the site the request started at. With `login.reach` set, every address on the
/// way is checked first (`net::pin`).
pub fn request(method: &str, url: &str, login: &Login, headers: &[(&str, &str)], body: Option<&str>) -> Result<Resp, String> {
    let Some(allow) = login.reach else { return once(method, url, login, headers, body, None) };
    let start = crate::net::origin(url);
    let mut url = url.to_string();
    let mut login = login.clone();
    for _ in 0..=HOPS {
        let pin = crate::net::pin(&url, allow)?;
        let r = once(method, &url, &login, headers, body, Some(&pin))?;
        let next = r.header("Location").filter(|_| matches!(r.status, 301 | 302 | 303 | 307 | 308)).map(|l| crate::net::join(&url, l));
        let Some(next) = next else { return Ok(r) };
        if secure(&url) && !secure(&next) {
            return Err("The server sent this request on to an address that isn't secure.".into());
        }
        if crate::net::origin(&next) != start {
            login = Login { reach: login.reach, ..Login::default() };
        }
        url = next;
    }
    Err("The server sent too many redirects.".into())
}

/// One request to one address. `pin` is set when the caller checked the address: curl then
/// follows no redirect itself, connects to the address checked and reads a capped answer.
fn once(method: &str, url: &str, login: &Login, headers: &[(&str, &str)], body: Option<&str>, pin: Option<&str>) -> Result<Resp, String> {
    let cfg = config(method, url, login, headers, body, pin);
    let mut child = Command::new("curl").args(["-K", "-"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|_| "Reaching the server needs curl, which isn't installed.".to_string())?;
    child.stdin.take().ok_or("no input")?.write_all(cfg.as_bytes()).map_err(|e| e.to_string())?;
    let out = match pin {
        Some(_) => capped(child)?,
        None => child.wait_with_output().map_err(|e| e.to_string())?,
    };
    if !out.status.success() && out.stdout.is_empty() {
        let why = String::from_utf8_lossy(&out.stderr);
        return Err(format!("The server didn't answer ({}).", why.trim().trim_start_matches("curl: ")));
    }
    Ok(parse_response(&String::from_utf8_lossy(&out.stdout)))
}

/// Whether an address is on https.
fn secure(url: &str) -> bool {
    url.get(..8).is_some_and(|s| s.eq_ignore_ascii_case("https://"))
}

/// curl's config for one request. A request that starts on https is never sent on to http: a
/// redirect keeps the method and the body, which for a sign-in is the code or the token.
fn config(method: &str, url: &str, login: &Login, headers: &[(&str, &str)], body: Option<&str>, pin: Option<&str>) -> String {
    let redirects = if secure(url) { "=https" } else { "=http,https" };
    let mut cfg = format!("url = {}\nrequest = {}\nsilent\nshow-error\nmax-time = 60\ndump-header = \"-\"\nproto = \"=http,https\"\nproto-redir = \"{redirects}\"\n", quoted(url), quoted(method));
    match pin {
        Some(pin) => cfg.push_str(&format!("{pin}max-filesize = {MAX_ANSWER}\n")),
        None => cfg.push_str("location\n"),
    }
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
    cfg
}

/// curl's output, read up to [MAX_ANSWER] and a little for the headers: an answer that sends no
/// length can't fill the memory.
fn capped(mut child: std::process::Child) -> Result<std::process::Output, String> {
    use std::io::Read;
    let room = MAX_ANSWER + 256 * 1024;
    let mut stdout = Vec::new();
    child.stdout.take().ok_or("no output")?.take(room + 1).read_to_end(&mut stdout).map_err(|e| e.to_string())?;
    if stdout.len() as u64 > room {
        let _ = child.kill();
        let _ = child.wait();
        return Err("The server's answer was too large.".into());
    }
    let mut stderr = Vec::new();
    if let Some(mut e) = child.stderr.take() {
        let _ = e.read_to_end(&mut stderr);
    }
    let status = child.wait().map_err(|e| e.to_string())?;
    Ok(std::process::Output { status, stdout, stderr })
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
    fn a_request_on_https_is_never_sent_on_to_http_and_its_secrets_stay_in_the_config() {
        let login = Login { user: "ada".into(), pass: "sample \"pass\"".into(), ..Default::default() };
        let cfg = config("POST", "https://dav.example/token", &login, &[("Accept", "application/json")], Some("refresh_token=sample"), None);
        assert!(cfg.contains("proto-redir = \"=https\"\n") && cfg.contains("location\n"), "{cfg}");
        assert!(cfg.contains("user = \"ada:sample \\\"pass\\\"\"\n") && cfg.contains("data-binary = \"refresh_token=sample\"\n"), "{cfg}");
        let plain = config("GET", "http://127.0.0.1:8080/dav", &Login::default(), &[], None, None);
        assert!(plain.contains("proto-redir = \"=http,https\"\n"), "{plain}");
        let token = config("GET", "HTTPS://dav.example/", &Login { token: "sample-token".into(), ..Default::default() }, &[], None, Some("resolve = \"dav.example:443:192.0.2.1\"\n"));
        assert!(token.contains("proto-redir = \"=https\"\n") && token.contains("header = \"Authorization: Bearer sample-token\"\n") && !token.contains("location"), "{token}");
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
