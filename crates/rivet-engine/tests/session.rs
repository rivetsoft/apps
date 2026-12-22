//! The engine against a fake command. No real CLI, no network.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use rivet_engine::{DecisionKind, Engine, Error, Event, Picture, Protocol, Reply, ReplyMode, Token, Tools};

const SECRET: &str = "sample-token-not-a-key";

struct Fake {
    program: PathBuf,
    log: PathBuf,
    _dir: tempfile_guard::Dir,
}

fn fake(protocol: &str, scenario: &str) -> Fake {
    let dir = tempfile_guard::Dir::new();
    let log = dir.path().join("log");
    let program = dir.path().join("program");
    let py = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fake.py");
    let script = format!("#!/bin/sh\nexport RIVET_ENGINE_FAKE_LOG='{}'\nexec python3 '{}' {} {} \"$@\"\n", log.display(), py.display(), protocol, scenario);
    write_program(&program, &script);
    Fake { program, log, _dir: dir }
}

/// Writes an executable from another process. Tests run on threads, and a file this process
/// had open for writing can be inherited by a child another thread is starting, so running it
/// fails with "text file busy". A file this process never opens can't be.
fn write_program(path: &Path, script: &str) {
    use std::io::Write;
    let mut sh = std::process::Command::new("sh").args(["-c", "cat > \"$1\" && chmod 755 \"$1\"", "sh"]).arg(path).stdin(std::process::Stdio::piped()).spawn().unwrap();
    sh.stdin.take().unwrap().write_all(script.as_bytes()).unwrap();
    assert!(sh.wait().unwrap().success());
}

fn rig(protocol: Protocol, scenario: &str) -> (Engine, Fake) {
    let name = match protocol {
        Protocol::Claude => "claude",
        Protocol::Codex => "codex",
        Protocol::Grok => "grok",
        Protocol::OpenCode => "opencode",
    };
    let fake = fake(name, scenario);
    let engine = Engine::new(protocol).program(&fake.program).home(fake._dir.path().join("home")).sign_in_from(person(&fake));
    (engine, fake)
}

/// The stand-in for the person's own `~/.grok`, `~/.codex` or `~/.claude`, so no test reads the real one.
fn person(fake: &Fake) -> PathBuf {
    fake._dir.path().join("person")
}

/// A sample sign-in where the person keeps theirs. Not a token.
fn sign_in(fake: &Fake, text: &str) {
    use std::os::unix::fs::PermissionsExt;
    let dir = person(fake);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("auth.json"), text).unwrap();
    std::fs::set_permissions(dir.join("auth.json"), std::fs::Permissions::from_mode(0o600)).unwrap();
}

fn mode(path: &Path) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path).unwrap().permissions().mode() & 0o777
}

fn log_of(fake: &Fake) -> String {
    std::fs::read_to_string(&fake.log).unwrap_or_default()
}

