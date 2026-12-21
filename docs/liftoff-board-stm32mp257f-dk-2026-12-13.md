# libliftoff cross-check on a real kernel: STM32MP257F-DK (ST LTDC), 2026-12-13

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This is the first real-kernel run of the WP5-04 / WP5-06 cross-check on the STM32MP257F-DK (`docs/wp5-04-crosscheck-plan.md` §5 items 2-4).
The display path is LTDC to DSI to an ADV7535 HDMI bridge.
Before this run, the board had host (fake-driver) results only ([`liftoff-crosscheck-rerun-2026-11-29.md`](liftoff-crosscheck-rerun-2026-11-29.md)).
It ran once on the leased DK on 2026-12-13 (host UTC), with the frame file `tools/liftoff-crosscheck/frames/board/stm32mp257f-dk.xcheck` (35 frames).
The board's clock read 2026-12-10, three days behind. The 2026-12-12 regression page records the same offset.
So the `date:` and `timing:` lines of `result.txt` say 2026-12-10, while the session line says 2026-12-13 (§1).
It follows the model of [`liftoff-board-rpi4-2026-12-08.md`](liftoff-board-rpi4-2026-12-08.md).

The run is triaged against [`liftoff-board-expect-stm32mp257-source.md`](liftoff-board-expect-stm32mp257-source.md), which was read from source and written before the run.
**`scripts/liftoff-board-run.sh` printed `restore: ok` and `run: ok`** (§3).
Only `TEST_ONLY` requests were sent, and nothing was committed to the display.

**The main result: libliftoff did not run on any frame.** The C driver reported `skipped:crtc-inactive` on 34 frames and `skipped:unsupported-format` on frame 29.
Every class is `not-compared(liftoff-skipped)` (35 of 35).
The display guard stops Weston, and once Weston has stopped, CRTC 41 has no mode.
`driver_real` skips a frame on an inactive CRTC by design (`c/real/PROTOCOL-real.md` "Frame mapping"; `driver_real.c:689-694`).
The Rust planners still ran, because each of their `TEST_ONLY` requests includes a modeset (§5.1).
**So lead L-1 (the blend question of prediction §3.1) and the planner comparison are not settled by this run.**
The Rust-side rows are observed and agree with the prediction on 34 of 34 compared frames.

The result describes one device, one kernel and one boot. **It is portability evidence outside milestones M1-M3. It is never claimed for a milestone, and no hardware milestone is claimed.**

Raw files are in `liftoff-board-stm32mp257f-dk-2026-12-13/`:
- the runner's fetched files: `result.txt`, `liftoff.out`, `driver.err`, `crosscheck.err` (empty), `header.txt` and `summary.txt`;
- `script-stdout.txt` (everything the runner printed on stdout), `script-stderr.txt` (empty) and `dry-run.txt` (the `--dry-run` pass before the real run);
- `display-stop.txt` and `display-restore.txt`, the `display-guard.sh` stop and restore around the run.

The runner prints its verdict lines on stdout only, not into `summary.txt`.
So the two lines `restore: ok` and `run: ok` were copied from `script-stdout.txt` to the end of `summary.txt`, under a comment line that says so.
Every file went through `scripts/redact-board-log.sh`, which changed nothing.
`scripts/check-no-board-secrets.sh -- docs/liftoff-board-stm32mp257f-dk-2026-12-13/` (path form) reports `clean (files)`.

## 1. Versions and setup (2026-12-13)

