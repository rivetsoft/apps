#!/usr/bin/env python3
"""rivet-dev check-app APP… | all [--strict] [--json]: what in an app drifts from the shared crates and
Rivet's words, found mechanically, each with the fix.

Every finding is one line: FILE:LINE: RULE: what was found. Then: what to do instead.
Apps on REPORT_ONLY (Softcore and Greeter, each with its reason) are listed and never fail; any
other app fails on its first finding, so a new app starts clean. --strict fails every app.

The rules, and the fix each one asks for:
  own-color   A color made in the app (Color32::from_rgb, a hex literal, Color32::RED).
              Use ui.visuals() colors, rivet_look::theme::status(ctx), rivet_look::style::drawn(ctx)
              or the palette. Rivet Shell's desktop colors reach every app only through these.
  own-radius  A corner radius written as a number. Use rivet_look::theme::r_xs/r_sm/r_md/r_lg/r_button.
  own-font    A font made or loaded in the app (FontId::new/proportional, FontDefinitions).
              Use rivet_look::fonts::ui_font(size), or RichText .small()/.strong()/.monospace().
  prefs       A Preferences window not drawn by rivet_look::prefs::show (or prefs::layout).
  menus       Menus not written through rivet_menu::Menus (egui's MenuBar, ui.menu_button("File")).
  no-menu     A window with neither rivet_menu nor rivet_look::toolbar::menu_button.
  screenshot  No --screenshot hook (rivet_app::run, rivet_kit::app::run or rivet_kit::headless).
  alloc       main() doesn't call rivet_kit::mem::alloc::setup() first.
  changelog   No CHANGELOG.md, or no "## Unreleased" (or released version) section in it.
  desktop     No data/PROGRAM.desktop (with Name, Exec=PROGRAM and Icon=PROGRAM), data/PROGRAM.svg
              or data/PROGRAM-modern.svg.
  readme      No README.md.
  tools       Tools for AI assistants (PROGRAM mcp) served without rivet-tools, or an app marked
              tools = true that serves none. Declare the tools with rivet_tools (docs/app-tools.md).
  copy        Words against the rivet-copy skill: an exclamation mark; simply, just, easily,
              please or we; Title Case on a label, checkbox, hint or tooltip (those are sentence case).
  check-copy  The public words, from rivet check-copy (utilities/lib/rivet_copy.py): summaries,
              README leads and listings that drift from [package.metadata.rivet.copy], and words
              that break its rules. Run rivet copy sync, or change the copy block.
  long        A hint, tooltip, label or page subtitle over its length budget, or more than one
              sentence ("no big descriptors"). Keep one short sentence; the rest goes in
              docs/guide-backlog.md.
  i18n        Only in apps marked i18n = true (docs/i18n.md), so apps are converted one at a time:
              words written into the code where a person reads them (a label, button, tooltip,
              menu item or dialog given a string), a t!("id") English doesn't have, sizes or dates
              not written the language's way, or a catalog main() never registers. Put the words
              in locales/en/PROGRAM.ftl and show them with rivet_i18n::t!; words that aren't
              language (a glyph, a file name) carry // check-app: allow.

The shared pieces from the standardization waves (docs/ecosystem.md, "Target state"):
  own-dialog        An egui::Modal of the app's own. Use rivet_look::dialog.
  own-search        A search or filter field of the app's own. Use rivet_look::search::SearchBox.
  own-drop          Files dropped in read from egui (dropped_files, hovered_files). Use rivet_kit::wldrop.
  own-spinner       egui's spinner. Use rivet_look::widgets::spinner or page_spinner.
  own-settings      A settings file parsed by hand (split_once('=')). Use rivet_xdg::settings.
  own-context-menu  egui's context_menu. Use rivet_menu::context.
  own-menu-style    A menu style or styled menu bar of the app's own. Use rivet_menu.
  own-accent        An accent written into the code. Take it from the person's settings.
  own-on-color      Text color on a fill worked out by the app. Use rivet_look::theme::on.
  own-glyphs        Icons painted by the app. Use rivet_look::glyphs.
  own-retro-box     Retro's 4,4 hard shadow made by hand. Use rivet_look::ink::retro_frame.
  own-helper        human_size, a "~/" path or fuzzy_score written again. Use rivet_xdg::text
                    and rivet_look::quick::fuzzy_score.
  crash             No crash reports, or none shown. Use rivet_xdg::crash and rivet_look::crash.

The keys (docs/keyboard.md):
  keys          No src/keys.rs declaring the app's keys, or no test that runs keys::check(ALL) on
                them, which fails on two actions with the same default key.
  keys-standard A standard action (rivet_menu::standard) moved off its standard key, or left with
                none, without its id in keys-exceptions in [package.metadata.rivet]. Adding keys
                beside the standard ones is fine.
"""
import os
import re
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))

