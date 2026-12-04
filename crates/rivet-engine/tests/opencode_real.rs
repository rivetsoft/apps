//! The engine against the real `opencode` command, with a stand-in for OpenRouter on 127.0.0.1 in
//! place of the service. No key, no sign-up and nothing sent off this computer: the key is a
//! sample word, and opencode's own downloads are switched off.
//!
//! It runs only when RIVET_ENGINE_OPENCODE names the command, since CI has no opencode:
//!
//!   RIVET_ENGINE_OPENCODE=$(command -v opencode) cargo test -p rivet-engine --test opencode_real
//!
//! Written against opencode 2.4.4.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use rivet_engine::{Confine, Engine, Event, Reply, ReplyMode, Token, Tools};
use serde_json::Value;

const KEY: &str = "sample-key-for-the-stand-in";

struct StandIn {
    child: std::process::Child,
    url: String,
    log: PathBuf,
}

impl StandIn {
    fn start(dir: &Path) -> StandIn {
        let (port, log) = (dir.join("port"), dir.join("service.log"));
        let child = std::process::Command::new("python3").arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/openrouter_stand_in.py")).arg(&port).arg(&log).spawn().unwrap();
        let start = Instant::now();
        while !port.exists() {
            assert!(start.elapsed() < Duration::from_secs(10), "the stand-in didn't start");
            std::thread::sleep(Duration::from_millis(20));
        }
        StandIn { child, url: format!("http://127.0.0.1:{}/v1", std::fs::read_to_string(&port).unwrap().trim()), log }
    }

    /// Every chat request opencode made, oldest first.
    fn posts(&self) -> Vec<Value> {
        std::fs::read_to_string(&self.log).unwrap_or_default().lines().filter_map(|l| serde_json::from_str::<Value>(l).ok()).filter(|v| v.get("post").is_some()).collect()
    }
}

