#!/bin/sh
# Rebuild the M3-03 link probe (tests/board/am62p_r5f_m3_03_link) and re-read
# its map: which object supplies __aeabi_memclr4 and friends (M3-05).
#
# Usage: scripts/check-am62p-m3-03-link.sh [-d BUILD_DIR]
# Environment: YAKOGL_DIR, ZEPHYR_WORKSPACE, ZEPHYR_SDK_INSTALL_DIR (all
#   required) and west on PATH. Any missing: "SKIP: <reason>", exit 0.
#   Default build dir: $TMPDIR/am62p-m3-03-link (never /tmp).
# Test hook: M3_03_LINK_MAP=FILE skips the environment checks and the build
#   and reads FILE as zephyr.map.
# Output: one "SYMBOL <name>: <supplier>" line per symbol, then
#   "LINK PASS" or "LINK FAIL: <reason>".
# Exit: 0 pass or skip; 1 link failed or __aeabi_memclr4 is not supplied by a
#   member of libcomposition_engine.a; 2 usage error.
# Host only; not a board result and not run by check-all.sh.
set -eu

case $0 in */*) d=${0%/*} ;; *) d=. ;; esac
root=$(cd "$d/.." && pwd)
bdir=
while getopts d: o; do
    case $o in
        d) bdir=$OPTARG ;;
        *) echo "usage: $0 [-d BUILD_DIR]" >&2; exit 2 ;;
    esac
done

fail() { echo "LINK FAIL: $1"; exit 1; }

if [ -n "${M3_03_LINK_MAP:-}" ]; then
    map=$M3_03_LINK_MAP
    [ -r "$map" ] || fail "cannot read map $map"
else
    for v in YAKOGL_DIR ZEPHYR_WORKSPACE ZEPHYR_SDK_INSTALL_DIR; do
        eval "val=\${$v:-}"
        [ -n "$val" ] || { echo "SKIP: $v is not set"; exit 0; }
    done
    command -v west >/dev/null 2>&1 || { echo "SKIP: west not found on PATH"; exit 0; }
    [ -d "$YAKOGL_DIR/driver" ] || { echo "SKIP: \$YAKOGL_DIR/driver is not a directory"; exit 0; }
    [ -d "$ZEPHYR_WORKSPACE" ] || { echo "SKIP: \$ZEPHYR_WORKSPACE is not a directory"; exit 0; }
    if [ -z "$bdir" ]; then
        [ -n "${TMPDIR:-}" ] || { echo "SKIP: TMPDIR is not set and no -d given"; exit 0; }
        bdir=$TMPDIR/am62p-m3-03-link
    fi
    case $bdir in /tmp|/tmp/*) echo "LINK FAIL: build dir must not be under /tmp"; exit 2 ;; esac
    probe=$root/tests/board/am62p_r5f_m3_03_link
    log=$bdir.log
    mkdir -p "$(dirname "$bdir")"
    echo "building the link probe in $bdir"
    # Same command as tests/board/am62p_r5f_m3_03_link/README.md, "Build".
    if ! (cd "$ZEPHYR_WORKSPACE" && west build -p always -b verdin_am62p/am62p54/mcu_r5f0_0 \
            -d "$bdir" "$probe" -- \
            -DBOARD_ROOT="$root/tests/board" -DSOC_ROOT="$root/tests/board" -DDTS_ROOT="$root/tests/board" \
            -DZEPHYR_EXTRA_MODULES="$YAKOGL_DIR/driver" -DZEPHYR_SDK_INSTALL_DIR="$ZEPHYR_SDK_INSTALL_DIR") \
            >"$log" 2>&1; then
        tail -n 20 "$log"
        fail "west build failed (log: $log)"
    fi
    map=$bdir/zephyr/zephyr.map
    [ -r "$map" ] || fail "no $map after the build"
fi

out=$(python3 "$root/scripts/map-symbol-provider.py" "$map" \
    __aeabi_memclr4 __aeabi_memclr8 memset memcpy) || true
supp=
for s in __aeabi_memclr4 __aeabi_memclr8 memset memcpy; do
    line=$(printf '%s\n' "$out" | grep "^SYMBOL $s: " | head -n 1 || true)
    if [ -z "$line" ]; then
        echo "SYMBOL $s: not in map"
        [ "$s" != __aeabi_memclr4 ] || fail "__aeabi_memclr4 is not in the map"
        continue
    fi
    # keep only the object; drop " section <s> addr <a>"
    sup=${line#"SYMBOL $s: "}
    sup=${sup%% section *}
    echo "SYMBOL $s: $sup"
    [ "$s" != __aeabi_memclr4 ] || supp=$sup
done

case $supp in
    libcomposition_engine.a\(*\)) echo "LINK PASS" ;;
    *) fail "__aeabi_memclr4 is supplied by '$supp', not by a member of libcomposition_engine.a" ;;
esac
