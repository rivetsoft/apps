//! The tool server an engine gets for a Rivet's computer: the Model Context Protocol, one JSON
//! message a line on standard input and output. Its three tools, `run`, `read_file` and
//! `write_file`, all run inside the Rivet's container. The engine is told to allow these and
//! nothing else, so the Rivet's tools never run on the desktop.
//!
//! A computer with the Rivet apps also has their tools. Each app's own tool server,
//! `PROGRAM mcp`, runs inside the computer: once after each wake to list its tools, which get
//! the app's name in front (`notes_search`), and once for each call, whose answer is passed back
//! as it is, a result or an error. An app with no tool server, or one that doesn't answer, is
//! left out. `screenshot` draws an app's window to a picture, which needs no screen.
//!
//! That image also has a screen: a headless desktop, Softcore with Rivet Shell, which the screen
//! tools ([SCREEN_TOOLS]) see and drive through `rivet-computer-session` inside the computer.
//! The first screen tool starts it, and it stops after a few minutes unused or when the computer
//! sleeps, so a Rivet that only uses the other tools never runs it. While a person has taken
//! over the screen ([Computer::take_over]), every tool answers that and does nothing: the screen
//! tools, and `run`, the apps' tools and the rest too, since each of them runs as the same user
//! as the screen and the browser, and could look at them.
//!
//! The image has a web browser too, Chromium, which the browser tools ([BROWSER_TOOLS]) drive
//! through the same program: a page read as text with its links, buttons and fields numbered,
//! and those numbers clicked and filled. It starts on the first browser tool, as a window on the
//! screen when the screen is running and with no window when it isn't, so the tools need no
//! screen. They wait with the other tools while a person has taken over.
//!
//! The person can block any of these tools ([crate::Settings::blocked]): a blocked tool isn't
//! listed, and a call to it is refused. Each time the tools are listed, the whole list is saved
//! ([Listed]), so the person's switches show without waking the computer.
//!
//! `send_file` ([SEND]) puts a file from the computer, or a fresh picture of its screen, into
//! the conversation the Rivet is answering. The tool server only copies the file out, through
//! the provider, into a folder of its own on this machine ([crate::Computer::sending_to]). The
//! program that runs the conversation empties that folder when the Rivet's turn starts and
//! attaches what is in it to the Rivet's line when the turn ends ([sent], [clear_sent]), so
//! which conversation it goes to is never something the Rivet says.
//!
//! The computer wakes on a tool call and sleeps after [IDLE] without one, and when the engine
//! closes the server. While a person watches its screen ([Computer::watching]) it's left awake.
//! Its home folder is measured while a call runs, after a call that can write, and now and then
//! while it's awake, and a computer over its disk limit is stopped ([Computer::stop_if_over]).

use std::io::{BufRead, Write};
use std::os::unix::fs::DirBuilderExt;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use rivet_tools::client::{self, Runner, Target};
use serde_json::{Value, json};

use crate::image::App;
use crate::{Computer, HOME, SHARED, last_line};

/// The server's name, which the engines put in front of its tools (`mcp__computer__run`).
pub const NAME: &str = "computer";
/// How long a computer stays awake with no tool call.
pub const IDLE: Duration = Duration::from_secs(10 * 60);
const LIMIT: u64 = 120;
const MAX_LIMIT: u64 = 1800;
/// How long an app may take to list its tools.
const FIND_LIMIT: u64 = 30;
/// How long an app may take to draw its window.
const SHOT_LIMIT: u64 = 60;
/// The largest picture `screenshot` passes back, in bytes.
const SHOT_MAX: u64 = 3 * 1024 * 1024;
/// Where a picture is drawn, from the home folder. Hidden, so it isn't among the Rivet's files.
const SHOT: &str = ".cache/rivet-computer/screenshot.png";
/// The apps that draw a file or folder they're given, instead of their sample data.
const OPENS: [&str; 3] = ["rivet-notes", "rivet-edit", "rivet-files"];
/// The tools that see and drive the screen, offered only by a computer that has one.
pub const SCREEN_TOOLS: [&str; 10] = ["screen", "list_windows", "focus_window", "open_app", "click", "type", "key", "scroll", "drag", "run_in_terminal"];
/// How long a screen tool may take, starting the screen included.
const SCREEN_LIMIT: u64 = 90;
/// Where the screen's picture is saved, from the home folder.
const SCREEN_SHOT: &str = ".cache/rivet-computer/screen.png";
/// The group the screen tools are listed in for the person's switches ([Listed::app]).
pub const SCREEN_APP: &str = "Screen";
/// The tool that sends a file from the computer into the conversation the Rivet is answering.
pub const SEND: &str = "send_file";
/// The most files a Rivet sends with one reply.
pub const SEND_FILES: usize = 10;
/// The biggest file a Rivet sends where nothing else says, in bytes: what a person can attach
/// to a message on a Burrow Bubble server whose owner set no size.
pub const SEND_MAX: u64 = 25_000_000;
/// What send_file's path is for a fresh picture of the screen.
const SEND_SCREEN: &str = "screen";
/// The name a sent picture of the screen gets.
const SEND_SCREEN_NAME: &str = "screen.png";
/// Where a file is copied inside the computer before it's copied out, from the home folder, so
/// a file anywhere in the computer leaves it the same way.
const SEND_STAGE: &str = ".cache/rivet-computer/send";
/// Checks the file send_file was given and copies it to [SEND_STAGE]: its path, the most bytes
/// it may be and the stage are its arguments. It prints `ok`, the size and the file's name on
/// three lines, or one word for why not.
const SEND_CHECK: &str = r#"p=$(realpath -e -- "$1" 2>/dev/null) || { echo missing; exit 0; }
[ -f "$p" ] || { echo other; exit 0; }
s=$(stat -c %s -- "$p") || exit 1
[ "$s" -le "$2" ] || { echo "big $s"; exit 0; }
rm -rf -- "$3" && mkdir -p -- "$3" && cp -- "$p" "$3/file" || exit 1
printf 'ok\n%s\n%s\n' "$s" "${p##*/}""#;
/// What every tool says while a person has the screen.
pub const TAKEN: &str = "The person has taken over your computer's screen. Wait until they hand it back before using any of your tools.";
/// How often the home folder is measured while a tool call runs, and while the computer is
/// awake with none.
pub const DISK_CHECK: Duration = Duration::from_secs(30);
/// The tools that drive the web browser, offered only by a computer that has one.
pub const BROWSER_TOOLS: [&str; 10] = ["browser_open", "browser_read", "browser_click", "browser_fill", "browser_back", "browser_tabs", "browser_switch_tab", "browser_close_tab", "browser_picture", "browser_download"];
/// The group the browser tools are listed in for the person's switches ([Listed::app]).
pub const BROWSER_APP: &str = "Web browser";
/// How long a browser tool may take, starting the browser and loading a page included.
const BROWSER_LIMIT: u64 = 120;

/// Answers the engine until it closes standard input, then puts the computer to sleep.
pub fn serve(computer: Computer, input: impl BufRead, mut output: impl Write) {
    let used = Arc::new(Mutex::new(Instant::now()));
    let closed = Arc::new(AtomicBool::new(false));
    let idle = {
        let (computer, used, closed) = (computer.clone(), used.clone(), closed.clone());
        std::thread::spawn(move || {
            let mut measured = Instant::now();
            while !closed.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_secs(2));
                let quiet = used.lock().map(|u| u.elapsed() > IDLE).unwrap_or(false);
                // A person watching its screen keeps it awake as a tool call does.
                if quiet && !computer.watched() && computer.state() == crate::State::Awake {
                    let _ = computer.sleep();
                }
                // Something left writing after the last call is stopped when it fills the home folder.
                if measured.elapsed() > DISK_CHECK {
                    measured = Instant::now();
                    computer.stop_if_over();
                }
            }
        })
    };
    for line in input.lines() {
        let Ok(line) = line else { break };
        let Ok(message) = serde_json::from_str::<Value>(&line) else { continue };
        if let Some(reply) = handle(&computer, &message, &used)
            && writeln!(output, "{reply}").and_then(|_| output.flush()).is_err()
        {
            break;
        }
    }
    closed.store(true, Ordering::Relaxed);
    let _ = idle.join();
    if !computer.watched() {
        let _ = computer.sleep();
    }
}

/// The reply to one message. None for a notification.
pub fn handle(computer: &Computer, message: &Value, used: &Mutex<Instant>) -> Option<Value> {
    let id = message.get("id")?.clone();
    let method = message.get("method").and_then(Value::as_str).unwrap_or("");
    let params = message.get("params").cloned().unwrap_or(Value::Null);
    let result = match method {
        "initialize" => {
            let version = params.get("protocolVersion").and_then(Value::as_str).unwrap_or("2025-06-18");
            json!({"protocolVersion": version, "capabilities": {"tools": {}}, "serverInfo": {"name": NAME, "version": env!("CARGO_PKG_VERSION")}, "instructions": about(computer)})
        }
        "ping" => json!({}),
        "tools/list" => json!({"tools": tools(computer)}),
        "tools/call" => {
            if let Ok(mut u) = used.lock() {
                *u = Instant::now();
            }
            let name = params.get("name").and_then(Value::as_str).unwrap_or("");
            if computer.settings.blocks(name) {
                return Some(json!({"jsonrpc": "2.0", "id": id, "result": reply(&blocked(name), true)}));
            }
            // Every tool runs as the user the screen and the browser run as, so none runs while
            // a person has the screen.
            if computer.taken_over() {
                return Some(json!({"jsonrpc": "2.0", "id": id, "result": reply(TAKEN, true)}));
            }
            let arguments = params.get("arguments").cloned().unwrap_or(json!({}));
            let (result, stopped) = watching_disk(computer, || match app_tool(computer, name) {
                Some((app, tool)) => pass(computer, &app, &tool, arguments),
                None => Ok(call(computer, &params)),
            });
            if let Ok(mut u) = used.lock() {
                *u = Instant::now();
            }
            let stopped = stopped || (writes(name) && computer.stop_if_over());
            match result {
                Ok(mut result) => {
                    if stopped && let Some(content) = result.get_mut("content").and_then(Value::as_array_mut) {
                        content.push(json!({"type": "text", "text": stopped_full(computer)}));
                    }
                    result
                }
                Err(error) => return Some(json!({"jsonrpc": "2.0", "id": id, "error": error})),
            }
        }
        _ => return Some(json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32601, "message": format!("There's no {method} here.")}})),
    };
    Some(json!({"jsonrpc": "2.0", "id": id, "result": result}))
}

/// What the Rivet is told about its computer.
fn about(computer: &Computer) -> String {
    let s = &computer.settings;
    let mut text = format!(
        "Your own computer: a Debian Linux container, where you are the user rivet, with your home folder at {HOME}. It keeps your files and what you install there. You aren't root and there's no sudo, so apt-get can't add system packages: install into your home folder instead, with pip install, npm install -g, or a program put in ~/.local/bin, which is on your path. "
    );
    let apps: Vec<String> = computer.apps().iter().map(|a| if a.name == a.program { a.program.to_string() } else { format!("{} ({})", a.program, a.name) }).collect();
    if !apps.is_empty() && computer.has_screen() {
        text.push_str(&format!(
            "It has these Rivet apps, by program: {}. Use them through their tools first, named after each app (notes_search), or from the command line, where --help says what each one does. It also has a screen: a desktop where the apps open in windows, which starts on your first screen tool and stops after 5 minutes unused. Use it for what the apps' tools can't do: screen shows it, list_windows says where each window is, open_app opens an app, and click, type, key, scroll and drag work in it, at places in pixels of the screen picture. run_in_terminal runs a command in a Rivet Terminal window on the screen, where a person watching sees it. The screenshot tool draws one app's window without the screen. ",
            apps.join(", ")
        ));
    } else if !apps.is_empty() {
        text.push_str(&format!(
            "It has these Rivet apps, by program: {}. It has no screen, so use them through their tools, named after each app (notes_search), or from the command line, where --help says what each one does. The screenshot tool draws an app's window to a picture. ",
            apps.join(", ")
        ));
    }
    if computer.has_browser() && s.blocks(BROWSER_TOOLS[0]) && BROWSER_TOOLS.iter().all(|t| s.blocks(t)) {
        text.push_str("It has a web browser, but the person turned your web browser tools off, so leave it alone. ");
    } else if computer.has_browser() {
        text.push_str("It has a web browser, Chromium. Use the browser tools for the web: browser_open opens a page and gives its text with a number on each link, button and field, browser_click and browser_fill use those numbers, and browser_download saves a file in your home folder. They work without the screen. While the screen is running the browser is a window on it, where a person watching sees the pages you open, and the screen tools work in that window for what the browser tools can't do. Sign in to a site only with an account the person gave you for it. The browser runs only inside its own sandbox: on a computer where that can't start, the browser tools say the browser can't run safely there, and then there is no browser to use, so tell the person. ");
    }
    text.push_str(match (s.network, s.host) {
        (false, _) if computer.has_browser() => "It has no network, so the browser opens only pages inside your computer. ",
        (false, _) => "It has no network. ",
        (true, false) => "It has the internet. ",
        (true, true) => "It has the internet, and programs running on the person's computer answer at host.containers.internal (host.docker.internal under Docker). ",
    });
    if let Some(shared) = &s.shared {
        text.push_str(&format!("The person shared a folder with you at {SHARED}, {}. ", if shared.writable { "which you can change" } else { "to read only" }));
    }
    if computer.outbox.is_some() && !s.blocks(SEND) {
        text.push_str(if sends_screen(computer) {
            "send_file puts a file from this computer, or a fresh picture of your screen, into the conversation you're answering, where it shows with your reply. "
        } else {
            "send_file puts a file from this computer into the conversation you're answering, where it shows with your reply. "
        });
    }
    text.push_str("Nothing else of the person's computer is here.");
    text
}

/// What a Rivet is told when it calls a tool the person blocked.
pub fn blocked(tool: &str) -> String {
    format!("The person blocked {tool} on your computer, so it can't be used. Ask them to allow it if a task needs it.")
}

/// The tools the Rivet gets: every tool the computer has, less the ones the person blocked. The
/// whole list is saved first, unless the apps' tools couldn't be found this time.
fn tools(computer: &Computer) -> Vec<Value> {
    let all = all_tools(computer);
    if let Some(path) = &computer.listed
        && (computer.apps().is_empty() || all.iter().any(|t| t.get("name").and_then(Value::as_str).is_some_and(|n| app_tool(computer, n).is_some())))
    {
        let list: Vec<Listed> = all.iter().filter_map(|t| listing(computer, t)).collect();
        if load_list(path).as_ref() != Some(&list) {
            let _ = save_list(path, &list);
        }
    }
    all.into_iter().filter(|t| !t.get("name").and_then(Value::as_str).is_some_and(|n| computer.settings.blocks(n))).collect()
}

