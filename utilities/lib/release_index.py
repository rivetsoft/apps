#!/usr/bin/env python3
"""The index of releases Rivet Manager and rivet-tui read (docs/catalog.md).

  python3 utilities/lib/release_index.py OUT [--last FILE]
      Writes OUT: every published release that still has downloads, with what the apps read of
      each (its tag, name, whether it's a pre-release, when it came out, its page and its
      downloads' names, addresses and sizes). With --last, the index published before: when it
      lists the same releases and was made less than a day ago, nothing is written, so a run
      that finds nothing new publishes nothing. It's made again each day all the same: the apps
      pass over an index from days ago, which is how they notice this job has stopped.

The catalog workflow runs it, signs the file and puts it on the catalog release. It talks to
GitHub through gh.
"""
import argparse
import datetime
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import release_cleanup as rc  # noqa: E402

# The file's format. A change the apps can't read raises it, and they go back to asking GitHub
# page by page until they're updated.
FORMAT = 1
DOWNLOADS = f"https://github.com/{rc.REPO}/releases/download/"
STAMP = "%Y-%m-%dT%H:%M:%SZ"
# How long an index with nothing new stays as it is. The apps pass over one made 3 days ago
# (STALE_SECS in crates/rivet-install/src/index.rs).
REPUBLISH_AFTER = datetime.timedelta(hours=24)


def entry(r):
    """What the apps read of one release, or None for one they have no use for: a draft, a
    rolling release that is no app's (the catalog, the Arch packages), or one whose downloads
    were removed."""
    if r.get("draft") or r["tag_name"] in rc.ROLLING:
        return None
    assets = [
        {"name": a["name"], "browser_download_url": a["browser_download_url"], "size": a["size"]}
        for a in r["assets"]
        if isinstance(a.get("name"), str) and isinstance(a.get("size"), int) and str(a.get("browser_download_url", "")).startswith(DOWNLOADS)
    ]
    if not assets:
        return None
    return {
        "tag_name": r["tag_name"],
        "name": r.get("name") or "",
        "prerelease": bool(r.get("prerelease")),
        "published_at": r.get("published_at") or "",
        "html_url": r.get("html_url") or "",
        "assets": assets,
    }


def index(releases, now, commit=""):
    """The index of GitHub's releases (as rc.listing gives them), newest first as GitHub has them."""
    listed = [e for e in map(entry, releases) if e]
    if not listed:
        raise RuntimeError("no release has downloads, so no index is written")
    return {"index": FORMAT, "generated": now.strftime(STAMP), "commit": commit, "releases": listed}


def same(new, last_text, now):
    """Whether the index published before can stay: it lists the same releases, and was made
    less than a day before `now`."""
    try:
        last = json.loads(last_text)
        made = datetime.datetime.strptime(last["generated"], STAMP).replace(tzinfo=datetime.timezone.utc)
    except (ValueError, KeyError, TypeError):
        return False
    return last.get("index") == new["index"] and last.get("releases") == new["releases"] and now - made < REPUBLISH_AFTER


def text(doc):
    return json.dumps(doc, separators=(",", ":"), ensure_ascii=False) + "\n"


def main(argv):
    parser = argparse.ArgumentParser(prog="release_index.py")
    parser.add_argument("out")
    parser.add_argument("--last", help="the index published before; nothing is written when it lists the same releases")
    args = parser.parse_args(argv)
    now = datetime.datetime.now(datetime.timezone.utc)
    try:
        doc = index(rc.fetch_releases(), now, os.environ.get("GITHUB_SHA", ""))
    except RuntimeError as e:
        print(e, file=sys.stderr)
        return 1
    if args.last and os.path.isfile(args.last):
        with open(args.last, encoding="utf-8") as f:
            if same(doc, f.read(), now):
                print(f"The index is current: {len(doc['releases'])} releases, as published.")
                return 0
    body = text(doc)
    with open(args.out, "w", encoding="utf-8") as f:
        f.write(body)
    print(f"Wrote {args.out}: {len(doc['releases'])} releases, {len(body.encode())} bytes.")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
