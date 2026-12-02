//! `riveting say --server`: one message to Rivets that live on a Rivet Cloud server, printed as
//! `riveting say` prints it here. It talks to the server's API with `curl`, the way Rivet's
//! other apps reach servers, so Riveting gains no HTTP library. The device token comes from
//! `RIVET_CLOUD_TOKEN` and goes to curl on its standard input, never on its command line.

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// How long the Rivets may say nothing before `say` stops them.
const QUIET: Duration = Duration::from_secs(600);

struct Server {
    url: String,
    token: String,
}

impl Server {
    /// curl with the token in a config on its standard input.
    fn curl(&self, args: &[&str]) -> Command {
        let mut cmd = Command::new("curl");
        cmd.args(["-sS", "-K", "-"]).args(args).stdin(Stdio::piped());
        cmd
    }

    fn config(&self) -> String {
        format!("header = \"Authorization: Bearer {}\"\n", self.token)
    }

    fn call(&self, method: &str, path: &str, body: Option<Value>) -> Result<Value, String> {
        let url = format!("{}{path}", self.url);
        let body = body.map(|b| b.to_string());
        let mut args = vec!["-X", method, "-w", "\n%{http_code}", "--max-time", "60"];
        if let Some(b) = &body {
            args.extend(["-H", "Content-Type: application/json", "--data-binary", b]);
        }
        args.push(&url);
        let mut child = self.curl(&args).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| format!("couldn't run curl: {e}"))?;
        child.stdin.take().expect("a pipe").write_all(self.config().as_bytes()).map_err(|e| e.to_string())?;
        let out = child.wait_with_output().map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err(format!("couldn't reach {}: {}", self.url, String::from_utf8_lossy(&out.stderr).trim()));
        }
        let text = String::from_utf8_lossy(&out.stdout);
        let (reply, code) = text.rsplit_once('\n').unwrap_or(("", &text));
        let reply: Value = serde_json::from_str(reply).unwrap_or(Value::Null);
        match code.trim().parse::<u16>() {
            Ok(c) if c < 400 => Ok(reply),
            Ok(401) => Err("the server doesn't know this token. Pair this computer again and set RIVET_CLOUD_TOKEN".into()),
            Ok(c) => Err(reply["error"].as_str().map(str::to_string).unwrap_or_else(|| format!("the server answered {c}"))),
            Err(_) => Err(format!("{} didn't answer like a Rivet Cloud server", self.url)),
        }
    }
}

/// One finished line, as `riveting say` prints it.
fn print_line(out: &mut impl Write, e: &Value, show_reasoning: bool) {
    let line = &e["line"];
    let name = line["speaker"].as_str().unwrap_or_default();
    let text = line["text"].as_str().unwrap_or_default().trim();
    let to = e["to"].as_str().map(|t| format!(" (to {t})")).unwrap_or_default();
    if name.is_empty() {
        let _ = writeln!(out, "[{text}]");
    } else {
        let reasoning = line["reasoning"].as_str().unwrap_or_default().trim();
        if show_reasoning && !reasoning.is_empty() {
            let _ = writeln!(out, "{name}{to} (thinking): {reasoning}");
        }
        if !text.is_empty() {
            let _ = writeln!(out, "{name}{to}: {text}");
        }
    }
    let _ = out.flush();
}

fn board_text(board: &Value) -> String {
    let mut s = String::from("\nBoard:\n");
    let tasks = board["tasks"].as_array().cloned().unwrap_or_default();
    if tasks.is_empty() {
        s.push_str("  No tasks.\n");
    }
    for t in tasks {
        s.push_str(&format!("  {}: {} ({})\n", t["column"].as_str().unwrap_or_default(), t["title"].as_str().unwrap_or_default(), t["rivet"].as_str().unwrap_or_default()));
    }
    s
}

pub fn say(url: &str, to: Option<String>, room: Option<String>, show_reasoning: bool, text: &str) -> Result<(), String> {
    let token = std::env::var("RIVET_CLOUD_TOKEN").ok().filter(|t| !t.trim().is_empty()).ok_or("--server needs RIVET_CLOUD_TOKEN, this computer's token from pairing it with the server")?;
    let server = Server { url: url.trim_end_matches('/').to_string(), token: token.trim().to_string() };
    let overview = server.call("GET", "/api/v1/riveting", None)?;
    let named = |list: &str, name: &str| overview[list].as_array().and_then(|a| a.iter().find(|r| r["name"].as_str().is_some_and(|n| n.eq_ignore_ascii_case(name.trim_start_matches('@')))).cloned());
    let conv = match (to, room) {
        (Some(name), _) => named("rivets", &name).ok_or(format!("no Rivet on the server is named {name}"))?,
        (None, Some(name)) => named("rooms", &name).ok_or(format!("no room on the server is named {name}"))?,
        (None, None) => overview["rooms"].get(0).or_else(|| overview["rivets"].as_array().and_then(|a| a.iter().find(|r| r["archived"] != true))).cloned().ok_or("no Rivets on the server yet")?,
    }["conv"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    let last = overview["event"].as_u64().unwrap_or(0);
    server.call("POST", &format!("/api/v1/riveting/chats/{conv}/messages"), Some(json!({ "text": text })))?;

    // Following from the event before the message, so nothing it started is missed.
    let events = format!("{}/api/v1/events", server.url);
    let last_header = format!("Last-Event-ID: {last}");
    let mut child = server.curl(&["-N", "-H", &last_header, &events]).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|e| format!("couldn't run curl: {e}"))?;
    child.stdin.take().expect("a pipe").write_all(server.config().as_bytes()).map_err(|e| e.to_string())?;
    let stop = |why: String| {
        let _ = server.call("POST", &format!("/api/v1/riveting/chats/{conv}/stop"), None);
        why
    };
    let mut out = std::io::stdout();
    let mut heard = Instant::now();
    let mut ended = None;
    for line in BufReader::new(child.stdout.take().expect("a pipe")).lines() {
        let Ok(line) = line else { break };
        if heard.elapsed() > QUIET {
            ended = Some(Err(stop("no Rivet said anything for 10 minutes, so it stopped".into())));
            break;
        }
        let Some(data) = line.strip_prefix("data: ") else { continue };
        let Ok(e) = serde_json::from_str::<Value>(data) else { continue };
        heard = Instant::now();
        match e["type"].as_str().unwrap_or_default() {
            "ended" => print_line(&mut out, &e, show_reasoning),
            "refused" => eprintln!("[{} asked to run {}. It didn't run.]", e["name"].as_str().unwrap_or_default(), e["detail"].as_str().unwrap_or_default()),
            "ask" => {
                ended = Some(Err(stop(format!("{} Give it on the server, in Riveting.", e["sentence"].as_str().unwrap_or_default()))));
                break;
            }
            "missing" => {
                ended = Some(Err(stop(e["sentence"].as_str().unwrap_or_default().to_string())));
                break;
            }
            "idle" if e["conv"] == conv.as_str() => {
                ended = Some(Ok(()));
                break;
            }
            _ => {}
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    ended.unwrap_or_else(|| Err("the server closed the event stream".into()))?;
    let _ = write!(out, "{}", board_text(&server.call("GET", "/api/v1/riveting/board", None)?));
    Ok(())
}
