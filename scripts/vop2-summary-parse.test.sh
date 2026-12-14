#!/bin/sh
# Self-test for vop2-summary-parse.py. Run: sh scripts/vop2-summary-parse.test.sh
# Fixtures (scripts/vop2-summary-parse-fixtures) are synthetic, built from the
# kernel print formats (read from source); no board log.
here=$(cd "$(dirname "$0")" && pwd)
tool=$here/vop2-summary-parse.py
fx=$here/vop2-summary-parse-fixtures
fail=0

check() { # NAME WANT_RC PATTERN ARGS...
    name=$1 want=$2 pat=$3
    shift 3
    got=$(python3 -I "$tool" "$@" 2>&1)
    rc=$?
    if [ "$rc" != "$want" ]; then
        echo "FAIL $name: exit $rc, want $want"; printf '%s\n' "$got"; fail=1
    elif [ -n "$pat" ] && ! printf '%s\n' "$got" | grep -Fq -- "$pat"; then
        echo "FAIL $name: output lacks '$pat'"; printf '%s\n' "$got"; fail=1
    else
        echo "ok   $name"
    fi
}

M=$fx/mainline-v6.18-afbc.txt
V=$fx/vendor-6.12-afbc.txt

check main-afbc-line 0 "WINDOW Cluster0-win0 vp=0 enabled=yes format=XR24 afbc=on src=0,0+1920x1080 dst=0,0+1920x1080 zpos=1" "$M"
check main-linear-line 0 "WINDOW Esmart0-win0 vp=0 enabled=yes format=XR24 afbc=off src=0,0+1920x1080 dst=0,0+1920x1080 zpos=0" "$M"
check main-disabled 0 "WINDOW Esmart1-win0 vp=0 enabled=no format=- afbc=-" "$M"
check main-info 0 "VOP2-SUMMARY: INFO 3 windows, 2 enabled" "$M"
check vend-afbc-size 0 "WINDOW Cluster0-win0 vp=0 enabled=yes format=AR24 afbc=on(32x8) src=0,0+1280x720 dst=100,50+1280x720 zpos=2" "$V"
check vend-16x16 0 "WINDOW Cluster1-win0 vp=0 enabled=yes format=XR24 afbc=on(16x16)" "$V"
check vend-cursor 0 "WINDOW Cursor0 vp=0 enabled=yes format=AR24 afbc=off src=0,0+64x64 dst=300,200+64x64 zpos=4" "$V"
check vend-vp1-empty 0 "VOP2-SUMMARY: INFO 5 windows, 4 enabled" "$V"
check pass-both 0 "VOP2-SUMMARY: PASS 3 expectation(s): Cluster0-win0=afbc, Cluster1-win0=afbc, Esmart0-win0=linear" "$V" --expect Cluster0-win0=afbc --expect Cluster1-win0=afbc --expect Esmart0-win0=linear
check pass-main 0 "VOP2-SUMMARY: PASS" "$M" --expect Cluster0-win0=afbc --expect Esmart0-win0=linear
check fail-wrong-kind 1 "VOP2-SUMMARY: FAIL Esmart0-win0 expected afbc got linear" "$M" --expect Esmart0-win0=afbc
check fail-wrong-kind2 1 "Cluster0-win0 expected linear got afbc" "$M" --expect Cluster0-win0=linear
check fail-disabled 1 "Esmart1-win0 expected linear but not enabled" "$M" --expect Esmart1-win0=linear
check fail-absent 1 "Cluster9-win0 expected afbc but absent" "$M" --expect Cluster9-win0=afbc
check stdin 0 "VOP2-SUMMARY: PASS" --expect Cluster0-win0=afbc - < "$M"
check bad-expect 2 "bad --expect" "$M" --expect Cluster0-win0=tiled
check bad-expect2 2 "bad --expect" "$M" --expect nokind
check regs 2 "raw register dump" "$fx/regs-dump.txt"
check vop-disabled 2 "no \"Video PortN\"" "$fx/vop-disabled.txt"
check empty 2 "no \"Video PortN\"" "$fx/empty.txt"
check missing 2 "cannot read input" "$fx/does-not-exist.txt"

[ "$fail" = 0 ] && echo "all ok"
exit $fail
