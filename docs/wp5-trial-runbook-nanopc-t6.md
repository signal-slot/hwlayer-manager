# WP5 compositor trial on the NanoPC-T6 (RK3588, VOP2): board-session runbook

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This is a **step list for a later board session**. Written 2026-12-19 on the host. **Nothing in it was run for this page.** It claims no result and no M1, M2 or M3 milestone. It is §5.B of [`wp5-compositor-trial-plan.md`](wp5-compositor-trial-plan.md) rewritten for this board, with §5.D (how Weston's assignment is read), §6 (evidence), §7 (board-sharing rules) and §8 (stop conditions) applied.

Tags: **observed YYYY-MM-DD** (copied from a dated record, source doc named), **read from source** (a repository file or a Weston source line, named), **inferred**, **proposal**, **not measured**. Statements about board state are copies from the cited doc and its date; they are not re-checked here and may be stale. Differences between Weston and `advise` are expected and are reported, not graded (plan §1).

`<board>` is the only host placeholder: the ssh destination the farm lease gives for the run. No address, host name, user, serial path or credential goes into any file, log or commit.

## 0. What is known, and what is not

| Fact | Tag | Source |
|---|---|---|
| Units `weston`, `seatd-weston`, `weston-graphical-session` are installed and `inactive`; so are the other 13 display candidates of `scripts/display-guard.sh`; `getty@tty1` is `active`; no process holds `/dev/dri` | observed 2026-12-14 | `liftoff-board-nanopc-t6-2026-12-14/conditions-before.txt` |
| The same 16 units `inactive` before and after the run, `getty@tty1` active, `DISPLAY-GUARD none` | observed 2026-12-15 | [`board-regression-nanopc-t6-2026-12-15.md`](board-regression-nanopc-t6-2026-12-15.md) |
| Kernel `6.18.55-current-rockchip64`; `card0` has `HDMI-A-1` connected 1920x1080 and `HDMI-A-2` disconnected; plane 33 (`Cluster0-win0`) on `video_port0` (crtc 81) with `fb` allocated by `fbcon` | observed 2026-12-14 | `conditions-before.txt` above |
| debugfs is mounted and readable as uid 0; `/sys/module/drm/parameters/debug` reads `0` | observed 2026-12-14 | [`liftoff-board-nanopc-t6-drm-debug-runbook.md`](liftoff-board-nanopc-t6-drm-debug-runbook.md) (prior art list) |
| Which Weston version the board reports, whether it is upstream or a fork, which options its unit passes | not measured | read-only look (step 2); the source read of `state-propose.c` for that version is a separate item |
| Which Weston clients are installed | not measured | step 2.5 |
| What `weston.service` pulls in or conflicts with (for example `seatd-weston`, `weston-graphical-session`, `getty@tty1`) | not measured, check with `systemctl list-dependencies` on the board | step 2.3 |
| Whether a unit started now lights the HDMI sink, and in what mode | not measured | |

The unit order in step 4 is **inferred** from the stop order of [`display-guard-README.md`](../scripts/display-guard-README.md) (read from source: the guard stops `weston-graphical-session` and `weston` before the seat daemon `seatd-weston`, and restores in the reverse order). It is not an observation of these units' dependencies.

## 1. Rules for the session

Copied from plan §7 and applied to this board.

- Board: the `nanopc-t6` resource only, for as short a time as the steps need. Console, power and KVM resources are for recovery, or for a picture only if a scene is really shown on the display. The second NanoPC-T6 is a fallback only if the first is held by another plan.
- Short lease: prepare the scene files and the host tools first (steps 1 to 3 of the plan's §5.A). If the board is busy, report "not run"; do not interrupt another plan.
- Files on the board only under `/tmp`; remove them at the end.
- No image change: no package installed, no unit file, `weston.ini`, seat configuration, udev rule or boot-chain edit, no `systemctl enable`, `disable`, `mask` or `daemon-reload`, no reboot unless the run broke the board and the lease rules allow it.
- Weston is started by its **existing** unit as found. No extra options, so no `-l`, `--debug` or `-f` (these need a changed unit, read from source in [`weston-plane-debug-source.md`](weston-plane-debug-source.md) §5).
- The login comes from the lease. Pass every file fetched from the board through `scripts/redact-board-log.sh` before it is kept.
- The Verdin AM62P and the STM32MP257F-DK are not used.

## 2. Read-only look (nothing started, nothing stopped)

Run each command on the board over ssh to `<board>`; keep the output as `look-*.txt` in the host's artifact directory of the session.

1. Identity: `uname -r`, `cat /etc/os-release`, `id -u` (must be 0 for debugfs).
2. Weston: `command -v weston`, `weston --version`, `weston --help | head -40` (no compositor starts with these). Record the version string, because it fixes which `state-propose.c` is relevant. Then compare it with the version the source read used (item `weston-src-read`). If they differ, continue the observation only and do not draw conclusions about `state-propose.c` (plan §8).
3. Units, read only:
   - `systemctl is-active weston seatd-weston weston-graphical-session getty@tty1`
   - `systemctl is-enabled weston seatd-weston weston-graphical-session` (the enabled state is what step 9 must find unchanged)
   - `systemctl cat weston seatd-weston weston-graphical-session` (unit text and `ExecStart` with every option; look for `-f`, `-l`, `--debug`, `--backend`, `--drm-device`, `--seat`, `--log`)
   - `systemctl list-dependencies weston seatd-weston weston-graphical-session` and the same with `--reverse`
   - `systemctl show -p Requires,Wants,After,Before,Conflicts,BindsTo,PartOf,User weston seatd-weston weston-graphical-session`
   - the 16 candidate units of the guard list, `systemctl is-active` each.
   The host helper `scripts/weston-units-snapshot.sh` (planned, being added by a parallel item) is meant to take this snapshot as one file and compare two snapshots with a SAME or diff verdict. Until it is in the repository, save these command outputs by hand.
4. Who holds the display: `fuser -v /dev/dri/* 2>&1` or `ls -l /proc/[0-9]*/fd 2>/dev/null | grep /dev/dri`, and `pgrep -a weston` (expected: none, as observed 2026-12-14).
5. Clients, installed only: `command -v weston-simple-shm weston-simple-egl weston-simple-dmabuf-egl weston-simple-dmabuf-feedback weston-terminal weston-debug`. Only an installed client can be a scene (plan §5.B.3). Nothing is installed to fill a gap. The candidates and their buffers are in [`wp5-trial-scenes-source.md`](wp5-trial-scenes-source.md) §2 (read from source at upstream `12.0.5`; the board's version may differ).
6. KMS: `ls /sys/class/drm`, and per connector the `status` and `modes` files; the plane list is in the debugfs `state` file, read in step 2.7.
7. debugfs: `ls /sys/kernel/debug/dri/`, then `cat /sys/kernel/debug/dri/<N>/state` once, to a file under `/tmp` on the board, and copy it off. Which `<N>` is the VOP2 device is read from `/sys/kernel/debug/dri/*/name`. If the file cannot be read, step 6 has no kernel-side source; fall back only to Weston's own log (§5.D.2 of the plan, which needs the flight recorder, see step 6) or record "blocked by image".
8. Debug mask, read only: `cat /sys/module/drm/parameters/debug` (expected `0`). It is not written in this runbook.
9. Weston log source: whether the unit's output reaches the journal (`journalctl -u weston --no-pager -n 5` shows the old lines or none), and whether a keyboard exists to send the flight-recorder key. Both are **not measured**; the flight recorder dump is a second source only (read from source, `weston-plane-debug-source.md` §2.4).

Cross-check the look against the capability data: the plane list of the state file must match the recorded RK3588 data that the xcheck used for `trial_advise` was made from (item `rk3588-caps`). A mismatch is a stop condition (section 10).

## 3. Before snapshot

Take it before anything is started, as one directory on the host (`before/`), with every file redacted:

- the outputs of step 2.3 and 2.4 (units, enabled state, dependencies, holders);
- `dmesg | wc -l` and `tail -n 20` of `dmesg` (the 2026-12-15 record compared line counts before and after, observed 2026-12-15 in [`board-regression-nanopc-t6-2026-12-15.md`](board-regression-nanopc-t6-2026-12-15.md));
- `ls -A /tmp | wc -l` and the names (so step 9 can remove only what the session added);
- the debugfs `state` file of step 2.7 (the idle picture: plane 33 on `fbcon`, as observed 2026-12-14);
- `cat /sys/module/drm/parameters/debug`, `cat /proc/sys/kernel/printk`.

This is the **reference for the restore check**. A unit is "as found" when its `is-active`, `is-enabled`, `MainPID` state (none) and the holders of `/dev/dri` equal the before snapshot.

## 4. Which unit to start, in what order

Known: all three Weston units are `inactive` (observed 2026-12-14 and 2026-12-15, see section 0). The unit text and the dependencies are read in step 2.3; **the order below is only valid after that read**, and where step 2.3 contradicts it, the read wins and the difference is recorded.

**Blocked-by-image path.** If the read-only look shows the board still has no usable Weston — `weston` not found and the units `not-found`, as observed 2026-12-19 in [`wp5-nanopc-t6-compositor-request.md`](wp5-nanopc-t6-compositor-request.md), which also lists the fallback clients the image does carry — do not run sections 5 to 7. The record then says **"Weston blocked by image"**, cites that note, and still records the advice of `trial_advise` and the kernel's TEST_ONLY verdict per scene (section 8). Sections 3 and 9 still run: nothing is started, so the restore check only confirms the units and `getty@tty1` are as found. The Weston column of the plan's §4 table is marked blocked by image with the citation; the advice and TEST_ONLY columns are filled as usual.

1. Start the unit that the board's own text says is the compositor: `systemctl start weston`. Systemd starts what `weston` requires itself, if it requires anything. Do not start `weston-graphical-session` as well, because its relation to `weston` is **not measured, check with `systemctl list-dependencies` on the board**.
2. If `weston` does not start because the seat daemon is not running (the `weston` journal says so), start `seatd-weston` first and then `weston`. Record it. This is inferred from the guard's stop order and from the unit names; **not measured**.
3. `weston-graphical-session` is started only if step 2.3 shows that `weston` depends on it or that it is the unit that runs the client side. Otherwise it stays `inactive`.
4. Note every unit that becomes active as a side effect: `systemctl list-units --state=active | grep -i -E 'weston|seatd|getty'` after the start. Each one is a unit to return in step 9.
5. Note the process list: `pgrep -a weston`, and that Weston now holds `/dev/dri/card0` (`fuser -v`).
6. Whether `getty@tty1` stays `active` while Weston runs is **not measured**. If it conflicts and systemd stops it, it is a side effect to return in step 9 (`systemctl start getty@tty1`, as found).

Stop condition: Weston not `active` within 15 seconds of the start. Do not retry blindly; go to step 8 and report.

## 5. Driving the scenes (installed clients only)

For each scene of the item `trial-scenes` (files under `crates/composition-fake/tests/data/trial-scenes/`):

1. Environment of the client: the runtime directory and socket of the running Weston, found from the unit text and `ls` of that directory (usually the socket name is `wayland-1` or similar; **not measured** here). Clients run as the user the unit runs Weston as, from a shell on the board, in the background, with output to `/tmp`.
2. Start the clients of the scene with the flags the scene file names (flags and buffer facts: `wp5-trial-scenes-source.md` §2 and §3, scenes A to E). Keep their process ids in `/tmp` for the stop step.
3. **Check the buffers against the scene file** before dumping. The scene's size and format must match what the client really allocated (plan §5.A.4). The Weston debug output prints the buffer details of each view in the scene graph (read from source, `weston-plane-debug-source.md` §4), and the state dump has `fb` size and format per plane. If they differ, the scene is dropped, not corrected by guessing. Record it as dropped.
4. `weston-simple-dmabuf-feedback` runs only 3 seconds (read from source, `wp5-trial-scenes-source.md` §2.3), too short for two dumps. Drop scene E unless the clients can be restarted between the two dumps; if so, the dumps are then two runs, not one stable scene, and the record must say so.
5. `weston-terminal` forks a shell on a pty (read from source, same doc §2.5). It does not read stdin of the session; nothing is typed into it.
6. Wait until the scene is stable: a few seconds with no change of the plane list. Then step 6.

Between scenes, stop the previous scene's clients (`kill` the recorded ids only) before starting the next. Do not stop Weston between scenes.

## 6. Dumping the state twice, and reading Weston's assignment

For each scene, with Weston running:

1. Dump the debugfs `state` file twice, a few seconds apart, to `/tmp/state-<scene>-1.txt` and `/tmp/state-<scene>-2.txt` on the board, and copy both off, redacted.
2. On the host: `python3 -I scripts/drm-state-assign.py --diff A B` (read from source, [`drm-state-assign-README.md`](../scripts/drm-state-assign-README.md)). It prints `AGREE: ...` and exits 0, or `DISAGREE: ...` with one line per difference and exits 1; exit 2 is an input error. **Keep the scene only if the two dumps agree.** On `DISAGREE`, wait and take a new pair once; if it disagrees again, report the scene as unstable and drop it.
3. `python3 -I scripts/drm-state-assign.py DUMP` prints the plane table (plane id, CRTC, fb size, format, src, dst, zpos) for the `compositor=plane:<id>|renderer` fields of the scene file. The host helper `scripts/trial-scene-annotate.py` (planned, being added by a parallel item) is meant to write those fields from two agreeing dumps. Until it exists, type them from the table, as `wp5-trial-advise.md` says the field is typed in.
4. The views map to planes through the buffer size, format and destination rectangle. Shell surfaces of Weston (background, panel, cursor) are planes too and have no layer in the scene file; they are named in the record, not hidden. A plane that the state file shows active but that no client of the scene explains is listed as "shell or unknown".
5. Weston's own debug output is the **second source** and is only usable if step 2.9 found it reachable. Read from source (`weston-plane-debug-source.md` §2.2 and §4): a stock Weston keeps `drm-backend` lines in an in-memory flight recorder and dumps it to `stderr` when its debug key is pressed. The line that names the final plane per view is `[repaint] view %p on <primary|overlay|cursor> plane %lu` or `[repaint] view %p using renderer composition`. The host helper `scripts/weston-debug-planes-parse.py` ([README](../scripts/weston-debug-planes-parse-README.md)) parses such text: `python3 -I scripts/weston-debug-planes-parse.py [--json] [--last] FILE`, with `--last` keeping the last complete repaint per output. If the log cannot be read without a changed unit, write "blocked by image" for this source. It is not a failure of the trial (plan §5.D).
6. **Settle the per-scene buffer modifier with one drm-backend debug frame** (read from source, [`weston-12.0.5-state-propose-source.md`](weston-12.0.5-state-propose-source.md) §9). The source note's plane predictions turn on the buffer modifier Mesa gives the gears demos, which is **not measured**: a linear buffer lands on the first Esmart plane, an AFBC-modifier buffer on a Cluster plane, and a buffer with no listed modifier anywhere means renderer. If Weston is running and the `drm-backend` debug scope is reachable, capture one frame per scene — `weston-debug drm-backend` **only if the unit already passes `--debug`**, because the debug protocol is otherwise off and turning it on needs a changed unit, which section 1 forbids; otherwise the flight-recorder dump of step 5 — and parse it with `scripts/weston-debug-planes-parse.py` from step 5. Its `view ... format:` lines and its `no free ... planes matching format ... modifier` lines settle the modifier per scene; record them per scene in the artifact directory, redacted as in section 11. If neither route is reachable, the per-scene modifier stays **not measured** and the record says the §9 predictions of the source note were conditional on it. If the board's Weston is a distro or vendor fork, the record says the source note was read for upstream only and that the fork's log strings may differ (the parser reports differing builds as unrecognised or unparsed lines, per its README, rather than mis-parsing them).
7. A scene file annotated from two agreeing dumps is the compositor column of the plan's §4 table. Write which source filled it.

If the display shows the scene and a picture is wanted, take it with the KVM resource only while this is the only plan using the board (plan §7). Otherwise write "not captured".

## 7. Stopping Weston

Stop in the reverse of the start order, only the units step 4 started:

1. Stop the scene clients (recorded process ids), then `systemctl stop weston` (and `seatd-weston` or `weston-graphical-session` only if step 4 started them).
2. Confirm: `systemctl is-active` of the three units and of `getty@tty1`, `pgrep -a weston` empty, `fuser -v /dev/dri/*` shows no holder.
3. Capture the kernel log since the start: `dmesg | tail -n +<before-count>`, redacted. A DRM error, a hang or a watchdog line is a stop condition (section 10).
4. Copy off `journalctl -u weston --no-pager` for the run, redacted. Do **not** copy a raw Weston journal or debug log into the record on the strength of `redact-weston` alone: its [README](../scripts/redact-weston-log-README.md) records the classes `redact-board-log.sh` still misses (host names in the journal prefix, user names in free text, some serial shapes). The file goes through the redaction pass of section 11 before it is kept, and is read by eye once more after it.
5. Take one more debugfs `state` file. The planes should be back on `fbcon` as in the before snapshot (observed 2026-12-14); whether a stopped Weston leaves the VT in graphics mode or the framebuffer blank is **not measured**.

The units must not be restarted just to "put them back": they were inactive when found.

## 8. The TEST_ONLY check of the advice

The kernel column of the plan's §4 table needs an atomic `TEST_ONLY` commit of the **advised** assignment. The display is free after step 7 (Weston stopped; the planes on `fbcon`).

**What the harness documents** ([`tools/drm-harness/README.md`](../tools/drm-harness/README.md), read from source): the command line is `drm-harness [OPTIONS] <SCENARIO>`; the scenario `combos` "builds layer combinations ... and reports for each whether the planner refuses it ... or whether atomic `TEST_ONLY` accepts or refuses it. Nothing is committed"; `two-planes` commits two layers. The options include `--device <PATH>` (default `/dev/dri/card0`), `--connector <NAME>`, `--profile generic|imx95`, `--seconds <N>`, `--source master|kernel-lease|dlm` (`master` needs that nothing else is master, which is the reason Weston is stopped first). The binary is built by `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` and copied to `/tmp` on the board.

**Open item, not invented here:** no documented subcommand or option of the harness takes an assignment (a scene file or a plane list) and returns its `TEST_ONLY` verdict. `combos` tests the harness's own fixed combinations, not the scenes of the trial. The README does not describe a way to hand it the advice of `trial_advise`. So the kernel column cannot be filled from the harness alone. Ways to close it, **proposals** for the item owners, none done here:

- (a) a documented harness mode that reads `trial_advise` output and runs `TEST_ONLY` on it (the harness source `tools/drm-harness/src/main.rs` is held by another plan, so it is not touched here);
- (b) the xcheck frame route: the past board runs used `scripts/liftoff-board-run.sh` with `--bin-dir`, `--frames`, `--device`, `--iterations`, `--out` (read from source in the debug runbook, §5), where every commit is `DRM_MODE_ATOMIC_TEST_ONLY` and the runner calls `scripts/display-guard.sh` itself. The `trial-scenes` item's "matching TEST_ONLY frame files" are meant for that route. Whether it tests a trial scene's **advice** is **not established**; check the runner's text before the session.

If neither is ready at the session, the kernel column stays `not measured`, and the record says why. Do not run `two-planes` or `combos` and present the result as a verdict on the advice.

When a route exists:

1. Run it with Weston stopped, with a frame or scene whose buffer sizes and formats equal the scene's (plan §5.B: the harness draws its own buffers of the same size and format, and the record states this).
2. Record, per scene and per view, the verdict and, for a refusal, the errno. The host helper `scripts/trial-table-fill.py` (planned, being added by a parallel item) is meant to put recorded verdicts into the table's last column.
3. `dmesg` line count before and after (a refusal printed nothing on this board for the five-plane AFBC case, observed 2026-12-14 in the debug runbook's cited pages; do not wait for a line).
4. A plane that `advise` assigns and the kernel refuses is a **finding for the engine's capability data** (plan §4). Report it, with the scene and the plane id, and do not fix data in the session.

## 9. Restoring every unit to its recorded state

The goal is the before snapshot of section 3, not "Weston running":

1. All of `weston`, `seatd-weston` and `weston-graphical-session` are `inactive` (as observed 2026-12-14 and 2026-12-15). **Do not start, enable, disable or mask anything to get there.** `is-enabled` of each equals the before snapshot (no command in this runbook changes it).
2. `getty@tty1` is `active` as found. If step 4.6 or the stop found it stopped, `systemctl start getty@tty1`, then confirm.
3. Any other unit that became active in step 4.4 and was inactive before is stopped. Any that was active before and was stopped by the session is started again.
4. No process of the session remains (`pgrep -a` for the client names and `weston`), no holder of `/dev/dri`, and the planes of the state file are back to the idle picture (plane 33 on `fbcon`).
5. `/tmp` on the board: remove only the entries the session added (compare the names saved in section 3). The runner's `DISPLAY-GUARD none` line, if it ran, is expected, because no display unit is active when it detects.
6. If `display-guard.sh` is used around the harness: `detect` finds no active unit with Weston stopped and `restore` of an empty state file prints `DISPLAY-GUARD none` (read from source, `display-guard-README.md`). It would start only units it recorded as active. Do not run `display-guard.sh stop` while Weston is running for the trial and then `restore`: that would start Weston again, and the unit was inactive when found.

**After snapshot and compare.** Take the same files as in section 3 into `after/`, redacted. The verdict is a comparison, not prose: `is-active`, `is-enabled`, the dependency lists, the holders of `/dev/dri`, `/tmp` names, `drm` debug parameter and the idle debugfs picture must equal the before snapshot, and the `dmesg` line count may differ only by lines the session explains. `scripts/weston-units-snapshot.sh` (planned) is meant to give this as SAME or a diff for the unit part. Until it exists, use `diff -u before/units.txt after/units.txt` and write the result, including "no difference", in the record.

If any unit is not as found and one try to correct it (stop the unit, start the getty) fails: stop, report it with the output, and do not reboot or change the unit. This has priority over finishing the trial (plan §8).

## 10. Stop conditions

Stop the run, return to step 7 and 9, and record the reason and the state reached, when any of these holds (plan §8, proposals):

- The board is held by another plan, or the lease is lost.
- The look differs from the records in a way that matters and is not understood: another holder of `/dev/dri`, a different kernel, an active Weston unit, `getty@tty1` not active.
- Weston does not become `active` after the start, or does not stop after the stop. Do not retry blindly.
- A DRM error, a hang or a watchdog reset appears in `dmesg` during the run.
- The comparison needs a forbidden change (a changed unit to turn debug output on). That scene's Weston-log source is "blocked by image".
- A scene's metadata cannot be matched to the client's real buffers. The scene is dropped.
- The plane list or format list read from the board differs from the capability data the xcheck came from. Report it, because `advise` on wrong data proves nothing.
- The lease time passes (the value is set by the farm, not here).
- `Permission denied` on the display for the harness because something else holds master: do not kill the other holder.

## 11. Scrubbing and the record

- Redact every file fetched from the board with `scripts/redact-board-log.sh` and read it once by eye. Weston journal and debug lines can carry user names, paths and socket names.
- **Redaction pass for the session logs** (read from source, [`redact-weston-log-README.md`](../scripts/redact-weston-log-README.md)): do not copy a raw Weston journal or debug log into a record on the strength of `redact-weston` alone. Pass every log fetched from the board through `sh scripts/redact-session-logs.sh --user <login> --host <name> [--host <name>] ...` with the session's host names ([README](../scripts/redact-session-logs-README.md); `--host` is repeatable, whole-word, case sensitive); `--user` is needed because a login name is a farm identifier, then remove serials and any other farm identifiers from what remains by eye and by hand, since the `redact-weston` README lists the host, user and serial classes it still misses. Run `sh scripts/check-no-farm-ids.sh <file>` on each redacted file **last**, after the pass, not before.
- Run on the record and on the artifact directory: `sh scripts/check-no-farm-ids.sh <file>` for each file, `sh scripts/check-doc-tags.sh <record>`, `sh scripts/check-doc-links.sh`.
- The record follows plan §6: commit, Weston version and kernel (each from the board with the date), capability data and whether it equals the repository's, per scene the scene file, both state dumps, the §4 table and the TEST_ONLY result, the commands with `<board>` as the only host placeholder and their exit statuses, the before and after snapshot and their compare, and everything not done as **not measured**. If the session ran the blocked-by-image path of section 4, the record says "Weston blocked by image", cites [`wp5-nanopc-t6-compositor-request.md`](wp5-nanopc-t6-compositor-request.md), and still carries the advice and the kernel's TEST_ONLY verdict per scene; the Weston column is then blocked, not empty. The host helpers for the record skeleton and its structural check (`scripts/wp5-trial-record-skeleton.sh` and `scripts/check-wp5-trial-record.sh`, both planned, being added by parallel items) are meant to produce and check that shape.
- Adding the record to `docs/wp5-evidence-index.md` is the job of the item `evidence-index`, not of the board session.

## 12. Not measured (collected)

- The Weston version on the board and whether its unit passes any debug option.
- Dependencies and conflicts of the three Weston units and `getty@tty1`; check with `systemctl list-dependencies` on the board.
- Which clients are installed and which modifiers their buffers carry.
- Whether Weston's flight-recorder dump is reachable on this board.
- Any way to run `TEST_ONLY` on an arbitrary assignment with the documented harness (open item of section 8).
- Everything about timing, power and image quality.
