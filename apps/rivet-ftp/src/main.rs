//! Rivet FTP: a two-pane file-transfer window (this computer | the server, with a transfer
//! queue), and a command line that shares its saved connections with the window and with
//! plain ssh.

mod gui;
mod keys;
mod listing;
mod settings;
mod sftp;
mod shell;

use std::path::PathBuf;
use std::process::ExitCode;

use rivet_connections::{Connection, Store};

const HELP: &str = "Rivet FTP: copy files to and from servers over SFTP, side by side

Usage:
  rivet-ftp                          Open the window
  rivet-ftp open NAME                Open the window and connect
  rivet-ftp list                     Show saved connections
  rivet-ftp add NAME ADDRESS [options]
                                     Save a connection, for example
                                       rivet-ftp add \"Work site\" sftp://me@example.com/var/www
      --key KEY                      SSH key to log in with: a name from
                                     rivet-ftp keys (id_ed25519), or a file
      --local FOLDER                 Folder to open on this computer
      --note TEXT                    A note for yourself
      --category NAME                A group for it in the sidebar
      --replace                      Replace a connection with the same name
  rivet-ftp remove NAME              Forget a connection
  rivet-ftp show NAME                Everything saved about a connection
  rivet-ftp url NAME                 Its address, for other programs
  rivet-ftp ssh NAME [COMMAND...]    Log in with ssh, in the saved remote folder
                                     (or run COMMAND there)
  rivet-ftp sftp NAME                Open the sftp command line there
  rivet-ftp keys                     Your SSH keys, and which connections use them
  rivet-ftp shell-plugin             Run as Rivet Shell's FTP plugin (the shell starts this)
  rivet-ftp --install-desktop-entry  Add Rivet FTP to the app launcher (for this user)
  rivet-ftp ssh-config               How to reach saved connections from plain ssh,
                                     scp, rsync and git by name

  ssh and sftp take --print to show the command instead of running it.
  NAME can be the name or its short ssh form (\"Work site\" or work-site).

Addresses look like sftp://user@server:port/folder, ftp://… or ftps://…; user@server
alone means SFTP. Passwords are never saved in the connections file
(~/.config/rivet-ftp/connections.conf); SSH logins use your keys or ssh agent.";

/// When the process started (for RIVET_FRAME_STATS).
pub static STARTED: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();

/// Crash reports: kept when the window crashes, and shown the next time it opens.
pub const CRASH: rivet_xdg::crash::App = rivet_xdg::crash::App { name: "Rivet FTP", id: "ftp", state: "rivet-ftp", version: env!("CARGO_PKG_VERSION"), repo: env!("CARGO_PKG_REPOSITORY") };

fn main() -> ExitCode {
    rivet_kit::mem::alloc::setup();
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
            eprintln!("rivet-ftp: couldn't open the window: {e}");
            ExitCode::FAILURE
        }
    }
}

/// The launcher entry and icon, in the user's data folder, running this program.
fn install_desktop_entry() -> Result<PathBuf, String> {
    rivet_xdg::install::refuse_dev("a launcher entry")?;
    let exe = std::env::current_exe().map_err(|e| format!("couldn't find this program: {e}"))?;
    let data = rivet_xdg::places::data_home();
    let entry = data.join("applications/rivet-ftp.desktop");
    let icon = data.join("icons/hicolor/scalable/apps/rivet-ftp.svg");
    let text = include_str!("../data/rivet-ftp.desktop").replace("Exec=rivet-ftp", &format!("Exec=\"{}\"", exe.display()));
    for (p, body) in [(&entry, text.as_str()), (&icon, gui::ICON.desktop())] {
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        std::fs::write(p, body).map_err(|e| format!("couldn't write {}: {e}", p.display()))?;
    }
    let _ = std::process::Command::new("update-desktop-database").arg(data.join("applications")).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status();
    Ok(entry)
}

