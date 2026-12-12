#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Summarise drm-harness out-fence-timing logs, one block per log.

  python3 -I out-fence-timing-summary.py LOG [LOG...]

See out-fence-timing-summary-README.md. Fields are read by name; unknown
fields are ignored. Numbers only: it judges nothing (the order inside the
kernel is not visible from user space). Exit 0 ok, 1 no records or a
malformed record, 2 usage.
"""
import sys

YESNO = ("yes", "no")
# Fields the harness prints in every record (Sample::record).
REQUIRED = ("frame", "out_fence", "fence_at_commit", "same_wakeup", "release_fence")
INTS = ("frame", "fence_minus_flip_ns", "t_flip_readable_ns", "t_flip_kernel_ns")


class Malformed(Exception):
    pass


def parse(line):
    rec = {}
    for tok in line.split()[1:]:
        key, eq, val = tok.partition("=")
        if not eq or not key:
            raise Malformed("bad field %r" % tok)
        rec[key] = val
    for key in REQUIRED:
        if key not in rec:
            raise Malformed("missing field %s" % key)
    for key in INTS:
        if key in rec:
            rec[key] = to_int(key, rec[key])
    k = rec.get("kernel_fence_minus_flip_ns")
    if k is not None and k != "none":
        rec["kernel_fence_minus_flip_ns"] = to_int("kernel_fence_minus_flip_ns", k)
    for key in ("out_fence", "fence_at_commit", "same_wakeup"):
        if rec[key] not in YESNO:
            raise Malformed("%s must be yes or no: %r" % (key, rec[key]))
    if rec["release_fence"] not in ("yes", "no", "none"):
        raise Malformed("release_fence must be yes, no or none: %r" % rec["release_fence"])
    # The harness leaves fence_minus_flip_ns (and the times it is made of)
    # out when the flip or the fence was not seen within its timeout, so a
    # missing value is a valid record of a FAIL run, not a malformed one.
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
                                         if r["out_fence"] == "yes" and "fence_minus_flip_ns" in r]),
           "release_missing %d" % sum(1 for r in fr if r["release_fence"] != "yes")]
    if any("kernel_fence_minus_flip_ns" in r for r in fr):
        vals = [r["kernel_fence_minus_flip_ns"] for r in fr
                if isinstance(r.get("kernel_fence_minus_flip_ns"), int)]
        out.append(stats("kernel_fence_minus_flip_ns", vals))
        out.append("kernel_fence_minus_flip_ns frames_with_value %d" % len(vals))
    else:
        out.append("kernel timestamp: not measured")
    out.extend(all_records(recs))
    out.append(verdict if verdict is not None else "VERDICT none")
    return out


def all_records(recs):
    """Lines over every record, frame 0 included."""
    def count(key, val):
        return sum(1 for r in recs if r[key] == val)

    fenced = [r for r in recs if r["out_fence"] == "yes" and "fence_minus_flip_ns" in r]
    return [
        "records %d (all frames, frame 0 included)" % len(recs),
        "out_fence yes=%d no=%d" % (count("out_fence", "yes"), count("out_fence", "no")),
        "fence_at_commit yes=%d" % count("fence_at_commit", "yes"),
        "same_wakeup_all yes=%d no=%d" % (count("same_wakeup", "yes"), count("same_wakeup", "no")),
        "release_fence yes=%d no=%d none=%d" % (count("release_fence", "yes"),
                                               count("release_fence", "no"),
                                               count("release_fence", "none")),
        stats("fence_minus_flip_ns_all", [r["fence_minus_flip_ns"] for r in fenced]),
        stats("fence_minus_flip_ns_not_at_commit", [r["fence_minus_flip_ns"] for r in fenced
                                                    if r["fence_at_commit"] != "yes"]),
        stats("flip_readable_minus_kernel_ns",
              [r["t_flip_readable_ns"] - r["t_flip_kernel_ns"] for r in recs
               if "t_flip_readable_ns" in r and "t_flip_kernel_ns" in r]),
    ]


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
