# Generated sweep frames on the STM32MP257F-DK (ST LTDC), `TEST_ONLY`, modeset and modeset+comp, 2026-12-16 plan item (runs made 2026-12-17)

This page submits the 376 generated sweep frames of `tools/liftoff-crosscheck/topologies/stm32mp257f-dk.xcheck` to the STM32MP257F-DK, through the Rust planners (`liftoff-crosscheck real`) and the C `driver_real` (libliftoff c4226a7), `TEST_ONLY` only.
It is the board item of WP5-04 "the generated frames on a board" for this board. Until now every DK run used only the 35 hand-made frames.
The file name keeps the plan's date (2026-12-16). The runs themselves were made on **2026-12-17 (host UTC, 23:11Z-23:15Z)**; the board clock read 2026-12-14, so the `date:` lines of the result files say 2026-12-14.

**This is portability evidence only. It is outside milestones M1-M3, no M1, M2 or M3 claim is made, and no hardware milestone is claimed.** It makes no timing claim and no picture claim: the screen was not looked at, and every request was `TEST_ONLY`.

Tags: **observed (stm32mp257f-dk, 2026-12-17)** = printed by the tools on this board in this session (the 2026-12-16 plan item); **observed host (2026-12-17)** = produced on the build host; **read from source** = read in the named file or page; **inferred** = reasoning from those.

Baseline: [`liftoff-sweep-baseline-rk-stm-2026-12-16.md`](liftoff-sweep-baseline-rk-stm-2026-12-16.md) (cited as "the baseline").
35-frame pages: [`liftoff-board-stm32mp257f-dk-2026-12-15.md`](liftoff-board-stm32mp257f-dk-2026-12-15.md) (cited as "the 2026-12-15 modeset page") and [`liftoff-board-stm32mp257f-dk-premul-2026-12-15.md`](liftoff-board-stm32mp257f-dk-premul-2026-12-15.md) (cited as "the premul page").

## 0. Result in short

- **Every runner call printed `restore: ok` and `run: ok`** (22 calls: 11 chunks x 2 runs, one sweep-wrapper invocation per run; §3). Weston is `active` again at the end (§3).
- **No `liftoff-timeout` frame** in either run at `--timeout-ns 1000000000` (§5).
- **No kernel refusal of any planner's final request** in either run: libliftoff 0 `reject:*` of 338 asked frames, `advise` 0 refusals of its final request, the engine 0 `BackendRejected` (§6) (observed (stm32mp257f-dk, 2026-12-17)). The only kernel refusals seen in a request were two `EINVAL` answers inside `advise`'s search on `rand.0145`, which then found an accepted request.
- Run A (`--modeset`): `same-split` 114, `liftoff-more-planes` 113, `not-compared` 149. Run B (`--modeset --comp`): `same-split` 206, `advise-more-planes` 12, `liftoff-more-planes` 9, `not-compared` 149 (observed (stm32mp257f-dk, 2026-12-17)). 227 frames are compared in each run (376 - 149). With the composition layer libliftoff keeps a plane for the composed layers as `advise` does, and the 68 `zperm` differences of run A go away.
- Unlike the 35-frame modeset page (libliftoff placed at most 1 layer), libliftoff's request enabled 2 or 3 planes on 260 frames in run A, and the kernel accepted every one of these requests. The blend mask of that page does not apply here: every generated layer is `premul` (§7).
- The kernel accepted libliftoff requests with a flipped or rotated layer on a plane (e.g. `rand.0126` `flip_v` on 34, `rand.0171` `rot180` on 34), while the Rust planners blocked those layers as `Static(TRANSFORM)` (§6, §8).
- Skips: libliftoff skipped 38 frames (23 `unsupported-format`, 12 `addfb-EINVAL`, 3 `dumb-ENOMEM`). The Rust side skipped 149 frames (`buffer-*-not-made`, mostly formats its dumb-buffer list lacks); the 38 libliftoff skips are among these 149 (§4).

## 1. Versions and setup

