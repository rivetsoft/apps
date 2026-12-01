# Rivet Edit

A lightweight code editor, the fourth Rivet app. It reuses the shared crates: `rivet-look` (theme,
desktop colors, fonts, icons, in-app windows, the quick panel and its fuzzy matching, the
highlighter's colors) and `rivet-kit` (screenshots for checks).

**Status:** just started (0.1.0, unreleased). Screenshots: `utilities/rivet-dev edit-screenshots`.

## Highlighting

Tree-sitter (`tree-sitter-highlight`) with the grammars' own highlight queries, for Rust, Python,
JavaScript, TypeScript, TSX, JSON, Bash, C, C++, Go, HTML, CSS, TOML and YAML. A `.h` file is C
unless its first 16 KB use something only C++ has (`namespace`, `class`, `template`, `std::`). Captures map onto the
theme's code colors (`rivet_look::highlight::Colors`): keywords, strings, numbers and constants,
comments, functions, types, punctuation. Other files use the shared highlighter. The colored
layout is cached until the text, colors or font change, and files over 1.5 MB are shown plain.

Adding a language: its grammar crate in `apps/rivet-edit/Cargo.toml`, a `Lang` in `syntax.rs`
(file endings, grammar, query), then `utilities/rivet-dev flatpak-sources` (the Flatpak build
fetches the whole lockfile offline).

## Folding and Expand Selection

`structure.rs` keeps a syntax tree per tab on a thread of its own (the highlighter keeps none):
each edit is reparsed from the last tree, about 13 ms for a 2.3 MB file against 1.4 s for a
first parse, and the fold points are worked out there too (about 40 ms at that size), so a frame
never waits on either. Files over 1.5 MB get no tree, as they get no colors.

Every node over more than one line folds from its first line. The hidden lines stop before the
code comes back to that line's indentation (a closing brace, `} else {`, Python's `else:`); when
that's the very next line and the first line ends with an opening bracket (a Go or C `switch`, an
unindented namespace) they run to the end short of the closing line. Where several nodes start on
one line, the one hiding the most wins.

Folded lines are character ranges, moved along with each edit as it happens (`Text::take_change`)
and given the new tree's range for their first line when it arrives. Their lines take no height
in the layout (`lines::Cache`), so the text view, its cursor and selection all still see the
whole text; a cursor that moves into them steps over them, and one sent there (Go to Line, a
search result, a definition) opens them. An edit inside a fold opens it.

Expand Selection walks up from the smallest node around the selection; Shrink Selection goes back
through the steps taken. Checks: `RIVET_EDIT_FOLD=all` or a list of lines, `RIVET_EDIT_EXPAND=N`.

## The text view

The code is shown by Edit's own view (`gui/view.rs`) rather than egui's text box, which copies
and lays out the whole text every frame. Each line is laid out on its own (`lines.rs`), properly
near the screen and as a stand-in of the same size elsewhere, with the top of every line kept, so
drawing, clicks and the cursor's moves only look at the lines they touch. The cursor and selection
are kept where egui's text box keeps them, so the rest of the editor moves them as before; input
methods compose in place, and a screen reader is given the lines on screen. Words for suggestions
are counted once (on another thread for a large file) and kept up to date edit by edit
(`words.rs`). `utilities/rivet-dev edit-bench` times it on a 100,000-line file, and
`gui/scenarios.rs` runs the whole window headlessly for what only shows there (problems
underlined in place, suggestions waiting for a large file's words). Not done yet: accesskit's
`SetValue` (a screen reader replacing the whole text) and egui's macOS-only Emacs keys.

## Workspaces

A folder's files are listed (up to 20,000), skipping `.git`, `.hg`, `.svn`, `node_modules`,
`target`, `__pycache__`, `.venv`, `venv` and `.cache`. The list refreshes every two seconds, and
open files changed elsewhere reload when they have no changes here.

## Next

Find and replace, a project-wide search, multiple cursors, more languages, an outline from
tree-sitter, Git status in the tree, and a terminal panel.