| Item | Value |
| --- | --- |
| Board | STM32MP257F-DK, OpenSTLinux Starter Package (st-image-weston) on the microSD, as leased |
| Kernel | `6.6.129` (`uname -r`, observed 2026-12-13), the kernel the prediction assumed (prediction §0) |
| DRM driver | `stm` 1.0.0 on `/dev/dri/card0` (`driver.err`) |
| Display | `card0-HDMI-A-1` connected, `1920x1080` (sysfs, before and after the run) |
| libdrm in the driver | `libdrm-2.4.123` (commit `25dec5b9`), compiled into the static driver |
| libliftoff | pin `c4226a7` (commit `c4226a79b7a5`) |
| Driver build | `bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh`, cross mode, static aarch64, output copied to `driver_real` in a bin directory under the dependency cache. Compiler: Ubuntu clang 18.1.3 (1ubuntu1). Linker: the bootstrapped GNU ld (`binutils-aarch64-linux-gnu 2.44-3`), because the build host has no ld.lld. Debian arm64 sysroot: `libc6-dev 2.41-12+deb13u5`, `linux-libc-dev 6.12.117-1`, `libgcc-14-dev 14.2.0-19` (the script's `versions` file). `file`: ELF 64-bit aarch64, statically linked. |
| Harness build | `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml`, `aarch64-unknown-linux-musl`, release, static; toolchain `rustup`, rustc 1.100.1 |
| Repository commit | `82d7e0eb4a01` (main tip with the predictions page and the DK frames; both binaries were built from it) |
| Frame file | `tools/liftoff-crosscheck/frames/board/stm32mp257f-dk.xcheck`, 35 frames, `output=41` |
| Runner options | `BOARD_SSH` from the lease (root login, so no `BOARD_SUDO`), `--device /dev/dri/card0`, `--iterations 100`, `--display-unit display-manager` (§3) |
| Blend enum in the driver | `pixel blend mode values kernel defaults: opaque=2 premul=0 coverage=1` (`driver.err`): no plane has the property, so the kernel numbering is used. This is what prediction §3.1 expected. |
| `real` header | `options: profile=Generic scaling=up:0xffffffff/down:0x10000`; `device-outputs: 41`; `device-planes: 34,42,49` |
| Prediction branch | **SC-A** (the file's first explicit `scaling=` allows upscale) and plane-count row **3** of prediction §4 (planes 34, 42 and 49 reach CRTC 41) |
| Board clock | 2026-12-10 08:17Z when the host read 2026-12-13 15:41Z: three days behind, as on 2026-12-11 and 2026-12-12 |
| Timing conditions | 2 cores; cpufreq governor `schedutil`, not pinned; load average 0.17 before the run. Weston stopped for the run. Other board processes were not checked. |

## 2. Origin labels

| Data | Origin label |
| --- | --- |
| Frame shapes | **synthetic shape**, adapted from the i.MX95 M1 frames via `rpi5-bcm2712.xcheck` and `nanopc-t6-rk3588.xcheck` (the frame file's header) |
| Topology lines of the frame file | **observed 2026-12-13** (fresh probe, `topologies/stm32mp257f-dk.xcheck`). `real` does not use them; its capabilities come from the device. Only the `scaling=` and `profile` lines are taken from the file. |
| Assignments, verdicts, refusals and times in `result.txt` / `liftoff.out` | **observed (stm32mp257f-dk, 2026-12-13 host UTC; board clock 2026-12-10)** |
| Display state before and after, unit states, versions | **observed (stm32mp257f-dk, 2026-12-13)**, read only (systemd, sysfs, debugfs `state`) |
| Predictions | **read from source** / **inferred**, from `liftoff-board-expect-stm32mp257-source.md` (2026-12-13, no board) |
| Host fake-model answers | not rerun here (item `host-rerun-stm32mp257` of plan 436 holds the host rerun) |

## 3. Session, display state and verdict lines (2026-12-13)

**Display as found** (board clock 2026-12-10 08:16Z, host 2026-12-13 15:40Z; observed, read only):
- `display-manager`, `weston-graphical-session` and `seatd-weston` are `active`, and `weston` is `inactive`. One `weston` process runs, with `weston-keyboard` and `weston-desktop-shell`.
- `card0-HDMI-A-1` is `connected`, and its first mode is `1920x1080`.
- `/tmp` holds 11 entries besides `.` and `..`, `demo_launcher.lock` among them. dmesg has 1240 lines.

**display-guard around the DRM-master run.** `scripts/display-guard.sh` was copied to its own `mktemp -d` directory under `/tmp` on the board.
It ran `stop` before the runner and `restore` after it.
This time `detect` listed all three Weston units by itself. The 2026-12-11 and 2026-12-12 regression pages had to record two of them by hand.
So the hand-recording step of those pages found nothing left to do.
`display-stop.txt`, verbatim (board clock):

```
Thu Dec 10 08:17:19 UTC 2026
before: display-manager active
before: weston inactive
before: weston-graphical-session active
before: seatd-weston active
display-manager.service
weston-graphical-session.service
seatd-weston.service
detect exit 0
DISPLAY-GUARD stopped display-manager.service
DISPLAY-GUARD stopped weston-graphical-session.service
DISPLAY-GUARD stopped seatd-weston.service
stop exit 0
state file bytes: 78
after stop: display-manager inactive
after stop: weston-graphical-session inactive
after stop: seatd-weston inactive
display-manager.service
weston-graphical-session.service
seatd-weston.service
pgrep exit 1
```

`--display-unit display-manager` was given to the runner as well.
The guard had already stopped the unit, so the runner found it `inactive before the run`, stopped nothing and started nothing.
The guard's restore is what brought Weston back.

**The runner's own output** (`script-stdout.txt`, verbatim; exit status 0; host 2026-12-13 15:41:35Z to 15:41:45Z):

```
SESSION start=2026-12-13 15:41Z (host UTC) kernel=6.6.129 device=/dev/dri/card0 iterations=100
DISPLAY-ACTIVE-UNITS: 
UNIT display-manager.service: inactive before the run
mode card0-HDMI-A-1 1920x1080;
STEP driver_real exit=0
liftoff-crosscheck real: 35 frames, 100 iterations, driver stm, result in result.txt
classes: not-compared(liftoff-skipped)=35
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

`summary.txt` also holds four `tar: ... time stamp ... in the future` lines.
They come from the board's clock being three days behind the host's when the binaries were unpacked, and are harmless.
`script-stderr.txt` is empty.

`display-restore.txt`, verbatim (board clock, after the runner had exited):

```
Thu Dec 10 08:17:44 UTC 2026
DISPLAY-GUARD restored seatd-weston.service active
DISPLAY-GUARD restored weston-graphical-session.service active
DISPLAY-GUARD restored display-manager.service active
restore exit 0
after: display-manager active
after: weston-graphical-session active
after: seatd-weston active
card0-HDMI-A-1 connected
harness processes: 0 0
compositor processes: 1
dmesg lines: 1242
```

The display-guard restore verdict is **`restore exit 0`, all three units `restored ... active`**.
The guard's directory was then removed.

**Post-run state** (board clock 2026-12-10 08:18Z, host 2026-12-13; observed, read only):
- `systemctl is-active display-manager weston-graphical-session seatd-weston` prints `active` three times.
- debugfs `state`: `crtc[41]` `enable=1 active=1`, so Weston has lit the CRTC again.
- `/tmp` holds the same 11 entries as before, with no `liftoff-board.*` or guard directory. `demo_launcher.lock` was missing right after the restore and was back about a minute later; Weston's demo launcher creates it again.
- The journal shows `weston-graphical-session` stopped at 08:17:20 and started at 08:17:51 (board clock).
- dmesg grew from 1240 to 1242 lines. The new lines are `icmp: detected local route` network messages, which also appear before and after the run window. No DRM or LTDC line was added.

Nothing was installed on the board. The board was not rebooted, no module was loaded, and no DRM, udev, seat or boot configuration was changed.
No second attempt was made. The restore was `ok`, and a rerun with the same tools would meet the same inactive CRTC (§5.2).

## 4. Summary (observed 2026-12-13)

| Class (`advise` against libliftoff) | Frames |
| --- | --- |
| `not-compared(liftoff-skipped)` | 35 (34 `skipped:crtc-inactive`, frame 29 `skipped:unsupported-format`) |

Class counts as printed: `not-compared(liftoff-skipped)=35` (35 frames).

**libliftoff** (observed 2026-12-13): no frame was asked. `liftoff.out` has `verdict=skipped:crtc-inactive placed=0/n apply_ns=0 test_ns=0` on frames 0-28 and 30-34.
On frame 29 it has `skipped:unsupported-format`, because the format check runs before the CRTC check.

**Rust planners** (observed 2026-12-13, 34 frames, frame 29 `buffer-14-not-made`):
- `advise` accepted all 34 frames. It placed every layer on 24 frames. On 10 frames it composed layers:
  - `combo-4-layers` to `combo-7-layers` and `combo-4-layers-beyond-planes`: the composition target on 34, the top two layers on 42 and 49, the rest composed (`Combination`).
  - `combo-argb-opaque` and `combo-blend-coverage`: `Static(BLEND)`.
  - `combo-downscale-2x`: `Static(SCALING)`.
  - `combo-rotate-90`: `Static(TRANSFORM)`.
  - `combo-nv12-upscale-2x`: `Backend`, after four kernel `EINVAL`.
- `Engine::validate` accepted 24 frames and refused 10:
  - `NoPlane{IN_USE}` on the five plane-count frames;
  - `NoPlane{BLEND}` on frames 19 and 21;
  - `NoPlane{SCALING}` on frame 23;
  - `NoPlane{TRANSFORM}` on frame 24;
  - `BackendRejected{candidates:2}` on frame 28, with two kernel `EINVAL`.
- Where both accepted, `advise` and the engine gave the same assignment. `*_stable=1` on every frame.
- `combo-upscale-2x` (240x135 to 480x270, XR24) was accepted on overlay 42, with no refusal. `combo-nv12` was accepted with NV12 on 42.
- Every kernel refusal (`EINVAL`) is on `combo-nv12-upscale-2x`, as predicted.
- The plane order is 34, 42, 49 on every frame, matching their current zpos 0, 1, 2. Where the top layer is the full-screen one (`zpos-inverted-3`, `zpos-bg-on-top-2`, `a-over-b`, `alpha-*`), core put it on the higher plane. No crossed zpos was asked of the kernel (§5.2).

**What the Rust `TEST_ONLY` requests asked** (read from source, `crates/composition-drm/src/lib.rs:1206-1234`, `1354-1366`).
In real mode, every check request also sets the connector's `CRTC_ID`, the CRTC's `MODE_ID` and `ACTIVE=1`, with `TEST_ONLY | ALLOW_MODESET`.
This is because `modeset_done` is never set without a real commit.
The mode was the connector's first mode, 1920x1080, since CRTC 41 had none (`lib.rs:482`).
So each accept on this board means the kernel accepted **enabling the CRTC at 1920x1080 with these planes**. It is not a plane-only update.
That also brings the DSI host and the ADV7535 bridge into each check. The prediction said those are never asked (prediction §0); that holds for libliftoff's plane-only requests, not for these.

Timings, observed 2026-12-13 (host UTC; `result.txt` stamps them 2026-12-10 by the board clock). Conditions: governor `schedutil`, not pinned; Weston stopped; single boot; release builds as in §1.
- **Rust planners, 100 iterations each, medians (observed 2026-12-13):**
  - `advise`: 437.0-438.5 µs for 1 layer; 448.9-530.1 µs for 2 layers; 462.5-465.2 µs for 3 layers; 488.2 / 554.5 / 602.5 / 650.8 µs for 4 / 5 / 6 / 7 layers (two layers placed, the rest composed). `combo-nv12-upscale-2x`, with five checks: 2267.4 µs.
  - `Engine::plan+validate`: 438.1-440.4 µs for 1 layer; 451.2-506.2 µs for 2 layers; 465.2-468.1 µs for 3 layers. `combo-nv12-upscale-2x` refused after two checks: 897.3 µs.
  - Static refusals, with no `TEST_ONLY` sent (frames 13-16, 19, 21, 23, 24, 34): 5.0-10.3 µs (observed 2026-12-13).
  - p99 is at most 4958.3 µs (frame 16, `advise`) and 4092.5 µs (frame 15). Every other p99 is at most 700.6 µs (observed 2026-12-13).
  - These checks include a modeset (above), so they are **not comparable** with the plane-only check times of boards whose CRTC was lit (for example RPi4, 74-110 µs, observed 2026-12-08). That the modeset explains the difference is **inferred**, not measured.
- **libliftoff**: not measured (no frame ran).

## 5. Triage (run of 2026-12-13)

Each row below is a frame where `advise`, `Engine::plan` + `validate` and libliftoff disagree with each other, or disagree with the prediction page [`liftoff-board-expect-stm32mp257-source.md`](liftoff-board-expect-stm32mp257-source.md) (cited as **P**).
Classes used: **expected model difference**, **hardware rule**, **harness artefact**, **lead**. Each row also says **predicted** or **not predicted**.

### 5.1 Disagreements between the planners (2026-12-13)

libliftoff has no result on any frame, so the only planner disagreements are between `advise` and the engine.

| Frame | What differs (observed 2026-12-13) | Predicted? | Class | Triage and evidence |
| --- | --- | --- | --- | --- |
| 13-16 `combo-4-layers` … `combo-7-layers`, 34 `combo-4-layers-beyond-planes` | `advise` accepts with 2 layers on 42 and 49 and the target on 34; the rest are composed (`Combination`). The engine refuses with `NoPlane{layer:3;reasons:IN_USE}`. | **predicted** (P §4 row "3", P §5 rows `combo-4-layers` … and `combo-<P+1>-layers-beyond-planes`) | **hardware rule** (3 planes, P D1) and **expected model difference** | `advise` splits a frame and `Engine::plan` is binding, as on every board. The prediction's "2 direct + target" holds exactly. The reason is printed as `IN_USE`, where the prediction said `NoPlane`: it is the same refusal, and the reason word is the engine's name for "every plane is taken". |
| 19 `combo-argb-opaque`, 21 `combo-blend-coverage` | `advise` 1/2, the AR24 layer composed with `Static(BLEND)`. The engine refuses with `NoPlane{BLEND}`. | **predicted** (P §5 rows; P §3.1 "What core does here"; P G2) | **expected model difference** | Real mode reports every LTDC plane as Premultiplied only, because there is no `pixel blend mode` property (P D2, `crates/composition-drm/src/lib.rs:579-594`). So an `opaque` AR24 layer or a `coverage` layer cannot be placed by core. The kernel would accept them (no property, P L7); this is not a kernel refusal. |
| 23 `combo-downscale-2x` | `advise` 1/2 `Static(SCALING)`; the engine refuses `NoPlane{SCALING}`. | **predicted** (P §5) | **hardware rule** through the file's `down:0x10000` | The file's limit forbids downscale, which matches the LTDC rule (P D4, L1). No `TEST_ONLY` was needed. |
| 24 `combo-rotate-90` | `advise` 1/2 `Static(TRANSFORM)`; the engine refuses `NoPlane{TRANSFORM}`. | **predicted** (P §1, §3.4) | **harness artefact** (no rotation caps in real mode) | Real mode reports no rotation (`crates/composition-drm/src/lib.rs:14`), so core never offers a rotated layer to a plane. The kernel was not asked, so the rot90 primary path of P L3 was not touched. |
| 28 `combo-nv12-upscale-2x` | `advise` 1/2, NV12 composed (blocker `Backend`) after `EINVAL` ×4; the engine refuses `BackendRejected{candidates:2}` after `EINVAL` ×2. `plan` (static) accepts. | **predicted** (P §5 row, SC-A: "after a kernel `EINVAL` on 42") | **hardware rule** | Under SC-A, core offers the scaled NV12 layer, and the kernel refuses it: a YUV size change on 42, and the format on 34 and 49 (P D4, D5, L1, L4). This matches the observation of 2026-11-27 (P "LB"/"SE"). This is the only frame where the kernel refused anything. |

### 5.2 Where the run differs from the prediction (2026-12-13)

The prediction held for the `advise` and engine columns on all 34 compared frames.
It held for frame 29 (`skip` / `skip`) in all columns.
It did **not** hold for the libliftoff column on the other 34 frames.

| Frame | Predicted (P) | Observed (2026-12-13) | Predicted? | Class | Triage |
| --- | --- | --- | --- | --- | --- |
| 0-28, 30-34 (34 frames), libliftoff column | `accept 0/n`, or `accept 1/2` on `alpha-pixel` and `combo-blend-premultiplied` (P §3.1, §5) | `skipped:crtc-inactive`, `placed=0/n`, `apply_ns=0` | **not predicted** | **harness artefact**, and a **lead** | CRTC 41 has no mode once Weston is stopped. `driver_real` reads `mode_valid` and skips the frame (`driver_real.c:689-694`; `PROTOCOL-real.md`, "Frame mapping": "libliftoff only changes plane properties and leaves the CRTC's mode alone"). The prediction assumed the run would find the CRTC lit, as on the RPi4 run, where fbcon held it (R4 §3, observed 2026-12-08). P's surprise list (§7) covers a libliftoff `reject` on a CRTC with no plane, but not a skipped frame. Cause: this image has no fbcon to keep a mode after the compositor drops master. That is **inferred**: no fbdev node was checked, and the CRTC state while Weston was stopped was not read; the driver's `mode_valid` 0 is the only evidence. When the master closes, the DRM core removes Weston's framebuffers, which turns off the CRTC whose primary they fed. That is also **inferred** (DRM core not read). **Lead L-a** (§5.3). |
| same 34 frames, class column | `advise-more-planes` on most frames (P §5 "Classes") | `not-compared(liftoff-skipped)` | **not predicted** | **harness artefact** | Follows from the row above. L-1 (P §3.1) is **not settled**. The `driver.err` line `opaque=2 premul=0 coverage=1` confirms the half of P §3.1 that can be read without a `TEST_ONLY`: the driver did not find the property and used the kernel numbering. |
| All Rust-side accepts | accept, by a plane-only `TEST_ONLY` (P §1) | accept, but each request also enabled CRTC 41 at 1920x1080 with `ALLOW_MODESET` (§4) | **not predicted** (as a request shape) | **harness artefact** | The verdicts match P. The request is wider than P assumed: P §0 says the DSI and ADV7535 `mode_valid` are never asked, and through these checks they were. No refusal came from that path. |
| 22 `combo-upscale-2x` | SC-A: accept 2/2 on 34 or 42; a refused try on 49 may show `EINVAL` | accept 2/2, layer 1 on 42, no refusal (`advise_checks=1`) | **predicted** | **hardware rule** confirmed | 2x upscale on 42 accepted, as observed on 2026-11-27 (P D4). Core tried 42 first, so 49 was never asked. P §7's surprise "core accepts an upscale on plane 49" did not occur. |
| 31 `zpos-inverted-3`, 33 `zpos-bg-on-top-2`, 6 `a-over-b` | accept; "the S7-3 case on the kernel side" (P §3.2) | accept; the full-screen top layer on the higher plane (49 or 42), the bottom layer on 34 | **predicted** in verdict; the restack **not exercised** | **expected model difference** (none in verdict) | Core assigned layers in the planes' current zpos order (34 < 42 < 49), so it never had to cross the primary over an overlay. The zpos values written are 0, 1 and 2, the current ones (P §3.2, `planner.rs:783-797`). That is **inferred**: `result.txt` does not print zpos. The kernel side of S7-3 (a crossed stack) stays as observed on 2026-11-27 (P SE Q5) and is not re-observed here. |
| 25 `combo-off-screen`, 26 `combo-partly-off-screen`, 17 `combo-1-layer-partial` | accept 1/1 (layer dropped), 2/2, 1/1 | as predicted | **predicted** | **hardware rule** confirmed (Rust side) | No primary-plane or position refusal (P D7, L8, L9). P §7's "core refused where it leaves the primary unused" did not occur. No frame here leaves 34 unused, though: every assignment uses 34. |
| 27 `combo-nv12` | accept 2/2, NV12 on 42 | accept 2/2, NV12 on 42, background on 34 | **predicted** | **hardware rule** confirmed | P D5. |

**P §7 surprise list** (checked against this run; observed 2026-12-13):
- libliftoff placing an `opaque` XR24 layer: not asked.
- libliftoff `reject` with nothing placed: not asked.
- core upscale on 49, or a downscale or NV12 upscale accepted: none.
- a refused core zpos write: none.
- core refused where the primary is unused: none.
- plane count other than 3, a blend property, or NV12 off 42: none. `device-planes: 34,42,49`, and the driver found no blend property.
- a `TEST_ONLY` that changed the screen: none observable. Weston was stopped and the CRTC was off throughout.
- a kernel other than `6.6.129`: no.

### 5.3 Leads for the planner (not done here)

- **L-a The libliftoff leg needs a lit CRTC, and this board has none without the compositor.**
  - A rerun with the same tools meets the same skip.
  - Option 1: give `driver_real` the Rust side's behaviour. When the CRTC is inactive, it would add `CRTC_ID`, `MODE_ID` and `ACTIVE` to its request and pass `TEST_ONLY | ALLOW_MODESET`. libliftoff passes the caller's flags to its test commits (inferred, not checked in `c4226a7`).
  - Option 2: an owner-approved real modeset before the run. That is outside this plan's `TEST_ONLY`-only rule.
  - Either is a tool or rule change, outside this item.
- **L-b The Rust side always includes a modeset in real mode** (`lib.rs:1217`). On boards with a lit CRTC at the same mode this is probably a no-op change (inferred). Here it widened every check to the DSI and bridge path, and it puts these times in a different class from the other boards' times (§4).
- **L-c The runner writes its verdict lines to stdout only.** A contract that expects `restore: ok` in `summary.txt` needs the lines copied there by hand, as was done here (intro).
- **L-d** `display-guard.sh` now finds `weston-graphical-session` and `seatd-weston` itself (§3). The defect listed on the 2026-12-11 and 2026-12-12 regression pages looks fixed (observed 2026-12-13). That page belongs to another plan and is not edited here.

## 6. The host findings against their predicted real-`TEST_ONLY` form (2026-12-13)

Real mode runs the frame file only, so no finding file was run on the board in this session.
For each `findings/stm32mp257*.xcheck`, the table gives the form P §6 predicts and what this run says about it. All of it is **inferred** or **observed 2026-12-13 on the Rust side only**; no finding is settled.

| Finding file | Host class (2026-11-28 / 2026-11-29) | Predicted real form (P §6) | Bearing of this run (2026-12-13) |
| --- | --- | --- | --- |
| `stm32mp257-probe.observed.rand.0028.s1dcb3aacd9131757.full.xcheck` | core-only (S7-3) | **changes form**: not runnable (YV12, BX24 cannot be made by either side); an NV12/XR24 variant would reproduce core-only | Not run. The run shows that NV12 on 42 with an XR24 background is accepted on the Rust side (frame 27). That supports the variant's buffers. No crossed zpos was asked (§5.2), so S7-3 is still not checked on the kernel. |
| `stm32mp257-probe.observed.rand.0028.fixed-zpos.xcheck` | both-reject (control) | **disappears**: pinned zpos cannot be expressed through `real` | Not run. Nothing in this run changes that. |
| `stm32mp257-probe.observed.rand.0028.reordered.xcheck` | both-accept (control) | **changes form**: with NV12/XR24, expected same-split | Not run. The Rust side used the planes in their current zpos order on every frame (§4). That is the order this control relies on. |
| `stm32mp257-probe.observed.scale.0000.s5173e21bf4dcdf3f.structural.xcheck` | liftoff-only under `structural`, both-reject under `full` | **reproduces** the `structural` form; the `full` both-reject **disappears** (the kernel has a scaler on 34 and 42) | Not run. The kernel accepted a 2x XR24 upscale on 42 through core (frame 22, with a modeset in the request). That is consistent with "the kernel has a scaler" (P D4). The libliftoff half is not measured. |
| `stm32mp257.observed.rand.0015.s8570e2b48eb42e2d.full.xcheck` | core-only (S7-3) | **changes form**: engine `NoPlane TRANSFORM`, advise 1/2, libliftoff 1/2 with `rot180` on 34 | Not run. Core composed every rotated layer (frame 24, `Static(TRANSFORM)`), which is the harness rule P G3 cites. The libliftoff half is not measured. |
| `stm32mp257.observed.rand.0018.lone-reflection.xcheck` | both-accept (artefact fixed) | **changes form**: from both-accept to `liftoff-more-planes` | Not run. Same harness rule (no rotation caps). The libliftoff half is not measured. |

None of the six can reach its predicted form until L-a is resolved, because each prediction's libliftoff half needs `driver_real` on a lit CRTC.

## 7. Limits of this run (2026-12-13)

- This is one run on one boot of one board. Assignments and verdicts are observations of this kernel only.
- **libliftoff ran on no frame**, so this page compares no planner with libliftoff.
- Every Rust check included a CRTC enable at 1920x1080 (§4). A plane-only update on the lit CRTC Weston leaves was not asked.
- The Rust times are medians over 100 iterations at an unpinned `schedutil` clock, measured with the modeset included.
- The frame shapes are synthetic, on an observed device. This is not a compositor workload.
- No picture was checked, and none was made: the CRTC was off and nothing was committed. A `TEST_ONLY` accept is not a picture (P §1).
- The board's clock is three days behind. Dates on this page are host UTC unless marked "board clock".

## 8. Method (2026-12-13)

The ssh destination is written `<board>`. The board work directories are written `$G` (guard) and the runner's own `mktemp` directory.

```
# host
bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh            # cross mode; -> liftoff-real-driver
scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml   # -> liftoff-crosscheck
# bin dir under the dependency cache: driver_real (= liftoff-real-driver), liftoff-crosscheck
bash scripts/liftoff-board-run.sh --dry-run ... > OUT/dry-run.txt
ssh <board> -- mktemp -d /tmp/lg.XXXXXX                               # -> $G; display-guard.sh copied there
ssh <board> -- 'sh $G/display-guard.sh detect; sh $G/display-guard.sh stop $G/display.state; ...'   # -> display-stop.txt
BOARD_SSH=<board> bash scripts/liftoff-board-run.sh --bin-dir BIN \
    --frames tools/liftoff-crosscheck/frames/board/stm32mp257f-dk.xcheck \
    --device /dev/dri/card0 --display-unit display-manager --iterations 100 \
    --out docs/liftoff-board-stm32mp257f-dk-2026-12-13
ssh <board> -- 'sh $G/display-guard.sh restore $G/display.state; systemctl is-active ...'           # -> display-restore.txt
ssh <board> -- 'rm -rf $G; ls -a /tmp'
# every file through scripts/redact-board-log.sh (no change)
python3 -I scripts/liftoff-real-table.py --board stm32mp257f-dk docs/liftoff-board-stm32mp257f-dk-2026-12-13/result.txt
```

`file` and `zstd` were already on this build host, so nothing was unpacked for them.
The dependency cache was empty at the start. The build script fetched libliftoff `c4226a7`, libdrm `25dec5b9` and the Debian arm64 sysroot and binutils into it, as documented.
No build tree was under `/tmp`: the driver was built in `$TMPDIR` and the harness in the workspace's `target/`.

## 9. Per-frame tables (observed 2026-12-13, board clock 2026-12-10)

These tables were made with `python3 -I scripts/liftoff-real-table.py --board stm32mp257f-dk docs/liftoff-board-stm32mp257f-dk-2026-12-13/result.txt`.
The output is unchanged, except that its first heading (`## result.txt`) is left out.
Its dates are the board clock's 2026-12-10; the run took place on 2026-12-13 (host UTC).

### Versions and run

| key | value |
|---|---|
| format | liftoff-crosscheck real 1 |
| date | 2026-12-10 |
| kernel | Linux 6.6.129 aarch64 |
| driver | stm |
| device | /dev/dri/card0 |
| libliftoff | c4226a7 (v0.5.0), joined from the C driver's output |
| input | frames.xcheck |
| origin | observed 2026-12-13 fresh probe of the STM32MP257F-DK (fixtures/<board>-2026-12-13.probe.txt); constraints read from stm32mp257-ltdc-source-full.md and stm32mp257-ltdc-transform-source.md; frame shapes synthetic |
| options | profile=Generic scaling=up:0xffffffff/down:0x10000 |
| compose-target | XR24 linear opaque, the size of the output |
| device-outputs | 41 |
| device-planes | 34,42,49 |
| iterations | 100 |
| board label | stm32mp257f-dk |

Timing: observed 2026-12-10; wall time (std::time::Instant) around one call with its TEST_ONLY checks, median and p99 over 100 iterations, release build; liftoff_apply_ns and liftoff_test_ns are the C driver's own figures

Claim: one device, kernel and boot; TEST_ONLY only, nothing committed; no hardware milestone is claimed

Note: buffer 14 not made: unknown fourcc

### Frame 0 `two-planes`

layers=2 alpha0=- class=`not-compared(liftoff-skipped)`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:34 1:42 | - | - | 450.8 us observed (stm32mp257f-dk, 2026-12-10) | 540.8 us observed (stm32mp257f-dk, 2026-12-10) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:34 1:42 | - | - | 453.1 us observed (stm32mp257f-dk, 2026-12-10) | 476.1 us observed (stm32mp257f-dk, 2026-12-10) |
| libliftoff | skipped:crtc-inactive | - | - | - | - | not measured | not measured |

### Frame 1 `rotate`

layers=2 alpha0=- class=`not-compared(liftoff-skipped)`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:34 1:42 | - | - | 449.8 us observed (stm32mp257f-dk, 2026-12-10) | 473.3 us observed (stm32mp257f-dk, 2026-12-10) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:34 1:42 | - | - | 452.5 us observed (stm32mp257f-dk, 2026-12-10) | 481.1 us observed (stm32mp257f-dk, 2026-12-10) |
| libliftoff | skipped:crtc-inactive | - | - | - | - | not measured | not measured |

### Frame 2 `move-0`

layers=2 alpha0=- class=`not-compared(liftoff-skipped)`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:34 1:42 | - | - | 451.0 us observed (stm32mp257f-dk, 2026-12-10) | 477.9 us observed (stm32mp257f-dk, 2026-12-10) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:34 1:42 | - | - | 452.8 us observed (stm32mp257f-dk, 2026-12-10) | 481.2 us observed (stm32mp257f-dk, 2026-12-10) |
| libliftoff | skipped:crtc-inactive | - | - | - | - | not measured | not measured |

### Frame 3 `move-900`

layers=2 alpha0=- class=`not-compared(liftoff-skipped)`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:34 1:42 | - | - | 451.1 us observed (stm32mp257f-dk, 2026-12-10) | 474.4 us observed (stm32mp257f-dk, 2026-12-10) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:34 1:42 | - | - | 453.4 us observed (stm32mp257f-dk, 2026-12-10) | 477.7 us observed (stm32mp257f-dk, 2026-12-10) |
| libliftoff | skipped:crtc-inactive | - | - | - | - | not measured | not measured |

### Frame 4 `move-1800`

layers=2 alpha0=- class=`not-compared(liftoff-skipped)`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:34 1:42 | - | - | 451.4 us observed (stm32mp257f-dk, 2026-12-10) | 479.6 us observed (stm32mp257f-dk, 2026-12-10) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:34 1:42 | - | - | 453.4 us observed (stm32mp257f-dk, 2026-12-10) | 494.4 us observed (stm32mp257f-dk, 2026-12-10) |
| libliftoff | skipped:crtc-inactive | - | - | - | - | not measured | not measured |

### Frame 5 `move-2700`

layers=2 alpha0=- class=`not-compared(liftoff-skipped)`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:34 1:42 | - | - | 451.6 us observed (stm32mp257f-dk, 2026-12-10) | 485.6 us observed (stm32mp257f-dk, 2026-12-10) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:34 1:42 | - | - | 505.9 us observed (stm32mp257f-dk, 2026-12-10) | 591.1 us observed (stm32mp257f-dk, 2026-12-10) |
| libliftoff | skipped:crtc-inactive | - | - | - | - | not measured | not measured |

### Frame 6 `a-over-b`

layers=2 alpha0=- class=`not-compared(liftoff-skipped)`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:42 1:34 | - | - | 504.1 us observed (stm32mp257f-dk, 2026-12-10) | 596.4 us observed (stm32mp257f-dk, 2026-12-10) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:42 1:34 | - | - | 506.2 us observed (stm32mp257f-dk, 2026-12-10) | 649.0 us observed (stm32mp257f-dk, 2026-12-10) |
| libliftoff | skipped:crtc-inactive | - | - | - | - | not measured | not measured |

### Frame 7 `b-over-a`

layers=2 alpha0=- class=`not-compared(liftoff-skipped)`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:34 1:42 | - | - | 450.2 us observed (stm32mp257f-dk, 2026-12-10) | 514.3 us observed (stm32mp257f-dk, 2026-12-10) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:34 1:42 | - | - | 452.5 us observed (stm32mp257f-dk, 2026-12-10) | 473.9 us observed (stm32mp257f-dk, 2026-12-10) |
| libliftoff | skipped:crtc-inactive | - | - | - | - | not measured | not measured |

### Frame 8 `alpha-plane`

layers=2 alpha0=- class=`not-compared(liftoff-skipped)`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:42 1:34 | - | - | 449.9 us observed (stm32mp257f-dk, 2026-12-10) | 469.7 us observed (stm32mp257f-dk, 2026-12-10) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:42 1:34 | - | - | 452.4 us observed (stm32mp257f-dk, 2026-12-10) | 471.2 us observed (stm32mp257f-dk, 2026-12-10) |
| libliftoff | skipped:crtc-inactive | - | - | - | - | not measured | not measured |

### Frame 9 `alpha-pixel`

layers=2 alpha0=- class=`not-compared(liftoff-skipped)`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:42 1:34 | - | - | 451.4 us observed (stm32mp257f-dk, 2026-12-10) | 537.0 us observed (stm32mp257f-dk, 2026-12-10) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:42 1:34 | - | - | 452.8 us observed (stm32mp257f-dk, 2026-12-10) | 500.6 us observed (stm32mp257f-dk, 2026-12-10) |
| libliftoff | skipped:crtc-inactive | - | - | - | - | not measured | not measured |

### Frame 10 `combo-1-layer-full`

layers=1 alpha0=- class=`not-compared(liftoff-skipped)`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/1 | 0:34 | - | - | 438.0 us observed (stm32mp257f-dk, 2026-12-10) | 493.2 us observed (stm32mp257f-dk, 2026-12-10) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:34 | - | - | 440.4 us observed (stm32mp257f-dk, 2026-12-10) | 475.4 us observed (stm32mp257f-dk, 2026-12-10) |
| libliftoff | skipped:crtc-inactive | - | - | - | - | not measured | not measured |

### Frame 11 `combo-2-layers`

layers=2 alpha0=- class=`not-compared(liftoff-skipped)`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:34 1:42 | - | - | 509.5 us observed (stm32mp257f-dk, 2026-12-10) | 614.2 us observed (stm32mp257f-dk, 2026-12-10) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:34 1:42 | - | - | 454.2 us observed (stm32mp257f-dk, 2026-12-10) | 529.2 us observed (stm32mp257f-dk, 2026-12-10) |
| libliftoff | skipped:crtc-inactive | - | - | - | - | not measured | not measured |

### Frame 12 `combo-3-layers`

layers=3 alpha0=- class=`not-compared(liftoff-skipped)`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 3/3 | 0:34 1:42 2:49 | - | - | 465.2 us observed (stm32mp257f-dk, 2026-12-10) | 490.4 us observed (stm32mp257f-dk, 2026-12-10) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:34 1:42 2:49 | - | - | 468.1 us observed (stm32mp257f-dk, 2026-12-10) | 500.5 us observed (stm32mp257f-dk, 2026-12-10) |
| libliftoff | skipped:crtc-inactive | - | - | - | - | not measured | not measured |

### Frame 13 `combo-4-layers`

layers=4 alpha0=- class=`not-compared(liftoff-skipped)`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/4 | 0:- 1:- 2:42 3:49 | 0,1 | - | 488.2 us observed (stm32mp257f-dk, 2026-12-10) | 540.6 us observed (stm32mp257f-dk, 2026-12-10) |
| engine plan (static) | reject:NoPlane{layer:3;reasons:IN_USE} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:3;reasons:IN_USE} | - | none | - | - | 6.7 us observed (stm32mp257f-dk, 2026-12-10) | 7.0 us observed (stm32mp257f-dk, 2026-12-10) |
| libliftoff | skipped:crtc-inactive | - | - | - | - | not measured | not measured |

### Frame 14 `combo-5-layers`

layers=5 alpha0=- class=`not-compared(liftoff-skipped)`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/5 | 0:- 1:- 2:- 3:42 4:49 | 0,1,2 | - | 554.5 us observed (stm32mp257f-dk, 2026-12-10) | 667.6 us observed (stm32mp257f-dk, 2026-12-10) |
| engine plan (static) | reject:NoPlane{layer:3;reasons:IN_USE} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:3;reasons:IN_USE} | - | none | - | - | 7.8 us observed (stm32mp257f-dk, 2026-12-10) | 8.6 us observed (stm32mp257f-dk, 2026-12-10) |
| libliftoff | skipped:crtc-inactive | - | - | - | - | not measured | not measured |

### Frame 15 `combo-6-layers`

layers=6 alpha0=- class=`not-compared(liftoff-skipped)`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/6 | 0:- 1:- 2:- 3:- 4:42 5:49 | 0,1,2,3 | - | 602.5 us observed (stm32mp257f-dk, 2026-12-10) | 4.093 ms observed (stm32mp257f-dk, 2026-12-10) |
| engine plan (static) | reject:NoPlane{layer:3;reasons:IN_USE} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:3;reasons:IN_USE} | - | none | - | - | 9.1 us observed (stm32mp257f-dk, 2026-12-10) | 25.1 us observed (stm32mp257f-dk, 2026-12-10) |
| libliftoff | skipped:crtc-inactive | - | - | - | - | not measured | not measured |

