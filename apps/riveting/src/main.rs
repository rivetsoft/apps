//! Riveting: the window on your Rivets. A chat with each, the rooms they share, and the tasks
//! they are doing.
//! Early alpha, held back from release.
//!
//! The Rivets, their chats, the rooms and the board are [`desk`]. A Rivet answers through
//! [`talk`], which runs that Rivet's engine (`crates/rivet-engine`) on a thread of its own.
//! [`team`] runs the conversations: who answers, the messages and hand-offs between Rivets,
//! and the cards they move ([`board`]).
//! What each Rivet and each room remember is [`memory`], plain Markdown files.

#![forbid(unsafe_code)]

mod add;
mod app_events;
mod board_view;
mod change_view;
mod cloud_board;
mod cloud_view;
mod computer_tools_view;
mod computer_view;
mod details;
mod emoji;
mod face;
mod files_view;
mod gui;
mod integrations_view;
mod keys;
mod late_view;
mod markdown;
mod memory_view;
mod model_picker;
mod offer_view;
mod pictures;
mod prefs;
mod profile;
mod provider_view;
mod remote;
mod routines_view;
mod screen;
mod screen_view;
mod search;
mod server_computer_view;
mod server_files;
mod server_say;
mod service_view;
mod settings;
mod shared_view;
mod team_view;
mod terminal;
mod usage;

// Riveting's core is the rivet-team crate, which Burrow Bubble's server runs too. Its modules are
// used here under their own names.
use rivet_team::{desk, memory, providers, talk, team};

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

const HELP: &str = "Riveting: chat with your Rivets, alone or in rooms, and see the tasks they are doing

Usage:
  riveting                          Open the window
  riveting say [--to RIVET | --room ROOM] [--model MODEL] [--reasoning] [--hops N]
               [--server URL] MESSAGE
                                    Send MESSAGE with no window and print each answer after
                                    the Rivet's name, then the board. --to writes in that
                                    Rivet's chat, --room in that room; with neither, the
                                    first room, or the first Rivet's chat when there is no
                                    room. Messages between Rivets are printed too, up to N
                                    hand-offs (6 at most, and by default). --reasoning also
                                    prints what each Rivet thought first. Only what the
                                    Rivets add to their memory is saved. --server sends it
                                    to Rivets on a Burrow Bubble server instead, with the
                                    device token in BURROW_BUBBLE_TOKEN; there the server
                                    saves the conversation, and --model and --hops are
                                    the server's.
  riveting computer-mcp RIVET SETTINGS
                                    The tool server a Rivet's engine starts for its computer.
                                    Riveting runs it; there's no need to run it yourself.
  riveting integration-mcp RIVET SOCKET STAMP [COMPUTER]
                                    The tool server a Rivet's engine starts for its
                                    integrations. Riveting runs it; there's no need to run it
                                    yourself.
  riveting --screenshot FILE        Draw the window to a PNG and quit
  riveting --install-desktop-entry  Add Riveting to the app launcher (for this user)
  riveting -h, --help               This help
  riveting -V, --version            The version

Early alpha, held back from release. Screenshot runs use sample data and never save settings.";

fn install_desktop_entry() -> Result<PathBuf, String> {
    rivet_xdg::install::refuse_dev("a launcher entry")?;
    let exe = std::env::current_exe().map_err(|e| format!("couldn't find this program: {e}"))?;
    let data = rivet_xdg::places::data_home();
    let entry = data.join("applications/riveting.desktop");
    let icon = data.join("icons/hicolor/scalable/apps/riveting.svg");
    let text = include_str!("../data/riveting.desktop").replace("Exec=riveting", &format!("Exec=\"{}\"", exe.display()));
    for (p, body) in [(&entry, text.as_str()), (&icon, gui::ICON.desktop())] {
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        std::fs::write(p, body).map_err(|e| format!("couldn't write {}: {e}", p.display()))?;
    }
    let _ = std::process::Command::new("update-desktop-database").arg(data.join("applications")).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status();
    Ok(entry)
}

