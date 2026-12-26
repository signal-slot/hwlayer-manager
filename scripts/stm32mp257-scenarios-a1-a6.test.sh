#!/bin/bash
# Offline test of scripts/stm32mp257-scenarios-a1-a6/: syntax, one picture hook
# per scenario, the A5 dmesg reads, the recovery note, no address or tty path,
# and every step line accepted by the session runner's device rules (dry run).
# No board, no ssh. Run: bash scripts/stm32mp257-scenarios-a1-a6.test.sh
here=$(cd "$(dirname "$0")" && pwd)
d=$here/stm32mp257-scenarios-a1-a6
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

for f in "$d"/*.sh; do
	bash -n "$f" && ok "bash -n $(basename "$f")" || bad "bash -n $(basename "$f")"
done

names=(a1-startup a2-steady-state a3-stop-restart a4-lease-loss a5-modeset a6-display-recovery)
for i in 1 2 3 4 5 6; do
	r=A$i
	f=$d/${names[$((i - 1))]}.steps
	[ -f "$f" ] || { bad "$r: step file missing"; continue; }
	grep -q "^# PICTURE-HOOK ROW=$r PHASE=[a-z-]* AT=[0-9]" "$f" && ok "$r has a picture hook" || bad "$r has no picture hook"
	grep -q -- "--rows $r " "$f" && ok "$r runs its row" || bad "$r does not run --rows $r"
	grep -q -- '--hook "logger -t bscen-hook"' "$f" && ok "$r marks holds" || bad "$r has no --hook"
	out=$(bash "$d/run-scenario.sh" --dry-run "$r" --out OUTDIR 2>&1) || bad "$r dry run failed"
	case $out in *"picture-still.sh at:"*) ok "$r dry run lists the hook" ;; *) bad "$r dry run lacks the hook" ;; esac
	# the session runner refuses commands that break its device rules
	out=$(bash "$here/stm32mp257-session-run.sh" --dry-run --out OUTDIR --cmds "$f" 2>&1) && ok "$r accepted by the session runner" || bad "$r refused: $out"
done

a5=$(bash "$d/run-scenario.sh" --dry-run A5 --out OUTDIR 2>&1)
case $a5 in *"dmesg-a5.sh before"*"dmesg-a5.sh after"*) ok "A5 dmesg before and after" ;; *) bad "A5 dmesg reads missing" ;; esac
a1=$(bash "$d/run-scenario.sh" --dry-run A1 --out OUTDIR 2>&1)
case $a1 in *dmesg-a5*) bad "A1 must not read the A5 dmesg" ;; *) ok "dmesg reads only around A5" ;; esac
grep -q 'dmesg-a5-\$when.txt' "$d/dmesg-a5.sh" && grep -q 'before|after' "$d/dmesg-a5.sh" && ok "dmesg-a5.sh writes before and after files" || bad "dmesg-a5.sh files"

grep -q 'camera-check.py' "$d/picture-still.sh" && grep -q 'strip-photo-meta.py' "$d/picture-still.sh" && ok "hook runs camera-check and strip-photo-meta" || bad "hook tools"
grep -qi 'weston does not' "$d/README.md" && grep -q 'restart' "$d/README.md" && ok "recovery note" || bad "recovery note missing"

# board data only from the environment: no IP, tty path or login@host
oct='[0-9]{1,3}'; dv='/de''v/tty'
if grep -rEn "$oct\.$oct\.$oct\.$oct|$dv|tty(USB|ACM|S)[0-9]|[A-Za-z0-9._-]+@[A-Za-z0-9._-]+" "$d"; then
	bad "an address, tty path or login appears in the command files"
else
	ok "no IP, tty path or login@host in the command files"
fi

[ "$fail" = 0 ] && echo "PASS" || { echo "FAILED"; exit 1; }
