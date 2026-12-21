# Generated sweep frames on the STM32MP257F-DK (ST LTDC), `TEST_ONLY`, modeset and modeset+comp, 2026-12-16 plan item (runs made 2026-12-17)

> Note, 2026-12-21: the raw logs, captures and pictures, and the superseded or internal pages, that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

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

`liftoff-board-sweep-stm32mp257f-dk-2026-12-16/`:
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

---

## Part II. Second bounded run of the same plan item (modeset+comp, `--timeout-ns` 50 ms, per-chunk wall-clock limits, run 2026-12-18)

A second, independent run of this plan item on the same board (item board-stm32mp257f-dk-b, made after an earlier attempt hung) was made on 2026-12-18 and is kept here next to Part I so that both results stand. Its raw files are in the same sibling directory (`modeset-comp/`, `board-state.txt`, `chunk-run.sh.txt`, `analyse.py.txt`, `sha256-*.txt`, `vs-fake-*.md`; `binaries.sha256.txt` is shared, its content is the same for both runs). Section numbers (§) inside Part II refer to the sections of Part II.

**Generated sweep frames on a real kernel: STM32MP257F-DK (ST LTDC), TEST_ONLY, `liftoff-modeset on` + `liftoff-composition-layer on`, bounded run, 2026-12-16 plan item (run 2026-12-18 UTC)**

This run submits the 376 generated sweep frames of `tools/liftoff-crosscheck/topologies/stm32mp257f-dk.xcheck` to the STM32MP257F-DK, `TEST_ONLY` only, through libliftoff's own allocation (`driver_real`, libliftoff `c4226a7`) and the two Rust planners of `liftoff-crosscheck real` (`composition_core::advise`; `planner::plan` + `Engine::validate`).
Together with Part I it closes, for this board, the WP5-04 item "the generated frames on a board" (`docs/open-issues.md`; `liftoff-board-comparison-2026-12-03.md` §3): every earlier run on this board used the 35 hand-made frames ([`liftoff-board-stm32mp257f-dk-2026-12-15.md`](liftoff-board-stm32mp257f-dk-2026-12-15.md), [`liftoff-board-stm32mp257f-dk-premul-2026-12-15.md`](liftoff-board-stm32mp257f-dk-premul-2026-12-15.md)).
It replaces an earlier attempt of this plan item on this board that was cancelled after hanging for more than 8 hours; nothing of that attempt was kept (read from the plan, not observed here).

**It is portability evidence outside milestones M1-M3. No milestone and no hardware milestone is claimed, and there is no timing claim.** Only `TEST_ONLY` commits were sent (with `DRM_MODE_ATOMIC_ALLOW_MODESET` from `liftoff-modeset on`); nothing was committed to the display by the two programs. No picture was captured or looked at.

The page file name carries the plan date 2026-12-16; this run took place on 2026-12-18 (host UTC, `header.txt`), so board observations are tagged **observed (stm32mp257f-dk, 2026-12-18)**. The board clock read 2026-12-15, so the `date` line of every `result.txt` of this run says 2026-12-15 (it runs behind, as on the 2026-12-15 pages). Other tags: **read from source** (read in the file named), **inferred** (own conclusion, not run), **observed host (2026-12-18)** (a host step of this run).

**Result in short** (observed (stm32mp257f-dk, 2026-12-18)): all 11 chunks ran to the end, `restore: ok` and `run: ok`; no chunk hit the wall-clock limit, no frame hit the 50 ms libliftoff timeout (largest `liftoff_apply_ns` 30.93 ms, rand.0018), no chunk was left unrun. The kernel refused **no** final request of any planner: libliftoff 0 of 338, `advise` 0 of 227 (`advise=reject` 0), `Engine::validate` 0 of 95. The only kernel refusals in this run came **inside** `advise`'s search: two `EINVAL` answers on rand.0145 (a 4x-upscaled NV12 layer), after which `advise` found a request the kernel accepted (`advise=accept`), as Part I §6 also reports. Classes: `same-split` 206, `advise-more-planes` 12, `liftoff-more-planes` 9, `not-compared` 149 (buffer allocation gaps of either program), `liftoff-timeout` 0.

