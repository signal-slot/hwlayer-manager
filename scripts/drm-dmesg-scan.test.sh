#!/bin/sh
# Self-test for drm-dmesg-scan.py.
# Run: bash scripts/drm-dmesg-scan.test.sh
#
# Fixtures in scripts/testdata/drm-dmesg-scan/ are synthetic lines built from
# the strings in drm-dmesg-scan-README.md; no board log.

here=$(cd "$(dirname "$0")" && pwd)
tool=$here/drm-dmesg-scan.py
data=$here/testdata/drm-dmesg-scan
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

check clean-rk 0 "DMESG-SCAN: rk3588 clean" "$data/clean.txt" --soc rk3588
check clean-2711 0 "DMESG-SCAN: bcm2711 clean" "$data/clean.txt" --soc bcm2711
check clean-2712 0 "DMESG-SCAN: bcm2712 clean" "$data/clean.txt" --soc bcm2712
check rk-count 1 "DMESG-SCAN: rk3588 7 findings" "$data/rk3588.txt" --soc rk3588
# rk-count, whole output: exactly these line numbers and categories, in order.
# Line 3 (the WARN "cut here" banner) and line 9 (a vc4 "HVS underrun", not
# an rk3588 pattern) must stay unmarked.
want_rk='1: flip_done timeout
2: commit_done timeout
4: vblank wait timeout
5: VOP2 POST_BUF_EMPTY / underrun
6: atomic check refusal
7: atomic check refusal
8: other drm error
DMESG-SCAN: rk3588 7 findings'
got_rk=$(python3 -I "$tool" "$data/rk3588.txt" --soc rk3588 2>&1 |
    sed 's/^\([0-9]*: [^:]*\):.*/\1/')
if [ "$got_rk" = "$want_rk" ]; then
    echo "ok   rk-count-lines"
else
    echo "FAIL rk-count-lines: got"; printf '%s\n' "$got_rk"; fail=1
fi
check rk-flip 1 ": flip_done timeout: " "$data/rk3588.txt" --soc rk3588
check rk-commit 1 ": commit_done timeout: " "$data/rk3588.txt" --soc rk3588
check rk-vblank 1 ": vblank wait timeout: " "$data/rk3588.txt" --soc rk3588
check rk-postbuf 1 ": VOP2 POST_BUF_EMPTY / underrun: " "$data/rk3588.txt" --soc rk3588
check rk-refusal 1 ": atomic check refusal: " "$data/rk3588.txt" --soc rk3588
check rk-other 1 ": other drm error: " "$data/rk3588.txt" --soc rk3588
# Real capture, read in place (not copied): observed 2026-11-28, NanoPC-T6.
# Its 14 dmesg lines are bind/init and panthor GPU start-up lines, none of
# them a refused commit, flip timeout or underrun, so the result is clean.
rec=$here/../crates/composition-drm/tests/data/rk3588/debugfs-2026-11-28-dmesg.txt
check rk-recorded-clean 0 "DMESG-SCAN: rk3588 clean" "$rec" --soc rk3588
check 2711-count 1 "DMESG-SCAN: bcm2711 6 findings" "$data/vc4.txt" --soc bcm2711
check 2711-underrun 1 ": vc4 underrun or FIFO: " "$data/vc4.txt" --soc bcm2711
check 2711-commit 1 ": commit_done timeout: " "$data/vc4.txt" --soc bcm2711
check 2712-count 1 "DMESG-SCAN: bcm2712 6 findings" "$data/vc4.txt" --soc bcm2712
check rk-on-vc4-log 1 "DMESG-SCAN: rk3588 6 findings" "$data/vc4.txt" --soc rk3588
check stdin 1 "DMESG-SCAN: bcm2712 6 findings" --soc bcm2712 - < "$data/vc4.txt"
check no-soc 2 "usage" "$data/clean.txt"
check bad-soc 2 "usage" "$data/clean.txt" --soc imx95
check missing-file 2 "cannot read" "$data/none.txt" --soc rk3588
check bad-option 2 "usage" "$data/clean.txt" --soc rk3588 --bogus

# AFBC / cursor lines (synthetic, built from the vendor strings in the README;
# written to a temp file, no board log).
tmp=$(mktemp -d) || exit 2
trap 'rm -rf "$tmp"' EXIT
cat > "$tmp/quirk.txt" <<'EOF'
[   10.000000] rockchip-drm display-subsystem: bound fdd90000.vop
[   55.100000] ------------[ cut here ]------------
[   55.100001] Cluster1 should not be enabled before Cluster0
[   55.100002] [drm:vop2_plane_atomic_check] *ERROR* Unsupported linear rotation(2) format at Cluster0-win0
[   55.100003] vp0 Cluster0-win0 actual_w[1919] should align as 4 pixel when enable afbc
[   55.100004] [drm:vop2_plane_atomic_update] *ERROR* vp0 Cluster0-win0 stride[1000] must align as 64 pixel when enable xmirror/rotate_90/rotate_270[0x2]
[   55.100005] [drm:vop2_plane_atomic_check] *ERROR* Cluster0-win0 afbc and tiled format can't be enabled at same time(modifier: 0x1)
[   55.100006] [drm:vop2_crtc_atomic_flush] *ERROR* Cursor must at the top layer
EOF
want_q='3: Cluster AFBC quirk
4: atomic check refusal
5: AFBC alignment warning
6: AFBC alignment warning
7: atomic check refusal
8: cursor refusal
DMESG-SCAN: rk3572 6 findings'
got_q=$(python3 -I "$tool" "$tmp/quirk.txt" --soc rk3572 2>&1 |
    sed 's/^\([0-9]*: [^:]*\):.*/\1/')
if [ "$got_q" = "$want_q" ]; then
    echo "ok   rk3572-afbc-lines"
else
    echo "FAIL rk3572-afbc-lines: got"; printf '%s\n' "$got_q"; fail=1
fi
check rk3572-quirk 1 ": Cluster AFBC quirk: " "$tmp/quirk.txt" --soc rk3572
# The quirk and the other new strings are vendor-tree only: rk3588 (mainline)
# marks only the 4 generic *ERROR* lines, bcm2712 the same 4.
check rk3588-no-quirk 1 "DMESG-SCAN: rk3588 4 findings" "$tmp/quirk.txt" --soc rk3588
check vc4-no-quirk 1 "DMESG-SCAN: bcm2712 4 findings" "$tmp/quirk.txt" --soc bcm2712
printf '%s\n' '[ 1.0] Cluster1 is fine' '[ 2.0] rockchip-drm: bound vop' \
    '[ 3.0] Cluster0-win0 AFBC enabled' > "$tmp/clean-afbc.txt"
check rk3572-clean-afbc 0 "DMESG-SCAN: rk3572 clean" "$tmp/clean-afbc.txt" --soc rk3572
check rk3572-clean-file 0 "DMESG-SCAN: rk3572 clean" "$data/clean.txt" --soc rk3572

[ "$fail" = 0 ] && echo "drm-dmesg-scan.test.sh: all passed"
exit $fail
