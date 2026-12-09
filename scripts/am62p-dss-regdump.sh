#!/bin/sh
# am62p-dss-regdump.sh - READ-ONLY dump of the AM62P DSS VP and plane registers.
#
# Run from the host:   ssh <board> sh -s < scripts/am62p-dss-regdump.sh
# Output: the `regdump` line format of scripts/am62p-dss-regs.py, on stdout.
#
# READ-ONLY: this script only reads registers (devmem <addr> 32, or
# devmem2 <addr> w). It never writes a register, never installs anything and
# writes no files (stderr of the read tool is discarded).
# If neither devmem nor devmem2 exists, or /dev/mem cannot be read, it prints
# `REGDUMP SKIP: <reason>` and exits 0.
#
# NOT RUN ON A BOARD. Bases and offsets are read from source (not observed
# on hardware); the sources, with tree, commit and line, are in
# scripts/am62p-dss-regdump-README.md ("AM62P table"). In short: the DSS0
# region bases are the reg/reg-names of dss0 in k3-am62p-main.dtsi of the
# Toradex toradex_ti-linux-6.6.y tree (compatible "ti,am62p51-dss", which
# tidss_drv.c binds to dispc_am62p51_feats); the offsets inside a region are
# tidss_dispc_regs.h (same values in Linux v6.6, v6.12, v7.3 and the Toradex
# 6.6 and 6.18 trees). The GO bit is DISPC_VP_CONTROL bit 5. Each base and
# offset can be overridden through the environment.
#
# Mapping to the parser's names: VP0=vp1, VP1=vp2; OVR0=ovr1, OVR1=ovr2;
# VID0=vidl1, VID1=vid. tidss numbers the planes the other way round
# (vid_name = { "vid", "vidl1" }), which is what the OVR ATTRIBUTES CHANNELIN
# field holds; am62p-dss-regs.py translates.

# Block bases: dss0 node, k3-am62p-main.dtsi (Toradex 6.6 tree), reg-names
# common, vidl1, vid, ovr1, ovr2, vp1, vp2 (common1 = 0x30201000 is not read).
BASE_COMMON=${DSS_BASE_COMMON:-0x30200000}
BASE_VP0=${DSS_BASE_VP0:-0x3020a000}
BASE_VP1=${DSS_BASE_VP1:-0x3020b000}
BASE_OVR0=${DSS_BASE_OVR0:-0x30207000}
BASE_OVR1=${DSS_BASE_OVR1:-0x30208000}
BASE_VID0=${DSS_BASE_VID0:-0x30202000}
BASE_VID1=${DSS_BASE_VID1:-0x30206000}

# Offsets: drivers/gpu/drm/tidss/tidss_dispc_regs.h.
OFF_VP_CONTROL=${DSS_OFF_VP_CONTROL:-0x04}               # DISPC_VP_CONTROL
# VP interrupt status, in the COMMON region (not the VP region): VP n at
# 0x7c + 4*n (DISPC_VP_IRQSTATUS(n) = REG(DISPC_VP_IRQSTATUS) + n*4, and
# tidss_am65x_common_regs[DISPC_VP_IRQSTATUS_OFF] = 0x7c, the common_regs of
# dispc_am62p51_feats). tidss_am62_common1_regs has the same 0x7c, so for the
# common1 region set DSS_BASE_COMMON=0x30201000. Bits: FRAMEDONE 0,
# VSYNC_EVEN 1, VSYNC_ODD 2, SYNC_LOST 4 (decoded by am62p-dss-regs.py --irq).
# Read only: the driver clears it by writing, this script never does.
OFF_COMMON_VP_IRQSTATUS=${DSS_OFF_COMMON_VP_IRQSTATUS:-0x7c}
OFF_VP_SIZE_SCREEN=${DSS_OFF_VP_SIZE_SCREEN:-0x50}       # DISPC_VP_SIZE_SCREEN
# VID block.
OFF_VID_GLOBAL_ALPHA=${DSS_OFF_VID_GLOBAL_ALPHA:-0x1fc} # DISPC_VID_GLOBAL_ALPHA
# DISPC_VID_SIZE: tidss writes it only for non-lite planes, so VID0 (vidl1)
# SIZE is not written by Linux.
OFF_VID_SIZE=${DSS_OFF_VID_SIZE:-0x220}                  # DISPC_VID_SIZE
OFF_VID_ATTRIBUTES=${DSS_OFF_VID_ATTRIBUTES:-0x20}       # DISPC_VID_ATTRIBUTES
# Only DISPC_VID_K2G_POSITION (0x214, K2G) exists: AM62P keeps the position in
# OVR ATTRIBUTES, so this line is not meaningful on AM62P.
OFF_VID_POSITION=${DSS_OFF_VID_POSITION:-0x214}          # DISPC_VID_K2G_POSITION
# OVR block.
OFF_OVR_ATTRIBUTES=${DSS_OFF_OVR_ATTRIBUTES:-0x20}       # DISPC_OVR_ATTRIBUTES(n) = 0x20 + 4*n
OVR_LAYERS=2

