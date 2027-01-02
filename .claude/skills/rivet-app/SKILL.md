---
name: rivet-app
description: Build a new Rivet app, or a new feature in a small one, step by step - generate it with rivet-build new, fill it in with the shared crates, run rivet-build check, render it and compare it with the reference screenshots. Use it whenever you start an app in apps/, and when an app's look, Preferences, menus or settings drift from the others.
---

# Building a Rivet app

Rivet's apps look and behave like one system because every app takes its window, look, sidebar,
Preferences, menus and settings from the shared crates. Your job is to write only what is new about
the app (its data and its page) and take everything else from the crates. Follow the steps in
order. Don't skip the render: a screenshot is how you see what you made.

Run every command from the repository root (the folder with `Cargo.toml` and `AGENTS.md`). The
commands are the `rivet` command's (`docs/cli.md`); if `rivet --version` doesn't say `rivet 0.1.0`,
install it with `cargo install --locked --path apps/rivet-build`. `utilities/rivet-dev` is its old
name and takes the same commands (`new`, `check-app`, `app-shot`).

Before you draw anything, look at `docs/components.md`: every shared part, rendered, with the one
call that draws it. If a part you need is there, use that call.

## 1. Generate the app

```sh
rivet-build new stopwatch --title "Rivet Stopwatch" --line "Times things, with laps and a history."
```

