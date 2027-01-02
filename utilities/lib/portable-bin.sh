#!/bin/sh
# Path of the glibc-pinned dist binary (after utilities/lib/portable-build.sh).
set -eu
here=$(CDPATH= cd -- "$(dirname "$0")" && pwd)
root=$(CDPATH= cd -- "$here/../.." && pwd)
triple=$("$here/gnu-triple.sh")
# RIVET_BIN is the program (rivetfetch), else the package's name (RIVET_PKG); rivet-files by default.
printf '%s\n' "${CARGO_TARGET_DIR:-$root/target}/$triple/dist/${RIVET_BIN:-${RIVET_PKG:-rivet-files}}"
