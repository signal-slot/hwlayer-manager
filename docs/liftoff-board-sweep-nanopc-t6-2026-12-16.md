# libliftoff cross-check on a real kernel: NanoPC-T6 (RK3588 / VOP2), the 570 generated sweep frames, TEST_ONLY, plain and AFBC composition layer (WP5-04, plan page 2026-12-16, session 2026-12-17)

This page submits the generated sweep frames of `tools/liftoff-crosscheck/topologies/rk3588-nanopc-t6.xcheck` to the FriendlyElec NanoPC-T6. Every earlier NanoPC-T6 page used only the 35 hand-made frames. The host baseline of the same frames is [`liftoff-sweep-baseline-rk-stm-2026-12-16.md`](liftoff-sweep-baseline-rk-stm-2026-12-16.md) ("the baseline page"). The 35-frame comparison pages are [`liftoff-board-nanopc-t6-2026-12-14-b.md`](liftoff-board-nanopc-t6-2026-12-14-b.md) ("page `-b`"), [`liftoff-board-nanopc-t6-2026-12-15.md`](liftoff-board-nanopc-t6-2026-12-15.md), [`liftoff-board-nanopc-t6-2026-12-15-afbc-comp.md`](liftoff-board-nanopc-t6-2026-12-15-afbc-comp.md) and [`liftoff-board-nanopc-t6-2026-12-15-afbc-nosparse.md`](liftoff-board-nanopc-t6-2026-12-15-afbc-nosparse.md) ("the nosparse page").

The file name carries the plan's date, 2026-12-16. The board session ran on **2026-12-17** from 08:37:28Z to 08:43:14Z (board UTC), so every board observation here is tagged **observed (nanopc-t6, 2026-12-17)**. Other tags: **read from source** means read in the named file; **inferred** means reasoning from those two kinds of evidence.

**This is portability evidence only. No M1, M2 or M3 claim is made, and no hardware milestone is claimed.** Every DRM request was `TEST_ONLY`, so nothing was committed to the display. All runs were single-iteration, so **no timing claim is made**; the times in the raw files are not measured as benchmarks.

## Answer (observed (nanopc-t6, 2026-12-17))

- **Size of the set.** All 570 generated frames in 14 chunk files went to the board, twice: run A plain, and run B with the AFBC composition layer. The sha256 of all 14 chunk files is identical to the baseline page §4.
- **Few frames run.** Only **16 of 570 frames ran on the C `driver_real`**: `skipped:unsupported-modifier` 529, `skipped:unsupported-format` 25. Only **9 of 570 ran on the Rust `real` side**: 561 frames were `skipped=buffer-N-not-made`. **9 frames were compared**, all in family `fmt`, all single-layer. This is the baseline page's prediction (554 of 570 not runnable on `driver_real`, the L-c roadmap item "AFBC frame-layer buffers"), now observed on the board for both planners.
- **Class counts.** Runs A and B gave the same counts: `same-split` 9, `not-compared(liftoff-skipped)` 554, `not-compared(advise-skipped)` 7.
- **No refusals.** No planner's final request was refused by the kernel. advise accepted 9 of 9, engine 9 of 9, libliftoff 16 of 16. Every `advise_refusals` and `engine_refusals` field is `-`. The board printed no kernel log line during the session (dmesg line count 1916 before and after).
- **No timeouts.** There were 0 liftoff-timeout frames (C driver `apply_ns` >= 1 s) in either run.
- **Recurring plane split.** On all 9 compared frames, advise and engine put the layer on **Esmart 57** and libliftoff on **Esmart 75**. The class is `same-split` because the class compares placed counts, not plane ids. The 35-frame pages show the same split on their single-layer frames 10 and 17.
- **The comp opt-in changed nothing visible.** In run B the composition framebuffer (`0x0800000000000001`) was made in every chunk, and no frame was skipped for it. But every frame that ran is a one-layer frame that libliftoff placed fully, so `comp=-` on all 570 lines. The composition layer was never used.
- **Verdicts.** Every chunk of both runs printed `restore: ok` and `run: ok`, and both sweeps ended `restore: ok`, `run: ok`, exit 0 (§6).

