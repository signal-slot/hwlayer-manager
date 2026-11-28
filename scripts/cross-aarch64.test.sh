#!/bin/sh
# Host test for cross-aarch64.sh. No cross toolchain, network or real build:
# the script runs from a copy in a fake repo with a PATH of stubs. The script
# has no usage/help mode and no dry-run mode (arguments go straight to
# `cargo build`), so this tests the missing-toolchain error paths, the
# cache-directory refusals and, with stub rustc/cargo/file, the cargo command
# line it prints and the aarch64 check on the outputs.
set -u
here=$(cd "$(dirname "$0")" && pwd)
base=${TMPDIR:-}
own=
if [ -z "$base" ] || [ ! -d "$base" ]; then base=$(mktemp -d) || exit 1; own=$base; fi
tmp=$(mktemp -d "$base/xbuildtest.XXXXXX") || exit 1
trap 'rm -rf "$tmp"; [ -z "$own" ] || rm -rf "$own"' EXIT
fails=0

ok() { echo "pass $1"; }
bad() { echo "FAIL $1"; fails=$((fails + 1)); }
has() { # name file pattern
    if grep -q -- "$3" "$2"; then ok "$1"; else bad "$1 (missing: $3)"; sed 's/^/    /' "$2"; fi
}
rc_is() { if [ "$2" -eq "$3" ]; then ok "$1"; else bad "$1 (rc $2, want $3)"; fi; }

root=$tmp/repo
mkdir -p "$root/scripts"
cp "$here/cross-aarch64.sh" "$root/scripts/"
printf '[workspace.package]\nrust-version = "1.80"\n' > "$root/Cargo.toml"
script=$root/scripts/cross-aarch64.sh
bash=$(command -v bash) || { echo "bash needed"; exit 1; }

# PATH with only basic tools: no rustc, cargo, rustup or aarch64 gcc.
sys=$tmp/sys
mkdir -p "$sys"
for t in bash sh dirname sed head mktemp rm mkdir cat uname grep; do
    p=$(command -v "$t") && ln -s "$p" "$sys/$t"
done

run() { # outprefix [env...]: run with a clean environment
    out=$1; shift
    env -i HOME="$tmp/home" "$@" >"$out.out" 2>"$out.err"
}

# 1. nothing available: musl impossible (cache refused), no gnu linker
run "$tmp/a" PATH="$sys" HWLAYER_XBUILD_CACHE="$root/cache" "$bash" "$script"; rc=$?
rc_is no-toolchain-rc $rc 1
has no-toolchain-msg "$tmp/a.err" 'error: no aarch64-unknown-linux-musl toolchain'
has cache-in-repo-refused "$tmp/a.err" 'must not be in the repository'
if [ ! -s "$tmp/a.out" ]; then ok no-toolchain-stdout-empty; else bad no-toolchain-stdout-empty; fi
if [ ! -e "$root/cache" ]; then ok cache-not-created; else bad cache-not-created; fi

# 2. cache under /var/tmp refused (string check only, nothing written)
run "$tmp/b" PATH="$sys" HWLAYER_XBUILD_CACHE=/var/tmp/hwl-never "$bash" "$script"; rc=$?
rc_is vartmp-rc $rc 1
has vartmp-refused "$tmp/b.err" 'must not be in the repository, /tmp or /var/tmp'

# 3. relative cache refused
run "$tmp/c" PATH="$sys" HWLAYER_XBUILD_CACHE=rel/dir "$bash" "$script"; rc=$?
rc_is relcache-rc $rc 1
has relcache-refused "$tmp/c.err" 'cache directory must be absolute'

# 4. forced private toolchain with a refused cache: same error, no download
run "$tmp/d" PATH="$sys" HWLAYER_XBUILD_FORCE_PRIVATE=1 HWLAYER_XBUILD_CACHE="$root/cache" "$bash" "$script"; rc=$?
rc_is force-private-rc $rc 1
has force-private-msg "$tmp/d.err" 'error: no aarch64-unknown-linux-musl toolchain'

# 5. HWL_AARCH64_TARGET=gnu without a cross gcc
run "$tmp/e" PATH="$sys" HWL_AARCH64_TARGET=gnu "$bash" "$script"; rc=$?
rc_is gnu-no-linker-rc $rc 1
has gnu-no-linker-msg "$tmp/e.err" 'no system aarch64 gcc'

# Stubs: rustc with the musl target present, cargo emitting one executable.
stubs=$tmp/stubs
mkdir -p "$stubs" "$tmp/libdir"
touch "$tmp/libdir/libcore-0.rlib"
cat > "$stubs/rustc" <<EOS
#!/bin/sh
case "\$*" in
    *target-libdir*) echo "$tmp/libdir" ;;
    *sysroot*) echo "$tmp/sysroot" ;;
    *-vV*) echo "host: x86_64-unknown-linux-gnu" ;;
    *) echo "rustc 0.0.0 (stub)" ;;
esac
EOS
cat > "$stubs/cargo" <<EOS
#!/bin/sh
echo "\$*" >> "$tmp/cargo.log"
echo '{"reason":"compiler-artifact","executable":"$tmp/fakebin"}'
EOS
cat > "$stubs/file" <<'EOS'
#!/bin/sh
echo "${FAKE_FILE:-ELF 64-bit LSB executable, ARM aarch64, statically linked}"
EOS
chmod +x "$stubs/rustc" "$stubs/cargo" "$stubs/file"
: > "$tmp/fakebin"

# 6. musl present: argument pass-through, cargo command, path on stdout
: > "$tmp/cargo.log"
run "$tmp/f" PATH="$stubs:$sys" "$bash" "$script" -p mypkg --bin mybin; rc=$?
rc_is passthrough-rc $rc 0
has passthrough-cargo "$tmp/cargo.log" 'build --release --target aarch64-unknown-linux-musl .*-p mypkg --bin mybin'
has passthrough-printed "$tmp/f.err" 'building for aarch64-unknown-linux-musl: -p mypkg --bin mybin'
has toolchain-line "$tmp/f.err" 'toolchain: active, target: aarch64-unknown-linux-musl'
if [ "$(cat "$tmp/f.out")" = "$tmp/fakebin" ]; then ok stdout-path-only; else bad stdout-path-only; fi

# 7. no arguments: both default builds
: > "$tmp/cargo.log"
run "$tmp/g" PATH="$stubs:$sys" "$bash" "$script"; rc=$?
rc_is defaults-rc $rc 0
has defaults-probe "$tmp/cargo.log" '-p composition-drm --example probe'
has defaults-harness "$tmp/cargo.log" '-p composition-drm-harness --bin drm-harness'

# 8. a non-aarch64 output must fail
run "$tmp/h" PATH="$stubs:$sys" FAKE_FILE="ELF 64-bit LSB executable, x86-64" "$bash" "$script" -p mypkg; rc=$?
rc_is wrong-arch-rc $rc 1
has wrong-arch-msg "$tmp/h.err" 'not every output is an ARM aarch64 executable'

if [ "$fails" -eq 0 ]; then echo "all passed"; exit 0; fi
echo "$fails failed"; exit 1
