# Release-fence producer run on verdin-am62p (AM62P, tidss, Torizon), observed 2026-12-13

This is the first fence run on the Verdin AM62P. It used the A53 Linux `tidss` display driver under Torizon OS. Before this run, tidss was only read from source, in [`am62p-tidss-source.md`](am62p-tidss-source.md). One board session ran three things for plan #426, item `board-verdin-am62p`: `drm-harness fence-caps`, `drm-harness out-fence-timing` and the external-producer release-fence path (X-10 item (4)). With `drm-harness --producers external`, the harness sends the `OUT_FENCE_PTR` sync_file with the Released message as `SCM_RIGHTS`. The producer then waits for the fence to become readable before it draws into that buffer again. All figures below are observed 2026-12-13 (board `date -u` 01:12Z to 01:14Z). This is portability evidence only: it claims nothing about M1, M2 or M3. This is Linux tidss on the A53 cores. It is not the R5F firmware, not yakogl and not the M3-03 display path.

Evidence directory: [`release-producer-verdin-am62p-2026-12-13/`](release-producer-verdin-am62p-2026-12-13/).

**Short result (observed 2026-12-13).** `fence-caps` lists `IN_FENCE_FD` on both tidss planes and `OUT_FENCE_PTR` on the CRTC. `out-fence-timing` passed. `RELEASE_PRODUCER_VERDICT PASS`: the harness sent 1198 release fences and the producers received all 1198. Each fence was already signalled when it arrived. 1194 were waited on before the redraw, and all of those were signalled. No buffer was given two fences and no buffer was released twice. The board stayed on its Torizon boot chain the whole time (same boot id before and after), and `am62p-torizon-check.sh` printed `TORIZON UP` after the run.

## What was run

Card: `/dev/dri/card0` is `tidss` (`card1` is `pvrsrvkm`, the GPU). All of it ran on the board in one `mktemp -d` work directory under `/tmp`, as the ordinary lease user (a member of `video` and `docker`). sudo was used only to read which processes held `/dev/dri/card0` open (`/proc/*/fd`, read-only). Observed 2026-12-13, in this order:

```sh
./drm-harness fence-caps --device /dev/dri/card0
./display-guard.sh detect
docker stop slint-fx-demo
./display-guard.sh run --drm-master /tmp/<state> -- ./drm-harness out-fence-timing --device /dev/dri/card0 --frames 120
DISPLAY_GUARD=<work-dir>/display-guard.sh sh ./release-producer-board-run.sh ./drm-harness ./out -- \
  --producers external --device /dev/dri/card0 rotate --frames 600 --buffers 3
docker start slint-fx-demo   # from an EXIT trap, so it would also have run on failure
```

