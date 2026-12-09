# Rivet CLI

`rivet` is the command for Rivet apps: it makes a new app, runs it, checks it against the shared
crates, draws its README pictures, bundles it and releases it. It works on any Cargo package with
a `[package.metadata.rivet]` table in its Cargo.toml, and on a workspace of them with a `rivet.toml`
at the top, like this repository. The design, the metadata's fields and how a project outside this
repository differs are in [docs/cli.md](../../docs/cli.md).

It's an early version: in this repository, most commands run the scripts in `utilities/lib/`, as
`utilities/rivet-dev` does, so they behave exactly as before. Outside it, `rivet dev`, `check`,
`doctor`, `manifest` and `release APP --dry-run` work so far.

## Install

```sh
cargo install --locked --path apps/rivet-cli      # ~/.cargo/bin/rivet
utilities/rivet-dev link cli --user               # or a link to this folder's build, in ~/.local/bin
```

Until Rivet Files' program is renamed `rivet-files`, Files is also called `rivet`. Whichever comes
first on your PATH runs: `rivet --version` says `rivet 0.1.0` for this one. `cargo build` in the
workspace puts both programs at `target/debug/rivet` until then, so `link cli` builds this one in
`target/rivet-cli/` instead.

## Commands

```
rivet new NAME --line "SENTENCE"     a new app, from the shared crates, held back from release
rivet dev notes [-- ARGS]            build and run it
rivet check notes                    its metadata, then check-app's rules
rivet shot notes [OUT.png]           its README pictures, or one picture at 1280x800
rivet bundle notes [--dry-run]       its AppImage in dist/
rivet release notes --dry-run        what releasing it would do, step by step, with its notes
rivet release bump|ship|live notes   the release steps (rivet release --help)
rivet doctor [APP]                   what this computer is missing
rivet manifest [APP] [--sh]          what rivet knows about the apps
```

Every `utilities/rivet-dev` command is a `rivet` command too, with the same options:
`rivet apps`, `rivet changes notes`, `rivet edge notes`, `rivet welcome-e2e` and the rest.
`rivet help` lists them.

## License

MIT or Apache-2.0, like the rest of the repository.
