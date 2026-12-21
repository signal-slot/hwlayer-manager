# WP5 compositor trial on the Armadillo-X2 (i.MX 8M Plus, LCDIF): board-session runbook

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This is a **step list for a later board session**. Written 2026-12-20 on the host. **Nothing in it was run for this page.** It claims no result and no M1, M2 or M3 milestone. It is §5.B of [`wp5-compositor-trial-plan.md`](wp5-compositor-trial-plan.md) rewritten for this board, with §5.D (how Weston's assignment is read), §6 (evidence), §7 (board-sharing rules) and §8 (stop conditions) applied. It follows the section order of [`wp5-trial-runbook-nanopc-t6.md`](wp5-trial-runbook-nanopc-t6.md) and [`wp5-trial-runbook-imx95.md`](wp5-trial-runbook-imx95.md). The tools are used as [`wp5-trial-tools.md`](wp5-trial-tools.md) lists them.

Tags: **observed YYYY-MM-DD** (copied from a dated record, source doc named), **read from source** (a repository file or a Weston source line, named), **inferred**, **proposal**, **not measured**. Statements about board state are copies from the cited doc and its date; they are not re-checked here and may be stale. Differences between Weston and `advise` are expected and are reported, not graded (plan §1).

`<board>` is the only host placeholder: the ssh destination the farm lease gives for the run. No address, host name, user, serial path or credential goes into any file, log or commit.

**What is different on this board.**

- **Weston is not a unit.** The board runs OpenRC; there is no Weston service, no seat daemon on the host and no Wayland library on the host. Weston lives only inside the container image `localhost/at-debian-image` (observed 2026-12-19, `wp5-compositor-scout-x2-2026-12-19.md`). So the trial starts a **new container**, which the scout says needs the farm owner's decision (it is not an existing unit). Section 4 makes that decision a precondition; without it the run is the blocked-by-image path.
- **The display has one plane per CRTC.** `imx-drm` exposes two planes, one primary per CRTC, no overlay and no cursor (observed 2026-11-28, [`imx8mp-x2-board.md`](imx8mp-x2-board.md)). Weston has no overlay to give any view, so every view of every scene is expected on the renderer, and `advise` composes into the one primary. This is **inferred** from the plane count; the trial reads what Weston really does.
- **debugfs is not mounted** on the board (observed 2026-12-19, scout). The DRM state dump may therefore be unreadable; section 2.7 and section 6 handle that.
- **The board is shared** with other projects' kexec runs (the `/tmp/yakogl-kexec` directory is another project's, observed 2026-12-14, [`armadillo-x2-crtc-preflight-2026-12-14.md`](armadillo-x2-crtc-preflight-2026-12-14.md)). Nothing of it is touched.

**Weston version.** The scout read **14.0.2+imx-3** (`weston` and `libweston-14-0` dpkg versions in the image archive, `seatd` 0.9.1-1), observed 2026-12-19; that it is the version of the loaded image is **inferred**. It is the NXP i.MX fork, whose `state-propose.c` may differ from upstream 14.0.2 (scout: not read). The source note for it is `weston-12.0.5-x2-state-propose-notes.md`, being written by a parallel item (the file does not exist yet, so it is not linked); read its README-level claims at the session, not from this page. The plan's own source reads are for upstream 12.0.5. `weston --version` inside the container (step 2.2) decides which source is relevant; if it prints another version, continue the observation only and draw no conclusion about `state-propose.c` (plan §8).

## 0. What is known, and what is not