fn all_tools(computer: &Computer) -> Vec<Value> {
    let mut tools = base_tools();
    if let Some((_, max)) = &computer.outbox {
        let (what, path) = match sends_screen(computer) {
            true => ("a picture or file", format!("A file in your computer, or {SEND_SCREEN} for a fresh picture of your screen. A relative path is from your home folder.")),
            false => ("a file", "A file in your computer. A relative path is from your home folder.".to_string()),
        };
        tools.push(json!({"name": SEND, "description": format!("Send {what} from your computer into the conversation you're answering. It shows there with your reply: a picture as a picture, anything else as a file to download. Up to {} each, {SEND_FILES} a reply.", size_words(*max)), "inputSchema": {"type": "object", "properties": {"path": {"type": "string", "description": path}}, "required": ["path"]}}));
    }
    let windows: Vec<&str> = computer.apps().iter().filter(|a| a.window).map(|a| a.program).collect();
    if windows.is_empty() {
        return tools;
    }
    tools.push(json!({"name": "screenshot", "description": format!("Draw a Rivetsoft app's window to a picture, as it looks with nothing else on the screen. Most apps draw their own sample data; {} draw what open names instead.", OPENS.join(", ")), "inputSchema": {"type": "object", "properties": {"program": {"type": "string", "enum": windows}, "open": {"type": "string", "description": "A file or folder in your computer for the app to open: a vault for rivet-notes, a file or folder for rivet-edit, a folder for rivet-files. A relative path is from your home folder."}}, "required": ["program"]}}));
    if computer.has_screen() {
        let mut opens = windows.clone();
        opens.extend(shown_browser(computer));
        tools.extend(screen_tools(&opens));
    }
    if computer.has_browser() {
        tools.extend(browser_tools());
    }
    tools.extend(app_tools(computer));
    tools
}

/// The browser's program, for open_app, unless the person turned every browser tool off.
fn shown_browser(computer: &Computer) -> Option<&'static str> {
    crate::image::browser().filter(|_| computer.has_browser() && !BROWSER_TOOLS.iter().all(|t| computer.settings.blocks(t))).map(|b| b.program)
}

/// The browser tools, in [BROWSER_TOOLS]' order.
fn browser_tools() -> Vec<Value> {
    let number = |what: &str| json!({"type": "integer", "description": what});
    vec![
        json!({"name": "browser_open", "description": "Open a web page in your browser and get its text: its title and address, then what it says, with a number after each link and on each button and field. The browser starts if it isn't running.", "inputSchema": {"type": "object", "properties": {"url": {"type": "string", "description": "An http or https address, or a file in your computer. A bare site name gets https."}, "new_tab": {"type": "boolean", "description": "Open it in a new tab and keep the current page; false unless set."}}, "required": ["url"]}}),
        json!({"name": "browser_read", "description": "Read the page in the current tab as text again, or the next part of a long page.", "inputSchema": {"type": "object", "properties": {"start": number("The character to read from, as the end of the last part said; 1 unless set.")}}}),
        json!({"name": "browser_click", "description": "Follow a link or press a button by its number on the page, and get the page it leads to.", "inputSchema": {"type": "object", "properties": {"number": number("The number from the page's text.")}, "required": ["number"]}}),
        json!({"name": "browser_fill", "description": "Put text in a field by its number on the page, replacing what it holds. For a choice, give the option to pick; for a checkbox, on or off.", "inputSchema": {"type": "object", "properties": {"number": number("The field's number from the page's text."), "text": {"type": "string"}, "submit": {"type": "boolean", "description": "Send the field's form afterwards, as Enter would, and get the page it leads to; false unless set."}}, "required": ["number", "text"]}}),
        json!({"name": "browser_back", "description": "Go back to the page before this one in the current tab.", "inputSchema": {"type": "object", "properties": {}}}),
        json!({"name": "browser_tabs", "description": "The tabs open in your browser: each one's number, title and address, and which is the current one.", "inputSchema": {"type": "object", "properties": {}}}),
        json!({"name": "browser_switch_tab", "description": "Make another tab the current one, by its number from browser_tabs, and get its page.", "inputSchema": {"type": "object", "properties": {"tab": number("The tab's number.")}, "required": ["tab"]}}),
        json!({"name": "browser_close_tab", "description": "Close a tab by its number from browser_tabs, which frees its memory. Closing the last one closes the browser.", "inputSchema": {"type": "object", "properties": {"tab": number("The tab's number.")}, "required": ["tab"]}}),
        json!({"name": "browser_picture", "description": "A picture of the page in the current tab, as the browser draws it.", "inputSchema": {"type": "object", "properties": {"whole_page": {"type": "boolean", "description": "The whole page from the top, up to 6000 pixels tall, instead of the part in view; false unless set."}}}}),
        json!({"name": "browser_download", "description": "Save what's at an address as a file in your home folder, signed in as your browser is. It goes in Downloads under its own name unless to says where.", "inputSchema": {"type": "object", "properties": {"url": {"type": "string"}, "to": {"type": "string", "description": "Where to save it, inside your home folder: a file, or a folder ending in /. Replaces a file that's there."}, "timeout_secs": {"type": "integer", "description": format!("Seconds to wait for it: {LIMIT} unless set, at most {MAX_LIMIT}.")}}, "required": ["url"]}}),
    ]
}

/// The screen tools, in [SCREEN_TOOLS]' order. `windows` are the programs open_app opens.
fn screen_tools(windows: &[&str]) -> Vec<Value> {
    let place = |what: &str| json!({"type": "integer", "description": format!("{what}, in pixels of the screen picture.")});
    let mut tools = vec![
        json!({"name": "screen", "description": "A picture of your screen, 1280×800: the desktop in your computer with the windows open on it. Places in it are what click, scroll and drag take.", "inputSchema": {"type": "object", "properties": {}}}),
        json!({"name": "list_windows", "description": "The windows on your screen: each one's number, title and app, which one is focused, and where it is in the screen picture.", "inputSchema": {"type": "object", "properties": {}}}),
        json!({"name": "focus_window", "description": "Focus a window by its number from list_windows, which brings it into view.", "inputSchema": {"type": "object", "properties": {"id": {"type": "integer"}}, "required": ["id"]}}),
        json!({"name": "open_app", "description": "Open an app in a window on your screen and say where the window is.", "inputSchema": {"type": "object", "properties": {"program": {"type": "string", "enum": windows}, "open": {"type": "string", "description": "A file or folder for it to open, such as a vault for rivet-notes, or an address for the web browser. A relative path is from your home folder."}}, "required": ["program"]}}),
        json!({"name": "click", "description": "Click at a place on your screen.", "inputSchema": {"type": "object", "properties": {"x": place("From the left"), "y": place("From the top"), "button": {"type": "string", "enum": ["left", "right", "middle"], "description": "left unless set."}, "count": {"type": "integer", "description": "2 for a double click, 3 for a triple; 1 unless set."}}, "required": ["x", "y"]}}),
        json!({"name": "type", "description": "Type text into the focused window, as if on a keyboard. Click a text field first.", "inputSchema": {"type": "object", "properties": {"text": {"type": "string"}}, "required": ["text"]}}),
        json!({"name": "key", "description": "Press keys in the focused window: combinations split by spaces, like ctrl+s, alt+Left, shift+Tab, Return or Escape.", "inputSchema": {"type": "object", "properties": {"keys": {"type": "string"}}, "required": ["keys"]}}),
        json!({"name": "scroll", "description": "Turn the mouse wheel at a place on your screen.", "inputSchema": {"type": "object", "properties": {"x": place("From the left"), "y": place("From the top"), "down": {"type": "integer", "description": "Steps down; negative goes up."}, "right": {"type": "integer", "description": "Steps right; negative goes left."}}, "required": ["x", "y"]}}),
        json!({"name": "drag", "description": "Hold the left button down at one place on your screen, move to another, and let go.", "inputSchema": {"type": "object", "properties": {"from_x": place("Where it starts, from the left"), "from_y": place("Where it starts, from the top"), "to_x": place("Where it ends, from the left"), "to_y": place("Where it ends, from the top")}, "required": ["from_x", "from_y", "to_x", "to_y"]}}),
    ];
    if windows.contains(&"rivet-terminal") {
        tools.push(json!({"name": "run_in_terminal", "description": "Run a bash command in a new Rivet Terminal window on your screen, where a person watching sees it, and get what it printed and its exit status. The window stays open afterwards.", "inputSchema": {"type": "object", "properties": {"command": {"type": "string"}, "timeout_secs": {"type": "integer", "description": format!("Seconds to wait for it: {LIMIT} unless set, at most {MAX_LIMIT}. It keeps running in the window after that.")}}, "required": ["command"]}}));
    }
    tools
}

/// One of a computer's tools as the person's switches show it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    /// The app it belongs to (`Rivet Notes`), [SCREEN_APP] for a screen tool, or empty for the
    /// computer's own tools.
    pub app: String,
    /// Its name as the engine sees it, and as [crate::Settings::blocked] holds it.
    pub name: String,
    /// The first sentence of its description.
    pub about: String,
}

/// The longest description a [Listed] keeps, in characters.
const ABOUT_MAX: usize = 160;

fn listing(computer: &Computer, tool: &Value) -> Option<Listed> {
    let name = tool.get("name")?.as_str()?.to_string();
    let app = match app_tool(computer, &name) {
        Some((a, _)) => a.name.to_string(),
        None if SCREEN_TOOLS.contains(&name.as_str()) => SCREEN_APP.to_string(),
        None if BROWSER_TOOLS.contains(&name.as_str()) => BROWSER_APP.to_string(),
        None => String::new(),
    };
    let about = tool.get("description").and_then(Value::as_str).unwrap_or("");
    let about = about.strip_prefix(&format!("{app}: ")).unwrap_or(about);
    let first = about.split_inclusive(". ").next().unwrap_or("").lines().next().unwrap_or("").trim();
    Some(Listed { app, name, about: first.chars().take(ABOUT_MAX).collect() })
}

/// The tools a computer listed the last time it was asked, or None when it never was. A line
/// is the app, the name and the description, split by tabs.
pub fn load_list(path: &Path) -> Option<Vec<Listed>> {
    let text = std::fs::read_to_string(path).ok()?;
    let list = text.lines().filter(|l| !l.starts_with('#')).filter_map(|l| {
        let mut p = l.splitn(3, '\t');
        let (app, name, about) = (p.next()?, p.next()?, p.next().unwrap_or(""));
        crate::tool_name(name).then(|| Listed { app: app.to_string(), name: name.to_string(), about: about.to_string() })
    });
    Some(list.collect())
}

/// What follows a Rivet's id in the name of the file that keeps its computer's apps' tools whole,
/// schemas included, so listing them again needs no computer awake.
pub const KEPT: &str = ".json";

/// Saves the list for [load_list], replacing the file whole.
pub fn save_list(path: &Path, list: &[Listed]) -> Result<(), String> {
    let clean = |s: &str| s.replace(['\t', '\n', '\r'], " ");
    let mut text = String::from("# The tools this Rivet's computer listed last: app, name and description.\n");
    for t in list {
        text.push_str(&format!("{}\t{}\t{}\n", clean(&t.app), t.name, clean(&t.about)));
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, text).and_then(|_| std::fs::rename(&tmp, path)).map_err(|e| e.to_string())
}

fn base_tools() -> Vec<Value> {
    vec![
        json!({"name": "run", "description": "Run a bash command in your computer, in your home folder, and get what it printed and its exit status. It runs as a plain user, so install programs into your home folder (pip install, npm install -g, ~/.local/bin), not with apt-get or sudo.", "inputSchema": {"type": "object", "properties": {"command": {"type": "string"}, "timeout_secs": {"type": "integer", "description": format!("Seconds before it's stopped: {LIMIT} unless set, at most {MAX_LIMIT}.")}}, "required": ["command"]}}),
        json!({"name": "read_file", "description": "Read a text file in your computer. A relative path is from your home folder.", "inputSchema": {"type": "object", "properties": {"path": {"type": "string"}}, "required": ["path"]}}),
        json!({"name": "write_file", "description": "Write a text file in your computer, making its folders. A relative path is from your home folder. Replaces the file if it's there.", "inputSchema": {"type": "object", "properties": {"path": {"type": "string"}, "content": {"type": "string"}}, "required": ["path", "content"]}}),
    ]
}

fn call(computer: &Computer, params: &Value) -> Value {
    let args = params.get("arguments").cloned().unwrap_or(Value::Null);
    let text = |k: &str| args.get(k).and_then(Value::as_str);
    let ran = match params.get("name").and_then(Value::as_str).unwrap_or("") {
        "run" => match text("command") {
            Some(c) => computer.run(c, Duration::from_secs(args.get("timeout_secs").and_then(Value::as_u64).unwrap_or(LIMIT).clamp(1, MAX_LIMIT))),
            None => return reply("run needs a command.", true),
        },
        "read_file" => match text("path") {
            Some(p) => computer.read_file(p, Duration::from_secs(LIMIT)),
            None => return reply("read_file needs a path.", true),
        },
        "write_file" => match (text("path"), text("content")) {
            (Some(p), Some(c)) => {
                // Woken first, since an asleep computer isn't measured.
                if let Err(e) = computer.woken() {
                    return reply(&e, true);
                }
                if computer.over_disk().is_some() {
                    return reply(&full(computer), true);
                }
                computer.write_file(p, c.as_bytes(), Duration::from_secs(LIMIT))
            }
            _ => return reply("write_file needs a path and its content.", true),
        },
        SEND if computer.outbox.is_some() => return send(computer, &args),
        "screenshot" if !computer.apps().is_empty() => return screenshot(computer, &args),
        name if SCREEN_TOOLS.contains(&name) && computer.has_screen() => return on_screen(computer, name, &args),
        name if BROWSER_TOOLS.contains(&name) && computer.has_browser() => return on_browser(computer, name, &args),
        other => return reply(&format!("There's no tool called {other} here."), true),
    };
    let ran = match ran {
        Ok(r) => r,
        Err(e) => return reply(&e, true),
    };
    let mut out = ran.output;
    match ran.code {
        Some(0) => {}
        Some(n) => out.push_str(&format!("\n[exit status {n}]")),
        None if out.ends_with(crate::PRINTED_TOO_MUCH) => {}
        None => out.push_str("\n[stopped: it took too long]"),
    }
    reply(out.trim_start_matches('\n'), ran.code != Some(0))
}

/// The front of an app's tools' names: `notes` for rivet-notes.
pub(crate) fn prefix(app: &App) -> &'static str {
    app.dir.strip_prefix("rivet-").unwrap_or(app.dir)
}

/// The apps whose tools a Rivet is given: the ones with a window and tools (`tools = true` in
/// their metadata, [rivet_tools::known]). rivet-tui installs and removes
/// apps, which would take a computer away from its image's version, and its tools would ride
/// along on every turn; a Rivet that needs it has run.
fn tooled(computer: &Computer) -> Vec<App> {
    computer.apps().into_iter().filter(|a| a.window && rivet_tools::known::by_program(a.program).is_some()).collect()
}

