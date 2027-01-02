#!/usr/bin/env python3
"""rivet-dev new NAME: a new Rivet app, complete and building, in apps/rivet-NAME.

    utilities/rivet-dev new stopwatch --title "Rivet Stopwatch" --line "Times things, with laps and a history."
    utilities/rivet-dev new --remove stopwatch     # take a generated app out again, everywhere

The app is made from utilities/lib/new-app/ (each file's {{placeholders}} filled in) and is listed
where every app is listed: ALL_APPS and app_select in utilities/lib/apps.sh (held, HOLD=1), Rivet
Manager's catalog (rivet.toml's [catalog] order and its built-in copy, held), the map in AGENTS.md and the list at the top of Cargo.toml.
"""
import argparse
import hashlib
import json
import os
import re
import shutil
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
TEMPLATE = os.path.join(os.path.dirname(os.path.abspath(__file__)), "new-app")
APPS_SH = os.path.join(ROOT, "utilities/lib/apps.sh")
CATALOG = os.path.join(ROOT, "crates/rivet-install/catalog.json")
RIVET_TOML = os.path.join(ROOT, "rivet.toml")
CATALOG_URL = "https://github.com/rivetsoft/apps/releases/download/catalog/"
AGENTS = os.path.join(ROOT, "AGENTS.md")
CARGO = os.path.join(ROOT, "Cargo.toml")
KNOWN = os.path.join(ROOT, "crates/rivet-tools/src/known.rs")


def read(p):
    with open(p, encoding="utf-8") as f:
        return f.read()


def write(p, text):
    os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p, "w", encoding="utf-8") as f:
        f.write(text)


def fail(msg):
    print(f"rivet-dev new: {msg}", file=sys.stderr)
    sys.exit(1)


def all_apps():
    m = re.search(r'^ALL_APPS="([^"]*)"', read(APPS_SH), re.M)
    return m.group(1).split() if m else []


def names(name, title, line):
    line = line.strip()
    if not line.endswith("."):
        line += "."
    bare = line[:-1]
    lower = line[0].lower() + line[1:] if line[:2] != line[:2].upper() else line
    return {
        "id": name,
        "program": f"rivet-{name}",
        "title": title,
        "ENV": "RIVET_" + name.upper().replace("-", "_"),
        "line": line,
        "line_bare": bare,
        "line_lower": lower,
        "line_lower_nodot": lower[:-1],
    }


def fill(text, n):
    for k, v in n.items():
        text = text.replace("{{" + k + "}}", v)
    left = re.findall(r"\{\{[A-Za-z_]+\}\}", text)
    if left:
        fail(f"the template has placeholders nobody fills: {', '.join(sorted(set(left)))}")
    return text


def create(args):
    name = args.name
    if not re.fullmatch(r"[a-z][a-z0-9]{1,19}", name):
        fail("NAME is one lowercase word of letters and digits, like stopwatch (the program is rivet-NAME)")
    if name in all_apps():
        fail(f"{name} is already an app (ALL_APPS in utilities/lib/apps.sh)")
    title = args.title or "Rivet " + name.capitalize()
    if not title.startswith("Rivet "):
        fail('--title is "Rivet Something", the name people see')
    if not args.line:
        fail('--line is required: one sentence on what the app does, like "Times things, with laps and a history."')
    if len(args.line) > 100 or "!" in args.line:
        fail("--line is one plain sentence of at most 100 characters, with no exclamation mark")
    n = names(name, title, args.line)
    dest = os.path.join(ROOT, "apps", n["program"])
    if os.path.exists(dest):
        fail(f"{os.path.relpath(dest, ROOT)} is already there")

    made = []
    for base, _, files in os.walk(TEMPLATE):
        for f in sorted(files):
            if not f.endswith(".in"):
                continue
            src = os.path.join(base, f)
            rel = fill(os.path.relpath(src, TEMPLATE)[:-3], n)
            write(os.path.join(dest, rel), fill(read(src), n))
            made.append(os.path.join("apps", n["program"], rel))

    # utilities/lib/apps.sh: the list, and the app's line, held back from release.
    sh = read(APPS_SH)
    sh = re.sub(r'^ALL_APPS="([^"]*)"', lambda m: f'ALL_APPS="{m.group(1)} {name}"', sh, count=1, flags=re.M)
    case = f'        {name} | {n["program"]})\n            APP_ID={name} TITLE="{title}" HOLD=1 ;;\n'
    anchor = "        # rivetctl before it was renamed: each release makes one under rivetctl's tag too, for a\n"
    if anchor not in sh:
        fail("couldn't find where app_select's apps end in utilities/lib/apps.sh")
    write(APPS_SH, sh.replace(anchor, case + anchor, 1))

    # Rivet Manager's catalog: listed before Rivet Fetch, and held like the app. The built-in copy
    # is what `rivet-build catalog` would write (docs/catalog.md).
    toml = read(RIVET_TOML)
    at = toml.find("\n[catalog]\n")
    if at < 0 or '"fetch", ' not in toml[at:]:
        fail("couldn't find Rivet Fetch in rivet.toml's [catalog] order to put the app before")
    write(RIVET_TOML, toml[:at] + toml[at:].replace('"fetch", ', f'"{name}", "fetch", ', 1))
    cat = json.loads(read(CATALOG))
    at = next((i for i, a in enumerate(cat["apps"]) if a["id"] == "fetch"), None)
    if at is None:
        fail("couldn't find Rivet Fetch in crates/rivet-install/catalog.json to put the app before")

    def icon(file):
        with open(os.path.join(ROOT, "apps", n["program"], "data", file), "rb") as f:
            return {"url": CATALOG_URL + file, "sha256": hashlib.sha256(f.read()).hexdigest()}

    cat["apps"].insert(at, {
        "id": name, "title": title, "blurb": n["line"], "kind": "app", "bin": n["program"], "dist": n["program"],
        "tag_prefix": f'{n["program"]}-v', "held": True, "edge_while_held": False, "system": False, "os": ["linux", "freebsd"],
        "icons": {"retro": icon(f'{n["program"]}.svg'), "modern": icon(f'{n["program"]}-modern.svg')},
    })
    write(CATALOG, json.dumps(cat, indent=2, ensure_ascii=False) + "\n")

    # The apps with tools (rivet-tools' known list), last.
    kn = read(KNOWN)
    m = re.search(r"pub const APPS: \[Target<'static>; (\d+)\] = \[\n(.*?)\n\];", kn, re.S)
    if not m:
        fail("couldn't find the list of apps with tools in crates/rivet-tools/src/known.rs")
    line = f'    Target {{ id: "{name}", program: "{n["program"]}", name: "{title}" }},'
    kn = kn[: m.start()] + f"pub const APPS: [Target<'static>; {int(m.group(1)) + 1}] = [\n{m.group(2)}\n{line}\n];" + kn[m.end() :]
    write(KNOWN, kn)

    # AGENTS.md's map, before rivet-tui's row.
    ag = read(AGENTS)
    row = f'| `apps/{n["program"]}` | `{n["program"]}` | {n["line"]} Held back from release (`HOLD=1`); built from source. |\n'
    anchor = "| `apps/rivet-tui` |"
    if anchor not in ag:
        fail("couldn't find rivet-tui's row in AGENTS.md to put the app before")
    write(AGENTS, ag.replace(anchor, row + anchor, 1))

    # The list at the top of Cargo.toml.
    cg = read(CARGO)
    anchor = "#   apps/rivet-tui "
    if anchor in cg:
        line = f'#   apps/{n["program"]}'.ljust(23) + f' {title} ({n["line_lower_nodot"]})\n'
        cg = cg.replace(anchor, line + anchor, 1)
        write(CARGO, cg)

    # Its summaries, catalog line and --help banner, from the copy block (rivet-build copy).
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import rivet_copy

    rivet_copy.main(["sync", name])

    print(f"Made {title} in apps/{n['program']}:")
    for f in made:
        print("  " + f)
    print("and listed it in utilities/lib/apps.sh (HOLD=1), rivet.toml's [catalog], crates/rivet-install/catalog.json, crates/rivet-tools/src/known.rs, AGENTS.md and Cargo.toml.")
    print()
    print("Next:")
    print(f"  cargo build -p {n['program']}")
    print(f"  utilities/rivet-dev app-shot {name} /tmp/{name}.png")
    print(f"  utilities/rivet-dev check-app {name}")
    print("The step-by-step is .claude/skills/rivet-app/SKILL.md.")


