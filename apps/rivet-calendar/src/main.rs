//! Rivet Calendar: events kept in plain `.ics` folders, by day, week, month or as a list.

mod app;
mod keys;
mod mcp;
mod notices;
mod reminders;
mod settings;
mod shell;

rivet_i18n::catalog!("rivet-calendar");

use rivet_i18n::t;
use std::path::PathBuf;
use std::process::ExitCode;

use chrono::NaiveDate;

/// `rivet-calendar --help`: each command with what it does, lined up after it.
fn help() -> String {
    let rows = [
        ("rivet-calendar", t!("help-open")),
        ("rivet-calendar --date 2026-11-24", t!("help-date")),
        ("rivet-calendar --date DAY --event UID", t!("help-event")),
        ("rivet-calendar webcal://ADDRESS", t!("help-webcal")),
        ("rivet-calendar FILE.ics", t!("help-file")),
        ("rivet-calendar list [DAYS]", t!("help-list")),
        ("rivet-calendar subscribe URL [NAME]", t!("help-subscribe")),
        ("rivet-calendar refresh", t!("help-refresh")),
        ("rivet-calendar account add URL USER [NAME]", t!("help-account-add")),
        ("rivet-calendar account add google|microsoft [NAME] [--client-id ID]", t!("help-account-sign-in")),
        ("rivet-calendar account [list]", t!("help-accounts")),
        ("rivet-calendar account remove ID", t!("help-account-remove")),
        ("rivet-calendar sync", t!("help-sync")),
        ("rivet-calendar reminders", t!("help-reminders")),
        ("rivet-calendar shell-plugin", t!("help-shell-plugin")),
        ("rivet-calendar mcp", t!("help-mcp")),
        ("rivet-calendar --install-desktop-entry", t!("help-desktop-entry")),
        ("rivet-calendar -h, --help", t!("help-help")),
        ("rivet-calendar -V, --version", t!("help-version")),
    ];
    let (col, under) = (36, 36);
    let mut out = format!("{}\n\n{}\n", t!("help-title"), t!("help-usage"));
    for (cmd, what) in rows {
        let cmd = format!("  {cmd}");
        // A command too long for the column has its words on the lines under it.
        let mut lines = what.lines();
        if cmd.chars().count() < col {
            out.push_str(&format!("{cmd:<col$}{}\n", lines.next().unwrap_or("")));
        } else {
            out.push_str(&cmd);
            out.push('\n');
        }
        for l in lines {
            out.push_str(&format!("{}{l}\n", " ".repeat(under)));
        }
    }
    out.push('\n');
    out.push_str(t!("help-folders"));
    out
}

/// The launcher entry and icon, in the user's data folder, running this program.
fn install_desktop_entry() -> Result<PathBuf, String> {
    rivet_xdg::install::refuse_dev("a launcher entry")?;
    let exe = std::env::current_exe().map_err(|e| t!("error-no-program", error = e.to_string()))?;
    let data = rivet_xdg::places::data_home();
    let entry = data.join("applications/rivet-calendar.desktop");
    let icon = data.join("icons/hicolor/scalable/apps/rivet-calendar.svg");
    let text = include_str!("../data/rivet-calendar.desktop").replace("Exec=rivet-calendar", &format!("Exec=\"{}\"", exe.display()));
    for (p, body) in [(&entry, text.as_str()), (&icon, app::ICON.desktop())] {
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        std::fs::write(p, body).map_err(|e| t!("error-write", path = p.display().to_string(), error = e.to_string()))?;
    }
    let _ = std::process::Command::new("update-desktop-database").arg(data.join("applications")).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status();
    reminders::repair();
    Ok(entry)
}

/// The next days' events, one a line, for a terminal or a script.
fn list(days: i64) -> ExitCode {
    let s = settings::Settings::load();
    let store = rivet_cal::Store::open(&s.root());
    let today = chrono::Local::now().date_naive();
    let mut last = None;
    for o in store.occurrences(today, today + chrono::Duration::days(days), &s.hidden) {
        let Some(ev) = store.event(&o) else { continue };
        if last != Some(o.start.date()) {
            last = Some(o.start.date());
            println!("{}", rivet_cal::face::day_words(o.start.date(), rivet_cal::face::DayWords::Long));
        }
        let when = if o.all_day { t!("cli-all-day").to_string() } else { format!("{}-{}", app::clock(o.start.time(), s.clock_24), app::clock(o.end.time(), s.clock_24)) };
        println!("  {when:<13} {}  ({})", ev.summary, store.calendars[o.cal].name);
    }
    ExitCode::SUCCESS
}

/// Bring a new account's calendars down, saying how each went.
fn first_sync(dirs: &[PathBuf]) -> ExitCode {
    let mut failed = false;
    for d in dirs {
        let name = std::fs::read_to_string(d.join("displayname")).unwrap_or_default();
        match rivet_cal::caldav::sync(d) {
            Ok(s) => println!("{}: {}", name.trim(), t!("events-count", count = s.down)),
            Err(e) => {
                failed = true;
                eprintln!("{}: {e}", name.trim());
            }
        }
    }
    if failed { ExitCode::FAILURE } else { ExitCode::SUCCESS }
}

