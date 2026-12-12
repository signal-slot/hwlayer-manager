#!/usr/bin/env python3
"""am62p-r5f-board-report-skeleton: draft one of three dated AM62P R5F board reports.

Usage:
  python3 -I scripts/am62p-r5f-board-report-skeleton.py KIND --date YYYY-MM-DD [--runs N]

  KIND   readiness          docs/fences/am62p-r5f-readiness-<date>.md
         exit-paths         docs/am62p-r5f-exit-paths-run-report-<date>.md
         linkprobe-repeat   docs/am62p-r5f-link-probe-repeat-run-report-<date>.md
  --date the date of the board session (YYYY-MM-DD, a real calendar date).
  --runs number of runs: readiness at least 3 (default 3), linkprobe-repeat
         at least 5 (default 5); not accepted for exit-paths.

Prints Markdown on stdout.  Writes no file, reads no file, touches no device.
Every value is a `<FILL: ...>` placeholder; nothing is invented.  Exit 0 printed,
2 usage error.  Standard library only.  See am62p-r5f-board-report-skeleton-README.md.
"""

import argparse
import datetime
import sys

TOOL = "am62p-r5f-board-report-skeleton.py"
MIN_RUNS = {"readiness": 3, "linkprobe-repeat": 5}


def fail(msg):
    sys.stderr.write("%s: %s\n" % (TOOL, msg))
    raise SystemExit(2)


def fill(what):
    return "<FILL: %s>" % what


def legend(date):
    return [
        "Tags: observed YYYY-MM-DD (measured on the board that day), read from source, inferred.",
        "Every figure of this report is tagged observed %s or it is not a figure." % date,
        "Placeholders are written `<FILL: ...>`; replace every one, delete this line, and",
        "run the checkers named in the README before the report is cited.",
        "",
    ]


def final_section():
    return [
        "## Torizon check after the last action",
        "",
        "Output of `scripts/am62p-torizon-check.sh`, run after the last action of the",
        "session (the board is back on its Torizon boot chain, owner rule).  A `BOOT_ID`",
        "line, if kept, reads `BOOT_ID <omitted>`.  The block ends on the bare",
        "`TORIZON UP` line and nothing follows it.",
        "",
        "```",
        fill("TORIZON UP"),
        "```",
    ]


def readiness(date, runs):
    o = []
    o += ["# AM62P R5F readiness wait on the board, %s" % date, ""]
    o += legend(date)
    o += [
        "## Setup",
        "",
        "- Image: tests/board/am62p_r5f_readiness, built like the link probe (observed %s): %s" % (date, fill("west build command and exit status")),
        "- Run through scripts/am62p-r5f-run.sh (observed %s): %s" % (date, fill("exit status per run")),
        "- Cycle counter: R5F PMU cycle counter, flag set to wait return (read from source: docs/am62p-r5f-cycle-counter-source.md); clock %s" % fill("R5F clock in MHz, from the log"),
        "- Flag set from: %s" % fill("timer ISR or second thread"),
        "",
        "## Not measured",
        "",
        "Not measured in this report: real DMA-done interrupts (the flag is set by a",
        "timer ISR or a second thread, never by a DSS or DMA completion), the display",
        "path, and anything that would count toward M3.  No M3 scene ran.",
        "",
    ]
    for n in range(1, runs + 1):
        o += [
            "## Run %d" % n,
            "",
            "Console log of run %d, observed %s:" % (n, date),
            "",
            "```",
            "SCENE ready: %s" % fill("the SCENE line of the ready case"),
            "SCENE failed: %s" % fill("the SCENE line of the failed case"),
            "SCENE timeout: %s" % fill("the SCENE line of the timeout case"),
            "RESULT %s" % fill("PASS or FAIL, as printed"),
            "```",
            "",
            "| Case | Flag set to wait return | Tag |",
            "| --- | --- | --- |",
            "| ready | %s cycles | observed %s |" % (fill("n"), date),
            "| failed | %s cycles | observed %s |" % (fill("n"), date),
            "| timeout | %s cycles | observed %s |" % (fill("n"), date),
            "",
        ]
    o += [
        "## Spread over the runs",
        "",
        "- ready: min %s cycles, max %s cycles over %d runs, observed %s" % (fill("n"), fill("n"), runs, date),
        "- Reading: %s (inferred)" % fill("what the spread says, or nothing"),
        "",
    ]
    return o + final_section()


