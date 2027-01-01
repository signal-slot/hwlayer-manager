#!/bin/sh
# Damages every line of eLCDIF underflow probe logs (removed, doubled, swapped,
# cut, one digit lost) and checks that rt1170-elcdif-underflow-report.py never
# prints a wrong figure, apart from the limits in
# rt1170-elcdif-underflow-log-damage-README.md. Two logs are SYNTHETIC and one
# is an EMULATOR's: nothing here says anything about hardware. Arguments are
# passed on (--list).
set -u

here=$(cd "$(dirname "$0")" && pwd)
board=$here/../tests/board
# The newest committed QEMU log.
log=
for f in "$board"/mps2_an500_elcdif_underflow_probe/qemu-run-*.txt; do
    [ -f "$f" ] && log=$f
done
[ -n "$log" ] || { echo "rt1170-elcdif-underflow-log-damage.test: no qemu-run-*.txt" >&2; exit 1; }
dir=$(mktemp -d) || exit 1
trap 'rm -rf "$dir"' EXIT

if ! python3 -I "$here/rt1170-elcdif-underflow-log-damage.py" \
    "$here/rt1170-elcdif-underflow-report.py" \
    "$board/rt1170_elcdif_underflow_probe/src/main.c" "$log" "$dir" "$@"; then
    echo "rt1170-elcdif-underflow-log-damage.test: failed" >&2
    exit 1
fi
echo "rt1170-elcdif-underflow-log-damage.test: all tests passed"
