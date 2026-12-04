//! rivet-computer-session: the screen inside a Rivet's computer, for its tool server.
//!
//! The tool server (rivet-computer's computer-mcp) runs on the person's desktop or the Rivet
//! Cloud server and reaches the computer only by running programs in it. For the screen tools
//! it runs this one: each command starts the session first when it isn't running (Softcore with
//! no screen and Rivet Shell, see [session]), then does one thing and prints one line of JSON.
//! A failure is one sentence on standard error and exit status 1. Clicks and keys go through
//! the compositor's virtual pointer and keyboard ([input]); windows, focus, starting apps and
//! pictures through Softcore's own socket.

mod browser;
mod cdp;
mod input;
mod keys;
mod session;
mod view;

use std::io::Read;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use session::{Session, ask, quote};

const HELP: &str = "rivet-computer-session: the screen inside a Rivet's computer

Each command starts the session first when it isn't running, and prints one line of JSON.

  start                       Start the session (Softcore with Rivet Shell, 1280x800)
  stop                        Stop it and everything in it
  status                      Whether it runs
  screen FILE                 Save a picture of the screen as a PNG
  windows                     The windows, with where each is on the screen
  focus ID                    Focus a window
  open PROGRAM [ARG]          Start a program in the session and wait for its window
  click X Y [--button left|right|middle] [--count N]
  hover X Y                   Move the pointer there
  scroll X Y [--down N] [--right N]   Mouse wheel steps; negative goes up or left
  drag X1 Y1 X2 Y2            Hold the left button from one place to another
  type                        Type the text on standard input
  key COMBO...                Press keys: ctrl+s, alt+Left, Return
  terminal [--timeout SECS]   Run the bash command on standard input in a Rivet Terminal window
                              and print what it printed, then a line of JSON
  view                        The live view, until standard input ends: frames of what changed
                              on standard output, a person's input as JSON lines on standard input
  browser VERB                The web browser, with or without the screen: open, read, click,
                              fill, back, tabs, switch_tab, close_tab, picture or download, with
                              what it takes as JSON on standard input; show [ADDRESS] puts it on
                              the screen; status and stop

Places are pixels of the screen picture. The session stops after 5 minutes unused
(serve --idle SECS sets it), and with the computer.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match run(&words) {
        Ok(Some(v)) => {
            println!("{v}");
            ExitCode::SUCCESS
        }
        Ok(None) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn number(word: Option<&&str>, what: &str) -> Result<i64, String> {
    word.and_then(|w| w.parse().ok()).ok_or_else(|| format!("{what} needs to be a whole number."))
}

fn flag(words: &[&str], name: &str) -> Option<String> {
    words.iter().position(|w| *w == name).and_then(|i| words.get(i + 1)).map(|w| w.to_string())
}

fn stdin() -> Result<String, String> {
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text).map_err(|e| e.to_string())?;
    Ok(text)
}

