//! Unsubscribing from a list the way its List-Unsubscribe header offers: one request with nothing
//! to fill in (RFC 8058, `List-Unsubscribe-Post: List-Unsubscribe=One-Click`) over HTTPS when the
//! list says it takes one, else a message to its unsubscribe address, else its page in the web
//! browser. Nothing here runs until the person asks: no link is fetched on its own.

use std::io::Write;
use std::process::{Command, Stdio};

/// How to unsubscribe.
#[derive(Clone, Debug, PartialEq)]
pub enum Method {
    /// POST `List-Unsubscribe=One-Click` to this HTTPS address.
    OneClick(String),
    /// Send a message: this `mailto:` address, with its subject and body.
    Mail(String),
    /// Open this page in the browser.
    Page(String),
}

/// The addresses in a List-Unsubscribe header, in order: each one is in angle brackets.
pub fn links(value: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = value;
    while let Some(i) = rest.find('<') {
        let Some(j) = rest[i..].find('>') else { break };
        let link: String = rest[i + 1..i + j].chars().filter(|c| !c.is_whitespace()).collect();
        if !link.is_empty() {
            out.push(link);
        }
        rest = &rest[i + j + 1..];
    }
    out
}

/// How a message's headers say to unsubscribe, best first, or None when they don't.
pub fn method(headers: &[(String, String)]) -> Option<Method> {
    let get = |n: &str| headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(n)).map(|(_, v)| v.as_str());
    let links = links(get("list-unsubscribe")?);
    let scheme = |l: &str, s: &str| l.len() > s.len() && l[..s.len()].eq_ignore_ascii_case(s);
    let https = links.iter().find(|l| scheme(l, "https://"));
    let one_click = get("list-unsubscribe-post").is_some_and(|v| v.replace(' ', "").eq_ignore_ascii_case("list-unsubscribe=one-click"));
    if let (Some(url), true) = (https, one_click) {
        return Some(Method::OneClick(url.clone()));
    }
    if let Some(m) = links.iter().find(|l| scheme(l, "mailto:")) {
        return Some(Method::Mail(m.clone()));
    }
    https.or_else(|| links.iter().find(|l| scheme(l, "http://"))).map(|u| Method::Page(u.clone()))
}

/// How a message's bytes say to unsubscribe.
pub fn method_of(raw: &[u8]) -> Option<Method> {
    method(&crate::mime::parse_headers(raw).0)
}

/// Whether an address is this computer (a stand-in server for checks), which may be plain HTTP.
fn loopback(url: &str) -> bool {
    let rest = url.strip_prefix("http://").unwrap_or("");
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = host.rsplit_once(':').map_or(host, |(h, p)| if p.chars().all(|c| c.is_ascii_digit()) { h } else { host });
    matches!(host, "127.0.0.1" | "localhost" | "[::1]")
}

/// A string for curl's config, quoted.
fn quoted(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"").replace(['\n', '\r'], ""))
}

