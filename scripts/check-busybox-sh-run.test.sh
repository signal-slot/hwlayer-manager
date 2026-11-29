#!/bin/sh
# Host test: the board-side AM62P scripts parse (busybox sh -n) and run their
# device-free usage path under a real busybox sh. No device, no ssh, no network,
# nothing under /sys or /dev is touched. The test downloads and installs nothing.
#
# busybox is looked up as: $BUSYBOX, `command -v busybox`, then any file named
# busybox under $CONNECTED_DEPS_DIR. None found: prints "SKIP: no busybox", exit 0.
# Exit: 0 PASS or SKIP, 1 FAIL.
#
# Usage paths run with PATH set to a temp dir of busybox applet symlinks only,
# so an applet the script needs but busybox lacks shows up as "not found".
# A path fails on 'not found', 'syntax error' or 'unknown option' in its output
# or on an unexpected exit status.
#
# XFAIL: a script with a real busybox incompatibility goes in $xfail as
# "name # construct". It is then expected to fail (report as XFAIL, not FAIL);
# if it passes, that is reported as FAIL so the entry gets removed.
xfail=''

here=$(cd "$(dirname "$0")" && pwd)

# Same list as scripts/check-busybox-sh.sh (copied: it does not expose a variable).
scripts="am62p-state-snapshot.sh am62p-torizon-check.sh am62p-board-info.sh am62p-r5f-run.sh am62p-dss-regdump.sh"

# Device-free usage path per script: "name|expected exit|args". Scripts not
# listed here (am62p-dss-regdump.sh has no usage path) are only parsed.
# state-snapshot, torizon-check and r5f-run print usage and exit 2 with no
# arguments (torizon-check runs with AM62P_SSH_DEST unset, so no ssh is run).
runs='am62p-state-snapshot.sh|2|
am62p-torizon-check.sh|2|
am62p-board-info.sh|0|--help
am62p-r5f-run.sh|2|'

bb=${BUSYBOX:-}
[ -n "$bb" ] || bb=$(command -v busybox 2>/dev/null)
if [ -z "$bb" ] && [ -n "${CONNECTED_DEPS_DIR:-}" ] && [ -d "$CONNECTED_DEPS_DIR" ]; then
    # shallow: the deps dir can hold large source trees
    bb=$(find "$CONNECTED_DEPS_DIR" -maxdepth 4 -type f -name busybox 2>/dev/null | head -n 1)
fi
if [ -z "$bb" ] || [ ! -x "$bb" ]; then
    echo "SKIP: no busybox"
    exit 0
fi
case $bb in /*) ;; *) bb=$(cd "$(dirname "$bb")" && pwd)/$(basename "$bb") ;; esac

tmp=$(mktemp -d "${TMPDIR:-/tmp}/bbrun.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT INT TERM
mkdir "$tmp/bin" "$tmp/cwd"
for a in $("$bb" --list 2>/dev/null); do
    ln -s "$bb" "$tmp/bin/$a"
done

echo "busybox: $("$bb" 2>&1 | head -n 1)"
fails=0
for s in $scripts; do
    f=$here/$s
    if [ ! -f "$f" ]; then
        echo "SKIP: $s missing"
        continue
    fi
    bad=
    if ! out=$("$bb" sh -n "$f" 2>&1); then
        bad="sh -n failed: $out"
    fi
    spec=$(echo "$runs" | grep "^$s|")
    if [ -z "$bad" ] && [ -n "$spec" ]; then
        want=$(echo "$spec" | cut -d'|' -f2)
        args=$(echo "$spec" | cut -d'|' -f3)
        # shellcheck disable=SC2086
        out=$(cd "$tmp/cwd" && env -u AM62P_SSH_DEST PATH="$tmp/bin" "$bb" sh "$f" $args 2>&1 </dev/null)
        rc=$?
        if echo "$out" | grep -i -E 'not found|syntax error|unknown option' >/dev/null; then
            bad="usage path: $(echo "$out" | grep -i -E 'not found|syntax error|unknown option' | head -n 1)"
        elif [ "$rc" -ne "$want" ]; then
            bad="usage path exit $rc, expected $want"
        fi
    fi
    note=$(echo "$xfail" | grep "^$s " | head -n 1)
    if [ -n "$bad" ] && [ -n "$note" ]; then
        echo "XFAIL: $s (${note#*# }): $bad"
    elif [ -n "$bad" ]; then
        echo "FAIL: $s: $bad"
        fails=$((fails + 1))
    elif [ -n "$note" ]; then
        echo "FAIL: $s: listed as expected failure but passes"
        fails=$((fails + 1))
    else
        echo "PASS: $s"
    fi
done

if [ "$fails" -eq 0 ]; then
    echo PASS
    exit 0
fi
echo "FAIL: $fails script(s)"
exit 1
