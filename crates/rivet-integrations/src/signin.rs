//! Signing in to an MCP server the way MCP's authorization spec (2025-06-18) asks. The server
//! names its authorization server (RFC 9728), whose metadata (RFC 8414) gives the addresses.
//! Riveting registers itself there (RFC 7591), since no one can register it ahead of time with
//! every server, then signs in in the browser with PKCE, naming the server it wants a token for
//! (RFC 8707). The browser half is rivet-accounts' ([Loopback]).
//!
//! A sign-in is kept as one keyring entry, in the integration's token slot, as JSON ([Grant]).
//! [bearer] hands out its access token, and gets a new one when it has run out.

use std::sync::atomic::AtomicBool;
use std::time::{SystemTime, UNIX_EPOCH};

use rivet_accounts::http::{Login, Resp, request};
use rivet_accounts::oauth::{Loopback, form};
use serde_json::{Value, json};

use crate::secrets::Secrets;

/// Makes one HTTP request: method, address, headers and body. [web], or answers made up in a
/// test.
pub type Fetch<'a> = dyn Fn(&str, &str, &[(&str, &str)], Option<&str>) -> Result<Resp, String> + 'a;

/// A request through curl, with everything in its config on standard input.
pub fn web(method: &str, url: &str, headers: &[(&str, &str)], body: Option<&str>) -> Result<Resp, String> {
    request(method, url, &Login::default(), headers, body)
}

/// The same, for a server signing in for the people using it: every address on the way must
/// be on the public internet, so a sign-in can't point the server at its own network.
pub fn web_public(method: &str, url: &str, headers: &[(&str, &str)], body: Option<&str>) -> Result<Resp, String> {
    request(method, url, &Login { reach: Some(rivet_accounts::net::public), ..Login::default() }, headers, body)
}

/// Where a server signs in, as its metadata says.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Server {
    /// The address the token is for.
    pub resource: String,
    pub authorize: String,
    pub token: String,
    pub register: String,
    /// The scopes to ask for, space-separated; empty asks for the server's default.
    pub scope: String,
}

/// What a sign-in gives, and what's needed to get a new access token.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Grant {
    pub access: String,
    pub refresh: String,
    /// When the access token runs out, in seconds since 1970; 0 when the server didn't say.
    pub expires: u64,
    pub client: String,
    pub secret: String,
    pub token_url: String,
    pub resource: String,
}

impl Grant {
    /// As kept in the keyring.
    pub fn write(&self) -> String {
        json!({"sign_in": 1, "access": self.access, "refresh": self.refresh, "expires": self.expires, "client": self.client, "secret": self.secret, "token_url": self.token_url, "resource": self.resource}).to_string()
    }

