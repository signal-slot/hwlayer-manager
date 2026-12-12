#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Summarise the records of `drm-harness out-fence-timing`.

  python3 -I out-fence-timing-summary.py FILE

Reports numbers only and judges nothing. See out-fence-timing-summary-README.md.
Exit 0 on success, 1 if there is no record or a record is malformed
(file:line), 2 on usage errors.
"""
import sys

YESNO = ("yes", "no")
REQUIRED = ("frame", "out_fence", "fence_at_commit", "same_wakeup", "release_fence")
INTS = ("frame", "submission", "t_commit_ns", "t_flip_readable_ns",
        "t_flip_kernel_ns", "sequence", "t_fence_readable_ns",
        "fence_minus_flip_ns", "t_release_readable_ns")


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
            try:
                rec[key] = int(rec[key])
            except ValueError:
                raise Malformed("%s is not an integer: %r" % (key, rec[key]))
    for key in ("out_fence", "fence_at_commit", "same_wakeup"):
        if rec[key] not in YESNO:
            raise Malformed("%s must be yes or no: %r" % (key, rec[key]))
    if rec["release_fence"] not in ("yes", "no", "none"):
        raise Malformed("release_fence must be yes, no or none: %r" % rec["release_fence"])
    return rec


def stats(name, values):
    if not values:
        return ["%s n=0 min=none median=none max=none" % name]
    v = sorted(values)
    # Same median as the harness summary: the upper middle element.
    return ["%s n=%d min=%d median=%d max=%d" % (name, len(v), v[0], v[len(v) // 2], v[-1])]


def main(argv):
    if len(argv) != 2 or argv[1].startswith("-"):
        sys.stderr.write("usage: python3 -I out-fence-timing-summary.py FILE\n")
        return 2
    path = argv[1]
    recs = []
    verdict = None
    try:
        with open(path, encoding="utf-8", errors="replace") as f:
            for n, line in enumerate(f, 1):
                line = line.rstrip("\r\n")
                if line.startswith("out_fence_timing "):
                    try:
                        recs.append(parse(line))
                    except Malformed as e:
                        sys.stderr.write("%s:%d: malformed out_fence_timing record: %s\n" % (path, n, e))
                        return 1
                elif line.startswith("VERDICT out-fence-timing"):
                    verdict = line
    except OSError as e:
        sys.stderr.write("out-fence-timing-summary: %s\n" % e)
        return 2
    if not recs:
        sys.stderr.write("%s: no out_fence_timing records\n" % path)
        return 1

    def count(key, val, rs=recs):
        return sum(1 for r in rs if r[key] == val)

    out = ["frames %d" % len(recs)]
    out.append("out_fence yes=%d no=%d" % (count("out_fence", "yes"), count("out_fence", "no")))
    out.append("fence_at_commit yes=%d" % count("fence_at_commit", "yes"))
    out.append("same_wakeup yes=%d no=%d" % (count("same_wakeup", "yes"), count("same_wakeup", "no")))
    out.append("release_fence yes=%d no=%d none=%d" % (
        count("release_fence", "yes"), count("release_fence", "no"), count("release_fence", "none")))
    fenced = [r for r in recs if r["out_fence"] == "yes" and "fence_minus_flip_ns" in r]
    out += stats("fence_minus_flip_ns all", [r["fence_minus_flip_ns"] for r in fenced])
    out += stats("fence_minus_flip_ns excl_fence_at_commit",
                 [r["fence_minus_flip_ns"] for r in fenced if r["fence_at_commit"] != "yes"])
    out += stats("flip_readable_minus_kernel_ns",
                 [r["t_flip_readable_ns"] - r["t_flip_kernel_ns"] for r in recs
                  if "t_flip_readable_ns" in r and "t_flip_kernel_ns" in r])
    out.append(verdict if verdict is not None else "VERDICT none")
    sys.stdout.write("\n".join(out) + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
