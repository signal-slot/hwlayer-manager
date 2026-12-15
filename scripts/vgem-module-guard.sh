#!/bin/sh
# vgem-module-guard.sh: load the vgem kernel module for a board run only if
# the board ships it and has it unloaded, then unload it again and prove the
# module list is as it was.
#
# Usage: vgem-module-guard.sh detect
#        vgem-module-guard.sh load [STATEDIR]
#        vgem-module-guard.sh restore [STATEDIR]
#
#   detect   print "VGEM-GUARD shipped=yes|no loaded=yes|no" (see "shipped"
#            below; /proc/modules says loaded) and the vgem DRM node line.
#   load     record the module list in STATEDIR, then `sudo -n modprobe
#            vgem` only when shipped=yes and loaded=no. Prints
#            "VGEM-GUARD loaded-by-guard" (state marker written), or
#            "VGEM-GUARD already-loaded" (exit 0, nothing done), or
#            "VGEM-GUARD not-shipped" (exit 3), or
#            "VGEM-GUARD load-failed" (exit 1). Then prints the node line.
#   restore  `sudo -n modprobe -r vgem` only if the guard loaded it, then
#            compare the module list with the one recorded by load. Prints
#            "VGEM-GUARD restored same-as-before=yes|no"; exit 1 on no or if
#            the unload failed. No recorded state: "VGEM-GUARD no-state-file",
#            exit 2.
#
# "shipped" is yes only when a vgem module file exists: either modinfo
# prints a "filename:" line naming an existing file, or a vgem.ko,
# vgem.ko.xz, vgem.ko.zst or vgem.ko.gz file is found under
# $HWL_VGEM_MODROOT/$(uname -r). The modinfo exit status is NOT trusted:
# busybox modinfo exits 0 after "module vgem not found". A "(builtin)"
# modinfo marker counts as not shipped: a built-in vgem has no file to
# load and cannot be unloaded, so the guard has nothing to do (load would
# report a no-op modprobe and restore would fail to unload it).
#
# STATEDIR is the argument or $HWL_VGEM_STATE_DIR (a directory the caller
# names, e.g. under /tmp on the board). Overrides, for host tests:
#   HWL_VGEM_MODINFO       modinfo command           (default: modinfo)
#   HWL_VGEM_MODPROBE      modprobe command          (default: modprobe)
#   HWL_VGEM_SUDO          sudo command and options  (default: sudo -n)
#   HWL_VGEM_PROC_MODULES  module list file          (default: /proc/modules)
#   HWL_VGEM_SYSDRM        DRM sysfs directory       (default: /sys/class/drm)
#   HWL_VGEM_DEVDRM        DRM device node directory (default: /dev/dri)
#   HWL_VGEM_MODROOT       module tree root          (default: /lib/modules)
#   HWL_VGEM_UNAME         kernel release            (default: uname -r)
#
# Nothing but modprobe of vgem is ever run; no other module is touched.

MODINFO=${HWL_VGEM_MODINFO:-modinfo}
MODPROBE=${HWL_VGEM_MODPROBE:-modprobe}
SUDO=${HWL_VGEM_SUDO:-sudo -n}
PROCMOD=${HWL_VGEM_PROC_MODULES:-/proc/modules}
SYSDRM=${HWL_VGEM_SYSDRM:-/sys/class/drm}
DEVDRM=${HWL_VGEM_DEVDRM:-/dev/dri}
MODROOT=${HWL_VGEM_MODROOT:-/lib/modules}
UNAME=${HWL_VGEM_UNAME:-$(uname -r 2> /dev/null)}

die() { echo "vgem-module-guard: $*" >&2; exit 2; }

# is_shipped: a vgem module file must exist; modinfo's exit status is not
# evidence (busybox modinfo exits 0 for an unknown module).
is_shipped() {
	fn=$("$MODINFO" vgem 2> /dev/null | sed -n 's/^filename:[[:space:]]*//p' | head -n 1)
	if [ -n "$fn" ] && [ -f "$fn" ]; then
		return 0
	fi
	[ -n "$UNAME" ] && [ -d "$MODROOT/$UNAME" ] || return 1
	found=$(find "$MODROOT/$UNAME" \( -name vgem.ko -o -name 'vgem.ko.xz' \
		-o -name 'vgem.ko.zst' -o -name 'vgem.ko.gz' \) 2> /dev/null | head -n 1)
	[ -n "$found" ]
}
is_loaded() { awk '$1 == "vgem" { f = 1 } END { exit !f }' "$PROCMOD" 2> /dev/null; }
module_names() { awk '{ print $1 }' "$PROCMOD" 2> /dev/null | sort; }
yn() { if "$@"; then echo yes; else echo no; fi; }

# print_node: the DRM card whose device driver, device name file or device
# link is vgem; no card number is assumed.
print_node() {
	node=none
	for c in "$SYSDRM"/card*; do
		[ -e "$c/device" ] || continue
		case ${c##*/} in card*[!0-9]*) continue ;; esac
		drv=
		[ -L "$c/device/driver" ] && drv=$(readlink "$c/device/driver")
		nm=
		[ -f "$c/device/name" ] && nm=$(cat "$c/device/name")
		dev=
		[ -L "$c/device" ] && dev=$(readlink "$c/device")
		if [ "${drv##*/}" = vgem ] || [ "$nm" = vgem ] || [ "${dev##*/}" = vgem ]; then
			node=$DEVDRM/${c##*/}
			break
		fi
	done
	echo "VGEM-GUARD node=$node"
}

statedir() {
	d=${1:-${HWL_VGEM_STATE_DIR:-}}
	[ -n "$d" ] || die "$cmd needs a STATEDIR argument or HWL_VGEM_STATE_DIR"
	echo "$d"
}

cmd=${1:-}
case $cmd in
detect)
	echo "VGEM-GUARD shipped=$(yn is_shipped) loaded=$(yn is_loaded)"
	print_node
	;;
load)
	d=$(statedir "${2:-}") || exit 2
	mkdir -p "$d" || die "cannot create $d"
	rm -f "$d/loaded-by-guard"
	module_names > "$d/modules-before" || die "cannot write $d"
	if ! is_shipped; then
		echo "VGEM-GUARD not-shipped"
		exit 3
	fi
	if is_loaded; then
		echo "VGEM-GUARD already-loaded"
		print_node
		exit 0
	fi
	# shellcheck disable=SC2086 # SUDO is a command plus options
	if $SUDO "$MODPROBE" vgem; then
		: > "$d/loaded-by-guard"
		echo "VGEM-GUARD loaded-by-guard"
		print_node
		exit 0
	fi
	echo "VGEM-GUARD load-failed"
	exit 1
	;;
restore)
	d=$(statedir "${2:-}") || exit 2
	if [ ! -f "$d/modules-before" ]; then
		echo "VGEM-GUARD no-state-file"
		exit 2
	fi
	rc=0
	if [ -f "$d/loaded-by-guard" ]; then
		# shellcheck disable=SC2086
		if $SUDO "$MODPROBE" -r vgem; then
			rm -f "$d/loaded-by-guard"
		else
			echo "VGEM-GUARD unload-failed"
			rc=1
		fi
	fi
	module_names > "$d/modules-after"
	if cmp -s "$d/modules-before" "$d/modules-after"; then
		same=yes
	else
		same=no
		rc=1
	fi
	echo "VGEM-GUARD restored same-as-before=$same"
	exit $rc
	;;
*)
	die "usage: vgem-module-guard.sh detect|load [STATEDIR]|restore [STATEDIR]"
	;;
esac
