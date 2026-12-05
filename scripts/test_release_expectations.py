#!/usr/bin/env python3
"""release-expectations.py writes the beacon expectations, or refuses.

Run: python3 -I scripts/test_release_expectations.py (CI's `rust` job and
`make lint` do). Standard library only; Python 3.11 or later.
"""

import json
import pathlib
import shutil
import subprocess
import sys
import tempfile
import tomllib
import unittest

SCRIPT = pathlib.Path(__file__).resolve().parent / "release-expectations.py"
SHA = "sha256:" + "ab" * 32
OTHER = "sha256:" + "cd" * 32
WHEN = "2026-12-06T10:00:00Z"


class ReleaseExpectations(unittest.TestCase):
    def setUp(self):
        self.dir = pathlib.Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.dir)

    def put(self, name, obj):
        p = self.dir / name
        p.write_text(json.dumps(obj))
        return str(p)

    def doctor(self, sha=SHA, name="doctor.json"):
        return self.put(name, {"findings": [{"line": "beacons: rules_sha", "detail": sha}]})

    def rules(self, ids, name):
        return self.put(name, [{"id": i} for i in ids])

    def run_script(self, *args):
        return subprocess.run([sys.executable, "-I", str(SCRIPT), *args],
                              capture_output=True, text=True)

    def write(self, now, prev, doctor=None):
        out = str(self.dir / "beacon-expectations.toml")
        r = self.run_script("write", "6.24.0", doctor or self.doctor(),
                            self.rules(now, "n.json"), self.rules(prev, "p.json"), WHEN, out)
        return r, out

    def test_one_entry_per_added_rule(self):
        r, out = self.write(["a", "b", "c"], ["a"])
        self.assertEqual(r.returncode, 0, r.stderr)
        d = tomllib.loads(pathlib.Path(out).read_text())
        self.assertEqual(d["rules_sha"], SHA)
        self.assertEqual([e["rule"] for e in d["expect"]], ["b", "c"])
        for e in d["expect"]:
            self.assertEqual((e["version"], e["rules_sha"]), ("6.24.0", SHA))
            self.assertEqual((e["min_sessions"], e["within_days"]), (1, 14))

    def test_no_added_rule_reads_as_empty(self):
        r, out = self.write(["a"], ["a", "gone"])
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertEqual(tomllib.loads(pathlib.Path(out).read_text())["expect"], [])

    def test_doctor_without_sha_refuses(self):
        bad = self.put("bad.json", {"findings": []})
        r, out = self.write(["a"], [], doctor=bad)
        self.assertEqual(r.returncode, 2)
        self.assertFalse(pathlib.Path(out).exists())

    def test_check_passes_and_fails(self):
        _, out = self.write(["a"], ["z"])
        ok = self.run_script("check", out, self.doctor())
        self.assertEqual(ok.returncode, 0, ok.stderr)
        bad = self.run_script("check", out, self.doctor(OTHER, "d2.json"))
        self.assertEqual(bad.returncode, 1)
        self.assertIn("doctor says", bad.stderr)

    def test_check_catches_an_entry_that_differs(self):
        _, out = self.write(["a"], ["z"])
        p = pathlib.Path(out)
        text = p.read_text()
        head, tail = text.split("[[expect]]")
        p.write_text(head + "[[expect]]" + tail.replace(SHA, OTHER))
        self.assertEqual(self.run_script("check", out, self.doctor()).returncode, 1)

    def test_doctor_not_an_object_refuses(self):
        r, _ = self.write(["a"], ["z"], doctor=self.put("arr.json", []))
        self.assertEqual(r.returncode, 2)

    def test_usage(self):
        self.assertEqual(self.run_script().returncode, 2)


if __name__ == "__main__":
    unittest.main()
