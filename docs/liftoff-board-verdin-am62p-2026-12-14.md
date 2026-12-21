# libliftoff cross-check on a real kernel: Verdin AM62P (TI tidss, A53 Linux path), 2026-12-14

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This is the first real-kernel run of the WP5-04 / WP5-06 cross-check on the Toradex Verdin AM62P (`docs/wp5-04-crosscheck-plan.md` §5 items 2-4).
It compares `composition_core::advise`, `planner::plan` + `Engine::validate` and libliftoff (`driver_real`) against the Linux `tidss` driver on `/dev/dri/card0`, under Torizon OS, on the board's A53 cores.
The display path is the DSS video port to the LVDS-1 panel, 1024x600.
It ran once on the leased board on 2026-12-14 (host UTC, board clock in step with the host), with the frame file `tools/liftoff-crosscheck/frames/board/verdin-am62p.xcheck` (35 frames).
It follows the model of [`liftoff-board-stm32mp257f-dk-2026-12-13.md`](liftoff-board-stm32mp257f-dk-2026-12-13.md) and [`liftoff-board-nanopc-t6-2026-12-13.md`](liftoff-board-nanopc-t6-2026-12-13.md). The board handling follows [`board-regression-verdin-am62p-2026-12-13.md`](board-regression-verdin-am62p-2026-12-13.md).

**This is A53 portability evidence only. It is never M3 evidence:** M3 is the AM62P R5F path (remoteproc, yakogl, the M3-03 scenes), and this run used none of it. **No hardware milestone (M1, M2 or M3) is claimed.**

**`scripts/liftoff-board-run.sh` printed `restore: ok` and `run: ok`** (§3).
Only `TEST_ONLY` requests were sent, and nothing was committed to the display.
The `slint-fx-demo` container was stopped for the run and started again; it was running afterwards (§3).
The board stayed on its Torizon boot chain with one boot throughout (§3, `torizon-check.txt`).

**Triage against the read-from-source predictions is in §5.0** (prediction page [`liftoff-board-expect-am62p-source.md`](liftoff-board-expect-am62p-source.md)): the board matched Case X and SC-A, 0 of 35 frame verdicts differ from the prediction, and §5.5 lists the wrong mechanisms.

**The main results** (observed verdin-am62p, 2026-12-14):
- libliftoff ran on 34 frames (frame 29, the unknown format, was skipped). The CRTC stayed lit after the container stopped, unlike the STM32MP257F-DK run of 2026-12-13.
- **libliftoff placed no `blend=opaque` layer on any plane.** tidss's `pixel blend mode` offers `Pre-multiplied` and `Coverage` only. `driver_real` then asks for value 2 (`None`) for an opaque layer, and libliftoff's own enum check refuses that value before any `TEST_ONLY` (§5.2). So libliftoff placed 0 layers on 31 frames, and 1 layer (the premultiplied or coverage one) on 3 frames.
- The Rust planners placed every opaque XR24 layer, with no kernel refusal at all. So 34 of 34 compared frames are `advise-more-planes`.
- composition-drm reads tidss's writable zpos range 0..1 as **fixed** zpos 0 and 1, because the `drm` crate types a 0..1 range as Boolean (§5.3). The kernel range is writable (read from source), and libliftoff used it (§5.2).
- No kernel `EINVAL` reached any planner. Every Rust `TEST_ONLY` was accepted, including a 2x upscale, a 2x downscale and an NV12 2x upscale on overlay 41.

The result describes one device, one kernel and one boot.

Raw files are in `liftoff-board-verdin-am62p-2026-12-14/`:
- the runner's fetched files: `result.txt`, `liftoff.out`, `driver.err`, `crosscheck.err` (empty), `header.txt` and `summary.txt`;
- `script-stdout.txt` (everything the runner printed on stdout), `script-stderr.txt` (empty) and `dry-run.txt` (the `--dry-run` pass before the real run);
- `display-stop.txt` and `display-restore.txt`, the `display-guard.sh` stop and restore around the run;
- `container-before.txt`, `container-stop.txt` and `container-after.txt`, the `slint-fx-demo` state before, at the stop and after the restart;
- `torizon-check.txt`: `scripts/am62p-torizon-check.sh` before and after the session, and a plain ssh read after it (`uname -r`, `/etc/os-release`, `uptime`);
- `probe-raw.txt`: the `probe --raw` view of the same day, which the topology's comments cite;
- `helpers/`: the two board helper scripts and the host session script, as `.txt` copies. The ssh destination is not in them; the host script reads it from `$BOARD`.

The runner prints its verdict lines on stdout only, not into `summary.txt`.
So the two lines `restore: ok` and `run: ok` were copied from `script-stdout.txt` to the end of `summary.txt`, under a comment line that says so.
In `torizon-check.txt` the boot id is written `<boot-id-1>`; the host compared the two raw values before and after the run, and they were equal.
Every file went through `scripts/redact-board-log.sh`, which changed nothing.
`scripts/check-no-board-secrets.sh -- docs/liftoff-board-verdin-am62p-2026-12-14/` (path form) reports `clean (files)`, and `scripts/check-no-farm-ids.sh` over every file reports `clean`.

## 1. Versions and setup (2026-12-14)

