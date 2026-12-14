#!/bin/sh
# Self-test of scripts/check-fence-claims.sh.
here=$(cd "$(dirname "$0")" && pwd) || exit 2
lint="$here/check-fence-claims.sh"
[ -n "${TMPDIR:-}" ] || { echo "TMPDIR not set" >&2; exit 2; }
d=$(mktemp -d "$TMPDIR/fence-claims.XXXXXX") || exit 2
trap 'rm -rf "$d"' EXIT
fail=0

expect() { # name want file
    "$lint" "$3" >"$d/out" 2>&1
    got=$?
    if [ "$got" -ne "$2" ]; then
        echo "FAIL: $1 (exit $got, want $2)"
        cat "$d/out"
        fail=1
    else
        echo "ok: $1"
    fi
}

printf '# T\nSource read of vkms. Host test passes.\nMeasured on 2026-11-29 in vkms.\n' >"$d/clean.md"
expect "clean file passes" 0 "$d/clean.md"

for t in "M1 passed" "m2 met" "M3 reached" "M1 done" "M2 verified" "The milestone met here" "Milestone reached"; do
    printf 'ok line\n%s today\n' "$t" >"$d/ms.md"
    expect "milestone: $t" 1 "$d/ms.md"
    grep -q 'ms.md:2:' "$d/out" || { echo "FAIL: no file:line for $t"; fail=1; }
done

printf 'latency was measured\n' >"$d/m.md"
expect "measured without date" 1 "$d/m.md"
printf 'Observed on board\n' >"$d/o.md"
expect "observed on board without date" 1 "$d/o.md"
printf 'Observed on hardware 2026-01-02\n' >"$d/od.md"
expect "observed with date passes" 0 "$d/od.md"

printf 'M1 reached <!-- claims-ok -->\nmeasured <!-- claims-ok -->\n' >"$d/ok.md"
expect "opt-out works" 0 "$d/ok.md"

for t in "Nothing was measured." "not measured" "*Not measured*" "**not measured**" \
    "no measured claim is made" "Nothing here was run, observed or measured" \
    "read from the source, not measured" "values not measured" "unmeasured" "never measured" "SCREEN-HELD NOT-MEASURED" "latency not-measured"; do
    printf 'x\n%s\n' "$t" >"$d/neg.md"
    expect "negated: $t" 0 "$d/neg.md"
done
printf 'Not measured before; latency measured on the board\n' >"$d/mix.md"
expect "negation plus real undated claim fails" 1 "$d/mix.md"
printf 'SCREEN-HELD NOT-MEASURED; latency measured on the board\n' >"$d/nmmix.md"
expect "NOT-MEASURED plus undated measured fails" 1 "$d/nmmix.md"
printf 'Latency measured on the board.\n' >"$d/real.md"
expect "undated measured on the board fails" 1 "$d/real.md"
printf 'Latency measured on the board 2026-12-12.\n' >"$d/reald.md"
expect "dated measured on the board passes" 0 "$d/reald.md"
printf 'M1 not measured, M1 passed\n' >"$d/msn.md"
expect "milestone still fails next to negation" 1 "$d/msn.md"

expect "missing file is a usage error" 2 "$d/none.md"

exit $fail