| Item | Value |
| --- | --- |
| Board | STM32MP257F-DK, OpenSTLinux Starter Package (st-image-weston) on the microSD, as leased (observed (stm32mp257f-dk, 2026-12-17)) |
| Kernel | `6.6.129` (`uname -r`), the kernel of the 35-frame pages (observed (stm32mp257f-dk, 2026-12-17)) |
| DRM device | `/dev/dri/card0`, driver `stm` 1.0.0 (`driver.err`), the device node of the 2026-12-15 pages (observed (stm32mp257f-dk, 2026-12-17)) |
| Display | `card0-HDMI-A-1` connected, first mode `1920x1080`; `disabled` while Weston was stopped, `enabled` after the restore (sysfs; observed (stm32mp257f-dk, 2026-12-17)) |
| Repository commit | `93955465` (both binaries and the frames were made from it) (observed host, 2026-12-17) |
| `driver_real` | `bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh`, cross mode, static aarch64: libliftoff `c4226a79b7a5` (c4226a7), libdrm `libdrm-2.4.123` (`25dec5b9`), clang 18.1.3, GNU ld 2.44, Debian arm64 sysroot (`driver-versions.txt`) (observed host, 2026-12-17) |
| `liftoff-crosscheck` | `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml`, `aarch64-unknown-linux-musl`, release, static (observed host, 2026-12-17) |
| Binary hashes | `binaries.sha256.txt`: `driver_real` `8ca58778130b...`, `liftoff-crosscheck` `dd8d25f6a94e...` (observed host, 2026-12-17) |
| Runner | `scripts/liftoff-board-sweep.sh` over `scripts/liftoff-board-run.sh`, one runner call per chunk per run, `--device /dev/dri/card0 --iterations 1 --display-unit weston --timeout-ns 1000000000`; `header.txt` of every chunk reads `timeout_ns=1000000000` (observed host, 2026-12-17) |
| Blend enum in the driver | `pixel blend mode values kernel defaults: opaque=2 premul=0 coverage=1` in every `driver.err`: no LTDC plane has the property (observed (stm32mp257f-dk, 2026-12-17)) |
| `real` header | `profile=Generic`, `scaling=34=up:0xffffffff/down:0x10000,42=up:0xffffffff/down:0x10000,49=none`, `device-outputs: 41`, `device-planes: 34,42,49` (observed (stm32mp257f-dk, 2026-12-17)) |
| Board clock | 2026-12-14 10:52Z when the host read 2026-12-17 23:11Z (observed (stm32mp257f-dk, 2026-12-17)) |
| Board reset, console | **not used**; the board answered over ssh all session |

## 2. Frames, opt-ins and what was not applied

**Generation** (observed host, 2026-12-17): from `tools/liftoff-crosscheck/`, with the fake driver of `build-liftoff.sh` (libliftoff c4226a7), exactly the command of the baseline §1:

```
cargo run --release -- sweep topologies/stm32mp257f-dk.xcheck --driver <fake driver> --out <tmp>/stm32mp257f-dk --frame-budget-ms 1000
```

Header: `GEN_VERSION=1 seed=0x5eed11f70ffc4226 samples=200 edge=off`. 11 chunk files, 376 frames. **All 11 sha256 values equal the baseline §4** (`frames.sha256.txt`; each value was looked up in the baseline page, none missing). The run therefore uses the frames of the baseline. The sweep report of this regeneration is `fake-sweep-report.txt` (paths replaced by `<tmp>` and `<fake driver>`); its class tables equal the baseline §5.

**Output:** every frame has `output=41`, and `real`'s header lists `device-outputs: 41`, so 41 is a CRTC of the device; no `--crtc` copy was needed (observed (stm32mp257f-dk, 2026-12-17)).

**Opt-ins** (as on the 2026-12-15 pages): Weston is stopped for DRM master and the connector goes `disabled` (§3), so CRTC 41 has no mode, and every run uses `liftoff-modeset on`.
- **Run A**: each chunk copied with `scripts/liftoff-frame-variant.sh --modeset` (adds `liftoff-modeset on`).
- **Run B**: each chunk copied with `scripts/liftoff-frame-variant.sh --modeset --comp` (adds `liftoff-composition-layer on` and `liftoff-modeset on`).
The copies differ from the generated chunk only by these lines and one comment line; their sha256 values are in `variant-frames.sha256.txt`. No generated or variant frame file is in the repository.

