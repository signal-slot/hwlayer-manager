#!/bin/sh
# Self-test for check-m2-report-sections.sh.
# Run: bash scripts/check-m2-report-sections.test.sh
# Uses fixtures under scripts/testdata/check-m2-report-sections/; no network.

here=$(cd "$(dirname "$0")" && pwd)
script=$here/check-m2-report-sections.sh
fx=$here/testdata/check-m2-report-sections
fail=0

check() { # NAME WANT_RC PATTERN [ARGS...]
  name=$1 want=$2 pat=$3; shift 3
  out=$(bash "$script" "$@" 2>&1); rc=$?
  if [ "$rc" -ne "$want" ]; then
    echo "FAIL $name: exit $rc, want $want"; echo "$out"; fail=1; return
  fi
  if [ -n "$pat" ] && ! printf '%s\n' "$out" | grep -q -- "$pat"; then
    echo "FAIL $name: output lacks '$pat'"; echo "$out"; fail=1; return
  fi
  echo "ok   $name"
}

check pass 0 '' "$fx/pass.md"
check missing-heading 1 'missing heading: ## Overlay' "$fx/missing-heading.md"
check out-of-order 1 'out of order' "$fx/out-of-order.md"
check undated-observed 1 "without a YYYY-MM-DD date" "$fx/undated-observed.md"
check ip-like 1 'forbidden' "$fx/ip-like.md"
check restored-no-weston 1 'does not mention weston' "$fx/restored-no-weston.md"
check no-argument 2 'usage'
check unreadable-file 2 'usage' "$fx/does-not-exist.md"

[ "$fail" -eq 0 ] && echo "all passed"
exit "$fail"
