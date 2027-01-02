# Components

Every part a Rivetsoft app shares, as the shared crates draw it, in light and dark. Each section has
the call that draws it, when to use it, and the `rivet-build check` rule that finds an app drawing its own
version instead. If a part you need is here, use its call; if it's missing, add it to the crate
rather than to one app ([AGENTS.md](../AGENTS.md#1-code-through-the-crates)).

The pictures are drawn by the crates themselves through rivet_kit's software renderer, in the Rivet
scheme, so they change when the crates do. Remake them after changing a shared part:

```sh
rivet-build doc-pictures                  # every picture, light, dark and Retro
rivet-build doc-pictures --only toolbar   # one of them
```

(`utilities/rivet-dev doc-pictures` is the same command by its old name.) The program is
`utilities/gallery`; its scenes use sample data only. How the parts sit together in a window is
[the anatomy](ecosystem.md#anatomy-of-a-rivetsoft-app-window).

Paths below are in `rivet_look` unless they say otherwise.

- [Menus](#menus): [menu bar](#menu-bar), [hamburger](#hamburger-and-menu-tips), [right-click menu](#right-click-menu)
- [Along the top](#along-the-top): [toolbar](#toolbar), [search box](#search-box), [tabs](#tabs)
- [Sidebars and lists](#sidebars-and-lists): [sidebar](#sidebar), [list](#list), [people](#people)
- [Telling](#telling): [status bar](#status-bar), [toast with Undo](#toast-with-undo), [empty page](#empty-page), [progress and waiting](#progress-and-waiting)
- [Asking](#asking): [deleting](#a-question-that-deletes), [three answers](#three-answers), [a name](#asking-for-a-name), [facts](#facts-with-one-close)
- [Controls](#controls)
- [Preferences](#preferences): [Appearance](#appearance), [Keyboard](#keyboard), [About](#about)
- [Icons](#icons), and every icon by name on [Icons](icons.md)

## Menus

Write the menus once, as `fn menus(&mut self, m: &mut rivet_menu::Menus)`. The bar, the hamburger,
the panel's App Menu and right-click menus all draw from it, in `rivet_menu::menu_style`.

### Menu bar

| Light | Dark |
| --- | --- |
| ![The menu bar with the File menu open, light](screenshots/components/menu-bar-light.png) | ![The menu bar with the File menu open, dark](screenshots/components/menu-bar-dark.png) |

```rust
egui::MenuBar::new().ui(ui, |ui| self.menus(&mut rivet_menu::Menus::draw(ui), ctx));
```

**When:** Above the toolbar, where the bar is on: by default in Files, Edit, Notes, FTP and Mail. `self.appmenu.placement(show_menubar)` (`rivet_menu::AppMenu`) says whether it's the bar, the hamburger or the panel this frame.

**Check:** `menus` (menus not written through `rivet_menu`), `no-menu` (a window with no menu), `own-menu-style`.

### Hamburger and menu tips

| Light | Dark |
| --- | --- |
| ![The hamburger menu open, with a tip on Report a Problem, light](screenshots/components/hamburger-light.png) | ![The hamburger menu open, with a tip on Report a Problem, dark](screenshots/components/hamburger-dark.png) |

```rust
rivet_menu::hamburger(ui, "Menu", |m| self.menus(m, ctx));
// a row that needs a line of explanation:
m.item_tip("Report a Problem", "", true, "Opens the issue page in your web browser");
```

**When:** At the toolbar's right end in an app with the bar off. Leave it out while Rivet Shell's App Menu shows the menus. A tip is for a row whose name can't say everything; the App Menu shows the row without it.

**Check:** `no-menu`, `own-menu-style`.

### Right-click menu

| Light | Dark |
| --- | --- |
| ![A right-click menu on a list row, light](screenshots/components/context-menu-light.png) | ![A right-click menu on a list row, dark](screenshots/components/context-menu-dark.png) |

```rust
rivet_menu::context(&response, |m| {
    if m.item("Rename", "F2", true) { self.rename(); }
});
```

**When:** On anything with actions of its own: a row, a tab, a file. Every row in it is also in the menus.

**Check:** `own-context-menu` (egui's `context_menu`).

## Along the top

### Toolbar

| Light | Dark |
| --- | --- |
| ![A toolbar with glyph buttons, a search box and the hamburger, light](screenshots/components/toolbar-light.png) | ![A toolbar with glyph buttons, a search box and the hamburger, dark](screenshots/components/toolbar-dark.png) |

```rust
toolbar::panel("toolbar", v.panel_fill).show(ui, |ui| {
    toolbar::icon_button(ui, Glyph::Back, "", "Back", enabled, false, true, toolbar::BUTTON);
    toolbar::menu_button(ui, "Menu", |ui| …);
});
```

**When:** Every window with buttons above its content: always `toolbar::HEIGHT` (50) tall, buttons `toolbar::BUTTON` (34×32), groups `GROUP_GAP` apart. `flex_row` and `editor` make a toolbar the person can arrange.

**Check:** `own-glyphs` for its symbols. No rule finds a toolbar laid out by hand yet; the [target state](ecosystem.md#target-state) lists the apps still doing it.

### Search box

| Light | Dark |
| --- | --- |
| ![An empty search box and one with text, light](screenshots/components/search-light.png) | ![An empty search box and one with text, dark](screenshots/components/search-dark.png) |

```rust
let out = search::SearchBox::new(&mut self.query, "search", "Search").width(240.0).show(ui);
```

**When:** Every search and filter field. `.results(…)` hands Up, Down and Return to a list of results.

**Check:** `own-search` (a text field hinted Search…, Find… or Filter…).

### Tabs

| Light | Dark |
| --- | --- |
| ![A tab strip with three tabs, one with changes not saved, light](screenshots/components/tabs-light.png) | ![A tab strip with three tabs, one with changes not saved, dark](screenshots/components/tabs-dark.png) |

```rust
let out = tabs::TabStrip::new("tabs", accent).show(ui, &tabs, active);
```

**When:** Documents or places open side by side (Edit, Terminal, Files, Mail). `tabdrag` reorders them and tears them off.

**Check:** None yet.

### Split panes

```rust
let rects = tab.layout.rects(area, tab.panes.len(), tab.focus, panes::GAP);
// draw each pane in its rect, then:
panes::edge(ui.painter(), rect, &v, accent, retro, i == tab.focus, tab.panes.len() > 1);
```

**When:** Two or more of an app's places in one tab (Terminal's panes, Mail's reading panes). `Layout` arranges them (Tall, Fat, Grid, Side by Side, Stacked, One at a Time), `step` and `swap_with` move between them and reorder them, `edge` marks the focused one and dims the others, and `radius` is their corner. The app keeps the panes and draws what's in them. Files' split view takes its two halves from `Layout::SideBySide`. Panes side by side that the person resizes (Mail's reading panes) use `dividers`, which keeps each pane's share of the width and lets the gaps between them be dragged; `across` places them by those shares.

**Check:** None yet.

## Sidebars and lists

### Sidebar

| Light | Dark |
| --- | --- |
| ![A navigation sidebar and a tree sidebar, light](screenshots/components/sidebar-light.png) | ![A navigation sidebar and a tree sidebar, dark](screenshots/components/sidebar-dark.png) |

```rust
egui::Panel::left("sidebar").exact_size(sidebar::NAV_WIDTH).frame(sidebar::frame(&v)).show(ui, |ui| {
    sidebar::heading(ui, "Places");
    sidebar::row(ui, icon.as_ref(), "Documents", "24", selected);
});
```

**When:** Navigation: `sidebar::NAV_WIDTH` (220) with `sidebar::row` (32 high). A tree or two-line rows: `sidebar::TREE_WIDTH` (260) with `list::Row::tree`. `sidebar::empty` is a pane with nothing in it.

**Check:** None yet; `own-color` and `own-radius` catch a highlight of the app's own.

### List

| Light | Dark |
| --- | --- |
| ![A list with a sortable header, a folder open and one row selected, light](screenshots/components/list-light.png) | ![A list with a sortable header, a folder open and one row selected, dark](screenshots/components/list-dark.png) |

```rust
list::header(ui, &columns, &mut self.sort);
list::Row::new("Kitchen shelves.svg").detail("84 KB").tree(1, None).selected(true).stripe(i).show(ui);
```

**When:** Rows of files, messages, tracks or people. The selected row is the tint and border of `theme::paint_selected`. `.tree(depth, Some(&mut open))` adds the disclosure triangle; `list::disclosure` folds a group. A list that draws its own rows (Files') paints each with `list::paint`.

**Check:** None yet; `own-color` catches a selection color of the app's own.

### People

| Light | Dark |
| --- | --- |
| ![Two-line rows with avatars, light](screenshots/components/people-light.png) | ![Two-line rows with avatars, dark](screenshots/components/people-dark.png) |

```rust
list::Row::new(name).second(address).lead(Lead::Avatar { name, color: widgets::avatar_color(name) }).show(ui);
```

**When:** Contacts, mail and anything about a person. `widgets::avatar` draws one alone.

**Check:** `own-helper` for initials and avatar colors written again.

## Telling

### Status bar

| Light | Dark |
| --- | --- |
| ![A status bar with work under way and a problem with a fix, light](screenshots/components/status-bar-light.png) | ![A status bar with work under way and a problem with a fix, dark](screenshots/components/status-bar-dark.png) |

```rust
self.lines.say(ctx, status::Line::working("Copying 3 files"));
self.lines.panel(ui, "status");   // or status::bar(ui, &lines) in a bar you lay out
```

**When:** What the app is doing and what went wrong, one line each, with a fix button. `status::Lines` keeps them and takes them down on time: a done line after 6 s, one with Undo after 10 s, a problem when it's fixed or dismissed.

**Check:** None yet.

### Toast with Undo

| Light | Dark |
| --- | --- |
| ![A toast saying files moved to the trash, with Undo, light](screenshots/components/toast-light.png) | ![A toast saying files moved to the trash, with Undo, dark](screenshots/components/toast-dark.png) |

```rust
self.lines.say(ctx, status::Line::undo("Moved 3 files to the trash"));
self.lines.toast(ctx, "toast");
```

**When:** The same lines, floating over the bottom of a window with no status bar. `toast_at` puts them elsewhere, as Cinema does above its controls.

**Check:** None yet.

### Empty page

| Light | Dark |
| --- | --- |
| ![An empty page with an icon, a title, a line and a button, light](screenshots/components/empty-page-light.png) | ![An empty page with an icon, a title, a line and a button, dark](screenshots/components/empty-page-dark.png) |

```rust
if empty::page(ui, icon.as_ref(), "No files here", "Drop files here, or make a folder.", "New Folder") { … }
```

**When:** A whole page with nothing in it: title 18 pt, 30% from the top, at most one button.

**Check:** None yet.

### Progress and waiting

| Light | Dark |
| --- | --- |
| ![A progress bar, a sound level and two spinners, light](screenshots/components/progress-light.png) | ![A progress bar, a sound level and two spinners, dark](screenshots/components/progress-dark.png) |

```rust
widgets::progress_bar(ui, 0.62, 8.0, "Copying");
widgets::spinner(ui);       // 14, inline
widgets::page_spinner(ui);  // 28, a page
```

**When:** Work with a known end, or waiting. `widgets::level` is a sound meter.

**Check:** `own-spinner` (egui's spinner).

## Asking

Each dialog is called every frame while it's open and gives the answer in the frame it's answered.
Buttons are named for what they do, never OK.

### A question that deletes

| Light | Dark |
| --- | --- |
| ![A question with an outlined Delete button and Keep It, light](screenshots/components/dialog-danger-light.png) | ![A question with an outlined Delete button and Keep It, dark](screenshots/components/dialog-danger-dark.png) |

```rust
dialog::confirm(ctx, "delete", &dialog::Question::danger("Delete “Old drafts”?", "Delete").line("It can't be undone."))
```

**When:** Anything that removes or loses something. Return and Esc keep; only a click on Delete deletes. `Question::new` is a plain yes or no, with Cancel.

**Check:** `own-dialog` (an `egui::Modal` of the app's own).

### Three answers

| Light | Dark |
| --- | --- |
| ![Save, Don't Save in red, and Cancel, light](screenshots/components/dialog-choose-light.png) | ![Save, Don't Save in red, and Cancel, dark](screenshots/components/dialog-choose-dark.png) |

```rust
dialog::choose(ctx, "save", &dialog::Question::new("Save changes to “Garden plan”?", "Save"), "Don't Save")
```

**When:** Closing something with changes not saved. Gives `Choice::Yes`, `Lose` or `Keep`.

**Check:** `own-dialog`.

### Asking for a name

| Light | Dark |
| --- | --- |
| ![A dialog asking for a folder's name, light](screenshots/components/dialog-ask-light.png) | ![A dialog asking for a folder's name, dark](screenshots/components/dialog-ask-dark.png) |

```rust
dialog::ask(ctx, "name", &dialog::Question::new("New Folder", "Create"), &mut self.name, "Name")
```

**When:** One line of text: a name, an address. `ask_secret` shows dots for a password.

**Check:** `own-dialog`.

### Facts with one Close

| Light | Dark |
| --- | --- |
| ![An information sheet about a file, light](screenshots/components/dialog-info-light.png) | ![An information sheet about a file, dark](screenshots/components/dialog-info-dark.png) |

```rust
dialog::info(ctx, "facts", "Garden plan.pdf", |ui| prefs::grid(ui, "facts", |ui| …))
```

**When:** Properties and details, nothing to answer. `dialog::modal` is a bigger dialog the app lays out itself, in the same frame.

**Check:** `own-dialog`.

## Controls

### Buttons, switches and choices

| Light | Dark |
| --- | --- |
| ![Buttons, a tag, a switch, a check box and a segmented choice, light](screenshots/components/buttons-light.png) | ![Buttons, a tag, a switch, a check box and a segmented choice, dark](screenshots/components/buttons-dark.png) |

```rust
widgets::primary_button(ui, "Save");
widgets::danger_button(ui, "Delete");
ui.add(widgets::with_role(ui, egui::Button::new("Remove Account…"), glow::Role::Danger));
widgets::switch(ui, &mut on, true, "Sync");
widgets::checkbox(ui, &mut on, None, "Show hidden files");
widgets::segmented(ui, &mut view, &[(View::Icons, "Icons"), (View::List, "List")]);
widgets::tag(ui, "Alpha", color);
```

**When:** One primary button per dialog or page; danger only for what removes something. `segmented` picks one of a few views.

**Glow:** primary and danger buttons glow under the pointer, in the accent and red (`glow`). `with_role` gives a button that keeps its plain look a glow of its own: `Danger` for Remove or Forget, `Confirm` (green) for a yes such as Allow. Ordinary buttons don't glow. The desktop turns it off with `glow=off` in its look file, which every app's Appearance page and Rivet Shell's Settings switch.

**Check:** `own-color`, `own-radius`, `own-font`, `own-on-color` (text on a fill is `theme::on`).

## Preferences

Every app's Preferences is `prefs::show`: an in-app window with the sidebar of pages the window's
full height (search from seven pages), each page's title and one line under it, and cards.

### Appearance

| Light | Dark |
| --- | --- |
| ![Preferences on the Appearance page, light](screenshots/components/prefs-appearance-light.png) | ![Preferences on the Appearance page, dark](screenshots/components/prefs-appearance-dark.png) |

```rust
prefs::show(ctx, &mut self.win, &tabs, current, true, |ui| match page {
    Page::Appearance => { prefs::appearance(ui, palette.as_ref(), &mut self.s.look); }
    …
});
```

**When:** Every app with a window. Pages are `prefs::Tab::new(label, icon).about(line)`; settings sit on `prefs::card(ui, title, |ui| …)`, in two columns with `prefs::grid`.

**Check:** `prefs` (Preferences not drawn by `prefs::show` or `prefs::layout`), `own-accent`.

### Keyboard

| Light | Dark |
| --- | --- |
| ![Preferences on the Keyboard page, light](screenshots/components/prefs-keyboard-light.png) | ![Preferences on the Keyboard page, dark](screenshots/components/prefs-keyboard-dark.png) |

```rust
Page::Keyboard => prefs::card(ui, "Keys", |ui| prefs::keys(ui, "keys", KEYS)),
```

**When:** Every app: what each key does, kept in step with the menus.

**Check:** `prefs`.

### About

| Light | Dark |
| --- | --- |
| ![Preferences on the About page, light](screenshots/components/about-light.png) | ![Preferences on the About page, dark](screenshots/components/about-dark.png) |

```rust
Page::About => prefs::about(ui, icon.as_ref(), "Rivet Stopwatch", env!("CARGO_PKG_VERSION"), LINE),
```

**When:** Last in the sidebar, set apart (`Tab::apart`), with no heading.

**Check:** `prefs`.

## Icons

Rivetsoft has five sets of icons, each for its own job. [Icons](icons.md) lists every one by name, with
the call that draws it, in light and dark, Modern and Retro.

Which icons an app draws files with is one choice, `rivet_look::icons::IconSet`: Rivet's set (the default, an empty `icon_theme=`), the desktop's theme (`system`) or an installed theme by name. An app with no setting for it uses `IconSet::default()`.

| Set | For | Draw it with |
| --- | --- | --- |
| `rivet_look::glyphs` | Controls: toolbar buttons, player controls, close, find, zoom, the Keyboard and About pages' symbols | `toolbar::icon_button(ui, Glyph::…, …)`, `glyphs::paint(painter, rect, glyph, color)`, `glyphs::show(ui, glyph, size)` |
| `rivet_look::builtin_icons` | Files, folders, drives and places in Rivet's own color icons, colored from the palette: the default in every app; and symbolic icons for toolbars, sidebars and Preferences by freedesktop name | `IconTheme::for_set(&set)` and `use_set(&set, BuiltinColors::new(accent, visuals))` each frame, then `texture`; `IconTheme::symbol` for its symbolic icons |
| The desktop's icon theme | App icons, names Rivet's set has no icon for, and files when the person picks a theme (`IconSet::System` or `IconSet::Theme`), found through `rivet_look::icons` | `IconTheme::for_set`, `texture`, `mask` |
| `rivet_look::mdi` | File types in Rivet Edit's file tree and tabs (Material Design Icons, one color each) | Edit's own code |
| `rivet_look::nerd` | Terminal mode: every built-in icon name mapped to a Nerd Font glyph | `IconTheme::set_nerd` |

**Known overlap:** builtin_icons' symbolic UI icons (`s:back`, `s:forward`, `s:up`, `s:reload`,
`s:search`, `s:add`, `s:trash`, `s:info`, `s:close`, `s:menu`, `s:check`, `s:sidebar`) draw the
same things as glyphs (`Back`, `Forward`, `Up`, `Refresh`, `Find`, `Add`, `Trash`, `Info`,
`Close`, `Menu`, `Check`, `Sidebar`). Older toolbars still ask for them by icon name. A new
control uses the glyph.

**Check:** `own-glyphs` finds an icon set painted by the app (`enum Glyph`, `fn …glyph(…)`).

### Every glyph

All of `Glyph::ALL`, by name, drawn by `glyphs::paint`. Retro draws them a fifth heavier
(`glyphs::weight`), as its ink is.

| | Light | Dark |
| --- | --- | --- |
| Modern | ![Every glyph, Modern, light](screenshots/components/glyphs-light.png) | ![Every glyph, Modern, dark](screenshots/components/glyphs-dark.png) |
| Retro | ![Every glyph, Retro, light](screenshots/components/glyphs-retro-light.png) | ![Every glyph, Retro, dark](screenshots/components/glyphs-retro-dark.png) |