**`--blend premul` was not applied.** It rewrites the blend of every layer, and blend is a dimension the generator varies on purpose (`notes/frame-generator.md`, D9). On this topology it would change nothing anyway, because every plane lists only `blend=premul` and the generator then writes `premul` on every layer (§7).

## 3. Session, verdict lines and restore

**Display as found** (observed (stm32mp257f-dk, 2026-12-17), `conditions-before.txt`): `display-manager`, `weston-graphical-session`, `seatd-weston` `active`; `weston` `inactive` (no such unit is running on this image); `card0-HDMI-A-1 connected enabled 1920x1080`; 3 weston processes; no `liftoff-board.*` or `guard.*` directory.

**Stop** (`display-stop.txt`): `scripts/display-guard.sh` in its own `mktemp -d` directory on the board, `detect` then `stop`:

```
DISPLAY-GUARD stopped display-manager.service
DISPLAY-GUARD stopped weston-graphical-session.service
DISPLAY-GUARD stopped seatd-weston.service
stop exit 0
```

Then all three units `inactive`, 0 weston processes, connector `connected`, `disabled`.
`--display-unit weston` was passed to every runner call as the item asked. The unit was inactive, so each call printed `UNIT weston.service: inactive before the run` and stopped and started nothing; the display-guard stop and restore around both runs did the Weston handling, as on the 2026-12-15 pages.

**Runner calls.** Each run was one `liftoff-board-sweep.sh` invocation over its 11 chunks: run A (`runA-script-stdout.txt`, 23:11Z-23:13Z host UTC) and run B (`runB-script-stdout.txt`, 23:13Z-23:14Z). Both exited 0. Their stderr held only a host-side `bash: warning: setlocale` line about the build host's locale; the runner's output carries the same host line once per chunk (11 per file), and these lines were removed from the committed stdout files. Nothing else was edited apart from `scripts/redact-board-log.sh`, which changed nothing.

Each of the 22 runner calls printed (observed (stm32mp257f-dk, 2026-12-17)), for example the first:

```
SESSION start=2026-12-17 23:11Z (host UTC) kernel=6.6.129 device=/dev/dri/card0 iterations=1
DISPLAY-ACTIVE-UNITS: 
UNIT weston.service: inactive before the run
mode card0-HDMI-A-1 1920x1080;
STEP driver_real exit=0
liftoff-crosscheck real: 15 frames, 1 iterations, driver stm, result in result.txt
classes: liftoff-more-planes=2 same-split=13
STEP liftoff-crosscheck exit=0
CLEANUP: board work directory removed
restore: ok
run: ok
```

The `restore:` lines of the runner, one per call (observed (stm32mp257f-dk, 2026-12-17)):

| chunk | run A | run B |
| --- | --- | --- |
| `alpha0.00` | `restore: ok` `run: ok` | `restore: ok` `run: ok` |
| `fill.00` | `restore: ok` `run: ok` | `restore: ok` `run: ok` |
| `fmt.00` | `restore: ok` `run: ok` | `restore: ok` `run: ok` |
| `rand.00` | `restore: ok` `run: ok` | `restore: ok` `run: ok` |
| `rand.01` | `restore: ok` `run: ok` | `restore: ok` `run: ok` |
| `rand.02` | `restore: ok` `run: ok` | `restore: ok` `run: ok` |
| `rand.03` | `restore: ok` `run: ok` | `restore: ok` `run: ok` |
| `rand.04` | `restore: ok` `run: ok` | `restore: ok` `run: ok` |
| `scale.00` | `restore: ok` `run: ok` | `restore: ok` `run: ok` |
| `tie.00` | `restore: ok` `run: ok` | `restore: ok` `run: ok` |
| `zperm.00` | `restore: ok` `run: ok` | `restore: ok` `run: ok` |

