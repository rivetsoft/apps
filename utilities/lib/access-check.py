#!/usr/bin/env python3
"""rivet-dev access-check [APP…] [--show]: every app's main screens read to a screen reader.

Each scene is an app's window drawn with its sample data in a throwaway home (as the README
pictures are), with RIVET_SHOT_ACCESS, which writes the AccessKit tree and the controls a person
can click or Tab to that have no name or read as "unknown" (rivet_kit::access::unlabeled). A
scene fails on any such control; name it as docs/accessibility.md says. --show prints the
nameless controls of every scene, and the whole tree with -v.

Builds the apps it draws first. Run from anywhere in the repository.
"""
import os
import shutil
import subprocess
import sys
import tempfile

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))

# (app, program, name, arguments, environment). Arguments may name {home}, the sample home.
SCENES = [
    ("rivet-files", "rivet-files", "files", ["{home}"], {}),
    ("rivet-notes", "rivet-notes", "notes", [], {"RIVET_NOTES_LIVE": "1", "RIVET_NOTES_OPEN": "Welcome.md"}),
    ("rivet-edit", "rivet-edit", "edit", [], {"RIVET_EDIT_OPEN": "web/app.js,Cargo.toml,src/main.rs", "RIVET_EDIT_LINE": "9"}),
    ("rivet-terminal", "rivet-terminal", "terminal", [], {"RIVET_TERM_SPLIT": "3"}),
    ("rivet-ftp", "rivet-ftp", "ftp", [], {}),
    ("rivet-manager", "rivet-manager", "manager", [], {}),
    ("rivet-manager", "rivet-manager", "manager-doctor", [], {"RIVET_MANAGER_VIEW": "doctor"}),
    ("rivet-manager", "rivet-manager", "manager-settings", [], {"RIVET_MANAGER_VIEW": "settings", "RIVET_MANAGER_SETTINGS": "updates"}),
    ("rivet-snip", "rivet-snip", "snip", [], {}),
    ("rivet-snip", "rivet-snip", "snip-record", ["record"], {}),
    ("rivet-vice", "rivet-vice", "vice", [], {}),
    ("rivet-cinema", "rivet-cinema", "cinema", [], {}),
    ("rivet-calendar", "rivet-calendar", "calendar", [], {"RIVET_CALENDAR_VIEW": "month"}),
    ("rivet-calendar", "rivet-calendar", "calendar-event", [], {"RIVET_CALENDAR_VIEW": "month", "RIVET_CALENDAR_DETAILS": "meet", "RIVET_CALENDAR_ME": "riley@example.org"}),
    ("rivet-color", "rivet-color", "color", [], {}),
    ("rivet-longshot", "rivet-longshot", "longshot", [], {"RIVET_LONGSHOT_DETAILS": "1", "RIVET_LONGSHOT_PICK": "0"}),
    ("rivet-reader", "rivet-reader", "reader", [], {}),
    ("rivet-mail", "rivet-mail", "mail", [], {}),
    ("rivet-contacts", "rivet-contacts", "contacts", [], {"RIVET_CONTACTS_SELECT": "1"}),
    ("rivet-bookmarks", "rivet-bookmarks", "bookmarks", [], {}),
    ("rivet-recap", "rivet-recap", "recap", [], {"RIVET_RECAP_SCENE": "recording"}),
    ("rivet-calc", "rivet-calc", "calc", [], {}),
    ("rivet-gauge", "rivet-gauge", "gauge", [], {}),
    ("rivet-diskjockey", "rivet-diskjockey", "diskjockey", [], {}),
    ("riveting", "riveting", "riveting", [], {}),
    ("rivet-shell", "rivet-shell", "shell-settings", ["settings"], {}),
    # Each app's Preferences, on its first page.
    ("rivet-files", "rivet-files", "files-prefs", ["{home}"], {"RIVET_OPEN_PREFS": "1"}),
    ("rivet-notes", "rivet-notes", "notes-prefs", [], {"RIVET_NOTES_PREFS": "1"}),
    ("rivet-edit", "rivet-edit", "edit-prefs", [], {"RIVET_EDIT_PREFS": "1"}),
    ("rivet-terminal", "rivet-terminal", "terminal-prefs", [], {"RIVET_TERM_PREFS": "1"}),
    ("rivet-ftp", "rivet-ftp", "ftp-prefs", [], {"RIVET_FTP_PREFS": "1"}),
    ("rivet-snip", "rivet-snip", "snip-prefs", [], {"RIVET_SNIP_PREFS": "1"}),
    ("rivet-vice", "rivet-vice", "vice-prefs", [], {"RIVET_VICE_PREFS": "1"}),
    ("rivet-cinema", "rivet-cinema", "cinema-prefs", [], {"RIVET_CINEMA_PREFS": "1"}),
    ("rivet-calendar", "rivet-calendar", "calendar-prefs", [], {"RIVET_CALENDAR_PREFS": "1"}),
    ("rivet-color", "rivet-color", "color-prefs", [], {"RIVET_COLOR_PREFS": "1"}),
    ("rivet-longshot", "rivet-longshot", "longshot-prefs", [], {"RIVET_LONGSHOT_PREFS": "1"}),
    ("rivet-mail", "rivet-mail", "mail-prefs", [], {"RIVET_MAIL_PREFS": "1"}),
    ("rivet-contacts", "rivet-contacts", "contacts-prefs", [], {"RIVET_CONTACTS_PREFS": "1"}),
    ("rivet-bookmarks", "rivet-bookmarks", "bookmarks-prefs", [], {"RIVET_BOOKMARKS_PREFS": "1"}),
    ("rivet-recap", "rivet-recap", "recap-prefs", [], {"RIVET_RECAP_SCENE": "prefs"}),
]

