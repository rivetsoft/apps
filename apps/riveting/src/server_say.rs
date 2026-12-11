//! `riveting say --server`: one message to Rivets that live on a Burrow Bubble server, printed as
//! `riveting say` prints it here, through `burrow-bubble-client`. The device token comes from
//! `BURROW_BUBBLE_TOKEN`, or from this computer's pairing when it's paired with that server.

use burrow_bubble_client::{Heard, Server};
use serde_json::{Value, json};
use std::io::Write;
use std::time::Duration;

/// How long the Rivets may say nothing before `say` stops them.
const QUIET: Duration = Duration::from_secs(600);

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
    let wanted = burrow_bubble_client::address(url)?;
    let token = |name: &str| std::env::var(name).ok().filter(|t| !t.trim().is_empty());
    // RIVET_CLOUD_TOKEN is the name from before the server was Burrow Bubble.
    let server = match token("BURROW_BUBBLE_TOKEN").or_else(|| token("RIVET_CLOUD_TOKEN")) {
        Some(token) => Server::with_token(&wanted, &token)?,
        None => Server::saved().filter(|s| s.url == wanted).ok_or("--server needs this computer paired with that server (Preferences, Burrow Bubble), or its device token in BURROW_BUBBLE_TOKEN")?,
    };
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
    server.call("POST", &format!("/api/v1/riveting/chats/{conv}/messages"), Some(json!({ "text": text })))?;
    // Following from the event before the message, so nothing it started is missed.
    let events = server.follow(overview["event"].as_u64().unwrap_or(0), None);
    let stop = |why: String| {
        let _ = server.call("POST", &format!("/api/v1/riveting/chats/{conv}/stop"), None);
        why
    };
    let mut out = std::io::stdout();
    loop {
        let e = match events.rx.recv_timeout(QUIET) {
            Ok(Heard::Event(e)) => e,
            Ok(Heard::Up) => continue,
            Ok(Heard::Down(why)) => return Err(why),
            Err(_) => return Err(stop("no Rivet said anything for 10 minutes, so it stopped".into())),
        };
        match e["type"].as_str().unwrap_or_default() {
            "ended" => print_line(&mut out, &e, show_reasoning),
            "refused" => eprintln!("[{} asked to run {}. It didn't run.]", e["name"].as_str().unwrap_or_default(), e["detail"].as_str().unwrap_or_default()),
            "ask" | "missing" => return Err(stop(e["sentence"].as_str().unwrap_or_default().to_string())),
            "idle" if e["conv"] == conv.as_str() => break,
            _ => {}
        }
    }
    drop(events);
    let _ = write!(out, "{}", board_text(&server.call("GET", "/api/v1/riveting/board", None)?));
    Ok(())
}
