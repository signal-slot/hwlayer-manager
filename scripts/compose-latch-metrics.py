#!/usr/bin/env python3
"""Blend and commit-to-latch times of presented composed frames, from one log
of a `drm-harness --precompose` run. Standard library only.

    python3 -I scripts/compose-latch-metrics.py [--refresh-us N] LOG

The log holds the harness's standard output, optionally followed by the
`--trace` file of the same run. A CPU blend is not hardware composition: the
output never counts toward M1, M2 or M3. Exit 0 ok, 1 malformed input (reason
on stderr, nothing on stdout), 2 usage error or unreadable file. See
compose-latch-metrics-README.md.
"""
import re
import statistics
import sys

USAGE = "usage: compose-latch-metrics.py [--refresh-us N] LOG"
NOTE = ("NOTE CPU blend, not hardware composition; never counts toward M1, M2 "
        "or M3")
EVENTS = ("hdr", "check", "validate", "commit", "compose", "fill", "latched",
          "released", "dropped", "latch_timeout", "device_lost", "caps_changed")
METRICS = ("blend_us", "commit_us", "commit_minus_blend_us", "latched_us",
           "periods", "commit_to_flip_us", "flip_seq_diff")

TOKEN = r'[a-z][a-z0-9_]*=(?:"(?:\\.|[^"\\])*"|[^\s"]+)'
RECORD = re.compile(r"(compose|commit|frame_times)((?: %s)+)$" % TOKEN)
TRACE = re.compile(r'CETRACE((?: [a-z][a-z0-9_]*=(?:"[^"]*"|[^\s"]+))+)$')
NUMBER = re.compile(r"(?:0|[1-9][0-9]{0,19})$")

NO_COMMIT = ("no `commit` record with %s for this submission (the harness "
             "prints one only after a frame's latch, `rotate` prints "
             "`frame_times` instead and only with --frame-records, and `revoke` "
             "prints none)")
NO_TIMES = ("no `frame_times` record for this submission (only `rotate "
            "--frame-records` prints them)")
FLIP_CLOCKS = ("monotonic", "other", "unknown")
SEQ_WRAP = 1 << 32  # the kernel's page-flip event has a 32-bit counter
# `--blend-mode` of the harness: the last two fields of a `compose` record.
BLEND_MODES = ("in-place", "direct", "shadow-s1", "shadow-s3")


class Bad(Exception):
    pass


def fields(text, n):
    out = {}
    for token in re.findall(r'([a-z][a-z0-9_]*)=("(?:\\.|[^"\\])*"|[^\s"]*)',
                            text):
        key, value = token
        if key in out:
            raise Bad("line %d: %s= given twice" % (n, key))
        out[key] = value.strip('"')
    return out


def number(f, key, n, required=True):
    """The unsigned integer f[key]; None if absent (and not required) or `-`."""
    value = f.get(key)
    if value is None or value == "-":
        if required:
            raise Bad("line %d: no %s=" % (n, key))
        return None
    if not NUMBER.match(value):
        raise Bad("line %d: %s=%s is not an unsigned integer" % (n, key, value))
    return int(value)


class Source:
    """Submission ids restart at 1 when the harness reopens the engine
    (`modeset`, `recovery`). Each source of the log (records, trace) counts
    these engine runs itself, so that (run, sub) names one frame."""

    def __init__(self):
        self.run = 1
        self.last = 0
        self.seen = set()

    def introduce(self, kind, sub, again=False):
        """A compose or commit of `sub`; `again`: a repeat that stays in the
        run (the trace has one compose line per composition)."""
        restarted = sub < self.last or ((kind, sub) in self.seen and not again)
        if kind == "compose" and ("commit", sub) in self.seen:
            restarted = True
        if restarted:
            self.run += 1
            self.seen = set()
        self.seen.add((kind, sub))
        self.last = sub
        return (self.run, sub)


