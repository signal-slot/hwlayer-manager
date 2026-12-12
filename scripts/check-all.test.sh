#!/bin/sh
# Host test: check-all.sh runs the WP5 demo-pins and acceptance lints, and the
# README names them. Does not run check-all.sh itself.
set -u
cd "$(dirname "$0")/.." || exit 2
fail=0
for n in check-wp5-demo-pins check-wp5-acceptance; do
    grep -q "step \"lint $n\" sh" scripts/check-all.sh || { echo "FAIL: check-all.sh lacks step $n"; fail=1; }
    grep -q "lint $n" scripts/check-all-README.md || { echo "FAIL: README lacks $n"; fail=1; }
done
for n in check-torizon-final check-am62p-r5f-readiness-report \
    check-am62p-r5f-exit-paths-report check-am62p-r5f-linkprobe-repeat-report \
    check-x10-am62p-citations; do
    grep -q "$n" scripts/check-all.sh || { echo "FAIL: check-all.sh lacks lint $n"; fail=1; }
    grep -q "$n" scripts/check-all-README.md || { echo "FAIL: README lacks $n"; fail=1; }
done
for n in am62p-r5f-run-signals am62p-r5f-exit-session am62p-r5f-repeat-runs \
    am62p-sweep-summary am62p-r5f-readiness-session-dryrun am62p-r5f-readiness-summary \
    am62p-r5f-board-report-skeleton am62p-r5f-linkprobe-session-dryrun am62p-r5f-pmu-calib \
    check-am62p-r5f-readiness-report check-am62p-r5f-exit-paths-report \
    check-am62p-r5f-linkprobe-repeat-report check-torizon-final \
    check-x10-am62p-citations; do
    grep -q " $n:" scripts/check-all.sh || { echo "FAIL: --lint test list lacks $n"; fail=1; }
done
grep -q 'script test check-readiness-log' scripts/check-all.sh || { echo "FAIL: check-all.sh lacks check-readiness-log step"; fail=1; }
grep -q 'check-readiness-log' scripts/check-all-README.md || { echo "FAIL: README lacks check-readiness-log"; fail=1; }
sh -n scripts/check-all.sh || { echo "FAIL: syntax"; fail=1; }
[ "$fail" = 0 ] && echo "check-all.test: PASS"
exit $fail
