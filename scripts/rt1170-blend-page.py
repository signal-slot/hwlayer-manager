#!/usr/bin/env python3
"""Draft the dated page of an RT1170 blend-bench run from its console log.

Usage: rt1170-blend-page.py --date YYYY-MM-DD --revision A|B --commit HASH CONSOLE_LOG

Prints docs/rt1170-blend-bench-<date>.md on stdout. Every figure comes from
extract.sh, precompose-bench-summary.py and rt1170-blend-bench-report.py, run as
child processes. Writes only temporary files. Exit 0: page printed; 1: the log
is refused (reason on stderr, nothing on stdout); 2: usage or read error. See
rt1170-blend-page-README.md.
"""
import argparse
import datetime
import os
import re
import subprocess
import sys
import tempfile

PROG = "rt1170-blend-page"
HERE = os.path.dirname(os.path.abspath(__file__))
EXTRACT = os.path.join(HERE, "..", "tests", "board", "rt1170_blend_bench", "host", "extract.sh")
SUMMARY = os.path.join(HERE, "precompose-bench-summary.py")
REPORT = os.path.join(HERE, "rt1170-blend-bench-report.py")
REDACT = os.path.join(HERE, "redact-board-log.sh")
SECRETS = os.path.join(HERE, "check-no-board-secrets.sh")


class Bad(Exception):
    pass


def run(argv):
    env = dict(os.environ, LC_ALL="C", PYTHONIOENCODING="utf-8")
    p = subprocess.run(argv, stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=env)
    return (p.returncode, p.stdout.decode("utf-8", "replace"),
            p.stderr.decode("utf-8", "replace"))


def write(path, data):
    with open(path, "wb") as f:
        f.write(data)
    return path


def private_lines(data, work):
    """Line numbers that redact-board-log.sh would change or that
    check-no-board-secrets.sh reports. Neither tool's text is passed on."""
    # The checker's per-line opt-outs are for repository files, not for logs.
    data = re.sub(rb"secrets-ok|secrets-check: allow", b"-", data).replace(b"\r", b"")
    found = set()

    # NUL bytes can split a value: look with them deleted and read as a space.
    for nul in (b"", b" "):
        plain = data.replace(b"\0", nul)
        path = write(os.path.join(work, "redact.log"), plain)
        p = subprocess.run(["sh", REDACT, path], stdout=subprocess.PIPE,
                           stderr=subprocess.PIPE, env=dict(os.environ, LC_ALL="C"))
        before = plain.split(b"\n")
        after = p.stdout.split(b"\n")
        if before[-1] == b"":
            before.pop()
        if after[-1] == b"":
            after.pop()
        if p.returncode != 0 or len(before) != len(after):
            raise Bad("redact-board-log.sh did not run; the log is not checked")
        found.update(n for n, (a, b) in enumerate(zip(before, after), 1) if a != b)

    # A neutral name: the checker exempts some paths from its scan.
    path = write(os.path.join(work, "secrets.log"), data)
    rc, out, err = run(["sh", SECRETS, "--", path])
    hits = [int(n) for n in re.findall(
        r"^[^:\n]+: " + re.escape(path) + r":([0-9]+):", out + "\n" + err, re.M)]
    if rc not in (0, 1) or (rc == 1) != bool(hits):
        raise Bad("check-no-board-secrets.sh did not run; the log is not checked")
    found.update(hits)
    return sorted(found)


def child(argv, name, copy, shown):
    rc, out, err = run(argv)
    if rc != 0:
        reason = err.strip().replace(copy, shown) or "exit %d, no reason given" % rc
        raise Bad("%s refused the log:\n%s" % (name, reason))
    return out.rstrip("\n")


def raw_block(data):
    """The log as a fenced block. CRs are dropped and other control bytes are
    written as \\xNN, so that the page stays a text file."""
    text = data.decode("utf-8", "replace").replace("\r", "")
    text = re.sub(r"[\x00-\x08\x0b-\x1f\x7f]", lambda m: "\\x%02x" % ord(m.group()), text)
    longest = max((len(t) for t in re.findall(r"`+", text)), default=0)
    fence = "`" * max(3, longest + 1)
    return "%s\n%s\n%s" % (fence + "text", text.rstrip("\n"), fence)


