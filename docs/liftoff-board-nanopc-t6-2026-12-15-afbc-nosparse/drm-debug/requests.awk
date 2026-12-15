# requests.awk: one line per atomic request in dmesg-ring.txt (drm.debug 0x16 capture of
# docs/liftoff-board-nanopc-t6-2026-12-15-afbc-nosparse.md): the first line number of the request,
# each plane with the FB set on it (or off), and the outcome: checked (check passed), EINVAL
# (atomic driver check failed: -22) or COMMIT (a real commit by the kernel's fbdev client).
# Usage: awk -f requests.awk dmesg-ring.txt > requests.txt
/drm_atomic_state_init/ { if (n) print n ": " req " -> " res; req = ""; res = "?"; n = NR }
/set_fb_for_plane\] Set \[FB:/ {
	match($0, /FB:[0-9]+/); f = substr($0, RSTART + 3, RLENGTH - 3)
	match($0, /PLANE:[0-9]+/); p = substr($0, RSTART + 6, RLENGTH - 6); req = req " " p "=" f
}
/set_fb_for_plane\] Set \[NOFB\]/ { match($0, /PLANE:[0-9]+/); p = substr($0, RSTART + 6, RLENGTH - 6); req = req " " p "=off" }
/failed: -22/ { res = "EINVAL" }
/check_only\] checking/ { if (res == "?") res = "checked" }
/drm_atomic_commit\] committing/ { res = "COMMIT" }
/drm_client_dev_restore/ { req = req " [fbdev restore]" }
END { if (n) print n ": " req " -> " res }
