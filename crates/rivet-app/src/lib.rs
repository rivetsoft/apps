//! The Rivetsoft app layer: what every app does the same way, written once.
//!
//! - [run] starts an app: the allocator, its words, crash reports, `--help`, `--version`,
//!   `--install-desktop-entry`, `mcp`, `shell-plugin` and the app's own commands, `--screenshot`
//!   with settings held, what the session had open after a login, and then the window.
//! - [Settings] (`#[derive(rivet_app::Settings)]`) keeps each setting in one place: a field with
//!   its key, read, written and its unknown keys kept ([settings]).
//! - [Keyed] (`#[derive(rivet_app::Keyed)]`) writes `ALL`, `name` and `parse` for an enum a
//!   settings file keeps by name.
//! - [test] has what tests share: a throwaway home for the app's program, and its pictures
//!   checked against the ones it was drawn as.
//!
//! docs/app-layer.md is the guide.

#![forbid(unsafe_code)]

pub mod settings;
pub mod test;

use std::process::ExitCode;

pub use rivet_app_macros::{Keyed, Settings};
pub use rivet_kit::Shot;

/// What a build of the app says about itself, from its own Cargo.toml: [meta!] fills it in.
#[derive(Clone, Copy, Debug)]
pub struct Meta {
    pub version: &'static str,
    pub repo: &'static str,
}

/// The calling crate's version and repository, for `--version` and crash reports.
#[macro_export]
macro_rules! meta {
    () => {
        $crate::Meta { version: env!("CARGO_PKG_VERSION"), repo: env!("CARGO_PKG_REPOSITORY") }
    };
}

/// The window: made once, with the screenshot to step when it's drawn in memory, and the
/// arguments left after the ones [run] knows (files to open, for an app that takes them).
pub type MakeWindow = fn(&eframe::CreationContext, Option<Shot>, Vec<String>) -> Box<dyn eframe::App>;

/// One of the app's own commands: `PROGRAM WORD …`, given the words after WORD.
#[derive(Clone, Copy)]
pub struct Command {
    pub word: &'static str,
    pub run: fn(&[String]) -> ExitCode,
}

enum Help {
    Text(&'static str),
    Made(fn() -> String),
}

/// An app, as [run] starts it. Made with [App::new] and the builder methods after it.
pub struct App {
    program: &'static str,
    title: &'static str,
    icon: &'static rivet_look::app_icon::AppIcon,
    meta: Meta,
    window: MakeWindow,
    help: Option<Help>,
    desktop: Option<&'static str>,
    words: Option<&'static rivet_i18n::Catalog>,
    size: [f32; 2],
    min_size: [f32; 2],
    tools: Option<fn() -> rivet_tools::App<'static>>,
    shell_plugin: Option<fn() -> ExitCode>,
    commands: &'static [Command],
    files: bool,
}

impl App {
    /// `program` is also the window's Wayland app id, its .desktop file's name and the folder its
    /// settings are kept in; `title` is its name as people read it.
    pub fn new(program: &'static str, title: &'static str, icon: &'static rivet_look::app_icon::AppIcon, meta: Meta, window: MakeWindow) -> App {
        App { program, title, icon, meta, window, help: None, desktop: None, words: None, size: [1100.0, 720.0], min_size: [560.0, 400.0], tools: None, shell_plugin: None, commands: &[], files: false }
    }

    /// What `--help` prints.
    pub fn help(mut self, text: &'static str) -> App {
        self.help = Some(Help::Text(text));
        self
    }

    /// What `--help` prints, made once the app's words are registered (for translated help).
    pub fn help_with(mut self, make: fn() -> String) -> App {
        self.help = Some(Help::Made(make));
        self
    }

    /// The launcher entry `--install-desktop-entry` adds: `include_str!("../data/PROGRAM.desktop")`.
    pub fn desktop(mut self, entry: &'static str) -> App {
        self.desktop = Some(entry);
        self
    }

    /// The app's words (`rivet_i18n::catalog!`), registered before anything is shown.
    pub fn words(mut self, catalog: &'static rivet_i18n::Catalog) -> App {
        self.words = Some(catalog);
        self
    }

    /// The window's first size and the smallest it goes, in logical pixels.
    pub fn size(mut self, size: [f32; 2], min_size: [f32; 2]) -> App {
        self.size = size;
        self.min_size = min_size;
        self
    }

    /// Its tools for AI assistants: `PROGRAM mcp` serves them, with settings never written.
    pub fn tools(mut self, app: fn() -> rivet_tools::App<'static>) -> App {
        self.tools = Some(app);
        self
    }

