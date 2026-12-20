# WP5 compositor trial on the Verdin iMX95 (i.MX95 DPU): board-session runbook (§5.B)

This is a **step list for a later board session**, for the time the Verdin iMX95 is back on the farm. Written 2026-12-19 on the host; refreshed 2026-12-20 (still host only) to the tools merged since: `--user` redaction, `compositor-proc-snapshot.sh --compare`, the 14.0.2 debug parser with `--json`, `liftoff-crosscheck real` with `full_output` carried, the i.MX95 frames files, the modifier source note and `check-wp5-trial-record.sh`. Every option below was checked against the script's `--help` or README at the tip. **Nothing in it was run for this page.** It claims no result and no M1, M2 or M3 milestone. It is §5.B of [`wp5-compositor-trial-plan.md`](wp5-compositor-trial-plan.md) rewritten as steps, with §5.D (how Weston's assignment is read), §6 (evidence), §7 (board-sharing rules) and §8 (stop conditions) applied. It follows the section order of [`wp5-trial-runbook-nanopc-t6.md`](wp5-trial-runbook-nanopc-t6.md).

Tags: **observed YYYY-MM-DD** (copied from a dated record, source doc named), **read from source** (a repository file or a Weston source line, named), **inferred**, **proposal**, **not measured**. Statements about board state are copies from the cited doc and its date; they are not re-checked here and may be stale, because the board has been switched off since 2026-12-10 (per the plan that carries this item). Differences between Weston and `advise` are expected and are reported, not graded (plan §1).

`<board>` is the only host placeholder: the ssh destination the farm lease gives for the run. No address, host name, user, serial path or credential goes into any file, log or commit.

**The main difference from the NanoPC-T6 runbook.** There the Weston units are `inactive` as found and the run starts and stops them. Here Weston is the image's display owner and is **`active` as found** (observed 2026-12-03, [`liftoff-board-imx95-2026-12-03.md`](liftoff-board-imx95-2026-12-03.md) §3). So Weston is not started for the run; it is **already running**, its assignment is read, then it is stopped for the shortest time the `TEST_ONLY` check needs, then started again. "As found" in the restore check means `active`.

**Weston version.** The plan (§2) and the source notes were written for `weston-imx` 12.0.5. The board reported **`weston 12.0.4`** (`12.0.4.imx-r0`), observed 2026-11-28 ([`weston-imx-lease.md`](weston-imx-lease.md) O1, O2) and again 2026-12-03 ([`board-regression-imx95-2026-12-03.md`](board-regression-imx95-2026-12-03.md)). The `libweston/backend-drm` tree of NXP 12.0.4 and 12.0.5 is identical (read from source 2026-12-01, [`weston-imx-12.0.4-source.md`](weston-imx-12.0.4-source.md) §3), so the 12.0.5 source reads carry over to the DRM backend. The session must still read the version again (step 2.2); this runbook calls it "the board's Weston".

## 0. What is known, and what is not

| Fact | Tag | Source |
|---|---|---|
| Toradex Reference Multimedia Image 7.8.0 (`VERSION="7.8.0+build.17 (scarthgap)"`), kernel `6.6.157-7.8.0` | observed 2026-11-28 | [`weston-imx-lease.md`](weston-imx-lease.md) O3, §2a |
| `weston --version` prints `weston 12.0.4`; packages `weston`, `libweston-12-0`, `weston-examples`, `weston-xwayland` are `12.0.4.imx-r0`; Weston is a host package, `docker` is not installed | observed 2026-11-28 | `weston-imx-lease.md` O1, O2 |
| `weston.service` is enabled and active, socket-activated by `weston.socket`, `User=root`, `ExecStart=/usr/bin/weston --modules=systemd-notify.so` (no `-l`, `--debug` or `-f`); `/etc/xdg/weston/weston.ini` has 26 lines (content not read) | observed 2026-11-28 | `weston-imx-lease.md` O4 |
| `weston.service` is the only display unit; `systemctl is-active weston` returned `active`; stopping it printed that the triggering unit `weston.socket` is still active; it was started again and was `active` | observed 2026-12-03 | [`liftoff-board-imx95-2026-12-03.md`](liftoff-board-imx95-2026-12-03.md) §3; [`board-regression-imx95-2026-12-03.md`](board-regression-imx95-2026-12-03.md) (display state before and after) |
| Driver `imx95-dpu` 1.0.0 on `/dev/dri/card0`; CRTC 39 with connector `LVDS-1` 1280x800 and primary plane 31 carrying Weston's framebuffer; CRTC 50 has no connector; planes 31, 51, 59, 67, 75, 83 can reach CRTC 39, plane 42 only CRTC 50; `zpos` range 0..5, mutable, on all seven planes; zpos values in Weston's state: 31=0, 42=0, 51=1, 59=2, 67=1, 75=1, 83=1 | observed 2026-12-03 | `liftoff-board-imx95-2026-12-03.md` §1, §3 |
| debugfs `dri/0/state` was read (read only) before and after the 2026-12-03 run | observed 2026-12-03 | `liftoff-board-imx95-2026-12-03.md` (file list: `drm-state-before.txt`, `drm-state-after.txt`) |
| `/sys/module/drm/parameters/debug` value, whether tracefs is mounted | not measured | step 2.8 |
| The planes the DPU driver exposes: 1 primary + 5 overlay per CRTC, no cursor plane, one 13-format list on every plane, linear only (modifier list NULL), plane alpha and three pixel blend modes, no rotation | read from source (kernel `6.6.157-7.8.0`, pin `64f85d65c112`) | [`imx95-weston-plane-use.md`](imx95-weston-plane-use.md) (a), which cites [`imx95-dpu-source-6.6.md`](imx95-dpu-source-6.6.md) |
| The recorded capability data for the board: topology observed by the probe | observed 2026-11-28 | [`imx95-probe-2026-11-28.txt`](imx95-probe-2026-11-28.txt); the xcheck topology is [`../tools/liftoff-crosscheck/topologies/imx95-observed.xcheck`](../tools/liftoff-crosscheck/topologies/imx95-observed.xcheck) |
| Whether the image's Weston is NXP's fork (as the `12.0.4.imx` name says) or upstream | inferred from the package name and source file name `weston_12.0.4.imx.bb` (observed 2026-11-28, `weston-imx-lease.md` O2); the commit it was built from is inferred ([`weston-imx-12.0.4-source.md`](weston-imx-12.0.4-source.md) §1) | |
| The final `ExecStart` of `weston.service` after the meta-imx rewrite (which says `--log=${XDG_RUNTIME_DIR}/weston.log`) and the Toradex rewrite; the observed text of 2026-11-28 has only `--modules=systemd-notify.so` | the recipe text is read from source 2026-11-29 ([`imx95-weston-plane-use.md`](imx95-weston-plane-use.md) b.2); the observed text wins; the contradiction is open | step 2.3 reads it again |
| Which Weston clients are installed | not measured | step 2.5 |
| Whether the flight-recorder key reaches Weston (an input device exists) | not measured | step 2.9 |
| Whether the Weston journal holds Weston's stderr | not measured | step 2.9 |