def remove(args):
    name = args.name
    program = f"rivet-{name}"
    if name not in all_apps():
        fail(f"{name} isn't in ALL_APPS")
    sh = read(APPS_SH)
    sh = re.sub(r'^(ALL_APPS="[^"]*)"', lambda m: re.sub(rf"\s{re.escape(name)}(?=\s|$)", "", m.group(1)) + '"', sh, count=1, flags=re.M)
    sh = re.sub(rf"        {re.escape(name)} \| {re.escape(program)}\)\n[^\n]*\n", "", sh, count=1)
    write(APPS_SH, sh)
    toml = read(RIVET_TOML)
    at = max(toml.find("\n[catalog]\n"), 0)
    write(RIVET_TOML, toml[:at] + toml[at:].replace(f'"{name}", ', "", 1))
    cat = json.loads(read(CATALOG))
    cat["apps"] = [a for a in cat["apps"] if a["id"] != name]
    write(CATALOG, json.dumps(cat, indent=2, ensure_ascii=False) + "\n")
    kn = read(KNOWN)
    kept = re.sub(rf'^    Target \{{ id: "{re.escape(name)}", .*\n', "", kn, count=1, flags=re.M)
    if kept != kn:
        kept = re.sub(r"\[Target<'static>; (\d+)\]", lambda m: f"[Target<'static>; {int(m.group(1)) - 1}]", kept, count=1)
        write(KNOWN, kept)
    write(AGENTS, re.sub(rf"^\| `apps/{re.escape(program)}` \|.*\n", "", read(AGENTS), count=1, flags=re.M))
    write(CARGO, re.sub(rf"^#   apps/{re.escape(program)} .*\n", "", read(CARGO), count=1, flags=re.M))
    dest = os.path.join(ROOT, "apps", program)
    if os.path.isdir(dest):
        shutil.rmtree(dest)
    # The site's export, without it.
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import rivet_copy

    rivet_copy.sync_or_check(rivet_copy.Source(), True, set())
    print(f"Removed apps/{program} and its lines in apps.sh, rivet.toml, catalog.json, known.rs, AGENTS.md and Cargo.toml.")


def main():
    p = argparse.ArgumentParser(prog="rivet-dev new", description="Make a new Rivet app that builds, in apps/rivet-NAME.")
    p.add_argument("name", metavar="NAME", help="one lowercase word: stopwatch makes rivet-stopwatch")
    p.add_argument("--title", help='the name people see (default "Rivet Name")')
    p.add_argument("--line", help="one sentence on what it does, for the About page, the launcher and the README")
    p.add_argument("--remove", action="store_true", help="take a generated app out again, everywhere it was listed")
    args = p.parse_args()
    (remove if args.remove else create)(args)


if __name__ == "__main__":
    main()
