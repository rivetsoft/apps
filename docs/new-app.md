# Making a new app

A Rivet app is mostly the shared crates: the window, the look, the toolbar, the sidebar,
Preferences, the menus and the settings file all come from them, so a new app looks and works like
the others from its first build. What's left to write is the app's own data and page. Why the apps
share this way, and what each crate is for, is in [the ecosystem](ecosystem.md) and
[shared crates](shared-crates.md).

Three tools keep a new app on that path. They're written so that a model with little context
(or a person new to the code) can follow them and still get it right.

They're `rivet-build` commands ([cli.md](cli.md)). Install it once from the repository's top folder:

```sh
cargo install --locked --path apps/rivet-build     # ~/.cargo/bin/rivet-build
```

`utilities/rivet-dev` is its old name. Every command below works there too (`utilities/rivet-dev
new`, `check-app`, `app-shot`), and `rivet-build` runs the same scripts.

## 1. The generator: `rivet-build new`

```sh
rivet-build new stopwatch --title "Rivet Stopwatch" --line "Times things, with laps and a history."
rivet-build dev stopwatch                       # build it and open the window
rivet-build shot stopwatch /tmp/stopwatch.png   # draw it with its sample data
```

It makes `apps/rivet-stopwatch` from the template in `utilities/lib/new-app/`: a window that
builds, passes clippy and `check-app`, and renders with a sample scene. It has:

- `main.rs` with `rivet_kit::mem::alloc::setup()`, `--help`, `--version`,
  `--install-desktop-entry` (`rivet_xdg::launch::install_entry`) and `--screenshot`
  (`rivet_kit::app::run`, which draws the window in memory and never saves settings);
- one window with `rivet_look::live::LiveLook`: a toolbar (`rivet_look::toolbar`) with the sidebar
  button, the page's title and the ≡ menu, a sidebar (`rivet_look::sidebar`), and the page set
  into the chrome (`toolbar::inset`);
- menus written once with `rivet_menu::Menus`, drawn under ≡ and shown on Rivet Shell's panel
  through `rivet_menu::AppMenu`;
- Preferences on `rivet_look::prefs::show`: General, Appearance (`prefs::appearance`), Keyboard
  (`prefs::keys`) and About (`prefs::about`);
- settings in `~/.config/rivet-stopwatch/settings` through `rivet_xdg::settings`, with the look under
  the keys every app uses (`rivet_look::live::Appearance`);
- screenshot hooks (`RIVET_STOPWATCH_THEME`, `_PREFS`, `_SECTION`, `_CLICK`), `data/` with the
  `.desktop` file and a placeholder icon, a README, and a CHANGELOG with "## Unreleased".

It also lists the app where every app is listed: `ALL_APPS` and `app_select` in
`utilities/lib/apps.sh` (with `HOLD=1`, so it can't be released by accident), Rivet Manager's
catalog (held), the map in `AGENTS.md` and the list at the top of `Cargo.toml`.
`rivet-build new NAME --remove` takes all of it out again. Releasing it later follows
[Releasing](releasing.md#adding-a-new-app-to-the-releases).

## 2. The check: `rivet-build check`

```sh
rivet-build check stopwatch            # one app: everything to run before a push
rivet-build check stopwatch --fast     # without clippy, the slow step
rivet-build check stopwatch --shots    # and its pictures drawn again and compared
rivet-build check all --fast           # every app
```

It prints one list of findings, each with its file, line and fix: the app's
`[package.metadata.rivet]`, the format of the files you changed, a changelog fragment when `src/`
changed, every word in every language, clippy, and `check-app`'s rules ([the steps](cli.md#the-steps-of-rivet-build-check)).
`check-app` reads an app's code
and files and lists what drifts from the crates and from Rivet's words,
one line each (`FILE:LINE: RULE: what`), then the fix for each rule:

| Rule | Finds |
| --- | --- |
| `own-color`, `own-radius`, `own-font` | colors, corner radii or fonts made in the app instead of taken from `rivet-look` |
| `prefs` | a Preferences window not drawn by `rivet_look::prefs` |
| `menus`, `no-menu` | menus not written through `rivet-menu`, or a window with no menu |
| `screenshot`, `alloc` | no `--screenshot` hook; `main` not calling `alloc::setup()` |
| `changelog`, `desktop`, `readme` | a missing "## Unreleased", launcher entry, icon or README |
| `copy` | an exclamation mark; simply, just, easily, please or we; Title Case on a label |
| `long` | a hint, tooltip or label over its length budget or longer than a sentence, and buttons of more than a few words |
| `own-dialog`, `own-search`, `own-spinner`, `own-glyphs`, `own-retro-box`, `own-on-color`, `own-accent` | a dialog, search field, spinner, icon set, Retro box, text color on a fill or accent of the app's own |
| `own-context-menu`, `own-menu-style` | a right-click menu or menu style not from `rivet-menu` |
| `own-drop`, `own-settings`, `own-helper`, `crash` | drops read from egui, a settings file parsed by hand, `human_size` or a `~/` path written again, crash reports missing or never shown |

[How the Rivet apps fit together](ecosystem.md#how-the-target-is-kept-check-app) lists the
shared API each rule asks for.

CI runs it for every app on every push. Softcore and Greeter are on its report-only list
(`REPORT_ONLY` in `utilities/lib/check-app.py`, with the reason for each): their findings show
in the log and don't fail the build. Any other app fails on its first finding, so a new app
starts clean and stays clean. A new app is never added to the list. A line that must stay (a color that is the
data, such as a picker's swatches) ends with `// check-app: allow` and a comment saying why.

The checks are patterns, not a compiler: they catch the usual ways an app drifts, and a clean
result is not a review. Look at the render.

## 3. The skill: `.claude/skills/rivet-app`

[`SKILL.md`](../.claude/skills/rivet-app/SKILL.md) is the step-by-step: generate, build and
render before changing anything, fill in the data, page, sidebar, toolbar, menus and settings in
that order, run `rivet-build check`, render and compare with the reference pictures
(`docs/screenshots/rivet-calendar-wide.png`, `readme-notes-modern.png`, `readme-files-modern.png`).
Its "use this, not that" table names the crate function for each common piece. AI assistants load
it when they start an app; it reads as well for people.

To see what a piece looks like before using it, [Components](components.md) shows each shared part
in light and dark with the call that draws it, and [the anatomy](ecosystem.md#anatomy-of-a-rivetsoft-app-window)
numbers every part of a window.