Raw files are in `liftoff-board-sweep-stm32mp257f-dk-2026-12-16/`:
- `modeset-comp/`: one directory per chunk file with the runner's fetched files (`result.txt`, `liftoff.out`, `driver.err`, `crosscheck.err`, `header.txt`, `summary.txt`); `sweep-stdout.txt` and `sweep-stderr.txt` (everything `scripts/liftoff-board-sweep.sh` and the per-chunk wrapper printed; stderr is empty); `analysis.txt` (the counts of §4, from `analyse.py.txt`); `real-table-summary.md` (`scripts/liftoff-real-table.py --summary`);
- `vs-fake-full.md` and `vs-fake-structural.md`: `scripts/liftoff-sweep-vs-fake.py` for both fake-model settings (§5);
- `sha256-generated.txt` (the 11 generated chunk files, equal to the host baseline) and `sha256-modeset-comp.txt` (the 11 opt-in copies that were submitted); the frame files themselves are not committed;
- `binaries.sha256.txt`; `board-state.txt` (step 0 and step 4 restore checks);
- `chunk-run.sh.txt` (the per-chunk wall-clock wrapper given to the batch runner as `LIFTOFF_BOARD_RUN`, task scratch, not a repository script; its one host path is replaced) and `analyse.py.txt` (the host count script).

The runner's fetched files went through its own `scripts/redact-board-log.sh` pass; `scripts/check-no-board-secrets.sh` and `scripts/check-no-farm-ids.sh` were run over the page and the raw directory (§9).

### 1. Versions and setup (observed (stm32mp257f-dk, 2026-12-18) unless tagged)

