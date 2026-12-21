# libliftoff cross-check: two boards against the host rerun, comparison note of 2026-12-03

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Combines the two real-kernel runs of the WP5-04/WP5-06 cross-check with the host rerun:
- Raspberry Pi 5 (BCM2712 / HVS6), run of 2026-11-29: [`liftoff-board-rpi5-2026-11-29.md`](liftoff-board-rpi5-2026-11-29.md).
- Verdin iMX95 (i.MX95 DPU), run of 2026-12-03: [`liftoff-board-imx95-2026-12-03.md`](liftoff-board-imx95-2026-12-03.md).
- Host rerun against the fake kernel (**host**, 2026-11-29): [`liftoff-crosscheck-rerun-2026-11-29.md`](liftoff-crosscheck-rerun-2026-11-29.md), and the per-board `host-fake-run.txt` files in the two raw result directories.
- RPi5 rerun addendum, **observed (rpi5, 2026-12-03)**: [`liftoff-board-rpi5-rerun-2026-12-03.md`](liftoff-board-rpi5-rerun-2026-12-03.md). The rerun on the same kernel changed no RPi5 frame, and `scripts/liftoff-board-run.sh` printed `run: ok` and `restore: ok` itself after the H1 fix (h1-join).
- Rule names R1-R14: [`liftoff-board-model-rule-map.md`](liftoff-board-model-rule-map.md). Model code: `tools/liftoff-crosscheck/src/model.rs`; rule notes: `tools/liftoff-crosscheck/notes/model-rules.md`.

This note adds no run. It reads the three records above. Every board figure keeps the origin label of its report: **observed (rpi5, 2026-11-29)**, **observed (verdin-imx95, 2026-12-03)**; fake-model answers are **model** (host). **No hardware milestone is claimed.** The runs are `TEST_ONLY` only, on synthetic frame shapes (frames/board/README.md), one board, one kernel and one boot each.

The RPi5 run was repeated on 2026-12-03 after the H1 join fix: [`liftoff-board-rpi5-rerun-2026-12-03.md`](liftoff-board-rpi5-rerun-2026-12-03.md), raw files in `liftoff-board-rpi5-rerun-2026-12-03/`. Its own report says the same 35 frames, the same frame file and options, and no frame differing in verdict or assignment; the class counts are the same (`same-split` 30, `liftoff-more-planes` 4, `not-compared(liftoff-skipped)` 1), and the runner printed `restore: ok` and `run: ok` itself, **observed (rpi5, 2026-12-03)**. No figure here is taken from the rerun. The i.MX95 was not rerun.

## 1. Frames and agreement classes

Classes compare `advise` with libliftoff. The three planners are libliftoff's own allocation through `TEST_ONLY`, `composition_core::advise`, and `Engine::plan` + `validate`.

| Item | RPi5 (observed (rpi5, 2026-11-29)) | i.MX95 (observed (verdin-imx95, 2026-12-03)) |
| --- | --- | --- |
| Frame file | `frames/board/rpi5-bcm2712.xcheck`, 35 frames | `frames/board/imx95-m1.xcheck`, 34 frames (M1 two-layer scene, `combos` up to 6 planes, 4 `zpos-*` frames) (read from source) |
| `same-split` | 30 | 32 |
| `liftoff-more-planes` | 4 (22, 23, 25, 28) | 1 (16) |
| `not-compared(liftoff-skipped)` | 1 (29, HWLX, harness frame) | 1 (29, same) |
| Kernel refusal of a Rust planner's request | 0 | 0 |
| Final libliftoff verdict | `accept` on all 34 compared frames | `accept` on all 33 compared frames |
| `*_stable` | 1 on every frame | 1 on every frame |
| `advise` and `Engine::validate` same assignment | on every frame where both placed all layers | same |
| Engine refuses statically (no `TEST_ONLY`) | 4 frames (22, 23, 24, 28) | 3 frames (16, 23, 24) (observed 2026-12-03) |

