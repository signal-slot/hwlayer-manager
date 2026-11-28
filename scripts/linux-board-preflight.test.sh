#!/bin/sh
# Host test for linux-board-preflight.sh on a mocked board tree: two
# connectors (one connected with 2 modes, one disconnected), a stubbed
# systemctl, a stub harness. No board.

here=$(cd "$(dirname "$0")" && pwd)
script=$here/linux-board-preflight.sh
T=$(mktemp -d "${TMPDIR:-/tmp}/preflight-test.XXXXXX") || exit 1
trap 'rm -rf "$T"' EXIT
trap 'exit 1' INT TERM

mkdir "$T/bin"
cat > "$T/bin/systemctl" <<'MOCK'
#!/bin/sh
echo "$*" >> "$MOCK_LOG"
if [ "$1" = is-active ] && [ "$2" = "${MOCK_ACTIVE:-}" ]; then echo active; exit 0; fi
echo inactive; exit 3
MOCK
chmod +x "$T/bin/systemctl"
cat > "$T/harness-ok" <<'H'
#!/bin/sh
printf 'Scenarios:\n  rotate        x\n  modeset       x\n  recovery      x\n'
H
cat > "$T/harness-nomode" <<'H'
#!/bin/sh
printf 'Scenarios:\n  rotate        x\n'
H
cat > "$T/harness-bad" <<'H'
#!/bin/sh
echo boom >&2; exit 7
H
chmod +x "$T/harness-ok" "$T/harness-nomode" "$T/harness-bad"
PATH=$T/bin:$PATH
MOCK_LOG=$T/log
MOCK_ACTIVE=gdm.service
export MOCK_LOG MOCK_ACTIVE

# mktree NAME MODES: a mocked board tree under $T/NAME; MODES is the mode
# count of the connected connector.
mktree() {
	r=$T/$1
	mkdir -p "$r/dev/dri" "$r/sys/class/drm/card0-HDMI-A-1" "$r/sys/class/drm/card0-DSI-1"
	: > "$r/dev/dri/card0"
	echo connected > "$r/sys/class/drm/card0-HDMI-A-1/status"
	echo disconnected > "$r/sys/class/drm/card0-DSI-1/status"
	: > "$r/sys/class/drm/card0-DSI-1/modes"
	: > "$r/sys/class/drm/card0-HDMI-A-1/modes"
	n=0
	while [ "$n" -lt "$2" ]; do
		echo "${n}00x60" >> "$r/sys/class/drm/card0-HDMI-A-1/modes"
		n=$((n + 1))
	done
}

fails=0
# run NAME ARGS...: run the script on tree NAME; output in $T/out, status in rc.
run() {
	r=$T/$1; shift
	PREFLIGHT_SYSFS=$r/sys PREFLIGHT_DEV=$r/dev PREFLIGHT_TMP=$T sh "$script" "$@" > "$T/out" 2>&1
	rc=$?
}
check() { # DESCRIPTION CONDITION...
	d=$1; shift
	if "$@"; then echo "ok   $d"; else echo "FAIL $d"; sed 's/^/     | /' "$T/out"; fails=$((fails + 1)); fi
}
has() { grep -qF -- "$1" "$T/out"; }
rcis() { [ "$rc" -eq "$1" ]; }
only_is_active() { ! grep -v '^is-active ' "$T/log"; }

mktree ok 2
mktree single 1
mktree nocard 2
rm "$T/nocard/dev/dri/card0"
guard=$here/display-guard.sh

run ok --harness "$T/harness-ok" --guard "$guard"
check "ok: exit 0" rcis 0
check "ok: verdict" has "preflight: VERDICT=ok"
check "ok: card" has "preflight: cards=card0"
check "ok: connected connector with modes" has "preflight: connector.card0-HDMI-A-1=connected modes=2"
check "ok: disconnected connector" has "preflight: connector.card0-DSI-1=disconnected modes=0"
check "ok: active unit" has "preflight: display_unit=gdm.service"
check "ok: harness" has "preflight: harness=ok"
check "ok: free space line" has "preflight: tmp_free_kb="
check "ok: systemctl only asked is-active" only_is_active

run nocard --harness "$T/harness-ok" --guard "$guard"
check "no card: exit 1" rcis 1
check "no card: reason" has "preflight: VERDICT=blocked reason=no-card"

run single --harness "$T/harness-ok" --guard "$guard"
check "single mode: still ok" rcis 0
check "single mode: reported" has "a5_second_mode.card0-HDMI-A-1=no"
check "single mode: verdict ok" has "preflight: VERDICT=ok"

run ok --harness "$T/harness-bad" --guard "$guard"
check "harness fails: exit 1" rcis 1
check "harness fails: reason" has "preflight: VERDICT=blocked reason=harness-start-failed"

run ok --harness "$T/harness-nomode" --guard "$guard"
check "harness lacks modeset: blocked" rcis 1
check "harness lacks modeset: reason" has "reason=harness-missing-scenarios-modeset,recovery"

run ok --guard "$guard"
check "no harness given: ok" rcis 0

run ok --bogus
check "usage error: exit 2" rcis 2

if [ "$fails" -ne 0 ]; then echo "$fails check(s) failed"; exit 1; fi
echo "all checks passed"
