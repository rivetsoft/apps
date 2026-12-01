//! Riveting: the window on your Rivets. The room they share, and the tasks they are doing.
//! Early alpha, held back from release.
//!
//! The roster, the room and the board are [`desk`]. A Rivet answers through [`talk`], which
//! runs that Rivet's engine (`crates/rivet-engine`) on a thread of its own.

mod desk;
mod face;
mod gui;
mod prefs;
mod settings;
mod talk;

use std::path::PathBuf;
use std::process::ExitCode;

const HELP: &str = "Riveting: read the room your Rivets share, and the tasks they are doing

Usage:
  riveting                          Open the window
  riveting say [--model MODEL] [--reasoning] MESSAGE
                                    Send MESSAGE to your room and print each answer after the
                                    Rivet's name, with no window. --reasoning also prints what
                                    each Rivet thought first. Nothing is saved.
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

/// `riveting say`: one message, answered by the Rivets it names (or the lead) through the
/// same engine threads the window uses. It reads the person's own Riveting settings (their
/// Rivets, room and models) and saves nothing. With no Rivets yet, the sample room answers.
/// Each answer starts with the Rivet's name. Reasoning is left out unless `--reasoning` asks
/// for it, and then it is a line of its own, `Name (thinking): …`, before the answer.
fn say(args: &[String]) -> ExitCode {
    use talk::{Job, Talk};
    let mut model = None;
    let mut show_reasoning = false;
    let mut words = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--model" {
            model = it.next().cloned();
        } else if a == "--reasoning" {
            show_reasoning = true;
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
    let to = desk.addressed(&text, first.as_deref());
    if let Some(sentence) = to.unknown_sentence() {
        eprintln!("{sentence}");
    }
    if to.ids.is_empty() {
        return fail("no Rivet here to answer");
    }
    desk.room.lines.push(desk::Line::said(desk::PERSON, text));
    let (tx, rx) = std::sync::mpsc::channel();
    for id in to.ids {
        let Some(r) = desk.rivets.iter().find(|r| r.id == id).cloned() else { continue };
        let model = model.clone().unwrap_or(if r.model.is_empty() { settings.default_model.clone() } else { r.model.clone() });
        let engine = match talk::engine_for(&model) {
            Ok(e) => e,
            Err(why) => return fail(why),
        };
        let mode = if r.replies.streams(settings.stream_replies) { rivet_engine::ReplyMode::Stream } else { rivet_engine::ReplyMode::Wait };
        let job = Job { text: desk.prompt_for(&id), system: desk.system_for(&id), engine, mode, dir: rivet_xdg::places::data_home().join("riveting/rivets").join(&id), home: rivet_xdg::places::data_home().join("riveting/engines").join(&id) };
        let talk = Talk::spawn(id.clone(), tx.clone(), None);
        talk.say(job);
        if let Err(why) = print_reply(&mut std::io::stdout(), &r.name, show_reasoning, std::iter::from_fn(|| rx.recv().ok().map(|m| m.update))) {
            return fail(why);
        }
    }
    ExitCode::SUCCESS
}

/// Prints one Rivet's answer for `riveting say`: `Name: answer`, and with `show_reasoning`,
/// `Name (thinking): …` on a line of its own before it. A refused command goes to the error
/// output between them. Returns the sentence to show when the turn can't finish here.
fn print_reply(out: &mut impl std::io::Write, name: &str, show_reasoning: bool, updates: impl Iterator<Item = talk::Update>) -> Result<(), String> {
    use talk::Update;
    #[derive(PartialEq)]
    enum Open {
        Nothing,
        Thought,
        Answer,
    }
    // Starts a line of the given kind with the name, ending the line before it.
    let start = |out: &mut dyn std::io::Write, open: &mut Open, kind: Open| {
        if *open == kind {
            return;
        }
        if *open != Open::Nothing {
            let _ = writeln!(out);
        }
        let _ = match kind {
            Open::Thought => write!(out, "{name} (thinking): "),
            Open::Answer => write!(out, "{name}: "),
            Open::Nothing => Ok(()),
        };
        *open = kind;
    };
    let mut open = Open::Nothing;
    for update in updates {
        match update {
            Update::Text(s) => {
                start(out, &mut open, Open::Answer);
                let _ = write!(out, "{s}");
            }
            Update::Reasoning(s) if show_reasoning => {
                start(out, &mut open, Open::Thought);
                let _ = write!(out, "{s}");
            }
            Update::Reasoning(_) => {}
            Update::Done { text, reasoning } => {
                if show_reasoning && !reasoning.trim().is_empty() {
                    start(out, &mut open, Open::Thought);
                    let _ = write!(out, "{}", reasoning.trim());
                }
                start(out, &mut open, Open::Answer);
                let _ = writeln!(out, "{}", text.trim());
                let _ = out.flush();
                return Ok(());
            }
            Update::NeedsToken(ask) => return Err(format!("{} Open Riveting to give it.", ask.sentence)),
            Update::Missing(engine) => return Err(talk::install_sentence(engine)),
            Update::Refused(detail) => {
                start(out, &mut open, Open::Nothing);
                let _ = out.flush();
                eprintln!("[{name} asked to run {detail}. It didn't run.]");
            }
            Update::Failed(why) => return Err(why),
            Update::Stopped => return Err("Stopped.".into()),
        }
        let _ = out.flush();
    }
    Err("the engine thread ended".into())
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
    use super::print_reply;
    use crate::talk::Update;

    fn printed(show_reasoning: bool, updates: Vec<Update>) -> String {
        let mut out = Vec::new();
        print_reply(&mut out, "Nova", show_reasoning, updates.into_iter()).unwrap();
        String::from_utf8(out).unwrap()
    }

    fn streamed() -> Vec<Update> {
        vec![Update::Reasoning("Looking".into()), Update::Reasoning(" around".into()), Update::Text("Hel".into()), Update::Text("lo".into()), Update::Done { text: String::new(), reasoning: String::new() }]
    }

    #[test]
    fn say_leaves_reasoning_out_and_names_the_rivet() {
        assert_eq!(printed(false, streamed()), "Nova: Hello\n");
        assert_eq!(printed(false, vec![Update::Done { text: "Hello".into(), reasoning: "Looking".into() }]), "Nova: Hello\n");
    }

    #[test]
    fn say_reasoning_is_a_line_of_its_own() {
        assert_eq!(printed(true, streamed()), "Nova (thinking): Looking around\nNova: Hello\n");
        assert_eq!(printed(true, vec![Update::Done { text: "Hello".into(), reasoning: "Looking".into() }]), "Nova (thinking): Looking\nNova: Hello\n");
    }

    #[test]
    fn say_ends_the_line_before_a_refusal() {
        let updates = vec![Update::Text("Trying".into()), Update::Refused("rm notes.txt".into()), Update::Text("No luck".into()), Update::Done { text: String::new(), reasoning: String::new() }];
        assert_eq!(printed(false, updates), "Nova: Trying\nNova: No luck\n");
    }

    #[test]
    fn say_stops_with_a_sentence() {
        let mut out = Vec::new();
        assert_eq!(print_reply(&mut out, "Nova", false, vec![Update::Failed("Grok stopped. Send the message again.".into())].into_iter()), Err("Grok stopped. Send the message again.".into()));
        assert_eq!(print_reply(&mut out, "Nova", false, std::iter::empty()), Err("the engine thread ended".into()));
    }
}
