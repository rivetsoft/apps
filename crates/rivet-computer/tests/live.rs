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
    let out = std::env::temp_dir().join(format!("rivet-computer-live-{}", std::process::id()));
    assert_eq!(std::fs::read_to_string(c.copy_out("site/index.html", &out).unwrap()).unwrap(), "hi\n", "copied out while it runs");
    c.sleep().unwrap();
    assert_eq!(run(&c, "ln -s /etc/passwd link && cat notes.md").1.trim(), "old", "it sleeps and wakes straight after a copy");
    assert!(c.copy_out("link", &out).is_err() && c.copy_out("site", &out).is_err(), "only a plain file leaves a running computer");
    let _ = std::fs::remove_dir_all(&out);
    c.sleep().unwrap();
    assert!(c.files().is_err(), "an asleep computer isn't woken to be listed");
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
fn programs_run_as_a_plain_user_and_an_older_computers_home_is_handed_over() {
    let Ok(built) = std::env::var("RIVET_COMPUTER_LIVE_IMAGE") else {
        eprintln!("RIVET_COMPUTER_LIVE_IMAGE isn't set, so this was skipped.");
        return;
    };
    let runtime = Runtime::detect().expect("Podman or Docker");
    let c = computer("live-user", Settings::default()).with_image(Image::Rivet { name: built.clone(), pull: false });
    // A home folder as an older computer left it, when programs in it ran as root.
    let volume = format!("rivet-computer-live-user-home:/home/rivet{}", if runtime.name() == "Podman" { ":Z" } else { "" });
    let old = std::process::Command::new(&runtime.program)
        .args(["run", "--rm", "--user", "0:0", "-v", &volume, &built, "sh", "-c", "mkdir -p ~/old/deep && echo kept > ~/old/deep/note.txt && chmod 600 ~/old/deep/note.txt && ln -s nowhere ~/old/link && chown -hR 0:0 /home/rivet && stat -c %u /home/rivet/old/deep/note.txt"])
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&old.stdout).trim(), "0", "{}", String::from_utf8_lossy(&old.stderr));

    let (code, out) = run(&c, "id -u; id -un; id -gn; grep CapEff /proc/self/status; stat -c '%U %a' /run/rivet-computer");
    assert_eq!((code, out.as_str()), (Some(0), "1000\nrivet\nrivet\nCapEff:\t0000000000000000\nrivet 700\n"), "a plain user with no capability, and the session's folder is its own");
    let (code, out) = run(&c, "stat -c %U ~ ~/old ~/old/deep/note.txt ~/old/link | sort -u; cat ~/old/deep/note.txt; echo more >> ~/old/deep/note.txt && touch ~/old/new && stat -c '%U:%G %a' ~/old/new");
    assert_eq!((code, out.as_str()), (Some(0), "rivet\nkept\nrivet:rivet 644\n"), "the older home folder is the user's now, to read and to write");
    if runtime.rootless() == Some(true) {
        use std::os::unix::fs::MetadataExt;
        let on_disk = c.home_on_disk().expect("the volume's folder").join("old/new");
        let me = std::fs::metadata(std::env::var("HOME").unwrap()).unwrap().uid();
        assert_eq!(std::fs::metadata(&on_disk).unwrap().uid(), me, "without root, the user in the computer is the person who runs Podman");
    }

    // Nothing gets it root, and the tools that would need it say what to do instead.
    let (code, out) = run(&c, "apt-get install -y cowsay");
    assert!(code == Some(100) && out.contains("apt-get can't change system packages in your computer") && out.contains("pip install"), "{code:?} {out}");
    let (code, out) = run(&c, "sudo apt-get install -y cowsay");
    assert!(code == Some(1) && out.starts_with("There's no sudo in your computer"), "{code:?} {out}");
    assert_eq!(run(&c, "apt list --installed 2>/dev/null | grep -c '^python3/'").1.trim(), "1", "a question that changes nothing still works");
    assert_ne!(run(&c, "touch /usr/local/bin/x /etc/x 2>&1; su -c id 2>&1 </dev/null; echo done").1.matches("Permission denied").count(), 0);
    assert_eq!(run(&c, "ls /usr/local/bin/x /etc/x 2>/dev/null | wc -l").1.trim(), "0");

    // What it installs goes in its home folder and is on its path: a small Python package with
    // a command, installed offline as pip install --user does from the network.
    let package = "mkdir -p ~/pkg/hello_rivet && cd ~/pkg && printf '[project]\\nname = \"hello-rivet\"\\nversion = \"1.0\"\\n[project.scripts]\\nhello-rivet = \"hello_rivet:main\"\\n[build-system]\\nrequires = [\"setuptools\"]\\nbuild-backend = \"setuptools.build_meta\"\\n' > pyproject.toml && printf 'def main():\\n    print(\"hello from rivet\")\\n' > hello_rivet/__init__.py && pip install --user --no-index --no-build-isolation . 2>&1 | tail -n 1";
    let (code, out) = run(&c, package);
    assert!(code == Some(0) && out.contains("Successfully installed hello-rivet-1.0"), "{code:?} {out}");
    assert_eq!(run(&c, "command -v hello-rivet && hello-rivet"), (Some(0), "/home/rivet/.local/bin/hello-rivet\nhello from rivet\n".to_string()));
    // It outlasts a sleep, and the screen and its apps run as the same user.
    c.sleep().unwrap();
    assert_eq!(run(&c, "hello-rivet && rivet-computer-session windows >/dev/null && ps -o user= -C softcore,rivet-shell | sort -u"), (Some(0), "hello from rivet\nrivet\n".to_string()));
    c.remove().unwrap();
}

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
    let (code, out) = run(&rivet, "cat notes.txt /etc/rivet-computer-version && command -v rivet-notes && touch /tmp/made-once");
    assert_eq!(code, Some(0), "{out}");
    assert_eq!(out, format!("kept\n{}\n/usr/local/bin/rivet-notes\n", rivet_computer::image::VERSION));
    rivet.sleep().unwrap();
    assert_eq!(run(&rivet, "cat /tmp/made-once && echo same"), (Some(0), "same\n".to_string()), "a computer on the right version isn't made again");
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
fn a_sleeping_computer_is_made_again_from_a_newer_build_of_its_image_and_keeps_its_home() {
    let Ok(built) = std::env::var("RIVET_COMPUTER_LIVE_IMAGE") else {
        eprintln!("RIVET_COMPUTER_LIVE_IMAGE isn't set, so this was skipped.");
        return;
    };
    let runtime = Runtime::detect().expect("Podman or Docker");
    let did = |args: &[&str]| std::process::Command::new(&runtime.program).args(args).output().unwrap();
    // The image under a name of its own, as a server pulls one, then a newer build under that name.
    let name = "localhost/rivet-computer-live-refresh:1";
    assert!(did(&["tag", &built, name]).status.success());
    let c = computer("live-refresh", Settings::default()).with_image(Image::Rivet { name: name.into(), pull: true });
    assert_eq!(run(&c, "echo kept > notes.txt; echo scratch > /tmp/scratch; cat /etc/rivet-computer-refreshed"), (Some(0), "0\n".to_string()));
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("live-refresh");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("Containerfile"), format!("FROM {built}\nRUN echo newer > /etc/rivet-computer-refreshed\n")).unwrap();
    let build = did(&["build", "-q", "-t", name, &dir.to_string_lossy()]);
    assert!(build.status.success(), "{}", String::from_utf8_lossy(&build.stderr));
    assert_eq!(run(&c, "cat /tmp/scratch /etc/rivet-computer-refreshed").1, "scratch\n0\n", "a computer that's awake is left as it is");
    c.sleep().unwrap();
    assert_eq!(run(&c, "cat notes.txt /etc/rivet-computer-refreshed; test -e /tmp/scratch; echo $?").1, "kept\nnewer\n1\n", "after a sleep it's the newer build, with its home folder");
    c.sleep().unwrap();
    assert_eq!(run(&c, "echo again > /tmp/scratch").0, Some(0));
    c.sleep().unwrap();
    assert_eq!(run(&c, "cat /tmp/scratch").1, "again\n", "and it isn't made again while the image stays the same");
    c.remove().unwrap();
    let _ = did(&["rmi", name]);
    let _ = std::fs::remove_dir_all(&dir);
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

