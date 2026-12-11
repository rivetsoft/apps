//! A live check of computers at Boat, with a real key and a real bill: it never runs on its own.
//! apps/burrow-bubble/tests/boat-live.sh runs it, reading the key without printing it:
//!
//!   apps/burrow-bubble/tests/boat-live.sh ~/boat-key.txt
//!
//! It makes one small computer, closed to incoming connections, writes a file, runs a command,
//! stops it, wakes it, reads the file back, removes it and checks nothing tagged is left. Then it
//! says how long the computer ran and what that cost at most.
//!
//! In between it follows a program live, the way the view of a Rivet's screen is carried at
//! Boat: bytes that aren't text out over Boat's streamed command, a line in through a short
//! command, and the program stopped when it's closed. That part was written from Boat's
//! documentation and a stand-in for its API, and this check is what proves it at Boat. It adds
//! well under a minute of the same computer and no start.

use std::sync::Arc;
use std::time::{Duration, Instant};

use rivet_computer::boat::Boat;
use rivet_computer::provider::Piped;
use rivet_computer::{Computer, Image, Provider, Settings, State};

/// Follows a small program in the computer as the live view is followed, and says how long each
/// direction took.
fn followed(boat: &Boat, c: &Computer, id: &str) -> Result<(), String> {
    use std::io::{Read, Write};
    let program = r#"printf '\377\000ok' | base64 -w0; echo; while IFS= read -r l; do printf 'heard %s' "$l" | base64 -w0; echo; done"#;
    let began = Instant::now();
    let Piped { mut input, mut output, stop } = boat.pipe(id, &["sh", "-c", program], &[])?;
    // Read on a thread, so a stream that never comes can't leave the computer running.
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for n in [4, 10] {
            let mut bytes = vec![0; n];
            if output.read_exact(&mut bytes).is_err() || tx.send(bytes).is_err() {
                return;
            }
        }
        let mut end = [0; 1];
        let _ = tx.send(vec![output.read(&mut end).unwrap_or(0) as u8]);
    });
    let wait = Duration::from_secs(60);
    let first = rx.recv_timeout(wait).map_err(|_| "the followed program's output never came")?;
    if first != b"\xff\x00ok" {
        return Err(format!("bytes changed on the way out: {first:?}"));
    }
    println!("followed: bytes out, whole, after {:?}", began.elapsed());
    let asked = Instant::now();
    writeln!(input, "ping").and_then(|_| input.flush()).map_err(|e| e.to_string())?;
    let heard = rx.recv_timeout(wait).map_err(|_| "the line written never reached the program")?;
    if heard != b"heard ping" {
        return Err(format!("the program heard something else: {heard:?}"));
    }
    println!("followed: a line in and its answer back in {:?}", asked.elapsed());
    drop(input);
    drop(stop);
    if rx.recv_timeout(wait) != Ok(vec![0]) {
        return Err("the stream stayed open after the program was closed".into());
    }
    let left = c.run("ls ~/.cache/rivet-computer/pipes 2>/dev/null | wc -l; pgrep -fc 'heard [%]s' || true", Duration::from_secs(60))?;
    println!("followed: closed; pipes and programs left: {}", left.output.trim().replace('\n', " and "));
    if left.output.split_whitespace().any(|n| n != "0") {
        return Err("closing the followed program left something in the computer".into());
    }
    Ok(())
}

#[test]
#[ignore = "needs a Boat key in RIVET_BOAT_LIVE_KEY, and bills that Boat account"]
fn a_computer_at_boat_is_made_used_stopped_woken_and_removed() {
    let key = std::env::var("RIVET_BOAT_LIVE_KEY").expect("RIVET_BOAT_LIVE_KEY");
    let server = format!("live-{}", std::process::id());
    let boat = Arc::new(Boat::new(&key));
    boat.test(&server).expect("Boat takes the key");
    let image = if std::env::var("RIVET_BOAT_LIVE_APPS").is_ok_and(|v| v == "1") { Image::pulled(None) } else { Image::Plain };
    let c = Computer::at(boat.clone(), &server, "live.ada", Settings { on: true, ..Settings::default() }, None).with_image(image);
    let began = Instant::now();
    let checked = (|| -> Result<(), String> {
        let ran = c.run("uname -sm && id -un && pwd", Duration::from_secs(120))?;
        println!("ran: {}", ran.output.trim().replace('\n', " | "));
        if ran.code != Some(0) {
            return Err(format!("the command failed: {}", ran.output));
        }
        let id = c.id().ok_or("no id")?;
        let (out, inbound) = boat.network(&id)?;
        println!("network: outgoing {out}, incoming {inbound}");
        if inbound != "boat-only" {
            return Err("the computer is open to incoming connections".into());
        }
        followed(&boat, &c, &id)?;
        c.write_file("live.txt", b"kept across a stop", Duration::from_secs(60))?;
        c.sleep()?;
        println!("stopped after {:?}", began.elapsed());
        if c.state() != State::Asleep {
            println!("state after the stop: {:?} (Boat may still be saving the disk)", c.state());
        }
        let back = c.read_file("live.txt", Duration::from_secs(120))?;
        println!("woke and read back: {}", back.output.trim());
        if back.output.trim() != "kept across a stop" {
            return Err("the file didn't survive the stop".into());
        }
        Ok(())
    })();
    let ran_for = began.elapsed();
    let removed = c.remove();
    let left = boat.list_tagged(&server).map(|l| l.len());
    let hours = ran_for.as_secs_f64() / 3600.0;
    println!("The computer ran {:.0} seconds at most. At $0.018 an hour for a small computer that's at most $${:.2} (rounded up to the cent), plus 2 of the plan's starts (a create and a resume), which cost nothing within its limits.", ran_for.as_secs_f64(), (hours * 0.018 * 100.0).ceil() / 100.0);
    checked.expect("the check");
    removed.expect("the computer was removed");
    assert_eq!(left, Ok(0), "nothing tagged with this check is left at Boat");
}