/// The app a tool's name is for, and the app's own name for the tool.
fn app_tool(computer: &Computer, name: &str) -> Option<(App, String)> {
    tooled(computer).into_iter().find_map(|a| {
        let tool = name.strip_prefix(prefix(&a))?.strip_prefix('_')?.to_string();
        (!tool.is_empty()).then_some((a, tool))
    })
}

/// How this server names itself to the apps' tool servers.
const CLIENT: client::Client = client::Client { name: NAME, version: env!("CARGO_PKG_VERSION") };

/// The app as a controller names it ([rivet_tools::client]).
fn target(app: &App) -> Target<'static> {
    Target { id: prefix(app), program: app.program, name: app.name }
}

/// Runs an app's tool server inside the computer, through its provider.
fn runner<'a>(computer: &'a Computer, id: &'a str) -> impl Runner + 'a {
    move |argv: &[&str], input: &[u8], env: &[(String, String)], limit: Duration| computer.provider().exec(id, argv, Some(input), env, limit).map(|r| client::Ran { code: r.code, output: r.output })
}

/// The tools the computer's Rivet apps offer, found once after each wake and kept. Waking it
/// to find them is the first thing a computer with the Rivet apps does.
fn app_tools(computer: &Computer) -> Vec<Value> {
    let apps = tooled(computer);
    if apps.is_empty() {
        return Vec::new();
    }
    if let Some(found) = computer.app_tools.lock().ok().and_then(|t| t.clone()) {
        return found;
    }
    // The apps' tools are the image's, so what a computer on this image said once is still
    // true: listing them again wakes nothing.
    if let Some(kept) = kept_tools(computer) {
        return kept;
    }
    let Ok(id) = computer.woken() else { return Vec::new() };
    let found: Vec<Value> = std::thread::scope(|s| {
        let asked: Vec<_> = apps.iter().map(|a| s.spawn(|| listed(computer, &id, a).unwrap_or_default())).collect();
        asked.into_iter().flat_map(|h| h.join().unwrap_or_default()).collect()
    });
    if let Ok(mut t) = computer.app_tools.lock() {
        *t = Some(found.clone());
    }
    if let Some(path) = computer.listed.as_deref().map(kept_path)
        && !found.is_empty()
    {
        let tmp = path.with_extension("json.tmp");
        let text = json!({"image": image_key(computer), "tools": found}).to_string();
        let _ = path.parent().map(std::fs::create_dir_all);
        let _ = std::fs::write(&tmp, text).and_then(|_| std::fs::rename(&tmp, &path));
    }
    found
}

/// Whether listing this computer's tools needs it awake: true only for a computer with the
/// Rivet apps whose tools were never found on this image. The program running the computer
/// asks before it gives a listing a turn at one.
pub fn listing_wakes(computer: &Computer) -> bool {
    !tooled(computer).is_empty() && computer.app_tools.lock().ok().and_then(|t| t.clone()).is_none() && kept_tools(computer).is_none()
}

/// What names the image the apps' tools were found on: the list's version and the image.
fn image_key(computer: &Computer) -> String {
    format!("{} {:?}", crate::image::VERSION, computer.image)
}

/// Where the apps' tools are kept whole, beside the list for the switches ([save_list]).
fn kept_path(listed: &Path) -> std::path::PathBuf {
    std::path::PathBuf::from(format!("{}{KEPT}", listed.display()))
}

/// The apps' tools as they were found on this image, or None when they never were.
fn kept_tools(computer: &Computer) -> Option<Vec<Value>> {
    let kept: Value = serde_json::from_str(&std::fs::read_to_string(kept_path(computer.listed.as_deref()?)).ok()?).ok()?;
    (kept.get("image")?.as_str()? == image_key(computer)).then(|| kept.get("tools")?.as_array().cloned())?
}

/// An app's tools, named for it, or None when it has no tool server or it didn't answer.
fn listed(computer: &Computer, id: &str, app: &App) -> Option<Vec<Value>> {
    client::list(&runner(computer, id), &target(app), CLIENT, Duration::from_secs(FIND_LIMIT))
}

/// Runs a call at the app's tool server in the computer. Its result comes back as Ok and its
/// error as Err, for the engine to get as they are; a call that never reached it is a result
/// that says why. The computer is the Rivet's own, and the person's switches for it (which
/// tools it may use) are already applied, so the app is told not to ask again.
fn pass(computer: &Computer, app: &App, tool: &str, arguments: Value) -> Result<Value, Value> {
    let id = match computer.woken() {
        Ok(id) => id,
        Err(e) => return Ok(reply(&e, true)),
    };
    client::call(&runner(computer, &id), &target(app), tool, arguments, true, CLIENT, Duration::from_secs(LIMIT))
}

/// Draws an app's window in the computer and passes the picture back.
fn screenshot(computer: &Computer, args: &Value) -> Value {
    let apps = computer.apps();
    let windows: Vec<&str> = apps.iter().filter(|a| a.window).map(|a| a.program).collect();
    let Some(program) = args.get("program").and_then(Value::as_str) else {
        return reply(&format!("screenshot needs a program: {}.", windows.join(", ")), true);
    };
    let Some(app) = apps.iter().find(|a| a.program == program && a.window) else {
        return reply(&format!("There's no app with a window called {program} here. Pick one of {}.", windows.join(", ")), true);
    };
    let open = args.get("open").and_then(Value::as_str).map(str::trim).filter(|o| !o.is_empty());
    if let Some(open) = open {
        if !OPENS.contains(&program) {
            return reply(&format!("{} draws its sample data and opens nothing for a picture. Leave out open, or pick one of {}.", app.name, OPENS.join(", ")), true);
        }
        if open.starts_with('-') {
            return reply("open is a file or folder, not an option. Put ./ in front of a name that starts with -.", true);
        }
    }
    let id = match computer.woken() {
        Ok(id) => id,
        Err(e) => return reply(&e, true),
    };
    let mut argv = vec!["sh", "-c", r#"f=$1; shift; mkdir -p "$(dirname "$f")" && rm -f "$f" && "$@" && stat -c %s "$f""#, "sh", SHOT, app.program];
    argv.extend(open);
    argv.extend(["--screenshot", SHOT]);
    let ran = match computer.provider().exec(&id, &argv, None, &[], Duration::from_secs(SHOT_LIMIT)) {
        Ok(ran) => ran,
        Err(e) => return reply(&e, true),
    };
    if ran.code.is_none() {
        return reply(&format!("{} took longer than {SHOT_LIMIT} seconds to draw, so it was stopped.", app.name), true);
    }
    let size: Option<u64> = last_line(&ran.output).parse().ok();
    let Some(size) = size.filter(|_| ran.code == Some(0)) else {
        return reply(&format!("{} couldn't draw its window. It printed: {}", app.name, last_line(&ran.output)), true);
    };
    let (png, w, h) = match picture(computer, &id, SHOT, size) {
        Ok(Some(p)) => p,
        Ok(None) => return reply(&format!("{} didn't draw a PNG picture.", app.name), true),
        Err(e) => return reply(&e, true),
    };
    let what = match open {
        Some(open) => format!("with {open} open"),
        None => "with its sample data".to_string(),
    };
    json!({"content": [{"type": "image", "data": base64(&png), "mimeType": "image/png"}, {"type": "text", "text": format!("The {} window, {w}×{h}, {what}.", app.name)}], "isError": false})
}

/// Copies a PNG of `size` bytes out of the computer, from `file` under the home folder, with its
/// width and height. None when it isn't a PNG; Err in words when it's too big or can't be copied.
fn picture(computer: &Computer, id: &str, file: &str, size: u64) -> Result<Option<(Vec<u8>, u32, u32)>, String> {
    if size > SHOT_MAX {
        return Err(format!("The picture is {} KB, over the {} KB a screenshot can be.", size / 1024, SHOT_MAX / 1024));
    }
    static SHOTS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!("rivet-computer-shots-{}", std::process::id()));
    std::fs::DirBuilder::new().recursive(true).mode(0o700).create(&dir).map_err(|e| format!("The picture couldn't be copied out of your computer: {e}"))?;
    let out = dir.join(format!("{}.png", SHOTS.fetch_add(1, Ordering::Relaxed)));
    let copied = computer.provider().copy_out(id, file, &out).and_then(|_| copied_picture(&out));
    let _ = std::fs::remove_file(&out);
    let png = copied.map_err(|e| format!("The picture couldn't be copied out of your computer: {e}"))?;
    Ok(png.and_then(|png| png_size(&png).map(|(w, h)| (png, w, h))))
}

/// The bytes of a picture copied out to `out`, read only when it came out as a plain file
/// within the size a screenshot can be; None otherwise. A symbolic link is never followed.
fn copied_picture(out: &Path) -> Result<Option<Vec<u8>>, String> {
    let meta = std::fs::symlink_metadata(out).map_err(|e| e.to_string())?;
    if !meta.is_file() || meta.len() > SHOT_MAX {
        return Ok(None);
    }
    let png = std::fs::read(out).map_err(|e| e.to_string())?;
    Ok((png.len() as u64 <= SHOT_MAX).then_some(png))
}

/// Whether send_file can send a picture of the screen: there is one, and the person didn't
/// block the tool that shows it.
fn sends_screen(computer: &Computer) -> bool {
    computer.has_screen() && !computer.settings.blocks("screen")
}

/// "240 KB".
fn size_words(bytes: u64) -> String {
    match bytes {
        b if b < 1000 => format!("{b} bytes"),
        b if b < 1_000_000 => format!("{} KB", b.div_ceil(1000)),
        b if b % 1_000_000 == 0 => format!("{} MB", b / 1_000_000),
        b => format!("{:.1} MB", b as f64 / 1_000_000.0),
    }
}

/// The files a Rivet sent that wait in `outbox`, in the order it sent them. Each is in a
/// numbered folder of its own, under the name it had in the computer.
pub fn sent(outbox: &Path) -> Vec<std::path::PathBuf> {
    let mut found: Vec<(u32, std::path::PathBuf)> = std::fs::read_dir(outbox)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let n: u32 = e.file_name().to_str()?.parse().ok()?;
            let file = std::fs::read_dir(e.path()).ok()?.flatten().next()?.path();
            std::fs::symlink_metadata(&file).ok()?.is_file().then_some((n, file))
        })
        .collect();
    found.sort();
    found.into_iter().map(|(_, f)| f).collect()
}

/// Empties `outbox`: when a Rivet's turn starts, so nothing left from a turn that was stopped
/// goes with another, and once what was sent has been taken.
pub fn clear_sent(outbox: &Path) {
    let _ = std::fs::remove_dir_all(outbox);
}

/// A name a sent file is kept under on this machine: the one it had, without control
/// characters, cut to 120, or "file".
fn sent_name(name: &str) -> String {
    let name: String = name.rsplit('/').next().unwrap_or_default().trim().chars().filter(|c| !c.is_control()).take(120).collect();
    if name.is_empty() || name == "." || name == ".." { "file".into() } else { name }
}

/// Copies a file out of the computer into its outbox, for the conversation the Rivet is
/// answering. The path is only ever looked up inside the computer.
fn send(computer: &Computer, args: &Value) -> Value {
    let Some((outbox, max)) = &computer.outbox else { return reply(&format!("There's no tool called {SEND} here."), true) };
    let screen = sends_screen(computer);
    let Some(path) = args.get("path").and_then(Value::as_str).map(str::trim).filter(|p| !p.is_empty()) else {
        return reply(if screen { "send_file needs a path: a file in your computer, or screen for a picture of your screen." } else { "send_file needs a path: a file in your computer." }, true);
    };
    let result = (|| -> Result<String, String> {
        let waiting = sent(outbox).len();
        if waiting >= SEND_FILES {
            return Err(format!("A reply carries {SEND_FILES} files at most, and this one has them. Send the rest with your next reply."));
        }
        let (file, name, size) = if path == SEND_SCREEN && !computer.has_screen() {
            return Err("Your computer has no screen to take a picture of. Send a file by its path.".into());
        } else if path == SEND_SCREEN && !screen {
            return Err(blocked("screen"));
        } else if path == SEND_SCREEN {
            let (a, _) = on_session(computer, &["screen", SCREEN_SHOT], None, SCREEN_LIMIT)?;
            (SCREEN_SHOT.to_string(), SEND_SCREEN_NAME.to_string(), a["bytes"].as_u64().unwrap_or(0))
        } else {
            let id = computer.woken()?;
            let ran = computer.provider().exec(&id, &["sh", "-c", SEND_CHECK, "sh", path, &max.to_string(), SEND_STAGE], None, &[], Duration::from_secs(LIMIT))?;
            let lines: Vec<&str> = ran.output.lines().collect();
            match lines.as_slice() {
                _ if ran.code.is_none() => return Err(format!("Copying {path} took longer than {LIMIT} seconds, so it was stopped.")),
                [.., "ok", size, name] if ran.code == Some(0) => (format!("{SEND_STAGE}/file"), sent_name(name), size.parse().unwrap_or(0)),
                [.., "missing"] => return Err(format!("There's no file at {path} in your computer. A relative path is from your home folder.")),
                [.., "other"] => return Err(format!("{path} isn't a file. send_file sends one file at a time, so pack a folder into an archive first.")),
                [.., big] if big.starts_with("big ") => return Err(too_big(path, big[4..].parse().unwrap_or(0), *max)),
                _ => return Err(format!("{path} couldn't be read in your computer: {}", last_line(&ran.output))),
            }
        };
        if size > *max {
            return Err(too_big(&name, size, *max));
        }
        let id = computer.woken()?;
        let cant = |e: String| format!("{name} couldn't be copied out of your computer: {e}");
        std::fs::DirBuilder::new().recursive(true).mode(0o700).create(outbox).map_err(|e| cant(e.to_string()))?;
        static SENDS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let new = outbox.join(format!(".new-{}-{}", std::process::id(), SENDS.fetch_add(1, Ordering::Relaxed)));
        let _ = std::fs::remove_dir_all(&new);
        std::fs::create_dir(&new).map_err(|e| cant(e.to_string()))?;
        // What came out is checked again here: a plain file, within the size, whatever the
        // computer said about it.
        let copied = computer.provider().copy_out(&id, &file, &new.join("file")).and_then(|_| std::fs::symlink_metadata(new.join("file")).map_err(|e| e.to_string()));
        if file != SCREEN_SHOT {
            let _ = computer.provider().exec(&id, &["rm", "-rf", "--", SEND_STAGE], None, &[], Duration::from_secs(30));
        }
        let kept = match copied {
            Ok(meta) if !meta.is_file() => Err(cant("it isn't a file.".into())),
            Ok(meta) if meta.len() > *max => Err(too_big(&name, meta.len(), *max)),
            Ok(meta) => std::fs::rename(new.join("file"), new.join(&name)).map(|_| meta.len()).map_err(|e| cant(e.to_string())),
            Err(e) => Err(cant(e)),
        };
        // Its place among the files sent is the first number free.
        let placed = kept.and_then(|size| (waiting + 1..=SEND_FILES).find(|n| std::fs::rename(&new, outbox.join(format!("{n:02}"))).is_ok()).map(|n| (n, size)).ok_or_else(|| cant("its place was taken. Try again.".into())));
        let (n, size) = placed.inspect_err(|_| {
            let _ = std::fs::remove_dir_all(&new);
        })?;
        let what = if file == SCREEN_SHOT { format!("a picture of your screen, {name}") } else { name };
        let left = match SEND_FILES - n {
            0 => "It's the last this reply can carry.".to_string(),
            1 => "1 more can go with this reply.".to_string(),
            left => format!("{left} more can go with this reply."),
        };
        Ok(format!("Sent {what} ({}). It shows in the conversation with your reply, so say what it is in a few words. {left}", size_words(size)))
    })();
    match result {
        Ok(text) => reply(&text, false),
        Err(e) => reply(&e, true),
    }
}

