//! A fake Boat on this machine, for screenshots of Burrow Bubble's Computers page and for trying it
//! with no Boat account: it answers as Boat's API does, keeps everything in memory and bills
//! nothing.
//!
//!   cargo run -p rivet-computer --example fake-boat -- 127.0.0.1:7790 boat_fake_key
//!
//! It prints its address, which Burrow Bubble takes in BURROW_BUBBLE_BOAT_URL.

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let address = args.get(1).map_or("127.0.0.1:7790", String::as_str);
    let key = args.get(2).map_or("boat_fake_screenshots", String::as_str);
    let fake = rivet_computer::fake_boat::FakeBoat::on(address, key);
    fake.polls(0);
    println!("{}", fake.url);
    loop {
        std::thread::park();
    }
}
