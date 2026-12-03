//! Checks against a real Podman or Docker on this computer. They build the Rivet computer image
//! the first time, so they're left out of a plain `cargo test`:
//! `cargo test -p rivet-computer --test live -- --ignored --test-threads 1`

use std::net::TcpListener;
use std::time::Duration;

use rivet_computer::{Computer, Image, Runtime, Settings, Shared};

const T: Duration = Duration::from_secs(120);

fn computer(rivet: &str, settings: Settings) -> Computer {
    let runtime = Runtime::detect().expect("Podman or Docker");
    let c = Computer::new(runtime, rivet, Settings { on: true, ..settings });
    c.remove().unwrap();
    c
}

fn run(c: &Computer, command: &str) -> (Option<i32>, String) {
    let r = c.run(command, T).unwrap();
    (r.code, r.output)
}

#[test]
#[ignore = "needs Podman or Docker"]
fn a_rivet_cant_reach_the_persons_home_or_sign_ins() {
    let home = std::env::home_dir().unwrap();
    let probe = home.join(".claude/rivet-computer-probe");
    let made = !probe.parent().unwrap().exists();
    std::fs::create_dir_all(probe.parent().unwrap()).unwrap();
    std::fs::write(&probe, "the person's").unwrap();
    let c = computer("live-home", Settings::default());
    let (code, out) = run(&c, &format!("cat {} ; ls {} ; find / -xdev -name rivet-computer-probe 2>/dev/null", probe.display(), home.display()));
    assert!(!out.contains("the person's") && out.contains("No such file"), "{code:?} {out}");
    let (_, mounts) = run(&c, "awk '{print $2}' /proc/mounts");
    assert!(mounts.lines().all(|m| !m.starts_with(&*home.to_string_lossy()) && !m.starts_with("/home/rivet/Shared")), "nothing of the desktop is mounted: {mounts}");
    let _ = std::fs::remove_file(&probe);
    if made {
        let _ = std::fs::remove_dir(probe.parent().unwrap());
    }
    c.remove().unwrap();
}

#[test]
#[ignore = "needs Podman or Docker"]
fn its_files_are_listed_while_awake_and_copied_out_asleep() {
    let c = computer("live-files", Settings::default());
    assert_eq!(run(&c, "mkdir -p site .cache Shared && echo hi > site/index.html && echo x > .cache/junk && echo old > notes.md && touch -d 2020-01-01 notes.md").0, Some(0));
    let files = c.files().unwrap();
    let paths: Vec<&str> = files.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(paths, ["site/index.html", "notes.md"], "newest first, hidden left out");
    assert_eq!(files[0].size, 3);
    c.sleep().unwrap();
    assert!(c.files().is_err(), "an asleep computer isn't woken to be listed");
    let out = std::env::temp_dir().join(format!("rivet-computer-live-{}", std::process::id()));
    let copy = c.copy_out("site/index.html", &out).unwrap();
    assert_eq!(std::fs::read_to_string(&copy).unwrap(), "hi\n");
    let _ = std::fs::remove_dir_all(&out);
    c.remove().unwrap();
}

#[test]
#[ignore = "needs Podman or Docker"]
fn a_rivet_cant_read_another_rivets_computer() {
    let a = computer("live-ada", Settings::default());
    let b = computer("live-kai", Settings::default());
    assert_eq!(run(&a, "echo ada-only > note.txt && cat note.txt"), (Some(0), "ada-only\n".to_string()));
    let (_, out) = run(&b, "cat note.txt; grep -rs ada-only / --exclude-dir=proc --exclude-dir=sys 2>/dev/null | head -3; ls /home/rivet");
    assert!(!out.contains("ada-only"), "{out}");
    a.sleep().unwrap();
    assert_eq!(run(&a, "cat note.txt"), (Some(0), "ada-only\n".to_string()), "its files survive a sleep");
    a.remove().unwrap();
    b.remove().unwrap();
}

