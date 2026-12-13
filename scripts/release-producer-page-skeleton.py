#!/usr/bin/env python3
"""Print the Markdown skeleton of a dated release-producer board page.

See release-producer-page-skeleton-README.md.  Python 3 standard library only;
run it as `python3 -I scripts/release-producer-page-skeleton.py ...`.
"""
import argparse
import datetime
import re
import sys

SLUG = re.compile(r"^[a-z0-9][a-z0-9-]*$")
KV = re.compile(r"^\s*([A-Za-z_][A-Za-z0-9_.-]*)=(\S*)\s*$")


def die(msg):
    print("release-producer-page-skeleton: " + msg, file=sys.stderr)
    sys.exit(2)


def check_date(s):
    if not re.fullmatch(r"\d{4}-\d{2}-\d{2}", s):
        die("--date must be YYYY-MM-DD: %r" % s)
    try:
        datetime.date.fromisoformat(s)
    except ValueError:
        die("--date is not a calendar date: %r" % s)


def fence_for(text):
    n = 3
    while re.search("^ *" + "`" * n, text, re.M):
        n += 1
    return "`" * n


def relabel_baseline(text):
    # check-fence-board-page.sh counts every RELEASE_PRODUCER_VERDICT <status>
    # <reason> line and rejects a page with more than one; the baseline
    # verdict keeps its information under another label.
    return re.sub(r"RELEASE_PRODUCER_VERDICT(?=\s+(?:PASS|FAIL|BLOCKED)\b)",
                  "baseline verdict", text)


def relabel_verdict(text):
    return re.sub(r"RELEASE_PRODUCER_VERDICT(?=\s+(?:PASS|FAIL|BLOCKED)\b)",
                  "verdict", text)


