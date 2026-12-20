#!/bin/sh
# Cross-build Weston 15.0.2 with the AGL drm-lease patches (a drm-lease-manager
# lease client), plus libdlmclient, drm-lease-manager and every library the
# OK3572-C Buildroot userland lacks or has in an unmeasured version, for
# aarch64 Linux (glibc), into ONE private prefix that runs from e.g. /tmp/wl
# on the board without installing anything into the image.
# See docs/weston-lease-aarch64.md.
#
# Usage: scripts/build-weston-lease-aarch64.sh [DEPS_DIR]
#   DEPS_DIR  where sources and the bootstrapped toolchain go (default:
#             $CONNECTED_DEPS_DIR).  Never /tmp or /var/tmp.
# Environment:
#   BUILD_DIR   build tree (default: $TMPDIR/weston-lease-aarch64-build, else
#               <repo>/target/weston-lease-aarch64-build).  Never /tmp or
#               /var/tmp.
#   WL_PREFIX   the prefix the tree is built for, i.e. where it will live on
#               the board (default /tmp/wl).  Only the board path; nothing is
#               written there on the build host.  Must be absolute.
#   WL_JOBS     ninja -j value (default: ninja's own).
#   WESTON_FD_FIX
#               1 (default) applies our own one-line fix `int drm_fd = -1;` in
#               frontend/drm-lease.c after the three AGL patches; 0 builds the
#               AGL patches exactly as they are.
#   <NAME>_COMMIT, <NAME>_URL
#               override a pin (full 40-hex commit hash only) or a source URL,
#               for NAME in WESTON, METAAGL, DLM, LIBDRM, TOML, LIBSEAT,
#               WAYLAND, WLPROTO, LIBFFI, EXPAT, PIXMAN, ZLIB, LIBPNG, CAIRO,
#               XKBCOMMON, LIBEVDEV, MTDEV, LIBINPUT, DISPLAYINFO.
# Output: $BUILD_DIR/stage$WL_PREFIX (the prefix tree, with bin/weston-lease
# as the entry point) and $BUILD_DIR/weston-lease-aarch64.tar.gz (runtime
# files only); `file`, NEEDED/RUNPATH and the highest GLIBC_ symbol version
# are printed at the end.
#
# Toolchain: clang (host) for code generation, a Debian bookworm arm64 sysroot
# (glibc 2.36, so the GLIBC_ floor of the result is <= 2.36) and Debian
# bookworm's x86-64 build of aarch64 GNU binutils plus bison/m4, all
# downloaded over https, SHA256-checked against the Packages index and
# unpacked under $DEPS_DIR/weston-aarch64-toolchain (no root, nothing
# installed).  Host tools needed: git, meson (>= 1.1), ninja, pkg-config,
# cmake, cc (native, for wayland-scanner), clang, clang++, python3, ar,
# zstd, xz, file, readelf, objdump.
#
# Every source is pinned by commit hash only, never by tag or branch name
# (same fetch logic as scripts/build-dlm-aarch64.sh).
#
# POSIX sh (runs under dash and bash); no bash features, no `local`.
set -eu

