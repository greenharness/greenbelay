#!/usr/bin/env python3
"""Build the fix-backtest fixture from a calls.jsonl capture.

Each Bash command on which pipe-to-tail, glob-in-flag-value or
equals-separator could fire is reduced to its structure: every run of letters
and digits that is not a known program, subcommand, flag name or plain number
becomes a placeholder (`w1`, `w2`, ... consistent within one command), and all
punctuation, quoting, operators and whitespace are kept byte for byte. A
command is kept only when `greenbelay check` fires the same of the three rules
on the sanitized form as on the original.

usage: scripts/fix-backtest-fixture.py <calls.jsonl> crates/greenbelay-guard/tests/fixtures/fix-backtest.jsonl [per-rule cap]
"""
import concurrent.futures
import json
import re
import subprocess
import sys

RULES = ("pipe-to-tail", "glob-in-flag-value", "equals-separator")

KEEP = set(
    """
    git push commit tag kubectl apply delete replace helm install upgrade npm publish
    amont greengate land tail head grep rg egrep fgrep tee less jq wc sort uniq cut tr
    set pipefail setopt echo printf cat ls cd find xargs sed awk test true false
    cargo make pnpm yarn node python python3 uv go gh curl bash zsh sh env timeout
    status log diff show fetch pull rebase merge checkout switch branch stash worktree
    add rm mv cp mkdir touch read run exec export unset source eval
    origin main HEAD dev
    """.split()
)

WORD = re.compile(r"[A-Za-z0-9_]+")
# Every number of four digits or fewer is kept, so a dotted quad would survive
# octet by octet: each becomes the documentation address 192.0.2.1 first.
IPV4 = re.compile(r"\b\d{1,3}(?:\.\d{1,3}){3}\b")


def sanitize(command: str) -> str:
    command = IPV4.sub("192.0.2.1", command)
    mapping: dict[str, str] = {}
    out = []
    last = 0
    for word in WORD.finditer(command):
        out.append(command[last : word.start()])
        token = word.group(0)
        before = command[: word.start()]
        is_flag = bool(re.search(r"(^|[\s=])--?$", before))
        if token in KEEP or is_flag or (token.isdigit() and len(token) <= 4):
            out.append(token)
        else:
            if token not in mapping:
                mapping[token] = f"w{len(mapping) + 1}"
            out.append(mapping[token])
        last = word.end()
    out.append(command[last:])
    return "".join(out)


def fired(command: str) -> frozenset:
    try:
        checked = subprocess.run(
            ["greenbelay", "check", "--dialect", "zsh", command],
            capture_output=True,
            text=True,
            timeout=30,
            cwd="/tmp",
        )
    except subprocess.TimeoutExpired:
        return frozenset({"timeout"})
    ids = set()
    for line in checked.stdout.splitlines():
        head = line.split(" [", 1)[0]
        if head in RULES:
            ids.add(head)
    return frozenset(ids)


PIPE = re.compile(r"\|\s*(tail|head|grep)\b")
MUTATING = re.compile(
    r"\b(git\s+(push|commit|tag)|kubectl\s+(apply|delete|replace)|helm\s+(install|upgrade)"
    r"|npm\s+publish|(amont|greengate)\s+land)\b"
)
GLOB = re.compile(r"=[^\s'\"]*[*?\[{]")
EQUALS = re.compile(r"(^|[\s;|&(])=|==")


def candidate(command: str) -> bool:
    return bool(
        (PIPE.search(command) and MUTATING.search(command))
        or GLOB.search(command)
        or EQUALS.search(command)
    )


def main() -> None:
    src, dst = sys.argv[1], sys.argv[2]
    cap = int(sys.argv[3]) if len(sys.argv) > 3 else 150
    commands = set()
    with open(src) as f:
        for line in f:
            for call in json.loads(line).get("calls", []):
                if call.get("t") == "Bash" and candidate(call.get("c", "")):
                    commands.add(call["c"])
    commands = sorted(c for c in commands if len(c) <= 2000)
    pairs = [(c, sanitize(c)) for c in commands]
    with concurrent.futures.ThreadPoolExecutor(8) as pool:
        before = list(pool.map(fired, [c for c, _ in pairs]))
        after = list(pool.map(fired, [s for _, s in pairs]))
    kept: dict[str, frozenset] = {}
    dropped = 0
    for (_, sanitized), fired_before, fired_after in zip(pairs, before, after):
        if not fired_before:
            continue
        if fired_after != fired_before:
            dropped += 1
            continue
        kept.setdefault(sanitized, fired_after)
    per_rule = {r: 0 for r in RULES}
    out = []
    for sanitized, ids in sorted(kept.items()):
        if all(per_rule[r] >= cap for r in ids):
            continue
        for r in ids:
            per_rule[r] += 1
        out.append(sanitized)
    with open(dst, "w") as f:
        for sanitized in out:
            f.write(json.dumps(sanitized) + "\n")
    print(
        f"candidates {len(commands)}, fired {sum(1 for b in before if b)}, "
        f"sanitized form fired differently {dropped}, kept {len(out)}, per rule {per_rule}",
        file=sys.stderr,
    )


if __name__ == "__main__":
    main()
