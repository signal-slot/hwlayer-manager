#!/bin/sh
# Runs tools/drm-harness on vkms inside a throwaway QEMU VM.
#
# Same VM as scripts/vkms-vm-test.sh: the host's kernel image, an initramfs
# with tools/vm-init as PID 1, the vkms modules and, here, the statically
# linked drm-harness at /bin/drm-harness. vm-init runs the command lines of
# /commands.list (see tools/vm-init) instead of the vkms tests. Nothing on
# the host is touched: no module is loaded, no root is needed.
#
# The results are vkms only. vkms has no zpos or alpha properties and one
# primary, eight overlay and one cursor plane, so some refusals are expected
# and are the profile's, not the harness's.
#
# Usage: scripts/vkms-harness-test.sh [--fences] [COMMANDS-FILE]
#   COMMANDS-FILE  lines for vm-init's /commands.list [default: the list below]
#   --fences       run only the in-fence scenarios (docs/fences/imx95-board-check-design.md
#                  F1-F4): `drm-harness --fence-source auto --trace /dev/console
#                  fences`. Without COMMANDS-FILE this is the whole list. The
#                  VERDICT lines are printed and the exit status is 0 if the
#                  VM finished (VM_TEST_RESULT= on the console) and the group
#                  printed VERDICT lines, whatever they say: a
#                  FAIL or BLOCKED is the result, not a script error. F1
#                  passed on vkms in the QEMU VM (observed 2026-12-12,
#                  docs/fences/vkms-source.md section 7a). Why, inferred
#                  from source: a nonblocking vkms commit is held until the
#                  in-fence signals
#                  (docs/fences/vkms-errored-fence-source.md sections 3
#                  and 4). The trace goes to the console and
#                  scripts/check-fence-order.sh runs on it afterwards.
#                  vkms-VM result only, never a board result.
#
# Environment:
#   VKMS_KERNEL   kernel image       (default: /usr/src/linux/arch/x86/boot/bzImage)
#   VKMS_MODULES  module directory   (default: /lib/modules/$(uname -r))
#   VKMS_TIMEOUT  seconds for the whole VM run (default: 900)
# The two must belong to the same kernel build.
#
# The full console is kept in target/vkms-harness/console.log; the output
# of the commands is printed. The exit status is 0 only if every command
# exited with 0.
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
kernel=${VKMS_KERNEL:-/usr/src/linux/arch/x86/boot/bzImage}
modules=${VKMS_MODULES:-/lib/modules/$(uname -r)}
vm_timeout=${VKMS_TIMEOUT:-900}
target=x86_64-unknown-linux-musl
work=$root/target/vkms-harness
fences=
if [ "${1:-}" = --fences ]; then fences=1; shift; fi
commands=${1:-}

[ -r "$kernel" ] || { echo "kernel image not readable: $kernel" >&2; exit 2; }
[ -r "$modules/modules.dep" ] || { echo "no modules.dep in $modules" >&2; exit 2; }
[ -z "$commands" ] || [ -r "$commands" ] || { echo "not readable: $commands" >&2; exit 2; }

cd "$root"
cargo build --quiet -p vm-init --target "$target" --release
cargo build --quiet -p composition-drm-harness --bin drm-harness --target "$target" --release

rm -rf "$work"
mkdir -p "$work/root/bin" "$work/root/modules"
cp "target/$target/release/vm-init" "$work/root/init"
cp "target/$target/release/drm-harness" "$work/root/bin/drm-harness"

if [ -n "$commands" ]; then
    cp "$commands" "$work/root/commands.list"
elif [ -n "$fences" ]; then
    # sw_sync is there only if the VM kernel has CONFIG_SW_SYNC (vm-init
    # mounts debugfs); otherwise the verdicts are BLOCKED no fence source.
    echo "/bin/drm-harness --fence-source auto --trace /dev/console fences" \
        > "$work/root/commands.list"
else
    h="/bin/drm-harness --seconds 1"
    cat > "$work/root/commands.list" <<EOF
