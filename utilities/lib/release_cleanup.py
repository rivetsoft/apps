#!/usr/bin/env python3
"""Old releases and pulled ones (docs/releasing.md).

  utilities/rivet-dev prune-releases [--dry-run]
      Removes the downloads from releases that are both older than 6 months and not among their
      app's 6 newest. Tags, source archives and notes stay.
  utilities/rivet-dev yank APP VERSION [--fixed X] [--dry-run]
      Marks a release "don't use" and holds it in the catalog, so Rivet Manager and rivetctl
      never offer it.

Both talk to GitHub through gh.
"""
import argparse
import calendar
import datetime
import json
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
REPO = "rivetsoft/apps"
KEEP_NEWEST = 6
KEEP_MONTHS = 6
# Rivet Welcome updates itself into Rivet Manager through these.
BRIDGE_PREFIX = "rivet-welcome-v"
PRUNED_MARK = "_This release is out of date, so its downloads were removed."
YANKED_MARK = "**Don't use this release:"


def pruned_line(title, url):
    return f"{PRUNED_MARK} The source code and these notes stay. [Get the latest {title}]({url})._"


def yanked_line(fixed, url):
    return f"{YANKED_MARK} a problem in it is fixed in [{fixed}]({url}).**"


def version_key(text):
    """Orders versions as rivet-install does; None when it isn't one."""
    m = re.fullmatch(r"(\d+(?:\.\d+)*)(?:-([0-9A-Za-z.-]+))?", text)
    if not m:
        return None
    nums = [int(n) for n in m.group(1).split(".")]
    while nums and nums[-1] == 0:
        nums.pop()
    pre = [(0, int(p), "") if p.isdigit() else (1, 0, p) for p in (m.group(2) or "").split(".") if p]
    return (tuple(nums), not pre, tuple(pre))


def months_before(when, months):
    month = when.month - 1 - months
    year, month = when.year + month // 12, month % 12 + 1
    return when.replace(year=year, month=month, day=min(when.day, calendar.monthrange(year, month)[1]))


def apps(root=ROOT):
    """Every app in the catalog, by id: its title and tag prefix."""
    catalog = json.loads((root / "crates/rivet-install/catalog.json").read_text())
    return {a["id"]: {"title": a["title"], "prefix": a["tag_prefix"]} for a in catalog["apps"]}


def family(releases, prefix):
    """An app's published releases, newest version first, as (version key, release). Edge builds,
    the catalog, the Arch repository and the bridge releases are no app's."""
    out = []
    for r in releases:
        tag = r["tag_name"]
        if r.get("draft") or tag.startswith(BRIDGE_PREFIX) or not tag.startswith(prefix):
            continue
        key = version_key(tag[len(prefix):])
        if key:
            out.append((key, r))
    return sorted(out, key=lambda x: x[0], reverse=True)


def is_yanked(release):
    return (release.get("body") or "").startswith(YANKED_MARK)


def current(mine):
    """The release an app's people are on: its newest full one, else its newest."""
    good = [r for _, r in mine if not is_yanked(r)] or [r for _, r in mine]
    return next((r for r in good if not r.get("prerelease")), good[0])


def referenced_tags(root=ROOT):
    """Release tags the Arch and AUR recipes and the catalog point at."""
    tags = set()
    recipes = list(root.glob("packaging/arch/*/PKGBUILD")) + list(root.glob("apps/*/packaging/aur/*/PKGBUILD"))
    for path in recipes + [root / "crates/rivet-install/catalog.json"]:
        text = path.read_text()
        values = dict(re.findall(r"^(pkgver|_tag)=[\"']?([^\"'\s]+)", text, re.M))
        for name, value in values.items():
            text = text.replace("${" + name + "}", value).replace("$" + name, value)
        if "_tag" in values:
            tags.add(values["_tag"])
        tags.update(re.findall(r"releases/download/([A-Za-z0-9._-]+)/", text))
    return tags