skip() { echo "REGDUMP SKIP: $1"; exit 0; }

TOOL=
if command -v devmem >/dev/null 2>&1; then
    TOOL=devmem
elif command -v devmem2 >/dev/null 2>&1; then
    TOOL=devmem2
else
    skip "neither devmem nor devmem2 found"
fi
[ -r /dev/mem ] || skip "/dev/mem is not readable"

# rd ADDR -> prints 0x%08x; returns 1 on failure. Read only.
rd() {
    if [ "$TOOL" = devmem ]; then
        v=$(devmem "$1" 32 2>/dev/null) || return 1
    else
        v=$(devmem2 "$1" w 2>/dev/null) || return 1
        v=${v##*: }
    fi
    case $v in
        0x*|0X*) ;;
        *) return 1 ;;
    esac
    v=${v#0[xX]}
    [ -n "$v" ] || return 1
    printf '0x%08x\n' "$((0x$v))" 2>/dev/null
}

FAILED=0
# emit LABEL BASE OFFSET
emit() {
    a=$(printf '0x%x' $(($2 + $3)))
    if val=$(rd "$a") && [ -n "$val" ]; then
        echo "$1 = $val"
    else
        FAILED=$((FAILED + 1))
        echo "# $1: read failed"
    fi
}

# Probe the first register: failing here means /dev/mem is unusable.
a=$(printf '0x%x' $((BASE_VP0 + OFF_VP_CONTROL)))
rd "$a" >/dev/null || skip "cannot read DSS registers through /dev/mem ($TOOL failed at the first read)"

echo "# am62p-dss-regdump (read-only; not run on a board until a report says so)"
for n in 0 1; do
    eval "b=\$BASE_VP$n"
    emit "VP$n CONTROL" "$b" "$OFF_VP_CONTROL"
    emit "VP$n SIZE_SCREEN" "$b" "$OFF_VP_SIZE_SCREEN"
    emit "VP$n IRQSTATUS" "$BASE_COMMON" $((OFF_COMMON_VP_IRQSTATUS + 4 * n))
done
for n in 0 1; do
    eval "b=\$BASE_VID$n"
    emit "VID$n ATTRIBUTES" "$b" "$OFF_VID_ATTRIBUTES"
    emit "VID$n POSITION" "$b" "$OFF_VID_POSITION"
    emit "VID$n SIZE" "$b" "$OFF_VID_SIZE"
    emit "VID$n GLOBAL_ALPHA" "$b" "$OFF_VID_GLOBAL_ALPHA"
done
for n in 0 1; do
    eval "b=\$BASE_OVR$n"
    k=0
    while [ "$k" -lt "$OVR_LAYERS" ]; do
        emit "OVR$n.L$k ATTRIBUTES" "$b" $((OFF_OVR_ATTRIBUTES + 4 * k))
        k=$((k + 1))
    done
done
[ "$FAILED" -eq 0 ] || echo "# $FAILED register read(s) failed"
exit 0
