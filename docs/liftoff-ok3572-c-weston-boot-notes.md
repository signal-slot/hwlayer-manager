# OK3572-C: what is known about Weston at boot, and the read-only commands to record it (lead L-f)

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Host-written notes, 2026-12-15. No board was accessed for this page. It gathers facts from the OK3572-C pages and lists the read-only commands a later board session runs for lead L-f in `liftoff-harness-leads-status.md`. It is **portability evidence only, outside milestones M1-M3; no M1, M2 or M3 claim is made.**

Tags: **observed (ok3572-c, DATE)** = seen on the board that day, as the cited page records it; **read from source** = a file of this repository or the image's init script as quoted by a page; **inferred** = a conclusion, not seen; **not measured**. Figures are cited from the pages, not re-checked here.

## 1. The question

Lead L-f: Weston was not running at boot on 2026-12-13 and was running on 2026-12-14; why was never checked. The 2026-12-15 session found it running again.

## 2. What the earlier pages recorded

| # | Fact | Source | Tag |
| --- | --- | --- | --- |
| 1 | The factory image is Buildroot 2025.02.7 and has no systemd. Weston is started at boot by the SysV script `/etc/init.d/S49weston`; `start` runs weston in the background, piping it through `tee /var/log/weston.log`; `stop` is `killall weston`; `weston-keyboard` and `weston-desktop-shell` are its children | `board-regression-ok3572-c-2026-12-12.md` ("Display state before and after") | observed (ok3572-c, 2026-12-12) |
| 2 | On 2026-12-12 weston was running before the session (processes `/usr/bin/weston`, `tee /var/log/weston.log`, `weston-keyboard`, `weston-desktop-shell`); `S49weston stop` and `S49weston start` both exited 0; after the start weston was running. Restarting it rewrites `/var/log/weston.log` | same page, same section | observed (ok3572-c, 2026-12-12) |
| 3 | `/etc/init.d/S49weston` was present on 2026-12-13, yet no `weston`, `weston-keyboard` or `weston-desktop-shell` process ran (`ps`) | `liftoff-board-ok3572-c-2026-12-13.md` §3 | observed (ok3572-c, 2026-12-13) |
| 4 | On 2026-12-13 the display state was: CRTC 94 active 1920x1080 @ 60 Hz, CRTC 141 active 1024x600 @ 56.059 Hz, every plane attached to none (`FB_ID 0`, `CRTC_ID 0`); `DSI-1`, `HDMI-A-1`, `Writeback-1` connected. So the CRTCs were on with no weston, the "active CRTCs, no master" state | same page §3; `liftoff-board-ok3572-c-2026-12-14.md` §2 table | observed (ok3572-c, 2026-12-13) |
| 5 | Uptime at 11:14Z on 2026-12-13 was about 21 h 49 min, so the boot was after the 2026-12-12 sessions (05:09-05:16 UTC board time) and weston was not started in that boot | `liftoff-board-ok3572-c-2026-12-13.md` §3; `board-regression-ok3572-c-2026-12-12.md` (session times) | observed (ok3572-c, 2026-12-13) |
| 6 | On 2026-12-14 weston (`weston`, `weston-keyboard`, `weston-desktop-shell`) was running at 18:15:18Z with `DSI-1` and `HDMI-A-1` enabled; uptime at the start was 10758 s, i.e. a boot about 15:15Z that day, after the 2026-12-13 session (11:14-11:20Z) | `liftoff-board-ok3572-c-2026-12-14.md` §2, §3 and its session table | observed (ok3572-c, 2026-12-14) for the state and uptime; the boot time is **inferred** (18:14Z minus 10758 s) |
| 7 | On 2026-12-15 weston ran at 08:01:46Z, CRTCs 94 and 141 `enable=1 active=1`, uptime 1588.66 s at the start, i.e. a boot about 07:35Z. The 2026-12-14 uptime was 10758 s, so there was another boot between the two sessions | `liftoff-board-ok3572-c-2026-12-15.md` §1, §2, §3 | observed (ok3572-c, 2026-12-15) for the state and uptime; the boot time and "another boot" are **inferred** |
| 8 | The 2026-12-14 and 2026-12-15 sessions stopped weston with `scripts/display-guard.sh` (`detect` printed `init.d/S49weston`; `stop` printed `DISPLAY-GUARD stopped init.d/S49weston`; `restore` printed `DISPLAY-GUARD restored init.d/S49weston active`, weston running again with new process ids). The guard's SysV list is fixed to `S49weston` with process `weston` | `liftoff-board-ok3572-c-2026-12-14.md` §3; `liftoff-board-ok3572-c-2026-12-15.md` §3; `scripts/display-guard-README.md` ("Without systemd") | observed (ok3572-c, 2026-12-14 and 2026-12-15); the list is read from source |
| 9 | While weston ran, stopping it switched both CRTCs off (`Crtc atomic disable vp1`, `vop disable intf:800`, `Crtc atomic disable vp0`; debugfs `enable=0 active=0`); the restore switched them on again | 2026-12-14 page §2; 2026-12-15 page §2 | observed (ok3572-c, 2026-12-14 and 2026-12-15) |
| 10 | DRM master state was never read directly. "Weston holds master" is an inference from the master-only atomic ioctl (the runs had to stop weston); on 2026-12-13 "no master" is inferred from no compositor process | 2026-12-14 page §2 row 2; runbook §1 step 2 | inferred |
| 11 | The boot log (`dmesg`) lines about weston or DRM were not recorded for any boot's start; only line counts (1159 lines at the start of 2026-12-14 and 2026-12-15) and the session's own additions were kept. `/var/log/weston.log` was not read on any day | the three OK3572-C pages | observed (ok3572-c, 2026-12-13 to 2026-12-15) that it is absent from the pages |
| 12 | Which init-system entries beyond `S49weston` exist (`/etc/init.d` listing, runlevel links, `inittab`), whether the boot has a login or display dependency, and whether weston was started by hand in an earlier session were not recorded | the three pages and the runbook | **not measured** |
| 13 | The runbook tells the session to record weston's state, not rely on it, and to branch: CRTCs active and no master means no stop; weston running means stop with the guard and restore | `liftoff-board-ok3572-c-modeset-runbook.md` §1 steps 2-3 | read from source |