| Fact | Tag | Source |
|---|---|---|
| Alpine Linux v3.24.1, Armadillo Base OS, kernel `6.12.105-0-at` aarch64, OpenRC | observed 2026-12-19 | scout |
| Host has no `weston`, no `seatd`, no weston-* client; only `podman` is on the path | observed 2026-12-19 | scout |
| Containers `slint-home-automation` (Exited 0) and `slint-launcher` (Exited 143), both image `localhost/at-debian-image:latest`; `slint-launcher` is a Slint compositor (not Weston) with `/dev/dri` and `/dev/galcore`, `set_autostart no` | observed 2026-12-19 | scout |
| Images `at-debian-image` `latest` and `v2.1.0` share ID `b6c91d5f5e6d` (322 MB); `v1.1.0` is `d833c90fb97c` (Weston 9.0.0-5) | observed 2026-12-19 | scout |
| `v2.1.0` ships `weston` 14.0.2+imx-3, `drm-backend.so`, `gl-renderer.so`, `g2d-renderer.so`, and the clients `weston-simple-egl`, `weston-simple-dmabuf-egl`, `weston-simple-shm`, `weston-terminal`, `weston-debug` (and others; the list was cut to those paths) | observed 2026-12-19 | scout |
| No compositor process runs; no process holds `/dev/dri/card0` (GPU, `mix_gpu_ml`), `card1` (display subsystem) or `renderD128` | observed 2026-12-19 | scout |
| `card1` = `imx-drm` 1.0.0, CRTC 34 (LCDIF2, LVDS) and CRTC 37 (LCDIF3, HDMI), 2 primary planes, no overlay, no cursor, zpos immutable `0..=0`, no `IN_FORMATS`, `DRM_CAP_ADDFB2_MODIFIERS` 0; `card0` is `galcore` (`vivante`) and refuses KMS queries with `EOPNOTSUPP` | observed 2026-11-28 | [`imx8mp-x2-board.md`](imx8mp-x2-board.md) |
| `HDMI-A-1` connected 1920x1080 on 2026-11-28 and on 2026-12-19; the HDMI no-sink case (no sink connected) was observed on 2026-12-13 | observed 2026-11-28, 2026-12-19, 2026-12-13 | scout, [`armadillo-x2-hdmi-no-sink-2026-12-13.md`](armadillo-x2-hdmi-no-sink-2026-12-13.md) |
| debugfs not mounted (`/sys/kernel/debug/dri` absent); uid 0 over ssh, no `sudo` | observed 2026-12-19 | scout |
| The exact `podman run` / container conf of `slint-launcher` (devices, Vivante userspace volume, network, user) | not measured, read it on the board in step 2.4 | scout names its shape only |
| What a Weston started in a container does on `card1` (mode, whether it needs a seat or libseat to open the device, whether the Vivante userspace gives it an EGL context) | not measured | steps 4 and 5 |
| Whether `weston --version` prints `14.0.2` | not measured | step 2.2 |
| Whether a debug scope of Weston is reachable (`--debug`, `weston-debug`, flight recorder) | not measured | step 2.8 |

## 1. Rules for the session

Copied from plan §7 and applied to this board.