EXIT_CASES = [
    ("Exit 4", "how it was caused safely, from docs/am62p-r5f-exit-paths-source.md"),
    ("Exit 129 (SIGHUP)", "signal sent to which process, and when"),
    ("Exit 130 (SIGINT)", "signal sent to which process, and when"),
    ("Exit 143 (SIGTERM)", "signal sent to which process, and when"),
    ("Failed unbind", "which stop-file line, and what the board printed"),
    ("`--timeout` expiry", "the timeout value and what the board printed"),
]


def exit_paths(date):
    o = ["# am62p-r5f-run.sh exit paths on the board, %s" % date, ""]
    o += legend(date)
    o += [
        "Each section below is one exit never seen on the board before",
        "(docs/am62p-r5f-unbind-run-report-2026-12-12.md).  Its result line reads",
        "`observed %s` with the evidence, or `not caused: <reason>`; nothing else." % date,
        "",
    ]
    for title, how in EXIT_CASES:
        o += [
            "## %s" % title,
            "",
            "- Result: %s" % fill("`observed %s` or `not caused: reason`" % date),
            "- Command and exit status: %s" % fill("the run-script command line (no address) and the status it returned"),
            "- How it was caused: %s" % fill(how),
            "- Message printed: %s" % fill("the script's message, or none"),
            "- Board state afterwards: %s" % fill("remoteproc state, firmware restored or not"),
            "",
        ]
    o += [
        "## Fixes",
        "",
        "- Script bugs found: %s" % fill("none, or the fix and its test in scripts/am62p-r5f-run.test.sh"),
        "",
    ]
    return o + final_section()


def linkprobe(date, runs):
    o = ["# M3-03 link probe, repeat runs on the board, %s" % date, ""]
    o += legend(date)
    o += [
        "Addendum to docs/am62p-r5f-link-probe-run-report-2026-12-12.md: the same image,",
        "%d more runs, to see how often scene 10 sees a mid-write (read from source:" % runs,
        "docs/am62p-r5f-scene10-mid-write-source.md).  The link probe has no display; the stub",
        "hardware layer is the one under test.",
        "",
        "## Per-run scene 10 mid-write count",
        "",
        "Counts read off each run's console log, observed %s." % date,
        "",
        "| Run | RESULT | Scene 10 mid-write count | Tag |",
        "| --- | --- | --- | --- |",
    ]
    for n in range(1, runs + 1):
        o.append("| %d | %s | %s | observed %s |" % (n, fill("PASS or FAIL"), fill("count"), date))
    o += [
        "",
        "Runs with a mid-write: %s of %d, observed %s." % (fill("n"), runs, date),
        "",
        "## Not measured",
        "",
        "Not measured: display, real DMA-done interrupts, and anything counting toward M3.",
        "",
    ]
    return o + final_section()


def main(argv):
    p = argparse.ArgumentParser(prog=TOOL, add_help=False)
    p.add_argument("kind", choices=["readiness", "exit-paths", "linkprobe-repeat"])
    p.add_argument("--date", required=True)
    p.add_argument("--runs", type=int)
    try:
        a = p.parse_args(argv)
    except SystemExit:
        raise SystemExit(2)
    try:
        d = datetime.datetime.strptime(a.date, "%Y-%m-%d").date()
    except ValueError:
        fail("--date must be a real YYYY-MM-DD date")
    if d.isoformat() != a.date:
        fail("--date must be a real YYYY-MM-DD date")
    if a.kind == "exit-paths":
        if a.runs is not None:
            fail("--runs does not apply to exit-paths")
        out = exit_paths(a.date)
    else:
        runs = a.runs if a.runs is not None else MIN_RUNS[a.kind]
        if runs < MIN_RUNS[a.kind]:
            fail("%s needs --runs of at least %d" % (a.kind, MIN_RUNS[a.kind]))
        out = readiness(a.date, runs) if a.kind == "readiness" else linkprobe(a.date, runs)
    sys.stdout.write("\n".join(out) + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