# Apps whose findings are listed and never fail CI, each with the reason it stays. A new app is
# never added here.
REPORT_ONLY = {
    # The compositor: it runs the session, so it has no window, menu or launcher entry of an
    # app's, and its allocator and crash reports are its own.
    "softcore",
    # The login screen: one full-screen face greetd runs before anyone signs in (see RULES_EXEMPT).
    "greeter",
}

# Rules that don't apply to an app, each with the reason.
RULES_EXEMPT = {
    # The login screen has no menu, and greetd's account, which runs it, has nobody to show a
    # crash report to.
    "greeter": {"no-menu", "crash"},
}

# Apps whose menu entry is another window of theirs: Rivet Shell's is its Settings window (the
# file apps.sh picks); the shell itself is started by the session, not from a menu.
DESKTOP = {"shell": "rivet-shell-settings.desktop"}

FIX = {
    "own-color": "use ui.visuals(), rivet_look::theme::status(ctx), rivet_look::style::drawn(ctx) or the palette",
    "own-radius": "use rivet_look::theme::r_xs()/r_sm()/r_md()/r_lg()/r_button()",
    "own-font": "use rivet_look::fonts::ui_font(size), or RichText .small()/.strong()/.monospace()",
    "tools": "declare the tools with rivet_tools::Tool and serve them with rivet_tools::App (docs/app-tools.md); mark the app tools = true in [package.metadata.rivet]",
    "prefs": "draw Preferences with rivet_look::prefs::show (pages as prefs::Tab, settings on prefs::card)",
    "menus": "write the menus once as fn menus(&mut self, m: &mut rivet_menu::Menus), drawn with Menus::draw and exported with rivet_menu::AppMenu",
    "no-menu": "add rivet_look::toolbar::menu_button at the toolbar's right, drawing the rivet_menu menus",
    "screenshot": "start the window with rivet_kit::app::run(&window, screenshot, …) and step the Shot each frame",
    "alloc": "call rivet_kit::mem::alloc::setup() as the first line of main()",
    "changelog": "keep CHANGELOG.md with a \"## Unreleased\" section (changes go in changes/NAME.md fragments)",
    "desktop": "add data/PROGRAM.desktop (Name=, Exec=PROGRAM, Icon=PROGRAM), data/PROGRAM.svg (Retro) and data/PROGRAM-modern.svg (Modern)",
    "readme": "add README.md: the app's name, one line on what it does, its screenshot, how to build it",
    "copy": "follow .claude/skills/rivet-copy: no !, no simply/just/easily/please/we, sentence case for labels",
    "long": "one short sentence; move the rest to docs/guide-backlog.md",
    "own-dialog": "ask with rivet_look::dialog::confirm, choose (three answers) or ask (Question::danger for a delete or discard); dialog::info for a sheet with one Close; a dialog the app lays out itself is dialog::modal",
    "own-search": "use rivet_look::search::SearchBox for every search and filter field",
    "own-drop": "take dropped files with rivet_kit::wldrop::show(ctx, area, title, hint), which works on Wayland and draws the one drop highlight",
    "own-spinner": "use rivet_look::widgets::spinner(ui) inline, or widgets::page_spinner(ui) for a page",
    "own-settings": "keep settings with rivet_xdg::settings::Settings (load, value, flag, text_or, set, save), which keeps keys it doesn't know",
    "own-context-menu": "write a right-click menu with rivet_menu::context(&resp, |m| …)",
    "own-menu-style": "draw menus with rivet_menu: Menus::draw for the bar, rivet_menu::hamburger, and rivet_menu::menu_style for any other popup",
    "own-accent": "take the accent from the person's settings: rivet_look::live::Appearance, shown with prefs::appearance",
    "own-on-color": "use rivet_look::theme::on(fill) for text on a colored fill",
    "own-glyphs": "draw icons with rivet_look::glyphs (glyphs::paint, glyphs::show) or toolbar::icon_button(ui, Glyph::…, …)",
    "own-retro-box": "frame it with rivet_look::ink::retro_frame or ink::framed",
    "own-helper": "use rivet_xdg::text::{human_size, tidy_path, expand_home} and rivet_look::quick::fuzzy_score",
    "keys": "declare every key in src/keys.rs (Action consts, ALL, FIXED) with a test asserting rivet_look::keys::check(ALL) is empty (docs/keyboard.md)",
    "keys-standard": "keep the standard key (add others beside it), or list the action's id in keys-exceptions = [\"…\"] in [package.metadata.rivet] and docs/keyboard.md's exceptions",
    "crash": "call rivet_xdg::crash::install(CRASH) in main() and rivet_look::crash::show_unseen(ctx, &CRASH) each frame",
    "i18n": "put the words in locales/en/PROGRAM.ftl (with es, de, fr and pt-BR beside it) and show them with rivet_i18n::t!(\"id\"); sizes with rivet_i18n::fmt::size, dates with fmt::date and the rest (docs/i18n.md)",
}

