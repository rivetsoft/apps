//! Signing in to Google and Microsoft: OAuth 2.0 for a program on the desktop (RFC 8252), in the
//! browser. A port on this computer's loopback address hears the browser come back with a code,
//! the code is swapped for tokens, with PKCE so a code caught on the way is no use to anyone else.
//! The long-lived token is kept in the keyring; the short one that requests carry is kept only in
//! memory, and asked for again as it runs out.
//!
//! Rivet signs in as its own registered app, whose client IDs a release build is given. Someone
//! can use their own instead (their own Google Cloud project or Microsoft Entra registration),
//! kept with the account.
//!
//! Each app asks for what it needs (`Service`). Google is asked to add to what the person granted
//! before, and Microsoft keeps each consent with the app's registration, so after Rivet Calendar
//! and Rivet Mail have both signed in to one account, its newest token serves both (`signins`).

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::error::{Error, ErrorKind};
use crate::http::{Login, request};

/// Who an account signs in with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Provider {
    Google,
    Microsoft,
}

/// What an app signs in for: the access it asks the provider for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Service {
    /// Rivet Calendar: calendars and their events.
    Calendar,
    /// Rivet Mail: reading mail over IMAP and sending it over SMTP, and the address signed in as.
    Mail,
    /// Riveting's integrations: reading calendars for a Rivet, and the address signed in as.
    Rivets,
    /// Rivet Contacts: the address book. Asked as an addition to a sign-in Calendar or Mail
    /// already made, never as a second sign-in for the same account. See [`Service::incremental`].
    Contacts,
}

impl Service {
    pub fn key(self) -> &'static str {
        match self {
            Service::Calendar => "calendar",
            Service::Mail => "mail",
            Service::Rivets => "rivets",
            Service::Contacts => "contacts",
        }
    }

    pub fn from_key(k: &str) -> Option<Service> {
        match k {
            "calendar" => Some(Service::Calendar),
            "mail" => Some(Service::Mail),
            "rivets" => Some(Service::Rivets),
            "contacts" => Some(Service::Contacts),
            _ => None,
        }
    }

    /// The app that signs in for it, as the browser's page names it.
    pub fn app(self) -> &'static str {
        match self {
            Service::Calendar => "Rivet Calendar",
            Service::Mail => "Rivet Mail",
            Service::Rivets => "Riveting",
            Service::Contacts => "Rivet Contacts",
        }
    }

    /// The scopes asked for. Mail's include `openid email`, whose answer says which address was
    /// signed in to (IMAP and SMTP need it to sign in with the token).
    pub fn scope(self, p: Provider) -> &'static str {
        match (self, p) {
            (Service::Calendar, Provider::Google) => "https://www.googleapis.com/auth/calendar",
            (Service::Calendar, Provider::Microsoft) => "offline_access Calendars.ReadWrite User.Read",
            (Service::Mail, Provider::Google) => "openid email https://mail.google.com/",
            (Service::Mail, Provider::Microsoft) => "offline_access openid email https://outlook.office.com/IMAP.AccessAsUser.All https://outlook.office.com/SMTP.Send",
            (Service::Rivets, Provider::Google) => "openid email https://www.googleapis.com/auth/calendar.readonly",
            (Service::Rivets, Provider::Microsoft) => "offline_access openid email Calendars.Read User.Read",
            // People API, read and write. `openid email` so a contacts-only sign-in still knows
            // the address; added to a Calendar or Mail grant, those scopes are already there.
            (Service::Contacts, Provider::Google) => "openid email https://www.googleapis.com/auth/contacts",
            (Service::Contacts, Provider::Microsoft) => "offline_access Contacts.ReadWrite User.Read",
        }
    }

    /// The scopes to ask for when an account is already signed in: what `self` needs, plus every
    /// scope already granted. Google keeps earlier scopes on the token (`include_granted_scopes`
    /// on the sign-in page); Microsoft's token is only what this request names, so the union is
    /// what keeps Calendar and Mail working when Contacts is added. One sign-in, grown, never a
    /// second one for the same account.
    pub fn incremental(self, provider: Provider, granted: &[String]) -> String {
        let mut out: Vec<String> = self.scope(provider).split_whitespace().map(str::to_string).collect();
        for s in granted {
            if !s.is_empty() && !out.iter().any(|h| h == s) {
                out.push(s.clone());
            }
        }
        out.join(" ")
    }
}

