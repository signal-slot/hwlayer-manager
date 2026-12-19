#!/usr/bin/env python3
"""Summarise a panthor producer board run (probe, fences, implicit-sync logs).

    panthor-run-summary.py [--probe LOG] [--fences LOG] [--implicit LOG]

Prints a markdown table and one final `PANTHOR_RUN_VERDICT PASS|FAIL|BLOCKED
<reason>` line. Exit: 0 PASS, 1 FAIL, 3 BLOCKED, 2 usage / unreadable input.
Portability evidence only; claims nothing about M1..M3. See
panthor-run-summary-README.md.
"""
import sys

CHECKS = ("hold", "gpu-release", "cpu-release", "destroy-status", "timeout-hold")
# (scenario name in the harness, label)
SCENARIOS = (("fence-hold", "F1"), ("fence-signal", "F2"), ("fence-error", "F3a"),
             ("fence-badfd", "F3b"), ("fence-timeout", "F4"),
             ("implicit-hold", "implicit-hold"),
             ("implicit-override", "implicit-override"))
# Profile: the v3d wrapper (v3d-run-summary.py) overrides these module globals.
SOURCE = "panthor"
PROBE_TAG = "PANTHOR-PROBE"
PROG = "panthor-run-summary.py"
VERDICT_TAG = "PANTHOR_RUN_VERDICT"
WORDS = ("PASS", "FAIL", "BLOCKED")
NO_OUTPUT = "no connected output"


def read(path):
    with open(path, encoding="utf-8", errors="replace") as f:
        return f.read()


def parse(texts):
    probe, verdicts, source = {}, {}, None
    maps = {}  # mapping word -> {check: (word, details)}, only for tagged lines
    others = []
    no_output = []
    for text in texts:
        for raw in text.splitlines():
            line = raw.strip()
            if NO_OUTPUT in line:
                no_output.append(line)
            parts = line.split(None, 3)
            if not parts:
                continue
            if parts[0] == PROBE_TAG and len(parts) >= 3 and parts[2] in WORDS:
                entry = (parts[2], parts[3] if len(parts) > 3 else "")
                probe[parts[1]] = entry
                for tok in entry[1].split():
                    if tok.startswith("mapping=") and len(tok) > 8:
                        maps.setdefault(tok[8:], {})[parts[1]] = entry
            elif parts[0] == "VERDICT" and len(parts) >= 3 and parts[2] in WORDS:
                verdicts[parts[1]] = (parts[2], parts[3] if len(parts) > 3 else "")
            elif parts[0] == "FENCE-SOURCE" and len(parts) >= 2:
                source = parts[1]
                if source != SOURCE:
                    others.append(source)
    return probe, verdicts, others[0] if others else source, no_output, maps


def is_hold_limit(text):
    t = text.lower()
    return "limit" in t and "hold" in t


def judge(probe, verdicts, source, no_output):
    blocked, bad, soft = [], [], []
    if source is not None and source != SOURCE:
        blocked.append(f"fence source was {source}, not {SOURCE}")
    for c in CHECKS:
        if c in probe and probe[c][0] == "BLOCKED":
            blocked.append(f"probe {c} BLOCKED {probe[c][1]}".strip())
    if no_output:
        blocked.append(NO_OUTPUT + " (harness prints FAIL, counted as BLOCKED)")
    for name, label in SCENARIOS:
        v = verdicts.get(name)
        if v and v[0] == "BLOCKED" and NO_OUTPUT not in v[1]:
            (blocked if is_hold_limit(v[1]) else soft).append(
                f"{label} BLOCKED {v[1]}".strip())
    if source is None and not blocked:
        blocked.append(f"no FENCE-SOURCE line, source not shown to be {SOURCE}")
    if blocked:
        return "BLOCKED", "; ".join(blocked)
    for c in CHECKS:
        if c not in probe:
            bad.append(f"probe {c} not run")
        elif probe[c][0] == "FAIL":
            bad.append(f"probe {c} FAIL {probe[c][1]}".strip())
    for name, label in SCENARIOS:
        v = verdicts.get(name)
        if v is None:
            bad.append(f"{label} ({name}) not run")
        elif v[0] == "FAIL":
            bad.append(f"{label} FAIL {v[1]}".strip())
    if bad:
        return "FAIL", "; ".join(bad)
    if soft:
        return "BLOCKED", "; ".join(soft)
    return "PASS", f"{SOURCE} source, {len(CHECKS)} probe checks and {len(SCENARIOS)} scenarios PASS"


def cell(s):
    return s.replace("|", "\\|") or "-"


def counted(w, d):
    # the harness's own word is shown in "result"; this is how the verdict counts it
    return "BLOCKED" if w == "FAIL" and NO_OUTPUT in d else w


def table(probe, verdicts):
    rows = ["| item | name | result | counted as | details |", "|---|---|---|---|---|"]
    for c in CHECKS:
        w, d = probe.get(c, ("not run", ""))
        rows.append(f"| probe | {c} | {w} | {counted(w, d)} | {cell(d)} |")
    for name, label in SCENARIOS:
        w, d = verdicts.get(name, ("not run", ""))
        rows.append(f"| {label} | {name} | {w} | {counted(w, d)} | {cell(d)} |")
    return "\n".join(rows)


def main(argv):
    opts = {"--probe": None, "--fences": None, "--implicit": None}
    i = 1
    while i < len(argv):
        if argv[i] in opts and i + 1 < len(argv):
            opts[argv[i]] = argv[i + 1]
            i += 2
        else:
            print(f"usage: {PROG} [--probe LOG] [--fences LOG] "
                  "[--implicit LOG]", file=sys.stderr)
            return 2
    texts = []
    for path in opts.values():
        if path is None:
            continue
        try:
            texts.append(read(path))
        except OSError as e:
            print(f"{PROG[:-3]}: {e}", file=sys.stderr)
            return 2
    if not texts:
        print(f"{PROG[:-3]}: no log given", file=sys.stderr)
        return 2
    probe, verdicts, source, no_output, maps = parse(texts)
    print(f"source: {source or 'unknown'}\n")
    if len(maps) > 1:
        # one probe summary per mapping; the verdict judges "cached" (else the
        # first mapping seen), the others are reported only
        names = list(maps)
        main_m = "cached" if "cached" in maps else names[0]
        for m in names:
            print(f"probe mapping={m}\n")
            print(table(maps[m], verdicts))
            print()
        probe = maps[main_m]
        print(f"verdict judged on mapping={main_m}")
    else:
        print(table(probe, verdicts))
    word, why = judge(probe, verdicts, source, no_output)
    print(f"\n{VERDICT_TAG} {word} {why}")
    return {"PASS": 0, "FAIL": 1, "BLOCKED": 3}[word]


if __name__ == "__main__":
    sys.exit(main(sys.argv))