/// Where crash reports go, and the issue form they're shared on.
pub const CRASH: rivet_xdg::crash::App = rivet_xdg::crash::App { name: "Rivet Calendar", id: "calendar", state: "rivet-calendar", version: env!("CARGO_PKG_VERSION"), repo: env!("CARGO_PKG_REPOSITORY") };

fn main() -> ExitCode {
    rivet_i18n::register(&I18N);
    rivet_kit::mem::alloc::setup();
    rivet_xdg::crash::install(CRASH);
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut take = |flag: &str| {
        let i = args.iter().position(|a| a == flag)?;
        args.remove(i);
        (i < args.len()).then(|| args.remove(i))
    };
    let screenshot = take("--screenshot").map(PathBuf::from);
    let date = take("--date").and_then(|d| NaiveDate::parse_from_str(&d, "%Y-%m-%d").ok());
    let event = take("--event");
    let client_id = take("--client-id");
    match args.first().map(String::as_str) {
        Some("shell-plugin") => return shell::run(),
        Some("mcp") => return mcp::serve(),
        Some("reminders") if args.get(1).is_some_and(|a| a == "--remove-service") => {
            reminders::remove();
            return ExitCode::SUCCESS;
        }
        Some("reminders") => return reminders::run(),
        Some("list") => return list(args.get(1).and_then(|n| n.parse().ok()).unwrap_or(7)),
        Some("-h" | "--help" | "help") => {
            println!("{}", help());
            return ExitCode::SUCCESS;
        }
        Some("-V" | "--version" | "version") => {
            println!("rivet-calendar {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        Some("--install-desktop-entry") => {
            return match install_desktop_entry() {
                Ok(p) => {
                    println!("{}", t!("cli-added", path = p.display().to_string()));
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("rivet-calendar: {e}");
                    ExitCode::FAILURE
                }
            };
        }
        Some("subscribe") => {
            let Some(url) = args.get(1) else {
                eprintln!("rivet-calendar: {}", t!("cli-subscribe-what"));
                return ExitCode::FAILURE;
            };
            let root = settings::Settings::load().root();
            return match rivet_cal::feed::subscribe(&root, url, &args[2..].join(" "), app::COLORS[1]) {
                Ok(dir) => {
                    println!("{}", t!("cli-subscribed", path = dir.display().to_string()));
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("rivet-calendar: {e}");
                    ExitCode::FAILURE
                }
            };
        }
        Some("account") if args.get(1).map(String::as_str) == Some("add") && args.get(2).and_then(|k| rivet_cal::oauth::Provider::from_key(k)).is_some() => {
            let Some(p) = args.get(2).and_then(|k| rivet_cal::oauth::Provider::from_key(k)) else { return ExitCode::FAILURE };
            let own = client_id.map(|id| {
                let mut secret = String::new();
                if p.wants_secret() {
                    if std::io::IsTerminal::is_terminal(&std::io::stdin()) {
                        eprint!("{}: ", t!("cli-client-secret"));
                    }
                    let _ = std::io::stdin().read_line(&mut secret);
                }
                rivet_cal::oauth::Client { id, secret: secret.trim().to_string(), ..Default::default() }
            });
            eprintln!("{}", t!("cli-sign-in", provider = p.name()));
            let stop = std::sync::atomic::AtomicBool::new(false);
            return match rivet_cal::caldav::add_signed_in(&settings::Settings::load().root(), p, own, &args[3..].join(" "), &stop) {
                Ok(dirs) => {
                    println!("{}", t!("added-calendars", count = dirs.len()));
                    first_sync(&dirs)
                }
                Err(e) => {
                    eprintln!("rivet-calendar: {e}");
                    ExitCode::FAILURE
                }
            };
        }
        Some("account") if args.get(1).map(String::as_str) == Some("add") => {
            let (Some(url), Some(user)) = (args.get(2), args.get(3)) else {
                eprintln!("rivet-calendar: {}", t!("cli-account-add-usage"));
                return ExitCode::FAILURE;
            };
            // The password from input (a line typed, or piped in): never on the command line.
            let mut pass = String::new();
            if std::io::IsTerminal::is_terminal(&std::io::stdin()) {
                eprint!("{}: ", t!("cli-password-for", user = user.as_str()));
            }
            let _ = std::io::stdin().read_line(&mut pass);
            let root = settings::Settings::load().root();
            return match rivet_cal::caldav::add_account(&root, url, user, pass.trim_end_matches(['\r', '\n']), &args[4..].join(" ")) {
                Ok(dirs) => {
                    println!("{}", t!("added-calendars", count = dirs.len()));
                    first_sync(&dirs)
                }
                Err(e) => {
                    eprintln!("rivet-calendar: {e}");
                    ExitCode::FAILURE
                }
            };
        }
        Some("account") if args.get(1).map(String::as_str) == Some("remove") => {
            let Some(id) = args.get(2) else {
                eprintln!("rivet-calendar: {}", t!("cli-account-remove-usage"));
                return ExitCode::FAILURE;
            };
            return match rivet_cal::caldav::remove_account(&settings::Settings::load().root(), id) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("rivet-calendar: {e}");
                    ExitCode::FAILURE
                }
            };
        }
        Some("account") => {
            for a in rivet_cal::caldav::accounts() {
                match a.provider {
                    Some(p) if a.client.is_empty() => println!("{}", t!("cli-account-signed-in", id = a.id.as_str(), name = a.name.as_str(), user = a.user.as_str(), provider = p.name())),
                    Some(p) => println!("{}", t!("cli-account-own-client", id = a.id.as_str(), name = a.name.as_str(), user = a.user.as_str(), provider = p.name())),
                    None => println!("{}", t!("cli-account-password", id = a.id.as_str(), name = a.name.as_str(), user = a.user.as_str(), url = a.url.as_str())),
                }
            }
            return ExitCode::SUCCESS;
        }
        Some("sync") => {
            let (done, problems) = rivet_cal::caldav::sync_all(&settings::Settings::load().root());
            println!("{}", t!("cli-synced", down = done.down, up = done.up, removed = done.removed));
            if done.merged + done.copies > 0 {
                println!("{}", t!("cli-merged", merged = done.merged, copies = done.copies));
            }
            for p in &problems {
                eprintln!("{p}");
            }
            return if problems.is_empty() { ExitCode::SUCCESS } else { ExitCode::FAILURE };
        }
        Some("refresh") => {
            let root = settings::Settings::load().root();
            let mut failed = false;
            for c in rivet_cal::Store::open(&root).calendars.iter().filter(|c| c.feed.is_some()) {
                match rivet_cal::feed::refresh(&c.dir) {
                    Ok(n) => println!("{}: {}", c.name, t!("events-count", count = n)),
                    Err(e) => {
                        failed = true;
                        eprintln!("{}: {e}", c.name);
                    }
                }
            }
            return if failed { ExitCode::FAILURE } else { ExitCode::SUCCESS };
        }
        // A webcal:// link to subscribe to, or an .ics file to add: the window, asking.
        Some(_) => {}
        None => {}
    }
    let launch = app::Launch { date, event, open: args.first().map(|a| app::Launch::resolve(a, None)) };
    if screenshot.is_some() {
        rivet_xdg::crash::NO_WRITE.store(true, std::sync::atomic::Ordering::Relaxed);
        rivet_xdg::settings::hold();
        // RIVET_SHOT_SIZE=WxH for documentation pictures (1100x720 by default).
        let size = std::env::var("RIVET_SHOT_SIZE").ok().and_then(|v| {
            let (w, h) = v.split_once('x')?;
            Some([w.parse().ok()?, h.parse().ok()?])
        });
        rivet_kit::headless::run(size.unwrap_or([1100.0, 720.0]), move |cc| Box::new(app::CalendarApp::new(cc, launch, screenshot, None)));
        return ExitCode::SUCCESS;
    }
    // One window: a later launch hands its day, event, feed or file to the one open, and exits.
    let inbox = match rivet_xdg::instance::claim(settings::PROGRAM, &launch.message()) {
        rivet_xdg::instance::Claim::Handed => return ExitCode::SUCCESS,
        rivet_xdg::instance::Claim::First(inbox) => Some(inbox),
        rivet_xdg::instance::Claim::Alone => None,
    };
    let glass = rivet_kit::glass::see_through("rivet-calendar");
    let mut viewport = eframe::egui::ViewportBuilder::default().with_title("Rivet Calendar").with_app_id("rivet-calendar").with_inner_size([1100.0, 740.0]).with_min_inner_size([640.0, 460.0]).with_transparent(glass);
    if let Some(icon) = rivet_look::app_icon::start(&app::ICON) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions { viewport, persist_window: false, ..Default::default() };
    rivet_kit::gui_libs::require();
    // In the registry, so `mcp --all` in any Rivetsoft app finds this one however it was installed.
    rivet_tools::announce("calendar", "rivet-calendar", "Rivet Calendar", env!("CARGO_PKG_VERSION"), &mcp::tools());
    match eframe::run_native(
        "Rivet Calendar",
        options,
        Box::new(move |cc| {
            let app: Box<dyn eframe::App> = Box::new(app::CalendarApp::new(cc, launch, None, inbox));
            Ok(if glass { rivet_kit::glass::clear(app) } else { app })
        }),
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("rivet-calendar: {}", t!("error-window", error = e.to_string()));
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod i18n_tests {
    #[test]
    fn every_word_is_translated() {
        assert_eq!(crate::I18N.problems(), Vec::<String>::new());
    }
}