def page(data, shown, date, revision, commit, work):
    lines = private_lines(data, work)
    if lines:
        raise Bad("%s: a device path, address, serial number, host name or login "
                  "on line %s; redact the log (scripts/redact-board-log.sh) and "
                  "check it" % (shown, ", ".join(map(str, lines))))

    copy = write(os.path.join(work, "console.log"), data)
    # extract.sh wants a time of day, which is not known: a midnight placeholder
    # goes in and is taken out of the summary's caption again.
    stamp = date + "T00:00:00Z"
    bench = child(["sh", EXTRACT, copy, stamp], "extract.sh", copy, shown)
    bench_path = write(os.path.join(work, "bench.log"), (bench + "\n").encode("utf-8"))
    summary = child([sys.executable, "-I", SUMMARY, bench_path],
                    "precompose-bench-summary.py", bench_path, "extracted lines of " + shown)
    summary = summary.replace("observed " + stamp, "observed " + date)
    report = child([sys.executable, "-I", REPORT, copy],
                   "rt1170-blend-bench-report.py", copy, shown)

    if not report.startswith("Table: RT1170 blend-bench run facts"):
        raise Bad("%s: not a blend-bench log; this page is for rt1170_blend_bench only" % shown)
    board = re.search(r"^\| board target \| `([^`]*)` \|$", report, re.M)
    soc = re.search(r"^\| soc \| (.*) \|$", report, re.M)
    if not board or not soc:
        raise Bad("rt1170-blend-bench-report.py printed no board target or soc row")
    board, soc = board.group(1), soc.group(1)
    if not board.startswith("mimxrt1170_evk"):
        raise Bad("%s: board target %s is not mimxrt1170_evk: not a run on the RT1170 board"
                  % (shown, board))
    named = re.match(r"mimxrt1170_evk@([^/]+)", board)
    if named and named.group(1) != revision:
        raise Bad("%s: the log's board target is revision %s, --revision is %s"
                  % (shown, named.group(1), revision))

    return "\n".join([
        "# RT1170 blend-bench run, %s" % date,
        "",
        "**Portability and timing evidence only.** It never counts toward M1 to M3, and",
        "it does not choose the M3-06 third target; that is the owner's decision.",
        "",
        "Draft printed by [`scripts/rt1170-blend-page.py`](../scripts/rt1170-blend-page-README.md).",
        "Replace every `TO FILL` line before this page is committed.",
        "",
        "Tags: `observed %s` (from the board's console log of that day), `given`" % date,
        "(an argument of the script, not read from the log).",
        "",
        "## Board and build",
        "",
        "- Board target of the build: `%s` (observed %s)." % (board, date),
        "- SoC label of the build: %s (observed %s)." % (soc, date),
        "- Board revision: %s (given)." % revision,
        "- Commit the image was built from: `%s` (given)." % commit,
        "- TO FILL: panel (attached or not, which one), observed with its date.",
        "- TO FILL: flash or load path (flash image or RAM image, probe, tool).",
        "- TO FILL: console kind (which UART or USB serial, no device path).",
        "- TO FILL: what the camera saw, observed with its date.",
        "",
        "## Blend time, summary",
        "",
        "Figures: observed %s. `ns/frame` is one blend call." % date,
        "",
        summary,
        "",
        "## Core clock, memory and cycles",
        "",
        "Figures: observed %s. The memory of each case is in the `dst mem`," % date,
        "`src mem` and `map mem` columns.",
        "",
        report,
        "",
        "## Raw console log",
        "",
        "Observed %s. Carriage returns are left out and other control bytes are" % date,
        "written as `\\xNN`. `date=@DATE@` is the app's placeholder.",
        "",
        raw_block(data),
    ])


def real_date(text):
    if re.fullmatch(r"[0-9]{4}-[0-9]{2}-[0-9]{2}", text):
        try:
            datetime.date(*map(int, text.split("-")))
            return text
        except ValueError:
            pass
    raise argparse.ArgumentTypeError("not a YYYY-MM-DD calendar date: %r" % text)


def commit_hash(text):
    if re.fullmatch(r"[0-9a-f]{7,40}", text):
        return text
    raise argparse.ArgumentTypeError("not a commit hash (7 to 40 hex digits): %r" % text)


def main(argv):
    ap = argparse.ArgumentParser(prog=PROG + ".py", allow_abbrev=False,
                                 description="Draft the dated page of an RT1170 blend-bench run.")
    ap.add_argument("--date", required=True, type=real_date, help="date of the run, YYYY-MM-DD")
    ap.add_argument("--revision", required=True, choices=("A", "B"), help="board revision")
    ap.add_argument("--commit", required=True, type=commit_hash, help="commit of the image")
    ap.add_argument("log", metavar="CONSOLE_LOG")
    args = ap.parse_args(argv)  # exits 2 on a usage error
    try:
        with open(args.log, "rb") as f:
            data = f.read()
    except OSError as e:
        print("%s: %s" % (PROG, e), file=sys.stderr)
        return 2
    try:
        with tempfile.TemporaryDirectory(prefix=PROG + ".") as work:
            text = page(data, args.log, args.date, args.revision, args.commit, work)
    except Bad as e:
        print("%s: %s" % (PROG, e), file=sys.stderr)
        return 1
    except OSError as e:
        print("%s: %s" % (PROG, e), file=sys.stderr)
        return 2
    sys.stdout.buffer.write((text + "\n").encode("utf-8"))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
