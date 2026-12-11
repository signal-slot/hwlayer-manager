#!/bin/sh
# Self-test for am62p-m3-03-params.py. Run: sh scripts/am62p-m3-03-params.test.sh
here=$(cd "$(dirname "$0")" && pwd)
tool=$here/am62p-m3-03-params.py
root=$(mktemp -d "${TMPDIR:-.}/m3-03-params-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
py() { python3 -I "$tool" "$@"; }

# expect <name> <rc> <args...>: runs, stores out/err in $root/out, $root/err
run() { name=$1; want=$2; shift 2
    py "$@" > "$root/out" 2> "$root/err"; rc=$?
    [ $rc -eq "$want" ] && ok "$name exits $want" || bad "$name exit $rc (wanted $want)"
}
val() { awk -F' *\\| *' -v k="$1" '$1==k {print $2}' "$root/out"; }
want() { [ "$(val "$1")" = "$2" ] && ok "$3: $1 = $2" || bad "$3: $1 is '$(val "$1")', wanted $2"; }

# 1. 60 Hz-like input
run "60 Hz" 0 --frame-us 16667 --go-set-max-us 200 --commit-to-latch-us 8000
want M3_VSYNC_TIMEOUT_MS 67 60Hz
want M3_LATCH_TIMEOUT_MS 200 60Hz
want M3_STOP_C_MS 1000 60Hz
want M3_STOP_FRAMES 60 60Hz
want M3_SWEEP_FINE_STEP_US 10 60Hz
want M3_SWEEP_FINE_WINDOW_US 200 60Hz
grep -q '^latch-to-callback-us: not measured' "$root/out" && ok "absent D says not measured" || bad "not measured line"
want M3_SWEEP_REPS 20 60Hz
want M3_BURST_FLIP_AT 1 60Hz
n=$(grep -c ' | .* | .*docs/m3-03' "$root/out")
[ "$n" -ge 12 ] && ok "table rules cite a doc ($n lines)" || bad "doc citations: $n"
[ "$(grep -c '^PARAM ' "$root/out")" -eq 1 ] && ok "one table header" || bad "table header"
grep -q '^tag: .*inferred.*no value is a measurement' "$root/out" && ok "inferred and not-a-measurement line" || bad "tag line"
last=$(tail -n 1 "$root/out")
case $last in -DEXTRA_CFLAGS=\'-DM3_*u\') ok "last line is the -DEXTRA_CFLAGS argument";; *) bad "last line: $last";; esac
[ "$(printf '%s\n' "$last" | grep -o -- '-DM3_' | wc -l)" -eq 17 ] && ok "17 constants in the flags line" || bad "flag count"
# the flags line is one line, one shell word when evaluated
set -- "$(sh -c "printf '%s\\n' $last")"
[ "$#" -eq 1 ] && ok "flags line is one shell word" || bad "flags line words"
py --frame-us 16667 --go-set-max-us 200 --commit-to-latch-us 8000 --flags-only > "$root/f" 2>&1
[ "$(cat "$root/f")" = "$last" ] && [ "$(wc -l < "$root/f")" -eq 1 ] && ok "--flags-only equals the last line" || bad "--flags-only"

# 2. slow panel, long GO time: derived values grow
run "30 Hz" 0 --frame-us 33333 --go-set-max-us 1500 --commit-to-latch-us 30000
want M3_VSYNC_TIMEOUT_MS 134 30Hz
want M3_LATCH_TIMEOUT_MS 400 30Hz
want M3_STOP_C_MS 2000 30Hz
want M3_SWEEP_FINE_STEP_US 10 30Hz
want M3_SWEEP_FINE_WINDOW_US 200 30Hz

# 3. fast panel, tiny GO time: floors apply
run "120 Hz" 0 --frame-us 8333 --go-set-max-us 20 --commit-to-latch-us 100 --latch-to-callback-us 20
want M3_SWEEP_FINE_STEP_US 10 120Hz
want M3_SWEEP_FINE_WINDOW_US 200 120Hz
want M3_PERIOD_FRAMES 13 120Hz
want M3_LATCH_TIMEOUT_MS 200 120Hz

# 3b. 2026-12-11 Torizon values: G spans a whole frame, D not measured
run "torizon 2026-12-11" 0 --frame-us 16960 --go-set-max-us 16933 --commit-to-latch-us 16933
want M3_SWEEP_FINE_STEP_US 10 torizon
want M3_SWEEP_FINE_WINDOW_US 200 torizon
grep -q '^go-set-max-us: recorded only' "$root/out" && ok "G recorded only" || bad "G line"
# 3c. D sizes the fine window; G does not
run "D given" 0 --frame-us 16667 --go-set-max-us 200 --commit-to-latch-us 8000 --latch-to-callback-us 1500
want M3_SWEEP_FINE_STEP_US 150 D
want M3_SWEEP_FINE_WINDOW_US 3000 D
run "D given, other G" 0 --frame-us 16667 --go-set-max-us 16000 --commit-to-latch-us 8000 --latch-to-callback-us 1500
want M3_SWEEP_FINE_WINDOW_US 3000 "D, G changed"

# 4. overrides, with and without prefix and suffix
run "override" 0 --frame-us 16667 --go-set-max-us 200 --commit-to-latch-us 8000 \
    --set M3_SWEEP_REPS=5 --set BURST_N=4u --set M3_BURST_FLIP_AT=2
want M3_SWEEP_REPS 5 override
want M3_BURST_N 4 override
want M3_BURST_FLIP_AT 2 override
grep -q 'override (--set)' "$root/out" && ok "override is named as such" || bad "override label"

# 5. refusals (each must say why, print no flags line, exit 1)
refuse() { name=$1; pat=$2; shift 2
    run "$name" 1 "$@"
    grep -q "$pat" "$root/err" && ok "$name message" || bad "$name message: $(cat "$root/err")"
    [ ! -s "$root/out" ] && ok "$name prints nothing on stdout" || bad "$name stdout"
}
base="--frame-us 16667 --go-set-max-us 200 --commit-to-latch-us 8000"
refuse "assert stop<=latch" "_Static_assert: 9c" $base --set M3_STOP_C_MS=200
refuse "assert burst n<2" "a burst of two" $base --set M3_BURST_N=1 --set M3_BURST_FLIP_AT=0
refuse "assert flip>=n" "a burst of two" $base --set M3_BURST_FLIP_AT=3
refuse "assert zero step" "a sweep" $base --set M3_SWEEP_FINE_STEP_US=0
refuse "assert zero coarse" "a sweep" $base --set M3_SWEEP_COARSE_STEPS=0
refuse "assert zero period frames" "at least one" $base --set M3_PERIOD_FRAMES=0
refuse "assert zero long burst" "at least one" $base --set M3_BURST_LONG_N=0
refuse "window >= T" "frame period" $base --set M3_SWEEP_FINE_WINDOW_US=20000
refuse "latch over half bound" "presented bound" $base --set M3_LATCH_TIMEOUT_MS=600 --set M3_STOP_C_MS=3000
refuse "latch fires when healthy" "healthy GO bit" $base --set M3_LATCH_TIMEOUT_MS=30
refuse "bad cache line" "power of two" $base --set M3_CACHE_LINE_BYTES=48
refuse "watchdog" "watchdog" $base --set M3_SWEEP_REPS=400
refuse "G not below T" "not below" --frame-us 1000 --go-set-max-us 1000 --commit-to-latch-us 10
refuse "zero input" "positive" --frame-us 0 --go-set-max-us 10 --commit-to-latch-us 10
refuse "unknown param" "unknown parameter" $base --set M3_NOPE=1
refuse "non-number" "unsigned 32-bit" $base --set M3_SWEEP_REPS=x
refuse "too large" "unsigned 32-bit" $base --set M3_SWEEP_REPS=4294967296
refuse "missing equals" "NAME=VALUE" $base --set M3_SWEEP_REPS
refuse "huge latency" "not healthy" --frame-us 16667 --go-set-max-us 200 --commit-to-latch-us 2000000

refuse "D too large" "frame period" $base --latch-to-callback-us 9000
refuse "D not below T" "not below" $base --latch-to-callback-us 16667
refuse "D zero" "must be positive" $base --latch-to-callback-us 0

# 6. usage errors
py --frame-us 16667 > /dev/null 2>&1; [ $? -eq 2 ] && ok "missing inputs exit 2" || bad "missing inputs"
py --frame-us abc --go-set-max-us 1 --commit-to-latch-us 1 > /dev/null 2>&1; [ $? -eq 2 ] && ok "non-numeric input exit 2" || bad "non-numeric input"

[ $fail -eq 0 ] && echo "all passed" || echo "FAILED"
exit $fail
