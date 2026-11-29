#!/bin/bash
# Host test for scripts/imx95-m7-verdict.py: synthetic fixtures, no board.
# Run: bash scripts/imx95-m7-verdict.test.sh (from any directory)
set -eu
here=$(cd "$(dirname "$0")" && pwd)
py=$here/imx95-m7-verdict.py
fx=$here/testdata/imx95-m7-verdict
fail=0

# t NAME WANT-EXIT WANT-STDOUT ARGS...
t() {
    name=$1 want=$2 line=$3
    shift 3
    rc=0
    out=$(python3 -I "$py" "$@" 2>/dev/null) || rc=$?
    if [ "$rc" -ne "$want" ]; then
        echo "FAIL: $name: exit $rc, want $want" >&2
        fail=1
    elif [ "$out" != "$line" ]; then
        echo "FAIL: $name: stdout '$out', want '$line'" >&2
        fail=1
    else
        echo "ok: $name"
    fi
}

t pass 0 "M7P-VERDICT: PASS (4 lines)" --prefix M7P "$fx/pass.log"
t fail 1 "M7P-VERDICT: FAIL (4 lines)" --prefix M7P "$fx/fail.log"
t blocked 3 "M7P-VERDICT: BLOCKED (3 lines)" --prefix M7P "$fx/blocked.log"
t none 4 "M7P-VERDICT: NONE (2 lines)" --prefix M7P "$fx/none.log"
t stdin 0 "M7P-VERDICT: PASS (4 lines)" --prefix M7P - < "$fx/pass.log"
t usage 2 "" --prefix BOGUS "$fx/pass.log"

if [ "$fail" -eq 0 ]; then
    echo "imx95-m7-verdict.test.sh: ok"
fi
exit "$fail"