### Frame 16 `combo-7-layers`

layers=7 alpha0=- class=`not-compared(liftoff-skipped)`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/7 | 0:- 1:- 2:- 3:- 4:- 5:42 6:49 | 0,1,2,3,4 | - | 650.8 us observed (stm32mp257f-dk, 2026-12-10) | 4.958 ms observed (stm32mp257f-dk, 2026-12-10) |
| engine plan (static) | reject:NoPlane{layer:3;reasons:IN_USE} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:3;reasons:IN_USE} | - | none | - | - | 10.3 us observed (stm32mp257f-dk, 2026-12-10) | 22.7 us observed (stm32mp257f-dk, 2026-12-10) |
| libliftoff | skipped:crtc-inactive | - | - | - | - | not measured | not measured |

### Frame 17 `combo-1-layer-partial`

layers=1 alpha0=- class=`not-compared(liftoff-skipped)`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/1 | 0:34 | - | - | 438.5 us observed (stm32mp257f-dk, 2026-12-10) | 535.5 us observed (stm32mp257f-dk, 2026-12-10) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:34 | - | - | 439.1 us observed (stm32mp257f-dk, 2026-12-10) | 470.6 us observed (stm32mp257f-dk, 2026-12-10) |
| libliftoff | skipped:crtc-inactive | - | - | - | - | not measured | not measured |

