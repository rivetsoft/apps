//! Rivet FTP: a two-pane file-transfer window (this computer | the server, with a transfer
//! queue), and a command line that shares its saved connections with the window and with
//! plain ssh.

mod ftp;
mod gui;
mod keys;
mod listing;
mod session;
mod settings;
mod sftp;
mod shell;

rivet_i18n::catalog!("rivet-ftp");

use std::path::PathBuf;
use std::process::ExitCode;

use rivet_i18n::t;

use rivet_connections::{Connection, Store};

/// When the process started (for RIVET_FRAME_STATS).
pub static STARTED: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();

/// Crash reports: kept when the window crashes, and shown the next time it opens.
pub const CRASH: rivet_xdg::crash::App = rivet_xdg::crash::App { name: "Rivet FTP", id: "ftp", state: "rivet-ftp", version: env!("CARGO_PKG_VERSION"), repo: env!("CARGO_PKG_REPOSITORY") };

fn main() -> ExitCode {
    rivet_kit::mem::alloc::setup();
    rivet_i18n::register(&I18N);
    STARTED.get_or_init(std::time::Instant::now);
    // Run by ssh as its askpass helper: answer and exit.
    sftp::askpass_main();
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    // --screenshot FILE.png: draw the window in memory, save a picture of it and exit (checks).
    let mut screenshot = None;
    if let Some(i) = args.iter().position(|a| a == "--screenshot") {
        args.remove(i);
        if i < args.len() {
            screenshot = Some(PathBuf::from(args.remove(i)));
        }
    }
    match args.first().map(String::as_str) {
        None => return window(None, screenshot),
        Some("open") => return window(args.get(1).cloned(), screenshot),
        Some("shell-plugin") => return shell::run(),
        _ => {}
    }
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("rivet-ftp: {e}");
            ExitCode::FAILURE
        }
    }
}

fn window(open: Option<String>, screenshot: Option<PathBuf>) -> ExitCode {
    rivet_xdg::crash::install(CRASH);
    if screenshot.is_some() {
        // RIVET_SHOT_SIZE=WxH for documentation pictures (1100x700 by default).
        let size = std::env::var("RIVET_SHOT_SIZE").ok().and_then(|v| {
            let (w, h) = v.split_once('x')?;
            Some([w.parse().ok()?, h.parse().ok()?])
        });
        rivet_kit::headless::run(size.unwrap_or([1100.0, 700.0]), move |cc| Box::new(gui::FtpApp::new(cc, open, screenshot)));
        return ExitCode::SUCCESS;
    }
    let glass = rivet_kit::glass::see_through("rivet-ftp");
    let mut viewport = eframe::egui::ViewportBuilder::default().with_title("Rivet FTP").with_app_id("rivet-ftp").with_inner_size([1100.0, 720.0]).with_min_inner_size([640.0, 420.0]).with_transparent(glass);
    if let Some(icon) = rivet_look::app_icon::start(&gui::ICON) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions { viewport, persist_window: false, ..Default::default() };
    rivet_kit::gui_libs::require();
    match eframe::run_native(
        "Rivet FTP",
        options,
        Box::new(move |cc| {
            let app: Box<dyn eframe::App> = Box::new(gui::FtpApp::new(cc, open, None));
            Ok(if glass { rivet_kit::glass::clear(app) } else { app })
        }),
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("rivet-ftp: {}", t!("error-window", error = e.to_string()));
            ExitCode::FAILURE
        }
    }
}

/// The launcher entry and icon, in the user's data folder, running this program.
fn install_desktop_entry() -> Result<PathBuf, String> {
    rivet_xdg::install::refuse_dev("a launcher entry")?;
    let exe = std::env::current_exe().map_err(|e| t!("error-no-program", error = e.to_string()))?;
    let data = rivet_xdg::places::data_home();
    let entry = data.join("applications/rivet-ftp.desktop");
    let icon = data.join("icons/hicolor/scalable/apps/rivet-ftp.svg");
    let text = include_str!("../data/rivet-ftp.desktop").replace("Exec=rivet-ftp", &format!("Exec=\"{}\"", exe.display()));
    for (p, body) in [(&entry, text.as_str()), (&icon, gui::ICON.desktop())] {
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        std::fs::write(p, body).map_err(|e| t!("error-write", path = p.display().to_string(), error = e.to_string()))?;
    }
    let _ = std::process::Command::new("update-desktop-database").arg(data.join("applications")).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status();
    Ok(entry)
}