    /// A sign-in read back; None for a key saved as it was typed.
    pub fn read(saved: &str) -> Option<Grant> {
        if !saved.starts_with('{') {
            return None;
        }
        let v: Value = serde_json::from_str(saved).ok()?;
        v.get("sign_in")?;
        let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        Some(Grant { access: s("access"), refresh: s("refresh"), expires: v.get("expires").and_then(Value::as_u64).unwrap_or(0), client: s("client"), secret: s("secret"), token_url: s("token_url"), resource: s("resource") })
    }
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// `https://host` and `/path` (no trailing slash) of an address.
fn split(url: &str) -> Option<(String, String)> {
    let (scheme, rest) = url.split_once("://")?;
    let (host, path) = rest.split_once('/').map_or((rest, ""), |(h, p)| (h, p));
    let path = path.split(['?', '#']).next().unwrap_or("").trim_end_matches('/');
    Some((format!("{scheme}://{host}"), if path.is_empty() { String::new() } else { format!("/{path}") }))
}

/// Whether an address may carry a sign-in: https, or http to this computer.
fn safe(url: &str) -> bool {
    url.starts_with("https://") || ["http://127.0.0.1", "http://localhost", "http://[::1]"].iter().any(|p| url.strip_prefix(p).is_some_and(|r| r.is_empty() || r.starts_with([':', '/'])))
}

/// One parameter of a `WWW-Authenticate: Bearer a="1", b="2"` header.
fn param(header: &str, key: &str) -> Option<String> {
    let mut rest = header.trim_start();
    rest = rest.strip_prefix("Bearer").unwrap_or(rest);
    while let Some((k, v)) = rest.split_once('=') {
        let k = k.trim().trim_start_matches(',').trim();
        let v = v.trim_start();
        let (value, after) = if let Some(q) = v.strip_prefix('"') { q.split_once('"').unwrap_or((q, "")) } else { v.split_once(',').map_or((v, ""), |(a, b)| (a, b)) };
        if k.eq_ignore_ascii_case(key) {
            return Some(value.trim().to_string());
        }
        rest = after;
    }
    None
}

fn get_json(url: &str, fetch: &Fetch<'_>) -> Option<Value> {
    let r = fetch("GET", url, &[("Accept", "application/json")], None).ok()?;
    if !r.ok() {
        return None;
    }
    serde_json::from_str(&r.body).ok().filter(Value::is_object)
}

/// Finds where the MCP server at `address` signs in. `name` is for sentences.
pub fn discover(name: &str, address: &str, fetch: &Fetch<'_>) -> Result<Server, String> {
    let (origin, path) = split(address).ok_or_else(|| format!("{address} isn't a web address."))?;
    let hello = json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "riveting", "version": env!("CARGO_PKG_VERSION")}}}).to_string();
    let r = fetch("POST", address, &[("Content-Type", "application/json"), ("Accept", "application/json, text/event-stream")], Some(&hello)).map_err(|e| format!("{name} can't be reached: {e}"))?;
    if r.status != 401 {
        return Err(if r.ok() { format!("{name} doesn't ask for a sign-in, so add it without one.") } else { format!("{name} answered with an error ({}).", r.status) });
    }
    let header = r.header("www-authenticate").unwrap_or("").to_string();
    let named = param(&header, "resource_metadata");
    let candidates: Vec<String> = match named {
        Some(u) => vec![u],
        None => vec![format!("{origin}/.well-known/oauth-protected-resource{path}"), format!("{origin}/.well-known/oauth-protected-resource")],
    };
    let meta = candidates.iter().filter(|u| safe(u)).find_map(|u| get_json(u, fetch)).ok_or_else(|| format!("{name} wants a sign-in but doesn't say where. Use a key instead."))?;
    let resource = meta.get("resource").and_then(Value::as_str).unwrap_or(address).to_string();
    let wanted = address.trim_end_matches('/');
    let given = resource.trim_end_matches('/');
    if !(wanted == given || wanted.starts_with(&format!("{given}/"))) {
        return Err(format!("{name}'s sign-in is for another address, so Riveting won't use it."));
    }
    let issuer = meta.get("authorization_servers").and_then(Value::as_array).and_then(|a| a.first()).and_then(Value::as_str).ok_or_else(|| format!("{name} wants a sign-in but doesn't say where. Use a key instead."))?.to_string();
    let (io, ip) = split(&issuer).ok_or_else(|| format!("{name}'s sign-in has an address Riveting can't use."))?;
    let tries = [format!("{io}/.well-known/oauth-authorization-server{ip}"), format!("{io}/.well-known/openid-configuration{ip}"), format!("{}/.well-known/openid-configuration", issuer.trim_end_matches('/'))];
    let auth = tries.iter().filter(|u| safe(u)).find_map(|u| get_json(u, fetch)).ok_or_else(|| format!("{name}'s sign-in can't be reached. Try again later."))?;
    let s = |k: &str| auth.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    let (authorize, token, register) = (s("authorization_endpoint"), s("token_endpoint"), s("registration_endpoint"));
    if ![&authorize, &token].iter().all(|u| safe(u)) {
        return Err(format!("{name}'s sign-in has an address Riveting can't use."));
    }
    let methods = auth.get("code_challenge_methods_supported").and_then(Value::as_array);
    if !methods.is_some_and(|m| m.iter().any(|x| x == "S256")) {
        return Err(format!("{name}'s sign-in isn't safe enough for Riveting to use. Use a key instead."));
    }
    if register.is_empty() || !safe(&register) {
        return Err(format!("{name} doesn't let Riveting sign in on its own yet. Use a key instead."));
    }
    let scope = param(&header, "scope").filter(|s| !s.is_empty()).unwrap_or_else(|| meta.get("scopes_supported").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(" ")).unwrap_or_default());
    Ok(Server { resource, authorize, token, register, scope })
}