/// Decodes standard base64, for the pictures the screen tools pass back.
fn unbase64(text: &str) -> Vec<u8> {
    let value = |c: u8| match c {
        b'A'..=b'Z' => c - b'A',
        b'a'..=b'z' => c - b'a' + 26,
        b'0'..=b'9' => c - b'0' + 52,
        b'+' => 62,
        _ => 63,
    };
    let bytes: Vec<u8> = text.bytes().filter(|b| *b != b'=').collect();
    let mut out = Vec::new();
    for chunk in bytes.chunks(4) {
        let n = chunk.iter().enumerate().fold(0u32, |n, (i, b)| n | u32::from(value(*b)) << (18 - 6 * i));
        out.extend(n.to_be_bytes()[1..chunk.len()].iter());
    }
    out
}

/// The screen: the first screen tool starts it, and nothing before does; apps open in it, and
/// clicks and keys change what it shows; a person taking over pauses the tools; and it's gone
/// after the computer sleeps. Needs the image with the Rivet apps, named in
/// RIVET_COMPUTER_LIVE_IMAGE, as above. With RIVET_COMPUTER_LIVE_SHOT set, a screen picture
/// with Notes and Terminal open is saved there.
#[test]
#[ignore = "needs Podman or Docker, and RIVET_COMPUTER_LIVE_IMAGE"]
fn the_screen_starts_on_the_first_screen_tool_and_clicks_and_keys_change_it() {
    use serde_json::{Value, json};
    let Ok(built) = std::env::var("RIVET_COMPUTER_LIVE_IMAGE") else {
        eprintln!("RIVET_COMPUTER_LIVE_IMAGE isn't set, so this was skipped.");
        return;
    };
    let c = computer("live-screen", Settings { network: false, ..Settings::default() }).with_image(Image::Rivet { name: built, pull: false });
    assert!(c.has_screen());
    let used = std::sync::Mutex::new(std::time::Instant::now());
    let call = |name: &str, arguments: Value| rivet_computer::mcp::handle(&c, &json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": name, "arguments": arguments}}), &used).unwrap()["result"].clone();
    let text = |r: &Value| r["content"].as_array().unwrap().iter().filter_map(|i| i["text"].as_str()).collect::<String>();
    let running = |c: &Computer| run(c, "pgrep -x softcore >/dev/null && echo yes || echo no").1.trim() == "yes";

    let names: Vec<String> = rivet_computer::mcp::handle(&c, &json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}), &used).unwrap()["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap().to_string()).collect();
    for t in rivet_computer::mcp::SCREEN_TOOLS {
        assert!(names.contains(&t.to_string()), "{t} in {names:?}");
    }
    assert_eq!(call("notes_write_note", json!({"note": "Plan", "markdown": "# Plan\n\n- [ ] Ship it\n", "vault": "Notes"}))["isError"], false);
    assert!(!running(&c), "listing tools and the apps' own tools don't start the screen");

    let began = std::time::Instant::now();
    let first = call("screen", json!({}));
    let took = began.elapsed();
    assert_eq!(first["isError"], false, "{first}");
    assert!(text(&first).starts_with("Your screen wasn't running, so it was started first, in ") && text(&first).ends_with("Your screen, 1280×800."), "{}", text(&first));
    eprintln!("first screen call, the screen started included: {:.1} s ({})", took.as_secs_f64(), text(&first));
    assert!(running(&c));

    let opened = call("open_app", json!({"program": "rivet-notes", "open": "Notes"}));
    assert!(text(&opened).starts_with("Opened Rivet Notes: Window "), "{opened}");
    let list = call("list_windows", json!({}));
    let windows = list["structuredContent"]["windows"].as_array().unwrap().clone();
    let notes = windows.iter().find(|w| w["app"] == "rivet-notes").unwrap_or_else(|| panic!("{list}"));
    assert_eq!(notes["focused"], true);
    let place = &notes["on_screen"];
    let (x, y, w, h) = (place["x"].as_i64().unwrap(), place["y"].as_i64().unwrap(), place["width"].as_i64().unwrap(), place["height"].as_i64().unwrap());
    assert!(x >= 0 && y >= 0 && w > 200 && h > 200 && x + w <= 1280 && y + h <= 800, "{list}");
    assert!(text(&list).contains(&format!("at x {x}, y {y}, {w}×{h}")), "{}", text(&list));

    let picture = |r: &Value| unbase64(r["content"][0]["data"].as_str().unwrap());
    let before = picture(&call("screen", json!({})));
    // The search field runs along the top of Notes' window.
    assert_eq!(text(&call("click", json!({"x": x + w / 2, "y": y + 49}))), format!("Clicked at {},{}.", x + w / 2, y + 49));
    assert_eq!(text(&call("type", json!({"text": "Ship"}))), "Typed 4 characters into the focused window.");
    std::thread::sleep(Duration::from_millis(500));
    let after_shot = call("screen", json!({}));
    let after = picture(&after_shot);
    assert!(after.starts_with(b"\x89PNG") && after.len() > 10_000, "a picture, not an empty one");
    assert_ne!(before, after, "the click and the typing changed what the screen shows");

    let second = call("open_app", json!({"program": "rivet-notes", "open": "Notes"}));
    assert!(text(&second).starts_with("Opened Rivet Notes"), "{second}");
    assert_eq!(text(&call("click", json!({"x": x + w / 2, "y": y + h / 2}))), format!("Clicked at {},{}.", x + w / 2, y + h / 2));
    let focused = call("list_windows", json!({}))["structuredContent"]["windows"].as_array().unwrap().iter().find(|w| w["focused"] == true).map(|w| w["id"].clone());
    assert_eq!(focused, Some(notes["id"].clone()), "clicking the first window focused it again");
    assert_eq!(text(&call("key", json!({"keys": "Escape"}))), "Pressed Escape.");

    let ran = call("run_in_terminal", json!({"command": "echo terminal-$((6*7))", "timeout_secs": 60}));
    assert!(text(&ran).contains("terminal-42") && text(&ran).contains("in Rivet Terminal, window"), "{ran}");
    assert!(call("list_windows", json!({}))["structuredContent"]["windows"].as_array().unwrap().iter().any(|w| w["app"] == "rivet-terminal"), "its window is on the screen");
    if let Ok(path) = std::env::var("RIVET_COMPUTER_LIVE_SHOT") {
        std::fs::write(path, picture(&call("screen", json!({})))).unwrap();
    }

    c.take_over(true).unwrap();
    let paused = call("click", json!({"x": 10, "y": 10}));
    assert_eq!((text(&paused).as_str(), paused["isError"].as_bool()), (rivet_computer::mcp::TAKEN, Some(true)));
    assert_eq!(text(&call("run", json!({"command": "true"}))), rivet_computer::mcp::TAKEN, "run waits too");
    c.take_over(false).unwrap();
    assert_eq!(call("list_windows", json!({}))["isError"], false, "and the screen tools work again once it's handed back");

    c.sleep().unwrap();
    assert!(!running(&c), "the screen is gone after the computer sleeps");
    assert!(run(&c, "rivet-computer-session status").1.contains("\"running\":false"));
    c.remove().unwrap();
}

