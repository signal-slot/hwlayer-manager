#!/usr/bin/env python3
"""Derive the M3_* parameters of M3-03 scenes 9 to 12 from three timing inputs.

Usage: python3 -I scripts/am62p-m3-03-params.py --frame-us T --go-set-max-us G
           --commit-to-latch-us L [--latch-to-callback-us D] [--set M3_NAME=VALUE ...]

Prints a table (parameter, value, rule and doc section) and, as the last
line, one -DEXTRA_CFLAGS=... argument for `west build -- ...`.  Every rule is
inferred from the docs (see am62p-m3-03-params-README.md); no value printed
here is a measurement.  Exit 0 on success, 1 when the inputs or overrides
would break a _Static_assert of m3_03_scenes.c or a firmware precondition,
2 on usage errors.  Standard library only.
"""
import argparse
import sys

TP = "docs/m3-03-test-plan.md"
DES = "docs/m3-03-board-test-design.md"
SRC = "tests/board/am62p_r5f_m3_03/src/m3_03_scenes.c"

ORDER = [
    "M3_PRESENT_TIMEOUT_MS", "M3_VSYNC_TIMEOUT_MS", "M3_POLL_MS", "M3_PERIOD_FRAMES",
    "M3_LATCH_TIMEOUT_MS", "M3_STOP_C_MS", "M3_STOP_FRAMES", "M3_SWEEP_COARSE_STEPS",
    "M3_SWEEP_FINE_STEP_US", "M3_SWEEP_FINE_WINDOW_US", "M3_SWEEP_REPS",
    "M3_BUSY_RETRIES_MAX", "M3_BURST_N", "M3_BURST_FLIP_AT", "M3_BURST_REPS",
    "M3_BURST_LONG_N", "M3_CACHE_LINE_BYTES",
]
U32 = 2 ** 32 - 1


class Refuse(Exception):
    pass