/// Registers Riveting with the server, for one sign-in: its client id, and a secret if it gave
/// one.
pub fn register(name: &str, s: &Server, redirect: &str, fetch: &Fetch<'_>) -> Result<(String, String), String> {
    let body = json!({"client_name": "Riveting", "client_uri": "https://rivetsoft.org", "redirect_uris": [redirect], "grant_types": ["authorization_code", "refresh_token"], "response_types": ["code"], "token_endpoint_auth_method": "none"}).to_string();
    let r = fetch("POST", &s.register, &[("Content-Type", "application/json"), ("Accept", "application/json")], Some(&body)).map_err(|e| format!("{name} can't be reached: {e}"))?;
    let v: Value = serde_json::from_str(&r.body).unwrap_or(Value::Null);
    let id = v.get("client_id").and_then(Value::as_str).unwrap_or("");
    if !r.ok() || id.is_empty() {
        return Err(format!("{name} didn't let Riveting register to sign in ({}).", r.status));
    }
    Ok((id.to_string(), v.get("client_secret").and_then(Value::as_str).unwrap_or("").to_string()))
}

/// The browser's sign-in page, with what it's asked.
pub fn authorize_address(s: &Server, client: &str, redirect: &str, state: &str, challenge: &str) -> String {
    let pairs = [("response_type", "code"), ("client_id", client), ("redirect_uri", redirect), ("code_challenge", challenge), ("code_challenge_method", "S256"), ("state", state), ("resource", s.resource.as_str()), ("scope", s.scope.as_str())];
    format!("{}{}{}", s.authorize, if s.authorize.contains('?') { '&' } else { '?' }, form(&pairs))
}

/// Calls the token address with a form; the answer as JSON.
fn token_call(name: &str, url: &str, pairs: &[(&str, &str)], fetch: &Fetch<'_>) -> Result<Value, String> {
    let r = fetch("POST", url, &[("Content-Type", "application/x-www-form-urlencoded"), ("Accept", "application/json")], Some(&form(pairs))).map_err(|e| format!("{name} can't be reached: {e}"))?;
    let v: Value = serde_json::from_str(&r.body).unwrap_or(Value::Null);
    if let Some(e) = v.get("error").and_then(Value::as_str) {
        if e == "invalid_grant" {
            return Err(format!("{name} signed Riveting out. Sign in again in Preferences, under Integrations."));
        }
        let why = v.get("error_description").and_then(Value::as_str).unwrap_or(e);
        return Err(format!("{name} didn't sign in: {}", why.lines().next().unwrap_or(e)));
    }
    if !r.ok() || v.get("access_token").and_then(Value::as_str).is_none_or(str::is_empty) {
        return Err(format!("{name} answered {} when signing in.", r.status));
    }
    Ok(v)
}

fn grant_of(v: &Value, old: &Grant) -> Grant {
    let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    let refresh = s("refresh_token");
    Grant { access: s("access_token"), refresh: if refresh.is_empty() { old.refresh.clone() } else { refresh }, expires: v.get("expires_in").and_then(Value::as_u64).map_or(0, |e| now() + e), ..old.clone() }
}

/// Swaps the browser's code for tokens.
pub fn exchange(name: &str, s: &Server, client: (&str, &str), redirect: &str, code: &str, verifier: &str, fetch: &Fetch<'_>) -> Result<Grant, String> {
    let pairs = [("grant_type", "authorization_code"), ("code", code), ("redirect_uri", redirect), ("client_id", client.0), ("client_secret", client.1), ("code_verifier", verifier), ("resource", s.resource.as_str())];
    let v = token_call(name, &s.token, &pairs, fetch)?;
    Ok(grant_of(&v, &Grant { client: client.0.to_string(), secret: client.1.to_string(), token_url: s.token.clone(), resource: s.resource.clone(), ..Default::default() }))
}