fn too_big(name: &str, size: u64, max: u64) -> String {
    format!("{name} is {}, over the {} a file sent into a conversation can be.", size_words(size), size_words(max))
}

/// Runs `rivet-computer-session` in the computer, which starts the screen first when it isn't
/// running. Gives back the line of JSON it ends with, and what it printed before. Err is a
/// sentence for the Rivet, and so is the answer while a person has taken over the screen, when
/// nothing is run.
fn on_session(computer: &Computer, args: &[&str], input: Option<&[u8]>, limit: u64) -> Result<(Value, String), String> {
    if computer.taken_over() {
        return Err(TAKEN.into());
    }
    let id = computer.woken()?;
    let mut argv = vec![crate::image::SESSION_PROGRAM];
    argv.extend(args);
    let ran = computer.provider().exec(&id, &argv, input, &[], Duration::from_secs(limit))?;
    if ran.code.is_none() {
        return Err(format!("Your screen took longer than {limit} seconds to answer, so it was stopped. Try again; if it happens again, use your other tools."));
    }
    let line = last_line(&ran.output);
    if ran.code != Some(0) {
        return Err(line);
    }
    let answer: Value = serde_json::from_str(&line).map_err(|_| format!("Your screen gave an answer that couldn't be read: {line}"))?;
    let before = ran.output.trim_end().strip_suffix(line.as_str()).unwrap_or("").to_string();
    Ok((answer, before))
}

/// Where a window is, in words.
fn place(w: &Value) -> String {
    let o = &w["on_screen"];
    match (o["x"].as_i64(), o["y"].as_i64(), o["width"].as_i64(), o["height"].as_i64()) {
        (Some(x), Some(y), Some(wd), Some(h)) => format!("at x {x}, y {y}, {wd}×{h}"),
        _ => "not on the screen now".to_string(),
    }
}

/// One window, in words: "Window 3, Rivet Notes (rivet-notes), focused, at x 15, y 63, 616×656".
fn window_words(w: &Value) -> String {
    let title = w["title"].as_str().filter(|t| !t.is_empty()).unwrap_or("untitled");
    let app = w["app_id"].as_str().filter(|a| !a.is_empty()).map(|a| format!(" ({a})")).unwrap_or_default();
    let focused = if w["is_focused"].as_bool() == Some(true) { ", focused" } else { "" };
    format!("Window {}, {title}{app}{focused}, {}", w["id"], place(w))
}

/// A window as the Rivet gets it in structured form.
fn window_fields(w: &Value) -> Value {
    json!({"id": w["id"], "title": w["title"], "app": w["app_id"], "focused": w["is_focused"], "on_screen": w["on_screen"].as_object().map(|o| json!({"x": o.get("x"), "y": o.get("y"), "width": o.get("width"), "height": o.get("height")}))})
}

/// A screen tool's call.
fn on_screen(computer: &Computer, name: &str, args: &Value) -> Value {
    let int = |k: &str| args.get(k).and_then(Value::as_i64);
    let mut windows: Vec<&str> = crate::image::apps().iter().filter(|a| a.window).map(|a| a.program).collect();
    windows.extend(shown_browser(computer));
    let need = |keys: &[&str]| -> Result<Vec<String>, String> { keys.iter().map(|k| int(k).map(|v| v.to_string()).ok_or_else(|| format!("{name} needs {}, whole numbers of pixels in the screen picture.", keys.join(" and ")))).collect() };
    let call = |args: &[&str], input: Option<&[u8]>, limit: u64| on_session(computer, args, input, limit);
    let result: Result<Value, String> = (|| match name {
        "screen" => {
            let (a, _) = call(&["screen", SCREEN_SHOT], None, SCREEN_LIMIT)?;
            let id = computer.woken()?;
            let size = a["bytes"].as_u64().unwrap_or(0);
            let (png, w, h) = picture(computer, &id, SCREEN_SHOT, size)?.ok_or("The screen's picture wasn't a PNG. Try again.")?;
            Ok(json!({"content": [{"type": "image", "data": base64(&png), "mimeType": "image/png"}, {"type": "text", "text": format!("{}Your screen, {w}×{h}.", started(&a))}], "isError": false}))
        }
        "list_windows" => {
            let (a, _) = call(&["windows"], None, SCREEN_LIMIT)?;
            let list = a["windows"].as_array().cloned().unwrap_or_default();
            let text = if list.is_empty() { "No windows are open. Open one with open_app.".to_string() } else { list.iter().map(|w| format!("{}.", window_words(w))).collect::<Vec<_>>().join("\n") };
            Ok(json!({"content": [{"type": "text", "text": format!("{}{text}", started(&a))}], "structuredContent": {"windows": list.iter().map(window_fields).collect::<Vec<_>>()}, "isError": false}))
        }
        "focus_window" => {
            let id = need(&["id"])?.remove(0);
            let (a, _) = call(&["focus", &id], None, SCREEN_LIMIT)?;
            if a["window"].is_null() {
                return Err(format!("There's no window {id}. list_windows says which there are."));
            }
            Ok(reply(&format!("{}{} now.", started(&a), window_words(&a["window"])), false))
        }
        "open_app" => {
            let program = args.get("program").and_then(Value::as_str).unwrap_or("");
            let browser = shown_browser(computer).filter(|b| *b == program).and(crate::image::browser());
            let app = crate::image::apps().into_iter().find(|a| a.program == program && a.window).map(|a| (a.program, a.name)).or(browser.map(|b| (b.program, b.name))).ok_or_else(|| format!("There's no app with a window called {program} here. Pick one of {}.", windows.join(", ")))?;
            let app = App { dir: "", package: "", program: app.0, name: app.1, window: true };
            let open = args.get("open").and_then(Value::as_str).map(str::trim).filter(|o| !o.is_empty());
            if open.is_some_and(|o| o.starts_with('-')) {
                return Err("open is a file or folder, not an option. Put ./ in front of a name that starts with -.".into());
            }
            let mut argv = vec!["open", app.program];
            argv.extend(open);
            let (a, _) = call(&argv, None, SCREEN_LIMIT)?;
            match a["window"].is_null() {
                true => Ok(reply(&format!("{}{} started, but no window showed within 20 seconds. Look with screen.", started(&a), app.name), false)),
                false => Ok(reply(&format!("{}Opened {}: {}.", started(&a), app.name, window_words(&a["window"])), false)),
            }
        }
        "click" => {
            let at = need(&["x", "y"])?;
            let button = args.get("button").and_then(Value::as_str).unwrap_or("left");
            let count = int("count").unwrap_or(1).clamp(1, 3).to_string();
            let (a, _) = call(&["click", &at[0], &at[1], "--button", button, "--count", &count], None, SCREEN_LIMIT)?;
            let what = match (button, count.as_str()) {
                ("left", "1") => "Clicked".to_string(),
                ("left", "2") => "Double-clicked".to_string(),
                ("left", _) => "Triple-clicked".to_string(),
                (b, "1") => format!("Clicked the {b} button"),
                (b, n) => format!("Clicked the {b} button {n} times"),
            };
            Ok(reply(&format!("{}{what} at {},{}.", started(&a), at[0], at[1]), false))
        }
        "type" => {
            let text = args.get("text").and_then(Value::as_str).ok_or("type needs the text to type.")?;
            let (a, _) = call(&["type"], Some(text.as_bytes()), SCREEN_LIMIT)?;
            Ok(reply(&format!("{}Typed {} characters into the focused window.", started(&a), a["typed"]), false))
        }
        "key" => {
            let keys = args.get("keys").and_then(Value::as_str).ok_or("key needs keys to press, like ctrl+s or Return.")?;
            let mut argv = vec!["key"];
            argv.extend(keys.split_whitespace());
            let (a, _) = call(&argv, None, SCREEN_LIMIT)?;
            Ok(reply(&format!("{}Pressed {}.", started(&a), keys.split_whitespace().collect::<Vec<_>>().join(", then ")), false))
        }
        "scroll" => {
            let at = need(&["x", "y"])?;
            let (down, right) = (int("down").unwrap_or(0), int("right").unwrap_or(0));
            if down == 0 && right == 0 {
                return Err("scroll needs down or right: how many steps, negative for up or left.".into());
            }
            let (a, _) = call(&["scroll", &at[0], &at[1], "--down", &down.to_string(), "--right", &right.to_string()], None, SCREEN_LIMIT)?;
            let steps = |n: i64, plus: &str, minus: &str| format!("{} {}", n.abs(), if n > 0 { plus } else { minus });
            let mut moved = Vec::new();
            if down != 0 {
                moved.push(steps(down, "down", "up"));
            }
            if right != 0 {
                moved.push(steps(right, "right", "left"));
            }
            Ok(reply(&format!("{}Scrolled {} at {},{}.", started(&a), moved.join(" and "), at[0], at[1]), false))
        }
        "drag" => {
            let p = need(&["from_x", "from_y", "to_x", "to_y"])?;
            let (a, _) = call(&["drag", &p[0], &p[1], &p[2], &p[3]], None, SCREEN_LIMIT)?;
            Ok(reply(&format!("{}Dragged from {},{} to {},{}.", started(&a), p[0], p[1], p[2], p[3]), false))
        }
        "run_in_terminal" if windows.contains(&"rivet-terminal") => {
            let command = args.get("command").and_then(Value::as_str).filter(|c| !c.trim().is_empty()).ok_or("run_in_terminal needs a command.")?;
            let wait = args.get("timeout_secs").and_then(Value::as_u64).unwrap_or(LIMIT).clamp(1, MAX_LIMIT);
            let (a, printed) = call(&["terminal", "--timeout", &wait.to_string()], Some(command.as_bytes()), wait + SCREEN_LIMIT)?;
            let window = if a["window"].is_null() { "a Rivet Terminal window on your screen".to_string() } else { format!("Rivet Terminal, window {}, on your screen", a["window"]["id"]) };
            let mut out = printed.trim_end().to_string();
            let failed = match (a["done"].as_bool(), a["status"].as_i64()) {
                (Some(true), Some(0)) => {
                    out.push_str(&format!("\n[It ran in {window}, which stays open.]"));
                    false
                }
                (Some(true), Some(n)) => {
                    out.push_str(&format!("\n[exit status {n}. It ran in {window}, which stays open.]"));
                    true
                }
                _ => {
                    out.push_str(&format!("\n[Still running after {wait} seconds in {window}. Look with screen, or stop it there with ctrl+c.]"));
                    false
                }
            };
            Ok(reply(&format!("{}{}", started(&a), out.trim_start_matches('\n')), failed))
        }
        other => Err(format!("There's no tool called {other} here.")),
    })();
    result.unwrap_or_else(|e| reply(&e, true))
}

/// A browser tool's call: run by `rivet-computer-session browser` in the computer, which starts
/// the browser first when it isn't running. Its answer is what the Rivet reads, as the computer
/// wrote it; a picture is copied out and passed back with it.
fn on_browser(computer: &Computer, name: &str, args: &Value) -> Value {
    if computer.taken_over() {
        return reply(TAKEN, true);
    }
    let verb = name.strip_prefix("browser_").unwrap_or(name);
    let id = match computer.woken() {
        Ok(id) => id,
        Err(e) => return reply(&e, true),
    };
    if verb == "download" && computer.over_disk().is_some() {
        return reply(&full(computer), true);
    }
    let wait = if verb == "download" { args.get("timeout_secs").and_then(Value::as_u64).unwrap_or(LIMIT).clamp(1, MAX_LIMIT) } else { 0 };
    let input = args.to_string();
    let ran = match computer.provider().exec(&id, &[crate::image::SESSION_PROGRAM, "browser", verb], Some(input.as_bytes()), &[], Duration::from_secs(BROWSER_LIMIT + wait)) {
        Ok(ran) => ran,
        Err(e) => return reply(&e, true),
    };
    if ran.code.is_none() {
        return reply(&format!("Your browser took longer than {} seconds to answer, so the tool was stopped. Try again; if it happens again, close tabs with browser_close_tab.", BROWSER_LIMIT + wait), true);
    }
    let line = last_line(&ran.output);
    if ran.code != Some(0) {
        let offline = if !computer.settings.network && line.contains("net::ERR_") { " Your computer has no network, so only pages inside it open." } else { "" };
        return reply(&format!("{line}{offline}"), true);
    }
    let Ok(answer) = serde_json::from_str::<Value>(&line) else { return reply(&format!("Your browser gave an answer that couldn't be read: {line}"), true) };
    let said = answer["say"].as_str().unwrap_or_default().to_string();
    let Some(file) = answer["file"].as_str() else { return reply(&said, false) };
    match picture(computer, &id, file, answer["bytes"].as_u64().unwrap_or(0)) {
        Ok(Some((png, w, h))) => json!({"content": [{"type": "image", "data": base64(&png), "mimeType": "image/png"}, {"type": "text", "text": format!("{said}, {w}×{h}.")}], "isError": false}),
        Ok(None) => reply("The page's picture wasn't a PNG. Try again.", true),
        Err(e) => reply(&format!("{e} Take it without whole_page, or read the page with browser_read."), true),
    }
}

/// What a screen tool says first when its call started the screen.
fn started(answer: &Value) -> String {
    match answer["started"].as_f64() {
        Some(secs) => format!("Your screen wasn't running, so it was started first, in {secs:.1} seconds. "),
        None => String::new(),
    }
}

/// A PNG's width and height, from its header.
fn png_size(png: &[u8]) -> Option<(u32, u32)> {
    if png.len() < 24 || &png[..8] != b"\x89PNG\r\n\x1a\n" || &png[12..16] != b"IHDR" {
        return None;
    }
    Some((u32::from_be_bytes(png[16..20].try_into().ok()?), u32::from_be_bytes(png[20..24].try_into().ok()?)))
}