- NAME is one lowercase word. The program becomes `rivet-stopwatch`, the folder `apps/rivet-stopwatch`.
- `--line` is one plain sentence on what the app does, at most 100 characters, no "!".
- It writes the app and lists it everywhere apps are listed: `utilities/lib/apps.sh` (with
  `HOLD=1`, so it is never released by accident), Rivet Manager's catalog
  (`order` in rivet.toml's `[catalog]` and `crates/rivet-install/catalog.json`; docs/catalog.md), the map in `AGENTS.md` and the list at the top of
  `Cargo.toml`. Don't edit those by hand. `rivet-build new stopwatch --remove` takes it all out again.

What you get, and what each file is for:

| File | What it holds | You change it to |
| --- | --- | --- |
| `src/main.rs` | `alloc::setup()`, `--help`, `--version`, `--install-desktop-entry`, `--screenshot`, the window | add command-line commands, if any |
| `src/app.rs` | the window: toolbar, sidebar, page, menus, keys, sample data | put in your data and your page |
| `src/prefs.rs` | Preferences: General, Appearance, Keyboard, About | add your settings to General (or a page) |
| `src/settings.rs` | `~/.config/rivet-stopwatch/settings` | add a field per setting |
| `data/rivet-stopwatch.desktop`, `.svg`, `-modern.svg` | launcher entry, placeholder icons (Retro and Modern) | leave; both icons are replaced before release |
| `README.md`, `CHANGELOG.md` | the README, "## Unreleased" | add a sentence or two |

## 2. Build it and look at it before changing anything

```sh
cargo build -p rivet-stopwatch
rivet-build check stopwatch                    # must list no findings
```

Render it in the Rivet colors, in a throwaway home (never your own settings). This is the same scene
the README pictures use:

```sh
rivet-build shot stopwatch /tmp/stopwatch.png
rivet-build shot stopwatch /tmp/stopwatch-prefs.png RIVET_STOPWATCH_PREFS=general
rivet-build shot stopwatch /tmp/stopwatch-light.png RIVET_STOPWATCH_THEME=light
```

Open the PNGs. You should see the toolbar band at the top, the sidebar on the left with the chosen
row on a pink tile, and the page set into a darker rounded area. That's the house look; keep it.
The sections and the list on the page (Inbox, Starred…) are only a placeholder to replace in step 3.

## 3. Fill in the app

Work in this order. After each step: `cargo build -p rivet-stopwatch`, render, look.

1. **Data.** Replace `Section`, `sample()` and the code that reads them (`new_item`, the title in
   `toolbar`, `sidebar`, `page`) with your app's own types. Rewrite `app.rs` freely; keep its frame
   (`ui()`), `menus`, `keys` and the screenshot hooks. The sample is what a real person might have:
   "Morning 5K", "Tea steeping", "Plan the week". Never "Run 1", "Item 2", "foo", "test" or
   anything personal. Screenshot runs always draw the sample; a real run starts from the person's
   saved data (empty the first time). Keep work that takes time (files, the network, programs) on a
   thread: a frame never waits. Something that changes every frame (a running clock) calls
   `ctx.request_repaint()` only while it runs.
2. **The page.** Draw it in `App::page`. Use `rivet_look::prefs::card(ui, "Title", |ui| …)` for a
   group on a card, `ui.label`, `ui.button`, `rivet_look::widgets::switch`. Rows of several columns
   go in `egui::Grid::new("id").num_columns(3).spacing([24.0, 10.0])` inside a card (`prefs::grid` is
   the two-column name-and-control layout for settings). A big readout is
   `egui::RichText::new(text).font(ui_font(64.0))`. For an empty page use
   `sidebar::empty(ui, "No laps yet", "Press Lap while the stopwatch runs.")`.
3. **The sidebar.** Rows are `sidebar::row(ui, icon, label, count, selected)` under
   `sidebar::heading(ui, "History")`; `count` is any short text at the right ("3", "28:14"), or "".
   Several headings are fine ("Now" with one row, then "History"). Icons come from
   `self.icons.symbol(ctx, &["name-symbolic"], 16.0)`. If the app has nothing to pick from,
   remove the sidebar panel and its toggle.
4. **Toolbar.** The app's main actions go in the toolbar, after the title. Icon buttons are
   `toolbar::icon_button(ui, icon, "fallback", "Tooltip (Key)", enabled, selected, true, BUTTON)`.
   A labeled action (Start, Lap) is
   `ui.add_enabled(running, egui::Button::new("Lap").min_size(egui::Vec2::new(64.0, BUTTON.y))).on_hover_text("Take a lap (L)")`.
   The ≡ menu stays at the right.
5. **Menus and keys.** Every action goes in `fn menus(&mut self, m: &mut Menus, ctx)` as
   `if m.item("Lap", "L", running) { self.lap(); }`. The same function draws the ≡ menu and the
   menus on Rivet Shell's panel. Give each key a line in `App::keys` and in `KEYS` in `prefs.rs`.
   A key without Ctrl (Space, L) uses `Modifiers::NONE` and only fires when no text field has the
   keyboard: wrap those in `if !ctx.egui_wants_keyboard_input() { … }`.
6. **A setting.** In `settings.rs`: a field, `file.flag("sound", true)` (or `file.value("laps_kept", 50u32)`,
   `file.text_or("name", "")`) in `from_file`, and `self.file.set("sound", self.sound)` in `save`.
   Show it in `prefs.rs` inside a card: `ui.checkbox(&mut self.s.sound, "Play a sound for each lap")`.
   Preferences saves when `self.s` changed. A new page (Sound) takes five small edits in `prefs.rs`:
   a `Page::Sound` variant; `Page::Sound` in `ALL` (before `Page::Keyboard`); its arms in `label`
   ("Sound"), `about` (one short line, sentence case) and `icons`
   (`&["audio-volume-high-symbolic"]`); and its arm in the `match page` in `prefs_window`, drawing
   its cards. The compiler lists any arm you miss.
7. **Things no crate does yet.** Sound: no crate plays one. Run a player that is on the computer
   (`canberra-gtk-play -i bell`, else `pw-play FILE`) with `rivet_xdg::launch::spawn`, and disable
   the setting with a short reason when neither is found. Anything else missing: write it in the
   app for now and say so in your report, so it can move into a crate.
8. **A screenshot hook** for anything you can't see by default: read an env var in `App::new`
   beside the others (`env("SCENE")` becomes `RIVET_STOPWATCH_SCENE`) and set up that state, with
   a line in the comment at the top of `app.rs`. `RIVET_STOPWATCH_CLICK=X,Y` clicks at frame 30.
9. **Words.** Read `.claude/skills/rivet-copy/SKILL.md` before writing any string. Short version:
   labels and checkboxes are sentence case ("Play a sound for each lap"); buttons and menu items are
   Title Case and 1 to 3 words ("Clear History"); no "!", no simply/just/easily/please/we; a hint is
   one sentence under 100 characters. No warning boxes or paragraphs: anything longer goes in
   `docs/guide-backlog.md`.

## Use this, not that

| For | Use | Not |
| --- | --- | --- |
| Starting the window | `rivet_kit::app::run` (already in main.rs) | `eframe::run_native` yourself |
| Colors | `ui.visuals()` (`text_color()`, `weak_text_color()`, `selection.bg_fill`, `panel_fill`, `extreme_bg_color`), `rivet_look::theme::status(ctx).danger` / `.success`, `rivet_look::style::drawn(ctx).nth(i)` for a set of distinct colors | `Color32::from_rgb(…)`, `Color32::RED`, hex |
| Corners | `rivet_look::theme::r_xs()`, `r_sm()`, `r_md()`, `r_lg()`, `r_button()` | `CornerRadius::same(6)`, `.corner_radius(8.0)` |
| Text size | `rivet_look::fonts::ui_font(15.0)`, `RichText::new(t).small()` / `.strong()` / `.monospace()` | `FontId::proportional(15.0)`, loading fonts |
| The look each frame | `self.look.frame(&ctx, &self.s.look.choice(), self.live())` (already there) | `ctx.set_visuals`, your own theme |
| Toolbar | `toolbar::frame`, `toolbar::icon_button`, `toolbar::menu_button` | a hand-drawn bar or ≡ |
| Page beside the sidebar | `toolbar::inset(&v, Around { left: true, .. })` | a plain `CentralPanel` |
| Sidebar | `sidebar::frame`, `sidebar::heading`, `sidebar::row` | `selectable_label` rows, your own highlight |
| Empty page | `sidebar::empty(ui, title, action)` | a big paragraph |
| Icons | `self.icons.symbol(ctx, &["name-symbolic"], 16.0)` | emoji, PNG files of your own |
| Preferences | `rivet_look::prefs::show` with `prefs::card`, `prefs::grid`, `prefs::keys` | `egui::Window`, your own sidebar |
| Appearance page | `prefs::appearance(ui, palette, &mut self.s.look)` | your own theme and accent pickers |
| About page | `prefs::about(ui, icon, title, version, line)` | a separate About window |
| Menus | `rivet_menu::Menus` in one `fn menus`, `AppMenu` (already wired) | `egui::MenuBar`, `ui.menu_button("File")` |
| Settings file | `rivet_xdg::settings::Settings` through `src/settings.rs` | serde, JSON, your own parser |
| Opening a link, file or folder | `rivet_xdg::launch::open_url`, `show_folder` | `Command::new("xdg-open")` |
| Choosing a file | `rivet_look::chooser::Chooser` with `rivet_xdg::portal::Ask` | a text field for a path |
| Windows inside the app (a dialog) | `rivet_look::windows::show` with a `WinState` | `egui::Window` |
| Quick open (Ctrl+P) | `rivet_look::quick::QuickPanel` | your own fuzzy search |

Before writing something not in this table, search the crates: `grep -rn "pub fn" crates/rivet-look/src/`.
If a second app will want it, it belongs in a crate, not your app.

## 4. Check, render, compare

```sh
cargo build -p rivet-stopwatch
cargo clippy -p rivet-stopwatch --all-targets -- -D warnings
cargo test -p rivet-stopwatch
rivet-build check stopwatch
rivet-build shot stopwatch /tmp/stopwatch.png
```

- **rivet-build check** prints each finding as `FILE:LINE: RULE: what`, then the fix for each rule. Fix every
  one; a new app fails CI on any finding. If a line really must stay (a color that is data, such as
  a color picker's swatches), end it with the comment `// check-app: allow` and say why in the comment.
- **Compare** your render with `docs/screenshots/rivet-calendar-wide.png`,
  `docs/screenshots/readme-notes-modern.png` and `docs/screenshots/readme-files-modern.png`. Check:
  the toolbar's height and title size match; the sidebar rows are the same height with the same
  pink tile; the page sits in the same darker rounded area; text sizes are the same; nothing is
  cramped against an edge; no color appears that isn't in those pictures.
- Render Preferences too (`RIVET_STOPWATCH_PREFS=general`, `about`) and the light theme.
- Format only the files you changed: `rustfmt --edition 2024 --config max_width=300,use_small_heuristics=Max apps/rivet-stopwatch/src/*.rs`.
  Never run plain `cargo fmt`.

## 5. Finish

- Save the README picture: `rivet-build shot stopwatch docs/screenshots/rivet-stopwatch-wide.png`.
  Then add the app to `utilities/lib/app-screenshots.sh`: its package in the `cargo build -p` line,
  a render line like `"$BIN/rivet-stopwatch" --screenshot "$OUT/rivet-stopwatch-wide.png"` beside the
  others, and its name in the comment at the top and the `echo` at the end.
- Write the README in plain words: what it does, what's there, what's missing (it's early alpha).
- Commit with the subject `Rivet Stopwatch: a stopwatch with laps and a history`.
- Changes after the first version go in fragments, `apps/rivet-stopwatch/changes/NAME.md`; never
  edit `CHANGELOG.md`.

## Common mistakes

- Drawing your own toolbar, sidebar highlight or Preferences window because it seemed quicker. The
  crates' versions follow Retro, the desktop's colors and accessibility; yours won't.
- A sample with placeholder text ("Item 1", "Lorem ipsum", "test"). Use believable content.
- Warning boxes, long hints, "!" in messages. One short sentence, or nothing.
- Saving settings in a screenshot run (the generated code can't: `rivet_kit::app::run` holds them).
- Forgetting a key in `KEYS` or a menu item for a toolbar button: every action is in the menus.
- Building and rendering an old binary: `cargo clippy` doesn't rebuild it, `cargo build` does.