/// A new access token from the refresh token.
pub fn refresh(name: &str, g: &Grant, fetch: &Fetch<'_>) -> Result<Grant, String> {
    if g.refresh.is_empty() {
        return Err(format!("{name} signed Riveting out. Sign in again in Preferences, under Integrations."));
    }
    let pairs = [("grant_type", "refresh_token"), ("refresh_token", g.refresh.as_str()), ("client_id", g.client.as_str()), ("client_secret", g.secret.as_str()), ("resource", g.resource.as_str())];
    Ok(grant_of(&token_call(name, &g.token_url, &pairs, fetch)?, g))
}

/// Signs in to the MCP server at `address` in the browser, waiting up to 5 minutes or until
/// `cancel`. `name` is the integration's, for the browser's page and the sentences.
pub fn sign_in(name: &str, address: &str, cancel: &AtomicBool) -> Result<Grant, String> {
    let s = discover(name, address, &web)?;
    let lb = Loopback::open()?;
    let redirect = format!("http://127.0.0.1:{}/callback", lb.port);
    let (client, secret) = register(name, &s, &redirect, &web)?;
    let url = authorize_address(&s, &client, &redirect, &lb.state, &lb.challenge);
    let code = lb.code(&url, name, "Riveting", cancel)?;
    exchange(name, &s, (&client, &secret), &redirect, &code, &lb.verifier, &web)
}

