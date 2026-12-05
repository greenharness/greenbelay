#!/usr/bin/env python3
"""Write, or check, the release's beacon-expectations.toml (blue-factory t50).

A release declares which beacons it expects, so a central query can tell
"not installed" from "loaded, never fired" (blue-factory tools/beacon_expect.py
reads this file). It sits beside greenharness.toml in the release assets and
names no machine and no path.

    release-expectations.py write <version> <doctor.json> <rules.json> \
        <previous-rules.json> <released> <out>
    release-expectations.py check <expectations.toml> <doctor.json>

write: `rules_sha` comes from `greenbelay doctor --json` (the finding whose
line is "beacons: rules_sha"); there is one [[expect]] per rule id that
<rules.json> (`greenbelay rules --json`) lists and <previous-rules.json> (the
previous release's) does not. <released> is an ISO-8601 UTC time.

check: exits 1 when the file's rules_sha, top level or in any entry, differs
from doctor's, or doctor reports none.

Standard library only; Python 3.11 or later. Exit 2 is a usage or input error.
"""

import json
import re
import sys
from typing import NoReturn
import tomllib

SHA = re.compile(r"sha256:[0-9a-f]{64}\Z")
LINE = "beacons: rules_sha"
MIN_SESSIONS = 1
WITHIN_DAYS = 14


def die(msg: str, code: int = 2) -> NoReturn:
    print(f"release-expectations: {msg}", file=sys.stderr)
    sys.exit(code)


def load_json(path: str):
    try:
        with open(path, encoding="utf-8") as f:
            return json.load(f)
    except (OSError, ValueError) as e:
        die(f"{path}: {e}")


def doctor_sha(path: str) -> str:
    doc = load_json(path)
    if not isinstance(doc, dict):
        die(f"{path}: not a JSON object")
    found = [f.get("detail") for f in doc.get("findings", []) if f.get("line") == LINE]
    if len(found) != 1 or not isinstance(found[0], str) or not SHA.match(found[0]):
        die(f"{path}: no single well-formed '{LINE}' finding (got {found!r})")
    return found[0]


def rule_ids(path: str) -> list[str]:
    rules = load_json(path)
    if not isinstance(rules, list) or not rules:
        die(f"{path}: not a non-empty list of rules")
    try:
        ids = [r["id"] for r in rules]
    except (TypeError, KeyError):
        die(f"{path}: an entry has no id")
    if len(set(ids)) != len(ids):
        die(f"{path}: duplicate rule ids")
    return ids


def toml_str(s: str) -> str:
    return json.dumps(s)  # a JSON string is a valid TOML basic string


def render(version: str, sha: str, added: list[str], released: str) -> str:
    out = [
        "# The beacons this release expects (blue-factory t50). Shipped beside",
        "# the manifest; it names no machine and no path.",
        'tool = "greenbelay"',
        f"released = {toml_str(released)}",
        f"rules_sha = {toml_str(sha)}",
        "",
    ]
    if not added:
        out.append("expect = []  # this release adds no rule")
    for rule in added:
        out += [
            "[[expect]]",
            f"version = {toml_str(version)}",
            f"rules_sha = {toml_str(sha)}",
            f"rule = {toml_str(rule)}",
            f"min_sessions = {MIN_SESSIONS}",
            f"within_days = {WITHIN_DAYS}",
            "",
        ]
    return "\n".join(out) + "\n"


def write(version, doctor, rules, previous, released, out):
    if not re.fullmatch(r"\d+\.\d+\.\d+", version):
        die(f"version {version!r} is not X.Y.Z")
    if not re.fullmatch(r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ", released):
        die(f"released {released!r} is not YYYY-MM-DDTHH:MM:SSZ")
    sha = doctor_sha(doctor)
    prev = set(rule_ids(previous))
    added = [r for r in rule_ids(rules) if r not in prev]
    text = render(version, sha, added, released)
    got = tomllib.loads(text)  # must read back with the values written
    if got["rules_sha"] != sha or [e["rule"] for e in got["expect"]] != added:
        die("the file does not read back with the values written", 1)
    with open(out, "w", encoding="utf-8") as f:
        f.write(text)
    print(f"{out}: rules_sha {sha}, {len(added)} new rule(s): {', '.join(added) or '-'}")


def check(path, doctor):
    try:
        with open(path, "rb") as f:
            decl = tomllib.load(f)
    except (OSError, tomllib.TOMLDecodeError) as e:
        die(f"{path}: {e}")
    want = doctor_sha(doctor)
    shas = [decl.get("rules_sha")] + [e.get("rules_sha") for e in decl.get("expect", [])]
    bad = [s for s in shas if s != want]
    if bad:
        die(f"{path} has rules_sha {bad[0]!r}, doctor says {want!r}", 1)
    print(f"{path}: rules_sha matches doctor ({want})")


def main(argv):
    if len(argv) == 7 and argv[0] == "write":
        write(*argv[1:])
    elif len(argv) == 3 and argv[0] == "check":
        check(*argv[1:])
    else:
        die(__doc__.split("\n\n")[1].strip())


if __name__ == "__main__":
    main(sys.argv[1:])
