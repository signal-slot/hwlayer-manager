#!/bin/sh
# Host test for vgem-module-guard.sh with shimmed modinfo, modprobe, sudo,
# /proc/modules and sysfs. Never runs a real modprobe.

here=$(cd "$(dirname "$0")" && pwd)
script=$here/vgem-module-guard.sh
T=$(mktemp -d "${TMPDIR:-/tmp}/vgem-guard-test.XXXXXX") || exit 1
trap 'rm -rf "$T"' EXIT
trap 'exit 1' INT TERM

mkdir "$T/bin" "$T/sys"
# modinfo: prints a filename: line to an existing file unless $T/noship
# exists. With $T/busybox it mimics busybox: "not found", exit 0, no file.
# With $T/builtin it prints the (builtin) marker. With $T/modinfofail it
# fails silently.
cat > "$T/bin/modinfo" <<'SH'
#!/bin/sh
[ ! -e "$SHIM_DIR/modinfofail" ] || exit 1
if [ -e "$SHIM_DIR/busybox" ]; then echo "modinfo: module vgem not found" >&2; exit 0; fi
if [ -e "$SHIM_DIR/builtin" ]; then echo "name:           vgem"; echo "filename:       (builtin)"; exit 0; fi
[ ! -e "$SHIM_DIR/noship" ] || exit 1
echo "filename:       $SHIM_DIR/vgem.ko"
echo "license:        GPL and additional rights"
SH
# sudo shim: logs, requires -n, runs the command.
cat > "$T/bin/sudo" <<'SH'
#!/bin/sh
[ "$1" = -n ] || exit 9
shift
echo "sudo $*" >> "$SHIM_DIR/log"
exec "$@"
SH
# modprobe shim: edits the fake module list; fails if $T/failload / failunload.
cat > "$T/bin/modprobe" <<'SH'
#!/bin/sh
echo "modprobe $*" >> "$SHIM_DIR/log"
if [ "$1" = -r ]; then
	[ ! -e "$SHIM_DIR/failunload" ] || exit 1
	[ ! -e "$SHIM_DIR/stickyunload" ] || { echo "modprobe: sticky" >> "$SHIM_DIR/log"; exit 0; }
	grep -v '^vgem ' "$SHIM_DIR/modules" > "$SHIM_DIR/m.new"
	mv "$SHIM_DIR/m.new" "$SHIM_DIR/modules"
else
	[ ! -e "$SHIM_DIR/failload" ] || exit 1
	echo "vgem 16384 0 - Live 0x0" >> "$SHIM_DIR/modules"
	if [ -e "$SHIM_DIR/leak" ]; then echo "dma_buf_extra 1 0 - Live 0x0" >> "$SHIM_DIR/modules"; fi
fi
SH
chmod +x "$T/bin/"*
SHIM_DIR=$T
export SHIM_DIR
HWL_VGEM_MODINFO=$T/bin/modinfo
HWL_VGEM_MODPROBE=$T/bin/modprobe
HWL_VGEM_SUDO="$T/bin/sudo -n"
HWL_VGEM_PROC_MODULES=$T/modules
HWL_VGEM_SYSDRM=$T/sys
HWL_VGEM_DEVDRM=/dev/dri
HWL_VGEM_MODROOT=$T/lib
HWL_VGEM_UNAME=9.9.9-test
export HWL_VGEM_MODROOT HWL_VGEM_UNAME
export HWL_VGEM_MODINFO HWL_VGEM_MODPROBE HWL_VGEM_SUDO HWL_VGEM_PROC_MODULES HWL_VGEM_SYSDRM HWL_VGEM_DEVDRM
unset HWL_VGEM_STATE_DIR

fails=0
check() {
	d=$1
	shift
	if "$@"; then echo "ok   $d"; else echo "FAIL $d"; fails=$((fails + 1)); fi
}
has() { printf '%s\n' "$1" | grep -qx "$2"; }
eq() { [ "$1" = "$2" ]; }
logged() { grep -qx "$1" "$T/log" 2> /dev/null; }
not_logged() { ! logged "$1"; }