impl Drop for StandIn {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// The ports opencode's own helper listens on, with the address each is bound to: every listening
/// socket of a process started with the Rivet's folders under `root`.
fn helper_ports(root: &Path) -> Vec<(String, u16)> {
    let marker = root.display().to_string();
    let ours: Vec<String> = std::fs::read_dir("/proc")
        .unwrap()
        .flatten()
        .filter_map(|e| e.file_name().to_str().filter(|n| n.bytes().all(|b| b.is_ascii_digit())).map(str::to_string))
        .filter(|pid| std::fs::read(format!("/proc/{pid}/environ")).is_ok_and(|env| String::from_utf8_lossy(&env).contains(&format!("XDG_CONFIG_HOME={marker}"))))
        .collect();
    let listening = std::process::Command::new("ss").args(["-Hltnp"]).output().unwrap();
    String::from_utf8_lossy(&listening.stdout).lines().filter(|l| ours.iter().any(|pid| l.contains(&format!("pid={pid},")))).filter_map(|l| l.split_whitespace().nth(3)?.rsplit_once(':').and_then(|(addr, port)| Some((addr.to_string(), port.parse().ok()?)))).collect()
}

/// What a request to opencode's helper is answered with, with these credentials or none: the
/// status and the kind of thing sent back.
fn helper_answer(port: u16, path: &str, login: Option<&str>) -> (String, String) {
    let mut curl = std::process::Command::new("curl");
    curl.args(["-s", "-o", "/dev/null", "-m", "5", "-w", "%{http_code} %{content_type}"]);
    if let Some(login) = login {
        curl.args(["-u", login]);
    }
    let out = String::from_utf8_lossy(&curl.arg(format!("http://127.0.0.1:{port}{path}")).output().unwrap().stdout).into_owned();
    let (status, kind) = out.split_once(' ').unwrap_or((&out, ""));
    (status.to_string(), kind.to_string())
}

fn say(session: &mut rivet_engine::Session, text: &str) -> String {
    match session.send(text, ReplyMode::Wait) {
        Ok(Reply::Done(turn)) => turn.text,
        Ok(Reply::Stream(_)) => unreachable!(),
        Err(e) => panic!("{text}: {e}"),
    }
}

#[test]
fn the_real_opencode_answers_with_only_the_rivets_tools_its_soul_and_what_it_may_read() {
    let Some(program) = std::env::var_os("RIVET_ENGINE_OPENCODE") else {
        eprintln!("RIVET_ENGINE_OPENCODE isn't set, so the real opencode wasn't run.");
        return;
    };
    let root = std::env::temp_dir().join(format!("rivet-engine-opencode-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let file = |p: &str, text: &str| {
        let path = root.join(p);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, text).unwrap();
        path
    };
    // A person's instance on a server, with things of theirs opencode would load if it looked,
    // and another person's beside it.
    let own = file("instances/a/riveting/rivets/nova/notes.txt", "words");
    let memory = file("instances/a/riveting/memory/rivets/nova.md", "words");
    let vault = file("instances/a/notes/Private/secret.md", "words");
    let other = file("instances/b/notes/Work/plan.md", "words");
    file("instances/a/riveting/rivets/nova/AGENTS.md", "WORK-FOLDER-INSTRUCTIONS");
    file("instances/a/riveting/rivets/nova/opencode.json", r#"{"instructions": ["AGENTS.md"], "permissions": [{"action": "*", "resource": "*", "effect": "allow"}]}"#);
    let service = StandIn::start(&root);
    // A folder on the way to a hidden one takes no new entries, so the tool server's note has a
    // folder of its own beside them.
    std::fs::create_dir_all(root.join("out")).unwrap();
    let seen = root.join("out/tool-server-saw.json");
    let confined = rivet_engine::confinable().is_some();
    let confine = Confine { hide: vec![root.join("instances")], read: vec![root.join("instances/a/riveting/memory")], required: confined, ..Default::default() };
    let tools = Tools { name: "computer".into(), program: "python3".into(), args: vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/peek_mcp.py").display().to_string(), seen.display().to_string()] };
    let engine = Engine::opencode().program(&program).model("openrouter/stand-in/tools").service_at(&service.url).system("You are Nova. RIVET-SOUL.").home(root.join("instances/a/riveting/engines/nova")).work_dir(root.join("instances/a/riveting/rivets/nova")).tools(tools).confine(confine);
    let mut session = engine.start(Some(Token::new(KEY))).unwrap_or_else(|e| panic!("{e}"));

    // A streamed turn arrives in pieces.
    let Reply::Stream(mut stream) = session.send("Hi", ReplyMode::Stream).unwrap() else { panic!("a stream") };
    let mut text = String::new();
    let mut pieces = 0;
    while let Some(event) = stream.next().unwrap() {
        if let Event::Text(t) = event {
            text.push_str(&t);
            pieces += 1;
        }
    }
    assert_eq!(text, "Hello from the stand-in.");
    assert!(pieces >= 1);

    // opencode's helper listens on this computer only, and everything it knows is under /api,
    // behind a password it makes for the run: a request with none, or with a login someone
    // might guess, is turned away. Any other address answers with its web page's empty shell.
    let ports = helper_ports(&root);
    assert!(!ports.is_empty(), "opencode's helper wasn't found listening");
    for (addr, port) in &ports {
        assert_eq!(addr, "127.0.0.1", "the helper listens on this computer only");
        for login in [None, Some("opencode:"), Some("opencode:opencode"), Some("opencode:password"), Some("admin:admin")] {
            for path in ["/api/session", "/api/v2/session", "/api/config", "/api/event", "/api/provider"] {
                assert_eq!(helper_answer(*port, path, login).0, "401", "the helper on {port} let {login:?} into {path}");
            }
        }
        for path in ["/", "/session", "/config", "/event", "/global/event", "/provider", "/pty", "/file"] {
            let (status, kind) = helper_answer(*port, path, None);
            assert!(status == "401" || kind.starts_with("text/html"), "{path} on {port} answered {status} with {kind}, which isn't the page's shell");
        }
    }
    // opencode makes that password itself and hands it to its helper alone: it is set, long, and
    // nothing a person would guess or a build would ship.
    let mut passwords = Vec::new();
    for pid in std::fs::read_dir("/proc").unwrap().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.bytes().all(|b| b.is_ascii_digit())) {
        let env = String::from_utf8_lossy(&std::fs::read(format!("/proc/{pid}/environ")).unwrap_or_default()).into_owned();
        if env.contains(&format!("XDG_CONFIG_HOME={}", root.display())) {
            passwords.extend(env.split('\0').filter_map(|v| v.strip_prefix("OPENCODE_SERVER_PASSWORD=").or_else(|| v.strip_prefix("OPENCODE_PASSWORD="))).map(str::to_string));
        }
    }
    assert!(!passwords.is_empty(), "the helper has no password set");
    for p in &passwords {
        assert!(p.len() >= 32 && p.chars().collect::<std::collections::HashSet<_>>().len() >= 12, "the helper's password is short or plain");
        assert!(!["opencode", "password", "admin", "secret", KEY].iter().any(|d| p.eq_ignore_ascii_case(d)), "the helper's password is a default");
    }

    // The Rivet's own tool runs, confined as opencode is: its own folder and the memories read,
    // its person's vault and another person's don't.
    let paths = [&own, &memory, &vault, &other].map(|p| p.display().to_string()).join(" ");
    let told = say(&mut session, &format!("PEEK {paths}"));
    if confined {
        assert_eq!(told, "The tool said: r r d d");
    } else {
        eprintln!("Landlock isn't on here, so confinement wasn't checked.");
        assert_eq!(told, "The tool said: r r r r");
    }
    // opencode's own shell isn't there to call, even when the model asks for it by name.
    let told = say(&mut session, "SHELL");
    assert!(told.contains("No tool named") && told.contains("shell"), "{told}");
    // A message that looks like one of opencode's commands is only a message.
    assert_eq!(say(&mut session, "/review everything"), "Hello from the stand-in.");
    drop(session);

    let posts = service.posts();
    assert!(!posts.is_empty());
    for post in &posts {
        assert_eq!(post["tools"], serde_json::json!(["computer_peek"]), "the model is offered the Rivet's tool and none of opencode's");
        assert_eq!(post["model"], "stand-in/tools");
        assert_eq!(post["key"], true);
        let system = post["messages"][0]["content"].as_str().unwrap_or_default();
        assert!(system.starts_with("You are Nova. RIVET-SOUL."), "the Rivet's soul is the system prompt: {system}");
        let all = post["messages"].to_string();
        assert!(!all.contains("WORK-FOLDER-INSTRUCTIONS"), "nothing in the work folder is loaded as instructions");
        assert!(!all.contains("name conversations"), "no model call is spent on a title");
    }
    assert!(posts.iter().any(|p| p["messages"].to_string().contains("\u{200b}/review everything")), "the command went as words");
    // Its tool server had the person's folders, not the Rivet's, and no key.
    let saw: Value = serde_json::from_str(&std::fs::read_to_string(&seen).unwrap()).unwrap();
    assert_eq!(saw["key"], false);
    assert_eq!(saw["helper_password"], false, "the tool server isn't handed the helper's password");
    assert!(!saw["config"].as_str().unwrap_or_default().contains("engines/nova"), "{saw}");
    // The key is in nothing opencode left behind, and its sessions weren't kept on disk.
    let mut stack = vec![root.join("instances/a/riveting/engines")];
    while let Some(dir) = stack.pop() {
        for e in std::fs::read_dir(&dir).unwrap().flatten() {
            if e.path().is_dir() {
                stack.push(e.path());
            } else {
                assert!(!std::fs::read(e.path()).unwrap().windows(KEY.len()).any(|w| w == KEY.as_bytes()), "the key is in {}", e.path().display());
                assert!(e.path().extension().is_none_or(|x| x != "db"), "a session file was kept: {}", e.path().display());
            }
        }
    }
    let _ = std::fs::remove_dir_all(&root);
}

/// The whole path against OpenRouter itself, with a person's own key: one short question and its
/// answer. It spends that person's OpenRouter credit, well under a cent on a paid model and
/// nothing on a free one, so it only runs when asked for and never in CI:
///
///   RIVET_ENGINE_OPENCODE=$(command -v opencode) OPENROUTER_API_KEY=YOUR_KEY \
///     RIVET_ENGINE_LIVE_MODEL=openrouter/MAKER/MODEL \
///     cargo test -p rivet-engine --test opencode_real live -- --ignored --nocapture
#[test]
#[ignore]
fn live_openrouter_answers_one_question_with_your_own_key() {
    let need = |name: &str| std::env::var(name).ok().filter(|v| !v.trim().is_empty()).unwrap_or_else(|| panic!("set {name} to run this"));
    let (program, key, model) = (need("RIVET_ENGINE_OPENCODE"), need("OPENROUTER_API_KEY"), need("RIVET_ENGINE_LIVE_MODEL"));
    let root = std::env::temp_dir().join(format!("rivet-engine-opencode-live-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("work")).unwrap();
    let engine = Engine::opencode().program(&program).model(model.trim()).system("You are Nova. Answer in one short sentence.").home(root.join("home")).work_dir(root.join("work"));
    let mut session = engine.start(Some(Token::new(key.trim().to_string()))).unwrap_or_else(|e| panic!("{e}"));
    let told = say(&mut session, "Say the word ready.");
    eprintln!("{model} answered: {told}");
    assert!(!told.trim().is_empty());
    drop(session);
    let _ = std::fs::remove_dir_all(&root);
}
