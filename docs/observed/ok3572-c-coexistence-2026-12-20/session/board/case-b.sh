W=$1; cd $W
export DLM_RUNTIME_PATH=$W/dlm
date -u; echo '--- start drm-lease-manager'
setsid ./drm-lease-manager --config $W/dlm.toml -v -u 1 /dev/dri/card0 > dlm-b.log 2>&1 < /dev/null &
sleep 2; ls dlm; cat /sys/kernel/debug/dri/0/clients
date -u; echo '--- HDMI-A-1 harness'
setsid ./drm-harness --source dlm --lease hdmi --seconds 480 two-planes > harness-b-hdmi.log 2>&1 < /dev/null &
sleep 3
date -u; echo '--- DSI-1 harness'
setsid ./drm-harness --source dlm --lease dsi --seconds 470 two-planes > harness-b-dsi.log 2>&1 < /dev/null &
sleep 3
date -u; echo '--- both'
cat /sys/kernel/debug/dri/0/clients
grep -E '^(crtc|plane)\[|^\s+(enable|active|crtc|fb|crtc-pos)=' /sys/kernel/debug/dri/0/state | grep -B1 -A2 'crtc=video\|^crtc'
grep -E 'lease route|^output|plan step|commit step|VERDICT|error' harness-b-hdmi.log harness-b-dsi.log
