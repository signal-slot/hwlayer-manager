#!/usr/bin/env python3
"""Damage every line of the committed emulator logs of the RT1170 benches and
check that their readers never print a wrong figure.

Usage: python3 -I rt1170-bench-log-damage.py [--list]

Helper of rt1170-bench-log-damage.test.sh; see
rt1170-bench-log-damage-README.md. The logs are emulated runs, no figure in
them is a measurement. Exit 0: every damaged log was refused, gave the output
of the whole log, or is a listed limit; 1: otherwise; 2: a whole log is not
accepted or the repository is not as expected.
"""
import argparse
import concurrent.futures
import contextlib
import glob
import importlib.util
import io
import os
import re
import subprocess
import sys
import tempfile

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
BOARD = os.path.join(ROOT, "tests", "board")
DATE = "2026-12-31"
KINDS = ("removed", "doubled", "cut", "digit")


def load(name, *path):
    spec = importlib.util.spec_from_file_location(name, os.path.join(ROOT, *path))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def call(main, argv):
    """(exit code, stdout, stderr) of a reader's main() in this process."""
    out, err = io.StringIO(), io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
        try:
            rc = main(argv)
        except SystemExit as e:
            rc = e.code
        except Exception as e:  # a traceback is a fault, not a refusal
            rc = "crash: %r" % e
    return rc, out.getvalue(), err.getvalue()


blend = load("blend_report", "scripts", "rt1170-blend-bench-report.py")
engine = load("engine_report", "scripts", "rt1170-engine-producer-report.py")
frame = load("frame_report", "scripts", "rt1170-frame-bench-report.py")
mem = load("mem_summary", "tests", "board", "rt1170_mem_bench", "host", "summary.py")
sync = load("sync_summary", "tests", "board", "rt1170_sync_bench", "host", "summary.py")
precompose = load("precompose_summary", "scripts", "precompose-bench-summary.py")
EXTRACT = os.path.join(BOARD, "rt1170_blend_bench", "host", "extract.sh")


