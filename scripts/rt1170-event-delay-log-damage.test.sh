#!/bin/sh
# Damages every line of event-delay logs (removed, doubled, swapped, joined,
# cut, one character lost or changed) and checks that
# rt1170-event-delay-report.py never prints a wrong figure, apart from the
# limits in rt1170-event-delay-log-damage-README.md. Three logs are SYNTHETIC
# and one is an EMULATOR's: nothing here says anything about hardware.
# Arguments are passed on (--list).
set -u

here=$(cd "$(dirname "$0")" && pwd)
board=$here/../tests/board
# The newest committed QEMU log with late latches and events inside the poll.
log=
for f in "$board"/mps2_an500_event_delay/qemu-run-late-inside-*.txt; do
    [ -f "$f" ] && log=$f
done
[ -n "$log" ] || { echo "rt1170-event-delay-log-damage.test: no qemu-run-late-inside-*.txt" >&2; exit 1; }
if ! python3 -I "$here/rt1170-event-delay-log-damage.py" \
    "$here/rt1170-event-delay-report.py" \
    "$board/rt1170_event_delay/src/main.c" "$log" "$@"; then
    echo "rt1170-event-delay-log-damage.test: failed" >&2
    exit 1
fi
echo "rt1170-event-delay-log-damage.test: all tests passed"