# Patterns for the rules of the shared pieces, each matched against one line of code with its
# comments left out.
SHARED = [
    ("own-dialog", re.compile(r"\begui::Modal::new\(|\bModal::new\(")),
    ("own-search", re.compile(r"\.hint_text\(\s*\"(?:Search|Find|Filter)")),
    ("own-drop", re.compile(r"\b(?:dropped_files|hovered_files)\b")),
    ("own-spinner", re.compile(r"\b(?:egui::)?Spinner::new\(|\bui\.spinner\(\)|\.add\(\s*egui::Spinner\b")),
    ("own-context-menu", re.compile(r"\.context_menu\(")),
    ("own-menu-style", re.compile(r"\bfn (?:menu_style|comfy_menu|roomy_menu|roomy)\b|\.draw_styled\(")),
    ("own-accent", re.compile(r"\baccent:\s*\[\s*0x[0-9a-fA-F]{2}\s*,")),
    ("own-on-color", re.compile(r"\bink::on\(|\bStatusColors::on\(|\bfn (?:ink_on|accent_text)\b")),
    # A function named for a glyph counts when it paints (takes a Painter or a Ui), not one that
    # picks a shared Glyph or reads a font's outlines.
    ("own-glyphs", re.compile(r"\benum Glyphs?\b|\bfn \w*glyph\w*\s*(?:<[^>]*>)?\([^)]*\b(?:Painter|Ui)\b")),
    ("own-retro-box", re.compile(r"offset:\s*\[\s*4\s*,\s*4\s*\]|\bfn retro_box\b")),
    ("own-helper", re.compile(r"\bfn (?:human_size|fuzzy_score|tilde_path)\b|\bfn (?:tilde|tidy|short)\s*\(\s*\w+\s*:\s*&(?:std::path::)?Path\s*\)")),
]

# Apps with a window but no keymap of their own: Rivet Shell's keys live in its own popups and the
# compositor's bindings, Softcore's in its settings file, Greeter's in the lock screen's face.
KEYS_EXEMPT = {"shell", "softcore", "greeter"}

STANDARD = os.path.join(ROOT, "crates", "rivet-menu", "src", "standard.rs")


def key_set(keys):
    """A list of keys as rivet_look::keys::parse_list reads it ("Ctrl+, Ctrl+P"), as a set."""
    out = set()
    for piece in keys.strip().split(", "):
        piece = piece.strip()
        if piece.endswith("+") and not piece.endswith("++") and piece != "+":
            piece += ","
        if piece:
            out.add(piece.lower())
    return out


def standard_keys():
    """Each standard action's const name: (id, its keys)."""
    text = read(STANDARD)
    return {m.group(1): (m.group(2), m.group(3)) for m in re.finditer(r'pub const (\w+): Action = Action::new\("(\w+)",\s*"[^"]*",\s*"[^"]*",\s*"([^"]*)"\)', text)}


