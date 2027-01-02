#!/usr/bin/env python3
"""Presented blend times of composed frames beside `drm-harness
precompose-bench` figures. Standard library only; reads logs, runs nothing.

    python3 -I scripts/presented-modes-vs-bench.py [--per-pixel] GROUP...

    GROUP: --group LABEL --presented LOG... --bench LOG... --case CASE
           --path PATH [--add-path PATH]

A CPU blend is not hardware composition: the output never counts toward M1, M2
or M3. Exit 0 table printed, 1 input refused (reason on stderr, nothing on
stdout), 2 usage error or unreadable file. See
presented-modes-vs-bench-README.md.
"""
import re
import statistics
import sys

USAGE = ("usage: presented-modes-vs-bench.py [--per-pixel] (--group LABEL "
         "--presented LOG... --bench LOG... --case CASE --path PATH "
         "[--add-path PATH])...")
TOKEN = r'[a-z][a-z0-9_]*=(?:"(?:\\.|[^"\\])*"|[^\s"]*)'
COMPOSE = re.compile(r"compose((?: %s)+)$" % TOKEN)
NUMBER = re.compile(r"(?:0|[1-9][0-9]{0,19})$")
LISTS = ("--presented", "--bench")
SINGLES = ("--case", "--path", "--add-path")


class Bad(Exception):
    pass


class Usage(Exception):
    pass


def arguments(argv):
    """([group, ...], per_pixel)."""
    groups, per_pixel, option, group = [], False, None, None
    args = iter(argv)
    for arg in args:
        if arg == "--per-pixel":
            per_pixel, option = True, None
        elif arg == "--group":
            label = next(args, "")
            if not label or "|" in label or "\n" in label:
                raise Usage("--group needs a label without `|`")
            if any(g["label"] == label for g in groups):
                raise Usage("group %s given twice" % label)
            group, option = {"label": label}, None
            groups.append(group)
        elif arg in LISTS or arg in SINGLES:
            if group is None:
                raise Usage("%s before --group" % arg)
            if arg in group:
                raise Usage("%s given twice in group %s"
                            % (arg, group["label"]))
            if arg in LISTS:
                group[arg], option = [], arg
            else:
                value = next(args, "")
                if not value or value.startswith("--"):
                    raise Usage("%s needs a value" % arg)
                group[arg], option = value, None
        elif arg.startswith("-") or option is None:
            raise Usage("unexpected argument %s" % arg)
        else:
            group[option].append(arg)
    if not groups:
        raise Usage("no --group")
    for group in groups:
        for need in ("--presented", "--bench", "--case", "--path"):
            if not group.get(need):
                raise Usage("group %s: no %s" % (group["label"], need))
        if group.get("--add-path") == group["--path"]:
            raise Usage("group %s: --add-path repeats --path" % group["label"])
    return groups, per_pixel


def lines(path):
    try:
        with open(path, "rb") as fh:
            data = fh.read()
    except OSError as e:
        raise Usage("cannot read %s: %s" % (path, e.strerror))
    for n, raw in enumerate(data.split(b"\n"), 1):
        yield ("%s line %d" % (path, n),
               raw.decode("utf-8", errors="replace").rstrip("\r"))


def fields(tokens, where):
    out = {}
    for token in tokens:
        key, sep, value = token.partition("=")
        if not sep or key in out:
            raise Bad("%s: malformed or repeated field %s" % (where, token))
        out[key] = value.strip('"')
    return out


def number(f, key, where):
    value = f.get(key)
    if value is None or not NUMBER.match(value):
        raise Bad("%s: %s= is missing or not a number" % (where, key))
    return int(value)


def presented(path):
    """(median blend_us, {pixels}, {mode= or None}) of one run, without
    submission 1."""
    blends, pixels, modes, seen, results = [], set(), set(), set(), 0
    for where, text in lines(path):
        kind = text.split(" ", 1)[0]
        if kind == "rotate_result":
            results += 1
        if kind != "compose":
            continue
        m = COMPOSE.match(text)
        if not m:
            raise Bad("%s: malformed compose record" % where)
        f = fields(re.findall(TOKEN, m.group(1)), where)
        if "result" not in f:
            raise Bad("%s: compose record without result=" % where)
        modes.add(f.get("mode"))
        if f["result"] != "ok":
            continue
        sub = number(f, "submission", where)
        if sub in seen:
            raise Bad("%s: submission %d again (one run per log)"
                      % (where, sub))
        seen.add(sub)
        if sub == 1:
            continue
        blends.append(number(f, "blend_us", where))
        pixels.add(number(f, "pixels", where))
    if results != 1:
        raise Bad("%s: %d rotate_result records, need exactly one (the "
                  "complete output of one run)" % (path, results))
    if not blends:
        raise Bad("%s: no composed frame after submission 1" % path)
    return statistics.median(blends), pixels, modes