fn run(words: &[&str]) -> Result<Option<Value>, String> {
    let Some((command, rest)) = words.split_first() else { return Err(HELP.into()) };
    match *command {
        "help" | "-h" | "--help" => {
            println!("{HELP}");
            return Ok(None);
        }
        "serve" => {
            let idle = flag(rest, "--idle").and_then(|v| v.parse().ok()).unwrap_or(session::IDLE);
            session::serve(idle)?;
            return Ok(None);
        }
        "stop" => return Ok(Some(json!({"stopped": session::stop()}))),
        // The browser runs with or without the screen, so its commands don't start it.
        "browser" => return browser::command(rest),
        "status" => return Ok(Some(json!({"running": session::running().is_some(), "size": session::SIZE}))),
        _ => {}
    }
    let (s, started) = session::ensure(session::IDLE)?;
    if *command == "view" {
        view::view(&s, started)?;
        return Ok(None);
    }
    let mut out = match *command {
        "start" => json!({}),
        "screen" => {
            let file = rest.first().ok_or("screen needs a file to save the picture in.")?;
            let file = std::path::absolute(file).map_err(|e| e.to_string())?;
            if let Some(d) = file.parent() {
                std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
            }
            let _ = std::fs::remove_file(&file);
            ask(&s.softcore, &["pick-screenshot", "--now", &file.to_string_lossy()]).map_err(|e| format!("The picture couldn't be taken: {e}."))?;
            json!({"file": file, "bytes": std::fs::metadata(&file).map(|m| m.len()).unwrap_or(0)})
        }
        "windows" => json!({"windows": ask(&s.softcore, &["windows"])?}),
        "focus" => {
            let id = number(rest.first(), "focus's window")?;
            ask(&s.softcore, &["action", "focus-window", "--id", &id.to_string()]).map_err(|_| format!("There's no window {id}. List the windows to see which there are."))?;
            std::thread::sleep(Duration::from_millis(100));
            json!({"window": window(&s, id)})
        }
        "open" => {
            if rest.is_empty() {
                return Err("open needs a program.".into());
            }
            let found = if rest[0] == browser::PROGRAM {
                // The browser is started by its keeper, which the browser tools drive it through.
                // When it's open already its window is focused, with the address in a new tab.
                let before = windows(&s).into_iter().find(|w| w["app_id"] == browser::APP_ID);
                let line = ["rivet-computer-session", "browser", "show"].iter().chain(rest.get(1)).map(|w| quote(w)).collect::<Vec<_>>().join(" ");
                match before.as_ref().and_then(|w| w["id"].as_i64()) {
                    Some(id) => {
                        ask(&s.softcore, &["action", "spawn", &line]).map_err(|e| format!("It couldn't be started: {e}."))?;
                        let _ = ask(&s.softcore, &["action", "focus-window", "--id", &id.to_string()]);
                        std::thread::sleep(Duration::from_millis(400));
                        window(&s, id)
                    }
                    None => opened(&s, &line, Duration::from_secs(30))?,
                }
            } else {
                let line = rest.iter().map(|w| quote(w)).collect::<Vec<_>>().join(" ");
                opened(&s, &line, Duration::from_secs(20))?
            };
            json!({"window": found})
        }
        "click" | "hover" | "scroll" => {
            let mut i = input::Input::connect(&s.wayland)?;
            let at = i.on_screen(number(rest.first(), "x")?, number(rest.get(1), "y")?)?;
            match *command {
                "click" => i.click(at, &flag(rest, "--button").unwrap_or_else(|| "left".into()), flag(rest, "--count").and_then(|c| c.parse().ok()).unwrap_or(1))?,
                "hover" => i.hover(at)?,
                _ => {
                    let steps = |f: &str| flag(rest, f).and_then(|v| v.parse().ok()).unwrap_or(0);
                    i.scroll(at, steps("--down"), steps("--right"))?
                }
            }
            json!({})
        }
        "drag" => {
            let mut i = input::Input::connect(&s.wayland)?;
            let from = i.on_screen(number(rest.first(), "x1")?, number(rest.get(1), "y1")?)?;
            let to = i.on_screen(number(rest.get(2), "x2")?, number(rest.get(3), "y2")?)?;
            i.drag(from, to)?;
            json!({})
        }
        "type" => {
            let presses = keys::typed(&stdin()?)?;
            input::Input::connect(&s.wayland)?.keys(&presses)?;
            json!({"typed": presses.len()})
        }
        "key" => {
            let presses = keys::combos(&rest.join(" "))?;
            input::Input::connect(&s.wayland)?.keys(&presses)?;
            json!({})
        }
        "terminal" => {
            let timeout = flag(rest, "--timeout").and_then(|v| v.parse().ok()).unwrap_or(120u64);
            terminal(&s, &stdin()?, Duration::from_secs(timeout))?
        }
        other => return Err(format!("rivet-computer-session doesn't know {other}. Run it with --help.")),
    };
    session::touch();
    out["started"] = json!(started);
    out["size"] = json!(s.size);
    Ok(Some(out))
}

fn windows(s: &Session) -> Vec<Value> {
    ask(&s.softcore, &["windows"]).ok().and_then(|v| v.as_array().cloned()).unwrap_or_default()
}