fn run(args: &[String]) -> Result<(), String> {
    let Some(cmd) = args.first() else { return Ok(()) };
    let rest = &args[1..];
    match cmd.as_str() {
        "help" | "-h" | "--help" => println!("{}", t!("help")),
        "-V" | "--version" | "version" => println!("rivet-ftp {}", env!("CARGO_PKG_VERSION")),
        "list" | "ls" => list(&Store::load()),
        "--install-desktop-entry" => {
            let p = install_desktop_entry()?;
            println!("{}", t!("cli-added", path = p.display().to_string()));
        }
        "add" => add(rest)?,
        "remove" | "rm" | "delete" => {
            let name = one_name(rest, "remove")?;
            let mut store = Store::load();
            let gone = store.remove(name).ok_or_else(|| not_found(name, &store))?;
            store.save().map_err(|e| t!("cli-cant-save", path = store.path.display().to_string(), error = e.to_string()))?;
            println!("{}", t!("cli-removed", name = gone.name.as_str()));
        }
        "show" | "info" => {
            let store = Store::load();
            let c = find(&store, one_name(rest, "show")?)?;
            show(c);
        }
        "url" => {
            let store = Store::load();
            println!("{}", find(&store, one_name(rest, "url")?)?.url());
        }
        "ssh" | "sftp" => {
            let print = rest.iter().any(|a| a == "--print");
            let mut words: Vec<String> = rest.iter().filter(|a| *a != "--print").cloned().collect();
            if words.first().is_some_and(|w| w == "--") {
                words.remove(0);
            }
            let Some(name) = words.first().cloned() else { return Err(t!("cli-which", command = cmd.as_str())) };
            let mut command = words[1..].to_vec();
            if command.first().is_some_and(|w| w == "--") {
                command.remove(0);
            }
            let store = Store::load();
            let c = find(&store, &name)?;
            let argv = if cmd == "ssh" {
                c.ssh_args(&command)?
            } else {
                if !command.is_empty() {
                    return Err(t!("cli-sftp-no-command").into());
                }
                c.sftp_args()?
            };
            if print {
                println!("{cmd} {}", argv.iter().map(|a| quote_for_display(a)).collect::<Vec<_>>().join(" "));
                return Ok(());
            }
            use std::os::unix::process::CommandExt;
            // Replaces this process, so the terminal belongs to ssh.
            let err = std::process::Command::new(cmd).args(&argv).exec();
            return Err(t!("cli-cant-start", command = cmd.as_str(), error = err.to_string()));
        }
        "keys" => keys(),
        "ssh-config" => {
            let store = Store::load();
            // Make sure the file exists even before the first save.
            if !store.ssh_config_path().exists() && !store.items.is_empty() {
                let _ = store.save();
            }
            let n = store.items.iter().filter(|c| c.ssh_config_block().is_some()).count();
            println!("{}\n  {}\n", t!("cli-ssh-config-kept", count = n), store.ssh_config_path().display());
            println!("{}\n", t!("cli-ssh-config-add"));
            println!("  Include {}\n", rivet_xdg::text::tidy_path(&store.ssh_config_path()));
            if let Some(c) = store.items.iter().find(|c| c.ssh_config_block().is_some()) {
                println!("{}", t!("cli-ssh-config-example", command = format!("ssh {}", c.alias())));
            }
        }
        other => return Err(t!("cli-unknown-command", command = other)),
    }
    Ok(())
}

