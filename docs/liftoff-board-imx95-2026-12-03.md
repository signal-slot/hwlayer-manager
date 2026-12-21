# libliftoff cross-check on a real kernel: Toradex Verdin iMX95 (i.MX95 DPU), 2026-12-03

> Note, 2026-12-21: the raw logs, captures and pictures, and the superseded or internal pages, that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This is the i.MX95 board run of the WP5-04/WP5-06 cross-check (docs/wp5-04-crosscheck-plan.md §5 items 1-4).
It ran on one Verdin iMX95 under the `imx95-dpu` KMS driver on 2026-12-03 (UTC).
One frame file was used, `tools/liftoff-crosscheck/frames/board/imx95-m1.xcheck`, with 34 frames: the M1 two-layer scene, the M1 `combos` cases up to six planes, and four distinct-zpos frames.
Three planners ran on every frame:
- libliftoff's own allocation through `TEST_ONLY` (`c/real/driver_real.c`);
- `composition_core::advise` with the device's `TEST_ONLY` check;
- `planner::plan` followed by `Engine::validate`.

Only `TEST_ONLY` commits were sent. Nothing was committed to the display.
The result describes one device, kernel and boot. **No hardware milestone is claimed.**

Raw files are in `liftoff-board-imx95-2026-12-03/`. They went through `scripts/redact-board-log.sh`, which changed nothing. Before that, host build paths were replaced by `<tmp>`/`<deps>`/`<home>`, and the buffer addresses in the debugfs dumps by `<redacted>`.
- From the hand run (§3), whose results are the ones used here:
  - `result.txt`: the `real` result file.
  - `liftoff.out`: the driver output as printed.
  - `liftoff.join.out`: the joined copy, see H1.
  - `driver.err` and `crosscheck.err` (empty).
- From `scripts/liftoff-board-run.sh`'s own run: `script-console.txt`, `script-summary.txt`, `script-header.txt`, `script-liftoff.out`, `script-driver.err` and `script-crosscheck.err`.
- `session.txt`: the session log with the verdict lines and the state before and after.
- `versions.txt`.
- `modetest-planes-before.txt`: `modetest -p`, read only.
- `drm-state-before.txt` and `drm-state-after.txt`: debugfs `dri/0/state`, read only.
- `host-fake-run.txt`: `cargo run --release -- run` on the same file on the host, against the fake model.

## 1. Versions and setup (2026-12-03)

