//! Rivet Recap: records meetings on this computer, the microphone and what the computer plays as
//! two tracks, with notes typed as it records. It never joins a meeting or sends anything to one.
//! The tray process (`daemon`) records; the window (`gui`) starts and stops recordings and keeps
//! the notes. The design, and what comes next, is in docs/recap.md.

#![forbid(unsafe_code)]

mod daemon;
mod gui;
mod ipc;
mod keys;
mod meeting;
mod note;
mod people;
mod prefs;
mod settings;
mod shell;
mod speakers;
mod transcribe;
mod trayicon;

use std::path::PathBuf;
use std::process::ExitCode;

use serde_json::json;

const HELP: &str = "Rivet Recap: record meetings on this computer and keep notes as they happen

Usage:
  rivet-recap                  Open the window (and start the tray if it isn't running)
  rivet-recap --tray           Only the tray: it records, and the window talks to it
  rivet-recap record [TITLE]   Start recording a meeting
  rivet-recap stop             Stop recording and keep the meeting
  rivet-recap status           Say whether a meeting is recording
  rivet-recap shell-plugin     Rivet Shell's Recap plugin (the shell starts it)
  rivet-recap list             Print the meetings kept, a line each
  rivet-recap --install-desktop-entry
                               Add Rivet Recap to the app launcher (for this user)
  rivet-recap -h, --help       This help
  rivet-recap -V, --version    The version

Recap records your microphone and what this computer plays, as two tracks, through PipeWire.
Meetings are kept in ~/.local/share/rivet-recap/meetings.";

fn fail(e: impl std::fmt::Display) -> ExitCode {
    eprintln!("rivet-recap: {e}");
    ExitCode::FAILURE
}

fn install_desktop_entry() -> Result<PathBuf, String> {
    rivet_xdg::install::refuse_dev("a launcher entry")?;
    let exe = std::env::current_exe().map_err(|e| format!("couldn't find this program: {e}"))?;
    let data = rivet_xdg::places::data_home();
    let entry = data.join("applications/rivet-recap.desktop");
    let icon = data.join("icons/hicolor/scalable/apps/rivet-recap.svg");
    let symbolic = data.join("icons/hicolor/symbolic/apps");
    let style = rivet_look::style::desktop();
    let text = include_str!("../data/rivet-recap.desktop").replace("Exec=rivet-recap", &format!("Exec=\"{}\"", exe.display()));
    let files = [
        (entry.clone(), text.as_str()),
        (icon, gui::ICON.desktop()),
        (symbolic.join("rivet-recap-symbolic.svg"), trayicon::Shown::Idle.source_in(style)),
        (symbolic.join("rivet-recap-recording-symbolic.svg"), trayicon::Shown::Recording.source_in(style)),
        (symbolic.join("rivet-recap-transcribing-symbolic.svg"), trayicon::Shown::Transcribing.source_in(style)),
    ];
    for (p, body) in &files {
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        std::fs::write(p, body).map_err(|e| format!("couldn't write {}: {e}", p.display()))?;
    }
    let _ = std::process::Command::new("update-desktop-database").arg(data.join("applications")).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status();
    if settings::Settings::load().tray {
        settings::set_autostart(true)?;
    }
    Ok(entry)
}

fn say(st: &ipc::Status) {
    match &st.recording {
        Some(n) => {
            println!("Recording {}, {}", n.title, meeting::clock(n.seconds as i64));
            for t in &n.tracks {
                if !t.problem.is_empty() {
                    println!("  {}: {}", t.label, t.problem);
                }
            }
        }
        None => println!("Not recording"),
    }
    if let Some(p) = &st.problem {
        eprintln!("{p}");
    }
}

/// Ask the tray, starting it first if it isn't running.
pub(crate) fn ask(req: serde_json::Value) -> Result<ipc::Status, String> {
    if !ipc::running() {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        rivet_xdg::launch::spawn(&exe, &["--tray".into()])?;
        for _ in 0..30 {
            if ipc::running() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    }
    ipc::ask(req)
}

/// Where crash reports go, and what the notice after one says.
pub const CRASH: rivet_xdg::crash::App = rivet_xdg::crash::App { name: "Rivet Recap", id: "recap", state: "rivet-recap", version: env!("CARGO_PKG_VERSION"), repo: env!("CARGO_PKG_REPOSITORY") };

fn main() -> ExitCode {
    rivet_kit::mem::alloc::setup();
    rivet_xdg::crash::install(CRASH);
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut screenshot = None;
    if let Some(i) = args.iter().position(|a| a == "--screenshot") {
        args.remove(i);
        if i < args.len() {
            screenshot = Some(PathBuf::from(args.remove(i)));
        }
    }
    let mut record = false;
    match args.first().map(String::as_str) {
        Some("-h" | "--help" | "help") => {
            println!("{HELP}");
            return ExitCode::SUCCESS;
        }
        Some("-V" | "--version" | "version") => {
            println!("rivet-recap {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        Some("--install-desktop-entry") => {
            return match install_desktop_entry() {
                Ok(p) => {
                    println!("Added {}", p.display());
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            };
        }
        Some("--tray" | "tray") => return daemon::run(),
        Some("shell-plugin") => return shell::run(),
        Some("--tray-icons") => {
            return match trayicon::shots(&PathBuf::from(args.get(1).map(String::as_str).unwrap_or("."))) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => fail(e),
            };
        }
        Some("record") => {
            if !settings::Settings::load().notice_seen {
                println!("Recording laws differ by place, and some require everyone on the call to agree. Tell the people on the call that you're recording.");
                let mut s = settings::Settings::load();
                s.notice_seen = true;
                s.save();
            }
            return match ask(json!({"do": "record", "title": args[1..].join(" ")})) {
                Ok(st) => {
                    say(&st);
                    if st.recording.is_some() { ExitCode::SUCCESS } else { ExitCode::FAILURE }
                }
                Err(e) => fail(e),
            };
        }
        Some("stop") => {
            return match ipc::ask(json!({"do": "stop"})) {
                Ok(st) => {
                    if let Some(d) = &st.last {
                        println!("Kept {}", d.display());
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            };
        }
        Some("status") => {
            return match ipc::ask(json!({"do": "status"})) {
                Ok(st) => {
                    say(&st);
                    ExitCode::SUCCESS
                }
                Err(_) => {
                    println!("Not recording");
                    ExitCode::SUCCESS
                }
            };
        }
        Some("list") => {
            let now = chrono::Local::now().timestamp();
            for m in meeting::list(&meeting::root()) {
                println!("{}\t{}\t{}\t{}", m.started_local().format("%Y-%m-%d %H:%M"), meeting::length_words(m.length(now)), m.state.label(), m.title);
            }
            return ExitCode::SUCCESS;
        }
        Some("--record") => record = true,
        Some(other) => return fail(format!("unknown option {other:?} (see --help)")),
        None => {}
    }
    if screenshot.is_some() {
        rivet_xdg::crash::NO_WRITE.store(true, std::sync::atomic::Ordering::Relaxed);
        meeting::NO_SAVE.store(true, std::sync::atomic::Ordering::Relaxed);
        let size = std::env::var("RIVET_SHOT_SIZE").ok().and_then(|v| {
            let (w, h) = v.split_once('x')?;
            Some([w.parse().ok()?, h.parse().ok()?])
        });
        rivet_kit::headless::run(size.unwrap_or([900.0, 620.0]), move |cc| Box::new(gui::RecapApp::new(cc, screenshot, false)));
        return ExitCode::SUCCESS;
    }
    let glass = rivet_kit::glass::see_through("rivet-recap");
    let mut viewport = eframe::egui::ViewportBuilder::default().with_title("Rivet Recap").with_app_id("rivet-recap").with_inner_size([900.0, 620.0]).with_min_inner_size([480.0, 380.0]).with_transparent(glass);
    if let Some(icon) = rivet_look::app_icon::start(&gui::ICON) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions { viewport, persist_window: false, ..Default::default() };
    rivet_kit::gui_libs::require();
    match eframe::run_native(
        "Rivet Recap",
        options,
        Box::new(move |cc| {
            let app: Box<dyn eframe::App> = Box::new(gui::RecapApp::new(cc, None, record));
            Ok(if glass { rivet_kit::glass::clear(app) } else { app })
        }),
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => fail(format!("couldn't open the window: {e}")),
    }
}
