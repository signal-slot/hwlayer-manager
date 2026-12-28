# In-fence F1–F4 with `galcore` on stm32mp257f-dk (STM32MP257F, LTDC, `stm32-display`), observed 2026-12-23

Plan #481, item `stm32-galcore-fences`, §8 step 6 of
[`vendor-gpu-fence-sources-design.md`](vendor-gpu-fence-sources-design.md). It repeats the session of
[`in-fence-stm32mp257f-dk-2026-12-12.md`](in-fence-stm32mp257f-dk-2026-12-12.md) with
`--fence-source galcore`, after the preflight and kill -9 orphan release of
[`in-fence-stm32mp257f-dk-2026-12-22.md`](in-fence-stm32mp257f-dk-2026-12-22.md) (orphan recovery by id
worked, so F1–F4 were allowed; no kill -9 was sent in this run). This is **portability evidence only**:
it counts toward none of M1, M2 or M3.

FENCE-SOURCE galcore

`galcore` is a Vivante user signal wrapped as a native fence, **not a producer** and not a GPU job
fence: the harness sets the signal itself from the CPU (`read from source`, design §0 and §5). Every
PASS below is a CPU-signalled (software) result about LTDC's in-fence handling under `stm` DRM, not
GPU completion. A timing below is signal-set to presented, not a GPU time.

All board results are observed 2026-12-23 (host date; the board's own clock read 2026-12-22 19:09Z to
19:12Z, unsynchronised) over ssh as root, on the running OpenSTLinux image, unless tagged otherwise.

## Verdicts (observed 2026-12-23)

