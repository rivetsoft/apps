# Copy: one source for every app's public words

An app says the same thing about itself everywhere: its package list summary, its launcher entry,
its README, Rivet Manager's list and the website. Those words live in one place, the app's
`[package.metadata.rivet.copy]`, and `rivet-build copy sync` writes the rest from it. Changing a
headline is one edit and one command.

```toml
[package.metadata.rivet.copy]
headline = "Panefully easy. Terminally addicting."
line = "Tabs and split panes in six layouts. …"
short = "A terminal with tabs and split panes, in your desktop's colors"
promo = "A super terminal"
pending = false
```

- **headline**: the playful one. A scene, a tease or a pun that's about what the app does. Ends
  in a period (or the "!" or "…" it was picked with).
- **line**: the plain line under it, one or two sentences of real features that make the
  headline true. Every claim is checked against the code.
- **short**: the summary a package list shows with no headline above it. Plain, no period, under
  80 characters.
- **promo**: the promo video's caption, when it has one. Not written anywhere yet.
- **pending**: the headline is waiting for Aaron's pick, so this is the text from before.
  check-copy lists its findings and doesn't fail on them.

The site's home page words and the call to action are `[copy.home]` and `[copy.cta]` in
`rivet.toml`, beside the rules. The call to action can have a `note`, the small print under it.
The Captain's rivet-voice skill says how to write each field;
the rules below are what a machine can check.

## Where each field goes

| Field | Written to |
| --- | --- |
| short | Cargo `description`; the `.desktop` `Comment`; `pkgdesc` in `packaging/arch/*/PKGBUILD` and the AUR recipes (and `.SRCINFO`), followed by `[copy]`'s `package-suffix` when the two fit in 80 characters and the short doesn't already name Rivetsoft; the blurb in Rivet Manager's catalog (`crates/rivet-install/catalog.json`); the `--help` banner after the program's name (`const HELP` in `main.rs`, or the English catalog's `help-title`, `help`, `cli-help-about` or `cli-help` for an app whose words are in Fluent) |
| headline and line | the README's lead, between `<!-- copy:lead -->` and `<!-- /copy:lead -->` |
| headline and short | the app's row in the main README's tables |
| all of them | `copy.json`, which the website vendors |

The Arch packages read the short at build time (`utilities/lib/arch.sh`), and `rivet-build new` writes a
copy block for a new app and syncs it, with the headline pending.

## The website

`copy.json` is the export. The site copies it into `src/data/copy.json` with
`npm run copy:sync` (from GitHub's main, or `RIVET_APPS=../apps` for a checkout) and commits it,
the way it vendors the developer docs. Each app's `line` on the site (cards, menus) is the
headline, its `summary` (the generic page and the meta description) is the line, and every app
page's hero reads both. The site's own check (`npm run copy:check`) holds its words to the same
rules, read from the export.

## The rules

`rivet-build check-copy` runs in `check-app`, so CI fails on any of these:

| Rule | What it finds |
| --- | --- |
| drift | A place that says something other than the copy block. Run `rivet-build copy sync`. |
| built-with | "No GTK or Qt", "Rust and egui", "built on Rivet's core", "built with" and the like in a lead, summary or badge. How it's built goes in features, lower down. |
| british | A British spelling: colour, grey, centre, behaviour. |
| length | A headline over 56 characters (the longest picks are 52), or a short over 80. |
| name | A product's name used as an ordinary word in another product's words: riveting, a long shot, a recap, snip, fetch, peek, a vice. A product may play on its own name. |
| form | A short ending in a period, or a field left empty. |

`rivet-build check` also holds the block's shape: no empty field, and no period at the end of the short.

The lists are in `rivet.toml`'s `[copy]`, so adding a word is a data change, and the site reads the
same lists from the export.