Pattern across boots (**inferred**, three boots, one board): weston not running on the first (2026-12-13), running on the next two (2026-12-14, 2026-12-15). Three samples cannot separate a deterministic cause from a race.

## 3. Hypotheses the session can tell apart

| Id | Hypothesis | What it predicts | Distinguishing reading (commands in §4) |
| --- | --- | --- | --- |
| H1 | Boot-time start race: `S49weston` runs, but weston fails or exits early on some boots (a dependency such as the DRM device, the GPU or panel driver, or `/run` not ready) | `S49weston` is enabled and ran; weston log shows an early error or exit; boot log shows weston or DRM errors; no weston process now | boot-log lines, `/var/log/weston.log` content, init log; compare the order of the DRM driver lines and weston start |
| H2 | Display-dependent start: weston refuses to start without a connected output (HDMI or DSI) at that moment (the 2026-12-12 first session saw `HDMI-A-1` `disconnected`) | on a boot with a sink absent or not yet detected, weston exits with a "no outputs" error; the CRTC state differs | connector `status` at boot (dmesg HDMI hotplug lines), weston log, current sink |
| H3 | Manual or session-dependent start: weston ran in an earlier session by hand (or a session stopped it and did not restore it) and the boot itself always starts it | weston start time is later than boot time plus the init stage; its parent is a shell, not init; on 2026-12-13 the previous session's restore was not the cause because the boot came after it (fact 5) | process start time against boot time, parent process (`ppid`) of weston, `tee` process |
| H4 | `S49weston` is not enabled or is renamed (the script is present, fact 3, but not executed at boot, e.g. a disabled `K`/name change) | no weston ever at boot, which contradicts 2026-12-14 and 2026-12-15 unless something started it later | script name and mode, init log, whether another script starts weston |
| H5 | Something else started weston on 2026-12-14 and 2026-12-15 (a later script, a user login, a watchdog, a network service) | weston start time long after boot and its parent not the `S49weston` chain | process tree, start time offset, init log order |
| H6 | The 2026-12-13 absence was caused by the earlier 2026-12-12 sessions' restore via the init script (for example a state file that blocks a start) | possible only if the state survives a reboot; the boot was after those sessions (fact 5) | a stale pid or lock file under `/var/run` or `/run`; not expected to survive (**inferred**: `/run` is memory-backed) |

No hypothesis can be separated with the existing data; every row of fact 11 and 12 is missing.

## 4. Read-only commands for a board session (no reboot, nothing started or stopped)

Run them over ssh at the very start, before the display guard stops anything, and save the output as `weston-boot-state.txt` in the session's artifact directory. They read `/proc`, `/sys`, `/etc`, `/var/log` and `dmesg`; none writes, starts, stops or reloads anything. A `|| echo` guard keeps one missing command from stopping the rest. Do not run them after `S49weston stop` or `restore`: a restart rewrites `/var/log/weston.log` and gives weston a new start time and new process ids (fact 2, fact 8).