## 1. Rules for the session

Copied from plan §7 and applied to this board.

- Board: the Verdin iMX95 resource only, for as short a time as the steps need. Console, power and KVM or camera resources are for recovery, or for a picture only if a scene is really shown on the panel. The camera sees the panel upside down (observed 2026-12-03, `board-regression-imx95-2026-12-03.md`); no capture of another plan's work is taken.
- Short lease: prepare the scene files, the capability xcheck, `advise` tables and the host tools first (plan §5.A). If the board is busy, report "not run"; do not interrupt another plan. The M1 runs of [`m1-imx95-test-plan.md`](m1-imx95-test-plan.md) are closed or recorded as blocked before this trial (plan §5.B, proposal).
- Files on the board only under `/tmp`; remove them at the end. `/tmp` is memory.
- No image change: no package installed, no unit file, `weston.ini`, seat configuration, udev rule, U-Boot environment or boot-chain edit, never a write to `mmcblk0boot0` or `mmcblk0boot1`, no `systemctl enable`, `disable`, `mask` or `daemon-reload`, no reboot unless the run broke the board and the lease rules allow it. The M7, the System Manager and the boot chain are not touched.
- Weston is used by its **existing** unit as found. No extra options, so no `-l`, `--debug` or `-f` (read from source in [`weston-plane-debug-source.md`](weston-plane-debug-source.md) §5: they need a changed unit). A second Weston started by hand needs its own `XDG_RUNTIME_DIR` and config under `/tmp` and its own DRM master or lease (same doc §3); it is not part of this runbook.
- Weston stopped is the only way to give the harness the display. Stop it once, as late as possible, and for as short a time as the check needs (plan §5.B.6).
- The login comes from the lease. Pass every file fetched from the board through `scripts/redact-board-log.sh` and then `scripts/redact-session-logs.sh` (with `--host` and `--user`, section 11) before it is kept.
- The Verdin AM62P and the STM32MP257F-DK are not used. If a later run touches the AM62P, the farm rule applies: put it back on the Torizon boot chain and confirm over ssh that Torizon is up before the task ends.

## 2. Read-only look (nothing started, nothing stopped)

Run each command on the board over ssh to `<board>`; keep the output as `look-*.txt` in the host's artifact directory of the session.