def chain(path):
    """extract.sh, then precompose-bench-summary.py on what it wrote. This runs
    in worker threads and redirect_stdout is per process, so the summary's
    parse() is called and its result stands for the table printed from it."""
    p = subprocess.run(["sh", EXTRACT, path, DATE + "T00:00:00Z"],
                       stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    if p.returncode != 0:
        return p.returncode, "", p.stderr.decode("utf-8", "replace")
    lines = [l.rstrip("\r").strip()
             for l in p.stdout.decode("utf-8", "replace").split("\n")]
    try:
        header, cases = precompose.parse(lines)
    except precompose.Bad as e:
        return 1, "", str(e)
    return 0, repr((header, cases)), ""


# name, emulator directory, reader
READERS = [
    ("rt1170-blend-bench-report.py (blend)", "mps2_an500_blend_bench",
     lambda p: call(blend.main, [p])),
    ("rt1170-blend-bench-report.py (tcm)", "mps2_an500_tcm_bench",
     lambda p: call(blend.main, [p])),
    ("rt1170-engine-producer-report.py (engine)", "mps2_an500_engine_bench",
     lambda p: call(engine.main, ["--date", DATE, p])),
    ("rt1170-engine-producer-report.py (producer)", "mps2_an500_producer_bench",
     lambda p: call(engine.main, ["--date", DATE, p])),
    ("rt1170-frame-bench-report.py", "mps2_an500_frame_bench",
     lambda p: call(frame.main, ["--date", DATE, p])),
    ("rt1170_mem_bench/host/summary.py", "mps2_an500_mem_bench",
     lambda p: call(mem.main, ["summary.py", p])),
    ("rt1170_sync_bench/host/summary.py", "mps2_an500_sync_bench",
     lambda p: call(sync.main, ["summary.py", p])),
    ("extract.sh + precompose-bench-summary.py (blend)", "mps2_an500_blend_bench",
     chain),
    ("extract.sh + precompose-bench-summary.py (tcm)", "mps2_an500_tcm_bench",
     chain),
]
PARALLEL = chain

# The known limits: digit removals that nothing else in the log can show.
# (reader name, line regex, fields, why). rt1170-bench-log-damage-README.md has
# the same list; a limit that no damaged log reaches fails the run.
DIGIT_LIMITS = [
    ("blend-bench-report", r"BENCH-INFO app=", "board", "board name"),
    ("blend-bench-report", r"CACHE ", "ccr", "CCR value"),
    ("blend-bench-report", r"CLOCK m7_root_hz=", "sys_clock_hw_cycles_per_sec",
     "the clock that ns is not made from"),
    ("blend-bench-report", r"DWT ", "lsr ctrl count_check_cycles read_overhead_cycles",
     "DWT facts"),
    ("blend-bench-report", r"PRECOMPOSE-BENCH ", "soc format", "SoC and format names"),
    ("precompose-bench-summary", r"PRECOMPOSE-BENCH ", "soc format", "SoC and format names"),
    ("(engine)", r"ENGINE-INFO app=", "board", "board name"),
    ("(engine)", r"ENGINE-INFO at=end", "main_stack_size main_stack_unused", "stack figures"),
    ("(producer)", r"PRODUCER-BENCH ", "board iterations", "board name and iteration count"),
    ("frame-bench-report", r"FRAME-INFO app=", "board", "board name"),
    ("mem_bench", r"MEM-BENCH ", "board core_hz dcache_bytes iterations", "header facts"),
    ("mem_bench", r"MEM case=", "cycles_min", "a smaller minimum"),
    ("sync_bench", r"SYNC-BENCH v1 ", "board core_hz dcache_bytes iterations", "header facts"),
    ("sync_bench", r"SYNC-BENCH case=", "ranges range_lines", "counts of the ranges"),
    ("sync_bench", r"SYNC-BENCH case=\S+-text5", "covered alpha_px",
     "pixel counts of the text overlay"),
    ("sync_bench", r"SYNC-BENCH time ", "cycles_min", "a smaller minimum"),
]
# A lost app line takes the board's name out of the tables, nothing else.
LOST_BOARD = [("(engine)", r"ENGINE-INFO app="), ("frame-bench-report", r"FRAME-INFO app=")]


def without_board(text):
    for name in ("(not an RT1170 run: board mps2/an500)", "(board not in the log)",
                 "| mps2/an500 |", "| not in the log |"):
        text = text.replace(name, "BOARD")
    return text


def field_of(line, short):
    """The key of the key=value word that lost a digit."""
    for a, b in zip(line.split(), (short or b"").split()):
        if a != b:
            return a.split(b"=")[0].decode("ascii", "replace")
    return None


def limit_of(name, kind, line, short, out, want):
    text = line.decode("utf-8", "replace")
    if kind == "removed":
        for reader, regex in LOST_BOARD:
            if (reader in name and re.search(regex, text)
                    and without_board(out) == without_board(want)):
                return (reader, regex, "removed line")
    if kind == "digit":
        field = field_of(line, short)
        for reader, regex, fields, _ in DIGIT_LIMITS:
            if reader in name and re.search(regex, text) and field in fields.split():
                return (reader, regex, fields)
    return None


def data_lines(lines):
    """Indexes of the lines with data: not empty and not a '#' note that was
    added to the committed file."""
    return [i for i, l in enumerate(lines)
            if l.strip() and not l.startswith(b"#")]


def damages(lines, i):
    """(kind, damaged line or None, whole file) for line i."""
    head, line, tail = lines[:i], lines[i], lines[i + 1:]
    yield "removed", None, head + tail
    yield "doubled", line, head + [line, line] + tail
    half = line[:len(line) // 2]
    yield "cut", half, head + [half] + tail
    seen = {line}
    for m in re.finditer(rb"[0-9]", line):
        short = line[:m.start()] + line[m.end():]
        if short not in seen:
            seen.add(short)
            yield "digit", short, head + [short] + tail


def run(listing):
    failed = False
    total = 0
    reached = set()
    with tempfile.TemporaryDirectory(prefix="rt1170-damage.") as work, \
            concurrent.futures.ThreadPoolExecutor(os.cpu_count() or 2) as pool:
        for name, emu, reader in READERS:
            logs = glob.glob(os.path.join(BOARD, emu, "qemu-run-*.txt"))
            if not logs:
                print("no qemu-run-*.txt in %s" % emu, file=sys.stderr)
                return 2
            for log in sorted(logs):
                base = os.path.basename(log)
                with open(log, "rb") as f:
                    lines = f.read().split(b"\n")

                def attempt(job):
                    slot, content = job
                    # One directory per job, the log's own name in it: the
                    # tables print the file name.
                    d = os.path.join(work, str(slot))
                    os.makedirs(d, exist_ok=True)
                    path = os.path.join(d, base)
                    with open(path, "wb") as f:
                        f.write(b"\n".join(content))
                    return reader(path)

                rc, want, err = attempt((0, lines))
                if rc != 0 or not want:
                    print("%s: the whole log %s is not accepted: rc %s: %s"
                          % (name, base, rc, err.strip()), file=sys.stderr)
                    return 2

                jobs = [(i, kind, short, content) for i in data_lines(lines)
                        for kind, short, content in damages(lines, i)]
                work_items = [(n, j[3]) for n, j in enumerate(jobs, 1)]
                if reader is PARALLEL:
                    results = pool.map(attempt, work_items)
                else:
                    results = (attempt((0, c)) for _, c in work_items)

                count = dict.fromkeys(("tried", "refused", "same", "limit", "bad"), 0)
                bad = []
                for (i, kind, short, _), (rc, out, err) in zip(jobs, results):
                    count["tried"] += 1
                    if rc != 0 and isinstance(rc, int) and err.strip() and not out:
                        count["refused"] += 1
                    elif rc == 0 and out == want:
                        count["same"] += 1
                    else:
                        why = (limit_of(name, kind, lines[i], short, out, want)
                               if rc == 0 else None)
                        if why:
                            count["limit"] += 1
                            reached.add(why)
                        else:
                            count["bad"] += 1
                            bad.append((i + 1, kind, lines[i], short, rc))
                total += count["tried"]
                print("%s: %d damaged logs: %d refused, %d same figures, "
                      "%d known limit, %d FAIL"
                      % (name, count["tried"], count["refused"], count["same"],
                         count["limit"], count["bad"]))
                for no, kind, line, short, rc in bad if listing else bad[:10]:
                    failed = True
                    print("  line %d, %s, rc %s: %s\n    -> %s"
                          % (no, kind, rc, line.decode("utf-8", "replace").rstrip(),
                             "(gone)" if short is None
                             else short.decode("utf-8", "replace").rstrip()))
                failed = failed or bool(bad)
    stale = [l[:3] for l in DIGIT_LIMITS if l[:3] not in reached]
    stale += [l + ("removed line",) for l in LOST_BOARD if l + ("removed line",) not in reached]
    for limit in stale:
        failed = True
        print("FAIL: no damaged log reaches the known limit %s" % (limit,))
    print("total: %d damaged logs" % total)
    return 1 if failed else 0


def main(argv):
    ap = argparse.ArgumentParser(allow_abbrev=False, description=__doc__.split("\n")[0])
    ap.add_argument("--list", action="store_true", help="print every failing damage")
    return run(ap.parse_args(argv).list)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
