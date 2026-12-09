#!/usr/bin/env python3
"""Extract the last complete AM62P R5F board-test run from a raw trace0 dump.

Usage: am62p-trace-extract.py [DUMP|-]      (default: stdin)

See am62p-trace-extract-README.md. Exit 0: complete run printed; 1: the run is
incomplete (reason on stderr) or refused as a stale/mixed run; 2: usage or
input error.
"""
import re
import sys

SCENES = 8
BANNER = re.compile(r"\bBEGIN hwlayer-manager board test am62p_r5f(_m3_03)?\b")
M3_BANNER = re.compile(r"\bBEGIN hwlayer-manager board test am62p_r5f_m3_03\b")
# M3-03 console (tests/board/am62p_r5f_m3_03): scenes 9 to 12, which print the
# scene number several times and not always with "status".
M3_SCENE = re.compile(r"\bSCENE (\d+) \S")
M3_SCENE9 = re.compile(r"\bSCENE 9 producer-stop-start:")
M3_FIRST, M3_LAST = 9, 12
SCENE = re.compile(r"\bSCENE (\d+) [a-z0-9-]+: status ")
SCENE1 = re.compile(r"\bSCENE 1 [a-z0-9-]+:")
SCENE_DONE = re.compile(r": (ok|FAIL)$")
BANNER_LOOSE = re.compile(r"BEGIN hwlayer-manager board test am62p_r5f(_m3_03)?\b")
NUL_INSIDE = re.compile(rb"[^\0\n]\0+[^\0\n]")
RESULT = re.compile(r"\bRESULT (PASS|FAIL)\b")


def lines_of(data):
    out = []
    for raw in data.replace(b"\0", b"").split(b"\n"):
        try:
            text = raw.decode("utf-8")
        except UnicodeDecodeError:
            continue
        text = "".join(c for c in text if c == "\t" or c >= " ").rstrip()
        if text:
            out.append(text)
    return out


def main(argv):
    if len(argv) > 1 or (argv and argv[0].startswith("-") and argv[0] != "-"):
        print("usage: am62p-trace-extract.py [DUMP|-]", file=sys.stderr)
        return 2
    try:
        if not argv or argv[0] == "-":
            data = sys.stdin.buffer.read()
        else:
            with open(argv[0], "rb") as f:
                data = f.read()
    except OSError as e:
        print("am62p-trace-extract: %s" % e, file=sys.stderr)
        return 2
    warn = []
    nul = len(NUL_INSIDE.findall(data))
    if nul:
        warn.append("%d NUL run(s) inside a line were deleted; the text around "
                    "them was joined" % nul)
    lines = lines_of(data)
    for l in lines:
        m = BANNER_LOOSE.search(l)
        if m and not BANNER.search(l):
            warn.append("banner glued to preceding text, which is dropped: %r"
                        % l[:m.start()])
    starts = [i for i, l in enumerate(lines) if BANNER.search(l)]
    if not starts:
        starts = [i for i, l in enumerate(lines) if SCENE1.search(l)]
    if not starts:
        starts = [i for i, l in enumerate(lines) if M3_SCENE9.search(l)]
    if not starts:
        print("no run found: no banner and no SCENE 1 line", file=sys.stderr)
        return 1
    run = lines[starts[-1]:]
    m3 = bool(M3_BANNER.search(run[0]) or M3_SCENE9.search(run[0]))
    scene_re = M3_SCENE if m3 else SCENE
    first, last = (M3_FIRST, M3_LAST) if m3 else (1, SCENES)
    end = next((i for i, l in enumerate(run) if RESULT.search(l)), None)
    body = run if end is None else run[:end + 1]
    if end is not None and len(run) > end + 1:
        warn.append("%d line(s) after the first RESULT dropped; first: %r"
                    % (len(run) - end - 1, run[end + 1]))
    stale = None
    # A dump whose first line is cut mid-line starts inside the ring's wrap
    # point, so lines after the run's RESULT are the older run's tail and are
    # only dropped (warning). Without a cut start, a trailing SCENE sequence
    # that does not restart at 1 is a newer run mixed with this older one.
    cut_start = not re.match(r"(BEGIN |SETUP|SCENE \d|RESULT |board test:)", lines[0])
    if end is not None and not cut_start:
        nums = [int(m.group(1)) for m in map(scene_re.search, run[end + 1:]) if m]
        # M3-03 prints a scene number repeatedly, so only a fall counts there
        if nums and (nums[0] != first or any(
                (b < a) if m3 else (b <= a) for a, b in zip(nums, nums[1:]))):
            stale = nums
    truncated = None
    if end is None and scene_re.search(body[-1]) and not SCENE_DONE.search(body[-1]) \
            and not (m3 and re.search(r"\bSCENE \d+ skipped\b", body[-1])):
        truncated = body[-1]
        body = body[:-1]
    have = set()
    for l in body:
        m = scene_re.search(l)
        if m:
            have.add(int(m.group(1)))
    problems = []
    if end is None:
        problems.append("no RESULT line")
    missing = [n for n in range(first, last + 1) if n not in have]
    if missing:
        problems.append("missing SCENE " + ", ".join(map(str, missing)))
    if truncated is not None:
        problems.append("SCENE %s line truncated: %r"
                        % (scene_re.search(truncated).group(1), truncated))
    for w in warn:
        print("WARNING: " + w, file=sys.stderr)
    if stale is not None:
        print("WARNING: stale run refused: after the RESULT line of the last "
              "banner's run, SCENE lines %s follow (not a restart at 1); an "
              "older run is mixed with a newer run whose banner was lost"
              % ",".join(map(str, stale)), file=sys.stderr)
        return 1
    if problems:
        print("incomplete run: " + "; ".join(problems), file=sys.stderr)
        return 1
    print("\n".join(body))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
