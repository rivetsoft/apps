//! Riveting: the window on your Rivets. The room they share, and the tasks they are doing.
//! Early alpha, held back from release.
//!
//! The roster, the room and the board are [`desk`]. A Rivet answers through [`talk`], which
//! runs that Rivet's engine (`crates/rivet-engine`) on a thread of its own. [`team`] runs the
//! room: who answers, the hand-offs between Rivets, and the cards they move ([`board`]).
//! What each Rivet and the room remember is [`memory`], plain Markdown files.

mod board;
mod desk;
mod face;
mod gui;
mod memory;
mod memory_view;
mod prefs;
mod settings;
mod talk;
mod team;

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

const HELP: &str = "Riveting: read the room your Rivets share, and the tasks they are doing

Usage:
  riveting                          Open the window
  riveting say [--model MODEL] [--reasoning] [--hops N] MESSAGE
                                    Send MESSAGE to your room with no window, print each
                                    answer after the Rivet's name, then the board. Rivets
                                    named with @ in an answer answer too, up to N hand-offs
                                    (6 at most, and by default). --reasoning also prints what
                                    each Rivet thought first. Only what the Rivets add to
                                    their memory and the room's is saved.
  riveting --screenshot FILE        Draw the window to a PNG and quit
  riveting --install-desktop-entry  Add Riveting to the app launcher (for this user)
  riveting -h, --help               This help
  riveting -V, --version            The version

Early alpha, held back from release. Screenshot runs use sample data and never save settings.";

fn install_desktop_entry() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| format!("couldn't find this program: {e}"))?;
    let data = rivet_xdg::places::data_home();
    let entry = data.join("applications/riveting.desktop");
    let icon = data.join("icons/hicolor/scalable/apps/riveting.svg");
    let text = include_str!("../data/riveting.desktop").replace("Exec=riveting", &format!("Exec=\"{}\"", exe.display()));
    for (p, body) in [(&entry, text.as_str()), (&icon, gui::ICON_SVG)] {
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        std::fs::write(p, body).map_err(|e| format!("couldn't write {}: {e}", p.display()))?;
    }
    let _ = std::process::Command::new("update-desktop-database").arg(data.join("applications")).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status();
    Ok(entry)
}

/// `riveting say`: one message to the room, run as the window runs it: the Rivets it names or
/// the lead answer, and any Rivet they name with @ answers after them, up to the hand-off
/// limit. Each line is printed as it is finished, then the board. It reads the person's own
/// Riveting settings, room and board, and saves none of them: only the memory files change. With no Rivets yet, the sample room
/// answers. Reasoning is left out unless `--reasoning` asks for it, and then it is a line of
/// its own, `Name (thinking): …`, before the answer.
fn say(args: &[String]) -> ExitCode {
    let mut model = None;
    let mut show_reasoning = false;
    let mut hops = team::HOPS;
    let mut words = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--model" {
            model = it.next().cloned();
        } else if a == "--reasoning" {
            show_reasoning = true;
        } else if a == "--hops" {
            match it.next().and_then(|n| n.parse().ok()).filter(|n| *n <= team::HOPS) {
                Some(n) => hops = n,
                None => return fail(format!("--hops needs a number from 0 to {}", team::HOPS)),
            }
        } else {
            words.push(a.as_str());
        }
    }
    let text = words.join(" ");
    if text.trim().is_empty() {
        return fail("say needs a message");
    }
    let settings = settings::Settings::load();
    let mut desk = if settings.desk.visible().next().is_none() { desk::Desk::sample() } else { settings.desk.clone() };
    let first = desk.visible().next().map(|r| r.id.clone());
    let pick = |r: &desk::Rivet| team::job_for(r, &settings.default_model, settings.stream_replies, model.as_deref());
    let mut room = team::Team::new(None);
    room.limit = hops;
    let from = desk.room.lines.len();
    if let Err(why) = room.send(&mut desk, &text, first.as_deref(), &pick) {
        return fail(why);
    }
    let mut out = std::io::stdout();
    for line in &desk.room.lines[from..] {
        if line.state != desk::LineState::Working {
            print_line(&mut out, line, show_reasoning);
        }
    }
    while room.busy() {
        let Some(notices) = room.wait(&mut desk, &pick, std::time::Duration::from_secs(600)) else {
            room.stop(&mut desk);
            return fail("no Rivet said anything for 10 minutes, so the room stopped");
        };
        for n in notices {
            match n {
                team::Notice::Ended(i) => print_line(&mut out, &desk.room.lines[i], show_reasoning),
                team::Notice::Refused(name, detail) => eprintln!("[{name} asked to run {detail}. It didn't run.]"),
                team::Notice::Token(_, ask) => {
                    room.stop(&mut desk);
                    return fail(format!("{} Open Riveting to give it.", ask.sentence));
                }
                team::Notice::Missing(..) => {}
            }
        }
    }
    let _ = write!(out, "{}", board_text(&desk));
    ExitCode::SUCCESS
}

