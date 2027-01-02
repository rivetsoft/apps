#!/usr/bin/env python3
"""Tests for check-app's rules: each one finds what it's for and leaves the shared API alone.
Run: python3 utilities/lib/check-app-test.py"""
import importlib.util
import io
import os
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("check_app", os.path.join(HERE, "check-app.py"))
ca = importlib.util.module_from_spec(spec)
spec.loader.exec_module(ca)


class Found:
    def __init__(self):
        self.findings = []

    def add(self, path, line, rule, text):
        self.findings.append((path, line, rule, text))


def rules(code, path="src/gui.rs"):
    app = Found()
    ca.check_code(app, [(path, code)])
    return [r for _, _, r, _ in app.findings]


class SharedPieces(unittest.TestCase):
    def finds(self, rule, code, path="src/gui.rs"):
        self.assertIn(rule, rules(code, path), code)

    def passes(self, rule, code, path="src/gui.rs"):
        self.assertNotIn(rule, rules(code, path), code)

    def test_every_rule_names_its_fix(self):
        for rule, _ in ca.SHARED:
            self.assertIn(rule, ca.FIX)
        for rule in ("own-settings", "crash", "tools", "keys", "keys-standard"):
            self.assertIn(rule, ca.FIX)

    def test_own_dialog(self):
        self.finds("own-dialog", 'egui::Modal::new(egui::Id::new("ask")).show(ctx, |ui| {});')
        self.passes("own-dialog", 'rivet_look::dialog::confirm(ctx, "delete", &q);')

    def test_own_search(self):
        self.finds("own-search", 'ui.add(egui::TextEdit::singleline(&mut q).hint_text("Search notes"));')
        self.finds("own-search", 'ui.add(egui::TextEdit::singleline(&mut q).hint_text("Filter this folder"));')
        self.passes("own-search", 'SearchBox::new(&mut q, "find", "Search notes").show(ui);')
        self.passes("own-search", 'ui.add(egui::TextEdit::singleline(&mut n).hint_text("New name"));')

    def test_own_drop(self):
        self.finds("own-drop", "let files = ctx.input(|i| i.raw.dropped_files.clone());")
        self.finds("own-drop", "let over = ctx.input(|i| !i.raw.hovered_files.is_empty());")
        self.passes("own-drop", 'let files = rivet_kit::wldrop::show(ctx, area, "Open", "");')

    def test_own_spinner(self):
        self.finds("own-spinner", "ui.spinner();")
        self.finds("own-spinner", "ui.add(egui::Spinner::new().size(14.0));")
        self.passes("own-spinner", "rivet_look::widgets::spinner(ui);")
        self.passes("own-spinner", "widgets::page_spinner(ui);")

    def test_own_settings_only_in_the_settings_file(self):
        line = "if let Some((k, v)) = line.split_once('=') {"
        self.finds("own-settings", line, "apps/rivet-demo/src/settings.rs")
        self.finds("own-settings", line, "apps/rivet-demo/src/store.rs")
        self.passes("own-settings", line, "apps/rivet-demo/src/ics.rs")
        self.passes("own-settings", "let s = rivet_xdg::settings::Settings::load(PROGRAM);", "apps/rivet-demo/src/settings.rs")

    def test_own_context_menu(self):
        self.finds("own-context-menu", "resp.context_menu(|ui| { ui.button(\"Copy\"); });")
        self.passes("own-context-menu", "rivet_menu::context(&resp, |m| self.row_menu(m));")

    def test_own_menu_style(self):
        self.finds("own-menu-style", "fn menu_style(ui: &mut egui::Ui) {")
        self.finds("own-menu-style", "fn comfy_menu(ui: &mut egui::Ui) {")
        self.finds("own-menu-style", "menus.draw_styled(ui, style);")
        self.passes("own-menu-style", "rivet_menu::menu_style(ui);")

    def test_own_accent_but_not_a_settings_default(self):
        choice = "let c = Choice { mode, accent: [0x35, 0x84, 0xe4], follow_desktop_colors: true, text_size: 0.0 };"
        self.finds("own-accent", choice)
        self.passes("own-accent", choice, "apps/rivet-demo/src/settings.rs")
        self.passes("own-accent", "let c = self.s.look.choice();")

    def test_own_on_color(self):
        self.finds("own-on-color", "let ink = StatusColors::on(fill);")
        self.finds("own-on-color", "let ink = rivet_look::ink::on(fill);")
        self.finds("own-on-color", "fn ink_on(c: Color32) -> Color32 {")
        self.passes("own-on-color", "let ink = rivet_look::theme::on(fill);")

    def test_own_glyphs(self):
        self.finds("own-glyphs", "enum Glyph { Play, Pause }")
        self.finds("own-glyphs", "fn tool_glyph(p: &egui::Painter, r: Rect) {")
        self.passes("own-glyphs", "glyphs::paint(p, r, Glyph::Play, ink);")
        self.passes("own-glyphs", "fn layout_glyph(l: Option<Layout>) -> Glyph {")
        self.passes("own-glyphs", "fn push_clip_glyph(&mut self, glyph_id: GlyphId) {")
        self.finds("own-glyphs", "fn dev_glyph(ui: &mut egui::Ui, kind: DevKind) {")

    def test_own_retro_box(self):
        self.finds("own-retro-box", "shadow: Shadow { offset: [4, 4], blur: 0, spread: 0, color: ink },")
        self.finds("own-retro-box", "fn retro_box(v: &Visuals) -> egui::Frame {")
        self.passes("own-retro-box", "let f = rivet_look::ink::framed(frame, &v);")

    def test_own_helper(self):
        self.finds("own-helper", "fn human_size(n: u64) -> String {")
        self.finds("own-helper", "fn tidy(file: &Path) -> String {")
        self.finds("own-helper", "fn tilde(p: &std::path::Path) -> String {")
        self.finds("own-helper", "fn fuzzy_score(name: &str, typed: &str) -> Option<i32> {")
        self.passes("own-helper", "fn tidy(panels: &mut [PanelCfg]) {")
        self.passes("own-helper", "let s = rivet_xdg::text::human_size(n);")

    def test_a_line_can_be_allowed(self):
        self.passes("own-spinner", "ui.spinner(); // check-app: allow (the shared spinner can't sit in a menu row)")

    def test_comments_are_left_out(self):
        self.passes("own-dialog", "// was an egui::Modal::new( before")


