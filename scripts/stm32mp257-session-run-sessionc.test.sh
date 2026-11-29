#!/bin/sh
# Host-only test: every board command of the session C runbook (parts 1 and 2)
# is allowed by the refusal filter of stm32mp257-session-run.sh, and a few
# forbidden commands are refused. Uses the script's own --dry-run mode: no ssh,
# no board, no network.
# The runner's own steps (systemctl stop/start, rm -rf of its directory) are not
# runbook cases; they are not fed to the filter.
set -u
here=$(cd "$(dirname "$0")" && pwd)
run=$here/stm32mp257-session-run.sh
rb=$here/../docs/stm32mp257-session-c-runbook.md
tmp=$(mktemp -d) || exit 1
trap 'rm -rf "$tmp"' EXIT
fail=0

[ -f "$run" ] && [ -f "$rb" ] || { echo "FAIL: missing script or runbook"; exit 1; }

# Fenced sh blocks only.
awk '/^```sh$/{f=1;next} /^```/{f=0} f' "$rb" > "$tmp/sh.txt"
DIRX=/tmp/mp257-session-c
PCX="$DIRX/plane_commit --device /dev/dri/card0 --hold-ms 10000"
P='plane=34,format=XR24,src=1920x1080,dst=0,0,1920x1080'
O='plane=42,format=XR24,src=640x480,dst=640,300,640x480'
N='plane=42,format=NV12,src=640x480,dst=640,300,640x480'
S='plane=49,format=XR24,src=320x240,dst=800,420,320x240'
# Expand the runbook's shell variables.
expand() {
	sed -E -e 's/[$]([A-Z]+)/@\1@/g' |
		sed -e "s|@PC@|$PCX|g" -e "s|@DIR@|$DIRX|g" \
			-e "s|@P@|$P|g" -e "s|@O@|$O|g" -e "s|@N@|$N|g" -e "s|@S@|$S|g" -e 's|@Q@|,pattern=quadrants|g'
}

: > "$tmp/cmds.txt"
# ssh $BOARD "CMD" lines that run twoplane, plane_commit or props.
grep -E 'ssh \$BOARD "[^"]*(twoplane|plane_commit|props)' "$tmp/sh.txt" |
	grep -v -e 'chmod' -e '\$2' |
	sed -e 's/^[^"]*"\([^"]*\)".*$/\1/' | expand >> "$tmp/cmds.txt"
# run_case NAME "ARGS" lines: ssh "$PC ARGS".
grep -E '^run_case [a-zA-Z0-9-]+ +"' "$tmp/sh.txt" |
	sed -e 's/^run_case [^ ]* *"//' -e 's/"[^"]*$//' -e 's|^|$PC |' | expand >> "$tmp/cmds.txt"
# Part 1 table rows: | Q1x | `twoplane /dev/dri/card0 ...` | ...
grep -E '^\| Q1[ab] \| `twoplane ' "$rb" |
	sed -e 's/^[^`]*`//' -e 's/`.*$//' -e 's|^|$DIR/|' | expand >> "$tmp/cmds.txt"
# Read-only LTDC counter check.
grep -E "ssh \\\$BOARD 'grep -E \"transfer_error" "$tmp/sh.txt" |
	sed -e "s/^[^']*'//" -e "s/'[^']*\$//" >> "$tmp/cmds.txt"

n=$(wc -l < "$tmp/cmds.txt")
if [ "$n" -lt 14 ]; then echo "FAIL: only $n commands extracted"; exit 1; fi
for k in 'twoplane /dev/dri/card0 --frames 600 --swap-z' \
	'twoplane /dev/dri/card0 --frames 600 --plane-alpha 32768' \
	'props /dev/dri/card0' 'format=NV12' 'src=960x540' 'rotation=reflect-x' \
	'plane=49' 'transfer_error'; do
	grep -qF -- "$k" "$tmp/cmds.txt" || { echo "FAIL: not extracted: $k"; fail=1; }
done
if grep -q 'rotation=\(90\|270\)' "$tmp/cmds.txt"; then
	echo "FAIL: rotation 90/270 in a runbook command"; fail=1
fi
if grep -n -e '[$][A-Za-z]' -e '@[A-Z]*@' "$tmp/cmds.txt"; then
	echo "FAIL: unexpanded variable in extracted commands"; fail=1
fi

while IFS= read -r c; do
	if ! sh "$run" --dry-run --out "$tmp/out" --cmd "$c" > "$tmp/o.txt" 2>&1; then
		echo "FAIL (refused): $c"; fail=1
	fi
done < "$tmp/cmds.txt"
echo "checked $n runbook commands"

refused() {
	if sh "$run" --dry-run --out "$tmp/out" --cmd "$1" > "$tmp/o.txt" 2>&1; then
		echo "FAIL (allowed, must be refused): $1"; fail=1
	elif ! grep -q 'refused command' "$tmp/o.txt"; then
		echo "FAIL (wrong error for): $1"; fail=1
	fi
}
refused 'reboot'
refused 'modprobe somemodule'
refused 'echo 0 > /dev/mmcblk0boot0'
refused 'fw_setenv bootcmd x'

if [ "$fail" = 0 ]; then echo PASS; else exit 1; fi
