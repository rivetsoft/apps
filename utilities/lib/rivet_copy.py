#!/usr/bin/env python3
"""rivet copy: Rivet's public words, kept in one place and written everywhere else from it.

  rivet copy sync [APP…]       Write every place from the source (below), or only those apps'
  rivet copy show [APP]        The source, as the export has it
  rivet copy get APP FIELD     One field (headline, line, short, promo, package), for scripts
  rivet check-copy [APP…]      Fail when a place drifts from the source, or the words break a rule
                               (also run by check-app, so CI)

The source: each app's [package.metadata.rivet.copy] in its Cargo.toml (headline, line, short,
promo, pending), and [copy] in rivet.toml (the home page's words, the call to action and the
rules). docs/copy.md has the design. What each field becomes:

  short     Cargo description, the .desktop Comment, the AppStream summary, the Arch and AUR
            pkgdesc (with rivet.toml's package-suffix when it fits), Rivet Manager's catalog
            line and the --help banner
  headline  README lead (bold), the main README's table, the site's card and page lead
  line      README lead (after the headline), the site's summary and meta description
  all       copy.json, which the site vendors (scripts/copy-sync.mjs there)

The rules check-copy holds the words to, from rivet.toml's [copy]:
  drift       A place says something other than the source. Run rivet copy sync.
  built-with  "No GTK or Qt", "Rust and egui", "built on Rivet's core" and the like in a lead or
              a badge. Say what the app does for the person; how it's built goes lower down.
  british     A British spelling (colour, grey, centre). Rivet writes American.
  length      A headline over headline-max characters, or a short over short-max.
  name        Another product's name used as an ordinary word (riveting, a long shot, recap).
  form        A short ending in a period, a headline without one, or a field left empty.
A pending entry (Aaron hasn't picked it) is listed and never fails.
"""
import glob
import json
import os
import re
import sys
import tomllib

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
FIELDS = ("headline", "line", "short", "promo")
LEAD = ("<!-- copy:lead -->", "<!-- /copy:lead -->")
# Shell's launcher entry is its Settings window, which says what Settings does.
OWN_COMMENT = {"shell": False}
# The developer command (rivet-cli) has docs, not public words.
UNWORDED = {"cli"}
# Words a --help banner keeps capitalized after the colon.
PROPER = {"Markdown", "Rivet", "Linux", "PDFs", "SFTP"}

FIX = {
    "drift": "run rivet copy sync, or change the source in [package.metadata.rivet.copy]",
    "built-with": "lead with what it does for the person; how it's built goes in features or a section of its own",
    "british": "use the American spelling (color, gray, center, behavior)",
    "length": "shorten it; the limits are in rivet.toml's [copy]",
    "name": "use another word: that one is a product's name (rivet-voice, Hard limits 6)",
    "form": "a short has no period at the end, a headline and line end in one",
    "missing": "add the place, or the markers, so sync can write it",
}


def read(p):
    with open(p, encoding="utf-8") as f:
        return f.read()


def rel(p):
    return os.path.relpath(p, ROOT)


class App:
    def __init__(self, d, cargo):
        meta = cargo["package"]["metadata"]["rivet"]
        self.dir = d
        self.id = meta["id"]
        self.name = meta["name"]
        self.program = meta["program"]
        self.desktop = meta.get("desktop")
        self.kind = meta.get("kind")
        release = meta.get("release", {})
        self.dist = release.get("dist", self.program)
        self.channel = release.get("channel")
        self.held = bool(release.get("held"))
        self.copy = meta.get("copy")