/// `riveting say`: one message, run as the window runs it, in a Rivet's chat or a room. Each
/// line is printed as it is finished, messages between Rivets included, then the board. It
/// reads the person's own Riveting settings and conversations, and saves none of them: only
/// the memory files change. Reasoning is left out unless `--reasoning` asks for it, and then
/// it is a line of its own, `Name (thinking): …`, before the answer.
fn say(args: &[String]) -> ExitCode {
    let mut model = None;
    let mut to = None;
    let mut room_name = None;
    let mut show_reasoning = false;
    let mut hops = team::HOPS;
    let mut server = None;
    let mut words = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--model" => model = it.next().cloned(),
            "--to" => to = it.next().cloned(),
            "--room" => room_name = it.next().cloned(),
            "--reasoning" => show_reasoning = true,
            "--server" => server = it.next().cloned(),
            "--hops" => match it.next().and_then(|n| n.parse().ok()).filter(|n| *n <= team::HOPS) {
                Some(n) => hops = n,
                None => return fail(format!("--hops needs a number from 0 to {}", team::HOPS)),
            },
            _ => words.push(a.as_str()),
        }
    }
    let text = words.join(" ");
    if text.trim().is_empty() {
        return fail("say needs a message");
    }
    if let Some(url) = server {
        if model.is_some() || hops != team::HOPS {
            return fail("--model and --hops aren't for --server: the server's Rivets use their own");
        }
        return match server_say::say(&url, to, room_name, show_reasoning, &text) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => fail(e),
        };
    }
    let settings = settings::Settings::load();
    let memories = settings::memories();
    if let Some(id) = &settings.migrated {
        memories.migrate_room(id);
    }
    let mut desk = settings.desk.clone();
    // As the window sets it, so attachments are read and what a Rivet sends from its computer
    // is kept with the conversation.
    desk.files = settings::data_dir().join("files");
    desk.twelve = rivet_team::routines::local_twelve();
    let conv = match (to, room_name) {
        (Some(name), _) => match desk.rivets.iter().find(|r| r.name.eq_ignore_ascii_case(name.trim_start_matches('@'))) {
            Some(r) => desk::Conv::Chat(r.id.clone()),
            None => return fail(format!("no Rivet is named {name}")),
        },
        (None, Some(name)) => match desk.rooms.iter().find(|r| r.name.eq_ignore_ascii_case(&name)) {
            Some(r) => desk::Conv::Room(r.id.clone()),
            None => return fail(format!("no room is named {name}")),
        },
        (None, None) => match (desk.rooms.first(), desk.visible().next()) {
            (Some(r), _) => desk::Conv::Room(r.id.clone()),
            (None, Some(r)) => desk::Conv::Chat(r.id.clone()),
            (None, None) => return fail("no Rivets yet. Open Riveting and add one"),
        },
    };
    let pick = |r: &desk::Rivet| {
        team::job_for(r, &settings.providers, settings.stream_replies, model.as_deref(), &settings::data_dir()).map(|mut job| {
            job.confine = kept_from_ai();
            job
        })
    };
    let mut room = team::Team::new(memories, None);
    room.limit = hops;
    let from = desk.lines(&conv).len();
    if let Err(why) = room.send(&mut desk, &conv, &text, &pick) {
        return fail(why);
    }
    let (mut out, mut err) = (std::io::stdout(), std::io::stderr());
    let mut failed = false;
    for i in from..desk.lines(&conv).len() {
        if desk.lines(&conv)[i].state != desk::LineState::Working {
            failed |= print_line(&mut out, &mut err, &desk, &conv, i, show_reasoning);
        }
    }
    while room.busy() {
        let Some(notices) = room.wait(&mut desk, &pick, std::time::Duration::from_secs(600)) else {
            room.stop(&mut desk, None);
            return fail("no Rivet said anything for 10 minutes, so it stopped");
        };
        for n in notices {
            match n {
                team::Notice::Ended(c, i) => failed |= print_line(&mut out, &mut err, &desk, &c, i, show_reasoning),
                team::Notice::Refused(name, detail) => eprintln!("[{name} asked to run {detail}. It didn't run.]"),
                team::Notice::Token(_, ask) => {
                    room.stop(&mut desk, None);
                    return fail(format!("{} Open Riveting to give it.", ask.sentence));
                }
                team::Notice::Missing(..) | team::Notice::Ran { .. } => {}
                team::Notice::Routine(rivet, _, a) => eprintln!("[{} suggested a routine, {}. Only you can add it, in Riveting's window.]", desk.rivet(&rivet).map_or("A Rivet", |r| r.name.as_str()), a.name),
                team::Notice::Integration(rivet, _, p) => eprintln!("[{} asked to add {} as an integration. Only you can add it, in Riveting's window.]", desk.rivet(&rivet).map_or("A Rivet", |r| r.name.as_str()), p.name),
                team::Notice::Change(rivet, _, id) => {
                    let Some(c) = desk.change(&id) else { continue };
                    if c.state == rivet_team::changes::State::Waiting {
                        eprintln!("[{} wants to {}. Only you can apply it, in Riveting's window.]", desk.rivet(&rivet).map_or("A Rivet", |r| r.name.as_str()), rivet_team::changes::describe(c, rivet_team::changes::Words::Asks));
                    }
                }
                team::Notice::Offer(rivet, _, id) => {
                    let name = desk.offers.iter().find(|o| o.id == id).map_or(String::new(), |o| o.new.name.clone());
                    eprintln!("[{} suggested a new Rivet, {name}. Only you can make it, in Riveting's window.]", desk.rivet(&rivet).map_or("A Rivet", |r| r.name.as_str()));
                }
            }
        }
    }
    let _ = write!(out, "{}", board_text(&desk));
    if failed { ExitCode::FAILURE } else { ExitCode::SUCCESS }
}

