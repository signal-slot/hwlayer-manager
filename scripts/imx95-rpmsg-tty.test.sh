#!/usr/bin/env bash
# Host test for imx95-rpmsg-tty.sh: a regular file named ttyRPMSG0 under a
# temporary directory stands in for the M7's rpmsg tty.
# Run: bash scripts/imx95-rpmsg-tty.test.sh
set -eu
here=$(cd "$(dirname "$0")" && pwd)
script=$here/imx95-rpmsg-tty.sh
fx=$here/testdata/imx95-rpmsg-tty
root=$(mktemp -d "${TMPDIR:-.}/rpmsg-tty-test.XXXXXX")
root=$(cd "$root" && pwd)
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok()  { echo "ok   $1"; }
bad() { echo "FAIL $1"; fail=1; }
check() { if [ "$2" = "$3" ]; then ok "$1"; else bad "$1 (got $2, want $3)"; fi; }

# run ARGS...: sets rc, output in $root/stdout and $root/stderr.
run() {
	rc=0
	sh "$script" "$@" >"$root/stdout" 2>"$root/stderr" || rc=$?
}

mkdir -p "$root/devdir" "$root/empty"
cp "$fx/ttyRPMSG0" "$root/devdir/ttyRPMSG0"
seeded=$(cat "$fx/ttyRPMSG0")

# send appends MESSAGE and a newline, keeping what was there
run --dir "$root/devdir" send 'hello m7'
check "send exit" "$rc" 0
check "send appends" "$(cat "$root/devdir/ttyRPMSG0")" "$seeded"$'\nhello m7'
if [ -s "$root/stdout" ]; then bad "send prints nothing"; else ok "send prints nothing"; fi

# RPMSG_TTY_DIR is the default DIR
rc=0
RPMSG_TTY_DIR=$root/devdir sh "$script" send 'via env' >/dev/null 2>&1 || rc=$?
check "send via RPMSG_TTY_DIR exit" "$rc" 0
check "send via RPMSG_TTY_DIR" "$(tail -n1 "$root/devdir/ttyRPMSG0")" 'via env'

# read prints the pre-seeded line and returns within the timeout
cp "$fx/ttyRPMSG0" "$root/devdir/ttyRPMSG0"
start=$SECONDS
run --dir "$root/devdir" --timeout 3 read
took=$((SECONDS - start))
check "read exit" "$rc" 0
check "read output" "$(cat "$root/stdout")" "$seeded"
if [ "$took" -le 3 ]; then ok "read within timeout (${took}s)"; else bad "read within timeout (${took}s > 3s)"; fi

# a device that never yields data (a FIFO with no writer) is cut off at the
# timeout, even when stdout is a pipe
if command -v mkfifo >/dev/null 2>&1; then
	mkdir -p "$root/fifo"
	mkfifo "$root/fifo/ttyRPMSG0"
	start=$SECONDS
	rc=0
	out=$(sh "$script" --dir "$root/fifo" --timeout 1 read 2>/dev/null) || rc=$?
	took=$((SECONDS - start))
	check "blocking read exit" "$rc" 0
	check "blocking read output" "$out" ""
	if [ "$took" -le 3 ]; then ok "blocking read stops at timeout (${took}s)"; else bad "blocking read stops at timeout (${took}s)"; fi
else
	echo "skip blocking read: no mkfifo"
fi

# no device: exit 1, a message, nothing created
run --dir "$root/empty" read
check "missing device read exit" "$rc" 1
if grep -Fq 'no ttyRPMSG*' "$root/stderr"; then ok "missing device message"; else bad "missing device message"; fi
run --dir "$root/empty" send x
check "missing device send exit" "$rc" 1
if [ -z "$(ls -A "$root/empty")" ]; then ok "missing device writes nothing"; else bad "missing device writes nothing"; fi
run --dir "$root/nonexistent" read
check "missing dir exit" "$rc" 1

# bad arguments: exit 2
run --dir "$root/devdir";                         check "no command" "$rc" 2
run --dir "$root/devdir" send;                    check "send without message" "$rc" 2
run --dir "$root/devdir" send a b;                check "send with two messages" "$rc" 2
run --dir "$root/devdir" read extra;              check "read with an argument" "$rc" 2
run --dir "$root/devdir" frob;                    check "unknown command" "$rc" 2
run --dir "$root/devdir" --bogus read;            check "unknown option" "$rc" 2
run --dir "$root/devdir" --timeout 0 read;        check "zero timeout" "$rc" 2
run --dir "$root/devdir" --timeout x read;        check "non-numeric timeout" "$rc" 2
run --dir "$root/devdir" --timeout;               check "timeout without value" "$rc" 2
run --dir;                                     check "dir without value" "$rc" 2
if grep -Fq 'usage:' "$root/stderr"; then ok "usage text"; else bad "usage text"; fi
# usage errors never touch the device
check "usage errors leave device" "$(cat "$root/devdir/ttyRPMSG0")" "$seeded"

# board-side busybox lint
lint=0
sh "$here/check-busybox-compat.sh" "$script" || lint=$?
check "busybox lint" "$lint" 0

exit "$fail"
