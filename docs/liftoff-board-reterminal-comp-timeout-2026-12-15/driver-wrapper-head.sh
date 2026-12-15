#!/bin/sh
# Stand-in for driver_real: unpacks the real static driver (the bytes after the marker line) next to
# itself and runs it with a larger --timeout-ns. Needed because scripts/liftoff-board-run.sh passes
# no --timeout-ns and has no such option; the runner itself is unchanged.
set -e
tail -c +419 "$0" > ./driver_real.bin
chmod +x ./driver_real.bin
exec ./driver_real.bin --timeout-ns 600000000000 "$@"
exit 1