## 1. Versions and setup

| Item | Value |
| --- | --- |
| Board | FriendlyElec NanoPC-T6 (RK3588, VOP2), the unit of the earlier NanoPC-T6 pages. Kernel `6.18.55-current-rockchip64`. btime `1797299649`, boot-id prefix `eb15071d9da4`: the same boot as the afbc-comp and nosparse pages of 2026-12-15. Observed (nanopc-t6, 2026-12-17) |
| DRM | `rockchip` 1.0.0 on `/dev/dri/card0`. Blend enum `opaque=2 premul=0 coverage=1` (every `driver.err`) |
| Output | CRTC 81 (`video_port0`, HDMI-A-1), 1920x1080, `enable=1 active=1`. HDMI-A-2 disconnected. Output 81 of the topology is this active CRTC, so no `--crtc` copy was needed. Observed (nanopc-t6, 2026-12-17) |
| Repository commit | `1f77bc62dae6`, the `main` tip of this task's workspace. It includes the `--timeout-ns` runner option and `scripts/liftoff-board-sweep.sh` |
| C driver | `bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh`, cross mode, static aarch64. libliftoff `c4226a79b7a5` (c4226a7), libdrm `libdrm-2.4.123` (`25dec5b9`). Ubuntu clang 18.1.3, GNU ld from the bootstrapped `binutils-aarch64-linux-gnu 2.44-3`, Debian arm64 sysroot `libc6-dev 2.41-12+deb13u5`. The unchanged script built without errors at this commit |
| Rust harness | `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml`, `aarch64-unknown-linux-musl`, release, static, rustc 1.100.1 |
| Frames | The command of the baseline page §1, run on the host into `$TMPDIR`: `cargo run --release -- sweep topologies/rk3588-nanopc-t6.xcheck --driver <fake driver> --out <dir> --frame-budget-ms 1000`. The fake driver was built with `build-liftoff.sh` at c4226a7. Header: `GEN_VERSION=1 seed=0x5eed11f70ffc4226 samples=200 edge=off`. Report: `total 570`, `(14 sets)`. sha256 values are in [`sha256-plain.txt`](liftoff-board-sweep-nanopc-t6-2026-12-16/sha256-plain.txt); `diff` against the baseline page §4 is empty (observed host, 2026-12-17) |
| Run B frames | For each chunk: `scripts/liftoff-frame-variant.sh --comp --comp-modifier 0x0800000000000001 IN OUT`. This modifier is the one the nosparse page, the latest NanoPC-T6 comp page, put under test (Arm AFBC 16x16, no SPARSE). sha256 values are in [`sha256-comp.txt`](liftoff-board-sweep-nanopc-t6-2026-12-16/sha256-comp.txt). The generated files and copies stayed in `$TMPDIR` and are not committed |
| Runner | `scripts/liftoff-board-sweep.sh --sweep-dir <dir> --out <raw>/run-{a,b} --bin-dir <bin> --device /dev/dri/card0 --iterations 1 --timeout-ns 1000000000`, one `scripts/liftoff-board-run.sh` call per chunk. Every `header.txt` ends `timeout_ns=1000000000`. Login is root, so no `BOARD_SUDO`. No `--display-unit`, because no display unit was active (§5). No modeset, because CRTC 81 is active |

## 2. Class counts per run and per family (observed (nanopc-t6, 2026-12-17))

From `tally.txt`, which `tally.py` produced from every `result.txt`. The class is the `class=` field of `result.txt` (`src/real.rs` `classify()`, read from source). The counts are identical in run A (plain) and run B (comp, AFBC `0x…01`).

| family | frames | same-split | not-compared(liftoff-skipped) | not-compared(advise-skipped) | other classes |
| --- | --- | --- | --- | --- | --- |
| alpha0 | 27 | 0 | 27 | 0 | 0 |
| fill | 9 | 0 | 9 | 0 | 0 |
| fmt | 106 | 9 | 90 | 7 | 0 |
| rand | 200 | 0 | 200 | 0 | 0 |
| scale | 12 | 0 | 12 | 0 | 0 |
| tie | 12 | 0 | 12 | 0 | 0 |
| zperm | 204 | 0 | 204 | 0 | 0 |
| **total** | **570** | **9** | **554** | **7** | **0** |