/// A small site inside the computer, on 127.0.0.1:8000: a page of links, a form whose answers
/// the next page shows, a file to download, and a page that counts visits with a cookie.
const SITE: &str = r#"mkdir -p ~/site && cd ~/site
cat > index.html <<'EOF'
<!doctype html><meta charset=utf-8><title>Rivet test site</title>
<h1>Rivet test site</h1><p>A page served inside the computer.</p>
<ul><li><a href="form.html">The order form</a></li><li><a href="data.csv" download>The price list</a></li><li><a href="visits.html" target="_blank">Visits</a></li></ul>
<button onclick="document.getElementById('out').textContent='The button was pressed.'">Press me</button><p id=out></p>
EOF
cat > form.html <<'EOF'
<!doctype html><meta charset=utf-8><title>Order form</title><h1>Order form</h1>
<form action="result.html" method="get">
<label>Name <input name="name"></label>
<label>Size <select name="size"><option>Small</option><option>Medium</option><option>Large</option></select></label>
<label><input type="checkbox" name="gift" value="yes"> Gift wrap</label>
<input type="submit" value="Place order"></form>
EOF
cat > result.html <<'EOF'
<!doctype html><meta charset=utf-8><title>Order placed</title><h1>Order placed</h1><p id=q></p>
<script>document.getElementById('q').textContent='You sent: '+location.search.slice(1);</script>
EOF
cat > visits.html <<'EOF'
<!doctype html><meta charset=utf-8><title>Visits</title><p id=n></p>
<script>const n=1+Number((document.cookie.match(/visits=(\d+)/)||[0,0])[1]);document.cookie='visits='+n+';max-age=86400';document.getElementById('n').textContent='Visit '+n;</script>
EOF
printf 'item,price\nrivet,0.10\nbolt,0.25\n' > data.csv
(setsid python3 -m http.server 8000 --bind 127.0.0.1 >/dev/null 2>&1 &)
for i in 1 2 3 4 5 6 7 8 9 10; do curl -s -o /dev/null http://127.0.0.1:8000/ && break; sleep 0.3; done; echo served"#;