/// An app registered with a provider: its client ID, and for Google the secret that goes with it
/// (Google gives desktop apps one too, though it can't be kept secret in a program anyone can
/// read; PKCE is what protects the sign-in).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Client {
    pub id: String,
    pub secret: String,
    /// Which Microsoft accounts the registration takes; Google's clients ignore it.
    pub audience: Audience,
}

/// Which accounts a Microsoft registration signs in, as its "Supported account types" says. It
/// picks where the sign-in goes: a registration for personal accounts only is turned away at the
/// address for both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Audience {
    /// Personal and work or school accounts (`common`).
    #[default]
    Any,
    /// Personal accounts only: Outlook.com, Hotmail (`consumers`).
    Personal,
    /// Work or school accounts only (`organizations`).
    Work,
}

impl Audience {
    pub const ALL: [Audience; 3] = [Audience::Any, Audience::Personal, Audience::Work];

    pub fn key(self) -> &'static str {
        match self {
            Audience::Any => "common",
            Audience::Personal => "consumers",
            Audience::Work => "organizations",
        }
    }

    pub fn from_key(k: &str) -> Audience {
        match k.trim() {
            "consumers" => Audience::Personal,
            "organizations" => Audience::Work,
            _ => Audience::Any,
        }
    }
}

impl Client {
    /// A Google client from the JSON file Google Cloud's console downloads for it
    /// (`{"installed": {"client_id": …, "client_secret": …}}`), or None when it isn't one.
    pub fn from_json(text: &str) -> Option<Client> {
        let v: Value = serde_json::from_str(text.trim()).ok()?;
        let c = v.get("installed").or_else(|| v.get("web")).unwrap_or(&v);
        let id = c.get("client_id")?.as_str()?.trim().to_string();
        let secret = c.get("client_secret").and_then(Value::as_str).unwrap_or("").trim().to_string();
        (!id.is_empty()).then_some(Client { id, secret, audience: Audience::Any })
    }
}

/// Rivet's own registrations, set when a release is built:
/// `RIVET_GOOGLE_CLIENT_ID`, `RIVET_GOOGLE_CLIENT_SECRET` and `RIVET_MICROSOFT_CLIENT_ID`.
/// `docs/calendar-accounts.md` says how they're registered.
const GOOGLE_ID: Option<&str> = option_env!("RIVET_GOOGLE_CLIENT_ID");
const GOOGLE_SECRET: Option<&str> = option_env!("RIVET_GOOGLE_CLIENT_SECRET");
const MICROSOFT_ID: Option<&str> = option_env!("RIVET_MICROSOFT_CLIENT_ID");

impl Provider {
    pub fn name(self) -> &'static str {
        match self {
            Provider::Google => "Google",
            Provider::Microsoft => "Microsoft",
        }
    }

    /// As the accounts files write it.
    pub fn key(self) -> &'static str {
        match self {
            Provider::Google => "google",
            Provider::Microsoft => "microsoft",
        }
    }

    pub fn from_key(k: &str) -> Option<Provider> {
        match k {
            "google" => Some(Provider::Google),
            "microsoft" => Some(Provider::Microsoft),
            _ => None,
        }
    }

    /// Rivet's own registration, when this build has one.
    pub fn builtin(self) -> Option<Client> {
        let (id, secret) = match self {
            Provider::Google => (GOOGLE_ID, GOOGLE_SECRET),
            Provider::Microsoft => (MICROSOFT_ID, None),
        };
        let id = id.map(str::trim).filter(|i| !i.is_empty())?;
        Some(Client { id: id.to_string(), secret: secret.unwrap_or("").trim().to_string(), audience: Audience::Any })
    }

    /// Whether this provider's apps need a client secret as well as the ID.
    pub fn wants_secret(self) -> bool {
        self == Provider::Google
    }

    fn auth_url(self, client: &Client) -> String {
        match self {
            Provider::Google => "https://accounts.google.com/o/oauth2/v2/auth".into(),
            Provider::Microsoft => format!("https://login.microsoftonline.com/{}/oauth2/v2.0/authorize", client.audience.key()),
        }
    }

    fn token_url(self, client: &Client) -> String {
        match self {
            Provider::Google => "https://oauth2.googleapis.com/token".into(),
            Provider::Microsoft => format!("https://login.microsoftonline.com/{}/oauth2/v2.0/token", client.audience.key()),
        }
    }

    /// Where the browser is sent back to. Microsoft takes `localhost` with any port for a
    /// desktop app; Google takes the loopback address with any port.
    fn redirect(self, port: u16) -> String {
        match self {
            Provider::Google => format!("http://127.0.0.1:{port}"),
            Provider::Microsoft => format!("http://localhost:{port}"),
        }
    }
}

