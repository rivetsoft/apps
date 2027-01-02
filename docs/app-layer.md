# The app layer: `rivet-app`

What every Rivetsoft app does the same way, written once in `crates/rivet-app`. A new app from
`rivet-build new` starts on it; the apps already here move to it in batches.

## `main` in one call

```rust
fn main() -> ExitCode {
    rivet_app::App::new("rivet-example", "Rivet Example", &ICON, rivet_app::meta!(), |cc, shot, files| Box::new(app::App::new(cc, shot, files)))
        .help(HELP)                                           // or .help_with(help) for translated help
        .words(&I18N)                                         // an app with i18n = true
        .desktop(include_str!("../data/rivet-example.desktop"))
        .size([1100.0, 720.0], [560.0, 400.0])
        .tools(mcp::app)                                      // rivet-example mcp
        .shell_plugin(shell::run)                             // rivet-example shell-plugin
        .commands(&[rivet_app::Command { word: "extract", run: cli::extract }])
        .files()                                              // it opens files, and the session's after a login
        .run()
}
```

`run` does, in order:

1. the allocator's setup, the app's words (`rivet_i18n::register`) and crash reports
   (`rivet_app::crash()` gives them to the About page and `rivet_look::crash::show_unseen`);
2. `--help`, `--version`, `mcp`, `shell-plugin` and `--install-desktop-entry`, each only when the
   app has it, then the app's own commands, then an unknown option with the help;
3. the files it was given, or, for an app with `.files()` started by the desktop with
   `RIVET_SESSION_RESTORE`, what the session had open (`rivet_xdg::session::restore`);
4. `--screenshot FILE` (drawn in memory, settings held) or the window, through
   `rivet_kit::app::run`.

An app with options of its own among its files starts with `App::with_args` instead, whose
`parse` gets every argument `run` doesn't answer. It gives the window to open, or the exit code
when the work is done without one (Vice's `--extract-here`) or an argument is wrong:

```rust
fn parse(args: Vec<String>) -> Result<rivet_app::Opened, ExitCode> {
    let start = …;
    Ok(Box::new(move |cc, shot| Box::new(gui::ViewApp::new(cc, start, shot))))
}
```

`--help`, `--version` and `--install-desktop-entry` are answered wherever they are in the line, but
not after `--`, one of the app's own commands, or a word in `.rest_after(&["-e"])`, where the rest
is another program's.
`.shot_size([W, H])` is the size screenshots are drawn at when it isn't the window's first size.

Less common: `.glow()` draws with OpenGL (Cinema), `.installed(f)` does more once the launcher entry
is added (Calendar's reminders, Recap's tray icons), and `.before(f)` is done first at every start
but `--help`, `--version` and a screenshot (Manager moving Welcome's files).

For reading arguments and writing help, `help_rows(&rows, 36, 36)` lines up the commands of a
`--help`, `path_of(arg)` is the file an argument names (a path or a `file://` address),
`take_option(&mut args, "--date")` takes an option and its value, and `screenshot()` is the picture
asked for, for a command that opens a window of its own.

What `run` says itself is said in the app's words where its catalog has them: `cli-added` (`path`),
`error-no-program` (`error`), `error-write` (`path`, `error`), `error-unknown-option` (`option`)
and `error-window` (`error`).

`RIVET_CHECK_WORDS=1` makes the program print what its words are missing in each language and
exit, which `rivet-build check` uses in place of a test in each app.

A window whose size depends on its settings works it out before `run`, with
`rivet_app::screenshot_requested()` saying whether it's a screenshot run.

## Settings in one place

```rust
#[derive(Clone, Debug, PartialEq, rivet_app::Settings)]
#[settings(program = "rivet-example", words)]       // words: a failed save in the app's words
pub struct Settings {
    #[look(accent = [0x00, 0x84, 0xb8])]            // or #[look]: the shared default accent
    pub look: Appearance,
    #[menubar]
    pub show_menubar: bool,
    #[key("show_sidebar", default = true)]
    pub show_sidebar: bool,
    #[key("view", sync)]                            // View: #[derive(rivet_app::Keyed)]
    pub view: View,
    #[key("slideshow_seconds", default = 5, range = 1..=600)]
    pub slideshow_seconds: u32,
    #[key("places", with = places)]                 // places::read and places::write
    pub places: Option<u32>,
    #[ai]
    pub ai: rivet_tools::Switches,
    #[keys(crate::keys::ALL)]
    pub keys: Keymap,
    pub searching: bool,                            // no attribute: never kept
    #[file]
    file: rivet_app::settings::File,
}
```

It writes `Settings::PROGRAM`, `Settings::SYNCED` (the keys marked `sync`), `load`, `from_file`,
`store` (into the file in memory), `save` (store and write; never in screenshot runs, nor while
`hold = FLAG` is set), `file` and `Default`. With `reload` beside the program, `save` reads the file
again first, for a file another program writes too (Color's `format`, which the panel sets). `path = FUNCTION` names a
file kept somewhere of its own (Manager's, which rivet-install finds). A value that's missing or doesn't parse is the
field's default. Lines this version doesn't know are written back where they were.

A value is anything with `rivet_app::settings::Value`: `bool`, the numbers, `String`, `PathBuf`, a
`Keyed` enum, or `Vec` and `Option` of them (a list is the key once per item; None is the key with
nothing after `=`). A type written its own way implements `settings::Text` (Calc's base is written
`HEX`), and one-off rules take `with = module`.

A list kept on one line takes `with = rivet_app::settings::commas`, or `settings::units` for paths
and names a person gives. `#[look(with = path)]` reads the look through a function of the app's,
for older files that mean more (Calendar was dark until light was picked).

`#[derive(rivet_app::Keyed)]` on an enum of plain variants writes `ALL`, `name` and `parse`. A
variant is written as its name in snake case, or `#[key("word")]`; a word never changes once
shipped.

## Tests

```rust
// apps/rivet-example/tests/smoke.rs
#[test]
fn the_window_draws_as_it_did() {
    rivet_app::fixture!().env("RIVET_EXAMPLE_SCENE", "prefs").shot_matches("prefs").unwrap();
}
```

- `fixture!()` is the package's own program with `HOME` and the XDG folders in a `TempDir`,
  removed when the test ends, even when it fails. `file` puts a file there first, `run` runs
  the program, `draw` gives its window as a picture.
- `shot_matches(NAME)` draws the window and holds it to `tests/shots/NAME.png` with snapset's
  `Check`: it's drawn there the first time (in CI a missing picture fails) and with
  `SNAPSET_UPDATE=1`. Later runs fail when more than 0.2% of the pixels changed, and leave
  `NAME.new.png` and `NAME.diff.png` (the changes in red) beside it, or in `SNAPSET_OUT`.
