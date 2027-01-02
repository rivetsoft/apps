//! Rivet Terminal's tools through the built program, in a throwaway home: listed and called as
//! a controller does (`rivet_tools::client`). The terminals are the running window's, which the
//! tools ask over its socket, so a stand-in answers there as the window does.

use std::io::{Read, Write};
use std::os::unix::net::UnixListener;

use rivet_tools::check::{Home, call, reply, text};
use rivet_xdg::instance::Message;
use serde_json::json;

const TERMINAL: &str = env!("CARGO_BIN_EXE_rivet-terminal");

/// Answers on Rivet Terminal's socket in this home as its window does, and keeps what it was asked.
fn stand_in(home: &Home) -> std::sync::mpsc::Receiver<Message> {
    let run = home.path().join(".run");
    std::fs::create_dir_all(&run).unwrap();
    let listener = UnixListener::bind(run.join(rivet_xdg::instance::socket_path("rivet-terminal").file_name().unwrap())).unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for conn in listener.incoming() {
            let Ok(mut s) = conn else { continue };
            let mut bytes = Vec::new();
            let _ = s.read_to_end(&mut bytes);
            let asked = Message::decode(&bytes);
            let mut reply = Message::new();
            reply.push("answered", "1");
            match asked.get("ask") {
                Some("sessions") => {
                    reply.push("session", "4").push("window", "1").push("tab", "2").push("title", "hello-rivet").push("cwd", "/home/you/hello-rivet").push("running", "cargo").push("focused", "1");
                }
                Some("output") if asked.get("session") == Some("4") => {
                    reply.push("line", "$ cargo test").push("line", "").push("line", "test result: ok. 3 passed");
                }
                Some("output") => {
                    reply.push("missing", "1");
                }
                Some("run") => {
                    reply.push("session", "5");
                }
                _ => {}
            }
            let mut out = b"ok\n".to_vec();
            out.extend(reply.encode());
            let _ = s.write_all(&out);
            if tx.send(asked).is_err() {
                break;
            }
        }
    });
    rx
}

#[test]
fn a_controller_lists_and_calls_the_tools() {
    let home = Home::new("terminal");
    assert_eq!(home.list("terminal", TERMINAL), ["terminal_list_sessions", "terminal_read_output", "terminal_run_command"]);
    // With no Rivet Terminal open there is nothing to read, and nothing is started to find out.
    let none = home.call("terminal", TERMINAL, "list_sessions", json!({}), false);
    assert!(none["isError"] == true && text(&none).starts_with("Rivet Terminal isn't open"), "{none}");
    // A command can do anything the person can: a controller that can't ask is refused.
    assert_eq!(home.call("terminal", TERMINAL, "run_command", json!({ "command": "ls" }), false)["isError"], true);

    let asked = stand_in(&home);
    let open = home.call("terminal", TERMINAL, "list_sessions", json!({}), false);
    assert_eq!(open["structuredContent"]["sessions"], json!([{ "session": 4, "window": 1, "tab": 2, "title": "hello-rivet", "folder": "/home/you/hello-rivet", "running": "cargo", "focused": true }]), "{open}");
    assert_eq!(text(&open), "4: window 1, tab 2: hello-rivet in /home/you/hello-rivet, running cargo");
    let shown = home.call("terminal", TERMINAL, "read_output", json!({ "session": 4, "lines": 50 }), true);
    assert_eq!(text(&shown), "$ cargo test\n\ntest result: ok. 3 passed");
    let gone = home.call("terminal", TERMINAL, "read_output", json!({ "session": 9 }), true);
    assert!(gone["isError"] == true && text(&gone).starts_with("There's no terminal numbered 9"), "{gone}");
    // With the person's OK, the command goes to the window with its folder.
    let ran = home.call("terminal", TERMINAL, "run_command", json!({ "command": "cargo test", "folder": home.path() }), true);
    assert_eq!(ran["structuredContent"]["session"], 5, "{ran}");
    let run = asked.try_iter().find(|m| m.get("ask") == Some("run")).expect("the window was asked to run it");
    assert_eq!((run.get("run"), run.get("dir")), (Some("cargo test"), home.path().to_str()));
}

#[test]
fn reading_a_terminal_asks_first() {
    let home = Home::new("terminal-read");
    let _asked = stand_in(&home);
    let read = json!({ "session": 4 });
    // A controller that takes it for a plain read gets the question back, and none of the text.
    let no = home.call("terminal", TERMINAL, "read_output", read.clone(), false);
    assert!(no["isError"] == true && !no.to_string().contains("cargo test") && no["_meta"][rivet_tools::hub::ASK].is_string(), "{no}");
    // An AI app is asked, by the app alone and by `mcp --all`, and still told it only reads.
    for args in [&["mcp"][..], &["mcp", "--all"]] {
        let list = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" });
        let r = home.talk(TERMINAL, args, true, &[list, call(2, "terminal_read_output", read.clone()), reply(1, false), call(3, "terminal_read_output", read.clone()), reply(2, true)]);
        let tool = r[1]["result"]["tools"].as_array().unwrap().iter().find(|t| t["name"] == "terminal_read_output").unwrap();
        assert_eq!(tool["annotations"]["readOnlyHint"], true);
        assert!(r[2]["params"]["message"].as_str().unwrap().starts_with("Let an AI assistant read a terminal's output in Rivet Terminal?"), "{}", r[2]);
        assert_eq!(text(&r[3]["result"]), "The person said no, so nothing was read from Rivet Terminal.");
        assert!(text(&r[5]["result"]).starts_with("$ cargo test"), "{}", r[5]);
    }
    // With Ask before a change off, it reads without asking.
    home.file(".config/rivet-terminal/settings", "ai_tools_ask=false\n");
    assert!(text(&home.call("terminal", TERMINAL, "read_output", read, false)).starts_with("$ cargo test"));
}