```sh
# time, boot id and uptime (boot time = now - uptime)
date -u '+now: %Y-%m-%dT%H:%M:%SZ'
echo "uptime-s: $(cut -d' ' -f1 /proc/uptime)"
echo "boot_id: $(cat /proc/sys/kernel/random/boot_id)"
uname -srm
# init system and what starts weston
ls -l /sbin/init /etc/inittab 2>&1; ps -o pid,ppid,comm -p 1
command -v systemctl || echo "no systemctl"
ls -l /etc/init.d/ 2>&1
grep -n -i weston /etc/inittab /etc/init.d/* /etc/rc* /etc/profile* 2>/dev/null
sed -n '1,80p' /etc/init.d/S49weston
ls -l /etc/rc*.d /etc/runlevels 2>&1 | grep -i weston || echo "no weston rc link"
# enable state (SysV: the script is executable and named S*)
stat -c '%A %n' /etc/init.d/S49weston
# process: start time, parent, user, command, start time vs boot
ps -o pid,ppid,user,lstart,etime,args -e 2>/dev/null | grep -E 'weston|tee ' | grep -v grep || echo "(no weston/tee process)"
for p in $(pidof weston); do
  echo "weston pid $p: ppid=$(awk '{print $4}' /proc/$p/stat) starttime-ticks=$(awk '{print $22}' /proc/$p/stat) clk_tck=$(getconf CLK_TCK)"
  cat /proc/$p/cmdline | tr '\0' ' '; echo
done
# boot-log lines about weston and DRM (first part of the log, with timestamps)
dmesg | grep -i -E 'weston|drm|vop|rockchip-drm|hdmi|dsi|panel|mali|gpu|fbcon' | head -n 120
dmesg | grep -i -E 'weston' || echo "no weston line in dmesg"
# user-space logs: weston and init
ls -l /var/log/ 2>&1
sed -n '1,120p' /var/log/weston.log 2>&1
tail -n 60 /var/log/messages 2>&1
# DRM master and who has the DRM node open
ls -l /dev/dri/ 2>&1
for p in /proc/[0-9]*; do ls -l $p/fd 2>/dev/null | grep -q '/dev/dri/' && echo "dri-open: $(basename $p) $(cat $p/comm)"; done
command -v fuser >/dev/null && fuser -v /dev/dri/card0 2>&1
command -v lsof >/dev/null && lsof /dev/dri/card0 2>&1
cat /sys/kernel/debug/dri/0/clients 2>&1      # lists clients with a "master" column, if debugfs is mounted
# CRTC and connector state (the same debugfs read as the earlier pages)
cat /sys/kernel/debug/dri/0/state 2>&1 | grep -E 'crtc\[|enable=|active=' 
for c in /sys/class/drm/card*-*; do [ -e "$c/status" ] && echo "$(basename $c): $(cat $c/status) enabled=$(cat $c/enabled 2>/dev/null)"; done
```

Notes on the commands (**inferred** from general Linux behaviour; not run on this board): `/proc/sys/kernel/random/boot_id` changes on every boot, so two sessions with the same id are the same boot. The process start time is `starttime` ticks from `/proc/<pid>/stat` field 22 divided by `CLK_TCK`, counted from boot, so it can be compared with the uptime without a clock. `/sys/kernel/debug/dri/0/clients` shows a `master` column on mainline DRM; debugfs may be unreadable (the 2026-12-14 and 2026-12-15 pages did read the CRTC state from debugfs, so it is mounted: observed (ok3572-c, 2026-12-15)). If `ps` is the BusyBox one, `-o lstart` may be unsupported; the `/proc` lines then carry the same information.

## 5. How to read the result

1. Same `boot_id` as an earlier session, or a different one, tells whether the page's "another boot" is true (fact 7).
2. Weston's start offset (starttime ticks over `CLK_TCK`) close to the time of the `S49weston` position in the boot and `ppid` 1 or the init shell supports H1/H4 and rules out H3. A late start with a shell parent supports H3 or H5.
3. A weston log with an output or device error supports H1 or H2; an empty or fresh log (the file is rewritten on every restart) means a restart happened since boot, so H3 and H5 cannot be separated from the boot's own start.
4. With no weston running at the session start (the 2026-12-13 state), run the same commands: the log and dmesg then show whether weston started and exited (H1/H2) or never started (H4). Record this state; it is the L-f finding. Do not start weston to test: that is outside this read-only list.
5. The master column in `clients`, or `dri-open` lines naming `weston`, is the direct reading of DRM master; absence of both with active CRTCs is the 2026-12-13 state (fact 4, fact 10).

One boot per session gives one sample; the hypotheses need more boots. Rebooting the board is outside a session's authority here and is not asked for by these notes.

## 6. Limits

- Three boots of one board; facts 11 and 12 are not measured.
- The commands are listed, not run; their output format on this image is unknown.
- No board address, host name or farm identifier is in this page.