class Source:
    def __init__(self):
        toml = os.path.join(ROOT, "rivet.toml")
        rules = tomllib.loads(read(toml)).get("copy", {}) if os.path.isfile(toml) else {}
        self.rules = rules
        self.home = rules.get("home", {})
        self.cta = rules.get("cta", {})
        # Apps whose source is in a repository of their own (Burrow Bubble), with their words here
        # so copy.json still has every app: [copy.elsewhere.ID] in rivet.toml, with name and repo.
        self.elsewhere = rules.get("elsewhere", {})
        self.apps = []
        # rivet.toml's projects: apps/*, and the crates with a program of their own.
        patterns = tomllib.loads(read(toml)).get("workspace", {}).get("projects", []) if os.path.isfile(toml) else []
        for p in sorted(m for pattern in patterns or ["apps/*"] for m in glob.glob(os.path.join(ROOT, pattern, "Cargo.toml"))):
            cargo = tomllib.loads(read(p))
            if "rivet" in cargo.get("package", {}).get("metadata", {}):
                self.apps.append(App(os.path.dirname(p), cargo))

    def find(self, name):
        for a in self.apps:
            if name in (a.id, a.program, os.path.basename(a.dir), f"rivet-{name}"):
                return a
        return None

    def app(self, name):
        return self.find(name) or sys.exit(f"rivet copy: no app {name}")

    def worded(self):
        return [a for a in self.apps if a.copy]

    def export(self):
        def pick(c):
            out = {k: c[k] for k in FIELDS + ("note",) if c.get(k)}
            if c.get("pending"):
                out["pending"] = True
            return out

        entries = [(os.path.basename(a.dir), a.id, {"name": a.name, **pick(a.copy)}) for a in self.worded()]
        entries += [(i, i, {"name": c["name"], **pick(c)}) for i, c in self.elsewhere.items()]
        apps = {i: e for _, i, e in sorted(entries)}
        rules = {k: self.rules[k] for k in ("headline-max", "short-max", "built-with", "british", "names") if k in self.rules}
        return {
            "about": "Rivetsoft's public words, written by rivet copy sync in rivetsoft/apps from each app's [package.metadata.rivet.copy] and rivet.toml's [copy]. Change them there, not here.",
            "home": pick(self.home),
            "cta": pick(self.cta),
            "apps": apps,
            "rules": rules,
        }


# --- How each field is written in each kind of file -------------------------------------------

def toml_str(s):
    return '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'


def rust_str(s):
    return s.replace("\\", "\\\\").replace('"', '\\"')


def xml_text(s):
    return s.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")


def sh_quote(s):
    if "'" not in s:
        return f"'{s}'"
    return '"' + re.sub(r'(["\\$`])', r"\\\1", s) + '"'


def lower_first(s):
    word = s.split(" ", 1)[0]
    if word in PROPER or (len(word) > 1 and word[1:].lower() != word[1:]):
        return s
    return s[0].lower() + s[1:]


def lead_block(c):
    if c["line"] == c["headline"]:
        return f"**{c['headline']}**"
    return f"**{c['headline']}** {c['line']}"


def table_cell(c):
    short = c["short"]
    if short.rstrip(".") == c["headline"].rstrip(".!…"):
        return f"**{c['headline']}**"
    return f"**{c['headline']}** {short}."


def package_desc(rules, short):
    """The pkgdesc: the short, then who it's from when that fits and it doesn't say so already."""
    full = short + rules.get("package-suffix", "")
    if "Rivetsoft" in short or len(full) > rules.get("short-max", len(full)):
        return short
    return full


class Place:
    """One field in one file: where it is and what it should say."""

    def __init__(self, path, what, find, want):
        self.path = path
        self.what = what
        self.find = find  # text -> (start, end) of the field's text, or None
        self.want = want


def regex_place(path, what, pattern, want, flags=re.M):
    def find(text):
        m = re.search(pattern, text, flags)
        return (m.start(1), m.end(1)) if m else None

    return Place(path, what, find, want)


# The --help banner of an app whose words are in Fluent: "help-title = Name: short", or the same
# as the first line of "help =", "cli-help-about" or "cli-help".
FLUENT_BANNER = r"^(?:(?:help-title|cli-help-about|cli-help) = |help =\n[ \t]+)(?:\{[^}\n]*\}|[^:\n{])+: ([^\n]*)$"


def fluent_banner(app_dir):
    """The English catalog holding the app's --help banner, else its main catalog, else None."""
    catalogs = sorted(glob.glob(os.path.join(app_dir, "locales", "en", "*.ftl")))
    return next((p for p in catalogs if re.search(FLUENT_BANNER, read(p), re.M)), catalogs[0] if catalogs else None)


