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
sh -n scripts/check-all.sh || { echo "FAIL: syntax"; fail=1; }
[ "$fail" = 0 ] && echo "check-all.test: PASS"
exit $fail
