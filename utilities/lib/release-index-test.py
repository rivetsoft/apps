#!/usr/bin/env python3
"""Tests for the index of releases Rivet Manager and rivet-tui read: what goes in it.
Run: python3 utilities/lib/release-index-test.py"""
import datetime
import json
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import release_index as ri  # noqa: E402

NOW = datetime.datetime(2026, 12, 26, 7, 0, 0, tzinfo=datetime.timezone.utc)


def asset(tag, name, size=10):
    return {"id": 1, "name": name, "size": size, "browser_download_url": f"{ri.DOWNLOADS}{tag}/{name}", "download_count": 3}


def release(tag, names=("a.tar.gz", "a.tar.gz.sha256"), pre=False, draft=False):
    return {
        "id": 1, "tag_name": tag, "name": f"Rivet Notes {tag}", "prerelease": pre, "draft": draft, "body": "Long notes.",
        "published_at": "2026-12-01T00:00:00Z", "html_url": f"https://github.com/rivetsoft/apps/releases/tag/{tag}",
        "author": {"login": "someone"}, "assets": [asset(tag, n) for n in names],
    }


class Index(unittest.TestCase):
    def test_a_release_keeps_what_the_apps_read(self):
        doc = ri.index([release("rivet-notes-v0.7.1", pre=True)], NOW, "abc")
        self.assertEqual((doc["index"], doc["generated"], doc["commit"]), (ri.FORMAT, "2026-12-26T07:00:00Z", "abc"))
        (r,) = doc["releases"]
        self.assertEqual(sorted(r), ["assets", "html_url", "name", "prerelease", "published_at", "tag_name"])
        self.assertEqual((r["tag_name"], r["prerelease"]), ("rivet-notes-v0.7.1", True))
        self.assertEqual(r["assets"][0], {"name": "a.tar.gz", "browser_download_url": f"{ri.DOWNLOADS}rivet-notes-v0.7.1/a.tar.gz", "size": 10})

    def test_only_releases_with_downloads_are_listed_in_githubs_order(self):
        releases = [
            release("rivet-notes-edge", pre=True),
            release("rivet-notes-v0.7.1"),
            release("rivet-notes-v0.8.0", draft=True),
            release("rivet-notes-v0.1.0", names=()),
            release("catalog", names=("catalog.json", "releases.json")),
            release("arch"),
            release("obs", names=("softcore.tar",)),
            release("v0.15.0"),
        ]
        tags = [r["tag_name"] for r in ri.index(releases, NOW)["releases"]]
        self.assertEqual(tags, ["rivet-notes-edge", "rivet-notes-v0.7.1", "v0.15.0"])

    def test_a_download_from_somewhere_else_is_left_out(self):
        r = release("rivet-notes-v0.7.1")
        r["assets"].append({"name": "b.tar.gz", "size": 1, "browser_download_url": "https://example.com/b.tar.gz"})
        r["assets"].append({"name": "c.tar.gz", "size": 1})
        self.assertEqual([a["name"] for a in ri.index([r], NOW)["releases"][0]["assets"]], ["a.tar.gz", "a.tar.gz.sha256"])

    def test_no_releases_writes_nothing(self):
        with self.assertRaises(RuntimeError):
            ri.index([release("rivet-notes-v0.1.0", names=()), release("catalog")], NOW)

    def test_the_same_releases_are_not_published_again(self):
        doc = ri.index([release("rivet-notes-v0.7.1")], NOW)
        later = ri.index([release("rivet-notes-v0.7.1")], NOW + datetime.timedelta(hours=1), "def")
        self.assertNotEqual(ri.text(doc), ri.text(later))
        self.assertTrue(ri.same(later, ri.text(doc), NOW + datetime.timedelta(hours=1)))
        # A day on, it's made again though nothing changed: the apps pass over an old one.
        self.assertFalse(ri.same(later, ri.text(doc), NOW + datetime.timedelta(hours=24)))
        # An edge build replaced in its release is a change, though the tags are the same.
        edge = [release("rivet-notes-edge", names=("rivet-notes-0.7.1-edge.20261225.g1111111-x86_64-linux.tar.gz",))]
        tonight = [release("rivet-notes-edge", names=("rivet-notes-0.7.1-edge.20261226.g2222222-x86_64-linux.tar.gz",))]
        self.assertFalse(ri.same(ri.index(tonight, NOW), ri.text(ri.index(edge, NOW)), NOW))
        newer = dict(doc, index=ri.FORMAT + 1)
        for broken in ("", "[]", "{", json.dumps(newer), json.dumps(dict(doc, generated="yesterday")), json.dumps({"releases": doc["releases"]})):
            self.assertFalse(ri.same(doc, broken, NOW), broken[:40])

    def test_it_is_one_line_of_json(self):
        body = ri.text(ri.index([release("rivet-notes-v0.7.1")], NOW))
        self.assertTrue(body.endswith("}\n") and body.count("\n") == 1)
        self.assertEqual(json.loads(body)["releases"][0]["tag_name"], "rivet-notes-v0.7.1")


if __name__ == "__main__":
    unittest.main()
