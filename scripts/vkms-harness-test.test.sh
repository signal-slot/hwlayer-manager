#!/bin/sh
# Host test for vkms-harness-test.sh with cargo, timeout and qemu-system-x86_64
# mocked on PATH. A copy of the script runs in a scratch tree, so its target/
# directory is the scratch one. The qemu mock unpacks the initramfs, keeps its
# commands.list and prints a console ending in VM_TEST_RESULT=$MOCK_RESULT,
# or without that line when MOCK_RESULT is empty.
# No VM, no vkms, no root, no real build.
#
# The script has no per-scenario time limit, only VKMS_TIMEOUT for the whole
# VM run; that one is checked.

here=$(cd "$(dirname "$0")" && pwd)
T=$(mktemp -d "${TMPDIR:-/tmp}/vkms-harness-test.XXXXXX") || exit 1
trap 'rm -rf "$T"' EXIT
trap 'exit 1' INT TERM

mkdir -p "$T/bin" "$T/root/scripts" "$T/mod/kernel/drivers/gpu/drm/vkms" "$T/out"
cp "$here/vkms-harness-test.sh" "$T/root/scripts/"
# The checker is mocked: it records its argument and the log it was given.
cat > "$T/root/scripts/check-fence-order.sh" <<'MOCK'
echo "$*" >> "$MOCK_OUT/order.log"
cp "$1" "$MOCK_OUT/order.input"
exit "${MOCK_ORDER:-0}"
MOCK
: > "$T/kernel"
printf '%s\n' \
	'kernel/drivers/gpu/drm/vkms/vkms.ko: kernel/drivers/gpu/drm/dep.ko' \
	'kernel/drivers/gpu/drm/dep.ko:' > "$T/mod/modules.dep"
: > "$T/mod/kernel/drivers/gpu/drm/vkms/vkms.ko"
: > "$T/mod/kernel/drivers/gpu/drm/dep.ko"