`advise-more-planes`, `liftoff-more-planes`, `both-reject`, `verdict-disagree` and `not-compared(no-liftoff)` did not occur. The summary mode of `scripts/liftoff-real-table.py` is not on this commit (that is another plan item), so the per-family counts come from `tally.py` in the raw directory and not from the table script.

### 2.1 Who skipped what (observed (nanopc-t6, 2026-12-17))

**C driver** (the `verdict=` field of `liftoff.out`, the same in both runs):

| family | accept | skipped:unsupported-modifier | skipped:unsupported-format |
| --- | --- | --- | --- |
| alpha0 | 0 | 27 | 0 |
| fill | 0 | 9 | 0 |
| fmt | 16 | 79 | 11 |
| rand | 0 | 186 | 14 |
| scale | 0 | 12 | 0 |
| tie | 0 | 12 | 0 |
| zperm | 0 | 204 | 0 |
| **total** | **16** | **529** | **25** |

The total of 554 skipped frames equals the baseline page §7 prediction. The baseline page split them into 83 format and 471 modifier-only skips. The board run reports 25 and 529. The difference is in counting order, not in the frame set (inferred). `buffer_unsupported()` in `driver_real.c` checks format before modifier per buffer (read from source), but the driver reports the first failing buffer in layer order. The baseline page counted a frame as format-skipped if any of its buffers had an unsupported format. In both counts, the frames that run are the same 16.

**Rust `real`**: 561 frames are `skipped=buffer-N-not-made`. The per-buffer `# note:` lines in `result.txt` give three reasons: `dumb buffers are linear` (every non-linear modifier), `unsupported dumb buffer format`, and `unknown fourcc` (NV20 and NV30). The reasons come from `create_dumb_buffer` in `crates/composition-drm/src/lib.rs` (read from source). It makes only RG16, XR24, AR24, XB24 and AB24 single-plane buffers, linear only. `src/real.rs` `add_buffer` makes the two-plane YUV formats as R8 dumb buffers (read from source).

**The 16 frames the C driver ran** are `fmt.0032` to `fmt.0043` and `fmt.0049` to `fmt.0052`. Each is a single linear layer on a 480x270 buffer, frame *i* using buffer *i+1* of the chunk file (observed in the frame file and `liftoff.out`). Of these, the Rust side also ran 9: XR24, AR24, XB24, AB24, RG16, NV12, NV21, NV16 and NV61 (`fmt.0032`-`0035`, `0038`, `0040`-`0043`). It skipped 7, which are therefore `advise-skipped`:

| frame | format | Rust note |
| --- | --- | --- |
| fmt.0036 | RG24 | unsupported dumb buffer format |
| fmt.0037 | BG24 | unsupported dumb buffer format |
| fmt.0039 | BG16 | unsupported dumb buffer format |
| fmt.0049 | YVYU | unsupported dumb buffer format |
| fmt.0050 | VYUY | unsupported dumb buffer format |
| fmt.0051 | YUYV | unsupported dumb buffer format |
| fmt.0052 | UYVY | unsupported dumb buffer format |

`fmt.0044`-`0048` (NV20, NV24, NV42, NV30, NV15) and `fmt.0000`-`0031` (AFBC modifiers) were skipped by both sides. `fmt.0053`-`0105` are the "after a common-format layer" half of the family. The common format is XR30 with modifier `0x800000000000001` (baseline page §7), so both sides skipped all of them. Observed (nanopc-t6, 2026-12-17) for the verdicts; the layer formats were read from the chunk file.

## 3. liftoff-timeout count (observed (nanopc-t6, 2026-12-17))

A frame counts as liftoff-timeout when the C driver's `apply_ns` is at least the `--timeout-ns` value, 1000000000 (baseline page §6). Such frames are reported separately and not compared.

| run | liftoff-timeout frames | per family |
| --- | --- | --- |
| A (plain) | 0 | none in any family |
| B (comp AFBC `0x…01`) | 0 | none in any family |

