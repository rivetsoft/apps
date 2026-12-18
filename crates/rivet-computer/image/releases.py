#!/usr/bin/env python3
"""The releases a Rivet computer's Rivet programs are built from.

  releases.py [DB]

Reads the [rivet] repository's database (DB, a URL or a file; the published one by default), the
same one Rivet Mixtape reads, and prints "package=version" for each app and session program in
contents beside this script that isn't built from the image's own commit, on one line and sorted
by name: the image's RELEASES build argument. Fails when [rivet] has no package of one.
"""
import io
import os
import sys
import tarfile
import urllib.request

DB = "https://github.com/rivetsoft/apps/releases/download/arch/rivet.db"
CONTENTS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "contents")


def entries(kind):
    with open(CONTENTS) as f:
        for line in f:
            line = line.strip()
            if line.startswith(kind + " "):
                yield line[len(kind) + 1 :].split()


def built_from_releases():
    commit = {e[0] for e in entries("commit")}
    packages = [e[1] for e in entries("app")] + [e[1] for e in entries("session")]
    return [p for p in packages if p not in commit]


def read_db(source):
    if "://" in source:
        with urllib.request.urlopen(source, timeout=60) as response:
            data = response.read()
    else:
        with open(source, "rb") as f:
            data = f.read()
    versions = {}
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:*") as db:
        for member in db.getmembers():
            if not member.isfile() or not member.name.endswith("/desc"):
                continue
            fields, key = {}, None
            for line in db.extractfile(member).read().decode().splitlines():
                if line.startswith("%") and line.endswith("%"):
                    key = line.strip("%")
                    fields[key] = []
                elif line and key:
                    fields[key].append(line)
            # pkgver without the epoch and pkgrel: the version in the app's release tag.
            version = fields["VERSION"][0].split(":", 1)[-1].rsplit("-", 1)[0]
            versions[fields["NAME"][0]] = version
    if not versions:
        sys.exit(f"no packages in {source}")
    return versions


def main():
    if len(sys.argv) > 2:
        sys.exit(__doc__)
    source = sys.argv[1] if len(sys.argv) == 2 else DB
    versions = read_db(source)
    missing = [p for p in built_from_releases() if p not in versions]
    if missing:
        sys.exit(f"[rivet] has no package of {', '.join(missing)}, which contents builds from a release")
    print(" ".join(f"{p}={versions[p]}" for p in sorted(built_from_releases())))


if __name__ == "__main__":
    main()