fn add(rest: &[String]) -> Result<(), String> {
    let mut pos = Vec::new();
    let (mut key, mut local, mut note, mut category, mut replace) = (None, None, None, None, false);
    let (mut implicit, mut active) = (false, false);
    let mut it = rest.iter();
    while let Some(a) = it.next() {
        let mut value = |flag: &str| it.next().cloned().ok_or_else(|| t!("cli-needs-value", option = flag));
        match a.as_str() {
            "--key" => key = Some(value("--key")?),
            "--local" => local = Some(value("--local")?),
            "--note" => note = Some(value("--note")?),
            "--category" => category = Some(value("--category")?).filter(|s: &String| !s.trim().is_empty()),
            "--replace" => replace = true,
            "--implicit" => implicit = true,
            "--active" => active = true,
            f if f.starts_with("--") => return Err(t!("cli-unknown-option", option = f)),
            _ => pos.push(a.clone()),
        }
    }
    let [name, address] = pos.as_slice() else {
        return Err(t!("cli-add-usage").into());
    };
    let mut c = Connection::from_url(name, address)?;
    if key.is_some() && c.protocol != rivet_connections::Protocol::Sftp {
        return Err(t!("cli-key-sftp").into());
    }
    if implicit && c.protocol != rivet_connections::Protocol::Ftps {
        return Err(t!("cli-implicit-ftps").into());
    }
    if active && c.protocol == rivet_connections::Protocol::Sftp {
        return Err(t!("cli-active-ftp").into());
    }
    // ftps://server:990 has said implicit already.
    c.implicit |= implicit;
    c.active = active;
    // Keep paths under home as ~/…, so the file still works after a move to another account.
    // A bare key name means the key of that name in ~/.ssh.
    let key = key.map(|k| {
        let in_ssh = rivet_connections::keys::ssh_dir().join(&k);
        if !k.contains('/') && in_ssh.is_file() { in_ssh.to_string_lossy().into_owned() } else { k }
    });
    if let Some(k) = &key
        && !std::path::Path::new(&expand_tilde(k)).is_file()
    {
        return Err(t!("cli-no-key-file", path = k.as_str()));
    }
    c.key = key.map(|k| rivet_xdg::text::tidy_path(std::path::Path::new(&k)));
    c.local = local.map(|l| rivet_xdg::text::tidy_path(std::path::Path::new(&l)));
    c.note = note;
    c.category = category;
    let mut store = Store::load();
    store.add(c.clone(), replace)?;
    store.save().map_err(|e| t!("cli-cant-save", path = store.path.display().to_string(), error = e.to_string()))?;
    println!("{}", t!("cli-saved", name = c.name.as_str(), address = c.url()));
    if c.ssh_config_block().is_some() {
        println!("{}", t!("cli-log-in-with", command = format!("rivet-ftp ssh {}", c.alias())));
    }
    Ok(())
}

fn keys() {
    let keys = rivet_connections::keys::list();
    if keys.is_empty() {
        println!("{}", t!("cli-no-keys", folder = rivet_connections::keys::ssh_dir().display().to_string()));
        return;
    }
    let store = Store::load();
    let heads = [t!("cli-col-key"), t!("cli-col-type"), t!("cli-col-passphrase"), t!("cli-col-agent")];
    let (yes, no) = (t!("cli-yes"), t!("cli-no"));
    let w = keys.iter().map(|k| width(&k.name)).chain([width(heads[0])]).max().unwrap_or(3);
    let w2 = width(heads[1]).max(9);
    let w3 = width(heads[2]).max(width(yes)).max(width(no));
    let w4 = width(heads[3]).max(width(yes)).max(width(no));
    println!("{}  {}  {}  {}  {}", pad(heads[0], w), pad(heads[1], w2), pad(heads[2], w3), pad(heads[3], w4), t!("cli-col-used-by"));
    for k in &keys {
        let used: Vec<&str> = store.items.iter().filter(|c| c.key.as_deref().is_some_and(|p| expand_tilde(p) == k.path.to_string_lossy())).map(|c| c.name.as_str()).collect();
        let pass = match k.passphrase {
            Some(true) => yes,
            Some(false) => no,
            None => "?",
        };
        println!("{}  {}  {}  {}  {}", pad(&k.name, w), pad(&k.kind_label(), w2), pad(pass, w3), pad(if k.in_agent { yes } else { no }, w4), used.join(", "));
    }
}

fn expand_tilde(p: &str) -> String {
    match p.strip_prefix("~/") {
        Some(rest) => format!("{}/{rest}", std::env::var("HOME").unwrap_or_default()),
        None => p.to_string(),
    }
}