The largest `apply_ns` of the 32 frames that ran (16 per run) is 365735, far below the threshold (single iteration, not measured as a timing).

## 4. Kernel refusals of each planner's final request (observed (nanopc-t6, 2026-12-17))

| planner | frames it ran (A / B) | final request accepted | refused (errno) |
| --- | --- | --- | --- |
| advise (Rust) | 9 / 9 | 9 / 9 | none |
| engine (Rust) | 9 / 9 | 9 / 9 | none |
| libliftoff (C `driver_real`) | 16 / 16 | 16 / 16 | none (`verdict=accept` on all 16, no `reject:<ERRNO>`) |

Every `advise_refusals` and `engine_refusals` field of the frames that ran is `-`. No planner made a trial `TEST_ONLY` refusal that the result file records. libliftoff's own trial commits are not logged without `--verbose`, and this session did not use `--verbose`. Every `crosscheck.err` and `sweep-*-stderr.txt` is empty. Each `driver.err` holds only the driver and blend-enum lines, plus `composition-modifier: 0x0800000000000001` in run B. dmesg had 1916 lines before and after the session (`state-before.txt`, `state-after.txt`).

**Plane split.** In both runs, all 9 compared frames have `advise_planes=0:57`, `engine_planes=0:57` and `liftoff_planes=0:75`. The 7 frames that only the C driver ran also give `planes=0:75`. All 16 frames, including the NV12/NV21/NV16/NV61 frames, were accepted on Esmart planes.

## 5. Comparisons

### 5.1 Against the fake model's predicted classes (baseline page §5)

The baseline page predicts these RK3588 classes with the full model (both-accept / both-reject / core-only): alpha0 17/10/0, fill 3/6/0, **fmt 106/0/0**, rand 55/140/5, scale 8/4/0, tie 8/4/0, zperm 16/188/0. Those classes compare `core` with `liftoff` on the fake libdrm (read from the baseline page).

- **fmt**: the fake model predicts both-accept for all 106 frames. On the board, the 16 frames the C driver ran were accepted, and the 9 that both sides ran were accepted by both planners (`same-split`). **None of the frames that ran contradicts the prediction.** The other 90 fmt frames give no board evidence. Observed (nanopc-t6, 2026-12-17) against read from the baseline page.
- **alpha0, fill, rand, scale, tie, zperm**: no board evidence. Every frame was skipped by both planners because of the AFBC or unsupported-format buffers, so the predicted both-reject frames (348 in total, from zperm, rand and the others) and the core-only frames (5 rand) could not be checked on the kernel. Inferred from §2.
- A per-frame join of board and fake classes (`scripts/liftoff-sweep-vs-fake.py`) is another plan item and is not on this commit, so this page joins by family only.

### 5.2 Against this board's 35-frame pages

Pages read: page `-b` §5 (plain and linear comp, 2026-12-14), the 2026-12-15 page, the afbc-comp page and the nosparse page (2026-12-15).

| behaviour | 35-frame pages (observed (nanopc-t6, 2026-12-14 and 2026-12-15)) | this run (observed (nanopc-t6, 2026-12-17)) | status |
| --- | --- | --- | --- |
| One-layer frame: Rust on Esmart 57, libliftoff on Esmart 75, class `same-split` | frames 10 and 17 (`combo-1-layer-full`, `-partial`), every run | all 9 compared frames, both runs | **recurs** |
| No `reject:*` on any final request; `refusals=-` on every Rust frame | 34 accepts and 1 skip per run; 68 `refusals=-` per run | 16 C accepts, 9 + 9 Rust accepts, no refusal | **recurs** |
| C driver `skipped:unsupported-format` | 1 frame (29, HWLX) | 25 frames | recurs, larger |
| C driver `skipped:unsupported-modifier` (AFBC frame-layer buffers) | none: every frame layer was linear | 529 frames | **new** (predicted by the baseline page §7; L-c) |
| Rust side skipping a frame (`advise-skipped`, `buffer-N-not-made`) | none | 561 frames; 7 of them run on the C driver (RG24, BG24, BG16 and the four packed YUV 4:2:2 formats) | **new** |
| NV12 single layer accepted | NV12 used in one of the 35 frames' buffers | NV12, NV21, NV16, NV61 accepted on Esmart 57 (Rust) and 75 (libliftoff) | recurs (NV12), new (NV21, NV16, NV61) |
| `advise-more-planes` / `liftoff-more-planes` | plain 1/5, linear comp 5/1, AFBC comp 1/1 (5 `comp-split` frames) | 0 / 0 in both runs | not reached: those were multi-layer frames, and no multi-layer generated frame ran |
| Five-plane `EINVAL` with AFBC Cluster 33 composition (frames 14, 15, 16, 34) | seen in the verbose runs of the afbc-comp and nosparse pages | not reached: no frame needed composition, `comp=-` on all 570 | not exercised |
| AFBC composition buffer `0x…01` accepted by ADDFB2 | yes (nosparse page) | yes, in all 14 chunks of run B, no `skipped:addfb-*` | **recurs** |
| Kernel log during the session | no new dmesg line | no new dmesg line | **recurs** |