class Structure(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = self.tmp.name
        self.saved = ca.ROOT
        ca.ROOT = self.root

    def tearDown(self):
        ca.ROOT = self.saved
        self.tmp.cleanup()

    def app(self, name, main, gui=""):
        d = os.path.join(self.root, "apps", name)
        os.makedirs(os.path.join(d, "src"))
        os.makedirs(os.path.join(d, "data"))
        with open(os.path.join(d, "Cargo.toml"), "w") as f:
            f.write(f'[package]\nname = "{name}"\n\n[dependencies]\neframe = "0"\nrivet-kit = {{ path = "x" }}\n')
        with open(os.path.join(d, "src", "main.rs"), "w") as f:
            f.write(main)
        with open(os.path.join(d, "src", "gui.rs"), "w") as f:
            f.write(gui)
        return name

    def crash_findings(self, name):
        return [t for _, _, r, t in ca.check(name).findings if r == "crash"]

    def test_crash_reports_installed_and_shown(self):
        name = self.app("rivet-good", "fn main() { alloc::setup(); rivet_xdg::crash::install(CRASH); }", "rivet_look::crash::show_unseen(&ctx, &crate::CRASH);")
        self.assertEqual(self.crash_findings(name), [])

    def test_no_crash_reports(self):
        name = self.app("rivet-none", "fn main() { alloc::setup(); }")
        self.assertEqual(len(self.crash_findings(name)), 1)
        self.assertIn("never called", self.crash_findings(name)[0])

    def test_crash_reports_never_shown(self):
        name = self.app("rivet-unseen", "fn main() { alloc::setup(); rivet_xdg::crash::install(CRASH); }")
        self.assertIn("never shown", self.crash_findings(name)[0])

    def test_the_app_layer_does_the_start(self):
        main = 'fn main() -> ExitCode { rivet_app::App::new("rivet-layered", "Rivet Layered", &ICON, rivet_app::meta!(), make).tools(mcp::app).run() }'
        name = self.app("rivet-layered", main, "rivet_look::crash::show_unseen(&ctx, rivet_app::crash());")
        rules = {r for _, _, r, _ in ca.check(name).findings}
        self.assertFalse(rules & {"screenshot", "alloc", "crash"}, rules)
        self.assertIn("served without rivet-tools", self.tools_findings(name)[0])

    def test_the_app_layer_registers_the_words(self):
        main = 'fn main() -> ExitCode { rivet_app::App::with_args("rivet-worded", "Rivet Worded", &ICON, rivet_app::meta!(), parse)%s.run() }'
        for words, found in ((".words(&I18N)", 0), ("", 1)):
            name = self.app("rivet-worded" + ("" if found else "-well"), main % words)
            d = os.path.join(self.root, "apps", name)
            with open(os.path.join(d, "Cargo.toml"), "a") as f:
                f.write("\n[package.metadata.rivet]\ni18n = true\n")
            texts = [t for _, _, r, t in ca.check(name).findings if r == "i18n" and "register" in t]
            self.assertEqual(len(texts), found, texts)

    def tools_findings(self, name):
        return [t for _, _, r, t in ca.check(name).findings if r == "tools"]

    def test_tools_go_through_rivet_tools(self):
        serving = 'fn main() { alloc::setup(); match std::env::args().nth(1).as_deref() { Some("mcp") => return mcp::serve(), _ => {} } }'
        name = self.app("rivet-tooled", serving)
        self.assertIn("served without rivet-tools", self.tools_findings(name)[0])
        with open(os.path.join(self.root, "apps", name, "Cargo.toml"), "a") as f:
            f.write('rivet-tools = { path = "x" }\n\n[package.metadata.rivet]\nkind = "gui"\ntools = true\n')
        self.assertEqual(self.tools_findings(name), [])
        with open(os.path.join(self.root, "apps", name, "src", "gui.rs"), "w") as f:
            f.write('json!({ "protocolVersion": "2025-06-18" })')
        self.assertIn("handshake", self.tools_findings(name)[0])
        quiet = self.app("rivet-quiet", "fn main() { alloc::setup(); }")
        with open(os.path.join(self.root, "apps", quiet, "Cargo.toml"), "a") as f:
            f.write('\n[package.metadata.rivet]\nkind = "gui"\ntools = true\n')
        self.assertIn("no mcp command", self.tools_findings(quiet)[0])

    def keys_findings(self, name, keys_rs=None, meta=""):
        d = os.path.join(self.root, "apps", name)
        if keys_rs is not None:
            with open(os.path.join(d, "src", "keys.rs"), "w") as f:
                f.write(keys_rs)
        with open(os.path.join(d, "Cargo.toml"), "a") as f:
            f.write('\n[package.metadata.rivet]\nkind = "gui"\n' + meta)
        return [(r, t) for _, _, r, t in ca.check(name).findings if r.startswith("keys")]

    TESTED = "\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn every_key_does_one_thing() {\n        assert_eq!(rivet_look::keys::check(ALL), Vec::<String>::new());\n    }\n}\n"

    def test_keys_are_declared_and_tested(self):
        name = self.app("rivet-keyless", "fn main() { alloc::setup(); }")
        self.assertEqual(self.keys_findings(name), [("keys", "no src/keys.rs")])
        name = self.app("rivet-untested", "fn main() { alloc::setup(); }")
        self.assertEqual(self.keys_findings(name, "pub const ALL: &[Action] = &[];\n"), [("keys", "no test runs keys::check(ALL)")])
        name = self.app("rivet-keyed", "fn main() { alloc::setup(); }")
        self.assertEqual(self.keys_findings(name, "pub const ALL: &[Action] = &[];\n" + self.TESTED), [])

    def test_standard_keys_stay_unless_excepted(self):
        moved = 'pub const NEW_WINDOW: Action = standard::NEW_WINDOW.keys("Ctrl+N");\n' + self.TESTED
        name = self.app("rivet-moved", "fn main() { alloc::setup(); }")
        found = self.keys_findings(name, moved)
        self.assertEqual([r for r, _ in found], ["keys-standard"])
        self.assertIn("new_window", found[0][1])
        name = self.app("rivet-excepted", "fn main() { alloc::setup(); }")
        self.assertEqual(self.keys_findings(name, moved, 'keys-exceptions = ["new_window"]\n'), [])
        added = 'pub const ZOOM_IN: Action = standard::ZOOM_IN.keys("+, Ctrl++, Ctrl+=").browse();\npub const PREFERENCES: Action = standard::PREFERENCES.keys("Ctrl+, Ctrl+P");\n' + self.TESTED
        name = self.app("rivet-added", "fn main() { alloc::setup(); }")
        self.assertEqual(self.keys_findings(name, added), [])
        dropped = 'pub const SIDEBAR: Action = standard::SIDEBAR.keys("");\n' + self.TESTED
        name = self.app("rivet-dropped", "fn main() { alloc::setup(); }")
        self.assertEqual([r for r, _ in self.keys_findings(name, dropped)], ["keys-standard"])

    def test_key_lists_read_as_rivet_look_reads_them(self):
        self.assertEqual(ca.key_set("Ctrl+, Ctrl+P"), {"ctrl+,", "ctrl+p"})
        self.assertEqual(ca.key_set("+, =, Ctrl++"), {"+", "=", "ctrl++"})
        self.assertEqual(ca.key_set(""), set())

    def run_main(self, *args):
        saved = sys.argv
        sys.argv = ["check-app.py", *args]
        try:
            with redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO()):
                return ca.main()
        finally:
            sys.argv = saved

    def test_a_new_app_fails_and_a_listed_one_only_reports(self):
        self.app("rivet-newcomer", "fn main() { alloc::setup(); }", "ui.spinner();")
        self.assertEqual(self.run_main("newcomer"), 1)
        self.app("rivet-greeter", "fn main() { alloc::setup(); }", "ui.spinner();")
        self.assertIn("greeter", ca.REPORT_ONLY)
        self.assertEqual(self.run_main("greeter"), 0)
        self.assertEqual(self.run_main("greeter", "--strict"), 1)


