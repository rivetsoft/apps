#!/usr/bin/env python3
"""Add the crates in Cargo.lock that the Flatpak's offline crate list (cargo-sources.json)
is missing, in the same form as its other entries (the crate archive and its checksum file).
Run it after adding a dependency anywhere in the workspace: the Flatpak build fetches the
whole lockfile offline. Prints what it added. With --check it changes nothing and fails when
a crate is missing, which is how CI catches a stale list.

Crates from git (Softcore's pinned Smithay) are written by hand, after the crates.io ones: the
repository at its commit, a copy of each crate in it into cargo/vendor, and a source in the
config. --check fails when Cargo.lock has a git crate with no copy in the list."""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
LOCK = (ROOT / "Cargo.lock").read_text()
LIST = ROOT / "apps/rivet-files/packaging/flatpak/cargo-sources.json"

entries = json.loads(LIST.read_text())
pattern = r'\[\[package\]\]\nname = "([^"]+)"\nversion = "([^"]+)"\nsource = "registry\+https://github.com/rust-lang/crates.io-index"\nchecksum = "([0-9a-f]+)"'
packages = re.findall(pattern, LOCK)
known = {e["dest"] for e in entries if e.get("type") == "archive"}
config = [e for e in entries if e.get("dest-filename") == "config"]
first_git = next((i for i, e in enumerate(entries) if e.get("type") == "git"), len(entries))
git = [e for e in entries[first_git:] if e.get("dest-filename") != "config"]
crates = [e for e in entries[:first_git] if e.get("dest-filename") != "config"]
git_dests = {e["dest"] for e in git if "dest" in e}
missing_git = [f"{n} {v}" for n, v in re.findall(r'\[\[package\]\]\nname = "([^"]+)"\nversion = "([^"]+)"\nsource = "git\+', LOCK) if f"cargo/vendor/{n}-{v}" not in git_dests]
added = []
for name, version, sha in packages:
    dest = f"cargo/vendor/{name}-{version}"
    if dest in known:
        continue
    crates.append({"type": "archive", "archive-type": "tar-gzip", "url": f"https://static.crates.io/crates/{name}/{name}-{version}.crate", "sha256": sha, "dest": dest})
    crates.append({"type": "inline", "contents": json.dumps({"package": sha, "files": {}}), "dest": dest, "dest-filename": ".cargo-checksum.json"})
    added.append(f"{name} {version}")
if missing_git:
    print("crates from git with no copy in cargo-sources.json (add them by hand, as for smithay): " + ", ".join(missing_git), file=sys.stderr)
if "--check" in sys.argv[1:]:
    if missing_git:
        sys.exit(1)
    if added:
        sys.exit(f"cargo-sources.json is missing {len(added)} crate(s) from Cargo.lock: " + ", ".join(added) + "\nRun utilities/rivet-dev flatpak-sources and commit the result.")
    print("cargo-sources.json has every crate in Cargo.lock")
    sys.exit(0)
# Sorted by destination, each archive before its checksum file.
crates.sort(key=lambda e: (e["dest"], 0 if e["type"] == "archive" else 1))
LIST.write_text(json.dumps(crates + git + config, indent=4) + "\n")
print(f"added {len(added)}: " + ", ".join(added) if added else "nothing missing")