1. Identity: `uname -r` (compare with `6.6.157-7.8.0`), `cat /etc/os-release`, `id -u` (must be 0 for debugfs).
2. Weston: `command -v weston`, `weston --version`, `weston --help | head -40` (no compositor starts with these). Record the version string. Compare with `12.0.4` (observed 2026-11-28 and 2026-12-03) and with `12.0.5` (the version the plan and the source notes name). If it is neither, continue the observation only and draw no conclusion about `state-propose.c` (plan §8, last bullet).
3. Units, read only:
   - `systemctl is-active weston weston.socket getty@tty1` and `systemctl is-enabled weston weston.socket`; the expected state is `active` and `enabled` for Weston (observed 2026-11-28 and 2026-12-03);
   - `systemctl cat weston weston.socket` (unit text and `ExecStart` with every option; look for `-f`, `-l`, `--debug`, `--log`, `--backend`, `--drm-device`, `--modules`, and the `ExecStartPre` that waits for `/dev/dri/card0`, read from source in [`toradex-weston-recipe-source.md`](toradex-weston-recipe-source.md) §2);
   - `systemctl list-dependencies weston weston.socket` and the same with `--reverse`;
   - `systemctl show -p Requires,Wants,After,Before,Conflicts,BindsTo,PartOf,TriggeredBy,Triggers,User weston weston.socket`;
   - the display units `scripts/display-guard.sh detect` lists (observed 2026-12-03: `weston.service` only).
   The helper `scripts/weston-units-snapshot.sh` (README: [`weston-units-snapshot-README.md`](../scripts/weston-units-snapshot-README.md); usage `[--root DIR] snapshot FILE [UNIT...] | compare BEFORE AFTER`) runs on the board (POSIX sh, read only, starts and stops nothing), takes this snapshot as one file and compares two snapshots with a SAME or a diff verdict. Its default unit list is `weston seatd-weston weston-graphical-session greetd`; name `weston weston.socket` on its command line as well, because this image's socket unit is part of the restore. Whether `seatd-weston` and `weston-graphical-session` exist on this image is **not measured** (the image has only `weston.service` as display unit, observed 2026-12-03).