#[test]
#[ignore = "needs Podman or Docker, and the internet"]
fn the_network_is_on_by_default_and_the_desktops_own_services_are_not() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for s in listener.incoming().flatten() {
            use std::io::Write;
            let mut s = s;
            let _ = s.write_all(b"HTTP/1.0 200 OK\r\n\r\ndesktop-service");
        }
    });
    let c = computer("live-net", Settings::default());
    let (code, _) = run(&c, "curl -fsS -m 20 -o /dev/null https://example.com");
    assert_eq!(code, Some(0), "the internet");
    let gateway = r#"$(awk 'NR==2 {h=$3; printf "%d.%d.%d.%d", "0x" substr(h,7,2), "0x" substr(h,5,2), "0x" substr(h,3,2), "0x" substr(h,1,2)}' /proc/net/route)"#;
    let local = format!("for h in host.containers.internal host.docker.internal 10.0.2.2 {gateway}; do curl -s -m 3 http://$h:{port}/; done; true");
    let (_, out) = run(&c, &local);
    assert!(!out.contains("desktop-service"), "{out}");
    c.remove().unwrap();
    let off = computer("live-off", Settings { network: false, ..Settings::default() });
    assert_ne!(run(&off, "curl -fsS -m 10 -o /dev/null https://example.com").0, Some(0), "no network");
    off.remove().unwrap();
    let host = computer("live-host", Settings { host: true, ..Settings::default() });
    let (_, out) = run(&host, &local);
    assert!(out.contains("desktop-service"), "allowed, the desktop's services answer: {out}");
    host.remove().unwrap();
}

