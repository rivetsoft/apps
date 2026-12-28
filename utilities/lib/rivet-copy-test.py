#!/usr/bin/env python3
"""Tests for rivet copy: each rule finds what it's for, the words on main pass, and every place
the source is written to is found. Run: python3 utilities/lib/rivet-copy-test.py"""
import os
import re
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import rivet_copy as rc  # noqa: E402

SRC = rc.Source()
RULES = SRC.rules
FORMS = rc.product_forms(SRC)


def rules(text, owner="files"):
    return [r for r, _ in rc.word_findings(RULES, owner, text, FORMS)]


class Words(unittest.TestCase):
    def test_built_with_is_never_the_lead(self):
        for lead in ("A file manager with no GTK or Qt", "A whole Linux desktop in Rust and egui", "A calendar, built on Rivet's core", "Written in Rust", "Built with Smithay"):
            self.assertIn("built-with", rules(lead), lead)
        self.assertNotIn("built-with", rules("The file manager your friends will want."))

    def test_british_spelling(self):
        for text in ("in your desktop's colours", "a grey panel", "centre the window", "its behaviour", "organise your notes"):
            self.assertIn("british", rules(text), text)
        for text in ("in your desktop's colors", "a gray panel", "the window's center", "organize your notes"):
            self.assertNotIn("british", rules(text), text)

    def test_a_product_name_is_not_a_common_word(self):
        self.assertIn("name", rules("A riveting read.", "reader"))
        self.assertIn("name", rules("Not by a long shot.", "files"))
        self.assertIn("name", rules("A quick recap of your day.", "calendar"))
        self.assertIn("name", rules("Snip a snippet.", "edit"))
        self.assertIn("name", rules("Held together with rivets.", "home"))
        self.assertIn("name", rules("Take a peek.", "notes"))

    def test_the_product_itself_is_fine(self):
        self.assertNotIn("name", rules("Fetch them deets.", "fetch"))
        self.assertNotIn("name", rules("Rivet Mail and Rivet Calendar suggest addresses.", "contacts"))
        self.assertNotIn("name", rules("Open it in Rivet Long Shot or Riveting.", "files"))
        self.assertNotIn("name", rules("Your packages, shell and kernel.", "fetch"))

    def test_lengths_and_form(self):
        long = {"headline": "x" * (RULES["headline-max"] + 1) + ".", "line": "A line.", "short": "A short"}
        self.assertIn("length", [r for r, _ in rc.copy_findings(RULES, "files", "test", long, FORMS)])
        dotted = {"headline": "Fine.", "line": "A line.", "short": "A short."}
        self.assertIn("form", [r for r, _ in rc.copy_findings(RULES, "files", "test", dotted, FORMS)])
        self.assertIn("form", [r for r, _ in rc.copy_findings(RULES, "files", "test", {"headline": "Fine."}, FORMS)])


class Writing(unittest.TestCase):
    def test_help_banner_keeps_proper_words(self):
        self.assertEqual(rc.lower_first("Markdown notes in plain folders"), "Markdown notes in plain folders")
        self.assertEqual(rc.lower_first("Read PDFs"), "read PDFs")
        self.assertEqual(rc.lower_first("A code editor"), "a code editor")

    def test_fluent_help_banners_are_found(self):
        def banner(text):
            m = re.search(rc.FLUENT_BANNER, text, re.M)
            return m.group(1) if m else None

        self.assertEqual(banner("help-title = Rivet Color: pick colors\n"), "pick colors")
        self.assertEqual(banner("help =\n    rivet-ftp: copy files\n\n    Usage:\n"), "copy files")
        self.assertEqual(banner("cli-help-about = Rivet Shell: a panel\n"), "a panel")
        self.assertEqual(banner("cli-help = Rivet Files { $version }: the file manager\n"), "the file manager")
        self.assertIsNone(banner("help-usage = Usage: rivet-color [OPTIONS]\n"))
        catalogs = {os.path.relpath(p.path, rc.ROOT) for p in rc.places(SRC) if p.what == "--help banner" and p.path.endswith(".ftl")}
        for app in ("rivet-fetch", "rivet-files", "rivet-ftp", "rivet-notes", "rivet-shell", "rivet-terminal"):
            self.assertTrue(any(c.startswith(f"apps/{app}/locales/en/") for c in catalogs), app)

    def test_pkgdesc_quotes(self):
        self.assertEqual(rc.sh_quote("Clip and mark up screenshots"), "'Clip and mark up screenshots'")
        self.assertEqual(rc.sh_quote("In your desktop's colors"), '"In your desktop\'s colors"')
        self.assertEqual(rc.sh_quote('Say "$HOME"'), "'Say \"$HOME\"'")

    def test_package_desc_says_who_its_from_when_it_fits(self):
        rules = {"package-suffix": ", from Rivetsoft", "short-max": 40}
        self.assertEqual(rc.package_desc(rules, "Open archives"), "Open archives, from Rivetsoft")
        self.assertEqual(rc.package_desc(rules, "Install Rivetsoft's apps"), "Install Rivetsoft's apps")
        self.assertEqual(rc.package_desc(rules, "Play videos and music from files"), "Play videos and music from files")

    def test_table_cell_skips_a_short_that_is_the_headline(self):
        self.assertEqual(rc.table_cell({"headline": "The file manager your friends will want.", "short": "The file manager your friends will want"}), "**The file manager your friends will want.**")
        self.assertEqual(rc.table_cell({"headline": "A dope code editor.", "short": "A code editor"}), "**A dope code editor.** A code editor.")


class Main(unittest.TestCase):
    def test_every_app_has_words_and_main_is_clean(self):
        findings = [f for f in rc.check() if not f[4]]
        self.assertEqual(findings, [], "\n".join(f"{p}:{n}: {r}: {t}" for p, n, r, t, _ in findings))

    def test_every_summary_field_is_found(self):
        whats = {p.what for p in rc.places(SRC)}
        for what in ("Cargo description", ".desktop Comment", "AppStream summary", "pkgdesc", "--help banner", "README lead", "export"):
            self.assertIn(what, whats)
        self.assertTrue(any(w.endswith("catalog line") for w in whats))
        self.assertTrue(any(w.endswith("'s row") for w in whats))


if __name__ == "__main__":
    unittest.main()