def places(src, only=None):
    out = []
    for a in src.worded():
        if only is not None and a.id not in only:
            continue
        c = a.copy
        short = c["short"]
        out.append(regex_place(os.path.join(a.dir, "Cargo.toml"), "Cargo description", r'^\[package\]\n(?:(?!\[)[^\n]*\n)*?description = ("[^\n]*")$', toml_str(short)))
        if a.desktop and OWN_COMMENT.get(a.id, True):
            out.append(regex_place(os.path.join(a.dir, "data", a.desktop), ".desktop Comment", r"^Comment=(.*)$", short.rstrip(".")))
        for meta in glob.glob(os.path.join(a.dir, "packaging", "**", "*.metainfo.xml"), recursive=True):
            out.append(regex_place(meta, "AppStream summary", r"<summary>(.*?)</summary>", xml_text(short.rstrip("."))))
        package = package_desc(src.rules, short)
        pkgbuilds = glob.glob(os.path.join(ROOT, "packaging", "arch", a.dist, "PKGBUILD"))
        pkgbuilds += glob.glob(os.path.join(a.dir, "packaging", "aur", "*", "PKGBUILD"))
        for pb in pkgbuilds:
            out.append(regex_place(pb, "pkgdesc", r"^pkgdesc=(.*)$", sh_quote(package)))
        for si in glob.glob(os.path.join(a.dir, "packaging", "aur", "*", ".SRCINFO")):
            out.append(regex_place(si, "pkgdesc", r"^\tpkgdesc = (.*)$", package))
        out.append(regex_place(os.path.join(ROOT, "crates", "rivet-install", "catalog.json"), f"{a.id}'s catalog line", r'"id": "' + re.escape(a.id) + r'",\n\s*"title": "(?:[^"\\]|\\.)*",\n\s*"blurb": ("(?:[^"\\]|\\.)*")', json.dumps(short, ensure_ascii=False)))
        if a.kind == "compositor":
            # Rivet Manager writes the login screen's session entry itself, the same as data/'s.
            out.append(regex_place(os.path.join(ROOT, "crates", "rivet-install", "src", "session.rs"), "session entry's Comment", r"\\nComment=((?:[^\\\"]|\\[^n])*)\\n", rust_str(short.rstrip("."))))
        main = os.path.join(a.dir, "src", "main.rs")
        if os.path.isfile(main) and re.search(r'const HELP: &str = "(?:\\\n)?[^:\n"]+: ', read(main)):
            out.append(regex_place(main, "--help banner", r'const HELP: &str = "(?:\\\n)?[^:\n"]+: ([^\n]*)\n', rust_str(lower_first(short))))
        elif not (os.path.isfile(main) and "const HELP: &str" in read(main)):
            catalog = fluent_banner(a.dir)
            if catalog:
                out.append(regex_place(catalog, "--help banner", FLUENT_BANNER, lower_first(short)))
        readme = os.path.join(a.dir, "README.md")
        if os.path.isfile(readme):
            out.append(regex_place(readme, "README lead", re.escape(LEAD[0]) + r"\n(.*?)\n" + re.escape(LEAD[1]), lead_block(c), re.S))
        rel_dir = rel(a.dir)
        out.append(regex_place(os.path.join(ROOT, "README.md"), f"{a.name}'s row", r'^\| <img src="' + re.escape(rel_dir) + r'/data/[^|]*\|[^|]*\| ([^|]*?) \|', table_cell(c)))
    if src.home and only is None:
        out.append(regex_place(os.path.join(ROOT, "README.md"), "README lead", re.escape(LEAD[0]) + r"\n(.*?)\n" + re.escape(LEAD[1]), lead_block(src.home), re.S))
    export = src.rules.get("export")
    if export:
        body = json.dumps(src.export(), indent=2, ensure_ascii=False) + "\n"
        out.append(Place(os.path.join(ROOT, export), "export", lambda text: (0, len(text)), body))
    return out