**Reading (inferred).** The generated set adds format coverage on single layers: 7 formats that only libliftoff could test, and NV21, NV16 and NV61 for both planners. It adds nothing on multi-layer placement for this board. Every multi-layer generated frame uses the AFBC common format, which neither harness can allocate as a dumb buffer. Until AFBC frame-layer buffers exist (L-c), the 35-frame pages remain this board's only multi-layer evidence.

## 6. Runner verdict lines (verbatim, observed (nanopc-t6, 2026-12-17))

Run A, the end of [`sweep-a-stdout.txt`](liftoff-board-sweep-nanopc-t6-2026-12-16/sweep-a-stdout.txt):

```
== verdicts
chunk rk3588-nanopc-t6.observed.alpha0.00: restore: ok run: ok exit: 0
chunk rk3588-nanopc-t6.observed.fill.00: restore: ok run: ok exit: 0
chunk rk3588-nanopc-t6.observed.fmt.00: restore: ok run: ok exit: 0
chunk rk3588-nanopc-t6.observed.rand.00: restore: ok run: ok exit: 0
chunk rk3588-nanopc-t6.observed.rand.01: restore: ok run: ok exit: 0
chunk rk3588-nanopc-t6.observed.rand.02: restore: ok run: ok exit: 0
chunk rk3588-nanopc-t6.observed.rand.03: restore: ok run: ok exit: 0
chunk rk3588-nanopc-t6.observed.rand.04: restore: ok run: ok exit: 0
chunk rk3588-nanopc-t6.observed.rand.05: restore: ok run: ok exit: 0
chunk rk3588-nanopc-t6.observed.rand.06: restore: ok run: ok exit: 0
chunk rk3588-nanopc-t6.observed.rand.07: restore: ok run: ok exit: 0
chunk rk3588-nanopc-t6.observed.scale.00: restore: ok run: ok exit: 0
chunk rk3588-nanopc-t6.observed.tie.00: restore: ok run: ok exit: 0
chunk rk3588-nanopc-t6.observed.zperm.00: restore: ok run: ok exit: 0
restore: ok
run: ok
sweep exit 0
```

Run B, the end of [`sweep-b-stdout.txt`](liftoff-board-sweep-nanopc-t6-2026-12-16/sweep-b-stdout.txt):

