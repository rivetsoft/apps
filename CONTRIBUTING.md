# Contributing to Rivet

Thanks for helping. The full guide is on the website:

- [Contributing](https://rivetsoft.github.io/docs/contributing/): setting up, the map of the workspace, checks, screenshots, changelogs, commits and pull requests.
- [The Rivet ethos](https://rivetsoft.github.io/docs/contributing/ethos/): what Rivet is built on, and why.
- [Building a Rivet app](https://rivetsoft.github.io/docs/contributing/building-an-app/): an outline for a new app, from the first folder to its first release.

[AGENTS.md](AGENTS.md) has the full map of apps and crates, and [docs/development.md](docs/development.md) the build profiles and releases. The essentials:

## Build and check

You need Rust 1.88 or newer. Plain `cargo build` builds Rivet Files only; name any other app with `-p`.

```sh
cargo build -p rivet-notes                               # one app
cargo test -p rivet-notes                                # its tests
cargo clippy --workspace --all-targets -- -D warnings    # what CI runs: any warning fails it
target/debug/rivet-notes --screenshot out.png            # see the change, with no display
```

CI builds, tests and lints the whole workspace with `--locked`, so commit `Cargo.lock` with any dependency change, and run `utilities/rivet-dev flatpak-sources` when it gains a crate.

## Changelog

Add a bullet under `## Unreleased` in the app's `CHANGELOG.md` for anything a person would notice, written for that person. Never make a second Unreleased section, and don't bump versions or tag by hand. Use American spelling: color, behavior, canceled.

## Commits

One subject line, `App Name: what changed`, in plain words (`Rivet Shell: notifications get their own panel`), with a short body when the reason isn't obvious. Commit only the files of your change.

## Clean room

Rivet is original work. Don't paste code from other projects; read their docs and write our own. Rivet stays MIT or Apache-2.0: nothing under the GPL, AGPL or LGPL is bundled or linked when building. An app that needs such a library uses the system's copy at run time, or runs it as a separate program.

## Bugs

Open an issue in [rivetsoft/apps](https://github.com/rivetsoft/apps/issues) with the app, its version (`--version`), your distribution and your desktop or compositor, and the steps that make it happen. Say so if you run the Edge channel. After a crash, the app's Report on GitHub button fills in an issue for you to check and send.

## License

By contributing, you agree that your work is licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at the user's option, like the rest of Rivet.