def optional(place):
    # The main README lists the apps it lists; an app with no row there isn't drift.
    return place.what.endswith("'s row") or place.what.endswith("catalog line")


def sync_or_check(src, write, only=None):
    findings = []
    by_file = {}
    for p in places(src, only):
        by_file.setdefault(p.path, []).append(p)
    for path, ps in by_file.items():
        if not os.path.isfile(path):
            if ps[0].what == "export":
                text = ""
            else:
                findings.append((rel(path), 0, "missing", f"no {path}"))
                continue
        else:
            text = read(path)
        new = text
        for p in ps:
            span = p.find(new)
            if span is None:
                if p.what == "export":
                    span = (0, 0)
                elif optional(p):
                    continue
                else:
                    what = "the copy:lead markers" if p.what.endswith("lead") else p.what
                    findings.append((rel(path), 0, "missing", f"no {what} to write"))
                    continue
            s, e = span
            if new[s:e] != p.want:
                line = new.count("\n", 0, s) + 1
                findings.append((rel(path), line, "drift", f"{p.what} says {new[s:e][:70]!r}, the source {p.want[:70]!r}"))
                new = new[:s] + p.want + new[e:]
        if write and new != text:
            with open(path, "w", encoding="utf-8") as f:
                f.write(new)
    return findings


# --- The words themselves ----------------------------------------------------------------------

def product_forms(src):
    """Names as products: stripped before the name rule looks for ordinary words."""
    forms = set()
    for a in src.apps:
        forms.add(a.name)
        bare = a.name.removeprefix("Rivet ")
        if bare != a.name and (" " in bare or bare in ("Riveting", "Softcore")):
            forms.add(bare)
    forms.update({"Riveting", "Softcore", "Burrow Bubble", "Long Shot", "Rivet Shell", "Peek"})
    return sorted(forms, key=len, reverse=True)


def word_findings(rules, owner, text, forms):
    """What breaks a rule in one piece of public text that owner (an app id, or home) says."""
    out = []
    for pat in rules.get("built-with", []):
        if re.search(pat, text, re.I):
            out.append(("built-with", f"{re.search(pat, text, re.I).group(0)!r} in a lead"))
    for pat in rules.get("british", []):
        m = re.search(pat, text, re.I)
        if m:
            out.append(("british", f"{m.group(0)!r}"))
    plain = text
    for f in forms:
        plain = plain.replace(f, " ")
    for product, pats in rules.get("names", {}).items():
        if product == owner:
            continue
        for pat in pats:
            m = re.search(pat, plain, re.I)
            if m:
                out.append(("name", f"{m.group(0)!r} is {'a pun on Rivet' if product == '*' else product + ' (the product)'}"))
    return out


def copy_findings(rules, owner, label, c, forms, need=("headline", "line", "short")):
    out = []
    for k in need:
        if not c.get(k):
            out.append(("form", f"{label}: no {k}"))
    if not c.get("headline"):
        return out
    hmax, smax = rules.get("headline-max"), rules.get("short-max")
    if hmax and len(c["headline"]) > hmax:
        out.append(("length", f"{label}: the headline is {len(c['headline'])} characters, over {hmax}"))
    if c.get("short"):
        if smax and len(c["short"]) > smax:
            out.append(("length", f"{label}: the short is {len(c['short'])} characters, over {smax}"))
        if c["short"].endswith("."):
            out.append(("form", f"{label}: the short ends in a period"))
    for k in FIELDS:
        if c.get(k):
            for rule, what in word_findings(rules, owner, c[k], forms):
                out.append((rule, f"{label} {k}: {what}"))
    return out


BADGE = re.compile(r"(?:img\.shields\.io/badge/|!\[)[^\n]*")


def badge_findings(rules, path):
    out = []
    if not os.path.isfile(path):
        return out
    for n, line in enumerate(read(path).splitlines(), 1):
        if "img.shields.io/badge/" not in line:
            continue
        for pat in rules.get("built-with", []):
            m = re.search(pat, line, re.I)
            if m:
                out.append((rel(path), n, "built-with", f"a badge says {m.group(0)!r}"))
                break
    return out