fn list(store: &Store) {
    if store.items.is_empty() {
        println!("{}\n  rivet-ftp add NAME sftp://user@server/folder", t!("cli-none-saved"));
        return;
    }
    let (name, kind) = (t!("cli-col-name"), t!("cli-col-type"));
    let w = store.items.iter().map(|c| width(&c.name)).chain([width(name)]).max().unwrap_or(4);
    let w2 = width(kind).max(5);
    println!("{}  {}  {}", pad(name, w), pad(kind, w2), t!("cli-col-address"));
    for c in &store.items {
        let mut addr = c.target();
        if c.port() != c.protocol.default_port() {
            addr.push_str(&format!(":{}", c.port()));
        }
        if let Some(r) = &c.remote {
            addr.push_str(&format!("  {r}"));
        }
        println!("{}  {}  {addr}", pad(&c.name, w), pad(c.protocol.scheme(), w2));
    }
}

fn show(c: &Connection) {
    println!("{}", c.name);
    let mut rows = vec![(t!("cli-show-address"), c.url()), (t!("cli-show-type"), c.protocol.scheme().to_uppercase()), (t!("cli-show-server"), t!("cli-show-server-port", server = c.host.as_str(), port = c.port().to_string()))];
    for (label, value) in [(t!("cli-show-user"), &c.user), (t!("cli-show-key"), &c.key), (t!("cli-show-remote"), &c.remote), (t!("cli-show-local"), &c.local), (t!("cli-show-category"), &c.category), (t!("cli-show-note"), &c.note)] {
        if let Some(v) = value {
            rows.push((label, v.clone()));
        }
    }
    if c.protocol == rivet_connections::Protocol::Ftps {
        rows.push((t!("cli-show-tls"), if c.implicit { t!("form-tls-implicit") } else { t!("form-tls-explicit") }.into()));
    }
    if c.protocol != rivet_connections::Protocol::Sftp {
        rows.push((t!("cli-show-mode"), if c.active { t!("form-mode-active") } else { t!("form-mode-passive") }.into()));
    }
    // The values line up after the longest label: column 16 in English.
    let w = rows.iter().map(|(l, _)| width(l) + 1).max().unwrap_or(0).max(13);
    for (label, value) in rows {
        println!("  {} {value}", pad(&format!("{label}:"), w));
    }
    if c.ssh_config_block().is_some() {
        println!("  {}", t!("cli-show-from-terminal", command = format!("rivet-ftp ssh {}", c.alias()), alias = format!("ssh {}", c.alias())));
    }
}

fn one_name<'a>(rest: &'a [String], cmd: &str) -> Result<&'a str, String> {
    match rest {
        [n] => Ok(n),
        [] => Err(t!("cli-which", command = cmd)),
        _ => Err(t!("cli-one-name", command = cmd)),
    }
}

fn find<'a>(store: &'a Store, name: &str) -> Result<&'a Connection, String> {
    store.find(name).ok_or_else(|| not_found(name, store))
}

fn not_found(name: &str, store: &Store) -> String {
    if store.items.is_empty() {
        t!("cli-not-found-none", name = name)
    } else {
        let names: Vec<&str> = store.items.iter().map(|c| c.name.as_str()).collect();
        t!("cli-not-found", name = name, saved = names.join(", "))
    }
}

/// How many columns a terminal gives text: two for each CJK character, one for the rest.
fn width(s: &str) -> usize {
    s.chars().map(|c| if matches!(c as u32, 0x1100..=0x115F | 0x2E80..=0xA4CF | 0xAC00..=0xD7A3 | 0xF900..=0xFAFF | 0xFE30..=0xFE4F | 0xFF00..=0xFF60 | 0xFFE0..=0xFFE6) { 2 } else { 1 }).sum()
}

/// Text padded with spaces to `w` columns.
fn pad(s: &str, w: usize) -> String {
    format!("{s}{}", " ".repeat(w.saturating_sub(width(s))))
}

fn quote_for_display(a: &str) -> String {
    if !a.is_empty() && a.chars().all(|c| c.is_ascii_alphanumeric() || "-_./@:=+,".contains(c)) { a.to_string() } else { format!("'{}'", a.replace('\'', r"'\''")) }
}

#[cfg(test)]
mod i18n_tests {
    #[test]
    fn every_word_is_translated() {
        assert_eq!(crate::I18N.problems(), Vec::<String>::new());
    }
}