class Log:
    def __init__(self):
        self.frames = {}
        self.records = Source()
        self.trace = Source()
        self.next_seq = 0
        self.has_trace = False
        self.compose_failed = 0
        self.blend_modes = set()  # None: a compose record without mode=
        self.blend_mode = None  # the log's one mode, once read

    def blend_fields(self, f, n):
        """(mode, path) of a compose record, (None, None) without them."""
        mode, path = f.get("mode"), f.get("path")
        if (mode is None) != (path is None):
            raise Bad("line %d: compose record with only one of mode= and path="
                      % n)
        if mode is not None:
            if mode not in BLEND_MODES:
                raise Bad("line %d: mode= is not one of %s"
                          % (n, ", ".join(BLEND_MODES)))
            if path != "-" and not all(p in BLEND_MODES
                                       for p in path.split("+")):
                raise Bad("line %d: path=%s is not `-` or a `+` list of %s"
                          % (n, path, ", ".join(BLEND_MODES)))
        self.blend_modes.add(mode)
        if len(self.blend_modes) > 1:
            if None in self.blend_modes:
                raise Bad("line %d: mode= and path= on only some compose "
                          "records" % n)
            raise Bad("line %d: two blend modes in one log: %s"
                      % (n, ", ".join(sorted(self.blend_modes))))
        self.blend_mode = mode
        return mode, path

    def frame(self, key):
        return self.frames.setdefault(key, {})

    def record(self, kind, f, n):
        if kind == "compose":
            if "result" not in f:
                raise Bad("line %d: compose record without result=" % n)
            pixels = number(f, "pixels", n, required=False)
            blend = number(f, "blend_us", n, required=False)
            mode, path = self.blend_fields(f, n)
            if f["result"] != "ok":
                self.compose_failed += 1
                return
            sub = number(f, "submission", n)
            frame = self.frame(self.records.introduce("compose", sub))
            frame["composed_record"] = True
            if mode is not None:
                frame["blend_path"] = (mode, path)
            frame["pixels_record"] = pixels
            frame["blend_us"] = blend
            frame["blend_dash"] = f.get("blend_us") == "-"
        elif kind == "frame_times":
            # `rotate --frame-records`: this submission's commit record, with
            # absolute times. `-`: the harness had no such value.
            for key in ("commit_us", "flip_ns", "flip_sequence", "latency_us"):
                if key not in f:
                    raise Bad("line %d: no %s=" % (n, key))
            if f.get("flip_clock") not in FLIP_CLOCKS:
                raise Bad("line %d: flip_clock= is not one of %s"
                          % (n, ", ".join(FLIP_CLOCKS)))
            sub = number(f, "submission", n)
            frame = self.frame(self.records.introduce("commit", sub))
            frame["commit_record"] = True
            frame["times_record"] = True
            frame["flip_clock"] = f["flip_clock"]
            frame["commit_start_ns"] = number(f, "commit_start_ns", n)
            frame["commit_us"] = number(f, "commit_us", n)
            for key in ("flip_ns", "flip_sequence", "latency_us"):
                frame[key] = number(f, key, n, required=False)
            if frame["flip_ns"] is not None and f["flip_clock"] != "monotonic":
                raise Bad("line %d: flip_ns= with flip_clock=%s: not on the "
                          "clock of commit_start_ns" % (n, f["flip_clock"]))
            if (frame["flip_sequence"] or 0) >= SEQ_WRAP:
                raise Bad("line %d: flip_sequence= does not fit 32 bits" % n)
        else:
            sub = number(f, "submission", n)
            frame = self.frame(self.records.introduce("commit", sub))
            frame["commit_record"] = True
            frame["commit_us"] = number(f, "commit_us", n, required=False)
            frame["latency_us"] = number(f, "latency_us", n, required=False)

    def trace_line(self, f, n):
        if f.get("v") != "1":
            raise Bad("line %d: unknown or missing trace version" % n)
        ev = f.get("ev")
        if ev not in EVENTS:
            raise Bad("line %d: unknown event %s" % (n, ev))
        seq = number(f, "seq", n)
        if not self.has_trace and ev != "hdr":
            raise Bad("line %d: trace line before the hdr line" % n)
        if self.has_trace and ev == "hdr":
            raise Bad("line %d: second hdr line (one run per log)" % n)
        if seq != self.next_seq:
            raise Bad("line %d: seq gap: expected %d, found %d"
                      % (n, self.next_seq, seq))
        self.next_seq += 1
        self.has_trace = True
        if ev == "hdr":
            return
        number(f, "t", n)
        number(f, "at", n)
        if ev == "compose":
            sub = number(f, "sub", n)
            pixels = number(f, "pixels", n)
            number(f, "blend_dur", n, required=False)
            frame = self.frame(self.trace.introduce("compose", sub, again=True))
            frame["composed_trace"] = True
            frame["pixels_trace"] = frame.get("pixels_trace", 0) + pixels
        elif ev == "commit":
            result = f.get("result")
            if result is None:
                raise Bad("line %d: commit without result=" % n)
            if result == "ok":
                sub = number(f, "sub", n)
                key = self.trace.introduce("commit", sub)
                self.frame(key)["commit_trace"] = True
        elif ev in ("latched", "dropped", "latch_timeout"):
            sub = number(f, "sub", n)
            self.frame((self.trace.run, sub))[ev] = True

    def line(self, text, n):
        if text.startswith("CETRACE "):
            m = TRACE.match(text)
            if not m:
                raise Bad("line %d: malformed CETRACE line" % n)
            self.trace_line(fields(m.group(1), n), n)
        elif text.startswith(("compose ", "commit ", "frame_times ")):
            m = RECORD.match(text)
            if not m:
                raise Bad("line %d: malformed %s record"
                          % (n, text.split()[0]))
            self.record(m.group(1), fields(m.group(2), n), n)


