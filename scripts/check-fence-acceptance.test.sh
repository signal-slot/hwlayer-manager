#!/usr/bin/env bash
# Static self-test for check-fence-acceptance.sh. Does not run cargo or the
# script. Run: bash scripts/check-fence-acceptance.test.sh
set -u
here=$(cd "$(dirname "$0")" && pwd)
s=$here/check-fence-acceptance.sh
fail=0
ok() { echo "ok   $1"; }
bad() { echo "FAIL $1"; fail=1; }

if [ -f "$s" ]; then ok exists; else bad exists; exit 1; fi
if bash -n "$s"; then ok syntax; else bad syntax; fi
if grep -q '^set -euo pipefail' "$s"; then ok strict-mode; else bad strict-mode; fi

for n in 1 2 3 4 5 6 7; do
    if grep -Eq "^ *(criterion $n |echo \"c$n: skipped)" "$s"; then
        ok "c$n defined"
    else
        bad "c$n defined"
    fi
done
if grep -q 'c2: skipped (no base)' "$s"; then ok c2-skip-line; else bad c2-skip-line; fi
if grep -q 'FENCE_PLAN_BASE' "$s"; then ok base-env; else bad base-env; fi

# Must not run vkms, load modules or touch device nodes.
for pat in 'vkms-vm-test' 'modprobe' 'insmod' '/dev'; do
    if grep -q -- "$pat" "$s"; then bad "forbidden: $pat"; else ok "no $pat"; fi
done
# The ignored vkms test is only searched for.
if grep -q 'vkms_fence.rs' "$s" && grep -q 'ignore' "$s"; then
    ok c4-greps-ignore
else
    bad c4-greps-ignore
fi

if [ $fail -eq 0 ]; then echo "all passed"; fi
exit $fail