fn run(args: &[String]) -> Result<(), String> {
    let Some(cmd) = args.first() else { return Ok(()) };
    let rest = &args[1..];
    match cmd.as_str() {
        "help" | "-h" | "--help" => println!("{HELP}"),
        "-V" | "--version" | "version" => println!("rivet-ftp {}", env!("CARGO_PKG_VERSION")),
        "list" | "ls" => list(&Store::load()),
        "--install-desktop-entry" => {
            let p = install_desktop_entry()?;
            println!("Added {}", p.display());
        }
        "add" => add(rest)?,
        "remove" | "rm" | "delete" => {
            let name = one_name(rest, "remove")?;
            let mut store = Store::load();
            let gone = store.remove(name).ok_or_else(|| not_found(name, &store))?;
            store.save().map_err(|e| format!("couldn't save {}: {e}", store.path.display()))?;
            println!("Removed \"{}\".", gone.name);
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
            let Some(name) = words.first().cloned() else { return Err(format!("which connection? (rivet-ftp {cmd} NAME)")) };
            let mut command = words[1..].to_vec();
            if command.first().is_some_and(|w| w == "--") {
                command.remove(0);
            }
            let store = Store::load();
            let c = find(&store, &name)?;
            let argv = if cmd == "ssh" { c.ssh_args(&command)? } else {
                if !command.is_empty() {
                    return Err("sftp takes no command; use rivet-ftp ssh NAME COMMAND".into());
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
            return Err(format!("couldn't start {cmd}: {err}"));
        }
        "keys" => keys(),
        "ssh-config" => {
            let store = Store::load();
            // Make sure the file exists even before the first save.
            if !store.ssh_config_path().exists() && !store.items.is_empty() {
                let _ = store.save();
            }
            let n = store.items.iter().filter(|c| c.ssh_config_block().is_some()).count();
            println!("Rivet FTP keeps an ssh config with your {n} SFTP connection(s) at\n  {}\n", store.ssh_config_path().display());
            println!("To reach them by name from ssh, scp, rsync and git, add this line near the top of ~/.ssh/config:\n");
            println!("  Include {}\n", rivet_xdg::text::tidy_path(&store.ssh_config_path()));
            if let Some(c) = store.items.iter().find(|c| c.ssh_config_block().is_some()) {
                println!("Then, for example:  ssh {}", c.alias());
            }
        }
        other => return Err(format!("unknown command \"{other}\" (see rivet-ftp --help)")),
    }
    Ok(())
}

fn add(rest: &[String]) -> Result<(), String> {
    let mut pos = Vec::new();
    let (mut key, mut local, mut note, mut category, mut replace) = (None, None, None, None, false);
    let mut it = rest.iter();
    while let Some(a) = it.next() {
        let mut value = |flag: &str| it.next().cloned().ok_or_else(|| format!("{flag} needs a value"));
        match a.as_str() {
            "--key" => key = Some(value("--key")?),
            "--local" => local = Some(value("--local")?),
            "--note" => note = Some(value("--note")?),
            "--category" => category = Some(value("--category")?).filter(|s: &String| !s.trim().is_empty()),
            "--replace" => replace = true,
            f if f.starts_with("--") => return Err(format!("unknown option {f}")),
            _ => pos.push(a.clone()),
        }
    }
    let [name, address] = pos.as_slice() else {
        return Err("usage: rivet-ftp add NAME ADDRESS (for example: rivet-ftp add \"Work site\" sftp://me@example.com/var/www)".into());
    };
    let mut c = Connection::from_url(name, address)?;
    if key.is_some() && c.protocol != rivet_connections::Protocol::Sftp {
        return Err("--key is for SFTP (SSH) connections".into());
    }
    // Keep paths under home as ~/…, so the file still works after a move to another account.
    // A bare key name means the key of that name in ~/.ssh.
    let key = key.map(|k| {
        let in_ssh = rivet_connections::keys::ssh_dir().join(&k);
        if !k.contains('/') && in_ssh.is_file() { in_ssh.to_string_lossy().into_owned() } else { k }
    });
    if let Some(k) = &key
        && !std::path::Path::new(&expand_tilde(k)).is_file()
    {
        return Err(format!("there's no key file {k} (see rivet-ftp keys)"));
    }
    c.key = key.map(|k| rivet_xdg::text::tidy_path(std::path::Path::new(&k)));
    c.local = local.map(|l| rivet_xdg::text::tidy_path(std::path::Path::new(&l)));
    c.note = note;
    c.category = category;
    let mut store = Store::load();
    store.add(c.clone(), replace)?;
    store.save().map_err(|e| format!("couldn't save {}: {e}", store.path.display()))?;
    println!("Saved \"{}\" ({}).", c.name, c.url());
    if c.ssh_config_block().is_some() {
        println!("Log in with:  rivet-ftp ssh {}", c.alias());
    }
    Ok(())
}

fn keys() {
    let keys = rivet_connections::keys::list();
    if keys.is_empty() {
        println!("No SSH keys in {}. Make one in Rivet FTP (Preferences, SSH Keys) or with ssh-keygen.", rivet_connections::keys::ssh_dir().display());
        return;
    }
    let store = Store::load();
    let w = keys.iter().map(|k| k.name.chars().count()).max().unwrap_or(3).max(3);
    println!("{:<w$}  {:<9}  {:<10}  {:<5}  USED BY", "KEY", "TYPE", "PASSPHRASE", "AGENT");
    for k in &keys {
        let used: Vec<&str> = store.items.iter().filter(|c| c.key.as_deref().is_some_and(|p| expand_tilde(p) == k.path.to_string_lossy())).map(|c| c.name.as_str()).collect();
        let pass = match k.passphrase {
            Some(true) => "yes",
            Some(false) => "no",
            None => "?",
        };
        println!("{:<w$}  {:<9}  {:<10}  {:<5}  {}", k.name, k.kind_label(), pass, if k.in_agent { "yes" } else { "no" }, used.join(", "));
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
        println!("No saved connections yet. Add one with:\n  rivet-ftp add NAME sftp://user@server/folder");
        return;
    }
    let w = store.items.iter().map(|c| c.name.chars().count()).max().unwrap_or(4).max(4);
    println!("{:<w$}  {:<5}  ADDRESS", "NAME", "TYPE");
    for c in &store.items {
        let mut addr = c.target();
        if c.port.is_some_and(|p| p != c.protocol.default_port()) {
            addr.push_str(&format!(":{}", c.port()));
        }
        if let Some(r) = &c.remote {
            addr.push_str(&format!("  {r}"));
        }
        println!("{:<w$}  {:<5}  {addr}", c.name, c.protocol.scheme());
    }
}

fn show(c: &Connection) {
    println!("{}", c.name);
    println!("  Address:      {}", c.url());
    println!("  Type:         {}", c.protocol.scheme().to_uppercase());
    println!("  Server:       {}  (port {})", c.host, c.port());
    if let Some(u) = &c.user {
        println!("  User:         {u}");
    }
    if let Some(k) = &c.key {
        println!("  SSH key:      {k}");
    }
    if let Some(r) = &c.remote {
        println!("  Remote:       {r}");
    }
    if let Some(l) = &c.local {
        println!("  Local:        {l}");
    }
    if let Some(k) = &c.category {
        println!("  Category:     {k}");
    }
    if let Some(n) = &c.note {
        println!("  Note:         {n}");
    }
    if c.ssh_config_block().is_some() {
        println!("  From a terminal: rivet-ftp ssh {}   (or ssh {} with the Include line; see rivet-ftp ssh-config)", c.alias(), c.alias());
    }
}

fn one_name<'a>(rest: &'a [String], cmd: &str) -> Result<&'a str, String> {
    match rest {
        [n] => Ok(n),
        [] => Err(format!("which connection? (rivet-ftp {cmd} NAME)")),
        _ => Err(format!("rivet-ftp {cmd} takes one name; put names with spaces in quotes")),
    }
}

fn find<'a>(store: &'a Store, name: &str) -> Result<&'a Connection, String> {
    store.find(name).ok_or_else(|| not_found(name, store))
}

fn not_found(name: &str, store: &Store) -> String {
    if store.items.is_empty() {
        format!("no connection called \"{name}\" (none saved yet)")
    } else {
        let names: Vec<&str> = store.items.iter().map(|c| c.name.as_str()).collect();
        format!("no connection called \"{name}\"; saved: {}", names.join(", "))
    }
}

fn quote_for_display(a: &str) -> String {
    if !a.is_empty() && a.chars().all(|c| c.is_ascii_alphanumeric() || "-_./@:=+,".contains(c)) {
        a.to_string()
    } else {
        format!("'{}'", a.replace('\'', r"'\''"))
    }
}

