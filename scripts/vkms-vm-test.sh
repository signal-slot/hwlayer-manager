#!/bin/sh
# Runs the vkms integration tests inside a throwaway QEMU VM.
#
# Nothing on the host is touched: no module is loaded, no root is needed
# (only access to /dev/kvm, and even that is optional). The VM boots the
# host's kernel image with an initramfs holding a tiny init, the vkms
# modules and the statically linked test binary.
#
# It runs these, all against vkms with an overlay plane enabled
# (enable_overlay=1, set only inside the VM): the ignored tests of
# composition-drm's `vkms`, `vkms_fence`, `vkms_outfence`, `vkms_implicit_sync`,
# `vkms_errored_fence`, `latch_two_events` and `vkms_compose` tests, and the `twoplane` example for a bounded
# number of frames, with its unsupported-combination list. The example's
# VERDICT lines are printed and its final `VERDICT twoplane: PASS` is
# required. After these it runs the read-only examples `probe --raw`, `props`
# and `kms_sweep combos --max 3 --sets 4` (TEST_ONLY commits only, a small
# window bound). The script prints one line per example,
# `VERDICT-EXAMPLE <name>: PASS|FAIL (exit N)`, taken from the exit status
# vm-init records, and fails if any of them is not PASS. `vkms_compose`
# (pre-composition: a frame blended by DrmBlender on a one-plane lease must
# give the CRC of the same picture rendered flat) gets the same kind of line,
# `VERDICT-COMPOSE vkms_compose: PASS|FAIL (exit N)`. This is a virtual device: a vkms result is never a hardware
# result and says nothing about any SoC's planes, scanout or timing.
#
# Environment:
#   VKMS_KERNEL   kernel image       (default: /usr/src/linux/arch/x86/boot/bzImage)
#   VKMS_MODULES  module directory   (default: /lib/modules/$(uname -r))
# The two must belong to the same kernel build; a version mismatch is refused
# (exit 2).
#   VKMS_VM_TIMEOUT  seconds the QEMU run may take (default: 900). On expiry
#                    the VM is killed and the run fails with "VM did not finish".
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
kernel=${VKMS_KERNEL:-/usr/src/linux/arch/x86/boot/bzImage}
modules=${VKMS_MODULES:-/lib/modules/$(uname -r)}
target=x86_64-unknown-linux-musl
work=$root/target/vkms-vm

[ -r "$kernel" ] || { echo "kernel image not readable: $kernel" >&2; exit 2; }
[ -r "$modules/modules.dep" ] || { echo "no modules.dep in $modules" >&2; exit 2; }

# Refuse a kernel and modules of different versions. The kernel release comes
# from the image header (`file`), the modules' from the directory name; the
# check is skipped, with a note, when either cannot be read.
kver=$(file -bL "$kernel" 2>/dev/null | sed -n 's/.*[Vv]ersion \([^ ,]*\).*/\1/p' | head -n 1)
mver=$(basename "$modules")
case $mver in
    [0-9]*) ;;
    *) mver= ;;
esac
if [ -n "$kver" ] && [ -n "$mver" ]; then
    if [ "$kver" != "$mver" ]; then
        echo "kernel/modules version mismatch: kernel $kver ($kernel) vs modules $mver ($modules)" >&2
        echo "set VKMS_KERNEL and VKMS_MODULES to the same kernel build" >&2
        exit 2
    fi
else
    echo "note: kernel/modules version check skipped (kernel '${kver:-unknown}', modules '${mver:-unknown}')" >&2
fi

cd "$root"
cargo build --quiet -p vm-init --target "$target" --release
test_exe=$(cargo test -p composition-drm --test vkms --target "$target" --no-run 2>&1 |
    sed -n 's/.*Executable.*(\(.*\))$/\1/p')
[ -x "$test_exe" ] || { echo "could not build the vkms test binary" >&2; exit 2; }
fence_exe=$(cargo test -p composition-drm --test vkms_fence --target "$target" --no-run 2>&1 |
    sed -n 's/.*Executable.*(\(.*\))$/\1/p')
[ -x "$fence_exe" ] || { echo "could not build the vkms_fence test binary" >&2; exit 2; }
outfence_exe=$(cargo test -p composition-drm --test vkms_outfence --target "$target" --no-run 2>&1 |
    sed -n 's/.*Executable.*(\(.*\))$/\1/p')
[ -x "$outfence_exe" ] || { echo "could not build the vkms_outfence test binary" >&2; exit 2; }
implicit_exe=$(cargo test -p composition-drm --test vkms_implicit_sync --target "$target" --no-run 2>&1 |
    sed -n 's/.*Executable.*(\(.*\))$/\1/p')
[ -x "$implicit_exe" ] || { echo "could not build the vkms_implicit_sync test binary" >&2; exit 2; }
errored_exe=$(cargo test -p composition-drm --test vkms_errored_fence --target "$target" --no-run 2>&1 |
    sed -n 's/.*Executable.*(\(.*\))$/\1/p')
[ -x "$errored_exe" ] || { echo "could not build the vkms_errored_fence test binary" >&2; exit 2; }
latch_exe=$(cargo test -p composition-drm --test latch_two_events --target "$target" --no-run 2>&1 |
    sed -n 's/.*Executable.*(\(.*\))$/\1/p')
[ -x "$latch_exe" ] || { echo "could not build the latch_two_events test binary" >&2; exit 2; }
compose_exe=$(cargo test -p composition-drm --test vkms_compose --target "$target" --no-run 2>&1 |
    sed -n 's/.*Executable.*(\(.*\))$/\1/p')