| Item | Value |
| --- | --- |
| Board | STM32MP257F-DK, OpenSTLinux Starter Package (st-image-weston) on the microSD, as leased; the board of the 2026-12-15 pages |
| Kernel | `6.6.129` (`header.txt`), the kernel of the 2026-12-15 pages |
| DRM device | `/dev/dri/card0`, `stm` 1.0.0 (`driver.err`) |
| Blend enum from the device | `opaque=2 premul=0 coverage=1` kernel defaults (`driver.err`): no plane has the `pixel blend mode` property, as on 2026-12-15 |
| Output | `card0-HDMI-A-1` connected, first mode `1920x1080`, CRTC 41; with Weston stopped the CRTC has no mode, so `liftoff-modeset on` was used (as on 2026-12-15) and `driver.err` prints `TEST_ONLY modeset of CRTC 41 to connector 32 mode 1920x1080` per asked frame |
| `real` header | `profile=Generic scaling=34=up:0xffffffff/down:0x10000,42=up:0xffffffff/down:0x10000,49=none`; `device-outputs: 41`; `device-planes: 34,42,49` (as on 2026-12-15) |
| libliftoff | pin `c4226a7` (`c4226a79b7a52f59bb51789b1eda112658609125`) |
| Driver build | `bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh`, cross mode, static aarch64: Ubuntu clang 18.1.3, GNU ld from the bootstrapped `binutils-aarch64-linux-gnu 2.44-3`, Debian arm64 sysroot `libc6-dev 2.41-12+deb13u5`, `linux-libc-dev 6.12.117-1`, libdrm `libdrm-2.4.123` (`25dec5b9`) compiled in (the build's `versions` file, observed host (2026-12-18)) |
| Harness build | `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml`: `aarch64-unknown-linux-musl`, release, statically linked (`file`, observed host (2026-12-18)) |
| Binary hashes | `driver_real` `8ca58778130b...`, `liftoff-crosscheck` `dd8d25f6a94e...` (full values in `binaries.sha256.txt`) |
| Repository commit | `b134a0029047` (binaries and frames made from it) |
| Runner | `scripts/liftoff-board-sweep.sh` with `LIFTOFF_BOARD_RUN=chunk-run.sh` (one `scripts/liftoff-board-run.sh` call per chunk file inside the wall-clock wrapper of §3), root login so no `BOARD_SUDO`, `--device /dev/dri/card0`, `--iterations 1`, `--display-unit weston-graphical-session`, `--timeout-ns 50000000` |
| `header.txt` | `ITERATIONS 1`, `timeout_ns=50000000` in all 11 chunk runs |
| Board reset | **not used**; the board answered over ssh the whole session |

**Why `--timeout-ns 50000000` (50 ms).** The plan item asks for about 50 ms unless the latest page of this board suggests otherwise. The largest libliftoff `apply_ns` on the 2026-12-15 modeset page was 1.28 ms (`modeset/liftoff.out` of that page, observed (stm32mp257f-dk, 2026-12-15)), and LTDC has only 3 planes, so 50 ms leaves a wide margin (inferred). It is about 20 times shorter than the 1 s used on the Pi 4 sweep page.

**Why `--display-unit weston-graphical-session`.** The 2026-12-15 pages stopped `display-manager`, `weston-graphical-session` and `seatd-weston` with `scripts/display-guard.sh` and passed `--display-unit display-manager`. On this board `display-manager.service` is a systemd alias of `weston-graphical-session.service` (`systemctl show -p Id,Names display-manager`: `Id=weston-graphical-session.service`, observed (stm32mp257f-dk, 2026-12-18)). This run let the runner stop and restart only that unit per chunk; `seatd-weston` stayed up. Stopping Weston was enough for `driver_real` to become DRM master: every chunk printed `STEP driver_real exit=0`.

**Opt-ins.** The latest pages of this board (2026-12-15, `modeset+comp` and `premul+comp`) used `liftoff-modeset on` and `liftoff-composition-layer on`. Both were inserted into a copy of each chunk with `scripts/liftoff-frame-variant.sh --comp --modeset` (one comment line, then the two directives right after `origin` and before the first `frame`, each once; the frames and topology are unchanged). Only one run was made (no plain pass): the plain pass would give `skipped:crtc-inactive` on every frame, as the 2026-12-15 `plain` run did (inferred from that page).

### 2. Frames: regeneration and sha256 check (observed host (2026-12-18))

The frames were regenerated at commit `b134a0029047` into `$TMPDIR`, outside the repository, with the defaults of [`liftoff-sweep-baseline-rk-stm-2026-12-16.md`](liftoff-sweep-baseline-rk-stm-2026-12-16.md) §1 (`DEFAULT_SEED`, `DEFAULT_SAMPLES`, `--frame-budget-ms 1000`; generator header `GEN_VERSION=1 seed=0x5eed11f70ffc4226 samples=200 edge=off`):

```
tools/liftoff-crosscheck/target/release/liftoff-crosscheck sweep \
    tools/liftoff-crosscheck/topologies/stm32mp257f-dk.xcheck \
    --driver <fake driver> --out $TMPDIR/sweep --frame-budget-ms 1000
```

`<fake driver>` is the driver of `tools/liftoff-crosscheck/build-liftoff.sh` (libliftoff `c4226a7` on the fake libdrm), as in the baseline §1 and Part I §2. The per-frame fake-model prediction of §5 was made separately from the same chunk files.

Check against the baseline's §4 table:
- `sha256sum -c` of the 11 chunk files: **11 of 11 `OK`** (`sha256-generated.txt`).
- `grep -c '^frame '` per file equals the baseline on every file: alpha0.00 15, fill.00 5, fmt.00 48, rand.00 51, rand.01 46, rand.02 47, rand.03 47, rand.04 9, scale.00 12, tie.00 12, zperm.00 84; 376 frames in total.
- All 1206 `layer` lines are `blend=premul`, and all 316 `buffer` lines are linear (modifier `0x0`). Transforms over the layers: `normal` 1076, `rot90` 27, `rot180` 24, `rot270` 26, `flip_h` 23, `flip_v` 30 (counted in the files).

### 3. Session, bounds, display state and verdict lines (2026-12-18)

**Step 0, restore first** (observed (stm32mp257f-dk, 2026-12-18), `board-state.txt`): no `liftoff-crosscheck`, `driver_real` or `real` process was left from the cancelled attempt, so nothing was killed. `display-manager` (= `weston-graphical-session`) and `seatd-weston` were `active`, three Weston processes ran, `card0-HDMI-A-1` was `connected`, `enabled`, `1920x1080`; no `/tmp/liftoff-board.*` or `/tmp/guard.*` directory. Nothing had to be started. The same check right before the first chunk (about two minutes later, after the host builds) again found no such process and `weston-graphical-session` `active`.

**Bounds of the run** (the wrapper `chunk-run.sh.txt`):
- per-frame libliftoff limit: `--timeout-ns 50000000` passed to `driver_real`;
- host wall-clock limit per chunk: `timeout -k 30 600` around `scripts/liftoff-board-run.sh`;
- board-side limit per chunk: a watchdog started over ssh before each chunk (`sleep 570`, then `pkill` of `./driver_real --device` and `./liftoff-crosscheck real`), killed after the chunk;
- total cap: no new chunk after 90 minutes from the first;
- a chunk that hits a wall-clock limit is killed, the board is cleaned up (leftover processes, work directory, unit `active`), it is recorded as an observed timeout finding with the last frame reached, and the next chunk runs.

**Run.** Host 2026-12-18 15:56Z (first `SESSION` line) to 15:59:20Z (end of the wrapper), about 3 minutes for all 11 chunks (wrapper lines `WRAP: ... wall=14 s` to `wall=24 s` per chunk, observed (stm32mp257f-dk, 2026-12-18); these are wall times of the whole runner call including copies and the Weston stop/start, not a benchmark).
Every chunk printed `UNIT weston-graphical-session.service: active before the run`, `STEP driver_real exit=0`, `STEP liftoff-crosscheck exit=0`, `UNIT weston-graphical-session.service: active again` and `CLEANUP: board work directory removed`. No watchdog fired (no `WRAP-BOARD-WATCHDOG` line), no wrapper timeout line, `sweep-stderr.txt` is empty and every `crosscheck.err` is empty.

**Timeout findings: none.** No chunk hit the 600 s host limit or the 570 s board limit; no chunk was left unrun by the 90-minute cap.

| chunk | frames | runner wall (2026-12-18) | timeout finding | not run |
| --- | --- | --- | --- | --- |
| alpha0.00 | 15 | 14 s | none | no |
| fill.00 | 5 | 14 s | none | no |
| fmt.00 | 48 | 17 s | none | no |
| rand.00 | 51 | 19 s | none | no |
| rand.01 | 46 | 17 s | none | no |
| rand.02 | 47 | 18 s | none | no |
| rand.03 | 47 | 18 s | none | no |
| rand.04 | 9 | 14 s | none | no |
| scale.00 | 12 | 14 s | none | no |
| tie.00 | 12 | 14 s | none | no |
| zperm.00 | 84 | 24 s | none | no |

**The batch wrapper's verdicts**, verbatim from `modeset-comp/sweep-stdout.txt` (wrapper exit status 0):

```
== verdicts
chunk stm32mp257f-dk.observed.alpha0.00: restore: ok run: ok exit: 0
chunk stm32mp257f-dk.observed.fill.00: restore: ok run: ok exit: 0
chunk stm32mp257f-dk.observed.fmt.00: restore: ok run: ok exit: 0
chunk stm32mp257f-dk.observed.rand.00: restore: ok run: ok exit: 0
chunk stm32mp257f-dk.observed.rand.01: restore: ok run: ok exit: 0
chunk stm32mp257f-dk.observed.rand.02: restore: ok run: ok exit: 0
chunk stm32mp257f-dk.observed.rand.03: restore: ok run: ok exit: 0
chunk stm32mp257f-dk.observed.rand.04: restore: ok run: ok exit: 0
chunk stm32mp257f-dk.observed.scale.00: restore: ok run: ok exit: 0
chunk stm32mp257f-dk.observed.tie.00: restore: ok run: ok exit: 0
chunk stm32mp257f-dk.observed.zperm.00: restore: ok run: ok exit: 0
restore: ok
run: ok
```

One chunk call, verbatim (`zperm.00`):

```
== chunk stm32mp257f-dk.observed.zperm.00
SESSION start=2026-12-18 15:58Z (host UTC) kernel=6.6.129 device=/dev/dri/card0 iterations=1
DISPLAY-ACTIVE-UNITS: display-manager.service weston-graphical-session.service seatd-weston.service
UNIT weston-graphical-session.service: active before the run
mode card0-HDMI-A-1 1920x1080;
STEP driver_real exit=0
liftoff-crosscheck real: 84 frames, 1 iterations, driver stm, result in result.txt
classes: same-split=84
STEP liftoff-crosscheck exit=0
UNIT weston-graphical-session.service: active again
CLEANUP: board work directory removed
restore: ok
run: ok
WRAP: stm32mp257f-dk.observed.zperm.00 runner exit=0 wall=24 s
```

**Step 4, final restore** (observed (stm32mp257f-dk, 2026-12-18), `board-state.txt`): no `driver_real`, `liftoff-crosscheck` or watchdog process; `display-manager` (= `weston-graphical-session`) `active`, `seatd-weston` `active`, three Weston processes running again (started by the runner after the last chunk); `card0-HDMI-A-1` `connected`, `enabled`, `1920x1080`; no `/tmp/liftoff-board.*` and no watchdog file; no reboot (uptime continued, 289769 s at step 0 and 290063 s at step 4); the `dmesg` line count was 1260 at both steps. The board was not reset, no module was loaded and no DRM, udev, seat or boot configuration was changed.

restore: ok

### 4. Results (observed (stm32mp257f-dk, 2026-12-18))

Classes are the `class=` of `result.txt` (`real.rs` `classify`, which compares `advise` with libliftoff and does not read `apply_ns`, read from source; baseline §6). As the baseline recommends, a compared frame whose `liftoff_apply_ns >= 50000000` (the `--timeout-ns` passed) would be counted as **`liftoff-timeout`** instead of its class. **No frame qualified**: the largest `liftoff_apply_ns` was 30932700 ns (rand.0018), so the counts below equal the classes `real` printed.

#### 4.1 Class counts per family, `advise` against libliftoff (observed (stm32mp257f-dk, 2026-12-18))

From `scripts/liftoff-real-table.py --summary` (`modeset-comp/real-table-summary.md`) and `analysis.txt`; one run, `modeset+comp`, 376 frames:

| family | frames | `same-split` | `advise-more-planes` | `liftoff-more-planes` | `liftoff-timeout` | `not-compared(advise-skipped)` | `not-compared(liftoff-skipped)` |
| --- | --- | --- | --- | --- | --- | --- | --- |
| alpha0 | 15 | 15 | 0 | 0 | 0 | 0 | 0 |
| fill | 5 | 5 | 0 | 0 | 0 | 0 | 0 |
| fmt | 48 | 14 | 0 | 0 | 0 | 30 | 4 |
| rand | 200 | 68 | 10 | 9 | 0 | 81 | 32 |
| scale | 12 | 8 | 2 | 0 | 0 | 0 | 2 |
| tie | 12 | 12 | 0 | 0 | 0 | 0 | 0 |
| zperm | 84 | 84 | 0 | 0 | 0 | 0 | 0 |
| **total** | **376** | **206** | **12** | **9** | **0** | **111** | **38** |

libliftoff column (`liftoff.out`): `accept` 338, `skipped:unsupported-format` 23, `skipped:addfb-EINVAL` 12, `skipped:dumb-ENOMEM` 3, `reject:*` 0, `skipped:crtc-inactive` 0. Of the 338 accepts libliftoff placed every layer on 144, some layers on 176 and none on 18; it used the composition layer (`comp=34`, the primary plane) on 181 frames, the frames with a composed layer.
Rust side: `advise` ran on 227 frames (95 with every layer placed); `planner::plan` refused 132 frames statically (`NoPlane{...;reasons:IN_USE}` 116, `SCALING` 8, `TRANSFORM` 4, `SCALING|TRANSFORM` 4), so `Engine::validate` sent a `TEST_ONLY` request on 95 frames.

#### 4.2 Kernel refusals of each planner's final request (observed (stm32mp257f-dk, 2026-12-18))

The Rust planners (`real`) and libliftoff, counting only the final `TEST_ONLY` request each sent to the kernel. A final request is refused when the planner's verdict is a reject after the kernel answered it: `advise=reject`, `engine=reject:BackendRejected{...}` (a `TEST_ONLY` was sent, `plan=accept`), `liftoff=reject:*`. The `advise_refusals` and `engine_refusals` fields list the kernel answers **inside** each search; they are counted separately below and are not final-request refusals (`analyse.py.txt`, which tests the verdict fields).

| planner | final requests sent | kernel refusals of the final request | refusals inside the search |
| --- | --- | --- | --- |
| `advise` (`advise=reject`) | 227 | **0** | 2 `EINVAL` on rand.0145 (`advise_refusals=EINVAL,EINVAL`, final `advise=accept`) |
| `Engine::validate` (`engine=reject:BackendRejected`) | 95 | **0** | none (`engine_refusals=-` on all 227) |
| libliftoff final `TEST_ONLY` (`liftoff=reject`) | 338 | **0** | not printed by `driver_real` (`PROTOCOL-real.md`, read from source) |

- **rand.0145** (4 layers): layer 2 is a 160x90 NV12 buffer scaled 4x to 640x360. During its search `advise` offered it to a plane and the kernel answered `EINVAL` twice; `advise` then composed it (`advise_blockers=...2:Backend`), and its final request, with 1 of 4 layers on plane 42, was accepted (`advise=accept`). libliftoff also placed 1 of 4 (on plane 49) and the frame is `same-split`. The static planner refused the frame (`NoPlane{layer:1;reasons:IN_USE}`), so the engine sent no `TEST_ONLY` for it. This matches Part I §6 (the same frame, the same two inside refusals, 0 final refusals).
- On the 35-frame pages, frame 28 `combo-nv12-upscale-2x` (an NV12 layer upscaled 2x) had 4 `EINVAL` inside `advise`'s search with a final `advise=accept`, and an **engine final refusal** (`engine=reject:BackendRejected{candidates:2}`, `engine_refusals=EINVAL,EINVAL`) in every run of both pages (read from the `result.txt` files of those pages). No final refusal of either kind came up in this run; the only common point is a kernel `EINVAL` for an upscaled NV12 layer offered to a plane during `advise`'s search.
- The `engine plan/validate` rows of `real-table-summary.md` (132 frames, `NoPlane{...}`) are the static planner's own refusals; no `TEST_ONLY` was sent for them (`plan=reject` equals `engine=reject` on each), so they are not kernel refusals (read from `result.txt`).
- **Buffer set-up refusals (not a planner's request).** 15 frames could not be set up on the device by `driver_real`, and are `not-compared(liftoff-skipped)`:
  - `skipped:addfb-EINVAL` on 12 `rand` frames (0046, 0052, 0064, 0089, 0107, 0109, 0120, 0146, 0170, 0181, 0182, 0184). Each has a buffer 2560 or more pixels wide (2560x1440, 2564x1444, 3840x2160, 7680x4320). The ST `drv.c` sets `mode_config.max_width/height` to `STM_MAX_FB_WIDTH/HEIGHT` 2048 (read from source in [`stm32mp257-ltdc-source-full.md`](stm32mp257-ltdc-source-full.md), "Framebuffer size cap"), so `ADDFB2` refusing these is the expected framebuffer cap (inferred). The topology says `max_source=none` for every plane, so the fake model does not know this cap.
  - `skipped:dumb-ENOMEM` on 3 frames (scale.0004, scale.0010, rand.0019): each has a 7680x4320 AR24 buffer (about 132 MB). The dumb buffer allocation failed with `ENOMEM`; that the contiguous memory pool is too small for it is inferred, not checked.
  - `real` hit the same two limits on its side (`buffer N not made: Invalid argument` 6 times, `Out of memory` 2 times, and `framebuffer: Invalid argument` once for an NV12 buffer, `result.txt` notes).

#### 4.3 Where the classes come from (observed (stm32mp257f-dk, 2026-12-18); causes marked)

- **`alpha0`, `fill`, `tie`, `zperm` (116 frames): all `same-split`.** With the composition layer on plane 34, frames with more layers than the 3 planes are accepted by both sides with the same number of placed layers; the kernel accepted every request.
- **`fmt` and `rand` not-compared (149 frames), harness gaps, not kernel answers:**
  - `not-compared(advise-skipped)` 111: `real` noted `buffer N not made: unsupported dumb buffer format` for AR12, AR15, BA24, BG16, BG24, BX24, RA24, RG24, RX24, UYVY, VYUY, XR12, XR15, YUYV and YVYU, which `driver_real` made and libliftoff placed (counted over the `result.txt` notes and the chunk files). In `fmt` that is 30 of 48 frames.
  - `not-compared(liftoff-skipped)` 38: `skipped:unsupported-format` 23 (YU12 and YV12, three-plane YUV, which neither program makes; the baseline §7 predicted exactly 23 such frames, fmt 4 and rand 19), plus the 15 buffer set-up refusals of §4.2.
  - So of the 48 `fmt` frames only 14 were compared, all `same-split`.
- **`advise-more-planes` 12 (rand 10, scale 2).** `advise` placed one layer more than libliftoff. On scale.0008, scale.0009, rand.0118 and rand.0188, `advise` put the unscaled layer on plane 34 and composed the scaled one, while libliftoff composed every layer and put its composition buffer on 34 (`placed=0/2`, on rand.0188 `placed=0/3`, with `comp=34`); on the other eight, `advise` used 2 planes and libliftoff 1 plus the composition layer. Both answers were accepted by the kernel. Why libliftoff's search prefers to give plane 34 to the composition layer here is **not checked** (lead L-3).
- **`liftoff-more-planes` 9 (rand).** `advise` refused a layer with `Static(TRANSFORM)` or `Static(SCALING|TRANSFORM)` that libliftoff placed and the kernel accepted. Examples: rand.0126, one 1920x1080 XR24 layer with `transform=flip_v`, libliftoff `placed=1/1` on plane 34, `accept`; rand.0179, a `flip_h` AR24 layer on plane 42; rand.0005, a 2x-scaled `flip_v` AR24 layer on plane 34, and rand.0171 a `rot180` layer on plane 34. The topology lists `flip_h` and `flip_v` for all three planes and `rot180` for plane 34. Why `advise` refuses these statically is **not checked** (lead L-1; the Pi 4 sweep page has the same lead for `flip_v`). A `TEST_ONLY` accept says nothing about the picture.

### 5. The fake model's prediction next to the board (read from the host files; board observed (stm32mp257f-dk, 2026-12-18))

The per-frame prediction is the stdout of `liftoff-crosscheck run <chunk> --driver <fake driver>` for each of the 11 generated chunk files (unchanged, without the opt-ins: the fake model has no composition-layer or modeset directive), made with the fake driver of `tools/liftoff-crosscheck/build-liftoff.sh` (libliftoff `c4226a7` on the fake libdrm), observed host (2026-12-18). Its per-family counts equal the baseline's §5 for both settings (full: alpha0 a13 r2, fill a3 r2, fmt a48, rand a66 r129 c5, scale a6 r6, tie a8 r4, zperm a16 r68). `scripts/liftoff-sweep-vs-fake.py` joined 376 board frames with 376 predictions (`vs-fake-full.md`, `vs-fake-structural.md`).

Setting `full`, predicted class (rows) against board class (`vs-fake-full.md`):

| family | predicted `both-accept` on the board | predicted `both-reject` on the board | predicted `core-only` on the board |
| --- | --- | --- | --- |
| alpha0 | 13: same-split 13 | 2: same-split 2 | - |
| fill | 3: same-split 3 | 2: same-split 2 | - |
| fmt | 48: same-split 14, advise-skipped 30, liftoff-skipped 4 | - | - |
| rand | 66: same-split 35, liftoff-more-planes 4, advise-skipped 25, liftoff-skipped 2 | 129: same-split 31, advise-more-planes 10, liftoff-more-planes 5, advise-skipped 53, liftoff-skipped 30 | 5: same-split 2, advise-skipped 3 |
| scale | 6: same-split 6 | 6: same-split 2, advise-more-planes 2, liftoff-skipped 2 | - |
| tie | 8: same-split 8 | 4: same-split 4 | - |
| zperm | 16: same-split 16 | 68: same-split 68 | - |

Reading:
- **Every frame the fake model predicts `both-accept` and that the board compared is accepted by both sides on the board** (same-split or *-more-planes; 0 refusals). No predicted accept turned into a kernel refusal.
- **Predicted `both-reject` became accepts on the board** on every compared frame (alpha0 2, fill 2, tie 4, zperm 68, rand 46, scale 4). The cause is the opt-in, not the kernel (inferred): the fake run has no composition layer, so a frame with more layers than planes is rejected by both sides on the host; on the board `liftoff-composition-layer on` and `advise`'s own composition target let both sides compose the rest. `liftoff-sweep-vs-fake.py` therefore lists 277 frames whose coarse group differs; 149 of them are the not-compared frames, 126 are these predicted-reject frames that the board accepted, and 2 are predicted `core-only` frames that the board compared as `same-split`.
- **`scale`.** The fake `full` setting rejects 6 scale frames, `structural` lists them as `liftoff-only`; on the board 2 are `advise-more-planes`, 2 `same-split` and 2 not compared (7680x4320 buffers). The predicted refusal of the scaled layers did not occur on this kernel for the frames that could be set up.
- **Not predicted by the fake model:** the 2048 framebuffer cap (12 frames) and the `ENOMEM` on 7680x4320 buffers (3), because the topology has `max_source=none` and the fake libdrm allocates anything; the `real` format gap (111 frames).
- **Timeouts:** neither the fake run (baseline §5: none at 1000 ms) nor the board (none at 50 ms) had one.

### 6. Comparison with the 35-frame pages of this board (2026-12-15)

Against [`liftoff-board-stm32mp257f-dk-2026-12-15.md`](liftoff-board-stm32mp257f-dk-2026-12-15.md) (`modeset` and `modeset+comp` runs) and [`liftoff-board-stm32mp257f-dk-premul-2026-12-15.md`](liftoff-board-stm32mp257f-dk-premul-2026-12-15.md) (`premul+comp`), both observed (stm32mp257f-dk, 2026-12-15); this run observed (stm32mp257f-dk, 2026-12-18):

| | 35 frames `modeset+comp` (2026-12-15) | 35 frames `premul+comp` (2026-12-15) | 376 generated frames `modeset+comp` (2026-12-18) |
| --- | --- | --- | --- |
| board, kernel, device | DK, `6.6.129`, `card0` stm | same | same |
| layer blend | mixed (opaque, coverage, premul) | all `premul` | all `premul` (generator) |
| libliftoff timeout | driver default (60 s) | driver default | 50 ms |
| iterations | 100 | 100 | 1 |
| `same-split` | 0 | 30 | 206 |
| `advise-more-planes` | 34 | 3 | 12 |
| `liftoff-more-planes` | 0 | 1 | 9 |
| `not-compared` | 1 (frame 29) | 1 (frame 29) | 149 |
| `liftoff-timeout` | not counted | not counted | 0 |
| libliftoff `reject` | 0 | 0 | 0 of 338 |
| kernel refusal of a Rust final request | engine on frame 28 (`BackendRejected`, NV12 2x upscale); `advise` 0 | as `modeset+comp` | **0** (`advise` 0, engine 0) |
| kernel refusals inside `advise`'s search | 4 `EINVAL` (frame 28) | 4 `EINVAL` (frame 28) | 2 `EINVAL` (rand.0145, NV12 4x upscale) |
| composition layer | plane 34 | plane 34 | plane 34 (181 frames) |

What holds from the 35 frames (observed on both dates):
- **libliftoff's `TEST_ONLY` requests are never refused** by this kernel with `liftoff-modeset on`, now over 338 generated frames instead of 34.
- **An upscaled NV12 layer offered to a plane draws `EINVAL` inside `advise`'s search**, after which `advise`'s final request (with that layer composed) is accepted (frame 28 on 2026-12-15, rand.0145 here). The engine's final refusal of frame 28 has no counterpart here: the engine sent no `TEST_ONLY` for rand.0145 (static `IN_USE` refusal).
- **The composition layer goes to the primary plane 34.**
- **With all layers `premul`, libliftoff places layers on several planes** (the premul page's main result): here it placed every layer on 144 frames, up to 3 layers. The 32 `placed=0` frames of the mixed-blend `modeset` run have no counterpart, because the generator writes `blend=premul` on every layer (inferred from §2).

What is new with the generated frames:
- **The 2048 framebuffer cap and a memory limit** stop 15 frames before any planner runs; the 35-frame file had no buffer above 1920x1080 wide.
- **Pixel formats:** 15 formats that `driver_real` makes and `real` cannot (111 frames not compared), and YU12 / YV12 that neither makes (23 frames); the 35-frame file had only one unsupported fourcc (frame 29).
- **Reflections and `rot180`:** `advise` refuses them statically while libliftoff places them and the kernel accepts (9 `liftoff-more-planes` frames); the 35-frame pages had no such class on this board (the premul page's 1 `liftoff-more-planes` frame aside, which was not looked at here).
- **No libliftoff timeout** at 50 ms over 338 searches on 3 planes.

### 7. Leads for the planner (from the run of 2026-12-18, not done here)

- **L-1** `advise` refuses `flip_h`, `flip_v` and `rot180` layers statically (`Static(TRANSFORM)`) on planes whose topology line lists them, and the kernel accepts libliftoff's placement (rand.0005, 0126, 0171, 0179 and others). The rule behind `Static(TRANSFORM)` was not read. Same lead as L-1 of the Pi 4 sweep page.
- **L-2** `real` cannot make dumb buffers for 15 formats that `driver_real` makes on the same device (§4.3); 111 of 376 frames are not compared until that is aligned.
- **L-3** With the composition layer on, libliftoff sometimes composes every layer and keeps plane 34 for the composition buffer where `advise` places one layer on 34 (scale.0008/0009, rand.0118/0188); not looked at.
- **L-4** The topology's `max_source=none` misses the 2048x2048 framebuffer cap of `drv.c`; a `max_source` (or a framebuffer limit) in `topologies/stm32mp257f-dk.xcheck` would let the fake model and the generator see it. Not changed here (tools are out of scope for this item).

### 8. Limits of this run (2026-12-18)

- One run, one setting (`modeset+comp`), one boot of one board. Assignments and verdicts are observations of this kernel only.
- `--iterations 1`: no figure on this page is a WP5-06 timing measurement; the per-chunk wall times and the largest `apply_ns` are given only to show that the bounds were not reached (not measured as a benchmark).
- No picture was checked; a `TEST_ONLY` accept is not a picture.
- The frame shapes are synthetic, on an observed topology; this is not a compositor workload.

### 9. Method (2026-12-18)

The ssh destination is written `<board>`; host paths are under `$TMPDIR`.

```
# host
bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh           # -> liftoff-real-driver, copied as BIN/driver_real
scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml   # -> BIN/liftoff-crosscheck
(cd tools/liftoff-crosscheck && cargo build --release)           # host binary for the generation
bash tools/liftoff-crosscheck/build-liftoff.sh                    # fake driver
liftoff-crosscheck sweep topologies/stm32mp257f-dk.xcheck --driver <fake driver> --out $TMPDIR/sweep --frame-budget-ms 1000
sha256sum -c (baseline §4)                                        # 11 OK; grep -c '^frame ' equal
for f in $TMPDIR/sweep/stm32mp257f-dk/*.xcheck; do
    scripts/liftoff-frame-variant.sh --comp --modeset $f $TMPDIR/sweep-mc/stm32mp257f-dk/$(basename $f); done
# board, step 0: leftover processes, unit states, connector, /tmp (board-state.txt)
START_FILE=... BOARD_SSH=<board> LIFTOFF_BOARD_RUN=chunk-run.sh \
  bash scripts/liftoff-board-sweep.sh --sweep-dir $TMPDIR/sweep-mc/stm32mp257f-dk --out $TMPDIR/run/modeset-comp \
    --bin-dir BIN --device /dev/dri/card0 --iterations 1 --display-unit weston-graphical-session --timeout-ns 50000000
# board, step 4: the same checks (board-state.txt)
# host
python3 -I scripts/liftoff-real-table.py --summary --board stm32mp257f-dk modeset-comp/*/result.txt
python3 -I analyse.py modeset-comp 50000000                       # analysis.txt
liftoff-crosscheck run <each generated chunk> --driver <fake driver> > pred/<chunk>.txt
python3 -I scripts/liftoff-sweep-vs-fake.py --model full|structural --max-rows 60 --predicted pred/*.txt --board modeset-comp/*/result.txt
scripts/check-no-board-secrets.sh, scripts/check-no-farm-ids.sh, scripts/check-no-sweep-frames.sh (clean)
```
