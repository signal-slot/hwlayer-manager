#!/usr/bin/env bash
# Host test for imx95-m7-verdict.py.
set -eu
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
v="$here/imx95-m7-verdict.py"
fx="$here/testdata/imx95-m7-verdict"
n=0
check() { # name expected-line expected-rc
  local out rc=0
  out=$(python3 -I "$v" --prefix M7P "$fx/$1.log") || rc=$?
  if [ "$out" != "$2" ] || [ "$rc" != "$3" ]; then
    echo "FAIL $1: '$out' rc=$rc" >&2
    exit 1
  fi
  n=$((n + 1))
}
check pass 'M7P-VERDICT: PASS (3 lines)' 0
check fail 'M7P-VERDICT: FAIL (4 lines)' 1
check blocked 'M7P-VERDICT: BLOCKED (2 lines)' 3
check none 'M7P-VERDICT: NONE (0 lines)' 4
rc=0
python3 -I "$v" --prefix BOGUS "$fx/pass.log" 2>/dev/null || rc=$?
if [ "$rc" != 2 ]; then
  echo "FAIL usage: rc=$rc" >&2
  exit 1
fi
echo "ok ($n fixtures + usage)"