/// What a sign-in gives.
#[derive(Clone, Debug, Default)]
pub struct Tokens {
    pub access: String,
    pub refresh: String,
    pub expires: u64,
    /// The address signed in to, when the scopes asked for it (`openid email`).
    pub email: String,
}

/// Percent-encoding for a query or a form.
pub fn encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// A form or query string, leaving out empty values.
pub fn form(pairs: &[(&str, &str)]) -> String {
    pairs.iter().filter(|(_, v)| !v.is_empty()).map(|(k, v)| format!("{}={}", encode(k), encode(v))).collect::<Vec<_>>().join("&")
}

/// Bytes from the system's random source. A sign-in can't go on without them, so a system that
/// can't give them stops here rather than signing in with a guessable state and verifier.
fn random(n: usize) -> Vec<u8> {
    let mut buf = vec![0u8; n];
    std::fs::File::open("/dev/urandom").and_then(|mut f| std::io::Read::read_exact(&mut f, &mut buf)).expect("the system's random numbers");
    buf
}

/// Base64 for addresses, with no padding (RFC 4648 §5).
fn b64url(data: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    for chunk in data.chunks(3) {
        let n = chunk.iter().enumerate().fold(0u32, |n, (i, b)| n | (*b as u32) << (16 - 8 * i));
        for i in 0..=chunk.len() {
            out.push(A[(n >> (18 - 6 * i) & 63) as usize] as char);
        }
    }
    out
}

/// Base64 for addresses read back, padded or not; None when it isn't base64.
fn b64url_decode(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let (mut acc, mut bits) = (0u32, 0);
    for c in s.trim_end_matches('=').bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'-' | b'+' => 62,
            b'_' | b'/' => 63,
            _ => return None,
        } as u32;
        acc = acc << 6 | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits & 0xff) as u8);
        }
    }
    Some(out)
}

/// The address in an OpenID Connect ID token: its middle part is JSON with `email` (Google) or
/// `email` and `preferred_username` (Microsoft). The token came straight from the provider over
/// TLS, so its signature isn't checked here.
pub fn id_token_email(token: &str) -> Option<String> {
    let claims: Value = serde_json::from_slice(&b64url_decode(token.split('.').nth(1)?)?).ok()?;
    ["email", "preferred_username", "upn"].iter().find_map(|k| claims.get(*k).and_then(Value::as_str).filter(|v| address_like(v)).map(str::to_string))
}

/// Whether a claim reads as an address: it names the sign-in in the sign-ins file and the
/// keyring, so nothing in it may start a new line or a new section there.
fn address_like(v: &str) -> bool {
    v.contains('@') && v.len() <= 320 && !v.chars().any(|c| c.is_control() || c.is_whitespace() || matches!(c, '[' | ']' | '='))
}

/// SHA-256 (FIPS 180-4), for the PKCE challenge.
fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for block in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([block[4 * i], block[4 * i + 1], block[4 * i + 2], block[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (x, y) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *x = x.wrapping_add(y);
        }
    }
    let mut out = [0u8; 32];
    for (i, x) in h.iter().enumerate() {
        out[4 * i..4 * i + 4].copy_from_slice(&x.to_be_bytes());
    }
    out
}

/// A query string's values (`a=1&b=x%20y`).
fn query(q: &str) -> HashMap<String, String> {
    q.split('&').filter_map(|p| p.split_once('=')).map(|(k, v)| (k.to_string(), rivet_xdg::places::percent_decode(&v.replace('+', " ")))).collect()
}

/// The page the browser shows after coming back.
fn answer(stream: &mut TcpStream, app: &str, ok: bool) {
    let (title, line) = if ok { ("Signed in", format!("{app} is signed in. You can close this tab.")) } else { ("Not signed in", format!("{app} wasn't signed in. You can close this tab and try again.")) };
    let body = format!("<!doctype html><meta charset=utf-8><title>{title}</title><body style=\"font:16px system-ui,sans-serif;display:grid;place-items:center;height:90vh;margin:0\"><div><h1 style=\"font-size:22px\">{title}</h1><p>{line}</p></div>");
    let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
}