/// Unsubscribe in one request (RFC 8058): POST `List-Unsubscribe=One-Click`, through curl, with
/// no cookies and no redirects followed. Only HTTPS (or a server on this computer).
pub fn post(url: &str) -> Result<(), String> {
    if !(url.starts_with("https://") || loopback(url)) {
        return Err("The list's unsubscribe address isn't HTTPS.".into());
    }
    let proto = if url.starts_with("https://") { "=https" } else { "=http" };
    let cfg = format!("url = {}\nrequest = \"POST\"\nsilent\nshow-error\nmax-time = 20\nproto = \"{proto}\"\nheader = \"Content-Type: application/x-www-form-urlencoded\"\ndata-binary = \"List-Unsubscribe=One-Click\"\noutput = \"/dev/null\"\nwrite-out = \"%{{http_code}}\"\n", quoted(url));
    let mut child = Command::new("curl").args(["-K", "-"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|_| "Unsubscribing needs curl, which isn't installed.".to_string())?;
    child.stdin.take().ok_or("no input")?.write_all(cfg.as_bytes()).map_err(|e| e.to_string())?;
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    let code: u16 = String::from_utf8_lossy(&out.stdout).trim().parse().unwrap_or(0);
    match code {
        200..=299 => Ok(()),
        0 => Err(String::from_utf8_lossy(&out.stderr).trim().trim_start_matches("curl: ").to_string()),
        c => Err(format!("The list's server answered {c}.")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Read};

    fn h(list: &[(&str, &str)]) -> Vec<(String, String)> {
        list.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    #[test]
    fn the_method_chosen() {
        let both = "<mailto:leave@x.example?subject=unsubscribe>, <https://x.example/u/7>";
        assert_eq!(links(both), ["mailto:leave@x.example?subject=unsubscribe", "https://x.example/u/7"]);
        // One click wants HTTPS and the Post header.
        assert_eq!(method(&h(&[("List-Unsubscribe", both), ("List-Unsubscribe-Post", "List-Unsubscribe=One-Click")])), Some(Method::OneClick("https://x.example/u/7".into())));
        // Without the Post header, the address before the page.
        assert_eq!(method(&h(&[("List-Unsubscribe", both)])), Some(Method::Mail("mailto:leave@x.example?subject=unsubscribe".into())));
        // A Post header but only plain HTTP: no request, the page in the browser.
        assert_eq!(method(&h(&[("list-unsubscribe", "<http://x.example/u>"), ("List-Unsubscribe-Post", "List-Unsubscribe=One-Click")])), Some(Method::Page("http://x.example/u".into())));
        assert_eq!(method(&h(&[("List-Unsubscribe", "<https://x.example/u?a=1&\n b=2>")])), Some(Method::Page("https://x.example/u?a=1&b=2".into())));
        assert_eq!(method(&h(&[("List-Unsubscribe", "no brackets")])), None);
        assert_eq!(method(&h(&[("Subject", "hi")])), None);
        assert_eq!(method_of(b"From: a@x.example\r\nList-Unsubscribe: <MAILTO:a@x.example>\r\n\r\nbody"), Some(Method::Mail("MAILTO:a@x.example".into())));
    }

    #[test]
    fn only_https_or_this_computer() {
        assert!(loopback("http://127.0.0.1:8080/u") && loopback("http://localhost/u") && !loopback("http://example.org/u") && !loopback("http://127.0.0.1.example.org/u"));
        assert!(post("http://example.org/u").is_err());
        assert!(post("ftp://example.org/u").is_err());
    }

    /// A stand-in list server on this computer: one request, its method, path and body.
    #[test]
    fn one_click_posts_the_form() {
        if Command::new("curl").arg("--version").output().is_err() {
            eprintln!("curl isn't installed: skipped");
            return;
        }
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = server.local_addr().unwrap().port();
        let got = std::thread::spawn(move || {
            let (s, _) = server.accept().unwrap();
            let mut r = BufReader::new(s.try_clone().unwrap());
            let mut head = Vec::new();
            let mut len = 0;
            loop {
                let mut l = String::new();
                r.read_line(&mut l).unwrap();
                if l.trim().is_empty() {
                    break;
                }
                if let Some(v) = l.to_ascii_lowercase().strip_prefix("content-length:") {
                    len = v.trim().parse().unwrap();
                }
                head.push(l.trim().to_string());
            }
            let mut body = vec![0; len];
            r.read_exact(&mut body).unwrap();
            let mut s = s;
            s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").unwrap();
            (head, String::from_utf8(body).unwrap())
        });
        post(&format!("http://127.0.0.1:{port}/u/7?l=weekly")).expect("posted");
        let (head, body) = got.join().unwrap();
        assert_eq!(head[0], "POST /u/7?l=weekly HTTP/1.1");
        assert!(head.iter().any(|l| l.eq_ignore_ascii_case("content-type: application/x-www-form-urlencoded")), "{head:?}");
        assert_eq!(body, "List-Unsubscribe=One-Click");
    }
}