### Frame 18 `combo-plane-alpha-50`

layers=2 alpha0=- class=`not-compared(liftoff-skipped)`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:34 1:42 | - | - | 449.9 us observed (stm32mp257f-dk, 2026-12-10) | 472.2 us observed (stm32mp257f-dk, 2026-12-10) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:34 1:42 | - | - | 452.3 us observed (stm32mp257f-dk, 2026-12-10) | 473.2 us observed (stm32mp257f-dk, 2026-12-10) |
| libliftoff | skipped:crtc-inactive | - | - | - | - | not measured | not measured |

### Frame 19 `combo-argb-opaque`

layers=2 alpha0=- class=`not-compared(liftoff-skipped)`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/2 | 0:34 1:- | 1 | - | 530.1 us observed (stm32mp257f-dk, 2026-12-10) | 700.6 us observed (stm32mp257f-dk, 2026-12-10) |
| engine plan (static) | reject:NoPlane{layer:1;reasons:BLEND} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:1;reasons:BLEND} | - | none | - | - | 5.0 us observed (stm32mp257f-dk, 2026-12-10) | 5.5 us observed (stm32mp257f-dk, 2026-12-10) |
| libliftoff | skipped:crtc-inactive | - | - | - | - | not measured | not measured |

### Frame 20 `combo-blend-premultiplied`