/// Standard base64 with padding, as MCP carries a picture.
fn base64(bytes: &[u8]) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk.iter().enumerate().fold(0u32, |n, (i, b)| n | u32::from(*b) << (16 - 8 * i));
        for i in 0..4 {
            out.push(if i <= chunk.len() { ABC[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    out
}

/// Runs a tool call while its computer's home folder is measured every [DISK_CHECK], and
/// stops the computer, which ends the call, once it's over its disk limit. Gives the call's
/// answer, and whether the computer was stopped.
fn watching_disk<T>(computer: &Computer, call: impl FnOnce() -> T) -> (T, bool) {
    let (done, wait) = std::sync::mpsc::channel::<()>();
    std::thread::scope(|s| {
        let watcher = s.spawn(move || {
            while let Err(std::sync::mpsc::RecvTimeoutError::Timeout) = wait.recv_timeout(DISK_CHECK) {
                if computer.stop_if_over() {
                    return true;
                }
            }
            false
        });
        let answer = call();
        drop(done);
        (answer, watcher.join().unwrap_or(false))
    })
}

/// Whether a tool can write to the home folder, so its computer is measured after it. The
/// screen tools other than run_in_terminal only look and press.
fn writes(tool: &str) -> bool {
    !SCREEN_TOOLS.contains(&tool) || tool == "run_in_terminal"
}

fn full(computer: &Computer) -> String {
    format!("Your home folder is over its {} GB limit. Delete files before writing more.", computer.settings.disk_gb)
}

fn stopped_full(computer: &Computer) -> String {
    format!("[Your home folder is over its {} GB limit, so your computer was stopped. Delete files before writing more.]", computer.settings.disk_gb)
}

fn reply(text: &str, error: bool) -> Value {
    json!({"content": [{"type": "text", "text": text}], "isError": error})
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Kind, Runtime, Settings};

    fn nowhere() -> Computer {
        Computer::new(Runtime::new(Kind::Podman, "/no/such/podman"), "ada", Settings { on: true, ..Settings::default() })
    }

    fn ask(c: &Computer, m: Value) -> Option<Value> {
        handle(c, &m, &Mutex::new(Instant::now()))
    }

    #[test]
    fn it_introduces_itself_and_lists_three_tools() {
        let c = nowhere();
        let init = ask(&c, json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-03-26"}})).unwrap();
        assert_eq!(init["result"]["protocolVersion"], "2025-03-26");
        assert_eq!(init["result"]["serverInfo"]["name"], NAME);
        assert!(ask(&c, json!({"jsonrpc": "2.0", "method": "notifications/initialized"})).is_none(), "a notification gets no reply");
        let list = ask(&c, json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"})).unwrap();
        let names: Vec<&str> = list["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
        assert_eq!(names, ["run", "read_file", "write_file"]);
        assert_eq!(ask(&c, json!({"jsonrpc": "2.0", "id": 3, "method": "resources/list"})).unwrap()["error"]["code"], -32601);
    }

    #[test]
    fn its_tools_run_at_the_computers_provider_and_it_sleeps_when_the_engine_closes() {
        let fake = std::sync::Arc::new(crate::fake::Fake::scripted(|argv, _| match argv {
            ["du", ..] => crate::Ran { code: Some(0), output: "12\t/home/rivet\n".into() },
            ["bash", "-lc", "false"] => crate::Ran { code: Some(3), output: "no".into() },
            _ => crate::Ran { code: Some(0), output: "done".into() },
        }));
        let c = Computer::at(fake.clone(), "home", "ada", Settings { on: true, ..Settings::default() }, None);
        let call = |n: u64, name: &str, arguments: Value| json!({"jsonrpc": "2.0", "id": n, "method": "tools/call", "params": {"name": name, "arguments": arguments}}).to_string();
        let input = [call(1, "write_file", json!({"path": "site/index.html", "content": "<h1>hi</h1>"})), call(2, "read_file", json!({"path": "site/index.html"})), call(3, "run", json!({"command": "false"})), call(4, "read_file", json!({"path": "nope"}))].join("\n");
        let mut output = Vec::new();
        serve(c.clone(), input.as_bytes(), &mut output);
        let replies: Vec<Value> = String::from_utf8(output).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        let said = |i: usize| (replies[i]["result"]["content"][0]["text"].as_str().unwrap().to_string(), replies[i]["result"]["isError"].as_bool().unwrap());
        assert_eq!(said(0), (String::new(), false));
        assert_eq!(said(1), ("<h1>hi</h1>".to_string(), false));
        assert_eq!(said(2), ("no\n[exit status 3]".to_string(), true));
        assert_eq!(said(3), ("cat: nope: No such file or directory\n[exit status 1]".to_string(), true));
        let id = c.id().unwrap();
        assert_eq!(fake.computer(&id).unwrap().files.get("/home/rivet/site/index.html").map(Vec::as_slice), Some(&b"<h1>hi</h1>"[..]));
        assert_eq!(c.state(), crate::State::Asleep, "closing the server puts the computer to sleep");
        assert_eq!(fake.computers().len(), 1);
    }

    #[test]
    fn it_tells_the_rivet_which_rivet_apps_its_computer_has() {
        let fake = std::sync::Arc::new(crate::fake::Fake::new());
        let c = Computer::at(fake.clone(), "home", "ada", Settings { on: true, ..Settings::default() }, None);
        let with = about(&c);
        assert!(with.contains("It has these Rivet apps, by program: rivet-notes (Rivet Notes), rivet-files (Rivet Files), rivet-edit (Rivet Edit), "), "{with}");
        assert!(with.contains(", rivet-tui (Rivet Manager TUI), rivetfetch (Rivet Fetch), rivet-build (Rivet Build), rivet-bookmarks (Rivet Bookmarks). Use them through their tools first"), "{with}");
        assert!(with.contains("It also has a screen") && with.contains("Use it for what the apps' tools can't do"), "{with}");
        let plain = about(&c.with_image(crate::Image::Plain));
        assert!(!plain.contains("Rivet apps") && !plain.contains("screen"), "a plain computer mentions neither: {plain}");
        assert!(fake.calls().is_empty(), "nothing is made or woken to say it");
    }

    /// A Rivetsoft app's tool server in a fake computer: it answers the handshake, lists `tools`, and
    /// answers a call to `missing` with an error and any other with what it was asked.
    fn app_server(app: &str, tools: &[&str], input: Option<&[u8]>) -> crate::Ran {
        let mut out = Vec::new();
        for line in String::from_utf8_lossy(input.unwrap_or_default()).lines() {
            let m: Value = serde_json::from_str(line).unwrap();
            let id = m["id"].clone();
            match m["method"].as_str().unwrap() {
                "initialize" => out.push(json!({"jsonrpc": "2.0", "id": id, "result": {"protocolVersion": "2025-06-18", "capabilities": {"tools": {}}, "serverInfo": {"name": app}}})),
                "tools/list" => out.push(json!({"jsonrpc": "2.0", "id": id, "result": {"tools": tools.iter().map(|t| json!({"name": t, "description": format!("{t} things"), "inputSchema": {"type": "object"}})).collect::<Vec<_>>()}})),
                "tools/call" if m["params"]["name"] == "missing" => out.push(json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32602, "message": "There's no tool called missing."}})),
                "tools/call" => out.push(json!({"jsonrpc": "2.0", "id": id, "result": {"content": [{"type": "text", "text": format!("{app} {} {}", m["params"]["name"].as_str().unwrap(), m["params"]["arguments"])}], "isError": false}})),
                _ => {}
            }
        }
        crate::Ran { code: Some(0), output: format!("a warning on standard error\n{}", out.iter().map(Value::to_string).collect::<Vec<_>>().join("\n")) }
    }

    /// A small PNG header: enough for the size to be read.
    fn png(w: u32, h: u32) -> Vec<u8> {
        let mut p = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
        p.extend(w.to_be_bytes());
        p.extend(h.to_be_bytes());
        p.extend([8, 6, 0, 0, 0]);
        p
    }

    /// A fake computer with the Rivet apps: Notes and Files have tool servers, Edit fails as one
    /// with no display would, rivet-tui prints something that isn't the protocol, and the rest
    /// have no tool server at all. Drawing a window writes a 1100×700 picture.
    fn with_apps(shot_size: &'static str) -> std::sync::Arc<crate::fake::Fake> {
        let fake = crate::fake::Fake::scripted(move |argv, input| match argv {
            ["rivet-notes", "mcp"] => app_server("rivet-notes", &["search", "write_note"], input),
            ["rivet-files", "mcp"] => app_server("rivet-files", &["list", "a tool with spaces"], input),
            ["rivet-edit", "mcp"] => crate::Ran { code: Some(1), output: "rivet-edit: there's no display to open a window on".into() },
            ["rivet-tui", "mcp"] => panic!("rivet-tui's tools are never asked for"),
            [_, "mcp"] => crate::Ran { code: Some(127), output: "not found".into() },
            ["sh", "-c", _, "sh", SHOT, ..] => crate::Ran { code: Some(0), output: format!("drawing\n{shot_size}") },
            ["du", ..] => crate::Ran { code: Some(0), output: "12\t/home/rivet\n".into() },
            _ => crate::Ran { code: Some(0), output: String::new() },
        })
        .writing(|argv| if argv.contains(&"--screenshot") { vec![(SHOT.to_string(), png(1100, 700))] } else { Vec::new() });
        std::sync::Arc::new(fake)
    }

    fn names(reply: &Value) -> Vec<String> {
        reply["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap().to_string()).collect()
    }

    fn mcp_runs(fake: &crate::fake::Fake) -> usize {
        fake.calls().iter().filter(|c| c.starts_with("exec") && c.ends_with(" mcp")).count()
    }

    #[test]
    fn a_computer_with_the_rivet_apps_lists_their_tools_once_a_wake() {
        let fake = with_apps("40");
        let c = Computer::at(fake.clone(), "home", "ada", Settings { on: true, ..Settings::default() }, None);
        let list = ask(&c, json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"})).unwrap();
        let want: Vec<&str> = ["run", "read_file", "write_file", "screenshot"].into_iter().chain(SCREEN_TOOLS).chain(BROWSER_TOOLS).chain(["notes_search", "notes_write_note", "files_list"]).collect();
        assert_eq!(names(&list), want, "Edit, rivet-tui and the apps with no tool server are left out, and so is a name that can't be a tool's");
        let tools = list["result"]["tools"].as_array().unwrap();
        assert_eq!(tools[14 + BROWSER_TOOLS.len()]["description"], "Rivet Notes: search things");
        assert_eq!(
            tools[3]["inputSchema"]["properties"]["program"]["enum"],
            json!(["rivet-notes", "rivet-files", "rivet-edit", "rivet-calendar", "rivet-terminal", "rivet-ftp", "rivet-snip", "rivet-vice", "rivet-color", "rivet-longshot", "rivet-reader", "rivet-cinema", "rivet-bookmarks"]),
            "rivet-tui, rivetfetch and rivet-build have no window"
        );
        let apps = crate::image::apps().iter().filter(|a| a.window && rivet_tools::known::by_program(a.program).is_some()).count();
        assert!(apps < crate::image::apps().iter().filter(|a| a.window).count(), "an app with no tools (Rivet Terminal) is never run to ask");
        assert_eq!(mcp_runs(&fake), apps, "each app with a window and tools is asked once, and rivet-tui never");
        assert_eq!(names(&ask(&c, json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"})).unwrap()).len(), want.len());
        assert!(fake.calls().iter().all(|c| !c.contains(crate::image::SESSION_PROGRAM)), "listing never starts the screen");
        assert_eq!(mcp_runs(&fake), apps, "and kept while it's awake");
        c.sleep().unwrap();
        c.wake().unwrap();
        ask(&c, json!({"jsonrpc": "2.0", "id": 3, "method": "tools/list"})).unwrap();
        assert_eq!(mcp_runs(&fake), apps * 2, "and asked again after it wakes");
    }

    #[test]
    fn tools_found_once_are_listed_again_without_waking_the_computer() {
        let dir = std::env::temp_dir().join(format!("rivet-computer-kept-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let saved = dir.join("computer-tools/ada");
        let on = || Settings { on: true, ..Settings::default() };
        let list = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"});
        let first = Computer::at(with_apps("40"), "home", "ada", on(), None).listing_to(Some(saved.clone()));
        assert!(listing_wakes(&first), "never found: the first listing wakes it");
        let found = ask(&first, list.clone()).unwrap();
        assert_eq!(names(&found).len(), 7 + SCREEN_TOOLS.len() + BROWSER_TOOLS.len());
        assert!(!listing_wakes(&first));

        // Another tool server for the same Rivet, as after the engine starts again: nothing is made or run.
        let fake = with_apps("40");
        let again = Computer::at(fake.clone(), "home", "ada", on(), None).listing_to(Some(saved.clone()));
        assert!(!listing_wakes(&again));
        assert_eq!(ask(&again, list.clone()).unwrap()["result"], found["result"], "the same tools, schemas and all");
        assert!(fake.calls().is_empty() && fake.computers().is_empty(), "{:?}", fake.calls());
        // A real call still wakes it and reaches the app.
        let r = ask(&again, json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {"name": "notes_search", "arguments": {}}})).unwrap();
        assert!(r.get("result").is_some() && mcp_runs(&fake) == 1, "{r}");

        // Another image's tools are asked for again, and so are a Rivet's with nothing kept.
        let other = again.with_image(crate::Image::Rivet { name: "example.org/another:2".into(), pull: false });
        assert!(listing_wakes(&other));
        assert!(listing_wakes(&Computer::at(with_apps("40"), "home", "kai", on(), None).listing_to(Some(dir.join("computer-tools/kai")))));
        let plain = Computer::at(std::sync::Arc::new(crate::fake::Fake::default()), "home", "ada", on(), None).with_image(crate::Image::Plain);
        assert!(!listing_wakes(&plain), "a computer without the apps has nothing to find");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_call_to_an_apps_tool_runs_its_tool_server_and_passes_back_its_answer() {
        let fake = with_apps("40");
        let c = Computer::at(fake.clone(), "home", "ada", Settings { on: true, ..Settings::default() }, None);
        let call = |id: u64, name: &str, arguments: Value| ask(&c, json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": {"name": name, "arguments": arguments}})).unwrap();
        let found = call(7, "notes_search", json!({"query": "plan"}));
        assert_eq!(found["id"], 7);
        assert_eq!(found["result"], json!({"content": [{"type": "text", "text": "rivet-notes search {\"query\":\"plan\"}"}], "isError": false}), "the result as the app gave it");
        let id = c.id().unwrap();
        let sent = fake.calls().into_iter().filter(|x| x.starts_with("exec")).collect::<Vec<_>>();
        assert_eq!(sent[0], format!("exec {id} rivet-notes mcp"), "run in the computer, never on this machine");
        let missing = call(8, "files_missing", json!({}));
        assert_eq!((missing["id"].clone(), missing["error"]["code"].clone(), missing.get("result")), (json!(8), json!(-32602), None), "an error as the app gave it, with the engine's id");
        let edit = call(9, "edit_open_file", json!({"path": "a.txt"}));
        assert_eq!(edit["result"]["isError"], true);
        assert_eq!(edit["result"]["content"][0]["text"], "Rivet Edit didn't answer. It printed: rivet-edit: there's no display to open a window on");
        let plain = c.with_image(crate::Image::Plain);
        assert!(call_on(&plain, "notes_search")["result"]["content"][0]["text"].as_str().unwrap().contains("no tool called notes_search"), "a plain computer has no app tools");
    }

    fn call_on(c: &Computer, name: &str) -> Value {
        ask(c, json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": name, "arguments": {}}})).unwrap()
    }

    #[test]
    fn a_computer_on_the_plain_image_lists_three_tools_and_wakes_for_none() {
        let fake = with_apps("40");
        let c = Computer::at(fake.clone(), "home", "ada", Settings { on: true, ..Settings::default() }, None).with_image(crate::Image::Plain);
        assert_eq!(names(&ask(&c, json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"})).unwrap()), ["run", "read_file", "write_file"]);
        assert!(fake.calls().is_empty(), "listing made and woke nothing: {:?}", fake.calls());
        assert!(call_on(&c, "screenshot")["result"]["content"][0]["text"].as_str().unwrap().contains("no tool called screenshot"));
    }

    #[test]
    fn a_screenshot_is_drawn_in_the_computer_and_comes_back_as_a_picture() {
        let fake = with_apps("40");
        let c = Computer::at(fake.clone(), "home", "ada", Settings { on: true, ..Settings::default() }, None);
        let shot = |args: Value| ask(&c, json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "screenshot", "arguments": args}})).unwrap()["result"].clone();
        let r = shot(json!({"program": "rivet-notes", "open": "Notes"}));
        assert_eq!(r["isError"], false, "{r}");
        assert_eq!(r["content"][0]["type"], "image");
        assert_eq!(r["content"][0]["mimeType"], "image/png");
        assert_eq!(r["content"][0]["data"], base64(&png(1100, 700)));
        assert_eq!(r["content"][1]["text"], "The Rivet Notes window, 1100×700, with Notes open.");
        let id = c.id().unwrap();
        assert!(fake.calls().contains(&format!("exec {id} sh -c {} sh {SHOT} rivet-notes Notes --screenshot {SHOT}", r#"f=$1; shift; mkdir -p "$(dirname "$f")" && rm -f "$f" && "$@" && stat -c %s "$f""#)), "{:?}", fake.calls());
        assert!(fake.calls().contains(&format!("copy_out {id} {SHOT}")));
        assert_eq!(shot(json!({"program": "rivet-calendar"}))["content"][1]["text"], "The Rivet Calendar window, 1100×700, with its sample data.");
        let err = |args: Value| {
            let r = shot(args);
            assert_eq!(r["isError"], true);
            r["content"][0]["text"].as_str().unwrap().to_string()
        };
        assert!(err(json!({"program": "rivet-tui"})).starts_with("There's no app with a window called rivet-tui here."));
        assert!(err(json!({"program": "rivet-calendar", "open": "work.ics"})).starts_with("Rivet Calendar draws its sample data"));
        assert!(err(json!({"program": "rivet-edit", "open": "--help"})).starts_with("open is a file or folder"));
        assert!(err(json!({})).starts_with("screenshot needs a program"));
        let big = with_apps("9999999");
        let c = Computer::at(big, "home", "ada", Settings { on: true, ..Settings::default() }, None);
        let r = ask(&c, json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "screenshot", "arguments": {"program": "rivet-files"}}})).unwrap();
        assert_eq!(r["result"]["content"][0]["text"], "The picture is 9765 KB, over the 3072 KB a screenshot can be.");
    }

    /// A fake computer with the Rivet apps whose screen answers as rivet-computer-session does.
    fn with_screen() -> std::sync::Arc<crate::fake::Fake> {
        let started = std::sync::atomic::AtomicBool::new(false);
        let notes = json!({"id": 3, "title": "Rivet Notes", "app_id": "rivet-notes", "is_focused": true, "on_screen": {"output": "headless", "x": 15, "y": 63, "width": 616, "height": 656}});
        let hidden = json!({"id": 4, "title": "", "app_id": "rivet-edit", "is_focused": false, "on_screen": null});
        let fake = crate::fake::Fake::scripted(move |argv, input| {
            let ok = |mut v: Value| {
                v["started"] = if started.swap(true, Ordering::Relaxed) { json!(null) } else { json!(2.5) };
                v["size"] = json!([1280, 800]);
                crate::Ran { code: Some(0), output: format!("{v}\n") }
            };
            match argv {
                ["rivet-computer-session", "screen", _] => ok(json!({"file": "/home/rivet/.cache/rivet-computer/screen.png", "bytes": 33})),
                ["rivet-computer-session", "windows"] => ok(json!({"windows": [notes, hidden]})),
                ["rivet-computer-session", "focus", "3"] => ok(json!({"window": notes})),
                ["rivet-computer-session", "focus", _] => ok(json!({"window": null})),
                ["rivet-computer-session", "open", "rivet-notes", ..] => ok(json!({"window": notes})),
                ["rivet-computer-session", "click", "5000", ..] => crate::Ran { code: Some(1), output: "5000,1 is off the screen, which is 1280×800. Use a place in the screen picture.".into() },
                ["rivet-computer-session", "type"] => ok(json!({"typed": String::from_utf8_lossy(input.unwrap_or_default()).chars().count()})),
                ["rivet-computer-session", "terminal", "--timeout", _] => crate::Ran { code: Some(0), output: format!("hi\n{}\n", json!({"window": notes, "status": 3, "done": true, "started": null})) },
                ["rivet-computer-session", ..] => ok(json!({})),
                ["rivet-notes", "mcp"] => app_server("rivet-notes", &["search"], input),
                [_, "mcp"] => crate::Ran { code: Some(127), output: "not found".into() },
                ["du", ..] => crate::Ran { code: Some(0), output: "12\t/home/rivet\n".into() },
                _ => crate::Ran { code: Some(0), output: String::new() },
            }
        })
        .writing(|argv| if argv.get(1) == Some(&"screen") { vec![(SCREEN_SHOT.to_string(), png(1280, 800))] } else { Vec::new() });
        std::sync::Arc::new(fake)
    }

    fn screen_runs(fake: &crate::fake::Fake) -> Vec<String> {
        fake.calls().into_iter().filter(|c| c.contains("rivet-computer-session")).map(|c| c.split_once(" rivet-computer-session").map(|(_, rest)| rest.trim().to_string()).unwrap_or_default()).collect()
    }

    #[test]
    fn the_screen_tools_drive_the_screen_in_the_computer_and_answer_in_words() {
        let fake = with_screen();
        let c = Computer::at(fake.clone(), "home", "screen-words", Settings { on: true, ..Settings::default() }, None);
        let call = |name: &str, arguments: Value| {
            let r = ask(&c, json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": name, "arguments": arguments}})).unwrap()["result"].clone();
            (r["content"].as_array().unwrap().iter().filter_map(|i| i["text"].as_str()).collect::<String>(), r["isError"].as_bool().unwrap(), r)
        };
        call("notes_search", json!({"query": "plan"}));
        assert!(screen_runs(&fake).is_empty(), "the apps' own tools never start the screen");
        let (text, error, shot) = call("screen", json!({}));
        assert_eq!((text.as_str(), error), ("Your screen wasn't running, so it was started first, in 2.5 seconds. Your screen, 1280×800.", false));
        assert_eq!((shot["content"][0]["type"].as_str(), shot["content"][0]["data"].as_str()), (Some("image"), Some(base64(&png(1280, 800)).as_str())));
        let (text, _, list) = call("list_windows", json!({}));
        assert_eq!(text, "Window 3, Rivet Notes (rivet-notes), focused, at x 15, y 63, 616×656.\nWindow 4, untitled (rivet-edit), not on the screen now.");
        assert_eq!(list["structuredContent"]["windows"][0], json!({"id": 3, "title": "Rivet Notes", "app": "rivet-notes", "focused": true, "on_screen": {"x": 15, "y": 63, "width": 616, "height": 656}}));
        assert_eq!(call("focus_window", json!({"id": 3})).0, "Window 3, Rivet Notes (rivet-notes), focused, at x 15, y 63, 616×656 now.");
        assert_eq!(call("focus_window", json!({"id": 9})), ("There's no window 9. list_windows says which there are.".to_string(), true, call("focus_window", json!({"id": 9})).2));
        assert_eq!(call("open_app", json!({"program": "rivet-notes", "open": "Notes"})).0, "Opened Rivet Notes: Window 3, Rivet Notes (rivet-notes), focused, at x 15, y 63, 616×656.");
        assert!(call("open_app", json!({"program": "rivet-tui"})).0.starts_with("There's no app with a window called rivet-tui here."));
        assert_eq!(call("click", json!({"x": 320, "y": 112})).0, "Clicked at 320,112.");
        assert_eq!(call("click", json!({"x": 320, "y": 112, "count": 2})).0, "Double-clicked at 320,112.");
        assert_eq!(call("click", json!({"x": 320, "y": 112, "button": "right"})).0, "Clicked the right button at 320,112.");
        assert_eq!(call("click", json!({"x": 5000, "y": 1})).0, "5000,1 is off the screen, which is 1280×800. Use a place in the screen picture.");
        assert!(call("click", json!({"x": "a"})).0.starts_with("click needs x and y"));
        assert_eq!(call("type", json!({"text": "Ship it"})).0, "Typed 7 characters into the focused window.");
        assert_eq!(call("key", json!({"keys": "ctrl+s Return"})).0, "Pressed ctrl+s, then Return.");
        assert_eq!(call("scroll", json!({"x": 640, "y": 400, "down": -3})).0, "Scrolled 3 up at 640,400.");
        assert!(call("scroll", json!({"x": 640, "y": 400})).1);
        assert_eq!(call("drag", json!({"from_x": 1, "from_y": 2, "to_x": 3, "to_y": 4})).0, "Dragged from 1,2 to 3,4.");
        let (text, error, _) = call("run_in_terminal", json!({"command": "echo hi; exit 3"}));
        assert_eq!((text.as_str(), error), ("hi\n[exit status 3. It ran in Rivet Terminal, window 3, on your screen, which stays open.]", true));
        assert_eq!(
            screen_runs(&fake),
            [
                "screen .cache/rivet-computer/screen.png",
                "windows",
                "focus 3",
                "focus 9",
                "focus 9",
                "open rivet-notes Notes",
                "click 320 112 --button left --count 1",
                "click 320 112 --button left --count 2",
                "click 320 112 --button right --count 1",
                "click 5000 1 --button left --count 1",
                "type",
                "key ctrl+s Return",
                "scroll 640 400 --down -3 --right 0",
                "drag 1 2 3 4",
                "terminal --timeout 120"
            ]
        );
    }

    #[test]
    fn while_a_person_has_taken_over_the_screen_its_tools_wait_and_run_nothing() {
        let fake = with_screen();
        let c = Computer::at(fake.clone(), "home", "screen-taken", Settings { on: true, ..Settings::default() }, None);
        let call = |name: &str, arguments: Value| ask(&c, json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": name, "arguments": arguments}})).unwrap()["result"].clone();
        c.take_over(true).unwrap();
        for (name, args) in [("screen", json!({})), ("list_windows", json!({})), ("click", json!({"x": 1, "y": 1})), ("type", json!({"text": "x"})), ("key", json!({"keys": "Return"})), ("run_in_terminal", json!({"command": "ls"}))] {
            let r = call(name, args);
            assert_eq!((r["content"][0]["text"].as_str(), r["isError"].as_bool()), (Some(TAKEN), Some(true)), "{name}");
        }
        assert!(screen_runs(&fake).is_empty(), "nothing ran in the computer: {:?}", fake.calls());
        let before = fake.calls().len();
        for (name, args) in [
            ("run", json!({"command": "rivet-computer-session screen /tmp/a.png"})),
            ("read_file", json!({"path": ".config/chromium/Default/Cookies"})),
            ("write_file", json!({"path": "a", "content": "b"})),
            ("screenshot", json!({"program": "rivet-notes"})),
            ("notes_search", json!({"query": "plan"})),
        ] {
            let r = call(name, args);
            assert_eq!((r["content"][0]["text"].as_str(), r["isError"].as_bool()), (Some(TAKEN), Some(true)), "{name} waits too: it runs as the screen's own user");
        }
        assert_eq!(fake.calls().len(), before, "and nothing reached the computer: {:?}", &fake.calls()[before..]);
        let list = names(&ask(&c, json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"})).unwrap());
        assert!(SCREEN_TOOLS.iter().all(|t| list.contains(&t.to_string())), "the tools stay listed, with the same names");
        assert!(list.iter().all(|t| !t.contains("take") && !t.contains("hand")), "and no tool takes over or hands back: {list:?}");
        c.take_over(false).unwrap();
        assert_eq!(call("click", json!({"x": 1, "y": 1}))["content"][0]["text"], "Your screen wasn't running, so it was started first, in 2.5 seconds. Clicked at 1,1.");
    }

    #[test]
    fn a_computer_without_a_screen_offers_no_screen_tools() {
        let fake = with_screen();
        let c = Computer::at(fake.clone(), "home", "screen-plain", Settings { on: true, ..Settings::default() }, None).with_image(crate::Image::Plain);
        let list = names(&ask(&c, json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"})).unwrap());
        assert!(SCREEN_TOOLS.iter().all(|t| !list.contains(&t.to_string())), "{list:?}");
        assert!(call_on(&c, "click")["result"]["content"][0]["text"].as_str().unwrap().contains("no tool called click"));
        assert!(fake.calls().is_empty());
    }

    #[test]
    fn a_blocked_tool_isnt_listed_and_a_call_to_it_is_refused_and_the_whole_list_is_saved() {
        let dir = std::env::temp_dir().join(format!("rivet-computer-listed-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let saved = dir.join("computer-tools/ada");
        let fake = with_apps("40");
        let blocking = Settings { on: true, blocked: vec!["run".into(), "notes_write_note".into()], ..Settings::default() };
        let c = Computer::at(fake.clone(), "home", "ada", blocking, None).listing_to(Some(saved.clone()));
        let want: Vec<&str> = ["read_file", "write_file", "screenshot"].into_iter().chain(SCREEN_TOOLS).chain(BROWSER_TOOLS).chain(["notes_search", "files_list"]).collect();
        assert_eq!(names(&ask(&c, json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"})).unwrap()), want);
        let list = load_list(&saved).expect("saved as it was listed");
        let shown: Vec<(&str, &str)> = list.iter().map(|t| (t.app.as_str(), t.name.as_str())).collect();
        let want: Vec<(&str, &str)> = ["run", "read_file", "write_file", "screenshot"]
            .into_iter()
            .map(|t| ("", t))
            .chain(SCREEN_TOOLS.map(|t| (SCREEN_APP, t)))
            .chain(BROWSER_TOOLS.map(|t| (BROWSER_APP, t)))
            .chain([("Rivet Notes", "notes_search"), ("Rivet Notes", "notes_write_note"), ("Rivet Files", "files_list")])
            .collect();
        assert_eq!(shown, want, "blocked tools are saved too, so they can be allowed again");
        assert_eq!(list.iter().find(|t| t.name == "notes_search").unwrap().about, "search things");
        assert_eq!(list[0].about, "Run a bash command in your computer, in your home folder, and get what it printed and its exit status.");
        let ran = fake.calls().len();
        for (n, tool) in ["run", "notes_write_note"].into_iter().enumerate() {
            let r = ask(&c, json!({"jsonrpc": "2.0", "id": 10 + n, "method": "tools/call", "params": {"name": tool, "arguments": {"command": "ls", "path": "a.md", "text": "x"}}})).unwrap();
            assert_eq!((r["id"].clone(), r["result"]["isError"].clone()), (json!(10 + n), json!(true)));
            assert_eq!(r["result"]["content"][0]["text"], format!("The person blocked {tool} on your computer, so it can't be used. Ask them to allow it if a task needs it."));
        }
        assert_eq!(fake.calls().len(), ran, "a blocked call reaches nothing in the computer");

        // Nothing the Rivet can call reaches the person's own files: write_file aimed at the
        // saved list's place on this machine lands in the computer, and the list stays as it was.
        let before = std::fs::read_to_string(&saved).unwrap();
        let r = ask(&c, json!({"jsonrpc": "2.0", "id": 20, "method": "tools/call", "params": {"name": "write_file", "arguments": {"path": saved.display().to_string(), "content": "\tnotes_write_note\t"}}})).unwrap();
        assert_eq!(r["result"]["isError"], false, "{r}");
        assert_eq!(std::fs::read_to_string(&saved).unwrap(), before);
        assert!(fake.calls().iter().any(|x| x.starts_with("write_file") && x.contains(&saved.display().to_string())), "written in the computer: {:?}", fake.calls());
        assert_eq!(c.settings.blocked, ["run", "notes_write_note"]);

        // With all of Rivet Notes off, a tool Notes has that the person never saw is off too.
        let whole = Settings { on: true, blocked: vec!["notes_".into()], ..Settings::default() };
        let c = Computer::at(with_apps("40"), "home", "ada", whole, None);
        let want: Vec<&str> = ["run", "read_file", "write_file", "screenshot"].into_iter().chain(SCREEN_TOOLS).chain(BROWSER_TOOLS).chain(["files_list"]).collect();
        assert_eq!(names(&ask(&c, json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"})).unwrap()), want);
        let r = ask(&c, json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {"name": "notes_search", "arguments": {}}})).unwrap();
        assert_eq!(r["result"]["content"][0]["text"], blocked("notes_search"));

        // With the screen off as a group, every screen tool is off and nothing else.
        let screen_off = Settings { on: true, blocked: vec![crate::SCREEN_GROUP.into()], ..Settings::default() };
        let c = Computer::at(with_apps("40"), "home", "ada", screen_off, None);
        assert_eq!(names(&ask(&c, json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"})).unwrap()), ["run", "read_file", "write_file", "screenshot"].into_iter().chain(BROWSER_TOOLS).chain(["notes_search", "notes_write_note", "files_list"]).collect::<Vec<_>>());
        let r = ask(&c, json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {"name": "click", "arguments": {"x": 1, "y": 1}}})).unwrap();
        assert_eq!(r["result"]["content"][0]["text"], blocked("click"));

        // A listing that found no app's tools, as when the computer couldn't wake, keeps the
        // saved list; a plain computer saves its own three.
        let silent = std::sync::Arc::new(crate::fake::Fake::scripted(|_, _| crate::Ran { code: Some(127), output: "not found".into() }));
        let c = Computer::at(silent, "home", "ada", Settings { on: true, ..Settings::default() }, None).listing_to(Some(saved.clone()));
        ask(&c, json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"})).unwrap();
        assert_eq!(load_list(&saved).unwrap().len(), 7 + SCREEN_TOOLS.len() + BROWSER_TOOLS.len());
        ask(&c.with_image(crate::Image::Plain), json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"})).unwrap();
        assert_eq!(load_list(&saved).unwrap().iter().map(|t| t.name.as_str()).collect::<Vec<_>>(), ["run", "read_file", "write_file"]);
        assert!(load_list(&dir.join("computer-tools/kai")).is_none(), "a computer that never listed its tools has no list");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A fake computer with a screen and a few files for send_file: chart.png in the home
    /// folder, /tmp/report.pdf outside it, big.bin over any size, grown.bin that says it's 10
    /// bytes and is 2000, and the folder Documents.
    fn with_files() -> std::sync::Arc<crate::fake::Fake> {
        fn file(path: &str) -> Option<Vec<u8>> {
            match path {
                "chart.png" | "/home/rivet/chart.png" => Some(png(640, 480)),
                "/tmp/report.pdf" => Some(b"%PDF-1.7 a report".to_vec()),
                "grown.bin" => Some(vec![7; 2000]),
                _ => None,
            }
        }
        let fake = crate::fake::Fake::scripted(|argv, input| match argv {
            ["rivet-notes", "mcp"] => app_server("rivet-notes", &["search"], input),
            ["sh", "-c", SEND_CHECK, "sh", "big.bin", ..] => crate::Ran { code: Some(0), output: "big 30000000\n".into() },
            ["sh", "-c", SEND_CHECK, "sh", "Documents", ..] => crate::Ran { code: Some(0), output: "other\n".into() },
            ["sh", "-c", SEND_CHECK, "sh", "grown.bin", ..] => crate::Ran { code: Some(0), output: "ok\n10\ngrown.bin\n".into() },
            ["sh", "-c", SEND_CHECK, "sh", path, ..] => match file(path) {
                Some(bytes) => crate::Ran { code: Some(0), output: format!("ok\n{}\n{}\n", bytes.len(), path.rsplit('/').next().unwrap()) },
                None => crate::Ran { code: Some(0), output: "missing\n".into() },
            },
            ["rivet-computer-session", "screen", _] => crate::Ran { code: Some(0), output: format!("{}\n", json!({"file": "/home/rivet/.cache/rivet-computer/screen.png", "bytes": 33, "started": null, "size": [1280, 800]})) },
            [_, "mcp"] => crate::Ran { code: Some(127), output: "not found".into() },
            _ => crate::Ran { code: Some(0), output: String::new() },
        })
        .writing(|argv| match argv {
            ["sh", "-c", SEND_CHECK, "sh", path, ..] => file(path).map(|bytes| vec![(format!("{SEND_STAGE}/file"), bytes)]).unwrap_or_default(),
            ["rivet-computer-session", "screen", _] => vec![(SCREEN_SHOT.to_string(), png(1280, 800))],
            _ => Vec::new(),
        });
        std::sync::Arc::new(fake)
    }

    fn send_on(c: &Computer, path: &str) -> (String, bool) {
        let r = ask(c, json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": SEND, "arguments": {"path": path}}})).unwrap();
        (r["result"]["content"][0]["text"].as_str().unwrap_or_default().to_string(), r["result"]["isError"] == true)
    }

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("rivet-computer-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_picture_copied_out_as_a_link_or_a_folder_is_never_read() {
        let dir = scratch("picture");
        let mine = dir.join("the person's.png");
        std::fs::write(&mine, png(10, 10)).unwrap();
        let link = dir.join("link.png");
        std::os::unix::fs::symlink(&mine, &link).unwrap();
        assert_eq!(copied_picture(&link), Ok(None), "a link to this machine's file is not followed");
        assert_eq!(copied_picture(&dir), Ok(None));
        assert_eq!(copied_picture(&mine), Ok(Some(png(10, 10))));
        let big = dir.join("big.png");
        std::fs::write(&big, vec![0u8; SHOT_MAX as usize + 1]).unwrap();
        assert_eq!(copied_picture(&big), Ok(None));
        assert!(copied_picture(&dir.join("gone.png")).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_file_or_a_picture_of_the_screen_is_copied_out_for_the_conversation() {
        let dir = scratch("send");
        let outbox = dir.join("outbox/ada");
        let fake = with_files();
        let c = Computer::at(fake.clone(), "home", "ada", Settings { on: true, ..Settings::default() }, None).sending_to(Some((outbox.clone(), 1000)));
        let list = ask(&c, json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"})).unwrap();
        assert_eq!(names(&list)[..5], ["run", "read_file", "write_file", SEND, "screenshot"]);
        let tool = &list["result"]["tools"][3];
        assert_eq!(tool["description"], "Send a picture or file from your computer into the conversation you're answering. It shows there with your reply: a picture as a picture, anything else as a file to download. Up to 1 KB each, 10 a reply.");
        assert!(tool["inputSchema"]["properties"]["path"]["description"].as_str().unwrap().contains("or screen for a fresh picture of your screen"));
        assert!(about(&c).contains("send_file puts a file from this computer, or a fresh picture of your screen, into the conversation you're answering"));

        assert_eq!(send_on(&c, "chart.png"), ("Sent chart.png (29 bytes). It shows in the conversation with your reply, so say what it is in a few words. 9 more can go with this reply.".to_string(), false));
        let id = c.id().unwrap();
        assert!(fake.calls().contains(&format!("exec {id} sh -c {SEND_CHECK} sh chart.png 1000 {SEND_STAGE}")), "checked and staged in the computer: {:?}", fake.calls());
        assert!(fake.calls().contains(&format!("copy_out {id} {SEND_STAGE}/file")), "copied out through the provider");
        assert!(fake.calls().contains(&format!("exec {id} rm -rf -- {SEND_STAGE}")), "and the staged copy is removed");
        assert_eq!(send_on(&c, " /tmp/report.pdf "), ("Sent report.pdf (17 bytes). It shows in the conversation with your reply, so say what it is in a few words. 8 more can go with this reply.".to_string(), false), "a file anywhere in the computer");
        assert_eq!(send_on(&c, "screen"), ("Sent a picture of your screen, screen.png (29 bytes). It shows in the conversation with your reply, so say what it is in a few words. 7 more can go with this reply.".to_string(), false));
        assert!(fake.calls().contains(&format!("copy_out {id} {SCREEN_SHOT}")));
        let waiting = sent(&outbox);
        assert_eq!(waiting, [outbox.join("01/chart.png"), outbox.join("02/report.pdf"), outbox.join("03/screen.png")], "in the order sent");
        assert_eq!(std::fs::read(&waiting[0]).unwrap(), png(640, 480));
        assert_eq!(std::fs::read(&waiting[1]).unwrap(), b"%PDF-1.7 a report");
        assert_eq!(std::fs::read(&waiting[2]).unwrap(), png(1280, 800));

        // A path is only ever looked up in the computer: a file of this machine's isn't found
        // there, and nothing of it is read or sent.
        let mine = dir.join("the person's.txt");
        std::fs::write(&mine, "the person's own").unwrap();
        for path in [mine.display().to_string(), format!("../../../..{}", mine.display()), "/home/rivet/../../etc/shadow".to_string()] {
            assert_eq!(send_on(&c, &path), (format!("There's no file at {path} in your computer. A relative path is from your home folder."), true));
            assert!(fake.calls().contains(&format!("exec {id} sh -c {SEND_CHECK} sh {path} 1000 {SEND_STAGE}")), "asked in the computer");
        }
        assert_eq!(sent(&outbox).len(), 3);

        // Too large, by what the computer says and by what came out; a folder; no path.
        assert_eq!(send_on(&c, "big.bin"), ("big.bin is 30 MB, over the 1 KB a file sent into a conversation can be.".to_string(), true));
        assert_eq!(send_on(&c, "grown.bin"), ("grown.bin is 2 KB, over the 1 KB a file sent into a conversation can be.".to_string(), true));
        assert_eq!(send_on(&c, "Documents"), ("Documents isn't a file. send_file sends one file at a time, so pack a folder into an archive first.".to_string(), true));
        assert_eq!(send_on(&c, " "), ("send_file needs a path: a file in your computer, or screen for a picture of your screen.".to_string(), true));
        assert_eq!(sent(&outbox).len(), 3, "nothing refused is left waiting");
        assert_eq!(std::fs::read_dir(&outbox).unwrap().count(), 3, "nor half copied");

        // Ten a reply, until the program running the conversation takes them.
        for n in 4..=SEND_FILES {
            assert!(!send_on(&c, "chart.png").1, "file {n}");
        }
        assert_eq!(sent(&outbox).len(), SEND_FILES);
        let copies = fake.calls().iter().filter(|x| x.starts_with("copy_out")).count();
        assert_eq!(send_on(&c, "chart.png"), ("A reply carries 10 files at most, and this one has them. Send the rest with your next reply.".to_string(), true));
        assert_eq!(fake.calls().iter().filter(|x| x.starts_with("copy_out")).count(), copies, "the eleventh is never copied out");
        clear_sent(&outbox);
        assert!(sent(&outbox).is_empty());
        assert!(send_on(&c, "chart.png").0.ends_with("9 more can go with this reply."));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn send_file_is_off_when_the_person_blocks_it_and_missing_where_nothing_takes_what_it_sends() {
        let dir = scratch("send-off");
        let outbox = dir.join("outbox/ada");
        let on = |blocked: &[&str]| Settings { on: true, blocked: blocked.iter().map(|b| b.to_string()).collect(), ..Settings::default() };
        for off in [SEND, crate::OWN_TOOLS] {
            let fake = with_files();
            let c = Computer::at(fake.clone(), "home", "ada", on(&[off]), None).sending_to(Some((outbox.clone(), 1000)));
            assert!(!names(&ask(&c, json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"})).unwrap()).contains(&SEND.to_string()));
            assert!(!about(&c).contains(SEND), "and the Rivet isn't told it can");
            let ran = fake.calls().len();
            assert_eq!(send_on(&c, "chart.png"), (blocked(SEND), true));
            assert_eq!(fake.calls().len(), ran, "a blocked call reaches nothing in the computer: {:?}", fake.calls());
        }
        assert_eq!(Settings::whole(SEND), crate::OWN_TOOLS, "it's one of the computer's own tools, so it starts off when that group is off");

        // Its switch is listed with the computer's own tools.
        let saved = dir.join("computer-tools/ada");
        let c = Computer::at(with_files(), "home", "ada", on(&[]), None).sending_to(Some((outbox.clone(), 1000))).listing_to(Some(saved.clone()));
        ask(&c, json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"})).unwrap();
        let list = load_list(&saved).unwrap();
        let shown = list.iter().find(|t| t.name == SEND).unwrap();
        assert_eq!((shown.app.as_str(), shown.about.as_str()), ("", "Send a picture or file from your computer into the conversation you're answering."));

        // With the screen tool blocked, send_file sends no picture of the screen either.
        let c = Computer::at(with_files(), "home", "ada", on(&["screen"]), None).sending_to(Some((outbox.clone(), 1000)));
        assert_eq!(send_on(&c, "screen"), (blocked("screen"), true));
        assert!(!about(&c).contains("picture of your screen"));
        assert!(!send_on(&c, "chart.png").1, "a file still goes");

        // A computer with no screen sends files, and says so of the screen.
        clear_sent(&outbox);
        let plain = Computer::at(with_files(), "home", "ada", on(&[]), None).with_image(crate::Image::Plain).sending_to(Some((outbox.clone(), 1000)));
        let list = ask(&plain, json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"})).unwrap();
        assert_eq!(names(&list), ["run", "read_file", "write_file", SEND]);
        assert!(list["result"]["tools"][3]["description"].as_str().unwrap().starts_with("Send a file from your computer into the conversation you're answering."));
        assert_eq!(send_on(&plain, "screen"), ("Your computer has no screen to take a picture of. Send a file by its path.".to_string(), true));
        assert!(!send_on(&plain, "/tmp/report.pdf").1);

        // Where no program takes what's sent, there's no such tool.
        let none = Computer::at(with_files(), "home", "ada", on(&[]), None);
        assert!(!names(&ask(&none, json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"})).unwrap()).contains(&SEND.to_string()));
        assert_eq!(send_on(&none, "chart.png"), ("There's no tool called send_file here.".to_string(), true));
        assert!(!about(&none).contains(SEND));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn base64_matches_the_standard() {
        assert_eq!([base64(b""), base64(b"M"), base64(b"Ma"), base64(b"Man"), base64(&[0xfb, 0xff, 0xbf])], ["", "TQ==", "TWE=", "TWFu", "+/+/"]);
    }

    #[test]
    fn a_call_to_a_computer_that_cant_start_is_answered_in_plain_words() {
        let fake = std::sync::Arc::new(crate::fake::Fake::new());
        fake.fails_in_its_own_words();
        let c = Computer::at(fake.clone(), "home", "ada", Settings { on: true, ..Settings::default() }, None);
        fake.fail_next("create", "container-init binary not found on the host");
        let r = ask(&c, json!({"jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": {"name": "run", "arguments": {"command": "ls"}}})).unwrap();
        assert_eq!(r["result"]["isError"], true);
        assert_eq!(r["result"]["content"][0]["text"], "Your computer couldn't start. Tell the person that their server's owner needs to look at it. Fake said: container-init binary not found on the host");
    }

    fn with_browser() -> std::sync::Arc<crate::fake::Fake> {
        let fake = crate::fake::Fake::scripted(move |argv, input| {
            let given: Value = serde_json::from_slice(input.unwrap_or_default()).unwrap_or(Value::Null);
            let say = |v: Value| crate::Ran { code: Some(0), output: format!("{v}\n") };
            match argv {
                ["rivet-computer-session", "browser", "open"] if given["url"] == "https://nowhere.example" => crate::Ran { code: Some(1), output: "https://nowhere.example couldn't be opened: no site was found by that name (net::ERR_NAME_NOT_RESOLVED).\n".into() },
                ["rivet-computer-session", "browser", "open"] => say(json!({"say": format!("Tab 1 of 1: Example\nAddress: {}\n\nMore information [1]", given["url"].as_str().unwrap_or_default())})),
                ["rivet-computer-session", "browser", "picture"] => say(json!({"say": "The page Example at https://example.com/", "file": ".cache/rivet-computer/page.png", "bytes": 33})),
                ["rivet-computer-session", "browser", "download"] => say(json!({"say": format!("Saved 2.0 KB in your home folder as Downloads/a.csv. (waited {})", given["timeout_secs"])})),
                ["rivet-computer-session", "browser", verb] => say(json!({"say": format!("did {verb} with {given}")})),
                ["rivet-computer-session", ..] => say(json!({"window": {"id": 7, "title": "New Tab - Chromium", "app_id": "chromium", "is_focused": true, "on_screen": {"x": 15, "y": 63, "width": 616, "height": 656}}, "started": null})),
                ["rivet-notes", "mcp"] => app_server("rivet-notes", &["search"], input),
                [_, "mcp"] => crate::Ran { code: Some(127), output: "not found".into() },
                ["du", ..] => crate::Ran { code: Some(0), output: "12\t/home/rivet\n".into() },
                _ => crate::Ran { code: Some(0), output: String::new() },
            }
        })
        .writing(|argv| if argv.get(2) == Some(&"picture") { vec![(".cache/rivet-computer/page.png".to_string(), png(1280, 800))] } else { Vec::new() });
        std::sync::Arc::new(fake)
    }

    #[test]
    fn the_browser_tools_are_a_group_of_their_own_and_run_in_the_computer() {
        let dir = std::env::temp_dir().join(format!("rivet-computer-browser-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let saved = dir.join("computer-tools/ada");
        let fake = with_browser();
        let c = Computer::at(fake.clone(), "home", "browser-ada", Settings { on: true, ..Settings::default() }, None).listing_to(Some(saved.clone()));
        let call = |c: &Computer, name: &str, arguments: Value| ask(c, json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": name, "arguments": arguments}})).unwrap()["result"].clone();
        let listed = ask(&c, json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"})).unwrap();
        let want: Vec<&str> = ["run", "read_file", "write_file", "screenshot"].into_iter().chain(SCREEN_TOOLS).chain(BROWSER_TOOLS).chain(["notes_search"]).collect();
        assert_eq!(names(&listed), want, "after the screen's, before the apps'");
        let group: Vec<String> = load_list(&saved).unwrap().into_iter().filter(|t| t.app == BROWSER_APP).map(|t| t.name).collect();
        assert_eq!(group, BROWSER_TOOLS, "the switches show them as Web browser");
        assert!(BROWSER_TOOLS.iter().all(|t| Settings::whole(t) == crate::BROWSER_GROUP) && Settings::whole("browser_something_new") == crate::BROWSER_GROUP);
        let open_app = listed["result"]["tools"].as_array().unwrap().iter().find(|t| t["name"] == "open_app").unwrap().clone();
        assert!(open_app["inputSchema"]["properties"]["program"]["enum"].as_array().unwrap().contains(&json!("chromium")), "open_app opens the browser too");

        let r = call(&c, "browser_open", json!({"url": "https://example.com"}));
        assert_eq!((r["content"][0]["text"].as_str(), r["isError"].as_bool()), (Some("Tab 1 of 1: Example\nAddress: https://example.com\n\nMore information [1]"), Some(false)));
        assert!(fake.calls().iter().any(|x| x.ends_with(" rivet-computer-session browser open")), "run by the session program in the computer: {:?}", fake.calls());
        assert_eq!(call(&c, "browser_fill", json!({"number": 3, "text": "rivets", "submit": true}))["content"][0]["text"], format!("did fill with {}", json!({"number": 3, "text": "rivets", "submit": true})));
        let r = call(&c, "browser_open", json!({"url": "https://nowhere.example"}));
        assert_eq!((r["content"][0]["text"].as_str(), r["isError"].as_bool()), (Some("https://nowhere.example couldn't be opened: no site was found by that name (net::ERR_NAME_NOT_RESOLVED)."), Some(true)));
        let r = call(&c, "browser_picture", json!({}));
        assert_eq!((r["content"][0]["type"].as_str(), r["content"][0]["mimeType"].as_str()), (Some("image"), Some("image/png")));
        assert_eq!(r["content"][1]["text"], "The page Example at https://example.com/, 1280×800.");
        assert_eq!(call(&c, "browser_download", json!({"url": "https://example.com/a.csv", "timeout_secs": 9000}))["content"][0]["text"], "Saved 2.0 KB in your home folder as Downloads/a.csv. (waited 9000)");
        let r = call(&c, "open_app", json!({"program": "chromium", "open": "https://example.com"}));
        assert_eq!(r["content"][0]["text"], "Opened Chromium: Window 7, New Tab - Chromium (chromium), focused, at x 15, y 63, 616×656.");
        assert!(fake.calls().iter().any(|x| x.ends_with(" rivet-computer-session open chromium https://example.com")), "{:?}", fake.calls());
        let about = about(&c);
        assert!(about.contains("It has a web browser, Chromium.") && about.contains("browser_open"), "{about}");

        // With no network, a page that didn't open says why once more.
        let offline = Computer::at(fake.clone(), "home", "browser-ada", Settings { on: true, network: false, ..Settings::default() }, None);
        assert_eq!(call(&offline, "browser_open", json!({"url": "https://nowhere.example"}))["content"][0]["text"], "https://nowhere.example couldn't be opened: no site was found by that name (net::ERR_NAME_NOT_RESOLVED). Your computer has no network, so only pages inside it open.");
        assert!(super::about(&offline).contains("It has no network, so the browser opens only pages inside your computer."));

        // The whole group off: none is listed, each is refused, open_app doesn't offer the
        // browser, and the Rivet is told. One tool off leaves the rest.
        let off = Computer::at(fake.clone(), "home", "browser-ada", Settings { on: true, blocked: vec![crate::BROWSER_GROUP.into()], ..Settings::default() }, None);
        let listed = ask(&off, json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"})).unwrap();
        assert!(names(&listed).iter().all(|n| !n.starts_with("browser_")), "{:?}", names(&listed));
        let open_app = listed["result"]["tools"].as_array().unwrap().iter().find(|t| t["name"] == "open_app").unwrap().clone();
        assert!(!open_app["inputSchema"]["properties"]["program"]["enum"].as_array().unwrap().contains(&json!("chromium")));
        let ran = fake.calls().len();
        assert_eq!(call(&off, "browser_open", json!({"url": "https://example.com"}))["content"][0]["text"], blocked("browser_open"));
        assert!(call(&off, "open_app", json!({"program": "chromium"}))["content"][0]["text"].as_str().unwrap().starts_with("There's no app with a window called chromium here."));
        assert_eq!(fake.calls().len(), ran, "nothing ran in the computer");
        assert!(super::about(&off).contains("the person turned your web browser tools off") && !super::about(&off).contains("browser_open"));
        let one = Computer::at(fake.clone(), "home", "browser-ada", Settings { on: true, blocked: vec!["browser_download".into()], ..Settings::default() }, None);
        let left: Vec<String> = names(&ask(&one, json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"})).unwrap()).into_iter().filter(|n| n.starts_with("browser_")).collect();
        assert_eq!(left, BROWSER_TOOLS[..9]);

        // The plain image has no browser.
        let plain = Computer::at(fake.clone(), "home", "browser-ada", Settings { on: true, ..Settings::default() }, None).with_image(crate::Image::Plain);
        assert!(names(&ask(&plain, json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"})).unwrap()).iter().all(|n| !n.starts_with("browser_")));
        assert!(call(&plain, "browser_open", json!({"url": "https://example.com"}))["content"][0]["text"].as_str().unwrap().contains("no tool called browser_open"));
        assert!(!super::about(&plain).contains("browser"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn while_a_person_has_taken_over_the_screen_the_browser_tools_wait_too() {
        let fake = with_browser();
        let c = Computer::at(fake.clone(), "home", "browser-taken", Settings { on: true, ..Settings::default() }, None);
        let call = |name: &str, arguments: Value| ask(&c, json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": name, "arguments": arguments}})).unwrap()["result"].clone();
        c.take_over(true).unwrap();
        for name in BROWSER_TOOLS {
            let r = call(name, json!({"url": "https://example.com", "number": 1, "text": "x", "tab": 1}));
            assert_eq!((r["content"][0]["text"].as_str(), r["isError"].as_bool()), (Some(TAKEN), Some(true)), "{name}");
        }
        assert!(TAKEN.contains("any of your tools") && !TAKEN.contains("still work"), "the Rivet isn't told some of its tools carry on");
        assert!(screen_runs(&fake).is_empty(), "nothing ran in the computer: {:?}", fake.calls());
        assert_eq!(call("run", json!({"command": "ls"}))["content"][0]["text"], TAKEN, "run waits too");
        c.take_over(false).unwrap();
        assert_eq!(call("run", json!({"command": "ls"}))["isError"], false, "and works again once it's handed back");
        assert_eq!(call("browser_back", json!({}))["content"][0]["text"], "did back with {}");
    }

    #[test]
    fn a_computer_whose_home_folder_grows_past_its_limit_is_stopped_and_the_rivet_told() {
        let size = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(100));
        let fake = {
            let size = size.clone();
            std::sync::Arc::new(crate::fake::Fake::scripted(move |argv, _| match argv {
                ["du", ..] => crate::Ran { code: Some(0), output: format!("{}\t/home/rivet\n", size.load(Ordering::Relaxed)) },
                ["bash", "-lc", "fallocate -l 3G big"] => {
                    size.store(3 * 1024 + 100, Ordering::Relaxed);
                    crate::Ran { code: Some(0), output: String::new() }
                }
                _ => crate::Ran { code: Some(0), output: "done".into() },
            }))
        };
        let c = Computer::at(fake.clone(), "home", "disk", Settings { on: true, disk_gb: 2, ..Settings::default() }, None).with_image(crate::Image::Plain);
        let call = |name: &str, arguments: Value| ask(&c, json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": name, "arguments": arguments}})).unwrap()["result"].clone();
        assert_eq!(call("run", json!({"command": "ls"}))["content"].as_array().unwrap().len(), 1, "within its limit, nothing is said");
        assert_eq!(c.state(), crate::State::Awake);
        let r = call("run", json!({"command": "fallocate -l 3G big"}));
        assert_eq!(r["content"][1]["text"], "[Your home folder is over its 2 GB limit, so your computer was stopped. Delete files before writing more.]");
        assert_eq!(c.state(), crate::State::Asleep, "which stops whatever was still writing");
        assert_eq!(call("write_file", json!({"path": "a", "content": "b"}))["content"][0]["text"], "Your home folder is over its 2 GB limit. Delete files before writing more.", "the next call wakes it, and a write is refused");
        size.store(100, Ordering::Relaxed);
        assert_eq!(call("run", json!({"command": "rm big"}))["content"].as_array().unwrap().len(), 1);
        assert_eq!(c.state(), crate::State::Awake, "once it's back within its limit it stays up");
        size.store(5000, Ordering::Relaxed);
        assert!(c.stop_if_over() && c.state() == crate::State::Asleep, "a computer found over its limit between calls is stopped too");
        assert_eq!((c.over_disk(), c.state()), (None, crate::State::Asleep), "and an asleep one isn't woken to be measured");
    }

    #[test]
    fn a_call_without_a_runtime_fails_in_words() {
        let c = nowhere();
        let r = ask(&c, json!({"jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": {"name": "run", "arguments": {"command": "ls"}}})).unwrap();
        assert_eq!(r["result"]["isError"], true);
        assert_eq!(r["result"]["content"][0]["text"], crate::MISSING);
        let r = ask(&c, json!({"jsonrpc": "2.0", "id": 5, "method": "tools/call", "params": {"name": "rm_rf", "arguments": {}}})).unwrap();
        assert!(r["result"]["content"][0]["text"].as_str().unwrap().contains("no tool called rm_rf"));
    }
}