#[test]
#[ignore = "needs Podman or Docker"]
fn a_shared_folder_is_read_only_unless_allowed() {
    let dir = std::env::temp_dir().join(format!("rivet-computer-shared-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("readme.txt"), "shared").unwrap();
    let ro = computer("live-ro", Settings { shared: Some(Shared { path: dir.clone(), writable: false }), ..Settings::default() });
    assert_eq!(run(&ro, "cat Shared/readme.txt"), (Some(0), "shared".to_string()));
    assert_ne!(run(&ro, "echo x > Shared/new.txt").0, Some(0));
    ro.remove().unwrap();
    let rw = computer("live-rw", Settings { shared: Some(Shared { path: dir.clone(), writable: true }), ..Settings::default() });
    assert_eq!(run(&rw, "echo made-inside > Shared/new.txt").0, Some(0));
    assert_eq!(std::fs::read_to_string(dir.join("new.txt")).unwrap(), "made-inside\n");
    rw.remove().unwrap();
    // Riveting's own settings inside a shared folder: the Rivet sees an empty folder it can't write to.
    let config = dir.join("config");
    std::fs::create_dir_all(config.join("riveting")).unwrap();
    std::fs::write(config.join("riveting/integrations"), "kept from the Rivet").unwrap();
    // SAFETY: these tests run on one thread (--test-threads 1), and nothing else reads the environment here.
    unsafe { std::env::set_var("XDG_CONFIG_HOME", &config) };
    let covered = computer("live-covered", Settings { shared: Some(Shared { path: dir.clone(), writable: true }), ..Settings::default() });
    assert_eq!(run(&covered, "ls -A Shared/config/riveting | wc -l"), (Some(0), "0\n".to_string()));
    assert_ne!(run(&covered, "echo x > Shared/config/riveting/integrations").0, Some(0));
    assert_eq!(run(&covered, "cat Shared/readme.txt"), (Some(0), "shared".to_string()), "the rest of the folder is still there");
    assert_eq!(std::fs::read_to_string(config.join("riveting/integrations")).unwrap(), "kept from the Rivet");
    covered.remove().unwrap();
    unsafe { std::env::remove_var("XDG_CONFIG_HOME") };
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
#[ignore = "needs Podman or Docker"]
fn limits_hold_and_commands_that_run_too_long_stop() {
    let c = computer("live-limits", Settings { memory_mb: 256, cpus: 1, ..Settings::default() });
    let (code, _) = run(&c, "python3 -c 'b = bytearray(b\"x\") * (600 * 1024 * 1024)'");
    assert_ne!(code, Some(0), "more memory than its limit");
    let r = c.run("sleep 30", Duration::from_secs(2)).unwrap();
    assert_eq!(r.code, None);
    c.remove().unwrap();
}

#[test]
#[ignore = "needs Podman or Docker"]
fn a_servers_computers_are_listed_by_its_tag_and_a_desktops_are_not_among_them() {
    use rivet_computer::{Local, Provider, State};
    use std::sync::Arc;
    let local = Arc::new(Local::new(Runtime::detect().expect("Podman or Docker")));
    let server = "live-server";
    let mine = Computer::at(local.clone(), server, "live-tag", Settings { on: true, ..Settings::default() }, None);
    let desktop = computer("live-tag", Settings::default());
    mine.remove().unwrap();
    assert_eq!(run(&mine, "echo server > whose.txt").0, Some(0));
    assert_eq!(run(&desktop, "echo desktop > whose.txt; cat whose.txt"), (Some(0), "desktop\n".to_string()));
    assert_eq!(run(&mine, "cat whose.txt"), (Some(0), "server\n".to_string()), "the same Rivet id on a server and a desktop is two computers");
    let made = local.create(&rivet_computer::Spec { server: server.into(), rivet: "live-tag".into(), settings: mine.settings.clone(), image: rivet_computer::Image::when_here() }).unwrap();
    assert_eq!((Some(made.id.clone()), made.state), (mine.id(), State::Awake), "asking again finds the one that's there");
    mine.sleep().unwrap();
    let tagged = local.list_tagged(server).unwrap();
    assert_eq!(tagged.iter().map(|t| (t.id.as_str(), t.rivet.as_str(), t.state)).collect::<Vec<_>>(), [(made.id.as_str(), "live-tag", State::Asleep)]);
    assert!(local.list_tagged("").unwrap().iter().any(|t| Some(&t.id) == desktop.id().as_ref()), "a desktop's computers carry no server");
    local.delete(&made.id).unwrap();
    assert!(local.list_tagged(server).unwrap().is_empty(), "nothing tagged is left");
    desktop.remove().unwrap();
}

/// Needs the image with the Rivet apps built here, named in RIVET_COMPUTER_LIVE_IMAGE:
/// `podman build -f crates/rivet-computer/image/Containerfile -t rivet-computer:test .`
#[test]
#[ignore = "needs Podman or Docker, and RIVET_COMPUTER_LIVE_IMAGE"]
fn a_computer_without_the_rivet_apps_is_made_again_once_from_the_rivet_image_and_keeps_its_home() {
    let Ok(built) = std::env::var("RIVET_COMPUTER_LIVE_IMAGE") else {
        eprintln!("RIVET_COMPUTER_LIVE_IMAGE isn't set, so this was skipped.");
        return;
    };
    let plain = computer("live-version", Settings::default()).with_image(Image::Plain);
    assert_eq!(run(&plain, "echo kept > notes.txt; test -e /etc/rivet-computer-version; echo $?"), (Some(0), "1\n".to_string()));
    assert!(plain.apps().is_empty());
    plain.sleep().unwrap();
    let rivet = plain.with_image(Image::Rivet { name: built, pull: false });
    assert!(!rivet.apps().is_empty(), "the image is here, so its apps are known before it wakes");
    let (code, out) = run(&rivet, "cat notes.txt /etc/rivet-computer-version && command -v rivet-notes && touch /root/made-once");
    assert_eq!(code, Some(0), "{out}");
    assert_eq!(out, format!("kept\n{}\n/usr/local/bin/rivet-notes\n", rivet_computer::image::VERSION));
    rivet.sleep().unwrap();
    assert_eq!(run(&rivet, "cat /root/made-once && echo same"), (Some(0), "same\n".to_string()), "a computer on the right version isn't made again");
    rivet.remove().unwrap();
}

#[test]
#[ignore = "needs Podman or Docker"]
fn new_settings_make_the_computer_again_and_keep_its_home() {
    let c = computer("live-remake", Settings::default());
    assert_eq!(run(&c, "echo kept > notes.txt && nproc").0, Some(0));
    let bigger = c.with_settings(Settings { on: true, network: false, ..Settings::default() });
    assert_eq!(
        run(&bigger, "cat notes.txt"),
        (
            Some(0),
            "kept
"
            .to_string()
        ),
        "the home folder stays"
    );
    assert_ne!(run(&bigger, "curl -fsS -m 5 -o /dev/null https://example.com").0, Some(0), "and the new settings apply");
    bigger.remove().unwrap();
}


/// Needs the image with the Rivet apps built here, named in RIVET_COMPUTER_LIVE_IMAGE, as above.
#[test]
#[ignore = "needs Podman or Docker, and RIVET_COMPUTER_LIVE_IMAGE"]
fn the_rivet_apps_tools_are_listed_and_run_in_the_computer_and_a_screenshot_comes_back() {
    let Ok(built) = std::env::var("RIVET_COMPUTER_LIVE_IMAGE") else {
        eprintln!("RIVET_COMPUTER_LIVE_IMAGE isn't set, so this was skipped.");
        return;
    };
    let c = computer("live-apps", Settings::default()).with_image(Image::Rivet { name: built, pull: false });
    let used = std::sync::Mutex::new(std::time::Instant::now());
    let ask = |id: u64, method: &str, params: serde_json::Value| rivet_computer::mcp::handle(&c, &serde_json::json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}), &used).unwrap();
    let list = ask(1, "tools/list", serde_json::json!({}));
    let names: Vec<&str> = list["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
    for want in ["run", "read_file", "write_file", "screenshot", "notes_search", "notes_write_note", "files_list", "edit_apply_edit", "calendar_add_event", "bookmarks_add_link", "bookmarks_list_group"] {
        assert!(names.contains(&want), "{want} in {names:?}");
    }
    assert!(!names.iter().any(|n| n.starts_with("terminal_")), "Rivet Terminal has no tool server, so it's left out: {names:?}");
    let call = |id: u64, name: &str, arguments: serde_json::Value| ask(id, "tools/call", serde_json::json!({"name": name, "arguments": arguments}));
    let wrote = call(2, "notes_write_note", serde_json::json!({"note": "Plan", "markdown": "- [ ] Ship it\n", "vault": "Notes"}));
    assert_eq!(wrote["result"]["isError"], false, "{wrote}");
    assert_eq!(call(3, "notes_tick_todo", serde_json::json!({"note": "Plan", "todo": "Ship", "vault": "Notes"}))["result"]["isError"], false);
    assert_eq!(run(&c, "cat Notes/Plan.md"), (Some(0), "- [x] Ship it\n".to_string()), "the note is in the computer's home folder");
    let listed = call(4, "files_list", serde_json::json!({"path": "Notes"}));
    assert_eq!(listed["result"]["structuredContent"]["entries"][0]["name"], "Plan.md", "{listed}");
    let added = call(5, "calendar_add_event", serde_json::json!({"summary": "Call Sam", "start": "2026-12-04T15:00"}));
    assert_eq!(added["result"]["content"][0]["text"], "Added Call Sam to Personal.", "{added}");
    assert_eq!(call(6, "bookmarks_add_link", serde_json::json!({"url": "example.org", "group": "Reading"}))["result"]["isError"], false);
    assert_eq!(call(7, "edit_apply_edit", serde_json::json!({"path": "Notes/Plan.md", "old_text": "Ship it", "new_text": "Shipped"}))["result"]["isError"], false);
    assert_eq!(run(&c, "cat Notes/Plan.md").1, "- [x] Shipped\n");
    let missing = call(8, "notes_nothing", serde_json::json!({}));
    assert_eq!((missing["id"].clone(), missing["error"]["code"].clone()), (serde_json::json!(8), serde_json::json!(-32602)), "the app's error is passed back: {missing}");
    let shot = call(9, "screenshot", serde_json::json!({"program": "rivet-notes", "open": "Notes"}));
    assert_eq!(shot["result"]["isError"], false, "{shot}");
    assert_eq!(shot["result"]["content"][0]["mimeType"], "image/png");
    assert!(shot["result"]["content"][0]["data"].as_str().unwrap().len() > 10_000, "a picture, not an empty one");
    assert_eq!(shot["result"]["content"][1]["text"], "The Rivet Notes window, 1100×700, with Notes open.");
    assert!(c.files().unwrap().iter().all(|f| !f.path.contains("screenshot")), "the picture is hidden from the Rivet's files");
    let plain = c.with_image(Image::Plain);
    let three: Vec<String> = rivet_computer::mcp::handle(&plain, &serde_json::json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}), &used).unwrap()["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap().to_string()).collect();
    assert_eq!(three, ["run", "read_file", "write_file"]);
    c.remove().unwrap();
}