def check_keys(app):
    """The app's keys are declared once, tested for clashes, and the standard ones stay standard."""
    if not app.window or app.id in KEYS_EXEMPT:
        return
    path = os.path.join(app.dir, "src", "keys.rs")
    text = read(path)
    if not text:
        app.add(path, 0, "keys", "no src/keys.rs")
        return
    if not re.search(r"keys::check\(\s*(?:crate::keys::)?ALL\s*\)", text):
        app.add(path, 0, "keys", "no test runs keys::check(ALL)")
    cargo = read(os.path.join(app.dir, "Cargo.toml"))
    meta = re.search(r"^\[package\.metadata\.rivet\]\n((?:(?!\[)[^\n]*\n)*)", cargo, re.M)
    ex = re.search(r"keys-exceptions\s*=\s*\[([^\]]*)\]", meta.group(1)) if meta else None
    allowed = set(re.findall(r'"(\w+)"', ex.group(1))) if ex else set()
    std = standard_keys()
    body = re.split(r"^#\[cfg\(test\)\]", text, flags=re.M)[0]
    for m in re.finditer(r'standard::(\w+)((?:\.\w+\((?:"(?:[^"\\]|\\.)*"|\w+)?\))*)', body):
        if m.group(1) not in std:
            continue
        sid, keys = std[m.group(1)]
        k = re.search(r'\.keys\("([^"]*)"\)', m.group(2))
        if not k or sid in allowed:
            continue
        if not key_set(keys) <= key_set(k.group(1)):
            app.add(path, line_of(text, m.start()), "keys-standard", f'{sid} is on "{k.group(1)}", not the standard "{keys}"')


# Names that are capitalized wherever they are, so they don't make a label Title Case.
NAMES = set("""Rivet Riveting Cloud Burrow Bubble Shell Files Notes Edit Terminal Calendar Mail Contacts Bookmarks Recap Snip
Vice Color Fetch Reader Cinema Greeter Manager Softcore Long Shot FTP SFTP FTPS Google Microsoft
Outlook Gmail CalDAV CardDAV IMAP SMTP Wayland Linux GTK Qt KDE GNOME Hyprland Sway Niri PipeWire
Firefox Chromium Chrome Markdown PDF PDFs AppImage Flatpak Docker Podman Incus Boat Composio Claude
Codex Grok OpenCode OpenRouter DeepSeek Hermes GitHub Retro Modern Ctrl Shift Alt Super Esc Enter Tab
Preferences Integrations Appearance Keyboard General About F2 F9 F10 F11 MCP OAuth Whisper API AI URL USB SSH Rivets Rivet's I Monday Sunday January OK""".split())

UI_LABEL = r"(?:\.label\(|\.checkbox\([^,()]*,|\bhint\(\s*ui\s*,|\.on_hover_text\(|\.hint_text\(|\bempty\(\s*ui\s*,|\bnote\(\s*ui\s*,|\.about\(|\bcard\(\s*ui\s*,|\bheading\(\s*ui\s*,|\bswitch\([^,()]*,[^,()]*,[^,()]*,|egui::Label::new\(|RichText::new\()"
UI_BUTTON = r"(?:\.button\(|Button::new\(|\.selectable_label\([^,()]*,|\.selectable_value\([^,()]*,[^,()]*,|\bm\.item\(|\bm\.check\(|\bm\.radio\(|\bm\.menu\(|\.menu_button\(|Tab::new\(|\.small_button\(|\bAction::new\(\s*\x22[^\x22]*\x22,|\.titled\()"
STR = r'\s*(?:&?format!\()?\s*"((?:[^"\\]|\\.)*)"'
LABEL_RE = re.compile(UI_LABEL + STR)
BUTTON_RE = re.compile(UI_BUTTON + STR)


# Programs released from their crate's folder (rivet.toml's projects), by app id.
CRATES = {"icons": "../crates/rivet-icons", "cursors": "../crates/rivet-cursor"}


class App:
    def __init__(self, dirname):
        self.dir = os.path.join(ROOT, "apps", dirname)
        self.dirname = dirname
        self.id = {"rivet-files": "files", "rivetctl": "rivetctl", "gaugectl": "gaugectl", "riveting": "riveting", "softcore": "softcore", "rivet-fetch": "fetch", "rivet-cli": "cli"}.get(dirname, dirname.removeprefix("rivet-"))
        self.id = next((i for i, d in CRATES.items() if d == dirname), self.id)
        cargo = read(os.path.join(self.dir, "Cargo.toml"))
        bins = re.findall(r'\[\[bin\]\]\s*name\s*=\s*"([^"]+)"', cargo)
        pkg = re.search(r'^name\s*=\s*"([^"]+)"', cargo, re.M)
        self.program = bins[0] if bins else (pkg.group(1) if pkg else dirname)
        # The window rules are for kind = "gui" in [package.metadata.rivet] (docs/cli.md); a tui,
        # cli or server program (rivetctl, Rivet Fetch, the rivet command, Burrow Bubble) is held to
        # the changelog and README rules only. Without the metadata, what it builds with decides.
        meta = re.search(r"^\[package\.metadata\.rivet\]\n(?:(?!\[).*\n)*?kind\s*=\s*\"([a-z-]+)\"", cargo, re.M)
        self.kind = meta.group(1) if meta else None
        self.window = self.kind in ("gui", "compositor") if meta else bool(re.search(r"^eframe\s*=", cargo, re.M)) or "rivet-kit" in cargo
        self.findings = []

    def add(self, path, line, rule, text):
        self.findings.append((os.path.relpath(path, ROOT) if path else os.path.relpath(self.dir, ROOT), line, rule, text))


