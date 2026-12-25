#!/usr/bin/env python3
"""Tests for pruning and yanking releases: which releases are picked, and what's written.
Run: python3 utilities/lib/release-cleanup-test.py"""
import datetime
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import release_cleanup as rc  # noqa: E402

NOW = datetime.datetime(2027, 8, 31, 12, tzinfo=datetime.timezone.utc)
NOTES = {"notes": {"title": "Rivet Notes", "prefix": "rivet-notes-v"}}
OLD = "2026-12-01T00:00:00Z"


def release(tag, published=OLD, pre=False, draft=False, assets=("a.tar.gz", "a.tar.gz.sha256"), body="Notes."):
    return {
        "tag_name": tag, "published_at": published, "prerelease": pre, "draft": draft, "body": body,
        "html_url": f"https://example.com/{tag}", "assets": [{"id": 1, "name": n, "size": 1} for n in assets],
    }


def notes(versions, **kw):
    return [release(f"rivet-notes-v0.{v}.0", **kw) for v in versions]


def doomed(releases, known=NOTES, referenced=frozenset()):
    return [r["tag_name"] for _, r, _ in rc.plan(releases, known, set(referenced), NOW)]


class Selection(unittest.TestCase):
    def test_old_and_past_the_newest_six(self):
        self.assertEqual(doomed(notes(range(1, 9))), ["rivet-notes-v0.2.0", "rivet-notes-v0.1.0"])

    def test_the_newest_six_stay_however_old(self):
        self.assertEqual(doomed(notes(range(1, 7))), [])

    def test_young_releases_stay_however_many(self):
        self.assertEqual(doomed(notes(range(1, 20), published="2027-03-01T00:00:00Z")), [])

    def test_six_months_is_by_the_calendar(self):
        # Six months before 31 August is 28 February, the month being shorter.
        newer = notes(range(2, 8))
        self.assertEqual(doomed(newer + notes([1], published="2027-02-28T12:00:00Z")), [])
        self.assertEqual(doomed(newer + notes([1], published="2027-02-28T11:59:59Z")), ["rivet-notes-v0.1.0"])

    def test_versions_order_as_numbers(self):
        self.assertEqual(doomed(notes([2, 9, 10, 11, 12, 13, 14])), ["rivet-notes-v0.2.0"])

    def test_the_stable_release_and_the_one_before_stay_under_many_prereleases(self):
        releases = notes([1, 2, 3]) + notes(range(4, 11), pre=True)
        self.assertEqual(doomed(releases), ["rivet-notes-v0.4.0", "rivet-notes-v0.1.0"])

    def test_a_pulled_release_is_not_the_rollback(self):
        releases = notes([1, 2]) + notes([3], body=rc.yanked_line("0.4.0", "u")) + notes(range(4, 11), pre=True)
        self.assertEqual(doomed(releases), ["rivet-notes-v0.4.0", "rivet-notes-v0.3.0"])

    def test_what_isnt_an_apps_release_is_never_touched(self):
        others = [release(t) for t in ("catalog", "arch", "rivet-notes-edge", "rivet-welcome-v0.1.0", "something-v1.0.0")]
        known = {**NOTES, "manager": {"title": "Rivet Manager", "prefix": "rivet-manager-v"}, "files": {"title": "Rivet Files", "prefix": "v"}}
        welcome = [release(f"rivet-welcome-v0.{v}.0") for v in range(1, 10)]
        self.assertEqual(doomed(others + welcome, known), [])

    def test_drafts_and_empty_releases_are_passed_over(self):
        releases = notes(range(2, 8)) + notes([1], assets=()) + notes([20], draft=True)
        self.assertEqual(doomed(releases), [])

    def test_referenced_tags_stay(self):
        self.assertEqual(doomed(notes(range(1, 9)), referenced={"rivet-notes-v0.1.0"}), ["rivet-notes-v0.2.0"])

    def test_the_recipes_in_the_repository_are_read(self):
        tags = rc.referenced_tags()
        self.assertTrue(any(t.startswith("rivet-notes-v") for t in tags), tags)
        files = (rc.ROOT / "apps/rivet-files/packaging/aur/rivet-files-bin/PKGBUILD").read_text()
        self.assertIn("v" + files.split("pkgver=")[1].split()[0], tags)

    def test_every_app_has_a_prefix(self):
        known = rc.apps()
        self.assertEqual(known["files"]["prefix"], "v")
        self.assertEqual(known["manager"]["prefix"], "rivet-manager-v")


class Writing(unittest.TestCase):
    def test_the_pruned_line_goes_on_once(self):
        once = rc.with_pruned_line("Notes.\n", "Rivet Notes", "u")
        self.assertEqual(once, "Notes.\n\n" + rc.pruned_line("Rivet Notes", "u"))
        self.assertEqual(rc.with_pruned_line(once, "Rivet Notes", "other"), once)

    def test_the_yanked_line_goes_on_top_and_is_replaced(self):
        once = rc.with_yanked_line("Notes.", "0.3.0", "u")
        self.assertEqual(once, rc.yanked_line("0.3.0", "u") + "\n\nNotes.")
        self.assertEqual(rc.with_yanked_line(once, "0.4.0", "v"), rc.yanked_line("0.4.0", "v") + "\n\nNotes.")

    def test_the_manifest_gets_the_version(self):
        manifest = '[package.metadata.rivet.release]\nchannel = "stable"\n\n[package.metadata.rivet.copy]\nshort = "x"\n'
        one = rc.with_yanked_version(manifest, "0.1.0")
        self.assertIn('[package.metadata.rivet.release]\nyanked = ["0.1.0"]\nchannel', one)
        two = rc.with_yanked_version(one, "0.2.0")
        self.assertIn('yanked = ["0.1.0", "0.2.0"]\n', two)
        self.assertEqual(rc.with_yanked_version(two, "0.2.0"), two)

    def test_the_fix_is_a_later_release(self):
        mine = rc.family(notes([1, 2, 3]), "rivet-notes-v")
        self.assertEqual(rc.pick_fix(mine, "0.1.0", None)["tag_name"], "rivet-notes-v0.3.0")
        self.assertEqual(rc.pick_fix(mine, "0.1.0", "0.2.0")["tag_name"], "rivet-notes-v0.2.0")
        for version, wanted in (("0.3.0", None), ("0.2.0", "0.1.0"), ("0.1.0", "0.9.0")):
            with self.assertRaises(RuntimeError):
                rc.pick_fix(mine, version, wanted)


if __name__ == "__main__":
    unittest.main()