def read(path):
    log = Log()
    with open(path, "rb") as fh:
        for n, raw in enumerate(fh, 1):
            text = raw.decode("utf-8", errors="replace")
            text = text[:-1] if text.endswith("\n") else text
            text = text[:-1] if text.endswith("\r") else text
            log.line(text, n)
    if not log.frames and not log.compose_failed:
        raise Bad("no frame in the log (no compose, commit or frame_times "
                  "record, no commit trace line)")
    return log


def commit_to_flip(frame):
    """(us, reason): from the start of the commit call to the kernel's flip
    timestamp, both CLOCK_MONOTONIC."""
    if not frame.get("times_record"):
        return None, NO_TIMES
    flip = frame["flip_ns"]
    if flip is None:
        if frame["flip_clock"] != "monotonic":
            return None, ("flip_ns=-, flip_clock=%s: the flip timestamp is not "
                          "known to be on the clock of commit_start_ns"
                          % frame["flip_clock"])
        return None, "flip_ns=-: no page-flip event of this submission"
    if flip < frame["commit_start_ns"]:
        return None, ("the flip timestamp is before the start of the commit "
                      "call")
    return (flip - frame["commit_start_ns"]) // 1000, ""


def flip_seq_diff(frame, previous):
    """(count, reason): vertical blanks from the previous submission's flip to
    this one's."""
    if not frame.get("times_record"):
        return None, NO_TIMES
    if frame["flip_sequence"] is None:
        return None, "flip_sequence=-: no page-flip event of this submission"
    if previous is None or previous.get("flip_sequence") is None:
        return None, "no flip_sequence of the previous submission in this run"
    diff = (frame["flip_sequence"] - previous["flip_sequence"]) % SEQ_WRAP
    if diff == 0:
        return None, ("the sequence number did not change between two flips: "
                      "the driver counts no vertical blanks")
    if diff >= SEQ_WRAP // 2:
        return None, "the sequence number went backwards"
    return diff, ""