Both wrapper invocations ended with their own `== verdicts` block (11 `chunk ...: restore: ok run: ok exit: 0` lines) and the closing lines `restore: ok` and `run: ok`. `grep -c '^restore: ok'` gives 12 in each stdout file (11 runner calls + the wrapper's closing line), `grep -c '^restore: FAILED'` gives 0.

**Restore** (`display-restore.txt`, observed (stm32mp257f-dk, 2026-12-17)):

```
DISPLAY-GUARD restored seatd-weston.service active
DISPLAY-GUARD restored weston-graphical-session.service active
DISPLAY-GUARD restored display-manager.service active
restore exit 0
systemctl is-active display-manager: active
systemctl is-active weston-graphical-session: active
systemctl is-active seatd-weston: active
weston procs 3
```

Read again about half a minute later on 2026-12-17 (`conditions-after.txt`): the three units `active`, `card0-HDMI-A-1 connected enabled 1920x1080`, 3 weston processes, the same `dmesg` line count as before (1260); `display-restore.txt` shows no `guard.*` or `liftoff-board.*` directory left. The board was not rebooted, no module was loaded, nothing was installed, and no DRM, seat or boot configuration was changed. Weston is back.

## 4. Class counts per run and family (observed (stm32mp257f-dk, 2026-12-17))

Class = `real`'s comparison of `advise` against libliftoff. `liftoff-timeout` frames would be taken out of these counts (§5); there were none. Full tables: `summary-runA.txt`, `summary-runB.txt`.

**Run A, `--modeset`:**

| family | `same-split` | `liftoff-more-planes` | `advise-more-planes` | `not-compared(advise-skipped)` | `not-compared(liftoff-skipped)` | total |
| --- | --- | --- | --- | --- | --- | --- |
| alpha0 | 13 | 2 | 0 | 0 | 0 | 15 |
| fill | 3 | 2 | 0 | 0 | 0 | 5 |
| fmt | 14 | 0 | 0 | 30 | 4 | 48 |
| rand | 50 | 37 | 0 | 81 | 32 | 200 |
| scale | 10 | 0 | 0 | 0 | 2 | 12 |
| tie | 8 | 4 | 0 | 0 | 0 | 12 |
| zperm | 16 | 68 | 0 | 0 | 0 | 84 |
| all | 114 | 113 | 0 | 111 | 38 | 376 |

**Run B, `--modeset --comp`:**

| family | `same-split` | `liftoff-more-planes` | `advise-more-planes` | `not-compared(advise-skipped)` | `not-compared(liftoff-skipped)` | total |
| --- | --- | --- | --- | --- | --- | --- |
| alpha0 | 15 | 0 | 0 | 0 | 0 | 15 |
| fill | 5 | 0 | 0 | 0 | 0 | 5 |
| fmt | 14 | 0 | 0 | 30 | 4 | 48 |
| rand | 68 | 9 | 10 | 81 | 32 | 200 |
| scale | 8 | 0 | 2 | 0 | 2 | 12 |
| tie | 12 | 0 | 0 | 0 | 0 | 12 |
| zperm | 84 | 0 | 0 | 0 | 0 | 84 |
| all | 206 | 9 | 12 | 111 | 38 | 376 |

Compared and not compared, per run: 227 compared (run A: 114 + 113; run B: 206 + 9 + 12) and 149 not compared (111 where only `real` could not make the buffers, 38 where `driver_real` also skipped the frame). 227 + 149 = 376.

**libliftoff verdicts** (both runs the same): `accept` 338; `skipped:unsupported-format` 23 (`fmt` 4, `rand` 19); `skipped:addfb-EINVAL` 12 (`rand`); `skipped:dumb-ENOMEM` 3 (`rand` 1, `scale` 2); `reject:*` 0; `skipped:crtc-inactive` 0.
libliftoff placement, run A / run B (`liftoff_placed` counts alpha-0 layers in its denominator): every layer placed 144 / 144, part 187 / 176, none 7 / 18. The libliftoff request enabled 0, 1, 2, 3 planes (placed layers plus the composition plane) on 7, 71, 69, 191 frames in run A and 4, 66, 75, 193 in run B. In run B the composition layer is on plane 34 on 181 frames (`comp=34` in `liftoff.out`) and unused on 195.

**Rust planners** (the same counts in both runs): `real` ran 227 frames and skipped 149 (`buffer-<n>-not-made`). `advise` accepted all 227 (every non-alpha-0 layer placed on 95, some on 125, none on 7). The static plan and the engine accepted 95 and refused 132, every refusal `NoPlane` from the planner itself (`IN_USE` when there are more layers than planes, `SCALING` or `TRANSFORM` on single layers), none from the kernel. `compare-runA-vs-runB/` shows frame by frame what the composition layer changed.

**Skips against the baseline §7.** The baseline predicted 23 `unsupported-format` skips for `driver_real` (`fmt` 4, `rand` 19): observed the same 23. Not predicted: 12 `addfb-EINVAL` and 3 `dumb-ENOMEM` skips. These are the kernel refusing to create the buffer (a dumb buffer too large, or `AddFB2` refusing the buffer), not a refusal of a plane request (inferred from the verdict names and `PROTOCOL-real.md`). The Rust side's skip reasons (end of `summary-runA.txt`, from the `# note:` lines of `result.txt`): unsupported dumb buffer format on 137 frames (`fmt` 34, `rand` 103), `EINVAL` on 9, `ENOMEM` on 3. `real` makes dumb buffers in fewer formats than `driver_real` (read from source: the `real` section of `tools/liftoff-crosscheck/README.md` lists XR24, AR24, XB24, AB24, RG16 and four YUV formats), which is why 111 frames are `not-compared(advise-skipped)` while libliftoff answered them.

## 5. `liftoff-timeout` count (observed (stm32mp257f-dk, 2026-12-17))

Rule of the baseline §6: a frame is `liftoff-timeout` when its `liftoff_apply_ns` is at least the `--timeout-ns` used (1000000000, `timeout_ns=1000000000` in every `header.txt`).

| run | `liftoff-timeout` frames | per family |
| --- | --- | --- |
| A | **0** | 0 in every family |
| B | **0** | 0 in every family |

No frame was taken out of the class tables of §4 for this reason. No apply time is reported as a figure here (no timing claim); the check is only that none reached the 1 s bound on 2026-12-17.

## 6. Kernel refusals of every planner's final request (observed (stm32mp257f-dk, 2026-12-17))

| planner | final request | run A refusals | run B refusals |
| --- | --- | --- | --- |
| libliftoff (`driver_real`, last `TEST_ONLY` after `liftoff_output_apply`) | 338 asked | **0** (`reject:*` 0) | **0** |
| `advise` (its accepted request) | 227 asked | **0** (`advise=reject` 0) | **0** |
| engine (`Engine::validate`) | 95 sent to the kernel (132 refused earlier by the planner, `NoPlane`) | **0** (`BackendRejected` 0, `engine_refusals` all `-`) | **0** |

Kernel refusals **inside** a search: `advise_refusals=EINVAL,EINVAL` on `rand.0145` only (both runs), a 4-layer frame with a 4x upscaled layer and a 1/2 downscaled layer. `advise` then composed layers 0, 2 and 3 and placed layer 1 on 42, and that request was accepted. libliftoff's intermediate `TEST_ONLY` answers are not printed by `driver_real` (read from source: `PROTOCOL-real.md` prints only the final verdict), so its inside refusals are not counted; §8 infers some of them from placements.

The 35-frame pages saw one kernel refusal, `combo-nv12-upscale-2x` (frame 28), with 4 `EINVAL` for `advise` and 2 for the engine (read from the 2026-12-15 modeset page). No such refusal came up in the generated runs. The generated chunks hold 8 NV12 buffer lines (observed host, 2026-12-17, counted with `grep`). Whether one of them forms the same shape (an NV12 layer upscaled 2x and offered to a plane) was not checked.

## 7. The blend mask of the LTDC planes and the generated frames

From the premul page and the 2026-12-15 modeset page (read from those pages): no LTDC plane has a `pixel blend mode` property. libliftoff only treats a missing property as satisfied when the layer asks for the property's default. `driver_real` encodes `premul` as 0, the default. So libliftoff placed no `opaque` or `coverage` layer, and with the committed 35-frame file (85 `opaque`, 1 `coverage`, 5 `premul` layers) it placed at most 1 layer per frame. The premul page lifted that mask by rewriting every layer to `premul`.

The generated frames are not masked. `src/sweep.rs` (read from source) takes the blend modes from the planes' `blend=` lists, and the base blend is `premul` when every plane lists it. Planes 34, 42 and 49 of `topologies/stm32mp257f-dk.xcheck` list only `blend=premul`. Every one of the 1206 `layer` lines of the 11 chunks is `blend=premul` (the chunks hold 1239 `blend=` fields in all: 1206 on `layer` lines and 33 on the 3 `plane` lines of each chunk, all `premul`; observed host, 2026-12-17, counted with `grep`). So for this topology the sweep's blend dimension has one value, `premul`. libliftoff's request enabled 2 or 3 planes on 260 frames of run A, against at most 1 placed layer on the 2026-12-15 modeset page (observed (stm32mp257f-dk, 2026-12-17)). `--blend premul` would have been a no-op, and it was not applied (§2).

## 8. Comparison with the baseline's fake predictions

The baseline classes `core` against libliftoff, both on the fake model (no kernel). The board classes `advise` against libliftoff on the device. The class names are therefore not the same. The comparison below matches the two sides separately (inferred method; the fake run prints per-frame classes only for its findings, 30 lines covering 25 frames, so the rest is per family).

**libliftoff side**: the fake run's libliftoff accept means every layer placed. Fake accept count = structural `both-accept` + `liftoff-only` (baseline §5, read from source). On the board this is set against run A "every non-alpha-0 layer placed" (observed (stm32mp257f-dk, 2026-12-17), from `liftoff_placed` and the `alpha0=` list):

| family | fake: liftoff places all (baseline §5) | board run A: libliftoff places all | board: libliftoff skipped | difference |
| --- | --- | --- | --- | --- |
| alpha0 | 13 | 13 | 0 | none |
| fill | 3 | 3 | 0 | none |
| fmt | 48 | 44 | 4 | the 4 skipped |
| rand | 80 | 67 | 32 | skips; see the findings below |
| scale | 12 | 6 | 2 | 2 skipped, 4 scaled layers not placed |
| tie | 8 | 8 | 0 | none |
| zperm | 16 | 16 | 0 | none |
| all | 180 | 157 | 38 | |

**Planner side**: fake `core` accept (full model: both-accept + core-only) against the board's static plan and engine (`plan=`, `engine=`): `alpha0` 13/13, `fill` 3/3, `tie` 8/8, `zperm` 16/16 equal. `scale` fake 6 accept, 6 reject; board 6 accept, 4 reject, 2 skipped. `fmt` fake 48 accept; board 14 accept, 34 skipped. `rand` fake 71 accept of 200; board 35 accept, 52 reject, 113 skipped. These cannot be matched one to one here.

**The 25 finding frames of the fake run** (`fake-sweep-report.txt`: 20 structural `liftoff-only`, and 5 `core-only` printed once per model; board columns from run A, observed (stm32mp257f-dk, 2026-12-17)):

| fake finding | frames | board run A |
| --- | --- | --- |
| `liftoff-only`, `scale` (fake libliftoff places a scaled layer; core refuses `SCALING`) | `scale.0002`, `0003`, `0004`, `0008`, `0009`, `0010` | `0002`, `0003`: libliftoff `accept 0/1`. `0008`, `0009`: `accept 1/2`, the scaled layer composed. `0004`, `0010`: `skipped:dumb-ENOMEM`. The kernel did not take the scaled layers that the fake model placed (inferred: libliftoff tried and fell back, as its final request lacks them) |
| `liftoff-only`, `rand` with `SCALING` or `TRANSFORM` | `rand.0052`, `0055`, `0076`, `0089`, `0109`, `0116`, `0118`, `0123`, `0154`, `0158`, `0181`, `0183`, `0198`, `0199` | the same full placement on `0055` (3/3), `0116` (3/3), `0123` (1/1). Fewer layers placed on `0076`, `0118`, `0154`, `0183`, `0199` (1/2) and `0158` (0/1). `0052`, `0089`, `0109`, `0181`: `skipped:addfb-EINVAL`. `0198`: 1/3 |
| `core-only` (fake core places all; fake libliftoff partial) | `rand.0012`, `0014`, `0026`, `0062`, `0191` | libliftoff partial as on the fake run (1/3, 1/2, 1/3, 1/2, 1/3). `real` skipped `0012`, `0026`, `0191` (buffer not made); on `0014` and `0062` the board's planner refused `TRANSFORM`, which the fake core accepted (`real` takes the device's capabilities; read from source, README `real`) |