    /// `PROGRAM shell-plugin`: Rivet Shell's plugin, which the shell starts.
    pub fn shell_plugin(mut self, run: fn() -> ExitCode) -> App {
        self.shell_plugin = Some(run);
        self
    }

    /// The app's own commands, tried after the ones every app has.
    pub fn commands(mut self, commands: &'static [Command]) -> App {
        self.commands = commands;
        self
    }

    /// It opens the files and folders it's given, and what the session had open when the
    /// desktop starts it again after a login (`RIVET_SESSION_RESTORE`).
    pub fn files(mut self) -> App {
        self.files = true;
        self
    }

    /// [run] with this app.
    pub fn run(self) -> ExitCode {
        run(self)
    }
}

static CRASH: std::sync::OnceLock<rivet_xdg::crash::App> = std::sync::OnceLock::new();

/// The app's crash reports, as [run] set them up: for the About page and for showing the last
/// one once (`rivet_look::crash::show_unseen`). Empty before [run], as in a test.
pub fn crash() -> &'static rivet_xdg::crash::App {
    CRASH.get_or_init(|| rivet_xdg::crash::App { name: "", id: "", state: "", version: "", repo: "" })
}

/// Set by `rivet-build check`: the program prints what its words are missing in each language, one
/// line each, and exits (1 when there's any), instead of starting.
pub const CHECK_WORDS: &str = "RIVET_CHECK_WORDS";

/// True when the program was started to draw its window into a picture: for a size worked out
/// before [run] (a window that fits what it shows).
pub fn screenshot_requested() -> bool {
    std::env::args().any(|a| a == "--screenshot")
}

/// What the arguments ask for, once `--screenshot FILE` is taken out.
#[derive(Debug, PartialEq)]
enum Ask {
    Help,
    Version,
    Tools,
    ShellPlugin,
    InstallEntry,
    Command(usize),
    Unknown(String),
    Window(Vec<String>),
}

fn ask(app: &App, args: &[String]) -> Ask {
    let Some(first) = args.first().map(String::as_str) else { return Ask::Window(Vec::new()) };
    match first {
        "-h" | "--help" | "help" => Ask::Help,
        "-V" | "--version" | "version" => Ask::Version,
        "mcp" if app.tools.is_some() => Ask::Tools,
        "shell-plugin" if app.shell_plugin.is_some() => Ask::ShellPlugin,
        "--install-desktop-entry" if app.desktop.is_some() => Ask::InstallEntry,
        w => match app.commands.iter().position(|c| c.word == w) {
            Some(i) => Ask::Command(i),
            None if app.files && (!w.starts_with('-') || w == "--") => Ask::Window(args.iter().filter(|a| *a != "--").cloned().collect()),
            None => Ask::Unknown(w.to_string()),
        },
    }
}

fn help_text(app: &App) -> String {
    match &app.help {
        Some(Help::Text(t)) => t.to_string(),
        Some(Help::Made(f)) => f(),
        None => format!("{}\n\nUsage:\n  {}\n  {} --version", app.title, app.program, app.program),
    }
}