4. Who holds the display: `fuser -v /dev/dri/* 2>&1` or `ls -l /proc/[0-9]*/fd 2>/dev/null | grep /dev/dri`, and `pgrep -a weston`. Expected: Weston, as root (observed 2026-11-28, `weston-imx-lease.md` O4).
5. Clients, installed only: `command -v weston-simple-shm weston-simple-egl weston-simple-dmabuf-egl weston-simple-dmabuf-feedback weston-terminal weston-debug`. The image has the package `weston-examples` (observed 2026-11-28), whose file list is **not measured**. Only an installed client can be a scene (plan §5.B.3). Nothing is installed to fill a gap. The candidates and their buffers are in [`wp5-trial-scenes-source.md`](wp5-trial-scenes-source.md) §2 (read from source at upstream `12.0.5`; whether NXP's fork differs in the client files was not checked there).
6. KMS: `ls /sys/class/drm`, and per connector the `status` and `modes` files. Expected: `card0-LVDS-1` connected, 1280x800 (observed 2026-12-03).
7. debugfs: `ls /sys/kernel/debug/dri/`, then `cat /sys/kernel/debug/dri/0/state` once (the directory number is `0` in the 2026-12-03 record; read `/sys/kernel/debug/dri/*/name` to confirm it is the `imx95-dpu` device), to a file under `/tmp` on the board, and copy it off. With Weston running this is the Weston picture: plane 31 on CRTC 39 with Weston's framebuffer (observed 2026-12-03). If it cannot be read, step 6 has no kernel-side source; record "blocked by image".
8. Debug mask and trace, read only: `cat /sys/module/drm/parameters/debug`, `ls /sys/kernel/tracing` (not measured). Nothing is written.
9. Weston log source: whether the unit's stderr reaches the journal (`journalctl -u weston --no-pager -n 20` shows start-up lines, among them the line `Flight recorder: enabled` that a stock Weston prints at start, read from source in `weston-plane-debug-source.md` §2.2), and whether an input device exists for the flight-recorder key (`ls /dev/input`, `cat /proc/bus/input/devices` read only). The image's `weston.ini` has `require-input=false` in its base file (read from source 2026-11-29, `imx95-weston-plane-use.md` b.2), so Weston may run with no input device. Both points are **not measured**.
10. Weston's configuration, read only: `cat /etc/xdg/weston/weston.ini` (26 lines, content not read on 2026-11-28). Look for `enable-overlay-view`, `use-g2d`, `use-pixman`, `[output]`, `gbm-format`. `enable-overlay-view` decides whether a non-dmabuf buffer can become a scanout candidate (read from source 2026-11-29, `imx95-weston-plane-use.md` b.1).

Cross-check the look against the capability data: the plane list of the state file (ids 31, 42, 51, 59, 67, 75, 83, `zpos` 0..5, the format list) must match the recorded data the `trial_advise` xcheck was made from (item `imx95-scenes`, based on `imx95-observed.xcheck`). A mismatch is a stop condition (section 10).

## 3. Before snapshot

Take it before anything is stopped, as one directory on the host (`before/`), with every file redacted:

- the outputs of steps 2.3 and 2.4 (units, enabled state, dependencies, holders), the file of `sh weston-units-snapshot.sh snapshot FILE weston weston.socket`, and the file of `sh compositor-proc-snapshot.sh > FILE` (processes, `/etc/init.d` entries and `/dev/dri` holders by name, no PID; README: [`compositor-proc-snapshot-README.md`](../scripts/compositor-proc-snapshot-README.md)). Both scripts are copied to `/tmp` on the board for the session and removed at the end;
- `dmesg | wc -l` and `tail -n 20` of `dmesg` (the 2026-12-03 run found no line after the boot messages and none from the run, observed 2026-12-03);
- `ls -A /tmp | wc -l` and the names (so step 9 can remove only what the session added; the 2026-12-03 `/tmp` held only the image's own entries, observed 2026-12-03, `board-regression-imx95-2026-12-03.md`);
- the debugfs `state` file of step 2.7 (the idle-with-Weston picture);
- `modetest -p`, if `modetest` is installed (it was used on 2026-12-03, observed 2026-12-03);
- `cat /sys/module/drm/parameters/debug`, `cat /proc/sys/kernel/printk`.

This is the **reference for the restore check**. A unit is "as found" when its `is-active`, `is-enabled`, `UnitFileState` and the holders of `/dev/dri` equal the before snapshot; for Weston that is `active`, one holder named `weston`, and `weston.socket` active.

## 4. Weston: confirm it is running, do not start it

The trial reads Weston's own assignment, so Weston must run through the whole scene part. Known: it is `active` as found (observed 2026-12-03). Steps 4.1 to 4.3 apply only if it is not.

1. If `systemctl is-active weston` is not `active`: the board is not as found. Record it. Do not start anything yet; read `systemctl status weston` and `journalctl -u weston --no-pager -n 40`. If someone else's run holds the board, stop the trial (section 10).
2. If Weston is `inactive` and nobody holds the board, `systemctl start weston` is the one start the runbook allows (plan §5.B.6 and the 2026-12-03 record both start `weston.service` by its unit). Record that the board was not as found, because step 9 then restores to the state the *farm* expects (Weston `active`), not to the state found.
3. Weston not `active` within 15 seconds of that start: go to step 9 and report. Do not retry blindly.
4. Note the process list and holders: `pgrep -a weston`, `fuser -v /dev/dri/card0`.
5. Note the Wayland socket Weston serves: the image sets `WAYLAND_DISPLAY=/run/wayland-0` when unset (read from source, `toradex-weston-recipe-source.md` §2: `weston.sh` of the `weston-init` bbappend), the unit text of step 2.3 and a listing of its runtime directory give the real path (not measured).
6. Whether the panel shows the Weston desktop with its panel and clock, as on 2026-12-03 (observed 2026-12-03, camera), is only recorded if a picture is taken.

## 5. Driving the scenes (installed clients only)

For each scene of [`wp5-trial-scenes-imx95.md`](wp5-trial-scenes-imx95.md) (files `imx95-a-shm`, `imx95-b-egl-fullscreen`, `imx95-c-dmabuf` and `imx95-d-shm-terminal`, each as `.scene` and `.frames.xcheck`, with the capability data `imx95-verdin.xcheck`, under `crates/composition-fake/tests/data/trial-scenes/`), with Weston running and showing its desktop:

1. Environment of the client: the runtime directory and socket found in step 4.5. Weston runs as root on this image (observed 2026-11-28), so the client runs as the user that can open that socket; whether root is needed is **not measured**. Clients run from a shell on the board, in the background, with output to `/tmp`.
2. Start the clients of the scene with the flags the scene file names (flags and buffer facts: `wp5-trial-scenes-source.md` §2 and §3). Keep their process ids in `/tmp` for the stop step.
3. **Check the buffers against the scene file** before dumping. The scene's size and format must match what the client really allocated (plan §5.A.4). The state dump has `fb` size and format per plane. If they differ, the scene is dropped, not corrected by guessing.
4. What to expect from the code (all **inferred** from the rules of `imx95-weston-plane-use.md` b.3, read from source 2026-11-29; to be compared with the dump, not assumed):
   - a `wl_shm` client (for example `weston-simple-shm`, `weston-terminal`, the desktop shell's own panel) goes to the renderer, because the DPU has no cursor plane and Weston lets a `wl_shm` buffer use only a cursor plane (rule W1);
   - a dmabuf client becomes a plane candidate only if its format is in the 13-format list and its modifier is accepted; the DPU lists linear only (rule W2); whether `weston-simple-dmabuf-egl` allocates linear on this GPU stack is **not measured**;
   - `weston-simple-dmabuf-egl -g` asks for direct scan-out (read from source, `wp5-trial-scenes-source.md` §2.2);
   - **modifier caveat** ([`imx95-gl-modifier-source.md`](imx95-gl-modifier-source.md) §1, read from source): the GL stack is NXP's closed Arm Mali userspace (`mali-imx`), whose modifier for a window or fullscreen surface is **not readable from source**, so no value is assumed. The DPU takes only `0x0` (linear); a client dmabuf with any other modifier, or an implicit one, goes to the renderer. Read the modifier the client really got from the `fb` line of the state dump and record it; a scene file's `modifier=0x0` is a placeholder until then;
   - the NXP underlay path cannot place a view on the DPU (rule W6, inferred there), so a view that overlaps already composited content goes to the renderer.
5. `weston-simple-dmabuf-feedback` runs only 3 seconds (read from source, `wp5-trial-scenes-source.md` §2.3), too short for two dumps. Drop that scene unless the client can be restarted between the dumps; then the dumps are two runs, not one stable scene, and the record says so.
6. `weston-terminal` forks a shell on a pty (read from source, same doc §2.5). Nothing is typed into it.
7. The desktop shell's own surfaces (background, panel, clock) are views too; the first dump of each scene shows which plane they use. They are named in the record, not hidden.
8. Wait until the scene is stable: a few seconds with no change of the plane list. Then step 6.

Between scenes, stop the previous scene's clients (`kill` the recorded ids only) before starting the next. Do not stop Weston between scenes.

## 6. Dumping the state twice, and reading Weston's assignment

For each scene, with Weston running:

1. Dump the debugfs `state` file twice, a few seconds apart, to `/tmp/state-<scene>-1.txt` and `/tmp/state-<scene>-2.txt` on the board, and copy both off, redacted. Buffer addresses in the dumps are replaced by `<redacted>` as in the 2026-12-03 record (`liftoff-board-imx95-2026-12-03.md`, intro, observed 2026-12-03).
2. On the host: `python3 -I scripts/drm-state-assign.py --diff A B` (read from source, [`drm-state-assign-README.md`](../scripts/drm-state-assign-README.md)). It prints `AGREE: ...` and exits 0, or `DISAGREE: ...` and exits 1; exit 2 is an input error. **Keep the scene only if the two dumps agree.** On `DISAGREE`, wait and take a new pair once; if it disagrees again, report the scene as unstable and drop it. Note that Weston changes its framebuffer id on every repaint (observed 2026-12-03: plane 31 fb 95 became 94); the check ignores fb ids and addresses (read from source, `scripts/trial-scene-annotate-README.md`).
3. `python3 -I scripts/drm-state-assign.py DUMP` prints the plane table (plane id, CRTC, fb size, format, src, dst, zpos). `python3 -I scripts/trial-scene-annotate.py SCENE DUMP_A DUMP_B [--crtc 39]` writes the `compositor=plane:<id>|renderer` fields of the scene file from two agreeing dumps (read from source, [`trial-scene-annotate-README.md`](../scripts/trial-scene-annotate-README.md)); pass `--crtc 39` because the board has two CRTCs and CRTC 50 has no connector (observed 2026-12-03). Its output is the compositor column. Read the README for its exit codes before the session.
4. The views map to planes through the buffer size, format and destination rectangle. A plane the state file shows active that no client of the scene explains is listed as "shell or unknown". On this board with the idle Weston desktop, plane 31 carries the framebuffer Weston composes into and the overlays 51 to 83 have no fb (observed 2026-12-03).
5. Weston's own debug output is the **second source** and is usable only if step 2.9 found it reachable. Read from source (`weston-plane-debug-source.md` §2.2, §2.4 and §4, at upstream `12.0.5`; the NXP fork may differ in line numbers and has an extra underlay path, §0 of that doc): a stock Weston keeps `drm-backend` lines in an in-memory flight recorder (default scopes `log,drm-backend`) and writes them to `stderr` when its debug key `KEY_D` is pressed. The line that names the final plane per view is `[repaint] view %p on <primary|overlay|cursor> plane %lu`, or `[repaint] view %p using renderer composition`. Whether the key can be sent to this Weston without a keyboard, and whether `stderr` is in the journal, are **not measured**. If the text cannot be read without a changed unit or a keyboard, write "blocked by image" for this source. It is not a failure of the trial (plan §5.D). When it can be read, save the text on the host and run `python3 -I scripts/weston-debug-planes-parse.py [--json] [--last] [FILE|-]` (README: [`weston-debug-planes-parse-README.md`](../scripts/weston-debug-planes-parse-README.md)): it prints one block per repaint and view; `--json` prints one JSON document instead (`plane_type` per placement); `--last` keeps only the last complete repaint of each output; a log with no drm-backend line exits 1. Its patterns are the strings of Weston 12.0.5 plus those of 14.0.2 (underlay placements, hole refusals; [`weston-14.0.2-state-propose-delta.md`](weston-14.0.2-state-propose-delta.md)). This board reported 12.0.4 (NXP fork), so its lines match only as far as the fork's text equals those strings; a line the parser does not know comes out as unrecognised or unparsed, not mis-parsed. Use `--json` when 14.0.2 debug scopes are read. Because the log prints no wall-clock time per line, match the dump and the log by the scene graph's `at <sec>.<nsec>` stamp (read from source, same doc §4).
6. A scene file annotated from two agreeing dumps is the compositor column of the plan's §4 table. Write which source filled it.
7. Weston logs its intent; a commit may fail afterwards (`weston-plane-debug-source.md` §5.4). The kernel dump is the independent check; where the two differ, report both.

If a picture is wanted, take it with the board camera only while this is the only plan using the board (plan §7). Otherwise write "not captured".

## 7. Stopping Weston

Stop Weston once, after every scene has both dumps (and the log, if read) and the scene clients are stopped. This is the step that takes the display from its owner, so it is the start of the "shortest time" clock.

1. Stop the scene clients (recorded process ids). Remove their `/tmp` files later (step 9).
2. `systemctl stop weston` (the guard's `scripts/display-guard.sh stop` does the same for `weston.service`; observed 2026-12-03). The command prints that the triggering unit `weston.socket` is still active (observed 2026-12-03). Because the socket stays active, a client connection to the Wayland socket could start Weston again while the harness runs; this is **inferred** from the systemd message and **not measured**. Start no client after this point. If the 2026-12-03 sequence held (stop, then the harness), nothing started Weston in between; the record says whether it did.
3. Confirm: `systemctl is-active weston` is `inactive`, `pgrep -a weston` is empty, `fuser -v /dev/dri/*` shows no holder.
4. Copy off `journalctl -u weston --no-pager` for the run, redacted. Pass it through `redact-session-logs.sh` as in section 11 (it covers Weston journal and debug lines, [`redact-weston-log-README.md`](../scripts/redact-weston-log-README.md)) and read it by eye before it is kept.
5. Take one more debugfs `state` file with Weston stopped (the idle picture is not recorded for this board; what the planes show after a stop is **not measured**).
6. Capture the kernel log since the start: `dmesg | tail -n +<before-count>`, redacted. A DRM error, a hang or a watchdog line is a stop condition (section 10).

Do **not** leave Weston stopped while the kernel column is prepared on the host; prepare everything first (plan §5.A) so that step 8 starts at once.

## 8. The TEST_ONLY check of the advice

The kernel column of the plan's §4 table needs an atomic `TEST_ONLY` commit of the **advised** assignment, with Weston stopped (step 7).

**What is documented.** The check needs the display, so it runs through a route that tolerates Weston being stopped. Plan §5.B.5 names the lease route (the harness as a lease client of `drm-lease-manager`, [`wp5-demo.md`](wp5-demo.md) §5). Read from source, `drm-lease-manager` and `libdlmclient` are **absent** from the image (observed 2026-11-28, `weston-imx-lease.md` O7), so that route needs binaries copied to `/tmp`; whether the board can run them is **not measured**. The past runs on this board used a simpler route: `scripts/liftoff-board-run.sh` with `--bin-dir`, `--frames`, `--device /dev/dri/card0`, `--iterations 100`, `--display-unit weston`, which stops `weston.service`, runs static binaries from `/tmp` with every commit `DRM_MODE_ATOMIC_TEST_ONLY`, and starts Weston again (observed 2026-12-03, `liftoff-board-imx95-2026-12-03.md` §3). The harness `drm-harness` documents `--device`, `--connector`, `--profile generic|imx95`, `--seconds` and `--source master|kernel-lease|dlm` ([`tools/drm-harness/README.md`](../tools/drm-harness/README.md), read from source); `--source master` needs that nothing else is master, which is the reason Weston is stopped. Build with `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` and copy to `/tmp` on the board.

**The route that tests the advice** (read from source, [`tools/liftoff-crosscheck/README.md`](../tools/liftoff-crosscheck/README.md) "Real device"): `liftoff-crosscheck real <frames.xcheck> --device /dev/dri/cardN [--liftoff <driver output file>] [--iterations N] --out <result file>`. It runs `composition_core::advise` with the device's `TEST_ONLY` check as the callback, commits nothing, needs DRM master (so Weston is stopped), and reports per frame `advise=accept` or the refusals with errno names and `advise_candidates`, `advise_checks`, `advise_planes`. The i.MX95 frames files are `imx95-a-shm.frames.xcheck`, `imx95-b-egl-fullscreen.frames.xcheck`, `imx95-c-dmabuf.frames.xcheck` and `imx95-d-shm-terminal.frames.xcheck` in the trial-scenes directory (one frame each, `profile imx95dpu`, topology copied from `imx95-verdin.xcheck`, buffer sizes and formats from the scene file, so they test the scene's advice; read from source). Since the merge of `xcheck-full-output`, `real` carries the `full_output` flag of an xcheck plane line, matched by plane id, into the `TEST_ONLY` candidates; the i.MX95 plane lines set none (read from source: no `full_output=` in the file), so nothing is added to these frames files. Run it per scene with `scripts/liftoff-board-run.sh`:

```sh
BOARD_SSH='<ssh target and options>' sh scripts/liftoff-board-run.sh --bin-dir DIR \
    --frames crates/composition-fake/tests/data/trial-scenes/imx95-a-shm.frames.xcheck \
    --device /dev/dri/card0 --out OUTDIR --iterations 10 --display-unit weston
```

`--bin-dir DIR` holds the static aarch64 `driver_real` and `liftoff-crosscheck` (built with `tools/liftoff-crosscheck/build-liftoff-aarch64.sh` and `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml`); `--out` is required; `--iterations` defaults to 10 (the 2026-12-03 run used 100); `--timeout-ns N` is optional; `--dry-run` prints the commands and runs no ssh (README: [`liftoff-board-run-README.md`](../scripts/liftoff-board-run-README.md)). With `--display-unit weston` the runner stops the unit, runs, and starts it again; run `--dry-run` first. One run per frames file means Weston is stopped and started once per scene; the shortest-time rule (plan §5.B.6) prefers one stop. Whether one runner call can test several scenes inside one stop is **not established**: each file holds one frame. The runner's own restore does not replace the checks of section 9. Known defect of this route on this board: the 2026-12-03 run needed a hand workaround because a skipped frame line was not joinable (harness defect H1, observed 2026-12-03, `liftoff-board-imx95-2026-12-03.md` §3); read the runner's current text and its tests before the session.

**What the harness cannot do.** `tools/drm-harness` documents `--device`, `--connector`, `--profile generic|imx95`, `--seconds` and `--source master|kernel-lease|dlm` ([`README`](../tools/drm-harness/README.md)) but no subcommand that takes an assignment and returns its verdict; its source is held by another plan and is not touched. Do not run `two-planes` or `combos` and present the result as a verdict on the advice. The lease route of plan §5.B.5 (`drm-lease-manager`, [`wp5-demo.md`](wp5-demo.md) §5) needs binaries that are absent from the image (observed 2026-11-28, `weston-imx-lease.md` O7); whether the board can run them from `/tmp` is **not measured**.

If the frames or the binaries are not ready at the session, the kernel column stays `not measured`, the record says why, and Weston is **not** stopped at all: stopping the display owner for no verdict is not allowed by the shortest-time rule.

When a route exists:

1. Run it with Weston stopped, with the frames of the scene (plan §5.B: the tool draws its own buffers of the same size and format, linear, so the kernel column checks the *advice on the compositor's buffer metadata*, not the Mali buffers or their modifier; the record states this). The output is CRTC 39 and connector `LVDS-1` at 1280x800 (observed 2026-12-03).
2. Record per scene and per view the verdict and, for a refusal, the errno. `python3 -I scripts/trial-table-fill.py TABLE VERDICTS` puts them into the table's last column, where `TABLE` is the `trial_advise` stdout for the scene and `VERDICTS` has one line per scene: `scene <name> accepted` or `scene <name> refused errno=<NAME> [plane=<id> ...]` ([`trial-table-fill-README.md`](../scripts/trial-table-fill-README.md); exit 1 a scene name mismatch, 2 an unreadable or malformed file or an already filled row). The advice is made on the host before the session: `cargo run -p composition-fake --example trial_advise -- crates/composition-fake/tests/data/trial-scenes/imx95-verdin.xcheck crates/composition-fake/tests/data/trial-scenes/<scene>.scene` ([`wp5-trial-advise.md`](wp5-trial-advise.md); `cargo test -p composition-fake --test trial_scenes_all` checks every scene still renders).
3. Plane 42 can reach CRTC 50 only (observed 2026-12-03), so no advice on CRTC 39 may use it; an advice that does is a finding.
4. `dmesg` line count before and after (on 2026-12-03 the run printed nothing, observed 2026-12-03).
5. A plane that `advise` assigns and the kernel refuses is a **finding for the engine's capability data** (plan §4). Report it with the scene and the plane id; do not fix data in the session.
6. Weston stays stopped only until the check has returned. Then go on at once with section 9.

## 9. Restoring every unit to its recorded state

The goal is the before snapshot of section 3, which is "Weston running", unlike the NanoPC-T6 where it is "inactive":

1. `systemctl start weston` (or let the runner's own restore do it: `UNIT weston.service: active again`, observed 2026-12-03). Then `systemctl is-active weston` must print `active`, and it must keep doing so after a few seconds. Weston not `active` again after one try: stop, report it with the output (`systemctl status weston`, `journalctl -u weston -n 40`, redacted), do not reboot, do not change the unit. This has priority over finishing the trial (plan §8, "Verdin iMX95 only").
2. `weston.socket` is `active` and `is-enabled` of `weston` and `weston.socket` equals the before snapshot. No command of this runbook enables, disables or masks anything.
3. Exactly one holder of `/dev/dri/card0`: Weston. No process of the session remains (`pgrep -a` for the client names, the harness, `drm-lease-manager`).
4. Mode `LVDS-1` 1280x800 and the planes of the state file equal the before picture except for the framebuffer id and the buffer addresses (the 2026-12-03 post-run state differed only in those, observed 2026-12-03).
5. `/tmp` on the board: remove only the entries the session added (compare the names saved in section 3); no `/tmp/liftoff-board.*` directory is left (the runner removes it, observed 2026-12-03).
6. If `scripts/display-guard.sh` is used around the harness: `detect` lists `weston.service`, `stop` records it, and `restore` starts it again and prints `DISPLAY-GUARD restored weston.service active` (observed 2026-12-03, `board-regression-imx95-2026-12-03.md`).

**After snapshot and compare.** Take the same files as in section 3 into `after/`, redacted. The verdict is a comparison: `is-active`, `is-enabled`, the dependency lists, the holders of `/dev/dri`, `/tmp` names and the debug parameter must equal the before snapshot, and the `dmesg` line count may differ only by lines the session explains. `sh scripts/weston-units-snapshot.sh compare BEFORE AFTER` gives SAME or a unified diff (exit 0 or 1) for the unit part, and `sh scripts/compositor-proc-snapshot.sh --compare BEFORE AFTER` does the same for the processes, init entries and `/dev/dri` holders (SAME exit 0, diff exit 1, usage error 2; take both snapshots with the same `--name` list). A snapshot taken while Weston runs differs from one with Weston stopped by design, so compare the two Weston-running snapshots, and keep the Weston-stopped one only as evidence. The record's units section carries the word `SAME` or the diff, which `check-wp5-trial-record.sh` requires. Write the result, including "no difference", in the record.

## 10. Stop conditions

Stop the run, go to step 9, and record the reason and the state reached, when any of these holds (plan §8, proposals):

- The board is held by another plan, or the lease is lost.
- The look differs from the records in a way that matters and is not understood: another holder of `/dev/dri` besides Weston, a different kernel or image, a display unit other than `weston.service`, `weston` not `active` at the start.
- `weston --version` is neither `12.0.4` nor `12.0.5` and the changed version leaves the source read without a basis: continue the observation only; do not draw conclusions about `state-propose.c`.
- Weston does not come back `active` after being stopped. Do not retry blindly; report it.
- A DRM error, a hang or a watchdog reset appears in `dmesg` during the run.
- The comparison needs a forbidden change (a changed unit to turn debug output on). That scene's Weston-log source is "blocked by image".
- A scene's metadata cannot be matched to the client's real buffers. The scene is dropped.
- The plane list, the `zpos` range or the format list read from the board differs from the capability data the xcheck came from. Report it, because `advise` on wrong data proves nothing.
- The lease time passes (the value is set by the farm, not here).
- `Permission denied` on the display for the harness because something else holds master: do not kill the other holder.

## 11. Scrubbing and the record

- Redact every file fetched from the board with `scripts/redact-board-log.sh` and read it once by eye. Weston journal and debug lines can carry user names, paths and socket names.
- **Redaction pass for the session logs** (read from source, [`redact-weston-log-README.md`](../scripts/redact-weston-log-README.md)): do not copy a raw Weston log into a record on the strength of `redact-board-log.sh` alone; it still misses host names in a journal-style prefix, user names in free text and some serial shapes. Pass every log through `sh scripts/redact-session-logs.sh --host <name> [--host <name>] --user <login> ...` with the session's host names and the login the lease gave for this board ([README](../scripts/redact-session-logs-README.md); **options before paths**, `--host` repeatable, `--out DIR` writes copies instead of rewriting in place; `--user` replaces the login as a whole word and rewrites a `/home/<login>/` path prefix to `/home/<user>/`; both are case sensitive). `<login>` is a placeholder for the session only and goes into no file, log or commit; without `--user` the script falls back to `$USER` and skips the step when that is unset, so pass it. Then read each redacted file by eye. Run `sh scripts/check-no-farm-ids.sh <file>` on each redacted file **last**.
- Run on the record and on the artifact directory: `sh scripts/check-no-farm-ids.sh <file>` for each file, `sh scripts/check-doc-tags.sh <record>`, `sh scripts/check-doc-links.sh`.
- The record follows plan §6: commit, Weston version, kernel and image version (each from the board with the date), capability data and whether it equals the repository's, per scene the scene file, both state dumps, the §4 table and the TEST_ONLY result, the commands with `<board>` as the only host placeholder and their exit statuses, the before and after snapshot and their compare, and everything not done as **not measured**. The record file is named after plan §5.B.8 and is dated; its name is `docs/wp5-trial-imx95-<YYYY-MM-DD>.md`, its skeleton comes from `python3 -I scripts/wp5-trial-page-skeleton.py --board imx95 --date <YYYY-MM-DD> --scene <name> ...` (one `--scene` per kept scene; `--blocked-by-image` is the short form and does not combine with `--scene`; exit 2 on a date that is not a real calendar date), and its structure is checked last by `sh scripts/check-wp5-trial-record.sh docs/wp5-trial-imx95-<YYYY-MM-DD>.md` (exit 0 clean, 1 a failure printed as `FAIL <file>: <reason>`, 2 a missing file; [README](../scripts/check-wp5-trial-record-README.md)). The checker does layout only: the exact §4 table header, 5-cell rows, no `not measured` in the last cell unless the section says `TEST_ONLY not run`, a `Weston <major>.<minor>` line, `dumps agree` or `dumps differ`, and a units section with `SAME` or an explicit diff. A Weston blocked by image keeps the advice and `TEST_ONLY` tables with `blocked` in the compositor cell.
- State in the record, as plan §5.B requires: the harness draws its own buffers, so the kernel column checks the *advice on the compositor's buffer metadata*, with harness buffers of the same size and format. State also that the board's Weston reported `12.0.4` (or what was read) and not the `12.0.5` of the plan.
- Adding the record to `docs/wp5-evidence-index.md` is not part of the board session.
- Run last: `sh scripts/check-no-farm-ids.sh <file>` per file, `sh scripts/check-doc-tags.sh <record>`, `sh scripts/check-doc-links.sh`, then `check-wp5-trial-record.sh`.

## 12. Not measured (collected)

- The Weston version on the board on the day of the session (last observed `12.0.4` on 2026-12-03), and whether it is NXP's fork.
- The effective `ExecStart` and `weston.ini` of this image, and whether the unit passes any debug option.
- Whether Weston's flight-recorder dump is reachable (input device, journal).
- Which clients of `weston-examples` are installed, which modifiers their buffers carry, and whether the GPU stack allocates linear buffers.
- Whether `weston.socket` restarts Weston while it is stopped for the check.
- Whether `drm-lease-manager` can be run from `/tmp` on the board.
- Any way to run `TEST_ONLY` on an arbitrary assignment with the documented harness (section 8; the frames route covers the four scenes), and whether one runner call can test several scenes inside one Weston stop.
- The modifier the Mali stack gives each client (not readable from source, `imx95-gl-modifier-source.md`).
- Whether Weston 12.0.4 (NXP fork) prints lines the debug parser knows.
- The panel and plane state with Weston stopped.
- Everything about timing, power and image quality.