def ceil_div(a, b):
    return -(-a // b)


def ceil_ms(us):
    return ceil_div(us, 1000)


def derive(T, G, L, D=None):
    """Returns {name: (value, rule text)} before overrides, in dependency order."""
    v = {}

    def put(name, val, rule):
        v[name] = (int(val), rule)

    put("M3_PRESENT_TIMEOUT_MS", 1000,
        "fixed: presented bound 1000 ms, %s s3.2 (read from source there)" % TP)
    put("M3_CACHE_LINE_BYTES", 32,
        "default kept: Cortex-R5 line, to be read on the board; not derived (%s, scene 12 block)" % SRC)
    put("M3_BUSY_RETRIES_MAX", 8,
        "default kept: %s s3.2 says 3 retries of one vsync each, but the draft's retry loop "
        "does not wait, so no count follows from T or L" % TP)
    put("M3_PERIOD_FRAMES", max(8, ceil_div(100000, T)),
        "frames to average T over: at least 8 (default) and at least ~100 ms; %s s3.1 (T measured by the firmware)" % TP)
    put("M3_VSYNC_TIMEOUT_MS", max(ceil_ms(4 * T), 1),
        "4 * T, rounded up to ms: %s s3.1 'Wait for a vsync'" % TP)
    put("M3_POLL_MS", min(20, max(1, T // 1000)),
        "default 20 ms, lowered to one frame if T is shorter; no doc value (%s)" % SRC)
    latch = max(200, (12 * T + 500) // 1000, ceil_ms(5 * (L + T)))
    put("M3_LATCH_TIMEOUT_MS", latch,
        "max(200, 12 * T, 5 * (L + T)) in ms (12 * T rounded to ms): 200 ms ~ 12 frames and never fires on a healthy GO bit, "
        "%s s3.2; the 5 * (L + T) floor is this tool's" % TP)
    stop_c = max(1000, 5 * latch)
    put("M3_STOP_C_MS", stop_c,
        "max(1000, 5 * latch timeout) ms: short hold = at least five latch timeouts, %s s3.2, s5 (9c)" % TP)
    put("M3_STOP_FRAMES", ceil_div(stop_c * 1000, T),
        "frames spanning the stop-c time (ceil(STOP_C_MS * 1000 / T)): same hold as 9c, %s s5 'Stop duration'" % TP)
    put("M3_SWEEP_COARSE_STEPS", 8,
        "8: seven fraction offsets plus one in the next frame, %s s4.2 (code spreads them evenly)" % TP)
    if D is None:
        put("M3_SWEEP_FINE_STEP_US", 10,
            "10: source default kept, latch-to-callback offset not measured (give --latch-to-callback-us); %s s4.2" % TP)
        put("M3_SWEEP_FINE_WINDOW_US", 200,
            "200: source default kept, latch-to-callback offset not measured (give --latch-to-callback-us); %s s3.1, s4.2" % TP)
    else:
        step = max(10, ceil_div(ceil_div(D, 10), 10) * 10)
        put("M3_SWEEP_FINE_STEP_US", step,
            "max(10, D / 10 rounded up to 10 us): about ten steps across the latch-to-callback offset D; %s s4.2" % TP)
        window = ceil_div(max(200, 2 * D), step) * step
        put("M3_SWEEP_FINE_WINDOW_US", window,
            "max(200, 2 * D) rounded up to a step: D is the offset between the latch (GO clear) and the vsync callback, "
            "the fine offsets T - window .. T + window straddle it; %s s3.1, s4.2" % TP)
    put("M3_SWEEP_REPS", 20, "20 per offset: rule of three, %s s4.1" % TP)
    put("M3_BURST_N", 3, "3: the design's example burst, %s s4.3; %s scene 11" % (TP, DES))
    put("M3_BURST_FLIP_AT", 1, "N // 2: the flip in the middle of the burst, %s s4.3 (N = 3 gives 1)" % TP)
    put("M3_BURST_REPS", 30, "30 per within-frame row, %s s4.3" % TP)
    put("M3_BURST_LONG_N", 64,
        "64: the larger 'recorded' burst, meant to reach the event queue limit of 148, %s s4.3" % TP)
    return v


def check(v, T, G, L, D=None):
    """The _Static_asserts of the app, and the firmware's own preconditions."""
    x = {k: val[0] for k, val in v.items()}
    errs = []
    if not x["M3_STOP_C_MS"] > x["M3_LATCH_TIMEOUT_MS"]:
        errs.append("M3_STOP_C_MS must be greater than M3_LATCH_TIMEOUT_MS (_Static_assert: 9c must stop longer than the latch timeout)")
    if not (x["M3_BURST_N"] >= 2 and x["M3_BURST_FLIP_AT"] < x["M3_BURST_N"]):
        errs.append("M3_BURST_N must be >= 2 and M3_BURST_FLIP_AT < M3_BURST_N (_Static_assert: a burst of two or more)")
    if not (x["M3_SWEEP_COARSE_STEPS"] > 0 and x["M3_SWEEP_FINE_STEP_US"] > 0):
        errs.append("M3_SWEEP_COARSE_STEPS and M3_SWEEP_FINE_STEP_US must be > 0 (_Static_assert: a sweep)")
    if not (x["M3_PERIOD_FRAMES"] > 0 and x["M3_BURST_LONG_N"] > 0):
        errs.append("M3_PERIOD_FRAMES and M3_BURST_LONG_N must be > 0 (_Static_assert: at least one)")
    # preconditions the firmware or the plan enforce at run time
    if x["M3_SWEEP_FINE_WINDOW_US"] >= T:
        errs.append("M3_SWEEP_FINE_WINDOW_US must be below the frame period (scene 10 reports 'no usable frame period' otherwise)")
    if x["M3_SWEEP_FINE_STEP_US"] > x["M3_SWEEP_FINE_WINDOW_US"]:
        errs.append("M3_SWEEP_FINE_STEP_US exceeds M3_SWEEP_FINE_WINDOW_US: no fine offset")
    if 2 * x["M3_LATCH_TIMEOUT_MS"] > x["M3_PRESENT_TIMEOUT_MS"]:
        errs.append("M3_LATCH_TIMEOUT_MS must fire well inside the presented bound (at most half of M3_PRESENT_TIMEOUT_MS), %s s3.2" % TP)
    if x["M3_LATCH_TIMEOUT_MS"] * 1000 < 2 * (L + T):
        errs.append("M3_LATCH_TIMEOUT_MS is under two (commit-to-latch + frame): it would fire on a healthy GO bit, %s s3.2" % TP)
    if x["M3_VSYNC_TIMEOUT_MS"] * 1000 < 2 * T:
        errs.append("M3_VSYNC_TIMEOUT_MS is under two frame periods: a healthy wait could time out")
    if x["M3_POLL_MS"] == 0:
        errs.append("M3_POLL_MS must be > 0")
    cl = x["M3_CACHE_LINE_BYTES"]
    if cl == 0 or cl & (cl - 1):
        errs.append("M3_CACHE_LINE_BYTES must be a power of two")
    trials = (x["M3_SWEEP_COARSE_STEPS"] + 2 * x["M3_SWEEP_FINE_WINDOW_US"] // x["M3_SWEEP_FINE_STEP_US"]) * x["M3_SWEEP_REPS"] if x["M3_SWEEP_FINE_STEP_US"] else 0
    est_s = trials * 4 * T / 1e6
    if est_s > 300:
        errs.append("scene 10 would take about %.0f s (%d trials * 4 frames, inferred): over the 300 s host watchdog, %s s3.2" % (est_s, trials, TP))
    return errs, trials, est_s


def parse_override(s):
    if "=" not in s:
        raise Refuse("--set wants NAME=VALUE, got %r" % s)
    name, val = s.split("=", 1)
    if not name.startswith("M3_"):
        name = "M3_" + name
    if name not in ORDER:
        raise Refuse("unknown parameter %s (known: %s)" % (name, ", ".join(ORDER)))
    val = val.rstrip("uU")
    if not val.isdigit() or int(val) > U32:
        raise Refuse("%s: %r is not an unsigned 32-bit integer" % (name, val))
    return name, int(val)


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0], add_help=True)
    ap.add_argument("--frame-us", type=int, required=True, help="frame period T in us (a measurement, supplied by the caller)")
    ap.add_argument("--go-set-max-us", type=int, required=True, help="longest time the GO bit stays set, us (recorded only; a wait up to the next frame boundary, does not size the sweep)")
    ap.add_argument("--commit-to-latch-us", type=int, required=True, help="commit-to-latch latency, us (use the maximum seen)")
    ap.add_argument("--latch-to-callback-us", type=int, default=None, metavar="D",
                    help="offset between the latch (GO clear) and the firmware's vsync callback, us; sizes the fine sweep window "
                         "(absent: placeholder kept, 'not measured')")
    ap.add_argument("--set", action="append", default=[], metavar="M3_NAME=VALUE", help="override one constant (repeatable)")
    ap.add_argument("--flags-only", action="store_true", help="print only the -DEXTRA_CFLAGS line")
    try:
        a = ap.parse_args(argv)
    except SystemExit as e:
        return 2 if e.code else 0
    try:
        T, G, L, D = a.frame_us, a.go_set_max_us, a.commit_to_latch_us, a.latch_to_callback_us
        if D is not None and D <= 0:
            raise Refuse("--latch-to-callback-us must be positive")
        if D is not None and D >= T:
            raise Refuse("--latch-to-callback-us %d is not below the frame period %d us" % (D, T))
        if T <= 0 or G <= 0 or L <= 0:
            raise Refuse("--frame-us, --go-set-max-us and --commit-to-latch-us must be positive")
        if T > 1000000:
            raise Refuse("--frame-us above one second is not a frame period")
        if G >= T:
            raise Refuse("--go-set-max-us %d is not below the frame period %d us" % (G, T))
        if L > 1000000:
            raise Refuse("--commit-to-latch-us above one second: the board is not healthy, fix that first")
        v = derive(T, G, L, D)
        over = {}
        for s in a.set:
            n, val = parse_override(s)
            over[n] = val
        # an override of a constant other constants were derived from is not
        # followed by them: the caller owns the combination, and it is checked.
        for n, val in over.items():
            v[n] = (val, "override (--set)")
        errs, trials, est_s = check(v, T, G, L, D)
        if errs:
            raise Refuse("\n".join(errs))
    except Refuse as e:
        print("refused: %s" % e, file=sys.stderr)
        return 1
    flags = "-DEXTRA_CFLAGS='%s'" % " ".join("-D%s=%du" % (n, v[n][0]) for n in ORDER)
    if a.flags_only:
        print(flags)
        return 0
    print("m3-03 params: inputs frame-us=%d go-set-max-us=%d commit-to-latch-us=%d (supplied by the caller, not measured here)" % (T, G, L))
    print("latch-to-callback-us: %s" % ("%d (supplied by the caller)" % D if D is not None else "not measured (fine sweep keeps the source placeholders)"))
    print("go-set-max-us: recorded only, does not size any parameter")
    print("tag: every rule below is inferred from the docs; no value is a measurement")
    print("%-26s | %-8s | %s" % ("PARAM", "VALUE", "RULE"))
    for n in ORDER:
        print("%-26s | %-8d | %s" % (n, v[n][0], v[n][1]))
    print("note: scene 10 about %d trials, about %.0f s at 4 frames per trial (inferred)" % (trials, est_s))
    print(flags)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