class Translated(unittest.TestCase):
    """The i18n rule, for apps converted to rivet-i18n."""

    def findings(self, code, ftl="hello = Hello\n", main="fn main() { rivet_i18n::register(&I18N); }"):
        d = tempfile.mkdtemp()
        os.makedirs(os.path.join(d, "locales", "en"))
        os.makedirs(os.path.join(d, "src"))
        with open(os.path.join(d, "locales", "en", "rivet-demo.ftl"), "w") as f:
            f.write(ftl)
        with open(os.path.join(d, "src", "main.rs"), "w") as f:
            f.write(main)
        app = Found()
        app.dir, app.program = d, "rivet-demo"
        ca.check_i18n(app, [(os.path.join(d, "src", "gui.rs"), code)])
        return [t for _, _, r, t in app.findings if r in ("i18n", "copy")]

    def test_words_in_the_code_are_found(self):
        self.assertTrue(self.findings('ui.label("Hello");'))
        self.assertTrue(self.findings('ui.button(format!("Open {name}"));'))
        self.assertTrue(self.findings('resp.on_hover_text("Close");'))
        self.assertTrue(self.findings('x.accessible_name("Folder");'))

    def test_words_from_the_catalog_pass(self):
        self.assertEqual(self.findings('ui.label(t!("hello"));'), [])
        self.assertEqual(self.findings('ui.label("…");'), [])
        self.assertEqual(self.findings('ui.label("{n}");'), [])
        self.assertEqual(self.findings('ui.label("PDF"); // check-app: allow'), [])
        self.assertEqual(self.findings('if ui.button("Esc").clicked() {\n    // check-app: allow (a key name)\n    x();\n}'), [])
        self.assertTrue(self.findings('ui.label("Open");\n// check-app: allow (a key name)'))
        self.assertEqual(self.findings('const A: Action = Action::new("hello", "Hello", "File", "");', ftl="action-hello = Hello\n"), [])
        self.assertTrue(self.findings('const B: Action = Action::new("other", "Other", "File", "");'))

    def test_a_missing_message_and_english_ways_are_found(self):
        self.assertTrue(self.findings('ui.label(t!("goodbye"));'))
        self.assertTrue(self.findings("let s = human_size(n);"))
        self.assertTrue(self.findings('let d = t.format("%-d %b %Y");'))
        self.assertTrue(self.findings('ui.label(t!("hello"));', main="fn main() {}"))
        self.assertTrue(self.findings('ui.label(t!("hello"));', ftl="hello = Just do it!\n"))


if __name__ == "__main__":
    unittest.main(verbosity=1)