# ---- pins (tag names in comments are for reference only) -------------------
WESTON_URL=${WESTON_URL:-https://gitlab.freedesktop.org/wayland/weston.git}
WESTON_COMMIT=${WESTON_COMMIT:-de09947fc128d4c7af3d8e292a1044a812aee954}      # 15.0.2
METAAGL_URL=${METAAGL_URL:-https://gerrit.automotivelinux.org/gerrit/AGL/meta-agl}
METAAGL_COMMIT=${METAAGL_COMMIT:-3cb893411904a7fe1ff27e9c76011c8210f012ce}    # meta-agl-drm-lease patches
DLM_URL=${DLM_URL:-https://gerrit.automotivelinux.org/gerrit/src/drm-lease-manager}
DLM_COMMIT=${DLM_COMMIT:-68c48758c46d93c8e83abb2fb1ec168fa13d1a53}            # same as build-dlm-aarch64.sh
LIBDRM_URL=${LIBDRM_URL:-https://gitlab.freedesktop.org/mesa/libdrm.git}
LIBDRM_COMMIT=${LIBDRM_COMMIT:-25dec5b91fe4d2638787d033a0b22b6c1dc145e0}      # libdrm-2.4.123
TOML_URL=${TOML_URL:-https://github.com/cktan/tomlc99}
TOML_COMMIT=${TOML_COMMIT:-62ce93ceb713dc49909d0fef1411f9d37bef83f2}          # master (2026-11-28)
LIBSEAT_URL=${LIBSEAT_URL:-https://git.sr.ht/~kennylevinsen/seatd}
LIBSEAT_COMMIT=${LIBSEAT_COMMIT:-daa8196e10b180b8b0caeafa8e5f860eb1bd6706}    # 0.9.3
WAYLAND_URL=${WAYLAND_URL:-https://gitlab.freedesktop.org/wayland/wayland.git}
WAYLAND_COMMIT=${WAYLAND_COMMIT:-a9fec8dd65977c57f4039ced34327204d9b9d779}    # 1.23.1
WLPROTO_URL=${WLPROTO_URL:-https://gitlab.freedesktop.org/wayland/wayland-protocols.git}
WLPROTO_COMMIT=${WLPROTO_COMMIT:-88223018d1b578d0d8869866da66d9608e05f928}    # 1.47
LIBFFI_URL=${LIBFFI_URL:-https://gitlab.freedesktop.org/gstreamer/meson-ports/libffi.git}
LIBFFI_COMMIT=${LIBFFI_COMMIT:-83d0cfd00d7d37af4b4349511d29f1f0512621b3}      # branch meson (2026-12-20)
EXPAT_URL=${EXPAT_URL:-https://github.com/libexpat/libexpat.git}
EXPAT_COMMIT=${EXPAT_COMMIT:-f31adfd584b7f6c50bbf4d22eb928538ffc9145a}        # R_2_7_5 (host only)
PIXMAN_URL=${PIXMAN_URL:-https://gitlab.freedesktop.org/pixman/pixman.git}
PIXMAN_COMMIT=${PIXMAN_COMMIT:-46655e15671e1ca62d699821d75a85d341d7229c}      # pixman-0.44.2
ZLIB_URL=${ZLIB_URL:-https://github.com/madler/zlib.git}
ZLIB_COMMIT=${ZLIB_COMMIT:-51b7f2abdade71cd9bb0e7a373ef2610ec6f9daf}          # v1.3.1
LIBPNG_URL=${LIBPNG_URL:-https://github.com/pnggroup/libpng.git}
LIBPNG_COMMIT=${LIBPNG_COMMIT:-cd952f49f95bb27154ae77dbb103032d95f6e580}      # v1.6.59
CAIRO_URL=${CAIRO_URL:-https://gitlab.freedesktop.org/cairo/cairo.git}
CAIRO_COMMIT=${CAIRO_COMMIT:-4541e0cd3a751b85e52e2a83d02ac6145a5efa85}        # 1.18.4
XKBCOMMON_URL=${XKBCOMMON_URL:-https://github.com/xkbcommon/libxkbcommon.git}
XKBCOMMON_COMMIT=${XKBCOMMON_COMMIT:-7a31e3585edf78be281559377e26d15f8c4bc655} # xkbcommon-1.7.0
LIBEVDEV_URL=${LIBEVDEV_URL:-https://gitlab.freedesktop.org/libevdev/libevdev.git}
LIBEVDEV_COMMIT=${LIBEVDEV_COMMIT:-a158f468affb059669189454a52b0d78c563618b}  # libevdev-1.13.7
MTDEV_URL=${MTDEV_URL:-https://bitmath.org/git/mtdev.git}
MTDEV_COMMIT=${MTDEV_COMMIT:-9035c2225494b80b02e985fc7ee77880e0bd6993}        # v1.1.7
LIBINPUT_URL=${LIBINPUT_URL:-https://gitlab.freedesktop.org/libinput/libinput.git}
LIBINPUT_COMMIT=${LIBINPUT_COMMIT:-917783150a5bab7d55eedc5714f1b49b192426ac}  # 1.29.2
DISPLAYINFO_URL=${DISPLAYINFO_URL:-https://gitlab.freedesktop.org/emersion/libdisplay-info.git}
DISPLAYINFO_COMMIT=${DISPLAYINFO_COMMIT:-66b802d05b374cd8f388dc6ad1e7ae4f08cb3300} # 0.2.0

# The three AGL drm-lease patches, in the order of weston_agl-drm-lease.inc.
AGL_PATCH_DIR=meta-agl-drm-lease/recipes-graphics/weston/weston
AGL_PATCHES="0001-backend-drm-Add-method-to-import-DRM-fd.patch
0002-Add-DRM-lease-support.patch
0001-compositor-do-not-request-repaint-in-output_enable.patch"

PINNED="WESTON METAAGL DLM LIBDRM TOML LIBSEAT WAYLAND WLPROTO LIBFFI EXPAT PIXMAN ZLIB LIBPNG CAIRO XKBCOMMON LIBEVDEV MTDEV LIBINPUT DISPLAYINFO"

die() { echo "build-weston-lease-aarch64: $*" >&2; exit 1; }
say() { echo "build-weston-lease-aarch64: $*"; }
have() { command -v "$1" >/dev/null 2>&1; }

not_tmp() { # refuse /tmp and /var/tmp (memory-backed on some machines)
  case "$(realpath -m "$2")" in
    /tmp|/tmp/*|/var/tmp|/var/tmp/*) die "$1 must not be under /tmp or /var/tmp: $2" ;;
  esac
}

# ---- pins and directories (checked before anything else) -------------------
check_pin() { # NAME VALUE: exactly 40 lowercase hex digits
  case $2 in
    *[!0-9a-f]*) ;;
    *) [ ${#2} -eq 40 ] && return 0 ;;
  esac
  die "$1 must be a full 40-hex commit hash, got '$2'"
}
for n in $PINNED; do
  eval "v=\${${n}_COMMIT}"
  check_pin "${n}_COMMIT" "$v"
done
case ${WESTON_FD_FIX:-1} in 0|1) ;; *) die "WESTON_FD_FIX must be 0 or 1" ;; esac
WL_PREFIX=${WL_PREFIX:-/tmp/wl}
case $WL_PREFIX in
  /*) ;;
  *) die "WL_PREFIX must be an absolute path, got '$WL_PREFIX'" ;;
esac
case $WL_PREFIX in
  *[!A-Za-z0-9/._-]*) die "WL_PREFIX may only contain A-Z a-z 0-9 / . _ -" ;;
esac
WL_PREFIX=${WL_PREFIX%/}
[ -n "$WL_PREFIX" ] || die "WL_PREFIX must not be /"
case ${WL_JOBS:-} in
  ''|*[!0-9]*) [ -z "${WL_JOBS:-}" ] || die "WL_JOBS must be a number" ;;
esac
ROOT=$(cd "$(dirname "$0")/.." && pwd)
DEPS=${1:-${CONNECTED_DEPS_DIR:-}}
[ -n "$DEPS" ] || die "no source directory: pass one as argument or set CONNECTED_DEPS_DIR"
BUILD=${BUILD_DIR:-${TMPDIR:+$TMPDIR/weston-lease-aarch64-build}}
BUILD=${BUILD:-$ROOT/target/weston-lease-aarch64-build}
not_tmp "source directory" "$DEPS"
not_tmp "build directory" "$BUILD"

# ---- host tools (before any network access) ---------------------------------
missing=
for t in git meson ninja pkg-config cmake cc clang clang++ python3 ar zstd xz file readelf objdump; do
  have "$t" || missing="$missing $t"
done
[ -z "$missing" ] || die "missing host tool(s):$missing (see docs/weston-lease-aarch64.md, 'Host tools')"
mv=$(meson --version 2>/dev/null) || mv=0.0
mmaj=${mv%%.*}; mmin=${mv#*.}; mmin=${mmin%%.*}
case "$mmaj.$mmin" in
  *[!0-9.]*|.*|*.) die "cannot read the meson version ('$mv')" ;;
esac
if [ "$mmaj" -lt 1 ] || { [ "$mmaj" -eq 1 ] && [ "$mmin" -lt 1 ]; }; then
  die "meson $mv is too old; need >= 1.1 (libinput, weston)"
fi

DEPS=$(realpath -m "$DEPS")
BUILD=$(realpath -m "$BUILD")
mkdir -p "$DEPS" "$BUILD"
TC=$DEPS/weston-aarch64-toolchain
STAGE=$BUILD/stage
P=$WL_PREFIX
PFX=$STAGE$P            # the prefix tree on the build host
HOSTP=$BUILD/host       # native build tools (wayland-scanner, expat)
LOGS=$BUILD/logs
mkdir -p "$LOGS"

# ---- toolchain: Debian bookworm arm64 sysroot + aarch64 binutils ------------
# bookworm = glibc 2.36: whatever we link can need at most GLIBC_2.36 (the
# board's glibc version was not measured; Buildroot 2025.02 is newer).
bootstrap_toolchain() {
  tc=$1
  [ -f "$tc/.complete" ] && return 0
  say "fetching Debian bookworm arm64 sysroot, aarch64 binutils, bison, m4 into $tc"
  rm -rf "$tc"
  mkdir -p "$tc"
  python3 -I - "$tc" <<'PY'
import sys, os, io, re, lzma, hashlib, subprocess, tarfile, urllib.request
tc = sys.argv[1]
base = "https://deb.debian.org/debian/"
sets = [
    # link-time sysroot; only glibc and libudev of these are used at run
    # time on the board (from the board's own image, not from here)
    ("arm64", "sysroot", ["libc6-dev", "libc6", "linux-libc-dev", "libgcc-12-dev",
                          "libgcc-s1", "libstdc++-12-dev", "libstdc++6",
                          "libcrypt-dev", "libcrypt1", "libudev-dev", "libudev1",
                          "libcap2"]),
    # host (x86-64) build tools
    ("amd64", "host", ["binutils-aarch64-linux-gnu", "binutils-common", "libjansson4", "libbinutils",
                       "bison", "m4"]),
]
versions = []
for arch, dest, pkgs in sets:
    idx = lzma.decompress(urllib.request.urlopen(
        base + f"dists/bookworm/main/binary-{arch}/Packages.xz").read()).decode()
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
        versions.append(f"bookworm {arch} {p} {ver} sha256:{sha}")
        print("  ", arch, p, ver)
open(os.path.join(tc, "VERSIONS"), "w").write("\n".join(versions) + "\n")
PY
  : >"$tc/.complete"
}
bootstrap_toolchain "$TC"
SYSROOT=$TC/sysroot
TBIN=$TC/host/usr/bin
export LD_LIBRARY_PATH=$TC/host/usr/lib/x86_64-linux-gnu${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}
export BISON_PKGDATADIR=$TC/host/usr/share/bison M4=$TBIN/m4
export PATH=$HOSTP/bin:$TBIN:$PATH
for t in "$TBIN/aarch64-linux-gnu-ld" "$TBIN/bison" clang; do
  v=$("$t" --version 2>&1) || die "$t does not run: $v"
  say "tool: $(printf '%s\n' "$v" | head -1)"
done

# ---- fetch pinned sources ---------------------------------------------------
fetch() { # name url commit (no `local` in POSIX sh: plain variables)
  name=$1 url=$2 want=$3 dir=$DEPS/$1
  if [ ! -d "$dir/.git" ]; then
    [ ! -e "$dir" ] || die "$dir exists and is not a git checkout"
    git init -q "$dir"
    git -C "$dir" remote add origin "$url"
  fi
  git -C "$dir" remote set-url origin "$url"
  if ! git -C "$dir" cat-file -e "$want^{commit}" 2>/dev/null; then
    say "$name: fetching $want from $url"
    if ! git -C "$dir" fetch -q --depth 1 origin "$want"; then
      say "$name: fetch by hash refused; fetching all branches and tags"
      deepen=
      [ "$(git -C "$dir" rev-parse --is-shallow-repository)" = false ] || deepen=--unshallow
      # shellcheck disable=SC2086 # $deepen is empty or one word
      git -C "$dir" fetch -q $deepen origin \
        '+refs/heads/*:refs/remotes/origin/*' '+refs/tags/*:refs/tags/*'
    fi
    git -C "$dir" cat-file -e "$want^{commit}" 2>/dev/null ||
      die "$name: commit $want is not available from $url"
  fi
  [ -z "$(git -C "$dir" status --porcelain --untracked-files=no)" ] ||
    die "$name: $dir has local changes; clean or remove it"
  git -C "$dir" checkout -q --detach "$want"
  head=$(git -C "$dir" rev-parse HEAD)
  [ "$head" = "$want" ] || die "$name is at $head, not the pinned commit $want"
  say "$name at $head"
}
fetch weston "$WESTON_URL" "$WESTON_COMMIT"
fetch meta-agl "$METAAGL_URL" "$METAAGL_COMMIT"
fetch drm-lease-manager "$DLM_URL" "$DLM_COMMIT"
fetch libdrm "$LIBDRM_URL" "$LIBDRM_COMMIT"
fetch tomlc99 "$TOML_URL" "$TOML_COMMIT"
fetch seatd "$LIBSEAT_URL" "$LIBSEAT_COMMIT"
fetch wayland "$WAYLAND_URL" "$WAYLAND_COMMIT"
fetch wayland-protocols "$WLPROTO_URL" "$WLPROTO_COMMIT"
fetch libffi "$LIBFFI_URL" "$LIBFFI_COMMIT"
fetch libexpat "$EXPAT_URL" "$EXPAT_COMMIT"
fetch pixman "$PIXMAN_URL" "$PIXMAN_COMMIT"
fetch zlib "$ZLIB_URL" "$ZLIB_COMMIT"
fetch libpng "$LIBPNG_URL" "$LIBPNG_COMMIT"
fetch cairo "$CAIRO_URL" "$CAIRO_COMMIT"
fetch libxkbcommon "$XKBCOMMON_URL" "$XKBCOMMON_COMMIT"
fetch libevdev "$LIBEVDEV_URL" "$LIBEVDEV_COMMIT"
fetch mtdev "$MTDEV_URL" "$MTDEV_COMMIT"
fetch libinput "$LIBINPUT_URL" "$LIBINPUT_COMMIT"
fetch libdisplay-info "$DISPLAYINFO_URL" "$DISPLAYINFO_COMMIT"

# ---- Weston source with the AGL patches (in a separate worktree copy) -------
WSRC=$BUILD/weston-src
rm -rf "$WSRC"
git -C "$DEPS/weston" archive --format=tar --prefix=weston-src/ "$WESTON_COMMIT" | tar -x -C "$BUILD"
for p in $AGL_PATCHES; do
  pf=$DEPS/meta-agl/$AGL_PATCH_DIR/$p
  [ -f "$pf" ] || die "AGL patch missing at the meta-agl pin: $AGL_PATCH_DIR/$p"
  say "applying AGL patch $p"
  # The ceiling keeps git from treating an enclosing repository as the target.
  GIT_CEILING_DIRECTORIES=$BUILD git -C "$WSRC" apply --whitespace=nowarn "$pf" ||
    die "AGL patch $p does not apply to weston $WESTON_COMMIT"
done
if [ "${WESTON_FD_FIX:-1}" = 1 ]; then
  # Ours, not AGL's: get_drm_lease() returns an uninitialised drm_fd when
  # dlm_get_lease() fails (docs/agl-weston15-lease-build-source.md, section 3).
  f=$WSRC/frontend/drm-lease.c
  grep -q '^	int drm_fd;$' "$f" || die "own fix: 'int drm_fd;' not found in frontend/drm-lease.c"
  sed 's/^	int drm_fd;$/	int drm_fd = -1;/' "$f" >"$f.new" && mv "$f.new" "$f"
  grep -q '^	int drm_fd = -1;$' "$f" || die "own fix did not apply"
  say "applied own fix: frontend/drm-lease.c 'int drm_fd = -1;'"
fi

# ---- cross and native files -------------------------------------------------
LD=$TBIN/aarch64-linux-gnu-ld
to_arr() { # words -> meson array literal
  _s=; for _w in $1; do _s="$_s${_s:+, }'$_w'"; done; echo "[$_s]"
}
CC_CMD="clang --target=aarch64-linux-gnu --sysroot=$SYSROOT -B$TBIN"
CXX_CMD="clang++ --target=aarch64-linux-gnu --sysroot=$SYSROOT -B$TBIN"
# $ORIGIN rpaths: bin/ -> ../lib and ../lib/weston (libexec_weston),
# lib/ -> ., lib/<moduledir>/ -> ../../lib.  (Not "$ORIGIN/..": meson's
# install step drops that entry as one of its own build rpaths.)
RPATH='$ORIGIN:$ORIGIN/../lib:$ORIGIN/../../lib:$ORIGIN/../lib/weston'
LINK="'--ld-path=$LD', '-static-libgcc', '-Wl,-rpath,$RPATH', '-Wl,--enable-new-dtags'"
# keep build-host paths out of __FILE__ strings (assert messages)
FPM="'-ffile-prefix-map=$DEPS=/src', '-ffile-prefix-map=$BUILD=/build'"
PCDIR_EXTRA=$BUILD/pc-sysroot
CROSS=$BUILD/aarch64.cross
NATIVE=$BUILD/native.ini
cat >"$CROSS" <<EOF
[binaries]
c = $(to_arr "$CC_CMD")
cpp = $(to_arr "$CXX_CMD")
ar = '$TBIN/aarch64-linux-gnu-ar'
strip = '$TBIN/aarch64-linux-gnu-strip'
pkg-config = 'pkg-config'

[properties]
needs_exe_wrapper = true
sys_root = '$STAGE'
pkg_config_libdir = ['$PFX/lib/pkgconfig', '$PFX/share/pkgconfig', '$PCDIR_EXTRA']

[built-in options]
c_args = [$FPM]
cpp_args = [$FPM]
c_link_args = [$LINK]
cpp_link_args = [$LINK]

[host_machine]
system = 'linux'
cpu_family = 'aarch64'
cpu = 'aarch64'
endian = 'little'
EOF
cat >"$NATIVE" <<EOF
[binaries]
c = 'cc'
pkg-config = 'pkg-config'

[properties]
pkg_config_libdir = ['$HOSTP/lib/pkgconfig', '$HOSTP/share/pkgconfig']
EOF
# cmake projects get a one-file compiler wrapper: libpng's genout.cmake runs
# the compiler without the toolchain file's target/sysroot flags.
CCWRAP=$BUILD/bin/aarch64-linux-gnu-clang
mkdir -p "$BUILD/bin"
printf '#!/bin/sh\nexec %s "$@"\n' "$CC_CMD" >"$CCWRAP"
chmod +x "$CCWRAP"
CMAKE_TC=$BUILD/aarch64.cmake
cat >"$CMAKE_TC" <<EOF
set(CMAKE_SYSTEM_NAME Linux)
set(CMAKE_SYSTEM_PROCESSOR aarch64)
set(CMAKE_SYSROOT "$SYSROOT")
set(CMAKE_C_COMPILER "$CCWRAP")
set(CMAKE_C_FLAGS_INIT "-ffile-prefix-map=$DEPS=/src -ffile-prefix-map=$BUILD=/build")
set(CMAKE_EXE_LINKER_FLAGS_INIT "--ld-path=$LD -static-libgcc -Wl,--enable-new-dtags")
set(CMAKE_SHARED_LINKER_FLAGS_INIT "--ld-path=$LD -static-libgcc -Wl,--enable-new-dtags")
set(CMAKE_AR "$TBIN/aarch64-linux-gnu-ar")
set(CMAKE_RANLIB "$TBIN/aarch64-linux-gnu-ranlib")
set(CMAKE_STRIP "$TBIN/aarch64-linux-gnu-strip")
set(CMAKE_FIND_ROOT_PATH "$PFX")
set(CMAKE_FIND_ROOT_PATH_MODE_PROGRAM NEVER)
set(CMAKE_FIND_ROOT_PATH_MODE_LIBRARY ONLY)
set(CMAKE_FIND_ROOT_PATH_MODE_INCLUDE ONLY)
set(CMAKE_FIND_ROOT_PATH_MODE_PACKAGE ONLY)
set(CMAKE_INSTALL_RPATH "\$ORIGIN")
EOF
# libudev comes from the board's image at run time (libudev.so.1, observed in
# the 2026-12-20 preflight); link against the sysroot's copy via this .pc.
rm -rf "$PCDIR_EXTRA"; mkdir -p "$PCDIR_EXTRA"
udev_ver=$(sed -n 's/^Version: *//p' "$SYSROOT/usr/share/pkgconfig/libudev.pc" "$SYSROOT/usr/lib/aarch64-linux-gnu/pkgconfig/libudev.pc" 2>/dev/null | head -1)
cat >"$PCDIR_EXTRA/libudev.pc" <<PC
Name: libudev
Description: libudev from the Debian bookworm arm64 sysroot (link only)
Version: ${udev_ver:-252}
Libs: -ludev
Cflags:
PC
# Keep the host's .pc files out of every build; only our directories are searched.
export PKG_CONFIG_PATH=
unset PKG_CONFIG_LIBDIR PKG_CONFIG_SYSROOT_DIR 2>/dev/null || true

JOBS=${WL_JOBS:+-j $WL_JOBS}
run_log() { # name cmd...: run, keep the log, show its tail on failure
  _n=$1; shift
  if ! "$@" >>"$LOGS/$_n.log" 2>&1; then
    tail -40 "$LOGS/$_n.log" >&2
    die "$_n failed (full log: $LOGS/$_n.log)"
  fi
}
mbuild() { # name srcdir meson-options...: cross build, install into the stage
  _n=$1 _s=$2; shift 2
  say "building $_n"
  rm -rf "$BUILD/b-$_n" "$LOGS/$_n.log"
  run_log "$_n" meson setup "$BUILD/b-$_n" "$_s" --cross-file "$CROSS" --native-file "$NATIVE" \
    --prefix "$P" --libdir lib --buildtype release --wrap-mode nodownload "$@"
  # shellcheck disable=SC2086 # $JOBS is empty or "-j N"
  run_log "$_n" ninja -C "$BUILD/b-$_n" $JOBS
  run_log "$_n" env DESTDIR="$STAGE" ninja -C "$BUILD/b-$_n" install
}
cmbuild() { # name srcdir cmake-options...: cross build with cmake
  _n=$1 _s=$2; shift 2
  say "building $_n"
  rm -rf "$BUILD/b-$_n" "$LOGS/$_n.log"
  run_log "$_n" cmake -S "$_s" -B "$BUILD/b-$_n" -G Ninja -DCMAKE_TOOLCHAIN_FILE="$CMAKE_TC" \
    -DCMAKE_BUILD_TYPE=Release -DCMAKE_INSTALL_PREFIX="$P" -DCMAKE_INSTALL_LIBDIR=lib "$@"
  # shellcheck disable=SC2086
  run_log "$_n" cmake --build "$BUILD/b-$_n" $JOBS
  run_log "$_n" env DESTDIR="$STAGE" cmake --install "$BUILD/b-$_n"
}

rm -rf "$STAGE" "$HOSTP"
mkdir -p "$PFX/lib/pkgconfig" "$PFX/include" "$PFX/bin" "$HOSTP"

# ---- native: expat + wayland-scanner (same wayland version as the target) ---
say "building expat (native, for wayland-scanner)"
rm -rf "$BUILD/b-host-expat" "$LOGS/host-expat.log"
run_log host-expat cmake -S "$DEPS/libexpat/expat" -B "$BUILD/b-host-expat" -G Ninja \
  -DCMAKE_BUILD_TYPE=Release -DCMAKE_INSTALL_PREFIX="$HOSTP" -DCMAKE_INSTALL_LIBDIR=lib \
  -DEXPAT_SHARED_LIBS=OFF -DEXPAT_BUILD_TESTS=OFF -DEXPAT_BUILD_TOOLS=OFF \
  -DEXPAT_BUILD_EXAMPLES=OFF -DEXPAT_BUILD_DOCS=OFF -DEXPAT_BUILD_FUZZERS=OFF
run_log host-expat cmake --build "$BUILD/b-host-expat"
run_log host-expat cmake --install "$BUILD/b-host-expat"
say "building wayland-scanner (native)"
rm -rf "$BUILD/b-host-wayland" "$LOGS/host-wayland.log"
run_log host-wayland meson setup "$BUILD/b-host-wayland" "$DEPS/wayland" --native-file "$NATIVE" \
  --prefix "$HOSTP" --libdir lib --buildtype release --wrap-mode nodownload \
  -Dlibraries=false -Dscanner=true -Dtests=false -Ddocumentation=false -Ddtd_validation=false
run_log host-wayland ninja -C "$BUILD/b-host-wayland" install
"$HOSTP/bin/wayland-scanner" --version

# ---- cross: libraries -------------------------------------------------------
# zlib's CMakeLists renames zconf.h in the source tree on an out-of-tree
# build, so build it from an exported copy and keep the checkout clean.
rm -rf "$BUILD/zlib-src"
git -C "$DEPS/zlib" archive --format=tar --prefix=zlib-src/ "$ZLIB_COMMIT" | tar -x -C "$BUILD"
cmbuild zlib "$BUILD/zlib-src" -DZLIB_BUILD_EXAMPLES=OFF
rm -f "$PFX/lib/libz.a"
cmbuild libpng "$DEPS/libpng" -DPNG_SHARED=ON -DPNG_STATIC=OFF -DPNG_TESTS=OFF -DPNG_TOOLS=OFF \
  -DPNG_FRAMEWORK=OFF -DZLIB_LIBRARY="$PFX/lib/libz.so" -DZLIB_INCLUDE_DIR="$PFX/include"
mbuild libffi "$DEPS/libffi" -Ddefault_library=shared
mbuild wayland "$DEPS/wayland" -Dlibraries=true -Dscanner=false -Dtests=false \
  -Ddocumentation=false -Ddtd_validation=false
mbuild wayland-protocols "$DEPS/wayland-protocols" -Dtests=false
mbuild pixman "$DEPS/pixman" -Dtests=disabled -Ddemos=disabled -Dgtk=disabled \
  -Dlibpng=disabled -Dopenmp=disabled
mbuild cairo "$DEPS/cairo" -Dtests=disabled -Dfontconfig=disabled -Dfreetype=disabled \
  -Dxlib=disabled -Dxcb=disabled -Dxlib-xcb=disabled -Dpng=enabled -Dzlib=enabled \
  -Dglib=disabled -Dspectre=disabled -Dsymbol-lookup=disabled -Dlzo=disabled \
  -Dgtk2-utils=disabled -Dgtk_doc=false -Ddwrite=disabled -Dquartz=disabled -Dtee=disabled
mbuild libxkbcommon "$DEPS/libxkbcommon" -Denable-x11=false -Denable-wayland=false \
  -Denable-docs=false -Denable-tools=false -Denable-xkbregistry=false \
  -Dxkb-config-root=/usr/share/X11/xkb -Dx-locale-root=/usr/share/X11/locale
mbuild libevdev "$DEPS/libevdev" -Dtests=disabled -Ddocumentation=disabled

# mtdev has only autotools; it is six C files, compiled by hand into a shared
# library plus mtdev.pc (like tomlc99 in build-dlm-aarch64.sh).
say "building mtdev"
mtv=$(sed -n 's/^AC_INIT(\[mtdev\], *\[\([0-9.]*\)\].*/\1/p' "$DEPS/mtdev/configure.ac" | head -1)
mkdir -p "$BUILD/b-mtdev"
# shellcheck disable=SC2086 # CC_CMD is a word list
for c in "$DEPS"/mtdev/src/*.c; do
  $CC_CMD -O2 -fPIC -fvisibility=default -I"$DEPS/mtdev/include" -I"$DEPS/mtdev/src" \
    -c "$c" -o "$BUILD/b-mtdev/$(basename "$c" .c).o"
done
# shellcheck disable=SC2086
$CC_CMD --ld-path="$LD" -static-libgcc -shared -Wl,-soname,libmtdev.so.1 -Wl,--enable-new-dtags \
  -o "$PFX/lib/libmtdev.so.1.0.0" "$BUILD"/b-mtdev/*.o
ln -sf libmtdev.so.1.0.0 "$PFX/lib/libmtdev.so.1"
ln -sf libmtdev.so.1 "$PFX/lib/libmtdev.so"
cp "$DEPS"/mtdev/include/mtdev.h "$DEPS"/mtdev/include/mtdev-mapping.h "$DEPS"/mtdev/include/mtdev-plumbing.h "$PFX/include/"
cat >"$PFX/lib/pkgconfig/mtdev.pc" <<PC
prefix=$P
libdir=\${prefix}/lib
includedir=\${prefix}/include
Name: mtdev
Description: Multitouch Protocol Translation Library ($MTDEV_COMMIT)
Version: ${mtv:-1.1.7}
Libs: -L\${libdir} -lmtdev
Cflags: -I\${includedir}
PC

mbuild libinput "$DEPS/libinput" -Dlibwacom=false -Ddebug-gui=false -Dtests=false \
  -Ddocumentation=false -Dinstall-tests=false -Dzshcompletiondir=no \
  -Dudev-dir="$P/lib/udev"
# libdisplay-info turns the build host's /usr/share/hwdata/pnp.ids (hwdata)
# into a C table at build time (no hwdata.pc in our native prefix).
[ -f /usr/share/hwdata/pnp.ids ] ||
  die "libdisplay-info needs the host file /usr/share/hwdata/pnp.ids (package hwdata)"
mbuild libdisplay-info "$DEPS/libdisplay-info"
mbuild libdrm "$DEPS/libdrm" -Dintel=disabled -Dradeon=disabled -Damdgpu=disabled \
  -Dnouveau=disabled -Dvmwgfx=disabled -Dfreedreno=disabled -Dvc4=disabled \
  -Detnaviv=disabled -Dexynos=disabled -Domap=disabled -Dtegra=disabled \
  -Dcairo-tests=disabled -Dvalgrind=disabled -Dman-pages=disabled \
  -Dtests=false -Dinstall-test-programs=false
# libseat: client library only.  The seatd client backend is compiled in
# because libseat needs at least one real backend; the "noop" backend is always
# built and is what the board uses (LIBSEAT_BACKEND=noop, no seatd/logind).
mbuild libseat "$DEPS/seatd" -Dlibseat-logind=disabled -Dlibseat-seatd=enabled \
  -Dlibseat-builtin=disabled -Dserver=disabled -Dexamples=disabled -Dman-pages=disabled

# tomlc99 (libtoml.a): drm-lease-manager has dependency('libtoml') and no wrap
say "building tomlc99"
mkdir -p "$BUILD/b-toml"
# shellcheck disable=SC2086
$CC_CMD -std=c99 -O2 -DNDEBUG -fPIC -c "$DEPS/tomlc99/toml.c" -o "$BUILD/b-toml/toml.o"
rm -f "$PFX/lib/libtoml.a"
"$TBIN/aarch64-linux-gnu-ar" rcs "$PFX/lib/libtoml.a" "$BUILD/b-toml/toml.o"
cp "$DEPS/tomlc99/toml.h" "$PFX/include/toml.h"
cat >"$PFX/lib/pkgconfig/libtoml.pc" <<PC
prefix=$P
libdir=\${prefix}/lib
includedir=\${prefix}/include
Name: libtoml
Description: tomlc99 at $TOML_COMMIT
Version: 1.0
Libs: -L\${libdir} -ltoml
Cflags: -I\${includedir}
PC

# drm-lease-manager + libdlmclient (static archive, PIC; linked into Weston).
# meson.build joins localstatedir and run/drm-lease-manager without the
# prefix, so an absolute localstatedir gives the compiled-in socket directory
# $WL_PREFIX/var/run/drm-lease-manager (daemon and libdlmclient alike).
mbuild drm-lease-manager "$DEPS/drm-lease-manager" --default-library static \
  --localstatedir "$P/var" -Denable-docs=false -Denable-tests=false -Denable-systemd=false
# (dlm-client-test is not copied: the uninstalled build copy carries a
# relative build RUNPATH; the static one from build-dlm-aarch64.sh serves.)

# ---- Weston 15.0.2 + AGL drm-lease ------------------------------------------
mbuild weston "$WSRC" \
  -Dbackend-drm=true -Dbackend-default=drm \
  -Dbackend-headless=false -Dbackend-wayland=false -Dbackend-x11=false \
  -Dbackend-rdp=false -Dbackend-vnc=false -Dbackend-pipewire=false \
  -Drenderer-gl=false -Drenderer-vulkan=false \
  -Dxwayland=false -Dpipewire=false -Dremoting=false -Dsystemd=false \
  -Dcolor-management-lcms=false -Dimage-jpeg=false -Dimage-webp=false \
  -Dshell-desktop=false -Dshell-ivi=false -Dshell-lua=false -Dshell-kiosk=true \
  -Ddeprecated-shell-fullscreen=false -Ddeprecated-screenshare=false \
  -Dtools=[] -Ddemo-clients=false -Dsimple-clients=shm \
  -Dwcap-decode=false -Dresize-pool=false -Dtests=false -Ddoc=false \
  -Ddrm-lease=true
grep -q 'BUILD_DRM_LEASE_CLIENT' "$BUILD/b-weston/config.h" ||
  die "weston was configured without BUILD_DRM_LEASE_CLIENT"

# ---- wrapper: run from wherever the prefix was copied to --------------------
cat >"$PFX/bin/weston-lease" <<'WRAP'
#!/bin/sh
# Run the private Weston from this prefix (built by
# scripts/build-weston-lease-aarch64.sh).  Works wherever the prefix was
# copied: libraries via LD_LIBRARY_PATH (the ELF files also carry $ORIGIN
# RUNPATHs), Weston modules via WESTON_MODULE_MAP.  Seat: libseat's noop
# backend (no seatd/logind on the board).  Pass Weston options as usual, e.g.
#   weston-lease --drm-lease=card0-DSI-1 --continue-without-input
# shellcheck disable=SC2086 # $cfg is empty or one word
set -eu
here=$(cd "$(dirname "$0")/.." && pwd)
export LD_LIBRARY_PATH="$here/lib:$here/lib/weston${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
map=
for m in "$here"/lib/libweston-*/*.so "$here"/lib/weston/*.so; do
  [ -f "$m" ] || continue
  map="$map${map:+;}$(basename "$m")=$m"
done
export WESTON_MODULE_MAP="$map"
export LIBSEAT_BACKEND="${LIBSEAT_BACKEND:-noop}"
export DLM_RUNTIME_PATH="${DLM_RUNTIME_PATH:-$here/var/run/drm-lease-manager}"
if [ -z "${XDG_RUNTIME_DIR:-}" ]; then
  export XDG_RUNTIME_DIR="$here/run"
  mkdir -p "$XDG_RUNTIME_DIR"
  chmod 0700 "$XDG_RUNTIME_DIR"
fi
# Without an explicit --config/-c/--no-config, do not read a weston.ini from
# XDG_CONFIG_DIRS (the image's own Weston has one under /etc/xdg).
cfg=--no-config
for a in "$@"; do
  case $a in --config|--config=*|-c|-c*|--no-config) cfg= ;; esac
done
exec "$here/bin/weston" --backend=drm --renderer=pixman --shell=kiosk $cfg "$@"
WRAP
chmod +x "$PFX/bin/weston-lease"
mkdir -p "$PFX/var/run/drm-lease-manager"

# ---- strip, check, report ---------------------------------------------------
ELFS=$(find "$PFX" -type f \( -path '*/bin/*' -o -name '*.so*' \) -exec sh -c \
  'for f; do case "$(head -c 4 "$f" | od -An -c | tr -d " ")" in "177ELF") echo "$f";; esac; done' sh {} +)
for f in $ELFS; do "$TBIN/aarch64-linux-gnu-strip" --strip-unneeded "$f"; done

WESTON_BIN=$PFX/bin/weston
DRMB=$(ls "$PFX"/lib/libweston-*/drm-backend.so 2>/dev/null | head -1)
[ -f "$WESTON_BIN" ] || die "build finished but $WESTON_BIN is missing"
[ -n "$DRMB" ] || die "build finished but lib/libweston-*/drm-backend.so is missing"
[ -f "$PFX/lib/libdlmclient.a" ] || die "libdlmclient.a is missing"
[ -f "$PFX/bin/drm-lease-manager" ] || die "drm-lease-manager is missing"
file "$WESTON_BIN" | grep -q 'ARM aarch64' || die "$WESTON_BIN is not aarch64"

say "file:"
(cd "$PFX" && file bin/weston bin/drm-lease-manager lib/libweston-*/drm-backend.so \
  lib/weston/kiosk-shell.so lib/libweston-*.so.* lib/libdlmclient.a lib/libseat.so.* \
  lib/weston/libexec_weston.so.* 2>/dev/null) | sed "s|$PFX/||"

# NEEDED outside the prefix must be on the board: glibc + libudev only.
BOARD_LIBS="libc.so.6 libm.so.6 libdl.so.2 libpthread.so.0 librt.so.1 ld-linux-aarch64.so.1 libudev.so.1"
REPORT=$BUILD/report.txt
: >"$REPORT"
bad=
maxg=0.0
for f in $ELFS; do
  rel=${f#"$PFX"/}
  needed=$(readelf -d "$f" | sed -n 's/.*(NEEDED).*\[\(.*\)\]/\1/p' | tr '\n' ' ')
  runpath=$(readelf -d "$f" | sed -n 's/.*(RUNPATH).*\[\(.*\)\]/\1/p;s/.*(RPATH).*\[\(.*\)\]/\1/p')
  g=$(objdump -T "$f" 2>/dev/null | grep -o 'GLIBC_[0-9][0-9.]*' | sed 's/GLIBC_//' | sort -t. -k1,1n -k2,2n -k3,3n | tail -1)
  echo "$rel: NEEDED=[$needed] RUNPATH=[${runpath:-}] GLIBC_max=${g:-none}" >>"$REPORT"
  # resolve each NEEDED through the object's own RUNPATH ($ORIGIN = its
  # directory; absolute entries under $WL_PREFIX map into the stage)
  dirs=$(printf '%s\n' "${runpath:-}" | tr ':' '\n' | while IFS= read -r d; do
    case $d in
      '$ORIGIN'*) echo "$(dirname "$f")${d#'$ORIGIN'}" ;;
      "$P"/*|"$P") echo "$STAGE$d" ;;
    esac
  done)
  for n in $needed; do
    case " $BOARD_LIBS " in *" $n "*) continue ;; esac
    found=
    for d in $dirs; do [ -e "$d/$n" ] && found=1 && break; done
    [ -n "$found" ] || bad="$bad $rel:$n"
  done
  if [ -n "$g" ]; then
    maxg=$(printf '%s\n%s\n' "$maxg" "$g" | sort -t. -k1,1n -k2,2n -k3,3n | tail -1)
  fi
done
sed "s|$PFX/||" "$REPORT"
[ -z "$bad" ] || die "libraries needed but neither in the prefix nor on the board:$bad"
say "highest GLIBC_ symbol version referenced by the prefix: GLIBC_$maxg"
leak=$(grep -l "$BUILD" $ELFS 2>/dev/null | sed "s|$PFX/||" | tr '\n' ' ' || true)
[ -z "$leak" ] || say "note: unused build-host path strings (stale rpath bytes meson's install left in .dynstr; the RUNPATHs above are clean) in: $leak"

TAR=$BUILD/weston-lease-aarch64.tar.gz
(cd "$STAGE" && tar --owner=0 --group=0 --numeric-owner \
  --exclude='*/include' --exclude='*/lib/pkgconfig' --exclude='*/share/pkgconfig' \
  --exclude='*.a' --exclude='*/share/man' --exclude='*/share/doc' \
  --exclude='*/share/wayland-protocols' --exclude='*/share/aclocal' \
  -czf "$TAR" "${P#/}")
say "prefix tree: $PFX"
say "runtime tarball: $TAR ($(du -k "$TAR" | cut -f1) KiB); unpack it with 'tar -xzf ... -C /' on the board"
say "pins:"
for n in $PINNED; do eval "echo \"  ${n}_COMMIT=\${${n}_COMMIT}\""; done
say "own fix drm_fd=-1: $([ "${WESTON_FD_FIX:-1}" = 1 ] && echo applied || echo not applied)"