| Item | Value |
| --- | --- |
| Board | Toradex Verdin AM62P, Torizon OS 7.6.1+build.38 (scarthgap), variant Docker (`torizon-check.txt`, observed 2026-12-14) |
| Kernel | `6.6.138-7.6.1` (`uname -r`, Toradex vendor kernel, observed 2026-12-14), the same as on 2026-12-13 |
| DRM driver | `tidss` 1.0.0 on `/dev/dri/card0` (`driver.err`, `probe-raw.txt`) |
| Display | `card0-LVDS-1` connected, `1024x600` @ 58.843 Hz, one mode listed (sysfs and probe, before and after the run) |
| Planes | 31 (primary) and 41 (overlay), both on CRTC 38 (`device-planes: 31,41`). That 31 is the lite `vidl1` pipe and 41 the full `vid` pipe is inferred from `.vid_order = {1, 0}` (read from source, [`am62p-dss-limits-source.md`](am62p-dss-limits-source.md) §1) |
| libdrm in the driver | `libdrm-2.4.123` (commit `25dec5b9`), compiled into the static driver |
| libliftoff | pin `c4226a7` (commit `c4226a79b7a5`) |
| Driver build | `bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh`, cross mode, static aarch64, output copied to `driver_real` in a bin directory under the dependency cache. Compiler: Ubuntu clang 18.1.3 (1ubuntu1). Linker: the bootstrapped GNU ld (`binutils-aarch64-linux-gnu 2.44-3`). Debian arm64 sysroot: `libc6-dev 2.41-12+deb13u5`, `linux-libc-dev 6.12.117-1`, `libgcc-14-dev 14.2.0-19` (the script's `versions` file). `file`: ELF 64-bit aarch64, statically linked. |
| Harness build | `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml`, `aarch64-unknown-linux-musl`, release, static; toolchain `active`, rustc 1.100.1 |
| Probe build | `scripts/cross-aarch64.sh -p composition-drm --example probe`, same target and toolchain (as commit `26e9763f` did for the STM32MP257F-DK) |
| Repository commit | `a5dd97cf72c1` (main tip), with the AM62P fixture, topology and frame file of this page in the working tree. Both binaries were built from it; the frame file is the one committed with this page. |
| Frame file | `tools/liftoff-crosscheck/frames/board/verdin-am62p.xcheck`, 35 frames, `output=38` |
| Runner options | `BOARD_SSH` from the lease (the ordinary lease user, no `BOARD_SUDO`), `--device /dev/dri/card0`, `--iterations 100`, no `--display-unit` (§3) |
| Blend enum in the driver | `pixel blend mode values from the device: opaque=2 premul=0 coverage=1` (`driver.err`). The device enum has `Pre-multiplied=0` and `Coverage=1` only, so `opaque` keeps the kernel default 2, a value this enum does not have (§5.2). |
| `real` header | `options: profile=Generic scaling=up:0x100000/down:0x40000`; `device-outputs: 38`; `device-planes: 31,41` |
| Board clock | 04:19:30 UTC on the board when the host read 04:19:29Z: in step |
| Timing conditions | 4 cores; cpufreq governor `schedutil`, not pinned; load average 1.78 (1 min) before the run (`container-before.txt`). The container was stopped for the run. Other board processes were not checked. |

## 2. Origin labels

| Data | Origin label |
| --- | --- |
| Frame shapes | **synthetic shape**, adapted from the i.MX95 M1 frames via `rpi5-bcm2712.xcheck` and `stm32mp257f-dk.xcheck`, rebuilt at 1024x600 (the frame file's header) |
| Topology lines of the frame file | **observed 2026-12-14** (fresh probe, `topologies/am62p-verdin.xcheck`), with scaling and the zpos range **read from source**. `real` does not use them; its capabilities come from the device. Only the `scaling=` and `profile` lines are taken from the file. |
| Assignments, verdicts, refusals and times in `result.txt` / `liftoff.out` | **observed (verdin-am62p, 2026-12-14)** |
| Display state, container state, unit states, versions | **observed (verdin-am62p, 2026-12-14)**, read only (docker inspect, systemd, sysfs) |
| Predictions | **read from source / inferred**, from `liftoff-board-expect-am62p-source.md`; triage in §5.0 |
| Source facts used in the triage | **read from source** (file and line named) or **inferred** |
| Host fake-model answers | not measured (no fake-driver replay of this frame file was made) |

## 3. Session, display state and verdict lines (2026-12-14)

**Before the session** (observed 2026-12-14, read only):
- `scripts/am62p-torizon-check.sh` printed `TORIZON UP`, `rc=0`, kernel `6.6.138-7.6.1`, `SYSTEMD running`, `remoteproc0 ... state offline` (`torizon-check.txt`, "before").
- `slint-fx-demo` was `Running true`, restart policy `unless-stopped`, `RestartCount 2`; `tailscale` was up. `display-manager` and `weston` were `inactive`. `card0-LVDS-1` was `enabled`, `dpms=On` (`container-before.txt`).
- The read-only probe (§1) ran while the container held card0 and needed no DRM master. It showed CRTC 38 active at 1024x600 with plane 31 attached (`probe-raw.txt`).

**Stop.** `scripts/display-guard.sh` and two helper scripts were copied to a `mktemp -d` directory under `/tmp` on the board.
The board helper ran `display-guard.sh detect` and `stop`, then `docker stop slint-fx-demo` only because `docker inspect` said it was running.
`display-stop.txt`, verbatim:

```
Mon Dec 14 04:19:30 UTC 2026
detect exit 0
DISPLAY-GUARD none
stop exit 0
```

`container-stop.txt`, verbatim:

```
Mon Dec 14 04:19:31 UTC 2026
container slint-fx-demo was running: true
slint-fx-demo
docker stop exit 0
running after stop: false
card0-LVDS-1 status=connected enabled=enabled dpms=On mode=1024x600
card0 openers: 0
tailscale Up 5 hours
```

The `card0 openers` count reads `/proc/*/fd` as the lease user, so it sees only that user's processes. It is not proof that no other process had card0 open.
The host session script (`helpers/host-session.sh.txt`) had an `EXIT` trap that runs the restore helper over ssh. So the container would also have been started again if the runner had failed or the session had been interrupted.
The `tailscale` container was not touched.

**The runner's own output** (`script-stdout.txt`, verbatim; exit status 0; host 2026-12-14 04:19:29Z to 04:20:06Z for the whole session):

```
SESSION start=2026-12-14 04:19Z (host UTC) kernel=6.6.138-7.6.1 device=/dev/dri/card0 iterations=100
DISPLAY-ACTIVE-UNITS: 
mode card0-LVDS-1 1024x600;
STEP driver_real exit=0
liftoff-crosscheck real: 35 frames, 100 iterations, driver tidss, result in result.txt
classes: advise-more-planes=34 not-compared(liftoff-skipped)=1
STEP liftoff-crosscheck exit=0
CLEANUP: board work directory removed
restore: ok
run: ok
```

The verdict lines, as printed by `scripts/liftoff-board-run.sh`:

```
restore: ok
run: ok
```

No `--display-unit` was given, so the runner stopped and started no unit; its `restore: ok` covers its own work directory.
`script-stderr.txt` is empty.

**Restore**, from the `EXIT` trap. `display-restore.txt`, verbatim:

```
Mon Dec 14 04:20:00 UTC 2026
DISPLAY-GUARD none
restore exit 0
```

`container-after.txt`, verbatim:

```
Mon Dec 14 04:20:00 UTC 2026
container slint-fx-demo was running before the run: true
slint-fx-demo
docker start exit 0
running after: true
slint-fx-demo StartedAt 2026-12-14T04:20:01.593965786Z RestartCount 0 Status running
slint-fx-demo Up 5 seconds
tailscale Up 5 hours
card0-LVDS-1 status=connected enabled=enabled dpms=On
```

The container restart line is **`docker start exit 0`, `running after: true`**. A later ssh read (04:21:16Z) showed `slint-fx-demo Up About a minute` (`torizon-check.txt`).
`RestartCount` went from 2 to 0. Docker resets it on a manual `docker start` (inferred; Docker not read). It does not mean the container restarted by itself.
No picture of the panel was taken in this session, so whether the demo was visible again was not checked. That is not measured.

**Board clean-up.** The guard directory was removed and checked gone. `ls -a /tmp` then had 7 entries, one fewer than at the start of the session, when the guard directory was there. No `liftoff-board.*`, guard or probe directory was left (observed 2026-12-14).

**Torizon after the session** (`torizon-check.txt`, "after", 04:21:15Z; observed 2026-12-14). Last lines of `am62p-torizon-check.sh`, verbatim:

```
KERNEL 6.6.138-7.6.1
UPTIME  04:21:15 up  5:11,  1 user,  load average: 1.38, 1.47, 3.17
SYSTEMD running
REMOTEPROC remoteproc0 name 79000000.r5f state offline firmware am62p-mcu-r5f0_0-fw
TORIZON UP
rc=0
```

The plain ssh read after it printed `6.6.138-7.6.1`, `ID=torizon`, `NAME="Torizon OS"`, `VERSION="7.6.1+build.38 (scarthgap)"` and ` 04:21:16 up  5:11`.
`PROC_UPTIME` went from 18553.75 s before to 18667.08 s after, the same ostree deployment (`* torizon ea00696984e9...`, `7.6.1+build.38-tcbuilder.20260708041001`) was booted, and the boot id was the same. **The board was not rebooted and never left its Torizon boot chain.**

Nothing was installed on the board. No module was loaded. No DRM, udev, seat, ostree or boot configuration was changed, and remoteproc and the R5F were not touched (`remoteproc0` `offline` before and after, as found).
No second attempt was made.

## 4. Summary (observed 2026-12-14)

| Class (`advise` against libliftoff) | Frames |
| --- | --- |
| `advise-more-planes` | 34 |
| `not-compared(liftoff-skipped)` | 1 (frame 29, `skipped:unsupported-format`) |

Class counts as printed: `advise-more-planes=34 not-compared(liftoff-skipped)=1` (35 frames).

**libliftoff** (observed verdin-am62p, 2026-12-14): `accept` on all 34 frames it ran, as libliftoff falls back to composition.
- It placed 0 layers on 31 frames: every layer was `composed`.
- It placed 1 layer on 3 frames, always on plane 31: the premultiplied top layer of `alpha-pixel` (frame 9) and `combo-blend-premultiplied` (frame 20), and the coverage layer of `combo-blend-coverage` (frame 21). The opaque layer of each of those frames was composed.
- No opaque layer was placed on any frame (§5.2).

**Rust planners** (observed verdin-am62p, 2026-12-14, 34 frames; frame 29 `buffer-14-not-made`):
- `advise` accepted all 34 frames. It placed every layer on 23 frames, and on `combo-off-screen` it placed the background and dropped the off-screen layer (1/1). On 11 frames it composed layers (frames 12-16, 19, 24, 30, 31, 32 and 34; observed 2026-12-14):
  - `combo-3-layers` to `combo-7-layers`, `combo-3-layers-beyond-planes`, `zpos-distinct-3`, `zpos-sparse-3`: the composition target on 31, the top layer on 41, the rest composed (`Combination`).
  - `zpos-inverted-3`: layer 0 (z 2, the full-screen background) on 41, the target on 31, layers 1 and 2 composed.
  - `combo-argb-opaque`: the AR24 `opaque` layer composed with `Static(BLEND)`.
  - `combo-rotate-90` (frame 24): the layer composed with `Static(TRANSFORM)`.
- `Engine::validate` accepted 23 frames and refused 11:
  - `NoPlane{IN_USE}` on the 9 frames with three or more layers (the plane-count frames and the three-layer `zpos-*` frames);
  - `NoPlane{BLEND}` on frame 19;
  - `NoPlane{TRANSFORM}` on frame 24.
- Where both accepted, `advise` and the engine gave the same assignment. `*_stable=1` on every frame, and every `advise_checks` is 1: no `TEST_ONLY` was refused, so no planner retried.
- **Scaling on 41 accepted** (observed 2026-12-14): `combo-upscale-2x` (128x75 to 256x150, XR24), `combo-downscale-2x` (128x75 to 64x37) and `combo-nv12-upscale-2x` (NV12 256x150 to 512x300), each with the background on 31. Plane 31 was never offered a scaled layer: in every frame the bottom layer went to 31 and the scaled one to 41. The lite pipe's size check (read from source, `tidss_dispc.c:2192-2199`) was not exercised.
- `combo-nv12` was accepted with NV12 on 41. `combo-partly-off-screen` was accepted with the small layer on 41.
- The assignment always follows the planes' read zpos 0 and 1: the layer with the higher `z` goes to 41 (`a-over-b`, `alpha-plane`, `alpha-pixel`, `zpos-bg-on-top-2`: layer 0 on 41, layer 1 on 31). No crossed zpos was ever asked of the kernel, because composition-drm sees zpos as fixed (§5.3).

**What the Rust `TEST_ONLY` requests asked** (read from source, `crates/composition-drm/src/lib.rs:1206-1234`, `1354-1366`, as on the 2026-12-13 DK page).
Every check request also sets the connector's `CRTC_ID`, the CRTC's `MODE_ID` and `ACTIVE=1`, with `TEST_ONLY | ALLOW_MODESET`.
Here the CRTC was already lit at the same 1024x600 mode, so those writes ask for no change of state. That they cost nothing measurable is inferred, not measured.

Timings, observed verdin-am62p, 2026-12-14. Conditions: governor `schedutil`, not pinned; container stopped; single boot; release builds as in §1.
- **Rust planners, 100 iterations each, medians (observed verdin-am62p, 2026-12-14):**
  - `advise`: 36.8-37.4 µs for 1 layer (frames 10, 17); 48.8-88.0 µs for 2 layers both placed (20 frames); 69.9 µs for `combo-off-screen` (one layer dropped); 65.9 / 80.3 / 102.8 / 134.7 / 213.9 µs for `combo-3-layers` … `combo-7-layers` (one layer placed, the rest composed).
  - `Engine::plan+validate`, accepted frames: 37.4-89.7 µs (23 frames).
  - Static refusals, with no `TEST_ONLY` sent (11 frames): 4.0-10.2 µs (observed verdin-am62p, 2026-12-14).
  - The `advise` medians of the 20 two-layer frames form two groups: 48.8-54.7 µs (15 frames) and 80.8-88.0 µs (frames 2, 3, 21, 22, 27). Why is not measured; the unpinned `schedutil` clock is one possible cause (inferred).
  - p99 is at most 287.3 µs (`advise`, frame 16) and 240.8 µs (engine, frame 3), observed verdin-am62p, 2026-12-14.
- **libliftoff, one sample per frame** (the C driver's own figures; observed verdin-am62p, 2026-12-14): `test_ns` 22.4-74.2 µs, `apply_ns` 20.3-75.5 µs over the 34 frames it ran. The median over frames is 32.0 µs (`test`) and 32.6 µs (`apply`). These are single samples, not medians over iterations, so they are not comparable one-to-one with the Rust medians.
- On 31 of those 34 frames libliftoff placed nothing, so its time is mostly the cost of trying and refusing every layer-plane pair in user space (§5.2; inferred).

## 5. Triage (run of 2026-12-14)

Each row below is a frame where `advise`, `Engine::plan` + `validate` and libliftoff disagree with each other.
Classes used: **expected model difference**, **hardware rule**, **harness artefact**, **lead**.
**Prediction column: filled in §5.0** (triage against [`liftoff-board-expect-am62p-source.md`](liftoff-board-expect-am62p-source.md)). Sections 5.1 to 5.4 keep their original classification.

### 5.0 Triage against the read-from-source predictions (2026-12-14)

Prediction source: [`liftoff-board-expect-am62p-source.md`](liftoff-board-expect-am62p-source.md), called EXP below. Its cells are tagged **inferred** or **read from source** by that page, and it states that nothing on it is observed. Observed cells are from the run of 2026-12-14. Nothing new was measured for this triage: every observed figure was re-read from the raw files in `liftoff-board-verdin-am62p-2026-12-14/`. Verdicts: **matches**, **contradicts**, **cannot be compared** (with the reason).

**Which cases the board matched** (observed 2026-12-14, and the file each was read from):

| EXP choice | Board | Observed evidence | Verdict |
| --- | --- | --- | --- |
| §3.1 **Case X** (opaque value 2 is outside the enum) against Case Y | **Case X** | `driver.err` line 2: `pixel blend mode values from the device: opaque=2 premul=0 coverage=1`. `probe-raw.txt` lines 65 and 87: `pixel blend mode: mutable enum [Pre-multiplied=0, Coverage=1]` on both planes. So `opaque=2` is not an enum value, and the driver's own numbering (premul 0, coverage 1, none 2) is the kernel's. | matches |
| §5 **SC-A** (the file's first `scaling=` allows 2x up and 2x down) against SC-B (none) | **SC-A** | `result.txt` line `# options: profile=Generic scaling=up:0x100000/down:0x40000` (16x up, 4x down, in 16.16). It comes from plane 41's line in the frame file, as the file's comment says. | matches |
| §4 plane count **2, one CRTC** | **2 planes, one CRTC** | `result.txt`: `# device-outputs: 38`, `# device-planes: 31,41`. `probe-raw.txt` line 3 and 5: both planes `outputs 0b1`. | matches |
| §0 kernel: board kernel equals TDX 6.6.163 | **differs** | `header.txt` and `torizon-check.txt`: `KERNEL 6.6.138-7.6.1`. EXP read the Toradex tree at commit `9764efd3fe8e` (Makefile 6.6.163). | contradicts the inferred equality (see 5.5, item 3) |

**Row-by-row triage.** "EXP row" names the row of EXP §5 (or the EXP section) the prediction is read from. Observed cells are `result.txt` (Rust planners) and `liftoff.out` (libliftoff), frame numbers as in §9.

| Frame(s) | EXP row, prediction (inferred) | Observed 2026-12-14 (raw file) | Verdict |
| --- | --- | --- | --- |
| 0 `two-planes`, 1 `rotate`, 2-5 `move-*` | EXP §5 rows `two-planes`, `rotate`, `move-*`: libliftoff accept 0/2; advise accept 2/2; engine accept | `liftoff.out`: `placed=0/2`, both layers composed. `result.txt`: `advise_placed=2/2`, `engine=accept`, planes `0:31,1:41` | matches (Case X) |
| 6 `a-over-b`, 7 `b-over-a`, 33 `zpos-bg-on-top-2` | EXP rows `a-over-b`, `b-over-a`, `zpos-bg-on-top-2`: libliftoff 0/2; advise 2/2 "core writes zpos 0/1 on the planes it picks"; engine accept ("the S7-3 case on the kernel side") | `liftoff.out`: `placed=0/2`. `result.txt`: `advise_placed=2/2`, `engine=accept`, planes `0:41,1:31` (frames 6, 33) and `0:31,1:41` (frame 7) | verdicts **match**. The mechanism **contradicts**: core wrote no zpos, because it reads zpos as fixed (§5.3; `probe-raw.txt` lines 61 and 83 type it `boolean`). EXP §3.2 and these rows say core writes 0 and 1. The kernel was not asked to restack, so the S7-3 kernel check was not made (not measured) |
| 8 `alpha-plane`, 18 `combo-plane-alpha-50` | EXP rows `alpha-plane`, `combo-plane-alpha-50`: libliftoff 0/2; advise 2/2; kernel accepts | `liftoff.out`: `placed=0/2`. `result.txt`: advise 2/2, engine accept. | matches. The `0x80` register value (EXP L4) cannot be compared: it is not visible through `TEST_ONLY` |
| 9 `alpha-pixel` | EXP row `alpha-pixel`: libliftoff 1/2, the AR24 `premul` layer placed, the XR24 layer composed; advise 2/2 | `liftoff.out`: `placed=1/2 planes=0:31,1:- composed=1`. `result.txt`: `advise_placed=2/2`, planes `0:41,1:31` | matches. EXP did not predict which plane: libliftoff chose the primary 31 (observed). Cannot be compared on the plane |
| 10 `combo-1-layer-full`, 17 `combo-1-layer-partial` | EXP rows: libliftoff 0/1; advise 1/1; engine accept | `liftoff.out`: `placed=0/1`. `result.txt`: advise 1/1 on plane 31, engine accept | matches. The kernel accepted a single layer on the primary. Uncovered pixels black (EXP T8): not measured |
| 11 `combo-2-layers` | EXP row `combo-2-layers`: libliftoff 0/2; advise 2/2; engine accept | `liftoff.out`: `placed=0/2`. `result.txt`: 2/2 on `0:31,1:41` | matches |
| 12-16 `combo-3-layers` … `combo-7-layers`, 34 `combo-3-layers-beyond-planes`, 30 `zpos-distinct-3`, 32 `zpos-sparse-3` | EXP rows: libliftoff accept 0/n; advise accept, 1 direct plus the target, the rest composed; engine **reject `NoPlane`** | `liftoff.out`: `placed=0/n`. `result.txt`: `advise_placed=1/n`, `advise_target=31`, top layer on 41, blockers `Combination`; `plan=reject:NoPlane{layer:2;reasons:IN_USE}` | matches. EXP §4 allowed a 4-layer name for the beyond-planes frame; the file renamed it to 3 layers (`combo-3-layers-beyond-planes`), the shape EXP §4 gives for P = 2 |
| 31 `zpos-inverted-3` | EXP row: libliftoff 0/3; advise 1 direct plus target, "the full-screen layer's plane at the higher zpos"; engine reject `NoPlane` | `liftoff.out`: `placed=0/3`. `result.txt`: `advise_planes=0:41,1:-,2:-`, target 31, `plan=reject:NoPlane{layer:0;reasons:IN_USE}` | matches (the full-screen layer 0 went to 41) |
| 19 `combo-argb-opaque` | EXP row: libliftoff 0/2; advise 1/2, AR24 layer composed (`BLEND`); engine **reject `NoPlane` `BLEND`** | `liftoff.out`: `placed=0/2`. `result.txt`: `advise_placed=1/2`, `advise_blockers=1:Static(BLEND)`, `plan=reject:NoPlane{layer:1;reasons:BLEND}` | matches. The kernel column ("accepts AR24 with whatever blend the plane holds") was not asked, so it cannot be compared |
| 20 `combo-blend-premultiplied` | EXP row: libliftoff 1/2, AR24 placed, background composed; advise 2/2; engine accept | `liftoff.out`: `placed=1/2 planes=0:-,1:31 composed=0`. `result.txt`: 2/2 on `0:31,1:41`, engine accept | matches |
| 21 `combo-blend-coverage` | EXP row: libliftoff 1/2 with the device's Coverage value; advise 2/2; engine accept "unlike LTDC" | `liftoff.out`: `placed=1/2 planes=0:-,1:31 composed=0`. `result.txt`: 2/2 on `0:31,1:41`, engine accept | matches. The kernel accepted a Coverage `TEST_ONLY` on both planes. Whether an XRGB background under Coverage is opaque: not measured, as EXP said |
| 22 `combo-upscale-2x`, 23 `combo-downscale-2x` | EXP rows, SC-A: libliftoff 0/2; advise 2/2 (a lite-plane `EINVAL` try "may show"); engine accept; the scaled layer on the overlay | `liftoff.out`: `placed=0/2`. `result.txt`: 2/2 on `0:31,1:41`, `advise_refusals=-`, `advise_checks=1`, `engine_refusals=-` | matches. The possible `EINVAL` try on the lite plane did not occur (no refusal at all). The lite plane's refusal (EXP L1, T3) was not exercised, so the kernel column "`EINVAL` on `vidl1`" cannot be compared (not measured; lead L-c) |
| 28 `combo-nv12-upscale-2x` | EXP row, SC-A: libliftoff 0/2; advise 2/2 with NV12 on the overlay; engine accept | `liftoff.out`: `placed=0/2`. `result.txt`: 2/2 on `0:31,1:41`, no refusal | matches. "`EINVAL` on `vidl1`" not asked: cannot be compared |
| 27 `combo-nv12` | EXP row: libliftoff 0/2; advise 2/2; engine accept | `liftoff.out`: `placed=0/2`. `result.txt`: 2/2, engine accept | matches. Whether the lite pipe renders YUV (EXP T12, "unknown") stays unknown: not measured |
| 24 `combo-rotate-90` | EXP row: libliftoff 0/2; advise 1/2 composed (`TRANSFORM`); engine **reject `TRANSFORM`** | `liftoff.out`: `placed=0/2`. `result.txt`: `advise_placed=1/2`, `advise_blockers=1:Static(TRANSFORM)`, `plan=reject:NoPlane{layer:1;reasons:TRANSFORM}` | matches. No rotation property on either plane (`probe-raw.txt`), as EXP T6 read from source |
| 25 `combo-off-screen` | EXP row: libliftoff 0/2; advise 1/1, the invisible layer dropped; engine accept, background only | `liftoff.out`: `placed=0/2`. `result.txt`: `advise_placed=1/1`, plane `0:31`, `engine=accept` | matches |
| 26 `combo-partly-off-screen` | EXP row: libliftoff 0/2; advise 2/2, clipped; engine accept | `liftoff.out`: `placed=0/2`. `result.txt`: 2/2 on `0:31,1:41`, engine accept | matches |
| 29 `combo-unsupported-format-HWLX` | EXP row: skip in all three (`buffer-14-not-made`, `unsupported-format`) | `result.txt`: `skipped=buffer-14-not-made liftoff=skipped:unsupported-format class=not-compared(liftoff-skipped)` | matches |
| Tally: libliftoff | EXP "Predicted tally": 34 accept, 1 skip; 31 place nothing; frames 9, 20, 21 place 1 of 2 | `liftoff.out`: 34 `accept`, 1 `skipped:unsupported-format`; `placed=0/n` on 31 frames; `placed=1/2` on frames 9, 20, 21 | matches |
| Tally: advise, engine | EXP tally: advise 34 accept, 1 skip; engine SC-A 23 accept, 11 reject (9 `NoPlane`, 1 `BLEND`, 1 `TRANSFORM`), 1 skip | `result.txt`: `advise=accept` on 34, `engine=accept` on 23 and `engine=reject` on 11, the nine `NoPlane` frames being 12-16, 30, 31, 32, 34 | matches |
| Tally: classes | EXP tally: `advise-more-planes` on almost every frame in Case X | `result.txt` last lines: `advise-more-planes=34 not-compared(liftoff-skipped)=1` | matches. As EXP §3.1 says, this is the encoding effect of Case X, not a planner weakness (§5.2) |
| L8: a request that enables no plane on an active CRTC | EXP §3.1 settles item (3), and the tally: if the kernel refuses it, the 31 frames read `reject:EINVAL` | `liftoff.out`: `verdict=accept` on all 34 frames, none `reject` | cannot be compared: libliftoff's log was not captured, so whether any request with no plane was sent is not known (inferred). No `reject` appeared, which is what EXP predicted if L8 holds |
| zpos range (EXP L3, T7, §3.2) | zpos mutable on both planes, 0..1 | `probe-raw.txt` lines 61, 83: `zpos: mutable boolean value 0` and `value 1`. The range 0..1 is only implied by the boolean type | matches for "mutable"; the range endpoint is not read from the probe (inferred from the type) |
| Timings | EXP gives none (not measured) | §4 | cannot be compared |
| Kernel column, libliftoff frames 9, 20, 21 | EXP: kernel accepts | `liftoff.out`: `verdict=accept` with a layer placed on plane 31 (the `TEST_ONLY` passed) | matches for those three frames. Every other kernel column: no libliftoff request reached the kernel for an opaque layer (§5.2), and the Rust requests were accepted wherever core placed a layer |

### 5.5 Predictions that turned out wrong, and proposed corrections (not applied)

The EXP page was not edited. These are proposals for its owner, each with the observed evidence (2026-12-14):

1. **EXP §3.2 and rows `a-over-b`, `b-over-a`, `zpos-bg-on-top-2` ("core writes zpos 0/1").** Observed: core wrote none, because composition-drm reads a two-plane 0..1 zpos as fixed (§5.3; `probe-raw.txt` lines 61, 83; read from source for the cause). Proposed text: "composition-drm reads a mutable 0..1 zpos as fixed (the `drm` crate types it Boolean), so core writes no zpos on tidss; S7-3 is not exercised on the kernel side".
2. **EXP §3.1 and G2 (numbering).** EXP's Case X rested on the driver comment; the repository's other note (`libliftoff-c4226a7.md`: None 0, premul 1, coverage 2) disagrees. Observed in `driver.err` and `probe-raw.txt`: premul 0, coverage 1, and `opaque=2` is outside the enum. So the driver comment is right for this kernel and the note is wrong here. Proposed: mark G2 settled for tidss, and correct or caveat the note (a proposal for a page this item does not touch).
3. **EXP §0 kernel line.** The inferred equality with TDX 6.6.163 does not hold: the board reports `6.6.138-7.6.1` (`header.txt`, `torizon-check.txt`). Every "read from source" row is a reading of 6.6.163. Where it matches the observation it is consistent, but the two kernels were not compared, so the rows keep that caveat. Proposed: say "read at 6.6.163; the board runs 6.6.138-7.6.1".
4. **EXP §3.3 (a lite-plane `EINVAL` try "may show" in the refusals).** Observed: none (`advise_refusals=-` on frames 22, 23, 28). Not wrong (EXP hedged), but its premise was a try on plane 31 first; in this run core placed the bottom layer on 31 and the scaled layer on 41 in one `TEST_ONLY`. Proposed: say the refusal path is not reached when the bottom layer is the unscaled one.
5. **EXP §4 beyond-planes name.** EXP kept the possibility of `combo-4-layers-beyond-planes`; the file has `combo-3-layers-beyond-planes`. No correction beyond noting the name.

No predicted verdict (accept, reject, class, tally) of EXP §5 was wrong: 0 of 35 frames disagree on the verdict. The corrections concern mechanism, numbering and the kernel version.

Proposed edits to `docs/platform-capabilities.md` and `docs/open-issues.md` from this triage (proposals; the page §6 already holds the rest, and none of them is applied):
- `docs/platform-capabilities.md`, AM62P Linux section, blend row: add "the prediction page's Case X held on the board: premul 0, coverage 1, no None (observed verdin-am62p, 2026-12-14); the kernel numbering of the driver comment is right for 6.6.138-7.6.1".
- `docs/open-issues.md`, WP5-04: add "the AM62P prediction page matched on all 35 frames' verdicts (observed 2026-12-14, triage in `liftoff-board-verdin-am62p-2026-12-14.md` §5.0); wrong: the mechanism of core's zpos writes (item 1), the kernel version (item 3)".

Not settled by this run, so a rerun is needed: the kernel's answer to a lite-plane scaled layer (EXP L1), to a request that enables no plane (L8), to NV12 on the lite plane (T12), and the libliftoff leg for `opaque` layers (lead L-a).

### 5.1 Disagreements between the Rust planners (2026-12-14)

| Frame | What differs (observed verdin-am62p, 2026-12-14) | Class | Triage and evidence |
| --- | --- | --- | --- |
| 12-16 `combo-3-layers` … `combo-7-layers`, 34 `combo-3-layers-beyond-planes`, 30 `zpos-distinct-3`, 32 `zpos-sparse-3` | `advise` accepts with the top layer on 41 and the target on 31; the rest are composed (`Combination`). The engine refuses with `NoPlane{layer:2;reasons:IN_USE}`. | **hardware rule** (2 planes) and **expected model difference** | `advise` splits a frame and `Engine::plan` is binding, as on every board. Two planes leave one for a layer once the composition target takes the other. |
| 31 `zpos-inverted-3` | `advise` puts layer 0 (the full-screen background, z 2) on 41 and the target on 31, and composes layers 1 and 2. The engine refuses `NoPlane{layer:0;reasons:IN_USE}`. | **hardware rule** and **expected model difference** | As the row above; the layer with the highest `z` is the one kept on a plane. |
| 19 `combo-argb-opaque` | `advise` 1/2, the AR24 layer composed with `Static(BLEND)`. The engine refuses `NoPlane{BLEND}`. | **hardware rule** | tidss offers no `None` blend mode (observed in `probe-raw.txt`, 2026-12-14; read from source, [`am62p-dss-limits-source.md`](am62p-dss-limits-source.md) §5). An AR24 layer asked to be opaque cannot be shown as opaque by either mode, so core refuses it. The XR24 `opaque` layers of the other frames have no alpha, so premultiplied scan-out shows them as opaque, and core places them (inferred from the observed accepts). |
| 24 `combo-rotate-90` | `advise` 1/2 `Static(TRANSFORM)`; the engine refuses `NoPlane{TRANSFORM}`. | **hardware rule** | No rotation property on either plane (observed 2026-12-14; read from source). Real mode reports no rotation in any case (`crates/composition-drm/src/lib.rs:14`). |

### 5.2 Disagreements with libliftoff (2026-12-14)

| Frame | What differs (observed verdin-am62p, 2026-12-14) | Class | Triage and evidence |
| --- | --- | --- | --- |
| 31 frames: every frame except 9, 20, 21 and 29 | Rust planners place every XR24 `opaque` layer (up to 2/2); libliftoff `accept 0/n`, every layer composed. | **harness artefact** and **lead L-a** | `driver_real` sets `pixel blend mode` from the device enum and keeps the kernel default `opaque=2` when the enum has no `None` (`c/real/driver_real.c:469-501`, `762-765`; `driver.err`). libliftoff checks an enum value against the plane's enum before it adds the property, and refuses it with `-EINVAL` (`plane.c:220-231`, `260-279` at `c4226a7`). The allocator logs "incompatible properties" and tries the next plane (`alloc.c:526-532`), so no `TEST_ONLY` is sent for an opaque layer on any plane. That no request was sent is inferred from the source and from `placed=0`; the libliftoff log was not captured. This is the real-kernel form of the host lead `findings/L1-opaque-blend-without-blend-property.xcheck` (the device here has a blend property, but without `None`). The kernel was never asked, so this says nothing about tidss. |
| 9 `alpha-pixel` | Rust: 2/2, layer 0 (AR24 premultiplied, z 1) on 41, layer 1 on 31. libliftoff: 1/2, layer 0 on **31**, layer 1 composed. | **harness artefact** (as above) and an **observation** on zpos | The opaque layer 1 cannot be placed by libliftoff (row above). libliftoff then put the top layer on the primary 31. `driver_real` writes layer `zpos` = rank by `z` (`driver_real.c:737-762`), so layer 0 asked for zpos 1 on plane 31, inside the kernel's writable range 0..1, and the kernel accepted the `TEST_ONLY`. The zpos written is inferred from the source; `liftoff.out` does not print it. The Rust side could not have made that choice, because it reads plane 31's zpos as fixed 0 (§5.3). |
| 20 `combo-blend-premultiplied`, 21 `combo-blend-coverage` | Rust: 2/2, background on 31, AR24 layer on 41. libliftoff: 1/2, the AR24 layer on **31**, background composed. | **harness artefact** (as above) | Coverage was accepted by the kernel on plane 31 through libliftoff (frame 21). The Rust side asked coverage on 41 and the kernel accepted that too. So both pipes accepted a `Coverage` blend in `TEST_ONLY` (observed 2026-12-14). |
| 29 `combo-unsupported-format-HWLX` | All three skip: `buffer-14-not-made` on the Rust side, `skipped:unsupported-format` in libliftoff. | **harness artefact** (by design) | The fourcc is not a real one. |

**No disagreement came from the kernel.** No Rust request was refused and every libliftoff difference is explained by the blend value above (observed verdin-am62p, 2026-12-14; the explanation is read from source).
So this run does not yet compare the two planners on tidss. A rerun with frames whose layers ask `premul` (or with `driver_real` mapping `opaque` to `Pre-multiplied` when the enum has no `None`) would, see lead L-a.

### 5.3 composition-drm reads tidss's zpos as fixed (2026-12-14)

- **Observed 2026-12-14:** the probe prints `zpos fixed 0` (plane 31) and `zpos fixed 1` (plane 41). The raw view prints `zpos: mutable boolean value 0` and `value 1` (`probe-raw.txt`).
- **Read from source:** tidss calls `drm_plane_create_zpos_property(plane, ..., 0, num_planes - 1)`, a mutable range 0..1 for two planes ([`am62p-dss-limits-source.md`](am62p-dss-limits-source.md) §5). The `drm` crate 0.15.0 types any range property with min 0 and max 1 as `ValueType::Boolean` (`src/control/mod.rs:476-479`). composition-drm accepts only `ValueType::UnsignedRange` as a writable zpos and reads everything else as `Zpos::Fixed(value)` (`crates/composition-drm/src/lib.rs:597-606`).
- **Effect** (observed and inferred): on every two-plane device with a writable zpos, the Rust side sees the current stacking as fixed. It never offers the primary 31 a layer above the overlay 41, and it never writes zpos. In this run that changed no verdict, because putting the higher-`z` layer on 41 was always possible. libliftoff, which reads the range through libdrm, did use the range (frame 9, §5.2). A frame whose upper layer can go only on 31 would show the difference. One example is a scaled bottom layer (only 41 scales) under an unscaled top layer: the scaled layer needs 41 below 31, which a fixed zpos forbids. None of the 35 frames is such a frame.
- **Class: lead L-b** (a composition-drm defect, not a hardware rule). It is not fixed here; changing `crates/` is outside this item.

### 5.4 Leads for the planner (not done here)

- **L-a The libliftoff leg needs a blend value tidss has.** `driver_real` should map `opaque` to `Pre-multiplied` when the device's `pixel blend mode` enum has no `None`, or leave the property unset, which the kernel then keeps at its current value. An XR24 buffer has no alpha, so either way it scans out opaque (inferred). The other option is an AM62P frame file whose XR24 layers say `blend=premul`. Either is a tool or frame change. The tool change is outside this item; the frame file of this item was kept in the shape of the other boards' files, so that the boards stay comparable.
- **L-b composition-drm should read a 0..1 range zpos as a range.** It should check the property's `RANGE` flag through the raw property rather than `ValueType` (§5.3). The same two-plane drivers (any driver with exactly two planes and a mutable zpos) are affected.
- **L-c The lite pipe's scaling refusal is untested.** No frame put a scaled layer where only plane 31 could take it. A frame with a scaled bottom layer and an unscaled top layer would ask the kernel whether 31 refuses scaling (read from source: `-EINVAL`). Core would place the scaled layer on 41 if L-b were fixed; today it puts the bottom layer on 31 and the kernel would answer.
- **L-d The runner writes its verdict lines to stdout only** (as on the 2026-12-13 DK page, its L-c). They were copied to `summary.txt` by hand.
- **L-e The runner does not handle Docker.** The container was stopped and started by a host session script with an `EXIT` trap (`helpers/`), outside `scripts/liftoff-board-run.sh`. A `--display-container NAME` option would make this the runner's own restore. This item did not change any script.

## 6. Proposed edits (not applied)

These are proposals for the owners of the two pages. Neither page was edited by this item.

**`docs/platform-capabilities.md`, section "TI AM62P (DSS, Toradex Verdin AM62P)", subsection "TI AM62P, Linux (Toradex BSP kernel), read from source".** Add the following to the named rows, tagged A53 portability evidence and not M3:
- Row "Plane count on the board": "2 planes on CRTC 38: 31 (primary) and 41 (overlay), both `possible_crtcs` 0b1; LVDS-1 1024x600 @ 58.843 Hz, one mode (observed verdin-am62p, 2026-12-14, probe of the A53 Linux path, [`liftoff-board-verdin-am62p-2026-12-14.md`](liftoff-board-verdin-am62p-2026-12-14.md))".
- Row "Scaling, on the board": "`TEST_ONLY` accepted a 2x upscale, a 2x downscale (XR24) and a 2x NV12 upscale on overlay 41 (observed verdin-am62p, 2026-12-14, same page); the lite plane's refusal not asked; the panel picture not measured".
- Row "Blend modes, on the board": "the kernel enum offers `Pre-multiplied=0` and `Coverage=1` only (observed verdin-am62p, 2026-12-14, raw probe); `TEST_ONLY` accepted Coverage on planes 31 and 41 (observed verdin-am62p, 2026-12-14)".
- Row "zpos": "the running kernel exposes zpos as mutable with current values 0 (31) and 1 (41) (observed verdin-am62p, 2026-12-14); `TEST_ONLY` accepted zpos 1 on the primary 31 through libliftoff, with 41 unused (inferred from the driver's zpos rule, same page §5.2)".
- Row "Rotation": add "no rotation property on either plane (observed verdin-am62p, 2026-12-14, raw probe)".

**`docs/open-issues.md`, section "WP5: AGL upstream-readiness".**
- WP5-04: add "Verdin AM62P (tidss, A53 Linux path) 35 frames, observed (verdin-am62p, 2026-12-14): `advise-more-planes` 34, `not-compared` 1. libliftoff placed no `opaque` layer, because tidss has no `None` blend mode and `driver_real` asks value 2 (harness artefact, lead L-a of that page); no Rust request was refused by the kernel. A53 portability evidence, not M3."
- WP5-06: add "Verdin AM62P (verdin-am62p, 2026-12-14): Rust planner medians over 100 iterations 36.8-89.7 µs per accepted frame; libliftoff single samples `test` 22.4-74.2 µs, mostly frames where it placed nothing, so not a like-for-like comparison."
- A new row, or a note under WP5-04: "composition-drm reads a 0..1 range zpos as fixed (the `drm` crate types it as Boolean); seen on tidss, 2026-12-14, lead L-b of the AM62P page".

## 7. Limits of this run (2026-12-14)

- This is one run on one boot of one board. Assignments and verdicts are observations of this kernel only.
- **The planners were not compared on equal terms.** libliftoff could place only premultiplied and coverage layers (§5.2). So the 34 `advise-more-planes` rows say nothing about libliftoff's allocation on tidss.
- **A53 Linux path only.** No R5F, remoteproc, yakogl or M3-03 scene was used. Nothing here counts toward M3, and no hardware milestone is claimed.
- The Rust times are medians over 100 iterations at an unpinned `schedutil` clock. The libliftoff times are single samples.
- The frame shapes are synthetic, on an observed device. This is not a compositor workload.
- No picture was checked and none was made: nothing was committed. A `TEST_ONLY` accept is not a picture.
- Whether the panel showed the fbdev framebuffer while the container was stopped was not checked (not measured). That the CRTC stayed lit is observed through the sysfs `enabled` / `dpms` lines and through `driver_real` not skipping any frame as `crtc-inactive`. That the fbdev emulation kept it lit is inferred (`/proc/fb` lists `tidssdrmfb`; no DRM core source was read).

## 8. Method (2026-12-14)

The ssh destination is written `<board>`. The board work directories are written `$P` (probe), `$G` (guard and helpers) and the runner's own `mktemp` directory.

```
# host
bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh            # cross mode; -> liftoff-real-driver
scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml   # -> liftoff-crosscheck
scripts/cross-aarch64.sh -p composition-drm --example probe       # -> probe
# bin dir under the dependency cache: driver_real (= liftoff-real-driver), liftoff-crosscheck
ssh <board> -- mktemp -d /tmp/lp.XXXXXX                            # -> $P; probe copied there
ssh <board> -- '$P/probe /dev/dri/card0'; ssh <board> -- '$P/probe --raw /dev/dri/card0'; ssh <board> -- 'rm -rf $P'
cargo run -- convert fixtures/am62p-verdin-2026-12-14.probe.txt   # then edited by hand -> topologies/am62p-verdin.xcheck
# frames/board/verdin-am62p.xcheck generated from the rpi5/DK frame set at 1024x600 (its header)
(cd tools/liftoff-crosscheck && cargo test)
bash scripts/liftoff-board-run.sh --dry-run ... > OUT/dry-run.txt
AM62P_SSH_DEST=<board> sh scripts/am62p-torizon-check.sh          # before
ssh <board> -- mktemp -d /tmp/lg.XXXXXX                            # -> $G; display-guard.sh and the two helpers copied there
ssh <board> -- 'docker inspect ...; docker ps; systemctl is-active ...; sysfs'   # -> container-before.txt
BOARD=<board> WORK=... bash host-session.sh REPO OUT BIN $G       # helpers/host-session.sh.txt:
#   trap restore EXIT  (restore = ssh <board> -- sh $G/board-restore.sh $G: display-guard restore; docker start slint-fx-demo)
#   ssh <board> -- sh $G/board-stop.sh $G   (display-guard detect/stop; docker stop slint-fx-demo only if running)
#   BOARD_SSH=<board> bash scripts/liftoff-board-run.sh --bin-dir BIN \
#       --frames tools/liftoff-crosscheck/frames/board/verdin-am62p.xcheck \
#       --device /dev/dri/card0 --iterations 100 --out docs/liftoff-board-verdin-am62p-2026-12-14
ssh <board> -- 'rm -rf $G; ls -d $G; ls -a /tmp'
AM62P_SSH_DEST=<board> sh scripts/am62p-torizon-check.sh          # after
ssh <board> -- 'date -u; uname -r; grep ... /etc/os-release; uptime; ...'
# every file through scripts/redact-board-log.sh (no change); check-no-board-secrets.sh and check-no-farm-ids.sh: clean
python3 -I scripts/liftoff-real-table.py --board verdin-am62p docs/liftoff-board-verdin-am62p-2026-12-14/result.txt
```

The dependency cache was empty at the start. The build script fetched libliftoff `c4226a7`, libdrm `25dec5b9` and the Debian arm64 sysroot and binutils into it, as documented.
No build tree was under `/tmp`: the driver was built in `$TMPDIR` and the harness and probe in the workspace's `target/`.

## 9. Per-frame tables (observed verdin-am62p, 2026-12-14)

These tables were made with `python3 -I scripts/liftoff-real-table.py --board verdin-am62p docs/liftoff-board-verdin-am62p-2026-12-14/result.txt`.
The output is unchanged, except that its first heading (`## result.txt`) is left out.
The libliftoff `median` and `p99` columns hold the C driver's single `test` and `apply` samples, as the script labels them.

### Versions and run

| key | value |
|---|---|
| format | liftoff-crosscheck real 1 |
| date | 2026-12-14 |
| kernel | Linux 6.6.138-7.6.1 aarch64 |
| driver | tidss |
| device | /dev/dri/card0 |
| libliftoff | c4226a7 (v0.5.0), joined from the C driver's output |
| input | frames.xcheck |
| origin | observed 2026-12-14 fresh probe of the Verdin AM62P (fixtures/am62p-verdin-2026-12-14.probe.txt); scaling and zpos range read from am62p-dss-limits-source.md; frame shapes synthetic |
| options | profile=Generic scaling=up:0x100000/down:0x40000 |
| compose-target | XR24 linear opaque, the size of the output |
| device-outputs | 38 |
| device-planes | 31,41 |
| iterations | 100 |
| board label | verdin-am62p |

Timing: observed 2026-12-14; wall time (std::time::Instant) around one call with its TEST_ONLY checks, median and p99 over 100 iterations, release build; liftoff_apply_ns and liftoff_test_ns are the C driver's own figures

Claim: one device, kernel and boot; TEST_ONLY only, nothing committed; no hardware milestone is claimed

Note: buffer 14 not made: unknown fourcc

### Frame 0 `two-planes`

layers=2 alpha0=- class=`advise-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:31 1:41 | - | - | 54.7 us observed (verdin-am62p, 2026-12-14) | 118.6 us observed (verdin-am62p, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:31 1:41 | - | - | 56.1 us observed (verdin-am62p, 2026-12-14) | 109.8 us observed (verdin-am62p, 2026-12-14) |
| libliftoff | accept | 0/2 | 0:- 1:- | 0,1 | - | test 73.9 us observed (verdin-am62p, 2026-12-14) (single sample) | apply 54.2 us observed (verdin-am62p, 2026-12-14) (single sample) |

### Frame 1 `rotate`

layers=2 alpha0=- class=`advise-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:31 1:41 | - | - | 54.6 us observed (verdin-am62p, 2026-12-14) | 72.4 us observed (verdin-am62p, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:31 1:41 | - | - | 56.0 us observed (verdin-am62p, 2026-12-14) | 166.5 us observed (verdin-am62p, 2026-12-14) |
| libliftoff | accept | 0/2 | 0:- 1:- | 0,1 | - | test 47.6 us observed (verdin-am62p, 2026-12-14) (single sample) | apply 36.3 us observed (verdin-am62p, 2026-12-14) (single sample) |

### Frame 2 `move-0`

layers=2 alpha0=- class=`advise-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:31 1:41 | - | - | 87.7 us observed (verdin-am62p, 2026-12-14) | 130.4 us observed (verdin-am62p, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:31 1:41 | - | - | 89.7 us observed (verdin-am62p, 2026-12-14) | 108.3 us observed (verdin-am62p, 2026-12-14) |
| libliftoff | accept | 0/2 | 0:- 1:- | 0,1 | - | test 54.4 us observed (verdin-am62p, 2026-12-14) (single sample) | apply 42.9 us observed (verdin-am62p, 2026-12-14) (single sample) |

### Frame 3 `move-900`

layers=2 alpha0=- class=`advise-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:31 1:41 | - | - | 88.0 us observed (verdin-am62p, 2026-12-14) | 105.7 us observed (verdin-am62p, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:31 1:41 | - | - | 89.5 us observed (verdin-am62p, 2026-12-14) | 240.8 us observed (verdin-am62p, 2026-12-14) |
| libliftoff | accept | 0/2 | 0:- 1:- | 0,1 | - | test 39.3 us observed (verdin-am62p, 2026-12-14) (single sample) | apply 33.3 us observed (verdin-am62p, 2026-12-14) (single sample) |

### Frame 4 `move-1800`

layers=2 alpha0=- class=`advise-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:31 1:41 | - | - | 49.4 us observed (verdin-am62p, 2026-12-14) | 101.5 us observed (verdin-am62p, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:31 1:41 | - | - | 50.1 us observed (verdin-am62p, 2026-12-14) | 60.7 us observed (verdin-am62p, 2026-12-14) |
| libliftoff | accept | 0/2 | 0:- 1:- | 0,1 | - | test 32.2 us observed (verdin-am62p, 2026-12-14) (single sample) | apply 29.2 us observed (verdin-am62p, 2026-12-14) (single sample) |

### Frame 5 `move-2700`

layers=2 alpha0=- class=`advise-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:31 1:41 | - | - | 48.8 us observed (verdin-am62p, 2026-12-14) | 50.6 us observed (verdin-am62p, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:31 1:41 | - | - | 50.0 us observed (verdin-am62p, 2026-12-14) | 92.2 us observed (verdin-am62p, 2026-12-14) |
| libliftoff | accept | 0/2 | 0:- 1:- | 0,1 | - | test 27.5 us observed (verdin-am62p, 2026-12-14) (single sample) | apply 29.3 us observed (verdin-am62p, 2026-12-14) (single sample) |

### Frame 6 `a-over-b`

layers=2 alpha0=- class=`advise-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:41 1:31 | - | - | 48.9 us observed (verdin-am62p, 2026-12-14) | 50.3 us observed (verdin-am62p, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:41 1:31 | - | - | 50.1 us observed (verdin-am62p, 2026-12-14) | 52.9 us observed (verdin-am62p, 2026-12-14) |
| libliftoff | accept | 0/2 | 0:- 1:- | 0,1 | - | test 35.7 us observed (verdin-am62p, 2026-12-14) (single sample) | apply 32.1 us observed (verdin-am62p, 2026-12-14) (single sample) |

### Frame 7 `b-over-a`

layers=2 alpha0=- class=`advise-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:31 1:41 | - | - | 48.8 us observed (verdin-am62p, 2026-12-14) | 50.6 us observed (verdin-am62p, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:31 1:41 | - | - | 50.2 us observed (verdin-am62p, 2026-12-14) | 53.3 us observed (verdin-am62p, 2026-12-14) |
| libliftoff | accept | 0/2 | 0:- 1:- | 0,1 | - | test 28.4 us observed (verdin-am62p, 2026-12-14) (single sample) | apply 26.6 us observed (verdin-am62p, 2026-12-14) (single sample) |

### Frame 8 `alpha-plane`

layers=2 alpha0=- class=`advise-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:41 1:31 | - | - | 49.6 us observed (verdin-am62p, 2026-12-14) | 50.5 us observed (verdin-am62p, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:41 1:31 | - | - | 50.7 us observed (verdin-am62p, 2026-12-14) | 64.2 us observed (verdin-am62p, 2026-12-14) |
| libliftoff | accept | 0/2 | 0:- 1:- | 0,1 | - | test 23.9 us observed (verdin-am62p, 2026-12-14) (single sample) | apply 25.6 us observed (verdin-am62p, 2026-12-14) (single sample) |

### Frame 9 `alpha-pixel`

layers=2 alpha0=- class=`advise-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:41 1:31 | - | - | 49.7 us observed (verdin-am62p, 2026-12-14) | 52.4 us observed (verdin-am62p, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:41 1:31 | - | - | 51.0 us observed (verdin-am62p, 2026-12-14) | 55.9 us observed (verdin-am62p, 2026-12-14) |
| libliftoff | accept | 1/2 | 0:31 1:- | 1 | - | test 24.4 us observed (verdin-am62p, 2026-12-14) (single sample) | apply 70.4 us observed (verdin-am62p, 2026-12-14) (single sample) |

### Frame 10 `combo-1-layer-full`

layers=1 alpha0=- class=`advise-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/1 | 0:31 | - | - | 37.4 us observed (verdin-am62p, 2026-12-14) | 38.1 us observed (verdin-am62p, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:31 | - | - | 38.0 us observed (verdin-am62p, 2026-12-14) | 51.5 us observed (verdin-am62p, 2026-12-14) |
| libliftoff | accept | 0/1 | 0:- | 0 | - | test 27.0 us observed (verdin-am62p, 2026-12-14) (single sample) | apply 20.3 us observed (verdin-am62p, 2026-12-14) (single sample) |

### Frame 11 `combo-2-layers`

layers=2 alpha0=- class=`advise-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:31 1:41 | - | - | 48.8 us observed (verdin-am62p, 2026-12-14) | 49.8 us observed (verdin-am62p, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:31 1:41 | - | - | 50.1 us observed (verdin-am62p, 2026-12-14) | 52.1 us observed (verdin-am62p, 2026-12-14) |
| libliftoff | accept | 0/2 | 0:- 1:- | 0,1 | - | test 39.0 us observed (verdin-am62p, 2026-12-14) (single sample) | apply 33.1 us observed (verdin-am62p, 2026-12-14) (single sample) |

### Frame 12 `combo-3-layers`

layers=3 alpha0=- class=`advise-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/3 | 0:- 1:- 2:41 | 0,1 | - | 65.9 us observed (verdin-am62p, 2026-12-14) | 76.4 us observed (verdin-am62p, 2026-12-14) |
| engine plan (static) | reject:NoPlane{layer:2;reasons:IN_USE} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:2;reasons:IN_USE} | - | none | - | - | 5.1 us observed (verdin-am62p, 2026-12-14) | 6.1 us observed (verdin-am62p, 2026-12-14) |
| libliftoff | accept | 0/3 | 0:- 1:- 2:- | 0,1,2 | - | test 40.2 us observed (verdin-am62p, 2026-12-14) (single sample) | apply 45.1 us observed (verdin-am62p, 2026-12-14) (single sample) |

### Frame 13 `combo-4-layers`

layers=4 alpha0=- class=`advise-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/4 | 0:- 1:- 2:- 3:41 | 0,1,2 | - | 80.3 us observed (verdin-am62p, 2026-12-14) | 81.7 us observed (verdin-am62p, 2026-12-14) |
| engine plan (static) | reject:NoPlane{layer:2;reasons:IN_USE} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:2;reasons:IN_USE} | - | none | - | - | 6.3 us observed (verdin-am62p, 2026-12-14) | 7.4 us observed (verdin-am62p, 2026-12-14) |
| libliftoff | accept | 0/4 | 0:- 1:- 2:- 3:- | 0,1,2,3 | - | test 74.2 us observed (verdin-am62p, 2026-12-14) (single sample) | apply 54.8 us observed (verdin-am62p, 2026-12-14) (single sample) |

### Frame 14 `combo-5-layers`

layers=5 alpha0=- class=`advise-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/5 | 0:- 1:- 2:- 3:- 4:41 | 0,1,2,3 | - | 102.8 us observed (verdin-am62p, 2026-12-14) | 112.0 us observed (verdin-am62p, 2026-12-14) |
| engine plan (static) | reject:NoPlane{layer:2;reasons:IN_USE} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:2;reasons:IN_USE} | - | none | - | - | 7.6 us observed (verdin-am62p, 2026-12-14) | 7.9 us observed (verdin-am62p, 2026-12-14) |
| libliftoff | accept | 0/5 | 0:- 1:- 2:- 3:- 4:- | 0,1,2,3,4 | - | test 52.9 us observed (verdin-am62p, 2026-12-14) (single sample) | apply 63.9 us observed (verdin-am62p, 2026-12-14) (single sample) |

### Frame 15 `combo-6-layers`

layers=6 alpha0=- class=`advise-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/6 | 0:- 1:- 2:- 3:- 4:- 5:41 | 0,1,2,3,4 | - | 134.7 us observed (verdin-am62p, 2026-12-14) | 137.3 us observed (verdin-am62p, 2026-12-14) |
| engine plan (static) | reject:NoPlane{layer:2;reasons:IN_USE} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:2;reasons:IN_USE} | - | none | - | - | 8.9 us observed (verdin-am62p, 2026-12-14) | 10.9 us observed (verdin-am62p, 2026-12-14) |
| libliftoff | accept | 0/6 | 0:- 1:- 2:- 3:- 4:- 5:- | 0,1,2,3,4,5 | - | test 40.3 us observed (verdin-am62p, 2026-12-14) (single sample) | apply 67.7 us observed (verdin-am62p, 2026-12-14) (single sample) |

### Frame 16 `combo-7-layers`

layers=7 alpha0=- class=`advise-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/7 | 0:- 1:- 2:- 3:- 4:- 5:- 6:41 | 0,1,2,3,4,5 | - | 213.9 us observed (verdin-am62p, 2026-12-14) | 287.3 us observed (verdin-am62p, 2026-12-14) |
| engine plan (static) | reject:NoPlane{layer:2;reasons:IN_USE} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:2;reasons:IN_USE} | - | none | - | - | 10.2 us observed (verdin-am62p, 2026-12-14) | 11.2 us observed (verdin-am62p, 2026-12-14) |
| libliftoff | accept | 0/7 | 0:- 1:- 2:- 3:- 4:- 5:- 6:- | 0,1,2,3,4,5,6 | - | test 37.1 us observed (verdin-am62p, 2026-12-14) (single sample) | apply 75.5 us observed (verdin-am62p, 2026-12-14) (single sample) |

### Frame 17 `combo-1-layer-partial`

layers=1 alpha0=- class=`advise-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/1 | 0:31 | - | - | 36.8 us observed (verdin-am62p, 2026-12-14) | 38.9 us observed (verdin-am62p, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:31 | - | - | 37.4 us observed (verdin-am62p, 2026-12-14) | 41.0 us observed (verdin-am62p, 2026-12-14) |
| libliftoff | accept | 0/1 | 0:- | 0 | - | test 36.2 us observed (verdin-am62p, 2026-12-14) (single sample) | apply 26.3 us observed (verdin-am62p, 2026-12-14) (single sample) |

### Frame 18 `combo-plane-alpha-50`

layers=2 alpha0=- class=`advise-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:31 1:41 | - | - | 49.3 us observed (verdin-am62p, 2026-12-14) | 50.2 us observed (verdin-am62p, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:31 1:41 | - | - | 49.7 us observed (verdin-am62p, 2026-12-14) | 67.2 us observed (verdin-am62p, 2026-12-14) |
| libliftoff | accept | 0/2 | 0:- 1:- | 0,1 | - | test 30.9 us observed (verdin-am62p, 2026-12-14) (single sample) | apply 29.3 us observed (verdin-am62p, 2026-12-14) (single sample) |

### Frame 19 `combo-argb-opaque`

layers=2 alpha0=- class=`advise-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/2 | 0:31 1:- | 1 | - | 54.1 us observed (verdin-am62p, 2026-12-14) | 55.1 us observed (verdin-am62p, 2026-12-14) |
| engine plan (static) | reject:NoPlane{layer:1;reasons:BLEND} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:1;reasons:BLEND} | - | none | - | - | 4.0 us observed (verdin-am62p, 2026-12-14) | 6.2 us observed (verdin-am62p, 2026-12-14) |
| libliftoff | accept | 0/2 | 0:- 1:- | 0,1 | - | test 27.7 us observed (verdin-am62p, 2026-12-14) (single sample) | apply 26.3 us observed (verdin-am62p, 2026-12-14) (single sample) |

### Frame 20 `combo-blend-premultiplied`

layers=2 alpha0=- class=`advise-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:31 1:41 | - | - | 49.5 us observed (verdin-am62p, 2026-12-14) | 51.0 us observed (verdin-am62p, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:31 1:41 | - | - | 50.8 us observed (verdin-am62p, 2026-12-14) | 118.4 us observed (verdin-am62p, 2026-12-14) |
| libliftoff | accept | 1/2 | 0:- 1:31 | 0 | - | test 22.4 us observed (verdin-am62p, 2026-12-14) (single sample) | apply 69.7 us observed (verdin-am62p, 2026-12-14) (single sample) |

### Frame 21 `combo-blend-coverage`

layers=2 alpha0=- class=`advise-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:31 1:41 | - | - | 82.5 us observed (verdin-am62p, 2026-12-14) | 87.6 us observed (verdin-am62p, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:31 1:41 | - | - | 83.8 us observed (verdin-am62p, 2026-12-14) | 100.7 us observed (verdin-am62p, 2026-12-14) |
| libliftoff | accept | 1/2 | 0:- 1:31 | 0 | - | test 22.4 us observed (verdin-am62p, 2026-12-14) (single sample) | apply 62.5 us observed (verdin-am62p, 2026-12-14) (single sample) |

### Frame 22 `combo-upscale-2x`

layers=2 alpha0=- class=`advise-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:31 1:41 | - | - | 83.1 us observed (verdin-am62p, 2026-12-14) | 94.9 us observed (verdin-am62p, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:31 1:41 | - | - | 84.5 us observed (verdin-am62p, 2026-12-14) | 100.0 us observed (verdin-am62p, 2026-12-14) |
| libliftoff | accept | 0/2 | 0:- 1:- | 0,1 | - | test 27.3 us observed (verdin-am62p, 2026-12-14) (single sample) | apply 26.2 us observed (verdin-am62p, 2026-12-14) (single sample) |

### Frame 23 `combo-downscale-2x`

layers=2 alpha0=- class=`advise-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:31 1:41 | - | - | 50.4 us observed (verdin-am62p, 2026-12-14) | 88.4 us observed (verdin-am62p, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:31 1:41 | - | - | 51.8 us observed (verdin-am62p, 2026-12-14) | 52.3 us observed (verdin-am62p, 2026-12-14) |
| libliftoff | accept | 0/2 | 0:- 1:- | 0,1 | - | test 27.9 us observed (verdin-am62p, 2026-12-14) (single sample) | apply 26.5 us observed (verdin-am62p, 2026-12-14) (single sample) |

### Frame 24 `combo-rotate-90`

layers=2 alpha0=- class=`advise-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/2 | 0:31 1:- | 1 | - | 54.9 us observed (verdin-am62p, 2026-12-14) | 70.0 us observed (verdin-am62p, 2026-12-14) |
| engine plan (static) | reject:NoPlane{layer:1;reasons:TRANSFORM} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:1;reasons:TRANSFORM} | - | none | - | - | 4.3 us observed (verdin-am62p, 2026-12-14) | 4.8 us observed (verdin-am62p, 2026-12-14) |
| libliftoff | accept | 0/2 | 0:- 1:- | 0,1 | - | test 40.6 us observed (verdin-am62p, 2026-12-14) (single sample) | apply 31.0 us observed (verdin-am62p, 2026-12-14) (single sample) |

### Frame 25 `combo-off-screen`

layers=2 alpha0=- class=`advise-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/1 | 0:31 | - | - | 69.9 us observed (verdin-am62p, 2026-12-14) | 116.9 us observed (verdin-am62p, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:31 | - | - | 39.3 us observed (verdin-am62p, 2026-12-14) | 49.7 us observed (verdin-am62p, 2026-12-14) |
| libliftoff | accept | 0/2 | 0:- 1:- | 0,1 | - | test 37.8 us observed (verdin-am62p, 2026-12-14) (single sample) | apply 30.5 us observed (verdin-am62p, 2026-12-14) (single sample) |

### Frame 26 `combo-partly-off-screen`

layers=2 alpha0=- class=`advise-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:31 1:41 | - | - | 49.9 us observed (verdin-am62p, 2026-12-14) | 60.0 us observed (verdin-am62p, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:31 1:41 | - | - | 50.5 us observed (verdin-am62p, 2026-12-14) | 51.5 us observed (verdin-am62p, 2026-12-14) |
| libliftoff | accept | 0/2 | 0:- 1:- | 0,1 | - | test 29.4 us observed (verdin-am62p, 2026-12-14) (single sample) | apply 29.0 us observed (verdin-am62p, 2026-12-14) (single sample) |

### Frame 27 `combo-nv12`

layers=2 alpha0=- class=`advise-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:31 1:41 | - | - | 80.8 us observed (verdin-am62p, 2026-12-14) | 94.9 us observed (verdin-am62p, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:31 1:41 | - | - | 50.5 us observed (verdin-am62p, 2026-12-14) | 51.3 us observed (verdin-am62p, 2026-12-14) |
| libliftoff | accept | 0/2 | 0:- 1:- | 0,1 | - | test 34.2 us observed (verdin-am62p, 2026-12-14) (single sample) | apply 28.6 us observed (verdin-am62p, 2026-12-14) (single sample) |

### Frame 28 `combo-nv12-upscale-2x`

layers=2 alpha0=- class=`advise-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:31 1:41 | - | - | 50.2 us observed (verdin-am62p, 2026-12-14) | 191.8 us observed (verdin-am62p, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:31 1:41 | - | - | 51.7 us observed (verdin-am62p, 2026-12-14) | 114.1 us observed (verdin-am62p, 2026-12-14) |
| libliftoff | accept | 0/2 | 0:- 1:- | 0,1 | - | test 31.1 us observed (verdin-am62p, 2026-12-14) (single sample) | apply 29.0 us observed (verdin-am62p, 2026-12-14) (single sample) |

### Frame 29 `combo-unsupported-format-HWLX`

layers=2 alpha0=- class=`not-compared(liftoff-skipped)` skipped=`buffer-14-not-made`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| libliftoff | skipped:unsupported-format | - | - | - | - | not measured | not measured |

### Frame 30 `zpos-distinct-3`

layers=3 alpha0=- class=`advise-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/3 | 0:- 1:- 2:41 | 0,1 | - | 64.8 us observed (verdin-am62p, 2026-12-14) | 100.9 us observed (verdin-am62p, 2026-12-14) |
| engine plan (static) | reject:NoPlane{layer:2;reasons:IN_USE} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:2;reasons:IN_USE} | - | none | - | - | 5.0 us observed (verdin-am62p, 2026-12-14) | 6.7 us observed (verdin-am62p, 2026-12-14) |
| libliftoff | accept | 0/3 | 0:- 1:- 2:- | 0,1,2 | - | test 31.9 us observed (verdin-am62p, 2026-12-14) (single sample) | apply 38.5 us observed (verdin-am62p, 2026-12-14) (single sample) |

### Frame 31 `zpos-inverted-3`

layers=3 alpha0=- class=`advise-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/3 | 0:41 1:- 2:- | 1,2 | - | 65.8 us observed (verdin-am62p, 2026-12-14) | 91.4 us observed (verdin-am62p, 2026-12-14) |
| engine plan (static) | reject:NoPlane{layer:0;reasons:IN_USE} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:0;reasons:IN_USE} | - | none | - | - | 5.1 us observed (verdin-am62p, 2026-12-14) | 5.9 us observed (verdin-am62p, 2026-12-14) |
| libliftoff | accept | 0/3 | 0:- 1:- 2:- | 0,1,2 | - | test 29.8 us observed (verdin-am62p, 2026-12-14) (single sample) | apply 34.8 us observed (verdin-am62p, 2026-12-14) (single sample) |

### Frame 32 `zpos-sparse-3`

layers=3 alpha0=- class=`advise-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/3 | 0:- 1:- 2:41 | 0,1 | - | 66.8 us observed (verdin-am62p, 2026-12-14) | 152.5 us observed (verdin-am62p, 2026-12-14) |
| engine plan (static) | reject:NoPlane{layer:2;reasons:IN_USE} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:2;reasons:IN_USE} | - | none | - | - | 5.0 us observed (verdin-am62p, 2026-12-14) | 5.6 us observed (verdin-am62p, 2026-12-14) |
| libliftoff | accept | 0/3 | 0:- 1:- 2:- | 0,1,2 | - | test 33.7 us observed (verdin-am62p, 2026-12-14) (single sample) | apply 40.9 us observed (verdin-am62p, 2026-12-14) (single sample) |

### Frame 33 `zpos-bg-on-top-2`

layers=2 alpha0=- class=`advise-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:41 1:31 | - | - | 49.5 us observed (verdin-am62p, 2026-12-14) | 87.0 us observed (verdin-am62p, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:41 1:31 | - | - | 50.9 us observed (verdin-am62p, 2026-12-14) | 60.9 us observed (verdin-am62p, 2026-12-14) |
| libliftoff | accept | 0/2 | 0:- 1:- | 0,1 | - | test 30.9 us observed (verdin-am62p, 2026-12-14) (single sample) | apply 28.4 us observed (verdin-am62p, 2026-12-14) (single sample) |

### Frame 34 `combo-3-layers-beyond-planes`

layers=3 alpha0=- class=`advise-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/3 | 0:- 1:- 2:41 | 0,1 | - | 65.0 us observed (verdin-am62p, 2026-12-14) | 79.7 us observed (verdin-am62p, 2026-12-14) |
| engine plan (static) | reject:NoPlane{layer:2;reasons:IN_USE} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:2;reasons:IN_USE} | - | none | - | - | 5.0 us observed (verdin-am62p, 2026-12-14) | 5.7 us observed (verdin-am62p, 2026-12-14) |
| libliftoff | accept | 0/3 | 0:- 1:- 2:- | 0,1,2 | - | test 29.1 us observed (verdin-am62p, 2026-12-14) (single sample) | apply 36.8 us observed (verdin-am62p, 2026-12-14) (single sample) |

### Summary

| class | frames |
|---|---|
| advise-more-planes | 34 |
| not-compared(liftoff-skipped) | 1 |
| total | 35 |