layers=2 alpha0=- class=`not-compared(liftoff-skipped)`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:34 1:42 | - | - | 454.3 us observed (stm32mp257f-dk, 2026-12-10) | 600.7 us observed (stm32mp257f-dk, 2026-12-10) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:34 1:42 | - | - | 456.7 us observed (stm32mp257f-dk, 2026-12-10) | 520.9 us observed (stm32mp257f-dk, 2026-12-10) |
| libliftoff | skipped:crtc-inactive | - | - | - | - | not measured | not measured |

### Frame 21 `combo-blend-coverage`

layers=2 alpha0=- class=`not-compared(liftoff-skipped)`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/2 | 0:34 1:- | 1 | - | 455.6 us observed (stm32mp257f-dk, 2026-12-10) | 495.3 us observed (stm32mp257f-dk, 2026-12-10) |
| engine plan (static) | reject:NoPlane{layer:1;reasons:BLEND} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:1;reasons:BLEND} | - | none | - | - | 5.0 us observed (stm32mp257f-dk, 2026-12-10) | 6.0 us observed (stm32mp257f-dk, 2026-12-10) |
| libliftoff | skipped:crtc-inactive | - | - | - | - | not measured | not measured |

### Frame 22 `combo-upscale-2x`

layers=2 alpha0=- class=`not-compared(liftoff-skipped)`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:34 1:42 | - | - | 450.1 us observed (stm32mp257f-dk, 2026-12-10) | 475.1 us observed (stm32mp257f-dk, 2026-12-10) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:34 1:42 | - | - | 453.1 us observed (stm32mp257f-dk, 2026-12-10) | 499.5 us observed (stm32mp257f-dk, 2026-12-10) |
| libliftoff | skipped:crtc-inactive | - | - | - | - | not measured | not measured |

