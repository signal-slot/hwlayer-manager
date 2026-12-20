#!/usr/bin/env bash
# Build the real-device driver of the libliftoff cross-check
# (c/real/driver_real.c, protocol in c/real/PROTOCOL-real.md) with libliftoff
# at the pinned commit and libdrm at a pinned release.
#
# Usage: build-liftoff-aarch64.sh [--host | --native] [--build-dir DIR]
#            [--liftoff-src DIR] [--allow-other-commit]
#
# Modes:
#   (default)  Cross-build for aarch64 Linux on an x86-64 host with clang
#              --target=aarch64-linux-gnu and ld.lld (else the bootstrapped
#              GNU ld): libdrm and libliftoff from pinned sources in
#              $CONNECTED_DEPS_DIR, a Debian arm64 glibc sysroot in
#              $CONNECTED_DEPS_DIR/aarch64-toolchain (the bootstrap of
#              docs/dlm-aarch64.md, route 6), and a fully static driver.
#   --host     Build the driver for this host against the system libdrm
#              (pkg-config), for compile and self-test checks only.
#   --native   Build on an aarch64 board with its own cc. libdrm: the board's
#              (pkg-config libdrm, or LIBDRM_CFLAGS / LIBDRM_LIBS), else the
#              copied libdrm tree in LIBDRM_SRC (needs python3). No network:
#              give the copied libliftoff tree with --liftoff-src. Default
#              build dir /tmp/liftoff-real-build (on the board).
#
# libliftoff is taken from --liftoff-src, else $LIBLIFTOFF_SRC, else
# $CONNECTED_DEPS_DIR/libliftoff (fetched there when missing, cross and host
# modes); libdrm (cross) from $LIBDRM_SRC, else $CONNECTED_DEPS_DIR/libdrm
# (fetched there by commit when missing). Each must be at its pin (git HEAD, or
# for libliftoff a .liftoff-crosscheck-commit marker) unless
# --allow-other-commit. Nothing is vendored. No meson or ninja is needed: the
# seven libliftoff and five libdrm core sources are compiled directly.
#
# Build dirs (cross, host) default to $TMPDIR/liftoff-real-build-{aarch64,host}
# and must be outside the git tree and outside /tmp and /var/tmp.
# The last line printed is the driver's path.
set -euo pipefail

readonly PINNED_COMMIT=c4226a79b7a52f59bb51789b1eda112658609125 # libliftoff c4226a7
readonly LIFTOFF_GIT=https://gitlab.freedesktop.org/emersion/libliftoff.git
readonly LIFTOFF_ARCHIVE="https://gitlab.freedesktop.org/emersion/libliftoff/-/archive/${PINNED_COMMIT}/libliftoff-${PINNED_COMMIT}.tar.gz"
# libdrm (MIT), tag libdrm-2.4.123 = commit 25dec5b9 ("build: bump version to
# 2.4.123"), the pin of scripts/build-dlm-aarch64.sh / docs/dlm-aarch64.md.
readonly LIBDRM_COMMIT=25dec5b91fe4d2638787d033a0b22b6c1dc145e0
readonly LIBDRM_TAG=libdrm-2.4.123
readonly LIBDRM_GIT=https://gitlab.freedesktop.org/mesa/libdrm.git
readonly MARKER=.liftoff-crosscheck-commit
readonly LIFTOFF_FILES=(alloc.c device.c layer.c list.c log.c output.c plane.c)
readonly LIBDRM_FILES=(xf86drm.c xf86drmHash.c xf86drmRandom.c xf86drmSL.c xf86drmMode.c)

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
repo_root="$(cd "$here/../.." && pwd -P)"
driver_src="$here/c/real/driver_real.c"

die() {
	echo "build-liftoff-aarch64.sh: $*" >&2
	exit 1
}
log() {
	echo "build-liftoff-aarch64.sh: $*" >&2
}
have() { command -v "$1" >/dev/null 2>&1; }

mode=cross
allow_other=0
build_dir=""
src_arg=""
while [ $# -gt 0 ]; do
	case "$1" in
	--host | --native)
		[ "$mode" = cross ] || die "give only one of --host and --native"
		mode="${1#--}"
		;;
	--allow-other-commit) allow_other=1 ;;
	--build-dir | --liftoff-src)
		[ $# -ge 2 ] || die "$1 needs a value"
		if [ "$1" = --build-dir ]; then build_dir="$2"; else src_arg="$2"; fi
		shift
		;;
	--build-dir=*) build_dir="${1#--build-dir=}" ;;
	--liftoff-src=*) src_arg="${1#--liftoff-src=}" ;;
	-h | --help)
		sed -n '2,34p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'
		exit 0
		;;
	*) die "unknown argument $1 (see --help)" ;;
	esac
	shift
