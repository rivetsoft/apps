//! Rivet Mail: mail from IMAP and SMTP accounts, Google and Microsoft included, read as
//! conversations, kept on this computer to open at once and read offline.

#![forbid(unsafe_code)]

mod app;
mod keys;
mod mcp;
mod sample;
mod settings;
mod shell;
mod worker;

use std::path::PathBuf;
use std::process::ExitCode;

const HELP: &str = "Rivet Mail: read and send mail from your accounts, as conversations

Usage:
  rivet-mail                       Open the window
  rivet-mail mailto:ADDRESS        Open the window to write to that address
  rivet-mail --search WORDS        Open the window searching the mail for these words
  rivet-mail --open ACCOUNT FOLDER UID
                                   Open the window on the conversation of that message
  rivet-mail account [list]        The accounts
  rivet-mail sync                  Bring every account's new mail down now
  rivet-mail mcp                   Serve the mail to AI assistants as tools, over standard
                                   input and output (the Model Context Protocol)
  rivet-mail shell-plugin          Run as Rivet Shell's Mail plugin (the shell starts this)
  rivet-mail --install-desktop-entry
                                   Add Rivet Mail to the app launcher, and make it the
                                   app for email links (for this user)
  rivet-mail -h, --help            This help
  rivet-mail -V, --version         The version

Mail is kept in ~/.local/share/rivet-mail, a folder per account, so it opens at once and
reads offline. Passwords and sign-ins are kept in the desktop's keyring.";

/// The launcher entry and icon, in the user's data folder, running this program; and Rivet Mail
/// as the app for mailto: links.
fn install_desktop_entry() -> Result<PathBuf, String> {
    rivet_xdg::install::refuse_dev("a launcher entry")?;
    let exe = std::env::current_exe().map_err(|e| format!("couldn't find this program: {e}"))?;
    let data = rivet_xdg::places::data_home();
    let entry = data.join("applications/rivet-mail.desktop");
    let icon = data.join("icons/hicolor/scalable/apps/rivet-mail.svg");
    let text = include_str!("../data/rivet-mail.desktop").replace("Exec=rivet-mail", &format!("Exec=\"{}\"", exe.display()));
    for (p, body) in [(&entry, text.as_str()), (&icon, app::ICON.desktop())] {
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        std::fs::write(p, body).map_err(|e| format!("couldn't write {}: {e}", p.display()))?;
    }
    let _ = std::process::Command::new("update-desktop-database").arg(data.join("applications")).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status();
    let _ = rivet_xdg::launch::set_default_app("rivet-mail.desktop", "x-scheme-handler/mailto");
    Ok(entry)
}

/// Where crash reports go, and the issue form they're shared on.
pub const CRASH: rivet_xdg::crash::App = rivet_xdg::crash::App { name: "Rivet Mail", id: "mail", state: "rivet-mail", version: env!("CARGO_PKG_VERSION"), repo: env!("CARGO_PKG_REPOSITORY") };