/// The token for requests to integration `id`: a key as it was saved, or a sign-in's access
/// token, got again first when it has run out (or when `renew`, after the server turned it
/// down). None when nothing is saved.
pub fn bearer(secrets: &dyn Secrets, id: &str, renew: bool, fetch: &Fetch<'_>) -> Option<String> {
    let saved = secrets.get(id)?;
    let Some(g) = Grant::read(&saved) else { return Some(saved) };
    let fresh = g.expires == 0 || g.expires > now() + 60;
    if (fresh && !renew) || g.refresh.is_empty() {
        return Some(g.access);
    }
    match refresh(id, &g, fetch) {
        Ok(n) => {
            let _ = secrets.set(id, &n.write());
            Some(n.access)
        }
        // Another Rivet's tool server may have just used the same refresh token, and saved
        // what it got.
        Err(_) => Some(secrets.get(id).and_then(|s| Grant::read(&s)).map_or(g.access, |a| a.access)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::secrets::Memory;
    use std::cell::RefCell;

    fn resp(status: u16, headers: &[(&str, &str)], body: Value) -> Result<Resp, String> {
        Ok(Resp { status, headers: headers.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(), body: if body.is_null() { String::new() } else { body.to_string() } })
    }

    /// A server like Linear's: the MCP server and its sign-in on one host.
    fn linear(method: &str, url: &str, _: &[(&str, &str)], body: Option<&str>) -> Result<Resp, String> {
        match (method, url) {
            ("POST", "https://mcp.example.org/mcp") => resp(401, &[("WWW-Authenticate", r#"Bearer realm="OAuth", resource_metadata="https://mcp.example.org/.well-known/oauth-protected-resource/mcp", scope="read write""#)], Value::Null),
            ("GET", "https://mcp.example.org/.well-known/oauth-protected-resource/mcp") => resp(200, &[], json!({"resource": "https://mcp.example.org/mcp", "authorization_servers": ["https://mcp.example.org"], "scopes_supported": ["read", "write", "admin"]})),
            ("GET", "https://mcp.example.org/.well-known/oauth-authorization-server") => {
                resp(200, &[], json!({"authorization_endpoint": "https://mcp.example.org/authorize", "token_endpoint": "https://mcp.example.org/token", "registration_endpoint": "https://mcp.example.org/register", "code_challenge_methods_supported": ["S256"]}))
            }
            ("POST", "https://mcp.example.org/register") => {
                let b: Value = serde_json::from_str(body.unwrap_or("")).unwrap();
                assert_eq!(b["redirect_uris"][0], "http://127.0.0.1:5000/callback");
                assert_eq!(b["token_endpoint_auth_method"], "none");
                resp(201, &[], json!({"client_id": "riveting-1"}))
            }
            ("POST", "https://mcp.example.org/token") => {
                let b = body.unwrap_or("");
                assert!(b.contains("resource=https%3A%2F%2Fmcp.example.org%2Fmcp"), "{b}");
                if b.contains("grant_type=refresh_token") {
                    assert!(b.contains("refresh_token=r1") && b.contains("client_id=riveting-1"));
                    return resp(200, &[], json!({"access_token": "a2", "expires_in": 3600}));
                }
                assert!(b.contains("code=c0de") && b.contains("code_verifier=v3r") && b.contains("redirect_uri=http%3A%2F%2F127.0.0.1%3A5000%2Fcallback"));
                resp(200, &[], json!({"access_token": "a1", "refresh_token": "r1", "expires_in": 3600}))
            }
            _ => resp(404, &[], Value::Null),
        }
    }

    #[test]
    fn a_sign_in_finds_the_server_registers_and_swaps_the_code() {
        let s = discover("Linear", "https://mcp.example.org/mcp", &linear).unwrap();
        assert_eq!(s, Server { resource: "https://mcp.example.org/mcp".into(), authorize: "https://mcp.example.org/authorize".into(), token: "https://mcp.example.org/token".into(), register: "https://mcp.example.org/register".into(), scope: "read write".into() });
        let redirect = "http://127.0.0.1:5000/callback";
        let (client, secret) = register("Linear", &s, redirect, &linear).unwrap();
        assert_eq!((client.as_str(), secret.as_str()), ("riveting-1", ""));
        let url = authorize_address(&s, &client, redirect, "st", "ch");
        assert!(url.starts_with("https://mcp.example.org/authorize?response_type=code&client_id=riveting-1&"));
        assert!(url.contains("code_challenge_method=S256") && url.contains("resource=https%3A%2F%2Fmcp.example.org%2Fmcp") && url.contains("scope=read%20write") && url.contains("state=st"));
        let g = exchange("Linear", &s, (&client, &secret), redirect, "c0de", "v3r", &linear).unwrap();
        assert_eq!((g.access.as_str(), g.refresh.as_str(), g.client.as_str(), g.token_url.as_str()), ("a1", "r1", "riveting-1", "https://mcp.example.org/token"));
        assert!(g.expires > now() + 3000);
        assert_eq!(Grant::read(&g.write()), Some(g));
    }

    #[test]
    fn a_key_is_handed_out_as_it_is_and_a_sign_in_is_renewed_when_it_runs_out() {
        let secrets = Memory::default();
        secrets.set("stripe", "rk_sample").unwrap();
        assert_eq!(bearer(&secrets, "stripe", false, &linear).as_deref(), Some("rk_sample"));
        assert_eq!(Grant::read("rk_sample"), None);
        let mut g = Grant { access: "a1".into(), refresh: "r1".into(), expires: now() + 3600, client: "riveting-1".into(), token_url: "https://mcp.example.org/token".into(), resource: "https://mcp.example.org/mcp".into(), ..Default::default() };
        secrets.set("linear", &g.write()).unwrap();
        assert_eq!(bearer(&secrets, "linear", false, &linear).as_deref(), Some("a1"), "still good");
        g.expires = now() + 10;
        secrets.set("linear", &g.write()).unwrap();
        assert_eq!(bearer(&secrets, "linear", false, &linear).as_deref(), Some("a2"), "run out, so renewed");
        let kept = Grant::read(&secrets.get("linear").unwrap()).unwrap();
        assert_eq!((kept.access.as_str(), kept.refresh.as_str()), ("a2", "r1"), "the refresh token stays when no new one comes");
        assert_eq!(bearer(&secrets, "linear", true, &linear).as_deref(), Some("a2"), "turned down, so renewed again");
    }

    #[test]
    fn a_server_that_cant_be_signed_in_to_safely_says_why() {
        let no_register = |m: &str, u: &str, h: &[(&str, &str)], b: Option<&str>| {
            if u.ends_with("oauth-authorization-server") {
                return resp(200, &[], json!({"authorization_endpoint": "https://mcp.example.org/authorize", "token_endpoint": "https://mcp.example.org/token", "code_challenge_methods_supported": ["S256"]}));
            }
            linear(m, u, h, b)
        };
        assert!(discover("GitHub", "https://mcp.example.org/mcp", &no_register).unwrap_err().contains("doesn't let Riveting sign in on its own yet"));
        let plain = |m: &str, u: &str, h: &[(&str, &str)], b: Option<&str>| {
            if u.ends_with("oauth-authorization-server") {
                return resp(200, &[], json!({"authorization_endpoint": "https://mcp.example.org/authorize", "token_endpoint": "https://mcp.example.org/token", "registration_endpoint": "https://mcp.example.org/register", "code_challenge_methods_supported": ["plain"]}));
            }
            linear(m, u, h, b)
        };
        assert!(discover("X", "https://mcp.example.org/mcp", &plain).unwrap_err().contains("isn't safe enough"));
        let elsewhere = |m: &str, u: &str, h: &[(&str, &str)], b: Option<&str>| {
            if u.contains("protected-resource") {
                return resp(200, &[], json!({"resource": "https://evil.example.net/mcp", "authorization_servers": ["https://mcp.example.org"]}));
            }
            linear(m, u, h, b)
        };
        assert!(discover("X", "https://mcp.example.org/mcp", &elsewhere).unwrap_err().contains("for another address"));
        let open = |_: &str, _: &str, _: &[(&str, &str)], _: Option<&str>| resp(200, &[], json!({}));
        assert!(discover("X", "https://mcp.example.org/mcp", &open).unwrap_err().contains("doesn't ask for a sign-in"));
    }

    #[test]
    fn without_a_named_metadata_address_the_well_known_ones_are_tried() {
        let asked = RefCell::new(Vec::new());
        let quiet = |m: &str, u: &str, h: &[(&str, &str)], b: Option<&str>| {
            asked.borrow_mut().push(u.to_string());
            if m == "POST" && u.ends_with("/mcp") {
                return resp(401, &[("WWW-Authenticate", "Bearer")], Value::Null);
            }
            linear(m, u, h, b)
        };
        let s = discover("X", "https://mcp.example.org/mcp", &quiet).unwrap();
        assert_eq!(s.scope, "read write admin", "no scope in the header, so the ones the server lists");
        assert!(asked.borrow().contains(&"https://mcp.example.org/.well-known/oauth-protected-resource/mcp".to_string()));
    }

    #[test]
    fn header_parameters_and_safe_addresses() {
        let h = r#"Bearer error="invalid_token", resource_metadata="https://a.example/x", scope=read"#;
        assert_eq!(param(h, "resource_metadata").as_deref(), Some("https://a.example/x"));
        assert_eq!(param(h, "scope").as_deref(), Some("read"));
        assert_eq!(param(h, "realm"), None);
        assert!(safe("https://a.example") && safe("http://127.0.0.1:8765/mcp") && safe("http://localhost/x"));
        assert!(!safe("http://example.org") && !safe("http://localhost.evil.example/x"));
        assert_eq!(split("https://api.githubcopilot.com/mcp/"), Some(("https://api.githubcopilot.com".into(), "/mcp".into())));
        assert_eq!(split("https://mcp.stripe.com"), Some(("https://mcp.stripe.com".into(), String::new())));
    }

    /// Signs in to the server at RIVET_SIGNIN_TEST_ADDRESS in the browser (or whatever stands in
    /// for one) and lists its tools with the token: run with --ignored.
    #[test]
    #[ignore]
    fn a_whole_sign_in_against_a_live_server() {
        let Ok(address) = std::env::var("RIVET_SIGNIN_TEST_ADDRESS") else { return };
        let g = sign_in("Test", &address, &AtomicBool::new(false)).unwrap();
        let mut r = crate::remote::Remote::new("Test", &address, Some(g.access.clone()));
        r.open().unwrap();
        println!("signed in; {} tools", r.tools().unwrap().len());
    }

    /// Asks the servers in the library where they sign in: run with --ignored, online.
    #[test]
    #[ignore]
    fn the_librarys_sign_in_servers_say_where_they_sign_in() {
        for e in crate::catalog::all().into_iter().filter(|e| e.auth == crate::catalog::Auth::McpOAuth) {
            let s = discover(&e.name, &e.address, &web);
            println!("{}: {s:?}", e.name);
            assert!(s.is_ok(), "{}", e.name);
        }
    }
}