/// The token endpoint's answer, or why there's none.
fn token_call(p: Provider, client: &Client, pairs: &[(&str, &str)]) -> Result<Value, Error> {
    let r = request("POST", &p.token_url(client), &Login::default(), &[("Content-Type", "application/x-www-form-urlencoded"), ("Accept", "application/json")], Some(&form(pairs)))?;
    let v: Value = serde_json::from_str(&r.body).unwrap_or(Value::Null);
    match token_error(p, r.status, &v) {
        Some(e) => Err(e),
        None => Ok(v),
    }
}

/// Why the token endpoint gave no token, from its status and answer; None when it gave one.
fn token_error(p: Provider, status: u16, v: &Value) -> Option<Error> {
    if let Some(e) = v.get("error").and_then(Value::as_str) {
        if e == "invalid_grant" {
            return Some(Error::new(ErrorKind::SignedOut, format!("{} signed this account out: remove it and add it again.", p.name())));
        }
        let why = v.get("error_description").and_then(Value::as_str).unwrap_or(e);
        return Some(Error::new(ErrorKind::Refused, format!("{} didn't sign in: {}", p.name(), why.lines().next().unwrap_or(e))));
    }
    // A busy or broken server is tried again later; only a 4xx turns the sign-in down.
    let kind = if (400..500).contains(&status) && status != 429 { ErrorKind::Refused } else { ErrorKind::Other };
    (status != 200).then(|| Error::new(kind, format!("{} answered {} when signing in.", p.name(), status)))
}

fn tokens_of(v: &Value) -> Tokens {
    let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    Tokens { access: s("access_token"), refresh: s("refresh_token"), expires: v.get("expires_in").and_then(Value::as_u64).unwrap_or(3600), email: id_token_email(&s("id_token")).unwrap_or_default() }
}

/// The sign-in page's address, with what it's asked.
fn auth_address(p: Provider, client: &Client, scope: &str, redirect: &str, state: &str, challenge: &str) -> String {
    let mut pairs = vec![("client_id", client.id.as_str()), ("redirect_uri", redirect), ("response_type", "code"), ("scope", scope), ("state", state), ("code_challenge", challenge), ("code_challenge_method", "S256")];
    if p == Provider::Google {
        // A refresh token every time, so a second sign-in still gets one; and what was granted
        // to Rivet before is kept in the new grant, so one token serves Calendar and Mail.
        pairs.extend([("access_type", "offline"), ("prompt", "consent"), ("include_granted_scopes", "true")]);
    } else {
        pairs.push(("prompt", "select_account"));
    }
    format!("{}?{}", p.auth_url(client), form(&pairs))
}

/// The browser half of a sign-in from the desktop (RFC 8252): a port on this computer's loopback
/// address for the browser to come back to, and the PKCE pair and state that go with it. Any
/// OAuth server can use it: Google's and Microsoft's here, and an MCP server's in
/// `rivet-integrations`.
pub struct Loopback {
    listener: TcpListener,
    v6: Option<TcpListener>,
    pub port: u16,
    /// Sent with the request and checked when the browser comes back.
    pub state: String,
    /// Kept until the code is swapped for tokens.
    pub verifier: String,
    /// Sent with the request (S256).
    pub challenge: String,
}

impl Loopback {
    pub fn open() -> Result<Loopback, String> {
        let (listener, v6, port) = listeners()?;
        for l in std::iter::once(&listener).chain(v6.as_ref()) {
            l.set_nonblocking(true).map_err(|e| e.to_string())?;
        }
        let verifier = b64url(&random(32));
        let challenge = b64url(&sha256(verifier.as_bytes()));
        Ok(Loopback { listener, v6, port, state: b64url(&random(16)), verifier, challenge })
    }

    /// Opens `url` in the browser and waits (up to 5 minutes, or until `cancel`) for the code it
    /// comes back with. `who` is the server signed in to and `app` what signs in, as the sentences
    /// and the browser's page name them.
    pub fn code(&self, url: &str, who: &str, app: &str, cancel: &AtomicBool) -> Result<String, String> {
        rivet_xdg::launch::open_url(url).map_err(|e| format!("Couldn't open the browser: {e}"))?;
        self.wait(who, app, cancel)
    }

