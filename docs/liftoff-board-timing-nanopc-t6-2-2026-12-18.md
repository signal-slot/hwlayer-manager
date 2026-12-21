# libliftoff board timing: NanoPC-T6-2 (RK3588), blocked: no sink, 2026-12-18

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

**blocked: no sink.** The second NanoPC-T6 (`nanopc-t6-2`) has no display attached, so libliftoff cannot be timed on it. Both `driver_real` paths skip every frame. **No libliftoff `apply` time exists for this board**, and none is given here. This is a recorded blocked page: TEST_ONLY, nothing committed to the display, no timing was taken, and no cross-board speed claim or advantage claim is made. The page does not compare this board with any other.

Raw files are in `liftoff-board-timing-nanopc-t6-2-2026-12-18/` (redacted with `scripts/redact-board-log.sh`). Tag used: **observed (nanopc-t6-2, 2026-12-18)** = seen on the board in this session (board UTC 17:55Z to 17:57Z).

## Connector and CRTC state, re-probed (observed (nanopc-t6-2, 2026-12-18))

- Kernel `6.18.65-current-rockchip64`, uptime 8 days 15 h at the probe, DRM device `/dev/dri/card0` (driver `rockchip` 1.0.0).
- `card0-HDMI-A-1`: `disconnected`, 0 modes. `card0-HDMI-A-2`: `disconnected`, 0 modes. Both `enabled=disabled`. No other connector exists. The state was the same after the runs.
- CRTCs `video_port0` (81) and `video_port1` (82): `active=0`, `enable=0`. The other video ports are not exposed. All eight planes (`Cluster0..3-win0`, `Esmart0..3-win0`) have `fb=0`.
- Display unit: no compositor process ran and `systemctl is-active weston` printed `inactive`, as found, before and after. The runner stopped and started nothing (`DISPLAY-ACTIVE-UNITS:` empty). Weston and the display unit: none running, as found, end state unchanged.

No connector is connected with modes, so the stop condition (a sink appeared) did not apply and the planned runs were made.

## Runs (observed (nanopc-t6-2, 2026-12-18))

Frames: `tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588.xcheck`, 35 frames, one pass, 10 Rust iterations requested, run by `scripts/liftoff-board-run.sh` (static aarch64 `driver_real` built by `tools/liftoff-crosscheck/build-liftoff-aarch64.sh`, libliftoff c4226a7; `liftoff-crosscheck` built with `scripts/cross-aarch64.sh`). The second run used a copy made with `scripts/liftoff-frame-variant.sh --modeset` (`liftoff-modeset on`). Both runs ended `restore: ok`, `run: ok`, exit 0.

| Run | `driver_real` verdicts (35 frames) | Rust `liftoff-crosscheck real` | class counts | raw |
| --- | --- | --- | --- | --- |
| plain (default) | `skipped:crtc-inactive` 34, `skipped:unsupported-format` 1 (frame 14) | all 35 `skipped=unknown-output` (the device exposes no output the frames name, `device-outputs: -`); no plan or validate was run | `not-compared(liftoff-skipped)` 35 | `run-plain/` |
| modeset (`liftoff-modeset on`) | `skipped:no-mode` 34, `skipped:unsupported-format` 1 (frame 14) | the same: 35 `skipped=unknown-output` | `not-compared(liftoff-skipped)` 35 | `run-modeset/` |

Every frame has `apply_ns=0 test_ns=0` in `liftoff.out`: no libliftoff apply ran, so the zero is "not run", not a measurement. The Rust leg gave no medians either: it also skipped every frame. The note `buffer 14 not made: unknown fourcc` is the same frame 14 skip, independent of the sink.

## Why no libliftoff time exists

Without a sink the two CRTCs are inactive, so `driver_real` reports `skipped:crtc-inactive`. The modeset opt-in (PROTOCOL-real.md, "Modeset opt-in") needs a mode to set on the CRTC; with both connectors at 0 modes it reports `skipped:no-mode`. Neither path reaches libliftoff's `apply`. No sink was connected or faked.

## CPU governor (observed (nanopc-t6-2, 2026-12-18))

The governor was recorded with `scripts/cpu-governor-pin.sh record` before and after the runs (raw: `governor-before-probe.txt`, `governor-after-probe.txt`). Nothing was timed, so the governor was **not pinned** and `pin` / `restore` were never run.

- Before (as found): policy0 (cpus 0-3), policy4 (cpus 4-5), policy6 (cpus 6-7) all `ondemand`; min 408000 kHz; max 1800000 (policy0), 2400000 (policy4, policy6) kHz.
- After: the same three policies, `ondemand`, same min and max. The governor is unchanged. (`cur_freq` moved with load and is not a setting.) Board left as found: governor unchanged, display unit inactive as found.

## What would unblock timing

- A sink on HDMI-A-1 or HDMI-A-2 (connector `connected` with modes); then the default run no longer gives `skipped:crtc-inactive` on a connected output and the `apply` repeat and timing items can be run for this board.
- Until then no libliftoff time exists for this board. Nothing in this page is a speed figure.