/// The web browser, driven by its tools in a real computer: with no screen first, then as a
/// window on the screen. Needs the image with the Rivet apps and the browser, named in
/// RIVET_COMPUTER_LIVE_IMAGE. RIVET_COMPUTER_LIVE_SHOT_BROWSER keeps the screen's picture.
#[test]
#[ignore = "needs Podman or Docker, and RIVET_COMPUTER_LIVE_IMAGE"]
fn the_browser_reads_follows_fills_and_downloads_and_is_a_window_once_the_screen_runs() {
    use serde_json::{Value, json};
    let Ok(built) = std::env::var("RIVET_COMPUTER_LIVE_IMAGE") else {
        eprintln!("RIVET_COMPUTER_LIVE_IMAGE isn't set, so this was skipped.");
        return;
    };
    let c = computer("live-browser", Settings::default()).with_image(Image::Rivet { name: built, pull: false });
    assert!(c.has_browser());
    let used = std::sync::Mutex::new(std::time::Instant::now());
    let call = |name: &str, arguments: Value| rivet_computer::mcp::handle(&c, &json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": name, "arguments": arguments}}), &used).unwrap()["result"].clone();
    let text = |r: &Value| r["content"].as_array().unwrap().iter().filter_map(|i| i["text"].as_str()).collect::<String>();
    let running = |program: &str| run(&c, &format!("pgrep -x {program} >/dev/null && echo yes || echo no")).1.trim() == "yes";
    let names: Vec<String> = rivet_computer::mcp::handle(&c, &json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}), &used).unwrap()["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap().to_string()).collect();
    for t in rivet_computer::mcp::BROWSER_TOOLS {
        assert!(names.contains(&t.to_string()), "{t} in {names:?}");
    }
    assert!(run(&c, SITE).1.ends_with("served\n"));
    assert!(!running("chromium") && !running("softcore"), "listing the tools starts neither the browser nor the screen");

    // With no screen: open, read, follow a numbered link, fill a form and send it, go back.
    let began = std::time::Instant::now();
    let home = call("browser_open", json!({"url": "127.0.0.1:8000"}));
    eprintln!("first browser call, the browser started included: {:.1} s", began.elapsed().as_secs_f64());
    assert_eq!(home["isError"], false, "{home}");
    assert!(text(&home).starts_with("Tab 1 of 1: Rivet test site\nAddress: http://127.0.0.1:8000/\n") && text(&home).contains("- The order form [1]\n- The price list [2]") && text(&home).contains("[4: button \"Press me\"]"), "{}", text(&home));
    assert!(running("chromium") && !running("softcore"), "the browser tools need no screen");
    let pressed = call("browser_click", json!({"number": 4}));
    assert!(text(&pressed).starts_with("Clicked number 4 \"Press me\".") && text(&pressed).contains("The button was pressed."), "{}", text(&pressed));
    let form = call("browser_click", json!({"number": 1}));
    assert!(text(&form).contains("Tab 1 of 1: Order form") && text(&form).contains("[1: text field \"Name\", empty]") && text(&form).contains("[2: choice \"Size\", holds \"Small\"; options: Small | Medium | Large]"), "{}", text(&form));
    assert_eq!(text(&call("browser_fill", json!({"number": 1, "text": "Ada"}))), "Put 3 characters in number 1.");
    assert_eq!(text(&call("browser_fill", json!({"number": 2, "text": "large"}))), "Number 2 now holds \"Large\".");
    assert!(text(&call("browser_fill", json!({"number": 2, "text": "huge"}))).starts_with("Number 2 has no choice like that. Its choices: Small | Medium | Large."));
    let sent = call("browser_fill", json!({"number": 3, "text": "on", "submit": true}));
    assert!(text(&sent).starts_with("Number 3 now holds \"on\". Sent its form.") && text(&sent).contains("Address: http://127.0.0.1:8000/result.html?name=Ada&size=Large&gift=yes") && text(&sent).contains("You sent: name=Ada&size=Large&gift=yes"), "{}", text(&sent));
    assert!(text(&call("browser_back", json!({}))).starts_with("Went back.\n\nTab 1 of 1: Order form"));
    let stale = call("browser_click", json!({"number": 77}));
    assert_eq!((stale["isError"].as_bool(), text(&stale).starts_with("There's no number 77 on the page now.")), (Some(true), true));

    // Downloads land in the home folder and nowhere else.
    assert_eq!(text(&call("browser_download", json!({"url": "http://127.0.0.1:8000/data.csv"}))), "Saved 32 bytes in your home folder as Downloads/data.csv.");
    assert_eq!(text(&call("browser_download", json!({"url": "http://127.0.0.1:8000/data.csv", "to": "site-copy/prices.csv"}))), "Saved 32 bytes in your home folder as site-copy/prices.csv.");
    assert_eq!(run(&c, "cat Downloads/data.csv site-copy/prices.csv | sort -u | wc -l").1.trim(), "3");
    for outside in ["/etc/rivet-download", "../rivet-download", "/tmp/rivet-download"] {
        let refused = call("browser_download", json!({"url": "http://127.0.0.1:8000/data.csv", "to": outside}));
        assert_eq!((refused["isError"].as_bool(), text(&refused).as_str()), (Some(true), "Downloads are saved only in your home folder. Give a place inside it."), "{outside}");
    }
    assert_eq!(run(&c, "ls /etc/rivet-download /rivet-download /tmp/rivet-download 2>/dev/null | wc -l").1.trim(), "0");
    call("browser_open", json!({"url": "127.0.0.1:8000"}));
    let clicked = call("browser_click", json!({"number": 2}));
    assert!(text(&clicked).contains("A download finished: it's in your home folder as Downloads/data (1).csv."), "a link that downloads saves there too: {}", text(&clicked));
    let picture = call("browser_picture", json!({}));
    assert_eq!(picture["content"][0]["mimeType"], "image/png", "{picture}");
    assert!(unbase64(picture["content"][0]["data"].as_str().unwrap()).len() > 2_000 && text(&picture).starts_with("The page Rivet test site at http://127.0.0.1:8000/, "), "{}", text(&picture));
    assert!(c.files().unwrap().iter().all(|f| !f.path.contains("page.png")), "the picture is hidden from the Rivet's files");

    // The browser is driven over a pipe: it listens on no port, and neither does its keeper.
    let listening = run(&c, "awk 'NR>1 && $4==\"0A\" {print $2}' /proc/net/tcp /proc/net/tcp6 2>/dev/null").1;
    assert_eq!(listening.trim(), "0100007F:1F40", "only the test's own site listens, on 127.0.0.1:8000: {listening}");
    let flags = run(&c, "for p in $(pgrep -x chromium); do tr '\\0' ' ' < /proc/$p/cmdline; echo; done").1;
    assert!(flags.contains("--remote-debugging-pipe") && flags.contains("--type=renderer") && !flags.contains("--no-sandbox") && !flags.contains("--disable-setuid-sandbox") && !flags.contains("--disable-seccomp"), "{flags}");

    // Chromium's own sandbox is on, by its own account, and nothing else in the computer can
    // use the call that sandbox needs: the Rivet's user holds no capability, so it can chroot
    // only inside a user namespace it made itself, where it reaches nothing new.
    let sandbox = run(&c, "rivet-computer-session browser sandbox | jq -r .say").1;
    for want in ["Layer 1 Sandbox\tNamespace", "PID namespaces\tYes", "Network namespaces\tYes", "Seccomp-BPF sandbox\tYes", "You are adequately sandboxed."] {
        assert!(sandbox.contains(want), "{want} in: {sandbox}");
    }
    let (code, out) = run(&c, "grep CapEff /proc/self/status; /usr/sbin/chroot / true");
    assert!(code != Some(0) && out.starts_with("CapEff:\t0000000000000000\n") && out.contains("Operation not permitted"), "{code:?} {out}");
    let renderer = run(&c, "p=$(pgrep -f -- '--type=renderer' | head -n 1); grep -E '^(Seccomp|NoNewPrivs):' /proc/$p/status | tr -s '\\t\\n' ' '; [ \"$(readlink /proc/$p/ns/user)\" != \"$(readlink /proc/self/ns/user)\" ] && [ \"$(readlink /proc/$p/ns/pid)\" != \"$(readlink /proc/self/ns/pid)\" ] && [ \"$(readlink /proc/$p/ns/net)\" != \"$(readlink /proc/self/ns/net)\" ] && echo apart").1;
    assert_eq!(renderer.trim(), "NoNewPrivs: 1 Seccomp: 2 apart", "a page's process is filtered and in namespaces of its own");
    assert_eq!(run(&c, "stat -c '%a %U' /run/rivet-computer /run/rivet-computer/browser.sock | tr '\\n' ' '").1.trim(), "700 rivet 755 rivet", "the keeper's socket is in a folder only the Rivet's user opens");

    // Its policies are the image's: no sign-in, no reporting, DNS only the computer's own.
    let policies = run(&c, "cat /etc/chromium/policies/managed/rivet-computer.json").1;
    assert!(policies.contains("\"BrowserSignin\": 0") && policies.contains("\"DnsOverHttpsMode\": \"off\""), "{policies}");
    assert!(run(&c, "ls ~/.config/chromium/Default >/dev/null && echo there").1.contains("there"), "the profile is in the home folder");

    // Once the screen runs, the same pages are in a window on it, which the screen tools see.
    assert_eq!(call("list_windows", json!({}))["isError"], false);
    assert!(running("softcore"));
    let again = call("browser_read", json!({}));
    assert!(text(&again).starts_with("Tab 1 of 1: Rivet test site"), "the page came along: {}", text(&again));
    let list = call("list_windows", json!({}));
    let window = list["structuredContent"]["windows"].as_array().unwrap().iter().find(|w| w["app"] == "chromium").cloned().unwrap_or_else(|| panic!("{list}"));
    assert_eq!(window["title"], "Rivet test site - Chromium");
    let form = call("browser_click", json!({"number": 1}));
    assert!(text(&form).contains("Order form"), "{}", text(&form));
    std::thread::sleep(Duration::from_millis(500));
    assert!(text(&call("list_windows", json!({}))).contains("Order form - Chromium (chromium)"), "what the tool did is what the window shows");
    let shot = call("screen", json!({}));
    let png = unbase64(shot["content"][0]["data"].as_str().unwrap());
    assert!(png.starts_with(b"\x89PNG") && png.len() > 10_000);
    if let Ok(path) = std::env::var("RIVET_COMPUTER_LIVE_SHOT_BROWSER") {
        std::fs::write(path, &png).unwrap();
    }
    // The screen tools work in its window: the address bar takes typing.
    assert_eq!(text(&call("key", json!({"keys": "ctrl+l"}))), "Pressed ctrl+l.");
    call("type", json!({"text": "127.0.0.1:8000/result.html?typed=by-hand\n"}));
    std::thread::sleep(Duration::from_secs(2));
    assert!(text(&call("browser_read", json!({}))).contains("You sent: typed=by-hand"), "the browser tools read what was typed in the window");
    let opened = call("open_app", json!({"program": "chromium", "open": "http://127.0.0.1:8000/visits.html"}));
    assert!(text(&opened).starts_with("Opened Chromium: Window "), "{opened}");
    assert!(text(&call("browser_tabs", json!({}))).contains("Tab 2, the current one: Visits"), "open_app's address is a new tab in the same browser");
    // One screen and one browser: Chromium's helpers all carry --type=, and Rivet Shell's own
    // `softcore msg` is no second screen.
    assert_eq!(run(&c, "pgrep -fc '^softcore --headless'; for p in $(pgrep -x chromium); do grep -qa -e --type= /proc/$p/cmdline || echo $p; done | wc -l").1.split_whitespace().collect::<Vec<_>>(), ["1", "1"]);

    // Take Over pauses the browser tools with the screen tools.
    c.take_over(true).unwrap();
    let paused = call("browser_read", json!({}));
    assert_eq!((text(&paused).as_str(), paused["isError"].as_bool()), (rivet_computer::mcp::TAKEN, Some(true)));
    c.take_over(false).unwrap();
    assert!(text(&call("browser_read", json!({}))).contains("Visit 1"));

    // Cookies are in the profile, on the home volume, so they outlast a sleep. Closing the last
    // tab closes the browser, which writes them out.
    assert!(text(&call("browser_close_tab", json!({"tab": 2}))).starts_with("Closed tab 2. 1 tab is left"));
    assert_eq!(text(&call("browser_close_tab", json!({"tab": 1}))), "Closed tab 1, the last one, so the browser closed. browser_open starts it again.");
    c.sleep().unwrap();
    assert!(run(&c, "cd ~/site && (setsid python3 -m http.server 8000 --bind 127.0.0.1 >/dev/null 2>&1 &) ; sleep 1; echo up").1.contains("up"));
    assert!(!running("chromium"), "the browser doesn't start with the computer");
    assert!(text(&call("browser_open", json!({"url": "127.0.0.1:8000/visits.html"}))).contains("Visit 2"), "the cookie outlasted the sleep");
    c.remove().unwrap();
}