```
== verdicts
chunk rk3588-nanopc-t6.observed.alpha0.00.comp-afbc01: restore: ok run: ok exit: 0
chunk rk3588-nanopc-t6.observed.fill.00.comp-afbc01: restore: ok run: ok exit: 0
chunk rk3588-nanopc-t6.observed.fmt.00.comp-afbc01: restore: ok run: ok exit: 0
chunk rk3588-nanopc-t6.observed.rand.00.comp-afbc01: restore: ok run: ok exit: 0
chunk rk3588-nanopc-t6.observed.rand.01.comp-afbc01: restore: ok run: ok exit: 0
chunk rk3588-nanopc-t6.observed.rand.02.comp-afbc01: restore: ok run: ok exit: 0
chunk rk3588-nanopc-t6.observed.rand.03.comp-afbc01: restore: ok run: ok exit: 0
chunk rk3588-nanopc-t6.observed.rand.04.comp-afbc01: restore: ok run: ok exit: 0
chunk rk3588-nanopc-t6.observed.rand.05.comp-afbc01: restore: ok run: ok exit: 0
chunk rk3588-nanopc-t6.observed.rand.06.comp-afbc01: restore: ok run: ok exit: 0
chunk rk3588-nanopc-t6.observed.rand.07.comp-afbc01: restore: ok run: ok exit: 0
chunk rk3588-nanopc-t6.observed.scale.00.comp-afbc01: restore: ok run: ok exit: 0
chunk rk3588-nanopc-t6.observed.tie.00.comp-afbc01: restore: ok run: ok exit: 0
chunk rk3588-nanopc-t6.observed.zperm.00.comp-afbc01: restore: ok run: ok exit: 0
restore: ok
run: ok
sweep exit 0
```

Each of the 28 runner calls also printed `DISPLAY-ACTIVE-UNITS: ` (empty), `STEP driver_real exit=0`, `STEP liftoff-crosscheck exit=0` and `CLEANUP: board work directory removed` (the per-chunk blocks in the same files).

## 7. Board state and restore (observed (nanopc-t6, 2026-12-17))

The board as found (`state-before.txt`, 08:37:28Z):
- every display unit the session lists, including `weston`, is `inactive`; `getty@tty1` is `active`;
- there is no display process and no `/dev/dri` user;
- HDMI-A-1 is connected at 1920x1080 and HDMI-A-2 is disconnected;
- plane 33 is on `video_port0` with the fbcon framebuffer, and CRTC 81 shows `enable=1 active=1`;
- the governor is `ondemand` on all three policies;
- dmesg has 1916 lines, `/tmp` has 6 entries, and there is no harness directory or process.

No compositor was running, so none was stopped or restarted. The display was never touched beyond `TEST_ONLY` requests.

`diff state-before.txt state-after.txt` (after-state at 08:43:14Z) shows only the date, the uptime and the load lines. It is the same boot (btime and boot-id prefix unchanged), with the same units, connectors, plane and CRTC state and governors, 1916 dmesg lines, 6 `/tmp` entries, no harness directory and no harness process. **The board was left as found.** It was not rebooted, nothing was installed, and no module, governor or boot configuration was changed. Each runner call removed its own work directory (`CLEANUP` lines). The sweep `restore:` lines, verbatim: `restore: ok` (run A) and `restore: ok` (run B).

## 8. Raw files and hygiene

[`liftoff-board-sweep-nanopc-t6-2026-12-16/`](liftoff-board-sweep-nanopc-t6-2026-12-16/) contains:
- `run-a/<chunk>/` and `run-b/<chunk>/`: the runner's fetched files `result.txt`, `liftoff.out`, `driver.err`, `crosscheck.err` (empty), `header.txt` and `summary.txt`, for each of the 14 chunks;
- `sweep-a-stdout.txt` and `sweep-b-stdout.txt`: the runner and sweep stdout. `sweep-a-stderr.txt` and `sweep-b-stderr.txt` are empty;
- `state-before.txt` and `state-after.txt`: the read-only board state;
- `sha256-plain.txt` and `sha256-comp.txt`: the frame files' sha256. The frame files themselves are not committed;
- `tally.py` and `tally.txt`: the counts of §2 to §4 (`python3 -I tally.py run-a`, `run-b`);
- `session.sh`: the exact host-side session.

The runner scrubs the board login from its outputs and passes them through `scripts/redact-board-log.sh`. `session.sh` does the same for the state files. `scripts/check-no-board-secrets.sh` and `scripts/check-no-farm-ids.sh` report the page and the directory clean. The fixture path in `result.txt` reads `fixtures/rk3588-<board>-2026-12-13.probe.txt`, as on the earlier pages: the board's product slug equals the ssh host word.

Sources: `tools/liftoff-crosscheck/src/real.rs`, `src/sweep.rs`, `c/real/driver_real.c`, `c/real/PROTOCOL-real.md`, `crates/composition-drm/src/lib.rs`, the baseline page and the four 35-frame pages named above.