Reading (inferred): where both sides could run a frame, the kernel accepted every final request, and the differences from the fake model are of two kinds. (1) Scaled layers that the fake libliftoff placed but the real libliftoff did not. (2) Buffers the board could not make. The fake model has no buffer creation and no kernel scaling rule, so neither is a defect of the model.

**Transforms on the board.** In both runs, `rand.0126` (one full-screen `flip_v` layer, on 34), `rand.0171` (a `rot180` layer, about 2x upscaled, on 34) and `rand.0179` (a `flip_h` layer, on 42) were placed by libliftoff with the flipped or rotated layer on a plane, and the kernel accepted the final `TEST_ONLY`. `advise` composed the same layers as `Static(TRANSFORM)` (observed (stm32mp257f-dk, 2026-12-17), `runA/*/result.txt`, `runB/*/result.txt`, `liftoff.out`). Why the Rust side sees no transform support where the kernel accepts it was not looked at. It is a lead for a later item, not a result.

## 9. Comparison with the 35-frame runs of 2026-12-15

| | 35-frame `modeset` (2026-12-15) | 35-frame `modeset+comp` (2026-12-15) | generated run A (`--modeset`) | generated run B (`--modeset --comp`) |
| --- | --- | --- | --- | --- |
| frames | 35 | 35 | 376 | 376 |
| libliftoff `accept` | 34 | 34 | 338 | 338 |
| libliftoff `reject:*` | 0 | 0 | 0 | 0 |
| libliftoff skipped | 1 (`unsupported-format`) | 1 | 38 (23 format, 12 `addfb-EINVAL`, 3 `dumb-ENOMEM`) | 38 |
| `skipped:crtc-inactive` | 0 | 0 | 0 | 0 |
| most layers placed by libliftoff | 1 | 1 (+ comp on 34) | 3 | 3 |
| frames with 2+ planes enabled by libliftoff | 0 | 2 (layer + comp) | 260 | 268 |
| `same-split` | 0 | 0 | 114 | 206 |
| `advise-more-planes` | 34 | 34 | 0 | 12 |
| `liftoff-more-planes` | 0 | 0 | 113 | 9 |
| `not-compared` | 1 | 1 | 149 | 149 |
| compared | 34 | 34 | 227 | 227 |
| kernel refusals, final requests (all planners) | 0 | 0 | 0 | 0 |
| kernel refusals inside `advise` | 4 `EINVAL` (frame 28) | 4 | 2 `EINVAL` (`rand.0145`) | 2 |
| engine kernel refusals | 2 `EINVAL` (frame 28) | 2 | 0 | 0 |
| composition plane | - | 34 | - | 34 (181 frames) |