# Scenes that still have nameless controls, and how many, until they're named. A scene may
# have fewer (then lower its number here); never more.
KNOWN = {}


def main(argv):
    show = "--show" in argv
    verbose = "-v" in argv
    pick = [a for a in argv if not a.startswith("-")]
    scenes = [s for s in SCENES if not pick or s[0] in pick or s[2] in pick]
    if not scenes:
        sys.exit(f"access-check: no scenes for {' '.join(pick)}")
    target = os.environ.get("CARGO_TARGET_DIR", os.path.join(ROOT, "target"))
    pkgs = sorted({s[0] for s in scenes})
    subprocess.run(["cargo", "build", "-q", "--locked"] + [a for p in pkgs for a in ("-p", p)], cwd=ROOT, check=True)
    tmp = tempfile.mkdtemp(prefix="rivet-access-")
    failed = []
    try:
        home = os.path.join(tmp, "home")
        for d in ["Desktop", "Documents", "Downloads", "Music", "Pictures", "Projects", "Videos"]:
            os.makedirs(os.path.join(home, d))
        for f in ["notes.txt", "todo.md", "Documents/letter.odt", "Projects/main.rs"]:
            open(os.path.join(home, f), "w").close()
        subprocess.run(["sh", "-c", '. utilities/lib/shot-palette.sh && shot_palette "$1"', "-", os.path.join(tmp, "config")], cwd=ROOT, check=True)
        base = {k: v for k, v in os.environ.items() if not k.startswith("RIVET_")}
        base.update(HOME=home, TMPDIR=tmp, XDG_CONFIG_HOME=os.path.join(tmp, "config"), XDG_DATA_HOME=os.path.join(tmp, "data"), XDG_CACHE_HOME=os.path.join(tmp, "cache"), RIVET_SHOT_SIZE="1280x800")
        for pkg, prog, name, args, env in scenes:
            out = os.path.join(tmp, name + ".txt")
            e = dict(base, RIVET_SHOT_ACCESS=out, **{k: v.format(home=home) for k, v in env.items()})
            argv = [os.path.join(target, "debug", prog)] + [a.format(home=home) for a in args] + ["--screenshot", os.path.join(tmp, name + ".png")]
            try:
                r = subprocess.run(argv, env=e, cwd=home, capture_output=True, text=True, timeout=180)
            except subprocess.TimeoutExpired:
                print(f"{name}: drawing took over three minutes")
                failed.append(name)
                continue
            if not os.path.exists(out):
                print(f"{name}: no tree written (exit {r.returncode})\n{r.stderr[-1500:]}")
                failed.append(name)
                continue
            text = open(out).read()
            first, _, rest = text.partition("\n")
            count = int(first.split()[0])
            missing = rest.splitlines()[:count]
            allowed = KNOWN.get(name, 0)
            mark = "ok" if count <= allowed else "FAIL"
            print(f"{name}: {count} with no name{f' (known {allowed})' if allowed else ''} {mark}")
            if show or count > allowed:
                for m in missing:
                    print("    " + m)
            if verbose:
                print("\n".join("      " + l for l in rest.splitlines()[count:]))
            if count > allowed:
                failed.append(name)
    finally:
        shutil.rmtree(tmp, ignore_errors=True)
    if failed:
        sys.exit(f"access-check: nameless controls in {', '.join(failed)} (docs/accessibility.md)")


if __name__ == "__main__":
    main(sys.argv[1:])