/// With the computer's internet off, the browser reaches nothing outside it, by name or by
/// number, and still opens a page inside it.
#[test]
#[ignore = "needs Podman or Docker, and RIVET_COMPUTER_LIVE_IMAGE"]
fn with_the_internet_off_the_browser_reaches_nothing_outside_the_computer() {
    use serde_json::{Value, json};
    let Ok(built) = std::env::var("RIVET_COMPUTER_LIVE_IMAGE") else {
        eprintln!("RIVET_COMPUTER_LIVE_IMAGE isn't set, so this was skipped.");
        return;
    };
    let c = computer("live-browser-offline", Settings { network: false, ..Settings::default() }).with_image(Image::Rivet { name: built, pull: false });
    let used = std::sync::Mutex::new(std::time::Instant::now());
    let call = |name: &str, arguments: Value| rivet_computer::mcp::handle(&c, &json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": name, "arguments": arguments}}), &used).unwrap()["result"].clone();
    let text = |r: &Value| r["content"].as_array().unwrap().iter().filter_map(|i| i["text"].as_str()).collect::<String>();
    assert_eq!(run(&c, "ls /sys/class/net | tr '\\n' ' '").1.trim(), "lo", "the computer has no way out for any program");
    // By name, by number (which needs no DNS, so no DNS over HTTPS either), and a DNS-over-HTTPS
    // server itself.
    for address in ["https://example.com", "http://1.1.1.1", "https://1.1.1.1/dns-query?name=example.com", "https://dns.google/resolve?name=example.com"] {
        let r = call("browser_open", json!({"url": address}));
        assert_eq!(r["isError"], true, "{address}: {r}");
        assert!(text(&r).contains("couldn't be opened") && text(&r).ends_with("Your computer has no network, so only pages inside it open."), "{address}: {}", text(&r));
    }
    let r = call("browser_download", json!({"url": "https://example.com/file.zip"}));
    assert!(r["isError"] == true && text(&r).contains("couldn't be downloaded"), "{r}");
    assert!(run(&c, SITE).1.ends_with("served\n"));
    assert!(text(&call("browser_open", json!({"url": "127.0.0.1:8000"}))).starts_with("Tab 1 of 1: Rivet test site"), "a page inside the computer still opens");
    c.remove().unwrap();
}

/// A computer where Chromium's sandbox can't come up: one made as [Local] makes it, but with the
/// chroot call taken away, as computers were before the browser needed it. The browser doesn't
/// run there at all, and says why. Root, which Chromium refuses its sandbox, gets the same.
#[test]
#[ignore = "needs Podman or Docker, and RIVET_COMPUTER_LIVE_IMAGE"]
fn where_its_sandbox_cant_start_the_browser_says_it_cant_run_safely_and_stays_closed() {
    use rivet_computer::{Local, Provider, Spec};
    const UNSAFE: &str = "The web browser can't run safely on this computer: its sandbox couldn't start here, and it never runs without one. Tell the person.";
    let Ok(built) = std::env::var("RIVET_COMPUTER_LIVE_IMAGE") else {
        eprintln!("RIVET_COMPUTER_LIVE_IMAGE isn't set, so this was skipped.");
        return;
    };
    let runtime = Runtime::detect().expect("Podman or Docker");
    let local = Local::new(runtime.clone());
    let spec = Spec { server: String::new(), rivet: "live-unsafe".into(), settings: Settings { on: true, ..Settings::default() }, image: Image::Rivet { name: built.clone(), pull: false } };
    let id = local.id_for(&spec).unwrap();
    local.delete(&id).unwrap();
    let mut args = local.create_args(&spec, &built, false, runtime.rootless() == Some(true));
    args.splice(1..1, ["--cap-drop".to_string(), "SYS_CHROOT".to_string()]);
    let made = std::process::Command::new(&runtime.program).args(&args).output().unwrap();
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    local.start(&id).unwrap();
    let open = |local: &Local| local.exec(&id, &["rivet-computer-session", "browser", "open"], Some(br#"{"url": "http://127.0.0.1:8000"}"#), &[], T).unwrap();
    let started = std::time::Instant::now();
    let ran = open(&local);
    assert!(ran.code != Some(0) && ran.output.trim() == UNSAFE, "{:?} {}", ran.code, ran.output);
    eprintln!("the browser said it can't run safely after {:.1} s", started.elapsed().as_secs_f32());
    assert_eq!(open(&local).output.trim(), UNSAFE, "and again, each time it's asked");
    assert_eq!(local.exec(&id, &["sh", "-c", "pgrep -c chromium; cat /run/rivet-computer/*.log | grep -c no-sandbox"], None, &[], T).unwrap().output.lines().collect::<Vec<_>>(), ["0", "0"], "no Chromium is left running, and none was started without its sandbox");
    // As root, which Chromium gives no sandbox: the keeper doesn't start it at all.
    let root = std::process::Command::new(&runtime.program).args(["exec", "--user", "0:0", "-e", "RIVET_COMPUTER_SESSION_DIR=/tmp/root-session", &id, "sh", "-c", "echo '{\"url\": \"http://127.0.0.1:8000\"}' | rivet-computer-session browser open; pgrep -c chromium"]).output().unwrap();
    assert_eq!(format!("{}{}", String::from_utf8_lossy(&root.stderr), String::from_utf8_lossy(&root.stdout)).trim(), format!("{UNSAFE}\n0"));
    local.delete(&id).unwrap();
}

/// The live view the way a computer at Boat carries it, into a real computer. A stand-in for
/// Boat's API answers the commands and runs the view's in this container, so the view program,
/// its lines of base64, the named pipe its input comes through and the command that stops it are
/// the real ones, and only Boat isn't: nothing here runs at Boat. Needs the image with the Rivet
/// apps, named in RIVET_COMPUTER_LIVE_IMAGE, as above.
#[test]
#[ignore = "needs Podman or Docker, and RIVET_COMPUTER_LIVE_IMAGE"]
fn the_live_view_crosses_a_stream_shaped_like_boats_into_a_real_computer_and_back() {
    use rivet_computer::boat::Boat;
    use rivet_computer::fake_boat::FakeBoat;
    use rivet_computer::provider::Piped;
    use rivet_computer::{Provider, Spec};
    use serde_json::{Value, json};
    use std::io::{BufRead, BufReader, Read, Write};
    let Ok(built) = std::env::var("RIVET_COMPUTER_LIVE_IMAGE") else {
        eprintln!("RIVET_COMPUTER_LIVE_IMAGE isn't set, so this was skipped.");
        return;
    };
    let runtime = Runtime::detect().expect("Podman or Docker");
    let c = computer("live-boat-view", Settings { network: false, ..Settings::default() }).with_image(Image::Rivet { name: built, pull: false });
    assert_eq!(run(&c, "true").0, Some(0));
    let container = c.id().unwrap();
    let fake = FakeBoat::start("boat_live_view_0123456789");
    fake.polls(0);
    {
        let (program, container) = (runtime.program.clone(), container.clone());
        fake.running(move |command, env| {
            if !command.contains("/pipes/") {
                return None;
            }
            let mut p = std::process::Command::new(&program);
            p.args(["exec", "-i", "-w", "/home/rivet"]);
            for (k, v) in env {
                p.arg("-e").arg(format!("{k}={v}"));
            }
            p.args([container.as_str(), "sh", "-c", command]);
            Some(p)
        });
    }
    let boat = Boat::new(&fake.key).at(&fake.url);
    let id = boat.create(&Spec { server: "live".into(), rivet: "boat-view".into(), settings: Settings { on: true, ..Settings::default() }, image: Image::Plain }).unwrap().id;
    let began = std::time::Instant::now();
    let Piped { mut input, output, stop } = boat.pipe(&id, &["rivet-computer-session", "view"], &[]).unwrap();
    let mut out = BufReader::new(output);
    let mut next = move || -> (Value, Vec<u8>) {
        let mut line = String::new();
        assert!(out.read_line(&mut line).unwrap() > 0, "the view ended");
        let head: Value = serde_json::from_str(line.trim()).unwrap_or_else(|e| panic!("{e}: {line}"));
        let mut bytes = vec![0; head["bytes"].as_u64().unwrap() as usize];
        out.read_exact(&mut bytes).unwrap();
        (head, bytes)
    };
    let mut tell = |line: Value| writeln!(input, "{line}").and_then(|_| input.flush()).unwrap();
    assert_eq!(next().0["size"], json!([1280, 800]));
    let (head, png) = next();
    assert_eq!(head["full"], true, "{head}");
    assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"), "a PNG arrives as the bytes it was");
    assert_eq!((u32::from_be_bytes(png[16..20].try_into().unwrap()), u32::from_be_bytes(png[20..24].try_into().unwrap())), (1280, 800), "the whole screen");
    eprintln!("the first whole frame came {:.1} s after the view was asked for, {} bytes", began.elapsed().as_secs_f64(), png.len());

    // Lines written here reach the view through its pipe.
    tell(json!({ "do": "dance" }));
    let said = loop {
        let (head, _) = next();
        if let Some(why) = head["error"].as_str() {
            break why.to_string();
        }
    };
    assert_eq!(said, "The view doesn't know dance.");

    // The Rivet opens a terminal, and what a person types through the view lands in it.
    let used = std::sync::Mutex::new(std::time::Instant::now());
    let opened = rivet_computer::mcp::handle(&c, &json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "open_app", "arguments": {"program": "rivet-terminal"}}}), &used).unwrap()["result"].clone();
    assert!(opened["content"][0]["text"].as_str().unwrap_or_default().starts_with("Opened Rivet Terminal"), "{opened}");
    loop {
        let (head, png) = next();
        if head["full"] == false && png.len() > 2000 {
            break;
        }
    }
    tell(json!({ "do": "type", "text": "echo boat-view > typed.txt" }));
    tell(json!({ "do": "key", "keys": "Return" }));
    let typed = (0..40).any(|_| {
        std::thread::sleep(Duration::from_millis(250));
        run(&c, "cat typed.txt 2>/dev/null").1.trim() == "boat-view"
    });
    assert!(typed, "the typing reached the terminal");
    tell(json!({ "do": "full" }));
    loop {
        let (head, png) = next();
        if head["full"] == true {
            assert!(png.len() > 10_000);
            break;
        }
    }

    assert_eq!(run(&c, "pgrep -fc 'rivet-computer-session [v]iew'").1.trim(), "1", "one view program runs");
    // The sockets in the listening state (0A), as the kernel lists them.
    let listening = run(&c, "cat /proc/net/tcp /proc/net/tcp6 | awk '$4 == \"0A\"' | wc -l").1.trim().to_string();
    eprintln!("sockets listening in the computer while it's watched: {listening}");
    assert_eq!(listening, "0", "the computer opened no port");
    drop(tell);
    drop(input);
    drop(stop);
    let gone = (0..40).any(|_| {
        std::thread::sleep(Duration::from_millis(250));
        run(&c, "pgrep -fc 'rivet-computer-session [v]iew'").1.trim() == "0"
    });
    assert!(gone, "closing the view ends the program in the computer");
    assert_eq!(run(&c, "ls .cache/rivet-computer/pipes | wc -l").1.trim(), "0", "and removes its pipe");
    c.remove().unwrap();
}