reset() {
	rm -rf "$T/log" "$T/noship" "$T/busybox" "$T/builtin" "$T/modinfofail" "$T/lib" "$T/failload" "$T/failunload" "$T/stickyunload" "$T/leak" "$T/st" "$T/sys"/*
	: > "$T/vgem.ko"
	printf 'snd 1 0 - Live 0x0\nv3d 2 0 - Live 0x0\n' > "$T/modules"
}
# fake sysfs card whose driver link is vgem (card7: no number assumed)
add_vgem_card() {
	mkdir -p "$T/sys/card7/device" "$T/sys/drivers/vgem" "$T/sys/card0/device" "$T/sys/card0-HDMI-A-1"
	ln -s "$T/sys/drivers/vgem" "$T/sys/card7/device/driver"
	mkdir -p "$T/sys/v3ddrv"
	ln -s "$T/sys/v3ddrv" "$T/sys/card0/device/driver"
}
run() { out=$(sh "$script" "$@" 2> /dev/null); rc=$?; }

reset
run detect
check "detect shipped+unloaded" has "$out" "VGEM-GUARD shipped=yes loaded=no"
check "detect no node" has "$out" "VGEM-GUARD node=none"
check "detect exit 0" eq $rc 0

reset; touch "$T/noship"
run detect
check "detect not shipped" has "$out" "VGEM-GUARD shipped=no loaded=no"

reset; echo "vgem 16384 0 - Live 0x0" >> "$T/modules"; add_vgem_card
run detect
check "detect loaded" has "$out" "VGEM-GUARD shipped=yes loaded=yes"
check "detect node via driver, no hard-coded card" has "$out" "VGEM-GUARD node=/dev/dri/card7"

reset; mkdir -p "$T/sys/card3/device"; echo vgem > "$T/sys/card3/device/name"
run detect
check "detect node via name file" has "$out" "VGEM-GUARD node=/dev/dri/card3"

# busybox modinfo: "not found" but exit 0, no file anywhere -> not shipped
reset; touch "$T/busybox"
run detect
check "busybox false positive: shipped=no" has "$out" "VGEM-GUARD shipped=no loaded=no"
run load "$T/st"
check "busybox false positive: not-shipped" has "$out" "VGEM-GUARD not-shipped"
check "busybox false positive: exit 3" eq $rc 3
check "busybox false positive: no modprobe" not_logged "modprobe vgem"

# modinfo names a file that does not exist -> not shipped
reset; rm -f "$T/vgem.ko"
run detect
check "modinfo filename missing file: shipped=no" has "$out" "VGEM-GUARD shipped=no loaded=no"

# modinfo fails but the module file is in the module tree -> shipped
for ext in ko ko.xz ko.zst ko.gz; do
	reset; touch "$T/modinfofail"
	mkdir -p "$T/lib/9.9.9-test/kernel/drivers/gpu/drm"
	: > "$T/lib/9.9.9-test/kernel/drivers/gpu/drm/vgem.$ext"
	run detect
	check "tree vgem.$ext, modinfo failing: shipped=yes" has "$out" "VGEM-GUARD shipped=yes loaded=no"
done

# busybox modinfo plus a file in the tree -> shipped
reset; touch "$T/busybox"
mkdir -p "$T/lib/9.9.9-test/kernel/drivers/gpu/drm"
: > "$T/lib/9.9.9-test/kernel/drivers/gpu/drm/vgem.ko"
run detect
check "busybox modinfo + tree file: shipped=yes" has "$out" "VGEM-GUARD shipped=yes loaded=no"

# a similarly named file or another kernel's tree does not count
reset; touch "$T/modinfofail"
mkdir -p "$T/lib/9.9.9-test/k" "$T/lib/1.0.0/k"
: > "$T/lib/9.9.9-test/k/vgem2.ko"
: > "$T/lib/1.0.0/k/vgem.ko"
run detect
check "other names/kernels: shipped=no" has "$out" "VGEM-GUARD shipped=no loaded=no"

# builtin: nothing to load or unload -> not shipped
reset; touch "$T/builtin"
run detect
check "builtin: shipped=no" has "$out" "VGEM-GUARD shipped=no loaded=no"

# load + restore, guard loaded it
reset; add_vgem_card
run load "$T/st"
check "load prints loaded-by-guard" has "$out" "VGEM-GUARD loaded-by-guard"
check "load prints node" has "$out" "VGEM-GUARD node=/dev/dri/card7"
check "load exit 0" eq $rc 0
check "load used sudo -n modprobe vgem" logged "modprobe vgem"
check "load state marker" test -f "$T/st/loaded-by-guard"
run restore "$T/st"
check "restore same yes" has "$out" "VGEM-GUARD restored same-as-before=yes"
check "restore exit 0" eq $rc 0
check "restore ran modprobe -r" logged "modprobe -r vgem"

# state dir from env
reset
HWL_VGEM_STATE_DIR=$T/st run load
check "load with env state dir" has "$out" "VGEM-GUARD loaded-by-guard"
HWL_VGEM_STATE_DIR=$T/st run restore
check "restore with env state dir" has "$out" "VGEM-GUARD restored same-as-before=yes"

# already loaded: no modprobe, restore must not unload
reset; echo "vgem 16384 0 - Live 0x0" >> "$T/modules"
run load "$T/st"
check "already-loaded" has "$out" "VGEM-GUARD already-loaded"
check "already-loaded exit 0" eq $rc 0
check "already-loaded no modprobe" not_logged "modprobe vgem"
run restore "$T/st"
check "restore keeps preexisting vgem" has "$out" "VGEM-GUARD restored same-as-before=yes"
check "restore no modprobe -r" not_logged "modprobe -r vgem"
check "vgem still listed" grep -q '^vgem ' "$T/modules"

# not shipped
reset; touch "$T/noship"
run load "$T/st"
check "not-shipped" has "$out" "VGEM-GUARD not-shipped"
check "not-shipped exit 3" eq $rc 3
check "not-shipped no modprobe" not_logged "modprobe vgem"

# load fails
reset; touch "$T/failload"
run load "$T/st"
check "load-failed" has "$out" "VGEM-GUARD load-failed"
check "load-failed exit 1" eq $rc 1
check "load-failed no marker" test ! -f "$T/st/loaded-by-guard"

# unload fails
reset; run load "$T/st"; touch "$T/failunload"
run restore "$T/st"
check "unload-failed same=no" has "$out" "VGEM-GUARD restored same-as-before=no"
check "unload-failed exit nonzero" test "$rc" -ne 0

# unload leaves a different module list
reset; touch "$T/leak"; run load "$T/st"
run restore "$T/st"
check "list differs same=no" has "$out" "VGEM-GUARD restored same-as-before=no"
check "list differs exit 1" eq $rc 1

# restore without state
reset
run restore "$T/st"
check "no-state-file" has "$out" "VGEM-GUARD no-state-file"
check "no-state-file exit 2" eq $rc 2
check "no-state-file no modprobe" not_logged "modprobe -r vgem"

# usage
run load
check "load needs state dir" eq $rc 2
run bogus
check "unknown command" eq $rc 2

echo "$fails failed"
[ "$fails" -eq 0 ]
