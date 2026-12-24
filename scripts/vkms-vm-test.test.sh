#!/bin/sh
# Static self-test of vkms-vm-test.sh. It only reads the script: it never runs
# it, never boots the VM or QEMU, loads no module and touches no DRM, udev or
# seat configuration. The script has no usage, help or dry-run mode (it starts
# building and booting at once), so none is exercised.

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
script=$here/vkms-vm-test.sh
fence=$root/crates/composition-drm/tests/vkms_fence.rs

fails=0
# check DESCRIPTION CONDITION...: run the condition, count a failure.
check() {
	desc=$1
	shift
	if "$@"; then echo "ok   $desc"; else echo "FAIL $desc"; fails=$((fails + 1)); fi
}
has() { grep -q -e "$1" "$script"; }
lacks() { ! grep -q -E -e "$1" "$script"; }

check "script exists" test -f "$script"
check "sh -n syntax" sh -n "$script"
if command -v bash >/dev/null 2>&1; then
	check "bash -n syntax" bash -n "$script"
else
	echo "skip bash -n: bash not installed"
fi
if command -v shellcheck >/dev/null 2>&1; then
	check "shellcheck" shellcheck "$script"
else
	echo "skip shellcheck: not installed"
fi
check "uses set -eu" has '^set -eu'
check "fence test source exists" test -f "$fence"
check "fence test is #[ignore]" grep -q '#\[ignore' "$fence"
check "fence test target is built" has '--test vkms_fence'
check "fence binary is copied into the initramfs" has 'opt/vkms_fence'
check "fence binary is in commands.list with --ignored" has '^/opt/vkms_fence --ignored'
check "out-fence test target is built" has '--test vkms_outfence'
check "out-fence binary is copied into the initramfs" has 'opt/vkms_outfence'
check "out-fence binary is in commands.list with --ignored" has '^/opt/vkms_outfence --ignored'
check "implicit-sync test source is #[ignore]" grep -q '#\[ignore' "$root/crates/composition-drm/tests/vkms_implicit_sync.rs"
check "implicit-sync test target is built" has '--test vkms_implicit_sync'
check "implicit-sync binary is copied into the initramfs" has 'opt/vkms_implicit_sync'
check "implicit-sync binary is in commands.list with --ignored" has '^/opt/vkms_implicit_sync --ignored'
check "errored-fence test source is #[ignore]" grep -q '#\[ignore' "$root/crates/composition-drm/tests/vkms_errored_fence.rs"
check "errored-fence test target is built" has '--test vkms_errored_fence'
check "errored-fence binary is copied into the initramfs" has 'opt/vkms_errored_fence'
check "errored-fence binary is in commands.list with --ignored" has '^/opt/vkms_errored_fence --ignored --test-threads=1 --nocapture'
check "compose test source exists" test -f "$root/crates/composition-drm/tests/vkms_compose.rs"
check "compose test is #[ignore]" grep -q '#\[ignore' "$root/crates/composition-drm/tests/vkms_compose.rs"
check "compose test target is built" has '--test vkms_compose'
check "compose binary is copied into the initramfs" has 'opt/vkms_compose'
check "compose binary is in commands.list with --ignored" has '^/opt/vkms_compose --ignored --test-threads=1 --nocapture'
check "compose verdict line is printed" has 'VERDICT-COMPOSE vkms_compose: PASS'
check "a missing compose verdict fails the run" has 'VERDICT-COMPOSE vkms_compose: FAIL'
check "kernel overridable" has 'VKMS_KERNEL'
check "modules overridable" has 'VKMS_MODULES'
check "vkms parameters are set only inside the VM" has 'enable_overlay=1'
check "script states vkms is not a hardware result" has 'none of this is a hardware result'
check "no host module loading" lacks '^[[:space:]]*(sudo[[:space:]]+)?(modprobe|insmod|rmmod)'
check "no sudo, udev or seat commands" lacks '(sudo|udevadm|loginctl|seatd)'

if [ "$fails" -ne 0 ]; then
	echo "$fails check(s) failed" >&2
	exit 1
fi
echo "all checks passed"