[ -x "$compose_exe" ] || { echo "could not build the vkms_compose test binary" >&2; exit 2; }
cargo build --quiet -p composition-drm --example twoplane --target "$target"
twoplane_exe=target/$target/debug/examples/twoplane
[ -x "$twoplane_exe" ] || { echo "could not build the twoplane example" >&2; exit 2; }

for ex in probe props kms_sweep; do
    cargo build --quiet -p composition-drm --example "$ex" --target "$target" ||
        { echo "could not build the $ex example" >&2; exit 2; }
    [ -x "target/$target/debug/examples/$ex" ] ||
        { echo "could not build the $ex example" >&2; exit 2; }
done

rm -rf "$work"
mkdir -p "$work/root/opt" "$work/root/modules"
cp "target/$target/release/vm-init" "$work/root/init"
cp "$test_exe" "$work/root/opt/vkms"
cp "$fence_exe" "$work/root/opt/vkms_fence"
cp "$outfence_exe" "$work/root/opt/vkms_outfence"
cp "$implicit_exe" "$work/root/opt/vkms_implicit_sync"
cp "$errored_exe" "$work/root/opt/vkms_errored_fence"
cp "$latch_exe" "$work/root/opt/latch_two_events"
cp "$compose_exe" "$work/root/opt/vkms_compose"
cp "$twoplane_exe" "$work/root/opt/twoplane"
for ex in probe props kms_sweep; do
    cp "target/$target/debug/examples/$ex" "$work/root/opt/$ex"
done
# Run by vm-init in this order; a command passes if it exits with 0.
cat > "$work/root/commands.list" <<'LIST'
/opt/vkms --ignored --test-threads=1
/opt/vkms_fence --ignored --test-threads=1 --nocapture
/opt/vkms_outfence --ignored --test-threads=1 --nocapture
/opt/vkms_implicit_sync --ignored --test-threads=1 --nocapture
/opt/vkms_errored_fence --ignored --test-threads=1 --nocapture
/opt/latch_two_events --ignored --test-threads=1 --nocapture
/opt/vkms_compose --ignored --test-threads=1 --nocapture
/opt/twoplane /dev/dri/card0 --frames 60 --unsupported
/opt/probe --raw /dev/dri/card0
/opt/props /dev/dri/card0
/opt/kms_sweep combos /dev/dri/card0 --max 3 --sets 4
LIST

# vkms and its dependencies, dependencies first.
vkms=$(sed -n 's|^\(kernel/.*/vkms\.ko[^:]*\):.*|\1|p' "$modules/modules.dep")
[ -n "$vkms" ] || { echo "vkms module not found in $modules" >&2; exit 2; }
deps=$(sed -n "s|^$vkms: *||p" "$modules/modules.dep")
: > "$work/root/modules.list"
n=0
for module in $(echo "$deps" | tr ' ' '\n' | sed '1!G;h;$!d') "$vkms"; do
    case $module in
        *.ko) ;;
        *) echo "compressed module not supported: $module" >&2; exit 2 ;;
    esac
    n=$((n + 1))
    name=$(printf '%02d-%s' "$n" "$(basename "$module")")
    cp "$modules/$module" "$work/root/modules/$name"
    params=
    [ "$module" = "$vkms" ] && params=" enable_overlay=1 enable_cursor=1"
    echo "/modules/$name$params" >> "$work/root/modules.list"
done

(cd "$work/root" && find . | cpio --quiet -o -H newc | gzip -1) > "$work/initramfs.gz"

accel=
[ -w /dev/kvm ] && accel="-enable-kvm -cpu host"
# shellcheck disable=SC2086
timeout "${VKMS_VM_TIMEOUT:-900}" qemu-system-x86_64 $accel -m 512 -nographic -vga none -no-reboot \
    -kernel "$kernel" -initrd "$work/initramfs.gz" \
    -append "console=ttyS0 quiet panic=-1 rdinit=/init" \
    < /dev/null | tr -d '\r' > "$work/console.log" || true

# A run that never printed VM_TEST_RESULT (stall, timeout, kernel panic) is a
# failure, whatever else the log holds.
vm_done=1
grep -q '^VM_TEST_RESULT=' "$work/console.log" || vm_done=0

# Show the test output only; the full console is kept in console.log.
sed -n '/--- command:/,/^VM_TEST_RESULT=/p' "$work/console.log"
[ "$vm_done" = 1 ] ||
    echo "VM did not finish: no VM_TEST_RESULT line within ${VKMS_VM_TIMEOUT:-900}s (see $work/console.log)"
echo "(vkms is a virtual device: none of this is a hardware result)"
rc=0
[ "$vm_done" = 1 ] || rc=1
for ex in probe props kms_sweep; do
    code=$(sed -n "s|^--- exit \(-\{0,1\}[0-9]*\): /opt/$ex .*|\1|p" "$work/console.log" | tail -n 1)
    if [ "$code" = 0 ]; then
        echo "VERDICT-EXAMPLE $ex: PASS (exit 0)"
    else
        echo "VERDICT-EXAMPLE $ex: FAIL (exit ${code:-not run})"
        rc=1
    fi
done
code=$(sed -n "s|^--- exit \(-\{0,1\}[0-9]*\): /opt/vkms_compose .*|\1|p" "$work/console.log" | tail -n 1)
if [ "$code" = 0 ]; then
    echo "VERDICT-COMPOSE vkms_compose: PASS (exit 0)"
else
    echo "VERDICT-COMPOSE vkms_compose: FAIL (exit ${code:-not run})"
    rc=1
fi
grep -q '^VERDICT twoplane: PASS' "$work/console.log" || rc=1
grep -q '^VM_TEST_RESULT=0' "$work/console.log" || rc=1
exit $rc