/// Starts the app, in this order: the allocator, the app's words and crash reports; then
/// `--help`, `--version`, `mcp`, `shell-plugin`, `--install-desktop-entry` and the app's own
/// commands; then `--screenshot FILE` (drawn in memory, settings held) or the window.
pub fn run(app: App) -> ExitCode {
    rivet_kit::mem::alloc::setup();
    if let Some(words) = app.words {
        rivet_i18n::register(words);
    }
    // rivet-build check's translations step: every language has every word, and nothing else runs.
    if std::env::var_os(CHECK_WORDS).is_some() {
        let problems = app.words.map(rivet_i18n::Catalog::problems).unwrap_or_default();
        for p in &problems {
            println!("{p}");
        }
        return if problems.is_empty() { ExitCode::SUCCESS } else { ExitCode::FAILURE };
    }
    let id = app.program.strip_prefix("rivet-").unwrap_or(app.program);
    let report = CRASH.get_or_init(|| rivet_xdg::crash::App { name: app.title, id, state: app.program, version: app.meta.version, repo: app.meta.repo });
    rivet_xdg::crash::install(*report);
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let screenshot = rivet_kit::app::screenshot_arg(&mut args);
    let mut files = match ask(&app, &args) {
        Ask::Help => {
            println!("{}", help_text(&app));
            return ExitCode::SUCCESS;
        }
        Ask::Version => {
            println!("{} {}", app.program, app.meta.version);
            return ExitCode::SUCCESS;
        }
        Ask::Tools => {
            rivet_xdg::settings::hold();
            if let Some(tools) = app.tools {
                tools().serve();
            }
            return ExitCode::SUCCESS;
        }
        Ask::ShellPlugin => return app.shell_plugin.map_or(ExitCode::FAILURE, |f| f()),
        Ask::InstallEntry => {
            return match rivet_xdg::launch::install_entry(app.program, app.desktop.unwrap_or_default(), app.icon.desktop()) {
                Ok(p) => {
                    println!("Added {}", p.display());
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("{}: {e}", app.program);
                    ExitCode::FAILURE
                }
            };
        }
        Ask::Command(i) => return (app.commands[i].run)(&args[1..]),
        Ask::Unknown(w) => {
            eprintln!("{}: unknown option {w}\n\n{}", app.program, help_text(&app));
            return ExitCode::FAILURE;
        }
        Ask::Window(files) => files,
    };
    if app.files && files.is_empty() && screenshot.is_none() {
        files = rivet_xdg::session::restore(app.program).unwrap_or_default();
    }
    // In the registry, so `mcp --all` in any Rivetsoft app finds this one however it was installed.
    if screenshot.is_none()
        && !rivet_xdg::settings::held()
        && let Some(tools) = app.tools
    {
        tools().announce();
    }
    let window = rivet_kit::app::Window { program: app.program, title: app.title, icon: app.icon, size: app.size, min_size: app.min_size, shot_size: None, glow: false };
    let make = app.window;
    rivet_kit::app::run(&window, screenshot, move |cc, shot| make(cc, shot, files))
}

#[cfg(test)]
mod tests {
    use super::*;

    static ICON: rivet_look::app_icon::AppIcon = rivet_look::app_icon::AppIcon { program: "rivet-example", retro: "<svg/>", modern: "<svg/>" };

    fn window(_: &eframe::CreationContext, _: Option<Shot>, _: Vec<String>) -> Box<dyn eframe::App> {
        unreachable!("never opened in these tests")
    }

    fn example() -> App {
        App::new("rivet-example", "Rivet Example", &ICON, meta!(), window)
    }

    fn words(w: &[&str]) -> Vec<String> {
        w.iter().map(|s| s.to_string()).collect()
    }

    fn nothing(_: &[String]) -> ExitCode {
        ExitCode::SUCCESS
    }

    #[test]
    fn every_app_answers_the_same_arguments() {
        let app = example();
        assert_eq!(ask(&app, &[]), Ask::Window(vec![]));
        assert_eq!(ask(&app, &words(&["--help"])), Ask::Help);
        assert_eq!(ask(&app, &words(&["-V"])), Ask::Version);
        // Only what the app has: no tools, no plugin and no launcher entry here.
        assert_eq!(ask(&app, &words(&["mcp"])), Ask::Unknown("mcp".into()));
        assert_eq!(ask(&app, &words(&["shell-plugin"])), Ask::Unknown("shell-plugin".into()));
        assert_eq!(ask(&app, &words(&["--install-desktop-entry"])), Ask::Unknown("--install-desktop-entry".into()));
        assert_eq!(ask(&app, &words(&["notes.txt"])), Ask::Unknown("notes.txt".into()));
    }

    #[test]
    fn what_an_app_adds_is_answered_in_order() {
        static COMMANDS: &[Command] = &[Command { word: "extract", run: nothing }];
        let app = example().desktop("[Desktop Entry]").shell_plugin(|| ExitCode::SUCCESS).commands(COMMANDS).files();
        assert_eq!(ask(&app, &words(&["shell-plugin"])), Ask::ShellPlugin);
        assert_eq!(ask(&app, &words(&["--install-desktop-entry"])), Ask::InstallEntry);
        assert_eq!(ask(&app, &words(&["extract", "a.zip"])), Ask::Command(0));
        assert_eq!(ask(&app, &words(&["a.zip", "b.zip"])), Ask::Window(words(&["a.zip", "b.zip"])));
        assert_eq!(ask(&app, &words(&["--", "-odd name"])), Ask::Window(words(&["-odd name"])));
        assert_eq!(ask(&app, &words(&["--frobnicate"])), Ask::Unknown("--frobnicate".into()));
    }

    #[test]
    fn help_is_there_even_when_the_app_gives_none() {
        assert!(help_text(&example()).contains("rivet-example --version"));
        assert_eq!(help_text(&example().help("Rivet Example: an example")), "Rivet Example: an example");
        assert_eq!(help_text(&example().help_with(|| "made".into())), "made");
    }
}
