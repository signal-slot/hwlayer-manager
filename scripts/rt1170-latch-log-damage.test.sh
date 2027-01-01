#!/bin/sh
# Damages every line of a synthetic eLCDIF latch-probe log (removed, doubled,
# swapped, cut, one digit removed or changed) and checks that
# rt1170-latch-report.py never prints a wrong figure, apart from the limits in
# rt1170-latch-log-damage-README.md. The logs are made up from the app's printk
# formats: nothing here says anything about hardware. Arguments are passed on
# (--list).
set -u

here=$(cd "$(dirname "$0")" && pwd)
dir=$(mktemp -d) || exit 1
trap 'rm -rf "$dir"' EXIT

if ! python3 -I "$here/rt1170-latch-log-damage.py" "$here/rt1170-latch-report.py" \
    "$here/../tests/board/rt1170_latch_probe/src/main.c" "$dir" "$@"; then
    echo "rt1170-latch-log-damage.test: failed" >&2
    exit 1
fi
echo "rt1170-latch-log-damage.test: all tests passed"