Sources: the 2026-12-15 modeset page §4 and the premul page §4 (read from those pages), and §4-§6 here (observed (stm32mp257f-dk, 2026-12-17)).

What changed (inferred from the table and §7):
- The 2026-12-15 `advise-more-planes=34` came from the blend mask. The generated frames are all `premul`, so libliftoff and `advise` place comparable numbers of layers.
- Run A's `liftoff-more-planes` (113, of them `zperm` 68) appears when a frame has more layers than planes. `advise` keeps a plane for its composition target, while libliftoff without a composition layer puts layers on all 3 planes and leaves the rest unplaced. Run B gives libliftoff a composition layer, and those frames become `same-split`. The same shift is on the premul page (`premul` 6 `liftoff-more-planes`, `premul+comp` 1).
- The remaining 21 run B differences are `rand` and `scale` frames (observed (stm32mp257f-dk, 2026-12-17), `runB/*/result.txt`):
  - In all 9 `liftoff-more-planes` frames, `advise` has a `Static(TRANSFORM)` blocker, and libliftoff placed a flipped or rotated layer, which the kernel accepted (§8).
  - In the 12 `advise-more-planes` frames, libliftoff placed one layer fewer than `advise`. On `scale.0008`, `scale.0009`, `rand.0118` and `rand.0188` it placed none: the composition layer took plane 34, and the scaled layer was not placed. Not analysed further per frame.
