# Rivet Build

![The rivet-build command in Rivet Terminal, listing the apps in this repository with their kind, channel and version](../../docs/screenshots/rivet-build-wide.png)

`rivet-build` is the command for Rivetsoft apps: it makes a new app, runs it, checks it against the shared
crates, draws its README pictures, bundles it and releases it. It works on any Cargo package with
a `[package.metadata.rivet]` table in its Cargo.toml, and on a workspace of them with a `rivet.toml`
at the top, like this repository. The design, the metadata's fields and how a project outside this
repository differs are in [docs/cli.md](../../docs/cli.md).

It's an alpha: in this repository, most commands run the scripts in `utilities/lib/`, as
`utilities/rivet-dev` does, so they behave exactly as before. Outside it, `rivet-build dev`, `check`,
`doctor`, `manifest` and `release APP --dry-run` work so far.

## Install

Rivet Manager and rivet-tui install it (`rivet-tui install build`), or download
`rivet-build-X.Y.Z-x86_64-linux.tar.gz` from its [releases](https://github.com/rivetsoft/apps/releases),
unpack it and run `./install.sh`, which puts `rivet-build` in `~/.local/bin`. The AppImage is the same
program in one file. From a checkout:

```sh
cargo install --locked --path apps/rivet-build      # ~/.cargo/bin/rivet-build
utilities/rivet-dev link build --user             # or a link to this folder's build, in ~/.local/bin
```

It was Rivet CLI, and its program `rivet`, until 0.5.0. Where it was installed under that name,
`rivet` stays as a link to `rivet-build` for now and says the new name each time it's run that way.
A `rivet` that is something else, such as Rivet Files' command from before it became `rivet-files`,
is never replaced or removed.

## Commands

```
rivet-build new NAME --line "SENTENCE"     a new app, from the shared crates, held back from release
rivet-build dev notes [-- ARGS]            build and run it
rivet-build check notes                    its metadata, then check-app's rules
rivet-build shot notes [OUT.png]           its README pictures, or one picture at 1280x800
rivet-build bundle notes [--dry-run]       its AppImage in dist/
rivet-build release notes --dry-run        what releasing it would do, step by step, with its notes
rivet-build release bump|ship|live notes   the release steps (rivet-build release --help)
rivet-build doctor [APP]                   what this computer is missing
rivet-build manifest [APP] [--sh]          what it knows about the apps
```

Every `utilities/rivet-dev` command is a `rivet-build` command too, with the same options:
`rivet-build apps`, `rivet-build changes notes`, `rivet-build edge notes`, `rivet-build welcome-e2e` and the rest.
`rivet-build help` lists them.

## License

MIT or Apache-2.0, like the rest of the repository.