    /// Waits for the browser to come back with the code. Anything else that reaches the port
    /// (another program on this computer, a page in the browser) is turned away and the wait
    /// goes on: only a request carrying this sign-in's state ends it.
    fn wait(&self, who: &str, app: &str, cancel: &AtomicBool) -> Result<String, String> {
        let until = Instant::now() + Duration::from_secs(300);
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Err("Signing in was stopped.".into());
            }
            if Instant::now() > until {
                return Err("Signing in took too long: try again.".into());
            }
            let got = std::iter::once(&self.listener).chain(self.v6.as_ref()).find_map(|l| l.accept().ok());
            let Some((mut stream, _)) = got else {
                std::thread::sleep(Duration::from_millis(150));
                continue;
            };
            let _ = stream.set_nonblocking(false);
            let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
            // A request line is short: one that isn't is read no further, so nothing that
            // connects can fill the memory or hold the wait with a line that never ends.
            let mut line = Vec::new();
            let _ = BufReader::new(&stream).take(REQUEST_LINE).read_until(b'\n', &mut line);
            let line = String::from_utf8_lossy(&line);
            // `GET /?code=…&state=… HTTP/1.1`; anything else (a favicon) is turned away.
            let target = line.split_whitespace().nth(1).unwrap_or("");
            let Some((_, q)) = target.split_once('?') else {
                let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                continue;
            };
            let q = query(q);
            if q.get("state") != Some(&self.state) {
                answer(&mut stream, app, false);
                continue;
            }
            match (q.get("code"), q.get("error")) {
                (Some(c), _) => {
                    answer(&mut stream, app, true);
                    return Ok(c.clone());
                }
                (None, Some(e)) => {
                    answer(&mut stream, app, false);
                    return Err(if e == "access_denied" { "Signing in was turned down.".into() } else { format!("{who} didn't sign in: {e}") });
                }
                (None, None) => answer(&mut stream, app, false),
            }
        }
    }
}

/// The most of a request's first line the loopback port reads. A code and a state fit many
/// times over.
const REQUEST_LINE: u64 = 16 * 1024;

/// A free port on 127.0.0.1 and the same port on ::1, where this computer has one: `localhost`
/// may be looked up as ::1 first. A port someone else already listens to on ::1 is never used,
/// since the browser could bring the code to them; another is picked.
fn listeners() -> Result<(TcpListener, Option<TcpListener>, u16), String> {
    let mut last = String::new();
    for _ in 0..16 {
        let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| format!("Couldn't wait for the browser: {e}"))?;
        let port = listener.local_addr().map_err(|e| e.to_string())?.port();
        match also_v6(port) {
            Ok(v6) => return Ok((listener, v6, port)),
            Err(e) => last = e.to_string(),
        }
    }
    Err(format!("Couldn't wait for the browser: {last}"))
}

/// The listener on ::1 for a port held on 127.0.0.1: None where this computer has no ::1, an
/// error when the port is someone else's there.
fn also_v6(port: u16) -> std::io::Result<Option<TcpListener>> {
    match TcpListener::bind(("::1", port)) {
        Ok(l) => Ok(Some(l)),
        Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => Err(e),
        Err(_) => Ok(None),
    }
}

/// A PKCE pair for a sign-in that doesn't use this computer's loopback port: the verifier, kept
/// until the code is swapped, and the challenge sent with the request.
pub fn pkce() -> (String, String) {
    let verifier = b64url(&random(32));
    (verifier.clone(), b64url(&sha256(verifier.as_bytes())))
}

/// The provider's sign-in page for a redirect the caller chose.
pub fn authorize_url(p: Provider, client: &Client, service: Service, redirect: &str, state: &str, challenge: &str) -> String {
    auth_address(p, client, service.scope(p), redirect, state, challenge)
}

/// Swap a code from a redirect for tokens. `redirect` is the address the code was sent to.
pub fn exchange(p: Provider, client: &Client, code: &str, verifier: &str, redirect: &str) -> Result<Tokens, String> {
    if client.id.trim().is_empty() {
        return Err(format!("This build has no {} client ID: use your own.", p.name()));
    }
    let v = token_call(p, client, &[("client_id", &client.id), ("client_secret", &client.secret), ("code", code), ("code_verifier", verifier), ("grant_type", "authorization_code"), ("redirect_uri", redirect)])?;
    let t = tokens_of(&v);
    if t.refresh.is_empty() {
        return Err(format!("{} didn't give Rivet a way to stay signed in.", p.name()));
    }
    Ok(t)
}

/// Why a sign-in can't start in a browser that comes back to a server, when `client_id` is
/// Rivet's own or empty. None when the person supplies their own client, which may list the
/// server's address. Rivet's clients are desktop apps: they come back to this computer only.
pub fn web_sign_in_block(p: Provider, client_id: &str) -> Option<&'static str> {
    let id = client_id.trim();
    let builtin = p.builtin().is_some_and(|c| c.id == id);
    if id.is_empty() || builtin { Some("Rivet's sign-in comes back to this computer, not to the server. Move the account from Rivet Calendar on a paired computer.") } else { None }
}