- As on the premul page, libliftoff's multi-plane requests on LTDC were all accepted (premul page: 20 two-plane and 9 three-plane requests; here 69 two-plane and 191 three-plane requests in run A).

## 10. Raw files

[`liftoff-board-sweep-stm32mp257f-dk-2026-12-16/`](liftoff-board-sweep-stm32mp257f-dk-2026-12-16/):
- `runA/<chunk>/`, `runB/<chunk>/`: the runner's fetched files per chunk, `result.txt`, `liftoff.out`, `driver.err`, `crosscheck.err`, `header.txt`, `summary.txt`. They went through the runner's own scrub and `scripts/redact-board-log.sh`;
- `runA-script-stdout.txt`, `runB-script-stdout.txt`: everything the sweep wrapper and the runner printed on stdout, without the host `setlocale` warning lines (§3);
- `summary-runA.txt`, `summary-runB.txt`: per-family tables of classes, libliftoff verdicts and placement, planes enabled, composition plane, `advise`, plan and engine verdicts, timeout count, refusals and the Rust skip reasons, made from the `result.txt` and `liftoff.out` files with a scratch script (not committed);
- `compare-runA-vs-runB/<chunk>.md`: `scripts/liftoff-real-compare.py` output per chunk;
- `fake-sweep-report.txt`: the `sweep` report of the regeneration;
- `frames.sha256.txt` (the 11 generated chunks, equal to the baseline §4), `variant-frames.sha256.txt` (the 22 opt-in copies), `binaries.sha256.txt`, `driver-versions.txt`;
- `conditions-before.txt`, `conditions-after.txt`, `display-stop.txt`, `display-restore.txt`.