/// One finished line for `riveting say`: `Name: text`, with `Name (thinking): …` first when asked
/// for. A conversation's own line is in brackets; a Rivet messaging another shows the message,
/// and a line in a side conversation says who it is to. A line that failed is an error, not a
/// reply: it goes to `err` as `riveting: …`, and the return is true so `say` exits non-zero.
fn print_line(out: &mut impl Write, err: &mut impl Write, desk: &desk::Desk, conv: &desk::Conv, i: usize, show_reasoning: bool) -> bool {
    let Some(line) = desk.lines(conv).get(i) else { return false };
    if line.state == desk::LineState::Failed {
        let who = if line.speaker.is_empty() { String::new() } else { format!("{} couldn't answer: ", line.speaker) };
        let _ = writeln!(err, "riveting: {who}{}", line.text.trim());
        let _ = err.flush();
        return true;
    }
    let name = &line.speaker;
    let mut to = String::new();
    if let desk::Conv::Side(id) = conv
        && let Some(s) = desk.side(id)
    {
        let other = if desk.rivet(&s.from).is_some_and(|r| &r.name == name) { &s.to } else { &s.from };
        to = format!(" (to {})", desk.rivet(other).map(|r| r.name.as_str()).unwrap_or_default());
    }
    if name.is_empty() {
        let said = line.aside.as_ref().and_then(|a| desk.side(&a.side)?.lines.get(a.from)).map(|l| format!(": {}", l.text)).unwrap_or_default();
        let _ = writeln!(out, "[{}{said}]", line.text);
    } else {
        if show_reasoning && !line.reasoning.trim().is_empty() {
            let _ = writeln!(out, "{name}{to} (thinking): {}", line.reasoning.trim());
        }
        if !line.text.is_empty() {
            let _ = writeln!(out, "{name}{to}: {}", line.text.trim());
        }
    }
    let _ = out.flush();
    false
}