/// Scrolling and dragging change what an app holds, read back from the file Rivet Edit saves
/// rather than from pictures, which a blinking cursor changes on its own. Needs the image with the
/// Rivet apps, named in RIVET_COMPUTER_LIVE_IMAGE, as above.
#[test]
#[ignore = "needs Podman or Docker, and RIVET_COMPUTER_LIVE_IMAGE"]
fn scrolling_and_dragging_in_rivet_edit_land_where_they_should() {
    use serde_json::{Value, json};
    let Ok(built) = std::env::var("RIVET_COMPUTER_LIVE_IMAGE") else {
        eprintln!("RIVET_COMPUTER_LIVE_IMAGE isn't set, so this was skipped.");
        return;
    };
    let c = computer("live-scroll", Settings { network: false, ..Settings::default() }).with_image(Image::Rivet { name: built, pull: false });
    let used = std::sync::Mutex::new(std::time::Instant::now());
    let call = |name: &str, arguments: Value| {
        let r = rivet_computer::mcp::handle(&c, &json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": name, "arguments": arguments}}), &used).unwrap()["result"].clone();
        assert_eq!(r["isError"], false, "{name}: {r}");
        r
    };
    let original: Vec<String> = (1..=200).map(|i| format!("line {i:03} alpha beta gamma delta")).collect();
    call(
        "write_file",
        json!({"path": "long.txt", "content": original.join("
") + "
"}),
    );
    let opened = call("open_app", json!({"program": "rivet-edit", "open": "long.txt"}));
    let list = call("list_windows", json!({}));
    let edit = list["structuredContent"]["windows"].as_array().unwrap().iter().find(|w| w["app"] == "rivet-edit").unwrap_or_else(|| panic!("{opened} {list}")).clone();
    let (x, y) = (edit["on_screen"]["x"].as_i64().unwrap(), edit["on_screen"]["y"].as_i64().unwrap());
    let lines = || run(&c, "cat long.txt").1.lines().map(str::to_string).collect::<Vec<_>>();
    let marked = |mark: &str| lines().iter().position(|l| l.ends_with(mark)).map(|i| i + 1);
    // A place in the text, a few lines below its top.
    let (tx, ty) = (x + 200, y + 177);
    let mark = |m: &str| {
        call("click", json!({"x": tx, "y": ty}));
        call("key", json!({"keys": "End"}));
        call("type", json!({"text": m}));
        call("key", json!({"keys": "ctrl+s"}));
        std::thread::sleep(Duration::from_millis(500));
    };
    mark(" MARK-A");
    let a = marked(" MARK-A").expect("the first mark was saved");
    call("scroll", json!({"x": x + 300, "y": y + 300, "down": 10}));
    std::thread::sleep(Duration::from_millis(500));
    mark(" MARK-B");
    let b = marked(" MARK-B").expect("the second mark was saved");
    assert!(b >= a + 10, "scrolling down moved the same place to a later line: A on line {a}, B on line {b}");

    // Drag across the middle of the line two below, and type over what it selected.
    call("drag", json!({"from_x": x + 300, "from_y": ty + 32, "to_x": x + 150, "to_y": ty + 32}));
    call("type", json!({"text": "Z"}));
    call("key", json!({"keys": "ctrl+s"}));
    std::thread::sleep(Duration::from_millis(500));
    let now = lines();
    assert_eq!(now.len(), original.len(), "{now:?}");
    let changed: Vec<(usize, &String)> = now.iter().enumerate().filter(|(i, l)| **l != original[*i] && !l.ends_with(" MARK-A") && !l.ends_with(" MARK-B")).collect();
    assert_eq!(changed.len(), 1, "one line changed by the drag: {changed:?}");
    let (i, line) = changed[0];
    assert!(line.contains('Z') && line.len() + 5 < original[i].len(), "the dragged text was replaced by Z: {line:?} was {:?}", original[i]);
    assert!(i + 1 > b, "on a line below the second mark: line {} after {b}", i + 1);
    c.remove().unwrap();
}

/// The real Podman, told to look for its init program where there is none, as on a machine that
/// has no catatonit. The setting is in a file of this test's own, which only the program this
/// returns reads, so nothing of the machine's own Podman changes.
fn podman_without_an_init(dir: &std::path::Path) -> Runtime {
    std::fs::create_dir_all(dir).unwrap();
    let conf = dir.join("containers.conf");
    std::fs::write(&conf, format!("[containers]\ninit_path = \"{}\"\n", dir.join("none/catatonit").display())).unwrap();
    let program = dir.join("podman");
    rivet_computer::fake::program(&program, &format!("#!/bin/sh\nCONTAINERS_CONF_OVERRIDE='{}' exec podman \"$@\"\n", conf.display()));
    Runtime::new(rivet_computer::Kind::Podman, &program.to_string_lossy())
}

#[test]
#[ignore = "needs Podman"]
fn a_computer_starts_on_a_machine_with_no_init_program_and_one_that_cant_says_so() {
    use std::process::Command;
    if Runtime::detect().map(|r| r.kind) != Some(rivet_computer::Kind::Podman) {
        eprintln!("skipped: this check needs Podman");
        return;
    }
    let dir = std::env::temp_dir().join(format!("rivet-computer-noinit-{}", std::process::id()));
    let runtime = podman_without_an_init(&dir);
    let said = |args: &[&str]| {
        let out = Command::new(&runtime.program).args(args).output().unwrap();
        (out.status.success(), String::from_utf8_lossy(&out.stdout).trim().to_string() + String::from_utf8_lossy(&out.stderr).trim())
    };
    let mut images = vec![Image::Plain];
    if let Ok(name) = std::env::var("RIVET_COMPUTER_LIVE_IMAGE") {
        images.push(Image::Rivet { name, pull: false });
    }
    for image in images {
        let c = Computer::new(runtime.clone(), "live-noinit", Settings { on: true, ..Settings::default() }).with_image(image.clone());
        c.remove().unwrap();
        assert_eq!(run(&c, "cat /proc/1/comm"), (Some(0), "tini\n".to_string()), "{image:?} starts through its own init");
        let (asked, why) = said(&["run", "--rm", "--init", rivet_computer::IMAGE, "true"]);
        assert!(!asked && why.contains("init"), "this Podman has no init program of its own: {why}");
        // A program left behind by its parent ends and is reaped, instead of staying as a zombie.
        assert_eq!(run(&c, "(sleep 1 &) ; sleep 3; ps -eo stat= | grep -c '^Z'; true").1, "0\n");
        let name = c.id().unwrap();
        c.sleep().unwrap();
        assert_eq!(said(&["inspect", "--format", "{{.State.ExitCode}}", &name]), (true, "143".to_string()), "it stopped when asked, not when killed");
        assert_eq!(run(&c, "echo again").1, "again\n", "and wakes again");
        assert_eq!(c.last_start(), Some(Ok(())));
        c.remove().unwrap();
    }
    // An image with no init of its own is still given Podman's, and here there is none.
    let bare = "localhost/rivet-computer-live-noinit:1";
    std::fs::write(dir.join("Containerfile"), format!("FROM {}\nENTRYPOINT []\n", rivet_computer::IMAGE)).unwrap();
    assert!(said(&["build", "-t", bare, "-f", &dir.join("Containerfile").to_string_lossy(), &dir.to_string_lossy()]).0);
    let c = Computer::new(runtime.clone(), "live-noinit", Settings { on: true, ..Settings::default() }).with_image(Image::Rivet { name: bare.into(), pull: false });
    let e = c.run("true", T).unwrap_err();
    assert!(e.starts_with("Your computer couldn't start. Tell the person that it needs a look on their computer. Podman said: ") && e.contains("init"), "{e}");
    assert!(c.last_start().is_some_and(|l| l.is_err_and(|l| l.starts_with("Podman said: "))));
    assert!(c.wake().unwrap_err().starts_with("This Rivet's computer couldn't start. "));
    c.remove().unwrap();
    assert!(said(&["rmi", bare]).0);
    let _ = std::fs::remove_dir_all(&dir);
}