def plan(releases, known, referenced, now):
    """The releases whose downloads go, as (app, release, the release to point people at)."""
    cutoff = months_before(now, KEEP_MONTHS)
    out = []
    for app, info in sorted(known.items()):
        mine = family(releases, info["prefix"])
        if not mine:
            continue
        everything = [r for _, r in mine if not is_yanked(r)]
        stable = [r for r in everything if not r.get("prerelease")]
        keep = {r["tag_name"] for _, r in mine[:KEEP_NEWEST]}
        # Each channel's release and the one before it, which is what a rollback installs.
        keep.update(r["tag_name"] for r in everything[:2] + stable[:2])
        keep.update(referenced)
        latest = current(mine)
        for _, r in mine:
            published = datetime.datetime.fromisoformat(r["published_at"].replace("Z", "+00:00"))
            if r["tag_name"] not in keep and published < cutoff and r.get("assets"):
                out.append((app, r, latest))
    return out


def with_pruned_line(body, title, url):
    body = (body or "").rstrip()
    if PRUNED_MARK in body:
        return body
    return f"{body}\n\n{pruned_line(title, url)}".lstrip()


def with_yanked_line(body, fixed, url):
    body = body or ""
    if body.startswith(YANKED_MARK):
        body = body.partition("\n")[2].lstrip("\r\n")
    return f"{yanked_line(fixed, url)}\n\n{body}".rstrip()


def gh(*args, stdin=None):
    done = subprocess.run(["gh", "api", *args], input=stdin, capture_output=True, text=True)
    if done.returncode:
        raise RuntimeError(done.stderr.strip() or f"gh api {' '.join(args)} failed")
    return done.stdout


def fetch_releases():
    text = gh("--paginate", f"repos/{REPO}/releases?per_page=100", "--jq", ".[]")
    return [json.loads(line) for line in text.splitlines() if line.strip()]


def set_body(release, body):
    # make_latest false: an edit must never move "latest release" off Rivet Files' newest.
    change = {"body": body}
    if release["tag_name"] != json.loads(gh(f"repos/{REPO}/releases/latest"))["tag_name"]:
        change["make_latest"] = "false"
    gh("-X", "PATCH", f"repos/{REPO}/releases/{release['id']}", "--input", "-", stdin=json.dumps(change))


def report(lines):
    text = "\n".join(lines)
    print(text)
    summary = os.environ.get("GITHUB_STEP_SUMMARY")
    if summary:
        with open(summary, "a") as f:
            f.write(text + "\n\n")


def prune(dry_run):
    releases = fetch_releases()
    known = apps()
    now = datetime.datetime.now(datetime.timezone.utc)
    doomed = plan(releases, known, referenced_tags(), now)
    count = sum(len(r["assets"]) for _, r, _ in doomed)
    size = sum(a["size"] for _, r, _ in doomed for a in r["assets"])
    seen = sum(len(family(releases, i["prefix"])) for i in known.values())
    oldest = min((r["published_at"][:10] for i in known.values() for _, r in family(releases, i["prefix"])), default="none")
    lines = [
        f"## Prune old releases: {REPO} ({'dry run' if dry_run else 'removing'})",
        "",
        f"Looked at {seen} app releases (oldest from {oldest}). Downloads go from releases published before "
        f"{months_before(now, KEEP_MONTHS):%Y-%m-%d} that aren't among their app's {KEEP_NEWEST} newest.",
        "",
        f"{'Would remove' if dry_run else 'Removing'} {count} files ({size / 1048576:.0f} MiB) from {len(doomed)} releases.",
    ]
    lines += [f"- {r['tag_name']} ({r['published_at'][:10]}): {', '.join(a['name'] for a in r['assets'])}" for _, r, _ in doomed]
    report(lines)
    if dry_run:
        return 0
    failed = []
    for app, r, latest in doomed:
        try:
            # The note first: if a removal fails, the release is picked again next run.
            set_body(r, with_pruned_line(r.get("body"), known[app]["title"], latest["html_url"]))
            for a in r["assets"]:
                gh("-X", "DELETE", f"repos/{REPO}/releases/assets/{a['id']}")
        except RuntimeError as e:
            failed.append(f"- {r['tag_name']}: {e}")
    if failed:
        report(["Failed:", *failed])
        return 1
    return 0


