#!/bin/sh
# Offline test for scripts/ci-vkms-kernel.sh. No network: the wrapper runs in
# offline mode (CI_VKMS_DEB_DIR) on tiny fake .debs, with test pins from
# CI_VKMS_PIN_FILE. Nothing is loaded and nothing outside a mktemp directory
# below $TMPDIR is written.
#
# The fake modules are small ELF objects built with cc, so depmod and modinfo
# can read their exports, undefined symbols and .modinfo: vkms.ko uses a
# symbol exported by fake_helper.ko and declares depends=fake_helper,drm, with
# drm listed in modules.builtin. Without cc or depmod the test prints SKIP
# and exits 0.
#
# Cases:
#   1. good run: DIR/bzImage is a readable regular file, DIR/modules/<ver>
#      holds only plain .ko files, modules.dep is regenerated with .ko paths
#      and the vkms line names fake_helper.ko, DIR/root is gone, stdout is
#      the two VKMS_* lines and GITHUB_ENV gets the same lines;
#   2. a tampered .deb fails the sha256 check, names the file, and nothing
#      is extracted (an earlier result in the same DIR is removed too);
#   3. a module set without vkms.ko fails;
#   4. missing work directory (no DIR, CI_VKMS_DIR, RUNNER_TEMP or TMPDIR)
#      fails with exit 2;
#   5. --print-pin prints the kernel line, URLs and sha256s;
#   6. without depmod on PATH the packaged modules.dep is rewritten with sed
#      to .ko names and the stale modules.*.bin indexes are removed.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
wrapper=$here/ci-vkms-kernel.sh

for tool in cc depmod modinfo sha256sum ar tar xz gzip; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "SKIP ci-vkms-kernel.test.sh: $tool not installed"
        exit 0
    fi
done

# zstd is optional. Without it the fixtures use gzip for the .ko files and xz
# for data.tar, every case that does not need zstd still runs, and one SKIP
# line names the zst subcases (.ko.zst and data.tar.zst) that were not run.
if command -v zstd >/dev/null 2>&1; then
    have_zstd=1
    kozext=zst
    datext=zst
else
    have_zstd=0
    kozext=gz
    datext=xz
    echo "SKIP zst subcases: zstd not installed"
fi

: "${TMPDIR:?TMPDIR must be set (this test never uses /tmp)}"
t=$(mktemp -d "$TMPDIR/ci-vkms-kernel-test.XXXXXX")
trap 'rm -rf "$t"' EXIT INT TERM

fails=0
ok() { echo "ok   $1"; }
bad() { echo "FAIL $1"; fails=$((fails + 1)); }

ver=6.8.0-1-testflavour

# --- fake modules -----------------------------------------------------------
mkdir -p "$t/src"
cat > "$t/src/helper.c" <<'C'
int fake_helper(void) { return 1; }
static const char ksym[] __attribute__((section("__ksymtab_strings"), used)) = "fake_helper";
static const char modinfo[] __attribute__((section(".modinfo"), used)) =
    "license=GPL\0name=fake_helper\0depends=\0";
C
cat > "$t/src/vkms.c" <<'C'
extern int fake_helper(void);
int vkms_fake_init(void) { return fake_helper(); }
static const char modinfo[] __attribute__((section(".modinfo"), used)) =
    "license=GPL\0name=vkms\0depends=fake_helper,drm\0";
C
cat > "$t/src/other.c" <<'C'
int other_fake(void) { return 2; }
static const char modinfo[] __attribute__((section(".modinfo"), used)) =
    "license=GPL\0name=other\0depends=\0";
C
for m in helper vkms other; do
    cc -c -O0 -fno-pic -o "$t/src/$m.o" "$t/src/$m.c"
done

# compress_ko <file>: replace file.ko by file.ko.zst (or .gz without zstd)
compress_ko() {
    if [ "$have_zstd" -eq 1 ]; then zstd -q --rm "$1"; else gzip -q "$1"; fi
}

