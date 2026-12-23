#!/bin/sh
# Board-side helper for KVM stills of readiness-latch: runs the harness under
# display-guard, and when a given step label appears it stops the harness
# (SIGSTOP) so the screen keeps what the kernel shows, until the file go-<label>
# exists (or 1800 s pass), then SIGCONT. Usage: kvm-run.sh W NAME LABEL...
W=$1; N=$2; shift 2
cd "$W" || exit 2
OUT=$W/out/$N
./display-guard.sh run --drm-master "/tmp/$(basename "$W")-guard-$N.state" -- \
  ./drm-harness readiness-latch --fence-source panthor --hold-ms 3000 --latch-timeout-ms 1500 \
  > "$OUT.txt" 2>&1 &
gpid=$!
pid=
while [ -z "$pid" ]; do pid=$(pidof drm-harness); kill -0 $gpid 2>/dev/null || break; sleep 0.01; done
for L in "$@"; do
  while ! grep -q "label=$L " "$OUT.txt"; do kill -0 "$pid" 2>/dev/null || break 2; sleep 0.005; done
  kill -STOP "$pid"
  echo "kvm-stop label=$L uptime=$(cut -d' ' -f1 /proc/uptime)" >> "$OUT.kvm"
  i=0
  while [ ! -e "$W/go-$L" ] && [ $i -lt 9000 ]; do sleep 0.2; i=$((i+1)); done
  echo "kvm-cont label=$L uptime=$(cut -d' ' -f1 /proc/uptime) waited_ticks=$i" >> "$OUT.kvm"
  kill -CONT "$pid"
done
wait $gpid
echo "exit=$?" >> "$OUT.kvm"
