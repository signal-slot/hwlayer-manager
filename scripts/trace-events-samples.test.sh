#!/bin/sh
# Test trace-events.sh over scripts/testdata/trace-samples/*.log (good samples).
# Run: sh scripts/trace-events-samples.test.sh
# Expected counts are computed here by grep over the ev= field of the CETRACE
# lines, not hard-coded. Note: trace-events.sh counts every ev=commit line,
# including refused ones (result=<error>), unlike the samples' README table.
here=$(cd "$(dirname "$0")" && pwd)
s=$here/trace-events.sh
samples=$here/testdata/trace-samples
base=${TMPDIR:-}
[ -n "$base" ] && [ -d "$base" ] || { echo "trace-events-samples.test.sh: set TMPDIR to a directory" >&2; exit 2; }
d=$(mktemp -d "$base/trace-events-samples.XXXXXX") || exit 2
trap 'rm -rf "$d"' EXIT INT TERM
fail=0
KINDS="validate commit latched released dropped"

cnt() { # file kind: CETRACE lines whose ev= is exactly kind
    grep '^CETRACE ' "$1" | grep -c " ev=$2\( \|\$\)"
}
total() { grep -c '^CETRACE ' "$1"; }
chk() { # name expected-rc output-regex args...
    name=$1; erc=$2; re=$3; shift 3
    out=$(sh "$s" "$@" 2>&1); rc=$?
    if [ "$rc" != "$erc" ] || ! printf '%s\n' "$out" | grep -Eq "$re"; then
        echo "FAIL $name: rc=$rc out=$out"; fail=1
    fi
}

for n in hold modeset recovery revoke stop; do
    f=$samples/$n.log
    [ -f "$f" ] || { echo "FAIL $n: sample missing"; fail=1; continue; }
    line="$f:"; sum=0; seen=; miss=
    for k in $KINDS; do
        c=$(cnt "$f" $k)
        line="$line $k=$c"; sum=$((sum + c))
        if [ "$c" -gt 0 ]; then seen="$seen${seen:+,}$k"; else miss="$miss${miss:+,}$k"; fi
    done
    line="$line other=$(( $(total "$f") - sum ))"
    out=$(sh "$s" "$f" 2>&1); rc=$?
    first=$(printf '%s\n' "$out" | sed -n 1p)
    [ "$rc" = 0 ] || { echo "FAIL $n rc=$rc"; fail=1; }
    [ "$first" = "$line" ] || { echo "FAIL $n counts: got '$first' want '$line'"; fail=1; }
    chk "$n-seen" 0 "^SEEN ${seen:-none}\$" "$f"
    chk "$n-missing" 0 "^MISSING ${miss:-none}\$" "$f"
    # --require of every seen kind: exit 0
    [ -n "$seen" ] && chk "$n-req-ok" 0 '^SEEN' --require "$seen" "$f"
    # --require of each missing kind: exit 1
    for k in $(printf '%s' "$miss" | tr ',' ' '); do
        chk "$n-req-$k" 1 "^MISSING .*$k" --require "$k" "$f"
    done
done

# All five good samples together see every kind.
all="$samples/hold.log $samples/modeset.log $samples/recovery.log $samples/revoke.log $samples/stop.log"
# shellcheck disable=SC2086
chk all-seen 0 '^SEEN validate,commit,latched,released,dropped$' $all
# shellcheck disable=SC2086
chk all-require 0 '^MISSING none$' --require validate,commit,latched,released,dropped $all

# Guard against the grep helper counting nothing.
[ "$(cnt "$samples/hold.log" commit)" -ge 1 ] || { echo "FAIL hold has no commit line"; fail=1; }
[ "$(cnt "$samples/revoke.log" dropped)" -ge 1 ] || { echo "FAIL revoke has no dropped line"; fail=1; }

[ $fail = 0 ] && echo "trace-events-samples.test.sh: all passed"
exit $fail
