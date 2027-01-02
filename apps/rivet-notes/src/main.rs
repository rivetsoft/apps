//! Rivet Notes: Markdown notes in plain folders (vaults), with frontmatter and tags.

#![cfg_attr(not(test), forbid(unsafe_code))]

mod attach;
mod blocks;
mod cloud;
mod conflicts;
mod folds;
mod graph;
mod gui;
mod keys;
mod layout;
mod links;
mod live;
mod mcp;
mod outline;
mod props;
mod render;
mod settings;
mod shell;
mod slash;
mod spell;
mod targets;
mod tasks;
mod templates;
mod vault;
#[cfg(test)]
mod vectors;
mod when;

rivet_i18n::catalog!("rivet-notes");

use rivet_i18n::t;

use std::path::PathBuf;
use std::process::ExitCode;

/// The note to open at the start (`--note`), a path inside the vault.
pub static START_NOTE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
/// A note file (or file address) given on the command line, and the heading or bullet after
/// its `#`.
pub static START_FILE: std::sync::OnceLock<(PathBuf, Option<String>)> = std::sync::OnceLock::new();

/// `rivet-notes --help`: each command with what it does, lined up after it.
fn help() -> String {
    let rows = [
        ("rivet-notes [FOLDER]", t!("help-open")),
        ("rivet-notes [FOLDER] --note PATH", t!("help-note")),
        ("rivet-notes NOTE.md[#^ID]", t!("help-file")),
        ("rivet-notes new [--vault FOLDER] [TITLE]", t!("help-new")),
        ("rivet-notes tags [FOLDER]", t!("help-tags")),
        ("rivet-notes vaults --json", t!("help-vaults")),
        ("rivet-notes shell-plugin", t!("help-shell-plugin")),
        ("rivet-notes mcp", t!("help-mcp")),
        ("rivet-notes --install-desktop-entry", t!("help-desktop-entry")),
        ("rivet-notes -h, --help", t!("help-help")),
        ("rivet-notes -V, --version", t!("help-version")),
    ];
    let col = 30;
    let mut out = format!("{}\n\n{}\n", t!("help-title"), t!("help-usage"));
    for (cmd, what) in rows {
        let cmd = format!("  {cmd}");
        // A command too long for the column has its words on the next line.
        if cmd.chars().count() < col {
            out.push_str(&format!("{cmd:<col$}"));
        } else {
            out.push_str(&cmd);
            out.push('\n');
            out.push_str(&" ".repeat(col));
        }
        let mut lines = what.lines();
        out.push_str(lines.next().unwrap_or(""));
        out.push('\n');
        for l in lines {
            out.push_str(&" ".repeat(col));
            out.push_str(l);
            out.push('\n');
        }
    }
    out.push('\n');
    out.push_str(t!("help-vault"));
    out
}

