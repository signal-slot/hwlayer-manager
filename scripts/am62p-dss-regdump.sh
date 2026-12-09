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
# NOT RUN ON A BOARD. Base addresses are from docs/am62p-dss-source.md line 37
# (DSS0 at 0x30200000, from k3-am62p-main.dtsi:1188-1197 and
# tidss_dispc.c:276-286): vidl1 +0x2000, vid +0x6000, ovr1 +0x7000,
# ovr2 +0x8000, vp1 +0xa000, vp2 +0xb000. The GO bit is DISPC_VP_CONTROL bit 5
# (docs/am62p-dss-gobit-source.md, tidss_dispc.c:1155-1164).
# The register OFFSETS inside a region (below) are read from
# tidss_dispc_regs.h @ v6.6 (same text at v6.12) (not observed on hardware); each line names its
# define. They can be overridden through the environment.
#
# Mapping to the parser's names: VP0=vp1, VP1=vp2; OVR0=ovr1, OVR1=ovr2;
# VID0=vidl1, VID1=vid.

# Block bases: drivers/gpu/drm/tidss/tidss_dispc.c (dispc_am62p51_feats, DSS0 regions) and docs/am62p-dss-source.md, TI/Toradex 6.6.163 tree.
BASE_COMMON=${DSS_BASE_COMMON:-0x30200000}
BASE_VP0=${DSS_BASE_VP0:-0x3020a000}
BASE_VP1=${DSS_BASE_VP1:-0x3020b000}
BASE_OVR0=${DSS_BASE_OVR0:-0x30207000}
BASE_OVR1=${DSS_BASE_OVR1:-0x30208000}
BASE_VID0=${DSS_BASE_VID0:-0x30202000}
BASE_VID1=${DSS_BASE_VID1:-0x30206000}

# Offsets: drivers/gpu/drm/tidss/tidss_dispc_regs.h @ v6.6 (same text at v6.12).
OFF_VP_CONTROL=${DSS_OFF_VP_CONTROL:-0x04}               # DISPC_VP_CONTROL, tidss_dispc_regs.h @ v6.6 (same text at v6.12)
# VP interrupt status, in the COMMON region (not the VP region): VP n at 0x7c + 4*n
# (tidss_am65x_common_regs[DISPC_VP_IRQSTATUS_OFF], tidss_dispc.c:124 @ v6.12;
# DISPC_VP_IRQSTATUS(n) = REG(..) + n*4, tidss_dispc_regs.h:68). Read only: the
# driver clears it by writing, this script never does.
OFF_COMMON_VP_IRQSTATUS=${DSS_OFF_COMMON_VP_IRQSTATUS:-0x7c}
OFF_VP_SIZE_SCREEN=${DSS_OFF_VP_SIZE_SCREEN:-0x50}       # DISPC_VP_SIZE_SCREEN, tidss_dispc_regs.h @ v6.6 (same text at v6.12)
# Offsets: drivers/gpu/drm/tidss/tidss_dispc_regs.h @ v6.6 (same text at v6.12) (VID block).
OFF_VID_GLOBAL_ALPHA=${DSS_OFF_VID_GLOBAL_ALPHA:-0x1fc} # DISPC_VID_GLOBAL_ALPHA, tidss_dispc_regs.h @ v6.6 (same text at v6.12)
OFF_VID_SIZE=${DSS_OFF_VID_SIZE:-0x220}                  # DISPC_VID_SIZE, tidss_dispc_regs.h @ v6.6 (same text at v6.12)
OFF_VID_ATTRIBUTES=${DSS_OFF_VID_ATTRIBUTES:-0x20}       # DISPC_VID_ATTRIBUTES, tidss_dispc_regs.h @ v6.6 (same text at v6.12)
# tidss_dispc_regs.h @ v6.6 (same text at v6.12) has only DISPC_VID_K2G_POSITION (0x214, K2G): AM62P keeps the position in OVR ATTRIBUTES, so this line is not meaningful on AM62P.
OFF_VID_POSITION=${DSS_OFF_VID_POSITION:-0x214}          # DISPC_VID_K2G_POSITION, tidss_dispc_regs.h @ v6.6 (same text at v6.12)
# Offsets: drivers/gpu/drm/tidss/tidss_dispc_regs.h @ v6.6 (same text at v6.12) (OVR block).
OFF_OVR_ATTRIBUTES=${DSS_OFF_OVR_ATTRIBUTES:-0x20}       # DISPC_OVR_ATTRIBUTES(n) = 0x20 + 4*n, tidss_dispc_regs.h @ v6.6 (same text at v6.12)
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
