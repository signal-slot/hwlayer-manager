#!/usr/bin/env python3
"""Print the Markdown skeleton of a WP5 compositor trial record.

See wp5-trial-page-skeleton-README.md.  Python 3 standard library only;
run it as `python3 -I scripts/wp5-trial-page-skeleton.py ...`.
"""
import argparse
import datetime
import re
import sys

SLUG = re.compile(r"^[a-z0-9][a-z0-9-]*$")
NM = "<not measured>"
HEADER = ("| view | compositor: plane or renderer | advise: plane or compose "
          "| same? | kernel accepts advice (TEST_ONLY)? |")


def die(msg):
    print("wp5-trial-page-skeleton: " + msg, file=sys.stderr)
    sys.exit(2)


def check_date(s):
    if not re.fullmatch(r"\d{4}-\d{2}-\d{2}", s):
        die("--date must be YYYY-MM-DD: %r" % s)
    try:
        datetime.date.fromisoformat(s)
    except ValueError:
        die("--date is not a calendar date: %r" % s)


def blocked(board, d):
    o = []
    w = o.append
    w("# WP5 compositor trial on %s: blocked by image, %s" % (board, d))
    w("")
    w("Record of the read-only look at `%s` for the compositor trial of "
      "`docs/wp5-compositor-trial-plan.md`. No compositor was started and "
      "nothing on the board was changed. Tags: **observed %s** (board "
      "output of this look), **inferred**, **not measured**. Nothing here "
      "counts toward M1, M2 or M3." % (board, d))
    w("")
    w("## Read-only look (observed %s)" % d)
    w("")
    w("Commands, `<board>` is the ssh destination of the farm lease:")
    w("")
    w("```sh")
    w("ssh <board> 'uname -r; cat /etc/os-release'")
    w("ssh <board> 'command -v weston labwc sway; ls /usr/bin | grep -i weston'")
    w("ssh <board> 'systemctl list-unit-files | grep -i -E \"weston|seatd|wayland\"'")
    w("ssh <board> 'ls -l /dev/dri/'")
    w("```")
    w("")
    w("| Item | Value (observed %s) |" % d)
    w("| --- | --- |")
    w("| Kernel | <kernel version, or not measured> |")
    w("| Image | <image name and version, or not measured> |")
    w("| Compositor binary found | <none, or name and path> |")
    w("| Compositor units | <none, or names and states> |")
    w("| `/dev/dri` | <nodes, and who holds them, or not measured> |")
    w("")
    w("## Reason")
    w("")
    w("Blocked by image: <one or two sentences: which compositor is missing "
      "or unusable>. The plan forbids installing a package or changing the "
      "image, so the trial is not run on this board (read from source: "
      "`docs/wp5-compositor-trial-plan.md` §7 and §5.D). This is an accepted "
      "outcome of the plan.")
    w("")
    w("## State of the board")
    w("")
    w("Nothing was started, stopped or written; the board is as found "
      "(observed %s: <how that was confirmed>)." % d)
    w("")
    w("## Not measured")
    w("")
    w("- Any comparison of `advise` with a compositor on this board.")
    w("- Weston version, plane list and debugfs access (no compositor to "
      "compare with).")
    w("- Picture on a display: not captured.")
    w("")
    return "\n".join(o)


