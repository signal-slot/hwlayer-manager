# F1–F4 with `galcore` in one-layer frame mode on armadillo-x2 (i.MX 8M Plus, galcore, imx-drm), observed 2026-12-23

Plan #481, item `x2-one-layer-fences`, following §4, §5 and §7.1 of
[`vendor-fence-board-runbook.md`](vendor-fence-board-runbook.md) and the procedure of
[`in-fence-armadillo-x2-2026-12-22.md`](in-fence-armadillo-x2-2026-12-22.md). It reruns the in-fence
scenarios F1–F4 with `--fence-source galcore --frame-layers 1` (the one-layer frame mode of item
`harness-one-layer`), because on 2026-12-22 F1, F2 and F4 failed in the harness's two-layer frame
planning before any fence was attached (`imx-drm` has one plane per CRTC).
This is **portability evidence only**: it counts toward none of M1, M2 or M3.

`galcore` is a Vivante user signal wrapped as a native fence, **not a producer** and not a GPU job
fence: the harness sets the signal itself from the CPU (`read from source`, design §0 and §4 of
[`vendor-gpu-fence-sources-design.md`](vendor-gpu-fence-sources-design.md)). The PASS results
below are **software-timeline (user-signal) results about the display driver's in-fence handling,
not GPU completion**. A `release_ms` is the time from the harness's signal set to the fence reading
signalled, not a GPU completion time.

All board results are observed 2026-12-23 (board `date -u` 06:03:19Z to 06:04:19Z) over ssh as
root, on the running Armadillo Base OS, unless tagged otherwise.

**Short result (observed 2026-12-23).** `FENCE-SOURCE galcore reason=opened`, ABI `nxp-6.4.11`,
frame-layers 1 for F1/F2/F4 (`fence_frame_layers ... layers=1`, a single `kind=primary` plane 35).
F1 `fence-hold` PASS, F2 `fence-signal` PASS (n=20, median 15.6 ms, max 16.2 ms, 0 violations),
F4 `fence-timeout` PASS, F3a `fence-error` BLOCKED (expected), F3b `fence-badfd` FAIL in two-layer
planning (expected: F3b keeps two layers). 24 `galcore_fence` records, all released
(`fence_cleanup signalled_to=24 result=ok`); a later release by id of all 24 answered `status=-19`
for each, so no fence was left pending. No new kernel line, no reboot.

## Scenario verdicts (observed 2026-12-23)

Every VERDICT and SUMMARY line, verbatim from `harness-fences.log` (observed 2026-12-23):

```
VERDICT fence-hold PASS no latch for 5000 ms, frame A kept on its planes
VERDICT fence-signal PASS presented after signal n=20 median_ms=15.6 max_ms=16.2 violations=0
VERDICT fence-error BLOCKED no fence source that can signal an error
VERDICT fence-badfd FAIL validate: Plan(NoPlane { layer: 1, reasons: OUTPUT | IN_USE })
VERDICT fence-timeout PASS below L=2500ms: timeout_reported=yes latched_after_signal=yes second_timeout=no; above L=10000ms: timeout_reported=no latched_after_signal=yes second_timeout=no
SUMMARY passed=3 failed=1 blocked=1
```

- **F1, F2, F4** (frame-layers 1) reached a fence-wait result and PASSed: LCDIF under `imx-drm`
  held frame B on the primary plane while the `galcore` in-fence was unsignalled (F1: no latch in
  5000 ms; F4: the engine's latch timeout was reported at L=2500 ms and the frame latched after
  the signal, and not at L=10000 ms), and presented it after the signal (F2: every one of 20
  repetitions `early=false`, `order=ok`, `flip_from=vblank`) (observed 2026-12-23). These are
  software-timeline results, not GPU completion.
- **F2 latency** (observed 2026-12-23): signal set to presented, n=20, min 15.2 ms, median 15.6 ms,
  max 16.2 ms at 60 Hz. That this is about one frame period after the signal is `inferred`; 20
  samples of one path, no latency claim.
- **F3a** BLOCKED as expected (`read from source`: `galcore` cannot signal an error). One
  `galcore_fence` record (`signal_id=122`) was printed just before the F3a line; that it is F3a's
  source check is `inferred` from the log order, as on 2026-12-22.
- **F3b** FAIL `validate: Plan(NoPlane { layer: 1, ... })`: F3b keeps two layers in this mode
  (`fence_frame_layers scenario=fence-badfd layers=2`, and the harness `--help` says fence-error
  and fence-badfd keep two layers, `read from source`), so it hits the 2026-12-22 planner refusal
  again before any bad fd is tried. This is expected, not a regression, and says nothing about
  `galcore`. The bad-fd refusals on this board stay `not measured`.
