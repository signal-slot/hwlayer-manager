#!/bin/sh
# Board-side helper for KVM stills of readiness-latch on v3d: runs the harness
# under display-guard; when a listed step label appears it stops the harness
# (SIGSTOP) so the screen keeps what the kernel shows, until the file go-<label>
# exists, then SIGCONT. A pause at a "-start" label (B held on an unsignalled
# v3d fence) ends by itself 12.5 s after the stop, before the v3d hold chain
# runs out (about 15 s); so does a pause at an "-a" label (frame A presented)
# that came after B's fenced commit. Any other pause ends after 120 s at the
# latest.
# Usage: kvm-run.sh W NAME LABEL...
W=$1; N=$2; shift 2
cd "$W" || exit 2
mkdir -p "$W/out/kvm"; OUT=$W/out/kvm/$N
./display-guard.sh run --drm-master "/tmp/$(basename "$W")-guard-$N.state" -- \
  ./drm-harness readiness-latch --device /dev/dri/card1 --fence-source v3d --hold-ms 5000 \
  --latch-timeout-ms 2500 --readiness-timeout-ms 1500,4000,7000 > "$OUT.txt" 2>&1 &
gpid=$!
pid=
while [ -z "$pid" ]; do pid=$(pidof drm-harness); kill -0 $gpid 2>/dev/null || break; sleep 0.01; done
for L in "$@"; do
  while ! grep -q "label=$L " "$OUT.txt"; do kill -0 "$pid" 2>/dev/null || break 2; sleep 0.005; done
  kill -STOP "$pid"
  echo "kvm-stop label=$L uptime=$(cut -d' ' -f1 /proc/uptime)" >> "$OUT.kvm"
  case $L in *-start) max=1250 ;; *) max=12000 ;; esac
  case $L in *-a)
    # paused at frame A: long only if the fenced commit of B is not issued yet
    if grep -q "commit step=${L%-a}-b " "$OUT.txt"; then max=1250; fi ;;
  esac
  echo "kvm-pause label=$L max_cs=$max" >> "$OUT.kvm"
  t0=$(cut -d' ' -f1 /proc/uptime | tr -d .)
  why=timeout
  while :; do
    [ -e "$W/go-$L" ] && { why=go; break; }
    now=$(cut -d' ' -f1 /proc/uptime | tr -d .)
    [ $((now - t0)) -ge $max ] && break
    sleep 0.1
  done
  echo "kvm-cont label=$L uptime=$(cut -d' ' -f1 /proc/uptime) by=$why" >> "$OUT.kvm"
  kill -CONT "$pid"
done
wait $gpid
echo "exit=$?" >> "$OUT.kvm"
rm -f "/tmp/$(basename "$W")-guard-$N.state"
chown -R 1000:1000 "$W/out"