cat > "$T/bin/cargo" <<'MOCK'
#!/bin/sh
echo "$*" >> "$MOCK_OUT/cargo.log"
mkdir -p target/x86_64-unknown-linux-musl/release
: > target/x86_64-unknown-linux-musl/release/vm-init
: > target/x86_64-unknown-linux-musl/release/drm-harness
MOCK
cat > "$T/bin/timeout" <<'MOCK'
#!/bin/sh
echo "$1" >> "$MOCK_OUT/timeout.log"
shift
exec "$@"
MOCK
cat > "$T/bin/qemu-system-x86_64" <<'MOCK'
#!/bin/sh
echo "$*" >> "$MOCK_OUT/qemu.log"
while [ $# -gt 0 ]; do
	[ "$1" = -initrd ] && initrd=$2
	shift
done
d=$MOCK_OUT/unpacked
rm -rf "$d"
mkdir "$d"
(cd "$d" && gzip -dc "$initrd" | cpio --quiet -i)
cp "$d/commands.list" "$MOCK_OUT/commands.list"
cp "$d/modules.list" "$MOCK_OUT/modules.list"
echo "boot noise"
echo "--- command: mocked"
[ -z "$MOCK_VERDICT" ] || echo "$MOCK_VERDICT"
echo "--- exit ${MOCK_EXIT:-0}: mocked"
[ -z "$MOCK_RESULT" ] || echo "VM_TEST_RESULT=$MOCK_RESULT"
MOCK
chmod +x "$T/bin/cargo" "$T/bin/timeout" "$T/bin/qemu-system-x86_64"

PATH=$T/bin:$PATH
MOCK_OUT=$T/out
export MOCK_OUT
VKMS_KERNEL=$T/kernel
VKMS_MODULES=$T/mod
export VKMS_KERNEL VKMS_MODULES
S=$T/root/scripts/vkms-harness-test.sh

fails=0
# check DESCRIPTION CONDITION...: run the condition, count a failure.
check() {
	d=$1
	shift
	if "$@"; then echo "ok   $d"; else echo "FAIL $d"; fails=$((fails + 1)); fi
}
run() { sh "$S" "$@" > "$T/stdout" 2> "$T/stderr"; }
status() {
	want=$1
	shift
	"$@" > /dev/null 2>&1
	[ $? -eq "$want" ]
}
reset() {
	rm -rf "$T/out" "$T/root/target"
	mkdir "$T/out"
	MOCK_RESULT=0
	export MOCK_RESULT
	unset VKMS_TIMEOUT MOCK_VERDICT MOCK_EXIT MOCK_ORDER
}
has() { grep -q -- "$1" "$T/out/commands.list"; }

reset
check "default list: script succeeds" run
check "VM console result is shown" grep -q 'VM_TEST_RESULT=0' "$T/stdout"
check "harness and vm-init are built" grep -q 'composition-drm-harness' "$T/out/cargo.log"
for s in two-planes zorder-alpha move combos rotate ' all$' modeset \
	'recovery --loss master' 'recovery --loss disable' \
	'--source kernel-lease revoke' '--source kernel-lease all' \
	'--producers external all' '--source dlm --lease vkms'; do
	check "default list runs: $s" has "^/bin/drm-harness.*$s"
done
check "default list: lessor started" has '^& /bin/drm-harness lessor'
check "vkms module loaded last with overlay and cursor" \
	sh -c "tail -n 1 '$T/out/modules.list' | grep -q 'enable_overlay=1 enable_cursor=1'"
check "dependency module comes first" sh -c "head -n 1 '$T/out/modules.list' | grep -q 'dep.ko'"
check "default VM time limit is 900" grep -qx 900 "$T/out/timeout.log"

reset
VKMS_TIMEOUT=42
export VKMS_TIMEOUT
run
check "VKMS_TIMEOUT is passed to timeout" grep -qx 42 "$T/out/timeout.log"

reset
MOCK_RESULT=1
export MOCK_RESULT
check "a failing command makes the script fail" status 1 sh "$S"

reset
printf '%s\n' '/bin/drm-harness --seconds 1 modeset' > "$T/cmds"
check "custom COMMANDS-FILE succeeds" run "$T/cmds"
check "custom list replaces the default" sh -c "[ \$(wc -l < '$T/out/commands.list') -eq 1 ] && grep -q modeset '$T/out/commands.list'"

reset
check "missing COMMANDS-FILE exits 2" status 2 sh "$S" "$T/nope"
check "unreadable kernel exits 2" env VKMS_KERNEL="$T/nokernel" sh -c "sh '$S' >/dev/null 2>&1; [ \$? -eq 2 ]"
mkdir "$T/emptymod"
check "no modules.dep exits 2" env VKMS_MODULES="$T/emptymod" sh -c "sh '$S' >/dev/null 2>&1; [ \$? -eq 2 ]"
: > "$T/emptymod/modules.dep"
check "no vkms module exits 2" env VKMS_MODULES="$T/emptymod" sh -c "sh '$S' >/dev/null 2>&1; [ \$? -eq 2 ]"

# --fences: only the in-fence group, verdicts are the result.
reset
MOCK_RESULT=1
MOCK_EXIT=1
MOCK_VERDICT='VERDICT fence-hold FAIL'
export MOCK_RESULT MOCK_EXIT MOCK_VERDICT
check "--fences: a FAIL verdict is a result, exit 0" run --fences
check "--fences: list is the fences group only" sh -c "[ \$(wc -l < '$T/out/commands.list') -eq 1 ]"
check "--fences: auto source" has 'drm-harness --fence-source auto .*fences$'
check "--fences: trace is requested" has -- '--trace /dev/console'
check "--fences: verdict line is printed" grep -q 'VERDICT fence-hold FAIL' "$T/stdout"
check "--fences: tagged as vkms VM, not a board" grep -q 'vkms VM.*not a board' "$T/stdout"
check "--fences: check-fence-order.sh is run" test -s "$T/out/order.log"
check "--fences: checker gets the command output" grep -q 'VERDICT fence-hold' "$T/out/order.input"
MOCK_ORDER=1
export MOCK_ORDER
check "--fences: an order violation fails the run" status 1 sh "$S" --fences
reset
MOCK_RESULT=1
export MOCK_RESULT
check "--fences: no VERDICT line fails the run" status 1 sh "$S" --fences
reset
MOCK_RESULT=
MOCK_VERDICT='VERDICT fence-hold PASS'
export MOCK_RESULT MOCK_VERDICT
check "--fences: verdicts without a result line fail the run" status 1 run --fences
check "--fences: the message names the timeout" grep -q 'VKMS_TIMEOUT' "$T/stderr"
check "--fences: the message names the console log" grep -q 'target/vkms-harness/console.log' "$T/stderr"
for r in 0 1; do
	reset
	MOCK_RESULT=$r
	MOCK_VERDICT='VERDICT fence-hold PASS'
	export MOCK_RESULT MOCK_VERDICT
	check "--fences: verdicts with VM_TEST_RESULT=$r are accepted" run --fences
done
reset
printf '%s\n' '/bin/drm-harness fences' > "$T/cmds"
MOCK_VERDICT='VERDICT fence-hold PASS'
export MOCK_VERDICT
run --fences "$T/cmds"
check "--fences with COMMANDS-FILE uses the file" grep -qx '/bin/drm-harness fences' "$T/out/commands.list"
reset
run
check "default list has no fences line without --fences" sh -c "! grep -q 'fences' '$T/out/commands.list'"

if [ "$fails" -ne 0 ]; then echo "$fails check(s) failed"; exit 1; fi
echo "all checks passed"