What the classes come from:
- RPi5 22, 23, 28: libliftoff put the scaled layer on cursor plane 657 and the kernel accepted it. The Rust planners never offered it, because `real` took `scaling=none` from the frame file (input constraint). Frame 25: libliftoff gave a plane to a fully off-screen layer (accounting).
- i.MX95 16: the 7-layer frame. libliftoff has no composition layer in the driver, so it left layer 0 out and placed 6 of 7. `advise` reserves plane 31 for the composed buffer (harness asymmetry, not a planner fault).
- Plane choice differs on both boards (the Rust planners take the lowest overlays, libliftoff the highest `zpos` or the cursor plane first). Both are valid for the kernel.

## 2. Real TEST_ONLY against the fake model

Host fake-model counts for the same files (**model**, host, each from the board's `host-fake-run.txt`):

| Board, frames | `structural`: both-accept / both-reject / core-only / liftoff-only | `full` |
| --- | --- | --- |
| RPi5, 35 | 27 / 3 / 2 / 3 | 27 / 6 / 2 / 0 |
| i.MX95, 34 | 19 / 3 / 9 / 3 | 21 / 4 / 9 / 0 |

One direction never occurred. Every request the fake accepted was also accepted by the real kernel: **no M-ok/K-ref case** on 35 RPi5 frames and 34 i.MX95 frames, for all three planners. All contradictions below are M-ref/K-ok (the model refuses, the kernel accepts).

### 2.1 Model rules the real TEST_ONLY contradicted

| Rule (`model.rs` line) | Frame | Board, date | Count, origin | What the kernel did |
| --- | --- | --- | --- | --- |
| **R8 scaling** (`model.rs:328`, `full`) | 22 `combo-upscale-2x`, 23 `combo-downscale-2x`, 28 `combo-nv12-upscale-2x` | RPi5, 2026-11-29 | 3 of 35, observed (rpi5, 2026-11-29) | Accepted a 2x up/down scaled layer (2x NV12 upscale for 28) on cursor plane 657. The fake refused it on every overlay with `ERANGE`, and its topology has no cursor plane. Only 657 was tested. Overlays were not asked (§3). |
| **R7 geometry, destination outside the output** (`model.rs:251`) | 25 `combo-off-screen` (fully outside) | RPi5, 2026-11-29 | 1 of 35, observed (rpi5, 2026-11-29) | Accepted a fully off-screen destination on 657 (`placed=2/2`). |
| **R7** (`model.rs:251`) | 26 `combo-partly-off-screen` | RPi5, 2026-11-29 | 1 of 35, observed (rpi5, 2026-11-29) | Accepted the unclipped `dst=1800,540,240,135` on 657. |
| **R7** (`model.rs:251`) | 26 `combo-partly-off-screen` | i.MX95, 2026-12-03 | 1 of 34, observed (verdin-imx95, 2026-12-03) | Accepted the unclipped `dst=1200,400,160,100` on 59. The Rust planners' clipped request on 51 was accepted too. |
| **R6(c) zpos unique** (`model.rs:276`) | 13, 14, 15 (`combo-4/5/6-layers`) | i.MX95, 2026-12-03 | 3 of 34, observed (verdin-imx95, 2026-12-03) | Accepted libliftoff's requests with two to four overlays all at `zpos` 1 (`placed=n/n`). The fake refused them (`placed=2/n`). The kernel normalises equal `zpos`. |
| **R6(c)** (`model.rs:276`) | 16 `combo-7-layers-beyond-planes` | i.MX95, 2026-12-03 | 1 of 34, observed (verdin-imx95, 2026-12-03) | libliftoff `placed=6/7` accepted where the fake gave `placed=2/7`. |

Net: **R7 and R8 on vc4 (RPi5): 5 of 35 frames (22, 23, 25, 26, 28). R7 and R6(c) on the i.MX95 DPU: 5 of 34 frames (13, 14, 15, 16, 26).** All are M-ref/K-ok. (observed 2026-11-29 and 2026-12-03)

Not contradicted, although the frames differ from the host in appearance:
- RPi5 frame 34 `combo-14-layers-beyond-planes`: the fake rejected it with `NoPlane layer=13` and the kernel accepted 14 of 14. This is not a model rule. The 13-plane topology file is a cut view of 18 reachable planes (dump gap, R1/R3). R14 (count and bandwidth, not modelled) was not hit with 14 enabled planes at 1920x1080 (**observed (rpi5, 2026-11-29)**).
- i.MX95 frames 12 and 30-32, host `core-only` results: the board's current `zpos` values (Weston state, distinct) differ from the file's, so these do not test R6(c) on the board. Only 13-16 do.
- i.MX95 frames 22, 23, 28 (R8, Imx95Dpu profile) and 25 (R7, fully outside): `model=full` agrees with the kernel. Whether the DPU refused 23 and 25 is **inferred** from libliftoff's composed result (the driver logs no errno).
- Frames 24 (rotate-90) and 29 (HWLX): agree with R9(c) and R5 on both boards.

Rules not tested by these frames: R6(b) range (no value outside 0..5 or 1..17 was sent), R6(c) on RPi5 (the Rust side writes distinct values), R9(a) alpha, R11 max_source, R12 full-output, R13 groups (RPi5: no group line; i.MX95: capacity consistent with the accepted six-plane frame 15 only), R14 (six enabled planes at 1280x800 were accepted on the i.MX95). L1 (`findings/L1-opaque-blend-without-blend-property.xcheck`) is **not settled** on either board, because every plane has a blend property. R1, R2, R4, R10 need hand-made frames.

## 3. Limits of the contradictions

- Each is one board, one kernel, one boot. A contradiction by plane 657 (cursor) does not show that the overlays behave the same. "Overlays accept 2x scaling" is **inferred** from shared HVS6 code, not observed.
- Neither Rust planner asked the kernel about scaling on the RPi5 (`scaling=none`). `composition-drm` keeps 16 planes, so overlays 261 and 272 were hidden from the Rust planners (libliftoff used them).
- The i.MX95 `zpos` answer (kernel accepts duplicate and written `zpos` in `TEST_ONLY`; the on-screen order was not observed) is **observed (verdin-imx95, 2026-12-03)** for `TEST_ONLY` only.
- The fake model was never shown to be right on a frame the kernel refused, because no such frame was found.

## 4. Timing comparison

Only dated board measurements are quoted. All are single runs of one boot, wall time around one call including its `TEST_ONLY` checks, release builds.

| Quantity | RPi5, observed (rpi5, 2026-11-29) | i.MX95, observed (verdin-imx95, 2026-12-03) |
| --- | --- | --- |
| `advise`, median, 1-7 layers | 11.8-29.1 µs | 32.3-121.2 µs (1 layer 32.3-33.2; 7 layers, frame 16 with composition, 121.2) (observed 2026-11-29 and 2026-12-03) |
| `advise`, median, 14 layers | 57.8 µs | frame set has none (observed 2026-11-29 and 2026-12-03) |
| `Engine::plan+validate`, median, 1-7 layers | 12.2-30.9 µs | 33.0-105.3 µs (1 layer 33.0-33.9; 5 layers 105.3; 6 layers 79.7) (observed 2026-11-29 and 2026-12-03) |
| `Engine::plan+validate`, median, 14 layers | 61.7 µs | not measured |
| Static refusals (no `TEST_ONLY`) | 3.4-3.9 µs | 5.7-9.0 µs (observed 2026-11-29 and 2026-12-03) |
| Highest p99 | 70.8 µs | 169.2 µs (observed 2026-11-29 and 2026-12-03) |
| libliftoff `liftoff_output_apply`, one run, 1-2 layers | 30-144 µs | 59-305 µs (1 layer 59) (observed 2026-11-29 and 2026-12-03) |
| libliftoff, 3 / 4 / 5 / 6 / 7 layers | 0.37-0.56 ms / 8.3 ms / 91.4 ms / 1.35 s / 18.87 s | 325-334 µs / 1.07 ms / 3.40 ms / 6.38 ms / 6.30 ms (observed 2026-11-29 and 2026-12-03) |
| libliftoff, 14 layers | 4.00 s | not measured |
| libliftoff, last `TEST_ONLY` alone | 17.8-44.5 µs | 26.4-80.2 µs (observed 2026-11-29 and 2026-12-03) |

How to read it:
- Same-board comparison only (RPi5 2026-11-29, i.MX95 2026-12-03). Per frame, libliftoff's apply is much slower than the Rust planners from 4 layers up: on RPi5 8.3 ms against about 21 µs at 4 layers, and 1.35 s against about 26 µs at 6 layers; on the i.MX95 1.07 ms against about 60 µs at 4 layers, and 6.38 ms against 60-113 µs at 6 layers (medians of the same frame). These are timings of different quantities: libliftoff searches with many trial commits (`liftoff_output_apply`), the Rust planners place greedily and send few. The trial-commit counts differ by frame and are not tabulated in the reports.
- No cross-board speed statement is made. The two boards have different CPUs, kernels, frame sets and plane counts (RPi5 16 planes reach the output, i.MX95 6).
- libliftoff has no median or p99 (the driver times `apply` once per frame). A median over repeated libliftoff runs is **not measured**. The RPi5 7-layer frame (18.87 s) took longer than the 14-layer frame (4.00 s); the early-exit reading is **inferred**.
- Rust-planner timings on the i.MX95 include a Weston-stopped session, nothing committed. M1's `Engine::validate` median of 135-142 µs (**observed 2026-11-27**, `m1-imx95-report.md`) is a different quantity (inside a committing harness during page flips). It is not a comparison.
- **Host times:** the host rerun of 2026-11-29 and the `host-fake-run.txt` files record elapsed times of the fake-kernel sweeps and frame runs only. That is wall time of a fake libdrm and a Rust model on a build host (**host**). The rerun states "no timing claim is made". None is quoted or compared here.
- Not measured at all: planner time on any board other than these two; memory, CPU load, and power; libliftoff on a compositor workload; any advantage of either planner. This note makes no claim that the Rust planners are better than libliftoff in anything but the observed wall times above, and it draws no cost conclusion from them.

## 5. wp5-04-crosscheck-plan §5 items 2-4: how far done

`docs/wp5-04-crosscheck-plan.md` §5 is not edited here.

| Item | Status now |
| --- | --- |
| 1 Zpos writability (one atomic commit) | Answered for the i.MX95 `TEST_ONLY`: written and duplicate `zpos` accepted (observed (verdin-imx95, 2026-12-03)). Out of range not sent. On-screen order not observed. |
| 2 Board frame list as machine-readable lines | **Done** as `frames/board/imx95-m1.xcheck` (34 frames) and `rpi5-bcm2712.xcheck` (35). Frame shapes are synthetic or adapted from the M1 logs, not log lines of a run. (read from source) |
| 3 `TEST_ONLY` verdicts for the generated frames | **Partly done.** Verdicts exist for these 69 board frames. The 450 generated sweep frames (and the core-only/liftoff-only subset) were not submitted; the plan's wording "the same 450 frames" is not met. (read from source) |
| 4 libliftoff timing on a board (WP5-06) | **Partly done.** libliftoff built for aarch64 (pin `c4226a7`) and run on two boards against `advise` and `Engine`, dated single-run timings as in §4. Not done: repeated runs with a median, "the same timeout" fairness, the §4 fairness rules, and a composition layer in the driver for a like-for-like frame 16. |

## 6. Rows for files this plan did not edit

None of these files was changed by this item. A later item applies each row after replacing the dates. The draft rows with placeholders are in [`liftoff-board-pending-rows.md`](liftoff-board-pending-rows.md); the values below fill them. Row text uses the repository's tags.

### docs/open-issues.md

- Replace row WP5-04 with: `| WP5-04 | **Host done; first board `TEST_ONLY` runs done.** The cross-check against libliftoff `c4226a7` runs on a host ([report](liftoff-crosscheck-report.md), [rerun 2026-11-29](liftoff-crosscheck-rerun-2026-11-29.md); observed host) and on two real devices: RPi5 35 frames, observed (rpi5, 2026-11-29); Verdin iMX95 34 frames, observed (verdin-imx95, 2026-12-03). No request a planner sent was refused by the kernel; the fake model refused requests the kernel accepted (R7, R8, R6(c); [comparison](liftoff-board-comparison-2026-12-03.md)). Not in CI; counts toward no milestone | [`liftoff-board-comparison-2026-12-03.md`](liftoff-board-comparison-2026-12-03.md) | The 450 generated frames on a board; fair repeated timing; a composition layer in the C driver (frame 16) |`
- WP5-06: append `Observed single-run wall times per frame on two boards (observed (rpi5, 2026-11-29), observed (verdin-imx95, 2026-12-03); no median for libliftoff); no advantage claimed.`
- New row **H1** (join refused `verdict=skipped:<reason>`): fixed by the `h1-join` item; RPi5 rerun addendum shows `run: ok`. The i.MX95 was not rerun and its report records a hand-repeat.
- New row (harness limits): `composition-drm` keeps 16 planes (RPi5 261, 272 hidden from the Rust planners, 18 reach CRTC 94); `scaling=none` in the bcm2712 frame header keeps the Rust planners from asking about scaling (R8 untested on overlays); the driver sets no composition layer (i.MX95 frame 16).

### README.md

After the line for `docs/liftoff-crosscheck-report.md`, add:
- ``- [`docs/liftoff-board-rpi5-2026-11-29.md`](liftoff-board-rpi5-2026-11-29.md): libliftoff and the planners against `TEST_ONLY` on a Raspberry Pi 5 (observed 2026-11-29).``
- ``- [`docs/liftoff-board-imx95-2026-12-03.md`](liftoff-board-imx95-2026-12-03.md): the same on the Verdin iMX95 (observed 2026-12-03).``
- ``- [`docs/liftoff-board-comparison-2026-12-03.md`](liftoff-board-comparison-2026-12-03.md): the two boards against the host rerun.``

### docs/wp5-evidence.md and docs/wp5-evidence-index.md

- `wp5-evidence.md`, row "Benchmark evidence, board": append `Planner and libliftoff TEST_ONLY wall time per frame on two real devices: RPi5 [report](liftoff-board-rpi5-2026-11-29.md), observed (rpi5, 2026-11-29); iMX95 [report](liftoff-board-imx95-2026-12-03.md), observed (verdin-imx95, 2026-12-03); single runs, libliftoff without a median. Plane assignment time in a compositor workload, M7 figures, CPU, memory, bandwidth and power: not measured.` Status gains `observed 2026-11-29 and 2026-12-03 (TEST_ONLY wall time only)`. M1, M2, M3 rows unchanged: no `TEST_ONLY` refusal of M1-4 was produced.
- `wp5-evidence-index.md`, row WP5-04: add the three reports (and the rerun record) to the doc list; kind `observed host (fake libdrm, 2026-11-28, 2026-11-29); observed (rpi5, 2026-11-29) and (verdin-imx95, 2026-12-03) TEST_ONLY answers`; still open `not in CI; counts toward no milestone; 450 generated frames not run on a board`; pending `WP5 compositor trial`.
- Row WP5-06: add the board reports; still open keeps `every advantage is not measured`; pending `WP5-06 benchmark evidence for the proposal`.
- Rows S-5 and S-2: add the reports to the doc lists and `observed (rpi5, 2026-11-29); observed (verdin-imx95, 2026-12-03)` to kind and date.

### docs/wp5-proposal.md

- §6.4 measurement table, replace `libliftoff planning time, on host or board | — | not measured | —` with two rows: `libliftoff apply wall time per frame, Raspberry Pi 5 | 30 µs to 18.87 s over 1 to 7 layers, 4.00 s at 14, single runs, no median | observed (rpi5, 2026-11-29) | liftoff-board-rpi5-2026-11-29.md` and `... Verdin iMX95 | 59 µs to 6.38 ms over 1 to 7 layers, single runs | observed (verdin-imx95, 2026-12-03) | liftoff-board-imx95-2026-12-03.md`.
- §6.4 non-claims (`fewer TEST_ONLY commits`, `lower planning latency`): unchanged. No fair comparison and no commit count are recorded.
- §6.5 `The i.MX95 core-only frames rest on an untested assumption`: add `On the board (observed (verdin-imx95, 2026-12-03)) TEST_ONLY accepted every request the engine and advise sent on 34 frames, and accepted libliftoff's duplicate-zpos requests (frames 13-16), so the fake model's R6(c) refusal is contradicted for those frames; frames 12 and 30-32 do not test it.`
- "What is not done": the cross-check line becomes `A board-backed comparison exists for two boards (RPi5, 2026-11-29; iMX95, 2026-12-03); counts toward no milestone.` Add the three reports to the references.

### docs/platform-capabilities.md

- `### BCM2712, observed`: add `| Planes reaching CRTC 94 | 18: primary 83, 16 overlays (zpos 1..17) and cursor 657 | observed (rpi5, 2026-11-29), kernel 6.18.50+rpt-rpi-2712 |` and `| TEST_ONLY on the 35 cross-check frames | all requests sent by the planners accepted; 14 enabled planes at 1920x1080 accepted; 2x scale, fully and partly off-screen destination accepted on cursor plane 657 | observed (rpi5, 2026-11-29) |`. In the inferred line "whether more (up to 18 reach this CRTC) work together": 14 together were accepted by `TEST_ONLY` (observed (rpi5, 2026-11-29)); on-screen result not observed.
- i.MX95 observed, after the zpos row: `| zpos writes in a TEST_ONLY commit | A different zpos on planes 31 and 51..83, including primary above an overlay and equal values on enabled planes, accepted; out of range not sent; on-screen order not observed | observed (verdin-imx95, 2026-12-03), kernel 6.6.157-7.8.0 |`.
- i.MX95 row "Usable on the LVDS output": add `Six planes in one TEST_ONLY commit accepted (frame 15) | observed (verdin-imx95, 2026-12-03)`; a partly outside destination is accepted, a fully outside one is composed by libliftoff (inferred).

### docs/sow-traceability.md

- Row WP5 Upstreaming proposal: Evidence adds `docs/liftoff-crosscheck-rerun-2026-11-29.md`, `docs/liftoff-board-rpi5-2026-11-29.md`, `docs/liftoff-board-imx95-2026-12-03.md`, `docs/liftoff-board-comparison-2026-12-03.md`; Status: `not started (proposal); host only (design notes, advisory planner, cross-check sweep); observed 2026-11-29 and 2026-12-03 (TEST_ONLY answers on two boards, no composition result)`.
- Row WP5 Benchmark evidence: add the two board reports to Evidence; Status gains `; observed 2026-11-29 and 2026-12-03 (planner and libliftoff TEST_ONLY wall time per frame, one device each; not a benchmark package)`.
- M1, M2, M3, WP4: no change.

### scripts/check-*.sh

- `check-wp5-claims.sh`: add the three `docs/liftoff-board-*-2026-*.md` reports to the default list, and `liftoff-board-expect-bcm2712-source`, `liftoff-board-expect-imx95-source` to the `--sources` list, so advantage and acceptance wording is linted. The reports must pass first (this note says "no advantage claimed").
- `check-wp5-dates.sh`: optional, add `"$root"/docs/liftoff-board-*.md` to the default list; `scripts/liftoff-report-lint.sh` is the alternative.
- `check-doc-links.sh`, `check-md-links.sh`, `check-no-board-secrets.sh`, `check-no-farm-ids.sh`, `check-all.sh`, `check-liftoff-crosscheck.sh`: no change.

## 7. What this note does not do

- No run on a board, and no edit of any file other than this one.
- Not a milestone claim. M1, M2 and M3 are untouched, and `TEST_ONLY` answers are not the SoW §10 hardware tests.
- Not an advantage claim for either planner.
- No address, host, user, serial path or credential. The raw result directories were scrubbed by the board items.