/// Sign in in the browser for `service`: open the provider's page and wait (up to 5 minutes, or
/// until `cancel`) for it to send the browser back here.
pub fn sign_in(p: Provider, client: &Client, service: Service, cancel: &AtomicBool) -> Result<Tokens, String> {
    sign_in_asking(p, client, service.app(), service.scope(p), cancel)
}

/// Sign in once for several apps (the Online Accounts page's Add Account): every one's scopes in one
/// consent.
pub fn sign_in_services(p: Provider, client: &Client, services: &[Service], cancel: &AtomicBool) -> Result<Tokens, String> {
    let mut scopes: Vec<&str> = Vec::new();
    for sc in services.iter().flat_map(|s| s.scope(p).split_whitespace()) {
        if !scopes.contains(&sc) {
            scopes.push(sc);
        }
    }
    let app = if services.len() == 1 { services[0].app() } else { "Rivet" };
    sign_in_asking(p, client, app, &scopes.join(" "), cancel)
}

/// Sign in again to an account already signed in to, asking for `service`'s scopes on top of
/// those `granted` already ([`Service::incremental`]): the grant grows, and stays one sign-in.
pub fn sign_in_adding(p: Provider, client: &Client, service: Service, granted: &[String], cancel: &AtomicBool) -> Result<Tokens, String> {
    sign_in_asking(p, client, service.app(), &service.incremental(p, granted), cancel)
}

fn sign_in_asking(p: Provider, client: &Client, app: &str, scope: &str, cancel: &AtomicBool) -> Result<Tokens, String> {
    if client.id.trim().is_empty() {
        return Err(format!("This build has no {} client ID: use your own.", p.name()));
    }
    let lb = Loopback::open()?;
    let redirect = p.redirect(lb.port);
    let url = auth_address(p, client, scope, &redirect, &lb.state, &lb.challenge);
    let code = lb.code(&url, p.name(), app, cancel)?;
    let v = token_call(p, client, &[("client_id", &client.id), ("client_secret", &client.secret), ("code", &code), ("code_verifier", &lb.verifier), ("grant_type", "authorization_code"), ("redirect_uri", &redirect)])?;
    let t = tokens_of(&v);
    if t.refresh.is_empty() {
        return Err(format!("{} didn't give Rivet a way to stay signed in.", p.name()));
    }
    Ok(t)
}

/// Access tokens in this process, by what they're for: the token and when it runs out.
fn cache() -> &'static Mutex<HashMap<String, (String, Instant)>> {
    static C: OnceLock<Mutex<HashMap<String, (String, Instant)>>> = OnceLock::new();
    C.get_or_init(Default::default)
}

/// Keep a token just got (as a sign-in gives one), under `key`.
pub fn remember(key: &str, t: &Tokens) {
    if let Ok(mut c) = cache().lock() {
        c.insert(key.to_string(), (t.access.clone(), Instant::now() + Duration::from_secs(t.expires.saturating_sub(60))));
    }
}

/// A current access token for `service`, from a refresh token; kept under `key` until it runs out.
/// A provider that hands out a new refresh token with it (Microsoft) has that one given to
/// `keep`. Microsoft gives a token for one kind of server at a time, so its scope is named.
pub fn access_token(key: &str, p: Provider, client: &Client, service: Service, refresh: &str, keep: impl FnOnce(&str)) -> Result<String, Error> {
    if let Ok(c) = cache().lock()
        && let Some((t, until)) = c.get(key)
        && Instant::now() < *until
    {
        return Ok(t.clone());
    }
    let mut pairs = vec![("client_id", client.id.as_str()), ("client_secret", client.secret.as_str()), ("refresh_token", refresh), ("grant_type", "refresh_token")];
    if p == Provider::Microsoft {
        pairs.push(("scope", service.scope(p)));
    }
    let t = tokens_of(&token_call(p, client, &pairs)?);
    if !t.refresh.is_empty() && t.refresh != refresh {
        keep(&t.refresh);
    }
    remember(key, &t);
    Ok(t.access)
}

/// Forget the access token kept under `key` (it was turned down).
pub fn forget(key: &str) {
    if let Ok(mut c) = cache().lock() {
        c.remove(key);
    }
}