def bench(path):
    """(header fields, {case: fields}) of one PRECOMPOSE-BENCH v1 log."""
    header, cases, ended = None, {}, False
    for where, text in lines(path):
        if not text:
            continue
        words = text.split(" ")
        if ended:
            raise Bad("%s: a line after BENCH-END" % where)
        if header is None:
            if words[:2] != ["PRECOMPOSE-BENCH", "v1"]:
                raise Bad("%s: not a PRECOMPOSE-BENCH v1 header" % where)
            header = fields(words[2:], where)
            for key in ("date", "soc", "output", "format", "iterations"):
                if not header.get(key):
                    raise Bad("%s: header without %s=" % (where, key))
        elif words[0] == "BENCH":
            f = fields(words[1:], where)
            if not f.get("case") or not f.get("path"):
                raise Bad("%s: BENCH without case= or path=" % where)
            for key in ("covered", "ns_min", "ns_median", "ns_max"):
                f[key] = number(f, key, where)
            if (f["covered"] < 1 or f["ns_median"] < 1
                    or not f["ns_min"] <= f["ns_median"] <= f["ns_max"]):
                raise Bad("%s: covered= or ns_* out of range" % where)
            if f["case"] in cases:
                raise Bad("%s: case %s twice" % (where, f["case"]))
            cases[f["case"]] = f
        elif words[0] == "BENCH-END":
            if number(fields(words[1:], where), "cases", where) != len(cases):
                raise Bad("%s: cases= does not match the BENCH lines" % where)
            ended = True
        else:
            raise Bad("%s: unexpected line" % where)
    if not ended or not cases:
        raise Bad("%s: no BENCH-END or no BENCH line" % path)
    return header, cases


def row(group, per_pixel):
    label = group["label"]
    runs = [presented(path) for path in group["--presented"]]
    modes = set().union(*(r[2] for r in runs))
    if len(modes) > 1:
        raise Bad("group %s: mode= differs: %s" % (label, ", ".join(
            sorted(m if m is not None else "(no mode=)" for m in modes))))
    pixels = set().union(*(r[1] for r in runs))
    if len(pixels) != 1:
        raise Bad("group %s: pixels= differs between frames: %s"
                  % (label, ", ".join(map(str, sorted(pixels)))))
    pixels = pixels.pop()

    logs = [bench(path) for path in group["--bench"]]
    for key in ("soc", "output", "format", "gap_us"):
        if len({header.get(key) for header, _ in logs}) > 1:
            raise Bad("group %s: bench logs differ in %s=" % (label, key))
    paths = [group["--path"]]
    if "--add-path" in group:
        paths.append(group["--add-path"])
    total, covered = 0.0, set()
    for path in paths:
        name = "%s-%s" % (group["--case"], path)
        found = []
        for log, (_, cases) in zip(group["--bench"], logs):
            case = cases.get(name)
            if case is None or case["path"] != path:
                raise Bad("%s: no BENCH case=%s path=%s" % (log, name, path))
            found.append(case)
        counts = {case["covered"] for case in found}
        if len(counts) != 1:
            raise Bad("group %s: covered= of %s differs between bench logs"
                      % (label, name))
        # A map line counts the pixels of the rectangle, not the blended ones.
        if not path.startswith("map") or len(paths) == 1:
            covered |= counts
        total += statistics.median(c["ns_median"] for c in found) / 1000
    if len(covered) != 1:
        raise Bad("group %s: covered= differs between the bench paths" % label)
    covered = covered.pop()

    marks = []
    if len(paths) > 1:
        marks.append("sum, inferred")
    if pixels != covered:
        if not per_pixel:
            raise Bad("group %s: presented pixels=%d, bench covered=%d "
                      "(--per-pixel scales the bench figure)"
                      % (label, pixels, covered))
        if any(path.startswith("map") for path in paths):
            raise Bad("group %s: a map time is not per pixel, it cannot be "
                      "scaled" % label)
        total *= pixels / covered
        marks.append("scaled per pixel, inferred")
    shown = statistics.median(r[0] for r in runs)
    mark = " (%s)" % "; ".join(marks) if marks else ""
    cells = (label, "%d / %d" % (len(runs), len(logs)), "%.1f" % shown,
             "%s %s" % (group["--case"], "+".join(paths)),
             "%.1f%s" % (total, mark), "%+.1f" % (shown - total),
             "%.3f" % (shown / total), str(pixels), str(covered))
    dates = {header["date"][:10] for header, _ in logs}
    return "| %s |" % " | ".join(cells), dates


def main(argv):
    try:
        groups, per_pixel = arguments(argv)
        rows = [row(group, per_pixel) for group in groups]
    except Usage as e:
        print("presented-modes-vs-bench: %s\n%s" % (e, USAGE), file=sys.stderr)
        return 2
    except Bad as e:
        print("presented-modes-vs-bench: %s" % e, file=sys.stderr)
        return 1
    dates = sorted(set().union(*(d for _, d in rows)))
    print("Presented blend: median over runs of the per-run median blend_us, "
          "without submission 1. Bench: median over bench logs of ns_median "
          "(logs dated %s). Differences (presented minus bench), ratios and "
          "sums are inferred, as is a figure scaled per pixel. A CPU blend is "
          "not hardware composition and never counts toward M1, M2 or M3."
          % ", ".join(dates))
    print()
    print("| group | runs presented / bench | presented blend us | bench case "
          "and path | bench us | difference us | ratio | presented pixels | "
          "bench covered |")
    print("|" + " --- |" * 9)
    for line, _ in rows:
        print(line)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
