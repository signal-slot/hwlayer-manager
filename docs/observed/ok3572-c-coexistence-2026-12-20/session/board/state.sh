W=$1
echo "=== date"; date -u; uptime
echo "=== weston processes"; ps -o pid,ppid,args | grep -E '[w]eston|[d]rm-lease|[d]rm-harness|[t]ee /var'
echo "=== connectors"; for c in /sys/class/drm/card0-*; do echo "$(basename $c) $(cat $c/status) $(cat $c/enabled) modes=$(wc -l < $c/modes)"; done
echo "=== debugfs state summary"; grep -E '^(crtc|plane)\[|^\s+(enable|active|mode|crtc|fb|allocated by|crtc-pos)=' /sys/kernel/debug/dri/0/state | grep -vE 'self_refresh|vrr' 
echo "=== clients"; cat /sys/kernel/debug/dri/0/clients
echo "=== holders"; sh $W/drm-holders.sh 2>&1
echo "=== /tmp"; ls -a /tmp
echo "=== dmesg lines"; dmesg | wc -l
