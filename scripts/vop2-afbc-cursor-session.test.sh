#!/bin/bash
# Host test for vop2-afbc-cursor-session.sh: dry-run plan, and a real run
# with fake binaries that echo their arguments (order, logs, markers,
# drm.debug restore). Nothing touches a board.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
s=$here/vop2-afbc-cursor-session.sh
t=$(mktemp -d "${TMPDIR:-/tmp}/vop2-afbc-test.XXXXXX")
trap 'rm -rf "$t"' EXIT
fail() { echo "FAIL: $*" >&2; exit 1; }

bash -n "$s"; bash -n "$0"
mkdir -p "$t/bin"
for b in afbc_probe plane_commit probe props; do
	printf '#!/bin/sh\necho "FAKE %s $*"\n' "$b" > "$t/bin/$b"
	chmod +x "$t/bin/$b"
done
printf '#!/bin/sh\necho "FAKE dmesg"\necho "WARN: fake"\n' > "$t/dmesg"
chmod +x "$t/dmesg"

# order check: every needle appears in this order in $1
in_order() {
	local rest=$1 needle
	shift
	for needle in "$@"; do
		case $rest in *"$needle"*) rest=${rest#*"$needle"} ;; *) fail "missing or out of order: $needle" ;; esac
	done
}

# ---- dry-run, rk3572 ----
out=$("$s" --dry-run --bin-dir "$t/none" --out "$t/dry" --soc rk3572 \
	--cluster1-layer plane=1,format=AR24 --drm-debug 0x1e)
[ ! -e "$t/dry" ] || fail "dry-run wrote output"
in_order "$out" props-before probe-before dmesg-before afbc-one-cluster \
	afbc-cluster1-alone afbc-two-clusters afbc-five-planes cursor-edge-topleft \
	cursor-edge-bottomright cursor-negative-x cursor-scale-up-2x \
	cursor-scale-down-2x dmesg-after props-after
case $out in *"--preset one-cluster"*"--preset two-clusters"*"--preset five-planes"*) ;; *) fail "presets" ;; esac
case $out in *"--allow-cursor"*) ;; *) fail "no --allow-cursor" ;; esac
case $out in *"drm.debug"*) ;; *) fail "no drm.debug plan" ;; esac

# ---- dry-run, rk3588: no cluster1-alone, no cursor ----
out=$("$s" --dry-run --bin-dir "$t/none" --out "$t/dry" --soc rk3588)
case $out in *cursor-edge*|*cursor-scale*|*cluster1-alone*|*allow-cursor*) fail "rk3588 has cursor/cluster1 steps" ;; esac
in_order "$out" afbc-one-cluster afbc-two-clusters afbc-five-planes dmesg-after

# ---- usage errors ----
if "$s" --bin-dir "$t/bin" --out "$t/o" --soc x86 2>/dev/null; then fail "bad soc"; fi
if "$s" --bin-dir "$t/bin" --soc rk3588 2>/dev/null; then fail "no --out"; fi
if "$s" --bin-dir "$t/none" --out "$t/o" --soc rk3588 2>/dev/null; then fail "missing bins"; fi

# ---- real run with fakes, rk3572, drm.debug ----
echo 0 > "$t/dbg"
VOP2_SESSION_DRM_DEBUG_FILE=$t/dbg VOP2_SESSION_DMESG=$t/dmesg \
	"$s" --bin-dir "$t/bin" --out "$t/o" --soc rk3572 --hold-ms 10 \
	--cluster1-layer plane=1,format=AR24 --drm-debug 0x1e --device /dev/dri/cardX > "$t/log"
[ "$(cat "$t/dbg")" = 0 ] || fail "drm.debug not restored"
grep -q 'drm.debug restored to 0' "$t/log" || fail "no restore message"
n=$(ls "$t/o"/[0-9][0-9]-*.txt | wc -l)
[ "$n" = 14 ] || fail "expected 14 logs, got $n"
for i in 01 02 03 04 05 06 07 08 09 10 11 12 13 14; do
	ls "$t/o"/$i-*.txt >/dev/null || fail "log $i missing"
done
grep -q 'FAKE afbc_probe --device /dev/dri/cardX --hold-ms 10 --preset two-clusters' "$t/o"/06-afbc-two-clusters.txt || fail "args"
grep -q 'FAKE plane_commit .*--allow-cursor' "$t/o"/08-cursor-edge-topleft.txt || fail "cursor args"
grep -q 'EXIT=0' "$t/o"/04-afbc-one-cluster.txt || fail "exit not logged"
[ "$(grep -c '^MARKER ' "$t/log")" = 9 ] || fail "marker count"
[ "$(wc -l < "$t/o/markers.log")" = 9 ] || fail "marker file lines"
# marker precedes its step output
in_order "$(cat "$t/log")" "MARKER " "step 04 afbc-one-cluster" "MARKER " "step 05 afbc-cluster1-alone"
grep -q 'dmesg WARN lines' "$t/log" || fail "no warn summary"

# ---- drm.debug restored when a tool is interrupted/fails to write ----
echo 7 > "$t/dbg"
printf '#!/bin/sh\nkill -TERM $PPID\nsleep 1\n' > "$t/bin/props"
VOP2_SESSION_DRM_DEBUG_FILE=$t/dbg VOP2_SESSION_DMESG=$t/dmesg \
	"$s" --bin-dir "$t/bin" --out "$t/o2" --soc rk3588 --drm-debug 0x1e >/dev/null 2>&1 || :
[ "$(cat "$t/dbg")" = 7 ] || fail "drm.debug not restored after TERM"

# ---- no --drm-debug: file untouched ----
echo 3 > "$t/dbg"
printf '#!/bin/sh\necho FAKE props\n' > "$t/bin/props"
VOP2_SESSION_DRM_DEBUG_FILE=$t/dbg VOP2_SESSION_DMESG=$t/dmesg \
	"$s" --bin-dir "$t/bin" --out "$t/o3" --soc rk3588 >/dev/null
[ "$(cat "$t/dbg")" = 3 ] || fail "drm.debug touched without flag"

# ---- forbidden commands / secrets ----
for w in reboot modprobe insmod udevadm systemctl; do
	if grep -v '^[[:space:]]*#' "$s" | grep -q "\b$w\b"; then fail "forbidden command $w"; fi
done
echo "vop2-afbc-cursor-session.test.sh: PASS"
