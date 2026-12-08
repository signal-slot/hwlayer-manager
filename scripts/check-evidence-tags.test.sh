#!/usr/bin/env bash
# Self-test for check-evidence-tags.sh. Run: bash scripts/check-evidence-tags.test.sh
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
s=$here/check-evidence-tags.sh
d=$here/testdata/check-evidence-tags
fail=0
check() { # NAME WANT_RC PATTERN ARGS...
    local name=$1 want=$2 pat=$3 got rc
    shift 3
    got=$(bash "$s" "$@" 2>&1); rc=$?
    if [ "$rc" != "$want" ]; then echo "FAIL $name: exit $rc, want $want"; echo "$got"; fail=1
    elif [ -n "$pat" ] && ! grep -Fq -- "$pat" <<<"$got"; then echo "FAIL $name: lacks '$pat'"; echo "$got"; fail=1
    else echo "ok   $name"; fi
}
check pass 0 "" "$d/pass.md"
check missing-tag 1 "missing-tag.md:1: no evidence tag" "$d/missing-tag.md"
check undated 1 "undated.md:5: observed tag without" "$d/undated.md"
check undated-row 1 "undated.md:6: observed tag without" "$d/undated.md"
# date in heading: lines 3-4 pass, the later section (line 8) fails
check heading-date 1 "heading-date.md:8:" "$d/heading-date.md"
out=$(bash "$s" "$d/heading-date.md" 2>&1)
if grep -Eq 'heading-date.md:[34]:' <<<"$out"; then echo "FAIL heading-date-clean: dated section flagged"; fail=1; else echo "ok   heading-date-clean"; fi
check multi 1 "missing-tag.md:1" "$d/pass.md" "$d/missing-tag.md"
check bad-path 2 "" "$d/nope.md"
check bad-option 2 "" --bogus
check help 2 "" -h
# legend line (one line or wrapped) passes; an undated observed cell in the same file still fails
check legend-line 1 "legend.md:7:" "$d/legend.md"
out=$(bash "$s" "$d/legend.md" 2>&1)
if grep -Eq 'legend.md:([35]|10):' <<<"$out"; then echo "FAIL legend-clean: legend flagged"; fail=1; else echo "ok   legend-clean"; fi
# negations, tag-definition bullets and "with its date" are not findings
check negation-clean 0 "" "$d/negation.md"
# real undated claims are still findings (lines 3, 4, 5 and 6)
for n in 3 4 5 6; do check "real-claim-$n" 1 "real-claims.md:$n: observed tag without" "$d/real-claims.md"; done
exit $fail