def full(board, d, scenes):
    o = []
    w = o.append
    w("# WP5 compositor trial on %s, %s" % (board, d))
    w("")
    w("Record of the compositor trial of `docs/wp5-compositor-trial-plan.md` "
      "on `%s`: per scene, the planes the compositor gave each view, what "
      "`composition_core::advise` advises for the same scene, and the "
      "kernel's TEST_ONLY verdict on the advice. Differences are reported, "
      "not graded. Tags: **observed %s** (this run), **read from source**, "
      "**inferred**, **not measured**. Nothing here counts toward M1, M2 or "
      "M3." % (board, d))
    w("")
    w("## Provenance")
    w("")
    w("Each value comes from the board or the checkout on %s; until filled "
      "it stays `not measured`." % d)
    w("")
    w("| Item | Value (observed %s) |" % d)
    w("| --- | --- |")
    w("| Commit of this repository | <commit hash, not measured> |")
    w("| Weston version (`weston --version`) | <version, not measured> |")
    w("| Kernel (`uname -r`) | <kernel version, not measured> |")
    w("| Image | <image name and version, not measured> |")
    w("")
    w("## Capability data used")
    w("")
    w("- Source of the capability data: <probe output file, or not measured> "
      "(observed %s)." % d)
    w("- Equals the repository's xcheck data for this board: "
      "<yes or no, not measured>. If no, stop: `advise` on wrong data "
      "proves nothing (plan §8).")
    w("- Xcheck file: <path under `crates/composition-fake/tests/data/`>.")
    w("")
    w("## Scenes")
    w("")
    for s in scenes:
        w("### Scene %s" % s)
        w("")
        w("Observed %s unless marked otherwise." % d)
        w("")
        w("- Scene file: `crates/composition-fake/tests/data/trial-scenes/%s*` "
          "(<exact file name>)." % (s if s != "<scene>" else "<scene>"))
        w("- Source of the compositor's assignment: <DRM state dump, or "
          "Weston debug output, or both>.")
        w("- State dump 1: `<file name>`, taken %s." % d)
        w("- State dump 2: `<file name>`, taken a few seconds later.")
        w("- The two dumps agree: <yes or no, not measured>. If no, the "
          "scene is dropped, not guessed (plan §5.B.4).")
        w("- Advice: `<trial_advise output file>`.")
        w("")
        w(HEADER)
        w("|---|---|---|---|---|")
        w("| <view> | <plane id or renderer> | <plane id or compose> "
          "| <yes or no> | <yes, no or not run> |")
        w("")
        w("- TEST_ONLY result: <accepted, refused with errno, or not run>. "
          "A plane that advise assigns and the kernel refuses is a finding "
          "for the engine's capability data.")
        w("- Buffer metadata matches the real client buffers: "
          "<yes or no, not measured>; the TEST_ONLY check uses harness "
          "buffers of the same size and format.")
        w("")
    w("## Commands")
    w("")
    w("`<board>` is the only host placeholder; each command gets its exit "
      "status (observed %s)." % d)
    w("")
    w("```sh")
    w("ssh <board> 'weston --version'")
    w("ssh <board> 'cat /sys/kernel/debug/dri/*/state'    # exit: <status>")
    w("ssh <board> 'systemctl start weston'               # exit: <status>")
    w("ssh <board> 'systemctl stop weston'                # exit: <status>")
    w("```")
    w("")
    w("Weston's unit and configuration were not edited. Extra commands: "
      "<list, or none>.")
    w("")
    w("## Unit states before and after")
    w("")
    w("| Unit | Before (observed %s) | After (observed %s) |" % (d, d))
    w("| --- | --- | --- |")
    for u in ("weston", "seatd-weston", "weston-graphical-session"):
        w("| `%s` | <state and enablement> | <state and enablement> |" % u)
    w("")
    w("- Units back exactly as found: <SAME or the diff, not measured>.")
    w("- Holders of `/dev/dri` before and after: <list, not measured>.")
    w("- Files left under `/tmp` on the board: <none, or list>.")
    w("")
    w("## Display capture")
    w("")
    w("not captured. (Change this line only if a KVM or camera picture shows "
      "the scene, and name the file.)")
    w("")
    w("## Not measured")
    w("")
    w("- Anything about scenes, boards or Weston versions other than those "
      "above.")
    w("- Timing, power and image quality.")
    w("- Whether the scene metadata matches other client buffers than the "
      "ones used.")
    w("- <anything else not done in this run>")
    w("")
    return "\n".join(o)


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--board", required=True, help="board slug, e.g. nanopc-t6")
    ap.add_argument("--date", required=True, help="YYYY-MM-DD")
    ap.add_argument("--scene", action="append", default=[], metavar="NAME",
                    help="scene name (repeatable)")
    ap.add_argument("--blocked-by-image", action="store_true",
                    help="short form: read-only look and reason")
    a = ap.parse_args()
    if not SLUG.match(a.board):
        die("--board must be a lowercase slug: %r" % a.board)
    check_date(a.date)
    for s in a.scene:
        if not SLUG.match(s.lower()) and not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_.-]*", s):
            die("--scene must be a plain name: %r" % s)
    if a.blocked_by_image:
        if a.scene:
            die("--scene does not combine with --blocked-by-image")
        sys.stdout.write(blocked(a.board, a.date))
    else:
        sys.stdout.write(full(a.board, a.date, a.scene or ["<scene>"]))


if __name__ == "__main__":
    main()
