//! Live checks of computers in Incus: they never run on their own. They need the incus command and
//! a remote whose certificate is trusted for one restricted project, set up as Burrow Bubble's README
//! says under "In Incus", named by:
//!
//!   RIVET_INCUS_LIVE_CONF     the incus command's folder (INCUS_CONF) with the remote
//!   RIVET_INCUS_LIVE_REMOTE   the remote's name
//!   RIVET_INCUS_LIVE_PROJECT  the project (rivet-computers when unset)
//!   RIVET_INCUS_LIVE_HOST     another address of this machine's to check is closed (optional)
//!   RIVET_INCUS_LIVE_VM=1     also check a virtual machine
//!
//!   cargo test -p rivet-computer --test incus_live -- --ignored --nocapture --test-threads 1
//!
//! Each makes its own computers, tagged with a server of its own, and removes them.

use std::sync::Arc;
use std::time::{Duration, Instant};

use rivet_computer::image::{VERSION, VERSION_FILE};
use rivet_computer::incus::{Incus, PROJECT};
use rivet_computer::{Computer, Image, Provider, Settings, State};

fn incus() -> Arc<Incus> {
    let conf = std::env::var("RIVET_INCUS_LIVE_CONF").expect("RIVET_INCUS_LIVE_CONF");
    let remote = std::env::var("RIVET_INCUS_LIVE_REMOTE").expect("RIVET_INCUS_LIVE_REMOTE");
    let project = std::env::var("RIVET_INCUS_LIVE_PROJECT").unwrap_or_else(|_| PROJECT.into());
    let incus = Incus::new("incus").at(std::path::Path::new(&conf), &remote).project(&project);
    println!("set up: {:?}", incus.check().expect("the certificate reaches one restricted, closed project"));
    Arc::new(incus)
}

fn server(name: &str) -> String {
    format!("live{}{name}", std::process::id())
}

fn run(c: &Computer, command: &str) -> (Option<i32>, String) {
    let ran = c.run(command, Duration::from_secs(120)).expect("it ran");
    (ran.code, ran.output.trim().to_string())
}

fn small() -> Settings {
    Settings { on: true, memory_mb: 512, cpus: 1, disk_gb: 2, ..Settings::default() }
}

#[test]
#[ignore = "needs Incus: RIVET_INCUS_LIVE_CONF and RIVET_INCUS_LIVE_REMOTE"]
fn a_computer_in_incus_is_made_used_stopped_started_and_removed_within_its_limits() {
    let incus = incus();
    let server = server("a");
    let c = Computer::at(incus.clone(), &server, "live.ada", small(), None).with_image(Image::Plain);
    let began = Instant::now();
    let (code, out) = run(&c, "id -u && id -un && pwd && grep ^PRETTY /etc/os-release");
    println!("made and ran in {:?}: {}", began.elapsed(), out.replace('\n', " | "));
    assert_eq!(code, Some(0));
    assert!(out.starts_with("1000\nrivet\n/home/rivet"), "a Rivet's programs run as the plain user: {out}");
    // That user holds no capability, owns its home folder and the session's folder, and can't
    // chroot, except inside a user namespace it made, which is what the browser's sandbox needs.
    let (_, user) = run(&c, "grep CapEff /proc/self/status; stat -c %U ~; stat -c '%U %a' /run/rivet-computer; touch ~/mine && stat -c %U ~/mine; /usr/sbin/chroot / true 2>&1 | grep -c 'Operation not permitted'; unshare -Ur /usr/sbin/chroot / true; echo \"in its own namespace: $?\"");
    println!("the user: {}", user.replace('\n', " | "));
    assert_eq!(user.lines().collect::<Vec<_>>(), ["CapEff:\t0000000000000000", "rivet", "rivet 700", "rivet", "1", "in its own namespace: 0"], "{user}");
    let (_, map) = run(&c, "cat /proc/self/uid_map");
    println!("uid_map: {map}");
    let first: Vec<&str> = map.split_whitespace().collect();
    assert!(first.len() >= 3 && first[0] == "0" && first[1] != "0", "root in the computer is not root on the machine: {map}");
    let (_, limits) = run(&c, "cat /sys/fs/cgroup/memory.max /sys/fs/cgroup/pids.max; nproc");
    println!("limits: {}", limits.replace('\n', " | "));
    assert_eq!(limits.lines().collect::<Vec<_>>(), ["536870912", "1024", "1"]);
    let (code, out) = run(&c, "head -c 2600M /dev/urandom > big; echo $?; rm -f big");
    println!("writing 2.6 GB into a 2 GB home folder: {} (exit {code:?})", out.replace('\n', " | "));
    assert!(out.contains("Disk quota exceeded") || out.contains("No space left"), "the home folder's size holds: {out}");
    let (code, out) = run(&c, "test -e /dev/kvm && echo KVM; ls /dev/disk 2>/dev/null | head -1; true");
    println!("devices of the machine: {out:?}");
    assert_eq!(code, Some(0));
    assert!(out.is_empty(), "no device of the machine");
    c.write_file("kept.txt", b"kept across a stop", Duration::from_secs(30)).unwrap();
    let tagged = incus.list_tagged(&server).unwrap();
    assert_eq!(tagged.len(), 1);
    assert_eq!((tagged[0].rivet.as_str(), tagged[0].state), ("live.ada", State::Awake));
    c.sleep().unwrap();
    assert_eq!(c.state(), State::Asleep);
    let woke = Instant::now();
    let back = c.read_file("kept.txt", Duration::from_secs(30)).unwrap();
    println!("woke in {:?} and read back: {}", woke.elapsed(), back.output.trim());
    assert_eq!(back.output.trim(), "kept across a stop");
    let id = c.id().unwrap();
    c.remove().unwrap();
    assert_eq!(incus.status(&id), State::None);
    assert!(incus.list_tagged(&server).unwrap().is_empty(), "nothing tagged is left");
}

