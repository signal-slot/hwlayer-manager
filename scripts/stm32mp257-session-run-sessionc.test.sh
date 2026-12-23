#!/usr/bin/env bash
# Offline test: the board command lines of the STM32MP257 session C runbook
# (3ec4792b:docs/stm32mp257-session-c-runbook.md, parts 1 and 2) pass the refusal
# filter of stm32mp257-session-run.sh, and a forbidden line is refused.
# Uses --dry-run only: no ssh, no board, no BOARD_SSH. The runner runs each
# command from the board's session directory, so the runbook's $DIR/ prefix
# becomes ./ here. Specs are the runbook's P, O, N, S, expanded.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
s=$here/stm32mp257-session-run.sh
t=$(mktemp -d "${TMPDIR:-/tmp}/stm32-sessionc-test.XXXXXX")
trap 'rm -rf "$t"' EXIT
fail() { echo "FAIL: $*" >&2; exit 1; }
bash -n "$s"; bash -n "$0"

P=plane=34,format=XR24,src=1920x1080,dst=0,0,1920x1080
O=plane=42,format=XR24,src=640x480,dst=640,300,640x480
N=plane=42,format=NV12,src=640x480,dst=640,300,640x480
S=plane=49,format=XR24,src=320x240,dst=800,420,320x240
Q=,pattern=quadrants
PC="./plane_commit --device /dev/dri/card0 --hold-ms 10000"

cmds=(
	# section 3 (Part 1, Q1): twoplane runs Q1a and Q1b
	'./twoplane /dev/dri/card0 --frames 600 --swap-z'
	'./twoplane /dev/dri/card0 --frames 600 --plane-alpha 32768'
	# section 3: the longer-lease variant
	'./twoplane /dev/dri/card0 --frames 1200 --swap-z'
	# section 4 (Part 2, Q6): the run_case cases
	"$PC --layer $P,rotation=180 --layer $O"
	"$PC --layer $P,rotation=reflect-x --layer $O"
	"$PC --layer $P --layer $O,rotation=reflect-x"
	"$PC --layer $P --layer $O,rotation=reflect-y"
	"$PC --layer $P --layer $O --layer $S,rotation=reflect-x"
	"$PC --layer $P --layer $O --layer $S,rotation=reflect-y"
	# section 4: NV12 on plane 42 at 1:1
	"$PC --layer $P --layer $N"
	# section 4: plane 34 scaling (2x, optional second factor, plane 42 reference)
	"$PC --layer plane=34,format=XR24,src=960x540,dst=0,0,1920x1080"
	"$PC --layer plane=34,format=XR24,src=1280x720,dst=0,0,1920x1080"
	"$PC --layer $P --layer plane=42,format=XR24,src=320x240,dst=640,300,640x480"
	# section 4: the TEST_ONLY pass
	"./plane_commit --device /dev/dri/card0 --test-only-only --layer $P --layer $O"
	"./plane_commit --device /dev/dri/card0 --test-only-only --layer $P --layer $N"
	# section 4: counters read after each case
	'grep -E "transfer_error|fifo_underrun" /sys/kernel/debug/dri/0/state; dmesg | tail -5'
	# section 4.1 (quadrant cases)
	"$PC --layer $P$Q --layer $O$Q,rotation=reflect-y"
	"$PC --layer $P$Q --layer $O$Q,rotation=reflect-x"
	"$PC --layer $P$Q --layer $O$Q,rotation=reflect-x+reflect-y"
	"$PC --layer $P$Q,rotation=180"
)

# Known gaps: 1-based indexes of runbook commands the runner refuses
# (none found when written).
known_gap=()

n=0
for c in "${cmds[@]}"; do
	n=$((n + 1))
	if out=$(bash "$s" --dry-run --out "$t/o" --cmd "$c" 2>&1); then
		case $out in *"$c"*) ;; *) fail "command $n accepted but not in the plan: $c" ;; esac
	else
		case " ${known_gap[*]:-} " in
		*" $n "*) echo "known gap $n: refused: $c" ;;
		*) fail "runbook command $n refused: $c ($out)" ;;
		esac
	fi
done

# all at once, through a --cmds file
printf '%s\n' "${cmds[@]}" > "$t/all.txt"
bash "$s" --dry-run --out "$t/o" --cmds "$t/all.txt" > /dev/null || fail "--cmds file refused"

# the refusal filter still works on this command shape
for bad in \
	"$PC --layer $P; systemctl stop weston-graphical-session" \
	'systemctl stop seatd-weston' \
	'reboot' \
	'modprobe somemodule' \
	'echo 0 > /dev/mmcblk0boot0' \
	'fw_setenv bootcmd x' \
	"$PC --layer $P && reboot"; do
	if bash "$s" --dry-run --out "$t/o" --cmd "$bad" > /dev/null 2>&1; then
		fail "forbidden line accepted: $bad"
	fi
done
[ ! -e "$t/o" ] || fail "dry-run wrote output"
echo "stm32mp257-session-run-sessionc.test.sh: PASS (${#cmds[@]} commands accepted, ${#known_gap[@]} known gaps)"