def read(p):
    try:
        with open(p, encoding="utf-8") as f:
            return f.read()
    except OSError:
        return ""


def sources(app):
    out = []
    for base, dirs, files in os.walk(os.path.join(app.dir, "src")):
        dirs[:] = [d for d in dirs if d not in ("tests", "app") or True]
        for f in sorted(files):
            if f.endswith(".rs") and f != "tests.rs":
                p = os.path.join(base, f)
                text = read(p)
                # Leave out the tests at the end of the file: they hold made-up values on purpose.
                m = re.search(r"^#\[cfg\(test\)\]\s*\n\s*mod tests", text, re.M)
                if m:
                    text = text[: m.start()]
                out.append((p, text))
    return out


def line_of(text, pos):
    return text.count("\n", 0, pos) + 1


def allowed_lines(text):
    """The numbers of the lines marked `// check-app: allow`: on the line itself, or on the line
    after one that opens a block, where rustfmt moves a comment that followed the `{`."""
    lines = text.split("\n")
    allowed = set()
    for i, l in enumerate(lines, 1):
        if "check-app: allow" in l:
            allowed.add(i)
            if l.strip().startswith("//") and i > 1 and lines[i - 2].rstrip().endswith("{"):
                allowed.add(i - 1)
    return allowed


def code_lines(text):
    """Each line with its comments left out, and its number."""
    allowed = allowed_lines(text)
    for i, l in enumerate(text.split("\n"), 1):
        s = l.strip()
        if s.startswith("//") or s.startswith("*") or s.startswith("#[") or i in allowed:
            continue
        yield i, re.sub(r"\s//[^\"]*$", "", l)


def check_code(app, srcs):
    for p, text in srcs:
        for i, l in code_lines(text):
            if "check-app: allow" in l:
                continue
            m = re.search(r"Color32::from_(?:rgb|rgba_unmultiplied|rgba_premultiplied|gray|hex)\(\s*(?:0x|\d)|Color32::(?:RED|GREEN|BLUE|YELLOW|GOLD|ORANGE|BROWN|KHAKI|LIGHT_\w+|DARK_\w+|GRAY|LIGHT_GRAY)\b|\"#[0-9a-fA-F]{6}\"", l)
            if m:
                app.add(p, i, "own-color", m.group(0))
            m = re.search(r"CornerRadius::same\(\s*\d+|\.corner_radius\(\s*\d+(?:\.\d+)?\s*\)|rect_(?:filled|stroke)\([^,]+,\s*\d+(?:\.\d+)?\s*,", l)
            if m:
                app.add(p, i, "own-radius", m.group(0))
            m = re.search(r"FontId::(?:new|proportional)\(|FontDefinitions::default\(\)|\.set_fonts\(\s*defs", l)
            if m:
                app.add(p, i, "own-font", m.group(0))
            own_settings = settings_file(p)
            for rule, rx in SHARED:
                m = rx.search(l)
                # A settings file's default accent is the person's until they pick one.
                if m and not (rule == "own-accent" and own_settings):
                    app.add(p, i, rule, m.group(0))
            if own_settings:
                m = re.search(r"split_once\(\s*'='\s*\)|split_once\(\s*\"=\"\s*\)", l)
                if m:
                    app.add(p, i, "own-settings", m.group(0))


def settings_file(path):
    """Is this the code of the app's own settings file (not another format it reads)?"""
    return os.path.basename(path) in ("settings.rs", "store.rs", "config.rs")


