//! A live check of computers at Boat, with a real key and a real bill: it never runs on its own.
//! apps/rivet-cloud/tests/boat-live.sh runs it, reading the key without printing it:
//!
//!   apps/rivet-cloud/tests/boat-live.sh ~/boat-key.txt
//!
//! It makes one small computer, closed to incoming connections, writes a file, runs a command,
//! stops it, wakes it, reads the file back, removes it and checks nothing tagged is left. Then it
//! says how long the computer ran and what that cost at most.

use std::sync::Arc;
use std::time::{Duration, Instant};

use rivet_computer::boat::Boat;
use rivet_computer::{Computer, Image, Provider, Settings, State};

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