- Exit code 1 (one FAIL), observed 2026-12-23; the runbook's expected 3 assumed F3b would not fail
  (`inferred` from runbook §5).

## Build

Commit `3c5aa4846d941f5f9b9731732d361c6dc9cbb8fe` (tip of `main` with `--frame-layers`), built with
`scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`
(`toolchain: rustup, target: aarch64-unknown-linux-musl`, rustc 1.100.1, linked by `rust-lld`):
static aarch64 musl, 2366288 bytes, sha256
`0b8b9578a4d21f60ea8dcb494b45e25bd4f8f134542396a9f7ac29a8a0c8a07c`, equal on the board after the
copy (observed 2026-12-23). `cargo test -p composition-fd` and `cargo test -p
composition-drm-harness` passed on the host first (observed 2026-12-23, host only, not a board
result). See `build.txt`.

## Board facts (observed 2026-12-23)

- Armadillo Base OS on Alpine 3.24.1, kernel `6.12.105-0-at`, `aarch64`, OpenRC. The board had
  rebooted since 2026-12-22 (new boot id; uptime 1678 s at the start). Not by this item.
- `/dev/galcore` `crw------- root root 199,0`; `card0` is `galcore`, `card1` is `imx-drm` (checked
  again today, as on 2026-12-22). `HDMI-A-1` connected, enabled, 1920x1080; `LVDS-1` disconnected.
- `CONFIG_SYNC_FILE=y`, no `CONFIG_SW_SYNC` line.
- No holder of `/dev/galcore` or `/dev/dri/card*`, no `drm-harness` and no compositor process before
  the session. The harness was the only galcore client throughout.
- `fence-caps` on `card1` (exit 0): planes 32 and 35 `IN_FENCE_FD yes`, CRTCs 34 and 37
  `OUT_FENCE_PTR yes`.
- Kernel log 424 lines at the start and at the end: no new line in the session.
- galcore's debugfs was not read (runbook §1).

## Preflight (observed 2026-12-23)

Form: `drm-harness fence-source-check --fence-source galcore`, three runs as root, no DRM card and
no commit (`read from source`, runbook §4). Each run printed, with exit 0:

```
FENCE-SOURCE galcore reason=opened
GALCORE-SOURCE abi=nxp-6.4.11 version=6.4.11 build=1190909 hw_type=2 release_ms=0.030
fence_source_check source=galcore held=0 result=opened
```

Self-test `release_ms` 0.030, 0.029 and 0.057 (observed 2026-12-23); the third is higher than any
on 2026-12-22 (0.027 to 0.030). Three samples, no latency claim (`inferred`: one CPU signal-set
path). The kill -9 orphan release was measured on 2026-12-22 (the 2026-12-22 page) and allows
F1–F4 on this board (runbook §7); no `kill -9` was sent today.

## F1–F4 run (observed 2026-12-23)

Board `date -u` 06:03:39Z to 06:03:57Z, root over ssh, in one `mktemp -d` work directory (`<dir>`)
under `/tmp`:

```
./display-guard.sh run --drm-master <dir>/guard-fences.state -- \
  ./drm-harness --device /dev/dri/card1 --connector HDMI-A-1 --profile generic \
  --fence-source galcore --frame-layers 1 --hold-ms 5000 --trace <dir>/trace-fences.log fences
```

Header lines (`harness-fences.log`, observed 2026-12-23):

```
DISPLAY-GUARD no-systemd: units not managed
FENCE-SOURCE galcore reason=opened
GALCORE-SOURCE abi=nxp-6.4.11 version=6.4.11 build=1190909 hw_type=2 release_ms=0.027
fence_frame_layers scenario=fence-hold layers=1
session scenario=fences source=master device=/dev/dri/card1 driver=imx-drm master=yes profile=generic producers=local
output index=0 id=37 connector=HDMI-A-1 width=1920 height=1080 refresh_mhz=60000 mode=1920x1080 vrefresh=60 clock_khz=148500 selected=yes
assign step=fence-hold-a layer=0 buffer=1 plane=35 kind=primary zpos=0 alpha=0xffff blend=Opaque src=0,0,1920x1080 dst=0,0,1920x1080
plan step=fence-hold-a layers=1 assigned=1 planes=35
galcore_fence point=1 signal_id=101
...
commit step=fence-hold-b submission=2 fenced=yes planes=35
```