/// The board as text: each column with its cards and who has each, and after that a card's
/// priority and due date when it has them, with "late" on one past due.
fn board_text(desk: &desk::Desk) -> String {
    let clock = desk.time();
    let mut s = String::from("\nBoard:\n");
    if desk.tasks.is_empty() {
        s.push_str("  No tasks.\n");
    }
    for state in desk::TaskState::ALL {
        for t in desk.tasks.iter().filter(|t| t.state == state) {
            let mut more: Vec<String> = Vec::new();
            if t.priority != rivet_team::card::Priority::None {
                more.push(t.priority.name().to_string());
            }
            if let Some(due) = t.due {
                more.push(format!("due {}", due.said(clock.today())));
            }
            if t.late(clock.local) {
                more.push("late".into());
            }
            let more = if more.is_empty() { String::new() } else { format!(" [{}]", more.join(", ")) };
            s.push_str(&format!("  {}: {} ({}){more}\n", state.label(), t.title, t.rivet));
        }
    }
    s
}

fn fail(e: impl std::fmt::Display) -> ExitCode {
    eprintln!("riveting: {e}");
    ExitCode::FAILURE
}

/// Where crash reports go, and the issue form they're shared on.
/// What a Rivet's engine is kept from on this computer: the folders turned off for AI (a synced
/// vault, calendar or group), when there are any and the system can confine; otherwise it starts
/// as it always has.
pub(crate) fn kept_from_ai() -> Option<rivet_engine::Confine> {
    let hide = rivet_xdg::ai::marked();
    (!hide.is_empty()).then(|| rivet_engine::Confine { hide, required: false, ..Default::default() })
}

pub const CRASH: rivet_xdg::crash::App = rivet_xdg::crash::App { name: "Riveting", id: "riveting", state: "riveting", version: env!("CARGO_PKG_VERSION"), repo: env!("CARGO_PKG_REPOSITORY") };

/// `riveting computer-mcp RIVET SETTINGS`: the tool server a Rivet's engine starts for its
/// computer (`rivet_computer::mcp`), until the engine closes it.
fn computer_mcp(args: &[String]) -> ExitCode {
    let (Some(rivet), Some(record)) = (args.first(), args.get(1)) else {
        return fail("computer-mcp needs a Rivet and its computer's settings");
    };
    if !rivet_team::store::safe(rivet) {
        return fail(format!("{rivet:?} isn't a Rivet's id"));
    }
    let runtime = rivet_computer::Runtime::detect().unwrap_or(rivet_computer::Runtime::new(rivet_computer::Kind::Podman, "podman"));
    // What the Rivet sends with send_file is left in its outbox in the data folder, where the
    // window, which runs the conversation, takes it when the Rivet's turn ends.
    let outbox = (rivet_team::files::outbox(&settings::data_dir(), rivet), rivet_computer::mcp::SEND_MAX);
    let computer = rivet_computer::Computer::new(runtime, rivet, rivet_computer::Settings::parse(record)).listing_to(Some(rivet_team::store::computer_tools(&settings::data_dir(), rivet))).sending_to(Some(outbox));
    rivet_computer::mcp::serve(computer, std::io::stdin().lock(), std::io::stdout().lock());
    ExitCode::SUCCESS
}