fn main() -> ExitCode {
    rivet_kit::mem::alloc::setup();
    rivet_xdg::crash::install(CRASH);
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let screenshot = args.iter().position(|a| a == "--screenshot").and_then(|i| {
        args.remove(i);
        (i < args.len()).then(|| PathBuf::from(args.remove(i)))
    });
    match args.first().map(String::as_str) {
        Some("-h" | "--help" | "help") => {
            println!("{HELP}");
            return ExitCode::SUCCESS;
        }
        // --sample: what it says for the sample mail, once (for checks).
        Some("mcp") => return mcp::serve(),
        Some("shell-plugin") => return shell::run(args.get(1).is_some_and(|a| a == "--sample")),
        Some("-V" | "--version" | "version") => {
            println!("rivet-mail {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        Some("--install-desktop-entry") => {
            return match install_desktop_entry() {
                Ok(p) => {
                    println!("Added {}", p.display());
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("rivet-mail: {e}");
                    ExitCode::FAILURE
                }
            };
        }
        Some("account") => {
            for a in rivet_mailbox::account::list() {
                let how = match a.provider() {
                    Some(p) => format!("signed in at {}", p.name()),
                    None => format!("{} and {}", a.imap.host, a.smtp.host),
                };
                println!("{}  {} ({how})", a.id, a.email);
            }
            return ExitCode::SUCCESS;
        }
        Some("sync") => {
            let mut failed = false;
            for a in rivet_mailbox::account::list() {
                let mut cache = rivet_mailbox::Cache::open(&a.id);
                match rivet_mailbox::sync::sync(&a, &mut cache, settings::Settings::load().first_sync, &|_| {}) {
                    Ok(r) => {
                        println!("{}: {} new", a.email, r.new_mail.len());
                        for p in r.problems {
                            eprintln!("  {p}");
                        }
                    }
                    Err(e) => {
                        failed = true;
                        eprintln!("{}: {e}", a.email);
                    }
                }
            }
            return if failed { ExitCode::FAILURE } else { ExitCode::SUCCESS };
        }
        _ => {}
    }
    let start = app::Start::from_args(&args);
    if screenshot.is_some() {
        rivet_xdg::crash::NO_WRITE.store(true, std::sync::atomic::Ordering::Relaxed);
        // RIVET_SHOT_SIZE=WxH for documentation pictures (1200x760 by default).
        let size = std::env::var("RIVET_SHOT_SIZE").ok().and_then(|v| {
            let (w, h) = v.split_once('x')?;
            Some([w.parse().ok()?, h.parse().ok()?])
        });
        // RIVET_MAIL_SCENE=main (the default) | compose | compose-window | compose-new | compose-suggest |
        // compose-quote | compose-plain | compose-attach | compose-forgot | sending | reply-all | forward |
        // bulk | bulk-filter | bulk-suggest | bulk-people | bulk-matching | bulk-progress | bulk-undo | bulk-failed |
        // draft-restored | drafts | draft-resumed | send-failed | newsletter | attachment | search | tabs |
        // split | split-menu | setup |
        // setup-password | setup-google | empty | sample-NAME (a rendering sample, see sample.rs).
        // RIVET_MAIL_SHOW=pictures,quoted shows a sample's pictures and quoted history; reply opens
        // a reply to it.
        // RIVET_MAIL_PREFS=PAGE opens Preferences on a page; RIVET_MAIL_PREFS_SEARCH=WORDS types
        // them into its search.
        // RIVET_MAIL_REMOTE=ask|known|always selects Pictures from the internet.
        // RIVET_MAIL_REPLIES=window opens replies and forwards in a window of their own.
        // RIVET_MAIL_FOLDERS=many gives both sample accounts many folders, duplicates of Drafts,
        // Sent and Junk among them. Mail opens on All Inboxes in the main scene (and "combined").
        // RIVET_MAIL_CLICK=X,Y clicks there once the window has settled (a menu on the bar);
        // RIVET_MAIL_HOVER=X,Y holds the pointer there.
        rivet_kit::headless::run(size.unwrap_or([1200.0, 760.0]), move |cc| Box::new(app::MailApp::new(cc, start, screenshot, None)));
        return ExitCode::SUCCESS;
    }
    // One window: a later `rivet-mail mailto:…` hands its arguments to the window already open,
    // which writes the message.
    let inbox = match rivet_xdg::instance::claim("rivet-mail", &rivet_xdg::instance::Message::from_args(args.iter().cloned())) {
        rivet_xdg::instance::Claim::Handed => return ExitCode::SUCCESS,
        rivet_xdg::instance::Claim::First(inbox) => Some(inbox),
        rivet_xdg::instance::Claim::Alone => None,
    };
    let glass = rivet_kit::glass::see_through("rivet-mail");
    let mut viewport = eframe::egui::ViewportBuilder::default().with_title("Rivet Mail").with_app_id("rivet-mail").with_inner_size([1200.0, 780.0]).with_min_inner_size([760.0, 480.0]).with_transparent(glass);
    if let Some(icon) = rivet_look::app_icon::start(&app::ICON) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions { viewport, persist_window: false, ..Default::default() };
    rivet_kit::gui_libs::require();
    // In the registry, so `mcp --all` in any Rivetsoft app finds this one however it was installed.
    rivet_tools::announce("mail", "rivet-mail", "Rivet Mail", env!("CARGO_PKG_VERSION"), &mcp::tools());
    match eframe::run_native(
        "Rivet Mail",
        options,
        Box::new(move |cc| {
            let app: Box<dyn eframe::App> = Box::new(app::MailApp::new(cc, start, None, inbox));
            Ok(if glass { rivet_kit::glass::clear(app) } else { app })
        }),
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("rivet-mail: couldn't open the window: {e}");
            ExitCode::FAILURE
        }
    }
}