def with_yanked_version(manifest, version):
    """A Cargo.toml with the version added to its release table's yanked list."""
    head = "[package.metadata.rivet.release]\n"
    start = manifest.find(head)
    if start < 0:
        raise RuntimeError("no [package.metadata.rivet.release] in its Cargo.toml")
    start += len(head)
    end = manifest.find("\n[", start)
    end = len(manifest) if end < 0 else end + 1
    table = manifest[start:end]
    found = re.search(r"^yanked\s*=\s*\[([^\]]*)\]", table, re.M)
    versions = re.findall(r'"([^"]+)"', found.group(1)) if found else []
    if version in versions:
        return manifest
    line = "yanked = [" + ", ".join(f'"{v}"' for v in versions + [version]) + "]"
    table = table[: found.start()] + line + table[found.end():] if found else line + "\n" + table
    return manifest[:start] + table + manifest[end:]


def pick_fix(mine, version, wanted):
    """The release that fixes `version`: the one asked for, else the newest after it."""
    bad = version_key(version)
    later = [(k, r) for k, r in mine if k > bad and r.get("assets") and not is_yanked(r)]
    if wanted:
        later = [(k, r) for k, r in later if k == version_key(wanted)]
    if not later:
        what = f"{wanted} isn't a published release newer than {version}" if wanted else f"there's no published release newer than {version}"
        raise RuntimeError(f"{what}: release the fix first")
    return later[0][1]


def yank(app, version, fixed, dry_run):
    known = apps()
    if app not in known:
        raise RuntimeError(f"unknown app: {app}")
    version = version.removeprefix("v")
    if not version_key(version):
        raise RuntimeError(f"{version} isn't a version, such as 0.4.1")
    prefix = known[app]["prefix"]
    releases = fetch_releases()
    mine = family(releases, prefix)
    bad = next((r for _, r in mine if r["tag_name"] == prefix + version), None)
    if not bad:
        raise RuntimeError(f"{prefix + version} isn't a published release of {known[app]['title']}")
    fix = pick_fix(mine, version, fixed and fixed.removeprefix("v"))
    fixed = fix["tag_name"][len(prefix):]
    # A Rivet Manager release has a twin under its old name, which old Rivet Welcomes install.
    twins = [r for r in releases if app == "manager" and r["tag_name"] == BRIDGE_PREFIX + version]
    folder = subprocess.run(["sh", "-c", '. utilities/lib/apps.sh; app_select "$1" && echo "$APP"', "sh", app], cwd=ROOT, capture_output=True, text=True, check=True).stdout.strip()
    manifest = ROOT / folder / "Cargo.toml"
    text = with_yanked_version(manifest.read_text(), version)
    print(f"{known[app]['title']} {version}: don't use, fixed in {fixed}")
    print(f"  {folder}/Cargo.toml: yanked gets {version}, and rivet catalog writes it into the catalog")
    for r in [bad, *twins]:
        print(f"  {r['tag_name']}: its notes start with: {yanked_line(fixed, fix['html_url'])}")
    if dry_run:
        print("Dry run: nothing changed.")
        return 0
    before = manifest.read_text()
    manifest.write_text(text)
    if subprocess.run(["cargo", "run", "--quiet", "-p", "rivet-cli", "--", "catalog"], cwd=ROOT).returncode:
        manifest.write_text(before)
        raise RuntimeError("rivet catalog failed, so nothing changed")
    for r in [bad, *twins]:
        set_body(r, with_yanked_line(r.get("body"), fixed, fix["html_url"]))
    print("The notes are marked. Now commit the Cargo.toml and catalog.json in a pull request: Rivet Manager and")
    print(f"rivetctl stop offering {version} once it's merged and the catalog workflow has published it.")
    return 0


def main(argv):
    parser = argparse.ArgumentParser(prog="rivet-dev")
    commands = parser.add_subparsers(dest="command", required=True)
    p = commands.add_parser("prune-releases", help="remove old releases' downloads")
    y = commands.add_parser("yank", help="mark a release don't-use and hold it in the catalog")
    y.add_argument("app")
    y.add_argument("version")
    y.add_argument("--fixed", help="the version with the fix (the newest, when left out)")
    for c in (p, y):
        c.add_argument("--dry-run", "-n", action="store_true", help="say what would happen, change nothing")
    args = parser.parse_args(argv)
    try:
        if args.command == "yank":
            return yank(args.app, args.version, args.fixed, args.dry_run)
        return prune(args.dry_run)
    except RuntimeError as e:
        print(e, file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
