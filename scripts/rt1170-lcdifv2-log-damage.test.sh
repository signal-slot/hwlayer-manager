#!/bin/sh
# Damages every line of an LCDIFv2 latch-probe log (removed, doubled, swapped,
# cut, one digit lost) and checks that rt1170-lcdifv2-report.py never prints a
# wrong figure, apart from the limits in rt1170-lcdifv2-log-damage-README.md.
# The log is an EMULATOR's, and two forms of it are made up: nothing here says
# anything about hardware. Arguments are passed on (--list).
set -u

here=$(cd "$(dirname "$0")" && pwd)
# The newest committed QEMU log.
log=
for f in "$here"/../tests/board/mps2_an500_lcdifv2_latch_probe/qemu-run-*.txt; do
    [ -f "$f" ] && log=$f
done
[ -n "$log" ] || { echo "rt1170-lcdifv2-log-damage.test: no qemu-run-*.txt" >&2; exit 1; }
dir=$(mktemp -d) || exit 1
trap 'rm -rf "$dir"' EXIT

if ! python3 -I "$here/rt1170-lcdifv2-log-damage.py" "$here/rt1170-lcdifv2-report.py" \
    "$log" "$dir" "$@"; then
    echo "rt1170-lcdifv2-log-damage.test: failed" >&2
    exit 1
fi
echo "rt1170-lcdifv2-log-damage.test: all tests passed"
