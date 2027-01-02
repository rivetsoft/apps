#!/usr/bin/env python3
"""Fail when a crate in Cargo.lock needs a newer Rust than an app says it builds with.

Each app's Cargo.toml says its oldest Rust (`rust-version`), which Rivet Manager and rivet-tui
check before building from source and the Fedora specs require. A dependency update can raise
what's really needed without anyone changing that line (egui 0.37 needed 1.95 while the apps
said 1.88), so this compares them: every crate the workspace builds on Linux and FreeBSD, from
`cargo metadata`, against every workspace member.

    python3 utilities/lib/msrv-check.py
"""
import json
import subprocess
import sys

TARGETS = ["x86_64-unknown-linux-gnu", "aarch64-unknown-linux-gnu", "x86_64-unknown-freebsd"]


def version(s):
    return tuple(int(x) for x in s.split(".")[:3]) + (0,) * (3 - len(s.split(".")))


def main():
    args = ["cargo", "metadata", "--format-version", "1", "--locked"]
    for t in TARGETS:
        args += ["--filter-platform", t]
    meta = json.loads(subprocess.run(args, check=True, capture_output=True, text=True).stdout)
    packages = {p["id"]: p for p in meta["packages"]}
    members = set(meta["workspace_members"])
    built = {n["id"] for n in meta["resolve"]["nodes"]}
    needs = [(version(packages[i]["rust_version"]), packages[i]["name"], packages[i]["version"], packages[i]["rust_version"]) for i in built - members if packages[i].get("rust_version")]
    if not needs:
        print("msrv-check: no crate says which Rust it needs.")
        return 0
    top = max(needs)
    newest = sorted((n for n in needs if n[0] == top[0]), key=lambda n: n[1])
    bad = []
    for i in sorted(members, key=lambda i: packages[i]["name"]):
        p = packages[i]
        said = p.get("rust_version")
        if said is None or version(said) < top[0]:
            bad.append(f"  {p['name']} says {said or 'nothing'} ({p['manifest_path']})")
    if bad:
        crates = ", ".join(f"{n[1]} {n[2]}" for n in newest[:5])
        print(f"The workspace's crates need Rust {top[3]} ({crates}), but these say an older one in rust-version:", file=sys.stderr)
        print("\n".join(bad), file=sys.stderr)
        print(f"Raise their rust-version to {top[3]}, and the Rust named in README.md, CONTRIBUTING.md and docs/development.md.", file=sys.stderr)
        return 1
    print(f"msrv-check: every app says Rust {top[3]} or newer, which is what its crates need.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