No generated or variant frame file is committed. The `stm32mp257f-dk` in file names is the topology name.

## 11. Limits

- One board, one kernel (`6.6.129`), one boot, `--iterations 1`. `TEST_ONLY` only. No picture, no timing claim. This is portability evidence only, outside the milestones: no M1, M2 or M3 claim, and no hardware milestone is claimed.
- `edge=off`: no off-screen layer is generated, so frames 25 and 26 of the 35-frame set have no counterpart (baseline §7).
- libliftoff's intermediate `TEST_ONLY` refusals are not visible in `driver_real`'s output. §8's statements about scaled layers that libliftoff "did not take" are inferred from its final placement.
- 149 frames are not compared: on 111 only `real` could not make the buffers, on 38 `driver_real` also skipped the frame. The class counts cover the 227 compared frames (114 + 113 in run A).
- The page's file name carries the plan date 2026-12-16; the runs are of 2026-12-17 (host UTC).

## 12. Checks run on this page

- `scripts/liftoff-report-lint.sh` over this page: exit 0.
- `scripts/check-no-farm-ids.sh`: exit 0. `scripts/check-no-board-secrets.sh 93955465`: exit 0.
- No address, host name, serial path or credential is in these files. Object ids such as `CRTC 41`, `connector 32` and plane ids are kernel ids.
