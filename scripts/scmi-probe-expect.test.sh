#!/bin/sh
# Host test for scmi-probe-expect.py with synthetic fixtures.
# Run: sh scripts/scmi-probe-expect.test.sh

here=$(cd "$(dirname "$0")" && pwd)
tool=$here/scmi-probe-expect.py
fx=$here/testdata/scmi-probe-expect
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# run NAME FIXTURE WANT-EXIT WANT-VERDICT [ARGS...]
run() {
    name=$1; f=$2; want=$3; verdict=$4; shift 4
    out=$(python3 -I "$tool" "$fx/$f" "$@" 2>&1); rc=$?
    [ "$rc" -eq "$want" ] && ok "$name exit $rc" || bad "$name exit $rc (want $want)"
    printf '%s\n' "$out" | grep -qx "SCMIP: verdict=$verdict" \
        && ok "$name verdict $verdict" || bad "$name verdict (want $verdict)"
}

run refused full-refused.log 0 denied --expect mx95evk
run refused-any full-refused.log 0 denied --expect any
run none full-none.log 0 linux-owns --expect mx95evk
run granted full-granted.log 1 m7-owns --expect mx95evk
run granted-any full-granted.log 0 m7-owns --expect any
run granted-noexp full-granted.log 0 m7-owns
run truncated truncated.log 1 incomplete --expect any
run truncated-mx truncated.log 1 incomplete --expect mx95evk
run empty empty.log 1 incomplete --expect any
run garbage garbage.log 1 incomplete

out=$(python3 -I "$tool" "$fx/full-refused.log")
[ "$(printf '%s\n' "$out" | grep -c ' status=')" -eq 18 ] \
    && ok "18 resource lines" || bad "resource line count"
printf '%s\n' "$out" | grep -qx 'SCMIP: clock id=75 name=DISPAPB status=denied access=-' \
    && ok "row format" || bad "row format"
[ "$(printf '%s\n' "$out" | tail -n 1)" = "SCMIP: verdict=denied" ] \
    && ok "verdict is last line" || bad "verdict is last line"

python3 -I "$tool" "$fx/missing.log" >/dev/null 2>&1
[ $? -eq 2 ] && ok "missing file exit 2" || bad "missing file"
python3 -I "$tool" "$fx/full-none.log" --expect bogus >/dev/null 2>&1
[ $? -eq 2 ] && ok "bad --expect exit 2" || bad "bad --expect"
python3 -I "$tool" >/dev/null 2>&1
[ $? -eq 2 ] && ok "no args exit 2" || bad "no args"

[ "$fail" -eq 0 ] && echo "all ok" || echo "FAILED"
exit "$fail"