# DRM master descriptor, buffers allocated by the harness.
$h two-planes
$h zorder-alpha
$h move
$h combos
$h rotate
$h all
# modeset and recovery are not part of \`all\`. vkms lists several modes, so
# modeset switches to the first other progressive one that TEST_ONLY accepts
# (no argument needed) and back. recovery loses the CRTC with --loss master:
# a second descriptor on the node takes master from the engine's and turns
# the CRTC off (ACTIVE=0), as a compositor would; vkms has no lease and no
# hotplug, so nothing else takes the display. --loss disable (a commit
# turning the CRTC off on the engine's own descriptor) is run as well.
$h modeset
$h recovery --loss master
$h recovery --loss disable
# Kernel DRM lease made in-process, with the revocation scenario.
$h --source kernel-lease revoke
$h --source kernel-lease all
# Buffers from separate producer processes, as DMA-BUFs.
$h --producers external all
$h --source kernel-lease --producers external revoke
# The WP0 "Later" scenarios (tools/drm-harness/src/wp0_later.rs). They need
# DRM master, so they come before the lessor below, which holds it. Never part
# of \`all\`, so named here. video-ui commits an NV12 layer under an ARGB UI;
# a vkms kernel whose planes do not list NV12 ends with VERDICT video-ui
# BLOCKED (exit 3, the UI is shown without the video). That verdict is
# accepted below; a failing verdict is not. priority-hold keeps a priority
# layer on its plane and checks the refusal case. producer-crash SIGKILLs an
# external producer while its buffer is on a plane, then restarts it.
$h video-ui
$h priority-hold
$h --producers external producer-crash
# A lease received over drm-lease-manager's protocol from drm-harness lessor.
& /bin/drm-harness lessor --lease vkms --dlm-dir /tmp
wait /tmp/vkms
$h --source dlm --lease vkms --dlm-dir /tmp all
EOF
fi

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
timeout "$vm_timeout" qemu-system-x86_64 $accel -smp 2 -m 1024 -nographic -vga none -no-reboot \
    -kernel "$kernel" -initrd "$work/initramfs.gz" \
    -append "console=ttyS0 quiet panic=-1 rdinit=/init" \
    < /dev/null | tr -d '\r' > "$work/console.log" || true

# Show the commands' output only; the full console is kept in console.log.
# Not anchored: the first line follows the firmware's escape sequences.
sed -n '/--- command: /,/^VM_TEST_RESULT=/p' "$work/console.log" | sed 's/^.*--- command: /--- command: /'
if [ -n "$fences" ]; then
    # The group's own verdicts are the result; its exit code (1 on a FAIL,
    # 3 on BLOCKED) is not a failure of the run. Only a VM that broke is.
    if grep -q '^--- timeout\|^vm-init:' "$work/console.log"; then exit 1; fi
    # Without the result line the VM did not finish, whatever it printed.
    grep -q '^VM_TEST_RESULT=' "$work/console.log" || {
        echo "no VM_TEST_RESULT= line: the VM stalled, panicked or hit the timeout (VKMS_TIMEOUT=$vm_timeout s); see $work/console.log" >&2
        exit 1
    }
    echo "--- vkms VM, kernel image $kernel, $(date +%Y-%m-%d): not a board"
    grep '^VERDICT \|^FENCE-SOURCE ' "$work/console.log" > "$work/verdicts.txt" || true
    [ -s "$work/verdicts.txt" ] || { echo "no VERDICT line from the fences group" >&2; exit 1; }
    if [ -f "$root/scripts/check-fence-order.sh" ]; then
        sed -n '/--- command: /,/^--- exit /p' "$work/console.log" > "$work/fences.log"
        sh "$root/scripts/check-fence-order.sh" "$work/fences.log" || exit 1
    else
        echo "scripts/check-fence-order.sh not found: order not checked"
    fi
    exit 0
fi
grep -q '^VM_TEST_RESULT=0' "$work/console.log" && exit 0
# vm-init passes only commands that exit 0, but video-ui exits 3 with
# VERDICT video-ui BLOCKED where no vkms plane lists NV12 (a vkms result,
# not a failure). Accept the run if that is the only non-zero exit.
grep -q '^VM_TEST_RESULT=1' "$work/console.log" || exit 1
if grep -q '^--- timeout\|^vm-init:' "$work/console.log"; then exit 1; fi
bad=$(grep '^--- exit [0-9-]*: ' "$work/console.log" | grep -v '^--- exit 0: ' |
    grep -v '^--- exit 3: .* video-ui$' || true)
[ -z "$bad" ] || exit 1
grep -q '^VERDICT video-ui BLOCKED' "$work/console.log"
