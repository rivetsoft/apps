#!/usr/bin/env python3
"""Bring the Flatpak's offline crate list (cargo-sources.json) in line with Cargo.lock: add the
crates.io crates it is missing and drop the ones the lockfile no longer has. Run it after adding a
dependency anywhere in the workspace: the Flatpak build fetches the whole lockfile offline. Prints
what it changed. With --check it changes nothing and fails when a crate is missing, which is how
CI catches a stale list.

The list comes from flatpak-cargo-generator (flatpak/flatpak-builder-tools, cargo/). Run that again
when a crate from git (Softcore's pinned Smithay) changes: this script leaves those entries as they
are, and --check fails when Cargo.lock has a git crate with no copy in the list."""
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
def from_crates_io(entry):
    return entry.get("type") == "archive" and entry.get("url", "").startswith("https://static.crates.io/")


config = [e for e in entries if e.get("dest-filename") in ("config", "config.toml")]
entries = [e for e in entries if e not in config]
listed = {e["dest"] for e in entries if from_crates_io(e)}
wanted = {f"cargo/vendor/{name}-{version}": (name, version, sha) for name, version, sha in packages}
dests = {e["dest"] for e in entries if "dest" in e}
missing_git = [f"{n} {v}" for n, v in re.findall(r'\[\[package\]\]\nname = "([^"]+)"\nversion = "([^"]+)"\nsource = "git\+', LOCK) if not {f"cargo/vendor/{n}", f"cargo/vendor/{n}-{v}"} & dests]
stale = listed - set(wanted)
entries = [e for e in entries if e.get("dest") not in stale]
added = []
for dest, (name, version, sha) in wanted.items():
    if dest in listed:
        continue
    entries.append({"type": "archive", "archive-type": "tar-gzip", "url": f"https://static.crates.io/crates/{name}/{name}-{version}.crate", "sha256": sha, "dest": dest})
    entries.append({"type": "inline", "contents": json.dumps({"package": sha, "files": {}}), "dest": dest, "dest-filename": ".cargo-checksum.json"})
    added.append(f"{name} {version}")
if missing_git:
    print("crates from git with no copy in cargo-sources.json (run flatpak-cargo-generator again): " + ", ".join(missing_git), file=sys.stderr)
if "--check" in sys.argv[1:]:
    if missing_git:
        sys.exit(1)
    if added:
        sys.exit(f"cargo-sources.json is missing {len(added)} crate(s) from Cargo.lock: " + ", ".join(added) + "\nRun utilities/rivet-dev flatpak-sources and commit the result.")
    print("cargo-sources.json has every crate in Cargo.lock")
    sys.exit(0)
LIST.write_text(json.dumps(entries + config, indent=4) + "\n")
print(f"added {len(added)}: " + ", ".join(added) if added else "nothing missing")
if stale:
    print(f"dropped {len(stale)} crate(s) no longer in Cargo.lock")