fn window(s: &Session, id: i64) -> Value {
    windows(s).into_iter().find(|w| w["id"].as_i64() == Some(id)).unwrap_or(Value::Null)
}

/// Starts a command line in the session and waits for a window that wasn't there before.
fn opened(s: &Session, line: &str, limit: Duration) -> Result<Value, String> {
    let before: Vec<i64> = windows(s).iter().filter_map(|w| w["id"].as_i64()).collect();
    ask(&s.softcore, &["action", "spawn", line]).map_err(|e| format!("It couldn't be started: {e}."))?;
    let until = Instant::now() + limit;
    while Instant::now() < until {
        std::thread::sleep(Duration::from_millis(150));
        if let Some(w) = windows(s).into_iter().find(|w| w["id"].as_i64().is_some_and(|id| !before.contains(&id))) {
            // A moment more for it to settle into its place.
            std::thread::sleep(Duration::from_millis(300));
            return Ok(w["id"].as_i64().map(|id| window(s, id)).unwrap_or(w));
        }
    }
    Ok(Value::Null)
}

/// Runs a command in a Rivet Terminal window of its own, where anyone watching the screen sees
/// it, and waits for it. The window stays open with a shell afterwards. Prints what the command
/// printed; the JSON line comes after it.
fn terminal(s: &Session, command: &str, limit: Duration) -> Result<Value, String> {
    if command.trim().is_empty() {
        return Err("Say what command to run.".into());
    }
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from).unwrap_or_else(|| "/home/rivet".into());
    let dir = home.join(".cache/rivet-computer/terminal");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let n = format!("{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0));
    let (script, output, status, runner) = (dir.join(format!("{n}.sh")), dir.join(format!("{n}.out")), dir.join(format!("{n}.status")), dir.join(format!("{n}.run")));
    std::fs::write(&script, command).map_err(|e| e.to_string())?;
    let q = |p: &std::path::Path| quote(&p.to_string_lossy());
    let run = format!(
        "cd ~\nprintf '\\033[1m$ %s\\033[0m\\n' \"$(cat {script})\"\nbash {script} 2>&1 | tee {output}\necho \"${{PIPESTATUS[0]}}\" > {status}.new && mv {status}.new {status}\nrm -f {script} {runner}\nexec bash -l\n",
        script = q(&script),
        output = q(&output),
        status = q(&status),
        runner = q(&runner)
    );
    std::fs::write(&runner, run).map_err(|e| e.to_string())?;
    let window = opened(s, &format!("rivet-terminal --separate -e bash {}", q(&runner)), Duration::from_secs(20))?;
    let until = Instant::now() + limit;
    let code = loop {
        if let Ok(c) = std::fs::read_to_string(&status) {
            break c.trim().parse::<i32>().ok();
        }
        if Instant::now() > until {
            break None;
        }
        session::touch();
        std::thread::sleep(Duration::from_millis(200));
    };
    let printed = std::fs::read_to_string(&output).unwrap_or_default();
    print!("{}", tail(&printed, 24_000));
    if !printed.is_empty() && !printed.ends_with('\n') {
        println!();
    }
    let done = std::fs::metadata(&status).is_ok();
    if done {
        let _ = std::fs::remove_file(&output);
        let _ = std::fs::remove_file(&status);
    }
    Ok(json!({"window": window, "status": code, "done": done}))
}

fn tail(text: &str, limit: usize) -> &str {
    if text.len() <= limit {
        return text;
    }
    let mut start = text.len() - limit;
    while !text.is_char_boundary(start) {
        start += 1;
    }
    &text[start..]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_command_it_doesnt_know_and_bad_numbers_fail_in_words() {
        assert!(run(&[]).unwrap_err().starts_with("rivet-computer-session: the screen"));
        assert_eq!(number(Some(&"12"), "x"), Ok(12));
        assert_eq!(number(Some(&"1.5"), "x"), Err("x needs to be a whole number.".into()));
        assert_eq!(flag(&["1", "2", "--button", "right"], "--button").as_deref(), Some("right"));
        assert_eq!(tail("héllo", 4), "llo");
    }
}