/// The SASL XOAUTH2 answer IMAP and SMTP servers take for a token (Google's and Microsoft's),
/// before it's base64-encoded.
pub fn xoauth2(user: &str, token: &str) -> String {
    format!("user={user}\x01auth=Bearer {token}\x01\x01")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_answers_have_their_kind() {
        let kind = |status: u16, body: &str| token_error(Provider::Google, status, &serde_json::from_str(body).unwrap_or(Value::Null)).map(|e| e.kind);
        assert_eq!(kind(200, r#"{"access_token":"a"}"#), None);
        assert_eq!(kind(400, r#"{"error":"invalid_grant"}"#), Some(ErrorKind::SignedOut));
        assert_eq!(kind(401, r#"{"error":"invalid_client","error_description":"Unauthorized"}"#), Some(ErrorKind::Refused));
        assert_eq!(kind(401, ""), Some(ErrorKind::Refused));
        assert_eq!(kind(503, ""), Some(ErrorKind::Other));
        assert_eq!(kind(429, ""), Some(ErrorKind::Other));
    }

    #[test]
    fn sha256_and_base64_match_the_standards() {
        // RFC 7636's own example.
        assert_eq!(b64url(&sha256(b"dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk")), "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
        assert_eq!(b64url(&sha256(b"")), "47DEQpj8HBSa-_TImW-5JCeuQeRkm5NMpJWZG3hSuFU");
        assert_eq!(b64url(b"f"), "Zg");
        assert_eq!(b64url(b"foobar"), "Zm9vYmFy");
        assert_eq!(b64url_decode("Zm9vYmFy").unwrap(), b"foobar");
        assert_eq!(b64url_decode("Zg").unwrap(), b"f");
    }

    #[test]
    fn forms_and_queries_round_trip() {
        assert_eq!(form(&[("a", "x y&z"), ("empty", ""), ("b", "1")]), "a=x%20y%26z&b=1");
        let q = query("code=4%2F0A&state=abc");
        assert_eq!(q["code"], "4/0A");
        assert_eq!(q["state"], "abc");
    }

    #[test]
    fn the_address_comes_from_the_id_token() {
        let claims = b64url(br#"{"iss":"https://accounts.google.com","email":"rivet@example.org","email_verified":true}"#);
        assert_eq!(id_token_email(&format!("e30.{claims}.sig")).as_deref(), Some("rivet@example.org"));
        let ms = b64url(br#"{"preferred_username":"rivet@outlook.example","name":"Rivet"}"#);
        assert_eq!(id_token_email(&format!("e30.{ms}.sig")).as_deref(), Some("rivet@outlook.example"));
        assert_eq!(id_token_email("not a token"), None);
        let v: Value = serde_json::json!({"access_token": "a", "refresh_token": "r", "expires_in": 100, "id_token": format!("e30.{claims}.x")});
        let t = tokens_of(&v);
        assert_eq!((t.access.as_str(), t.refresh.as_str(), t.expires, t.email.as_str()), ("a", "r", 100, "rivet@example.org"));
    }

    #[test]
    fn an_address_that_would_write_into_the_sign_ins_file_is_not_one() {
        for bad in ["a@b.c\n[google:other@example.org]", "a @b.c", "[a]@b.c", "a=b@c.d", "nobody"] {
            let claims = b64url(serde_json::json!({ "email": bad }).to_string().as_bytes());
            assert_eq!(id_token_email(&format!("e30.{claims}.sig")), None, "{bad:?}");
        }
        let claims = b64url(serde_json::json!({"email": "a@b.c\nx", "preferred_username": "rivet@example.org"}).to_string().as_bytes());
        assert_eq!(id_token_email(&format!("e30.{claims}.sig")).as_deref(), Some("rivet@example.org"));
    }

    /// What a program on this computer gets back from the loopback port.
    fn knock(port: u16, request: &[u8]) -> String {
        let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
        let _ = s.write_all(request);
        let mut out = String::new();
        let _ = s.read_to_string(&mut out);
        out
    }

    #[test]
    fn only_this_sign_ins_state_ends_the_wait() {
        let lb = Loopback::open().unwrap();
        let (port, state) = (lb.port, lb.state.clone());
        let waiting = std::thread::spawn(move || lb.wait("Google", "Rivet Calendar", &AtomicBool::new(false)));
        // A line that never ends is read no further than a request line.
        let mut endless = b"GET /".to_vec();
        endless.extend(std::iter::repeat_n(b'a', 4 * REQUEST_LINE as usize));
        knock(port, &endless);
        assert!(knock(port, b"GET /favicon.ico HTTP/1.1\r\n\r\n").starts_with("HTTP/1.1 404"));
        // Another program's code, with a state it made up or none, isn't taken.
        assert!(knock(port, b"GET /?code=theirs&state=guessed HTTP/1.1\r\n\r\n").contains("wasn't signed in"));
        assert!(knock(port, b"GET /?code=theirs HTTP/1.1\r\n\r\n").contains("wasn't signed in"));
        assert!(knock(port, b"GET /?error=access_denied HTTP/1.1\r\n\r\n").contains("wasn't signed in"), "nor does it end the sign-in");
        assert!(!waiting.is_finished());
        assert!(knock(port, format!("GET /?state={state}&code=4%2F0A HTTP/1.1\r\n\r\n").as_bytes()).contains("is signed in"));
        assert_eq!(waiting.join().unwrap().as_deref(), Ok("4/0A"));
    }

    #[test]
    fn a_port_taken_on_the_other_loopback_address_is_not_used() {
        // Where this computer has no ::1 there's nothing to take.
        let Ok(theirs) = TcpListener::bind("[::1]:0") else { return };
        let port = theirs.local_addr().unwrap().port();
        assert_eq!(also_v6(port).map(|l| l.is_some()).map_err(|e| e.kind()), Err(std::io::ErrorKind::AddrInUse));
        drop(theirs);
        let (v4, v6, port) = listeners().unwrap();
        assert_eq!(v4.local_addr().unwrap().port(), port);
        assert_eq!(v6.unwrap().local_addr().unwrap().port(), port, "both addresses are this sign-in's");
    }

    #[test]
    fn each_app_asks_for_its_own_scopes() {
        let c = Client { id: "id".into(), ..Default::default() };
        let mail = auth_address(Provider::Google, &c, Service::Mail.scope(Provider::Google), "http://127.0.0.1:5", "s", "ch");
        assert!(mail.contains("scope=openid%20email%20https%3A%2F%2Fmail.google.com%2F"));
        assert!(mail.contains("include_granted_scopes=true") && mail.contains("access_type=offline"));
        let cal = auth_address(Provider::Microsoft, &c, Service::Calendar.scope(Provider::Microsoft), "http://localhost:5", "s", "ch");
        assert!(cal.contains("scope=offline_access%20Calendars.ReadWrite%20User.Read"));
        assert!(Service::Mail.scope(Provider::Microsoft).contains("IMAP.AccessAsUser.All") && Service::Mail.scope(Provider::Microsoft).contains("SMTP.Send"));
        assert_eq!(xoauth2("a@b.c", "T"), "user=a@b.c\x01auth=Bearer T\x01\x01");
        assert!(cal.starts_with("https://login.microsoftonline.com/common/"));
        let personal = Client { id: "id".into(), audience: Audience::Personal, ..Default::default() };
        let only = auth_address(Provider::Microsoft, &personal, "User.Read", "http://localhost:5", "s", "ch");
        assert!(only.starts_with("https://login.microsoftonline.com/consumers/"), "a personal-only registration signs in at consumers");
        assert_eq!(Audience::from_key(Audience::Work.key()), Audience::Work);
    }

    #[test]
    fn a_downloaded_client_file_fills_in_the_id_and_secret() {
        let json = r#"{"installed":{"client_id":"123-abc.apps.googleusercontent.com","project_id":"p","client_secret":"GOCSPX-x","redirect_uris":["http://localhost"]}}"#;
        let c = Client::from_json(json).unwrap();
        assert_eq!((c.id.as_str(), c.secret.as_str()), ("123-abc.apps.googleusercontent.com", "GOCSPX-x"));
        assert_eq!(Client::from_json("123-abc.apps.googleusercontent.com"), None);
    }

    #[test]
    fn contacts_scopes_add_to_a_grant_instead_of_replacing_it() {
        assert_eq!(Service::Contacts.key(), "contacts");
        assert_eq!(Service::from_key("contacts"), Some(Service::Contacts));
        let granted = vec!["https://www.googleapis.com/auth/calendar".into()];
        let more = Service::Contacts.incremental(Provider::Google, &granted);
        assert!(more.contains("https://www.googleapis.com/auth/contacts"));
        assert!(more.contains("https://www.googleapis.com/auth/calendar"), "the calendar grant stays");
        let ms = Service::Contacts.incremental(Provider::Microsoft, &["Calendars.ReadWrite".into()]);
        assert!(ms.contains("Contacts.ReadWrite") && ms.contains("Calendars.ReadWrite"));
    }
}
