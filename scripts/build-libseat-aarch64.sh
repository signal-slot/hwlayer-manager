#!/bin/sh
# Cross-build libseat (seatd: builtin + seatd backends, no logind) and the
# seatd server for aarch64 Linux into a private prefix.  See
# docs/libseat-aarch64.md.  Needed by a Weston 15 build for a board that has
# neither seatd nor systemd-logind.
#
# Usage: scripts/build-libseat-aarch64.sh PREFIX
#   PREFIX  install prefix; never under /tmp or /var/tmp.
# Environment:
#   CONNECTED_DEPS_DIR  where the source and the Debian toolchain are fetched
#                   (required; never /tmp or /var/tmp).  Override: LIBSEAT_DEPS_DIR.
#   BUILD_DIR       build tree (default: $TMPDIR/libseat-aarch64-build, else
#                   <repo>/target/libseat-aarch64-build).
#   LIBSEAT_CC      force a compiler command line (glibc target expected);
#                   ar/strip from LIBSEAT_AR/LIBSEAT_STRIP.
#   LIBSEAT_COMMIT  override the pin; must be a full 40-hex commit hash.
#   LIBSEAT_URL     override the source URL (e.g. a mirror).
# Host tools: git, meson, ninja, pkg-config, file, objdump; for the
# self-bootstrapped route also clang, python3, ar, zstd.  The image has no
# meson: install one in a venv in the dependency cache (docs/dlm-aarch64.md).
#
# The source is pinned by commit hash only: fetched by hash, checked out
# detached and compared with HEAD.  The outputs are dynamic glibc objects (a
# Weston links libseat.so.1); the highest GLIBC_ symbol version they need is
# printed at the end.
#
# POSIX sh; no bash features, no `local`.
set -eu