| Item | Value |
| --- | --- |
| Board | Toradex Verdin iMX95 (i.MX95 rev 2.0) on a Mallow carrier, Toradex 10.1" LVDS panel. Toradex Reference Multimedia Image 7.8.0 (Yocto scarthgap), not Torizon |
| Kernel | `6.6.157-7.8.0` |
| DRM driver | `imx95-dpu` 1.0.0, `/dev/dri/card0` |
| Compositor | `weston.service`. It was active as found, stopped for each run and started again (§3) |
| libdrm in the driver | `libdrm-2.4.123` (commit `25dec5b9`), compiled into the static driver. The board's own libdrm was not used. |
| libliftoff | pin `c4226a7` (v0.5.0), `docs/libliftoff-tests-source.md` |
| Driver build | `build-liftoff-aarch64.sh`, cross mode, Ubuntu clang 18.1.3 with the bootstrapped GNU ld 2.44 (docs/dlm-aarch64.md route 6), Debian arm64 glibc 2.41 sysroot. The result is a static aarch64 binary. |
| Harness build | `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml`, `aarch64-unknown-linux-musl`, release, rustc 1.100.1 |
| Repository commit | `3b3d6ff16bf0` (integration tip the binaries were built from; harness unchanged) |
| Driver options | `--register crtc` (the default; neither the script nor the hand run passes `--register`) |
| `real` options | `--iterations 100`. The header records `profile=Imx95Dpu scaling=none` (the frame file's `profile imx95dpu`; it has no explicit `scaling=`). |
| Blend enum from the device | `opaque=2 premul=0 coverage=1` (`driver.err`) |
| Output | CRTC 39 (LVDS-1, connector 41), 1280x800, the frames' `output=39`. CRTC 50 has no connector and was inactive. |
| Planes `real` saw (`device-planes`) | 31, 51, 59, 67, 75, 83, 42 (42 can reach CRTC 50 only, so no planner used it) |

Host tools: the build host had no `file`, `zstd`, `meson` or `ninja`. They were taken from the distribution's packages without installing: `apt-get download`, then `dpkg-deb -x` into the dependency cache.
`build-liftoff.sh` (host fake driver) stopped while linking libliftoff's `example/` programs. It runs a full `ninja`, and with no system libdrm `-ldrm` only finds the fake library, which lacks the examples' symbols.
The fake driver was then built with the script's own commands, run by hand:
1. `ninja libliftoff.a`;
2. the `fake_drm.c` shared library;
3. `driver.c` linked to both.

The harness code was not changed. See Handoff H3.

## 2. Origin labels

| Data | Origin label |
| --- | --- |
| Frame shapes | **observed shape** / **source-shape** / **synthetic**, per frame comment in `imx95-m1.xcheck` (M1 logs of 2026-11-27, `tools/drm-harness/src/scenarios.rs`; the four `zpos-*` frames are synthetic). No frame is a log line of this run. |
| Topology lines of the frame file | **observed 2026-11-28** (`docs/imx95-probe-2026-11-28.txt` at commit eab4162). `real` takes its capabilities from the device, and from the file only the profile. The host fake run uses the file's lines. |
| Assignments, verdicts, refusals, times in `result.txt` | **observed (verdin-imx95, 2026-12-03)** |
| Plane list, properties, zpos values, display state before and after | **observed (verdin-imx95, 2026-12-03)**, read only (`modetest -p`, debugfs `state`, sysfs, `systemctl`) |
| Host fake-model answers | **model** (`cargo run --release -- run`, fake libdrm and `model.rs`, host, 2026-12-03 UTC), `host-fake-run.txt` |
| What the kernel source says | **read from source** in `docs/liftoff-board-expect-imx95-source.md` (quoted, not re-read here) |
| Rule names R1-R14 | `docs/liftoff-board-model-rule-map.md` |
| M1 validate median 135-142 µs | **observed 2026-11-27**, `docs/m1-imx95-report.md` |

## 3. Session, display state and verdict lines (2026-12-03)

**Display as found** (19:21Z, observed (verdin-imx95, 2026-12-03)):
- `systemctl is-active weston` returned `active`. `weston.service` is the only display unit (`display-guard.sh detect`: `weston.service`).
- `card0-LVDS-1` was connected, mode 1280x800.
- CRTC 39 was active with fb 95 on primary plane 31. Planes 42 and 51-83 had no fb, and CRTC 50 was off.
- Plane `zpos` values in Weston's state: 31=0, 42=0, 51=1, **59=2**, 67=1, 75=1, 83=1.
- tailvision camera, whole frame: the Weston desktop with its patterned background and the panel with the clock "Thu Dec 03, 07:21 PM". The camera is upside down. The picture is not committed: it shows the room's reflection and no data beyond this line.

**Run 1: `scripts/liftoff-board-run.sh`, unchanged** (19:21Z).
- Invocation: `BOARD_SSH=<board>`, `--bin-dir` (the two static binaries), `--frames tools/liftoff-crosscheck/frames/board/imx95-m1.xcheck`, `--device /dev/dri/card0`, `--iterations 100` and `--display-unit weston`.
- It printed (`script-console.txt`), exit status 1:

```
SESSION start=2026-12-03 19:21Z (host UTC) kernel=6.6.157-7.8.0 device=/dev/dri/card0 iterations=100
DISPLAY-ACTIVE-UNITS: weston.service
UNIT weston.service: active before the run
mode card0-LVDS-1 1280x800;
STEP driver_real exit=0
STEP liftoff-crosscheck exit=1
WARN: result.txt or liftoff.out was not fetched
UNIT weston.service: active again
CLEANUP: board work directory removed
restore: ok
run: FAILED
```

- `run: FAILED` is **harness defect H1**, the same one found on the RPi5 (`docs/liftoff-board-rpi5-2026-11-29.md` §3, §5). The script's `crosscheck.err` says `liftoff.out: line 30: bad verdict "skipped:unsupported-format"`.
  - The C driver prints a skipped frame as `frame N NAME liftoff verdict=skipped:R ...`.
  - The Rust join (`parse_liftoff_line` in `src/real.rs`) only accepts `frame N NAME skipped:R`.
  - Frame 29 (`combo-unsupported-format-HWLX`) is skipped, so every run of this file fails at the join until H1 is fixed.
- The script's own driver output (`script-liftoff.out`) has the same verdict, `placed=` count and plane assignment as the hand run's `liftoff.out` on all 34 frames. Only the times differ.
- `restore: ok`: Weston was active again and the work directory was gone.

**Run 2: the script's steps by hand with the H1 join workaround** (19:22Z). These are the files the tables use.
- A small `sh` file in the `mktemp -d /tmp/liftoff-board.XXXXXX` directory did the following:
  1. stopped `weston.service`;
  2. ran `driver_real --device /dev/dri/card0 frames.xcheck`;
  3. rewrote the one `skipped` line to the joinable form (`liftoff.join.out`; every other line unchanged);
  4. ran `liftoff-crosscheck real frames.xcheck --device /dev/dri/card0 --liftoff liftoff.join.out --iterations 100 --out result.txt`;
  5. started Weston again from an `EXIT` trap.
- A first attempt of run 2 ran correctly, but the host-side fetch failed (a quoting mistake in `scp`) after the directory had been removed. It was repeated at once, and only the repeat's files are kept.
- So Weston was stopped and started three times in this session, about one minute apart.
- The verdict lines of run 2 were **written by hand by the script's criteria; the script did not print them**:

```
STEP driver_real exit=0
liftoff-crosscheck real: 34 frames, 100 iterations, driver imx95-dpu, result in result.txt
classes: liftoff-more-planes=1 not-compared(liftoff-skipped)=1 same-split=32
STEP liftoff-crosscheck exit=0 (on liftoff.join.out)
UNIT weston.service: active
CLEANUP: board work directory removed
restore: ok
run: ok
```

**Post-run state** (19:22:54Z, observed (verdin-imx95, 2026-12-03)):
- `systemctl is-active weston` returned **`active`** (ActiveEnterTimestamp 19:22:46 UTC).
- Mode 1280x800. No `/tmp/liftoff-board.*` directory was left.
- `modetest -p` and debugfs `state` were unchanged except for Weston's new framebuffer id on CRTC 39 and plane 31 (95 became 94) and its buffer addresses. The plane `zpos` and normalized zpos values were as before.
- `dmesg` had no line after the boot-time messages, and nothing from the run.
- Camera: the same Weston desktop, clock "Thu Dec 03, 07:23 PM".

The display is restored as found. The M7, the System Manager, the boot chain, the U-Boot environment and the eMMC boot areas were not touched. Nothing was written outside `/tmp`, and the serial console was not written to.

**Topology compared with `docs/imx95-probe-2026-11-28.txt`** (observed (verdin-imx95, 2026-12-03)):
- **It matches the probe.**
  - Driver `imx95-dpu` 1.0.0.
  - CRTCs 39 and 50.
  - Connector 41 (LVDS) on CRTC 39, 1280x800.
  - Primaries 31 and 42, overlays 51, 59, 67, 75 and 83.
  - `zpos` range 0..5, mutable, on all seven planes.
  - `alpha` and `pixel blend mode` {None, Pre-multiplied, Coverage} on every plane.
  - The same 13 formats per plane (AR24 XR24 AB24 XB24 RA24 RX24 BA24 BX24 RG16 YUYV UYVY NV12 NV21).
  - No `rotation` property on any plane.
- `possible_crtcs` is 0x1 for 31, 0x2 for 42 and 0x3 for 51-83. This matches the probe's output masks (0b1 for every plane but 42), because only CRTC 39 has an output.
- **The current `zpos` values differ** from the frame file's comment: the file has 31=5 and overlays 1, while the board had 31=0, 59=2 and the other overlays 1. These are Weston's state, not capabilities. They matter only for libliftoff, which never writes `zpos` (§5).

## 4. Summary (observed 2026-12-03)

| Class (`advise` against libliftoff) | Frames |
| --- | --- |
| `same-split`: same layers on planes and composed | 32 |
| `liftoff-more-planes` | 1 (frame 16) |
| `not-compared(liftoff-skipped)` | 1 (frame 29) |

- **No kernel refusal of any request the Rust planners sent.** Every `advise_refusals` and `engine_refusals` is `-`.
- Every libliftoff final `TEST_ONLY` verdict is `accept`. The layers libliftoff composed were left out of the request.
- `*_stable=1` on every frame.
- `advise` and `Engine::validate` gave the same assignment on every frame where both placed all layers.
- The engine's static planner refused 3 frames without asking the kernel: 16 `NoPlane{OUTPUT|IN_USE}`, 23 `SCALING`, 24 `TRANSFORM`. `advise` composed the blocked layers in those frames.
- Plane choice differs, but the split is the same.
  - The Rust planners take overlays in id order (51, 59, ...) and write consecutive `zpos`.
  - libliftoff never writes `zpos` and orders planes by their current value. It took 59 (zpos 2) first, then 83, 75, 67, 51 (all at zpos 1).
- Compared with M1: the M1 runs of 2026-11-27 accepted the same `combos` shapes (16 accepted, 4 refused by the planner, 0 by `TEST_ONLY`). The same four were refused or composed by the Rust planners here: 7 layers, downscale, rotate-90 and HWLX.

Timings, observed (verdin-imx95, 2026-12-03):
- **Rust planners, 100 iterations each, wall time per call including its `TEST_ONLY` checks.** Medians:
  - `advise`: 32.3-33.2 µs for 1 layer, 41.5-55.1 µs for 2 layers (one outlier, frame 1 `rotate`, 80.9 µs), 51.9-52.1 µs for 3, 60.1 µs for 4, 105.2 µs for 5, 113.1 µs for 6, and 121.2 µs for 7 layers (frame 16, composition).
  - `Engine::plan+validate`: 33.0-33.9 µs for 1 layer, 42.9-46.0 µs for 2, 53.8-54.3 µs for 3, 62.4 µs for 4, 105.3 µs for 5 and 79.7 µs for 6.
  - Static refusals (no `TEST_ONLY`): 5.7-9.0 µs.
  - The highest p99 is 169.2 µs (`advise`, frame 16).
- **libliftoff, one run per frame.** The driver times `liftoff_output_apply` once, so there is no median or p99.
  - apply: 59 µs for 1 layer, 116-305 µs for 2, 325-334 µs for 3, 1.07 ms for 4, 3.40 ms for 5, 6.38 ms for 6 and 6.30 ms for 7.
  - Its last `TEST_ONLY` alone took 26.4-80.2 µs.
  - These are single measurements; a median over repeated runs is not measured.
- **M1 reference, not a comparison.** M1's `Engine::validate` median was 135-142 µs (observed 2026-11-27, `docs/m1-imx95-report.md`) on the two-layer `rotate`/`combos` runs.
  - This run's `Engine::plan+validate` medians are 42.9-46.0 µs for two-layer frames (observed (verdin-imx95, 2026-12-03)).
  - The two figures are not the same quantity:
    - M1 timed `validate` inside a committing harness with Weston stopped, during page flips.
    - Here, `plan+validate` is timed in a loop of `TEST_ONLY` calls with nothing committed.
  - Kernel state, buffer handling and timer placement differ too.
  - No conclusion about planner or kernel cost is drawn from the difference.

## 5. zpos writability (plan §5 item 1), observed (verdin-imx95, 2026-12-03)

**Answer: on this kernel `TEST_ONLY` accepts a client-written `zpos` on the primary and on the overlays, with the primary placed above an overlay. It also accepts duplicate `zpos` values on enabled planes.** This is `TEST_ONLY` only. The on-screen order was not observed, because nothing was committed.

| Frame | Request (Rust planners write consecutive `zpos` in stacking order, `planner.rs` `zpos = max(min, below+1)`) | Verdict |
| --- | --- | --- |
| 30 `zpos-distinct-3` | 31 z0, 51 z1, 59 z2 | accept (advise, engine) |
| 31 `zpos-inverted-3` | layer 2 (bottom) on 31 z0, layer 1 on 51 z1, layer 0 (top) on 59 z2 | accept |
| 32 `zpos-sparse-3` | 31, 51, 59 with consecutive zpos (the frame's z 0/3/5 are ranks only) | accept |
| 33 `zpos-bg-on-top-2` | small layer on **51 z0**, full-screen layer on **primary 31 z1**: the primary written above an overlay, against the current 31=0 / 51=1 | accept |
| libliftoff 13-16 | libliftoff re-sends the current values: 31=0, 59=2 and **two to five overlays at zpos 1** (frame 13: 75 and 83; 14: 67, 75, 83; 15 and 16: 51, 67, 75, 83) | accept |

This agrees with `docs/liftoff-board-expect-imx95-source.md` §1 (read from source): zpos is mutable 0..5 on every plane, and equal values are normalised by plane id, not refused.
Zpos outside 0..5 was not sent, so the range check is **not observed**.

## 6. Triage (run of 2026-12-03)

### 6.1 Disagreements between the planners (2026-12-03)

| Frame | What differs | Triage |
| --- | --- | --- |
| 16 `combo-7-layers-beyond-planes` | libliftoff placed 6 of 7 layers on all six planes (layer 1 on primary 31) and composed layer 0. `advise` placed layers 2-6 on 51-83 and composed layers 0 and 1 into a target on 31 (`Combination` blockers). The engine's static plan refused `NoPlane{layer:6; OUTPUT\|IN_USE}`. All requests sent were accepted. | **Harness asymmetry, not a planner fault.** `driver_real` sets no composition layer (PROTOCOL-real.md), so libliftoff's request simply leaves out layer 0, the full-screen bottom layer. That picture is incomplete: nothing draws layer 0. `advise` reserves plane 31 for the composed buffer, which is what a compositor needs, so it puts one layer fewer on planes. A like-for-like run needs `liftoff_output_set_composition_layer` in the driver (Handoff H2). The engine refuses by design: `plan` has no composition fallback, as in M1 (planner refusal, `TEST_ONLY` not run). |
| 23 `combo-downscale-2x` | All composed layer 1. libliftoff's apply took 384.5 µs (observed (verdin-imx95, 2026-12-03)), several trial commits. `advise` reports `Static(SCALING)`. The engine refused `NoPlane{SCALING}`. | Agreement on the outcome. The Rust side refuses statically (Imx95Dpu profile: no downscale). libliftoff has no static scaling rule, so it asked the kernel and was refused. Per-attempt errnos are not logged by the driver, so that the kernel refused 2x downscale is **inferred** from libliftoff's composed result. |
| 24 `combo-rotate-90` | All composed layer 1 | Agreement. No plane has a `rotation` property. libliftoff cannot set a layer property the plane lacks, and the Rust side refuses `TRANSFORM` statically. |
| 25 `combo-off-screen` | libliftoff composed the fully off-screen layer 1 (apply 815.1 µs, observed (verdin-imx95, 2026-12-03), several trials). `advise` and the engine dropped it as invisible (`placed=1/1`). | **Accounting, not a disagreement on validity.** The Rust core drops layers with no visible area. libliftoff asked the kernel and was refused on every plane, so it reports the layer as composed. The picture is the same. Unlike vc4 on the RPi5 (accepted on plane 657), the DPU refuses a fully off-screen destination; that is **inferred** from libliftoff composing the layer (no errno logged). |
| 22 `combo-upscale-2x`, 28 `combo-nv12-upscale-2x` | All three placed the scaled layer on an overlay (Rust 51, libliftoff 59) | Agreement: the kernel accepted 2x upscale of XR24 and of NV12 on an overlay. The Imx95Dpu profile allows upscale. |
| 29 `combo-unsupported-format-HWLX` | Not compared: `real` could not make buffer 14 (unknown fourcc), and the driver reports `skipped:unsupported-format` | Expected. This frame tests the harness, not the kernel. Its `skipped` line is what triggers H1. |
| All other `same-split` frames | Different overlay ids (51 against 59 for the top layer, etc.) | Plane order policy only (§4). The kernel accepted both. |

### 6.2 Where the real kernel disagrees with the host fake model (2026-12-03)

The same file was run on the host with `cargo run --release -- run frames/board/imx95-m1.xcheck` (`host-fake-run.txt`, model). The host results were:
- `model=structural`: 19 both-accept, 3 both-reject, 9 core-only, 3 liftoff-only.
- `model=full`: 21 both-accept, 4 both-reject, 9 core-only.

Every frame the fake accepted for a planner was also accepted by the real kernel for that planner.
The table lists every frame where the host answer and the real one differ:

| Frame | Fake model (host) | Real kernel (`TEST_ONLY`), observed (verdin-imx95, 2026-12-03) | Rule contradicted (rule map) |
| --- | --- | --- | --- |
| 13 `combo-4-layers`, 14 `combo-5-layers`, 15 `combo-6-layers` | core-only in both settings. libliftoff gets `EINVAL` "plane N: zpos 1 already in use" and ends at `placed=2/n` (31 at zpos 5 and one overlay, the rest composed; 205 to 1041 trial commits). | libliftoff's requests with two to four overlays all at `zpos` 1 are accepted, `placed=n/n` | **R6(c) zpos unique (M-ref/K-ok)**. The kernel normalises equal zpos (expected in the imx95 source note §1). This is the direct test the rule map asked for: duplicates on the same planes, accepted. |
| 12 `combo-3-layers`, 30 `zpos-distinct-3`, 31 `zpos-inverted-3`, 32 `zpos-sparse-3` | core-only in both settings: the same R6(c) refusal (the file's current zpos has overlays at 1 and 1) | libliftoff's 3/3 requests are accepted. On the board they used 83 (zpos 1) and 59 (zpos 2), which have **distinct** current values. | **State difference first, R6(c) second.** The fake uses the file's `zpos_now` (31=5, overlays 1, from the 2026-11-28 probe). The board's Weston state had 59=2, so libliftoff's 3-layer request carried no duplicate. These frames do not test R6(c) on the board; frames 13-15 do. |
| 16 `combo-7-layers-beyond-planes` | both-reject in both settings (core `NoPlane`; libliftoff `placed=2/7`, R6(c)) | libliftoff `placed=6/7` accepted; core `advise` 5/7 + target accepted; engine `NoPlane` as on the host | R6(c) for libliftoff, as in 13-15. For the core, the host `run` has no `advise` column, so there is no contradiction on the core side. |
| 26 `combo-partly-off-screen` | core-only in both settings: libliftoff's request with `dst=1200,400,160,100` gets `EINVAL` "destination outside the 1280x800 output" on every overlay | libliftoff's unclipped request on 59 is accepted (`placed=2/2`). The Rust planners' clipped request on 51 is accepted too. | **R7 geometry (M-ref/K-ok)**: the DPU accepts a partly outside destination, as the rule map expected for DPU-style planes. On the host the core was accepted (it clips before it asks). |
| 22 `combo-upscale-2x`, 23 `combo-downscale-2x`, 28 `combo-nv12-upscale-2x` | `structural`: liftoff-only (core profile `generic` refuses any scaling; libliftoff's requests accepted, since there is no scaling rule) | 22 and 28 accepted for all three; 23 composed by all three | No rule contradicted. `structural` has no scaling rule by design. `model=full` (R8, Imx95Dpu profile: upscale yes, downscale no) agrees with the kernel on all three. |
| 25 `combo-off-screen` | core-only in both settings (libliftoff refused, R7) | libliftoff composed the layer too (refused on every plane, inferred) | None. R7 for a **fully** outside destination agrees with the kernel. |
| 24 `combo-rotate-90`, 29 HWLX | both-reject | composed, or not made, as on the host | None (R9(c) and R5 agree with the kernel) |

Rules this run could not test:
- R6(b) zpos range: no value outside 0..5 was sent.
- R9(a) alpha: every plane has `alpha`.
- R11 max_source: no source above 8192.
- R12 full-output: no frame put a small layer alone on a plane that would need it. Frame 17 put a 160x100 layer alone on primary 31 and was accepted, so the primary does not have to cover the output (consistent with `full_output=0`).
- R13 groups: at most one scaled or YUV layer per frame and at most six enabled planes. The six-plane frame 15 was accepted, which is consistent with ANY capacity 6.
- R14: six enabled planes at 1280x800 were accepted.
- `findings/L1-opaque-blend-without-blend-property.xcheck` is **not settled**: every plane on this device has a `pixel blend mode` property.

## 7. Limits of this run (2026-12-03)

- One run on one boot. Assignments and verdicts are observations of this kernel only.
- Each `TEST_ONLY` was sent with Weston stopped and Weston's last plane state still in the kernel. libliftoff's choices depend on that state, through the planes' current `zpos`.
- The kernel's refusals are seen only through libliftoff's composed layers: the driver does not log the errno of each trial commit. Statements about what the kernel refused (frames 23, 25) are **inferred**.
- libliftoff's times are single runs per frame.
- The frames are synthetic shapes on an observed device, not a compositor workload.
- The `scaling=none` header option did not limit the Rust planners here. The Imx95Dpu profile supplies the scaling limits.

## 8. Per-frame table (observed 2026-12-03)

How to read the table:
- An assignment is `layer:plane` (`-` means no plane). "Composed" lists the layers left to composition.
- For `advise`, a composition target plane is listed when layers are composed.
- The `advise` and `Engine` times are the median and p99 over 100 iterations, release build.
- For the engine, `no TEST_ONLY: reject:NoPlane{...}` is the static planner's refusal.
- libliftoff's verdict is that of its last `TEST_ONLY` after `liftoff_output_apply`. Its times are the driver's own single measurement.
- The same data, one table per frame, comes out of `python3 -I scripts/liftoff-real-table.py --board verdin-imx95 liftoff-board-imx95-2026-12-03/result.txt`.

| # | Frame | Layers | libliftoff: layer:plane (placed, composed), TEST_ONLY | `advise`: layer:plane (placed, composed), TEST_ONLY | `Engine::plan+validate`: layer:plane, verdict | Class | `advise` median / p99 µs, observed (verdin-imx95, 2026-12-03) | `Engine` median / p99 µs, observed (verdin-imx95, 2026-12-03) | libliftoff apply / last TEST_ONLY µs, one run, observed (verdin-imx95, 2026-12-03) |
|---|---|---|---|---|---|---|---|---|---|
| 0 | `two-planes` | 2 | `0:31, 1:59` (2/2, composed -), accept | `0:31, 1:51` (2/2, composed -), accept | `0:31, 1:51`, accept | `same-split` | 55.1 / 85.7 | 44.1 / 89.4 | 304.5 / 80.2 |
| 1 | `rotate` | 2 | `0:31, 1:59` (2/2, composed -), accept | `0:31, 1:51` (2/2, composed -), accept | `0:31, 1:51`, accept | `same-split` | 80.9 / 155.2 | 44.9 / 63.5 | 187.9 / 42.4 |
| 2 | `move-0` | 2 | `0:31, 1:59` (2/2, composed -), accept | `0:31, 1:51` (2/2, composed -), accept | `0:31, 1:51`, accept | `same-split` | 43.5 / 46.0 | 45.0 / 69.0 | 177.5 / 42.7 |
| 3 | `move-900` | 2 | `0:31, 1:59` (2/2, composed -), accept | `0:31, 1:51` (2/2, composed -), accept | `0:31, 1:51`, accept | `same-split` | 43.2 / 61.2 | 44.4 / 66.7 | 162.0 / 41.8 |
| 4 | `move-1800` | 2 | `0:31, 1:59` (2/2, composed -), accept | `0:31, 1:51` (2/2, composed -), accept | `0:31, 1:51`, accept | `same-split` | 43.1 / 63.1 | 44.5 / 66.6 | 149.1 / 33.4 |
| 5 | `move-2700` | 2 | `0:31, 1:59` (2/2, composed -), accept | `0:31, 1:51` (2/2, composed -), accept | `0:31, 1:51`, accept | `same-split` | 43.2 / 56.7 | 44.6 / 46.7 | 134.7 / 58.1 |
| 6 | `a-over-b` | 2 | `0:59, 1:31` (2/2, composed -), accept | `0:51, 1:31` (2/2, composed -), accept | `0:51, 1:31`, accept | `same-split` | 43.0 / 49.0 | 44.5 / 46.8 | 132.0 / 33.2 |
| 7 | `b-over-a` | 2 | `0:31, 1:59` (2/2, composed -), accept | `0:31, 1:51` (2/2, composed -), accept | `0:31, 1:51`, accept | `same-split` | 43.8 / 58.1 | 45.0 / 47.5 | 120.8 / 33.3 |
| 8 | `alpha-plane` | 2 | `0:59, 1:31` (2/2, composed -), accept | `0:51, 1:31` (2/2, composed -), accept | `0:51, 1:31`, accept | `same-split` | 43.5 / 48.0 | 45.4 / 48.4 | 126.2 / 33.2 |
| 9 | `alpha-pixel` | 2 | `0:59, 1:31` (2/2, composed -), accept | `0:51, 1:31` (2/2, composed -), accept | `0:51, 1:31`, accept | `same-split` | 43.2 / 50.4 | 44.3 / 47.0 | 116.3 / 33.1 |
| 10 | `combo-1-layer-full` | 1 | `0:31` (1/1, composed -), accept | `0:31` (1/1, composed -), accept | `0:31`, accept | `same-split` | 33.2 / 40.8 | 33.9 / 36.8 | 59.0 / 27.7 |
| 11 | `combo-2-layers` | 2 | `0:31, 1:59` (2/2, composed -), accept | `0:31, 1:51` (2/2, composed -), accept | `0:31, 1:51`, accept | `same-split` | 43.3 / 49.8 | 44.1 / 46.8 | 124.0 / 33.2 |
| 12 | `combo-3-layers` | 3 | `0:31, 1:83, 2:59` (3/3, composed -), accept | `0:31, 1:51, 2:59` (3/3, composed -), accept | `0:31, 1:51, 2:59`, accept | `same-split` | 52.1 / 68.2 | 54.3 / 56.7 | 331.2 / 38.6 |
| 13 | `combo-4-layers` | 4 | `0:31, 1:75, 2:83, 3:59` (4/4, composed -), accept | `0:31, 1:51, 2:59, 3:67` (4/4, composed -), accept | `0:31, 1:51, 2:59, 3:67`, accept | `same-split` | 60.1 / 66.5 | 62.4 / 64.5 | 1065.3 / 43.8 |
| 14 | `combo-5-layers` | 5 | `0:31, 1:67, 2:75, 3:83, 4:59` (5/5, composed -), accept | `0:31, 1:51, 2:59, 3:67, 4:75` (5/5, composed -), accept | `0:31, 1:51, 2:59, 3:67, 4:75`, accept | `same-split` | 105.2 / 122.5 | 105.3 / 129.3 | 3402.6 / 49.6 |
| 15 | `combo-6-layers` | 6 | `0:31, 1:51, 2:67, 3:75, 4:83, 5:59` (6/6, composed -), accept | `0:31, 1:51, 2:59, 3:67, 4:75, 5:83` (6/6, composed -), accept | `0:31, 1:51, 2:59, 3:67, 4:75, 5:83`, accept | `same-split` | 113.1 / 153.2 | 79.7 / 114.3 | 6379.3 / 55.1 |
| 16 | `combo-7-layers-beyond-planes` | 7 | `0:-, 1:31, 2:51, 3:67, 4:75, 5:83, 6:59` (6/7, composed 0), accept | `0:-, 1:-, 2:51, 3:59, 4:67, 5:75, 6:83` (5/7, composed 0,1), accept; blockers `0:Combination,1:Combination`, target 31 | no TEST_ONLY: `reject:NoPlane{layer:6;reasons:OUTPUT\|IN_USE}` | `liftoff-more-planes` | 121.2 / 169.2 | 9.0 / 10.5 | 6303.8 / 54.2 |
| 17 | `combo-1-layer-partial` | 1 | `0:31` (1/1, composed -), accept | `0:31` (1/1, composed -), accept | `0:31`, accept | `same-split` | 32.3 / 34.4 | 33.0 / 40.5 | 59.3 / 27.5 |
| 18 | `combo-plane-alpha-50` | 2 | `0:31, 1:59` (2/2, composed -), accept | `0:31, 1:51` (2/2, composed -), accept | `0:31, 1:51`, accept | `same-split` | 41.5 / 49.0 | 42.9 / 56.6 | 122.9 / 33.2 |
| 19 | `combo-argb-opaque` | 2 | `0:31, 1:59` (2/2, composed -), accept | `0:31, 1:51` (2/2, composed -), accept | `0:31, 1:51`, accept | `same-split` | 43.1 / 48.4 | 44.4 / 46.8 | 123.5 / 33.2 |
| 20 | `combo-blend-premultiplied` | 2 | `0:31, 1:59` (2/2, composed -), accept | `0:31, 1:51` (2/2, composed -), accept | `0:31, 1:51`, accept | `same-split` | 42.9 / 47.7 | 44.2 / 46.3 | 120.8 / 32.9 |
| 21 | `combo-blend-coverage` | 2 | `0:31, 1:59` (2/2, composed -), accept | `0:31, 1:51` (2/2, composed -), accept | `0:31, 1:51`, accept | `same-split` | 41.9 / 48.0 | 43.2 / 45.4 | 132.9 / 33.8 |
| 22 | `combo-upscale-2x` | 2 | `0:31, 1:59` (2/2, composed -), accept | `0:31, 1:51` (2/2, composed -), accept | `0:31, 1:51`, accept | `same-split` | 42.2 / 55.2 | 43.4 / 46.2 | 126.4 / 33.3 |
| 23 | `combo-downscale-2x` | 2 | `0:31, 1:-` (1/2, composed 1), accept | `0:31, 1:-` (1/2, composed 1), accept; blockers `1:Static(SCALING)`, target 51 | no TEST_ONLY: `reject:NoPlane{layer:1;reasons:OUTPUT\|SCALING}` | `same-split` | 48.7 / 57.1 | 5.8 / 6.3 | 384.5 / 26.8 |
| 24 | `combo-rotate-90` | 2 | `0:31, 1:-` (1/2, composed 1), accept | `0:31, 1:-` (1/2, composed 1), accept; blockers `1:Static(TRANSFORM)`, target 51 | no TEST_ONLY: `reject:NoPlane{layer:1;reasons:OUTPUT\|TRANSFORM}` | `same-split` | 49.5 / 54.0 | 5.7 / 6.5 | 78.5 / 28.2 |
| 25 | `combo-off-screen` | 2 | `0:31, 1:-` (1/2, composed 1), accept | `0:31` (1/1, composed -), accept | `0:31`, accept | `same-split` | 34.8 / 40.7 | 35.6 / 37.5 | 815.1 / 26.4 |
| 26 | `combo-partly-off-screen` | 2 | `0:31, 1:59` (2/2, composed -), accept | `0:31, 1:51` (2/2, composed -), accept | `0:31, 1:51`, accept | `same-split` | 44.2 / 48.7 | 45.0 / 47.3 | 131.5 / 33.5 |
| 27 | `combo-nv12` | 2 | `0:31, 1:59` (2/2, composed -), accept | `0:31, 1:51` (2/2, composed -), accept | `0:31, 1:51`, accept | `same-split` | 44.1 / 48.7 | 45.9 / 60.8 | 127.7 / 33.1 |
| 28 | `combo-nv12-upscale-2x` | 2 | `0:31, 1:59` (2/2, composed -), accept | `0:31, 1:51` (2/2, composed -), accept | `0:31, 1:51`, accept | `same-split` | 44.0 / 55.2 | 46.0 / 48.2 | 135.0 / 33.6 |
| 29 | `combo-unsupported-format-HWLX` | 2 | not run (`skipped:unsupported-format`) | not run (`skipped=buffer-14-not-made`) | not run | `not-compared(liftoff-skipped)` | not measured | not measured | not measured |
| 30 | `zpos-distinct-3` | 3 | `0:31, 1:83, 2:59` (3/3, composed -), accept | `0:31, 1:51, 2:59` (3/3, composed -), accept | `0:31, 1:51, 2:59`, accept | `same-split` | 51.9 / 56.9 | 53.9 / 67.4 | 327.7 / 38.6 |
| 31 | `zpos-inverted-3` | 3 | `0:59, 1:83, 2:31` (3/3, composed -), accept | `0:59, 1:51, 2:31` (3/3, composed -), accept | `0:59, 1:51, 2:31`, accept | `same-split` | 52.0 / 54.2 | 54.0 / 56.3 | 333.5 / 38.0 |
| 32 | `zpos-sparse-3` | 3 | `0:31, 1:83, 2:59` (3/3, composed -), accept | `0:31, 1:51, 2:59` (3/3, composed -), accept | `0:31, 1:51, 2:59`, accept | `same-split` | 52.0 / 64.1 | 53.8 / 57.7 | 325.3 / 70.2 |
| 33 | `zpos-bg-on-top-2` | 2 | `0:59, 1:31` (2/2, composed -), accept | `0:51, 1:31` (2/2, composed -), accept | `0:51, 1:31`, accept | `same-split` | 42.6 / 48.5 | 44.0 / 46.3 | 128.4 / 33.4 |