done

deps_dir="${CONNECTED_DEPS_DIR:-}"
machine="$(uname -m)"
if [ "$mode" = native ]; then
	case "$machine" in
	aarch64 | arm64) ;;
	*) die "--native builds on an aarch64 board; this machine is $machine (use the default cross mode)" ;;
	esac
fi

# --- directories --------------------------------------------------------------

if [ -z "$build_dir" ]; then
	if [ "$mode" = native ]; then
		build_dir=/tmp/liftoff-real-build
	else
		[ -n "${TMPDIR:-}" ] || die "TMPDIR is not set; give --build-dir"
		build_dir="$TMPDIR/liftoff-real-build-$([ "$mode" = host ] && echo host || echo aarch64)"
	fi
fi
if [ "$mode" != native ]; then
	case "$(realpath -m "$build_dir")/" in
	/tmp/* | /var/tmp/*) die "build dir $build_dir is under /tmp or /var/tmp; use \$TMPDIR or --build-dir" ;;
	"$repo_root/"*)
		# Allowed only when git ignores the path (e.g. .selftest-tmp/).
		git -C "$repo_root" check-ignore -q -- "$(realpath -m "$build_dir")" 2>/dev/null ||
			die "build dir $build_dir is inside the git tree"
		;;
	esac
fi
if [ "$mode" = cross ]; then
	[ -n "$deps_dir" ] || die "cross mode needs CONNECTED_DEPS_DIR (sources and sysroot go there)"
	case "$(realpath -m "$deps_dir")/" in
	/tmp/* | /var/tmp/*) die "CONNECTED_DEPS_DIR must not be under /tmp or /var/tmp" ;;
	esac
	for t in clang python3 git file; do have "$t" || die "cross mode needs $t on PATH"; done
fi

# --- libliftoff source --------------------------------------------------------

if [ -n "$src_arg" ]; then
	src="$src_arg"
elif [ -n "${LIBLIFTOFF_SRC:-}" ]; then
	src="$LIBLIFTOFF_SRC"
else
	[ "$mode" != native ] || die "--native needs --liftoff-src DIR (a copy of libliftoff at $PINNED_COMMIT)"
	[ -n "$deps_dir" ] || die "give --liftoff-src, LIBLIFTOFF_SRC or CONNECTED_DEPS_DIR"
	src="$deps_dir/libliftoff"
fi

fetch_liftoff() {
	local dest="$1" parent tmp
	parent="$(dirname "$dest")"
	mkdir -p "$parent"
	tmp="$(mktemp -d "$parent/.libliftoff-fetch.XXXXXX")"
	log "fetching libliftoff into $dest"
	if GIT_TERMINAL_PROMPT=0 git -c credential.helper= clone --quiet "$LIFTOFF_GIT" "$tmp/src" &&
		git -C "$tmp/src" -c advice.detachedHead=false checkout --quiet "$PINNED_COMMIT"; then
		mv "$tmp/src" "$dest"
	else
		log "git clone failed; trying the snapshot archive of $PINNED_COMMIT"
		rm -rf "$tmp/src"
		curl -fsSL -o "$tmp/libliftoff.tar.gz" "$LIFTOFF_ARCHIVE" || die "could not fetch $LIFTOFF_ARCHIVE"
		mkdir "$tmp/unpack"
		tar -xzf "$tmp/libliftoff.tar.gz" -C "$tmp/unpack"
		[ -d "$tmp/unpack/libliftoff-$PINNED_COMMIT" ] || die "archive does not hold libliftoff-$PINNED_COMMIT/"
		echo "$PINNED_COMMIT" >"$tmp/unpack/libliftoff-$PINNED_COMMIT/$MARKER"
		mv "$tmp/unpack/libliftoff-$PINNED_COMMIT" "$dest"
	fi
	rm -rf "$tmp"
}

if [ ! -e "$src" ]; then
	[ "$mode" != native ] || die "$src does not exist"
	fetch_liftoff "$src"
fi
[ -f "$src/include/libliftoff.h" ] && [ -f "$src/alloc.c" ] || die "$src is not a libliftoff source tree"
src="$(cd "$src" && pwd -P)"

# git HEAD, else the first line of a marker file, else empty.
tree_commit() { # DIR
	if [ -e "$1/.git" ] && have git; then
		git -C "$1" rev-parse HEAD 2>/dev/null || true
	elif [ -f "$1/$MARKER" ]; then
		tr -d '[:space:]' <"$1/$MARKER"
	fi
}
check_pin() { # NAME DIR WANT
	local got
	got="$(tree_commit "$2")"
	if [ "$got" != "$3" ]; then
		if [ "$allow_other" -eq 1 ]; then
			log "WARNING: $1 $2 is at '${got:-unknown}', not the pinned $3 (--allow-other-commit)"
		else
			die "$1 $2 is at '${got:-unknown}', not the pinned $3; pass --allow-other-commit to build it anyway"
		fi
	fi
	log "$1: $2 at ${got:-unknown}"
}
check_pin libliftoff "$src" "$PINNED_COMMIT"
commit="$(tree_commit "$src")"

mkdir -p "$build_dir"
build_dir="$(cd "$build_dir" && pwd -P)"

warn=(-std=c11 -Wall -Wextra -Werror -O2 -g)
# A board's compiler may warn about things the host's does not: no -Werror.
[ "$mode" != native ] || warn=(-std=c11 -Wall -Wextra -O2 -g)

# Compiles libdrm's core (the five sources of its meson `libdrm` target)
# without meson: a fixed Linux config.h (the values meson sets on Linux with
# every GPU driver, udev, valgrind and cairo off) and the fourcc table made by
# libdrm's own gen_table_fourcc.py. Objects go to $build_dir/drm-obj.
#   build_libdrm CC_WORDS DRM_SRC
build_libdrm() {
	local -a cc_cmd
	read -r -a cc_cmd <<<"$1"
	local d="$2" gen="$build_dir/drm-gen" obj="$build_dir/drm-obj" f
	have python3 || die "building libdrm from $d needs python3 (gen_table_fourcc.py)"
	rm -rf "$gen" "$obj"
	mkdir -p "$gen" "$obj"
	python3 -I "$d/gen_table_fourcc.py" "$d/include/drm/drm_fourcc.h" \
		"$gen/generated_static_table_fourcc.h"
	cat >"$gen/config.h" <<'EOF'
#define UDEV 0
#define HAVE_LIBDRM_ATOMIC_PRIMITIVES 1
#define HAVE_LIB_ATOMIC_OPS 0
#define HAVE_SYS_SYSCTL_H 0
#define HAVE_SYS_SELECT_H 1
#define HAVE_ALLOCA_H 1
#define MAJOR_IN_SYSMACROS 1
#define HAVE_OPEN_MEMSTREAM 1
#define HAVE_VISIBILITY 1
#define HAVE_EXYNOS 0
#define HAVE_FREEDRENO_KGSL 0
#define HAVE_INTEL 0
#define HAVE_NOUVEAU 0
#define HAVE_RADEON 0
#define HAVE_VC4 0
#define HAVE_VMWGFX 0
#define HAVE_CAIRO 0
#define HAVE_VALGRIND 0
#define _GNU_SOURCE 1
EOF
	for f in "${LIBDRM_FILES[@]}"; do
		"${cc_cmd[@]}" -std=c11 -O2 -g -fvisibility=hidden -include "$gen/config.h" \
			-I"$gen" -I"$d" -I"$d/include/drm" -c "$d/$f" -o "$obj/${f%.c}.o"
	done
}

# Compiles libliftoff's seven sources and the driver and links them (object
# files, no archive step).
#   build_driver CC_WORDS LINK_FLAGS DRM_CFLAGS DRM_LINK OUT
build_driver() {
	local -a cc_cmd link drm_cflags drm_link
	read -r -a cc_cmd <<<"$1"
	read -r -a link <<<"$2"
	read -r -a drm_cflags <<<"$3"
	read -r -a drm_link <<<"$4"
	local out="$5" obj="$build_dir/liftoff-obj" f
	rm -rf "$obj"
	mkdir -p "$obj"
	for f in "${LIFTOFF_FILES[@]}"; do
		"${cc_cmd[@]}" -std=c11 -O2 -g -w -I"$src/include" "${drm_cflags[@]}" \
			-c "$src/$f" -o "$obj/${f%.c}.o"
	done
	"${cc_cmd[@]}" "${warn[@]}" -I"$src/include" "${drm_cflags[@]}" "${link[@]}" -o "$out" \
		"$driver_src" "$obj"/*.o "${drm_link[@]}"
}

out="$build_dir/liftoff-real-driver"

# --- host and native: system compiler -----------------------------------------

if [ "$mode" != cross ]; then
	cc="${CC:-cc}"
	have "$cc" || die "no C compiler '$cc'"
	if [ -n "${LIBDRM_CFLAGS:-}" ] || [ -n "${LIBDRM_LIBS:-}" ]; then
		drm_cflags="${LIBDRM_CFLAGS:-}"
		drm_link="${LIBDRM_LIBS:--ldrm}"
		log "libdrm: LIBDRM_CFLAGS / LIBDRM_LIBS"
	elif have pkg-config && pkg-config --exists 'libdrm >= 2.4.108'; then
		drm_cflags="$(pkg-config --cflags libdrm)"
		drm_link="$(pkg-config --libs libdrm)"
		log "libdrm: pkg-config libdrm $(pkg-config --modversion libdrm)"
	elif [ "$mode" = native ] && [ -n "${LIBDRM_SRC:-}" ]; then
		[ -f "$LIBDRM_SRC/xf86drmMode.c" ] || die "LIBDRM_SRC=$LIBDRM_SRC is not a libdrm source tree"
		log "libdrm: building the core of $LIBDRM_SRC"
		build_libdrm "$cc" "$LIBDRM_SRC"
		drm_cflags="-I$LIBDRM_SRC -I$LIBDRM_SRC/include/drm"
		drm_link="$build_dir/drm-obj/xf86drm.o $build_dir/drm-obj/xf86drmHash.o $build_dir/drm-obj/xf86drmRandom.o $build_dir/drm-obj/xf86drmSL.o $build_dir/drm-obj/xf86drmMode.o"
	else
		die "no libdrm >= 2.4.108: install its headers, set LIBDRM_CFLAGS / LIBDRM_LIBS, or (--native) LIBDRM_SRC"
	fi
	build_driver "$cc" "" "$drm_cflags" "$drm_link" "$out"
	echo "$commit" >"$build_dir/liftoff-commit"
	log "built $mode driver: $(file -b "$out" 2>/dev/null || echo "$out")"
	echo "$out"
	exit 0
fi

# --- cross: toolchain ---------------------------------------------------------

# Same packages, layout and VERSIONS file as scripts/build-dlm-aarch64.sh
# (route 6 of docs/dlm-aarch64.md), so both scripts share one cached sysroot:
# Debian stable arm64 glibc runtime into sysroot/, x86-64 aarch64 binutils into
# host/, each .deb checked against the SHA256 of the Packages index.
bootstrap_toolchain() {
	local tc=$1
	[ -f "$tc/sysroot/usr/lib/aarch64-linux-gnu/libc.a" ] &&
		[ -x "$tc/host/usr/bin/aarch64-linux-gnu-ld" ] && return 0
	for t in ar zstd; do have "$t" || die "sysroot bootstrap needs $t"; done
	log "fetching Debian arm64 sysroot and aarch64 binutils into $tc"
	mkdir -p "$tc"
	python3 -I - "$tc" <<'PY'
import sys, os, io, re, lzma, hashlib, subprocess, tarfile, urllib.request
tc = sys.argv[1]
base = "https://deb.debian.org/debian/"
sets = [
    ("arm64", "sysroot", ["libc6-dev", "libc6", "linux-libc-dev", "libgcc-14-dev",
                          "libgcc-s1", "libcrypt-dev", "libcrypt1"]),
    ("amd64", "host", ["binutils-aarch64-linux-gnu", "binutils-common", "libjansson4",
                       "libsframe1"]),
]
versions = []
for arch, dest, pkgs in sets:
    idx = lzma.decompress(urllib.request.urlopen(base + f"dists/stable/main/binary-{arch}/Packages.xz").read()).decode()
    ents = {}
    for blk in idx.split("\n\n"):
        f = {k: re.search(rf"^{k}: (.+)$", blk, re.M) for k in ("Package", "Filename", "SHA256", "Version")}
        if all(f.values()):
            ents[f["Package"].group(1)] = tuple(f[k].group(1) for k in ("Filename", "SHA256", "Version"))
    out = os.path.join(tc, dest)
    os.makedirs(out, exist_ok=True)
    for p in pkgs:
        fn, sha, ver = ents[p]
        data = urllib.request.urlopen(base + fn).read()
        if hashlib.sha256(data).hexdigest() != sha:
            sys.exit(f"sha256 mismatch for {fn}")
        tmp = os.path.join(tc, "pkg.deb")
        open(tmp, "wb").write(data)
        names = subprocess.run(["ar", "t", tmp], capture_output=True, text=True, check=True).stdout.split()
        m = next(n for n in names if n.startswith("data.tar"))
        raw = subprocess.run(["ar", "p", tmp, m], capture_output=True, check=True).stdout
        if m.endswith(".zst"):
            raw = subprocess.run(["zstd", "-dc"], input=raw, capture_output=True, check=True).stdout
        with tarfile.open(fileobj=io.BytesIO(raw)) as t:
            t.extractall(out, filter="tar")
        os.remove(tmp)
        versions.append(f"{arch} {p} {ver}")
        print("  ", arch, p, ver, file=sys.stderr)
open(os.path.join(tc, "VERSIONS"), "w").write("\n".join(versions) + "\n")
PY
}

tc="$deps_dir/aarch64-toolchain"
if [ -n "${AARCH64_SYSROOT:-}" ]; then
	sysroot="$AARCH64_SYSROOT"
else
	bootstrap_toolchain "$tc"
	sysroot="$tc/sysroot"
fi
[ -f "$sysroot/usr/lib/aarch64-linux-gnu/libc.a" ] || die "$sysroot has no usr/lib/aarch64-linux-gnu/libc.a"
cross_cc="clang --target=aarch64-linux-gnu --sysroot=$sysroot"
if have ld.lld; then
	ld_flag="-fuse-ld=lld"
	ld_desc="ld.lld ($(ld.lld --version | sed -n 1p))"
else
	[ -x "$tc/host/usr/bin/aarch64-linux-gnu-ld" ] || die "no ld.lld and no bootstrapped aarch64-linux-gnu-ld"
	ld_flag="--ld-path=$tc/host/usr/bin/aarch64-linux-gnu-ld"
	ld_desc="GNU ld from $tc/host"
	export LD_LIBRARY_PATH="$tc/host/usr/lib/x86_64-linux-gnu${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
fi
log "cross toolchain: $cross_cc, linker $ld_desc"

# --- cross: libdrm at the pin -------------------------------------------------

drm_src="${LIBDRM_SRC:-$deps_dir/libdrm}"
if [ ! -e "$drm_src" ]; then
	log "libdrm: fetching $LIBDRM_COMMIT ($LIBDRM_TAG) into $drm_src"
	git init -q "$drm_src"
	GIT_TERMINAL_PROMPT=0 git -C "$drm_src" -c credential.helper= fetch -q --depth 1 \
		"$LIBDRM_GIT" "$LIBDRM_COMMIT" || die "could not fetch libdrm $LIBDRM_COMMIT"
	git -C "$drm_src" -c advice.detachedHead=false checkout -q --detach "$LIBDRM_COMMIT"
fi
[ -f "$drm_src/xf86drmMode.c" ] && [ -f "$drm_src/gen_table_fourcc.py" ] ||
	die "$drm_src is not a libdrm source tree"
drm_src="$(cd "$drm_src" && pwd -P)"
check_pin libdrm "$drm_src" "$LIBDRM_COMMIT"
build_libdrm "$cross_cc" "$drm_src"

# --- cross: libliftoff and the static driver ----------------------------------

drm_objs=""
for f in "${LIBDRM_FILES[@]}"; do drm_objs="$drm_objs $build_dir/drm-obj/${f%.c}.o"; done
build_driver "$cross_cc" "$ld_flag -static" "-I$drm_src -I$drm_src/include/drm" "$drm_objs" "$out"

desc="$(file -b "$out")"
log "file: $desc"
case "$desc" in
*"ARM aarch64"*"statically linked"*) ;;
*) die "$out is not a static aarch64 executable: $desc" ;;
esac
{
	echo "libliftoff $commit"
	echo "libdrm $LIBDRM_COMMIT $LIBDRM_TAG"
	echo "compiler $(clang --version | sed -n 1p)"
	echo "linker $ld_desc"
	[ -n "${AARCH64_SYSROOT:-}" ] || [ ! -f "$tc/VERSIONS" ] || sed 's/^/sysroot /' "$tc/VERSIONS"
} >"$build_dir/versions"
echo "$commit" >"$build_dir/liftoff-commit"
log "versions: $build_dir/versions"
echo "$out"