/// Sample notes for screenshot runs (checks never show the person's own vaults).
fn sample_vault() -> Option<PathBuf> {
    // A plain vault name ("Notes") for the window's title, status bar and breadcrumbs.
    let root = std::env::temp_dir().join(format!("rivet-notes-sample-{}", std::process::id())).join("Notes");
    let files: [(&str, &str); 6] = [
        (
            "Welcome.md",
            "---\ntitle: Welcome\ntags: [start]\ncreated: 2026-11-16 09:00\n---\n# Welcome\n\nThis vault is just a folder of **Markdown** files. Properties live in each note's *frontmatter*.\n\n## Getting started\n\n- Browse by folder or by tag\n- Search with Ctrl+F, or jump with `Ctrl+P`\n- [x] Open the vault\n- [ ] Write a [[Inbox]] note\n\n> Notes are plain files, so any app can read them.\n\n---\n\nMore at [the docs](https://example.org/rivet). #start\n",
        ),
        ("Inbox.md", "Ideas to sort later. #todo\n\n- Look at sync options\n- Try the light theme\n\n- [ ] Plain todo, not a super one\n- [ ] Back up the vault #task #chores priority:high\n- [/] Reply to Sam #task #people due:2026-11-17\n- [x] Pick a theme #task\n"),
        (
            "Projects/Rivet FTP.md",
            "---\ntitle: Rivet FTP\ntags: [work, rivet]\nstatus: active\ndue: 2026-12-01\npriority: 2\nshipped: false\nrepo: https://example.org/rivet-ftp\naliases: [FTP client, Transfers]\n---\n# Rivet FTP\n\nNext: FTP and FTPS support.\n\n- [ ] Ship FTPS #task #work due:2026-11-20 priority:medium\n- [ ] Write the release notes #task #work due:2026-11-10\n\n```rust\nfn main() {\n    println!(\"hello\");\n}\n```\n",
        ),
        ("Projects/Rivet Notes.md", "---\ntitle: Rivet Notes\ntags: [work, rivet, notes]\nstatus: planning\n---\n# Rivet Notes\n\nVaults, frontmatter, folders and tags. Shares its look with [[Rivet FTP]].\n"),
        ("Journal/2026-11-16.md", "---\ntags: [journal]\nmood: good\n---\n# Sunday\n\nWrote the notes app. #rivet\n\nStarted from [[Welcome]], next up [[Rivet FTP]].\n"),
        ("Reading/Books.md", "---\ntitle: Books\ntags:\n  - reading\n  - lists\n---\n# Books\n\n1. A Pattern Language\n2. The Design of Everyday Things\n"),
    ];
    // RIVET_NOTES_CONFLICTS adds notes changed on two devices, each with its conflict copy: one
    // to choose from, one whose copy has nothing new, and one whose two versions are the same.
    let trip = "# Trip to Lisbon\n\nFlights are booked for the 14th.\n\n## To do\n\n- [x] Book flights\n- [ ] Find a hotel near Alfama\n- [ ] Renew the travel card\n\n## Packing\n\n- Charger\n- Walking shoes\n";
    let conflicts: [(&str, String); 7] = [
        ("Projects/Trip to Lisbon.md", trip.replace("Flights are booked for the 14th.", "Flights are booked for the 14th, back on the 21st.").replace("- Walking shoes\n", "- Walking shoes\n- Sunscreen\n")),
        ("Projects/Trip to Lisbon (conflict, Latitude, 2026-12-01).md", trip.replace("Flights are booked for the 14th.", "Flights are booked for the 14th. Window seats.").replace("- [ ] Find a hotel near Alfama", "- [x] Find a hotel near Alfama")),
        ("Journal/2026-11-30.md", "# Monday\n\nQuiet day. Fixed the bike.\n\n- [x] Call the bank\n- [ ] Buy stamps\n".into()),
        ("Journal/2026-11-30 (conflict, Latitude, 2026-12-01).md", "# Monday\n\nQuiet day. Fixed the bike.\n\n- [x] Call the bank\n".into()),
        ("Reading/Films.md", "# Films\n\n1. Perfect Days\n2. Past Lives\n".into()),
        ("Reading/Films (conflict, Pixel, 2026-12-02).md", "# Films\r\n\r\n1. Perfect Days\r\n2. Past Lives\r\n".into()),
        (".rivet/sync.json", r#"{"on":false,"server":"https://cloud.example.org","vault":"Notes","files":{},"from":{"Projects/Trip to Lisbon.md":["Pixel",1796140440]}}"#.into()),
    ];
    let conflicts = if std::env::var_os("RIVET_NOTES_CONFLICTS").is_some() { conflicts.to_vec() } else { Vec::new() };
    for (rel, text) in files.into_iter().map(|(r, t)| (r, t.to_string())).chain(conflicts) {
        let p = root.join(rel);
        std::fs::create_dir_all(p.parent()?).ok()?;
        std::fs::write(&p, text).ok()?;
    }
    Some(root)
}

/// The launcher entry and icon, in the user's data folder, running this program.
fn install_desktop_entry() -> Result<PathBuf, String> {
    rivet_xdg::install::refuse_dev(t!("desktop-dev-launcher"))?;
    let exe = std::env::current_exe().map_err(|e| t!("error-no-program", error = e.to_string()))?;
    let data = rivet_xdg::places::data_home();
    let entry = data.join("applications/rivet-notes.desktop");
    let icon = data.join("icons/hicolor/scalable/apps/rivet-notes.svg");
    let text = include_str!("../data/rivet-notes.desktop").replace("Exec=rivet-notes", &format!("Exec=\"{}\"", exe.display()));
    for (p, body) in [(&entry, text.as_str()), (&icon, gui::ICON.desktop())] {
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        std::fs::write(p, body).map_err(|e| t!("error-write", path = p.display().to_string(), error = e.to_string()))?;
    }
    let _ = std::process::Command::new("update-desktop-database").arg(data.join("applications")).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status();
    Ok(entry)
}

/// Where crash reports go, and the issue form they're shared on.
pub const CRASH: rivet_xdg::crash::App = rivet_xdg::crash::App { name: "Rivet Notes", id: "notes", state: "rivet-notes", version: env!("CARGO_PKG_VERSION"), repo: env!("CARGO_PKG_REPOSITORY") };

fn main() -> ExitCode {
    rivet_kit::mem::alloc::setup();
    rivet_i18n::register(&I18N);
    // A bug that stops Rivet Notes leaves a report on this computer (shown on the next start).
    rivet_xdg::crash::install(CRASH);
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut screenshot = None;
    if let Some(i) = args.iter().position(|a| a == "--screenshot") {
        args.remove(i);
        if i < args.len() {
            screenshot = Some(PathBuf::from(args.remove(i)));
        }
    }
    // --note PATH and --vault FOLDER, anywhere.
    let mut take = |flag: &str| {
        let i = args.iter().position(|a| a == flag)?;
        args.remove(i);
        (i < args.len()).then(|| args.remove(i))
    };
    let (note, vault_arg) = (take("--note"), take("--vault"));
    if let Some(n) = note {
        let _ = START_NOTE.set(n);
    }
    let home_path = |a: &str| match a.strip_prefix("~/") {
        Some(rest) => rivet_xdg::places::home().join(rest),
        None => PathBuf::from(a),
    };
    match args.first().map(String::as_str) {
        Some("shell-plugin") => return shell::run(),
        Some("mcp") => return mcp::serve(),
        Some("new") => {
            let dir = vault_arg.as_deref().map(home_path).or_else(|| settings::Settings::load().vaults.into_iter().next());
            let Some(dir) = dir.filter(|d| d.is_dir()) else {
                eprintln!("{}", t!("cli-new-which-vault"));
                return ExitCode::FAILURE;
            };
            let title = args[1..].join(" ");
            match vault::create_note(&dir, if title.trim().is_empty() { t!("untitled") } else { &title }) {
                Ok(p) => {
                    let _ = START_NOTE.set(p.strip_prefix(&dir).unwrap_or(&p).to_string_lossy().into_owned());
                    args = vec![dir.to_string_lossy().into_owned()];
                }
                Err(e) => {
                    eprintln!("{}", t!("cli-new-failed", error = e.to_string()));
                    return ExitCode::FAILURE;
                }
            }
        }
        _ => {}
    }
    match args.first().map(String::as_str) {
        Some("-h" | "--help" | "help") => {
            println!("{}", help());
            return ExitCode::SUCCESS;
        }
        Some("-V" | "--version" | "version") => {
            println!("rivet-notes {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        Some("--install-desktop-entry") => {
            return match install_desktop_entry() {
                Ok(p) => {
                    println!("{}", t!("cli-added", path = p.display().to_string()));
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("rivet-notes: {e}");
                    ExitCode::FAILURE
                }
            };
        }
        Some("vaults") => {
            let s = settings::Settings::load();
            let vaults: Vec<String> = s.vaults.iter().filter(|p| p.is_dir()).map(|p| p.to_string_lossy().into_owned()).collect();
            let tag = s.todo_tags.first().map(|t| t.as_str()).unwrap_or("task");
            println!("{}", serde_json::json!({"vaults": vaults, "todo_tag": tag}));
            return ExitCode::SUCCESS;
        }
        Some("tags") => {
            let dir = args.get(1).map(PathBuf::from).or_else(|| settings::Settings::load().vaults.into_iter().next());
            let Some(dir) = dir.filter(|d| d.is_dir()) else {
                eprintln!("{}", t!("cli-tags-which-vault"));
                return ExitCode::FAILURE;
            };
            let mut counts: std::collections::BTreeMap<String, usize> = Default::default();
            for n in vault::scan(&dir) {
                for t in n.tags {
                    *counts.entry(t).or_default() += 1;
                }
            }
            let mut v: Vec<(String, usize)> = counts.into_iter().collect();
            v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
            for (t, n) in v {
                println!("{n:>4}  #{t}");
            }
            return ExitCode::SUCCESS;
        }
        _ => {}
    }
    // A note (or a file address for one, maybe naming a bullet): its vault, then the note.
    if let Some(first) = args.first().cloned() {
        let (p, section) = gui::parse_target(&first);
        let p = home_path(&p.to_string_lossy());
        if p.is_file() {
            let p = std::fs::canonicalize(&p).unwrap_or(p);
            let vault = settings::Settings::load().vaults.into_iter().filter_map(|v| std::fs::canonicalize(&v).ok()).filter(|v| p.starts_with(v)).max_by_key(|v| v.as_os_str().len());
            args[0] = vault.or_else(|| p.parent().map(|d| d.to_path_buf())).unwrap_or_default().to_string_lossy().into_owned();
            let _ = START_FILE.set((p, section));
        }
    }
    let mut open = args.first().map(|a| home_path(a)).or_else(|| vault_arg.as_deref().map(home_path));
    if screenshot.is_some() {
        rivet_xdg::crash::NO_WRITE.store(true, std::sync::atomic::Ordering::Relaxed);
        if open.is_none() && std::env::var_os("RIVET_NOTES_EMPTY").is_none() {
            open = sample_vault();
        }
        // RIVET_SHOT_SIZE=WxH for documentation pictures (1100x700 by default).
        let size = std::env::var("RIVET_SHOT_SIZE").ok().and_then(|v| {
            let (w, h) = v.split_once('x')?;
            Some([w.parse().ok()?, h.parse().ok()?])
        });
        rivet_kit::headless::run(size.unwrap_or([1100.0, 700.0]), move |cc| Box::new(gui::NotesApp::new(cc, open, screenshot)));
        return ExitCode::SUCCESS;
    }
    let glass = rivet_kit::glass::see_through("rivet-notes");
    let mut viewport = eframe::egui::ViewportBuilder::default().with_title("Rivet Notes").with_app_id("rivet-notes").with_inner_size([1100.0, 720.0]).with_min_inner_size([620.0, 400.0]).with_transparent(glass);
    if let Some(icon) = rivet_look::app_icon::start(&gui::ICON) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions { viewport, persist_window: false, ..Default::default() };
    rivet_kit::gui_libs::require();
    // In the registry, so `mcp --all` in any Rivetsoft app finds this one however it was installed.
    rivet_tools::announce("notes", "rivet-notes", "Rivet Notes", env!("CARGO_PKG_VERSION"), &mcp::tools());
    match eframe::run_native(
        "Rivet Notes",
        options,
        Box::new(move |cc| {
            let app: Box<dyn eframe::App> = Box::new(gui::NotesApp::new(cc, open, None));
            Ok(if glass { rivet_kit::glass::clear(app) } else { app })
        }),
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{}", t!("cli-window-failed", error = e.to_string()));
            ExitCode::FAILURE
        }
    }
}

/// Taken by every test that sets the XDG folders in the environment or reads a folder from it,
/// so one test moving them can't move another's folders while it runs.
#[cfg(test)]
pub(crate) fn env_lock() -> std::sync::MutexGuard<'static, ()> {
    static ENV: std::sync::Mutex<()> = std::sync::Mutex::new(());
    ENV.lock().unwrap_or_else(|e| e.into_inner())
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_word_is_translated() {
        assert_eq!(crate::I18N.problems(), Vec::<String>::new());
    }

    #[test]
    fn every_key_row_has_words() {
        let has = |id: String| crate::I18N.english(&id).or_else(|| rivet_look::I18N.english(&id)).is_some();
        let mut missing = Vec::new();
        for a in crate::keys::ALL {
            let id = format!("action-{}", a.id);
            let en = crate::I18N.english(&id).or_else(|| rivet_look::I18N.english(&id));
            if en.is_none_or(|en| en != a.label) {
                missing.push(id);
            }
            missing.extend(Some(format!("group-{}", rivet_i18n::slug(a.group))).filter(|id| !has(id.clone())));
        }
        for f in crate::keys::FIXED.iter().chain(crate::keys::JOURNAL_KEYS) {
            for id in [format!("group-{}", rivet_i18n::slug(f.group)), format!("key-{}", rivet_i18n::slug(f.label))] {
                if !has(id.clone()) {
                    missing.push(id);
                }
            }
        }
        assert_eq!(missing, Vec::<String>::new());
    }
}