def render(board, soc, date, raw_dir, summary, pending=False, baseline=None):
    raw = raw_dir.strip("/")
    out = []
    w = out.append
    if pending:
        w("# Pending release-fence producer run on %s (%s), observed %s"
          % (board, soc, date))
    else:
        w("# Release-fence producer run on %s (%s), observed %s" % (board, soc, date))
    w("")
    w("Run of the external-producer release-fence path (X-10 item (4)) on one "
      "board: `drm-harness --producers external` sends the `OUT_FENCE_PTR` "
      "sync_file with the Released message as `SCM_RIGHTS`, and the producer "
      "waits for it to become readable before it draws into that buffer "
      "again. All figures below are observed %s. This is portability "
      "evidence only: it claims nothing about M1, M2 or M3." % date)
    w("")
    w("Evidence directory: [`%s/`](%s/)." % (raw, raw))
    w("")
    w("## What was run")
    w("")
    w("Command on the board, observed %s (fill in the exact line and exit "
      "code):" % date)
    w("")
    w("```sh")
    if pending:
        w("./drm-harness --producers external --early-release <scenario and arguments>")
    else:
        w("./drm-harness --producers external <scenario and arguments>")
    w("```")
    w("")
    if pending:
        w("")
        w("`--early-release` sends `Released` with its release fence right "
          "after the replacing commit returns, before the latch, so the "
          "producer may have to wait on a fence that has not signalled yet.")
        w("")
    w("- Exit code: <exit code>")
    w("- Commit: <commit hash>, built with `scripts/cross-aarch64.sh` "
      "(<binary size> bytes)")
    w("")
    w("## Environment")
    w("")
    w("| Item | Value |")
    w("| --- | --- |")
    w("| Board | %s (%s) |" % (board, soc))
    w("| Kernel version | <kernel version>, observed %s |" % date)
    w("| DRM driver | <driver name>, observed %s |" % date)
    w("| Card and output | <card node>, <connector> connected, observed %s |"
      % date)
    w("| `fence-caps` | `OUT_FENCE_PTR` <yes or no> on the CRTC used, "
      "observed %s |" % date)
    w("| Display stack | stopped and restored with `scripts/display-guard.sh`; "
      "<guard lines>, observed %s |" % date)
    w("")
    w("## Observed figures")
    w("")
    kv = []
    verdict = None
    if summary is not None:
        for line in summary.splitlines():
            if verdict is None and (line.startswith("verdict")
                                    or line.startswith("RELEASE_PRODUCER_VERDICT")):
                verdict = line.rstrip()
            m = KV.match(line)
            if m:
                kv.append((m.group(1), m.group(2)))
            elif line.startswith("release_producer_summary "):
                for tok in line.split()[1:]:
                    k, sep, v = tok.partition("=")
                    if sep and re.fullmatch(r"[A-Za-z_][A-Za-z0-9_.-]*", k):
                        kv.append((k, v))
    w("Counts from the run summary, observed %s." % date)
    w("")
    w("| Figure | Value | Observed |")
    w("| --- | --- | --- |")
    if kv:
        for k, v in kv:
            w("| `%s` | `%s` | observed %s |" % (k, v, date))
    else:
        for k in ("fences_sent", "fences_received", "fences_signalled_before_redraw",
                  "buffers_with_two_fences"):
            w("| `%s` | <count> | observed %s |" % (k, date))
    if pending:
        for k in ("received_pending_on_receipt", "waits_on_pending",
                  "pending_wait_us_max", "pending_wait_us_median"):
            if not any(kk == k for kk, _ in kv):
                w("| `%s` | <count, or not measured> | observed %s |" % (k, date))
    w("")
    w("Producer lines `release_fence` and `release_fence_wait`: <how many, "
      "any wait that ran to its limit>, observed %s." % date)
    w("")
    if summary is not None:
        f = fence_for(summary)
        w("Summary output, verbatim (observed %s):" % date)
        w("")
        w(f)
        w(summary.rstrip("\n"))
        w(f)
        w("")
    if baseline is not None:
        b = relabel_baseline(baseline)
        f = fence_for(b)
        w("Baseline run without `--early-release`, same board, summary "
          "verbatim (observed %s; its verdict line is relabelled `baseline "
          "verdict` so that the page keeps one RELEASE_PRODUCER_VERDICT "
          "line):" % date)
        w("")
        w(f)
        w(b.rstrip("\n"))
        w(f)
        w("")
    w("## Verdict")
    w("")
    if verdict is not None:
        w("From the summary, observed %s:" % date)
        w("")
        # The verbatim block above already holds the one counted
        # RELEASE_PRODUCER_VERDICT line; the quote uses the plain label.
        w("> `%s`" % relabel_verdict(verdict.replace("`", "'")))
        if "BLOCKED" in verdict:
            w("")
            w("The run was BLOCKED: no verdict on the release-fence path "
              "follows from it. State the reason: <reason>.")
    else:
        w("<PASS, FAIL or BLOCKED, with one sentence on why>, observed %s."
          % date)
    w("")
    w("## What this does not show")
    w("")
    w("- This is portability evidence only. It claims nothing about M1, M2 "
      "or M3.")
    w("- One board, one run, one kernel; nothing about other boards, other "
      "kernels or other frame counts.")
    w("- Not measured: latency under load, picture on screen (no camera or "
      "KVM), any output other than the one used.")
    w("- Not measured: the order inside the kernel of fence signal and "
      "page flip.")
    w("")
    w("## Raw files")
    w("")
    w("Directory [`%s/`](%s/):" % (raw, raw))
    w("")
    w("| File | What |")
    w("| --- | --- |")
    w("| `fence-caps.txt` | `drm-harness fence-caps` output, exit code last line |")
    w("| `run-output.txt` | the run's output, summary and exit code last line |")
    w("| `dmesg.txt` | new kernel messages during the run |")
    w("| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls -la /tmp` before "
      "and after the run |")
    w("")
    return "\n".join(out)


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--board", required=True, help="board slug, e.g. rpi4")
    ap.add_argument("--soc-label", required=True, help="e.g. 'BCM2711, vc4'")
    ap.add_argument("--date", required=True, help="YYYY-MM-DD")
    ap.add_argument("--raw-dir", required=True,
                    help="raw directory, relative to docs/fences")
    ap.add_argument("--pending", action="store_true",
                    help="page of an --early-release run (pending-on-receipt counts)")
    ap.add_argument("--summary", help="file with release-producer-summary.py output")
    ap.add_argument("--baseline", help="summary of the baseline run (no --early-release); "
                    "its RELEASE_PRODUCER_VERDICT line is shown as 'baseline verdict'")
    a = ap.parse_args()
    if not SLUG.match(a.board):
        die("--board must be a lowercase slug: %r" % a.board)
    check_date(a.date)
    if not a.soc_label.strip() or "\n" in a.soc_label:
        die("--soc-label must be one non-empty line")
    if not a.raw_dir.strip("/") or a.raw_dir.startswith("/") or ".." in a.raw_dir.split("/"):
        die("--raw-dir must be a relative path below docs/fences")
    summary = None
    if a.summary:
        try:
            with open(a.summary, encoding="utf-8", errors="replace") as fh:
                summary = fh.read()
        except OSError as e:
            die("cannot read --summary: %s" % e.strerror)
    baseline = None
    if a.baseline:
        try:
            with open(a.baseline, encoding="utf-8", errors="replace") as fh:
                baseline = fh.read()
        except OSError as e:
            die("cannot read --baseline: %s" % e.strerror)
    sys.stdout.write(render(a.board, a.soc_label.strip(), a.date, a.raw_dir, summary,
                            a.pending, baseline))


if __name__ == "__main__":
    main()