def check_structure(app, srcs):
    allsrc = "\n".join(t for _, t in srcs)
    main = read(os.path.join(app.dir, "src/main.rs"))
    if app.window:
        if '"Preferences' in allsrc and not re.search(r"prefs::(?:show|layout|layout_with)\(", allsrc):
            app.add(None, 0, "prefs", "Preferences is mentioned but no prefs::show or prefs::layout draws it")
        uses_menu = "rivet_menu::" in allsrc or "use rivet_menu" in allsrc
        m = re.search(r"egui::MenuBar::new\(\)|egui::menu::bar\(|\.menu_button\(\s*\"(?:File|Edit|View|Help)\"", allsrc)
        if m and not uses_menu:
            app.add(None, 0, "menus", f"menus drawn with {m.group(0)} and not through rivet_menu")
        if not uses_menu and "toolbar::menu_button" not in allsrc and "menu_button(" not in allsrc:
            app.add(None, 0, "no-menu", "the window has no menu")
        # rivet_app::run (docs/app-layer.md) does the screenshot hook, the allocator and crash reports.
        layer = bool(re.search(r"rivet_app::(?:App::(?:new|with_args)|run)\(", main))
        if not layer and not re.search(r"--screenshot|screenshot_arg", allsrc):
            app.add(os.path.join(app.dir, "src/main.rs"), 0, "screenshot", "no --screenshot hook")
        if main and not layer and "alloc::setup()" not in main:
            app.add(os.path.join(app.dir, "src/main.rs"), 0, "alloc", "main() doesn't call rivet_kit::mem::alloc::setup()")
        if main and not layer and "crash::install(" not in allsrc:
            app.add(os.path.join(app.dir, "src/main.rs"), 0, "crash", "no crash reports: rivet_xdg::crash::install is never called")
        elif main and not re.search(r"crash::show_unseen\(|crash::Notice\b", allsrc):
            app.add(None, 0, "crash", "crash reports are kept but never shown: no rivet_look::crash::show_unseen")
        entry = app.program
        desk = os.path.join(app.dir, "data", DESKTOP.get(app.id, entry + ".desktop"))
        dtext = read(desk)
        if not dtext:
            app.add(desk, 0, "desktop", "missing")
        else:
            for k in ("Name=", f"Exec={app.program}", f"Icon={entry}"):
                if k not in dtext:
                    app.add(desk, 0, "desktop", f"no {k} line")
        svg = os.path.join(app.dir, "data", entry + ".svg")
        if not os.path.exists(svg):
            app.add(svg, 0, "desktop", "no icon")
        elif not os.path.exists(os.path.join(app.dir, "data", entry + "-modern.svg")):
            app.add(svg, 0, "desktop", "no Modern icon (data/PROGRAM-modern.svg)")
    cl = os.path.join(app.dir, "CHANGELOG.md")
    ctext = read(cl)
    if not ctext:
        app.add(cl, 0, "changelog", "missing")
    elif not re.search(r"^## (?:Unreleased|\d+\.\d+\.\d+)", ctext, re.M):
        app.add(cl, 0, "changelog", "no \"## Unreleased\" section")
    check_tools(app, main, allsrc)
    if not os.path.exists(os.path.join(app.dir, "README.md")):
        app.add(None, 0, "readme", "no README.md")


def check_tools(app, main, allsrc):
    """An app that serves tools to AI assistants does it through rivet-tools, and says so."""
    cargo = read(os.path.join(app.dir, "Cargo.toml"))
    serves = re.search(r'Some\(\s*"mcp"\s*\)|==\s*Some\(\s*"mcp"\s*\)|"mcp"\s*=>|\.tools\(', main)
    marked = re.search(r"^\[package\.metadata\.rivet\]\n(?:(?!\[).*\n)*?tools\s*=\s*true", cargo, re.M)
    main_path = os.path.join(app.dir, "src/main.rs")
    if serves and not re.search(r"^rivet-tools\s*=", cargo, re.M):
        app.add(main_path, 0, "tools", f"{app.program} mcp is served without rivet-tools")
    if re.search(r'"protocolVersion"', allsrc) and serves:
        app.add(main_path, 0, "tools", "the MCP handshake is written in the app; rivet_tools::serve answers it")
    if marked and not serves:
        app.add(None, 0, "tools", f"marked tools = true, but {app.program} has no mcp command")


def sentences(s):
    return len([x for x in re.split(r"(?<=[.?])\s+(?=[A-Z])", s.strip()) if x])


SMALL = set("a an and as at but by for from in into of on onto or over the to with".split())


def title_case(s):
    words = re.findall(r"[A-Za-z][A-Za-z']*", re.sub(r"\{[^}]*\}", "", s))[1:]
    rest = [w for w in words if w.lower() not in SMALL and w not in NAMES and len(w) >= 3]
    if not rest or not all(w[0].isupper() for w in rest):
        return False
    return len(rest) >= 2 or any(w.lower() in SMALL and w[0].isupper() for w in words)


