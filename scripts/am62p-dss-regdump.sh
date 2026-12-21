#!/bin/sh
# am62p-dss-regdump.sh - READ-ONLY dump of the AM62P DSS VP and plane registers.
#
# Run from the host:   ssh <board> sudo -n sh -s < scripts/am62p-dss-regdump.sh
# (/dev/mem is root:kmem 0640 on the Torizon image; sudo drops the caller's
# environment, so pass DSS_* overrides as `sudo -n env DSS_...=... sh -s`.)
# Output: the `regdump` line format of scripts/am62p-dss-regs.py, on stdout.
#
# READ-ONLY. Three read routes, tried in this order:
#   devmem   busybox `devmem <addr> 32`
#   devmem2  `devmem2 <addr> w`
#   python3  one `python3 -I -c` process for the whole dump: opens /dev/mem
#            with os.O_RDONLY|os.O_SYNC, maps each page that holds a wanted
#            register with mmap(prot=PROT_READ, flags=MAP_SHARED) and reads
#            aligned 32-bit words through memoryview(...).cast("I"). It is the
#            read-only method of 3ec4792b:docs/m3-03-am62p/devmem-readonly.py
#            (2026-12-11), in one process instead of one per read.
# No route writes a register, installs anything or creates a file (the read
# tool's stderr is discarded). The route used is printed as `# route: NAME`.
# If no route's tool exists, the path is unreadable or the first read fails,
# it prints `REGDUMP SKIP: <reason>` and exits 0, with nothing before it.
#
# Environment (besides DSS_BASE_* and DSS_OFF_* below):
#   DSS_REGDUMP_FORCE_ROUTE  devmem | devmem2 | python3: use only that route
#                            (for the host test; SKIP if its tool is missing).
#   DSS_DEVMEM_PATH          default /dev/mem. FOR HOST TESTS ONLY: the
#                            python3 route maps this file instead of /dev/mem
#                            (a sparse regular file holding fake registers).
#                            The devmem and devmem2 routes only use it for the
#                            readability check; those tools always read
#                            /dev/mem.
#
# Board runs: the devmem route ran on the Verdin AM62P on 2026-12-11 through
# a read-only stand-in `devmem` (docs/m3-03-am62p-report-2026-12-11.md). The
# python3 route has NOT RUN ON A BOARD; it is tested on the host only. On that
# board Linux drives the second DSS instance: with the default (first
# instance) bases the first read ended in a bus error on 2026-12-11, so set
# each DSS_BASE_* to its default plus 0x20000 (the /proc/iomem regions).
#
# Bases and offsets are read from source (not observed on hardware); the
# sources, with tree, commit and line, are in scripts/am62p-dss-regdump-README.md
# ("AM62P table"). In short: the DSS0 region bases are the reg/reg-names of
# dss0 in k3-am62p-main.dtsi of the Toradex toradex_ti-linux-6.6.y tree
# (compatible "ti,am62p51-dss", which tidss_drv.c binds to
# dispc_am62p51_feats); the offsets inside a region are tidss_dispc_regs.h
# (same values in Linux v6.6, v6.12, v7.3 and the Toradex 6.6 and 6.18 trees).
# The GO bit is DISPC_VP_CONTROL bit 5. Each base and offset can be
# overridden through the environment.
#
# Mapping to the parser's names: VP0=vp1, VP1=vp2; OVR0=ovr1, OVR1=ovr2;
# VID0=vidl1, VID1=vid. tidss numbers the planes the other way round
# (vid_name = { "vid", "vidl1" }), which is what the OVR ATTRIBUTES CHANNELIN
# field holds; am62p-dss-regs.py translates.
#
# Source shorthand below: TDX-6.6 = Toradex linux-toradex
# toradex_ti-linux-6.6.y at 6518833b0f3c3f00392fba77bfc63ca1688dd5e4, paths
# under drivers/gpu/drm/tidss/; v6.12 = Linux tag v6.12 (adc218676eef).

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
# Top-level DISPC_IRQSTATUS_RAW of the common region (`COMMON IRQSTATUS_RAW`):
# tidss_am65x_common_regs[DISPC_IRQSTATUS_RAW_OFF] = 0x28 (TDX-6.6
# tidss_dispc.c:117, v6.12 tidss_dispc.c:117; macro tidss_dispc_regs.h:61).
# tidss never reads it, and there is no per-VP raw status register in these
# sources (so no `VPn IRQSTATUS_RAW` line). Its bit layout is not in tidss.
OFF_COMMON_IRQSTATUS_RAW=${DSS_OFF_COMMON_IRQSTATUS_RAW:-0x28}
OFF_VP_SIZE_SCREEN=${DSS_OFF_VP_SIZE_SCREEN:-0x50}       # DISPC_VP_SIZE_SCREEN
# VID block.
OFF_VID_GLOBAL_ALPHA=${DSS_OFF_VID_GLOBAL_ALPHA:-0x1fc} # DISPC_VID_GLOBAL_ALPHA
# DISPC_VID_SIZE: tidss writes it only for non-lite planes, so VID0 (vidl1)
# SIZE is not written by Linux.
OFF_VID_SIZE=${DSS_OFF_VID_SIZE:-0x220}                  # DISPC_VID_SIZE
# DISPC_VID_ATTRIBUTES; tidss sets bit 7 (horizontal resize), bit 8
# (vertical resize) and bit 21 (vertical 5 taps) in dispc_vid_set_scaling
# (TDX-6.6 tidss_dispc.c:2030-2048), non-lite planes only.
OFF_VID_ATTRIBUTES=${DSS_OFF_VID_ATTRIBUTES:-0x20}       # DISPC_VID_ATTRIBUTES
# Only DISPC_VID_K2G_POSITION (0x214, K2G) exists: AM62P keeps the position in
# OVR ATTRIBUTES, so this line is not meaningful on AM62P.
OFF_VID_POSITION=${DSS_OFF_VID_POSITION:-0x214}          # DISPC_VID_K2G_POSITION
# Scaler and fetch registers (TDX-6.6 tidss_dispc_regs.h line; same value in
# v6.12). dispc_plane_setup (TDX-6.6 tidss_dispc.c:2240-2311) writes
# PICTURE_SIZE (:2260, (in_w-1) | (in_h-1)<<16), PIXEL_INC (:2265/:2268,
# pixinc(xinc, cpp)) and ROW_INC (:2271) for every plane, lite or not; FIRH
# (:2069) and FIRV (:2076) only through dispc_vid_set_scaling, which runs
# only for non-lite planes (:2296) and only when that axis scales. So on
# VID0 (vidl1) FIRH/FIRV are not written by tidss. FIRH2/FIRV2 (0x60/0x68)
# are written for YUV formats only (:2051-2065), so they are not read here.
OFF_VID_PICTURE_SIZE=${DSS_OFF_VID_PICTURE_SIZE:-0x20c}  # DISPC_VID_PICTURE_SIZE, line 143
OFF_VID_FIRH=${DSS_OFF_VID_FIRH:-0x5c}                   # DISPC_VID_FIRH, line 114
OFF_VID_FIRV=${DSS_OFF_VID_FIRV:-0x64}                   # DISPC_VID_FIRV, line 116
OFF_VID_PIXEL_INC=${DSS_OFF_VID_PIXEL_INC:-0x210}        # DISPC_VID_PIXEL_INC, line 144
OFF_VID_ROW_INC=${DSS_OFF_VID_ROW_INC:-0x21c}            # DISPC_VID_ROW_INC, line 147
# Accumulators: tidss never writes any DISPC_VID_ACCU* register (no use in
# TDX-6.6 or v6.12 tidss_dispc.c); they hold reset or firmware values.
OFF_VID_ACCU_H0=${DSS_OFF_VID_ACCU_H0:-0x00}             # DISPC_VID_ACCUH_0, line 96
OFF_VID_ACCU_V0=${DSS_OFF_VID_ACCU_V0:-0x10}             # DISPC_VID_ACCUV_0, line 100
# OVR block.
OFF_OVR_ATTRIBUTES=${DSS_OFF_OVR_ATTRIBUTES:-0x20}       # DISPC_OVR_ATTRIBUTES(n) = 0x20 + 4*n
# Default (background) colour: dispc_vp_set_default_color (TDX-6.6
# tidss_dispc.c:1330-1341) writes ARGB12121212 bits 31:0 to DEFAULT_COLOR and
# bits 47:32 to DEFAULT_COLOR2; dispc_vp_setup always passes 0 (:2951).
OFF_OVR_DEFAULT_COLOR=${DSS_OFF_OVR_DEFAULT_COLOR:-0x08}   # DISPC_OVR_DEFAULT_COLOR, line 169
OFF_OVR_DEFAULT_COLOR2=${DSS_OFF_OVR_DEFAULT_COLOR2:-0x0c} # DISPC_OVR_DEFAULT_COLOR2, line 170
OVR_LAYERS=2