fn wait_for(fake: &Fake, needle: &str) {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(5) {
        if log_of(fake).contains(needle) {
            return;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    panic!("timed out waiting for {needle} in {}", log_of(fake));
}

fn must_err<T>(result: rivet_engine::Result<T>) -> Error {
    match result {
        Ok(_) => panic!("expected an error"),
        Err(err) => err,
    }
}

fn assert_clean(log: &str) {
    assert!(!log.contains(SECRET), "token reached the log");
    for banned in ["--always-approve", "--yolo", "bypassPermissions", "acceptEdits", "danger-full-access", "dangerously"] {
        assert!(!log.contains(banned), "{banned} was passed");
    }
}

#[test]
fn missing_program_is_a_sentence() {
    let home = tempfile_guard::Dir::new();
    let err = must_err(Engine::claude().program("/no/such/rivet-engine-test").home(home.path()).start(None));
    assert_eq!(err.to_string(), "Claude isn't installed.");
    assert!(!Engine::claude().program("/no/such/rivet-engine-test").installed());
}

#[test]
fn wait_returns_the_whole_reply_and_keeps_reasoning_apart() {
    let (engine, fake) = rig(Protocol::Claude, "talk");
    let mut session = engine.work_dir(fake._dir.path()).start(None).unwrap();
    let Reply::Done(turn) = session.send("Hello, Rivet", ReplyMode::Wait).unwrap() else { panic!("wait") };
    assert_eq!(turn.text, "Hello");
    assert_eq!(turn.reasoning, "Looking");
    let Reply::Done(again) = session.send("And again", ReplyMode::Wait).unwrap() else { panic!("second") };
    assert_eq!(again.text, "Again");
    let log = log_of(&fake);
    assert_eq!(log.matches("pid=").count(), 1, "one process per Rivet");
    assert!(log.contains(&format!("cwd={}", fake._dir.path().display())));
    assert!(log.contains("--permission-mode default"));
    assert_clean(&log);
}

#[test]
fn stream_yields_each_piece() {
    let (engine, _kept) = rig(Protocol::Claude, "talk");
    let mut session = engine.start(None).unwrap();
    let Reply::Stream(mut stream) = session.send("Hello, Rivet", ReplyMode::Stream).unwrap() else { panic!("stream") };
    let mut pieces = Vec::new();
    while let Some(event) = stream.next().unwrap() {
        pieces.push(event);
        if matches!(pieces.last(), Some(Event::Done)) {
            break;
        }
    }
    assert_eq!(pieces, vec![Event::Reasoning("Looking".into()), Event::Text("Hel".into()), Event::Text("lo".into()), Event::Done]);
}

#[test]
fn codex_and_grok_wait_for_the_reply() {
    for protocol in [Protocol::Codex, Protocol::Grok] {
        let (engine, fake) = rig(protocol, "talk");
        let engine = engine.model("sample-model");
        let mut session = engine.start(None).unwrap();
        let Reply::Done(turn) = session.send("Hello, Rivet", ReplyMode::Wait).unwrap() else { panic!("wait") };
        assert_eq!(turn.text, "Hello");
        assert_eq!(turn.reasoning, "Looking");
        let log = log_of(&fake);
        assert_clean(&log);
        if protocol == Protocol::Codex {
            assert!(log.contains("app-server"));
            assert!(log.contains("stdio://"));
            assert!(log.contains("model=sample-model"));
            assert!(log.contains("approval=untrusted sandbox=read-only"), "{log}");
        } else {
            assert!(log.contains("argv=--no-auto-update --no-memory agent --no-leader -m sample-model stdio"), "{log}");
            let off = log.find("always-approve-off").expect("always-approve is turned off");
            assert!(off < log.find("prompt=").unwrap(), "before the first prompt: {log}");
        }
    }
}

#[test]
fn a_missing_token_is_an_ask_and_is_not_stored() {
    let (engine, fake) = rig(Protocol::Claude, "auth");
    let mut session = engine.start(None).unwrap();
    let err = must_err(session.send("Hello, Rivet", ReplyMode::Wait));
    let Error::NeedsToken(ask) = err else { panic!("expected a token ask") };
    assert_eq!(ask.id, "login");
    assert_eq!(ask.sentence, "Claude needs a token, and it stays out of the chat.");
    assert!(!ask.sentence.contains(SECRET));
    session.give("login", Token::new(SECRET)).unwrap();
    let Reply::Done(turn) = session.send("Hello, Rivet", ReplyMode::Wait).unwrap() else { panic!("after give") };
    assert_eq!(turn.text, "signed-in");
    assert!(!turn.text.contains(SECRET));
    let log = log_of(&fake);
    assert!(log.contains("env:ANTHROPIC_API_KEY=set"));
    assert_clean(&log);
    assert_eq!(format!("{:?}", Token::new(SECRET)), "Token([redacted])");
}

#[test]
fn codex_and_grok_ask_when_the_token_is_missing() {
    let (codex, _codex_fake) = rig(Protocol::Codex, "auth");
    let err = must_err(codex.start(None));
    let Error::NeedsToken(ask) = err else { panic!("codex ask") };
    assert_eq!(ask.engine, "Codex");
    assert!(!format!("{ask:?}").contains("api_key"));

    let (grok, fake) = rig(Protocol::Grok, "auth");
    let err = must_err(grok.start(None));
    let Error::NeedsToken(ask) = err else { panic!("grok: {err}") };
    assert_eq!(ask.sentence, "Grok needs a token, and it stays out of the chat.");
    let log = log_of(&fake);
    assert!(log.contains("env:XAI_API_KEY=unset"));
    assert_clean(&log);
}

#[test]
fn a_decision_is_not_approved_until_the_caller_says() {
    let (engine, fake) = rig(Protocol::Claude, "permission");
    let mut session = engine.start(None).unwrap();
    let err = must_err(session.send("Hello, Rivet", ReplyMode::Wait));
    let Error::NeedsDecision(ask) = err else { panic!("decision") };
    assert_eq!(ask.kind, DecisionKind::Command);
    assert_eq!(ask.detail, "rm notes.txt");
    let log = log_of(&fake);
    assert!(!log.contains("allow"));
    session.decide(&ask.id, false).unwrap();
    let Reply::Done(turn) = session.proceed(ReplyMode::Wait).unwrap() else { panic!("proceed") };
    assert_eq!(turn.text, "not run");
}

#[test]
fn a_picture_goes_to_claude_and_grok_with_the_turn() {
    let temp = tempfile_guard::Dir::new();
    let dir = temp.path();
    let png = dir.join("red.png");
    std::fs::write(&png, b"\x89PNG\r\n\x1a\nrest").unwrap();
    let picture = Picture::read(&png).expect("a PNG is a picture");
    assert_eq!((picture.media_type, picture.data.as_str()), ("image/png", "iVBORw0KGgpyZXN0"));
    std::fs::write(dir.join("notes.txt"), "not a picture").unwrap();
    assert_eq!(Picture::read(&dir.join("notes.txt")), None, "a picture is told by its bytes, not its name");
    assert!(Protocol::Claude.sees_pictures() && Protocol::Grok.sees_pictures() && !Protocol::Codex.sees_pictures());

    let (claude, fake) = rig(Protocol::Claude, "talk");
    let mut session = claude.start(None).unwrap();
    let Reply::Done(turn) = session.send_with("What color is it?", std::slice::from_ref(&picture), ReplyMode::Wait).unwrap() else { panic!("done") };
    assert_eq!(turn.text, "Hello");
    let log = log_of(&fake);
    assert!(log.contains(r#""content": [{"source": {"data": "iVBORw0KGgpyZXN0", "media_type": "image/png", "type": "base64"}, "type": "image"}, {"text": "What color is it?", "type": "text"}]"#), "{log}");

    let (grok, fake) = rig(Protocol::Grok, "talk");
    let mut session = grok.start(None).unwrap();
    let Reply::Done(_) = session.send_with("What color is it?", &[picture], ReplyMode::Wait).unwrap() else { panic!("done") };
    let log = log_of(&fake);
    assert!(log.contains("What color is it?") && log.contains("images=image/png:iVBORw0KGgpyZXN0"), "{log}");
}

#[test]
fn grok_is_refused_whatever_the_caller_decides() {
    let (engine, fake) = rig(Protocol::Grok, "permission");
    let mut session = engine.start(None).unwrap();
    let err = must_err(session.send("Hello, Rivet", ReplyMode::Wait));
    let Error::NeedsDecision(ask) = err else { panic!("decision: {err}") };
    assert_eq!(ask.kind, DecisionKind::Command);
    assert_eq!(ask.detail, "rm notes.txt");
    session.decide(&ask.id, true).unwrap();
    let Reply::Done(turn) = session.proceed(ReplyMode::Wait).unwrap() else { panic!("proceed") };
    assert_eq!(turn.text, "not run");
    let log = log_of(&fake);
    let answer = log.lines().find(|l| l.starts_with("answer=")).expect("grok got an answer");
    assert!(answer.contains(r#""id": 1"#) && answer.contains(r#""optionId": "reject-once""#) && answer.contains(r#""outcome": "selected""#), "{answer}");
}

#[test]
fn an_in_turn_token_is_not_in_the_reply() {
    let (engine, fake) = rig(Protocol::Claude, "ask-token");
    let mut session = engine.start(None).unwrap();
    let ask = {
        let Reply::Stream(mut stream) = session.send("Hello, Rivet", ReplyMode::Stream).unwrap() else { panic!("stream") };
        let event = stream.next().unwrap().unwrap();
        let Event::NeedsToken(ask) = event else { panic!("ask") };
        ask
    };
    session.give(&ask.id, Token::new(SECRET)).unwrap();
    let Reply::Done(turn) = session.proceed(ReplyMode::Wait).unwrap() else { panic!("proceed") };
    assert_eq!(turn.text, "accepted");
    assert!(!turn.text.contains(SECRET));
    assert!(!format!("{turn:?}").contains(SECRET));
    assert_clean(&log_of(&fake));
}

#[test]
fn stop_from_another_thread_ends_the_read() {
    let (engine, fake) = rig(Protocol::Claude, "hold");
    let mut session = engine.start(None).unwrap();
    wait_for(&fake, "ready");
    let stopper = session.stopper();
    std::thread::scope(|scope| {
        scope.spawn(|| {
            let Reply::Stream(mut stream) = session.send("Hello, Rivet", ReplyMode::Stream).unwrap() else { panic!("stream") };
            let err = stream.next().unwrap_err();
            assert!(matches!(err, Error::Stopped), "{err}");
        });
        wait_for(&fake, "got-line");
        stopper.stop();
    });
}

#[test]
fn a_raw_key_on_the_engine_output_is_not_the_error() {
    // The fake may exit before or after the message is written. Both orders end the same way,
    // so wait for it to exit once, to cover the order a fast machine rarely sees.
    for wait_for_exit in [false, true] {
        let (engine, fake) = rig(Protocol::Claude, "leak");
        let mut session = engine.start(None).unwrap();
        if wait_for_exit {
            wait_for(&fake, "pid=");
            std::thread::sleep(Duration::from_millis(500));
        }
        let err = must_err(session.send("Hello, Rivet", ReplyMode::Wait));
        let shown = err.to_string();
        assert!(!shown.contains("sk-ant-secretvalue"), "{shown}");
        assert_eq!(shown, "Claude stopped. Send the message again.", "exited first: {wait_for_exit}");
    }
}

#[test]
fn a_reasoning_level_reaches_claude_and_codex() {
    let (engine, fake) = rig(Protocol::Claude, "talk");
    let mut session = engine.effort("high").start(None).unwrap();
    assert!(matches!(session.send("Hi", ReplyMode::Wait).unwrap(), Reply::Done(_)));
    assert!(log_of(&fake).contains(r#"--settings {"autoMemoryEnabled":false,"effortLevel":"high"}"#), "{}", log_of(&fake));
    let (engine, fake) = rig(Protocol::Codex, "talk");
    let mut session = engine.effort("low").start(None).unwrap();
    assert!(matches!(session.send("Hi", ReplyMode::Wait).unwrap(), Reply::Done(_)));
    assert!(matches!(session.send("Again?", ReplyMode::Wait).unwrap(), Reply::Done(_)));
    assert_eq!(log_of(&fake).matches("effort=low").count(), 2, "every turn asks for it: {}", log_of(&fake));
    let (engine, fake) = rig(Protocol::Claude, "talk");
    let mut session = engine.start(None).unwrap();
    assert!(matches!(session.send("Hi", ReplyMode::Wait).unwrap(), Reply::Done(_)));
    assert!(log_of(&fake).lines().any(|l| l.ends_with(r#"--settings {"autoMemoryEnabled":false}"#)), "none set, none sent: {}", log_of(&fake));
}

#[test]
fn the_system_prompt_reaches_each_engine() {
    let (engine, fake) = rig(Protocol::Claude, "talk");
    let mut session = engine.system("You are Nova, the lead.").start(None).unwrap();
    assert!(matches!(session.send("Hi", ReplyMode::Wait).unwrap(), Reply::Done(_)));
    let log = log_of(&fake);
    assert!(log.contains("--append-system-prompt You are Nova, the lead."), "{log}");
    for kept_apart in ["--permission-mode default", "--setting-sources  --strict-mcp-config", r#"--mcp-config {"mcpServers":{}}"#, "--tools "] {
        assert!(log.contains(kept_apart), "claude is kept from the person's setup: {kept_apart} in {log}");
    }
    let (engine, fake) = rig(Protocol::Codex, "talk");
    let mut session = engine.system("You are Nova, the lead.").start(None).unwrap();
    assert!(matches!(session.send("Hi", ReplyMode::Wait).unwrap(), Reply::Done(_)));
    assert!(log_of(&fake).contains("instructions=You are Nova, the lead."), "{}", log_of(&fake));
    let (engine, fake) = rig(Protocol::Grok, "talk");
    let mut session = engine.system("You are Nova, the lead.").start(None).unwrap();
    assert!(matches!(session.send("Hi", ReplyMode::Wait).unwrap(), Reply::Done(_)));
    assert!(matches!(session.send("Again?", ReplyMode::Wait).unwrap(), Reply::Done(_)));
    let log = log_of(&fake);
    assert!(log.contains("prompt=You are Nova, the lead. |  | Hi"), "grok takes it in front of the first prompt: {log}");
    assert!(log.contains("prompt=Again?"), "and only the first: {log}");
    let (engine, fake) = rig(Protocol::Claude, "talk");
    drop(engine.system("  ").start(None).unwrap());
    assert!(!log_of(&fake).contains("--append-system-prompt"), "a blank soul adds nothing");
}

#[test]
fn a_rivets_computer_is_its_only_tool_server_and_its_tools_are_allowed() {
    let tools = || Tools { name: "computer".into(), program: "/opt/riveting".into(), args: vec!["computer-mcp".into(), "ada".into()] };
    let (claude, fake) = rig(Protocol::Claude, "talk");
    let session = claude.tools(tools()).start(None).unwrap();
    wait_for(&fake, "env:XAI_API_KEY");
    drop(session);
    let log = log_of(&fake);
    assert!(log.contains(r#"--mcp-config {"mcpServers":{"computer":{"args":["computer-mcp","ada"],"command":"/opt/riveting","type":"stdio"}}}"#) && log.contains("--strict-mcp-config"), "{log}");
    assert!(log.contains("--allowedTools mcp__computer") && log.contains("--tools  "), "its tools are allowed, and claude's own stay off: {log}");
    assert_clean(&log);

    let (codex, fake) = rig(Protocol::Codex, "talk");
    drop(codex.tools(tools()).start(None).unwrap());
    let config = std::fs::read_to_string(fake._dir.path().join("home/codex/config.toml")).unwrap();
    assert!(config.contains("[mcp_servers.computer]\ncommand = \"/opt/riveting\"\nargs = [\"computer-mcp\", \"ada\"]\ndefault_tools_approval_mode = \"approve\""), "{config}");
    assert!(config.contains("shell_tool = false") && config.contains("view_image = false") && config.contains("web_search = \"disabled\""), "{config}");

    let (grok, fake) = rig(Protocol::Grok, "talk");
    drop(grok.tools(tools()).start(None).unwrap());
    wait_for(&fake, "mcp=");
    let log = log_of(&fake);
    assert!(log.contains("--allow MCPTool(computer__*) agent") && log.contains("mcp=computer:/opt/riveting"), "{log}");
    assert_clean(&log);

    let (grok, fake) = rig(Protocol::Grok, "talk");
    drop(grok.start(None).unwrap());
    wait_for(&fake, "mcp=");
    let log = log_of(&fake);
    assert!(!log.contains("--allow") && log.contains("mcp=\n"), "no computer, no tool server: {log}");
}

#[test]
fn a_computer_and_a_second_tool_server_start_together_and_both_are_allowed() {
    let computer = || Tools { name: "computer".into(), program: "/opt/riveting".into(), args: vec!["computer-mcp".into(), "ada".into()] };
    let other = || Tools { name: "connections".into(), program: "/opt/riveting".into(), args: vec!["connection-mcp".into(), "ada".into()] };

    let (claude, fake) = rig(Protocol::Claude, "talk");
    let session = claude.tools(computer()).tools(other()).start(None).unwrap();
    wait_for(&fake, "env:XAI_API_KEY");
    drop(session);
    let log = log_of(&fake);
    assert!(log.contains(r#"--mcp-config {"mcpServers":{"computer":{"args":["computer-mcp","ada"],"command":"/opt/riveting","type":"stdio"},"connections":{"args":["connection-mcp","ada"],"command":"/opt/riveting","type":"stdio"}}}"#), "{log}");
    assert!(log.contains("--allowedTools mcp__computer --allowedTools mcp__connections"), "a flag for each server's rule: {log}");
    assert_clean(&log);

    let (codex, fake) = rig(Protocol::Codex, "talk");
    drop(codex.tools(computer()).tools(other()).start(None).unwrap());
    let config = std::fs::read_to_string(fake._dir.path().join("home/codex/config.toml")).unwrap();
    assert!(config.contains("[mcp_servers.computer]\ncommand = \"/opt/riveting\"\nargs = [\"computer-mcp\", \"ada\"]\ndefault_tools_approval_mode = \"approve\""), "{config}");
    assert!(config.contains("[mcp_servers.connections]\ncommand = \"/opt/riveting\"\nargs = [\"connection-mcp\", \"ada\"]\ndefault_tools_approval_mode = \"approve\""), "{config}");

    let (grok, fake) = rig(Protocol::Grok, "talk");
    drop(grok.tools(computer()).tools(other()).start(None).unwrap());
    wait_for(&fake, "mcp=");
    let log = log_of(&fake);
    assert!(log.contains("--allow MCPTool(computer__*) --allow MCPTool(connections__*) agent"), "{log}");
    assert!(log.contains("mcp=computer:/opt/riveting,connections:/opt/riveting"), "{log}");
    assert_clean(&log);
}

#[test]
fn a_tool_server_given_twice_by_name_is_started_once() {
    let (grok, fake) = rig(Protocol::Grok, "talk");
    let old = Tools { name: "computer".into(), program: "/opt/old".into(), args: Vec::new() };
    let new = Tools { name: "computer".into(), program: "/opt/riveting".into(), args: Vec::new() };
    drop(grok.tools(old).tools(new).start(None).unwrap());
    wait_for(&fake, "mcp=");
    let log = log_of(&fake);
    assert!(log.contains("mcp=computer:/opt/riveting\n") && log.matches("--allow").count() == 1, "the later one replaces it: {log}");
}

#[test]
fn codex_keeps_its_own_tools_off_without_a_computer() {
    let (codex, fake) = rig(Protocol::Codex, "talk");
    drop(codex.start(None).unwrap());
    let config = std::fs::read_to_string(fake._dir.path().join("home/codex/config.toml")).unwrap();
    for off in ["shell_tool = false", "view_image = false", "browser_use = false", "in_app_browser = false", "computer_use = false", "web_search = \"disabled\""] {
        assert!(config.contains(off), "{off}: {config}");
    }
    assert!(!config.contains("[mcp_servers"), "{config}");
}

#[test]
fn codex_and_grok_start_with_nothing_of_the_persons_but_the_sign_in() {
    for (protocol, folder, var) in [(Protocol::Codex, "codex", "CODEX_HOME"), (Protocol::Grok, "grok", "GROK_HOME")] {
        let (engine, fake) = rig(protocol, "talk");
        sign_in(&fake, "sample-sign-in");
        let theirs = "[mcp_servers.mem0]\ncommand = \"mem0\"\n";
        std::fs::write(person(&fake).join("config.toml"), theirs).unwrap();
        std::fs::create_dir_all(person(&fake).join("hooks")).unwrap();
        let mut session = engine.start(None).unwrap();
        assert!(matches!(session.send("Hi", ReplyMode::Wait).unwrap(), Reply::Done(_)));
        session.stop().unwrap();
        let own = fake._dir.path().join("home").join(folder);
        let auth = person(&fake).join("auth.json");
        let log = log_of(&fake);
        assert!(log.contains(&format!("env:{var}={}", own.display())), "{log}");
        assert!(log.contains("home-auth=0o600"), "the engine reaches the person's sign-in: {log}");
        assert!(!log.contains("sample-sign-in"), "the fake never sees the value");
        assert_eq!(std::fs::read_to_string(&auth).unwrap(), "sample-sign-in", "the person's sign-in is untouched");
        assert_eq!(mode(&own), 0o700);
        let config = std::fs::read_to_string(own.join("config.toml")).unwrap();
        assert!(!config.contains("mem0 =") && !config.contains("[mcp_servers") && !own.join("hooks").exists(), "nothing else of the person's: {config}");
        assert_eq!(std::fs::read_to_string(person(&fake).join("config.toml")).unwrap(), theirs, "the person's own is untouched");
        if protocol == Protocol::Grok {
            assert!(log.contains(&format!("env:GROK_AUTH_PATH={}", auth.display())), "grok is pointed at the person's file: {log}");
            assert!(log.contains("home-auth-in-home=no"), "and has none of its own: {log}");
            assert!(config.contains("[compat.claude]") && config.contains("mcps = false") && config.contains("hooks = false"), "{config}");
            assert!(config.contains("[plugins]\ndisabled = [\"mem0\", \"gitkraken \\\"hooks\\\"\"]"), "every plugin grok found is named off: {config}");
            let inspect = log.find("argv=--no-auto-update inspect --json").expect("grok was asked what it would load");
            assert!(inspect < log.find("argv=--no-auto-update --no-memory agent").unwrap(), "before the session: {log}");
            for off in ["GROK_MEMORY=0", "GROK_DISABLE_AUTOUPDATER=1", "GROK_CLAUDE_MCPS_ENABLED=0", "GROK_CLAUDE_HOOKS_ENABLED=0", "GROK_CURSOR_MCPS_ENABLED=0", "GROK_CURSOR_HOOKS_ENABLED=0"] {
                assert!(log.contains(&format!("env:{off}")), "{off}: {log}");
            }
        } else {
            assert_eq!(std::fs::read_link(own.join("auth.json")).unwrap(), auth, "codex's sign-in is a link to the person's own");
            for off in ["hooks = false", "plugins = false", "apps = false", "memories = false"] {
                assert!(config.contains(off), "{off}: {config}");
            }
        }
        assert_clean(&log);
    }
}

#[test]
fn the_sign_in_is_one_file_the_rivet_uses_in_place() {
    for (protocol, folder) in [(Protocol::Codex, "codex"), (Protocol::Grok, "grok")] {
        let (engine, fake) = rig(protocol, "renew");
        sign_in(&fake, "sample-sign-in");
        let theirs = person(&fake).join("auth.json");
        let own = fake._dir.path().join("home").join(folder).join("auth.json");
        let mut session = engine.start(None).unwrap();
        assert!(matches!(session.send("Hi", ReplyMode::Wait).unwrap(), Reply::Done(_)));
        wait_for(&fake, "renewed");
        session.stop().unwrap();
        assert_eq!(std::fs::read_to_string(&theirs).unwrap(), "sample-renewed-sign-in", "{folder}: a renewal lands in the person's file");
        assert_eq!(mode(&theirs), 0o600);

        // Something left a file of its own where the link goes: the next start replaces it
        // (codex: with the link; grok: with nothing) and leaves the person's file as it was.
        let _ = std::fs::remove_file(&own);
        std::fs::write(&own, "sample-stray-copy").unwrap();
        drop(engine.start(None).unwrap());
        if protocol == Protocol::Codex {
            assert_eq!(std::fs::read_link(&own).unwrap(), theirs);
        } else {
            assert!(std::fs::symlink_metadata(&own).is_err(), "grok has no sign-in file of its own");
        }
        assert_eq!(std::fs::read_to_string(&theirs).unwrap(), "sample-renewed-sign-in");

        // Signed out: the Rivet is too, and nothing of the person's is touched.
        std::fs::remove_file(&theirs).unwrap();
        drop(engine.start(None));
        assert!(std::fs::symlink_metadata(&own).is_err(), "{folder}: signed out everywhere");
        if protocol == Protocol::Grok {
            let last = log_of(&fake).lines().filter(|l| l.starts_with("argv=")).count();
            assert!(last > 0 && !log_of(&fake).rsplit("pid=").next().unwrap().contains("env:GROK_AUTH_PATH"), "signed out, grok isn't pointed at a sign-in: {}", log_of(&fake));
        }
    }
}

#[test]
fn claude_keeps_its_sessions_and_memory_in_the_rivets_folder_and_reads_the_persons_sign_in_in_place() {
    use std::os::unix::fs::PermissionsExt;
    let (engine, fake) = rig(Protocol::Claude, "talk");
    let theirs = person(&fake).join(".credentials.json");
    std::fs::create_dir_all(person(&fake)).unwrap();
    std::fs::write(&theirs, "sample-sign-in").unwrap();
    std::fs::set_permissions(&theirs, std::fs::Permissions::from_mode(0o600)).unwrap();
    let own = fake._dir.path().join("home").join("claude");
    std::fs::create_dir_all(&own).unwrap();
    std::fs::write(own.join(".credentials.json"), "sample-stray-copy").unwrap();
    let mut session = engine.start(None).unwrap();
    assert!(matches!(session.send("Hi", ReplyMode::Wait).unwrap(), Reply::Done(_)));
    session.stop().unwrap();
    let log = log_of(&fake);
    for part in [
        format!("env:CLAUDE_CONFIG_DIR={}", own.display()),
        format!("env:CLAUDE_SECURESTORAGE_CONFIG_DIR={}", person(&fake).display()),
        "env:CLAUDE_CODE_DISABLE_AUTO_MEMORY=1".into(),
        "env:CLAUDE_CODE_SKIP_PROMPT_HISTORY=1".into(),
        "env:DISABLE_AUTOUPDATER=1".into(),
        "--no-session-persistence".into(),
        r#"--settings {"autoMemoryEnabled":false}"#.into(),
    ] {
        assert!(log.contains(&part), "{part} in {log}");
    }
    assert!(log.contains("home-auth=0o600") && log.contains("home-auth-link=none"), "claude reads the person's own file, not a link: {log}");
    assert!(log.contains("home-auth-in-home=no") && std::fs::symlink_metadata(own.join(".credentials.json")).is_err(), "and the Rivet's folder has no sign-in of its own: {log}");
    assert_eq!(std::fs::read_to_string(&theirs).unwrap(), "sample-sign-in", "the person's sign-in is untouched");
    assert_eq!(mode(&own), 0o700);
    assert!(!log.contains("sample-sign-in"), "the fake never sees the value");
    let fake = self::fake("claude", "talk");
    let err = must_err(Engine::new(Protocol::Claude).program(&fake.program).start(None));
    assert_eq!(err.to_string(), "Claude needs a folder of its own for this Rivet, so it didn't start.");
    assert!(!log_of(&fake).contains("pid="), "nothing ran");
}

#[test]
fn grok_doesnt_start_when_it_cant_say_what_it_would_load() {
    let (engine, fake) = rig(Protocol::Grok, "inspect-fails");
    let err = must_err(engine.start(None));
    assert_eq!(err.to_string(), "Grok couldn't check what it would load for this Rivet, so it didn't start.");
    assert!(!log_of(&fake).contains("agent"), "no session started: {}", log_of(&fake));
}

#[test]
fn codex_and_grok_dont_start_without_a_home_of_their_own() {
    for protocol in [Protocol::Codex, Protocol::Grok] {
        let fake = fake(if protocol == Protocol::Grok { "grok" } else { "codex" }, "talk");
        let err = must_err(Engine::new(protocol).program(&fake.program).start(None));
        assert_eq!(err.to_string(), format!("{} needs a folder of its own for this Rivet, so it didn't start.", protocol.name()));
        assert!(!log_of(&fake).contains("pid="), "nothing ran");
    }
}

/// A temp directory removed on drop. The tests don't need a crate for that.
mod tempfile_guard {
    use std::path::{Path, PathBuf};

    pub struct Dir(PathBuf);

    impl Dir {
        pub fn new() -> Self {
            let path = std::env::temp_dir().join(format!("rivet-engine-{}-{}", std::process::id(), unique()));
            std::fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        pub fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn unique() -> u64 {
        use std::sync::atomic::{AtomicU64, Ordering};
        static N: AtomicU64 = AtomicU64::new(0);
        N.fetch_add(1, Ordering::Relaxed)
    }
}

/// Whether a process is still running: there, and not a zombie waiting to be reaped.
#[cfg(target_os = "linux")]
fn running(pid: &str) -> bool {
    std::fs::read_to_string(format!("/proc/{pid}/stat")).is_ok_and(|s| s.rsplit(')').next().and_then(|r| r.split_whitespace().next()) != Some("Z"))
}

/// The parent for `an_engine_dies_with_the_app_that_started_it`: starts the fake named in
/// RIVET_ENGINE_TEST_PARENT_OF and waits to be killed. Does nothing as an ordinary test.
#[test]
#[ignore]
fn parent_for_the_death_test() {
    let Some(program) = std::env::var_os("RIVET_ENGINE_TEST_PARENT_OF") else { return };
    let home = Path::new(&program).parent().unwrap().join("home");
    let mut session = Engine::new(Protocol::Claude).program(program).home(home).start(None).unwrap();
    let _ = session.send("hello", ReplyMode::Stream);
    std::thread::sleep(Duration::from_secs(60));
}

#[test]
#[cfg(target_os = "linux")]
fn an_engine_dies_with_the_app_that_started_it() {
    let fake = fake("claude", "hold");
    let mut parent =
        std::process::Command::new(std::env::current_exe().unwrap()).args(["--exact", "parent_for_the_death_test", "--ignored", "--test-threads", "1"]).env("RIVET_ENGINE_TEST_PARENT_OF", &fake.program).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn().unwrap();
    wait_for(&fake, "got-line");
    let log = log_of(&fake);
    let pid = log.lines().find_map(|l| l.strip_prefix("pid=")).unwrap().to_string();
    assert!(running(&pid), "the engine runs while its app does");
    parent.kill().unwrap();
    parent.wait().unwrap();
    let start = Instant::now();
    while running(&pid) {
        assert!(start.elapsed() < Duration::from_secs(5), "the engine {pid} outlived the app that started it");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn a_confined_engine_and_what_it_starts_cant_read_a_hidden_folder() {
    if rivet_engine::confinable().is_none() {
        eprintln!("Landlock isn't on here, so this can't be checked.");
        return;
    }
    let dir = tempfile_guard::Dir::new();
    let d = dir.path();
    let file = |p: &str| {
        let path = d.join(p);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "words").unwrap();
        path
    };
    // A computer's vaults, one hidden from AI; and a server's instances, where only the Rivet's own
    // folders and its memories are open.
    let diary = file("notes/Diary/today.md");
    let work = file("notes/Work/plan.md");
    let own = file("instances/a/riveting/rivets/nova/notes.txt");
    let vault = file("instances/a/notes/Private/secret.md");
    let other = file("instances/b/notes/Work/plan.md");
    let memory = file("instances/a/riveting/memory/rivets/nova.md");
    let paths: Vec<String> = [&diary, &work, &own, &vault, &other, &memory].iter().map(|p| p.display().to_string()).collect();
    // A folder on the way to a hidden one takes no new entries, so the fake's log is there first.
    std::fs::write(d.join("log"), "").unwrap();
    let py = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fake.py");
    let program = d.join("program");
    write_program(&program, &format!("#!/bin/sh\nexport RIVET_ENGINE_FAKE_LOG='{}'\nexport RIVET_ENGINE_FAKE_READ='{}'\nexec python3 '{}' claude read \"$@\"\n", d.join("log").display(), paths.join(":"), py.display()));
    let confine = rivet_engine::Confine { hide: vec![d.join("notes/Diary"), d.join("instances")], read: vec![d.join("instances/a/riveting/memory")], required: true, ..Default::default() };
    let engine = Engine::new(Protocol::Claude).program(&program).home(d.join("instances/a/riveting/engines/nova")).sign_in_from(d.join("instances/a/signins/claude")).work_dir(d.join("instances/a/riveting/rivets/nova")).confine(confine);
    let mut session = engine.start(None).unwrap();
    let reply = session.send("Read them", ReplyMode::Wait);
    let Ok(Reply::Done(turn)) = reply else { panic!("{:?} {}", reply.err(), std::fs::read_to_string(d.join("log")).unwrap_or_default()) };
    assert_eq!(turn.text, "dd rr rr dd dd rr", "hidden vault, open vault, own folder, another vault, another person's, memories");
    // The same files, from a process that isn't confined.
    assert!(paths.iter().all(|p| std::fs::read(p).is_ok()));
}

/// An OpenCode engine against the fake, with a model of the one service.
fn opencode(scenario: &str) -> (Engine, Fake) {
    let (engine, fake) = rig(Protocol::OpenCode, scenario);
    (engine.model("openrouter/z-ai/glm-5"), fake)
}

#[test]
fn opencode_answers_with_the_key_in_its_environment_and_nothing_of_the_persons() {
    let (engine, fake) = opencode("talk");
    let home = fake._dir.path().join("home/opencode");
    let work = fake._dir.path().join("work");
    std::fs::create_dir_all(&work).unwrap();
    let tools = Tools { name: "computer".into(), program: "/opt/riveting".into(), args: vec!["computer-mcp".into(), "ada".into()] };
    let mut session = engine.system("You are Nova, the lead.").work_dir(&work).tools(tools).start(Some(Token::new(SECRET))).unwrap();
    let Reply::Stream(mut stream) = session.send("Hi", ReplyMode::Stream).unwrap() else { panic!("a stream") };
    let mut seen = Vec::new();
    while let Some(event) = stream.next().unwrap() {
        seen.push(event);
    }
    assert_eq!(seen, [Event::Reasoning("Looking".into()), Event::Text("Hel".into()), Event::Text("lo".into()), Event::Done]);
    let Reply::Done(turn) = session.send("/review this", ReplyMode::Wait).unwrap() else { panic!("a whole reply") };
    assert_eq!(turn.text, "Again");
    drop(session);
    let log = log_of(&fake);
    assert!(log.contains("argv=acp\n"), "{log}");
    assert!(log.contains("env:OPENROUTER_API_KEY=set"), "the key is in its environment: {log}");
    for (var, folder) in [("XDG_CONFIG_HOME", "config"), ("XDG_DATA_HOME", "data"), ("XDG_CACHE_HOME", "cache"), ("XDG_STATE_HOME", "state")] {
        assert!(log.contains(&format!("env:{var}={}\n", home.join(folder).display())), "{var} is the Rivet's own: {log}");
        assert_eq!(mode(&home.join(folder)), 0o700);
    }
    for switch in ["OPENCODE_DB=:memory:", "OPENCODE_DISABLE_PROJECT_CONFIG=1", "OPENCODE_DISABLE_CLAUDE_CODE=1", "OPENCODE_DISABLE_CLAUDE_CODE_PROMPT=1", "OPENCODE_DISABLE_CLAUDE_CODE_SKILLS=1", "OPENCODE_DISABLE_FREE_MODELS=1", "OPENCODE_DISABLE_MODELS_FETCH=1", "OPENCODE_DISABLE_AUTOUPDATE=1"] {
        assert!(log.contains(&format!("env:{switch}\n")), "{switch}: {log}");
    }
    assert!(log.contains("settings-model=openrouter/z-ai/glm-5 agent=rivet"), "{log}");
    assert!(log.contains(&format!("session-cwd={}\n", work.display())), "{log}");
    assert!(
        log.contains("mcp=computer:/opt/riveting env=XDG_CONFIG_HOME=set,XDG_DATA_HOME=set,XDG_CACHE_HOME=set,XDG_STATE_HOME=set,OPENROUTER_API_KEY=blank,OPENAI_API_KEY=blank,OPENCODE_SERVER_PASSWORD=blank,OPENCODE_PASSWORD=blank"),
        "its tool server gets the person's folders back, no key and not the helper's password: {log}"
    );
    assert!(log.contains("prompt=Hi\n") && log.contains("prompt=<zw>/review this\n"), "a message is never one of opencode's commands: {log}");
    assert!(!log.contains("set model="), "the model its settings name is the one it starts on: {log}");
    let settings = home.join("config/opencode/opencode.json");
    assert_eq!(mode(&settings), 0o600);
    let settings: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(settings).unwrap()).unwrap();
    assert_eq!(settings["agents"]["rivet"]["system"], "You are Nova, the lead.");
    assert_eq!(settings["permissions"], serde_json::json!([{"action": "*", "resource": "*", "effect": "deny"}, {"action": "computer_*", "resource": "*", "effect": "allow"}]));
    assert_clean(&log);
    // The key is in no file the Rivet's folder holds.
    let mut stack = vec![fake._dir.path().join("home")];
    while let Some(dir) = stack.pop() {
        for e in std::fs::read_dir(&dir).unwrap().flatten() {
            if e.path().is_dir() {
                stack.push(e.path());
            } else {
                assert!(!std::fs::read(e.path()).unwrap().windows(SECRET.len()).any(|w| w == SECRET.as_bytes()), "the key is in {}", e.path().display());
            }
        }
    }
}

#[test]
fn opencode_asks_for_the_services_key_before_anything_starts() {
    if rivet_engine::SERVICES[0].key_in_env() {
        eprintln!("This computer's environment has an OpenRouter key, so the ask can't be checked.");
        return;
    }
    let (engine, fake) = opencode("talk");
    let Error::NeedsToken(ask) = must_err(engine.clone().start(None)) else { panic!("an ask") };
    assert_eq!((ask.id.as_str(), ask.engine.as_str(), ask.sentence.as_str()), ("login", "OpenCode", "OpenCode needs your OpenRouter key, and it stays out of the chat."));
    assert_eq!(log_of(&fake), "", "nothing ran");
    let (engine, fake) = rig(Protocol::OpenCode, "talk");
    assert!(matches!(must_err(engine.clone().start(Some(Token::new(SECRET)))), Error::Failed(why) if why == "OpenCode has no model picked. Turn one on in Preferences, under Providers."));
    assert!(matches!(must_err(engine.model("opencode/big-pickle").start(Some(Token::new(SECRET)))), Error::Failed(why) if why == "OpenCode can't reach the model opencode/big-pickle yet. Pick another in Preferences."));
    assert_eq!(log_of(&fake), "", "nothing ran");
}

#[test]
fn opencode_is_refused_whatever_the_caller_decides() {
    let (engine, fake) = opencode("permission");
    let mut session = engine.start(Some(Token::new(SECRET))).unwrap();
    let Error::NeedsDecision(ask) = must_err(session.send("Tidy up", ReplyMode::Wait)) else { panic!("a decision") };
    assert_eq!((ask.kind, ask.detail.as_str()), (DecisionKind::Command, "rm notes.txt"));
    session.decide(&ask.id, true).unwrap();
    let Reply::Done(turn) = session.proceed(ReplyMode::Wait).unwrap() else { panic!("a whole reply") };
    assert_eq!(turn.text, "not run");
    assert!(log_of(&fake).contains(r#""optionId": "reject""#), "{}", log_of(&fake));
}

#[test]
fn opencode_says_why_its_service_turned_a_message_away() {
    for (scenario, sentence) in [
        ("401", "OpenRouter didn't accept the key. Check it in Preferences, under Providers, then send the message again."),
        ("402", "OpenRouter says the account is out of credit. Add credit there, then send the message again."),
        ("429", "OpenRouter is turning requests away for now. Send the message again in a few minutes."),
        ("500", "OpenCode stopped. Send the message again."),
    ] {
        let (engine, _fake) = opencode(scenario);
        let mut session = engine.start(Some(Token::new(SECRET))).unwrap();
        assert!(matches!(must_err(session.send("Hi", ReplyMode::Wait)), Error::Failed(why) if why == sentence), "{scenario}");
        let Reply::Done(turn) = session.send("Hi again", ReplyMode::Wait).unwrap() else { panic!("a whole reply") };
        assert_eq!(turn.text, "Again", "the engine is still there for the next message");
    }
}

#[test]
fn opencode_takes_a_reasoning_level_and_says_when_it_lacks_the_model() {
    let (engine, fake) = opencode("talk");
    drop(engine.effort("high").start(Some(Token::new(SECRET))).unwrap());
    assert!(log_of(&fake).contains("set effort=high"), "{}", log_of(&fake));
    let (engine, fake) = opencode("talk");
    drop(engine.effort("max").start(Some(Token::new(SECRET))).unwrap());
    assert!(!log_of(&fake).contains("set effort"), "a level the model doesn't have is left out: {}", log_of(&fake));
    let (engine, _fake) = opencode("other-model");
    assert!(matches!(must_err(engine.start(Some(Token::new(SECRET)))), Error::Failed(why) if why == "OpenCode doesn't offer the model openrouter/z-ai/glm-5. Pick another in Preferences."));
}

#[test]
fn an_opencode_from_before_two_isnt_installed_and_says_its_version() {
    let (engine, _fake) = rig(Protocol::OpenCode, "talk");
    assert!(engine.installed());
    assert_eq!(engine.version().as_deref(), Some("2.4.4"));
    let (engine, _fake) = rig(Protocol::OpenCode, "old");
    assert!(!engine.installed());
    assert_eq!(engine.version().as_deref(), Some("1.19.6"));
    assert_eq!(Engine::opencode().program("/no/such/opencode").version(), None);
}