def check_copy(app, srcs):
    for p, text in srcs:
        for rx, kind in ((LABEL_RE, "label"), (BUTTON_RE, "button")):
            for m in rx.finditer(text):
                s = m.group(1)
                if not re.search(r"[A-Za-z]{2}", s) or "\\n" in s and kind == "button":
                    continue
                i = line_of(text, m.start())
                call = m.group(0)
                if re.search(r"!(?:\s|$|\")", s + '"') and not re.search(r"!=", s):
                    app.add(p, i, "copy", f'exclamation mark: "{s}"')
                w = re.search(r"\b(simply|just|easily|please|we)\b", s, re.I)
                if w:
                    app.add(p, i, "copy", f'"{w.group(1)}" in "{s}"')
                plain = re.sub(r"\{[^}]*\}", "x", s)
                if kind == "label" and "RichText" not in call and "Label::new" not in call and title_case(s) and len(s) < 60 and not s.endswith("…"):
                    app.add(p, i, "copy", f'Title Case on a label (labels are sentence case): "{s}"')
                budget = 70 if call.startswith(".about") else 80 if "on_hover_text" in call else 100
                words = [w for w in plain.split() if w.strip("…") not in NAMES]
                if kind == "button" and len(words) > 4:
                    app.add(p, i, "long", f'a button or menu item of {len(plain.split())} words (1 to 3): "{s}"')
                elif kind == "label" and (len(plain) > budget or sentences(plain) > 2):
                    app.add(p, i, "long", f'{len(plain)} characters, {sentences(plain)} sentences (budget {budget}, one sentence): "{s[:60]}…"')


# More calls that take words a person reads, for the i18n rule: what screen readers say, dialog
# questions and their lines, links, and the shared switch rows.
I18N_CALLS = r"(?:\.accessible_name\(|\.role\(\s*Role::\w+\s*,|Question::(?:new|danger)\(|\.line\(|\.hyperlink_to\(|\bswitch_row\([^,()]*,[^,()]*,[^,()]*,|\.described\(|\.tip\(|\bflash\(|\bmessage\()"
I18N_RE = re.compile(I18N_CALLS + STR)
FTL_ID = re.compile(r"^([A-Za-z][\w-]*)\s*=", re.M)


def i18n_on(app):
    cargo = read(os.path.join(app.dir, "Cargo.toml"))
    return bool(re.search(r"^\[package\.metadata\.rivet\]\n(?:(?!\[).*\n)*?i18n\s*=\s*true", cargo, re.M))


def check_i18n(app, srcs):
    """In an app converted to rivet-i18n, every word a person reads comes from its catalog."""
    ftl_path = os.path.join(app.dir, "locales", "en", app.program + ".ftl")
    ftl = read(ftl_path)
    if not ftl:
        app.add(ftl_path, 0, "i18n", "marked i18n = true but has no English catalog")
    ids = set(FTL_ID.findall(ftl))
    main = read(os.path.join(app.dir, "src/main.rs"))
    if main and "rivet_i18n::register(" not in main and not re.search(r"\.words\(&(?:crate::)?I18N\)", main):
        app.add(os.path.join(app.dir, "src/main.rs"), 0, "i18n", "main() doesn't call rivet_i18n::register(&I18N), so shared crates can't find the app's words")
    for p, text in srcs:
        allowed = allowed_lines(text)
        for rx in (LABEL_RE, BUTTON_RE, I18N_RE):
            for m in rx.finditer(text):
                s = m.group(1)
                i = line_of(text, m.start())
                line = text.split("\n")[i - 1].strip()
                if i in allowed or line.startswith("//") or not re.search(r"[A-Za-z]{2}", re.sub(r"\{[^}]*\}", "", s)):
                    continue
                # An action's English label stays in the code: its words are the message action-ID.
                act = re.search(r'Action::new\(\s*"(\w+)"', m.group(0))
                if (act and f"action-{act.group(1)}" in ids) or ".titled(" in m.group(0):
                    continue
                app.add(p, i, "i18n", f'words in the code: "{s[:60]}"')
        for m in re.finditer(r'\bt!\(\s*"([^"]+)"', text):
            if ids and m.group(1) not in ids:
                app.add(p, line_of(text, m.start()), "i18n", f'{m.group(1)} isn\'t in {os.path.relpath(ftl_path, ROOT)}')
        for i, l in code_lines(text):
            m = re.search(r"\bhuman_size\(|\.format\(\s*\"%[^\"]*[aAbBdHMY]", l)
            if m and i not in allowed:
                app.add(p, i, "i18n", f"{m.group(0)} writes it the English way; use rivet_i18n::fmt")
    # The English words follow Rivet's rules as they did in the code.
    for m in re.finditer(r"^([A-Za-z][\w-]*)\s*=\s*(.+)$", ftl, re.M):
        s = m.group(2)
        if re.search(r"!(?:\s|$)", s):
            app.add(ftl_path, line_of(ftl, m.start()), "copy", f'exclamation mark: "{s}"')
        w = re.search(r"\b(simply|just|easily|please|we)\b", s, re.I)
        if w:
            app.add(ftl_path, line_of(ftl, m.start()), "copy", f'"{w.group(1)}" in "{s}"')


