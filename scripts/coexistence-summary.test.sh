#!/bin/sh
# Test for coexistence-summary.py. Run: sh scripts/coexistence-summary.test.sh
# Fixtures are synthetic, shaped like docs/observed/bcm2711-cm4-coexistence-2026-12-08.md.
set -u
here=$(cd "$(dirname "$0")" && pwd)
py=$here/coexistence-summary.py
fx=$here/coexistence-summary-fixtures
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
run() { out=$(python3 -I "$py" "$@" 2>&1); rc=$?; }
has() { printf '%s\n' "$out" | grep -qF -- "$1" && ok "$2" || { bad "$2"; printf '%s\n' "$out"; }; }
rcis() { [ "$rc" -eq "$1" ] && ok "$2" || bad "$2 (rc=$rc)"; }

run --case order1 --client weston=$fx/order1-weston.log --client harness=$fx/order1-harness-refused.log --dlm $fx/order1-dlm.log
rcis 1 "order1 exit 1"
has "CASE order1 weston=master(commits ok=n/a fail=n/a errors=-) harness=none(commits ok=n/a fail=n/a errors=-) dlm=refused(EACCES) RESULT COEXIST-SECOND-MASTER-FAILED" "order1 line"
has "OVERALL COEXIST-SECOND-MASTER-FAILED" "order1 overall"

run --case order2 --client hdmi=$fx/order2-hdmi.log --client dsi=$fx/order2-dsi.log --dlm $fx/order2-dlm.log
rcis 0 "two leases exit 0"
has "hdmi=lease(commits ok=1 fail=0 errors=-) dsi=lease(commits ok=1 fail=0 errors=-) dlm=quiet RESULT COEXIST-OK" "two leases line"
has "OVERALL COEXIST-OK" "two leases overall"

run --case late --client hdmi=$fx/order2-hdmi.log --client weston=$fx/order2-weston-late.log
rcis 1 "late compositor error exit 1"
has "weston=none(commits ok=n/a fail=n/a errors=EACCES)" "late compositor line"

run --case busy --client a=$fx/order2-dsi.log --client b=$fx/master-busy-harness.log
rcis 1 "EBUSY exit 1"
has "b=master(commits ok=0 fail=1 errors=EBUSY)" "EBUSY counted"

run --case one --client hdmi=$fx/order2-hdmi.log
rcis 3 "one client incomplete exit 3"
has "OVERALL COEXIST-INCOMPLETE" "incomplete overall"

run --case a --client x=$fx/order2-hdmi.log --client y=$fx/order2-dsi.log --case b --client w=$fx/order1-weston.log --client h=$fx/order1-harness-refused.log --dlm $fx/order1-dlm.log
rcis 1 "two cases exit 1"
n=$(printf '%s\n' "$out" | grep -c '^CASE ')
[ "$n" -eq 2 ] && ok "one line per case" || bad "one line per case"

run --case x --client a=/nonexistent/file
rcis 2 "missing file exit 2"
run --client a=$fx/order2-dsi.log
rcis 2 "client before case exit 2"
run
rcis 2 "no arguments exit 2"
# Lessee Weston (phrases read from Weston 15.0.0 source, synthetic logs)
run --case lessee --client weston=$fx/lessee-weston.log --client harness=$fx/order2-hdmi.log
rcis 0 "lessee weston exit 0"
has "weston=lease(commits ok=n/a fail=n/a errors=-) harness=lease(commits ok=1 fail=0 errors=-) dlm=not-given RESULT COEXIST-OK" "lessee weston line"

# AGL patch, success path: only the command line shows the lease (patch 0002 logs nothing on success)
run --case agl --client weston=$fx/lessee-weston-agl.log --client harness=$fx/order2-hdmi.log
rcis 0 "agl lessee exit 0"
has "weston=lease(commits ok=n/a fail=n/a errors=-) harness=lease(" "agl lessee line"

run --case plain --client weston=$fx/master-weston.log --client harness=$fx/order2-hdmi.log
has "weston=master(" "plain weston stays master"

run --case lf --client weston=$fx/lease-failed-weston.log --client harness=$fx/order2-hdmi.log
rcis 3 "failed lease exit 3"
has "weston=master(commits ok=n/a fail=n/a errors=LEASE)" "failed lease token"
has "RESULT COEXIST-INCOMPLETE" "failed lease incomplete"

run --case lfm --client weston=$fx/lease-failed-master-weston.log --client harness=$fx/order2-hdmi.log
rcis 1 "failed lease then master error exit 1"
has "errors=EBUSY,LEASE" "failed lease plus errno"
has "RESULT COEXIST-SECOND-MASTER-FAILED" "failed lease master error"
exit $fail