LIBSEAT_URL=${LIBSEAT_URL:-https://git.sr.ht/~kennylevinsen/seatd}
LIBSEAT_COMMIT=${LIBSEAT_COMMIT:-daa8196e10b180b8b0caeafa8e5f860eb1bd6706}  # tag 0.9.3

die() { echo "build-libseat-aarch64: $*" >&2; exit 1; }
say() { echo "build-libseat-aarch64: $*"; }
have() { command -v "$1" >/dev/null 2>&1; }

not_tmp() { # refuse /tmp and /var/tmp (memory-backed on some machines)
  case "$(realpath -m "$2")" in
    /tmp|/tmp/*|/var/tmp|/var/tmp/*) die "$1 must not be under /tmp or /var/tmp: $2" ;;
  esac
}

check_pin() { # NAME VALUE: exactly 40 lowercase hex digits
  case $2 in
    *[!0-9a-f]*) ;;
    *) [ ${#2} -eq 40 ] && return 0 ;;
  esac
  die "$1 must be a full 40-hex commit hash, got '$2'"
}
check_pin LIBSEAT_COMMIT "$LIBSEAT_COMMIT"
[ $# -eq 1 ] && [ -n "$1" ] || die "usage: build-libseat-aarch64.sh PREFIX (exactly one argument)"
PREFIX=$(realpath -m "$1")
ROOT=$(cd "$(dirname "$0")/.." && pwd)
DEPS=${LIBSEAT_DEPS_DIR:-${CONNECTED_DEPS_DIR:-}}
[ -n "$DEPS" ] || die "no source directory: set CONNECTED_DEPS_DIR"
BUILD=${BUILD_DIR:-${TMPDIR:+$TMPDIR/libseat-aarch64-build}}
BUILD=${BUILD:-$ROOT/target/libseat-aarch64-build}
not_tmp "prefix" "$PREFIX"
not_tmp "source directory" "$DEPS"
not_tmp "build directory" "$BUILD"

# Download Debian stable packages (SHA256 checked against the Packages index
# fetched over https) and unpack them: arm64 libc/gcc runtime into $1/sysroot,
# x86-64 aarch64-binutils into $1/host.  Idempotent; records versions in
# $1/VERSIONS.
bootstrap_toolchain() {
  tc=$1
  [ -x "$tc/host/usr/bin/aarch64-linux-gnu-ld" ] &&
    [ -e "$tc/host/usr/lib/x86_64-linux-gnu/libjansson.so.4" ] &&
    [ -f "$tc/sysroot/usr/lib/aarch64-linux-gnu/libc.a" ] && return 0
  say "fetching Debian arm64 sysroot and aarch64 binutils into $tc"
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
        print("  ", arch, p, ver)
open(os.path.join(tc, "VERSIONS"), "w").write("\n".join(versions) + "\n")
PY
}

# ---- cross toolchain detection (before any network access) -----------------
LINK_ARGS=
OBJDUMP=objdump
if [ -n "${LIBSEAT_CC:-}" ]; then
  ROUTE="LIBSEAT_CC ($LIBSEAT_CC)"; CC_CMD=$LIBSEAT_CC
  AR=${LIBSEAT_AR:-ar}; STRIP=${LIBSEAT_STRIP:-strip}
elif have aarch64-linux-gnu-gcc; then
  ROUTE="aarch64-linux-gnu-gcc (glibc)"; CC_CMD=aarch64-linux-gnu-gcc
  AR=aarch64-linux-gnu-ar; STRIP=aarch64-linux-gnu-strip
  have aarch64-linux-gnu-objdump && OBJDUMP=aarch64-linux-gnu-objdump
elif have clang && have python3 && have ar && have zstd; then
  # clang (codegen) + Debian arm64 glibc sysroot + Debian's x86-64 build of
  # aarch64 GNU binutils (linker), unpacked under $DEPS/aarch64-toolchain
  # (shared with scripts/build-dlm-aarch64.sh); nothing is installed.
  TC=$DEPS/aarch64-toolchain
  bootstrap_toolchain "$TC"
  # libc.so is a linker script naming /lib/aarch64-linux-gnu/libc.so.6; the
  # Debian packages leave the merged-usr symlink /lib -> usr/lib to base-files,
  # so without it ld cannot find libc.so.6 inside the sysroot (dynamic link only).
  [ -e "$TC/sysroot/lib" ] || ln -s usr/lib "$TC/sysroot/lib"
  ROUTE="clang --target=aarch64-linux-gnu, Debian arm64 sysroot (glibc), GNU ld (aarch64)"
  CC_CMD="clang --target=aarch64-linux-gnu --sysroot=$TC/sysroot -B$TC/host/usr/bin"
  LINK_ARGS="'--ld-path=$TC/host/usr/bin/aarch64-linux-gnu-ld'"
  AR=$TC/host/usr/bin/aarch64-linux-gnu-ar; STRIP=$TC/host/usr/bin/aarch64-linux-gnu-strip
  OBJDUMP=$TC/host/usr/bin/aarch64-linux-gnu-objdump
  export LD_LIBRARY_PATH=$TC/host/usr/lib/x86_64-linux-gnu${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}
else
  cat >&2 <<MSG
build-libseat-aarch64: no usable aarch64 glibc cross toolchain on this machine.
  Looked for, in order: \$LIBSEAT_CC, aarch64-linux-gnu-gcc, and clang with
  python3, ar and zstd (to unpack a Debian arm64 sysroot).
  No musl/zig route: libseat is built as a shared library for a glibc userland.
  Nothing was fetched or built.  See docs/libseat-aarch64.md.
MSG
  exit 2
fi
for t in git meson ninja pkg-config file "$OBJDUMP"; do have "$t" || die "missing host tool: $t"; done
say "cross toolchain: $ROUTE"

# ---- fetch pinned source ----------------------------------------------------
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
mkdir -p "$DEPS" "$BUILD" "$PREFIX"
fetch seatd "$LIBSEAT_URL" "$LIBSEAT_COMMIT"

to_arr() { # words -> meson array literal (empty: [])
  _s=; for _w in $1; do _s="$_s${_s:+, }'$_w'"; done; echo "[$_s]"
}
CROSS=$BUILD/aarch64.cross
cat >"$CROSS" <<MESON
[binaries]
c = $(to_arr "$CC_CMD")
ar = $(to_arr "$AR")
strip = $(to_arr "$STRIP")
pkg-config = 'pkg-config'

[properties]
needs_exe_wrapper = true

[built-in options]
c_link_args = [$LINK_ARGS]

[host_machine]
system = 'linux'
cpu_family = 'aarch64'
cpu = 'aarch64'
endian = 'little'
MESON
export PKG_CONFIG_LIBDIR=$BUILD/none PKG_CONFIG_PATH=

# Backends: builtin (in-process seat management, no daemon), seatd (talks to
# the seatd server built here); logind off: the board has neither systemd nor
# elogind.  No man pages (scdoc), no examples.
say "building seatd $LIBSEAT_COMMIT"
rm -rf "$BUILD/seatd"
meson setup "$BUILD/seatd" "$DEPS/seatd" --cross-file "$CROSS" \
  --prefix "$PREFIX" --libdir lib --default-library both --buildtype release \
  -Dlibseat-builtin=enabled -Dlibseat-logind=disabled -Dlibseat-seatd=enabled \
  -Dserver=enabled -Dexamples=disabled -Dman-pages=disabled
ninja -C "$BUILD/seatd" install

# ---- result -----------------------------------------------------------------
SEATD=$PREFIX/bin/seatd
SO=$PREFIX/lib/libseat.so.1
[ -f "$SEATD" ] || die "build finished but $SEATD is missing"
[ -e "$SO" ] || die "build finished but $SO is missing"
SO=$(realpath "$SO")
for b in "$SEATD" "$SO"; do $STRIP "$b" || true; done
file "$SEATD" "$SO"
file "$SEATD" | grep -q 'ARM aarch64' || die "$SEATD is not an aarch64 executable"
file "$SO" | grep -q 'ARM aarch64' || die "$SO is not an aarch64 shared object"
ls "$PREFIX"/lib/libseat* "$PREFIX/lib/pkgconfig/libseat.pc" "$PREFIX/include/libseat.h"
for f in "$SEATD" "$SO"; do
  say "sha256 $(sha256sum "$f" | cut -d' ' -f1)  ${f#"$PREFIX"/}"
  say "needs $("$OBJDUMP" -p "$f" | sed -n 's/^ *NEEDED *//p' | tr '\n' ' ')"
done
hi=$(for f in "$SEATD" "$SO"; do "$OBJDUMP" -T "$f"; done |
  grep -o 'GLIBC_[0-9][0-9.]*' | sed 's/GLIBC_//' | sort -t. -k1,1n -k2,2n -k3,3n -u | tail -n 1)
say "highest GLIBC_ symbol version needed: ${hi:-none}"
say "pin: seatd $LIBSEAT_COMMIT"