# build_debs <out dir> <with vkms: 1|0> [full modules.dep: 1|0]
build_debs() {
    out=$1
    with_vkms=$2
    full_dep=${3:-0}
    mkdir -p "$out"
    for pkg in image modules extra; do
        r=$t/pkgroot-$pkg
        rm -rf "$r"
        mkdir -p "$r"
        case $pkg in
            image)
                mkdir -p "$r/boot"
                printf 'fake bzImage\n' > "$r/boot/vmlinuz-$ver"
                ;;
            modules)
                d=$r/lib/modules/$ver
                mkdir -p "$d/kernel/drivers/gpu/drm/helper" "$d/kernel/lib"
                cp "$t/src/helper.o" "$d/kernel/drivers/gpu/drm/helper/fake_helper.ko"
                compress_ko "$d/kernel/drivers/gpu/drm/helper/fake_helper.ko"
                cp "$t/src/other.o" "$d/kernel/lib/other.ko"
                xz -q "$d/kernel/lib/other.ko"
                printf 'kernel/drivers/gpu/drm/drm.ko\n' > "$d/modules.builtin"
                # A stale modules.dep with compressed paths, as a package could
                # carry; depmod must replace it.
                printf 'kernel/lib/other.ko.xz:\n' > "$d/modules.dep"
                if [ "$full_dep" -eq 1 ]; then
                    # What a depmod-less host must rewrite: compressed paths
                    # everywhere and a binary index that names them.
                    {
                        echo "kernel/drivers/gpu/drm/helper/fake_helper.ko.$kozext:"
                        echo "kernel/drivers/gpu/drm/vkms/vkms.ko.$kozext: kernel/drivers/gpu/drm/helper/fake_helper.ko.$kozext"
                        echo 'kernel/lib/other.ko.xz:'
                    } > "$d/modules.dep"
                    printf 'stale\n' > "$d/modules.dep.bin"
                fi
                ;;
            extra)
                d=$r/lib/modules/$ver
                mkdir -p "$d/kernel/drivers/gpu/drm/vkms"
                if [ "$with_vkms" -eq 1 ]; then
                    cp "$t/src/vkms.o" "$d/kernel/drivers/gpu/drm/vkms/vkms.ko"
                    compress_ko "$d/kernel/drivers/gpu/drm/vkms/vkms.ko"
                else
                    cp "$t/src/other.o" "$d/kernel/drivers/gpu/drm/vkms/notvkms.ko"
                fi
                ;;
        esac
        w=$t/debwork
        rm -rf "$w"
        mkdir -p "$w/control"
        printf 'Package: fake-%s\nVersion: 1\nArchitecture: amd64\n' "$pkg" > "$w/control/control"
        printf '2.0\n' > "$w/debian-binary"
        (cd "$w/control" && tar -czf "$w/control.tar.gz" .)
        if [ "$have_zstd" -eq 1 ]; then
            (cd "$r" && tar -cf - .) | zstd -q -o "$w/data.tar.zst"
        else
            (cd "$r" && tar -cf - .) | xz -c > "$w/data.tar.xz"
        fi
        rm -f "$out/fake-$pkg.deb"
        (cd "$w" && ar rc "$out/fake-$pkg.deb" debian-binary control.tar.gz data.tar.$datext)
    done
}

write_pins() { # <deb dir> <pin file>
    {
        echo "kernel $ver"
        for pkg in image modules extra; do
            s=$(sha256sum "$1/fake-$pkg.deb" | cut -d ' ' -f 1)
            echo "deb fake-$pkg.deb pool/main/f/fake/fake-$pkg.deb $s"
        done
    } > "$2"
}

run() { # <stdout file> <stderr file> wrapper args...
    o=$1
    e=$2
    shift 2
    set +e
    env CI_VKMS_MIRROR=http://mirror.invalid/ubuntu CI_VKMS_FALLBACK= sh "$wrapper" "$@" > "$o" 2> "$e"
    rc=$?
    set -e
}

# --- 1. good run --------------------------------------------------------------
build_debs "$t/good" 1
write_pins "$t/good" "$t/good.pin"
: > "$t/github_env"
CI_VKMS_DEB_DIR=$t/good CI_VKMS_PIN_FILE=$t/good.pin GITHUB_ENV=$t/github_env \
    run "$t/out1" "$t/err1" "$t/w1"
