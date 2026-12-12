#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Summarise drm-harness out-fence-timing logs, one block per log.

  python3 -I out-fence-timing-summary.py LOG [LOG...]

See out-fence-timing-summary-README.md. Fields are read by name; unknown
fields are ignored. Exit 0 ok, 1 no records or a malformed record, 2 usage.
"""
import sys

YESNO = ("yes", "no")
INTS = ("frame", "fence_minus_flip_ns")


class Malformed(Exception):
    pass


def parse(line):
    rec = {}
    for tok in line.split()[1:]:
        key, eq, val = tok.partition("=")
        if not eq or not key:
            raise Malformed("bad field %r" % tok)
        rec[key] = val
    for key in ("frame", "same_wakeup", "release_fence"):
        if key not in rec:
            raise Malformed("missing field %s" % key)
    for key in INTS:
        if key in rec:
            rec[key] = to_int(key, rec[key])
    k = rec.get("kernel_fence_minus_flip_ns")
    if k is not None and k != "none":
        rec["kernel_fence_minus_flip_ns"] = to_int("kernel_fence_minus_flip_ns", k)
    if rec["same_wakeup"] not in YESNO:
        raise Malformed("same_wakeup must be yes or no: %r" % rec["same_wakeup"])
    if rec["release_fence"] not in ("yes", "no", "none"):
        raise Malformed("release_fence must be yes, no or none: %r" % rec["release_fence"])
    if rec.get("out_fence", "yes") == "yes" and "fence_minus_flip_ns" not in rec:
        raise Malformed("missing field fence_minus_flip_ns")
    return rec


def to_int(key, val):
    try:
        return int(val)
    except ValueError:
        raise Malformed("%s is not an integer: %r" % (key, val))


def stats(name, values):
    if not values:
        return "%s n=0 min=none median=none p99=none max=none" % name
    v = sorted(values)
    # Median: upper middle element, as the harness summary. p99: nearest rank.
    p99 = v[max(0, -(-99 * len(v) // 100) - 1)]
    return "%s n=%d min=%d median=%d p99=%d max=%d" % (name, len(v), v[0], v[len(v) // 2], p99, v[-1])


def summarise(path):
    recs, verdict = [], None
    with open(path, encoding="utf-8", errors="replace") as f:
        for n, line in enumerate(f, 1):
            line = line.rstrip("\r\n")
            if line.startswith("out_fence_timing "):
                try:
                    recs.append(parse(line))
                except Malformed as e:
                    raise Malformed("%s:%d: malformed out_fence_timing record: %s" % (path, n, e))
            elif line.startswith("VERDICT out-fence-timing"):
                verdict = line
    if not recs:
        raise Malformed("%s: no out_fence_timing records" % path)
    fr = [r for r in recs if r["frame"] != 0]
    out = ["log %s" % path,
           "frames %d (excluding frame 0, the modeset)" % len(fr),
           "same_wakeup yes=%d" % sum(1 for r in fr if r["same_wakeup"] == "yes"),
           stats("fence_minus_flip_ns", [r["fence_minus_flip_ns"] for r in fr
                                         if r.get("out_fence", "yes") == "yes"]),
           "release_missing %d" % sum(1 for r in fr if r["release_fence"] != "yes")]
    if any("kernel_fence_minus_flip_ns" in r for r in fr):
        vals = [r["kernel_fence_minus_flip_ns"] for r in fr
                if isinstance(r.get("kernel_fence_minus_flip_ns"), int)]
        out.append(stats("kernel_fence_minus_flip_ns", vals))
        out.append("kernel_fence_minus_flip_ns frames_with_value %d" % len(vals))
    else:
        out.append("kernel timestamp: not measured")
    out.append(verdict if verdict is not None else "VERDICT none")
    return out


def main(argv):
    paths = argv[1:]
    if not paths or any(p.startswith("-") for p in paths):
        sys.stderr.write("usage: python3 -I out-fence-timing-summary.py LOG [LOG...]\n")
        return 2
    rc = 0
    blocks = []
    for p in paths:
        try:
            blocks.append("\n".join(summarise(p)))
        except Malformed as e:
            sys.stderr.write("%s\n" % e)
            rc = 1
        except OSError as e:
            sys.stderr.write("out-fence-timing-summary: %s\n" % e)
            return 2
    if blocks:
        sys.stdout.write("\n\n".join(blocks) + "\n")
    return rc


if __name__ == "__main__":
    sys.exit(main(sys.argv))