### Frame 23 `combo-downscale-2x`

layers=2 alpha0=- class=`not-compared(liftoff-skipped)`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/2 | 0:34 1:- | 1 | - | 456.1 us observed (stm32mp257f-dk, 2026-12-10) | 480.6 us observed (stm32mp257f-dk, 2026-12-10) |
| engine plan (static) | reject:NoPlane{layer:1;reasons:SCALING} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:1;reasons:SCALING} | - | none | - | - | 5.2 us observed (stm32mp257f-dk, 2026-12-10) | 6.8 us observed (stm32mp257f-dk, 2026-12-10) |
| libliftoff | skipped:crtc-inactive | - | - | - | - | not measured | not measured |

### Frame 24 `combo-rotate-90`

layers=2 alpha0=- class=`not-compared(liftoff-skipped)`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/2 | 0:34 1:- | 1 | - | 455.5 us observed (stm32mp257f-dk, 2026-12-10) | 486.8 us observed (stm32mp257f-dk, 2026-12-10) |
| engine plan (static) | reject:NoPlane{layer:1;reasons:TRANSFORM} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:1;reasons:TRANSFORM} | - | none | - | - | 5.3 us observed (stm32mp257f-dk, 2026-12-10) | 6.6 us observed (stm32mp257f-dk, 2026-12-10) |
| libliftoff | skipped:crtc-inactive | - | - | - | - | not measured | not measured |