- **FENCE-SOURCE** `galcore`, ABI `nxp-6.4.11`, the run's own self-test `release_ms=0.027`
  (observed 2026-12-23).
- **Frame-layers mode** (observed 2026-12-23): `fence_frame_layers` printed `layers=1` for
  fence-hold, fence-signal and fence-timeout, `layers=2` for fence-error and fence-badfd. Every
  `assign` line of F1, F2 and F4 is one layer on plane 35, `kind=primary`; no `BLOCKED one-layer
  frame not on the primary plane` line appeared. Every fenced commit says `fenced=yes planes=35`.
- **galcore records** (`galcore-fence-records.txt`, observed 2026-12-23): 24 `galcore_fence`
  records, points 1 to 24, signal ids 101 to 124 (F1: 1; F2: 20; F3a: 1; F4: 2). The run ended
  with `fence_cleanup signalled_to=24 result=ok`.
- `display-guard`: `DISPLAY-GUARD no-systemd: units not managed` before and after; no compositor
  existed to stop or restore (checked by hand before and after).
- `trace-check` on the board (`trace-check.txt`, exit 0): `lines 232`, `validate 47`, `commit 46`,
  `commit_ok 46`, `commit_err 0`, `latched 46`, `released 45`, `latch_timeout 1`, dropped and
  device-lost 0.
- `scripts/check-fence-order.sh` on the host (`check-fence-order.txt`, exit 0): `FENCE-ORDER
  total=23 violations=0`.
- Kernel log: no new line (`dmesg-fences.txt`).
- Screen: no picture of frame B was taken; `kvm-armadillo-x2` was not leased to this item
  (`not measured`). The verdicts do not need it.

What this does not show: GPU completion (the fence is a user signal set from the CPU); the bad-fd
refusals (F3b did not reach them); two-layer behaviour on this board (one plane per CRTC); non-root
use (`not measured`). The results come from a different frame shape (one plane) than the two-layer
results on the AM62P and STM32 and are kept apart from them (`inferred`).

## Orphan check (observed 2026-12-23)

After the run, `sh scripts/galcore-orphan-ids.sh --command harness-fences.log` (host, rc 0)
printed `drm-harness galcore-release` with the session's 24 ids (101 to 124). Run on the board as
root (06:04:14Z, no `/dev/galcore` holder at the time), every id answered
`galcore_release signal_id=<id> result=failed step=signal status=-19`, exit 1 (`orphan-check.txt`).
Status `-19` is the answer for an id no longer in the driver's signal table, as for ids released
and destroyed normally on 2026-12-22. So no galcore fence of the session was left pending
(observed 2026-12-23). Nothing needed releasing.

## End state (observed 2026-12-23, over ssh only)

`end-state.txt` (board `date -u` 06:04:19Z): work directory removed and `ls /tmp` after equal to
before (`board-tmp-*.txt`, both empty); no `drm-harness` process and no holder of `/dev/galcore` or
the DRM cards; no galcore fence pending (above); same boot id at start and end, no reboot; 424
kernel-log lines at start and end; `HDMI-A-1` connected and enabled at 1920x1080 as before;
compositor state as found (none ran before, none after; display-guard `no-systemd`). Nothing on the
board was changed: no boot loader, U-Boot environment, kernel, device-tree, module, package, tunable
or service change.

## Evidence

Directory [`in-fence-armadillo-x2-2026-12-23/`](in-fence-armadillo-x2-2026-12-23/). It holds no
address, host name, serial number or credential; the board work directory is `<dir>`.

| File | What |
| --- | --- |
| `build.txt` | commit, toolchain, size, sha256 on host and board, host test runs |
| `source-facts.txt` | read-only board facts before the run |
| `fence-caps.txt` | `fence-caps` on `card1` and exit code |
| `preflight.txt` | the three `fence-source-check` runs with `date -u` and exit codes |
| `run-output-fences.txt`, `harness-fences.log`, `trace-fences.log`, `dmesg-fences.txt` | the `fences` run: ssh output with exit code, harness log with display-guard lines, trace, kernel log |
| `trace-check.txt`, `check-fence-order.txt` | trace-check on the board, fence order on the host |
| `galcore-fence-records.txt` | every `galcore_fence` record and the `fence_cleanup` line |
| `orphan-check.txt` | the release-by-id check of the session's 24 ids |
| `board-tmp-before.txt`, `board-tmp-after.txt`, `end-state.txt` | `/tmp` before and after, end-state check |