DEVMEM_PATH=${DSS_DEVMEM_PATH:-/dev/mem}

skip() { echo "REGDUMP SKIP: $1"; exit 0; }

have() { command -v "$1" >/dev/null 2>&1; }

ROUTE=
case ${DSS_REGDUMP_FORCE_ROUTE:-} in
    '')
        if have devmem; then ROUTE=devmem
        elif have devmem2; then ROUTE=devmem2
        elif have python3; then ROUTE=python3
        else skip "none of devmem, devmem2 or python3 found"
        fi ;;
    devmem|devmem2|python3)
        ROUTE=$DSS_REGDUMP_FORCE_ROUTE
        have "$ROUTE" || skip "DSS_REGDUMP_FORCE_ROUTE=$ROUTE but $ROUTE not found" ;;
    *) skip "unknown DSS_REGDUMP_FORCE_ROUTE '$DSS_REGDUMP_FORCE_ROUTE' (devmem, devmem2 or python3)" ;;
esac
[ -r "$DEVMEM_PATH" ] || skip "$DEVMEM_PATH is not readable"

HEADER="# am62p-dss-regdump (read-only; not run on a board until a report says so)
# route: $ROUTE"
[ "$ROUTE" = python3 ] && HEADER="$HEADER-mmap"

# Read-only reader for the python3 route. argv[1] = path, argv[2] = lines
# "LABEL|ADDR". Prints one line per item, in order, flushed: "LABEL = 0x%08x"
# or "# LABEL: read failed". Exit 3 if the path cannot be opened. A bus error
# kills the process; the shell then marks the missing lines as failed.
PYREAD='
import mmap, os, sys
try:
    fd = os.open(sys.argv[1], os.O_RDONLY | os.O_SYNC)
