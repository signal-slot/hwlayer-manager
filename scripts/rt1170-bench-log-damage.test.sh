#!/bin/sh
# Damage every data line of the committed emulator logs of the RT1170 benches
# (line removed, doubled, cut in half, one digit removed) and check that no
# reader prints a changed figure with exit 0, apart from the known limits of
# rt1170-bench-log-damage-README.md.
# Run: sh scripts/rt1170-bench-log-damage.test.sh [--list]
# The logs are emulated runs: no figure in them is a measurement.
here=$(cd "$(dirname "$0")" && pwd)
exec python3 -I "$here/rt1170-bench-log-damage.py" "$@"