### Frame 25 `combo-off-screen`

layers=2 alpha0=- class=`not-compared(liftoff-skipped)`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/1 | 0:34 | - | - | 436.9 us observed (stm32mp257f-dk, 2026-12-10) | 467.3 us observed (stm32mp257f-dk, 2026-12-10) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:34 | - | - | 438.1 us observed (stm32mp257f-dk, 2026-12-10) | 473.3 us observed (stm32mp257f-dk, 2026-12-10) |
| libliftoff | skipped:crtc-inactive | - | - | - | - | not measured | not measured |

### Frame 26 `combo-partly-off-screen`

layers=2 alpha0=- class=`not-compared(liftoff-skipped)`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:34 1:42 | - | - | 449.6 us observed (stm32mp257f-dk, 2026-12-10) | 473.1 us observed (stm32mp257f-dk, 2026-12-10) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:34 1:42 | - | - | 451.8 us observed (stm32mp257f-dk, 2026-12-10) | 470.5 us observed (stm32mp257f-dk, 2026-12-10) |
| libliftoff | skipped:crtc-inactive | - | - | - | - | not measured | not measured |

### Frame 27 `combo-nv12`

layers=2 alpha0=- class=`not-compared(liftoff-skipped)`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:34 1:42 | - | - | 449.8 us observed (stm32mp257f-dk, 2026-12-10) | 475.8 us observed (stm32mp257f-dk, 2026-12-10) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:34 1:42 | - | - | 452.6 us observed (stm32mp257f-dk, 2026-12-10) | 476.5 us observed (stm32mp257f-dk, 2026-12-10) |
| libliftoff | skipped:crtc-inactive | - | - | - | - | not measured | not measured |