#[test]
#[ignore = "needs Incus: RIVET_INCUS_LIVE_CONF and RIVET_INCUS_LIVE_REMOTE, and the internet"]
fn the_internet_follows_the_setting_and_private_addresses_never_answer() {
    let incus = incus();
    let server = server("b");
    let c = Computer::at(incus.clone(), &server, "live.ada", small(), None).with_image(Image::Plain);
    let probe = r#"for a in $(cat /tmp/where); do h=$(echo "$a" | cut -d: -f1); p=$(echo "$a" | cut -d: -f2); if timeout 3 bash -c "</dev/tcp/$h/$p" 2>/dev/null; then echo "open $a"; else echo "closed $a"; fi; done"#;
    let (_, gw) = run(&c, "sleep 3; ip -4 route | awk '/default/ {print $3}'");
    println!("gateway: {gw}");
    // A program listening on every address of this machine: when Incus runs here, the bridge's
    // gateway is one of them.
    let listener = std::net::TcpListener::bind("0.0.0.0:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let host = std::env::var("RIVET_INCUS_LIVE_HOST").map(|h| format!("{h}:{port}")).unwrap_or_default();
    let targets = format!("{gw}:53 {gw}:{port} {gw}:8443 {host}");
    c.write_file("/tmp/where", targets.trim().as_bytes(), Duration::from_secs(30)).unwrap();
    let (_, out) = run(&c, probe);
    println!("{}", out.replace('\n', " | "));
    assert!(!out.lines().any(|l| l.starts_with("open") && !l.ends_with(":53")), "only the bridge's own DNS answers: {out}");
    let (code, out) = run(&c, "getent hosts deb.debian.org >/dev/null && timeout 20 bash -c '</dev/tcp/deb.debian.org/80' && echo online");
    println!("internet on: {out} ({code:?})");
    assert_eq!(out, "online");
    let off = c.with_settings(Settings { network: false, ..small() });
    let (_, out) = run(&off, "ip -br link | grep -vc '^lo'; timeout 5 bash -c '</dev/tcp/1.1.1.1/80' 2>/dev/null && echo online || echo offline");
    println!("internet off: {}", out.replace('\n', " | "));
    assert_eq!(out, "0\noffline");
    let on = c.with_settings(small());
    let (_, out) = run(&on, "sleep 3; timeout 20 bash -c '</dev/tcp/1.1.1.1/80' 2>/dev/null && echo online || echo offline");
    println!("internet back on: {out}");
    assert_eq!(out, "online", "back on, in place");
    c.remove().unwrap();
    assert!(incus.list_tagged(&server).unwrap().is_empty());
}

#[test]
#[ignore = "needs Incus: RIVET_INCUS_LIVE_CONF and RIVET_INCUS_LIVE_REMOTE"]
fn a_rivet_cant_read_or_reach_another_rivets_computer() {
    let incus = incus();
    let server = server("c");
    let ada = Computer::at(incus.clone(), &server, "live.ada", small(), None).with_image(Image::Plain);
    let kai = Computer::at(incus.clone(), &server, "live.kai", small(), None).with_image(Image::Plain);
    kai.write_file("secret.txt", b"kai's", Duration::from_secs(30)).unwrap();
    let (_, kai_ip) = run(&kai, "sleep 3; ip -4 -o addr show eth0 | awk '{print $4}' | cut -d/ -f1; (setsid perl -MIO::Socket::INET -e '$s = IO::Socket::INET->new(LocalPort => 8000, Listen => 5, ReuseAddr => 1) or die; while ($c = $s->accept) { close $c }' >/dev/null 2>&1 &); sleep 1; true");
    let kai_ip = kai_ip.lines().next().unwrap_or("").to_string();
    println!("kai is at {kai_ip}");
    assert!(!kai_ip.is_empty());
    let (_, own) = run(&kai, "timeout 3 bash -c '</dev/tcp/127.0.0.1/8000' && echo listening");
    println!("kai's own server: {own}");
    assert_eq!(own, "listening", "kai listens, so a refusal from ada is the wall between them");
    let (_, out) = run(&ada, &format!("ls -a /home /home/rivet; grep -rl \"kai's\" / --exclude-dir=proc --exclude-dir=sys 2>/dev/null | head -3; timeout 3 bash -c '</dev/tcp/{kai_ip}/8000' 2>/dev/null && echo REACHED || echo unreachable"));
    println!("ada looks for kai: {}", out.replace('\n', " | "));
    assert!(!out.contains("secret.txt") && !out.contains("REACHED") && out.ends_with("unreachable"), "{out}");
    let mut tagged: Vec<String> = incus.list_tagged(&server).unwrap().into_iter().map(|t| t.rivet).collect();
    tagged.sort();
    assert_eq!(tagged, ["live.ada", "live.kai"]);
    assert!(incus.list_tagged(&format!("{server}x")).unwrap().is_empty(), "another server's tag lists none of them");
    ada.remove().unwrap();
    kai.remove().unwrap();
    assert!(incus.list_tagged(&server).unwrap().is_empty());
}

#[test]
#[ignore = "needs Incus: RIVET_INCUS_LIVE_CONF and RIVET_INCUS_LIVE_REMOTE, the internet and a few minutes"]
fn a_computer_gets_the_rivet_apps_from_bootstrap_and_again_when_its_version_differs() {
    let incus = incus();
    let server = server("d");
    let settings = Settings { on: true, disk_gb: 6, network: false, ..Settings::default() };
    let c = Computer::at(incus.clone(), &server, "live.ada", settings, None).with_image(Image::pulled(None));
    let began = Instant::now();
    let (code, out) = run(&c, &format!("cat {VERSION_FILE}; ls /usr/local/bin | tr '\\n' ' '; echo; timeout 5 bash -c '</dev/tcp/1.1.1.1/80' 2>/dev/null && echo online || echo offline"));
    println!("first wake with bootstrap.sh took {:?}: {}", began.elapsed(), out.replace('\n', " | "));
    assert_eq!(code, Some(0));
    assert!(out.starts_with(VERSION) && out.contains("rivet-notes") && out.contains("rivet-tui"), "{out}");
    assert!(out.ends_with("offline"), "the internet was on for bootstrap.sh only");
    let (_, out) = run(&c, "rivet-tui --help 2>&1 | head -1");
    println!("rivet-tui runs: {out}");
    c.write_file("kept.txt", b"kept", Duration::from_secs(30)).unwrap();
    run(&c, &format!("echo 0 > {VERSION_FILE}"));
    c.sleep().unwrap();
    let again = Instant::now();
    let (_, out) = run(&c, &format!("cat {VERSION_FILE} kept.txt"));
    println!("woken with another version, set up again in {:?}: {}", again.elapsed(), out.replace('\n', " | "));
    assert_eq!(out, format!("{VERSION}\nkept"));
    c.remove().unwrap();
    assert!(incus.list_tagged(&server).unwrap().is_empty());
}

#[test]
#[ignore = "needs Incus with virtual machines: RIVET_INCUS_LIVE_VM=1 and the rest"]
fn a_virtual_machine_is_made_used_stopped_started_and_removed() {
    if std::env::var("RIVET_INCUS_LIVE_VM").ok().as_deref() != Some("1") {
        println!("RIVET_INCUS_LIVE_VM isn't 1, so no virtual machine was made");
        return;
    }
    let conf = std::env::var("RIVET_INCUS_LIVE_CONF").unwrap();
    let remote = std::env::var("RIVET_INCUS_LIVE_REMOTE").unwrap();
    let project = std::env::var("RIVET_INCUS_LIVE_PROJECT").unwrap_or_else(|_| PROJECT.into());
    let vm = Incus::new("incus").at(std::path::Path::new(&conf), &remote).project(&project).vm(true);
    vm.check().unwrap();
    let vm = Arc::new(vm);
    let server = server("e");
    let c = Computer::at(vm.clone(), &server, "live.ada", Settings { on: true, memory_mb: 1024, cpus: 1, disk_gb: 8, ..Settings::default() }, None).with_image(Image::Plain);
    let began = Instant::now();
    let (code, out) = run(&c, "systemd-detect-virt; nproc; awk '/MemTotal/ {print int($2/1024)}' /proc/meminfo; pwd; id -un; unshare -Ur /usr/sbin/chroot / true; echo \"in its own namespace: $?\"");
    println!("virtual machine made and ran in {:?}: {}", began.elapsed(), out.replace('\n', " | "));
    assert_eq!(code, Some(0));
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!((lines[0], lines[1], lines[3], lines[4]), ("kvm", "1", "/home/rivet", "rivet"));
    println!("a user namespace of the user's own, with chroot in it: {}", lines[5]);
    assert!(lines[2].parse::<u32>().unwrap() <= 1024, "{out}");
    c.write_file("kept.txt", b"kept", Duration::from_secs(30)).unwrap();
    c.sleep().unwrap();
    assert_eq!(run(&c, "cat kept.txt").1, "kept");
    c.remove().unwrap();
    assert!(vm.list_tagged(&server).unwrap().is_empty());
}