def measure(key, frame, log, refresh_us):
    """(values, reasons) of one composed frame."""
    run, sub = key
    values, reasons = {}, {}

    def put(name, value, reason):
        values[name] = value
        if value is None:
            reasons[name] = reason

    pixels = frame.get("pixels_record")
    traced = frame.get("pixels_trace")
    if pixels is not None and traced is not None and pixels != traced:
        raise Bad("run %d submission %d: the compose record says pixels=%d, "
                  "the trace %d" % (run, sub, pixels, traced))
    put("pixels", pixels if pixels is not None else traced,
        "the compose record has no pixels=")

    if not frame.get("composed_record"):
        why = ("no `compose` record; the trace's blend_dur is not a blend time "
               "(the engine's clock does not move during the blend)")
    elif frame["blend_dash"]:
        why = "blend_us=-: the engine did not blend (a retry)"
    else:
        why = "the compose record has no blend_us="
    put("blend_us", frame.get("blend_us"), why)

    commit = frame.get("commit_us")
    put("commit_us", commit, NO_COMMIT % "commit_us")
    blend = values["blend_us"]
    if commit is not None and blend is not None:
        if blend > commit:
            raise Bad("run %d submission %d: blend_us=%d is longer than the "
                      "commit call that holds it (commit_us=%d)"
                      % (run, sub, blend, commit))
        put("commit_minus_blend_us", commit - blend, "")
    else:
        put("commit_minus_blend_us", None, "needs both blend_us and commit_us")

    latency = frame.get("latency_us")
    put("latched_us", latency,
        "latency_us=-: the harness saw no latch of this submission"
        if frame.get("times_record") else
        NO_COMMIT % "latency_us" + "; trace lines carry no commit start")
    if latency is None:
        put("periods", None, "needs latched_us")
    elif refresh_us is None:
        put("periods", None, "no --refresh-us")
    else:
        # Whole periods that cover the interval, at least one.
        put("periods", max(1, -(-latency // refresh_us)), "")
    put("commit_to_flip_us", *commit_to_flip(frame))
    put("flip_seq_diff", *flip_seq_diff(frame, log.frames.get((run, sub - 1))))
    return values, reasons


def outcome(frame):
    names = [name for name, hit in (
        ("latched", frame.get("latched") or
         frame.get("latency_us") is not None),
        ("dropped", frame.get("dropped")),
        ("latch_timeout", frame.get("latch_timeout"))) if hit]
    return ",".join(names) or "n/a"


def p95(values):
    ordered = sorted(values)
    return ordered[max(1, -(-95 * len(ordered) // 100)) - 1]


def show(value):
    if value is None:
        return "n/a"
    if isinstance(value, float):
        return "%.1f" % value if value % 1 else "%d" % value
    return "%d" % value


def report(log, refresh_us):
    composed = []
    plain = 0
    for key in sorted(log.frames):
        frame = log.frames[key]
        if frame.get("composed_record") or frame.get("composed_trace"):
            if (log.has_trace and frame.get("composed_record")
                    and not frame.get("composed_trace")):
                raise Bad("run %d submission %d: a compose record without a "
                          "compose trace line (the trace is not of this run, "
                          "or is cut)" % key)
            composed.append((key, frame))
        elif frame.get("commit_record") or frame.get("commit_trace"):
            plain += 1

    out = [NOTE]
    samples = {name: [] for name in METRICS}
    missing = {}
    for index, (key, frame) in enumerate(composed, 1):
        values, reasons = measure(key, frame, log, refresh_us)
        out.append("FRAME n=%d run=%d sub=%d %s outcome=%s" % (
            index, key[0], key[1],
            " ".join("%s=%s" % (name, show(values[name]))
                     for name in ("pixels",) + METRICS),
            outcome(frame)))
        for name in METRICS:
            if values[name] is not None:
                samples[name].append(values[name])
        for name, reason in reasons.items():
            count = missing.setdefault((name, reason), 0)
            missing[(name, reason)] = count + 1

    total = len(composed)
    for name in METRICS:
        have = samples[name]
        stats = ((statistics.median(have), p95(have), max(have)) if have
                 else (None, None, None))
        out.append("STAT metric=%s n=%d of=%d median=%s p95=%s max=%s"
                   % ((name, len(have), total) + tuple(map(show, stats))))

    pairs = [frame["blend_path"] for _, frame in composed
             if "blend_path" in frame]
    for mode, path in sorted(set(pairs)):
        out.append("MODE mode=%s path=%s frames=%d"
                   % (mode, path, pairs.count((mode, path))))

    frames = [frame for _, frame in composed]
    counts = {"composed": total}
    unknown = sum(1 for f in frames
                  if not f.get("latched") and f.get("latency_us") is None)
    if log.has_trace or not unknown:
        counts["latched"] = total - unknown
    else:
        counts["latched"] = None
        missing[("latched", "no trace lines, and composed frames without "
                 "latency_us in a `commit` or `frame_times` record")] = unknown
    for name, key in (("dropped", "dropped"), ("timed_out", "latch_timeout")):
        if log.has_trace:
            counts[name] = sum(1 for f in frames if f.get(key))
        else:
            counts[name] = None
            missing[(name, "no trace lines: the harness's records name no "
                     "dropped or timed-out frame")] = total
    if log.has_trace:
        counts["not_composed"] = plain
    else:
        counts["not_composed"] = None
        missing[("not_composed", "no trace lines: not every commit prints a "
                 "record (%d `commit` or `frame_times` records without a "
                 "compose record were excluded)" % plain)] = plain
    counts["compose_failed"] = log.compose_failed
    for name, value in counts.items():
        out.append("COUNT %s=%s" % (name, show(value)))
    for (name, reason), count in missing.items():
        out.append('NA metric=%s frames=%d reason="%s"' % (name, count, reason))
    return "\n".join(out) + "\n"


def arguments(argv):
    refresh = None
    paths = []
    args = list(argv)
    while args:
        arg = args.pop(0)
        if arg == "--refresh-us":
            value = args.pop(0) if args else ""
            if refresh is not None or not re.match(r"[1-9][0-9]{0,8}$", value):
                raise ValueError("--refresh-us needs one positive integer")
            refresh = int(value)
        elif arg.startswith("-"):
            raise ValueError("unknown option %s" % arg)
        else:
            paths.append(arg)
    if len(paths) != 1:
        raise ValueError("need exactly one LOG")
    return paths[0], refresh


def main(argv):
    if argv in (["-h"], ["--help"]):
        print(USAGE)
        return 0
    try:
        path, refresh = arguments(argv)
    except ValueError as e:
        sys.stderr.write("compose-latch-metrics: %s\n%s\n" % (e, USAGE))
        return 2
    try:
        text = report(read(path), refresh)
    except OSError as e:
        sys.stderr.write("compose-latch-metrics: cannot read %s: %s\n"
                         % (path, e.strerror))
        return 2
    except Bad as e:
        sys.stderr.write("compose-latch-metrics: %s\n" % e)
        return 1
    sys.stdout.write(text)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