except OSError:
    sys.exit(3)
pg = mmap.PAGESIZE
pages = {}
for item in sys.argv[2].split("\n"):
    if not item:
        continue
    label, _, addr = item.partition("|")
    try:
        a = int(addr, 0)
        if a < 0 or a % 4:
            raise ValueError(addr)
        base = a - a % pg
        if base not in pages:
            m = mmap.mmap(fd, pg, flags=mmap.MAP_SHARED, prot=mmap.PROT_READ,
                          offset=base)
            pages[base] = memoryview(m).cast("I")
        v = pages[base][(a - base) // 4]
    except (OSError, ValueError, IndexError, OverflowError, TypeError):
        print("# %s: read failed" % label, flush=True)
        continue
    print("%s = 0x%08x" % (label, v), flush=True)
'

# rd ADDR -> prints 0x%08x; returns 1 on failure. Read only. devmem routes.
rd() {
    if [ "$ROUTE" = devmem ]; then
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
ITEMS=
NL='
'
# emit LABEL BASE OFFSET: devmem routes read and print now; the python3 route
# collects "LABEL|ADDR" for its single process.
emit() {
    a=$(printf '0x%x' $(($2 + $3)))
    if [ "$ROUTE" = python3 ]; then
        ITEMS="$ITEMS$1|$a$NL"
    elif val=$(rd "$a") && [ -n "$val" ]; then
        echo "$1 = $val"
    else
        FAILED=$((FAILED + 1))
        echo "# $1: read failed"
    fi
}

# The register list, in output order. The first line (VP0 CONTROL) is the
# probe: if it fails the script prints SKIP.
registers() {
    for n in 0 1; do
        eval "b=\$BASE_VP$n"
        emit "VP$n CONTROL" "$b" "$OFF_VP_CONTROL"
        emit "VP$n SIZE_SCREEN" "$b" "$OFF_VP_SIZE_SCREEN"
        emit "VP$n IRQSTATUS" "$BASE_COMMON" $((OFF_COMMON_VP_IRQSTATUS + 4 * n))
    done
    emit "COMMON IRQSTATUS_RAW" "$BASE_COMMON" "$OFF_COMMON_IRQSTATUS_RAW"
    for n in 0 1; do
        eval "b=\$BASE_VID$n"
        emit "VID$n ATTRIBUTES" "$b" "$OFF_VID_ATTRIBUTES"
        emit "VID$n POSITION" "$b" "$OFF_VID_POSITION"
        emit "VID$n SIZE" "$b" "$OFF_VID_SIZE"
        emit "VID$n GLOBAL_ALPHA" "$b" "$OFF_VID_GLOBAL_ALPHA"
        emit "VID$n PICTURE_SIZE" "$b" "$OFF_VID_PICTURE_SIZE"
        emit "VID$n FIRH" "$b" "$OFF_VID_FIRH"
        emit "VID$n FIRV" "$b" "$OFF_VID_FIRV"
        emit "VID$n PIXEL_INC" "$b" "$OFF_VID_PIXEL_INC"
        emit "VID$n ROW_INC" "$b" "$OFF_VID_ROW_INC"
        emit "VID$n ACCU_H0" "$b" "$OFF_VID_ACCU_H0"
        emit "VID$n ACCU_V0" "$b" "$OFF_VID_ACCU_V0"
    done
    for n in 0 1; do
        eval "b=\$BASE_OVR$n"
        k=0
        while [ "$k" -lt "$OVR_LAYERS" ]; do
            emit "OVR$n.L$k ATTRIBUTES" "$b" $((OFF_OVR_ATTRIBUTES + 4 * k))
            k=$((k + 1))
        done
        emit "OVR$n DEFAULT_COLOR" "$b" "$OFF_OVR_DEFAULT_COLOR"
        emit "OVR$n DEFAULT_COLOR2" "$b" "$OFF_OVR_DEFAULT_COLOR2"
    done
}

if [ "$ROUTE" = python3 ]; then
    registers
    OUT=$(python3 -I -c "$PYREAD" "$DEVMEM_PATH" "$ITEMS" 2>/dev/null)
    rc=$?
    [ "$rc" -ne 3 ] || skip "cannot open $DEVMEM_PATH read-only (python3)"
    case $OUT in
        "VP0 CONTROL = 0x"*) ;;
        *) skip "cannot read DSS registers through $DEVMEM_PATH (python3 failed at the first read, status $rc)" ;;
    esac
    echo "$HEADER"
    echo "$OUT"
    # Count printed and failed lines (shell only: no grep or wc needed).
    got=0
    while IFS= read -r line; do
        got=$((got + 1))
        case $line in "# "*": read failed") FAILED=$((FAILED + 1)) ;; esac
    done <<EOF
$OUT
EOF
    # Lines the process did not print (it died, e.g. on a bus error).
    i=0
    while IFS= read -r item; do
        [ -n "$item" ] || continue
        i=$((i + 1))
        if [ "$i" -gt "$got" ]; then
            echo "# ${item%%|*}: read failed"
            FAILED=$((FAILED + 1))
        fi
    done <<EOF
$ITEMS
EOF
else
    # Probe the first register: failing here means /dev/mem is unusable.
    a=$(printf '0x%x' $((BASE_VP0 + OFF_VP_CONTROL)))
    rd "$a" >/dev/null || skip "cannot read DSS registers through /dev/mem ($ROUTE failed at the first read)"
    echo "$HEADER"
    registers
fi
[ "$FAILED" -eq 0 ] || echo "# $FAILED register read(s) failed"
exit 0