- Board: the X2 resource only, for as short a time as the steps need. The KVM resource is for a picture only if a scene is really shown on a connected sink; a sink-less HDMI is the 2026-12-13 case, then write "not captured". Console and power are for recovery only. No ssh to any other machine of the farm.
- Short lease: prepare the scene files, the capability xcheck, the `advise` tables and the host tools first (plan §5.A). If the board is busy or another project's kexec run is on it (`/tmp/yakogl-kexec` present and a run in progress is **not** the same as the directory being left over; look at processes), report "not run"; do not interrupt another plan.
- Files on the board only under `/tmp`; remove only what the session added. Do not remove `/tmp/yakogl-kexec`.
- **No image change.** No package installed, no `apk add`, no change inside `/etc`, no OpenRC service added or enabled (`rc-update`), no `set_autostart yes`, no change to the existing containers' conf files, no `podman pull`, `podman load`, `podman build` or `podman rmi`, no image tag change, no reboot unless the run broke the board and the lease rules allow it.
- **The one allowed addition** is a **temporary** container, created with `podman run` (or a conf file under `/tmp`, not under the persistent conf directory) from the existing local image `localhost/at-debian-image:latest`, with a fixed name `wp5-weston` (chosen here; any free name is fine), **removed at the end** (`podman rm -f`). It is not set to autostart. Whether the farm owner allows even this is the precondition of section 4; this runbook does not decide it.
- Weston is started with the options the trial needs for **its own run in the container** (backend `drm`, the connector's output, a log). It is not the board's configuration, because the board has none. Options that only turn on logging are allowed here, since nothing existing is being changed; this differs from the unit-based boards, where `--debug` needed a changed unit.
- The login comes from the lease. Pass every file fetched from the board through `scripts/redact-board-log.sh` before it is kept.
- The Verdin AM62P and the STM32MP257F-DK are not used. If a later run touches the AM62P, the farm rule applies: put it back on the Torizon boot chain and confirm over ssh that Torizon is up before the task ends.

## 2. Read-only look (nothing started, nothing stopped)

Run each command on the board over ssh to `<board>`; keep the output as `look-*.txt` in the host's artifact directory of the session. Nothing in this section starts a container, so `weston --version` is run in step 2.2 only after step 2.4 and only if the precondition of section 4 holds; the other steps run first.

1. Identity: `uname -r` (compare with `6.12.105-0-at`), `cat /etc/os-release`, `cat /etc/atmark-release`, `id -u` (must be 0), `date -u`.
2. Weston version, **inside the container**: `weston --version` is not available on the host (observed 2026-12-19). Two ways, in this order:
   - Without starting anything: read the dpkg status of the image as the scout did (`tar` over the image archive under `/var/app/volumes/`, streaming, nothing extracted). This gives the package version only.
   - With the temporary container of section 4 (only after the precondition): `podman run --rm <the device and volume options of step 2.4> localhost/at-debian-image:latest weston --version`. This is the first container start; it runs no compositor, but it opens nothing on `/dev/dri` if the options of section 4 are not given, so use `podman run --rm localhost/at-debian-image:latest weston --version` **without** any device. Also `weston --help | head -60` and `ls /usr/bin | grep weston`, same way.
   Record the version string and compare with `14.0.2+imx-3` (scout) and with the version the source note for this board read.
3. Services and containers, read only: `rc-status -a`, `rc-service -l | grep -iE 'weston|seat|wayland|podman'` (expected: none for weston, seat and wayland, observed 2026-12-19), `podman ps -a --format '{{.Names}} {{.Image}} {{.Status}}'`, `podman images --format '{{.Repository}}:{{.Tag}} {{.ID}} {{.Size}}'`, `podman volume ls`. `sh scripts/x2-display-state.sh snapshot FILE` takes the unit/container/holder part as one file (see section 3).
4. The reference container conf, read only: the conf of `slint-launcher` (Armadillo Base OS keeps container confs under `/etc/atmark/containers/` with `set_autostart` and `add_devices`, `add_volumes`, `add_args` lines; the location and key names are **not measured** here, read them from the board: `ls /etc/atmark/containers/`, `cat` of the launcher's conf) and `podman inspect slint-launcher --format '{{json .HostConfig}}'` for devices, binds, network mode and user. Write down, as the shape the trial container copies: `/dev/dri`, `/dev/galcore`, the **Vivante userspace volume** (its host path and mount target come from this read, not from this page), host network, and whatever else the launcher needs to open `card1`. Compare it with the scout's description; a difference is recorded.
5. Who holds the display: `fuser -v /dev/dri/* 2>&1` (or the `/proc/[0-9]*/fd` scan used by the scout) and `podman ps` for a running container. Expected: no holder and no running container (observed 2026-12-19). A holder is a stop condition (section 10).
6. KMS, read only: `ls -l /dev/dri`, `ls /sys/class/drm`, and per connector the `status`, `enabled` and `modes` files (`card1-HDMI-A-1`, `card1-LVDS-1`). Expected: HDMI-A-1 connected at 1920x1080 (observed 2026-12-19) and LVDS-1 disconnected; the sink may be missing (2026-12-13 case): record what is there. **The plane list** comes from the capability data the xcheck was made from (step 2.7 of the host side, below), and from debugfs if readable (step 2.7).
7. debugfs, read only: `mount | grep -c debugfs`, `ls /sys/kernel/debug/dri 2>&1`. Observed 2026-12-19: not mounted. If it is not mounted now either, **do not mount it**: that is a change to the board (an unmounted debugfs is how the image is found). Then the kernel-side state dump has no source on this board and the dump steps of section 6 are "blocked by image", unless the farm owner allowed `mount -t debugfs none /sys/kernel/debug` for the session, in which case it is a **second** precondition, written in the record, undone in step 9 with `umount /sys/kernel/debug`, and its before/after state is part of the snapshot. If it is readable, `cat /sys/kernel/debug/dri/<N>/state` once to a file under `/tmp`, where `<N>` is the `imx-drm` node (read `/sys/kernel/debug/dri/*/name`; do not assume it is the number of `/dev/dri/card1`), and copy it off. Expected: the idle picture, whatever fbcon or nothing holds.
   Cross-check the plane list read here (2 planes: one primary on CRTC 34, one on CRTC 37) with the recorded capability data of the item `x2-scenes` (an `imx8mp-x2*.xcheck` under `crates/composition-fake/tests/data/trial-scenes/`). A mismatch is a stop condition (section 10).
8. Weston log source: decide which of the two sources of plane assignment is reachable. (a) Weston's own `drm-backend` debug scope: Weston started with `--debug` serves the `weston-debug` protocol, and `weston-debug drm-backend` (a client in the image) subscribes; with `--log=<file>` and the `-l` / `--logger-scopes` option of this Weston build, the scope text goes into the file (read from source for upstream 12.0.5 in [`weston-plane-debug-source.md`](weston-plane-debug-source.md) §2 and §5; **whether the option names and the `--debug` / `weston-debug` route are the same in the 14.0.2+imx-3 fork is not measured**, so read `weston --help` of step 2.2). (b) The flight recorder, dumped with the debug key, needs an input device, which this headless run most likely lacks (**not measured**). Pick (a) if the help text shows it. Whichever is reachable, the parser of section 6 reads it.
9. Clients, installed only, inside the image: `podman run --rm localhost/at-debian-image:latest sh -c 'command -v weston-simple-shm weston-simple-egl weston-simple-dmabuf-egl weston-simple-dmabuf-feedback weston-terminal weston-debug'` (no device given). Only an installed client can be a scene (plan §5.B.3). Nothing is installed to fill a gap. The candidates and their buffers are in [`wp5-trial-scenes-source.md`](wp5-trial-scenes-source.md) §2, read from source at upstream `12.0.5`; the NXP fork may differ.

## 3. Before snapshot

Take it before anything is created, as one directory on the host (`before/`), with every file redacted:

- `sh scripts/x2-display-state.sh snapshot before/display-state.txt` (copy the script to `/tmp` on the board, run it there, copy the file off, remove the script). It records the active matching units, the **running** containers, the DRI holders, the kernel release and the boot id; it never stops or starts anything ([`x2-display-state-README.md`](../scripts/x2-display-state-README.md), read from source). The host helper `scripts/weston-units-snapshot.sh` is built for systemd units and is **not** used here (inferred from its README: unit properties through `systemctl`; the board has none).
- `rc-status -a` and `podman ps -a --format '{{.Names}} {{.Image}} {{.Status}}'` and `podman images` and `podman volume ls`, as text. The `started HH:MM:SS` of services may shift with the board's clock stepping (observed 2026-12-19, scout); compare states, not times.
- The conf directory of the containers: `ls -l --time-style=+%s` and `sha256sum` of every file in it (the run must not change one byte).
- `dmesg | wc -l` and `tail -n 20` of `dmesg`; `ls -A /tmp | wc -l` and the names; `cat /proc/sys/kernel/printk`; `mount | grep -c debugfs`; `cat /sys/module/drm/parameters/debug` (not measured).
- The state of the connector files of step 2.6, as text.

This is the **reference for the restore check**. "As found" is: the same running containers (none), the same set of stopped containers with the same `Exited` states, the same images and volumes, no new OpenRC service, no holder of `/dev/dri`, the same conf files byte for byte, debugfs mounted as found.

## 4. The container to start

**Precondition (not decided here).** A Weston container is a new object on the board. The scout states that this needs the farm owner's decision. If the lease or a note of the owner does not say that a temporary container from the existing image is allowed, **do not run sections 5 to 7**: take the **blocked-by-image path**. The record then says "Weston blocked by image", cites `wp5-compositor-scout-x2-2026-12-19.md`, and still carries the advice of `trial_advise` and the kernel's TEST_ONLY verdict per scene (section 8). Sections 3 and 9 still run: nothing is started, the restore check only confirms the board is as found.

With the precondition:

1. Build the command from the read of step 2.4, not from memory. The **shape** (from the scout; every value is read on the board): the image `localhost/at-debian-image:latest` (it equals `:v2.1.0`, observed 2026-12-19); devices `/dev/dri` and `/dev/galcore`; the Vivante userspace volume; host network. A seat: Weston's drm backend wants a seat session (libseat); the image carries `seatd` 0.9.1-1 (scout), so the container command is a small `sh -c` that starts `seatd` first and then Weston (**inferred** from the package list and the backend's need; **not measured**): `seatd -g video &` then `weston --backend=drm-backend.so --seat=seat0 --drm-device=card1 ...`. Weston's option names are checked against `weston --help` of step 2.2; if they differ, the help wins. If Weston can run without a seat (for example with a `--backend` variant that takes the device directly), that is recorded, and it is still the container's own command, not the board's.
2. The environment: a `XDG_RUNTIME_DIR` inside the container (a `tmpfs` or a directory in the container's own `/run`, mode 0700), a `--socket=<name>` (a name chosen by the run; no host name or user in it), and the log: `--log=/tmp/weston.log` inside the container and `podman cp` to the host afterwards, **or** the container's stdout (`podman logs`). With the options of step 2.8 for the `drm-backend` scope. No `--idle-time=0` change is needed for a short run; keep Weston's own default and record it.
3. Name the container `wp5-weston`, run it detached (`-d`), **not** `--restart` anything, no `--rm` so that `podman logs` works after a crash (it is removed in step 9), and no conf file in the persistent directory.
4. Start it. Note: `podman ps` shows it `Up`, `pgrep -a weston` on the host shows the Weston process (the container shares the host's process table view through `ps`; **not measured**), `fuser -v /dev/dri/card1` shows its holder, and the log shows a mode set on `HDMI-A-1`.
5. Stop condition: Weston not up within 15 seconds (the log shows an error, or the container exited). Do not retry blindly: `podman logs wp5-weston` redacted, then step 9. Typical first causes are a seat error, an EGL/Vivante initialisation error (the `galcore` device or the userspace volume missing) and a mode-set error on a connector with no sink; the record names which one, **not guessed here**.
6. Also note whether Weston chose the GL renderer or the pixman renderer (the log says so), and whether it used `g2d-renderer` (the NXP G2D path is in the image, observed 2026-12-19). It decides how to read the scenes: with no overlay plane every view is on the renderer anyway; a G2D path would be a finding about the fork, not about the plane assignment.

## 5. Driving the scenes (installed clients only)

For each scene of the item `x2-scenes` (files `crates/composition-fake/tests/data/trial-scenes/imx8mp-x2-*.scene`, with their `imx8mp-x2*.xcheck`; their names and contents belong to that item, read them at the session), with Weston running in the container:

1. Clients run **inside the same container**, through `podman exec wp5-weston ...` with the same `XDG_RUNTIME_DIR` and `WAYLAND_DISPLAY=<socket>`, in the background, output to a file inside the container. This keeps every client's buffer allocation on the same Vivante userspace as Weston. Keep the client pids for the stop step.
2. Start the clients of the scene with the flags the scene file names (flags and buffer facts: `wp5-trial-scenes-source.md` §2 and §3).
3. **Check the buffers against the scene file** before dumping. The scene's size and format must match what the client really allocated (plan §5.A.4). Weston's debug output prints each view's buffer (read from source, `weston-plane-debug-source.md` §4), and the state dump has `fb` size and format per plane. If they differ, the scene is dropped, not corrected by guessing. On this board a Vivante `weston-simple-egl` or `weston-simple-dmabuf-egl` buffer may carry a vendor modifier, or be a wl_shm-like linear buffer: whatever it is, the record says it; the capability data has no `IN_FORMATS`, so the advice sees linear only (observed 2026-11-28).
4. `weston-simple-dmabuf-feedback` runs only 3 seconds (read from source, `wp5-trial-scenes-source.md` §2.3), too short for two dumps. Drop it unless it is restarted between the dumps; then the dumps are two runs and the record says so.
5. `weston-terminal` forks a shell on a pty. It does not read stdin of the session; nothing is typed into it.
6. Wait until the scene is stable: a few seconds with no change. Then section 6.

Between scenes, stop the previous scene's clients (`kill` the recorded pids only) before starting the next. Do not stop Weston between scenes.

## 6. Dumping the state twice, and reading Weston's assignment

For each scene, with Weston running:

1. **Kernel dump, twice.** If debugfs is readable (step 2.7): copy `/sys/kernel/debug/dri/<N>/state` twice, a few seconds apart, to `/tmp/state-<scene>-1.txt` and `/tmp/state-<scene>-2.txt`, and copy both off, redacted (buffer addresses replaced by `<redacted>`). If debugfs is not readable: **the kernel dump source is "blocked by image" for the record**, the scene's compositor column is then filled from Weston's debug output alone (step 6.5), and the record says that the second, independent source is absent. Do not mount debugfs for this unless the owner's second precondition of step 2.7 holds.
2. `python3 -I scripts/drm-state-assign.py --diff A B` prints `AGREE: ...` (exit 0) or `DISAGREE: ...` (exit 1); exit 2 is an input error ([`drm-state-assign-README.md`](../scripts/drm-state-assign-README.md), read from source). **Keep the scene only if the two dumps agree.** On `DISAGREE`, wait and take a new pair once; if it disagrees again, report the scene as unstable and drop it. Weston changes its framebuffer id on every repaint; the check ignores fb ids and addresses (read from source).
3. `python3 -I scripts/drm-state-assign.py DUMP` prints the plane table. `python3 -I scripts/trial-scene-annotate.py SCENE DUMP_A DUMP_B --crtc 37` writes the `compositor=plane:<id>|renderer` fields of the scene file from two agreeing dumps (read from source, [`trial-scene-annotate-README.md`](../scripts/trial-scene-annotate-README.md)); pass `--crtc 37` for the HDMI output (CRTC 37 is LCDIF3 to HDMI, observed 2026-11-28; use the output id the scene file names if it says otherwise). Exit codes: 0 annotated, 1 the dumps disagree, 2 input error, 3 an ambiguous match. With one primary plane only, an annotated `plane:<id>` can be Weston's composed framebuffer rather than a client's own buffer: the record says which (the fb size and format of the plane against the client's).
4. Views map to planes through size, format and destination rectangle. Weston's shell surfaces (background, panel, clock, if the image's shell is loaded) are views too; they are named in the record, not hidden. A plane active that no client explains is "shell or unknown".
5. **Weston's own assignment, second source.** The log of step 2.8 route (a) is saved to the host (`podman logs wp5-weston > weston-<scene>.log`, or `podman cp` of the log file), redacted by the pass of section 11, and parsed: `python3 -I scripts/weston-debug-planes-parse.py --json --last FILE` (and without `--json` for the text). `--last` keeps the last complete repaint of each output, which is the assignment in force after the scene settled ([`weston-debug-planes-parse-README.md`](../scripts/weston-debug-planes-parse-README.md); [`wp5-trial-tools.md`](wp5-trial-tools.md) §7). Output per view: `plane <id> (<type>)`, `renderer` or `not-placed`, with reason lines (`not-assigning`, `ignoring`, `test-failed`). **Check the exit status**: 0 at least one drm-backend line recognised, 1 none recognised, 2 unreadable file. Exit 1 on a log that has other lines means the fork or the scope text differs: do not treat it as "no placement"; record it as unparsed and quote the stderr note about `unparsed_tag_lines` (the signal to re-read `state-propose.c` for this build). The synthetic fixtures of the parser are not evidence for this fork (`wp5-trial-tools.md` §7). Take one capture **per scene** so that a log line cannot be mistaken for the previous scene's: start the capture after the scene is stable, read `weston-debug drm-backend` (or the log) for a few repaints, keep the last.
6. Weston logs its intent; a commit may fail afterwards (`weston-plane-debug-source.md` §5.4). Where the kernel dump and the log differ, report both.
7. The scene annotated from the dumps (or from the log alone when debugfs is blocked) is the compositor column of the plan's §4 table. Write which source filled it, per scene.

If a picture is wanted, take it with the KVM resource only while this is the only plan using the board and a sink is connected (step 2.6). Otherwise write "not captured".

## 7. Stopping Weston

1. Stop the scene clients (recorded pids), then `podman stop -t 5 wp5-weston`. Before it is removed, `podman logs wp5-weston` once more, redacted, as the whole-run log.
2. Confirm: `podman ps` shows no running container, `fuser -v /dev/dri/*` shows no holder, `pgrep -a weston` and `pgrep -a seatd` are empty. If `podman stop` does not end it, `podman kill wp5-weston` once; if a process is still there, stop and go to section 10.
3. Capture the kernel log since the start: `dmesg | tail -n +<before-count>`, redacted. A DRM error, a hang or a watchdog line is a stop condition (section 10).
4. One more debugfs `state` file if readable (the idle picture after Weston; what the planes show after Weston is **not measured**).
5. Do **not** remove the container yet if something has to be read from it; remove it in section 9.

## 8. The TEST_ONLY check of the advice

The kernel column of the plan's §4 table needs an atomic `TEST_ONLY` commit of the **advised** assignment, with the display free (section 7: container stopped, no holder). On the blocked-by-image path the display is free from the start.

**The tool.** `tools/liftoff-crosscheck` in `real` mode (read from source, [`tools/liftoff-crosscheck/README.md`](../tools/liftoff-crosscheck/README.md), "Real device"): `liftoff-crosscheck real <frames.xcheck> --device /dev/dri/cardN [--liftoff <driver output file>] [--iterations N] --out <result file>`. It runs `composition_core::advise` with the device's `TEST_ONLY` check as the callback, **commits nothing**, needs DRM master (hence the display must be free), and reports per frame `advise=accept` or the refusals with errno names, `advise_candidates`, `advise_checks`, `advise_planes`. The NanoPC-T6 trial used it through `scripts/liftoff-board-run.sh --device ... --iterations 10` (observed 2026-12-19, [`wp5-trial-nanopc-t6-2026-12-19.md`](wp5-trial-nanopc-t6-2026-12-19.md)), with the frame files of the item `trial-scenes`.

**Which frames, which device.**

- Frames: the TEST_ONLY frame files that the item `x2-scenes` makes for the X2 (matching the scenes, as `rk3588-*.frames.xcheck` match the RK3588 scenes). If they do not exist at the session, the kernel column stays `not measured` and the record says why. Do not use a frame file of another board.
- Device: **`/dev/dri/card1`** (the `imx-drm` display card), not `card0` (the GPU, which answers KMS queries with `EOPNOTSUPP`, observed 2026-11-28). The output is the connector `HDMI-A-1`. `liftoff-board-run.sh` defaults may say `card0`: pass `--device /dev/dri/card1` explicitly.
- Binary: static aarch64 musl, built on the host with `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml` (as the NanoPC-T6 record did), copied to `/tmp` on the board. The libliftoff C driver comes from `tools/liftoff-crosscheck/build-liftoff-aarch64.sh` if the record wants the libliftoff leg (supplementary, not part of the kernel column).
- **No `--display-unit`**: that option and `scripts/display-guard.sh` act on systemd units, and this board has none for display (OpenRC; inferred from the scout). The "stop the compositor" step is section 7 of this runbook, done by hand, and the display is free when the runner starts. If the runner insists on a unit, run it as the NanoPC-T6 session did without `--display-unit` (observed 2026-12-19).
- Read the runner's text at the session for the exact options; this page quotes its option names from its source only (`--bin-dir`, `--frames`, `--device`, `--iterations`, `--out`).

**What the harness cannot do.** `tools/drm-harness` documents no mode that takes an assignment and returns its `TEST_ONLY` verdict; do not run `two-planes` or `combos` and present the result as a verdict on the advice (as in the other two runbooks). The harness's `--source master|kernel-lease` options exist, but a kernel lease on `imx-drm` is **not measured** (see [`imx8mp-x2-scenarios-runbook.md`](imx8mp-x2-scenarios-runbook.md)).

When the route exists:

1. Run it with the display free, with frames whose buffer sizes and formats equal the scene's (plan §5.B: the tool draws its own dumb buffers of the same size and format; the record states this, and that these are not Weston's real Vivante buffers).
2. Per scene and view record the verdict and, for a refusal, the errno. Put the recorded verdicts into the table's last column with `python3 -I scripts/trial-table-fill.py TABLE VERDICTS`, where `TABLE` is `trial_advise` stdout for the scene and `VERDICTS` has one line per scene: `scene <name> accepted` or `scene <name> refused errno=<NAME> [plane=<id> ...]` ([`trial-table-fill-README.md`](../scripts/trial-table-fill-README.md)). Exit 1 is a scene name mismatch, 2 an unreadable or malformed file or an already filled row.
3. `dmesg` line count before and after.
4. A plane that `advise` assigns and the kernel refuses is a **finding for the engine's capability data** (plan §4). With one primary plane per CRTC, expect advice on a single plane plus composition; a refusal on the primary is surprising and goes in the record with the scene and plane id. Do not fix data in the session.
5. The display must not be left in a half state: the tool commits nothing, so nothing needs undoing on the display itself (read from source).

The advice itself comes from the host: `cargo run -p composition-fake --example trial_advise -- crates/composition-fake/tests/data/trial-scenes/<imx8mp-x2-xcheck> <scene>` (add `--no-compose` for the table without composition; the default allows it), run before the session, for every scene ([`wp5-trial-advise.md`](wp5-trial-advise.md); its kernel column reads `not measured` until step 2 above fills it). `cargo test -p composition-fake --test trial_scenes_all` checks that every committed scene still renders ([`wp5-trial-tools.md`](wp5-trial-tools.md) §3).

## 9. Restoring the board to the recorded state

The goal is the before snapshot of section 3. Nothing was installed and nothing was enabled, so the restore is **removing the temporary container and the session's files**, then comparing.

1. `podman rm -f wp5-weston` (only this name). If the session mounted debugfs under the owner's second precondition, `umount /sys/kernel/debug` now. Do not run `podman system prune`, `podman image prune` or `podman volume prune`; they can remove other people's objects.
2. The existing containers `slint-home-automation` and `slint-launcher` are in the state of the before snapshot (`Exited`, same exit codes), **not started**: they were not running when found (observed 2026-12-19), so "putting them back" means not touching them. Do not start them to "check". If the session stopped something that was running (a surprise of step 2.5), start it again as found and record it.
3. No OpenRC service was changed; `rc-status -a` equals the before text apart from clock times. No file in the container conf directory changed (hash compare against the before list).
4. No process of the session remains (`pgrep -a` for `weston`, `seatd`, the client names, the runner binary), no holder of `/dev/dri/*`.
5. `/tmp` on the board: remove only the entries the session added (compare the names saved in section 3) with `scripts/x2-board-cleanup.sh`, a manifest of the exact paths and `--dry-run` first ([`x2-board-cleanup-README.md`](../scripts/x2-board-cleanup-README.md): it removes only regular files strictly under `/tmp/`; a directory the session created, such as the runner's, is removed by name by hand). Do not touch `/tmp/yakogl-kexec`.
6. The display: with the container gone the connector is as after Weston; whether it returns to its pre-run picture is **not measured**. Do not run a modeset to force it.

**After snapshot and compare.** Take the same files as in section 3 into `after/`, redacted. The verdict is a comparison: `sh scripts/x2-display-state.sh compare before/display-state.txt after/display-state.txt` prints the differing lines and `SAME` (exit 0) or `DIFFERENT` (exit 1); `diff -u` of the other before/after text files; the `dmesg` line count may differ only by lines the session explains. Write the result, including "no difference", in the record.

If a container or file is not as found and one try to correct it (remove the container, remove the file) fails: stop, report it with the output, and do not reboot or change any existing object. This has priority over finishing the trial (plan §8).

## 10. Stop conditions

Stop the run, return to sections 7 and 9, and record the reason and the state reached, when any of these holds (plan §8, proposals):

- The board is held by another plan, a kexec run of another project is in progress, or the lease is lost.
- The farm owner's decision about a temporary container (section 4) is missing: take the blocked-by-image path, do not start anything.
- The look differs from the records in a way that matters and is not understood: a holder of `/dev/dri`, a running container, a different kernel, a Weston or seat process on the host, `card1` not `imx-drm`.
- `weston --version` is not `14.0.2` and the changed version leaves the source note without a basis: continue the observation only; draw no conclusion about `state-propose.c`.
- Weston does not come up in 15 seconds, or the container does not stop. Do not retry blindly.
- A DRM error, a hang or a watchdog reset appears in `dmesg` during the run.
- The comparison needs a change that section 1 forbids (a package, a persistent container conf, a mount of debugfs without the owner's second precondition). That source is "blocked by image".
- A scene's metadata cannot be matched to the client's real buffers. The scene is dropped.
- The plane list or format list read from the board differs from the capability data the xcheck came from. Report it: `advise` on wrong data proves nothing.
- The lease time passes (set by the farm, not here).
- `Permission denied` on the display for the runner because something else holds master: do not kill the other holder.

## 11. Scrubbing and the record

- Redact every file fetched from the board with `scripts/redact-board-log.sh` and read it once by eye. Container logs, `podman inspect` output and Weston logs can carry user names, host names, volume paths, socket names and container ids.
- **Redaction pass for the session logs** (read from source, [`redact-weston-log-README.md`](../scripts/redact-weston-log-README.md)): do not copy a raw Weston log into a record on the strength of `redact-board-log.sh` alone; it still misses host names in a journal-style prefix, user names in free text and some serial shapes. Pass every log through `sh scripts/redact-session-logs.sh --host <name> [--host <name>] --user <login> ...` with the session's host names and the login the lease gave for this board ([README](../scripts/redact-session-logs-README.md); **options before paths**, `--host` repeatable; `--user` replaces the login as a whole word and rewrites a `/home/<login>/` path prefix to `/home/<user>/`; both are case sensitive). `<login>` is a placeholder for the session only and goes into no file, log or commit; without `--user` the script falls back to `$USER` and skips the step when that is unset, so pass it. Then read each redacted file by eye. Run `sh scripts/check-no-farm-ids.sh <file>` on each redacted file **last**.
- The record is `docs/wp5-trial-x2-<YYYY-MM-DD>.md`. Its skeleton comes from `python3 -I scripts/wp5-trial-page-skeleton.py --board x2 --date <YYYY-MM-DD> --scene <name> ...` (one `--scene` per scene; `--blocked-by-image` for the short form, which does not combine with `--scene`; exit 2 on a date that is not a real calendar date). Check its structure with `sh scripts/check-wp5-trial-record.sh docs/wp5-trial-x2-<YYYY-MM-DD>.md` (exit 0 clean, 1 a failure printed as `FAIL <file>: <reason>`, 2 missing file). **Mind the checker's filename rule:** it reads `docs/wp5-trial-<board>-<YYYY-MM-DD>.md`; run it once and, if it rejects the board slug, quote the output in the record and report it, instead of renaming the record. The checker does the layout only: the exact §4 table header, 5-cell rows, no `not measured` in the last cell unless the section says `TEST_ONLY not run`, a `Weston <major>.<minor>` line, `dumps agree` or `dumps differ`, a units section with `SAME` or an explicit diff (for this board the section holds the container and service compare of section 9, which says `SAME`), and, for the blocked-by-image form, a heading with read-only look or observed and no §4 table.
- Run on the record and on the artifact directory: `sh scripts/check-no-farm-ids.sh <file>` for each file, `sh scripts/check-doc-tags.sh <record>`, `sh scripts/check-doc-links.sh`.
- The record follows plan §6: commit, Weston version and kernel (each from the board with the date), the image id, capability data and whether it equals the repository's, per scene the scene file, both state dumps (or "blocked by image: debugfs not mounted"), the §4 table and the TEST_ONLY result, the commands with `<board>` as the only host placeholder and their exit statuses, the before and after snapshot and their compare, and everything not done as **not measured**. State, as plan §5.B requires: the tool draws its own buffers, so the kernel column checks the *advice on the compositor's buffer metadata*, with dumb buffers of the same size and format, not Weston's Vivante buffers. State the container's exact command (devices, volume, network, the Weston options) without paths that identify the farm.
- Adding the record to `docs/wp5-evidence-index.md` is not part of the board session.

## 12. Not measured (collected)

- Whether the farm owner allows a temporary container from the existing image (a precondition, not a measurement).
- The version printed by `weston --version` in the container (last observed from the dpkg status only: 14.0.2+imx-3), and what the fork's `state-propose.c` does.
- The container's device, volume and seat needs, read from the `slint-launcher` conf and `podman inspect` at the session; whether Weston starts on `card1` with them.
- Which clients of the image run on the Vivante stack and which modifiers their buffers carry.
- Whether debugfs can be read at all (not mounted on 2026-12-19), and so the independent kernel dump.
- Whether Weston's debug scope is reachable and its option names in this fork.
- Whether `liftoff-board-run.sh` and the frames for this board run on `card1` without a display unit.
- Whether a kernel lease works on `imx-drm`.
- The picture on the HDMI sink, and whether a sink is connected at the session.
- Everything about timing, power and image quality.
