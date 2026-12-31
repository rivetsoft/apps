# Contributing to Rivet

Thanks for helping. The full guide is on the website:

- [Contributing](https://rivetsoft.org/docs/contributing/): setting up, the map of the workspace, checks, screenshots, changelogs, commits and pull requests.
- [The Rivet ethos](https://rivetsoft.org/docs/contributing/ethos/): what Rivet is built on, and why.
- [Building a Rivet app](https://rivetsoft.org/docs/contributing/building-an-app/): an outline for a new app, from the first folder to its first release.

[AGENTS.md](AGENTS.md) has the full map of apps and crates, [docs/README.md](docs/README.md) lists every write-up in `docs/`, and [docs/development.md](docs/development.md) covers the build profiles and releases. The essentials:

## Where to start

Issues labeled [good first issue](https://github.com/rivetsoft/apps/labels/good%20first%20issue) are small and say which files to read and how to test the change. [help wanted](https://github.com/rivetsoft/apps/labels/help%20wanted) marks bigger pieces. Say on an issue that you're taking it, and ask there if anything is unclear.

## Build and check

You need Rust 1.95 or newer, and the headers for xkbcommon and PAM (`libxkbcommon-dev` and `libpam0g-dev` on Debian and Ubuntu, `libxkbcommon-devel` and `pam-devel` on Fedora). Plain `cargo build` builds Rivet Files only; name any other app with `-p`.

```sh
cargo build -p rivet-notes                               # one app
cargo test -p rivet-notes                                # its tests
cargo clippy --workspace --exclude softcore --exclude softcore-settings --all-targets -- -D warnings
                                                         # what CI runs: any warning fails it
utilities/rivet-dev check-app rivet-notes                # what drifts from the shared look and words
target/debug/rivet-notes --screenshot out.png            # see the change, with no display
```

`check-app` also runs in CI, for every app. It points out an app's own colors, radii or fonts where the shared crates have one, and words that break [the copy rules](.claude/skills/rivet-copy/SKILL.md). [docs/testing.md](docs/testing.md) covers the launch tests on stock distributions.

CI builds, tests and lints the whole workspace with `--locked`, so commit `Cargo.lock` with any dependency change, and run `utilities/rivet-dev flatpak-sources` when it gains a crate.

## Softcore

Softcore, the compositor, is in `apps/softcore` and builds like the apps (`cargo build -p softcore`), with more system libraries and their headers: libseat, libinput, libudev, libgbm, libdrm, libxkbcommon, EGL, libwayland, PipeWire, libdisplay-info, and clang for the PipeWire bindings. It is a workspace member but not part of `--workspace` checks in CI: its own job builds, tests and lints it when it or a crate it uses changes. `target/debug/softcore` opens in a window from a desktop, and `--headless` runs a display in memory for checks and screenshots. [apps/softcore/docs/manual.md](apps/softcore/docs/manual.md) explains every setting. Softcore works the way niri does, and no niri code is in it.

## Changelog

For anything a person would notice, add a bullet, written for that person, in a new file `apps/<app>/changes/<short-name>.md` rather than in `CHANGELOG.md`; `utilities/rivet-dev changes APP` shows what the next release will say. Don't bump versions or tag by hand. Use American spelling: color, behavior, canceled.

## Commits

One subject line, `App Name: what changed`, in plain words (`Rivet Shell: notifications get their own panel`), with a short body when the reason isn't obvious. Commit only the files of your change.

## Clean room

Rivet is original work. Don't paste code from other projects; read their docs and write our own. Rivet stays MIT or Apache-2.0: nothing under the GPL, AGPL or LGPL is bundled or linked when building. An app that needs such a library uses the system's copy at run time, or runs it as a separate program.

## Written by hand or with AI

Most of Rivet's code is written with AI coding tools, with the maintainer directing the design and reviewing what lands. Contributions written by hand and contributions written with AI are both welcome. Either way, they go through the same checks and the same review, and the clean-room rule above applies to both: you are the one sending it, so make sure you understand the change and that it's original.

## Bugs

Open an issue in [rivetsoft/apps](https://github.com/rivetsoft/apps/issues) with the app, its version (`--version`), your distribution and your desktop or compositor, and the steps that make it happen. For Softcore, add your GPU and how you started it (TTY, login screen or a window). Say so if you run the Edge channel. After a crash, the app's Report on GitHub button fills in an issue for you to check and send.

## License

By contributing, you agree that your work is licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at the user's option, like the rest of Rivet.
