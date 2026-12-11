# Changelog

## 0.1.0

The command we make Rivet apps with, now yours to try. It's early: outside this repository, `dev`, `check`, `doctor`, `manifest` and `release APP --dry-run` work so far.

- First version: the `rivet` command for Rivet apps. `rivet new`, `dev`, `check`, `shot`, `bundle` and `release` work on an app from the `[package.metadata.rivet]` in its Cargo.toml, `rivet doctor` lists what this computer is missing to build and release them, and every `rivet-dev` command runs as `rivet COMMAND`.