/// `riveting integration-mcp RIVET SOCKET STAMP [COMPUTER]`: the tool server a Rivet's engine
/// starts for its integrations (`rivet_integrations::serve`), asking the window at SOCKET (`-`
/// for none) before a change. STAMP only makes the engine start again when the integrations
/// change. COMPUTER is the Rivet's computer's settings, when it has one: 1Password's
/// run_with_secrets and MCP servers on this computer run there.
fn integration_mcp(args: &[String]) -> ExitCode {
    let (Some(rivet), Some(socket)) = (args.first(), args.get(1)) else {
        return fail("integration-mcp needs a Rivet and the window's socket");
    };
    if !rivet_team::store::safe(rivet) {
        return fail(format!("{rivet:?} isn't a Rivet's id"));
    }
    let socket = (socket != "-").then(|| rivet_integrations::ask::Door::new(PathBuf::from(socket), None));
    let all = rivet_integrations::record::load(&rivet_integrations::record::path());
    let mut server = rivet_integrations::serve::Server::new(rivet, all, Box::new(rivet_integrations::secrets::Keyring), socket);
    if let Some(settings) = args.get(3).map(|r| rivet_computer::Settings::parse(r)).filter(|s| s.on)
        && let Some(runtime) = rivet_computer::Runtime::detect()
    {
        let computer = rivet_computer::Computer::new(runtime, rivet, settings);
        let local = computer.clone();
        server = server.with_spawn(Box::new(move |command: &str, env: &[(String, String)]| local.spawn(&["bash", "-lc", command], env)));
        server = server.with_computer(Box::new(move |command: &str, env: &[(String, String)]| computer.exec_with(&["bash", "-lc", command], None, env, std::time::Duration::from_secs(600)).map(|ran| (ran.code, ran.output))));
    }
    server.serve(std::io::stdin().lock(), std::io::stdout().lock());
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    rivet_kit::mem::alloc::setup();
    // A bug that stops Riveting leaves a report on this computer (shown on the next start).
    rivet_xdg::crash::install(CRASH);
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut screenshot = None;
    if let Some(i) = args.iter().position(|a| a == "--screenshot") {
        args.remove(i);
        if i >= args.len() || args[i].is_empty() {
            return fail("--screenshot needs a file");
        }
        screenshot = Some(PathBuf::from(args.remove(i)));
    }
    match args.first().map(String::as_str) {
        Some("-h" | "--help" | "help") => {
            println!("{HELP}");
            return ExitCode::SUCCESS;
        }
        Some("-V" | "--version" | "version") => {
            println!("riveting {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        Some("say") => return say(&args[1..]),
        Some("computer-mcp") => return computer_mcp(&args[1..]),
        Some("integration-mcp") => return integration_mcp(&args[1..]),
        Some("--install-desktop-entry") => {
            return match install_desktop_entry() {
                Ok(p) => {
                    println!("Added {}", p.display());
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            };
        }
        Some(other) => return fail(format!("unknown option {other:?} (see --help)")),
        None => {}
    }
    if screenshot.is_some() {
        rivet_xdg::crash::NO_WRITE.store(true, std::sync::atomic::Ordering::Relaxed);
        let size = std::env::var("RIVET_SHOT_SIZE").ok().and_then(|v| {
            let (w, h) = v.split_once('x')?;
            Some([w.parse().ok()?, h.parse().ok()?])
        });
        rivet_kit::headless::run(size.unwrap_or([1100.0, 720.0]), move |cc| Box::new(gui::App::new(cc, screenshot)));
        return ExitCode::SUCCESS;
    }
    let glass = rivet_kit::glass::see_through("riveting");
    let mut viewport = eframe::egui::ViewportBuilder::default().with_title("Riveting").with_app_id("riveting").with_inner_size([1100.0, 720.0]).with_min_inner_size([760.0, 480.0]).with_transparent(glass);
    if let Some(icon) = rivet_look::app_icon::start(&gui::ICON) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions { viewport, persist_window: false, ..Default::default() };
    rivet_kit::gui_libs::require();
    match eframe::run_native(
        "Riveting",
        options,
        Box::new(move |cc| {
            let app: Box<dyn eframe::App> = Box::new(gui::App::new(cc, None));
            Ok(if glass { rivet_kit::glass::clear(app) } else { app })
        }),
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => fail(format!("couldn't open the window: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::{board_text, print_line};
    use crate::desk::{Conv, Desk, Line, LineState};

    fn printed(line: Line, show_reasoning: bool) -> String {
        let mut desk = Desk::sample();
        let conv = Conv::Chat("kai".into());
        let i = desk.push(&conv, line).unwrap();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        assert!(!print_line(&mut out, &mut err, &desk, &conv, i, show_reasoning));
        assert!(err.is_empty());
        String::from_utf8(out).unwrap()
    }

    fn answer() -> Line {
        Line { reasoning: "Looking around".into(), ..Line::said("Nova", "Hello") }
    }

    #[test]
    fn say_leaves_reasoning_out_and_names_the_rivet() {
        assert_eq!(printed(answer(), false), "Nova: Hello\n");
    }

    #[test]
    fn say_reasoning_is_a_line_of_its_own() {
        assert_eq!(printed(answer(), true), "Nova (thinking): Looking around\nNova: Hello\n");
    }

    #[test]
    fn say_prints_the_conversations_own_lines() {
        assert_eq!(printed(Line::note("Paused: the Rivets went back and forth 6 times."), false), "[Paused: the Rivets went back and forth 6 times.]\n");
    }

    #[test]
    fn say_shows_a_failed_answer_as_an_error_and_not_a_reply() {
        let mut desk = Desk::sample();
        let conv = Conv::Chat("nova".into());
        let i = desk.push(&conv, Line { state: LineState::Failed, ..Line::said("Nova", "Grok doesn't offer the model grok-9. Pick another in Preferences.") }).unwrap();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        assert!(print_line(&mut out, &mut err, &desk, &conv, i, false), "a failure makes say exit non-zero");
        assert!(out.is_empty(), "nothing is printed as Nova's reply");
        assert_eq!(String::from_utf8(err).unwrap(), "riveting: Nova couldn't answer: Grok doesn't offer the model grok-9. Pick another in Preferences.\n");
    }

    #[test]
    fn say_prints_messages_between_rivets() {
        let desk = Desk::sample();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        print_line(&mut out, &mut err, &desk, &Conv::Chat("nova".into()), 2, false);
        print_line(&mut out, &mut err, &desk, &Conv::Side(desk.sides[0].id.clone()), 1, false);
        assert_eq!(String::from_utf8(out).unwrap(), "[Nova messaged Kai: Which of Lilia, Misi and Olmsted has a table for 8 at 7 on Saturday?]\nKai (to Nova): Lilia has a long table at 7. Misi is full, and Olmsted only does 6.\n");
    }

    #[test]
    fn say_prints_the_board_by_column() {
        let text = board_text(&Desk::sample());
        assert!(text.starts_with("\nBoard:\n"), "{text}");
        let working = text.find("Working: RSVP page (Milo)").unwrap();
        let done = text.find("Done: Shortlist three places (Nova)").unwrap();
        assert!(text.find("Needs you: Book the table (Nova)").unwrap() < done && working < done, "{text}");
        assert_eq!(board_text(&Desk::empty()), "\nBoard:\n  No tasks.\n");
    }

    #[test]
    fn say_prints_a_cards_priority_and_due_date() {
        use rivet_team::board::split;
        let mut desk = Desk { clock: Some(rivet_team::card::Clock::set(2026, 12, 5, 12, 0)), ..Desk::empty() };
        desk.add(crate::desk::NewRivet { name: "Ada".into(), title: "Invites".into(), ..Default::default() }).unwrap();
        let block = "```tasks\ntodo Ada: Write the invite | high | due Dec 10\ntodo Ada: Send the save-the-date | due Dec 3\ntodo Ada: Order the cake | due tomorrow 14:00\ntodo Ada: Pick a font\n```\n";
        desk.apply("Ada", "chat:ada", &split(block).blocks[0]);
        assert_eq!(board_text(&desk), "\nBoard:\n  To do: Write the invite (Ada) [high, due Dec 10]\n  To do: Send the save-the-date (Ada) [due Dec 3, late]\n  To do: Order the cake (Ada) [due tomorrow 14:00]\n  To do: Pick a font (Ada)\n");
    }
}