w1=$(cd "$t/w1" && pwd -P)
mods=$w1/modules/$ver
if [ "$rc" -eq 0 ]; then ok "good run exits 0"; else bad "good run exit $rc"; sed 's/^/  /' "$t/err1"; fi
expect="VKMS_KERNEL=$w1/bzImage
VKMS_MODULES=$mods"
if [ "$(cat "$t/out1")" = "$expect" ]; then ok "stdout is exactly the two VKMS_* lines"
else bad "stdout: $(cat "$t/out1")"; fi
if [ "$(cat "$t/github_env")" = "$expect" ]; then ok "GITHUB_ENV got the two lines"
else bad "GITHUB_ENV: $(cat "$t/github_env")"; fi
if [ -z "$(find "$mods" -name '*.ko.*')" ] && [ "$(find "$mods" -name '*.ko' | wc -l)" -eq 3 ]; then
    ok "only plain .ko files are left (3)"
else
    bad "module files: $(find "$mods" -name '*.ko*' | tr '\n' ' ')"
fi
if [ -f "$mods/modules.dep" ] && ! grep -q '\.ko\.' "$mods/modules.dep" &&
    grep -qx 'kernel/drivers/gpu/drm/vkms/vkms.ko: kernel/drivers/gpu/drm/helper/fake_helper.ko' "$mods/modules.dep"; then
    ok "modules.dep regenerated with .ko paths and the vkms dependency"
else
    bad "modules.dep:"; sed 's/^/  /' "$mods/modules.dep" 2>/dev/null || true
fi
if [ -f "$w1/bzImage" ] && [ ! -L "$w1/bzImage" ] && [ -r "$w1/bzImage" ] &&
    [ "$(cat "$w1/bzImage")" = 'fake bzImage' ]; then
    ok "bzImage is a readable regular copy of the vmlinuz"
else
    bad "bzImage missing or not a regular readable file"
fi
if [ ! -e "$w1/root" ] && [ "$(basename "$mods")" = "$ver" ]; then
    ok "DIR/root removed; module directory named after the kernel version"
else
    bad "DIR/root left behind or module directory misnamed"
fi
# The line vkms-vm-test.sh's sed picks up.
sel=$(sed -n 's|^\(kernel/.*/vkms\.ko[^:]*\):.*|\1|p' "$mods/modules.dep" 2>/dev/null)
if [ "$sel" = kernel/drivers/gpu/drm/vkms/vkms.ko ]; then ok "vkms-vm-test.sh's pattern finds vkms.ko"
else bad "vkms-vm-test.sh pattern found: $sel"; fi

# A second run reuses the work directory (as a CI cache would).
CI_VKMS_DEB_DIR=$t/good CI_VKMS_PIN_FILE=$t/good.pin run "$t/out1b" "$t/err1b" "$t/w1"
if [ "$rc" -eq 0 ] && cmp -s "$t/out1" "$t/out1b"; then ok "second run over the same directory"
else bad "second run exit $rc"; sed 's/^/  /' "$t/err1b"; fi

# --- 2. tampered .deb ---------------------------------------------------------
mkdir -p "$t/tampered"
cp "$t/good/"*.deb "$t/tampered/"
printf 'x' >> "$t/tampered/fake-modules.deb"
# Start from a good result in w2, which the failed run must not leave behind.
CI_VKMS_DEB_DIR=$t/good CI_VKMS_PIN_FILE=$t/good.pin run "$t/out2a" "$t/err2a" "$t/w2"
CI_VKMS_DEB_DIR=$t/tampered CI_VKMS_PIN_FILE=$t/good.pin run "$t/out2" "$t/err2" "$t/w2"
if [ "$rc" -eq 1 ] && grep -q 'checksum verification failed' "$t/err2" &&
    grep -q 'fake-modules.deb: FAILED' "$t/err2"; then
    ok "tampered .deb fails the sha256 check"
else
    bad "tampered .deb: exit $rc"; sed 's/^/  /' "$t/err2"
fi
if [ ! -e "$t/w2/root" ] && [ ! -e "$t/w2/bzImage" ] && [ ! -e "$t/w2/modules" ] &&
    [ ! -s "$t/out2" ]; then ok "nothing extracted, nothing printed"