- Exit codes: `fence-caps` 0, `out-fence-timing` 0, harness run 0 (`exit-status.txt`), wrapper 0 (`board-run-wrapper.txt`), observed 2026-12-13.
- Commit: `2be4a91ca5ad62b5acc44de09e6c78c00192ad3e` (tip of `main`). Built with `bash scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, which gives a static `aarch64-unknown-linux-musl` binary of 1880776 bytes.
- Summaries, on the host: `python3 -I scripts/release-producer-summary.py run-output.txt` (exit 0, output in `summary.txt`) and `python3 -I scripts/out-fence-timing-summary.py out-fence-timing.txt` (exit 0, output in `out-fence-timing-summary.txt`).

## Environment

| Item | Value |
| --- | --- |
| Board | Toradex Verdin AM62P WB on Dahlia Board (`/proc/device-tree/model`), observed 2026-12-13 |
| OS | Torizon OS 7.6.1+build.38 (scarthgap), variant Docker, observed 2026-12-13 |
| Kernel version | `6.6.138-7.6.1` (Toradex vendor kernel, not mainline v6.12), observed 2026-12-13 |
| DRM driver | `tidss` on `card0` (harness `session ... driver=tidss master=yes`); `card1` is `pvrsrvkm`, observed 2026-12-13 |
| Card and output | `/dev/dri/card0`, `LVDS-1` connected, CRTC 38, 1024x600, `refresh_mhz=58843`, observed 2026-12-13 |
| Planes used | 31 (primary, layer 0, 1024x600) and 41 (overlay, layer 1, 512x300), observed 2026-12-13 |
| Display client | The `slint-fx-demo` container (process `shader-effects`) held `card0` open. It was stopped with `docker stop` before the runs and started again with `docker start` afterwards, observed 2026-12-13 |
| `display-guard.sh` | `detect` printed no unit. All three guard lines were `DISPLAY-GUARD none`: no systemd display unit on its list was active (`display-manager.service` was `inactive`), so the guard stopped and restored nothing, observed 2026-12-13 |

## fence-caps and out-fence-timing, observed 2026-12-13

`fence-caps --device /dev/dri/card0` (`fence-caps-card0.txt`, exit 0), verbatim, observed 2026-12-13:

```
plane 31: IN_FENCE_FD yes
plane 41: IN_FENCE_FD yes
crtc 38: OUT_FENCE_PTR yes
```

The run script's own `fence-caps` step uses no `--device`, so it opens `card0`. On this board that is tidss, and its output (`fence-caps.txt`) is the same as above, exit 0.

`out-fence-timing --device /dev/dri/card0 --frames 120` ran with the container stopped, inside `display-guard.sh run --drm-master` (`out-fence-timing.txt`, exit 0). Harness summary and verdict, verbatim, observed 2026-12-13:

```
out_fence_timing_summary frames=120 flips=120 fences=120 fence_at_commit=1 same_wakeup=119 fence_after_flip=1 fence_before_flip=0 release_fences=119 release_missing=0 fence_minus_flip_ns_min=0 fence_minus_flip_ns_median=0 fence_minus_flip_ns_max=14720 kernel_fence_minus_flip_ns_min=1 kernel_fence_minus_flip_ns_median=482 kernel_fence_minus_flip_ns_max=994
```

VERDICT out-fence-timing PASS 120 frames: flip, out-fence and release fences seen (times reported, not judged)

The line above is the harness's last output line, quoted verbatim (observed 2026-12-13).

Figures from `out-fence-timing-summary.txt`, observed 2026-12-13:

| Figure | Value | Observed |
| --- | --- | --- |
| Records (frame 0, the modeset, included) | 120, every one with `out_fence=yes` | observed 2026-12-13 |
| Frames 1 to 119: fence readable in the same wakeup as the flip event | 119 of 119 | observed 2026-12-13 |
| Frames 1 to 119: `fence_minus_flip_ns` (user-space poll) | min 0, median 0, max 0 | observed 2026-12-13 |
| Frames 1 to 119: `kernel_fence_minus_flip_ns` (fence signal timestamp minus event timestamp) | min 1, median 482, p99 993, max 994 ns | observed 2026-12-13 |
| Frame 0 (modeset): `fence_at_commit=yes`, `fence_minus_flip_ns` | 14720 ns, `kernel_fence_minus_flip_ns` 111 ns | observed 2026-12-13 |
| Release fences (frames 1 to 119) | 119 seen, 0 missing; frame 0 has none (nothing was replaced) | observed 2026-12-13 |
| Flip readable in user space after the kernel event timestamp | min 40138, median 116770, max 342561 ns | observed 2026-12-13 |

These are times seen from user space plus the kernel's own timestamps. Inside the kernel, the order of the fence signal and the page-flip event cannot be seen from user space. The run passes and reports these times; it does not judge them.

## Observed figures (release-producer)

Counts from `summary.txt`, observed 2026-12-13.

| Figure | Value | Observed |
| --- | --- | --- |
| Release fences sent (`release_fences_passed_on`) | 1198 | observed 2026-12-13 |
| Release fences received (`fences_received`, `release_fence` lines) | 1198 | observed 2026-12-13 |
| Received already signalled (`received_signalled_on_receipt`) | 1198 | observed 2026-12-13 |
| Waited on before the redraw (`waits`, `release_fence_wait` lines) | 1194 | observed 2026-12-13 |
| Waits signalled within the producer's limit (`waits_signalled`) | 1194 | observed 2026-12-13 |
| Waits that ran to the limit unsignalled (`waits_unsignalled`) | 0 | observed 2026-12-13 |
| Received, buffer not drawn again before the end (`unwaited`) | 4 | observed 2026-12-13 |
| Buffers given two fences (`double_fence`) | 0 | observed 2026-12-13 |
| Buffers released twice (`double_release`) | 0 | observed 2026-12-13 |
| `orphan_waits`, `release_fence_error`, `producer_refused`, `problems` | 0, 0, 0, 0 | observed 2026-12-13 |
| Releases passed on (`releases_passed_on`) | 1204 | observed 2026-12-13 |
| Harness scenario verdict | `rotate:PASS`, 0 dropped, 0 missed vblanks | observed 2026-12-13 |

There are 6 more releases (1204) than fences sent (1198). The harness line `producers ... returned_unshown=6` gives the reason: at the end of the run, the 6 buffers that were still on screen or queued (3 per producer) were returned without a commit-made fence. The 1198 fenced releases match the scenario's `releases=1198`. Each producer drew 600 times and was released 602 times (`producer_exit`, `status=ok`), observed 2026-12-13.

The 4 `unwaited` fences are the last fenced releases before the run ended. Their buffers were not drawn again, so no wait was due. The summary counts them, and they are not a failure.

Wait times from the producer's `release_fence_wait` lines, observed 2026-12-13: median 44 µs, max 255 µs. This is the cost of polling a fence that is already signalled, not a latency of the fence signal.

Summary output, verbatim (observed 2026-12-13):

```
release_producer_summary releases_passed_on=1204 release_fences_passed_on=1198 fences_received=1198 received_signalled_on_receipt=1198 waits=1194 waits_signalled=1194 waits_unsignalled=0 wait_us_max=255 wait_us_median=44 unwaited=4 orphan_waits=0 release_fence_error=0 double_fence=0 double_release=0 producer_refused=0 problems=0 scenario_verdicts=rotate:PASS
RELEASE_PRODUCER_VERDICT PASS 1198 fences sent and received, 1194 waited signalled, 4 unwaited
```

The verdict line again, verbatim from `summary.txt` (observed 2026-12-13):

RELEASE_PRODUCER_VERDICT PASS 1198 fences sent and received, 1194 waited signalled, 4 unwaited

Harness verdict line, verbatim from `run-output.txt` (observed 2026-12-13):

```
VERDICT rotate PASS 600 frames, 3 buffers per plane, 1198 releases in order, 0 dropped, 0 missed vblanks
```

## Verdict

**PASS**, observed 2026-12-13. Every release fence the harness sent reached the producer as `SCM_RIGHTS`. Every fence was signalled before the producer drew into that buffer again. No buffer got two fences or two releases, and the `rotate` scenario itself passed. `out-fence-timing` also passed, and `fence-caps` lists both fence properties.

All 1198 fences were already signalled on receipt. On this board, by the time the harness passes on Released, tidss has already signalled the out-fence for the commit that replaced the buffer. So the run shows that the fences are delivered and counted correctly. It does not show the producer blocking on a fence that is still pending.

## Compared with am62p-tidss-source.md (read from source vs observed)

[`am62p-tidss-source.md`](am62p-tidss-source.md) read mainline v6.12. This board runs the Toradex vendor kernel `6.6.138-7.6.1`, so each match below is a match on this kernel only (observed 2026-12-13).

| Point | Source note (v6.12) | Observed 2026-12-13 on this board |
| --- | --- | --- |
| Property table | Inferred: an atomic driver gets `IN_FENCE_FD` on every plane and `OUT_FENCE_PTR` on every CRTC; not observed | `IN_FENCE_FD yes` on planes 31 and 41, `OUT_FENCE_PTR yes` on CRTC 38. The inference holds on this kernel |
| Out-fence on an ordinary flip | Inferred: signals when `drm_crtc_send_vblank_event` runs in `tidss_crtc_finish_page_flip` | In frames 1 to 119 the fence was readable in the same wakeup as the flip event, and its kernel timestamp was 1 to 994 ns after the event's. This is consistent with the note; the kernel-internal order itself was not seen |
| Out-fence on a modeset | Read from source: the event is sent at once from `atomic_enable`, without waiting for a vblank | Frame 0 (the modeset) had `fence_at_commit=yes`: the fence was already signalled when the commit returned. This is consistent with the note |
| Driver-specific blocker | None found in the five files | None seen: the commits, out-fences and release fences all worked |
| `IN_FENCE_FD` wait (question 1) | Not read; conflicts with `vc4-source.md` | Not tested in this run. `fence-caps` only shows that the property exists |

## Torizon boot chain

The board never left its Torizon boot chain. The session made no U-Boot environment change, no ostree change, no firmware or remoteproc change and no driver unbind, installed no package and did not reboot. It also changed no container configuration: the only container action was `docker stop` and `docker start` of `slint-fx-demo`. Observed 2026-12-13:

- `scripts/am62p-torizon-check.sh` before (`torizon-check-before.txt`) and after (`torizon-check-after.txt`) both end with `TORIZON UP`, exit 0. Both show Torizon OS 7.6.1+build.38, kernel `6.6.138-7.6.1`, the same booted ostree deployment, `SYSTEMD running` and the R5F remoteproc `offline` with firmware `am62p-mcu-r5f0_0-fw`.
- The boot id was the same before and after (`51082588-232a-4b17-bafd-03074f0af18a`), so the board was not rebooted (`PROC_UPTIME` 31844 s before, 31934 s after).
- `scripts/am62p-state-snapshot.sh compare` of the before and after snapshots printed `SAME` (`state-snapshot-compare.txt`). This covers `tidss` bound to `dss`, `docker.service` active, the running containers `slint-fx-demo` and `tailscale`, `LVDS-1` connected and the `ostree=` boot word.
- Display container: before the runs `docker ps` listed `slint-fx-demo` as `Up 4 hours`, and its `shader-effects` process held `card0` (`container-before.txt`). After `docker stop`, nothing held `card0` (`container-stop.txt`). After `docker start` (exit 0), `docker ps` listed `slint-fx-demo` as `Up 5 seconds`, `docker inspect` gave `.State.Running` `true`, and a new `shader-effects` process held `card0` again (`container-after.txt`). The container ran with nothing changed in its configuration.
- DISPLAY-GUARD lines, verbatim: `DISPLAY-GUARD none` from the `out-fence-timing` guard, and `DISPLAY-GUARD none` twice from the wrapper (stop and restore, `board-run-wrapper.txt`).

Final verdict of `am62p-torizon-check.sh`, verbatim (observed 2026-12-13):

```
TORIZON UP
```

## What this does not show

- This is portability evidence only. It claims nothing about M1, M2 or M3. It is Linux tidss on the A53 cores, not the R5F, yakogl or the M3-03 scenes.
- One board, one run, one kernel (the vendor `6.6.138-7.6.1`), 600 frames and 120 frames (observed 2026-12-13). It says nothing about other boards, other kernels or other frame counts.
- The producer never waited on a fence that was still pending (0 unsignalled on receipt, observed 2026-12-13), so the blocking branch of the wait was not exercised.
- `IN_FENCE_FD` was only listed, not used. The in-fence scenarios were not run here.
- Not measured: latency under load, the picture on screen (no camera or KVM was used), or any output other than `LVDS-1`.
- Not measured: the order, inside the kernel, of the fence signal and the page flip.

## Leaving the board as found

- `slint-fx-demo` is running again, and no `drm-harness` process was left (`pgrep` found none), observed 2026-12-13.
- `dmesg.txt` has one new kernel line from the release-producer run: an ICMP note from the container network, with its addresses redacted to `<ip>`. No line came from `tidss`, the DSS or remoteproc.
- `board-tmp-after.txt` lists the run script's fifo and guard state file. The script's exit trap takes that listing before it removes them. `display-guard.sh run` left its empty state file in `/tmp`, and it was removed by hand. After the work directory was removed, `ls /tmp` showed only the five `systemd-private-*` entries from before the session. Nothing was mounted or loaded.

## Raw files

Directory [`release-producer-verdin-am62p-2026-12-13/`](release-producer-verdin-am62p-2026-12-13/). The work directory's name is replaced by `<work-dir>` on this page. Addresses are redacted.

| File | What |
| --- | --- |
| `board-info.md` | `scripts/am62p-board-info.sh` output before the session |
| `torizon-check-before.txt`, `torizon-check-after.txt` | `scripts/am62p-torizon-check.sh` before and after, exit code last line |
| `state-snapshot-before.txt`, `state-snapshot-after.txt`, `state-snapshot-compare.txt` | `scripts/am62p-state-snapshot.sh` snapshots and their comparison (`SAME`) |
| `container-before.txt`, `container-stop.txt`, `container-after.txt` | `docker ps`, the processes holding `card0`, `display-guard.sh detect`, and the `docker stop` / `docker start` results |
| `fence-caps-card0.txt` | `drm-harness fence-caps --device /dev/dri/card0`, exit code last line |
| `out-fence-timing.txt` | `drm-harness out-fence-timing` under `display-guard.sh run --drm-master`, the guard line and exit code last |
| `out-fence-timing-summary.txt` | `scripts/out-fence-timing-summary.py` output (host) |
| `environment.txt` | kernel, DRM driver names and the run script's `fence-caps` exit code |
| `fence-caps.txt` | the run script's `drm-harness fence-caps` (default `card0`, tidss) |
| `run-output.txt` | the harness run's stdout and stderr (producer lines included) |
| `exit-status.txt` | the harness exit status |
| `board-run-wrapper.txt` | the wrapper lines not in `run-output.txt` (the two `DISPLAY-GUARD` lines) and the wrapper's exit status |
| `summary.txt` | `scripts/release-producer-summary.py` output (host) |
| `dmesg.txt` | new kernel messages during the release-producer run (addresses redacted) |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls /tmp` before the display stop and at the exit trap |