def check(dirname):
    app = App(dirname)
    srcs = sources(app)
    if app.window:
        check_code(app, srcs)
        check_copy(app, srcs)
    if i18n_on(app):
        check_i18n(app, srcs)
    check_structure(app, srcs)
    check_keys(app)
    app.findings = [f for f in app.findings if f[2] not in RULES_EXEMPT.get(app.id, set())]
    return app


def app_dirs():
    return sorted(d for d in os.listdir(os.path.join(ROOT, "apps")) if os.path.isfile(os.path.join(ROOT, "apps", d, "Cargo.toml"))) + list(CRATES.values())


def resolve(name):
    for i, d in CRATES.items():
        if name in (i, os.path.basename(d), f"rivet-{i}"):
            return d
    for d in (name, f"rivet-{name}"):
        if os.path.isfile(os.path.join(ROOT, "apps", d, "Cargo.toml")):
            return d
    if name == "files":
        return "rivet-files"
    sys.exit(f"check-app: no app {name} in apps/")


def print_json(dirs, strict, every):
    """--json: every finding as one JSON list, for rivet check: file, line, rule, text, fix, and
    whether it fails (report-only apps and pending words don't)."""
    import json
    import rivet_copy

    out = []
    for d in dirs:
        app = check(d)
        report_only = app.id in REPORT_ONLY and not strict
        for path, line, rule, text in app.findings:
            out.append({"app": d, "file": path and os.path.relpath(path, ROOT), "line": line, "rule": rule, "text": text, "fix": FIX[rule], "fails": not report_only})
    rivet_copy.ROOT = ROOT
    for path, line, rule, text, pending in rivet_copy.check(None if every else dirs):
        out.append({"app": None, "file": path, "line": line, "rule": rule, "text": text, "fix": rivet_copy.FIX[rule], "fails": not pending})
    print(json.dumps(out, indent=1))
    return 1 if any(f["fails"] for f in out) else 0


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    strict = "--strict" in sys.argv
    if not args or "-h" in sys.argv or "--help" in sys.argv:
        print(__doc__)
        return 0 if args or "-h" in sys.argv or "--help" in sys.argv else 1
    dirs = app_dirs() if args == ["all"] else [resolve(a) for a in args]
    if "--json" in sys.argv:
        return print_json(dirs, strict, args == ["all"])
    gh = os.environ.get("GITHUB_ACTIONS") == "true"
    failed = []
    for d in dirs:
        app = check(d)
        report_only = app.id in REPORT_ONLY and not strict
        if not app.findings:
            print(f"{d}: clean")
            continue
        by = {}
        for f in app.findings:
            by[f[2]] = by.get(f[2], 0) + 1
        summary = ", ".join(f"{n} {r}" for r, n in sorted(by.items()))
        print(f"{d}: {len(app.findings)} findings ({summary}){' (report-only)' if report_only else ''}")
        for path, line, rule, text in app.findings:
            where = f"{path}:{line}" if line else path
            print(f"  {where}: {rule}: {text}")
            if gh and not report_only:
                print(f"::error file={path},line={max(line, 1)},title=check-app {rule}::{text}. {FIX[rule]}")
        print("  To fix:")
        for r in sorted(by):
            print(f"    {r}: {FIX[r]}")
        if not report_only:
            failed.append(d)
    # The public words (rivet check-copy): every app's, the report-only ones too.
    import rivet_copy

    rivet_copy.ROOT = ROOT
    words = rivet_copy.check(None if args == ["all"] else dirs)
    print(f"public words: {'clean' if not words else f'{len(words)} findings'}")
    if rivet_copy.report(words, "check-app"):
        failed.append("their public words (check-copy)")
    if failed:
        print(f"\ncheck-app: {', '.join(failed)} drift from the shared crates or Rivet's words; fix the findings above.", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