Verbatim from `harness-fences.log` (exit of the harness 3 through display-guard, `run-output-fences.txt`;
the harness's own SUMMARY says `passed=4 failed=0 blocked=1`):

```
VERDICT fence-hold PASS no latch for 5000 ms, frame A kept on its planes
VERDICT fence-signal PASS presented after signal n=20 median_ms=16.5 max_ms=16.7 violations=0
VERDICT fence-error BLOCKED no fence source that can signal an error
VERDICT fence-badfd PASS refused before commit, frame A stayed: negative=errno 22; closed=errno 22; not-sync-file=errno 22
VERDICT fence-timeout PASS below L=2500ms: timeout_reported=yes latched_after_signal=yes second_timeout=no; above L=10000ms: timeout_reported=no latched_after_signal=yes second_timeout=no
SUMMARY passed=4 failed=0 blocked=1
```

- **F1 fence-hold** (observed 2026-12-23): frame B committed with an unsignalled `galcore` fence on
  planes 34 and 42; no latch for 5000 ms, frame A kept; after the signal B was presented.
- **F2 fence-signal** (observed 2026-12-23): 20 repetitions, `early=false`, `order=ok` each,
  `signal_to_presented_ms` min 16.3, median 16.5, max 16.7, about one 60 Hz frame. A signal-to-vblank
  time of a CPU-set user signal, not GPU latency.
- **F3a fence-error BLOCKED** (as expected, `read from source`): `galcore` has no way to error a fence.
- **F3b fence-badfd PASS**: negative, closed and non-`sync_file` descriptors all refused with `EINVAL`,
  frame A stayed. It needs no fence source and says nothing about waiting on a real fence.
- **F4 fence-timeout** (observed 2026-12-23): at `--hold-ms 5000` and the latch-timeout settings the
  harness chose, `latch_timeout_ms=2500` reported the timeout (`stayed_pending=true`) and B latched after
  the signal; at 10000 ms no timeout was reported and B latched after the signal. The trace has one
  `latch_timeout` (`trace-check.txt`).
- So LTDC under `stm` waited on the `galcore` in-fence in F1 and F4 (B did not latch while the fence
  was unsignalled) (observed 2026-12-23). Whether a *GPU-signalled* galcore fence behaves the same is
  `not measured`.

## Build and board (observed 2026-12-23)

- Commit `b78afcdb8ab059b2460c741a86b278079aa19d0e`; `scripts/cross-aarch64.sh --locked -p
  composition-drm-harness --bin drm-harness`; static aarch64 musl, 2299952 bytes, sha256
  `c36f4205918e2962ef005aae5d8a5b06b82c78b51d30f314d23b2c7664359474`, equal on the board (same bytes as the
  preflight) (observed 2026-12-23).
- Kernel `6.6.129` (ST OpenSTLinux), `card0` driver `stm`, `HDMI-A-1` connected 1920x1080 at 60 Hz, no
  render node. `fence-caps` (exit 0, `fence-caps.txt`): planes 34, 42, 49 `IN_FENCE_FD yes`, CRTC 41
  `OUT_FENCE_PTR yes`. `galcore` opened: ABI `st-6.4.21`, `hw_type=2`, self-test `release_ms=0.036`
  (CPU set-to-readable, not GPU time).
- Frames use primary plane 34 and overlay plane 42 (`layers=2 assigned=2`), unlike the X2's single plane.

## Command

```
sh display-guard.sh run --drm-master <dir>/guard.state -- \
  ./drm-harness --device /dev/dri/card0 --connector HDMI-A-1 --profile generic \
  --fence-source galcore --hold-ms 5000 --trace <dir>/trace-fences.log fences
```

display-guard stopped `display-manager`, `weston-graphical-session` and `seatd-weston` and restored all
three active (`harness-fences.log`). Harness-side `fence_cleanup signalled_to=24 result=ok`: all 24
`galcore_fence` records (signal ids 167–190, `galcore-fence-records.txt`) were released by the harness.
No `kill -9` and no `galcore-release` were needed.

- `trace-check` on the board (exit 0): 290 lines, `commit 48`, `commit_ok 48`, `latched 48`,
  `released 94`, `latch_timeout 1`, all else 0.
- `scripts/check-fence-order.sh` on the host: `total=23 violations=0`, exit 0.
- Kernel log 654 lines before, 658 after; the four new lines are network-stack `icmp` lines (addresses
  withheld), none from galcore, LTDC or DRM (`dmesg-fences.txt`).

## Screen (observed 2026-12-23)

Optional `fence-hold` runs (`--hold-ms 8000 --hold-after-signal-ms 8000`), two runs, both
`VERDICT fence-hold PASS no latch for 8000 ms, frame A kept on its planes`, `fence_cleanup result=ok`
(`harness-screen*.log`). One KVM still taken during run 2 (`kvm-screen2-frameB.jpg`) shows a blue
rectangle on yellow, frame B. A still during run 1 showed weston's launcher (display-guard had not yet
taken the screen). Which hold phase the B still was taken in is `inferred` from timing; no frame A still
was caught, so the picture does not independently show the hold. Signal ids in those runs were 283 and 378
(other users of the driver's table, weston, create ids too; the ids are not contiguous across runs).

## Not measured

Non-root use of the `0666` node; fence state across a kill; whether releasing by id unblocks a stuck
LTDC commit (no kill was done in a display run); GPU-signalled galcore fences; any claim for M1–M3.

## End state (observed 2026-12-23, over ssh only)

- Work directory removed; `/tmp` listing equal before and after (`board-tmp-*.txt`).
- **weston is back**: `weston-graphical-session.service`, `display-manager.service` and `seatd-weston.service`
  all `active`; `weston`, `weston-keyboard` and `weston-desktop-shell` running and the only `/dev/galcore`
  holders, as found; no `drm-harness` process; `HDMI-A-1` `connected`; same boot id, no reboot, no board
  change (`end-state.txt`).

## Evidence

Directory [`in-fence-stm32mp257f-dk-2026-12-23/`](in-fence-stm32mp257f-dk-2026-12-23/): `build.txt`,
`fence-caps.txt`, `harness-fences.log`, `trace-fences.log`, `trace-check.txt`, `check-fence-order.txt`,
`run-output-*.txt`, `harness-screen*.log`, `trace-screen*.log`, `harness-screen-summary.txt`,
`galcore-fence-records.txt`, `dmesg-fences.txt`, `board-tmp-*.txt`, `end-state.txt`, `kvm-screen2-frameB.jpg`.
No address, host name, serial number or credential is in it.