/// One finished line for `riveting say`: `Name: text`, with `Name (thinking): …` first when
/// asked for. A line from the room itself is in brackets.
fn print_line(out: &mut impl Write, line: &desk::Line, show_reasoning: bool) {
    let name = &line.speaker;
    if name.is_empty() {
        let _ = writeln!(out, "[{}]", line.text);
    } else {
        if show_reasoning && !line.reasoning.trim().is_empty() {
            let _ = writeln!(out, "{name} (thinking): {}", line.reasoning.trim());
        }
        if !line.text.is_empty() {
            let _ = writeln!(out, "{name}: {}", line.text.trim());
        }
    }
    let _ = out.flush();
}

/// The board as text: each column with its cards, and who has each.
fn board_text(desk: &desk::Desk) -> String {
    let mut s = String::from("\nBoard:\n");
    if desk.tasks.is_empty() {
        s.push_str("  No tasks.\n");
    }
    for state in desk::TaskState::ALL {
        for t in desk.tasks.iter().filter(|t| t.state == state) {
            s.push_str(&format!("  {}: {} ({})\n", state.label(), t.title, t.rivet));
        }
    }
    s
}

fn fail(e: impl std::fmt::Display) -> ExitCode {
    eprintln!("riveting: {e}");
    ExitCode::FAILURE
}

fn main() -> ExitCode {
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
        let size = std::env::var("RIVET_SHOT_SIZE").ok().and_then(|v| {
            let (w, h) = v.split_once('x')?;
            Some([w.parse().ok()?, h.parse().ok()?])
        });
        rivet_kit::headless::run(size.unwrap_or([1100.0, 720.0]), move |cc| Box::new(gui::App::new(cc, screenshot)));
        return ExitCode::SUCCESS;
    }
    let mut viewport = eframe::egui::ViewportBuilder::default().with_title("Riveting").with_app_id("riveting").with_inner_size([1100.0, 720.0]).with_min_inner_size([760.0, 480.0]);
    if let Some(img) = rivet_look::icons::render_svg(gui::ICON_SVG.as_bytes(), 128) {
        let rgba = img.pixels.iter().flat_map(|p| p.to_srgba_unmultiplied()).collect();
        viewport = viewport.with_icon(eframe::egui::IconData { rgba, width: 128, height: 128 });
    }
    let options = eframe::NativeOptions { viewport, persist_window: false, ..Default::default() };
    match eframe::run_native("Riveting", options, Box::new(|cc| Ok(Box::new(gui::App::new(cc, None))))) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => fail(format!("couldn't open the window: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::{board_text, print_line};
    use crate::desk::{Desk, Line, LineState};

    fn printed(line: Line, show_reasoning: bool) -> String {
        let mut out = Vec::new();
        print_line(&mut out, &line, show_reasoning);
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
    fn say_prints_the_rooms_own_lines_and_failures() {
        assert_eq!(printed(Line { state: LineState::Note, ..Line::said("", "Paused: the Rivets went back and forth 6 times.") }, false), "[Paused: the Rivets went back and forth 6 times.]\n");
        assert_eq!(printed(Line { state: LineState::Failed, ..Line::said("Nova", "Grok stopped. Send the message again.") }, false), "Nova: Grok stopped. Send the message again.\n");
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
}