else bad "tampered run extracted or printed something"; fi

# --- 3. no vkms.ko -------------------------------------------------------------
build_debs "$t/novkms" 0
write_pins "$t/novkms" "$t/novkms.pin"
CI_VKMS_DEB_DIR=$t/novkms CI_VKMS_PIN_FILE=$t/novkms.pin run "$t/out3" "$t/err3" "$t/w3"
if [ "$rc" -eq 1 ] && grep -q 'vkms.ko is not in the module set' "$t/err3" && [ ! -s "$t/out3" ]; then
    ok "missing vkms.ko fails"
else
    bad "missing vkms.ko: exit $rc"; sed 's/^/  /' "$t/err3"
fi

# --- 4. no work directory -------------------------------------------------------
set +e
env -u CI_VKMS_DIR -u RUNNER_TEMP -u TMPDIR CI_VKMS_DEB_DIR="$t/good" \
    CI_VKMS_PIN_FILE="$t/good.pin" sh "$wrapper" > "$t/out4" 2> "$t/err4"
rc=$?
set -e
if [ "$rc" -eq 2 ] && grep -q 'no work directory' "$t/err4"; then ok "no work directory fails (exit 2)"
else bad "no work directory: exit $rc"; sed 's/^/  /' "$t/err4"; fi

# --- 5. --print-pin (built-in pin) ----------------------------------------------
run "$t/out5" "$t/err5" --print-pin
if [ "$rc" -eq 0 ] && grep -q '^kernel: [0-9].*-generic$' "$t/out5" &&
    [ "$(grep -c '^  sha256: [0-9a-f]\{64\}$' "$t/out5")" -eq 3 ] &&
    [ "$(grep -c '^deb: linux-\(image-unsigned\|modules\|modules-extra\)-' "$t/out5")" -eq 3 ]; then
    ok "--print-pin prints kernel, three debs and sha256s"
else
    bad "--print-pin: exit $rc"; sed 's/^/  /' "$t/out5" "$t/err5"
fi

# --- 6. no depmod: sed rewrite of the packaged modules.dep ---------------------
# A PATH of links to every tool the wrapper uses, except depmod.
mkdir -p "$t/bin"
for tool in sh sha256sum find ar tar zstd xz gzip cp mv rm mkdir sed grep cat \
    wc tr basename chmod modinfo env; do
    p=$(command -v "$tool" 2>/dev/null) || continue
    case $p in /*) ln -sf "$p" "$t/bin/$tool" ;; esac
done
build_debs "$t/nodepmod" 1 1
write_pins "$t/nodepmod" "$t/nodepmod.pin"
shbin=$(command -v sh)
set +e
env PATH="$t/bin" CI_VKMS_DEB_DIR="$t/nodepmod" CI_VKMS_PIN_FILE="$t/nodepmod.pin" \
    CI_VKMS_FALLBACK= "$shbin" "$wrapper" "$t/w6" > "$t/out6" 2> "$t/err6"
rc=$?
set -e
mods6=$t/w6/modules/$ver
if [ "$rc" -eq 0 ] && grep -q 'depmod not found' "$t/err6" &&
    ! grep -q '\.ko\.' "$mods6/modules.dep" &&
    grep -qx 'kernel/drivers/gpu/drm/vkms/vkms.ko: kernel/drivers/gpu/drm/helper/fake_helper.ko' "$mods6/modules.dep" &&
    [ -z "$(find "$mods6" -name 'modules.*.bin')" ] &&
    [ -z "$(find "$mods6" -name '*.ko.*')" ]; then
    ok "without depmod: modules.dep rewritten to .ko names, .bin indexes removed"
else
    bad "without depmod: exit $rc"; sed 's/^/  /' "$t/err6"
    sed 's/^/  dep: /' "$mods6/modules.dep" 2>/dev/null || true
fi

if [ "$fails" -ne 0 ]; then
    echo "ci-vkms-kernel.test.sh: $fails failure(s)"
    exit 1
fi
echo "ci-vkms-kernel.test.sh: all passed"
