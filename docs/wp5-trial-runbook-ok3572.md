# WP5 compositor trial on the OK3572-C (RK3572, VOP2): board-session runbook

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This is a **step list for a later board session**. Written 2026-12-20 on the host. **Nothing in it was run for this page**, no board was accessed, and it claims no result and no M1, M2 or M3 milestone. It is §5.B of [`wp5-compositor-trial-plan.md`](wp5-compositor-trial-plan.md) rewritten for this board, with §5.D (how Weston's assignment is read), §6 (evidence), §7 (board-sharing rules) and §8 (stop conditions) applied. It is modelled on the [NanoPC-T6 runbook](wp5-trial-runbook-nanopc-t6.md) and the [i.MX95 runbook](wp5-trial-runbook-imx95.md); the tools are those of [`wp5-trial-tools.md`](wp5-trial-tools.md).

Tags: **observed YYYY-MM-DD** (copied from a dated record, source doc named), **read from source** (a repository file or a Weston source line, named), **inferred**, **proposal**, **not measured**. Statements about board state are copies from the cited doc and its date; they are not re-checked here and may be stale. Differences between Weston and `advise` are expected and are reported, not graded (plan §1).

`<board>` is the only host placeholder: the ssh destination the farm lease gives for the run. No address, host name, user, serial path or credential goes into any file, log or commit.

**The main differences from the other two runbooks.** There is **no systemd** on this image, so there is no `systemctl`, no unit text, no `is-enabled` and no `scripts/weston-units-snapshot.sh` (that helper reads systemd units). Weston is the image's display owner and is **running as found**, started at boot by the SysV script `/etc/init.d/S49weston` (observed 2026-12-19, [scout record](wp5-compositor-scout-ok3572-2026-12-19.md)). As on the i.MX95, Weston is therefore not started for the run: it is already running, its assignment is read, it is stopped for the shortest time the `TEST_ONLY` check needs, and then started again. "As found" means **running**. Unlike a unit start, the restart gives Weston new process ids and rewrites `/var/log/weston.log` (observed 2026-12-12, [`board-regression-ok3572-c-2026-12-12.md`](board-regression-ok3572-c-2026-12-12.md)), so the restore check compares process names, parents and command lines, not pids. The board also has **two active outputs** (HDMI and a 1024x600 panel); every scene says which output it targets.

## 0. What is known, and what is not

| Fact | Tag | Source |
|---|---|---|
| Buildroot 2025.02.7, Forlinx OK3572-Linux build 2026-06-03; no systemd (`systemctl` absent, no `/etc/systemd/system`) | observed 2026-12-19 | [scout record](wp5-compositor-scout-ok3572-2026-12-19.md) |
| `weston --version` prints `weston 14.0.2` (`/usr/bin/weston`, libweston-14), drm-backend, `/etc/xdg/weston/weston.ini` with `panel-position=none` and `idle-time=0` | observed 2026-12-19 | scout record |
| `/etc/init.d/S49weston` starts `/usr/bin/weston 2>&1 \| tee /var/log/weston.log &` and stops with `killall weston`; `restart` waits with `pgrep -x weston` until the process is gone; it sources `/etc/profile` and creates `$XDG_RUNTIME_DIR` mode 0700. No seatd script. `S99chromium-wayland.sh` only creates dummy video nodes | observed 2026-12-19 | raw scout output |
| Process tree at start and end of that look: `weston` (parent init) with children `weston-keyboard` and `weston-desktop-shell`, plus a `tee` writing `/var/log/weston.log`, all run as root | observed 2026-12-19 | scout record |
| `/dev/dri/card0` is held open by `weston`; `renderD128` is world-accessible | observed 2026-12-19 | scout record |
| debugfs `/sys/kernel/debug/dri/0/state` is readable as root; `summary`, `framebuffer`, `clients` too | observed 2026-12-19 | scout record |
| Two CRTCs (`video_port0` with `HDMI-A-1` 1920x1080@60, `video_port1` with a 1024x600 output, `DSI-1` by name); eight planes: `Esmart0-win0` on `video_port0`, `Esmart1-win0` on `video_port1`, the others (`Cluster0-win0`, `Cluster1-win0`, `Msmart0-win0`, `Msmart1-win0`, `Cursor0`, `Cursor1`) unused while the desktop shell shows | observed 2026-12-19 | scout record |
| Installed clients: `weston-terminal`, `weston-calibrator`, `weston-touch-calibrator`, `weston-screenshooter`, `weston-debug`, `wayland-info`, `glmark2-es2-wayland`, `glmark2-es2-drm`, `modetest`, `drmdevice`. No `weston-simple-*` client was listed | observed 2026-12-19 | scout record |
| `scripts/display-guard.sh` stopped and restored `init.d/S49weston` on past sessions (`restored ... active`, new pids); stopping weston switched both CRTCs off and the restore switched them on again | observed 2026-12-14 and 2026-12-15 | [`liftoff-ok3572-c-weston-boot-notes.md`](liftoff-ok3572-c-weston-boot-notes.md) facts 8 and 9 |
| Weston was **not** running at boot on 2026-12-13 with the script present; it ran on 2026-12-14, 2026-12-15 and 2026-12-19. Cause not found, so "running as found" is not a promise | observed 2026-12-13 to 2026-12-19 | boot notes, facts 3 to 7 |
| Whether Weston prints any `drm-backend` debug output (its options are none; `WESTON_DEBUG` and the content of `/etc/profile` and `/etc/profile.d/weston.sh` were not read) | not measured | step 2.5 |
| Whether `/var/log/weston.log` holds anything useful (it was not read on any day) | not measured | step 2.5 |
| Whether the kernel's plane list equals the recorded RK3572 capability data | not measured | step 2.8; the data is the item `ok3572-scenes`, [`ok3572-c-rk3572.xcheck`](../tools/liftoff-crosscheck/frames/board/ok3572-c-rk3572.xcheck) and the xcheck beside the scenes |
| Which scene a client shows on which output; buffer modifiers of the clients' buffers | not measured | steps 5 and 6 |

The scenes are the files `crates/composition-fake/tests/data/trial-scenes/rk3572-ok3572c-*.scene` (item `ok3572-scenes`, `docs/wp5-trial-scenes-ok3572.md` (written by that item; not linked here because it may not exist yet)), with the capability xcheck committed next to them. This runbook names them only by that glob. If the glob matches nothing on the commit under test, the session does not start: the scenes are a precondition (section 10).

## 1. Rules for the session

Copied from plan §7 and applied to this board.

- Board: the `ok3572-c` resource only, for as short a time as the steps need. The console and power resources are for **recovery only** (section 12); a KVM or camera is used only if a picture of a scene is wanted and no other plan uses the board.
- Short lease: prepare the scene files, the host tools and the `TEST_ONLY` binaries first (section 8). If the board is busy, report "not run"; do not interrupt another plan.
- Files on the board only under `/tmp`; remove them at the end (step 9.5).
- No image change: no package installed, no init script, `weston.ini`, `/etc/profile*` or boot-chain edit, no rename of an `S`/`K` script, no reboot unless the run broke the board and the lease rules allow it.
- Weston is stopped and started **only through its existing script** (`/etc/init.d/S49weston stop|start`, or `scripts/display-guard.sh` which calls it). No extra options (`--debug`, `-l`, `-f`) and no environment variable is given to a Weston start: that needs a changed script, which is forbidden.
- The login comes from the lease. Pass every file fetched from the board through `scripts/redact-board-log.sh` before it is kept, and the logs through the pass of section 11.
- The Verdin AM62P and the STM32MP257F-DK are not used.

## 2. Read-only look (nothing started, nothing stopped)

Run each command on the board over ssh to `<board>`; keep the output as `look-*.txt` in the host's artifact directory. Do this before anything else touches Weston: a restart rewrites `/var/log/weston.log` and gives Weston a new start time (boot notes, fact 2, fact 8).

1. Identity: `uname -r`, `cat /etc/os-release`, `id -u` (must be 0 for debugfs), `cut -d' ' -f1 /proc/uptime`.
2. Weston version: `command -v weston`, `weston --version`. Record the string (observed 2026-12-19: `weston 14.0.2`). It fixes which `state-propose.c` is relevant; compare it with the version the source read used for this board. If they differ, continue the observation only and do not draw conclusions about `state-propose.c` (plan §8).
3. Init system, read only: `ls -l /etc/init.d/`, `sed -n '1,80p' /etc/init.d/S49weston`, `command -v systemctl || echo "no systemctl"`, `ls -l /sbin/init /etc/inittab`. Compare the script with the 2026-12-19 text; a difference is recorded and the restore of section 9 is built from the script as found now.
4. Who holds the display: `fuser -v /dev/dri/* 2>&1` or `ls -l /proc/[0-9]*/fd 2>/dev/null | grep /dev/dri`, and `ps -o pid,ppid,user,args` for `weston`, `tee`, `weston-keyboard`, `weston-desktop-shell`. Expected: `weston` holds `/dev/dri/card0` (observed 2026-12-19). If Weston is **not** running, the board is not as found (section 10); do not start it by hand.
5. Weston's output: `ls -l /var/log/weston.log` and `tail -n 40 /var/log/weston.log` (not measured on any earlier day); `cat /etc/xdg/weston/weston.ini`; `cat /etc/profile.d/weston.sh 2>&1`; `tr '\0' ' ' < /proc/<weston pid>/cmdline` and the `WESTON*` entries of `/proc/<weston pid>/environ` (names and values of `WESTON_*` only; do not keep the rest). This settles whether the running Weston already prints `drm-backend` debug lines (they would show in `/var/log/weston.log` through the `tee`) and whether the flight recorder is the only source (read from source, [`weston-plane-debug-source.md`](weston-plane-debug-source.md) §2.2: a stock Weston keeps `drm-backend` lines in an in-memory flight recorder and dumps it to `stderr` on its debug key). Weston prints no debug-scope output unless it was started with `--debug` or `WESTON_DEBUG` (scout note, not checked). `weston-debug` is installed, but the debug protocol is only on if the running Weston was started with `--debug`; **not measured**. Whether a keyboard exists to send the flight-recorder key is **not measured**.
6. Clients, installed only: `command -v weston-terminal glmark2-es2-wayland glmark2-es2-drm wayland-info weston-simple-shm weston-simple-egl weston-simple-dmabuf-egl weston-simple-dmabuf-feedback`. Only an installed client can be a scene (plan §5.B.3). Nothing is installed to fill a gap; a scene whose client is missing is dropped and recorded as such. `weston-screenshooter` is not run by this runbook: whether it works with this Weston's configuration is not measured, and a screenshot is not a plane list.
7. KMS: `ls /sys/class/drm`, and per connector the `status` and `modes` files. The scout saw `HDMI-A-1` and a 1024x600 output (`DSI-1`); record which connector is on which CRTC from the state file of step 8, because each scene is tied to one output.
8. debugfs: `ls /sys/kernel/debug/dri/`, then `cat /sys/kernel/debug/dri/0/state > /tmp/state-idle.txt` once, and copy it off. (The scout read `dri/0`; a second directory `dri/128` also exists, the render node; take the directory whose `name` file names the VOP2 device.) This is the plane list: ids, types, `possible_crtcs`, current assignment. **Cross-check it against the capability data the scenes' xcheck was made from.** A mismatch is a stop condition (section 10): `advise` on wrong data proves nothing. Also keep `cat /sys/kernel/debug/dri/0/summary` (read only).
9. Debug mask, read only: `cat /sys/module/drm/parameters/debug` (observed 2026-12-19: `0`) and `cat /proc/sys/kernel/printk`. Nothing is written.

## 3. Before snapshot

Take it before Weston is touched, as one directory on the host (`before/`), every file redacted. `scripts/weston-units-snapshot.sh` is **not usable** here (systemd only), so the snapshot is these files, made with plain `sh` on the board:

- `ps -o ppid,user,args` for `weston`, `weston-keyboard`, `weston-desktop-shell`, `tee`, **sorted with the pid column left out** (the process shape, not pids), plus the count of each name;
- the holders of `/dev/dri/*` (names only);
- `ls -l /etc/init.d/` (names, modes, sizes) and `cksum /etc/init.d/S49weston /etc/init.d/S99chromium-wayland.sh /etc/xdg/weston/weston.ini /etc/profile /etc/profile.d/weston.sh`, so the script and the configuration are known to be unchanged;
- `cat /proc/<weston pid>/cmdline` (as text) and the `WESTON*` environment names, and the `ls` of `$XDG_RUNTIME_DIR` (socket names only, as read from step 2.5);
- `dmesg | wc -l` and `tail -n 20` of `dmesg` (the OK3572-C records compared line counts before and after, observed 2026-12-14 and 2026-12-15, [`liftoff-board-ok3572-c-2026-12-14.md`](liftoff-board-ok3572-c-2026-12-14.md));
- `ls -A /tmp | wc -l` and the names (so step 9 removes only what the session added);
- the debugfs `state` of step 2.8 (the "as found" picture: `Esmart0-win0` and `Esmart1-win0` each with the desktop buffer, observed 2026-12-19);
- `cat /sys/module/drm/parameters/debug`.

Also copy `/var/log/weston.log` into `/tmp/weston-log-before.txt` and off the board (redacted): the restart will overwrite the original, and the file cannot be restored byte for byte; the record says so.

This is the **reference for the restore check**. Weston is "as found" when the process shape, the init files, the holder of `/dev/dri/card0`, the debugfs picture and the connector state equal the before snapshot, with different pids by design.

## 4. Weston: confirm it is running, do not start it

The trial reads Weston's own assignment, so Weston must run through the whole scene part. It was running on 2026-12-19; it was not on 2026-12-13 (section 0).

1. If step 2.4 found `weston` running with its two children, nothing is started. Continue at section 5.
2. If Weston is **not** running and nobody else holds the board, the board is not as found. Record it with the output of step 2.4, and do not start Weston to "improve" the state without noting that section 9 then restores to the state the farm expects (running) and not to the state found. The one start the runbook allows is `/etc/init.d/S49weston start` (or `scripts/display-guard.sh restore` of a recorded state). If someone else's run holds the board, stop the trial (section 10).
3. Weston is not running within 15 seconds of such a start: go to section 9 and report. Do not retry blindly.
4. Two outputs are active. Record which connector and CRTC the scene's client lands on; the scene file's `output <id>` (a CRTC id from the idle state file) says which output `advise` is asked about. The 1024x600 output is a second subject of the same Weston, not a second scene.

## 5. Driving the scenes (installed clients only)

For each `rk3572-ok3572c-*.scene` file (the plan's scene letters are mapped in `docs/wp5-trial-scenes-ok3572.md` (written by that item; not linked here because it may not exist yet)):

1. Environment of the client: the runtime directory and the Wayland socket of the running Weston, from `/proc/<weston pid>/environ` and a listing of `$XDG_RUNTIME_DIR` (usually `wayland-0` or `wayland-1`; **not measured**). Weston runs as root here (observed 2026-12-19), so a client that is to reach its socket runs as root with the same `XDG_RUNTIME_DIR` and `WAYLAND_DISPLAY`. Start it from a shell on the board in the background, output to `/tmp`, process ids saved in `/tmp/scene-pids.txt`.
2. Start the clients of the scene with the flags the scene file names. Candidates on this image: `glmark2-es2-wayland` (an EGL client; the buffer format and modifier it gets from Mesa are **not measured**), `weston-terminal` (a shm client; forks a shell on a pty, read from source in [`wp5-trial-scenes-source.md`](wp5-trial-scenes-source.md) §2.5, and nothing is typed into it), and the desktop shell itself (the baseline scene, no client). `weston-simple-*` clients were not listed on 2026-12-19; a scene that needs one is dropped unless the step-2.6 look finds it.
3. **Check the buffers against the scene file** before dumping. The scene's size and format must match what the client really allocated (plan §5.A.4); the state dump has `fb` size and format per plane, and the debug output prints the buffer details per view when it is readable. If they differ, the scene is dropped, not corrected by guessing. Record it as dropped.
4. Wait until the scene is stable: a few seconds with no change of the plane list. Then section 6.

Between scenes stop the previous scene's clients (`kill` the recorded ids only) before the next. Do not stop Weston between scenes.

## 6. Dumping the state twice, and reading Weston's assignment

For each scene, with Weston running:

1. Dump `/sys/kernel/debug/dri/0/state` twice, a few seconds apart, to `/tmp/state-<scene>-1.txt` and `/tmp/state-<scene>-2.txt` on the board; copy both off, redacted.
2. On the host: `python3 -I scripts/drm-state-assign.py --diff A B` ([README](../scripts/drm-state-assign-README.md)). It prints `AGREE: ...` and exits 0, or `DISAGREE: ...` with one line per difference and exits 1; exit 2 is an input error. **Keep the scene only if the two dumps agree.** On `DISAGREE`, wait and take a new pair once; if it disagrees again, report the scene as unstable and drop it.
3. `python3 -I scripts/drm-state-assign.py DUMP` prints the plane table for the scene's output. Fill the scene's `compositor=plane:<id>|renderer` fields with `python3 -I scripts/trial-scene-annotate.py SCENE DUMP_A DUMP_B [--crtc N]` ([README](../scripts/trial-scene-annotate-README.md)); give `--crtc` explicitly because two CRTCs are active. Exit 0 annotated, 1 the dumps disagree, 2 input error, 3 an ambiguous match (the layer lines are left unannotated; type those by hand from the table and say so).
4. Views map to planes by buffer size, format and destination rectangle. Shell surfaces (the desktop background, cursor) are planes too and have no layer in the scene file; they are named in the record, not hidden. A plane that the state file shows active but that no client of the scene explains is listed as "shell or unknown". The panel output mirrors the desktop in the 2026-12-19 state (same `fb` on `Esmart1-win0`); say what each scene shows there.
5. **Weston's own debug output** is the second source and is only usable if step 2.5 found it reachable: the text of `/var/log/weston.log` when the running Weston already prints drm-backend lines, or the flight-recorder dump the same way. The line that names the final plane per view is `[repaint] view %p on <primary|overlay|cursor> plane %lu` or `[repaint] view %p using renderer composition` (read from source at upstream 12.0.5, `weston-plane-debug-source.md` §4; this board runs 14.0.2, so the strings may differ). Parse it on the host: `python3 -I scripts/weston-debug-planes-parse.py [--json] [--last] FILE` ([README](../scripts/weston-debug-planes-parse-README.md)); `--last` keeps the last complete repaint per output, which is the assignment in force after a scene. Exit 0 if at least one drm-backend line was recognised, 1 if none, 2 if the file is unreadable. A nonzero `unparsed_tag_lines` count is the signal that the build differs from 12.0.5: re-read `state-propose.c` of 14.0.2 and record the finding; do not mis-read the table. If the log cannot be had without a changed script, write **"blocked by image"** for this source. That is not a failure of the trial (plan §5.D); the dumps still give Weston's assignment.
6. The per-scene buffer modifier (linear or AFBC) decides Cluster against Esmart placement; whether the clients' buffers carry one is **not measured**. If the debug text is readable, its `view ... format:` and `no free ... planes matching format ... modifier` lines settle it per scene; otherwise it stays not measured and the record says so.
7. A scene file annotated from two agreeing dumps is the compositor column of the plan's §4 table. Write which source filled it.

If a picture of the display is wanted, take it with the KVM resource only while this is the only plan using the board (plan §7); otherwise write "not captured".

## 7. Stopping Weston

Stop Weston once, after every scene has both dumps (and the log, if read) and the scene clients are stopped. This starts the "shortest time" clock. Do **not** stop it before the section 8 binaries and frame files are on the board and have been checked to run (`/tmp/<binary> --help` or the harness's own dry-run option, read-only).

1. Stop the scene clients (recorded process ids).
2. Stop through the guard, which records what it stopped: `sh /tmp/display-guard.sh stop /tmp/guard-state.txt` (usage in [`display-guard-README.md`](../scripts/display-guard-README.md); `detect` first, which must print `init.d/S49weston`, observed 2026-12-14 and 2026-12-15). Without the guard the same is `/etc/init.d/S49weston stop`, which is `killall weston` and prints no confirmation; check the next step. The guard waits for the process to end and prints `DISPLAY-GUARD stopped init.d/S49weston` (observed 2026-12-14 and 2026-12-15), or `stop-failed`.
3. Confirm: `pgrep -x weston` prints nothing, `fuser -v /dev/dri/*` shows no holder, `ps` shows no `weston-keyboard` or `weston-desktop-shell`. A leftover `tee` is noted. Stopping switched both CRTCs off on past sessions (observed 2026-12-14 and 2026-12-15), so the debugfs `state` taken now should show `enable=0 active=0`; take it and record it. If Weston does not go within 15 seconds, section 10.
4. Capture the kernel log since the start: `dmesg | tail -n +<before-count>`, redacted. A DRM error, a hang or a watchdog line is a stop condition (section 10).
5. Nothing is started that opens a Wayland socket while Weston is stopped. (Whether anything on this image restarts Weston by itself is **not measured**; there is no socket activation without systemd, and the 2026-12-13 absence shows nothing restarts it reliably.)

Do **not** leave Weston stopped while the kernel column is prepared; prepare everything first so that section 8 starts at once and section 9 follows at once.

## 8. The TEST_ONLY check of the advice

The kernel column of the plan's §4 table needs an atomic `TEST_ONLY` commit of the **advised** assignment, with Weston stopped (section 7). The tool is `liftoff-crosscheck real` ([`docs/libliftoff-crosscheck.md`](libliftoff-crosscheck.md), [tool README](../tools/liftoff-crosscheck/README.md) "Real device", read from source):

```
liftoff-crosscheck real <frames.xcheck> --device /dev/dri/cardN \
    [--liftoff <driver output file>] [--iterations N] --out <result file>
```

It sends atomic `DRM_MODE_ATOMIC_TEST_ONLY` checks through `composition-drm`'s backend and **commits nothing**. It needs DRM master, which is why Weston is stopped, and it records per frame the advice (`advise_planes`, `advise_composed`, `advise_refusals` with errno names) and the engine's validated assignment, plus times. The runner `scripts/liftoff-board-run.sh` (`--bin-dir`, `--frames`, `--device /dev/dri/card0`, `--iterations`, `--out`; the login comes from `BOARD_SSH`) copies `driver_real`, `liftoff-crosscheck`, the frame file and `display-guard.sh` to the board, stops the display owner it detects, runs, and restores it. It was used on this board on 2026-12-14 and 2026-12-15, and the guard found `init.d/S49weston` there (observed 2026-12-14 and 2026-12-15, [`liftoff-board-ok3572-c-2026-12-15.md`](liftoff-board-ok3572-c-2026-12-15.md)). **Use it without `--display-unit`**: that option names a systemd unit and calls `systemctl`, which this image does not have; the guard's init-script path does the stopping and restoring. Build with `scripts/cross-aarch64.sh` as the runner's README says.

Frames: the generic board frame file is [`tools/liftoff-crosscheck/frames/board/ok3572-c-rk3572.xcheck`](../tools/liftoff-crosscheck/frames/board/ok3572-c-rk3572.xcheck) (the topology and frames of the recorded OK3572-C runs). The "matching TEST_ONLY frame files" for the trial scenes are the `*.frames.xcheck` files of item `ok3572-scenes`, if it produced them (the RK3588 scenes have them, for example `rk3588-fullscreen-afbc.frames.xcheck`); each must carry buffers whose size and format equal the scene's (plan §5.B: the harness draws its own buffers of the same size and format, and the record states this). Check before the session that a frame file exists per scene, that its output size equals the output the scene targets (1920x1080 on `video_port0`, or 1024x600 on `video_port1`; the real run takes the CRTC from the file's `output` line), and that the planes it uses exist in the step-2.8 state file.

**Open item, not invented here** (as in the other two runbooks): the documented `drm-harness` subcommands (`combos`, `two-planes`) test the harness's own fixed combinations, not the scenes of the trial. Whether a frame file reproduces the exact assignment `trial_advise` advised for a scene is **not established**; read the runner's and the frame files' current text before the session. If a scene has no frame file, its kernel column stays `not measured` with `TEST_ONLY not run` in the record. If **no** route is ready, Weston is **not** stopped at all: stopping the display owner for no verdict is not allowed by the shortest-time rule (plan §5.B.6). Do not run `two-planes` or `combos` and present the result as a verdict on the advice. The AFBC path of `liftoff-crosscheck real` is being changed by another item (`afbc-real`); read the README of the commit under test for what an AFBC frame does now.

When a route exists:

1. Run it once with Weston stopped; keep the result file, the runner's output and its exit status. The runner prints the guard's lines (`DISPLAY-GUARD ...`); they go into the record.
2. Record per scene and per view the verdict and, for a refusal, the errno. `python3 -I scripts/trial-table-fill.py TABLE VERDICTS` puts recorded verdicts into the table's last column ([README](../scripts/trial-table-fill-README.md)); a verdict line is `scene <name> accepted` or `scene <name> refused errno=<NAME> [plane=<id> ...]`, transcribed by hand from the result file.
3. `dmesg` line count before and after (on 2026-12-14 and 2026-12-15 a refused or accepted `TEST_ONLY` printed nothing, observed 2026-12-14; do not wait for a line).
4. A plane that `advise` assigns and the kernel refuses is a **finding for the engine's capability data** (plan §4). Report it with the scene and the plane id; do not fix data in the session.
5. Weston stays stopped only until the check has returned. Go on at once with section 9.

## 9. Restoring Weston exactly as found

The goal is the before snapshot of section 3, which is "Weston running":

1. If the runner ran the guard, its `restore` already started Weston and printed `DISPLAY-GUARD restored init.d/S49weston active` (observed 2026-12-14 and 2026-12-15). Otherwise run `sh /tmp/display-guard.sh restore /tmp/guard-state.txt` with the state file of step 7.2, or, if the guard was not used, `/etc/init.d/S49weston start`. The guard starts it detached with `setsid` and its output to `/dev/null`; the script's own `tee` still rewrites `/var/log/weston.log`. Restore starts only what the state file lists. Do **not** run `restore` of an empty state, and do not run `stop` again after a restore.
2. Confirm within 15 seconds: `pgrep -x weston` finds a process, with its parent and its children `weston-keyboard` and `weston-desktop-shell` and a `tee` to `/var/log/weston.log`; `fuser -v /dev/dri/card0` shows `weston` as the holder; the debugfs `state` shows both CRTCs `enable=1 active=1` and the two Esmart planes carrying the desktop buffer as before (observed 2026-12-14 and 2026-12-15 after a restore). The pids are new, by design.
3. Any process of the session is gone (`ps` for the client names), and no other process holds `/dev/dri`.
4. If Weston does not come back, start it once with `/etc/init.d/S49weston start`, but only if `pgrep -x weston` finds none; never start a second instance. If it still does not run, section 12.
5. `/tmp` on the board: remove only the entries the session added (compare the names saved in section 3), including the copied binaries, frame files, state dumps and the guard state file.

**After snapshot and compare.** Take the same files as in section 3 into `after/`, redacted. If `scripts/compositor-proc-snapshot.sh` exists on the commit under test, the session takes the before and after snapshots with it and uses its `--compare` to check before against after; otherwise it uses the hand snapshot as written in section 3. The verdict is a comparison, not prose: `diff -u before/ after/` per file. Expected to differ: pids, start times, the `/var/log/weston.log` content (rewritten by the restart, so it is the new run's log) and the `dmesg` line count by the lines the session explains (the CRTC disable and enable lines of the stop and restore, observed 2026-12-14 and 2026-12-15). Everything else (process shape, init files and checksums, holder, `weston.ini`, debug mask, `/tmp` names, the as-found debugfs picture) must be equal. Write the result, including "no difference", in the record under a heading that contains `SAME` or the explicit diff. If any item is not as found and one try to correct it fails: stop, report it with the output, and do not reboot or edit a script. This has priority over finishing the trial (plan §8).

## 10. Stop conditions

Stop the run, return to sections 7 and 9, and record the reason and the state reached, when any of these holds (plan §8, proposals):

- The board is held by another plan, or the lease is lost.
- No `rk3572-ok3572c-*.scene` file exists on the commit under test, or a scene has no matching frame file and no other route exists (then do not stop Weston at all; record "TEST_ONLY not run").
- The look differs from the records in a way that matters and is not understood: another holder of `/dev/dri`, a different kernel, `S49weston` text changed, Weston not running (the 2026-12-13 state; the board is not as found).
- Weston is running with options or a Weston version other than the one the source read covers: continue the observation only.
- Weston does not stop after the stop, or does not run again after the restore. Do not retry blindly.
- A DRM error, a hang or a watchdog reset appears in `dmesg` during the run.
- The comparison needs a forbidden change (a changed script or environment to turn debug output on). That scene's Weston-log source is "blocked by image".
- A scene's metadata cannot be matched to the client's real buffers. The scene is dropped.
- The plane list or format list read from the board differs from the capability data the xcheck came from. Report it.
- The lease time passes (the value is set by the farm, not here).
- `Permission denied` on the display for the harness because something else holds master: do not kill the other holder.

## 11. Scrubbing and the record

- Redact every file fetched from the board with `scripts/redact-board-log.sh` and read it once by eye. `/var/log/weston.log` and process lists can carry user names, paths and socket names.
- **Redaction pass for logs** (see [`redact-weston-log-README.md`](../scripts/redact-weston-log-README.md), which lists the host, user and serial classes `redact-board-log.sh` still misses): pass every log from the board through `sh scripts/redact-session-logs.sh --user <login> --host <name> [--host <name>] ...` with the session's login name and host names (options before paths; [README](../scripts/redact-session-logs-README.md); `--host` is repeatable, whole-word, case sensitive; `--user` names the local login, replaces it whole-word and in `/home/<login>/` prefixes, and defaults to `$USER` when the option is left off), then remove serials still left by eye and by hand. Run `sh scripts/check-no-farm-ids.sh <file>` on each redacted file **last**, after the pass, not before.
- Skeleton: `python3 -I scripts/wp5-trial-page-skeleton.py --board ok3572 --date YYYY-MM-DD --scene NAME ...`, redirected into `docs/wp5-trial-ok3572-<date>.md` (the record name of plan §5.B.8, dated; one `--scene` per kept scene). If the session finds the board without a usable Weston, use `--blocked-by-image` instead; the record says "Weston blocked by image", cites the look, and still carries the advice and the TEST_ONLY verdicts. The skeleton's `<placeholders>` are filled from the session; everything not done stays **not measured**.
- Fill the table: `cargo run -p composition-fake --example trial_advise -- <xcheck> <annotated scene>` gives the §4 table ([`wp5-trial-advise.md`](wp5-trial-advise.md)); `trial-table-fill.py` fills the last column.
- The record follows plan §6: commit, Weston version (14.0.2 if the board still reports it) and kernel (each from the board with the date), capability data and whether it equals the repository's, per scene the scene file, both state dumps and whether they agree, the §4 table and the TEST_ONLY result, the commands with `<board>` as the only host placeholder and their exit statuses, the before and after snapshot and their compare, which output each scene targeted, and everything not done as **not measured**.
- Checks, last: `sh scripts/check-wp5-trial-record.sh docs/wp5-trial-ok3572-<date>.md`, `sh scripts/check-no-farm-ids.sh` on the record and on every file of its artifact directory, `sh scripts/check-doc-tags.sh <record>`, `sh scripts/check-doc-links.sh`.
- Adding the record to `docs/wp5-evidence-index.md` is the job of the index item, not of the board session.

## 12. Recovery (only if the board is broken)

Used only when section 9 step 4 failed: Weston does not run again, the board does not answer ssh, or the display is left dark and the script cannot start it. The first move is still ssh and `/etc/init.d/S49weston start`. If ssh is gone, the **console** resource gives a shell; the **power** resource is the last step (power-cycle; the 2026-12-13 boot shows Weston may not come up by itself, so a start by script afterwards is part of the recovery). Both are exclusive resources; they are not used for observation or pictures during a normal run, and a power cycle is recorded in the record with the reason. No unit, script or `weston.ini` is edited to recover.

## 13. Not measured (collected)

- Whether the running Weston prints `drm-backend` debug lines to `/var/log/weston.log`, whether the flight recorder is reachable, and whether the 14.0.2 log strings equal the 12.0.5 ones the parser knows.
- Which Wayland socket and runtime directory Weston serves, and whether `weston-simple-*` clients are installed at all.
- Which buffer modifiers the installed clients' buffers carry.
- Whether Weston restarts by itself after the stop on this image (nothing suggests it does).
- Why Weston was absent at boot on 2026-12-13.
- Whether the frame files reproduce the exact assignment `advise` gives for each scene (open item of section 8).
- Everything about timing, power and image quality.