def check(names=None, write=False):
    src = Source()
    rules = src.rules
    forms = product_forms(src)
    # An app with no [package.metadata.rivet] has no words to check; rivet check says so.
    picked = src.apps if not names else [a for a in map(src.find, names) if a]
    findings = []  # (path, line, rule, text, pending)
    every = not names
    for f in sync_or_check(src, write):
        if every or any(f[0].startswith(rel(a.dir) + "/") for a in picked) or f[0] in ("README.md", rules.get("export")):
            findings.append((*f, False))
    for a in picked:
        where = rel(os.path.join(a.dir, "Cargo.toml"))
        if not a.copy:
            if a.id not in UNWORDED:
                findings.append((where, 0, "missing", "no [package.metadata.rivet.copy]", False))
            continue
        for rule, text in copy_findings(rules, a.id, a.name, a.copy, forms):
            findings.append((where, 0, rule, text, bool(a.copy.get("pending"))))
        findings += [(*f, False) for f in badge_findings(rules, os.path.join(a.dir, "README.md"))]
    if every:
        for label, c, need in (("the home page", src.home, ("headline", "line", "short")), ("the call to action", src.cta, ("headline",))):
            for rule, text in copy_findings(rules, "home", label, c, forms, need) if c else []:
                findings.append(("rivet.toml", 0, rule, text, bool(c.get("pending"))))
        for i, c in src.elsewhere.items():
            for rule, text in copy_findings(rules, i, c["name"], c, forms):
                findings.append(("rivet.toml", 0, rule, text, bool(c.get("pending"))))
        findings += [(*f, False) for f in badge_findings(rules, os.path.join(ROOT, "README.md"))]
    return findings


def report(findings, prog="check-copy"):
    gh = os.environ.get("GITHUB_ACTIONS") == "true"
    failing = [f for f in findings if not f[4]]
    for path, line, rule, text, pending in findings:
        where = f"{path}:{line}" if line else path
        print(f"  {where}: {rule}: {text}{' (pending, not failing)' if pending else ''}")
        if gh and not pending:
            print(f"::error file={path},line={max(line, 1)},title={prog} {rule}::{text}. {FIX[rule]}")
    if failing:
        print("  To fix:")
        for r in sorted({f[2] for f in failing}):
            print(f"    {r}: {FIX[r]}")
    return failing


def main(argv):
    if not argv or argv[0] in ("-h", "--help", "help"):
        print(__doc__)
        return 0 if argv else 1
    cmd, rest = argv[0], argv[1:]
    if cmd == "sync":
        # sync APP…: only those apps' places (and the export), as rivet new does for a new app.
        src = Source()
        sync_or_check(src, True, {src.app(n).id for n in rest} if rest else None)
        if rest:
            return 0
        left = report(check())
        if left:
            print(f"rivet copy sync: wrote what it could; {len(left)} findings above need a person.", file=sys.stderr)
            return 1
        print("rivet copy sync: every place matches the source.")
        return 0
    if cmd == "check":
        findings = check(rest or None)
        failing = report(findings)
        if failing:
            print(f"check-copy: {len(failing)} findings; fix them above.", file=sys.stderr)
            return 1
        print(f"check-copy: {'every app' if not rest else ', '.join(rest)} clean.")
        return 0
    if cmd == "show":
        exp = Source().export()
        print(json.dumps(exp["apps"][Source().app(rest[0]).id] if rest else exp, indent=2, ensure_ascii=False))
        return 0
    if cmd == "get":
        if len(rest) != 2:
            sys.exit("rivet copy get APP FIELD")
        src = Source()
        c = src.home if rest[0] == "home" else (src.app(rest[0]).copy or {})
        if rest[1] == "package" and "short" in c:
            print(package_desc(src.rules, c["short"]))
            return 0
        if rest[1] not in c:
            sys.exit(f"rivet copy: {rest[0]} has no {rest[1]}")
        print(c[rest[1]])
        return 0
    sys.exit(f"rivet copy: no command {cmd} (sync, show, get, or check)")


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
