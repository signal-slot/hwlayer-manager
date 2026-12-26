#!/usr/bin/env python3
"""Count the LTDC error lines that are new between two dmesg reads (Q-08).

  dmesg-ltdc-diff.py [--list] BEFORE AFTER

Reads two dmesg text files, finds the lines of AFTER that are not in BEFORE and
counts the three drm_warn messages of ltdc_plane_update (see
docs/stm32mp257-ltdc-underrun-source.md): "ltdc transfer error: N",
"ltdc fifo rotation error" and "ltdc fifo underrun: please verify display mode".

Output (one line each, in this order):
  ALIGN overlap=N wrapped=yes|no
  LTDC transfer_error=N fifo_rotation=N fifo_underrun=N other_drm_warn=N new_lines=N
  [NEW <line>]...           only with --list, redacted by redact-board-log.sh
  VERDICT none|seen

seen = at least one of the three messages is new. other_drm_warn counts other
new "[drm]" lines and is informational only.  A "none" verdict cannot exclude an
underrun: the driver prints nothing unless a plane update follows it.

Alignment: AFTER = (a suffix of BEFORE) + new lines. The longest suffix of
BEFORE that is a prefix of AFTER is the overlap; the rest of AFTER is new.
wrapped=yes means the ring buffer dropped the head of BEFORE; if no overlap is
found at all, all of AFTER counts as new (wrapped=yes, overlap=0). CRLF and the
"<N>" syslog prefix are ignored; kernel timestamps are compared when both files
have them on every line, else ignored.
Exit status: 0 = ok, 2 = input error. Python 3, standard library only.
"""
import os
import re
import subprocess
import sys

TS = re.compile(r"^(?:<\d+>)?\[\s*\d+\.\d+\]\s?")
KINDS = (
    ("transfer_error", re.compile(r"ltdc transfer error: -?\d+")),
    ("fifo_rotation", re.compile(r"ltdc fifo rotation error")),
    ("fifo_underrun", re.compile(r"ltdc fifo underrun: please verify display mode")),
)
DRM = re.compile(r"\[drm[\]:]")


def read_lines(path):
    try:
        with open(path, "rb") as f:
            data = f.read().decode("utf-8", "replace")
    except OSError as e:
        sys.stderr.write("dmesg-ltdc-diff: cannot read %s: %s\n" % (path, e.strerror))
        sys.exit(2)
    lines = [l.rstrip("\r") for l in data.replace("\r\n", "\n").split("\n")]
    while lines and lines[-1] == "":
        lines.pop()
    return lines


def keys(lines, with_ts):
    return [l if with_ts else TS.sub("", l, count=1) for l in lines]


def diff(before, after):
    """Return (new_lines, overlap, wrapped)."""
    with_ts = all(TS.match(l) for l in before + after) and bool(before + after)
    kb, ka = keys(before, with_ts), keys(after, with_ts)
    for d in range(len(kb)):
        m = len(kb) - d
        if m <= len(ka) and kb[d:] == ka[:m]:
            return after[m:], m, d > 0
    # No suffix of BEFORE leads AFTER: either BEFORE is empty or all wrapped.
    return list(after), 0, bool(before)


def classify(new):
    counts = {k: 0 for k, _ in KINDS}
    other = 0
    for l in new:
        for k, rx in KINDS:
            if rx.search(l):
                counts[k] += 1
                break
        else:
            if DRM.search(l):
                other += 1
    return counts, other


def redact(lines):
    here = os.path.dirname(os.path.abspath(__file__))
    r = subprocess.run(["sh", os.path.join(here, "redact-board-log.sh")],
                       input="".join(l + "\n" for l in lines).encode(),
                       stdout=subprocess.PIPE)
    if r.returncode != 0:
        sys.stderr.write("dmesg-ltdc-diff: redact-board-log.sh failed\n")
        sys.exit(2)
    return r.stdout.decode("utf-8", "replace").split("\n")[:-1]


def main(argv):
    show = False
    if argv and argv[0] == "--list":
        show, argv = True, argv[1:]
    if len(argv) != 2 or argv[0].startswith("-") and argv[0] != "-":
        sys.stderr.write("usage: dmesg-ltdc-diff.py [--list] BEFORE AFTER\n")
        return 2
    before, after = read_lines(argv[0]), read_lines(argv[1])
    new, overlap, wrapped = diff(before, after)
    counts, other = classify(new)
    print("ALIGN overlap=%d wrapped=%s" % (overlap, "yes" if wrapped else "no"))
    print("LTDC transfer_error=%d fifo_rotation=%d fifo_underrun=%d "
          "other_drm_warn=%d new_lines=%d"
          % (counts["transfer_error"], counts["fifo_rotation"],
             counts["fifo_underrun"], other, len(new)))
    if show:
        for l in redact(new):
            print("NEW " + l)
    print("VERDICT " + ("seen" if any(counts.values()) else "none"))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