### Frame 28 `combo-nv12-upscale-2x`

layers=2 alpha0=- class=`not-compared(liftoff-skipped)`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/2 | 0:34 1:- | 1 | EINVAL,EINVAL,EINVAL,EINVAL | 2.267 ms observed (stm32mp257f-dk, 2026-12-10) | 2.331 ms observed (stm32mp257f-dk, 2026-12-10) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | reject:BackendRejected{candidates:2} | - | none | - | EINVAL,EINVAL | 897.3 us observed (stm32mp257f-dk, 2026-12-10) | 921.4 us observed (stm32mp257f-dk, 2026-12-10) |
| libliftoff | skipped:crtc-inactive | - | - | - | - | not measured | not measured |

### Frame 29 `combo-unsupported-format-HWLX`

layers=2 alpha0=- class=`not-compared(liftoff-skipped)` skipped=`buffer-14-not-made`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| libliftoff | skipped:unsupported-format | - | - | - | - | not measured | not measured |

### Frame 30 `zpos-distinct-3`

layers=3 alpha0=- class=`not-compared(liftoff-skipped)`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 3/3 | 0:34 1:42 2:49 | - | - | 462.5 us observed (stm32mp257f-dk, 2026-12-10) | 481.5 us observed (stm32mp257f-dk, 2026-12-10) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:34 1:42 2:49 | - | - | 465.2 us observed (stm32mp257f-dk, 2026-12-10) | 484.9 us observed (stm32mp257f-dk, 2026-12-10) |
| libliftoff | skipped:crtc-inactive | - | - | - | - | not measured | not measured |

### Frame 31 `zpos-inverted-3`

layers=3 alpha0=- class=`not-compared(liftoff-skipped)`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 3/3 | 0:49 1:42 2:34 | - | - | 462.8 us observed (stm32mp257f-dk, 2026-12-10) | 497.8 us observed (stm32mp257f-dk, 2026-12-10) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:49 1:42 2:34 | - | - | 465.7 us observed (stm32mp257f-dk, 2026-12-10) | 506.1 us observed (stm32mp257f-dk, 2026-12-10) |
| libliftoff | skipped:crtc-inactive | - | - | - | - | not measured | not measured |

### Frame 32 `zpos-sparse-3`

layers=3 alpha0=- class=`not-compared(liftoff-skipped)`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 3/3 | 0:34 1:42 2:49 | - | - | 462.8 us observed (stm32mp257f-dk, 2026-12-10) | 486.1 us observed (stm32mp257f-dk, 2026-12-10) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:34 1:42 2:49 | - | - | 465.3 us observed (stm32mp257f-dk, 2026-12-10) | 485.0 us observed (stm32mp257f-dk, 2026-12-10) |
| libliftoff | skipped:crtc-inactive | - | - | - | - | not measured | not measured |

### Frame 33 `zpos-bg-on-top-2`

layers=2 alpha0=- class=`not-compared(liftoff-skipped)`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:42 1:34 | - | - | 448.9 us observed (stm32mp257f-dk, 2026-12-10) | 474.0 us observed (stm32mp257f-dk, 2026-12-10) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:42 1:34 | - | - | 451.2 us observed (stm32mp257f-dk, 2026-12-10) | 469.2 us observed (stm32mp257f-dk, 2026-12-10) |
| libliftoff | skipped:crtc-inactive | - | - | - | - | not measured | not measured |

### Frame 34 `combo-4-layers-beyond-planes`

layers=4 alpha0=- class=`not-compared(liftoff-skipped)`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/4 | 0:- 1:- 2:42 3:49 | 0,1 | - | 488.5 us observed (stm32mp257f-dk, 2026-12-10) | 509.9 us observed (stm32mp257f-dk, 2026-12-10) |
| engine plan (static) | reject:NoPlane{layer:3;reasons:IN_USE} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:3;reasons:IN_USE} | - | none | - | - | 6.6 us observed (stm32mp257f-dk, 2026-12-10) | 11.4 us observed (stm32mp257f-dk, 2026-12-10) |
| libliftoff | skipped:crtc-inactive | - | - | - | - | not measured | not measured |

### Summary

| class | frames |
|---|---|
| not-compared(liftoff-skipped) | 35 |
| total | 35 |

## 10. Draft WP5-04 and WP5-06 row text (drafts only, not applied)

These are drafts for whichever item next edits the WP5 tracking files (`docs/open-issues.md`, `docs/platform-capabilities.md`, `docs/liftoff-board-comparison-*`), which other plans are changing. This page does not change those files.

Draft addition to WP5-04 (append to the board part of the row):

```markdown
STM32MP257F-DK (ST LTDC, `stm`, kernel 6.6.129): one run, observed 2026-12-13 ([`liftoff-board-stm32mp257f-dk-2026-12-13.md`](liftoff-board-stm32mp257f-dk-2026-12-13.md)), `restore: ok`, `run: ok`: 35 frames, all `not-compared(liftoff-skipped)`. libliftoff did not run: with Weston stopped CRTC 41 has no mode and `driver_real` skips an inactive CRTC (34 `skipped:crtc-inactive`, 1 unsupported format). The Rust planners (whose TEST_ONLY checks include the CRTC enable) matched the source predictions on 34 of 34 frames: 3 planes, upscale accepted on overlay 42, NV12 only on 42, NV12 upscale refused by the kernel (EINVAL), opaque-ARGB and coverage layers composed by core for lack of a blend property. Lead L-1 (opaque layers on a plane without a blend property) is not settled; it needs a libliftoff run on a lit CRTC. Portability evidence outside M1-M3; counts toward no milestone
```

Draft addition to WP5-06 (append to the timing part of the row):

```markdown
STM32MP257F-DK (LTDC), observed 2026-12-13 (board clock 2026-12-10), governor schedutil, single boot: `advise` medians 437.0-650.8 µs for 1-7 layers, `Engine::plan+validate` 438.1-506.2 µs for 1-3 layers, static refusals 5.0-10.3 µs; every check included a CRTC enable with ALLOW_MODESET, so these are not comparable with plane-only check times of other boards; libliftoff not measured (no frame ran) ([`liftoff-board-stm32mp257f-dk-2026-12-13.md`](liftoff-board-stm32mp257f-dk-2026-12-13.md) §4). One board, not a benchmark package; no measured advantage is claimed and no milestone is claimed
```
